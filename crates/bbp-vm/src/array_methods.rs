// Emitted from crates/big-boy-pants-js/src/array_methods.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn push_operand(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> bool {
    if (((job.operands).len() as i64) >= (job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return false;
    }
    (job.operands).push(v);
    return true;
}

#[inline(always)]
pub fn max_safe_integer() -> f64 {
    return 9007199254740991.0f64;
}

pub fn get_named(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut o: crate::value::Value, name: &[u8]) {
    
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, name);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, o, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(getter) {
        crate::array_callbacks::run_getter(job, b, getter, o);
    } else {
        push_operand(job, v);
    }
}

pub fn length_value(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin) -> (f64, bool) {
    
    let mut v: crate::value::Value = { let _a0 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a0) };
    if crate::value::is_object(v) {
        if !(crate::source_vm::convertible(&*(job.heap), v)) {
            crate::realm::unsupported_step(job, b, b"ToNumber of a light-cljs runtime value" as &[u8]);
            return (0.0f64, false);
        }
        (job.operands).push(v);
        { let _a1 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a1, true, 1i64, 1i64) };
        return (0.0f64, false);
    }
    let mut n: f64 = crate::realm::primitive_number(job, b, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return (0.0f64, false);
    }
    return (if !((n > 0.0f64)) {
        0.0f64
    } else { crate::gs_std_std::min__f64(crate::gs_std_math::trunc__f64(n), max_safe_integer()) }, true);
}

pub fn set_or_throw(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut o: crate::value::Value, mut k: crate::value::Value, mut v: crate::value::Value) -> bool {
    
    if (!({ let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::writable(&*(job), _a0) }) && !({ let _a1 = ((crate::value::id(o)) as i64); crate::regexp_object::shared_regexp(&*(job.heap), _a1) })) {
        crate::source_vm::image_write(job, k, b"" as &[u8]);
        return false;
    }
    crate::source_vm::prepare_function(job, o, k, true);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let (mut setter, mut ok) = crate::source_vm::write(job.heap, o, k, v);
    crate::regexp_object::shared_regexp_wording(job, o);
    if crate::proxy::proxy_pending(&*(job.heap), 4i64) {
        crate::proxy::proxy_take(job, 4i64, o, v, true);
        return (job.heap.fault == crate::source_vm::Fault::None);
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if crate::value::is_object(setter) {
        { let _a2: [crate::value::Value; 1] = [v]; crate::function_calls::call_accessor(job, setter, o, &_a2[..]) };
        return (job.heap.fault == crate::source_vm::Fault::None);
    }
    if !(ok) {
        { let _a3 = crate::source_vm::Fault::TypeError; crate::source_vm::named_error(job, _a3, b"cannot set property '" as &[u8], k, b"'" as &[u8]) };
        return false;
    }
    crate::source_vm::record(job, o, k, v);
    return false;
}

pub fn start_array_method(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) -> i64 {
    
    let mut o: crate::value::Value = crate::realm::to_object(job, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return -1i64;
    }
    if (b == crate::realm::Builtin::ArrayPrototypePush) {
        let mut r: i64 = push_fast(job, o, args);
        if (r != -1i64) {
            return if (r >= 0i64) {
                r
            } else { -1i64 };
        }
    }
    let mut items: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if (b == crate::realm::Builtin::ArrayPrototypePush) {
        (items).append_slice(&(args)[..]);
    }
    let mut separator: crate::value::Value = if (b == crate::realm::Builtin::ArrayPrototypeJoin) {
        crate::realm::arg(args, 0i64)
    } else { crate::value::js_undefined() };
    (job.operands).truncate_checked((base) as usize);
    (job.operands).append_slice(&(&(items)[..])[..]);
    if !(push_method_frame(job, b, o, separator, base)) {
        return -1i64;
    }
    if (b == crate::realm::Builtin::ArrayPrototypeToString) {
        get_named(job, b, o, b"join" as &[u8]);
        return -1i64;
    }
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    { let _ix0 = (at) as usize; let _rhs1 = ((items).len() as i64); job.frames[_ix0].argument_count = _rhs1; }
    job.frames[(at) as usize].pc = 0i64;
    if (b == crate::realm::Builtin::ArrayPrototypeJoin) {
        { let _ix2 = (at) as usize; let _rhs3 = crate::value::number(0.0f64); job.frames[_ix2].output = _rhs3; }
    }
    get_named(job, b, o, b"length" as &[u8]);
    return -1i64;
}

pub fn push_fast(job: &mut crate::source_vm::Job<'_>, mut o: crate::value::Value, items: &[crate::value::Value]) -> i64 {
    
    if (!(crate::source_vm::dense_access(job, o)) || !({ let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::writable(&*(job), _a0) })) {
        return -1i64;
    }
    let mut len: i64 = (({ let _a1 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.length) as i64);
    if ((len).wrapping_add(((items).len() as i64)) > 4294967295i64) {
        return -1i64;
    }
    for (_i2, &v) in (items)[..].iter().enumerate() {
        let i: i64 = _i2 as i64;
        if !({ let _a3 = (len).wrapping_add(i); crate::source_vm::set_element(job.heap, o, _a3, v) }) {
            return -2i64;
        }
    }
    return (len).wrapping_add(((items).len() as i64));
}

pub fn push_method_frame(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut o: crate::value::Value, mut receiver: crate::value::Value, base: i64) -> bool {
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return false;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 1i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: receiver, argument_count: 0i64, input: o, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::ArrayMethod { which: b, }, }; (job.frames).push(_pv0) };
    return true;
}

