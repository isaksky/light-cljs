// Emitted from crates/big-boy-pants-js/src/buffers.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const element_type__Data: i64 = 0i64;
pub const element_type__Int8: i64 = 1i64;
pub const element_type__Uint8: i64 = 2i64;
pub const element_type__Uint8Clamped: i64 = 3i64;
pub const element_type__Int16: i64 = 4i64;
pub const element_type__Uint16: i64 = 5i64;
pub const element_type__Int32: i64 = 6i64;
pub const element_type__Uint32: i64 = 7i64;
pub const element_type__Float32: i64 = 8i64;
pub const element_type__Float64: i64 = 9i64;
pub const element_type__BigInt64: i64 = 10i64;
pub const element_type__BigUint64: i64 = 11i64;
pub const element_type__Count: i64 = 12i64;
pub const view_key__Ordinary: i64 = -1i64;
pub const view_key__Invalid: i64 = -2i64;
pub const view_pc__Write: i64 = 1i64;
pub const view_pc__Copy: i64 = 2i64;
pub const view_pc__Element: i64 = 3i64;
pub const view_pc__Converted: i64 = 4i64;
pub const view_pc__SetLength: i64 = 5i64;
pub const view_pc__SetElement: i64 = 6i64;
pub const view_pc__SetValue: i64 = 7i64;

pub fn binary_accessor(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::BufferByteLength | crate::realm::Builtin::DataBuffer | crate::realm::Builtin::DataByteLength | crate::realm::Builtin::DataByteOffset | crate::realm::Builtin::TypedBuffer | crate::realm::Builtin::TypedByteLength | crate::realm::Builtin::TypedByteOffset | crate::realm::Builtin::TypedLength => true,
        _ => false,
    };
}

pub fn link_buffers(h: &mut crate::source_vm::Heap) -> bool {
    if (!({ let _a0 = crate::realm::buffer_row(); let _a1 = crate::realm::buffer_prototype_row(); crate::realm::link_constructor(h, _a0, _a1) }) || !({ let _a2 = crate::realm::buffer_prototype_row(); let _a3 = crate::value::symbol_value(4i64); let _a4 = crate::source_vm::key_named(h, b"ArrayBuffer" as &[u8]); let _a5 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(h, _a2, _a3, _a4, _a5) })) {
        return false;
    }
    for t in 0i64..(12i64) {
        let mut row: i64 = ((crate::realm::buffer_row()).wrapping_add(1i64)).wrapping_add(t);
        let info: crate::realm::BuiltinInfo = *(&crate::realm::BUILTINS[(crate::source_vm::node(&*(h), row).function) as usize]);
        bbp_rt::goose_assert((binary_kind(info.which) == t), 71);
        let mut proto: i64 = crate::realm::view_prototype_row(t);
        if (!(crate::realm::link_constructor(h, row, proto)) || !({ let _a6 = crate::value::symbol_value(4i64); let _a7 = crate::source_vm::key_named(h, &(info.name)[..]); let _a8 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(h, proto, _a6, _a7, _a8) })) {
            return false;
        }
        if (t != 0i64) {
            for &o in ([row, proto])[..].iter() {
                if !({ let _a9 = crate::value::number(((view_width(t)) as f64)); crate::realm::realm_value(h, o, b"BYTES_PER_ELEMENT" as &[u8], _a9, 0u8) }) {
                    return false;
                }
            }
        }
    }
    for &b in ([
        crate::realm::Builtin::ArrayPrototypeValues, crate::realm::Builtin::ArrayPrototypeKeys, crate::realm::Builtin::ArrayPrototypeEntries, crate::realm::Builtin::ArrayPrototypeJoin, crate::realm::Builtin::ArrayPrototypeToString, crate::realm::Builtin::ArrayPrototypeForEach, crate::realm::Builtin::ArrayPrototypeSome, crate::realm::Builtin::ArrayPrototypeEvery, crate::realm::Builtin::ArrayPrototypeAt, crate::realm::Builtin::ArrayPrototypeIndexOf, crate::realm::Builtin::ArrayPrototypeLastIndexOf, crate::realm::Builtin::ArrayPrototypeIncludes, crate::realm::Builtin::ArrayPrototypeReduce, crate::realm::Builtin::ArrayPrototypeReduceRight, crate::realm::Builtin::ArrayPrototypeFill, crate::realm::Builtin::ArrayPrototypeReverse, 
        crate::realm::Builtin::ArrayPrototypeCopyWithin, crate::realm::Builtin::ArrayPrototypeFind, crate::realm::Builtin::ArrayPrototypeFindIndex, crate::realm::Builtin::ArrayPrototypeFindLast, crate::realm::Builtin::ArrayPrototypeFindLastIndex
    ])[..].iter() {
        let mut f: crate::value::Value = crate::value::object(crate::realm::realm_function_row(b));
        if !({ let _a10 = crate::realm::typed_prototype_row(); let _a11 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::realm::realm_value(h, _a10, &(crate::realm::BUILTINS[(crate::realm::code(b)) as usize].name)[..], f, _a11) }) {
            return false;
        }
        if ((b == crate::realm::Builtin::ArrayPrototypeValues) && !({ let _a12 = crate::realm::typed_prototype_row(); let _a13 = crate::value::symbol_value(0i64); let _a14 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(h, _a12, _a13, f, _a14) })) {
            return false;
        }
    }
    return true;
}

