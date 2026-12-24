// Emitted from crates/big-boy-pants-js/src/json.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const json_pc__Parse: i64 = 0i64;
pub const json_pc__FilterLength: i64 = 1i64;
pub const json_pc__FilterItem: i64 = 2i64;
pub const json_pc__FilterText: i64 = 3i64;
pub const json_pc__Space: i64 = 4i64;
pub const json_pc__Value: i64 = 5i64;
pub const json_pc__Method: i64 = 6i64;
pub const json_pc__Replace: i64 = 7i64;
pub const json_pc__Emit: i64 = 8i64;
pub const json_pc__Unboxed: i64 = 9i64;
pub const json_pc__Length: i64 = 10i64;
pub const json_pc__Keys: i64 = 11i64;
pub const json_pc__Walk: i64 = 12i64;
pub const json_pc__Child: i64 = 13i64;
pub const json_pc__Revived: i64 = 14i64;

pub fn json_builtin(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::JsonParse) || (b == crate::realm::Builtin::JsonStringify));
}

pub fn start_json(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value], base: i64) {
    
    let mut value: crate::value::Value = { let _a0 = crate::realm::arg(args, 0i64); crate::source_vm::form_value(job.heap, _a0) };
    let mut replacer: crate::value::Value = crate::realm::arg(args, 1i64);
    let mut space: crate::value::Value = crate::realm::arg(args, 2i64);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut callback: crate::value::Value = if crate::array_callbacks::callable(&*(job.heap), replacer) {
        replacer
    } else { crate::value::js_undefined() };
    (job.operands).truncate_checked((base) as usize);
    if (b == crate::realm::Builtin::JsonParse) {
        if (({ let _a1 = crate::value::js_undefined(); let _a2 = crate::value::js_undefined(); json_frame(job, b, base, 0i64, callback, _a1, _a2) } < 0i64) || !(crate::array_methods::push_operand(job, value))) {
            return;
        }
        if crate::source_vm::convertible(&*(job.heap), value) {
            { let _a3 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a3, true, 1i64, 1i64) };
        }
        return;
    }
    let mut at: i64 = { let _a4 = crate::value::js_undefined(); json_frame(job, b, base, 4i64, callback, value, _a4) };
    if ((at < 0i64) || !(crate::array_methods::push_operand(job, space))) {
        return;
    }
    if (crate::value::is_undefined(callback) && crate::array_callbacks::is_array(&*(job.heap), replacer)) {
        job.frames[(at) as usize].pc = 1i64;
        job.frames[(at) as usize].input = replacer;
        { let _ix5 = (at) as usize; let _rhs6 = crate::regexp_object::new_array(job.heap, &[]); job.frames[_ix5].callee = _rhs6; }
        { let _ix7 = (at) as usize; let _rhs8 = { let _a9 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::NodeLink::Null); crate::source_vm::allocate(job.heap, _a9) }; job.frames[_ix7].output = _rhs8; }
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a10 = crate::source_vm::key_named(job.heap, b"length" as &[u8]); json_get(job, replacer, _a10) };
        }
    } else {
        json_space_value(job, at);
    }
}

pub fn json_frame(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, base: i64, pc: i64, mut callback: crate::value::Value, mut holder: crate::value::Value, mut k: crate::value::Value) -> i64 {
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return -1i64;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: pc, local_base: ((job.locals).len() as i64), operand_base: base, callee: callback, receiver: holder, argument_count: 0i64, input: k, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Json { which: b, }, }; (job.frames).push(_pv0) };
    return (((job.frames).len() as i64)).wrapping_sub(1i64);
}

pub fn json_get(job: &mut crate::source_vm::Job<'_>, mut obj: crate::value::Value, mut k: crate::value::Value) {
    if ((job.heap.fault == crate::source_vm::Fault::None) && crate::array_methods::push_operand(job, obj)) {
        { let _a0 = crate::value::js_hole(); crate::source_vm::get_property(job, k, false, _a0) };
    }
}

pub fn json_space_value(job: &mut crate::source_vm::Job<'_>, at: i64) {
    let frame: &mut crate::source_vm::Frame = &mut job.frames[(at) as usize];
    let mut space: crate::value::Value = job.operands[(frame.operand_base) as usize];
    frame.pc = 4i64;
    let mut wrapped: crate::value::Value = json_wrapper(&*(job.heap), space);
    if (crate::value::is_number(wrapped) || crate::value::is_string(wrapped)) {
        { let _a0 = if crate::value::is_number(wrapped) {
            crate::source_vm::Hint::Number
        } else { crate::source_vm::Hint::String }; crate::source_vm::start_convert(job, _a0, true, 1i64, 1i64) };
    }
}

