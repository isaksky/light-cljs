// Emitted from crates/big-boy-pants-js/src/prototypes.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn prototype_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    match b {
        crate::realm::Builtin::ObjectGetPrototypeOf => {
            return { let _a0 = crate::realm::arg(args, 0i64); prototype_of_value(job, b, _a0, b"not an object" as &[u8]) };
        },
        crate::realm::Builtin::ReflectGetPrototypeOf => {
            let mut target: crate::value::Value = crate::realm::arg(args, 0i64);
            if !(crate::value::is_object(target)) {
                return crate::realm::type_error(job, b"Reflect.getPrototypeOf: the target is not an object" as &[u8]);
            }
            return prototype_of_object(job, b, target);
        },
        crate::realm::Builtin::ObjectSetPrototypeOf => {
            let mut o: crate::value::Value = crate::realm::arg(args, 0i64);
            let mut proto: crate::value::Value = crate::realm::arg(args, 1i64);
            if (crate::value::tag(o) <= 1i64) {
                return crate::realm::type_error(job, b"Object.setPrototypeOf called on null or undefined" as &[u8]);
            }
            if !(prototype_value(proto)) {
                return crate::realm::type_error(job, b"Object prototype may only be an Object or null" as &[u8]);
            }
            if !(crate::value::is_object(o)) {
                return o;
            }
            if set_prototype_of(job, b, o, proto) {
                return o;
            }
            if (job.heap.fault == crate::source_vm::Fault::None) {
                { let _a1 = ((crate::value::id(o)) as i64); crate::source_vm::prototype_type_error(job, _a1, proto) };
            }
            return crate::value::js_undefined();
        },
        crate::realm::Builtin::ReflectSetPrototypeOf => {
            let mut target: crate::value::Value = crate::realm::arg(args, 0i64);
            let mut proto: crate::value::Value = crate::realm::arg(args, 1i64);
            if !(crate::value::is_object(target)) {
                return crate::realm::type_error(job, b"Reflect.setPrototypeOf: the target is not an object" as &[u8]);
            }
            if !(prototype_value(proto)) {
                return crate::realm::type_error(job, b"Object prototype may only be an Object or null" as &[u8]);
            }
            let mut ok: bool = set_prototype_of(job, b, target, proto);
            return if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::value::boolean(ok)
            } else { crate::value::js_undefined() };
        },
        crate::realm::Builtin::ObjectPrototypeIsPrototypeOf => {
            let mut v: crate::value::Value = crate::realm::arg(args, 0i64);
            if !(crate::value::is_object(v)) {
                return crate::value::boolean(false);
            }
            if (crate::value::tag(receiver) <= 1i64) {
                return crate::realm::type_error(job, b"cannot convert to object" as &[u8]);
            }
            if (!(crate::source_vm::valid(job.heap, v)) || !(crate::source_vm::valid(job.heap, receiver))) {
                return crate::value::js_undefined();
            }
            let mut target: i64 = if crate::value::is_object(receiver) {
                ((crate::value::id(receiver)) as i64)
            } else { -1i64 };
            loop {
                v = prototype_of_object(job, b, v);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return crate::value::js_undefined();
                }
                if !(crate::value::is_object(v)) {
                    return crate::value::boolean(false);
                }
                if (((crate::value::id(v)) as i64) == target) {
                    return crate::value::boolean(true);
                }
                if !(crate::source_vm::charge(job.heap, 1i64)) {
                    return crate::value::js_undefined();
                }
            }
        },
        crate::realm::Builtin::ObjectPrototypeProtoGetter => {
            return prototype_of_value(job, b, receiver, b"cannot convert to object" as &[u8]);
        },
        crate::realm::Builtin::ObjectPrototypeProtoSetter => {
            let mut proto: crate::value::Value = crate::realm::arg(args, 0i64);
            if (crate::value::tag(receiver) <= 1i64) {
                return crate::realm::type_error(job, b"not an object" as &[u8]);
            }
            if (!(prototype_value(proto)) || !(crate::value::is_object(receiver))) {
                return crate::value::js_undefined();
            }
            if (!(set_prototype_of(job, b, receiver, proto)) && (job.heap.fault == crate::source_vm::Fault::None)) {
                { let _a2 = ((crate::value::id(receiver)) as i64); crate::source_vm::prototype_type_error(job, _a2, proto) };
            }
            return crate::value::js_undefined();
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return crate::value::js_undefined();
        },
    }
}