pub fn binary_kind(mut b: crate::realm::Builtin) -> i64 {
    return match b {
        crate::realm::Builtin::DataView => 0i64,
        crate::realm::Builtin::Int8Array | crate::realm::Builtin::DataGetInt8 | crate::realm::Builtin::DataSetInt8 => 1i64,
        crate::realm::Builtin::Uint8Array | crate::realm::Builtin::DataGetUint8 | crate::realm::Builtin::DataSetUint8 => 2i64,
        crate::realm::Builtin::Uint8ClampedArray => 3i64,
        crate::realm::Builtin::Int16Array | crate::realm::Builtin::DataGetInt16 | crate::realm::Builtin::DataSetInt16 => 4i64,
        crate::realm::Builtin::Uint16Array | crate::realm::Builtin::DataGetUint16 | crate::realm::Builtin::DataSetUint16 => 5i64,
        crate::realm::Builtin::Int32Array | crate::realm::Builtin::DataGetInt32 | crate::realm::Builtin::DataSetInt32 => 6i64,
        crate::realm::Builtin::Uint32Array | crate::realm::Builtin::DataGetUint32 | crate::realm::Builtin::DataSetUint32 => 7i64,
        crate::realm::Builtin::Float32Array | crate::realm::Builtin::DataGetFloat32 | crate::realm::Builtin::DataSetFloat32 => 8i64,
        crate::realm::Builtin::Float64Array | crate::realm::Builtin::DataGetFloat64 | crate::realm::Builtin::DataSetFloat64 => 9i64,
        crate::realm::Builtin::BigInt64Array | crate::realm::Builtin::DataGetBigInt64 | crate::realm::Builtin::DataSetBigInt64 => 10i64,
        crate::realm::Builtin::BigUint64Array | crate::realm::Builtin::DataGetBigUint64 | crate::realm::Builtin::DataSetBigUint64 => 11i64,
        _ => -1i64,
    };
}

pub fn view_width(t: i64) -> i64 {
    return match t {
        0i64 | 1i64 | 2i64 | 3i64 => 1i64,
        4i64 | 5i64 => 2i64,
        6i64 | 7i64 | 8i64 => 4i64,
        9i64 | 10i64 | 11i64 => 8i64,
        _ => 0i64,
    };
}

pub fn view_number(h: &crate::source_vm::Heap, n: &crate::source_vm::Node, i: i64) -> f64 {
    let mut width: i64 = view_width(((n.function) as i64));
    let mut at: i64 = { let _a0 = (i).wrapping_mul(width); view_at(h, n, _a0) };
    return unpack_number(((n.function) as i64), width, read_bytes(h, at, width, true));
}

pub fn view_at(h: &crate::source_vm::Heap, n: &crate::source_vm::Node, offset: i64) -> i64 {
    return (((({ let _a0 = ((crate::value::id(n.value)) as i64); crate::source_vm::node(h, _a0) }.start) as i64)).wrapping_add(((n.start) as i64))).wrapping_add(offset);
}

pub fn read_bytes(h: &crate::source_vm::Heap, position: i64, count: i64, little: bool) -> u64 {
    let mut bits: u64 = 0u64;
    for i in 0i64..(count) {
        let mut at: i64 = (position).wrapping_add(if little {
            ((count).wrapping_sub(1i64)).wrapping_sub(i)
        } else { i });
        bits = ((bits).wrapping_shl((8i64) as u32) | if (at < ((h.buffer_data).len() as i64)) {
            ((h.buffer_data[(at) as usize]) as u64)
        } else { 0u64 });
    }
    return bits;
}

pub fn unpack_number(t: i64, width: i64, bits: u64) -> f64 {
    if (t == 9i64) {
        return crate::value::bits_f64(bits);
    }
    if (t == 8i64) {
        let mut raw: [u32; 1] = [((bits) as u32)];
        let (mut x, mut ok) = crate::gs_std_binary::read_f32le(bbp_rt::bytes_of(&(raw)[..]), 0i64);
        bbp_rt::goose_assert(ok, 148);
        return ((x) as f64);
    }
    let mut v: i64 = ((bits) as i64);
    let mut sign: bool = (((t == 1i64) || (t == 4i64)) || (t == 6i64));
    let mut modulus: i64 = (1i64).wrapping_shl(((8i64).wrapping_mul(width)) as u32);
    return ((if (sign && (v >= (modulus / 2i64))) {
        (v).wrapping_sub(modulus)
    } else { v }) as f64);
}

#[inline(always)]
pub fn typed(n: &crate::source_vm::Node) -> bool {
    return ((n.kind == 38i8) && (n.function != 0u32));
}

pub fn view_index(h: &mut crate::source_vm::Heap, mut k: crate::value::Value) -> i64 {
    if !(crate::value::is_string(k)) {
        return -1i64;
    }
    let mut i: i64 = crate::source_vm::index(h, k);
    if (i >= 0i64) {
        return i;
    }
    let mut s: crate::source_vm::Str = { let _a0 = ((crate::value::sid(k)) as i64); crate::source_vm::header(&*(h), _a0) };
    if ((s.wide || (s.len == 0u32)) || (s.len > 25u32)) {
        return -1i64;
    }
    let mut c: u8 = crate::source_vm::narrow_run(&*(h), s)[(0i64) as usize];
    if ((((c != 45u8) && (c != 73u8)) && (c != 78u8)) && ((c < 48u8) || (c > 57u8))) {
        return -1i64;
    }
    if crate::source_vm::key_is(h, k, b"-0" as &[u8]) {
        return -2i64;
    }
    let mut n: f64 = crate::source_vm::string_to_number(h, k);
    return if ((h.fault == crate::source_vm::Fault::None) && { let _a1 = { let _a2 = crate::value::number(n); crate::source_vm::to_string(h, _a2) }; crate::source_vm::equal(h, k, _a1) }) {
        -2i64
    } else { -1i64 };
}