pub fn json_wrapper(h: &crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    if (crate::value::is_object(v) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a0) }.kind == 22i8)) {
        return { let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a1) }.value;
    }
    return crate::value::js_undefined();
}

pub fn json_step(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut base: i64 = f.operand_base;
    let mut count: i64 = (((job.operands).len() as i64)).wrapping_sub(base);
    if (count < 1i64) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    match f.pc {
        0i64 => {
            let mut input: crate::value::Value = (job.operands).pop_checked();
            let mut v: crate::value::Value = parse_json(job, input);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if crate::value::is_undefined(f.callee) {
                crate::source_vm::finish_native(job, f, v);
            } else {
                { let _a0 = crate::value::js_undefined(); json_root(job, at, v, _a0) };
            }
        },
        1i64 | 10i64 => {
            let (mut n, mut ok) = crate::array_methods::length_value(job, b);
            if !(ok) {
                return;
            }
            job.frames[(at) as usize].argument_count = ((n) as i64);
            if (f.pc == 1i64) {
                json_filter(job, at);
                return;
            }
            job.frames[(at) as usize].pc = 12i64;
            { let _a1 = crate::value::js_undefined(); crate::array_methods::push_operand(job, _a1) };
        },
        2i64 | 3i64 => {
            let mut item: crate::value::Value = (job.operands).pop_checked();
            let mut boxed: crate::value::Value = json_wrapper(&*(job.heap), item);
            if ((f.pc == 2i64) && (crate::value::is_number(boxed) || crate::value::is_string(boxed))) {
                job.frames[(at) as usize].pc = 3i64;
                (job.operands).push(item);
                { let _a2 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a2, true, 1i64, 1i64) };
                return;
            }
            if (crate::value::is_number(item) || crate::value::is_string(item)) {
                let mut k: crate::value::Value = { let _a3 = crate::source_vm::to_string(job.heap, item); crate::source_vm::intern(job.heap, _a3) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                let (mut v, mut found) = { let _a4 = f.output; crate::source_vm::own_property(job.heap, _a4, k) };
                if (!(found) && (!({ let _a5 = ((crate::value::id(f.output)) as i64); let _a6 = crate::value::boolean(true); let _a7 = crate::source_vm::attrs_data(); crate::source_vm::add_own(job.heap, _a5, k, _a6, _a7) }) || !({ let _a8 = f.callee; crate::object_statics::push_element(job.heap, _a8, k) }))) {
                    return;
                }
            }
            job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
            json_filter(job, at);
        },
        4i64 => {
            let mut gap: crate::value::Value = { let _a9 = { let _a10 = job.operands[(base) as usize]; crate::source_vm::form_value(job.heap, _a10) }; json_gap(job.heap, _a9) };
            if (job.heap.fault == crate::source_vm::Fault::None) {
                { let _a11 = f.receiver; json_root(job, at, _a11, gap) };
            }
        },
        5i64 => {
            let mut v: crate::value::Value = { let _a12 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a12) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if (b == crate::realm::Builtin::JsonParse) {
                if crate::value::is_object(v) {
                    json_object(job, at, b, v);
                } else {
                    json_revive(job, at, v);
                }
            } else if (crate::value::is_object(v) || crate::value::is_bigint(v)) {
                job.frames[(at) as usize].output = v;
                job.frames[(at) as usize].pc = 6i64;
                { let _a13 = crate::source_vm::key_named(job.heap, b"toJSON" as &[u8]); json_get(job, v, _a13) };
            } else {
                json_replace(job, at, v);
            }
        },
        6i64 => {
            let mut method: crate::value::Value = (job.operands).pop_checked();
            if crate::array_callbacks::callable(&*(job.heap), method) {
                job.frames[(at) as usize].pc = 7i64;
                { let _a14 = f.output; let _a15: [crate::value::Value; 1] = [f.input]; let _a16 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, method, _a14, &_a15[..], _a16, false) };
            } else {
                { let _a17 = f.output; json_replace(job, at, _a17) };
            }
        },
        7i64 => {
            let mut value: crate::value::Value = (job.operands).pop_checked();
            json_replace(job, at, value);
        },
        8i64 | 9i64 => {
            let mut v: crate::value::Value = { let _a18 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a18) };
            if (job.heap.fault == crate::source_vm::Fault::None) {
                json_emit(job, at, v);
            }
        },
        11i64 => {
            let mut keys: crate::value::Value = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize];
            if (!(crate::value::is_object(keys)) || ({ let _a19 = ((crate::value::id(keys)) as i64); crate::source_vm::node(&*(job.heap), _a19) }.kind != 1i8)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            job.frames[(at) as usize].argument_count = (({ let _a20 = ((crate::value::id(keys)) as i64); crate::source_vm::node(&*(job.heap), _a20) }.length) as i64);
            job.frames[(at) as usize].pc = 12i64;
        },
        12i64 => {
            json_walk(job, at, b);
        },
        13i64 => {
            if (b == crate::realm::Builtin::JsonParse) {
                if ((count != 4i64) || !(crate::value::is_object(f.output))) {
                    job.heap.fault = crate::source_vm::Fault::InvalidState;
                    return;
                }
                let mut v: crate::value::Value = (job.operands).pop_checked();
                let mut k: crate::value::Value = { let _a21 = job.operands[((base).wrapping_add(2i64)) as usize]; let _a22 = f.index; json_key(job.heap, _a21, _a22) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                if crate::value::is_undefined(v) {
                    { let _a23 = f.output; crate::source_vm::delete_property(job.heap, _a23, k) };
                } else {
                    { let _a24 = f.output; let _a25 = crate::source_vm::attrs_data(); crate::source_vm::define_property(job.heap, _a24, k, v, _a25, 0i64) };
                }
            }
            job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
            job.frames[(at) as usize].pc = 12i64;
        },
        14i64 => {
            let mut v: crate::value::Value = (job.operands).pop_checked();
            crate::source_vm::finish_native(job, f, v);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn parse_json(job: &mut crate::source_vm::Job<'_>, mut input: crate::value::Value) -> crate::value::Value {
    
    let mut text: crate::value::Value = { let _a0 = crate::source_vm::form_value(job.heap, input); crate::source_vm::to_string(job.heap, _a0) };
    if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a1 = crate::source_vm::str_len(&*(job.heap), text); crate::source_vm::charge(job.heap, _a1) })) {
        return crate::value::js_undefined();
    }
    let mut s: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    crate::source_vm::append_utf16(&*(job.heap), text, &mut s);
    let mut items: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut pos: i64 = 0i64;
    let mut v: crate::value::Value = { let _a2 = crate::gs_std_std::min__i64(1024i64, (job.heap.limits.frames).wrapping_sub(((job.frames).len() as i64))); json_value(job.heap, &(s)[..], &mut pos, &mut items, _a2) };
    json_space(&(s)[..], &mut pos);
    if (pos != ((s).len() as i64)) {
        json_bad(job.heap);
    }
    if (job.heap.fault == crate::source_vm::Fault::SyntaxError) {
        (job.detail).clear();
        let mut message: bbp_rt::ArenaVec<u8> = { let mut _out = bbp_rt::ArenaVec::<u8>::new(); bbp_rt::fmt_write(&mut _out, &(b"Invalid JSON at position " as &[u8])); bbp_rt::fmt_write(&mut _out, &(pos)); _out };
        for &c in (message)[..].iter() {
            (job.detail).push(((c) as u16));
        }
    }
    return v;
}

