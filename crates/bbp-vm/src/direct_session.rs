//! Synchronous, stackless, same-thread BBP session state machine (`#![no_std]`).
//!
//! Runs directly on the calling compiler thread inside its own `IsolateArena`
//! with zero OS worker threads, zero `BbpChannel` atomic spin/condvar wait, and
//! zero `req_buf`/`rep_buf` double-copying. Supports full re-entrant `HOST`
//! callbacks, `GROW`, `EXPORT` continuations, `FORK`/`RESTORE` snapshots, and
//! periodic timeout yields so the caller can poll cancellation and work queues.

use crate::application::{self, Export};
use crate::application_fork;
use crate::compiler_intrinsics;
use crate::gs_std_std;
use crate::jit;
use crate::numeric_loop::LoopCache;
use crate::realm;
use crate::reclaim;
use crate::service_image;
use crate::session_common;
use crate::session_wire;
use crate::snapshot;
use crate::source_vm::{self, Code, Fault, Frame, Heap, Job, Limits, ResolutionState, Tops};
use crate::templates::TemplateSite;
use crate::value::{self, Value};
use crate::vm::{Outcome, Status};
use bbp_rt::ArenaVec;

pub const TAG_OK: i32 = 1;
pub const TAG_EXPORT: i32 = 2;
pub const TAG_ERROR: i32 = 3;
pub const TAG_HOST: i32 = 4;
pub const TAG_GROW: i32 = 5;
pub const TAG_MEMORY: i32 = 6;
pub const TAG_FAULT: i32 = 7;
pub const TAG_FORK: i32 = 8;
pub const TAG_REFUSE: i32 = 9;
pub const TAG_EXITED: i32 = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectReplyMeta {
    pub tag: i32,
    pub used: i64,
    pub timed_out: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum SessionState {
    Ready,
    Running,
    WaitingGrow { needed: i64, outcome: Outcome },
    WaitingHost,
    ExportContinuation,
    Closed,
}

/// Owned, heap-detached snapshot of an in-flight `source_vm::Job` suspended at
/// a stackless `HOST`, `GROW`, or periodic-poll boundary. Moving fields into and
/// out of `Job<'a>` performs zero allocations and zero `unsafe`.
struct SavedJob {
    frames: ArenaVec<Frame>,
    locals: ArenaVec<Value>,
    operands: ArenaVec<Value>,
    writes: ArenaVec<source_vm::Write>,
    status: Status,
    result: Value,
    handlers: ArenaVec<source_vm::Handler>,
    fault: Fault,
    fault_pc: i64,
    fault_function: i64,
    fault_opcode: i64,
    thrown: bool,
    lexicals: Value,
    steps: i64,
    claimed: bool,
    registered: bool,
    effects_enabled: bool,
    effect_pending: bool,
    effect_kind: i64,
    helpers_enabled: bool,
    protected_nodes: i64,
    owned_nodes: i64,
    foreign: ArenaVec<u32>,
    root_receiver: Value,
    gensym_prefix: ArenaVec<u8>,
    gensym_next: i64,
    gensym_log: ArenaVec<u8>,
    cancelling: bool,
    detail: ArenaVec<u16>,
    effect_args: [Value; 8],
    effect_count: i64,
    effect_frame: Frame,
    cell_rows: ArenaVec<source_vm::CellRow>,
    cell_holder: i64,
    claims: i64,
    can_write_code: bool,
    compiled_ops: i64,
    queue: ArenaVec<crate::continuations::Task>,
    queue_head: i64,
    draining: bool,
    defer_jobs: bool,
    entry: Value,
    rejections: ArenaVec<u32>,
    rejection_head: i64,
    rejection_observer: Value,
    inline_calls: bool,
    floor: Tops,
    reclaimable: bool,
    pack_arrays: bool,
    logged_values: bool,
    templates: ArenaVec<TemplateSite>,
    aot_floor: i64,
    aot_exc: Value,
}

impl SavedJob {
    #[inline]
    fn from_job(job: Job<'_>) -> Self {
        Self {
            frames: job.frames,
            locals: job.locals,
            operands: job.operands,
            writes: job.writes,
            status: job.status,
            result: job.result,
            handlers: job.handlers,
            fault: job.fault,
            fault_pc: job.fault_pc,
            fault_function: job.fault_function,
            fault_opcode: job.fault_opcode,
            thrown: job.thrown,
            lexicals: job.lexicals,
            steps: job.steps,
            claimed: job.claimed,
            registered: job.registered,
            effects_enabled: job.effects_enabled,
            effect_pending: job.effect_pending,
            effect_kind: job.effect_kind,
            helpers_enabled: job.helpers_enabled,
            protected_nodes: job.protected_nodes,
            owned_nodes: job.owned_nodes,
            foreign: job.foreign,
            root_receiver: job.root_receiver,
            gensym_prefix: job.gensym_prefix,
            gensym_next: job.gensym_next,
            gensym_log: job.gensym_log,
            cancelling: job.cancelling,
            detail: job.detail,
            effect_args: job.effect_args,
            effect_count: job.effect_count,
            effect_frame: job.effect_frame,
            cell_rows: job.cell_rows,
            cell_holder: job.cell_holder,
            claims: job.claims,
            can_write_code: job.can_write_code,
            compiled_ops: job.compiled_ops,
            queue: job.queue,
            queue_head: job.queue_head,
            draining: job.draining,
            defer_jobs: job.defer_jobs,
            entry: job.entry,
            rejections: job.rejections,
            rejection_head: job.rejection_head,
            rejection_observer: job.rejection_observer,
            inline_calls: job.inline_calls,
            floor: job.floor,
            reclaimable: job.reclaimable,
            pack_arrays: job.pack_arrays,
            logged_values: job.logged_values,
            templates: job.templates,
            aot_floor: job.aot_floor,
            aot_exc: job.aot_exc,
        }
    }

    #[inline]
    fn into_job<'a>(self, heap: &'a mut Heap) -> Job<'a> {
        Job {
            heap,
            frames: self.frames,
            locals: self.locals,
            operands: self.operands,
            writes: self.writes,
            status: self.status,
            result: self.result,
            handlers: self.handlers,
            fault: self.fault,
            fault_pc: self.fault_pc,
            fault_function: self.fault_function,
            fault_opcode: self.fault_opcode,
            thrown: self.thrown,
            lexicals: self.lexicals,
            steps: self.steps,
            claimed: self.claimed,
            registered: self.registered,
            effects_enabled: self.effects_enabled,
            effect_pending: self.effect_pending,
            effect_kind: self.effect_kind,
            helpers_enabled: self.helpers_enabled,
            protected_nodes: self.protected_nodes,
            owned_nodes: self.owned_nodes,
            foreign: self.foreign,
            root_receiver: self.root_receiver,
            gensym_prefix: self.gensym_prefix,
            gensym_next: self.gensym_next,
            gensym_log: self.gensym_log,
            cancelling: self.cancelling,
            detail: self.detail,
            effect_args: self.effect_args,
            effect_count: self.effect_count,
            effect_frame: self.effect_frame,
            cell_rows: self.cell_rows,
            cell_holder: self.cell_holder,
            claims: self.claims,
            can_write_code: self.can_write_code,
            compiled_ops: self.compiled_ops,
            queue: self.queue,
            queue_head: self.queue_head,
            draining: self.draining,
            defer_jobs: self.defer_jobs,
            entry: self.entry,
            rejections: self.rejections,
            rejection_head: self.rejection_head,
            rejection_observer: self.rejection_observer,
            inline_calls: self.inline_calls,
            floor: self.floor,
            reclaimable: self.reclaimable,
            pack_arrays: self.pack_arrays,
            logged_values: self.logged_values,
            templates: self.templates,
            aot_floor: self.aot_floor,
            aot_exc: self.aot_exc,
        }
    }
}

