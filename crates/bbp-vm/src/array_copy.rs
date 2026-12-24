// Emitted from crates/big-boy-pants-js/src/array_copy.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const mutate_stage__Step: i64 = 13i64;
pub const mutate_stage__Map: i64 = 14i64;
pub const mutate_stage__Close: i64 = 15i64;
pub const mutate_stage__Like: i64 = 16i64;

pub fn range_error(owner: &mut crate::source_vm::Job<'_>, message: &[u8]) {
    
    (owner.detail).clear();
    for &c in (message)[..].iter() {
        (owner.detail).push(((c) as u16));
    }
    owner.heap.fault = crate::source_vm::Fault::RangeError;
}

pub fn start_array_static(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    if (((b == crate::realm::Builtin::ArrayFrom) && !(crate::value::is_undefined(crate::realm::arg(args, 1i64)))) && !({ let _a0 = crate::realm::arg(args, 1i64); crate::function_calls::is_callable(&*(job.heap), _a0) })) {
        crate::realm::type_error(job, b"the map function must be a function or undefined" as &[u8]);
        return;
    }
    let mut input: crate::value::Value = crate::value::object(crate::realm::array_constructor_row());
    if (b == crate::realm::Builtin::ArrayPrototypeConcat) {
        input = crate::realm::to_object(job, receiver);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    if (((13i64).wrapping_add(((args).len() as i64))).wrapping_add(2i64) > ((job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))).wrapping_sub(base)) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    let mut copied: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (copied).append_slice(&(args)[..]);
    (job.operands).truncate_checked((base) as usize);
    for i in 0i64..(13i64) {
        { let _pv1 = if (((i >= 1i64) && (i < 7i64)) || (i == 12i64)) {
            crate::value::js_undefined()
        } else { crate::value::number(0.0f64) }; (job.operands).push(_pv1) };
    }
    (job.operands).append_slice(&(&(copied)[..])[..]);
    { let _pv2 = crate::source_vm::Frame { function: -1i64, pc: 1i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: receiver, argument_count: 0i64, input: input, output: crate::value::js_undefined(), index: ((copied).len() as i64), native: crate::source_vm::Native::ArrayMethod { which: b, }, }; (job.frames).push(_pv2) };
}

pub fn array_copier(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::ArrayPrototypeSlice | crate::realm::Builtin::ArrayPrototypeConcat | crate::realm::Builtin::ArrayPrototypeFlat | crate::realm::Builtin::ArrayPrototypeToReversed | crate::realm::Builtin::ArrayPrototypeWith | crate::realm::Builtin::ArrayOf | crate::realm::Builtin::ArrayFrom => true,
        _ => false,
    };
}

#[inline(always)]
pub fn copier_species(mut b: crate::realm::Builtin) -> bool {
    return ((((b == crate::realm::Builtin::ArrayPrototypeSlice) || (b == crate::realm::Builtin::ArrayPrototypeConcat)) || (b == crate::realm::Builtin::ArrayPrototypeFlat)) || (b == crate::realm::Builtin::ArrayPrototypeSplice));
}

#[inline(always)]
pub fn copier_static(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::ArrayPrototypeConcat) || (b == crate::realm::Builtin::ArrayOf)) || (b == crate::realm::Builtin::ArrayFrom));
}

pub fn plain_slice(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    if (((((!(crate::value::is_object(receiver)) || (job.protected_nodes != 0i64)) || (job.heap.limits.work != 9223372036854775807i64)) || (job.heap.limits.steps != 9223372036854775807i64)) || ((((job.frames).len() as i64)).wrapping_add(2i64) >= job.heap.limits.frames)) || (((((job.locals).len() as i64)).wrapping_add(((job.operands).len() as i64))).wrapping_add(64i64) >= job.heap.limits.stack)) {
        return crate::value::js_hole();
    }
    let mut id: u32 = crate::value::id(receiver);
    let source: crate::source_vm::Node = *(crate::source_vm::node(&*(job.heap), ((id) as i64)));
    if ((((source.kind != 1i8) || crate::source_vm::initialized(&source)) || !(crate::source_vm::implicit_parent(&source))) || !(crate::source_vm::clean_indices(job.heap))) {
        return crate::value::js_hole();
    }
    let mut from: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut to: crate::value::Value = crate::realm::arg(args, 1i64);
    if ((!(crate::value::is_number(from)) && !(crate::value::is_undefined(from))) || (!(crate::value::is_number(to)) && !(crate::value::is_undefined(to)))) {
        return crate::value::js_hole();
    }
    let mut len: i64 = ((source.length) as i64);
    let mut start: i64 = if crate::value::is_undefined(from) {
        0i64
    } else { crate::array_mutators::relative_index(crate::coerce::to_integer_or_infinity(crate::value::num(from)), len) };
    let mut end: i64 = if crate::value::is_undefined(to) {
        len
    } else { crate::array_mutators::relative_index(crate::coerce::to_integer_or_infinity(crate::value::num(to)), len) };
    let mut count: i64 = crate::gs_std_std::max__i64(0i64, (end).wrapping_sub(start));
    if (((count > crate::array_mutators::mutator_fast_limit()) || !(crate::source_vm::values_fit(&*(job.heap), count))) || !(crate::source_vm::nodes_fit(&*(job.heap), 1i64))) {
        return crate::value::js_hole();
    }
    let mut key: crate::value::Value = crate::source_vm::find_key(&*(job.heap), b"constructor" as &[u8]);
    if !(crate::value::is_string(key)) {
        return crate::value::js_hole();
    }
    let mut own: crate::source_vm::Own = crate::source_vm::find_own(job.heap, ((id) as i64), key);
    let mut ctor: crate::source_vm::Own = if own.found {
        own
    } else { { let _a0 = crate::realm::array_prototype_row(); crate::source_vm::find_own(job.heap, _a0, key) } };
    if ((!(ctor.found) || (ctor.value != crate::value::object(crate::realm::array_constructor_row()))) || !(crate::array_callbacks::intrinsic_species(job.heap))) {
        return crate::value::js_hole();
    }
    let mut stored: i64 = crate::gs_std_std::min__i64(count, crate::gs_std_std::max__i64(0i64, (((source.count) as i64)).wrapping_sub(start)));
    if !(crate::source_vm::charge(job.heap, stored)) {
        return crate::value::js_undefined();
    }
    let mut base: i64 = crate::source_vm::copy_elements(job.heap, &source, start, stored, 0i64);
    if (base < 0i64) {
        return crate::value::js_undefined();
    }
    return { let _a1 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: ((count) as u32), start: ((base) as u32), count: ((stored) as u32), value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a1) };
}

