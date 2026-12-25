//! The compiler's work pool: a fixed set of scoped worker threads, phase
//! queues, batched claims and work stealing, on the standard library alone
//! (docs/compiler-concurrency.md, "The scheduler").
//!
//! The pool knows nothing about the compiler. A [`Job`] says which phase
//! queue it belongs to, what it is estimated to cost in time and in bytes,
//! and its priority (the length of the dependency chain it heads, longest
//! first). The caller supplies a function that creates one slot's state on
//! the thread that owns it, such as a worker's isolate, and one that runs a
//! job against that state; it drives the build from the calling thread
//! through a [`Coordinator`]: it submits ready jobs, consumes their outcomes
//! in completion order, registers successors and alone decides when the
//! build is done. Nothing here decides output order: canonical order comes
//! from the caller's numbering.
//!
//! `slots` counts CPU work slots including the coordinator's own, so a pool
//! of N slots has N-1 worker threads. With one slot nothing is spawned:
//! [`Coordinator::next_outcome`] runs each job inline on the calling thread through
//! the same queues, claims and accounting.
//!
//! All scheduling state sits behind one mutex, held for bookkeeping only;
//! jobs, slot constructors and the destructors of dropped jobs run with it
//! released. Workers wait on one condition variable for runnable work and
//! the coordinator on another for outcomes, each around a predicate checked
//! under the mutex. There is no polling sleep.
#![forbid(unsafe_code)]

use std::{
    any::Any,
    collections::VecDeque,
    fmt,
    num::NonZeroUsize,
    panic::{self, AssertUnwindSafe},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, TryLockError, Weak,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
};

/// CPU work slots for a build (`--jobs N`): the coordinator's own counts as
/// one, so there are at most N-1 worker threads. The default is 1.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Slots(NonZeroUsize);

impl Slots {
    /// One slot: every job runs inline on the calling thread.
    pub const ONE: Slots = Slots(NonZeroUsize::MIN);

    /// `count` slots, or `None` for zero.
    pub fn new(count: usize) -> Option<Slots> {
        NonZeroUsize::new(count).map(Slots)
    }

    /// The number of slots.
    pub fn get(self) -> usize {
        self.0.get()
    }

    /// The worker threads a pool of these slots spawns.
    pub fn workers(self) -> usize {
        self.0.get() - 1
    }
}

impl Default for Slots {
    fn default() -> Slots {
        Slots::ONE
    }
}

/// What the pool needs to know about a unit of work. Running it is the
/// caller's function, so a job is plain owned data that may cross threads;
/// a VM job must own its task and carry no borrowed analyzer state.
pub trait Job: Send {
    /// The phase queue the job waits in, below [`Config::phases`].
    fn phase(&self) -> usize;

    /// Whether this job can safely run inside a waiting job's Rust stack.
    /// An analyzer that might depend on that suspended frame must opt out;
    /// ordinary worker claims can still run it.
    fn help_ready(&self) -> bool {
        true
    }

    /// Its estimated cost, in whatever unit the caller uses consistently;
    /// batch limits count it ([`Limits::batch_cost`]).
    fn cost(&self) -> u64 {
        1
    }

    /// The bytes it is estimated to hold until its outcome is consumed;
    /// admission counts them ([`Limits::admitted_bytes`]).
    fn bytes(&self) -> u64 {
        0
    }

    /// Higher runs first within its phase, ties in submission order: the
    /// design's critical-path-first, by the dependency chain the job heads.
    fn priority(&self) -> u64 {
        0
    }

    /// A stable identity for the test-only [`Perturbation`], which keys its
    /// delays, fixed assignment and log on it.
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    fn key(&self) -> u64 {
        0
    }
}

/// The scheduler's bounds. Byte estimates guide admission; they are not a
/// hard memory bound.
#[derive(Clone, Debug)]
pub struct Limits {
    /// The most jobs one claim from a shared queue, or one steal, takes.
    pub batch_jobs: usize,
    /// The most estimated cost one claim or steal takes in all, though its
    /// first job is always taken.
    pub batch_cost: u64,
    /// Jobs admitted at once: queued, running and completed but not yet
    /// consumed. The completion deque reserves room for all of them, so a
    /// worker never waits to publish. Further submissions wait unrunnable
    /// in the backlog, highest priority first, except that a phase whose
    /// backlog has waited `phase_quantum` admissions is admitted next.
    pub admitted_jobs: usize,
    /// Estimated bytes admitted at once. A job is always admitted when
    /// nothing else is, however large.
    pub admitted_bytes: u64,
    /// Consecutive jobs a worker runs in one phase before it reconsiders
    /// which ready phase to serve, choosing the one served longest ago; and
    /// the admissions a phase's backlog waits at most while others admit.
    pub phase_quantum: usize,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            batch_jobs: 4,
            batch_cost: u64::MAX,
            admitted_jobs: 4096,
            admitted_bytes: 1 << 30,
            phase_quantum: 32,
        }
    }
}

/// How a pool runs.
#[derive(Clone, Debug)]
pub struct Config {
    pub slots: Slots,
    /// The number of phase queues; every job's phase is below it.
    pub phases: usize,
    pub limits: Limits,
    /// The stack size of each worker thread, or the platform default.
    pub stack_size: Option<usize>,
    /// For each phase, how many workers may run its jobs: those whose
    /// deque index is below the count, so the first workers serve the most
    /// phases. Empty means every worker serves every phase; with one slot
    /// the coordinator runs every job. Every count is at least one.
    pub servers: Vec<usize>,
    /// Test-only perturbation: debug builds or the `scheduling-stress` feature.
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    pub perturbation: Option<Perturbation>,
}

impl Config {
    pub fn new(slots: Slots, phases: usize) -> Config {
        Config {
            slots,
            phases,
            limits: Limits::default(),
            stack_size: None,
            servers: Vec::new(),
            #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
            perturbation: None,
        }
    }
}

/// Work the coordinator registers as able to create more jobs, which keeps
/// the build from being quiescent while no job is admitted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Hold {
    /// A demand suspended until another job's outcome.
    Demand,
    /// An outcome taken but not yet published into the coordinator's state.
    Publication,
}

/// What [`Coordinator::next_outcome`] found.
#[derive(Debug, Eq, PartialEq)]
pub enum Next<O> {
    /// A finished job's outcome, in completion order.
    Outcome(O),
    /// Nothing admitted, waiting or held: the coordinator may declare the
    /// build done once its own state agrees.
    Quiescent,
    /// Nothing admitted or waiting, yet demands or publications are held:
    /// no job can produce what they wait for. That is a cycle, a missing
    /// producer or a bug, for the coordinator to diagnose.
    Stalled { demands: usize, publications: usize },
}

/// A job, or a slot's constructor, panicked. The slot is retired and the
/// build stopped.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkerPanic {
    /// The slot that panicked: 0 is the coordinator's (the inline path).
    pub slot: usize,
    pub message: String,
}

impl fmt::Display for WorkerPanic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not the slot: which one ran a job is the schedule's choice, and
        // a build's diagnostics must not depend on it.
        write!(f, "a compiler worker panicked: {}", self.message)
    }
}

impl std::error::Error for WorkerPanic {}

/// Why [`run`] did not return the coordinator's result.
#[derive(Debug)]
pub enum PoolError {
    /// A worker thread could not be started; the coordinator did not run.
    Spawn(std::io::Error),
    Panic(WorkerPanic),
}

impl fmt::Display for PoolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PoolError::Spawn(error) => write!(f, "cannot start a compiler worker: {error}"),
            PoolError::Panic(panic) => panic.fmt(f),
        }
    }
}

