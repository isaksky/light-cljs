// Emitted from crates/big-boy-pants-js/src/cells.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Initial {
    pub cell: i64,
    pub state: crate::value::Value,
}
unsafe impl bbp_rt::Pod for Initial {}
impl Default for Initial {
    fn default() -> Self {
        Self {
            cell: 0i64,
            state: crate::value::Value::default(),
        }
    }
}

pub static cell_base: bbp_rt::GlobalCell<crate::snapshot::Header> = bbp_rt::GlobalCell::new(crate::snapshot::Header { version: 0i64, allocator: 1i64, base: 0i64, checkpoint: 1i64, ends: [0i64; 28i64 as usize], extras: 0i64, buffer_end: 0i64, limits: crate::source_vm::Limits { nodes: 100000i64, values: 1048576i64, units: 1048576i64, properties: 1048576i64, work: 10000000i64, steps: 1000000i64, frames: 10000i64, stack: 1048576i64, shapes: 1048576i64, conts: 1048576i64, code: 1048576i64, buffer_bytes: 67108864i64, }, work: 0i64, global: crate::value::js_undefined(), call_method: crate::value::js_undefined(), boot: 0i64, initializers: 0i64, producers: 0i64, property_rows: 0i64, registry: crate::value::js_null(), random: 0u64, });

pub fn forces(heap: &mut crate::source_vm::Heap, mut b: crate::realm::Builtin, args: &[crate::value::Value]) -> bool {
    return ((((b == crate::realm::Builtin::Deref) || (b == crate::realm::Builtin::Force)) && (((args).len() as i64) > 0i64)) && { let _a0 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); is_delay(heap, _a0) });
}

pub fn is_delay(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    if !(crate::source_vm::valid(heap, v)) {
        heap.fault = crate::source_vm::Fault::None;
        return false;
    }
    if !(crate::value::is_object(v)) {
        return false;
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(v)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    return ((n.kind == 19i8) || ((n.kind == 18i8) && (n.length == 2u32)));
}

pub fn start_force(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut d: crate::value::Value, base: i64) {
    
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: d, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Force { which: b, }, }; (job.frames).push(_pv0) };
}

pub fn start_swap(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value], base: i64) {
    
    let mut a: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut f: crate::value::Value = crate::realm::arg(args, 1i64);
    if (reference_flavor(job.heap, a) != 0i64) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            if (b == crate::realm::Builtin::SwapVals) {
                derefs_first(job, b, a, no_swap());
            } else {
                reference_error(job, no_swap());
            }
        }
        return;
    }
    if !(crate::array_callbacks::callable(&*(job.heap), f)) {
        crate::realm::type_error(job, b"not a function" as &[u8]);
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    let mut extra: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if (((args).len() as i64) > 2i64) {
        (extra).append_slice(&(&(args)[(2i64) as usize..])[..]);
    }
    (job.operands).truncate_checked((base) as usize);
    (job.operands).append_slice(&(&(extra)[..])[..]);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: f, receiver: crate::value::js_undefined(), argument_count: ((extra).len() as i64), input: a, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Swap { which: b, }, }; (job.frames).push(_pv0) };
}

pub fn reference_flavor(heap: &mut crate::source_vm::Heap, mut a: crate::value::Value) -> i64 {
    if (!(crate::source_vm::valid(heap, a)) || !(crate::value::is_object(a))) {
        return -1i64;
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(a)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    return if ((n.kind == 17i8) || (n.kind == 18i8)) {
        ((n.length) as i64)
    } else { -1i64 };
}

pub fn no_swap<'a>() -> &'a [u8] {
    return b"No protocol method ISwap/-swap! defined for this value" as &[u8];
}

pub fn derefs_first(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut a: crate::value::Value, protocol: &[u8]) -> crate::value::Value {
    if is_delay(job.heap, a) {
        return cell_fail(job, b, b"a delay, which it would force before it fails" as &[u8]);
    }
    return if (reference_flavor(job.heap, a) < 0i64) {
        not_derefable(job)
    } else { reference_error(job, protocol) };
}

pub fn cell_fail(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, what: &[u8]) -> crate::value::Value {
    (job.detail).clear();
    {
        let mut _fi0: usize = 0;
        while _fi0 < (crate::realm::BUILTINS[(crate::realm::code(b)) as usize].name).len() {
            let _cur1 = _fi0; _fi0 += 1;
            let c: u8 = (crate::realm::BUILTINS[(crate::realm::code(b)) as usize].name)[_cur1];
            (job.detail).push(((c) as u16));
        }
    }
    for &c in (b": " as &[u8])[..].iter() {
        (job.detail).push(((c) as u16));
    }
    for &c in (what)[..].iter() {
        (job.detail).push(((c) as u16));
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        job.heap.fault = crate::source_vm::Fault::NativeBoundary;
    }
    return crate::value::js_undefined();
}

pub fn not_derefable(job: &mut crate::source_vm::Job<'_>) -> crate::value::Value {
    return reference_error(job, b"value does not support deref" as &[u8]);
}

pub fn reference_error(job: &mut crate::source_vm::Job<'_>, message: &[u8]) -> crate::value::Value {
    let mut none: [u16; 0] = [];
    return crate::realm::runtime_error(job, message, &(none)[..]);
}

pub fn cell_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    
    match b {
        crate::realm::Builtin::Atom | crate::realm::Builtin::Volatile => {
            if (((args).len() as i64) > 1i64) {
                return cell_fail(job, b, b"options (metadata and validators) are not supported" as &[u8]);
            }
            return { let _a0 = crate::source_vm::Node { kind: 17i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: if (b == crate::realm::Builtin::Atom) {
                0u32
            } else { 1u32 }, start: 0u32, count: 0u32, value: crate::realm::arg(args, 0i64), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) };
        },
        crate::realm::Builtin::AddWatch | crate::realm::Builtin::RemoveWatch | crate::realm::Builtin::SetValidator => {
            let mut a: crate::value::Value = crate::realm::arg(args, 0i64);
            let mut flavor: i64 = reference_flavor(job.heap, a);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            if ((((b == crate::realm::Builtin::SetValidator) && (flavor < 0i64)) && !(is_delay(job.heap, a))) && (crate::value::tag({ let _a1 = crate::realm::arg(args, 1i64); crate::source_vm::form_value(job.heap, _a1) }) > 1i64)) {
                return not_derefable(job);
            }
            if ((b != crate::realm::Builtin::SetValidator) && (flavor != 0i64)) {
                return { let _a2 = if (b == crate::realm::Builtin::AddWatch) {
                    b"No protocol method IWatchable/-add-watch defined for this value" as &[u8]
                } else { b"No protocol method IWatchable/-remove-watch defined for this value" as &[u8] }; reference_error(job, _a2) };
            }
            return cell_fail(job, b, b"watches and validators are not supported" as &[u8]);
        },
        crate::realm::Builtin::Deref => {
            let mut a: crate::value::Value = crate::realm::arg(args, 0i64);
            if is_delay(job.heap, a) {
                return delay_now(job, b, a);
            }
            let mut flavor: i64 = reference_flavor(job.heap, a);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            if (flavor < 0i64) {
                return not_derefable(job);
            }
            return load(job, b, a);
        },
        crate::realm::Builtin::Reset | crate::realm::Builtin::Vreset | crate::realm::Builtin::ResetVals => {
            let mut a: crate::value::Value = crate::realm::arg(args, 0i64);
            let mut v: crate::value::Value = crate::realm::arg(args, 1i64);
            let mut flavor: i64 = reference_flavor(job.heap, a);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            if (flavor != if (b == crate::realm::Builtin::Vreset) {
                1i64
            } else { 0i64 }) {
                if (b == crate::realm::Builtin::ResetVals) {
                    return derefs_first(job, b, a, no_reset());
                }
                return reference_error(job, if (b == crate::realm::Builtin::Vreset) {
                    b"No protocol method IVolatile/-vreset! defined for this value" as &[u8]
                } else { no_reset() });
            }
            if ({ let _a3 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.kind == 17i8) {
                if !({ let _a4 = ((crate::value::id(a)) as i64); crate::source_vm::writable(&*(job), _a4) }) {
                    { let _a5 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a5, b"an atom's state" as &[u8]) };
                    return crate::value::js_undefined();
                }
                let mut old: crate::value::Value = { let _a6 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a6) }.value;
                { let _a7 = ((crate::value::id(a)) as i64); crate::source_vm::node_mut(job.heap, _a7) }.value = v;
                return if (b == crate::realm::Builtin::ResetVals) {
                    { let _a8: [crate::value::Value; 2] = [old, v]; let _a9 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(job.heap, 6i64, &_a8[..], _a9) }
                } else { v };
            }
            let mut stored: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
            let (mut f, mut ok) = store_value(job, b, v, &mut stored);
            if !(ok) {
                return crate::value::js_undefined();
            }
            let mut cell: i64 = (({ let _a10 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a10) }.function) as i64);
            if (b != crate::realm::Builtin::ResetVals) {
                let mut r: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 3i64, cell: cell, flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: bbp_rt::goose_copy(&(f)), holder: 0i64, failed: false, });
                if !(r.ok) {
                    return { let _a11 = r.error; owner_fail(job, b, _a11) };
                }
                remember_stored(&mut job.cell_rows, &(stored)[..], &(r.value.nodes)[..]);
                return v;
            }
            loop {
                let mut current: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 2i64, cell: cell, flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: 0i64, failed: false, });
                if !(current.ok) {
                    return { let _a12 = current.error; owner_fail(job, b, _a12) };
                }
                let mut old: crate::value::Value = decode(job, b, &current.value);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return crate::value::js_undefined();
                }
                let mut r: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 4i64, cell: cell, flavor: 0i64, expected: expected(job, old), value: bbp_rt::goose_copy(&(f)), holder: 0i64, failed: false, });
                if r.ok {
                    remember_stored(&mut job.cell_rows, &(stored)[..], &(r.value.nodes)[..]);
                    return { let _a13: [crate::value::Value; 2] = [old, v]; let _a14 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(job.heap, 6i64, &_a13[..], _a14) };
                }
                if (r.error != 0i64) {
                    return { let _a15 = r.error; owner_fail(job, b, _a15) };
                }
            }
        },
        crate::realm::Builtin::CompareAndSet => {
            let mut a: crate::value::Value = crate::realm::arg(args, 0i64);
            let mut old: crate::value::Value = crate::realm::arg(args, 1i64);
            let mut v: crate::value::Value = crate::realm::arg(args, 2i64);
            if (reference_flavor(job.heap, a) != 0i64) {
                if (job.heap.fault == crate::source_vm::Fault::None) {
                    derefs_first(job, b, a, no_reset());
                }
                return crate::value::js_undefined();
            }
            if ({ let _a16 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a16) }.kind == 17i8) {
                let mut same: bool = { let _a17 = { let _a18 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a18) }.value; crate::source_vm::form_equal(job.heap, _a17, old, 0i64) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return crate::value::js_undefined();
                }
                if !(same) {
                    return crate::value::boolean(false);
                }
                if !({ let _a19 = ((crate::value::id(a)) as i64); crate::source_vm::writable(&*(job), _a19) }) {
                    { let _a20 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a20, b"an atom's state" as &[u8]) };
                    return crate::value::js_undefined();
                }
                { let _a21 = ((crate::value::id(a)) as i64); crate::source_vm::node_mut(job.heap, _a21) }.value = v;
                return crate::value::boolean(true);
            }
            let mut cell: i64 = (({ let _a22 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a22) }.function) as i64);
            let mut current: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 2i64, cell: cell, flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: 0i64, failed: false, });
            if !(current.ok) {
                return { let _a23 = current.error; owner_fail(job, b, _a23) };
            }
            let mut held: crate::value::Value = decode(job, b, &current.value);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            let mut same: bool = crate::source_vm::form_equal(job.heap, held, old, 0i64);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            if !(same) {
                return crate::value::boolean(false);
            }
            let mut stored: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
            let (mut f, mut ok) = store_value(job, b, v, &mut stored);
            if !(ok) {
                return crate::value::js_undefined();
            }
            loop {
                let mut r: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 4i64, cell: cell, flavor: 0i64, expected: expected(job, held), value: bbp_rt::goose_copy(&(f)), holder: 0i64, failed: false, });
                if r.ok {
                    remember_stored(&mut job.cell_rows, &(stored)[..], &(r.value.nodes)[..]);
                    return crate::value::boolean(true);
                }
                if (r.error != 0i64) {
                    return { let _a24 = r.error; owner_fail(job, b, _a24) };
                }
                held = decode(job, b, &r.value);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return crate::value::js_undefined();
                }
                let mut still: bool = crate::source_vm::form_equal(job.heap, held, old, 0i64);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return crate::value::js_undefined();
                }
                if !(still) {
                    return crate::value::boolean(false);
                }
            }
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return crate::value::js_undefined();
        },
    }
}