pub fn json_value(h: &mut crate::source_vm::Heap, s: &[u16], pos: &mut i64, items: &mut bbp_rt::ArenaVec<crate::value::Value>, depth: i64) -> crate::value::Value {
    if (depth < 0i64) {
        h.fault = crate::source_vm::Fault::StackLimit;
        return crate::value::js_undefined();
    }
    json_space(s, pos);
    let mut c: i64 = json_peek(s, (*pos));
    if (c == 34i64) {
        return json_text(h, s, pos);
    }
    if (((c == 116i64) || (c == 102i64)) || (c == 110i64)) {
        let mut word: bbp_rt::ArenaVec<u8> = if (c == 116i64) {
            bbp_rt::ArenaVec::from_slice(b"true")
        } else if (c == 102i64) {
            bbp_rt::ArenaVec::from_slice(b"false")
        } else { bbp_rt::ArenaVec::from_slice(b"null") };
        for &u in (word)[..].iter() {
            if (json_peek(s, (*pos)) != ((u) as i64)) {
                return json_bad(h);
            }
            *pos = (*pos).wrapping_add(1i64);
        }
        return if (c == 110i64) {
            crate::value::js_null()
        } else { crate::value::boolean((c == 116i64)) };
    }
    if ((c != 91i64) && (c != 123i64)) {
        return json_number(h, s, pos);
    }
    let mut array: bool = (c == 91i64);
    let mut end: i64 = if array {
        93i64
    } else { 125i64 };
    let mut start: i64 = ((items).len() as i64);
    let mut obj: crate::value::Value = if array {
        crate::value::js_undefined()
    } else { { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(h, _a0) } };
    if (h.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    *pos = (*pos).wrapping_add(1i64);
    json_space(s, pos);
    if (json_peek(s, (*pos)) != end) {
        loop {
            let mut name: crate::value::Value = crate::value::js_undefined();
            if !(array) {
                name = json_text(h, s, pos);
                if (h.fault != crate::source_vm::Fault::None) {
                    return crate::value::js_undefined();
                }
                name = crate::source_vm::intern(h, name);
                json_space(s, pos);
                if ((h.fault != crate::source_vm::Fault::None) || (json_peek(s, (*pos)) != 58i64)) {
                    return json_bad(h);
                }
                *pos = (*pos).wrapping_add(1i64);
            }
            let mut v: crate::value::Value = { let _a1 = (depth).wrapping_sub(1i64); json_value(h, s, pos, items, _a1) };
            if (h.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            if array {
                if (((items).len() as i64) >= h.limits.values) {
                    crate::source_vm::memory(h);
                    return crate::value::js_undefined();
                }
                (items).push(v);
            } else if !({ let _a2 = ((crate::value::id(obj)) as i64); let _a3 = crate::source_vm::attrs_data(); crate::source_vm::define_own(h, _a2, name, v, _a3, 0i64) }) {
                return crate::value::js_undefined();
            }
            json_space(s, pos);
            if (json_peek(s, (*pos)) != 44i64) {
                break;
            }
            *pos = (*pos).wrapping_add(1i64);
            json_space(s, pos);
        }
        if (json_peek(s, (*pos)) != end) {
            return json_bad(h);
        }
    }
    *pos = (*pos).wrapping_add(1i64);
    if !(array) {
        return obj;
    }
    let mut v: crate::value::Value = crate::regexp_object::new_array(h, &(items)[(start) as usize..]);
    (items).truncate_checked((start) as usize);
    return v;
}

pub fn json_space(s: &[u16], pos: &mut i64) {
    while ((*pos) < ((s).len() as i64)) {
        let mut c: u16 = s[((*pos)) as usize];
        if ((((c != 32u16) && (c != 9u16)) && (c != 10u16)) && (c != 13u16)) {
            break;
        }
        *pos = (*pos).wrapping_add(1i64);
    }
}

#[inline(always)]
pub fn json_peek(s: &[u16], pos: i64) -> i64 {
    return if (pos < ((s).len() as i64)) {
        ((s[(pos) as usize]) as i64)
    } else { -1i64 };
}

pub fn json_text(h: &mut crate::source_vm::Heap, s: &[u16], pos: &mut i64) -> crate::value::Value {
    if (json_peek(s, (*pos)) != 34i64) {
        return json_bad(h);
    }
    *pos = (*pos).wrapping_add(1i64);
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    while ((*pos) < ((s).len() as i64)) {
        let mut c: u16 = s[((*pos)) as usize];
        *pos = (*pos).wrapping_add(1i64);
        if (c == 34u16) {
            return crate::source_vm::string(h, &(units)[..]);
        }
        if (c < 32u16) {
            return json_bad(h);
        }
        if (c != 92u16) {
            (units).push(c);
            continue;
        }
        if ((*pos) == ((s).len() as i64)) {
            return json_bad(h);
        }
        let mut e: u16 = s[((*pos)) as usize];
        *pos = (*pos).wrapping_add(1i64);
        match e {
            34u16 | 92u16 | 47u16 => {
                (units).push(e);
            },
            98u16 => {
                (units).push(8u16);
            },
            102u16 => {
                (units).push(12u16);
            },
            110u16 => {
                (units).push(10u16);
            },
            114u16 => {
                (units).push(13u16);
            },
            116u16 => {
                (units).push(9u16);
            },
            117u16 => {
                if ((((s).len() as i64)).wrapping_sub((*pos)) < 4i64) {
                    return json_bad(h);
                }
                let mut u: i64 = 0i64;
                for i in 0i64..(4i64) {
                    let mut n: i64 = crate::js_lexer::digit(((s[((*pos)) as usize]) as i64));
                    *pos = (*pos).wrapping_add(1i64);
                    if (n == 16i64) {
                        return json_bad(h);
                    }
                    u = ((u).wrapping_mul(16i64)).wrapping_add(n);
                }
                { let _pv0 = ((u) as u16); (units).push(_pv0) };
            },
            _ => {
                return json_bad(h);
            },
        }
    }
    return json_bad(h);
}

pub fn json_bad(h: &mut crate::source_vm::Heap) -> crate::value::Value {
    if (h.fault == crate::source_vm::Fault::None) {
        h.fault = crate::source_vm::Fault::SyntaxError;
    }
    return crate::value::js_undefined();
}

pub fn json_number(h: &mut crate::source_vm::Heap, s: &[u16], pos: &mut i64) -> crate::value::Value {
    let mut start: i64 = (*pos);
    if (json_peek(s, (*pos)) == 45i64) {
        *pos = (*pos).wrapping_add(1i64);
    }
    if (json_peek(s, (*pos)) == 48i64) {
        *pos = (*pos).wrapping_add(1i64);
    } else if !(json_digits(s, pos)) {
        return json_bad(h);
    }
    if (json_peek(s, (*pos)) == 46i64) {
        *pos = (*pos).wrapping_add(1i64);
        if !(json_digits(s, pos)) {
            return json_bad(h);
        }
    }
    let mut e: i64 = json_peek(s, (*pos));
    if ((e == 101i64) || (e == 69i64)) {
        *pos = (*pos).wrapping_add(1i64);
        let mut sign: i64 = json_peek(s, (*pos));
        if ((sign == 45i64) || (sign == 43i64)) {
            *pos = (*pos).wrapping_add(1i64);
        }
        if !(json_digits(s, pos)) {
            return json_bad(h);
        }
    }
    let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    for &c in (&(s)[(start) as usize..((*pos)) as usize])[..].iter() {
        { let _pv0 = ((c) as u8); (bytes).push(_pv0) };
    }
    return crate::value::number(crate::number_text::parse_literal(&(bytes)[..]));
}

pub fn json_digits(s: &[u16], pos: &mut i64) -> bool {
    let mut start: i64 = (*pos);
    while ((((*pos) < ((s).len() as i64)) && (s[((*pos)) as usize] >= 48u16)) && (s[((*pos)) as usize] <= 57u16)) {
        *pos = (*pos).wrapping_add(1i64);
    }
    return ((*pos) > start);
}

pub fn json_root(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value, mut gap: crate::value::Value) {
    
    let mut holder: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) };
    let mut empty: crate::value::Value = crate::source_vm::key_named(job.heap, b"" as &[u8]);
    if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a1 = ((crate::value::id(holder)) as i64); let _a2 = crate::source_vm::attrs_data(); crate::source_vm::add_own(job.heap, _a1, empty, v, _a2) })) {
        return;
    }
    { let _rn3 = (job.frames[(at) as usize].operand_base) as usize; (job.operands).truncate_checked(_rn3) };
    if (!(crate::array_methods::push_operand(job, gap)) || !({ let _a4 = crate::value::number(0.0f64); crate::array_methods::push_operand(job, _a4) })) {
        return;
    }
    let frame: &mut crate::source_vm::Frame = &mut job.frames[(at) as usize];
    frame.receiver = holder;
    frame.input = empty;
    frame.output = crate::value::js_undefined();
    frame.pc = 5i64;
    frame.argument_count = 0i64;
    frame.index = 0i64;
    crate::array_methods::push_operand(job, v);
}

