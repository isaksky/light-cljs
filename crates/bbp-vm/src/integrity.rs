// Emitted from crates/big-boy-pants-js/src/integrity.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const fn integrity_kind(kind: i64) -> bool {
    return ((((((((((((((((kind == 0i64) || (kind == 1i64)) || (kind == 2i64)) || (kind == 4i64)) || (kind == 13i64)) || (kind == 14i64)) || (kind == 20i64)) || (kind == 21i64)) || (kind == 22i64)) || (kind == 23i64)) || (kind == 34i64)) || (kind == 35i64)) || (kind == 36i64)) || (kind == 38i64)) || (kind == 37i64)) || (kind == 25i64));
}

pub fn integrity_walks(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::ObjectSeal | crate::realm::Builtin::ObjectFreeze | crate::realm::Builtin::ObjectIsSealed | crate::realm::Builtin::ObjectIsFrozen => true,
        _ => false,
    };
}

#[inline(always)]
pub fn integrity_tests(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::ObjectIsSealed) || (b == crate::realm::Builtin::ObjectIsFrozen));
}

pub fn integrity_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut target: crate::value::Value) -> crate::value::Value {
    
    if !(crate::value::is_object(target)) {
        return match b {
            crate::realm::Builtin::ObjectIsExtensible => crate::value::boolean(false),
            crate::realm::Builtin::ObjectIsSealed | crate::realm::Builtin::ObjectIsFrozen => crate::value::boolean(true),
            crate::realm::Builtin::ReflectIsExtensible => crate::realm::type_error(job, b"Reflect.isExtensible: the target is not an object" as &[u8]),
            crate::realm::Builtin::ReflectPreventExtensions => crate::realm::type_error(job, b"Reflect.preventExtensions: the target is not an object" as &[u8]),
            _ => target,
        };
    }
    if !(crate::source_vm::valid(job.heap, target)) {
        return crate::value::js_undefined();
    }
    let mut ok: bool = false;
    match b {
        crate::realm::Builtin::ObjectIsExtensible | crate::realm::Builtin::ReflectIsExtensible => if integrity_target(job, b, target, 10i64) {
            ok = !(crate::source_vm::non_extensible({ let _a0 = ((crate::value::id(target)) as i64); crate::source_vm::node(&*(job.heap), _a0) }));
        },
        crate::realm::Builtin::ObjectPreventExtensions | crate::realm::Builtin::ReflectPreventExtensions => {
            ok = prevent_extensions(job, b, target);
        },
        crate::realm::Builtin::ObjectSeal => {
            ok = set_integrity(job, b, target, false);
        },
        crate::realm::Builtin::ObjectFreeze => {
            ok = set_integrity(job, b, target, true);
        },
        crate::realm::Builtin::ObjectIsSealed => {
            ok = test_integrity(job, b, target, false);
        },
        crate::realm::Builtin::ObjectIsFrozen => {
            ok = test_integrity(job, b, target, true);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    return match b {
        crate::realm::Builtin::ObjectPreventExtensions | crate::realm::Builtin::ObjectSeal | crate::realm::Builtin::ObjectFreeze => target,
        _ => crate::value::boolean(ok),
    };
}

pub fn integrity_target(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut object: crate::value::Value, method: i64) -> bool {
    
    let mut kind: i8 = { let _a0 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind;
    if (kind == 24i8) {
        crate::proxy::proxy_fault(job.heap, method);
        return false;
    }
    if !(integrity_kind(((kind) as i64))) {
        crate::realm::unsupported_step(job, b, b"a light-cljs runtime value" as &[u8]);
        return false;
    }
    return true;
}

pub fn prevent_extensions(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut object: crate::value::Value) -> bool {
    
    let mut o: i64 = ((crate::value::id(object)) as i64);
    if !(integrity_target(job, b, object, 11i64)) {
        return false;
    }
    if crate::source_vm::non_extensible(crate::source_vm::node(&*(job.heap), o)) {
        return true;
    }
    if !(crate::source_vm::writable(&*(job), o)) {
        { let _a0 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a0, b"extensibility" as &[u8]) };
        return false;
    }
    { let _a1 = crate::value::js_undefined(); crate::source_vm::prepare_function(job, object, _a1, true) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    crate::source_vm::set_flag(crate::source_vm::node_mut(job.heap, o), 4u8, true);
    crate::source_vm::note_proto_write(job.heap, o);
    return true;
}

pub fn set_integrity(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut object: crate::value::Value, frozen: bool) -> bool {
    
    let mut o: i64 = ((crate::value::id(object)) as i64);
    if !(integrity_target(job, b, object, 11i64)) {
        return false;
    }
    if crate::regexp_object::shared_regexp_node(crate::source_vm::node(&*(job.heap), o)) {
        if frozen {
            crate::realm::type_error(job, crate::regexp_object::shared_writable_message());
            return false;
        }
        return true;
    }
    if !(crate::source_vm::writable(&*(job), o)) {
        if (test_integrity(job, b, object, frozen) || (job.heap.fault != crate::source_vm::Fault::None)) {
            return (job.heap.fault == crate::source_vm::Fault::None);
        }
        { let _a0 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a0, b"integrity level" as &[u8]) };
        return false;
    }
    if !(prevent_extensions(job, b, object)) {
        return false;
    }
    let mut kind: i8 = crate::source_vm::node(&*(job.heap), o).kind;
    if (crate::source_vm::element_kind(((kind) as i64)) && (crate::source_vm::run_count(crate::source_vm::node(&*(job.heap), o)) > 0u32)) {
        if frozen {
            let mut n: i64 = mapped_count(&*(job.heap), o);
            for i in 0i64..(n) {
                let mut c: i64 = crate::source_vm::mapped_cell_of(&*(job.heap), o, i);
                if (c < 0i64) {
                    continue;
                }
                let mut v: crate::value::Value = crate::source_vm::mapped_value(job.heap, o, i, c);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return false;
                }
                crate::source_vm::unmap(job.heap, o, i, c, v);
            }
        }
        let mut count: i64 = ((crate::source_vm::node(&*(job.heap), o).count) as i64);
        if !(crate::source_vm::charge(job.heap, count)) {
            return false;
        }
        for i in 0i64..(count) {
            let mut v: crate::value::Value = { let _a1 = (((crate::source_vm::node(&*(job.heap), o).start) as i64)).wrapping_add(i); crate::source_vm::slot(&*(job.heap), _a1) };
            if crate::value::is_hole(v) {
                continue;
            }
            let mut k: crate::value::Value = crate::source_vm::index_key(job.heap, i);
            if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a2 = crate::source_vm::restricted(crate::source_vm::attrs_data(), false, frozen); crate::source_vm::add_own(job.heap, o, k, v, _a2) })) {
                if (job.heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::memory(job.heap);
                }
                return false;
            }
            { let _a3 = (((crate::source_vm::node(&*(job.heap), o).start) as i64)).wrapping_add(i); let _a4 = crate::source_vm::hole(); crate::source_vm::set_slot(job.heap, _a3, _a4) };
            let mut c: i64 = crate::source_vm::mapped_cell_of(&*(job.heap), o, i);
            if (c >= 0i64) {
                crate::source_vm::node_mut(job.heap, c).namespace_value = k;
            }
        }
    }
    if crate::source_vm::initialized(crate::source_vm::node(&*(job.heap), o)) {
        let mut count: i64 = ((crate::source_vm::key_count(crate::source_vm::node(&*(job.heap), o))) as i64);
        if !(crate::source_vm::charge(job.heap, count)) {
            return false;
        }
        for i in 0i64..(count) {
            let mut p: crate::source_vm::Property = crate::source_vm::dict_at(&*(job.heap), o, i);
            p.attrs = crate::source_vm::restricted(p.attrs, crate::value::is_accessor(p.value), frozen);
            crate::source_vm::set_dict_at(job.heap, o, i, p);
        }
        if (kind == 1i8) {
            crate::source_vm::node_mut(job.heap, o).function = (crate::source_vm::node(&*(job.heap), o).function | 2u32);
        }
    } else {
        if ((crate::source_vm::key_count(crate::source_vm::node(&*(job.heap), o)) > 0u32) && !(crate::source_vm::restrict_shape(job.heap, o, frozen))) {
            if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::source_vm::memory(job.heap);
            }
            return false;
        }
        if (kind == 1i8) {
            crate::source_vm::node_mut(job.heap, o).function = ((crate::source_vm::node(&*(job.heap), o).function | 4u32) | if frozen {
                8u32
            } else { 0u32 });
        }
    }
    if ((kind == 1i8) && frozen) {
        crate::source_vm::node_mut(job.heap, o).function = (crate::source_vm::node(&*(job.heap), o).function | 1u32);
    }
    if (kind == 1i8) {
        crate::source_vm::note_proto_write(job.heap, o);
    }
    return true;
}