fn default_heap() -> Heap {
    let mut resolution = ResolutionState::default();
    resolution.proto_epoch = 1u32;
    resolution.cache_epoch = 1u32;
    resolution.root_epoch = 1u32;
    resolution.demand_watch = -1i64;
    resolution.external_watch = -1i64;
    resolution.names_watch = -1i64;
    resolution.root_view.overlay = -1i32;
    resolution.root_view.cursor = -1i32;
    resolution.root_view.frontier = -1i32;
    resolution.root_view.reads = -1i32;
    resolution.root_view.epoch = -1i32;

    Heap {
        omitted: 0i64,
        fills: ArenaVec::new(),
        filled: ArenaVec::new(),
        clean_object_shape: 0u32,
        field_cache: ArenaVec::new(),
        resolution,
        demand_sites: ArenaVec::new(),
        name_sites: ArenaVec::new(),
        shape_sites_cache: ArenaVec::new(),
        dictionary_sites: ArenaVec::new(),
        dict_dir: ArenaVec::new(),
        dict_buckets: ArenaVec::new(),
        proto_watch: ArenaVec::new(),
        proto_sites: ArenaVec::new(),
        runtime_kind_cache: ArenaVec::new(),
        direct_export_enabled: false,
        direct_export_valid: false,
        direct_export_plan: crate::descriptor_export::ExportPlan::default(),
        method_sites: ArenaVec::new(),
        lexical_misses: ArenaVec::new(),
        root_sites: ArenaVec::new(),
        transition_cache: ArenaVec::new(),
        initializers: ArenaVec::new(),
        dictionary_revision: 0i64,
        pattern_cache: ArenaVec::new(),
        pattern_chars: ArenaVec::new(),
        tokens: ArenaVec::new(),
        released: ArenaVec::new(),
        intrinsics: ArenaVec::new(),
        intrinsic_keys: compiler_intrinsics::IntrinsicKeys::default(),
        buffer_end: 0i64,
        buffer_grant: i64::MAX,
        buffer_data: ArenaVec::new(),
        code: Code::default(),
        identity: 0i64,
        limits: Limits {
            nodes: 100000i64,
            values: 1048576i64,
            units: 1048576i64,
            properties: 1048576i64,
            work: 10000000i64,
            steps: 1000000i64,
            frames: 10000i64,
            stack: 1048576i64,
            shapes: 1048576i64,
            conts: 1048576i64,
            code: 16777216i64,
            buffer_bytes: 67108864i64,
        },
        extras: ArenaVec::new(),
        nodes: ArenaVec::new(),
        values: ArenaVec::new(),
        properties: ArenaVec::new(),
        shapes: ArenaVec::new(),
        accessors: ArenaVec::new(),
        keys: ArenaVec::new(),
        interned: 0i64,
        image_written: false,
        units: ArenaVec::new(),
        latin1: ArenaVec::new(),
        strings: ArenaVec::new(),
        constants: ArenaVec::new(),
        work: 0i64,
        source_bytes: ArenaVec::new(),
        source_ranges: ArenaVec::new(),
        locations: ArenaVec::new(),
        property_rows: 0i64,
        image: Tops::default(),
        conts: ArenaVec::new(),
        pending: value::js_undefined(),
        proxy_method: -1i64,
        proxy_at: value::js_undefined(),
        proxy_key: value::js_undefined(),
        fault: Fault::None,
        global: value::js_undefined(),
        call_method: value::js_undefined(),
        boot_count: 0i64,
        initializer_count: 0i64,
        producer_count: 0i64,
        live_jobs: 0i64,
        slack: reclaim::Slack::default(),
        reclaim: false,
        reclaims: 0i64,
        rehashes: 0i64,
        latin1_spare: 0i64,
        registry: value::js_null(),
        random: 0u64,
    }
}

pub struct DirectSession {
    pub heap: Heap,
    core: SessionCore,
}

struct SessionCore {
    native: jit::Cache,
    loops: LoopCache,
    templates: ArenaVec<TemplateSite>,
    entry: Value,
    lexicals: Value,
    floor: Tops,
    base: [i64; 28],
    pending: Export,
    limit: i64,
    grant: i64,
    initial: i64,
    next_collection: i64,
    available: i64,
    bin_wire: bool,
    compact: bool,
    trimmed_setup: bool,
    clean: bool,
    restored: bool,
    state: SessionState,
    reply_kind: session_wire::Reply,
    skip_encode: bool,
    defer_jobs_default: bool,
    last_result: Value,
    pending_queue: ArenaVec<crate::continuations::Task>,
    pending_rejections: ArenaVec<u32>,
    saved_job: Option<SavedJob>,
    reply_buf: ArenaVec<u8>,
    drop_buf: ArenaVec<u32>,
    scratch: ArenaVec<u8>,
}

