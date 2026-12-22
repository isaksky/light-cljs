//! The session compiler as an action producer (docs/dev-workflow.md,
//! "Actions"): a [`DevSession`] owns the incremental compiler of a session,
//! its macro host and the namespaces it has loaded, and no application heap.
//! Compiling a form or a source yields [`Action`]s, which a runtime
//! interprets: [`crate::EvalSession`] over its V8 isolate, or a client that
//! sends the units to a browser tab or a Node process.
//!
//! The compiler works one top-level form at a time and hands each action to
//! an interpreter as soon as it has one, the way the session has always
//! evaluated: a `require` compiles a loaded namespace's form, runs it, then
//! reads and compiles the next. An interpreter in the same process, as the
//! session's heap is, therefore stops the compilation at the first unit that
//! fails, and a definition compiled after it never exists. The methods of
//! [`DevSession`] collect the actions instead, for a runtime elsewhere: the
//! compiler never waits on such a runtime.
use crate::analyzer::{LAZY_NAMESPACE, RuntimeReaderNamespace};
use crate::compiler_data::{DatumKind, Form, Name, SourceSpan};
use crate::eval_compiler::InteractiveCompiler;
use crate::eval_session::{EvalDiagnostic, EvalOptions};
use crate::evaluator::{EvalError, EvaluatorOptions, ExecutionControl};
use crate::source_map::{SourceFile, SourceMapping, json_string};
use crate::source_provider::{LoadRequest, Reload, SourceInput, SourceProvider};
use std::{
    cell::{Cell, Ref, RefCell, RefMut},
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    rc::Rc,
};

/// One compiled top-level form: an interactive unit, the JavaScript function
/// expression `(__lightInteractiveRuntime) => ...` of the runtime whose
/// definitions live in the application registry,
/// `globalThis.__lightApplicationRoots$LKEY["ns/name"]` (docs/evaluation.md),
/// whose key placeholder a page's writer replaces with its build's key.
#[derive(Clone, Debug)]
pub struct Unit {
    /// The namespace the form was compiled in.
    pub namespace: String,
    /// The unit's JavaScript.
    pub js: String,
    /// The unit's source map, when the compiler made one.
    pub source_map: Option<String>,
    /// The form, at which an error the unit throws is located.
    pub location: SourceSpan,
    /// The table of `source_map`, whose source 0 is the form's source, for
    /// a writer that puts units together ([`crate::dev_build::namespace_unit`]).
    pub(crate) mapping: Option<SourceMapping>,
}

impl Unit {
    /// Apply `unit_key` to this unit's JavaScript (stripping the default
    /// `//# sourceURL=` trailer) and return the keyed JS alongside a remapped
    /// source map JSON embedding `sourcesContent` for virtual/inline files.
    pub fn apply_key_with_source_map(
        &self,
        unit_key: &crate::runtime_key::RuntimeKey,
    ) -> (String, Option<String>) {
        let trailer = format!(
            "\n//# sourceURL={}\n",
            crate::dev_build::unit_file(&self.namespace)
        );
        let raw_js = self.js.strip_suffix(&trailer).unwrap_or(&self.js);
        match &self.mapping {
            Some(mapping) => {
                let mut mapping = mapping.clone();
                let js = unit_key.apply_mapped(raw_js, &mut mapping);
                let source = self.location.source();
                let map_json = mapping.to_json(
                    None,
                    &[SourceFile {
                        url: source.name(),
                        text: source.text(),
                    }],
                    true,
                );
                (js, Some(map_json))
            }
            None => (unit_key.apply(raw_js), None),
        }
    }
}

/// What a runtime does with the result of compiling one input, in order.
#[derive(Clone, Debug)]
pub enum Action {
    /// Evaluate this unit for its value: a REPL form.
    Invoke(Unit),
    /// Run these units in order: the forms of a namespace a `require` loads,
    /// with those of the namespaces it loads first, or of a loaded file.
    Load(Vec<Unit>),
    /// The current namespace is now this one: an `ns` or `in-ns`, a
    /// `require` (which stays in its namespace), the namespace a load enters,
    /// or the one it returns to.
    Namespace(String),
    /// Analysis warnings for the input, located.
    Warnings(Vec<EvalDiagnostic>),
    /// The input did not compile; nothing was emitted for the failing form or
    /// after it. Always the last action.
    Error(EvalDiagnostic),
}

/// A runtime that applies actions as the compiler produces them.
pub(crate) trait Interpreter {
    /// A top-level form begins (each form of a top-level `do` that holds an
    /// `ns*` form is its own).
    fn begin_form(&mut self) -> Result<(), EvalDiagnostic> {
        Ok(())
    }
    /// Apply `action`; an error stops the compilation.
    fn apply(&mut self, action: Action) -> Result<(), EvalDiagnostic>;
    /// Enter a nested namespace load whose actions commit independently of an
    /// enclosing buffered reload.
    fn enter_nested_load(&mut self) {}
    /// Leave a nested namespace load entered with [`Self::enter_nested_load`].
    fn exit_nested_load(&mut self) {}
    /// Record the `(namespace, name)` Vars and source macros defined by the
    /// unit about to be passed to [`Self::apply`].
    fn record_defined(&mut self, _names: &[(String, String)], _macros: &[(String, String)]) {}
}

enum BufferedAction {
    Other(Action),
    Load {
        units: Vec<Unit>,
        defined: Vec<String>,
        defined_macros: Vec<String>,
    },
}

/// Buffers the actions of one namespace while it is being reloaded so a
/// mid-file compile error delivers no partial units to the runtime, and a
/// mid-file runtime error reports exactly which Vars and macros executed.
/// Nested namespace loads pass straight through to `inner` because they
/// commit independently.
struct ReloadBuffer<'a> {
    inner: &'a mut dyn Interpreter,
    namespace: String,
    nested_depth: usize,
    pending_defined: Vec<String>,
    pending_macros: Vec<String>,
    buffered: Vec<BufferedAction>,
}

impl<'a> ReloadBuffer<'a> {
    fn new(inner: &'a mut dyn Interpreter, namespace: &str) -> Self {
        Self {
            inner,
            namespace: namespace.to_owned(),
            nested_depth: 0,
            pending_defined: Vec::new(),
            pending_macros: Vec::new(),
            buffered: Vec::new(),
        }
    }
    fn into_actions(self) -> Vec<BufferedAction> {
        self.buffered
    }
}

impl Interpreter for ReloadBuffer<'_> {
    fn begin_form(&mut self) -> Result<(), EvalDiagnostic> {
        if self.nested_depth > 0 {
            self.inner.begin_form()
        } else {
            Ok(())
        }
    }
    fn enter_nested_load(&mut self) {
        self.nested_depth += 1;
    }
    fn exit_nested_load(&mut self) {
        debug_assert!(self.nested_depth > 0);
        self.nested_depth -= 1;
    }
    fn record_defined(&mut self, names: &[(String, String)], macros: &[(String, String)]) {
        if self.nested_depth == 0 {
            self.pending_defined.extend(
                names
                    .iter()
                    .filter(|(ns, _)| ns == &self.namespace)
                    .map(|(_, name)| name.clone()),
            );
            self.pending_macros.extend(
                macros
                    .iter()
                    .filter(|(ns, _)| ns == &self.namespace)
                    .map(|(_, name)| name.clone()),
            );
        } else {
            self.inner.record_defined(names, macros);
        }
    }
    fn apply(&mut self, action: Action) -> Result<(), EvalDiagnostic> {
        if self.nested_depth > 0 {
            return self.inner.apply(action);
        }
        match action {
            Action::Error(_) => self.inner.apply(action),
            Action::Load(units) => {
                self.buffered.push(BufferedAction::Load {
                    units,
                    defined: std::mem::take(&mut self.pending_defined),
                    defined_macros: std::mem::take(&mut self.pending_macros),
                });
                Ok(())
            }
            other => {
                self.buffered.push(BufferedAction::Other(other));
                Ok(())
            }
        }
    }
}

/// The interpreter of the collecting methods: keeps every action, merging
/// consecutive `Load`s.
#[derive(Default)]
struct Collect(Vec<Action>);
impl Interpreter for Collect {
    fn apply(&mut self, action: Action) -> Result<(), EvalDiagnostic> {
        match (self.0.last_mut(), action) {
            (Some(Action::Load(units)), Action::Load(more)) => units.extend(more),
            (_, action) => self.0.push(action),
        }
        Ok(())
    }
}

/// How the units of the forms are delivered: a REPL form's value is wanted
/// (`Invoke`), a loaded form's is not (`Load`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Repl,
    Load,
}

/// A file the session is loading ([`DevSession::run_source`]).
struct LoadingFile {
    source: SourceInput,
    /// Forms of the file read ahead of their turn ([`DevSession::forms_ahead`]),
    /// each with where the next form starts. The load takes them in turn
    /// instead of reading them again, so each data reader of the file runs
    /// once per occurrence.
    read: VecDeque<(Form, usize, Vec<crate::analyzer::AnalysisWarning>)>,
    /// Where the forms not read yet start.
    cursor: usize,
    /// Whether reading ahead stopped, at a directive, which may change how
    /// the rest reads, or at a form that cannot be read yet, whose error
    /// comes in its turn.
    stopped: bool,
    /// The names the file has declared and not defined yet.
    declared: HashSet<String>,
    /// Whether the file's definitions were registered ahead before a form
    /// that uses a macro of its namespace ([`DevSession::analyze_loaded`]).
    defined_ahead: bool,
}

/// The `light.lazy/loadable` references the session has analyzed but not
/// acted on: the namespaces to load, each with the site that named it first,
/// and the Var targets to check once they are loaded, with their sites.
#[derive(Default)]
struct LazyQueue {
    loads: VecDeque<(String, SourceSpan)>,
    checks: Vec<(String, String, SourceSpan)>,
}

/// The incremental compiler of a session without its heap: reads, compiles
/// and loads as `EvalSession` does, and returns the actions for a runtime to
/// apply. It keeps the namespaces it has loaded: a `require` of one loads
/// nothing unless it says `:reload` or `:reload-all`.
pub struct DevSession {
    compiler: RefCell<InteractiveCompiler>,
    source_provider: Option<Rc<dyn SourceProvider>>,
    max_source_bytes: usize,
    /// What the compiler and its macro heap poll: the control of the heap
    /// that interprets the actions in process, or the session's own.
    control: ExecutionControl,
    /// The evaluator limits for each operation when the session owns its
    /// control.
    operation: Option<EvaluatorOptions>,
    loaded: RefCell<HashSet<String>>,
    loading: RefCell<Vec<String>>,
    lazy: RefCell<LazyQueue>,
    /// While a `:reload-all` request loads, the namespaces it has loaded:
    /// it loads each namespace it reaches once, loaded before or not.
    reload_all: RefCell<Option<HashSet<String>>>,
    /// Each namespace as the last unit handed to an interpreter that
    /// registered it registered it with the runtime: what a runtime that ran
    /// the units in order knows of it ([`Registration`]).
    registered: RefCell<HashMap<String, Registration>>,
    /// Whether units register what changed ([`Self::changed_registrations`]),
    /// as they do except in [`Self::load_namespace_file`].
    registering: Cell<bool>,
    /// The file loading, if any, which [`Self::analyze_loaded`] reads ahead.
    ahead: RefCell<Option<LoadingFile>>,
    /// Var names defined by the source file(s) of each loaded namespace (never
    /// REPL-only Vars or host-declared bindings).
    file_vars: RefCell<HashMap<String, HashSet<String>>>,
    /// File-defined Var names removed from each namespace on reload and not
    /// currently defined (by file or REPL), emitted as runtime unbinds.
    unbound_vars: RefCell<HashMap<String, BTreeSet<String>>>,
    /// The key of the dev build whose page runs the session's units
    /// ([`Self::page_key`]).
    page_key: RefCell<crate::runtime_key::RuntimeKey>,
    /// When true, a top-level `ns` directive tracks its namespace and file-defined
    /// Vars provisionally and commits them to `loaded` and `file_vars` once that
    /// namespace section succeeds (either at a subsequent `ns` form or at the end
    /// of a successful `run_source`), so inline `<script>` definitions can be
    /// required or reloaded cleanly without leaking failed scripts into `loaded`.
    mark_ns_loaded: Cell<bool>,
    /// Active provisional inline `(namespace, defined_vars)` for `mark_ns_loaded`.
    provisional_ns: RefCell<Option<(String, HashSet<String>)>>,
}