#[inline(always)]
pub fn view_count(n: &crate::source_vm::Node) -> i64 {
    return (((n.length) as i64) / view_width(((n.function) as i64)));
}

pub fn view_load(h: &mut crate::source_vm::Heap, mut n: crate::source_vm::Node, i: i64) -> crate::value::Value {
    return { let _a0 = ((n.function) as i64); let _a1 = { let _a2: crate::source_vm::Node = *(&n); let _a3 = (i).wrapping_mul(view_width(((n.function) as i64))); view_at(&*(h), &_a2, _a3) }; binary_read(h, _a0, _a1, true) };
}

pub fn binary_read(h: &mut crate::source_vm::Heap, t: i64, at: i64, little: bool) -> crate::value::Value {
    let mut width: i64 = view_width(t);
    let mut bits: u64 = read_bytes(&*(h), at, width, little);
    if big_view(t) {
        let mut x: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
        let mut v: u64 = bits;
        for i in 0i64..(4i64) {
            { let _pv0 = (((v & 65535u64)) as u16); (x.d).push(_pv0) };
            v = (v).wrapping_shr((16i64) as u32);
        }
        if (t == 10i64) {
            crate::integer::signed(&mut x);
        } else {
            crate::integer::trim(&mut x);
        }
        return crate::bigint::big_write(h, &x);
    }
    return crate::value::number(unpack_number(t, width, bits));
}

#[inline(always)]
pub const fn big_view(t: i64) -> bool {
    return ((t == 11i64) || (t == 10i64));
}

pub fn numeric_view_key(h: &mut crate::source_vm::Heap, mut v: crate::value::Value, mut k: crate::value::Value) -> bool {
    return ((crate::value::is_object(v) && typed({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(h), _a0) })) && (view_index(h, k) != -1i64));
}

