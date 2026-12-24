// Emitted from crates/big-boy-pants-js/src/array_mutators.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Micro {
    pub at: i64,
    pub base: i64,
    pub done: i64,
    pub stop: bool,
}
unsafe impl bbp_rt::Pod for Micro {}
impl Default for Micro {
    fn default() -> Self {
        Self {
            at: 0i64,
            base: 0i64,
            done: 0i64,
            stop: false,
        }
    }
}

pub const mutate_pc__Length: i64 = 0i64;
pub const mutate_pc__Run: i64 = 1i64;
pub const mutate_pc__Await: i64 = 2i64;
pub const mutate_pc__Caught: i64 = 3i64;
pub const mutate_pc__Closed: i64 = 4i64;
pub const mutate_slot__Done: i64 = 0i64;
pub const mutate_slot__Memo: i64 = 1i64;
pub const mutate_slot__Stage: i64 = 7i64;
pub const mutate_slot__P: i64 = 8i64;
pub const mutate_slot__Q: i64 = 9i64;
pub const mutate_slot__R: i64 = 10i64;
pub const mutate_slot__S: i64 = 11i64;
pub const mutate_slot__Held: i64 = 12i64;
pub const mutate_slot__Args: i64 = 13i64;
pub const mutate_stage__Setup: i64 = 0i64;
pub const mutate_stage__Move: i64 = 1i64;
pub const mutate_stage__Items: i64 = 2i64;
pub const mutate_stage__Trim: i64 = 3i64;
pub const mutate_stage__Finish: i64 = 4i64;
pub const mutate_stage__Collect: i64 = 5i64;
pub const mutate_stage__ResultLength: i64 = 6i64;
pub const mutate_stage__MoveUp: i64 = 7i64;
pub const mutate_stage__Fill: i64 = 8i64;
pub const mutate_stage__Pairs: i64 = 9i64;
pub const mutate_stage__Copy: i64 = 10i64;

pub fn array_mutator(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::ArrayPrototypePop | crate::realm::Builtin::ArrayPrototypeShift | crate::realm::Builtin::ArrayPrototypeUnshift | crate::realm::Builtin::ArrayPrototypeSplice | crate::realm::Builtin::ArrayPrototypeReverse | crate::realm::Builtin::ArrayPrototypeFill | crate::realm::Builtin::ArrayPrototypeCopyWithin | crate::realm::Builtin::ArrayPrototypeToSpliced => true,
        crate::realm::Builtin::ArrayPrototypeSort | crate::realm::Builtin::ArrayPrototypeToSorted => true,
        _ => crate::array_copy::array_copier(b),
    };
}

#[inline(always)]
pub fn relative_index(n: f64, len: i64) -> i64 {
    return ((if (n < 0.0f64) {
        crate::gs_std_std::max__f64((((len) as f64) + n), 0.0f64)
    } else { crate::gs_std_std::min__f64(n, ((len) as f64)) }) as i64);
}

#[inline(always)]
pub const fn mutator_fast_limit() -> i64 {
    return 65536i64;
}

pub fn start_array_mutator(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    if ((crate::array_sort::array_sorter(b) && !(crate::value::is_undefined(crate::realm::arg(args, 0i64)))) && !({ let _a0 = crate::realm::arg(args, 0i64); crate::function_calls::is_callable(&*(job.heap), _a0) })) {
        crate::realm::type_error(job, b"the comparator must be a function or undefined" as &[u8]);
        return;
    }
    let mut o: crate::value::Value = crate::realm::to_object(job, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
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
    { let _pv2 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: o, output: crate::value::js_undefined(), index: ((copied).len() as i64), native: crate::source_vm::Native::ArrayMethod { which: b, }, }; (job.frames).push(_pv2) };
    crate::array_methods::get_named(job, b, o, b"length" as &[u8]);
}