pub fn prototype_of_value(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut v: crate::value::Value, message: &[u8]) -> crate::value::Value {
    
    if (crate::value::tag(v) <= 1i64) {
        return crate::realm::type_error(job, message);
    }
    if !(crate::value::is_object(v)) {
        let mut p: crate::value::Value = crate::realm::primitive_prototype(v);
        return if crate::value::is_object(p) {
            p
        } else { crate::realm::unsupported_step(job, b, b"Symbol and BigInt prototypes" as &[u8]) };
    }
    return prototype_of_object(job, b, v);
}

pub fn prototype_of_object(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut o: crate::value::Value) -> crate::value::Value {
    
    if !(crate::source_vm::valid(job.heap, o)) {
        return crate::value::js_undefined();
    }
    let mut kind: i8 = { let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind;
    if (kind == 24i8) {
        crate::proxy::proxy_fault(job.heap, 0i64);
        return crate::value::js_undefined();
    }
    if !(crate::integrity::integrity_kind(((kind) as i64))) {
        return crate::realm::unsupported_step(job, b, b"a runtime form" as &[u8]);
    }
    return { let _a1 = ((crate::value::id(o)) as i64); crate::realm::prototype(&*(job.heap), _a1) };
}

#[inline(always)]
pub fn prototype_value(mut v: crate::value::Value) -> bool {
    return (crate::value::is_object(v) || crate::value::is_null(v));
}

pub fn set_prototype_of(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut o: crate::value::Value, mut proto: crate::value::Value) -> bool {
    
    if (!(crate::source_vm::valid(job.heap, o)) || !(crate::source_vm::valid(job.heap, proto))) {
        return false;
    }
    let mut kind: i8 = { let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind;
    if ((kind != 24i8) && !(crate::integrity::integrity_kind(((kind) as i64)))) {
        crate::realm::unsupported_step(job, b, b"a light-cljs runtime value" as &[u8]);
        return false;
    }
    return crate::source_vm::set_prototype(job, o, proto);
}

#[inline(always)]
pub fn prototype_native(mut b: crate::realm::Builtin) -> bool {
    return ((((b == crate::realm::Builtin::ObjectCreate) || (b == crate::realm::Builtin::ObjectGetPrototypeOf)) || (b == crate::realm::Builtin::ReflectGetPrototypeOf)) || (b == crate::realm::Builtin::ObjectPrototypeProtoGetter));
}

pub fn start_prototype(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    if (b == crate::realm::Builtin::ObjectCreate) {
        start_create(job, args, base);
        return;
    }
    let mut v: crate::value::Value = if (b == crate::realm::Builtin::ObjectPrototypeProtoGetter) {
        receiver
    } else { crate::realm::arg(args, 0i64) };
    if crate::proxy::is_proxy(&*(job.heap), v) {
        if (((job.frames).len() as i64) >= job.heap.limits.frames) {
            job.heap.fault = crate::source_vm::Fault::StackLimit;
            return;
        }
        (job.operands).truncate_checked((base) as usize);
        { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: v, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Proxy { method: 0u8, }, }; (job.frames).push(_pv0) };
        return;
    }
    let mut r: crate::value::Value = prototype_builtin(job, b, receiver, args);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.operands).truncate_checked((base) as usize);
        (job.operands).push(r);
    }
}

pub fn start_create(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value], base: i64) {
    
    let mut proto: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut properties: crate::value::Value = crate::realm::arg(args, 1i64);
    if !(prototype_value(proto)) {
        crate::realm::type_error(job, b"Object prototype may only be an Object or null" as &[u8]);
        return;
    }
    if (!(crate::source_vm::valid(job.heap, proto)) || !(crate::source_vm::valid(job.heap, properties))) {
        return;
    }
    let mut default: bool = ((crate::value::is_object(job.heap.global) && crate::value::is_object(proto)) && (((crate::value::id(proto)) as i64) == crate::realm::object_prototype_row()));
    let mut o: crate::value::Value = { let _a0 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::compact_link(if default {
        crate::value::js_hole()
    } else { proto })); crate::source_vm::allocate(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_undefined(properties) {
        (job.operands).truncate_checked((base) as usize);
        (job.operands).push(o);
        return;
    }
    let mut forwarded: [crate::value::Value; 2] = [o, properties];
    { let _a1 = crate::realm::Builtin::ObjectDefineProperties; crate::descriptors::start_descriptor(job, _a1, &(forwarded)[..], base) };
}

