import std;
import math;
import binary;
import .source_vm;
import .realm;
import .array_copy;
import .array_methods;
import .regexp_object;
import .array_callbacks;
import .bigint;
import .coerce;
import .math_object;
import .integer;

namespace source;

// A fixed-length buffer owns a byte range. Every view names its buffer
// and has an independent, relative byte offset. References survive GC and
// snapshot relocation without pointers into a growable allocation.
let element_type::Data = 0;
let element_type::Int8 = 1;
let element_type::Uint8 = 2;
let element_type::Uint8Clamped = 3;
let element_type::Int16 = 4;
let element_type::Uint16 = 5;
let element_type::Int32 = 6;
let element_type::Uint32 = 7;
let element_type::Float32 = 8;
let element_type::Float64 = 9;
let element_type::BigInt64 = 10;
let element_type::BigUint64 = 11;
let element_type::Count = 12;

fn view_width(t: i64) -> i64 {
    return match t {
        element_type::Data, element_type::Int8, element_type::Uint8, element_type::Uint8Clamped => 1,
        element_type::Int16, element_type::Uint16 => 2,
        element_type::Int32, element_type::Uint32, element_type::Float32 => 4,
        element_type::Float64, element_type::BigInt64, element_type::BigUint64 => 8,
        _ => 0,
    };
}
inline fn big_view(t: i64) -> bool { return t == element_type::BigUint64 || t == element_type::BigInt64; }
inline fn typed(n: const Node&) -> bool { return n.kind == node_kind::BinaryView && n.function != element_type::Data; }
inline fn view_count(n: const Node&) -> i64 { return n.length / view_width(n.function); }
fn binary_constructor(b: Builtin) -> bool { return match b { ArrayBuffer, DataView, Int8Array, Uint8Array, Uint8ClampedArray, Int16Array, Uint16Array, Int32Array, Uint32Array, Float32Array, Float64Array, BigInt64Array, BigUint64Array => true, _ => false }; }
fn binary_accessor(b: Builtin) -> bool { return match b { BufferByteLength, DataBuffer, DataByteLength, DataByteOffset, TypedBuffer, TypedByteLength, TypedByteOffset, TypedLength => true, _ => false }; }
fn binary_kind(b: Builtin) -> i64 {
    return match b {
        DataView => element_type::Data,
        Int8Array, DataGetInt8, DataSetInt8 => element_type::Int8,
        Uint8Array, DataGetUint8, DataSetUint8 => element_type::Uint8,
        Uint8ClampedArray => element_type::Uint8Clamped,
        Int16Array, DataGetInt16, DataSetInt16 => element_type::Int16,
        Uint16Array, DataGetUint16, DataSetUint16 => element_type::Uint16,
        Int32Array, DataGetInt32, DataSetInt32 => element_type::Int32,
        Uint32Array, DataGetUint32, DataSetUint32 => element_type::Uint32,
        Float32Array, DataGetFloat32, DataSetFloat32 => element_type::Float32,
        Float64Array, DataGetFloat64, DataSetFloat64 => element_type::Float64,
        BigInt64Array, DataGetBigInt64, DataSetBigInt64 => element_type::BigInt64,
        BigUint64Array, DataGetBigUint64, DataSetBigUint64 => element_type::BigUint64,
        _ => -1,
    };
}
fn link_buffers(h: Heap&) -> bool {
    if !link_constructor(h, buffer_row(), buffer_prototype_row()) ||
       !add_own(h, buffer_prototype_row(), symbol_value(well_known::ToStringTag), key_named(h, "ArrayBuffer"), attr_configurable()) { return false; }
    for t in element_type::Count {
        let row = buffer_row() + 1 + t;
        let info .= BUILTINS[node(h, row).function];
        assert(binary_kind(info.which) == t);
        let proto = view_prototype_row(t);
        if !link_constructor(h, row, proto) || !add_own(h, proto, symbol_value(well_known::ToStringTag), key_named(h, info.name), attr_configurable()) { return false; }
        if t != element_type::Data {
            for o in [row, proto] { if !realm_value(h, o, "BYTES_PER_ELEMENT", number(view_width(t)), 0) { return false; } }
        }
    }
    // Generic array algorithms already operate through the receiver's
    // indexed properties and length. Reuse their resumable calls.
    for b in [Builtin.ArrayPrototypeValues, Builtin.ArrayPrototypeKeys, Builtin.ArrayPrototypeEntries,
              Builtin.ArrayPrototypeJoin, Builtin.ArrayPrototypeToString, Builtin.ArrayPrototypeForEach,
              Builtin.ArrayPrototypeSome, Builtin.ArrayPrototypeEvery, Builtin.ArrayPrototypeAt,
              Builtin.ArrayPrototypeIndexOf, Builtin.ArrayPrototypeLastIndexOf, Builtin.ArrayPrototypeIncludes,
              Builtin.ArrayPrototypeReduce, Builtin.ArrayPrototypeReduceRight, Builtin.ArrayPrototypeFill,
              Builtin.ArrayPrototypeReverse, Builtin.ArrayPrototypeCopyWithin,
              Builtin.ArrayPrototypeFind, Builtin.ArrayPrototypeFindIndex, Builtin.ArrayPrototypeFindLast, Builtin.ArrayPrototypeFindLastIndex] {
        let f = object(realm_function_row(b));
        if !realm_value(h, typed_prototype_row(), BUILTINS[code(b)].name, f, attr_writable() | attr_configurable()) { return false; }
        if b == Builtin.ArrayPrototypeValues && !add_own(h, typed_prototype_row(), symbol_value(well_known::Iterator), f, attr_writable() | attr_configurable()) { return false; }
    }
    return true;
}

