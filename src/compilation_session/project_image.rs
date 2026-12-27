//! One optional image per build, never an image of an expansion. Only the
//! compiler's private table of inert closures is warm. A receiver still
//! starts with cursor zero, no readers, no root slots and no producer claims.
//! The normal demand path (including overlays and nested compiler services)
//! decides whether a closure becomes visible at all.
use super::*;
use crate::compiler_evaluator::{CompilerEvaluator, ProjectHits, ProjectImage};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

const MAX_FUNCTIONS: usize = 96;
const MAX_SOURCE: usize = 128 << 10;
const MAX_IMAGE: usize = 16 << 20;

impl CompilationSession {
    // Leave at least two thirds of the initial graph for the fresh pair.
    // Skip staging unless the prefix spans two drain windows. Lazy loads
    // never move the limit.
    pub(crate) fn late_fork_limit(initial: usize) -> Option<usize> {
        let limit = initial / 3;
        (limit >= 2 * crate::analyzer::DRAIN_LAG).then_some(limit)
    }
}

// A full batch of distinct demands is a hint that useful closures may
// exist. Count even unprepared or ineligible units here. Only Batch::select
// decides what the donor can use. Sample time only at safe dispatch points.
fn admission_reason(
    demands: usize,
    published: usize,
    limit: usize,
    elapsed: Duration,
) -> Option<&'static str> {
    if demands >= MAX_FUNCTIONS {
        Some("demand")
    } else if published >= limit {
        Some("prefix")
    } else if elapsed >= Duration::from_secs(1) {
        Some("elapsed")
    } else {
        None
    }
}

impl SharedCatalog {
    pub(crate) fn plan_project_image(&self, isolates: usize, host: &MacroHost, late: bool) {
        if isolates > 1 && self.resources().is_none() && !self.form_graphs() {
            // A fixed stress assignment must not change owners mid-build.
            #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
            let late = late && self.perturbation.get().is_none();
            debug_assert!(!late || isolates == 4);
            let _ = self.project.set(Fork {
                settings: settings(host),
                state: Mutex::new(State {
                    // Slot one is outside the late transfer, including if
                    // its first engine starts only after admission widens.
                    remaining: isolates - 1 - usize::from(late),
                    ..State::default()
                }),
                ready: Condvar::new(),
                gathering: std::sync::atomic::AtomicBool::new(true),
                trace: std::env::var("LIGHT_CLJS_BBP_PROJECT_FORK_STATS").as_deref() == Ok("1"),
                donor_hits: Arc::default(),
                branch_hits: Arc::default(),
                worker_donor: isolates > 2,
                late,
                demands: Default::default(),
            });
        }
    }

    pub(crate) fn late_project_image(&self) -> bool {
        self.project.get().is_some_and(|fork| fork.late)
    }

    pub(super) fn initial_engine_workers(&self, funded: usize) -> usize {
        if self.late_project_image() { 1 } else { funded }
    }
}

// The two switches used by MacroHost::prepare_compiler_evaluator. Transport
// separately verifies the build pool, fresh realm, and callback layout.
fn settings(host: &MacroHost) -> (bool, bool) {
    (host.assertions_enabled(), host.opaque_packages)
}

struct Identity {
    id: usize,
    key: usize,
    generation: usize,
    position: usize,
}

impl Identity {
    fn current(&self, catalog: &Catalog) -> bool {
        let Some(unit) = catalog.units.get(self.id) else {
            return false;
        };
        unit.goose.key == self.key
            && unit.request.generation == self.generation
            && catalog.roots.unit_positions.get(&self.id) == Some(&self.position)
            && catalog.roots.current(&unit.name)
                == Some(RootSlot::Root {
                    unit: Some(self.id),
                    over_group: false,
                })
            && matches!(&unit.state, AnalysisState::Prepared(_, _, code) if code.project_function)
    }
}

// Never publish a MacroValue or a reader table. This is a bounded hint,
// not a declaration. Only the normal declaration lookup can supply this
// process-unique CodeIdentity on the consuming side.
struct MacroSeed {
    key: usize,
    source: String,
    factory: String,
}
fn initialize_macros(
    evaluator: &dyn CompilerEvaluator,
    rows: Vec<MacroSeed>,
    hits: &Arc<ProjectHits>,
) -> Result<Vec<usize>, String> {
    let mut keys = Vec::with_capacity(rows.len());
    if !rows.is_empty() {
        let mut args = vec!["\0projectMacros".to_owned()];
        for row in rows {
            keys.push(row.key);
            args.push(row.key.to_string());
            args.push(row.source);
            args.push(row.factory);
        }
        evaluator
            .sync_catalog(0, 0, &args)
            .map_err(|e| e.to_string())?;
    }
    evaluator.project_usage(&keys, hits.clone());
    Ok(keys)
}

impl CompilationSession {
    /// Called by the coordinator before dispatching the next namespace.
    /// Open both engine phases together, including already queued units.
    /// No need to drain, start a realm or wait for a publication here.
    pub(crate) fn admit_late_workers(
        &self,
        published: usize,
        limit: usize,
        elapsed: Duration,
    ) -> Option<usize> {
        let fork = self.shared.project.get()?;
        let demands = fork.demands.load(Relaxed);
        let reason = admission_reason(demands, published, limit, elapsed)?;
        let mut pools = self.pool.borrow_mut();
        let pool = pools.as_mut()?;
        debug_assert!(fork.late && pool.mixed && pool.engines == PoolEngines::Persistent);
        let admitted = self.shared.resources().unwrap().isolates - 1;
        if fork.trace {
            eprintln!(
                "bbp-project late published={published} workers=1->{} cursor={} early_starts={} reason={reason} demands={demands} limit={limit} us={} assist={}",
                admitted,
                self.shared.journal_len.load(Relaxed),
                self.shared.counters.isolates.load(Relaxed),
                elapsed.as_micros(),
                self.shared.extended_assist()
            );
        }
        pool.submitter
            .widen_phases(&[UNIT_ENGINE_PHASE, TOP_ENGINE_PHASE], admitted);
        pool.engine_workers = admitted;
        Some(admitted)
    }

