// Emitted from crates/big-boy-pants-js/src/object_statics.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const statics_pc__Walk: i64 = 0i64;
pub const statics_pc__List: i64 = 1i64;
pub const statics_pc__Own: i64 = 2i64;
pub const statics_pc__Value: i64 = 3i64;
pub const statics_pc__Set: i64 = 4i64;
pub const statics_pc__Record: i64 = 5i64;
pub const statics_pc__Step: i64 = 6i64;
pub const statics_pc__Done: i64 = 7i64;
pub const statics_pc__Item: i64 = 8i64;
pub const statics_pc__First: i64 = 9i64;
pub const statics_pc__Second: i64 = 10i64;
pub const statics_pc__Key: i64 = 11i64;
pub const statics_pc__Group: i64 = 12i64;
pub const statics_pc__Close: i64 = 13i64;
pub const statics_pc__Return: i64 = 14i64;
pub const statics_pc__Closed: i64 = 15i64;
pub const statics_pc__Tag: i64 = 16i64;
pub const statics_pc__Method: i64 = 17i64;
pub const statics_pc__Result: i64 = 18i64;
pub const statics_pc__Iterable: i64 = 19i64;
pub const statics_pc__Length: i64 = 20i64;
pub const statics_pc__Stored: i64 = 21i64;
pub const statics_pc__Prevented: i64 = 22i64;
pub const statics_pc__Extensible: i64 = 23i64;
pub const statics_pc__Defined: i64 = 24i64;

#[inline(always)]
pub fn statics_walks(mut b: crate::realm::Builtin) -> bool {
    return (((((b == crate::realm::Builtin::ObjectKeys) || (b == crate::realm::Builtin::ObjectValues)) || (b == crate::realm::Builtin::ObjectEntries)) || (b == crate::realm::Builtin::ObjectGetOwnPropertyDescriptors)) || (b == crate::realm::Builtin::ObjectAssign));
}

#[inline(always)]
pub fn statics_names(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::ObjectGetOwnPropertyNames) || (b == crate::realm::Builtin::ObjectGetOwnPropertySymbols)) || (b == crate::realm::Builtin::ReflectOwnKeys));
}

#[inline(always)]
pub fn statics_iterates(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::ObjectFromEntries) || (b == crate::realm::Builtin::ObjectGroupBy));
}

#[inline(always)]
pub fn statics_keyed(mut b: crate::realm::Builtin) -> bool {
    return ((((b == crate::realm::Builtin::ObjectHasOwn) || (b == crate::realm::Builtin::ObjectPrototypeHasOwnProperty)) || (b == crate::realm::Builtin::ObjectPrototypePropertyIsEnumerable)) || (b == crate::realm::Builtin::ReflectHas));
}

#[inline(always)]
pub fn statics_receiver(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::ReflectGet) || (b == crate::realm::Builtin::ReflectSet));
}

pub fn statics_native(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::ObjectKeys | crate::realm::Builtin::ObjectValues | crate::realm::Builtin::ObjectEntries | crate::realm::Builtin::ObjectGetOwnPropertyNames | crate::realm::Builtin::ObjectGetOwnPropertySymbols | crate::realm::Builtin::ObjectGetOwnPropertyDescriptors | crate::realm::Builtin::ObjectAssign | crate::realm::Builtin::ObjectFromEntries | crate::realm::Builtin::ObjectGroupBy | crate::realm::Builtin::ObjectPrototypePropertyIsEnumerable | crate::realm::Builtin::ObjectPrototypeToLocaleString | crate::realm::Builtin::ReflectOwnKeys | crate::realm::Builtin::ReflectHas | crate::realm::Builtin::ReflectGet | crate::realm::Builtin::ReflectSet => true,
        _ => false,
    };
}

pub fn start_statics(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    if (statics_names(b) || (statics_walks(b) && (b != crate::realm::Builtin::ObjectAssign))) {
        { let _a0 = crate::realm::arg(args, 0i64); start_keys(job, b, _a0, base) };
        return;
    }
    if (b == crate::realm::Builtin::ObjectAssign) {
        start_assign(job, args, base);
        return;
    }
    if statics_iterates(b) {
        start_iteration(job, b, args, base);
        return;
    }
    if statics_keyed(b) {
        start_keyed(job, b, receiver, args, base);
        return;
    }
    if statics_receiver(b) {
        start_reflect(job, b, args, base);
        return;
    }
    if (b == crate::realm::Builtin::ObjectPrototypeToString) {
        start_tag(job, receiver, base);
        return;
    }
    if (b == crate::realm::Builtin::ObjectPrototypeToLocaleString) {
        start_locale(job, receiver, base);
        return;
    }
    job.heap.fault = crate::source_vm::Fault::InvalidState;
}

pub fn start_keys(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut v: crate::value::Value, base: i64) {
    
    if ((b == crate::realm::Builtin::ReflectOwnKeys) && !(crate::value::is_object(v))) {
        crate::realm::type_error(job, b"Reflect.ownKeys: the target is not an object" as &[u8]);
        return;
    }
    let mut o: crate::value::Value = crate::realm::to_object(job, v);
    if ((job.heap.fault != crate::source_vm::Fault::None) || !(crate::source_vm::listable(job, o))) {
        return;
    }
    let mut result: crate::value::Value = if (b == crate::realm::Builtin::ObjectGetOwnPropertyDescriptors) {
        { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) }
    } else { { let _a1 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a1) } };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::proxy::is_proxy(&*(job.heap), o) {
        let mut at: i64 = statics_frame(job, b, base, 1i64, o, result);
        { let _a2 = crate::value::js_undefined(); push_proxy(job, 1i64, o, _a2) };
        return;
    }
    let mut list: crate::value::Value = own_key_list(job, o);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if statics_names(b) {
        { let _a3 = names_of(job, b, list, result); statics_plain(job, base, _a3) };
        return;
    }
    let mut at: i64 = statics_frame(job, b, base, 0i64, o, result);
    job.frames[(at) as usize].callee = list;
    walk_keys(job, at, b);
}

