// Emitted from crates/big-boy-pants-js/src/array_sort.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const mutate_stage__Sort: i64 = 11i64;
pub const mutate_stage__Write: i64 = 12i64;

#[inline(always)]
pub fn array_sorter(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::ArrayPrototypeSort) || (b == crate::realm::Builtin::ArrayPrototypeToSorted));
}

pub fn sort_unit(job: &mut crate::source_vm::Job<'_>, m: &mut crate::array_mutators::Micro, mut b: crate::realm::Builtin) {
    
    let mut copying: bool = (b == crate::realm::Builtin::ArrayPrototypeToSorted);
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut compare: crate::value::Value = if (job.frames[(m.at) as usize].index > 0i64) {
        job.operands[((m.base).wrapping_add(13i64)) as usize]
    } else { crate::value::js_undefined() };
    let mut stage: i64 = { let _a0 = m.base; crate::array_mutators::mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let mut work: crate::value::Value = { let _a1 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a1) };
        let mut aux: crate::value::Value = { let _a2 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a2) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        { let _ix3 = (m.at) as usize; let _rhs4 = work; job.frames[_ix3].callee = _rhs4; }
        { let _ix5 = (m.at) as usize; let _rhs6 = aux; job.frames[_ix5].receiver = _rhs6; }
        if copying {
            let mut length: f64 = ((len) as f64);
            let mut a: crate::value::Value = crate::array_callbacks::array_species_create(job, b, o, length);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                m.stop = true;
                return;
            }
            { let _ix7 = (m.at) as usize; let _rhs8 = a; job.frames[_ix7].output = _rhs8; }
        }
        { let _a9 = m.base; crate::array_mutators::mutate_put(job, _a9, 7i64, 5i64) };
        let mut fast: bool = crate::array_mutators::mutator_dense(job, o, len);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        if fast {
            let mut n: i64 = 0i64;
            for i in 0i64..(len) {
                let mut v: crate::value::Value = sort_value(job.heap, o, i);
                if !(crate::value::is_undefined(v)) {
                    if !(crate::source_vm::set_element(job.heap, work, n, v)) {
                        m.stop = true;
                        return;
                    }
                    n = (n).wrapping_add(1i64);
                }
            }
            { let _a10 = m.base; crate::array_mutators::mutate_put(job, _a10, 8i64, len) };
            { let _a11 = m.base; crate::array_mutators::mutate_put(job, _a11, 9i64, len) };
        }
        return;
    }
    let mut work: crate::value::Value = job.frames[(m.at) as usize].callee;
    let mut aux: crate::value::Value = job.frames[(m.at) as usize].receiver;
    if (((!(crate::value::is_object(work)) || !(crate::value::is_object(aux))) || ({ let _a12 = ((crate::value::id(work)) as i64); crate::source_vm::node(&*(job.heap), _a12) }.kind != 1i8)) || ({ let _a13 = ((crate::value::id(aux)) as i64); crate::source_vm::node(&*(job.heap), _a13) }.kind != 1i8)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        m.stop = true;
        return;
    }
    let mut n: i64 = (({ let _a14 = ((crate::value::id(work)) as i64); crate::source_vm::node(&*(job.heap), _a14) }.length) as i64);
    if (stage == 5i64) {
        let mut k: i64 = { let _a15 = m.base; crate::array_mutators::mutate_number(&*(job), _a15, 8i64) };
        if (k >= len) {
            { let _a16 = m.base; crate::array_mutators::mutate_put(job, _a16, 8i64, 0i64) };
            if (n < 2i64) {
                { let _a17 = m.base; crate::array_mutators::mutate_put(job, _a17, 7i64, 12i64) };
                return;
            }
            { let _a18 = m.base; crate::array_mutators::mutate_put(job, _a18, 10i64, 1i64) };
            { let _a19 = m.base; crate::array_mutators::mutate_put(job, _a19, 11i64, 0i64) };
            { let _ix20 = ((m.base).wrapping_add(12i64)) as usize; let _rhs21 = crate::value::number(1.0f64); job.operands[_ix20] = _rhs21; }
            { let _a22 = m.base; crate::array_mutators::mutate_put(job, _a22, 7i64, 11i64) };
            return;
        }
        let mut present: bool = true;
        if !(copying) {
            present = crate::array_mutators::micro_has(job, m, o, k);
            if m.stop {
                return;
            }
        }
        if present {
            let mut v: crate::value::Value = crate::array_mutators::micro_get(job, m, b, o, k);
            if m.stop {
                return;
            }
            if (!(crate::value::is_undefined(v)) && !(crate::source_vm::set_element(job.heap, work, n, v))) {
                m.stop = true;
                return;
            }
            { let _a23 = m.base; let _a24 = ({ let _a25 = m.base; crate::array_mutators::mutate_number(&*(job), _a25, 9i64) }).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a23, 9i64, _a24) };
        }
        { let _a26 = m.base; let _a27 = (k).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a26, 8i64, _a27) };
        crate::array_mutators::micro_unit_done(job, m);
        return;
    }
    if (stage == 11i64) {
        let mut width: i64 = { let _a28 = m.base; crate::array_mutators::mutate_number(&*(job), _a28, 10i64) };
        let mut lo: i64 = { let _a29 = m.base; crate::array_mutators::mutate_number(&*(job), _a29, 11i64) };
        let mut l: i64 = { let _a30 = m.base; crate::array_mutators::mutate_number(&*(job), _a30, 8i64) };
        let mut r: i64 = ((crate::value::num(job.operands[((m.base).wrapping_add(12i64)) as usize])) as i64);
        if ((((width < 1i64) || (lo < 0i64)) || (l < lo)) || (r < l)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            m.stop = true;
            return;
        }
        if (lo >= n) {
            { let _ix31 = (m.at) as usize; let _rhs32 = aux; job.frames[_ix31].callee = _rhs32; }
            { let _ix33 = (m.at) as usize; let _rhs34 = work; job.frames[_ix33].receiver = _rhs34; }
            { let _a35 = m.base; crate::array_mutators::mutate_put(job, _a35, 8i64, 0i64) };
            if ((width).wrapping_mul(2i64) >= n) {
                { let _a36 = m.base; crate::array_mutators::mutate_put(job, _a36, 7i64, 12i64) };
                return;
            }
            { let _a37 = m.base; let _a38 = (width).wrapping_mul(2i64); crate::array_mutators::mutate_put(job, _a37, 10i64, _a38) };
            { let _a39 = m.base; crate::array_mutators::mutate_put(job, _a39, 11i64, 0i64) };
            { let _ix40 = ((m.base).wrapping_add(12i64)) as usize; let _rhs41 = crate::value::number(((crate::gs_std_std::min__i64((width).wrapping_mul(2i64), n)) as f64)); job.operands[_ix40] = _rhs41; }
            return;
        }
        let mut mid: i64 = crate::gs_std_std::min__i64((lo).wrapping_add(width), n);
        let mut hi: i64 = crate::gs_std_std::min__i64((lo).wrapping_add((2i64).wrapping_mul(width)), n);
        if (((l > mid) || (r < mid)) || (r > hi)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            m.stop = true;
            return;
        }
        let mut out: i64 = ((l).wrapping_add(r)).wrapping_sub(mid);
        if ((l >= mid) || (r >= hi)) {
            if !(crate::source_vm::charge(job.heap, 1i64)) {
                m.stop = true;
                return;
            }
            if (l < mid) {
                if !({ let _a42 = sort_value(job.heap, work, l); crate::source_vm::set_element(job.heap, aux, out, _a42) }) {
                    m.stop = true;
                    return;
                }
                { let _a43 = m.base; let _a44 = (l).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a43, 8i64, _a44) };
            } else if (r < hi) {
                if !({ let _a45 = sort_value(job.heap, work, r); crate::source_vm::set_element(job.heap, aux, out, _a45) }) {
                    m.stop = true;
                    return;
                }
                { let _ix46 = ((m.base).wrapping_add(12i64)) as usize; let _rhs47 = crate::value::number((((r).wrapping_add(1i64)) as f64)); job.operands[_ix46] = _rhs47; }
            } else {
                { let _a48 = m.base; crate::array_mutators::mutate_put(job, _a48, 11i64, hi) };
                { let _a49 = m.base; crate::array_mutators::mutate_put(job, _a49, 8i64, hi) };
                { let _ix50 = ((m.base).wrapping_add(12i64)) as usize; let _rhs51 = crate::value::number(((crate::gs_std_std::min__i64((hi).wrapping_add(width), n)) as f64)); job.operands[_ix50] = _rhs51; }
                return;
            }
            m.stop = true;
            return;
        }
        let mut x: crate::value::Value = sort_value(job.heap, work, l);
        let mut y: crate::value::Value = sort_value(job.heap, work, r);
        let mut right: bool = false;
        if !(crate::value::is_undefined(compare)) {
            let mut pair: [crate::value::Value; 2] = [x, y];
            let mut v: crate::value::Value = { let _a52 = crate::value::js_undefined(); crate::array_mutators::micro_call(job, m, compare, _a52, &(pair)[..]) };
            if m.stop {
                return;
            }
            let mut c: f64 = crate::array_mutators::micro_to_number(job, m, b, v);
            if m.stop {
                return;
            }
            right = (c > 0.0f64);
        } else {
            let mut xs: crate::value::Value = crate::array_mutators::micro_string(job, m, b, x);
            if m.stop {
                return;
            }
            let mut ys: crate::value::Value = crate::array_mutators::micro_string(job, m, b, y);
            if m.stop {
                return;
            }
            let mut less: crate::value::Value = crate::source_vm::binary_value(job.heap, 74i64, ys, xs);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                m.stop = true;
                return;
            }
            right = crate::value::flag(less);
        }
        if !({ let _a53 = if right {
            y
        } else { x }; crate::source_vm::set_element(job.heap, aux, out, _a53) }) {
            m.stop = true;
            return;
        }
        if right {
            { let _ix54 = ((m.base).wrapping_add(12i64)) as usize; let _rhs55 = crate::value::number((((r).wrapping_add(1i64)) as f64)); job.operands[_ix54] = _rhs55; }
        } else {
            { let _a56 = m.base; let _a57 = (l).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a56, 8i64, _a57) };
        }
        crate::array_mutators::micro_unit_done(job, m);
        m.stop = true;
        return;
    }
    let mut j: i64 = { let _a58 = m.base; crate::array_mutators::mutate_number(&*(job), _a58, 8i64) };
    let mut present: i64 = { let _a59 = m.base; crate::array_mutators::mutate_number(&*(job), _a59, 9i64) };
    if ((n > present) || (present > len)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        m.stop = true;
        return;
    }
    if copying {
        let mut a: crate::value::Value = job.frames[(m.at) as usize].output;
        if (j >= len) {
            crate::array_mutators::micro_finish(job, m, a);
            return;
        }
        let mut end: i64 = crate::gs_std_std::min__i64((j).wrapping_add(sort_batch()), len);
        if !({ let _a60 = (end).wrapping_sub(j); crate::source_vm::charge(job.heap, _a60) }) {
            m.stop = true;
            return;
        }
        for i in (j)..(end) {
            if !({ let _a61 = if (i < n) {
                sort_value(job.heap, work, i)
            } else { crate::value::js_undefined() }; crate::source_vm::set_element(job.heap, a, i, _a61) }) {
                m.stop = true;
                return;
            }
        }
        { let _a62 = m.base; crate::array_mutators::mutate_put(job, _a62, 8i64, end) };
        m.stop = true;
        return;
    }
    if (((j == 0i64) && (present == len)) && ({ let _a63 = m.base; crate::array_mutators::mutate_number(&*(job), _a63, 0i64) } == 0i64)) {
        let mut fast: bool = crate::array_mutators::mutator_dense(job, o, len);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        if fast {
            for i in 0i64..(len) {
                if !({ let _a64 = if (i < n) {
                    sort_value(job.heap, work, i)
                } else { crate::value::js_undefined() }; crate::source_vm::set_element(job.heap, o, i, _a64) }) {
                    m.stop = true;
                    return;
                }
            }
            crate::array_mutators::micro_finish(job, m, o);
            return;
        }
    }
    if (j >= len) {
        crate::array_mutators::micro_finish(job, m, o);
        return;
    }
    if (j < n) {
        { let _a65 = sort_value(job.heap, work, j); crate::array_mutators::micro_set_index(job, m, b, o, j, _a65) };
    } else if (j < present) {
        { let _a66 = crate::value::js_undefined(); crate::array_mutators::micro_set_index(job, m, b, o, j, _a66) };
    } else {
        crate::array_mutators::micro_delete(job, m, b, o, j);
    }
    if m.stop {
        return;
    }
    { let _a67 = m.base; let _a68 = (j).wrapping_add(1i64); crate::array_mutators::mutate_put(job, _a67, 8i64, _a68) };
    crate::array_mutators::micro_unit_done(job, m);
}

#[inline(always)]
pub fn sort_value(heap: &mut crate::source_vm::Heap, mut a: crate::value::Value, i: i64) -> crate::value::Value {
    let (mut v, _) = crate::source_vm::own_element(heap, a, i);
    return v;
}

#[inline(always)]
pub const fn sort_batch() -> i64 {
    return 1024i64;
}

