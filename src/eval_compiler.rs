//! Incremental compiler metadata for an explicit application evaluation session.
//! The macro host owns a separate compilation heap; no application value enters it.
use crate::analyzer::{AnalysisOptions, AnalysisWarning, NamespaceResolution};
use crate::compiler_data::{Datum, DatumKind, Form, Name, Source};
use crate::source_provider::SourceInput;
use crate::{AnalysisError, AnalysisErrorKind, ExprContext, MacroHost, Program};

type NamespaceContext = (Vec<(String, String)>, Vec<String>, NamespaceResolution);
type NamespaceDirective = (
    Vec<crate::source_provider::LoadRequest>,
    Option<crate::compiler::SessionNamespaceDirective>,
);

struct SavedCompilerVar {
    id: crate::analyzer::GlobalId,
    name: String,
    declared: bool,
    unbound: bool,
    type_descriptor: bool,
    constant: bool,
    define: bool,
    boolean_tag: bool,
    metadata: Option<crate::ExprId>,
    arity: Option<Vec<(usize, bool)>>,
    record_fields: Option<usize>,
    protocol_methods: Option<Vec<crate::analyzer::ProtocolMethod>>,
    record_constructor: bool,
}

#[derive(Default)]
pub(crate) struct SavedNamespaceVars {
    vars: Vec<SavedCompilerVar>,
    host: crate::macro_host::SavedNamespaceVars,
}

fn collect_defined_globals(program: &Program, from: usize, out: &mut Vec<(String, String)>) {
    let mut push = |id: crate::analyzer::GlobalId| {
        let g = &program.globals[id.0];
        if g.declared && !g.name.contains('.') && g.name != crate::analyzer::ENTRY_VALUE {
            out.push((g.namespace.clone(), g.name.clone()));
        }
    };
    for expr in program.exprs.tail_from(from) {
        match &expr.kind {
            crate::ExprKind::Def { global, .. } => push(*global),
            crate::ExprKind::DefType { global, layout, .. } => {
                push(*global);
                if let Some(ctor) = layout.constructor {
                    push(ctor);
                }
                if let Some(map_ctor) = layout.map_constructor {
                    push(map_ctor);
                }
            }
            crate::ExprKind::DefProtocol {
                global, methods, ..
            } => {
                push(*global);
                for method in methods {
                    push(method.global);
                }
            }
            _ => {}
        }
    }
}