/// The build [`DevSession::compile_entry`] starts a session from.
pub struct EntryStart<'a> {
    pub module: &'a crate::module::Module,
    /// The entry namespace.
    pub entry: &'a str,
    /// The source roots, as `--source-paths` names them.
    pub roots: &'a [std::path::PathBuf],
    /// The persistent cache (`--cache-dir`), if any.
    pub cache: Option<&'a crate::compile_cache::CacheOptions>,
    /// `--stats`.
    pub stats: Option<&'a mut crate::compile_stats::CompileStats>,
    /// Receives the build's dependency manifest.
    pub manifest: Option<&'a mut crate::dependency_manifest::DependencyManifest>,
}

/// What a unit registers of a namespace with the runtime: its reader
/// context (aliases, refers, excludes and macros), its definitions count, and
/// its declaration version (bumped when an existing GlobalId flips `declared`).
type Registration = (Option<RuntimeReaderNamespace>, usize, u64);

/// The namespaces a unit registers, each with what it registers of it and,
/// when the runtime has its reader context as it is and only some of its
/// definitions, the number the runtime has: the unit registers only the
/// definitions after those, so that a `def`'s unit does not grow with the
/// session (light-cljs-366).
type Registrations = Vec<(String, Registration, Option<usize>)>;

struct AnalyzedForm {
    unit: Unit,
    program: crate::Program,
    registration: Registrations,
    defined: Vec<(String, String)>,
    defined_macros: Vec<(String, String)>,
}