pub fn copier_caught(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, closed: bool) {
    
    let mut base: i64 = job.frames[(at) as usize].operand_base;
    if (b != crate::realm::Builtin::ArrayFrom) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut e: crate::value::Value = (job.operands).pop_checked();
    if closed {
        { let _a0 = job.operands[((base).wrapping_add(12i64)) as usize]; let _a1 = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize); crate::source_vm::raise(job, _a0, _a1) };
        return;
    }
    { let _ix2 = ((base).wrapping_add(12i64)) as usize; let _rhs3 = e; job.operands[_ix2] = _rhs3; }
    crate::array_mutators::mutate_put(job, base, 0i64, 0i64);
    crate::array_mutators::mutate_put(job, base, 7i64, 15i64);
    job.frames[(at) as usize].pc = 1i64;
}

pub fn copy_unit(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro, mut b: crate::realm::Builtin) {
    match b {
        crate::realm::Builtin::ArrayPrototypeSlice => {
            slice_unit(job, m);
        },
        crate::realm::Builtin::ArrayPrototypeConcat => {
            concat_unit(job, m);
        },
        crate::realm::Builtin::ArrayPrototypeFlat => {
            flat_unit(job, m);
        },
        crate::realm::Builtin::ArrayPrototypeToReversed | crate::realm::Builtin::ArrayPrototypeWith => {
            replace_unit(job, m, b);
        },
        crate::realm::Builtin::ArrayOf => {
            of_unit(job, m);
        },
        crate::realm::Builtin::ArrayFrom => {
            from_unit(job, m);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn slice_unit(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeSlice;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut stage: i64 = { let _a0 = m.base; crate::array_mutators::mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let mut from: f64 = { let _a1 = copier_arg(&*(job), &*(m), 0i64); crate::array_mutators::micro_number(job, m, b, _a1) };
        if m.stop {
            return;
        }
        let mut end: crate::value::Value = copier_arg(&*(job), &*(m), 1i64);
        let mut to: f64 = ((len) as f64);
        if !(crate::value::is_undefined(end)) {
            to = crate::array_mutators::micro_number(job, m, b, end);
            if m.stop {
                return;
            }
        }
        let mut k: i64 = crate::array_mutators::relative_index(from, len);
        let mut last: i64 = crate::array_mutators::relative_index(to, len);
        crate::array_mutators::micro_unit_done(job, m);
        { let _a2 = m.base; crate::array_mutators::mutate_put(job, _a2, 8i64, k) };
        { let _a3 = m.base; crate::array_mutators::mutate_put(job, _a3, 9i64, last) };
        { let _a4 = m.base; crate::array_mutators::mutate_put(job, _a4, 10i64, 0i64) };
        { let _a5 = m.base; let _a6 = crate::gs_std_std::max__i64((last).wrapping_sub(k), 0i64); crate::array_mutators::mutate_put(job, _a5, 11i64, _a6) };
        if { let _a7 = m.at; crate::array_callbacks::species_begin(job, _a7, b) } {
            { let _a8 = m.base; crate::array_mutators::mutate_put(job, _a8, 7i64, 5i64) };
        } else {
            m.stop = true;
        }
        return;
    }
    let mut k: i64 = { let _a9 = m.base; crate::array_mutators::mutate_number(&*(job), _a9, 8i64) };
    let mut last: i64 = { let _a10 = m.base; crate::array_mutators::mutate_number(&*(job), _a10, 9i64) };
    let mut n: i64 = { let _a11 = m.base; crate::array_mutators::mutate_number(&*(job), _a11, 10i64) };
    let mut a: crate::value::Value = job.frames[(m.at) as usize].output;
    if (stage == 5i64) {
        if (((((n == 0i64) && (k < last)) && ({ let _a12 = m.base; crate::array_mutators::mutate_number(&*(job), _a12, 0i64) } == 0i64)) && !((a == o))) && copier_dense(job, a)) {
            let mut fast: bool = crate::array_mutators::mutator_dense(job, o, len);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                m.stop = true;
                return;
            }
            if fast {
                for i in (k)..(last) {
                    if !({ let _a13 = (i).wrapping_sub(k); let _a14 = crate::array_sort::sort_value(job.heap, o, i); crate::source_vm::set_element(job.heap, a, _a13, _a14) }) {
                        m.stop = true;
                        return;
                    }
                }
                { let _a15 = m.base; crate::array_mutators::mutate_put(job, _a15, 8i64, last) };
                { let _a16 = m.base; let _a17 = (last).wrapping_sub(k); crate::array_mutators::mutate_put(job, _a16, 10i64, _a17) };
                { let _a18 = m.base; crate::array_mutators::mutate_put(job, _a18, 7i64, 4i64) };
                return;
            }
        }
        if (k >= last) {
            { let _a19 = m.base; crate::array_mutators::mutate_put(job, _a19, 7i64, 4i64) };
            return;
        }
        let mut present: bool = crate::array_mutators::micro_has(job, m, o, k);
        if m.stop {
            return;
        }
        if present {
            let mut v: crate::value::Value = crate::array_mutators::micro_get(job, m, b, o, k);
            if m.stop {
                return;
            }
            crate::array_mutators::micro_create(job, m, a, n, v);
            if m.stop {
                return;
            }
        }
        { let _a20 = m.base; let _a21 = (k).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a20, 8i64, _a21) };
        { let _a22 = m.base; let _a23 = (n).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a22, 10i64, _a23) };
        crate::array_mutators::micro_unit_done(job, m);
        return;
    }
    crate::array_mutators::micro_set_length(job, m, b, a, n);
    if m.stop {
        return;
    }
    crate::array_mutators::micro_finish(job, m, a);
}