pub fn statics_frame(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, base: i64, pc: i64, mut input: crate::value::Value, mut output: crate::value::Value) -> i64 {
    (job.operands).truncate_checked((base) as usize);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: pc, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: input, output: output, index: 0i64, native: crate::source_vm::Native::Statics { which: b, }, }; (job.frames).push(_pv0) };
    return (((job.frames).len() as i64)).wrapping_sub(1i64);
}

pub fn push_proxy(job: &mut crate::source_vm::Job<'_>, method: i64, mut p: crate::value::Value, mut k: crate::value::Value) {
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: ((job.operands).len() as i64), callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: p, output: k, index: 0i64, native: crate::source_vm::Native::Proxy { method: ((method) as u8), }, }; (job.frames).push(_pv0) };
}

pub fn own_key_list(job: &mut crate::source_vm::Job<'_>, mut o: crate::value::Value) -> crate::value::Value {
    
    if !(crate::source_vm::listable(job, o)) {
        return crate::value::js_undefined();
    }
    let mut keys: bbp_rt::ArenaVec<crate::source_vm::OwnKey> = bbp_rt::ArenaVec::new();
    if !(crate::source_vm::own_property_keys(job.heap, o, &mut keys)) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::key_list(job.heap, o, &(keys)[..], true);
}

pub fn names_of(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut list: crate::value::Value, mut a: crate::value::Value) -> crate::value::Value {
    
    let mut l: i64 = ((crate::value::id(list)) as i64);
    for i in 0u32..(crate::source_vm::key_count(crate::source_vm::node(&*(job.heap), l))) {
        let mut k: crate::value::Value = { let _a0 = (((crate::source_vm::node(&*(job.heap), l).keys).wrapping_add(i)) as i64); crate::source_vm::property_row(&*(job.heap), _a0) }.key;
        if (((b == crate::realm::Builtin::ObjectGetOwnPropertyNames) && !(crate::value::is_string(k))) || ((b == crate::realm::Builtin::ObjectGetOwnPropertySymbols) && !(crate::value::is_symbol(k)))) {
            continue;
        }
        if !(push_element(job.heap, a, k)) {
            return crate::value::js_undefined();
        }
    }
    return if (job.heap.fault == crate::source_vm::Fault::None) {
        a
    } else { crate::value::js_undefined() };
}

pub fn push_element(heap: &mut crate::source_vm::Heap, mut a: crate::value::Value, mut v: crate::value::Value) -> bool {
    return { let _a0 = (({ let _a1 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(heap), _a1) }.length) as i64); crate::source_vm::set_element(heap, a, _a0, v) };
}

pub fn statics_plain(job: &mut crate::source_vm::Job<'_>, base: i64, mut r: crate::value::Value) {
    if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.operands).truncate_checked((base) as usize);
        crate::source_vm::deliver(job, r);
    }
}