pub fn array_native(mut b: crate::realm::Builtin) -> bool {
    return (((array_method(b) || crate::array_callbacks::array_callback(b)) || crate::array_search::array_search(b)) || crate::array_mutators::array_mutator(b));
}

#[inline(always)]
pub fn array_method(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::ArrayPrototypePush) || (b == crate::realm::Builtin::ArrayPrototypeJoin)) || (b == crate::realm::Builtin::ArrayPrototypeToString));
}

pub fn array_method_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    match b {
        crate::realm::Builtin::ArrayPrototypePush => {
            push_step(job, frame);
        },
        crate::realm::Builtin::ArrayPrototypeJoin => {
            join_step(job, frame);
        },
        crate::realm::Builtin::ArrayPrototypeToString => {
            to_string_step(job, frame);
        },
        _ => if crate::array_search::array_search(b) {
            crate::array_search::array_search_step(job, frame, b);
        } else if crate::array_mutators::array_mutator(b) {
            crate::array_mutators::array_mutator_step(job, frame, b);
        } else {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn push_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypePush;
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut n: i64 = frame.argument_count;
    match frame.pc {
        0i64 => {
            let (mut len, mut done) = length_value(job, b);
            if !(done) {
                return;
            }
            if (((n) as f64) > (max_safe_integer() - len)) {
                crate::realm::type_error(job, b"array-like length exceeds 2^53 - 1" as &[u8]);
                return;
            }
            { let _ix0 = (at) as usize; let _rhs1 = crate::value::number(len); job.frames[_ix0].output = _rhs1; }
            job.frames[(at) as usize].pc = 1i64;
        },
        1i64 => {
            let mut len: f64 = crate::value::num(frame.output);
            if (frame.index < n) {
                let mut k: crate::value::Value = { let _a2 = (((len) as i64)).wrapping_add(frame.index); crate::source_vm::index_key(job.heap, _a2) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                job.frames[(at) as usize].pc = 2i64;
                if (!({ let _a3 = frame.input; let _a4 = job.operands[((frame.operand_base).wrapping_add(frame.index)) as usize]; set_or_throw(job, b, _a3, k, _a4) }) && (job.heap.fault == crate::source_vm::Fault::None)) {
                    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
                    job.frames[(at) as usize].pc = 1i64;
                }
                return;
            }
            let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"length" as &[u8]);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            job.frames[(at) as usize].pc = 3i64;
            if (!({ let _a5 = frame.input; let _a6 = crate::value::number((len + ((n) as f64))); set_or_throw(job, b, _a5, k, _a6) }) && (job.heap.fault == crate::source_vm::Fault::None)) {
                { let _a7 = crate::value::number((len + ((n) as f64))); crate::source_vm::finish_native(job, frame, _a7) };
            }
        },
        2i64 => {
            (job.operands).pop_checked();
            job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
            job.frames[(at) as usize].pc = 1i64;
        },
        _ => {
            (job.operands).pop_checked();
            { let _a8 = crate::value::number((crate::value::num(frame.output) + ((n) as f64))); crate::source_vm::finish_native(job, frame, _a8) };
        },
    }
}

pub fn join_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeJoin;
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    match frame.pc {
        0i64 => {
            let (mut len, mut done) = length_value(job, b);
            if !(done) {
                return;
            }
            { let _ix0 = (at) as usize; let _rhs1 = ((len) as i64); job.frames[_ix0].argument_count = _rhs1; }
            job.frames[(at) as usize].pc = 1i64;
        },
        1i64 => {
            let mut s: crate::value::Value = { let _a2 = frame.receiver; crate::source_vm::form_value(job.heap, _a2) };
            if crate::value::is_undefined(s) {
                { let _ix3 = (at) as usize; let _rhs4 = crate::source_vm::key_named(job.heap, b"," as &[u8]); job.frames[_ix3].receiver = _rhs4; }
                job.frames[(at) as usize].pc = 3i64;
                return;
            }
            if crate::value::is_object(s) {
                if !(crate::source_vm::convertible(&*(job.heap), s)) {
                    crate::realm::unsupported_step(job, b, b"ToString of a light-cljs runtime value" as &[u8]);
                    return;
                }
                job.frames[(at) as usize].pc = 2i64;
                if push_operand(job, s) {
                    { let _a5 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a5, true, 1i64, 1i64) };
                }
                return;
            }
            let mut t: crate::value::Value = crate::realm::primitive_string(job, b, s);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            job.frames[(at) as usize].receiver = t;
            job.frames[(at) as usize].pc = 3i64;
        },
        2i64 => {
            { let _ix6 = (at) as usize; let _rhs7 = (job.operands).pop_checked(); job.frames[_ix6].receiver = _rhs7; }
            job.frames[(at) as usize].pc = 3i64;
        },
        3i64 => {
            join_visit(job, at);
        },
        4i64 => {
            { let _a8 = (job.operands).pop_checked(); join_element(job, at, _a8) };
        },
        _ => if { let _a9 = (job.operands).pop_checked(); join_piece(job, at, _a9) } {
            job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
            job.frames[(at) as usize].pc = 3i64;
        },
    }
}