pub fn test_integrity(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut object: crate::value::Value, frozen: bool) -> bool {
    
    if (!(integrity_target(job, b, object, 10i64)) || !(crate::source_vm::non_extensible({ let _a0 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(job.heap), _a0) }))) {
        return false;
    }
    let mut keys: bbp_rt::ArenaVec<crate::source_vm::OwnKey> = bbp_rt::ArenaVec::new();
    if !(crate::source_vm::own_property_keys(job.heap, object, &mut keys)) {
        return false;
    }
    for &e in (keys)[..].iter() {
        if (((e.attrs & crate::source_vm::attr_configurable()) != 0u8) || (frozen && ((e.attrs & crate::source_vm::attr_writable()) != 0u8))) {
            return false;
        }
    }
    return true;
}

pub fn mapped_count(heap: &crate::source_vm::Heap, o: i64) -> i64 {
    let n: crate::source_vm::Node = *(crate::source_vm::node(heap, o));
    return if ((n.kind == 14i8) && crate::value::is_object(n.namespace_value)) {
        (({ let _a0 = ((crate::value::id(n.namespace_value)) as i64); crate::source_vm::node(heap, _a0) }.count) as i64)
    } else { 0i64 };
}

pub fn start_integrity(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value], base: i64) {
    
    let mut o: crate::value::Value = crate::realm::arg(args, 0i64);
    if !(crate::proxy::is_proxy(&*(job.heap), o)) {
        let mut r: crate::value::Value = integrity_builtin(job, b, o);
        crate::object_statics::statics_plain(job, base, r);
        return;
    }
    let mut tests: bool = integrity_tests(b);
    { let _a0 = if tests {
        23i64
    } else { 22i64 }; let _a1 = crate::value::js_undefined(); crate::object_statics::statics_frame(job, b, base, _a0, o, _a1) };
    { let _a2 = if tests {
        10i64
    } else { 11i64 }; let _a3 = crate::value::js_undefined(); let _a4 = crate::value::js_undefined(); let _a5 = crate::value::js_undefined(); let _a6 = ((job.operands).len() as i64); crate::proxy::proxy_push(job, _a2, o, _a3, _a4, _a5, 0i64, _a6) };
}