impl SessionCore {
    #[inline(always)]
    fn ok_null(&self) -> &'static [u8] {
        if self.bin_wire {
            b"\x00"
        } else {
            b"null"
        }
    }

    #[inline(always)]
    fn set_reply(&mut self, tag: i32, data: &[u8], used: i64) -> DirectReplyMeta {
        self.reply_buf.clear();
        if !data.is_empty() {
            self.reply_buf.append_slice(data);
        }
        DirectReplyMeta {
            tag,
            used,
            timed_out: false,
        }
    }

    #[inline(always)]
    fn drain_drops(&mut self, heap: &mut Heap) {
        if !heap.released.is_empty() {
            self.drop_buf.append_slice(&heap.released[..]);
            heap.released.clear();
        }
    }

    #[inline(always)]
    fn close_core(&mut self, heap: &mut Heap) {
        self.pending_queue.clear();
        self.pending_rejections.clear();
        if let Some(sj) = self.saved_job.take() {
            let mut job = sj.into_job(heap);
            source_vm::retire(&mut job, false);
        }
        if self.state != SessionState::Closed {
            jit::close(&mut self.native);
            self.state = SessionState::Closed;
        }
    }

    #[inline(always)]
    fn fail_and_close_core(&mut self, heap: &mut Heap, msg: &[u8]) -> DirectReplyMeta {
        self.close_core(heap);
        self.set_reply(TAG_FAULT, msg, 0)
    }

    #[inline(always)]
    fn memory_and_close_core(&mut self, heap: &mut Heap, msg: &[u8]) -> DirectReplyMeta {
        self.close_core(heap);
        self.set_reply(TAG_MEMORY, msg, 0)
    }

    fn handle_effect(&mut self, job: &mut Job<'_>) -> Option<DirectReplyMeta> {
        if job.effect_kind != (realm::code(realm::Builtin::External) as i64)
            || job.effect_count != 1i64
        {
            return Some(self.set_reply(TAG_FAULT, b"Invalid BBP callback frame", 0));
        }
        let req = job.effect_args[0];
        if value::is_object(req) {
            let r = *source_vm::node(&*job.heap, value::id(req) as i64);
            if r.kind == 1i8 && r.length == 1u32 && !source_vm::initialized(&r) {
                let tag = compiler_intrinsics::dense_slot(&*job.heap, req, 0i64);
                if value::is_string(tag) {
                    if source_vm::key_is(job.heap, tag, b"objectBytes") {
                        let size = session_common::retained(&*job.heap)
                            .wrapping_add(bbp_rt::bytes_of(&job.heap.strings[..]).len() as i64);
                        if source_vm::deliver_effect(job, value::number(size as f64), Fault::None) {
                            return None;
                        }
                        return Some(self.set_reply(TAG_FAULT, b"Invalid BBP callback frame", 0));
                    }
                    if source_vm::key_is(job.heap, tag, b"collect") {
                        reclaim::reclaim(job);
                        if source_vm::deliver_effect(job, value::js_null(), Fault::None) {
                            return None;
                        }
                        return Some(self.set_reply(TAG_FAULT, b"Invalid BBP callback frame", 0));
                    }
                }
            }
        }
        self.reply_buf.clear();
        self.last_result = req;
        if !self.skip_encode {
            let encoded = if self.bin_wire {
                session_wire::encode_bin(job.heap, req, &mut self.reply_buf, session_wire::Reply::Plain)
            } else {
                session_wire::encode(job.heap, req, &mut self.reply_buf, session_wire::Reply::Plain)
            };
            if !encoded {
                return Some(self.set_reply(TAG_FAULT, b"Invalid BBP callback frame", 0));
            }
        }
        Some(DirectReplyMeta {
            tag: TAG_HOST,
            used: 0,
            timed_out: false,
        })
    }

    fn run_job_ticks(&mut self, mut job: Job<'_>, max_ticks: i64) -> DirectReplyMeta {
        let mut ticks: i64 = 0;
        loop {
            job.pack_arrays =
                (job.heap.nodes.len() as i64 >= 131072i64) && (self.next_collection >= self.grant);
            let allowance: i64 = if (job.heap.code.aot_enabled && self.native.aot_enabled)
                || self.native.method_enabled
            {
                65536i64
            } else {
                8192i64
            };
            let compiled = self.loops.inline_ready && self.loops.native_enabled && {
                let spare = self
                    .grant
                    .wrapping_sub(session_common::heap_table_bytes(&*job.heap))
                    .wrapping_sub(bbp_rt::bytes_of(&job.templates[..]).len() as i64);
                jit::advance(&mut self.native, &mut self.loops, &mut job, spare)
            };
            let outcome = if compiled {
                Outcome::Yielded
            } else {
                source_vm::run_unlimited_application(
                    &mut job,
                    allowance,
                    &mut self.loops,
                    &mut self.native,
                )
            };

            let total_mem = session_common::heap_table_bytes(&*job.heap)
                .wrapping_add(bbp_rt::bytes_of(&job.templates[..]).len() as i64)
                .wrapping_add(jit::memory(&self.native));
            if total_mem > gs_std_std::min__i64(self.grant, self.next_collection) {
                source_vm::invalidate_loops(&mut self.loops);
                application::trim_setup_once(
                    &mut self.trimmed_setup,
                    self.initial,
                    6291456i64,
                    self.next_collection,
                );
                reclaim::reclaim(&mut job);
                let live = session_common::heap_table_bytes(&*job.heap)
                    .wrapping_add(bbp_rt::bytes_of(&job.templates[..]).len() as i64);
                if live.wrapping_add(jit::memory(&self.native)) > self.grant {
                    jit::trim_cache(&mut self.native);
                }
                let needed = live.wrapping_add(jit::memory(&self.native));
                let interval = gs_std_std::max__i64(
                    6291456i64,
                    needed.wrapping_sub(self.initial).wrapping_mul(3i64) / 4i64,
                );
                self.next_collection =
                    needed.wrapping_add(gs_std_std::min__i64(26214400i64, interval));
                if needed > self.grant && needed <= self.limit {
                    self.saved_job = Some(SavedJob::from_job(job));
                    self.state = SessionState::WaitingGrow { needed, outcome };
                    self.reply_buf.clear();
                    return DirectReplyMeta {
                        tag: TAG_GROW,
                        used: needed,
                        timed_out: false,
                    };
                }
                if needed > self.grant {
                    source_vm::retire(&mut job, false);
                    if self.state != SessionState::Closed {
                        jit::close(&mut self.native);
                        self.state = SessionState::Closed;
                    }
                    return self.set_reply(TAG_MEMORY, b"JavaScript memory limit exceeded", 0);
                }
            }

            if job.effect_pending {
                if let Some(meta) = self.handle_effect(&mut job) {
                    if meta.tag == TAG_HOST {
                        self.saved_job = Some(SavedJob::from_job(job));
                        self.state = SessionState::WaitingHost;
                        return meta;
                    }
                    source_vm::retire(&mut job, false);
                    if self.state != SessionState::Closed {
                        jit::close(&mut self.native);
                        self.state = SessionState::Closed;
                    }
                    return meta;
                }
            }

            if outcome != Outcome::Yielded {
                return self.finish_job(job);
            }

            ticks += 1;
            if ticks >= max_ticks {
                self.saved_job = Some(SavedJob::from_job(job));
                self.state = SessionState::Running;
                return DirectReplyMeta {
                    tag: 0,
                    used: 0,
                    timed_out: true,
                };
            }
        }
    }

    fn finish_job(&mut self, mut job: Job<'_>) -> DirectReplyMeta {
        self.pending_queue.clear();
        self.pending_rejections.clear();
        let fatal = job.fault == Fault::MemoryLimit
            || (job.fault != Fault::None
                && ((!job.thrown && !source_vm::catchable(job.fault))
                    || job.fault == Fault::StackLimit));
        if !fatal {
            if job.queue_head < (job.queue.len() as i64) {
                self.pending_queue
                    .append_slice(&job.queue[(job.queue_head as usize)..]);
            }
            if job.rejection_head < (job.rejections.len() as i64) {
                self.pending_rejections
                    .append_slice(&job.rejections[(job.rejection_head as usize)..]);
            }
        }
        self.clean = job.status == Status::Complete
            && job.fault == Fault::None
            && !job.effect_pending
            && job.frames.is_empty()
            && self.pending_queue.is_empty()
            && self.pending_rejections.is_empty()
            && job.claims == 0;
        if self.native.report {
            jit::report(&mut self.native, false);
        }
        self.lexicals = job.lexicals;
        self.templates.clear();
        self.templates.append_slice(&job.templates[..]);

        if !job.heap.released.is_empty() {
            self.drop_buf.append_slice(&job.heap.released[..]);
            job.heap.released.clear();
        }

        if job.fault == Fault::MemoryLimit {
            source_vm::retire(&mut job, false);
            if self.state != SessionState::Closed {
                jit::close(&mut self.native);
                self.state = SessionState::Closed;
            }
            return self.set_reply(TAG_MEMORY, b"JavaScript memory limit exceeded", 0);
        }
        if job.fault != Fault::None {
            self.pending = Export::default();
            self.reply_buf.clear();
            application::message(&mut job, &mut self.reply_buf);
            if (!job.thrown && !source_vm::catchable(job.fault))
                || job.fault == Fault::StackLimit
            {
                source_vm::retire(&mut job, false);
                if self.state != SessionState::Closed {
                    jit::close(&mut self.native);
                    self.state = SessionState::Closed;
                }
                return DirectReplyMeta {
                    tag: TAG_FAULT,
                    used: 0,
                    timed_out: false,
                };
            }
            let used = session_common::heap_table_bytes(&*job.heap)
                .wrapping_add(bbp_rt::bytes_of(&self.templates[..]).len() as i64)
                .wrapping_add(jit::memory(&self.native));
            self.available = self.grant.wrapping_sub(used);
            source_vm::retire(&mut job, false);
            self.state = SessionState::Ready;
            return DirectReplyMeta {
                tag: TAG_ERROR,
                used,
                timed_out: false,
            };
        }

        self.reply_buf.clear();
        let res = job.result;
        self.last_result = res;
        if !self.skip_encode {
            let encoded = if self.bin_wire {
                session_wire::encode_bin(job.heap, res, &mut self.reply_buf, self.reply_kind)
            } else {
                session_wire::encode(job.heap, res, &mut self.reply_buf, self.reply_kind)
            };
            if !encoded {
                source_vm::retire(&mut job, false);
                if self.state != SessionState::Closed {
                    jit::close(&mut self.native);
                    self.state = SessionState::Closed;
                }
                return self.set_reply(TAG_FAULT, b"Unsupported BBP service result", 0);
            }
        }
        let used = session_common::heap_table_bytes(&*job.heap)
            .wrapping_add(bbp_rt::bytes_of(&self.templates[..]).len() as i64)
            .wrapping_add(jit::memory(&self.native));
        self.available = self.grant.wrapping_sub(used);

        let tag = if self.pending.requested && value::is_number(res) {
            self.pending.id = res;
            self.state = SessionState::ExportContinuation;
            TAG_EXPORT
        } else {
            self.pending = Export::default();
            self.state = SessionState::Ready;
            TAG_OK
        };
        source_vm::retire(&mut job, false);
        DirectReplyMeta {
            tag,
            used,
            timed_out: false,
        }
    }
}