pub fn delay_now(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut d: crate::value::Value) -> crate::value::Value {
    
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(d)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
    if (n.kind == 19i8) {
        return if { let _a1 = n.value; crate::source_vm::truthy(&*(job.heap), _a1) } {
            crate::realm::unsupported_step(job, b, b"a pending delay forced by a built-in's callback" as &[u8])
        } else { n.namespace_value };
    }
    let mut a: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 2i64, cell: ((n.function) as i64), flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: 0i64, failed: false, });
    if !(a.ok) {
        return { let _a2 = a.error; owner_fail(job, b, _a2) };
    }
    if (a.state != 2i64) {
        return crate::realm::unsupported_step(job, b, b"a delay forced by a built-in's callback before it realized" as &[u8]);
    }
    return decode(job, b, &a.value);
}

pub fn owner_fail(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, error: i64) -> crate::value::Value {
    return cell_fail(job, b, match error {
        1i64 => b"cell budget" as &[u8],
        2i64 => b"no such cell" as &[u8],
        3i64 => b"the session is halting" as &[u8],
        6i64 => b"a cycle of delay claims" as &[u8],
        7i64 => b"not a delay claim this job holds" as &[u8],
        _ => b"no cell owner in this program" as &[u8],
    });
}

pub fn decode(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, f: &crate::cell_owner::Flat) -> crate::value::Value {
    
    match f.kind {
        0i64 => {
            return crate::value::js_undefined();
        },
        1i64 => {
            return crate::value::js_null();
        },
        2i64 => {
            return crate::value::boolean((f.number != 0.0f64));
        },
        3i64 => {
            return crate::value::number(f.number);
        },
        4i64 => {
            return crate::source_vm::string(job.heap, &(units_of(&(f.data)[..]))[..]);
        },
        9i64 => {
            let mut units: bbp_rt::ArenaVec<u16> = units_of(&(f.data)[..]);
            let mut split: i64 = ((f.number) as i64);
            if ((((bbp_rt::euclid_mod(((f.data).len() as i64), 2i64) != 0i64) || (f.number != ((split) as f64))) || (split < -1i64)) || (split > ((units).len() as i64))) {
                return cell_fail(job, b, b"a cell value does not import" as &[u8]);
            }
            let mut ns: crate::value::Value = if (split < 0i64) {
                crate::source_vm::nil()
            } else { crate::source_vm::string(job.heap, &(units)[..(split) as usize]) };
            let mut name: crate::value::Value = crate::source_vm::string(job.heap, &(units)[(crate::gs_std_std::max__i64(split, 0i64)) as usize..]);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            return { let _a0: [crate::value::Value; 2] = [ns, name]; crate::source_vm::form_op(job.heap, 0i64, &_a0[..]) };
        },
        6i64 => {
            let mut held: i64 = { let _a1 = f.identity; row_of(&(job.cell_rows)[..], _a1) };
            if (held >= 0i64) {
                return crate::value::object(held);
            }
            let mut word: i64 = ((f.number) as i64);
            let mut low: i64 = bbp_rt::euclid_mod(word, 16i64);
            let mut split: i64 = if (word >= 16i64) {
                ((word / 16i64)).wrapping_sub(1i64)
            } else { ((f.data).len() as i64) };
            let mut t: i64 = bbp_rt::euclid_mod(low, 8i64);
            let mut bare: bool = (low >= 8i64);
            if (((((((f.number < 0.0f64) || (f.number != ((word) as f64))) || (split > ((f.data).len() as i64))) || (bbp_rt::euclid_mod(split, 2i64) != 0i64)) || ((word >= 16i64) && (f.root == 0i64))) || (f.root < 0i64)) || (f.root > 5i64)) {
                return cell_fail(job, b, b"a cell value does not import" as &[u8]);
            }
            let mut message: crate::value::Value = if bare {
                crate::value::js_undefined()
            } else { crate::source_vm::string(job.heap, &(units_of(&(f.data)[..(split) as usize]))[..]) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            let mut e: crate::value::Value = { let _a2 = ((f.root) as u32); crate::realm::error_object(job.heap, t, _a2, message) };
            if ((job.heap.fault == crate::source_vm::Fault::None) && (word >= 16i64)) {
                let mut original: crate::value::Value = crate::source_vm::string(job.heap, &(units_of(&(f.data)[(split) as usize..]))[..]);
                if (job.heap.fault == crate::source_vm::Fault::None) {
                    { let _a3 = ((crate::value::id(e)) as i64); crate::source_vm::node_mut(job.heap, _a3) }.value = original;
                }
            }
            if ((job.heap.fault == crate::source_vm::Fault::None) && (f.identity > 0i64)) {
                { let _pv4 = crate::source_vm::CellRow { row: ((crate::value::id(e)) as i64), cell: -1i64, identity: f.identity, count: 1i64, }; (job.cell_rows).push(_pv4) };
            }
            return e;
        },
        7i64 => {
            return decode_callable(job, b, f);
        },
        8i64 => {
            let mut row: i64 = ((f.number) as i64);
            if ((((row < 0i64) || (row >= bbp_rt::idx_nobc(&((*cell_base.get_mut()).ends)[..], (6i64) as usize))) || (row >= ((job.heap.nodes).len() as i64))) || ((crate::source_vm::node(&*(job.heap), row).kind != 2i8) && (crate::source_vm::node(&*(job.heap), row).kind != 4i8))) {
                return cell_fail(job, b, b"a cell value does not import" as &[u8]);
            }
            return crate::value::object(row);
        },
        _ => {
        },
    }
    let mut known: i64 = if is_cell_identity(f.identity) {
        { let _a5 = (f.identity).wrapping_sub(cell_identity(0i64)); cell_row(&(job.cell_rows)[..], _a5) }
    } else { { let _a6 = f.identity; row_of(&(job.cell_rows)[..], _a6) } };
    if (known >= 0i64) {
        return crate::value::object(known);
    }
    let mut graph: crate::form_bridge::Graph = crate::form_bridge::Graph { nodes: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), bytes: bbp_rt::ArenaVec::new(), roots: bbp_rt::ArenaVec::new(), omitted: crate::form_bridge::Omitted { nodes: 0i64, children: 0i64, units: 0i64, strings: 0i64, names: 0i64, depth: 0i64, }, };
    let mut c: crate::form_bridge::Control = crate::form_bridge::Control { nodes: 100000i64, depth: 128i64, bytes: 16777216i64, work: 10000000i64, cancel_after: -1i64, visits: 0i64, error: crate::form_bridge::Error::None, cancelled: false, cells: true, spans: true, reserved: 0i64, };
    let mut roots: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if ((!(crate::form_bridge::decode(&mut graph, &(f.data)[..], &mut c)) || !(import_known(job.heap, &mut job.cell_rows, &graph, &mut roots, &mut c, &(f.nodes)[..]))) || (((roots).len() as i64) != 1i64)) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            return cell_fail(job, b, b"a cell value does not import" as &[u8]);
        }
        return crate::value::js_undefined();
    }
    for &v in (roots)[..].iter() {
        if ((((f.nodes).len() as i64) == 0i64) && (f.identity > 0i64)) {
            { let _a7 = ((crate::value::id(v)) as i64); let _a8 = f.identity; remember(&mut job.cell_rows, _a7, -1i64, _a8) };
        }
        return v;
    }
    return crate::value::js_undefined();
}