pub fn join_visit(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeJoin;
    let mut k: i64 = job.frames[(at) as usize].index;
    let mut o: crate::value::Value = job.frames[(at) as usize].input;
    if (k >= job.frames[(at) as usize].argument_count) {
        join_finish(job, at);
        return;
    }
    if ((k > 0i64) && !({ let _a0 = job.frames[(at) as usize].receiver; join_piece(job, at, _a0) })) {
        return;
    }
    if (({ let _a1 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.kind == 1i8) && !(crate::source_vm::initialized({ let _a2 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a2) }))) {
        let (mut v, mut found) = crate::source_vm::own_element(job.heap, o, k);
        if found {
            join_element(job, at, v);
            return;
        }
    }
    let mut key: crate::value::Value = crate::source_vm::index_key(job.heap, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, o, key);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = 4i64;
        crate::array_callbacks::run_getter(job, b, getter, o);
        return;
    }
    join_element(job, at, v);
}

pub fn join_finish(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut count: i64 = (((job.operands).len() as i64)).wrapping_sub(frame.operand_base);
    let mut r: crate::value::Value = crate::value::js_undefined();
    if (count == 0i64) {
        r = crate::source_vm::key_named(job.heap, b"" as &[u8]);
    } else if (count == 1i64) {
        r = job.operands[(frame.operand_base) as usize];
    } else {
        let mut units: i64 = ((crate::value::num(frame.output)) as i64);
        if (!(crate::source_vm::units_fit(&*(job.heap), units)) || ((((job.heap.strings).len() as i64)).wrapping_sub(job.heap.image.strings) >= job.heap.limits.units)) {
            crate::source_vm::memory(job.heap);
            return;
        }
        let mut wide: bool = false;
        for &p in (&mut (job.operands)[(frame.operand_base) as usize..])[..].iter() {
            if { let _a0 = ((crate::value::sid(p)) as i64); crate::source_vm::header(&*(job.heap), _a0) }.wide {
                wide = true;
            }
        }
        if wide {
            let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
            for &p in (&mut (job.operands)[(frame.operand_base) as usize..])[..].iter() {
                crate::source_vm::append_utf16(&*(job.heap), p, &mut out);
            }
            r = crate::source_vm::import_text(job.heap, &(out)[..]);
        } else {
            let mut out: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
            for &p in (&mut (job.operands)[(frame.operand_base) as usize..])[..].iter() {
                (out).append_slice(&({ let _a1 = { let _a2 = ((crate::value::sid(p)) as i64); crate::source_vm::header(&*(job.heap), _a2) }; crate::source_vm::narrow_run(&*(job.heap), _a1) })[..]);
            }
            r = { let _a3 = crate::source_vm::add_latin1(job.heap, &(out)[..]); let _a4 = ((out).len() as i64); crate::source_vm::string_ref(job.heap, _a3, _a4, false) };
        }
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    crate::source_vm::finish_native(job, frame, r);
}

pub fn join_piece(job: &mut crate::source_vm::Job<'_>, at: i64, mut s: crate::value::Value) -> bool {
    
    let mut n: i64 = crate::source_vm::str_len(&*(job.heap), s);
    if (n == 0i64) {
        return true;
    }
    let mut units: f64 = (crate::value::num(job.frames[(at) as usize].output) + ((n) as f64));
    if !({ let _a0 = ((units) as i64); crate::source_vm::units_fit(&*(job.heap), _a0) }) {
        return crate::source_vm::memory(job.heap);
    }
    if (!(crate::source_vm::charge(job.heap, n)) || !(push_operand(job, s))) {
        return false;
    }
    { let _ix1 = (at) as usize; let _rhs2 = crate::value::number(units); job.frames[_ix1].output = _rhs2; }
    return true;
}

pub fn join_element(job: &mut crate::source_vm::Job<'_>, at: i64, mut value: crate::value::Value) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeJoin;
    let mut v: crate::value::Value = crate::source_vm::form_value(job.heap, value);
    let mut s: crate::value::Value = crate::value::js_undefined();
    if (crate::value::tag(v) <= 1i64) {
    } else if crate::value::is_object(v) {
        if !(crate::source_vm::convertible(&*(job.heap), v)) {
            crate::realm::unsupported_step(job, b, b"ToString of a light-cljs runtime value" as &[u8]);
            return;
        }
        job.frames[(at) as usize].pc = 5i64;
        if push_operand(job, v) {
            { let _a0 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a0, true, 1i64, 1i64) };
        }
        return;
    } else {
        s = crate::realm::primitive_string(job, b, v);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
    }
    if (crate::value::is_string(s) && !(join_piece(job, at, s))) {
        return;
    }
    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
    job.frames[(at) as usize].pc = 3i64;
}