pub(crate) struct InteractiveCompiler {
    pub(crate) host: MacroHost,
    program: Option<Program>,
    namespace: String,
    aliases: Vec<(String, String)>,
    requires: Vec<String>,
    resolution: NamespaceResolution,
    pub(crate) options: AnalysisOptions,
    pub(crate) warnings: Vec<AnalysisWarning>,
    pub(crate) policy: NamePolicy,
    exposed: std::collections::HashSet<Name>,
    contexts: std::collections::HashMap<String, NamespaceContext>,
    /// Indexes of the retained program's first `indexed` globals, which
    /// grow with each form's new globals: their names, each namespace's
    /// globals in ID order, and, with the namespaces entered before, the
    /// session's namespaces, which its forms address as if required.
    names: crate::name_index::NameIndex,
    namespace_globals: crate::emitter::NamespaceGlobals,
    /// The retained program's namespaces, by name.
    program_namespaces: std::collections::HashMap<String, usize>,
    indexed_namespaces: usize,
    /// The namespaces whose registration may have changed since the last
    /// [`Self::clear_touched`]: those a form was analyzed in or defined in
    /// ([`crate::dev_session`]).
    touched: std::collections::HashSet<String>,
    /// Monotonic counter per namespace bumped whenever an existing `GlobalId`
    /// flips `declared` (unbind or in-place re-declaration), so incremental
    /// registration knows to emit a full replacement.
    declaration_versions: std::collections::HashMap<String, u64>,
    /// Stack of active file loads `(namespace, defined_var_names)` for tracking
    /// which Vars a file load defines (including macro-expanded definitions).
    defined_in_load: Vec<(String, std::collections::HashSet<String>)>,
    /// `(namespace, name)` pairs defined by the most recent [`Self::analyze_form`].
    last_defined: Vec<(String, String)>,
    /// `(namespace, name)` source macros defined by the most recent
    /// [`Self::analyze_form`] during a file load.
    last_defined_macros: Vec<(String, String)>,
    namespaces: crate::analyzer::SessionNamespaces,
    indexed: usize,
    /// The arities the retained program's definitions declare.
    arities: crate::analyzer::DiagnosticArities,
    /// The retained program's record layouts, which each form's analysis
    /// starts from instead of scanning every retained expression again.
    record_layouts: crate::analyzer::RecordLayouts,
    /// How many retained expressions no metadata may reach any more, which
    /// a full compaction drops once they are half of them.
    released: usize,
    /// The retained program's dev hook definitions, by global ID
    /// ([`crate::dev_build::hook_definition`]), as of the last
    /// [`Self::dev_hooks`]; and the globals whose metadata forms have set or
    /// replaced since, or `None` when every global must be looked at again:
    /// a program adopted or compacted, or expressions changed in place.
    hook_definitions: std::collections::BTreeMap<usize, crate::dev_build::HookDefinition>,
    hook_changes: Option<Vec<usize>>,
    /// The names of the current namespace that the forms of a file read ahead
    /// of their turn define before the form being read
    /// ([`crate::dev_session`]): a syntax quote qualifies them as its own, as
    /// when the file is read form by form ([`Self::resolve_binding`]).
    pub(crate) defined_ahead: std::collections::HashSet<String>,
    /// Two-file compile/runtime half state while loading a two-file namespace.
    pub(crate) two_file: Option<crate::analyzer::TwoFileState>,
    /// `light.build` serves the compiler for its whole life: every form it
    /// reads, analyzes or expands is compile time, with its current
    /// namespace as the expansion site ([`Self::build_site`]).
    build: crate::build_services::BuildGuard,
}
impl InteractiveCompiler {
    #[cfg(all(test, light_native))]
    pub(crate) fn new() -> Self {
        Self::with_host(MacroHost::new())
    }
    pub(crate) fn with_host(mut host: MacroHost) -> Self {
        host.begin_compilation();
        host.tables.interactive = true;
        let build = crate::build_services::BuildGuard::enter(
            &host.engine.build,
            None,
            host.tables.configuration.clone(),
        );
        Self {
            build,
            host,
            program: None,
            namespace: "cljs.user".into(),
            aliases: vec![],
            requires: vec![],
            resolution: NamespaceResolution::default(),
            options: AnalysisOptions::default(),
            warnings: vec![],
            policy: NamePolicy::default(),
            exposed: Default::default(),
            contexts: Default::default(),
            names: Default::default(),
            namespace_globals: Default::default(),
            program_namespaces: Default::default(),
            indexed_namespaces: 0,
            touched: Default::default(),
            declaration_versions: Default::default(),
            defined_in_load: Vec::new(),
            last_defined: Vec::new(),
            last_defined_macros: Vec::new(),
            namespaces: Default::default(),
            indexed: 0,
            arities: Default::default(),
            record_layouts: Default::default(),
            released: 0,
            hook_definitions: Default::default(),
            hook_changes: None,
            defined_ahead: Default::default(),
            two_file: None,
        }
    }
    pub(crate) fn namespace(&self) -> &str {
        &self.namespace
    }
    /// The resources `light.build` reads: the session's source provider's.
    pub(crate) fn serve_resources(
        &self,
        resources: Option<std::rc::Rc<dyn crate::source_provider::ResourceProvider>>,
    ) {
        self.build.provide(resources);
    }
    /// The current namespace, in `file` (the form's source), is the
    /// expansion site of the macros, helpers and data readers that run
    /// next, and records what they read. Every form is source 0 of the
    /// interactive compiler.
    fn build_site(&self, file: &str) {
        self.build.analyze(0, &self.namespace, Some(file));
    }
    pub(crate) fn set_namespace(&mut self, namespace: &str) {
        if self.namespace == namespace {
            return;
        }
        self.namespaces.insert(&self.namespace);
        self.contexts.insert(
            self.namespace.clone(),
            (
                self.aliases.clone(),
                self.requires.clone(),
                self.resolution.clone(),
            ),
        );
        self.namespace = namespace.into();
        let (aliases, requires, resolution) =
            self.contexts.get(namespace).cloned().unwrap_or_default();
        self.aliases = aliases;
        self.requires = requires;
        self.resolution = resolution;
    }
    /// The requires of `namespace`, the current namespace or one entered
    /// before, as its directives left them.
    pub(crate) fn namespace_requires(&self, namespace: &str) -> Vec<String> {
        if namespace == self.namespace {
            self.requires.clone()
        } else {
            self.contexts
                .get(namespace)
                .map(|(_, requires, _)| requires.clone())
                .unwrap_or_default()
        }
    }
    pub(crate) fn namespace_packages(&self, namespace: &str) -> &[crate::analyzer::PackageRequire] {
        if namespace == self.namespace {
            &self.resolution.packages
        } else {
            self.contexts
                .get(namespace)
                .map_or(&[], |(_, _, r)| r.packages.as_slice())
        }
    }
    pub(crate) fn set_alias(&mut self, alias: &str, namespace: &str) {
        self.aliases.retain(|(a, _)| a != alias);
        self.resolution.js_refers.retain(|(local, target)| {
            local != alias || !matches!(target, crate::analyzer::JsRefer::Package(..))
        });
        self.aliases.push((alias.into(), namespace.into()));
    }
    pub(crate) fn set_imports(&mut self, imports: Vec<crate::MacroImport>) -> Result<(), String> {
        for import in &imports {
            if let Some(alias) = &import.alias {
                self.set_alias(alias, &import.namespace);
            }
            for name in &import.refers {
                self.resolution
                    .refers
                    .push((name.clone(), import.namespace.clone(), name.clone()));
            }
            self.requires.push(import.namespace.clone());
        }
        self.host.set_interactive_imports(&self.namespace, imports)
    }
    pub(crate) fn validate_imports(&self) -> Result<(), String> {
        for (_, namespace, name) in &self.resolution.refers {
            let exists = self
                .globals()
                .any(|g| g.namespace == *namespace && g.name == *name && g.declared)
                || self
                    .host
                    .tables
                    .javascript_macros
                    .contains_key(&format!("{namespace}/{name}"))
                || (matches!(namespace.as_str(), "cljs.core" | "clojure.core")
                    && (crate::CoreFnId::resolve(name).is_some()
                        || crate::compiler_names::core_macro(name)));
            if !exists {
                return Err(format!(
                    "{namespace}/{name} (:refer does not name a public Var or macro)"
                ));
            }
            if namespace != &self.namespace && self.host.source_binding_private(namespace, name) {
                return Err(format!("{namespace}/{name} is private"));
            }
        }
        Ok(())
    }
    pub(crate) fn globals(&self) -> impl Iterator<Item = &crate::GlobalBinding> {
        self.program.iter().flat_map(|p| p.globals.iter())
    }
    /// The retained program: the session's namespaces, their reader contexts
    /// and definitions, once a form was analyzed.
    pub(crate) fn program(&self) -> Option<&Program> {
        self.program.as_ref()
    }
    /// The dev hooks of the retained program, with its namespaces ordered as
    /// `namespaces` ([`crate::dev_build::program_hooks`]): only the globals
    /// whose metadata changed since the last call are looked at again.
    pub(crate) fn dev_hooks(
        &mut self,
        namespaces: &[String],
    ) -> [Vec<crate::dev_build::DevHook>; 2] {
        let Some(program) = &self.program else {
            return Default::default();
        };
        let definitions = &mut self.hook_definitions;
        match self.hook_changes.replace(Vec::new()) {
            Some(changes) => {
                definitions.split_off(&program.globals.len());
                for id in changes {
                    match program
                        .globals
                        .get(id)
                        .and_then(|global| crate::dev_build::hook_definition(program, global))
                    {
                        Some(definition) => definitions.insert(id, definition),
                        None => definitions.remove(&id),
                    };
                }
            }
            None => {
                definitions.clear();
                definitions.extend(program.globals.iter().enumerate().filter_map(
                    |(id, global)| {
                        crate::dev_build::hook_definition(program, global).map(|hook| (id, hook))
                    },
                ));
            }
        }
        let hooks = crate::dev_build::ordered_hooks(
            program,
            definitions
                .iter()
                .map(|(&id, &definition)| (id, definition)),
            namespaces,
        );
        debug_assert_eq!(
            hooks,
            crate::dev_build::program_hooks(program, namespaces),
            "the hooks kept between forms are not the program's"
        );
        hooks
    }
    /// Retain `program`, a whole-program build this compiler's host made,
    /// as the program later forms compile against.
    pub(crate) fn adopt_program(&mut self, program: &Program) {
        let mut retained = crate::program_fragment::interactive_resolution_snapshot(program);
        // The global the build's root reads the entry's value from, when
        // lazily reached sources follow the entry, is the last one and no
        // definition: a session that loaded the program has none.
        if let Some(last) = retained.globals.last()
            && last.name == crate::analyzer::ENTRY_VALUE
        {
            retained.globals.truncate(retained.globals.len() - 1);
            retained.globals.freeze();
        }
        self.program = Some(retained);
        self.released = 0;
        self.hook_changes = None;
        self.names = Default::default();
        self.namespace_globals.clear();
        self.declaration_versions.clear();
        self.program_namespaces.clear();
        self.indexed_namespaces = 0;
        self.indexed = 0;
        self.index_globals();
        self.arities.clear();
        self.record_layouts = Default::default();
        if let Some(program) = &self.program {
            crate::analyzer::extend_declared_arities(program, 0, &mut self.arities);
            self.record_layouts.extend(&program.exprs);
        }
    }
    /// Index the retained program's globals added since the last call.
    fn index_globals(&mut self) {
        let Some(program) = &self.program else {
            return;
        };
        let added = self.indexed_namespaces..program.namespaces.len();
        for (position, namespace) in added.clone().zip(program.namespaces.range(added)) {
            self.program_namespaces
                .entry(namespace.clone())
                .or_insert(position);
        }
        self.indexed_namespaces = program.namespaces.len();
        let added = self.indexed..program.globals.len();
        let mut touched = std::collections::HashSet::new();
        for (index, global) in added.clone().zip(program.globals.range(added)) {
            let id = crate::analyzer::GlobalId(index);
            self.names
                .insert((global.namespace.clone(), global.name.clone()), id);
            if !self.namespace_globals.contains_key(&global.namespace) {
                self.namespace_globals
                    .insert(global.namespace.clone(), Default::default());
                self.namespaces.insert(&global.namespace);
            }
            if !global.unbound {
                self.namespace_globals
                    .get_mut(&global.namespace)
                    .expect("namespace")
                    .push(id);
                touched.insert(&global.namespace);
            }
        }
        self.touched
            .extend(touched.iter().map(|namespace| (*namespace).clone()));
        // Frozen, a namespace's table is shared by the analyses that copy it.
        for namespace in touched {
            if let Some(ids) = self.namespace_globals.get_mut(namespace) {
                ids.freeze();
            }
        }
        self.indexed = program.globals.len();
    }
    /// Whether the session has defined or declared `namespace/name`.
    pub(crate) fn defines(&self, namespace: &str, name: &str) -> bool {
        self.globals()
            .any(|g| g.declared && g.namespace == namespace && g.name == name)
    }
    pub(crate) fn read_forms(
        &self,
        input: &SourceInput,
    ) -> Result<Vec<Form>, crate::compiler_data::ReadError> {
        let mut cursor = 0;
        let mut forms = Vec::new();
        while let Some(form) = self.next_form(input, &mut cursor)? {
            forms.push(form);
        }
        Ok(forms)
    }
    pub(crate) fn next_form(
        &self,
        input: &SourceInput,
        cursor: &mut usize,
    ) -> Result<Option<Form>, crate::compiler_data::ReadError> {
        self.next_form_with_warnings(input, cursor, None)
    }
    pub(crate) fn next_form_with_warnings(
        &self,
        input: &SourceInput,
        cursor: &mut usize,
        warnings: Option<&mut Vec<AnalysisWarning>>,
    ) -> Result<Option<Form>, crate::compiler_data::ReadError> {
        let source = Source::new(&input.file, &input.source);
        self.next_form_in_source_with_warnings(input, cursor, source, warnings)
    }
    pub(crate) fn next_form_in_source_with_warnings(
        &self,
        input: &SourceInput,
        cursor: &mut usize,
        source: Source,
        warnings: Option<&mut Vec<AnalysisWarning>>,
    ) -> Result<Option<Form>, crate::compiler_data::ReadError> {
        loop {
            let mut parser = crate::Parser::at_offset(&input.source, *cursor).retaining_discards();
            let root = parser.read_form().map_err(|e| {
                let mut message = e.to_string();
                if let Some(open) = &e.related {
                    let (line, column) = source.line_column(open.start).unwrap();
                    message.push_str(&format!("; opened at {}:{line}:{column}", source.name()));
                }
                crate::compiler_data::ReadError {
                    message,
                    span: source.span(e.span).unwrap(),
                    related: e.related.and_then(|span| source.span(span)),
                }
            })?;
            let Some(root) = root else {
                *cursor = parser.position();
                if crate::compiler::allows_reader_conditionals(&input.file) {
                    let mut discards = parser.discarded().to_vec();
                    let mut syntax = crate::SyntaxTree {
                        nodes: parser.into_nodes(),
                        roots: vec![],
                    };
                    crate::compiler_reader::select_cljs(&input.source, &mut syntax, &mut discards)
                        .map_err(|e| crate::compiler_data::ReadError {
                            message: e.to_string(),
                            span: source.span(e.span).unwrap(),
                            related: None,
                        })?;
                }
                return Ok(None);
            };
            let (syntax, discards, next_cursor, reader_warnings) =
                if crate::compiler::allows_reader_conditionals(&input.file) {
                    let mut roots = vec![root];
                    loop {
                        let mut discards = parser.discarded().to_vec();
                        let mut syntax = crate::SyntaxTree {
                            nodes: parser.nodes().to_vec(),
                            roots: roots.clone(),
                        };
                        let mut form_warnings = Vec::new();
                        if let Err(e) = crate::compiler_reader::select_cljs_with_warnings(
                            &input.source,
                            &mut syntax,
                            &mut discards,
                            warnings.is_some().then_some(&mut form_warnings),
                        ) {
                            // An inactive top-level conditional under a prefix may
                            // require the next syntactic root. Do not cross a closed
                            // collection boundary or eagerly read later source forms.
                            if matches!(
                                e.kind,
                                crate::AnalysisErrorKind::InvalidForm(
                                    "reader prefix requires one selected form"
                                )
                            ) && e.span.end == parser.nodes()[roots.last().unwrap().0].span.end
                                && let Some(next) = parser.read_form().map_err(|e| {
                                    crate::compiler_data::ReadError {
                                        message: e.to_string(),
                                        span: source.span(e.span).unwrap(),
                                        related: e.related.and_then(|span| source.span(span)),
                                    }
                                })?
                            {
                                roots.push(next);
                                continue;
                            }
                            return Err(crate::compiler_data::ReadError {
                                message: e.to_string(),
                                span: source.span(e.span).unwrap(),
                                related: None,
                            });
                        }
                        break (syntax, discards, parser.position(), form_warnings);
                    }
                } else {
                    let position = parser.position();
                    let discards = parser.discarded().to_vec();
                    (
                        crate::SyntaxTree {
                            nodes: parser.into_nodes(),
                            roots: vec![root],
                        },
                        discards,
                        position,
                        Vec::new(),
                    )
                };
            *cursor = next_cursor;
            let Some(root) = syntax.roots.first().copied() else {
                continue;
            };
            // Data readers run as the form is lowered.
            self.build_site(&input.file);
            let mut view = crate::compiler_reader::NamespaceView::new(&self.namespace, &source);
            for (alias, target) in &self.aliases {
                view.aliases
                    .insert(Name::new(None, alias), Name::new(None, target));
            }
            for (local, ns, name) in &self.resolution.refers {
                view.refers
                    .insert(Name::new(None, local), Name::new(Some(ns), name));
            }
            for name in &self.resolution.excludes {
                view.excludes.insert(Name::new(None, name));
            }
            let resolve = |name: &Name| self.resolve_binding(name, &view.refers);
            let form = self.host.lower_form_in_view(
                &source,
                &syntax,
                root,
                &view,
                &discards,
                Some(&resolve),
            )?;
            if let Some(out) = warnings {
                out.extend(reader_warnings.into_iter().map(|warning| AnalysisWarning {
                    kind: warning.kind,
                    message: warning.message,
                    span: warning.span,
                    source_index: 0,
                    file: None,
                    line_column: None,
                    compile_half: false,
                }));
            }
            return Ok(Some(form));
        }
    }
    /// What a syntax quote in a form read in the current namespace qualifies
    /// `name` as through the session's definitions and source macros, looked
    /// up in the indexes rather than gathered from every global for each
    /// form: a declared global or a macro of that qualified name stands for
    /// itself, and an unqualified name is the current namespace's definition
    /// or macro of that name, or what `refers` refers it to when that is a
    /// definition or macro. As a view holding them all would, a macro takes
    /// precedence over a definition, the last macro in name order over
    /// another, and the later definition over an earlier one; `None` leaves
    /// the name to the view's refers and aliases.
    fn resolve_binding(
        &self,
        name: &Name,
        refers: &std::collections::HashMap<Name, Name>,
    ) -> Option<Name> {
        let text = |units: &[u16]| String::from_utf16_lossy(units);
        let macro_key = |name: &Name| {
            let key = format!("{}/{}", text(name.namespace()?), text(name.name()));
            self.host
                .tables
                .javascript_macros
                .contains_key(&key)
                .then_some(key)
        };
        let declared = |name: &Name| {
            let key = (text(name.namespace()?), text(name.name()));
            let id = *self.names.get(&key)?;
            self.globals_at(id).filter(|g| g.declared).map(|_| id.0)
        };
        // A name the forms read ahead define before this one, which is the
        // latest definition of its name.
        let ahead = |name: &Name| {
            name.namespace().map(text).as_deref() == Some(self.namespace.as_str())
                && self.defined_ahead.contains(&text(name.name()))
        };
        if name.namespace().is_some() {
            return (macro_key(name).is_some() || ahead(name) || declared(name).is_some())
                .then(|| name.clone());
        }
        let own = Name::new(Some(&self.namespace), &text(name.name()));
        let referred = refers.get(name);
        let candidates = || std::iter::once(&own).chain(referred);
        if let Some((_, target)) = candidates()
            .filter_map(|target| macro_key(target).map(|key| (key, target)))
            .max_by(|a, b| a.0.cmp(&b.0))
        {
            return Some(target.clone());
        }
        if ahead(&own) {
            return Some(own);
        }
        candidates()
            .filter_map(|target| declared(target).map(|id| (id, target)))
            .max_by_key(|(id, _)| *id)
            .map(|(_, target)| target.clone())
    }
    /// The retained program's globals of each namespace, in ID order.
    pub(crate) fn namespace_globals(&self) -> &crate::emitter::NamespaceGlobals {
        &self.namespace_globals
    }
    /// Whether the retained program has `namespace`.
    pub(crate) fn has_namespace(&self, namespace: &str) -> bool {
        self.program_namespaces.contains_key(namespace)
    }
    /// The retained program's namespaces, by name, with their positions.
    pub(crate) fn namespace_positions(&self) -> &std::collections::HashMap<String, usize> {
        &self.program_namespaces
    }
    /// The namespaces a form was analyzed in or defined in since the last
    /// [`Self::clear_touched`], whose reader context or definitions may
    /// have changed: those of the others have not.
    pub(crate) fn touched(&self) -> &std::collections::HashSet<String> {
        &self.touched
    }
    pub(crate) fn clear_touched(&mut self) {
        self.touched.clear();
    }
    /// Monotonic declaration version for `namespace`, bumped when an existing
    /// `GlobalId` in `namespace` flips `declared`.
    pub(crate) fn declaration_version(&self, namespace: &str) -> u64 {
        self.declaration_versions
            .get(namespace)
            .copied()
            .unwrap_or(0)
    }
    fn bump_declaration_version(&mut self, namespace: &str) {
        let entry = self
            .declaration_versions
            .entry(namespace.to_owned())
            .or_insert(0);
        *entry += 1;
    }
    /// Push a file-load recording frame for `namespace` so every Var defined in
    /// `namespace` during the load (including macro-expanded definitions) is
    /// recorded.
    pub(crate) fn begin_file_load(&mut self, namespace: &str) {
        self.defined_in_load
            .push((namespace.to_owned(), std::collections::HashSet::new()));
    }
    /// Pop the active file-load recording frame and return the Var names
    /// defined in its namespace during the load.
    pub(crate) fn end_file_load(&mut self) -> std::collections::HashSet<String> {
        self.defined_in_load
            .pop()
            .map(|(_, defined)| defined)
            .unwrap_or_default()
    }
    /// Whether a file load recording frame is currently active.
    pub(crate) fn in_file_load(&self) -> bool {
        !self.defined_in_load.is_empty()
    }
    /// Take the `(namespace, name)` pairs defined by the most recent
    /// [`Self::analyze_form`].
    pub(crate) fn take_last_defined(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.last_defined)
    }
    /// Take the `(namespace, name)` source macros defined by the most recent
    /// [`Self::analyze_form`].
    pub(crate) fn take_last_defined_macros(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.last_defined_macros)
    }
    fn insert_namespace_global(&mut self, namespace: &str, id: crate::analyzer::GlobalId) {
        let ids = self
            .namespace_globals
            .entry(namespace.to_owned())
            .or_default();
        let mut list: Vec<crate::analyzer::GlobalId> = ids.iter().copied().collect();
        match list.binary_search_by_key(&id.0, |existing| existing.0) {
            Ok(_) => return,
            Err(at) => list.insert(at, id),
        }
        let mut rebuilt = crate::arena::Arena::new();
        rebuilt.extend(list);
        rebuilt.freeze();
        *ids = rebuilt;
    }
    /// Temporarily un-declare the file-defined Vars `names` of `namespace` in
    /// the retained program, indexes and macro host before reloading
    /// `namespace` from source, returning them for rollback on compile error.
    pub(crate) fn take_namespace_vars(
        &mut self,
        namespace: &str,
        names: &std::collections::HashSet<String>,
    ) -> SavedNamespaceVars {
        if names.is_empty() {
            return SavedNamespaceVars::default();
        }
        let host = self.host.take_namespace_vars(namespace, names);
        let mut vars = Vec::new();
        if let Some(program) = self.program.as_mut() {
            for name in names {
                let Some(&id) = self.names.get(&(namespace.to_owned(), name.clone())) else {
                    continue;
                };
                let Some(global) = program.globals.get_mut(id.0) else {
                    continue;
                };
                if !global.declared {
                    continue;
                }
                let entry = SavedCompilerVar {
                    id,
                    name: name.clone(),
                    declared: global.declared,
                    unbound: global.unbound,
                    type_descriptor: global.type_descriptor,
                    constant: global.constant,
                    define: global.define,
                    boolean_tag: global.boolean_tag,
                    metadata: global.metadata,
                    arity: self.arities.remove(&id),
                    record_fields: self.record_layouts.remove(id),
                    protocol_methods: if program.protocols.contains_key(&id) {
                        program.protocols.remove(&id)
                    } else {
                        None
                    },
                    record_constructor: if program.record_constructors.contains(&id) {
                        program.record_constructors.remove(&id)
                    } else {
                        false
                    },
                };
                global.declared = false;
                global.unbound = true;
                global.type_descriptor = false;
                global.constant = false;
                global.define = false;
                global.boolean_tag = false;
                global.metadata = None;
                vars.push(entry);
            }
            if !vars.is_empty() {
                program.globals.freeze();
                if let Some(ids) = self.namespace_globals.get_mut(namespace) {
                    let mut rebuilt = crate::arena::Arena::new();
                    rebuilt.extend(
                        ids.iter()
                            .copied()
                            .filter(|id| !program.globals[id.0].unbound),
                    );
                    rebuilt.freeze();
                    *ids = rebuilt;
                }
                self.hook_changes = None;
                self.bump_declaration_version(namespace);
                self.touched.insert(namespace.to_owned());
            }
        }
        SavedNamespaceVars { vars, host }
    }
    /// Commit a successful reload: drop the saved snapshot and unbind `deleted`
    /// compile-time roots.
    pub(crate) fn commit_namespace_vars(
        &mut self,
        namespace: &str,
        saved: SavedNamespaceVars,
        deleted: &[String],
    ) {
        self.host
            .commit_namespace_vars(namespace, saved.host, deleted);
    }
    /// Restore Vars previously taken by [`Self::take_namespace_vars`],
    /// discarding any Vars in `discard` that were defined in `namespace` during
    /// a failed reload while leaving any Vars in `keep` (from forms that
    /// already executed at runtime) at their new compiler state.
    pub(crate) fn restore_namespace_vars(
        &mut self,
        namespace: &str,
        saved: SavedNamespaceVars,
        discard: &std::collections::HashSet<String>,
        keep: &std::collections::HashSet<String>,
    ) {
        self.host
            .restore_namespace_vars(namespace, saved.host, discard, keep);
        if saved.vars.is_empty() && discard.is_empty() {
            return;
        }
        if let Some(program) = self.program.as_mut() {
            for name in discard {
                if keep.contains(name) {
                    continue;
                }
                if let Some(&id) = self.names.get(&(namespace.to_owned(), name.clone()))
                    && let Some(global) = program.globals.get_mut(id.0)
                {
                    global.declared = false;
                    global.unbound = true;
                    global.type_descriptor = false;
                    global.constant = false;
                    global.define = false;
                    global.boolean_tag = false;
                    global.metadata = None;
                    self.arities.remove(&id);
                    self.record_layouts.remove(id);
                    if program.protocols.contains_key(&id) {
                        program.protocols.remove(&id);
                    }
                    if program.record_constructors.contains(&id) {
                        program.record_constructors.remove(&id);
                    }
                }
            }
            let mut restored_ids = Vec::with_capacity(saved.vars.len());
            for entry in saved.vars {
                if keep.contains(&entry.name) {
                    continue;
                }
                if let Some(global) = program.globals.get_mut(entry.id.0) {
                    global.declared = entry.declared;
                    global.unbound = entry.unbound;
                    global.type_descriptor = entry.type_descriptor;
                    global.constant = entry.constant;
                    global.define = entry.define;
                    global.boolean_tag = entry.boolean_tag;
                    global.metadata = entry.metadata;
                }
                if let Some(arity) = entry.arity {
                    self.arities.insert(entry.id, arity);
                }
                if let Some(fields) = entry.record_fields {
                    self.record_layouts.insert(entry.id, fields);
                }
                if let Some(methods) = entry.protocol_methods {
                    program.protocols.insert(entry.id, methods);
                }
                if entry.record_constructor {
                    program.record_constructors.insert(entry.id);
                }
                if !entry.unbound {
                    restored_ids.push(entry.id);
                }
            }
            program.globals.freeze();
            let ids = self
                .namespace_globals
                .entry(namespace.to_owned())
                .or_default();
            let mut merged: Vec<crate::analyzer::GlobalId> = ids
                .iter()
                .copied()
                .chain(restored_ids)
                .filter(|id| !program.globals[id.0].unbound)
                .collect();
            merged.sort_unstable_by_key(|id| id.0);
            merged.dedup();
            let mut rebuilt = crate::arena::Arena::new();
            rebuilt.extend(merged);
            rebuilt.freeze();
            *ids = rebuilt;
            self.hook_changes = None;
            self.bump_declaration_version(namespace);
            self.touched.insert(namespace.to_owned());
        }
    }
    fn globals_at(&self, id: crate::analyzer::GlobalId) -> Option<&crate::GlobalBinding> {
        self.program.as_ref()?.globals.get(id.0)
    }
    /// Register ahead the compile-time definitions of `forms`, top-level
    /// definitions of the file loading after the current form, as upstream's
    /// Clojure load of a namespace's file gives its macros every definition
    /// of the file before its first form expands, so a macro can call a
    /// function the file defines after the macro's use (`(declare f)`, a
    /// macro calling `f`, a use, then `(defn f ...)`, as in cuerdas.core).
    /// Their top-level forms are analyzed as one program, as `compile --entry`
    /// analyzes a namespace before completing its units, and the units they
    /// register stay in the compile-time catalog unanalyzed: a unit is
    /// analyzed only if a macro calls its definition, as upstream's Clojure
    /// load and its ClojureScript compile each expand that definition's
    /// macros. The program and its warnings are dropped, and each form still
    /// defines its own when its turn comes.
    pub(crate) fn define_ahead(&mut self, forms: &[Form]) -> Result<(), AnalysisError> {
        if forms.is_empty() {
            return Ok(());
        }
        self.analyze_forms(forms, true).map(|_| ())
    }
    /// The names of the macros `namespace` has defined in the session, sorted.
    pub(crate) fn source_macros(&self, namespace: &str) -> Vec<String> {
        self.host.source_macro_names(namespace)
    }
    /// Refresh the retained program's reader context macro list for `namespace`
    /// from the macro host (for example after a watch recompile removes every
    /// macro of a namespace with no remaining body forms).
    pub(crate) fn sync_reader_macros(&mut self, namespace: &str) {
        let Some(program) = self.program.as_mut() else {
            return;
        };
        let macros = self.host.source_macro_names(namespace);
        if let Some(context) = program.reader_contexts.get(namespace)
            && context.macros != macros
        {
            let mut updated = (**context).clone();
            updated.macros = macros;
            program
                .reader_contexts
                .insert(namespace.to_owned(), crate::shared::Shared::new(updated));
        }
    }
    pub(crate) fn analyze_form(&mut self, form: &Form) -> Result<Program, AnalysisError> {
        let record_macros = self.in_file_load();
        if record_macros {
            self.host.begin_recording_macros();
        }
        let analyzed = self.analyze_forms(std::slice::from_ref(form), false);
        self.last_defined_macros = if record_macros {
            self.host.take_recorded_macros()
        } else {
            Vec::new()
        };
        let program = analyzed?;
        self.extend_retained(program)
    }
    /// Analyze `forms`, top-level forms of one source, in turn as one program
    /// against the retained one, keeping their warnings in [`Self::warnings`],
    /// or `ahead` of their turn ([`Self::define_ahead`]), dropping them.
    fn analyze_forms(&mut self, forms: &[Form], ahead: bool) -> Result<Program, AnalysisError> {
        let source = forms[0].span().source().clone();
        self.build_site(source.name());
        self.host.tables.name_policy = Some(self.policy.clone());
        let mut resolution = self.resolution.clone();
        resolution.source_name = Some(source.name().into());
        let mut dropped = Vec::new();
        let warnings = if ahead {
            &mut dropped
        } else {
            &mut self.warnings
        };
        // Previously entered namespaces remain addressable in an explicit
        // session, through the indexes rather than as requires.
        let empty = crate::arena::Arena::new();
        crate::analyzer::analyze_interactive_forms(
            forms,
            &mut self.host,
            self.program.as_ref(),
            crate::analyzer::InteractiveIndexes {
                names: &self.names,
                namespace_globals: self
                    .namespace_globals
                    .get(&self.namespace)
                    .unwrap_or(&empty),
                namespaces: &self.namespaces,
                arities: &self.arities,
                record_layouts: &self.record_layouts,
                namespace_positions: &self.program_namespaces,
            },
            crate::analyzer::NamespaceAnalysisView {
                namespace: &self.namespace,
                aliases: &self.aliases,
                requires: &self.requires,
                resolution,
            },
            self.options,
            warnings,
            ahead,
            (!ahead).then_some(&mut self.two_file),
        )
    }
    /// Retain the program of a form [`Self::analyze_form`] analyzed.
    fn extend_retained(&mut self, program: Program) -> Result<Program, AnalysisError> {
        let old_exprs = self.program.as_ref().map_or(0, |p| p.exprs.len());
        self.check_policy(&program, old_exprs)?;
        self.last_defined.clear();
        collect_defined_globals(&program, old_exprs, &mut self.last_defined);
        if let Some((target_ns, defined)) = self.defined_in_load.last_mut() {
            for (ns, name) in &self.last_defined {
                if ns == target_ns {
                    defined.insert(name.clone());
                }
            }
        }
        // The arities of the retained expressions from `rescan` on are new.
        let (retained, mut rescan, changed_globals) = match &self.program {
            Some(previous) => {
                let (retained, released, changed, changed_globals) =
                    crate::program_fragment::extend_interactive_snapshot(previous, &program);
                self.released += released;
                let added = previous.globals.len()..retained.globals.len();
                (
                    retained,
                    (!changed).then_some(previous.exprs.len()),
                    Some(changed_globals.into_iter().chain(added)),
                )
            }
            None => (
                crate::program_fragment::interactive_resolution_snapshot(&program),
                None,
                None,
            ),
        };
        let redeclared = match &self.program {
            Some(previous) => retained
                .globals
                .changed_entries(&previous.globals, previous.globals.len())
                .into_iter()
                .filter(|&i| previous.globals[i].unbound && !retained.globals[i].unbound)
                .collect::<Vec<_>>(),
            None => Vec::new(),
        };
        // Compacting once what no metadata reaches is half of the retained
        // expressions keeps the cost of extending linear overall. Skip
        // compaction while a file reload holds saved metadata ExprIds for
        // potential rollback.
        let retained =
            if self.defined_in_load.is_empty() && self.released * 2 > retained.exprs.len() {
                self.released = 0;
                rescan = None;
                crate::program_fragment::interactive_resolution_snapshot(&retained)
            } else {
                retained
            };
        if rescan.is_none() {
            self.record_layouts = Default::default();
        }
        // A hook is a global's metadata: only the globals the form set or
        // replaced the metadata of can have become one or stopped being one,
        // unless expressions changed in place or were renumbered.
        match (rescan, changed_globals, &mut self.hook_changes) {
            (Some(_), Some(globals), Some(changes)) => {
                changes.extend(globals);
                // A session that never asks for its hooks looks at every
                // global again rather than keep more changes than globals.
                if changes.len() > retained.globals.len() {
                    self.hook_changes = None;
                }
            }
            _ => self.hook_changes = None,
        }
        crate::analyzer::update_declared_arities(&program, old_exprs, &mut self.arities);
        self.record_layouts.extend(&retained.exprs);
        self.program = Some(retained);
        self.index_globals();
        if !redeclared.is_empty() {
            let mut changed_namespaces = std::collections::HashSet::new();
            for index in redeclared {
                let id = crate::analyzer::GlobalId(index);
                let namespace = self.program.as_ref().unwrap().globals[index]
                    .namespace
                    .clone();
                self.insert_namespace_global(&namespace, id);
                changed_namespaces.insert(namespace);
            }
            for namespace in changed_namespaces {
                self.bump_declaration_version(&namespace);
                self.touched.insert(namespace);
            }
            self.host.invalidate_reader_declarations();
        }
        self.touched.insert(self.namespace.clone());
        Ok(program)
    }
    pub(crate) fn declare_binding(
        &mut self,
        namespace: &str,
        name: &str,
    ) -> Result<(), AnalysisError> {
        let old = self.namespace.clone();
        self.namespace = namespace.into();
        let source = Source::new("<host-binding>", name);
        let c = crate::compiler_data::DataBuilder;
        let data = c
            .list(&[
                c.symbol(Name::new(None, "declare")),
                c.symbol(Name::new(None, name)),
            ])
            .unwrap();
        let form = Form::from_data(
            data,
            source.span(0..name.len()).unwrap(),
            crate::compiler_data::Origin::SuppliedData,
        );
        let result = self.analyze_form(&form).map(|_| ());
        self.namespace = old;
        if result.is_ok() {
            self.exposed.insert(Name::new(Some(namespace), name));
            if namespace != self.namespace {
                self.set_imports(vec![crate::MacroImport {
                    namespace: namespace.into(),
                    ..Default::default()
                }])
                .map_err(|message| AnalysisError {
                    kind: AnalysisErrorKind::MacroExpansion(message),
                    span: 0..0,
                })?;
            }
        }
        result
    }
    pub(crate) fn macroexpand(&mut self, form: &Form, once: bool) -> Result<Form, String> {
        self.build_site(form.span().source().name());
        let mut form = form.clone();
        for _ in 0..self.host.limits.expansion_depth {
            if !matches!(
                form.data().kind(),
                DatumKind::Collection {
                    kind: crate::CollectionKind::List,
                    ..
                }
            ) {
                return Ok(form);
            }
            let children = form.children();
            let Some(head) = children.first() else {
                return Ok(form);
            };
            let data = head.data();
            let DatumKind::Symbol(name) = data.kind() else {
                return Ok(form);
            };
            let target = if let Some(ns) = name.namespace() {
                format!(
                    "{}/{}",
                    String::from_utf16_lossy(ns),
                    String::from_utf16_lossy(name.name())
                )
            } else {
                String::from_utf16_lossy(name.name())
            };
            self.host.tables.name_policy = Some(self.policy.clone());
            let shadow = self.host.has_source_value(&self.namespace, &target)
                || self.resolution.excludes.contains(&target);
            self.host
                .check_macro_policy(&self.namespace, &target, shadow)?;
            let env = self.host.compiler_environment(
                &self.namespace,
                ExprContext::Value,
                &[],
                &self.aliases,
                &self.requires,
                (1, 1),
            )?;
            let next = if self.host.has_javascript_macro(&self.namespace, &target) {
                let (env, registration) = self.reader_environment(env)?;
                let expanded = self.host.expand_source_javascript(
                    &self.namespace,
                    &target,
                    &form,
                    &env,
                    None,
                )?;
                self.host.register_reader_declarations(registration);
                Some(expanded)
            } else {
                match self.host.macro_name(&self.namespace, &target, shadow) {
                    Some((ns, name)) if ns == "cljs.core" || ns == "clojure.core" => {
                        if let Some(expanded) = self.host.expand_compiler_seed(
                            &form,
                            &Name::new(Some("cljs.core"), &name),
                            None,
                            true,
                        )? {
                            Some(expanded)
                        } else {
                            let (env, registration) = self.reader_environment(env)?;
                            let expanded =
                                self.host.expand_core_javascript(&name, &form, &env, None)?;
                            self.host.register_reader_declarations(registration);
                            Some(expanded)
                        }
                    }
                    _ => None,
                }
            };
            let Some(next) = next else { return Ok(form) };
            form = next;
            if once {
                return Ok(form);
            }
        }
        Err("compiler macro expansion depth limit exceeded".into())
    }
}

