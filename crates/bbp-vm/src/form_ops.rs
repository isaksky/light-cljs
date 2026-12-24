// Emitted from crates/big-boy-pants-js/src/form_ops.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Rejected {
    pub a: crate::value::Value,
    pub b: crate::value::Value,
}
unsafe impl bbp_rt::Pod for Rejected {}
impl Default for Rejected {
    fn default() -> Self {
        Self {
            a: crate::value::js_undefined(),
            b: crate::value::js_undefined(),
        }
    }
}

pub fn struct_member(heap: &mut crate::source_vm::Heap, o: i64, mut k: crate::value::Value) -> crate::source_vm::Own {
    if !(crate::value::is_string(k)) {
        return crate::source_vm::Own { found: false, index: -1i64, value: crate::value::js_undefined(), attrs: 0u8, element: false, };
    }
    let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
    let mut t: crate::source_vm::Node = { let _a0 = ((crate::value::id(n.value)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut fields: i64 = type_fields(t);
    let mut attrs: u8 = if crate::source_vm::immutable(&n) {
        crate::source_vm::attr_enumerable()
    } else { (crate::source_vm::attr_writable() | crate::source_vm::attr_enumerable()) };
    if (t.length == 1u32) {
        if crate::source_vm::key_is(heap, k, b"__meta" as &[u8]) {
            return crate::source_vm::Own { found: true, index: -1i64, value: if crate::value::is_object({ let _a1: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a1, &(heap.extras)[..]) }) {
                { let _a2: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a2, &(heap.extras)[..]) }
            } else { crate::source_vm::nil() }, attrs: attrs, element: false, };
        }
        if crate::source_vm::key_is(heap, k, b"__extmap" as &[u8]) {
            return crate::source_vm::Own { found: true, index: -1i64, value: n.namespace_value, attrs: attrs, element: false, };
        }
        if crate::source_vm::key_is(heap, k, b"__hash" as &[u8]) {
            return crate::source_vm::Own { found: true, index: -1i64, value: crate::source_vm::nil(), attrs: attrs, element: false, };
        }
    }
    if !(crate::source_vm::charge(heap, fields)) {
        return crate::source_vm::Own { found: false, index: -1i64, value: crate::value::js_undefined(), attrs: 0u8, element: false, };
    }
    let mut i: i64 = (fields).wrapping_sub(1i64);
    while (i >= 0i64) {
        if { let _a3 = { let _a4 = ((((t.start) as i64)).wrapping_add(fields)).wrapping_add(i); crate::source_vm::slot(&*(heap), _a4) }; crate::source_vm::equal(heap, _a3, k) } {
            return crate::source_vm::Own { found: true, index: -1i64, value: { let _a5 = (((n.start) as i64)).wrapping_add(i); crate::source_vm::slot(&*(heap), _a5) }, attrs: attrs, element: false, };
        }
        i = (i).wrapping_sub(1i64);
    }
    return crate::source_vm::Own { found: false, index: -1i64, value: crate::value::js_undefined(), attrs: 0u8, element: false, };
}

#[inline(always)]
pub fn type_fields(mut t: crate::source_vm::Node) -> i64 {
    return (((t.count / 2u32)) as i64);
}

pub fn form_predicate(heap: &mut crate::source_vm::Heap, op: i64, mut v: crate::value::Value) -> bool {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    if (heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if (op == 59i64) {
        return (crate::value::is_bool(x) && !(crate::value::flag(x)));
    }
    if (op == 58i64) {
        return (crate::value::is_number(x) && (crate::value::num(x) == 0.0f64));
    }
    if !(crate::value::is_object(x)) {
        return false;
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut kind: i8 = n.kind;
    let mut entry: bool = ((kind == 6i8) && (n.length == 1u32));
    return match op {
        47i64 => (((kind == 17i8) && (n.length == 0u32)) || ((kind == 18i8) && (n.length == 0u32))),
        86i64 => (((((kind >= 5i8) && (kind <= 8i8)) || (kind == 12i8)) || (kind == 15i8)) || ((kind == 32i8) && record_value(heap, x))),
        64i64 => ((((kind == 6i8) && !(entry)) || (kind == 7i8)) || (kind == 8i8)),
        83i64 => (kind == 5i8),
        88i64 => entry,
        84i64 => (((kind == 5i8) || (kind == 12i8)) || (kind == 15i8)),
        85i64 => ((((kind == 5i8) || (kind == 6i8)) || (kind == 12i8)) || (kind == 15i8)),
        87i64 => (kind == 6i8),
        62i64 => (kind == 30i8),
        103i64 => (((kind == 7i8) || (kind == 8i8)) && (n.length == 0u32)),
        122i64 => (((kind == 7i8) || (kind == 8i8)) && host_keys(heap, n)),
        _ => false,
    };
}

pub fn record_value(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return (struct_value(heap, v) && ({ let _a0 = crate::source_vm::form_value(heap, v); struct_type_node(&*(heap), _a0) }.length == 1u32));
}

pub fn struct_value(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    return (crate::value::is_object(x) && ({ let _a0 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a0) }.kind == 32i8));
}

#[inline(always)]
pub fn struct_type_node(heap: &crate::source_vm::Heap, mut x: crate::value::Value) -> crate::source_vm::Node {
    return { let _a0 = ((crate::value::id({ let _a1 = ((crate::value::id(x)) as i64); crate::source_vm::node(heap, _a1) }.value)) as i64); *(crate::source_vm::node(heap, _a0)) };
}

pub fn host_keys(heap: &mut crate::source_vm::Heap, mut n: crate::source_vm::Node) -> bool {
    let mut stride: i64 = if (n.kind == 7i8) {
        2i64
    } else { 1i64 };
    if !({ let _a0 = (((n.count) as i64) / stride); crate::source_vm::charge(heap, _a0) }) {
        return false;
    }
    for i in 0i64..((((n.count) as i64) / stride)) {
        let mut k: crate::value::Value = { let _a1 = { let _a2 = (((n.start) as i64)).wrapping_add((i).wrapping_mul(stride)); crate::source_vm::slot(&*(heap), _a2) }; crate::source_vm::form_value(heap, _a1) };
        if !(crate::value::is_object(k)) {
            continue;
        }
        let mut kind: i8 = { let _a3 = ((crate::value::id(k)) as i64); crate::source_vm::node(&*(heap), _a3) }.kind;
        if !(((((((kind >= 5i8) && (kind <= 10i8)) || (kind == 12i8)) || (kind == 15i8)) || (kind == 19i8)) || (kind == 30i8))) {
            return true;
        }
    }
    return false;
}

pub fn record_count(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value) -> i64 {
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    return (((n.count).wrapping_add(if crate::value::is_object(n.namespace_value) {
        ({ let _a1 = ((crate::value::id(n.namespace_value)) as i64); crate::source_vm::node(&*(heap), _a1) }.count / 2u32)
    } else { 0u32 })) as i64);
}

pub fn record_get(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, mut k: crate::value::Value, mut fallback: crate::value::Value) -> crate::value::Value {
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut i: i64 = { let _a1 = struct_type_node(&*(heap), x); record_field(heap, _a1, k) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (i >= 0i64) {
        return { let _a2 = (((n.start) as i64)).wrapping_add(i); crate::source_vm::slot(&*(heap), _a2) };
    }
    let mut at: i64 = { let _a3 = n.namespace_value; ext_index(heap, _a3, k) };
    return if (at >= 0i64) {
        { let _a4 = (((({ let _a5 = ((crate::value::id(n.namespace_value)) as i64); crate::source_vm::node(&*(heap), _a5) }.start) as i64)).wrapping_add((at).wrapping_mul(2i64))).wrapping_add(1i64); crate::source_vm::slot(&*(heap), _a4) }
    } else { fallback };
}

pub fn record_field(heap: &mut crate::source_vm::Heap, mut t: crate::source_vm::Node, mut k: crate::value::Value) -> i64 {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, k);
    if ((crate::source_vm::form_kind(heap, x) != 10i64) || (crate::value::tag({ let _a0 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a0) }.namespace_value) > 1i64)) {
        return -1i64;
    }
    return { let _a1 = { let _a2 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a2) }.value; field_named(heap, t, _a1) };
}

pub fn field_named(heap: &mut crate::source_vm::Heap, mut t: crate::source_vm::Node, mut name: crate::value::Value) -> i64 {
    let mut fields: i64 = type_fields(t);
    if !(crate::source_vm::charge(heap, fields)) {
        return -1i64;
    }
    for i in 0i64..(fields) {
        if { let _a0 = { let _a1 = (((t.start) as i64)).wrapping_add(i); crate::source_vm::slot(&*(heap), _a1) }; crate::source_vm::equal(heap, _a0, name) } {
            return i;
        }
    }
    return -1i64;
}

