//! A completed namespace as an owned, self-contained artifact
//! (docs/compiler-cache.md, "Binary artifacts").
//!
//! An artifact holds what installing the namespace later needs without
//! analyzing its source or executing its macro calls: its declarations, its
//! semantic IR before application optimization, the changes it made to
//! earlier namespaces' globals, its deferred units in prepared form, and its
//! diagnostics. It is captured where `NamespaceAnalysis::analyze` returns
//! (`crate::artifact_capture`), only when a compilation asks for it.
//!
//! These types are relocatable by construction. Nothing here names an arena
//! ID of a program (`ExprId`, `GlobalId`, `LocalId` and the rest), a source
//! index, a compilation unit ID, a reference count or an engine handle:
//! - references to the artifact's own entries are dense indices into its
//!   own tables ([`ExprRef`], [`LocalRef`], [`GlobalRef::Own`], ...);
//! - references to earlier namespaces are stable identities, namespace and
//!   name ([`ExternalGlobal`], [`SourceRef::Namespace`]);
//! - deferred units are indices into [`DeferredUnits::units`], and compile-time
//!   JavaScript that names a unit ID records where ([`RelocatableCode`]).
//!
//! The only items this module takes from the compiler are plain enums of
//! values (`CoreFnId`, `ExprContext`, `CompilerLiteralKind`,
//! `CollectionKind`, `MethodDispatch`); `tests/compiler/namespace_artifacts.rs`
//! checks that this file names nothing else.

use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};

pub use crate::analyzer::{CoreFnId, ExprContext, MethodDispatch};
pub use crate::compiler_data::CompilerLiteralKind;
pub use crate::parser::CollectionKind;

/// Byte offsets into the text of the source a [`SourceRef`] names.
pub type Bytes = (u32, u32);

/// An expression of [`SemanticIr::exprs`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct ExprRef(pub u32);
/// A lexical binding of [`SemanticIr::locals`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct LocalRef(pub u32);
/// A loop or function target of [`SemanticIr::recur_targets`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct RecurRef(pub u32);
/// UTF-16 text of [`SemanticIr::strings`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct StringRef(pub u32);
/// A keyword or symbol name of [`SemanticIr::named_literals`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct NamedRef(pub u32);
/// A host path of [`SemanticIr::js_globals`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct JsGlobalRef(pub u32);
/// A loadable site of [`Declarations::lazy_targets`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct LazyRef(pub u32);
/// A deferred unit of [`DeferredUnits::units`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct UnitRef(pub u32);

/// A global binding: one this namespace's analysis created
/// ([`Declarations::globals`]) or one an earlier namespace did, by identity
/// ([`References::globals`]).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum GlobalRef {
    Own(u32),
    External(u32),
}

/// The source an expression, binding or warning came from: this namespace's,
/// or an earlier namespace's ([`References::namespaces`]).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum SourceRef {
    Own,
    Namespace(u32),
}

/// What capture produced for one namespace: its artifact, or why it has none.
#[derive(Debug)]
pub struct NamespaceCapture {
    pub namespace: String,
    pub artifact: Result<NamespaceArtifact, String>,
}

/// One namespace's compilation, owned and relocatable.
#[derive(Clone, Debug, PartialEq)]
pub struct NamespaceArtifact {
    pub header: Header,
    pub declarations: Declarations,
    pub ir: SemanticIr,
    /// Changes this namespace made to globals created before it, such as a
    /// definition of a Var an earlier namespace reserved by referring to it.
    pub patches: Vec<GlobalPatch>,
    pub units: DeferredUnits,
    pub diagnostics: Diagnostics,
    pub references: References,
    /// The names the namespace's analysis generated, which installation
    /// keeps every other allocation of its compilation from producing.
    pub names: GeneratedNames,
    /// The logical work the namespace charged. An artifact without it is
    /// never installed.
    pub accounting: Option<Accounting>,
    /// The namespaces the analysis, deferred units included, added to the
    /// compile-time registry that `all-ns` and `find-ns` read, in the order
    /// it added them: its own when it ran a source macro, those a unit or
    /// macro it registered named, those `create-ns` made. A macro declaration
    /// also records the end of its registration even if the namespace
    /// already existed, so installation can replay the current prefix.
    /// A worker's unit adds to the registry where it is charged, as a serial
    /// build's does. Installing the first part adds them, so that later
    /// namespaces list what they would after the analysis (light-cljs-1004).
    pub registry: Vec<RegistryEntry>,
    /// What merging the namespace's deferred units added, which installs
    /// after the next namespace's top-level pass, as the merge appends it
    /// (docs/compiler-concurrency.md, "Stage A"); `None` when it has no
    /// units.
    pub bodies: Option<Box<Bodies>>,
    /// Counts the artifact among the live ones ([`live_artifacts`]).
    pub live: Live,
}

/// The artifacts made, decoded or cloned and not yet dropped, in the whole
/// process (`crate::compile_stats::LiveCounts::artifacts`).
static LIVE_ARTIFACTS: AtomicUsize = AtomicUsize::new(0);

/// How many [`NamespaceArtifact`]s the process holds now.
pub fn live_artifacts() -> usize {
    LIVE_ARTIFACTS.load(Ordering::Relaxed)
}

/// Counts its artifact in [`live_artifacts`] from when it is made, with
/// `Live::default()`, or cloned, until it is dropped. It holds no data, and
/// any two are equal.
#[derive(Debug)]
pub struct Live(());

impl Default for Live {
    fn default() -> Self {
        LIVE_ARTIFACTS.fetch_add(1, Ordering::Relaxed);
        Self(())
    }
}

impl Clone for Live {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        LIVE_ARTIFACTS.fetch_sub(1, Ordering::Relaxed);
    }
}

impl PartialEq for Live {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// The second part of a namespace's program: what the merge of its drained
/// units appended after the next namespace's top-level pass. Its tables and
/// references are its own, like an artifact's: an expression, local, recur
/// target, string, name, host path, own global or lazy target reference
/// indexes these, and an external global or namespace one these
/// `references`, resolved when it installs. Its unit references are the
/// artifact's units.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bodies {
    pub ir: SemanticIr,
    /// Its globals, side-table entries and lazy targets, and the reader
    /// context of the namespace after the merge; the other fields are empty.
    pub declarations: Declarations,
    /// Changes the merge made to globals created before it, the
    /// namespace's top-level ones included.
    pub patches: Vec<GlobalPatch>,
    pub references: References,
    /// Each unit's placeholder among the artifact's expressions and the
    /// root of its body among these.
    pub placeholders: Vec<(ExprRef, ExprRef)>,
    /// What the namespace's drain point charged to the expansion and node
    /// limits, unit by unit in the order it charged them, after the next
    /// namespaces' top-level passes: the drain point of the installed
    /// namespace charges them again there, failing where its analysis
    /// would, while installing its first part charges only the rest of
    /// [`NamespaceArtifact::accounting`] (light-cljs-394).
    pub charges: Vec<UnitCharge>,
}

/// A compile-time namespace registry entry to replay at installation
/// ([`NamespaceArtifact::registry`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegistryEntry {
    pub namespace: String,
    /// A unit or macro registration adds all missing program namespaces
    /// through this one in program order. A source macro call or explicit
    /// `create-ns` adds only the named namespace and sets this to false.
    pub registered: bool,
    /// The deferred unit whose analysis added it, by the rule that places
    /// that analysis in a build with a unit pool, or `None` for the
    /// namespace's own analysis. A build whose pool workers have engines
    /// analyzes some units in a worker's registry instead of the
    /// coordinator's, and installing adds theirs to none (light-cljs-1004,
    /// light-cljs-1005).
    pub unit: Option<UnitDispatch>,
}

/// The rule that places a deferred unit's analysis, which the unit's
/// registration decides at every `--jobs`
/// ([`crate::compilation_session::CompilationSession::pools`]). A unit that
/// adds to the compile-time registry is never macro-free.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitDispatch {
    /// A definition's initializer: a pool with engines analyzes it.
    Definition,
    /// A declaration bundle: a pool with more than one engine worker
    /// analyzes it ([`crate::compilation_session::CompilationSession::pools_bundle`]).
    Bundle,
    /// One the coordinator analyzes whatever the pool: a definition with
    /// `:test` metadata, analyzed with it, or its `:test` form.
    Coordinator,
}

