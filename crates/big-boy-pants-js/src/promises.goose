import std;
import .source_vm;
import .continuations;
import .function_calls;
import .object_statics;
import .regexp_object;
import .realm;

namespace source;

// The only ways back into JavaScript here are VM frames, so an executor,
// thenable or handler can suspend on an ordinary compiler service. Pending
// reactions live on their promise. Only runnable reactions enter the FIFO.
let promise_pc::Returned = 0;
let promise_pc::Thrown = 1;
let promise_pc::Iterator = 2;
let promise_pc::Result = 3;
let promise_pc::Done = 4;
let promise_pc::Item = 5;
let promise_pc::Resolved = 6;
let promise_pc::Begin = 7;
let promise_pc::ThenProperty = 8;
let promise_pc::CatchResult = 9;
let promise_pc::Constructor = 10;
let promise_pc::Species = 11;
let promise_pc::Constructed = 12;
let promise_pc::StaticResult = 13;

fn promise_builtin(b: Builtin) -> bool {
    return match b {
        Promise, PromiseResolve, PromiseReject, PromiseThen, PromiseCatch,
        PromiseFinally, CaptureCapability, ResolveCapability, RejectCapability, PromiseAll, PromiseRace,
        PromiseAllSettled, PromiseAny, PromiseWithResolvers, PromiseTry => true,
        _ => false,
    };
}

// A resolving pair shares one private box. Consuming the capability clears
// its target *before* inspecting the thenable, even if adoption stays pending.
fn resolver(heap: Heap&, box: Value, reject: bool) -> Value {
    let b = if reject { Builtin.RejectCapability } else { Builtin.ResolveCapability };
    return capability_function(heap, box, b);
}
fn capability_function(heap: Heap&, box: Value, b: Builtin) -> Value {
    let target = allocate(heap, Node { kind: node_kind::Builtin, function: code(b) });
    if heap.fault != Fault.None { return js_undefined(); }
    let fun = allocate(heap, Node { kind: node_kind::BoundFunction, value: target, namespace_value: box });
    if heap.fault != Fault.None { return js_undefined(); }
    if !realm_value(heap, fun.id(), "length", number(if b == Builtin.CaptureCapability { 2 } else { 1 }), attr_configurable()) ||
        !realm_value(heap, fun.id(), "name", key_named(heap, ""), attr_configurable()) {
        if heap.fault == Fault.None { memory(heap); }
        return js_undefined();
    }
    return fun;
}
fn use_capability(job: Job&, box: Value) -> Value {
    let heap .= job.heap;
    if !box.is_object() || node(heap, box.id()).kind != node_kind::Object {
        heap.fault = Fault.InvalidState;
        return js_undefined();
    }
    let p = node(heap, box.id()).value;
    if p.is_undefined() { return p; }
    if !is_promise(heap, p) { heap.fault = Fault.InvalidState; return js_undefined(); }
    if !writable(job, box.id()) { image_write(job, js_undefined(), "a promise resolving function"); return js_undefined(); }
    node_mut(heap, box.id()).value = js_undefined();
    return p;
}
fn promise_method_frame(job: Job&, frame: Frame) -> bool {
    if job.frames.len >= job.heap.limits.frames { job.heap.fault = Fault.StackLimit; return false; }
    job.operands.resize(frame.operand_base);
    job.frames.push(frame);
    return true;
}
fn promise_frame(job: Job&, frame: Frame) -> bool {
    if !promise_method_frame(job, frame) { return false; }
    push_handler(job, job.frames.len - 1, HandlerKind.Catch, promise_pc::Thrown);
    return job.heap.fault == Fault.None;
}