    // With a single worker the only possible donor is the coordinator.
    // Its setup can predate *every* project function. Try again at the
    // first actual emitted declaration, before its first reader effect.
    // With multiple workers, instead gather successful declarations for
    // a fresh worker donor, even when no root has been demanded yet.
    pub(crate) fn project_macro(
        &self,
        host: &MacroHost,
        engine: &dyn MacroEvaluator,
        program: &Program,
        key: usize,
        unit: &str,
        published: bool,
    ) -> Result<(), String> {
        let Some(fork) = self.shared.project.get() else {
            return Ok(());
        };
        if !fork.gathering()
            || fork.worker_donor != published
            || self.local_overlay.borrow().is_some()
            || host.engine.catalog.is_some()
            || settings(host) != fork.settings
        {
            return Ok(());
        }
        let Some(bootstrap) = self.bootstrap() else {
            return Ok(());
        };
        let evaluator = bootstrap.evaluator.as_ref();
        if engine.heap() == 0
            || engine.heap() != evaluator.heap()
            || (!published && !evaluator.project_macro_boundary())
        {
            return Ok(());
        }
        let Some(factory) = crate::emitter::project_macro_factory(program, unit) else {
            if fork.trace {
                eprintln!(
                    "bbp-project macro ineligible key={key} bytes={}",
                    unit.len()
                );
            }
            return Ok(());
        };
        let row = MacroSeed {
            key,
            source: format!("rt => rt.core.macroReaderFunction(({})(rt))", unit),
            factory,
        };
        let mut state = fork.lock();
        if !matches!(state.phase, Phase::Open) || state.remaining == 0 {
            return Ok(());
        }
        if published {
            let bytes = row.factory.len() + row.source.len();
            // A long declaration prefix must leave capacity for helpers
            // whose demand we only learn about later, at the donor.
            let (count, limit) = if fork.late {
                (MAX_FUNCTIONS / 2, MAX_SOURCE / 2)
            } else {
                (MAX_FUNCTIONS, MAX_SOURCE)
            };
            if state.macros.len() < count && bytes <= limit - state.macro_bytes {
                state.macro_bytes += bytes;
                state.macros.push(row);
            }
            return Ok(());
        }
        if state.slots != 0 {
            return Ok(());
        }
        state.phase = Phase::Building;
        drop(state);
        let mut publisher = Publisher {
            fork,
            outcome: Phase::Closed,
        };
        if self.shared.lock().abandoned.is_some() {
            return Ok(());
        }
        let start = Instant::now();
        evaluator.project_ready().map_err(|e| e.to_string())?;
        let macros = initialize_macros(evaluator, vec![row], &fork.donor_hits)?;
        let image = evaluator
            .capture_project(MAX_IMAGE)
            .map_err(|e| e.to_string())?;
        if fork.trace {
            eprintln!(
                "bbp-project macro donor=coordinator key={key} captured={} bytes={} us={}",
                image.is_some(),
                image.as_ref().map_or(0, |i| i.len()),
                start.elapsed().as_micros()
            );
        }
        if let Some(image) = image {
            publisher.outcome = Phase::Published(Arc::new(Seed {
                image,
                ids: Vec::new(),
                macros,
                reset_cursor: true,
            }));
        }
        Ok(())
    }
}

struct Seed {
    image: Arc<ProjectImage>,
    ids: Vec<Identity>,
    macros: Vec<usize>,
    reset_cursor: bool,
}

struct Batch {
    // Clone only immutable handles under the catalog lock. Copy and encode
    // bounded source text once outside it, dropping it before capture.
    rows: Vec<(Identity, Arc<crate::emitter::DeferredUnit>)>,
    cursor: usize,
    prepared: usize,
    demanded: usize,
    inert: usize,
    bytes: usize,
}
impl Batch {
    // Count macro sources and their split factories against the same
    // per-image limits as deferred helpers.
    fn select(
        catalog: &Catalog,
        coordinator: bool,
        macro_count: usize,
        macro_bytes: usize,
    ) -> Self {
        let mut batch = Self {
            rows: Vec::new(),
            cursor: catalog.journal.registrations.len(),
            prepared: 0,
            demanded: 0,
            inert: 0,
            bytes: macro_bytes,
        };
        for (id, unit) in catalog.units.iter().enumerate().rev() {
            if macro_count + batch.rows.len() >= MAX_FUNCTIONS || batch.bytes >= MAX_SOURCE {
                break;
            }
            let AnalysisState::Prepared(_, _, code) = &unit.state else {
                continue;
            };
            batch.prepared += 1;
            batch.demanded += usize::from(unit.emitted);
            batch.inert += usize::from(code.project_function);
            // Before first coordinator attach there are no prior demands.
            // For later donors restrict work to demonstrated demand.
            if (!coordinator && !unit.emitted)
                || !code.project_function
                || id >= LOCAL_UNIT_BASE
                || code.code().len() > MAX_SOURCE - batch.bytes
            {
                continue;
            }
            let Some(&position) = catalog.roots.unit_positions.get(&id) else {
                continue;
            };
            let Some(Registration::Root(name, Some(registered), None, false, _)) =
                catalog.journal.registrations.get(position)
            else {
                continue;
            };
            let identity = Identity {
                id,
                key: unit.goose.key,
                generation: unit.request.generation,
                position,
            };
            if *registered != id || name != &unit.name || !identity.current(catalog) {
                continue;
            }
            batch.bytes += code.code().len();
            batch.rows.push((identity, code.clone()));
        }
        batch
    }