pub fn start_view_copy(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    let mut src: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut store: bool = (b == crate::realm::Builtin::TypedSet);
    if (store && (!(is_view(&*(job.heap), receiver)) || !(typed({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) })))) {
        crate::realm::type_error(job, b"Incompatible typed array receiver" as &[u8]);
        return;
    }
    let mut offset: i64 = 0i64;
    if store {
        let mut n: f64 = crate::coerce::to_integer_or_infinity({ let _a1 = crate::realm::arg(args, 1i64); crate::realm::primitive_number(job, b, _a1) });
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if (n < 0.0f64) {
            crate::array_copy::range_error(job, b"Invalid typed array offset" as &[u8]);
            return;
        }
        offset = ((crate::gs_std_std::min__f64(n, crate::array_methods::max_safe_integer())) as i64);
    }
    if (store && !({ let _a2 = ((crate::value::id({ let _a3 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.value)) as i64); crate::source_vm::writable(&*(job), _a2) })) {
        { let _a4 = crate::source_vm::key_named(job.heap, b"buffer" as &[u8]); crate::source_vm::image_write(job, _a4, b"" as &[u8]) };
        return;
    }
    let mut t: i64 = if store {
        (({ let _a5 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.function) as i64)
    } else { binary_kind(b) };
    let mut is_typed: bool = (crate::value::is_object(src) && typed({ let _a6 = ((crate::value::id(src)) as i64); crate::source_vm::node(&*(job.heap), _a6) }));
    if is_typed {
        let mut from: crate::source_vm::Node = { let _a7 = ((crate::value::id(src)) as i64); *(crate::source_vm::node(&*(job.heap), _a7)) };
        let mut length: i64 = view_count(&from);
        if (store && ((offset).wrapping_add(length) > view_count({ let _a8 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a8) }))) {
            crate::array_copy::range_error(job, b"Source is too large" as &[u8]);
            return;
        }
        if (big_view(((from.function) as i64)) != big_view(t)) {
            crate::realm::type_error(job, b"Incompatible typed array elements" as &[u8]);
            return;
        }
        if ((((from.function) as i64) == t) || (store && big_view(t))) {
            let mut out: crate::value::Value = receiver;
            if !(store) {
                let mut buf: crate::value::Value = { let _a9 = ((from.length) as i64); new_buffer(job.heap, _a9) };
                out = { let _a10 = ((from.length) as i64); new_view(job.heap, t, buf, 0i64, _a10) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                if crate::value::is_object(receiver) {
                    { let _a11 = ((crate::value::id(out)) as i64); let _a12 = crate::source_vm::compact_link(receiver); crate::source_vm::set_parent(job.heap, _a11, _a12) };
                }
            }
            { let _a13 = { let _a14: crate::source_vm::Node = *({ let _a15 = ((crate::value::id(out)) as i64); crate::source_vm::node(&*(job.heap), _a15) }); let _a16 = (offset).wrapping_mul(view_width(t)); view_at(&*(job.heap), &_a14, _a16) }; let _a17 = { let _a18: crate::source_vm::Node = *(&from); view_at(&*(job.heap), &_a18, 0i64) }; let _a19 = ((from.length) as i64); copy_bytes(job.heap, _a13, _a17, _a19) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            (job.operands).truncate_checked((base) as usize);
            { let _pv20 = if store {
                crate::value::js_undefined()
            } else { out }; (job.operands).push(_pv20) };
            return;
        }
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    if !(store) {
        { let _pv21 = crate::source_vm::Frame { function: -1i64, pc: 2i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: receiver, argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Binary { which: b, }, }; (job.frames).push(_pv21) };
        { let _a22 = crate::realm::Builtin::ArrayFrom; let _a23 = crate::value::js_undefined(); let _a24: [crate::value::Value; 1] = [src]; crate::array_copy::start_array_static(job, _a22, _a23, &_a24[..], base) };
        return;
    }
    let mut frame: crate::source_vm::Frame = crate::source_vm::Frame { function: -1i64, pc: 5i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: receiver, argument_count: offset, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Binary { which: b, }, };
    if is_typed {
        let mut from: crate::source_vm::Node = { let _a25 = ((crate::value::id(src)) as i64); *(crate::source_vm::node(&*(job.heap), _a25)) };
        let mut dest: crate::source_vm::Node = { let _a26 = ((crate::value::id(receiver)) as i64); *(crate::source_vm::node(&*(job.heap), _a26)) };
        let mut first: i64 = (((dest.start) as i64)).wrapping_add((offset).wrapping_mul(view_width(t)));
        let mut length: i64 = view_count(&from);
        frame.input = src;
        if (((from.value == dest.value) && (first < (((from.start) as i64)).wrapping_add(((from.length) as i64)))) && (((from.start) as i64) < (first).wrapping_add((length).wrapping_mul(view_width(t))))) {
            let mut buf: crate::value::Value = { let _a27 = ((from.length) as i64); new_buffer(job.heap, _a27) };
            frame.input = { let _a28 = ((from.function) as i64); let _a29 = ((from.length) as i64); new_view(job.heap, _a28, buf, 0i64, _a29) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            { let _a30 = (({ let _a31 = ((crate::value::id(buf)) as i64); crate::source_vm::node(&*(job.heap), _a31) }.start) as i64); let _a32 = { let _a33: crate::source_vm::Node = *(&from); view_at(&*(job.heap), &_a33, 0i64) }; let _a34 = ((from.length) as i64); copy_bytes(job.heap, _a30, _a32, _a34) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
        }
        frame.output = crate::value::number(((length) as f64));
        frame.pc = 6i64;
    } else {
        frame.input = crate::realm::to_object(job, src);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
    }
    (job.operands).truncate_checked((base) as usize);
    (job.frames).push(frame);
    if !(is_typed) {
        { let _a35 = frame.input; crate::array_methods::get_named(job, b, _a35, b"length" as &[u8]) };
    }
}

pub fn is_view(h: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return (crate::value::is_object(v) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a0) }.kind == 38i8));
}

pub fn new_buffer(h: &mut crate::source_vm::Heap, length: i64) -> crate::value::Value {
    if ((length < 0i64) || (length > 4294967295i64)) {
        h.fault = crate::source_vm::Fault::RangeError;
        return crate::value::js_undefined();
    }
    if (length > (crate::gs_std_std::min__i64(4294967295i64, h.limits.buffer_bytes)).wrapping_sub(h.buffer_end)) {
        crate::source_vm::memory(h);
        return crate::value::js_undefined();
    }
    let mut v: crate::value::Value = { let _a0 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 37i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: ((length) as u32), start: ((h.buffer_end) as u32), count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(crate::realm::buffer_prototype_row())); crate::source_vm::allocate(h, _a0) };
    if (h.fault == crate::source_vm::Fault::None) {
        h.buffer_end = (h.buffer_end).wrapping_add(length);
        if h.buffer_end > h.buffer_grant {
            h.reclaim = true;
        }
    }
    return v;
}

pub fn new_view(h: &mut crate::source_vm::Heap, t: i64, mut buf: crate::value::Value, offset: i64, size: i64) -> crate::value::Value {
    if (h.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut width: i64 = view_width(t);
    if (((((offset < 0i64) || (size < 0i64)) || (bbp_rt::euclid_mod(offset, width) != 0i64)) || (bbp_rt::euclid_mod(size, width) != 0i64)) || ((size).wrapping_add(offset) > (({ let _a0 = ((crate::value::id(buf)) as i64); crate::source_vm::node(&*(h), _a0) }.length) as i64))) {
        h.fault = crate::source_vm::Fault::RangeError;
        return crate::value::js_undefined();
    }
    return { let _a1 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 38i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: ((t) as u32), length: ((size) as u32), start: ((offset) as u32), count: 0u32, value: buf, namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(crate::realm::view_prototype_row(t))); crate::source_vm::allocate(h, _a1) };
}

pub fn copy_bytes(h: &mut crate::source_vm::Heap, dst: i64, src: i64, len: i64) {
    if !(crate::source_vm::charge(h, len)) {
        return;
    }
    let mut used: i64 = crate::gs_std_std::max__i64(0i64, crate::gs_std_std::min__i64(len, (((h.buffer_data).len() as i64)).wrapping_sub(src)));
    if ((used > 0i64) && ((dst).wrapping_add(used) > ((h.buffer_data).len() as i64))) {
        { let _rn0 = ((dst).wrapping_add(used)) as usize; let _rv1 = 0u8; (h.buffer_data).resize_with_val(_rn0, _rv1) };
    }
    if (dst <= src) {
        for i in 0i64..(used) {
            { let _ix2 = ((dst).wrapping_add(i)) as usize; let _rhs3 = h.buffer_data[((src).wrapping_add(i)) as usize]; h.buffer_data[_ix2] = _rhs3; }
        }
    } else { { for i in 0i64..(used) {
            { let _ix4 = ((((dst).wrapping_add(used)).wrapping_sub(1i64)).wrapping_sub(i)) as usize; let _rhs5 = h.buffer_data[((((src).wrapping_add(used)).wrapping_sub(1i64)).wrapping_sub(i)) as usize]; h.buffer_data[_ix4] = _rhs5; }
        } } }
    for i in 0i64..(crate::gs_std_std::max__i64(0i64, (crate::gs_std_std::min__i64(len, (((h.buffer_data).len() as i64)).wrapping_sub(dst))).wrapping_sub(used))) {
        { let _ix6 = (((dst).wrapping_add(used)).wrapping_add(i)) as usize; let _rhs7 = 0u8; h.buffer_data[_ix6] = _rhs7; }
    }
}

pub fn binary_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    if binary_constructor(b) {
        return crate::realm::type_error(job, b"Constructor requires 'new'" as &[u8]);
    }
    if (b == crate::realm::Builtin::BufferIsView) {
        return crate::value::boolean({ let _a0 = crate::realm::arg(args, 0i64); is_view(&*(job.heap), _a0) });
    }
    if ((b == crate::realm::Builtin::BufferByteLength) || (b == crate::realm::Builtin::BufferSlice)) {
        if !(is_buffer(&*(job.heap), receiver)) {
            return crate::realm::type_error(job, b"Incompatible ArrayBuffer receiver" as &[u8]);
        }
        let mut n: crate::source_vm::Node = { let _a1 = ((crate::value::id(receiver)) as i64); *(crate::source_vm::node(&*(job.heap), _a1)) };
        if (b == crate::realm::Builtin::BufferByteLength) {
            return crate::value::number(((n.length) as f64));
        }
        let (mut first, mut len) = { let _a2 = ((n.length) as i64); binary_span(job, args, _a2) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        let mut out: crate::value::Value = new_buffer(job.heap, len);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            { let _a3 = (({ let _a4 = ((crate::value::id(out)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.start) as i64); let _a5 = (((n.start) as i64)).wrapping_add(first); copy_bytes(job.heap, _a3, _a5, len) };
        }
        return out;
    }
    if !(is_view(&*(job.heap), receiver)) {
        return crate::realm::type_error(job, b"Incompatible view receiver" as &[u8]);
    }
    let mut n: crate::source_vm::Node = { let _a6 = ((crate::value::id(receiver)) as i64); *(crate::source_vm::node(&*(job.heap), _a6)) };
    let mut expects_typed: bool = match b {
        crate::realm::Builtin::TypedLength | crate::realm::Builtin::TypedBuffer | crate::realm::Builtin::TypedByteOffset | crate::realm::Builtin::TypedByteLength | crate::realm::Builtin::TypedSubarray | crate::realm::Builtin::TypedSlice | crate::realm::Builtin::TypedSet => true,
        _ => false,
    };
    if (expects_typed != typed(&n)) {
        return crate::realm::type_error(job, b"Incompatible view receiver" as &[u8]);
    }
    match b {
        crate::realm::Builtin::DataBuffer | crate::realm::Builtin::TypedBuffer => {
            return n.value;
        },
        crate::realm::Builtin::DataByteOffset | crate::realm::Builtin::TypedByteOffset => {
            return crate::value::number(((n.start) as f64));
        },
        crate::realm::Builtin::DataByteLength | crate::realm::Builtin::TypedByteLength => {
            return crate::value::number(((n.length) as f64));
        },
        crate::realm::Builtin::TypedLength => {
            return crate::value::number(((view_count(&n)) as f64));
        },
        crate::realm::Builtin::TypedSlice | crate::realm::Builtin::TypedSubarray => {
            let (mut first, mut len) = { let _a7 = view_count(&n); binary_span(job, args, _a7) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            let mut width: i64 = view_width(((n.function) as i64));
            let mut size: i64 = (len).wrapping_mul(width);
            if (b == crate::realm::Builtin::TypedSubarray) {
                return { let _a8 = ((n.function) as i64); let _a9 = n.value; let _a10 = (((n.start) as i64)).wrapping_add((first).wrapping_mul(width)); new_view(job.heap, _a8, _a9, _a10, size) };
            }
            let mut out: crate::value::Value = new_buffer(job.heap, size);
            if (job.heap.fault == crate::source_vm::Fault::None) {
                { let _a11 = (({ let _a12 = ((crate::value::id(out)) as i64); crate::source_vm::node(&*(job.heap), _a12) }.start) as i64); let _a13 = { let _a14: crate::source_vm::Node = *(&n); let _a15 = (first).wrapping_mul(width); view_at(&*(job.heap), &_a14, _a15) }; copy_bytes(job.heap, _a11, _a13, size) };
            }
            return { let _a16 = ((n.function) as i64); new_view(job.heap, _a16, out, 0i64, size) };
        },
        _ => {
        },
    }
    let mut t: i64 = binary_kind(b);
    if (t < 0i64) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    let mut offset: i64 = { let _a17 = crate::realm::arg(args, 0i64); binary_index(job, _a17) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut store: bool = match b {
        crate::realm::Builtin::DataSetInt8 | crate::realm::Builtin::DataSetUint8 | crate::realm::Builtin::DataSetInt16 | crate::realm::Builtin::DataSetUint16 | crate::realm::Builtin::DataSetInt32 | crate::realm::Builtin::DataSetUint32 | crate::realm::Builtin::DataSetFloat32 | crate::realm::Builtin::DataSetFloat64 | crate::realm::Builtin::DataSetBigInt64 | crate::realm::Builtin::DataSetBigUint64 => true,
        _ => false,
    };
    let mut bits: u64 = if store {
        { let _a18 = crate::realm::arg(args, 1i64); binary_bits(job.heap, t, _a18) }
    } else { 0u64 };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut width: i64 = view_width(t);
    if ((offset).wrapping_add(width) > ((n.length) as i64)) {
        crate::array_copy::range_error(job, b"Offset is outside the bounds of the DataView" as &[u8]);
        return crate::value::js_undefined();
    }
    let mut little: bool = { let _a19 = { let _a20 = if store {
        2i64
    } else { 1i64 }; crate::realm::arg(args, _a20) }; crate::source_vm::truthy(&*(job.heap), _a19) };
    let mut at: i64 = { let _a21: crate::source_vm::Node = *(&n); view_at(&*(job.heap), &_a21, offset) };
    if !(store) {
        return binary_read(job.heap, t, at, little);
    }
    if !({ let _a22 = ((crate::value::id(n.value)) as i64); crate::source_vm::writable(&*(job), _a22) }) {
        { let _a23 = crate::source_vm::key_named(job.heap, b"buffer" as &[u8]); crate::source_vm::image_write(job, _a23, b"" as &[u8]) };
        return crate::value::js_undefined();
    }
    write_bytes(job.heap, at, width, little, bits);
    return crate::value::js_undefined();
}

pub fn binary_constructor(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::ArrayBuffer | crate::realm::Builtin::DataView | crate::realm::Builtin::Int8Array | crate::realm::Builtin::Uint8Array | crate::realm::Builtin::Uint8ClampedArray | crate::realm::Builtin::Int16Array | crate::realm::Builtin::Uint16Array | crate::realm::Builtin::Int32Array | crate::realm::Builtin::Uint32Array | crate::realm::Builtin::Float32Array | crate::realm::Builtin::Float64Array | crate::realm::Builtin::BigInt64Array | crate::realm::Builtin::BigUint64Array => true,
        _ => false,
    };
}

pub fn is_buffer(h: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return (crate::value::is_object(v) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a0) }.kind == 37i8));
}

pub fn binary_span(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value], len: i64) -> (i64, i64) {
    let mut start: i64 = { let _a0 = crate::realm::arg(args, 0i64); binary_bound(job, _a0, len) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return (0i64, 0i64);
    }
    let mut end: i64 = if crate::value::is_undefined(crate::realm::arg(args, 1i64)) {
        len
    } else { { let _a1 = crate::realm::arg(args, 1i64); binary_bound(job, _a1, len) } };
    return (start, crate::gs_std_std::max__i64(0i64, (end).wrapping_sub(start)));
}