/// The symbol an `ns` form declares, with the metadata of its name, its
/// docstring and its attribute map, and its docstring, which macros read in
/// `&env` as `compile --entry` gives them (`prepare_source`); `None` when the form
/// has none of the three.
fn namespace_symbol(form: &Form) -> Result<Option<(Datum, Option<Datum>)>, String> {
    let children = form.children();
    let Some(name) = children.get(1) else {
        return Ok(None);
    };
    let c = crate::compiler_data::DataBuilder;
    let mut offset = 2;
    let doc = children
        .get(offset)
        .filter(|doc| matches!(doc.data().kind(), DatumKind::String(_)));
    if doc.is_some() {
        offset += 1;
    }
    let attributes = children.get(offset).filter(|attributes| {
        matches!(
            attributes.data().kind(),
            DatumKind::Collection {
                kind: crate::CollectionKind::Map,
                ..
            }
        )
    });
    if name.metadata().is_none() && doc.is_none() && attributes.is_none() {
        return Ok(None);
    }
    let mut metadata = match name.metadata() {
        Some(metadata) => metadata.data(),
        None => c.map(&[])?,
    };
    let mut docstring = metadata.get(&c.keyword(Name::new(None, "doc")))?;
    if let Some(doc) = doc {
        docstring = Some(doc.data());
    }
    if let Some(attributes) = attributes {
        for (key, value) in attributes.data().entries()? {
            metadata = c.assoc(&metadata, &key, &value)?;
        }
    }
    Ok(Some((c.with_meta(&name.data(), &metadata)?, docstring)))
}