    fn initialize(
        self,
        evaluator: &dyn CompilerEvaluator,
        trace: bool,
    ) -> Result<Vec<Identity>, String> {
        let mut args = vec!["\0project".to_owned(), usize::from(trace).to_string()];
        let mut ids = Vec::with_capacity(self.rows.len());
        for (identity, code) in self.rows {
            args.push(identity.id.to_string());
            args.push(code.code().to_owned());
            ids.push(identity);
        }
        evaluator
            .sync_catalog(0, 0, &args)
            .map_err(|e| e.to_string())?;
        Ok(ids)
    }
}

pub(super) struct Fork {
    settings: (bool, bool),
    state: Mutex<State>,
    ready: Condvar,
    gathering: std::sync::atomic::AtomicBool,
    trace: bool,
    donor_hits: Arc<ProjectHits>,
    branch_hits: Arc<ProjectHits>,
    worker_donor: bool,
    late: bool,
    demands: std::sync::atomic::AtomicUsize,
}
#[derive(Default)]
struct State {
    macros: Vec<MacroSeed>,
    macro_bytes: usize,
    slots: usize,
    remaining: usize,
    phase: Phase,
    restored: usize,
    stale: usize,
    mismatches: usize,
    #[cfg(test)]
    joined: Option<std::sync::mpsc::Sender<usize>>,
}
#[derive(Default)]
enum Phase {
    #[default]
    Open,
    Building,
    Published(Arc<Seed>),
    Closed,
}

// No catalog or fork lock during a transport call. Always release waiters
// on error or unwind. Building executes only compiler-proven factories,
// never reader events, nested demands or forwarded build requests.
struct Publisher<'a> {
    fork: &'a Fork,
    outcome: Phase,
}
impl Drop for Publisher<'_> {
    fn drop(&mut self) {
        let mut state = self.fork.lock();
        if matches!(state.phase, Phase::Building) {
            state.phase = std::mem::replace(&mut self.outcome, Phase::Closed);
        }
        self.fork
            .gathering
            .store(matches!(state.phase, Phase::Open), Relaxed);
        self.fork.ready.notify_all();
    }
}
pub(super) enum Preparation {
    Cold,
    Restored,
    // The speculative eval failed before any demands or producer claims.
    // Its evaluator is terminal. Start the actual job with a new BBP realm.
    Discard,
}
impl Fork {
    // Only the first shared emission of each unit, under the existing
    // catalog lock. The coordinator samples this without taking either lock.
    pub(super) fn note_demand(&self) {
        if self.late && self.gathering() {
            self.demands.fetch_add(1, Relaxed);
        }
    }