impl DevSession {
    /// A session compiler configured by the compiler fields of `options`:
    /// `namespace`, `aliases`, `compiler`, `engine` (for the macro heap),
    /// `data_readers`, `default_data_reader`, `source_provider`,
    /// `max_source_bytes`, `assertions`, `policy`, `configuration` and
    /// `opaque_packages`. The other fields
    /// configure a heap. Each call of [`Self::form`], [`Self::source`],
    /// [`Self::load_file`] or [`Self::read_forms`] starts the deadline of `engine` anew,
    /// where an embedder set one. Exhausting it, or cancelling [`Self::control`], leaves
    /// the session terminal, as an `EvalSession`.
    /// The V8 macro heap requires a memory limit of at least 16 MiB.
    ///
    /// Analysis is in warning mode, as dev compilation's is
    /// (docs/dev-workflow.md, "Dev-mode contract"), whatever
    /// `options.warning_mode` says, which is an `EvalSession`'s setting;
    /// [`Self::set_warning_mode`] changes it.
    pub fn new(options: &EvalOptions) -> Result<Self, EvalDiagnostic> {
        let session = Self::with_control(options, None)?;
        session.set_warning_mode(true);
        Ok(session)
    }
    /// Check the V8 macro heap limit before starting a build or session.
    #[cfg(light_v8)]
    pub fn validate_macro_memory_limit(limit: usize) -> Result<(), EvalDiagnostic> {
        crate::v8_evaluator::V8Evaluator::validate_memory_limit(limit).map_err(EvalDiagnostic::from)
    }
    /// A session [`Self::new`] makes that has loaded `start.entry` and its
    /// dependencies from `start.roots`, compiled once as `compile --entry`
    /// compiles them, in the session's own macro host and engine, with the
    /// persistent cache when `start.cache` is given (docs/compiler-cache.md,
    /// "Development sessions and engine boundaries"), and the program and
    /// sources of that build, from which a dev build is written.
    ///
    /// A namespace the cache installs runs no macro: its declarations, Var
    /// bindings and macros reach the session's host, and its compile-time
    /// units its compilation session, prepared, to run in the session's
    /// engine when a later expansion demands them, as they do for a
    /// `compile --entry` that installs it. The session then takes the build's
    /// program as its retained program, marks every namespace of it loaded,
    /// and applies each namespace's top-level directives (`ns`, `ns*`,
    /// `require`, `in-ns`) in order, which set
    /// what its own load would have set: the namespace's aliases, requires,
    /// refers and metadata in the compiler and the macro host. Later forms
    /// and edits compile against that state as against a session that
    /// loaded the namespaces itself. What a runtime registered is what the
    /// build registers, every namespace's reader context and definitions.
    ///
    /// The build's warnings go to `warnings`; `start.stats`, when given, is
    /// filled as `compile --stats` fills it, with
    /// [`crate::compile_stats::CompileStats::session_load`] the time taken
    /// to install the session's state; `start.manifest` receives the
    /// build's dependency manifest.
    pub fn compile_entry(
        options: &EvalOptions,
        start: EntryStart<'_>,
        warnings: &mut Vec<crate::analyzer::AnalysisWarning>,
    ) -> Result<(Self, crate::Program, crate::compiler::SourceFiles), crate::NamespaceCompileError>
    {
        let failed = |error: EvalDiagnostic| crate::NamespaceCompileError {
            message: error.to_string(),
            path: None,
            span: None,
            line_column: None,
        };
        let session = Self::new(options).map_err(failed)?;
        session.begin().map_err(failed)?;
        let EntryStart {
            module,
            entry,
            roots,
            cache,
            mut stats,
            manifest,
        } = start;
        let analysis = session.compiler.borrow().options;
        let built = {
            let mut compiler = session.compiler.borrow_mut();
            let host = &mut compiler.host;
            let mut store = cache
                .map(|cache| crate::compile_cache::CompileCache::open(cache, host, analysis, ""));
            let built = crate::compiler::analyze_namespace_entry_recorded(
                entry,
                roots,
                host,
                analysis,
                warnings,
                crate::compiler::EntryRecorders {
                    module: Some(module),
                    stats: stats.as_deref_mut(),
                    manifest,
                    control: Some(&session.control),
                    cache: store.as_mut(),
                    ..Default::default()
                },
            );
            if let Some(store) = &mut store {
                if built.is_ok() {
                    store.finish();
                }
                if let Some(stats) = stats.as_deref_mut() {
                    stats.cache = Some(store.take_counts());
                }
            }
            built
        };
        let (program, files) = built?;
        let installing = stats.is_some().then(std::time::Instant::now);
        session.install(&program, &files).map_err(failed)?;
        if let (Some(stats), Some(started)) = (stats, installing) {
            stats.session_load = Some(started.elapsed());
        }
        Ok((session, program, files))
    }
    /// Take `program`, a whole-program build of the sources `files` in this
    /// session's host, as loaded ([`Self::compile_entry`]).
    fn install(
        &self,
        program: &crate::Program,
        files: &crate::compiler::SourceFiles,
    ) -> Result<(), EvalDiagnostic> {
        let current = self.namespace();
        self.compiler.borrow_mut().adopt_program(program);
        let names = program
            .namespaces
            .iter()
            .take(files.len())
            .cloned()
            .collect::<Vec<_>>();
        self.loaded.borrow_mut().extend(names.iter().cloned());
        // The runtime that ran the build has registered each namespace as
        // the build's registration does: at least the definitions the
        // session indexes, which is the number a later unit compares and adds
        // after (the build's entry value is no definition the session keeps).
        let compiler = self.compiler.borrow();
        let definitions = compiler.namespace_globals();
        {
            let loaded = self.loaded.borrow();
            let mut file_vars = self.file_vars.borrow_mut();
            for global in program.globals.iter() {
                if global.declared
                    && !global.name.contains('.')
                    && global.name != crate::analyzer::ENTRY_VALUE
                    && loaded.contains(&global.namespace)
                {
                    file_vars
                        .entry(global.namespace.clone())
                        .or_default()
                        .insert(global.name.clone());
                }
            }
        }
        self.registered
            .borrow_mut()
            .extend(program.namespaces.iter().map(|namespace| {
                (
                    namespace.clone(),
                    (
                        program
                            .reader_contexts
                            .get(namespace)
                            .map(|context| (**context).clone()),
                        definitions
                            .get(namespace.as_str())
                            .map_or(0, |ids| ids.len()),
                        compiler.declaration_version(namespace),
                    ),
                )
            }));
        drop(compiler);
        // Each namespace's top-level directives (`ns`, `ns*`, `require`,
        // `in-ns`), in load order, as its load applied them; the namespaces
        // they require are loaded, so they load nothing. Only those forms
        // are read: the others are found by syntax alone, so no data reader
        // runs for them.
        let mut ignored = Collect::default();
        for (index, namespace) in names.iter().enumerate() {
            let (path, text) = &files[index];
            self.compiler.borrow_mut().set_namespace(namespace);
            if let Some(cljc_index) = program.compile_half_sources.get(index).copied().flatten() {
                let (cljc_path, cljc_text) = &files[cljc_index];
                let cljc_file = cljc_path.to_string_lossy().into_owned();
                let runtime_file = path.to_string_lossy().into_owned();
                let warning_mode = self.compiler.borrow().options.warning_mode;
                let mut probe = |ns: &str, requesting: &str| {
                    self.hosted(&LoadRequest {
                        namespace: Name::new(None, ns),
                        requesting_namespace: Name::new(None, requesting),
                        requesting_file: Some(runtime_file.clone()),
                        reload: Reload::None,
                    })
                };
                let staged = {
                    let compiler = self.compiler.borrow();
                    crate::compiler::session_two_file_ns(
                        namespace,
                        &cljc_file,
                        cljc_text,
                        &runtime_file,
                        text,
                        warning_mode,
                        &compiler.host,
                        &mut probe,
                    )
                    .map_err(|error| EvalDiagnostic {
                        message: error.message,
                        location: None,
                        data: None,
                    })?
                };
                self.compiler
                    .borrow_mut()
                    .finish_directive(Some(staged))
                    .map_err(|message| EvalDiagnostic {
                        message,
                        location: None,
                        data: None,
                    })?;
                self.compiler.borrow_mut().warnings.clear();
                continue;
            }
            let source = SourceInput::new(path.to_string_lossy(), text.clone());
            let mut cursor = 0;
            loop {
                let mut parser = crate::Parser::at_offset(text, cursor).retaining_discards();
                let Ok(Some(root)) = parser.read_form() else {
                    break;
                };
                if !is_directive(text, parser.nodes(), root) {
                    cursor = parser.position();
                    continue;
                }
                let Some(form) = self.next_form(&source, &mut cursor)? else {
                    break;
                };
                self.compile_form(&form, Mode::Load, &mut ignored)?;
                self.compiler.borrow_mut().warnings.clear();
            }
        }
        self.compiler.borrow_mut().set_namespace(&current);
        Ok(())
    }
    /// Whether analysis is in warning mode: undeclared Vars and conflicting
    /// arities are warnings (a `Warnings` action) and the code runs as
    /// upstream's would, instead of errors.
    pub fn warning_mode(&self) -> bool {
        self.compiler.borrow().options.warning_mode
    }
    /// Turn warning mode on or off for the forms compiled from now on.
    pub fn set_warning_mode(&self, on: bool) {
        self.compiler.borrow_mut().options.warning_mode = on;
    }
    /// With `control`, the macro host and the compiler poll the control of
    /// the heap that interprets the actions, whose owner begins operations.
    pub(crate) fn with_control(
        options: &EvalOptions,
        control: Option<ExecutionControl>,
    ) -> Result<Self, EvalDiagnostic> {
        #[cfg(light_v8)]
        Self::validate_macro_memory_limit(options.engine.memory_limit)?;
        let (control, operation) = match control {
            Some(control) => (control, None),
            None => (
                ExecutionControl::new(&options.engine)?,
                Some(options.engine.clone()),
            ),
        };
        let mut host = crate::MacroHost::new();
        host.limits = options.compiler;
        host.evaluator_options = options.engine.clone();
        host.engine.interactive_control = Some(control.clone());
        if let Some(script_host) = &options.script_host {
            host.set_script_host(script_host.clone());
        }
        host.set_build_configuration(options.configuration.clone());
        host.opaque_packages = options.opaque_packages;
        for (tag, source) in &options.data_readers {
            host.register_compiler_data_reader(tag.clone(), source)
                .map_err(EvalError)?;
        }
        if let Some(source) = &options.default_data_reader {
            host.register_compiler_default_data_reader(source)
                .map_err(EvalError)?;
        }
        let mut compiler = InteractiveCompiler::with_host(host);
        compiler.host.set_assertions(options.assertions);
        compiler.policy = options.policy.clone();
        compiler.options.warning_mode = options.warning_mode;
        compiler.set_namespace(&options.namespace);
        // `light.build` reads the resources of the namespaces' provider.
        compiler.serve_resources(
            options
                .source_provider
                .as_ref()
                .and_then(|provider| provider.resources()),
        );
        for (alias, target) in &options.aliases {
            compiler.set_alias(alias, target);
        }
        Ok(Self {
            compiler: RefCell::new(compiler),
            source_provider: options.source_provider.clone(),
            max_source_bytes: options.max_source_bytes,
            control,
            operation,
            loaded: RefCell::default(),
            loading: RefCell::default(),
            lazy: RefCell::default(),
            reload_all: RefCell::default(),
            registered: RefCell::default(),
            registering: Cell::new(true),
            ahead: RefCell::default(),
            file_vars: RefCell::default(),
            unbound_vars: RefCell::default(),
            page_key: RefCell::new(crate::dev_build::dev_key(None, "")),
            mark_ns_loaded: Cell::new(false),
            provisional_ns: RefCell::default(),
        })
    }
    /// The key of the dev build whose page runs the units the session
    /// writes for a page (docs/value-layout.md, section 1): the units of a
    /// watch step, the forms of a connected REPL. The session's own runtime
    /// keeps the placeholder. A watch sets it to its build's key
    /// ([`crate::dev_build::dev_key`]) with [`Self::set_page_key`]; until
    /// then it is the key of a dev build of no build and no entry.
    pub fn page_key(&self) -> crate::runtime_key::RuntimeKey {
        self.page_key.borrow().clone()
    }
    /// Write the units for a page with `key` from now on ([`Self::page_key`]).
    pub fn set_page_key(&self, key: crate::runtime_key::RuntimeKey) {
        *self.page_key.borrow_mut() = key;
    }
    /// The current namespace.
    pub fn namespace(&self) -> String {
        self.compiler.borrow().namespace().into()
    }
    /// Whether the session has loaded `namespace`: a `require` of it loads
    /// nothing unless it reloads.
    pub fn loaded(&self, namespace: &str) -> bool {
        self.loaded.borrow().contains(namespace)
    }
    /// Mark `namespace` as loaded so a subsequent `require` (without `:reload`)
    /// binds against the definitions already compiled into this session rather
    /// than fetching it from the source provider.
    pub fn mark_loaded(&self, namespace: &str) {
        self.loaded.borrow_mut().insert(namespace.to_owned());
    }
    /// When `on`, top-level `ns` directives outside a `require`-triggered load
    /// mark their namespace loaded automatically.
    pub fn set_mark_ns_loaded(&self, on: bool) {
        self.mark_ns_loaded.set(on);
    }
    /// The namespaces `namespace` requires, in the order its directives
    /// named them, without repeats: what its `ns` form requires, with what
    /// later `require` and `ns*` forms added.
    pub fn requires(&self, namespace: &str) -> Vec<String> {
        let mut requires = self.compiler.borrow().namespace_requires(namespace);
        let mut seen = HashSet::new();
        requires.retain(|required| required != namespace && seen.insert(required.clone()));
        requires
    }
    /// Recompute the package entry from the current file headers in load order.
    pub fn packages_module<'a>(&self, namespaces: impl Iterator<Item = &'a str>) -> String {
        let compiler = self.compiler.borrow();
        crate::dev_build::package_entry(namespaces.flat_map(|ns| compiler.namespace_packages(ns)))
    }

    /// Whether `namespace` declares macros, so that a change to it must
    /// reach the namespaces that require it, whose units expanded them.
    pub fn declares_macros(&self, namespace: &str) -> bool {
        let prefix = format!("{namespace}/");
        self.compiler
            .borrow()
            .host
            .tables
            .javascript_macros
            .keys()
            .any(|name| name.starts_with(&prefix))
    }
    /// The namespaces that declare macros, as [`Self::declares_macros`]
    /// answers for each.
    pub fn macro_namespaces(&self) -> HashSet<String> {
        self.compiler
            .borrow()
            .host
            .tables
            .javascript_macros
            .keys()
            .filter_map(|name| name.split_once('/').map(|(owner, _)| owner.to_owned()))
            .collect()
    }
    /// The `ns` form flags of each namespace of `manifest`, by its
    /// [`crate::dependency_manifest::NamespaceId`], as the session's last
    /// `ns` form of each one marks them, for the policy evaluator
    /// ([`crate::cache_policy::evaluate`]).
    pub fn source_metadata(
        &self,
        manifest: &crate::dependency_manifest::DependencyManifest,
    ) -> Vec<crate::cache_policy::NamespaceMetadata> {
        crate::cache_policy::source_metadata(manifest, &self.compiler.borrow().host)
    }
    /// Run `run` with the session's compiler logging what analysis observes
    /// beyond the `ns` forms and what `light.build` reads or declares, as a
    /// dependency manifest's recording does, and return that with its
    /// result. The session compiles every form as one source, so what it
    /// observes is not attributed to a namespace: the caller attributes it
    /// to those `run` compiled.
    pub fn observing<T>(
        &self,
        run: impl FnOnce(&Self) -> T,
    ) -> (T, crate::dependency_manifest::Observations) {
        let log = {
            let compiler = self.compiler.borrow();
            let log = compiler.host.engine.dependency_log.clone();
            *log.borrow_mut() = Some(crate::dependency_manifest::ObservationLog::default());
            log
        };
        let result = run(self);
        let log = log.borrow_mut().take().unwrap_or_default();
        let mut observations = crate::dependency_manifest::Observations {
            coarse: !log.executes.is_empty(),
            ..Default::default()
        };
        let compiler = self.compiler.borrow();
        let loaded = log.loaded.iter().filter_map(|&(_, position)| {
            let program = compiler.program()?;
            program.namespaces.get(position as usize).map(|name| {
                (
                    name.clone(),
                    crate::dependency_manifest::EdgeKinds::OBSERVED,
                )
            })
        });
        let named = log.named.into_iter().map(|(_, name, kinds)| (name, kinds));
        let mut seen = HashSet::new();
        observations.named = loaded
            .chain(named)
            .filter(|entry| seen.insert(entry.clone()))
            .collect();
        let (mut seen, mut seen_helpers) = (HashSet::new(), HashSet::new());
        for record in log.inputs {
            let (list, seen) = if !record.initializer {
                (&mut observations.inputs, &mut seen)
            } else {
                (&mut observations.helper_inputs, &mut seen_helpers)
            };
            if seen.insert(record.input.clone()) {
                list.push(record.input);
            }
        }
        (result, observations)
    }
    /// The hook functions of the retained program, the functions whose
    /// definitions' metadata marks them `^:dev/before-load` and
    /// `^:dev/after-load` (or their `-async` variants), each list in
    /// definition order, with the namespaces ordered as `namespaces`, the
    /// load order ([`crate::dev_build::program_hooks`]). Only the definitions that
    /// forms changed since the last call are looked at again.
    pub fn hooks(&self, namespaces: &[String]) -> [Vec<crate::dev_build::DevHook>; 2] {
        self.compiler.borrow_mut().dev_hooks(namespaces)
    }
    /// Whether the last `ns` form of `namespace` marks it `^:dev/NAME`
    /// (`once` or `always`) with a value other than nil or false.
    pub fn namespace_flag(&self, namespace: &str, name: &str) -> bool {
        self.compiler
            .borrow()
            .host
            .namespace_symbol(namespace)
            .is_some_and(|symbol| crate::dev_build::namespace_flag(symbol, name))
    }
    /// The registration of `namespaces` with the runtime, as the session
    /// knows them now: the statements that register each one's reader
    /// context and definitions after a unit's prelude, which binds the
    /// runtime to `rt` ([`crate::emitter::emit_namespace_registration`]).
    /// The units of [`Self::load_namespace_file`] register no namespace, so
    /// a file that holds a namespace's units registers the namespace with
    /// this once ([`crate::dev_build::namespace_unit`]).
    pub(crate) fn registration(&self, namespaces: &[&str]) -> String {
        let compiler = self.compiler.borrow();
        compiler.program().map_or_else(String::new, |program| {
            // From the session's indexes, which name each namespace's
            // globals: a step visits only the registered namespaces.
            let indexes = (compiler.namespace_globals(), compiler.namespace_positions());
            let registration = crate::emitter::emit_namespace_registration(
                program,
                Some(namespaces),
                Some(indexes),
            );
            debug_assert_eq!(
                registration,
                crate::emitter::emit_namespace_registration(program, Some(namespaces), None),
                "the indexed registration is not the program's"
            );
            registration
        })
    }
    /// The sorted file-defined Var names of `namespace`, passed to `dev.define`
    /// so reloads know which Vars the namespace's unit defined.
    pub(crate) fn file_vars(&self, namespace: &str) -> Vec<String> {
        let mut names = self
            .file_vars
            .borrow()
            .get(namespace)
            .map(|vars| vars.iter().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        names.sort_unstable();
        names
    }
    /// Statements that delete file-defined Vars removed from `namespace` from
    /// `globalThis.__lightApplicationRoots$LKEY`, empty when none were removed.
    pub(crate) fn unbinds(&self, namespace: &str) -> String {
        let unbound = self.unbound_vars.borrow();
        let Some(names) = unbound.get(namespace) else {
            return String::new();
        };
        if names.is_empty() {
            return String::new();
        }
        let mut out = String::from("  if (globalThis.__lightApplicationRoots$LKEY) {\n");
        for name in names {
            out.push_str("    delete globalThis.__lightApplicationRoots$LKEY[");
            json_string(&mut out, &format!("{namespace}/{name}"));
            out.push_str("];\n");
        }
        out.push_str("  }\n");
        out
    }
    /// Build a runtime cleanup unit for a REPL `:reload` / `:reload-all` that
    /// deleted `deleted` Vars from `namespace`: deletes them from
    /// `__lightApplicationRoots`, syncs `__lightDev.units[namespace].defined`,
    /// and refreshes `namespace`'s reader context registration.
    fn unbind_unit(&self, namespace: &str, deleted: &[String], location: &SourceSpan) -> Unit {
        let mut js = String::from(
            "(__lightInteractiveRuntime) => {\n  const rt = __lightInteractiveRuntime;\n",
        );
        js.push_str("  if (globalThis.__lightApplicationRoots$LKEY) {\n");
        for name in deleted {
            js.push_str("    delete globalThis.__lightApplicationRoots$LKEY[");
            json_string(&mut js, &format!("{namespace}/{name}"));
            js.push_str("];\n");
        }
        js.push_str("  }\n");
        js.push_str("  if (globalThis.__lightDev$LKEY?.units?.[");
        json_string(&mut js, namespace);
        js.push_str("]) {\n    globalThis.__lightDev$LKEY.units[");
        json_string(&mut js, namespace);
        js.push_str("].defined = [");
        let file_vars = self.file_vars(namespace);
        for (i, name) in file_vars.iter().enumerate() {
            if i > 0 {
                js.push_str(", ");
            }
            json_string(&mut js, name);
        }
        js.push_str("];\n  }\n");
        js.push_str(&self.registration(&[namespace]));
        js.push_str("  return null;\n}\n//# sourceURL=");
        js.push_str(&crate::dev_build::unit_file(namespace));
        js.push('\n');
        let compiler = self.compiler.borrow();
        if let Some(program) = compiler.program() {
            let context = program
                .reader_contexts
                .get(namespace)
                .map(|c| (**c).clone());
            let count = compiler
                .namespace_globals()
                .get(namespace)
                .map_or(0, |ids| ids.len());
            let version = compiler.declaration_version(namespace);
            self.registered
                .borrow_mut()
                .insert(namespace.to_owned(), (context, count, version));
        }
        Unit {
            namespace: namespace.to_owned(),
            js,
            source_map: None,
            location: location.clone(),
            mapping: None,
        }
    }
    /// The actions of one top-level form, as a REPL evaluates it: an `Invoke`
    /// of its unit, or for a directive the `Namespace` and `Load` actions of
    /// what it loads. A failing form ends with an `Error`.
    pub fn form(&self, form: &Form) -> Vec<Action> {
        collect(|to| {
            self.begin()?;
            self.run_form(form, Mode::Repl, to)
        })
    }
    /// The actions of each top-level form of `source` in turn, as
    /// [`Self::form`]; the first form that fails ends them with an `Error`.
    pub fn source(&self, source: &SourceInput) -> Vec<Action> {
        collect(|to| {
            self.begin()?;
            self.run_source(source, Mode::Repl, to)
        })
    }
    /// The actions of loading the file `source`: its forms are units of a
    /// `Load` with those of the namespaces they require, and its directives
    /// `Namespace` actions. The current namespace stays the one the file
    /// leaves, and the file's value is the value of its last unit when that
    /// is the last action, else nil.
    pub fn load_file(&self, source: &SourceInput) -> Vec<Action> {
        collect(|to| {
            self.begin()?;
            self.run_source(source, Mode::Load, to)
        })
    }
    /// [`Self::load_file`] of `source`, the file of `namespace`, read from
    /// its first form in `namespace`, as `compile --entry` reads a namespace's
    /// source: a `::` keyword in its `ns` form names `namespace`, whatever
    /// namespace is current before. A watch step compiles a changed file so.
    /// The step starts the shared budget with [`Self::reset_expansion_budget`]
    /// before its first file. Each file starts the deadline anew, where an embedder set one.
    /// Its units, and those of the namespaces it loads, register no
    /// namespace: the file of each namespace's units registers it once,
    /// with what all its forms defined ([`crate::dev_build::namespace_unit`]).
    pub fn load_namespace_file(&self, namespace: &str, source: &SourceInput) -> Vec<Action> {
        collect(|to| {
            self.begin_control()?;
            self.compiler.borrow_mut().set_namespace(namespace);
            let prev_file_vars = self
                .file_vars
                .borrow()
                .get(namespace)
                .cloned()
                .unwrap_or_default();
            let (saved_macros, saved_vars) = {
                let mut compiler = self.compiler.borrow_mut();
                let saved_macros = compiler.host.take_namespace_macros(namespace);
                let saved_vars = compiler.take_namespace_vars(namespace, &prev_file_vars);
                compiler.begin_file_load(namespace);
                (saved_macros, saved_vars)
            };
            let registering = self.registering.replace(false);
            let result = if source.compile_half.is_some() {
                let fallback = crate::compiler_data::Source::new(&source.file, &source.source)
                    .span(0..0)
                    .expect("empty span at start of source");
                self.run_two_file_source(namespace, source, &fallback, to)
            } else {
                self.run_source(source, Mode::Load, to)
            };
            self.registering.set(registering);
            let defined = self.compiler.borrow_mut().end_file_load();
            if result.is_err() {
                let mut compiler = self.compiler.borrow_mut();
                compiler
                    .host
                    .restore_namespace_macros(namespace, saved_macros);
                compiler.restore_namespace_vars(namespace, saved_vars, &defined, &HashSet::new());
            } else {
                let mut deleted: Vec<String> =
                    prev_file_vars.difference(&defined).cloned().collect();
                deleted.sort_unstable();
                {
                    let mut compiler = self.compiler.borrow_mut();
                    compiler.commit_namespace_vars(namespace, saved_vars, &deleted);
                    compiler.sync_reader_macros(namespace);
                }
                if !deleted.is_empty() {
                    self.registered.borrow_mut().remove(namespace);
                    self.unbound_vars
                        .borrow_mut()
                        .entry(namespace.to_owned())
                        .or_default()
                        .extend(deleted);
                }
                if let Some(unbound) = self.unbound_vars.borrow_mut().get_mut(namespace) {
                    for name in &defined {
                        unbound.remove(name);
                    }
                }
                self.file_vars
                    .borrow_mut()
                    .insert(namespace.to_owned(), defined);
            }
            result
        })
    }
    /// Make `namespace` the current namespace, in which the next form is read
    /// and compiled, as a connected REPL keeps one per connection.
    pub fn set_namespace(&self, namespace: &str) {
        self.compiler.borrow_mut().set_namespace(namespace);
    }
    /// Read the top-level form of `source` at `cursor` in the current
    /// namespace and move `cursor` past it: None at the end of the source.
    pub fn read_form(
        &self,
        source: &SourceInput,
        cursor: &mut usize,
    ) -> Result<Option<Form>, EvalDiagnostic> {
        self.begin()?;
        self.check_source(source)?;
        self.next_form(source, cursor)
    }
    /// Declare `namespace/name`, a definition the runtime supplies, so that
    /// forms naming it compile to a read of its registry entry without a
    /// warning: the functions of `light.dev` that the dev client defines.
    pub fn declare(&self, namespace: &str, name: &str) -> Result<(), EvalDiagnostic> {
        self.begin()?;
        // Declared from its own namespace, so that no other namespace
        // imports it.
        let current = self.namespace();
        self.compiler.borrow_mut().set_namespace(namespace);
        let result = self
            .compiler
            .borrow_mut()
            .declare_binding(namespace, name)
            .map_err(|error| EvalError(error.to_string()).into());
        self.compiler.borrow_mut().set_namespace(&current);
        result
    }
    /// Read every top-level form of `source` in the current namespace.
    pub fn read_forms(&self, source: &SourceInput) -> Result<Vec<Form>, EvalDiagnostic> {
        self.begin()?;
        self.compiler
            .borrow()
            .read_forms(source)
            .map_err(EvalDiagnostic::from)
    }
    /// The control the compiler and its macro heap poll; cancelling it
    /// leaves the session terminal.
    pub fn control(&self) -> ExecutionControl {
        self.control.clone()
    }
    /// Request a full collection of the session's compile-time engines, as
    /// `watch --stats` does before sampling [`crate::compile_stats::live_counts`].
    /// V8 can hold temporary roots through a collection.
    pub fn collect_garbage(&self) {
        self.compiler.borrow().host.collect_garbage();
    }
    /// The values the session's macro engine roots for their `ValueId`s
    /// until they are released, which the process-wide live counts do not
    /// see; `watch --stats` prints them after each step.
    pub fn value_roots(&self) -> Result<usize, EvalDiagnostic> {
        self.begin()?;
        Ok(self.compiler.borrow().host.value_roots()?)
    }
    /// Begin an operation of a session that owns its control.
    fn begin(&self) -> Result<(), EvalDiagnostic> {
        self.begin_control()?;
        if self.operation.is_some() {
            self.reset_expansion_budget();
        }
        Ok(())
    }
    fn begin_control(&self) -> Result<(), EvalDiagnostic> {
        if let Some(options) = &self.operation {
            self.control.begin(options)?;
        }
        Ok(())
    }
    /// Start the expansion and generated-node counts again. A watch step
    /// calls this once for all the namespace files it compiles.
    pub fn reset_expansion_budget(&self) {
        self.compiler.borrow().host.reset_expansion_budget();
    }
    pub(crate) fn compiler(&self) -> Ref<'_, InteractiveCompiler> {
        self.compiler.borrow()
    }
    pub(crate) fn compiler_mut(&self) -> RefMut<'_, InteractiveCompiler> {
        self.compiler.borrow_mut()
    }
    fn poll(&self) -> Result<(), EvalDiagnostic> {
        Ok(self.control.poll()?)
    }
    /// Refuse a source the session cannot compile: native `.clj` code, or
    /// one over the source byte limit.
    pub(crate) fn check_source(&self, source: &SourceInput) -> Result<(), EvalDiagnostic> {
        if source.file.ends_with(".clj") {
            return Err(
                EvalError("native .clj evaluation is retired; use .cljs or .cljc".into()).into(),
            );
        }
        if source.source.len() > self.max_source_bytes {
            return Err(EvalError("compiler source byte limit exceeded".into()).into());
        }
        Ok(())
    }
    /// Read the next top-level form of `source` at `cursor`.
    pub(crate) fn next_form(
        &self,
        source: &SourceInput,
        cursor: &mut usize,
    ) -> Result<Option<Form>, EvalDiagnostic> {
        self.poll()?;
        let mut warnings = Vec::new();
        let warning_mode = self.compiler.borrow().options.warning_mode;
        let form = self
            .compiler
            .borrow()
            .next_form_with_warnings(source, cursor, warning_mode.then_some(&mut warnings))
            .map_err(EvalDiagnostic::from)?;
        if form.is_some() && !warnings.is_empty() {
            self.compiler.borrow_mut().warnings.extend(warnings);
        }
        Ok(form)
    }
    /// Load a two-file namespace (`foo.cljc` compile-time half followed by
    /// `foo.lcljs` or `foo.cljs` runtime half) into this session: merge both
    /// `(ns ...)` headers, load their unioned dependencies, then compile and
    /// run the compile-time half's body forms followed by the runtime half's
    /// body forms, rejecting any name defined in both halves.
    fn run_two_file_source(
        &self,
        expected_ns: &str,
        source: &SourceInput,
        location: &SourceSpan,
        to: &mut dyn Interpreter,
    ) -> Result<(), EvalDiagnostic> {
        let Some(compile_half) = source.compile_half.as_deref() else {
            return self.run_source(source, Mode::Load, to);
        };
        let cljc_input = SourceInput::new(compile_half.0.clone(), compile_half.1.clone());
        let runtime_input = SourceInput::new(source.file.clone(), source.source.clone());
        self.check_source(&cljc_input)?;
        self.check_source(&runtime_input)?;
        let warning_mode = self.compiler.borrow().options.warning_mode;
        let mut probe = |ns: &str, requesting: &str| {
            self.hosted(&LoadRequest {
                namespace: Name::new(None, ns),
                requesting_namespace: Name::new(None, requesting),
                requesting_file: Some(runtime_input.file.clone()),
                reload: Reload::None,
            })
        };
        let mut staged = {
            let compiler = self.compiler.borrow();
            crate::compiler::session_two_file_ns(
                expected_ns,
                &cljc_input.file,
                &cljc_input.source,
                &runtime_input.file,
                &runtime_input.source,
                warning_mode,
                &compiler.host,
                &mut probe,
            )
            .map_err(|error| {
                let err_loc = error
                    .path
                    .as_ref()
                    .and_then(|p| {
                        let p_str = p.to_string_lossy();
                        let text = if p_str == cljc_input.file {
                            &cljc_input.source
                        } else if p_str == runtime_input.file {
                            &runtime_input.source
                        } else {
                            return None;
                        };
                        let src = crate::compiler_data::Source::new(p_str, text);
                        error
                            .span
                            .and_then(|bytes| src.span(bytes))
                            .or_else(|| src.span(0..0))
                    })
                    .unwrap_or_else(|| location.clone());
                located(error.message, err_loc)
            })?
        };
        // Emit header warnings from both halves, each located in its own file.
        if !staged.warnings.is_empty() {
            let cljc_src = crate::compiler_data::Source::new(&cljc_input.file, &cljc_input.source);
            let rt_src =
                crate::compiler_data::Source::new(&runtime_input.file, &runtime_input.source);
            let warnings: Vec<_> = std::mem::take(&mut staged.warnings)
                .into_iter()
                .map(|w| {
                    let src = if w.compile_half { &cljc_src } else { &rt_src };
                    EvalDiagnostic {
                        message: format!("{} [{}]", w.message, w.kind),
                        location: src.span(w.span),
                        data: None,
                    }
                })
                .collect();
            to.apply(Action::Warnings(warnings))?;
        }
        let requests: Vec<_> = staged
            .imports
            .iter()
            .map(|import| LoadRequest {
                namespace: Name::new(None, &import.namespace),
                requesting_namespace: Name::new(None, expected_ns),
                requesting_file: Some(runtime_input.file.clone()),
                reload: Reload::None,
            })
            .collect();
        self.compiler.borrow_mut().set_namespace(expected_ns);
        to.apply(Action::Namespace(expected_ns.to_owned()))?;
        self.load_requests(requests, location, false, to)?;
        self.compiler
            .borrow_mut()
            .finish_directive(Some(staged))
            .map_err(|message| located(message, location.clone()))?;
        self.drain_lazy(to)?;

        // Run the compile-time half's body forms (skipping its first `ns`),
        // tracking every binding it defines in `expected_ns` through the
        // analyzer's own two-file state so both direct definitions and
        // macro-generated definitions across halves are checked uniformly.
        let mut run_half_body = |input: &SourceInput| -> Result<(), EvalDiagnostic> {
            let outer = self.ahead.replace(Some(LoadingFile {
                source: input.clone(),
                read: VecDeque::new(),
                cursor: 0,
                stopped: false,
                declared: HashSet::new(),
                defined_ahead: false,
            }));
            let mut cursor = 0;
            // Skip the already-merged leading `(ns ...)` form, flushing any
            // reader warnings gathered while reading it against this half's
            // own source.
            if let Some(ns_form) = self.next_form(input, &mut cursor)? {
                self.flush_warnings(&ns_form, to)?;
            }
            if let Some(file) = self.ahead.borrow_mut().as_mut() {
                file.cursor = cursor;
            }
            let res = (|| {
                loop {
                    let read =
                        (self.ahead.borrow_mut().as_mut()).and_then(|file| file.read.pop_front());
                    let form = match read {
                        Some((form, next, warnings)) => {
                            self.poll()?;
                            cursor = next;
                            if !warnings.is_empty() {
                                self.compiler.borrow_mut().warnings.extend(warnings);
                            }
                            form
                        }
                        None => match self.next_form(input, &mut cursor)? {
                            Some(form) => form,
                            None => break,
                        },
                    };
                    if let Some(file) = self.ahead.borrow_mut().as_mut() {
                        file.cursor = cursor;
                        file.stopped &= !file.read.is_empty();
                        if is_headed_by(&form, &["declare"]) {
                            file.declared.extend(defined_names(&form));
                        } else {
                            for name in defined_names(&form) {
                                file.declared.remove(&name);
                            }
                        }
                    }
                    // Top-level directives were already merged by `session_two_file_ns`.
                    if is_directive_form(&form) {
                        self.flush_warnings(&form, to)?;
                        continue;
                    }
                    self.run_form(&form, Mode::Load, to)?;
                }
                Ok(())
            })();
            *self.ahead.borrow_mut() = outer;
            res
        };

        let mut combined =
            String::with_capacity(cljc_input.source.len() + 1 + runtime_input.source.len());
        combined.push_str(&cljc_input.source);
        combined.push('\0');
        combined.push_str(&runtime_input.source);
        let _names = crate::generated_names::enter_namespace(
            crate::generated_names::namespace_discriminator(expected_ns, &combined),
        );
        let outer_two_file =
            self.compiler
                .borrow_mut()
                .two_file
                .replace(crate::analyzer::TwoFileState::Compile {
                    compile_path: cljc_input.file.clone(),
                    compile_source: std::sync::Arc::new(cljc_input.source.clone()),
                    runtime_path: runtime_input.file.clone(),
                    bindings: HashMap::new(),
                });
        let result = (|| {
            run_half_body(&cljc_input)?;
            {
                let mut compiler = self.compiler.borrow_mut();
                if let Some(crate::analyzer::TwoFileState::Compile {
                    compile_path,
                    compile_source,
                    runtime_path,
                    bindings,
                }) = compiler.two_file.take()
                {
                    compiler.two_file = Some(crate::analyzer::TwoFileState::Runtime {
                        compile_bindings: std::sync::Arc::new(
                            crate::analyzer::TwoFileCompileBindings {
                                compile_path,
                                compile_source,
                                runtime_path,
                                bindings,
                            },
                        ),
                    });
                }
            }
            run_half_body(&runtime_input)?;
            Ok(())
        })();
        self.compiler.borrow_mut().two_file = outer_two_file;
        result
    }
    /// Compile each top-level form of `source` in turn, each read after the
    /// previous one's actions were applied.
    pub(crate) fn run_source(
        &self,
        source: &SourceInput,
        mode: Mode,
        to: &mut dyn Interpreter,
    ) -> Result<(), EvalDiagnostic> {
        self.check_source(source)?;
        let outer = self
            .ahead
            .replace((mode == Mode::Load).then(|| LoadingFile {
                source: source.clone(),
                read: VecDeque::new(),
                cursor: 0,
                stopped: false,
                declared: HashSet::new(),
                defined_ahead: false,
            }));
        // A file's forms generate names in a scope of the namespace it loads
        // in and its text, as a build's namespace does, so a session that
        // loaded the program itself and one installed from the cache name a
        // step's alike (crate::generated_names). Files of one text loaded
        // in two namespaces, which only files without an `ns` form can be,
        // take two scopes.
        let _names = (mode == Mode::Load).then(|| {
            crate::generated_names::enter_namespace(
                crate::generated_names::namespace_discriminator(&self.namespace(), &source.source),
            )
        });
        let outer_provisional = self.provisional_ns.replace(None);
        let mut cursor = 0;
        let result = (|| {
            loop {
                let read =
                    (self.ahead.borrow_mut().as_mut()).and_then(|file| file.read.pop_front());
                let form = match read {
                    Some((form, next, warnings)) => {
                        self.poll()?;
                        cursor = next;
                        if !warnings.is_empty() {
                            self.compiler.borrow_mut().warnings.extend(warnings);
                        }
                        form
                    }
                    None => match self.next_form(source, &mut cursor)? {
                        Some(form) => form,
                        None => break,
                    },
                };
                if let Some(file) = self.ahead.borrow_mut().as_mut() {
                    file.cursor = cursor;
                    // Past the directive that stopped reading ahead.
                    file.stopped &= !file.read.is_empty();
                    if is_headed_by(&form, &["declare"]) {
                        file.declared.extend(defined_names(&form));
                    } else {
                        for name in defined_names(&form) {
                            file.declared.remove(&name);
                        }
                    }
                }
                self.run_form(&form, mode, to)?;
            }
            Ok(())
        })();
        let pending_provisional = self.provisional_ns.replace(outer_provisional);
        if result.is_ok()
            && let Some((ns, vars)) = pending_provisional
        {
            self.commit_provisional_namespace(ns, vars);
        }
        *self.ahead.borrow_mut() = outer;
        result
    }
    /// Compile one top-level form and apply its actions. A top-level `do`
    /// that holds an `ns*` form is a sequence of top-level forms.
    pub(crate) fn run_form(
        &self,
        form: &Form,
        mode: Mode,
        to: &mut dyn Interpreter,
    ) -> Result<(), EvalDiagnostic> {
        if let Some(children) = top_level_do(form) {
            for child in &children {
                self.run_form(child, mode, to)?;
            }
            return Ok(());
        }
        if self.loading.borrow().is_empty() {
            // What an earlier top-level form recorded and failed to act on.
            *self.lazy.borrow_mut() = LazyQueue::default();
        }
        to.begin_form()?;
        let result = self.compile_form(form, mode, to);
        if result.is_err() {
            // The warnings of a directive or an analysis that failed.
            self.flush_warnings(form, to)?;
        }
        result
    }
    fn commit_provisional_namespace(&self, ns: String, vars: HashSet<String>) {
        if let Some(unbound) = self.unbound_vars.borrow_mut().get_mut(&ns) {
            for var in &vars {
                unbound.remove(var);
            }
        }
        self.file_vars
            .borrow_mut()
            .entry(ns.clone())
            .or_default()
            .extend(vars);
        self.loaded.borrow_mut().insert(ns);
    }
    /// The body of [`Self::run_form`]: a directive's loads, or the form's
    /// unit with the namespaces it loads lazily first. The form's warnings
    /// come before what it loads, whose forms report their own.
    fn compile_form(
        &self,
        form: &Form,
        mode: Mode,
        to: &mut dyn Interpreter,
    ) -> Result<(), EvalDiagnostic> {
        let top_level_ns = self.mark_ns_loaded.get()
            && self.loading.borrow().is_empty()
            && is_headed_by(form, &["ns"]);
        if top_level_ns && let Some((prev_ns, prev_vars)) = self.provisional_ns.borrow_mut().take()
        {
            // All forms of the previous inline namespace in this source succeeded;
            // commit it before resolving the new `ns` form's requires.
            self.commit_provisional_namespace(prev_ns, prev_vars);
        }
        let directive = self
            .compiler
            .borrow_mut()
            .directive(form, &mut |request| self.hosted(request))?;
        self.flush_warnings(form, to)?;
        if let Some((requests, staged)) = directive {
            to.apply(Action::Namespace(self.namespace()))?;
            self.load_requests(requests, &form.span(), false, to)?;
            self.compiler
                .borrow_mut()
                .finish_directive(staged)
                .map_err(|message| located(message, form.span()))?;
            if top_level_ns {
                let ns = self.namespace();
                *self.provisional_ns.borrow_mut() = Some((ns, HashSet::new()));
            }
            return self.drain_lazy(to);
        }
        self.poll()?;
        let AnalyzedForm {
            unit,
            program,
            registration,
            defined,
            defined_macros,
        } = self.analyze_loaded(form)?;
        if self.loading.borrow().is_empty()
            && let Some((prov_ns, prov_vars)) = self.provisional_ns.borrow_mut().as_mut()
        {
            for (def_ns, def_name) in &defined {
                if def_ns == prov_ns {
                    prov_vars.insert(def_name.clone());
                }
            }
        }
        self.flush_warnings(form, to)?;
        if !program.lazy_targets.is_empty() && !self.loaded.borrow().contains(LAZY_NAMESPACE) {
            // A loadable needs no require of `light.lazy`, but its type must
            // exist when the form runs, so the session loads `light.lazy`
            // before the form runs, even while a namespace is loading: it
            // requires only the core.
            let request = lazy_request(LAZY_NAMESPACE, &self.namespace());
            self.load_requests(vec![request], &form.span(), false, to)?;
        }
        // A `light.lazy/loadable` of a namespace the session has not loaded
        // loads it, as a `require` would: before a top-level form runs, and
        // after the namespace that holds the form when one is loading.
        self.record_lazy(&program, &form.span());
        self.drain_lazy(to)?;
        // A runtime that runs the unit has its registrations, which come
        // before its form: from now on, a unit registers these namespaces
        // only when they change again. A unit that fails may have failed
        // before them, as one the runtime cannot parse does, so after it the
        // next unit registers every namespace again.
        self.registered.borrow_mut().extend(
            registration
                .into_iter()
                .map(|(namespace, registration, _)| (namespace, registration)),
        );
        if self.registering.get() {
            // The registrations are recorded for every namespace touched.
            self.compiler.borrow_mut().clear_touched();
        }
        to.record_defined(&defined, &defined_macros);
        let applied = to.apply(match mode {
            Mode::Repl => Action::Invoke(unit),
            Mode::Load => Action::Load(vec![unit]),
        });
        if applied.is_err() {
            self.forget_registrations();
        }
        applied
    }
    /// Analyze one form as an expression, with no directive or load, into
    /// its unit: `EvalSession::analyze` and the runtime's `eval`. Its
    /// warnings are dropped. The unit may run later, or never, so the
    /// namespaces it registers stay to be registered by the next unit too,
    /// and it registers each of them in full: run after later units, or
    /// while a read holds the namespace's reader context, it restores the
    /// context it was compiled in rather than adding to another.
    pub(crate) fn analyze_unit(&self, form: &Form) -> Result<Unit, EvalDiagnostic> {
        let result = self.analyze(form, false);
        self.compiler.borrow_mut().warnings.clear();
        Ok(result?.unit)
    }
    /// Make the next unit register every namespace again: after a unit that
    /// failed, perhaps before its registrations ran, or a unit of
    /// [`Self::analyze_unit`] that ran after units compiled later, which
    /// registered its namespaces as they were before those units.
    pub(crate) fn forget_registrations(&self) {
        self.registered.borrow_mut().clear();
    }
    /// [`Self::analyze`] of a top-level form of the file loading, if any.
    /// Upstream loads the file of a namespace that defines macros as Clojure
    /// before they expand, so they may call any definition of the file. When
    /// one of the namespace's macros calls a definition the file has not
    /// reached, the session registers ahead the definitions of the rest of
    /// the file, up to its next directive
    /// ([`InteractiveCompiler::define_ahead`]), and analyzes the form again,
    /// as `compile --entry` completes a namespace's units at its end
    /// (light-cljs-360). A file that compiles form by form is analyzed once,
    /// as before.
    fn analyze_loaded(&self, form: &Form) -> Result<AnalyzedForm, EvalDiagnostic> {
        if self.uses_macros_ahead_of_declared(form) {
            // Before the form's macros run, so that each runs once; a failure
            // is the form's own again below.
            let forms = self.forms_ahead(form)?;
            if !forms.is_empty() {
                let _ = self.compiler.borrow_mut().define_ahead(&forms);
            }
        }
        let warnings = self.compiler.borrow().warnings.len();
        let error = match self.analyze(form, true) {
            Err(error) if self.reads_ahead(&error) => error,
            result => return result,
        };
        let forms = self.forms_ahead(form)?;
        if forms.is_empty() || self.compiler.borrow_mut().define_ahead(&forms).is_err() {
            return Err(error);
        }
        // The failed analysis's warnings come again.
        self.compiler.borrow_mut().warnings.truncate(warnings);
        self.analyze(form, true)
    }
    /// Whether `form`, of the file loading, is the first to name a macro of
    /// its namespace while the file has declared names it has not defined
    /// yet, which the macro may call: the file's definitions are then
    /// registered ahead before the form's analysis, once per file, rather
    /// than after it fails, so its macros run once. A macro that calls a
    /// later definition the file does not declare still fails and is retried.
    fn uses_macros_ahead_of_declared(&self, form: &Form) -> bool {
        let mut ahead = self.ahead.borrow_mut();
        let Some(file) = ahead.as_mut() else {
            return false;
        };
        if file.defined_ahead || file.declared.is_empty() {
            return false;
        }
        let macros = self.compiler.borrow().source_macros(&self.namespace());
        if macros.is_empty() || !names_any(form, &macros) {
            return false;
        }
        file.defined_ahead = true;
        true
    }
    /// Whether `error`, of a form of the file loading, is a macro of its
    /// namespace calling a definition of the namespace that is unavailable,
    /// declared and not defined yet.
    fn reads_ahead(&self, error: &EvalDiagnostic) -> bool {
        if self.ahead.borrow().is_none() {
            return false;
        }
        let namespace = self.namespace();
        error
            .message
            .contains(&format!("unavailable definition: {namespace}/"))
            && !self.compiler.borrow().source_macros(&namespace).is_empty()
    }
    /// The definitions (`def`, `defn`, `defn-`, `defonce`, `declare`) among
    /// the top-level forms of the file loading after the current one, up to
    /// its end, its next directive, or a form that cannot be read yet. The
    /// forms read stay in the file's queue for their turn
    /// ([`LoadingFile::read`]).
    fn forms_ahead(&self, form: &Form) -> Result<Vec<Form>, EvalDiagnostic> {
        let mut ahead = self.ahead.borrow_mut();
        let Some(LoadingFile {
            source,
            read,
            cursor,
            stopped,
            ..
        }) = ahead.as_mut()
        else {
            return Ok(Vec::new());
        };
        let mut next = read.back().map_or(*cursor, |(_, next, _)| *next);
        // Each form is read as after the forms before it: a syntax quote
        // qualifies what they define as the namespace's own.
        let defined = |compiler: &mut InteractiveCompiler, form: &Form| {
            compiler.defined_ahead.extend(defined_names(form));
        };
        defined(&mut self.compiler.borrow_mut(), form);
        for (queued, _, _) in read.iter() {
            defined(&mut self.compiler.borrow_mut(), queued);
        }
        let warning_mode = self.compiler.borrow().options.warning_mode;
        while !*stopped {
            let mut form_warnings = Vec::new();
            let Ok(Some(form)) = self.compiler.borrow().next_form_with_warnings(
                source,
                &mut next,
                warning_mode.then_some(&mut form_warnings),
            ) else {
                *stopped = true;
                break;
            };
            *stopped = is_directive_form(&form) || top_level_do(&form).is_some();
            defined(&mut self.compiler.borrow_mut(), &form);
            read.push_back((form, next, form_warnings));
        }
        self.compiler.borrow_mut().defined_ahead.clear();
        let forms = read
            .iter()
            .map(|(form, _, _)| form)
            .take_while(|form| !is_directive_form(form) && top_level_do(form).is_none())
            .filter(|form| is_definition_form(form))
            .cloned()
            .collect();
        drop(ahead);
        self.poll()?;
        Ok(forms)
    }
    /// Analyze one form that is not a directive into its unit, with the
    /// fragment it was emitted from and what the unit registers
    /// ([`Self::changed_registrations`]): with `adding`, of a namespace
    /// the runtime has the reader context of, only the definitions it adds.
    fn analyze(&self, form: &Form, adding: bool) -> Result<AnalyzedForm, EvalDiagnostic> {
        // The session's retained expressions, which the form's program
        // starts with.
        let retained = self
            .compiler
            .borrow()
            .program()
            .map_or(0, |program| program.exprs.len());
        let program = self
            .compiler
            .borrow_mut()
            .analyze_form(form)
            .map_err(|error| EvalDiagnostic {
                data: None,
                message: error.to_string(),
                location: form
                    .span()
                    .source()
                    .span(error.span)
                    .or_else(|| Some(form.span())),
            })?;
        // A REPL definition of a previously deleted Var stops unbinding it on
        // subsequent watch steps; file reloads update `unbound_vars` on commit.
        let (defined, defined_macros) = {
            let mut compiler = self.compiler.borrow_mut();
            let defined = compiler.take_last_defined();
            let defined_macros = compiler.take_last_defined_macros();
            if !compiler.in_file_load() && !defined.is_empty() {
                let mut unbound = self.unbound_vars.borrow_mut();
                for (ns, name) in &defined {
                    if let Some(names) = unbound.get_mut(ns) {
                        names.remove(name);
                    }
                }
            }
            (defined, defined_macros)
        };
        let namespace = self.namespace();
        let registration = if self.registering.get() {
            self.changed_registrations(&program)
        } else {
            Vec::new()
        };
        let registered = registration
            .iter()
            .map(|(namespace, _, _)| namespace.as_str())
            .collect::<Vec<_>>();
        let added = registration
            .iter()
            .filter(|_| adding)
            .filter_map(|(namespace, _, known)| known.map(|known| (namespace.as_str(), known)))
            .collect::<Vec<_>>();
        let (mut js, mapping) = crate::emitter::emit_mapped_interactive_unit(
            &program,
            &registered,
            &added,
            retained,
            self.compiler.borrow().namespace_globals(),
            self.compiler.borrow().namespace_positions(),
            self.operation.is_none() && cfg!(light_native),
        );
        // The unit is named as the dev build's file of its namespace, which
        // a reload of the namespace replaces.
        let url = crate::dev_build::unit_file(&namespace);
        js.push_str("\n//# sourceURL=");
        js.push_str(&url);
        js.push('\n');
        let source = form.span().source().clone();
        let source_map = mapping.to_json(
            Some(&url),
            &[SourceFile {
                url: source.name(),
                text: source.text(),
            }],
            false,
        );
        let unit = Unit {
            namespace,
            js,
            source_map: Some(source_map),
            location: form.span(),
            mapping: Some(mapping),
        };
        Ok(AnalyzedForm {
            unit,
            program,
            registration,
            defined,
            defined_macros,
        })
    }
    /// The namespaces of `program`, a form's fragment, that a unit of it
    /// registers, each with what it registers: those whose reader context or
    /// definitions a runtime that ran the units handed to interpreters so
    /// far does not have, which before the first unit is every one. A
    /// namespace's reader context changes when a form in it is analyzed
    /// after a directive, and its definitions grow with a definition or a
    /// host binding.
    ///
    /// Only the namespaces the compiler touched since the registrations
    /// were last recorded can have changed, unless none are recorded.
    fn changed_registrations(&self, program: &crate::Program) -> Registrations {
        let compiler = self.compiler.borrow();
        let registered = self.registered.borrow();
        let candidates: Vec<&String> = if registered.is_empty() {
            program.namespaces.iter().collect()
        } else {
            let mut touched = compiler
                .touched()
                .iter()
                .filter(|namespace| compiler.has_namespace(namespace))
                .collect::<Vec<_>>();
            touched.sort();
            touched
        };
        candidates
            .into_iter()
            .filter_map(|namespace| {
                let context = program
                    .reader_contexts
                    .get(namespace)
                    .map(|context| &**context);
                let count = compiler
                    .namespace_globals()
                    .get(namespace.as_str())
                    .map_or(0, |globals| globals.len());
                let version = compiler.declaration_version(namespace);
                // Definitions are only added to a namespace's index while
                // `version` is unchanged, so with the same context and version
                // the runtime lacks those after the ones it has.
                let known = registered
                    .get(namespace)
                    .filter(|(known, _, known_version)| {
                        known.as_ref() == context && *known_version == version
                    })
                    .map(|(_, known_count, _)| *known_count);
                match known {
                    Some(known) if known == count => None,
                    known => Some((
                        namespace.clone(),
                        (context.cloned(), count, version),
                        known.filter(|known| *known < count),
                    )),
                }
            })
            .collect()
    }
    /// Take the warnings the compiler gathered since the last call, located in
    /// the source of `form`.
    pub fn take_warnings(&self, form: &Form) -> Vec<EvalDiagnostic> {
        let warnings = std::mem::take(&mut self.compiler.borrow_mut().warnings);
        // load_namespace_file emits units for a dev build with a package
        // entry. Interactive forms and plain file loads use the host.
        let standalone = self.registering.get();
        warnings
            .into_iter()
            .filter(|warning| standalone || warning.applies_to_module())
            .map(|warning| EvalDiagnostic {
                message: format!("{} [{}]", warning.message, warning.kind),
                location: form.span().source().span(warning.span),
                data: None,
            })
            .collect()
    }
    /// Apply the warnings the compiler gathered since the last call, located
    /// in the source of `form`, as one `Warnings` action.
    fn flush_warnings(&self, form: &Form, to: &mut dyn Interpreter) -> Result<(), EvalDiagnostic> {
        let warnings = self.take_warnings(form);
        if warnings.is_empty() {
            return Ok(());
        }
        to.apply(Action::Warnings(warnings))
    }
    /// Whether the namespace of `request`, a `goog.*` or `clojure.*`
    /// namespace a directive requires, or the `cljs.*` namespace of a
    /// `clojure.*` one, is one the session has not loaded and the source
    /// provider does not provide for this request: a `goog.*` one is a
    /// JavaScript host namespace, which `compile --entry` binds instead of loading
    /// (`NamespaceSource::bind_host_namespace`), and a `clojure.*` one may
    /// resolve to its `cljs.*` one (`crate::compiler::clojure_fallback`,
    /// which asks the bundled libraries itself). A provider that fails
    /// answers no, so that the load reports its error.
    fn hosted(&self, request: &LoadRequest) -> bool {
        let name = String::from_utf16_lossy(request.namespace.name());
        if self.loaded.borrow().contains(&name) {
            return false;
        }
        match &self.source_provider {
            Some(provider) => matches!(provider.load(request), Ok(None)),
            None => true,
        }
    }
    /// Load each requested namespace the session has not loaded, compiling
    /// its forms as a `Load` after a `Namespace` of the namespace it enters,
    /// then return to the current namespace (a `Namespace` action, also when
    /// the load fails). A request that reloads loads its namespace again,
    /// and one that reloads all loads again, once, every namespace its load
    /// requires, directly or not. `lazy` requests come from
    /// `light.lazy/loadable` sites instead of a `require`; `location` is the
    /// form that made the requests.
    fn load_requests(
        &self,
        requests: Vec<LoadRequest>,
        location: &SourceSpan,
        lazy: bool,
        to: &mut dyn Interpreter,
    ) -> Result<(), EvalDiagnostic> {
        to.enter_nested_load();
        let outcome = self.load_requests_inner(requests, location, lazy, to);
        to.exit_nested_load();
        outcome
    }
    fn load_requests_inner(
        &self,
        requests: Vec<LoadRequest>,
        location: &SourceSpan,
        lazy: bool,
        to: &mut dyn Interpreter,
    ) -> Result<(), EvalDiagnostic> {
        for request in requests {
            let name = String::from_utf16_lossy(request.namespace.name());
            // Whether a `:reload-all` that is loading has loaded it already.
            let reloaded = self
                .reload_all
                .borrow()
                .as_ref()
                .map(|loaded| loaded.contains(&name));
            if self.loaded.borrow().contains(&name)
                && request.reload == Reload::None
                && reloaded != Some(false)
            {
                continue;
            }
            if request.reload == Reload::All && reloaded.is_none() {
                *self.reload_all.borrow_mut() = Some(HashSet::new());
                let result = self.load_requests_inner(vec![request], location, lazy, to);
                *self.reload_all.borrow_mut() = None;
                result?;
                continue;
            }
            if let Some(loaded) = self.reload_all.borrow_mut().as_mut() {
                loaded.insert(name.clone());
            }
            if self.loading.borrow().contains(&name) {
                return Err(located(
                    format!(
                        "namespace load cycle: {} -> {name}",
                        self.loading.borrow().join(" -> ")
                    ),
                    location.clone(),
                ));
            }
            if name == "cljs.core" || name == "clojure.core" {
                continue;
            }
            // The source provider first, then the bundled libraries, as
            // `compile --entry` looks in its source roots before them: a source
            // root may supply its own `clojure.string`.
            let provided = match &self.source_provider {
                Some(provider) => provider
                    .load(&request)
                    .map_err(|error| located(error.to_string(), location.clone()))?,
                None => None,
            };
            let (source, bundled) = match (provided, crate::compiler_libraries::source(&name)) {
                (Some(source), _) => (source, false),
                (None, Some(source)) => (
                    SourceInput::new(format!("<builtin>/{name}.cljs"), source),
                    true,
                ),
                (None, None) if self.source_provider.is_none() => {
                    return Err(located(
                        format!("no source provider for {name}"),
                        location.clone(),
                    ));
                }
                (None, None) => {
                    return Err(located(missing_namespace(&name, lazy), location.clone()));
                }
            };
            let namespace = self.namespace();
            let reloading = self.loaded.borrow().contains(&name);
            let prev_file_vars = if reloading {
                self.file_vars
                    .borrow()
                    .get(&name)
                    .cloned()
                    .unwrap_or_default()
            } else {
                HashSet::new()
            };
            let saved_reload = if reloading {
                let mut compiler = self.compiler.borrow_mut();
                let saved_macros = compiler.host.take_namespace_macros(&name);
                let saved_vars = compiler.take_namespace_vars(&name, &prev_file_vars);
                Some((saved_macros, saved_vars))
            } else {
                None
            };
            self.loading.borrow_mut().push(name.clone());
            let previous_exempt = self.compiler.borrow_mut().host.set_budget_exempt(bundled);
            self.compiler.borrow_mut().begin_file_load(&name);
            let (result, buffered) = if reloading {
                let mut buffer = ReloadBuffer::new(to, &name);
                let result = if source.compile_half.is_some() {
                    self.run_two_file_source(&name, &source, location, &mut buffer)
                } else {
                    self.run_source(&source, Mode::Load, &mut buffer)
                };
                (result, Some(buffer.into_actions()))
            } else {
                let result = if source.compile_half.is_some() {
                    self.run_two_file_source(&name, &source, location, to)
                } else {
                    self.run_source(&source, Mode::Load, to)
                };
                (result, None)
            };
            let defined = self.compiler.borrow_mut().end_file_load();
            self.compiler
                .borrow_mut()
                .host
                .set_budget_exempt(previous_exempt);
            self.loading.borrow_mut().pop();
            if result.is_err() {
                if let Some((saved_macros, saved_vars)) = saved_reload {
                    // Deliver any warnings gathered before the failure, while
                    // dropping buffered Load/Namespace actions so the runtime
                    // stays untouched and matches full compiler rollback.
                    for item in buffered.unwrap_or_default() {
                        if let BufferedAction::Other(action @ Action::Warnings(_)) = item {
                            to.apply(action)?;
                        }
                    }
                    let mut compiler = self.compiler.borrow_mut();
                    compiler.host.restore_namespace_macros(&name, saved_macros);
                    compiler.restore_namespace_vars(&name, saved_vars, &defined, &HashSet::new());
                    drop(compiler);
                    self.forget_registrations();
                }
                self.compiler.borrow_mut().set_namespace(&namespace);
                to.apply(Action::Namespace(namespace))?;
                return result;
            }
            if let Some((saved_macros, saved_vars)) = saved_reload {
                let mut ran_defined = HashSet::new();
                let mut ran_macros = HashSet::new();
                let mut flush_error = None;
                for item in buffered.unwrap_or_default() {
                    match item {
                        BufferedAction::Other(action) => {
                            if let Err(err) = to.apply(action) {
                                flush_error = Some(err);
                                break;
                            }
                        }
                        BufferedAction::Load {
                            units,
                            defined: unit_defined,
                            defined_macros: unit_macros,
                        } => {
                            if let Err(err) =
                                to.begin_form().and_then(|()| to.apply(Action::Load(units)))
                            {
                                flush_error = Some(err);
                                break;
                            }
                            ran_defined.extend(unit_defined);
                            ran_macros.extend(unit_macros);
                        }
                    }
                }
                if let Some(err) = flush_error {
                    // Keep compiler state (Vars and macros) for forms that
                    // already ran in the runtime; restore untouched old Vars
                    // and macros and discard forms that never ran.
                    let not_ran: HashSet<String> =
                        defined.difference(&ran_defined).cloned().collect();
                    {
                        let mut compiler = self.compiler.borrow_mut();
                        compiler.host.restore_namespace_macros_keeping(
                            &name,
                            saved_macros,
                            &ran_macros,
                        );
                        compiler.restore_namespace_vars(&name, saved_vars, &not_ran, &ran_defined);
                        compiler.sync_reader_macros(&name);
                    }
                    if let Some(unbound) = self.unbound_vars.borrow_mut().get_mut(&name) {
                        for var in &ran_defined {
                            unbound.remove(var);
                        }
                    }
                    let mut kept_file_vars = prev_file_vars;
                    kept_file_vars.extend(ran_defined);
                    self.file_vars
                        .borrow_mut()
                        .insert(name.clone(), kept_file_vars);
                    self.forget_registrations();
                    self.compiler.borrow_mut().set_namespace(&namespace);
                    to.apply(Action::Namespace(namespace))?;
                    return Err(err);
                }
                let mut deleted: Vec<String> =
                    prev_file_vars.difference(&defined).cloned().collect();
                deleted.sort_unstable();
                {
                    let mut compiler = self.compiler.borrow_mut();
                    compiler.commit_namespace_vars(&name, saved_vars, &deleted);
                    compiler.sync_reader_macros(&name);
                }
                if !deleted.is_empty() {
                    self.registered.borrow_mut().remove(&name);
                    self.unbound_vars
                        .borrow_mut()
                        .entry(name.clone())
                        .or_default()
                        .extend(deleted.iter().cloned());
                }
                if let Some(unbound) = self.unbound_vars.borrow_mut().get_mut(&name) {
                    for var in &defined {
                        unbound.remove(var);
                    }
                }
                self.file_vars.borrow_mut().insert(name.clone(), defined);
                if !deleted.is_empty() && self.registering.get() {
                    let unit = self.unbind_unit(&name, &deleted, location);
                    to.apply(Action::Load(vec![unit]))?;
                }
            } else {
                if let Some(unbound) = self.unbound_vars.borrow_mut().get_mut(&name) {
                    for var in &defined {
                        unbound.remove(var);
                    }
                }
                self.file_vars.borrow_mut().insert(name.clone(), defined);
            }
            self.compiler.borrow_mut().set_namespace(&namespace);
            to.apply(Action::Namespace(namespace))?;
            self.loaded.borrow_mut().insert(name);
        }
        Ok(())
    }
    /// Act on the recorded lazy references once no namespace is loading, as
    /// the compiler's loader visits a source's lazy targets after the source:
    /// load each recorded namespace not loaded yet, which may record more,
    /// then check each recorded Var target. A target may thus require the
    /// namespace that names it.
    fn drain_lazy(&self, to: &mut dyn Interpreter) -> Result<(), EvalDiagnostic> {
        if !self.loading.borrow().is_empty() {
            return Ok(());
        }
        loop {
            let next = self.lazy.borrow_mut().loads.pop_front();
            let Some((name, site)) = next else { break };
            let request = lazy_request(&name, &self.namespace());
            self.load_requests(vec![request], &site, true, to)?;
        }
        // Check the recorded Var targets, now that their namespaces are
        // loaded: the first one the session does not define is an error at
        // its site.
        let checks = std::mem::take(&mut self.lazy.borrow_mut().checks);
        for (namespace, name, site) in checks {
            if !self.compiler.borrow().defines(&namespace, &name) {
                *self.lazy.borrow_mut() = LazyQueue::default();
                return Err(located(
                    format!("lazy target {namespace}/{name} is not defined"),
                    site,
                ));
            }
        }
        Ok(())
    }
    /// Record the `light.lazy/loadable` references of `program`, a form at
    /// `site`: each namespace the session has neither loaded nor entered, to
    /// load, and each Var target, to check once its namespace is loaded.
    fn record_lazy(&self, program: &crate::Program, site: &SourceSpan) {
        let loaded = self.loaded.borrow();
        let mut lazy = self.lazy.borrow_mut();
        for target in &program.lazy_targets {
            let name = &program.lazy_namespaces[target.namespace];
            if !(loaded.contains(name)
                || program.namespaces.contains(name)
                || lazy.loads.iter().any(|(queued, _)| queued == name))
            {
                lazy.loads.push_back((name.clone(), site.clone()));
            }
            if let Some(global) = target.global {
                let global = &program.globals[global.0];
                lazy.checks
                    .push((global.namespace.clone(), global.name.clone(), site.clone()));
            }
        }
    }
}

