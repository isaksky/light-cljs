//! Compiler-owned macro requests and configuration. JavaScript expansion uses owned forms.
use std::collections::{HashMap, HashSet};

use crate::analyzer::ExprContext;
use crate::compiler_data::{Form, Name};
use crate::compiler_names::{core_macro, is_definition_macro};

/// Compiler import metadata. Filesystem imports share ordinary runtime aliases.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MacroImport {
    pub namespace: String,
    pub alias: Option<String>,
    pub refers: Vec<String>,
}

/// How deep macro expansions may nest, which ends an expansion that
/// recurses without end. Nothing limits how many expansions a compilation
/// runs or how many form nodes they generate: a correct project reaches any
/// such count by growing, and the engine's memory limit ends a runaway one.
#[derive(Clone, Copy, Debug)]
pub struct MacroLimits {
    pub expansion_depth: usize,
}
impl Default for MacroLimits {
    fn default() -> Self {
        Self {
            expansion_depth: 64,
        }
    }
}

/// The most form nodes one conversion between the compiler and the engine
/// takes: the engine's 32-bit integer bound.
pub(crate) const CONVERSION_NODE_LIMIT: usize = i32::MAX as usize;

/// The analysis nesting allowed under a macro expansion: deeper generated
/// runtime forms are an error.
pub(crate) const GENERATED_NESTING_LIMIT: usize = 128;

thread_local! {
    /// The macro-free unit this thread analyzes, if any ([`MacroFreeUnit`]).
    static MACRO_FREE_UNIT: std::cell::RefCell<Option<MacroFreeAnalysis>> =
        const { std::cell::RefCell::new(None) };
    /// How many JavaScript macro expansions run on this thread, nested.
    static EXPANDING: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A native expansion in a macro-free unit's analysis: the nodes it
/// generated, and the operator as spelled and the span of the call, for the
/// limit error the expansion gives where the unit is charged.
#[derive(Clone, Debug)]
pub(crate) struct NativeExpansion {
    pub nodes: usize,
    pub operator: String,
    pub span: std::ops::Range<usize>,
    /// Whether this expansion ran while compiling a compiler-owned bundled
    /// library and is therefore exempt from `--macro-expansions` and
    /// `--macro-nodes` while still counting in `--stats`.
    pub exempt: bool,
}

/// What a macro-free unit's analysis would have charged to the
/// compilation, in order: a poll of the execution control at each form,
/// with the form's span, and each native expansion.
#[derive(Clone, Debug)]
pub(crate) enum UnitEvent {
    Poll(std::ops::Range<usize>),
    Expansion(NativeExpansion),
    /// A JavaScript macro's expansion in a unit a pool worker analyzed in
    /// its own engine (light-cljs-339), with the nodes it generated and
    /// the call's span, and the operator as spelled and the call's span
    /// where the analyzer expanded it ([`ExpansionSite`]), whose limit
    /// error names the operator.
    Script {
        nodes: usize,
        span: std::ops::Range<usize>,
        site: Option<(String, std::ops::Range<usize>)>,
        exempt: bool,
    },
    /// While artifacts are captured (light-cljs-374): the namespace's node
    /// budget had to leave room for this many nodes beyond those generated
    /// so far ([`WorkMarks::node_peak`]).
    Room(usize),
    /// [`WorkMarks::conversion_peak`] reached this.
    Conversion(usize),
    /// A measurement failed ([`WorkMarks::unmeasured`]).
    Unmeasured,
    /// A source macro call expanded, for the artifact's provenance.
    Captured(Box<crate::compilation_session::CapturedExpansion>),
}

/// What a recorded unit's analysis records beyond its charges: what the
/// compilation records of every analysis, which a pool worker hands to the
/// coordinator (docs/compiler-concurrency.md, "As built (light-cljs-374)").
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct UnitRecording {
    /// A dependency manifest is recorded: the analysis's observations.
    pub observe: bool,
    /// Artifacts are captured: its source macro calls and its work marks.
    pub capture: bool,
}

struct MacroFreeAnalysis {
    name: String,
    /// Whether the unit was found macro-free, so that entering an engine
    /// is a bug; a unit a worker analyzes in its own engine records only.
    forbid: bool,
    /// Whether the analysis declares a declaration bundle's own products,
    /// which the top-level pass registered in the unit's frame already
    /// ([`OwnDeclaration`]).
    declaring: bool,
    events: Vec<UnitEvent>,
    /// The macro call the analyzer expands ([`ExpansionSite`]).
    site: Option<(String, std::ops::Range<usize>)>,
    capture: bool,
    /// Whether its form polls are recorded for its charge rather than
    /// polled: not for a unit the coordinator keeps at a dispatch, which
    /// polls its own control as it runs (light-cljs-391).
    polls: bool,
    /// What the analysis observed, while a manifest is recorded.
    observations: Option<crate::dependency_manifest::ObservationLog>,
    /// Shared catalog unit IDs whose compile-time JS this recorded analysis
    /// emitted on demand, applied when its charges land in canonical order.
    emitted: Vec<usize>,
}

/// What a recorded unit's analysis recorded, in order ([`MacroFreeUnit::finish`]).
pub(crate) struct RecordedUnit {
    pub events: Vec<UnitEvent>,
    pub observations: Option<Box<crate::dependency_manifest::ObservationLog>>,
    pub emitted: Vec<usize>,
}

/// While alive, the analysis on this thread is of a unit found macro-free
/// at registration (docs/compiler-concurrency.md, "As built
/// (light-cljs-338)"): an entry into a compile-time engine, or an effect on
/// the host that a pool worker would not hand back, is a bug in the
/// eligibility check and panics with the unit named
/// ([`forbid_engine_entry`]); and its polls and native expansions are
/// recorded instead of charged ([`record_poll`], [`record_native_expansion`]),
/// which [`Self::finish`] returns. It holds the recording it interrupts,
/// if any, which it restores when it finishes or drops: a held unit
/// demanded while another unit is recorded is recorded on its own
/// (light-cljs-442).
pub(crate) struct MacroFreeUnit(Option<Option<MacroFreeAnalysis>>);
impl MacroFreeUnit {
    /// Record the analysis of unit `name` on this thread; with `forbid`, it
    /// was found macro-free and must not enter an engine. `recording` is
    /// what the compilation records of it beyond its charges.
    pub(crate) fn enter(name: String, forbid: bool, recording: UnitRecording, polls: bool) -> Self {
        Self(Some(MACRO_FREE_UNIT.with(|unit| {
            unit.replace(Some(MacroFreeAnalysis {
                name,
                forbid,
                declaring: false,
                polls,
                events: Vec::new(),
                site: None,
                capture: recording.capture,
                observations: recording.observe.then(Default::default),
                emitted: Vec::new(),
            }))
        })))
    }
    /// Whether this thread records a unit's analysis, whose nested demands
    /// it then records too, in their place.
    pub(crate) fn active() -> bool {
        MACRO_FREE_UNIT.with(|unit| unit.borrow().is_some())
    }
    /// Temporarily pause any active unit recording (e.g., while lazily
    /// compiling process-wide bootstrap macros); restores it on drop.
    pub(crate) fn suspend() -> Self {
        Self(Some(MACRO_FREE_UNIT.with(|unit| unit.replace(None))))
    }
    /// What the analysis recorded, in order.
    pub(crate) fn finish(mut self) -> RecordedUnit {
        let previous = self.0.take().flatten();
        let analysis = MACRO_FREE_UNIT.with(|unit| unit.replace(previous));
        let (events, observations, emitted) =
            analysis.map_or_else(Default::default, |a| (a.events, a.observations, a.emitted));
        RecordedUnit {
            events,
            observations: observations.map(Box::new),
            emitted,
        }
    }
    /// Whether this thread records a unit's analysis for a compilation that
    /// captures artifacts, or `None` if it records none.
    pub(crate) fn captures() -> Option<bool> {
        MACRO_FREE_UNIT.with(|unit| unit.borrow().as_ref().map(|analysis| analysis.capture))
    }
}
/// Log an observation for the dependency manifest in the unit this thread
/// records, if it records one: `record` back if it does not, for the
/// compilation's log. A unit recorded while no manifest is, logs nothing.
pub(crate) fn record_observation<F>(record: F) -> Option<F>
where
    F: FnOnce(&mut crate::dependency_manifest::ObservationLog),
{
    MACRO_FREE_UNIT.with(|unit| match &mut *unit.borrow_mut() {
        Some(analysis) => {
            if let Some(log) = &mut analysis.observations {
                record(log);
            }
            None
        }
        None => Some(record),
    })
}
/// Add `log`, what the coordinator recorded of a `light.build` request it
/// answered for this thread, to the unit this thread records.
pub(crate) fn record_observations(log: crate::dependency_manifest::ObservationLog) {
    MACRO_FREE_UNIT.with(|unit| {
        if let Some(analysis) = &mut *unit.borrow_mut()
            && let Some(observations) = &mut analysis.observations
        {
            observations.absorb(log);
        }
    });
}
/// Record that this recorded analysis emitted deferred unit `id` at compile
/// time, deferring `Unit::emitted` until the analysis is charged in canonical
/// order. Returns `false` when no unit/overlay recording is active.
pub(crate) fn record_emitted(id: usize) -> bool {
    MACRO_FREE_UNIT.with(|unit| match &mut *unit.borrow_mut() {
        Some(analysis) => {
            if !analysis.emitted.contains(&id) {
                analysis.emitted.push(id);
            }
            true
        }
        None => false,
    })
}
/// Record `event`, one of the capture's, in the unit this thread records
/// for a capturing compilation: whether this thread records a unit.
fn record_capture(event: impl FnOnce() -> UnitEvent) -> bool {
    MACRO_FREE_UNIT.with(|unit| match &mut *unit.borrow_mut() {
        Some(analysis) => {
            if analysis.capture {
                analysis.events.push(event());
            }
            true
        }
        None => false,
    })
}
impl Drop for MacroFreeUnit {
    fn drop(&mut self) {
        if let Some(previous) = self.0.take() {
            MACRO_FREE_UNIT.with(|unit| *unit.borrow_mut() = previous);
        }
    }
}
/// Panic if this thread analyzes a macro-free unit: `what` reached the
/// macro host.
pub(crate) fn forbid_engine_entry(what: &str) {
    MACRO_FREE_UNIT.with(|unit| {
        if let Some(analysis) = &*unit.borrow()
            && analysis.forbid
        {
            panic!(
                "compile unit {} was dispatched as macro-free, but its analysis reached the macro host ({what}): the eligibility check is wrong",
                analysis.name
            );
        }
    });
}
/// While alive, the analysis on this thread declares the products of the
/// declaration bundle it analyzes (a type's or a protocol's names), which
/// the bundle's registration put in the unit's frame already: registering
/// them again there changes only that frame, so a macro-free bundle may
/// (light-cljs-428). Any other definition still panics in a macro-free
/// unit ([`forbid_engine_entry`]).
pub(crate) struct OwnDeclaration(bool);
impl OwnDeclaration {
    pub(crate) fn enter() -> Self {
        Self(MACRO_FREE_UNIT.with(|unit| {
            unit.borrow_mut()
                .as_mut()
                .is_some_and(|analysis| !std::mem::replace(&mut analysis.declaring, true))
        }))
    }
}
impl Drop for OwnDeclaration {
    fn drop(&mut self) {
        if self.0 {
            MACRO_FREE_UNIT.with(|unit| {
                if let Some(analysis) = &mut *unit.borrow_mut() {
                    analysis.declaring = false;
                }
            });
        }
    }
}
/// [`forbid_engine_entry`] for registering a Var, unless the analysis
/// declares its bundle's own products ([`OwnDeclaration`]).
fn forbid_definition() {
    if !MACRO_FREE_UNIT.with(|unit| unit.borrow().as_ref().is_some_and(|a| a.declaring)) {
        forbid_engine_entry("a nested definition");
    }
}
/// The diagnostic for the expansion `origin` that failed with `error`: the
/// call's location, the macro, the error, and where the macro and the
/// helpers it called are defined.
pub(crate) fn expansion_failure(
    origin: &crate::compiler_data::ExpansionOrigin,
    error: impl std::fmt::Display,
) -> String {
    let location = crate::compiler_data::DiagnosticLocation::from_span(&origin.call);
    let mut message = format!(
        "{}:{}:{}: macro {}/{}: {}",
        location.source,
        location.line,
        location.column,
        String::from_utf16_lossy(origin.macro_name.namespace().unwrap_or(&[])),
        String::from_utf16_lossy(origin.macro_name.name()),
        error
    );
    if let Some(definition) = &origin.definition {
        let d = crate::compiler_data::DiagnosticLocation::from_span(definition);
        message.push_str(&format!(
            "; definition {}:{}:{}",
            d.source, d.line, d.column
        ));
    }
    for helper in &origin.helpers {
        message.push_str(&format!(
            "; helper {}/{}",
            String::from_utf16_lossy(helper.namespace().unwrap_or(&[])),
            String::from_utf16_lossy(helper.name())
        ));
    }
    message
}
/// Record a native expansion if this thread analyzes a macro-free unit.
pub(crate) fn record_native_expansion(expansion: impl FnOnce() -> NativeExpansion) {
    MACRO_FREE_UNIT.with(|unit| {
        if let Some(analysis) = &mut *unit.borrow_mut() {
            analysis.events.push(UnitEvent::Expansion(expansion()));
        }
    });
}
/// Record a JavaScript macro's expansion if this thread records a unit's
/// analysis.
pub(crate) fn record_script_expansion(
    nodes: usize,
    exempt: bool,
    span: impl FnOnce() -> std::ops::Range<usize>,
) {
    MACRO_FREE_UNIT.with(|unit| {
        if let Some(analysis) = &mut *unit.borrow_mut() {
            analysis.events.push(UnitEvent::Script {
                nodes,
                span: span(),
                site: analysis.site.clone(),
                exempt,
            });
        }
    });
}
/// While alive, the analyzer expands the macro call `operator` (as
/// spelled) spanning `span` on this thread, whose limit errors it reports
/// as `while expanding operator: ...` at that span; a recorded JavaScript
/// expansion keeps it, so that its charge fails with the same error
/// ([`UnitEvent::Script`]). It records nothing unless this thread records
/// a unit's analysis.
pub(crate) struct ExpansionSite(Option<Option<(String, std::ops::Range<usize>)>>);
impl ExpansionSite {
    pub(crate) fn enter(operator: &str, span: &std::ops::Range<usize>) -> Self {
        Self(MACRO_FREE_UNIT.with(|unit| {
            unit.borrow_mut()
                .as_mut()
                .map(|analysis| analysis.site.replace((operator.to_owned(), span.clone())))
        }))
    }
}
impl Drop for ExpansionSite {
    fn drop(&mut self) {
        if let Some(previous) = self.0.take() {
            MACRO_FREE_UNIT.with(|unit| {
                if let Some(analysis) = &mut *unit.borrow_mut() {
                    analysis.site = previous;
                }
            });
        }
    }
}
/// Record a poll at a form spanning `span` if this thread analyzes a
/// macro-free unit, which then does not poll: whether it recorded one.
pub(crate) fn record_poll(span: impl FnOnce() -> std::ops::Range<usize>) -> bool {
    MACRO_FREE_UNIT.with(|unit| match &mut *unit.borrow_mut() {
        Some(analysis) if analysis.polls => {
            analysis.events.push(UnitEvent::Poll(span()));
            true
        }
        _ => false,
    })
}

/// High-water marks of a compilation's logical work, shared by its analysis
/// frames like the expansion and node counters, which namespace capture
/// reads as each namespace's accounting (docs/compiler-cache.md, "Loading,
/// diagnostics, and storage"). Each depth is the value a limit check
/// compared, plus one, so a namespace that needs a depth of `n` is admitted
/// by a limit of at least `n`, and one that checked none needs nothing.
#[derive(Default)]
pub(crate) struct WorkMarks {
    /// The most generated nodes the budget had to leave room for: the
    /// nodes generated before an expansion plus the largest form one of its
    /// conversions took, which the remaining budget bounds as well.
    pub node_peak: std::cell::Cell<usize>,
    /// [`MacroLimits::expansion_depth`] as the analyzer checks it.
    pub macro_depth: std::cell::Cell<usize>,
    /// [`GENERATED_NESTING_LIMIT`].
    pub analysis_depth: std::cell::Cell<usize>,
    /// [`MacroLimits::expansion_depth`] as the session checks nested
    /// deferred-unit analyses.
    pub unit_depth: std::cell::Cell<usize>,
    /// The expansions installed artifacts charged, which count against
    /// [`MacroLimits::expansions`] but were not executed.
    pub charged_expansions: std::cell::Cell<usize>,
    /// The largest conversion of a compiler data reader's input or result:
    /// these take at most [`MacroLimits::generated_nodes`] each, not what is
    /// left of it.
    pub conversion_peak: std::cell::Cell<usize>,
    /// Whether expansions measure their conversions for `node_peak`, which
    /// only a capturing compilation needs.
    pub measuring: std::cell::Cell<bool>,
    /// A measurement failed, so the namespace's accounting is not recorded
    /// and its artifact is never installed.
    pub unmeasured: std::cell::Cell<bool>,
}

/// Maximum number of large environment entries whose node counts are kept
/// across units on one isolate ([`WorkCache::environment_nodes`]).
const WORK_SIZE_CACHE_CAP: usize = 16;

/// Pending per-unit capture preparation executed lazily on the unit's first
/// entry into the compile-time macro engine, so units that never enter the
/// engine perform zero engine round-trips for gensym or namespace capture.
pub(crate) struct PendingUnitCapture {
    pub(crate) on_worker: bool,
    pub(crate) logs_gensyms: bool,
    pub(crate) logs_namespaces: bool,
    pub(crate) pooled: bool,
    pub(crate) session: Option<std::rc::Rc<crate::compilation_session::CompilationSession>>,
    pub(crate) gensym_error: bool,
    pub(crate) namespace_error: bool,
    pub(crate) entered: bool,
}

/// Persistent per-engine/per-isolate caches kept across units while per-unit
/// [`WorkMarks`] counters reset (light-cljs-1102).
#[derive(Default)]
pub(crate) struct WorkCache {
    /// The macro evaluator's `takeEncodePeak` ([`take_encode_peak`]).
    pub(crate) encode_peak: std::cell::Cell<Option<crate::evaluator::ValueId>>,
    /// Whether `encode.peak` on this isolate is already `<= 1` (left by the
    /// last outermost `take_encode_peak` or an empty `takeNamespaces` export),
    /// so the next outermost expansion can skip pre-resetting it.
    pub(crate) encode_peak_clean: std::cell::Cell<bool>,
    /// Cached per-isolate `takeNamespaces(true)` / `takeNamespaces()` wrapper
    /// handles returning `null` when empty.
    pub(crate) take_namespaces_pooled: std::cell::Cell<Option<crate::evaluator::ValueId>>,
    pub(crate) take_namespaces_unpooled: std::cell::Cell<Option<crate::evaluator::ValueId>>,
    /// The node counts of recent large environment entries, by identity, most
    /// recently used last; holding the datum keeps its address from being
    /// reused.
    sizes: std::cell::RefCell<Vec<(usize, crate::compiler_data::Datum, usize)>>,
    /// Whether this isolate's runtime has already enabled permanent
    /// `__lightGensym` logging via a one-time `takeGensyms()` call.
    pub(crate) gensym_log_enabled: std::cell::Cell<bool>,
    /// The `pooled` mode currently active on this isolate's `namespaceLog`
    /// (`None` until initialized or after an error/reset).
    pub(crate) namespace_pool_mode: std::cell::Cell<Option<bool>>,
    /// Lazy pre-entry capture hook for the currently executing recorded unit.
    pub(crate) pending_capture: std::cell::RefCell<Option<PendingUnitCapture>>,
}

/// RAII guard for [`WorkCache::pending_capture`]: clears the pending slot on
/// drop and invalidates `namespace_pool_mode` if unwinding after engine entry.
pub(crate) struct PendingCaptureGuard {
    cache: std::rc::Rc<WorkCache>,
    active: bool,
}

impl PendingCaptureGuard {
    pub(crate) fn install(cache: std::rc::Rc<WorkCache>, pending: PendingUnitCapture) -> Self {
        *cache.pending_capture.borrow_mut() = Some(pending);
        Self {
            cache,
            active: true,
        }
    }

    pub(crate) fn finish(mut self) -> Option<PendingUnitCapture> {
        self.active = false;
        self.cache.pending_capture.borrow_mut().take()
    }
}

impl Drop for PendingCaptureGuard {
    fn drop(&mut self) {
        if self.active
            && let Some(pending) = self.cache.pending_capture.borrow_mut().take()
            && pending.entered
        {
            self.cache.namespace_pool_mode.set(None);
        }
    }
}

impl WorkCache {
    pub(crate) fn environment_nodes(&self, environment: &crate::compiler_data::Datum) -> usize {
        use crate::compiler_data::DatumKind;
        let DatumKind::Collection { children, .. } = environment.kind() else {
            return WorkMarks::nodes(environment);
        };
        if environment.metadata().is_some() {
            return WorkMarks::nodes(environment);
        }
        let mut sizes = self.sizes.borrow_mut();
        let mut count = 1;
        for child in children {
            let identity = child.identity();
            let hit = sizes.iter().rposition(|(id, _, _)| *id == identity);
            count += match hit {
                Some(pos) => {
                    let size = sizes[pos].2;
                    let last = sizes.len() - 1;
                    if pos != last {
                        let entry = sizes.remove(pos);
                        sizes.push(entry);
                    }
                    size
                }
                None => {
                    let size = WorkMarks::nodes(child);
                    if size >= 64 {
                        if sizes.len() == WORK_SIZE_CACHE_CAP {
                            sizes.remove(0);
                        }
                        sizes.push((identity, child.clone(), size));
                    }
                    size
                }
            };
        }
        count
    }

    pub(crate) fn clear_engine_state(&self) {
        self.encode_peak.set(None);
        self.encode_peak_clean.set(false);
        self.take_namespaces_pooled.set(None);
        self.take_namespaces_unpooled.set(None);
        self.gensym_log_enabled.set(false);
        self.namespace_pool_mode.set(None);
    }

    pub(crate) fn take_namespaces_handle(
        &self,
        pooled: bool,
    ) -> &std::cell::Cell<Option<crate::evaluator::ValueId>> {
        if pooled {
            &self.take_namespaces_pooled
        } else {
            &self.take_namespaces_unpooled
        }
    }
}

/// The compilation's counters where a namespace's work began
/// ([`MacroHost::begin_namespace_work`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct WorkStart {
    pub expansions: usize,
    pub generated_nodes: usize,
}

/// Reset the JavaScript side's `encode.peak` before an outermost expansion
/// without decoding the discarded return value through `export_form`.
fn reset_encode_peak(
    evaluator: &dyn crate::evaluator::MacroEvaluator,
    cached: &std::cell::Cell<Option<crate::evaluator::ValueId>>,
) -> bool {
    #[cfg(light_bbp)]
    if let Some(engine) = evaluator.goose() {
        engine.take_encode_peak();
        return true;
    }
    let reset = |function| -> Result<(), crate::evaluator::EvalError> {
        let value = evaluator.call(function, &[])?;
        let _ = evaluator.release(value);
        Ok(())
    };
    if let Some(function) = cached.get()
        && reset(function).is_ok()
    {
        return true;
    }
    let Ok(function) = evaluator.evaluate_unit("rt => rt.compilerForms.takeEncodePeak") else {
        return false;
    };
    cached.set(Some(function));
    reset(function).is_ok()
}