    // Stop inspecting new IR as soon as the batch is final or no receiver
    // remains. This is only a work-saving hint, never a publication fence.
    pub(super) fn gathering(&self) -> bool {
        self.gathering.load(Relaxed)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    // None denotes a just-constructed coordinator. It can donate but cannot
    // import. Only the first engine in each persistent worker slot can join.
    pub(super) fn prepare(
        &self,
        shared: &SharedCatalog,
        host: &MacroHost,
        evaluator: &dyn CompilerEvaluator,
        slot: Option<usize>,
    ) -> Result<Preparation, String> {
        let clean = evaluator.project_prepared();
        let control = evaluator.control();
        let poll = || control.poll().map_err(|e| e.to_string());
        poll()?;
        // Never join a publication on the early engine, even on a cold
        // restart racing with the donor. Its lease promotes as usual.
        if self.late && slot == Some(1) {
            return Ok(Preparation::Cold);
        }
        let mut state = self.lock();
        // When there are multiple workers, prefer a later worker donor:
        // it can select functions already demanded by this compilation.
        if slot.is_none() && (state.remaining != 1 || state.slots != 0) {
            return Ok(Preparation::Cold);
        }
        #[cfg(test)]
        if let (Phase::Building, Some(joined), Some(slot)) = (&state.phase, &state.joined, slot) {
            let _ = joined.send(slot);
        }
        while matches!(state.phase, Phase::Building) {
            if slot.is_none() {
                return Ok(Preparation::Cold);
            }
            state = self
                .ready
                .wait_timeout(state, Duration::from_millis(5))
                .unwrap_or_else(PoisonError::into_inner)
                .0;
            poll()?;
        }
        // Count consumption *after* publication. Threads waiting on the
        // same donor each need to clone the image before its final release.
        if let Some(slot) = slot {
            let bit = 1usize << slot;
            if state.slots & bit != 0 || state.remaining == 0 {
                return Ok(Preparation::Cold);
            }
            state.slots |= bit;
            state.remaining -= 1;
            if state.remaining == 0 {
                self.gathering.store(false, Relaxed);
                state.macros.clear();
                state.macro_bytes = 0;
            }
        }
        if !clean || settings(host) != self.settings {
            state.mismatches += 1;
            if state.remaining == 0 {
                drop(std::mem::replace(&mut state.phase, Phase::Closed));
            }
            return Ok(Preparation::Cold);
        }
        if let Phase::Published(seed) = &state.phase {
            if slot.is_none() {
                return Ok(Preparation::Cold);
            }
            let seed = seed.clone();
            if state.remaining == 0 {
                state.phase = Phase::Closed;
            }
            drop(state);
            let valid = {
                let catalog = shared.lock();
                catalog.abandoned.is_none() && seed.ids.iter().all(|id| id.current(&catalog))
            };
            if !valid {
                self.lock().stale += 1;
                return Ok(Preparation::Cold);
            }
            poll()?;
            let start = Instant::now();
            evaluator
                .restore_project(&seed.image)
                .map_err(|e| e.to_string())?;
            if seed.reset_cursor {
                evaluator
                    .sync_catalog(0, 0, &["\0projectReset".to_owned()])
                    .map_err(|e| e.to_string())?;
            }
            evaluator.project_usage(&seed.macros, self.branch_hits.clone());
            self.lock().restored += 1;
            if self.trace {
                eprintln!(
                    "bbp-project restore slot={slot:?} functions={} bytes={} us={}",
                    seed.ids.len() + seed.macros.len(),
                    seed.image.len(),
                    start.elapsed().as_micros()
                );
            }
            return Ok(Preparation::Restored);
        }
        if !matches!(state.phase, Phase::Open) || state.remaining == 0 {
            if self.trace {
                eprintln!(
                    "bbp-project ordinary slot={slot:?} cursor={} remaining={} closed={}",
                    shared.journal_len.load(Relaxed),
                    state.remaining,
                    matches!(state.phase, Phase::Closed)
                );
            }
            return Ok(Preparation::Cold);
        }
        state.phase = Phase::Building;
        let rows = std::mem::take(&mut state.macros);
        let macro_bytes = std::mem::take(&mut state.macro_bytes);
        drop(state);
        let mut publisher = Publisher {
            fork: self,
            outcome: Phase::Closed,
        };
        let start = Instant::now();
        let batch = {
            let catalog = shared.lock();
            if catalog.abandoned.is_some() {
                return Ok(Preparation::Cold);
            }
            Batch::select(&catalog, slot.is_none(), rows.len(), macro_bytes)
        };
        if self.trace {
            eprintln!(
                "bbp-project donor={slot:?} cursor={} prepared={} demanded={} inert={} selected={} source_bytes={}",
                batch.cursor,
                batch.prepared,
                batch.demanded,
                batch.inert,
                batch.rows.len(),
                batch.bytes
            );
        }
        if self.trace {
            eprintln!("bbp-project donor={slot:?} macros={}", rows.len());
        }
        if batch.rows.is_empty() && rows.is_empty() {
            publisher.outcome = Phase::Open;
            return Ok(Preparation::Cold);
        }
        poll()?;
        evaluator.project_ready().map_err(|e| e.to_string())?;
        let initialized = (|| {
            let ids = if batch.rows.is_empty() {
                Vec::new()
            } else {
                batch.initialize(evaluator, self.trace)?
            };
            let macros = initialize_macros(evaluator, rows, &self.donor_hits)?;
            Ok::<_, String>((ids, macros))
        })();
        let (ids, macros) = match initialized {
            Ok(pair) => pair,
            Err(error) => {
                // Compilation of an unused body can fail even for an inert
                // factory (for example the JS parser nesting limit). Preserve
                // cancellation and deadlines. Never reuse a failed evaluator.
                if !control.invalidated() {
                    return Err(error);
                }
                let Some(resources) = shared.resources() else {
                    return Err(error);
                };
                let parent = if slot.is_some() {
                    &resources.workers
                } else {
                    &resources.control
                };
                parent.poll().map_err(|e| e.to_string())?;
                if self.trace {
                    eprintln!("bbp-project discarded speculative donor: {error}");
                }
                return Ok(Preparation::Discard);
            }
        };
        poll()?;
        let image = evaluator
            .capture_project(MAX_IMAGE)
            .map_err(|e| e.to_string())?;
        if self.trace {
            eprintln!(
                "bbp-project captured={} bytes={} us={}",
                image.is_some(),
                image.as_ref().map_or(0, |x| x.len()),
                start.elapsed().as_micros()
            );
        }
        if let Some(image) = image {
            publisher.outcome = Phase::Published(Arc::new(Seed {
                image,
                ids,
                macros,
                reset_cursor: false,
            }));
        }
        Ok(Preparation::Cold)
    }

    pub(super) fn finish(&self) {
        let mut state = self.lock();
        self.gathering.store(false, Relaxed);
        state.macros.clear();
        state.macro_bytes = 0;
        let phase = std::mem::replace(&mut state.phase, Phase::Closed);
        if self.trace {
            eprintln!(
                "bbp-project restored={} stale={} config_mismatch={} donor_hits={} branch_hits={} macro_donor_hits={} macro_branch_hits={} unused_slots={}",
                state.restored,
                state.stale,
                state.mismatches,
                self.donor_hits.roots.load(Relaxed),
                self.branch_hits.roots.load(Relaxed),
                self.donor_hits.macros.load(Relaxed),
                self.branch_hits.macros.load(Relaxed),
                state.remaining
            );
        }
        drop(state);
        drop(phase);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(isolates: usize) -> (Rc<CompilationSession>, MacroEnvironment) {
        project_fixture(isolates, false)
    }

    fn project_fixture(isolates: usize, late: bool) -> (Rc<CompilationSession>, MacroEnvironment) {
        let _names = crate::generated_names::enter_namespace(1);
        let (mut session, ids, _) = worker_tests::registered(
            r#"(defn plus-one [x] (+ x 1))
               (defn run [x] (plus-one x))
               (def counted (set! (.-countedRuns js/globalThis)
                              (+ 1 (or (.-countedRuns js/globalThis) 0))))
               (defn raw [] (js* "21"))
               (defn deep [x] (inc (inc (inc (inc (inc (inc (inc (inc (inc (inc (inc (inc (inc (inc x)))))))))))))))
               (defn many ([x] x) ([x y] (+ x y)))"#,
        );
        let mut host = MacroHost::new();
        host.evaluator_options.memory_limit = isolates * (64 << 20);
        session.shared.plan_project_image(isolates, &host, late);
        Arc::get_mut(&mut session.shared)
            .unwrap()
            .project
            .get_mut()
            .unwrap()
            .trace = true;
        session
            .shared
            .initialize_resources(&host.evaluator_options, isolates, true)
            .unwrap();
        for id in ids.values().copied() {
            session.analyze(id, None).unwrap();
            session.release_application_ir(id);
        }
        (Rc::new(session), host.environment())
    }

    #[test]
    fn project_selection_requires_current_inert_initializers() {
        let (session, _) = fixture(3);
        let mut c = session.shared.lock();
        assert!(Batch::select(&c, false, 0, 0).rows.is_empty());
        assert!(Batch::select(&c, true, MAX_FUNCTIONS, 0).rows.is_empty());
        assert!(Batch::select(&c, true, 1, MAX_SOURCE).rows.is_empty());
        assert_eq!(Batch::select(&c, true, MAX_FUNCTIONS - 1, 0).rows.len(), 1);
        let batch = Batch::select(&c, true, 0, 0);
        let names: Vec<_> = batch
            .rows
            .iter()
            .map(|(row, _)| c.units[row.id].name.as_str())
            .collect();
        assert_eq!(names, ["cljs.user/run", "cljs.user/plus-one"]);
        let row = &batch.rows[0].0;
        c.units[row.id].emitted = true;
        assert_eq!(Batch::select(&c, false, 0, 0).rows.len(), 1);
        c.units[row.id].request.generation += 1;
        assert!(!row.current(&c));
        c.units[row.id].request.generation -= 1;
        c.roots
            .set("cljs.user/run", row.position + 1, RootSlot::Unbound);
        assert!(!row.current(&c));
    }

    fn demand(view: &WorkerView) {
        assert_eq!(view.installed.get(), 0);
        view.install(None).unwrap();
        let evaluator = &view.host.engine.bootstrap.as_ref().unwrap().evaluator;
        let value = evaluator
            .evaluate_js(
                r#"(() => {
            const roots = globalThis.__lightCompilerRoots;
            __lightRootService('project-hit\x007');
            if ('evaluateProject' in __lightEvaluator) throw Error('visible BBP hook');
            if (globalThis.countedRuns !== undefined) throw new Error("early initializer");
            const fn = roots["cljs.user/run"];
            if (fn.mark || fn(41) !== 42 || fn !== roots["cljs.user/run"])
              throw new Error("shared function or failed nested demand");
            fn.mark = true;
            if (roots["cljs.user/counted"] !== 1 || roots["cljs.user/counted"] !== 1)
              throw new Error("initializer replay");
            return null;
        })()"#,
            )
            .unwrap();
        evaluator.release(value).unwrap();
    }