pub fn json_filter(job: &mut crate::source_vm::Job<'_>, at: i64) {
    let frame: &mut crate::source_vm::Frame = &mut job.frames[(at) as usize];
    if (frame.index == frame.argument_count) {
        json_space_value(job, at);
        return;
    }
    let mut k: crate::value::Value = { let _a0 = frame.index; crate::source_vm::index_key(job.heap, _a0) };
    frame.pc = 2i64;
    { let _a1 = frame.input; json_get(job, _a1, k) };
}

pub fn json_gap(h: &mut crate::source_vm::Heap, mut space: crate::value::Value) -> crate::value::Value {
    if crate::value::is_string(space) {
        let mut n: i64 = crate::source_vm::str_len(&*(h), space);
        if (n <= 10i64) {
            return space;
        }
        let mut prefix: bbp_rt::InlineVec<u16, 10> = bbp_rt::InlineVec::new();
        for i in 0i64..(10i64) {
            { let _pv0 = crate::source_vm::unit(&*(h), space, i); (prefix).push(_pv0) };
        }
        return crate::source_vm::string(h, &(prefix)[..]);
    }
    if (crate::value::is_number(space) && (crate::value::num(space) >= 1.0f64)) {
        let mut n: i64 = ((crate::gs_std_std::min__f64(crate::value::num(space), 10.0f64)) as i64);
        return crate::source_vm::text(h, &(b"          " as &[u8])[..(n) as usize]);
    }
    return crate::value::js_undefined();
}

