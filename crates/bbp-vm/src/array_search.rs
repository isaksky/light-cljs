// Emitted from crates/big-boy-pants-js/src/array_search.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const search_pc__Length: i64 = 0i64;
pub const search_pc__FromIndex: i64 = 1i64;
pub const search_pc__Visit: i64 = 2i64;
pub const search_pc__Has: i64 = 3i64;
pub const search_pc__Element: i64 = 4i64;

#[inline(always)]
pub fn array_search(mut b: crate::realm::Builtin) -> bool {
    return ((((b == crate::realm::Builtin::ArrayPrototypeIndexOf) || (b == crate::realm::Builtin::ArrayPrototypeLastIndexOf)) || (b == crate::realm::Builtin::ArrayPrototypeIncludes)) || (b == crate::realm::Builtin::ArrayPrototypeAt));
}

pub fn start_array_search(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    let mut at_index: bool = (b == crate::realm::Builtin::ArrayPrototypeAt);
    let mut target: crate::value::Value = if at_index {
        crate::value::js_undefined()
    } else { crate::realm::arg(args, 0i64) };
    let mut from: crate::value::Value = if at_index {
        crate::realm::arg(args, 0i64)
    } else { crate::realm::arg(args, 1i64) };
    let mut passed: bool = (at_index || (((args).len() as i64) > 1i64));
    let mut o: crate::value::Value = crate::realm::to_object(job, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: from, receiver: target, argument_count: 0i64, input: o, output: crate::value::boolean(passed), index: 0i64, native: crate::source_vm::Native::ArrayMethod { which: b, }, }; (job.frames).push(_pv0) };
    crate::array_methods::get_named(job, b, o, b"length" as &[u8]);
}

pub fn array_search_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    match frame.pc {
        0i64 => {
            let (mut len, mut done) = crate::array_methods::length_value(job, b);
            if !(done) {
                return;
            }
            { let _ix0 = (at) as usize; let _rhs1 = ((len) as i64); job.frames[_ix0].argument_count = _rhs1; }
            if ((len == 0.0f64) && (b != crate::realm::Builtin::ArrayPrototypeAt)) {
                { let _a2 = search_miss(b); crate::source_vm::finish_native(job, frame, _a2) };
                return;
            }
            job.frames[(at) as usize].pc = 1i64;
            let mut f: crate::value::Value = { let _a3 = frame.callee; crate::source_vm::form_value(job.heap, _a3) };
            if crate::value::is_object(f) {
                if !(crate::source_vm::convertible(&*(job.heap), f)) {
                    crate::realm::unsupported_step(job, b, b"ToNumber of a light-cljs runtime value" as &[u8]);
                    return;
                }
                if crate::array_methods::push_operand(job, f) {
                    { let _a4 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a4, true, 1i64, 1i64) };
                }
                return;
            }
            crate::array_methods::push_operand(job, f);
        },
        1i64 => {
            let mut v: crate::value::Value = (job.operands).pop_checked();
            let mut n: f64 = crate::coerce::to_integer_or_infinity(crate::realm::primitive_number(job, b, v));
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let mut len: f64 = ((frame.argument_count) as f64);
            let mut k: f64 = 0.0f64;
            if (b == crate::realm::Builtin::ArrayPrototypeLastIndexOf) {
                k = if !(crate::value::flag(frame.output)) {
                    (len - 1.0f64)
                } else if (n >= 0.0f64) {
                    crate::gs_std_std::min__f64(n, (len - 1.0f64))
                } else { (len + n) };
            } else if (b == crate::realm::Builtin::ArrayPrototypeAt) {
                k = if (n >= 0.0f64) {
                    n
                } else { (len + n) };
            } else {
                k = if (n >= 0.0f64) {
                    n
                } else { crate::gs_std_std::max__f64((len + n), 0.0f64) };
            }
            if ((!((k >= 0.0f64)) || (k >= len)) || (k == f64::INFINITY)) {
                { let _a5 = search_miss(b); crate::source_vm::finish_native(job, frame, _a5) };
                return;
            }
            { let _ix6 = (at) as usize; let _rhs7 = ((k) as i64); job.frames[_ix6].index = _rhs7; }
            job.frames[(at) as usize].pc = 2i64;
        },
        2i64 => {
            search_visit(job, at, b);
        },
        3i64 => {
            job.frames[(at) as usize].pc = 2i64;
            if { let _a8 = (job.operands).pop_checked(); crate::source_vm::truthy(&*(job.heap), _a8) } {
                search_get(job, at, b);
            } else {
                search_advance(job, at, b);
            }
        },
        _ => {
            let mut v: crate::value::Value = (job.operands).pop_checked();
            job.frames[(at) as usize].pc = 2i64;
            search_element(job, at, b, v);
        },
    }
}