    #[test]
    fn project_coordinator_can_seed_a_single_worker_before_first_demand() {
        let (session, env) = fixture(2);
        let shared = &session.shared;
        let resources = shared.resources().unwrap();
        let main = Rc::new(
            crate::evaluator::Evaluator::new_for_build(
                env.evaluator_options().clone(),
                resources,
                true,
            )
            .unwrap(),
        );
        let host = MacroHost::bind(env.clone(), Some(main.clone())).unwrap();
        assert!(
            session
                .attach_engine(host.engine.bootstrap.as_ref().unwrap(), &host, true)
                .unwrap()
        );
        let worker = worker_view(shared, PoolEngines::Persistent, &env, 1).unwrap();
        assert!(worker.restored_project.get());
        demand(&worker);
        let fork = shared.project.get().unwrap();
        assert_eq!(fork.branch_hits.roots.load(Relaxed), 2);
        assert_eq!(fork.donor_hits.roots.load(Relaxed), 0);
        assert_eq!(resources.memory.headroom(), 0);
        assert_eq!(resources.memory.reserve_image(1), 0);
    }

    #[test]
    fn project_late_admission_bounds_sparse_and_empty_workloads() {
        let window = 2 * crate::analyzer::DRAIN_LAG;
        let limit = CompilationSession::late_fork_limit;
        assert_eq!(limit(0), None);
        assert_eq!(limit(3 * window - 1), None);
        assert_eq!(limit(3 * window), Some(window));
        assert_eq!(limit(3 * window + 2), Some(window));
        let reason = |demands, published, ms| {
            admission_reason(demands, published, window, Duration::from_millis(ms))
        };
        assert_eq!(reason(MAX_FUNCTIONS - 1, window - 1, 999), None);
        assert_eq!(reason(MAX_FUNCTIONS, 1, 0), Some("demand"));
        assert_eq!(reason(0, window, 0), Some("prefix"));
        assert_eq!(reason(1, window + 1, 0), Some("prefix"));
        assert_eq!(reason(0, 1, 1000), Some("elapsed"));
        assert_eq!(reason(MAX_FUNCTIONS, window, 1000), Some("demand"));
    }