/// The actions `run` applies to a collecting interpreter, ending with the
/// error it returns.
fn collect(run: impl FnOnce(&mut dyn Interpreter) -> Result<(), EvalDiagnostic>) -> Vec<Action> {
    let mut actions = Collect::default();
    if let Err(error) = run(&mut actions) {
        actions.0.push(Action::Error(error));
    }
    actions.0
}

fn located(message: String, location: SourceSpan) -> EvalDiagnostic {
    EvalDiagnostic {
        message,
        location: Some(location),
        data: None,
    }
}

/// The forms of a top-level `do` that holds an `ns*` form, at any depth of
/// `do`, which each run as a top-level form.
fn top_level_do(form: &Form) -> Option<Vec<Form>> {
    if !is_list(form) {
        return None;
    }
    let children = form.children();
    match children.first()?.data().kind() {
        DatumKind::Symbol(name) if name == &Name::new(None, "do") => {
            let children: Vec<_> = children.into_iter().skip(1).collect();
            children
                .iter()
                .any(has_nsstar_operation)
                .then_some(children)
        }
        _ => None,
    }
}
fn has_nsstar_operation(form: &Form) -> bool {
    if !is_list(form) {
        return false;
    }
    let children = form.children();
    match children.first().map(|head| head.data().kind().clone()) {
        Some(DatumKind::Symbol(name))
            if name == Name::new(None, "ns*")
                || name == Name::new(Some("cljs.core"), "ns*")
                || name == Name::new(Some("clojure.core"), "ns*") =>
        {
            true
        }
        Some(DatumKind::Symbol(name)) if name == Name::new(None, "do") => {
            children.iter().skip(1).any(has_nsstar_operation)
        }
        _ => false,
    }
}
/// Whether the top-level syntax node `root` of `text` is a list headed by a
/// directive the session applies itself (`ns`, `ns*`, `in-ns`, `require`),
/// judged from the syntax alone, without reading the form.
fn is_directive(text: &str, nodes: &[crate::parser::Node], root: crate::parser::NodeId) -> bool {
    use crate::parser::{CollectionKind, NodeKind};
    match &nodes[root.0].kind {
        NodeKind::Conditional { splicing, branches } => {
            let NodeKind::Collection { children, .. } = &nodes[branches.0].kind else {
                return false;
            };
            children.as_chunks::<2>().0.iter().any(|pair| {
                let expr = pair[1];
                if *splicing {
                    let NodeKind::Collection { children, .. } = &nodes[expr.0].kind else {
                        return false;
                    };
                    children
                        .iter()
                        .any(|&child| is_directive(text, nodes, child))
                } else {
                    is_directive(text, nodes, expr)
                }
            })
        }
        NodeKind::Collection {
            kind: CollectionKind::List,
            children,
        } => {
            let Some(head) = children.first().map(|head| &nodes[head.0]) else {
                return false;
            };
            matches!(head.kind, NodeKind::Symbol)
                && matches!(
                    &text[head.span.clone()],
                    "ns" | "ns*"
                        | "cljs.core/ns*"
                        | "clojure.core/ns*"
                        | "in-ns"
                        | "require"
                        | "cljs.core/require"
                        | "clojure.core/require"
                )
        }
        _ => false,
    }
}
/// [`is_directive`] of a read form.
fn is_directive_form(form: &Form) -> bool {
    is_headed_by(form, &["ns", "ns*", "in-ns", "require"])
}
/// Whether `form` is a definition [`DevSession::forms_ahead`] registers ahead.
fn is_definition_form(form: &Form) -> bool {
    is_headed_by(form, &["def", "defn", "defn-", "defonce", "declare"])
}
/// The unqualified names a top-level form defines in its namespace, judged
/// from its head: those of a `declare`, the name of a `def`, `defn`, `defn-`,
/// `defonce`, `defmacro`, `defmulti` or `defprotocol`, and that of a
/// `deftype` or `defrecord` with its constructors.
fn defined_names(form: &Form) -> Vec<String> {
    let children = form.children();
    let symbol = |form: &Form| match form.data().kind() {
        DatumKind::Symbol(name) if name.namespace().is_none() => {
            Some(String::from_utf16_lossy(name.name()))
        }
        _ => None,
    };
    if is_headed_by(form, &["declare"]) {
        return children.iter().skip(1).filter_map(symbol).collect();
    }
    let Some(name) = children.get(1).and_then(symbol) else {
        return Vec::new();
    };
    if is_headed_by(form, &["deftype"]) {
        vec![format!("->{name}"), name]
    } else if is_headed_by(form, &["defrecord"]) {
        vec![format!("->{name}"), format!("map->{name}"), name]
    } else if is_headed_by(
        form,
        &[
            "def",
            "defn",
            "defn-",
            "defonce",
            "defmacro",
            "defmulti",
            "defprotocol",
        ],
    ) {
        vec![name]
    } else {
        Vec::new()
    }
}
/// Whether a symbol anywhere in `form` has one of `names` (sorted), in any
/// namespace, as its name.
fn names_any(form: &Form, names: &[String]) -> bool {
    match form.data().kind() {
        DatumKind::Symbol(name) => names
            .binary_search_by(|candidate| candidate.encode_utf16().cmp(name.name().iter().copied()))
            .is_ok(),
        _ => form.children().iter().any(|child| names_any(child, names)),
    }
}
/// Whether `form` is a list headed by one of `names`, unqualified or in
/// `cljs.core` or `clojure.core`.
fn is_headed_by(form: &Form, names: &[&str]) -> bool {
    if !is_list(form) {
        return false;
    }
    let children = form.children();
    let Some(DatumKind::Symbol(head)) = children.first().map(|head| head.data().kind().clone())
    else {
        return false;
    };
    names.iter().any(|name| {
        head == Name::new(None, name)
            || head == Name::new(Some("cljs.core"), name)
            || head == Name::new(Some("clojure.core"), name)
    })
}
fn is_list(form: &Form) -> bool {
    matches!(
        form.data().kind(),
        DatumKind::Collection {
            kind: crate::CollectionKind::List,
            ..
        }
    )
}