// Unwritten suffixes are implicitly zero. Charge the full logical size
// even if no element is ever written (e.g. a macro reads byteLength).
fn new_buffer(h: Heap&, length: i64) -> Value {
    if length < 0 || length > 4294967295 { h.fault = Fault.RangeError; return js_undefined(); }
    if length > min(4294967295, h.limits.buffer_bytes) - h.buffer_end { memory(h); return js_undefined(); }
    let v = allocate(h, Node { kind: node_kind::ArrayBuffer, parent_link: object_link(buffer_prototype_row()), length: length as u32, start: h.buffer_end as u32 });
    if h.fault == Fault.None { h.buffer_end += length; }
    return v;
}
fn new_view(h: Heap&, t: i64, buf: Value, offset: i64, size: i64) -> Value {
    if h.fault != Fault.None { return js_undefined(); }
    let width = view_width(t);
    if offset < 0 || size < 0 || offset % width != 0 || size % width != 0 || size + offset > node(h, buf.id()).length {
        h.fault = Fault.RangeError; return js_undefined();
    }
    return allocate(h, Node { kind: node_kind::BinaryView, parent_link: object_link(view_prototype_row(t)), function: t as u32, length: size as u32, start: offset as u32, value: buf });
}
fn view_at(h: const Heap&, n: const Node&, offset: i64) -> i64 {
    return (node(h, n.value.id()).start as i64) + n.start + offset;
}
fn read_bytes(h: const Heap&, position: i64, count: i64, little: bool) -> u64 {
    var bits: u64 = 0;
    for i in count {
        let at = position + (if little { count - 1 - i } else { i });
        bits = (bits << 8) | (if at < h.buffer_data.len { h.buffer_data[at] as u64 } else { 0 });
    }
    return bits;
}
fn write_bytes(h: Heap&, position: i64, count: i64, little: bool, bits: u64) {
    let end = position + count;
    assert(position >= 0 && end <= h.buffer_end);
    if end > h.buffer_data.len { h.buffer_data.resize(end, 0); }
    var value = bits;
    for i in count {
        let at = position + (if little { i } else { count - 1 - i });
        h.buffer_data[at] = (value & 255) as u8; value >>= 8;
    }
}
fn binary_read(h: Heap&, t: i64, at: i64, little: bool) -> Value {
    let width = view_width(t);
    let bits = read_bytes(h, at, width, little);
    if big_view(t) {
        var x = integer::Int {}; var v = bits;
        for i in 4 { x.d.push((v & 65535) as u16); v >>= 16; }
        if t == element_type::BigInt64 { integer::signed(x); } else { integer::trim(x); }
        return big_write(h, x);
    }
    return number(unpack_number(t, width, bits));
}
// Both the interpreter and traces read the view's bytes through this
// conversion. A BigInt load allocates and must stay in the interpreter.
fn unpack_number(t: i64, width: i64, bits: u64) -> f64 {
    if t == element_type::Float64 { return bits_f64(bits); }
    if t == element_type::Float32 {
        let raw: u32[1] = [bits as u32]; let x, ok = binary::read_f32le(bytes_of(raw), 0); assert(ok); return x;
    }
    let v = bits as i64;
    let sign = t == element_type::Int8 || t == element_type::Int16 || t == element_type::Int32;
    let modulus: i64 = 1 << (8 * width);
    return (if sign && v >= modulus / 2 { v - modulus } else { v }) as f64;
}
fn view_number(h: const Heap&, n: const Node&, i: i64) -> f64 {
    let width = view_width(n.function);
    let at = view_at(h, n, i * width);
    return unpack_number(n.function, width, read_bytes(h, at, width, true));
}
fn binary_bits(h: Heap&, t: i64, v: Value) -> u64 {
    if big_view(t) {
        var x = integer::Int {};
        if v.is_bigint() { big_read(h, v, x); }
        else if v.is_bool() { if v.flag() { x.d.push(1); } }
        else if v.is_string() { if !big_parse(h, v, x) && h.fault == Fault.None { h.fault = Fault.SyntaxError; return 0; } }
        else { h.fault = Fault.TypeError; return 0; }
        var bits: u64 = 0; var carry: i64 = 1;
        for i in 4 { bits |= (integer::twos(x, i, carry) as u64) << (16 * i); }
        return bits;
    }
    let x = numeric(h, v);
    if t == element_type::Float64 { return f64_bits(x); }
    if t == element_type::Float32 {
        let raw: f32[1] = [x as f32]; let bits, ok = binary::read_u32le(bytes_of(raw), 0); assert(ok); return bits;
    }
    if t == element_type::Uint8Clamped {
        if !(x > 0) { return 0; } if x >= 255 { return 255; }
        let f = floor(x); let n = f as u64;
        return if x - f > 0.5 || x - f == 0.5 && (n & 1) == 1 { n + 1 } else { n };
    }
    return to_uint32(x) as u64;
}
fn view_load(h: Heap&, n: Node, i: i64) -> Value {
    return binary_read(h, n.function, view_at(h, n, i * view_width(n.function)), true);
}
fn view_store(h: Heap&, n: Node, i: i64, value: Value) -> bool {
    // Even an out-of-bounds store does ToNumber or ToBigInt first.
    let bits = binary_bits(h, n.function, value);
    if h.fault != Fault.None { return false; }
    if i >= 0 && i < view_count(n) {
        let width = view_width(n.function);
        write_bytes(h, view_at(h, n, i * width), width, true, bits);
    }
    return true;
}