impl std::error::Error for PoolError {}

/// What the pool did, for `--stats` and tests.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PoolCounts {
    /// Jobs started, by any path.
    pub started: u64,
    pub urgent: u64,
    /// Jobs run by a waiting worker with independent nested slot state.
    pub helped: u64,
    /// The deepest help-while-waiting frame entered in this run.
    pub help_depth_max: usize,
    /// Jobs started from a worker's own deque.
    pub local: u64,
    /// Claims from a shared phase queue, and the jobs they took.
    pub claims: u64,
    pub claimed: u64,
    /// Steals from a peer's deque, and the jobs they took.
    pub steals: u64,
    pub stolen: u64,
    /// Times a worker changed the phase it serves.
    pub phase_switches: u64,
    /// Times a worker waited for runnable work.
    pub parks: u64,
    /// The most jobs admitted at once.
    pub peak_admitted: usize,
    /// The most jobs waiting in the backlog at once.
    pub peak_backlog: usize,
    /// Jobs dropped unstarted by [`Coordinator::cancel`].
    pub cancelled: u64,
    /// Acquisitions of the pool's lock that found it held by another
    /// slot, its contention.
    pub contended: u64,
    /// The time started jobs waited from submission to their start, in
    /// all and at most: the queues' wait.
    pub queue_wait: std::time::Duration,
    pub queue_wait_max: std::time::Duration,
}

impl PoolCounts {
    /// Add `other`'s counts, of a later run, to these: sums, and maxima
    /// for the peaks.
    pub fn absorb(&mut self, other: &PoolCounts) {
        self.started += other.started;
        self.urgent += other.urgent;
        self.helped += other.helped;
        self.help_depth_max = self.help_depth_max.max(other.help_depth_max);
        self.local += other.local;
        self.claims += other.claims;
        self.claimed += other.claimed;
        self.steals += other.steals;
        self.stolen += other.stolen;
        self.phase_switches += other.phase_switches;
        self.parks += other.parks;
        self.peak_admitted = self.peak_admitted.max(other.peak_admitted);
        self.peak_backlog = self.peak_backlog.max(other.peak_backlog);
        self.cancelled += other.cancelled;
        self.contended += other.contended;
        self.queue_wait += other.queue_wait;
        self.queue_wait_max = self.queue_wait_max.max(other.queue_wait_max);
    }
}

/// A job admitted to a queue, with what the scheduler reads of it.
struct Entry<J> {
    job: J,
    phase: usize,
    priority: u64,
    cost: u64,
    bytes: u64,
    /// Submission order, which breaks priority ties across phases.
    seq: u64,
    /// When it was submitted, for [`PoolCounts::queue_wait`].
    queued: std::time::Instant,
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    key: u64,
}

impl<J: Job> Entry<J> {
    fn new(job: J, phases: usize) -> Entry<J> {
        let phase = job.phase();
        assert!(
            phase < phases,
            "job phase {phase} is not below the pool's {phases} phases"
        );
        Entry {
            phase,
            priority: job.priority(),
            cost: job.cost(),
            bytes: job.bytes(),
            seq: 0,
            queued: std::time::Instant::now(),
            #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
            key: job.key(),
            job,
        }
    }
}

/// Insert `entry` after every entry of at least its priority.
fn insert_by_priority<J>(queue: &mut VecDeque<Entry<J>>, entry: Entry<J>) {
    let at = queue.partition_point(|queued| queued.priority >= entry.priority);
    queue.insert(at, entry);
}

/// How many entries from the front of `entries` one claim or steal takes:
/// at least one, then while the batch limits allow.
fn batch_len<'a, J: 'a>(entries: impl Iterator<Item = &'a Entry<J>>, limits: &Limits) -> usize {
    let mut count = 0;
    let mut cost = 0u64;
    for entry in entries {
        let total = cost.saturating_add(entry.cost);
        if count > 0 && (count >= limits.batch_jobs || total > limits.batch_cost) {
            break;
        }
        count += 1;
        cost = total;
    }
    count
}

/// A worker's place in the claim policy.
#[derive(Clone, Copy, Default)]
struct Cursor {
    phase: usize,
    /// Jobs run in `phase` since the worker last chose it.
    streak: usize,
    /// The peer to try stealing from first, rotated after each steal.
    victim: usize,
}

/// Everything behind the mutex.
struct State<J, O> {
    shutdown: bool,
    cancelled: bool,
    /// Work the coordinator or a waiting demand needs next, any phase.
    urgent: VecDeque<Entry<J>>,
    /// Shared ready queues by phase, highest priority first.
    ready: Vec<VecDeque<Entry<J>>>,
    /// Each worker's unstarted jobs by phase. The owner pops from the back,
    /// thieves take from the front.
    local: Vec<Vec<VecDeque<Entry<J>>>>,
    /// Runnable jobs per phase, in `ready` and every `local` deque.
    runnable: Vec<usize>,
    /// Every runnable job: `urgent` and every phase's.
    runnable_total: usize,
    /// Submitted but not admitted, by phase, highest priority first; not
    /// runnable.
    backlog: Vec<VecDeque<Entry<J>>>,
    backlog_len: usize,
    /// The admission clock when each phase's backlog last admitted a job or
    /// stopped being empty, for aging.
    admitted_at: Vec<u64>,
    admit_clock: u64,
    next_seq: u64,
    running: usize,
    /// Outcomes with the bytes their jobs were admitted with.
    completed: VecDeque<(O, u64)>,
    admitted_jobs: usize,
    admitted_bytes: u64,
    demands: usize,
    publications: usize,
    /// Workers waiting for runnable work.
    parked: usize,
    cursors: Vec<Cursor>,
    /// How many workers serve each phase ([`Config::servers`]).
    servers: Vec<usize>,
    /// Whether some phase is not served by every worker.
    restricted: bool,
    /// The claim clock when each phase last started a job, for aging.
    served: Vec<u64>,
    clock: u64,
    panic: Option<WorkerPanic>,
    counts: PoolCounts,
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    perturbed: Option<perturb::Perturbed>,
}

/// What one claim found.
struct Claim<J> {
    entry: Entry<J>,
    /// Unstarted jobs the claim left in the claimer's deque, which parked
    /// peers may steal.
    left: usize,
}

impl<J: Job, O> State<J, O> {
    fn new(config: &Config, deques: usize) -> State<J, O> {
        let phases = config.phases;
        assert!(phases > 0, "a pool needs at least one phase");
        let servers = servers(config, deques);
        State {
            shutdown: false,
            cancelled: false,
            urgent: VecDeque::new(),
            ready: (0..phases).map(|_| VecDeque::new()).collect(),
            local: (0..deques)
                .map(|_| (0..phases).map(|_| VecDeque::new()).collect())
                .collect(),
            runnable: vec![0; phases],
            runnable_total: 0,
            backlog: (0..phases).map(|_| VecDeque::new()).collect(),
            backlog_len: 0,
            admitted_at: vec![0; phases],
            admit_clock: 0,
            next_seq: 0,
            running: 0,
            completed: VecDeque::with_capacity(limits(config).admitted_jobs.max(1)),
            admitted_jobs: 0,
            admitted_bytes: 0,
            demands: 0,
            publications: 0,
            parked: 0,
            cursors: vec![Cursor::default(); deques],
            restricted: servers.iter().any(|&count| count < deques),
            servers,
            served: vec![0; phases],
            clock: 0,
            panic: None,
            counts: PoolCounts::default(),
            #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
            perturbed: config.perturbation.clone().map(perturb::Perturbed::new),
        }
    }