impl DirectSession {
    #[inline(always)]
    pub fn reply_bytes(&self) -> &[u8] {
        &self.core.reply_buf[..]
    }

    #[inline(always)]
    pub fn last_result(&self) -> Value {
        self.core.last_result
    }

    #[inline(always)]
    pub fn is_export_continuation(&self) -> bool {
        self.core.state == SessionState::ExportContinuation
    }

    #[inline(always)]
    pub fn drop_tokens(&self) -> &[u32] {
        &self.core.drop_buf[..]
    }

    #[inline(always)]
    pub fn clear_drops(&mut self) {
        self.core.drop_buf.clear();
    }

    #[inline(always)]
    pub fn set_defer_jobs(&mut self, defer: bool) {
        self.core.defer_jobs_default = defer;
    }

    #[inline(always)]
    pub fn is_closed(&self) -> bool {
        self.core.state == SessionState::Closed
    }

    pub fn close(&mut self) {
        self.core.close_core(&mut self.heap);
    }

    pub fn new(
        image: &[u8],
        limit: i64,
        stack_limit: i64,
        share_override: i64,
        wire_mode: i64,
    ) -> (Self, DirectReplyMeta) {
        let bin_wire = wire_mode > 0;
        let mut s = Self {
            heap: default_heap(),
            core: SessionCore {
                native: jit::Cache::default(),
                loops: LoopCache::default(),
                templates: ArenaVec::new(),
                entry: value::js_undefined(),
                lexicals: value::js_undefined(),
                floor: Tops::default(),
                base: [0i64; 28],
                pending: Export::default(),
                limit,
                grant: limit,
                initial: 0,
                next_collection: 0,
                available: 0,
                bin_wire,
                compact: true,
                trimmed_setup: false,
                clean: true,
                restored: false,
                state: SessionState::Closed,
                reply_kind: session_wire::Reply::Plain,
                skip_encode: false,
                defer_jobs_default: false,
                last_result: value::js_undefined(),
                pending_queue: ArenaVec::new(),
                pending_rejections: ArenaVec::new(),
                saved_job: None,
                reply_buf: ArenaVec::new(),
                drop_buf: ArenaVec::new(),
                scratch: ArenaVec::new(),
            },
        };

        if limit < 1 || stack_limit < 1 {
            let meta = s.core.set_reply(TAG_FAULT, b"Invalid BBP session limits", 0);
            return (s, meta);
        }

        let mut roots: ArenaVec<snapshot::Binding> = ArenaVec::new();
        if !service_image::install(image, &mut s.heap, &mut roots) {
            let meta = s.core.set_reply(TAG_FAULT, b"Invalid embedded BBP services", 0);
            return (s, meta);
        }
        s.heap.code.aot_enabled = crate::aot_services::aot_image_hash() != 0u64;
        s.heap.limits = application::limits(limit, stack_limit);

        if roots.len() < 2 {
            let meta = s.core.set_reply(TAG_FAULT, b"Invalid BBP service entry", 0);
            return (s, meta);
        }
        if session_common::heap_table_bytes(&s.heap) > limit {
            let meta = s.core.set_reply(TAG_MEMORY, b"JavaScript memory limit exceeded", 0);
            return (s, meta);
        }

        let mut grant = limit;
        if share_override > 0 {
            if share_override > limit {
                let meta = s.core.set_reply(TAG_FAULT, b"Invalid BBP build share", 0);
                return (s, meta);
            }
            if session_common::heap_table_bytes(&s.heap) > share_override {
                let meta = s.core.set_reply(TAG_MEMORY, b"Insufficient BBP build share", 0);
                return (s, meta);
            }
            grant = share_override;
        }
        s.core.grant = grant;
        s.heap.buffer_grant = grant;

        let mut entry = roots[0].value;
        let lexicals = roots[1].value;
        if value::is_object(entry)
            && source_vm::node(&s.heap, value::id(entry) as i64).kind == 1i8
        {
            let api = compiler_intrinsics::dense_slot(&s.heap, entry, 0i64);
            let table = compiler_intrinsics::dense_slot(&s.heap, entry, 1i64);
            if !value::is_object(api) || !value::is_object(table) {
                let meta = s.core.set_reply(TAG_FAULT, b"Invalid BBP service bindings", 0);
                return (s, meta);
            }
            compiler_intrinsics::install_intrinsics(&mut s.heap, table);
            if s.heap.fault != Fault::None
                || session_common::heap_table_bytes(&s.heap) > grant
            {
                let meta = s.core.set_reply(TAG_MEMORY, b"JavaScript memory limit exceeded", 0);
                return (s, meta);
            }
            entry = api;
        }

        let spare = grant.wrapping_sub(session_common::heap_table_bytes(&s.heap));
        application::enable_caches(&mut s.heap, spare);

        s.core.entry = entry;
        s.core.lexicals = lexicals;
        s.core.floor = source_vm::tops(&s.heap);
        s.core.base = snapshot::heap_ends(&s.heap, &roots[..]);
        s.core.initial = session_common::heap_table_bytes(&s.heap);
        s.core.next_collection = s.core.initial.wrapping_add(6291456i64);
        s.core.available = grant.wrapping_sub(s.core.initial);

        jit::open(&mut s.core.native);
        if s.core.base[1] > 0 {
            s.core.native.method_shared_limit = s.core.base[1];
        }
        s.core.loops.native_enabled = s.core.native.enabled;
        s.core.state = SessionState::Ready;

        let ok = s.core.ok_null();
        let initial = s.core.initial;
        let meta = s.core.set_reply(TAG_OK, ok, initial);
        (s, meta)
    }

