//! Small end-to-end driver. Analysis and emission remain independently usable.

use std::{
    collections::HashMap,
    fmt,
    ops::Range,
    path::{Path, PathBuf},
    time::Duration,
};

use crate::analyzer::{
    AnalysisOptions, AnalysisWarning, CompileHalfInput, JsRefer, LAZY_NAMESPACE, NamespaceAnalysis,
    NamespaceInput, SourceHalf, analyze_with_macros,
};
use crate::compile_stats::{self, CompileStats};
use crate::dependency_manifest::DependencyManifest;
use crate::macro_host::{MacroHost, MacroImport};
use crate::source_provider::{
    FileSourceProvider, LoadError, LoadRequest, Reload, SourceInput, SourceProvider,
};
use crate::{
    AnalysisError, CollectionKind, LineIndex, NodeId, NodeKind, ParseError, PrefixKind, SyntaxTree,
    analyze, emit_js, parse,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompileError {
    Parse(ParseError),
    Analysis(AnalysisError),
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(error) => error.fmt(f),
            Self::Analysis(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for CompileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Parse(error) => error,
            Self::Analysis(error) => error,
        })
    }
}

pub fn compile(source: &str) -> Result<String, CompileError> {
    let syntax = parse(source).map_err(CompileError::Parse)?;
    let program = analyze(source, &syntax).map_err(CompileError::Analysis)?;
    Ok(emit_js(&program))
}

/// Compile using explicit macro configuration and a fresh JavaScript session.
pub fn compile_with_macros(source: &str, macros: &mut MacroHost) -> Result<String, CompileError> {
    let syntax = parse(source).map_err(CompileError::Parse)?;
    let program = analyze_with_macros(source, &syntax, macros).map_err(CompileError::Analysis)?;
    Ok(emit_js(&program))
}

/// A loader or analysis diagnostic, located in its originating file when known.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NamespaceCompileError {
    pub message: String,
    pub path: Option<PathBuf>,
    pub span: Option<Range<usize>>,
    pub line_column: Option<(usize, usize)>,
}

impl NamespaceCompileError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            path: None,
            span: None,
            line_column: None,
        }
    }

    fn at(mut self, path: &Path, source: &str, span: Range<usize>) -> Self {
        self.path = Some(path.to_owned());
        self.line_column = LineIndex::new(source).line_column(span.start);
        self.span = Some(span);
        self
    }
}

impl fmt::Display for NamespaceCompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(path) = &self.path {
            write!(f, "{}:", path.display())?;
            if let Some((line, column)) = self.line_column {
                write!(f, "{line}:{column}:")?;
            }
            f.write_str(" ")?;
        }
        f.write_str(&self.message)?;
        if let Some(span) = &self.span {
            write!(f, " (bytes {}..{})", span.start, span.end)?;
        }
        Ok(())
    }
}

impl std::error::Error for NamespaceCompileError {}

#[derive(Clone)]
struct RequireSpec {
    /// For a JavaScript package, `namespace` holds the package name.
    import: MacroImport,
    renames: Vec<(String, String)>,
    alias_only: bool,
    alias_node: Option<NodeId>,
    span: Range<usize>,
    half: SourceHalf,
    package: bool,
    /// The local bound to a package's default export by `:default`.
    default: Option<String>,
}

/// The optional compile-time `.cljc` half of a two-file namespace, loaded
/// before the runtime half (`.lcljs` or `.cljs`) into the same namespace.
#[derive(Clone)]
struct CompileTimeHalf {
    path: PathBuf,
    path_display: String,
    source: std::sync::Arc<String>,
    syntax: std::sync::Arc<SyntaxTree>,
    /// Package libspecs without :as, :refer or :default in this half.
    inert_packages: Vec<(String, Range<usize>)>,
    /// Reader-conditional warnings collected when parsing this `.cljc` half.
    reader_warnings: Vec<crate::compiler_reader::ReaderWarning>,
}

/// Stack-local provenance recorded only while merging the two `ns` forms of a
/// two-file namespace, so cross-half conflicts name both files and positions
/// with zero permanent overhead on single-file namespaces.
#[derive(Default)]
struct HeaderOrigins {
    aliases: HashMap<String, (SourceHalf, Range<usize>, String)>,
    js_refers: HashMap<String, (SourceHalf, Range<usize>)>,
    requires: HashMap<String, (SourceHalf, Range<usize>)>,
    /// `(half, span)` for each entry pushed to `resolution.refers` during
    /// `read_header` (from `:refer-clojure :rename`).
    core_refers: HashMap<String, (SourceHalf, Range<usize>, String)>,
}

#[derive(Clone)]
struct NamespaceSource {
    name: String,
    name_span: Range<usize>,
    path: PathBuf,
    source: std::sync::Arc<String>,
    syntax: std::sync::Arc<SyntaxTree>,
    /// Present only for two-file namespaces (`.cljc` compile-time half plus
    /// `.lcljs`/`.cljs` runtime half). `None` for single-file namespaces.
    compile_half: Option<Box<CompileTimeHalf>>,
    aliases: Vec<(String, String)>,
    requires: Vec<String>,
    require_spans: Vec<(SourceHalf, Range<usize>)>,
    runtime_specs: Vec<RequireSpec>,
    resolution: crate::analyzer::NamespaceResolution,
    namespace_imports: Vec<(String, String)>,
    warning_mode: bool,
    /// Package libspecs without :as, :refer or :default; they bind nothing.
    inert_packages: Vec<(String, Range<usize>)>,
    /// Reader-conditional warnings collected when parsing a `.lcljs` or `.cljc` file.
    reader_warnings: Vec<crate::compiler_reader::ReaderWarning>,
}

