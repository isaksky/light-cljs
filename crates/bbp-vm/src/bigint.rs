// Emitted from crates/big-boy-pants-js/src/bigint.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn big_format(heap: &crate::source_vm::Heap, mut v: crate::value::Value, radix: i64, out: &mut bbp_rt::ArenaVec<u8>) {
    let mut x: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    big_read(heap, v, &mut x);
    crate::integer::format_digits(&mut x, radix, out);
}

pub fn big_read(heap: &crate::source_vm::Heap, mut v: crate::value::Value, out: &mut crate::integer::Int) {
    let mut raw: crate::value::Value = big_raw(v);
    let mut size: i64 = crate::source_vm::str_len(heap, raw);
    out.negative = (crate::source_vm::unit(heap, raw, 0i64) != 0u16);
    for i in (1i64)..(size) {
        { let _pv0 = crate::source_vm::unit(heap, raw, i); (out.d).push(_pv0) };
    }
}

#[inline(always)]
pub fn big_raw(mut v: crate::value::Value) -> crate::value::Value {
    return crate::value::string_value(((crate::value::big_id(v)) as i64));
}

pub fn big_write(heap: &mut crate::source_vm::Heap, value: &crate::integer::Int) -> crate::value::Value {
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    { let _pv0 = if value.negative {
        1u16
    } else { 0u16 }; (units).push(_pv0) };
    (units).append_slice(&(&(value.d)[..])[..]);
    let mut raw: crate::value::Value = crate::source_vm::string(heap, &(units)[..]);
    return if crate::value::is_string(raw) {
        crate::value::bigint_value(((crate::value::sid(raw)) as i64))
    } else { crate::value::js_undefined() };
}

pub fn shift_text(mut v: crate::value::Value, offset: i64) -> crate::value::Value {
    return match crate::value::parts(v) {
        crate::value::ValueParts::String { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            crate::value::string_value((((((((x.s) as i64)).wrapping_add(offset)) as u32)) as i64))
        },
        crate::value::ValueParts::BigInt { b: x__b, } => {
            struct _Payload { b: u32, }
            let x = _Payload { b: x__b, };
            crate::value::bigint_value((((((((x.b) as i64)).wrapping_add(offset)) as u32)) as i64))
        },
        _ => v,
    };
}

pub fn install_constant(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    if (!(crate::value::is_string(v)) && !(crate::value::is_bigint(v))) {
        return v;
    }
    let mut s: crate::source_vm::Str = heap.code.strings[(text_id(v)) as usize];
    let copied = bbp_rt::SmallSlice::<_, 8>::from_slice(&(heap.code.units)[(s.start) as usize..((s.start).wrapping_add(s.len)) as usize]);
    let mut raw: crate::value::Value = crate::source_vm::string(heap, &copied[..]);
    return if (crate::value::is_bigint(v) && crate::value::is_string(raw)) {
        crate::value::bigint_value(((crate::value::sid(raw)) as i64))
    } else { raw };
}

#[inline(always)]
pub fn text_id(mut v: crate::value::Value) -> u32 {
    return if crate::value::is_bigint(v) {
        crate::value::big_id(v)
    } else { crate::value::sid(v) };
}