/// The most nodes that any encoding of compile-time data on `evaluator`
/// counted since the last call, which the JavaScript side of
/// a conversion counts per sequence cell and lazy realization step, so a
/// lazy or wide result costs more than the nodes it exports (the
/// compile-time runtime's `takeEncodePeak`, written by build.rs). The
/// function is evaluated once per JavaScript session and kept in `cached`.
/// None if it cannot be read.
fn take_encode_peak(
    evaluator: &dyn crate::evaluator::MacroEvaluator,
    cached: &std::cell::Cell<Option<crate::evaluator::ValueId>>,
) -> Option<usize> {
    use crate::compiler_data::{Datum, DatumKind};
    #[cfg(light_bbp)]
    if let Some(engine) = evaluator.goose() {
        return Some(engine.take_encode_peak());
    }
    let read = |function| -> Result<Option<usize>, crate::evaluator::EvalError> {
        let value = evaluator.call(function, &[])?;
        let source = crate::compiler_data::Source::new("<encode peak>", "");
        let span = source.span(0..0).expect("an empty span");
        let call = Form::from_data(
            Datum::new(DatumKind::Nil),
            span.clone(),
            crate::compiler_data::Origin::SuppliedData,
        );
        let origin = crate::compiler_data::ExpansionOrigin {
            macro_name: Name::new(None, "encode-peak"),
            call: span,
            definition: None,
            helpers: Vec::new(),
        };
        let limits = crate::form_bridge::ConversionLimits { nodes: 1, depth: 1 };
        let exported = evaluator.export_form(value, &call, origin, limits);
        let _ = evaluator.release(value);
        Ok(match exported?.data().kind() {
            DatumKind::Integer(peak) => usize::try_from(*peak).ok(),
            DatumKind::Double(peak) if *peak >= 0.0 => Some(*peak as usize),
            _ => None,
        })
    };
    // A function of another session, such as an evaluator's that was
    // replaced, is refused without running anything: evaluate it again.
    if let Some(function) = cached.get()
        && let Ok(peak) = read(function)
    {
        return peak;
    }
    let function = evaluator
        .evaluate_unit("rt => rt.compilerForms.takeEncodePeak")
        .ok()?;
    cached.set(Some(function));
    read(function).ok().flatten()
}

impl WorkMarks {
    /// Raise `mark` to `needed`.
    pub(crate) fn note(mark: &std::cell::Cell<usize>, needed: usize) {
        if needed > mark.get() {
            mark.set(needed);
        }
    }

    /// The nodes converting `data` takes: one per datum, its metadata and
    /// compiler payloads included, as the form bridges count them.
    pub(crate) fn nodes(data: &crate::compiler_data::Datum) -> usize {
        use crate::compiler_data::DatumKind;
        let mut count = 1;
        if let Some(metadata) = data.metadata() {
            count += Self::nodes(&metadata);
        }
        match data.kind() {
            DatumKind::Collection { children, .. } => {
                count += children.iter().map(Self::nodes).sum::<usize>();
            }
            DatumKind::CompilerLiteral { payload, .. } => count += Self::nodes(payload),
            _ => {}
        }
        count
    }

    /// [`Self::nodes`] of a macro environment, whose large entries (the
    /// macro inventory, the namespace and the locals) are shared by the
    /// expansions that see them, so their counts are kept by identity.
    /// The declared names the reader context of `environment` leaves out
    /// because the engine holds them already (its `:declared` `:from`,
    /// [`MacroHost::reader_environment`]): the nodes its conversion would
    /// take more in an engine that holds none. Measures count them, so that
    /// they do not depend on the engine's history, which differs by isolate
    /// (light-cljs-374).
    pub(crate) fn declared_elsewhere(environment: &crate::compiler_data::Datum) -> usize {
        use crate::compiler_data::{DataBuilder, DatumKind};
        let key = |ns, name| DataBuilder.keyword(Name::new(ns, name));
        environment
            .get(&key(Some("light-cljs"), "reader-context"))
            .ok()
            .flatten()
            .and_then(|context| context.get(&key(None, "declared")).ok().flatten())
            .and_then(|declared| declared.get(&key(None, "from")).ok().flatten())
            .and_then(|from| match from.kind() {
                DatumKind::Integer(from) => usize::try_from(*from).ok(),
                _ => None,
            })
            .unwrap_or(0)
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum SourceBindingKind {
    Value,
    Macro,
}

#[derive(PartialEq)]
struct NamespaceEnvironmentKey {
    namespace: String,
    aliases: Vec<(String, String)>,
    requires: Vec<String>,
    imports: Vec<MacroImport>,
    renames: Vec<(String, String, String)>,
    namespace_imports: Vec<(String, String)>,
    symbol: Option<usize>,
    doc: Option<usize>,
}
struct NamespaceEnvironment {
    key: NamespaceEnvironmentKey,
    data: crate::compiler_data::Datum,
    // The data owns symbol/doc, so their addresses cannot be reused while cached.
}

type LocalDescription = (String, usize, &'static str, Option<usize>);
struct LocalEnvironment {
    locals: Vec<LocalDescription>,
    // Per binding, including shadowed ones, so extending or leaving a lexical
    // scope can reuse the unchanged prefix without retaining a map per prefix.
    rows: Vec<(crate::compiler_data::Datum, crate::compiler_data::Datum)>,
    data: crate::compiler_data::Datum,
}

#[derive(PartialEq)]
struct ReaderEnvironmentKey {
    refers: Vec<(String, String, String)>,
    excludes: Vec<String>,
    generation: u64,
    from: usize,
    names: Vec<String>,
    visible: usize,
    bindings: Vec<String>,
}
struct ReaderEnvironment {
    key: ReaderEnvironmentKey,
    data: crate::compiler_data::Datum,
    /// Its `:refers`, `:excludes` and `:bindings` vectors, which the next
    /// context reuses while they are unchanged, so that the conversion of
    /// a context whose declarations alone changed refers to the vectors
    /// the engine already holds (light-cljs-427).
    parts: [crate::compiler_data::Datum; 3],
}

/// Macro configuration and compiler metadata. Each clean compilation owns a fresh
/// macro bootstrap session; reusing this host never reuses JavaScript macro roots.
///
/// A host has two parts (docs/compiler-concurrency.md, "Thread safety
/// today"). Its settings and [`MacroTables`] are sendable data, which a
/// worker receives as a [`MacroEnvironment`]; the settings stay fields of
/// the host, so that callers can set them apart. Its [`EngineBinding`] is
/// the per-thread state bound to one compile-time engine, which never
/// leaves the thread that made it. A worker builds its own host from an
/// environment and its own evaluator ([`Self::bind`]).
#[derive(Default)]
pub struct MacroHost {
    pub limits: MacroLimits,
    /// Configuration only: JS roots belong to each fresh compilation session.
    pub evaluator_options: crate::evaluator::EvaluatorOptions,
    /// Give compile-time heaps an opaque JavaScript package registry: every
    /// package, export, call and construction answers an inert stub, so the
    /// initializers that macro expansion demands (such as an extension whose
    /// target type a package builds) run without the host's packages, which
    /// only the application has.
    pub opaque_packages: bool,
    pub(crate) tables: MacroTables,
    pub(crate) engine: EngineBinding,
}

/// The sendable part of a [`MacroHost`], which a worker receives: the
/// host's settings and tables as an analysis frame sees them
/// ([`MacroHost::environment`]).
#[derive(Clone)]
pub(crate) struct MacroEnvironment {
    limits: MacroLimits,
    evaluator_options: crate::evaluator::EvaluatorOptions,
    opaque_packages: bool,
    tables: MacroTables,
}
impl MacroEnvironment {
    /// The options a worker's own engine is made with.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn evaluator_options(&self) -> &crate::evaluator::EvaluatorOptions {
        &self.evaluator_options
    }
    /// The limits the host was made with.
    pub(crate) fn limits(&self) -> &MacroLimits {
        &self.limits
    }
}

/// The layered tables of declared imports, macros and bindings, the flags
/// and the sources of the compiler data readers. They hold no engine value
/// that could be used from another thread: a source macro's function is a
/// value ID scoped to the engine that evaluated it, which another engine
/// refuses.
#[derive(Clone, Default)]
pub(crate) struct MacroTables {
    #[cfg(light_bbp)]
    pub(crate) default_bbp_worker: bool,
    #[cfg(light_bbp)]
    pub(crate) bbp_drain_assist: bool,
    #[cfg(all(test, light_bbp))]
    pub(crate) bbp_reference: bool,
    #[cfg(all(test, light_bbp))]
    bbp_conversion_limit: Option<usize>,
    data_readers: std::sync::Arc<DataReaderSources>,
    imports: crate::layered::Layered<String, Vec<MacroImport>>,
    renames: crate::layered::Layered<String, Vec<(String, String, String)>>,
    namespace_symbols: crate::layered::Layered<String, crate::compiler_data::Datum>,
    namespace_docs: crate::layered::Layered<String, crate::compiler_data::Datum>,
    /// By `namespace/name`, whether the Var is private and whether its
    /// definition is a function ([`RuntimeVar`]).
    runtime_vars: crate::layered::Layered<String, RuntimeVar>,
    namespace_imports: crate::layered::Layered<String, Vec<(String, String)>>,
    assertions_disabled: bool,
    pub(crate) interactive: bool,
    pub(crate) name_policy: Option<crate::eval_compiler::NamePolicy>,
    pub(crate) bootstrap_seed: bool,
    /// Whether the namespace or unit currently being compiled comes from a
    /// compiler-owned bundled library (`src/compiler_libraries.rs`) and is
    /// therefore exempt from `--macro-expansions` and `--macro-nodes`.
    pub(crate) budget_exempt: bool,
    pub(crate) javascript_macros:
        crate::layered::QualifiedNames<crate::compiler_bootstrap::CompiledMacro>,
    /// The names of `javascript_macros` by namespace, sorted
    /// ([`MacroHost::source_macro_names`]); change both through
    /// [`MacroHost::insert_javascript_macro`].
    macro_names: crate::layered::Layered<String, Vec<String>>,
    /// The reader bindings of `javascript_macros` by qualified name, which
    /// every reader view shares a snapshot of
    /// ([`MacroHost::register_macro_view`]); changed with both above.
    macro_bindings: crate::layered::Layered<Name, crate::compiler_reader::ResolvedBinding>,
    /// Monotonic counter for `macro_bindings` IDs so removing and re-declaring
    /// macros during watch recompiles never reuses an ID.
    next_macro_binding: usize,
    pub(crate) source_bindings: crate::layered::QualifiedNames<SourceBindingKind>,
    /// Which inventory of `javascript_macros` this is, unique in the
    /// process ([`next_macro_version`]), which a macro environment cache
    /// is made from.
    pub(crate) macro_version: u64,
    /// The compilation whose declared bindings the session holds.
    pub(crate) reader_generation: u64,
    /// The build configuration `light.build/config` answers
    /// ([`MacroHost::set_build_configuration`]).
    pub(crate) configuration: std::sync::Arc<crate::build_services::BuildConfiguration>,
}

/// One macro removed by [`MacroHost::take_namespace_macros`].
struct SavedMacroEntry {
    name: String,
    declaration: Option<crate::compiler_bootstrap::CompiledMacro>,
    binding: Option<crate::compiler_reader::ResolvedBinding>,
    source_kind: Option<SourceBindingKind>,
}

/// Macros removed from one namespace by [`MacroHost::take_namespace_macros`]
/// while a watch step recompiles it from source, kept for rollback on error.
#[derive(Default)]
pub(crate) struct SavedNamespaceMacros(Vec<SavedMacroEntry>);

/// One runtime Var removed from `MacroHost` by [`MacroHost::take_namespace_vars`].
struct SavedVarEntry {
    name: String,
    source_kind: Option<SourceBindingKind>,
    runtime_var: Option<RuntimeVar>,
}

/// Runtime Vars removed from one namespace by [`MacroHost::take_namespace_vars`]
/// while a watch or REPL reload recompiles it from source, kept for rollback on error.
#[derive(Default)]
pub(crate) struct SavedNamespaceVars {
    entries: Vec<SavedVarEntry>,
    stash: crate::compilation_session::SavedRootStash,
}

/// The per-thread part of a [`MacroHost`]: its compile-time engines, the
/// session they serve, and the caches and counters its analysis frames
/// share. Neither `Send` nor `Sync`: it is made, used and dropped on one
/// thread.
#[derive(Default)]
pub(crate) struct EngineBinding {
    #[cfg(all(test, light_bbp))]
    bbp_fixture: Option<std::sync::Arc<crate::goose_evaluator::GooseSession>>,
    /// The data-reader engine and the reader functions evaluated in it.
    data_readers: std::rc::Rc<std::cell::RefCell<DataReaderEngine>>,
    pub(crate) interactive_control: Option<crate::evaluator::ExecutionControl>,
    pub(crate) bootstrap: Option<crate::compiler_bootstrap::Bootstrap>,
    /// Deferred units visit earlier declaration frontiers in arbitrary
    /// order. Share a bounded LRU of immutable inventories across frames so
    /// a returning worker can reuse the bridge's corresponding snapshot.
    pub(crate) macro_environment:
        std::rc::Rc<std::cell::RefCell<Vec<(u64, crate::compiler_data::Datum)>>>,
    namespace_environment: std::rc::Rc<std::cell::RefCell<Option<NamespaceEnvironment>>>,
    // Shared by analysis frames, but bounded to one complete lexical view.
    local_environment: std::rc::Rc<std::cell::RefCell<Option<LocalEnvironment>>>,
    reader_environment: std::rc::Rc<std::cell::RefCell<Option<ReaderEnvironment>>>,
    /// The sizes of the environment collections core macro expansions
    /// last checked for elision, by identity (`crate::compiler_bootstrap`).
    pub(crate) elidable_sizes: std::rc::Rc<crate::compiler_bootstrap::ElidableSizes>,
    pub(crate) session: Option<std::rc::Rc<crate::compilation_session::CompilationSession>>,
    /// When `Some`, records `(namespace, name)` of every source macro declared
    /// during the current interactive form analysis (for reload rollback).
    recorded_macros: Option<Vec<(String, String)>>,
    pub(crate) session_ref: std::rc::Weak<crate::compilation_session::CompilationSession>,
    pub(crate) expansions: std::rc::Rc<std::cell::Cell<usize>>,
    pub(crate) generated_nodes: std::rc::Rc<std::cell::Cell<usize>>,
    /// Macro expansions and generated form nodes executed in compiler-owned
    /// bundled libraries, which `--stats` counts apart from user source's.
    pub(crate) exempt_expansions: std::rc::Rc<std::cell::Cell<usize>>,
    pub(crate) exempt_nodes: std::rc::Rc<std::cell::Cell<usize>>,
    /// The compilation's high-water marks and charges, shared like the
    /// counters ([`WorkMarks`]).
    pub(crate) work: std::rc::Rc<WorkMarks>,
    /// Persistent per-isolate caches (`takeEncodePeak`, environment sizes,
    /// and lazy capture state) kept across per-unit [`WorkMarks`] resets.
    pub(crate) work_cache: std::rc::Rc<WorkCache>,
    /// The engine clean compilations run their macros in instead of the
    /// built-in ones ([`MacroHost::set_script_host`]).
    pub(crate) script_host: Option<std::rc::Rc<dyn crate::host_evaluator::ScriptHost>>,
    /// Per namespace, the globals registered as its declared bindings in the
    /// compile-time session: the position after the last one registered and
    /// how many of the namespace's own globals were among them. Shared by
    /// the analysis frames of one compilation.
    pub(crate) reader_declared: std::rc::Rc<std::cell::RefCell<HashMap<String, (usize, usize)>>>,
    /// While a dependency manifest is recorded, what analysis observes
    /// beyond the `ns` forms; shared by the analysis frames of the
    /// compilation ([`crate::dependency_manifest`]).
    pub(crate) dependency_log:
        std::rc::Rc<std::cell::RefCell<Option<crate::dependency_manifest::ObservationLog>>>,
    /// The compilation `light.build` serves, shared by the analysis frames
    /// and the services installed in its heaps ([`crate::build_services`]).
    pub(crate) build: crate::build_services::SharedBuild,
    /// Whether the engine is a worker's ([`MacroHost::bind`]), in which the
    /// source macros declared in the coordinator's engine are evaluated
    /// again, once each, into `foreign_macros`, by the identity of their
    /// code (docs/compiler-concurrency.md, "As built (light-cljs-339)").
    /// Native tasks keep these functions in their own task context instead,
    /// including the separate tasks analyzing helpers on demand.
    pub(crate) foreign: bool,
    pub(crate) foreign_macros:
        std::rc::Rc<std::cell::RefCell<HashMap<usize, crate::evaluator::ValueId>>>,
    /// A worker's catalog, which has no session: how many extension
    /// bundles it registered is the bootstrap macros' frontier.
    pub(crate) catalog: Option<std::sync::Arc<crate::compilation_session::SharedCatalog>>,
    /// A worker's view, through which a definition's `:test` unit is
    /// analyzed there ([`crate::compilation_session::analyze_definition_test`]).
    pub(crate) worker: Option<std::rc::Weak<crate::compilation_session::WorkerView>>,
    /// Set on engine-less namespace workers so any unexpected engine boot
    /// fails immediately with [`NEEDS_ENGINE_SENTINEL`] for re-dispatch.
    pub(crate) forbid_engine_boot: std::cell::Cell<bool>,
    /// Set when any JavaScript macro or engine evaluation runs in this frame.
    pub(crate) entered_engine: std::rc::Rc<std::cell::Cell<bool>>,
    /// External namespaces reflected via `ns-publics`/`ns-interns`/`ns-imports`/`ns-refers`.
    pub(crate) reflected_namespaces: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    /// Keeps the binding on its thread whatever its fields become.
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

/// Sentinel error returned when a pure-Rust engine-less namespace worker hits
/// a form that requires a compile-time JS engine.
pub(crate) const NEEDS_ENGINE_SENTINEL: &str = "__light_cljs_namespace_needs_engine__";

// A worker receives a `MacroEnvironment`; an `EngineBinding` never moves
// (docs/compiler-concurrency.md, "Thread safety today"). Both hold in every
// build, not only test builds.
const _: () = {
    const fn send_sync<T: Send + Sync>() {}
    send_sync::<MacroEnvironment>();
};
const _: fn() = || {
    // Ambiguous, and so an error, if the binding were `Send`, or `Sync`.
    trait AmbiguousIfSend<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfSend<()> for T {}
    struct IsSend;
    impl<T: ?Sized + Send> AmbiguousIfSend<IsSend> for T {}
    let _ = <EngineBinding as AmbiguousIfSend<_>>::check;
    trait AmbiguousIfSync<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfSync<()> for T {}
    struct IsSync;
    impl<T: ?Sized + Sync> AmbiguousIfSync<IsSync> for T {}
    let _ = <EngineBinding as AmbiguousIfSync<_>>::check;
};

impl EngineBinding {
    /// What an analysis frame shares with the binding it was taken from:
    /// its engines, caches and counters, and its session, which the frame
    /// reaches weakly.
    pub(crate) fn frame(&self) -> Self {
        Self {
            #[cfg(all(test, light_bbp))]
            bbp_fixture: self.bbp_fixture.clone(),
            data_readers: self.data_readers.clone(),
            interactive_control: self.interactive_control.clone(),
            bootstrap: self.bootstrap.clone(),
            macro_environment: self.macro_environment.clone(),
            namespace_environment: self.namespace_environment.clone(),
            local_environment: self.local_environment.clone(),
            reader_environment: self.reader_environment.clone(),
            elidable_sizes: self.elidable_sizes.clone(),
            session: None,
            recorded_macros: None,
            session_ref: self
                .session_handle()
                .map_or_else(std::rc::Weak::new, |s| std::rc::Rc::downgrade(&s)),
            expansions: self.expansions.clone(),
            generated_nodes: self.generated_nodes.clone(),
            exempt_expansions: self.exempt_expansions.clone(),
            exempt_nodes: self.exempt_nodes.clone(),
            work: self.work.clone(),
            work_cache: self.work_cache.clone(),
            script_host: self.script_host.clone(),
            reader_declared: self.reader_declared.clone(),
            dependency_log: self.dependency_log.clone(),
            build: self.build.clone(),
            foreign: self.foreign,
            foreign_macros: self.foreign_macros.clone(),
            catalog: self.catalog.clone(),
            worker: self.worker.clone(),
            forbid_engine_boot: std::cell::Cell::new(self.forbid_engine_boot.get()),
            entered_engine: self.entered_engine.clone(),
            reflected_namespaces: self.reflected_namespaces.clone(),
            _thread: std::marker::PhantomData,
        }
    }
    pub(crate) fn session_handle(
        &self,
    ) -> Option<std::rc::Rc<crate::compilation_session::CompilationSession>> {
        self.session.clone().or_else(|| self.session_ref.upgrade())
    }
    /// How many extension bundles the compilation registered, from its
    /// session or, on a worker, its catalog; 0 outside a compilation.
    pub(crate) fn extension_frontier(&self) -> usize {
        match (&self.catalog, self.session_handle()) {
            (_, Some(session)) => session.extension_frontier(),
            (Some(catalog), None) => catalog.extension_frontier(),
            (None, None) => 0,
        }
    }
    /// How many of those bundles converting environment data could reach
    /// ([`crate::compilation_session::reaches_environment_data`]), from the
    /// same catalog, so every `--jobs` worker gets the answer the
    /// compilation thread gets.
    pub(crate) fn environment_bundles(&self) -> usize {
        match (&self.catalog, self.session_handle()) {
            (_, Some(session)) => session.environment_bundles(),
            (Some(catalog), None) => catalog.environment_bundles(),
            (None, None) => 0,
        }
    }
    /// Count one macro expansion call.
    pub(crate) fn charge_expansion_call(&self, exempt: bool) {
        let counter = if exempt {
            &self.exempt_expansions
        } else {
            &self.expansions
        };
        counter.set(counter.get() + 1);
    }
    /// Count generated form nodes.
    pub(crate) fn charge_nodes(&self, exempt: bool, nodes: usize) {
        let counter = if exempt {
            &self.exempt_nodes
        } else {
            &self.generated_nodes
        };
        counter.set(counter.get().saturating_add(nodes));
    }
    /// Count one macro expansion and its generated nodes.
    pub(crate) fn charge_expansion(&self, exempt: bool, nodes: usize) {
        self.charge_expansion_call(exempt);
        self.charge_nodes(exempt, nodes);
    }
    /// Record that this analysis frame entered the compile-time macro engine
    /// and, on a recorded unit's first engine entry, lazily initialize capture
    /// logging on `engine` (one-time gensym-log enable and namespace-log
    /// flush/mode switch).
    pub(crate) fn on_engine_entry(&self, engine: &dyn crate::evaluator::MacroEvaluator) {
        self.entered_engine.set(true);
        let action = {
            let mut slot = self.work_cache.pending_capture.borrow_mut();
            match slot.as_mut() {
                Some(pending) if !pending.entered => {
                    pending.entered = true;
                    Some((
                        pending.on_worker,
                        pending.logs_gensyms,
                        pending.logs_namespaces,
                        pending.pooled,
                        pending.session.clone(),
                    ))
                }
                _ => None,
            }
        };
        let Some((on_worker, logs_gensyms, logs_namespaces, pooled, session)) = action else {
            return;
        };
        let mut gensym_error = false;
        if logs_gensyms && !self.work_cache.gensym_log_enabled.get() {
            if crate::compilation_session::CompilationSession::enable_gensym_log(engine).is_ok() {
                self.work_cache.gensym_log_enabled.set(true);
            } else {
                gensym_error = true;
            }
        }
        let mut namespace_error = false;
        if logs_namespaces {
            if let Some(session) = session {
                match session.flush_namespaces(engine, pooled, session.namespace_source()) {
                    Ok(()) => {
                        self.work_cache.namespace_pool_mode.set(Some(pooled));
                        self.work_cache.encode_peak_clean.set(false);
                    }
                    Err(_) => {
                        self.work_cache.namespace_pool_mode.set(None);
                        self.work_cache.encode_peak_clean.set(false);
                        namespace_error = true;
                    }
                }
            } else if on_worker && self.work_cache.namespace_pool_mode.get() != Some(pooled) {
                match crate::compilation_session::CompilationSession::take_namespaces_from_cached(
                    engine,
                    pooled,
                    self.work_cache.take_namespaces_handle(pooled),
                ) {
                    Ok(entries) => {
                        self.work_cache.namespace_pool_mode.set(Some(pooled));
                        if !entries.is_empty() {
                            self.work_cache.encode_peak_clean.set(false);
                        }
                    }
                    Err(_) => {
                        self.work_cache.namespace_pool_mode.set(None);
                        self.work_cache.encode_peak_clean.set(false);
                        namespace_error = true;
                    }
                }
            }
        }
        if gensym_error || namespace_error {
            let mut slot = self.work_cache.pending_capture.borrow_mut();
            if let Some(pending) = slot.as_mut() {
                pending.gensym_error |= gensym_error;
                pending.namespace_error |= namespace_error;
            }
        }
    }
}
/// A namespace's entries in the macro host's tables, borrowed.
pub(crate) struct NamespaceDeclarations<'a> {
    pub imports: &'a [MacroImport],
    pub renames: &'a [(String, String, String)],
    pub namespace_imports: &'a [(String, String)],
    pub doc: Option<&'a crate::compiler_data::Datum>,
}

/// Sendable declarations of one completed namespace. Engine handles are
/// retained only as foreign macro identities; another host binds their code.
#[derive(Clone)]
pub(crate) struct NamespaceMetadata {
    namespace: String,
    imports: Vec<MacroImport>,
    renames: Vec<(String, String, String)>,
    namespace_imports: Vec<(String, String)>,
    symbol: Option<crate::compiler_data::Datum>,
    doc: Option<crate::compiler_data::Datum>,
    bindings: Vec<(String, SourceBindingKind)>,
    runtime_vars: Vec<(String, RuntimeVar)>,
    macros: Vec<(String, crate::compiler_bootstrap::CompiledMacro)>,
}

/// A Var of the compile-time session: whether it is private, and whether
/// its last definition with a value bound a function (`defn`, a `def` of
/// a `fn`, a protocol method or a type's factory), which upstream's
/// analyzer calls `:fn-var` and `light.build/classify` answers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct RuntimeVar {
    pub(crate) private: bool,
    pub(crate) function: bool,
}

/// What `light.build/classify` reads while a source macro expands on this
/// thread: the caller's namespace and the macro host's declarations as the
/// expansion sees them, shared by reference ([`ClassifyScope`]).
struct Classifier {
    namespace: String,
    runtime_vars: crate::layered::Layered<String, RuntimeVar>,
    source_bindings: crate::layered::QualifiedNames<SourceBindingKind>,
    javascript_macros: crate::layered::QualifiedNames<crate::compiler_bootstrap::CompiledMacro>,
    log: crate::build_services::SharedLog,
    /// The namespaces the expansion reflected on, which a parallel
    /// top-level pass checks its snapshot against, as for `ns-interns`.
    reflected: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
}

thread_local! {
    static CLASSIFIER: std::cell::RefCell<Option<Classifier>> =
        const { std::cell::RefCell::new(None) };
}

/// While alive, `light.build/classify` answers for a source macro that
/// `namespace` expands on this thread; dropping it restores the scope it
/// replaced, so a nested expansion answers for its own caller.
pub(crate) struct ClassifyScope(Option<Classifier>);
impl ClassifyScope {
    pub(crate) fn enter(host: &MacroHost, namespace: &str) -> Self {
        let classifier = Classifier {
            namespace: namespace.to_owned(),
            runtime_vars: host.tables.runtime_vars.clone(),
            source_bindings: host.tables.source_bindings.clone(),
            javascript_macros: host.tables.javascript_macros.clone(),
            log: host.engine.dependency_log.clone(),
            reflected: host.engine.reflected_namespaces.clone(),
        };
        Self(CLASSIFIER.with(|slot| slot.borrow_mut().replace(classifier)))
    }
}
impl Drop for ClassifyScope {
    fn drop(&mut self) {
        let previous = self.0.take();
        CLASSIFIER.with(|slot| *slot.borrow_mut() = previous);
    }
}

/// What the qualified name `target` names for a macro expanding in the
/// current [`ClassifyScope`]: `fn-var`, `var`, `macro` or `unresolved`
/// (docs/compiler.md, "Compile-time services: light.build"). A name of
/// another namespace than the caller's and `cljs.core` is an observed
/// dependency on that namespace, as reflecting it with `ns-interns` is.
pub(crate) fn classify_name(target: &str) -> Result<&'static str, String> {
    let Some((namespace, name)) = target
        .split_once('/')
        .filter(|(namespace, name)| !namespace.is_empty() && !name.is_empty())
    else {
        return Err(format!(
            "light.build/classify: expected a qualified name, got {target}"
        ));
    };
    let answer = CLASSIFIER.with(|slot| {
        let slot = slot.borrow();
        let classifier = slot.as_ref()?;
        if matches!(namespace, "cljs.core" | "clojure.core") {
            return Some((core_kind(name), None));
        }
        let kind = if classifier
            .javascript_macros
            .get_parts(namespace, name)
            .is_some()
            || classifier.source_bindings.get_parts(namespace, name)
                == Some(&SourceBindingKind::Macro)
        {
            "macro"
        } else if let Some(var) = classifier.runtime_vars.get(target) {
            if var.function { "fn-var" } else { "var" }
        } else if classifier.source_bindings.get_parts(namespace, name)
            == Some(&SourceBindingKind::Value)
        {
            "var"
        } else {
            "unresolved"
        };
        let observed = (namespace != classifier.namespace).then(|| {
            classifier.reflected.borrow_mut().push(namespace.to_owned());
            classifier.log.clone()
        });
        Some((kind, observed))
    });
    let Some((kind, observed)) = answer else {
        return Err(
            "light.build/classify is only available while a macro expands: \
                    call it from a macro or the helper code it runs"
                .into(),
        );
    };
    // Another namespace's declarations decide the answer, which a unit this
    // thread records keeps in its record ([`record_observation`]).
    if let Some(log) = observed
        && let Some(record) =
            record_observation(|log: &mut crate::dependency_manifest::ObservationLog| {
                log.named(namespace, crate::dependency_manifest::EdgeKinds::OBSERVED)
            })
        && let Some(log) = log.borrow_mut().as_mut()
    {
        record(log);
    }
    Ok(kind)
}