pub fn walk_keys(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    loop {
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut list: crate::value::Value = job.frames[(at) as usize].callee;
        if (!(crate::value::is_object(list)) || ({ let _a0 = ((crate::value::id(list)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 16i8)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        let mut i: i64 = job.frames[(at) as usize].index;
        if (i >= ((crate::source_vm::key_count({ let _a1 = ((crate::value::id(list)) as i64); crate::source_vm::node(&*(job.heap), _a1) })) as i64)) {
            if (b == crate::realm::Builtin::ObjectAssign) {
                if !(next_source(job, at)) {
                    return;
                }
                continue;
            }
            { let _a2 = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize); let _a3 = job.frames[(at) as usize].output; crate::source_vm::finish_native(job, _a2, _a3) };
            return;
        }
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return;
        }
        let mut k: crate::value::Value = { let _a4 = ((({ let _a5 = ((crate::value::id(list)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.keys) as i64)).wrapping_add(i); crate::source_vm::property_row(&*(job.heap), _a4) }.key;
        { let _ix6 = (at) as usize; let _rhs7 = (i).wrapping_add(1i64); job.frames[_ix6].index = _rhs7; }
        if ((!(crate::value::is_string(k)) && (b != crate::realm::Builtin::ObjectAssign)) && (b != crate::realm::Builtin::ObjectGetOwnPropertyDescriptors)) {
            continue;
        }
        let mut o: crate::value::Value = job.frames[(at) as usize].input;
        if crate::proxy::is_proxy(&*(job.heap), o) {
            job.frames[(at) as usize].pc = 2i64;
            push_proxy(job, 2i64, o, k);
            return;
        }
        if (b == crate::realm::Builtin::ObjectGetOwnPropertyDescriptors) {
            crate::source_vm::prepare_function(job, o, k, false);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let mut p: crate::source_vm::Own = crate::source_vm::own_entry(job.heap, o, k);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if !(p.found) {
                continue;
            }
            if crate::realm::is_pending(p.value) {
                crate::realm::pending_fault(job.heap, k);
                return;
            }
            let mut d: crate::value::Value = crate::realm::descriptor_object(job.heap, p);
            if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a8 = job.frames[(at) as usize].output; let _a9 = crate::source_vm::attrs_data(); crate::source_vm::define_property(job.heap, _a8, k, d, _a9, 0i64) })) {
                return;
            }
            continue;
        }
        let mut e: crate::source_vm::Own = crate::source_vm::enumerable_entry(job.heap, o, k);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if (!(e.found) || ((e.attrs & crate::source_vm::attr_enumerable()) == 0u8)) {
            continue;
        }
        if (b == crate::realm::Builtin::ObjectKeys) {
            if !({ let _a10 = job.frames[(at) as usize].output; push_element(job.heap, _a10, k) }) {
                return;
            }
            continue;
        }
        if !(get_value(job, at, b, o, k)) {
            return;
        }
    }
}

pub fn next_source(job: &mut crate::source_vm::Job<'_>, at: i64) -> bool {
    
    let mut sources: crate::value::Value = job.frames[(at) as usize].receiver;
    loop {
        let mut i: i64 = job.frames[(at) as usize].argument_count;
        if (i >= (({ let _a0 = ((crate::value::id(sources)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.length) as i64)) {
            { let _a1 = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize); let _a2 = job.frames[(at) as usize].output; crate::source_vm::finish_native(job, _a1, _a2) };
            return false;
        }
        { let _ix3 = (at) as usize; let _rhs4 = (i).wrapping_add(1i64); job.frames[_ix3].argument_count = _rhs4; }
        let (mut v, mut found) = crate::source_vm::own_element(job.heap, sources, i);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        if (crate::value::tag(v) <= 1i64) {
            continue;
        }
        let mut from: crate::value::Value = crate::realm::to_object(job, v);
        if ((job.heap.fault != crate::source_vm::Fault::None) || !(crate::source_vm::listable(job, from))) {
            return false;
        }
        job.frames[(at) as usize].input = from;
        job.frames[(at) as usize].index = 0i64;
        if crate::proxy::is_proxy(&*(job.heap), from) {
            { let _ix5 = (at) as usize; let _rhs6 = crate::value::js_undefined(); job.frames[_ix5].callee = _rhs6; }
            job.frames[(at) as usize].pc = 1i64;
            { let _a7 = crate::value::js_undefined(); push_proxy(job, 1i64, from, _a7) };
            return false;
        }
        let mut list: crate::value::Value = own_key_list(job, from);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        job.frames[(at) as usize].callee = list;
        return true;
    }
}

pub fn get_value(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut o: crate::value::Value, mut k: crate::value::Value) -> bool {
    
    crate::source_vm::prepare_function(job, o, k, false);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, o, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = 3i64;
        crate::array_callbacks::run_getter(job, b, getter, o);
        return false;
    }
    return use_value(job, at, b, k, v);
}

pub fn use_value(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut k: crate::value::Value, mut v: crate::value::Value) -> bool {
    
    let mut out: crate::value::Value = job.frames[(at) as usize].output;
    if (b == crate::realm::Builtin::ObjectValues) {
        return push_element(job.heap, out, v);
    }
    if (b == crate::realm::Builtin::ObjectEntries) {
        let mut pair: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) };
        return ((((job.heap.fault == crate::source_vm::Fault::None) && crate::source_vm::set_element(job.heap, pair, 0i64, k)) && crate::source_vm::set_element(job.heap, pair, 1i64, v)) && push_element(job.heap, out, pair));
    }
    if (b != crate::realm::Builtin::ObjectAssign) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    if (!({ let _a1 = ((crate::value::id(out)) as i64); crate::source_vm::writable(&*(job), _a1) }) && !({ let _a2 = ((crate::value::id(out)) as i64); crate::regexp_object::shared_regexp(&*(job.heap), _a2) })) {
        crate::source_vm::image_write(job, k, b"" as &[u8]);
        return false;
    }
    crate::source_vm::prepare_function(job, out, k, true);
    crate::source_vm::prepare_function(job, out, k, false);
    if ((job.heap.fault == crate::source_vm::Fault::None) && crate::source_vm::length_converts(job.heap, out, k, v)) {
        job.frames[(at) as usize].pc = 20i64;
        if (crate::array_methods::push_operand(job, v) && crate::array_methods::push_operand(job, v)) {
            { let _a3 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a3, true, 2i64, 2i64) };
        }
        return false;
    }
    let (mut setter, mut ok) = crate::source_vm::write(job.heap, out, k, v);
    if crate::proxy::proxy_pending(&*(job.heap), 4i64) {
        job.frames[(at) as usize].pc = 4i64;
        crate::proxy::proxy_take(job, 4i64, out, v, true);
        return false;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        crate::source_vm::property_fault(job, out, k, true, true);
        return false;
    }
    if crate::value::is_object(setter) {
        job.frames[(at) as usize].pc = 4i64;
        { let _a4: [crate::value::Value; 1] = [v]; crate::function_calls::call_accessor(job, setter, out, &_a4[..]) };
        return false;
    }
    if !(ok) {
        crate::source_vm::refused_write(job, out, k);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            job.heap.fault = crate::source_vm::Fault::TypeError;
        }
        return false;
    }
    crate::source_vm::record(job, out, k, v);
    return true;
}