#[inline(always)]
pub fn copier_arg(job: &crate::source_vm::Job<'_>, m: &crate::array_mutators::Micro, i: i64) -> crate::value::Value {
    return if (i < job.frames[(m.at) as usize].index) {
        job.operands[(((m.base).wrapping_add(13i64)).wrapping_add(i)) as usize]
    } else { crate::value::js_undefined() };
}

#[inline(always)]
pub fn copier_dense(job: &mut crate::source_vm::Job<'_>, mut a: crate::value::Value) -> bool {
    return ((crate::source_vm::dense(job, a) && { let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::writable(&*(job), _a0) }) && !(crate::source_vm::initialized({ let _a1 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a1) })));
}

pub fn concat_unit(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeConcat;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut count: i64 = job.frames[(m.at) as usize].index;
    let mut stage: i64 = { let _a0 = m.base; crate::array_mutators::mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        if { let _a1 = m.at; crate::array_callbacks::species_begin(job, _a1, b) } {
            { let _a2 = m.base; crate::array_mutators::mutate_put(job, _a2, 7i64, 5i64) };
        } else {
            m.stop = true;
        }
        return;
    }
    let mut i: i64 = { let _a3 = m.base; crate::array_mutators::mutate_number(&*(job), _a3, 8i64) };
    let mut n: i64 = { let _a4 = m.base; crate::array_mutators::mutate_number(&*(job), _a4, 10i64) };
    let mut a: crate::value::Value = job.frames[(m.at) as usize].output;
    if (stage == 4i64) {
        crate::array_mutators::micro_set_length(job, m, b, a, n);
        if m.stop {
            return;
        }
        crate::array_mutators::micro_finish(job, m, a);
        return;
    }
    if (i > count) {
        { let _a5 = m.base; crate::array_mutators::mutate_put(job, _a5, 7i64, 4i64) };
        return;
    }
    let mut e: crate::value::Value = if (i == 0i64) {
        o
    } else { job.operands[((((m.base).wrapping_add(13i64)).wrapping_add(i)).wrapping_sub(1i64)) as usize] };
    if (stage == 5i64) {
        let mut spread: bool = false;
        let mut item: crate::value::Value = crate::source_vm::form_value(job.heap, e);
        if (crate::value::is_object(item) && crate::source_vm::convertible(&*(job.heap), item)) {
            let mut s: crate::value::Value = { let _a6 = crate::value::symbol_value(9i64); micro_get_key(job, m, b, item, _a6) };
            if m.stop {
                return;
            }
            if crate::value::is_undefined(s) {
                spread = micro_is_array(job, m, item);
                if m.stop {
                    return;
                }
            } else {
                spread = { let _a7 = crate::source_vm::form_value(job.heap, s); crate::source_vm::truthy(&*(job.heap), _a7) };
            }
        }
        if !(spread) {
            if (((n) as f64) >= crate::array_methods::max_safe_integer()) {
                crate::realm::type_error(job, b"array-like length exceeds 2^53 - 1" as &[u8]);
                m.stop = true;
                return;
            }
            crate::array_mutators::micro_create(job, m, a, n, e);
            if m.stop {
                return;
            }
            { let _a8 = m.base; let _a9 = (i).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a8, 8i64, _a9) };
            { let _a10 = m.base; let _a11 = (n).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a10, 10i64, _a11) };
            crate::array_mutators::micro_unit_done(job, m);
            return;
        }
        let mut length: i64 = micro_length(job, m, b, item);
        if m.stop {
            return;
        }
        if (((length) as f64) > (crate::array_methods::max_safe_integer() - ((n) as f64))) {
            crate::realm::type_error(job, b"array-like length exceeds 2^53 - 1" as &[u8]);
            m.stop = true;
            return;
        }
        crate::array_mutators::micro_unit_done(job, m);
        { let _a12 = m.base; crate::array_mutators::mutate_put(job, _a12, 9i64, 0i64) };
        { let _a13 = m.base; crate::array_mutators::mutate_put(job, _a13, 11i64, length) };
        { let _a14 = m.base; crate::array_mutators::mutate_put(job, _a14, 7i64, 2i64) };
        if (!((a == item)) && copier_dense(job, a)) {
            let mut fast: bool = crate::array_mutators::mutator_dense(job, item, length);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                m.stop = true;
                return;
            }
            if fast {
                for j in 0i64..(length) {
                    if !({ let _a15 = (n).wrapping_add(j); let _a16 = crate::array_sort::sort_value(job.heap, item, j); crate::source_vm::set_element(job.heap, a, _a15, _a16) }) {
                        m.stop = true;
                        return;
                    }
                }
                { let _a17 = m.base; crate::array_mutators::mutate_put(job, _a17, 9i64, length) };
                { let _a18 = m.base; let _a19 = (n).wrapping_add(length); crate::array_mutators::mutate_put(job, _a18, 10i64, _a19) };
            }
        }
        return;
    }
    let mut k: i64 = { let _a20 = m.base; crate::array_mutators::mutate_number(&*(job), _a20, 9i64) };
    if (k >= { let _a21 = m.base; crate::array_mutators::mutate_number(&*(job), _a21, 11i64) }) {
        { let _a22 = m.base; let _a23 = (i).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a22, 8i64, _a23) };
        { let _a24 = m.base; crate::array_mutators::mutate_put(job, _a24, 7i64, 5i64) };
        return;
    }
    let mut item: crate::value::Value = crate::source_vm::form_value(job.heap, e);
    let mut present: bool = crate::array_mutators::micro_has(job, m, item, k);
    if m.stop {
        return;
    }
    if present {
        let mut v: crate::value::Value = crate::array_mutators::micro_get(job, m, b, item, k);
        if m.stop {
            return;
        }
        crate::array_mutators::micro_create(job, m, a, n, v);
        if m.stop {
            return;
        }
    }
    { let _a25 = m.base; let _a26 = (k).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a25, 9i64, _a26) };
    { let _a27 = m.base; let _a28 = (n).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a27, 10i64, _a28) };
    crate::array_mutators::micro_unit_done(job, m);
}