pub fn ext_index(heap: &mut crate::source_vm::Heap, mut ext: crate::value::Value, mut k: crate::value::Value) -> i64 {
    if !(crate::value::is_object(ext)) {
        return -1i64;
    }
    let mut e: crate::source_vm::Node = { let _a0 = ((crate::value::id(ext)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    for i in 0u32..((e.count / 2u32)) {
        if { let _a1 = { let _a2 = (((e.start).wrapping_add((i).wrapping_mul(2u32))) as i64); crate::source_vm::slot(&*(heap), _a2) }; crate::source_vm::form_equal(heap, _a1, k, 0i64) } {
            return ((i) as i64);
        }
        if (heap.fault != crate::source_vm::Fault::None) {
            return -1i64;
        }
    }
    return -1i64;
}

pub fn struct_equal(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, mut y: crate::value::Value, depth: i64) -> bool {
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut m: crate::source_vm::Node = { let _a1 = ((crate::value::id(y)) as i64); *(crate::source_vm::node(&*(heap), _a1)) };
    let mut t: crate::source_vm::Node = { let _a2 = ((crate::value::id(n.value)) as i64); *(crate::source_vm::node(&*(heap), _a2)) };
    let mut u: crate::source_vm::Node = { let _a3 = ((crate::value::id(m.value)) as i64); *(crate::source_vm::node(&*(heap), _a3)) };
    if ((t.function != 0u32) && (u.function != 0u32)) {
        return (((t.function == u.function) && { let _a4 = t.value; let _a5 = u.value; crate::source_vm::equal(heap, _a4, _a5) }) && { let _a6 = { let _a7 = ((((n.start).wrapping_add(t.function)).wrapping_sub(1u32)) as i64); crate::source_vm::slot(&*(heap), _a7) }; let _a8 = { let _a9 = ((((m.start).wrapping_add(u.function)).wrapping_sub(1u32)) as i64); crate::source_vm::slot(&*(heap), _a9) }; let _a10 = (depth).wrapping_add(1i64); crate::source_vm::form_equal(heap, _a6, _a8, _a10) });
    }
    if (((t.length != 1u32) || !((n.value == m.value))) || (n.count != m.count)) {
        return false;
    }
    for i in 0u32..(n.count) {
        if !({ let _a11 = { let _a12 = (((n.start).wrapping_add(i)) as i64); crate::source_vm::slot(&*(heap), _a12) }; let _a13 = { let _a14 = (((m.start).wrapping_add(i)) as i64); crate::source_vm::slot(&*(heap), _a14) }; let _a15 = (depth).wrapping_add(1i64); crate::source_vm::form_equal(heap, _a11, _a13, _a15) }) {
            return false;
        }
    }
    return { let _a16 = n.namespace_value; let _a17 = m.namespace_value; let _a18 = (depth).wrapping_add(1i64); crate::source_vm::form_equal(heap, _a16, _a17, _a18) };
}

pub fn record_contains(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, mut k: crate::value::Value) -> bool {
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut i: i64 = { let _a1 = struct_type_node(&*(heap), x); record_field(heap, _a1, k) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    return ((i >= 0i64) || ({ let _a2 = n.namespace_value; ext_index(heap, _a2, k) } >= 0i64));
}

pub fn record_assoc(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, mut k: crate::value::Value, mut v: crate::value::Value) -> crate::value::Value {
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut i: i64 = { let _a1 = struct_type_node(&*(heap), x); record_field(heap, _a1, k) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (i >= 0i64) {
        return { let _a2 = n.namespace_value; record_like(heap, x, i, v, _a2) };
    }
    let mut ext: crate::value::Value = if crate::value::is_object(n.namespace_value) {
        { let _a3 = n.namespace_value; crate::source_vm::form_assoc(heap, _a3, k, v) }
    } else { { let _a4: [crate::value::Value; 2] = [k, v]; let _a5 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(heap, 7i64, &_a4[..], _a5) } };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    return { let _a6 = crate::value::js_undefined(); record_like(heap, x, -1i64, _a6, ext) };
}

pub fn record_like(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, i: i64, mut v: crate::value::Value, mut ext: crate::value::Value) -> crate::value::Value {
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut fields: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (fields).append_slice(&({ let _a1 = ((n.start) as i64); let _a2 = ((n.count) as i64); crate::source_vm::run__cref_Heap_i64(&*(heap), _a1, _a2) })[..]);
    if (i >= 0i64) {
        fields[(i) as usize] = v;
    }
    return { let _a3 = { let _a4: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a4, &(heap.extras)[..]) }; record_copy(heap, x, &(fields)[..], _a3, ext) };
}

pub fn record_copy(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, fields: &[crate::value::Value], mut meta: crate::value::Value, mut ext: crate::value::Value) -> crate::value::Value {
    let mut own: crate::value::Value = { let _a0 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a0) }.value;
    let mut ty: crate::value::Value = copy_type(heap, own);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (ty == own) {
        return make_struct(heap, ty, fields, meta, ext);
    }
    let mut args: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::from_slice(&[ty]);
    (args).append_slice(&(fields)[..]);
    { let _pv1 = if crate::value::is_object(meta) {
        meta
    } else { crate::source_vm::nil() }; (args).push(_pv1) };
    (args).push(ext);
    return new_struct(heap, &(args)[..]);
}

pub fn copy_type(heap: &mut crate::source_vm::Heap, mut ty: crate::value::Value) -> crate::value::Value {
    if (!(crate::source_vm::initialized({ let _a0 = ((crate::value::id(ty)) as i64); crate::source_vm::node(&*(heap), _a0) })) || !(crate::value::is_object(heap.global))) {
        return ty;
    }
    let (mut roots, mut held) = { let _a1 = heap.global; let _a2 = crate::source_vm::key_named(heap, b"__lightCompilerRoots" as &[u8]); crate::source_vm::own_property(heap, _a1, _a2) };
    if (((heap.fault != crate::source_vm::Fault::None) || !(held)) || !(crate::value::is_object(roots))) {
        return ty;
    }
    let (mut current, mut found) = { let _a3 = { let _a4 = ((crate::value::id(ty)) as i64); crate::source_vm::node(&*(heap), _a4) }.value; crate::source_vm::own_property(heap, roots, _a3) };
    if ((heap.fault != crate::source_vm::Fault::None) || !(found)) {
        return ty;
    }
    let mut c: crate::value::Value = crate::source_vm::form_value(heap, current);
    if (crate::source_vm::form_kind(heap, c) != 31i64) {
        if (heap.fault == crate::source_vm::Fault::None) {
            heap.fault = crate::source_vm::Fault::TypeError;
        }
        return crate::value::js_undefined();
    }
    return c;
}

pub fn make_struct(heap: &mut crate::source_vm::Heap, mut ty: crate::value::Value, fields: &[crate::value::Value], mut meta: crate::value::Value, mut ext: crate::value::Value) -> crate::value::Value {
    let mut t: crate::source_vm::Node = { let _a0 = ((crate::value::id(ty)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut extension: crate::value::Value = if (crate::value::is_object(ext) && (crate::source_vm::form_count(heap, ext) > 0i64)) {
        ext
    } else { crate::source_vm::nil() };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (!({ let _a1 = ((fields).len() as i64); crate::source_vm::values_fit(&*(heap), _a1) }) || !(crate::source_vm::nodes_fit(&*(heap), 1i64))) {
        crate::source_vm::memory(heap);
        return crate::value::js_undefined();
    }
    if !({ let _a2 = ((fields).len() as i64); crate::source_vm::charge(heap, _a2) }) {
        return crate::value::js_undefined();
    }
    for &v in (fields)[..].iter() {
        if !(crate::source_vm::valid(heap, v)) {
            return crate::value::js_undefined();
        }
    }
    let mut s: crate::value::Value = { let _a3 = crate::source_vm::with_metadata(crate::source_vm::Node { kind: 32i8, flags: if (t.length != 2u32) {
        2u8
    } else { 0u8 }, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: ((((heap.values).len() as i64)) as u32), count: ((((fields).len() as i64)) as u32), value: ty, namespace_value: extension, }, crate::source_vm::compact_link(meta)); crate::source_vm::allocate(heap, _a3) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    { let _a4 = crate::value::js_undefined(); crate::source_vm::add_values(heap, fields, 0i64, _a4) };
    return s;
}

pub fn new_struct(heap: &mut crate::source_vm::Heap, args: &[crate::value::Value]) -> crate::value::Value {
    if (((args).len() as i64) == 0i64) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut ty: crate::value::Value = { let _a0 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); crate::source_vm::form_value(heap, _a0) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (crate::source_vm::form_kind(heap, ty) != 31i64) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut t: crate::source_vm::Node = { let _a1 = ((crate::value::id(ty)) as i64); *(crate::source_vm::node(&*(heap), _a1)) };
    let mut n: i64 = type_fields(t);
    if !(crate::source_vm::charge(heap, n)) {
        return crate::value::js_undefined();
    }
    let mut fields: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for i in 0i64..(n) {
        { let _pv2 = if ((i).wrapping_add(1i64) < ((args).len() as i64)) {
            bbp_rt::idx_nobc(&(args)[..], ((i).wrapping_add(1i64)) as usize)
        } else { crate::value::js_undefined() }; (fields).push(_pv2) };
    }
    if (t.length == 2u32) {
        for i in 0i64..(n) {
            if (last_member(heap, t, i) != i) {
                { let _ix3 = (i) as usize; let _rhs4 = crate::value::js_undefined(); fields[_ix3] = _rhs4; }
            }
        }
    }
    let mut meta: crate::value::Value = crate::value::js_undefined();
    let mut ext: crate::value::Value = crate::source_vm::nil();
    if (t.length == 1u32) {
        if ((n).wrapping_add(1i64) < ((args).len() as i64)) {
            meta = { let _a5 = args[((n).wrapping_add(1i64)) as usize]; record_map(heap, _a5) };
        }
        if ((n).wrapping_add(2i64) < ((args).len() as i64)) {
            let mut m: crate::value::Value = { let _a6 = args[((n).wrapping_add(2i64)) as usize]; record_map(heap, _a6) };
            if crate::value::is_object(m) {
                ext = m;
            }
        }
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    return make_struct(heap, ty, &(fields)[..], meta, ext);
}

pub fn last_member(heap: &mut crate::source_vm::Heap, mut t: crate::source_vm::Node, i: i64) -> i64 {
    let mut fields: i64 = type_fields(t);
    let mut member: crate::value::Value = { let _a0 = ((((t.start) as i64)).wrapping_add(fields)).wrapping_add(i); crate::source_vm::slot(&*(heap), _a0) };
    let mut j: i64 = (fields).wrapping_sub(1i64);
    while (j > i) {
        if { let _a1 = { let _a2 = ((((t.start) as i64)).wrapping_add(fields)).wrapping_add(j); crate::source_vm::slot(&*(heap), _a2) }; crate::source_vm::equal(heap, _a1, member) } {
            return j;
        }
        j = (j).wrapping_sub(1i64);
    }
    return i;
}

pub fn record_map(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    if ((heap.fault != crate::source_vm::Fault::None) || (crate::value::tag(x) <= 1i64)) {
        return crate::value::js_undefined();
    }
    if (crate::source_vm::form_kind(heap, x) != 7i64) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    return x;
}

pub fn struct_hash(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, depth: i64, imported: bool) -> (u32, bool) {
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut t: crate::source_vm::Node = struct_type_node(&*(heap), x);
    if (t.function != 0u32) {
        return { let _a1 = { let _a2 = ((((n.start).wrapping_add(t.function)).wrapping_sub(1u32)) as i64); crate::source_vm::slot(&*(heap), _a2) }; let _a3 = (depth).wrapping_add(1i64); crate::source_vm::form_hash(heap, _a1, _a3, imported) };
    }
    if (t.length != 1u32) {
        return (0u32, false);
    }
    let mut sum: u32 = 0u32;
    for i in 0u32..(n.count) {
        let mut name: crate::value::Value = { let _a4 = (((t.start).wrapping_add(i)) as i64); crate::source_vm::slot(&*(heap), _a4) };
        if !({ let _a5 = crate::source_vm::str_len(&*(heap), name); crate::source_vm::charge(heap, _a5) }) {
            return (0u32, false);
        }
        let mut k: u32 = ({ let _a6 = crate::source_vm::nil(); crate::source_vm::hash_named(&*(heap), name, _a6) }).wrapping_add(2654435769u32);
        let (mut v, mut ok) = { let _a7 = { let _a8 = (((n.start).wrapping_add(i)) as i64); crate::source_vm::slot(&*(heap), _a8) }; let _a9 = (depth).wrapping_add(1i64); crate::source_vm::form_hash(heap, _a7, _a9, imported) };
        if !(ok) {
            return (0u32, false);
        }
        sum = (sum).wrapping_add((k ^ v));
    }
    if crate::value::is_object(n.namespace_value) {
        let mut e: crate::source_vm::Node = { let _a10 = ((crate::value::id(n.namespace_value)) as i64); *(crate::source_vm::node(&*(heap), _a10)) };
        for i in 0u32..((e.count / 2u32)) {
            let (mut k, mut kok) = { let _a11 = { let _a12 = (((e.start).wrapping_add((i).wrapping_mul(2u32))) as i64); crate::source_vm::slot(&*(heap), _a12) }; let _a13 = (depth).wrapping_add(1i64); crate::source_vm::form_hash(heap, _a11, _a13, imported) };
            if !(kok) {
                return (0u32, false);
            }
            let (mut v, mut vok) = { let _a14 = { let _a15 = ((((e.start).wrapping_add((i).wrapping_mul(2u32))).wrapping_add(1u32)) as i64); crate::source_vm::slot(&*(heap), _a15) }; let _a16 = (depth).wrapping_add(1i64); crate::source_vm::form_hash(heap, _a14, _a16, imported) };
            if !(vok) {
                return (0u32, false);
            }
            sum = (sum).wrapping_add((k ^ v));
        }
    }
    if !({ let _a17 = { let _a18 = t.value; crate::source_vm::str_len(&*(heap), _a18) }; crate::source_vm::charge(heap, _a17) }) {
        return (0u32, false);
    }
    return ((sum ^ { let _a19 = t.value; crate::source_vm::string_hash(&*(heap), _a19) }), true);
}

pub fn record_conj_error(heap: &mut crate::source_vm::Heap, mut item: crate::value::Value) -> crate::source_vm::CoreError {
    let mut y: crate::value::Value = crate::source_vm::form_value(heap, item);
    let mut kind: i64 = crate::source_vm::form_kind(heap, y);
    if ((crate::value::tag(y) <= 1i64) || (kind == 7i64)) {
        return crate::source_vm::CoreError::None;
    }
    if (kind == 6i64) {
        return if ({ let _a0 = ((crate::value::id(y)) as i64); crate::source_vm::node(&*(heap), _a0) }.count < 2u32) {
            crate::source_vm::CoreError::OutOfBounds
        } else { crate::source_vm::CoreError::None };
    }
    return crate::source_vm::CoreError::Boundary;
}

pub fn record_conj(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, mut item: crate::value::Value) -> crate::value::Value {
    let mut y: crate::value::Value = crate::source_vm::form_value(heap, item);
    let mut kind: i64 = crate::source_vm::form_kind(heap, y);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (kind == 6i64) {
        let mut e: crate::source_vm::Node = { let _a0 = ((crate::value::id(y)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
        return { let _a1 = { let _a2 = ((e.start) as i64); crate::source_vm::slot(&*(heap), _a2) }; let _a3 = { let _a4 = (((e.start).wrapping_add(1u32)) as i64); crate::source_vm::slot(&*(heap), _a4) }; record_assoc(heap, x, _a1, _a3) };
    }
    if (crate::value::tag(y) <= 1i64) {
        return x;
    }
    let mut out: crate::value::Value = x;
    let mut items: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if !(seq_items(heap, y, &mut items)) {
        return crate::value::js_undefined();
    }
    {
        let mut _fi5: usize = 0;
        while _fi5 < (items).len() {
            let _cur6 = _fi5; _fi5 += 1;
            let entry: crate::value::Value = (items)[_cur6];
            let mut e: crate::source_vm::Node = { let _a7 = ((crate::value::id(crate::source_vm::form_value(heap, entry))) as i64); *(crate::source_vm::node(&*(heap), _a7)) };
            out = { let _a8 = { let _a9 = ((e.start) as i64); crate::source_vm::slot(&*(heap), _a9) }; let _a10 = { let _a11 = (((e.start).wrapping_add(1u32)) as i64); crate::source_vm::slot(&*(heap), _a11) }; record_assoc(heap, out, _a8, _a10) };
            if (heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
        }
    }
    return out;
}

pub fn seq_items(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, out: &mut bbp_rt::ArenaVec<crate::value::Value>) -> bool {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    if (heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if (crate::value::tag(x) <= 1i64) {
        return true;
    }
    if crate::value::is_string(x) {
        let mut len: i64 = crate::source_vm::str_len(&*(heap), x);
        if !(crate::source_vm::charge(heap, len)) {
            return false;
        }
        for i in 0i64..(len) {
            let mut s: crate::value::Value = crate::source_vm::unit_string(heap, x, i);
            if (heap.fault != crate::source_vm::Fault::None) {
                return false;
            }
            (out).push(s);
        }
        return true;
    }
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    if (((kind == 5i64) || (kind == 6i64)) || (kind == 12i64)) {
        let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
        if !({ let _a1 = ((n.count) as i64); crate::source_vm::charge(heap, _a1) }) {
            return false;
        }
        (out).append_slice(&({ let _a2 = ((n.start) as i64); let _a3 = ((n.count) as i64); crate::source_vm::run__cref_Heap_i64(&*(heap), _a2, _a3) })[..]);
        return true;
    }
    if record_value(heap, x) {
        return record_entries(heap, x, out);
    }
    if ((kind != 7i64) && (kind != 8i64)) {
        heap.fault = crate::source_vm::Fault::NativeBoundary;
        return false;
    }
    let mut n: crate::source_vm::Node = { let _a4 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a4)) };
    let mut order: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    if !(crate::source_vm::traversal_order(heap, n, &mut order)) {
        if (heap.fault == crate::source_vm::Fault::None) {
            heap.fault = crate::source_vm::Fault::NativeBoundary;
        }
        return false;
    }
    if !({ let _a5 = ((order).len() as i64); crate::source_vm::charge(heap, _a5) }) {
        return false;
    }
    if (kind == 8i64) {
        for &i in (order)[..].iter() {
            { let _pv6 = { let _a7 = (((n.start) as i64)).wrapping_add(i); crate::source_vm::slot(&*(heap), _a7) }; (out).push(_pv6) };
        }
        return true;
    }
    if (!({ let _a8 = (((order).len() as i64)).wrapping_mul(2i64); crate::source_vm::values_fit(&*(heap), _a8) }) || !({ let _a9 = ((order).len() as i64); crate::source_vm::nodes_fit(&*(heap), _a9) })) {
        crate::source_vm::memory(heap);
        return false;
    }
    {
        let mut _fi10: usize = 0;
        while _fi10 < (order).len() {
            let _cur11 = _fi10; _fi10 += 1;
            let i: i64 = (order)[_cur11];
            let mut e: crate::value::Value = { let _a12 = crate::source_vm::Node { kind: 6i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 1u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; let _pair = { let _a13 = (((n.start) as i64)).wrapping_add((i).wrapping_mul(2i64)); let _r = crate::source_vm::run__cref_Heap_i64(&*(heap), _a13, 2i64); [_r[0], _r[1]] }; crate::source_vm::form_collection(heap, 6i64, &_pair[..], _a12) };
            if (heap.fault != crate::source_vm::Fault::None) {
                return false;
            }
            (out).push(e);
        }
    }
    return true;
}

pub fn record_entries(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, out: &mut bbp_rt::ArenaVec<crate::value::Value>) -> bool {
    let mut pairs: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if !(record_pairs(heap, x, &mut pairs)) {
        return false;
    }
    if (!({ let _a0 = ((pairs).len() as i64); crate::source_vm::values_fit(&*(heap), _a0) }) || !({ let _a1 = (((pairs).len() as i64) / 2i64); crate::source_vm::nodes_fit(&*(heap), _a1) })) {
        crate::source_vm::memory(heap);
        return false;
    }
    for i in 0i64..((((pairs).len() as i64) / 2i64)) {
        let mut e: crate::value::Value = { let _a2 = crate::source_vm::Node { kind: 6i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 1u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(heap, 6i64, &(pairs)[((i).wrapping_mul(2i64)) as usize..(((i).wrapping_mul(2i64)).wrapping_add(2i64)) as usize], _a2) };
        if (heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        (out).push(e);
    }
    return true;
}

pub fn record_pairs(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, out: &mut bbp_rt::ArenaVec<crate::value::Value>) -> bool {
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut t: crate::source_vm::Node = struct_type_node(&*(heap), x);
    if !({ let _a1 = ((n.count) as i64); crate::source_vm::charge(heap, _a1) }) {
        return false;
    }
    for i in 0i64..(type_fields(t)) {
        let mut key: crate::value::Value = { let _a2 = { let _a3 = (((t.start) as i64)).wrapping_add(i); crate::source_vm::slot(&*(heap), _a3) }; field_keyword(heap, _a2) };
        if (heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        (out).push(key);
        { let _pv4 = { let _a5 = (((n.start) as i64)).wrapping_add(i); crate::source_vm::slot(&*(heap), _a5) }; (out).push(_pv4) };
    }
    if !(crate::value::is_object(n.namespace_value)) {
        return true;
    }
    let mut e: crate::source_vm::Node = { let _a6 = ((crate::value::id(n.namespace_value)) as i64); *(crate::source_vm::node(&*(heap), _a6)) };
    let mut order: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    if !(crate::source_vm::traversal_order(heap, e, &mut order)) {
        if (heap.fault == crate::source_vm::Fault::None) {
            heap.fault = crate::source_vm::Fault::NativeBoundary;
        }
        return false;
    }
    for &i in (order)[..].iter() {
        { let _pv7 = { let _a8 = (((e.start) as i64)).wrapping_add((i).wrapping_mul(2i64)); crate::source_vm::slot(&*(heap), _a8) }; (out).push(_pv7) };
        { let _pv9 = { let _a10 = ((((e.start) as i64)).wrapping_add((i).wrapping_mul(2i64))).wrapping_add(1i64); crate::source_vm::slot(&*(heap), _a10) }; (out).push(_pv9) };
    }
    return true;
}

pub fn field_keyword(heap: &mut crate::source_vm::Heap, mut name: crate::value::Value) -> crate::value::Value {
    return { let _a0 = crate::source_vm::Node { kind: 10i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: name, namespace_value: crate::source_vm::nil(), }; crate::source_vm::allocate(heap, _a0) };
}

pub fn record_with_meta(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, mut m: crate::value::Value) -> crate::value::Value {
    let mut meta: crate::value::Value = record_map(heap, m);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut fields: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (fields).append_slice(&({ let _a1 = ((n.start) as i64); let _a2 = ((n.count) as i64); crate::source_vm::run__cref_Heap_i64(&*(heap), _a1, _a2) })[..]);
    return { let _a3 = n.namespace_value; record_copy(heap, x, &(fields)[..], meta, _a3) };
}

pub fn new_sequence(heap: &mut crate::source_vm::Heap, items: &[crate::value::Value]) -> crate::value::Value {
    if (!({ let _a0 = ((items).len() as i64); crate::source_vm::values_fit(&*(heap), _a0) }) || !(crate::source_vm::nodes_fit(&*(heap), 1i64))) {
        crate::source_vm::memory(heap);
        return crate::value::js_undefined();
    }
    if !({ let _a1 = ((items).len() as i64); crate::source_vm::charge(heap, _a1) }) {
        return crate::value::js_undefined();
    }
    let mut start: i64 = ((heap.values).len() as i64);
    let mut result: crate::value::Value = { let _a2 = crate::source_vm::Node { kind: 12i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: ((start) as u32), count: ((((items).len() as i64)) as u32), value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a2) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    { let _a3 = crate::value::js_undefined(); crate::source_vm::add_values(heap, items, 0i64, _a3) };
    return result;
}

pub fn form_name(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, qualifier: bool) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (kind == 31i64) {
        return if qualifier {
            crate::source_vm::nil()
        } else { { let _a0 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a0) }.value };
    }
    if ((kind == 34i64) && { let _a1 = ((crate::value::id(x)) as i64); crate::regexp_object::shared_regexp(&*(heap), _a1) }) {
        return if qualifier {
            crate::source_vm::nil()
        } else { crate::source_vm::text(heap, b"regex" as &[u8]) };
    }
    if ((kind != 10i64) && (kind != 9i64)) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut n: crate::source_vm::Node = { let _a2 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a2)) };
    return if qualifier {
        n.namespace_value
    } else { n.value };
}

pub fn clj_keyword(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (kind == 10i64) {
        return v;
    }
    if (kind == 9i64) {
        let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
        return { let _a1 = n.namespace_value; let _a2 = n.value; new_named(heap, 10i64, _a1, _a2) };
    }
    if !(crate::value::is_string(x)) {
        return crate::source_vm::nil();
    }
    let mut units: bbp_rt::ArenaVec<u16> = crate::source_vm::utf16(&*(heap), x);
    if !({ let _a3 = ((units).len() as i64); crate::source_vm::charge(heap, _a3) }) {
        return crate::value::js_undefined();
    }
    let mut slashes: i64 = 0i64;
    let mut at: i64 = -1i64;
    for (_i4, &c) in (units)[..].iter().enumerate() {
        let i: i64 = _i4 as i64;
        if (c == 47u16) {
            slashes = (slashes).wrapping_add(1i64);
            if (at < 0i64) {
                at = i;
            }
        }
    }
    if ((slashes != 1i64) || (((units).len() as i64) == 1i64)) {
        return { let _a5 = crate::source_vm::nil(); new_named(heap, 10i64, _a5, x) };
    }
    let mut ns: crate::value::Value = crate::source_vm::string(heap, &(units)[(0i64) as usize..(at) as usize]);
    let mut name: crate::value::Value = if (heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::string(heap, &(units)[((at).wrapping_add(1i64)) as usize..])
    } else { crate::value::js_undefined() };
    return new_named(heap, 10i64, ns, name);
}

pub fn new_named(heap: &mut crate::source_vm::Heap, kind: i64, mut ns: crate::value::Value, mut name: crate::value::Value) -> crate::value::Value {
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if !(crate::source_vm::named_supported(heap, ns, name)) {
        if (heap.fault == crate::source_vm::Fault::None) {
            heap.fault = crate::source_vm::Fault::NativeBoundary;
        }
        return crate::value::js_undefined();
    }
    return { let _a0 = crate::source_vm::Node { kind: ((kind) as i8), flags: if (kind == 10i64) {
        1u8
    } else { 0u8 }, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: name, namespace_value: if crate::value::is_string(ns) {
        ns
    } else { crate::source_vm::nil() }, }; crate::source_vm::allocate(heap, _a0) };
}

pub fn name_error(heap: &mut crate::source_vm::Heap, op: i64, args: &[crate::value::Value]) -> crate::source_vm::CoreError {
    if (op == 40i64) {
        let mut x: crate::value::Value = { let _a0 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); crate::source_vm::form_value(heap, _a0) };
        let mut kind: i64 = crate::source_vm::form_kind(heap, x);
        return if ((crate::value::is_string(x) || (kind == 9i64)) || (kind == 10i64)) {
            crate::source_vm::CoreError::None
        } else { crate::source_vm::CoreError::SymbolConversion };
    }
    let mut keyword: bool = (op == 39i64);
    let mut ns: crate::value::Value = if keyword {
        { let _a1 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); keyword_part(heap, _a1) }
    } else { { let _a2 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); crate::source_vm::form_value(heap, _a2) } };
    let mut name: crate::value::Value = if keyword {
        { let _a3 = args[(1i64) as usize]; keyword_part(heap, _a3) }
    } else { { let _a4 = args[(1i64) as usize]; crate::source_vm::form_value(heap, _a4) } };
    if (((crate::value::tag(ns) > 1i64) && !(crate::value::is_string(ns))) || !(crate::value::is_string(name))) {
        return if keyword {
            crate::source_vm::CoreError::KeywordArgs
        } else { crate::source_vm::CoreError::SymbolArgs };
    }
    return crate::source_vm::CoreError::None;
}

pub fn keyword_part(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    return if ((kind == 10i64) || (kind == 9i64)) {
        { let _a0 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a0) }.value
    } else { x };
}

pub fn clj_symbol(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (kind == 9i64) {
        return v;
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    if (kind == 10i64) {
        let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
        if crate::value::is_string(n.namespace_value) {
            { let _a1 = n.namespace_value; crate::source_vm::append_utf16(&*(heap), _a1, &mut units) };
            (units).push(47u16);
        }
        { let _a2 = n.value; crate::source_vm::append_utf16(&*(heap), _a2, &mut units) };
    } else {
        crate::source_vm::append_utf16(&*(heap), x, &mut units);
    }
    if !({ let _a3 = ((units).len() as i64); crate::source_vm::charge(heap, _a3) }) {
        return crate::value::js_undefined();
    }
    let mut at: i64 = -1i64;
    for (_i4, &c) in (units)[..].iter().enumerate() {
        let i: i64 = _i4 as i64;
        if (c == 47u16) {
            at = i;
            break;
        }
    }
    if (at < 1i64) {
        return { let _a5 = crate::source_vm::nil(); let _a6 = if (kind == 10i64) {
            crate::source_vm::string(heap, &(units)[..])
        } else { x }; new_named(heap, 9i64, _a5, _a6) };
    }
    let mut ns: crate::value::Value = crate::source_vm::string(heap, &(units)[(0i64) as usize..(at) as usize]);
    let mut name: crate::value::Value = if (heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::string(heap, &(units)[((at).wrapping_add(1i64)) as usize..])
    } else { crate::value::js_undefined() };
    return new_named(heap, 9i64, ns, name);
}

pub fn clj_cons(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, mut coll: crate::value::Value) -> crate::value::Value {
    let mut c: crate::value::Value = crate::source_vm::form_value(heap, coll);
    let mut kind: i64 = crate::source_vm::form_kind(heap, c);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut items: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (items).push(x);
    if (crate::value::tag(c) <= 1i64) {
        return { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(heap, 5i64, &(items)[..], _a0) };
    }
    let mut tail: crate::value::Value = if ((kind == 5i64) || (kind == 12i64)) {
        coll
    } else { crate::source_vm::form_sequence(heap, c, 0i64, true) };
    if !(seq_items(heap, tail, &mut items)) {
        return crate::value::js_undefined();
    }
    return { let _a1 = crate::source_vm::Node { kind: 5i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 1u32, start: 0u32, count: 0u32, value: tail, namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(heap, 5i64, &(items)[..], _a1) };
}

pub fn seq_list(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut items: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if !(seq_items(heap, v, &mut items)) {
        return crate::value::js_undefined();
    }
    return { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(heap, 5i64, &(items)[..], _a0) };
}

pub fn clj_drop(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, mut count: crate::value::Value) -> crate::value::Value {
    let mut k: crate::value::Value = crate::source_vm::form_value(heap, count);
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (!(crate::value::is_number(k)) || !((crate::value::num(k) >= 1.0f64))) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    if ((kind != 6i64) && (kind != 12i64)) {
        return crate::source_vm::nil();
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    if crate::source_vm::integer_range(n) {
        return crate::source_vm::nil();
    }
    if (crate::value::num(k) >= ((n.count) as f64)) {
        return { let _a1 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(heap, 5i64, &[], _a1) };
    }
    let mut skip: i64 = ((crate::value::num(k)) as i64);
    return { let _a2 = crate::source_vm::Node { kind: 12i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: (((((n.start) as i64)).wrapping_add(skip)) as u32), count: (((((n.count) as i64)).wrapping_sub(skip)) as u32), value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a2) };
}

pub fn stack_error(heap: &mut crate::source_vm::Heap, op: i64, mut v: crate::value::Value) -> crate::source_vm::CoreError {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    if (crate::value::tag(x) <= 1i64) {
        return crate::source_vm::CoreError::None;
    }
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    let mut cons: bool = ((kind == 5i64) && ({ let _a0 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a0) }.length == 1u32));
    if (((kind != 5i64) && (kind != 6i64)) || cons) {
        return if (op == 90i64) {
            crate::source_vm::CoreError::PeekType
        } else { crate::source_vm::CoreError::PopType };
    }
    if ((op == 94i64) && ({ let _a1 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a1) }.count == 0u32)) {
        return if (kind == 5i64) {
            crate::source_vm::CoreError::PopEmptyList
        } else { crate::source_vm::CoreError::PopEmptyVector };
    }
    return crate::source_vm::CoreError::None;
}

pub fn clj_peek(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    if (crate::value::tag(x) <= 1i64) {
        return crate::source_vm::nil();
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    if (n.count == 0u32) {
        return crate::source_vm::nil();
    }
    return { let _a1 = (((n.start).wrapping_add(if (n.kind == 5i8) {
        0u32
    } else { (n.count).wrapping_sub(1u32) })) as i64); crate::source_vm::slot(&*(heap), _a1) };
}

pub fn clj_pop(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    if (crate::value::tag(x) <= 1i64) {
        return crate::source_vm::nil();
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    if (n.kind == 5i8) {
        return crate::source_vm::form_sequence(heap, x, 1i64, false);
    }
    let mut made: crate::source_vm::Node = n;
    crate::source_vm::set_form_origin(&mut made, -1i64);
    made.count = (n.count).wrapping_sub(1u32);
    made.length = 0u32;
    return crate::source_vm::allocate(heap, made);
}

pub fn removal_error(heap: &mut crate::source_vm::Heap, op: i64, mut v: crate::value::Value) -> crate::source_vm::CoreError {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    if (crate::value::tag(x) <= 1i64) {
        return crate::source_vm::CoreError::None;
    }
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    if (op == 30i64) {
        return if ((kind == 7i64) || record_value(heap, x)) {
            crate::source_vm::CoreError::None
        } else { crate::source_vm::CoreError::DissocType };
    }
    return if (kind == 8i64) {
        crate::source_vm::CoreError::None
    } else { crate::source_vm::CoreError::DisjType };
}

pub fn record_dissoc(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value, mut k: crate::value::Value) -> crate::value::Value {
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut i: i64 = { let _a1 = struct_type_node(&*(heap), x); record_field(heap, _a1, k) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (i >= 0i64) {
        let mut m: crate::value::Value = record_as_map(heap, x);
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if crate::value::is_object({ let _a2: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a2, &(heap.extras)[..]) }) {
            let mut made: crate::source_vm::Node = { let _a3 = ((crate::value::id(m)) as i64); *(crate::source_vm::node(&*(heap), _a3)) };
            crate::source_vm::set_form_origin(&mut made, -1i64);
            m = { let _a4 = crate::source_vm::compact_link({ let _a5: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a5, &(heap.extras)[..]) }); crate::source_vm::allocate_meta(heap, made, _a4) };
        }
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        return form_remove(heap, m, k, false);
    }
    let mut ext: crate::value::Value = if crate::value::is_object(n.namespace_value) {
        { let _a6 = n.namespace_value; form_remove(heap, _a6, k, false) }
    } else { crate::source_vm::nil() };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    return { let _a7 = crate::value::js_undefined(); record_like(heap, x, -1i64, _a7, ext) };
}

pub fn record_as_map(heap: &mut crate::source_vm::Heap, mut x: crate::value::Value) -> crate::value::Value {
    let mut pairs: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if !(record_pairs(heap, x, &mut pairs)) {
        return crate::value::js_undefined();
    }
    let mut out: crate::value::Value = crate::source_vm::empty_literal(heap, 7i64);
    for i in 0i64..((((pairs).len() as i64) / 2i64)) {
        out = { let _a0 = pairs[((i).wrapping_mul(2i64)) as usize]; let _a1 = pairs[(((i).wrapping_mul(2i64)).wrapping_add(1i64)) as usize]; crate::source_vm::form_assoc(heap, out, _a0, _a1) };
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    return out;
}

pub fn form_remove(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, mut k: crate::value::Value, set: bool) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (crate::value::tag(x) <= 1i64) {
        return crate::source_vm::nil();
    }
    if (kind != if set {
        8i64
    } else { 7i64 }) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut stride: i64 = if set {
        1i64
    } else { 2i64 };
    let mut routes: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if crate::source_vm::hash_ordered(n) {
        let mut at: i64 = { let _a1: crate::source_vm::Node = *(&n); crate::source_vm::route_start(&*(heap), &_a1) };
        let mut words: bbp_rt::ArenaVec<u32> = bbp_rt::ArenaVec::new();
        let mut hashed: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
        if (at >= 0i64) {
            (routes).append_slice(&({ let _a2 = (((n.count) as i64) / stride); crate::source_vm::run__cref_Heap_i64(&*(heap), at, _a2) })[..]);
        } else if !(crate::source_vm::imported_routes(heap, n, &mut routes, &mut words, &mut hashed)) {
            return crate::value::js_undefined();
        }
    }
    let mut kept: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut kept_routes: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut routed: bool = false;
    for i in 0i64..((((n.count) as i64) / stride)) {
        let mut key: crate::value::Value = { let _a3 = (((n.start) as i64)).wrapping_add((i).wrapping_mul(stride)); crate::source_vm::slot(&*(heap), _a3) };
        let mut equal: bool = crate::source_vm::form_equal(heap, key, k, 0i64);
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if equal {
            continue;
        }
        if !(crate::source_vm::valid(heap, key)) {
            return crate::value::js_undefined();
        }
        (kept).push(key);
        if !(set) {
            let mut value: crate::value::Value = { let _a4 = ((((n.start) as i64)).wrapping_add((i).wrapping_mul(2i64))).wrapping_add(1i64); crate::source_vm::slot(&*(heap), _a4) };
            if !(crate::source_vm::valid(heap, value)) {
                return crate::value::js_undefined();
            }
            (kept).push(value);
        }
        if (((routes).len() as i64) > 0i64) {
            let mut r: crate::value::Value = routes[(i) as usize];
            routed = (routed || crate::value::is_number(r));
            (kept_routes).push(r);
        }
    }
    if (((kept).len() as i64) == ((n.count) as i64)) {
        return v;
    }
    let mut route_rows: i64 = if routed {
        ((kept_routes).len() as i64)
    } else { 0i64 };
    if (!({ let _a5 = (((kept).len() as i64)).wrapping_add(route_rows); crate::source_vm::values_fit(&*(heap), _a5) }) || !({ let _a6 = if routed {
        2i64
    } else { 1i64 }; crate::source_vm::nodes_fit(&*(heap), _a6) })) {
        crate::source_vm::memory(heap);
        return crate::value::js_undefined();
    }
    if !({ let _a7 = ((kept).len() as i64); crate::source_vm::charge(heap, _a7) }) {
        return crate::value::js_undefined();
    }
    let mut made: crate::source_vm::Node = n;
    crate::source_vm::set_form_origin(&mut made, -1i64);
    made.value = crate::value::js_undefined();
    if routed {
        made.value = { let _a8 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(heap, 6i64, &(kept_routes)[..], _a8) };
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    made.start = ((((heap.values).len() as i64)) as u32);
    made.count = ((((kept).len() as i64)) as u32);
    let mut result: crate::value::Value = crate::source_vm::allocate(heap, made);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    { let _a9 = crate::value::js_undefined(); crate::source_vm::add_values(heap, &(kept)[..], 0i64, _a9) };
    return result;
}

pub fn form_empty(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if ((kind != 7i64) && (kind != 8i64)) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut made: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    crate::source_vm::set_form_origin(&mut made, -1i64);
    made.value = crate::value::js_undefined();
    made.start = ((((heap.values).len() as i64)) as u32);
    made.count = 0u32;
    return crate::source_vm::allocate(heap, made);
}

pub fn form_keys(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if record_value(heap, x) {
        let mut pairs: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
        if !(record_pairs(heap, x, &mut pairs)) {
            return crate::value::js_undefined();
        }
        let mut keys: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
        for i in 0i64..((((pairs).len() as i64) / 2i64)) {
            { let _pv0 = pairs[((i).wrapping_mul(2i64)) as usize]; (keys).push(_pv0) };
        }
        return { let _a1 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(heap, 6i64, &(keys)[..], _a1) };
    }
    if ((kind != 7i64) && (kind != 8i64)) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut n: crate::source_vm::Node = { let _a2 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a2)) };
    let mut stride: i64 = if (kind == 7i64) {
        2i64
    } else { 1i64 };
    let mut order: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    if !(crate::source_vm::traversal_order(heap, n, &mut order)) {
        if (heap.fault == crate::source_vm::Fault::None) {
            heap.fault = crate::source_vm::Fault::NativeBoundary;
        }
        return crate::value::js_undefined();
    }
    let mut keys: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for &i in (order)[..].iter() {
        { let _pv3 = { let _a4 = (((n.start) as i64)).wrapping_add((i).wrapping_mul(stride)); crate::source_vm::slot(&*(heap), _a4) }; (keys).push(_pv3) };
    }
    return { let _a5 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(heap, 6i64, &(keys)[..], _a5) };
}

pub fn exported_meta(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, mut m: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    let mut meta: crate::value::Value = crate::source_vm::form_value(heap, m);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (((kind == 2i64) || (kind == 4i64)) || (kind == 25i64)) {
        heap.fault = crate::source_vm::Fault::NativeBoundary;
        return crate::value::js_undefined();
    }
    if record_value(heap, x) {
        return record_with_meta(heap, x, m);
    }
    if (!((((kind >= 5i64) && (kind <= 9i64)) || (kind == 12i64))) || ((crate::value::tag(meta) > 1i64) && (crate::source_vm::form_kind(heap, meta) != 7i64))) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut none: bool = (crate::value::tag(meta) <= 1i64);
    let mut entry: bool = ((kind == 6i64) && (n.length == 1u32));
    let mut same: bool = if none {
        (crate::value::tag({ let _a1: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a1, &(heap.extras)[..]) }) <= 1i64)
    } else { (crate::value::is_object({ let _a2: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a2, &(heap.extras)[..]) }) && (crate::value::id({ let _a3: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a3, &(heap.extras)[..]) }) == crate::value::id(meta))) };
    if ((same && (kind != 9i64)) && !(entry)) {
        return v;
    }
    let mut made: crate::source_vm::Node = n;
    let mut link: crate::source_vm::NodeLink = crate::source_vm::compact_link(if none {
        crate::value::js_undefined()
    } else { m });
    if ((kind == 7i64) || (kind == 8i64)) {
        made.value = crate::source_vm::kept_routes(heap, n);
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    crate::source_vm::set_form_origin(&mut made, -1i64);
    if (kind == 6i64) {
        made.length = 0u32;
    }
    return crate::source_vm::allocate_meta(heap, made, link);
}

pub fn hash_value(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let (mut h, mut ok) = crate::source_vm::form_hash(heap, v, 0i64, false);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if !(ok) {
        heap.fault = crate::source_vm::Fault::NativeBoundary;
        return crate::value::js_undefined();
    }
    return crate::value::number(signed_word(h));
}

#[inline(always)]
pub fn signed_word(h: u32) -> f64 {
    let mut w: i64 = ((h) as i64);
    let mut s: i64 = if (w >= 2147483648i64) {
        (w).wrapping_sub(4294967296i64)
    } else { w };
    return ((s) as f64);
}

pub fn identity_hash(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    if !(crate::value::is_object(v)) {
        return crate::value::number(0.0f64);
    }
    let mut row: i64 = ((crate::value::id(v)) as i64);
    if (row >= heap.image.nodes) {
        heap.fault = crate::source_vm::Fault::NativeBoundary;
        return crate::value::js_undefined();
    }
    return crate::value::number(signed_word(crate::source_vm::hash_int(((((row).wrapping_add(1i64) & 4294967295i64)) as u32))));
}

pub fn compare_values(heap: &mut crate::source_vm::Heap, mut a: crate::value::Value, mut b: crate::value::Value, r: &mut Rejected, depth: i64) -> (i64, crate::source_vm::CoreError) {
    if !(crate::source_vm::charge(heap, 1i64)) {
        return (0i64, crate::source_vm::CoreError::None);
    }
    if (depth >= 128i64) {
        heap.fault = crate::source_vm::Fault::StackLimit;
        return (0i64, crate::source_vm::CoreError::None);
    }
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, a);
    let mut y: crate::value::Value = crate::source_vm::form_value(heap, b);
    if (heap.fault != crate::source_vm::Fault::None) {
        return (0i64, crate::source_vm::CoreError::None);
    }
    if crate::source_vm::same_value(heap, x, y) {
        return (0i64, crate::source_vm::CoreError::None);
    }
    if (heap.fault != crate::source_vm::Fault::None) {
        return (0i64, crate::source_vm::CoreError::None);
    }
    if (crate::value::tag(x) <= 1i64) {
        return (-1i64, crate::source_vm::CoreError::None);
    }
    if (crate::value::tag(y) <= 1i64) {
        return (1i64, crate::source_vm::CoreError::None);
    }
    if crate::value::is_number(x) {
        if !(crate::value::is_number(y)) {
            r.a = x;
            r.b = y;
            return (0i64, crate::source_vm::CoreError::CompareValues);
        }
        return (if (crate::value::num(x) < crate::value::num(y)) {
            -1i64
        } else if (crate::value::num(x) > crate::value::num(y)) {
            1i64
        } else { 0i64 }, crate::source_vm::CoreError::None);
    }
    let mut xk: i64 = crate::source_vm::form_kind(heap, x);
    let mut yk: i64 = crate::source_vm::form_kind(heap, y);
    if (xk == 36i64) {
        if (yk != 36i64) {
            r.a = x;
            r.b = y;
            return (0i64, crate::source_vm::CoreError::CompareValues);
        }
        if (!({ let _a0: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a1) }); crate::date::intrinsic_date(&*(heap), &_a0) }) || !({ let _a2: crate::source_vm::Node = *({ let _a3 = ((crate::value::id(y)) as i64); crate::source_vm::node(&*(heap), _a3) }); crate::date::intrinsic_date(&*(heap), &_a2) })) {
            return (0i64, crate::source_vm::CoreError::Boundary);
        }
        let mut p: f64 = crate::value::num({ let _a4 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a4) }.value);
        let mut q: f64 = crate::value::num({ let _a5 = ((crate::value::id(y)) as i64); crate::source_vm::node(&*(heap), _a5) }.value);
        return (if (p < q) {
            -1i64
        } else if (p > q) {
            1i64
        } else { 0i64 }, crate::source_vm::CoreError::None);
    }
    let mut xn: bool = ((xk == 10i64) || (xk == 9i64));
    let mut yn: bool = ((yk == 10i64) || (yk == 9i64));
    if (xn || yn) {
        if ((!(xn) || !(yn)) || (xk != yk)) {
            return (0i64, crate::source_vm::CoreError::CompareTypes);
        }
        let mut p: crate::source_vm::Node = { let _a6 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a6)) };
        let mut q: crate::source_vm::Node = { let _a7 = ((crate::value::id(y)) as i64); *(crate::source_vm::node(&*(heap), _a7)) };
        let (mut c, mut e) = { let _a8 = p.namespace_value; let _a9 = q.namespace_value; let _a10 = (depth).wrapping_add(1i64); compare_values(heap, _a8, _a9, r, _a10) };
        if (((c != 0i64) || (e != crate::source_vm::CoreError::None)) || (heap.fault != crate::source_vm::Fault::None)) {
            return (c, e);
        }
        return { let _a11 = p.value; let _a12 = q.value; let _a13 = (depth).wrapping_add(1i64); compare_values(heap, _a11, _a12, r, _a13) };
    }
    if ((xk == 6i64) && (yk == 6i64)) {
        let mut p: crate::source_vm::Node = { let _a14 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a14)) };
        let mut q: crate::source_vm::Node = { let _a15 = ((crate::value::id(y)) as i64); *(crate::source_vm::node(&*(heap), _a15)) };
        if (p.count != q.count) {
            return (if (p.count < q.count) {
                -1i64
            } else { 1i64 }, crate::source_vm::CoreError::None);
        }
        for i in 0u32..(p.count) {
            let (mut c, mut e) = { let _a16 = { let _a17 = (((p.start).wrapping_add(i)) as i64); crate::source_vm::slot(&*(heap), _a17) }; let _a18 = { let _a19 = (((q.start).wrapping_add(i)) as i64); crate::source_vm::slot(&*(heap), _a19) }; let _a20 = (depth).wrapping_add(1i64); compare_values(heap, _a16, _a18, r, _a20) };
            if (((c != 0i64) || (e != crate::source_vm::CoreError::None)) || (heap.fault != crate::source_vm::Fault::None)) {
                return (c, e);
            }
        }
        return (0i64, crate::source_vm::CoreError::None);
    }
    if (crate::value::is_string(x) && crate::value::is_string(y)) {
        let mut p: i64 = crate::source_vm::str_len(&*(heap), x);
        let mut q: i64 = crate::source_vm::str_len(&*(heap), y);
        if !({ let _a21 = crate::gs_std_std::min__i64(p, q); crate::source_vm::charge(heap, _a21) }) {
            return (0i64, crate::source_vm::CoreError::None);
        }
        for i in 0i64..(crate::gs_std_std::min__i64(p, q)) {
            let mut s: u16 = crate::source_vm::unit(&*(heap), x, i);
            let mut t: u16 = crate::source_vm::unit(&*(heap), y, i);
            if (s != t) {
                return (if (s < t) {
                    -1i64
                } else { 1i64 }, crate::source_vm::CoreError::None);
            }
        }
        return (if (p < q) {
            -1i64
        } else if (p > q) {
            1i64
        } else { 0i64 }, crate::source_vm::CoreError::None);
    }
    if (crate::value::is_bool(x) && crate::value::is_bool(y)) {
        return (if (crate::value::flag(x) == crate::value::flag(y)) {
            0i64
        } else if !(crate::value::flag(x)) {
            -1i64
        } else { 1i64 }, crate::source_vm::CoreError::None);
    }
    if ((xk == 1i64) && (yk == 1i64)) {
        return (0i64, crate::source_vm::CoreError::Boundary);
    }
    r.a = x;
    r.b = y;
    return (0i64, crate::source_vm::CoreError::CompareValues);
}