#[inline(always)]
pub fn search_miss(mut b: crate::realm::Builtin) -> crate::value::Value {
    return if (b == crate::realm::Builtin::ArrayPrototypeIncludes) {
        crate::value::boolean(false)
    } else if (b == crate::realm::Builtin::ArrayPrototypeAt) {
        crate::value::js_undefined()
    } else { crate::value::number(-1.0f64) };
}

pub fn search_visit(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    let mut o: crate::value::Value = job.frames[(at) as usize].input;
    let mut len: i64 = job.frames[(at) as usize].argument_count;
    let mut visited: i64 = 0i64;
    loop {
        let mut k: i64 = job.frames[(at) as usize].index;
        if ((k < 0i64) || (k >= len)) {
            { let _a0 = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize); let _a1 = search_miss(b); crate::source_vm::finish_native(job, _a0, _a1) };
            return;
        }
        if (visited == search_batch()) {
            return;
        }
        if ((visited > 0i64) && !(crate::source_vm::charge(job.heap, 1i64))) {
            return;
        }
        visited = (visited).wrapping_add(1i64);
        if (({ let _a2 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind == 1i8) && !(crate::source_vm::initialized({ let _a3 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a3) }))) {
            let (mut v, mut found) = crate::source_vm::own_element(job.heap, o, k);
            if found {
                if search_element(job, at, b, v) {
                    return;
                }
                continue;
            }
        }
        if ((b == crate::realm::Builtin::ArrayPrototypeIndexOf) || (b == crate::realm::Builtin::ArrayPrototypeLastIndexOf)) {
            let mut key: crate::value::Value = crate::source_vm::index_key(job.heap, k);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let mut has: bool = crate::source_vm::has_property(job.heap, o, key);
            if crate::proxy::proxy_pending(&*(job.heap), 5i64) {
                job.frames[(at) as usize].pc = 3i64;
                { let _a4 = crate::value::js_undefined(); let _a5 = crate::value::js_undefined(); crate::proxy::proxy_take(job, 5i64, _a4, _a5, false) };
                return;
            }
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if !(has) {
                search_advance(job, at, b);
                continue;
            }
        }
        if search_get(job, at, b) {
            return;
        }
    }
}

#[inline(always)]
pub const fn search_batch() -> i64 {
    return 1024i64;
}

pub fn search_element(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut v: crate::value::Value) -> bool {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    if (b == crate::realm::Builtin::ArrayPrototypeAt) {
        crate::source_vm::finish_native(job, frame, v);
        return true;
    }
    let mut x: crate::value::Value = { let _a0 = frame.receiver; crate::source_vm::form_value(job.heap, _a0) };
    let mut y: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    let mut hit: bool = (crate::source_vm::equal(job.heap, x, y) || (((((b == crate::realm::Builtin::ArrayPrototypeIncludes) && crate::value::is_number(x)) && crate::value::is_number(y)) && (crate::value::num(x) != crate::value::num(x))) && (crate::value::num(y) != crate::value::num(y))));
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return true;
    }
    if hit {
        { let _a1 = if (b == crate::realm::Builtin::ArrayPrototypeIncludes) {
            crate::value::boolean(true)
        } else { crate::value::number(((frame.index) as f64)) }; crate::source_vm::finish_native(job, frame, _a1) };
        return true;
    }
    search_advance(job, at, b);
    return false;
}

#[inline(always)]
pub fn search_advance(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(if (b == crate::realm::Builtin::ArrayPrototypeLastIndexOf) {
        -1i64
    } else { 1i64 });
}

pub fn search_get(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> bool {
    
    let mut o: crate::value::Value = job.frames[(at) as usize].input;
    let mut key: crate::value::Value = { let _a0 = job.frames[(at) as usize].index; crate::source_vm::index_key(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return true;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, o, key);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return true;
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = 4i64;
        crate::array_callbacks::run_getter(job, b, getter, o);
        return true;
    }
    return search_element(job, at, b, v);
}