pub fn units_of(data: &[u8]) -> bbp_rt::ArenaVec<u16> {
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut i: i64 = 0i64;
    while ((i).wrapping_add(1i64) < ((data).len() as i64)) {
        let mut low: u16 = ((bbp_rt::idx_nobc(&(data)[..], (i) as usize)) as u16);
        let mut high: u16 = ((bbp_rt::idx_nobc(&(data)[..], ((i).wrapping_add(1i64)) as usize)) as u16);
        { let _pv0 = (low | (high).wrapping_shl((8i64) as u32)); (units).push(_pv0) };
        i = (i).wrapping_add(2i64);
    }
    return units;
}

pub fn delay_realized(heap: &mut crate::source_vm::Heap, mut d: crate::value::Value) -> crate::value::Value {
    if !(is_delay(heap, d)) {
        heap.fault = crate::source_vm::Fault::NativeBoundary;
        return crate::value::js_undefined();
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(d)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    if (n.kind == 19i8) {
        return crate::value::boolean(!({ let _a1 = n.value; crate::source_vm::truthy(&*(heap), _a1) }));
    }
    let mut a: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 2i64, cell: ((n.function) as i64), flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: 0i64, failed: false, });
    if !(a.ok) {
        heap.fault = crate::source_vm::Fault::NativeBoundary;
        return crate::value::js_undefined();
    }
    return crate::value::boolean(((a.state == 2i64) || (a.state == 3i64)));
}

pub fn row_of(rows: &[crate::source_vm::CellRow], identity: i64) -> i64 {
    if (identity <= 0i64) {
        return -1i64;
    }
    if ((identity >= realm_identity(0i64)) && (identity < cell_identity(0i64))) {
        return if crate::realm::empty_form((identity).wrapping_sub(realm_identity(0i64))) {
            (identity).wrapping_sub(realm_identity(0i64))
        } else { -1i64 };
    }
    for &r in (rows)[..].iter() {
        if (r.count == 1i64) {
            if (r.identity == identity) {
                return r.row;
            }
        } else if ((identity >= r.identity) && (identity < (r.identity).wrapping_add(r.count))) {
            return (r.row).wrapping_add((identity).wrapping_sub(r.identity));
        }
    }
    return -1i64;
}

pub const fn realm_identity(row: i64) -> i64 {
    return (1152921504606846976i64).wrapping_add(row);
}

pub const fn cell_identity(cell: i64) -> i64 {
    return (2305843009213693952i64).wrapping_add(cell);
}

pub fn decode_callable(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, f: &crate::cell_owner::Flat) -> crate::value::Value {
    
    let mut held: i64 = { let _a0 = f.identity; row_of(&(job.cell_rows)[..], _a0) };
    if (held >= 0i64) {
        return crate::value::object(held);
    }
    if ((*cell_base.get_mut()).base <= 0i64) {
        return owner_fail(job, b, 4i64);
    }
    if !job.can_write_code {
        return cell_fail(job, b, b"a function loaded outside a macro expansion" as &[u8]);
    }
    let mut start: i64 = ((job.heap.nodes).len() as i64);
    let mut values: i64 = ((job.heap.values).len() as i64);
    let mut constants: i64 = ((job.heap.constants).len() as i64);
    let mut c: crate::snapshot::Control = crate::snapshot::Control { bytes: 67108864i64, work: 10000000i64, visited: 0i64, error: crate::snapshot::Error::None, snapshot_bytes: 0i64, copied_bytes: 0i64, validation_peak: 0i64, capture_ns: 0i64, restore_ns: 0i64, };
    let mut root: crate::value::Value = crate::callable::decode_install(&(f.data)[..], cell_base.get(), job.heap, &mut c, true);
    if (((c.error != crate::snapshot::Error::None) || !(crate::value::is_object(root))) || ((((job.heap.nodes).len() as i64)).wrapping_sub(start) != ((f.nodes).len() as i64))) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            return cell_fail(job, b, b"a cell value does not import" as &[u8]);
        }
        return crate::value::js_undefined();
    }
    let mut prior: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut any: bool = false;
    for i in 0i64..(((f.nodes).len() as i64)) {
        let mut n: crate::source_vm::Node = { let _a1 = (start).wrapping_add(i); *(crate::source_vm::node(&*(job.heap), _a1)) };
        let mut p: i64 = -1i64;
        if (n.kind == 18i8) {
            p = { let _a2 = ((n.function) as i64); cell_row(&(job.cell_rows)[..], _a2) };
            if (p < 0i64) {
                { let _pv3 = crate::source_vm::CellRow { row: (start).wrapping_add(i), cell: ((n.function) as i64), identity: 0i64, count: 1i64, }; (job.cell_rows).push(_pv3) };
            } else if (((n.length == 2u32) && crate::value::is_object(n.value)) && crate::value::is_undefined(crate::source_vm::node(&*(job.heap), p).value)) {
                crate::source_vm::node_mut(job.heap, p).value = n.value;
            }
        } else if (bbp_rt::idx_nobc(&(f.nodes)[..], (i) as usize) > 0i64) {
            p = { let _a4 = bbp_rt::idx_nobc(&(f.nodes)[..], (i) as usize); row_of(&(job.cell_rows)[..], _a4) };
            if (p < 0i64) {
                { let _pv5 = crate::source_vm::CellRow { row: (start).wrapping_add(i), cell: -1i64, identity: bbp_rt::idx_nobc(&(f.nodes)[..], (i) as usize), count: 1i64, }; (job.cell_rows).push(_pv5) };
            }
        }
        (prior).push(p);
        if (p >= 0i64) {
            any = true;
        }
    }
    crate::source_vm::install_foreign(job, start);
    if !(any) {
        return root;
    }
    relink(job.heap, start, &(prior)[..], values, constants);
    return mapped(root, start, &(prior)[..]);
}

pub fn cell_row(rows: &[crate::source_vm::CellRow], cell: i64) -> i64 {
    for &r in (rows)[..].iter() {
        if ((r.count == 1i64) && (r.cell == cell)) {
            return r.row;
        }
    }
    return -1i64;
}

pub fn relink(heap: &mut crate::source_vm::Heap, base: i64, prior: &[i64], values: i64, constants: i64) {
    for i in 0i64..(((prior).len() as i64)) {
        let mut n: crate::source_vm::Node = { let _a0 = (base).wrapping_add(i); *(crate::source_vm::node(&*(heap), _a0)) };
        n.value = { let _a1 = n.value; mapped(_a1, base, prior) };
        n.namespace_value = { let _a2 = n.namespace_value; mapped(_a2, base, prior) };
        let mut meta: crate::source_vm::NodeLink = crate::source_vm::compact_link({ let _a3 = { let _a4: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a4, &(heap.extras)[..]) }; mapped(_a3, base, prior) });
        { let _a5 = (base).wrapping_add(i); crate::source_vm::set_node(heap, _a5, n) };
        { let _a6 = (base).wrapping_add(i); crate::source_vm::set_metadata(heap, _a6, meta) };
    }
    for k in (values)..(((heap.values).len() as i64)) {
        { let _ix7 = (k) as usize; let _rhs8 = { let _a9 = bbp_rt::idx_nobc(&(heap.values)[..], (k) as usize); mapped(_a9, base, prior) }; heap.values[_ix7] = _rhs8; }
    }
    for k in (constants)..(((heap.constants).len() as i64)) {
        { let _ix10 = (k) as usize; let _rhs11 = { let _a12 = bbp_rt::idx_nobc(&(heap.constants)[..], (k) as usize); mapped(_a12, base, prior) }; heap.constants[_ix10] = _rhs11; }
    }
}