pub fn micro_get_key(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro, mut b: crate::realm::Builtin, mut o: crate::value::Value, mut key: crate::value::Value) -> crate::value::Value {
    
    let (mut replayed, mut memo) = crate::array_mutators::micro_replay(job, m);
    if replayed {
        return memo;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return crate::value::js_undefined();
    }
    let (mut v, mut getter) = crate::source_vm::read(job.heap, o, key);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return crate::value::js_undefined();
    }
    if crate::value::is_object(getter) {
        crate::array_mutators::micro_wait(job, m);
        crate::array_callbacks::run_getter(job, b, getter, o);
        return crate::value::js_undefined();
    }
    crate::array_mutators::micro_record(job, m, v, true);
    return v;
}

pub fn micro_is_array(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro, mut v: crate::value::Value) -> bool {
    let (mut replayed, mut memo) = crate::array_mutators::micro_replay(job, m);
    if replayed {
        return crate::value::flag(memo);
    }
    let mut r: bool = crate::proxy::is_array_value(job, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return false;
    }
    { let _a0 = crate::value::boolean(r); crate::array_mutators::micro_record(job, m, _a0, false) };
    return r;
}

pub fn micro_length(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro, mut b: crate::realm::Builtin, mut o: crate::value::Value) -> i64 {
    let mut v: crate::value::Value = micro_get_named(job, m, b, o, b"length" as &[u8]);
    if m.stop {
        return 0i64;
    }
    let mut n: f64 = crate::array_mutators::micro_to_number(job, m, b, v);
    if m.stop {
        return 0i64;
    }
    return ((crate::coerce::to_length(n)) as i64);
}

pub fn micro_get_named(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro, mut b: crate::realm::Builtin, mut o: crate::value::Value, name: &[u8]) -> crate::value::Value {
    let mut key: crate::value::Value = crate::source_vm::key_named(job.heap, name);
    return micro_get_key(job, m, b, o, key);
}