pub fn big_parse(h: &mut crate::source_vm::Heap, mut text: crate::value::Value, out: &mut crate::integer::Int) -> bool {
    let mut first: i64 = 0i64;
    let mut end: i64 = crate::source_vm::str_len(&*(h), text);
    if !(crate::source_vm::charge(h, end)) {
        return false;
    }
    while ((first < end) && crate::source_vm::str_white_space(crate::source_vm::unit(&*(h), text, first))) {
        first = (first).wrapping_add(1i64);
    }
    while ((first < end) && crate::source_vm::str_white_space({ let _a0 = (end).wrapping_sub(1i64); crate::source_vm::unit(&*(h), text, _a0) })) {
        end = (end).wrapping_sub(1i64);
    }
    if (first == end) {
        return true;
    }
    let mut initial: u16 = crate::source_vm::unit(&*(h), text, first);
    let mut base: i64 = 10i64;
    if ((initial == 43u16) || (initial == 45u16)) {
        first = (first).wrapping_add(1i64);
    } else if ((initial == 48u16) && ((end).wrapping_sub(first) >= 2i64)) {
        base = match { let _a1 = (first).wrapping_add(1i64); crate::source_vm::unit(&*(h), text, _a1) } {
            120u16 | 88u16 => 16i64,
            111u16 | 79u16 => 8i64,
            98u16 | 66u16 => 2i64,
            _ => 10i64,
        };
        if (base != 10i64) {
            first = (first).wrapping_add(2i64);
        }
    }
    if (first == end) {
        return false;
    }
    let mut digit: i64 = 0i64;
    let mut scale: i64 = 1i64;
    for i in (first)..(end) {
        let mut c: u16 = crate::source_vm::unit(&*(h), text, i);
        let mut d: i64 = if ((c >= 48u16) && (c <= 57u16)) {
            (((c).wrapping_sub(48u16)) as i64)
        } else if ((c >= 65u16) && (c <= 70u16)) {
            ((((c).wrapping_sub(65u16)).wrapping_add(10u16)) as i64)
        } else if ((c >= 97u16) && (c <= 102u16)) {
            ((((c).wrapping_sub(97u16)).wrapping_add(10u16)) as i64)
        } else { 16i64 };
        if (d >= base) {
            return false;
        }
        digit = ((digit).wrapping_mul(base)).wrapping_add(d);
        scale = (scale).wrapping_mul(base);
        if ((scale > (2147483647i64 / base)) || (i == (end).wrapping_sub(1i64))) {
            if !({ let _a2 = (((out.d).len() as i64)).wrapping_add(1i64); crate::source_vm::charge(h, _a2) }) {
                return false;
            }
            crate::integer::append_digit(out, scale, digit);
            scale = 1i64;
            digit = 0i64;
        }
    }
    out.negative = ((initial == 45u16) && (((out.d).len() as i64) > 0i64));
    return true;
}

pub fn big_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    if (b == crate::realm::Builtin::BigIntFunction) {
        return { let _a0 = crate::realm::arg(args, 0i64); big_coerce(job, _a0, true) };
    }
    if ((b == crate::realm::Builtin::BigIntAsIntN) || (b == crate::realm::Builtin::BigIntAsUintN)) {
        let mut bits: f64 = { let _a1 = crate::realm::arg(args, 0i64); crate::realm::primitive_number(job, b, _a1) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        let mut width: f64 = if (bits != bits) {
            0.0f64
        } else { crate::gs_std_math::trunc__f64(bits) };
        if ((width < 0.0f64) || (width > 9007199254740991.0f64)) {
            return { let _a2 = crate::source_vm::Fault::RangeError; big_error(job, _a2, b"Invalid BigInt width" as &[u8]) };
        }
        let mut value: crate::value::Value = { let _a3 = crate::realm::arg(args, 1i64); big_coerce(job, _a3, false) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        let mut n: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
        big_read(&*(job.heap), value, &mut n);
        let mut unsigned: bool = (b == crate::realm::Builtin::BigIntAsUintN);
        if ((width > ((crate::integer::bits(&n)) as f64)) && (!(unsigned) || !(n.negative))) {
            return value;
        }
        if (width > ((big_bit_limit(&*(job.heap))) as f64)) {
            return too_large(job);
        }
        if !({ let _a4 = (((width) as i64) / 16i64); crate::source_vm::charge(job.heap, _a4) }) {
            return crate::value::js_undefined();
        }
        let mut out: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
        { let _a5 = ((width) as i64); crate::integer::narrow(&mut out, &n, _a5, unsigned) };
        return big_write(job.heap, &out);
    }
    let mut value: crate::value::Value = if (crate::value::is_object(receiver) && ({ let _a6 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a6) }.kind == 22i8)) {
        { let _a7 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a7) }.value
    } else { receiver };
    if !(crate::value::is_bigint(value)) {
        return crate::realm::type_error(job, b"not a bigint" as &[u8]);
    }
    if (b == crate::realm::Builtin::BigIntValueOf) {
        return value;
    }
    let mut base: f64 = if ((b == crate::realm::Builtin::BigIntToLocaleString) || crate::value::is_undefined(crate::realm::arg(args, 0i64))) {
        10.0f64
    } else { crate::gs_std_math::trunc__f64({ let _a8 = args[(0i64) as usize]; crate::realm::primitive_number(job, b, _a8) }) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if !(((base >= 2.0f64) && (base <= 36.0f64))) {
        return { let _a9 = crate::source_vm::Fault::RangeError; big_error(job, _a9, b"radix must be between 2 and 36" as &[u8]) };
    }
    let mut size: i64 = (({ let _a10 = ((crate::value::big_id(value)) as i64); crate::source_vm::header(&*(job.heap), _a10) }.len) as i64);
    if !({ let _a11 = (size).wrapping_mul(size); crate::source_vm::charge(job.heap, _a11) }) {
        return crate::value::js_undefined();
    }
    let mut result: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    { let _a12 = ((base) as i64); big_format(&*(job.heap), value, _a12, &mut result) };
    return crate::source_vm::text(job.heap, &(result)[..]);
}