pub fn mapped(mut v: crate::value::Value, base: i64, prior: &[i64]) -> crate::value::Value {
    if (((!(crate::value::is_object(v)) || (((crate::value::id(v)) as i64) < base)) || (((crate::value::id(v)) as i64) >= (base).wrapping_add(((prior).len() as i64)))) || (prior[((((crate::value::id(v)) as i64)).wrapping_sub(base)) as usize] < 0i64)) {
        return v;
    }
    return crate::value::object(prior[((((crate::value::id(v)) as i64)).wrapping_sub(base)) as usize]);
}

pub const fn is_cell_identity(identity: i64) -> bool {
    return ((identity >= 2305843009213693952i64) && (identity < 4611686018427387904i64));
}

pub fn import_known(heap: &mut crate::source_vm::Heap, rows: &mut bbp_rt::ArenaVec<crate::source_vm::CellRow>, g: &crate::form_bridge::Graph, roots: &mut bbp_rt::ArenaVec<crate::value::Value>, c: &mut crate::form_bridge::Control, identities: &[i64]) -> bool {
    let mut base: i64 = ((heap.nodes).len() as i64);
    let mut values: i64 = ((heap.values).len() as i64);
    let mut constants: i64 = ((heap.constants).len() as i64);
    let mut first: i64 = ((roots).len() as i64);
    if !(crate::form_bridge::import_graph__ref_Heap_cref_Graph(heap, g, roots, c)) {
        return false;
    }
    let mut prior: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut any: bool = false;
    for (_i0, &n) in (g.nodes)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        let mut p: i64 = -1i64;
        if (n.tag == 10i64) {
            p = { let _a1 = ((n.number) as i64); cell_row(&((*rows))[..], _a1) };
            if (p < 0i64) {
                { let _pv2 = crate::source_vm::CellRow { row: (base).wrapping_add(i), cell: ((n.number) as i64), identity: 0i64, count: 1i64, }; (rows).push(_pv2) };
            }
        } else if ((i < ((identities).len() as i64)) && (bbp_rt::idx_nobc(&(identities)[..], (i) as usize) > 0i64)) {
            p = { let _a3 = bbp_rt::idx_nobc(&(identities)[..], (i) as usize); row_of(&((*rows))[..], _a3) };
            if (p < 0i64) {
                { let _pv4 = crate::source_vm::CellRow { row: (base).wrapping_add(i), cell: -1i64, identity: bbp_rt::idx_nobc(&(identities)[..], (i) as usize), count: 1i64, }; (rows).push(_pv4) };
            }
        }
        (prior).push(p);
        if (p >= 0i64) {
            any = true;
        }
    }
    if any {
        relink(heap, base, &(prior)[..], values, constants);
        for k in (first)..(((roots).len() as i64)) {
            { let _ix5 = (k) as usize; let _rhs6 = { let _a7 = bbp_rt::idx_nobc(&(roots)[..], (k) as usize); mapped(_a7, base, &(prior)[..]) }; roots[_ix5] = _rhs6; }
        }
    }
    return true;
}

pub fn remember(rows: &mut bbp_rt::ArenaVec<crate::source_vm::CellRow>, row: i64, cell: i64, identity: i64) {
    for (_i0, &r) in (rows)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if ((r.count == 1i64) && (r.row == row)) {
            if (cell >= 0i64) {
                rows[(i) as usize].cell = cell;
            }
            if (identity > 0i64) {
                rows[(i) as usize].identity = identity;
            }
            return;
        }
    }
    { let _pv1 = crate::source_vm::CellRow { row: row, cell: cell, identity: identity, count: 1i64, }; (rows).push(_pv1) };
}

pub fn load(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut a: crate::value::Value) -> crate::value::Value {
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(a)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
    if (n.kind == 17i8) {
        return n.value;
    }
    let mut r: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 2i64, cell: ((n.function) as i64), flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: 0i64, failed: false, });
    if !(r.ok) {
        return { let _a1 = r.error; owner_fail(job, b, _a1) };
    }
    return decode(job, b, &r.value);
}

pub fn no_reset<'a>() -> &'a [u8] {
    return b"No protocol method IReset/-reset! defined for this value" as &[u8];
}

pub fn store_value(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut v: crate::value::Value, stored: &mut bbp_rt::ArenaVec<i64>) -> (crate::cell_owner::Flat, bool) {
    
    let mut atoms: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut closures: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let bad: &[u8] = unshareable(job.heap, &[v], &mut atoms, &mut closures);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    if (((bad).len() as i64) > 0i64) {
        let mut what: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        for &c in (b"cannot share " as &[u8])[..].iter() {
            (what).push(c);
        }
        (what).append_slice(&(bad)[..]);
        cell_fail(job, b, &(what)[..]);
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    let mut failure: i64 = 0i64;
    if ((((atoms).len() as i64) > 0i64) && !(make_cells__ref_Heap_ref_vec_CellRow(job.heap, &mut job.cell_rows, &(atoms)[..], &mut failure))) {
        owner_or_bridge(job, b, failure);
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    let (mut f, mut ok) = encode__ref_Heap_cslice_CellRow(job.heap, &(job.cell_rows)[..], v, &mut failure, stored);
    if !(ok) {
        owner_or_bridge(job, b, failure);
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    protect(job, &(closures)[..]);
    return (f, true);
}

pub fn unshareable(heap: &mut crate::source_vm::Heap, roots: &[crate::value::Value], atoms: &mut bbp_rt::ArenaVec<i64>, closures: &mut bbp_rt::ArenaVec<i64>) -> &'static [u8] {
    let mut functions: bool = false;
    let bad: &[u8] = form_unshareable(heap, roots, atoms, &mut functions);
    if !(functions) {
        return bad;
    }
    (atoms).clear();
    return callable_unshareable(heap, roots, atoms, closures);
}

pub fn form_unshareable(heap: &mut crate::source_vm::Heap, roots: &[crate::value::Value], atoms: &mut bbp_rt::ArenaVec<i64>, functions: &mut bool) -> &'static [u8] {
    let mut marks: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn0 = (((heap.nodes).len() as i64)) as usize; let _rv1 = false; (marks).resize_with_val(_rn0, _rv1) };
    let mut work: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for &v in (roots)[..].iter() {
        (work).push(v);
    }
    while (((work).len() as i64) > 0i64) {
        let mut v: crate::value::Value = (work).pop_nobc();
        if !(crate::source_vm::valid(heap, v)) {
            heap.fault = crate::source_vm::Fault::None;
            return b"a value this job cannot read" as &[u8];
        }
        if (crate::value::is_symbol(v) || crate::value::is_bigint(v)) {
            return b"a symbol or bigint value" as &[u8];
        }
        if (!(crate::value::is_object(v)) || marks[(crate::value::id(v)) as usize]) {
            continue;
        }
        { let _ix2 = (crate::value::id(v)) as usize; let _rhs3 = true; marks[_ix2] = _rhs3; }
        let mut n: crate::source_vm::Node = { let _a4 = ((crate::value::id(v)) as i64); *(crate::source_vm::node(&*(heap), _a4)) };
        if !(crate::source_vm::charge(heap, 1i64)) {
            return b"a value past the work limit" as &[u8];
        }
        if crate::value::is_object({ let _a5: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a5, &(heap.extras)[..]) }) {
            { let _pv6 = { let _a7: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a7, &(heap.extras)[..]) }; (work).push(_pv6) };
        }
        if (((n.kind >= 5i8) && (n.kind <= 8i8)) || (n.kind == 12i8)) {
            for i in 0u32..(n.count) {
                { let _pv8 = { let _a9 = (((n.start).wrapping_add(i)) as i64); crate::source_vm::slot(&*(heap), _a9) }; (work).push(_pv8) };
            }
        } else if (n.kind == 17i8) {
            { let _pv10 = ((crate::value::id(v)) as i64); (atoms).push(_pv10) };
            { let _pv11 = n.value; (work).push(_pv11) };
        } else if ((((n.kind == 2i8) || (n.kind == 4i8)) || (n.kind == 19i8)) || (((n.kind == 18i8) && (n.length == 2u32)) && crate::value::is_object(n.value))) {
            *functions = true;
            return b"" as &[u8];
        } else if (n.kind == 25i8) {
            return b"a bound function (a function with properties, a mutable JavaScript object)" as &[u8];
        } else if (n.kind == 15i8) {
            return b"an unrealized lazy sequence" as &[u8];
        } else if ((n.kind == 32i8) && !(crate::source_vm::immutable(&n))) {
            return b"a deftype instance with mutable fields" as &[u8];
        } else if ((n.kind == 31i8) || (n.kind == 32i8)) {
            *functions = true;
            return b"" as &[u8];
        } else if crate::regexp_object::shared_regexp_node(&n) {
            *functions = true;
            return b"" as &[u8];
        } else if (n.kind == 33i8) {
            return b"a compiler initializer slot" as &[u8];
        } else if ((((n.kind != 9i8) && (n.kind != 10i8)) && (n.kind != 11i8)) && (n.kind != 18i8)) {
            return b"a mutable JavaScript object" as &[u8];
        }
    }
    return b"" as &[u8];
}