/// Compiler binding policy. It bounds named capabilities, not arbitrary JavaScript.
#[derive(Clone, Debug, Default)]
pub struct NamePolicy {
    pub allow: Option<std::collections::HashSet<Name>>,
    pub deny: std::collections::HashSet<Name>,
    pub unrestricted: bool,
}
impl NamePolicy {
    fn canonical(name: &Name) -> Name {
        let ns = name.namespace().map(String::from_utf16_lossy);
        let ns = match ns.as_deref() {
            None | Some("clojure.core") => "cljs.core",
            Some(ns) => ns,
        };
        Name::new(Some(ns), &String::from_utf16_lossy(name.name()))
    }
    pub(crate) fn permits(&self, name: &Name, exposed: bool) -> bool {
        let name = Self::canonical(name);
        self.unrestricted
            || (!self.deny.iter().any(|n| Self::canonical(n) == name)
                && (!exposed
                    || self
                        .allow
                        .as_ref()
                        .is_none_or(|allow| allow.iter().any(|n| Self::canonical(n) == name))))
    }
    fn permits_core(&self, core: crate::CoreFnId) -> bool {
        let matches = |name: &Name| {
            let name = Self::canonical(name);
            name.namespace() == Some(Name::new(None, "cljs.core").name())
                && crate::CoreFnId::resolve(&String::from_utf16_lossy(name.name())) == Some(core)
        };
        self.unrestricted
            || (!self.deny.iter().any(matches)
                && self
                    .allow
                    .as_ref()
                    .is_none_or(|allow| allow.iter().any(matches)))
    }
}
impl InteractiveCompiler {
    /// `environment` with the reader context of the session's namespace. The
    /// context registers declarations with the macro session, so only an
    /// expansion the session runs builds one, and records the registration
    /// afterwards.
    fn reader_environment(
        &self,
        environment: crate::compiler_data::Datum,
    ) -> Result<
        (
            crate::compiler_data::Datum,
            Option<crate::macro_host::ReaderRegistration>,
        ),
        String,
    > {
        let empty = crate::arena::Arena::new();
        let globals = self.program.as_ref().map_or(&empty, |p| &p.globals);
        let none = crate::arena::Arena::new();
        let namespace_globals = self.namespace_globals.get(&self.namespace).unwrap_or(&none);
        self.host.reader_environment(
            environment,
            &self.namespace,
            &self.resolution,
            globals,
            globals.len(),
            namespace_globals,
        )
    }
    fn check_policy(&self, program: &Program, start: usize) -> Result<(), AnalysisError> {
        for expression in program.exprs.tail_from(start) {
            let denied = match &expression.kind {
                crate::ExprKind::CoreFn(core) if !self.policy.permits_core(*core) => {
                    Some(format!("cljs.core/{}", core.runtime_name()))
                }
                crate::ExprKind::Global(id) => {
                    let binding = &program.globals[id.0];
                    let name = Name::new(Some(&binding.namespace), &binding.name);
                    (!self.policy.permits(&name, self.exposed.contains(&name)))
                        .then(|| format!("{}/{}", binding.namespace, binding.name))
                }
                crate::ExprKind::JsGlobal(id) => {
                    let global = &program.js_globals[id.0];
                    // Every package lookup reads one host capability, the
                    // registry; the host decides which packages it contains.
                    let name = if global.package().is_some() {
                        crate::analyzer::PACKAGE_REGISTRY.to_owned()
                    } else {
                        global.path.join(".")
                    };
                    (!self.policy.permits(&Name::new(Some("js"), &name), true))
                        .then(|| format!("js/{name}"))
                }
                _ => None,
            };
            if let Some(name) = denied {
                return Err(AnalysisError {
                    kind: AnalysisErrorKind::Unsupported(format!("name policy denies {name}")),
                    span: expression.span.clone(),
                });
            }
        }
        Ok(())
    }
    pub(crate) fn finish_directive(
        &mut self,
        staged: Option<crate::compiler::SessionNamespaceDirective>,
    ) -> Result<(), String> {
        let Some(staged) = staged else {
            return self.validate_imports();
        };
        // Check against freshly loaded declarations before publishing any aliases.
        let previous = std::mem::replace(&mut self.resolution, staged.resolution);
        if let Err(error) = self.validate_imports() {
            self.resolution = previous;
            return Err(error);
        }
        let imported = if staged.replaces {
            self.host
                .replace_interactive_imports(&self.namespace, staged.imports)
        } else {
            self.host
                .set_interactive_imports(&self.namespace, staged.imports)
        };
        if let Err(error) = imported {
            self.resolution = previous;
            return Err(error);
        }
        self.aliases = staged.aliases;
        self.requires = staged.requires;
        self.host
            .set_renames(&self.namespace, self.resolution.refers.clone());
        if staged.replaces {
            self.host
                .set_namespace_imports(&self.namespace, staged.namespace_imports);
            self.host
                .set_namespace_metadata(&self.namespace, staged.symbol);
        } else {
            self.host
                .add_namespace_imports(&self.namespace, staged.namespace_imports);
        }
        Ok(())
    }
    /// Apply a namespace directive and return explicit source-provider requests.
    /// `None` is an executable form; `Some` has the value nil after its loads finish.
    ///
    /// `ns` and `ns*` go through the compiler's namespace analysis, as a
    /// namespace source's header and its top-level `ns*` forms do under
    /// `compile --entry`, and are staged until their loads finish. `ns` enters its
    /// namespace and replaces the namespace's requires; `ns*` adds to them.
    ///
    /// A require of a `goog.*` namespace for which `hosted` says that no
    /// source provides it, given the request the directive would make,
    /// binds a JavaScript host namespace and requests nothing, as
    /// `compile --entry` binds it. A require of a `clojure.X` namespace that `hosted`
    /// says no source provides requests `cljs.X` instead when `hosted` says
    /// a source provides that, or it is bundled and `clojure.X` is not
    /// (`crate::compiler::clojure_fallback`).
    pub(crate) fn directive(
        &mut self,
        form: &Form,
        hosted: &mut dyn FnMut(&crate::source_provider::LoadRequest) -> bool,
    ) -> Result<Option<NamespaceDirective>, crate::EvalDiagnostic> {
        // The requests of `ns` and `ns*`, which name the form's source and
        // do not reload.
        let file: String = form.span().source().name().into();
        let mut probe = |namespace: &str, requesting: &str| {
            hosted(&crate::source_provider::LoadRequest {
                namespace: Name::new(None, namespace),
                requesting_namespace: Name::new(None, requesting),
                requesting_file: Some(file.clone()),
                reload: crate::source_provider::Reload::None,
            })
        };
        let children = form.children();
        let head = match children.first().map(|f| f.data().kind().clone()) {
            Some(DatumKind::Symbol(name))
                if matches!(
                    form.data().kind(),
                    DatumKind::Collection {
                        kind: crate::CollectionKind::List,
                        ..
                    }
                ) =>
            {
                Some(name)
            }
            _ => None,
        };
        let located = |error: crate::compiler::NamespaceCompileError| crate::EvalDiagnostic {
            message: error.message,
            location: error
                .span
                .and_then(|bytes| form.span().source().span(bytes))
                .or_else(|| Some(form.span())),
            data: None,
        };
        let mut staged = if head == Some(Name::new(None, "ns")) {
            let (namespace, mut staged) = crate::compiler::session_ns(
                form,
                &self.namespace,
                self.options.warning_mode,
                &mut probe,
            )
            .map_err(located)?;
            staged.symbol = namespace_symbol(form).map_err(|message| crate::EvalDiagnostic {
                message,
                location: Some(form.span()),
                data: None,
            })?;
            self.set_namespace(&namespace);
            staged
        } else if head.as_ref().is_some_and(|name| {
            [None, Some("cljs.core"), Some("clojure.core")]
                .into_iter()
                .any(|namespace| *name == Name::new(namespace, "ns*"))
        }) {
            crate::compiler::session_nsstar(
                form,
                &self.namespace,
                &self.aliases,
                &self.requires,
                &self.resolution,
                self.options.warning_mode,
                &mut probe,
            )
            .map_err(located)?
        } else {
            return self
                .directive_inner(form, hosted)
                .map_err(|message| crate::EvalDiagnostic {
                    message,
                    location: Some(form.span()),
                    data: None,
                });
        };
        self.warnings.append(&mut staged.warnings);
        let requests = staged
            .imports
            .iter()
            .map(|import| crate::source_provider::LoadRequest {
                namespace: Name::new(None, &import.namespace),
                requesting_namespace: Name::new(None, &self.namespace),
                requesting_file: Some(form.span().source().name().into()),
                reload: crate::source_provider::Reload::None,
            })
            .collect();
        Ok(Some((requests, Some(staged))))
    }
    /// The other directives: `in-ns` and `require`.
    fn directive_inner(
        &mut self,
        form: &Form,
        hosted: &mut dyn FnMut(&crate::source_provider::LoadRequest) -> bool,
    ) -> Result<Option<NamespaceDirective>, String> {
        use crate::source_provider::{LoadRequest, Reload};
        fn text(form: &Form) -> Option<String> {
            match form.data().kind() {
                DatumKind::Symbol(n) | DatumKind::Keyword(n) => Some(match n.namespace() {
                    Some(ns) => format!(
                        "{}/{}",
                        String::from_utf16_lossy(ns),
                        String::from_utf16_lossy(n.name())
                    ),
                    None => String::from_utf16_lossy(n.name()),
                }),
                _ => None,
            }
        }
        fn unquote(form: &Form) -> Form {
            let children = form.children();
            if children.len() == 2 && text(&children[0]).as_deref() == Some("quote") {
                children[1].clone()
            } else {
                form.clone()
            }
        }
        if !matches!(
            form.data().kind(),
            DatumKind::Collection {
                kind: crate::CollectionKind::List,
                ..
            }
        ) {
            return Ok(None);
        }
        let children = form.children();
        let Some(head) = children.first().and_then(text) else {
            return Ok(None);
        };
        if !matches!(
            head.as_str(),
            "in-ns" | "require" | "cljs.core/require" | "clojure.core/require"
        ) {
            return Ok(None);
        }
        if head == "in-ns" {
            let name = children
                .get(1)
                .map(unquote)
                .as_ref()
                .and_then(text)
                .ok_or("in-ns requires a quoted namespace symbol")?;
            self.set_namespace(&name);
            return Ok(Some((vec![], None)));
        }
        let mut imports = Vec::new();
        let mut requests = Vec::new();
        // The flags `:reload` and `:reload-all`, anywhere among the
        // arguments, apply to every library; the libspec options `:reload
        // true` and `:reload-all true` to their own.
        let mut reload = Reload::None;
        for spec in children.into_iter().skip(1).map(|f| unquote(&f)) {
            if matches!(spec.data().kind(), DatumKind::Keyword(_)) {
                match text(&spec).as_deref() {
                    Some("reload") => reload = reload.max(Reload::Namespace),
                    Some("reload-all") => reload = Reload::All,
                    _ => return Err("unsupported require flag".into()),
                }
                continue;
            }
            let parts = spec.children();
            let library = parts.first().unwrap_or(&spec);
            if let DatumKind::String(name) = library.data().kind() {
                self.require_package(&spec, name, &parts)?;
                continue;
            }
            let ns = if parts.is_empty() {
                text(&spec)
            } else {
                parts.first().and_then(text)
            }
            .ok_or("require expects a namespace symbol, a package string or libspec vector")?;
            let mut import = crate::MacroImport {
                namespace: ns.clone(),
                ..Default::default()
            };
            let mut own = Reload::None;
            let mut i = 1;
            while i < parts.len() {
                let key = text(&parts[i]).ok_or("libspec option must be a keyword")?;
                let value = parts.get(i + 1).ok_or("libspec option requires a value")?;
                match key.as_str() {
                    "as" => import.alias = Some(text(value).ok_or(":as requires a symbol")?),
                    "refer" => {
                        import.refers = value
                            .children()
                            .iter()
                            .map(|f| text(f).ok_or(":refer requires symbols"))
                            .collect::<Result<_, _>>()?
                    }
                    "reload" | "reload-all" => {
                        let DatumKind::Boolean(on) = *value.data().kind() else {
                            return Err(format!(":{key} requires true or false"));
                        };
                        if on {
                            own = own.max(if key == "reload" {
                                Reload::Namespace
                            } else {
                                Reload::All
                            });
                        }
                    }
                    "refer-macros" | "include-macros" => {
                        return Err("macros use ordinary :require and :refer".into());
                    }
                    _ => return Err(format!("unsupported libspec option :{key}")),
                }
                i += 2;
            }
            requests.push(LoadRequest {
                namespace: Name::new(None, &ns),
                requesting_namespace: Name::new(None, &self.namespace),
                requesting_file: Some(form.span().source().name().into()),
                reload: own,
            });
            imports.push(import);
        }
        for request in &mut requests {
            request.reload = request.reload.max(reload);
        }
        // A `goog.*` library no source provides, asked with the request a
        // load would make, binds a host namespace instead.
        let mut index = 0;
        while index < requests.len() {
            let name = String::from_utf16_lossy(requests[index].namespace.name());
            if name.starts_with("goog.") && hosted(&requests[index]) {
                requests.remove(index);
                self.bind_host_namespace(imports.remove(index));
            } else {
                index += 1;
            }
        }
        // A `clojure.X` library no source provides loads `cljs.X`, which
        // both qualifiers name, as in an `ns` form.
        for (request, import) in requests.iter_mut().zip(&mut imports) {
            let mut probe = |namespace: &str| {
                !hosted(&LoadRequest {
                    namespace: Name::new(None, namespace),
                    ..request.clone()
                })
            };
            if let Some(rewritten) =
                crate::compiler::clojure_fallback(&import.namespace, &mut probe)
            {
                self.set_alias(&import.namespace, &rewritten);
                request.namespace = Name::new(None, &rewritten);
                import.namespace = rewritten;
            } else if let Some(suffix) = import.namespace.strip_prefix("clojure.") {
                // A source that appeared since an earlier fallback wins.
                let rewritten = format!("cljs.{suffix}");
                self.aliases
                    .retain(|pair| *pair != (import.namespace.clone(), rewritten.clone()));
            }
        }
        self.set_imports(imports)?;
        Ok(Some((requests, None)))
    }
    /// Bind `import`, a `require` of a `goog.*` namespace that no source
    /// provides, as a JavaScript host namespace, as an `ns` form binds one
    /// (`NamespaceSource::bind_host_namespace` in `compile --entry`): `goog`, the
    /// namespace, its alias and its refers name host paths. As with the
    /// other interactive bindings, a later binding of the same name wins.
    fn bind_host_namespace(&mut self, import: crate::MacroImport) {
        use crate::analyzer::JsRefer;
        let namespace = import.namespace;
        let mut bindings = vec![
            ("goog".to_owned(), "goog".to_owned()),
            (namespace.clone(), namespace.clone()),
        ];
        bindings.extend(import.alias.map(|alias| (alias, namespace.clone())));
        bindings.extend(
            import
                .refers
                .into_iter()
                .map(|name| (name.clone(), format!("{namespace}.{name}"))),
        );
        for (local, path) in bindings {
            self.aliases.retain(|(alias, _)| *alias != local);
            self.resolution.js_refers.retain(|(name, _)| *name != local);
            self.resolution
                .js_refers
                .push((local, JsRefer::Global(path)));
        }
    }
    /// Bind `["package" :as a :refer [x] :rename {x y} :default d]` to registry
    /// lookups. The host supplies packages, so nothing is loaded. As with
    /// interactive namespace aliases, a later binding of the same name wins.
    fn require_package(&mut self, spec: &Form, name: &[u16], parts: &[Form]) -> Result<(), String> {
        use crate::analyzer::JsRefer;
        let package = String::from_utf16(name)
            .ok()
            .filter(|name| {
                !name.is_empty() && !name.chars().any(|c| c.is_whitespace() || c.is_control())
            })
            .ok_or("JavaScript package name must be a nonempty string without whitespace")?;
        let simple = |form: &Form| match form.data().kind() {
            DatumKind::Symbol(name) if name.namespace().is_none() => {
                let name = String::from_utf16_lossy(name.name());
                (!name.contains('.')).then_some(name)
            }
            _ => None,
        };
        let keyword = |form: &Form| match form.data().kind() {
            DatumKind::Keyword(name) if name.namespace().is_none() => {
                Some(String::from_utf16_lossy(name.name()))
            }
            _ => None,
        };
        let mut bindings = Vec::new();
        let mut refers = Vec::new();
        let mut renames = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for pair in parts.get(1..).unwrap_or_default().chunks(2) {
            let key = keyword(&pair[0]).ok_or("libspec option must be a keyword")?;
            let value = pair.get(1).ok_or("libspec option requires a value")?;
            if !seen.insert(key.clone()) {
                return Err(format!("duplicate libspec option :{key}"));
            }
            match key.as_str() {
                "as" => bindings.push((
                    simple(value).ok_or(":as requires a simple symbol")?,
                    JsRefer::Package(package.clone(), None),
                )),
                "default" => bindings.push((
                    simple(value).ok_or(":default requires a simple symbol")?,
                    JsRefer::Package(package.clone(), Some("default".into())),
                )),
                "refer" => {
                    refers = value
                        .children()
                        .iter()
                        .map(|f| simple(f).ok_or(":refer requires simple symbols"))
                        .collect::<Result<_, _>>()?;
                }
                "rename" => {
                    renames = value
                        .children()
                        .chunks(2)
                        .map(|p| match (simple(&p[0]), p.get(1).and_then(simple)) {
                            (Some(from), Some(to)) => Ok((from, to)),
                            _ => Err(":rename requires a map of simple symbols"),
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                }
                _ => return Err(format!("unsupported libspec option :{key}")),
            }
        }
        if let Some((original, _)) = renames.iter().find(|(from, _)| !refers.contains(from)) {
            return Err(format!(":rename symbol {original} is not referred"));
        }
        for original in refers {
            let local = renames
                .iter()
                .find(|(from, _)| *from == original)
                .map_or_else(|| original.clone(), |(_, to)| to.clone());
            let member = crate::analyzer::munge_js_member(&original);
            bindings.push((local, JsRefer::Package(package.clone(), Some(member))));
        }
        // A top-level require in a watched file also contributes to its
        // package entry, just like the corresponding ns clause.
        let declaration = crate::analyzer::PackageRequire {
            name: package.clone(),
            side_effect: bindings.is_empty(),
        };
        if !self.resolution.packages.contains(&declaration) {
            self.resolution.packages.push(declaration);
        }
        if bindings.is_empty() {
            self.warnings.push(AnalysisWarning {
                kind: "package-require-no-effect",
                message: format!(
                    "requiring JavaScript package \"{package}\" without :as, :refer or :default has no effect; the host loads packages"
                ),
                span: spec.span().bytes(),
                source_index: 0,
                file: None,
                line_column: None,
                compile_half: false,
            });
        }
        for (local, target) in bindings {
            self.aliases.retain(|(alias, _)| *alias != local);
            self.resolution.js_refers.retain(|(name, _)| *name != local);
            self.resolution.js_refers.push((local, target));
        }
        Ok(())
    }
}

#[cfg(all(test, light_native))]
mod tests {
    use super::*;
    fn run(
        compiler: &mut InteractiveCompiler,
        engine: &crate::evaluator::Evaluator,
        source: &str,
    ) -> String {
        let input = SourceInput::new("test.cljs", source);
        let mut cursor = 0;
        let mut result = "nil".to_owned();
        while let Some(form) = compiler.next_form(&input, &mut cursor).unwrap() {
            if let Some((_, staged)) = compiler.directive(&form, &mut |_| false).unwrap() {
                compiler.finish_directive(staged).unwrap();
                continue;
            }
            let p = compiler.analyze_form(&form).unwrap();
            let id = engine
                .evaluate_unit(&crate::emitter::emit_interactive_unit(&p))
                .unwrap();
            result = engine.print(id).unwrap();
            engine.release(id).unwrap();
        }
        result
    }
    #[test]
    fn incremental_roots_closures_and_macros_have_separate_heaps() {
        let mut compiler = InteractiveCompiler::new();
        let engine = crate::evaluator::Evaluator::new(Default::default()).unwrap();
        run(
            &mut compiler,
            &engine,
            "(def hits (atom 0)) (defn next-id [] (swap! hits inc))",
        );
        assert_eq!(run(&mut compiler, &engine, "(next-id)"), "1");
        run(&mut compiler, &engine, "(defmacro id [] (next-id))");
        assert_eq!(run(&mut compiler, &engine, "[(id) (id) @hits]"), "[1 2 1]");
        assert_eq!(
            run(
                &mut compiler,
                &engine,
                "(def n 1) (defn f [] n) (def n 3) (f)"
            ),
            "3"
        );
    }
    #[test]
    fn failed_macro_call_preserves_interactive_compiler() {
        let mut compiler = InteractiveCompiler::new();
        let engine = crate::evaluator::Evaluator::new(Default::default()).unwrap();
        run(
            &mut compiler,
            &engine,
            "(defmacro bad [] (throw (js/Error. \"broken\"))) (defmacro good [] 42)",
        );
        let form = compiler
            .read_forms(&SourceInput::new("bad.cljs", "(bad)"))
            .unwrap()
            .remove(0);
        assert!(compiler.analyze_form(&form).is_err());
        assert_eq!(run(&mut compiler, &engine, "(good)"), "42");
    }
    #[test]
    fn incremental_catalog_does_not_duplicate_literal_or_local_arenas() {
        let mut compiler = InteractiveCompiler::new();
        let engine = crate::evaluator::Evaluator::new(Default::default()).unwrap();
        for i in 0..16 {
            run(
                &mut compiler,
                &engine,
                &format!("(defn f{i} [x] (+ x {i}))"),
            );
        }
        let program = compiler.program.as_ref().unwrap();
        assert!(program.strings.len() < 2000, "{}", program.strings.len());
        assert!(program.locals.is_empty());
        assert_eq!(run(&mut compiler, &engine, "(f15 1)"), "16");
    }
    #[test]
    fn retained_program_extends_and_compacts_replaced_metadata() {
        let mut compiler = InteractiveCompiler::new();
        let engine = crate::evaluator::Evaluator::new(Default::default()).unwrap();
        run(&mut compiler, &engine, "(def ^{:doc \"first\"} x 0)");
        let mut compacted = false;
        for i in 0..64 {
            // Each redefinition replaces `x`'s metadata, which the retained
            // program keeps until a compaction drops it, once it is half of
            // the retained expressions.
            let source = format!(
                "(def ^{{:doc \"doc {i}\" :tags [:a :b {i} {i} {i}]}} x {i}) (defn f{i} [] {i})"
            );
            let before = compiler.program.as_ref().unwrap().exprs.len();
            run(&mut compiler, &engine, &source);
            assert_eq!(
                run(&mut compiler, &engine, "[(:doc (meta #'x)) x]"),
                format!("[\"doc {i}\" {i}]")
            );
            let program = compiler.program.as_ref().unwrap();
            compacted |= program.exprs.len() < before;
            let live = crate::program_fragment::interactive_resolution_snapshot(program);
            assert!(program.exprs.len() <= 2 * live.exprs.len() + 2);
        }
        assert!(compacted);
        let program = compiler.program.as_ref().unwrap();
        assert!(program.locals.is_empty());
        assert_eq!(run(&mut compiler, &engine, "(f63)"), "63");
    }
    #[test]
    fn a_form_scans_only_new_expressions_for_record_layouts() {
        let mut compiler = InteractiveCompiler::new();
        let engine = crate::evaluator::Evaluator::new(Default::default()).unwrap();
        run(&mut compiler, &engine, "(defrecord R [a b])");
        for i in 0..64 {
            run(
                &mut compiler,
                &engine,
                &format!("(defn f{i} [x] [x (R. x {i})])"),
            );
        }
        let retained = compiler.program.as_ref().unwrap().exprs.len();
        crate::analyzer::RECORD_LAYOUT_SCANS.with(|scans| scans.set(0));
        // A later form's constructor call still finds the record's fields
        // from the retained program's layouts.
        assert_eq!(run(&mut compiler, &engine, "(:b (R. 1 2))"), "2");
        assert_eq!(run(&mut compiler, &engine, "(:a (->R 3 4))"), "3");
        let scanned = crate::analyzer::RECORD_LAYOUT_SCANS.with(|scans| scans.get());
        // Before, each form's analysis scanned every retained expression.
        assert!(
            scanned < retained / 4,
            "scanned {scanned} of {retained} retained expressions"
        );
    }
    #[test]
    fn namespaces_entered_before_the_first_form_are_addressable() {
        let mut compiler = InteractiveCompiler::new();
        let engine = crate::evaluator::Evaluator::new(Default::default()).unwrap();
        run(&mut compiler, &engine, "(ns other) (ns app)");
        let form = compiler
            .read_forms(&SourceInput::new("first.cljs", "other/x"))
            .unwrap()
            .remove(0);
        // `other` is the session's, so `other/x` is a missing Var of it, not
        // an unknown namespace.
        let error = compiler.analyze_form(&form).unwrap_err().to_string();
        assert!(!error.contains("unknown namespace"), "{error}");
    }
    #[test]
    fn syntax_quotes_qualify_through_the_session_indexes() {
        let mut compiler = InteractiveCompiler::new();
        let engine = crate::evaluator::Evaluator::new(Default::default()).unwrap();
        assert_eq!(
            run(
                &mut compiler,
                &engine,
                "(ns lib) (def x 10) (defmacro mx [] 20) (ns other) (def z 1) \
                 (ns app (:require [lib :refer [x mx]])) (def own 3) \
                 [`x `mx `own `lib/x `y other/z]"
            ),
            "[lib/x lib/mx app/own lib/x app/y 1]"
        );
    }
    #[test]
    fn namespace_reader_and_policy_are_incremental() {
        let mut compiler = InteractiveCompiler::new();
        let engine = crate::evaluator::Evaluator::new(Default::default()).unwrap();
        assert_eq!(
            run(
                &mut compiler,
                &engine,
                "(ns other) (def n 5) (ns app (:require [other :as o])) o/n"
            ),
            "5"
        );
        compiler.policy.deny.insert(Name::new(None, "+"));
        let form = compiler
            .read_forms(&SourceInput::new("policy.cljs", "(+ 1 2)"))
            .unwrap()
            .remove(0);
        assert!(
            compiler
                .analyze_form(&form)
                .unwrap_err()
                .to_string()
                .contains("policy")
        );
    }
}
