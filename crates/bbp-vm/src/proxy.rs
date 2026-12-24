// Emitted from crates/big-boy-pants-js/src/proxy.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const key_list__Listed: i64 = 0i64;
pub const key_list__Pending: i64 = 1i64;
pub const proxy_method__GetPrototypeOf: i64 = 0i64;
pub const proxy_method__OwnPropertyKeys: i64 = 1i64;
pub const proxy_method__GetOwnProperty: i64 = 2i64;
pub const proxy_method__Get: i64 = 3i64;
pub const proxy_method__Set: i64 = 4i64;
pub const proxy_method__HasProperty: i64 = 5i64;
pub const proxy_method__Delete: i64 = 6i64;
pub const proxy_method__DefineOwnProperty: i64 = 7i64;
pub const proxy_method__Call: i64 = 8i64;
pub const proxy_method__Construct: i64 = 9i64;
pub const proxy_method__IsExtensible: i64 = 10i64;
pub const proxy_method__PreventExtensions: i64 = 11i64;
pub const proxy_method__SetPrototypeOf: i64 = 12i64;
pub const PROXY_METHODS: [crate::realm::Name; 13] = [
    crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[GetPrototypeOf]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[OwnPropertyKeys]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[GetOwnProperty]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[Get]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[Set]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[HasProperty]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[Delete]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[DefineOwnProperty]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[Call]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[Construct]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[IsExtensible]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[PreventExtensions]]"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"[[SetPrototypeOf]]"), }
];
pub const TRAP_NAMES: [crate::realm::Name; 13] = [
    crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"getPrototypeOf"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"ownKeys"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"getOwnPropertyDescriptor"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"get"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"set"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"has"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"deleteProperty"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"defineProperty"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"apply"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"construct"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"isExtensible"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"preventExtensions"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"setPrototypeOf"), }
];
pub const proxy_pc__Descriptor: i64 = 6i64;
pub const proxy_pc__Accessor: i64 = 7i64;
pub const proxy_pc__Length: i64 = 9i64;
pub const proxy_pc__ReceiverOwn: i64 = 10i64;
pub const proxy_pc__ReceiverDefine: i64 = 11i64;
pub const proxy_pc__TargetExtensible: i64 = 12i64;
pub const proxy_pc__TargetPrototype: i64 = 13i64;
pub const proxy_pc__TargetKeys: i64 = 14i64;
pub const proxy_pc__TargetKey: i64 = 15i64;
pub const answer__Boolean: i64 = 0i64;
pub const answer__Throws: i64 = 1i64;
pub const answer__Object: i64 = 2i64;
pub const answer__Nothing: i64 = 3i64;
pub const field__Enumerable: i64 = 0i64;
pub const field__Configurable: i64 = 1i64;
pub const field__Value: i64 = 2i64;
pub const field__Writable: i64 = 3i64;
pub const field__Get: i64 = 4i64;
pub const field__Set: i64 = 5i64;
pub const FIELD_NAMES: [crate::realm::Name; 6] = [crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"enumerable"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"configurable"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"value"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"writable"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"get"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_copy_slice(b"set"), }];
pub const FROM_ORDER: [i64; 6] = [2i64, 3i64, 4i64, 5i64, 0i64, 1i64];

pub fn proxy_call(job: &mut crate::source_vm::Job<'_>, mut p: crate::value::Value, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64, constructs: bool) -> bool {
    
    if !(is_proxy(&*(job.heap), p)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    if (constructs && !(crate::function_calls::is_constructor(&*(job.heap), p))) {
        crate::realm::type_error(job, b"not a constructor" as &[u8]);
        return false;
    }
    if (!(constructs) && !(proxy_callable(&*(job.heap), p))) {
        crate::realm::type_error(job, b"not a function" as &[u8]);
        return false;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return false;
    }
    if !({ let _a0 = ((args).len() as i64); crate::source_vm::charge(job.heap, _a0) }) {
        return false;
    }
    let mut list: crate::value::Value = { let _a1 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    for (_i2, &v) in (args)[..].iter().enumerate() {
        let i: i64 = _i2 as i64;
        if !(crate::source_vm::set_element(job.heap, list, i, v)) {
            return false;
        }
    }
    return { let _a3 = if constructs {
        9i64
    } else { 8i64 }; let _a4 = crate::value::js_undefined(); proxy_push(job, _a3, p, list, receiver, _a4, 0i64, base) };
}

#[inline(always)]
pub fn is_proxy(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return (crate::value::is_object(v) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) }.kind == 24i8));
}

pub fn proxy_callable(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    let mut t: crate::value::Value = v;
    while is_proxy(heap, t) {
        t = { let _a0 = ((crate::value::id(t)) as i64); crate::source_vm::node(heap, _a0) }.value;
    }
    return (crate::value::is_object(t) && ((({ let _a1 = ((crate::value::id(t)) as i64); crate::source_vm::node(heap, _a1) }.kind == 2i8) || ({ let _a2 = ((crate::value::id(t)) as i64); crate::source_vm::node(heap, _a2) }.kind == 4i8)) || ({ let _a3 = ((crate::value::id(t)) as i64); crate::source_vm::node(heap, _a3) }.kind == 25i8)));
}

pub fn proxy_push(job: &mut crate::source_vm::Job<'_>, method: i64, mut p: crate::value::Value, mut k: crate::value::Value, mut receiver: crate::value::Value, mut value: crate::value::Value, mode: i64, base: i64) -> bool {
    
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return false;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: value, receiver: receiver, argument_count: 0i64, input: p, output: k, index: mode, native: crate::source_vm::Native::Proxy { method: ((method) as u8), }, }; (job.frames).push(_pv0) };
    return true;
}

pub fn proxy_detail(job: &mut crate::source_vm::Job<'_>) {
    (job.detail).clear();
    for &c in (b"Proxy: " as &[u8])[..].iter() {
        (job.detail).push(((c) as u16));
    }
    {
        let mut _fi0: usize = 0;
        while _fi0 < (PROXY_METHODS[(job.heap.proxy_method) as usize].text).len() {
            let _cur1 = _fi0; _fi0 += 1;
            let c: u8 = (PROXY_METHODS[(job.heap.proxy_method) as usize].text)[_cur1];
            (job.detail).push(((c) as u16));
        }
    }
}

pub fn proxy_fault(heap: &mut crate::source_vm::Heap, method: i64) {
    if (heap.fault == crate::source_vm::Fault::None) {
        heap.fault = crate::source_vm::Fault::UnsupportedOperand;
        heap.proxy_method = method;
    }
}

pub fn proxy_hit(heap: &mut crate::source_vm::Heap, mut at: crate::value::Value, mut k: crate::value::Value) -> bool {
    if (((heap.fault != crate::source_vm::Fault::UnsupportedOperand) || (heap.proxy_method != 2i64)) || !(is_proxy(&*(heap), at))) {
        return false;
    }
    heap.fault = crate::source_vm::Fault::None;
    heap.proxy_method = -1i64;
    heap.proxy_at = at;
    heap.proxy_key = k;
    return true;
}

#[inline(always)]
pub fn is_hit(heap: &crate::source_vm::Heap, mut g: crate::value::Value) -> bool {
    return (((crate::value::is_object(g) && crate::value::is_object(heap.proxy_at)) && (crate::value::id(g) == crate::value::id(heap.proxy_at))) && ({ let _a0 = ((crate::value::id(g)) as i64); crate::source_vm::node(heap, _a0) }.kind == 24i8));
}