pub fn json_object(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut v: crate::value::Value) {
    
    job.frames[(at) as usize].output = v;
    if (b == crate::realm::Builtin::JsonStringify) {
        let mut i: i64 = at;
        while (i > 0i64) {
            i = (i).wrapping_sub(1i64);
            let mut parent: crate::source_vm::Frame = job.frames[(i) as usize];
            if ((parent.native != crate::source_vm::Native::Json { which: crate::realm::Builtin::JsonStringify, }) || (parent.pc != 13i64)) {
                break;
            }
            if (parent.output == v) {
                crate::realm::type_error(job, b"Converting circular structure to JSON" as &[u8]);
                return;
            }
        }
    }
    if crate::array_callbacks::is_array(&*(job.heap), v) {
        job.frames[(at) as usize].pc = 10i64;
        { let _a0 = crate::source_vm::key_named(job.heap, b"length" as &[u8]); json_get(job, v, _a0) };
        return;
    }
    job.frames[(at) as usize].pc = 11i64;
    let f_callee = job.frames[(at) as usize].callee;
    if ((b == crate::realm::Builtin::JsonStringify) && crate::array_callbacks::is_array(&*(job.heap), f_callee)) {
        crate::array_methods::push_operand(job, f_callee);
    } else {
        { let _a3 = crate::realm::Builtin::ObjectKeys; let _a4 = ((job.operands).len() as i64); crate::object_statics::start_keys(job, _a3, v, _a4) };
    }
}