pub fn flat_unit(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeFlat;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut stage: i64 = { let _a0 = m.base; crate::array_mutators::mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let mut d: crate::value::Value = copier_arg(&*(job), &*(m), 0i64);
        let mut depth: f64 = 1.0f64;
        if !(crate::value::is_undefined(d)) {
            depth = crate::array_mutators::micro_number(job, m, b, d);
            if m.stop {
                return;
            }
        }
        crate::array_mutators::micro_unit_done(job, m);
        let mut stack: crate::value::Value = { let _a1 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a1) };
        if ((((job.heap.fault != crate::source_vm::Fault::None) || !(crate::source_vm::set_element(job.heap, stack, 0i64, o))) || !({ let _a2 = crate::value::number(0.0f64); crate::source_vm::set_element(job.heap, stack, 1i64, _a2) })) || !({ let _a3 = crate::value::number(((len) as f64)); crate::source_vm::set_element(job.heap, stack, 2i64, _a3) })) {
            m.stop = true;
            return;
        }
        { let _ix4 = (m.at) as usize; let _rhs5 = stack; job.frames[_ix4].callee = _rhs5; }
        { let _a6 = m.base; crate::array_mutators::mutate_put(job, _a6, 10i64, 0i64) };
        { let _ix7 = ((m.base).wrapping_add(11i64)) as usize; let _rhs8 = crate::value::number(crate::gs_std_std::max__f64(crate::gs_std_std::min__f64(depth, crate::array_methods::max_safe_integer()), 0.0f64)); job.operands[_ix7] = _rhs8; }
        if { let _a9 = m.at; crate::array_callbacks::species_begin(job, _a9, b) } {
            { let _a10 = m.base; crate::array_mutators::mutate_put(job, _a10, 7i64, 5i64) };
        } else {
            m.stop = true;
        }
        return;
    }
    let mut stack: crate::value::Value = job.frames[(m.at) as usize].callee;
    let mut a: crate::value::Value = job.frames[(m.at) as usize].output;
    if (!(crate::value::is_object(stack)) || ({ let _a11 = ((crate::value::id(stack)) as i64); crate::source_vm::node(&*(job.heap), _a11) }.kind != 1i8)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        m.stop = true;
        return;
    }
    let mut top: i64 = (({ let _a12 = ((crate::value::id(stack)) as i64); crate::source_vm::node(&*(job.heap), _a12) }.length) as i64);
    if (top < 3i64) {
        crate::array_mutators::micro_finish(job, m, a);
        return;
    }
    let mut source: crate::value::Value = { let _a13 = (top).wrapping_sub(3i64); crate::array_sort::sort_value(job.heap, stack, _a13) };
    let mut k: i64 = ((crate::value::num({ let _a14 = (top).wrapping_sub(2i64); crate::array_sort::sort_value(job.heap, stack, _a14) })) as i64);
    let mut length: i64 = ((crate::value::num({ let _a15 = (top).wrapping_sub(1i64); crate::array_sort::sort_value(job.heap, stack, _a15) })) as i64);
    if !(crate::value::is_object(source)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        m.stop = true;
        return;
    }
    if (k >= length) {
        if !({ let _a16 = crate::value::number((((top).wrapping_sub(3i64)) as f64)); crate::source_vm::array_length(job.heap, stack, _a16) }) {
            m.stop = true;
        }
        return;
    }
    let mut n: i64 = { let _a17 = m.base; crate::array_mutators::mutate_number(&*(job), _a17, 10i64) };
    let mut level: i64 = (top / 3i64);
    let mut present: bool = crate::array_mutators::micro_has(job, m, source, k);
    if m.stop {
        return;
    }
    let mut deeper: bool = false;
    let mut element: crate::value::Value = crate::value::js_undefined();
    let mut inner: i64 = 0i64;
    if present {
        element = crate::array_mutators::micro_get(job, m, b, source, k);
        if m.stop {
            return;
        }
        if (level <= { let _a18 = m.base; crate::array_mutators::mutate_number(&*(job), _a18, 11i64) }) {
            deeper = micro_is_array(job, m, element);
            if m.stop {
                return;
            }
        }
        if deeper {
            inner = micro_length(job, m, b, element);
            if m.stop {
                return;
            }
        } else {
            if (((n) as f64) >= crate::array_methods::max_safe_integer()) {
                crate::realm::type_error(job, b"array-like length exceeds 2^53 - 1" as &[u8]);
                m.stop = true;
                return;
            }
            crate::array_mutators::micro_create(job, m, a, n, element);
            if m.stop {
                return;
            }
            { let _a19 = m.base; let _a20 = (n).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a19, 10i64, _a20) };
        }
    }
    if !({ let _a21 = (top).wrapping_sub(2i64); let _a22 = crate::value::number((((k).wrapping_add(1i64)) as f64)); crate::source_vm::set_element(job.heap, stack, _a21, _a22) }) {
        m.stop = true;
        return;
    }
    if deeper {
        if (level >= (job.heap.limits.frames).wrapping_sub(((job.frames).len() as i64))) {
            job.heap.fault = crate::source_vm::Fault::StackLimit;
            m.stop = true;
            return;
        }
        if ((!(crate::source_vm::set_element(job.heap, stack, top, element)) || !({ let _a23 = (top).wrapping_add(1i64); let _a24 = crate::value::number(0.0f64); crate::source_vm::set_element(job.heap, stack, _a23, _a24) })) || !({ let _a25 = (top).wrapping_add(2i64); let _a26 = crate::value::number(((inner) as f64)); crate::source_vm::set_element(job.heap, stack, _a25, _a26) })) {
            m.stop = true;
            return;
        }
    }
    crate::array_mutators::micro_unit_done(job, m);
}