    pub fn step(&mut self, req: &[u8], max_ticks: i64) -> DirectReplyMeta {
        self.core.skip_encode = false;
        match self.core.state {
            SessionState::Closed => DirectReplyMeta {
                tag: TAG_EXITED,
                used: 0,
                timed_out: false,
            },
            SessionState::Running => {
                let Some(sj) = self.core.saved_job.take() else {
                    return self.core.fail_and_close_core(&mut self.heap, b"Invalid BBP running state");
                };
                let job = sj.into_job(&mut self.heap);
                self.core.run_job_ticks(job, max_ticks)
            }
            SessionState::WaitingGrow { needed, outcome } => {
                self.core.scratch.clear();
                self.core.scratch.append_slice(req);
                let (offered, valid) = gs_std_std::parse_int(&mut self.core.scratch[..], 10i64);
                if !valid || offered < self.core.grant || offered > self.core.limit {
                    return self.core.fail_and_close_core(&mut self.heap, b"Invalid BBP heap grant");
                }
                self.core.grant = offered;
                self.heap.buffer_grant = offered;
                if needed > self.core.grant {
                    return self.core.memory_and_close_core(&mut self.heap, b"JavaScript memory limit exceeded");
                }
                let Some(sj) = self.core.saved_job.take() else {
                    return self.core.fail_and_close_core(&mut self.heap, b"Invalid BBP grow state");
                };
                let mut job = sj.into_job(&mut self.heap);
                if job.effect_pending {
                    if let Some(meta) = self.core.handle_effect(&mut job) {
                        if meta.tag == TAG_HOST {
                            self.core.saved_job = Some(SavedJob::from_job(job));
                            self.core.state = SessionState::WaitingHost;
                        } else {
                            source_vm::retire(&mut job, false);
                            self.core.close_core(&mut self.heap);
                        }
                        return meta;
                    }
                }
                if outcome != Outcome::Yielded {
                    return self.core.finish_job(job);
                }
                self.core.run_job_ticks(job, max_ticks)
            }
            SessionState::WaitingHost => {
                let (response, ok) =
                    application::parse_request(&mut self.heap, req, self.core.bin_wire);
                let Some(sj) = self.core.saved_job.take() else {
                    return self.core.fail_and_close_core(&mut self.heap, b"Invalid BBP host state");
                };
                let mut job = sj.into_job(&mut self.heap);
                if !ok || !source_vm::deliver_effect(&mut job, response, Fault::None) {
                    source_vm::retire(&mut job, false);
                    return self.core.fail_and_close_core(&mut self.heap, b"Invalid BBP callback frame");
                }
                self.core.run_job_ticks(job, max_ticks)
            }
            SessionState::ExportContinuation => self.start_and_run(&[], true, max_ticks),
            SessionState::Ready => {
                self.core.reply_buf.clear();
                source_vm::invalidate_loops(&mut self.core.loops);
                let n = req.len() as i64;
                if n <= 0 || n > 67108864i64 {
                    return self.core.fail_and_close_core(&mut self.heap, b"Invalid BBP request frame");
                }
                let save = n >= 5 && &req[..5] == b"FORK ";
                let restore = n >= 7 && &req[..7] == b"RESTORE";
                if save || restore {
                    return self.handle_fork_or_restore(req, save);
                }
                self.start_and_run(req, false, max_ticks)
            }
        }
    }