pub fn json_revive(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value) {
    let f: &mut crate::source_vm::Frame = &mut job.frames[(at) as usize];
    f.pc = 14i64;
    { let _a0 = f.callee; let _a1 = f.receiver; let _a2: [crate::value::Value; 2] = [f.input, v]; let _a3 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, _a0, _a1, &_a2[..], _a3, false) };
}

pub fn json_replace(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value) {
    let frame: &mut crate::source_vm::Frame = &mut job.frames[(at) as usize];
    frame.pc = 8i64;
    if { let _a0 = frame.callee; crate::array_callbacks::callable(&*(job.heap), _a0) } {
        { let _a1 = frame.callee; let _a2 = frame.receiver; let _a3: [crate::value::Value; 2] = [frame.input, v]; let _a4 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, _a1, _a2, &_a3[..], _a4, false) };
    } else {
        crate::array_methods::push_operand(job, v);
    }
}

pub fn json_emit(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut result: crate::value::Value = crate::value::js_undefined();
    if (crate::value::is_object(v) && !(crate::array_callbacks::callable(&*(job.heap), v))) {
        let mut x: crate::value::Value = json_wrapper(&*(job.heap), v);
        if (crate::value::is_number(x) || crate::value::is_string(x)) {
            job.frames[(at) as usize].pc = 9i64;
            if crate::array_methods::push_operand(job, v) {
                { let _a0 = if crate::value::is_number(x) {
                    crate::source_vm::Hint::Number
                } else { crate::source_vm::Hint::String }; crate::source_vm::start_convert(job, _a0, true, 1i64, 1i64) };
            }
            return;
        }
        if crate::value::is_bigint(x) {
            crate::realm::type_error(job, b"Do not know how to serialize a BigInt" as &[u8]);
            return;
        }
        if !(crate::value::is_bool(x)) {
            { let _a1 = crate::realm::Builtin::JsonStringify; json_object(job, at, _a1, v) };
            return;
        }
        result = crate::source_vm::to_string(job.heap, x);
    } else if crate::value::is_string(v) {
        let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
        if !(json_quote(job.heap, v, &mut units)) {
            return;
        }
        result = crate::source_vm::string(job.heap, &(units)[..]);
    } else if (crate::value::is_number(v) && !(((crate::value::num(v) - crate::value::num(v)) == 0.0f64))) {
        result = crate::source_vm::text(job.heap, b"null" as &[u8]);
    } else if ((crate::value::is_null(v) || crate::value::is_bool(v)) || crate::value::is_number(v)) {
        result = crate::source_vm::to_string(job.heap, v);
    } else if crate::value::is_bigint(v) {
        crate::realm::type_error(job, b"Do not know how to serialize a BigInt" as &[u8]);
        return;
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::finish_native(job, frame, result);
    }
}

