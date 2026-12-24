// Emitted from crates/big-boy-pants-js/src/collections.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct EntryKeyHash {
    pub hash: u32,
    pub exact: bool,
}
unsafe impl bbp_rt::Pod for EntryKeyHash {}
impl Default for EntryKeyHash {
    fn default() -> Self {
        Self {
            hash: 0u32,
            exact: false,
        }
    }
}

pub const collection__Map: i64 = 0i64;
pub const collection__Set: i64 = 1i64;
pub const collection__WeakMap: i64 = 2i64;
pub const collection__WeakSet: i64 = 3i64;
pub const for_each_pc__Next: i64 = 0i64;
pub const for_each_pc__Call: i64 = 1i64;
pub const collection_pc__Adder: i64 = 0i64;
pub const collection_pc__Record: i64 = 1i64;
pub const collection_pc__Step: i64 = 2i64;
pub const collection_pc__Done: i64 = 3i64;
pub const collection_pc__Item: i64 = 4i64;
pub const collection_pc__Key: i64 = 5i64;
pub const collection_pc__Value: i64 = 6i64;
pub const collection_pc__Added: i64 = 7i64;
pub const collection_pc__Close: i64 = 8i64;
pub const collection_pc__Return: i64 = 9i64;
pub const collection_pc__Closed: i64 = 10i64;
pub const collection_pc__Fast: i64 = 11i64;

pub fn collection_accessor(mut b: crate::realm::Builtin) -> bool {
    return ((((b == crate::realm::Builtin::MapPrototypeSize) || (b == crate::realm::Builtin::SetPrototypeSize)) || (b == crate::realm::Builtin::MapSpecies)) || (b == crate::realm::Builtin::SetSpecies));
}

#[inline(always)]
pub const fn weak_flavor(flavor: i64) -> bool {
    return ((flavor == 2i64) || (flavor == 3i64));
}

#[inline(always)]
pub const fn entry_stride(flavor: i64) -> i64 {
    return if valued_flavor(flavor) {
        3i64
    } else { 2i64 };
}

#[inline(always)]
pub const fn valued_flavor(flavor: i64) -> bool {
    return ((flavor == 0i64) || (flavor == 2i64));
}

#[inline(always)]
pub fn keyword_key(heap: &crate::source_vm::Heap, o: i64) -> bool {
    let n: crate::source_vm::Node = *(crate::source_vm::node(heap, o));
    return ((n.kind == 10i8) && !(crate::source_vm::initialized(&n)));
}

#[inline(always)]
pub fn entry_capacity(n: &crate::source_vm::Node) -> i64 {
    let mut count: i64 = ((n.count) as i64);
    return if valued_flavor(((n.length) as i64)) {
        (count / 5i64)
    } else { (count).wrapping_shr((2i64) as u32) };
}

pub fn rebuilt_capacity(size: i64) -> i64 {
    let mut capacity: i64 = collection_minimum();
    while (capacity < (2i64).wrapping_mul(size)) {
        capacity = (capacity).wrapping_mul(2i64);
    }
    return capacity;
}

#[inline(always)]
pub const fn collection_minimum() -> i64 {
    return 4i64;
}

pub fn reindex_run(heap: &mut crate::source_vm::Heap, o: i64) {
    let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
    if (n.count == 0u32) {
        return;
    }
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = entry_stride(flavor);
    let mut capacity: i64 = entry_capacity(&n);
    let mut start: i64 = ((n.start) as i64);
    let mut index: i64 = (start).wrapping_add((capacity).wrapping_mul(stride));
    let mut used: i64 = ((n.function) as i64);
    for j in 0i64..((2i64).wrapping_mul(capacity)) {
        { let _a0 = (index).wrapping_add(j); let _a1 = crate::value::js_hole(); crate::source_vm::set_slot(heap, _a0, _a1) };
    }
    for p in 0i64..(used) {
        let mut k: crate::value::Value = { let _a2 = (start).wrapping_add((p).wrapping_mul(stride)); crate::source_vm::slot(&*(heap), _a2) };
        if !(crate::value::is_hole(k)) {
            { let _a3 = (2i64).wrapping_mul(capacity); let _a4 = entry_hash(&*(heap), k); index_entry(heap, index, _a3, _a4, p) };
        }
    }
}

pub fn entry_hash(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> u32 {
    return entry_hash_exact(heap, v).hash;
}

pub fn entry_hash_exact(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> EntryKeyHash {
    return classify_entry_key(heap, v);
}

#[inline(always)]
pub fn classify_entry_key(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> EntryKeyHash {
    return match crate::value::parts(v) {
        crate::value::ValueParts::String { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            EntryKeyHash { hash: string_entry_hash({ let _a0 = { let _a1 = ((x.s) as i64); crate::source_vm::header(heap, _a1) }; crate::source_vm::key_hash__cref_Heap_Str(heap, _a0) }), exact: false, }
        },
        crate::value::ValueParts::BigInt { b: x__b, } => {
            struct _Payload { b: u32, }
            let x = _Payload { b: x__b, };
            EntryKeyHash { hash: string_entry_hash({ let _a2 = { let _a3 = ((x.b) as i64); crate::source_vm::header(heap, _a3) }; crate::source_vm::key_hash__cref_Heap_Str(heap, _a2) }), exact: false, }
        },
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            if !({ let _a4 = ((x.o) as i64); keyword_key(heap, _a4) }) {
                EntryKeyHash { hash: plain_entry_hash(v), exact: true, }
            } else {
                let n: crate::source_vm::Node = *({ let _a5 = ((x.o) as i64); crate::source_vm::node(heap, _a5) });
                EntryKeyHash { hash: keyword_entry_hash({ let _a6 = { let _a7 = ((crate::value::sid(n.value)) as i64); crate::source_vm::header(heap, _a7) }; crate::source_vm::key_hash__cref_Heap_Str(heap, _a6) }, crate::value::is_string(n.namespace_value), if crate::value::is_string(n.namespace_value) {
                    { let _a8 = { let _a9 = ((crate::value::sid(n.namespace_value)) as i64); crate::source_vm::header(heap, _a9) }; crate::source_vm::key_hash__cref_Heap_Str(heap, _a8) }
                } else { 0u32 }), exact: false, }
            }
        },
        crate::value::ValueParts::Number { v: x__v, } => {
            struct _Payload { v: f64, }
            let x = _Payload { v: x__v, };
            EntryKeyHash { hash: number_entry_hash(x.v), exact: ((x.v == x.v) && (v.word != 9223372036854775808u64)), }
        },
        crate::value::ValueParts::Undefined | crate::value::ValueParts::Null | crate::value::ValueParts::Bool { .. } | crate::value::ValueParts::Symbol { .. } => EntryKeyHash { hash: plain_entry_hash(v), exact: true, },
        _ => EntryKeyHash { hash: 0u32, exact: false, },
    };
}

#[inline(always)]
pub fn string_entry_hash(units: u32) -> u32 {
    return mix_hash((((units) as u64) | 4294967296u64));
}

pub fn mix_hash(x: u64) -> u32 {
    let mut z: u64 = x;
    z = ((z ^ (z).wrapping_shr((30i64) as u32))).wrapping_mul(13787848793156543929u64);
    z = ((z ^ (z).wrapping_shr((27i64) as u32))).wrapping_mul(10723151780598845931u64);
    z = (z ^ (z).wrapping_shr((31i64) as u32));
    return ((((z ^ (z).wrapping_shr((32i64) as u32)) & 4294967295u64)) as u32);
}

pub fn plain_entry_hash(mut v: crate::value::Value) -> u32 {
    return match crate::value::parts(v) {
        crate::value::ValueParts::Undefined => mix_hash(1u64),
        crate::value::ValueParts::Null => mix_hash(2u64),
        crate::value::ValueParts::Bool { v: x__v, } => {
            struct _Payload { v: bool, }
            let x = _Payload { v: x__v, };
            mix_hash(if x.v {
                4u64
            } else { 3u64 })
        },
        crate::value::ValueParts::Number { v: x__v, } => {
            struct _Payload { v: f64, }
            let x = _Payload { v: x__v, };
            number_entry_hash(x.v)
        },
        crate::value::ValueParts::Symbol { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            mix_hash((((x.s) as u64) | 8589934592u64))
        },
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            mix_hash((((x.o) as u64) | 12884901888u64))
        },
        _ => 0u32,
    };
}

pub fn number_entry_hash(x: f64) -> u32 {
    if (x != x) {
        return mix_hash(9221120237041090560u64);
    }
    if (x == 0.0f64) {
        return mix_hash(0u64);
    }
    if (((x == crate::gs_std_math::trunc__f64(x)) && (x >= -9007199254740991.0f64)) && (x <= 9007199254740991.0f64)) {
        let mut i: i64 = ((x) as i64);
        return mix_hash(((i) as u64));
    }
    return mix_hash(crate::value::f64_bits(x));
}

pub fn keyword_entry_hash(name: u32, qualified: bool, space: u32) -> u32 {
    return (mix_hash(((((name) as u64)).wrapping_shl((32i64) as u32) | ((space) as u64))) ^ if qualified {
        2654435769u32
    } else { 0u32 });
}

pub fn index_entry(heap: &mut crate::source_vm::Heap, index: i64, slots: i64, h: u32, p: i64) {
    let mut mask: i64 = (slots).wrapping_sub(1i64);
    let mut j: i64 = (((h) as i64) & mask);
    while !(crate::value::is_hole({ let _a0 = (index).wrapping_add(j); crate::source_vm::slot(&*(heap), _a0) })) {
        j = ((j).wrapping_add(1i64) & mask);
    }
    let mut f: f64 = ((p) as f64);
    { let _a1 = (index).wrapping_add(j); let _a2 = crate::value::number(f); crate::source_vm::set_slot(heap, _a1, _a2) };
}

pub fn is_collection(heap: &crate::source_vm::Heap, mut v: crate::value::Value, flavor: i64) -> bool {
    if (!(crate::value::is_object(v)) || (((crate::value::id(v)) as i64) >= ((heap.nodes).len() as i64))) {
        return false;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) });
    return ((n.kind == 35i8) && (((n.length) as i64) == flavor));
}