    fn phases(&self) -> usize {
        self.ready.len()
    }

    /// Whether `entry` fits the admission bounds now.
    fn has_room(&self, limits: &Limits, bytes: u64) -> bool {
        self.admitted_jobs == 0
            || (self.admitted_jobs < limits.admitted_jobs
                && self.admitted_bytes.saturating_add(bytes) <= limits.admitted_bytes)
    }

    fn count_admission(&mut self, bytes: u64) {
        self.admitted_jobs += 1;
        self.admitted_bytes += bytes;
        self.counts.peak_admitted = self.counts.peak_admitted.max(self.admitted_jobs);
    }

    /// The phase whose backlog admits next: the one waiting longest once it
    /// has waited `phase_quantum` admissions, else the one whose front has
    /// the highest priority, ties in submission order.
    fn backlog_phase(&self, limits: &Limits) -> Option<usize> {
        let waiting = (0..self.phases()).filter(|&phase| !self.backlog[phase].is_empty());
        let aged = waiting
            .clone()
            .filter(|&phase| {
                self.admit_clock - self.admitted_at[phase] >= limits.phase_quantum.max(1) as u64
            })
            .min_by_key(|&phase| self.admitted_at[phase]);
        aged.or_else(|| {
            waiting.min_by_key(|&phase| {
                let front = &self.backlog[phase][0];
                (std::cmp::Reverse(front.priority), front.seq)
            })
        })
    }

    /// Admit backlog jobs in [`State::backlog_phase`] order while they fit;
    /// return how many became runnable.
    fn admit(&mut self, limits: &Limits) -> usize {
        let mut admitted = 0;
        while let Some(phase) = self.backlog_phase(limits) {
            let bytes = self.backlog[phase][0].bytes;
            if self.cancelled || !self.has_room(limits, bytes) {
                break;
            }
            let entry = self.backlog[phase].pop_front().expect("front exists");
            self.backlog_len -= 1;
            self.admit_clock += 1;
            self.admitted_at[phase] = self.admit_clock;
            self.count_admission(entry.bytes);
            self.runnable[entry.phase] += 1;
            self.runnable_total += 1;
            let phase = entry.phase;
            insert_by_priority(&mut self.ready[phase], entry);
            admitted += 1;
        }
        admitted
    }

    /// Queue `entry` for admission and admit what fits.
    fn submit(&mut self, limits: &Limits, mut entry: Entry<J>) -> usize {
        entry.seq = self.next_seq;
        self.next_seq += 1;
        let phase = entry.phase;
        if self.backlog[phase].is_empty() {
            // Its wait starts now.
            self.admitted_at[phase] = self.admit_clock;
        }
        insert_by_priority(&mut self.backlog[phase], entry);
        self.backlog_len += 1;
        self.counts.peak_backlog = self.counts.peak_backlog.max(self.backlog_len);
        self.admit(limits)
    }

    /// Mark `entry` started.
    fn start(&mut self, entry: Entry<J>) -> Entry<J> {
        crate::wait_timeline::instant(
            crate::wait_timeline::Kind::Queue,
            self.runnable_total as u64,
            self.backlog_len as u64,
        );
        self.running += 1;
        self.clock += 1;
        self.served[entry.phase] = self.clock;
        self.counts.started += 1;
        let waited = entry.queued.elapsed();
        self.counts.queue_wait += waited;
        self.counts.queue_wait_max = self.counts.queue_wait_max.max(waited);
        entry
    }

    /// Whether worker `w` may run jobs of `phase`.
    fn serves(&self, w: usize, phase: usize) -> bool {
        w < self.servers[phase]
    }

    /// Whether worker `w` may run some runnable job.
    fn has_runnable(&self, w: usize) -> bool {
        if !self.restricted {
            return self.runnable_total > 0;
        }
        (0..self.phases()).any(|phase| self.runnable[phase] > 0 && self.serves(w, phase))
            || self.urgent.iter().any(|entry| self.serves(w, entry.phase))
    }

    /// The oldest urgent job worker `w` may run.
    fn take_urgent(&mut self, w: usize) -> Option<Entry<J>> {
        let at = if self.restricted {
            self.urgent
                .iter()
                .position(|entry| self.serves(w, entry.phase))?
        } else if self.urgent.is_empty() {
            return None;
        } else {
            0
        };
        let entry = self.urgent.remove(at).expect("a listed job");
        self.runnable_total -= 1;
        self.counts.urgent += 1;
        Some(entry)
    }

    fn take_runnable(&mut self, phase: usize) {
        self.runnable[phase] -= 1;
        self.runnable_total -= 1;
    }

    /// The phase worker `w` serves next, which has runnable work it may
    /// run: its current one until the quantum is spent, then the runnable
    /// phase served longest ago, ties going to the phases after the current
    /// one. When some phase has fewer servers, a worker serves the runnable
    /// phase with the fewest servers it is one of first, since the other
    /// workers cannot take that work from it.
    fn choose_phase(&mut self, w: usize, limits: &Limits) -> usize {
        let phases = self.phases();
        let cursor = self.cursors[w];
        let open = |state: &Self, phase: usize| state.runnable[phase] > 0 && state.serves(w, phase);
        if self.restricted {
            let phase = (0..phases)
                .filter(|&phase| open(self, phase))
                .min_by_key(|&phase| (self.servers[phase], self.served[phase]))
                .expect("a runnable phase this worker serves exists");
            if phase != cursor.phase {
                self.counts.phase_switches += 1;
            }
            self.cursors[w].phase = phase;
            return phase;
        }
        if open(self, cursor.phase) && cursor.streak < limits.phase_quantum.max(1) {
            self.cursors[w].streak += 1;
            return cursor.phase;
        }
        let mut best: Option<usize> = None;
        for step in 1..=phases {
            let phase = (cursor.phase + step) % phases;
            if open(self, phase) && best.is_none_or(|b| self.served[phase] < self.served[b]) {
                best = Some(phase);
            }
        }
        let phase = best.expect("a runnable phase exists");
        if phase != cursor.phase {
            self.counts.phase_switches += 1;
        }
        self.cursors[w].phase = phase;
        self.cursors[w].streak = 1;
        phase
    }

    /// The next job for worker `w`, in the design's order: cancellation,
    /// urgent work, the local deque, a batch from the phase's shared queue,
    /// a steal from a peer, then another ready phase. `None` means nothing
    /// is runnable anywhere, or the build is cancelled or shutting down.
    fn claim(&mut self, w: usize, limits: &Limits) -> Option<Claim<J>> {
        if self.shutdown || self.cancelled {
            return None;
        }
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        if self.perturbed.is_some() {
            return self.claim_perturbed(w, limits);
        }
        if let Some(entry) = self.take_urgent(w) {
            return Some(Claim {
                entry: self.start(entry),
                left: 0,
            });
        }
        if !self.has_runnable(w) {
            return None;
        }
        let phase = self.choose_phase(w, limits);
        if let Some(entry) = self.local[w][phase].pop_back() {
            self.take_runnable(phase);
            self.counts.local += 1;
            return Some(Claim {
                entry: self.start(entry),
                left: 0,
            });
        }
        let (taken, stolen) = if !self.ready[phase].is_empty() {
            self.counts.claims += 1;
            (self.claim_batch(w, phase, limits), false)
        } else {
            self.counts.steals += 1;
            (self.steal(w, phase, limits), true)
        };
        if stolen {
            self.counts.stolen += taken as u64;
        } else {
            self.counts.claimed += taken as u64;
        }
        let entry = self.local[w][phase]
            .pop_back()
            .expect("a claim leaves at least one job");
        self.take_runnable(phase);
        Some(Claim {
            entry: self.start(entry),
            left: taken - 1,
        })
    }

