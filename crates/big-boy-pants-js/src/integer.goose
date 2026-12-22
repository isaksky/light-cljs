import std;
import math;
import .export_schema;

namespace integer;

// Signed magnitudes using the GSP limb width. Every scratch run is
// private to one operation. Canonical zero has no magnitude and no sign.
struct Int { negative: bool = false, d: u16[>..] = [] }

fn trim(v: Int&) {
    while v.d.len != 0 && v.d[v.d.len - 1] == 0 { v.d.pop(); }
    if v.d.len == 0 { v.negative = false; }
}
fn copy(out: Int&, v: const Int&) {
    out.d.clear(); out.d.append(v.d); out.negative = v.negative;
}
fn absolute(a: const Int&, b: const Int&) -> i64 {
    if a.d.len != b.d.len { return if a.d.len < b.d.len { -1 } else { 1 }; }
    var i = a.d.len;
    while i > 0 {
        i -= 1;
        if a.d[i] != b.d[i] { return if a.d[i] < b.d[i] { -1 } else { 1 }; }
    }
    return 0;
}
fn compare(a: const Int&, b: const Int&) -> i64 {
    if a.negative != b.negative { return if a.negative { -1 } else { 1 }; }
    let n = absolute(a, b);
    return if a.negative { -n } else { n };
}
inline fn limb(a: const Int&, i: i64) -> i64 { return if i < a.d.len { a.d[i] } else { 0 }; }
fn bits(a: const Int&) -> i64 {
    if a.d.len == 0 { return 0; }
    var n = (a.d.len - 1) * 16;
    var top = a.d[a.d.len - 1];
    while top != 0 { top >>= 1; n += 1; }
    return n;
}
fn bit(a: const Int&, i: i64) -> i64 { return (limb(a, i / 16) >> (i % 16)) & 1; }
fn below(a: const Int&, i: i64) -> bool {
    for j in min(a.d.len, i / 16) { if a.d[j] != 0 { return true; } }
    return (limb(a, i / 16) & ((1 << (i % 16)) - 1)) != 0;
}
// Truncate a finite double. Division by an exact power of two preserves
// every bit, even for integers too large to pass through an i64.
fn from_number(out: Int&, x: f64) {
    var n = trunc(abs(x));
    while n > 0 {
        let q = trunc(n / 65536.0);
        out.d.push((n - q * 65536.0) as u16); n = q;
    }
    out.negative = x < 0 && out.d.len > 0;
}
fn to_number(a: const Int&) -> f64 {
    let n = bits(a);
    if n > 1024 { return if a.negative { -1.0 / 0.0 } else { 1.0 / 0.0 }; }
    // Round once, to nearest with ties to even. Truncating each successive
    // limb into a double instead would round twice near 2^53.
    let low = max(0, n - 53);
    var top: i64 = 0; var i = n;
    while i > low { i -= 1; top = top * 2 + bit(a, i); }
    if low > 0 && bit(a, low - 1) != 0 && ((top & 1) != 0 || below(a, low - 1)) { top += 1; }
    var x: f64 = top;
    for j in low { x *= 2.0; }
    return if a.negative { -x } else { x };
}
// Saturated magnitude for shifts and exponents, without overflowing on
// inputs larger than a machine word.
fn count(a: const Int&, bound: i64) -> i64 {
    if a.d.len > 3 { return bound; }
    var n: i64 = 0; var i = a.d.len;
    while i > 0 { i -= 1; n = n * 65536 + a.d[i]; }
    return min(n, bound);
}
fn append_digit(a: Int&, radix: i64, digit: i64) {
    var carry = digit;
    for i in a.d.len {
        carry += radix * a.d[i]; a.d[i] = (carry & 65535) as u16; carry >>= 16;
    }
    while carry != 0 { a.d.push((carry & 65535) as u16); carry >>= 16; }
}
// In-place magnitude division by a positive single chunk, returning the
// remainder. Chunk radix is at most 2^31.
fn divide_word(a: Int&, divisor: i64) -> i64 {
    var carry: i64 = 0; var i = a.d.len;
    while i > 0 {
        i -= 1; carry = carry * 65536 + a.d[i];
        a.d[i] = (carry / divisor) as u16; carry %= divisor;
    }
    trim(a); return carry;
}
fn format_digits(a: Int&, radix: i64, out: u8[>..]&) {
    if a.d.len == 0 { out.push('0'); return; }
    if a.negative { out.push('-'); }
    let start = out.len;
    let alphabet = "0123456789abcdefghijklmnopqrstuvwxyz";
    var group = radix; var width: i64 = 1;
    while group * radix <= 2147483647 { group *= radix; width += 1; }
    while a.d.len > 0 {
        var remainder = divide_word(a, group);
        for j in width {
            out.push(alphabet[remainder % radix]); remainder /= radix;
            if a.d.len == 0 && remainder == 0 { break; }
        }
    }
    for i in (out.len - start) / 2 {
        let other = out.len - i - 1; let digit = out[start + i];
        out[start + i] = out[other]; out[other] = digit;
    }
}

