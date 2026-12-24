// Emitted from crates/big-boy-pants-js/src/promises.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const promise_pc__Returned: i64 = 0i64;
pub const promise_pc__Thrown: i64 = 1i64;
pub const promise_pc__Iterator: i64 = 2i64;
pub const promise_pc__Result: i64 = 3i64;
pub const promise_pc__Done: i64 = 4i64;
pub const promise_pc__Item: i64 = 5i64;
pub const promise_pc__Resolved: i64 = 6i64;
pub const promise_pc__Begin: i64 = 7i64;
pub const promise_pc__ThenProperty: i64 = 8i64;
pub const promise_pc__CatchResult: i64 = 9i64;
pub const promise_pc__Constructor: i64 = 10i64;
pub const promise_pc__Species: i64 = 11i64;
pub const promise_pc__Constructed: i64 = 12i64;
pub const promise_pc__StaticResult: i64 = 13i64;

pub fn start_promise_job(job: &mut crate::source_vm::Job<'_>, mut task: crate::continuations::Task) {
    if (task.mode >= 5u8) {
        accept_combined(job, task);
        return;
    }
    let mut p: crate::value::Value = crate::value::object(((task.target) as i64));
    let mut base: i64 = ((job.operands).len() as i64);
    if ((task.mode == 2u8) && !(crate::value::is_object(task.callback))) {
        { let _a0 = task.rejected; let _a1 = task.value; call_capability(job, p, _a0, _a1, base) };
        return;
    }
    if (task.thenable != crate::value::no_row()) {
        let mut source: crate::value::Value = crate::value::object(((task.thenable) as i64));
        if { let _a2 = task.callback; intrinsic_adoption(job.heap, source, _a2) } {
            { let _a3 = ((task.thenable) as i64); let _a4 = task.target; let _a5 = crate::value::js_undefined(); let _a6 = crate::value::js_undefined(); crate::continuations::add_reaction(job, _a3, _a4, false, _a5, _a6, 0u8) };
        } else if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a7 = task.callback; promise_executor(job, _a7, source, p, base) };
        }
        return;
    }
    let mut b: crate::realm::Builtin = if (task.mode == 1u8) {
        crate::realm::Builtin::PromiseFinally
    } else { crate::realm::Builtin::PromiseThen };
    if !({ let _a8 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: task.callback, receiver: crate::value::js_undefined(), argument_count: 0i64, input: task.value, output: p, index: if task.rejected {
        1i64
    } else { 0i64 }, native: crate::source_vm::Native::Promise { which: b, }, }; promise_frame(job, _a8) }) {
        return;
    }
    if (task.mode == 1u8) {
        { let _a9 = task.callback; let _a10 = crate::value::js_undefined(); crate::function_calls::start_bound(job, _a9, _a10, &[], base, false) };
    } else {
        { let _a11 = task.callback; let _a12 = crate::value::js_undefined(); let _a13: [crate::value::Value; 1] = [task.value]; crate::function_calls::start_bound(job, _a11, _a12, &_a13[..], base, false) };
    }
}

pub fn accept_combined(job: &mut crate::source_vm::Job<'_>, mut task: crate::continuations::Task) {
    
    let mut box_: crate::value::Value = task.callback;
    let mut p: crate::value::Value = crate::value::object(((task.target) as i64));
    if ({ let _a0 = ((crate::value::id(p)) as i64); crate::continuations::promise_state(&*(job.heap), _a0) }.state != 0u8) {
        return;
    }
    if ((task.mode == 5u8) && task.rejected) {
        { let _a1 = ((crate::value::id(p)) as i64); let _a2 = task.value; crate::continuations::settle_promise(job, _a1, _a2, true) };
        return;
    }
    if ((task.mode == 7u8) && !(task.rejected)) {
        { let _a3 = task.value; let _a4 = ((job.operands).len() as i64); let _a5 = crate::value::js_undefined(); finish_resolution(job, p, _a3, _a4, _a5) };
        return;
    }
    let mut array: crate::value::Value = { let _a6 = ((crate::value::id(box_)) as i64); crate::source_vm::node(&*(job.heap), _a6) }.value;
    if ((!(crate::value::is_object(array)) || ({ let _a7 = ((crate::value::id(array)) as i64); crate::source_vm::node(&*(job.heap), _a7) }.kind != 1i8)) || (task.position >= { let _a8 = ((crate::value::id(array)) as i64); crate::source_vm::node(&*(job.heap), _a8) }.length)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if (!({ let _a9 = ((crate::value::id(box_)) as i64); crate::source_vm::writable(&*(job), _a9) }) || !({ let _a10 = ((crate::value::id(array)) as i64); crate::source_vm::writable(&*(job), _a10) })) {
        { let _a11 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a11, b"a promise result" as &[u8]) };
        return;
    }
    let mut result: crate::value::Value = task.value;
    if (task.mode == 6u8) {
        result = { let _a12 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a12) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut status: crate::value::Value = { let _a13 = if task.rejected {
            b"rejected" as &[u8]
        } else { b"fulfilled" as &[u8] }; crate::source_vm::key_named(job.heap, _a13) };
        if (!(crate::regexp_object::result_property(job.heap, result, b"status" as &[u8], status)) || !({ let _a14 = if task.rejected {
            b"reason" as &[u8]
        } else { b"value" as &[u8] }; let _a15 = task.value; crate::regexp_object::result_property(job.heap, result, _a14, _a15) })) {
            return;
        }
    }
    if { let _a16 = ((task.position) as i64); crate::source_vm::set_element(job.heap, array, _a16, result) } {
        let mut values: crate::value::Value = { let _a17 = task.mode; finish_group_item(job, p, box_, _a17) };
        if crate::value::is_object(values) {
            { let _a18 = ((job.operands).len() as i64); let _a19 = crate::value::js_undefined(); finish_resolution(job, p, values, _a18, _a19) };
        }
    }
}