pub fn proxy_get(job: &mut crate::source_vm::Job<'_>, mut p: crate::value::Value, mut receiver: crate::value::Value) {
    let (mut x, mut k) = take_proxy(job.heap);
    if (!(is_proxy(&*(job.heap), p)) || !((crate::value::is_string(k) || crate::value::is_symbol(k)))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if job.inline_calls {
        let mut v: crate::value::Value = crate::compiler_registry::root_proxy_value(job, p, k);
        if (!(crate::value::is_hole(v)) && (job.heap.fault == crate::source_vm::Fault::None)) {
            (job.operands).push(v);
            return;
        }
    }
    { let _a0 = crate::value::js_undefined(); proxy_start(job, 3i64, p, k, receiver, _a0, false) };
}

pub fn take_proxy(heap: &mut crate::source_vm::Heap) -> (crate::value::Value, crate::value::Value) {
    let mut p: crate::value::Value = heap.proxy_at;
    let mut k: crate::value::Value = heap.proxy_key;
    if ((heap.fault == crate::source_vm::Fault::UnsupportedOperand) && (heap.proxy_method >= 0i64)) {
        heap.fault = crate::source_vm::Fault::None;
        heap.proxy_method = -1i64;
    }
    heap.proxy_at = crate::value::js_undefined();
    heap.proxy_key = crate::value::js_undefined();
    return (p, k);
}

pub fn proxy_start(job: &mut crate::source_vm::Job<'_>, method: i64, mut p: crate::value::Value, mut k: crate::value::Value, mut receiver: crate::value::Value, mut value: crate::value::Value, throws: bool) {
    { let _a0 = if throws {
        1i64
    } else { 0i64 }; let _a1 = ((job.operands).len() as i64); proxy_push(job, method, p, k, receiver, value, _a0, _a1) };
}

pub fn proxy_relabel(heap: &mut crate::source_vm::Heap, mut at: crate::value::Value, method: i64, mut k: crate::value::Value) {
    if (((heap.fault == crate::source_vm::Fault::UnsupportedOperand) && (heap.proxy_method == 2i64)) && is_proxy(&*(heap), at)) {
        heap.proxy_method = method;
        heap.proxy_at = at;
        heap.proxy_key = k;
    }
}

pub fn is_array_value(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> bool {
    
    let mut t: crate::value::Value = v;
    while is_proxy(&*(job.heap), t) {
        if revoked(&*(job.heap), t) {
            crate::realm::type_error(job, b"revoked proxy" as &[u8]);
            return false;
        }
        t = { let _a0 = ((crate::value::id(t)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value;
    }
    return (crate::value::is_object(t) && ({ let _a1 = ((crate::value::id(t)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.kind == 1i8));
}

#[inline(always)]
pub fn revoked(heap: &crate::source_vm::Heap, mut p: crate::value::Value) -> bool {
    return crate::source_vm::initialized({ let _a0 = ((crate::value::id(p)) as i64); crate::source_vm::node(heap, _a0) });
}

pub fn proxy_revocable(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut p: crate::value::Value = construct_proxy(job, args);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut revoke: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: crate::realm::code(crate::realm::Builtin::ProxyRevoke), length: 0u32, start: 0u32, count: 0u32, value: p, namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) };
    let mut o: crate::value::Value = { let _a1 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut kp: crate::value::Value = crate::source_vm::key_named(job.heap, b"proxy" as &[u8]);
    let mut kr: crate::value::Value = crate::source_vm::key_named(job.heap, b"revoke" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (!({ let _a2 = ((crate::value::id(o)) as i64); let _a3 = crate::source_vm::attrs_data(); crate::source_vm::add_own(job.heap, _a2, kp, p, _a3) }) || !({ let _a4 = ((crate::value::id(o)) as i64); let _a5 = crate::source_vm::attrs_data(); crate::source_vm::add_own(job.heap, _a4, kr, revoke, _a5) })) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::memory(job.heap);
        }
        return crate::value::js_undefined();
    }
    return o;
}

pub fn construct_proxy(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    let mut target: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut handler: crate::value::Value = crate::realm::arg(args, 1i64);
    if (!(crate::value::is_object(target)) || !(crate::value::is_object(handler))) {
        return crate::realm::type_error(job, b"Proxy: target and handler must be objects" as &[u8]);
    }
    return { let _a0 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 24i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: target, namespace_value: handler, }, crate::source_vm::NodeLink::Null); crate::source_vm::allocate(job.heap, _a0) };
}

pub fn proxy_reach(heap: &mut crate::source_vm::Heap, mut p: crate::value::Value, method: i64, mut k: crate::value::Value) {
    if (heap.fault == crate::source_vm::Fault::None) {
        proxy_fault(heap, method);
        heap.proxy_at = p;
        heap.proxy_key = k;
    }
}

pub fn field_of(heap: &mut crate::source_vm::Heap, mut d: crate::value::Value, f: i64) -> (crate::value::Value, bool) {
    let mut k: crate::value::Value = crate::source_vm::key_named(heap, &(FIELD_NAMES[(f) as usize].text)[..]);
    if (heap.fault != crate::source_vm::Fault::None) {
        return (crate::value::js_undefined(), false);
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(d)) as i64); crate::source_vm::node(&*(heap), _a0) });
    for i in 0u32..(crate::source_vm::key_count(&n)) {
        let r: crate::source_vm::Property = *({ let _a1 = (((n.keys).wrapping_add(i)) as i64); crate::source_vm::property_row(&*(heap), _a1) });
        if (crate::source_vm::key_word(r.key) == crate::source_vm::key_word(k)) {
            return (r.value, true);
        }
    }
    return (crate::value::js_undefined(), false);
}

pub fn new_descriptor(heap: &mut crate::source_vm::Heap) -> crate::value::Value {
    let mut at: i64 = crate::source_vm::add_properties(heap, 6i64);
    if (at < 0i64) {
        return crate::value::js_undefined();
    }
    let mut v: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 16i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: ((at) as u32), function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a0) };
    if crate::value::is_object(v) {
        { let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::set_capacity(heap, _a1, 6i64) };
    }
    return v;
}

pub fn descriptor_fields(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, phase: i64) -> bool {
    
    while (job.frames[(at) as usize].index < 6i64) {
        let mut r: crate::value::Value = job.frames[(at) as usize].receiver;
        let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, &(FIELD_NAMES[(job.frames[(at) as usize].index) as usize].text)[..]);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        let mut has: bool = crate::source_vm::has_property(job.heap, r, k);
        if proxy_pending(&*(job.heap), 5i64) {
            { let _ix0 = (at) as usize; let _rhs1 = descriptor_presence(phase); job.frames[_ix0].pc = _rhs1; }
            { let _a2 = crate::value::js_undefined(); let _a3 = crate::value::js_undefined(); proxy_take(job, 5i64, _a2, _a3, false) };
            return false;
        }
        if ((job.heap.fault != crate::source_vm::Fault::None) || !(descriptor_present(job, at, b, phase, has))) {
            return false;
        }
    }
    return true;
}

pub fn proxy_pending(heap: &crate::source_vm::Heap, method: i64) -> bool {
    return ((((heap.fault == crate::source_vm::Fault::UnsupportedOperand) && (heap.proxy_method == method)) && crate::value::is_object(heap.proxy_at)) && { let _a0 = heap.proxy_at; is_proxy(heap, _a0) });
}

#[inline(always)]
pub const fn descriptor_presence(phase: i64) -> i64 {
    return if (phase == 5i64) {
        8i64
    } else { (phase).wrapping_add(1i64) };
}

pub fn proxy_take(job: &mut crate::source_vm::Job<'_>, method: i64, mut receiver: crate::value::Value, mut value: crate::value::Value, throws: bool) {
    let (mut p, mut k) = take_proxy(job.heap);
    proxy_start(job, method, p, k, receiver, value, throws);
}

pub fn descriptor_present(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, phase: i64, has: bool) -> bool {
    
    if (job.frames[(at) as usize].index >= 6i64) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    if !(has) {
        job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
        return true;
    }
    let mut r: crate::value::Value = job.frames[(at) as usize].receiver;
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, &(FIELD_NAMES[(job.frames[(at) as usize].index) as usize].text)[..]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, r, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = phase;
        crate::array_callbacks::run_getter(job, b, getter, r);
        return false;
    }
    return descriptor_field(job, at, v, b);
}

pub fn descriptor_field(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value, mut b: crate::realm::Builtin) -> bool {
    
    let mut f: i64 = job.frames[(at) as usize].index;
    let mut x: crate::value::Value = v;
    if (((f == 0i64) || (f == 1i64)) || (f == 3i64)) {
        x = crate::value::boolean(crate::source_vm::truthy(&*(job.heap), v));
    } else if ((((f == 4i64) || (f == 5i64)) && !(crate::value::is_undefined(v))) && !(proxy_callable(&*(job.heap), v))) {
        let mut proxy: bool = (b == crate::realm::Builtin::Proxy);
        { let _a0 = if (f == 4i64) {
            if proxy {
                b"Proxy: a descriptor's getter is not a function" as &[u8]
            } else { b"Getter must be a function" as &[u8] }
        } else if proxy {
            b"Proxy: a descriptor's setter is not a function" as &[u8]
        } else { b"Setter must be a function" as &[u8] }; crate::realm::type_error(job, _a0) };
        return false;
    }
    if !({ let _a1 = job.frames[(at) as usize].callee; set_field(job.heap, _a1, f, x) }) {
        return false;
    }
    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
    return true;
}

pub fn set_field(heap: &mut crate::source_vm::Heap, mut d: crate::value::Value, f: i64, mut v: crate::value::Value) -> bool {
    let mut k: crate::value::Value = crate::source_vm::key_named(heap, &(FIELD_NAMES[(f) as usize].text)[..]);
    if (heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let mut o: i64 = ((crate::value::id(d)) as i64);
    let mut keys: i64 = ((crate::source_vm::node(&*(heap), o).keys) as i64);
    let mut count: i64 = ((crate::source_vm::key_count(crate::source_vm::node(&*(heap), o))) as i64);
    for i in 0i64..(count) {
        if (crate::source_vm::key_word({ let _a0 = (keys).wrapping_add(i); crate::source_vm::property_row(&*(heap), _a0) }.key) == crate::source_vm::key_word(k)) {
            { let _a1 = (keys).wrapping_add(i); crate::source_vm::property_mut(heap, _a1) }.value = v;
            return true;
        }
    }
    if (count >= (({ let _a2: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o)); crate::source_vm::key_capacity(&_a2, &(heap.extras)[..]) }) as i64)) {
        heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    { let _a3 = (keys).wrapping_add(count); let _a4 = crate::source_vm::Property { key: k, value: v, attrs: 0u8, }; crate::source_vm::set_property_row(heap, _a3, _a4) };
    crate::source_vm::node_mut(heap, o).shape_or_count = (((count).wrapping_add(1i64)) as u32);
    return true;
}

pub fn descriptor_valid(job: &mut crate::source_vm::Job<'_>, mut d: crate::value::Value, mut b: crate::realm::Builtin) -> bool {
    
    let mut accessor: bool = (has_field(job.heap, d, 4i64) || has_field(job.heap, d, 5i64));
    if (accessor && (has_field(job.heap, d, 2i64) || has_field(job.heap, d, 3i64))) {
        { let _a0 = if (b == crate::realm::Builtin::Proxy) {
            b"Proxy: a descriptor with both accessor and data fields" as &[u8]
        } else { b"Invalid property descriptor. Cannot both specify accessors and a value or writable attribute" as &[u8] }; crate::realm::type_error(job, _a0) };
        return false;
    }
    return (job.heap.fault == crate::source_vm::Fault::None);
}

pub fn has_field(heap: &mut crate::source_vm::Heap, mut d: crate::value::Value, f: i64) -> bool {
    let (mut v, mut found) = field_of(heap, d, f);
    return found;
}

pub fn proxy_set_receiver(job: &mut crate::source_vm::Job<'_>, mut k: crate::value::Value, mut v: crate::value::Value, throws: bool) {
    let (mut r, mut x) = take_proxy(job.heap);
    if !({ let _a0 = if throws {
        1i64
    } else { 0i64 }; let _a1 = ((job.operands).len() as i64); proxy_push(job, 4i64, r, k, r, v, _a0, _a1) }) {
        return;
    }
    { let _a2 = (((job.frames).len() as i64)).wrapping_sub(1i64); proxy_receiver_define(job, _a2) };
}

pub fn proxy_receiver_define(job: &mut crate::source_vm::Job<'_>, at: i64) {
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    if !({ let _a0 = frame.receiver; is_proxy(&*(job.heap), _a0) }) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    job.frames[(at) as usize].pc = 10i64;
    { let _a1 = frame.receiver; let _a2 = frame.output; let _a3 = crate::value::js_undefined(); let _a4 = crate::value::js_undefined(); proxy_start(job, 2i64, _a1, _a2, _a3, _a4, false) };
}

pub fn proxy_conditional(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::ObjectIsExtensible | crate::realm::Builtin::ReflectIsExtensible | crate::realm::Builtin::ObjectPreventExtensions | crate::realm::Builtin::ReflectPreventExtensions | crate::realm::Builtin::ObjectSetPrototypeOf | crate::realm::Builtin::ReflectSetPrototypeOf | crate::realm::Builtin::ObjectPrototypeProtoSetter | crate::realm::Builtin::ObjectPrototypeIsPrototypeOf => true,
        _ => false,
    };
}