/// A request for the target namespace of a lazy reference.
fn lazy_request(name: &str, requesting: &str) -> LoadRequest {
    LoadRequest {
        namespace: Name::new(None, name),
        requesting_namespace: Name::new(None, requesting),
        requesting_file: None,
        reload: Reload::None,
    }
}

fn missing_namespace(name: &str, lazy: bool) -> String {
    if lazy {
        format!("lazy target namespace {name} not found")
    } else {
        format!("missing namespace {name}")
    }
}

/// `actions` as a script for a running dev build ([`crate::dev_build`]),
/// which applies them in order to its runtime,
/// `globalThis.__lightRuntime$KEY`, as the session's heap does: a
/// `Namespace` makes the namespace the runtime's current one (`*ns*`); each
/// run of consecutive units of one namespace in a `Load` is one call of the
/// client's `globalThis.__lightDev$KEY.define`, whose unit runs them in order
/// and returns the last one's value (the session does not track a
/// namespace's requires, so each call lists none); an `Invoke` runs its
/// unit; an `Error` throws its message, since nothing after it was compiled.
/// `Warnings` are left out. The script holds the key placeholder, for which
/// its sender writes the build's key ([`DevSession::page_key`]).
pub fn script(actions: &[Action]) -> String {
    let mut script = String::new();
    for action in actions {
        match action {
            Action::Namespace(name) => {
                script.push_str("(rt => { rt.core.currentNs = rt.core.createNs(rt.symbol(null, ");
                json_string(&mut script, name);
                script.push_str(")); })(globalThis.__lightRuntime$LKEY);\n");
            }
            Action::Load(units) => {
                for run in units.chunk_by(|a, b| a.namespace == b.namespace) {
                    script.push_str("globalThis.__lightDev$LKEY.define(");
                    json_string(&mut script, &run[0].namespace);
                    script.push_str(", [], ((__lightInteractiveRuntime) => {\n");
                    for (index, unit) in run.iter().enumerate() {
                        script.push_str(if index + 1 == run.len() {
                            "  return ("
                        } else {
                            "  ("
                        });
                        script.push_str(&unit.js);
                        script.push_str(")(__lightInteractiveRuntime);\n");
                    }
                    script.push_str("}));\n");
                }
            }
            Action::Invoke(unit) => {
                script.push('(');
                script.push_str(&unit.js);
                script.push_str(")(globalThis.__lightRuntime$LKEY);\n");
            }
            Action::Warnings(_) => {}
            Action::Error(error) => {
                script.push_str("throw new Error(");
                json_string(&mut script, &error.to_string());
                script.push_str(");\n");
            }
        }
    }
    script
}