pub fn start_assign(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value], base: i64) {
    
    let mut target: crate::value::Value = { let _a0 = crate::realm::arg(args, 0i64); crate::realm::to_object(job, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (((args).len() as i64) <= 1i64) {
        statics_plain(job, base, target);
        return;
    }
    let mut sources: crate::value::Value = { let _a1 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    for (_i2, &v) in (&(args)[(1i64) as usize..])[..].iter().enumerate() {
        let i: i64 = _i2 as i64;
        if !(crate::source_vm::set_element(job.heap, sources, i, v)) {
            return;
        }
    }
    let mut at: i64 = { let _a3 = crate::realm::Builtin::ObjectAssign; let _a4 = crate::value::js_undefined(); statics_frame(job, _a3, base, 0i64, _a4, target) };
    job.frames[(at) as usize].receiver = sources;
    if next_source(job, at) {
        { let _a5 = crate::realm::Builtin::ObjectAssign; walk_keys(job, at, _a5) };
    }
}

pub fn start_iteration(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value], base: i64) {
    
    let mut items: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut callback: crate::value::Value = crate::realm::arg(args, 1i64);
    if (crate::value::tag(items) <= 1i64) {
        crate::realm::type_error(job, b"cannot convert to object" as &[u8]);
        return;
    }
    if ((b == crate::realm::Builtin::ObjectGroupBy) && !(crate::function_calls::is_callable(&*(job.heap), callback))) {
        crate::realm::type_error(job, b"not a function" as &[u8]);
        return;
    }
    let mut result: crate::value::Value = { let _a0 = if (b == crate::realm::Builtin::ObjectGroupBy) {
        crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::NodeLink::Null)
    } else { crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), } }; crate::source_vm::allocate(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    let mut at: i64 = { let _a1 = crate::value::js_undefined(); statics_frame(job, b, base, 19i64, _a1, result) };
    if (b == crate::realm::Builtin::ObjectGroupBy) {
        job.frames[(at) as usize].receiver = callback;
    }
    crate::array_methods::push_operand(job, items);
}

pub fn start_keyed(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    let mut own: bool = ((b == crate::realm::Builtin::ObjectHasOwn) || (b == crate::realm::Builtin::ReflectHas));
    let mut o: crate::value::Value = if own {
        crate::realm::arg(args, 0i64)
    } else { receiver };
    let mut kv: crate::value::Value = { let _a0 = if own {
        1i64
    } else { 0i64 }; crate::realm::arg(args, _a0) };
    if ((b == crate::realm::Builtin::ReflectHas) && !(crate::value::is_object(o))) {
        crate::realm::type_error(job, b"Reflect.has: the target is not an object" as &[u8]);
        return;
    }
    if ((b == crate::realm::Builtin::ObjectHasOwn) && (crate::value::tag(o) <= 1i64)) {
        crate::realm::type_error(job, b"cannot convert to object" as &[u8]);
        return;
    }
    if crate::source_vm::convertible(&*(job.heap), kv) {
        let mut at: i64 = { let _a1 = crate::value::js_undefined(); statics_frame(job, b, base, 11i64, o, _a1) };
        crate::array_methods::push_operand(job, kv);
        { let _a2 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a2, false, 1i64, 1i64) };
        return;
    }
    let mut k: crate::value::Value = crate::realm::property_key(job, b, kv);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if ((b == crate::realm::Builtin::ObjectHasOwn) || (b == crate::realm::Builtin::ObjectPrototypeHasOwnProperty)) {
        if (crate::value::tag(o) <= 1i64) {
            crate::realm::type_error(job, b"cannot convert to object" as &[u8]);
            return;
        }
        let mut found: bool = crate::realm::has_own(job, b, o, k);
        { let _a3 = crate::value::boolean(found); statics_plain(job, base, _a3) };
        return;
    }
    let mut at: i64 = { let _a4 = crate::value::js_undefined(); statics_frame(job, b, base, 11i64, o, _a4) };
    keyed(job, at, b, k);
}

pub fn keyed(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut k: crate::value::Value) {
    
    let mut o: crate::value::Value = job.frames[(at) as usize].input;
    if (b == crate::realm::Builtin::ReflectHas) {
        let mut found: bool = crate::source_vm::has_property(job.heap, o, k);
        if crate::proxy::proxy_pending(&*(job.heap), 5i64) {
            job.frames[(at) as usize].pc = 18i64;
            { let _a0 = crate::value::js_undefined(); let _a1 = crate::value::js_undefined(); crate::proxy::proxy_take(job, 5i64, _a0, _a1, false) };
            return;
        }
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a2 = job.frames[(at) as usize]; let _a3 = crate::value::boolean(found); crate::source_vm::finish_native(job, _a2, _a3) };
        }
        return;
    }
    if (crate::value::tag(o) <= 1i64) {
        crate::realm::type_error(job, b"cannot convert to object" as &[u8]);
        return;
    }
    if (b != crate::realm::Builtin::ObjectPrototypePropertyIsEnumerable) {
        let mut found: bool = crate::realm::has_own(job, b, o, k);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a4 = job.frames[(at) as usize]; let _a5 = crate::value::boolean(found); crate::source_vm::finish_native(job, _a4, _a5) };
        }
        return;
    }
    if crate::value::is_string(o) {
        let mut i: i64 = crate::source_vm::index(job.heap, k);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a6 = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize); let _a7 = crate::value::boolean(((i >= 0i64) && (i < crate::source_vm::str_len(&*(job.heap), o)))); crate::source_vm::finish_native(job, _a6, _a7) };
        }
        return;
    }
    if !(crate::value::is_object(o)) {
        { let _a8 = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize); let _a9 = crate::value::boolean(false); crate::source_vm::finish_native(job, _a8, _a9) };
        return;
    }
    if crate::proxy::is_proxy(&*(job.heap), o) {
        job.frames[(at) as usize].pc = 2i64;
        push_proxy(job, 2i64, o, k);
        return;
    }
    if !(crate::source_vm::listable(job, o)) {
        return;
    }
    let mut e: crate::source_vm::Own = crate::source_vm::enumerable_entry(job.heap, o, k);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        { let _a10 = job.frames[(at) as usize]; let _a11 = crate::value::boolean((e.found && ((e.attrs & crate::source_vm::attr_enumerable()) != 0u8))); crate::source_vm::finish_native(job, _a10, _a11) };
    }
}