/// What `cljs.core/name` names: a function the runtime provides whose
/// pinned upstream metadata gives arglists is a `fn-var`, as upstream's
/// analyzer marks it, even where a macro of the same name inlines its
/// calls (`+`, `pos?`, `str`); a compiler macro or special form of the
/// core namespace is a `macro`; another value the runtime provides is a
/// `var`.
fn core_kind(name: &str) -> &'static str {
    static FUNCTIONS: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let functions = FUNCTIONS.get_or_init(|| {
        include_str!("core_var_metadata.tsv")
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .filter(|(_, metadata)| metadata.contains(":arglists (["))
            .map(|(name, _)| name)
            .collect()
    });
    let provided = crate::CoreFnId::resolve(name).is_some();
    if provided && functions.contains(name) {
        "fn-var"
    } else if core_macro(name)
        || crate::compiler_names::is_declaration_macro(name)
        || is_definition_macro("cljs.core", name)
    {
        "macro"
    } else if provided {
        "var"
    } else {
        "unresolved"
    }
}

impl NamespaceMetadata {
    pub(crate) fn defines_macros(&self) -> bool {
        !self.macros.is_empty()
    }
}

/// A name's namespace and name as text, for a cache key.
fn name_parts(name: &Name) -> (Option<String>, String) {
    (
        name.namespace().map(String::from_utf16_lossy),
        String::from_utf16_lossy(name.name()),
    )
}

/// Every compilation in the process gets its own reader generation, so a
/// fresh host never reuses the declarations an earlier one registered.
/// Namespace artifacts never retain it ([`crate::generated_names`]).
static READER_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// A version for a changed macro inventory ([`MacroTables::macro_version`]).
fn next_macro_version() -> u64 {
    static VERSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// The declarations a macro environment names for its session, recorded with
/// [`MacroHost::register_reader_declarations`] once the environment reached it.
#[derive(Clone, Debug)]
pub(crate) struct ReaderRegistration {
    namespace: String,
    /// The globals up to this position are registered.
    position: usize,
    /// How many of them the namespace declared.
    visible: usize,
}

/// The compiler data readers' emitted units, by tag, and the default one's.
#[derive(Clone, Default)]
struct DataReaderSources {
    units: HashMap<Name, String>,
    default_unit: Option<String>,
}
impl DataReaderSources {
    fn len(&self) -> usize {
        self.units.len() + usize::from(self.default_unit.is_some())
    }
}
/// The data-reader heap of one binding and the functions evaluated in it.
#[derive(Default)]
struct DataReaderEngine {
    default_function: Option<crate::evaluator::ValueId>,
    evaluator: Option<std::rc::Rc<dyn crate::compiler_evaluator::CompilerEvaluator>>,
    functions: HashMap<Name, crate::evaluator::ValueId>,
    /// The evaluator's `takeEncodePeak` ([`take_encode_peak`]).
    encode_peak: std::cell::Cell<Option<crate::evaluator::ValueId>>,
}

/// The compile-time package registry of [`MacroHost::opaque_packages`]: a Proxy
/// whose packages are stubs. A stub is a function whose every property is a
/// stub (its `prototype` is a real object, so extensions can install methods),
/// whose calls and constructions return stubs, and which prints as text.
const OPAQUE_PACKAGES_PRELUDE: &str = r#"rt => {
  const stub = () => {
    const target = function lightCljsPackageStub() {};
    return new Proxy(target, {
      get: (t, p) => {
        if (p === "prototype") return t.prototype;
        if (p === Symbol.toPrimitive || p === "toString" || p === "valueOf") return () => "[light-cljs compile-time package stub]";
        if (typeof p === "symbol") return undefined;
        return stub();
      },
      apply: () => stub(),
      construct: () => stub(),
      has: () => true,
    });
  };
  globalThis.lightCljsPackages = new Proxy({}, { get: (t, p) => typeof p === "symbol" ? undefined : stub(), has: () => true });
  return null;
}"#;

impl MacroHost {
    /// Collect the garbage of the host's compile-time engines in full,
    /// between operations: its macro engine, once started, and the engine
    /// of its compiler data readers, once the macro engine has released the
    /// functions of macros no declaration holds.
    pub(crate) fn collect_garbage(&self) {
        if let Some(bootstrap) = &self.engine.bootstrap {
            bootstrap.release_dropped();
            bootstrap.evaluator.collect_garbage();
        }
        if let Some(evaluator) = &self.engine.data_readers.borrow().evaluator {
            evaluator.collect_garbage();
        }
    }
    /// The values the host's macro engine roots for their `ValueId`s
    /// ([`crate::compiler_evaluator::CompilerEvaluator::value_roots`]), 0
    /// before it starts, once it has released the functions of macros no
    /// declaration holds.
    pub(crate) fn value_roots(&self) -> Result<usize, crate::evaluator::EvalError> {
        match &self.engine.bootstrap {
            Some(bootstrap) => {
                bootstrap.release_dropped();
                bootstrap.evaluator.value_roots()
            }
            None => Ok(0),
        }
    }
    #[cfg(all(test, light_bbp))]
    pub(crate) fn use_goose_source_macros(
        &mut self,
        session: std::sync::Arc<crate::goose_evaluator::GooseSession>,
    ) -> Result<(), crate::evaluator::EvalError> {
        session.claim_compilation()?;
        self.engine.bbp_fixture = Some(session);
        self.tables.bbp_reference = false;
        Ok(())
    }
    #[cfg(all(test, light_bbp))]
    pub(crate) fn set_conversion_limit_for_test(&mut self, nodes: usize) {
        self.tables.bbp_conversion_limit = Some(nodes);
    }
    pub(crate) fn new_compiler_evaluator(
        &self,
    ) -> Result<
        std::rc::Rc<dyn crate::compiler_evaluator::CompilerEvaluator>,
        crate::evaluator::EvalError,
    > {
        self.new_compile_time_evaluator(false)
    }
    fn new_compile_time_evaluator(
        &self,
        data_reader: bool,
    ) -> Result<
        std::rc::Rc<dyn crate::compiler_evaluator::CompilerEvaluator>,
        crate::evaluator::EvalError,
    > {
        if self.engine.forbid_engine_boot.get() {
            return Err(crate::evaluator::EvalError(
                NEEDS_ENGINE_SENTINEL.to_owned(),
            ));
        }
        self.engine.entered_engine.set(true);
        if !data_reader && let Some(host) = &self.engine.script_host {
            let evaluator = if self.tables.interactive {
                let control = match &self.engine.interactive_control {
                    Some(control) => control.clone(),
                    None => crate::evaluator::ExecutionControl::new(&self.evaluator_options)?,
                };
                crate::host_evaluator::HostEvaluator::interactive_with_host(host.clone(), control)?
            } else {
                crate::host_evaluator::HostEvaluator::with_host(
                    host.clone(),
                    &self.evaluator_options,
                )?
            };
            self.prepare_compiler_evaluator(&evaluator)?;
            return Ok(std::rc::Rc::new(evaluator));
        }
        #[cfg(light_native)]
        {
            use crate::evaluator::{Evaluator, ExecutionControl};
            let options = self.evaluator_options.clone();
            let interactive = self.tables.interactive;
            let resources = if interactive {
                None
            } else {
                self.build_resources()?
            };
            #[cfg(light_bbp)]
            if !data_reader && !interactive {
                let session = self.session_handle();
                let catalog = session
                    .as_ref()
                    .map(|s| s.shared())
                    .or(self.engine.catalog.as_ref());
                if let Some(catalog) = catalog.filter(|c| c.form_graphs()) {
                    return Ok(std::rc::Rc::new(
                        catalog.goose_evaluator(&options, self.engine.catalog.is_some())?,
                    ));
                }
            }
            let evaluator = if data_reader {
                let parent = if interactive {
                    self.engine.interactive_control.as_ref()
                } else {
                    resources.as_ref().map(|r| {
                        if self.engine.catalog.is_some() {
                            &r.workers
                        } else {
                            &r.control
                        }
                    })
                };
                Evaluator::new_data_reader(options, parent, interactive)?
            } else if interactive {
                let control = match &self.engine.interactive_control {
                    Some(control) => control.clone(),
                    None => ExecutionControl::new(&options)?,
                };
                Evaluator::interactive_with_control(options, control)?
            } else if let Some(resources) = resources {
                Evaluator::new_for_build(options, &resources, true)?
            } else {
                Evaluator::new(options)?
            };
            self.prepare_compiler_evaluator(&evaluator)?;
            Ok(std::rc::Rc::new(evaluator))
        }
        #[cfg(not(any(light_v8, light_bbp)))]
        {
            if data_reader {
                return Err(crate::evaluator::EvalError(
                    "compiler data readers require a native JavaScript engine".into(),
                ));
            }
            Ok(std::rc::Rc::new(self.new_evaluator()?))
        }
    }
    /// Give a fresh compile-time engine this host's settings: its
    /// `*assert*` and, with [`MacroEnvironment::opaque_packages`], the
    /// opaque package registry.
    fn prepare_compiler_evaluator(
        &self,
        evaluator: &dyn crate::evaluator::MacroEvaluator,
    ) -> Result<(), crate::evaluator::EvalError> {
        #[cfg(light_bbp)]
        if evaluator.goose().is_some() {
            return Ok(());
        }
        if self.tables.assertions_disabled {
            let done =
                evaluator.evaluate_unit("rt => { rt.core.assertions = false; return null; }")?;
            evaluator.release(done)?;
        }
        if self.opaque_packages {
            let done = evaluator.evaluate_unit(OPAQUE_PACKAGES_PRELUDE)?;
            evaluator.release(done)?;
        }
        Ok(())
    }
    /// Allocate a fresh JavaScript realm. Its dynamic
    /// `*assert*` follows [`Self::set_assertions`], so the macros, functions and
    /// data readers it runs read the setting, as upstream's `:elide-asserts`
    /// binds `clojure.core/*assert*` while compiling.
    pub fn new_evaluator(
        &self,
    ) -> Result<crate::evaluator::Evaluator, crate::evaluator::EvalError> {
        use crate::evaluator::Evaluator;

        let options = self.evaluator_options.clone();
        let evaluator = if let Some(control) = &self.engine.interactive_control {
            Evaluator::interactive_with_control(options, control.clone())
        } else if self.tables.interactive {
            Evaluator::interactive(options)
        } else {
            Evaluator::new(options)
        }?;
        self.prepare_compiler_evaluator(&evaluator)?;
        Ok(evaluator)
    }

    /// Execute a compiler-emitted macro function with hidden &form/&env arguments.
    /// Function handles are generation-scoped IDs, never engine values in Program.
    pub fn expand_javascript(
        &mut self,
        evaluator: &dyn crate::evaluator::MacroEvaluator,
        function: crate::evaluator::ValueId,
        call: &Form,
        environment: &crate::compiler_data::Datum,
        origin: crate::compiler_data::ExpansionOrigin,
    ) -> Result<Form, String> {
        self.expand_javascript_arguments::<true, false>(
            evaluator,
            function,
            call,
            environment,
            None,
            origin,
        )
    }
    /// Like [`Self::expand_javascript`], when the caller (`reader_view` or
    /// core-macro elision) has already charged the full `&env`'s sound node
    /// room (`2 * (nodes + declared)`), avoiding a redundant walk of the
    /// projected environment.
    pub(crate) fn expand_javascript_with_measured_env(
        &mut self,
        evaluator: &dyn crate::evaluator::MacroEvaluator,
        function: crate::evaluator::ValueId,
        call: &Form,
        environment: &crate::compiler_data::Datum,
        whole: &crate::compiler_data::Datum,
        origin: crate::compiler_data::ExpansionOrigin,
    ) -> Result<Form, String> {
        self.expand_javascript_arguments::<true, true>(
            evaluator,
            function,
            call,
            environment,
            Some(whole),
            origin,
        )
    }
    fn expand_javascript_arguments<const ARGUMENTS: bool, const ENV_MEASURED: bool>(
        &mut self,
        evaluator: &dyn crate::evaluator::MacroEvaluator,
        function: crate::evaluator::ValueId,
        call: &Form,
        environment: &crate::compiler_data::Datum,
        whole: Option<&crate::compiler_data::Datum>,
        origin: crate::compiler_data::ExpansionOrigin,
    ) -> Result<Form, String> {
        let exempt = self.budget_exempt();
        self.engine.on_engine_entry(evaluator);
        self.engine.charge_expansion_call(exempt);
        let measuring = self.measures_work() && !exempt;
        if measuring {
            let input = if ENV_MEASURED {
                WorkMarks::nodes(&call.data())
            } else {
                WorkMarks::nodes(&call.data()).max(
                    self.engine.work_cache.environment_nodes(environment)
                        + WorkMarks::declared_elsewhere(environment),
                )
            };
            self.note_node_room(input);
            // What the engine's conversions charged before this expansion,
            // outside every other one, is not its own: the engine's history,
            // which differs by isolate (light-cljs-374).
            if EXPANDING.get() == 0
                && !self.engine.work_cache.encode_peak_clean.get()
                && !reset_encode_peak(evaluator, &self.engine.work_cache.encode_peak)
            {
                self.note_unmeasured();
            }
        }
        // Any engine conversion updates JS-side `encode.peak`, including
        // exempt expansions, so a later measured expansion must reset it.
        if EXPANDING.get() == 0 {
            self.engine.work_cache.encode_peak_clean.set(false);
        }
        let limits = crate::form_bridge::ConversionLimits {
            nodes: self.conversion_node_limit(),
            depth: 128,
        };
        let run = || -> Result<Form, crate::evaluator::EvalError> {
            // Ensure the coordinator's engine sees the latest catalog cursor
            // and extended-protocol set before decoding macro arguments/env.
            if let Some(session) = self.session_handle() {
                session
                    .sync_catalog(Some(evaluator))
                    .map_err(crate::evaluator::EvalError)?;
            }
            // Its `gensym` names belong to the unit that expands it.
            crate::generated_names::sync_gensym_scope(evaluator)?;
            let mut args = Vec::new();
            let imported = (|| -> Result<(), crate::evaluator::EvalError> {
                args.push(evaluator.import_macro_form(call, limits)?);
                args.push(match whole {
                    Some(full) => evaluator.import_environment_view(environment, full, limits)?,
                    None => evaluator.import_environment(environment, limits)?,
                });
                if ARGUMENTS {
                    args.extend(evaluator.macro_arguments(args[0], call, limits)?);
                }
                Ok(())
            })();
            if let Err(error) = imported {
                evaluator.release_expansion(None, &args);
                return Err(error);
            }
            evaluator.invoke_macro(function, &args, call, origin.clone(), limits)
        };
        let expanded = {
            EXPANDING.set(EXPANDING.get() + 1);
            let expanded = run();
            EXPANDING.set(EXPANDING.get() - 1);
            expanded
        };
        // What the conversions charged on the JavaScript side, which bounds
        // them by the same remaining budget.
        if measuring && expanded.is_ok() {
            match take_encode_peak(evaluator, &self.engine.work_cache.encode_peak) {
                Some(peak) => {
                    self.note_node_room(peak);
                    if EXPANDING.get() == 0 {
                        self.engine.work_cache.encode_peak_clean.set(true);
                    }
                }
                None => self.note_unmeasured(),
            }
        }
        let expanded = expanded.map_err(|e| expansion_failure(&origin, e))?;
        #[cfg(all(test, light_bbp))]
        crate::compiler_bootstrap::goose_capture::record(call, &expanded, &origin);
        let nodes = expanded.nodes().len();
        record_script_expansion(nodes, exempt, || origin.call.bytes());
        self.engine.charge_nodes(exempt, nodes);
        Ok(expanded)
    }

    pub fn new() -> Self {
        Self::default()
    }
    /// Only the CLI knows whether the user omitted the aggregate limit.
    #[cfg(light_bbp)]
    #[doc(hidden)]
    pub fn enable_default_bbp_worker(&mut self) {
        self.tables.default_bbp_worker = true;
    }
    /// Allow the CLI coordinator to help its worker at eligible drains,
    /// independently of whether the CLI supplied an explicit memory limit.
    #[cfg(light_bbp)]
    #[doc(hidden)]
    pub fn enable_bbp_drain_assist(&mut self) {
        self.tables.bbp_drain_assist = true;
    }

    /// Run compiler macros in `host`'s engine instead of the built-in
    /// JavaScript engine (used by the browser playground and light-cljs-scripter;
    /// docs/browser-macros.md). Compiler data readers require a native engine.
    pub fn set_script_host(&mut self, host: std::rc::Rc<dyn crate::host_evaluator::ScriptHost>) {
        self.engine.script_host = Some(host);
    }