    #[test]
    fn project_late_admission_counts_distinct_shared_demands_only() {
        for late in [false, true] {
            let (session, _) = project_fixture(4, late);
            let shared = session.shared();
            let fork = shared.project.get().unwrap();
            assert_eq!(fork.demands.load(Relaxed), 0);
            for id in [0, 0, 1, 0, 1] {
                shared.set_emitted(id);
            }
            assert_eq!(fork.demands.load(Relaxed), if late { 2 } else { 0 });
        }
    }

    #[test]
    fn project_late_admission_does_not_require_a_worker_start() {
        let (session, environment) = project_fixture(4, true);
        let limit = 2 * crate::analyzer::DRAIN_LAG;
        assert_eq!(
            session.admit_late_workers(limit, limit, Duration::ZERO),
            None
        );
        session
            .start_pool(
                crate::scheduler::Slots::new(8).unwrap(),
                PoolEngines::Persistent,
                4,
                environment,
                Default::default(),
            )
            .unwrap();
        assert_eq!(session.pool_policy().unwrap().engine_workers, 1);
        assert_eq!(session.admit_late_workers(0, limit, Duration::ZERO), None);
        assert_eq!(
            session.admit_late_workers(1, limit, Duration::from_secs(1)),
            Some(3)
        );
        assert_eq!(session.pool_policy().unwrap().engine_workers, 3);
        assert_eq!(session.shared.counters.isolates.load(Relaxed), 0);
        session.finish_pool();
    }

    #[test]
    fn project_late_admission_reuses_real_demands_in_a_fresh_sibling() {
        check_late_admission(false);
        check_late_admission(true);
    }

    fn check_late_admission(assist: bool) {
        let (session, environment) = project_fixture(4, true);
        let shared = session.shared();
        let fork = shared.project.get().unwrap();
        shared.order_engine_claims();
        if assist {
            shared.enable_drain_assist(Default::default());
            assert!(shared.extended_assist());
        }
        session
            .start_pool(
                crate::scheduler::Slots::new(8).unwrap(),
                PoolEngines::Persistent,
                4,
                environment,
                Default::default(),
            )
            .unwrap();
        // Keep each view busy after its demands so one fast worker cannot
        // take all three jobs. No producer claim is held by these probes.
        let timeout = Duration::from_secs(20);
        let (done, received) = std::sync::mpsc::channel();
        let submit = |index| {
            let done = done.clone();
            let (release, wait) = std::sync::mpsc::channel();
            assert!(session.submit_namespace(
                index,
                true,
                Box::new(move |ctx| {
                    let view = ctx.unwrap().view;
                    demand(view);
                    done.send(view.restored_project.get()).unwrap();
                    wait.recv_timeout(timeout).unwrap();
                    false
                })
            ));
            release
        };
        let early = submit(0);
        assert!(!received.recv_timeout(timeout).unwrap());
        assert!(!session.pools_bundle(false));
        assert!(fork.gathering());
        assert_eq!(fork.lock().remaining, 2);
        assert_eq!(Batch::select(&shared.lock(), false, 0, 0).rows.len(), 2);
        assert_eq!(fork.demands.load(Relaxed), 3); // includes the effectful initializer
        let limit = 2 * crate::analyzer::DRAIN_LAG;
        assert_eq!(session.admit_late_workers(1, limit, Duration::ZERO), None);
        assert_eq!(session.pool_policy().unwrap().engine_workers, 1);
        // Existing runnable jobs must wake the newly admitted slots even
        // without another submission. Both start with a zero cursor, run
        // the effect once locally and see no other realm's function mark.
        let a = submit(1);
        let b = submit(2);
        assert_eq!(
            session.admit_late_workers(limit, limit, Duration::ZERO),
            Some(3)
        );
        assert!(session.pools_bundle(false));
        assert_ne!(
            received.recv_timeout(timeout).unwrap(),
            received.recv_timeout(timeout).unwrap()
        );
        assert_eq!(fork.lock().restored, 1);
        assert_eq!(fork.donor_hits.roots.load(Relaxed), 2);
        assert_eq!(fork.branch_hits.roots.load(Relaxed), 2);
        assert_eq!(shared.counters.isolates.load(Relaxed), 3);
        assert_eq!(shared.resources().unwrap().memory.reserve_image(1), 0);
        for worker in [early, a, b] {
            worker.send(()).unwrap();
        }
        session.finish_pool();
        let pool = &shared.resources().unwrap().memory;
        assert_eq!(pool.reserve_image(1), 1);
        pool.return_image(1);
    }