    /// Helping cannot retain an analyzer frame whose dependency may be the
    /// caller suspended below it. Leave those jobs runnable for ordinary claims.
    fn claim_help(&mut self, w: usize, limits: &Limits) -> Option<Claim<J>> {
        if self.shutdown || self.cancelled {
            return None;
        }
        let blocked = self
            .urgent
            .iter()
            .chain(self.ready.iter().flatten())
            .chain(self.local.iter().flatten().flatten())
            .any(|entry| !entry.job.help_ready());
        if !blocked {
            return self.claim(w, limits);
        }
        let eligible = |entry: &Entry<J>| entry.job.help_ready() && self.serves(w, entry.phase);
        let entry = if let Some(at) = self.urgent.iter().position(eligible) {
            self.runnable_total -= 1;
            self.counts.urgent += 1;
            self.urgent.remove(at).unwrap()
        } else {
            let eligible = |entry: &Entry<J>| {
                if !eligible(entry) {
                    return false;
                }
                #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
                if let Some(p) = &self.perturbed
                    && p.config.fixed
                    && p.config.owner(entry.key, self.servers[entry.phase]) != w
                {
                    return false;
                }
                true
            };
            let mut selected = None;
            for phase in 0..self.phases() {
                if let Some(at) = self.local[w][phase].iter().rposition(&eligible) {
                    selected = Some((Some(w), phase, at));
                } else if let Some(at) = self.ready[phase].iter().position(&eligible) {
                    selected = Some((None, phase, at));
                } else {
                    for (peer, queues) in self.local.iter().enumerate() {
                        if let Some(at) = queues[phase].iter().position(&eligible) {
                            selected = Some((Some(peer), phase, at));
                            break;
                        }
                    }
                }
                if selected.is_some() {
                    break;
                }
            }
            let (owner, phase, at) = selected?;
            self.take_runnable(phase);
            match owner {
                Some(owner) => {
                    if owner == w {
                        self.counts.local += 1;
                    } else {
                        self.counts.steals += 1;
                        self.counts.stolen += 1;
                    }
                    self.local[owner][phase].remove(at).unwrap()
                }
                None => {
                    self.counts.claims += 1;
                    self.counts.claimed += 1;
                    self.ready[phase].remove(at).unwrap()
                }
            }
        };
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        if self.perturbed.is_some() {
            return Some(self.start_logged(w, entry, 0));
        }
        Some(Claim {
            entry: self.start(entry),
            left: 0,
        })
    }

    /// Move a bounded batch from the front of `phase`'s shared queue into
    /// worker `w`'s empty deque, the first job at the back where the owner
    /// pops it, so thieves take from the far end. Return the batch size.
    fn claim_batch(&mut self, w: usize, phase: usize, limits: &Limits) -> usize {
        let count = batch_len(self.ready[phase].iter(), limits);
        let batch: Vec<_> = self.ready[phase].drain(..count).collect();
        let local = &mut self.local[w][phase];
        for entry in batch.into_iter().rev() {
            local.push_back(entry);
        }
        count
    }

    /// Move about half of a peer's unstarted `phase` jobs, from the front of
    /// its deque and capped by the batch limits, onto the back of worker
    /// `w`'s, rotating the victim. Return how many moved.
    fn steal(&mut self, w: usize, phase: usize, limits: &Limits) -> usize {
        let peers = self.local.len();
        let start = self.cursors[w].victim;
        let victim = (0..peers)
            .map(|step| (start + step) % peers)
            .find(|&v| v != w && !self.local[v][phase].is_empty())
            .expect("runnable work in a phase with an empty shared queue is in a peer's deque");
        self.cursors[w].victim = (victim + 1) % peers;
        let available = self.local[victim][phase].len();
        let half = available.div_ceil(2);
        let count = batch_len(self.local[victim][phase].iter().take(half), limits);
        let taken: Vec<_> = self.local[victim][phase].drain(..count).collect();
        self.local[w][phase].extend(taken);
        count
    }

    /// Return a retired worker's unstarted jobs to the shared queues.
    fn retire(&mut self, w: usize) {
        for phase in 0..self.phases() {
            let jobs: Vec<_> = self.local[w][phase].drain(..).collect();
            for entry in jobs {
                insert_by_priority(&mut self.ready[phase], entry);
            }
        }
    }

    /// Take every unstarted job out of the queues and the backlog, for the
    /// caller to drop with the mutex released.
    fn drain_unstarted(&mut self) -> Vec<J> {
        let mut admitted: Vec<Entry<J>> = self.urgent.drain(..).collect();
        for queue in &mut self.ready {
            admitted.extend(queue.drain(..));
        }
        for queue in self.local.iter_mut().flatten() {
            admitted.extend(queue.drain(..));
        }
        self.admitted_jobs -= admitted.len();
        self.admitted_bytes -= admitted.iter().map(|entry| entry.bytes).sum::<u64>();
        let mut dropped: Vec<J> = admitted.into_iter().map(|entry| entry.job).collect();
        for queue in &mut self.backlog {
            dropped.extend(queue.drain(..).map(|entry| entry.job));
        }
        self.backlog_len = 0;
        self.runnable.iter_mut().for_each(|count| *count = 0);
        self.runnable_total = 0;
        self.counts.cancelled += dropped.len() as u64;
        dropped
    }

    /// The coordinator's view once no outcome is waiting.
    fn quiescence(&self) -> Option<Next<O>> {
        if self.admitted_jobs > 0 || self.backlog_len > 0 {
            return None;
        }
        Some(if self.demands == 0 && self.publications == 0 {
            Next::Quiescent
        } else {
            Next::Stalled {
                demands: self.demands,
                publications: self.publications,
            }
        })
    }

    /// Take the oldest outcome, freeing its admission.
    fn consume(&mut self, limits: &Limits) -> Option<(O, usize)> {
        let (outcome, bytes) = self.completed.pop_front()?;
        self.admitted_jobs -= 1;
        self.admitted_bytes -= bytes;
        Some((outcome, self.admit(limits)))
    }
}

/// The state every slot shares.
struct Shared<J, O> {
    owner: Weak<Shared<J, O>>,
    state: Mutex<State<J, O>>,
    /// Workers waiting for runnable work.
    work: Condvar,
    /// The coordinator waiting for an outcome.
    outcomes: Condvar,
    /// Mirrors `State::cancelled` for running jobs to poll.
    cancelled: AtomicBool,
    /// [`PoolCounts::contended`], kept outside the lock it counts.
    contended: AtomicU64,
    limits: Limits,
    phases: usize,
    /// [`State::restricted`], read without the lock.
    restricted: bool,
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    perturbation: Option<Perturbation>,
}

impl<J: Job, O> Shared<J, O> {
    fn submit_batch(&self, jobs: impl IntoIterator<Item = J>) {
        let entries: Vec<_> = jobs
            .into_iter()
            .map(|job| Entry::new(job, self.phases))
            .collect();
        if entries.is_empty() {
            return;
        }
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        if let Some(p) = &self.perturbation
            && let Some(first) = entries.first()
        {
            p.pause(first.key, usize::MAX, perturb::Boundary::Submit);
        }
        let mut state = self.lock();
        if state.cancelled || state.shutdown {
            state.counts.cancelled += entries.len() as u64;
            drop(state);
            return;
        }
        let mut admitted = 0;
        let mut any_restricted = false;
        let deques = state.local.len();
        for entry in entries {
            let phase = entry.phase;
            let added = state.submit(&self.limits, entry);
            if added > 0 && state.servers[phase] < deques {
                any_restricted = true;
            }
            admitted += added;
        }
        let parked = state.parked;
        crate::wait_timeline::instant(
            crate::wait_timeline::Kind::Queue,
            state.runnable_total as u64,
            state.backlog_len as u64,
        );
        drop(state);
        self.wake_filtered(admitted, parked, any_restricted);
    }