pub fn array_mutator_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut base: i64 = frame.operand_base;
    if ((frame.index < 0i64) || (((job.operands).len() as i64) < ((base).wrapping_add(13i64)).wrapping_add(frame.index))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut done: i64 = mutate_number(&*(job), base, 0i64);
    let mut stage: i64 = mutate_number(&*(job), base, 7i64);
    if (((done < 0i64) || (done > mutate_memos())) || !(mutator_stage(b, stage))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    for i in (7i64)..(12i64) {
        if !(crate::value::is_number(job.operands[((base).wrapping_add(i)) as usize])) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
    }
    if (((((b == crate::realm::Builtin::ArrayPrototypeSplice) && (stage >= 5i64)) || ((b == crate::realm::Builtin::ArrayPrototypeToSpliced) && (stage == 10i64))) || ((b == crate::realm::Builtin::ArrayPrototypeToSorted) && (stage != 0i64))) && !(crate::value::is_object(frame.output))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    match frame.pc {
        0i64 => {
            let (mut len, mut done) = crate::array_methods::length_value(job, b);
            if !(done) {
                return;
            }
            { let _ix0 = (at) as usize; let _rhs1 = ((len) as i64); job.frames[_ix0].argument_count = _rhs1; }
            job.frames[(at) as usize].pc = 1i64;
        },
        2i64 => {
            let mut v: crate::value::Value = (job.operands).pop_checked();
            let mut completed: i64 = mutate_number(&*(job), base, 0i64);
            if ((completed < 0i64) || (completed >= mutate_memos())) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            { let _ix2 = (((base).wrapping_add(1i64)).wrapping_add(completed)) as usize; let _rhs3 = v; job.operands[_ix2] = _rhs3; }
            { let _a4 = (completed).wrapping_add(1i64); mutate_put(job, base, 0i64, _a4) };
            job.frames[(at) as usize].pc = 1i64;
        },
        3i64 => {
            crate::array_copy::copier_caught(job, at, b, false);
        },
        4i64 => {
            crate::array_copy::copier_caught(job, at, b, true);
        },
        5i64 => {
            if !(crate::array_copy::copier_species(b)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            job.frames[(at) as usize].pc = 1i64;
            if { let _a5 = (job.operands).pop_checked(); crate::array_callbacks::species_constructor(job, at, b, _a5) } {
                mutate_put(job, base, 7i64, 5i64);
            }
        },
        6i64 => {
            if !(crate::array_copy::copier_species(b)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            job.frames[(at) as usize].pc = 1i64;
            if { let _a6 = (job.operands).pop_checked(); crate::array_callbacks::species_value(job, at, b, _a6) } {
                mutate_put(job, base, 7i64, 5i64);
            }
        },
        7i64 => {
            if !(crate::array_copy::copier_species(b)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            { let _ix7 = (at) as usize; let _rhs8 = (job.operands).pop_checked(); job.frames[_ix7].output = _rhs8; }
            job.frames[(at) as usize].pc = 1i64;
            mutate_put(job, base, 7i64, 5i64);
        },
        1i64 => {
            let mut m: Micro = Micro { at: at, base: base, done: 0i64, stop: false, };
            while (!(m.stop) && (job.heap.fault == crate::source_vm::Fault::None)) {
                m.done = 0i64;
                match b {
                    crate::realm::Builtin::ArrayPrototypePop => {
                        pop_unit(job, &mut m);
                    },
                    crate::realm::Builtin::ArrayPrototypeShift => {
                        shift_unit(job, &mut m);
                    },
                    crate::realm::Builtin::ArrayPrototypeUnshift => {
                        unshift_unit(job, &mut m);
                    },
                    crate::realm::Builtin::ArrayPrototypeReverse => {
                        reverse_unit(job, &mut m);
                    },
                    crate::realm::Builtin::ArrayPrototypeFill => {
                        fill_unit(job, &mut m);
                    },
                    crate::realm::Builtin::ArrayPrototypeCopyWithin => {
                        copy_within_unit(job, &mut m);
                    },
                    crate::realm::Builtin::ArrayPrototypeSplice => {
                        splice_unit(job, &mut m);
                    },
                    crate::realm::Builtin::ArrayPrototypeToSpliced => {
                        to_spliced_unit(job, &mut m);
                    },
                    crate::realm::Builtin::ArrayPrototypeSort | crate::realm::Builtin::ArrayPrototypeToSorted => {
                        crate::array_sort::sort_unit(job, &mut m, b);
                    },
                    _ => {
                        crate::array_copy::copy_unit(job, &mut m, b);
                    },
                }
            }
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

#[inline(always)]
pub fn mutate_number(job: &crate::source_vm::Job<'_>, base: i64, slot: i64) -> i64 {
    return ((crate::value::num(job.operands[((base).wrapping_add(slot)) as usize])) as i64);
}

#[inline(always)]
pub const fn mutate_memos() -> i64 {
    return 6i64;
}

pub fn mutator_stage(mut b: crate::realm::Builtin, stage: i64) -> bool {
    return match b {
        crate::realm::Builtin::ArrayPrototypePop => (stage == 0i64),
        crate::realm::Builtin::ArrayPrototypeShift => (((stage == 0i64) || (stage == 1i64)) || (stage == 3i64)),
        crate::realm::Builtin::ArrayPrototypeUnshift => ((((stage == 0i64) || (stage == 1i64)) || (stage == 2i64)) || (stage == 4i64)),
        crate::realm::Builtin::ArrayPrototypeReverse => ((stage == 0i64) || (stage == 9i64)),
        crate::realm::Builtin::ArrayPrototypeFill => ((stage == 0i64) || (stage == 8i64)),
        crate::realm::Builtin::ArrayPrototypeCopyWithin => ((stage == 0i64) || (stage == 1i64)),
        crate::realm::Builtin::ArrayPrototypeSplice => ((stage >= 0i64) && (stage <= 7i64)),
        crate::realm::Builtin::ArrayPrototypeToSpliced => ((stage == 0i64) || (stage == 10i64)),
        crate::realm::Builtin::ArrayPrototypeSort | crate::realm::Builtin::ArrayPrototypeToSorted => ((((stage == 0i64) || (stage == 5i64)) || (stage == 11i64)) || (stage == 12i64)),
        crate::realm::Builtin::ArrayPrototypeSlice => (((stage == 0i64) || (stage == 5i64)) || (stage == 4i64)),
        crate::realm::Builtin::ArrayPrototypeConcat => ((((stage == 0i64) || (stage == 5i64)) || (stage == 2i64)) || (stage == 4i64)),
        crate::realm::Builtin::ArrayPrototypeFlat => ((stage == 0i64) || (stage == 5i64)),
        crate::realm::Builtin::ArrayPrototypeToReversed | crate::realm::Builtin::ArrayPrototypeWith => ((stage == 0i64) || (stage == 10i64)),
        crate::realm::Builtin::ArrayOf => (((stage == 0i64) || (stage == 2i64)) || (stage == 4i64)),
        crate::realm::Builtin::ArrayFrom => ((((stage == 0i64) || (stage == 2i64)) || (stage == 4i64)) || ((stage >= 13i64) && (stage <= 16i64))),
        _ => false,
    };
}

#[inline(always)]
pub fn mutate_put(job: &mut crate::source_vm::Job<'_>, base: i64, slot: i64, n: i64) {
    { let _ix0 = ((base).wrapping_add(slot)) as usize; let _rhs1 = crate::value::number(((n) as f64)); job.operands[_ix0] = _rhs1; }
}

pub fn pop_unit(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypePop;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    if (len == 0i64) {
        micro_set_length(job, m, b, o, 0i64);
        if m.stop {
            return;
        }
        { let _a0 = crate::value::js_undefined(); micro_finish(job, m, _a0) };
        return;
    }
    if (({ let _a1 = m.base; mutate_number(&*(job), _a1, 0i64) } == 0i64) && mutator_writable(job, o, len)) {
        let (mut v, mut found) = { let _a2 = (len).wrapping_sub(1i64); crate::source_vm::own_element(job.heap, o, _a2) };
        if found {
            if { let _a3 = crate::value::number((((len).wrapping_sub(1i64)) as f64)); crate::source_vm::array_length(job.heap, o, _a3) } {
                micro_finish(job, m, v);
            }
            m.stop = true;
            return;
        }
    }
    let mut v: crate::value::Value = { let _a4 = (len).wrapping_sub(1i64); micro_get(job, m, b, o, _a4) };
    if m.stop {
        return;
    }
    { let _a5 = (len).wrapping_sub(1i64); micro_delete(job, m, b, o, _a5) };
    if m.stop {
        return;
    }
    { let _a6 = (len).wrapping_sub(1i64); micro_set_length(job, m, b, o, _a6) };
    if m.stop {
        return;
    }
    micro_finish(job, m, v);
}

pub fn micro_set_length(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut b: crate::realm::Builtin, mut o: crate::value::Value, n: i64) {
    let mut key: crate::value::Value = crate::source_vm::key_named(job.heap, b"length" as &[u8]);
    { let _a0 = crate::value::number(((n) as f64)); micro_set(job, m, b, o, key, _a0) };
}

pub fn micro_set(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut b: crate::realm::Builtin, mut o: crate::value::Value, mut key: crate::value::Value, mut v: crate::value::Value) {
    
    let (mut replayed, _) = micro_replay(job, m);
    if replayed {
        return;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return;
    }
    { let _ix0 = (m.at) as usize; let _rhs1 = 2i64; job.frames[_ix0].pc = _rhs1; }
    if crate::array_methods::set_or_throw(job, b, o, key, v) {
        m.stop = true;
        return;
    }
    { let _ix2 = (m.at) as usize; let _rhs3 = 1i64; job.frames[_ix2].pc = _rhs3; }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return;
    }
    { let _a4 = crate::value::js_undefined(); micro_record(job, m, _a4, true) };
}

pub fn micro_replay(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) -> (bool, crate::value::Value) {
    if (m.done < { let _a0 = m.base; mutate_number(&*(job), _a0, 0i64) }) {
        let mut v: crate::value::Value = job.operands[(((m.base).wrapping_add(1i64)).wrapping_add(m.done)) as usize];
        m.done = (m.done).wrapping_add(1i64);
        return (true, v);
    }
    return (false, crate::value::js_undefined());
}

pub fn micro_record(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut v: crate::value::Value, yields: bool) {
    let mut completed: i64 = { let _a0 = m.base; mutate_number(&*(job), _a0, 0i64) };
    if (completed >= mutate_memos()) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        m.stop = true;
        return;
    }
    { let _ix1 = (((m.base).wrapping_add(1i64)).wrapping_add(completed)) as usize; let _rhs2 = v; job.operands[_ix1] = _rhs2; }
    { let _a3 = m.base; let _a4 = (completed).wrapping_add(1i64); mutate_put(job, _a3, 0i64, _a4) };
    if yields {
        m.stop = true;
    } else {
        m.done = (m.done).wrapping_add(1i64);
    }
}

pub fn micro_finish(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut result: crate::value::Value) {
    { let _a0 = job.frames[(m.at) as usize]; crate::source_vm::finish_native(job, _a0, result) };
    m.stop = true;
}

#[inline(always)]
pub fn mutator_writable(job: &mut crate::source_vm::Job<'_>, mut o: crate::value::Value, len: i64) -> bool {
    return (((((len <= mutator_fast_limit()) && crate::source_vm::dense(job, o)) && { let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::writable(&*(job), _a0) }) && !(crate::source_vm::initialized({ let _a1 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a1) }))) && ((({ let _a2 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.length) as i64) == len));
}

pub fn micro_get(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut b: crate::realm::Builtin, mut o: crate::value::Value, k: i64) -> crate::value::Value {
    
    let (mut replayed, mut memo) = micro_replay(job, m);
    if replayed {
        return memo;
    }
    let mut key: crate::value::Value = crate::source_vm::index_key(job.heap, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return crate::value::js_undefined();
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, o, key);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return crate::value::js_undefined();
    }
    if crate::value::is_object(getter) {
        micro_wait(job, m);
        crate::array_callbacks::run_getter(job, b, getter, o);
        return crate::value::js_undefined();
    }
    micro_record(job, m, v, true);
    return v;
}

#[inline(always)]
pub fn micro_wait(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) {
    { let _ix0 = (m.at) as usize; let _rhs1 = 2i64; job.frames[_ix0].pc = _rhs1; }
    m.stop = true;
}

pub fn micro_delete(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut b: crate::realm::Builtin, mut o: crate::value::Value, k: i64) {
    
    let (mut replayed, _) = micro_replay(job, m);
    if replayed {
        return;
    }
    let mut key: crate::value::Value = crate::source_vm::index_key(job.heap, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return;
    }
    if (!({ let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::writable(&*(job), _a0) }) && !({ let _a1 = ((crate::value::id(o)) as i64); crate::regexp_object::shared_regexp(&*(job.heap), _a1) })) {
        crate::source_vm::image_write(job, key, b"" as &[u8]);
        m.stop = true;
        return;
    }
    let mut ok: bool = crate::source_vm::delete_property(job.heap, o, key);
    if crate::proxy::proxy_pending(&*(job.heap), 6i64) {
        micro_wait(job, m);
        { let _a2 = crate::value::js_undefined(); let _a3 = crate::value::js_undefined(); crate::proxy::proxy_take(job, 6i64, _a2, _a3, true) };
        return;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return;
    }
    if !(ok) {
        { let _a4 = crate::source_vm::Fault::TypeError; crate::source_vm::named_error(job, _a4, b"cannot delete property '" as &[u8], key, b"'" as &[u8]) };
        m.stop = true;
        return;
    }
    { let _a5 = crate::value::js_undefined(); micro_record(job, m, _a5, true) };
}

pub fn shift_unit(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeShift;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut stage: i64 = { let _a0 = m.base; mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        if (len == 0i64) {
            micro_set_length(job, m, b, o, 0i64);
            if m.stop {
                return;
            }
            { let _a1 = crate::value::js_undefined(); micro_finish(job, m, _a1) };
            return;
        }
        if ({ let _a2 = m.base; mutate_number(&*(job), _a2, 0i64) } == 0i64) {
            let mut fast: bool = mutator_dense(job, o, len);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                m.stop = true;
                return;
            }
            if fast {
                let row: crate::source_vm::Node = *({ let _a3 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a3) });
                let mut first: crate::value::Value = crate::source_vm::array_slot(&*(job.heap), &row, 0i64);
                if (len > 1i64) {
                    { let _a4 = ((crate::value::id(o)) as i64); crate::source_vm::note_completed_write(job.heap, _a4) };
                }
                for i in (1i64)..(len) {
                    { let _a5 = ((crate::value::id(o)) as i64); let _a6 = (i).wrapping_sub(1i64); let _a7 = crate::source_vm::array_slot(&*(job.heap), &row, i); crate::source_vm::write_array_slot(job.heap, _a5, _a6, _a7) };
                }
                if { let _a8 = crate::value::number((((len).wrapping_sub(1i64)) as f64)); crate::source_vm::array_length(job.heap, o, _a8) } {
                    micro_finish(job, m, first);
                }
                m.stop = true;
                return;
            }
        }
        let mut first: crate::value::Value = micro_get(job, m, b, o, 0i64);
        if m.stop {
            return;
        }
        { let _ix9 = ((m.base).wrapping_add(12i64)) as usize; let _rhs10 = first; job.operands[_ix9] = _rhs10; }
        { let _a11 = m.base; mutate_put(job, _a11, 8i64, 1i64) };
        { let _a12 = m.base; mutate_put(job, _a12, 7i64, 1i64) };
        micro_unit_done(job, m);
        return;
    }
    if (stage == 1i64) {
        let mut k: i64 = { let _a13 = m.base; mutate_number(&*(job), _a13, 8i64) };
        if (k >= len) {
            { let _a14 = m.base; mutate_put(job, _a14, 7i64, 3i64) };
            return;
        }
        { let _a15 = (k).wrapping_sub(1i64); micro_move(job, m, b, o, k, _a15) };
        if m.stop {
            return;
        }
        { let _a16 = m.base; let _a17 = (k).wrapping_add(1i64); mutate_put(job, _a16, 8i64, _a17) };
        micro_unit_done(job, m);
        return;
    }
    { let _a18 = (len).wrapping_sub(1i64); micro_delete(job, m, b, o, _a18) };
    if m.stop {
        return;
    }
    { let _a19 = (len).wrapping_sub(1i64); micro_set_length(job, m, b, o, _a19) };
    if m.stop {
        return;
    }
    { let _a20 = job.operands[((m.base).wrapping_add(12i64)) as usize]; micro_finish(job, m, _a20) };
}

pub fn mutator_dense(job: &mut crate::source_vm::Job<'_>, mut o: crate::value::Value, len: i64) -> bool {
    
    if ((((((len > mutator_fast_limit()) || !(crate::source_vm::dense(job, o))) || !({ let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::writable(&*(job), _a0) })) || crate::source_vm::initialized({ let _a1 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a1) })) || ((({ let _a2 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.length) as i64) != len)) || ((({ let _a3 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.count) as i64) < len)) {
        return false;
    }
    if !(crate::source_vm::charge(job.heap, len)) {
        return false;
    }
    let row: crate::source_vm::Node = *({ let _a4 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a4) });
    for i in 0i64..(len) {
        if crate::value::is_hole(crate::source_vm::array_slot(&*(job.heap), &row, i)) {
            return false;
        }
    }
    return true;
}

#[inline(always)]
pub fn micro_unit_done(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) {
    { let _a0 = m.base; mutate_put(job, _a0, 0i64, 0i64) };
    m.done = 0i64;
}

pub fn micro_move(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut b: crate::realm::Builtin, mut o: crate::value::Value, from: i64, to: i64) {
    let mut present: bool = micro_has(job, m, o, from);
    if m.stop {
        return;
    }
    if present {
        let mut v: crate::value::Value = micro_get(job, m, b, o, from);
        if m.stop {
            return;
        }
        micro_set_index(job, m, b, o, to, v);
    } else {
        micro_delete(job, m, b, o, to);
    }
}

pub fn micro_has(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut o: crate::value::Value, k: i64) -> bool {
    
    let (mut replayed, mut memo) = micro_replay(job, m);
    if replayed {
        return crate::source_vm::truthy(&*(job.heap), memo);
    }
    if (({ let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 1i8) && !(crate::source_vm::initialized({ let _a1 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a1) }))) {
        let (_, mut found) = crate::source_vm::own_element(job.heap, o, k);
        if found {
            { let _a2 = crate::value::boolean(true); micro_record(job, m, _a2, true) };
            return true;
        }
    }
    let mut key: crate::value::Value = crate::source_vm::index_key(job.heap, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return false;
    }
    let mut has: bool = crate::source_vm::has_property(job.heap, o, key);
    if crate::proxy::proxy_pending(&*(job.heap), 5i64) {
        micro_wait(job, m);
        { let _a3 = crate::value::js_undefined(); let _a4 = crate::value::js_undefined(); crate::proxy::proxy_take(job, 5i64, _a3, _a4, false) };
        return false;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return false;
    }
    { let _a5 = crate::value::boolean(has); micro_record(job, m, _a5, true) };
    return has;
}

pub fn micro_set_index(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut b: crate::realm::Builtin, mut o: crate::value::Value, k: i64, mut v: crate::value::Value) {
    let mut key: crate::value::Value = crate::source_vm::index_key(job.heap, k);
    micro_set(job, m, b, o, key, v);
}

pub fn unshift_unit(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeUnshift;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut count: i64 = job.frames[(m.at) as usize].index;
    let mut stage: i64 = { let _a0 = m.base; mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        if ((count > 0i64) && (((count) as f64) > (crate::array_methods::max_safe_integer() - ((len) as f64)))) {
            crate::realm::type_error(job, b"array-like length exceeds 2^53 - 1" as &[u8]);
            m.stop = true;
            return;
        }
        if (count == 0i64) {
            { let _a1 = m.base; mutate_put(job, _a1, 7i64, 4i64) };
            return;
        }
        let mut fast: bool = (mutator_grows(&*(job)) && mutator_dense(job, o, len));
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        if fast {
            let mut i: i64 = (len).wrapping_sub(1i64);
            while (i >= 0i64) {
                let (mut v, _) = crate::source_vm::own_element(job.heap, o, i);
                if !({ let _a2 = (i).wrapping_add(count); crate::source_vm::set_element(job.heap, o, _a2, v) }) {
                    m.stop = true;
                    return;
                }
                i = (i).wrapping_sub(1i64);
            }
            for j in 0i64..(count) {
                if !({ let _a3 = job.operands[(((m.base).wrapping_add(13i64)).wrapping_add(j)) as usize]; crate::source_vm::set_element(job.heap, o, j, _a3) }) {
                    m.stop = true;
                    return;
                }
            }
            { let _a4 = crate::value::number((((len).wrapping_add(count)) as f64)); micro_finish(job, m, _a4) };
            return;
        }
        { let _a5 = m.base; mutate_put(job, _a5, 8i64, len) };
        { let _a6 = m.base; mutate_put(job, _a6, 7i64, 1i64) };
        return;
    }
    if (stage == 1i64) {
        let mut k: i64 = { let _a7 = m.base; mutate_number(&*(job), _a7, 8i64) };
        if (k <= 0i64) {
            { let _a8 = m.base; mutate_put(job, _a8, 8i64, 0i64) };
            { let _a9 = m.base; mutate_put(job, _a9, 7i64, 2i64) };
            return;
        }
        { let _a10 = (k).wrapping_sub(1i64); let _a11 = ((k).wrapping_add(count)).wrapping_sub(1i64); micro_move(job, m, b, o, _a10, _a11) };
        if m.stop {
            return;
        }
        { let _a12 = m.base; let _a13 = (k).wrapping_sub(1i64); mutate_put(job, _a12, 8i64, _a13) };
        micro_unit_done(job, m);
        return;
    }
    if (stage == 2i64) {
        let mut j: i64 = { let _a14 = m.base; mutate_number(&*(job), _a14, 8i64) };
        if (j >= count) {
            { let _a15 = m.base; mutate_put(job, _a15, 7i64, 4i64) };
            return;
        }
        { let _a16 = job.operands[(((m.base).wrapping_add(13i64)).wrapping_add(j)) as usize]; micro_set_index(job, m, b, o, j, _a16) };
        if m.stop {
            return;
        }
        { let _a17 = m.base; let _a18 = (j).wrapping_add(1i64); mutate_put(job, _a17, 8i64, _a18) };
        micro_unit_done(job, m);
        return;
    }
    { let _a19 = (len).wrapping_add(count); micro_set_length(job, m, b, o, _a19) };
    if m.stop {
        return;
    }
    { let _a20 = crate::value::number((((len).wrapping_add(count)) as f64)); micro_finish(job, m, _a20) };
}

#[inline(always)]
pub fn mutator_grows(job: &crate::source_vm::Job<'_>) -> bool {
    return (!({ let _a0 = crate::realm::array_prototype_row(); crate::source_vm::writable(job, _a0) }) && !({ let _a1 = crate::realm::object_prototype_row(); crate::source_vm::writable(job, _a1) }));
}

pub fn reverse_unit(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeReverse;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut stage: i64 = { let _a0 = m.base; mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let mut fast: bool = mutator_dense(job, o, len);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        if fast {
            let row: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a1) });
            for i in 0i64..((len / 2i64)) {
                let mut low: crate::value::Value = crate::source_vm::array_slot(&*(job.heap), &row, i);
                { let _a2 = ((crate::value::id(o)) as i64); let _a3 = { let _a4 = ((len).wrapping_sub(1i64)).wrapping_sub(i); crate::source_vm::array_slot(&*(job.heap), &row, _a4) }; crate::source_vm::write_array_slot(job.heap, _a2, i, _a3) };
                { let _a5 = ((crate::value::id(o)) as i64); let _a6 = ((len).wrapping_sub(1i64)).wrapping_sub(i); crate::source_vm::write_array_slot(job.heap, _a5, _a6, low) };
            }
            if (len > 1i64) {
                { let _a7 = ((crate::value::id(o)) as i64); crate::source_vm::note_proto_write(job.heap, _a7) };
            }
            micro_finish(job, m, o);
            return;
        }
        { let _a8 = m.base; mutate_put(job, _a8, 7i64, 9i64) };
        return;
    }
    let mut lower: i64 = { let _a9 = m.base; mutate_number(&*(job), _a9, 8i64) };
    if (lower >= (len / 2i64)) {
        micro_finish(job, m, o);
        return;
    }
    let mut upper: i64 = ((len).wrapping_sub(lower)).wrapping_sub(1i64);
    let mut lower_exists: bool = micro_has(job, m, o, lower);
    if m.stop {
        return;
    }
    let mut lower_value: crate::value::Value = crate::value::js_undefined();
    if lower_exists {
        lower_value = micro_get(job, m, b, o, lower);
        if m.stop {
            return;
        }
    }
    let mut upper_exists: bool = micro_has(job, m, o, upper);
    if m.stop {
        return;
    }
    let mut upper_value: crate::value::Value = crate::value::js_undefined();
    if upper_exists {
        upper_value = micro_get(job, m, b, o, upper);
        if m.stop {
            return;
        }
    }
    if (lower_exists && upper_exists) {
        micro_set_index(job, m, b, o, lower, upper_value);
        if m.stop {
            return;
        }
        micro_set_index(job, m, b, o, upper, lower_value);
    } else if upper_exists {
        micro_set_index(job, m, b, o, lower, upper_value);
        if m.stop {
            return;
        }
        micro_delete(job, m, b, o, upper);
    } else if lower_exists {
        micro_delete(job, m, b, o, lower);
        if m.stop {
            return;
        }
        micro_set_index(job, m, b, o, upper, lower_value);
    }
    if m.stop {
        return;
    }
    { let _a10 = m.base; let _a11 = (lower).wrapping_add(1i64); mutate_put(job, _a10, 8i64, _a11) };
    micro_unit_done(job, m);
}

