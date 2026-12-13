//! `deps.edn`, the source library manifest: reading with the compiler's own
//! Rust parser, decoding `:paths` and `:deps` into typed coordinates, and
//! reporting located diagnostics (`PATH:LINE:COLUMN: message`).
//!
//! Unrelated inactive JVM `:aliases` are ignored without silently dropping
//! unsupported active dependencies.

use std::{
    collections::BTreeSet,
    fmt,
    ops::Range,
    path::{Component, Path, PathBuf},
};

use crate::parser::{
    CollectionKind, LineIndex, Node, NodeId, NodeKind, NumberKind, Parser, PrefixKind,
    SymbolicValue,
};

/// The source library manifest file name.
pub const FILE_NAME: &str = "deps.edn";

/// The default source directory when `:paths` is omitted.
pub const DEFAULT_SOURCE_PATH: &str = "src";

/// A 1-based line and byte column together with its raw byte span in the file.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct ManifestSpan {
    pub span: Range<usize>,
    pub line: usize,
    pub column: usize,
}

impl ManifestSpan {
    pub fn line_column(&self) -> (usize, usize) {
        (self.line, self.column)
    }
}

/// A qualified library symbol (`group/artifact`), such as `vendor/widgets` or
/// `org.clojure/clojure`.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct LibraryName {
    group: String,
    artifact: String,
}

impl LibraryName {
    /// Parse a qualified library symbol (`group/artifact`).
    pub fn parse(symbol: &str) -> Option<Self> {
        let (group, artifact) = symbol.split_once('/')?;
        if !valid_library_segment(group) || !valid_library_segment(artifact) {
            return None;
        }
        Some(Self {
            group: group.to_owned(),
            artifact: artifact.to_owned(),
        })
    }

    pub fn group(&self) -> &str {
        &self.group
    }

    pub fn artifact(&self) -> &str {
        &self.artifact
    }
}

impl fmt::Display for LibraryName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.group, self.artifact)
    }
}

fn valid_library_segment(segment: &str) -> bool {
    !segment.is_empty() && segment != "." && segment != ".." && !segment.contains(['/', '\\', '\0'])
}

/// Normalize and validate an alias keyword name (accepting either `"dev"` or
/// `":dev"`, including qualified keywords like `":dev/local"`).
///
/// Returns the keyword name without its leading `:`.
pub fn parse_alias_name(raw: &str) -> Result<String, String> {
    if raw.is_empty() || raw == ":" {
        return Err("alias name must be a non-empty keyword such as :dev or :test".into());
    }
    if raw.starts_with("::") {
        return Err(format!(
            "{raw}: auto-resolved keywords are not valid alias names; write the namespace in full"
        ));
    }
    let name = raw.strip_prefix(':').unwrap_or(raw);
    let formatted = format!(":{name}");
    let mut parser = Parser::new(&formatted);
    let Ok(Some(first)) = parser.read_form() else {
        return Err(format!(
            "{raw:?} is not a valid alias keyword such as :dev or :test"
        ));
    };
    if !matches!(parser.read_form(), Ok(None)) {
        return Err(format!(
            "{raw:?} is not a valid alias keyword such as :dev or :test"
        ));
    }
    let node = &parser.nodes()[first.0];
    if matches!(
        node.kind,
        NodeKind::Keyword {
            auto_resolve: false
        }
    ) && node.span == (0..formatted.len())
    {
        Ok(name.to_owned())
    } else {
        Err(format!(
            "{raw:?} is not a valid alias keyword such as :dev or :test"
        ))
    }
}

/// Normalize and deduplicate alias names while preserving first-seen order.
pub fn normalize_alias_names<'a>(
    aliases: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in aliases {
        let name = parse_alias_name(raw)?;
        if seen.insert(name.clone()) {
            out.push(name);
        }
    }
    Ok(out)
}

/// A source path declared in `:paths`, or synthesized from the missing-`:paths`
/// default (`"src"`).
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct PathEntry {
    pub path: String,
    /// `None` when synthesized from the missing-`:paths` default.
    pub span: Option<ManifestSpan>,
    /// Root alias name (without leading `:`) when contributed by `:extra-paths`.
    pub alias: Option<String>,
}

/// A local filesystem dependency (`{:local/root "..."}`).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct LocalCoordinate {
    pub root: String,
}

impl fmt::Display for LocalCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut root = String::new();
        print_string(&self.root, &mut root);
        write!(f, "{{:local/root {root}}}")
    }
}

/// A pinned Git dependency (`{:git/url "..." :git/sha "..." ...}`).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct GitCoordinate {
    pub url: String,
    /// Lowercase hexadecimal commit SHA (7-40 or 64 hex characters).
    pub sha: String,
    pub tag: Option<String>,
    pub deps_root: Option<String>,
}

impl fmt::Display for GitCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut url = String::new();
        print_string(&self.url, &mut url);
        let mut sha = String::new();
        print_string(&self.sha, &mut sha);
        write!(f, "{{:git/url {url} :git/sha {sha}")?;
        if let Some(tag) = &self.tag {
            let mut printed = String::new();
            print_string(tag, &mut printed);
            write!(f, " :git/tag {printed}")?;
        }
        if let Some(deps_root) = &self.deps_root {
            let mut printed = String::new();
            print_string(deps_root, &mut printed);
            write!(f, " :deps/root {printed}")?;
        }
        f.write_str("}")
    }
}

/// An exact Maven dependency (`{:mvn/version "..."}`).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct MavenCoordinate {
    pub version: String,
}

impl fmt::Display for MavenCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut version = String::new();
        print_string(&self.version, &mut version);
        write!(f, "{{:mvn/version {version}}}")
    }
}

/// The typed coordinate of an active dependency in `:deps`.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Coordinate {
    Local(LocalCoordinate),
    Git(GitCoordinate),
    Maven(MavenCoordinate),
}

impl fmt::Display for Coordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Local(local) => local.fmt(f),
            Self::Git(git) => git.fmt(f),
            Self::Maven(maven) => maven.fmt(f),
        }
    }
}

/// A transitive library excluded from a dependency via `:exclusions`.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct Exclusion {
    pub library: LibraryName,
    pub span: ManifestSpan,
}

/// One active dependency declared in `:deps`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Dependency {
    pub library: LibraryName,
    pub library_span: ManifestSpan,
    pub coordinate: Coordinate,
    pub coordinate_span: ManifestSpan,
    pub exclusions: Vec<Exclusion>,
}