pub fn replace_unit(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro, mut b: crate::realm::Builtin) {
    
    let mut reversing: bool = (b == crate::realm::Builtin::ArrayPrototypeToReversed);
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut stage: i64 = { let _a0 = m.base; crate::array_mutators::mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let mut actual: i64 = -1i64;
        if !(reversing) {
            let mut relative: f64 = { let _a1 = copier_arg(&*(job), &*(m), 0i64); crate::array_mutators::micro_number(job, m, b, _a1) };
            if m.stop {
                return;
            }
            let mut position: f64 = if (relative >= 0.0f64) {
                relative
            } else { (((len) as f64) + relative) };
            if (!((position >= 0.0f64)) || (position >= ((len) as f64))) {
                range_error(job, b"invalid index" as &[u8]);
                m.stop = true;
                return;
            }
            actual = ((position) as i64);
            crate::array_mutators::micro_unit_done(job, m);
        }
        let mut a: crate::value::Value = copier_plain(job, m, b, len);
        if m.stop {
            return;
        }
        { let _ix2 = (m.at) as usize; let _rhs3 = a; job.frames[_ix2].output = _rhs3; }
        { let _a4 = m.base; crate::array_mutators::mutate_put(job, _a4, 8i64, 0i64) };
        { let _a5 = m.base; crate::array_mutators::mutate_put(job, _a5, 9i64, actual) };
        { let _a6 = m.base; crate::array_mutators::mutate_put(job, _a6, 7i64, 10i64) };
        let mut fast: bool = crate::array_mutators::mutator_dense(job, o, len);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        if fast {
            for i in 0i64..(len) {
                if !({ let _a7 = if reversing {
                    { let _a8 = ((len).wrapping_sub(1i64)).wrapping_sub(i); crate::array_sort::sort_value(job.heap, o, _a8) }
                } else if (i == actual) {
                    copier_arg(&*(job), &*(m), 1i64)
                } else { crate::array_sort::sort_value(job.heap, o, i) }; crate::source_vm::set_element(job.heap, a, i, _a7) }) {
                    m.stop = true;
                    return;
                }
            }
            crate::array_mutators::micro_finish(job, m, a);
        }
        return;
    }
    let mut i: i64 = { let _a9 = m.base; crate::array_mutators::mutate_number(&*(job), _a9, 8i64) };
    let mut a: crate::value::Value = job.frames[(m.at) as usize].output;
    if (i >= len) {
        crate::array_mutators::micro_finish(job, m, a);
        return;
    }
    let mut v: crate::value::Value = crate::value::js_undefined();
    if (!(reversing) && (i == { let _a10 = m.base; crate::array_mutators::mutate_number(&*(job), _a10, 9i64) })) {
        v = copier_arg(&*(job), &*(m), 1i64);
    } else {
        v = { let _a11 = if reversing {
            ((len).wrapping_sub(1i64)).wrapping_sub(i)
        } else { i }; crate::array_mutators::micro_get(job, m, b, o, _a11) };
        if m.stop {
            return;
        }
    }
    if !(crate::source_vm::set_element(job.heap, a, i, v)) {
        m.stop = true;
        return;
    }
    { let _a12 = m.base; let _a13 = (i).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a12, 8i64, _a13) };
    crate::array_mutators::micro_unit_done(job, m);
}

pub fn copier_plain(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro, mut b: crate::realm::Builtin, len: i64) -> crate::value::Value {
    let mut length: f64 = ((len) as f64);
    let mut a: crate::value::Value = { let _a0 = job.frames[(m.at) as usize].input; crate::array_callbacks::array_species_create(job, b, _a0, length) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
    }
    return a;
}

pub fn of_unit(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayOf;
    let mut c: crate::value::Value = job.frames[(m.at) as usize].receiver;
    let mut count: i64 = job.frames[(m.at) as usize].index;
    let mut stage: i64 = { let _a0 = m.base; crate::array_mutators::mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let mut a: crate::value::Value = crate::value::js_undefined();
        if (crate::function_calls::is_constructor(&*(job.heap), c) && !((crate::value::is_object(c) && (((crate::value::id(c)) as i64) == crate::realm::array_constructor_row())))) {
            let mut length: [crate::value::Value; 1] = [crate::value::number(((count) as f64))];
            a = micro_construct(job, m, c, &(length)[..]);
            if m.stop {
                return;
            }
            crate::array_mutators::micro_unit_done(job, m);
        } else {
            a = copier_plain(job, m, b, count);
            if m.stop {
                return;
            }
        }
        { let _ix1 = (m.at) as usize; let _rhs2 = a; job.frames[_ix1].output = _rhs2; }
        { let _a3 = m.base; crate::array_mutators::mutate_put(job, _a3, 8i64, 0i64) };
        { let _a4 = m.base; crate::array_mutators::mutate_put(job, _a4, 7i64, 2i64) };
        return;
    }
    let mut a: crate::value::Value = job.frames[(m.at) as usize].output;
    let mut k: i64 = { let _a5 = m.base; crate::array_mutators::mutate_number(&*(job), _a5, 8i64) };
    if (stage == 2i64) {
        if (k >= count) {
            { let _a6 = m.base; crate::array_mutators::mutate_put(job, _a6, 7i64, 4i64) };
            return;
        }
        { let _a7 = job.operands[(((m.base).wrapping_add(13i64)).wrapping_add(k)) as usize]; crate::array_mutators::micro_create(job, m, a, k, _a7) };
        if m.stop {
            return;
        }
        { let _a8 = m.base; let _a9 = (k).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a8, 8i64, _a9) };
        crate::array_mutators::micro_unit_done(job, m);
        return;
    }
    crate::array_mutators::micro_set_length(job, m, b, a, count);
    if m.stop {
        return;
    }
    crate::array_mutators::micro_finish(job, m, a);
}