pub fn start_reflect(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value], base: i64) {
    
    let mut o: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut kv: crate::value::Value = crate::realm::arg(args, 1i64);
    let mut set: bool = (b == crate::realm::Builtin::ReflectSet);
    if !(crate::value::is_object(o)) {
        { let _a0 = if set {
            b"Reflect.set: the target is not an object" as &[u8]
        } else { b"Reflect.get: the target is not an object" as &[u8] }; crate::realm::type_error(job, _a0) };
        return;
    }
    let mut given: i64 = if set {
        3i64
    } else { 2i64 };
    let mut receiver: crate::value::Value = if (((args).len() as i64) > given) {
        bbp_rt::idx_nobc(&(args)[..], (given) as usize)
    } else { o };
    let mut at: i64 = { let _a1 = if set {
        crate::realm::arg(args, 2i64)
    } else { crate::value::js_undefined() }; statics_frame(job, b, base, 11i64, o, _a1) };
    job.frames[(at) as usize].receiver = receiver;
    if crate::source_vm::convertible(&*(job.heap), kv) {
        crate::array_methods::push_operand(job, kv);
        { let _a2 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a2, false, 1i64, 1i64) };
        return;
    }
    let mut k: crate::value::Value = crate::realm::property_key(job, b, kv);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    reflect_access(job, at, b, k);
}

pub fn reflect_access(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut k: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut o: crate::value::Value = frame.input;
    let mut receiver: crate::value::Value = frame.receiver;
    if (b == crate::realm::Builtin::ReflectGet) {
        if !(crate::source_vm::listable(job, o)) {
            return;
        }
        crate::source_vm::prepare_function(job, o, k, false);
        let (mut v, mut getter) = crate::source_vm::read(job.heap, o, k);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if !(crate::value::is_object(getter)) {
            crate::source_vm::finish_native(job, frame, v);
            return;
        }
        job.frames[(at) as usize].pc = 18i64;
        crate::array_callbacks::run_getter(job, b, getter, receiver);
        return;
    }
    let mut value: crate::value::Value = frame.output;
    let mut setter: crate::value::Value = crate::value::js_undefined();
    let mut ok: bool = false;
    if (receiver == o) {
        if (!({ let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::writable(&*(job), _a0) }) && !({ let _a1 = ((crate::value::id(o)) as i64); crate::regexp_object::shared_regexp(&*(job.heap), _a1) })) {
            crate::source_vm::image_write(job, k, b"" as &[u8]);
            return;
        }
        crate::source_vm::prepare_function(job, o, k, true);
        crate::source_vm::prepare_function(job, o, k, false);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if crate::source_vm::length_converts(job.heap, o, k, value) {
            reflect_length(job, at, value);
            return;
        }
        let (mut f, mut accepted) = crate::source_vm::write(job.heap, o, k, value);
        setter = f;
        ok = accepted;
        if (((job.heap.fault == crate::source_vm::Fault::None) && ok) && !(crate::value::is_object(setter))) {
            crate::source_vm::record(job, o, k, value);
        }
    } else {
        let (mut f, mut accepted) = crate::source_vm::receiver_set(job, o, k, value, receiver);
        setter = f;
        ok = accepted;
    }
    if crate::proxy::proxy_pending(&*(job.heap), 4i64) {
        job.frames[(at) as usize].pc = 18i64;
        crate::proxy::proxy_take(job, 4i64, receiver, value, false);
        return;
    }
    if crate::proxy::proxy_pending(&*(job.heap), 7i64) {
        job.frames[(at) as usize].pc = 18i64;
        crate::proxy::proxy_set_receiver(job, k, value, false);
        return;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_hole(setter) {
        reflect_length(job, at, value);
        return;
    }
    if crate::value::is_object(setter) {
        job.frames[(at) as usize].pc = 21i64;
        { let _a2: [crate::value::Value; 1] = [value]; crate::function_calls::call_accessor(job, setter, receiver, &_a2[..]) };
        return;
    }
    { let _a3 = crate::value::boolean(ok); crate::source_vm::finish_native(job, frame, _a3) };
}

pub fn reflect_length(job: &mut crate::source_vm::Job<'_>, at: i64, mut value: crate::value::Value) {
    job.frames[(at) as usize].pc = 20i64;
    if (crate::array_methods::push_operand(job, value) && crate::array_methods::push_operand(job, value)) {
        { let _a0 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a0, true, 2i64, 2i64) };
    }
}

pub fn start_tag(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value, base: i64) {
    
    if (crate::value::tag(receiver) <= 1i64) {
        { let _a0 = crate::realm::object_tag(job, receiver); statics_plain(job, base, _a0) };
        return;
    }
    let (mut tag, mut getter) = crate::realm::tag_lookup(job, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::value::is_object(getter)) {
        { let _a1 = crate::realm::object_tag_text(job, receiver, tag); statics_plain(job, base, _a1) };
        return;
    }
    let mut o: crate::value::Value = crate::realm::to_object(job, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut at: i64 = { let _a2 = crate::realm::Builtin::ObjectPrototypeToString; let _a3 = crate::value::js_undefined(); statics_frame(job, _a2, base, 16i64, receiver, _a3) };
    { let _a4 = crate::realm::Builtin::ObjectPrototypeToString; crate::array_callbacks::run_getter(job, _a4, getter, o) };
}

pub fn start_locale(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value, base: i64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ObjectPrototypeToLocaleString;
    if (crate::value::tag(receiver) <= 1i64) {
        crate::realm::type_error(job, b"cannot convert to object" as &[u8]);
        return;
    }
    let mut at: i64 = { let _a0 = crate::value::js_undefined(); statics_frame(job, b, base, 17i64, receiver, _a0) };
    let (mut ready, mut m) = read_field(job, at, b, receiver, b"toString" as &[u8], 17i64);
    if ready {
        locale_call(job, at, m);
    }
}

pub fn read_field(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut o: crate::value::Value, name: &[u8], pc: i64) -> (bool, crate::value::Value) {
    
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, name);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return (false, crate::value::js_undefined());
    }
    let (mut v, mut getter) = crate::source_vm::read(job.heap, o, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return (false, crate::value::js_undefined());
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = pc;
        crate::array_callbacks::run_getter(job, b, getter, o);
        return (false, crate::value::js_undefined());
    }
    return (true, v);
}

