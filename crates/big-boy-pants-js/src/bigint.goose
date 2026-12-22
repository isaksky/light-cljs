import std;
import math;
import .integer;
import .source_vm;
import .realm;
import .export_schema;

namespace source;

// A BigInt owns the same immutable unit run as a GSP integer constant.
// Its header lives with the strings so reclamation, worker snapshots and
// nested eval can relocate the run without another allocation domain. It
// is never exposed as a string or interned as a property key.
inline fn big_id(v: Value) -> u32 { return match v { BigInt b => b.b, _ => no_row() }; }
inline fn big_raw(v: Value) -> Value { return Value.String { s: big_id(v) }; }
inline fn text_id(v: Value) -> u32 { return if v.is_bigint() { big_id(v) } else { v.sid() }; }
fn shift_text(v: Value, offset: i64) -> Value {
    return match v {
        String x => Value.String { s: (x.s + offset) as u32 },
        BigInt x => Value.BigInt { b: (x.b + offset) as u32 },
        _ => v,
    };
}
fn install_constant(heap: Heap&, code: const Code&, v: Value) -> Value {
    if !v.is_string() && !v.is_bigint() { return v; }
    let s = code.strings[text_id(v)];
    let raw = string(heap, code.units[s.start..(s.start + s.len)]);
    return if v.is_bigint() && raw.is_string() { Value.BigInt { b: raw.sid() } } else { raw };
}
fn big_read(heap: const Heap&, v: Value, out: integer::Int&) {
    let raw = big_raw(v);
    let size = str_len(heap, raw);
    out.negative = unit(heap, raw, 0) != 0;
    for i in 1..size { out.d.push(unit(heap, raw, i)); }
}
fn big_write(heap: Heap&, value: const integer::Int&) -> Value {
    if heap.fault != Fault.None { return Value.Undefined; }
    var units: u16[>..] = [];
    units.push(if value.negative { 1 } else { 0 }); units.append(value.d);
    let raw = string(heap, units);
    return if raw.is_string() { Value.BigInt { b: raw.sid() } } else { Value.Undefined };
}
fn big_format(heap: const Heap&, v: Value, radix: i64, out: u8[>..]&) {
    var x = integer::Int {}; big_read(heap, v, x); integer::format_digits(x, radix, out);
}
fn big_number(heap: const Heap&, v: Value) -> f64 {
    var x = integer::Int {}; big_read(heap, v, x); return integer::to_number(x);
}
fn big_error(job: Job&, fault: Fault, message: const u8[:]) -> Value {
    if job.heap.fault == Fault.None {
        job.detail.clear(); for c in message { job.detail.push(c); }
        job.heap.fault = fault;
    }
    return Value.Undefined;
}
fn too_large(job: Job&) -> Value { return big_error(job, Fault.RangeError, "Maximum BigInt size exceeded"); }