    #[test]
    fn project_waiters_each_take_the_same_image_and_release_its_charge() {
        let (session, environment) = fixture(4);
        let shared = session.shared.clone();
        let fork = shared.project.get().unwrap();
        let memory = &shared.resources().unwrap().memory;
        let spare = memory.headroom();
        {
            let mut catalog = shared.lock();
            for unit in &mut catalog.units {
                unit.emitted = true;
            }
        }
        let donor = worker_view(&shared, PoolEngines::Persistent, &environment, 1).unwrap();
        demand(&donor);
        assert_eq!(memory.headroom(), spare);
        assert_eq!(memory.reserve_image(1), 0);
        // Hold the publication until both receivers have reached the
        // wait path. No sleep or assumption about thread arrival order.
        let (send, joined) = std::sync::mpsc::channel();
        let published = {
            let mut state = fork.lock();
            state.joined = Some(send);
            std::mem::replace(&mut state.phase, Phase::Building)
        };
        std::thread::scope(|scope| {
            let mut publisher = Publisher {
                fork,
                outcome: Phase::Closed,
            };
            let readers: Vec<_> = (2..=3)
                .map(|slot| {
                    let (shared, environment) = (&shared, &environment);
                    scope.spawn(move || {
                        let view = worker_view(shared, PoolEngines::Persistent, environment, slot)
                            .unwrap();
                        assert!(view.restored_project.get());
                        demand(&view);
                    })
                })
                .collect();
            for _ in 0..2 {
                joined.recv_timeout(Duration::from_secs(20)).unwrap();
            }
            assert_eq!(fork.lock().remaining, 2);
            publisher.outcome = published;
            drop(publisher);
            for reader in readers {
                reader.join().unwrap();
            }
        });
        assert_eq!(fork.lock().restored, 2);
        assert_eq!(fork.donor_hits.roots.load(Relaxed), 2);
        assert_eq!(fork.branch_hits.roots.load(Relaxed), 4);
        assert_eq!(memory.headroom(), spare);
        assert!(matches!(fork.lock().phase, Phase::Closed));
    }

    #[test]
    fn project_wait_cancels_before_publication() {
        check_wait_cancellation(3, false, 1);
        check_wait_cancellation(4, true, 3);
    }

    fn check_wait_cancellation(isolates: usize, late: bool, slot: usize) {
        let (session, environment) = project_fixture(isolates, late);
        let shared = session.shared.clone();
        let fork = shared.project.get().unwrap();
        let (send, joined) = std::sync::mpsc::channel();
        {
            let mut state = fork.lock();
            state.joined = Some(send);
            state.phase = Phase::Building;
        }
        std::thread::scope(|scope| {
            let _publisher = Publisher {
                fork,
                outcome: Phase::Closed,
            };
            let waiter = scope.spawn(|| {
                worker_view(&shared, PoolEngines::Persistent, &environment, slot)
                    .err()
                    .expect("cancelled branch")
            });
            assert_eq!(joined.recv_timeout(Duration::from_secs(20)).unwrap(), slot);
            shared.resources().unwrap().workers.cancel();
            assert!(waiter.join().unwrap().contains("cancelled"));
        });
        assert!(matches!(fork.lock().phase, Phase::Closed));
    }
}

#[cfg(test)]
mod project_regressions {
    use super::*;

    fn fixture(
        source: &str,
        eligible: bool,
        isolates: usize,
    ) -> (Rc<CompilationSession>, MacroHost) {
        let session = CompilationSession::new();
        let mut host = MacroHost::new();
        host.evaluator_options.memory_limit = isolates * (64 << 20);
        host.engine.session = Some(session.clone());
        session.plan_engine_pool(isolates);
        let shared = session.shared();
        // The four-isolate case exercises the late pair after slot one
        // has already evaluated the macro on the ordinary path.
        shared.plan_project_image(isolates, &host, isolates == 4);
        shared
            .initialize_resources(&host.evaluator_options, isolates, true)
            .unwrap();
        let mut unit = crate::emitter::DeferredUnit::from_parts(
            source.into(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        assert!(!unit.project_function);
        // Inject a frontend failure after eligibility was established.
        unit.project_function = eligible;
        session
            .install(
                vec![unit],
                vec![InstalledRegistration::Root {
                    name: "example/f".into(),
                    unit: Some(0),
                    test: None,
                    once: false,
                    location: "site".into(),
                }],
                1,
            )
            .unwrap();
        (session, host)
    }

    #[test]
    fn project_source_macro_keeps_reader_and_foreign_cache_on_demand() {
        for isolates in [2, 3, 4] {
            let (session, mut host) = fixture("rt => 0", false, isolates);
            let (declarations, ids, _) = worker_tests::registered("(defn placeholder [] nil)");
            let snapshot = declarations.shared.lock().units[ids["cljs.user/placeholder"]]
                .inputs
                .take()
                .unwrap()
                .snapshot;
            let read = |host: &mut MacroHost, text: &str| {
                let source = crate::compiler_data::Source::new("macro.cljs", text);
                host.read_compiler_form(&source).unwrap().unwrap()
            };
            let form = read(&mut host, "(defmacro sample [& xs] (first xs))");
            let call = read(&mut host, "(sample 42)");
            host.register_javascript_macro("cljs.user", &form, snapshot, None)
                .unwrap();
            let fork = session.shared.project.get().unwrap();
            let env = host.environment();
            for slot in 1..isolates {
                let worker =
                    worker_view(&session.shared, PoolEngines::Persistent, &env, slot).unwrap();
                assert_eq!(worker.restored_project.get(), slot == isolates - 1);
                assert_eq!(worker.installed.get(), 0);
                worker.install(None).unwrap();
                let mut frame = worker.host.macro_analysis_frame();
                assert!(frame.engine.foreign_macros.borrow().is_empty());
                let env = crate::compiler_data::DataBuilder.map(&[]).unwrap();
                for _ in 0..2 {
                    let result = frame
                        .expand_source_javascript("cljs.user", "sample", &call, &env, None)
                        .unwrap();
                    assert!(matches!(result.data().kind(), DatumKind::Integer(42)));
                }
                assert_eq!(frame.engine.foreign_macros.borrow().len(), 1);
            }
            assert_eq!(fork.donor_hits.macros.load(Relaxed), 1);
            assert_eq!(fork.branch_hits.macros.load(Relaxed), 1);
        }
    }

    #[test]
    fn project_macro_donor_rejects_prior_effects_even_after_release() {
        let (session, host) = fixture("rt => 0", false, 2);
        session.start_dispatch_engine(&host).unwrap();
        let evaluator = session.bootstrap().unwrap().evaluator;
        assert!(evaluator.project_macro_boundary());
        let id = evaluator.evaluate_js("globalThis.marker = 1").unwrap();
        evaluator.release(id).unwrap();
        assert!(!evaluator.project_macro_boundary());
    }

    #[test]
    fn project_unused_failure_does_not_poison_attachment_or_suppress_demand_errors() {
        for eligible in [false, true] {
            let (session, host) = fixture("rt => (function() { return (; })", eligible, 2);
            session.start_dispatch_engine(&host).unwrap();
            let bootstrap = session.bootstrap().unwrap();
            let e = bootstrap.evaluator;
            let ok = e.evaluate_js("1 + 1").unwrap();
            e.release(ok).unwrap();
            assert!(!session.shared.lock().units[0].emitted);
            let check = e
                .evaluate_js(
                    r#"(() => {
                for (let i=0; i<2; ++i) {
                    try { void __lightCompilerRoots["example/f"]; }
                    catch (error) { if (error instanceof SyntaxError) continue; throw error; }
                    throw Error("expected syntax error on demand");
                }
                return null;
            })()"#,
                )
                .unwrap();
            e.release(check).unwrap();
            assert!(session.shared.lock().units[0].emitted);
        }
    }