    /// Control assertion emission for this host (enabled by default). Disabled
    /// assertions omit both condition and message, including function pre/post checks.
    pub fn set_assertions(&mut self, enabled: bool) {
        self.tables.assertions_disabled = !enabled;
    }
    pub fn assertions_enabled(&self) -> bool {
        !self.tables.assertions_disabled
    }
    /// Read immutable compiler-owned data without initializing an evaluator.
    pub fn read_compiler_form(
        &mut self,
        source: &crate::compiler_data::Source,
    ) -> Result<Option<Form>, crate::compiler_data::ReadError> {
        let mut parser = crate::Parser::new(source.text()).retaining_discards();
        let root = parser
            .read_form()
            .map_err(|error| crate::compiler_data::ReadError {
                message: error.to_string(),
                span: source.span(error.span).unwrap(),
                related: error.related.map(|span| source.span(span).unwrap()),
            })?;
        let mut discards = parser.discarded().to_vec();
        let syntax = crate::SyntaxTree {
            nodes: parser.into_nodes(),
            roots: root.into_iter().collect(),
        };
        discards.sort_by_key(|id| syntax.nodes[id.0].span.start);
        let Some(root) = root else {
            // Discard-only input still executes explicit tag handlers once.
            let mut end = 0;
            for &discard in &discards {
                let span = &syntax.nodes[discard.0].span;
                if span.start < end {
                    continue;
                }
                self.lower_form_in_view(
                    source,
                    &syntax,
                    discard,
                    &crate::compiler_reader::NamespaceView::new("cljs.user", source),
                    &discards,
                    None,
                )?;
                end = span.end;
            }
            return Ok(None);
        };
        self.lower_form_in_view(
            source,
            &syntax,
            root,
            &crate::compiler_reader::NamespaceView::new("cljs.user", source),
            &discards,
            None,
        )
        .map(Some)
    }
    /// Give a data reader heap `lightCljsBuild`, whose reads are recorded on
    /// the namespace whose form is being read.
    fn install_reader_build_services(
        &self,
        evaluator: &dyn crate::compiler_evaluator::CompilerEvaluator,
    ) -> Result<(), crate::evaluator::EvalError> {
        let (build, log) = (
            self.engine.build.clone(),
            self.engine.dependency_log.clone(),
        );
        evaluator.install_string_service(
            "__lightBuildService",
            std::rc::Rc::new(move |request| {
                crate::build_services::serve_request(&build, &log, request, |_| None, Vec::new())
            }),
        )?;
        evaluator.install_build_object(crate::build_services::READER_CALLER)
    }
    fn new_data_reader_evaluator(
        &self,
    ) -> Result<
        std::rc::Rc<dyn crate::compiler_evaluator::CompilerEvaluator>,
        crate::evaluator::EvalError,
    > {
        self.new_compile_time_evaluator(true)
    }
    #[cfg(light_native)]
    fn build_resources(
        &self,
    ) -> Result<Option<crate::evaluator::BuildResources>, crate::evaluator::EvalError> {
        if let Some(catalog) = &self.engine.catalog {
            return Ok(catalog.resources().cloned());
        }
        let Some(session) = self.session_handle() else {
            return Ok(None);
        };
        let catalog = session.shared();
        if let Some(resources) = catalog.resources() {
            return Ok(Some(resources.clone()));
        }
        let isolates = session.engine_isolate_count();
        #[cfg(light_v8)]
        if isolates > 1 {
            // The coordinator can start before a cache miss starts the pool.
            // Prepare the bootstrap before the shared deadline starts.
            crate::compiler_bootstrap::prepare(self).map_err(crate::evaluator::EvalError)?;
        }
        catalog
            .initialize_resources(
                &self.evaluator_options,
                isolates,
                session.reserves_worker_shares(),
            )
            .cloned()
            .map(Some)
    }
    /// Register an explicit compiler-emitted function over immutable reader data.
    /// It executes in canonical JavaScript; only finite form-domain results cross
    /// the typed bridge. Registration grants no stream or filesystem capability
    /// beyond the `lightCljsBuild` services, which read resources across the
    /// compilation's source roots and record them on the namespace being read
    /// (docs/compiler.md, "Compile-time services: light.build").
    pub fn register_compiler_data_reader(
        &mut self,
        tag: Name,
        function_source: &str,
    ) -> Result<(), String> {
        let syntax = crate::parse(function_source).map_err(|e| e.to_string())?;
        let program = crate::analyze(function_source, &syntax).map_err(|e| e.to_string())?;
        let unit = crate::emitter::emit_js_unit(&program);
        let sources = std::sync::Arc::make_mut(&mut self.tables.data_readers);
        sources.units.insert(tag.clone(), unit);
        let mut readers = self.engine.data_readers.borrow_mut();
        if let Some(id) = readers.functions.remove(&tag)
            && let Some(evaluator) = &readers.evaluator
        {
            let _ = evaluator.release(id);
        }
        Ok(())
    }
    /// Fallback for unknown tags, called with the tag symbol and immutable value.
    /// Named readers take precedence; built-in literal tags retain their reader.
    pub fn register_compiler_default_data_reader(
        &mut self,
        function_source: &str,
    ) -> Result<(), String> {
        let syntax = crate::parse(function_source).map_err(|e| e.to_string())?;
        let program = crate::analyze(function_source, &syntax).map_err(|e| e.to_string())?;
        let sources = std::sync::Arc::make_mut(&mut self.tables.data_readers);
        sources.default_unit = Some(crate::emitter::emit_js_unit(&program));
        let mut readers = self.engine.data_readers.borrow_mut();
        if let Some(id) = readers.default_function.take()
            && let Some(evaluator) = &readers.evaluator
        {
            let _ = evaluator.release(id);
        }
        Ok(())
    }
    /// Add the compiler data readers to a cache key: each tag with its
    /// reader's emitted unit, in tag order, then the default reader's.
    pub(crate) fn fingerprint_data_readers(&self, fingerprint: &mut crate::sha256::Fingerprint) {
        let readers = &self.tables.data_readers;
        let mut units: Vec<_> = readers
            .units
            .iter()
            .map(|(tag, unit)| (name_parts(tag), unit))
            .collect();
        units.sort_unstable();
        fingerprint.count(units.len());
        for ((namespace, name), unit) in units {
            fingerprint
                .optional_text(namespace.as_deref())
                .text(&name)
                .text(unit);
        }
        fingerprint.optional_text(readers.default_unit.as_deref());
    }
    /// Add an interactive host's name policy to a cache key.
    pub(crate) fn fingerprint_name_policy(&self, fingerprint: &mut crate::sha256::Fingerprint) {
        let Some(policy) = &self.tables.name_policy else {
            fingerprint.absent();
            return;
        };
        let sorted = |names: &mut dyn Iterator<Item = &Name>| {
            let mut names: Vec<_> = names.map(name_parts).collect();
            names.sort_unstable();
            names
        };
        fingerprint.present().flag(policy.unrestricted);
        for names in [
            policy.allow.as_ref().map(|allow| sorted(&mut allow.iter())),
            Some(sorted(&mut policy.deny.iter())),
        ] {
            let Some(names) = names else {
                fingerprint.absent();
                continue;
            };
            fingerprint.present().count(names.len());
            for (namespace, name) in &names {
                fingerprint.optional_text(namespace.as_deref()).text(name);
            }
        }
    }
    fn call_compiler_data_reader(
        &self,
        tag: &Name,
        value: &crate::compiler_data::Datum,
    ) -> Result<Option<crate::compiler_data::Datum>, String> {
        forbid_engine_entry("a data reader");
        let run =
            || -> Result<Option<crate::compiler_data::Datum>, String> {
                let (evaluator, function, fallback) = {
                    let sources = &self.tables.data_readers;
                    let mut readers = self.engine.data_readers.borrow_mut();
                    let fallback = !sources.units.contains_key(tag);
                    let unit = if fallback {
                        if tag.namespace().is_none()
                            && matches!(
                                String::from_utf16_lossy(tag.name()).as_ref(),
                                "inst" | "uuid" | "js" | "queue"
                            )
                        {
                            return Ok(None);
                        }
                        sources.default_unit.clone()
                    } else {
                        sources.units.get(tag).cloned()
                    };
                    let definition_unit = unit.clone();
                    let Some(unit) = unit else {
                        return Ok(None);
                    };
                    if readers.evaluator.is_none() {
                        let evaluator = self
                            .new_data_reader_evaluator()
                            .map_err(|e| e.to_string())?;
                        self.install_reader_build_services(&*evaluator)
                            .map_err(|e| e.to_string())?;
                        readers.evaluator = Some(evaluator);
                    }
                    let evaluator = readers.evaluator.as_ref().unwrap().clone();
                    let cached = if fallback {
                        readers.default_function
                    } else {
                        readers.functions.get(tag).copied()
                    };
                    let function = if let Some(function) = cached {
                        function
                    } else {
                        // In a scope of the reader's own, so that a `gensym` its
                        // definition calls gives one name whichever namespaces
                        // are hits and whichever reader runs first.
                        let key = match (fallback, name_parts(tag)) {
                            (true, _) => "#".to_owned(),
                            (false, (Some(namespace), name)) => format!("#{namespace}/{name}"),
                            (false, (None, name)) => format!("#{name}"),
                        };
                        // Definition gensyms use the canonical emission's identity
                        // in both builds, independent of the executable adapter.
                        let _scope = crate::generated_names::enter_reader_definition(
                            &key,
                            definition_unit.as_deref().expect("registered reader unit"),
                        );
                        crate::generated_names::sync_reader_gensym_scope(&*evaluator)
                            .map_err(|e| e.to_string())?;
                        let function = evaluator.evaluate_unit(&unit).map_err(|e| e.to_string())?;
                        if fallback {
                            readers.default_function = Some(function);
                        } else {
                            readers.functions.insert(tag.clone(), function);
                        }
                        function
                    };
                    (evaluator, function, fallback)
                };
                let limits = crate::form_bridge::ConversionLimits {
                    nodes: self.conversion_node_limit(),
                    depth: 128,
                };
                // Each conversion takes at most the conversion node limit itself.
                let measuring = self.measures_work() && !self.budget_exempt();
                if measuring {
                    self.note_conversion(WorkMarks::nodes(value));
                }
                let argument = evaluator
                    .import_data(value, limits)
                    .map_err(|e| e.to_string())?;
                let tag_argument = if fallback {
                    match evaluator.import_data(
                        &crate::compiler_data::DataBuilder.symbol(tag.clone()),
                        limits,
                    ) {
                        Ok(value) => Some(value),
                        Err(error) => {
                            let _ = evaluator.release(argument);
                            return Err(error.to_string());
                        }
                    }
                } else {
                    None
                };
                // Its `gensym` names belong to the namespace being read.
                let result = crate::generated_names::sync_reader_gensym_scope(&*evaluator)
                    .and_then(|()| match tag_argument {
                        Some(tag_argument) => evaluator.call(function, &[tag_argument, argument]),
                        None => evaluator.call(function, &[argument]),
                    });
                let _ = evaluator.release(argument);
                if let Some(tag_argument) = tag_argument {
                    let _ = evaluator.release(tag_argument);
                }
                let result = result.map_err(|e| e.to_string())?;
                let data = evaluator
                    .export_data(result, limits)
                    .map_err(|e| e.to_string());
                let _ = evaluator.release(result);
                if measuring && data.is_ok() {
                    let readers = self.engine.data_readers.borrow();
                    match take_encode_peak(&*evaluator, &readers.encode_peak) {
                        Some(peak) => self.note_conversion(peak),
                        None => self.note_unmeasured(),
                    }
                }
                data.map(Some)
            };
        let result = run();
        if result.is_err() {
            let mut readers = self.engine.data_readers.borrow_mut();
            readers.evaluator = None;
            readers.functions.clear();
            readers.default_function = None;
            readers.encode_peak.set(None);
        }
        result
    }
    pub(crate) fn lower_form_in_view(
        &self,
        source: &crate::compiler_data::Source,
        tree: &crate::SyntaxTree,
        root: crate::NodeId,
        view: &crate::compiler_reader::NamespaceView,
        discards: &[crate::NodeId],
        bindings: Option<&crate::compiler_reader::BindingResolver<'_>>,
    ) -> Result<Form, crate::compiler_data::ReadError> {
        let reader = |tag: &Name,
                      value: &crate::compiler_data::Datum,
                      location: &crate::compiler_data::SourceSpan| {
            let value = self.call_compiler_data_reader(tag, value)?;
            if let Some(value) = &value {
                let size = Form::from_data(
                    value.clone(),
                    location.clone(),
                    crate::compiler_data::Origin::SuppliedData,
                )
                .nodes()
                .len();
                self.engine.charge_nodes(self.budget_exempt(), size);
            }
            Ok(value)
        };
        crate::compiler_reader::lower_form_with_reader(
            source,
            tree,
            root,
            view,
            discards,
            Some(&reader),
            bindings,
        )
    }
    /// Configure imports without loading or evaluating code. Filesystem compilation
    /// registers source dependencies first.
    pub(crate) fn set_interactive_imports(
        &mut self,
        caller: &str,
        imports: Vec<MacroImport>,
    ) -> Result<(), String> {
        let current = self.tables.imports.entry_or_default(caller.to_owned());
        for import in imports {
            if let Some(alias) = &import.alias
                && current.iter().any(|old| {
                    old.alias.as_ref() == Some(alias) && old.namespace != import.namespace
                })
            {
                return Err(format!("conflicting namespace alias: {alias}"));
            }
            if let Some(old) = current
                .iter_mut()
                .find(|old| old.namespace == import.namespace && old.alias == import.alias)
            {
                for name in import.refers {
                    if !old.refers.contains(&name) {
                        old.refers.push(name);
                    }
                }
            } else {
                current.push(import);
            }
        }
        Ok(())
    }
    /// Configure `caller`'s imports as [`Self::set_interactive_imports`]
    /// does, replacing the ones it had: a session's `ns` form declares them
    /// all. On an error the previous imports stay.
    pub(crate) fn replace_interactive_imports(
        &mut self,
        caller: &str,
        imports: Vec<MacroImport>,
    ) -> Result<(), String> {
        let previous = self.tables.imports.remove(caller);
        let result = self.set_interactive_imports(caller, imports);
        if result.is_err() {
            match previous {
                Some(previous) => self.tables.imports.insert(caller.to_owned(), previous),
                None => self.tables.imports.remove(caller),
            };
        }
        result
    }
    pub fn set_imports(&mut self, caller: &str, imports: Vec<MacroImport>) -> Result<(), String> {
        let mut aliases = HashMap::new();
        let mut refers = HashSet::new();
        for import in &imports {
            for name in &import.refers {
                if !refers.insert(name.clone()) {
                    return Err(format!("duplicate macro refer: {name}"));
                }
            }
            if let Some(alias) = &import.alias {
                if matches!(alias.as_str(), "cljs.core" | "clojure.core")
                    && alias != &import.namespace
                {
                    return Err(format!("reserved core macro alias: {alias}"));
                }
                if let Some(previous) = aliases.insert(alias.clone(), import.namespace.clone())
                    && previous != import.namespace
                {
                    return Err(format!("conflicting macro alias: {alias}"));
                }
                if alias != &import.namespace
                    && (alias == caller || imports.iter().any(|i| &i.namespace == alias))
                {
                    return Err(format!(
                        "macro alias {alias} conflicts with macro namespace qualifier"
                    ));
                }
            }
        }
        for import in &imports {
            for name in &import.refers {
                if matches!(import.namespace.as_str(), "cljs.core" | "clojure.core")
                    && core_macro(name)
                {
                    continue;
                }
                if !self.has_macro(&import.namespace, name)? {
                    return Err(format!(
                        "macro import {}/{name} does not name a public macro",
                        import.namespace
                    ));
                }
            }
        }
        self.tables.imports.insert(caller.to_owned(), imports);
        self.tables.renames.remove(caller);
        self.tables.namespace_symbols.remove(caller);
        self.tables.namespace_docs.remove(caller);
        Ok(())
    }
    pub(crate) fn set_namespace_symbol(
        &mut self,
        namespace: &str,
        symbol: crate::compiler_data::Datum,
        doc: Option<crate::compiler_data::Datum>,
    ) {
        self.tables
            .namespace_symbols
            .insert(namespace.to_owned(), symbol);
        if let Some(doc) = doc {
            self.tables.namespace_docs.insert(namespace.to_owned(), doc);
        }
    }
    /// `namespace`'s symbol as its `ns` form named it, with the form's
    /// metadata, docstring and attribute map as its metadata.
    pub(crate) fn namespace_symbol(&self, namespace: &str) -> Option<&crate::compiler_data::Datum> {
        self.tables.namespace_symbols.get(namespace)
    }
    /// Replace `namespace`'s symbol and docstring in `&env` ([`Self::set_namespace_symbol`]),
    /// or forget them: a session's `ns` form without metadata has none.
    pub(crate) fn set_namespace_metadata(
        &mut self,
        namespace: &str,
        symbol: Option<(
            crate::compiler_data::Datum,
            Option<crate::compiler_data::Datum>,
        )>,
    ) {
        self.tables.namespace_symbols.remove(namespace);
        self.tables.namespace_docs.remove(namespace);
        if let Some((symbol, doc)) = symbol {
            self.set_namespace_symbol(namespace, symbol, doc);
        }
    }
    /// What `prepare_source` and analysis declared for `namespace`: its
    /// imports, renamed macros and `:import`ed host names, and its `ns`
    /// form's docstring ([`crate::artifact_capture`]).
    pub(crate) fn namespace_declarations(&self, namespace: &str) -> NamespaceDeclarations<'_> {
        NamespaceDeclarations {
            imports: self
                .tables
                .imports
                .get(namespace)
                .map_or(&[], Vec::as_slice),
            renames: self
                .tables
                .renames
                .get(namespace)
                .map_or(&[], Vec::as_slice),
            namespace_imports: self
                .tables
                .namespace_imports
                .get(namespace)
                .map_or(&[], Vec::as_slice),
            doc: self.tables.namespace_docs.get(namespace),
        }
    }
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn namespace_metadata(&self, namespace: &str) -> NamespaceMetadata {
        let declarations = self.namespace_declarations(namespace);
        let prefix = format!("{namespace}/");
        let mut bindings: Vec<_> = self
            .tables
            .source_bindings
            .iter()
            .filter_map(|(key, kind)| Some((key.strip_prefix(&prefix)?.to_owned(), *kind)))
            .collect();
        bindings.sort_by(|a, b| a.0.cmp(&b.0));
        let mut runtime_vars: Vec<_> = self
            .tables
            .runtime_vars
            .iter()
            .filter_map(|(key, var)| Some((key.strip_prefix(&prefix)?.to_owned(), *var)))
            .collect();
        runtime_vars.sort_by(|a, b| a.0.cmp(&b.0));
        let macros = self
            .source_macro_names(namespace)
            .into_iter()
            .map(|name| {
                let declaration =
                    self.tables.javascript_macros[&format!("{namespace}/{name}")].published();
                (name, declaration)
            })
            .collect();
        NamespaceMetadata {
            namespace: namespace.to_owned(),
            imports: declarations.imports.to_vec(),
            renames: declarations.renames.to_vec(),
            namespace_imports: declarations.namespace_imports.to_vec(),
            symbol: self.namespace_symbol(namespace).cloned(),
            doc: declarations.doc.cloned(),
            bindings,
            runtime_vars,
            macros,
        }
    }
    /// O(own_bindings) incremental variant of [`Self::namespace_metadata`]:
    /// extracts only the entries added or updated since `before` (the wave
    /// snapshot environment) and reports whether any key outside `namespace/`
    /// was mutated in `source_bindings`, `runtime_vars`, or `javascript_macros`.
    pub(crate) fn namespace_metadata_since(
        &self,
        namespace: &str,
        before: &MacroEnvironment,
    ) -> (NamespaceMetadata, bool) {
        let declarations = self.namespace_declarations(namespace);
        let prefix = format!("{namespace}/");
        let mut mutated_foreign = false;

        let mut bindings = Vec::new();
        let mut seen_bindings = std::collections::HashSet::new();
        for key in self
            .tables
            .source_bindings
            .changed_keys(&before.tables.source_bindings)
        {
            if !seen_bindings.insert(key.as_str()) {
                continue;
            }
            let current = self.tables.source_bindings.get(key);
            if current == before.tables.source_bindings.get(key) {
                continue;
            }
            if let Some(member) = key.strip_prefix(&prefix) {
                if let Some(&kind) = current {
                    bindings.push((member.to_owned(), kind));
                }
            } else {
                mutated_foreign = true;
            }
        }
        bindings.sort_by(|a, b| a.0.cmp(&b.0));

        let mut runtime_vars = Vec::new();
        let mut seen_vars = std::collections::HashSet::new();
        for key in self
            .tables
            .runtime_vars
            .changed_keys(&before.tables.runtime_vars)
        {
            if !seen_vars.insert(key.as_str()) {
                continue;
            }
            let current = self.tables.runtime_vars.get(key);
            if current == before.tables.runtime_vars.get(key) {
                continue;
            }
            if let Some(member) = key.strip_prefix(&prefix) {
                if let Some(&var) = current {
                    runtime_vars.push((member.to_owned(), var));
                }
            } else {
                mutated_foreign = true;
            }
        }
        runtime_vars.sort_by(|a, b| a.0.cmp(&b.0));

        let mut macros = Vec::new();
        let mut seen_macros = std::collections::HashSet::new();
        for key in self
            .tables
            .javascript_macros
            .changed_keys(&before.tables.javascript_macros)
        {
            if !seen_macros.insert(key.as_str()) {
                continue;
            }
            let current = self.tables.javascript_macros.get(key);
            let prev = before.tables.javascript_macros.get(key);
            let same = match (current, prev) {
                (Some(a), Some(b)) => a.generation() == b.generation(),
                (None, None) => true,
                _ => false,
            };
            if same {
                continue;
            }
            if let Some(member) = key.strip_prefix(&prefix) {
                if let Some(declaration) = current {
                    macros.push((member.to_owned(), declaration.published()));
                }
            } else {
                mutated_foreign = true;
            }
        }
        macros.sort_by(|a, b| a.0.cmp(&b.0));

        (
            NamespaceMetadata {
                namespace: namespace.to_owned(),
                imports: declarations.imports.to_vec(),
                renames: declarations.renames.to_vec(),
                namespace_imports: declarations.namespace_imports.to_vec(),
                symbol: self.namespace_symbol(namespace).cloned(),
                doc: declarations.doc.cloned(),
                bindings,
                runtime_vars,
                macros,
            },
            mutated_foreign,
        )
    }
    /// Publish only this namespace's tables, retaining all other namespaces
    /// and the receiving host's engine, configuration and analysis counters.
    /// Published macro code binds lazily to the receiver's evaluator; no
    /// callable handle from the declaring thread is installed here.
    pub(crate) fn publish_namespace_metadata(
        &mut self,
        metadata: &NamespaceMetadata,
    ) -> Result<(), String> {
        let namespace = &metadata.namespace;
        // Reject a phase conflict before publishing any of the snapshot.
        for (name, kind) in &metadata.bindings {
            let key = format!("{namespace}/{name}");
            if self
                .tables
                .source_bindings
                .get(&key)
                .is_some_and(|old| old != kind)
            {
                return Err(format!(
                    "binding {key} cannot change between an ordinary Var and a compile-time macro; use distinct names for the two phases"
                ));
            }
        }
        self.restore_namespace_declarations(
            namespace,
            metadata.imports.clone(),
            metadata.renames.clone(),
            metadata.namespace_imports.clone(),
            metadata.symbol.clone(),
            metadata.doc.clone(),
        );
        for (name, kind) in &metadata.bindings {
            self.register_source_binding(namespace, name, *kind)?;
        }
        for (name, var) in &metadata.runtime_vars {
            self.register_runtime_var(namespace, name, var.private, var.function)?;
        }
        for (name, declaration) in &metadata.macros {
            self.install_javascript_macro(format!("{namespace}/{name}"), declaration.published());
        }
        self.engine.namespace_environment = Default::default();
        self.engine.reader_environment = Default::default();
        Ok(())
    }
    /// Restore what `prepare_source` and analysis declared for a namespace
    /// installed from its artifact (`crate::artifact_install`), as
    /// [`Self::namespace_declarations`] and [`Self::namespace_symbol`] read
    /// them back. Its imports were checked when it was compiled.
    pub(crate) fn restore_namespace_declarations(
        &mut self,
        namespace: &str,
        imports: Vec<MacroImport>,
        renames: Vec<(String, String, String)>,
        namespace_imports: Vec<(String, String)>,
        symbol: Option<crate::compiler_data::Datum>,
        doc: Option<crate::compiler_data::Datum>,
    ) {
        self.tables.imports.insert(namespace.to_owned(), imports);
        self.tables.renames.insert(namespace.to_owned(), renames);
        self.tables
            .namespace_imports
            .insert(namespace.to_owned(), namespace_imports);
        self.tables.namespace_symbols.remove(namespace);
        self.tables.namespace_docs.remove(namespace);
        if let Some(symbol) = symbol {
            self.tables
                .namespace_symbols
                .insert(namespace.to_owned(), symbol);
        }
        if let Some(doc) = doc {
            self.tables.namespace_docs.insert(namespace.to_owned(), doc);
        }
    }
    /// Declare a macro of an installed namespace (`crate::artifact_install`)
    /// for later expansions, without evaluating its function yet.
    pub(crate) fn install_javascript_macro(
        &mut self,
        key: String,
        declaration: crate::compiler_bootstrap::CompiledMacro,
    ) {
        self.insert_javascript_macro(key, declaration);
        self.engine.macro_environment = Default::default();
    }
    /// Whether `namespace/name` is a Var of the compile-time session, and
    /// whether it is private.
    pub(crate) fn runtime_var(&self, key: &str) -> Option<bool> {
        self.tables.runtime_vars.get(key).map(|var| var.private)
    }
    /// Whether `namespace/name` is a Var of the compile-time session whose
    /// definition is a function ([`RuntimeVar::function`]).
    pub(crate) fn runtime_function(&self, key: &str) -> bool {
        self.tables
            .runtime_vars
            .get(key)
            .is_some_and(|var| var.function)
    }
    pub(crate) fn data_reader_count(&self) -> usize {
        self.tables.data_readers.len()
    }
    pub(crate) fn set_renames(&mut self, caller: &str, renames: Vec<(String, String, String)>) {
        self.tables.renames.insert(caller.to_owned(), renames);
    }
    /// A frame for analysis on this thread: this host's environment as it
    /// is now ([`Self::environment`]) with the binding's engines, caches,
    /// counters and session ([`EngineBinding`]).
    pub(crate) fn macro_analysis_frame(&self) -> Self {
        Self::from_parts(self.environment(), self.engine.frame())
    }
    /// The sendable part of an analysis frame of this host: what was
    /// declared up to now, and nothing declared after. A worker binds it to
    /// an engine of its own ([`Self::bind`]).
    pub(crate) fn environment(&self) -> MacroEnvironment {
        MacroEnvironment {
            limits: self.limits,
            evaluator_options: self.evaluator_options.clone(),
            opaque_packages: self.opaque_packages,
            tables: MacroTables {
                bootstrap_seed: true,
                ..self.tables.clone()
            },
        }
    }
    /// The host's two parts as they are, which [`Self::from_parts`] puts
    /// back together: the compilation catalog keeps a unit's environment,
    /// from which any thread may analyze it, and the thread that registered
    /// the unit keeps the binding (docs/compiler-concurrency.md, "As built
    /// (light-cljs-335)").
    pub(crate) fn into_parts(self) -> (MacroEnvironment, EngineBinding) {
        let Self {
            limits,
            evaluator_options,
            opaque_packages,
            tables,
            engine,
        } = self;
        let environment = MacroEnvironment {
            limits,
            evaluator_options,
            opaque_packages,
            tables,
        };
        (environment, engine)
    }
    pub(crate) fn from_parts(environment: MacroEnvironment, engine: EngineBinding) -> Self {
        let MacroEnvironment {
            limits,
            evaluator_options,
            opaque_packages,
            tables,
        } = environment;
        Self {
            limits,
            evaluator_options,
            opaque_packages,
            tables,
            engine,
        }
    }
    /// A host that analyzes on this thread from `environment`, which may
    /// have been made on another, bound to `evaluator`, a compile-time
    /// engine made on this thread. The evaluator gets the host's settings
    /// and the process-wide bootstrap units, which no thread compiles a
    /// second time, as the engine of a fresh compilation would; without
    /// one, the host analyzes only what runs no macro in an engine.
    ///
    /// The binding starts with no session, empty environment caches and
    /// zero counters. Source macros declared in another engine are not
    /// callable in this one: their functions are values of the engine that
    /// evaluated them, which this one refuses (docs/compiler-concurrency.md,
    /// "As built (light-cljs-334)").
    // Tests bind worker hosts today; the pool's workers will (light-cljs-338, 339).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn bind(
        environment: MacroEnvironment,
        evaluator: Option<std::rc::Rc<dyn crate::compiler_evaluator::CompilerEvaluator>>,
    ) -> Result<Self, String> {
        let mut host = Self::from_parts(
            environment,
            EngineBinding {
                foreign: true,
                ..Default::default()
            },
        );
        if let Some(evaluator) = evaluator {
            host.prepare_compiler_evaluator(evaluator.as_ref())
                .map_err(|e| e.to_string())?;
            host.engine.bootstrap = Some(crate::compiler_bootstrap::bind(evaluator)?);
        }
        Ok(host)
    }
    /// The build configuration `light.build/config` answers in the
    /// compilations this host analyzes, as `--config KEY=EDN` gives it.
    /// Every namespace they record in a dependency manifest depends on its
    /// fingerprint.
    pub fn set_build_configuration(
        &mut self,
        configuration: crate::build_services::BuildConfiguration,
    ) {
        self.tables.configuration = std::sync::Arc::new(configuration);
    }
    pub fn build_configuration(&self) -> &crate::build_services::BuildConfiguration {
        &self.tables.configuration
    }
    /// Log an observation for the dependency manifest, if one is recorded.
    pub(crate) fn observe(
        &self,
        record: impl FnOnce(&mut crate::dependency_manifest::ObservationLog),
    ) {
        forbid_engine_entry("a dependency observation");
        // A unit a worker analyzes logs in its record, which the
        // coordinator adds to the compilation's log where it charges it.
        let Some(record) = record_observation(record) else {
            return;
        };
        if let Some(log) = self.engine.dependency_log.borrow_mut().as_mut() {
            record(log);
        }
    }
    /// Whether this analysis measures its logical work for an artifact's
    /// accounting ([`WorkMarks`]): in a unit this thread records, whether
    /// the compilation captures; otherwise whether its marks measure.
    pub(crate) fn measures_work(&self) -> bool {
        MacroFreeUnit::captures().unwrap_or_else(|| self.engine.work.measuring.get())
    }
    /// Whether this analysis frame compiles a compiler-owned bundled library,
    /// whose expansions do not count against `--macro-expansions` or
    /// `--macro-nodes`.
    pub(crate) fn budget_exempt(&self) -> bool {
        self.tables.budget_exempt
    }
    /// Set whether this host is compiling a compiler-owned bundled library,
    /// returning the previous value.
    pub(crate) fn set_budget_exempt(&mut self, exempt: bool) -> bool {
        std::mem::replace(&mut self.tables.budget_exempt, exempt)
    }
    /// The per-conversion node bound ([`CONVERSION_NODE_LIMIT`]).
    pub(crate) fn conversion_node_limit(&self) -> usize {
        #[cfg(all(test, light_bbp))]
        if let Some(nodes) = self.tables.bbp_conversion_limit {
            return nodes;
        }
        CONVERSION_NODE_LIMIT
    }
    /// Note that the namespace generated room for `extra`
    /// nodes beyond those generated so far ([`WorkMarks::node_peak`]), or
    /// record it in the unit this thread records, where it is charged.
    pub(crate) fn note_node_room(&self, extra: usize) {
        if self.budget_exempt() {
            return;
        }
        if !record_capture(|| UnitEvent::Room(extra)) {
            WorkMarks::note(
                &self.engine.work.node_peak,
                self.engine.generated_nodes.get().saturating_add(extra),
            );
        }
    }
    /// [`WorkMarks::conversion_peak`], as [`Self::note_node_room`].
    pub(crate) fn note_conversion(&self, nodes: usize) {
        if self.budget_exempt() {
            return;
        }
        if !record_capture(|| UnitEvent::Conversion(nodes)) {
            WorkMarks::note(&self.engine.work.conversion_peak, nodes);
        }
    }
    /// [`WorkMarks::unmeasured`], as [`Self::note_node_room`].
    pub(crate) fn note_unmeasured(&self) {
        if !record_capture(|| UnitEvent::Unmeasured) {
            self.engine.work.unmeasured.set(true);
        }
    }
    /// Whether the source macro calls this analysis expands are captured
    /// for an artifact's provenance ([`Self::capture_expansion`]).
    pub(crate) fn captures_expansions(&self) -> bool {
        MacroFreeUnit::captures()
            .unwrap_or_else(|| self.session_handle().is_some_and(|s| s.capturing()))
    }
    /// Capture a source macro call expanded: in the session, or in the unit
    /// this thread records, whose charge captures it in the session in
    /// unit order (light-cljs-374).
    pub(crate) fn capture_expansion(
        &self,
        expansion: crate::compilation_session::CapturedExpansion,
    ) {
        let mut expansion = Some(expansion);
        if !record_capture(|| UnitEvent::Captured(Box::new(expansion.take().unwrap())))
            && let (Some(session), Some(expansion)) = (self.session_handle(), expansion)
        {
            session.capture_expansion(expansion);
        }
    }
    pub(crate) fn defers_source_units(&self) -> bool {
        !self.tables.bootstrap_seed
    }
    /// Reset only this analysis frame's per-unit [`WorkMarks`] counters while
    /// preserving persistent per-isolate caches ([`WorkCache`]).
    pub(crate) fn reset_unit_work(&mut self) {
        self.engine.work = Default::default();
    }
    /// Start a new session operation's logical budget in the shared counters.
    pub(crate) fn reset_expansion_budget(&self) {
        self.engine.expansions.set(0);
        self.engine.generated_nodes.set(0);
        self.engine.exempt_expansions.set(0);
        self.engine.exempt_nodes.set(0);
        self.engine.work.charged_expansions.set(0);
        if let Some(session) = self.session_handle() {
            session.reset_charged();
        }
    }
    /// Begin measuring the next namespace's logical work
    /// ([`WorkMarks`]): its counts start here, and its marks from nothing.
    pub(crate) fn begin_namespace_work(&self) -> WorkStart {
        let work = &self.engine.work;
        work.measuring.set(true);
        work.node_peak.set(self.engine.generated_nodes.get());
        work.macro_depth.set(0);
        work.analysis_depth.set(0);
        work.unit_depth.set(0);
        work.conversion_peak.set(0);
        work.unmeasured.set(false);
        self.engine.work_cache.encode_peak_clean.set(false);
        WorkStart {
            expansions: self.engine.expansions.get(),
            generated_nodes: self.engine.generated_nodes.get(),
        }
    }
    /// The macro calls the compilation executed: its charged expansions less
    /// those installed artifacts charged, plus its exempt bundled-library
    /// expansions.
    pub(crate) fn executed_expansions(&self) -> usize {
        (self.engine.expansions.get() - self.engine.work.charged_expansions.get())
            + self.engine.exempt_expansions.get()
    }
    /// Why the compilation's compile-time work cannot go on: its session's
    /// execution control, or `control`, is cancelled or terminal. Checked
    /// with [`crate::evaluator::ExecutionControl::check`].
    pub(crate) fn halted(
        &self,
        control: Option<&crate::evaluator::ExecutionControl>,
    ) -> Option<String> {
        let session = self.engine.interactive_control.clone().or_else(|| {
            self.engine
                .bootstrap
                .as_ref()
                .map(|b| b.evaluator.control())
        });
        control
            .into_iter()
            .chain(session.as_ref())
            .find_map(|control| control.check().err())
            .map(|error| error.0)
    }
    pub(crate) fn session_handle(
        &self,
    ) -> Option<std::rc::Rc<crate::compilation_session::CompilationSession>> {
        self.engine.session_handle()
    }
    #[cfg(light_bbp)]
    pub(crate) fn use_form_graphs(&self, _eligible: impl FnOnce() -> bool) -> bool {
        #[cfg(test)]
        {
            if self.tables.bbp_reference {
                return false;
            }
            if self.engine.bbp_fixture.is_some() {
                return true;
            }
        }
        // The legacy subprocess Goose form-graph runner was removed when
        // light-cljs switched to the in-process Rust BBP VM; always use the
        // in-process BBP evaluator unless a test attaches a fixture session.
        false
    }
    pub(crate) fn has_source_value(&self, namespace: &str, name: &str) -> bool {
        self.tables.source_bindings.get_parts(namespace, name) == Some(&SourceBindingKind::Value)
    }
    pub(crate) fn begin_compilation(&mut self) {
        if !self.tables.bootstrap_seed {
            let mut readers = self.engine.data_readers.borrow_mut();
            readers.evaluator = None;
            readers.functions.clear();
            readers.default_function = None;
            drop(readers);
            self.engine.bootstrap = None;
            self.tables.javascript_macros.clear();
            self.tables.macro_version = next_macro_version();
            self.tables.macro_names.clear();
            self.tables.macro_bindings.clear();
            self.tables.next_macro_binding = 0;
            self.engine.macro_environment = Default::default();
            self.engine.namespace_environment = Default::default();
            self.engine.local_environment = Default::default();
            self.engine.reader_environment = Default::default();
            self.engine.elidable_sizes = Default::default();
            self.engine.work_cache = Default::default();
            self.tables.source_bindings.clear();
            self.engine.session = Some(crate::compilation_session::CompilationSession::new());
            #[cfg(all(test, light_bbp))]
            if let Some(fixture) = &self.engine.bbp_fixture {
                fixture.begin_compilation();
                self.engine
                    .session
                    .as_ref()
                    .unwrap()
                    .shared()
                    .attach_bbp_fixture(fixture.clone());
            }
            self.engine.session_ref = std::rc::Weak::new();
        }
        self.engine.expansions = Default::default();
        self.engine.generated_nodes = Default::default();
        self.engine.exempt_expansions = Default::default();
        self.engine.exempt_nodes = Default::default();
        self.engine.work = Default::default();
        self.tables.budget_exempt = false;
        self.engine.reader_declared = Default::default();
        self.tables.reader_generation =
            READER_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.tables.runtime_vars.clear();
        self.tables.namespace_imports.clear();
    }
    pub(crate) fn register_source_binding(
        &mut self,
        namespace: &str,
        name: &str,
        kind: SourceBindingKind,
    ) -> Result<(), String> {
        let key = format!("{namespace}/{name}");
        if self
            .tables
            .source_bindings
            .get(&key)
            .is_some_and(|previous| *previous != kind)
        {
            return Err(format!(
                "binding {key} cannot change between an ordinary Var and a compile-time macro; use distinct names for the two phases"
            ));
        }
        self.tables.source_bindings.insert(key, kind);
        Ok(())
    }
    pub(crate) fn register_runtime_var(
        &mut self,
        namespace: &str,
        name: &str,
        private: bool,
        function: bool,
    ) -> Result<(), String> {
        forbid_definition();
        self.register_source_binding(namespace, name, SourceBindingKind::Value)?;
        self.tables.runtime_vars.insert(
            format!("{namespace}/{name}"),
            RuntimeVar { private, function },
        );
        Ok(())
    }
    pub(crate) fn source_namespace<'a>(
        &'a self,
        caller: &'a str,
        qualifier: &'a str,
    ) -> Option<&'a str> {
        if caller == qualifier {
            return Some(caller);
        }
        self.tables
            .imports
            .get(caller)
            .into_iter()
            .flatten()
            .find(|i| i.alias.as_deref() == Some(qualifier) || i.namespace == qualifier)
            .map(|i| i.namespace.as_str())
    }
    pub(crate) fn source_binding_private(&self, namespace: &str, name: &str) -> bool {
        if self
            .tables
            .runtime_vars
            .get(&format!("{namespace}/{name}"))
            .is_some_and(|var| var.private)
        {
            return true;
        }
        self.tables
            .javascript_macros
            .get_parts(namespace, name)
            .and_then(|m| m.metadata.as_ref())
            .and_then(|m| {
                m.get(&crate::compiler_data::DataBuilder.keyword(Name::new(None, "private")))
                    .ok()
                    .flatten()
            })
            .is_some_and(|v| {
                !matches!(
                    v.inspect(),
                    crate::compiler_data::DatumView::Nil
                        | crate::compiler_data::DatumView::Boolean(false)
                )
            })
    }
    pub(crate) fn add_namespace_imports(
        &mut self,
        namespace: &str,
        imports: Vec<(String, String)>,
    ) {
        let current = self
            .tables
            .namespace_imports
            .entry_or_default(namespace.to_owned());
        for import in imports {
            if !current.contains(&import) {
                current.push(import);
            }
        }
    }
    pub(crate) fn set_namespace_imports(
        &mut self,
        namespace: &str,
        imports: Vec<(String, String)>,
    ) {
        self.tables
            .namespace_imports
            .insert(namespace.to_owned(), imports);
    }
    pub(crate) fn definition_macro(&self, caller: &str, operator: &str) -> Option<String> {
        let imports = self
            .tables
            .imports
            .get(caller)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let target = if let Some((qualifier, name)) = operator.split_once('/') {
            imports
                .iter()
                .find(|i| i.namespace == qualifier || i.alias.as_deref() == Some(qualifier))
                .map(|i| (i.namespace.as_str(), name))
        } else if let Some((_, ns, name)) = self
            .tables
            .renames
            .get(caller)
            .into_iter()
            .flatten()
            .find(|(local, _, _)| local == operator)
        {
            Some((ns.as_str(), name.as_str()))
        } else {
            imports
                .iter()
                .find(|i| i.refers.iter().any(|n| n == operator))
                .map(|i| (i.namespace.as_str(), operator))
        };
        target
            .filter(|(ns, name)| is_definition_macro(ns, name))
            .map(|(_, name)| name.into())
    }

    pub(crate) fn has_macro(&mut self, namespace: &str, name: &str) -> Result<bool, String> {
        if matches!(namespace, "cljs.core" | "clojure.core") {
            return Ok(core_macro(name));
        }
        if self
            .tables
            .javascript_macros
            .get_parts(namespace, name)
            .is_some()
        {
            return Ok(!self.source_binding_private(namespace, name));
        }
        Ok(false)
    }
    pub(crate) fn resolves_macro(
        &mut self,
        caller: &str,
        operator: &str,
        shadow_core: bool,
    ) -> Result<bool, String> {
        match self.macro_name(caller, operator, shadow_core) {
            Some((namespace, name)) => self.has_macro(&namespace, &name),
            None => Ok(false),
        }
    }

    pub(crate) fn macro_name(
        &self,
        caller: &str,
        operator: &str,
        shadow_core: bool,
    ) -> Option<(String, String)> {
        let imports = self
            .tables
            .imports
            .get(caller)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if let Some((qualifier, name)) = operator.split_once('/') {
            if qualifier == "cljs.core" || qualifier == "clojure.core" {
                core_macro(name).then(|| ("clojure.core".to_owned(), name.to_owned()))
            } else {
                imports
                    .iter()
                    .find(|i| i.namespace == qualifier || i.alias.as_deref() == Some(qualifier))
                    .and_then(|i| {
                        // An alias of the core namespace names a macro only when
                        // the core name is one: `c/concat` is the function.
                        if i.namespace == "cljs.core" || i.namespace == "clojure.core" {
                            core_macro(name).then(|| ("clojure.core".to_owned(), name.to_owned()))
                        } else {
                            Some((i.namespace.clone(), name.to_owned()))
                        }
                    })
            }
        } else if let Some((_, namespace, name)) = self
            .tables
            .renames
            .get(caller)
            .into_iter()
            .flatten()
            .find(|(local, _, _)| local == operator)
        {
            Some((namespace.clone(), name.clone()))
        } else {
            imports
                .iter()
                .find(|i| i.refers.iter().any(|n| n == operator))
                .map(|i| (i.namespace.clone(), operator.to_owned()))
                .or_else(|| {
                    (!shadow_core && core_macro(operator))
                        .then(|| ("clojure.core".to_owned(), operator.to_owned()))
                })
        }
    }
    /// `site`, the operator as spelled and the call's span, is recorded
    /// with the attempt in a macro-free unit ([`record_native_expansion`]).
    pub(crate) fn expand_compiler_seed(
        &mut self,
        form: &Form,
        name: &Name,
        site: Option<(&str, &std::ops::Range<usize>)>,
        _runtime_reflection: bool,
    ) -> Result<Option<Form>, String> {
        let builder = crate::compiler_data::DataBuilder;
        let extended = crate::compiler_destructuring::expand(&builder, form, name)?;
        let parts = form.data().elements()?;
        let operation = String::from_utf16_lossy(name.name());
        let minimum = match operation.as_ref() {
            "let" | "loop" | "letfn" | "fn" => 1,
            "defn" | "defn-" => 2,
            _ => 0,
        };
        if parts.len() < minimum + 1 {
            return Err(format!("{operation} requires arguments"));
        }
        let mut args = vec![builder.nil(), builder.nil()];
        args.extend_from_slice(&parts[1..]);
        // `(^:async fn ...)` keeps its metadata on the `fn*` it expands to,
        // where analysis reads it, as upstream's `fn*` reads its symbol's.
        let asynchronous =
            operation == "fn" && crate::compiler_binding_macros::asynchronous(&builder, &parts[0])?;
        let expanded = if let Some(expanded) = extended {
            Some(if asynchronous {
                let data =
                    crate::compiler_binding_macros::mark_asynchronous(&builder, &expanded.data())?;
                Form::from_expansion(data, form, name.clone())
            } else {
                expanded
            })
        } else {
            use crate::compiler_binding_macros as seed;
            let data = match String::from_utf16_lossy(name.name()).as_str() {
                "let" => Some(seed::let_macro(&mut { builder }, &args)),
                "loop" => Some(seed::loop_macro(&mut { builder }, &args)),
                "fn" => Some(seed::fn_macro(&mut { builder }, &args)),
                "letfn" => Some(seed::letfn_macro(&mut { builder }, &args)),
                "defn" => Some(seed::defn_macro(&mut { builder }, &args)),
                "defn-" => Some(seed::private_defn(&mut { builder }, &args)),
                "assert" => {
                    if !(2..=3).contains(&parts.len()) {
                        return Err("assert requires a condition and optional message".into());
                    }
                    Some(seed::call(&builder, "compiler-assert*", &parts[1..]))
                }
                _ => None,
            };
            data.transpose()?
                .map(|data| {
                    if asynchronous {
                        seed::mark_asynchronous(&builder, &data)
                    } else {
                        Ok(data)
                    }
                })
                .transpose()?
                .map(|data| Form::from_expansion(data, form, name.clone()))
        };
        let expanded = match expanded {
            Some(form) => Some(form),
            None => self.expand_namespace_reflection(form, name)?,
        };
        if let Some(expanded) = &expanded {
            let exempt = self.budget_exempt();
            let nodes = expanded.nodes().len();
            if let Some((operator, span)) = site {
                record_native_expansion(|| NativeExpansion {
                    nodes,
                    operator: operator.to_owned(),
                    span: span.clone(),
                    exempt,
                });
            }
            self.engine.charge_expansion(exempt, nodes);
        }
        Ok(expanded)
    }
    /// Macro identity/metadata is source reflection; its executable closure remains private.
    pub(crate) fn reflected_macro(
        &self,
        caller: &str,
        requested: &str,
    ) -> Option<(String, String, Option<crate::compiler_data::Datum>)> {
        if let Some(key) = self.source_macro_key(caller, requested)
            && let Some(declaration) = self.tables.javascript_macros.get(&key)
        {
            let (namespace, name) = key.split_once('/')?;
            return Some((namespace.into(), name.into(), declaration.metadata.clone()));
        }
        let (namespace, name) = requested
            .split_once('/')
            .unwrap_or(("cljs.core", requested));
        if matches!(namespace, "cljs.core" | "clojure.core")
            && !self.has_source_value(caller, requested)
            && crate::CoreFnId::resolve(name).is_none()
            && (core_macro(name) || is_definition_macro(namespace, name))
        {
            return Some(("cljs.core".into(), name.into(), None));
        }
        None
    }
    fn expand_namespace_reflection(
        &self,
        form: &Form,
        name: &Name,
    ) -> Result<Option<Form>, String> {
        let operation = String::from_utf16_lossy(name.name());
        let operation = operation.strip_prefix("compiler-").unwrap_or(&operation);
        if !matches!(
            operation,
            "ns-publics" | "ns-interns" | "ns-imports" | "ns-refers"
        ) {
            return Ok(None);
        }
        let run = || -> Result<_, Box<dyn std::error::Error>> {
            let parts = form.data().elements()?;
            let quoted = if parts.len() == 2 {
                parts[1].elements().unwrap_or_default()
            } else {
                vec![]
            };
            if quoted.len() != 2
                || !matches!(quoted[0].inspect(), crate::compiler_data::DatumView::Symbol(n) if n == Name::new(None,"quote"))
                || !matches!(
                    quoted[1].inspect(),
                    crate::compiler_data::DatumView::Symbol(_)
                )
            {
                return Err(format!("Argument to {operation} must be a quoted symbol").into());
            }
            let crate::compiler_data::DatumView::Symbol(namespace) = quoted[1].inspect() else {
                unreachable!()
            };
            let namespace = String::from_utf16(namespace.name())?;
            let c = crate::compiler_data::DataBuilder;
            if !matches!(namespace.as_str(), "cljs.core" | "clojure.core") {
                self.engine
                    .reflected_namespaces
                    .borrow_mut()
                    .push(namespace.clone());
                self.observe(|log| {
                    log.named(&namespace, crate::dependency_manifest::EdgeKinds::OBSERVED)
                });
            }
            let mut declarations = if operation == "ns-refers" {
                self.reader_refers(&namespace)
                    .into_iter()
                    .map(|(local, ns, original)| (local, format!("{ns}/{original}")))
                    .collect()
            } else if operation == "ns-imports" {
                self.tables
                    .namespace_imports
                    .get(&namespace)
                    .cloned()
                    .unwrap_or_default()
            } else {
                self.tables
                    .runtime_vars
                    .iter()
                    .filter_map(|(key, var)| {
                        let (owner, local) = key.split_once('/')?;
                        (owner == namespace && (operation == "ns-interns" || !var.private))
                            .then(|| (local.to_owned(), key.clone()))
                    })
                    .collect()
            };
            if matches!(operation, "ns-interns" | "ns-publics") {
                if matches!(namespace.as_str(), "cljs.core" | "clojure.core") {
                    declarations.extend(
                        crate::compiler_reader::core_public_bindings()
                            .filter(|(local, _)| {
                                crate::CoreFnId::resolve(local).is_some()
                                    || crate::compiler_names::core_macro(local)
                                    || crate::compiler_names::is_definition_macro(
                                        "cljs.core",
                                        local,
                                    )
                            })
                            .map(|(local, _)| (local.into(), format!("cljs.core/{local}"))),
                    );
                }
                declarations.extend(self.tables.javascript_macros.keys().filter_map(|key| {
                    let (ns, local) = key.split_once('/')?;
                    (ns == namespace
                        && (operation == "ns-interns" || !self.source_binding_private(ns, local)))
                    .then(|| (local.into(), key.clone()))
                }));
            }
            declarations.sort();
            declarations.dedup();
            let symbol = |s: &str| c.symbol(Name::new(None, s));
            let mut entries = Vec::new();
            for (local, qualified) in declarations {
                let key = c.list(&[symbol("quote"), symbol(&local)])?;
                let value = if operation == "ns-imports" {
                    c.symbol(Name::new(Some("js"), &qualified))
                } else {
                    let (namespace, local) = qualified.split_once('/').unwrap();
                    c.list(&[symbol("var"), c.symbol(Name::new(Some(namespace), local))])?
                };
                entries.push((key, value));
            }
            let view = c.map(&entries)?;
            Ok(Form::from_expansion(view, form, name.clone()))
        };
        run().map(Some).map_err(|e| e.to_string())
    }
    /// Give a reader view every macro of the compilation by its qualified
    /// name, and by its local name those of the view's namespace and those
    /// it refers. The qualified bindings are a snapshot of the table the host
    /// keeps as macros are declared, so a view costs its own namespace's
    /// macros and refers, not every macro declared before it
    /// (light-cljs-994).
    pub(crate) fn register_macro_view(&self, view: &mut crate::compiler_reader::NamespaceView) {
        let macros = &self.tables.macro_bindings;
        view.macro_bindings = macros.clone();
        let namespace = String::from_utf16_lossy(view.namespace.name());
        let mut locals = HashMap::<Name, &crate::compiler_reader::ResolvedBinding>::new();
        for local in self
            .tables
            .macro_names
            .get(&namespace)
            .into_iter()
            .flatten()
        {
            if let Some(binding) = macros.get(&Name::new(Some(&namespace), local)) {
                locals.insert(Name::new(None, local), binding);
            }
        }
        // A local name the view's namespace and a refer both bind as macros
        // takes the macro whose qualified name sorts later, as when every
        // view registered every macro in that order.
        let key = |name: &Name| {
            let namespace = name.namespace().map(String::from_utf16_lossy);
            format!(
                "{}/{}",
                namespace.unwrap_or_default(),
                String::from_utf16_lossy(name.name())
            )
        };
        for (local, target) in &view.refers {
            let Some(binding) = macros.get(target) else {
                continue;
            };
            match locals.get(local) {
                Some(own) if key(&own.name) > key(&binding.name) => {}
                _ => {
                    locals.insert(local.clone(), binding);
                }
            }
        }
        for (local, binding) in locals {
            view.bindings.insert(local, binding.clone());
        }
    }
    pub(crate) fn reader_refers(&self, namespace: &str) -> Vec<(String, String, String)> {
        let mut names = self
            .tables
            .imports
            .get(namespace)
            .into_iter()
            .flatten()
            .flat_map(|import| {
                import
                    .refers
                    .iter()
                    .map(|name| (name.clone(), import.namespace.clone(), name.clone()))
            })
            .collect::<Vec<_>>();
        names.extend(
            self.tables
                .renames
                .get(namespace)
                .into_iter()
                .flatten()
                .cloned(),
        );
        names
    }
    pub(crate) fn reader_aliases(
        &self,
        namespace: &str,
        runtime: &[(String, String)],
        requires: &[String],
    ) -> Vec<(String, String)> {
        let mut aliases = requires
            .iter()
            .map(|n| (n.clone(), n.clone()))
            .collect::<Vec<_>>();
        aliases.extend_from_slice(runtime);
        if let Some(imports) = self.tables.imports.get(namespace) {
            for import in imports {
                aliases.push((import.namespace.clone(), import.namespace.clone()));
                if let Some(alias) = &import.alias {
                    aliases.push((alias.clone(), import.namespace.clone()));
                }
            }
        }
        aliases
    }
    /// The names of `namespace`'s source macros, sorted, from the index
    /// rather than every macro.
    pub(crate) fn source_macro_names(&self, namespace: &str) -> Vec<String> {
        self.tables
            .macro_names
            .get(namespace)
            .cloned()
            .unwrap_or_default()
    }
    /// Whether `namespace` declares a source macro, by its entry in
    /// `macro_names` rather than a scan of every macro.
    pub(crate) fn declares_source_macros(&self, namespace: &str) -> bool {
        self.tables
            .macro_names
            .get(namespace)
            .is_some_and(|names| !names.is_empty())
    }

    /// Start recording `(namespace, name)` of every source macro declared
    /// until [`Self::take_recorded_macros`].
    pub(crate) fn begin_recording_macros(&mut self) {
        self.engine.recorded_macros = Some(Vec::new());
    }

    /// Stop recording source macros and return those declared since
    /// [`Self::begin_recording_macros`].
    pub(crate) fn take_recorded_macros(&mut self) -> Vec<(String, String)> {
        self.engine.recorded_macros.take().unwrap_or_default()
    }

    /// Declare the source macro `key` (`namespace/name`).
    pub(crate) fn insert_javascript_macro(
        &mut self,
        key: String,
        declaration: crate::compiler_bootstrap::CompiledMacro,
    ) {
        if let Some(recorded) = &mut self.engine.recorded_macros
            && let Some((namespace, name)) = key.split_once('/')
        {
            recorded.push((namespace.to_owned(), name.to_owned()));
        }
        if !self.tables.javascript_macros.contains_key(&key)
            && let Some((namespace, name)) = key.split_once('/')
        {
            let names = self
                .tables
                .macro_names
                .entry_or_default(namespace.to_owned());
            if let Err(position) = names.binary_search_by(|old| old.as_str().cmp(name)) {
                names.insert(position, name.to_owned());
            }
            let qualified = Name::new(Some(namespace), name);
            let id = self.tables.next_macro_binding;
            self.tables.next_macro_binding += 1;
            let binding = crate::compiler_reader::ResolvedBinding {
                id: crate::compiler_reader::BindingId(usize::MAX / 2 - id),
                kind: crate::compiler_reader::BindingKind::Macro,
                name: qualified.clone(),
            };
            self.tables.macro_bindings.insert(qualified, binding);
        }
        self.tables.javascript_macros.insert(key, declaration);
        self.tables.macro_version = next_macro_version();
    }

    /// Temporarily remove every source macro declared in `namespace`, returning
    /// them so a failed whole-namespace recompile in `watch` can restore them.
    /// Does nothing (and allocates nothing) when `namespace` declares no macros.
    pub(crate) fn take_namespace_macros(&mut self, namespace: &str) -> SavedNamespaceMacros {
        let Some(names) = self.tables.macro_names.remove(namespace) else {
            return SavedNamespaceMacros::default();
        };
        if names.is_empty() {
            return SavedNamespaceMacros::default();
        }
        let mut entries = Vec::with_capacity(names.len());
        for name in names {
            let key = format!("{namespace}/{name}");
            let declaration = self.tables.javascript_macros.remove(&key);
            let qualified = Name::new(Some(namespace), &name);
            let binding = self.tables.macro_bindings.remove(&qualified);
            let source_kind =
                if self.tables.source_bindings.get(&key) == Some(&SourceBindingKind::Macro) {
                    self.tables.source_bindings.remove(&key)
                } else {
                    None
                };
            entries.push(SavedMacroEntry {
                name,
                declaration,
                binding,
                source_kind,
            });
        }
        self.tables.macro_version = next_macro_version();
        SavedNamespaceMacros(entries)
    }

    /// Restore macros previously taken by [`Self::take_namespace_macros`],
    /// discarding any macros registered in `namespace` during a failed compile.
    pub(crate) fn restore_namespace_macros(
        &mut self,
        namespace: &str,
        saved: SavedNamespaceMacros,
    ) {
        self.restore_namespace_macros_keeping(namespace, saved, &std::collections::HashSet::new());
    }

    /// Restore macros previously taken by [`Self::take_namespace_macros`] while
    /// keeping the newly declared definitions of macros in `keep` (from forms
    /// that already executed before a runtime throw). Macros declared after the
    /// throw are discarded, and macros not in `keep` (including those deleted
    /// by the new file) keep their saved definitions.
    pub(crate) fn restore_namespace_macros_keeping(
        &mut self,
        namespace: &str,
        saved: SavedNamespaceMacros,
        keep: &std::collections::HashSet<String>,
    ) {
        let current = self.take_namespace_macros(namespace);
        let mut entries: Vec<SavedMacroEntry> = current
            .0
            .into_iter()
            .filter(|entry| keep.contains(&entry.name))
            .collect();
        entries.extend(
            saved
                .0
                .into_iter()
                .filter(|entry| !keep.contains(&entry.name)),
        );
        if entries.is_empty() {
            return;
        }
        let mut names = Vec::with_capacity(entries.len());
        for SavedMacroEntry {
            name,
            declaration,
            binding,
            source_kind,
        } in entries
        {
            let key = format!("{namespace}/{name}");
            if let Some(declaration) = declaration {
                self.tables
                    .javascript_macros
                    .insert(key.clone(), declaration);
            }
            if let Some(binding) = binding {
                self.tables
                    .macro_bindings
                    .insert(Name::new(Some(namespace), &name), binding);
            }
            if let Some(kind) = source_kind {
                self.tables.source_bindings.insert(key, kind);
            }
            names.push(name);
        }
        names.sort();
        self.tables.macro_names.insert(namespace.to_owned(), names);
        self.tables.macro_version = next_macro_version();
    }

    /// Force the next macro reader environment to send a fresh declaration list
    /// to the compile-time JS engine (after Vars are unbound or re-declared in
    /// place).
    pub(crate) fn invalidate_reader_declarations(&mut self) {
        self.engine.reader_declared.borrow_mut().clear();
        *self.engine.reader_environment.borrow_mut() = None;
        self.tables.reader_generation =
            READER_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// Temporarily remove the file-defined runtime Vars `names` of `namespace`
    /// from `source_bindings` and `runtime_vars`, returning them so a failed
    /// reload can restore them.
    pub(crate) fn take_namespace_vars(
        &mut self,
        namespace: &str,
        names: &std::collections::HashSet<String>,
    ) -> SavedNamespaceVars {
        if names.is_empty() {
            return SavedNamespaceVars::default();
        }
        let mut entries = Vec::with_capacity(names.len());
        let mut qualified = Vec::with_capacity(names.len());
        for name in names {
            let key = format!("{namespace}/{name}");
            let source_kind =
                if self.tables.source_bindings.get(&key) == Some(&SourceBindingKind::Value) {
                    self.tables.source_bindings.remove(&key)
                } else {
                    None
                };
            let runtime_var = self.tables.runtime_vars.remove(&key);
            entries.push(SavedVarEntry {
                name: name.clone(),
                source_kind,
                runtime_var,
            });
            qualified.push(key);
        }
        let stash = self
            .session_handle()
            .map(|session| session.stash_roots(&qualified))
            .unwrap_or_default();
        self.invalidate_reader_declarations();
        SavedNamespaceVars { entries, stash }
    }

    /// Restore runtime Vars previously taken by [`Self::take_namespace_vars`],
    /// discarding any Vars in `discard` registered in `namespace` during a
    /// failed reload, while leaving any Vars in `keep` (from forms that
    /// already executed at runtime) untouched.
    pub(crate) fn restore_namespace_vars(
        &mut self,
        namespace: &str,
        saved: SavedNamespaceVars,
        discard: &std::collections::HashSet<String>,
        keep: &std::collections::HashSet<String>,
    ) {
        let mut discard_qualified = Vec::with_capacity(discard.len());
        for name in discard {
            if keep.contains(name) {
                continue;
            }
            let key = format!("{namespace}/{name}");
            if self.tables.source_bindings.get(&key) == Some(&SourceBindingKind::Value) {
                self.tables.source_bindings.remove(&key);
            }
            self.tables.runtime_vars.remove(&key);
            discard_qualified.push(key);
        }
        for SavedVarEntry {
            name,
            source_kind,
            runtime_var,
        } in saved.entries
        {
            if keep.contains(&name) {
                continue;
            }
            let key = format!("{namespace}/{name}");
            if let Some(kind) = source_kind {
                self.tables.source_bindings.insert(key.clone(), kind);
            }
            if let Some(var) = runtime_var {
                self.tables.runtime_vars.insert(key, var);
            }
        }
        if let Some(session) = self.session_handle() {
            let keep_qualified = if keep.is_empty() {
                Vec::new()
            } else {
                keep.iter()
                    .map(|name| format!("{namespace}/{name}"))
                    .collect()
            };
            session.restore_root_stash(saved.stash, &discard_qualified, &keep_qualified);
        }
        self.invalidate_reader_declarations();
    }

    /// Commit a successful reload: drop the compile-time root stash and record
    /// catalog unbinds for `deleted` Vars in `namespace`.
    pub(crate) fn commit_namespace_vars(
        &self,
        namespace: &str,
        saved: SavedNamespaceVars,
        deleted: &[String],
    ) {
        if let Some(session) = self.session_handle() {
            if deleted.is_empty() {
                session.commit_root_stash(saved.stash, &[]);
            } else {
                let qualified = deleted
                    .iter()
                    .map(|name| format!("{namespace}/{name}"))
                    .collect::<Vec<_>>();
                session.commit_root_stash(saved.stash, &qualified);
            }
        }
    }

    /// Add the reader context of `namespace` to a macro's environment. The
    /// first `shared` globals are the compilation's, in its order, of which
    /// `namespace_globals` identifies the members of `namespace`: the session registers each of those
    /// once, so a context names only the ones registered since, and how many
    /// it sees. The globals after `shared` are this analysis's own.
    pub(crate) fn reader_environment(
        &self,
        environment: crate::compiler_data::Datum,
        namespace: &str,
        resolution: &crate::analyzer::NamespaceResolution,
        globals: &crate::arena::Arena<crate::GlobalBinding>,
        shared: usize,
        namespace_globals: &crate::arena::Arena<crate::analyzer::GlobalId>,
    ) -> Result<(crate::compiler_data::Datum, Option<ReaderRegistration>), String> {
        let visible = namespace_globals.len();
        let c = crate::compiler_data::DataBuilder;
        let string = |s: &str| c.string(s.encode_utf16().collect::<Vec<_>>());
        let key = |s| c.keyword(Name::new(None, s));
        let mut registration = None;
        let (position, count) = self
            .engine
            .reader_declared
            .borrow()
            .get(namespace)
            .copied()
            .unwrap_or((0, 0));
        let mut names = Vec::new();
        if position <= shared && count <= visible {
            names = namespace_globals
                .range(count..visible)
                .map(|id| globals[id.0].name.clone())
                .collect();
            debug_assert_eq!(count + names.len(), visible);
            registration = Some(ReaderRegistration {
                namespace: namespace.to_owned(),
                position: shared,
                visible,
            });
        }
        let context_key = ReaderEnvironmentKey {
            refers: resolution
                .refers
                .iter()
                .cloned()
                .chain(self.reader_refers(namespace))
                .collect(),
            excludes: resolution.excludes.clone(),
            generation: self.tables.reader_generation,
            // The isolate may have seen newer declarations than this snapshot.
            // Only this view's prefix counts toward the environment's node count.
            from: count.min(visible),
            names,
            visible,
            bindings: globals
                .range(shared..globals.len())
                .filter(|g| g.namespace == namespace && !g.unbound)
                .map(|g| g.name.clone())
                .chain(self.source_macro_names(namespace))
                .collect(),
        };
        let context = {
            let mut cache = self.engine.reader_environment.borrow_mut();
            if let Some(cached) = cache.as_ref().filter(|c| c.key == context_key) {
                cached.data.clone()
            } else {
                let strings = |names: &[String]| {
                    c.vector(&names.iter().map(|s| string(s)).collect::<Vec<_>>())
                };
                let declared = c.map(&[
                    (key("generation"), c.integer(context_key.generation as i64)),
                    (key("from"), c.integer(context_key.from as i64)),
                    (key("names"), strings(&context_key.names)?),
                ])?;
                let previous = cache.as_ref();
                let refers = match previous.filter(|p| p.key.refers == context_key.refers) {
                    Some(previous) => previous.parts[0].clone(),
                    None => c.vector(
                        &context_key
                            .refers
                            .iter()
                            .map(|(local, ns, name)| {
                                c.vector(&[string(local), string(ns), string(name)])
                            })
                            .collect::<Result<Vec<_>, _>>()?,
                    )?,
                };
                let excludes = match previous.filter(|p| p.key.excludes == context_key.excludes) {
                    Some(previous) => previous.parts[1].clone(),
                    None => strings(&context_key.excludes)?,
                };
                let bindings = match previous.filter(|p| p.key.bindings == context_key.bindings) {
                    Some(previous) => previous.parts[2].clone(),
                    None => strings(&context_key.bindings)?,
                };
                let context = c.map(&[
                    (key("refers"), refers.clone()),
                    (key("excludes"), excludes.clone()),
                    (key("declared"), declared),
                    (key("visible"), c.integer(context_key.visible as i64)),
                    (key("bindings"), bindings.clone()),
                ])?;
                *cache = Some(ReaderEnvironment {
                    key: context_key,
                    data: context.clone(),
                    parts: [refers, excludes, bindings],
                });
                context
            }
        };
        let environment = c.assoc(
            &environment,
            &c.keyword(Name::new(Some("light-cljs"), "reader-context")),
            &context,
        )?;
        Ok((environment, registration))
    }

    /// Record that the macro session holds the declarations an environment
    /// from [`Self::reader_environment`] named, once it has reached the
    /// session: an environment that was not sent registers nothing.
    pub(crate) fn register_reader_declarations(&self, registration: Option<ReaderRegistration>) {
        let Some(registration) = registration else {
            return;
        };
        let mut declared = self.engine.reader_declared.borrow_mut();
        let entry = declared.entry(registration.namespace).or_insert((0, 0));
        if registration.position >= entry.0 {
            *entry = (registration.position, registration.visible);
        }
    }

    pub fn compiler_environment(
        &self,
        namespace: &str,
        context: ExprContext,
        locals: &[LocalDescription],
        aliases: &[(String, String)],
        requires: &[String],
        location: (usize, usize),
    ) -> Result<crate::compiler_data::Datum, String> {
        let imports = self
            .tables
            .imports
            .get(namespace)
            .cloned()
            .unwrap_or_default();
        let namespace_symbol = self.tables.namespace_symbols.get(namespace).cloned();
        let namespace_doc = self.tables.namespace_docs.get(namespace).cloned();
        let namespace_imports = self
            .tables
            .namespace_imports
            .get(namespace)
            .cloned()
            .unwrap_or_default();
        let c = crate::compiler_data::DataBuilder;
        let key = |s: &str| {
            let name = s.split_once('/').map_or_else(
                || Name::new(None, s),
                |(namespace, name)| Name::new(Some(namespace), name),
            );
            c.keyword(name)
        };
        let sym = |s: &str| c.symbol(Name::new(None, s));
        let macro_environment = {
            let mut cache = self.engine.macro_environment.borrow_mut();
            // A worker's binding serves units of many snapshots, so the
            // cache names the macro inventory it was made from.
            let version = self.tables.macro_version;
            const INVENTORIES: usize = 16;
            if let Some(index) = cache.iter().rposition(|(v, _)| *v == version) {
                if index + 1 != cache.len() {
                    let prior = cache.remove(index);
                    cache.push(prior);
                }
                cache.last().unwrap().1.clone()
            } else {
                let data = c.map(&{
                    let mut declarations = self.tables.javascript_macros.iter().collect::<Vec<_>>();
                    declarations.sort_by(|a, b| a.0.cmp(b.0));
                    declarations
                        .into_iter()
                        .map(|(name, declaration)| {
                            let (ns, local) = name.split_once('/').unwrap();
                            (
                                c.symbol(Name::new(Some(ns), local)),
                                declaration.metadata.clone().unwrap_or_else(|| c.nil()),
                            )
                        })
                        .collect::<Vec<_>>()
                })?;
                if cache.len() == INVENTORIES {
                    cache.remove(0);
                }
                cache.push((version, data.clone()));
                data
            }
        };
        let namespace_key = NamespaceEnvironmentKey {
            namespace: namespace.to_owned(),
            aliases: aliases.to_vec(),
            requires: requires.to_vec(),
            imports: imports.clone(),
            renames: self
                .tables
                .renames
                .get(namespace)
                .cloned()
                .unwrap_or_default(),
            namespace_imports: namespace_imports.clone(),
            symbol: namespace_symbol.as_ref().map(|d| d.identity()),
            doc: namespace_doc.as_ref().map(|d| d.identity()),
        };
        let namespace_environment = {
            let mut cache = self.engine.namespace_environment.borrow_mut();
            if let Some(cached) = cache.as_ref().filter(|c| c.key == namespace_key) {
                cached.data.clone()
            } else {
                let mut macro_aliases = Vec::new();
                let mut macro_refers = Vec::new();
                for import in &imports {
                    macro_aliases.push((sym(&import.namespace), sym(&import.namespace)));
                    if let Some(alias) = &import.alias {
                        macro_aliases.push((sym(alias), sym(&import.namespace)));
                    }
                    for name in &import.refers {
                        macro_refers.push((sym(name), sym(&import.namespace)));
                    }
                }
                for (local, target, _) in self.tables.renames.get(namespace).into_iter().flatten() {
                    macro_refers.push((sym(local), sym(target)));
                }
                let mut runtime = requires
                    .iter()
                    .map(|n| (sym(n), sym(n)))
                    .collect::<Vec<_>>();
                runtime.extend(aliases.iter().map(|(a, n)| (sym(a), sym(n))));
                runtime.extend(macro_aliases);
                let import_names = namespace_imports
                    .iter()
                    .map(|(a, n)| (sym(a), sym(n)))
                    .collect::<Vec<_>>();
                runtime.extend(import_names.iter().cloned());
                // Repeated ordinary requires and shared phase aliases have one
                // identity in the metadata map, just as in name resolution.
                let mut seen_names = HashSet::new();
                runtime.retain(|(key, _)| match key.inspect() {
                    crate::compiler_data::DatumView::Symbol(name) => seen_names.insert(name),
                    _ => unreachable!("namespace map keys are symbols"),
                });
                let data = c.map(&[
                    (
                        key("name"),
                        namespace_symbol.clone().unwrap_or_else(|| sym(namespace)),
                    ),
                    (key("doc"), namespace_doc.clone().unwrap_or_else(|| c.nil())),
                    (key("requires"), c.map(&runtime)?),
                    (key("imports"), c.map(&import_names)?),
                    (key("uses"), c.map(&macro_refers)?),
                    (key("require-macros"), c.map(&[])?),
                    (key("use-macros"), c.map(&[])?),
                ])?;
                *cache = Some(NamespaceEnvironment {
                    key: namespace_key,
                    data: data.clone(),
                });
                data
            }
        };
        let build = || -> Result<crate::compiler_data::Datum, String> {
            let local_map = {
                let mut cache = self.engine.local_environment.borrow_mut();
                if let Some(cached) = cache.as_ref().filter(|c| c.locals == locals) {
                    cached.data.clone()
                } else {
                    let prefix = cache.as_ref().map_or(0, |cached| {
                        cached
                            .locals
                            .iter()
                            .zip(locals)
                            .take_while(|(a, b)| a == b)
                            .count()
                    });
                    let mut rows = cache
                        .as_ref()
                        .map_or_else(Vec::new, |cached| cached.rows[..prefix].to_vec());
                    let mut entries: Vec<(
                        crate::compiler_data::Datum,
                        crate::compiler_data::Datum,
                    )> = Vec::new();
                    let mut positions: HashMap<&str, usize> = HashMap::new();
                    for ((name, ..), (symbol, details)) in locals.iter().zip(&rows) {
                        if let Some(&index) = positions.get(name.as_str()) {
                            entries[index].1 = details.clone();
                        } else {
                            positions.insert(name.as_str(), entries.len());
                            entries.push((symbol.clone(), details.clone()));
                        }
                    }
                    for (local, id, kind, argument) in locals.iter().skip(prefix) {
                        let position = positions.get(local.as_str()).copied();
                        let name = sym(local);
                        let mut details = vec![
                            (key("name"), name.clone()),
                            (key("form"), name.clone()),
                            (key("op"), key("binding")),
                            (key("local"), key(kind)),
                            (key("light-cljs/id"), c.integer(*id as i64)),
                        ];
                        if *kind != "fn" {
                            details.push((key("binding-form?"), c.boolean(true)));
                        }
                        if let Some(argument) = argument {
                            details.push((key("arg-id"), c.integer(*argument as i64)));
                        }
                        if let Some(index) = position {
                            details.push((key("shadow"), entries[index].1.clone()));
                        }
                        let details = c.map(&details)?;
                        rows.push((name.clone(), details.clone()));
                        if let Some(index) = position {
                            entries[index].1 = details;
                        } else {
                            positions.insert(local.as_str(), entries.len());
                            entries.push((name, details));
                        }
                    }
                    let local_map = c.map(&entries)?;
                    *cache = Some(LocalEnvironment {
                        locals: locals.to_vec(),
                        rows,
                        data: local_map.clone(),
                    });
                    local_map
                }
            };
            c.map(&[
                (key("locals"), local_map),
                // Descriptive compiler bindings only: no runtime Var or callable
                // macro value crosses this metadata service.
                (
                    c.keyword(Name::new(Some("light-cljs"), "macros")),
                    macro_environment.clone(),
                ),
                (
                    key("context"),
                    key(match context {
                        ExprContext::Value => "expr",
                        ExprContext::Discard => "statement",
                        ExprContext::Return => "return",
                    }),
                ),
                (key("ns"), namespace_environment.clone()),
                (key("line"), c.integer(location.0 as i64)),
                (key("column"), c.integer(location.1 as i64)),
            ])
        };
        build().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod compiler_pure_tests {
    use super::*;
    use crate::compiler_data::{DataBuilder, Datum, DatumKind};

    #[test]
    fn a_reader_view_binds_its_own_and_referred_macros_over_a_shared_snapshot_of_the_rest() {
        use crate::compiler_reader::{BindingKind, NamespaceView};
        let mut host = MacroHost::new();
        crate::compile_with_macros("(defmacro b [x] x) (defmacro a [x] x)", &mut host).unwrap();
        let source = crate::compiler_data::Source::new("view.cljs", "");
        let resolved = |view: &NamespaceView, name: &Name| {
            view.binding(name)
                .map(|binding| (binding.kind, binding.name.clone()))
        };
        let local = |name: &str| Name::new(None, name);
        let qualified = |name: &str| Name::new(Some("cljs.user"), name);
        let has_macro = |view: &NamespaceView, name: &str| {
            resolved(view, &qualified(name)) == Some((BindingKind::Macro, qualified(name)))
        };
        let mut own = NamespaceView::new("cljs.user", &source);
        host.register_macro_view(&mut own);
        assert_eq!(own.bindings.len(), 2);
        assert_eq!(
            resolved(&own, &local("a")),
            Some((BindingKind::Macro, qualified("a")))
        );
        assert!(has_macro(&own, "b"));
        // Another namespace's view holds only the locals it refers; every
        // macro still resolves by its qualified name.
        let mut other = NamespaceView::new("other", &source);
        other.refers.insert(local("m"), qualified("a"));
        other.refers.insert(local("n"), qualified("absent"));
        host.register_macro_view(&mut other);
        assert_eq!(other.bindings.len(), 1);
        assert_eq!(
            resolved(&other, &local("m")),
            Some((BindingKind::Macro, qualified("a")))
        );
        assert!(has_macro(&other, "a") && has_macro(&other, "b"));
        assert_eq!(other.qualify(&local("b")), Name::new(Some("other"), "b"));
        assert_eq!(other.qualify(&qualified("b")), qualified("b"));
        // A local both the namespace and a refer bind takes the macro whose
        // qualified name sorts later, whichever of the two binds it.
        let mut both = NamespaceView::new("cljs.user", &source);
        both.refers.insert(local("a"), qualified("b"));
        both.refers.insert(local("b"), qualified("a"));
        host.register_macro_view(&mut both);
        assert_eq!(both.qualify(&local("a")), qualified("b"));
        assert_eq!(both.qualify(&local("b")), qualified("b"));
        // A view keeps the macros of when it was made.
        let declaration = host.tables.javascript_macros.get("cljs.user/a").cloned();
        host.install_javascript_macro("cljs.user/c".into(), declaration.unwrap());
        let mut later = NamespaceView::new("cljs.user", &source);
        host.register_macro_view(&mut later);
        assert!(has_macro(&later, "c") && !has_macro(&own, "c"));
        assert_eq!(later.qualify(&local("c")), qualified("c"));
    }

    #[test]
    fn namespace_metadata_crosses_threads_and_rebinds_macros_without_importing_other_namespaces() {
        let metadata = std::thread::spawn(|| {
            let mut writer = MacroHost::new();
            crate::compile_with_macros(
                "(def ^:private secret 7) (defmacro exported [x] x)",
                &mut writer,
            )
            .unwrap();
            writer
                .register_runtime_var("other", "leaked", false, false)
                .unwrap();
            writer.restore_namespace_declarations(
                "cljs.user",
                vec![MacroImport {
                    namespace: "cljs.core".into(),
                    alias: Some("c".into()),
                    refers: vec![],
                }],
                vec![("renamed".into(), "cljs.core".into(), "when".into())],
                vec![("Date".into(), "js/Date".into())],
                Some(DataBuilder.symbol(Name::new(None, "cljs.user"))),
                Some(DataBuilder.string("published docs".encode_utf16().collect::<Vec<_>>())),
            );
            writer.namespace_metadata("cljs.user")
        })
        .join()
        .unwrap();
        // The producer's host and evaluator have already been dropped.
        // A coordinator can receive code before it has needed any evaluator.
        let mut receiver = MacroHost::new();
        assert!(receiver.engine.bootstrap.is_none());
        receiver
            .register_runtime_var("keep", "value", false, false)
            .unwrap();
        receiver.engine.expansions.set(17);
        receiver.limits.expansion_depth = 99;
        receiver.publish_namespace_metadata(&metadata).unwrap();
        assert_eq!(receiver.engine.expansions.get(), 17);
        assert_eq!(receiver.limits.expansion_depth, 99);
        assert_eq!(receiver.runtime_var("cljs.user/secret"), Some(true));
        assert_eq!(receiver.runtime_var("keep/value"), Some(false));
        assert_eq!(receiver.runtime_var("other/leaked"), None);
        assert_eq!(receiver.source_macro_names("cljs.user"), ["exported"]);
        let declarations = receiver.namespace_declarations("cljs.user");
        assert_eq!(declarations.imports, metadata.imports);
        assert_eq!(declarations.renames, metadata.renames);
        assert_eq!(declarations.namespace_imports, metadata.namespace_imports);
        assert!(declarations.doc.is_some());
        assert!(receiver.namespace_symbol("cljs.user").is_some());
        let call = receiver
            .read_compiler_form(&crate::compiler_data::Source::new(
                "consumer.cljs",
                "(exported 42)",
            ))
            .unwrap()
            .unwrap();
        let result = receiver
            .expand_source_javascript(
                "cljs.user",
                "exported",
                &call,
                &DataBuilder.map(&[]).unwrap(),
                None,
            )
            .unwrap();
        assert!(matches!(result.data().kind(), DatumKind::Integer(42)));

        let mut conflict = MacroHost::new();
        conflict
            .register_source_binding("cljs.user", "exported", SourceBindingKind::Value)
            .unwrap();
        assert!(
            conflict
                .publish_namespace_metadata(&metadata)
                .unwrap_err()
                .contains("cannot change")
        );
        assert_eq!(conflict.runtime_var("cljs.user/secret"), None);
        assert!(
            conflict
                .namespace_declarations("cljs.user")
                .imports
                .is_empty()
        );
        assert!(conflict.source_macro_names("cljs.user").is_empty());
    }

    fn field(data: &Datum, key: &str) -> Datum {
        let (ns, name) = key
            .split_once('/')
            .map_or((None, key), |(ns, name)| (Some(ns), name));
        data.get(&DataBuilder.keyword(Name::new(ns, name)))
            .unwrap()
            .unwrap()
    }

    #[test]
    fn environment_reuse_preserves_local_shadow_chains_and_location() {
        let host = MacroHost::new();
        let mut locals = vec![
            ("x".to_owned(), 1, "let", None),
            ("x".to_owned(), 2, "arg", Some(0)),
        ];
        let env = |locals: &[LocalDescription], location| {
            host.compiler_environment("demo", ExprContext::Value, locals, &[], &[], location)
                .unwrap()
        };
        let first = env(&locals, (1, 2));
        let repeated = env(&locals, (3, 4));
        assert_eq!(
            field(&first, "locals").identity(),
            field(&repeated, "locals").identity()
        );
        assert!(matches!(
            field(&repeated, "line").kind(),
            DatumKind::Integer(3)
        ));
        let local = |env: &Datum| {
            field(env, "locals")
                .get(&DataBuilder.symbol(Name::new(None, "x")))
                .unwrap()
                .unwrap()
        };
        assert!(matches!(
            field(&local(&first), "arg-id").kind(),
            DatumKind::Integer(0)
        ));
        assert!(matches!(
            field(&field(&local(&first), "shadow"), "light-cljs/id").kind(),
            DatumKind::Integer(1)
        ));
        locals[1] = ("x".to_owned(), 3, "fn", None);
        let changed = env(&locals, (5, 6));
        assert_ne!(
            field(&first, "locals").identity(),
            field(&changed, "locals").identity()
        );
        assert!(
            local(&changed)
                .get(&DataBuilder.keyword(Name::new(None, "binding-form?")))
                .unwrap()
                .is_none()
        );
        assert!(
            local(&changed)
                .get(&DataBuilder.keyword(Name::new(None, "arg-id")))
                .unwrap()
                .is_none()
        );
        assert!(matches!(
            field(&local(&changed), "light-cljs/id").kind(),
            DatumKind::Integer(3)
        ));
        let mut nested = locals.clone();
        nested.push(("x".into(), 4, "let", None));
        nested.push(("y".into(), 5, "let", None));
        let inner = env(&nested, (5, 7));
        let outer = env(&locals[..1], (5, 8));
        assert!(matches!(
            field(&field(&local(&inner), "shadow"), "light-cljs/id").kind(),
            DatumKind::Integer(3)
        ));
        assert!(matches!(
            field(&local(&outer), "light-cljs/id").kind(),
            DatumKind::Integer(1)
        ));
        assert!(
            local(&outer)
                .get(&DataBuilder.keyword(Name::new(None, "shadow")))
                .unwrap()
                .is_none()
        );
        // Sharing the cache across demand-analysis frames must not mix their
        // lexical views, or mutate an earlier environment saved by a macro.
        let frame = host.macro_analysis_frame();
        let empty = frame
            .compiler_environment("demo", ExprContext::Return, &[], &[], &[], (7, 8))
            .unwrap();
        assert!(
            matches!(field(&empty, "locals").kind(), DatumKind::Collection { children, .. } if children.is_empty())
        );
        assert!(matches!(
            field(&local(&first), "light-cljs/id").kind(),
            DatumKind::Integer(2)
        ));
        assert_eq!(
            field(&local(&env(&locals, (9, 10))), "local").inspect(),
            DataBuilder.keyword(Name::new(None, "fn")).inspect()
        );
    }

    #[test]
    fn reader_environment_reuse_obeys_declaration_acknowledgement_and_old_views() {
        let mut host = MacroHost::new();
        host.begin_compilation();
        let mut globals = crate::arena::Arena::default();
        for name in ["a", "b", "c"] {
            globals.push(crate::GlobalBinding {
                namespace: "demo".into(),
                name: name.into(),
                type_descriptor: false,
                declared: true,
                unbound: false,
                constant: false,
                define: false,
                boolean_tag: false,
                metadata: None,
                span: 0..0,
                source_index: 0,
            });
        }
        let mut resolution = crate::analyzer::NamespaceResolution::default();
        let context = |host: &MacroHost,
                       resolution: &crate::analyzer::NamespaceResolution,
                       shared,
                       visible| {
            let ids = globals
                .range(0..shared)
                .enumerate()
                .filter_map(|(index, global)| {
                    (global.namespace == "demo").then_some(crate::analyzer::GlobalId(index))
                })
                .collect::<crate::arena::Arena<_>>();
            assert_eq!(ids.len(), visible);
            let (env, registration) = host
                .reader_environment(
                    DataBuilder.map(&[]).unwrap(),
                    "demo",
                    resolution,
                    &globals,
                    shared,
                    &ids,
                )
                .unwrap();
            (field(&env, "light-cljs/reader-context"), registration)
        };
        let (first, ack) = context(&host, &resolution, 2, 2);
        let (repeated, _) = context(&host, &resolution, 2, 2);
        assert_eq!(first.identity(), repeated.identity());
        assert_eq!(
            field(&field(&first, "declared"), "names")
                .elements()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(field(&first, "bindings").elements().unwrap().len(), 1);
        host.register_reader_declarations(ack);
        let (registered, _) = context(&host, &resolution, 2, 2);
        assert_ne!(first.identity(), registered.identity());
        assert!(
            field(&field(&registered, "declared"), "names")
                .elements()
                .unwrap()
                .is_empty()
        );
        let (older, ack) = context(&host, &resolution, 1, 1);
        assert!(ack.is_none());
        assert!(matches!(
            field(&older, "visible").kind(),
            DatumKind::Integer(1)
        ));
        assert!(matches!(
            field(&field(&older, "declared"), "from").kind(),
            DatumKind::Integer(1)
        ));
        assert_eq!(field(&older, "bindings").elements().unwrap().len(), 2);
        resolution
            .refers
            .push(("renamed".into(), "other".into(), "original".into()));
        resolution.excludes.push("map".into());
        let (changed, _) = context(&host, &resolution, 2, 2);
        assert_ne!(registered.identity(), changed.identity());
        assert_eq!(field(&changed, "refers").elements().unwrap().len(), 1);
        assert_eq!(field(&changed, "excludes").elements().unwrap().len(), 1);
        host.begin_compilation();
        let (fresh, _) = context(&host, &resolution, 2, 2);
        assert_ne!(
            field(&field(&first, "declared"), "generation").inspect(),
            field(&field(&fresh, "declared"), "generation").inspect()
        );
        assert_eq!(
            field(&field(&fresh, "declared"), "names")
                .elements()
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn reader_seed_declarations_and_metadata_use_owned_forms() {
        let mut host = MacroHost::new();
        for text in [
            "(let [{:keys [x] :or {x 4}} {}] (assert (= x 4)) x)",
            "(defn f [x] {:pre [(number? x)]} (+ x 1)) (f 2)",
            "(loop [x 2] (if (= x 0) x (recur (dec x))))",
            "(letfn [(f [x] (if (= x 0) x (f (dec x))))] (f 2))",
            "(defprotocol P (value [this])) (deftype T [] P (value [this] 3)) (value (T.))",
            "(defrecord R [x]) (:x (->R 3))",
            "(meta #'+)",
            "(def x 1) (ns-publics 'cljs.user)",
            "`[+ unknown ~(+ 1 2) ~@[3]]",
        ] {
            crate::compile_with_macros(text, &mut host).unwrap_or_else(|e| panic!("{text}: {e}"));
        }
        host.set_imports(
            "cljs.user",
            vec![MacroImport {
                namespace: "cljs.core".into(),
                alias: Some("c".into()),
                refers: vec!["let".into(), "ns-publics".into()],
            }],
        )
        .unwrap();
        crate::compile_with_macros("(c/let [x 3] x)", &mut host).unwrap();
        let source = crate::compiler_data::Source::new("reader.cljs", "^:kept #:x{:z [1] :a 2}");
        let form = host.read_compiler_form(&source).unwrap().unwrap();
        assert_eq!(form.children()[0].span().text(), ":z");
        assert!(form.metadata().is_some());
    }

    #[test]
    fn work_cache_persists_across_reset_unit_work_and_evicts_lru() {
        use crate::compiler_data::{DataBuilder, Datum};
        let c = DataBuilder;
        let big_vec = |seed: i64| -> Datum {
            let items: Vec<Datum> = (0..70).map(|i| c.integer(seed * 100 + i)).collect();
            c.vector(&items).unwrap()
        };
        let mut host = MacroHost::new();
        host.engine.work.node_peak.set(999);
        host.engine.work.macro_depth.set(4);
        host.engine.work.analysis_depth.set(7);
        host.engine.work.unmeasured.set(true);
        host.engine.work_cache.gensym_log_enabled.set(true);
        host.engine.work_cache.namespace_pool_mode.set(Some(true));
        let hot = big_vec(0);
        let env = c
            .map(&[(c.keyword(Name::new(None, "hot")), hot.clone())])
            .unwrap();
        let expected = WorkMarks::nodes(&env);
        assert_eq!(host.engine.work_cache.environment_nodes(&env), expected);
        assert_eq!(host.engine.work_cache.sizes.borrow().len(), 1);

        // Per-unit reset clears WorkMarks counters without wiping WorkCache.
        host.reset_unit_work();
        assert_eq!(host.engine.work.node_peak.get(), 0);
        assert_eq!(host.engine.work.macro_depth.get(), 0);
        assert_eq!(host.engine.work.analysis_depth.get(), 0);
        assert!(!host.engine.work.unmeasured.get());
        assert!(host.engine.work_cache.gensym_log_enabled.get());
        assert_eq!(host.engine.work_cache.namespace_pool_mode.get(), Some(true));
        assert_eq!(host.engine.work_cache.sizes.borrow().len(), 1);

        // LRU cap bounds memory while keeping hot shared entries resident.
        let hot_id = hot.identity();
        for i in 1..=(WORK_SIZE_CACHE_CAP as i64 + 10) {
            let transient = big_vec(i);
            let map = c
                .map(&[
                    (c.keyword(Name::new(None, "hot")), hot.clone()),
                    (c.keyword(Name::new(None, "tmp")), transient),
                ])
                .unwrap();
            assert_eq!(
                host.engine.work_cache.environment_nodes(&map),
                WorkMarks::nodes(&map)
            );
        }
        let sizes = host.engine.work_cache.sizes.borrow();
        assert_eq!(sizes.len(), WORK_SIZE_CACHE_CAP);
        assert!(sizes.iter().any(|(id, _, _)| *id == hot_id));
        drop(sizes);

        // Starting a fresh compilation clears WorkCache cleanly.
        host.begin_compilation();
        assert!(!host.engine.work_cache.gensym_log_enabled.get());
        assert_eq!(host.engine.work_cache.namespace_pool_mode.get(), None);
        assert!(host.engine.work_cache.sizes.borrow().is_empty());
    }

    #[test]
    fn encode_peak_cache_reuses_handle_and_excludes_prior_registry_drain() {
        use crate::compiler_data::{DataBuilder, DatumKind, ExpansionOrigin, Source};

        let mut host = MacroHost::new();
        // Materialize an evaluator on `host`.
        crate::compile_with_macros("(defmacro seed [] 1) (def a (seed))", &mut host).unwrap();
        let evaluator = host
            .engine
            .bootstrap
            .as_ref()
            .expect("evaluator materialized")
            .evaluator
            .clone();
        let tiny_fn = evaluator
            .evaluate_unit("rt => (_form, _env) => \"ok\"")
            .unwrap();
        let call = host
            .read_compiler_form(&Source::new("call.cljs", "(peak/tiny)"))
            .unwrap()
            .unwrap();
        let env = DataBuilder.map(&[]).unwrap();
        let origin = ExpansionOrigin {
            macro_name: Name::new(Some("peak"), "tiny"),
            call: call.span(),
            definition: None,
            helpers: Vec::new(),
        };

        // First measured unit: populates the cached takeEncodePeak handle and leaves
        // encode_peak_clean = true after taking the peak.
        host.begin_namespace_work();
        host.reset_unit_work();
        host.engine.work.measuring.set(true);
        host.engine.generated_nodes.set(0);
        let expanded1 = host
            .expand_javascript(evaluator.as_ref(), tiny_fn, &call, &env, origin.clone())
            .unwrap();
        assert!(matches!(expanded1.data().kind(), DatumKind::String(_)));
        let handle_after_first = host
            .engine
            .work_cache
            .encode_peak
            .get()
            .expect("takeEncodePeak handle cached");
        assert!(host.engine.work_cache.encode_peak_clean.get());
        let first_peak = host.engine.work.node_peak.get();
        assert!(
            first_peak > 0 && first_peak < 20,
            "first peak should be small: {first_peak}"
        );

        // Enable namespace logging via the cached wrapper, create 40 namespaces on the
        // same evaluator, drain them (reusing the cached wrapper), and mark encode_peak
        // dirty as analyze_unit does after a non-empty drain.
        let _ = crate::compilation_session::CompilationSession::take_namespaces_from_cached(
            evaluator.as_ref(),
            true,
            host.engine.work_cache.take_namespaces_handle(true),
        )
        .unwrap();
        let created = evaluator
            .evaluate_unit(
                "rt => { for (let i = 0; i < 40; i++) rt.core.createNs(rt.symbol(null, 'peak.extra-' + i)); return null; }",
            )
            .unwrap();
        let _ = evaluator.release(created);
        let entries = crate::compilation_session::CompilationSession::take_namespaces_from_cached(
            evaluator.as_ref(),
            true,
            host.engine.work_cache.take_namespaces_handle(true),
        )
        .unwrap();
        assert!(
            entries.len() >= 40,
            "expected >= 40 registry entries, got {}",
            entries.len()
        );
        host.engine.work_cache.encode_peak_clean.set(false);

        // Second measured unit: reset_unit_work preserves the cached handle, and
        // the pre-expansion reset clears the large prior registry export's peak.
        host.reset_unit_work();
        host.engine.work.measuring.set(true);
        host.engine.generated_nodes.set(0);
        assert_eq!(
            host.engine.work_cache.encode_peak.get(),
            Some(handle_after_first)
        );
        let expanded2 = host
            .expand_javascript(evaluator.as_ref(), tiny_fn, &call, &env, origin.clone())
            .unwrap();
        assert!(matches!(expanded2.data().kind(), DatumKind::String(_)));
        assert_eq!(
            host.engine.work_cache.encode_peak.get(),
            Some(handle_after_first)
        );
        assert!(host.engine.work_cache.encode_peak_clean.get());
        let second_peak = host.engine.work.node_peak.get();
        assert!(
            second_peak < 20,
            "second unit peak ({second_peak}) must exclude the 40-entry prior registry drain"
        );

        // Third measured unit with clean encode_peak: exercises the clean-reset
        // shortcut and keeps the same cached handle and small peak.
        host.reset_unit_work();
        host.engine.work.measuring.set(true);
        host.engine.generated_nodes.set(0);
        let expanded3 = host
            .expand_javascript(evaluator.as_ref(), tiny_fn, &call, &env, origin)
            .unwrap();
        assert!(matches!(expanded3.data().kind(), DatumKind::String(_)));
        assert_eq!(
            host.engine.work_cache.encode_peak.get(),
            Some(handle_after_first)
        );
        assert_eq!(host.engine.work.node_peak.get(), second_peak);
        let _ = evaluator.release(tiny_fn);
    }
}

impl MacroHost {
    pub(crate) fn check_macro_policy(
        &self,
        namespace: &str,
        target: &str,
        shadow_core: bool,
    ) -> Result<(), String> {
        let Some(policy) = &self.tables.name_policy else {
            return Ok(());
        };
        let name = self.source_macro_key(namespace, target).or_else(|| {
            self.macro_name(namespace, target, shadow_core)
                .map(|(ns, name)| format!("{ns}/{name}"))
        });
        if let Some(name) = name {
            let (ns, member) = name.split_once('/').unwrap();
            if !policy.permits(&Name::new(Some(ns), member), false) {
                return Err(format!("name policy denies {name}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod compiler_default_reader_tests {
    use super::*;
    use crate::compiler_data::{DatumKind, Source};

    #[cfg(light_native)]
    const SIZE_READER: &str = "(fn [mib] (.-byteLength (js/ArrayBuffer. (* mib 1024 1024))))";

    #[cfg(light_native)]
    #[test]
    fn a_grown_coordinator_keeps_all_planned_worker_engines() {
        use crate::{compilation_session::PoolEngines, scheduler::Slots};

        let mut host = MacroHost::new();
        host.evaluator_options.memory_limit = 256 << 20;
        host.begin_compilation();
        let session = host.session_handle().unwrap();
        session.plan_engine_pool(3);

        let coordinator = host.new_compiler_evaluator().unwrap();
        assert!(session.pool_policy().is_none());
        let buffer = coordinator
            .evaluate_js("new ArrayBuffer(100 * 1024 * 1024)")
            .unwrap();
        assert!(coordinator.headroom_held() >= 36 << 20);
        // Even with the unit pool deferred, this allocation must leave the
        // planned worker shares available for a later cache miss.
        let resources = session.shared().resources().unwrap();
        let remaining = resources.memory.headroom();
        session
            .start_pool(
                Slots::new(3).unwrap(),
                PoolEngines::Persistent,
                3,
                host.environment(),
                Default::default(),
            )
            .unwrap();
        assert_eq!(session.pool_policy().unwrap().engine_workers, 2);
        assert_eq!(resources.memory.headroom(), remaining);
        assert!(remaining < 28 << 20);
        coordinator.release(buffer).unwrap();
        session.finish_pool();
    }

    #[cfg(light_native)]
    #[test]
    fn a_fully_cached_build_can_expand_a_large_restored_macro_on_its_coordinator() {
        use crate::{
            compile_cache::CacheOptions, compile_stats::CompileStats,
            compiler::analyze_namespace_entry_cached, compiler_data::DataBuilder, scheduler::Slots,
        };

        let root = std::env::temp_dir().join(format!(
            "light-cljs-cached-coordinator-{}",
            std::process::id()
        ));
        std::fs::create_dir(&root).unwrap();
        std::fs::write(
            root.join("main.cljs"),
            "(ns main)
             (defmacro allocate [] (set! (.-held js/globalThis) (js/ArrayBuffer. (* 100 1024 1024))) (.-byteLength (.-held js/globalThis)))
             (js/console.log (allocate))",
        )
        .unwrap();
        let cache = CacheOptions {
            dir: root.join("cache"),
            ..Default::default()
        };
        let compile = |host: &mut MacroHost, jobs, stats: &mut CompileStats| {
            host.evaluator_options.memory_limit = 192 << 20;
            analyze_namespace_entry_cached(
                "main",
                std::slice::from_ref(&root),
                host,
                Default::default(),
                &mut Vec::new(),
                &cache,
                Some(stats),
                Slots::new(jobs).unwrap(),
            )
            .unwrap()
            .0
        };
        let mut stats = CompileStats::default();
        let cold = compile(&mut MacroHost::new(), 1, &mut stats);
        assert_eq!(stats.macro_calls, 2);
        let mut host = MacroHost::new();
        let warm = compile(&mut host, 3, &mut stats);
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(crate::emit_js(&warm), crate::emit_js(&cold));
        assert_eq!(stats.install.unwrap().installed, ["main"]);
        assert_eq!(stats.deferred_units.pool_workers, 0);
        assert_eq!(stats.macro_calls, 0);
        assert!(host.engine.bootstrap.is_none());

        // Artifact installation leaves the macro unevaluated. Exercise the
        // restored declaration on the same coordinator and in the same session.
        let call = host
            .read_compiler_form(&Source::new("main.cljs", "(allocate)"))
            .unwrap()
            .unwrap();
        let result = host
            .expand_source_javascript(
                "main",
                "allocate",
                &call,
                &DataBuilder.map(&[]).unwrap(),
                None,
            )
            .unwrap();
        assert!(matches!(
            result.data().kind(),
            DatumKind::Integer(104_857_600) | DatumKind::Double(104_857_600.0)
        ));
        let session = host.session_handle().unwrap();
        assert!(session.pool_policy().is_none());
        let coordinator = host.engine.bootstrap.as_ref().unwrap();
        assert!(coordinator.evaluator.headroom_held() >= 36 << 20);
    }

    #[cfg(light_native)]
    #[test]
    fn coordinator_data_reader_allocates_40_mib_with_and_without_worker_engines() {
        use crate::{
            compile_stats::CompileStats,
            compiler::{EntryRecorders, analyze_namespace_entry_recorded_with_provider},
            evaluator::Evaluator,
            scheduler::Slots,
            source_provider::{LoadRequest, SourceInput},
        };

        let sources = |_: &LoadRequest| {
            Ok(Some(SourceInput::new(
                "reader.cljs",
                "(ns reader) #size 40",
            )))
        };
        // At the default 64 MiB, no worker gets an engine. At 192 MiB, the
        // three reserved macro shares leave no shared macro headroom.
        for (jobs, limit, workers) in [(1, None, 0), (3, None, 0), (3, Some(192 << 20), 2)] {
            let mut host = MacroHost::new();
            if let Some(limit) = limit {
                host.evaluator_options.memory_limit = limit;
            }
            host.register_compiler_data_reader(Name::new(None, "size"), SIZE_READER)
                .unwrap();
            let mut stats = CompileStats::default();
            let (program, _) = analyze_namespace_entry_recorded_with_provider(
                "reader",
                &sources,
                &mut host,
                Default::default(),
                &mut Vec::new(),
                EntryRecorders {
                    stats: Some(&mut stats),
                    slots: Slots::new(jobs).unwrap(),
                    ..Default::default()
                },
            )
            .unwrap_or_else(|error| panic!("{jobs} jobs at {limit:?}: {error}"));
            assert_eq!(stats.deferred_units.pool_engine_workers, workers);
            let evaluator = Evaluator::new(Default::default()).unwrap();
            let result = evaluator.evaluate(&program).unwrap();
            assert_eq!(evaluator.number(result).unwrap(), (40 << 20) as f64);
        }
    }

    #[cfg(light_native)]
    #[test]
    fn reader_memory_limit_errors_name_the_tag_in_serial_and_parallel_builds() {
        for (jobs, limit, cap, size) in [
            (1, 192 << 20, "192", 193),
            (3, 192 << 20, "192", 193),
            (1, 49 << 19, "24.5", 25),
        ] {
            let mut host = MacroHost::new();
            host.evaluator_options.memory_limit = limit;
            host.register_compiler_data_reader(Name::new(None, "size"), SIZE_READER)
                .unwrap();
            host.begin_compilation();
            host.session_handle().unwrap().plan_engine_pool(jobs);
            let literal = format!("#size {size}");
            let error = host
                .read_compiler_form(&Source::new("reader.cljs", literal.as_str()))
                .unwrap_err();
            assert!(error.message.contains("#size"), "{error}");
            assert!(
                error.message.contains(&format!(
                    "data reader exceeded its own {cap} MiB memory allowance. Raise the macro memory limit"
                )),
                "{error}"
            );
            assert_eq!(error.span.text(), literal);
        }
    }

    #[cfg(light_v8)]
    #[test]
    fn parallel_macro_heap_starts_at_the_same_limit_with_an_unused_reader() {
        let start = |register_reader| {
            let mut host = MacroHost::new();
            assert_eq!(host.data_reader_count(), 0);
            host.evaluator_options.memory_limit = 192 << 20;
            if register_reader {
                host.register_compiler_data_reader(Name::new(None, "size"), SIZE_READER)
                    .unwrap();
            }
            host.begin_compilation();
            host.session_handle().unwrap().plan_engine_pool(3);
            let macro_heap = host.new_compiler_evaluator().unwrap();
            host.read_compiler_form(&Source::new(
                "reader.cljs",
                r#"#uuid "550e8400-e29b-41d4-a716-446655440000""#,
            ))
            .unwrap();
            assert!(host.engine.data_readers.borrow().evaluator.is_none());
            let session = host.session_handle().unwrap();
            let memory = &session.shared().resources().unwrap().memory;
            assert_eq!(memory.main_base(), 64 << 20);
            let heap_limit = macro_heap.v8_heap_limit();
            let buffer = macro_heap
                .evaluate_js("new ArrayBuffer(56 * 1024 * 1024)")
                .unwrap();
            assert_eq!(macro_heap.headroom_held(), 0);
            macro_heap.release(buffer).unwrap();
            heap_limit
        };
        let without_reader = start(false);
        assert!(without_reader >= 64 << 20);
        assert_eq!(start(true), without_reader);
    }

    #[cfg(light_native)]
    #[test]
    fn engine_worker_data_reader_allocates_40_mib_without_shared_headroom() {
        use crate::{compilation_session::PoolEngines, scheduler::Slots};

        let mut host = MacroHost::new();
        host.evaluator_options.memory_limit = 192 << 20;
        host.register_compiler_data_reader(Name::new(None, "size"), SIZE_READER)
            .unwrap();
        host.begin_compilation();
        crate::compiler_bootstrap::prepare(&host).unwrap();
        let session = host.session_handle().unwrap();
        session.plan_engine_pool(3);
        let environment = host.environment();
        session
            .start_pool(
                Slots::new(3).unwrap(),
                PoolEngines::Persistent,
                3,
                environment.clone(),
                Default::default(),
            )
            .unwrap();
        assert_eq!(session.shared().resources().unwrap().memory.headroom(), 0);
        let (send, receive) = std::sync::mpsc::channel();
        assert!(session.submit_namespace(
            0,
            true,
            Box::new(move |context| {
                let context = context.expect("engine worker");
                assert!(context.has_engine);
                let mut worker = MacroHost::from_parts(environment, context.view.engine_frame());
                let result = worker.read_compiler_form(&Source::new("reader.cljs", "#size 40"));
                let macro_heap = &worker.engine.bootstrap.as_ref().unwrap().evaluator;
                let allocation = macro_heap
                    .evaluate_js("new ArrayBuffer(56 * 1024 * 1024)")
                    .and_then(|id| macro_heap.release(id));
                send.send((result, allocation)).unwrap();
                false
            }),
        ));
        let (form, allocation) = receive.recv().unwrap();
        let form = form.unwrap().unwrap();
        assert!(matches!(
            form.data().kind(),
            DatumKind::Integer(41_943_040) | DatumKind::Double(41_943_040.0)
        ));
        allocation.unwrap();
        session.finish_pool();
    }

    #[cfg(light_v8)]
    #[test]
    fn a_reader_can_keep_live_memory_while_macros_use_their_full_share() {
        let mut host = MacroHost::new();
        host.evaluator_options.memory_limit = 192 << 20;
        host.register_compiler_data_reader(
            Name::new(None, "held"),
            "(fn [mib]
               (if (pos? mib)
                 (do (set! (.-held js/globalThis) (js/ArrayBuffer. (* mib 1024 1024))) mib)
                 (let [bytes (.-byteLength (.-held js/globalThis))]
                   (set! (.-held js/globalThis) nil)
                   bytes)))",
        )
        .unwrap();
        host.begin_compilation();
        host.session_handle().unwrap().plan_engine_pool(3);
        let macro_heap = host.new_compiler_evaluator().unwrap();
        host.engine.bootstrap = Some(crate::compiler_bootstrap::bind(macro_heap.clone()).unwrap());
        let initial_limit = macro_heap.v8_heap_limit();

        let buffer_before = macro_heap
            .evaluate_js("new ArrayBuffer(48 * 1024 * 1024)")
            .unwrap();
        host.read_compiler_form(&Source::new("reader.cljs", "#held 40"))
            .unwrap();
        assert_eq!(macro_heap.v8_heap_limit(), initial_limit);
        macro_heap.release(buffer_before).unwrap();
        macro_heap.collect_garbage();
        let buffer = macro_heap
            .evaluate_js("new ArrayBuffer(56 * 1024 * 1024)")
            .unwrap();

        let form = host
            .read_compiler_form(&Source::new("reader.cljs", "#held 0"))
            .unwrap()
            .unwrap();
        assert!(matches!(
            form.data().kind(),
            DatumKind::Integer(41_943_040) | DatumKind::Double(41_943_040.0)
        ));
        macro_heap.release(buffer).unwrap();
    }

    #[cfg(light_native)]
    #[test]
    fn starting_the_pool_after_the_coordinator_engine_preserves_worker_resources() {
        use crate::{compilation_session::PoolEngines, scheduler::Slots};

        let mut host = MacroHost::new();
        host.evaluator_options.memory_limit = 192 << 20;
        host.register_compiler_default_data_reader("(fn [tag value] value)")
            .unwrap();
        host.begin_compilation();
        let session = host.session_handle().unwrap();
        session.plan_engine_pool(3);
        let coordinator = host.new_compiler_evaluator().unwrap();
        session
            .start_pool(
                Slots::new(3).unwrap(),
                PoolEngines::Persistent,
                3,
                host.environment(),
                Default::default(),
            )
            .unwrap();
        let resources = session.shared().resources().unwrap();
        assert_eq!(resources.memory.main_base(), 64 << 20);
        assert_eq!(resources.memory.base(), 64 << 20);
        assert_eq!(resources.memory.headroom(), 0);

        let worker_macro = crate::evaluator::Evaluator::new_for_build(
            host.evaluator_options.clone(),
            resources,
            false,
        )
        .unwrap();
        let mut worker = MacroHost::bind(host.environment(), None).unwrap();
        worker.engine.catalog = Some(session.shared().clone());
        let worker_reader = worker.new_data_reader_evaluator().unwrap();
        session.cancel_pool();
        for control in [
            crate::evaluator::MacroEvaluator::control(&worker_macro),
            worker_reader.control(),
        ] {
            assert!(control.check().unwrap_err().0.contains("cancelled"));
        }
        assert!(coordinator.control().check().is_ok());
        session.finish_pool();
    }

    #[cfg(light_native)]
    #[test]
    fn a_reader_loop_obeys_the_build_or_interactive_deadline() {
        use crate::evaluator::{EvaluatorOptions, ExecutionControl};
        use std::time::{Duration, Instant};

        for interactive in [false, true] {
            let mut host = MacroHost::new();
            host.register_compiler_default_data_reader("(fn [tag x] (if x (loop [] (recur)) 42))")
                .unwrap();
            if interactive {
                host.tables.interactive = true;
                host.engine.interactive_control =
                    Some(ExecutionControl::new(&host.evaluator_options).unwrap());
            } else {
                host.begin_compilation();
            }
            let macro_heap = host.new_compiler_evaluator().unwrap();
            host.read_compiler_form(&Source::new("reader.cljs", "#reader false"))
                .unwrap();
            let control = macro_heap.control();
            let started = Instant::now();
            control
                .begin(&EvaluatorOptions {
                    timeout: Duration::from_millis(100),
                    ..host.evaluator_options.clone()
                })
                .unwrap();
            let error = host
                .read_compiler_form(&Source::new("reader.cljs", "#reader true"))
                .unwrap_err();
            assert!(error.message.contains("deadline exceeded"), "{error}");
            assert_eq!(error.span.text(), "#reader true");
            assert!(started.elapsed() < Duration::from_secs(5));
            assert!(control.poll().unwrap_err().0.contains("deadline exceeded"));
        }
    }

    #[cfg(light_native)]
    #[test]
    fn a_reader_exception_leaves_the_compilation_control_usable() {
        let mut host = MacroHost::new();
        host.register_compiler_default_data_reader(
            "(fn [tag x] (if x (throw (js/Error. \"reader failed\")) 42))",
        )
        .unwrap();
        host.begin_compilation();
        let macro_heap = host.new_compiler_evaluator().unwrap();
        let error = host
            .read_compiler_form(&Source::new("reader.cljs", "#reader true"))
            .unwrap_err();
        assert!(error.message.contains("reader failed"), "{error}");
        assert!(macro_heap.control().poll().is_ok());
        let value = macro_heap.evaluate_js("42").unwrap();
        macro_heap.release(value).unwrap();
        assert!(matches!(
            host.read_compiler_form(&Source::new("reader.cljs", "#reader false"))
                .unwrap()
                .unwrap()
                .data()
                .kind(),
            DatumKind::Integer(42) | DatumKind::Double(42.0)
        ));
    }

    #[cfg(light_native)]
    #[test]
    fn compiler_reader_has_its_own_memory_allowance_and_namespace_registry() {
        let mut host = MacroHost::new();
        host.register_compiler_default_data_reader("(fn [tag value] value)")
            .unwrap();
        host.begin_compilation();

        let macro_heap = host.new_compiler_evaluator().unwrap();
        let reader_heap = host.new_data_reader_evaluator().unwrap();
        let macro_registry = macro_heap.reader_namespaces().unwrap();
        let reader_registry = reader_heap.reader_namespaces().unwrap();
        assert!(!std::rc::Rc::ptr_eq(&macro_registry, &reader_registry));

        // Live double arrays grow the V8 heap itself beyond its 16 MiB
        // startup threshold independently of the backing-store allocator.
        let value = reader_heap
            .evaluate_js(
                "(() => {
                    const arrays = [];
                    for (let i = 0; i < 20; i++) arrays.push(new Array(262144).fill(1.5));
                    return arrays[0][0] + arrays[19][262143];
                })()",
            )
            .unwrap();
        assert_eq!(reader_heap.number(value).unwrap(), 3.0);
        reader_heap.release(value).unwrap();
        let error = reader_heap
            .evaluate_js("new ArrayBuffer(65 * 1024 * 1024)")
            .unwrap_err();
        assert!(
            error
                .0
                .contains("data reader exceeded its own 64 MiB memory allowance"),
            "{error}"
        );
        assert!(macro_heap.control().poll().is_ok());
    }

    #[test]
    fn default_reader_is_compiled_typed_and_preserves_reader_precedence() {
        fn number(form: &Form) -> f64 {
            match form.data().kind() {
                DatumKind::Integer(n) => *n as f64,
                DatumKind::Double(n) => *n,
                _ => panic!("expected number"),
            }
        }
        let mut host = MacroHost::new();
        host.register_compiler_default_data_reader("(fn [tag value] [(str tag) value])")
            .unwrap();
        host.register_compiler_data_reader(Name::new(None, "named"), "(fn [value] (+ value 1))")
            .unwrap();
        let read = |host: &mut MacroHost, text: &str| {
            host.read_compiler_form(&Source::new("reader.cljs", text))
                .unwrap()
                .unwrap()
        };
        let form = read(&mut host, "#demo/missing 7");
        let children = form.children();
        assert!(
            matches!(children[0].data().kind(), DatumKind::String(text) if String::from_utf16_lossy(text) == "demo/missing")
        );
        assert_eq!(number(&children[1]), 7.0);
        assert_eq!(number(&read(&mut host, "#named 7")), 8.0);
        assert!(matches!(
            read(&mut host, "#inst \"2020-01-01\"").data().kind(),
            DatumKind::CompilerLiteral { .. }
        ));
        host.begin_compilation();
        assert!(host.engine.data_readers.borrow().default_function.is_none());
        assert_eq!(read(&mut host, "#unknown 9").children().len(), 2);
        host.register_compiler_default_data_reader("(fn [tag value] 42)")
            .unwrap();
        assert_eq!(number(&read(&mut host, "#unknown 9")), 42.0);
    }
}