// StringToBigInt, unlike source literals, accepts surrounding whitespace,
// an empty string and a sign on decimal inputs. A failed conversion used
// in a comparison is unordered instead of a SyntaxError.
fn big_parse(h: Heap&, text: Value, out: integer::Int&) -> bool {
    var first: i64 = 0; var end = str_len(h, text);
    if !charge(h, end) { return false; }
    while first < end && str_white_space(unit(h, text, first)) { first += 1; }
    while first < end && str_white_space(unit(h, text, end - 1)) { end -= 1; }
    if first == end { return true; }
    let initial = unit(h, text, first);
    var base: i64 = 10;
    if initial == '+' || initial == '-' { first += 1; }
    else if initial == '0' && end - first >= 2 {
        base = match unit(h, text, first + 1) { 'x', 'X' => 16, 'o', 'O' => 8, 'b', 'B' => 2, _ => 10 };
        if base != 10 { first += 2; }
    }
    if first == end { return false; }
    var digit: i64 = 0; var scale: i64 = 1;
    for i in first..end {
        let c = unit(h, text, i);
        let d: i64 = if c >= '0' && c <= '9' { c - '0' } else if c >= 'A' && c <= 'F' { c - 'A' + 10 } else if c >= 'a' && c <= 'f' { c - 'a' + 10 } else { 16 };
        if d >= base { return false; }
        digit = digit * base + d; scale *= base;
        if scale > 0x7fffffff / base || i == end - 1 {
            if !charge(h, out.d.len + 1) { return false; }
            integer::append_digit(out, scale, digit); scale = 1; digit = 0;
        }
    }
    out.negative = initial == '-' && out.d.len > 0;
    return true;
}
fn big_coerce(job: Job&, v: Value, allow_number: bool) -> Value {
    if v.is_bigint() { return v; }
    var n = integer::Int {};
    if v.is_string() {
        if !big_parse(job.heap, v, n) { return big_error(job, Fault.SyntaxError, "Cannot convert string to a BigInt"); }
    } else if v.is_bool() {
        if v.flag() { n.d.push(1); }
    } else if v.is_number() && allow_number {
        let x = v.num();
        if x != trunc(x) || abs(x) > 1.7976931348623157e308 {
            return big_error(job, Fault.RangeError, "Cannot convert a non-integer number to a BigInt");
        }
        integer::from_number(n, x);
    } else { return type_error(job, "Cannot convert value to a BigInt"); }
    return big_write(job.heap, n);
}
fn big_builtin(job: Job&, b: Builtin, receiver: Value, args: const Value[:]) -> Value {
    let h .= job.heap;
    if b == Builtin.BigIntFunction { return big_coerce(job, arg(args, 0), true); }
    if b == Builtin.BigIntAsIntN || b == Builtin.BigIntAsUintN {
        let bits = primitive_number(job, b, arg(args, 0));
        if h.fault != Fault.None { return Value.Undefined; }
        let width = if bits != bits { 0.0 } else { trunc(bits) };
        if width < 0 || width > 9007199254740991.0 { return big_error(job, Fault.RangeError, "Invalid BigInt width"); }
        let value = big_coerce(job, arg(args, 1), false);
        if h.fault != Fault.None { return Value.Undefined; }
        var n = integer::Int {}; big_read(h, value, n);
        let unsigned = b == Builtin.BigIntAsUintN;
        if width > integer::bits(n) && (!unsigned || !n.negative) { return value; }
        if width > big_bit_limit(h) { return too_large(job); }
        if !charge(h, (width as i64) / 16) { return Value.Undefined; }
        var out = integer::Int {};
        integer::narrow(out, n, width as i64, unsigned);
        return big_write(h, out);
    }
    let value = if receiver.is_object() && node(h, receiver.id()).kind == node_kind::Wrapper { node(h, receiver.id()).value } else { receiver };
    if !value.is_bigint() { return type_error(job, "not a bigint"); }
    if b == Builtin.BigIntValueOf { return value; }
    let base = if b == Builtin.BigIntToLocaleString || arg(args, 0).is_undefined() { 10.0 } else { trunc(primitive_number(job, b, args[0])) };
    if h.fault != Fault.None { return Value.Undefined; }
    if !(base >= 2 && base <= 36) { return big_error(job, Fault.RangeError, "radix must be between 2 and 36"); }
    let size = header(h, big_id(value)).len as i64;
    if !charge(h, size * size) { return Value.Undefined; }
    var result: u8[>..] = []; big_format(h, value, base as i64, result); return text(h, result);
}
fn big_bit_limit(h: const Heap&) -> i64 { return min(16777216, max(0, h.limits.units - 1)) * 16; }