pub fn locale_call(job: &mut crate::source_vm::Job<'_>, at: i64, mut m: crate::value::Value) {
    
    if !(crate::function_calls::is_callable(&*(job.heap), m)) {
        crate::realm::type_error(job, b"toString is not a function" as &[u8]);
        return;
    }
    job.frames[(at) as usize].pc = 18i64;
    { let _a0 = job.frames[(at) as usize].input; crate::function_calls::call_accessor(job, m, _a0, &[]) };
}

#[inline(always)]
pub fn statics_conditional(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::ObjectPrototypeToString) || (b == crate::realm::Builtin::ObjectHasOwn)) || (b == crate::realm::Builtin::ObjectPrototypeHasOwnProperty));
}

pub fn record_field(job: &mut crate::source_vm::Job<'_>, mut record: crate::value::Value, name: &[u8]) -> crate::value::Value {
    
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, name);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let (mut v, mut found) = crate::source_vm::own_property(job.heap, record, k);
    if (!(found) && (job.heap.fault == crate::source_vm::Fault::None)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
    }
    return v;
}

pub fn close_guard(job: &mut crate::source_vm::Job<'_>, at: i64, pc: i64) {
    { let _pv0 = crate::source_vm::Handler { frame: at, pc: pc, operands: ((job.operands).len() as i64), locals: ((job.locals).len() as i64), kind: crate::source_vm::HandlerKind::Catch, value: crate::value::js_undefined(), }; (job.handlers).push(_pv0) };
}

pub fn close_unguard(job: &mut crate::source_vm::Job<'_>, at: i64, pc: i64) {
    let mut n: i64 = ((job.handlers).len() as i64);
    if ((((n > 0i64) && (job.handlers[((n).wrapping_sub(1i64)) as usize].frame == at)) && (job.handlers[((n).wrapping_sub(1i64)) as usize].pc == pc)) && (job.handlers[((n).wrapping_sub(1i64)) as usize].kind == crate::source_vm::HandlerKind::Catch)) {
        (job.handlers).pop_nobc();
    }
}

pub fn descriptor_fields_object(heap: &mut crate::source_vm::Heap, mut d: crate::value::Value) -> crate::value::Value {
    let mut o: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a0) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut order: [i64; 6] = [2i64, 3i64, 4i64, 5i64, 0i64, 1i64];
    for &f in (order)[..].iter() {
        let (mut v, mut has) = crate::proxy::field_of(heap, d, f);
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if (has && !({ let _a1 = ((crate::value::id(o)) as i64); let _a2 = crate::source_vm::attrs_data(); crate::realm::realm_value(heap, _a1, &(crate::proxy::FIELD_NAMES[(f) as usize].text)[..], v, _a2) })) {
            return crate::value::js_undefined();
        }
    }
    return o;
}