pub fn start_proxy_conditional(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    if (b == crate::realm::Builtin::ObjectPrototypeIsPrototypeOf) {
        { let _a0 = crate::realm::arg(args, 0i64); crate::source_vm::start_is_prototype_of(job, receiver, _a0, base) };
        return;
    }
    let mut setter: bool = (b == crate::realm::Builtin::ObjectPrototypeProtoSetter);
    let mut target: crate::value::Value = if setter {
        receiver
    } else { crate::realm::arg(args, 0i64) };
    let mut value: crate::value::Value = if setter {
        crate::realm::arg(args, 0i64)
    } else { crate::realm::arg(args, 1i64) };
    let mut r: crate::value::Value = crate::value::js_undefined();
    if !(is_proxy(&*(job.heap), target)) {
        r = { let _a1 = ((crate::realm::code(b)) as i64); crate::realm::call_builtin(job, _a1, receiver, args) };
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(is_proxy(&*(job.heap), target)) {
        (job.operands).truncate_checked((base) as usize);
        crate::source_vm::deliver(job, r);
        return;
    }
    let mut method: i64 = 10i64;
    let mut mode: i64 = 0i64;
    if ((b == crate::realm::Builtin::ObjectPreventExtensions) || (b == crate::realm::Builtin::ReflectPreventExtensions)) {
        method = 11i64;
        if (b == crate::realm::Builtin::ObjectPreventExtensions) {
            mode = 2i64;
        }
    } else if (((b == crate::realm::Builtin::ObjectSetPrototypeOf) || (b == crate::realm::Builtin::ReflectSetPrototypeOf)) || setter) {
        if !(crate::prototypes::prototype_value(value)) {
            if setter {
                (job.operands).truncate_checked((base) as usize);
                { let _a2 = crate::value::js_undefined(); crate::source_vm::deliver(job, _a2) };
                return;
            }
            crate::realm::type_error(job, b"Object prototype may only be an Object or null" as &[u8]);
            return;
        }
        method = 12i64;
        mode = if setter {
            3i64
        } else if (b == crate::realm::Builtin::ObjectSetPrototypeOf) {
            2i64
        } else { 0i64 };
    }
    (job.operands).truncate_checked((base) as usize);
    { let _a3 = crate::value::js_undefined(); proxy_push(job, method, target, _a3, target, value, mode, base) };
}

pub fn call_plain(job: &mut crate::source_vm::Job<'_>, mut f: crate::value::Value, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    if ({ let _a0 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(job.heap), _a0) } == crate::realm::Builtin::ProxyRevoke) {
        return proxy_revoke(job, f);
    }
    return { let _a1 = (({ let _a2 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.function) as i64); crate::realm::call_builtin(job, _a1, receiver, args) };
}

pub fn proxy_revoke(job: &mut crate::source_vm::Job<'_>, mut f: crate::value::Value) -> crate::value::Value {
    
    if (!(crate::value::is_object(f)) || ({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 4i8)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    let mut p: crate::value::Value = { let _a1 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value;
    if !(crate::value::is_object(p)) {
        return crate::value::js_undefined();
    }
    if !(is_proxy(&*(job.heap), p)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    if (!({ let _a2 = ((crate::value::id(f)) as i64); crate::source_vm::writable(&*(job), _a2) }) || !({ let _a3 = ((crate::value::id(p)) as i64); crate::source_vm::writable(&*(job), _a3) })) {
        { let _a4 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a4, b"a proxy's revocation" as &[u8]) };
        return crate::value::js_undefined();
    }
    crate::source_vm::set_flag({ let _a5 = ((crate::value::id(p)) as i64); crate::source_vm::node_mut(job.heap, _a5) }, 1u8, true);
    { let _a6 = ((crate::value::id(p)) as i64); crate::source_vm::note_proto_write(job.heap, _a6) };
    { let _a7 = ((crate::value::id(f)) as i64); crate::source_vm::node_mut(job.heap, _a7) }.value = crate::value::js_null();
    return crate::value::js_undefined();
}

pub fn flag_field(heap: &mut crate::source_vm::Heap, mut d: crate::value::Value, f: i64) -> bool {
    let (mut v, mut found) = field_of(heap, d, f);
    return (found && crate::value::flag(v));
}

pub fn for_in_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut o: i64 = ((crate::value::id(frame.input)) as i64);
    let mut v: crate::value::Value = (job.operands).pop_checked();
    let n: crate::source_vm::Node = *(crate::source_vm::node(&*(job.heap), o));
    let mut walking: bool = ({ let _a0 = n.value; is_proxy(&*(job.heap), _a0) } && if (frame.pc == 1i64) {
        (n.function == 1u32)
    } else if (frame.pc == 2i64) {
        (((n.function == 0u32) && (n.start < n.length)) && (n.length <= crate::source_vm::key_count(&n)))
    } else { ((n.function == 0u32) && (n.length == crate::source_vm::key_count(&n))) });
    if !(walking) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    match frame.pc {
        1i64 => {
            if (!(crate::value::is_object(v)) || ({ let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.kind != 16i8)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            let mut keys: bbp_rt::ArenaVec<crate::source_vm::OwnKey> = bbp_rt::ArenaVec::new();
            for i in 0u32..(crate::source_vm::key_count({ let _a2 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a2) })) {
                { let _pv3 = crate::source_vm::OwnKey { key: { let _a4 = ((({ let _a5 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.keys).wrapping_add(i)) as i64); crate::source_vm::property_row(&*(job.heap), _a4) }.key, attrs: crate::source_vm::attr_enumerable(), index: -1i64, }; (keys).push(_pv3) };
            }
            if !(crate::source_vm::list_append(job.heap, o, &(keys)[..], false)) {
                return;
            }
            crate::source_vm::node_mut(job.heap, o).function = 0u32;
        },
        2i64 => {
            let mut row: i64 = ((((crate::source_vm::node(&*(job.heap), o).keys).wrapping_add(crate::source_vm::node(&*(job.heap), o).length)).wrapping_sub(1u32)) as i64);
            if crate::value::is_undefined(v) {
                crate::source_vm::property_mut(job.heap, row).value = crate::value::js_null();
            } else if flag_field(job.heap, v, 0i64) {
                { let _a6 = crate::source_vm::property_row(&*(job.heap), row).key; crate::source_vm::for_in_yield(job, at, _a6, true) };
                return;
            }
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
        },
        3i64 => if !(crate::source_vm::for_in_enter(job, at, o, v)) {
            return;
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        },
    }
    crate::source_vm::for_in_walk(job, at, o);
}

pub fn for_in_proxy(job: &mut crate::source_vm::Job<'_>, at: i64, o: i64, phase: i64, method: i64, mut p: crate::value::Value, mut k: crate::value::Value) {
    if (at >= 0i64) {
        job.frames[(at) as usize].pc = phase;
    } else {
        if (((job.frames).len() as i64) >= job.heap.limits.frames) {
            job.heap.fault = crate::source_vm::Fault::StackLimit;
            return;
        }
        { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: phase, local_base: ((job.locals).len() as i64), operand_base: ((job.operands).len() as i64), callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: crate::value::object(o), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::ForIn, }; (job.frames).push(_pv0) };
    }
    { let _a1 = crate::value::js_undefined(); let _a2 = crate::value::js_undefined(); proxy_start(job, method, p, k, _a1, _a2, false) };
}

pub fn proxy_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, method: i64) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    match frame.pc {
        0i64 => {
            proxy_trap(job, at, method);
        },
        1i64 => {
            let mut trap: crate::value::Value = (job.operands).pop_checked();
            proxy_with_trap(job, at, method, trap);
        },
        2i64 => {
            let mut r: crate::value::Value = (job.operands).pop_checked();
            if (method == 1i64) {
                own_keys_result(job, at, r);
            } else if (method == 2i64) {
                descriptor_result(job, at, r);
            } else if (method == 0i64) {
                prototype_result(job, at, r);
            } else if (method == 8i64) {
                crate::source_vm::finish_native(job, frame, r);
            } else if (method == 9i64) {
                if !(crate::value::is_object(r)) {
                    crate::realm::type_error(job, b"Proxy: the construct trap result is not an object" as &[u8]);
                    return;
                }
                crate::source_vm::finish_native(job, frame, r);
            } else if ((method == 10i64) || (method == 11i64)) {
                { let _a0 = crate::source_vm::truthy(&*(job.heap), r); extensible_result(job, at, method, _a0) };
            } else if (method == 12i64) {
                { let _a1 = crate::source_vm::truthy(&*(job.heap), r); set_prototype_result(job, at, _a1) };
            } else {
                property_result(job, at, method, r);
            }
        },
        3i64 => {
            let (mut len, mut done) = { let _a2 = crate::realm::Builtin::Proxy; crate::array_methods::length_value(job, _a2) };
            if !(done) {
                return;
            }
            { let _ix3 = (at) as usize; let _rhs4 = ((len) as i64); job.frames[_ix3].argument_count = _rhs4; }
            own_keys_elements(job, at);
        },
        4i64 => if { let _a5 = (job.operands).pop_checked(); own_keys_element(job, at, _a5) } {
            own_keys_elements(job, at);
        },
        5i64 => if ({ let _a6 = (job.operands).pop_checked(); let _a7 = crate::realm::Builtin::Proxy; descriptor_field(job, at, _a6, _a7) } && { let _a8 = crate::realm::Builtin::Proxy; descriptor_fields(job, at, _a8, 5i64) }) {
            descriptor_done(job, at);
        },
        6i64 => {
            let mut d: crate::value::Value = (job.operands).pop_checked();
            if (method == 2i64) {
                descriptor_target(job, at, d);
            } else {
                property_invariants(job, at, method, d);
            }
        },
        7i64 => {
            let mut v: crate::value::Value = (job.operands).pop_checked();
            { let _a9 = if (method == 3i64) {
                v
            } else { crate::value::boolean(true) }; crate::source_vm::finish_native(job, frame, _a9) };
        },
        8i64 => if ({ let _a10 = crate::realm::Builtin::Proxy; let _a11 = { let _a12 = (job.operands).pop_checked(); crate::source_vm::truthy(&*(job.heap), _a12) }; descriptor_present(job, at, _a10, 5i64, _a11) } && { let _a13 = crate::realm::Builtin::Proxy; descriptor_fields(job, at, _a13, 5i64) }) {
            descriptor_done(job, at);
        },
        9i64 => {
            if (method != 7i64) {
                proxy_length(job, at);
                return;
            }
            let mut d: crate::descriptors::PropertyDescriptor = { let _a14 = frame.callee; crate::descriptors::converted_descriptor(job, _a14) };
            if (job.heap.fault == crate::source_vm::Fault::None) {
                { let _a15 = { let _a16 = ((crate::value::id(frame.input)) as i64); crate::source_vm::node(&*(job.heap), _a16) }.value; forward_definition(job, at, _a15, d) };
            }
        },
        10i64 => {
            { let _a17 = (job.operands).pop_checked(); receiver_descriptor(job, at, _a17) };
        },
        11i64 => {
            { let _a18 = { let _a19 = (job.operands).pop_checked(); crate::source_vm::truthy(&*(job.heap), _a19) }; proxy_answer(job, at, method, _a18, false) };
        },
        12i64 => {
            { let _a20 = { let _a21 = (job.operands).pop_checked(); crate::source_vm::truthy(&*(job.heap), _a21) }; target_extensible_known(job, at, method, _a20) };
        },
        13i64 => {
            { let _a22 = (job.operands).pop_checked(); prototype_compare(job, at, _a22) };
        },
        14i64 => {
            { let _a23 = (job.operands).pop_checked(); own_keys_target_keys(job, at, _a23) };
        },
        15i64 => {
            { let _a24 = (job.operands).pop_checked(); own_keys_target_key(job, at, _a24) };
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn proxy_trap(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64) {
    
    let mut handler: crate::value::Value = { let _a0 = ((crate::value::id(job.frames[(at) as usize].input)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.namespace_value;
    if { let _a1 = job.frames[(at) as usize].input; revoked(&*(job.heap), _a1) } {
        crate::realm::type_error(job, b"revoked proxy" as &[u8]);
        return;
    }
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, &(TRAP_NAMES[(method) as usize].text)[..]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, handler, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = 1i64;
        { let _a2 = crate::realm::Builtin::Proxy; crate::array_callbacks::run_getter(job, _a2, getter, handler) };
        return;
    }
    proxy_with_trap(job, at, method, v);
}

pub fn proxy_with_trap(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64, mut trap: crate::value::Value) {
    
    let mut p: crate::value::Value = job.frames[(at) as usize].input;
    if (crate::value::tag(trap) <= 1i64) {
        proxy_forward(job, at, method);
        return;
    }
    if !(crate::function_calls::is_callable(&*(job.heap), trap)) {
        crate::realm::type_error(job, b"Proxy: trap is not a function" as &[u8]);
        return;
    }
    if (method <= 2i64) {
        job.frames[(at) as usize].callee = trap;
    }
    let mut f: crate::value::Value = trap;
    let mut this_value: crate::value::Value = { let _a0 = ((crate::value::id(p)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.namespace_value;
    let mut frame: crate::source_vm::Frame = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize);
    let mut third: crate::value::Value = frame.receiver;
    if (method == 4i64) {
        third = frame.callee;
    } else if (method == 7i64) {
        third = { let _a1 = frame.callee; from_descriptor(job, _a1) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
    } else if (method == 8i64) {
        third = frame.output;
    }
    let mut second: crate::value::Value = if (method == 8i64) {
        frame.receiver
    } else if (method == 12i64) {
        frame.callee
    } else { frame.output };
    job.frames[(at) as usize].pc = 2i64;
    let mut all: [crate::value::Value; 4] = [{ let _a2 = ((crate::value::id(p)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.value, second, third, frame.receiver];
    let mut count: i64 = trap_arity(method);
    let mut first: i64 = 0i64;
    loop {
        if is_proxy(&*(job.heap), f) {
            { let _a3 = ((job.operands).len() as i64); proxy_call(job, f, this_value, &(all)[(first) as usize..(count) as usize], _a3, false) };
            return;
        }
        if !(crate::array_callbacks::callable(&*(job.heap), f)) {
            crate::realm::type_error(job, b"Proxy: trap is not a function" as &[u8]);
            return;
        }
        if ({ let _a4 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.kind == 2i8) {
            { let _a5 = ((job.operands).len() as i64); let _a6 = crate::value::js_undefined(); crate::source_vm::push_frame(job, f, this_value, &(all)[(first) as usize..(count) as usize], false, _a5, _a6) };
            return;
        }
        if crate::function_calls::is_bound(&*(job.heap), f) {
            { let _a7 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, f, this_value, &(all)[(first) as usize..(count) as usize], _a7, false) };
            return;
        }
        if ({ let _a8 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(job.heap), _a8) } != crate::realm::Builtin::FunctionPrototypeCall) {
            break;
        }
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return;
        }
        let mut next_this: crate::value::Value = if (first < count) {
            all[(first) as usize]
        } else { crate::value::js_undefined() };
        if (first < count) {
            first = (first).wrapping_add(1i64);
        }
        f = this_value;
        this_value = next_this;
    }
    let mut c: crate::realm::Builtin = { let _a9 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(job.heap), _a9) };
    if (((crate::realm::effect_builtin(c) || (c == crate::realm::Builtin::Mapv)) || (c == crate::realm::Builtin::MapSeq)) || crate::cells::forces(job.heap, c, &(all)[(first) as usize..(count) as usize])) {
        { let _a10 = crate::realm::Builtin::Proxy; crate::realm::unsupported_step(job, _a10, b"a host-effect built-in or a delay as a trap" as &[u8]) };
        return;
    }
    if crate::array_callbacks::native_builtin(c) {
        { let _a11 = ((job.operands).len() as i64); crate::array_callbacks::native_start(job, c, this_value, &(all)[(first) as usize..(count) as usize], _a11) };
        return;
    }
    if crate::realm::conditional_native(c) {
        { let _a12 = ((job.operands).len() as i64); crate::realm::start_conditional_native(job, c, this_value, &(all)[(first) as usize..(count) as usize], _a12) };
        return;
    }
    if crate::coerce::coerces(&*(job.heap), f, this_value, &(all)[(first) as usize..(count) as usize], false) {
        { let _a13 = ((job.operands).len() as i64); let _a14 = crate::value::js_undefined(); crate::coerce::start_coerce(job, f, this_value, &(all)[(first) as usize..(count) as usize], _a13, false, _a14) };
        return;
    }
    let mut r: crate::value::Value = call_plain(job, f, this_value, &(all)[(first) as usize..(count) as usize]);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::array_methods::push_operand(job, r);
    }
}

pub fn proxy_forward(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut target: crate::value::Value = { let _a0 = ((crate::value::id(frame.input)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value;
    if is_proxy(&*(job.heap), target) {
        job.frames[(at) as usize].input = target;
        job.frames[(at) as usize].pc = 0i64;
        return;
    }
    if (method == 0i64) {
        { let _a1 = { let _a2 = ((crate::value::id(target)) as i64); crate::realm::prototype(&*(job.heap), _a2) }; crate::source_vm::finish_native(job, frame, _a1) };
        return;
    }
    if ((method == 8i64) || (method == 9i64)) {
        proxy_forward_call(job, at, method, target);
        return;
    }
    if !(crate::source_vm::listable(job, target)) {
        return;
    }
    if (method == 10i64) {
        let mut ok: bool = crate::integrity::is_extensible(job.heap, target);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            proxy_answer(job, at, method, ok, false);
        }
        return;
    }
    if (method == 11i64) {
        let mut ok: bool = { let _a3 = crate::realm::Builtin::Proxy; crate::integrity::prevent_extensions(job, _a3, target) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            proxy_answer(job, at, method, ok, false);
        }
        return;
    }
    if (method == 12i64) {
        let mut ok: bool = { let _a4 = crate::realm::Builtin::Proxy; let _a5 = frame.callee; crate::prototypes::set_prototype_of(job, _a4, target, _a5) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            proxy_answer(job, at, method, ok, false);
        }
        return;
    }
    if (method == 7i64) {
        let mut d: crate::descriptors::PropertyDescriptor = { let _a6 = frame.callee; crate::descriptors::descriptor_of(job.heap, _a6) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut converts: bool = { let _a7 = frame.output; crate::descriptors::length_definition(job.heap, target, _a7, d) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if converts {
            { let _a8 = d.value; crate::descriptors::convert_length(job, at, 9i64, _a8) };
            return;
        }
        forward_definition(job, at, target, d);
        return;
    }
    if (method >= 3i64) {
        proxy_forward_property(job, at, method, target);
        return;
    }
    if (method == 1i64) {
        let mut keys: bbp_rt::ArenaVec<crate::source_vm::OwnKey> = bbp_rt::ArenaVec::new();
        if !(crate::source_vm::own_property_keys(job.heap, target, &mut keys)) {
            return;
        }
        let mut list: crate::value::Value = { let _a9 = crate::value::js_undefined(); crate::source_vm::key_list(job.heap, _a9, &(keys)[..], true) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::finish_native(job, frame, list);
        }
        return;
    }
    let mut d: crate::value::Value = { let _a10 = frame.output; target_descriptor(job, target, _a10) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::finish_native(job, frame, d);
    }
}

pub fn proxy_forward_call(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64, mut target: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut list: crate::value::Value = frame.output;
    if ((!(crate::value::is_object(list)) || ({ let _a0 = ((crate::value::id(list)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 1i8)) || (at != (((job.frames).len() as i64)).wrapping_sub(1i64))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut n: i64 = (({ let _a1 = ((crate::value::id(list)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.length) as i64);
    if !(crate::source_vm::charge(job.heap, n)) {
        return;
    }
    let mut args: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for i in 0i64..(n) {
        let (mut v, mut found) = crate::source_vm::own_element(job.heap, list, i);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        (args).push(v);
    }
    (job.frames).pop_checked();
    { let _rn2 = (frame.operand_base) as usize; (job.operands).truncate_checked(_rn2) };
    { let _a3 = frame.receiver; let _a4 = frame.operand_base; let _a5 = (method == 9i64); crate::function_calls::start_bound(job, target, _a3, &(args)[..], _a4, _a5) };
}

pub fn proxy_answer(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64, ok: bool, trap: bool) {
    let mut mode: i64 = job.frames[(at) as usize].index;
    if (!(ok) && (mode != 0i64)) {
        if (method == 6i64) {
            { let _a0 = if trap {
                b"Proxy: the deleteProperty trap returned false" as &[u8]
            } else { b"could not delete property" as &[u8] }; crate::realm::type_error(job, _a0) };
        } else if (method == 4i64) {
            { let _a1 = if trap {
                b"Proxy: the set trap returned false" as &[u8]
            } else { b"Proxy: the target refused the assignment" as &[u8] }; crate::realm::type_error(job, _a1) };
        } else if (method == 11i64) {
            { let _a2 = if trap {
                b"Proxy: the preventExtensions trap returned false" as &[u8]
            } else { b"proxy preventExtensions handler returned false" as &[u8] }; crate::realm::type_error(job, _a2) };
        } else if (method == 12i64) {
            { let _a3 = if trap {
                b"Proxy: the setPrototypeOf trap returned false" as &[u8]
            } else { b"circular prototype chain or non-extensible object" as &[u8] }; crate::realm::type_error(job, _a3) };
        } else {
            { let _a4 = if trap {
                b"Proxy: the defineProperty trap returned false" as &[u8]
            } else { b"cannot define the property" as &[u8] }; crate::realm::type_error(job, _a4) };
        }
        return;
    }
    let mut frame: crate::source_vm::Frame = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize);
    { let _a5 = if (mode == 2i64) {
        frame.receiver
    } else if (mode == 3i64) {
        crate::value::js_undefined()
    } else { crate::value::boolean(ok) }; crate::source_vm::finish_native(job, frame, _a5) };
}

pub fn forward_definition(job: &mut crate::source_vm::Job<'_>, at: i64, mut target: crate::value::Value, mut d: crate::descriptors::PropertyDescriptor) {
    
    let mut k: crate::value::Value = job.frames[(at) as usize].output;
    let mut ok: bool = crate::descriptors::define_descriptor(job, target, k, d);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (((ok && d.has_value) && !(crate::descriptors::accessor_descriptor(d))) && crate::value::is_string(k)) {
        { let _a0 = d.value; crate::source_vm::record(job, target, k, _a0) };
    }
    proxy_answer(job, at, 7i64, ok, false);
}

pub fn proxy_forward_property(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64, mut target: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut k: crate::value::Value = frame.output;
    if (method == 3i64) {
        crate::source_vm::prepare_function(job, target, k, false);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let (mut v, mut getter) = crate::source_vm::lookup(job.heap, target, k);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if is_hit(&*(job.heap), getter) {
            let (mut p, mut x) = take_proxy(job.heap);
            proxy_restart(job, at, p);
            return;
        }
        if !(crate::value::is_object(getter)) {
            crate::source_vm::finish_native(job, frame, v);
            return;
        }
        job.frames[(at) as usize].pc = 7i64;
        { let _a0 = frame.receiver; crate::function_calls::call_accessor(job, getter, _a0, &[]) };
        return;
    }
    if (method == 5i64) {
        let mut found: bool = crate::source_vm::has_property(job.heap, target, k);
        if proxy_pending(&*(job.heap), 5i64) {
            let (mut p, mut x) = take_proxy(job.heap);
            proxy_restart(job, at, p);
            return;
        }
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a1 = crate::value::boolean(found); crate::source_vm::finish_native(job, frame, _a1) };
        }
        return;
    }
    if (method == 6i64) {
        if (!({ let _a2 = ((crate::value::id(target)) as i64); crate::source_vm::writable(&*(job), _a2) }) && !({ let _a3 = ((crate::value::id(target)) as i64); crate::regexp_object::shared_regexp(&*(job.heap), _a3) })) {
            crate::source_vm::image_write(job, k, b"" as &[u8]);
            return;
        }
        if (crate::source_vm::key_is(job.heap, k, b"length" as &[u8]) || crate::source_vm::key_is(job.heap, k, b"name" as &[u8])) {
            crate::source_vm::prepare_function(job, target, k, true);
        }
        let mut ok: bool = crate::source_vm::delete_property(job.heap, target, k);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            proxy_answer(job, at, method, ok, false);
        }
        return;
    }
    let (mut setter, mut ok) = { let _a4 = frame.callee; let _a5 = frame.receiver; crate::source_vm::receiver_set(job, target, k, _a4, _a5) };
    if proxy_pending(&*(job.heap), 4i64) {
        let (mut p, mut x) = take_proxy(job.heap);
        proxy_restart(job, at, p);
        return;
    }
    if proxy_pending(&*(job.heap), 7i64) {
        take_proxy(job.heap);
        proxy_receiver_define(job, at);
        return;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_hole(setter) {
        job.frames[(at) as usize].pc = 9i64;
        if ({ let _a6 = frame.callee; crate::array_methods::push_operand(job, _a6) } && { let _a7 = frame.callee; crate::array_methods::push_operand(job, _a7) }) {
            { let _a8 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a8, true, 2i64, 2i64) };
        }
        return;
    }
    if crate::value::is_object(setter) {
        job.frames[(at) as usize].pc = 7i64;
        { let _a9 = frame.receiver; let _a10: [crate::value::Value; 1] = [frame.callee]; crate::function_calls::call_accessor(job, setter, _a9, &_a10[..]) };
        return;
    }
    proxy_answer(job, at, method, ok, false);
}

pub fn proxy_restart(job: &mut crate::source_vm::Job<'_>, at: i64, mut p: crate::value::Value) {
    if !(is_proxy(&*(job.heap), p)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if (job.frames[(at) as usize].argument_count >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    job.frames[(at) as usize].argument_count = (job.frames[(at) as usize].argument_count).wrapping_add(1i64);
    job.frames[(at) as usize].input = p;
    job.frames[(at) as usize].pc = 0i64;
}

pub fn target_descriptor(job: &mut crate::source_vm::Job<'_>, mut target: crate::value::Value, mut k: crate::value::Value) -> crate::value::Value {
    
    if ({ let _a0 = ((crate::value::id(target)) as i64); crate::source_vm::lazy_prototype(&*(job.heap), _a0) } && crate::source_vm::key_is(job.heap, k, b"prototype" as &[u8])) {
        crate::source_vm::prepare_function(job, target, k, false);
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut e: crate::source_vm::Own = crate::source_vm::own_entry(job.heap, target, k);
    if ((job.heap.fault != crate::source_vm::Fault::None) || !(e.found)) {
        return crate::value::js_undefined();
    }
    if crate::realm::is_pending(e.value) {
        crate::realm::pending_fault(job.heap, k);
        return crate::value::js_undefined();
    }
    let mut d: crate::value::Value = new_descriptor(job.heap);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if crate::value::is_accessor(e.value) {
        let mut fns: crate::source_vm::Pair = { let _a1 = e.value; crate::source_vm::pair(&*(job.heap), _a1) };
        if (!({ let _a2 = fns.get; set_field(job.heap, d, 4i64, _a2) }) || !({ let _a3 = fns.set; set_field(job.heap, d, 5i64, _a3) })) {
            return crate::value::js_undefined();
        }
    } else if (!({ let _a4 = e.value; set_field(job.heap, d, 2i64, _a4) }) || !({ let _a5 = crate::value::boolean(((e.attrs & crate::source_vm::attr_writable()) != 0u8)); set_field(job.heap, d, 3i64, _a5) })) {
        return crate::value::js_undefined();
    }
    if (!({ let _a6 = crate::value::boolean(((e.attrs & crate::source_vm::attr_enumerable()) != 0u8)); set_field(job.heap, d, 0i64, _a6) }) || !({ let _a7 = crate::value::boolean(((e.attrs & crate::source_vm::attr_configurable()) != 0u8)); set_field(job.heap, d, 1i64, _a7) })) {
        return crate::value::js_undefined();
    }
    return d;
}

pub fn from_descriptor(job: &mut crate::source_vm::Job<'_>, mut d: crate::value::Value) -> crate::value::Value {
    
    let mut o: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    for &f in (FROM_ORDER)[..].iter() {
        let (mut v, mut found) = field_of(job.heap, d, f);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if !(found) {
            continue;
        }
        let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, &(FIELD_NAMES[(f) as usize].text)[..]);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if !({ let _a1 = ((crate::value::id(o)) as i64); let _a2 = crate::source_vm::attrs_data(); crate::source_vm::add_own(job.heap, _a1, k, v, _a2) }) {
            if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::source_vm::memory(job.heap);
            }
            return crate::value::js_undefined();
        }
    }
    return o;
}

pub fn trap_arity(method: i64) -> i64 {
    if (method == 4i64) {
        return 4i64;
    }
    if ((((method == 3i64) || (method == 7i64)) || (method == 8i64)) || (method == 9i64)) {
        return 3i64;
    }
    if ((((method == 0i64) || (method == 1i64)) || (method == 10i64)) || (method == 11i64)) {
        return 1i64;
    }
    return 2i64;
}

pub fn own_keys_result(job: &mut crate::source_vm::Job<'_>, at: i64, mut r: crate::value::Value) {
    
    if !(crate::value::is_object(r)) {
        crate::realm::type_error(job, b"Proxy: ownKeys trap result is not an object" as &[u8]);
        return;
    }
    let mut list: crate::value::Value = { let _a0 = crate::value::js_undefined(); crate::source_vm::key_list(job.heap, _a0, &[], true) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    job.frames[(at) as usize].receiver = r;
    job.frames[(at) as usize].callee = list;
    job.frames[(at) as usize].index = 0i64;
    job.frames[(at) as usize].pc = 3i64;
    { let _a1 = crate::realm::Builtin::Proxy; crate::array_methods::get_named(job, _a1, r, b"length" as &[u8]) };
}

pub fn descriptor_result(job: &mut crate::source_vm::Job<'_>, at: i64, mut r: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    if (!(crate::value::is_object(r)) && !(crate::value::is_undefined(r))) {
        crate::realm::type_error(job, b"Proxy: getOwnPropertyDescriptor trap result is neither an object nor undefined" as &[u8]);
        return;
    }
    let mut target: crate::value::Value = { let _a0 = ((crate::value::id(frame.input)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value;
    job.frames[(at) as usize].receiver = r;
    if is_proxy(&*(job.heap), target) {
        job.frames[(at) as usize].pc = 6i64;
        { let _a1 = frame.output; let _a2 = crate::value::js_undefined(); let _a3 = crate::value::js_undefined(); proxy_start(job, 2i64, target, _a1, _a2, _a3, false) };
        return;
    }
    if !(crate::source_vm::listable(job, target)) {
        return;
    }
    let mut td: crate::value::Value = { let _a4 = frame.output; target_descriptor(job, target, _a4) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        descriptor_target(job, at, td);
    }
}

pub fn descriptor_target(job: &mut crate::source_vm::Job<'_>, at: i64, mut td: crate::value::Value) {
    
    let mut r: crate::value::Value = job.frames[(at) as usize].receiver;
    if (!(crate::value::is_undefined(td)) && (!(crate::value::is_object(td)) || ({ let _a0 = ((crate::value::id(td)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 16i8))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if crate::value::is_undefined(r) {
        if crate::value::is_undefined(td) {
            { let _a1 = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize); let _a2 = crate::value::js_undefined(); crate::source_vm::finish_native(job, _a1, _a2) };
            return;
        }
        let mut fixed: bool = !(flag_field(job.heap, td, 1i64));
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if fixed {
            crate::realm::type_error(job, b"Proxy: a non-configurable property of the target is reported missing" as &[u8]);
            return;
        }
        { let _ix3 = (at) as usize; let _rhs4 = crate::value::js_undefined(); job.frames[_ix3].callee = _rhs4; }
    } else {
        let mut d: crate::value::Value = new_descriptor(job.heap);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        { let _a5 = ((crate::value::id(d)) as i64); crate::source_vm::node_mut(job.heap, _a5) }.namespace_value = if crate::value::is_object(td) {
            td
        } else { crate::value::js_null() };
        job.frames[(at) as usize].callee = d;
    }
    let (mut ready, mut ext) = target_extensible(job, at);
    if ready {
        descriptor_known(job, at, ext);
    }
}

pub fn target_extensible(job: &mut crate::source_vm::Job<'_>, at: i64) -> (bool, bool) {
    
    let mut target: crate::value::Value = { let _a0 = ((crate::value::id(job.frames[(at) as usize].input)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value;
    if is_proxy(&*(job.heap), target) {
        job.frames[(at) as usize].pc = 12i64;
        { let _a1 = crate::value::js_undefined(); let _a2 = crate::value::js_undefined(); let _a3 = crate::value::js_undefined(); proxy_start(job, 10i64, target, _a1, _a2, _a3, false) };
        return (false, false);
    }
    let mut ext: bool = extensible(job.heap, target);
    return ((job.heap.fault == crate::source_vm::Fault::None), ext);
}

pub fn extensible(heap: &mut crate::source_vm::Heap, mut target: crate::value::Value) -> bool {
    return (crate::value::is_object(target) && crate::integrity::is_extensible(heap, target));
}

pub fn descriptor_known(job: &mut crate::source_vm::Job<'_>, at: i64, ext: bool) {
    if crate::value::is_undefined(job.frames[(at) as usize].receiver) {
        if !(ext) {
            crate::realm::type_error(job, b"Proxy: a property of a non-extensible target is reported missing" as &[u8]);
            return;
        }
        { let _a0 = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize); let _a1 = crate::value::js_undefined(); crate::source_vm::finish_native(job, _a0, _a1) };
        return;
    }
    let mut d: crate::value::Value = job.frames[(at) as usize].callee;
    if (!(crate::value::is_object(d)) || ({ let _a2 = ((crate::value::id(d)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind != 16i8)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    job.frames[(at) as usize].index = 0i64;
    { let _ix3 = (at) as usize; let _rhs4 = if ext {
        1i64
    } else { 0i64 }; job.frames[_ix3].argument_count = _rhs4; }
    if { let _a5 = crate::realm::Builtin::Proxy; descriptor_fields(job, at, _a5, 5i64) } {
        descriptor_done(job, at);
    }
}

pub fn descriptor_done(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut d: crate::value::Value = frame.callee;
    if !({ let _a0 = crate::realm::Builtin::Proxy; descriptor_valid(job, d, _a0) }) {
        return;
    }
    let mut accessor: bool = (has_field(job.heap, d, 4i64) || has_field(job.heap, d, 5i64));
    for f in 0i64..(6i64) {
        let mut other: bool = if accessor {
            ((f == 2i64) || (f == 3i64))
        } else { ((f == 4i64) || (f == 5i64)) };
        if (other || has_field(job.heap, d, f)) {
            continue;
        }
        if !({ let _a1 = if (((f == 2i64) || (f == 4i64)) || (f == 5i64)) {
            crate::value::js_undefined()
        } else { crate::value::boolean(false) }; set_field(job.heap, d, f, _a1) }) {
            return;
        }
    }
    let mut td: crate::value::Value = { let _a2 = ((crate::value::id(d)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.namespace_value;
    if !({ let _a3 = (frame.argument_count != 0i64); compatible(job.heap, _a3, d, td) }) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::realm::type_error(job, b"Proxy: the getOwnPropertyDescriptor trap result is incompatible with the target's property" as &[u8]);
        }
        return;
    }
    if !(flag_field(job.heap, d, 1i64)) {
        if (!(crate::value::is_object(td)) || flag_field(job.heap, td, 1i64)) {
            crate::realm::type_error(job, b"Proxy: a property reported non-configurable is configurable or missing on the target" as &[u8]);
            return;
        }
        if ((!(accessor) && !(flag_field(job.heap, d, 3i64))) && flag_field(job.heap, td, 3i64)) {
            crate::realm::type_error(job, b"Proxy: a property reported non-configurable and non-writable is writable on the target" as &[u8]);
            return;
        }
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    { let _a4 = ((crate::value::id(d)) as i64); crate::source_vm::node_mut(job.heap, _a4) }.namespace_value = crate::value::js_null();
    crate::source_vm::finish_native(job, frame, d);
}

pub fn compatible(heap: &mut crate::source_vm::Heap, extensible: bool, mut d: crate::value::Value, mut current: crate::value::Value) -> bool {
    if !(crate::value::is_object(current)) {
        return extensible;
    }
    if flag_field(heap, current, 1i64) {
        return true;
    }
    if flag_field(heap, d, 1i64) {
        return false;
    }
    if (has_field(heap, d, 0i64) && (flag_field(heap, d, 0i64) != flag_field(heap, current, 0i64))) {
        return false;
    }
    let mut accessor: bool = has_field(heap, current, 4i64);
    let mut d_accessor: bool = (has_field(heap, d, 4i64) || has_field(heap, d, 5i64));
    let mut d_data: bool = (has_field(heap, d, 2i64) || has_field(heap, d, 3i64));
    if ((d_accessor || d_data) && (d_accessor != accessor)) {
        return false;
    }
    if accessor {
        let (mut a, mut has_get) = field_of(heap, d, 4i64);
        let (mut b, mut y) = field_of(heap, current, 4i64);
        let (mut c, mut has_set) = field_of(heap, d, 5i64);
        let (mut e, mut w) = field_of(heap, current, 5i64);
        return ((!(has_get) || crate::source_vm::same_value(heap, a, b)) && (!(has_set) || crate::source_vm::same_value(heap, c, e)));
    }
    if flag_field(heap, current, 3i64) {
        return true;
    }
    if flag_field(heap, d, 3i64) {
        return false;
    }
    let (mut v, mut has_value) = field_of(heap, d, 2i64);
    let (mut u, mut y) = field_of(heap, current, 2i64);
    return (!(has_value) || crate::source_vm::same_value(heap, v, u));
}

pub fn prototype_result(job: &mut crate::source_vm::Job<'_>, at: i64, mut r: crate::value::Value) {
    if (!(crate::value::is_object(r)) && !(crate::value::is_null(r))) {
        crate::realm::type_error(job, b"Proxy: getPrototypeOf trap result is neither an object nor null" as &[u8]);
        return;
    }
    job.frames[(at) as usize].receiver = r;
    let (mut ready, mut ext) = target_extensible(job, at);
    if ready {
        prototype_known(job, at, ext);
    }
}

pub fn prototype_known(job: &mut crate::source_vm::Job<'_>, at: i64, ext: bool) {
    if ext {
        { let _a0 = job.frames[(at) as usize]; let _a1 = job.frames[(at) as usize].receiver; crate::source_vm::finish_native(job, _a0, _a1) };
        return;
    }
    target_prototype(job, at);
}

pub fn target_prototype(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut target: crate::value::Value = { let _a0 = ((crate::value::id(job.frames[(at) as usize].input)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value;
    if is_proxy(&*(job.heap), target) {
        job.frames[(at) as usize].pc = 13i64;
        { let _a1 = crate::value::js_undefined(); let _a2 = crate::value::js_undefined(); let _a3 = crate::value::js_undefined(); proxy_start(job, 0i64, target, _a1, _a2, _a3, false) };
        return;
    }
    { let _a4 = { let _a5 = ((crate::value::id(target)) as i64); crate::realm::prototype(&*(job.heap), _a5) }; prototype_compare(job, at, _a4) };
}

pub fn prototype_compare(job: &mut crate::source_vm::Job<'_>, at: i64, mut q: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut method: i64 = match frame.native {
        crate::source_vm::Native::Proxy { method: p__method, } => {
            struct _Payload { method: u8, }
            let p = _Payload { method: p__method, };
            ((p.method) as i64)
        },
        _ => -1i64,
    };
    if (method == 0i64) {
        if !({ let _a0 = frame.receiver; crate::source_vm::same_value(job.heap, _a0, q) }) {
            crate::realm::type_error(job, b"Proxy: the getPrototypeOf trap result differs from a non-extensible target's prototype" as &[u8]);
            return;
        }
        { let _a1 = frame.receiver; crate::source_vm::finish_native(job, frame, _a1) };
        return;
    }
    if (method != 12i64) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if !({ let _a2 = frame.callee; crate::source_vm::same_value(job.heap, _a2, q) }) {
        crate::realm::type_error(job, b"Proxy: the setPrototypeOf trap changed a non-extensible target's prototype" as &[u8]);
        return;
    }
    proxy_answer(job, at, method, true, true);
}

pub fn extensible_result(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64, b: bool) {
    if ((method == 11i64) && !(b)) {
        proxy_answer(job, at, method, false, true);
        return;
    }
    { let _ix0 = (at) as usize; let _rhs1 = crate::value::boolean(b); job.frames[_ix0].callee = _rhs1; }
    let (mut ready, mut ext) = target_extensible(job, at);
    if ready {
        extensible_known(job, at, method, ext);
    }
}

pub fn extensible_known(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64, ext: bool) {
    let mut b: bool = crate::value::flag(job.frames[(at) as usize].callee);
    if ((method == 10i64) && (ext != b)) {
        crate::realm::type_error(job, b"Proxy: the isExtensible trap result differs from the target's" as &[u8]);
        return;
    }
    if ((method == 11i64) && ext) {
        crate::realm::type_error(job, b"Proxy: the preventExtensions trap returned true for an extensible target" as &[u8]);
        return;
    }
    proxy_answer(job, at, method, b, true);
}

pub fn set_prototype_result(job: &mut crate::source_vm::Job<'_>, at: i64, b: bool) {
    if !(b) {
        proxy_answer(job, at, 12i64, false, true);
        return;
    }
    let (mut ready, mut ext) = target_extensible(job, at);
    if ready {
        set_prototype_known(job, at, ext);
    }
}

pub fn set_prototype_known(job: &mut crate::source_vm::Job<'_>, at: i64, ext: bool) {
    if ext {
        proxy_answer(job, at, 12i64, true, true);
        return;
    }
    target_prototype(job, at);
}

pub fn property_result(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64, mut r: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    if (method == 3i64) {
        job.frames[(at) as usize].callee = r;
    } else {
        let mut b: bool = crate::source_vm::truthy(&*(job.heap), r);
        if (method == 5i64) {
            if b {
                { let _a0 = crate::value::boolean(true); crate::source_vm::finish_native(job, frame, _a0) };
                return;
            }
        } else if !(b) {
            proxy_answer(job, at, method, false, true);
            return;
        }
    }
    let mut target: crate::value::Value = { let _a1 = ((crate::value::id(frame.input)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value;
    if is_proxy(&*(job.heap), target) {
        job.frames[(at) as usize].pc = 6i64;
        { let _a2 = frame.output; let _a3 = crate::value::js_undefined(); let _a4 = crate::value::js_undefined(); proxy_start(job, 2i64, target, _a2, _a3, _a4, false) };
        return;
    }
    if !(crate::source_vm::listable(job, target)) {
        return;
    }
    let mut d: crate::value::Value = { let _a5 = frame.output; target_descriptor(job, target, _a5) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        property_invariants(job, at, method, d);
    }
}

pub fn property_invariants(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64, mut d: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    if (!(crate::value::is_undefined(d)) && (!(crate::value::is_object(d)) || ({ let _a0 = ((crate::value::id(d)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 16i8))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut found: bool = crate::value::is_object(d);
    let mut fixed: bool = (found && !(flag_field(job.heap, d, 1i64)));
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (method == 7i64) {
        define_invariants(job, at, d, found, fixed);
        return;
    }
    if ((method == 3i64) || (method == 4i64)) {
        let mut v: crate::value::Value = frame.callee;
        if fixed {
            let mut accessor: bool = (has_field(job.heap, d, 4i64) || has_field(job.heap, d, 5i64));
            if (!(accessor) && !(flag_field(job.heap, d, 3i64))) {
                let (mut x, mut y) = field_of(job.heap, d, 2i64);
                if ((job.heap.fault == crate::source_vm::Fault::None) && !(crate::source_vm::same_value(job.heap, v, x))) {
                    { let _a1 = if (method == 3i64) {
                        b"Proxy: the get trap result differs from the target's non-writable, non-configurable property" as &[u8]
                    } else { b"Proxy: the set trap changed the target's non-writable, non-configurable property" as &[u8] }; crate::realm::type_error(job, _a1) };
                    return;
                }
            }
            if accessor {
                let (mut half, mut y) = { let _a2 = if (method == 3i64) {
                    4i64
                } else { 5i64 }; field_of(job.heap, d, _a2) };
                if (((job.heap.fault == crate::source_vm::Fault::None) && crate::value::is_undefined(half)) && ((method == 4i64) || !(crate::value::is_undefined(v)))) {
                    { let _a3 = if (method == 3i64) {
                        b"Proxy: the get trap result is not undefined for the target's non-configurable accessor without a getter" as &[u8]
                    } else { b"Proxy: the set trap succeeded for the target's non-configurable accessor without a setter" as &[u8] }; crate::realm::type_error(job, _a3) };
                    return;
                }
            }
        }
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a4 = if (method == 3i64) {
                v
            } else { crate::value::boolean(true) }; crate::source_vm::finish_native(job, frame, _a4) };
        }
        return;
    }
    let mut has: bool = (method == 5i64);
    if found {
        if fixed {
            { let _a5 = if has {
                b"Proxy: a non-configurable property of the target is reported missing" as &[u8]
            } else { b"Proxy: a non-configurable property of the target is reported deleted" as &[u8] }; crate::realm::type_error(job, _a5) };
            return;
        }
        let (mut ready, mut ext) = target_extensible(job, at);
        if ready {
            presence_known(job, at, method, ext);
        }
        return;
    }
    { let _a6 = crate::value::boolean(!(has)); crate::source_vm::finish_native(job, frame, _a6) };
}

pub fn define_invariants(job: &mut crate::source_vm::Job<'_>, at: i64, mut d: crate::value::Value, found: bool, fixed: bool) {
    job.frames[(at) as usize].receiver = d;
    let (mut ready, mut ext) = target_extensible(job, at);
    if ready {
        define_known(job, at, ext);
    }
}

pub fn define_known(job: &mut crate::source_vm::Job<'_>, at: i64, ext: bool) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut desc: crate::value::Value = frame.callee;
    let mut d: crate::value::Value = frame.receiver;
    if (!(crate::value::is_undefined(d)) && (!(crate::value::is_object(d)) || ({ let _a0 = ((crate::value::id(d)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 16i8))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut found: bool = crate::value::is_object(d);
    let mut fixed: bool = (found && !(flag_field(job.heap, d, 1i64)));
    let (mut c, mut has_c) = field_of(job.heap, desc, 1i64);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut config_false: bool = (has_c && !(crate::value::flag(c)));
    if !(found) {
        if !(ext) {
            crate::realm::type_error(job, b"Proxy: the defineProperty trap added a property to a non-extensible target" as &[u8]);
            return;
        }
        if config_false {
            crate::realm::type_error(job, b"Proxy: the defineProperty trap reported a property the target lacks non-configurable" as &[u8]);
            return;
        }
        proxy_answer(job, at, 7i64, true, true);
        return;
    }
    if !(compatible(job.heap, ext, desc, d)) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::realm::type_error(job, b"Proxy: the defineProperty trap's descriptor is incompatible with the target's property" as &[u8]);
        }
        return;
    }
    if (config_false && !(fixed)) {
        crate::realm::type_error(job, b"Proxy: the defineProperty trap reported a configurable property of the target non-configurable" as &[u8]);
        return;
    }
    if ((((fixed && has_field(job.heap, d, 2i64)) && flag_field(job.heap, d, 3i64)) && has_field(job.heap, desc, 3i64)) && !(flag_field(job.heap, desc, 3i64))) {
        crate::realm::type_error(job, b"Proxy: the defineProperty trap reported a writable, non-configurable property of the target non-writable" as &[u8]);
        return;
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        proxy_answer(job, at, 7i64, true, true);
    }
}

pub fn presence_known(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64, ext: bool) {
    let mut has: bool = (method == 5i64);
    if !(ext) {
        { let _a0 = if has {
            b"Proxy: a property of a non-extensible target is reported missing" as &[u8]
        } else { b"Proxy: a property of a non-extensible target is reported deleted" as &[u8] }; crate::realm::type_error(job, _a0) };
        return;
    }
    { let _a1 = job.frames[(at) as usize]; let _a2 = crate::value::boolean(!(has)); crate::source_vm::finish_native(job, _a1, _a2) };
}

pub fn own_keys_elements(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    while (job.frames[(at) as usize].index < job.frames[(at) as usize].argument_count) {
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return;
        }
        let mut r: crate::value::Value = job.frames[(at) as usize].receiver;
        let mut i: i64 = job.frames[(at) as usize].index;
        if ({ let _a0 = ((crate::value::id(r)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 1i8) {
            let (mut v, mut found) = crate::source_vm::own_element(job.heap, r, i);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if found {
                if !(own_keys_element(job, at, v)) {
                    return;
                }
                continue;
            }
        }
        let mut k: crate::value::Value = crate::source_vm::index_key(job.heap, i);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let (mut v, mut getter) = crate::source_vm::lookup(job.heap, r, k);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if crate::value::is_object(getter) {
            job.frames[(at) as usize].pc = 4i64;
            { let _a1 = crate::realm::Builtin::Proxy; crate::array_callbacks::run_getter(job, _a1, getter, r) };
            return;
        }
        if !(own_keys_element(job, at, v)) {
            return;
        }
    }
    own_keys_done(job, at);
}

pub fn own_keys_element(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value) -> bool {
    
    let mut x: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if (!(crate::value::is_string(x)) && !(crate::value::is_symbol(x))) {
        crate::realm::type_error(job, b"Proxy: ownKeys trap result element is not a String or a Symbol" as &[u8]);
        return false;
    }
    let mut k: crate::value::Value = if crate::value::is_string(x) {
        crate::source_vm::intern(job.heap, x)
    } else { x };
    if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a0 = ((crate::value::id(job.frames[(at) as usize].callee)) as i64); let _a1: [crate::source_vm::OwnKey; 1] = [crate::source_vm::OwnKey { key: k, attrs: 0u8, index: -1i64, }]; crate::source_vm::list_append(job.heap, _a0, &_a1[..], true) })) {
        return false;
    }
    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
    return true;
}

pub fn own_keys_done(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut words: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    if !({ let _a0 = job.frames[(at) as usize].callee; trap_words(job.heap, _a0, &mut words) }) {
        return;
    }
    for i in (1i64)..(((words).len() as i64)) {
        if (bbp_rt::idx_nobc(&(words)[..], (i) as usize) == bbp_rt::idx_nobc(&(words)[..], ((i).wrapping_sub(1i64)) as usize)) {
            crate::realm::type_error(job, b"Proxy: duplicate key in the ownKeys trap result" as &[u8]);
            return;
        }
    }
    let mut target: crate::value::Value = { let _a1 = ((crate::value::id(job.frames[(at) as usize].input)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value;
    if is_proxy(&*(job.heap), target) {
        { let _ix2 = (at) as usize; let _rhs3 = crate::value::js_undefined(); job.frames[_ix2].receiver = _rhs3; }
    }
    let (mut ready, mut ext) = target_extensible(job, at);
    if !(ready) {
        return;
    }
    let mut keys: bbp_rt::ArenaVec<crate::source_vm::OwnKey> = bbp_rt::ArenaVec::new();
    if ((!(crate::source_vm::listable(job, target)) || !(crate::source_vm::own_property_keys(job.heap, target, &mut keys))) || !({ let _a4 = ((keys).len() as i64); crate::source_vm::charge(job.heap, _a4) })) {
        return;
    }
    own_keys_check(job, at, ext, &(keys)[..], &(words)[..]);
}

pub fn trap_words(heap: &mut crate::source_vm::Heap, mut list: crate::value::Value, words: &mut bbp_rt::ArenaVec<i64>) -> bool {
    let mut l: i64 = ((crate::value::id(list)) as i64);
    let mut n: i64 = ((crate::source_vm::key_count(crate::source_vm::node(&*(heap), l))) as i64);
    if !(crate::source_vm::charge(heap, n)) {
        return false;
    }
    for i in 0i64..(n) {
        { let _pv0 = crate::source_vm::key_word({ let _a1 = (((crate::source_vm::node(&*(heap), l).keys) as i64)).wrapping_add(i); crate::source_vm::property_row(&*(heap), _a1) }.key); (words).push(_pv0) };
    }
    crate::gs_std_std::sort__i64_2(&mut ((*words))[..]);
    return true;
}

pub fn own_keys_check(job: &mut crate::source_vm::Job<'_>, at: i64, ext: bool, keys: &[crate::source_vm::OwnKey], words: &[i64]) {
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut n: i64 = ((words).len() as i64);
    let mut seen: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    (seen).resize_with_val((n) as usize, false);
    for pass in 0i64..(2i64) {
        if ((pass == 1i64) && ext) {
            break;
        }
        for &e in (keys)[..].iter() {
            if (((e.attrs & crate::source_vm::attr_configurable()) == 0u8) != (pass == 0i64)) {
                continue;
            }
            let mut i: i64 = { let _a0 = crate::source_vm::key_word(e.key); sorted_find(words, _a0) };
            if (i < 0i64) {
                { let _a1 = if (pass == 0i64) {
                    b"Proxy: the ownKeys trap result omits a non-configurable key of the target" as &[u8]
                } else { b"Proxy: the ownKeys trap result omits a key of a non-extensible target" as &[u8] }; crate::realm::type_error(job, _a1) };
                return;
            }
            seen[(i) as usize] = true;
        }
    }
    if !(ext) {
        for &s in (seen)[..].iter() {
            if !(s) {
                crate::realm::type_error(job, b"Proxy: the ownKeys trap result adds a key to a non-extensible target" as &[u8]);
                return;
            }
        }
    }
    { let _a2 = frame.callee; crate::source_vm::finish_native(job, frame, _a2) };
}

pub fn sorted_find(words: &[i64], w: i64) -> i64 {
    let mut lo: i64 = 0i64;
    let mut hi: i64 = ((words).len() as i64);
    while (lo < hi) {
        let mut mid: i64 = ((lo).wrapping_add(hi) / 2i64);
        if (words[(mid) as usize] < w) {
            lo = (mid).wrapping_add(1i64);
        } else {
            hi = mid;
        }
    }
    return if ((lo < ((words).len() as i64)) && (bbp_rt::idx_nobc(&(words)[..], (lo) as usize) == w)) {
        lo
    } else { -1i64 };
}

pub fn proxy_length(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut n: crate::value::Value = crate::source_vm::converted_length(job);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut r: crate::value::Value = frame.receiver;
    let mut k: crate::value::Value = frame.output;
    if (!(crate::value::is_object(r)) || ({ let _a0 = ((crate::value::id(r)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 1i8)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if crate::source_vm::length_kept(job.heap, r, n) {
        proxy_answer(job, at, 4i64, true, false);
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
    proxy_answer(job, at, 4i64, ok, false);
}

pub fn receiver_descriptor(job: &mut crate::source_vm::Job<'_>, at: i64, mut d: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    if (!(crate::value::is_undefined(d)) && (!(crate::value::is_object(d)) || ({ let _a0 = ((crate::value::id(d)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 16i8))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if (crate::value::is_object(d) && ((has_field(job.heap, d, 4i64) || has_field(job.heap, d, 5i64)) || !(flag_field(job.heap, d, 3i64)))) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            proxy_answer(job, at, 4i64, false, false);
        }
        return;
    }
    let mut desc: crate::value::Value = new_descriptor(job.heap);
    if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a1 = frame.callee; set_field(job.heap, desc, 2i64, _a1) })) {
        return;
    }
    if (!(crate::value::is_object(d)) && !((({ let _a2 = crate::value::boolean(true); set_field(job.heap, desc, 3i64, _a2) } && { let _a3 = crate::value::boolean(true); set_field(job.heap, desc, 0i64, _a3) }) && { let _a4 = crate::value::boolean(true); set_field(job.heap, desc, 1i64, _a4) }))) {
        return;
    }
    job.frames[(at) as usize].pc = 11i64;
    { let _a5 = frame.receiver; let _a6 = frame.output; let _a7 = crate::value::js_undefined(); let _a8 = ((job.operands).len() as i64); proxy_push(job, 7i64, _a5, _a6, _a7, desc, 0i64, _a8) };
}

pub fn target_extensible_known(job: &mut crate::source_vm::Job<'_>, at: i64, method: i64, ext: bool) {
    if ((method == 5i64) || (method == 6i64)) {
        presence_known(job, at, method, ext);
    } else if (method == 0i64) {
        prototype_known(job, at, ext);
    } else if ((method == 10i64) || (method == 11i64)) {
        extensible_known(job, at, method, ext);
    } else if (method == 12i64) {
        set_prototype_known(job, at, ext);
    } else if (method == 7i64) {
        define_known(job, at, ext);
    } else if (method == 1i64) {
        own_keys_target(job, at, ext);
    } else if (method == 2i64) {
        descriptor_known(job, at, ext);
    } else {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
    }
}

pub fn own_keys_target(job: &mut crate::source_vm::Job<'_>, at: i64, ext: bool) {
    
    let mut target: crate::value::Value = { let _a0 = ((crate::value::id(job.frames[(at) as usize].input)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value;
    if !(is_proxy(&*(job.heap), target)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    { let _ix1 = (at) as usize; let _rhs2 = if ext {
        1i64
    } else { 0i64 }; job.frames[_ix1].argument_count = _rhs2; }
    job.frames[(at) as usize].pc = 14i64;
    { let _a3 = crate::value::js_undefined(); let _a4 = crate::value::js_undefined(); let _a5 = crate::value::js_undefined(); proxy_start(job, 1i64, target, _a3, _a4, _a5, false) };
}

pub fn own_keys_target_keys(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value) {
    
    if (!(crate::value::is_object(v)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 16i8)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    job.frames[(at) as usize].receiver = v;
    job.frames[(at) as usize].index = 0i64;
    own_keys_target_next(job, at);
}

pub fn own_keys_target_next(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut list: i64 = ((crate::value::id(frame.receiver)) as i64);
    let mut i: i64 = frame.index;
    let mut target: crate::value::Value = { let _a0 = ((crate::value::id(frame.input)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value;
    if (i < ((crate::source_vm::key_count(crate::source_vm::node(&*(job.heap), list))) as i64)) {
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return;
        }
        job.frames[(at) as usize].pc = 15i64;
        { let _a1 = { let _a2 = (((crate::source_vm::node(&*(job.heap), list).keys) as i64)).wrapping_add(i); crate::source_vm::property_row(&*(job.heap), _a2) }.key; let _a3 = crate::value::js_undefined(); let _a4 = crate::value::js_undefined(); proxy_start(job, 2i64, target, _a1, _a3, _a4, false) };
        return;
    }
    let mut n: i64 = ((crate::source_vm::key_count(crate::source_vm::node(&*(job.heap), list))) as i64);
    if !(crate::source_vm::charge(job.heap, n)) {
        return;
    }
    let mut keys: bbp_rt::ArenaVec<crate::source_vm::OwnKey> = bbp_rt::ArenaVec::new();
    for j in 0i64..(n) {
        let mut r: crate::source_vm::Property = { let _a5 = (((crate::source_vm::node(&*(job.heap), list).keys) as i64)).wrapping_add(j); *(crate::source_vm::property_row(&*(job.heap), _a5)) };
        { let _pv6 = crate::source_vm::OwnKey { key: r.key, attrs: r.attrs, index: -1i64, }; (keys).push(_pv6) };
    }
    let mut words: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    if { let _a7 = frame.callee; trap_words(job.heap, _a7, &mut words) } {
        { let _a8 = (frame.argument_count != 0i64); own_keys_check(job, at, _a8, &(keys)[..], &(words)[..]) };
    }
}

pub fn own_keys_target_key(job: &mut crate::source_vm::Job<'_>, at: i64, mut d: crate::value::Value) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    if (!(crate::value::is_undefined(d)) && (!(crate::value::is_object(d)) || ({ let _a0 = ((crate::value::id(d)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 16i8))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut fixed: bool = (crate::value::is_object(d) && !(flag_field(job.heap, d, 1i64)));
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    { let _a1 = ((({ let _a2 = ((crate::value::id(frame.receiver)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.keys) as i64)).wrapping_add(frame.index); crate::source_vm::property_mut(job.heap, _a1) }.attrs = if fixed {
        0u8
    } else { crate::source_vm::attr_configurable() };
    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
    own_keys_target_next(job, at);
}

pub fn proxy_assign(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value, mut value: crate::value::Value, mut result: crate::value::Value, strict: bool) {
    let (mut p, mut k) = take_proxy(job.heap);
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 1i64, local_base: ((job.locals).len() as i64), operand_base: ((job.operands).len() as i64), callee: crate::value::js_undefined(), receiver: receiver, argument_count: 0i64, input: crate::value::js_undefined(), output: result, index: 0i64, native: crate::source_vm::Native::Setter, }; (job.frames).push(_pv0) };
    proxy_start(job, 4i64, p, k, receiver, value, strict);
}

pub fn proxy_assign_receiver(job: &mut crate::source_vm::Job<'_>, mut k: crate::value::Value, mut value: crate::value::Value, strict: bool) {
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 1i64, local_base: ((job.locals).len() as i64), operand_base: ((job.operands).len() as i64), callee: crate::value::js_undefined(), receiver: job.heap.proxy_at, argument_count: 0i64, input: crate::value::js_undefined(), output: value, index: 0i64, native: crate::source_vm::Native::Setter, }; (job.frames).push(_pv0) };
    proxy_set_receiver(job, k, value, strict);
}