pub fn find_entry(heap: &crate::source_vm::Heap, o: i64, mut k: crate::value::Value, h: u32) -> i64 {
    let n: crate::source_vm::Node = *(crate::source_vm::node(heap, o));
    if ((n.count == 0u32) || (n.value.word == 0u64)) {
        return -1i64;
    }
    return { let _a0 = exact_entry_key(heap, k); find_entry_run(heap, &n, k, h, _a0) };
}

#[inline(always)]
pub fn exact_entry_key(heap: &crate::source_vm::Heap, mut k: crate::value::Value) -> bool {
    return match crate::value::parts(k) {
        crate::value::ValueParts::Number { v: x__v, } => {
            struct _Payload { v: f64, }
            let x = _Payload { v: x__v, };
            ((x.v == x.v) && (k.word != 9223372036854775808u64))
        },
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            !({ let _a0 = ((x.o) as i64); keyword_key(heap, _a0) })
        },
        crate::value::ValueParts::Symbol { .. } | crate::value::ValueParts::Bool { .. } | crate::value::ValueParts::Undefined | crate::value::ValueParts::Null => true,
        _ => false,
    };
}

#[inline(always)]
pub fn find_entry_run(heap: &crate::source_vm::Heap, n: &crate::source_vm::Node, mut k: crate::value::Value, h: u32, exact: bool) -> i64 {
    if (!(exact) && (crate::value::is_hole(k) || crate::value::is_accessor(k))) {
        return -1i64;
    }
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = entry_stride(flavor);
    let mut capacity: i64 = entry_capacity(n);
    let mut start: i64 = ((n.start) as i64);
    let mut count: i64 = ((n.count) as i64);
    let run: &[crate::value::Value] = &(heap.values)[(start) as usize..((start).wrapping_add(count)) as usize];
    let mut index: i64 = (capacity).wrapping_mul(stride);
    let mut mask: i64 = ((2i64).wrapping_mul(capacity)).wrapping_sub(1i64);
    let mut j: i64 = (((h) as i64) & mask);
    let mut is_str: bool = (!(exact) && crate::value::is_string(k));
    for step in 0i64..((2i64).wrapping_mul(capacity)) {
        let mut s: crate::value::Value = run[((index).wrapping_add(j)) as usize];
        if crate::value::is_hole(s) {
            return -1i64;
        }
        let mut p: i64 = index_pos(s);
        let mut ek: crate::value::Value = run[((p).wrapping_mul(stride)) as usize];
        if (ek.word == k.word) {
            return p;
        }
        if !(exact) {
            if is_str {
                if (crate::value::is_string(ek) && crate::source_vm::same_text(heap, ek, k)) {
                    return p;
                }
            } else if (!(crate::value::is_hole(ek)) && same_entry_key(heap, ek, k)) {
                return p;
            }
        }
        j = ((j).wrapping_add(1i64) & mask);
    }
    return -1i64;
}

#[inline(always)]
pub fn index_pos(mut s: crate::value::Value) -> i64 {
    let mut w: u64 = s.word;
    if (w == 0u64) {
        return 0i64;
    }
    let mut exp: u64 = (w).wrapping_shr((52i64) as u32);
    return if ((exp >= 1023u64) && (exp <= 1075u64)) {
        (((((w & 4503599627370495u64) | 4503599627370496u64)).wrapping_shr(((1075u64).wrapping_sub(exp)) as u32)) as i64)
    } else { 0i64 };
}

pub fn same_entry_key(heap: &crate::source_vm::Heap, mut a: crate::value::Value, mut b: crate::value::Value) -> bool {
    if (a.word == b.word) {
        return (!(crate::value::is_hole(a)) && !(crate::value::is_accessor(a)));
    }
    return match crate::value::parts(a) {
        crate::value::ValueParts::Number { v: x__v, } => {
            struct _Payload { v: f64, }
            let x = _Payload { v: x__v, };
            (crate::value::is_number(b) && ((x.v == crate::value::num(b)) || ((x.v != x.v) && (crate::value::num(b) != crate::value::num(b)))))
        },
        crate::value::ValueParts::String { .. } => (crate::value::is_string(b) && crate::source_vm::same_text(heap, a, b)),
        crate::value::ValueParts::BigInt { .. } => (crate::value::is_bigint(b) && { let _a0 = crate::bigint::big_raw(a); let _a1 = crate::bigint::big_raw(b); crate::source_vm::same_text(heap, _a0, _a1) }),
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            (((crate::value::is_object(b) && { let _a2 = ((crate::value::id(b)) as i64); keyword_key(heap, _a2) }) && { let _a3 = ((x.o) as i64); keyword_key(heap, _a3) }) && { let _a4 = ((x.o) as i64); let _a5 = ((crate::value::id(b)) as i64); same_named_key(heap, _a4, _a5) })
        },
        _ => false,
    };
}

pub fn same_named_key(heap: &crate::source_vm::Heap, a: i64, b: i64) -> bool {
    let x: crate::source_vm::Node = *(crate::source_vm::node(heap, a));
    let y: crate::source_vm::Node = *(crate::source_vm::node(heap, b));
    if (!({ let _a0 = x.value; let _a1 = y.value; crate::source_vm::same_text(heap, _a0, _a1) }) || (crate::value::is_string(x.namespace_value) != crate::value::is_string(y.namespace_value))) {
        return false;
    }
    return (!(crate::value::is_string(x.namespace_value)) || { let _a2 = x.namespace_value; let _a3 = y.namespace_value; crate::source_vm::same_text(heap, _a2, _a3) });
}

#[inline(always)]
pub fn canonical_key(mut k: crate::value::Value) -> crate::value::Value {
    return if (crate::value::is_number(k) && (crate::value::num(k) == 0.0f64)) {
        crate::value::number(0.0f64)
    } else { k };
}

pub fn collection_for_each(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::MapPrototypeForEach) || (b == crate::realm::Builtin::SetPrototypeForEach));
}

pub fn start_collection_for_each(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    let mut map: bool = (b == crate::realm::Builtin::MapPrototypeForEach);
    if !({ let _a0 = if map {
        0i64
    } else { 1i64 }; is_collection(&*(job.heap), receiver, _a0) }) {
        { let _a1 = if map {
            b"not a Map" as &[u8]
        } else { b"not a Set" as &[u8] }; crate::realm::type_error(job, _a1) };
        return;
    }
    let mut callback: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut this_arg: crate::value::Value = crate::realm::arg(args, 1i64);
    if !(crate::function_calls::is_callable(&*(job.heap), callback)) {
        crate::realm::type_error(job, b"forEach callback is not callable" as &[u8]);
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv2 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: callback, receiver: this_arg, argument_count: 0i64, input: receiver, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::CollectionForEach { which: b, }, }; (job.frames).push(_pv2) };
}

pub fn collection_iterator(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value) -> crate::value::Value {
    let mut map: bool = (((b == crate::realm::Builtin::MapPrototypeKeys) || (b == crate::realm::Builtin::MapPrototypeValues)) || (b == crate::realm::Builtin::MapPrototypeEntries));
    if !({ let _a0 = if map {
        0i64
    } else { 1i64 }; is_collection(&*(job.heap), receiver, _a0) }) {
        return { let _a1 = if map {
            b"not a Map" as &[u8]
        } else { b"not a Set" as &[u8] }; crate::realm::type_error(job, _a1) };
    }
    let mut kind: i64 = match b {
        crate::realm::Builtin::MapPrototypeKeys => 4i64,
        crate::realm::Builtin::MapPrototypeValues => 5i64,
        crate::realm::Builtin::MapPrototypeEntries => 6i64,
        crate::realm::Builtin::SetPrototypeEntries => 8i64,
        _ => 7i64,
    };
    return { let _a2 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 23i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: ((kind) as u32), length: 0u32, start: 0u32, count: 0u32, value: receiver, namespace_value: crate::value::number(0.0f64), }, crate::source_vm::object_link(if map {
        crate::realm::map_iterator_prototype_row()
    } else { crate::realm::set_iterator_prototype_row() })); crate::source_vm::allocate(job.heap, _a2) };
}