    fn submit_urgent(&self, job: J) {
        let entry = Entry::new(job, self.phases);
        let mut state = self.lock();
        if state.cancelled || state.shutdown {
            state.counts.cancelled += 1;
            return;
        }
        state.count_admission(entry.bytes);
        state.urgent.push_back(entry);
        state.runnable_total += 1;
        let room = state.admitted_jobs.saturating_sub(state.completed.len());
        state.completed.reserve(room);
        drop(state);
        self.wake(1);
    }

    fn lock(&self) -> MutexGuard<'_, State<J, O>> {
        // A panic under the lock is a scheduler bug; shutdown still needs
        // the state, so poisoning is not a second failure.
        match self.state.try_lock() {
            Ok(state) => state,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => {
                self.contended.fetch_add(1, Ordering::Relaxed);
                self.state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
            }
        }
    }

    /// Wake workers for `count` newly runnable jobs: skip when none are
    /// parked, wake only `min(count, parked)` via `notify_one` when every
    /// admitted job is in an unrestricted phase, and `notify_all` when a
    /// restricted phase needs a specific subset of workers.
    fn wake(&self, count: usize) {
        self.wake_filtered(count, usize::MAX, self.restricted);
    }

    fn wake_filtered(&self, count: usize, parked: usize, any_restricted: bool) {
        if count == 0 || parked == 0 {
            return;
        }
        // Under a fixed assignment only the job's owner may run it.
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        if self.perturbation.as_ref().is_some_and(|p| p.fixed) {
            self.work.notify_all();
            return;
        }
        if any_restricted || count >= parked {
            self.work.notify_all();
        } else {
            for _ in 0..count {
                self.work.notify_one();
            }
        }
    }

    /// Set shutdown and wake both wait sets, on every exit path.
    fn shut_down(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
        self.lock().shutdown = true;
        self.work.notify_all();
        self.outcomes.notify_all();
    }
}

/// Sets shutdown when the coordinator's scope ends, however it ends.
struct ShutdownGuard<'a, J: Job, O>(&'a Shared<J, O>);

impl<J: Job, O> Drop for ShutdownGuard<'_, J, O> {
    fn drop(&mut self) {
        self.0.shut_down();
    }
}

/// What a running job sees of the pool.
pub struct Worker<'a, J: Job, O> {
    shared: &'a Shared<J, O>,
    /// This slot's deque index.
    index: usize,
    slot: usize,
    depth: usize,
}

/// Whether a waiting worker ran another job. Reaching the nesting bound is
/// distinct from an empty queue: the caller must unwind or diagnose its demand,
/// rather than wait for work that only this slot can run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Help {
    Ran,
    Idle,
    DepthLimit,
}

/// A thread-local handle for a suspended analyzer's callback. It owns only
/// scheduler bookkeeping, never the active slot state or an execution closure.
/// A retained handle becomes idle when the pool shuts down.
pub struct HelpHandle<J: Job, O> {
    shared: Arc<Shared<J, O>>,
    index: usize,
    slot: usize,
    depth: usize,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
/// A handle any thread may use to queue urgent jobs on a running pool, such
/// as the continuation of a task another thread's completion woke. A job
/// queued once the pool shut down is dropped.
pub struct Submitter<J: Job, O>(Arc<Shared<J, O>>);
impl<J: Job, O> Clone for Submitter<J, O> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}
impl<J: Job, O> Submitter<J, O> {
    /// Widen an existing restricted phase without moving jobs or changing
    /// their order. The pool stays mixed, including for wake filtering.
    #[cfg(light_bbp)]
    pub(crate) fn widen_phases(&self, phases: &[usize], count: usize) {
        let mut state = self.0.lock();
        assert!(count < state.local.len());
        for &phase in phases {
            assert!(state.servers[phase] <= count);
            state.servers[phase] = count;
        }
        drop(state);
        // Existing runnable work may have been waiting for its only server.
        self.0.work.notify_all();
    }

    pub fn push_urgent(&self, job: J) {
        self.0.submit_urgent(job);
    }

    pub fn submit_batch(&self, jobs: impl IntoIterator<Item = J>) {
        self.0.submit_batch(jobs);
    }

    pub fn cancel(&self) {
        self.0.cancelled.store(true, Ordering::Relaxed);
        let mut state = self.0.lock();
        state.cancelled = true;
        let dropped = state.drain_unstarted();
        drop(state);
        self.0.outcomes.notify_all();
        drop(dropped);
    }
}
impl<J: Job, O> HelpHandle<J, O> {
    pub fn cancelled(&self) -> bool {
        self.shared.cancelled.load(Ordering::Relaxed)
    }
    pub fn push_urgent(&self, job: J) {
        self.shared.submit_urgent(job);
    }
    pub fn submitter(&self) -> Submitter<J, O> {
        Submitter(self.shared.clone())
    }
    pub fn help<W>(
        &self,
        make: impl Fn(usize) -> W + Sync,
        execute: impl Fn(&mut W, J, &Worker<'_, J, O>) -> O + Sync,
    ) -> Result<Help, WorkerPanic> {
        Worker {
            shared: &self.shared,
            index: self.index,
            slot: self.slot,
            depth: self.depth,
        }
        .help(make, execute)
    }
}

impl<J: Job, O> Worker<'_, J, O> {
    pub fn help_handle(&self) -> HelpHandle<J, O> {
        HelpHandle {
            shared: self.shared.owner.upgrade().expect("a running pool"),
            index: self.index,
            slot: self.slot,
            depth: self.depth,
            _thread: std::marker::PhantomData,
        }
    }
    /// A hard bound on retained Rust analyzer frames during nested helping.
    pub const MAX_HELP_DEPTH: usize = 16;

    pub fn help_depth(&self) -> usize {
        self.depth
    }

    /// Admit a demanded producer immediately, even when its consumers hold
    /// all normal admission capacity. Publication remains a queued outcome.
    pub fn push_urgent(&self, job: J) {
        self.shared.submit_urgent(job);
    }