pub fn statics_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if crate::integrity::integrity_walks(b) {
        crate::integrity::integrity_step(job, frame, b);
        return;
    }
    if ((frame.pc == 20i64) && statics_receiver(b)) {
        reflect_length_step(job, frame);
        return;
    }
    if (frame.pc == 20i64) {
        let mut n: crate::value::Value = crate::source_vm::converted_length(job);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut list: crate::value::Value = frame.callee;
        let mut k: crate::value::Value = { let _a0 = (((({ let _a1 = ((crate::value::id(list)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.keys) as i64)).wrapping_add(frame.index)).wrapping_sub(1i64); crate::source_vm::property_row(&*(job.heap), _a0) }.key;
        if ({ let _a2 = frame.output; crate::source_vm::length_kept(job.heap, _a2, n) } || use_value(job, at, b, k, n)) {
            walk_keys(job, at, b);
        }
        return;
    }
    let mut v: crate::value::Value = (job.operands).pop_checked();
    match frame.pc {
        1i64 => {
            if (!(crate::value::is_object(v)) || ({ let _a3 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.kind != 16i8)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            if statics_names(b) {
                let mut r: crate::value::Value = { let _a4 = frame.output; names_of(job, b, v, _a4) };
                if (job.heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::finish_native(job, frame, r);
                }
                return;
            }
            job.frames[(at) as usize].callee = v;
            job.frames[(at) as usize].index = 0i64;
            walk_keys(job, at, b);
        },
        2i64 => {
            if statics_keyed(b) {
                let mut enumerable: bool = (crate::value::is_object(v) && crate::proxy::flag_field(job.heap, v, 0i64));
                if (job.heap.fault == crate::source_vm::Fault::None) {
                    { let _a5 = crate::value::boolean(enumerable); crate::source_vm::finish_native(job, frame, _a5) };
                }
                return;
            }
            proxy_descriptor(job, at, b, v);
        },
        3i64 => {
            let mut list: crate::value::Value = frame.callee;
            let mut k: crate::value::Value = { let _a6 = (((({ let _a7 = ((crate::value::id(list)) as i64); crate::source_vm::node(&*(job.heap), _a7) }.keys) as i64)).wrapping_add(frame.index)).wrapping_sub(1i64); crate::source_vm::property_row(&*(job.heap), _a6) }.key;
            if use_value(job, at, b, k, v) {
                walk_keys(job, at, b);
            }
        },
        4i64 => {
            walk_keys(job, at, b);
        },
        19i64 => {
            begin_iteration(job, at, v);
        },
        5i64 => {
            if !(crate::value::is_object(v)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            job.frames[(at) as usize].callee = v;
            iterate(job, at);
        },
        6i64 => {
            step_result(job, at, b, v);
        },
        7i64 => {
            { let _a8 = crate::source_vm::truthy(&*(job.heap), v); step_done(job, at, b, _a8) };
        },
        8i64 => {
            take_item(job, at, b, v);
        },
        9i64 => {
            take_first(job, at, b, v);
        },
        10i64 => {
            take_second(job, at, b, v);
        },
        11i64 => if (statics_keyed(b) || statics_receiver(b)) {
            let mut k: crate::value::Value = crate::realm::property_key(job, b, v);
            if (job.heap.fault == crate::source_vm::Fault::None) {
                if statics_keyed(b) {
                    keyed(job, at, b, k);
                } else {
                    reflect_access(job, at, b, k);
                }
            }
        } else {
            take_key(job, at, b, v);
        },
        12i64 => {
            if crate::source_vm::convertible(&*(job.heap), v) {
                job.frames[(at) as usize].pc = 11i64;
                crate::array_methods::push_operand(job, v);
                { let _a9 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a9, false, 1i64, 1i64) };
                return;
            }
            take_key(job, at, b, v);
        },
        13i64 => {
            close_iterator(job, at, b, v);
        },
        14i64 => {
            call_return(job, at, v);
        },
        15i64 => {
            rethrow(job, at);
        },
        16i64 => {
            let mut r: crate::value::Value = { let _a10 = frame.input; crate::realm::object_tag_text(job, _a10, v) };
            if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::source_vm::finish_native(job, frame, r);
            }
        },
        17i64 => {
            locale_call(job, at, v);
        },
        18i64 => {
            crate::source_vm::finish_native(job, frame, v);
        },
        21i64 => {
            { let _a11 = crate::value::boolean(true); crate::source_vm::finish_native(job, frame, _a11) };
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn reflect_length_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut n: crate::value::Value = crate::source_vm::converted_length(job);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut r: crate::value::Value = frame.receiver;
    if crate::source_vm::length_kept(job.heap, r, n) {
        { let _a0 = crate::value::boolean(true); crate::source_vm::finish_native(job, frame, _a0) };
        return;
    }
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"length" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut setter, mut ok) = crate::source_vm::write(job.heap, r, k, n);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(setter) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if ok {
        crate::source_vm::record(job, r, k, n);
    }
    { let _a1 = crate::value::boolean(ok); crate::source_vm::finish_native(job, frame, _a1) };
}

pub fn proxy_descriptor(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut d: crate::value::Value) {
    
    let mut list: crate::value::Value = job.frames[(at) as usize].callee;
    let mut k: crate::value::Value = { let _a0 = (((({ let _a1 = ((crate::value::id(list)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.keys) as i64)).wrapping_add(job.frames[(at) as usize].index)).wrapping_sub(1i64); crate::source_vm::property_row(&*(job.heap), _a0) }.key;
    if (!(crate::value::is_undefined(d)) && (!(crate::value::is_object(d)) || ({ let _a2 = ((crate::value::id(d)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind != 16i8))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if (b == crate::realm::Builtin::ObjectGetOwnPropertyDescriptors) {
        if crate::value::is_object(d) {
            let mut o: crate::value::Value = descriptor_fields_object(job.heap, d);
            if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a3 = job.frames[(at) as usize].output; let _a4 = crate::source_vm::attrs_data(); crate::source_vm::define_property(job.heap, _a3, k, o, _a4, 0i64) })) {
                return;
            }
        }
        walk_keys(job, at, b);
        return;
    }
    if (!(crate::value::is_object(d)) || !(crate::proxy::flag_field(job.heap, d, 0i64))) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            walk_keys(job, at, b);
        }
        return;
    }
    if (b == crate::realm::Builtin::ObjectKeys) {
        if { let _a5 = job.frames[(at) as usize].output; push_element(job.heap, _a5, k) } {
            walk_keys(job, at, b);
        }
        return;
    }
    if { let _a6 = job.frames[(at) as usize].input; get_value(job, at, b, _a6, k) } {
        walk_keys(job, at, b);
    }
}

pub fn begin_iteration(job: &mut crate::source_vm::Job<'_>, at: i64, mut items: crate::value::Value) {
    job.frames[(at) as usize].pc = 5i64;
    crate::source_vm::get_iterator(job, items, -1i64);
}

pub fn iterate(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut record: crate::value::Value = job.frames[(at) as usize].callee;
    let mut it: crate::value::Value = record_field(job, record, b"iterator" as &[u8]);
    let mut next: crate::value::Value = record_field(job, record, b"next" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::function_calls::is_callable(&*(job.heap), next)) {
        crate::realm::type_error(job, b"iterator next is not a function" as &[u8]);
        return;
    }
    job.frames[(at) as usize].pc = 6i64;
    { let _ix0 = (at) as usize; let _rhs1 = crate::value::js_undefined(); job.frames[_ix0].input = _rhs1; }
    crate::function_calls::call_accessor(job, next, it, &[]);
}

pub fn step_result(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut r: crate::value::Value) {
    
    if !(crate::value::is_object(r)) {
        crate::realm::type_error(job, b"iterator result is not an object" as &[u8]);
        return;
    }
    job.frames[(at) as usize].input = r;
    let (mut ready, mut done) = read_field(job, at, b, r, b"done" as &[u8], 7i64);
    if ready {
        { let _a0 = crate::source_vm::truthy(&*(job.heap), done); step_done(job, at, b, _a0) };
    }
}

pub fn step_done(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, done: bool) {
    if done {
        { let _a0 = job.frames[(at) as usize]; let _a1 = job.frames[(at) as usize].output; crate::source_vm::finish_native(job, _a0, _a1) };
        return;
    }
    let (mut ready, mut v) = { let _a2 = job.frames[(at) as usize].input; read_field(job, at, b, _a2, b"value" as &[u8], 8i64) };
    if ready {
        take_item(job, at, b, v);
    }
}

pub fn take_item(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut v: crate::value::Value) {
    
    job.frames[(at) as usize].input = v;
    close_guard(job, at, 13i64);
    if (b == crate::realm::Builtin::ObjectGroupBy) {
        let mut k: i64 = job.frames[(at) as usize].index;
        job.frames[(at) as usize].pc = 12i64;
        let mut f64k: f64 = ((k) as f64);
        { let _a0 = job.frames[(at) as usize].receiver; let _a1 = crate::value::js_undefined(); let _a2: [crate::value::Value; 2] = [v, crate::value::number(f64k)]; crate::function_calls::call_accessor(job, _a0, _a1, &_a2[..]) };
        return;
    }
    if !(crate::value::is_object(v)) {
        crate::realm::type_error(job, b"iterator value is not an entry object" as &[u8]);
        return;
    }
    let (mut ready, mut k) = read_field(job, at, b, v, b"0" as &[u8], 9i64);
    if ready {
        take_first(job, at, b, k);
    }
}

pub fn take_first(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut k: crate::value::Value) {
    job.frames[(at) as usize].receiver = k;
    let (mut ready, mut v) = { let _a0 = job.frames[(at) as usize].input; read_field(job, at, b, _a0, b"1" as &[u8], 10i64) };
    if ready {
        take_second(job, at, b, v);
    }
}

pub fn take_second(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut v: crate::value::Value) {
    
    let mut k: crate::value::Value = job.frames[(at) as usize].receiver;
    job.frames[(at) as usize].input = v;
    { let _ix0 = (at) as usize; let _rhs1 = crate::value::js_undefined(); job.frames[_ix0].receiver = _rhs1; }
    if crate::source_vm::convertible(&*(job.heap), k) {
        job.frames[(at) as usize].pc = 11i64;
        crate::array_methods::push_operand(job, k);
        { let _a2 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a2, false, 1i64, 1i64) };
        return;
    }
    take_key(job, at, b, k);
}

pub fn take_key(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut kv: crate::value::Value) {
    
    let mut out: crate::value::Value = job.frames[(at) as usize].output;
    let mut v: crate::value::Value = job.frames[(at) as usize].input;
    let mut k: crate::value::Value = crate::realm::property_key(job, b, kv);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (b == crate::realm::Builtin::ObjectFromEntries) {
        if !({ let _a0 = crate::source_vm::attrs_data(); crate::source_vm::define_property(job.heap, out, k, v, _a0, 0i64) }) {
            if (job.heap.fault == crate::source_vm::Fault::None) {
                job.heap.fault = crate::source_vm::Fault::TypeError;
            }
            return;
        }
        crate::source_vm::record(job, out, k, v);
    } else {
        let (mut group, mut found) = crate::source_vm::own_property(job.heap, out, k);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut g: crate::value::Value = group;
        if !(found) {
            g = { let _a1 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a1) };
            if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a2 = crate::source_vm::attrs_data(); crate::source_vm::define_property(job.heap, out, k, g, _a2, 0i64) })) {
                return;
            }
        }
        if (!(crate::value::is_object(g)) || !(push_element(job.heap, g, v))) {
            if (job.heap.fault == crate::source_vm::Fault::None) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
            }
            return;
        }
        job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
    }
    close_unguard(job, at, 13i64);
    iterate(job, at);
}

pub fn close_iterator(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut e: crate::value::Value) {
    
    job.frames[(at) as usize].input = e;
    let mut it: crate::value::Value = { let _a0 = job.frames[(at) as usize].callee; record_field(job, _a0, b"iterator" as &[u8]) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    close_guard(job, at, 15i64);
    let (mut ready, mut m) = read_field(job, at, b, it, b"return" as &[u8], 14i64);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if ready {
        call_return(job, at, m);
    }
}

pub fn call_return(job: &mut crate::source_vm::Job<'_>, at: i64, mut m: crate::value::Value) {
    
    if ((crate::value::tag(m) <= 1i64) || !(crate::function_calls::is_callable(&*(job.heap), m))) {
        rethrow(job, at);
        return;
    }
    let mut it: crate::value::Value = { let _a0 = job.frames[(at) as usize].callee; record_field(job, _a0, b"iterator" as &[u8]) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    job.frames[(at) as usize].pc = 15i64;
    crate::function_calls::call_accessor(job, m, it, &[]);
}

pub fn rethrow(job: &mut crate::source_vm::Job<'_>, at: i64) {
    close_unguard(job, at, 15i64);
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    { let _a0 = frame.input; crate::source_vm::raise(job, _a0, frame) };
}