pub fn collection_next(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value) -> crate::value::Value {
    
    let mut map: bool = (b == crate::realm::Builtin::MapIteratorPrototypeNext);
    if (((!(crate::value::is_object(receiver)) || (((crate::value::id(receiver)) as i64) >= ((job.heap.nodes).len() as i64))) || ({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 23i8)) || if map {
        !(crate::iterators::map_iteration((({ let _a1 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.function) as i64)))
    } else { !(crate::iterators::set_iteration((({ let _a2 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.function) as i64))) }) {
        return { let _a3 = if map {
            b"not a Map Iterator" as &[u8]
        } else { b"not a Set Iterator" as &[u8] }; crate::realm::type_error(job, _a3) };
    }
    let mut c: u32 = crate::value::id(receiver);
    let mut source: crate::value::Value = crate::source_vm::node(&*(job.heap), ((c) as i64)).value;
    if crate::value::is_undefined(source) {
        return { let _a4 = crate::value::js_undefined(); crate::continuations::iter_result(job, _a4, true) };
    }
    if !(crate::source_vm::writable(&*(job), ((c) as i64))) {
        { let _a5 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a5, b"an iterator's position" as &[u8]) };
        return crate::value::js_undefined();
    }
    let mut n: crate::source_vm::Node = { let _a6 = ((crate::value::id(source)) as i64); *(crate::source_vm::node(&*(job.heap), _a6)) };
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = entry_stride(flavor);
    let mut start: i64 = ((n.start) as i64);
    let mut p: i64 = { let _a7 = ((crate::value::id(source)) as i64); let _a8 = ((crate::value::num(crate::source_vm::node(&*(job.heap), ((c) as i64)).namespace_value)) as i64); seek_entry(job.heap, _a7, _a8) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    while ((p >= 0i64) && (p < ((n.function) as i64))) {
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return crate::value::js_undefined();
        }
        let mut at: i64 = (start).wrapping_add((p).wrapping_mul(stride));
        let mut k: crate::value::Value = crate::source_vm::slot(&*(job.heap), at);
        if !(crate::value::is_hole(k)) {
            crate::source_vm::node_mut(job.heap, ((c) as i64)).namespace_value = crate::value::number((crate::value::num({ let _a9 = ((at).wrapping_add(stride)).wrapping_sub(1i64); crate::source_vm::slot(&*(job.heap), _a9) }) + 1.0f64));
            let mut kind: u32 = crate::source_vm::node(&*(job.heap), ((c) as i64)).function;
            let mut v: crate::value::Value = if map {
                { let _a10 = (at).wrapping_add(1i64); crate::source_vm::slot(&*(job.heap), _a10) }
            } else { k };
            let mut result: crate::value::Value = if (kind == 4u32) {
                k
            } else { v };
            if ((kind == 6u32) || (kind == 8u32)) {
                result = { let _a11 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a11) };
                if (((job.heap.fault != crate::source_vm::Fault::None) || !(crate::source_vm::set_element(job.heap, result, 0i64, k))) || !(crate::source_vm::set_element(job.heap, result, 1i64, v))) {
                    return crate::value::js_undefined();
                }
            }
            return crate::continuations::iter_result(job, result, false);
        }
        p = (p).wrapping_add(1i64);
    }
    crate::source_vm::node_mut(job.heap, ((c) as i64)).value = crate::value::js_undefined();
    return { let _a12 = crate::value::js_undefined(); crate::continuations::iter_result(job, _a12, true) };
}

pub fn seek_entry(heap: &mut crate::source_vm::Heap, o: i64, position: i64) -> i64 {
    let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = entry_stride(flavor);
    let mut start: i64 = ((n.start) as i64);
    let mut lo: i64 = 0i64;
    let mut hi: i64 = ((n.function) as i64);
    while (lo < hi) {
        if !(crate::source_vm::charge(heap, 1i64)) {
            return -1i64;
        }
        let mut mid: i64 = (lo).wrapping_add(((hi).wrapping_sub(lo) / 2i64));
        if (crate::value::num({ let _a0 = (((start).wrapping_add((mid).wrapping_mul(stride))).wrapping_add(stride)).wrapping_sub(1i64); crate::source_vm::slot(&*(heap), _a0) }) < ((position) as f64)) {
            lo = (mid).wrapping_add(1i64);
        } else {
            hi = mid;
        }
    }
    return if (lo < ((n.function) as i64)) {
        lo
    } else { -1i64 };
}

pub fn collection_position(mut v: crate::value::Value) -> bool {
    return (((crate::value::is_number(v) && (crate::value::num(v) >= 0.0f64)) && (crate::value::num(v) <= collection_position_limit())) && (crate::gs_std_math::trunc__f64(crate::value::num(v)) == crate::value::num(v)));
}

#[inline(always)]
pub fn collection_position_limit() -> f64 {
    return 9007199254740991.0f64;
}

pub fn constructor_flavor(mut b: crate::realm::Builtin) -> i64 {
    return match b {
        crate::realm::Builtin::Map => 0i64,
        crate::realm::Builtin::Set => 1i64,
        crate::realm::Builtin::WeakMap => 2i64,
        crate::realm::Builtin::WeakSet => 3i64,
        _ => -1i64,
    };
}

pub fn collection_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    if ((b == crate::realm::Builtin::MapSpecies) || (b == crate::realm::Builtin::SetSpecies)) {
        return receiver;
    }
    let mut flavor: i64 = builtin_flavor(b);
    if !(is_collection(&*(job.heap), receiver, flavor)) {
        return { let _a0 = if (flavor == 0i64) {
            b"Map method called on an object that is not a Map" as &[u8]
        } else if (flavor == 1i64) {
            b"Set method called on an object that is not a Set" as &[u8]
        } else if (flavor == 2i64) {
            b"WeakMap method called on an object that is not a WeakMap" as &[u8]
        } else { b"WeakSet method called on an object that is not a WeakSet" as &[u8] }; crate::realm::type_error(job, _a0) };
    }
    let mut o: i64 = ((crate::value::id(receiver)) as i64);
    if ((b == crate::realm::Builtin::MapPrototypeSize) || (b == crate::realm::Builtin::SetPrototypeSize)) {
        let mut size: f64 = ((collection_size(crate::source_vm::node(&*(job.heap), o))) as f64);
        return crate::value::number(size);
    }
    if ((b == crate::realm::Builtin::MapPrototypeClear) || (b == crate::realm::Builtin::SetPrototypeClear)) {
        if (crate::source_vm::node(&*(job.heap), o).count == 0u32) {
            return crate::value::js_undefined();
        }
        if (!(crate::source_vm::charge(job.heap, 1i64)) || !(collection_writable(job, o))) {
            return crate::value::js_undefined();
        }
        clear_entries(job.heap, o);
        return crate::value::js_undefined();
    }
    let mut k: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut adds: bool = ((((b == crate::realm::Builtin::MapPrototypeSet) || (b == crate::realm::Builtin::SetPrototypeAdd)) || (b == crate::realm::Builtin::WeakMapPrototypeSet)) || (b == crate::realm::Builtin::WeakSetPrototypeAdd));
    if (weak_flavor(flavor) && !(held_weakly(&*(job.heap), k))) {
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return crate::value::js_undefined();
        }
        if adds {
            return weak_key_error(job, flavor);
        }
        return if (b == crate::realm::Builtin::WeakMapPrototypeGet) {
            crate::value::js_undefined()
        } else { crate::value::boolean(false) };
    }
    if (!(crate::source_vm::valid(job.heap, k)) || !({ let _a1 = key_work(&*(job.heap), k); crate::source_vm::charge(job.heap, _a1) })) {
        return crate::value::js_undefined();
    }
    if adds {
        if (!(collection_writable(job, o)) || !({ let _a2 = crate::realm::arg(args, 1i64); put_entry(job.heap, o, k, _a2) })) {
            return crate::value::js_undefined();
        }
        return receiver;
    }
    let mut p: i64 = -1i64;
    if ((crate::source_vm::node(&*(job.heap), o).count != 0u32) && (crate::source_vm::node(&*(job.heap), o).value.word != 0u64)) {
        let mut key: crate::value::Value = canonical_key(k);
        let mut kh: EntryKeyHash = entry_hash_exact(&*(job.heap), key);
        p = { let _a3: crate::source_vm::Node = *(crate::source_vm::node(&*(job.heap), o)); let _a4 = kh.hash; let _a5 = kh.exact; find_entry_run(&*(job.heap), &_a3, key, _a4, _a5) };
    }
    if ((b == crate::realm::Builtin::MapPrototypeGet) || (b == crate::realm::Builtin::WeakMapPrototypeGet)) {
        return if (p < 0i64) {
            crate::value::js_undefined()
        } else { { let _a6 = ((((crate::source_vm::node(&*(job.heap), o).start) as i64)).wrapping_add((p).wrapping_mul(entry_stride(flavor)))).wrapping_add(1i64); crate::source_vm::slot(&*(job.heap), _a6) } };
    }
    if ((((b == crate::realm::Builtin::MapPrototypeHas) || (b == crate::realm::Builtin::SetPrototypeHas)) || (b == crate::realm::Builtin::WeakMapPrototypeHas)) || (b == crate::realm::Builtin::WeakSetPrototypeHas)) {
        return crate::value::boolean((p >= 0i64));
    }
    if ((((b == crate::realm::Builtin::MapPrototypeDelete) || (b == crate::realm::Builtin::SetPrototypeDelete)) || (b == crate::realm::Builtin::WeakMapPrototypeDelete)) || (b == crate::realm::Builtin::WeakSetPrototypeDelete)) {
        if (p < 0i64) {
            return crate::value::boolean(false);
        }
        if !(collection_writable(job, o)) {
            return crate::value::js_undefined();
        }
        remove_entry(job.heap, o, p);
        return crate::value::boolean(true);
    }
    job.heap.fault = crate::source_vm::Fault::InvalidState;
    return crate::value::js_undefined();
}