pub fn callable_unshareable(heap: &mut crate::source_vm::Heap, roots: &[crate::value::Value], atoms: &mut bbp_rt::ArenaVec<i64>, closures: &mut bbp_rt::ArenaVec<i64>) -> &'static [u8] {
    let mut floor: i64 = bbp_rt::idx_nobc(&((*cell_base.get_mut()).ends)[..], (6i64) as usize);
    let mut marks: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn0 = (((heap.nodes).len() as i64)) as usize; let _rv1 = false; (marks).resize_with_val(_rn0, _rv1) };
    let mut work: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for &v in (roots)[..].iter() {
        (work).push(v);
    }
    while (((work).len() as i64) > 0i64) {
        let mut v: crate::value::Value = (work).pop_nobc();
        if !(crate::source_vm::valid(heap, v)) {
            heap.fault = crate::source_vm::Fault::None;
            return b"a value this job cannot read" as &[u8];
        }
        if (crate::value::is_symbol(v) || crate::value::is_bigint(v)) {
            return b"a symbol or bigint value" as &[u8];
        }
        if (!(crate::value::is_object(v)) || marks[(crate::value::id(v)) as usize]) {
            continue;
        }
        { let _ix2 = (crate::value::id(v)) as usize; let _rhs3 = true; marks[_ix2] = _rhs3; }
        let mut n: crate::source_vm::Node = { let _a4 = ((crate::value::id(v)) as i64); *(crate::source_vm::node(&*(heap), _a4)) };
        if !(crate::source_vm::charge(heap, 1i64)) {
            return b"a value past the work limit" as &[u8];
        }
        if (((n.kind == 3i8) && (!(crate::source_vm::immutable(&n)) || !(crate::source_vm::initialized(&n)))) || (n.kind == 27i8)) {
            return b"a function that captures a variable it may assign" as &[u8];
        }
        if (((crate::value::id(v)) as i64) < floor) {
            if (n.kind == 1i8) {
                return b"a mutable JavaScript object" as &[u8];
            }
            continue;
        }
        if (n.kind == 15i8) {
            return b"an unrealized lazy sequence" as &[u8];
        }
        if (n.kind == 25i8) {
            return b"a bound function (a function with properties, a mutable JavaScript object)" as &[u8];
        }
        if (n.kind == 30i8) {
            return b"a reduced marker" as &[u8];
        }
        if ((n.kind == 32i8) && !(crate::source_vm::immutable(&n))) {
            return b"a deftype instance with mutable fields" as &[u8];
        }
        if (n.kind == 33i8) {
            return b"a compiler initializer slot" as &[u8];
        }
        if crate::regexp_object::shared_regexp_node(&n) {
            { let _pv5 = n.value; (work).push(_pv5) };
            continue;
        }
        if (((n.kind == 0i8) || (n.kind == 1i8)) || (((((n.kind > 12i8) && (n.kind != 17i8)) && (n.kind != 18i8)) && (n.kind != 19i8)) && !(crate::source_vm::shared_struct(n)))) {
            return b"a mutable JavaScript object" as &[u8];
        }
        if !({ let _a6: crate::source_vm::Node = *(&n); crate::source_vm::bare_node(&_a6, &(heap.extras)[..]) }) {
            return if (n.kind == 2i8) {
                b"a function with properties (a mutable JavaScript object)" as &[u8]
            } else { b"a mutable JavaScript object" as &[u8] };
        }
        if ((n.kind == 17i8) || (n.kind == 19i8)) {
            { let _pv7 = ((crate::value::id(v)) as i64); (atoms).push(_pv7) };
        }
        if (n.kind == 2i8) {
            { let _pv8 = ((crate::value::id(v)) as i64); (closures).push(_pv8) };
        }
        { let _pv9 = n.value; (work).push(_pv9) };
        { let _pv10 = n.namespace_value; (work).push(_pv10) };
        { let _pv11 = { let _a12: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a12, &(heap.extras)[..]) }; (work).push(_pv11) };
        if crate::snapshot::has_values(&n) {
            for i in 0u32..(n.count) {
                { let _pv13 = { let _a14 = (((n.start).wrapping_add(i)) as i64); crate::source_vm::slot(&*(heap), _a14) }; (work).push(_pv13) };
            }
        }
    }
    return b"" as &[u8];
}

pub fn make_cells__ref_Heap_ref_vec_CellRow(heap: &mut crate::source_vm::Heap, rows: &mut bbp_rt::ArenaVec<crate::source_vm::CellRow>, atoms: &[i64], failure: &mut i64) -> bool {
    let mut initial: bbp_rt::ArenaVec<Initial> = bbp_rt::ArenaVec::new();
    return make_cells__ref_Heap_ref_vec_CellRow_2(heap, rows, atoms, failure, &mut initial, false);
}

pub fn make_cells__ref_Heap_ref_vec_CellRow_2(heap: &mut crate::source_vm::Heap, rows: &mut bbp_rt::ArenaVec<crate::source_vm::CellRow>, atoms: &[i64], failure: &mut i64, initial: &mut bbp_rt::ArenaVec<Initial>, deferring: bool) -> bool {
    let mut states: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut made: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut realized: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    for &o in (atoms)[..].iter() {
        let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
        if ((n.kind != 17i8) && (n.kind != 19i8)) {
            { let _pv0 = crate::value::js_undefined(); (states).push(_pv0) };
            (made).push(-1i64);
            (realized).push(false);
            continue;
        }
        let mut delay: bool = (n.kind == 19i8);
        let mut done: bool = (delay && !({ let _a1 = n.value; crate::source_vm::truthy(&*(heap), _a1) }));
        let mut a: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 1i64, cell: -1i64, flavor: if delay {
            2i64
        } else { ((n.length) as i64) }, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: 0i64, failed: false, });
        if !(a.ok) {
            *failure = a.error;
            return false;
        }
        { let _pv2 = if delay {
            n.namespace_value
        } else { n.value }; (states).push(_pv2) };
        { let _pv3 = a.cell; (made).push(_pv3) };
        (realized).push(done);
        let mut r: crate::source_vm::Node = n;
        r.kind = 18i8;
        r.function = ((a.cell) as u32);
        r.namespace_value = crate::value::js_null();
        if delay {
            r.length = 2u32;
            r.value = if done {
                crate::value::js_undefined()
            } else { n.value };
        } else {
            r.value = crate::value::js_undefined();
        }
        crate::source_vm::set_node(heap, o, r);
        { let _a4 = a.cell; remember(rows, o, _a4, 0i64) };
    }
    for (_i5, &o) in (atoms)[..].iter().enumerate() {
        let i: i64 = _i5 as i64;
        if (((made[(i) as usize] < 0i64) || (crate::value::is_undefined(states[(i) as usize]) && !(realized[(i) as usize]))) || ((crate::source_vm::node(&*(heap), o).length == 2u32) && !(realized[(i) as usize]))) {
            continue;
        }
        if deferring {
            { let _pv6 = Initial { cell: bbp_rt::idx_nobc(&(made)[..], (i) as usize), state: states[(i) as usize], }; (initial).push(_pv6) };
            continue;
        }
        let mut stored: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let (mut f, mut ok) = { let _a7 = states[(i) as usize]; encode__ref_Heap_cslice_CellRow(heap, &((*rows))[..], _a7, failure, &mut stored) };
        if !(ok) {
            return false;
        }
        let mut a: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 3i64, cell: bbp_rt::idx_nobc(&(made)[..], (i) as usize), flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: bbp_rt::goose_copy(&(f)), holder: 0i64, failed: false, });
        if !(a.ok) {
            *failure = a.error;
            return false;
        }
        remember_stored(rows, &(stored)[..], &(a.value.nodes)[..]);
    }
    return true;
}

pub fn encode__ref_Heap_cslice_CellRow(heap: &mut crate::source_vm::Heap, rows: &[crate::source_vm::CellRow], mut v: crate::value::Value, failure: &mut i64, stored: &mut bbp_rt::ArenaVec<i64>) -> (crate::cell_owner::Flat, bool) {
    let mut none: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let (mut f, mut ok) = encode__ref_Heap_cslice_CellRow_2(heap, rows, v, failure, stored, &(none)[..], -1i64);
    return (bbp_rt::goose_copy(&(f)), ok);
}