fn add_abs(out: Int&, a: const Int&, b: const Int&) {
    var carry: i64 = 0;
    for i in max(a.d.len, b.d.len) {
        carry += limb(a, i) + limb(b, i);
        out.d.push((carry & 65535) as u16); carry >>= 16;
    }
    if carry > 0 { out.d.push(carry as u16); }
}
// Requires |a| >= |b|.
fn subtract_abs(a: Int&, b: const Int&) {
    var borrow: i64 = 0;
    for i in a.d.len {
        let difference = a.d[i] - limb(b, i) - borrow;
        a.d[i] = (difference & 65535) as u16; borrow = if difference < 0 { 1 } else { 0 };
    }
    trim(a);
}
fn add(out: Int&, a: const Int&, b: const Int&, minus: bool = false) {
    let sign = b.negative != minus;
    if a.negative == sign { add_abs(out, a, b); out.negative = a.negative && out.d.len != 0; }
    else if absolute(a, b) >= 0 { copy(out, a); subtract_abs(out, b); }
    else { copy(out, b); out.negative = sign; subtract_abs(out, a); }
}
fn multiply(out: Int&, a: const Int&, b: const Int&) {
    if a.d.len == 0 || b.d.len == 0 { return; }
    out.d.resize(a.d.len + b.d.len, 0);
    for x, i in a.d {
        var carry: i64 = 0;
        for y, j in b.d {
            carry += (x as i64) * y + out.d[i + j];
            out.d[i + j] = (carry & 65535) as u16; carry >>= 16;
        }
        out.d[i + b.d.len] = carry as u16;
    }
    out.negative = a.negative != b.negative;
    trim(out);
}
fn divide(q: Int&, r: Int&, a: const Int&, b: const Int&) {
    if absolute(a, b) < 0 { copy(r, a); return; }
    if b.d.len == 1 {
        copy(q, a); let rem = divide_word(q, b.d[0]); if rem != 0 { r.d.push(rem as u16); }
    } else {
        q.d.resize(a.d.len, 0);
        var i = bits(a);
        while i > 0 {
            i -= 1; append_digit(r, 2, bit(a, i));
            if absolute(r, b) >= 0 {
                subtract_abs(r, b);
                q.d[i / 16] |= (1 << (i % 16)) as u16;
            }
        }
        trim(q);
    }
    q.negative = q.d.len != 0 && a.negative != b.negative;
    r.negative = r.d.len != 0 && a.negative;
}
fn shift(out: Int&, a: const Int&, n: i64, left: bool) {
    if a.d.len == 0 { return; }
    let words = n / 16; let rest = n % 16;
    if left {
        out.d.resize(words, 0);
        var carry: i64 = 0;
        for digit in a.d {
            carry |= (digit as i64) << rest;
            out.d.push((carry & 65535) as u16); carry >>= 16;
        }
        if carry != 0 { out.d.push(carry as u16); }
    } else {
        if words < a.d.len {
            for i in words..a.d.len {
                let current = (limb(a, i) >> rest) | (limb(a, i + 1) << (16 - rest));
                out.d.push((current & 65535) as u16);
            }
            trim(out);
        }
        // An arithmetic right shift rounds negative values downward.
        if a.negative && below(a, n) { append_digit(out, 1, 1); }
    }
    out.negative = a.negative && out.d.len > 0;
}

// Generate two's complement a word at a time, sign extending as needed.
fn twos(a: const Int&, i: i64, carry: i64&) -> i64 {
    if !a.negative { return limb(a, i); }
    let value = (65535 - limb(a, i)) + carry;
    carry = value >> 16; return value & 65535;
}
fn signed(out: Int&) {
    if out.d.len > 0 && (out.d[out.d.len - 1] & 32768) != 0 {
        var carry: i64 = 1;
        for i in out.d.len {
            let x = (65535 - (out.d[i] as i64)) + carry;
            out.d[i] = (x & 65535) as u16; carry = x >> 16;
        }
        out.negative = true;
    }
    trim(out);
}
fn bitwise(out: Int&, a: const Int&, b: const Int&, op: i64) {
    var left: i64 = 1; var right: i64 = 1;
    for i in max(a.d.len, b.d.len) + 1 {
        let x = twos(a, i, left); let y = twos(b, i, right);
        let digit = match op {
            opcode::BitAnd => x & y, opcode::BitOr => x | y, opcode::BitXor => x ^ y, _ => 65535 - x,
        };
        out.d.push(digit as u16);
    }
    signed(out);
}
fn narrow(out: Int&, a: const Int&, width: i64, unsigned: bool) {
    if width == 0 { return; }
    let n = (width + 15) / 16;
    var carry: i64 = 1;
    for i in n { out.d.push(twos(a, i, carry) as u16); }
    let keep = (width - 1) % 16 + 1;
    let mask = (1 << keep) - 1;
    var last = out.d[n - 1] & mask;
    if !unsigned && (last & (1 << (keep - 1))) != 0 { last |= 65535 - mask; }
    out.d[n - 1] = last as u16;
    if unsigned { trim(out); } else { signed(out); }
}