pub fn fill_unit(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeFill;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut count: i64 = job.frames[(m.at) as usize].index;
    let mut value: crate::value::Value = if (count > 0i64) {
        job.operands[((m.base).wrapping_add(13i64)) as usize]
    } else { crate::value::js_undefined() };
    let mut stage: i64 = { let _a0 = m.base; mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let mut from: f64 = { let _a1 = if (count > 1i64) {
            job.operands[(((m.base).wrapping_add(13i64)).wrapping_add(1i64)) as usize]
        } else { crate::value::js_undefined() }; micro_number(job, m, b, _a1) };
        if m.stop {
            return;
        }
        let mut end: crate::value::Value = if (count > 2i64) {
            job.operands[(((m.base).wrapping_add(13i64)).wrapping_add(2i64)) as usize]
        } else { crate::value::js_undefined() };
        let mut to: f64 = ((len) as f64);
        if !(crate::value::is_undefined(end)) {
            to = micro_number(job, m, b, end);
            if m.stop {
                return;
            }
        }
        let mut k: i64 = relative_index(from, len);
        let mut last: i64 = relative_index(to, len);
        micro_unit_done(job, m);
        let mut fast: bool = if mutator_grows(&*(job)) {
            mutator_writable(job, o, len)
        } else { mutator_dense(job, o, len) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        if fast {
            for i in (k)..(last) {
                if !(crate::source_vm::set_element(job.heap, o, i, value)) {
                    m.stop = true;
                    return;
                }
            }
            micro_finish(job, m, o);
            return;
        }
        { let _a2 = m.base; mutate_put(job, _a2, 8i64, k) };
        { let _a3 = m.base; mutate_put(job, _a3, 9i64, last) };
        { let _a4 = m.base; mutate_put(job, _a4, 7i64, 8i64) };
        return;
    }
    let mut k: i64 = { let _a5 = m.base; mutate_number(&*(job), _a5, 8i64) };
    if (k >= { let _a6 = m.base; mutate_number(&*(job), _a6, 9i64) }) {
        micro_finish(job, m, o);
        return;
    }
    micro_set_index(job, m, b, o, k, value);
    if m.stop {
        return;
    }
    { let _a7 = m.base; let _a8 = (k).wrapping_add(1i64); mutate_put(job, _a7, 8i64, _a8) };
    micro_unit_done(job, m);
}

pub fn micro_number(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut b: crate::realm::Builtin, mut v: crate::value::Value) -> f64 {
    return crate::coerce::to_integer_or_infinity(micro_to_number(job, m, b, v));
}

pub fn micro_to_number(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut b: crate::realm::Builtin, mut v: crate::value::Value) -> f64 {
    
    let (mut replayed, mut memo) = micro_replay(job, m);
    if replayed {
        let mut n: f64 = crate::realm::primitive_number(job, b, memo);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return 0.0f64;
        }
        return n;
    }
    let mut f: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    if crate::value::is_object(f) {
        if !(crate::source_vm::convertible(&*(job.heap), f)) {
            crate::realm::unsupported_step(job, b, b"ToNumber of a light-cljs runtime value" as &[u8]);
            m.stop = true;
            return 0.0f64;
        }
        if crate::array_methods::push_operand(job, f) {
            micro_wait(job, m);
            { let _a0 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a0, true, 1i64, 1i64) };
        } else {
            m.stop = true;
        }
        return 0.0f64;
    }
    let mut n: f64 = crate::realm::primitive_number(job, b, f);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return 0.0f64;
    }
    { let _a1 = crate::value::number(n); micro_record(job, m, _a1, false) };
    return n;
}