pub fn encode__ref_Heap_cslice_CellRow_2(heap: &mut crate::source_vm::Heap, rows: &[crate::source_vm::CellRow], mut v: crate::value::Value, failure: &mut i64, stored: &mut bbp_rt::ArenaVec<i64>, places: &[i64], publication: i64) -> (crate::cell_owner::Flat, bool) {
    if crate::value::is_undefined(v) {
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, true);
    }
    if crate::value::is_null(v) {
        return (crate::cell_owner::Flat { kind: 1i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, true);
    }
    if crate::value::is_bool(v) {
        return (crate::cell_owner::Flat { kind: 2i64, number: if crate::value::flag(v) {
            1.0f64
        } else { 0.0f64 }, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, true);
    }
    if crate::value::is_number(v) {
        return (crate::cell_owner::Flat { kind: 3i64, number: crate::value::num(v), identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, true);
    }
    if crate::value::is_string(v) {
        let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        for &u in (crate::source_vm::utf16(&*(heap), v))[..].iter() {
            { let _pv0 = (((u & 255u16)) as u8); (bytes).push(_pv0) };
            { let _pv1 = (((u).wrapping_shr((8i64) as u32)) as u8); (bytes).push(_pv1) };
        }
        return (crate::cell_owner::Flat { kind: 4i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::from_slice(&(bytes)[..]), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, true);
    }
    if ((crate::value::is_object(v) && crate::source_vm::valid(heap, v)) && ({ let _a2 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(heap), _a2) }.kind == 10i8)) {
        (stored).clear();
        return (keyword_flat(&*(heap), v), true);
    }
    if ((crate::value::is_object(v) && crate::source_vm::valid(heap, v)) && reaches_function(heap, v)) {
        let (mut f, mut ok) = encode_callable(heap, rows, v, failure, stored, places, publication);
        return (bbp_rt::goose_copy(&(f)), ok);
    }
    let mut graph: crate::form_bridge::Graph = crate::form_bridge::Graph { nodes: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), bytes: bbp_rt::ArenaVec::new(), roots: bbp_rt::ArenaVec::new(), omitted: crate::form_bridge::Omitted { nodes: 0i64, children: 0i64, units: 0i64, strings: 0i64, names: 0i64, depth: 0i64, }, };
    let mut c: crate::form_bridge::Control = crate::form_bridge::Control { nodes: 100000i64, depth: 128i64, bytes: 16777216i64, work: 10000000i64, cancel_after: -1i64, visits: 0i64, error: crate::form_bridge::Error::None, cancelled: false, cells: true, spans: false, reserved: 0i64, };
    let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    if (!(crate::value::is_object(v)) || !({ let _a3: [crate::value::Value; 1] = [v]; let _a4 = crate::value::js_undefined(); crate::form_bridge::export_rows(heap, &_a3[..], &mut graph, &mut c, _a4, stored) })) {
        *failure = 5i64;
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    for n in (graph.nodes)[..].iter_mut() {
        n.origin = -1i64;
    }
    if !(crate::form_bridge::encode(&graph, &mut bytes, &mut c)) {
        *failure = 5i64;
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    let mut nodes: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    for (_i6, &row) in (stored)[..].iter().enumerate() {
        let i: i64 = _i6 as i64;
        { let _pv7 = if (row < 0i64) {
            -1i64
        } else if (graph.nodes[(i) as usize].tag == 10i64) {
            cell_identity(((graph.nodes[(i) as usize].number) as i64))
        } else if (crate::value::is_object(heap.global) && crate::realm::empty_form(row)) {
            realm_identity(row)
        } else if (((publication >= 0i64) && (row < ((places).len() as i64))) && (bbp_rt::idx_nobc(&(places)[..], (row) as usize) >= 0i64)) {
            publication_identity(publication, bbp_rt::idx_nobc(&(places)[..], (row) as usize))
        } else { identity_of(rows, row) }; (nodes).push(_pv7) };
    }
    let mut root: i64 = graph.roots[(0i64) as usize];
    return (crate::cell_owner::Flat { kind: 5i64, number: 0.0f64, identity: nodes[(root) as usize], data: bbp_rt::ArenaVec::from_slice(&(bytes)[..]), root: root, nodes: bbp_rt::ArenaVec::from_slice(&(nodes)[..]), }, true);
}

pub fn keyword_flat(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> crate::cell_owner::Flat {
    let mut ns: crate::value::Value = { let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) }.namespace_value;
    let mut name: crate::value::Value = { let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a1) }.value;
    let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    if crate::value::is_string(ns) {
        for &u in (crate::source_vm::utf16(heap, ns))[..].iter() {
            { let _pv2 = (((u & 255u16)) as u8); (bytes).push(_pv2) };
            { let _pv3 = (((u).wrapping_shr((8i64) as u32)) as u8); (bytes).push(_pv3) };
        }
    }
    for &u in (crate::source_vm::utf16(heap, name))[..].iter() {
        { let _pv4 = (((u & 255u16)) as u8); (bytes).push(_pv4) };
        { let _pv5 = (((u).wrapping_shr((8i64) as u32)) as u8); (bytes).push(_pv5) };
    }
    return crate::cell_owner::Flat { kind: 9i64, number: if crate::value::is_string(ns) {
        ((crate::source_vm::str_len(heap, ns)) as f64)
    } else { -1.0f64 }, identity: 0i64, data: bbp_rt::ArenaVec::from_slice(&(bytes)[..]), root: 0i64, nodes: bbp_rt::ArenaVec::new(), };
}

pub fn reaches_function(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    let mut atoms: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut functions: bool = false;
    form_unshareable(heap, &[v], &mut atoms, &mut functions);
    return functions;
}

pub fn encode_callable(heap: &mut crate::source_vm::Heap, rows: &[crate::source_vm::CellRow], mut v: crate::value::Value, failure: &mut i64, stored: &mut bbp_rt::ArenaVec<i64>, places: &[i64], publication: i64) -> (crate::cell_owner::Flat, bool) {
    (stored).clear();
    if ((*cell_base.get_mut()).base <= 0i64) {
        *failure = 4i64;
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(v)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    if (((crate::value::id(v)) as i64) < bbp_rt::idx_nobc(&((*cell_base.get_mut()).ends)[..], (6i64) as usize)) {
        if ((n.kind != 2i8) && (n.kind != 4i8)) {
            *failure = 5i64;
            return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
        }
        return (crate::cell_owner::Flat { kind: 8i64, number: ((crate::value::id(v)) as f64), identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, true);
    }
    let mut c: crate::snapshot::Control = crate::snapshot::Control { bytes: 67108864i64, work: 10000000i64, visited: 0i64, error: crate::snapshot::Error::None, snapshot_bytes: 0i64, copied_bytes: 0i64, validation_peak: 0i64, capture_ns: 0i64, restore_ns: 0i64, };
    let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    if !(crate::callable::encode_cell(&*(heap), cell_base.get(), v, &mut bytes, &mut c, stored)) {
        *failure = 5i64;
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    let mut nodes: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    for &row in (stored)[..].iter() {
        let mut m: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), row));
        { let _pv1 = if (m.kind == 18i8) {
            cell_identity(((m.function) as i64))
        } else if (((publication >= 0i64) && (row < ((places).len() as i64))) && (places[(row) as usize] >= 0i64)) {
            publication_identity(publication, places[(row) as usize])
        } else { identity_of(rows, row) }; (nodes).push(_pv1) };
    }
    return (crate::cell_owner::Flat { kind: 7i64, number: 0.0f64, identity: nodes[(0i64) as usize], data: bbp_rt::ArenaVec::from_slice(&(bytes)[..]), root: 0i64, nodes: bbp_rt::ArenaVec::from_slice(&(nodes)[..]), }, true);
}

pub const fn publication_identity(publication: i64, index: i64) -> i64 {
    return ((4611686018427387904i64).wrapping_add((publication).wrapping_mul(16777216i64))).wrapping_add(index);
}

pub fn identity_of(rows: &[crate::source_vm::CellRow], row: i64) -> i64 {
    for &r in (rows)[..].iter() {
        if (r.count == 1i64) {
            if ((r.row == row) && (r.identity > 0i64)) {
                return r.identity;
            }
        } else if ((row >= r.row) && (row < (r.row).wrapping_add(r.count))) {
            return (r.identity).wrapping_add((row).wrapping_sub(r.row));
        }
    }
    return 0i64;
}

pub fn remember_stored(rows: &mut bbp_rt::ArenaVec<crate::source_vm::CellRow>, stored: &[i64], nodes: &[i64]) {
    for (_i0, &row) in (stored)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if (((((row >= 0i64) && (i < ((nodes).len() as i64))) && (bbp_rt::idx_nobc(&(nodes)[..], (i) as usize) > 0i64)) && !(is_cell_identity(bbp_rt::idx_nobc(&(nodes)[..], (i) as usize)))) && (identity_of(&((*rows))[..], row) == 0i64)) {
            { let _pv1 = crate::source_vm::CellRow { row: row, cell: -1i64, identity: bbp_rt::idx_nobc(&(nodes)[..], (i) as usize), count: 1i64, }; (rows).push(_pv1) };
        }
    }
}

pub fn owner_or_bridge(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, failure: i64) {
    if (failure == 5i64) {
        cell_fail(job, b, b"the value does not encode" as &[u8]);
    } else {
        owner_fail(job, b, failure);
    }
}

pub fn protect(job: &mut crate::source_vm::Job<'_>, closures: &[i64]) {
    for &row in (closures)[..].iter() {
        if crate::source_vm::writable(&*(job), row) {
            { let _pv0 = ((row) as u32); (job.foreign).push(_pv0) };
            { let _pv1 = (((row).wrapping_add(1i64)) as u32); (job.foreign).push(_pv1) };
        }
    }
}

pub fn expected(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> crate::cell_owner::Flat {
    
    if crate::value::is_object(v) {
        let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(v)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
        if ((((crate::value::id(v)) as i64) < bbp_rt::idx_nobc(&((*cell_base.get_mut()).ends)[..], (6i64) as usize)) && ((n.kind == 2i8) || (n.kind == 4i8))) {
            return crate::cell_owner::Flat { kind: 8i64, number: ((crate::value::id(v)) as f64), identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), };
        }
        if (n.kind == 10i8) {
            return keyword_flat(&*(job.heap), v);
        }
        return crate::cell_owner::Flat { kind: 5i64, number: 0.0f64, identity: if (n.kind == 18i8) {
            cell_identity(((n.function) as i64))
        } else { { let _a1 = ((crate::value::id(v)) as i64); known_identity(&*(job.heap), &(job.cell_rows)[..], _a1) } }, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), };
    }
    let mut failure: i64 = 0i64;
    let mut stored: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let (mut f, mut ok) = encode__ref_Heap_cslice_CellRow(job.heap, &(job.cell_rows)[..], v, &mut failure, &mut stored);
    return f;
}