pub fn builtin_flavor(mut b: crate::realm::Builtin) -> i64 {
    return match b {
        crate::realm::Builtin::Map | crate::realm::Builtin::MapPrototypeGet | crate::realm::Builtin::MapPrototypeSet | crate::realm::Builtin::MapPrototypeHas | crate::realm::Builtin::MapPrototypeDelete | crate::realm::Builtin::MapPrototypeClear | crate::realm::Builtin::MapPrototypeSize | crate::realm::Builtin::MapSpecies => 0i64,
        crate::realm::Builtin::WeakMap | crate::realm::Builtin::WeakMapPrototypeGet | crate::realm::Builtin::WeakMapPrototypeSet | crate::realm::Builtin::WeakMapPrototypeHas | crate::realm::Builtin::WeakMapPrototypeDelete => 2i64,
        crate::realm::Builtin::WeakSet | crate::realm::Builtin::WeakSetPrototypeAdd | crate::realm::Builtin::WeakSetPrototypeHas | crate::realm::Builtin::WeakSetPrototypeDelete => 3i64,
        _ => 1i64,
    };
}

#[inline(always)]
pub fn collection_size(n: &crate::source_vm::Node) -> i64 {
    return ((crate::value::num(n.value)) as i64);
}

pub fn collection_writable(job: &mut crate::source_vm::Job<'_>, o: i64) -> bool {
    if crate::source_vm::writable(&*(job), o) {
        return true;
    }
    let mut flavor: i64 = ((crate::source_vm::node(&*(job.heap), o).length) as i64);
    { let _a0 = crate::value::js_undefined(); let _a1 = if (flavor == 0i64) {
        b"a Map entry" as &[u8]
    } else if (flavor == 1i64) {
        b"a Set entry" as &[u8]
    } else if (flavor == 2i64) {
        b"a WeakMap entry" as &[u8]
    } else { b"a WeakSet entry" as &[u8] }; crate::source_vm::image_write(job, _a0, _a1) };
    return false;
}

pub fn clear_entries(heap: &mut crate::source_vm::Heap, o: i64) -> bool {
    let mut start: i64 = ((crate::source_vm::node(&*(heap), o).start) as i64);
    let mut count: i64 = ((crate::source_vm::node(&*(heap), o).count) as i64);
    if !(crate::source_vm::charge(heap, count)) {
        return false;
    }
    drop_run(heap, start, count);
    let m: &mut crate::source_vm::Node = crate::source_vm::node_mut(heap, o);
    m.start = 0u32;
    m.count = 0u32;
    m.function = 0u32;
    m.value = crate::value::number(0.0f64);
    crate::source_vm::note_collection_write(heap, o);
    return true;
}

pub fn drop_run(heap: &mut crate::source_vm::Heap, start: i64, count: i64) {
    for at in (start)..((start).wrapping_add(count)) {
        { let _a0 = crate::value::js_undefined(); crate::source_vm::set_slot(heap, at, _a0) };
    }
}

pub fn held_weakly(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return (crate::value::is_object(v) || (crate::value::is_symbol(v) && !(crate::source_vm::registered_symbol(heap, v))));
}

pub fn weak_key_error(job: &mut crate::source_vm::Job<'_>, flavor: i64) -> crate::value::Value {
    return { let _a0 = if (flavor == 2i64) {
        b"invalid value used as WeakMap key" as &[u8]
    } else { b"invalid value used as WeakSet key" as &[u8] }; crate::realm::type_error(job, _a0) };
}

#[inline(always)]
pub fn key_work(heap: &crate::source_vm::Heap, mut k: crate::value::Value) -> i64 {
    return (1i64).wrapping_add({ let _a0 = if crate::value::is_bigint(k) {
        crate::bigint::big_raw(k)
    } else { k }; crate::source_vm::str_len(heap, _a0) });
}