pub fn binary_bound(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value, len: i64) -> i64 {
    let mut n: f64 = crate::coerce::to_integer_or_infinity({ let _a0 = crate::realm::Builtin::BufferSlice; crate::realm::primitive_number(job, _a0, v) });
    if (n >= ((len) as f64)) {
        return len;
    }
    if (n <= (((len).wrapping_neg()) as f64)) {
        return 0i64;
    }
    return if (n < 0.0f64) {
        (len).wrapping_add(((n) as i64))
    } else { ((n) as i64) };
}

pub fn binary_index(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> i64 {
    let mut n: f64 = crate::coerce::to_integer_or_infinity({ let _a0 = crate::realm::Builtin::ArrayBuffer; crate::realm::primitive_number(job, _a0, v) });
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return 0i64;
    }
    if ((n < 0.0f64) || (n > 9007199254740991.0f64)) {
        crate::array_copy::range_error(job, b"Invalid buffer index" as &[u8]);
        return 0i64;
    }
    return ((n) as i64);
}

pub fn binary_bits(h: &mut crate::source_vm::Heap, t: i64, mut v: crate::value::Value) -> u64 {
    if big_view(t) {
        let mut x: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
        if crate::value::is_bigint(v) {
            crate::bigint::big_read(&*(h), v, &mut x);
        } else if crate::value::is_bool(v) {
            if crate::value::flag(v) {
                (x.d).push(1u16);
            }
        } else if crate::value::is_string(v) {
            if (!(crate::bigint::big_parse(h, v, &mut x)) && (h.fault == crate::source_vm::Fault::None)) {
                h.fault = crate::source_vm::Fault::SyntaxError;
                return 0u64;
            }
        } else {
            h.fault = crate::source_vm::Fault::TypeError;
            return 0u64;
        }
        let mut bits: u64 = 0u64;
        let mut carry: i64 = 1i64;
        for i in 0i64..(4i64) {
            bits |= (((crate::integer::twos(&x, i, &mut carry)) as u64)).wrapping_shl(((16i64).wrapping_mul(i)) as u32);
        }
        return bits;
    }
    let mut x: f64 = crate::source_vm::numeric(h, v);
    if (t == 9i64) {
        return crate::value::f64_bits(x);
    }
    if (t == 8i64) {
        let mut raw: [f32; 1] = [((x) as f32)];
        let (mut bits, mut ok) = crate::gs_std_binary::read_u32le(bbp_rt::bytes_of(&(raw)[..]), 0i64);
        bbp_rt::goose_assert(ok, 174);
        return ((bits) as u64);
    }
    if (t == 3i64) {
        if !((x > 0.0f64)) {
            return 0u64;
        }
        if (x >= 255.0f64) {
            return 255u64;
        }
        let mut f: f64 = crate::gs_std_math::floor__f64(x);
        let mut n: u64 = ((f) as u64);
        return if (((x - f) > 0.5f64) || (((x - f) == 0.5f64) && ((n & 1u64) == 1u64))) {
            (n).wrapping_add(1u64)
        } else { n };
    }
    return ((crate::source_vm::to_uint32(x)) as u64);
}