pub fn struct_type(heap: &mut crate::source_vm::Heap, args: &[crate::value::Value], mutable: bool) -> crate::value::Value {
    let mut name: crate::value::Value = { let _a0 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); crate::source_vm::form_value(heap, _a0) };
    let mut record: crate::value::Value = { let _a1 = args[(2i64) as usize]; crate::source_vm::form_value(heap, _a1) };
    let mut members: crate::value::Value = { let _a2 = args[(3i64) as usize]; crate::source_vm::form_value(heap, _a2) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if ((mutable && crate::value::is_bool(record)) && crate::value::flag(record)) {
        heap.fault = crate::source_vm::Fault::NativeBoundary;
        return crate::value::js_undefined();
    }
    if !(crate::value::is_string(name)) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut names: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if !({ let _a3 = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize); struct_names(heap, _a3, &mut names) }) {
        return crate::value::js_undefined();
    }
    let mut fields: i64 = ((names).len() as i64);
    if (crate::value::tag(members) <= 1i64) {
        for i in 0i64..(fields) {
            { let _pv4 = bbp_rt::idx_nobc(&(names)[..], (i) as usize); (names).push(_pv4) };
        }
    } else if !(struct_names(heap, members, &mut names)) {
        return crate::value::js_undefined();
    }
    if (((names).len() as i64) != (fields).wrapping_mul(2i64)) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut key: i64 = 0i64;
    if crate::value::is_number(record) {
        let mut k: f64 = crate::value::num(record);
        if (mutable || !((((k >= 0.0f64) && (k < ((fields) as f64))) && (k == crate::gs_std_math::trunc__f64(k))))) {
            heap.fault = crate::source_vm::Fault::TypeError;
            return crate::value::js_undefined();
        }
        key = (((k) as i64)).wrapping_add(1i64);
    }
    let mut flavor: i64 = if mutable {
        2i64
    } else if (crate::value::is_bool(record) && crate::value::flag(record)) {
        1i64
    } else { 0i64 };
    if (!({ let _a5 = ((names).len() as i64); crate::source_vm::values_fit(&*(heap), _a5) }) || !(crate::source_vm::nodes_fit(&*(heap), 1i64))) {
        crate::source_vm::memory(heap);
        return crate::value::js_undefined();
    }
    let mut t: crate::value::Value = { let _a6 = crate::source_vm::Node { kind: 31i8, flags: 2u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: ((key) as u32), length: ((flavor) as u32), start: ((((heap.values).len() as i64)) as u32), count: ((((names).len() as i64)) as u32), value: name, namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a6) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    { let _a7 = crate::value::js_undefined(); crate::source_vm::add_values(heap, &(names)[..], 0i64, _a7) };
    return t;
}