/// A read and validated `deps.edn` source library manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LibraryManifest {
    path: PathBuf,
    paths: Vec<PathEntry>,
    paths_defaulted: bool,
    paths_span: Option<ManifestSpan>,
    deps: Vec<Dependency>,
    deps_span: Option<ManifestSpan>,
    active_aliases: Vec<String>,
    override_deps: Vec<Dependency>,
}

impl LibraryManifest {
    /// Read and decode the manifest file at `path` with no active aliases.
    pub fn read(path: &Path) -> Result<Self, ManifestError> {
        Self::read_with_aliases(path, &[])
    }

    /// Read and decode the root manifest file at `path`, applying the
    /// explicitly selected `aliases` in deterministic order.
    ///
    /// Only root application manifests should pass non-empty `aliases`;
    /// dependency library manifests must use [`Self::read`] so library aliases
    /// never activate implicitly.
    pub fn read_with_aliases(path: &Path, aliases: &[String]) -> Result<Self, ManifestError> {
        let source = std::fs::read_to_string(path).map_err(|error| ManifestError {
            path: path.to_owned(),
            location: None,
            message: format!("cannot read manifest file: {error}"),
        })?;
        Self::from_source_with_aliases(path, &source, aliases)
    }

    /// Decode `source` as a `deps.edn` manifest located at `path` (which names
    /// the file in diagnostics), with no active aliases.
    pub fn from_source(path: &Path, source: &str) -> Result<Self, ManifestError> {
        Self::from_source_with_aliases(path, source, &[])
    }

    /// Decode `source` as a root `deps.edn` manifest located at `path`,
    /// applying the explicitly selected `aliases` (`:extra-paths`,
    /// `:extra-deps`, and `:override-deps`) in deterministic order.
    pub fn from_source_with_aliases(
        path: &Path,
        source: &str,
        aliases: &[String],
    ) -> Result<Self, ManifestError> {
        let active_aliases =
            normalize_alias_names(aliases.iter().map(String::as_str)).map_err(|message| {
                ManifestError {
                    path: path.to_owned(),
                    location: None,
                    message,
                }
            })?;
        let active_set: BTreeSet<&str> = active_aliases.iter().map(String::as_str).collect();
        let lines = LineIndex::new(source);
        let locate = |error: Located| {
            let location = lines.line_column(error.span.start).unwrap_or((1, 1));
            ManifestError {
                path: path.to_owned(),
                location: Some(location),
                message: error.message,
            }
        };
        let document = read_document(source, &lines, &active_set)
            .map_err(locate)?
            .ok_or_else(|| {
                locate(at(
                    &(0..0),
                    "the manifest file is empty; it must hold one EDN map, such as \
                     {:paths [\"src\"] :deps {...}}"
                        .into(),
                ))
            })?;
        decode_manifest(path, &lines, &document, active_aliases).map_err(locate)
    }

    /// The path the manifest was read from.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Effective source paths: explicit `:paths` (which may be empty) or the
    /// default `["src"]` when `:paths` was omitted, followed by any
    /// `:extra-paths` from selected root aliases in selection order.
    pub fn paths(&self) -> &[PathEntry] {
        &self.paths
    }

    /// Effective source path strings in declaration order.
    pub fn path_strings(&self) -> impl Iterator<Item = &str> {
        self.paths.iter().map(|entry| entry.path.as_str())
    }

    /// Whether base `:paths` was omitted and defaulted to `["src"]`.
    /// Explicit `:paths []` returns `false`.
    pub fn paths_defaulted(&self) -> bool {
        self.paths_defaulted
    }

    /// Span of the explicit `:paths` vector, if written.
    pub fn paths_span(&self) -> Option<&ManifestSpan> {
        self.paths_span.as_ref()
    }

    /// Active direct dependencies from `:deps` merged with any `:extra-deps`
    /// from selected root aliases, in deterministic order.
    pub fn deps(&self) -> &[Dependency] {
        &self.deps
    }

    /// Look up an active direct dependency by its qualified library name.
    pub fn dependency(&self, library: &LibraryName) -> Option<&Dependency> {
        self.deps.iter().find(|dep| &dep.library == library)
    }

    /// Span of the explicit `:deps` map, if written.
    pub fn deps_span(&self) -> Option<&ManifestSpan> {
        self.deps_span.as_ref()
    }

    /// Explicitly selected root alias names (without leading `:`), in
    /// deterministic selection order.
    pub fn active_aliases(&self) -> &[String] {
        &self.active_aliases
    }

    /// Active dependency overrides from selected root aliases' `:override-deps`,
    /// merged in deterministic selection order.
    pub fn override_deps(&self) -> &[Dependency] {
        &self.override_deps
    }

    /// Look up an active override dependency by its qualified library name.
    pub fn override_dependency(&self, library: &LibraryName) -> Option<&Dependency> {
        self.override_deps
            .iter()
            .find(|dep| &dep.library == library)
    }

    /// Build a located error pointing to `span` in this manifest.
    pub fn error(&self, span: &ManifestSpan, message: impl Into<String>) -> ManifestError {
        ManifestError {
            path: self.path.clone(),
            location: Some(span.line_column()),
            message: message.into(),
        }
    }
}

/// An error reading or decoding a `deps.edn` manifest:
/// `PATH:LINE:COLUMN: message` (or `PATH: message` when the file could not be read).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestError {
    pub path: PathBuf,
    /// The 1-based line and byte column; `None` when the file was not read.
    pub location: Option<(usize, usize)>,
    pub message: String,
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.location {
            Some((line, column)) => write!(
                f,
                "{}:{line}:{column}: {}",
                self.path.display(),
                self.message
            ),
            None => write!(f, "{}: {}", self.path.display(), self.message),
        }
    }
}

impl std::error::Error for ManifestError {}

// ---------------------------------------------------------------------------
// Internal EDN representation and reading

struct Located {
    span: Range<usize>,
    message: String,
}

fn at(span: &Range<usize>, message: String) -> Located {
    Located {
        span: span.clone(),
        message,
    }
}

fn manifest_span(lines: &LineIndex, span: &Range<usize>) -> ManifestSpan {
    let (line, column) = lines.line_column(span.start).unwrap_or((1, 1));
    ManifestSpan {
        span: span.clone(),
        line,
        column,
    }
}

#[derive(Clone, Debug)]
struct Value {
    kind: ValueKind,
    span: Range<usize>,
}