pub fn copy_within_unit(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeCopyWithin;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut count: i64 = job.frames[(m.at) as usize].index;
    let mut stage: i64 = { let _a0 = m.base; mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let mut target: f64 = { let _a1 = if (count > 0i64) {
            job.operands[((m.base).wrapping_add(13i64)) as usize]
        } else { crate::value::js_undefined() }; micro_number(job, m, b, _a1) };
        if m.stop {
            return;
        }
        let mut start: f64 = { let _a2 = if (count > 1i64) {
            job.operands[(((m.base).wrapping_add(13i64)).wrapping_add(1i64)) as usize]
        } else { crate::value::js_undefined() }; micro_number(job, m, b, _a2) };
        if m.stop {
            return;
        }
        let mut end: crate::value::Value = if (count > 2i64) {
            job.operands[(((m.base).wrapping_add(13i64)).wrapping_add(2i64)) as usize]
        } else { crate::value::js_undefined() };
        let mut limit: f64 = ((len) as f64);
        if !(crate::value::is_undefined(end)) {
            limit = micro_number(job, m, b, end);
            if m.stop {
                return;
            }
        }
        let mut to: i64 = relative_index(target, len);
        let mut from: i64 = relative_index(start, len);
        let mut last: i64 = relative_index(limit, len);
        let mut n: i64 = crate::gs_std_std::min__i64((last).wrapping_sub(from), (len).wrapping_sub(to));
        micro_unit_done(job, m);
        if (n <= 0i64) {
            micro_finish(job, m, o);
            return;
        }
        let mut fast: bool = mutator_dense(job, o, len);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        if fast {
            let row: crate::source_vm::Node = *({ let _a3 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a3) });
            let mut moved: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
            for i in 0i64..(n) {
                { let _pv4 = { let _a5 = (from).wrapping_add(i); crate::source_vm::array_slot(&*(job.heap), &row, _a5) }; (moved).push(_pv4) };
            }
            for i in 0i64..(n) {
                { let _a6 = ((crate::value::id(o)) as i64); let _a7 = (to).wrapping_add(i); let _a8 = bbp_rt::idx_nobc(&(moved)[..], (i) as usize); crate::source_vm::write_array_slot(job.heap, _a6, _a7, _a8) };
            }
            { let _a9 = ((crate::value::id(o)) as i64); crate::source_vm::note_proto_write(job.heap, _a9) };
            micro_finish(job, m, o);
            return;
        }
        let mut direction: i64 = 1i64;
        if ((from < to) && (to < (from).wrapping_add(n))) {
            direction = -1i64;
            from = (from).wrapping_add((n).wrapping_sub(1i64));
            to = (to).wrapping_add((n).wrapping_sub(1i64));
        }
        { let _a10 = m.base; mutate_put(job, _a10, 8i64, from) };
        { let _a11 = m.base; mutate_put(job, _a11, 9i64, to) };
        { let _a12 = m.base; mutate_put(job, _a12, 10i64, direction) };
        { let _a13 = m.base; mutate_put(job, _a13, 11i64, n) };
        { let _a14 = m.base; mutate_put(job, _a14, 7i64, 1i64) };
        return;
    }
    let mut left: i64 = { let _a15 = m.base; mutate_number(&*(job), _a15, 11i64) };
    if (left <= 0i64) {
        micro_finish(job, m, o);
        return;
    }
    let mut from: i64 = { let _a16 = m.base; mutate_number(&*(job), _a16, 8i64) };
    let mut to: i64 = { let _a17 = m.base; mutate_number(&*(job), _a17, 9i64) };
    let mut direction: i64 = { let _a18 = m.base; mutate_number(&*(job), _a18, 10i64) };
    micro_move(job, m, b, o, from, to);
    if m.stop {
        return;
    }
    { let _a19 = m.base; let _a20 = (from).wrapping_add(direction); mutate_put(job, _a19, 8i64, _a20) };
    { let _a21 = m.base; let _a22 = (to).wrapping_add(direction); mutate_put(job, _a21, 9i64, _a22) };
    { let _a23 = m.base; let _a24 = (left).wrapping_sub(1i64); mutate_put(job, _a23, 11i64, _a24) };
    micro_unit_done(job, m);
}