pub fn put_entry(heap: &mut crate::source_vm::Heap, o: i64, mut k: crate::value::Value, mut v: crate::value::Value) -> bool {
    let mut key: crate::value::Value = canonical_key(k);
    let mut kh: EntryKeyHash = entry_hash_exact(&*(heap), key);
    let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
    if (!(kh.exact) && (crate::value::is_hole(key) || crate::value::is_accessor(key))) {
        heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    if (n.count == 0u32) {
        return { let _a0 = kh.hash; append_entry(heap, o, key, v, _a0) };
    }
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = entry_stride(flavor);
    let mut capacity: i64 = entry_capacity(&n);
    let mut start: i64 = ((n.start) as i64);
    let mut count: i64 = ((n.count) as i64);
    let mut p: i64 = -1i64;
    let mut vacant: i64 = -1i64;
    let mut exact: bool = kh.exact;
    let mut is_str: bool = (!(exact) && crate::value::is_string(key));
    {
        let mut index: i64 = (capacity).wrapping_mul(stride);
        let mut mask: i64 = ((2i64).wrapping_mul(capacity)).wrapping_sub(1i64);
        let mut j: i64 = (((kh.hash) as i64) & mask);
        for step in 0i64..((2i64).wrapping_mul(capacity)) {
            let mut s: crate::value::Value = heap.values[((start).wrapping_add((index).wrapping_add(j))) as usize];
            if crate::value::is_hole(s) {
                vacant = j;
                break;
            }
            let mut pos: i64 = index_pos(s);
            let mut ek: crate::value::Value = heap.values[((start).wrapping_add((pos).wrapping_mul(stride))) as usize];
            if (ek.word == key.word) {
                p = pos;
                break;
            }
            if !(exact) {
                if is_str {
                    if (crate::value::is_string(ek) && crate::source_vm::same_text(&*(heap), ek, key)) {
                        p = pos;
                        break;
                    }
                } else if (!(crate::value::is_hole(ek)) && same_entry_key(&*(heap), ek, key)) {
                    p = pos;
                    break;
                }
            }
            j = ((j).wrapping_add(1i64) & mask);
        }
    }
    if (p < 0i64) {
        let mut used: i64 = ((n.function) as i64);
        let mut position: f64 = crate::value::num(n.namespace_value);
        if (((vacant >= 0i64) && (used < capacity)) && (position < collection_position_limit())) {
            { let _a1 = (start).wrapping_add((used).wrapping_mul(stride)); crate::source_vm::set_slot(heap, _a1, key) };
            if valued_flavor(flavor) {
                { let _a2 = ((start).wrapping_add((used).wrapping_mul(stride))).wrapping_add(1i64); crate::source_vm::set_slot(heap, _a2, v) };
            }
            { let _a3 = (((start).wrapping_add((used).wrapping_mul(stride))).wrapping_add(stride)).wrapping_sub(1i64); let _a4 = crate::value::number(position); crate::source_vm::set_slot(heap, _a3, _a4) };
            let mut f: f64 = ((used) as f64);
            { let _a5 = ((start).wrapping_add((capacity).wrapping_mul(stride))).wrapping_add(vacant); let _a6 = crate::value::number(f); crate::source_vm::set_slot(heap, _a5, _a6) };
            let mut size: f64 = (((collection_size(&n)).wrapping_add(1i64)) as f64);
            let m: &mut crate::source_vm::Node = crate::source_vm::node_mut(heap, o);
            m.function = (((used).wrapping_add(1i64)) as u32);
            m.value = crate::value::number(size);
            m.namespace_value = crate::value::number((position + 1.0f64));
            crate::source_vm::note_collection_write(heap, o);
            return true;
        }
        return { let _a7 = kh.hash; append_entry(heap, o, key, v, _a7) };
    }
    if valued_flavor(flavor) {
        { let _a8 = ((start).wrapping_add((p).wrapping_mul(stride))).wrapping_add(1i64); crate::source_vm::set_slot(heap, _a8, v) };
        crate::source_vm::note_collection_write(heap, o);
    }
    return true;
}

pub fn append_entry(heap: &mut crate::source_vm::Heap, o: i64, mut k: crate::value::Value, mut v: crate::value::Value, h: u32) -> bool {
    let mut position: f64 = crate::value::num(crate::source_vm::node(&*(heap), o).namespace_value);
    if (position >= collection_position_limit()) {
        heap.fault = crate::source_vm::Fault::WorkLimit;
        return false;
    }
    if ((crate::source_vm::node(&*(heap), o).count == 0u32) || (((crate::source_vm::node(&*(heap), o).function) as i64) >= entry_capacity(crate::source_vm::node(&*(heap), o)))) {
        if !(rebuild_run(heap, o)) {
            return false;
        }
    }
    let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = entry_stride(flavor);
    let mut capacity: i64 = entry_capacity(&n);
    let mut start: i64 = ((n.start) as i64);
    let mut p: i64 = ((n.function) as i64);
    { let _a0 = (start).wrapping_add((p).wrapping_mul(stride)); crate::source_vm::set_slot(heap, _a0, k) };
    if valued_flavor(flavor) {
        { let _a1 = ((start).wrapping_add((p).wrapping_mul(stride))).wrapping_add(1i64); crate::source_vm::set_slot(heap, _a1, v) };
    }
    { let _a2 = (((start).wrapping_add((p).wrapping_mul(stride))).wrapping_add(stride)).wrapping_sub(1i64); let _a3 = crate::value::number(position); crate::source_vm::set_slot(heap, _a2, _a3) };
    { let _a4 = (start).wrapping_add((capacity).wrapping_mul(stride)); let _a5 = (2i64).wrapping_mul(capacity); index_entry(heap, _a4, _a5, h, p) };
    let mut size: f64 = (((collection_size(&n)).wrapping_add(1i64)) as f64);
    let m: &mut crate::source_vm::Node = crate::source_vm::node_mut(heap, o);
    m.function = (((p).wrapping_add(1i64)) as u32);
    m.value = crate::value::number(size);
    m.namespace_value = crate::value::number((position + 1.0f64));
    crate::source_vm::note_collection_write(heap, o);
    return true;
}

pub fn rebuild_run(heap: &mut crate::source_vm::Heap, o: i64) -> bool {
    let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = entry_stride(flavor);
    let mut size: i64 = collection_size(&n);
    let mut used: i64 = ((n.function) as i64);
    let mut old: i64 = ((n.start) as i64);
    let mut capacity: i64 = rebuilt_capacity(size);
    let mut total: i64 = (capacity).wrapping_mul((stride).wrapping_add(2i64));
    let mut count: i64 = ((n.count) as i64);
    if !({ let _a0 = (total).wrapping_add(count); crate::source_vm::charge(heap, _a0) }) {
        return false;
    }
    if ((n.count > 0u32) && (capacity == entry_capacity(&n))) {
        let mut p: i64 = 0i64;
        for i in 0i64..(used) {
            let mut k: crate::value::Value = { let _a1 = (old).wrapping_add((i).wrapping_mul(stride)); crate::source_vm::slot(&*(heap), _a1) };
            if crate::value::is_hole(k) {
                continue;
            }
            if (p != i) {
                for j in 0i64..(stride) {
                    { let _a2 = ((old).wrapping_add((p).wrapping_mul(stride))).wrapping_add(j); let _a3 = { let _a4 = ((old).wrapping_add((i).wrapping_mul(stride))).wrapping_add(j); crate::source_vm::slot(&*(heap), _a4) }; crate::source_vm::set_slot(heap, _a2, _a3) };
                    { let _a5 = ((old).wrapping_add((i).wrapping_mul(stride))).wrapping_add(j); let _a6 = crate::value::js_hole(); crate::source_vm::set_slot(heap, _a5, _a6) };
                }
            }
            p = (p).wrapping_add(1i64);
        }
        for j in ((p).wrapping_mul(stride))..((used).wrapping_mul(stride)) {
            { let _a7 = (old).wrapping_add(j); let _a8 = crate::value::js_hole(); crate::source_vm::set_slot(heap, _a7, _a8) };
        }
        crate::source_vm::node_mut(heap, o).function = ((p) as u32);
        reindex_run(heap, o);
        return true;
    }
    let mut at: i64 = { let _a9 = crate::value::js_hole(); crate::source_vm::add_values(heap, &[], total, _a9) };
    if (at < 0i64) {
        return false;
    }
    let mut p: i64 = 0i64;
    for i in 0i64..(used) {
        let mut k: crate::value::Value = { let _a10 = (old).wrapping_add((i).wrapping_mul(stride)); crate::source_vm::slot(&*(heap), _a10) };
        if crate::value::is_hole(k) {
            continue;
        }
        for j in 0i64..(stride) {
            { let _a11 = ((at).wrapping_add((p).wrapping_mul(stride))).wrapping_add(j); let _a12 = { let _a13 = ((old).wrapping_add((i).wrapping_mul(stride))).wrapping_add(j); crate::source_vm::slot(&*(heap), _a13) }; crate::source_vm::set_slot(heap, _a11, _a12) };
        }
        p = (p).wrapping_add(1i64);
    }
    drop_run(heap, old, count);
    let m: &mut crate::source_vm::Node = crate::source_vm::node_mut(heap, o);
    m.start = ((at) as u32);
    m.count = ((total) as u32);
    m.function = ((p) as u32);
    reindex_run(heap, o);
    return true;
}

pub fn remove_entry(heap: &mut crate::source_vm::Heap, o: i64, p: i64) {
    let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = entry_stride(flavor);
    let mut start: i64 = ((n.start) as i64);
    { let _a0 = (start).wrapping_add((p).wrapping_mul(stride)); let _a1 = crate::value::js_hole(); crate::source_vm::set_slot(heap, _a0, _a1) };
    if valued_flavor(flavor) {
        { let _a2 = ((start).wrapping_add((p).wrapping_mul(stride))).wrapping_add(1i64); let _a3 = crate::value::js_hole(); crate::source_vm::set_slot(heap, _a2, _a3) };
    }
    let mut size: f64 = (((collection_size(&n)).wrapping_sub(1i64)) as f64);
    crate::source_vm::node_mut(heap, o).value = crate::value::number(size);
    crate::source_vm::note_collection_write(heap, o);
}

pub fn builtin_is(heap: &crate::source_vm::Heap, mut v: crate::value::Value, mut which: crate::realm::Builtin) -> bool {
    return (((crate::value::is_object(v) && (((crate::value::id(v)) as i64) < ((heap.nodes).len() as i64))) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) }.kind == 4i8)) && ({ let _a1 = ((crate::value::id(v)) as i64); crate::realm::builtin_of(heap, _a1) } == which));
}