#[derive(Clone, Debug)]
enum ValueKind {
    Nil,
    Boolean(bool),
    Number { kind: NumberKind, text: String },
    Symbolic(SymbolicValue),
    String(String),
    Utf16String(Vec<u16>),
    Keyword(String),
    Symbol(String),
    List(Vec<Value>),
    Vector(Vec<Value>),
    Set(Vec<Value>),
    Map(Vec<(Value, Value)>),
    Tagged { tag: String, value: Box<Value> },
    Other(String),
}

impl Value {
    fn as_str(&self) -> Option<&str> {
        match &self.kind {
            ValueKind::String(text) => Some(text),
            _ => None,
        }
    }

    fn as_keyword(&self) -> Option<&str> {
        match &self.kind {
            ValueKind::Keyword(name) => Some(name),
            _ => None,
        }
    }

    fn as_symbol(&self) -> Option<&str> {
        match &self.kind {
            ValueKind::Symbol(name) => Some(name),
            _ => None,
        }
    }

    fn to_edn(&self) -> String {
        let mut out = String::new();
        print(&self.kind, &mut out);
        out
    }
}

fn print(kind: &ValueKind, out: &mut String) {
    let sequence = |out: &mut String, open: &str, items: &[Value]| {
        out.push_str(open);
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                out.push(' ');
            }
            print(&item.kind, out);
        }
    };
    match kind {
        ValueKind::Nil => out.push_str("nil"),
        ValueKind::Boolean(value) => out.push_str(if *value { "true" } else { "false" }),
        ValueKind::Number { text, .. } => out.push_str(text),
        ValueKind::Symbolic(value) => out.push_str(match value {
            SymbolicValue::Infinity => "##Inf",
            SymbolicValue::NegativeInfinity => "##-Inf",
            SymbolicValue::NaN => "##NaN",
        }),
        ValueKind::String(text) => print_string(text, out),
        ValueKind::Utf16String(units) => {
            out.push('"');
            for unit in char::decode_utf16(units.iter().copied()) {
                match unit {
                    Ok(c) => print_char(c, out),
                    Err(lone) => out.push_str(&format!("\\u{:04x}", lone.unpaired_surrogate())),
                }
            }
            out.push('"');
        }
        ValueKind::Keyword(name) => {
            out.push(':');
            out.push_str(name);
        }
        ValueKind::Symbol(name) | ValueKind::Other(name) => out.push_str(name),
        ValueKind::List(items) => {
            sequence(out, "(", items);
            out.push(')');
        }
        ValueKind::Vector(items) => {
            sequence(out, "[", items);
            out.push(']');
        }
        ValueKind::Set(items) => {
            sequence(out, "#{", items);
            out.push('}');
        }
        ValueKind::Map(entries) => {
            out.push('{');
            for (index, (key, value)) in entries.iter().enumerate() {
                if index > 0 {
                    out.push(' ');
                }
                print(&key.kind, out);
                out.push(' ');
                print(&value.kind, out);
            }
            out.push('}');
        }
        ValueKind::Tagged { tag, value } => {
            out.push('#');
            out.push_str(tag);
            out.push(' ');
            print(&value.kind, out);
        }
    }
}

fn print_string(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        print_char(c, out);
    }
    out.push('"');
}

fn print_char(c: char, out: &mut String) {
    match c {
        '"' => out.push_str("\\\""),
        '\\' => out.push_str("\\\\"),
        '\n' => out.push_str("\\n"),
        '\t' => out.push_str("\\t"),
        '\r' => out.push_str("\\r"),
        c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
        c => out.push(c),
    }
}

fn identity(value: &Value) -> String {
    let sorted = |mut items: Vec<String>| {
        items.sort();
        items.join(" ")
    };
    match &value.kind {
        ValueKind::Number {
            kind: NumberKind::Integer | NumberKind::Float,
            text,
        } => match text.parse::<f64>() {
            Ok(0.0) => "0".into(),
            Ok(number) if number.is_finite() && number.fract() == 0.0 && number.abs() < 1e21 => {
                format!("{number:.0}")
            }
            Ok(number) if number.is_finite() => format!("{number}"),
            _ => text.clone(),
        },
        ValueKind::List(items) | ValueKind::Vector(items) => {
            let items: Vec<String> = items.iter().map(identity).collect();
            format!("[{}]", items.join(" "))
        }
        ValueKind::Set(items) => format!("#{{{}}}", sorted(items.iter().map(identity).collect())),
        ValueKind::Map(entries) => format!(
            "{{{}}}",
            sorted(
                entries
                    .iter()
                    .map(|(key, value)| format!("{} {}", identity(key), identity(value)))
                    .collect()
            )
        ),
        ValueKind::Tagged { tag, value } => format!("#{tag} {}", identity(value)),
        _ => value.to_edn(),
    }
}

fn read_document(
    source: &str,
    lines: &LineIndex,
    active_aliases: &BTreeSet<&str>,
) -> Result<Option<Value>, Located> {
    let mut parser = Parser::new(source);
    let mut roots = Vec::new();
    loop {
        match parser.read_form() {
            Ok(Some(root)) => roots.push(root),
            Ok(None) => break,
            Err(error) => return Err(at(&error.span, error.to_string())),
        }
    }
    let reader = Reader {
        source,
        lines,
        nodes: parser.nodes(),
        active_aliases,
    };
    match roots[..] {
        [] => Ok(None),
        [root] => reader.top_value(root).map(Some),
        [_, second, ..] => Err(at(
            &reader.nodes[second.0].span,
            "deps.edn holds one map; this is a second form".into(),
        )),
    }
}

struct Reader<'a> {
    source: &'a str,
    lines: &'a LineIndex,
    nodes: &'a [Node],
    active_aliases: &'a BTreeSet<&'a str>,
}