    /// Prepare `self.heap` for a direct zero-wire request value built in place.
    /// Returns `Ok(false)` for top-level (`Ready`), `Ok(true)` for nested host
    /// delivery (`WaitingHost`), or `Err(meta)` if closed/invalid.
    pub fn prepare_direct(&mut self) -> Result<bool, DirectReplyMeta> {
        self.core.skip_encode = true;
        match self.core.state {
            SessionState::Ready => {
                self.core.reply_buf.clear();
                source_vm::invalidate_loops(&mut self.core.loops);
                self.heap.work = 0i64;
                self.heap.fault = Fault::None;
                Ok(false)
            }
            SessionState::WaitingHost => {
                self.core.reply_buf.clear();
                self.heap.fault = Fault::None;
                Ok(true)
            }
            SessionState::Closed => Err(DirectReplyMeta {
                tag: TAG_EXITED,
                used: 0,
                timed_out: false,
            }),
            _ => Err(self
                .core
                .fail_and_close_core(&mut self.heap, b"Invalid BBP direct request state")),
        }
    }

    /// Execute a pre-built `Value` request (either top-level or nested host
    /// delivery) without BBW1 encoding on the reply.
    pub fn run_direct(&mut self, req_val: Value, is_host_reply: bool, max_ticks: i64) -> DirectReplyMeta {
        self.core.skip_encode = true;
        if self.heap.fault == Fault::MemoryLimit {
            return self
                .core
                .memory_and_close_core(&mut self.heap, b"JavaScript memory limit exceeded");
        }
        if self.heap.fault != Fault::None {
            return self
                .core
                .fail_and_close_core(&mut self.heap, b"Invalid BBP direct request");
        }
        if is_host_reply {
            let Some(sj) = self.core.saved_job.take() else {
                return self
                    .core
                    .fail_and_close_core(&mut self.heap, b"Invalid BBP host state");
            };
            let mut job = sj.into_job(&mut self.heap);
            if !source_vm::deliver_effect(&mut job, req_val, Fault::None) {
                source_vm::retire(&mut job, false);
                return self
                    .core
                    .fail_and_close_core(&mut self.heap, b"Invalid BBP callback frame");
            }
            return self.core.run_job_ticks(job, max_ticks);
        }
        self.start_and_run_val(req_val, max_ticks)
    }

    /// Resume a `WaitingGrow` state with a numeric grant without string parsing.
    pub fn step_grow_direct(&mut self, offered: i64, max_ticks: i64) -> DirectReplyMeta {
        self.core.skip_encode = true;
        let SessionState::WaitingGrow { needed, outcome } = self.core.state else {
            return self
                .core
                .fail_and_close_core(&mut self.heap, b"Invalid BBP grow state");
        };
        if offered < self.core.grant || offered > self.core.limit {
            return self
                .core
                .fail_and_close_core(&mut self.heap, b"Invalid BBP heap grant");
        }
        self.core.grant = offered;
        self.heap.buffer_grant = offered;
        if needed > self.core.grant {
            return self
                .core
                .memory_and_close_core(&mut self.heap, b"JavaScript memory limit exceeded");
        }
        let Some(sj) = self.core.saved_job.take() else {
            return self
                .core
                .fail_and_close_core(&mut self.heap, b"Invalid BBP grow state");
        };
        let mut job = sj.into_job(&mut self.heap);
        if job.effect_pending {
            if let Some(meta) = self.core.handle_effect(&mut job) {
                if meta.tag == TAG_HOST {
                    self.core.saved_job = Some(SavedJob::from_job(job));
                    self.core.state = SessionState::WaitingHost;
                } else {
                    source_vm::retire(&mut job, false);
                    self.core.close_core(&mut self.heap);
                }
                return meta;
            }
        }
        if outcome != Outcome::Yielded {
            return self.core.finish_job(job);
        }
        self.core.run_job_ticks(job, max_ticks)
    }

    /// Continue a `Running` or `ExportContinuation` state in direct mode.
    pub fn step_continue_direct(&mut self, max_ticks: i64) -> DirectReplyMeta {
        self.core.skip_encode = true;
        match self.core.state {
            SessionState::Running => {
                let Some(sj) = self.core.saved_job.take() else {
                    return self
                        .core
                        .fail_and_close_core(&mut self.heap, b"Invalid BBP running state");
                };
                let job = sj.into_job(&mut self.heap);
                self.core.run_job_ticks(job, max_ticks)
            }
            SessionState::ExportContinuation => {
                self.heap.direct_export_enabled = true;
                self.heap.direct_export_valid = false;
                self.heap.direct_export_plan.items.clear();
                self.start_and_run(&[], true, max_ticks)
            },
            SessionState::Closed => DirectReplyMeta {
                tag: TAG_EXITED,
                used: 0,
                timed_out: false,
            },
            _ => self
                .core
                .fail_and_close_core(&mut self.heap, b"Invalid BBP direct continue state"),
        }
    }