pub fn splice_unit(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeSplice;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut count: i64 = job.frames[(m.at) as usize].index;
    let mut stage: i64 = { let _a0 = m.base; mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let (mut ok, mut start, mut removed) = splice_range(job, m, b);
        if !(ok) {
            return;
        }
        let mut items: i64 = crate::gs_std_std::max__i64((count).wrapping_sub(2i64), 0i64);
        if ((((items).wrapping_sub(removed)) as f64) > (crate::array_methods::max_safe_integer() - ((len) as f64))) {
            crate::realm::type_error(job, b"array-like length exceeds 2^53 - 1" as &[u8]);
            m.stop = true;
            return;
        }
        micro_unit_done(job, m);
        { let _a1 = m.base; mutate_put(job, _a1, 8i64, start) };
        { let _a2 = m.base; mutate_put(job, _a2, 9i64, removed) };
        { let _a3 = m.base; mutate_put(job, _a3, 11i64, items) };
        { let _a4 = m.base; mutate_put(job, _a4, 10i64, 0i64) };
        if { let _a5 = m.at; crate::array_callbacks::species_begin(job, _a5, b) } {
            { let _a6 = m.base; mutate_put(job, _a6, 7i64, 5i64) };
        } else {
            m.stop = true;
        }
        return;
    }
    let mut start: i64 = { let _a7 = m.base; mutate_number(&*(job), _a7, 8i64) };
    let mut removed: i64 = { let _a8 = m.base; mutate_number(&*(job), _a8, 9i64) };
    let mut items: i64 = { let _a9 = m.base; mutate_number(&*(job), _a9, 11i64) };
    let mut k: i64 = { let _a10 = m.base; mutate_number(&*(job), _a10, 10i64) };
    let mut a: crate::value::Value = job.frames[(m.at) as usize].output;
    if (stage == 5i64) {
        if (((((k == 0i64) && ({ let _a11 = m.base; mutate_number(&*(job), _a11, 0i64) } == 0i64)) && ((items <= removed) || mutator_grows(&*(job)))) && !((a == o))) && { let _a12 = (({ let _a13 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a13) }.length) as i64); mutator_writable(job, a, _a12) }) {
            let mut fast: bool = mutator_dense(job, o, len);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                m.stop = true;
                return;
            }
            if fast {
                splice_dense(job, m, o, a, start, removed, items);
                return;
            }
        }
        if (k >= removed) {
            { let _a14 = m.base; mutate_put(job, _a14, 7i64, 6i64) };
            return;
        }
        let mut present: bool = { let _a15 = (start).wrapping_add(k); micro_has(job, m, o, _a15) };
        if m.stop {
            return;
        }
        if present {
            let mut v: crate::value::Value = { let _a16 = (start).wrapping_add(k); micro_get(job, m, b, o, _a16) };
            if m.stop {
                return;
            }
            micro_create(job, m, a, k, v);
            if m.stop {
                return;
            }
        }
        { let _a17 = m.base; let _a18 = (k).wrapping_add(1i64); mutate_put(job, _a17, 10i64, _a18) };
        micro_unit_done(job, m);
        return;
    }
    if (stage == 6i64) {
        micro_set_length(job, m, b, a, removed);
        if m.stop {
            return;
        }
        micro_unit_done(job, m);
        if (items < removed) {
            { let _a19 = m.base; mutate_put(job, _a19, 10i64, start) };
            { let _a20 = m.base; mutate_put(job, _a20, 7i64, 1i64) };
        } else if (items > removed) {
            { let _a21 = m.base; let _a22 = (len).wrapping_sub(removed); mutate_put(job, _a21, 10i64, _a22) };
            { let _a23 = m.base; mutate_put(job, _a23, 7i64, 7i64) };
        } else {
            { let _a24 = m.base; mutate_put(job, _a24, 10i64, 0i64) };
            { let _a25 = m.base; mutate_put(job, _a25, 7i64, 2i64) };
        }
        return;
    }
    if (stage == 1i64) {
        if (k >= (len).wrapping_sub(removed)) {
            { let _a26 = m.base; mutate_put(job, _a26, 10i64, len) };
            { let _a27 = m.base; mutate_put(job, _a27, 7i64, 3i64) };
            return;
        }
        { let _a28 = (k).wrapping_add(removed); let _a29 = (k).wrapping_add(items); micro_move(job, m, b, o, _a28, _a29) };
        if m.stop {
            return;
        }
        { let _a30 = m.base; let _a31 = (k).wrapping_add(1i64); mutate_put(job, _a30, 10i64, _a31) };
        micro_unit_done(job, m);
        return;
    }
    if (stage == 3i64) {
        if (k <= ((len).wrapping_sub(removed)).wrapping_add(items)) {
            { let _a32 = m.base; mutate_put(job, _a32, 10i64, 0i64) };
            { let _a33 = m.base; mutate_put(job, _a33, 7i64, 2i64) };
            return;
        }
        { let _a34 = (k).wrapping_sub(1i64); micro_delete(job, m, b, o, _a34) };
        if m.stop {
            return;
        }
        { let _a35 = m.base; let _a36 = (k).wrapping_sub(1i64); mutate_put(job, _a35, 10i64, _a36) };
        micro_unit_done(job, m);
        return;
    }
    if (stage == 7i64) {
        if (k <= start) {
            { let _a37 = m.base; mutate_put(job, _a37, 10i64, 0i64) };
            { let _a38 = m.base; mutate_put(job, _a38, 7i64, 2i64) };
            return;
        }
        { let _a39 = ((k).wrapping_add(removed)).wrapping_sub(1i64); let _a40 = ((k).wrapping_add(items)).wrapping_sub(1i64); micro_move(job, m, b, o, _a39, _a40) };
        if m.stop {
            return;
        }
        { let _a41 = m.base; let _a42 = (k).wrapping_sub(1i64); mutate_put(job, _a41, 10i64, _a42) };
        micro_unit_done(job, m);
        return;
    }
    if (stage == 2i64) {
        if (k >= items) {
            { let _a43 = m.base; mutate_put(job, _a43, 7i64, 4i64) };
            return;
        }
        { let _a44 = (start).wrapping_add(k); let _a45 = job.operands[((((m.base).wrapping_add(13i64)).wrapping_add(2i64)).wrapping_add(k)) as usize]; micro_set_index(job, m, b, o, _a44, _a45) };
        if m.stop {
            return;
        }
        { let _a46 = m.base; let _a47 = (k).wrapping_add(1i64); mutate_put(job, _a46, 10i64, _a47) };
        micro_unit_done(job, m);
        return;
    }
    { let _a48 = ((len).wrapping_sub(removed)).wrapping_add(items); micro_set_length(job, m, b, o, _a48) };
    if m.stop {
        return;
    }
    micro_finish(job, m, a);
}