// CanonicalNumericIndexString. A negative or non-integral canonical
// number is still an integer-indexed exotic key and stops lookup. Other
// strings (including "01" and "1.0") behave like ordinary properties.
let view_key::Ordinary = -1;
let view_key::Invalid = -2;
fn view_index(h: Heap&, k: Value) -> i64 {
    if !k.is_string() { return view_key::Ordinary; }
    let i = index(h, k); if i >= 0 { return i; }
    let s = header(h, k.sid()); if s.wide || s.len == 0 || s.len > 25 { return view_key::Ordinary; }
    let c = narrow_run(h, s)[0];
    if c != 45 && c != 73 && c != 78 && (c < 48 || c > 57) { return view_key::Ordinary; }
    if key_is(h, k, "-0") { return view_key::Invalid; }
    let n = string_to_number(h, k);
    return if h.fault == Fault.None && equal(h, k, to_string(h, number(n))) { view_key::Invalid } else { view_key::Ordinary };
}
fn numeric_view_key(h: Heap&, v: Value, k: Value) -> bool {
    return v.is_object() && typed(node(h, v.id())) && view_index(h, k) != view_key::Ordinary;
}
fn binary_index(job: Job&, v: Value) -> i64 {
    let n = to_integer_or_infinity(primitive_number(job, Builtin.ArrayBuffer, v));
    if job.heap.fault != Fault.None { return 0; }
    if n < 0 || n > 9007199254740991.0 { range_error(job, "Invalid buffer index"); return 0; }
    return n as i64;
}
fn binary_bound(job: Job&, v: Value, len: i64) -> i64 {
    let n = to_integer_or_infinity(primitive_number(job, Builtin.BufferSlice, v));
    if n >= len { return len; } if n <= -len { return 0; }
    return if n < 0 { len + (n as i64) } else { n as i64 };
}
fn binary_span(job: Job&, args: const Value[:], len: i64) -> i64, i64 {
    let start = binary_bound(job, arg(args, 0), len);
    if job.heap.fault != Fault.None { return 0, 0; }
    let end = if arg(args, 1).is_undefined() { len } else { binary_bound(job, arg(args, 1), len) };
    return start, max(0, end - start);
}
fn is_buffer(h: const Heap&, v: Value) -> bool { return v.is_object() && node(h, v.id()).kind == node_kind::ArrayBuffer; }
fn is_view(h: const Heap&, v: Value) -> bool { return v.is_object() && node(h, v.id()).kind == node_kind::BinaryView; }
fn construct_binary(job: Job&, b: Builtin, base: i64, proto: Value) {
    let h .= job.heap;
    let args = job.operands[(base + 1)..]; let a = arg(args, 0); let t = binary_kind(b);
    var result = js_undefined();
    if b == Builtin.ArrayBuffer {
        let len = binary_index(job, a);
        if h.fault == Fault.None { result = new_buffer(h, len); }
    } else if is_buffer(h, a) {
        let width = view_width(t); let offset = binary_index(job, arg(args, 1)); if h.fault != Fault.None { return; }
        if offset % width != 0 { range_error(job, "Misaligned typed array offset"); return; }
        let remaining = node(h, a.id()).length - offset;
        let size = if arg(args, 2).is_undefined() { remaining } else { binary_index(job, arg(args, 2)) * width };
        if h.fault != Fault.None { return; }
        if remaining < 0 || size > remaining || size % width != 0 { range_error(job, "Invalid view length"); return; }
        result = new_view(h, t, a, offset, size);
    } else if t == element_type::Data { type_error(job, "DataView requires an ArrayBuffer"); return; }
    else if a.is_object() {
        start_view_copy(job, b, proto, [a], base);
        return;
    } else {
        let bytes = binary_index(job, a) * view_width(t);
        if h.fault != Fault.None { return; }
        let buf = new_buffer(h, bytes);
        result = new_view(h, t, buf, 0, bytes);
    }
    if h.fault != Fault.None { return; }
    if proto.is_object() { node_mut(h, result.id()).parent_link = compact_link(proto); }
    job.operands.resize(base); job.operands.push(result);
}
fn copy_bytes(h: Heap&, dst: i64, src: i64, len: i64) {
    if !charge(h, len) { return; }
    let used = max(0, min(len, h.buffer_data.len - src));
    if used > 0 && dst + used > h.buffer_data.len { h.buffer_data.resize(dst + used, 0); }
    if dst <= src { for i in used { h.buffer_data[dst + i] = h.buffer_data[src + i]; } }
    else { for i in used { h.buffer_data[dst + used - 1 - i] = h.buffer_data[src + used - 1 - i]; } }
    for i in max(0, min(len, h.buffer_data.len - dst) - used) { h.buffer_data[dst + used + i] = 0; }
}
fn binary_builtin(job: Job&, b: Builtin, receiver: Value, args: const Value[:]) -> Value {
    let h .= job.heap;
    if binary_constructor(b) { return type_error(job, "Constructor requires 'new'"); }
    if b == Builtin.BufferIsView { return boolean(is_view(h, arg(args, 0))); }
    if b == Builtin.BufferByteLength || b == Builtin.BufferSlice {
        if !is_buffer(h, receiver) { return type_error(job, "Incompatible ArrayBuffer receiver"); }
        let n = node(h, receiver.id());
        if b == Builtin.BufferByteLength { return number(n.length); }
        let first, len = binary_span(job, args, n.length); if h.fault != Fault.None { return js_undefined(); }
        let out = new_buffer(h, len);
        if h.fault == Fault.None { copy_bytes(h, node(h, out.id()).start, n.start + first, len); }
        return out;
    }
    if !is_view(h, receiver) { return type_error(job, "Incompatible view receiver"); }
    let n = node(h, receiver.id());
    let expects_typed = match b { TypedLength, TypedBuffer, TypedByteOffset, TypedByteLength, TypedSubarray, TypedSlice, TypedSet => true, _ => false };
    if expects_typed != typed(n) { return type_error(job, "Incompatible view receiver"); }
    match b {
        DataBuffer, TypedBuffer => { return n.value; },
        DataByteOffset, TypedByteOffset => { return number(n.start); },
        DataByteLength, TypedByteLength => { return number(n.length); },
        TypedLength => { return number(view_count(n)); },
        TypedSlice, TypedSubarray => {
            let first, len = binary_span(job, args, view_count(n)); if h.fault != Fault.None { return js_undefined(); }
            let width = view_width(n.function); let size = len * width;
            if b == Builtin.TypedSubarray { return new_view(h, n.function, n.value, n.start + first * width, size); }
            let out = new_buffer(h, size);
            if h.fault == Fault.None { copy_bytes(h, node(h, out.id()).start, view_at(h, n, first * width), size); }
            return new_view(h, n.function, out, 0, size);
        },
        _ => {},
    }
    let t = binary_kind(b);
    if t < 0 { h.fault = Fault.InvalidState; return js_undefined(); }
    let offset = binary_index(job, arg(args, 0)); if h.fault != Fault.None { return js_undefined(); }
    let store = match b { DataSetInt8, DataSetUint8, DataSetInt16, DataSetUint16, DataSetInt32, DataSetUint32, DataSetFloat32, DataSetFloat64, DataSetBigInt64, DataSetBigUint64 => true, _ => false };
    let bits: u64 = if store { binary_bits(h, t, arg(args, 1)) } else { 0 };
    if h.fault != Fault.None { return js_undefined(); }
    let width = view_width(t);
    if offset + width > n.length { range_error(job, "Offset is outside the bounds of the DataView"); return js_undefined(); }
    let little = truthy(h, arg(args, if store { 2 } else { 1 }));
    let at = view_at(h, n, offset);
    if !store { return binary_read(h, t, at, little); }
    if !writable(job, n.value.id()) { image_write(job, key_named(h, "buffer")); return js_undefined(); }
    write_bytes(h, at, width, little, bits); return js_undefined();
}