    fn start_and_run_val(&mut self, v: Value, max_ticks: i64) -> DirectReplyMeta {
        self.core.pending = application::export_after(&mut self.heap, v);
        let (rk, is_drain_jobs) = {
            let slot = compiler_intrinsics::dense_slot(&self.heap, v, 1i64);
            let drain = value::is_string(slot) && source_vm::key_is(&mut self.heap, slot, b"drainJobs");
            (session_wire::reply_kind(&mut self.heap, slot, self.core.compact), drain)
        };
        self.core.reply_kind = rk;

        let mut job = Job {
            heap: &mut self.heap,
            frames: ArenaVec::new(),
            locals: ArenaVec::new(),
            operands: ArenaVec::new(),
            writes: ArenaVec::new(),
            status: Status::Ready,
            result: value::js_undefined(),
            handlers: ArenaVec::new(),
            fault: Fault::None,
            fault_pc: -1i64,
            fault_function: -1i64,
            fault_opcode: -1i64,
            thrown: false,
            lexicals: self.core.lexicals,
            steps: 0i64,
            claimed: false,
            registered: false,
            effects_enabled: true,
            effect_pending: false,
            effect_kind: -1i64,
            helpers_enabled: false,
            protected_nodes: 0i64,
            owned_nodes: 0i64,
            foreign: ArenaVec::new(),
            root_receiver: value::js_undefined(),
            gensym_prefix: ArenaVec::new(),
            gensym_next: 0i64,
            gensym_log: ArenaVec::new(),
            cancelling: false,
            detail: ArenaVec::new(),
            effect_args: [value::js_undefined(); 8],
            effect_count: 0i64,
            effect_frame: Frame::default(),
            cell_rows: ArenaVec::new(),
            cell_holder: 0i64,
            claims: 0i64,
            can_write_code: true,
            compiled_ops: 0i64,
            queue: core::mem::take(&mut self.core.pending_queue),
            queue_head: 0i64,
            draining: false,
            defer_jobs: self.core.defer_jobs_default && !is_drain_jobs,
            entry: value::js_undefined(),
            rejections: core::mem::take(&mut self.core.pending_rejections),
            rejection_head: 0i64,
            rejection_observer: self.core.entry,
            inline_calls: true,
            floor: Tops::default(),
            reclaimable: false,
            pack_arrays: false,
            logged_values: false,
            templates: ArenaVec::new(),
            aot_floor: 0i64,
            aot_exc: value::js_hole(),
        };
        job.templates.append_slice(&self.core.templates[..]);

        let args = [v];
        if !source_vm::start(&mut job, self.core.entry, &args[..], value::js_undefined()) {
            application::message(&mut job, &mut self.core.reply_buf);
            source_vm::retire(&mut job, false);
            self.core.close_core(&mut self.heap);
            return DirectReplyMeta {
                tag: TAG_FAULT,
                used: 0,
                timed_out: false,
            };
        }
        job.floor = self.core.floor;
        if job.heap.buffer_end > (self.core.grant / 4i64) {
            job.heap.reclaim = true;
        }
        self.core.native.call_spare = self
            .core
            .grant
            .wrapping_sub(session_common::heap_table_bytes(&*job.heap))
            .wrapping_sub(bbp_rt::bytes_of(&job.templates[..]).len() as i64);

        self.core.run_job_ticks(job, max_ticks)
    }

    fn handle_fork_or_restore(&mut self, req: &[u8], save: bool) -> DirectReplyMeta {
        let n = req.len() as i64;
        if !save && n > self.core.available {
            let before =
                session_common::retained(&self.heap).wrapping_add(jit::memory(&self.core.native));
            source_vm::clear_indexes(&mut self.heap, true);
            jit::trim_cache(&mut self.core.native);
            if n > self
                .core
                .available
                .wrapping_add(before)
                .wrapping_sub(session_common::retained(&self.heap))
            {
                return self.core.memory_and_close_core(&mut self.heap, b"Insufficient BBP restore share");
            }
        }
        let idle = self.core.clean
            && self.heap.live_jobs == 0
            && self.heap.fault == Fault::None
            && self.heap.released.is_empty()
            && self.heap.code.valid;
        if save {
            self.core.scratch.clear();
            self.core.scratch.append_slice(&req[5..]);
            let (cap, valid) = gs_std_std::parse_int(&mut self.core.scratch[..], 10i64);
            let before = session_common::heap_table_bytes(&self.heap)
                .wrapping_add(bbp_rt::bytes_of(&self.core.templates[..]).len() as i64)
                .wrapping_add(jit::memory(&self.core.native));
            if !idle || !valid || cap <= 0 {
                return self.core.set_reply(TAG_REFUSE, b"Invalid fork boundary or capacity", before);
            }
            if application_fork::collection_bytes(&self.heap, self.core.floor)
                .wrapping_add(bbp_rt::bytes_of(&self.core.templates[..]).len() as i64)
                > self.core.grant.wrapping_sub(before)
            {
                return self.core.set_reply(TAG_REFUSE, b"Insufficient BBP fork collection share", before);
            }
            application_fork::collect(
                &mut self.heap,
                self.core.floor,
                self.core.entry,
                &mut self.core.lexicals,
                &mut self.core.templates,
            );
            self.core.drain_drops(&mut self.heap);
            let used = session_common::heap_table_bytes(&self.heap)
                .wrapping_add(bbp_rt::bytes_of(&self.core.templates[..]).len() as i64)
                .wrapping_add(jit::memory(&self.core.native));
            self.core.available = self.core.grant.wrapping_sub(used);
            if !self.heap.tokens.is_empty() {
                return self.core.set_reply(TAG_REFUSE, b"Live compiler tokens", used);
            }
            let room = self
                .core
                .grant
                .wrapping_sub(used)
                .wrapping_sub(262144i64)
                .wrapping_sub((8i64).wrapping_mul(self.heap.code.cold.len() as i64));
            self.core.reply_buf.clear();
            let grant_rem = self.core.grant.wrapping_sub(jit::memory(&self.core.native));
            let cap_lim = gs_std_std::min__i64(room, gs_std_std::min__i64(cap, 67108857i64));
            let ok = application_fork::encode(
                &self.heap,
                self.core.entry,
                self.core.lexicals,
                &self.core.templates[..],
                self.core.base,
                grant_rem,
                cap_lim,
                &mut self.core.reply_buf,
            );
            if !ok {
                return self.core.set_reply(TAG_REFUSE, b"Unsupported state or image too large", used);
            }
            return DirectReplyMeta {
                tag: TAG_FORK,
                used,
                timed_out: false,
            };
        }

        // RESTORE
        if !idle || self.core.restored || !self.heap.tokens.is_empty() {
            return self.core.fail_and_close_core(&mut self.heap, b"Unsafe BBP restore boundary");
        }
        source_vm::reset_loops(&mut self.core.loops);
        jit::trim_cache(&mut self.core.native);
        self.core.native.realm = -1i64;
        source_vm::clear_indexes(&mut self.heap, true);
        if !application_fork::install(
            &req[7..],
            &mut self.heap,
            self.core.entry,
            &mut self.core.lexicals,
            &mut self.core.templates,
            self.core.base,
            self.core.grant,
        ) {
            if self.heap.fault == Fault::MemoryLimit {
                return self.core.memory_and_close_core(&mut self.heap, b"Insufficient BBP restore share");
            }
            return self.core.fail_and_close_core(&mut self.heap, b"Invalid BBP project snapshot");
        }
        self.heap.buffer_grant = self.core.grant;
        let required = session_common::heap_table_bytes(&self.heap)
            .wrapping_add(bbp_rt::bytes_of(&self.core.templates[..]).len() as i64);
        application::enable_caches(&mut self.heap, self.core.grant.wrapping_sub(required));
        let live = session_common::heap_table_bytes(&self.heap)
            .wrapping_add(bbp_rt::bytes_of(&self.core.templates[..]).len() as i64);
        self.core.available = self.core.grant.wrapping_sub(live);
        self.core.restored = true;
        self.core.next_collection = live.wrapping_add(6291456i64);
        let ok = self.core.ok_null();
        self.core.set_reply(TAG_OK, ok, live)
    }