pub fn finish_resolution(job: &mut crate::source_vm::Job<'_>, mut p: crate::value::Value, mut value: crate::value::Value, base: i64, mut result: crate::value::Value) {
    let mut get: crate::value::Value = resolve_or_get(job, p, value);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(get) {
        promise_getter(job, p, value, get, base, result);
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    crate::source_vm::deliver(job, result);
}

pub fn resolve_or_get(job: &mut crate::source_vm::Job<'_>, mut p: crate::value::Value, mut value: crate::value::Value) -> crate::value::Value {
    let (mut then, mut get) = promise_lookup(job, p, value);
    if ((job.heap.fault == crate::source_vm::Fault::None) && !(crate::value::is_object(get))) {
        resolve_then(job, p, value, then);
    }
    return get;
}

pub fn promise_lookup(job: &mut crate::source_vm::Job<'_>, mut p: crate::value::Value, mut v: crate::value::Value) -> (crate::value::Value, crate::value::Value) {
    if (!(crate::value::is_object(v)) || (v == p)) {
        return (crate::value::js_undefined(), crate::value::js_undefined());
    }
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"then" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return (crate::value::js_undefined(), crate::value::js_undefined());
    }
    return crate::source_vm::lookup(job.heap, v, k);
}

pub fn resolve_then(job: &mut crate::source_vm::Job<'_>, mut p: crate::value::Value, mut v: crate::value::Value, mut then: crate::value::Value) {
    
    if (v == p) {
        let mut e: crate::value::Value = { let _a0 = crate::realm::fault_type(crate::source_vm::Fault::TypeError); let _a1 = crate::source_vm::error_code(crate::source_vm::Fault::TypeError); let _a2 = crate::source_vm::text(job.heap, b"cannot resolve a promise with itself" as &[u8]); crate::realm::error_object(job.heap, _a0, _a1, _a2) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a3 = ((crate::value::id(p)) as i64); crate::continuations::settle_promise(job, _a3, e, true) };
        }
    } else if !(crate::function_calls::is_callable(&*(job.heap), then)) {
        { let _a4 = ((crate::value::id(p)) as i64); crate::continuations::settle_promise(job, _a4, v, false) };
    } else {
        { let _a5 = crate::continuations::Task { target: crate::value::id(p), resume: false, value: crate::value::js_undefined(), rejected: false, thenable: crate::value::id(v), callback: then, mode: 0u8, position: 0u32, }; crate::continuations::queue_task(job, _a5) };
    }
}

pub fn promise_getter(job: &mut crate::source_vm::Job<'_>, mut p: crate::value::Value, mut value: crate::value::Value, mut get: crate::value::Value, base: i64, mut result: crate::value::Value) {
    if { let _a0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: get, receiver: result, argument_count: 0i64, input: value, output: p, index: 0i64, native: crate::source_vm::Native::Promise { which: crate::realm::Builtin::PromiseResolve, }, }; promise_frame(job, _a0) } {
        crate::function_calls::call_accessor(job, get, value, &[]);
    }
}

pub fn promise_frame(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) -> bool {
    if !(promise_method_frame(job, frame)) {
        return false;
    }
    { let _a0 = (((job.frames).len() as i64)).wrapping_sub(1i64); let _a1 = crate::source_vm::HandlerKind::Catch; crate::source_vm::push_handler(job, _a0, _a1, 1i64) };
    return (job.heap.fault == crate::source_vm::Fault::None);
}

pub fn promise_method_frame(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) -> bool {
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return false;
    }
    { let _rn0 = (frame.operand_base) as usize; (job.operands).truncate_checked(_rn0) };
    (job.frames).push(frame);
    return true;
}