// NewPromiseCapability's executor and NewPromiseResolveThenableJob differ
// only in their receiver and in who consumes the result.
fn promise_executor(job: Job&, executor: Value, receiver: Value, p: Value, base: i64) {
    let heap .= job.heap;
    let box = allocate(heap, Node { kind: node_kind::Object, value: p });
    if heap.fault != Fault.None { return; }
    let yes = resolver(heap, box, false);
    if heap.fault != Fault.None { return; }
    let no = resolver(heap, box, true);
    if heap.fault != Fault.None { return; }
    if promise_frame(job, Frame { function: -1, pc: promise_pc::Returned, local_base: job.locals.len, operand_base: base,
          callee: executor, receiver: receiver, input: box, output: p, native: Native.Promise { which: Builtin.Promise } }) {
        start_bound(job, executor, receiver, [yes, no], base);
    }
}
fn construct_promise(job: Job&, executor: Value, base: i64, proto: Value) {
    if !is_callable(job.heap, executor) { type_error(job, "Promise resolver is not a function"); return; }
    let p = new_promise(job.heap);
    if job.heap.fault != Fault.None { return; }
    if proto.is_object() { node_mut(job.heap, p.id()).parent_link = compact_link(proto); }
    promise_executor(job, executor, js_undefined(), p, base);
}

fn promise_lookup(job: Job&, p: Value, v: Value) -> Value, Value {
    if !v.is_object() || v == p { return js_undefined(), js_undefined(); }
    let k = key_named(job.heap, "then");
    if job.heap.fault != Fault.None { return js_undefined(), js_undefined(); }
    return lookup(job.heap, v, k);
}
fn resolve_then(job: Job&, p: Value, v: Value, then: Value) {
    let heap .= job.heap;
    if v == p {
        let e = error_object(heap, fault_type(Fault.TypeError), error_code(Fault.TypeError), text(heap, "cannot resolve a promise with itself"));
        if heap.fault == Fault.None { settle_promise(job, p.id(), e, true); }
    } else if !is_callable(heap, then) {
        settle_promise(job, p.id(), v, false);
    } else {
        // Even intrinsic then must wait for the job. Its species lookup can
        // observe changes since resolution and can throw.
        queue_task(job, Task { target: p.id(), thenable: v.id(), callback: then });
    }
}
fn promise_getter(job: Job&, p: Value, value: Value, get: Value, base: i64, result: Value) {
    if promise_frame(job, Frame { function: -1, pc: promise_pc::Returned, local_base: job.locals.len, operand_base: base,
          callee: get, receiver: result, input: value, output: p, native: Native.Promise { which: Builtin.PromiseResolve } }) {
        call_accessor(job, get, value, []);
    }
}
// Complete the data-property path in place. A getter or proxy hit must
// run on this stack before returning to JS. Only resolve_then queues a call.
fn resolve_or_get(job: Job&, p: Value, value: Value) -> Value {
    let then, get = promise_lookup(job, p, value);
    if job.heap.fault == Fault.None && !get.is_object() { resolve_then(job, p, value, then); }
    return get;
}
fn finish_resolution(job: Job&, p: Value, value: Value, base: i64, result: Value) {
    let get = resolve_or_get(job, p, value);
    if job.heap.fault != Fault.None { return; }
    if get.is_object() { promise_getter(job, p, value, get, base, result); return; }
    job.operands.resize(base); deliver(job, result);
}

// These calls can throw to the caller. Unlike an executor or a reaction,
// the method itself has no rejection handler. Enter intrinsic then
// directly after Get. Keep a frame for other calls so a recursive
// then = catch reaches the frame limit.
fn catch_then(job: Job&, frame: Frame, then: Value) {
    if is_builtin(job.heap, then, Builtin.PromiseThen) {
        promise_method(job, Builtin.PromiseThen, frame.receiver, js_undefined(), frame.input, frame.operand_base);
        return;
    }
    if !is_callable(job.heap, then) { type_error(job, "then is not a function"); return; }
    var f = frame; f.pc = promise_pc::CatchResult;
    if promise_method_frame(job, f) { start_bound(job, then, f.receiver, [js_undefined(), f.input], f.operand_base); }
}