pub fn known_identity(heap: &crate::source_vm::Heap, rows: &[crate::source_vm::CellRow], row: i64) -> i64 {
    return if (crate::value::is_object(heap.global) && crate::realm::empty_form(row)) {
        realm_identity(row)
    } else { identity_of(rows, row) };
}

pub fn delay_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut d: crate::value::Value = crate::realm::arg(args, 0i64);
    match b {
        crate::realm::Builtin::Delay => {
            return { let _a0 = crate::source_vm::Node { kind: 19i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: d, namespace_value: crate::realm::arg(args, 1i64), }; crate::source_vm::allocate(job.heap, _a0) };
        },
        crate::realm::Builtin::IsDelay => {
            return crate::value::boolean(is_delay(job.heap, d));
        },
        crate::realm::Builtin::Force => {
            return if is_delay(job.heap, d) {
                delay_now(job, b, d)
            } else { d };
        },
        crate::realm::Builtin::Realized => {
            if !(is_delay(job.heap, d)) {
                return crate::realm::unsupported_step(job, b, b"a value that is not a delay" as &[u8]);
            }
            let mut n: crate::source_vm::Node = { let _a1 = ((crate::value::id(d)) as i64); *(crate::source_vm::node(&*(job.heap), _a1)) };
            if (n.kind == 19i8) {
                return crate::value::boolean(!({ let _a2 = n.value; crate::source_vm::truthy(&*(job.heap), _a2) }));
            }
            let mut a: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 2i64, cell: ((n.function) as i64), flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: 0i64, failed: false, });
            if !(a.ok) {
                return { let _a3 = a.error; owner_fail(job, b, _a3) };
            }
            return crate::value::boolean(((a.state == 2i64) || (a.state == 3i64)));
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return crate::value::js_undefined();
        },
    }
}

pub fn constructible(heap: &mut crate::source_vm::Heap, mut f: crate::value::Value) -> bool {
    return (((crate::source_vm::valid(heap, f) && crate::value::is_object(f)) && ({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(heap), _a0) }.kind == 4i8)) && ({ let _a1 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(heap), _a1) } == crate::realm::Builtin::Delay));
}

pub fn swap_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut r: crate::value::Value = crate::value::js_undefined();
    if (frame.pc == 0i64) {
        let mut old: crate::value::Value = { let _a0 = frame.input; load(job, b, _a0) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        job.frames[(at) as usize].output = old;
        let (mut value, mut done) = swap_call(job, at, b);
        if !(done) {
            return;
        }
        r = value;
    } else {
        r = (job.operands).pop_checked();
    }
    loop {
        if ((job.heap.fault != crate::source_vm::Fault::None) || swap_commit(job, at, b, r)) {
            return;
        }
        let (mut value, mut done) = swap_call(job, at, b);
        if !(done) {
            return;
        }
        r = value;
    }
}

pub fn swap_call(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> (crate::value::Value, bool) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut args: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::from_slice(&[frame.output]);
    (args).append_slice(&(&(job.operands)[(frame.operand_base) as usize..((frame.operand_base).wrapping_add(frame.argument_count)) as usize])[..]);
    if ({ let _a0 = ((crate::value::id(frame.callee)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 4i8) {
        let mut cb: crate::realm::Builtin = { let _a1 = ((crate::value::id(frame.callee)) as i64); crate::realm::builtin_of(&*(job.heap), _a1) };
        if ((cb == crate::realm::Builtin::Gensym) && (job.gensym_next > 0i64)) {
            return (crate::source_vm::gensym(job, &(args)[..]), true);
        }
        if { let _a2 = frame.callee; let _a3 = crate::value::js_null(); crate::coerce::coerces(&*(job.heap), _a2, _a3, &(args)[..], false) } {
            job.frames[(at) as usize].pc = 1i64;
            { let _a4 = frame.callee; let _a5 = crate::value::js_null(); let _a6 = ((job.operands).len() as i64); let _a7 = crate::value::js_undefined(); crate::coerce::start_coerce(job, _a4, _a5, &(args)[..], _a6, false, _a7) };
            return (crate::value::js_undefined(), false);
        }
        if forces(job.heap, cb, &(args)[..]) {
            job.frames[(at) as usize].pc = 1i64;
            { let _a8 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); let _a9 = ((job.operands).len() as i64); start_force(job, cb, _a8, _a9) };
            return (crate::value::js_undefined(), false);
        }
        if crate::array_callbacks::native_builtin(cb) {
            job.frames[(at) as usize].pc = 1i64;
            { let _a10 = crate::value::js_null(); let _a11 = ((job.operands).len() as i64); crate::array_callbacks::native_start(job, cb, _a10, &(args)[..], _a11) };
            return (crate::value::js_undefined(), false);
        }
        if ((crate::realm::effect_builtin(cb) || (cb == crate::realm::Builtin::Mapv)) || (cb == crate::realm::Builtin::MapSeq)) {
            crate::realm::unsupported_step(job, b, b"a host-effect or mapv built-in function" as &[u8]);
            return (crate::value::js_undefined(), false);
        }
        return ({ let _a12 = frame.callee; let _a13 = crate::value::js_null(); crate::proxy::call_plain(job, _a12, _a13, &(args)[..]) }, true);
    }
    job.frames[(at) as usize].pc = 1i64;
    if { let _a14 = frame.callee; crate::function_calls::is_bound(&*(job.heap), _a14) } {
        { let _a15 = frame.callee; let _a16 = crate::value::js_null(); let _a17 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, _a15, _a16, &(args)[..], _a17, false) };
        return (crate::value::js_undefined(), false);
    }
    { let _a18 = frame.callee; let _a19 = crate::value::js_null(); let _a20 = ((job.operands).len() as i64); let _a21 = crate::value::js_undefined(); crate::source_vm::push_frame(job, _a18, _a19, &(args)[..], false, _a20, _a21) };
    return (crate::value::js_undefined(), false);
}

pub fn swap_commit(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut r: crate::value::Value) -> bool {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut a: crate::value::Value = frame.input;
    let mut old: crate::value::Value = frame.output;
    if ({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 17i8) {
        if !({ let _a1 = ((crate::value::id(a)) as i64); crate::source_vm::writable(&*(job), _a1) }) {
            { let _a2 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a2, b"an atom's state" as &[u8]) };
            return true;
        }
        old = { let _a3 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.value;
        { let _a4 = ((crate::value::id(a)) as i64); crate::source_vm::node_mut(job.heap, _a4) }.value = r;
    } else {
        let mut stored: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        let (mut f, mut ok) = store_value(job, b, r, &mut stored);
        if !(ok) {
            return true;
        }
        let mut answer: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 4i64, cell: (({ let _a5 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.function) as i64), flavor: 0i64, expected: { let _a6 = frame.output; expected(job, _a6) }, value: bbp_rt::goose_copy(&(f)), holder: 0i64, failed: false, });
        if (!(answer.ok) && (answer.error != 0i64)) {
            { let _a7 = answer.error; owner_fail(job, b, _a7) };
            return true;
        }
        if !(answer.ok) {
            let mut current: crate::value::Value = decode(job, b, &answer.value);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return true;
            }
            job.frames[(at) as usize].output = current;
            return false;
        }
        remember_stored(&mut job.cell_rows, &(stored)[..], &(answer.value.nodes)[..]);
    }
    let mut result: crate::value::Value = if (b == crate::realm::Builtin::SwapVals) {
        { let _a8: [crate::value::Value; 2] = [old, r]; let _a9 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(job.heap, 6i64, &_a8[..], _a9) }
    } else { r };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::finish_native(job, frame, result);
    }
    return true;
}