impl NamespaceSource {
    fn half_path_source(&self, half: SourceHalf) -> (&Path, &str) {
        match (half, &self.compile_half) {
            (SourceHalf::CompileTime, Some(cljc)) => (&cljc.path, &cljc.source),
            _ => (&self.path, &self.source),
        }
    }
    fn half_syntax(&self, half: SourceHalf) -> &SyntaxTree {
        match (half, &self.compile_half) {
            (SourceHalf::CompileTime, Some(cljc)) => &cljc.syntax,
            _ => &self.syntax,
        }
    }
    fn half_syntax_mut(&mut self, half: SourceHalf) -> &mut SyntaxTree {
        match (half, &mut self.compile_half) {
            (SourceHalf::CompileTime, Some(cljc)) => std::sync::Arc::make_mut(&mut cljc.syntax),
            _ => std::sync::Arc::make_mut(&mut self.syntax),
        }
    }
    fn compile_half_input(&self) -> Option<CompileHalfInput<'_>> {
        self.compile_half.as_deref().map(|cljc| CompileHalfInput {
            path: &cljc.path_display,
            source: &cljc.source,
            syntax: &cljc.syntax,
        })
    }
    fn error_at_half(
        &self,
        half: SourceHalf,
        span: Range<usize>,
        message: impl Into<String>,
    ) -> NamespaceCompileError {
        let (path, source) = self.half_path_source(half);
        NamespaceCompileError::new(message).at(path, source, span)
    }
    fn format_location(&self, half: SourceHalf, span: &Range<usize>) -> String {
        let (path, source) = self.half_path_source(half);
        let (line, column) = LineIndex::new(source)
            .line_column(span.start)
            .unwrap_or((1, 1));
        format!("{}:{line}:{column}", path.display())
    }
    fn text_in(&self, half: SourceHalf, node: NodeId) -> &str {
        let (_, source) = self.half_path_source(half);
        let syntax = self.half_syntax(half);
        &source[syntax.nodes[node.0].span.clone()]
    }
    fn error_in(
        &self,
        half: SourceHalf,
        node: NodeId,
        message: impl Into<String>,
    ) -> NamespaceCompileError {
        let span = self.half_syntax(half).nodes[node.0].span.clone();
        self.error_at_half(half, span, message)
    }
    fn symbol_in(&self, half: SourceHalf, node: NodeId) -> Option<&str> {
        matches!(self.half_syntax(half).nodes[node.0].kind, NodeKind::Symbol)
            .then(|| self.text_in(half, node))
    }
    fn error(&self, node: NodeId, message: impl Into<String>) -> NamespaceCompileError {
        self.error_in(SourceHalf::Runtime, node, message)
    }
    fn symbol(&self, node: NodeId) -> Option<&str> {
        self.symbol_in(SourceHalf::Runtime, node)
    }
    /// The span (and half) of the first `light.lazy/loadable` symbol among the
    /// forms the source compiles: not in quoted data, and for `.lcljs`/`.cljc`
    /// only in the selected branches. Syntax quote counts, since a macro writes
    /// code with it.
    fn spells_loadable(&self) -> Option<(SourceHalf, Range<usize>)> {
        if self.compile_half.is_some()
            && let Some(span) = self.spells_loadable_in(SourceHalf::CompileTime)
        {
            return Some((SourceHalf::CompileTime, span));
        }
        self.spells_loadable_in(SourceHalf::Runtime)
            .map(|span| (SourceHalf::Runtime, span))
    }
    fn spells_loadable_in(&self, half: SourceHalf) -> Option<Range<usize>> {
        let syntax = self.half_syntax(half);
        let mut pending = syntax.roots.iter().rev().copied().collect::<Vec<_>>();
        while let Some(node) = pending.pop() {
            match &syntax.nodes[node.0].kind {
                NodeKind::Symbol if self.text_in(half, node) == "light.lazy/loadable" => {
                    return Some(syntax.nodes[node.0].span.clone());
                }
                NodeKind::Collection { kind, children } => {
                    let quoted = *kind == CollectionKind::List
                        && children
                            .first()
                            .and_then(|first| self.symbol_in(half, *first))
                            == Some("quote");
                    if !quoted {
                        pending.extend(children.iter().rev());
                    }
                }
                NodeKind::Prefix { kind, form } if *kind != PrefixKind::Quote => {
                    pending.push(*form);
                }
                NodeKind::Metadata { metadata, target } => {
                    pending.extend([*target, *metadata]);
                }
                NodeKind::Tagged { form, .. } => pending.push(*form),
                NodeKind::NamespacedMap { map, .. } => pending.push(*map),
                _ => {}
            }
        }
        None
    }
    fn collection(&self, node: NodeId, expected: CollectionKind) -> Option<&[NodeId]> {
        self.collection_in(SourceHalf::Runtime, node, expected)
    }
    fn collection_in(
        &self,
        half: SourceHalf,
        node: NodeId,
        expected: CollectionKind,
    ) -> Option<&[NodeId]> {
        match &self.half_syntax(half).nodes[node.0].kind {
            NodeKind::Collection { kind, children } if *kind == expected => Some(children),
            _ => None,
        }
    }
    fn simple_symbol_in(
        &self,
        half: SourceHalf,
        node: NodeId,
    ) -> Result<String, NamespaceCompileError> {
        self.symbol_in(half, node)
            .filter(|s| !s.contains('.') && (!s.contains('/') || *s == "/") && *s != "&")
            .map(str::to_owned)
            .ok_or_else(|| self.error_in(half, node, "expected a simple symbol"))
    }
    fn names_in(
        &self,
        half: SourceHalf,
        node: NodeId,
    ) -> Result<Vec<String>, NamespaceCompileError> {
        self.collection_in(half, node, CollectionKind::Vector)
            .or_else(|| self.collection_in(half, node, CollectionKind::List))
            .ok_or_else(|| {
                self.error_in(
                    half,
                    node,
                    ":refer/:exclude needs a sequence of simple symbols",
                )
            })?
            .iter()
            .map(|&n| self.simple_symbol_in(half, n))
            .collect()
    }
    fn renames_in(
        &self,
        half: SourceHalf,
        node: NodeId,
    ) -> Result<Vec<(String, String)>, NamespaceCompileError> {
        self.collection_in(half, node, CollectionKind::Map)
            .ok_or_else(|| self.error_in(half, node, ":rename needs a map of simple symbols"))?
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| {
                Ok((
                    self.simple_symbol_in(half, p[0])?,
                    self.simple_symbol_in(half, p[1])?,
                ))
            })
            .collect()
    }
    /// A string library names a JavaScript package that the host supplies.
    fn package_in(
        &self,
        half: SourceHalf,
        node: NodeId,
    ) -> Option<Result<String, NamespaceCompileError>> {
        let (_, source) = self.half_path_source(half);
        let NodeKind::String(value) = &self.half_syntax(half).nodes[node.0].kind else {
            return None;
        };
        Some(
            String::from_utf16(&value.to_utf16(source))
                .ok()
                .filter(|name| {
                    !name.is_empty() && !name.chars().any(|c| c.is_whitespace() || c.is_control())
                })
                .ok_or_else(|| {
                    self.error_in(
                        half,
                        node,
                        "JavaScript package name must be a nonempty string without whitespace",
                    )
                }),
        )
    }
    fn read_spec_in(
        &self,
        half: SourceHalf,
        spec: NodeId,
        only: bool,
    ) -> Result<RequireSpec, NamespaceCompileError> {
        let items = if self.symbol_in(half, spec).is_some()
            || matches!(
                self.half_syntax(half).nodes[spec.0].kind,
                NodeKind::String(_)
            ) {
            vec![spec]
        } else {
            self.collection_in(half, spec, CollectionKind::Vector)
                .or_else(|| self.collection_in(half, spec, CollectionKind::List))
                .ok_or_else(|| {
                    self.error_in(
                        half,
                        spec,
                        "require expects a namespace symbol, a package string or [library options]",
                    )
                })?
                .to_vec()
        };
        let dependency = *items
            .first()
            .ok_or_else(|| self.error_in(half, spec, "require specification cannot be empty"))?;
        let package = self.package_in(half, dependency).transpose()?;
        if only && package.is_some() {
            return Err(self.error_in(
                half,
                dependency,
                ":use requires a namespace symbol; require JavaScript packages with :require",
            ));
        }
        let namespace = match &package {
            Some(name) => name.clone(),
            None => self
                .symbol_in(half, dependency)
                .filter(|n| valid_namespace(n))
                .ok_or_else(|| {
                    self.error_in(
                        half,
                        dependency,
                        "require library must be a supported namespace symbol or a JavaScript package string",
                    )
                })?
                .to_owned(),
        };
        let mut result = RequireSpec {
            import: MacroImport {
                namespace,
                ..MacroImport::default()
            },
            renames: vec![],
            alias_only: false,
            alias_node: None,
            span: self.half_syntax(half).nodes[dependency.0].span.clone(),
            half,
            package: package.is_some(),
            default: None,
        };
        if items.len().is_multiple_of(2) {
            return Err(self.error_in(half, spec, "require options need values"));
        }
        let mut seen = std::collections::HashSet::new();
        for pair in items[1..].as_chunks::<2>().0.iter() {
            let option = self.text_in(half, pair[0]);
            if !seen.insert(option) {
                return Err(self.error_in(half, spec, "duplicate require option; only one :as alias and one :refer/:rename option are allowed"));
            }
            if only && !matches!(option, ":only" | ":rename") {
                return Err(self.error_in(half, spec, ":use expects :only and optional :rename"));
            }
            match option {
                ":only" if only => result.import.refers = self.names_in(half, pair[1])?,
                ":as" | ":as-alias" => {
                    if result.import.alias.is_some() {
                        return Err(self.error_in(half, spec, "only one :as alias is allowed"));
                    }
                    result.alias_only = option == ":as-alias";
                    result.alias_node = Some(pair[1]);
                    result.import.alias = Some(self.symbol_in(half, pair[1]).filter(|n| valid_namespace(n) || (self.warning_mode && *n == "js")).ok_or_else(|| self.error_in(half, pair[1], ":as alias must be a supported namespace symbol; js is reserved"))?.to_owned());
                }
                ":refer" => result.import.refers = self.names_in(half, pair[1])?,
                ":rename" => result.renames = self.renames_in(half, pair[1])?,
                ":default" if result.package => {
                    result.default = Some(self.simple_symbol_in(half, pair[1])?);
                }
                ":default" => {
                    return Err(self.error_in(
                        half,
                        pair[0],
                        ":default requires a JavaScript package string",
                    ));
                }
                ":refer-macros" | ":include-macros" => {
                    return Err(self.error_in(half, pair[0], format!("{option} is retired; import macros and functions with ordinary :require and :refer from .lcljs/.cljs/.cljc sources")));
                }
                _ => return Err(self.error_in(half, spec, "unsupported require options")),
            }
        }
        if only && !seen.contains(":only") {
            return Err(self.error_in(half, spec, ":use requires :only"));
        }
        for (original, _) in &result.renames {
            if !result.import.refers.contains(original) {
                return Err(self.error_in(
                    half,
                    spec,
                    format!(":rename symbol {original} is not referred"),
                ));
            }
        }
        if result.alias_only && (items.len() != 3 || !result.import.refers.is_empty()) {
            return Err(self.error_in(
                half,
                spec,
                ":as-alias cannot be combined with other options",
            ));
        }
        Ok(result)
    }
    fn quoted_argument_in(
        &self,
        half: SourceHalf,
        node: NodeId,
        operator: &str,
    ) -> Result<NodeId, NamespaceCompileError> {
        if let NodeKind::Prefix {
            kind: PrefixKind::Quote,
            form,
        } = self.half_syntax(half).nodes[node.0].kind
        {
            return Ok(form);
        }
        if let Some(parts) = self.collection_in(half, node, CollectionKind::List)
            && parts.len() == 2
            && self.symbol_in(half, parts[0]) == Some("quote")
        {
            return Ok(parts[1]);
        }
        Err(self.error_in(
            half,
            node,
            format!("Arguments to {operator} must be quoted"),
        ))
    }
    fn top_level_clauses(
        &mut self,
        node: NodeId,
        clauses: &mut Vec<(NodeId, String, Vec<NodeId>)>,
    ) -> Result<(), NamespaceCompileError> {
        self.top_level_clauses_in(SourceHalf::Runtime, node, clauses)
    }
    fn top_level_clauses_in(
        &mut self,
        half: SourceHalf,
        node: NodeId,
        clauses: &mut Vec<(NodeId, String, Vec<NodeId>)>,
    ) -> Result<(), NamespaceCompileError> {
        let Some(parts) = self
            .collection_in(half, node, CollectionKind::List)
            .map(<[NodeId]>::to_vec)
        else {
            return Ok(());
        };
        let Some(operator) = parts.first().and_then(|&head| self.symbol_in(half, head)) else {
            return Ok(());
        };
        let operator = operator
            .strip_prefix("cljs.core/")
            .or_else(|| operator.strip_prefix("clojure.core/"))
            .unwrap_or(operator)
            .to_owned();
        if operator == "do" {
            for &child in &parts[1..] {
                self.top_level_clauses_in(half, child, clauses)?;
            }
            return Ok(());
        }
        if operator == "ns*" {
            if parts.len() != 2 {
                return Err(self.error_in(half, node, "ns* requires one namespace directive"));
            }
            let directive = self
                .collection_in(half, parts[1], CollectionKind::List)
                .ok_or_else(|| {
                    self.error_in(half, parts[1], "ns* requires a literal namespace directive")
                })?
                .to_vec();
            let kind = directive
                .first()
                .map(|&head| self.text_in(half, head))
                .unwrap_or("");
            if !matches!(
                kind,
                ":require"
                    | ":use"
                    | ":import"
                    | ":refer-clojure"
                    | ":refer-global"
                    | ":require-global"
                    | ":require-macros"
                    | ":use-macros"
            ) {
                return Err(self.error_in(half, parts[1], "unsupported ns* namespace directive"));
            }
            let kind = kind.to_owned();
            let mut arguments = Vec::new();
            for &arg in &directive[1..] {
                if matches!(
                    self.half_syntax(half).nodes[arg.0].kind,
                    NodeKind::Keyword { .. }
                ) && matches!(kind.as_str(), ":refer-clojure" | ":refer-global")
                {
                    arguments.push(arg);
                } else {
                    arguments.push(self.quoted_argument_in(
                        half,
                        arg,
                        kind.trim_start_matches(':'),
                    )?);
                }
            }
            clauses.push((parts[1], kind, arguments));
            self.half_syntax_mut(half).nodes[node.0].kind = NodeKind::Nil;
            return Ok(());
        }
        if !matches!(
            operator.as_str(),
            "require"
                | "require-macros"
                | "use"
                | "use-macros"
                | "import"
                | "refer-clojure"
                | "refer-global"
                | "require-global"
        ) {
            return Ok(());
        }
        let mut arguments = Vec::new();
        for &arg in &parts[1..] {
            if matches!(
                self.half_syntax(half).nodes[arg.0].kind,
                NodeKind::Keyword { .. }
            ) && matches!(operator.as_str(), "refer-clojure" | "refer-global")
            {
                arguments.push(arg);
            } else {
                arguments.push(self.quoted_argument_in(half, arg, &operator)?);
            }
        }
        clauses.push((node, format!(":{operator}"), arguments));
        // Namespace loading is a compile-time operation. Preserve its original
        // span and nil result, including when it appears in a top-level do.
        self.half_syntax_mut(half).nodes[node.0].kind = NodeKind::Nil;
        Ok(())
    }
    /// Bind `spec`, a require of a `goog.*` namespace that no source
    /// provides, as a JavaScript host namespace, as upstream treats the
    /// Closure Library: `goog`, the namespace, its alias and its refers
    /// (renamed) name host paths, and nothing is loaded. The caller drops the
    /// namespace from the requires ([`Self::drop_host_namespaces`]).
    fn bind_host_namespace(&mut self, spec: &RequireSpec) -> Result<(), NamespaceCompileError> {
        let half = spec.half;
        let namespace = &spec.import.namespace;
        let node = spec.alias_node.unwrap_or(self.half_syntax(half).roots[0]);
        self.add_js_refer_in(half, node, "goog".into(), "goog".into(), &mut None)?;
        self.add_js_refer_in(half, node, namespace.clone(), namespace.clone(), &mut None)?;
        if let Some(alias) = &spec.import.alias {
            self.add_js_refer_in(half, node, alias.clone(), namespace.clone(), &mut None)?;
        }
        for original in &spec.import.refers {
            let local = spec
                .renames
                .iter()
                .find(|(from, _)| from == original)
                .map_or_else(|| original.clone(), |(_, to)| to.clone());
            self.add_js_refer_in(
                half,
                node,
                local,
                format!("{namespace}.{original}"),
                &mut None,
            )?;
        }
        Ok(())
    }
    /// Drop the host namespaces `hosts` binds ([`Self::bind_host_namespace`])
    /// from the requires, aliases and libspecs: they load nothing.
    fn drop_host_namespaces(&mut self, hosts: &[String]) {
        if hosts.is_empty() {
            return;
        }
        // The spans are those of the last requires: an `ns*` adds its own
        // to the requires of its namespace's context, which have none.
        let unspanned = self.requires.len() - self.require_spans.len();
        let mut spans = std::mem::take(&mut self.require_spans).into_iter();
        let mut index = 0;
        self.requires.retain(|name| {
            let span = (index >= unspanned).then(|| spans.next()).flatten();
            index += 1;
            let kept = !hosts.contains(name);
            if let Some(span) = span.filter(|_| kept) {
                self.require_spans.push(span);
            }
            kept
        });
        self.aliases.retain(|(_, target)| !hosts.contains(target));
        self.runtime_specs
            .retain(|spec| !hosts.contains(&spec.import.namespace));
    }
    /// In a session's directive, bind each `goog.*` libspec for which
    /// `hosted` says no source provides it as a host namespace, as
    /// [`Loader`] does for a source's header.
    fn bind_session_hosts(
        &mut self,
        hosted: &mut dyn FnMut(&str, &str) -> bool,
    ) -> Result<(), NamespaceCompileError> {
        let mut hosts = Vec::new();
        for spec in std::mem::take(&mut self.runtime_specs) {
            let namespace = &spec.import.namespace;
            if namespace.starts_with("goog.")
                && (hosts.contains(namespace) || hosted(namespace, &self.name))
            {
                self.bind_host_namespace(&spec)?;
                if !hosts.contains(namespace) {
                    hosts.push(namespace.clone());
                }
            }
            self.runtime_specs.push(spec);
        }
        self.drop_host_namespaces(&hosts);
        // A `clojure.X` require no source provides resolves to `cljs.X` as
        // the loader resolves it ([`clojure_fallback`]).
        let mut rewrites = Vec::new();
        let mut stale = Vec::new();
        for dependency in &mut self.requires {
            if let Some(rewritten) =
                clojure_fallback(dependency, &mut |namespace| !hosted(namespace, &self.name))
            {
                rewrites.push((dependency.clone(), rewritten.clone()));
                *dependency = rewritten;
            } else if let Some(suffix) = dependency.strip_prefix("clojure.") {
                // A source that appeared since an earlier fallback wins.
                stale.push((dependency.clone(), format!("cljs.{suffix}")));
            }
        }
        self.aliases.retain(|pair| !stale.contains(pair));
        for (written, rewritten) in &rewrites {
            self.rewrite_clojure_require(written, rewritten);
        }
        Ok(())
    }
    /// Make `rewritten`, the `cljs.*` namespace a require of `written`
    /// resolved to, the target of the libspecs and aliases that named
    /// `written`, which itself becomes an alias of `rewritten`, so both
    /// qualifiers resolve. The requires are already rewritten.
    fn rewrite_clojure_require(&mut self, written: &str, rewritten: &str) {
        for (_, target) in &mut self.aliases {
            if target == written {
                *target = rewritten.to_owned();
            }
        }
        if !self
            .aliases
            .iter()
            .any(|(alias, target)| alias == written && target == rewritten)
        {
            self.aliases
                .push((written.to_owned(), rewritten.to_owned()));
        }
        for spec in &mut self.runtime_specs {
            if spec.import.namespace == written {
                spec.import.namespace = rewritten.to_owned();
            }
        }
    }
    fn add_js_refer_in(
        &mut self,
        half: SourceHalf,
        node: NodeId,
        local: String,
        path: String,
        origins: &mut Option<HeaderOrigins>,
    ) -> Result<(), NamespaceCompileError> {
        self.add_js_target_in(half, node, local, JsRefer::Global(path), origins)
    }
    fn add_js_target_in(
        &mut self,
        half: SourceHalf,
        node: NodeId,
        local: String,
        target: JsRefer,
        origins: &mut Option<HeaderOrigins>,
    ) -> Result<(), NamespaceCompileError> {
        if let Some((_, previous)) = self
            .resolution
            .js_refers
            .iter()
            .find(|(name, _)| name == &local)
        {
            if previous == &target {
                return Ok(());
            }
            if let Some(origins) = origins.as_ref()
                && let Some((prev_half, prev_span)) = origins.js_refers.get(&local)
                && *prev_half != half
            {
                let span = self.half_syntax(half).nodes[node.0].span.clone();
                let first = self.format_location(*prev_half, prev_span);
                let second = self.format_location(half, &span);
                return Err(self.error_at_half(
                    half,
                    span,
                    format!("conflicting global refer {local}: bound at {first} and at {second}"),
                ));
            }
            return Err(self.error_in(half, node, format!("conflicting global refer: {local}")));
        }
        if let Some(origins) = origins.as_mut() {
            let span = self.half_syntax(half).nodes[node.0].span.clone();
            origins
                .js_refers
                .entry(local.clone())
                .or_insert((half, span));
        }
        self.resolution.js_refers.push((local, target));
        Ok(())
    }
    /// Bind a package's alias, referred exports and default export. The host
    /// loads the package; nothing is added to the namespace dependency graph.
    fn add_package_in(
        &mut self,
        half: SourceHalf,
        node: NodeId,
        spec: RequireSpec,
        origins: &mut Option<HeaderOrigins>,
    ) -> Result<(), NamespaceCompileError> {
        let package = spec.import.namespace;
        let side_effect =
            spec.import.alias.is_none() && spec.import.refers.is_empty() && spec.default.is_none();
        if !side_effect || half == SourceHalf::Runtime {
            self.resolution
                .packages
                .push(crate::analyzer::PackageRequire {
                    name: package.clone(),
                    side_effect,
                });
        }
        if side_effect {
            match (half, &mut self.compile_half) {
                (SourceHalf::CompileTime, Some(cljc)) => {
                    cljc.inert_packages.push((package, spec.span));
                }
                _ => self.inert_packages.push((package, spec.span)),
            }
            return Ok(());
        }
        if let Some(alias) = spec.import.alias {
            let alias_node = spec.alias_node.unwrap_or(node);
            if let Some((_, prev_ns)) = self.aliases.iter().find(|(existing, _)| existing == &alias)
            {
                if let Some(origins) = origins.as_ref()
                    && let Some((prev_half, prev_span, _)) = origins.aliases.get(&alias)
                    && *prev_half != half
                {
                    let span = self.half_syntax(half).nodes[alias_node.0].span.clone();
                    let first = self.format_location(*prev_half, prev_span);
                    let second = self.format_location(half, &span);
                    return Err(self.error_at_half(
                        half,
                        span,
                        format!(
                            "conflicting namespace alias {alias}: bound to {prev_ns} at {first} and to \"{package}\" at {second}"
                        ),
                    ));
                }
                return Err(self.error_in(
                    half,
                    alias_node,
                    format!("duplicate or conflicting namespace alias: {alias}"),
                ));
            }
            self.add_js_target_in(
                half,
                alias_node,
                alias,
                JsRefer::Package(package.clone(), None),
                origins,
            )?;
        }
        if let Some(local) = spec.default {
            self.add_js_target_in(
                half,
                node,
                local,
                JsRefer::Package(package.clone(), Some("default".into())),
                origins,
            )?;
        }
        for original in spec.import.refers {
            let local = spec
                .renames
                .iter()
                .find(|(from, _)| from == &original)
                .map_or_else(|| original.clone(), |(_, to)| to.clone());
            let member = crate::analyzer::munge_js_member(&original);
            self.add_js_target_in(
                half,
                node,
                local,
                JsRefer::Package(package.clone(), Some(member)),
                origins,
            )?;
        }
        Ok(())
    }
    fn validate_ns_header_in(
        &self,
        half: SourceHalf,
    ) -> Result<(NodeId, Vec<NodeId>, Range<usize>), NamespaceCompileError> {
        let Some(&root) = self.half_syntax(half).roots.first() else {
            return Err(self.error_at_half(
                half,
                0..0,
                "namespace source must begin with (ns NAME ...)",
            ));
        };
        let forms = self
            .collection_in(half, root, CollectionKind::List)
            .filter(|xs| xs.first().and_then(|&n| self.symbol_in(half, n)) == Some("ns"))
            .ok_or_else(|| {
                self.error_in(half, root, "namespace source must begin with (ns NAME ...)")
            })?
            .to_vec();
        let mut declared = *forms
            .get(1)
            .ok_or_else(|| self.error_in(half, root, "ns requires a namespace name"))?;
        while let NodeKind::Metadata { target, .. } = self.half_syntax(half).nodes[declared.0].kind
        {
            declared = target;
        }
        let name = self
            .symbol_in(half, declared)
            .filter(|n| valid_namespace(n))
            .ok_or_else(|| {
                self.error_in(
                    half,
                    declared,
                    "namespace must use dot-separated ASCII names; js is reserved",
                )
            })?;
        if name != self.name {
            return Err(self.error_in(
                half,
                declared,
                format!(
                    "declared namespace {name} does not match requested namespace {}",
                    self.name
                ),
            ));
        }
        let name_span = self.half_syntax(half).nodes[declared.0].span.clone();
        Ok((root, forms, name_span))
    }
    fn read_header(&mut self) -> Result<Option<HeaderOrigins>, NamespaceCompileError> {
        if self.compile_half.is_some() {
            let (cljc_root, cljc_forms, _) = self.validate_ns_header_in(SourceHalf::CompileTime)?;
            let mut cljc_clauses = self.header_clauses_in(SourceHalf::CompileTime, &cljc_forms)?;
            let cljc_rest = self.half_syntax(SourceHalf::CompileTime).roots[1..].to_vec();
            for node in cljc_rest {
                self.top_level_clauses_in(SourceHalf::CompileTime, node, &mut cljc_clauses)?;
            }

            let (rt_root, rt_forms, rt_name_span) =
                self.validate_ns_header_in(SourceHalf::Runtime)?;
            self.name_span = rt_name_span;
            let mut rt_clauses = self.header_clauses_in(SourceHalf::Runtime, &rt_forms)?;
            let rt_rest = self.syntax.roots[1..].to_vec();
            for node in rt_rest {
                self.top_level_clauses_in(SourceHalf::Runtime, node, &mut rt_clauses)?;
            }

            let mut origins = Some(HeaderOrigins::default());
            self.read_clauses_in(
                SourceHalf::CompileTime,
                cljc_root,
                cljc_clauses,
                &mut origins,
            )?;
            self.read_clauses_in(SourceHalf::Runtime, rt_root, rt_clauses, &mut origins)?;
            self.check_alias_qualifier_conflicts(SourceHalf::Runtime, rt_root, origins.as_ref())?;
            return Ok(origins);
        }
        let (root, forms, name_span) = self.validate_ns_header_in(SourceHalf::Runtime)?;
        self.name_span = name_span;
        let mut clauses = self.header_clauses_in(SourceHalf::Runtime, &forms)?;
        for &node in &self.syntax.roots[1..].to_vec() {
            self.top_level_clauses_in(SourceHalf::Runtime, node, &mut clauses)?;
        }
        self.read_clauses_in(SourceHalf::Runtime, root, clauses, &mut None)?;
        self.check_alias_qualifier_conflicts(SourceHalf::Runtime, root, None)?;
        Ok(None)
    }
    /// The clauses of the `ns` form `forms` after its name, docstring and
    /// attribute map, each kind at most once. A clause is a list or, as
    /// upstream's ns parser destructures either, a vector: the shape
    /// `#?@(:cljs [[:require ...]])` splices in.
    #[allow(clippy::type_complexity)]
    fn header_clauses(
        &self,
        forms: &[NodeId],
    ) -> Result<Vec<(NodeId, String, Vec<NodeId>)>, NamespaceCompileError> {
        self.header_clauses_in(SourceHalf::Runtime, forms)
    }
    #[allow(clippy::type_complexity)]
    fn header_clauses_in(
        &self,
        half: SourceHalf,
        forms: &[NodeId],
    ) -> Result<Vec<(NodeId, String, Vec<NodeId>)>, NamespaceCompileError> {
        let syntax = self.half_syntax(half);
        let mut offset = 2;
        if forms
            .get(offset)
            .is_some_and(|id| matches!(syntax.nodes[id.0].kind, NodeKind::String(_)))
        {
            offset += 1;
        }
        if forms
            .get(offset)
            .is_some_and(|&id| self.collection_in(half, id, CollectionKind::Map).is_some())
        {
            offset += 1;
        }
        let mut seen = std::collections::HashSet::new();
        let mut clauses = Vec::new();
        for &clause in forms.iter().skip(offset) {
            // Metadata the reader attached to a clause is ignored, as upstream.
            let mut clause = clause;
            while let NodeKind::Metadata { target, .. } = syntax.nodes[clause.0].kind {
                clause = target;
            }
            let parts = self
                .collection_in(half, clause, CollectionKind::List)
                .or_else(|| self.collection_in(half, clause, CollectionKind::Vector))
                .ok_or_else(|| self.error_in(half, clause, "unsupported namespace clause"))?
                .to_vec();
            let kind = parts
                .first()
                .map(|&id| self.text_in(half, id))
                .unwrap_or("")
                .to_owned();
            if !seen.insert(kind.clone()) {
                return Err(self.error_in(
                    half,
                    clause,
                    format!("only one {kind} clause is allowed per namespace"),
                ));
            }
            clauses.push((clause, kind, parts.get(1..).unwrap_or_default().to_vec()));
        }
        Ok(clauses)
    }
    fn read_clauses(
        &mut self,
        root: NodeId,
        clauses: Vec<(NodeId, String, Vec<NodeId>)>,
    ) -> Result<(), NamespaceCompileError> {
        self.read_clauses_in(SourceHalf::Runtime, root, clauses, &mut None)?;
        self.check_alias_qualifier_conflicts(SourceHalf::Runtime, root, None)
    }
    fn read_clauses_in(
        &mut self,
        half: SourceHalf,
        _root: NodeId,
        clauses: Vec<(NodeId, String, Vec<NodeId>)>,
        origins: &mut Option<HeaderOrigins>,
    ) -> Result<(), NamespaceCompileError> {
        for (clause, kind, arguments) in clauses {
            // Existing readers use a head slot; its spelling is irrelevant here.
            let mut parts = vec![clause];
            parts.extend(arguments);
            match kind.as_str() {
                ":require-global" => {
                    for spec in &parts[1..] {
                        let parsed = self.read_spec_in(half, *spec, false)?;
                        if parsed.package {
                            return Err(self.error_in(
                                half,
                                *spec,
                                "require-global expects a global name symbol; require JavaScript packages with :require",
                            ));
                        }
                        if parsed.alias_only {
                            return Err(self.error_in(
                                half,
                                *spec,
                                "require-global supports :as, :refer, and :rename",
                            ));
                        }
                        let namespace = parsed.import.namespace;
                        self.add_js_refer_in(
                            half,
                            *spec,
                            namespace.clone(),
                            namespace.clone(),
                            origins,
                        )?;
                        if let Some(alias) = parsed.import.alias {
                            self.add_js_refer_in(half, *spec, alias, namespace.clone(), origins)?;
                        }
                        for original in parsed.import.refers {
                            let local = parsed
                                .renames
                                .iter()
                                .find(|(from, _)| from == &original)
                                .map_or_else(|| original.clone(), |(_, to)| to.clone());
                            self.add_js_refer_in(
                                half,
                                *spec,
                                local,
                                format!("{namespace}.{original}"),
                                origins,
                            )?;
                        }
                    }
                }
                ":import" => {
                    for &spec in &parts[1..] {
                        let imported = if let Some(name) = self.symbol_in(half, spec) {
                            vec![name.to_owned()]
                        } else {
                            let names = self
                                .collection_in(half, spec, CollectionKind::Vector)
                                .or_else(|| self.collection_in(half, spec, CollectionKind::List))
                                .filter(|names| !names.is_empty())
                                .ok_or_else(|| {
                                    self.error_in(
                                        half,
                                        spec,
                                        "import expects a symbol or [namespace constructors]",
                                    )
                                })?;
                            let namespace = self
                                .symbol_in(half, names[0])
                                .filter(|name| valid_namespace(name))
                                .ok_or_else(|| {
                                    self.error_in(
                                        half,
                                        names[0],
                                        "import namespace must be a symbol",
                                    )
                                })?;
                            names[1..]
                                .iter()
                                .map(|&name| {
                                    Ok(format!(
                                        "{namespace}.{}",
                                        self.simple_symbol_in(half, name)?
                                    ))
                                })
                                .collect::<Result<Vec<_>, NamespaceCompileError>>()?
                        };
                        for qualified in imported {
                            if !valid_namespace(&qualified) {
                                return Err(self.error_in(
                                    half,
                                    spec,
                                    "import name must be a dotted symbol",
                                ));
                            }
                            // Upstream ignores a bare namespace import such as goog.
                            let Some((_, local)) = qualified.rsplit_once('.') else {
                                continue;
                            };
                            self.add_js_refer_in(
                                half,
                                spec,
                                local.to_owned(),
                                qualified.clone(),
                                origins,
                            )?;
                            self.add_js_refer_in(
                                half,
                                spec,
                                qualified.clone(),
                                qualified.clone(),
                                origins,
                            )?;
                            let import_pair = (local.to_owned(), qualified);
                            if !self.namespace_imports.contains(&import_pair) {
                                self.namespace_imports.push(import_pair);
                            }
                        }
                    }
                }
                ":refer-global" => {
                    if parts.len().is_multiple_of(2) {
                        return Err(self.error_in(
                            half,
                            clause,
                            ":refer-global options need values",
                        ));
                    }
                    let mut names = None;
                    let mut renames = Vec::new();
                    let mut options = std::collections::HashSet::new();
                    for pair in parts[1..].as_chunks::<2>().0 {
                        let option = self.text_in(half, pair[0]);
                        if !options.insert(option.to_owned()) {
                            return Err(self.error_in(
                                half,
                                pair[0],
                                "duplicate :refer-global option",
                            ));
                        }
                        match option {
                            ":only" => names = Some(self.names_in(half, pair[1])?),
                            ":rename" => renames = self.renames_in(half, pair[1])?,
                            _ => {
                                return Err(self.error_in(
                                    half,
                                    pair[0],
                                    ":refer-global supports :only and :rename",
                                ));
                            }
                        }
                    }
                    let names = names.ok_or_else(|| {
                        self.error_in(half, clause, ":refer-global requires :only")
                    })?;
                    if renames
                        .iter()
                        .any(|(original, _)| !names.contains(original))
                    {
                        return Err(self.error_in(
                            half,
                            clause,
                            ":refer-global rename requires a referred name",
                        ));
                    }
                    for original in names {
                        let local = renames
                            .iter()
                            .find(|(name, _)| name == &original)
                            .map_or_else(|| original.clone(), |(_, local)| local.clone());
                        let target = JsRefer::Global(original);
                        if let Some((_, existing)) = self
                            .resolution
                            .js_refers
                            .iter()
                            .find(|(name, _)| name == &local)
                        {
                            if let Some(origins) = origins.as_ref()
                                && let Some((prev_half, prev_span)) = origins.js_refers.get(&local)
                                && *prev_half != half
                            {
                                if existing == &target {
                                    continue;
                                }
                                let span = self.half_syntax(half).nodes[clause.0].span.clone();
                                let first = self.format_location(*prev_half, prev_span);
                                let second = self.format_location(half, &span);
                                return Err(self.error_at_half(
                                    half,
                                    span,
                                    format!(
                                        "conflicting global refer {local}: bound at {first} and at {second}"
                                    ),
                                ));
                            }
                            return Err(self.error_in(half, clause, "duplicate global refer"));
                        }
                        if let Some(origins) = origins.as_mut() {
                            let span = self.half_syntax(half).nodes[clause.0].span.clone();
                            origins
                                .js_refers
                                .entry(local.clone())
                                .or_insert((half, span));
                        }
                        self.resolution.js_refers.push((local, target));
                    }
                }
                ":refer-clojure" => {
                    if parts.len().is_multiple_of(2) {
                        return Err(self.error_in(
                            half,
                            clause,
                            ":refer-clojure options need values",
                        ));
                    }
                    let mut options = std::collections::HashSet::new();
                    for pair in parts[1..].as_chunks::<2>().0.iter() {
                        let option = self.text_in(half, pair[0]);
                        if !options.insert(option.to_owned()) {
                            return Err(self.error_in(
                                half,
                                clause,
                                "duplicate :refer-clojure option",
                            ));
                        }
                        match option {
                            ":exclude" => {
                                for name in self.names_in(half, pair[1])? {
                                    if !self.resolution.excludes.contains(&name) {
                                        self.resolution.excludes.push(name);
                                    }
                                }
                            }
                            ":rename" => {
                                let rename_span =
                                    self.half_syntax(half).nodes[pair[1].0].span.clone();
                                for (original, local) in self.renames_in(half, pair[1])? {
                                    if !self.resolution.excludes.contains(&original) {
                                        self.resolution.excludes.push(original.clone());
                                    }
                                    let entry =
                                        (local.clone(), "cljs.core".into(), original.clone());
                                    if self.resolution.refers.contains(&entry) {
                                        continue;
                                    }
                                    if let Some(origins) = origins.as_ref()
                                        && let Some((prev_half, prev_span, prev_orig)) =
                                            origins.core_refers.get(&local)
                                        && *prev_half != half
                                    {
                                        let first = self.format_location(*prev_half, prev_span);
                                        let second = self.format_location(half, &rename_span);
                                        return Err(self.error_at_half(
                                            half,
                                            rename_span,
                                            format!(
                                                "conflicting refer {local}: refers to cljs.core/{prev_orig} at {first} and to cljs.core/{original} at {second}"
                                            ),
                                        ));
                                    }
                                    if let Some(origins) = origins.as_mut() {
                                        origins.core_refers.entry(local).or_insert((
                                            half,
                                            rename_span.clone(),
                                            original,
                                        ));
                                        self.resolution
                                            .refer_origins
                                            .push((half, rename_span.clone()));
                                    }
                                    self.resolution.refers.push(entry);
                                }
                            }
                            _ => {
                                return Err(self.error_in(
                                    half,
                                    clause,
                                    "unsupported :refer-clojure option; use :exclude or :rename",
                                ));
                            }
                        }
                    }
                }
                ":require-macros" | ":use-macros" => {
                    return Err(self.error_in(half, clause, format!("{kind} is retired; import macros and functions with ordinary :require from .lcljs/.cljs/.cljc sources")));
                }
                ":require" | ":use" => {
                    for spec in parts.into_iter().skip(1) {
                        let parsed = self.read_spec_in(half, spec, kind == ":use")?;
                        if parsed.package && !parsed.alias_only {
                            self.add_package_in(half, spec, parsed, origins)?;
                            continue;
                        }
                        if let Some(alias) = &parsed.import.alias {
                            let alias_node = parsed.alias_node.unwrap_or(spec);
                            let alias_span =
                                self.half_syntax(half).nodes[alias_node.0].span.clone();
                            if let Some((_, JsRefer::Package(prev_pkg, _))) =
                                self.resolution.js_refers.iter().find(|(local, target)| {
                                    local == alias && matches!(target, JsRefer::Package(..))
                                })
                            {
                                if let Some(origins) = origins.as_ref()
                                    && let Some((prev_half, prev_span)) =
                                        origins.js_refers.get(alias)
                                    && *prev_half != half
                                {
                                    let first = self.format_location(*prev_half, prev_span);
                                    let second = self.format_location(half, &alias_span);
                                    return Err(self.error_at_half(
                                        half,
                                        alias_span,
                                        format!(
                                            "conflicting namespace alias {alias}: bound to \"{prev_pkg}\" at {first} and to {} at {second}",
                                            parsed.import.namespace
                                        ),
                                    ));
                                }
                                return Err(self.error_in(
                                    half,
                                    alias_node,
                                    format!("duplicate or conflicting namespace alias: {alias}"),
                                ));
                            }
                            if let Some((_, previous)) =
                                self.aliases.iter().find(|(existing, _)| existing == alias)
                            {
                                // Or the `cljs.X` an earlier directive
                                // resolved this `clojure.X` to.
                                let rewritten = self.aliases.iter().any(|(written, target)| {
                                    written == &parsed.import.namespace && target == previous
                                });
                                if previous != &parsed.import.namespace && !rewritten {
                                    if let Some(origins) = origins.as_ref()
                                        && let Some((prev_half, prev_span, prev_ns)) =
                                            origins.aliases.get(alias)
                                        && *prev_half != half
                                    {
                                        let first = self.format_location(*prev_half, prev_span);
                                        let second = self.format_location(half, &alias_span);
                                        return Err(self.error_at_half(
                                            half,
                                            alias_span,
                                            format!(
                                                "conflicting namespace alias {alias}: bound to {prev_ns} at {first} and to {} at {second}",
                                                parsed.import.namespace
                                            ),
                                        ));
                                    }
                                    return Err(self.error_in(
                                        half,
                                        alias_node,
                                        format!(
                                            "duplicate or conflicting namespace alias: {alias}"
                                        ),
                                    ));
                                }
                            } else {
                                if let Some(origins) = origins.as_mut() {
                                    origins.aliases.insert(
                                        alias.clone(),
                                        (half, alias_span, parsed.import.namespace.clone()),
                                    );
                                }
                                self.aliases
                                    .push((alias.clone(), parsed.import.namespace.clone()));
                            }
                        }
                        // In a two-file namespace, a require of the namespace
                        // itself in either half is dropped (a namespace does
                        // not depend on itself).
                        if !parsed.package
                            && self.compile_half.is_some()
                            && parsed.import.namespace == self.name
                        {
                            continue;
                        }
                        if !parsed.alias_only {
                            if self.runtime_specs.iter().any(|existing| {
                                existing.import == parsed.import
                                    && existing.renames == parsed.renames
                            }) {
                                continue;
                            }
                            if let Some(origins) = origins.as_mut() {
                                origins
                                    .requires
                                    .entry(parsed.import.namespace.clone())
                                    .or_insert((half, parsed.span.clone()));
                            }
                            self.requires.push(parsed.import.namespace.clone());
                            self.require_spans.push((half, parsed.span.clone()));
                            self.runtime_specs.push(parsed);
                        }
                    }
                }
                _ => return Err(self.error_in(half, clause, "unsupported namespace clause")),
            }
        }
        Ok(())
    }
    fn check_alias_qualifier_conflicts(
        &self,
        default_half: SourceHalf,
        root: NodeId,
        origins: Option<&HeaderOrigins>,
    ) -> Result<(), NamespaceCompileError> {
        for (alias, target) in &self.aliases {
            // A `clojure.X` an earlier directive resolved to `cljs.X`
            // ([`clojure_fallback`]) names `cljs.X` again when required again.
            let rewrite = alias
                .strip_prefix("clojure.")
                .is_some_and(|suffix| target.strip_prefix("cljs.") == Some(suffix));
            if alias != target
                && !rewrite
                && (alias == &self.name
                    || self.requires.contains(alias)
                    || matches!(alias.as_str(), "cljs.core" | "clojure.core"))
            {
                if let Some(origins) = origins
                    && let Some((alias_half, alias_span, _)) = origins.aliases.get(alias)
                {
                    if let Some((req_half, req_span)) = origins.requires.get(alias)
                        && alias_half != req_half
                    {
                        let first = self.format_location(*alias_half, alias_span);
                        let second = self.format_location(*req_half, req_span);
                        return Err(self.error_at_half(
                            *req_half,
                            req_span.clone(),
                            format!(
                                "namespace alias {alias} conflicts with namespace qualifier {alias}: alias at {first}, require at {second}"
                            ),
                        ));
                    }
                    return Err(self.error_at_half(
                        *alias_half,
                        alias_span.clone(),
                        format!(
                            "namespace alias {alias} conflicts with namespace qualifier {alias}"
                        ),
                    ));
                }
                let syntax = self.half_syntax(default_half);
                let (_, source) = self.half_path_source(default_half);
                let node = syntax
                    .nodes
                    .iter()
                    .enumerate()
                    .rev()
                    .find(|(_, n)| {
                        n.span.end <= syntax.nodes[root.0].span.end
                            && matches!(n.kind, NodeKind::Symbol)
                            && &source[n.span.clone()] == alias
                    })
                    .map(|(i, _)| NodeId(i))
                    .unwrap_or(root);
                return Err(self.error_in(
                    default_half,
                    node,
                    format!("namespace alias {alias} conflicts with namespace qualifier {alias}"),
                ));
            }
        }
        Ok(())
    }
    /// After `clojure_fallback` rewrites in `parse_source`, verify that the
    /// two halves of a two-file namespace do not refer the same local name
    /// from two different namespaces (or two different Vars), reporting both
    /// files and positions when they do.
    fn validate_two_file_refers(
        &self,
        origins: &HeaderOrigins,
    ) -> Result<(), NamespaceCompileError> {
        let mut seen: HashMap<String, (SourceHalf, Range<usize>, String, String)> = HashMap::new();
        for (local, (half, span, original)) in &origins.core_refers {
            seen.insert(
                local.clone(),
                (*half, span.clone(), "cljs.core".into(), original.clone()),
            );
        }
        for spec in &self.runtime_specs {
            for original in &spec.import.refers {
                let local = spec
                    .renames
                    .iter()
                    .find(|(from, _)| from == original)
                    .map_or(original, |(_, to)| to);
                if let Some((prev_half, prev_span, prev_ns, prev_orig)) = seen.get(local) {
                    if prev_ns == &spec.import.namespace && prev_orig == original {
                        continue;
                    }
                    if *prev_half != spec.half {
                        let first = self.format_location(*prev_half, prev_span);
                        let second = self.format_location(spec.half, &spec.span);
                        return Err(self.error_at_half(
                            spec.half,
                            spec.span.clone(),
                            format!(
                                "conflicting refer {local}: refers to {prev_ns}/{prev_orig} at {first} and to {}/{original} at {second}",
                                spec.import.namespace
                            ),
                        ));
                    }
                } else {
                    seen.insert(
                        local.clone(),
                        (
                            spec.half,
                            spec.span.clone(),
                            spec.import.namespace.clone(),
                            original.clone(),
                        ),
                    );
                }
            }
        }
        Ok(())
    }
}