/// One unit's charges at its namespace's drain point ([`Bodies::charges`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitCharge {
    pub unit: UnitRef,
    /// How many of the namespace's warnings ([`Diagnostics::warnings`])
    /// the drain point had reported when it came to this unit: those a
    /// build that fails at its charges keeps, its top-level warnings
    /// through the unit's form and its earlier units' (light-cljs-395).
    pub warnings: u32,
    /// Its expansions in the order it made them, each counting one
    /// against `--macro-expansions` and its nodes against `--macro-nodes`.
    pub expansions: Vec<ChargedExpansion>,
}

/// An expansion a unit charged ([`UnitCharge`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChargedExpansion {
    /// The operator a limit it crosses names, as the analyzer spelled it,
    /// if the analyzer expanded it at a call.
    pub operator: Option<String>,
    /// Where a limit it crosses is reported: the call.
    pub call: Bytes,
    pub nodes: u64,
}

/// The file extension kind of a namespace source half.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SourceExtension {
    #[default]
    Cljs,
    Cljc,
    Lcljs,
}

impl SourceExtension {
    pub fn from_path(path: &str) -> Self {
        if path.ends_with(".lcljs") {
            Self::Lcljs
        } else if path.ends_with(".cljc") {
            Self::Cljc
        } else {
            Self::Cljs
        }
    }
}

/// The compile-time `.cljc` half of a two-file namespace in [`Header`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompileHalfHeader {
    pub path: String,
    pub source_length: u32,
    pub extension: SourceExtension,
}

/// Source identity and the shape of the namespace's body.
#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    pub namespace: String,
    /// The file the loader read, as it named it (the runtime half for a
    /// two-file namespace).
    pub path: String,
    pub source_length: u32,
    /// Extension of the primary file (`.cljs`, `.cljc`, or `.lcljs`).
    pub extension: SourceExtension,
    /// Read with reader conditionals allowed (`.lcljs` or `.cljc`).
    pub reader_conditionals: bool,
    /// Present only for two-file namespaces (compile-time `.cljc` half plus
    /// runtime half).
    pub compile_half: Option<Box<CompileHalfHeader>>,
    /// The file name analysis reports, when it is not the path.
    pub source_name: Option<String>,
    /// Whether this was the entry namespace, whose body returns the program's
    /// value rather than discarding its last form.
    pub entry: bool,
    /// The namespace's body: the root `finish` runs for this source.
    pub root: ExprRef,
    /// The analysis options it was compiled under, which decide its
    /// warnings and errors and its array checks.
    pub policy: AnalysisPolicy,
}

/// The analysis options that change what a namespace's analysis reports or
/// produces: `--warnings` and the checked-array modes. An artifact installs
/// only into a compilation with the same policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnalysisPolicy {
    /// Undeclared Vars and conflicting arities are warnings, not errors.
    pub warning_mode: bool,
    /// The static array operand diagnostics.
    pub checked_arrays: bool,
    pub array_checks: ArrayChecks,
}

/// `:checked-arrays` runtime validation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArrayChecks {
    #[default]
    Off,
    Warn,
    Error,
}

/// Earlier namespaces and their globals, by stable identity.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct References {
    pub namespaces: Vec<String>,
    pub globals: Vec<ExternalGlobal>,
}

/// A global created before this namespace. A program has one global for each
/// namespace and name, so the pair identifies it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalGlobal {
    pub namespace: String,
    pub name: String,
    /// Declared when this namespace's analysis ended, rather than only
    /// reserved by a reference.
    pub declared: bool,
    /// Its visibility in the compile-time session: `Some(true)` for a private
    /// Var, `None` when no Var registered it.
    pub private: Option<bool>,
    /// Whether the registered Var's definition is a function
    /// (`light.build/classify`'s `:fn-var`).
    pub function: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindingKind {
    Value,
    Macro,
}