// NewPromiseCapability. The executor may escape and may run more than
// once. Its private box holds both values exactly as passed, even when
// they are not functions. Check callability only after Construct returns.
fn capture_capability(job: Job&, box: Value, yes: Value, no: Value) {
    let heap .= job.heap;
    if !box.is_object() || node(heap, box.id()).kind != node_kind::Object { heap.fault = Fault.InvalidState; return; }
    let pair = node(heap, box.id());
    if !pair.value.is_undefined() || !pair.namespace_value.is_undefined() { type_error(job, "promise capability already initialized"); return; }
    if !writable(job, box.id()) { image_write(job, js_undefined(), "a promise capability"); return; }
    node_mut(heap, box.id()).value = yes;
    node_mut(heap, box.id()).namespace_value = no;
}
fn call_capability(job: Job&, box: Value, rejected: bool, value: Value, base: i64) {
    let pair = node(job.heap, box.id());
    let fn_value = if rejected { pair.namespace_value } else { pair.value };
    if !is_callable(job.heap, fn_value) { job.heap.fault = Fault.InvalidState; return; }
    start_bound(job, fn_value, js_undefined(), [value], base);
}
fn register_then(job: Job&, frame: Frame, target: Value, mode: u8) {
    let yes = if is_callable(job.heap, frame.input) { frame.input } else { js_undefined() };
    let no = if is_callable(job.heap, frame.callee) { frame.callee } else { js_undefined() };
    add_reaction(job, frame.receiver.id(), target.id(), false, yes, no, mode);
}
fn create_capability(job: Job&, frame: Frame, b: Builtin, ctor: Value) {
    let heap .= job.heap;
    if ctor == object(promise_row()) {
        let p = new_promise(heap);
        if heap.fault != Fault.None { return; }
        if b == Builtin.PromiseResolve { finish_resolution(job, p, frame.input, frame.operand_base, p); return; }
        if b == Builtin.PromiseReject { settle_promise(job, p.id(), frame.input, true); }
        else { register_then(job, frame, p, reaction_mode::Then); }
        if heap.fault == Fault.None { job.operands.resize(frame.operand_base); deliver(job, p); }
        return;
    }
    if !is_constructor(heap, ctor) { type_error(job, "promise constructor expected"); return; }
    let box = allocate(heap, Node { kind: node_kind::Object, namespace_value: js_undefined() });
    if heap.fault != Fault.None { return; }
    let executor = capability_function(heap, box, Builtin.CaptureCapability);
    if heap.fault != Fault.None { return; }
    var f = frame; f.pc = promise_pc::Constructed; f.output = box;
    if promise_method_frame(job, f) { start_bound(job, ctor, ctor, [executor], f.operand_base, true); }
}
fn after_constructor(job: Job&, frame: Frame, b: Builtin, ctor: Value) {
    let heap .= job.heap;
    if b == Builtin.PromiseResolve {
        if ctor == frame.receiver { job.operands.resize(frame.operand_base); deliver(job, frame.input); }
        else { create_capability(job, frame, b, frame.receiver); }
        return;
    }
    if ctor.is_undefined() { create_capability(job, frame, b, object(promise_row())); return; }
    if !ctor.is_object() { type_error(job, "promise constructor is not an object"); return; }
    let species, get = lookup(heap, ctor, symbol_value(well_known::Species));
    if heap.fault != Fault.None { return; }
    if is_builtin(heap, get, Builtin.PromiseSpecies) {
        create_capability(job, frame, b, ctor);
    } else if get.is_object() {
        var f = frame; f.pc = promise_pc::Species;
        if promise_method_frame(job, f) { call_accessor(job, get, ctor, []); }
    } else {
        create_capability(job, frame, b, if species.is_null() || species.is_undefined() { object(promise_row()) } else { species });
    }
}
fn promise_method(job: Job&, b: Builtin, receiver: Value, first: Value, second: Value, base: i64) {
    let heap .= job.heap;
    let f = Frame { function: -1, pc: promise_pc::Constructor, local_base: job.locals.len, operand_base: base,
        callee: if b == Builtin.PromiseThen { second } else { js_undefined() }, receiver: receiver, input: first, native: Native.Promise { which: b } };
    if b == Builtin.PromiseThen {
        if !is_promise(heap, receiver) { type_error(job, "Promise.then called on incompatible receiver"); return; }
    } else {
        // PromiseResolve checks IsConstructor only after the identity test.
        if !receiver.is_object() { type_error(job, "Promise method requires an object"); return; }
        if b == Builtin.PromiseReject || !is_promise(heap, first) { create_capability(job, f, b, receiver); return; }
    }
    let source = if b == Builtin.PromiseThen { receiver } else { first };
    let key = key_named(heap, "constructor");
    if heap.fault != Fault.None { return; }
    let ctor, get = lookup(heap, source, key);
    if heap.fault != Fault.None { return; }
    if get.is_object() {
        if promise_method_frame(job, f) { call_accessor(job, get, source, []); }
    } else { after_constructor(job, f, b, ctor); }
}
fn promise_method_step(job: Job&, frame: Frame, b: Builtin, value: Value) {
    let heap .= job.heap;
    job.frames.pop();
    match frame.pc {
        promise_pc::ThenProperty => { catch_then(job, frame, value); },
        promise_pc::CatchResult => { deliver(job, value); },
        promise_pc::Constructor => { after_constructor(job, frame, b, value); },
        promise_pc::Species => { create_capability(job, frame, b, if value.is_null() || value.is_undefined() { object(promise_row()) } else { value }); },
        promise_pc::Constructed => {
            let box = frame.output;
            let pair = node(heap, box.id());
            if !value.is_object() || !is_callable(heap, pair.value) || !is_callable(heap, pair.namespace_value) {
                type_error(job, "invalid promise capability"); return;
            }
            if b == Builtin.PromiseThen {
                register_then(job, frame, box, reaction_mode::Capability);
                if heap.fault == Fault.None { deliver(job, value); }
            } else {
                var f = frame; f.pc = promise_pc::StaticResult; f.output = value;
                if promise_method_frame(job, f) { call_capability(job, box, b == Builtin.PromiseReject, frame.input, frame.operand_base); }
            }
        },
        promise_pc::StaticResult => { deliver(job, frame.output); },
        _ => { heap.fault = Fault.InvalidState; },
    }
}