    fn start_and_run(&mut self, req: &[u8], is_export_cont: bool, max_ticks: i64) -> DirectReplyMeta {
        self.core.reply_buf.clear();
        source_vm::invalidate_loops(&mut self.core.loops);
        self.heap.work = 0i64;
        self.heap.fault = Fault::None;

        let mut job = Job {
            heap: &mut self.heap,
            frames: ArenaVec::new(),
            locals: ArenaVec::new(),
            operands: ArenaVec::new(),
            writes: ArenaVec::new(),
            status: Status::Ready,
            result: value::js_undefined(),
            handlers: ArenaVec::new(),
            fault: Fault::None,
            fault_pc: -1i64,
            fault_function: -1i64,
            fault_opcode: -1i64,
            thrown: false,
            lexicals: self.core.lexicals,
            steps: 0i64,
            claimed: false,
            registered: false,
            effects_enabled: true,
            effect_pending: false,
            effect_kind: -1i64,
            helpers_enabled: false,
            protected_nodes: 0i64,
            owned_nodes: 0i64,
            foreign: ArenaVec::new(),
            root_receiver: value::js_undefined(),
            gensym_prefix: ArenaVec::new(),
            gensym_next: 0i64,
            gensym_log: ArenaVec::new(),
            cancelling: false,
            detail: ArenaVec::new(),
            effect_args: [value::js_undefined(); 8],
            effect_count: 0i64,
            effect_frame: Frame::default(),
            cell_rows: ArenaVec::new(),
            cell_holder: 0i64,
            claims: 0i64,
            can_write_code: true,
            compiled_ops: 0i64,
            queue: core::mem::take(&mut self.core.pending_queue),
            queue_head: 0i64,
            draining: false,
            defer_jobs: self.core.defer_jobs_default,
            entry: value::js_undefined(),
            rejections: core::mem::take(&mut self.core.pending_rejections),
            rejection_head: 0i64,
            rejection_observer: self.core.entry,
            inline_calls: true,
            floor: Tops::default(),
            reclaimable: false,
            pack_arrays: false,
            logged_values: false,
            templates: ArenaVec::new(),
            aot_floor: 0i64,
            aot_exc: value::js_hole(),
        };
        job.templates.append_slice(&self.core.templates[..]);

        let (v, ok) = if is_export_cont {
            let mut empty = ArenaVec::new();
            application::next_request(job.heap, &mut empty, &mut self.core.pending, self.core.bin_wire)
        } else {
            let (v, ok) = application::parse_request(job.heap, req, self.core.bin_wire);
            if ok {
                self.core.pending = application::export_after(job.heap, v);
            }
            (v, ok)
        };
        if !ok {
            let mem = job.heap.fault == Fault::MemoryLimit;
            source_vm::retire(&mut job, false);
            if mem {
                return self.core.memory_and_close_core(&mut self.heap, b"JavaScript memory limit exceeded");
            }
            return self.core.fail_and_close_core(&mut self.heap, b"Invalid BBP request");
        }
        let (rk, is_drain_jobs) = {
            let slot = compiler_intrinsics::dense_slot(&*job.heap, v, 1i64);
            let drain = value::is_string(slot) && source_vm::key_is(job.heap, slot, b"drainJobs");
            (session_wire::reply_kind(job.heap, slot, self.core.compact), drain)
        };
        job.defer_jobs = self.core.defer_jobs_default && !is_drain_jobs;
        self.core.reply_kind = rk;

        let args = [v];
        if !source_vm::start(&mut job, self.core.entry, &args[..], value::js_undefined()) {
            application::message(&mut job, &mut self.core.reply_buf);
            source_vm::retire(&mut job, false);
            self.core.close_core(&mut self.heap);
            return DirectReplyMeta {
                tag: TAG_FAULT,
                used: 0,
                timed_out: false,
            };
        }
        job.floor = self.core.floor;
        if job.heap.buffer_end > (self.core.grant / 4i64) {
            job.heap.reclaim = true;
        }
        self.core.native.call_spare = self
            .core
            .grant
            .wrapping_sub(session_common::heap_table_bytes(&*job.heap))
            .wrapping_sub(bbp_rt::bytes_of(&job.templates[..]).len() as i64);

        self.core.run_job_ticks(job, max_ticks)
    }
}