    #[test]
    fn project_failed_worker_donor_restarts_once_and_closes_publication() {
        let (session, host) = fixture("rt => (function() { return (; })", true, 3);
        let shared = &session.shared;
        shared.lock().units[0].emitted = true;
        let env = host.environment();
        for slot in 1..=2 {
            let view = worker_view(shared, PoolEngines::Persistent, &env, slot).unwrap();
            assert!(!view.restored_project.get());
            let e = &view.host.engine.bootstrap.as_ref().unwrap().evaluator;
            let ok = e.evaluate_js("42").unwrap();
            e.release(ok).unwrap();
        }
        let state = shared.project.get().unwrap().lock();
        assert!(matches!(state.phase, Phase::Closed));
        assert_eq!(state.remaining, 0);
    }

    #[test]
    fn project_terminal_macro_donor_releases_its_promoted_lease() {
        let (session, host) = fixture("rt => 0", false, 3);
        let shared = &session.shared;
        let fork = shared.project.get().unwrap();
        // Bypass the compiler's depth gate to exercise a terminal eval fault.
        // A JS catch cannot resume this engine. No declaration was consumed.
        let factory = format!(
            "rt => (function() {{ return {}x{}; }})",
            "rt.f(".repeat(300),
            ")".repeat(300)
        );
        {
            let mut state = fork.lock();
            state.macro_bytes = factory.len();
            state.macros.push(MacroSeed {
                key: 0,
                source: String::new(),
                factory,
            });
        }
        let env = host.environment();
        let a = worker_view(shared, PoolEngines::Persistent, &env, 1).unwrap();
        assert!(matches!(fork.lock().phase, Phase::Closed));
        let b = worker_view(shared, PoolEngines::Persistent, &env, 2).unwrap();
        assert_eq!(fork.lock().remaining, 0);
        let pool = &shared.resources().unwrap().memory;
        // Both real engines can hold full grants simultaneously at 192 MiB.
        assert_eq!(pool.reserve_image(1), 0);
        for worker in [a, b] {
            assert!(!worker.restored_project.get());
            let evaluator = &worker.host.engine.bootstrap.as_ref().unwrap().evaluator;
            let value = evaluator.evaluate_js("42").unwrap();
            evaluator.release(value).unwrap();
        }
        assert_eq!(pool.reserve_image(1), 1);
        pool.return_image(1);
        assert_eq!(pool.headroom(), 0);
    }

    #[test]
    fn project_branch_observes_no_extra_slot_reads_during_initialization() {
        let (session, host) = fixture("rt => (function(x) { return x+1; })", true, 2);
        session.start_dispatch_engine(&host).unwrap();
        let worker = worker_view(
            &session.shared,
            PoolEngines::Persistent,
            &host.environment(),
            1,
        )
        .unwrap();
        assert!(worker.restored_project.get());
        worker.install(None).unwrap();
        let e = &worker.host.engine.bootstrap.as_ref().unwrap().evaluator;
        let value = e
            .evaluate_js(
                r#"(() => {
            const put = Map.prototype.set, compile = globalThis.__lightCompileUnit;
            let slot;
            Map.prototype.set = function(k, v) {
                if (k === 'example/f' && v && v.state === 'pending') slot = v;
                return put.call(this, k, v);
            };
            globalThis.__lightCompileUnit = id => {
                const source = compile(id);
                let reads = 0;
                Object.defineProperty(slot, 'unit', {get() {
                    if (++reads > 1) throw Error('extra unit read');
                    return id;
                }});
                return source;
            };
            if (__lightCompilerRoots['example/f'](41) !== 42) throw Error('wrong value');
            return null;
        })()"#,
            )
            .unwrap();
        e.release(value).unwrap();
    }
}