pub fn finish_group_item(job: &mut crate::source_vm::Job<'_>, mut target: crate::value::Value, mut box_: crate::value::Value, mode: u8) -> crate::value::Value {
    
    let mut state: crate::source_vm::Node = { let _a0 = ((crate::value::id(box_)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
    if (!(crate::value::is_number(state.namespace_value)) || (crate::value::num(state.namespace_value) <= 0.0f64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    let mut count: f64 = (crate::value::num(state.namespace_value) - 1.0f64);
    { let _a1 = ((crate::value::id(box_)) as i64); crate::source_vm::node_mut(job.heap, _a1) }.namespace_value = crate::value::number(count);
    if (count > 0.0f64) {
        return crate::value::js_undefined();
    }
    if (mode == 7u8) {
        let mut e: crate::value::Value = { let _a2 = crate::source_vm::text(job.heap, b"All promises were rejected" as &[u8]); crate::realm::error_object(job.heap, 0i64, 0u32, _a2) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        let mut attrs: u8 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable());
        if (!({ let _a3 = ((crate::value::id(e)) as i64); let _a4 = crate::source_vm::key_named(job.heap, b"AggregateError" as &[u8]); crate::realm::realm_value(job.heap, _a3, b"name" as &[u8], _a4, attrs) }) || !({ let _a5 = ((crate::value::id(e)) as i64); let _a6 = state.value; crate::realm::realm_value(job.heap, _a5, b"errors" as &[u8], _a6, attrs) })) {
            return crate::value::js_undefined();
        }
        { let _a7 = ((crate::value::id(target)) as i64); crate::continuations::settle_promise(job, _a7, e, true) };
        return crate::value::js_undefined();
    }
    return state.value;
}

pub fn call_capability(job: &mut crate::source_vm::Job<'_>, mut box_: crate::value::Value, rejected: bool, mut value: crate::value::Value, base: i64) {
    let mut pair: crate::source_vm::Node = { let _a0 = ((crate::value::id(box_)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
    let mut fn_value: crate::value::Value = if rejected {
        pair.namespace_value
    } else { pair.value };
    if !(crate::function_calls::is_callable(&*(job.heap), fn_value)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    { let _a1 = crate::value::js_undefined(); let _a2: [crate::value::Value; 1] = [value]; crate::function_calls::start_bound(job, fn_value, _a1, &_a2[..], base, false) };
}

pub fn intrinsic_adoption(heap: &mut crate::source_vm::Heap, mut source: crate::value::Value, mut then: crate::value::Value) -> bool {
    if ((!(crate::continuations::is_promise(&*(heap), source)) || !({ let _a0 = crate::realm::Builtin::PromiseThen; crate::realm::is_builtin(heap, then, _a0) })) || ({ let _a1 = ((crate::value::id(source)) as i64); crate::realm::prototype(&*(heap), _a1) } != crate::value::object(crate::realm::promise_prototype_row()))) {
        return false;
    }
    let mut key: crate::value::Value = crate::source_vm::key_named(heap, b"constructor" as &[u8]);
    if (heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if ({ let _a2 = ((crate::value::id(source)) as i64); crate::source_vm::find_own(heap, _a2, key) }.found || (heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    let mut ctor: crate::source_vm::Own = { let _a3 = crate::realm::promise_prototype_row(); crate::source_vm::find_own(heap, _a3, key) };
    if ((heap.fault != crate::source_vm::Fault::None) || (ctor.value != crate::value::object(crate::realm::promise_row()))) {
        return false;
    }
    let mut species: crate::source_vm::Own = { let _a4 = crate::realm::promise_row(); let _a5 = crate::value::symbol_value(8i64); crate::source_vm::find_own(heap, _a4, _a5) };
    return ((heap.fault == crate::source_vm::Fault::None) && { let _a6 = { let _a7 = species.value; crate::source_vm::pair(&*(heap), _a7) }.get; let _a8 = crate::realm::Builtin::PromiseSpecies; crate::realm::is_builtin(heap, _a6, _a8) });
}

pub fn promise_executor(job: &mut crate::source_vm::Job<'_>, mut executor: crate::value::Value, mut receiver: crate::value::Value, mut p: crate::value::Value, base: i64) {
    
    let mut box_: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: p, namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut yes: crate::value::Value = resolver(job.heap, box_, false);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut no: crate::value::Value = resolver(job.heap, box_, true);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if { let _a1 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: executor, receiver: receiver, argument_count: 0i64, input: box_, output: p, index: 0i64, native: crate::source_vm::Native::Promise { which: crate::realm::Builtin::Promise, }, }; promise_frame(job, _a1) } {
        { let _a2: [crate::value::Value; 2] = [yes, no]; crate::function_calls::start_bound(job, executor, receiver, &_a2[..], base, false) };
    }
}

pub fn resolver(heap: &mut crate::source_vm::Heap, mut box_: crate::value::Value, reject: bool) -> crate::value::Value {
    let mut b: crate::realm::Builtin = if reject {
        crate::realm::Builtin::RejectCapability
    } else { crate::realm::Builtin::ResolveCapability };
    return capability_function(heap, box_, b);
}

pub fn capability_function(heap: &mut crate::source_vm::Heap, mut box_: crate::value::Value, mut b: crate::realm::Builtin) -> crate::value::Value {
    let mut target: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: crate::realm::code(b), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a0) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut fun: crate::value::Value = { let _a1 = crate::source_vm::Node { kind: 25i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: target, namespace_value: box_, }; crate::source_vm::allocate(heap, _a1) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (!({ let _a2 = ((crate::value::id(fun)) as i64); let _a3 = crate::value::number(if (b == crate::realm::Builtin::CaptureCapability) {
        2.0f64
    } else { 1.0f64 }); let _a4 = crate::source_vm::attr_configurable(); crate::realm::realm_value(heap, _a2, b"length" as &[u8], _a3, _a4) }) || !({ let _a5 = ((crate::value::id(fun)) as i64); let _a6 = crate::source_vm::key_named(heap, b"" as &[u8]); let _a7 = crate::source_vm::attr_configurable(); crate::realm::realm_value(heap, _a5, b"name" as &[u8], _a6, _a7) })) {
        if (heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::memory(heap);
        }
        return crate::value::js_undefined();
    }
    return fun;
}

pub fn promise_builtin(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::Promise | crate::realm::Builtin::PromiseResolve | crate::realm::Builtin::PromiseReject | crate::realm::Builtin::PromiseThen | crate::realm::Builtin::PromiseCatch | crate::realm::Builtin::PromiseFinally | crate::realm::Builtin::CaptureCapability | crate::realm::Builtin::ResolveCapability | crate::realm::Builtin::RejectCapability | crate::realm::Builtin::PromiseAll | crate::realm::Builtin::PromiseRace | crate::realm::Builtin::PromiseAllSettled | crate::realm::Builtin::PromiseAny | crate::realm::Builtin::PromiseWithResolvers | crate::realm::Builtin::PromiseTry => true,
        _ => false,
    };
}

pub fn start_promise(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    let mut first: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut answer: crate::value::Value = crate::value::js_undefined();
    match b {
        crate::realm::Builtin::Promise => {
            crate::realm::type_error(job, b"Promise constructor requires 'new'" as &[u8]);
            return;
        },
        crate::realm::Builtin::ResolveCapability | crate::realm::Builtin::RejectCapability => {
            let mut p: crate::value::Value = use_capability(job, receiver);
            if crate::value::is_object(p) {
                if (b == crate::realm::Builtin::ResolveCapability) {
                    { let _a0 = crate::value::js_undefined(); finish_resolution(job, p, first, base, _a0) };
                    return;
                }
                { let _a1 = ((crate::value::id(p)) as i64); crate::continuations::settle_promise(job, _a1, first, true) };
            }
        },
        crate::realm::Builtin::PromiseWithResolvers | crate::realm::Builtin::PromiseTry | crate::realm::Builtin::PromiseAll | crate::realm::Builtin::PromiseAllSettled | crate::realm::Builtin::PromiseAny | crate::realm::Builtin::PromiseRace => {
            if !({ let _a2 = crate::realm::Builtin::Promise; crate::realm::is_builtin(job.heap, receiver, _a2) }) {
                crate::realm::type_error(job, b"Promise method requires its constructor" as &[u8]);
                return;
            }
            let mut p: crate::value::Value = crate::continuations::new_promise(job.heap);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if (b == crate::realm::Builtin::PromiseWithResolvers) {
                let mut box_: crate::value::Value = { let _a3 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: p, namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a3) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                let mut yes: crate::value::Value = resolver(job.heap, box_, false);
                let mut no: crate::value::Value = resolver(job.heap, box_, true);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                answer = { let _a4 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a4) };
                if ((((job.heap.fault != crate::source_vm::Fault::None) || !(crate::regexp_object::result_property(job.heap, answer, b"promise" as &[u8], p))) || !(crate::regexp_object::result_property(job.heap, answer, b"resolve" as &[u8], yes))) || !(crate::regexp_object::result_property(job.heap, answer, b"reject" as &[u8], no))) {
                    return;
                }
            } else if (b == crate::realm::Builtin::PromiseTry) {
                let mut extra: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
                if (((args).len() as i64) > 1i64) {
                    (extra).append_slice(&(&(args)[(1i64) as usize..])[..]);
                }
                if { let _a5 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: first, receiver: crate::value::js_undefined(), argument_count: 0i64, input: crate::value::js_undefined(), output: p, index: 0i64, native: crate::source_vm::Native::Promise { which: crate::realm::Builtin::PromiseTry, }, }; promise_frame(job, _a5) } {
                    if !(crate::function_calls::is_callable(&*(job.heap), first)) {
                        crate::realm::type_error(job, b"not a function" as &[u8]);
                        return;
                    }
                    { let _a6 = crate::value::js_undefined(); crate::function_calls::start_bound(job, first, _a6, &(extra)[..], base, false) };
                }
                return;
            } else {
                start_combinator(job, b, p, first, base);
                return;
            }
        },
        crate::realm::Builtin::CaptureCapability => {
            { let _a7 = crate::realm::arg(args, 1i64); capture_capability(job, receiver, first, _a7) };
        },
        crate::realm::Builtin::PromiseCatch => {
            let mut key: crate::value::Value = crate::source_vm::key_named(job.heap, b"then" as &[u8]);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let (mut then, mut get) = crate::source_vm::read(job.heap, receiver, key);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let mut f: crate::source_vm::Frame = crate::source_vm::Frame { function: -1i64, pc: 8i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: receiver, argument_count: 0i64, input: first, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Promise { which: b, }, };
            if crate::value::is_object(get) {
                if promise_method_frame(job, f) {
                    crate::function_calls::call_accessor(job, get, receiver, &[]);
                }
            } else {
                catch_then(job, f, then);
            }
            return;
        },
        crate::realm::Builtin::PromiseResolve | crate::realm::Builtin::PromiseReject | crate::realm::Builtin::PromiseThen => {
            { let _a8 = crate::realm::arg(args, 1i64); promise_method(job, b, receiver, first, _a8, base) };
            return;
        },
        crate::realm::Builtin::PromiseFinally => {
            if !(crate::continuations::is_promise(&*(job.heap), receiver)) {
                crate::realm::type_error(job, b"Promise method called on incompatible receiver" as &[u8]);
                return;
            }
            answer = crate::continuations::new_promise(job.heap);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let mut handler: crate::value::Value = if crate::function_calls::is_callable(&*(job.heap), first) {
                first
            } else { crate::value::js_undefined() };
            { let _a9 = ((crate::value::id(receiver)) as i64); let _a10 = crate::value::id(answer); crate::continuations::add_reaction(job, _a9, _a10, false, handler, handler, 1u8) };
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        },
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.operands).truncate_checked((base) as usize);
        crate::source_vm::deliver(job, answer);
    }
}

pub fn use_capability(job: &mut crate::source_vm::Job<'_>, mut box_: crate::value::Value) -> crate::value::Value {
    
    if (!(crate::value::is_object(box_)) || ({ let _a0 = ((crate::value::id(box_)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    let mut p: crate::value::Value = { let _a1 = ((crate::value::id(box_)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value;
    if crate::value::is_undefined(p) {
        return p;
    }
    if !(crate::continuations::is_promise(&*(job.heap), p)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    if !({ let _a2 = ((crate::value::id(box_)) as i64); crate::source_vm::writable(&*(job), _a2) }) {
        { let _a3 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a3, b"a promise resolving function" as &[u8]) };
        return crate::value::js_undefined();
    }
    { let _a4 = ((crate::value::id(box_)) as i64); crate::source_vm::node_mut(job.heap, _a4) }.value = crate::value::js_undefined();
    return p;
}

pub fn start_combinator(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut p: crate::value::Value, mut iterable: crate::value::Value, base: i64) {
    let mut array: crate::value::Value = crate::regexp_object::new_array(job.heap, &[]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut box_: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: array, namespace_value: crate::value::number(1.0f64), }; crate::source_vm::allocate(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    { let _a1 = crate::source_vm::Frame { function: -1i64, pc: 7i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: box_, argument_count: 0i64, input: iterable, output: p, index: 0i64, native: crate::source_vm::Native::Promise { which: b, }, }; promise_frame(job, _a1) };
}

pub fn capture_capability(job: &mut crate::source_vm::Job<'_>, mut box_: crate::value::Value, mut yes: crate::value::Value, mut no: crate::value::Value) {
    
    if (!(crate::value::is_object(box_)) || ({ let _a0 = ((crate::value::id(box_)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut pair: crate::source_vm::Node = { let _a1 = ((crate::value::id(box_)) as i64); *(crate::source_vm::node(&*(job.heap), _a1)) };
    if (!(crate::value::is_undefined(pair.value)) || !(crate::value::is_undefined(pair.namespace_value))) {
        crate::realm::type_error(job, b"promise capability already initialized" as &[u8]);
        return;
    }
    if !({ let _a2 = ((crate::value::id(box_)) as i64); crate::source_vm::writable(&*(job), _a2) }) {
        { let _a3 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a3, b"a promise capability" as &[u8]) };
        return;
    }
    { let _a4 = ((crate::value::id(box_)) as i64); crate::source_vm::node_mut(job.heap, _a4) }.value = yes;
    { let _a5 = ((crate::value::id(box_)) as i64); crate::source_vm::node_mut(job.heap, _a5) }.namespace_value = no;
}

pub fn catch_then(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut then: crate::value::Value) {
    if { let _a0 = crate::realm::Builtin::PromiseThen; crate::realm::is_builtin(job.heap, then, _a0) } {
        { let _a1 = crate::realm::Builtin::PromiseThen; let _a2 = frame.receiver; let _a3 = crate::value::js_undefined(); let _a4 = frame.input; let _a5 = frame.operand_base; promise_method(job, _a1, _a2, _a3, _a4, _a5) };
        return;
    }
    if !(crate::function_calls::is_callable(&*(job.heap), then)) {
        crate::realm::type_error(job, b"then is not a function" as &[u8]);
        return;
    }
    let mut f: crate::source_vm::Frame = frame;
    f.pc = 9i64;
    if promise_method_frame(job, f) {
        { let _a6 = f.receiver; let _a7: [crate::value::Value; 2] = [crate::value::js_undefined(), f.input]; let _a8 = f.operand_base; crate::function_calls::start_bound(job, then, _a6, &_a7[..], _a8, false) };
    }
}

pub fn promise_method(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, mut first: crate::value::Value, mut second: crate::value::Value, base: i64) {
    
    let mut f: crate::source_vm::Frame = crate::source_vm::Frame { function: -1i64, pc: 10i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: if (b == crate::realm::Builtin::PromiseThen) {
        second
    } else { crate::value::js_undefined() }, receiver: receiver, argument_count: 0i64, input: first, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Promise { which: b, }, };
    if (b == crate::realm::Builtin::PromiseThen) {
        if !(crate::continuations::is_promise(&*(job.heap), receiver)) {
            crate::realm::type_error(job, b"Promise.then called on incompatible receiver" as &[u8]);
            return;
        }
    } else {
        if !(crate::value::is_object(receiver)) {
            crate::realm::type_error(job, b"Promise method requires an object" as &[u8]);
            return;
        }
        if ((b == crate::realm::Builtin::PromiseReject) || !(crate::continuations::is_promise(&*(job.heap), first))) {
            create_capability(job, f, b, receiver);
            return;
        }
    }
    let mut source: crate::value::Value = if (b == crate::realm::Builtin::PromiseThen) {
        receiver
    } else { first };
    let mut key: crate::value::Value = crate::source_vm::key_named(job.heap, b"constructor" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut ctor, mut get) = crate::source_vm::lookup(job.heap, source, key);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(get) {
        if promise_method_frame(job, f) {
            crate::function_calls::call_accessor(job, get, source, &[]);
        }
    } else {
        after_constructor(job, f, b, ctor);
    }
}

pub fn create_capability(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin, mut ctor: crate::value::Value) {
    
    if (ctor == crate::value::object(crate::realm::promise_row())) {
        let mut p: crate::value::Value = crate::continuations::new_promise(job.heap);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if (b == crate::realm::Builtin::PromiseResolve) {
            { let _a0 = frame.input; let _a1 = frame.operand_base; finish_resolution(job, p, _a0, _a1, p) };
            return;
        }
        if (b == crate::realm::Builtin::PromiseReject) {
            { let _a2 = ((crate::value::id(p)) as i64); let _a3 = frame.input; crate::continuations::settle_promise(job, _a2, _a3, true) };
        } else {
            register_then(job, frame, p, 0u8);
        }
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _rn4 = (frame.operand_base) as usize; (job.operands).truncate_checked(_rn4) };
            crate::source_vm::deliver(job, p);
        }
        return;
    }
    if !(crate::function_calls::is_constructor(&*(job.heap), ctor)) {
        crate::realm::type_error(job, b"promise constructor expected" as &[u8]);
        return;
    }
    let mut box_: crate::value::Value = { let _a5 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_undefined(), }; crate::source_vm::allocate(job.heap, _a5) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut executor: crate::value::Value = { let _a6 = crate::realm::Builtin::CaptureCapability; capability_function(job.heap, box_, _a6) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut f: crate::source_vm::Frame = frame;
    f.pc = 12i64;
    f.output = box_;
    if promise_method_frame(job, f) {
        { let _a7: [crate::value::Value; 1] = [executor]; let _a8 = f.operand_base; crate::function_calls::start_bound(job, ctor, ctor, &_a7[..], _a8, true) };
    }
}

pub fn register_then(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut target: crate::value::Value, mode: u8) {
    let mut yes: crate::value::Value = if { let _a0 = frame.input; crate::function_calls::is_callable(&*(job.heap), _a0) } {
        frame.input
    } else { crate::value::js_undefined() };
    let mut no: crate::value::Value = if { let _a1 = frame.callee; crate::function_calls::is_callable(&*(job.heap), _a1) } {
        frame.callee
    } else { crate::value::js_undefined() };
    { let _a2 = ((crate::value::id(frame.receiver)) as i64); let _a3 = crate::value::id(target); crate::continuations::add_reaction(job, _a2, _a3, false, yes, no, mode) };
}

pub fn after_constructor(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin, mut ctor: crate::value::Value) {
    
    if (b == crate::realm::Builtin::PromiseResolve) {
        if (ctor == frame.receiver) {
            { let _rn0 = (frame.operand_base) as usize; (job.operands).truncate_checked(_rn0) };
            { let _a1 = frame.input; crate::source_vm::deliver(job, _a1) };
        } else {
            { let _a2 = frame.receiver; create_capability(job, frame, b, _a2) };
        }
        return;
    }
    if crate::value::is_undefined(ctor) {
        { let _a3 = crate::value::object(crate::realm::promise_row()); create_capability(job, frame, b, _a3) };
        return;
    }
    if !(crate::value::is_object(ctor)) {
        crate::realm::type_error(job, b"promise constructor is not an object" as &[u8]);
        return;
    }
    let (mut species, mut get) = { let _a4 = crate::value::symbol_value(8i64); crate::source_vm::lookup(job.heap, ctor, _a4) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if { let _a5 = crate::realm::Builtin::PromiseSpecies; crate::realm::is_builtin(job.heap, get, _a5) } {
        create_capability(job, frame, b, ctor);
    } else if crate::value::is_object(get) {
        let mut f: crate::source_vm::Frame = frame;
        f.pc = 11i64;
        if promise_method_frame(job, f) {
            crate::function_calls::call_accessor(job, get, ctor, &[]);
        }
    } else {
        { let _a6 = if (crate::value::is_null(species) || crate::value::is_undefined(species)) {
            crate::value::object(crate::realm::promise_row())
        } else { species }; create_capability(job, frame, b, _a6) };
    }
}

pub fn construct_promise(job: &mut crate::source_vm::Job<'_>, mut executor: crate::value::Value, base: i64, mut proto: crate::value::Value) {
    if !(crate::function_calls::is_callable(&*(job.heap), executor)) {
        crate::realm::type_error(job, b"Promise resolver is not a function" as &[u8]);
        return;
    }
    let mut p: crate::value::Value = crate::continuations::new_promise(job.heap);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(proto) {
        { let _a0 = ((crate::value::id(p)) as i64); let _a1 = crate::source_vm::compact_link(proto); crate::source_vm::set_parent(job.heap, _a0, _a1) };
    }
    { let _a2 = crate::value::js_undefined(); promise_executor(job, executor, _a2, p, base) };
}

pub fn promise_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut p: crate::value::Value = frame.output;
    if (frame.pc >= 8i64) {
        if (((job.operands).len() as i64) != (frame.operand_base).wrapping_add(1i64)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        let mut result: crate::value::Value = (job.operands).pop_checked();
        promise_method_step(job, frame, b, result);
        return;
    }
    if (frame.pc == 7i64) {
        { let _ix0 = ((((job.frames).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs1 = 2i64; job.frames[_ix0].pc = _rhs1; }
        { let _a2 = frame.input; crate::source_vm::get_iterator(job, _a2, -1i64) };
        return;
    }
    let mut custom: bool = (((b == crate::realm::Builtin::PromiseThen) && crate::value::is_object(p)) && ({ let _a3 = ((crate::value::id(p)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.kind == 0i8));
    if ((((job.operands).len() as i64) != (frame.operand_base).wrapping_add(1i64)) || (!(custom) && !(crate::continuations::is_promise(&*(job.heap), p)))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut value: crate::value::Value = (job.operands).pop_checked();
    if (frame.pc >= 2i64) {
        combinator_step(job, frame, b, value);
        return;
    }
    let mut threw: bool = (frame.pc == 1i64);
    if !(threw) {
        if !({ let _a4 = (((job.frames).len() as i64)).wrapping_sub(1i64); let _a5 = crate::source_vm::HandlerKind::Catch; crate::source_vm::own(&*(job), _a4, _a5) }) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        (job.handlers).pop_checked();
    }
    if custom {
        (job.frames).pop_checked();
        { let _a6 = frame.operand_base; call_capability(job, p, threw, value, _a6) };
        return;
    }
    if threw {
        if ((b != crate::realm::Builtin::Promise) || crate::value::is_object({ let _a7 = frame.input; use_capability(job, _a7) })) {
            if (job.heap.fault == crate::source_vm::Fault::None) {
                { let _a8 = ((crate::value::id(p)) as i64); crate::continuations::settle_promise(job, _a8, value, true) };
            }
        }
    } else if (b == crate::realm::Builtin::PromiseResolve) {
        { let _a9 = frame.input; resolve_then(job, p, _a9, value) };
    } else if ((b == crate::realm::Builtin::PromiseThen) || (b == crate::realm::Builtin::PromiseTry)) {
        (job.frames).pop_checked();
        { let _a10 = frame.operand_base; finish_resolution(job, p, value, _a10, p) };
        return;
    } else if (b == crate::realm::Builtin::PromiseFinally) {
        let mut wait: crate::value::Value = value;
        let mut getter: crate::value::Value = crate::value::js_undefined();
        if !(crate::continuations::is_promise(&*(job.heap), value)) {
            wait = crate::continuations::new_promise(job.heap);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            getter = resolve_or_get(job, wait, value);
        }
        if (job.heap.fault == crate::source_vm::Fault::None) {
            let mut mode: i64 = if (frame.index != 0i64) {
                4i64
            } else { 3i64 };
            { let _a11 = ((crate::value::id(wait)) as i64); let _a12 = crate::value::id(p); let _a13 = frame.input; let _a14 = crate::value::js_undefined(); let _a15 = ((mode) as u8); crate::continuations::add_reaction(job, _a11, _a12, false, _a13, _a14, _a15) };
            if ((job.heap.fault == crate::source_vm::Fault::None) && crate::value::is_object(getter)) {
                (job.frames).pop_checked();
                { let _a16 = frame.operand_base; promise_getter(job, wait, value, getter, _a16, p) };
                return;
            }
        }
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        { let _a17 = if (b == crate::realm::Builtin::PromiseResolve) {
            frame.receiver
        } else { p }; crate::source_vm::finish_native(job, frame, _a17) };
    }
}

pub fn promise_method_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin, mut value: crate::value::Value) {
    
    (job.frames).pop_checked();
    match frame.pc {
        8i64 => {
            catch_then(job, frame, value);
        },
        9i64 => {
            crate::source_vm::deliver(job, value);
        },
        10i64 => {
            after_constructor(job, frame, b, value);
        },
        11i64 => {
            { let _a0 = if (crate::value::is_null(value) || crate::value::is_undefined(value)) {
                crate::value::object(crate::realm::promise_row())
            } else { value }; create_capability(job, frame, b, _a0) };
        },
        12i64 => {
            let mut box_: crate::value::Value = frame.output;
            let mut pair: crate::source_vm::Node = { let _a1 = ((crate::value::id(box_)) as i64); *(crate::source_vm::node(&*(job.heap), _a1)) };
            if ((!(crate::value::is_object(value)) || !({ let _a2 = pair.value; crate::function_calls::is_callable(&*(job.heap), _a2) })) || !({ let _a3 = pair.namespace_value; crate::function_calls::is_callable(&*(job.heap), _a3) })) {
                crate::realm::type_error(job, b"invalid promise capability" as &[u8]);
                return;
            }
            if (b == crate::realm::Builtin::PromiseThen) {
                register_then(job, frame, box_, 2u8);
                if (job.heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::deliver(job, value);
                }
            } else {
                let mut f: crate::source_vm::Frame = frame;
                f.pc = 13i64;
                f.output = value;
                if promise_method_frame(job, f) {
                    { let _a4 = (b == crate::realm::Builtin::PromiseReject); let _a5 = frame.input; let _a6 = frame.operand_base; call_capability(job, box_, _a4, _a5, _a6) };
                }
            }
        },
        13i64 => {
            { let _a7 = frame.output; crate::source_vm::deliver(job, _a7) };
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn combinator_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin, mut value: crate::value::Value) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut item: crate::value::Value = value;
    let mut phase: i64 = frame.pc;
    if (phase == 2i64) {
        if !(crate::value::is_object(item)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        job.frames[(at) as usize].callee = item;
        next_promise(job, at);
        return;
    }
    if (phase == 3i64) {
        if !(crate::value::is_object(item)) {
            crate::realm::type_error(job, b"iterator result is not an object" as &[u8]);
            return;
        }
        job.frames[(at) as usize].input = item;
        let (mut ok, mut done) = crate::object_statics::read_field(job, at, b, item, b"done" as &[u8], 4i64);
        if !(ok) {
            return;
        }
        item = done;
        phase = 4i64;
    }
    if (phase == 4i64) {
        if crate::source_vm::truthy(&*(job.heap), item) {
            if !({ let _a0 = crate::source_vm::HandlerKind::Catch; crate::source_vm::own(&*(job), at, _a0) }) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            (job.handlers).pop_checked();
            if (b != crate::realm::Builtin::PromiseRace) {
                let mut values: crate::value::Value = { let _a1 = frame.output; let _a2 = frame.receiver; let _a3 = group_mode(b); finish_group_item(job, _a1, _a2, _a3) };
                if crate::value::is_object(values) {
                    (job.frames).pop_checked();
                    { let _a4 = frame.output; let _a5 = frame.operand_base; let _a6 = frame.output; finish_resolution(job, _a4, values, _a5, _a6) };
                    return;
                }
            }
            if (job.heap.fault == crate::source_vm::Fault::None) {
                { let _a7 = frame.output; crate::source_vm::finish_native(job, frame, _a7) };
            }
            return;
        }
        let (mut ok, mut v) = { let _a8 = job.frames[(at) as usize].input; crate::object_statics::read_field(job, at, b, _a8, b"value" as &[u8], 5i64) };
        if !(ok) {
            return;
        }
        item = v;
        phase = 5i64;
    }
    if ((phase == 5i64) && !(crate::continuations::is_promise(&*(job.heap), item))) {
        let mut q: crate::value::Value = crate::continuations::new_promise(job.heap);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        job.frames[(at) as usize].pc = 6i64;
        { let _a9 = ((job.operands).len() as i64); finish_resolution(job, q, item, _a9, q) };
        return;
    }
    if !(crate::continuations::is_promise(&*(job.heap), item)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if (b == crate::realm::Builtin::PromiseRace) {
        { let _a10 = ((crate::value::id(item)) as i64); let _a11 = crate::value::id(frame.output); let _a12 = crate::value::js_undefined(); let _a13 = crate::value::js_undefined(); crate::continuations::add_reaction(job, _a10, _a11, false, _a12, _a13, 0u8) };
    } else {
        let mut box_: crate::value::Value = frame.receiver;
        let mut array: crate::value::Value = { let _a14 = ((crate::value::id(box_)) as i64); crate::source_vm::node(&*(job.heap), _a14) }.value;
        if ((!(crate::value::is_object(array)) || ({ let _a15 = ((crate::value::id(array)) as i64); crate::source_vm::node(&*(job.heap), _a15) }.kind != 1i8)) || (frame.index < 0i64)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        if !({ let _a16 = frame.index; let _a17 = crate::value::js_undefined(); crate::source_vm::set_element(job.heap, array, _a16, _a17) }) {
            return;
        }
        job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
        { let _a18 = ((crate::value::id(box_)) as i64); crate::source_vm::node_mut(job.heap, _a18) }.namespace_value = crate::value::number((((frame.index).wrapping_add(2i64)) as f64));
        { let _a19 = ((crate::value::id(item)) as i64); let _a20 = crate::value::id(frame.output); let _a21 = crate::value::number(((frame.index) as f64)); let _a22 = group_mode(b); crate::continuations::add_reaction(job, _a19, _a20, false, box_, _a21, _a22) };
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        next_promise(job, at);
    }
}

pub fn next_promise(job: &mut crate::source_vm::Job<'_>, at: i64) {
    let mut record: crate::value::Value = job.frames[(at) as usize].callee;
    let mut it: crate::value::Value = crate::object_statics::record_field(job, record, b"iterator" as &[u8]);
    let mut next: crate::value::Value = crate::object_statics::record_field(job, record, b"next" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::function_calls::is_callable(&*(job.heap), next)) {
        crate::realm::type_error(job, b"iterator next is not a function" as &[u8]);
        return;
    }
    job.frames[(at) as usize].pc = 3i64;
    { let _ix0 = (at) as usize; let _rhs1 = crate::value::js_undefined(); job.frames[_ix0].input = _rhs1; }
    { let _a2 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, next, it, &[], _a2, false) };
}

pub fn group_mode(mut b: crate::realm::Builtin) -> u8 {
    if (b == crate::realm::Builtin::PromiseAllSettled) {
        return 6u8;
    }
    if (b == crate::realm::Builtin::PromiseAny) {
        return 7u8;
    }
    return 5u8;
}