impl Reader<'_> {
    fn spelled(&self, id: NodeId) -> &str {
        &self.source[self.nodes[id.0].span.clone()]
    }

    fn position(&self, span: &Range<usize>) -> String {
        let (line, column) = self.lines.line_column(span.start).unwrap_or((1, 1));
        format!("{line}:{column}")
    }

    /// Read the top-level document. Top-level `:aliases` and unrelated tool
    /// sections are read with `allow_inactive_extensions = true` so standard
    /// JVM `deps.edn` metadata (such as `^:replace` inside `:aliases`) and
    /// tagged literals in inactive aliases do not break manifest reading.
    fn top_value(&self, id: NodeId) -> Result<Value, Located> {
        let node = &self.nodes[id.0];
        match &node.kind {
            NodeKind::Collection {
                kind: CollectionKind::Map,
                children,
            } => self.read_map(node.span.clone(), children, None, true, false),
            NodeKind::NamespacedMap {
                auto_resolve: false,
                namespace,
                map,
            } => {
                let ns = &self.source[namespace.clone()];
                let NodeKind::Collection {
                    kind: CollectionKind::Map,
                    children,
                } = &self.nodes[map.0].kind
                else {
                    return Err(at(
                        &node.span,
                        "expected a map after namespaced map prefix".into(),
                    ));
                };
                self.read_map(node.span.clone(), children, Some(ns), true, false)
            }
            _ => self.value(id, false),
        }
    }

    fn value(&self, id: NodeId, inactive: bool) -> Result<Value, Located> {
        let node = &self.nodes[id.0];
        let span = node.span.clone();
        let spelled = self.spelled(id);
        let kind = match &node.kind {
            NodeKind::Nil => ValueKind::Nil,
            NodeKind::Boolean(value) => ValueKind::Boolean(*value),
            NodeKind::Symbol => ValueKind::Symbol(spelled.to_owned()),
            NodeKind::Keyword {
                auto_resolve: false,
            } => ValueKind::Keyword(spelled[1..].to_owned()),
            NodeKind::Keyword { auto_resolve: true } => {
                return Err(at(
                    &span,
                    format!(
                        "{spelled}: EDN has no auto-resolved keywords; write the namespace in full"
                    ),
                ));
            }
            NodeKind::Number(kind) => ValueKind::Number {
                kind: *kind,
                text: spelled.to_owned(),
            },
            NodeKind::SymbolicValue(value) => ValueKind::Symbolic(*value),
            NodeKind::String(value) => {
                let units = value.to_utf16(self.source);
                match String::from_utf16(&units) {
                    Ok(text) => ValueKind::String(text),
                    Err(_) => ValueKind::Utf16String(units),
                }
            }
            NodeKind::Regex | NodeKind::Character(_) => ValueKind::Other(spelled.to_owned()),
            NodeKind::Collection {
                kind: CollectionKind::AnonymousFn,
                ..
            } => {
                return Err(at(&span, "#(...) is code; deps.edn holds EDN data".into()));
            }
            NodeKind::Collection {
                kind: CollectionKind::Map,
                children,
            } => {
                return self.read_map(span, children, None, false, inactive);
            }
            NodeKind::Collection { kind, children } => {
                let mut values = Vec::with_capacity(children.len());
                for &child in children {
                    values.push(self.value(child, inactive)?);
                }
                match kind {
                    CollectionKind::List => ValueKind::List(values),
                    CollectionKind::Vector => ValueKind::Vector(values),
                    CollectionKind::Set => {
                        self.distinct(&values, "element")?;
                        ValueKind::Set(values)
                    }
                    CollectionKind::Map | CollectionKind::AnonymousFn => unreachable!(),
                }
            }
            NodeKind::NamespacedMap {
                auto_resolve: false,
                namespace,
                map,
            } => {
                let ns = &self.source[namespace.clone()];
                let NodeKind::Collection {
                    kind: CollectionKind::Map,
                    children,
                } = &self.nodes[map.0].kind
                else {
                    return Err(at(
                        &span,
                        "expected a map after namespaced map prefix".into(),
                    ));
                };
                return self.read_map(span, children, Some(ns), false, inactive);
            }
            NodeKind::NamespacedMap {
                auto_resolve: true, ..
            } => {
                return Err(at(
                    &span,
                    "EDN has no auto-resolved namespaced maps; write the namespace in full".into(),
                ));
            }
            NodeKind::Tagged { tag, form } => {
                let tag_name = self.spelled(*tag);
                if !inactive {
                    return Err(at(
                        &span,
                        format!(
                            "#{tag_name}: tagged literals are not supported in active deps.edn sections"
                        ),
                    ));
                }
                let inner = self.value(*form, true)?;
                ValueKind::Tagged {
                    tag: tag_name.to_owned(),
                    value: Box::new(inner),
                }
            }
            NodeKind::Metadata { metadata, target } => {
                if !inactive {
                    return Err(at(
                        &span,
                        "^: metadata is not supported in active deps.edn sections".into(),
                    ));
                }
                // Validate syntax and duplicates in both metadata and target,
                // then return the target value.
                let _ = self.value(*metadata, true)?;
                return self.value(*target, true);
            }
            NodeKind::Conditional { splicing, .. } => {
                let prefix = if *splicing { "#?@" } else { "#?" };
                return Err(at(
                    &span,
                    format!("{prefix}: deps.edn is EDN, which has no reader conditionals"),
                ));
            }
            NodeKind::Prefix { kind, .. } => {
                let name = match kind {
                    PrefixKind::Quote => "quote",
                    PrefixKind::SyntaxQuote => "syntax quote",
                    PrefixKind::Unquote => "unquote",
                    PrefixKind::UnquoteSplicing => "unquote-splicing",
                    PrefixKind::Deref => "deref",
                    PrefixKind::VarQuote => "var",
                };
                return Err(at(
                    &span,
                    format!("deps.edn is EDN, which has no {name} form"),
                ));
            }
            NodeKind::ReadEval { .. } => {
                return Err(at(
                    &span,
                    "#=: deps.edn is EDN, which has no reader evaluation".into(),
                ));
            }
            NodeKind::Discard { .. } | NodeKind::Argument { .. } => {
                ValueKind::Other(spelled.to_owned())
            }
        };
        Ok(Value { kind, span })
    }

    fn read_map(
        &self,
        span: Range<usize>,
        children: &[NodeId],
        namespace: Option<&str>,
        is_top_level: bool,
        inactive: bool,
    ) -> Result<Value, Located> {
        // The parser defers odd-map validation whenever a map contains a reader
        // conditional. Reject conditionals and any unpaired trailing child
        // before decoding map pairs so no child can be silently dropped.
        for &child in children {
            let child_node = &self.nodes[child.0];
            if let NodeKind::Conditional { splicing, .. } = &child_node.kind {
                let prefix = if *splicing { "#?@" } else { "#?" };
                return Err(at(
                    &child_node.span,
                    format!("{prefix}: deps.edn is EDN, which has no reader conditionals"),
                ));
            }
        }
        let (pairs, remainder) = children.as_chunks::<2>();
        if !remainder.is_empty() {
            return Err(at(&span, "map requires an even number of forms".into()));
        }
        let mut entries = Vec::with_capacity(pairs.len());
        let mut keys = Vec::with_capacity(pairs.len());
        for &[key_id, value_id] in pairs {
            let mut key = self.value(key_id, inactive)?;
            if let Some(ns) = namespace {
                qualify_map_key(&mut key, ns);
            }
            let value = if !inactive && is_top_level && key.as_keyword() == Some("aliases") {
                self.read_aliases_value(value_id)?
            } else {
                let value_inactive = inactive
                    || (is_top_level && !matches!(key.as_keyword(), Some("paths" | "deps")));
                self.value(value_id, value_inactive)?
            };
            keys.push(key.clone());
            entries.push((key, value));
        }
        self.distinct(&keys, "key")?;
        Ok(Value {
            kind: ValueKind::Map(entries),
            span,
        })
    }

    fn read_aliases_value(&self, id: NodeId) -> Result<Value, Located> {
        if self.active_aliases.is_empty() {
            return self.value(id, true);
        }
        let node = &self.nodes[id.0];
        let span = node.span.clone();
        match &node.kind {
            NodeKind::Collection {
                kind: CollectionKind::Map,
                children,
            } => self.read_aliases_map(span, children, None),
            NodeKind::NamespacedMap {
                auto_resolve: false,
                namespace,
                map,
            } => {
                let ns = &self.source[namespace.clone()];
                let NodeKind::Collection {
                    kind: CollectionKind::Map,
                    children,
                } = &self.nodes[map.0].kind
                else {
                    return Err(at(
                        &span,
                        "expected a map after namespaced map prefix".into(),
                    ));
                };
                self.read_aliases_map(span, children, Some(ns))
            }
            _ => self.value(id, false),
        }
    }

    fn read_aliases_map(
        &self,
        span: Range<usize>,
        children: &[NodeId],
        namespace: Option<&str>,
    ) -> Result<Value, Located> {
        for &child in children {
            let child_node = &self.nodes[child.0];
            if let NodeKind::Conditional { splicing, .. } = &child_node.kind {
                let prefix = if *splicing { "#?@" } else { "#?" };
                return Err(at(
                    &child_node.span,
                    format!("{prefix}: deps.edn is EDN, which has no reader conditionals"),
                ));
            }
        }
        let (pairs, remainder) = children.as_chunks::<2>();
        if !remainder.is_empty() {
            return Err(at(&span, "map requires an even number of forms".into()));
        }
        let mut entries = Vec::with_capacity(pairs.len());
        let mut keys = Vec::with_capacity(pairs.len());
        for &[key_id, value_id] in pairs {
            let mut key = self.value(key_id, true)?;
            if let Some(ns) = namespace {
                qualify_map_key(&mut key, ns);
            }
            let is_active = key
                .as_keyword()
                .is_some_and(|name| self.active_aliases.contains(name));
            let value = self.value(value_id, !is_active)?;
            keys.push(key.clone());
            entries.push((key, value));
        }
        self.distinct(&keys, "key")?;
        Ok(Value {
            kind: ValueKind::Map(entries),
            span,
        })
    }

    /// An error at the second of two equal keys or elements.
    fn distinct(&self, values: &[Value], what: &str) -> Result<(), Located> {
        let mut identities: Vec<(String, usize)> = values
            .iter()
            .enumerate()
            .map(|(index, value)| (identity(value), index))
            .collect();
        identities.sort();
        let repeated = identities
            .windows(2)
            .filter(|pair| pair[0].0 == pair[1].0)
            .min_by_key(|pair| values[pair[1].1].span.start);
        match repeated {
            Some(pair) => {
                let (first, second) = (&values[pair[0].1], &values[pair[1].1]);
                Err(at(
                    &second.span,
                    format!(
                        "duplicate {what} {}, first given at {}",
                        second.to_edn(),
                        self.position(&first.span)
                    ),
                ))
            }
            None => Ok(()),
        }
    }
}