pub fn splice_range(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut b: crate::realm::Builtin) -> (bool, i64, i64) {
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut count: i64 = job.frames[(m.at) as usize].index;
    let mut relative: f64 = { let _a0 = if (count > 0i64) {
        job.operands[((m.base).wrapping_add(13i64)) as usize]
    } else { crate::value::js_undefined() }; micro_number(job, m, b, _a0) };
    if m.stop {
        return (false, 0i64, 0i64);
    }
    let mut start: i64 = relative_index(relative, len);
    let mut removed: i64 = 0i64;
    if (count == 1i64) {
        removed = (len).wrapping_sub(start);
    } else if (count > 1i64) {
        let mut n: f64 = { let _a1 = job.operands[(((m.base).wrapping_add(13i64)).wrapping_add(1i64)) as usize]; micro_number(job, m, b, _a1) };
        if m.stop {
            return (false, 0i64, 0i64);
        }
        removed = ((crate::gs_std_std::min__f64(crate::gs_std_std::max__f64(n, 0.0f64), (((len).wrapping_sub(start)) as f64))) as i64);
    }
    return (true, start, removed);
}

pub fn splice_dense(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut o: crate::value::Value, mut a: crate::value::Value, start: i64, removed: i64, items: i64) {
    
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    m.stop = true;
    for i in 0i64..(removed) {
        let (mut v, _) = { let _a0 = (start).wrapping_add(i); crate::source_vm::own_element(job.heap, o, _a0) };
        if !(crate::source_vm::set_element(job.heap, a, i, v)) {
            return;
        }
    }
    if !({ let _a1 = crate::value::number(((removed) as f64)); crate::source_vm::array_length(job.heap, a, _a1) }) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            job.heap.fault = crate::source_vm::Fault::TypeError;
        }
        return;
    }
    let mut tail: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for i in ((start).wrapping_add(removed))..(len) {
        let (mut v, _) = crate::source_vm::own_element(job.heap, o, i);
        (tail).push(v);
    }
    for j in 0i64..(items) {
        if !({ let _a2 = (start).wrapping_add(j); let _a3 = job.operands[((((m.base).wrapping_add(13i64)).wrapping_add(2i64)).wrapping_add(j)) as usize]; crate::source_vm::set_element(job.heap, o, _a2, _a3) }) {
            return;
        }
    }
    for (_i4, &v) in (tail)[..].iter().enumerate() {
        let t: i64 = _i4 as i64;
        if !({ let _a5 = ((start).wrapping_add(items)).wrapping_add(t); crate::source_vm::set_element(job.heap, o, _a5, v) }) {
            return;
        }
    }
    if !({ let _a6 = crate::value::number(((((len).wrapping_sub(removed)).wrapping_add(items)) as f64)); crate::source_vm::array_length(job.heap, o, _a6) }) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            job.heap.fault = crate::source_vm::Fault::TypeError;
        }
        return;
    }
    micro_finish(job, m, a);
}

