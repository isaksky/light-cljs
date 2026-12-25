// Emitted from crates/big-boy-pants-js/src/continuations.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Cont {
    Activation {
        a: Activation,
    },
    Saved {
        h: SavedHandler,
    },
    Promise {
        p: PromiseState,
    },
    Reaction {
        r: Reaction,
    },
    Frame {
        f: SavedFrame,
    },
}
unsafe impl bbp_rt::Pod for Cont {}
impl bbp_rt::GooseDisplay for Cont {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Cont::Activation { .. } => b"Cont.Activation",
            Cont::Saved { .. } => b"Cont.Saved",
            Cont::Promise { .. } => b"Cont.Promise",
            Cont::Reaction { .. } => b"Cont.Reaction",
            Cont::Frame { .. } => b"Cont.Frame",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Activation {
    pub frames: u32,
    pub frame_count: u32,
    pub frame_capacity: u32,
    pub values: u32,
    pub locals: u32,
    pub operands: u32,
    pub capacity: u32,
    pub handlers: u32,
    pub handler_count: u32,
    pub handler_capacity: u32,
}
unsafe impl bbp_rt::Pod for Activation {}
impl Default for Activation {
    fn default() -> Self {
        Self {
            frames: 0u32,
            frame_count: 0u32,
            frame_capacity: 0u32,
            values: 0u32,
            locals: 0u32,
            operands: 0u32,
            capacity: 0u32,
            handlers: 0u32,
            handler_count: 0u32,
            handler_capacity: 0u32,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct SavedHandler {
    pub frame: u32,
    pub pc: i64,
    pub operands: u32,
    pub locals: u32,
    pub kind: crate::source_vm::HandlerKind,
    pub value: crate::value::Value,
}
unsafe impl bbp_rt::Pod for SavedHandler {}
impl Default for SavedHandler {
    fn default() -> Self {
        Self {
            frame: 0u32,
            pc: 0i64,
            operands: 0u32,
            locals: 0u32,
            kind: crate::source_vm::HandlerKind::Catch,
            value: crate::value::js_undefined(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct PromiseState {
    pub state: u8,
    pub result: crate::value::Value,
    pub first: u32,
    pub last: u32,
    pub activation: u32,
    pub handled: bool,
    pub notified: bool,
}
unsafe impl bbp_rt::Pod for PromiseState {}
impl Default for PromiseState {
    fn default() -> Self {
        Self {
            state: ((promise_status__Pending) as u8),
            result: crate::value::js_undefined(),
            first: 4294967295u32,
            last: 4294967295u32,
            activation: 4294967295u32,
            handled: false,
            notified: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Reaction {
    pub target: u32,
    pub resume: bool,
    pub next: u32,
    pub success: crate::value::Value,
    pub failure: crate::value::Value,
    pub mode: u8,
}
unsafe impl bbp_rt::Pod for Reaction {}
impl Default for Reaction {
    fn default() -> Self {
        Self {
            target: 0u32,
            resume: false,
            next: 4294967295u32,
            success: crate::value::js_undefined(),
            failure: crate::value::js_undefined(),
            mode: ((reaction_mode__Then) as u8),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct SavedFrame {
    pub function: u32,
    pub pc: u32,
    pub local_base: u32,
    pub operand_base: u32,
    pub argument_count: i64,
    pub index: i64,
    pub callee: crate::value::Value,
    pub receiver: crate::value::Value,
    pub input: crate::value::Value,
    pub output: crate::value::Value,
    pub native: crate::source_vm::Native,
}
unsafe impl bbp_rt::Pod for SavedFrame {}
impl Default for SavedFrame {
    fn default() -> Self {
        Self {
            function: 4294967295u32,
            pc: 0u32,
            local_base: 0u32,
            operand_base: 0u32,
            argument_count: 0i64,
            index: 0i64,
            callee: crate::value::js_undefined(),
            receiver: crate::value::js_undefined(),
            input: crate::value::js_undefined(),
            output: crate::value::js_undefined(),
            native: crate::source_vm::Native::None,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Task {
    pub target: u32,
    pub resume: bool,
    pub value: crate::value::Value,
    pub rejected: bool,
    pub thenable: u32,
    pub callback: crate::value::Value,
    pub mode: u8,
    pub position: u32,
}
unsafe impl bbp_rt::Pod for Task {}
impl Default for Task {
    fn default() -> Self {
        Self {
            target: 0u32,
            resume: false,
            value: crate::value::js_undefined(),
            rejected: false,
            thenable: 4294967295u32,
            callback: crate::value::js_undefined(),
            mode: ((reaction_mode__Then) as u8),
            position: 0u32,
        }
    }
}

pub const generator_state__SuspendedStart: i64 = 0i64;
pub const generator_state__SuspendedYield: i64 = 1i64;
pub const generator_state__Executing: i64 = 2i64;
pub const generator_state__Completed: i64 = 3i64;
pub const promise_status__Pending: i64 = 0i64;
pub const promise_status__Fulfilled: i64 = 1i64;
pub const promise_status__Rejected: i64 = 2i64;
pub const reaction_mode__Then: i64 = 0i64;
pub const reaction_mode__Finally: i64 = 1i64;
pub const reaction_mode__Capability: i64 = 2i64;
pub const reaction_mode__PreserveValue: i64 = 3i64;
pub const reaction_mode__PreserveError: i64 = 4i64;
pub const reaction_mode__All: i64 = 5i64;
pub const reaction_mode__AllSettled: i64 = 6i64;
pub const reaction_mode__Any: i64 = 7i64;

pub fn complete_generator(heap: &mut crate::source_vm::Heap, g: i64) {
    if (crate::source_vm::node(&*(heap), g).kind == 20i8) {
        crate::source_vm::node_mut(heap, g).length = 3u32;
    }
}

pub fn cont_row(heap: &crate::source_vm::Heap, r: i64) -> Cont {
    if ((r < 0i64) || (r >= ((heap.conts).len() as i64))) {
        bbp_rt::goose_abort(&(b"row is not in table conts" as &[u8])[..]);
    }
    return bbp_rt::idx_nobc(&(heap.conts)[..], (r) as usize);
}

pub fn drain_step(job: &mut crate::source_vm::Job<'_>) {
    
    if !(crate::source_vm::charge(job.heap, 1i64)) {
        { let _a0 = job.heap.fault; let _a1 = nowhere(); crate::source_vm::fail(job, _a0, _a1) };
        return;
    }
    if (job.steps >= job.heap.limits.steps) {
        { let _a2 = crate::source_vm::Fault::InstructionLimit; let _a3 = nowhere(); crate::source_vm::fail(job, _a2, _a3) };
        return;
    }
    job.steps = (job.steps).wrapping_add(1i64);
    if (job.queue_head >= ((job.queue).len() as i64)) {
        finish_jobs(job);
        return;
    }
    let mut t: Task = job.queue[(job.queue_head) as usize];
    job.queue_head = (job.queue_head).wrapping_add(1i64);
    if (job.queue_head == ((job.queue).len() as i64)) {
        (job.queue).clear();
        job.queue_head = 0i64;
    }
    if (crate::value::is_object(t.callback) || (t.mode == 2u8)) {
        crate::promises::start_promise_job(job, t);
    } else if !(t.resume) {
        if t.rejected {
            { let _a4 = ((t.target) as i64); let _a5 = t.value; settle_promise(job, _a4, _a5, true) };
        } else {
            { let _a6 = crate::value::object(((t.target) as i64)); let _a7 = t.value; let _a8 = ((job.operands).len() as i64); let _a9 = crate::value::js_undefined(); crate::promises::finish_resolution(job, _a6, _a7, _a8, _a9) };
        }
    } else if { let _a10 = (({ let _a11 = ((t.target) as i64); promise_state(&*(job.heap), _a11) }.activation) as i64); attach(job, _a10) } {
        if t.rejected {
            { let _a12 = t.value; let _a13 = job.frames[((((job.frames).len() as i64)).wrapping_sub(1i64)) as usize]; crate::source_vm::raise(job, _a12, _a13) };
        } else {
            { let _pv14 = t.value; (job.operands).push(_pv14) };
        }
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        { let _a15 = job.heap.fault; let _a16 = if (((job.frames).len() as i64) > 0i64) {
            bbp_rt::idx_nobc(&(job.frames)[..], ((((job.frames).len() as i64)).wrapping_sub(1i64)) as usize)
        } else { nowhere() }; crate::source_vm::fail(job, _a15, _a16) };
    }
}

pub fn nowhere() -> crate::source_vm::Frame {
    return crate::source_vm::Frame { function: -1i64, pc: -1i64, local_base: 0i64, operand_base: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::None, };
}

pub fn async_reject(job: &mut crate::source_vm::Job<'_>, mut h: crate::source_vm::Handler, mut value: crate::value::Value, mut frame: crate::source_vm::Frame) {
    { let _a0 = ((crate::value::id(h.value)) as i64); settle_promise(job, _a0, value, true) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        end_with_fault(job, frame);
        return;
    }
    leave_async(job, h);
    { let _a1 = h.value; crate::source_vm::deliver(job, _a1) };
}

pub fn settle_promise(job: &mut crate::source_vm::Job<'_>, p: i64, mut value: crate::value::Value, rejected: bool) {
    
    let mut s: PromiseState = promise_state(&*(job.heap), p);
    if (s.state != 0u8) {
        return;
    }
    if !(crate::source_vm::writable(&*(job), p)) {
        { let _a0 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a0, b"a promise's state" as &[u8]) };
        return;
    }
    let mut at: u32 = s.first;
    while ((at != crate::value::no_row()) && (job.heap.fault == crate::source_vm::Fault::None)) {
        let mut x: Reaction = reaction(&*(job.heap), ((at) as i64));
        offer_reaction(job, x, value, rejected);
        at = x.next;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    s.activation = crate::value::no_row();
    s.state = if rejected {
        2u8
    } else { 1u8 };
    s.result = value;
    s.first = crate::value::no_row();
    s.last = crate::value::no_row();
    set_promise_state(job.heap, p, s);
    if (rejected && !(s.handled)) {
        { let _pv1 = ((p) as u32); (job.rejections).push(_pv1) };
    }
}

pub fn promise_state(heap: &crate::source_vm::Heap, p: i64) -> PromiseState {
    return match { let _a0 = ((crate::source_vm::node(heap, p).function) as i64); cont_row(heap, _a0) } {
        Cont::Promise { p: x__p, } => {
            struct _Payload { p: PromiseState, }
            let x = _Payload { p: x__p, };
            x.p
        },
        _ => {
            bbp_rt::goose_abort(&(b"row is not a promise" as &[u8])[..]);
        },
    };
}

pub fn reaction(heap: &crate::source_vm::Heap, r: i64) -> Reaction {
    return match cont_row(heap, r) {
        Cont::Reaction { r: x__r, } => {
            struct _Payload { r: Reaction, }
            let x = _Payload { r: x__r, };
            x.r
        },
        _ => {
            bbp_rt::goose_abort(&(b"row is not a reaction" as &[u8])[..]);
        },
    };
}

pub fn offer_reaction(job: &mut crate::source_vm::Job<'_>, mut r: Reaction, mut value: crate::value::Value, rejected: bool) {
    if (r.mode >= 5u8) {
        { let _a0 = Task { target: r.target, resume: false, value: value, rejected: rejected, thenable: 4294967295u32, callback: r.success, mode: r.mode, position: ((crate::value::num(r.failure)) as u32), }; queue_task(job, _a0) };
    } else if (!(rejected) && (r.mode >= 3u8)) {
        { let _a1 = Task { target: r.target, resume: false, value: r.success, rejected: (r.mode == 4u8), thenable: 4294967295u32, callback: crate::value::js_undefined(), mode: 0u8, position: 0u32, }; queue_task(job, _a1) };
    } else {
        { let _a2 = Task { target: r.target, resume: r.resume, value: value, rejected: rejected, thenable: 4294967295u32, callback: if rejected {
            r.failure
        } else { r.success }, mode: r.mode, position: 0u32, }; queue_task(job, _a2) };
    }
}

pub fn queue_task(job: &mut crate::source_vm::Job<'_>, mut t: Task) {
    if ((((job.queue).len() as i64)).wrapping_sub(job.queue_head) >= job.heap.limits.conts) {
        crate::source_vm::memory(job.heap);
        return;
    }
    (job.queue).push(t);
}

pub fn set_promise_state(heap: &mut crate::source_vm::Heap, p: i64, mut s: PromiseState) {
    { let _a0 = ((crate::source_vm::node(&*(heap), p).function) as i64); let _a1 = Cont::Promise { p: s, }; set_cont(heap, _a0, _a1) };
}

pub fn set_cont(heap: &mut crate::source_vm::Heap, r: i64, mut c: Cont) {
    if ((r < 0i64) || (r >= ((heap.conts).len() as i64))) {
        bbp_rt::goose_abort(&(b"row is not in table conts" as &[u8])[..]);
    }
    heap.conts[(r) as usize] = c;
}

pub fn end_with_fault(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    let mut fault: crate::source_vm::Fault = job.heap.fault;
    job.heap.fault = crate::source_vm::Fault::None;
    if (fault != crate::source_vm::Fault::None) {
        crate::source_vm::terminate(job, fault, frame);
    }
}

pub fn leave_async(job: &mut crate::source_vm::Job<'_>, mut h: crate::source_vm::Handler) {
    let mut f: crate::source_vm::Frame = job.frames[(h.frame) as usize];
    { let _rn0 = (h.frame) as usize; (job.frames).truncate_checked(_rn0) };
    { let _rn1 = (f.local_base) as usize; (job.locals).truncate_checked(_rn1) };
    { let _rn2 = (f.operand_base) as usize; (job.operands).truncate_checked(_rn2) };
}

pub fn entry_done(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value) {
    if job.draining {
        return;
    }
    if job.defer_jobs {
        job.result = value;
        job.status = crate::vm::Status::Complete;
        return;
    }
    if (((job.queue_head >= ((job.queue).len() as i64)) && (((job.rejections).len() as i64) == 0i64)) && !(is_promise(&*(job.heap), value))) {
        job.result = value;
        job.status = crate::vm::Status::Complete;
        return;
    }
    job.draining = true;
    job.entry = value;
}

#[inline(always)]
pub fn is_promise(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return (crate::value::is_object(v) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) }.kind == 21i8));
}

pub fn finish_jobs(job: &mut crate::source_vm::Job<'_>) {
    
    let mut e: crate::value::Value = job.entry;
    let mut entry: i64 = if is_promise(&*(job.heap), e) {
        ((crate::value::id(e)) as i64)
    } else { -1i64 };
    while (job.rejection_head < ((job.rejections).len() as i64)) {
        let mut r: u32 = job.rejections[(job.rejection_head) as usize];
        job.rejection_head = (job.rejection_head).wrapping_add(1i64);
        if crate::value::is_object(job.rejection_observer) {
            let mut observed: PromiseState = promise_state(&*(job.heap), ((r) as i64));
            if (observed.handled == observed.notified) {
                observed.notified = !(observed.handled);
                set_promise_state(job.heap, ((r) as i64), observed);
                { let _a0 = job.rejection_observer; let _a1 = crate::value::js_undefined(); let _a2: [crate::value::Value; 3] = [crate::value::object(((r) as i64)), observed.result, crate::value::boolean(observed.handled)]; let _a3 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, _a0, _a1, &_a2[..], _a3, false) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    { let _a4 = job.heap.fault; let _a5 = nowhere(); crate::source_vm::fail(job, _a4, _a5) };
                }
                return;
            }
            continue;
        }
        if (((r) as i64) == entry) {
            continue;
        }
        let mut s: PromiseState = promise_state(&*(job.heap), ((r) as i64));
        if !(s.handled) {
            job.result = s.result;
            job.thrown = true;
            { let _a6 = crate::source_vm::Fault::UnhandledRejection; let _a7 = nowhere(); crate::source_vm::terminate(job, _a6, _a7) };
            return;
        }
    }
    if (entry < 0i64) {
        job.result = e;
        job.status = crate::vm::Status::Complete;
        return;
    }
    let mut s: PromiseState = promise_state(&*(job.heap), entry);
    if (s.state == 0u8) {
        { let _a8 = crate::source_vm::Fault::Unsettled; let _a9 = nowhere(); crate::source_vm::terminate(job, _a8, _a9) };
        return;
    }
    if (s.state == 2u8) {
        { let _a10 = s.result; let _a11 = nowhere(); crate::source_vm::uncaught(job, _a10, _a11) };
        return;
    }
    job.result = s.result;
    job.status = crate::vm::Status::Complete;
}

pub fn add_reaction(job: &mut crate::source_vm::Job<'_>, q: i64, target: u32, resume: bool, mut success: crate::value::Value, mut failure: crate::value::Value, mode: u8) {
    let mut item: Reaction = Reaction { target: target, resume: resume, next: 4294967295u32, success: success, failure: failure, mode: mode, };
    
    let mut s: PromiseState = promise_state(&*(job.heap), q);
    if (s.state != 0u8) {
        if ((s.state == 2u8) && !(s.handled)) {
            if !(crate::source_vm::writable(&*(job), q)) {
                { let _a0 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a0, b"a promise's state" as &[u8]) };
                return;
            }
            s.handled = true;
            set_promise_state(job.heap, q, s);
            if s.notified {
                { let _pv1 = ((q) as u32); (job.rejections).push(_pv1) };
            }
        }
        { let _a2 = s.result; let _a3 = (s.state == 2u8); offer_reaction(job, item, _a2, _a3) };
        return;
    }
    if !(crate::source_vm::writable(&*(job), q)) {
        { let _a4 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a4, b"a promise's state" as &[u8]) };
        return;
    }
    let mut row: i64 = { let _a5 = Cont::Reaction { r: item, }; add_conts(job.heap, _a5, 1i64) };
    if (row < 0i64) {
        return;
    }
    if (s.last != crate::value::no_row()) {
        let mut last: Reaction = { let _a6 = ((s.last) as i64); reaction(&*(job.heap), _a6) };
        last.next = ((row) as u32);
        { let _a7 = ((s.last) as i64); let _a8 = Cont::Reaction { r: last, }; set_cont(job.heap, _a7, _a8) };
    } else {
        s.first = ((row) as u32);
    }
    s.last = ((row) as u32);
    s.handled = true;
    set_promise_state(job.heap, q, s);
}

pub fn add_conts(heap: &mut crate::source_vm::Heap, mut fill: Cont, count: i64) -> i64 {
    if !({ let _a0 = ((heap.conts).len() as i64); let _a1 = heap.image.conts; let _a2 = heap.limits.conts; crate::source_vm::room(heap, _a0, _a1, _a2, 6u8, count) }) {
        return -1i64;
    }
    let mut at: i64 = ((heap.conts).len() as i64);
    for i in 0i64..(count) {
        (heap.conts).push(fill);
    }
    return at;
}

pub fn attach(job: &mut crate::source_vm::Job<'_>, row: i64) -> bool {
    return attach_run(job, row, true);
}

pub fn attach_run(job: &mut crate::source_vm::Job<'_>, row: i64, charged: bool) -> bool {
    
    let mut a: Activation = activation(&*(job.heap), row);
    let mut n: i64 = (((a.locals).wrapping_add(a.operands)) as i64);
    if !(attach_fits(&*(job), row, 0i64)) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return false;
    }
    if (charged && !({ let _a0 = (((a.frame_count) as i64)).wrapping_add(n); crate::source_vm::charge(job.heap, _a0) })) {
        return false;
    }
    let mut lb: i64 = ((job.locals).len() as i64);
    let mut ob: i64 = ((job.operands).len() as i64);
    let mut fb: i64 = ((job.frames).len() as i64);
    for i in 0u32..(a.locals) {
        { let _pv1 = { let _a2 = (((a.values).wrapping_add(i)) as i64); crate::source_vm::slot(&*(job.heap), _a2) }; (job.locals).push(_pv1) };
    }
    for i in 0u32..(a.operands) {
        { let _pv3 = { let _a4 = ((((a.values).wrapping_add(a.locals)).wrapping_add(i)) as i64); crate::source_vm::slot(&*(job.heap), _a4) }; (job.operands).push(_pv3) };
    }
    for i in 0u32..(a.frame_count) {
        let mut f: SavedFrame = { let _a5 = (((a.frames).wrapping_add(i)) as i64); saved_frame(&*(job.heap), _a5) };
        { let _pv6 = crate::source_vm::Frame { function: if (f.function == crate::value::no_row()) {
            -1i64
        } else { ((f.function) as i64) }, pc: ((f.pc) as i64), local_base: (lb).wrapping_add(((f.local_base) as i64)), operand_base: (ob).wrapping_add(((f.operand_base) as i64)), callee: f.callee, receiver: f.receiver, argument_count: f.argument_count, input: f.input, output: f.output, index: f.index, native: f.native, }; (job.frames).push(_pv6) };
    }
    for i in 0u32..(a.handler_count) {
        match { let _a7 = (((a.handlers).wrapping_add(i)) as i64); cont_row(&*(job.heap), _a7) } {
            Cont::Saved { h: s__h, } => {
                struct _Payload { h: SavedHandler, }
                let s = _Payload { h: s__h, };
                {
                    { let _pv8 = crate::source_vm::Handler { frame: (fb).wrapping_add(((s.h.frame) as i64)), pc: s.h.pc, operands: (ob).wrapping_add(((s.h.operands) as i64)), locals: (lb).wrapping_add(((s.h.locals) as i64)), kind: s.h.kind, value: s.h.value, }; (job.handlers).push(_pv8) };
                }
            },
            _ => {
                bbp_rt::goose_abort(&(b"row is not a saved handler" as &[u8])[..]);
            },
        }
    }
    return true;
}

pub fn activation(heap: &crate::source_vm::Heap, r: i64) -> Activation {
    return match cont_row(heap, r) {
        Cont::Activation { a: x__a, } => {
            struct _Payload { a: Activation, }
            let x = _Payload { a: x__a, };
            x.a
        },
        _ => {
            bbp_rt::goose_abort(&(b"row is not an activation" as &[u8])[..]);
        },
    };
}

pub fn attach_fits(job: &crate::source_vm::Job<'_>, row: i64, extra: i64) -> bool {
    
    let mut a: Activation = activation(&*(job.heap), row);
    let mut n: i64 = ((a.locals) as i64);
    let mut m: i64 = ((a.operands) as i64);
    let mut need: i64 = ((n).wrapping_add(m)).wrapping_add(extra);
    let mut frames: i64 = ((a.frame_count) as i64);
    let mut handlers: i64 = ((a.handler_count) as i64);
    return (((frames <= (job.heap.limits.frames).wrapping_sub(((job.frames).len() as i64))) && (need <= ((job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))).wrapping_sub(((job.operands).len() as i64)))) && (handlers <= (job.heap.limits.stack).wrapping_sub(((job.handlers).len() as i64))));
}

pub fn saved_frame(heap: &crate::source_vm::Heap, r: i64) -> SavedFrame {
    return match cont_row(heap, r) {
        Cont::Frame { f: x__f, } => {
            struct _Payload { f: SavedFrame, }
            let x = _Payload { f: x__f, };
            x.f
        },
        _ => {
            bbp_rt::goose_abort(&(b"row is not a saved frame" as &[u8])[..]);
        },
    };
}

pub fn new_promise(heap: &mut crate::source_vm::Heap) -> crate::value::Value {
    if !(crate::source_vm::nodes_fit(&*(heap), 1i64)) {
        crate::source_vm::memory(heap);
        return crate::value::js_undefined();
    }
    let mut row: i64 = { let _a0 = Cont::Promise { p: PromiseState { state: 0u8, result: crate::value::js_undefined(), first: 4294967295u32, last: 4294967295u32, activation: 4294967295u32, handled: false, notified: false, }, }; add_conts(heap, _a0, 1i64) };
    if (row < 0i64) {
        return crate::value::js_undefined();
    }
    return { let _a1 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 21i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: ((row) as u32), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(crate::realm::promise_prototype_row())); crate::source_vm::allocate(heap, _a1) };
}

pub fn unsupported_detail(job: &mut crate::source_vm::Job<'_>, what: &[u8]) {
    (job.detail).clear();
    for &c in (what)[..].iter() {
        (job.detail).push(((c) as u16));
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        job.heap.fault = crate::source_vm::Fault::UnsupportedOperand;
    }
}

pub fn generator_method(mut b: crate::realm::Builtin) -> bool {
    return (((crate::async_generators::async_generator_method(b) || (b == crate::realm::Builtin::GeneratorPrototypeNext)) || (b == crate::realm::Builtin::GeneratorPrototypeReturn)) || (b == crate::realm::Builtin::GeneratorPrototypeThrow));
}

pub fn start_resume(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, mut v: crate::value::Value, base: i64) {
    
    (job.operands).truncate_checked((base) as usize);
    if crate::async_generators::async_generator_method(b) {
        crate::async_generators::start_async_resume(job, b, receiver, v, base);
        return;
    }
    if ((!(crate::value::is_object(receiver)) || ({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 20i8)) || crate::value::is_object({ let _a1 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value)) {
        crate::realm::type_error(job, b"not a generator" as &[u8]);
        return;
    }
    if ({ let _a2 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.length == 2u32) {
        crate::realm::type_error(job, b"cannot invoke a running generator" as &[u8]);
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    let mut kind: u8 = if (b == crate::realm::Builtin::GeneratorPrototypeNext) {
        0u8
    } else if (b == crate::realm::Builtin::GeneratorPrototypeReturn) {
        1u8
    } else { 2u8 };
    { let _pv3 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: receiver, argument_count: 0i64, input: receiver, output: v, index: 0i64, native: crate::source_vm::Native::Resume { kind: kind, }, }; (job.frames).push(_pv3) };
}

pub fn iter_result(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value, done: bool) -> crate::value::Value {
    
    let mut o: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) };
    if (((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a1 = ((crate::value::id(o)) as i64); let _a2 = crate::source_vm::attrs_data(); crate::realm::realm_value(job.heap, _a1, b"value" as &[u8], value, _a2) })) || !({ let _a3 = ((crate::value::id(o)) as i64); let _a4 = crate::value::boolean(done); let _a5 = crate::source_vm::attrs_data(); crate::realm::realm_value(job.heap, _a3, b"done" as &[u8], _a4, _a5) })) {
        return crate::value::js_undefined();
    }
    return o;
}

pub fn resume_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut g: i64 = ((crate::value::id(frame.input)) as i64);
    let mut kind: i64 = match frame.native {
        crate::source_vm::Native::Resume { kind: r__kind, } => {
            struct _Payload { kind: u8, }
            let r = _Payload { kind: r__kind, };
            ((r.kind) as i64)
        },
        _ => 0i64,
    };
    if (frame.index == 1i64) {
        crate::async_generators::async_resume_step(job, frame, kind);
        return;
    }
    if (frame.pc == 0i64) {
        let mut state: u32 = crate::source_vm::node(&*(job.heap), g).length;
        if (state == 2u32) {
            crate::realm::type_error(job, b"cannot invoke a running generator" as &[u8]);
            return;
        }
        if !(crate::source_vm::writable(&*(job), g)) {
            { let _a0 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a0, b"a generator's state" as &[u8]) };
            return;
        }
        if ((state == 0u32) && (kind != 0i64)) {
            complete_generator(job.heap, g);
            state = 3u32;
        }
        if (state == 3u32) {
            if (kind == 2i64) {
                { let _a1 = frame.output; crate::source_vm::raise(job, _a1, frame) };
                return;
            }
            let mut r: crate::value::Value = { let _a2 = if (kind == 1i64) {
                frame.output
            } else { crate::value::js_undefined() }; iter_result(job, _a2, true) };
            if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::source_vm::finish_native(job, frame, r);
            }
            return;
        }
        if !({ let _a3 = ((crate::source_vm::node(&*(job.heap), g).function) as i64); let _a4 = if (state == 1u32) {
            2i64
        } else { 0i64 }; attach_fits(&*(job), _a3, _a4) }) {
            (job.frames).pop_checked();
            { let _rn5 = (frame.operand_base) as usize; (job.operands).truncate_checked(_rn5) };
            job.heap.fault = crate::source_vm::Fault::StackLimit;
            return;
        }
        crate::source_vm::node_mut(job.heap, g).length = 2u32;
        job.frames[(at) as usize].pc = 1i64;
        if !({ let _a6 = ((crate::source_vm::node(&*(job.heap), g).function) as i64); attach(job, _a6) }) {
            return;
        }
        if (state == 1u32) {
            { let _pv7 = frame.output; (job.operands).push(_pv7) };
            { let _pv8 = crate::value::number(((kind) as f64)); (job.operands).push(_pv8) };
        }
        return;
    }
    let mut value: crate::value::Value = (job.operands).pop_checked();
    if (frame.pc == 2i64) {
        if !(crate::value::is_object(value)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        crate::source_vm::finish_native(job, frame, value);
        return;
    }
    let mut done: bool = (crate::source_vm::node(&*(job.heap), g).length != 1u32);
    if done {
        complete_generator(job.heap, g);
    }
    let mut r: crate::value::Value = iter_result(job, value, done);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::finish_native(job, frame, r);
    }
}

pub fn await_request(job: &mut crate::source_vm::Job<'_>, top: i64, mut p: crate::value::Value, mut result: crate::value::Value, at: i64) {
    
    if !(is_promise(&*(job.heap), p)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut v: crate::value::Value = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize];
    let mut q: crate::value::Value = v;
    let mut getter: crate::value::Value = crate::value::js_undefined();
    if !(is_promise(&*(job.heap), v)) {
        q = new_promise(job.heap);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        getter = crate::promises::resolve_or_get(job, q, v);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
    }
    if !(conts_fit(&*(job.heap), 1i64)) {
        crate::source_vm::memory(job.heap);
        return;
    }
    let mut qs: PromiseState = { let _a0 = ((crate::value::id(q)) as i64); promise_state(&*(job.heap), _a0) };
    if (((qs.state == 0u8) || ((qs.state == 2u8) && !(qs.handled))) && !({ let _a1 = ((crate::value::id(q)) as i64); crate::source_vm::writable(&*(job), _a1) })) {
        { let _a2 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a2, b"a promise's state" as &[u8]) };
        return;
    }
    (job.operands).pop_checked();
    let mut row: i64 = { let _a3 = reuse_row({ let _a4 = ((crate::value::id(p)) as i64); promise_state(&*(job.heap), _a4) }.activation); detach(job, top, _a3) };
    if (row < 0i64) {
        (job.operands).push(v);
        return;
    }
    let mut s: PromiseState = { let _a5 = ((crate::value::id(p)) as i64); promise_state(&*(job.heap), _a5) };
    s.activation = ((row) as u32);
    { let _a6 = ((crate::value::id(p)) as i64); set_promise_state(job.heap, _a6, s) };
    { let _a7 = ((crate::value::id(q)) as i64); let _a8 = crate::value::id(p); let _a9 = crate::value::js_undefined(); let _a10 = crate::value::js_undefined(); add_reaction(job, _a7, _a8, true, _a9, _a10, 0u8) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        { let _a11 = frame_at_row(&*(job), row, at); end_with_fault(job, _a11) };
        return;
    }
    if crate::value::is_object(getter) {
        { let _a12 = ((job.operands).len() as i64); crate::promises::promise_getter(job, q, v, getter, _a12, result) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            { let _a13 = job.heap.fault; let _a14 = frame_at_row(&*(job), row, at); crate::source_vm::fail(job, _a13, _a14) };
        }
    } else {
        crate::source_vm::deliver(job, result);
    }
}

pub fn conts_fit(heap: &crate::source_vm::Heap, count: i64) -> bool {
    return ((count >= 0i64) && (count <= (heap.limits.conts).wrapping_sub((((heap.conts).len() as i64)).wrapping_sub(heap.image.conts))));
}

#[inline(always)]
pub const fn reuse_row(r: u32) -> i64 {
    return if (r == crate::value::no_row()) {
        -1i64
    } else { ((r) as i64) };
}

pub fn detach(job: &mut crate::source_vm::Job<'_>, top: i64, reuse: i64) -> i64 {
    return detach_run(job, top, reuse, true);
}

pub fn detach_run(job: &mut crate::source_vm::Job<'_>, from: i64, reuse: i64, charged: bool) -> i64 {
    
    let mut nf: i64 = (((job.frames).len() as i64)).wrapping_sub(from);
    if ((from < 0i64) || (nf < 0i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return -1i64;
    }
    let mut lb: i64 = if (nf > 0i64) {
        job.frames[(from) as usize].local_base
    } else { ((job.locals).len() as i64) };
    let mut ob: i64 = if (nf > 0i64) {
        job.frames[(from) as usize].operand_base
    } else { ((job.operands).len() as i64) };
    if ((from == 0i64) && ((lb != 0i64) || (ob != 0i64))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return -1i64;
    }
    let mut nl: i64 = (((job.locals).len() as i64)).wrapping_sub(lb);
    let mut no: i64 = (((job.operands).len() as i64)).wrapping_sub(ob);
    let mut hb: i64 = ((job.handlers).len() as i64);
    while ((hb > 0i64) && (job.handlers[((hb).wrapping_sub(1i64)) as usize].frame >= from)) {
        hb = (hb).wrapping_sub(1i64);
    }
    let mut nh: i64 = (((job.handlers).len() as i64)).wrapping_sub(hb);
    for &v in (&mut (job.locals)[(lb) as usize..])[..].iter() {
        if crate::value::is_hole(v) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return -1i64;
        }
    }
    for &v in (&mut (job.operands)[(ob) as usize..])[..].iter() {
        if crate::value::is_hole(v) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return -1i64;
        }
    }
    for &f in (&mut (job.frames)[(from) as usize..])[..].iter() {
        if (((f.pc < 0i64) || (f.local_base < lb)) || (f.operand_base < ob)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return -1i64;
        }
    }
    let mut a: Activation = Activation { frames: crate::value::no_row(), frame_count: ((nf) as u32), frame_capacity: 0u32, values: 0u32, locals: ((nl) as u32), operands: ((no) as u32), capacity: 0u32, handlers: crate::value::no_row(), handler_count: ((nh) as u32), handler_capacity: 0u32, };
    if (reuse >= 0i64) {
        let mut old: Activation = activation(&*(job.heap), reuse);
        a.frames = old.frames;
        a.frame_capacity = old.frame_capacity;
        a.values = old.values;
        a.capacity = old.capacity;
        a.handlers = old.handlers;
        a.handler_capacity = old.handler_capacity;
    }
    let mut frames: i64 = if (((a.frame_capacity) as i64) >= nf) {
        0i64
    } else { crate::gs_std_std::max__i64(nf, (2i64).wrapping_mul(((a.frame_capacity) as i64))) };
    let mut values: i64 = if (((a.capacity) as i64) >= (nl).wrapping_add(no)) {
        0i64
    } else { crate::gs_std_std::max__i64((nl).wrapping_add(no), (2i64).wrapping_mul(((a.capacity) as i64))) };
    let mut handlers: i64 = if (((a.handler_capacity) as i64) >= nh) {
        0i64
    } else { crate::gs_std_std::max__i64(nh, (2i64).wrapping_mul(((a.handler_capacity) as i64))) };
    let mut rows: i64 = ((frames).wrapping_add(handlers)).wrapping_add(if (reuse >= 0i64) {
        0i64
    } else { 1i64 });
    if (!(crate::source_vm::values_fit(&*(job.heap), values)) || !(conts_fit(&*(job.heap), rows))) {
        crate::source_vm::memory(job.heap);
        return -1i64;
    }
    if (charged && !({ let _a0 = (((nf).wrapping_add(nl)).wrapping_add(no)).wrapping_add(nh); crate::source_vm::charge(job.heap, _a0) })) {
        return -1i64;
    }
    if (frames > 0i64) {
        a.frames = (({ let _a1 = Cont::Frame { f: SavedFrame { function: 4294967295u32, pc: 0u32, local_base: 0u32, operand_base: 0u32, argument_count: 0i64, index: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), input: crate::value::js_undefined(), output: crate::value::js_undefined(), native: crate::source_vm::Native::None, }, }; add_conts(job.heap, _a1, frames) }) as u32);
        a.frame_capacity = ((frames) as u32);
    }
    if (values > 0i64) {
        a.values = (({ let _a2 = crate::value::js_undefined(); crate::source_vm::add_values(job.heap, &[], values, _a2) }) as u32);
        a.capacity = ((values) as u32);
    }
    if (handlers > 0i64) {
        a.handlers = (({ let _a3 = Cont::Saved { h: SavedHandler { frame: 0u32, pc: 0i64, operands: 0u32, locals: 0u32, kind: crate::source_vm::HandlerKind::Catch, value: crate::value::js_undefined(), }, }; add_conts(job.heap, _a3, handlers) }) as u32);
        a.handler_capacity = ((handlers) as u32);
    }
    for i in 0i64..(nf) {
        let mut f: crate::source_vm::Frame = job.frames[((from).wrapping_add(i)) as usize];
        { let _a4 = (((a.frames) as i64)).wrapping_add(i); let _a5 = Cont::Frame { f: SavedFrame { function: if (f.function < 0i64) {
            crate::value::no_row()
        } else { ((f.function) as u32) }, pc: ((f.pc) as u32), local_base: (((f.local_base).wrapping_sub(lb)) as u32), operand_base: (((f.operand_base).wrapping_sub(ob)) as u32), argument_count: f.argument_count, index: f.index, callee: f.callee, receiver: f.receiver, input: f.input, output: f.output, native: f.native, }, }; set_cont(job.heap, _a4, _a5) };
    }
    for i in 0i64..(nl) {
        { let _a6 = (((a.values) as i64)).wrapping_add(i); let _a7 = job.locals[((lb).wrapping_add(i)) as usize]; crate::source_vm::set_slot(job.heap, _a6, _a7) };
    }
    for i in 0i64..(no) {
        { let _a8 = ((((a.values) as i64)).wrapping_add(nl)).wrapping_add(i); let _a9 = job.operands[((ob).wrapping_add(i)) as usize]; crate::source_vm::set_slot(job.heap, _a8, _a9) };
    }
    for i in 0i64..(nh) {
        let mut h: crate::source_vm::Handler = job.handlers[((hb).wrapping_add(i)) as usize];
        { let _a10 = (((a.handlers) as i64)).wrapping_add(i); let _a11 = Cont::Saved { h: SavedHandler { frame: (((h.frame).wrapping_sub(from)) as u32), pc: h.pc, operands: (((h.operands).wrapping_sub(ob)) as u32), locals: (((h.locals).wrapping_sub(lb)) as u32), kind: h.kind, value: h.value, }, }; set_cont(job.heap, _a10, _a11) };
    }
    let mut row: i64 = reuse;
    if (reuse >= 0i64) {
        { let _a12 = Cont::Activation { a: a, }; set_cont(job.heap, reuse, _a12) };
    } else {
        row = { let _a13 = Cont::Activation { a: a, }; add_conts(job.heap, _a13, 1i64) };
    }
    (job.frames).truncate_checked((from) as usize);
    (job.locals).truncate_checked((lb) as usize);
    (job.operands).truncate_checked((ob) as usize);
    (job.handlers).truncate_checked((hb) as usize);
    return row;
}

pub fn frame_at_row(job: &crate::source_vm::Job<'_>, row: i64, at: i64) -> crate::source_vm::Frame {
    let mut f: SavedFrame = { let _a0 = ((activation(&*(job.heap), row).frames) as i64); saved_frame(&*(job.heap), _a0) };
    return crate::source_vm::Frame { function: if (f.function == crate::value::no_row()) {
        -1i64
    } else { ((f.function) as i64) }, pc: at, local_base: 0i64, operand_base: 0i64, callee: f.callee, receiver: f.receiver, argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::None, };
}

pub fn async_return(job: &mut crate::source_vm::Job<'_>, mut h: crate::source_vm::Handler, mut value: crate::value::Value, mut frame: crate::source_vm::Frame) {
    leave_async(job, h);
    { let _a0 = h.value; let _a1 = ((job.operands).len() as i64); let _a2 = h.value; crate::promises::finish_resolution(job, _a0, value, _a1, _a2) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        { let _a3 = job.heap.fault; crate::source_vm::fail(job, _a3, frame) };
    }
}

pub fn async_start(job: &mut crate::source_vm::Job<'_>, top: i64) {
    
    let mut p: crate::value::Value = new_promise(job.heap);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    { let _a0 = crate::source_vm::HandlerKind::Async; let _a1 = job.frames[(top) as usize].pc; crate::source_vm::push_handler(job, top, _a0, _a1) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        { let _ix2 = ((((job.handlers).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs3 = p; job.handlers[_ix2].value = _rhs3; }
    }
}

pub fn initial_yield(job: &mut crate::source_vm::Job<'_>, top: i64, at: i64) {
    
    let mut proto: crate::value::Value = { let _a0 = job.frames[(top) as usize].callee; generator_prototype_of(job, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut queue: crate::value::Value = if job.heap.code.functions[(job.frames[(top) as usize].function) as usize].asynchronous {
        { let _a1: [crate::value::Value; 2] = [crate::value::js_undefined(), crate::value::js_undefined()]; crate::regexp_object::new_array(job.heap, &_a1[..]) }
    } else { crate::value::js_undefined() };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut g: crate::value::Value = { let _a2 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 20i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: crate::value::no_row(), length: 0u32, start: 0u32, count: 0u32, value: queue, namespace_value: crate::value::js_null(), }, crate::source_vm::compact_link(proto)); crate::source_vm::allocate(job.heap, _a2) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut row: i64 = detach(job, top, -1i64);
    if (row < 0i64) {
        return;
    }
    { let _a3 = ((crate::value::id(g)) as i64); crate::source_vm::node_mut(job.heap, _a3) }.function = ((row) as u32);
    crate::source_vm::deliver(job, g);
}

pub fn generator_prototype_of(job: &mut crate::source_vm::Job<'_>, mut callee: crate::value::Value) -> crate::value::Value {
    let mut async_gen: bool = job.heap.code.functions[({ let _a0 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.function) as usize].asynchronous;
    return { let _a1 = crate::value::object(if async_gen {
        crate::realm::async_generator_row()
    } else { crate::realm::generator_prototype_row() }); crate::source_vm::prototype_from_constructor(job, callee, _a1, b"a generator function's prototype getter" as &[u8]) };
}

pub fn generator_yield(job: &mut crate::source_vm::Job<'_>, top: i64, at: i64, delegated: bool) {
    
    if job.cancelling {
        { let _a0 = crate::source_vm::frame_at(&*(job), top, at); crate::source_vm::unwind_cancel(job, _a0) };
        return;
    }
    let mut resumed: bool = false;
    if (top > 0i64) {
        resumed = match job.frames[((top).wrapping_sub(1i64)) as usize].native {
            crate::source_vm::Native::Resume { .. } => true,
            _ => false,
        };
    }
    if !(resumed) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut g: i64 = ((crate::value::id(job.frames[((top).wrapping_sub(1i64)) as usize].input)) as i64);
    let mut value: crate::value::Value = (job.operands).pop_checked();
    let mut row: i64 = { let _a1 = ((crate::source_vm::node(&*(job.heap), g).function) as i64); detach(job, top, _a1) };
    if (row < 0i64) {
        (job.operands).push(value);
        return;
    }
    crate::source_vm::node_mut(job.heap, g).function = ((row) as u32);
    crate::source_vm::node_mut(job.heap, g).length = 1u32;
    if delegated {
        { let _ix2 = ((top).wrapping_sub(1i64)) as usize; let _rhs3 = 2i64; job.frames[_ix2].pc = _rhs3; }
    }
    (job.operands).push(value);
}

pub fn await_value(job: &mut crate::source_vm::Job<'_>, top: i64, at: i64) {
    
    if job.cancelling {
        { let _a0 = crate::source_vm::frame_at(&*(job), top, at); crate::source_vm::unwind_cancel(job, _a0) };
        return;
    }
    let mut i: i64 = async_handler(&*(job), top);
    if (i >= 0i64) {
        let mut p: crate::value::Value = job.handlers[(i) as usize].value;
        await_request(job, top, p, p, at);
        return;
    }
    if (((top > 0i64) && (job.frames[((top).wrapping_sub(1i64)) as usize].index == 1i64)) && match job.frames[((top).wrapping_sub(1i64)) as usize].native {
        crate::source_vm::Native::Resume { .. } => true,
        _ => false,
    }) {
        let mut frame: crate::source_vm::Frame = job.frames[((top).wrapping_sub(1i64)) as usize];
        { let _a1 = (top).wrapping_sub(1i64); let _a2 = frame.callee; let _a3 = frame.receiver; await_request(job, _a1, _a2, _a3, at) };
        return;
    }
    job.heap.fault = crate::source_vm::Fault::InvalidState;
}

pub fn async_handler(job: &crate::source_vm::Job<'_>, top: i64) -> i64 {
    let mut i: i64 = (((job.handlers).len() as i64)).wrapping_sub(1i64);
    while ((i >= 0i64) && (job.handlers[(i) as usize].frame == top)) {
        if (job.handlers[(i) as usize].kind == crate::source_vm::HandlerKind::Async) {
            return i;
        }
        i = (i).wrapping_sub(1i64);
    }
    return -1i64;
}