    /// Run one ready job while the current job waits. The caller supplies
    /// fresh nested state, never its actively borrowed analyzer/evaluator.
    /// No pool lock is held while making, executing or dropping that state.
    /// Outcomes and panics use the ordinary publication path.
    pub fn help<W>(
        &self,
        make: impl Fn(usize) -> W + Sync,
        execute: impl Fn(&mut W, J, &Worker<'_, J, O>) -> O + Sync,
    ) -> Result<Help, WorkerPanic> {
        if self.depth >= Self::MAX_HELP_DEPTH {
            return Ok(Help::DepthLimit);
        }
        let mut state = self.shared.lock();
        if let Some(panic) = &state.panic {
            return Err(panic.clone());
        }
        let Some(Claim { entry, left }) = state.claim_help(self.index, &self.shared.limits) else {
            crate::wait_timeline::instant(
                crate::wait_timeline::Kind::HelpIdle,
                state.runnable_total as u64,
                state.backlog_len as u64,
            );
            return Ok(Help::Idle);
        };
        let worker = Worker {
            shared: self.shared,
            index: self.index,
            slot: self.slot,
            depth: self.depth + 1,
        };
        state.counts.helped += 1;
        state.counts.help_depth_max = state.counts.help_depth_max.max(worker.depth);
        let wake = left.min(state.parked);
        drop(state);
        self.shared.wake(wake);
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        if let Some(p) = &self.shared.perturbation {
            p.pause(entry.key, self.index, perturb::Boundary::Start);
        }
        let mut nested = None;
        let result = execute_caught(&worker, &mut nested, &make, &execute, entry.job);
        drop(nested);
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        if let Some(p) = &self.shared.perturbation {
            p.pause(entry.key, self.index, perturb::Boundary::Finish);
        }
        let failure = result.as_ref().err().cloned();
        let mut state = self.shared.lock();
        publish(self.shared, &mut state, self.index, entry.bytes, result);
        match failure {
            Some(panic) => Err(panic),
            None => Ok(Help::Ran),
        }
    }
    /// The slot running the job: 0 is the coordinator's, on the inline
    /// path; workers are 1 to N-1.
    pub fn slot(&self) -> usize {
        self.slot
    }

    /// Whether the build is cancelled or stopping (a panic, or the end of
    /// the coordinator's closure), for a long job to stop early; it is
    /// checked again before every claim.
    pub fn cancelled(&self) -> bool {
        self.shared.cancelled.load(Ordering::Relaxed)
    }

    /// Queue a job whose readiness is already known on this worker's own
    /// deque, under the same admission as a submission, where this worker
    /// runs it next unless a peer steals it. When admission is full it goes
    /// to the backlog instead. Anything that touches ordered state belongs
    /// in an outcome for the coordinator, not here.
    pub fn push_local(&self, job: J) {
        let entry = Entry::new(job, self.shared.phases);
        let mut state = self.shared.lock();
        if state.cancelled {
            state.counts.cancelled += 1;
            drop(state);
            return;
        }
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        let assigned = state.assigns();
        #[cfg(not(any(debug_assertions, feature = "scheduling-stress")))]
        let assigned = false;
        if !assigned && state.backlog_len == 0 && state.has_room(&self.shared.limits, entry.bytes) {
            state.count_admission(entry.bytes);
            state.runnable[entry.phase] += 1;
            state.runnable_total += 1;
            let phase = entry.phase;
            state.local[self.index][phase].push_back(entry);
            let parked = state.parked;
            drop(state);
            if parked > 0 {
                self.shared.wake(1);
            }
        } else {
            let admitted = state.submit(&self.shared.limits, entry);
            drop(state);
            self.shared.wake(admitted);
        }
    }
}

type MakeSlot<'a, W> = &'a (dyn Fn(usize) -> W + Sync);
type Execute<'a, J, O, W> = &'a (dyn Fn(&mut W, J, &Worker<'_, J, O>) -> O + Sync);

/// Run one job with panics caught at the job boundary, creating the slot's
/// state on first use.
fn execute_caught<J: Job, O, W>(
    worker: &Worker<'_, J, O>,
    slot_state: &mut Option<W>,
    make: MakeSlot<'_, W>,
    execute: Execute<'_, J, O, W>,
    job: J,
) -> Result<O, WorkerPanic> {
    panic::catch_unwind(AssertUnwindSafe(|| {
        let state = slot_state.get_or_insert_with(|| make(worker.slot));
        execute(state, job, worker)
    }))
    .map_err(|payload| WorkerPanic {
        slot: worker.slot,
        message: panic_message(payload.as_ref()),
    })
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_owned()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "a non-string panic payload".to_owned()
    }
}

/// Publish a finished job's result: its outcome, or its panic, which
/// retires the slot and stops the build.
fn publish<J: Job, O>(
    shared: &Shared<J, O>,
    state: &mut State<J, O>,
    index: usize,
    bytes: u64,
    result: Result<O, WorkerPanic>,
) -> bool {
    state.running -= 1;
    match result {
        Ok(outcome) => {
            debug_assert!(state.completed.len() < state.completed.capacity());
            state.completed.push_back((outcome, bytes));
            shared.outcomes.notify_one();
            true
        }
        Err(panic) => {
            state.retire(index);
            state.panic.get_or_insert(panic);
            state.shutdown = true;
            // Running jobs that poll for cancellation stop too, so the
            // scope can join them.
            shared.cancelled.store(true, Ordering::Relaxed);
            shared.work.notify_all();
            shared.outcomes.notify_all();
            false
        }
    }
}

/// A worker thread's loop: claim, run with the mutex released, publish;
/// park only when nothing is runnable anywhere.
fn work<J: Job, O, W>(
    shared: &Shared<J, O>,
    index: usize,
    make: MakeSlot<'_, W>,
    execute: Execute<'_, J, O, W>,
) {
    let worker = Worker {
        shared,
        index,
        slot: index + 1,
        depth: 0,
    };
    let mut slot_state = None;
    let mut state = shared.lock();
    loop {
        if state.shutdown {
            break;
        }
        let Some(Claim { entry, left }) = state.claim(index, &shared.limits) else {
            state.parked += 1;
            state.counts.parks += 1;
            let idle = crate::wait_timeline::begin(
                crate::wait_timeline::Kind::Idle,
                state.runnable_total as u64,
                state.backlog_len as u64,
            );
            state = shared
                .work
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            drop(idle);
            state.parked -= 1;
            continue;
        };
        let wake = left.min(state.parked);
        drop(state);
        if shared.restricted {
            shared.wake(wake);
        } else {
            for _ in 0..wake {
                shared.work.notify_one();
            }
        }
        let bytes = entry.bytes;
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        let key = entry.key;
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        if let Some(p) = &shared.perturbation {
            p.pause(key, index, perturb::Boundary::Start);
        }
        let result = execute_caught(&worker, &mut slot_state, make, execute, entry.job);
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        if let Some(p) = &shared.perturbation {
            p.pause(key, index, perturb::Boundary::Finish);
        }
        let failed = result.is_err();
        if failed {
            // The slot's scratch state is discarded with its panic.
            drop(slot_state.take());
        }
        state = shared.lock();
        if !publish(shared, &mut state, index, bytes, result) {
            break;
        }
    }
    drop(state);
    drop(slot_state);
}

/// The calling thread's handle on the pool: it submits ready jobs, consumes
/// outcomes and decides when the build is done.
pub struct Coordinator<'a, J: Job, O, W> {
    shared: &'a Shared<J, O>,
    slots: Slots,
    /// The coordinator's own slot state on the inline path.
    inline: Option<Inline<'a, J, O, W>>,
}

struct Inline<'a, J: Job, O, W> {
    make: MakeSlot<'a, W>,
    execute: Execute<'a, J, O, W>,
    state: Option<W>,
}