pub fn micro_create(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut a: crate::value::Value, i: i64, mut v: crate::value::Value) {
    let (mut replayed, _) = micro_replay(job, m);
    if replayed {
        return;
    }
    if { let _a0 = m.at; crate::array_callbacks::array_store(job, _a0, a, i, v, 2i64) } {
        { let _a1 = crate::value::js_undefined(); micro_record(job, m, _a1, true) };
    } else {
        m.stop = true;
    }
}

pub fn to_spliced_unit(job: &mut crate::source_vm::Job<'_>, m: &mut Micro) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeToSpliced;
    let mut o: crate::value::Value = job.frames[(m.at) as usize].input;
    let mut len: i64 = job.frames[(m.at) as usize].argument_count;
    let mut count: i64 = job.frames[(m.at) as usize].index;
    let mut stage: i64 = { let _a0 = m.base; mutate_number(&*(job), _a0, 7i64) };
    if (stage == 0i64) {
        let (mut ok, mut start, mut skipped) = splice_range(job, m, b);
        if !(ok) {
            return;
        }
        let mut items: i64 = crate::gs_std_std::max__i64((count).wrapping_sub(2i64), 0i64);
        if ((((items).wrapping_sub(skipped)) as f64) > (crate::array_methods::max_safe_integer() - ((len) as f64))) {
            crate::realm::type_error(job, b"array-like length exceeds 2^53 - 1" as &[u8]);
            m.stop = true;
            return;
        }
        micro_unit_done(job, m);
        let mut length: f64 = ((((len).wrapping_add(items)).wrapping_sub(skipped)) as f64);
        let mut a: crate::value::Value = crate::array_callbacks::array_species_create(job, b, o, length);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        { let _ix1 = (m.at) as usize; let _rhs2 = a; job.frames[_ix1].output = _rhs2; }
        { let _a3 = m.base; mutate_put(job, _a3, 8i64, start) };
        { let _a4 = m.base; mutate_put(job, _a4, 9i64, skipped) };
        { let _a5 = m.base; mutate_put(job, _a5, 11i64, items) };
        { let _a6 = m.base; mutate_put(job, _a6, 10i64, 0i64) };
        { let _a7 = m.base; mutate_put(job, _a7, 7i64, 10i64) };
        let mut fast: bool = mutator_dense(job, o, len);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
            return;
        }
        if fast {
            m.stop = true;
            for i in 0i64..(((len).wrapping_add(items)).wrapping_sub(skipped)) {
                let mut v: crate::value::Value = crate::value::js_undefined();
                if (i < start) {
                    let (mut e, _) = crate::source_vm::own_element(job.heap, o, i);
                    v = e;
                } else if (i < (start).wrapping_add(items)) {
                    v = job.operands[(((((m.base).wrapping_add(13i64)).wrapping_add(2i64)).wrapping_add(i)).wrapping_sub(start)) as usize];
                } else {
                    let (mut e, _) = { let _a8 = ((i).wrapping_sub(items)).wrapping_add(skipped); crate::source_vm::own_element(job.heap, o, _a8) };
                    v = e;
                }
                if !(crate::source_vm::set_element(job.heap, a, i, v)) {
                    return;
                }
            }
            micro_finish(job, m, a);
        }
        return;
    }
    let mut start: i64 = { let _a9 = m.base; mutate_number(&*(job), _a9, 8i64) };
    let mut skipped: i64 = { let _a10 = m.base; mutate_number(&*(job), _a10, 9i64) };
    let mut items: i64 = { let _a11 = m.base; mutate_number(&*(job), _a11, 11i64) };
    let mut i: i64 = { let _a12 = m.base; mutate_number(&*(job), _a12, 10i64) };
    let mut a: crate::value::Value = job.frames[(m.at) as usize].output;
    if (i >= ((len).wrapping_add(items)).wrapping_sub(skipped)) {
        micro_finish(job, m, a);
        return;
    }
    let mut v: crate::value::Value = crate::value::js_undefined();
    if ((i >= start) && (i < (start).wrapping_add(items))) {
        v = job.operands[(((((m.base).wrapping_add(13i64)).wrapping_add(2i64)).wrapping_add(i)).wrapping_sub(start)) as usize];
    } else {
        v = { let _a13 = if (i < start) {
            i
        } else { ((i).wrapping_sub(items)).wrapping_add(skipped) }; micro_get(job, m, b, o, _a13) };
        if m.stop {
            return;
        }
    }
    if !(crate::source_vm::set_element(job.heap, a, i, v)) {
        m.stop = true;
        return;
    }
    { let _a14 = m.base; let _a15 = (i).wrapping_add(1i64); mutate_put(job, _a14, 10i64, _a15) };
    micro_unit_done(job, m);
}