pub fn struct_names(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, out: &mut bbp_rt::ArenaVec<crate::value::Value>) -> bool {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    let mut kind: i64 = crate::source_vm::form_kind(heap, x);
    if (heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if (((kind != 5i64) && (kind != 6i64)) && (kind != 12i64)) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return false;
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(x)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    if !({ let _a1 = ((n.count) as i64); crate::source_vm::charge(heap, _a1) }) {
        return false;
    }
    for i in 0u32..(n.count) {
        let mut s: crate::value::Value = { let _a2 = { let _a3 = (((n.start).wrapping_add(i)) as i64); crate::source_vm::slot(&*(heap), _a3) }; crate::source_vm::form_value(heap, _a2) };
        if !(crate::value::is_string(s)) {
            if (heap.fault == crate::source_vm::Fault::None) {
                heap.fault = crate::source_vm::Fault::TypeError;
            }
            return false;
        }
        (out).push(s);
    }
    return true;
}

pub fn struct_field(heap: &mut crate::source_vm::Heap, mut s: crate::value::Value, mut name: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, s);
    let mut k: crate::value::Value = crate::source_vm::form_value(heap, name);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (!(struct_value(heap, x)) || !(crate::value::is_string(k))) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut t: crate::source_vm::Node = struct_type_node(&*(heap), x);
    let mut i: i64 = field_named(heap, t, k);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (i < 0i64) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut at: i64 = if (t.length == 2u32) {
        last_member(heap, t, i)
    } else { i };
    return { let _a0 = ((({ let _a1 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a1) }.start) as i64)).wrapping_add(at); crate::source_vm::slot(&*(heap), _a0) };
}