pub fn big_coerce(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value, allow_number: bool) -> crate::value::Value {
    if crate::value::is_bigint(v) {
        return v;
    }
    let mut n: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    if crate::value::is_string(v) {
        if !(big_parse(job.heap, v, &mut n)) {
            return { let _a0 = crate::source_vm::Fault::SyntaxError; big_error(job, _a0, b"Cannot convert string to a BigInt" as &[u8]) };
        }
    } else if crate::value::is_bool(v) {
        if crate::value::flag(v) {
            (n.d).push(1u16);
        }
    } else if (crate::value::is_number(v) && allow_number) {
        let mut x: f64 = crate::value::num(v);
        if ((x != crate::gs_std_math::trunc__f64(x)) || (crate::gs_std_std::abs__f64(x) > 1.7976931348623157e+308f64)) {
            return { let _a1 = crate::source_vm::Fault::RangeError; big_error(job, _a1, b"Cannot convert a non-integer number to a BigInt" as &[u8]) };
        }
        crate::integer::from_number(&mut n, x);
    } else {
        return crate::realm::type_error(job, b"Cannot convert value to a BigInt" as &[u8]);
    }
    return big_write(job.heap, &n);
}

pub fn big_error(job: &mut crate::source_vm::Job<'_>, mut fault: crate::source_vm::Fault, message: &[u8]) -> crate::value::Value {
    if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.detail).clear();
        for &c in (message)[..].iter() {
            (job.detail).push(((c) as u16));
        }
        job.heap.fault = fault;
    }
    return crate::value::js_undefined();
}

pub fn big_bit_limit(h: &crate::source_vm::Heap) -> i64 {
    return (crate::gs_std_std::min__i64(16777216i64, crate::gs_std_std::max__i64(0i64, (h.limits.units).wrapping_sub(1i64)))).wrapping_mul(16i64);
}

pub fn too_large(job: &mut crate::source_vm::Job<'_>) -> crate::value::Value {
    return { let _a0 = crate::source_vm::Fault::RangeError; big_error(job, _a0, b"Maximum BigInt size exceeded" as &[u8]) };
}