pub fn start_collection(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value], base: i64, mut proto: crate::value::Value) {
    
    let mut flavor: i64 = constructor_flavor(b);
    let mut map: bool = valued_flavor(flavor);
    let mut c: crate::value::Value = { let _a0 = if crate::value::is_object(proto) {
        proto
    } else { crate::value::object(collection_prototype_row(flavor)) }; new_collection(job.heap, flavor, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut iterable: crate::value::Value = { let _a1 = crate::realm::arg(args, 0i64); crate::source_vm::form_value(job.heap, _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    if (crate::value::is_undefined(iterable) || crate::value::is_null(iterable)) {
        (job.operands).push(c);
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    { let _pv2 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: iterable, receiver: c, argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Collection { which: b, }, }; (job.frames).push(_pv2) };
    { let _a3 = if map {
        b"set" as &[u8]
    } else { b"add" as &[u8] }; crate::array_methods::get_named(job, b, c, _a3) };
}

pub const fn collection_prototype_row(flavor: i64) -> i64 {
    return if (flavor == 0i64) {
        crate::realm::map_prototype_row()
    } else if (flavor == 1i64) {
        crate::realm::set_prototype_row()
    } else if (flavor == 2i64) {
        crate::realm::weak_map_prototype_row()
    } else { crate::realm::weak_set_prototype_row() };
}

pub fn new_collection(heap: &mut crate::source_vm::Heap, flavor: i64, mut proto: crate::value::Value) -> crate::value::Value {
    return { let _a0 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 35i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: ((flavor) as u32), start: 0u32, count: 0u32, value: crate::value::number(0.0f64), namespace_value: crate::value::number(0.0f64), }, crate::source_vm::compact_link(proto)); crate::source_vm::allocate(heap, _a0) };
}

pub fn collection_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (frame.pc == 11i64) {
        fast_step(job, at, b);
        return;
    }
    if (((job.operands).len() as i64) != (frame.operand_base).wrapping_add(1i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut v: crate::value::Value = (job.operands).pop_checked();
    match frame.pc {
        0i64 => {
            take_adder(job, at, b, v);
        },
        1i64 => {
            if !(crate::value::is_object(v)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            job.frames[(at) as usize].callee = v;
            next_entry(job, at, b);
        },
        2i64 => {
            entry_result(job, at, b, v);
        },
        3i64 => {
            { let _a0 = { let _a1 = crate::source_vm::form_value(job.heap, v); crate::source_vm::truthy(&*(job.heap), _a1) }; entry_done(job, at, b, _a0) };
        },
        4i64 => {
            take_entry(job, at, b, v);
        },
        5i64 => {
            take_entry_key(job, at, b, v);
        },
        6i64 => {
            { let _a2 = job.frames[(at) as usize].input; add_entry(job, at, b, _a2, v) };
        },
        7i64 => {
            crate::object_statics::close_unguard(job, at, 8i64);
            next_entry(job, at, b);
        },
        8i64 => {
            close_entries(job, at, b, v);
        },
        9i64 => {
            return_entries(job, at, v);
        },
        10i64 => {
            rethrow_entries(job, at);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn fast_step(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut a: crate::value::Value = frame.callee;
    let mut i: i64 = frame.index;
    if !(fast_array(&*(job.heap), a)) {
        leave_fast(job, at, b);
        return;
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(a)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
    if (i >= ((n.length) as i64)) {
        { let _a1 = frame.receiver; crate::source_vm::finish_native(job, frame, _a1) };
        return;
    }
    let mut item: crate::value::Value = if (i < ((n.count) as i64)) {
        { let _a2: crate::source_vm::Node = *(&n); crate::source_vm::array_slot(&*(job.heap), &_a2, i) }
    } else { crate::value::js_hole() };
    if (crate::value::is_hole(item) || (entry_pairs(b) && !(fast_pair(&*(job.heap), item)))) {
        leave_fast(job, at, b);
        return;
    }
    let mut k: crate::value::Value = item;
    let mut v: crate::value::Value = crate::value::js_undefined();
    if entry_pairs(b) {
        let mut e: crate::source_vm::Node = { let _a3 = ((crate::value::id(item)) as i64); *(crate::source_vm::node(&*(job.heap), _a3)) };
        k = { let _a4: crate::source_vm::Node = *(&e); crate::source_vm::array_slot(&*(job.heap), &_a4, 0i64) };
        v = { let _a5: crate::source_vm::Node = *(&e); crate::source_vm::array_slot(&*(job.heap), &_a5, 1i64) };
    }
    if (weak_flavor(constructor_flavor(b)) && !(held_weakly(&*(job.heap), k))) {
        leave_fast(job, at, b);
        return;
    }
    if ((!(crate::source_vm::valid(job.heap, k)) || !({ let _a6 = key_work(&*(job.heap), k); crate::source_vm::charge(job.heap, _a6) })) || !({ let _a7 = ((crate::value::id(frame.receiver)) as i64); put_entry(job.heap, _a7, k, v) })) {
        return;
    }
    { let _ix8 = (at) as usize; let _rhs9 = (i).wrapping_add(1i64); job.frames[_ix8].index = _rhs9; }
}

pub fn fast_array(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    if (!(crate::value::is_object(v)) || (((crate::value::id(v)) as i64) >= ((heap.nodes).len() as i64))) {
        return false;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) });
    return (((n.kind == 1i8) && !(crate::source_vm::initialized(&n))) && crate::source_vm::implicit_parent(&n));
}

pub fn leave_fast(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut cursor: crate::value::Value = { let _a0 = frame.callee; crate::iterators::new_cursor(job, _a0, 0i64) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    { let _a1 = ((crate::value::id(cursor)) as i64); crate::source_vm::node_mut(job.heap, _a1) }.length = ((frame.index) as u32);
    let mut record: crate::value::Value = { let _a2 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a2) };
    if (((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a3 = ((crate::value::id(record)) as i64); let _a4 = crate::source_vm::attrs_data(); crate::realm::realm_value(job.heap, _a3, b"iterator" as &[u8], cursor, _a4) })) || !({ let _a5 = ((crate::value::id(record)) as i64); let _a6 = crate::value::object(crate::realm::realm_function_row(crate::realm::Builtin::ArrayIteratorPrototypeNext)); let _a7 = crate::source_vm::attrs_data(); crate::realm::realm_value(job.heap, _a5, b"next" as &[u8], _a6, _a7) })) {
        return;
    }
    job.frames[(at) as usize].callee = record;
    next_entry(job, at, b);
}

pub fn next_entry(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    let mut record: crate::value::Value = job.frames[(at) as usize].callee;
    let mut it: crate::value::Value = crate::object_statics::record_field(job, record, b"iterator" as &[u8]);
    let mut next: crate::value::Value = crate::object_statics::record_field(job, record, b"next" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::function_calls::is_callable(&*(job.heap), next)) {
        crate::realm::type_error(job, b"iterator next is not a function" as &[u8]);
        return;
    }
    job.frames[(at) as usize].pc = 2i64;
    { let _ix0 = (at) as usize; let _rhs1 = crate::value::js_undefined(); job.frames[_ix0].input = _rhs1; }
    crate::function_calls::call_accessor(job, next, it, &[]);
}

#[inline(always)]
pub fn entry_pairs(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::Map) || (b == crate::realm::Builtin::WeakMap));
}

pub fn fast_pair(heap: &crate::source_vm::Heap, mut e: crate::value::Value) -> bool {
    if (!(crate::value::is_object(e)) || (((crate::value::id(e)) as i64) >= ((heap.nodes).len() as i64))) {
        return false;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(e)) as i64); crate::source_vm::node(heap, _a0) });
    return ((((((n.kind == 1i8) && !(crate::source_vm::initialized(&n))) && (n.length >= 2u32)) && (n.count >= 2u32)) && !(crate::value::is_hole(crate::source_vm::array_slot(heap, &n, 0i64)))) && !(crate::value::is_hole(crate::source_vm::array_slot(heap, &n, 1i64))));
}

pub fn take_adder(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut adder: crate::value::Value) {
    
    let mut f: crate::value::Value = crate::source_vm::form_value(job.heap, adder);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::function_calls::is_callable(&*(job.heap), f)) {
        { let _a0 = if (b == crate::realm::Builtin::Map) {
            b"Map: 'set' is not a function" as &[u8]
        } else if (b == crate::realm::Builtin::Set) {
            b"Set: 'add' is not a function" as &[u8]
        } else if (b == crate::realm::Builtin::WeakMap) {
            b"WeakMap: 'set' is not a function" as &[u8]
        } else { b"WeakSet: 'add' is not a function" as &[u8] }; crate::realm::type_error(job, _a0) };
        return;
    }
    job.frames[(at) as usize].output = f;
    let mut iterable: crate::value::Value = job.frames[(at) as usize].callee;
    if (realm_adder(&*(job.heap), b, f) && fast_source(job.heap, iterable)) {
        job.frames[(at) as usize].pc = 11i64;
        job.frames[(at) as usize].index = 0i64;
        return;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    job.frames[(at) as usize].pc = 1i64;
    crate::source_vm::get_iterator(job, iterable, -1i64);
}

pub fn realm_adder(heap: &crate::source_vm::Heap, mut b: crate::realm::Builtin, mut adder: crate::value::Value) -> bool {
    return { let _a0 = if (b == crate::realm::Builtin::Map) {
        crate::realm::Builtin::MapPrototypeSet
    } else if (b == crate::realm::Builtin::Set) {
        crate::realm::Builtin::SetPrototypeAdd
    } else if (b == crate::realm::Builtin::WeakMap) {
        crate::realm::Builtin::WeakMapPrototypeSet
    } else { crate::realm::Builtin::WeakSetPrototypeAdd }; builtin_is(heap, adder, _a0) };
}

pub fn fast_source(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    if (!(crate::value::is_object(v)) || (((crate::value::id(v)) as i64) >= ((heap.nodes).len() as i64))) {
        return false;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(heap), _a0) });
    if ((((n.kind != 1i8) || crate::source_vm::initialized(&n)) || !(crate::source_vm::implicit_parent(&n))) || (crate::source_vm::key_count(&n) != 0u32)) {
        return false;
    }
    let mut values: crate::source_vm::Own = { let _a1 = crate::value::object(crate::realm::array_prototype_row()); let _a2 = crate::value::symbol_value(0i64); crate::source_vm::own_entry(heap, _a1, _a2) };
    if (((heap.fault != crate::source_vm::Fault::None) || !(values.found)) || !({ let _a3 = values.value; let _a4 = crate::realm::Builtin::ArrayPrototypeValues; builtin_is(&*(heap), _a3, _a4) })) {
        return false;
    }
    let mut k: crate::value::Value = crate::source_vm::key_named(heap, b"next" as &[u8]);
    if (heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let mut next: crate::source_vm::Own = { let _a5 = crate::value::object(crate::realm::array_iterator_prototype_row()); crate::source_vm::own_entry(heap, _a5, k) };
    return (((heap.fault == crate::source_vm::Fault::None) && next.found) && { let _a6 = next.value; let _a7 = crate::realm::Builtin::ArrayIteratorPrototypeNext; builtin_is(&*(heap), _a6, _a7) });
}