pub fn struct_state(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    return crate::value::number(if (struct_value(heap, x) && !(crate::source_vm::immutable({ let _a0 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a0) }))) {
        1.0f64
    } else { 0.0f64 });
}

pub fn struct_type_of(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    return if struct_value(heap, x) {
        { let _a0 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a0) }.value
    } else { crate::source_vm::nil() };
}

pub fn record_from_map(heap: &mut crate::source_vm::Heap, mut ty: crate::value::Value, mut m: crate::value::Value) -> crate::value::Value {
    let mut t: crate::value::Value = crate::source_vm::form_value(heap, ty);
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, m);
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if ((crate::source_vm::form_kind(heap, t) != 31i64) || ({ let _a0 = ((crate::value::id(t)) as i64); crate::source_vm::node(&*(heap), _a0) }.length != 1u32)) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut source: crate::value::Value = x;
    if (crate::value::tag(x) <= 1i64) {
        source = crate::source_vm::empty_literal(heap, 7i64);
    } else if record_value(heap, x) {
        source = record_as_map(heap, x);
    } else if (crate::source_vm::form_kind(heap, x) != 7i64) {
        heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut tn: crate::source_vm::Node = { let _a1 = ((crate::value::id(t)) as i64); *(crate::source_vm::node(&*(heap), _a1)) };
    let mut fields: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut ext: crate::value::Value = source;
    for i in 0i64..(type_fields(tn)) {
        let mut key: crate::value::Value = { let _a2 = { let _a3 = (((tn.start) as i64)).wrapping_add(i); crate::source_vm::slot(&*(heap), _a3) }; field_keyword(heap, _a2) };
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        { let _pv4 = { let _a5 = crate::source_vm::nil(); crate::source_vm::form_get(heap, source, key, _a5) }; (fields).push(_pv4) };
        ext = form_remove(heap, ext, key, false);
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    return { let _a6 = crate::value::js_undefined(); make_struct(heap, t, &(fields)[..], _a6, ext) };
}

pub fn entry_value(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    return ((crate::value::is_object(x) && ({ let _a0 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a0) }.kind == 6i8)) && ({ let _a1 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(heap), _a1) }.length == 1u32));
}