pub fn json_quote(h: &mut crate::source_vm::Heap, mut v: crate::value::Value, out: &mut bbp_rt::ArenaVec<u16>) -> bool {
    let hex: &[u8] = b"0123456789abcdef" as &[u8];
    let mut len: i64 = crate::source_vm::str_len(&*(h), v);
    (out).push(34u16);
    for i in 0i64..(len) {
        if (((out).len() as i64) > h.limits.units) {
            return crate::source_vm::memory(h);
        }
        let mut c: u16 = crate::source_vm::unit(&*(h), v, i);
        let mut named: i64 = match c {
            34u16 => 34i64,
            92u16 => 92i64,
            8u16 => 98i64,
            9u16 => 116i64,
            10u16 => 110i64,
            12u16 => 102i64,
            13u16 => 114i64,
            _ => 0i64,
        };
        if (named != 0i64) {
            (out).push(92u16);
            { let _pv0 = ((named) as u16); (out).push(_pv0) };
            continue;
        }
        let mut high: bool = ((c >= 55296u16) && (c <= 56319u16));
        let mut low: bool = ((c >= 56320u16) && (c <= 57343u16));
        if (((c < 32u16) || (high && ((((i).wrapping_add(1i64) == len) || ({ let _a1 = (i).wrapping_add(1i64); crate::source_vm::unit(&*(h), v, _a1) } < 56320u16)) || ({ let _a2 = (i).wrapping_add(1i64); crate::source_vm::unit(&*(h), v, _a2) } > 57343u16)))) || (low && (((i == 0i64) || ({ let _a3 = (i).wrapping_sub(1i64); crate::source_vm::unit(&*(h), v, _a3) } < 55296u16)) || ({ let _a4 = (i).wrapping_sub(1i64); crate::source_vm::unit(&*(h), v, _a4) } > 56319u16)))) {
            (out).push(92u16);
            (out).push(117u16);
            for j in 0i64..(4i64) {
                { let _pv5 = ((hex[(((c).wrapping_shr(((12i64).wrapping_sub((j).wrapping_mul(4i64))) as u32) & 15u16)) as usize]) as u16); (out).push(_pv5) };
            }
        } else {
            (out).push(c);
        }
    }
    (out).push(34u16);
    return true;
}