pub fn big_number(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> f64 {
    let mut x: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    big_read(heap, v, &mut x);
    return crate::integer::to_number(&x);
}

pub fn big_binary(h: &mut crate::source_vm::Heap, op: i64, mut lhs: crate::value::Value, mut rhs: crate::value::Value) -> crate::value::Value {
    let mut x: crate::value::Value = if crate::value::is_bigint(lhs) {
        lhs
    } else { rhs };
    let mut other: crate::value::Value = if crate::value::is_bigint(lhs) {
        rhs
    } else { lhs };
    let mut a: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    big_read(&*(h), x, &mut a);
    if ((((((op == 41i64) || crate::source_vm::relational(op)) || (op == 10i64)) || (op == 38i64)) || (op == 39i64)) || (op == 40i64)) {
        if ((op == 41i64) && (crate::value::is_symbol(other) || (crate::value::tag(other) <= 1i64))) {
            return crate::value::boolean(false);
        }
        let (mut compared, mut ok) = big_compare(h, &a, other);
        if !(ok) {
            return crate::value::boolean(false);
        }
        let mut n: i64 = if crate::value::is_bigint(lhs) {
            compared
        } else { (compared).wrapping_neg() };
        return crate::value::boolean(match op {
            10i64 | 74i64 => (n < 0i64),
            39i64 | 76i64 => (n <= 0i64),
            38i64 | 75i64 => (n > 0i64),
            40i64 | 77i64 => (n >= 0i64),
            _ => (n == 0i64),
        });
    }
    if (!(crate::value::is_bigint(other)) || (op == 68i64)) {
        h.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut b: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    big_read(&*(h), other, &mut b);
    let mut out: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    if !({ let _a0 = (((a.d).len() as i64)).wrapping_add(((b.d).len() as i64)); crate::source_vm::charge(h, _a0) }) {
        return crate::value::js_undefined();
    }
    match op {
        7i64 | 73i64 | 8i64 => {
            { let _a1 = (op == 8i64); crate::integer::add(&mut out, &a, &b, _a1) };
        },
        9i64 => {
            if !({ let _a2 = (((a.d).len() as i64)).wrapping_mul(((b.d).len() as i64)); crate::source_vm::charge(h, _a2) }) {
                return crate::value::js_undefined();
            }
            crate::integer::multiply(&mut out, &a, &b);
        },
        34i64 | 33i64 => {
            if (((b.d).len() as i64) == 0i64) {
                h.fault = crate::source_vm::Fault::RangeError;
                return crate::value::js_undefined();
            }
            if !({ let _a3 = ((16i64).wrapping_mul(((a.d).len() as i64))).wrapping_mul(((b.d).len() as i64)); crate::source_vm::charge(h, _a3) }) {
                return crate::value::js_undefined();
            }
            let mut remainder: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
            crate::integer::divide(&mut out, &mut remainder, &a, &b);
            if (op == 34i64) {
                return big_write(h, &remainder);
            }
        },
        66i64 | 67i64 => {
            let mut left: bool = ((op == 66i64) != b.negative);
            let mut max_bits: i64 = big_bit_limit(&*(h));
            let mut shift: i64 = { let _a4 = (max_bits).wrapping_add(1i64); crate::integer::count(&b, _a4) };
            if (((((a.d).len() as i64) > 0i64) && left) && (shift > (max_bits).wrapping_sub(crate::integer::bits(&a)))) {
                h.fault = crate::source_vm::Fault::RangeError;
                return crate::value::js_undefined();
            }
            if (left && !({ let _a5 = (shift / 16i64); crate::source_vm::charge(h, _a5) })) {
                return crate::value::js_undefined();
            }
            crate::integer::shift(&mut out, &a, shift, left);
        },
        70i64 => {
            if b.negative {
                h.fault = crate::source_vm::Fault::RangeError;
                return crate::value::js_undefined();
            }
            let mut width: i64 = crate::integer::bits(&a);
            let mut max_bits: i64 = big_bit_limit(&*(h));
            let mut power: i64 = { let _a6 = (max_bits).wrapping_add(1i64); crate::integer::count(&b, _a6) };
            if (((b.d).len() as i64) == 0i64) {
                (out.d).push(1u16);
            } else if (width == 1i64) {
                (out.d).push(1u16);
                out.negative = (a.negative && ((bbp_rt::idx_nobc(&(b.d)[..], (0i64) as usize) & 1u16) != 0u16));
            } else if (width != 0i64) {
                if (power > (max_bits / (width).wrapping_sub(1i64))) {
                    h.fault = crate::source_vm::Fault::RangeError;
                    return crate::value::js_undefined();
                }
                if !(big_power(h, &mut out, &a, power)) {
                    return crate::value::js_undefined();
                }
            }
        },
        63i64 | 64i64 | 65i64 => {
            crate::integer::bitwise(&mut out, &a, &b, op);
        },
        _ => {
            h.fault = crate::source_vm::Fault::InvalidState;
            return crate::value::js_undefined();
        },
    }
    return big_write(h, &out);
}

pub fn big_compare(h: &mut crate::source_vm::Heap, a: &crate::integer::Int, mut v: crate::value::Value) -> (i64, bool) {
    let mut b: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    if crate::value::is_bigint(v) {
        big_read(&*(h), v, &mut b);
    } else if crate::value::is_string(v) {
        if !(big_parse(h, v, &mut b)) {
            return (0i64, false);
        }
    } else {
        let mut x: f64 = crate::source_vm::numeric(h, v);
        if ((h.fault != crate::source_vm::Fault::None) || (x != x)) {
            return (0i64, false);
        }
        if (crate::gs_std_std::abs__f64(x) > 1.7976931348623157e+308f64) {
            return (if (x > 0.0f64) {
                -1i64
            } else { 1i64 }, true);
        }
        crate::integer::from_number(&mut b, x);
        if ((x != crate::gs_std_math::trunc__f64(x)) && (crate::integer::compare(a, &b) == 0i64)) {
            return (if (x > 0.0f64) {
                -1i64
            } else { 1i64 }, true);
        }
    }
    return (crate::integer::compare(a, &b), true);
}

pub fn big_power(h: &mut crate::source_vm::Heap, result: &mut crate::integer::Int, a: &crate::integer::Int, power: i64) -> bool {
    (result.d).push(1u16);
    let mut factor: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    crate::integer::copy(&mut factor, a);
    let mut n: i64 = power;
    while (n > 0i64) {
        if ((n & 1i64) != 0i64) {
            if !({ let _a0 = (((result.d).len() as i64)).wrapping_mul(((factor.d).len() as i64)); crate::source_vm::charge(h, _a0) }) {
                return false;
            }
            let mut product: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
            crate::integer::multiply(&mut product, &*(result), &factor);
            crate::integer::copy(result, &product);
        }
        n = (n).wrapping_shr((1i64) as u32);
        if (n > 0i64) {
            if !({ let _a1 = (((factor.d).len() as i64)).wrapping_mul(((factor.d).len() as i64)); crate::source_vm::charge(h, _a1) }) {
                return false;
            }
            let mut square: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
            crate::integer::multiply(&mut square, &factor, &factor);
            crate::integer::copy(&mut factor, &square);
        }
    }
    return true;
}

pub fn big_unary(h: &mut crate::source_vm::Heap, op: i64, mut v: crate::value::Value) -> crate::value::Value {
    if (op == 112i64) {
        return v;
    }
    if (op == 36i64) {
        h.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    let mut a: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    big_read(&*(h), v, &mut a);
    let mut out: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    if !({ let _a0 = ((a.d).len() as i64); crate::source_vm::charge(h, _a0) }) {
        return crate::value::js_undefined();
    }
    if (op == 35i64) {
        a.negative = (!(a.negative) && (((a.d).len() as i64) != 0i64));
        return big_write(h, &a);
    }
    let mut one: crate::integer::Int = crate::integer::Int { negative: false, d: bbp_rt::ArenaVec::new(), };
    (one.d).push(1u16);
    if (op == 69i64) {
        crate::integer::bitwise(&mut out, &a, &one, op);
    } else {
        { let _a1 = (op == 114i64); crate::integer::add(&mut out, &a, &one, _a1) };
    }
    return big_write(h, &out);
}