pub fn write_bytes(h: &mut crate::source_vm::Heap, position: i64, count: i64, little: bool, bits: u64) {
    let mut end: i64 = (position).wrapping_add(count);
    bbp_rt::goose_assert(((position >= 0i64) && (end <= h.buffer_end)), 124);
    if (end > ((h.buffer_data).len() as i64)) {
        (h.buffer_data).resize_with_val((end) as usize, 0u8);
    }
    let mut value: u64 = bits;
    for i in 0i64..(count) {
        let mut at: i64 = (position).wrapping_add(if little {
            i
        } else { ((count).wrapping_sub(1i64)).wrapping_sub(i) });
        { let _ix0 = (at) as usize; let _rhs1 = (((value & 255u64)) as u8); h.buffer_data[_ix0] = _rhs1; }
        value = (value).wrapping_shr((8i64) as u32);
    }
}

pub fn view_store(h: &mut crate::source_vm::Heap, mut n: crate::source_vm::Node, i: i64, mut value: crate::value::Value) -> bool {
    let mut bits: u64 = { let _a0 = ((n.function) as i64); binary_bits(h, _a0, value) };
    if (h.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if ((i >= 0i64) && (i < view_count(&n))) {
        let mut width: i64 = view_width(((n.function) as i64));
        { let _a1 = { let _a2: crate::source_vm::Node = *(&n); let _a3 = (i).wrapping_mul(width); view_at(&*(h), &_a2, _a3) }; write_bytes(h, _a1, width, true, bits) };
    }
    return true;
}

pub fn construct_binary(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, base: i64, mut proto: crate::value::Value) {
    let arg_base = (base).wrapping_add(1i64);
    let mut a: crate::value::Value = crate::realm::arg(&(job.operands)[arg_base as usize..], 0i64);
    let mut t: i64 = binary_kind(b);
    let mut result: crate::value::Value = crate::value::js_undefined();
    if (b == crate::realm::Builtin::ArrayBuffer) {
        let mut len: i64 = binary_index(job, a);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            result = new_buffer(job.heap, len);
        }
    } else if is_buffer(&*(job.heap), a) {
        let mut width: i64 = view_width(t);
        let mut offset: i64 = { let _a0 = crate::realm::arg(&(job.operands)[arg_base as usize..], 1i64); binary_index(job, _a0) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if (bbp_rt::euclid_mod(offset, width) != 0i64) {
            crate::array_copy::range_error(job, b"Misaligned typed array offset" as &[u8]);
            return;
        }
        let mut remaining: i64 = ((({ let _a1 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.length) as i64)).wrapping_sub(offset);
        let arg2 = crate::realm::arg(&(job.operands)[arg_base as usize..], 2i64);
        let mut size: i64 = if crate::value::is_undefined(arg2) {
            remaining
        } else { (binary_index(job, arg2)).wrapping_mul(width) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if (((remaining < 0i64) || (size > remaining)) || (bbp_rt::euclid_mod(size, width) != 0i64)) {
            crate::array_copy::range_error(job, b"Invalid view length" as &[u8]);
            return;
        }
        result = new_view(job.heap, t, a, offset, size);
    } else if (t == 0i64) {
        crate::realm::type_error(job, b"DataView requires an ArrayBuffer" as &[u8]);
        return;
    } else if crate::value::is_object(a) {
        { let _a3: [crate::value::Value; 1] = [a]; start_view_copy(job, b, proto, &_a3[..], base) };
        return;
    } else {
        let mut bytes: i64 = (binary_index(job, a)).wrapping_mul(view_width(t));
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut buf: crate::value::Value = new_buffer(job.heap, bytes);
        result = new_view(job.heap, t, buf, 0i64, bytes);
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(proto) {
        { let _a4 = ((crate::value::id(result)) as i64); let _a5 = crate::source_vm::compact_link(proto); crate::source_vm::set_parent(job.heap, _a4, _a5) };
    }
    (job.operands).truncate_checked((base) as usize);
    (job.operands).push(result);
}

pub fn binary_step(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (f.pc == 1i64) {
        let mut v: crate::value::Value = (job.operands).pop_checked();
        let mut i: i64 = { let _a0 = f.input; view_index(job.heap, _a0) };
        if ((job.heap.fault == crate::source_vm::Fault::None) && { let _a1 = { let _a2 = ((crate::value::id(f.receiver)) as i64); *(crate::source_vm::node(&*(job.heap), _a2)) }; view_store(job.heap, _a1, i, v) }) {
            { let _a3 = f.output; crate::source_vm::finish_native(job, f, _a3) };
        }
        return;
    }
    if (b == crate::realm::Builtin::TypedSet) {
        view_set_step(job, f);
        return;
    }
    if (f.pc == 2i64) {
        let mut src: crate::value::Value = (job.operands).pop_checked();
        let mut length: u32 = { let _a4 = ((crate::value::id(src)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.length;
        let mut t: i64 = binary_kind(b);
        let mut size: i64 = (((length) as i64)).wrapping_mul(view_width(t));
        let mut buf: crate::value::Value = new_buffer(job.heap, size);
        let mut out: crate::value::Value = new_view(job.heap, t, buf, 0i64, size);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if crate::value::is_object(f.receiver) {
            { let _a5 = ((crate::value::id(out)) as i64); let _a6 = crate::source_vm::compact_link(f.receiver); crate::source_vm::set_parent(job.heap, _a5, _a6) };
        }
        job.frames[(at) as usize].input = src;
        job.frames[(at) as usize].output = out;
        job.frames[(at) as usize].pc = 3i64;
        return;
    }
    if (f.index >= (({ let _a7 = ((crate::value::id(f.input)) as i64); crate::source_vm::node(&*(job.heap), _a7) }.length) as i64)) {
        { let _a8 = f.output; crate::source_vm::finish_native(job, f, _a8) };
        return;
    }
    let mut v: crate::value::Value = crate::value::js_undefined();
    if (f.pc == 4i64) {
        v = (job.operands).pop_checked();
    } else {
        let (mut x, mut ok) = { let _a9 = f.input; let _a10 = f.index; crate::source_vm::own_element(job.heap, _a9, _a10) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if ok {
            v = x;
        }
        if crate::source_vm::convertible(&*(job.heap), v) {
            job.frames[(at) as usize].pc = 4i64;
            (job.operands).push(v);
            { let _a11 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a11, false, 1i64, 1i64) };
            return;
        }
    }
    if !({ let _a12 = { let _a13 = ((crate::value::id(f.output)) as i64); *(crate::source_vm::node(&*(job.heap), _a13)) }; let _a14 = f.index; view_store(job.heap, _a12, _a14, v) }) {
        return;
    }
    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
    job.frames[(at) as usize].pc = 3i64;
}

pub fn view_set_step(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (f.pc == 5i64) {
        let (mut length, mut ready) = { let _a0 = crate::realm::Builtin::TypedSet; crate::array_methods::length_value(job, _a0) };
        if !(ready) {
            return;
        }
        if ((f.argument_count).wrapping_add(((length) as i64)) > view_count({ let _a1 = ((crate::value::id(f.receiver)) as i64); crate::source_vm::node(&*(job.heap), _a1) })) {
            crate::array_copy::range_error(job, b"Source is too large" as &[u8]);
            return;
        }
        { let _ix2 = (at) as usize; let _rhs3 = crate::value::number(length); job.frames[_ix2].output = _rhs3; }
        job.frames[(at) as usize].pc = 6i64;
        return;
    }
    if (((f.index) as f64) >= crate::value::num(f.output)) {
        { let _a4 = crate::value::js_undefined(); crate::source_vm::finish_native(job, f, _a4) };
        return;
    }
    let mut v: crate::value::Value = crate::value::js_undefined();
    if (f.pc == 7i64) {
        v = (job.operands).pop_checked();
    } else if typed({ let _a5 = ((crate::value::id(f.input)) as i64); crate::source_vm::node(&*(job.heap), _a5) }) {
        v = { let _a6 = { let _a7 = ((crate::value::id(f.input)) as i64); *(crate::source_vm::node(&*(job.heap), _a7)) }; let _a8 = f.index; view_load(job.heap, _a6, _a8) };
    } else {
        let mut found: bool = false;
        if (({ let _a9 = ((crate::value::id(f.input)) as i64); crate::source_vm::node(&*(job.heap), _a9) }.kind == 1i8) && !(crate::source_vm::initialized({ let _a10 = ((crate::value::id(f.input)) as i64); crate::source_vm::node(&*(job.heap), _a10) }))) {
            { let (_ma11_0, _ma11_1) = { let _a12 = f.input; let _a13 = f.index; crate::source_vm::own_element(job.heap, _a12, _a13) }; v = _ma11_0; found = _ma11_1; }
        }
        if !(found) {
            let mut key: crate::value::Value = { let _a14 = f.index; crate::source_vm::index_key(job.heap, _a14) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            job.frames[(at) as usize].pc = 7i64;
            { let _a15 = crate::realm::Builtin::TypedSet; let _a16 = f.input; crate::regexp_object::get_key(job, _a15, _a16, key) };
            return;
        }
    }
    if crate::source_vm::convertible(&*(job.heap), v) {
        job.frames[(at) as usize].pc = 7i64;
        if crate::array_methods::push_operand(job, v) {
            { let _a17 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a17, false, 1i64, 1i64) };
        }
        return;
    }
    if !({ let _a18 = { let _a19 = ((crate::value::id(f.receiver)) as i64); *(crate::source_vm::node(&*(job.heap), _a19)) }; let _a20 = (f.argument_count).wrapping_add(f.index); view_store(job.heap, _a18, _a20, v) }) {
        return;
    }
    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
    job.frames[(at) as usize].pc = 6i64;
}

pub fn start_view_write(job: &mut crate::source_vm::Job<'_>, mut object: crate::value::Value, mut key: crate::value::Value, mut value: crate::value::Value, mut result: crate::value::Value) {
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 1i64, local_base: ((job.locals).len() as i64), operand_base: ((job.operands).len() as i64), callee: crate::value::js_undefined(), receiver: object, argument_count: 0i64, input: key, output: result, index: 0i64, native: crate::source_vm::Native::Binary { which: crate::realm::Builtin::TypedSet, }, }; (job.frames).push(_pv0) };
    (job.operands).push(value);
    { let _a1 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a1, false, 1i64, 1i64) };
}