pub fn entry_result(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut r: crate::value::Value) {
    
    if !(crate::value::is_object(r)) {
        crate::realm::type_error(job, b"iterator result is not an object" as &[u8]);
        return;
    }
    job.frames[(at) as usize].input = r;
    let (mut ready, mut done) = crate::object_statics::read_field(job, at, b, r, b"done" as &[u8], 3i64);
    if ready {
        { let _a0 = { let _a1 = crate::source_vm::form_value(job.heap, done); crate::source_vm::truthy(&*(job.heap), _a1) }; entry_done(job, at, b, _a0) };
    }
}

pub fn entry_done(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, done: bool) {
    if done {
        { let _a0 = job.frames[(at) as usize]; let _a1 = job.frames[(at) as usize].receiver; crate::source_vm::finish_native(job, _a0, _a1) };
        return;
    }
    let (mut ready, mut v) = { let _a2 = job.frames[(at) as usize].input; crate::object_statics::read_field(job, at, b, _a2, b"value" as &[u8], 4i64) };
    if ready {
        take_entry(job, at, b, v);
    }
}

pub fn take_entry(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut v: crate::value::Value) {
    
    { let _ix0 = (at) as usize; let _rhs1 = crate::value::js_undefined(); job.frames[_ix0].input = _rhs1; }
    crate::object_statics::close_guard(job, at, 8i64);
    if !(entry_pairs(b)) {
        { let _a2 = crate::value::js_undefined(); add_entry(job, at, b, v, _a2) };
        return;
    }
    let mut e: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::value::is_object(e)) {
        crate::realm::type_error(job, b"iterator value is not an entry object" as &[u8]);
        return;
    }
    job.frames[(at) as usize].input = e;
    let (mut ready, mut k) = crate::object_statics::read_field(job, at, b, e, b"0" as &[u8], 5i64);
    if ready {
        take_entry_key(job, at, b, k);
    }
}

pub fn add_entry(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut k: crate::value::Value, mut v: crate::value::Value) {
    
    let mut adder: crate::value::Value = job.frames[(at) as usize].output;
    let mut c: crate::value::Value = job.frames[(at) as usize].receiver;
    if realm_adder(&*(job.heap), b, adder) {
        let mut flavor: i64 = constructor_flavor(b);
        if (weak_flavor(flavor) && !(held_weakly(&*(job.heap), k))) {
            if crate::source_vm::charge(job.heap, 1i64) {
                weak_key_error(job, flavor);
            }
            return;
        }
        if ((!(crate::source_vm::valid(job.heap, k)) || !({ let _a0 = key_work(&*(job.heap), k); crate::source_vm::charge(job.heap, _a0) })) || !({ let _a1 = ((crate::value::id(c)) as i64); put_entry(job.heap, _a1, k, v) })) {
            return;
        }
        crate::object_statics::close_unguard(job, at, 8i64);
        next_entry(job, at, b);
        return;
    }
    job.frames[(at) as usize].pc = 7i64;
    { let _ix2 = (at) as usize; let _rhs3 = crate::value::js_undefined(); job.frames[_ix2].input = _rhs3; }
    if entry_pairs(b) {
        { let _a4: [crate::value::Value; 2] = [k, v]; crate::function_calls::call_accessor(job, adder, c, &_a4[..]) };
    } else {
        { let _a5: [crate::value::Value; 1] = [k]; crate::function_calls::call_accessor(job, adder, c, &_a5[..]) };
    }
}