fn start_promise(job: Job&, b: Builtin, receiver: Value, args: const Value[:], base: i64) {
    let heap .= job.heap;
    let first = arg(args, 0);
    var answer = js_undefined();
    match b {
        Promise => { type_error(job, "Promise constructor requires 'new'"); return; },
        ResolveCapability, RejectCapability => {
            let p = use_capability(job, receiver);
            if p.is_object() {
                if b == Builtin.ResolveCapability { finish_resolution(job, p, first, base, js_undefined()); return; }
                settle_promise(job, p.id(), first, true);
            }
        },
        PromiseWithResolvers, PromiseTry, PromiseAll, PromiseAllSettled, PromiseAny, PromiseRace => {
            if !is_builtin(heap, receiver, Builtin.Promise) { type_error(job, "Promise method requires its constructor"); return; }
            let p = new_promise(heap);
            if heap.fault != Fault.None { return; }
            if b == Builtin.PromiseWithResolvers {
                let box = allocate(heap, Node { kind: node_kind::Object, value: p });
                if heap.fault != Fault.None { return; }
                let yes = resolver(heap, box, false); let no = resolver(heap, box, true);
                if heap.fault != Fault.None { return; }
                answer = allocate(heap, Node { kind: node_kind::Object });
                if heap.fault != Fault.None || !result_property(heap, answer, "promise", p) ||
                    !result_property(heap, answer, "resolve", yes) || !result_property(heap, answer, "reject", no) { return; }
            } else if b == Builtin.PromiseTry {
                var extra: Value[>..<] = [];
                if args.len > 1 { extra.append(args[1..]); }
                if promise_frame(job, Frame { function: -1, pc: promise_pc::Returned, local_base: job.locals.len, operand_base: base,
                      callee: first, receiver: js_undefined(), output: p, native: Native.Promise { which: Builtin.PromiseTry } }) {
                    if !is_callable(heap, first) { type_error(job, "not a function"); return; }
                    start_bound(job, first, js_undefined(), extra, base);
                }
                return;
            } else { start_combinator(job, b, p, first, base); return; }
        },
        CaptureCapability => { capture_capability(job, receiver, first, arg(args, 1)); },
        PromiseCatch => {
            let key = key_named(heap, "then");
            if heap.fault != Fault.None { return; }
            let then, get = read(heap, receiver, key);
            if heap.fault != Fault.None { return; }
            let f = Frame { function: -1, pc: promise_pc::ThenProperty, local_base: job.locals.len, operand_base: base,
                callee: js_undefined(), receiver: receiver, input: first, native: Native.Promise { which: b } };
            if get.is_object() {
                if promise_method_frame(job, f) { call_accessor(job, get, receiver, []); }
            } else { catch_then(job, f, then); }
            return;
        },
        PromiseResolve, PromiseReject, PromiseThen => {
            promise_method(job, b, receiver, first, arg(args, 1), base);
            return;
        },
        PromiseFinally => {
            if !is_promise(heap, receiver) { type_error(job, "Promise method called on incompatible receiver"); return; }
            answer = new_promise(heap);
            if heap.fault != Fault.None { return; }
            let handler = if is_callable(heap, first) { first } else { js_undefined() };
            add_reaction(job, receiver.id(), answer.id(), false, handler, handler, reaction_mode::Finally);
        },
        _ => { heap.fault = Fault.InvalidState; return; },
    }
    if heap.fault == Fault.None { job.operands.resize(base); deliver(job, answer); }
}