pub fn force_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut d: crate::value::Value = frame.input;
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(d)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
    if (frame.pc == 3i64) {
        (job.operands).pop_checked();
        job.frames[(at) as usize].pc = 0i64;
        return;
    }
    if (frame.pc == 1i64) {
        let mut r: crate::value::Value = (job.operands).pop_checked();
        if (n.kind == 19i8) {
            if !({ let _a1 = ((crate::value::id(d)) as i64); crate::source_vm::writable(&*(job), _a1) }) {
                { let _a2 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a2, b"a delay's state" as &[u8]) };
                return;
            }
            { let _a3 = ((crate::value::id(d)) as i64); crate::source_vm::node_mut(job.heap, _a3) }.value = crate::value::js_null();
            { let _a4 = ((crate::value::id(d)) as i64); crate::source_vm::node_mut(job.heap, _a4) }.namespace_value = r;
            crate::source_vm::finish_native(job, frame, r);
            return;
        }
        let mut h: i64 = (((job.handlers).len() as i64)).wrapping_sub(1i64);
        if (((h < 0i64) || (job.handlers[(h) as usize].frame != at)) || (job.handlers[(h) as usize].kind != crate::source_vm::HandlerKind::Catch)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        (job.handlers).pop_nobc();
        if settle(job, b, frame, r, false) {
            crate::source_vm::finish_native(job, frame, r);
        }
        return;
    }
    if (frame.pc == 2i64) {
        let mut e: crate::value::Value = (job.operands).pop_checked();
        if settle(job, b, frame, e, true) {
            crate::source_vm::raise(job, e, frame);
        }
        return;
    }
    if (n.kind == 19i8) {
        if !({ let _a5 = n.value; crate::source_vm::truthy(&*(job.heap), _a5) }) {
            { let _a6 = n.namespace_value; crate::source_vm::finish_native(job, frame, _a6) };
            return;
        }
        { let _a7 = n.value; force_call(job, at, b, _a7) };
        return;
    }
    let mut cell: i64 = ((n.function) as i64);
    if (job.cell_holder <= 0i64) {
        let mut a: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 2i64, cell: cell, flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: 0i64, failed: false, });
        if !(a.ok) {
            { let _a8 = a.error; owner_fail(job, b, _a8) };
            return;
        }
        if (a.state == 2i64) {
            let mut v: crate::value::Value = decode(job, b, &a.value);
            if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::source_vm::finish_native(job, frame, v);
            }
            return;
        }
        if (a.state == 3i64) {
            let mut e: crate::value::Value = decode(job, b, &a.value);
            if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::source_vm::raise(job, e, frame);
            }
            return;
        }
        cell_fail(job, b, b"a pending delay forced outside a macro expansion" as &[u8]);
        return;
    }
    let mut a: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 5i64, cell: cell, flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: job.cell_holder, failed: false, });
    if !(a.ok) {
        { let _a9 = a.error; owner_fail(job, b, _a9) };
        return;
    }
    if (a.state == 2i64) {
        let mut v: crate::value::Value = decode(job, b, &a.value);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::finish_native(job, frame, v);
        }
        return;
    }
    if (a.state == 3i64) {
        let mut e: crate::value::Value = decode(job, b, &a.value);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::raise(job, e, frame);
        }
        return;
    }
    if (a.state == 4i64) {
        job.frames[(at) as usize].pc = 3i64;
        { let _a10: [crate::value::Value; 2] = [crate::value::number(((cell) as f64)), crate::value::number(((a.epoch) as f64))]; let _a11 = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize); crate::source_vm::request_effect(job, 10i64, &_a10[..], _a11) };
        return;
    }
    job.claims = (job.claims).wrapping_add(1i64);
    if !({ let _a12 = n.value; crate::array_callbacks::callable(&*(job.heap), _a12) }) {
        crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 7i64, cell: cell, flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: job.cell_holder, failed: false, });
        job.claims = (job.claims).wrapping_sub(1i64);
        cell_fail(job, b, b"a delay whose function this job does not hold" as &[u8]);
        return;
    }
    { let _a13 = crate::source_vm::HandlerKind::Catch; crate::source_vm::push_handler(job, at, _a13, 2i64) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    { let _a14 = n.value; force_call(job, at, b, _a14) };
}

pub fn settle(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut frame: crate::source_vm::Frame, mut v: crate::value::Value, failed: bool) -> bool {
    
    let mut cell: i64 = (({ let _a0 = ((crate::value::id(frame.input)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.function) as i64);
    let mut stored: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let (mut f, mut ok) = settled_value(job, b, v, failed, &mut stored);
    if ok {
        let mut a: crate::cell_owner::Answer = crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 6i64, cell: cell, flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: bbp_rt::goose_copy(&(f)), holder: job.cell_holder, failed: failed, });
        if a.ok {
            job.claims = (job.claims).wrapping_sub(1i64);
            remember_stored(&mut job.cell_rows, &(stored)[..], &(a.value.nodes)[..]);
            if ((a.value.kind == 6i64) && ({ let _a1 = ((crate::value::id(v)) as i64); identity_of(&(job.cell_rows)[..], _a1) } == 0i64)) {
                { let _pv2 = crate::source_vm::CellRow { row: ((crate::value::id(v)) as i64), cell: -1i64, identity: a.value.identity, count: 1i64, }; (job.cell_rows).push(_pv2) };
            }
            return true;
        }
        { let _a3 = a.error; owner_fail(job, b, _a3) };
    }
    crate::cell_owner::exchange(crate::cell_owner::Request { slot: -1i64, op: 7i64, cell: cell, flavor: 0i64, expected: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, value: crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, holder: job.cell_holder, failed: false, });
    job.claims = (job.claims).wrapping_sub(1i64);
    return false;
}

pub fn settled_value(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut v: crate::value::Value, failed: bool, stored: &mut bbp_rt::ArenaVec<i64>) -> (crate::cell_owner::Flat, bool) {
    if failed {
        let (mut e, mut error) = error_flat(job.heap, &(job.cell_rows)[..], v);
        if error {
            return (bbp_rt::goose_copy(&(e)), true);
        }
    }
    let (mut f, mut ok) = store_value(job, b, v, stored);
    return (bbp_rt::goose_copy(&(f)), ok);
}

pub fn error_flat(heap: &mut crate::source_vm::Heap, rows: &[crate::source_vm::CellRow], mut e: crate::value::Value) -> (crate::cell_owner::Flat, bool) {
    if (!(crate::value::is_object(e)) || ({ let _a0 = ((crate::value::id(e)) as i64); crate::source_vm::node(&*(heap), _a0) }.kind != 13i8)) {
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    let mut n: crate::source_vm::Node = { let _a1 = ((crate::value::id(e)) as i64); *(crate::source_vm::node(&*(heap), _a1)) };
    let mut t: i64 = -1i64;
    for i in 0i64..(8i64) {
        if ({ let _a2: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a2, &(heap.extras)[..]) } == crate::value::object(crate::realm::error_prototype_row(i))) {
            t = i;
        }
    }
    if (t < 0i64) {
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    let (mut message, mut found) = { let _a3 = crate::source_vm::key_named(heap, b"message" as &[u8]); crate::source_vm::own_property(heap, e, _a3) };
    if (heap.fault != crate::source_vm::Fault::None) {
        heap.fault = crate::source_vm::Fault::None;
        return (crate::cell_owner::Flat { kind: 0i64, number: 0.0f64, identity: 0i64, data: bbp_rt::ArenaVec::new(), root: 0i64, nodes: bbp_rt::ArenaVec::new(), }, false);
    }
    let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    if (found && crate::value::is_string(message)) {
        for &u in (crate::source_vm::utf16(&*(heap), message))[..].iter() {
            { let _pv4 = (((u & 255u16)) as u8); (bytes).push(_pv4) };
            { let _pv5 = (((u).wrapping_shr((8i64) as u32)) as u8); (bytes).push(_pv5) };
        }
    }
    let mut split: i64 = 0i64;
    if ((n.function != 0u32) && crate::value::is_string(n.value)) {
        split = (((bytes).len() as i64)).wrapping_add(1i64);
        for &u in ({ let _a6 = n.value; crate::source_vm::utf16(&*(heap), _a6) })[..].iter() {
            { let _pv7 = (((u & 255u16)) as u8); (bytes).push(_pv7) };
            { let _pv8 = (((u).wrapping_shr((8i64) as u32)) as u8); (bytes).push(_pv8) };
        }
    }
    let mut number: f64 = ((((t).wrapping_add(if (found && crate::value::is_string(message)) {
        0i64
    } else { 8i64 })).wrapping_add((16i64).wrapping_mul(split))) as f64);
    return (crate::cell_owner::Flat { kind: 6i64, number: number, identity: { let _a9 = ((crate::value::id(e)) as i64); identity_of(rows, _a9) }, data: bbp_rt::ArenaVec::from_slice(&(bytes)[..]), root: ((n.function) as i64), nodes: bbp_rt::ArenaVec::new(), }, true);
}

pub fn force_call(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut f: crate::value::Value) {
    
    if !(crate::array_callbacks::callable(&*(job.heap), f)) {
        crate::realm::type_error(job, b"not a function" as &[u8]);
        return;
    }
    job.frames[(at) as usize].pc = 1i64;
    if ({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 4i8) {
        let mut cb: crate::realm::Builtin = { let _a1 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(job.heap), _a1) };
        if ((((crate::array_callbacks::native_builtin(cb) || crate::realm::effect_builtin(cb)) || (cb == crate::realm::Builtin::Mapv)) || (cb == crate::realm::Builtin::MapSeq)) || (cb == crate::realm::Builtin::Gensym)) {
            crate::realm::unsupported_step(job, b, b"a host-effect or native-frame built-in as a delay's function" as &[u8]);
            return;
        }
        let mut v: crate::value::Value = { let _a2 = crate::value::js_null(); crate::proxy::call_plain(job, f, _a2, &[]) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            (job.operands).push(v);
        }
        return;
    }
    if crate::function_calls::is_bound(&*(job.heap), f) {
        { let _a3 = crate::value::js_null(); let _a4 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, f, _a3, &[], _a4, false) };
        return;
    }
    { let _a5 = crate::value::js_null(); let _a6 = ((job.operands).len() as i64); let _a7 = crate::value::js_undefined(); crate::source_vm::push_frame(job, f, _a5, &[], false, _a6, _a7) };
}

