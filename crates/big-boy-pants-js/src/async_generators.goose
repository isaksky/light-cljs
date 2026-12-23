import std;
import .source_vm;
import .realm;
import .continuations;
import .export_schema;

namespace source;

// An async generator owns a FIFO of requests. Both the links and payloads
// are ordinary traced values, private to the VM. The generator's activation
// is the continuation at yield. The current request's promise separately
// owns the two frames parked at await, including the Resume catch boundary.
let request::Promise = 0;
let request::Argument = 1;
let request::Kind = 2;
let request::Next = 3;
let requests::Head = 0;
let requests::Tail = 1;
let async_resume_pc::AfterGetter = 5;

fn async_generator_method(b: Builtin) -> bool {
    return b == Builtin.AsyncGeneratorNext || b == Builtin.AsyncGeneratorThrow || b == Builtin.AsyncGeneratorReturn;
}
fn request_array(h: const Heap&, a: Value, len: i64) -> bool {
    if !a.is_object() { return false; }
    let n .= node(h, a.id());
    return n.kind == node_kind::Array && !n.initialized() && n.count == len && n.length == len;
}
// While a result's then getter runs the following request may be
// queued but not yet running. A parked await already owns its request.
fn ready_request(h: Heap&, head: Value) -> bool {
    if head.is_undefined() { return false; }
    if !request_array(h, head, 4) { h.fault = Fault.InvalidState; return false; }
    let p = slot(h, node(h, head.id()).start + request::Promise);
    if !is_promise(h, p) { h.fault = Fault.InvalidState; return false; }
    return promise_state(h, p.id()).activation == no_row();
}
fn start_async_resume(job: Job&, b: Builtin, g: Value, value: Value, base: i64) {
    let h .= job.heap;
    let p = new_promise(h); if h.fault != Fault.None { return; }
    if !g.is_object() || node(h, g.id()).kind != node_kind::Generator || !node(h, g.id()).value.is_object() {
        let e = error_object(h, fault_type(Fault.TypeError), error_code(Fault.TypeError), text(h, "not an async generator"));
        if h.fault == Fault.None { settle_promise(job, p.id(), e, true); deliver(job, p); }
        return;
    }
    if !writable(job, g.id()) { image_write(job, js_undefined(), "an async generator's queue"); return; }
    let queue = node(h, g.id()).value;
    if !request_array(h, queue, 2) || !writable(job, queue.id()) { h.fault = Fault.InvalidState; return; }
    let links = node(h, queue.id()).start;
    let tail = slot(h, links + requests::Tail);
    let kind: u8 = if b == Builtin.AsyncGeneratorNext { resume_kind::Next } else if b == Builtin.AsyncGeneratorThrow { resume_kind::Throw } else { resume_kind::Return };
    let item = new_array(h, [p, value, number(kind), js_undefined()]);
    if h.fault != Fault.None { return; }
    if tail.is_object() {
        if !request_array(h, tail, 4) || !writable(job, tail.id()) { h.fault = Fault.InvalidState; return; }
        let head = slot(h, links + requests::Head);
        let resume = node(h, g.id()).length != generator_state::Executing && ready_request(h, head);
        if h.fault != Fault.None { return; }
        if resume && job.frames.len >= h.limits.frames { h.fault = Fault.StackLimit; return; }
        set_slot(h, node(h, tail.id()).start + request::Next, item); set_slot(h, links + requests::Tail, item);
        if !resume { deliver(job, p); return; }
        // Reentry during Get starts the oldest queued request, but
        // returns the promise belonging to this call.
        job.frames.push(Frame { function: -1, pc: 0, local_base: job.locals.len, operand_base: base,
             callee: p, receiver: p, input: g, index: 1 });
        select_request(job, head);
        return;
    }
    if job.frames.len >= h.limits.frames { h.fault = Fault.StackLimit; return; }
    set_slot(h, links + requests::Head, item); set_slot(h, links + requests::Tail, item);
    job.frames.push(Frame { function: -1, pc: 0, local_base: job.locals.len, operand_base: base,
         callee: p, receiver: p, input: g, output: value, index: 1, native: Native.Resume { kind: kind } });
}