// Check at job execution, after the caller could have changed either
// property. With both intrinsic descriptors the discarded result promise
// and the resolving functions cannot escape. Register the adoption directly.
// Inspect only ordinary own properties so a miss leaves proxy hits and
// user getters entirely to the general call path.
fn intrinsic_adoption(heap: Heap&, source: Value, then: Value) -> bool {
    if !is_promise(heap, source) || !is_builtin(heap, then, Builtin.PromiseThen) ||
        prototype(heap, source.id()) != object(promise_prototype_row()) { return false; }
    let key = key_named(heap, "constructor");
    if heap.fault != Fault.None { return false; }
    if find_own(heap, source.id(), key).found || heap.fault != Fault.None { return false; }
    let ctor = find_own(heap, promise_prototype_row(), key);
    if heap.fault != Fault.None || ctor.value != object(promise_row()) { return false; }
    let species = find_own(heap, promise_row(), symbol_value(well_known::Species));
    return heap.fault == Fault.None && is_builtin(heap, pair(heap, species.value).get, Builtin.PromiseSpecies);
}

fn start_promise_job(job: Job&, task: Task) {
    if task.mode >= reaction_mode::All { accept_combined(job, task); return; }
    let p = object(task.target);
    let base = job.operands.len;
    if task.mode == reaction_mode::Capability && !task.callback.is_object() {
        call_capability(job, p, task.rejected, task.value, base);
        return;
    }
    if task.thenable != no_row() {
        let source = object(task.thenable);
        if intrinsic_adoption(job.heap, source, task.callback) { add_reaction(job, task.thenable, task.target, false); }
        else if job.heap.fault == Fault.None { promise_executor(job, task.callback, source, p, base); }
        return;
    }
    let b = if task.mode == reaction_mode::Finally { Builtin.PromiseFinally } else { Builtin.PromiseThen };
    if !promise_frame(job, Frame { function: -1, pc: promise_pc::Returned, local_base: job.locals.len, operand_base: base,
          callee: task.callback, receiver: js_undefined(), input: task.value, output: p, index: if task.rejected { 1 } else { 0 }, native: Native.Promise { which: b } }) { return; }
    if task.mode == reaction_mode::Finally { start_bound(job, task.callback, js_undefined(), [], base); }
    else { start_bound(job, task.callback, js_undefined(), [task.value], base); }
}
fn promise_step(job: Job&, frame: Frame, b: Builtin) {
    let heap .= job.heap;
    let p = frame.output;
    if frame.pc >= promise_pc::ThenProperty {
        if job.operands.len != frame.operand_base + 1 { heap.fault = Fault.InvalidState; return; }
        let result = job.operands.pop();
        promise_method_step(job, frame, b, result);
        return;
    }
    if frame.pc == promise_pc::Begin {
        job.frames[job.frames.len - 1].pc = promise_pc::Iterator;
        get_iterator(job, frame.input);
        return;
    }
    let custom = b == Builtin.PromiseThen && p.is_object() && node(heap, p.id()).kind == node_kind::Object;
    if job.operands.len != frame.operand_base + 1 || !custom && !is_promise(heap, p) { heap.fault = Fault.InvalidState; return; }
    let value = job.operands.pop();
    if frame.pc >= promise_pc::Iterator { combinator_step(job, frame, b, value); return; }
    let threw = frame.pc == promise_pc::Thrown;
    if !threw {
        if !own(job, job.frames.len - 1, HandlerKind.Catch) { heap.fault = Fault.InvalidState; return; }
        job.handlers.pop();
    }
    if custom {
        job.frames.pop();
        call_capability(job, p, threw, value, frame.operand_base);
        return;
    }
    if threw {
        if b != Builtin.Promise || use_capability(job, frame.input).is_object() {
            if heap.fault == Fault.None { settle_promise(job, p.id(), value, true); }
        }
    } else if b == Builtin.PromiseResolve {
        resolve_then(job, p, frame.input, value);
    } else if b == Builtin.PromiseThen || b == Builtin.PromiseTry {
        job.frames.pop();
        finish_resolution(job, p, value, frame.operand_base, p);
        return;
    } else if b == Builtin.PromiseFinally {
        var wait = value; var getter = js_undefined();
        if !is_promise(heap, value) {
            wait = new_promise(heap);
            if heap.fault != Fault.None { return; }
            getter = resolve_or_get(job, wait, value);
        }
        if heap.fault == Fault.None {
            let mode = if frame.index != 0 { reaction_mode::PreserveError } else { reaction_mode::PreserveValue };
            add_reaction(job, wait.id(), p.id(), false, frame.input, js_undefined(), mode as u8);
            if heap.fault == Fault.None && getter.is_object() {
                job.frames.pop();
                promise_getter(job, wait, value, getter, frame.operand_base, p);
                return;
            }
        }
    }
    if heap.fault == Fault.None { finish_native(job, frame, if b == Builtin.PromiseResolve { frame.receiver } else { p }); }
}