// Convert a single assigned object in a frame. Assignment evaluates to the
// original right hand side, even when valueOf supplies an unrelated number.
let view_pc::Write = 1;
let view_pc::Copy = 2;
let view_pc::Element = 3;
let view_pc::Converted = 4;
let view_pc::SetLength = 5;
let view_pc::SetElement = 6;
let view_pc::SetValue = 7;
fn start_view_write(job: Job&, object: Value, key: Value, value: Value, result: Value) {
    if job.frames.len >= job.heap.limits.frames { job.heap.fault = Fault.StackLimit; return; }
    job.frames.push(Frame { function: -1, pc: view_pc::Write, local_base: job.locals.len, operand_base: job.operands.len,
           callee: js_undefined(), receiver: object, input: key, output: result, native: Native.Binary { which: Builtin.TypedSet } });
    job.operands.push(value); start_convert(job, Hint.Number, false, 1, 1);
}
// For constructors Array.from supplies iterators and array-like reads, including
// getters, abrupt completions, and iterator closure. Typed array copies
// additionally preserve the raw NaN payload for equal element types.
fn start_view_copy(job: Job&, b: Builtin, receiver: Value, args: const Value[:], base: i64) {
    let h .= job.heap;
    let src = arg(args, 0);
    let store = b == Builtin.TypedSet;
    if store && (!is_view(h, receiver) || !typed(node(h, receiver.id()))) { type_error(job, "Incompatible typed array receiver"); return; }
    var offset: i64 = 0;
    if store {
        let n = to_integer_or_infinity(primitive_number(job, b, arg(args, 1)));
        if h.fault != Fault.None { return; }
        if n < 0 { range_error(job, "Invalid typed array offset"); return; }
        // Even +Infinity must wait for LengthOfArrayLike. Every view is
        // shorter than the sentinel, so no oversized offset can fit.
        offset = min(n, max_safe_integer()) as i64;
    }
    if store && !writable(job, node(h, receiver.id()).value.id()) { image_write(job, key_named(h, "buffer")); return; }
    let t = if store { node(h, receiver.id()).function as i64 } else { binary_kind(b) };
    let is_typed = src.is_object() && typed(node(h, src.id()));
    if is_typed {
        let from = node(h, src.id()); let length = view_count(from);
        if store && offset + length > view_count(node(h, receiver.id())) { range_error(job, "Source is too large"); return; }
        if big_view(from.function) != big_view(t) { type_error(job, "Incompatible typed array elements"); return; }
        if from.function == t || store && big_view(t) {
            var out = receiver;
            if !store {
                let buf = new_buffer(h, from.length);
                out = new_view(h, t, buf, 0, from.length); if h.fault != Fault.None { return; }
                if receiver.is_object() { node_mut(h, out.id()).parent_link = compact_link(receiver); }
            }
            copy_bytes(h, view_at(h, node(h, out.id()), offset * view_width(t)), view_at(h, from, 0), from.length);
            if h.fault != Fault.None { return; }
            job.operands.resize(base); job.operands.push(if store { js_undefined() } else { out }); return;
        }
    }
    if job.frames.len >= h.limits.frames { h.fault = Fault.StackLimit; return; }
    if !store {
        job.frames.push(Frame { function: -1, pc: view_pc::Copy, local_base: job.locals.len, operand_base: base,
             callee: js_undefined(), receiver: receiver, native: Native.Binary { which: b } });
        start_array_static(job, Builtin.ArrayFrom, js_undefined(), [src], base);
        return;
    }
    // set never asks for an iterator. Keep the source, destination and
    // captured length in the frame so a getter or conversion can suspend.
    var frame = Frame { function: -1, pc: view_pc::SetLength, local_base: job.locals.len, operand_base: base,
         callee: js_undefined(), receiver: receiver, argument_count: offset, native: Native.Binary { which: b } };
    if is_typed {
        let from = node(h, src.id()); let dest = node(h, receiver.id());
        let first = dest.start + offset * view_width(t);
        let length = view_count(from);
        frame.input = src;
        // Different element widths can overwrite unread bytes in either direction.
        if from.value == dest.value && first < (from.start as i64) + from.length && from.start < first + length * view_width(t) {
            let buf = new_buffer(h, from.length);
            frame.input = new_view(h, from.function, buf, 0, from.length);
            if h.fault != Fault.None { return; }
            copy_bytes(h, node(h, buf.id()).start, view_at(h, from, 0), from.length);
            if h.fault != Fault.None { return; }
        }
        frame.output = number(length); frame.pc = view_pc::SetElement;
    } else {
        frame.input = to_object(job, src);
        if h.fault != Fault.None { return; }
    }
    job.operands.resize(base); job.frames.push(frame);
    if !is_typed { get_named(job, b, frame.input, "length"); }
}
// SetTypedArrayFromArrayLike captures length once. Each step does at most
// one Get, conversion and write, so later reads observe all earlier stores.
fn view_set_step(job: Job&, f: Frame) {
    let h .= job.heap; let at = job.frames.len - 1;
    if f.pc == view_pc::SetLength {
        let length, ready = length_value(job, Builtin.TypedSet);
        if !ready { return; }
        if f.argument_count + (length as i64) > view_count(node(h, f.receiver.id())) { range_error(job, "Source is too large"); return; }
        job.frames[at].output = number(length); job.frames[at].pc = view_pc::SetElement;
        return;
    }
    if f.index >= f.output.num() { finish_native(job, f, js_undefined()); return; }
    var v = js_undefined();
    if f.pc == view_pc::SetValue { v = job.operands.pop(); }
    else if typed(node(h, f.input.id())) { v = view_load(h, node(h, f.input.id()), f.index); }
    else {
        var found = false;
        if node(h, f.input.id()).kind == node_kind::Array && !node(h, f.input.id()).initialized() {
            v, found = own_element(h, f.input, f.index);
        }
        if !found {
            let key = index_key(h, f.index); if h.fault != Fault.None { return; }
            job.frames[at].pc = view_pc::SetValue;
            get_key(job, Builtin.TypedSet, f.input, key); return;
        }
    }
    if convertible(h, v) {
        job.frames[at].pc = view_pc::SetValue;
        if push_operand(job, v) { start_convert(job, Hint.Number, false, 1, 1); }
        return;
    }
    if !view_store(h, node(h, f.receiver.id()), f.argument_count + f.index, v) { return; }
    job.frames[at].index += 1; job.frames[at].pc = view_pc::SetElement;
}
fn binary_step(job: Job&, f: Frame, b: Builtin) {
    let h .= job.heap; let at = job.frames.len - 1;
    if f.pc == view_pc::Write {
        let v = job.operands.pop(); let i = view_index(h, f.input);
        if h.fault == Fault.None && view_store(h, node(h, f.receiver.id()), i, v) { finish_native(job, f, f.output); }
        return;
    }
    if b == Builtin.TypedSet { view_set_step(job, f); return; }
    if f.pc == view_pc::Copy {
        let src = job.operands.pop(); let length = node(h, src.id()).length;
        let t = binary_kind(b); let size = length * view_width(t);
        let buf = new_buffer(h, size); let out = new_view(h, t, buf, 0, size); if h.fault != Fault.None { return; }
        if f.receiver.is_object() { node_mut(h, out.id()).parent_link = compact_link(f.receiver); }
        job.frames[at].input = src; job.frames[at].output = out; job.frames[at].pc = view_pc::Element;
        return;
    }
    if f.index >= node(h, f.input.id()).length { finish_native(job, f, f.output); return; }
    var v = js_undefined();
    if f.pc == view_pc::Converted { v = job.operands.pop(); }
    else {
        let x, ok = own_element(h, f.input, f.index); if h.fault != Fault.None { return; }
        if ok { v = x; }
        if convertible(h, v) { job.frames[at].pc = view_pc::Converted; job.operands.push(v); start_convert(job, Hint.Number, false, 1, 1); return; }
    }
    if !view_store(h, node(h, f.output.id()), f.index, v) { return; }
    job.frames[at].index += 1; job.frames[at].pc = view_pc::Element;
}