fn complete_request(job: Job&, frame: Frame, value: Value, rejected: bool, done: bool) {
    let h .= job.heap;
    let g = frame.input;
    let queue = node(h, g.id()).value;
    if !request_array(h, queue, 2) || !writable(job, queue.id()) { h.fault = Fault.InvalidState; return; }
    let links = node(h, queue.id()).start;
    let head = slot(h, links + requests::Head);
    if !request_array(h, head, 4) || !is_promise(h, frame.callee) { h.fault = Fault.InvalidState; return; }
    let row = node(h, head.id()).start;
    if slot(h, row + request::Promise) != frame.callee { h.fault = Fault.InvalidState; return; }
    if done { complete_generator(h, g.id()); }
    var result = js_undefined(); var getter = js_undefined();
    if rejected { settle_promise(job, frame.callee.id(), value, true); }
    else {
        result = iter_result(job, value, done);
        if h.fault != Fault.None { return; }
        getter = resolve_or_get(job, frame.callee, result);
    }
    if h.fault != Fault.None { return; }
    // Remove the completed request before Get. With an empty queue a
    // reentrant next() can immediately resume the suspended generator.
    let next = slot(h, row + request::Next);
    set_slot(h, links + requests::Head, next);
    if next.is_undefined() {
        set_slot(h, links + requests::Tail, js_undefined());
        if getter.is_object() {
            job.frames.pop();
            promise_getter(job, frame.callee, result, getter, frame.operand_base, frame.receiver);
        } else { finish_native(job, frame, frame.receiver); }
        return;
    }
    select_request(job, next);
    if h.fault == Fault.None && getter.is_object() {
        job.frames[job.frames.len - 1].pc = async_resume_pc::AfterGetter;
        promise_getter(job, frame.callee, result, getter, frame.operand_base, js_undefined());
    }
}
fn select_request(job: Job&, next: Value) {
    let h .= job.heap;
    if !request_array(h, next, 4) { h.fault = Fault.InvalidState; return; }
    let at = node(h, next.id()).start;
    let promise = slot(h, at + request::Promise); let kind = slot(h, at + request::Kind);
    if !is_promise(h, promise) || !kind.is_number() ||
        !(kind.num() == resume_kind::Next || kind.num() == resume_kind::Return || kind.num() == resume_kind::Throw) {
        h.fault = Fault.InvalidState; return;
    }
    let top = job.frames.len - 1;
    job.frames[top].pc = 0; job.frames[top].callee = promise; job.frames[top].output = slot(h, at + request::Argument);
    job.frames[top].native = Native.Resume { kind: kind.num() as u8 };
}

// pc 0 starts the head, pc 1 receives a yield or normal completion, pc 3
// receives an exception, pc 4 the awaited return of a closed generator,
// and AfterGetter discards the resolver's result before the next request.
fn async_resume_step(job: Job&, frame: Frame, kind: i64) {
    let h .= job.heap; let g = frame.input.id(); let at = job.frames.len - 1;
    if frame.pc == async_resume_pc::AfterGetter {
        if job.operands.len != frame.operand_base + 1 || !job.operands.pop().is_undefined() { h.fault = Fault.InvalidState; return; }
        // A reentrant call may have drained the queue or parked its
        // head at await. Only start a request that still needs a driver.
        let queue = node(h, g).value;
        if !request_array(h, queue, 2) { h.fault = Fault.InvalidState; return; }
        let head = slot(h, node(h, queue.id()).start + requests::Head);
        if ready_request(h, head) { job.frames[at].pc = 0; }
        else if h.fault == Fault.None { finish_native(job, frame, frame.receiver); }
        return;
    }
    if frame.pc == 0 {
        let state = node(h, g).length;
        if state == generator_state::Completed || state == generator_state::SuspendedStart && kind != resume_kind::Next {
            complete_generator(h, g);
            if kind == resume_kind::Return {
                job.frames[at].pc = 4;
                push_handler(job, at, HandlerKind.Catch, 3);
                if h.fault != Fault.None { return; }
                job.operands.push(frame.output);
                await_request(job, at, frame.callee, frame.receiver, 4);
                return;
            }
            complete_request(job, frame, if kind == resume_kind::Throw { frame.output } else { js_undefined() }, kind == resume_kind::Throw, true);
            return;
        }
        if state == generator_state::Executing || !writable(job, g) { h.fault = Fault.InvalidState; return; }
        let row = node(h, g).function;
        if !attach_fits(job, row, if state == generator_state::SuspendedYield { 2 } else { 0 }) { h.fault = Fault.StackLimit; return; }
        push_handler(job, at, HandlerKind.Catch, 3);
        if h.fault != Fault.None { return; }
        job.frames[at].pc = 1; node_mut(h, g).length = generator_state::Executing;
        if !attach(job, row) { return; }
        if state == generator_state::SuspendedYield { job.operands.push(frame.output); job.operands.push(number(kind)); }
        return;
    }
    if frame.pc != 3 {
        if !own(job, at, HandlerKind.Catch) { h.fault = Fault.InvalidState; return; }
        job.handlers.pop();
    }
    let value = job.operands.pop();
    complete_request(job, frame, value, frame.pc == 3, frame.pc != 1 || node(h, g).length != generator_state::SuspendedYield);
}