/// A validated source directive, staged until the session has loaded its dependencies.
pub(crate) struct SessionNamespaceDirective {
    pub aliases: Vec<(String, String)>,
    pub requires: Vec<String>,
    pub resolution: crate::analyzer::NamespaceResolution,
    pub imports: Vec<MacroImport>,
    pub namespace_imports: Vec<(String, String)>,
    /// Whether the directive replaces the namespace's context, as an `ns`
    /// form does, instead of adding to it, as `ns*` does.
    pub replaces: bool,
    /// The warnings about the directive's header and libspecs, as
    /// `compile --entry` reports them before a namespace's body.
    pub warnings: Vec<AnalysisWarning>,
    /// The namespace's symbol with its metadata (name metadata, docstring
    /// and attribute map) and its docstring, which macros read in `&env`,
    /// for an `ns` form that has any; the session sets it.
    pub symbol: Option<(
        crate::compiler_data::Datum,
        Option<crate::compiler_data::Datum>,
    )>,
}

/// The directive `form` as a namespace source's syntax tree and root, and
/// whether its positions are the source's. A form read from source text is
/// that text read again, the reader conditionals of a `.lcljs` or `.cljc`
/// source selected and metadata on the form skipped, once it reads as the same
/// data in `namespace`. Any other form, as one built from data, is its data
/// written as text: positions in it are not the source's.
fn session_syntax(
    form: &crate::compiler_data::Form,
    namespace: &str,
) -> Result<(NamespaceSource, NodeId, bool), NamespaceCompileError> {
    let span = form.span();
    let name = span.source().name();
    let reader_conditionals = allows_reader_conditionals(name);
    let read = (form.node().origin == crate::compiler_data::Origin::Source)
        .then(|| {
            let source = span.source().text();
            let mut parser =
                crate::Parser::at_offset(source, span.bytes().start).retaining_discards();
            let root = parser.read_form().ok()??;
            let mut discards = parser.discarded().to_vec();
            let mut syntax = SyntaxTree {
                nodes: parser.into_nodes(),
                roots: vec![root],
            };
            if syntax.nodes[root.0].span != span.bytes() {
                return None;
            }
            if reader_conditionals {
                crate::compiler_reader::select_cljs(source, &mut syntax, &mut discards).ok()?;
            }
            let view = crate::compiler_reader::NamespaceView::new(namespace, span.source());
            let lowered =
                crate::compiler_reader::lower_form(span.source(), &syntax, root, &view, &discards)
                    .ok()?;
            lowered
                .data()
                .value_eq(&form.data())
                .then(|| (source.to_owned(), syntax, root))
        })
        .flatten();
    let from_source = read.is_some();
    let (text, syntax, mut root) = match read {
        Some(read) => read,
        None => {
            let text =
                String::from_utf16_lossy(&crate::compiler_data::diagnostic_text(&form.data()));
            let mut parser = crate::Parser::new(&text);
            let root = parser.read_form().ok().flatten().ok_or_else(|| {
                NamespaceCompileError::new("the directive's data cannot be read as source text")
            })?;
            let syntax = SyntaxTree {
                nodes: parser.into_nodes(),
                roots: vec![root],
            };
            (text, syntax, root)
        }
    };
    while let NodeKind::Metadata { target, .. } = syntax.nodes[root.0].kind {
        root = target;
    }
    let file = NamespaceSource {
        name: String::new(),
        name_span: 0..0,
        path: name.into(),
        source: std::sync::Arc::new(text),
        syntax: std::sync::Arc::new(syntax),
        compile_half: None,
        aliases: vec![],
        requires: vec![],
        require_spans: vec![],
        runtime_specs: vec![],
        namespace_imports: vec![],
        resolution: crate::analyzer::NamespaceResolution {
            source_name: Some(name.into()),
            reader_conditionals,
            ..Default::default()
        },
        warning_mode: false,
        inert_packages: vec![],
        reader_warnings: vec![],
    };
    Ok((file, root, from_source))
}

/// What is reported about a directive read by [`session_syntax`], located
/// at the whole form where its positions are not the source's: an error
/// without a position, and warnings at the form's span.
fn session_located<T>(
    form: &crate::compiler_data::Form,
    from_source: bool,
    result: Result<(T, SessionNamespaceDirective), NamespaceCompileError>,
) -> Result<(T, SessionNamespaceDirective), NamespaceCompileError> {
    if from_source {
        return result;
    }
    let (value, mut staged) = result.map_err(|error| NamespaceCompileError::new(error.message))?;
    for warning in &mut staged.warnings {
        warning.span = form.span().bytes();
    }
    Ok((value, staged))
}

/// A session's `ns` form, read as `compile --entry` reads a namespace source's
/// header: its name (with metadata), docstring, attribute map and clauses,
/// each clause once, from a fresh context, since an `ns` form declares all
/// of its namespace's requires, as upstream's replaces them. The name may be
/// any symbol without a namespace, as `in-ns` takes, where a source file's
/// is ASCII. Returns the declared namespace and the staged directive. With
/// `warning_mode`, `[lib :as js]` is a warning, and so is a single-segment
/// name, as in `compile --warnings`. `namespace` is the current one.
/// A `goog.*` libspec for which `hosted` says that no source provides it
/// binds a host namespace and imports nothing, as `compile --entry` binds it.
pub(crate) fn session_ns(
    form: &crate::compiler_data::Form,
    namespace: &str,
    warning_mode: bool,
    hosted: &mut dyn FnMut(&str, &str) -> bool,
) -> Result<(String, SessionNamespaceDirective), NamespaceCompileError> {
    let (mut file, root, from_source) = session_syntax(form, namespace)?;
    file.warning_mode = warning_mode;
    let mut read = || {
        let forms = file
            .collection(root, CollectionKind::List)
            .ok_or_else(|| file.error(root, "ns requires a list"))?
            .to_vec();
        let mut declared = *forms
            .get(1)
            .ok_or_else(|| file.error(root, "ns requires a namespace name"))?;
        while let NodeKind::Metadata { target, .. } = file.syntax.nodes[declared.0].kind {
            declared = target;
        }
        file.name = file
            .symbol(declared)
            .filter(|name| !name.contains('/') && *name != "js")
            .ok_or_else(|| file.error(declared, "ns requires a namespace symbol; js is reserved"))?
            .to_owned();
        file.name_span = file.syntax.nodes[declared.0].span.clone();
        let clauses = file.header_clauses(&forms)?;
        file.read_clauses(root, clauses)?;
        file.bind_session_hosts(hosted)?;
        Ok(file.name.clone())
    };
    let result = read().and_then(|name| Ok((name, session_directive(file, root, true)?)));
    session_located(form, from_source, result)
}

/// A session's `ns*` form, in `namespace` with its current context, which the
/// directive adds to. With `warning_mode`, `[lib :as js]` is a warning.
/// `hosted` is [`session_ns`]'s.
pub(crate) fn session_nsstar(
    form: &crate::compiler_data::Form,
    namespace: &str,
    aliases: &[(String, String)],
    requires: &[String],
    resolution: &crate::analyzer::NamespaceResolution,
    warning_mode: bool,
    hosted: &mut dyn FnMut(&str, &str) -> bool,
) -> Result<SessionNamespaceDirective, NamespaceCompileError> {
    let (mut file, root, from_source) = session_syntax(form, namespace)?;
    file.name = namespace.into();
    file.aliases = aliases.to_vec();
    file.requires = requires.to_vec();
    file.resolution = resolution.clone();
    file.warning_mode = warning_mode;
    let mut clauses = vec![];
    let result = file
        .top_level_clauses(root, &mut clauses)
        .and_then(|()| file.read_clauses(root, clauses))
        .and_then(|()| file.bind_session_hosts(hosted))
        .and_then(|()| Ok(((), session_directive(file, root, false)?)));
    Ok(session_located(form, from_source, result)?.1)
}

/// Parse and merge both `(ns ...)` headers of a two-file namespace (`cljc`
/// compile-time half plus runtime half) for a script or interactive session,
/// using the exact same rules as `compile --entry`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn session_two_file_ns(
    expected_ns: &str,
    cljc_file: &str,
    cljc_source: &str,
    runtime_file: &str,
    runtime_source: &str,
    warning_mode: bool,
    macros: &MacroHost,
    hosted: &mut dyn FnMut(&str, &str) -> bool,
) -> Result<SessionNamespaceDirective, NamespaceCompileError> {
    let cljc_path = PathBuf::from(cljc_file);
    let runtime_path = PathBuf::from(runtime_file);
    // Leave reader warnings to the caller's per-form reader (as `session_syntax`
    // does for single-file `ns` forms), so `staged.warnings` carries only header
    // semantic warnings and body/header reader warnings are reported once.
    let (cljc_syntax, _) = parse_file_syntax(&cljc_path, cljc_source, true, false)?;
    let reader_conditionals = allows_reader_conditionals(runtime_file);
    let (runtime_syntax, _) =
        parse_file_syntax(&runtime_path, runtime_source, reader_conditionals, false)?;
    let mut file = NamespaceSource {
        name: expected_ns.to_owned(),
        name_span: 0..0,
        path: runtime_path,
        source: std::sync::Arc::new(runtime_source.to_owned()),
        syntax: std::sync::Arc::new(runtime_syntax),
        compile_half: Some(Box::new(CompileTimeHalf {
            path: cljc_path,
            path_display: cljc_file.to_owned(),
            source: std::sync::Arc::new(cljc_source.to_owned()),
            syntax: std::sync::Arc::new(cljc_syntax),
            inert_packages: Vec::new(),
            reader_warnings: Vec::new(),
        })),
        aliases: Vec::new(),
        requires: Vec::new(),
        require_spans: Vec::new(),
        runtime_specs: Vec::new(),
        namespace_imports: Vec::new(),
        warning_mode,
        inert_packages: Vec::new(),
        reader_warnings: Vec::new(),
        resolution: crate::analyzer::NamespaceResolution {
            source_name: Some(runtime_file.to_owned()),
            reader_conditionals,
            ..Default::default()
        },
    };
    let origins = file.read_header()?;
    file.bind_session_hosts(hosted)?;
    if let Some(origins) = &origins {
        file.validate_two_file_refers(origins)?;
    }
    let rt_meta =
        extract_ns_header_meta(macros, &file, SourceHalf::Runtime).map_err(|(half, err)| {
            let message = err.to_string();
            file.error_at_half(half, err.span, message)
        })?;
    let cljc_meta =
        extract_ns_header_meta(macros, &file, SourceHalf::CompileTime).map_err(|(half, err)| {
            let message = err.to_string();
            file.error_at_half(half, err.span, message)
        })?;
    let symbol = match (rt_meta, cljc_meta) {
        (Some((name_datum, rt_has_meta, rt_metadata, rt_doc)), cljc) => {
            let c = crate::compiler_data::DataBuilder;
            let (cljc_has_meta, cljc_metadata, cljc_doc) = match cljc {
                Some((_, has_meta, metadata, doc)) => (has_meta, Some(metadata), doc),
                None => (false, None, None),
            };
            let chosen_metadata = if rt_has_meta {
                rt_metadata
            } else if cljc_has_meta {
                cljc_metadata.expect("compile-time half metadata")
            } else {
                rt_metadata
            };
            let chosen_doc = rt_doc.or(cljc_doc);
            let sym = c
                .with_meta(&name_datum, &chosen_metadata)
                .map_err(|e| NamespaceCompileError::new(e.to_string()))?;
            Some((sym, chosen_doc))
        }
        (None, Some((name_datum, _, cljc_metadata, cljc_doc))) => {
            let c = crate::compiler_data::DataBuilder;
            let sym = c
                .with_meta(&name_datum, &cljc_metadata)
                .map_err(|e| NamespaceCompileError::new(e.to_string()))?;
            Some((sym, cljc_doc))
        }
        (None, None) => None,
    };
    let root = file.syntax.roots[0];
    let mut staged = session_directive(file, root, true)?;
    staged.symbol = symbol;
    Ok(staged)
}

/// The staged directive of a read `file`: its imports with the refers they
/// bind, and its warnings.
fn session_directive(
    mut file: NamespaceSource,
    root: NodeId,
    replaces: bool,
) -> Result<SessionNamespaceDirective, NamespaceCompileError> {
    let mut imports = vec![];
    for spec in &file.runtime_specs {
        let mut import = spec.import.clone();
        import.refers.clear();
        for original in &spec.import.refers {
            let local = spec
                .renames
                .iter()
                .find(|(from, _)| from == original)
                .map_or(original, |(_, to)| to);
            let refer = (local.clone(), import.namespace.clone(), original.clone());
            if !file.resolution.refers.contains(&refer) {
                if file
                    .resolution
                    .refers
                    .iter()
                    .any(|(name, _, _)| name == local)
                {
                    return Err(
                        file.error(root, format!("duplicate or conflicting refer: {local}"))
                    );
                }
                file.resolution.refers.push(refer);
            }
            if local == original {
                import.refers.push(original.clone());
            }
        }
        imports.push(import);
    }
    let mut warnings = vec![];
    let options = AnalysisOptions {
        warning_mode: file.warning_mode,
        ..Default::default()
    };
    source_warnings(std::slice::from_ref(&file), 0, options, &mut warnings);
    // An `ns*` names no namespace.
    warnings.retain(|warning| replaces || warning.kind != "single-segment-namespace");
    Ok(SessionNamespaceDirective {
        aliases: file.aliases,
        requires: file.requires,
        resolution: file.resolution,
        imports,
        namespace_imports: file.namespace_imports,
        replaces,
        warnings,
        symbol: None,
    })
}
/// The `cljs.X` namespace a require of `dependency`, `clojure.X` other than
/// `clojure.core`, resolves to, as upstream resolves a missing `clojure.*`
/// namespace: when no source provides `clojure.X` (`provided` answers for
/// the source provider or roots, and a session's loaded namespaces) and
/// either a source provides `cljs.X` or `cljs.X` is bundled while `clojure.X`
/// is not ([`bundled_rewrite`]). The loader asks the same questions, and
/// records their lookups, in [`parse_source`].
pub(crate) fn clojure_fallback(
    dependency: &str,
    provided: &mut dyn FnMut(&str) -> bool,
) -> Option<String> {
    let suffix = dependency.strip_prefix("clojure.")?;
    if dependency == "clojure.core" || provided(dependency) {
        return None;
    }
    let rewritten = format!("cljs.{suffix}");
    (provided(&rewritten) || bundled_rewrite(dependency, &rewritten)).then_some(rewritten)
}

/// Whether a require of `written`, a `clojure.*` namespace no source
/// provides, resolves to `rewritten`, its `cljs.*` namespace, as a bundled
/// library: a bundled `written` is the library the require names.
fn bundled_rewrite(written: &str, rewritten: &str) -> bool {
    crate::compiler_libraries::source(written).is_none()
        && crate::compiler_libraries::source(rewritten).is_some()
}

pub(crate) fn valid_namespace(name: &str) -> bool {
    name != "js"
        && name.split('.').all(|part| {
            let mut bytes = part.bytes();
            matches!(bytes.next(), Some(b'a'..=b'z' | b'A'..=b'Z' | b'_'))
                && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
        })
}

/// Namespace source extensions in resolution order: each extension is tried
/// across every source root before the next.
pub(crate) const SOURCE_EXTENSIONS: &[&str] = &["lcljs", "cljs", "cljc"];