pub fn native_type(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut specs: crate::value::Value = crate::realm::arg(args, 1i64);
    let mut ty: crate::value::Value = crate::realm::arg(args, 6i64);
    if (!(crate::source_vm::valid(job.heap, specs)) || !(crate::source_vm::valid(job.heap, ty))) {
        return crate::value::js_undefined();
    }
    if ((!(crate::value::is_object(specs)) || ({ let _a0 = ((crate::value::id(specs)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 1i8)) || (crate::source_vm::form_kind(job.heap, ty) != 31i64)) {
        return crate::realm::unsupported_step(job, b, b"operands the emitter does not make" as &[u8]);
    }
    if ({ let _a1 = ((crate::value::id(specs)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.length != 0u32) {
        return crate::realm::unsupported_step(job, b, b"a type with protocol or Object methods (protocol tables, light-cljs-922)" as &[u8]);
    }
    if { let _a2 = crate::realm::arg(args, 5i64); crate::source_vm::truthy(&*(job.heap), _a2) } {
        return crate::realm::unsupported_step(job, b, b"a type whose instances are JavaScript objects (a record with mutable fields or a raw body)" as &[u8]);
    }
    let mut made: crate::source_vm::Node = { let _a3 = ((crate::value::id(ty)) as i64); *(crate::source_vm::node(&*(job.heap), _a3)) };
    crate::source_vm::set_flag(&mut made, 1u8, true);
    return crate::source_vm::allocate(job.heap, made);
}

pub fn product_target(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin) -> crate::value::Value {
    if !(crate::value::is_object(job.root_receiver)) {
        return crate::realm::unsupported_step(job, b, b"a job without compiler roots" as &[u8]);
    }
    return job.root_receiver;
}

pub fn type_print_name(heap: &mut crate::source_vm::Heap, mut t: crate::source_vm::Node, out: &mut bbp_rt::ArenaVec<u16>) {
    for &u in ({ let _a0 = t.value; crate::source_vm::utf16(&*(heap), _a0) })[..].iter() {
        { let _pv1 = if (u == 47u16) {
            46u16
        } else { u }; (out).push(_pv1) };
    }
}

pub fn struct_keys(heap: &mut crate::source_vm::Heap, o: i64, out: &mut bbp_rt::ArenaVec<crate::source_vm::OwnKey>) -> bool {
    let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
    let mut t: crate::source_vm::Node = { let _a0 = ((crate::value::id(n.value)) as i64); *(crate::source_vm::node(&*(heap), _a0)) };
    let mut fields: i64 = type_fields(t);
    let mut attrs: u8 = if crate::source_vm::immutable(&n) {
        crate::source_vm::attr_enumerable()
    } else { (crate::source_vm::attr_writable() | crate::source_vm::attr_enumerable()) };
    if !({ let _a1 = ((fields).wrapping_mul(fields)).wrapping_add(3i64); crate::source_vm::charge(heap, _a1) }) {
        return false;
    }
    let mut names: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for i in 0i64..(fields) {
        let mut member: crate::value::Value = { let _a2 = ((((t.start) as i64)).wrapping_add(fields)).wrapping_add(i); crate::source_vm::slot(&*(heap), _a2) };
        let mut seen: bool = false;
        for &m in (names)[..].iter() {
            if crate::source_vm::equal(heap, m, member) {
                seen = true;
            }
        }
        if !(seen) {
            (names).push(member);
        }
    }
    if (t.length == 1u32) {
        for &name in ([b"__meta" as &[u8], b"__extmap" as &[u8], b"__hash" as &[u8]])[..].iter() {
            let mut k: crate::value::Value = crate::source_vm::key_named(heap, name);
            let mut seen: bool = false;
            for &m in (names)[..].iter() {
                if crate::source_vm::equal(heap, m, k) {
                    seen = true;
                }
            }
            if !(seen) {
                (names).push(k);
            }
        }
    }
    for &m in (names)[..].iter() {
        let mut k: crate::value::Value = crate::source_vm::intern(heap, m);
        if (heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        { let _pv3 = crate::source_vm::OwnKey { key: k, attrs: attrs, index: -1i64, }; (out).push(_pv3) };
    }
    return (heap.fault == crate::source_vm::Fault::None);
}

#[inline(always)]
pub const fn job_form(op: i64) -> bool {
    return ((((((((op == 119i64) || (op == 118i64)) || (op == 121i64)) || (op == 106i64)) || (op == 77i64)) || (op == 78i64)) || (op == 79i64)) || (op == 104i64));
}

pub fn job_form_op(job: &mut crate::source_vm::Job<'_>, op: i64, args: &[crate::value::Value]) -> crate::value::Value {
    if (op == 106i64) {
        return struct_set(job, args);
    }
    if (((op == 77i64) || (op == 78i64)) || (op == 79i64)) {
        return initializer_slot(job, op, args);
    }
    if (op == 104i64) {
        return { let _a0 = args[(0i64) as usize]; let _a1 = args[(1i64) as usize]; crate::regexp_object::form_regex(job, _a0, _a1) };
    }
    let mut v: crate::value::Value = args[(0i64) as usize];
    if (op == 119i64) {
        return seal_value(job, v);
    }
    if ((op == 118i64) || (op == 121i64)) {
        let mut n: i64 = { let _a2 = (op == 121i64); seal_reachable(job, v, _a2) };
        return if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::value::number(((n) as f64))
        } else { crate::value::js_undefined() };
    }
    job.heap.fault = crate::source_vm::Fault::InvalidState;
    return crate::value::js_undefined();
}

pub fn struct_set(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut x: crate::value::Value = { let _a0 = args[(0i64) as usize]; crate::source_vm::form_value(job.heap, _a0) };
    let mut k: crate::value::Value = { let _a1 = args[(1i64) as usize]; crate::source_vm::form_value(job.heap, _a1) };
    if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a2 = args[(2i64) as usize]; crate::source_vm::valid(job.heap, _a2) })) {
        return crate::value::js_undefined();
    }
    if ((!(struct_value(job.heap, x)) || crate::source_vm::immutable({ let _a3 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(job.heap), _a3) })) || !(crate::value::is_string(k))) {
        job.heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut t: crate::source_vm::Node = struct_type_node(&*(job.heap), x);
    let mut i: i64 = field_named(job.heap, t, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (i < 0i64) {
        job.heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    if !({ let _a4 = ((crate::value::id(x)) as i64); crate::source_vm::writable(&*(job), _a4) }) {
        crate::source_vm::boundary(job, b"a write of a struct field the job did not make" as &[u8]);
        return crate::value::js_undefined();
    }
    { let _a5 = ((({ let _a6 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(job.heap), _a6) }.start) as i64)).wrapping_add(last_member(job.heap, t, i)); let _a7 = args[(2i64) as usize]; crate::source_vm::set_slot(job.heap, _a5, _a7) };
    return bbp_rt::idx_nobc(&(args)[..], (2i64) as usize);
}

pub fn initializer_slot(job: &mut crate::source_vm::Job<'_>, op: i64, args: &[crate::value::Value]) -> crate::value::Value {
    
    if (op == 77i64) {
        if (!({ let _a0 = args[(0i64) as usize]; crate::source_vm::valid(job.heap, _a0) }) || !({ let _a1 = args[(1i64) as usize]; crate::source_vm::valid(job.heap, _a1) })) {
            return crate::value::js_undefined();
        }
        if (!(crate::source_vm::values_fit(&*(job.heap), 1i64)) || !(crate::source_vm::nodes_fit(&*(job.heap), 1i64))) {
            crate::source_vm::memory(job.heap);
            return crate::value::js_undefined();
        }
        let mut made: crate::value::Value = { let _a2 = crate::source_vm::Node { kind: 33i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: ((((job.heap.values).len() as i64)) as u32), count: 1u32, value: bbp_rt::idx_nobc(&(args)[..], (0i64) as usize), namespace_value: args[(1i64) as usize], }; crate::source_vm::allocate(job.heap, _a2) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        { let _a3: [crate::value::Value; 1] = [crate::source_vm::nil()]; let _a4 = crate::value::js_undefined(); crate::source_vm::add_values(job.heap, &_a3[..], 0i64, _a4) };
        return made;
    }
    let mut s: crate::value::Value = args[(0i64) as usize];
    let mut f: crate::value::Value = args[(1i64) as usize];
    if (!(crate::source_vm::valid(job.heap, s)) || !(crate::source_vm::valid(job.heap, f))) {
        return crate::value::js_undefined();
    }
    if (((((!(crate::value::is_object(s)) || ({ let _a5 = ((crate::value::id(s)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.kind != 33i8)) || !(crate::value::is_number(f))) || (crate::value::num(f) != crate::gs_std_math::trunc__f64(crate::value::num(f)))) || (crate::value::num(f) < 0.0f64)) || (crate::value::num(f) > 4.0f64)) {
        job.heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut field: i64 = ((crate::value::num(f)) as i64);
    let mut n: crate::source_vm::Node = { let _a6 = ((crate::value::id(s)) as i64); *(crate::source_vm::node(&*(job.heap), _a6)) };
    if (op == 78i64) {
        return match field {
            0i64 => n.value,
            1i64 => n.namespace_value,
            2i64 => crate::value::number(((n.length) as f64)),
            3i64 => { let _a7 = ((n.start) as i64); crate::source_vm::slot(&*(job.heap), _a7) },
            _ => crate::value::boolean(crate::source_vm::initialized(&n)),
        };
    }
    let mut v: crate::value::Value = args[(2i64) as usize];
    if !(crate::source_vm::valid(job.heap, v)) {
        return crate::value::js_undefined();
    }
    if (((field < 2i64) || ((field == 2i64) && !((((crate::value::is_number(v) && (crate::value::num(v) >= 0.0f64)) && (crate::value::num(v) <= 3.0f64)) && (crate::value::num(v) == crate::gs_std_math::trunc__f64(crate::value::num(v))))))) || ((field == 4i64) && !(crate::value::is_bool(v)))) {
        job.heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    if !({ let _a8 = ((crate::value::id(s)) as i64); crate::source_vm::writable(&*(job), _a8) }) {
        crate::source_vm::boundary(job, b"a write of an initializer slot the job did not make" as &[u8]);
        return crate::value::js_undefined();
    }
    if (field == 3i64) {
        { let _a9 = ((n.start) as i64); crate::source_vm::set_slot(job.heap, _a9, v) };
        return v;
    }
    let slot: &mut crate::source_vm::Node = { let _a10 = ((crate::value::id(s)) as i64); crate::source_vm::node_mut(job.heap, _a10) };
    if (field == 2i64) {
        slot.length = ((crate::value::num(v)) as u32);
    } else {
        { let _a11 = crate::value::flag(v); crate::source_vm::set_flag(slot, 1u8, _a11) };
    }
    return v;
}

pub fn seal_value(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> crate::value::Value {
    
    if (!(crate::value::is_object(v)) || !(crate::source_vm::valid(job.heap, v))) {
        return v;
    }
    let mut at: crate::value::Value = v;
    for step in 0i64..(3i64) {
        if !(seal_one(job, at)) {
            return crate::value::js_undefined();
        }
        let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(at)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
        if ((n.kind != 2i8) || !(crate::value::is_object(n.value))) {
            return v;
        }
        at = n.value;
    }
    job.heap.fault = crate::source_vm::Fault::InvalidState;
    return crate::value::js_undefined();
}

pub fn seal_one(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> bool {
    
    let mut o: i64 = ((crate::value::id(v)) as i64);
    let mut kind: i8 = crate::source_vm::node(&*(job.heap), o).kind;
    if seal_keeps(&*(job.heap), o) {
        return true;
    }
    let mut takes: bool = ((((kind == 0i8) || (kind == 1i8)) || (kind == 2i8)) || (kind == 25i8));
    if (!(takes) || crate::private::has_private(&*(job.heap), v)) {
        let mut message: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        (message).append_slice(&(b"cannot seal " as &[u8])[..]);
        (message).append_slice(&(seal_refusal(&*(job.heap), o))[..]);
        (message).append_slice(&(b": only ordinary objects, arrays and functions are sealed" as &[u8])[..]);
        crate::realm::type_error(job, &(message)[..]);
        return false;
    }
    if crate::source_vm::lazy_function(&*(job.heap), o) {
        return true;
    }
    if { let _a0 = crate::realm::Builtin::ObjectIsFrozen; crate::integrity::test_integrity(job, _a0, v, true) } {
        return true;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    return { let _a1 = crate::realm::Builtin::ObjectFreeze; crate::integrity::set_integrity(job, _a1, v, true) };
}

pub fn seal_keeps(heap: &crate::source_vm::Heap, o: i64) -> bool {
    if realm_row(heap, o) {
        return true;
    }
    let mut n: crate::source_vm::Node = *(crate::source_vm::node(heap, o));
    let mut kind: i8 = n.kind;
    return ((((((((kind >= 5i8) && (kind <= 12i8)) || (kind == 15i8)) || (kind == 19i8)) || (kind == 30i8)) || (kind == 4i8)) || ((kind == 18i8) && (n.length == 2u32))) || crate::regexp_object::shared_regexp_node(&n));
}

#[inline(always)]
pub fn realm_row(heap: &crate::source_vm::Heap, o: i64) -> bool {
    return (crate::value::is_object(heap.global) && crate::realm::realm_intrinsic(o));
}

pub fn seal_refusal<'a>(heap: &'a crate::source_vm::Heap, o: i64) -> &'a [u8] {
    let mut kind: i8 = crate::source_vm::node(heap, o).kind;
    if (kind == 24i8) {
        return b"a Proxy" as &[u8];
    }
    if (kind == 21i8) {
        return b"a Promise" as &[u8];
    }
    if (kind == 20i8) {
        return b"a generator" as &[u8];
    }
    if ((kind == 17i8) || (kind == 18i8)) {
        return b"an atom" as &[u8];
    }
    if (kind == 1i8) {
        return b"an array with internal slots" as &[u8];
    }
    return b"an object with internal slots" as &[u8];
}

pub fn seal_reachable(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value, functions: bool) -> i64 {
    
    if (!(crate::value::is_object(v)) || !(crate::source_vm::valid(job.heap, v))) {
        return 0i64;
    }
    let mut t: crate::source_vm::Tops = crate::source_vm::tops(&*(job.heap));
    if !({ let _a0 = (((((((t.nodes).wrapping_add(t.values)).wrapping_add(t.properties)).wrapping_add(t.strings)).wrapping_add(t.units)).wrapping_add(t.latin1)).wrapping_add(t.accessors)).wrapping_add(t.conts); crate::source_vm::charge(job.heap, _a0) }) {
        return 0i64;
    }
    let mut e: crate::reclaim::Evacuation = crate::reclaim::Evacuation { growth: bbp_rt::ArenaVec::new(), omitted: 0i64, floor: crate::source_vm::Tops { omitted: 0i64, nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, latin1: 0i64, shapes: 0i64, accessors: 0i64, conts: 0i64, }, nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), conts: bbp_rt::ArenaVec::new(), work: bbp_rt::ArenaVec::new(), pending: bbp_rt::ArenaVec::new(), stable: 0i64, cells: bbp_rt::ArenaVec::new(), kept_values: bbp_rt::ArenaVec::new(), weak_floor: 9223372036854775807i64, weak_foreign: bbp_rt::ArenaVec::new(), weak_maps: bbp_rt::ArenaVec::new(), weak_fixed: bbp_rt::ArenaVec::new(), waiting: bbp_rt::ArenaVec::new(), };
    crate::reclaim::reach(&mut e, &*(job.heap), v);
    let mut rows: i64 = ((job.heap.nodes).len() as i64);
    let mut sealed: i64 = 0i64;
    for r in 0i64..(rows) {
        if ((e.nodes[(r) as usize] == 0u32) || realm_row(&*(job.heap), r)) {
            continue;
        }
        let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(job.heap), r));
        if ((((n.kind == 3i8) && (n.length == 1u32)) && crate::source_vm::initialized(&n)) && crate::source_vm::writable(&*(job), r)) {
            let c: &mut crate::source_vm::Node = crate::source_vm::node_mut(job.heap, r);
            c.length = 2u32;
            crate::source_vm::set_flag(c, 2u8, true);
            sealed = (sealed).wrapping_add(1i64);
        }
    }
    if !(functions) {
        return sealed;
    }
    for r in 0i64..(rows) {
        if ((e.nodes[(r) as usize] == 0u32) || realm_row(&*(job.heap), r)) {
            continue;
        }
        let mut kind: i8 = crate::source_vm::node(&*(job.heap), r).kind;
        if (((kind != 2i8) && (kind != 25i8)) || crate::source_vm::lazy_function(&*(job.heap), r)) {
            continue;
        }
        let mut f: crate::value::Value = crate::value::object(r);
        let mut frozen: bool = { let _a1 = crate::realm::Builtin::ObjectIsFrozen; crate::integrity::test_integrity(job, _a1, f, true) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return 0i64;
        }
        if ((!(frozen) && crate::source_vm::writable(&*(job), r)) && !(crate::private::has_private(&*(job.heap), f))) {
            if !({ let _a2 = crate::realm::Builtin::ObjectFreeze; crate::integrity::set_integrity(job, _a2, f, true) }) {
                return 0i64;
            }
            frozen = true;
            sealed = (sealed).wrapping_add(1i64);
        }
        if (!(frozen) || (kind != 2i8)) {
            continue;
        }
        let mut p: crate::value::Value = own_prototype(job.heap, r);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return 0i64;
        }
        if untouched_prototype(job, p, r) {
            if !({ let _a3 = crate::realm::Builtin::ObjectFreeze; crate::integrity::set_integrity(job, _a3, p, true) }) {
                return 0i64;
            }
            sealed = (sealed).wrapping_add(1i64);
        }
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return 0i64;
        }
    }
    return sealed;
}

pub fn own_prototype(heap: &mut crate::source_vm::Heap, f: i64) -> crate::value::Value {
    let mut k: crate::value::Value = crate::source_vm::find_key(&*(heap), b"prototype" as &[u8]);
    if crate::value::is_undefined(k) {
        return crate::value::js_undefined();
    }
    let mut e: crate::source_vm::Own = { let _a0 = crate::value::object(f); crate::source_vm::own_entry(heap, _a0, k) };
    return if (((heap.fault == crate::source_vm::Fault::None) && e.found) && !(crate::value::is_accessor(e.value))) {
        e.value
    } else { crate::value::js_undefined() };
}

pub fn untouched_prototype(job: &mut crate::source_vm::Job<'_>, mut p: crate::value::Value, f: i64) -> bool {
    
    if ((((!(crate::value::is_object(p)) || ({ let _a0 = ((crate::value::id(p)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) || { let _a1 = ((crate::value::id(p)) as i64); realm_row(&*(job.heap), _a1) }) || !({ let _a2 = ((crate::value::id(p)) as i64); crate::source_vm::writable(&*(job), _a2) })) || crate::private::has_private(&*(job.heap), p)) {
        return false;
    }
    if ({ let _a3 = crate::realm::Builtin::ObjectIsFrozen; crate::integrity::test_integrity(job, _a3, p, true) } || (job.heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    let mut keys: bbp_rt::ArenaVec<crate::source_vm::OwnKey> = bbp_rt::ArenaVec::new();
    if !(crate::source_vm::own_property_keys(job.heap, p, &mut keys)) {
        return false;
    }
    {
        let mut _fi4: usize = 0;
        while _fi4 < (keys).len() {
            let _cur5 = _fi4; _fi4 += 1;
            let k: crate::source_vm::OwnKey = (keys)[_cur5];
            if !({ let _a6 = k.key; crate::source_vm::key_is(job.heap, _a6, b"constructor" as &[u8]) }) {
                return false;
            }
            let mut e: crate::source_vm::Own = { let _a7 = k.key; crate::source_vm::own_entry(job.heap, p, _a7) };
            if (((((job.heap.fault != crate::source_vm::Fault::None) || !(e.found)) || crate::value::is_accessor(e.value)) || !(crate::value::is_object(e.value))) || (((crate::value::id(e.value)) as i64) != f)) {
                return false;
            }
        }
    }
    return true;
}

pub fn compare_message(job: &mut crate::source_vm::Job<'_>, mut a: crate::value::Value, mut b: crate::value::Value) {
    
    let mut x: crate::value::Value = { let _a0 = crate::realm::Builtin::Str; let _a1: [crate::value::Value; 1] = [a]; crate::printer::core_str(job, _a0, &_a1[..]) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut y: crate::value::Value = { let _a2 = crate::realm::Builtin::Str; let _a3: [crate::value::Value; 1] = [b]; crate::printer::core_str(job, _a2, &_a3[..]) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    (job.detail).clear();
    for &c in (b"Cannot compare " as &[u8])[..].iter() {
        (job.detail).push(((c) as u16));
    }
    crate::source_vm::append_utf16(&*(job.heap), x, &mut job.detail);
    for &c in (b" to " as &[u8])[..].iter() {
        (job.detail).push(((c) as u16));
    }
    crate::source_vm::append_utf16(&*(job.heap), y, &mut job.detail);
    job.heap.fault = crate::source_vm::Fault::HostEffect;
}