pub fn json_walk(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut base: i64 = f.operand_base;
    let mut parsing: bool = (b == crate::realm::Builtin::JsonParse);
    let mut n: i64 = if parsing {
        0i64
    } else { f.index };
    if ((((((job.operands).len() as i64) != ((base).wrapping_add(3i64)).wrapping_add(n)) || !(crate::value::is_object(f.output))) || (f.index > f.argument_count)) || (f.index < 0i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut gap: crate::value::Value = job.operands[(base) as usize];
    let mut depth_value: crate::value::Value = job.operands[((base).wrapping_add(1i64)) as usize];
    let mut list: crate::value::Value = job.operands[((base).wrapping_add(2i64)) as usize];
    if (!(crate::value::is_number(depth_value)) || !(((crate::value::num(depth_value) >= 0.0f64) && (crate::value::num(depth_value) <= ((job.heap.limits.frames) as f64))))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut depth: i64 = ((crate::value::num(depth_value)) as i64);
    if (f.index == f.argument_count) {
        if parsing {
            { let _a0 = f.output; json_revive(job, at, _a0) };
            return;
        }
        let mut v: crate::value::Value = json_join(job, f, gap, depth, list);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::finish_native(job, f, v);
        }
        return;
    }
    let mut o: crate::value::Value = f.output;
    let mut k: crate::value::Value = { let _a1 = f.index; json_key(job.heap, list, _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    job.frames[(at) as usize].pc = 13i64;
    if ({ let _a2 = ((job.operands).len() as i64); let _a3 = f.callee; json_frame(job, b, _a2, 5i64, _a3, o, k) } < 0i64) {
        return;
    }
    if (!(crate::array_methods::push_operand(job, gap)) || !({ let _a4 = crate::value::number((((depth).wrapping_add(1i64)) as f64)); crate::array_methods::push_operand(job, _a4) })) {
        return;
    }
    json_get(job, o, k);
}

pub fn json_join(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut gap: crate::value::Value, depth: i64, mut list: crate::value::Value) -> crate::value::Value {
    
    let mut array: bool = crate::value::is_undefined(list);
    let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    { let _pv0 = if array {
        91u16
    } else { 123u16 }; (out).push(_pv0) };
    let mut any: bool = false;
    for i in 0i64..(frame.argument_count) {
        let mut value: crate::value::Value = job.operands[(((frame.operand_base).wrapping_add(3i64)).wrapping_add(i)) as usize];
        if (!(array) && crate::value::is_undefined(value)) {
            continue;
        }
        if any {
            (out).push(44u16);
        }
        any = true;
        if !({ let _a1 = (depth).wrapping_add(1i64); json_indent(job.heap, gap, _a1, &mut out) }) {
            return crate::value::js_undefined();
        }
        if !(array) {
            let mut k: crate::value::Value = json_key(job.heap, list, i);
            if ((job.heap.fault != crate::source_vm::Fault::None) || !(json_quote(job.heap, k, &mut out))) {
                return crate::value::js_undefined();
            }
            (out).push(58u16);
            if (crate::value::is_string(gap) && (crate::source_vm::str_len(&*(job.heap), gap) > 0i64)) {
                (out).push(32u16);
            }
        }
        if crate::value::is_undefined(value) {
            for &u in (b"null" as &[u8])[..].iter() {
                (out).push(((u) as u16));
            }
        } else if crate::value::is_string(value) {
            crate::source_vm::append_utf16(&*(job.heap), value, &mut out);
        } else {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return crate::value::js_undefined();
        }
        if (((out).len() as i64) > job.heap.limits.units) {
            crate::source_vm::memory(job.heap);
            return crate::value::js_undefined();
        }
    }
    if (any && !(json_indent(job.heap, gap, depth, &mut out))) {
        return crate::value::js_undefined();
    }
    { let _pv2 = if array {
        93u16
    } else { 125u16 }; (out).push(_pv2) };
    return crate::source_vm::string(job.heap, &(out)[..]);
}

pub fn json_indent(h: &mut crate::source_vm::Heap, mut gap: crate::value::Value, depth: i64, out: &mut bbp_rt::ArenaVec<u16>) -> bool {
    if (!(crate::value::is_string(gap)) || (crate::source_vm::str_len(&*(h), gap) == 0i64)) {
        return true;
    }
    if ((depth < 0i64) || (depth > ((h.limits.units).wrapping_sub(((out).len() as i64)) / crate::source_vm::str_len(&*(h), gap)))) {
        return crate::source_vm::memory(h);
    }
    (out).push(10u16);
    for i in 0i64..(depth) {
        crate::source_vm::append_utf16(&*(h), gap, out);
    }
    return true;
}

pub fn json_key(h: &mut crate::source_vm::Heap, mut list: crate::value::Value, i: i64) -> crate::value::Value {
    if crate::value::is_undefined(list) {
        return crate::source_vm::index_key(h, i);
    }
    if (!(crate::value::is_object(list)) || ({ let _a0 = ((crate::value::id(list)) as i64); crate::source_vm::node(&*(h), _a0) }.kind != 1i8)) {
        h.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    let (mut k, mut ok) = crate::source_vm::own_element(h, list, i);
    if (!(ok) || !(crate::value::is_string(k))) {
        if (h.fault == crate::source_vm::Fault::None) {
            h.fault = crate::source_vm::Fault::InvalidState;
        }
        return crate::value::js_undefined();
    }
    return k;
}

