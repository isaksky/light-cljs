// Emitted from crates/big-boy-pants-js/src/async_generators.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const request__Promise: i64 = 0i64;
pub const request__Argument: i64 = 1i64;
pub const request__Kind: i64 = 2i64;
pub const request__Next: i64 = 3i64;
pub const requests__Head: i64 = 0i64;
pub const requests__Tail: i64 = 1i64;
pub const async_resume_pc__AfterGetter: i64 = 5i64;

pub fn async_generator_method(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::AsyncGeneratorNext) || (b == crate::realm::Builtin::AsyncGeneratorThrow)) || (b == crate::realm::Builtin::AsyncGeneratorReturn));
}

pub fn start_async_resume(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut g: crate::value::Value, mut value: crate::value::Value, base: i64) {
    
    let mut p: crate::value::Value = crate::continuations::new_promise(job.heap);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if ((!(crate::value::is_object(g)) || ({ let _a0 = ((crate::value::id(g)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 20i8)) || !(crate::value::is_object({ let _a1 = ((crate::value::id(g)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value))) {
        let mut e: crate::value::Value = { let _a2 = crate::realm::fault_type(crate::source_vm::Fault::TypeError); let _a3 = crate::source_vm::error_code(crate::source_vm::Fault::TypeError); let _a4 = crate::source_vm::text(job.heap, b"not an async generator" as &[u8]); crate::realm::error_object(job.heap, _a2, _a3, _a4) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a5 = ((crate::value::id(p)) as i64); crate::continuations::settle_promise(job, _a5, e, true) };
            crate::source_vm::deliver(job, p);
        }
        return;
    }
    if !({ let _a6 = ((crate::value::id(g)) as i64); crate::source_vm::writable(&*(job), _a6) }) {
        { let _a7 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a7, b"an async generator's queue" as &[u8]) };
        return;
    }
    let mut queue: crate::value::Value = { let _a8 = ((crate::value::id(g)) as i64); crate::source_vm::node(&*(job.heap), _a8) }.value;
    if (!(request_array(&*(job.heap), queue, 2i64)) || !({ let _a9 = ((crate::value::id(queue)) as i64); crate::source_vm::writable(&*(job), _a9) })) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut links: u32 = { let _a10 = ((crate::value::id(queue)) as i64); crate::source_vm::node(&*(job.heap), _a10) }.start;
    let mut tail: crate::value::Value = { let _a11 = (((links).wrapping_add(1u32)) as i64); crate::source_vm::slot(&*(job.heap), _a11) };
    let mut kind: u8 = if (b == crate::realm::Builtin::AsyncGeneratorNext) {
        0u8
    } else if (b == crate::realm::Builtin::AsyncGeneratorThrow) {
        2u8
    } else { 1u8 };
    let mut item: crate::value::Value = { let _a12: [crate::value::Value; 4] = [p, value, crate::value::number(((kind) as f64)), crate::value::js_undefined()]; crate::regexp_object::new_array(job.heap, &_a12[..]) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(tail) {
        if (!(request_array(&*(job.heap), tail, 4i64)) || !({ let _a13 = ((crate::value::id(tail)) as i64); crate::source_vm::writable(&*(job), _a13) })) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        let mut head: crate::value::Value = { let _a14 = (((links).wrapping_add(0u32)) as i64); crate::source_vm::slot(&*(job.heap), _a14) };
        let mut resume: bool = (({ let _a15 = ((crate::value::id(g)) as i64); crate::source_vm::node(&*(job.heap), _a15) }.length != 2u32) && ready_request(job.heap, head));
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if (resume && (((job.frames).len() as i64) >= job.heap.limits.frames)) {
            job.heap.fault = crate::source_vm::Fault::StackLimit;
            return;
        }
        { let _a16 = ((({ let _a17 = ((crate::value::id(tail)) as i64); crate::source_vm::node(&*(job.heap), _a17) }.start).wrapping_add(3u32)) as i64); crate::source_vm::set_slot(job.heap, _a16, item) };
        { let _a18 = (((links).wrapping_add(1u32)) as i64); crate::source_vm::set_slot(job.heap, _a18, item) };
        if !(resume) {
            crate::source_vm::deliver(job, p);
            return;
        }
        { let _pv19 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: p, receiver: p, argument_count: 0i64, input: g, output: crate::value::js_undefined(), index: 1i64, native: crate::source_vm::Native::None, }; (job.frames).push(_pv19) };
        select_request(job, head);
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    { let _a20 = (((links).wrapping_add(0u32)) as i64); crate::source_vm::set_slot(job.heap, _a20, item) };
    { let _a21 = (((links).wrapping_add(1u32)) as i64); crate::source_vm::set_slot(job.heap, _a21, item) };
    { let _pv22 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: p, receiver: p, argument_count: 0i64, input: g, output: value, index: 1i64, native: crate::source_vm::Native::Resume { kind: kind, }, }; (job.frames).push(_pv22) };
}

pub fn request_array(h: &crate::source_vm::Heap, mut a: crate::value::Value, len: i64) -> bool {
    if !(crate::value::is_object(a)) {
        return false;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(h, _a0) });
    return ((((n.kind == 1i8) && !(crate::source_vm::initialized(&n))) && (((n.count) as i64) == len)) && (((n.length) as i64) == len));
}

pub fn ready_request(h: &mut crate::source_vm::Heap, mut head: crate::value::Value) -> bool {
    if crate::value::is_undefined(head) {
        return false;
    }
    if !(request_array(&*(h), head, 4i64)) {
        h.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    let mut p: crate::value::Value = { let _a0 = ((({ let _a1 = ((crate::value::id(head)) as i64); crate::source_vm::node(&*(h), _a1) }.start).wrapping_add(0u32)) as i64); crate::source_vm::slot(&*(h), _a0) };
    if !(crate::continuations::is_promise(&*(h), p)) {
        h.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    return ({ let _a2 = ((crate::value::id(p)) as i64); crate::continuations::promise_state(&*(h), _a2) }.activation == crate::value::no_row());
}

pub fn select_request(job: &mut crate::source_vm::Job<'_>, mut next: crate::value::Value) {
    
    if !(request_array(&*(job.heap), next, 4i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut at: u32 = { let _a0 = ((crate::value::id(next)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.start;
    let mut promise: crate::value::Value = { let _a1 = (((at).wrapping_add(0u32)) as i64); crate::source_vm::slot(&*(job.heap), _a1) };
    let mut kind: crate::value::Value = { let _a2 = (((at).wrapping_add(2u32)) as i64); crate::source_vm::slot(&*(job.heap), _a2) };
    if ((!(crate::continuations::is_promise(&*(job.heap), promise)) || !(crate::value::is_number(kind))) || !((((crate::value::num(kind) == 0.0f64) || (crate::value::num(kind) == 1.0f64)) || (crate::value::num(kind) == 2.0f64)))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut top: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    job.frames[(top) as usize].pc = 0i64;
    job.frames[(top) as usize].callee = promise;
    { let _ix3 = (top) as usize; let _rhs4 = { let _a5 = (((at).wrapping_add(1u32)) as i64); crate::source_vm::slot(&*(job.heap), _a5) }; job.frames[_ix3].output = _rhs4; }
    { let _ix6 = (top) as usize; let _rhs7 = crate::source_vm::Native::Resume { kind: ((crate::value::num(kind)) as u8), }; job.frames[_ix6].native = _rhs7; }
}

pub fn async_resume_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, kind: i64) {
    
    let mut g: u32 = crate::value::id(frame.input);
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (frame.pc == 5i64) {
        if ((((job.operands).len() as i64) != (frame.operand_base).wrapping_add(1i64)) || !(crate::value::is_undefined((job.operands).pop_checked()))) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        let mut queue: crate::value::Value = crate::source_vm::node(&*(job.heap), ((g) as i64)).value;
        if !(request_array(&*(job.heap), queue, 2i64)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        let mut head: crate::value::Value = { let _a0 = ((({ let _a1 = ((crate::value::id(queue)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.start).wrapping_add(0u32)) as i64); crate::source_vm::slot(&*(job.heap), _a0) };
        if ready_request(job.heap, head) {
            job.frames[(at) as usize].pc = 0i64;
        } else if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a2 = frame.receiver; crate::source_vm::finish_native(job, frame, _a2) };
        }
        return;
    }
    if (frame.pc == 0i64) {
        let mut state: u32 = crate::source_vm::node(&*(job.heap), ((g) as i64)).length;
        if ((state == 3u32) || ((state == 0u32) && (kind != 0i64))) {
            crate::continuations::complete_generator(job.heap, ((g) as i64));
            if (kind == 1i64) {
                job.frames[(at) as usize].pc = 4i64;
                { let _a3 = crate::source_vm::HandlerKind::Catch; crate::source_vm::push_handler(job, at, _a3, 3i64) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                { let _pv4 = frame.output; (job.operands).push(_pv4) };
                { let _a5 = frame.callee; let _a6 = frame.receiver; crate::continuations::await_request(job, at, _a5, _a6, 4i64) };
                return;
            }
            { let _a7 = if (kind == 2i64) {
                frame.output
            } else { crate::value::js_undefined() }; let _a8 = (kind == 2i64); complete_request(job, frame, _a7, _a8, true) };
            return;
        }
        if ((state == 2u32) || !(crate::source_vm::writable(&*(job), ((g) as i64)))) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        let mut row: u32 = crate::source_vm::node(&*(job.heap), ((g) as i64)).function;
        if !({ let _a9 = if (state == 1u32) {
            2i64
        } else { 0i64 }; crate::continuations::attach_fits(&*(job), ((row) as i64), _a9) }) {
            job.heap.fault = crate::source_vm::Fault::StackLimit;
            return;
        }
        { let _a10 = crate::source_vm::HandlerKind::Catch; crate::source_vm::push_handler(job, at, _a10, 3i64) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        job.frames[(at) as usize].pc = 1i64;
        crate::source_vm::node_mut(job.heap, ((g) as i64)).length = 2u32;
        if !(crate::continuations::attach(job, ((row) as i64))) {
            return;
        }
        if (state == 1u32) {
            { let _pv11 = frame.output; (job.operands).push(_pv11) };
            { let _pv12 = crate::value::number(((kind) as f64)); (job.operands).push(_pv12) };
        }
        return;
    }
    if (frame.pc != 3i64) {
        if !({ let _a13 = crate::source_vm::HandlerKind::Catch; crate::source_vm::own(&*(job), at, _a13) }) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        (job.handlers).pop_checked();
    }
    let mut value: crate::value::Value = (job.operands).pop_checked();
    { let _a14 = (frame.pc == 3i64); let _a15 = ((frame.pc != 1i64) || (crate::source_vm::node(&*(job.heap), ((g) as i64)).length != 1u32)); complete_request(job, frame, value, _a14, _a15) };
}

pub fn complete_request(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut value: crate::value::Value, rejected: bool, done: bool) {
    
    let mut g: crate::value::Value = frame.input;
    let mut queue: crate::value::Value = { let _a0 = ((crate::value::id(g)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value;
    if (!(request_array(&*(job.heap), queue, 2i64)) || !({ let _a1 = ((crate::value::id(queue)) as i64); crate::source_vm::writable(&*(job), _a1) })) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut links: u32 = { let _a2 = ((crate::value::id(queue)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.start;
    let mut head: crate::value::Value = { let _a3 = (((links).wrapping_add(0u32)) as i64); crate::source_vm::slot(&*(job.heap), _a3) };
    if (!(request_array(&*(job.heap), head, 4i64)) || !({ let _a4 = frame.callee; crate::continuations::is_promise(&*(job.heap), _a4) })) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut row: u32 = { let _a5 = ((crate::value::id(head)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.start;
    if ({ let _a6 = (((row).wrapping_add(0u32)) as i64); crate::source_vm::slot(&*(job.heap), _a6) } != frame.callee) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if done {
        { let _a7 = ((crate::value::id(g)) as i64); crate::continuations::complete_generator(job.heap, _a7) };
    }
    let mut result: crate::value::Value = crate::value::js_undefined();
    let mut getter: crate::value::Value = crate::value::js_undefined();
    if rejected {
        { let _a8 = ((crate::value::id(frame.callee)) as i64); crate::continuations::settle_promise(job, _a8, value, true) };
    } else {
        result = crate::continuations::iter_result(job, value, done);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        getter = { let _a9 = frame.callee; crate::promises::resolve_or_get(job, _a9, result) };
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut next: crate::value::Value = { let _a10 = (((row).wrapping_add(3u32)) as i64); crate::source_vm::slot(&*(job.heap), _a10) };
    { let _a11 = (((links).wrapping_add(0u32)) as i64); crate::source_vm::set_slot(job.heap, _a11, next) };
    if crate::value::is_undefined(next) {
        { let _a12 = (((links).wrapping_add(1u32)) as i64); let _a13 = crate::value::js_undefined(); crate::source_vm::set_slot(job.heap, _a12, _a13) };
        if crate::value::is_object(getter) {
            (job.frames).pop_checked();
            { let _a14 = frame.callee; let _a15 = frame.operand_base; let _a16 = frame.receiver; crate::promises::promise_getter(job, _a14, result, getter, _a15, _a16) };
        } else {
            { let _a17 = frame.receiver; crate::source_vm::finish_native(job, frame, _a17) };
        }
        return;
    }
    select_request(job, next);
    if ((job.heap.fault == crate::source_vm::Fault::None) && crate::value::is_object(getter)) {
        { let _ix18 = ((((job.frames).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs19 = 5i64; job.frames[_ix18].pc = _rhs19; }
        { let _a20 = frame.callee; let _a21 = frame.operand_base; let _a22 = crate::value::js_undefined(); crate::promises::promise_getter(job, _a20, result, getter, _a21, _a22) };
    }
}