pub fn micro_call(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut f: crate::value::Value, mut this_value: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    let (mut replayed, mut memo) = micro_replay(job, m);
    if replayed {
        return memo;
    }
    micro_wait(job, m);
    crate::function_calls::call_accessor(job, f, this_value, args);
    return crate::value::js_undefined();
}

pub fn micro_string(job: &mut crate::source_vm::Job<'_>, m: &mut Micro, mut b: crate::realm::Builtin, mut v: crate::value::Value) -> crate::value::Value {
    
    let (mut replayed, mut memo) = micro_replay(job, m);
    if replayed {
        if crate::value::is_string(memo) {
            return memo;
        }
        let mut s: crate::value::Value = crate::realm::primitive_string(job, b, memo);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            m.stop = true;
        }
        return s;
    }
    let mut f: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    if crate::value::is_object(f) {
        if !(crate::source_vm::convertible(&*(job.heap), f)) {
            crate::realm::unsupported_step(job, b, b"ToString of a light-cljs runtime value" as &[u8]);
            m.stop = true;
            return crate::value::js_undefined();
        }
        if crate::array_methods::push_operand(job, f) {
            micro_wait(job, m);
            { let _a0 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a0, true, 1i64, 1i64) };
        } else {
            m.stop = true;
        }
        return crate::value::js_undefined();
    }
    let mut s: crate::value::Value = crate::realm::primitive_string(job, b, f);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        m.stop = true;
        return crate::value::js_undefined();
    }
    micro_record(job, m, s, false);
    return s;
}