/// Whether a source named `name` (a file path or synthetic name such as
/// `<text>.cljc`) allows reader conditionals (`#?` and `#?@`).
pub(crate) fn allows_reader_conditionals(name: &str) -> bool {
    name.ends_with(".lcljs") || name.ends_with(".cljc")
}

/// Whether `path` has a source extension that allows reader conditionals.
pub(crate) fn path_allows_reader_conditionals(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext == "lcljs" || ext == "cljc")
}

#[derive(Clone, Copy)]
enum LoadState {
    Unseen,
    Loading,
    Loaded,
}

/// The bounded first-party core, emitted inside the unit: a require of it
/// loads no file.
fn core_namespace(name: &str) -> bool {
    matches!(name, "cljs.core" | "clojure.core")
}

/// A provider's answer as the loader reads it: the file name, text, and
/// optional compile-time `.cljc` half, or `None` when the provider has no
/// such namespace.
type FoundSource = (PathBuf, String, Option<Box<(PathBuf, String)>>);
type Found = Result<Option<FoundSource>, NamespaceCompileError>;

/// A provider's answer read as a [`Found`].
fn provided_source(loaded: Result<Option<SourceInput>, LoadError>) -> Found {
    match loaded {
        Ok(Some(input)) => Ok(Some((
            PathBuf::from(input.file),
            input.source,
            input
                .compile_half
                .map(|half| Box::new((PathBuf::from(half.0), half.1))),
        ))),
        Ok(None) => Ok(None),
        Err(LoadError::Provider(message)) => Err(NamespaceCompileError::new(message)),
        Err(error) => Err(NamespaceCompileError::new(error.to_string())),
    }
}

/// The file a provider's answer names, for a manifest lookup.
fn found_file(loaded: &Result<Option<SourceInput>, LoadError>) -> Option<String> {
    loaded
        .as_ref()
        .ok()
        .and_then(|input| input.as_ref().map(|input| input.file.clone()))
}

/// The compile-time `.cljc` half a provider's answer names, for a manifest
/// lookup.
fn found_compile_half(loaded: &Result<Option<SourceInput>, LoadError>) -> Option<String> {
    loaded.as_ref().ok().and_then(|input| {
        input
            .as_ref()
            .and_then(|input| input.compile_half.as_deref().map(|(file, _)| file.clone()))
    })
}

/// A require of a parsed source for the manifest: as written, its target,
/// its form and the job-numbered lookups that resolved it.
type ParsedRequire = (
    String,
    String,
    crate::dependency_manifest::RequireForm,
    Vec<u32>,
);

/// One namespace's source as its parse job made it
/// (docs/compiler-concurrency.md, "Source discovery and readiness"): read,
/// parsed whole with its discarded forms, its `.lcljs`/`.cljc` branches
/// selected and its namespace directives read, raw ones later in the file
/// included, with `file.requires` in order as its edges. Lookups are numbered
/// by the job's own provider lookups, in the order it made them.
struct ParsedSource {
    file: NamespaceSource,
    origin: crate::dependency_manifest::SourceOrigin,
    /// The lookup of the namespace itself.
    lookup: u32,
    /// Each of `file.requires` as written, with its form and the lookups
    /// that resolved it.
    forms: Vec<(String, crate::dependency_manifest::RequireForm, Vec<u32>)>,
    /// The `goog.*` requires no source provides, which `file.requires` drops:
    /// host namespaces.
    hosts: Vec<ParsedRequire>,
}

/// Parse one file (`path`, `source`), selecting reader conditionals when
/// `reader_conditionals` is true.
fn parse_file_syntax(
    path: &Path,
    source: &str,
    reader_conditionals: bool,
    warning_mode: bool,
) -> Result<(SyntaxTree, Vec<crate::compiler_reader::ReaderWarning>), NamespaceCompileError> {
    let mut parser = crate::Parser::new(source).retaining_discards();
    let mut roots = Vec::new();
    while let Some(root) = parser.read_form().map_err(|error| {
        NamespaceCompileError::new(error.to_string()).at(path, source, error.span)
    })? {
        roots.push(root);
    }
    let mut discards = parser.discarded().to_vec();
    let mut syntax = SyntaxTree {
        nodes: parser.into_nodes(),
        roots,
    };
    let mut reader_warnings = Vec::new();
    if reader_conditionals {
        crate::compiler_reader::select_cljs_with_warnings(
            source,
            &mut syntax,
            &mut discards,
            warning_mode.then_some(&mut reader_warnings),
        )
        .map_err(|error| {
            NamespaceCompileError::new(error.to_string()).at(path, source, error.span)
        })?;
    }
    Ok((syntax, reader_warnings))
}

/// The parse job of namespace `name`: ask `find` for its source (falling
/// back to the bundled first-party library), parse it, select its
/// `.lcljs`/`.cljc` branches and read its directives, asking `find` for each
/// `goog.*` and `clojure.*` require's source too. It is the same job whether
/// the loader runs it where its depth-first walk reaches `name` or the parse
/// queue runs it on a worker.
fn parse_source(
    name: &str,
    warning_mode: bool,
    find: &mut dyn FnMut(&str) -> Found,
) -> Result<ParsedSource, NamespaceCompileError> {
    use crate::dependency_manifest::{RequireForm, SourceOrigin};
    let mut made = 0;
    let mut find = |namespace: &str| {
        made += 1;
        find(namespace).map(|found| (found, made - 1))
    };
    let (found, lookup) = find(name)?;
    let mut origin = SourceOrigin::Provider;
    let (path, source, compile_half) = if let Some(found) = found {
        found
    } else if let Some(source) = crate::compiler_libraries::source(name) {
        origin = SourceOrigin::Bundled;
        (
            PathBuf::from(format!("<first-party>/{}.cljs", name.replace('.', "/"))),
            source.to_owned(),
            None,
        )
    } else {
        return Err(NamespaceCompileError::new(format!(
            "namespace {name} not found: expected {}.lcljs, .cljs or .cljc in explicit source roots; if {name} is a JavaScript package, require it as a string: [\"{name}\" :as ...]",
            name.replace('.', "/").replace('-', "_")
        )));
    };
    // Parse the compile-time `.cljc` half first when present so errors in it
    // are reported before the runtime half.
    let compile_half = if let Some(half) = compile_half {
        let (cljc_path, cljc_source) = *half;
        let (cljc_syntax, cljc_warnings) =
            parse_file_syntax(&cljc_path, &cljc_source, true, warning_mode)?;
        let path_display = cljc_path.to_string_lossy().into_owned();
        Some(Box::new(CompileTimeHalf {
            path: cljc_path,
            path_display,
            source: std::sync::Arc::new(cljc_source),
            syntax: std::sync::Arc::new(cljc_syntax),
            inert_packages: Vec::new(),
            reader_warnings: cljc_warnings,
        }))
    } else {
        None
    };
    let reader_conditionals = path_allows_reader_conditionals(&path);
    let (syntax, reader_warnings) =
        parse_file_syntax(&path, &source, reader_conditionals, warning_mode)?;
    let mut file = NamespaceSource {
        name: name.to_owned(),
        name_span: 0..0,
        path: path.clone(),
        source: std::sync::Arc::new(source),
        syntax: std::sync::Arc::new(syntax),
        compile_half,
        aliases: Vec::new(),
        requires: Vec::new(),
        require_spans: Vec::new(),
        runtime_specs: Vec::new(),
        namespace_imports: Vec::new(),
        warning_mode,
        inert_packages: Vec::new(),
        reader_warnings,
        resolution: crate::analyzer::NamespaceResolution {
            source_name: Some(path.to_string_lossy().into_owned()),
            reader_conditionals,
            bundled: origin == SourceOrigin::Bundled,
            ..Default::default()
        },
    };
    let header_origins = file.read_header()?;
    // Closure libraries are JavaScript host namespaces. A source namespace
    // provided explicitly by the caller still takes precedence.
    let mut host_namespaces = Vec::new();
    // For a manifest: each `goog.*` source check, and the host requires.
    let mut goog_checks = Vec::new();
    let mut hosts = Vec::new();
    for spec in file.runtime_specs.clone() {
        let namespace = &spec.import.namespace;
        if !namespace.starts_with("goog.") {
            continue;
        }
        let (found, lookup) = find(namespace)?;
        goog_checks.push((namespace.clone(), lookup));
        if found.is_none() {
            file.bind_host_namespace(&spec)?;
            hosts.push((
                namespace.clone(),
                namespace.clone(),
                RequireForm::Declared,
                vec![lookup],
            ));
            host_namespaces.push(namespace.clone());
        }
    }
    file.drop_host_namespaces(&host_namespaces);
    let mut forms: Vec<(String, RequireForm, Vec<_>)> = file
        .requires
        .iter()
        .map(|dependency| {
            let checks = goog_checks
                .iter()
                .filter(|(namespace, _)| namespace == dependency)
                .map(|(_, lookup)| *lookup)
                .collect();
            (dependency.clone(), RequireForm::Declared, checks)
        })
        .collect();
    // A missing `clojure.X` resolves to an existing `cljs.X`: one a source
    // provides, else a bundled one ([`clojure_fallback`]), asking `find` so
    // the manifest records both lookups.
    let mut rewrites = Vec::new();
    for (index, dependency) in file.requires.iter_mut().enumerate() {
        if let Some(suffix) = dependency.strip_prefix("clojure.")
            && dependency != "clojure.core"
            && {
                let (found, lookup) = find(dependency)?;
                forms[index].2.push(lookup);
                found.is_none()
            }
        {
            let rewritten = format!("cljs.{suffix}");
            let (found, lookup) = find(&rewritten)?;
            forms[index].2.push(lookup);
            if found.is_some() || bundled_rewrite(dependency, &rewritten) {
                forms[index].1 = RequireForm::ClojureRewrite;
                rewrites.push((dependency.clone(), rewritten.clone()));
                *dependency = rewritten;
            }
        }
    }
    for (written, rewritten) in &rewrites {
        file.rewrite_clojure_require(written, rewritten);
    }
    if let Some(origins) = &header_origins {
        file.validate_two_file_refers(origins)?;
    }
    // `light.lazy/loadable` is a special form that needs no require, but
    // its sites construct a `light.lazy/Loadable` when the source runs: a
    // source spelling it requires `light.lazy` after its own requires.
    if name != LAZY_NAMESPACE
        && !file
            .requires
            .iter()
            .any(|required| required == LAZY_NAMESPACE)
        && let Some((half, span)) = file.spells_loadable()
    {
        file.requires.push(LAZY_NAMESPACE.to_owned());
        file.require_spans.push((half, span));
        forms.push((
            LAZY_NAMESPACE.to_owned(),
            RequireForm::ImplicitLazy,
            Vec::new(),
        ));
    }
    Ok(ParsedSource {
        file,
        origin,
        lookup,
        forms,
        hosts,
    })
}

/// A provider lookup a parse job made, for the manifest, which adds its
/// depth-first requester when the walk reaches the job's namespace.
struct JobLookup {
    namespace: String,
    candidates: Vec<crate::dependency_manifest::Candidate>,
    found: Option<String>,
    compile_half_found: Option<String>,
}

/// The build generation of each pooled load phase, so that a completion
/// from an earlier phase, such as a previous watch build's, is never
/// published into a later one.
static PARSE_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A parse queue job: read and parse namespace `name`, which `requester`'s
/// require reached first. It carries names only; the request is built where
/// it runs.
struct ParseJob {
    generation: u64,
    id: u32,
    name: String,
    requester: String,
    /// Whether to record its lookups for a manifest.
    record: bool,
    /// Whether to time it for `--stats`.
    timed: bool,
}

impl crate::scheduler::Job for ParseJob {
    fn phase(&self) -> usize {
        0
    }
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    fn key(&self) -> u64 {
        u64::from(self.id)
    }
}

/// What a parse job returns to the coordinator.
struct ParseOutcome {
    generation: u64,
    id: u32,
    lookups: Vec<JobLookup>,
    result: Result<ParsedSource, NamespaceCompileError>,
    time: Duration,
}

// Parse jobs and their results cross threads.
const _: () = {
    const fn sendable<T: Send>() {}
    sendable::<ParseJob>();
    sendable::<ParseOutcome>();
};

/// Run `job` against `provider`, on whichever thread the pool chose.
fn run_parse_job(
    provider: &(dyn SourceProvider + Send + Sync),
    warning_mode: bool,
    job: ParseJob,
) -> ParseOutcome {
    let started = job.timed.then(std::time::Instant::now);
    let mut lookups = Vec::new();
    let result = parse_source(&job.name, warning_mode, &mut |namespace| {
        let request = LoadRequest {
            namespace: crate::compiler_data::Name::new(None, namespace),
            requesting_namespace: crate::compiler_data::Name::new(None, &job.requester),
            requesting_file: None,
            reload: Reload::None,
        };
        let loaded = if job.record {
            let mut candidates = Vec::new();
            let loaded = provider.load_traced(&request, &mut candidates);
            lookups.push(JobLookup {
                namespace: namespace.to_owned(),
                candidates,
                found: found_file(&loaded),
                compile_half_found: found_compile_half(&loaded),
            });
            loaded
        } else {
            provider.load(&request)
        };
        provided_source(loaded)
    });
    ParseOutcome {
        generation: job.generation,
        id: job.id,
        lookups,
        result,
        time: started.map_or(Duration::ZERO, |started| started.elapsed()),
    }
}

/// The slots the parse queue and the unit pool may use: `slots` in a
/// build with threads, and one, which runs
/// every job inline on the calling thread, in WebAssembly, which has no
/// threads (docs/compiler-concurrency.md, after "Engineering inventory").
fn parse_slots(slots: crate::scheduler::Slots) -> crate::scheduler::Slots {
    if cfg!(not(target_arch = "wasm32")) {
        slots
    } else {
        crate::scheduler::Slots::ONE
    }
}

/// A namespace's parse in the current load phase.
enum ParseRecord {
    /// Requested: queued or running.
    Queued,
    /// Parsed or failed, waiting for the depth-first walk.
    Done(Box<ParseOutcome>),
    /// Taken by the walk.
    Taken,
}

/// The parse queue's records of one load phase: one per resolved namespace
/// requested, by dense id. A namespace two requires reach is requested once
/// (a diamond), whichever reaches it first; cycles are the walk's to find.
#[derive(Default)]
struct ParseRecords {
    ids: HashMap<String, u32>,
    records: Vec<ParseRecord>,
}

impl ParseRecords {
    /// Request `name`: its new id, or `None` when it was requested already.
    fn request(&mut self, name: &str) -> Option<u32> {
        if self.ids.contains_key(name) {
            return None;
        }
        let id = u32::try_from(self.records.len()).expect("fewer than 2^32 sources");
        self.ids.insert(name.to_owned(), id);
        self.records.push(ParseRecord::Queued);
        Some(id)
    }

    fn publish(&mut self, outcome: ParseOutcome) {
        let record = &mut self.records[outcome.id as usize];
        debug_assert!(matches!(record, ParseRecord::Queued));
        *record = ParseRecord::Done(Box::new(outcome));
    }

    /// The parse of `name` for the walk, if this phase made one.
    fn take(&mut self, name: &str) -> Option<ParseOutcome> {
        let &id = self.ids.get(name)?;
        match std::mem::replace(&mut self.records[id as usize], ParseRecord::Taken) {
            ParseRecord::Done(outcome) => Some(*outcome),
            ParseRecord::Queued | ParseRecord::Taken => {
                unreachable!("the walk takes each parsed namespace once, after the phase")
            }
        }
    }

    fn clear(&mut self) {
        self.ids.clear();
        self.records.clear();
    }
}

/// With `--stats`, the parsed trees the loader holds: each source's from
/// when it is parsed until its tree is released after its analysis
/// ([`compile_stats::ParsedTreePeak`]).
#[derive(Default)]
struct ParsedTrees {
    /// Each loaded source's estimate, in source order.
    bytes: Vec<usize>,
    held: usize,
    files: usize,
    peak: compile_stats::ParsedTreePeak,
}

impl ParsedTrees {
    /// Count the sources loaded since the last call.
    fn loaded(&mut self, ordered: &[NamespaceSource]) {
        for file in &ordered[self.bytes.len()..] {
            let bytes = tree_bytes(file);
            self.bytes.push(bytes);
            self.held += bytes;
            self.files += 1;
        }
        self.peak.bytes = self.peak.bytes.max(self.held);
        self.peak.files = self.peak.files.max(self.files);
    }

    /// Note that source `index`'s tree was released.
    fn released(&mut self, index: usize) {
        if let Some(bytes) = self.bytes.get_mut(index) {
            self.held -= std::mem::take(bytes);
            self.files -= 1;
        }
    }
}

/// An estimate of the bytes a loaded source's text and syntax tree hold:
/// the text, its nodes and roots, the nodes' child lists and decoded
/// strings.
fn tree_bytes_one(source: &str, syntax: &SyntaxTree) -> usize {
    use crate::parser::{Node, NodeKind, StringValue};
    use std::mem::size_of;
    let owned: usize = syntax
        .nodes
        .iter()
        .map(|node| match &node.kind {
            NodeKind::Collection { children, .. } => children.len() * size_of::<NodeId>(),
            NodeKind::String(StringValue::Decoded(units)) => 2 * units.len(),
            _ => 0,
        })
        .sum();
    source.len()
        + syntax.nodes.len() * size_of::<Node>()
        + syntax.roots.len() * size_of::<NodeId>()
        + owned
}

fn tree_bytes(file: &NamespaceSource) -> usize {
    tree_bytes_one(&file.source, &file.syntax)
        + file
            .compile_half
            .as_deref()
            .map_or(0, |cljc| tree_bytes_one(&cljc.source, &cljc.syntax))
}

struct Loader<'a> {
    /// Where namespace sources come from: explicit roots on disk for the CLI
    /// (`FileSourceProvider`), or anything else the caller supplies.
    sources: &'a dyn SourceProvider,
    #[cfg(light_bbp)]
    from_roots: bool,
    entry: String,
    states: HashMap<String, LoadState>,
    stack: Vec<String>,
    ordered: Vec<NamespaceSource>,
    warning_mode: bool,
    /// Lookups and requires for a dependency manifest, when one is asked for.
    record: Option<crate::dependency_manifest::LoaderRecord>,
    /// The CPU work slots of the parse queue (`--jobs N`): one, inline,
    /// in WebAssembly ([`parse_slots`]).
    slots: crate::scheduler::Slots,
    /// The parses of the current pooled load phase, which the walk takes.
    parses: ParseRecords,
    /// With `--stats`, the time of each parse job the walk took, in source
    /// order.
    pooled_times: Vec<Duration>,
    /// The parse pool's test-only perturbation.
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    perturbation: Option<crate::scheduler::Perturbation>,
    /// What the parse pool's scheduler did over the load phases, when it
    /// had workers, for `--stats`.
    parse_pool: Option<crate::scheduler::PoolCounts>,
}