// Compare a signed integer with another primitive exactly. For a finite
// fraction compare the truncated integer, then resolve the one possible
// tie with the sign of its discarded fractional part.
fn big_compare(h: Heap&, a: const integer::Int&, v: Value) -> i64, bool {
    var b = integer::Int {};
    if v.is_bigint() { big_read(h, v, b); }
    else if v.is_string() { if !big_parse(h, v, b) { return 0, false; } }
    else {
        let x = numeric(h, v);
        if h.fault != Fault.None || x != x { return 0, false; }
        if abs(x) > 1.7976931348623157e308 { return if x > 0 { -1 } else { 1 }, true; }
        integer::from_number(b, x);
        if x != trunc(x) && integer::compare(a, b) == 0 { return if x > 0 { -1 } else { 1 }, true; }
    }
    return integer::compare(a, b), true;
}
fn big_power(h: Heap&, result: integer::Int&, a: const integer::Int&, power: i64) -> bool {
    result.d.push(1);
    var factor = integer::Int {}; integer::copy(factor, a);
    var n = power;
    while n > 0 {
        if (n & 1) != 0 {
            if !charge(h, result.d.len * factor.d.len) { return false; }
            var product = integer::Int {}; integer::multiply(product, result, factor); integer::copy(result, product);
        }
        n >>= 1;
        if n > 0 {
            if !charge(h, factor.d.len * factor.d.len) { return false; }
            var square = integer::Int {}; integer::multiply(square, factor, factor); integer::copy(factor, square);
        }
    }
    return true;
}
fn big_binary(h: Heap&, op: i64, lhs: Value, rhs: Value) -> Value {
    let x = if lhs.is_bigint() { lhs } else { rhs };
    let other = if lhs.is_bigint() { rhs } else { lhs };
    var a = integer::Int {}; big_read(h, x, a);
    if op == opcode::LooseEq || relational(op) || op == opcode::Lt || op == opcode::Gt || op == opcode::Le || op == opcode::Ge {
        if op == opcode::LooseEq && (other.is_symbol() || other.tag() <= value_tag::Null) { return boolean(false); }
        let compared, ok = big_compare(h, a, other);
        if !ok { return boolean(false); }
        let n = if lhs.is_bigint() { compared } else { -compared };
        return boolean(match op {
            opcode::Lt, opcode::CompareLt => n < 0, opcode::Le, opcode::CompareLe => n <= 0,
            opcode::Gt, opcode::CompareGt => n > 0, opcode::Ge, opcode::CompareGe => n >= 0, _ => n == 0,
        });
    }
    if !other.is_bigint() || op == opcode::UShr { h.fault = Fault.TypeError; return Value.Undefined; }
    var b = integer::Int {}; big_read(h, other, b);
    var out = integer::Int {};
    if !charge(h, a.d.len + b.d.len) { return Value.Undefined; }
    match op {
        opcode::Add, opcode::Plus, opcode::Sub => { integer::add(out, a, b, op == opcode::Sub); },
        opcode::Mul => {
            if !charge(h, a.d.len * b.d.len) { return Value.Undefined; }
            integer::multiply(out, a, b);
        },
        opcode::Rem, opcode::Div => {
            if b.d.len == 0 { h.fault = Fault.RangeError; return Value.Undefined; }
            if !charge(h, 16 * a.d.len * b.d.len) { return Value.Undefined; }
            var remainder = integer::Int {};
            integer::divide(out, remainder, a, b);
            if op == opcode::Rem { return big_write(h, remainder); }
        },
        opcode::Shl, opcode::Sar => {
            let left = (op == opcode::Shl) != b.negative;
            let max_bits = big_bit_limit(h);
            let shift = integer::count(b, max_bits + 1);
            if a.d.len > 0 && left && shift > max_bits - integer::bits(a) { h.fault = Fault.RangeError; return Value.Undefined; }
            if left && !charge(h, shift / 16) { return Value.Undefined; }
            integer::shift(out, a, shift, left);
        },
        opcode::Pow => {
            if b.negative { h.fault = Fault.RangeError; return Value.Undefined; }
            let width = integer::bits(a); let max_bits = big_bit_limit(h);
            let power = integer::count(b, max_bits + 1);
            if b.d.len == 0 { out.d.push(1); }
            else if width == 1 { out.d.push(1); out.negative = a.negative && (b.d[0] & 1) != 0; }
            else if width != 0 {
                if power > max_bits / (width - 1) { h.fault = Fault.RangeError; return Value.Undefined; }
                if !big_power(h, out, a, power) { return Value.Undefined; }
            }
        },
        opcode::BitAnd, opcode::BitOr, opcode::BitXor => { integer::bitwise(out, a, b, op); },
        _ => { h.fault = Fault.InvalidState; return Value.Undefined; },
    }
    return big_write(h, out);
}
fn big_unary(h: Heap&, op: i64, v: Value) -> Value {
    if op == opcode::ToNumeric { return v; }
    if op == opcode::ToNumber { h.fault = Fault.TypeError; return Value.Undefined; }
    var a = integer::Int {}; big_read(h, v, a);
    var out = integer::Int {};
    if !charge(h, a.d.len) { return Value.Undefined; }
    if op == opcode::Neg { a.negative = !a.negative && a.d.len != 0; return big_write(h, a); }
    var one = integer::Int {}; one.d.push(1);
    if op == opcode::BitNot { integer::bitwise(out, a, one, op); }
    else { integer::add(out, a, one, op == opcode::Dec); }
    return big_write(h, out);
}