// Promise combinators consume an ordinary iterator synchronously, including
// its next method and result getters. A private box counts the outstanding
// elements and roots the array. The initial extra count is released at done.
fn start_combinator(job: Job&, b: Builtin, p: Value, iterable: Value, base: i64) {
    let array = new_array(job.heap, []);
    if job.heap.fault != Fault.None { return; }
    let box = allocate(job.heap, Node { kind: node_kind::Object, value: array, namespace_value: number(1) });
    if job.heap.fault != Fault.None { return; }
    promise_frame(job, Frame { function: -1, pc: promise_pc::Begin, local_base: job.locals.len, operand_base: base,
          callee: js_undefined(), receiver: box, input: iterable, output: p, native: Native.Promise { which: b } });
}
fn group_mode(b: Builtin) -> u8 {
    if b == Builtin.PromiseAllSettled { return reaction_mode::AllSettled; }
    if b == Builtin.PromiseAny { return reaction_mode::Any; }
    return reaction_mode::All;
}
// Return the completed array to the caller. For an empty iterable the
// combinator frame must leave before an inherited then getter can run.
fn finish_group_item(job: Job&, target: Value, box: Value, mode: u8) -> Value {
    let heap .= job.heap;
    let state = node(heap, box.id());
    if !state.namespace_value.is_number() || state.namespace_value.num() <= 0 { heap.fault = Fault.InvalidState; return js_undefined(); }
    let count = state.namespace_value.num() - 1;
    node_mut(heap, box.id()).namespace_value = number(count);
    if count > 0 { return js_undefined(); }
    if mode == reaction_mode::Any {
        let e = error_object(heap, 0, 0, text(heap, "All promises were rejected"));
        if heap.fault != Fault.None { return js_undefined(); }
        let attrs = attr_writable() | attr_configurable();
        if !realm_value(heap, e.id(), "name", key_named(heap, "AggregateError"), attrs) ||
            !realm_value(heap, e.id(), "errors", state.value, attrs) { return js_undefined(); }
        settle_promise(job, target.id(), e, true);
        return js_undefined();
    }
    return state.value;
}
fn accept_combined(job: Job&, task: Task) {
    let heap .= job.heap;
    let box = task.callback; let p = object(task.target);
    if promise_state(heap, p.id()).state != promise_status::Pending { return; }
    if task.mode == reaction_mode::All && task.rejected { settle_promise(job, p.id(), task.value, true); return; }
    if task.mode == reaction_mode::Any && !task.rejected { finish_resolution(job, p, task.value, job.operands.len, js_undefined()); return; }
    let array = node(heap, box.id()).value;
    if !array.is_object() || node(heap, array.id()).kind != node_kind::Array || task.position >= node(heap, array.id()).length { heap.fault = Fault.InvalidState; return; }
    if !writable(job, box.id()) || !writable(job, array.id()) { image_write(job, js_undefined(), "a promise result"); return; }
    var result = task.value;
    if task.mode == reaction_mode::AllSettled {
        result = allocate(heap, Node { kind: node_kind::Object });
        if heap.fault != Fault.None { return; }
        let status = key_named(heap, if task.rejected { "rejected" } else { "fulfilled" });
        if !result_property(heap, result, "status", status) ||
            !result_property(heap, result, if task.rejected { "reason" } else { "value" }, task.value) { return; }
    }
    if set_element(heap, array, task.position, result) {
        let values = finish_group_item(job, p, box, task.mode);
        if values.is_object() { finish_resolution(job, p, values, job.operands.len, js_undefined()); }
    }
}
fn next_promise(job: Job&, at: i64) {
    let record = job.frames[at].callee;
    let it = record_field(job, record, "iterator");
    let next = record_field(job, record, "next");
    if job.heap.fault != Fault.None { return; }
    if !is_callable(job.heap, next) { type_error(job, "iterator next is not a function"); return; }
    job.frames[at].pc = promise_pc::Result;
    job.frames[at].input = js_undefined();
    start_bound(job, next, it, [], job.operands.len);
}
fn combinator_step(job: Job&, frame: Frame, b: Builtin, value: Value) {
    let heap .= job.heap; let at = job.frames.len - 1;
    var item = value;
    var phase = frame.pc;
    if phase == promise_pc::Iterator {
        if !item.is_object() { heap.fault = Fault.InvalidState; return; }
        job.frames[at].callee = item;
        next_promise(job, at);
        return;
    }
    if phase == promise_pc::Result {
        if !item.is_object() { type_error(job, "iterator result is not an object"); return; }
        job.frames[at].input = item;
        let ok, done = read_field(job, at, b, item, "done", promise_pc::Done);
        if !ok { return; }
        item = done; phase = promise_pc::Done;
    }
    if phase == promise_pc::Done {
        if truthy(heap, item) {
            if !own(job, at, HandlerKind.Catch) { heap.fault = Fault.InvalidState; return; }
            job.handlers.pop();
            if b != Builtin.PromiseRace {
                let values = finish_group_item(job, frame.output, frame.receiver, group_mode(b));
                if values.is_object() {
                    job.frames.pop();
                    finish_resolution(job, frame.output, values, frame.operand_base, frame.output);
                    return;
                }
            }
            if heap.fault == Fault.None { finish_native(job, frame, frame.output); }
            return;
        }
        let ok, v = read_field(job, at, b, job.frames[at].input, "value", promise_pc::Item);
        if !ok { return; }
        item = v; phase = promise_pc::Item;
    }
    if phase == promise_pc::Item && !is_promise(heap, item) {
        let q = new_promise(heap);
        if heap.fault != Fault.None { return; }
        job.frames[at].pc = promise_pc::Resolved;
        finish_resolution(job, q, item, job.operands.len, q);
        return;
    }
    if !is_promise(heap, item) { heap.fault = Fault.InvalidState; return; }
    if b == Builtin.PromiseRace {
        add_reaction(job, item.id(), frame.output.id(), false);
    } else {
        let box = frame.receiver;
        let array = node(heap, box.id()).value;
        if !array.is_object() || node(heap, array.id()).kind != node_kind::Array || frame.index < 0 { heap.fault = Fault.InvalidState; return; }
        if !set_element(heap, array, frame.index, js_undefined()) { return; }
        job.frames[at].index += 1;
        node_mut(heap, box.id()).namespace_value = number(frame.index + 2);
        add_reaction(job, item.id(), frame.output.id(), false, box, number(frame.index), group_mode(b));
    }
    if heap.fault == Fault.None { next_promise(job, at); }
}