pub fn take_entry_key(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut k: crate::value::Value) {
    
    let (mut ready, mut v) = { let _a0 = job.frames[(at) as usize].input; crate::object_statics::read_field(job, at, b, _a0, b"1" as &[u8], 6i64) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if ready {
        add_entry(job, at, b, k, v);
        return;
    }
    job.frames[(at) as usize].input = k;
}

pub fn close_entries(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut e: crate::value::Value) {
    
    job.frames[(at) as usize].input = e;
    let mut it: crate::value::Value = { let _a0 = job.frames[(at) as usize].callee; crate::object_statics::record_field(job, _a0, b"iterator" as &[u8]) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    crate::object_statics::close_guard(job, at, 10i64);
    let (mut ready, mut m) = crate::object_statics::read_field(job, at, b, it, b"return" as &[u8], 9i64);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if ready {
        return_entries(job, at, m);
    }
}

pub fn return_entries(job: &mut crate::source_vm::Job<'_>, at: i64, mut method: crate::value::Value) {
    
    let mut m: crate::value::Value = crate::source_vm::form_value(job.heap, method);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if ((crate::value::tag(m) <= 1i64) || !(crate::function_calls::is_callable(&*(job.heap), m))) {
        rethrow_entries(job, at);
        return;
    }
    let mut it: crate::value::Value = { let _a0 = job.frames[(at) as usize].callee; crate::object_statics::record_field(job, _a0, b"iterator" as &[u8]) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    job.frames[(at) as usize].pc = 10i64;
    crate::function_calls::call_accessor(job, m, it, &[]);
}

pub fn rethrow_entries(job: &mut crate::source_vm::Job<'_>, at: i64) {
    crate::object_statics::close_unguard(job, at, 10i64);
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    { let _a0 = frame.input; crate::source_vm::raise(job, _a0, frame) };
}

pub fn collection_for_each_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (frame.pc == 1i64) {
        (job.operands).pop_checked();
        job.frames[(at) as usize].pc = 0i64;
        return;
    }
    if (frame.pc != 0i64) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut o: u32 = crate::value::id(frame.input);
    let mut p: i64 = { let _a0 = frame.index; seek_entry(job.heap, ((o) as i64), _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (p < 0i64) {
        { let _a1 = crate::value::js_undefined(); crate::source_vm::finish_native(job, frame, _a1) };
        return;
    }
    let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(job.heap), ((o) as i64)));
    let mut flavor: i64 = ((n.length) as i64);
    let mut stride: i64 = entry_stride(flavor);
    let mut entry: i64 = (((n.start) as i64)).wrapping_add((p).wrapping_mul(stride));
    { let _ix2 = (at) as usize; let _rhs3 = (((crate::value::num({ let _a4 = ((entry).wrapping_add(stride)).wrapping_sub(1i64); crate::source_vm::slot(&*(job.heap), _a4) })) as i64)).wrapping_add(1i64); job.frames[_ix2].index = _rhs3; }
    let mut k: crate::value::Value = crate::source_vm::slot(&*(job.heap), entry);
    if crate::value::is_hole(k) {
        return;
    }
    let mut v: crate::value::Value = if (flavor == 0i64) {
        { let _a5 = (entry).wrapping_add(1i64); crate::source_vm::slot(&*(job.heap), _a5) }
    } else { k };
    job.frames[(at) as usize].pc = 1i64;
    { let _a6 = frame.callee; let _a7 = frame.receiver; let _a8: [crate::value::Value; 3] = [v, k, frame.input]; crate::function_calls::call_accessor(job, _a6, _a7, &_a8[..]) };
}

pub fn collection_method(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::MapPrototypeGet | crate::realm::Builtin::MapPrototypeSet | crate::realm::Builtin::MapPrototypeHas | crate::realm::Builtin::MapPrototypeDelete | crate::realm::Builtin::MapPrototypeClear | crate::realm::Builtin::MapPrototypeSize | crate::realm::Builtin::MapSpecies | crate::realm::Builtin::SetPrototypeAdd | crate::realm::Builtin::SetPrototypeHas | crate::realm::Builtin::SetPrototypeDelete | crate::realm::Builtin::SetPrototypeClear | crate::realm::Builtin::SetPrototypeSize | crate::realm::Builtin::SetSpecies | crate::realm::Builtin::WeakMapPrototypeGet | crate::realm::Builtin::WeakMapPrototypeSet | crate::realm::Builtin::WeakMapPrototypeHas | crate::realm::Builtin::WeakMapPrototypeDelete | crate::realm::Builtin::WeakSetPrototypeAdd | crate::realm::Builtin::WeakSetPrototypeHas | crate::realm::Builtin::WeakSetPrototypeDelete => true,
        _ => false,
    };
}

pub fn direct_collection(job: &mut crate::source_vm::Job<'_>, mut callee: crate::value::Value, allowance: i64, used: &mut i64) -> bool {
    
    if ((((!(crate::value::is_object(callee)) || ((((crate::value::id(callee)) as i64) != crate::realm::map_row()) && (((crate::value::id(callee)) as i64) != crate::realm::set_row()))) || !(crate::source_vm::unlimited_application(&*(job.heap)))) || job.heap.reclaim) || (((job.frames).len() as i64) >= job.heap.limits.frames)) {
        return false;
    }
    let mut map: bool = (((crate::value::id(callee)) as i64) == crate::realm::map_row());
    let mut b: crate::realm::Builtin = if map {
        crate::realm::Builtin::Map
    } else { crate::realm::Builtin::Set };
    let mut base: i64 = (((job.operands).len() as i64)).wrapping_sub(2i64);
    let mut iterable: crate::value::Value = job.operands[((base).wrapping_add(1i64)) as usize];
    if ((!(builtin_is(&*(job.heap), callee, b)) || (iterable == job.root_receiver)) || !(fast_array(&*(job.heap), iterable))) {
        return false;
    }
    let mut a: crate::source_vm::Node = { let _a0 = ((crate::value::id(iterable)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
    if (crate::source_vm::key_count(&a) != 0u32) {
        return false;
    }
    let mut room: i64 = if (allowance < 0i64) {
        crate::reclaim::reclaim_interval()
    } else { crate::gs_std_std::min__i64((allowance).wrapping_sub((*used)), crate::reclaim::reclaim_interval()) };
    if (((room < 2i64) || ((a.length > 0u32) && (room == 2i64))) || ((job.heap.limits.steps).wrapping_sub(job.steps) < room)) {
        return false;
    }
    let mut flavor: i64 = constructor_flavor(b);
    let mut proto: i64 = collection_prototype_row(flavor);
    let mut key: crate::value::Value = { let _a1 = if map {
        b"set" as &[u8]
    } else { b"add" as &[u8] }; crate::source_vm::find_key(&*(job.heap), _a1) };
    if !(crate::value::is_string(key)) {
        return false;
    }
    let mut adder: crate::source_vm::Own = crate::source_vm::find_own(job.heap, proto, key);
    if ((((job.heap.fault != crate::source_vm::Fault::None) || !(adder.found)) || !({ let _a2 = adder.value; realm_adder(&*(job.heap), b, _a2) })) || !(fast_source(job.heap, iterable))) {
        return (job.heap.fault != crate::source_vm::Fault::None);
    }
    let mut len: i64 = ((a.length) as i64);
    let mut stop: i64 = crate::gs_std_std::min__i64(crate::gs_std_std::min__i64(len, ((a.count) as i64)), (room).wrapping_sub(2i64));
    let mut count: i64 = 0i64;
    while (count < stop) {
        let mut item: crate::value::Value = { let _a3: crate::source_vm::Node = *(&a); crate::source_vm::array_slot(&*(job.heap), &_a3, count) };
        if (crate::value::is_hole(item) || (map && !(fast_pair(&*(job.heap), item)))) {
            break;
        }
        count = (count).wrapping_add(1i64);
    }
    let mut cap: i64 = presized_capacity(count);
    let mut stride: i64 = entry_stride(flavor);
    if ((len != 0i64) && ((count == 0i64) || !({ let _a4 = (cap).wrapping_mul((stride).wrapping_add(2i64)); crate::source_vm::values_fit(&*(job.heap), _a4) }))) {
        return false;
    }
    let mut c: crate::value::Value = { let _a5 = crate::value::object(proto); new_collection(job.heap, flavor, _a5) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return true;
    }
    (job.operands).truncate_checked((base) as usize);
    if job.heap.reclaim {
        count = 0i64;
    }
    let mut steps: i64 = ((1i64).wrapping_add(count)).wrapping_add(if (count == len) {
        1i64
    } else { 0i64 });
    if !(crate::source_vm::charge(job.heap, steps)) {
        return true;
    }
    *used = (*used).wrapping_add(steps);
    job.steps = (job.steps).wrapping_add(steps);
    if (count > 0i64) {
        { let _a6 = ((crate::value::id(c)) as i64); let _a7 = ((a.start) as i64); let _a8 = crate::source_vm::bitmap_array(&a); fill_presized_array(job.heap, _a6, _a7, count, map, cap, stride, _a8) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return true;
        }
    }
    if (count == len) {
        (job.operands).push(c);
    } else {
        { let _pv9 = crate::source_vm::Frame { function: -1i64, pc: 11i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: iterable, receiver: c, argument_count: 0i64, input: crate::value::js_undefined(), output: adder.value, index: count, native: crate::source_vm::Native::Collection { which: b, }, }; (job.frames).push(_pv9) };
    }
    return true;
}

pub fn presized_capacity(count: i64) -> i64 {
    let mut capacity: i64 = collection_minimum();
    while (capacity < count) {
        capacity = (capacity).wrapping_mul(2i64);
    }
    return capacity;
}

pub fn fill_presized_array(heap: &mut crate::source_vm::Heap, o: i64, a_start: i64, limit_i: i64, map: bool, cap: i64, stride: i64, bitmap: bool) {
    let mut total: i64 = (cap).wrapping_mul((stride).wrapping_add(2i64));
    if !(crate::source_vm::charge(heap, total)) {
        return;
    }
    let mut at: i64 = { let _a0 = crate::value::js_hole(); crate::source_vm::add_values(heap, &[], total, _a0) };
    if (at < 0i64) {
        return;
    }
    let m: &mut crate::source_vm::Node = crate::source_vm::node_mut(heap, o);
    m.start = ((at) as u32);
    m.count = ((total) as u32);
    let mut index: i64 = (cap).wrapping_mul(stride);
    let mut mask: i64 = ((2i64).wrapping_mul(cap)).wrapping_sub(1i64);
    let mut used: i64 = 0i64;
    for i in 0i64..(limit_i) {
        let mut item: crate::value::Value = if bitmap {
            crate::source_vm::bitmap_slot(&(heap.values)[..], &(heap.fills)[..], &(heap.filled)[..], a_start, i)
        } else { { let _a1 = (a_start).wrapping_add(i); crate::source_vm::slot(&*(heap), _a1) } };
        let mut k: crate::value::Value = item;
        let mut v: crate::value::Value = crate::value::js_undefined();
        if map {
            let en: crate::source_vm::Node = *({ let _a2 = ((crate::value::id(item)) as i64); crate::source_vm::node(&*(heap), _a2) });
            k = crate::source_vm::array_slot(&*(heap), &en, 0i64);
            v = crate::source_vm::array_slot(&*(heap), &en, 1i64);
        }
        if (!(crate::source_vm::valid(heap, k)) || !({ let _a3 = key_work(&*(heap), k); crate::source_vm::charge(heap, _a3) })) {
            let w: &mut crate::source_vm::Node = crate::source_vm::node_mut(heap, o);
            w.function = ((used) as u32);
            w.value = crate::value::number(((used) as f64));
            w.namespace_value = crate::value::number(((used) as f64));
            return;
        }
        let mut key: crate::value::Value = canonical_key(k);
        let mut is_str: bool = crate::value::is_string(key);
        let mut kh: EntryKeyHash = classify_entry_key(&*(heap), key);
        let mut j: i64 = (((kh.hash) as i64) & mask);
        loop {
            let mut s: crate::value::Value = heap.values[((at).wrapping_add((index).wrapping_add(j))) as usize];
            if crate::value::is_hole(s) {
                let mut off: i64 = (used).wrapping_mul(stride);
                let mut pos: crate::value::Value = crate::value::number(((used) as f64));
                heap.values[((at).wrapping_add(off)) as usize] = key;
                if map {
                    { let _ix4 = ((at).wrapping_add((off).wrapping_add(1i64))) as usize; let _rhs5 = v; heap.values[_ix4] = _rhs5; }
                }
                { let _ix6 = ((at).wrapping_add(((off).wrapping_add(stride)).wrapping_sub(1i64))) as usize; let _rhs7 = pos; heap.values[_ix6] = _rhs7; }
                { let _ix8 = ((at).wrapping_add((index).wrapping_add(j))) as usize; let _rhs9 = pos; heap.values[_ix8] = _rhs9; }
                used = (used).wrapping_add(1i64);
                break;
            }
            let mut off: i64 = (((crate::value::num(s)) as i64)).wrapping_mul(stride);
            let mut ek: crate::value::Value = heap.values[((at).wrapping_add(off)) as usize];
            if ((ek.word == key.word) || (!(kh.exact) && if is_str {
                (crate::value::is_string(ek) && crate::source_vm::same_text(&*(heap), ek, key))
            } else { same_entry_key(&*(heap), ek, key) })) {
                if map {
                    { let _ix10 = ((at).wrapping_add((off).wrapping_add(1i64))) as usize; let _rhs11 = v; heap.values[_ix10] = _rhs11; }
                }
                break;
            }
            j = ((j).wrapping_add(1i64) & mask);
        }
    }
    let w: &mut crate::source_vm::Node = crate::source_vm::node_mut(heap, o);
    w.function = ((used) as u32);
    w.value = crate::value::number(((used) as f64));
    w.namespace_value = crate::value::number(((used) as f64));
    if ((used <= (cap / 2i64)) && (cap > collection_minimum())) {
        let mut smaller: i64 = (presized_capacity(used)).wrapping_mul((stride).wrapping_add(2i64));
        w.count = ((smaller) as u32);
        { let _rn12 = ((at).wrapping_add(smaller)) as usize; (heap.values).truncate_checked(_rn12) };
        reindex_run(heap, o);
    }
    crate::source_vm::note_collection_write(heap, o);
}