pub fn to_string_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeToString;
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (frame.pc == 2i64) {
        { let _a0 = (job.operands).pop_checked(); crate::source_vm::finish_native(job, frame, _a0) };
        return;
    }
    let mut f: crate::value::Value = (job.operands).pop_checked();
    if !(crate::array_callbacks::callable(&*(job.heap), f)) {
        job.frames[(at) as usize].pc = 2i64;
        { let _a1 = crate::realm::Builtin::ObjectPrototypeToString; let _a2 = frame.input; let _a3 = ((job.operands).len() as i64); crate::realm::start_conditional_native(job, _a1, _a2, &[], _a3) };
        return;
    }
    job.frames[(at) as usize].pc = 2i64;
    if ({ let _a4 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.kind == 2i8) {
        { let _a5 = frame.input; let _a6 = ((job.operands).len() as i64); let _a7 = crate::value::js_undefined(); crate::source_vm::push_frame(job, f, _a5, &[], false, _a6, _a7) };
        return;
    }
    if crate::function_calls::is_bound(&*(job.heap), f) {
        { let _a8 = frame.input; let _a9 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, f, _a8, &[], _a9, false) };
        return;
    }
    let mut c: crate::realm::Builtin = { let _a10 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(job.heap), _a10) };
    if { let _a11 = frame.input; crate::coerce::coerces(&*(job.heap), f, _a11, &[], false) } {
        { let _a12 = frame.input; let _a13 = ((job.operands).len() as i64); let _a14 = crate::value::js_undefined(); crate::coerce::start_coerce(job, f, _a12, &[], _a13, false, _a14) };
        return;
    }
    if ((((array_native(c) || crate::function_calls::forwarding(c)) || crate::regexp_object::regexp_native(c)) || crate::string_methods::string_native(c)) || crate::date::date_native(c)) {
        { let _a15 = frame.input; let _a16 = ((job.operands).len() as i64); crate::array_callbacks::native_start(job, c, _a15, &[], _a16) };
        return;
    }
    if crate::realm::conditional_native(c) {
        { let _a17 = frame.input; let _a18 = ((job.operands).len() as i64); crate::realm::start_conditional_native(job, c, _a17, &[], _a18) };
        return;
    }
    if (((((crate::realm::effect_builtin(c) || crate::array_callbacks::native_builtin(c)) || (c == crate::realm::Builtin::Mapv)) || (c == crate::realm::Builtin::MapSeq)) || (c == crate::realm::Builtin::FunctionPrototypeCall)) || crate::cells::forces(job.heap, c, &[])) {
        crate::realm::unsupported_step(job, b, b"a host-effect or native-frame built-in as join" as &[u8]);
        return;
    }
    let mut r: crate::value::Value = { let _a19 = frame.input; crate::proxy::call_plain(job, f, _a19, &[]) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.operands).push(r);
    }
}