impl Loader<'_> {
    /// Ask the provider for `name`: its file name and text, or `None` when the
    /// provider has no such namespace.
    /// With a manifest record, the lookup also becomes one.
    fn find(&mut self, name: &str) -> Found {
        let requesting = self.requester().to_owned();
        let request = LoadRequest {
            namespace: crate::compiler_data::Name::new(None, name),
            requesting_namespace: crate::compiler_data::Name::new(None, &requesting),
            requesting_file: None,
            reload: Reload::None,
        };
        let loaded = match &mut self.record {
            Some(record) => {
                let mut candidates = Vec::new();
                let loaded = self.sources.load_traced(&request, &mut candidates);
                record.lookups.push(crate::dependency_manifest::Lookup {
                    namespace: name.to_owned(),
                    requester: requesting,
                    candidates,
                    found: found_file(&loaded),
                    compile_half_found: found_compile_half(&loaded),
                });
                loaded
            }
            None => self.sources.load(&request),
        };
        provided_source(loaded)
    }

    /// The namespace whose require the walk follows: the entry for the
    /// entry itself.
    fn requester(&self) -> &str {
        self.stack
            .last()
            .map_or(self.entry.as_str(), String::as_str)
    }

    /// Load `name` and the dependencies it reaches that are not loaded yet,
    /// appending them in depth-first post-order, which is source order.
    ///
    /// With a provider that may be called from several threads
    /// ([`SourceProvider::concurrent`]), the parse queue first reads and
    /// parses every namespace reached, on the pool: each job's requires go
    /// back on the queue. The depth-first walk then replays the ordered
    /// require edges of its results, so the order, the diagnostic reported
    /// (the first the walk meets, a cycle's path included) and the manifest's
    /// lookups are those of a walk that reads each source where it reaches
    /// it, whatever order the jobs finished in. Any other provider is called
    /// by that walk, on this thread.
    fn load(&mut self, name: &str) -> Result<(), NamespaceCompileError> {
        let sources = self.sources;
        let Some(provider) = sources.concurrent() else {
            return self.visit(name);
        };
        if core_namespace(name) || self.states.contains_key(name) {
            return self.visit(name);
        }
        let started = crate::compile_trace::recording().then(std::time::Instant::now);
        let result = self
            .discover(name, provider)
            .and_then(|()| self.visit(name));
        self.parses.clear();
        if let Some(started) = started {
            crate::compile_trace::pooled_loads(
                started.elapsed(),
                std::mem::take(&mut self.pooled_times),
            );
        }
        result
    }

    /// Read and parse `root` and every namespace its requires reach that is
    /// not loaded yet, on a pool of [`Self::slots`], into [`Self::parses`].
    /// The phase ends when no job is queued or running; jobs that failed
    /// report no requires.
    fn discover(
        &mut self,
        root: &str,
        provider: &(dyn SourceProvider + Send + Sync),
    ) -> Result<(), NamespaceCompileError> {
        use crate::scheduler::{Config, Next};
        let generation = PARSE_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let record = self.record.is_some();
        let timed = crate::compile_trace::recording();
        let warning_mode = self.warning_mode;
        let requester = self.requester().to_owned();
        let states = &self.states;
        let parses = &mut self.parses;
        let job = |id, name: &str, requester: String| ParseJob {
            generation,
            id,
            name: name.to_owned(),
            requester,
            record,
            timed,
        };
        #[allow(unused_mut)]
        let mut config = Config::new(self.slots, 1);
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        {
            config.perturbation = self.perturbation.clone();
        }
        let pooled = crate::scheduler::run(
            &config,
            |_slot| (),
            |(), job, _worker| run_parse_job(provider, warning_mode, job),
            |pool| {
                let id = parses.request(root).expect("a fresh phase");
                pool.submit(job(id, root, requester));
                loop {
                    match pool.next_outcome() {
                        Ok(Next::Outcome(outcome)) => {
                            // A stale completion is never published.
                            if outcome.generation != generation {
                                continue;
                            }
                            if let Ok(parsed) = &outcome.result {
                                let found: Vec<_> = parsed
                                    .file
                                    .requires
                                    .iter()
                                    .filter(|dependency| {
                                        !core_namespace(dependency)
                                            && !states.contains_key(dependency.as_str())
                                    })
                                    .filter_map(|dependency| {
                                        let id = parses.request(dependency)?;
                                        Some(job(id, dependency, parsed.file.name.clone()))
                                    })
                                    .collect();
                                if !found.is_empty() {
                                    pool.submit_batch(found);
                                }
                            }
                            parses.publish(outcome);
                        }
                        Ok(Next::Quiescent) => return Ok(pool.counts()),
                        Ok(Next::Stalled { .. }) => {
                            unreachable!("the parse queue holds no demands")
                        }
                        Err(panic) => return Err(NamespaceCompileError::new(panic.to_string())),
                    }
                }
            },
        );
        let counts =
            pooled.unwrap_or_else(|error| Err(NamespaceCompileError::new(error.to_string())))?;
        if self.slots.workers() > 0 {
            self.parse_pool.get_or_insert_default().absorb(&counts);
        }
        Ok(())
    }

    fn visit(&mut self, name: &str) -> Result<(), NamespaceCompileError> {
        // The bounded first-party core is emitted inside the unit. A require
        // cannot replace it with a file found on a source root.
        if core_namespace(name) {
            return Ok(());
        }
        match self.states.get(name).copied().unwrap_or(LoadState::Unseen) {
            LoadState::Loaded => return Ok(()),
            LoadState::Loading => {
                let start = self
                    .stack
                    .iter()
                    .position(|entry| entry == name)
                    .expect("loading namespace in stack");
                let mut cycle = self.stack[start..].to_vec();
                cycle.push(name.to_owned());
                return Err(NamespaceCompileError::new(format!(
                    "namespace dependency cycle: {}",
                    cycle.join(" -> ")
                )));
            }
            LoadState::Unseen => {}
        }
        use crate::dependency_manifest::{LookupId, SourceKind};
        // The lookups this source's job makes are numbered from here.
        let base = self
            .record
            .as_ref()
            .map_or(0, |record| record.lookups.len() as u32);
        let pooled = self.parses.take(name);
        // `--stats`: this source's own load, its requires' in their frames,
        // when it is read here; a pooled job timed itself.
        let _traced = pooled
            .is_none()
            .then(|| crate::compile_trace::enter(crate::compile_trace::Stage::Load, 0, None));
        let mut pooled_time = None;
        let parsed = match pooled {
            Some(outcome) => {
                let requester = self.requester().to_owned();
                if let Some(record) = &mut self.record {
                    record
                        .lookups
                        .extend(outcome.lookups.into_iter().map(|lookup| {
                            crate::dependency_manifest::Lookup {
                                namespace: lookup.namespace,
                                requester: requester.clone(),
                                candidates: lookup.candidates,
                                found: lookup.found,
                                compile_half_found: lookup.compile_half_found,
                            }
                        }));
                }
                pooled_time = Some(outcome.time);
                outcome.result?
            }
            None => {
                let warning_mode = self.warning_mode;
                parse_source(name, warning_mode, &mut |namespace| self.find(namespace))?
            }
        };
        let ParsedSource {
            file,
            origin,
            lookup,
            forms,
            hosts,
        } = parsed;
        self.states.insert(name.to_owned(), LoadState::Loading);
        self.stack.push(name.to_owned());
        for (dependency, (half, span)) in file.requires.iter().zip(&file.require_spans) {
            self.visit(dependency).map_err(|error| {
                if error.path.is_none() {
                    let (path, source) = file.half_path_source(*half);
                    error.at(path, source, span.clone())
                } else {
                    error
                }
            })?;
        }
        self.stack.pop();
        self.states.insert(name.to_owned(), LoadState::Loaded);
        if let Some(record) = &mut self.record {
            let ids = |lookups: Vec<u32>| {
                lookups
                    .into_iter()
                    .map(|lookup| LookupId(base + lookup))
                    .collect()
            };
            let mut requires: Vec<_> = forms
                .into_iter()
                .zip(&file.requires)
                .map(|((written, form, lookups), target)| {
                    (written, target.clone(), form, ids(lookups))
                })
                .collect();
            requires.extend(
                hosts
                    .into_iter()
                    .map(|(written, target, form, lookups)| (written, target, form, ids(lookups))),
            );
            record
                .sources
                .push(crate::dependency_manifest::LoadedSource {
                    name: name.to_owned(),
                    file: file.path.to_string_lossy().into_owned(),
                    kind: SourceKind::from_path(&file.path),
                    origin,
                    lookup: LookupId(base + lookup),
                    compile_half: file.compile_half.as_deref().map(|cljc| {
                        Box::new(crate::dependency_manifest::CompileHalfIdentity {
                            file: cljc.path_display.clone(),
                            kind: SourceKind::from_path(&cljc.path),
                        })
                    }),
                    requires,
                });
        }
        if let Some(time) = pooled_time
            && crate::compile_trace::recording()
        {
            self.pooled_times.push(time);
        }
        self.ordered.push(file);
        Ok(())
    }

    /// Visit `name`, the target namespace of a lazy reference in source
    /// `requester`. A namespace already loaded is resident. Otherwise this
    /// appends the namespace's unvisited static dependencies and then the
    /// namespace itself; a dependency on `requester` or on another loaded
    /// namespace is no cycle.
    fn visit_lazy(&mut self, name: &str, requester: usize) -> Result<(), NamespaceCompileError> {
        if matches!(self.states.get(name), Some(LoadState::Loaded)) {
            return Ok(());
        }
        // The requester is the namespace asking the provider for the target.
        self.stack.push(self.ordered[requester].name.clone());
        let result = match self.find(name) {
            Ok(None) if crate::compiler_libraries::source(name).is_none() => {
                Err(NamespaceCompileError::new(format!(
                    "lazy target namespace {name} not found: expected {}.lcljs, .cljs or .cljc in explicit source roots",
                    name.replace('.', "/").replace('-', "_")
                )))
            }
            Ok(_) => self.load(name),
            Err(error) => Err(error),
        };
        self.stack.pop();
        result
    }
}

/// Load an entry namespace and its dependencies from explicit roots, then emit
/// one JavaScript expression. Dependencies initialize once, in depth-first order.
/// Namespace dots become directories and hyphens become underscores. The
/// runtime half prefers `.lcljs` over `.cljs`, pairing with a same-named
/// `.cljc` compile-time half loaded first when present (or `.cljc` alone as
/// the whole namespace); distinct matches at a winning extension are ambiguous.
pub fn compile_namespace(
    entry: &str,
    source_roots: &[PathBuf],
) -> Result<String, NamespaceCompileError> {
    let mut macros = MacroHost::new();
    compile_namespace_with_macros(entry, source_roots, &mut macros)
}