impl<J: Job, O, W> Coordinator<'_, J, O, W> {
    /// A thread-safe handle to submit batches or urgent jobs directly to this pool.
    pub fn submitter(&self) -> Submitter<J, O> {
        Submitter(self.shared.owner.upgrade().expect("running scheduler"))
    }

    /// The pool's slots, the coordinator's included.
    pub fn slots(&self) -> Slots {
        self.slots
    }

    /// Admit `job` when it fits the bounds, else hold it in the backlog;
    /// one newly runnable job wakes one worker.
    pub fn submit(&mut self, job: J) {
        let entry = Entry::new(job, self.shared.phases);
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        if let Some(p) = &self.shared.perturbation {
            p.pause(entry.key, usize::MAX, perturb::Boundary::Submit);
        }
        let mut state = self.shared.lock();
        if state.cancelled {
            state.counts.cancelled += 1;
            return;
        }
        let admitted = state.submit(&self.shared.limits, entry);
        let parked = state.parked;
        let any_restricted = self.shared.restricted
            && state
                .servers
                .iter()
                .enumerate()
                .any(|(p, &s)| s < state.local.len() && state.runnable[p] > 0);
        drop(state);
        self.shared.wake_filtered(admitted, parked, any_restricted);
    }

    /// Submit several jobs under one lock; wakes only as many workers as needed.
    pub fn submit_batch(&mut self, jobs: impl IntoIterator<Item = J>) {
        let entries: Vec<_> = jobs
            .into_iter()
            .map(|job| Entry::new(job, self.shared.phases))
            .collect();
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        if let Some(p) = &self.shared.perturbation
            && let Some(first) = entries.first()
        {
            p.pause(first.key, usize::MAX, perturb::Boundary::Submit);
        }
        let mut state = self.shared.lock();
        if state.cancelled {
            state.counts.cancelled += entries.len() as u64;
            drop(state);
            return;
        }
        let mut admitted = 0;
        let mut any_restricted = false;
        let deques = state.local.len();
        for entry in entries {
            let phase = entry.phase;
            let added = state.submit(&self.shared.limits, entry);
            if added > 0 && state.servers[phase] < deques {
                any_restricted = true;
            }
            admitted += added;
        }
        let parked = state.parked;
        crate::wait_timeline::instant(
            crate::wait_timeline::Kind::Queue,
            state.runnable_total as u64,
            state.backlog_len as u64,
        );
        drop(state);
        self.shared.wake_filtered(admitted, parked, any_restricted);
    }

    /// Run `job` before any queued work, as soon as a slot frees: work the
    /// coordinator or a waiting demand needs now. It is admitted at once,
    /// whatever the bounds, since what waits for it may hold the room.
    pub fn submit_urgent(&mut self, job: J) {
        self.shared.submit_urgent(job);
    }

    /// Register work that may create more jobs although none is admitted.
    pub fn hold(&mut self, hold: Hold) {
        let mut state = self.shared.lock();
        match hold {
            Hold::Demand => state.demands += 1,
            Hold::Publication => state.publications += 1,
        }
    }

    /// Release what [`Coordinator::hold`] registered.
    pub fn release(&mut self, hold: Hold) {
        let mut state = self.shared.lock();
        let count = match hold {
            Hold::Demand => &mut state.demands,
            Hold::Publication => &mut state.publications,
        };
        *count = count
            .checked_sub(1)
            .unwrap_or_else(|| panic!("released a {hold:?} that was not held"));
    }

    /// Stop starting jobs: drop every unstarted one and refuse new ones.
    /// Running jobs finish, and [`Coordinator::next_outcome`] still returns their
    /// outcomes; [`Worker::cancelled`] lets a long one stop early.
    pub fn cancel(&mut self) {
        self.shared.cancelled.store(true, Ordering::Relaxed);
        let mut state = self.shared.lock();
        state.cancelled = true;
        let dropped = state.drain_unstarted();
        drop(state);
        self.shared.outcomes.notify_all();
        drop(dropped);
    }

    /// What the pool has done so far.
    pub fn counts(&self) -> PoolCounts {
        let mut counts = self.shared.lock().counts;
        counts.contended = self.shared.contended.load(Ordering::Relaxed);
        counts
    }

    /// Jobs submitted but not yet admitted, which a caller producing work
    /// faster than it runs can use to hold back.
    pub fn backlogged(&self) -> usize {
        self.shared.lock().backlog_len
    }

    /// Workers waiting for runnable work now.
    pub fn parked_workers(&self) -> usize {
        self.shared.lock().parked
    }

    /// The next outcome, in completion order, waiting for one while jobs
    /// are admitted. Register an outcome's successors (submissions and
    /// holds) before calling again: only then does [`Next::Quiescent`] mean
    /// that no work remains. On the inline path this runs the next job on
    /// the calling thread. A panic stops the build; every later call
    /// returns it again.
    pub fn next_outcome(&mut self) -> Result<Next<O>, WorkerPanic> {
        if self.inline.is_some() {
            return self.next_inline();
        }
        let shared = self.shared;
        let mut state = shared.lock();
        loop {
            if let Some(panic) = &state.panic {
                return Err(panic.clone());
            }
            if let Some((outcome, admitted)) = state.consume(&shared.limits) {
                drop(state);
                shared.wake(admitted);
                return Ok(Next::Outcome(outcome));
            }
            if let Some(next) = state.quiescence() {
                return Ok(next);
            }
            assert!(
                state.running > 0 || state.runnable_total > 0,
                "scheduler bug: {} admitted jobs are neither runnable, running nor completed",
                state.admitted_jobs
            );
            state = shared
                .outcomes
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    /// [`Coordinator::next_outcome`] with one slot: claim and run on this thread.
    fn next_inline(&mut self) -> Result<Next<O>, WorkerPanic> {
        let shared = self.shared;
        loop {
            let mut state = shared.lock();
            if let Some(panic) = &state.panic {
                return Err(panic.clone());
            }
            if let Some((outcome, _)) = state.consume(&shared.limits) {
                return Ok(Next::Outcome(outcome));
            }
            if let Some(next) = state.quiescence() {
                return Ok(next);
            }
            let Claim { entry, .. } = state
                .claim(0, &shared.limits)
                .expect("admitted work with nothing running inline is runnable");
            drop(state);
            let inline = self.inline.as_mut().expect("the inline path");
            let worker = Worker {
                shared,
                index: 0,
                slot: 0,
                depth: 0,
            };
            let bytes = entry.bytes;
            let result = execute_caught(
                &worker,
                &mut inline.state,
                inline.make,
                inline.execute,
                entry.job,
            );
            if result.is_err() {
                drop(inline.state.take());
            }
            let mut state = shared.lock();
            publish(shared, &mut state, 0, bytes, result);
        }
    }
}

/// Run a build on a pool of `config.slots` slots. `make(slot)` creates a
/// slot's state on the thread that owns it, when that slot first runs a
/// job; `execute` runs a job against it. `coordinate` drives the build on
/// the calling thread and its result is returned once every worker has
/// joined. However `coordinate` ends, including by panicking, shutdown is
/// set and both wait sets are woken before the threads are joined. A job
/// that panicked makes the result [`PoolError::Panic`], whatever
/// `coordinate` returned; a panic in `coordinate` itself resumes after the
/// join.
pub fn run<J, O, W, R>(
    config: &Config,
    make: impl Fn(usize) -> W + Sync,
    execute: impl Fn(&mut W, J, &Worker<'_, J, O>) -> O + Sync,
    coordinate: impl FnOnce(&mut Coordinator<'_, J, O, W>) -> R,
) -> Result<R, PoolError>
where
    J: Job,
    O: Send,
{
    let workers = config.slots.workers();
    let state = State::new(config, workers.max(1));
    let shared = Arc::new_cyclic(|owner| Shared {
        owner: owner.clone(),
        restricted: state.restricted,
        state: Mutex::new(state),
        work: Condvar::new(),
        outcomes: Condvar::new(),
        cancelled: AtomicBool::new(false),
        contended: AtomicU64::new(0),
        limits: limits(config),
        phases: config.phases,
        #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
        perturbation: config.perturbation.clone(),
    });
    let make: MakeSlot<'_, W> = &make;
    let execute: Execute<'_, J, O, W> = &execute;
    let result = if workers == 0 {
        let _guard = ShutdownGuard(&shared);
        let mut coordinator = Coordinator {
            shared: &shared,
            slots: config.slots,
            inline: Some(Inline {
                make,
                execute,
                state: None,
            }),
        };
        let result = coordinate(&mut coordinator);
        drop(coordinator);
        result
    } else {
        thread::scope(|scope| {
            let _guard = ShutdownGuard(&shared);
            for index in 0..workers {
                let mut builder =
                    thread::Builder::new().name(format!("light-cljs-worker-{}", index + 1));
                if let Some(size) = config.stack_size {
                    builder = builder.stack_size(size);
                }
                let shared = &shared;
                builder
                    .spawn_scoped(scope, move || work(shared, index, make, execute))
                    .map_err(PoolError::Spawn)?;
            }
            let mut coordinator = Coordinator {
                shared: &shared,
                slots: config.slots,
                inline: None,
            };
            Ok(coordinate(&mut coordinator))
        })?
    };
    let failure = shared.lock().panic.clone();
    match failure {
        Some(panic) => Err(PoolError::Panic(panic)),
        None => Ok(result),
    }
}

/// Stack size for worker threads in [`map`], matching the main thread's 8 MiB
/// stack so deeply nested recursive emission or parsing never overflows on
/// platforms with small pthread defaults (e.g., 512 KiB on macOS).
const MAP_WORKER_STACK: usize = 8 << 20;

/// Run independent `jobs`, each paired with an estimated cost (largest first),
/// on up to `slots` CPU slots (the calling thread plus up to `slots.workers()`
/// scoped worker threads), returning outcomes in the original `jobs` order.
///
/// With [`Slots::ONE`] or at most one job, runs inline on the calling thread
/// with no pool overhead. Propagates any worker panic after joining all threads.
pub fn map<T, O>(slots: Slots, jobs: Vec<(u64, T)>, execute: impl Fn(T) -> O + Sync) -> Vec<O>
where
    T: Send,
    O: Send,
{
    let len = jobs.len();
    if slots == Slots::ONE || len <= 1 {
        return jobs.into_iter().map(|(_, job)| execute(job)).collect();
    }
    let mut indexed: Vec<(usize, u64, T)> = jobs
        .into_iter()
        .enumerate()
        .map(|(index, (cost, job))| (index, cost, job))
        .collect();
    // Longest processing time first (LPT), ties in submission order.
    indexed.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let queue: Mutex<VecDeque<(usize, T)>> = Mutex::new(
        indexed
            .into_iter()
            .map(|(index, _, job)| (index, job))
            .collect(),
    );
    let outcomes: Mutex<Vec<Option<O>>> = Mutex::new((0..len).map(|_| None).collect());
    let failed = AtomicBool::new(false);
    let failure: Mutex<Option<WorkerPanic>> = Mutex::new(None);
    let workers = slots.get().min(len) - 1;
    let run_slot = |slot: usize| {
        loop {
            if failed.load(Ordering::Relaxed) {
                break;
            }
            let next = queue
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .pop_front();
            let Some((index, job)) = next else {
                break;
            };
            match panic::catch_unwind(AssertUnwindSafe(|| execute(job))) {
                Ok(outcome) => {
                    outcomes
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)[index] = Some(outcome);
                }
                Err(payload) => {
                    failed.store(true, Ordering::Relaxed);
                    failure
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .get_or_insert(WorkerPanic {
                            slot,
                            message: panic_message(payload.as_ref()),
                        });
                    break;
                }
            }
        }
    };
    thread::scope(|scope| {
        for index in 0..workers {
            let run_slot = &run_slot;
            let _ = thread::Builder::new()
                .name(format!("light-cljs-worker-{}", index + 1))
                .stack_size(MAP_WORKER_STACK)
                .spawn_scoped(scope, move || run_slot(index + 1));
        }
        run_slot(0);
    });
    if let Some(panic) = failure.into_inner().unwrap_or_else(|e| e.into_inner()) {
        panic!("{panic}");
    }
    outcomes
        .into_inner()
        .unwrap_or_else(|e| e.into_inner())
        .into_iter()
        .map(|outcome| outcome.expect("every job completed"))
        .collect()
}

struct MapPoolState {
    tasks: VecDeque<Box<dyn FnOnce() + Send>>,
    shutdown: bool,
}

struct MapPoolShared {
    mu: Mutex<MapPoolState>,
    cv: Condvar,
}

/// Persistent pure-Rust worker threads for repeated parallel batches (such as
/// sliding-window cache lookup before the build's [`crate::compilation_session::UnitPool`]
/// starts), avoiding repeated OS thread spawn/join and allocator thread-heap churn.
pub(crate) struct MapPool {
    shared: Arc<MapPoolShared>,
    workers: Vec<thread::JoinHandle<()>>,
}

impl MapPool {
    /// Start `slots.workers()` persistent worker threads. With [`Slots::ONE`],
    /// spawns no threads.
    pub(crate) fn new(slots: Slots) -> Self {
        let count = slots.workers();
        let shared = Arc::new(MapPoolShared {
            mu: Mutex::new(MapPoolState {
                tasks: VecDeque::new(),
                shutdown: false,
            }),
            cv: Condvar::new(),
        });
        let mut workers = Vec::with_capacity(count);
        for index in 0..count {
            let worker_shared = Arc::clone(&shared);
            if let Ok(handle) = thread::Builder::new()
                .name(format!("light-cljs-map-{}", index + 1))
                .stack_size(MAP_WORKER_STACK)
                .spawn(move || {
                    loop {
                        let task = {
                            let mut state = worker_shared
                                .mu
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner);
                            while state.tasks.is_empty() && !state.shutdown {
                                state = worker_shared
                                    .cv
                                    .wait(state)
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                            }
                            if let Some(task) = state.tasks.pop_front() {
                                task
                            } else {
                                break;
                            }
                        };
                        task();
                    }
                })
            {
                workers.push(handle);
            }
        }
        Self { shared, workers }
    }

    /// Enqueue a task for one of this pool's workers. Returns `false` if no
    /// worker threads were spawned.
    pub(crate) fn submit(&self, task: Box<dyn FnOnce() + Send>) -> bool {
        if self.workers.is_empty() {
            return false;
        }
        let mut state = self
            .shared
            .mu
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.shutdown {
            return false;
        }
        state.tasks.push_back(task);
        drop(state);
        self.shared.cv.notify_one();
        true
    }
}

impl Drop for MapPool {
    fn drop(&mut self) {
        {
            let mut state = self
                .shared
                .mu
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            state.shutdown = true;
            self.shared.cv.notify_all();
        }
        for handle in self.workers.drain(..) {
            let _ = handle.join();
        }
    }
}

/// How many of `deques` workers serve each phase ([`Config::servers`]):
/// all of them on the inline path or when none are configured.
fn servers(config: &Config, deques: usize) -> Vec<usize> {
    if config.servers.is_empty() || config.slots.workers() == 0 {
        return vec![deques; config.phases];
    }
    assert_eq!(
        config.servers.len(),
        config.phases,
        "one server count per phase"
    );
    assert!(
        config.servers.iter().all(|&count| count > 0),
        "every phase has a worker to serve it"
    );
    (config.servers.iter())
        .map(|&count| count.min(deques))
        .collect()
}

/// The pool's bounds: a perturbation's in place of the configured ones.
fn limits(config: &Config) -> Limits {
    #[cfg(any(debug_assertions, feature = "scheduling-stress"))]
    if let Some(limits) = config.perturbation.as_ref().and_then(|p| p.limits.clone()) {
        return limits;
    }
    config.limits.clone()
}

#[cfg(any(debug_assertions, feature = "scheduling-stress"))]
mod perturb;
#[cfg(any(debug_assertions, feature = "scheduling-stress"))]
pub use perturb::Perturbation;

#[cfg(test)]
mod tests;