pub fn micro_construct(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro, mut f: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    let (mut replayed, mut memo) = crate::array_mutators::micro_replay(job, m);
    if replayed {
        return memo;
    }
    if !(crate::array_methods::push_operand(job, f)) {
        m.stop = true;
        return crate::value::js_undefined();
    }
    for &v in (args)[..].iter() {
        if !(crate::array_methods::push_operand(job, v)) {
            m.stop = true;
            return crate::value::js_undefined();
        }
    }
    crate::array_mutators::micro_wait(job, m);
    { let _a0 = ((args).len() as i64); let _a1 = crate::value::js_hole(); crate::source_vm::construct(job, _a0, _a1) };
    return crate::value::js_undefined();
}

pub fn from_unit(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayFrom;
    let mut c: crate::value::Value = job.frames[(m.at) as usize].receiver;
    let mut items: crate::value::Value = copier_arg(&*(job), &*(m), 0i64);
    let mut mapfn: crate::value::Value = copier_arg(&*(job), &*(m), 1i64);
    let mut this_arg: crate::value::Value = copier_arg(&*(job), &*(m), 2i64);
    let mut constructs: bool = (crate::function_calls::is_constructor(&*(job.heap), c) && !((crate::value::is_object(c) && (((crate::value::id(c)) as i64) == crate::realm::array_constructor_row()))));
    let mut stage: i64 = { let _a0 = m.base; crate::array_mutators::mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let mut source: crate::value::Value = crate::source_vm::form_value(job.heap, items);
        if (crate::value::tag(source) <= 1i64) {
            crate::realm::type_error(job, b"cannot convert to object" as &[u8]);
            m.stop = true;
            return;
        }
        let mut method: crate::value::Value = { let _a1 = crate::value::symbol_value(0i64); micro_get_key(job, m, b, source, _a1) };
        if m.stop {
            return;
        }
        if (crate::value::tag(method) <= 1i64) {
            let mut like: crate::value::Value = crate::realm::to_object(job, source);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                m.stop = true;
                return;
            }
            crate::array_mutators::micro_unit_done(job, m);
            { let _ix2 = (m.at) as usize; let _rhs3 = like; job.frames[_ix2].input = _rhs3; }
            { let _a4 = m.base; crate::array_mutators::mutate_put(job, _a4, 7i64, 16i64) };
            return;
        }
        if !(crate::function_calls::is_callable(&*(job.heap), method)) {
            crate::realm::type_error(job, b"value is not iterable" as &[u8]);
            m.stop = true;
            return;
        }
        let mut a: crate::value::Value = crate::value::js_undefined();
        if constructs {
            a = micro_construct(job, m, c, &[]);
            if m.stop {
                return;
            }
        }
        let mut record: crate::value::Value = micro_iterator(job, m, source, method);
        if m.stop {
            return;
        }
        if !(constructs) {
            a = copier_plain(job, m, b, 0i64);
            if m.stop {
                return;
            }
        }
        crate::array_mutators::micro_unit_done(job, m);
        { let _ix5 = (m.at) as usize; let _rhs6 = a; job.frames[_ix5].output = _rhs6; }
        { let _ix7 = (m.at) as usize; let _rhs8 = record; job.frames[_ix7].callee = _rhs8; }
        { let _a9 = m.base; crate::array_mutators::mutate_put(job, _a9, 8i64, 0i64) };
        { let _a10 = m.base; crate::array_mutators::mutate_put(job, _a10, 7i64, 13i64) };
        return;
    }
    let mut k: i64 = { let _a11 = m.base; crate::array_mutators::mutate_number(&*(job), _a11, 8i64) };
    if (stage == 16i64) {
        let mut like: crate::value::Value = job.frames[(m.at) as usize].input;
        let mut length: i64 = micro_length(job, m, b, like);
        if m.stop {
            return;
        }
        let mut a: crate::value::Value = crate::value::js_undefined();
        if constructs {
            let mut argument: [crate::value::Value; 1] = [crate::value::number(((length) as f64))];
            a = micro_construct(job, m, c, &(argument)[..]);
            if m.stop {
                return;
            }
        } else {
            a = copier_plain(job, m, b, length);
            if m.stop {
                return;
            }
        }
        crate::array_mutators::micro_unit_done(job, m);
        { let _ix12 = (m.at) as usize; let _rhs13 = a; job.frames[_ix12].output = _rhs13; }
        { let _ix14 = (m.at) as usize; let _rhs15 = length; job.frames[_ix14].argument_count = _rhs15; }
        { let _a16 = m.base; crate::array_mutators::mutate_put(job, _a16, 8i64, 0i64) };
        { let _a17 = m.base; crate::array_mutators::mutate_put(job, _a17, 7i64, 2i64) };
        return;
    }
    let mut a: crate::value::Value = job.frames[(m.at) as usize].output;
    if (stage == 2i64) {
        let mut like: crate::value::Value = job.frames[(m.at) as usize].input;
        let mut length: i64 = job.frames[(m.at) as usize].argument_count;
        if (k >= length) {
            { let _a18 = m.base; crate::array_mutators::mutate_put(job, _a18, 7i64, 4i64) };
            return;
        }
        let mut v: crate::value::Value = crate::array_mutators::micro_get(job, m, b, like, k);
        if m.stop {
            return;
        }
        if !(crate::value::is_undefined(mapfn)) {
            let mut pair: [crate::value::Value; 2] = [v, crate::value::number(((k) as f64))];
            v = crate::array_mutators::micro_call(job, m, mapfn, this_arg, &(pair)[..]);
            if m.stop {
                return;
            }
        }
        crate::array_mutators::micro_create(job, m, a, k, v);
        if m.stop {
            return;
        }
        { let _a19 = m.base; let _a20 = (k).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a19, 8i64, _a20) };
        crate::array_mutators::micro_unit_done(job, m);
        return;
    }
    if (stage == 4i64) {
        crate::array_mutators::micro_set_length(job, m, b, a, k);
        if m.stop {
            return;
        }
        crate::array_mutators::micro_finish(job, m, a);
        return;
    }
    let mut record: crate::value::Value = job.frames[(m.at) as usize].callee;
    if !(crate::value::is_object(record)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        m.stop = true;
        return;
    }
    let mut it: crate::value::Value = crate::object_statics::record_field(job, record, b"iterator" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return;
    }
    if (stage == 13i64) {
        let mut next: crate::value::Value = crate::object_statics::record_field(job, record, b"next" as &[u8]);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        if !(crate::function_calls::is_callable(&*(job.heap), next)) {
            crate::realm::type_error(job, b"iterator next is not a function" as &[u8]);
            m.stop = true;
            return;
        }
        let mut r: crate::value::Value = crate::array_mutators::micro_call(job, m, next, it, &[]);
        if m.stop {
            return;
        }
        if !(crate::value::is_object(r)) {
            crate::realm::type_error(job, b"iterator result is not an object" as &[u8]);
            m.stop = true;
            return;
        }
        let mut done: crate::value::Value = micro_get_named(job, m, b, r, b"done" as &[u8]);
        if m.stop {
            return;
        }
        if { let _a21 = crate::source_vm::form_value(job.heap, done); crate::source_vm::truthy(&*(job.heap), _a21) } {
            crate::array_mutators::micro_unit_done(job, m);
            { let _a22 = m.base; crate::array_mutators::mutate_put(job, _a22, 7i64, 4i64) };
            return;
        }
        let mut v: crate::value::Value = micro_get_named(job, m, b, r, b"value" as &[u8]);
        if m.stop {
            return;
        }
        crate::array_mutators::micro_unit_done(job, m);
        { let _ix23 = ((m.base).wrapping_add(12i64)) as usize; let _rhs24 = v; job.operands[_ix23] = _rhs24; }
        { let _a25 = m.base; crate::array_mutators::mutate_put(job, _a25, 7i64, 14i64) };
        return;
    }
    if (stage == 14i64) {
        copier_guard(job, &*(m), 3i64);
        let mut v: crate::value::Value = job.operands[((m.base).wrapping_add(12i64)) as usize];
        if !(crate::value::is_undefined(mapfn)) {
            let mut pair: [crate::value::Value; 2] = [v, crate::value::number(((k) as f64))];
            v = crate::array_mutators::micro_call(job, m, mapfn, this_arg, &(pair)[..]);
            if m.stop {
                return;
            }
        }
        crate::array_mutators::micro_create(job, m, a, k, v);
        if m.stop {
            return;
        }
        { let _a26 = m.at; crate::object_statics::close_unguard(job, _a26, 3i64) };
        crate::array_mutators::micro_unit_done(job, m);
        { let _ix27 = ((m.base).wrapping_add(12i64)) as usize; let _rhs28 = crate::value::js_undefined(); job.operands[_ix27] = _rhs28; }
        { let _a29 = m.base; let _a30 = (k).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a29, 8i64, _a30) };
        { let _a31 = m.base; crate::array_mutators::mutate_put(job, _a31, 7i64, 13i64) };
        return;
    }
    copier_guard(job, &*(m), 4i64);
    let mut method: crate::value::Value = micro_get_named(job, m, b, it, b"return" as &[u8]);
    if m.stop {
        return;
    }
    if ((crate::value::tag(method) > 1i64) && { let _a32 = crate::source_vm::form_value(job.heap, method); crate::function_calls::is_callable(&*(job.heap), _a32) }) {
        { let _a33 = crate::source_vm::form_value(job.heap, method); crate::array_mutators::micro_call(job, m, _a33, it, &[]) };
        if m.stop {
            return;
        }
    }
    { let _a34 = m.at; crate::object_statics::close_unguard(job, _a34, 4i64) };
    m.stop = true;
    { let _a35 = job.operands[((m.base).wrapping_add(12i64)) as usize]; let _a36 = job.frames[(m.at) as usize]; crate::source_vm::raise(job, _a35, _a36) };
}

pub fn micro_iterator(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro, mut v: crate::value::Value, mut method: crate::value::Value) -> crate::value::Value {
    let (mut replayed, mut memo) = crate::array_mutators::micro_replay(job, m);
    if replayed {
        return memo;
    }
    crate::array_mutators::micro_wait(job, m);
    crate::source_vm::get_iterator_from_method(job, v, method);
    return crate::value::js_undefined();
}

pub fn copier_guard(job: &mut crate::source_vm::Job<'_>, m: &crate::array_mutators::Micro, pc: i64) {
    let mut n: i64 = ((job.handlers).len() as i64);
    if ((((n > 0i64) && (job.handlers[((n).wrapping_sub(1i64)) as usize].frame == m.at)) && (job.handlers[((n).wrapping_sub(1i64)) as usize].pc == pc)) && (job.handlers[((n).wrapping_sub(1i64)) as usize].kind == crate::source_vm::HandlerKind::Catch)) {
        return;
    }
    { let _a0 = m.at; crate::object_statics::close_guard(job, _a0, pc) };
}