/// What a namespace declares, and the inputs `finish` reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Declarations {
    /// The globals this namespace's analysis created, in creation order. Most
    /// are its own Vars; a reference can reserve another namespace's.
    pub globals: Vec<Global>,
    /// Protocols this namespace defined, with their methods.
    pub protocols: Vec<(GlobalRef, Vec<ProtocolMethod>)>,
    pub record_constructors: Vec<GlobalRef>,
    /// Record and type fields: the binding, its type's recur target, and
    /// whether the field is mutable.
    pub field_bindings: Vec<(LocalRef, RecurRef, bool)>,
    pub type_methods: Vec<RecurRef>,
    /// Functions compiled as macros, which take two implicit parameters.
    pub macro_functions: Vec<ExprRef>,
    pub macros: Vec<MacroDeclaration>,
    /// The `ns` form's aliases and requires, in its order. `finish` turns the
    /// requires into `namespace_requires`.
    pub aliases: Vec<(String, String)>,
    pub requires: Vec<String>,
    /// How names resolve: `(local, namespace, original)` refers, excluded
    /// core names and `:refer`red host names.
    pub refers: Vec<(String, String, String)>,
    pub excludes: Vec<String>,
    pub js_refers: Vec<(String, JsRefer)>,
    /// The reader context the program registers for this namespace.
    pub reader_context: ReaderContext,
    /// The macro host's view of the `ns` form: imports, renamed macros,
    /// `:import`ed host names, and the namespace's symbol and docstring.
    pub imports: Vec<Import>,
    pub renames: Vec<(String, String, String)>,
    pub namespace_imports: Vec<(String, String)>,
    pub namespace_symbol: Option<Datum>,
    pub namespace_doc: Option<Datum>,
    /// Every `light.lazy/loadable` site of the namespace, in analysis order.
    pub lazy_targets: Vec<LazyTarget>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JsRefer {
    Global(String),
    Package(String, Option<String>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReaderContext {
    pub aliases: Vec<(String, String)>,
    pub refers: Vec<(String, String, String)>,
    pub excludes: Vec<String>,
    pub macros: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Import {
    pub namespace: String,
    pub alias: Option<String>,
    pub refers: Vec<String>,
}

/// A global binding as analysis left it.
#[derive(Clone, Debug, PartialEq)]
pub struct Global {
    pub namespace: String,
    pub name: String,
    pub flags: GlobalFlags,
    pub metadata: Option<ExprRef>,
    pub span: Bytes,
    pub source: SourceRef,
    /// Registered as a Var in the compile-time session, and whether private.
    pub private: Option<bool>,
    /// Whether the registered Var's definition is a function
    /// (`light.build/classify`'s `:fn-var`).
    pub function: bool,
    /// Its kind in the compile-time session, when one is registered.
    pub binding: Option<BindingKind>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GlobalFlags {
    pub type_descriptor: bool,
    pub declared: bool,
    pub constant: bool,
    pub define: bool,
    pub boolean_tag: bool,
}

/// An earlier global after this namespace changed it.
#[derive(Clone, Debug, PartialEq)]
pub struct GlobalPatch {
    pub global: GlobalRef,
    pub flags: GlobalFlags,
    pub metadata: Option<ExprRef>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LazyTarget {
    /// The `ExprKind::Loadable` site.
    pub site: ExprRef,
    pub namespace: String,
    /// The target Var, or `None` for a namespace target.
    pub global: Option<GlobalRef>,
}

/// A `defmacro` of this namespace, compiled to compile-time JavaScript.
#[derive(Clone, Debug, PartialEq)]
pub struct MacroDeclaration {
    pub name: String,
    /// `CompiledMacro.generation`, also its `:light-cljs/generation`: one more
    /// than the definition it replaced.
    pub generation: u32,
    pub metadata: Datum,
    /// The `defmacro` form's place, for diagnostics naming the macro.
    pub definition: Site,
    /// The function the macro host evaluates, and the declarations it saw.
    pub code: RelocatableCode,
    pub view: RegistrationView,
}

/// A source place by file name, for provenance outside the namespace's IR.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    pub source: String,
    pub bytes: Bytes,
}

/// Compile-time JavaScript, with the places its text names a deferred unit
/// (`globalThis.__lightCompilerTest(N)`), to rewrite when the units are
/// registered again under other IDs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RelocatableCode {
    pub text: String,
    /// Each unit ID's byte range in `text`, in text order.
    pub units: Vec<(Bytes, UnitRef)>,
}

/// The declarations a compile-time unit saw when it was defined: every
/// earlier namespace as it was when this one began, the first `own_globals`
/// of [`Declarations::globals`], and the globals its own analysis added;
/// and the namespace's reader context as the unit's registration names it,
/// which can lack macros the namespace declares later.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegistrationView {
    pub own_globals: u32,
    pub added: Vec<AddedGlobal>,
    pub reader_context: Option<ReaderContext>,
}

/// A global a unit's own analysis added, as its registration names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddedGlobal {
    pub namespace: String,
    pub name: String,
    pub flags: GlobalFlags,
}

/// The semantic IR of the namespace's body and of its drained deferred units,
/// before application optimization.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SemanticIr {
    pub exprs: Vec<Expr>,
    pub locals: Vec<LocalBinding>,
    pub recur_targets: Vec<RecurTarget>,
    /// The UTF-16 text of every string and name the IR uses.
    pub strings: Vec<Vec<u16>>,
    pub named_literals: Vec<NamedLiteral>,
    pub js_globals: Vec<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Bytes,
    pub context: ExprContext,
    pub source: SourceRef,
    /// True when this expression came from the compile-time `.cljc` half of a
    /// two-file namespace.
    pub compile_half: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalBinding {
    pub name: String,
    pub span: Bytes,
    pub source: SourceRef,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecurTarget {
    pub params: Vec<LocalRef>,
    pub protocol_impl: bool,
    pub receiver_from_this: bool,
    pub used: bool,
    pub argument_slots: Vec<Option<u32>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NamedLiteral {
    pub namespace: Option<StringRef>,
    pub name: StringRef,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProtocolMethod {
    pub global: GlobalRef,
    pub key: String,
    pub arities: Vec<u32>,
    pub variadic: Option<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FnMethod {
    pub params: Vec<LocalRef>,
    pub rest: Option<LocalRef>,
    pub body: ExprRef,
    pub target: RecurRef,
    pub captures: Vec<LocalRef>,
    pub asynchronous: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatchClause {
    pub class: Option<ExprRef>,
    pub binding: LocalRef,
    pub body: ExprRef,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TypeLayout {
    pub constructor: Option<GlobalRef>,
    pub body: Option<ExprRef>,
    pub masks: Option<ExprRef>,
    pub map_constructor: Option<GlobalRef>,
    pub fields: Vec<String>,
    pub mutable: bool,
}

/// `crate::analyzer::ExprKind` with artifact references.
#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    Nil,
    Bool(bool),
    Number(f64),
    String(StringRef),
    ReaderLiteral {
        kind: CompilerLiteralKind,
        items: Vec<ExprRef>,
        quoted: bool,
    },
    DefinitionTest {
        value: ExprRef,
        unit: UnitRef,
    },
    NamespaceView {
        namespace: StringRef,
        value: ExprRef,
    },
    WithMeta {
        value: ExprRef,
        metadata: ExprRef,
    },
    Var {
        definition: bool,
        value: ExprRef,
        symbol: NamedRef,
        metadata: Option<VarMetadata>,
    },
    Keyword(NamedRef),
    Symbol(NamedRef),
    List(Vec<ExprRef>),
    Vector(Vec<ExprRef>),
    Map(Vec<ExprRef>),
    Set(Vec<ExprRef>),
    LiteralMap(Vec<ExprRef>),
    LiteralSet(Vec<ExprRef>),
    CoreFn(CoreFnId),
    Local(LocalRef),
    Global(GlobalRef),
    JsGlobal(JsGlobalRef),
    ThisAs {
        binding: LocalRef,
        body: ExprRef,
    },
    JsArguments,
    JsTemplate {
        segments: Vec<String>,
        args: Vec<ExprRef>,
    },
    JsIndex {
        receiver: ExprRef,
        indices: Vec<ExprRef>,
    },
    JsDelete {
        receiver: ExprRef,
        key: ExprRef,
    },
    QualifiedMethod {
        class: ExprRef,
        method: Option<String>,
    },
    CopyArguments(ExprRef),
    DefProtocol {
        global: GlobalRef,
        methods: Vec<ProtocolMethod>,
        via_metadata: bool,
    },
    ProtocolPredicate {
        protocol: ExprRef,
        value: ExprRef,
        key: String,
        direct: bool,
    },
    ExtendType {
        instance: bool,
        return_target: bool,
        target: ExprRef,
        methods: Vec<(MethodDispatch, FnMethod)>,
    },
    Reify {
        metadata: Option<ExprRef>,
        captures: Vec<LocalRef>,
        methods: Vec<(MethodDispatch, FnMethod)>,
    },
    DefType {
        record: bool,
        global: GlobalRef,
        methods: Vec<(MethodDispatch, FnMethod)>,
        layout: Box<TypeLayout>,
    },
    Construct {
        callee: ExprRef,
        args: Vec<ExprRef>,
    },
    Assert {
        test: ExprRef,
        message: Option<ExprRef>,
        form: StringRef,
    },
    Def {
        global: GlobalRef,
        init: Option<ExprRef>,
        test: Option<ExprRef>,
        once: bool,
    },
    SetGlobal {
        target: ExprRef,
        value: ExprRef,
    },
    Binding {
        bindings: Vec<(ExprRef, ExprRef)>,
        body: ExprRef,
    },
    WithOutStr(ExprRef),
    Exists(ExprRef),
    Loadable {
        target: LazyRef,
        class: ExprRef,
    },
    LoadableType,
    BindingExists(ExprRef),
    BooleanHint(ExprRef),
    Property {
        receiver: ExprRef,
        property: String,
    },
    MethodCall {
        receiver: ExprRef,
        method: String,
        args: Vec<ExprRef>,
    },
    If {
        test: ExprRef,
        yes: ExprRef,
        no: ExprRef,
    },
    Do(Vec<ExprRef>),
    Let {
        bindings: Vec<(LocalRef, ExprRef)>,
        body: ExprRef,
    },
    LetFn {
        bindings: Vec<(LocalRef, ExprRef)>,
        body: ExprRef,
    },
    Loop {
        target: RecurRef,
        bindings: Vec<(LocalRef, ExprRef)>,
        body: ExprRef,
    },
    Recur {
        target: RecurRef,
        args: Vec<ExprRef>,
    },
    Throw(ExprRef),
    Await(ExprRef),
    Try {
        body: ExprRef,
        catches: Vec<CatchClause>,
        finally: Option<ExprRef>,
    },
    Case {
        strict: bool,
        keyword_tests: bool,
        test: ExprRef,
        branches: Vec<(ExprRef, ExprRef)>,
        default: Option<ExprRef>,
    },
    Fn {
        name: Option<LocalRef>,
        methods: Vec<FnMethod>,
    },
    Call {
        callee: ExprRef,
        args: Vec<ExprRef>,
    },
    InstanceOf {
        class: ExprRef,
        value: ExprRef,
    },
}

/// The metadata a `(var x)` reflects: an expression of the artifact, or the
/// metadata expression an earlier namespace's global had when this namespace
/// began, which the var form shares rather than copies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarMetadata {
    Expr(ExprRef),
    Global(GlobalRef),
}

/// The namespace's compile-time units and their registrations, in the
/// compilation session's order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeferredUnits {
    pub units: Vec<Unit>,
    pub registrations: Vec<Registration>,
}

/// A compile-time unit, analyzed and prepared: its IR is the namespace's
/// ([`SemanticIr`]), and what remains for the session is its JavaScript.
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    pub name: UnitName,
    /// Its definition's generation among the session's definitions of the
    /// same name: 1 for the first.
    pub generation: u32,
    /// How often it was analyzed, and whether a macro ran it (its
    /// `CompilationUse`).
    pub analyses: u32,
    pub emitted: bool,
    pub code: RelocatableCode,
    pub view: RegistrationView,
    /// The extensions visible where it was defined: how many bundles this
    /// namespace had registered before it.
    pub extension_frontier: u32,
}

/// A unit's catalog name. Declaration bundles and `:test` metadata units are
/// numbered by unit ID, so they are recorded without the number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnitName {
    /// `ns/name`, the definition's Var.
    Var(String),
    /// `declaration#N`.
    Declaration,
    /// `<definition name> :test#N`.
    Test(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Registration {
    /// A definition's compile-time root; `unit` is `None` for a definition
    /// without an initializer.
    Root {
        name: String,
        unit: Option<UnitRef>,
        test: Option<UnitRef>,
        once: bool,
        location: String,
    },
    /// A top-level declaration bundle: the Vars it defines, by `ns/name`, and
    /// the extensions it installs.
    Bundle {
        products: Vec<String>,
        unit: UnitRef,
        extensions: Vec<Extension>,
        once: bool,
        /// Analyzed with its owner rather than from its own snapshot.
        group: bool,
        location: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extension {
    pub protocol: String,
    pub selector: Option<String>,
    pub identity: ExtensionIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExtensionIdentity {
    /// `method@<source index>:<offset>`: a `defmethod` at this byte offset of
    /// this namespace's source.
    Method(u32),
    Text(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Diagnostics {
    /// The warnings the namespace's analysis reported, in the order its
    /// drain point had them before the compilation's warnings were sorted:
    /// its top-level warnings with each drained unit's after its form,
    /// then its expression warnings. A failure at a unit's charges keeps
    /// the first [`UnitCharge::warnings`] of them.
    pub warnings: Vec<Warning>,
    /// Every source macro call the analysis expanded, in expansion order,
    /// nested expansions included: the macro-origin record of the IR they
    /// produced. Compiler-owned `cljs.core` macros are part of the compiler
    /// and are not listed.
    pub expansions: Vec<MacroExpansion>,
}

/// One executed source macro call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacroExpansion {
    pub macro_namespace: String,
    pub name: String,
    /// The definition that ran ([`MacroDeclaration::generation`]).
    pub generation: u32,
    pub call: Bytes,
    pub source: SourceRef,
    pub definition: Site,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warning {
    pub kind: String,
    pub message: String,
    pub span: Bytes,
    pub source: SourceRef,
    /// True when this warning originated in the compile-time `.cljc` half of a
    /// two-file namespace.
    pub compile_half: bool,
}

/// The names an artifact's analysis generated ([`crate::generated_names`]).
/// The process-wide allocators only count up, so their numbers are recorded
/// as the window the analysis drew from, which is smaller than the names and
/// sufficient. `gensym` appends its counter to any prefix, so its number
/// does not tell spellings apart, and its names are also recorded as
/// spelled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GeneratedNames {
    /// Where the process-wide allocators stood when the analysis began.
    pub from: Counters,
    /// Where they stood when it ended, deferred units included.
    pub to: Counters,
    /// The compile-time runtime's `gensym` counter when the analysis ended:
    /// the last number it appended.
    pub gensym_to: u64,
    /// What `gensym` returned during the analysis, as UTF-16 code units.
    pub gensyms: Vec<Vec<u16>>,
}

impl GeneratedNames {
    /// The largest number a mark may hold. Larger ones, which no
    /// compilation reaches, would exhaust an allocator once reserved.
    pub const LIMIT: u64 = 1 << 48;

    /// Windows run forward and marks stay within [`Self::LIMIT`].
    pub fn validate(&self) -> Result<(), String> {
        for ((name, from), (_, to)) in self.from.each().into_iter().zip(self.to.each()) {
            if from > to {
                return Err(format!("its {name} window runs backward"));
            }
            if to > Self::LIMIT {
                return Err(format!("its {name} mark is out of range"));
            }
        }
        if self.gensym_to > Self::LIMIT {
            return Err("its gensym mark is out of range".into());
        }
        Ok(())
    }
}

/// The next number of each process-wide generated-name allocator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    /// Syntax-quote gensyms, `x__N__auto__`.
    pub syntax_quote: u64,
    /// `#()` identities, `pK__N#`.
    pub anonymous: u64,
    /// `binding__N__auto__`.
    pub binding: u64,
    /// `compiler_destructure__N__auto__`.
    pub destructure: u64,
}

impl Counters {
    /// The allocators' numbers, by name.
    pub fn each(&self) -> [(&str, u64); 4] {
        [
            ("syntax-quote", self.syntax_quote),
            ("anonymous", self.anonymous),
            ("binding", self.binding),
            ("destructure", self.destructure),
        ]
    }

    /// The larger number of each allocator.
    pub fn max(self, other: Self) -> Self {
        Self {
            syntax_quote: self.syntax_quote.max(other.syntax_quote),
            anonymous: self.anonymous.max(other.anonymous),
            binding: self.binding.max(other.binding),
            destructure: self.destructure.max(other.destructure),
        }
    }
}

/// The logical work a namespace's analysis, its deferred units included,
/// charged against its compilation's budgets (`MacroLimits` in
/// src/macro_host.rs). Installation charges the counts once, and admits the
/// artifact only where the remaining budget and the depth limits admit
/// what it recorded; otherwise the namespace is analyzed, and ordinary
/// compilation enforces the limits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Accounting {
    /// Macro expansions, the count `--macro-expansions` limits.
    pub expansions: u64,
    /// Generated nodes, the count `--macro-nodes` limits.
    pub generated_nodes: u64,
    /// The most generated nodes, from the namespace's start, that its work
    /// needed the budget to leave room for: what it generated and, at each
    /// expansion, what had been generated before it plus the largest datum
    /// it converted, since a conversion takes at most the remaining budget.
    /// At least `generated_nodes`.
    pub node_peak: u64,
    /// The expansion nesting its macro calls needed: an expansion depth
    /// limit of at least this admits them.
    pub macro_depth: u32,
    /// The analysis nesting that the code its macros generated needed.
    pub analysis_depth: u32,
    /// The nesting of deferred-unit analyses it needed, which the expansion
    /// depth limit also bounds.
    pub unit_depth: u32,
    /// The largest conversion of a compiler data reader's input or result,
    /// kept for the build statistics.
    pub conversion_peak: u64,
}

/// Reader data, owned.
#[derive(Clone, Debug, PartialEq)]
pub struct Datum {
    pub kind: DatumKind,
    pub metadata: Option<Box<Datum>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DatumKind {
    Nil,
    Boolean(bool),
    Integer(i64),
    Double(f64),
    Ratio {
        numerator: i64,
        denominator: i64,
    },
    Character(u16),
    String(Vec<u16>),
    Symbol(Option<Vec<u16>>, Vec<u16>),
    Keyword(Option<Vec<u16>>, Vec<u16>),
    Collection {
        kind: CollectionKind,
        children: Vec<Datum>,
    },
    CompilerLiteral {
        kind: CompilerLiteralKind,
        payload: Box<Datum>,
    },
}

/// Every reference an expression kind holds, for [`NamespaceArtifact::validate`].
enum Reference {
    Expr(ExprRef),
    Local(LocalRef),
    Recur(RecurRef),
    String(StringRef),
    Named(NamedRef),
    Global(GlobalRef),
    JsGlobal(JsGlobalRef),
    Lazy(LazyRef),
    Unit(UnitRef),
}

fn method_references(method: &FnMethod, visit: &mut impl FnMut(Reference)) {
    for &local in method
        .params
        .iter()
        .chain(&method.rest)
        .chain(&method.captures)
    {
        visit(Reference::Local(local));
    }
    visit(Reference::Expr(method.body));
    visit(Reference::Recur(method.target));
}

fn kind_references(kind: &ExprKind, visit: &mut impl FnMut(Reference)) {
    use ExprKind::*;
    use Reference as R;
    let exprs = |ids: &[ExprRef], visit: &mut dyn FnMut(Reference)| {
        for &id in ids {
            visit(R::Expr(id));
        }
    };
    match kind {
        Nil | Bool(_) | Number(_) | CoreFn(_) | JsArguments | LoadableType => {}
        String(id) => visit(R::String(*id)),
        Keyword(id) | Symbol(id) => visit(R::Named(*id)),
        Local(id) => visit(R::Local(*id)),
        Global(id) => visit(R::Global(*id)),
        JsGlobal(id) => visit(R::JsGlobal(*id)),
        Loadable { target, class } => {
            visit(R::Lazy(*target));
            visit(R::Expr(*class));
        }
        ReaderLiteral { items, .. }
        | List(items)
        | Vector(items)
        | Map(items)
        | Set(items)
        | LiteralMap(items)
        | LiteralSet(items)
        | Do(items) => exprs(items, visit),
        DefinitionTest { value, unit } => {
            visit(R::Expr(*value));
            visit(R::Unit(*unit));
        }
        NamespaceView { namespace, value } => {
            visit(R::String(*namespace));
            visit(R::Expr(*value));
        }
        WithMeta { value, metadata } => {
            visit(R::Expr(*value));
            visit(R::Expr(*metadata));
        }
        Var {
            value,
            symbol,
            metadata,
            ..
        } => {
            visit(R::Expr(*value));
            visit(R::Named(*symbol));
            match metadata {
                Some(VarMetadata::Expr(id)) => visit(R::Expr(*id)),
                Some(VarMetadata::Global(global)) => visit(R::Global(*global)),
                None => {}
            }
        }
        ThisAs { binding, body } => {
            visit(R::Local(*binding));
            visit(R::Expr(*body));
        }
        JsTemplate { args, .. } => exprs(args, visit),
        JsIndex { receiver, indices } => {
            visit(R::Expr(*receiver));
            exprs(indices, visit);
        }
        JsDelete { receiver, key } => {
            visit(R::Expr(*receiver));
            visit(R::Expr(*key));
        }
        QualifiedMethod { class, .. } => visit(R::Expr(*class)),
        CopyArguments(id) | WithOutStr(id) | Exists(id) | BindingExists(id) | BooleanHint(id)
        | Throw(id) | Await(id) => visit(R::Expr(*id)),
        DefProtocol {
            global, methods, ..
        } => {
            visit(R::Global(*global));
            for method in methods {
                visit(R::Global(method.global));
            }
        }
        ProtocolPredicate {
            protocol, value, ..
        } => {
            visit(R::Expr(*protocol));
            visit(R::Expr(*value));
        }
        ExtendType {
            target, methods, ..
        } => {
            visit(R::Expr(*target));
            for (_, method) in methods {
                method_references(method, visit);
            }
        }
        Reify {
            metadata,
            captures,
            methods,
        } => {
            exprs(metadata.as_slice(), visit);
            for &local in captures {
                visit(R::Local(local));
            }
            for (_, method) in methods {
                method_references(method, visit);
            }
        }
        DefType {
            global,
            methods,
            layout,
            ..
        } => {
            visit(R::Global(*global));
            for &global in layout.constructor.iter().chain(&layout.map_constructor) {
                visit(R::Global(global));
            }
            for &id in layout.body.iter().chain(&layout.masks) {
                visit(R::Expr(id));
            }
            for (_, method) in methods {
                method_references(method, visit);
            }
        }
        Construct { callee, args } | Call { callee, args } => {
            visit(R::Expr(*callee));
            exprs(args, visit);
        }
        Assert {
            test,
            message,
            form,
        } => {
            visit(R::Expr(*test));
            exprs(message.as_slice(), visit);
            visit(R::String(*form));
        }
        Def {
            global, init, test, ..
        } => {
            visit(R::Global(*global));
            for &id in init.iter().chain(test) {
                visit(R::Expr(id));
            }
        }
        SetGlobal { target, value } => {
            visit(R::Expr(*target));
            visit(R::Expr(*value));
        }
        Binding { bindings, body } => {
            for &(a, b) in bindings {
                visit(R::Expr(a));
                visit(R::Expr(b));
            }
            visit(R::Expr(*body));
        }
        Property { receiver, .. } => visit(R::Expr(*receiver)),
        MethodCall { receiver, args, .. } => {
            visit(R::Expr(*receiver));
            exprs(args, visit);
        }
        If { test, yes, no } => {
            for id in [test, yes, no] {
                visit(R::Expr(*id));
            }
        }
        Let { bindings, body } | LetFn { bindings, body } => {
            for &(local, init) in bindings {
                visit(R::Local(local));
                visit(R::Expr(init));
            }
            visit(R::Expr(*body));
        }
        Loop {
            target,
            bindings,
            body,
        } => {
            visit(R::Recur(*target));
            for &(local, init) in bindings {
                visit(R::Local(local));
                visit(R::Expr(init));
            }
            visit(R::Expr(*body));
        }
        Recur { target, args } => {
            visit(R::Recur(*target));
            exprs(args, visit);
        }
        Try {
            body,
            catches,
            finally,
        } => {
            visit(R::Expr(*body));
            for catch in catches {
                exprs(catch.class.as_slice(), visit);
                visit(R::Local(catch.binding));
                visit(R::Expr(catch.body));
            }
            exprs(finally.as_slice(), visit);
        }
        Case {
            test,
            branches,
            default,
            ..
        } => {
            visit(R::Expr(*test));
            for &(a, b) in branches {
                visit(R::Expr(a));
                visit(R::Expr(b));
            }
            exprs(default.as_slice(), visit);
        }
        Fn { name, methods } => {
            if let Some(name) = name {
                visit(R::Local(*name));
            }
            for method in methods {
                method_references(method, visit);
            }
        }
        InstanceOf { class, value } => {
            visit(R::Expr(*class));
            visit(R::Expr(*value));
        }
    }
}

/// Check that every reference of an artifact's IR, declarations and patches,
/// or of its bodies', names an entry of their tables, with `units` units,
/// and that the expressions reach `roots` without a cycle.
fn validate_tables(
    ir: &SemanticIr,
    declarations: &Declarations,
    references: &References,
    patches: &[GlobalPatch],
    units: usize,
    roots: &[ExprRef],
    has_compile_half: bool,
) -> Result<u32, String> {
    let fits = |what: &str, index: u32, len: usize| {
        if (index as usize) < len {
            Ok(())
        } else {
            Err(format!("{what} {index} is outside its table of {len}"))
        }
    };
    let source = |source: SourceRef| match source {
        SourceRef::Own => Ok(()),
        SourceRef::Namespace(index) => fits("namespace", index, references.namespaces.len()),
    };
    let global = |global: GlobalRef| match global {
        GlobalRef::Own(index) => fits("global", index, declarations.globals.len()),
        GlobalRef::External(index) => fits("external global", index, references.globals.len()),
    };
    let expr = |id: ExprRef| fits("expression", id.0, ir.exprs.len());
    let local = |id: LocalRef| fits("local", id.0, ir.locals.len());
    let recur = |id: RecurRef| fits("recur target", id.0, ir.recur_targets.len());
    let unit = |id: UnitRef| fits("unit", id.0, units);
    let string = |id: StringRef| fits("string", id.0, ir.strings.len());
    let mut error = None;
    for (index, entry) in ir.exprs.iter().enumerate() {
        source(entry.source)?;
        if entry.compile_half && (!has_compile_half || entry.source != SourceRef::Own) {
            return Err(format!(
                "expression {index} names a compile-time half the artifact lacks"
            ));
        }
        kind_references(&entry.kind, &mut |reference| {
            let checked = match reference {
                Reference::Expr(id) => expr(id),
                Reference::Local(id) => local(id),
                Reference::Recur(id) => recur(id),
                Reference::String(id) => string(id),
                Reference::Named(id) => fits("name", id.0, ir.named_literals.len()),
                Reference::Global(id) => global(id),
                Reference::JsGlobal(id) => fits("host path", id.0, ir.js_globals.len()),
                Reference::Lazy(id) => fits("lazy target", id.0, declarations.lazy_targets.len()),
                Reference::Unit(id) => unit(id),
            };
            if let Err(message) = checked {
                error.get_or_insert(format!("expression {index}: {message}"));
            }
        });
    }
    if let Some(error) = error {
        return Err(error);
    }
    for binding in &ir.locals {
        source(binding.source)?;
    }
    for target in &ir.recur_targets {
        target.params.iter().try_for_each(|&id| local(id))?;
    }
    for literal in &ir.named_literals {
        literal.namespace.iter().try_for_each(|&id| string(id))?;
        string(literal.name)?;
    }
    roots.iter().try_for_each(|&root| expr(root))?;
    let depth = ir_depth(&ir.exprs)?;
    for entry in &declarations.globals {
        source(entry.source)?;
        entry.metadata.iter().try_for_each(|&id| expr(id))?;
    }
    for (protocol, methods) in &declarations.protocols {
        global(*protocol)?;
        methods
            .iter()
            .try_for_each(|method| global(method.global))?;
    }
    declarations
        .record_constructors
        .iter()
        .try_for_each(|&id| global(id))?;
    for &(binding, target, _) in &declarations.field_bindings {
        local(binding)?;
        recur(target)?;
    }
    declarations
        .type_methods
        .iter()
        .try_for_each(|&id| recur(id))?;
    declarations
        .macro_functions
        .iter()
        .try_for_each(|&id| expr(id))?;
    for target in &declarations.lazy_targets {
        expr(target.site)?;
        target.global.iter().try_for_each(|&id| global(id))?;
    }
    for patch in patches {
        global(patch.global)?;
        patch.metadata.iter().try_for_each(|&id| expr(id))?;
    }
    Ok(depth)
}

impl NamespaceArtifact {
    /// The header and bodies alone, which installing the bodies reads
    /// ([`crate::artifact_install::install_bodies`]).
    pub(crate) fn bodies_only(&self) -> Self {
        Self {
            header: self.header.clone(),
            declarations: Default::default(),
            ir: Default::default(),
            patches: Vec::new(),
            units: Default::default(),
            diagnostics: Default::default(),
            references: Default::default(),
            names: Default::default(),
            accounting: None,
            registry: Vec::new(),
            bodies: self.bodies.clone(),
            live: Live::default(),
        }
    }

    /// Consuming counterpart of [`Self::bodies_only`], moving `header` and
    /// `bodies` without cloning.
    pub(crate) fn into_bodies_only(self) -> Self {
        Self {
            header: self.header,
            declarations: Default::default(),
            ir: Default::default(),
            patches: Vec::new(),
            units: Default::default(),
            diagnostics: Default::default(),
            references: Default::default(),
            names: Default::default(),
            accounting: None,
            registry: Vec::new(),
            bodies: self.bodies,
            live: Live::default(),
        }
    }

    /// The longest chain of semantic IR expressions, each a child of the one
    /// before. An error when an expression reference is outside the table or
    /// the expressions form a cycle, which no analysis produces and which
    /// the compiler's recursive passes could not finish. Shared children are
    /// fine. With bodies, whose roots installation puts under the first
    /// part's placeholders, it bounds the chain by both parts' longest.
    pub fn ir_depth(&self) -> Result<u32, String> {
        let top = ir_depth(&self.ir.exprs)?;
        match &self.bodies {
            Some(bodies) => Ok(top.saturating_add(ir_depth(&bodies.ir.exprs)?)),
            None => Ok(top),
        }
    }
}

/// [`NamespaceArtifact::ir_depth`] of `exprs`.
fn ir_depth(exprs: &[Expr]) -> Result<u32, String> {
    {
        let count = exprs.len();
        // The children of expression `i` are `targets[offsets[i]..offsets[i + 1]]`.
        let mut offsets = Vec::with_capacity(count + 1);
        let mut targets = Vec::new();
        offsets.push(0u32);
        for (index, entry) in exprs.iter().enumerate() {
            let mut outside = None;
            kind_references(&entry.kind, &mut |reference| {
                if let Reference::Expr(child) = reference {
                    if (child.0 as usize) < count {
                        targets.push(child.0);
                    } else {
                        outside.get_or_insert(child.0);
                    }
                }
            });
            if let Some(child) = outside {
                return Err(format!(
                    "expression {index}: expression {child} is outside its table of {count}"
                ));
            }
            offsets.push(targets.len() as u32);
        }
        // 0 unvisited, OPEN on the walk's path, otherwise the depth.
        const OPEN: u32 = u32::MAX;
        let mut depth = vec![0u32; count];
        let mut path: Vec<(u32, u32)> = Vec::new();
        let mut deepest = 0;
        for start in 0..count {
            if depth[start] != 0 {
                continue;
            }
            depth[start] = OPEN;
            path.push((start as u32, offsets[start]));
            while let Some((node, edge)) = path.last_mut() {
                let node = *node as usize;
                if *edge < offsets[node + 1] {
                    let child = targets[*edge as usize] as usize;
                    *edge += 1;
                    match depth[child] {
                        0 => {
                            depth[child] = OPEN;
                            path.push((child as u32, offsets[child]));
                        }
                        OPEN => return Err(format!("expression {child} contains itself")),
                        _ => {}
                    }
                } else {
                    let children = &targets[offsets[node] as usize..offsets[node + 1] as usize];
                    let own = 1 + children
                        .iter()
                        .map(|&child| depth[child as usize])
                        .max()
                        .unwrap_or(0);
                    depth[node] = own;
                    deepest = deepest.max(own);
                    path.pop();
                }
            }
        }
        Ok(deepest)
    }
}

impl NamespaceArtifact {
    /// Check that every reference the artifact holds names an entry of its
    /// own tables, and that its expressions form no cycle, so installing it
    /// needs nothing but the artifact and the identities it names.
    pub fn validate(&self) -> Result<(), String> {
        self.validate_with_depth().map(|_| ())
    }

    /// [`Self::validate`], also returning the exact expression depth
    /// ([`Self::ir_depth`]) computed during the validation walk so callers
    /// do not walk the IR a second time.
    pub fn validate_with_depth(&self) -> Result<u32, String> {
        self.names.validate()?;
        let ir = &self.ir;
        let units = self.units.units.len();
        let has_compile_half = self.header.compile_half.is_some();
        let top_depth = validate_tables(
            ir,
            &self.declarations,
            &self.references,
            &self.patches,
            units,
            &[self.header.root],
            has_compile_half,
        )?;
        let body_depth = if let Some(bodies) = &self.bodies {
            let roots = bodies
                .placeholders
                .iter()
                .map(|&(placeholder, root)| {
                    if (placeholder.0 as usize) < ir.exprs.len() {
                        Ok(root)
                    } else {
                        Err(format!(
                            "placeholder {} is outside its table",
                            placeholder.0
                        ))
                    }
                })
                .collect::<Result<Vec<_>, String>>()?;
            validate_tables(
                &bodies.ir,
                &bodies.declarations,
                &bodies.references,
                &bodies.patches,
                units,
                &roots,
                has_compile_half,
            )?
        } else {
            0
        };
        let fits = |what: &str, index: u32, len: usize| {
            if (index as usize) < len {
                Ok(())
            } else {
                Err(format!("{what} {index} is outside its table of {len}"))
            }
        };
        let source = |source: SourceRef| match source {
            SourceRef::Own => Ok(()),
            SourceRef::Namespace(index) => {
                fits("namespace", index, self.references.namespaces.len())
            }
        };
        let unit = |id: UnitRef| fits("unit", id.0, units);
        let declarations = &self.declarations;
        // The references are in text order and do not overlap, so
        // installation can rewrite them in one pass.
        let code = |code: &RelocatableCode| {
            let mut after = 0;
            code.units.iter().try_for_each(|&((start, end), id)| {
                unit(id)?;
                if start < after {
                    return Err(format!(
                        "unit reference {start}..{end} overlaps or precedes the one before it"
                    ));
                }
                after = end;
                if start <= end && code.text.get(start as usize..end as usize).is_some() {
                    Ok(())
                } else {
                    Err(format!("unit reference {start}..{end} is outside its code"))
                }
            })
        };
        let view = |view: &RegistrationView| {
            fits(
                "view frontier",
                view.own_globals,
                declarations.globals.len() + 1,
            )?;
            Ok::<(), String>(())
        };
        for declaration in &declarations.macros {
            code(&declaration.code)?;
            view(&declaration.view)?;
        }
        for entry in &self.units.units {
            code(&entry.code)?;
            view(&entry.view)?;
        }
        for registration in &self.units.registrations {
            match registration {
                Registration::Root {
                    unit: root, test, ..
                } => {
                    root.iter().chain(test).try_for_each(|&id| unit(id))?;
                }
                Registration::Bundle { unit: bundle, .. } => unit(*bundle)?,
            }
        }
        for warning in &self.diagnostics.warnings {
            source(warning.source)?;
        }
        for expansion in &self.diagnostics.expansions {
            source(expansion.source)?;
        }
        if let Some(accounting) = &self.accounting
            && accounting.node_peak < accounting.generated_nodes
        {
            return Err("its node peak is below the nodes it generated".into());
        }
        if let Some(bodies) = &self.bodies {
            let mut previous = None;
            let mut kept = 0;
            for charge in &bodies.charges {
                if charge.unit.0 as usize >= units || previous.is_some_and(|p| p >= charge.unit.0) {
                    return Err("its bodies' charges are not of its units in order".into());
                }
                if charge.warnings < kept
                    || charge.warnings as usize > self.diagnostics.warnings.len()
                {
                    return Err("its bodies' charges keep warnings out of order".into());
                }
                previous = Some(charge.unit.0);
                kept = charge.warnings;
            }
            if self.accounting.is_some() && self.top_charges().is_none() {
                return Err("its bodies charge more than its accounting".into());
            }
        }
        self.bounds()?;
        Ok(top_depth.saturating_add(body_depth))
    }

    /// The expansions and generated nodes of [`Self::accounting`] outside
    /// [`Bodies::charges`]: what installing its first part charges. `None`
    /// without accounting, or if the bodies' charges exceed it.
    pub fn top_charges(&self) -> Option<(u64, u64)> {
        let accounting = self.accounting.as_ref()?;
        let (mut expansions, mut nodes) = (accounting.expansions, accounting.generated_nodes);
        for charge in self.bodies.iter().flat_map(|bodies| &bodies.charges) {
            for expansion in &charge.expansions {
                expansions = expansions.checked_sub(1)?;
                nodes = nodes.checked_sub(expansion.nodes)?;
            }
        }
        Some((expansions, nodes))
    }

    /// The structural bounds an artifact is held to besides its references:
    /// its tables fit 32-bit references, its data nest at most
    /// [`Self::DATUM_DEPTH`] deep, and its warnings lie in its own source.
    fn bounds(&self) -> Result<(), String> {
        let ir = &self.ir;
        for (what, len) in [
            ("expressions", ir.exprs.len()),
            ("locals", ir.locals.len()),
            ("recur targets", ir.recur_targets.len()),
            ("strings", ir.strings.len()),
            ("names", ir.named_literals.len()),
            ("host paths", ir.js_globals.len()),
            ("globals", self.declarations.globals.len()),
            ("lazy targets", self.declarations.lazy_targets.len()),
            ("units", self.units.units.len()),
            ("external globals", self.references.globals.len()),
            ("namespaces", self.references.namespaces.len()),
        ] {
            if len > u32::MAX as usize {
                return Err(format!("its {len} {what} exceed 32-bit references"));
            }
        }
        let declarations = &self.declarations;
        for datum in declarations
            .namespace_symbol
            .iter()
            .chain(&declarations.namespace_doc)
            .chain(declarations.macros.iter().map(|m| &m.metadata))
        {
            // Iteratively, so the check itself holds any depth.
            let mut pending = vec![(datum, 1)];
            while let Some((datum, depth)) = pending.pop() {
                if depth > Self::DATUM_DEPTH {
                    return Err(format!("its data nest deeper than {}", Self::DATUM_DEPTH));
                }
                pending.extend(datum.metadata.as_deref().map(|m| (m, depth + 1)));
                match &datum.kind {
                    DatumKind::Collection { children, .. } => {
                        pending.extend(children.iter().map(|child| (child, depth + 1)));
                    }
                    DatumKind::CompilerLiteral { payload, .. } => {
                        pending.push((payload, depth + 1));
                    }
                    _ => {}
                }
            }
        }
        for warning in &self.diagnostics.warnings {
            let (start, end) = warning.span;
            if warning.source != SourceRef::Own {
                return Err("a warning is about another source".into());
            }
            let limit = if warning.compile_half {
                let Some(half) = &self.header.compile_half else {
                    return Err("a warning names a compile-time half the artifact lacks".into());
                };
                half.source_length
            } else {
                self.header.source_length
            };
            if start > end || end > limit {
                return Err(format!("warning span {start}..{end} is outside its source"));
            }
        }
        Ok(())
    }

    /// How deep an artifact's data may nest: well past what the reader
    /// (128) and the form bridges (128) produce.
    pub const DATUM_DEPTH: usize = 1024;

    /// An estimate of the bytes the artifact owns, for `--stats`.
    pub fn approximate_bytes(&self) -> usize {
        use std::mem::size_of;
        let text = |s: &String| s.len();
        let code =
            |c: &RelocatableCode| c.text.len() + c.units.len() * size_of::<(Bytes, UnitRef)>();
        let ir = &self.ir;
        let mut bytes = size_of::<Self>()
            + self
                .header
                .compile_half
                .as_deref()
                .map_or(0, |half| size_of::<CompileHalfHeader>() + half.path.len())
            + self
                .names
                .gensyms
                .iter()
                .map(|name| 2 * name.len())
                .sum::<usize>()
            + ir.exprs.len() * size_of::<Expr>()
            + ir.locals
                .iter()
                .map(|l| size_of::<LocalBinding>() + l.name.len())
                .sum::<usize>()
            + ir.recur_targets.len() * size_of::<RecurTarget>()
            + ir.strings
                .iter()
                .map(|s| s.len() * 2 + size_of::<Vec<u16>>())
                .sum::<usize>()
            + ir.named_literals.len() * size_of::<NamedLiteral>()
            + self
                .declarations
                .globals
                .iter()
                .map(|g| size_of::<Global>() + g.namespace.len() + g.name.len())
                .sum::<usize>()
            + self
                .references
                .globals
                .iter()
                .map(|g| size_of::<ExternalGlobal>() + g.namespace.len() + g.name.len())
                .sum::<usize>()
            + self.references.namespaces.iter().map(text).sum::<usize>()
            + self
                .diagnostics
                .warnings
                .iter()
                .map(|w| size_of::<Warning>() + w.message.len())
                .sum::<usize>();
        for expr in &ir.exprs {
            kind_references(&expr.kind, &mut |_| bytes += size_of::<u32>());
        }
        bytes += self
            .declarations
            .macros
            .iter()
            .map(|m| code(&m.code))
            .sum::<usize>();
        bytes += self
            .units
            .units
            .iter()
            .map(|u| size_of::<Unit>() + code(&u.code))
            .sum::<usize>();
        bytes += self.units.registrations.len() * size_of::<Registration>();
        bytes
    }

    /// A readable listing of every section, for debugging and tests.
    pub fn describe(&self) -> String {
        let mut out = String::new();
        let h = &self.header;
        writeln!(out, "artifact {}", h.namespace).unwrap();
        writeln!(out, "[header]").unwrap();
        writeln!(
            out,
            "path {} length {} extension {:?} reader-conditionals {} entry {} root {}",
            h.path, h.source_length, h.extension, h.reader_conditionals, h.entry, h.root.0
        )
        .unwrap();
        if let Some(half) = &h.compile_half {
            writeln!(
                out,
                "compile-half {} length {} extension {:?}",
                half.path, half.source_length, half.extension
            )
            .unwrap();
        }
        writeln!(out, "policy {:?}", h.policy).unwrap();
        if let Some(name) = &h.source_name {
            writeln!(out, "source-name {name}").unwrap();
        }
        let d = &self.declarations;
        writeln!(out, "[declarations]").unwrap();
        for (index, global) in d.globals.iter().enumerate() {
            writeln!(
                out,
                "global {index} {}/{} {:?} metadata {:?} span {:?} source {:?} private {:?} function {} binding {:?}",
                global.namespace,
                global.name,
                global.flags,
                global.metadata.map(|e| e.0),
                global.span,
                global.source,
                global.private,
                global.function,
                global.binding
            )
            .unwrap();
        }
        for (protocol, methods) in &d.protocols {
            writeln!(out, "protocol {protocol:?} {methods:?}").unwrap();
        }
        for global in &d.record_constructors {
            writeln!(out, "record-constructor {global:?}").unwrap();
        }
        for field in &d.field_bindings {
            writeln!(out, "field {field:?}").unwrap();
        }
        for target in &d.type_methods {
            writeln!(out, "type-method {}", target.0).unwrap();
        }
        for expr in &d.macro_functions {
            writeln!(out, "macro-function {}", expr.0).unwrap();
        }
        for m in &d.macros {
            writeln!(
                out,
                "macro {} generation {} definition {}@{:?} view {:?} code {} bytes units {:?}",
                m.name,
                m.generation,
                m.definition.source,
                m.definition.bytes,
                m.view,
                m.code.text.len(),
                m.code.units
            )
            .unwrap();
            writeln!(out, "  metadata {}", describe_datum(&m.metadata)).unwrap();
        }
        writeln!(out, "aliases {:?}", d.aliases).unwrap();
        writeln!(out, "requires {:?}", d.requires).unwrap();
        writeln!(out, "refers {:?}", d.refers).unwrap();
        writeln!(out, "excludes {:?}", d.excludes).unwrap();
        writeln!(out, "js-refers {:?}", d.js_refers).unwrap();
        writeln!(out, "reader-context {:?}", d.reader_context).unwrap();
        writeln!(out, "imports {:?}", d.imports).unwrap();
        writeln!(out, "renames {:?}", d.renames).unwrap();
        writeln!(out, "namespace-imports {:?}", d.namespace_imports).unwrap();
        if let Some(symbol) = &d.namespace_symbol {
            writeln!(out, "namespace-symbol {}", describe_datum(symbol)).unwrap();
        }
        if let Some(doc) = &d.namespace_doc {
            writeln!(out, "namespace-doc {}", describe_datum(doc)).unwrap();
        }
        for (index, target) in d.lazy_targets.iter().enumerate() {
            writeln!(
                out,
                "lazy-target {index} site {} namespace {} global {:?}",
                target.site.0, target.namespace, target.global
            )
            .unwrap();
        }
        writeln!(out, "[ir]").unwrap();
        let ir = &self.ir;
        for (index, expr) in ir.exprs.iter().enumerate() {
            writeln!(
                out,
                "expr {index} {:?} {:?} {:?} {:?}",
                expr.kind, expr.span, expr.context, expr.source
            )
            .unwrap();
        }
        for (index, local) in ir.locals.iter().enumerate() {
            writeln!(
                out,
                "local {index} {} {:?} {:?}",
                local.name, local.span, local.source
            )
            .unwrap();
        }
        for (index, target) in ir.recur_targets.iter().enumerate() {
            writeln!(out, "recur-target {index} {target:?}").unwrap();
        }
        for (index, string) in ir.strings.iter().enumerate() {
            writeln!(out, "string {index} {:?}", String::from_utf16_lossy(string)).unwrap();
        }
        for (index, literal) in ir.named_literals.iter().enumerate() {
            writeln!(
                out,
                "name {index} {:?} {}",
                literal.namespace.map(|s| s.0),
                literal.name.0
            )
            .unwrap();
        }
        for (index, path) in ir.js_globals.iter().enumerate() {
            writeln!(out, "host-path {index} {}", path.join(".")).unwrap();
        }
        writeln!(out, "[patches]").unwrap();
        for patch in &self.patches {
            writeln!(
                out,
                "patch {:?} {:?} metadata {:?}",
                patch.global,
                patch.flags,
                patch.metadata.map(|e| e.0)
            )
            .unwrap();
        }
        writeln!(out, "[deferred-units]").unwrap();
        for (index, unit) in self.units.units.iter().enumerate() {
            writeln!(
                out,
                "unit {index} {:?} generation {} analyses {} emitted {} frontier {} view {:?} code {} bytes units {:?}",
                unit.name,
                unit.generation,
                unit.analyses,
                unit.emitted,
                unit.extension_frontier,
                unit.view,
                unit.code.text.len(),
                unit.code.units
            )
            .unwrap();
        }
        for registration in &self.units.registrations {
            writeln!(out, "registration {registration:?}").unwrap();
        }
        writeln!(out, "[diagnostics]").unwrap();
        for warning in &self.diagnostics.warnings {
            writeln!(
                out,
                "warning {} {:?} {:?}: {}",
                warning.kind, warning.span, warning.source, warning.message
            )
            .unwrap();
        }
        for expansion in &self.diagnostics.expansions {
            writeln!(
                out,
                "expansion {}/{} generation {} call {:?} {:?} definition {}@{:?}",
                expansion.macro_namespace,
                expansion.name,
                expansion.generation,
                expansion.call,
                expansion.source,
                expansion.definition.source,
                expansion.definition.bytes
            )
            .unwrap();
        }
        writeln!(out, "[references]").unwrap();
        for (index, namespace) in self.references.namespaces.iter().enumerate() {
            writeln!(out, "namespace {index} {namespace}").unwrap();
        }
        for (index, global) in self.references.globals.iter().enumerate() {
            writeln!(
                out,
                "external {index} {}/{} declared {} private {:?} function {}",
                global.namespace, global.name, global.declared, global.private, global.function
            )
            .unwrap();
        }
        writeln!(out, "[names]").unwrap();
        for ((name, from), (_, to)) in self.names.from.each().into_iter().zip(self.names.to.each())
        {
            writeln!(out, "{name} {from}..{to}").unwrap();
        }
        let gensyms = self
            .names
            .gensyms
            .iter()
            .map(|name| String::from_utf16_lossy(name))
            .collect::<Vec<_>>();
        writeln!(out, "gensym ..{} {gensyms:?}", self.names.gensym_to).unwrap();
        writeln!(out, "[accounting]").unwrap();
        match &self.accounting {
            Some(a) => writeln!(
                out,
                "expansions {} nodes {} peak {} conversion {} depths macro {} analysis {} unit {}",
                a.expansions,
                a.generated_nodes,
                a.node_peak,
                a.conversion_peak,
                a.macro_depth,
                a.analysis_depth,
                a.unit_depth
            ),
            None => writeln!(out, "not recorded"),
        }
        .unwrap();
        if let Some(bodies) = &self.bodies {
            let d = &bodies.declarations;
            writeln!(out, "[bodies]").unwrap();
            writeln!(
                out,
                "exprs {} placeholders {:?}",
                bodies.ir.exprs.len(),
                bodies.placeholders
            )
            .unwrap();
            for (index, global) in d.globals.iter().enumerate() {
                writeln!(
                    out,
                    "global {index} {}/{} {:?}",
                    global.namespace, global.name, global.flags
                )
                .unwrap();
            }
            writeln!(out, "protocols {:?}", d.protocols).unwrap();
            writeln!(
                out,
                "records {:?} fields {:?} methods {:?}",
                d.record_constructors, d.field_bindings, d.type_methods
            )
            .unwrap();
            writeln!(out, "lazy {:?}", d.lazy_targets).unwrap();
            writeln!(out, "patches {:?}", bodies.patches).unwrap();
            writeln!(out, "references {:?}", bodies.references).unwrap();
            for charge in &bodies.charges {
                writeln!(
                    out,
                    "charges unit {} keeping {} warnings {:?}",
                    charge.unit.0, charge.warnings, charge.expansions
                )
                .unwrap();
            }
        }
        out
    }
}

/// Reader data printed as source, with metadata in `^{...}` prefixes.
pub fn describe_datum(datum: &Datum) -> String {
    let mut out = String::new();
    write_datum(&mut out, datum);
    out
}

fn write_datum(out: &mut String, datum: &Datum) {
    if let Some(metadata) = &datum.metadata {
        out.push('^');
        write_datum(out, metadata);
        out.push(' ');
    }
    let name = |namespace: &Option<Vec<u16>>, name: &[u16]| match namespace {
        Some(namespace) => format!(
            "{}/{}",
            String::from_utf16_lossy(namespace),
            String::from_utf16_lossy(name)
        ),
        None => String::from_utf16_lossy(name),
    };
    match &datum.kind {
        DatumKind::Nil => out.push_str("nil"),
        DatumKind::Boolean(value) => write!(out, "{value}").unwrap(),
        DatumKind::Integer(value) => write!(out, "{value}").unwrap(),
        DatumKind::Double(value) => write!(out, "{value:?}").unwrap(),
        DatumKind::Ratio {
            numerator,
            denominator,
        } => write!(out, "{numerator}/{denominator}").unwrap(),
        DatumKind::Character(value) => write!(out, "\\u{value:04x}").unwrap(),
        DatumKind::String(value) => write!(out, "{:?}", String::from_utf16_lossy(value)).unwrap(),
        DatumKind::Symbol(namespace, symbol) => out.push_str(&name(namespace, symbol)),
        DatumKind::Keyword(namespace, keyword) => {
            out.push(':');
            out.push_str(&name(namespace, keyword));
        }
        DatumKind::Collection { kind, children } => {
            let (open, close) = match kind {
                CollectionKind::List => ("(", ")"),
                CollectionKind::AnonymousFn => ("#(", ")"),
                CollectionKind::Vector => ("[", "]"),
                CollectionKind::Map => ("{", "}"),
                CollectionKind::Set => ("#{", "}"),
            };
            out.push_str(open);
            for (index, child) in children.iter().enumerate() {
                if index > 0 {
                    out.push(' ');
                }
                write_datum(out, child);
            }
            out.push_str(close);
        }
        DatumKind::CompilerLiteral { kind, payload } => {
            write!(out, "#light-cljs/{kind:?} ").unwrap();
            write_datum(out, payload);
        }
    }
}

// An artifact can move to another thread, as a store writer would need, so
// it holds no `Rc`; and it owns its data, so it borrows nothing.
const _: () = {
    const fn owned<T: Send + Sync + 'static>() {}
    owned::<NamespaceArtifact>();
};