pub fn is_extensible(heap: &mut crate::source_vm::Heap, mut object: crate::value::Value) -> bool {
    let mut kind: i8 = { let _a0 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(heap), _a0) }.kind;
    if (kind == 24i8) {
        crate::proxy::proxy_fault(heap, 10i64);
        return false;
    }
    if !(integrity_kind(((kind) as i64))) {
        if (heap.fault == crate::source_vm::Fault::None) {
            heap.fault = crate::source_vm::Fault::UnsupportedOperand;
        }
        return false;
    }
    return !(crate::source_vm::non_extensible({ let _a1 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(heap), _a1) }));
}

pub fn integrity_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut v: crate::value::Value = (job.operands).pop_checked();
    if !({ let _a0 = frame.input; crate::proxy::is_proxy(&*(job.heap), _a0) }) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    match frame.pc {
        22i64 => {
            if !(crate::source_vm::truthy(&*(job.heap), v)) {
                crate::realm::type_error(job, b"proxy preventExtensions handler returned false" as &[u8]);
                return;
            }
            integrity_keys(job, at);
        },
        23i64 => {
            if crate::source_vm::truthy(&*(job.heap), v) {
                { let _a1 = crate::value::boolean(false); crate::source_vm::finish_native(job, frame, _a1) };
                return;
            }
            integrity_keys(job, at);
        },
        1i64 => {
            if (!(crate::value::is_object(v)) || ({ let _a2 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind != 16i8)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            job.frames[(at) as usize].callee = v;
            job.frames[(at) as usize].index = 0i64;
            integrity_next(job, at, b);
        },
        2i64 => {
            integrity_descriptor(job, at, b, v);
        },
        24i64 => {
            if !(crate::source_vm::truthy(&*(job.heap), v)) {
                { let _a3 = crate::source_vm::Fault::TypeError; let _a4 = integrity_key(&*(job.heap), frame); crate::source_vm::named_error(job, _a3, b"cannot redefine property '" as &[u8], _a4, b"'" as &[u8]) };
                return;
            }
            integrity_next(job, at, b);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn integrity_keys(job: &mut crate::source_vm::Job<'_>, at: i64) {
    job.frames[(at) as usize].pc = 1i64;
    { let _a0 = job.frames[(at) as usize].input; let _a1 = crate::value::js_undefined(); crate::object_statics::push_proxy(job, 1i64, _a0, _a1) };
}

pub fn integrity_next(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut i: i64 = frame.index;
    if (i >= ((crate::source_vm::key_count({ let _a0 = ((crate::value::id(frame.callee)) as i64); crate::source_vm::node(&*(job.heap), _a0) })) as i64)) {
        { let _a1 = if integrity_tests(b) {
            crate::value::boolean(true)
        } else { frame.input }; crate::source_vm::finish_native(job, frame, _a1) };
        return;
    }
    if !(crate::source_vm::charge(job.heap, 1i64)) {
        return;
    }
    { let _ix2 = (at) as usize; let _rhs3 = (i).wrapping_add(1i64); job.frames[_ix2].index = _rhs3; }
    let mut k: crate::value::Value = { let _a4 = ((({ let _a5 = ((crate::value::id(frame.callee)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.keys) as i64)).wrapping_add(i); crate::source_vm::property_row(&*(job.heap), _a4) }.key;
    if (b == crate::realm::Builtin::ObjectSeal) {
        integrity_define(job, at, k, false);
        return;
    }
    job.frames[(at) as usize].pc = 2i64;
    { let _a6 = frame.input; crate::object_statics::push_proxy(job, 2i64, _a6, k) };
}

pub fn integrity_define(job: &mut crate::source_vm::Job<'_>, at: i64, mut k: crate::value::Value, read_only: bool) {
    
    let mut d: crate::value::Value = crate::proxy::new_descriptor(job.heap);
    if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a0 = crate::value::boolean(false); crate::proxy::set_field(job.heap, d, 1i64, _a0) })) {
        return;
    }
    if (read_only && !({ let _a1 = crate::value::boolean(false); crate::proxy::set_field(job.heap, d, 3i64, _a1) })) {
        return;
    }
    job.frames[(at) as usize].pc = 24i64;
    { let _a2 = job.frames[(at) as usize].input; let _a3 = crate::value::js_undefined(); let _a4 = ((job.operands).len() as i64); crate::proxy::proxy_push(job, 7i64, _a2, k, _a3, d, 0i64, _a4) };
}

pub fn integrity_descriptor(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut d: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    if crate::value::is_undefined(d) {
        integrity_next(job, at, b);
        return;
    }
    if (!(crate::value::is_object(d)) || ({ let _a0 = ((crate::value::id(d)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 16i8)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut accessor: bool = (crate::proxy::has_field(job.heap, d, 4i64) || crate::proxy::has_field(job.heap, d, 5i64));
    if integrity_tests(b) {
        let mut open: bool = (crate::proxy::flag_field(job.heap, d, 1i64) || (((b == crate::realm::Builtin::ObjectIsFrozen) && !(accessor)) && crate::proxy::flag_field(job.heap, d, 3i64)));
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if open {
            { let _a1 = crate::value::boolean(false); crate::source_vm::finish_native(job, frame, _a1) };
            return;
        }
        integrity_next(job, at, b);
        return;
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        { let _a2 = integrity_key(&*(job.heap), frame); let _a3 = !(accessor); integrity_define(job, at, _a2, _a3) };
    }
}

pub fn integrity_key(heap: &crate::source_vm::Heap, mut frame: crate::source_vm::Frame) -> crate::value::Value {
    return { let _a0 = (((({ let _a1 = ((crate::value::id(frame.callee)) as i64); crate::source_vm::node(heap, _a1) }.keys) as i64)).wrapping_add(frame.index)).wrapping_sub(1i64); crate::source_vm::property_row(heap, _a0) }.key;
}