/// Reuse explicit macro configuration with fresh source definitions and evaluator
/// roots for each compilation. Source loading is restricted to the supplied roots.
pub fn compile_namespace_with_macros(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
) -> Result<String, NamespaceCompileError> {
    compile_namespace_with_macro_warnings(
        entry,
        source_roots,
        macros,
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
}

/// Compile namespace programs with explicit CLJS-compatible warning diagnostics.
pub fn compile_namespace_with_warnings(
    entry: &str,
    source_roots: &[PathBuf],
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<String, NamespaceCompileError> {
    compile_namespace_with_macro_warnings(
        entry,
        source_roots,
        &mut MacroHost::new(),
        options,
        warnings,
    )
}

pub fn compile_namespace_with_macro_warnings(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<String, NamespaceCompileError> {
    analyze_namespace_entry(entry, source_roots, macros, options, warnings).map(|p| emit_js(&p))
}

/// Compile an entry namespace into one ES module for a bundler. JavaScript
/// package references become static `import` declarations instead of
/// [`crate::analyzer::PACKAGE_REGISTRY`] lookups. This loads the namespace for its
/// effects. Use [`analyze_module`] to request an initializer or exports.
pub fn compile_namespace_esm(
    entry: &str,
    source_roots: &[PathBuf],
) -> Result<String, NamespaceCompileError> {
    compile_namespace_esm_with_warnings(
        entry,
        source_roots,
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
}

/// [`compile_namespace_esm`] with explicit warning-compatible analysis options.
pub fn compile_namespace_esm_with_warnings(
    entry: &str,
    source_roots: &[PathBuf],
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<String, NamespaceCompileError> {
    let module = crate::module::Module {
        entries: vec![entry.to_owned()],
        ..Default::default()
    };
    analyze_module(
        &module,
        source_roots,
        &mut MacroHost::new(),
        options,
        warnings,
    )
    .map(|p| crate::emitter::emit_esm(&p))
}

/// Analyze a module for application or ESM output. Each root loads once.
/// Use the namespace expression APIs below when the host needs an evaluation result.
pub fn analyze_module(
    module: &crate::module::Module,
    roots: &[PathBuf],
    host: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<crate::Program, NamespaceCompileError> {
    let entry = module.entry().map_err(NamespaceCompileError::new)?;
    analyze_namespace_entry_recorded(
        entry,
        roots,
        host,
        options,
        warnings,
        EntryRecorders {
            module: Some(module),
            ..Default::default()
        },
    )
    .map(|(p, _)| p)
}

/// Load and analyze an entry namespace and its dependencies like
/// [`compile_namespace`], but return the combined program instead of emitting
/// it, so the caller picks the optimization level and output format:
/// `prepare_application(&program, ApplicationOptions::new(level))` followed by
/// `emit_js()` or `emit_esm()`. Use [`analyze_module`] for application builds.
pub fn analyze_namespace_entry(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<crate::Program, NamespaceCompileError> {
    analyze_namespace_entry_with_sources(entry, source_roots, macros, options, warnings)
        .map(|(program, _)| program)
}

/// [`analyze_namespace_entry`], also returning the path and text of each
/// source the program was analyzed from, by source index (the order of
/// loading, dependencies first): the sources a source map names
/// ([`crate::source_map`]).
pub fn analyze_namespace_entry_with_sources(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<(crate::Program, Vec<(PathBuf, String)>), NamespaceCompileError> {
    analyze_from_roots(
        entry,
        source_roots,
        macros,
        options,
        warnings,
        EntryRecorders::default(),
    )
}

/// [`analyze_namespace_entry_with_sources`], also recording in `stats` the
/// times of source resolution and parsing, analysis and deferred units, the
/// namespaces compiled and the macro calls each executed
/// ([`crate::compile_stats`]). A caller that prepares, emits and writes the
/// program adds those phases to `stats.phases` and `stats.wall` itself, as
/// the `--stats` CLI flag does.
pub fn analyze_namespace_entry_with_stats(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    stats: &mut CompileStats,
) -> Result<(crate::Program, Vec<(PathBuf, String)>), NamespaceCompileError> {
    // The numbers describe this compilation alone, whatever `stats` held.
    *stats = CompileStats::default();
    analyze_from_roots(
        entry,
        source_roots,
        macros,
        options,
        warnings,
        EntryRecorders {
            stats: Some(stats),
            ..EntryRecorders::default()
        },
    )
}

/// [`analyze_namespace_entry_with_sources`] with the persistent compiler
/// cache in `cache.dir` (`--cache-dir`, docs/compiler-cache.md): each
/// namespace whose artifact matches its current inputs and policy is
/// installed instead of analyzed, each other one is analyzed and, unless
/// the policy bypasses it, published. After a successful analysis the
/// directory is trimmed to its retention bounds. With `stats`, it is filled
/// as [`analyze_namespace_entry_with_stats`] fills it, with
/// [`CompileStats::cache`] too. `slots` is [`EntryRecorders::slots`].
#[allow(clippy::too_many_arguments)]
pub fn analyze_namespace_entry_cached(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    cache: &crate::compile_cache::CacheOptions,
    stats: Option<&mut CompileStats>,
    slots: crate::scheduler::Slots,
) -> Result<(crate::Program, SourceFiles), NamespaceCompileError> {
    analyze_namespace_entry_cached_output(
        entry,
        source_roots,
        macros,
        options,
        warnings,
        cache,
        stats,
        slots,
    )
    .map(|(program, files, _)| (program, files))
}

/// [`analyze_namespace_entry_cached`], also returning the store of whole
/// outputs ([`crate::compile_cache::OutputCache`], light-cljs-418), with
/// which the caller reuses or stores the output it emits from the program.
#[allow(clippy::too_many_arguments)]
pub fn analyze_namespace_entry_cached_output(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    cache: &crate::compile_cache::CacheOptions,
    stats: Option<&mut CompileStats>,
    slots: crate::scheduler::Slots,
) -> Result<CachedOutput, NamespaceCompileError> {
    analyze_cached_output(
        None,
        entry,
        source_roots,
        macros,
        options,
        warnings,
        cache,
        stats,
        slots,
    )
}

/// Analyze explicit module roots with the namespace cache. Use the module
/// fingerprint in the emission key when reusing a whole output.
#[allow(clippy::too_many_arguments)]
pub fn analyze_module_cached_output(
    module: &crate::module::Module,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    cache: &crate::compile_cache::CacheOptions,
    stats: Option<&mut CompileStats>,
    slots: crate::scheduler::Slots,
) -> Result<CachedOutput, NamespaceCompileError> {
    let entry = module.entry().map_err(NamespaceCompileError::new)?;
    analyze_cached_output(
        Some(module),
        entry,
        source_roots,
        macros,
        options,
        warnings,
        cache,
        stats,
        slots,
    )
}

type CachedOutput = (
    crate::Program,
    SourceFiles,
    crate::compile_cache::OutputCache,
);

#[allow(clippy::too_many_arguments)]
fn analyze_cached_output(
    module: Option<&crate::module::Module>,
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    cache: &crate::compile_cache::CacheOptions,
    stats: Option<&mut CompileStats>,
    slots: crate::scheduler::Slots,
) -> Result<CachedOutput, NamespaceCompileError> {
    let mut store = crate::compile_cache::CompileCache::open_with_slots(
        cache,
        macros,
        options,
        if module.is_some() { "" } else { entry },
        parse_slots(slots),
    );
    let mut stats = stats;
    if let Some(stats) = stats.as_deref_mut() {
        *stats = CompileStats::default();
    }
    let analyzed = analyze_from_roots(
        entry,
        source_roots,
        macros,
        options,
        warnings,
        EntryRecorders {
            module,
            stats: stats.as_deref_mut(),
            cache: Some(&mut store),
            slots,
            blockers: &cache.blockers,
            ..EntryRecorders::default()
        },
    );
    if analyzed.is_ok() {
        store.finish();
    }
    if let Some(stats) = stats {
        stats.cache = Some(store.take_counts());
    }
    let (program, files) = analyzed?;
    Ok((program, files, store.into_output()))
}

/// [`analyze_namespace_entry_with_sources`], also capturing each namespace
/// as a [`crate::namespace_artifact::NamespaceArtifact`] where its analysis
/// returns, and handing it to `capture` in source order before the next
/// namespace begins (docs/compiler-cache.md, "Binary artifacts"). A
/// namespace that cannot be captured is handed over with the reason. With
/// `stats`, also record what [`analyze_namespace_entry_with_stats`] does and
/// the capture's counts. Without this call nothing is captured, and analysis
/// keeps nothing for it.
pub fn analyze_namespace_entry_with_artifacts(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    stats: Option<&mut CompileStats>,
    capture: &mut dyn FnMut(crate::namespace_artifact::NamespaceCapture),
) -> Result<(crate::Program, SourceFiles), NamespaceCompileError> {
    let stats = stats.map(|stats| {
        *stats = CompileStats::default();
        stats
    });
    analyze_from_roots(
        entry,
        source_roots,
        macros,
        options,
        warnings,
        EntryRecorders {
            stats,
            capture: Some(capture),
            ..EntryRecorders::default()
        },
    )
}

/// The path and text of each source a program was analyzed from, by source
/// index.
pub type SourceFiles = Vec<(PathBuf, String)>;

/// [`analyze_namespace_entry_with_sources`], also returning the
/// [`DependencyManifest`] of the compilation: each namespace's dependencies
/// by kind, with their reverse edges, and how each of its requires resolved,
/// every candidate file tried included ([`crate::dependency_manifest`]).
/// Without this call no manifest is recorded.
pub fn analyze_namespace_entry_with_dependencies(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<(crate::Program, SourceFiles, DependencyManifest), NamespaceCompileError> {
    let mut manifest = DependencyManifest::default();
    let (program, files) = analyze_from_roots(
        entry,
        source_roots,
        macros,
        options,
        warnings,
        EntryRecorders {
            manifest: Some(&mut manifest),
            ..EntryRecorders::default()
        },
    )?;
    Ok((program, files, manifest))
}

/// What an entry compilation records besides its program, when asked:
/// `--stats` numbers, the dependency manifest and namespace artifacts; and
/// the artifacts it installs in place of analysis.
#[derive(Default)]
pub struct EntryRecorders<'a> {
    /// Absent for expression evaluation. Module sources all have statement context.
    pub module: Option<&'a crate::module::Module>,
    /// Reset, then filled as [`analyze_namespace_entry_with_stats`] fills it.
    pub stats: Option<&'a mut CompileStats>,
    /// Filled as [`analyze_namespace_entry_with_dependencies`] fills it.
    pub manifest: Option<&'a mut DependencyManifest>,
    /// Handed each analyzed namespace's artifact, as
    /// [`analyze_namespace_entry_with_artifacts`] does.
    pub capture: Option<&'a mut dyn FnMut(crate::namespace_artifact::NamespaceCapture)>,
    /// Asked for each namespace, in source order, whether to install an
    /// artifact in its place (docs/compiler-cache.md, "Cache contract"). The
    /// caller decides eligibility; an artifact that does not fit the
    /// compilation is refused, with its reason in the stats, and its
    /// namespace analyzed instead. Installed namespaces execute no macro
    /// calls, are not captured, and add no observations to the manifest.
    pub install: Option<ArtifactLookup<'a>>,
    /// The generated names of every artifact `install` may hand over
    /// ([`crate::generated_names::Reservation::of`]), reserved before the
    /// first namespace is read, so that no namespace analyzed before a later
    /// hit allocates a name the hit retains. Without it, such a hit is
    /// refused where its window overlaps numbers the compilation allocated,
    /// and nothing keeps its `gensym` spellings from earlier misses. Each
    /// installed artifact reserves its names in any case, which keeps the
    /// namespaces after it apart from it.
    pub reserve: Option<&'a crate::generated_names::Reservation>,
    /// The execution control that cancels this compilation, such as a
    /// development session's. Installation checks it, and the compile-time
    /// session's own, while it runs: a cancelled or terminal control stops
    /// the compilation rather than letting a hit stand in for work that
    /// could not run.
    pub control: Option<&'a crate::evaluator::ExecutionControl>,
    /// The persistent cache (`--cache-dir`, [`crate::compile_cache`]):
    /// asked for each namespace, in source order, for an artifact to
    /// install, and handed each analyzed namespace's capture to publish.
    /// It reserves its candidates' generated names unless `reserve` is
    /// given. Without it nothing reads or writes a cache.
    pub cache: Option<&'a mut crate::compile_cache::CompileCache>,
    /// The CPU work slots the compilation may use (`--jobs N`,
    /// [`crate::scheduler`]), the calling thread's included: sources load
    /// on that pool when the provider opts in
    /// ([`SourceProvider::concurrent`]), and every later phase runs on the
    /// calling thread. The default is one slot.
    pub slots: crate::scheduler::Slots,
    /// The `--cache-blocker` namespaces, with the cache on or off. With
    /// several `slots`, a blocker and every namespace that requires or names one,
    /// transitively, analyze their deferred units on the calling thread's
    /// isolate at their drains, as with one slot, so their compile-time
    /// effects are seen where a serial build sees them
    /// ([`crate::cache_policy::BlockerReach`]). The cache's own bypass
    /// comes from [`crate::compile_cache::CacheOptions::blockers`].
    pub blockers: &'a [String],
    /// The test-only perturbation of this compilation's pools and unit
    /// analyses ([`crate::scheduler::Perturbation`]), in debug builds or with
    /// the `scheduling-stress` feature.
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    pub perturbation: Option<crate::scheduler::Perturbation>,
}

/// The artifact to install for a namespace, if any ([`EntryRecorders::install`]).
pub type ArtifactLookup<'a> =
    &'a dyn Fn(&str) -> Option<&'a crate::namespace_artifact::NamespaceArtifact>;

/// [`analyze_namespace_entry_with_sources`] with any of the recorders
/// [`EntryRecorders`] holds, including installing namespace artifacts in place of
/// analysis. Installing reads no artifact the caller does not hand over:
/// there is no store yet.
pub fn analyze_namespace_entry_recorded(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    mut recorders: EntryRecorders<'_>,
) -> Result<(crate::Program, SourceFiles), NamespaceCompileError> {
    if let Some(stats) = recorders.stats.as_deref_mut() {
        *stats = CompileStats::default();
    }
    analyze_from_roots(entry, source_roots, macros, options, warnings, recorders)
}

/// [`analyze_namespace_entry_recorded`] with sources from a
/// [`SourceProvider`], as [`analyze_namespace_entry_with_provider`] takes
/// them.
pub fn analyze_namespace_entry_recorded_with_provider(
    entry: &str,
    sources: &dyn SourceProvider,
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    mut recorders: EntryRecorders<'_>,
) -> Result<(crate::Program, SourceFiles), NamespaceCompileError> {
    if let Some(stats) = recorders.stats.as_deref_mut() {
        *stats = CompileStats::default();
    }
    analyze_entry::<false>(entry, sources, macros, options, warnings, recorders)
}

fn analyze_from_roots(
    entry: &str,
    source_roots: &[PathBuf],
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    recorders: EntryRecorders<'_>,
) -> Result<(crate::Program, Vec<(PathBuf, String)>), NamespaceCompileError> {
    if !valid_namespace(entry) {
        return Err(NamespaceCompileError::new(
            "invalid entry namespace: use dot-separated ASCII names; js is reserved",
        ));
    }
    if source_roots.is_empty() {
        return Err(NamespaceCompileError::new(
            "namespace compilation requires at least one explicit source root",
        ));
    }
    let mut roots: Vec<PathBuf> = Vec::new();
    for root in source_roots {
        let canonical = crate::canonical_path::canonicalize(root).map_err(|error| {
            NamespaceCompileError::new(format!(
                "cannot open source root {}: {error}",
                root.display()
            ))
        })?;
        if !canonical.is_dir() {
            return Err(NamespaceCompileError::new(format!(
                "source root is not a directory: {}",
                root.display()
            )));
        }
        if !roots.contains(&canonical) {
            roots.push(canonical);
        }
    }
    analyze_entry::<true>(
        entry,
        &FileSourceProvider::new(roots),
        macros,
        options,
        warnings,
        recorders,
    )
}

/// [`analyze_namespace_entry`] with sources from any [`SourceProvider`]
/// instead of directories on disk, for hosts without a filesystem such as the
/// browser playground. The provider answers each namespace with its file name
/// (whose extension decides whether reader conditionals are allowed) and text;
/// a `clojure.*` namespace it does not have falls back to the bundled
/// first-party library or to the `cljs.*` spelling, as with roots.
pub fn analyze_namespace_entry_with_provider(
    entry: &str,
    sources: &dyn SourceProvider,
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<crate::Program, NamespaceCompileError> {
    analyze_entry::<false>(
        entry,
        sources,
        macros,
        options,
        warnings,
        EntryRecorders::default(),
    )
    .map(|(program, _)| program)
}

/// The program of an entry namespace and the path and text of each source,
/// by source index.
///
/// The loader first reaches the entry and its static dependencies, which are
/// analyzed in that order. A `light.lazy/loadable` site is not a dependency:
/// after a source is analyzed, the loader visits each namespace its lazy
/// references name, which appends that namespace's unvisited dependencies and
/// then the namespace itself, to be analyzed in turn. A target already loaded
/// is resident, and a target may require the namespace that loads it, which
/// is loaded by then (docs/code-splitting.md, "Roots, edges and reach").
///
/// With `stats`, also time the phases and count each namespace's macro
/// calls; without, no clock is read.
/// The artifact of a namespace whose first part was captured where its
/// analysis returned, until its units merge ([`merge_namespace`]).
/// Information saved when an analyzed namespace's cache keying is deferred
/// until its `merge_namespace` drain point or the next miss->hit barrier.
struct DeferredKeying {
    source_name: Option<String>,
    forms: Vec<std::ops::Range<usize>>,
    globals_end: usize,
    /// Whether `cache.lookup` already ran (and missed or was refused), leaving
    /// its miss reason in `cache.pending`.
    looked_up: bool,
}

/// Keying state of a [`PendingCapture`] in the persistent cache.
enum PendingPublication {
    /// No persistent cache is active (capture sink only).
    None,
    /// Already keyed at a miss->hit barrier; `None` means bypassed or skipped.
    Keyed(Option<Box<crate::compile_cache::Publication>>),
    /// Deferred until `merge_namespace` or the next miss->hit barrier.
    Unkeyed(DeferredKeying),
}

struct PendingCapture {
    /// The namespace's position in the loader's order.
    index: usize,
    start: crate::artifact_capture::CaptureStart,
    /// Its deferred units.
    units: std::ops::Range<usize>,
    /// Where its registrations end.
    registrations: usize,
    artifact: Result<crate::namespace_artifact::NamespaceArtifact, String>,
    /// Its key in the persistent cache, which publishes it.
    publication: PendingPublication,
}

/// Key a deferred [`PendingCapture`] in canonical source order, isolating its
/// observations from later in-flight namespaces.
#[allow(clippy::too_many_arguments)]
fn key_pending_capture(
    capture: &PendingCapture,
    deferred: DeferredKeying,
    merged: bool,
    analysis: &NamespaceAnalysis,
    ordered: &[NamespaceSource],
    record: &crate::dependency_manifest::LoaderRecord,
    sources: &dyn SourceProvider,
    macros: &MacroHost,
    control: Option<&crate::evaluator::ExecutionControl>,
    cache: &mut crate::compile_cache::CompileCache,
) -> Result<Option<crate::compile_cache::Publication>, NamespaceCompileError> {
    let file = &ordered[capture.index];
    let compile_half_text = file
        .compile_half
        .as_deref()
        .map(|cljc| cljc.source.as_str());
    if !deferred.looked_up {
        let cancelled = || macros.halted(control).is_some();
        let cached = cache
            .lookup(record, &file.source, compile_half_text, sources, &cancelled)
            .map_err(|message| {
                NamespaceCompileError::new(format!("loading {}: {message}", file.name))
            })?;
        debug_assert!(
            cached.is_none(),
            "deferred lookup ran only for a namespace with no snapshot candidates"
        );
    }
    let declarations = {
        let source = crate::compile_cache::DeclarationSource {
            namespace: &file.name,
            source_index: capture.index,
            source_name: deferred.source_name.as_deref().unwrap_or(&file.name),
            text: &file.source,
            compile_half_text,
            forms: &deferred.forms,
            units_end: capture.units.end,
            registrations_end: capture.registrations,
            globals_end: deferred.globals_end,
            merged,
        };
        let session = macros.session_handle();
        let program = analysis.program();
        crate::compile_cache::declaration_view(
            program,
            &capture.start,
            session.as_deref(),
            macros,
            &source,
        )
    };
    struct RestoreLog<'a>(
        &'a std::cell::RefCell<Option<crate::dependency_manifest::ObservationLog>>,
        Option<crate::dependency_manifest::ObservationLog>,
    );
    impl Drop for RestoreLog<'_> {
        fn drop(&mut self) {
            *self.0.borrow_mut() = self.1.take();
        }
    }
    let previous = {
        let mut slot = macros.engine.dependency_log.borrow_mut();
        let taken = slot
            .as_mut()
            .map(|log| log.take_observations_for(capture.index as u32));
        std::mem::replace(&mut *slot, taken)
    };
    let _restore = RestoreLog(&macros.engine.dependency_log, previous);
    Ok(cache.analyzed(
        record,
        &file.source,
        compile_half_text,
        macros,
        analysis.program_namespaces(),
        declarations,
    ))
}

/// What a namespace's drain point reaches ([`merge_namespace`]).
struct Merging<'a, 'b> {
    macros: &'a MacroHost,
    warnings: &'a mut Vec<AnalysisWarning>,
    ordered: &'a [NamespaceSource],
    record: Option<&'a crate::dependency_manifest::LoaderRecord>,
    sources: &'a dyn SourceProvider,
    control: Option<&'a crate::evaluator::ExecutionControl>,
    cache: Option<&'a mut crate::compile_cache::CompileCache>,
    settled_observations: Option<&'a mut crate::dependency_manifest::ObservationLog>,
    sink: Option<&'a mut (dyn FnMut(crate::namespace_artifact::NamespaceCapture) + 'b)>,
    counts: &'a mut crate::compile_stats::CaptureCounts,
    cache_time: &'a mut Duration,
    timed: bool,
}

/// What a namespace's drain point gave the loader ([`merge_namespace`]).
struct DrainPoint {
    source_index: usize,
    /// The namespaces its bodies' lazy references name, in site order.
    lazy: Vec<(String, std::ops::Range<usize>, SourceHalf)>,
    /// The macro calls its units' charges executed.
    macro_calls: usize,
}

/// The drain point of the oldest namespace waiting for one
/// ([`NamespaceAnalysis::merge_front`]): take, charge and merge its units,
/// finish its artifact's bodies if it was captured, and publish it.
fn merge_namespace(
    analysis: &mut NamespaceAnalysis,
    captures: &mut std::collections::VecDeque<Option<PendingCapture>>,
    merging: Merging<'_, '_>,
) -> Result<Option<DrainPoint>, NamespaceCompileError> {
    let Merging {
        macros,
        warnings,
        ordered,
        record,
        sources,
        control,
        mut cache,
        settled_observations,
        sink,
        counts,
        cache_time,
        timed,
    } = merging;
    analysis.restore_warnings(warnings);
    let capture = captures.pop_front().flatten();
    let started = compile_stats::start(timed && capture.is_some());
    let start = capture.as_ref().map(|capture| {
        (
            analysis.begin_bodies_capture(capture.index, warnings, macros),
            macros.begin_namespace_work(),
        )
    });
    compile_stats::add(&mut counts.time, started);
    let calls_before = macros.executed_expansions();
    let merged = analysis
        .merge_front(macros, warnings)
        .map_err(|error| match error {
            crate::analyzer::DrainError::Unit(index, half, error) => {
                let file = &ordered[index];
                let message = error.to_string();
                file.error_at_half(half, error.span, message)
            }
            crate::analyzer::DrainError::Install(message) => match &capture {
                Some(capture) => NamespaceCompileError::new(format!(
                    "installing {}: {message}",
                    ordered[capture.index].name
                )),
                None => NamespaceCompileError::new(format!("installing: {message}")),
            },
        })?;
    let Some(merged) = merged else {
        return Ok(None);
    };
    if let Some(settled) = settled_observations
        && let Some(log) = macros.engine.dependency_log.borrow_mut().as_mut()
    {
        let taken = log.take_observations_for(merged.source_index as u32);
        settled.append_attributed(taken);
    }
    let point = DrainPoint {
        source_index: merged.source_index,
        lazy: merged.lazy.clone(),
        macro_calls: macros.executed_expansions() - calls_before,
    };
    let (Some(mut capture), Some((start, work))) = (capture, start) else {
        return Ok(Some(point));
    };
    let file = &ordered[capture.index];
    // Key deferred captures BEFORE `finish_bodies` consumes `captured_units`'s
    // `added` global lists so `declaration_view` sees every deferred `def`
    // identically to the pre-hit barrier.
    if let (Some(cache_ref), Some(record)) = (cache.as_deref_mut(), record)
        && matches!(capture.publication, PendingPublication::Unkeyed(_))
    {
        let key_started = compile_stats::start(timed);
        let PendingPublication::Unkeyed(deferred) =
            std::mem::replace(&mut capture.publication, PendingPublication::None)
        else {
            unreachable!()
        };
        let publication = key_pending_capture(
            &capture, deferred, true, analysis, ordered, record, sources, macros, control,
            cache_ref,
        )?;
        capture.publication = PendingPublication::Keyed(publication.map(Box::new));
        compile_stats::add(cache_time, key_started);
    }
    let started = compile_stats::start(timed);
    if let Ok(artifact) = &mut capture.artifact
        && let Err(reason) = analysis.finish_bodies(
            artifact,
            &capture.start,
            &start,
            &merged,
            capture.units.clone(),
            capture.registrations,
            macros,
            warnings,
            work,
        )
    {
        capture.artifact = Err(reason);
    }
    match &capture.artifact {
        Ok(artifact) => {
            counts.captured += 1;
            if timed {
                counts.bytes += artifact.approximate_bytes();
            }
        }
        Err(_) => counts.skipped += 1,
    }
    compile_stats::add(&mut counts.time, started);
    let started = compile_stats::start(timed);
    let publication = std::mem::replace(&mut capture.publication, PendingPublication::None);
    match (cache, publication) {
        (Some(cache), PendingPublication::Keyed(publication)) => {
            if let Some(publication) = publication {
                let compile_half_text = file
                    .compile_half
                    .as_deref()
                    .map(|cljc| cljc.source.as_str());
                cache.publish(
                    *publication,
                    &file.source,
                    compile_half_text,
                    sources,
                    capture.artifact,
                );
            }
        }
        _ => {
            if let Some(sink) = sink {
                sink(crate::namespace_artifact::NamespaceCapture {
                    namespace: file.name.clone(),
                    artifact: capture.artifact,
                });
            }
        }
    }
    compile_stats::add(cache_time, started);
    Ok(Some(point))
}

#[cfg(light_bbp)]
#[path = "bbp_forms.rs"]
mod bbp_forms;

#[path = "parallel_top_level.rs"]
mod parallel_top_level;

fn analyze_entry<const FROM_ROOTS: bool>(
    entry: &str,
    sources: &dyn SourceProvider,
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    recorders: EntryRecorders<'_>,
) -> Result<(crate::Program, Vec<(PathBuf, String)>), NamespaceCompileError> {
    if !valid_namespace(entry) {
        return Err(NamespaceCompileError::new(
            "invalid entry namespace: use dot-separated ASCII names; js is reserved",
        ));
    }
    let mut loader = Loader {
        sources,
        #[cfg(light_bbp)]
        from_roots: FROM_ROOTS,
        entry: entry.to_owned(),
        states: HashMap::new(),
        stack: Vec::new(),
        ordered: Vec::new(),
        warning_mode: options.warning_mode,
        record: (recorders.manifest.is_some() || recorders.cache.is_some()).then(Default::default),
        slots: parse_slots(recorders.slots),
        parses: ParseRecords::default(),
        pooled_times: Vec::new(),
        parse_pool: None,
        // Its own log: the perturbation's is the unit pool's assignment.
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        perturbation: recorders
            .perturbation
            .clone()
            .map(|p| crate::scheduler::Perturbation {
                log: Default::default(),
                ..p
            }),
    };
    let warnings_start = warnings.len();
    let record_module = recorders.module;
    let result = analyze_entry_with_loader(
        &mut loader,
        entry,
        sources,
        macros,
        options,
        warnings,
        recorders,
    );
    locate_warnings(&loader.ordered, &mut warnings[warnings_start..]);
    let mut program = result?;
    if let Some(module) = record_module {
        module
            .link(&mut program)
            .map_err(NamespaceCompileError::new)?;
    }
    let mut files = Vec::with_capacity(loader.ordered.len());
    let mut compile_halves = Vec::new();
    for (index, file) in loader.ordered.into_iter().enumerate() {
        files.push((file.path, std::sync::Arc::unwrap_or_clone(file.source)));
        if let Some(cljc) = file.compile_half {
            compile_halves.push((
                index,
                cljc.path,
                std::sync::Arc::unwrap_or_clone(cljc.source),
            ));
        }
    }
    if !compile_halves.is_empty() {
        let mut indices = vec![None; files.len()];
        for (source_index, path, source) in compile_halves {
            let extra = files.len();
            files.push((path, source));
            indices[source_index] = Some(extra);
        }
        program.compile_half_sources = indices;
    }
    Ok((program, files))
}

#[allow(clippy::too_many_arguments)]
fn analyze_entry_with_loader(
    loader: &mut Loader<'_>,
    entry: &str,
    sources: &dyn SourceProvider,
    macros: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    recorders: EntryRecorders<'_>,
) -> Result<crate::Program, NamespaceCompileError> {
    let EntryRecorders {
        module,
        mut stats,
        manifest,
        mut capture,
        install,
        reserve,
        control,
        mut cache,
        slots,
        blockers,
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        perturbation,
    } = recorders;
    // V8 is initialized before this compilation starts a thread: the load
    // pool's now, the analysis workers' later.
    #[cfg(light_v8)]
    crate::v8_evaluator::initialize_platform();
    let cache_reservation = cache
        .as_deref()
        .filter(|_| reserve.is_none())
        .map(|cache| cache.reservation().clone());
    let reserve = reserve.or(cache_reservation.as_ref());
    // The cache captures each namespace it analyzes, to publish it.
    let capturing = capture.is_some() || cache.is_some();
    if let Some(reservation) = reserve {
        crate::generated_names::reserve(&reservation.to);
    }
    // Every number the allocators give from here on is this compilation's.
    let names_start = crate::generated_names::current();
    let mut install_counts = crate::compile_stats::InstallCounts::default();
    let timed = stats.is_some();
    let begun = compile_stats::start(timed);
    // The exclusive-stage trace of `--stats` ([`crate::compile_trace`]).
    let recording = timed.then(crate::compile_trace::record);
    if timed {
        crate::wait_timeline::start_from_environment();
    }
    let mut resolve_parse = Duration::ZERO;
    let started = compile_stats::start(timed);
    if let Some(module) = module {
        if module.entry().map_err(NamespaceCompileError::new)? != entry {
            return Err(NamespaceCompileError::new("module entry mismatch"));
        }
        for ns in module.roots() {
            loader.load(ns)?;
        }
    } else {
        loader.load(entry)?;
    }
    compile_stats::add(&mut resolve_parse, started);
    // `--stats`: the parsed trees the loader holds.
    let mut trees = timed.then(ParsedTrees::default);
    if let Some(trees) = &mut trees {
        trees.loaded(&loader.ordered);
    }
    let eager_end =
        loader.ordered.len().checked_sub(1).ok_or_else(|| {
            NamespaceCompileError::new(format!("no source for namespace {entry}"))
        })?;
    let entry_index = module.is_none().then_some(eager_end);
    let initial_warnings = warnings.len();
    source_warnings(&loader.ordered, 0, options, warnings);
    let analysis_started = compile_stats::start(timed);
    // Lazily reached sources are resolved and parsed between analyses.
    let mut lazy_parse = Duration::ZERO;
    // The persistent cache's lookups and publications, outside `analysis`.
    let mut cache_time = Duration::ZERO;
    let mut analysis = NamespaceAnalysis::new(macros);
    analysis.set_initial_warnings(initial_warnings);
    analysis.begin_generated_names(names_start);
    // Each namespace's macro-free units may be analyzed on the pool.
    analysis.unit_slots = parse_slots(slots);
    if let Some(cache) = cache.as_deref_mut() {
        cache.set_slots(analysis.unit_slots);
    }
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    let fresh_isolates = perturbation.as_ref().is_some_and(|p| p.fresh_isolates);
    #[cfg(not(any(debug_assertions, feature = "scheduling-stress")))]
    let fresh_isolates = false;
    let fresh_isolates =
        fresh_isolates || std::env::var_os("LIGHT_CLJS_FRESH_UNIT_ISOLATES").is_some();
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    if let Some(perturbation) = perturbation
        && let Some(session) = macros.session_handle()
    {
        session.perturb(perturbation);
    }
    // The compilation's session exists from here on.
    if let Some(reservation) = reserve
        && let Some(session) = macros.session_handle()
    {
        session
            .reserve_gensyms(&reservation.gensyms, reservation.gensym_to)
            .map_err(NamespaceCompileError::new)?;
    }
    if timed {
        analysis.deferred_time = Some(Duration::ZERO);
        if let Some(session) = macros.session_handle() {
            session.measure_queued_ir();
        }
    }
    let mut capture_counts = crate::compile_stats::CaptureCounts::default();
    if capturing && let Some(session) = macros.session_handle() {
        session.begin_capture();
        session.log_gensyms().map_err(NamespaceCompileError::new)?;
        session
            .log_namespaces()
            .map_err(NamespaceCompileError::new)?;
    }
    // Analysis logs what it observes beyond the `ns` forms only while a
    // manifest is recorded, and stops when this compilation ends, however.
    let observations = (manifest.is_some() || cache.is_some()).then(|| {
        *macros.engine.dependency_log.borrow_mut() =
            Some(crate::dependency_manifest::ObservationLog {
                configuration: Some(macros.tables.configuration.fingerprint()),
                ..Default::default()
            });
        ObservationGuard(macros.engine.dependency_log.clone())
    });
    // `light.build` serves this compilation, with the provider's resources.
    let build = crate::build_services::BuildGuard::enter(
        &macros.engine.build,
        sources.resources(),
        macros.tables.configuration.clone(),
    );
    // The artifacts captured of the namespaces waiting to merge their
    // units, in the analysis's order (`None` for one not captured): each is
    // finished when its units merge, after the next namespace's top-level
    // pass, and published then.
    let mut captures: std::collections::VecDeque<Option<PendingCapture>> = Default::default();
    let mut index = 0;
    // With `--jobs N` the build's deferred units are analyzed on one pool
    // for the whole build of N-1 workers, as many as the macro memory limit
    // allows each in a V8 isolate of its own, sharing the build's
    // cancellation and macro memory limit, one pool for them all
    // (light-cljs-341), and the others without an engine, which take only
    // macro-free units (light-cljs-437). While artifacts are captured or a
    // manifest is recorded, a worker's unit hands what its analysis
    // observed and what capture records of it to the coordinator, which
    // adds them where it charges the unit, in unit order
    // (docs/compiler-concurrency.md, "As built (light-cljs-374)").
    let memory_limit = macros.evaluator_options.memory_limit;
    let isolates =
        crate::compilation_session::pool_isolate_count(memory_limit, analysis.unit_slots);
    #[cfg(light_bbp)]
    let (isolates, watch_earlier) = if !macros.tables.interactive
        && macros.engine.script_host.is_none()
        && macros.data_reader_count() == 0
        && install.is_none()
        && macros.use_form_graphs(|| bbp_forms::eligible(&loader.ordered))
        && let Some(session) = macros.session_handle()
    {
        session
            .shared()
            .set_goose_workers(analysis.unit_slots.get());
        if let Some(cache) = cache.as_deref_mut() {
            cache.select_compiler(macros);
        }
        (analysis.unit_slots.get(), false)
    } else {
        // Decide before reserving shares, even if lookup delays pool startup.
        // Service forwarded requests during pipe reads only for our filesystem
        // provider. Embedder callbacks could reenter with the buffer borrowed.
        let can_watch = loader.from_roots
            && !macros.tables.interactive
            && macros.engine.script_host.is_none()
            && macros.data_reader_count() == 0
            && install.is_none()
            && blockers.is_empty()
            && !options.warning_mode
            && !fresh_isolates
            && matches!(
                std::env::var("LIGHT_CLJS_BBP_BALANCE").as_deref(),
                Ok("1") | Err(std::env::VarError::NotPresent)
            );
        if can_watch
            && macros.tables.default_bbp_worker
            && memory_limit == crate::evaluator::DEFAULT_MEMORY_LIMIT
            && analysis.unit_slots.workers() > 0
            && (reserve.is_none() || cache_reservation.is_some())
            && let Some(session) = macros.session_handle()
        {
            let isolates = session
                .shared()
                .plan_default_bbp_worker(&macros.evaluator_options, analysis.unit_slots);
            (isolates, true)
        } else {
            // Explicit limits already fund the workers. A cache's own
            // reservation and capture need the same watch as uncached work.
            let balanced =
                can_watch && isolates > 1 && (reserve.is_none() || cache_reservation.is_some());
            (isolates, balanced)
        }
    };
    let can_pool_engines = cfg!(any(light_v8, light_bbp))
        && isolates > 1
        && macros.engine.script_host.is_none()
        && !macros.tables.interactive;
    #[cfg(light_bbp)]
    let mut late_fork = None;
    #[cfg(light_native)]
    if can_pool_engines && let Some(session) = macros.session_handle() {
        // An engine can start before the first miss decides whether to start
        // the pool, so its memory budget must already include worker shares.
        #[cfg(light_bbp)]
        if !fresh_isolates
            && !session.shared().form_graphs()
            && std::env::var("LIGHT_CLJS_BBP_PROJECT_FORK").as_deref() == Ok("1")
        {
            // One early engine, two fresh engines and dedicated plain
            // capacity. Smaller pools keep their ordinary project donor.
            let limit = if watch_earlier
                && isolates == 4
                && analysis.unit_slots.get() > isolates
                && !capturing
                && reserve.is_none()
            {
                crate::compilation_session::CompilationSession::late_fork_limit(
                    loader.ordered.len(),
                )
            } else {
                None
            };
            session
                .shared()
                .plan_project_image(isolates, macros, limit.is_some());
            if let Some(limit) = limit
                && session.shared().late_project_image()
            {
                late_fork = Some((session.clone(), limit, std::time::Instant::now()));
            }
        }
        session.plan_engine_pool(isolates);
    }
    let mut initial_environment = (analysis.unit_slots.get() > 1).then(|| macros.environment());
    let mut pool_started = false;
    let mut parallel_top: Option<parallel_top_level::ParallelTopLevel> = None;
    let parallel_recording = crate::macro_host::UnitRecording {
        observe: observations.is_some(),
        capture: capturing,
    };
    let parallel_top_eligible = !macros.tables.interactive
        && macros.engine.script_host.is_none()
        && install.is_none()
        && blockers.is_empty()
        // In `warning_mode`, non-macro namespaces drain units inline per form
        // instead of queuing deferred-unit batches, so enabling lookahead
        // namespaces at `--jobs 2` keeps the single worker busy instead of
        // starving deferred units.
        && (analysis.unit_slots.get() >= 3
            || (options.warning_mode && analysis.unit_slots.get() >= 2));
    // Start the unit pool, macro bootstrap, and parallel top-level scheduler
    // lazily on the first actual cache miss (or immediately when no cache or
    // external artifact lookup is active), so 100% warm cache builds incur
    // zero V8 bootstrap and zero worker-pool spawn.
    macro_rules! ensure_pool_started {
        ($at_index:expr) => {{
            if !pool_started {
                pool_started = true;
                if analysis.unit_slots.get() > 1
                    && let Some(session) = macros.session_handle()
                {
                    use crate::compilation_session::PoolEngines;
                    let engines = if can_pool_engines {
                        if fresh_isolates {
                            PoolEngines::Fresh
                        } else {
                            PoolEngines::Persistent
                        }
                    } else {
                        PoolEngines::None
                    };
                    if !cfg!(light_bbp) && engines != PoolEngines::None {
                        // Every isolate installs the bootstrap units: they are compiled
                        // before the build's deadline starts (light-cljs-378).
                        crate::compiler_bootstrap::prepare(macros)
                            .map_err(NamespaceCompileError::new)?;
                    }
                    if let Some(cache) = cache.as_deref_mut() {
                        cache.shutdown_lookup_pool();
                    }
                    #[cfg(light_bbp)]
                    if watch_earlier && isolates > 2 {
                        session.shared().order_engine_claims();
                    }
                    // Set the ticket policy once, before the first submission.
                    // Late admission can widen a queue with jobs already in it.
                    #[cfg(light_bbp)]
                    if watch_earlier
                        && (isolates == 2 || (isolates > 2 && !parallel_recording.observe))
                        && engines == PoolEngines::Persistent
                        && macros.tables.bbp_drain_assist
                        && !capturing
                        && reserve.is_none()
                        && matches!(
                            std::env::var("LIGHT_CLJS_BBP_ASSIST").as_deref(),
                            Ok("1") | Err(std::env::VarError::NotPresent)
                        )
                    {
                        session.shared().enable_drain_assist(parallel_recording);
                    }
                    let started = session.start_pool(
                        analysis.unit_slots,
                        engines,
                        isolates,
                        initial_environment
                            .take()
                            .unwrap_or_else(|| macros.environment()),
                        parallel_recording,
                    );
                    if let Err(error) = started {
                        macros.evaluator_options.memory_limit = memory_limit;
                        return Err(NamespaceCompileError::new(error));
                    }
                    if let Some(cache) = cache.as_deref_mut() {
                        cache.set_pool(session.pool_task_submitter());
                    }
                }
                analysis
                    .flush_deferred_registry(macros)
                    .map_err(NamespaceCompileError::new)?;
                if parallel_top_eligible
                    && let Some(policy) = macros
                        .session_handle()
                        .and_then(|session| session.pool_policy())
                {
                    let mut parallel =
                        parallel_top_level::ParallelTopLevel::new(policy, analysis.unit_slots);
                    #[cfg(light_bbp)]
                    if watch_earlier {
                        parallel.admit_engine_workers(policy.engine_workers);
                    }
                    let at: usize = $at_index;
                    for prev in 0..at {
                        parallel.note_published(prev, &loader.ordered[prev].name, false);
                    }
                    parallel.extend_graph(&loader.ordered);
                    parallel_top = Some(parallel);
                }
            }
        }};
    }
    if cache.is_none() && install.is_none() {
        ensure_pool_started!(0);
    } else if analysis.unit_slots.get() > 1 && !macros.tables.interactive {
        analysis.set_defer_registry(true);
    }
    // A cache blocker and its consumers keep their units on this thread's
    // isolate (docs/compiler-concurrency.md, "As built (light-cljs-340)").
    let mut blocked = crate::cache_policy::BlockerReach::new(blockers);
    // The units a namespace's dispatch keeps on this thread are recorded as
    // a worker's are, at every `--jobs` value, and charged at its drain
    // point (docs/compiler-concurrency.md, "As built (light-cljs-391)").
    if let Some(session) = macros.session_handle() {
        session.set_recording(crate::macro_host::UnitRecording {
            observe: observations.is_some(),
            capture: capturing,
        });
    }
    // For manifest-only builds (`cache.is_none()`), observations are drained
    // per namespace in canonical `0, 1, 2, ...` order at `merge_namespace`
    // instead of stalling after every namespace (light-cljs-1103).
    let mut settled_observations = (observations.is_some() && cache.is_none()).then(|| {
        crate::dependency_manifest::ObservationLog {
            configuration: Some(macros.tables.configuration.fingerprint()),
            ..Default::default()
        }
    });
    let stats_base = stats.as_ref().map_or(0, |stats| stats.namespaces.len());
    // A cancelled build reports its cancellation, whatever the drain points
    // of the namespaces it leaves give.
    let mut cancelled = false;
    // A drain point that failed is the error: the namespaces after it
    // come later, and their units may never start (`SharedCatalog::admits`).
    let mut drain_failed = false;
    // How many sources were loaded when each namespace waiting for its drain
    // point began, and that of the one whose drain point failed: the sources
    // loaded after it are read only because later namespaces ran, which a
    // build with one slot stops before, so their warnings are not reported.
    let mut lazy_marks: std::collections::VecDeque<(usize, usize)> = Default::default();
    let mut failed_mark: Option<(usize, usize)> = None;
    // The lazy references of source `requester` reach their sources now.
    macro_rules! visit_lazy {
        ($lazy:expr, $requester:expr) => {{
            let requester: usize = $requester;
            let loaded = loader.ordered.len();
            let started = compile_stats::start(timed);
            for (namespace, span, half) in $lazy {
                if let Some(record) = &mut loader.record {
                    record.lazy.push((requester as u32, namespace.clone()));
                }
                loader.visit_lazy(&namespace, requester).map_err(|error| {
                    if error.path.is_none() {
                        let file = &loader.ordered[requester];
                        let (path, source) = file.half_path_source(half);
                        error.at(path, source, span)
                    } else {
                        error
                    }
                })?;
            }
            compile_stats::add(&mut lazy_parse, started);
            if let Some(trees) = &mut trees {
                trees.loaded(&loader.ordered);
            }
            source_warnings(&loader.ordered, loaded, options, warnings);
        }};
    }
    // The drain point of the oldest namespace waiting for one, whose
    // bodies' lazy references are read then: whether there was one.
    macro_rules! drain_front {
        () => {{
            let mark = lazy_marks.pop_front().unwrap_or((usize::MAX, usize::MAX));
            let point = merge_namespace(
                &mut analysis,
                &mut captures,
                Merging {
                    macros,
                    warnings,
                    ordered: &loader.ordered,
                    record: loader.record.as_ref(),
                    sources,
                    control,
                    cache: cache.as_deref_mut(),
                    settled_observations: settled_observations.as_mut(),
                    sink: capture.as_deref_mut(),
                    counts: &mut capture_counts,
                    cache_time: &mut cache_time,
                    timed,
                },
            )
            .inspect_err(|_| {
                drain_failed = true;
                failed_mark = Some(mark);
            })?;
            match point {
                Some(point) => {
                    if let Some(stats) = stats.as_deref_mut()
                        && let Some(namespace) =
                            stats.namespaces.get_mut(stats_base + point.source_index)
                    {
                        namespace.macro_calls += point.macro_calls;
                    }
                    visit_lazy!(point.lazy, point.source_index);
                    true
                }
                None => false,
            }
        }};
    }
    let looped = (|| -> Result<(), NamespaceCompileError> {
        loop {
            // Past the last source, the namespaces still waiting reach
            // their drain points, whose lazy references may load more.
            let draining = index >= loader.ordered.len();
            // The failure can be in a later pending namespace. Keep using
            // the ordinary merge, including its warnings and lazy loads.
            #[cfg(light_bbp)]
            let draining = draining || analysis.drain_window_failed;
            if draining {
                if !drain_front!() {
                    break;
                }
                continue;
            }
            if let Some(parallel) = parallel_top.as_mut() {
                #[cfg(light_bbp)]
                if let Some((session, limit, start)) = &late_fork
                    && let Some(admitted) =
                        session.admit_late_workers(index, *limit, start.elapsed())
                {
                    parallel.admit_engine_workers(admitted);
                    late_fork = None;
                }
                parallel.extend_graph(&loader.ordered);
                let cache_ref = cache.as_deref();
                parallel.dispatch_ready(
                    index,
                    entry_index,
                    &loader.ordered,
                    &mut analysis,
                    macros,
                    &build,
                    options,
                    parallel_recording,
                    |name| cache_ref.is_some_and(|c| c.has_candidates(name)),
                );
            }
            let mark = loader.ordered.len();
            {
                let file = &loader.ordered[index];
                let runtime_symbols = file
                    .syntax
                    .nodes
                    .iter()
                    .filter(|node| matches!(node.kind, crate::parser::NodeKind::Symbol))
                    .map(|node| &file.source[node.span.clone()]);
                let cljc_symbols = file.compile_half.iter().flat_map(|cljc| {
                    cljc.syntax
                        .nodes
                        .iter()
                        .filter(|node| matches!(node.kind, crate::parser::NodeKind::Symbol))
                        .map(|node| &cljc.source[node.span.clone()])
                });
                analysis.main_isolate = blocked.admit(
                    &file.name,
                    &file.requires,
                    &file.aliases,
                    cljc_symbols.chain(runtime_symbols),
                );
                let source_len = file.source.len()
                    + file
                        .compile_half
                        .as_deref()
                        .map_or(0, |cljc| cljc.source.len());
                crate::compile_trace::namespace(index, &file.name, source_len, &file.requires);
                macros.observe(|log| log.window = index as u32);
                if let Some(session) = macros.session_handle() {
                    session.set_namespace_source(index);
                }
                build.analyze(index, &file.name, file.path.to_str());
                // A cancelled compilation stops at the next namespace.
                if let Some(reason) = control.and_then(|control| control.check().err()) {
                    cancelled = true;
                    return Err(NamespaceCompileError::new(format!(
                        "compiling {}: {}",
                        file.name, reason.0
                    )));
                }
            }
            let calls_before = macros.executed_expansions();
            // An artifact installs at the frontier its analysis would have run.
            let started = compile_stats::start(timed);
            // Soundness barrier for mixed miss->hit builds (light-cljs-1103):
            // only flush & key queued unkeyed earlier namespaces when the next
            // namespace actually has cache candidates in the snapshot.
            let mut looked_up = false;
            let has_candidates = cache
                .as_deref()
                .is_some_and(|c| c.has_candidates(&loader.ordered[index].name));
            if has_candidates
                && let (Some(cache_mut), Some(record)) = (cache.as_deref_mut(), &loader.record)
            {
                // The barrier skips macro-free units, so a queued observation
                // can wait on a later producer after a skipped unit fails.
                #[cfg(light_bbp)]
                let earlier = (watch_earlier && pool_started).then(|| {
                    crate::compilation_session::watch_earlier_units(
                        macros,
                        analysis.pending_unit_ids(),
                    )
                });
                let mut barrier_failed = false;
                for slot in &mut captures {
                    let Some(pending) = slot.as_mut() else {
                        continue;
                    };
                    if !matches!(pending.publication, PendingPublication::Unkeyed(_)) {
                        continue;
                    }
                    if analysis.settle_pending(pending.index, macros).is_err() {
                        barrier_failed = true;
                        break;
                    }
                    let PendingPublication::Unkeyed(deferred) =
                        std::mem::replace(&mut pending.publication, PendingPublication::None)
                    else {
                        unreachable!()
                    };
                    let publication = key_pending_capture(
                        pending,
                        deferred,
                        false,
                        &analysis,
                        &loader.ordered,
                        record,
                        sources,
                        macros,
                        control,
                        cache_mut,
                    )?;
                    pending.publication = PendingPublication::Keyed(publication.map(Box::new));
                }
                #[cfg(light_bbp)]
                drop(earlier);
                if barrier_failed {
                    // Drain from the front to report the earliest
                    // failing namespace identically to `--jobs 1`.
                    while drain_front!() {}
                }
            }
            let file = &loader.ordered[index];
            let at = |(half, error): (SourceHalf, AnalysisError)| {
                let message = error.to_string();
                file.error_at_half(half, error.span, message)
            };
            let cached = match (cache.as_deref_mut(), &loader.record) {
                (Some(cache), Some(record)) if has_candidates => {
                    looked_up = true;
                    let build_control = control.cloned();
                    let session_control = macros.engine.interactive_control.clone().or_else(|| {
                        macros
                            .engine
                            .bootstrap
                            .as_ref()
                            .map(|b| b.evaluator.control())
                    });
                    let cancelled: std::sync::Arc<dyn Fn() -> bool + Send + Sync> =
                        std::sync::Arc::new(move || {
                            build_control.as_ref().is_some_and(|c| c.check().is_err())
                                || session_control.as_ref().is_some_and(|c| c.check().is_err())
                        });
                    let text_of = |i: usize| {
                        let source = &loader.ordered[i];
                        (
                            source.source.as_str(),
                            source
                                .compile_half
                                .as_deref()
                                .map(|cljc| cljc.source.as_str()),
                        )
                    };
                    cache
                        .lookup_batched(record, index, &text_of, sources, cancelled)
                        .map_err(|message| {
                            NamespaceCompileError::new(format!("loading {}: {message}", file.name))
                        })?
                }
                _ => None,
            };
            compile_stats::add(&mut cache_time, started);
            let mut mutated_foreign = false;
            let installed = if let Some(artifact) = cached {
                let started = compile_stats::start(timed);
                let path = file.path.to_string_lossy();
                let compile_half = file
                    .compile_half
                    .as_deref()
                    .map(|cljc| (cljc.path_display.as_str(), cljc.source.as_str()));
                let globals_before = analysis.globals_len();
                let has_patches = !artifact.patches.is_empty();
                let outcome = analysis.install_validated(
                    artifact,
                    &crate::artifact_install::InstallSource {
                        namespace: &file.name,
                        path: &path,
                        text: &file.source,
                        compile_half,
                        entry: Some(index) == entry_index,
                        options,
                        control,
                    },
                    macros,
                );
                compile_stats::add(&mut install_counts.time, started);
                match outcome {
                    Ok(()) => {
                        if parallel_top.is_some() {
                            mutated_foreign = has_patches
                                || analysis
                                    .program()
                                    .globals
                                    .range(globals_before..analysis.program().globals.len())
                                    .any(|g| g.declared && g.namespace != file.name);
                        }
                        if let Some(cache) = cache.as_deref_mut() {
                            cache.installed(macros);
                        }
                        install_counts.installed.push(file.name.clone());
                        crate::compile_trace::installed(index);
                        true
                    }
                    Err(crate::artifact_install::InstallError::Refused(reason)) => {
                        if let Some(cache) = cache.as_deref_mut() {
                            cache.refused(&reason);
                        }
                        install_counts.refused.push((file.name.clone(), reason));
                        false
                    }
                    Err(crate::artifact_install::InstallError::Failed(message)) => {
                        return Err(NamespaceCompileError::new(format!(
                            "installing {}: {message}",
                            file.name
                        ))
                        .at(&file.path, &file.source, 0..0));
                    }
                }
            } else if let Some(artifact) = install.and_then(|lookup| lookup(&file.name)) {
                let started = compile_stats::start(timed);
                let path = file.path.to_string_lossy();
                let compile_half = file
                    .compile_half
                    .as_deref()
                    .map(|cljc| (cljc.path_display.as_str(), cljc.source.as_str()));
                let globals_before = analysis.globals_len();
                let outcome = analysis.install(
                    artifact,
                    &crate::artifact_install::InstallSource {
                        namespace: &file.name,
                        path: &path,
                        text: &file.source,
                        compile_half,
                        entry: Some(index) == entry_index,
                        options,
                        control,
                    },
                    macros,
                );
                compile_stats::add(&mut install_counts.time, started);
                match outcome {
                    Ok(()) => {
                        if parallel_top.is_some() {
                            mutated_foreign = !artifact.patches.is_empty()
                                || analysis
                                    .program()
                                    .globals
                                    .range(globals_before..analysis.program().globals.len())
                                    .any(|g| g.declared && g.namespace != file.name);
                        }
                        install_counts.installed.push(file.name.clone());
                        crate::compile_trace::installed(index);
                        true
                    }
                    Err(crate::artifact_install::InstallError::Refused(reason)) => {
                        install_counts.refused.push((file.name.clone(), reason));
                        false
                    }
                    Err(crate::artifact_install::InstallError::Failed(message)) => {
                        return Err(NamespaceCompileError::new(format!(
                            "installing {}: {message}",
                            file.name
                        ))
                        .at(&file.path, &file.source, 0..0));
                    }
                }
            } else {
                false
            };
            if installed {
                captures.push_back(None);
                lazy_marks.push_back((mark, index));
            } else {
                if !pool_started {
                    ensure_pool_started!(index);
                    if let Some(parallel) = parallel_top.as_mut() {
                        let cache_ref = cache.as_deref();
                        parallel.dispatch_ready(
                            index,
                            entry_index,
                            &loader.ordered,
                            &mut analysis,
                            macros,
                            &build,
                            options,
                            parallel_recording,
                            |name| cache_ref.is_some_and(|c| c.has_candidates(name)),
                        );
                    }
                }
                // A speculative pass can already be looping on a worker.
                // Keep watching through publication, including kept units.
                #[cfg(light_bbp)]
                let _earlier = if watch_earlier {
                    let ids = analysis.pending_unit_ids();
                    // Help only before installing the pass watch. Each claim
                    // needs its own shorter prefix, excluding the producer.
                    if let Some(parallel) = parallel_top.as_ref()
                        && let Some(session) = macros.session_handle()
                        && session
                            .assist_namespace_wait(macros, &ids, || parallel.can_assist_wait(index))
                    {
                        analysis.drain_window_failed = true;
                        continue;
                    }
                    Some(crate::compilation_session::watch_earlier_units(macros, ids))
                } else {
                    None
                };
                let parallel_ready = if let Some(parallel) = parallel_top.as_mut() {
                    match parallel
                        .take_or_wait(index, file, &analysis, macros)
                        .map_err(NamespaceCompileError::new)?
                    {
                        Some(Ok(ready)) => Some(ready),
                        Some(Err(error)) => return Err(at(error)),
                        None => None,
                    }
                } else {
                    None
                };
                let (names_from, work, captured, globals_end) =
                    if let Some(parallel_top_level::ReadyNamespace {
                        mut publication,
                        metadata,
                        overlay,
                        resolution,
                        snap_globals_len,
                    }) = parallel_ready
                    {
                        let names_from = crate::generated_names::current();
                        let work = capturing.then(|| macros.begin_namespace_work());
                        let captured = capturing.then(|| {
                            let started = compile_stats::start(timed);
                            let start = analysis.begin_capture(warnings, macros);
                            compile_stats::add(&mut capture_counts.time, started);
                            (start, resolution)
                        });
                        let canonical_globals_len = analysis.globals_len();
                        let session = macros.session_handle().expect("compilation session");
                        let dispatched_local = publication.dispatched_local_ids();
                        let any_engine = publication.any_may_enter_engine();
                        mutated_foreign = publication.mutated_foreign_ns();
                        publication
                            .charge(macros)
                            .map_err(|error| at((SourceHalf::Runtime, error)))?;
                        let (base_unit_id, pooled_pairs) = session
                            .publish_overlay(
                                overlay,
                                macros,
                                &dispatched_local,
                                analysis.unit_slots.get() > 1 && !analysis.main_isolate,
                                snap_globals_len,
                                canonical_globals_len,
                            )
                            .map_err(NamespaceCompileError::new)?;
                        macros
                            .publish_namespace_metadata(&metadata)
                            .map_err(NamespaceCompileError::new)?;
                        let charged = (
                            macros.engine.expansions.get(),
                            macros.engine.generated_nodes.get(),
                        );
                        let pooled: Vec<usize> = if !pooled_pairs.is_empty()
                            && session.submit_units(pooled_pairs.clone(), charged)
                        {
                            pooled_pairs.into_iter().map(|(id, _)| id).collect()
                        } else {
                            session.note_charged(charged);
                            Vec::new()
                        };
                        if any_engine {
                            macros.start_session_engine();
                        }
                        let mut given = pooled.iter().copied().peekable();
                        for &local_id in &dispatched_local {
                            let id = if local_id >= crate::compilation_session::LOCAL_UNIT_BASE {
                                base_unit_id
                                    + (local_id - crate::compilation_session::LOCAL_UNIT_BASE)
                            } else {
                                local_id
                            };
                            if given.next_if_eq(&id).is_some() {
                                continue;
                            }
                            if session.analyze_held(id, None).is_err() {
                                break;
                            }
                        }
                        analysis.publish_overlay_namespace(
                            publication,
                            base_unit_id,
                            pooled,
                            warnings,
                        );
                        lazy_marks.push_back((mark, index));
                        if analysis.kept_unit_failed(macros) {
                            if let Some(stats) = stats.as_deref_mut() {
                                stats.namespaces.push(compile_stats::NamespaceStats {
                                    name: file.name.clone(),
                                    macro_calls: macros.executed_expansions() - calls_before,
                                });
                            }
                            return Err(NamespaceCompileError::new(format!(
                                "compiling {}: a deferred unit failed",
                                file.name
                            )));
                        }
                        (names_from, work, captured, analysis.globals_len())
                    } else {
                        let names_from = crate::generated_names::current();
                        let work = capturing.then(|| macros.begin_namespace_work());
                        let traced = crate::compile_trace::enter(
                            crate::compile_trace::Stage::PrepareSource,
                            index,
                            None,
                        );
                        let resolution = prepare_source(macros, file).map_err(at)?;
                        drop(traced);
                        let captured = capturing.then(|| {
                            let started = compile_stats::start(timed);
                            let start = analysis.begin_capture(warnings, macros);
                            compile_stats::add(&mut capture_counts.time, started);
                            (start, resolution.clone())
                        });
                        let input = NamespaceInput {
                            name: &file.name,
                            source: &file.source,
                            syntax: &file.syntax,
                            aliases: &file.aliases,
                            requires: &file.requires,
                        };
                        let globals_before = analysis.globals_len();
                        analysis
                            .analyze(
                                &input,
                                file.compile_half_input(),
                                resolution,
                                Some(index) == entry_index,
                                macros,
                                options,
                                warnings,
                            )
                            .map_err(at)?;
                        let globals_end = analysis.globals_len();
                        if parallel_top.is_some() {
                            mutated_foreign = analysis
                                .program()
                                .globals
                                .range(globals_before..globals_end)
                                .any(|g| g.declared && g.namespace != file.name);
                        }
                        lazy_marks.push_back((mark, index));
                        // A unit kept on this thread that failed stops the build
                        // now, before any later top-level pass, as with one slot
                        // always; its drain point, which the failure's drains
                        // reach, reports it.
                        if analysis.kept_unit_failed(macros) {
                            if let Some(stats) = stats.as_deref_mut() {
                                stats.namespaces.push(compile_stats::NamespaceStats {
                                    name: file.name.clone(),
                                    macro_calls: macros.executed_expansions() - calls_before,
                                });
                            }
                            return Err(NamespaceCompileError::new(format!(
                                "compiling {}: a deferred unit failed",
                                file.name
                            )));
                        }
                        (names_from, work, captured, globals_end)
                    };
                if let (Some((start, resolution)), Some(work)) = (captured, work) {
                    let started = compile_stats::start(timed);
                    let path = file.path.to_string_lossy();
                    let artifact = analysis.finish_capture(
                        &start,
                        crate::artifact_capture::CaptureInput {
                            namespace: &file.name,
                            path: &path,
                            source_length: file.source.len(),
                            compile_half: file
                                .compile_half
                                .as_deref()
                                .map(|cljc| (cljc.path_display.as_str(), cljc.source.len())),
                            entry: Some(index) == entry_index,
                            resolution: &resolution,
                            aliases: &file.aliases,
                            requires: &file.requires,
                            names_from,
                            options,
                            work,
                            control,
                        },
                        macros,
                        warnings,
                    );
                    let (units, registrations) = match macros.session_handle() {
                        Some(session) => {
                            let (units, registrations, _) = session.capture_marks();
                            (start.units()..units, registrations)
                        }
                        None => (0..0, 0),
                    };
                    compile_stats::add(&mut capture_counts.time, started);
                    let publication = if cache.is_some() && loader.record.is_some() {
                        let forms = file
                            .syntax
                            .roots
                            .iter()
                            .map(|root| file.syntax.nodes[root.0].span.clone())
                            .collect();
                        PendingPublication::Unkeyed(DeferredKeying {
                            source_name: resolution.source_name,
                            forms,
                            globals_end,
                            looked_up,
                        })
                    } else {
                        PendingPublication::None
                    };
                    captures.push_back(Some(PendingCapture {
                        index,
                        start,
                        units,
                        registrations,
                        artifact,
                        publication,
                    }));
                } else {
                    captures.push_back(None);
                }
            }
            if let Some(parallel) = parallel_top.as_mut() {
                parallel.note_published(index, &file.name, mutated_foreign);
            }
            // Its warnings wait with it for its drain point.
            analysis.hold_warnings(warnings);
            if let Some(stats) = stats.as_deref_mut() {
                stats.namespaces.push(compile_stats::NamespaceStats {
                    name: file.name.clone(),
                    macro_calls: macros.executed_expansions() - calls_before,
                });
            }
            // Deferred definitions own their forms and resolution snapshots now.
            // Keep source text for diagnostics, but release each parsed tree as
            // soon as analysis finishes instead of retaining all trees until the
            // last namespace (including lazily discovered ones) has completed.
            loader.ordered[index].syntax = std::sync::Arc::new(SyntaxTree {
                nodes: Vec::new(),
                roots: Vec::new(),
            });
            if let Some(cljc) = loader.ordered[index].compile_half.as_deref_mut() {
                cljc.syntax = std::sync::Arc::new(SyntaxTree {
                    nodes: Vec::new(),
                    roots: Vec::new(),
                });
            }
            if let Some(trees) = &mut trees {
                trees.released(index);
            }
            // Its top-level pass's lazy references are read now.
            visit_lazy!(analysis.lazy_namespaces().to_vec(), index);
            index += 1;
            // The namespace `DRAIN_LAG` before it reaches its drain point.
            while analysis.pending_merges() > crate::analyzer::DRAIN_LAG {
                drain_front!();
            }
        }
        Ok(())
    })();
    // A failure is reported after the drain points of the namespaces still
    // waiting for theirs, in order, whose units come before it; the first
    // of those that fails is the error instead, unless the build was
    // cancelled, and the rest are left
    // (docs/compiler-concurrency.md, "As built (light-cljs-391)").
    let looped = match looped {
        Err(error) if !drain_failed => {
            // An already analyzed helper can exhaust the coordinator on
            // emission or registration in a *later* top-level pass.
            #[cfg(light_bbp)]
            if let Some(session) = macros.session_handle() {
                session.note_failed_pass();
            }
            let mut chosen = error;
            loop {
                let mark = lazy_marks.pop_front().unwrap_or((usize::MAX, usize::MAX));
                let drained = merge_namespace(
                    &mut analysis,
                    &mut captures,
                    Merging {
                        macros,
                        warnings,
                        ordered: &loader.ordered,
                        record: loader.record.as_ref(),
                        sources,
                        control,
                        cache: cache.as_deref_mut(),
                        settled_observations: settled_observations.as_mut(),
                        sink: capture.as_deref_mut(),
                        counts: &mut capture_counts,
                        cache_time: &mut cache_time,
                        timed,
                    },
                );
                match drained {
                    Ok(Some(_)) => {}
                    Ok(None) => break,
                    Err(error) => {
                        if !cancelled {
                            chosen = error;
                            failed_mark = Some(mark);
                        }
                        break;
                    }
                }
            }
            Err(chosen)
        }
        other => other,
    };
    analysis.flush_sorted_warnings(warnings);
    if looped.is_err()
        && let Some((mark, failed)) = failed_mark
    {
        warnings.retain(|warning| warning.source_index < mark);
        if let Some(stats) = stats.as_deref_mut() {
            stats
                .namespaces
                .truncate(stats_base + failed.saturating_add(1));
        }
    }
    // Every drain point has waited for its pooled units; the workers'
    // engines are destroyed on their threads here. When the build failed,
    // the error is chosen: what the workers have not started does not
    // start, and what they run is cancelled.
    if let Some(session) = macros.session_handle() {
        if looped.is_err() {
            session.cancel_pool();
        }
        session.finish_pool();
    }
    macros.evaluator_options.memory_limit = memory_limit;
    let deferred_time = analysis.deferred_time;
    // Whether the build failed before its final analysis, which its unit
    // counts stop at ([`CompilationSession::failed_unit_counts`]).
    let stopped = looped.is_err();
    let program = looped.and_then(|()| {
        #[cfg(light_native)]
        if !pool_started
            && can_pool_engines
            && let Some(session) = macros.session_handle()
        {
            session.elide_engine_pool();
        }
        let _traced = crate::compile_trace::enter(crate::compile_trace::Stage::Finish, 0, None);
        analysis
            .finish(eager_end, module.is_none(), macros)
            .map_err(|(index, half, error)| {
                let file = &loader.ordered[index];
                let message = error.to_string();
                file.error_at_half(half, error.span, message)
            })
    });
    drop(build);
    // Success and failure snapshot the same counters and exclude the same
    // separately measured work from analysis, before returning either result.
    if let (Some(stats), Some(analysis_started), Some(deferred)) =
        (stats, analysis_started, deferred_time)
    {
        let phases = &mut stats.phases;
        phases.resolve_parse += resolve_parse + lazy_parse;
        phases.deferred_units += deferred;
        phases.analysis += analysis_started.elapsed().saturating_sub(
            deferred + lazy_parse + capture_counts.time + install_counts.time + cache_time,
        );
        if capturing {
            stats.capture = Some(capture_counts);
        }
        if install.is_some() || cache.is_some() {
            stats.install = Some(install_counts);
        }
        stats.macro_calls = macros.executed_expansions();
        stats.peak_macro_nodes = macros.engine.generated_nodes.get();
        stats.trace = recording.and_then(crate::compile_trace::Recording::finish);
        if let Some(session) = macros.session_handle() {
            stats.deferred_units = if stopped {
                session.failed_unit_counts()
            } else {
                session.unit_counts()
            };
            stats.memory.queued_ir = session.queued_ir();
        }
        if let Some(trees) = trees {
            stats.memory.parsed_trees = trees.peak;
        }
        stats.parse_pool = loader.parse_pool;
        compile_stats::add(&mut stats.wall, begun);
    }
    let mut program = program?;
    // The loader reads headers even on artifact hits. Keep their package
    // order independently of optimized expressions and cached declarations.
    program.packages = loader
        .ordered
        .iter_mut()
        .enumerate()
        .flat_map(|(index, file)| file.resolution.packages.drain(..).map(move |p| (index, p)))
        .collect();
    // With the cache, installed namespaces observed nothing: the records it
    // keyed every namespace with, stored ones for those, are the manifest.
    let mut manifest = manifest;
    if let (Some(manifest), Some(cache), Some(record)) =
        (manifest.as_deref_mut(), cache.as_deref(), &loader.record)
    {
        *manifest = cache.manifest(&record.lazy);
    }
    if let (Some(manifest), Some(record), Some(observations)) =
        (manifest, loader.record.take(), observations)
        && cache.is_none()
    {
        let remaining = observations.0.borrow_mut().take().unwrap_or_default();
        let mut log = settled_observations.unwrap_or_default();
        log.append_attributed(remaining);
        // The macro host's inventory, not the program's reader contexts, which
        // a drained deferred unit can restore to a snapshot from before a
        // later `defmacro`.
        let owners: std::collections::HashSet<&str> = macros
            .tables
            .javascript_macros
            .keys()
            .filter_map(|key| key.split_once('/').map(|(owner, _)| owner))
            .collect();
        *manifest = crate::dependency_manifest::build(record, log, &program.namespaces, |name| {
            owners.contains(name)
        });
    }
    Ok(program)
}

/// Stops a compilation's observation log when the compilation ends.
struct ObservationGuard(
    std::rc::Rc<std::cell::RefCell<Option<crate::dependency_manifest::ObservationLog>>>,
);

impl Drop for ObservationGuard {
    fn drop(&mut self) {
        self.0.borrow_mut().take();
    }
}

/// Populate `file` and 1-based `line_column` on every warning from its
/// originating source (single-file namespace, either half of a two-file
/// namespace, or bundled library). Zero cost when `warnings` is empty.
fn locate_warnings(files: &[NamespaceSource], warnings: &mut [AnalysisWarning]) {
    if warnings.is_empty() {
        return;
    }
    let mut cache: HashMap<(usize, bool), (String, LineIndex)> = HashMap::new();
    for warning in warnings {
        let Some(file) = files.get(warning.source_index) else {
            continue;
        };
        let half = if warning.compile_half {
            SourceHalf::CompileTime
        } else {
            SourceHalf::Runtime
        };
        let (path_display, lines) = cache
            .entry((warning.source_index, warning.compile_half))
            .or_insert_with(|| {
                let (path, source) = file.half_path_source(half);
                (path.to_string_lossy().into_owned(), LineIndex::new(source))
            });
        warning.file = Some(path_display.clone());
        warning.line_column = lines.line_column(warning.span.start);
    }
}

/// The warnings about the headers of `files[from..]`, which analysis reports
/// before the warnings of their bodies.
fn source_warnings(
    files: &[NamespaceSource],
    from: usize,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) {
    for (source_index, file) in files.iter().enumerate().skip(from) {
        if let Some(cljc) = file.compile_half.as_deref() {
            for (package, span) in &cljc.inert_packages {
                warnings.push(AnalysisWarning {
                    kind: "package-require-no-effect",
                    message: format!(
                        "requiring JavaScript package \"{package}\" without :as, :refer or :default has no effect; the host loads packages"
                    ),
                    span: span.clone(),
                    source_index,
                    file: None,
                    line_column: None,
                    compile_half: true,
                });
            }
        }
        for (package, span) in &file.inert_packages {
            warnings.push(AnalysisWarning {
                kind: "package-require-no-effect",
                message: format!(
                    "requiring JavaScript package \"{package}\" without :as, :refer or :default has no effect; the host loads packages"
                ),
                span: span.clone(),
                source_index,
                file: None,
                line_column: None,
                compile_half: false,
            });
        }
    }
    if options.warning_mode {
        for (source_index, file) in files.iter().enumerate().skip(from) {
            if let Some(cljc) = file.compile_half.as_deref() {
                for warning in &cljc.reader_warnings {
                    warnings.push(AnalysisWarning {
                        kind: warning.kind,
                        message: warning.message.clone(),
                        span: warning.span.clone(),
                        source_index,
                        file: None,
                        line_column: None,
                        compile_half: true,
                    });
                }
            }
            for warning in &file.reader_warnings {
                warnings.push(AnalysisWarning {
                    kind: warning.kind,
                    message: warning.message.clone(),
                    span: warning.span.clone(),
                    source_index,
                    file: None,
                    line_column: None,
                    compile_half: false,
                });
            }
            if !file.name.contains('.') {
                warnings.push(AnalysisWarning {
                    kind: "single-segment-namespace",
                    message: format!("{} is a single segment namespace", file.name),
                    span: file.name_span.clone(),
                    source_index,
                    file: None,
                    line_column: None,
                    compile_half: false,
                });
            }
            for spec in file.runtime_specs.iter() {
                if spec.import.alias.as_deref() == Some("js") {
                    let syntax = file.half_syntax(spec.half);
                    warnings.push(AnalysisWarning {
                        kind: "js-used-as-alias",
                        message: format!(
                            "In [{} :as js], the alias name js is reserved for JavaScript interop",
                            spec.import.namespace
                        ),
                        span: syntax.nodes[spec.alias_node.expect("alias node").0]
                            .span
                            .clone(),
                        source_index,
                        file: None,
                        line_column: None,
                        compile_half: spec.half == SourceHalf::CompileTime,
                    });
                }
            }
        }
    }
}

/// Extract namespace symbol metadata and docstring from one half's `(ns ...)`
/// form, returning `Ok(None)` when neither metadata nor docstring is present.
#[allow(clippy::type_complexity)]
fn extract_ns_header_meta(
    macros: &MacroHost,
    file: &NamespaceSource,
    half: SourceHalf,
) -> Result<
    Option<(
        crate::compiler_data::Datum,
        bool,
        crate::compiler_data::Datum,
        Option<crate::compiler_data::Datum>,
    )>,
    (SourceHalf, AnalysisError),
> {
    let syntax = file.half_syntax(half);
    let (path, source_text) = file.half_path_source(half);
    let header_span = syntax.nodes[syntax.roots[0].0].span.clone();
    let error = |span: Range<usize>, message: String| {
        (
            half,
            AnalysisError {
                kind: crate::AnalysisErrorKind::MacroExpansion(message),
                span,
            },
        )
    };
    let NodeKind::Collection { children, .. } = &syntax.nodes[syntax.roots[0].0].kind else {
        unreachable!()
    };
    let declared = children[1];
    let has_name_meta = matches!(syntax.nodes[declared.0].kind, NodeKind::Metadata { .. });
    let mut offset = 2;
    let doc_node = children
        .get(offset)
        .copied()
        .filter(|n| matches!(syntax.nodes[n.0].kind, NodeKind::String(_)));
    if doc_node.is_some() {
        offset += 1;
    }
    let attrs_node = children.get(offset).copied().filter(|n| {
        matches!(
            syntax.nodes[n.0].kind,
            NodeKind::Collection {
                kind: CollectionKind::Map,
                ..
            }
        )
    });
    if !has_name_meta && doc_node.is_none() && attrs_node.is_none() {
        return Ok(None);
    }
    let _metadata_scope = crate::generated_names::enter_namespace_metadata(&file.name, source_text);
    let aliases = macros.reader_aliases(&file.name, &file.aliases, &file.requires);
    let source = crate::compiler_data::Source::new(path.to_string_lossy(), source_text);
    let c = crate::compiler_data::DataBuilder;
    let mut view = crate::compiler_reader::NamespaceView::new(&file.name, &source);
    view.aliases = aliases
        .iter()
        .map(|(a, n)| {
            (
                crate::compiler_data::Name::new(None, a),
                crate::compiler_data::Name::new(None, n),
            )
        })
        .collect();
    let lower = |node: NodeId| {
        crate::compiler_reader::lower_form(&source, syntax, node, &view, &[])
            .map_err(|e| error(e.span.bytes(), e.message))
    };
    let name = lower(declared)?;
    let mut metadata = name.metadata().map(|f| f.data()).unwrap_or(
        c.map(&[])
            .map_err(|e| error(header_span.clone(), e.to_string()))?,
    );
    let mut docstring = metadata
        .get(&c.keyword(crate::compiler_data::Name::new(None, "doc")))
        .map_err(|e| error(header_span.clone(), e.to_string()))?;
    if let Some(doc) = doc_node {
        docstring = Some(lower(doc)?.data());
    }
    if let Some(attrs) = attrs_node {
        for (key, value) in lower(attrs)?
            .data()
            .entries()
            .map_err(|e| error(header_span.clone(), e.to_string()))?
        {
            metadata = c
                .assoc(&metadata, &key, &value)
                .map_err(|e| error(header_span.clone(), e.to_string()))?;
        }
    }
    let has_meta = has_name_meta || attrs_node.is_some();
    Ok(Some((name.data(), has_meta, metadata, docstring)))
}

/// Configure the macro host for analyzing `file` and return how its names
/// resolve: its imports, refers, renamed macros and namespace metadata.
fn prepare_source(
    macros: &mut MacroHost,
    file: &NamespaceSource,
) -> Result<crate::analyzer::NamespaceResolution, (SourceHalf, AnalysisError)> {
    macros.set_namespace_imports(&file.name, file.namespace_imports.clone());
    let error = |half: SourceHalf, span: Range<usize>, message: String| {
        (
            half,
            AnalysisError {
                kind: crate::AnalysisErrorKind::MacroExpansion(message),
                span,
            },
        )
    };
    let header_span = file.syntax.nodes[file.syntax.roots[0].0].span.clone();
    let mut imports = Vec::new();
    let mut renamed_macros = Vec::new();
    for spec in &file.runtime_specs {
        let mut import = spec.import.clone();
        import.refers.clear();
        for original in &spec.import.refers {
            if macros.source_binding_private(&import.namespace, original) {
                return Err(error(
                    spec.half,
                    spec.span.clone(),
                    format!(
                        "{}/{original} is private; :refer requires a public binding",
                        import.namespace
                    ),
                ));
            }
            if macros
                .has_macro(&import.namespace, original)
                .map_err(|m| error(spec.half, spec.span.clone(), m))?
            {
                let local = spec
                    .renames
                    .iter()
                    .find(|(from, _)| from == original)
                    .map_or(original, |(_, to)| to);
                if local == original {
                    import.refers.push(original.clone());
                } else {
                    renamed_macros.push((
                        local.clone(),
                        import.namespace.clone(),
                        original.clone(),
                    ));
                }
            }
        }
        imports.push(import);
    }
    let two_file = file.compile_half.is_some();
    let mut resolution = file.resolution.clone();
    for spec in &file.runtime_specs {
        for original in &spec.import.refers {
            let local = spec
                .renames
                .iter()
                .find(|(from, _)| from == original)
                .map(|(_, to)| to)
                .unwrap_or(original);
            let refer = (
                local.clone(),
                spec.import.namespace.clone(),
                original.clone(),
            );
            // The same refer twice is one refer, as upstream reads it.
            if resolution.refers.contains(&refer) {
                continue;
            }
            if resolution.refers.iter().any(|(name, _, _)| name == local) {
                return Err(error(
                    spec.half,
                    spec.span.clone(),
                    format!("duplicate or conflicting refer: {local}"),
                ));
            }
            if two_file {
                resolution
                    .refer_origins
                    .push((spec.half, spec.span.clone()));
            }
            resolution.refers.push(refer);
        }
    }
    for (local, namespace, original) in &file.resolution.refers {
        if matches!(namespace.as_str(), "cljs.core" | "clojure.core")
            && macros
                .has_macro(namespace, original)
                .map_err(|m| error(SourceHalf::Runtime, header_span.clone(), m))?
        {
            renamed_macros.push((local.clone(), namespace.clone(), original.clone()));
        }
    }
    macros
        .set_imports(&file.name, imports)
        .map_err(|m| error(SourceHalf::Runtime, header_span.clone(), m))?;
    macros.set_renames(&file.name, renamed_macros);
    let rt_meta = extract_ns_header_meta(macros, file, SourceHalf::Runtime)?;
    let cljc_meta = if file.compile_half.is_some() {
        extract_ns_header_meta(macros, file, SourceHalf::CompileTime)?
    } else {
        None
    };
    match (rt_meta, cljc_meta) {
        (Some((name_datum, rt_has_meta, rt_metadata, rt_doc)), cljc) => {
            let c = crate::compiler_data::DataBuilder;
            let (cljc_has_meta, cljc_metadata, cljc_doc) = match cljc {
                Some((_, has_meta, metadata, doc)) => (has_meta, Some(metadata), doc),
                None => (false, None, None),
            };
            let chosen_metadata = if rt_has_meta {
                rt_metadata
            } else if cljc_has_meta {
                cljc_metadata.expect("compile-time half metadata")
            } else {
                rt_metadata
            };
            let chosen_doc = rt_doc.or(cljc_doc);
            let symbol = c
                .with_meta(&name_datum, &chosen_metadata)
                .map_err(|e| error(SourceHalf::Runtime, header_span.clone(), e.to_string()))?;
            macros.set_namespace_symbol(&file.name, symbol, chosen_doc);
        }
        (None, Some((name_datum, _, cljc_metadata, cljc_doc))) => {
            let c = crate::compiler_data::DataBuilder;
            let symbol = c
                .with_meta(&name_datum, &cljc_metadata)
                .map_err(|e| error(SourceHalf::CompileTime, header_span.clone(), e.to_string()))?;
            macros.set_namespace_symbol(&file.name, symbol, cljc_doc);
        }
        (None, None) => {}
    }
    Ok(resolution)
}