/// Apply a `#:ns{...}` namespaced map prefix to a keyword or symbol key.
fn qualify_map_key(key: &mut Value, namespace: &str) {
    let qualify = |name: &mut String| {
        if let Some((ns, local)) = name.split_once('/') {
            if ns == "_" {
                *name = local.to_owned();
            }
        } else {
            *name = format!("{namespace}/{name}");
        }
    };
    match &mut key.kind {
        ValueKind::Keyword(name) | ValueKind::Symbol(name) => qualify(name),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Manifest decoding and validation

fn decode_manifest(
    path: &Path,
    lines: &LineIndex,
    document: &Value,
    active_aliases: Vec<String>,
) -> Result<LibraryManifest, Located> {
    let ValueKind::Map(entries) = &document.kind else {
        return Err(at(
            &document.span,
            format!("deps.edn must be an EDN map, got {}", document.to_edn()),
        ));
    };

    let mut explicit_paths: Option<(Vec<PathEntry>, ManifestSpan)> = None;
    let mut deps: Vec<Dependency> = Vec::new();
    let mut deps_span: Option<ManifestSpan> = None;
    let mut aliases_value: Option<&Value> = None;

    for (key, value) in entries {
        let Some(name) = key.as_keyword() else {
            return Err(at(
                &key.span,
                format!(
                    "top-level keys in deps.edn must be keywords, got {}",
                    key.to_edn()
                ),
            ));
        };
        match name {
            "paths" => {
                let decoded = decode_paths(lines, value, ":paths", None)?;
                explicit_paths = Some((decoded, manifest_span(lines, &value.span)));
            }
            "deps" => {
                deps = decode_deps(lines, value, ":deps")?;
                deps_span = Some(manifest_span(lines, &value.span));
            }
            "aliases" => {
                if !matches!(value.kind, ValueKind::Map(_)) {
                    return Err(at(
                        &value.span,
                        format!(
                            ":aliases must be a map of alias keywords to alias maps, got {}",
                            value.to_edn()
                        ),
                    ));
                }
                aliases_value = Some(value);
            }
            "deps/prep-lib" => {
                return Err(at(
                    &key.span,
                    ":deps/prep-lib is not supported: light-cljs runs no dependency build hooks"
                        .into(),
                ));
            }
            "extra-deps"
            | "override-deps"
            | "replace-deps"
            | "default-deps"
            | "extra-paths"
            | "replace-paths"
            | "classpath-overrides" => {
                return Err(at(
                    &key.span,
                    format!(
                        ":{name} belongs inside an alias under :aliases, not at the top level of deps.edn"
                    ),
                ));
            }
            "dependencies" => {
                return Err(at(
                    &key.span,
                    ":dependencies is not a deps.edn key; use :deps".into(),
                ));
            }
            "source-paths" => {
                return Err(at(
                    &key.span,
                    ":source-paths belongs in light-cljs.edn; use :paths in deps.edn".into(),
                ));
            }
            "dep" => {
                return Err(at(
                    &key.span,
                    "unknown top-level key :dep in deps.edn; did you mean :deps?".into(),
                ));
            }
            "path" => {
                return Err(at(
                    &key.span,
                    "unknown top-level key :path in deps.edn; did you mean :paths?".into(),
                ));
            }
            "alias" => {
                return Err(at(
                    &key.span,
                    "unknown top-level key :alias in deps.edn; did you mean :aliases?".into(),
                ));
            }
            _ => {
                // Other unrelated top-level keys (such as :mvn/repos or
                // tool-specific keys like :cljd/opts) are ignored.
            }
        }
    }

    let (mut paths, paths_defaulted, paths_span) = match explicit_paths {
        Some((paths, span)) => (paths, false, Some(span)),
        None => (
            vec![PathEntry {
                path: DEFAULT_SOURCE_PATH.to_owned(),
                span: None,
                alias: None,
            }],
            true,
            None,
        ),
    };

    let mut override_deps: Vec<Dependency> = Vec::new();
    if !active_aliases.is_empty() {
        let Some(aliases_val) = aliases_value else {
            return Err(at(
                &document.span,
                format!(
                    "selected alias :{} is not defined in deps.edn (no :aliases map)",
                    active_aliases[0]
                ),
            ));
        };
        let ValueKind::Map(alias_entries) = &aliases_val.kind else {
            unreachable!("aliases_value was validated as a map");
        };
        for alias_name in &active_aliases {
            let Some((_, alias_body)) = alias_entries
                .iter()
                .find(|(key, _)| key.as_keyword() == Some(alias_name.as_str()))
            else {
                let mut defined: Vec<String> = alias_entries
                    .iter()
                    .filter_map(|(key, _)| key.as_keyword().map(|name| format!(":{name}")))
                    .collect();
                defined.sort();
                let summary = if defined.is_empty() {
                    "none".to_owned()
                } else {
                    defined.join(", ")
                };
                return Err(at(
                    &aliases_val.span,
                    format!(
                        "selected alias :{alias_name} is not defined in :aliases (defined aliases: {summary})"
                    ),
                ));
            };
            let decoded = decode_alias(lines, alias_name, alias_body)?;
            paths.extend(decoded.extra_paths);
            merge_dependencies(&mut deps, decoded.extra_deps);
            merge_dependencies(&mut override_deps, decoded.override_deps);
        }
    }

    Ok(LibraryManifest {
        path: path.to_owned(),
        paths,
        paths_defaulted,
        paths_span,
        deps,
        deps_span,
        active_aliases,
        override_deps,
    })
}

struct DecodedAlias {
    extra_paths: Vec<PathEntry>,
    extra_deps: Vec<Dependency>,
    override_deps: Vec<Dependency>,
}

fn merge_dependencies(target: &mut Vec<Dependency>, additions: Vec<Dependency>) {
    for dep in additions {
        if let Some(existing) = target
            .iter_mut()
            .find(|existing| existing.library == dep.library)
        {
            *existing = dep;
        } else {
            target.push(dep);
        }
    }
}

fn decode_alias(
    lines: &LineIndex,
    alias_name: &str,
    value: &Value,
) -> Result<DecodedAlias, Located> {
    let ValueKind::Map(entries) = &value.kind else {
        return Err(at(
            &value.span,
            format!(
                "selected alias :{alias_name} must be a map, got {}",
                value.to_edn()
            ),
        ));
    };

    let mut extra_paths = Vec::new();
    let mut extra_deps = Vec::new();
    let mut override_deps = Vec::new();

    for (key, field_value) in entries {
        let Some(key_name) = key.as_keyword() else {
            return Err(at(
                &key.span,
                format!(
                    "keys in selected alias :{alias_name} must be keywords, got {}",
                    key.to_edn()
                ),
            ));
        };
        match key_name {
            "extra-paths" => {
                let context = format!(":extra-paths in alias :{alias_name}");
                extra_paths = decode_paths(lines, field_value, &context, Some(alias_name))?;
            }
            "extra-deps" => {
                let context = format!(":extra-deps in alias :{alias_name}");
                extra_deps = decode_deps(lines, field_value, &context)?;
            }
            "override-deps" => {
                let context = format!(":override-deps in alias :{alias_name}");
                override_deps = decode_deps(lines, field_value, &context)?;
            }
            other => {
                return Err(at(
                    &key.span,
                    format!(
                        "unsupported key :{other} in selected alias :{alias_name}; \
                         supported alias keys are :extra-paths, :extra-deps, and :override-deps"
                    ),
                ));
            }
        }
    }

    Ok(DecodedAlias {
        extra_paths,
        extra_deps,
        override_deps,
    })
}

fn decode_paths(
    lines: &LineIndex,
    value: &Value,
    context: &str,
    alias: Option<&str>,
) -> Result<Vec<PathEntry>, Located> {
    let ValueKind::Vector(items) = &value.kind else {
        return Err(at(
            &value.span,
            format!(
                "{context} must be a vector of path strings, got {}",
                value.to_edn()
            ),
        ));
    };
    let mut paths = Vec::with_capacity(items.len());
    for item in items {
        let Some(text) = item.as_str() else {
            return Err(at(
                &item.span,
                format!(
                    "each entry in {context} must be a non-empty path string, got {}",
                    item.to_edn()
                ),
            ));
        };
        if text.is_empty() || text.contains('\0') {
            return Err(at(
                &item.span,
                format!(
                    "each entry in {context} must be a non-empty path string, got {}",
                    item.to_edn()
                ),
            ));
        }
        paths.push(PathEntry {
            path: text.to_owned(),
            span: Some(manifest_span(lines, &item.span)),
            alias: alias.map(str::to_owned),
        });
    }
    Ok(paths)
}

fn decode_deps(
    lines: &LineIndex,
    value: &Value,
    context: &str,
) -> Result<Vec<Dependency>, Located> {
    let ValueKind::Map(entries) = &value.kind else {
        return Err(at(
            &value.span,
            format!(
                "{context} must be a map of library symbols to coordinates, got {}",
                value.to_edn()
            ),
        ));
    };
    let mut deps = Vec::with_capacity(entries.len());
    for (lib_value, coord_value) in entries {
        let library = decode_library_name(lib_value, context)?;
        let (coordinate, exclusions) = decode_coordinate(lines, &library, coord_value)?;
        deps.push(Dependency {
            library,
            library_span: manifest_span(lines, &lib_value.span),
            coordinate,
            coordinate_span: manifest_span(lines, &coord_value.span),
            exclusions,
        });
    }
    Ok(deps)
}

fn decode_library_name(value: &Value, context: &str) -> Result<LibraryName, Located> {
    let Some(symbol) = value.as_symbol() else {
        return Err(at(
            &value.span,
            format!(
                "dependency name in {context} must be a qualified symbol such as group/name, got {}",
                value.to_edn()
            ),
        ));
    };
    LibraryName::parse(symbol).ok_or_else(|| {
        at(
            &value.span,
            format!(
                "dependency name {symbol} in {context} must be a qualified symbol such as group/name"
            ),
        )
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CoordFamily {
    Local,
    Git,
    Maven,
}

impl CoordFamily {
    fn label(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Git => "Git",
            Self::Maven => "Maven",
        }
    }
}

fn decode_coordinate(
    lines: &LineIndex,
    library: &LibraryName,
    value: &Value,
) -> Result<(Coordinate, Vec<Exclusion>), Located> {
    let ValueKind::Map(entries) = &value.kind else {
        return Err(at(
            &value.span,
            format!(
                "coordinate for {library} must be a map, got {}",
                value.to_edn()
            ),
        ));
    };
    if entries.is_empty() {
        return Err(at(
            &value.span,
            format!(
                "coordinate for {library} is empty; expected :local/root, :git/url with :git/sha, or :mvn/version"
            ),
        ));
    }

    let mut family: Option<(CoordFamily, &'static str)> = None;
    let mut local_root: Option<String> = None;
    let mut git_url: Option<String> = None;
    let mut git_sha: Option<String> = None;
    let mut git_tag: Option<String> = None;
    let mut deps_root: Option<String> = None;
    let mut mvn_version: Option<String> = None;
    let mut exclusions: Vec<Exclusion> = Vec::new();

    let mut claim_family = |next: CoordFamily, key_name: &'static str, key_span: &Range<usize>| {
        match family {
            None => {
                family = Some((next, key_name));
                Ok(())
            }
            Some((existing, _)) if existing == next => Ok(()),
            Some((existing, existing_key)) => Err(at(
                key_span,
                format!(
                    "dependency {library} mixes {} (:{existing_key}) and {} (:{key_name}) coordinates; specify only one coordinate type",
                    existing.label(),
                    next.label()
                ),
            )),
        }
    };

    for (key, field_value) in entries {
        let Some(key_name) = key.as_keyword() else {
            return Err(at(
                &key.span,
                format!(
                    "coordinate keys for {library} must be keywords, got {}",
                    key.to_edn()
                ),
            ));
        };
        match key_name {
            "local/root" => {
                claim_family(CoordFamily::Local, "local/root", &key.span)?;
                local_root = Some(decode_local_root(library, field_value)?);
            }
            "git/url" => {
                claim_family(CoordFamily::Git, "git/url", &key.span)?;
                git_url = Some(decode_git_url(library, field_value)?);
            }
            "git/sha" => {
                claim_family(CoordFamily::Git, "git/sha", &key.span)?;
                git_sha = Some(decode_git_sha(library, field_value)?);
            }
            "git/tag" => {
                claim_family(CoordFamily::Git, "git/tag", &key.span)?;
                git_tag = Some(decode_git_tag(library, field_value)?);
            }
            "deps/root" => {
                claim_family(CoordFamily::Git, "deps/root", &key.span)?;
                deps_root = Some(decode_deps_root(library, field_value)?);
            }
            "mvn/version" => {
                claim_family(CoordFamily::Maven, "mvn/version", &key.span)?;
                mvn_version = Some(decode_mvn_version(library, field_value)?);
            }
            "exclusions" => {
                exclusions = decode_exclusions(lines, library, field_value)?;
            }
            "sha" => {
                return Err(at(
                    &key.span,
                    format!("unsupported key :sha in coordinate for {library}; use :git/sha"),
                ));
            }
            "tag" => {
                return Err(at(
                    &key.span,
                    format!("unsupported key :tag in coordinate for {library}; use :git/tag"),
                ));
            }
            other => {
                return Err(at(
                    &key.span,
                    format!("unsupported key :{other} in coordinate for {library}"),
                ));
            }
        }
    }

    let coordinate = match family.map(|(kind, _)| kind) {
        Some(CoordFamily::Local) => Coordinate::Local(LocalCoordinate {
            root: local_root.expect("local family requires :local/root"),
        }),
        Some(CoordFamily::Git) => match (git_url, git_sha) {
            (Some(url), Some(sha)) => Coordinate::Git(GitCoordinate {
                url,
                sha,
                tag: git_tag,
                deps_root,
            }),
            (Some(_), None) => {
                return Err(at(
                    &value.span,
                    format!("Git dependency {library} is missing required :git/sha"),
                ));
            }
            (None, Some(_)) => {
                return Err(at(
                    &value.span,
                    format!(
                        "Git dependency {library} is missing required :git/url \
                         (implicit Git host URLs are not supported)"
                    ),
                ));
            }
            (None, None) => {
                return Err(at(
                    &value.span,
                    format!("Git dependency {library} requires both :git/url and :git/sha"),
                ));
            }
        },
        Some(CoordFamily::Maven) => Coordinate::Maven(MavenCoordinate {
            version: mvn_version.expect("maven family requires :mvn/version"),
        }),
        None => {
            return Err(at(
                &value.span,
                format!(
                    "coordinate for {library} must specify :local/root, :git/url with :git/sha, or :mvn/version"
                ),
            ));
        }
    };

    Ok((coordinate, exclusions))
}

fn decode_local_root(library: &LibraryName, value: &Value) -> Result<String, Located> {
    let Some(text) = value.as_str() else {
        return Err(at(
            &value.span,
            format!(
                ":local/root for {library} must be a non-empty path string, got {}",
                value.to_edn()
            ),
        ));
    };
    if text.is_empty() || text.contains('\0') {
        return Err(at(
            &value.span,
            format!(
                ":local/root for {library} must be a non-empty path string, got {}",
                value.to_edn()
            ),
        ));
    }
    Ok(text.to_owned())
}

fn decode_git_url(library: &LibraryName, value: &Value) -> Result<String, Located> {
    let Some(text) = value.as_str() else {
        return Err(at(
            &value.span,
            format!(
                ":git/url for {library} must be a non-empty URL string, got {}",
                value.to_edn()
            ),
        ));
    };
    if text.trim().is_empty() || text.contains(['\0', '\n', '\r']) {
        return Err(at(
            &value.span,
            format!(
                ":git/url for {library} must be a non-empty URL string, got {}",
                value.to_edn()
            ),
        ));
    }
    Ok(text.to_owned())
}

fn decode_git_sha(library: &LibraryName, value: &Value) -> Result<String, Located> {
    let Some(text) = value.as_str() else {
        return Err(at(
            &value.span,
            format!(
                ":git/sha for {library} must be a pinned hexadecimal commit SHA \
                 (7-40 or 64 hex characters), got {}",
                value.to_edn()
            ),
        ));
    };
    let valid_len = (7..=40).contains(&text.len()) || text.len() == 64;
    if !valid_len || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(at(
            &value.span,
            format!(
                ":git/sha for {library} must be a pinned hexadecimal commit SHA \
                 (7-40 or 64 hex characters), got {}",
                value.to_edn()
            ),
        ));
    }
    Ok(text.to_ascii_lowercase())
}

fn decode_git_tag(library: &LibraryName, value: &Value) -> Result<String, Located> {
    let Some(text) = value.as_str() else {
        return Err(at(
            &value.span,
            format!(
                ":git/tag for {library} must be a non-empty tag string, got {}",
                value.to_edn()
            ),
        ));
    };
    if text.trim().is_empty() || text.contains(['\0', '\n', '\r']) {
        return Err(at(
            &value.span,
            format!(
                ":git/tag for {library} must be a non-empty tag string, got {}",
                value.to_edn()
            ),
        ));
    }
    Ok(text.to_owned())
}

fn decode_deps_root(library: &LibraryName, value: &Value) -> Result<String, Located> {
    let Some(text) = value.as_str() else {
        return Err(at(
            &value.span,
            format!(
                ":deps/root for {library} must be a non-empty relative path string, got {}",
                value.to_edn()
            ),
        ));
    };
    if text.is_empty() || text.contains('\0') {
        return Err(at(
            &value.span,
            format!(
                ":deps/root for {library} must be a non-empty relative path string, got {}",
                value.to_edn()
            ),
        ));
    }
    if !is_safe_relative_subpath(text) {
        return Err(at(
            &value.span,
            format!(
                ":deps/root for {library} must stay within the repository (relative path without ..), got {}",
                value.to_edn()
            ),
        ));
    }
    Ok(text.to_owned())
}

pub(crate) fn is_safe_relative_subpath(text: &str) -> bool {
    if text.starts_with('/') || text.starts_with('\\') {
        return false;
    }
    // Reject Windows drive prefixes like `C:...` on all platforms.
    if text.as_bytes().get(1) == Some(&b':') && text.as_bytes()[0].is_ascii_alphabetic() {
        return false;
    }
    for segment in text.split(['/', '\\']) {
        if segment == ".." {
            return false;
        }
    }
    for component in Path::new(text).components() {
        if matches!(
            component,
            Component::RootDir | Component::Prefix(_) | Component::ParentDir
        ) {
            return false;
        }
    }
    true
}

fn decode_mvn_version(library: &LibraryName, value: &Value) -> Result<String, Located> {
    let Some(text) = value.as_str() else {
        return Err(at(
            &value.span,
            format!(
                ":mvn/version for {library} must be an exact version string, got {}",
                value.to_edn()
            ),
        ));
    };
    if text.is_empty() {
        return Err(at(
            &value.span,
            format!(
                ":mvn/version for {library} must be an exact version string, got {}",
                value.to_edn()
            ),
        ));
    }
    if is_dynamic_maven_version(text) {
        return Err(at(
            &value.span,
            format!(
                ":mvn/version for {library} must be an exact version; dynamic version {} is not supported",
                value.to_edn()
            ),
        ));
    }
    if text == "."
        || text == ".."
        || text.chars().any(char::is_whitespace)
        || text.contains(['/', '\\', '\0'])
    {
        return Err(at(
            &value.span,
            format!(
                ":mvn/version for {library} is not a valid Maven version: {}",
                value.to_edn()
            ),
        ));
    }
    Ok(text.to_owned())
}

fn is_dynamic_maven_version(version: &str) -> bool {
    version.eq_ignore_ascii_case("RELEASE")
        || version.eq_ignore_ascii_case("LATEST")
        || version.eq_ignore_ascii_case("SNAPSHOT")
        || version
            .as_bytes()
            .last_chunk::<9>()
            .is_some_and(|suffix| suffix.eq_ignore_ascii_case(b"-SNAPSHOT"))
        || version.contains(['[', ']', '(', ')', ','])
}

fn decode_exclusions(
    lines: &LineIndex,
    library: &LibraryName,
    value: &Value,
) -> Result<Vec<Exclusion>, Located> {
    let ValueKind::Vector(items) = &value.kind else {
        return Err(at(
            &value.span,
            format!(
                ":exclusions for {library} must be a vector of qualified library symbols, got {}",
                value.to_edn()
            ),
        ));
    };
    let mut exclusions = Vec::with_capacity(items.len());
    for item in items {
        let Some(symbol) = item.as_symbol() else {
            return Err(at(
                &item.span,
                format!(
                    "each entry in :exclusions for {library} must be a qualified symbol such as group/name, got {}",
                    item.to_edn()
                ),
            ));
        };
        let excluded = LibraryName::parse(symbol).ok_or_else(|| {
            at(
                &item.span,
                format!(
                    "each entry in :exclusions for {library} must be a qualified symbol such as group/name, got {symbol}"
                ),
            )
        })?;
        exclusions.push(Exclusion {
            library: excluded,
            span: manifest_span(lines, &item.span),
        });
    }
    Ok(exclusions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_map_rejects_unpaired_trailing_child() {
        let source = "{:a 1 :b}";
        let lines = LineIndex::new(source);
        let nodes = vec![
            Node {
                kind: NodeKind::Keyword {
                    auto_resolve: false,
                },
                span: 1..3,
            },
            Node {
                kind: NodeKind::Number(NumberKind::Integer),
                span: 4..5,
            },
            Node {
                kind: NodeKind::Keyword {
                    auto_resolve: false,
                },
                span: 6..8,
            },
        ];
        let active = BTreeSet::new();
        let reader = Reader {
            source,
            lines: &lines,
            nodes: &nodes,
            active_aliases: &active,
        };
        let err = reader
            .read_map(
                0..source.len(),
                &[NodeId(0), NodeId(1), NodeId(2)],
                None,
                false,
                false,
            )
            .unwrap_err();
        assert_eq!(err.span, 0..source.len());
        assert_eq!(err.message, "map requires an even number of forms");
    }
}
