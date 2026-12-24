// Emitted from crates/big-boy-pants-js/src/number_text.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Natural {
    pub limbs: [u64; 80],
    pub used: i64,
}
unsafe impl bbp_rt::Pod for Natural {}
impl Default for Natural {
    fn default() -> Self {
        Self {
            limbs: [0u64; 80i64 as usize],
            used: 0i64,
        }
    }
}

pub fn append_decimal(out: &mut bbp_rt::ArenaVec<u8>, x: f64) {
    if (x != x) {
        (out).append_slice(&(b"NaN" as &[u8])[..]);
        return;
    }
    if (x == 0.0f64) {
        (out).push(48u8);
        return;
    }
    if (x > 1.7976931348623157e+308f64) {
        (out).append_slice(&(b"Infinity" as &[u8])[..]);
        return;
    }
    if (x < -1.7976931348623157e+308f64) {
        (out).append_slice(&(b"-Infinity" as &[u8])[..]);
        return;
    }
    if (x < 0.0f64) {
        (out).push(45u8);
    }
    let mut digits: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut n: i64 = { let _a0 = if (x < 0.0f64) {
        (-(x))
    } else { x }; shortest(_a0, &mut digits) };
    let mut k: i64 = ((digits).len() as i64);
    if ((k <= n) && (n <= 21i64)) {
        (out).append_slice(&(&(digits)[..])[..]);
        for i in 0i64..((n).wrapping_sub(k)) {
            (out).push(48u8);
        }
    } else if ((0i64 < n) && (n <= 21i64)) {
        (out).append_slice(&(&(digits)[..(n) as usize])[..]);
        (out).push(46u8);
        (out).append_slice(&(&(digits)[(n) as usize..])[..]);
    } else if ((-6i64 < n) && (n <= 0i64)) {
        (out).append_slice(&(b"0." as &[u8])[..]);
        for i in 0i64..((n).wrapping_neg()) {
            (out).push(48u8);
        }
        (out).append_slice(&(&(digits)[..])[..]);
    } else {
        { let _pv1 = digits[(0i64) as usize]; (out).push(_pv1) };
        if (k > 1i64) {
            (out).push(46u8);
            (out).append_slice(&(&(digits)[(1i64) as usize..])[..]);
        }
        (out).push(101u8);
        { let _pv2 = if (n > 0i64) {
            43u8
        } else { 45u8 }; (out).push(_pv2) };
        { let _out = &mut *(out); bbp_rt::fmt_write(_out, &(if (n > 0i64) {
            (n).wrapping_sub(1i64)
        } else { (1i64).wrapping_sub(n) })); };
    }
}

pub fn shortest(x: f64, digits: &mut bbp_rt::ArenaVec<u8>) -> i64 {
    let mut t: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    { let _out = &mut (t); bbp_rt::fmt_write(_out, &(x)); };
    let mut all: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut point: i64 = -1i64;
    let mut i: i64 = 0i64;
    while ((i < ((t).len() as i64)) && (bbp_rt::idx_nobc(&(t)[..], (i) as usize) != 101u8)) {
        if (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 46u8) {
            point = ((all).len() as i64);
        } else {
            { let _pv0 = bbp_rt::idx_nobc(&(t)[..], (i) as usize); (all).push(_pv0) };
        }
        i = (i).wrapping_add(1i64);
    }
    if (point < 0i64) {
        point = ((all).len() as i64);
    }
    let mut exponent: i64 = 0i64;
    if (i < ((t).len() as i64)) {
        i = (i).wrapping_add(1i64);
        let mut negative: bool = (t[(i) as usize] == 45u8);
        if ((bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u8) || (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 43u8)) {
            i = (i).wrapping_add(1i64);
        }
        while (i < ((t).len() as i64)) {
            exponent = ((exponent).wrapping_mul(10i64)).wrapping_add((((bbp_rt::idx_nobc(&(t)[..], (i) as usize)).wrapping_sub(48u8)) as i64));
            i = (i).wrapping_add(1i64);
        }
        if negative {
            exponent = (exponent).wrapping_neg();
        }
    }
    let mut lead: i64 = 0i64;
    while ((lead < (((all).len() as i64)).wrapping_sub(1i64)) && (bbp_rt::idx_nobc(&(all)[..], (lead) as usize) == 48u8)) {
        lead = (lead).wrapping_add(1i64);
    }
    let mut end: i64 = ((all).len() as i64);
    while ((end > (lead).wrapping_add(1i64)) && (all[((end).wrapping_sub(1i64)) as usize] == 48u8)) {
        end = (end).wrapping_sub(1i64);
    }
    (digits).append_slice(&(&(all)[(lead) as usize..(end) as usize])[..]);
    return ((point).wrapping_add(exponent)).wrapping_sub(lead);
}

pub fn parse_literal(t: &[u8]) -> f64 {
    if (((t).len() as i64) == 0i64) {
        return 0.0f64;
    }
    if ((&(t)[..] == &(b"Infinity" as &[u8])[..]) || (&(t)[..] == &(b"+Infinity" as &[u8])[..])) {
        return f64::INFINITY;
    }
    if (&(t)[..] == &(b"-Infinity" as &[u8])[..]) {
        return f64::NEG_INFINITY;
    }
    if ((((t).len() as i64) >= 2i64) && (bbp_rt::idx_nobc(&(t)[..], (0i64) as usize) == 48u8)) {
        let mut p: u8 = bbp_rt::idx_nobc(&(t)[..], (1i64) as usize);
        if ((p == 120u8) || (p == 88u8)) {
            return radix_integer(&(t)[(2i64) as usize..], 4i64);
        }
        if ((p == 111u8) || (p == 79u8)) {
            return radix_integer(&(t)[(2i64) as usize..], 3i64);
        }
        if ((p == 98u8) || (p == 66u8)) {
            return radix_integer(&(t)[(2i64) as usize..], 1i64);
        }
    }
    if !(decimal_literal(t)) {
        return f64::NAN;
    }
    let mut copy: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    (copy).append_slice(&(t)[..]);
    let (mut v, mut ok) = crate::gs_std_std::parse_flt(&mut (copy)[..]);
    return if ok {
        v
    } else { f64::NAN };
}

pub fn radix_integer(digits: &[u8], bits: i64) -> f64 {
    if (((digits).len() as i64) == 0i64) {
        return f64::NAN;
    }
    let mut radix: u64 = (1u64).wrapping_shl((bits) as u32);
    let mut m: u64 = 0u64;
    let mut scale: i64 = 0i64;
    let mut sticky: bool = false;
    for &c in (digits)[..].iter() {
        let mut d: u64 = if is_digit(c) {
            (((c).wrapping_sub(48u8)) as u64)
        } else if ((c >= 97u8) && (c <= 102u8)) {
            ((((c).wrapping_sub(97u8)).wrapping_add(10u8)) as u64)
        } else if ((c >= 65u8) && (c <= 70u8)) {
            ((((c).wrapping_sub(65u8)).wrapping_add(10u8)) as u64)
        } else { 16u64 };
        if (d >= radix) {
            return f64::NAN;
        }
        if (m < 72057594037927936u64) {
            m = ((m).wrapping_shl((bits) as u32) | d);
        } else {
            scale = (scale).wrapping_add(bits);
            if (d != 0u64) {
                sticky = true;
            }
        }
    }
    let mut length: i64 = 0i64;
    while ((length < 64i64) && ((m).wrapping_shr((length) as u32) != 0u64)) {
        length = (length).wrapping_add(1i64);
    }
    if (length > 53i64) {
        let mut excess: i64 = (length).wrapping_sub(53i64);
        let mut low: u64 = (m & ((1u64).wrapping_shl((excess) as u32)).wrapping_sub(1u64));
        let mut half: u64 = (1u64).wrapping_shl(((excess).wrapping_sub(1i64)) as u32);
        m = (m).wrapping_shr((excess) as u32);
        scale = (scale).wrapping_add(excess);
        if ((low > half) || ((low == half) && (sticky || ((m & 1u64) == 1u64)))) {
            m = (m).wrapping_add(1u64);
        }
    }
    let mut v: f64 = ((((m) as i64)) as f64);
    while ((scale >= 32i64) && (v != f64::INFINITY)) {
        v = (v * 4294967296.0f64);
        scale = (scale).wrapping_sub(32i64);
    }
    while ((scale > 0i64) && (v != f64::INFINITY)) {
        v = (v * 2.0f64);
        scale = (scale).wrapping_sub(1i64);
    }
    return v;
}

#[inline(always)]
pub const fn is_digit(c: u8) -> bool {
    return ((c >= 48u8) && (c <= 57u8));
}

pub fn decimal_literal(t: &[u8]) -> bool {
    let mut i: i64 = 0i64;
    if ((i < ((t).len() as i64)) && ((bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 43u8) || (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u8))) {
        i = (i).wrapping_add(1i64);
    }
    let mut digits: i64 = 0i64;
    while ((i < ((t).len() as i64)) && is_digit(bbp_rt::idx_nobc(&(t)[..], (i) as usize))) {
        i = (i).wrapping_add(1i64);
        digits = (digits).wrapping_add(1i64);
    }
    if ((i < ((t).len() as i64)) && (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 46u8)) {
        i = (i).wrapping_add(1i64);
        while ((i < ((t).len() as i64)) && is_digit(bbp_rt::idx_nobc(&(t)[..], (i) as usize))) {
            i = (i).wrapping_add(1i64);
            digits = (digits).wrapping_add(1i64);
        }
    }
    if (digits == 0i64) {
        return false;
    }
    if ((i < ((t).len() as i64)) && ((bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 101u8) || (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 69u8))) {
        i = (i).wrapping_add(1i64);
        if ((i < ((t).len() as i64)) && ((bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 43u8) || (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u8))) {
            i = (i).wrapping_add(1i64);
        }
        let mut exponent: i64 = 0i64;
        while ((i < ((t).len() as i64)) && is_digit(bbp_rt::idx_nobc(&(t)[..], (i) as usize))) {
            i = (i).wrapping_add(1i64);
            exponent = (exponent).wrapping_add(1i64);
        }
        if (exponent == 0i64) {
            return false;
        }
    }
    return (i == ((t).len() as i64));
}

pub fn bits(x: f64) -> u64 {
    let mut a: [f64; 1] = [x];
    let (mut b, mut ok) = crate::gs_std_binary::read_u64le(bbp_rt::bytes_of(&(a)[..]), 0i64);
    bbp_rt::goose_assert(ok, 65);
    return b;
}

pub fn append_radix(out: &mut bbp_rt::ArenaVec<u8>, x: f64, radix: i64) -> i64 {
    if (((((radix == 10i64) || (x != x)) || (x == 0.0f64)) || (x > 1.7976931348623157e+308f64)) || (x < -1.7976931348623157e+308f64)) {
        append_decimal(out, x);
        return ((out).len() as i64);
    }
    let mut b: u64 = bits(if (x < 0.0f64) {
        (-(x))
    } else { x });
    let mut biased: i64 = ((((b).wrapping_shr((52i64) as u32) & 2047u64)) as i64);
    let mut m: u64 = ((b & 4503599627370495u64) | if (biased == 0i64) {
        0u64
    } else { 4503599627370496u64 });
    let mut e: i64 = (crate::gs_std_std::max__i64(biased, 1i64)).wrapping_sub(1075i64);
    let mut r: u64 = ((radix) as u64);
    let mut integer: Natural = shifted(if (e >= 0i64) {
        m
    } else if ((e).wrapping_neg() < 64i64) {
        (m).wrapping_shr(((e).wrapping_neg()) as u32)
    } else { 0u64 }, crate::gs_std_std::max__i64(e, 0i64));
    let mut reverse: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut work: i64 = 0i64;
    while true {
        { let _pv0 = divide(&mut integer, r, &mut work); (reverse).push(_pv0) };
        if (integer.used == 0i64) {
            break;
        }
    }
    let mut digits: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut i: i64 = ((reverse).len() as i64);
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        { let _pv1 = bbp_rt::idx_nobc(&(reverse)[..], (i) as usize); (digits).push(_pv1) };
    }
    let mut integer_len: i64 = ((digits).len() as i64);
    if (e < 0i64) {
        let mut fraction: u64 = if ((e).wrapping_neg() >= 64i64) {
            m
        } else { (m & ((1u64).wrapping_shl(((e).wrapping_neg()) as u32)).wrapping_sub(1u64)) };
        let mut remainder: Natural = shifted(fraction, (e).wrapping_add(1075i64));
        if (remainder.used > 0i64) {
            let mut denominator: Natural = shifted(1u64, 1075i64);
            let mut half: Natural = shifted(1u64, 1074i64);
            let mut upper: Natural = shifted(1u64, (e).wrapping_add(1074i64));
            let mut lower: Natural = shifted(1u64, ((e).wrapping_add(1074i64)).wrapping_sub(if ((biased > 1i64) && (m == 4503599627370496u64)) {
                1i64
            } else { 0i64 }));
            let mut inclusive: bool = ((m & 1u64) == 0u64);
            for step in 0i64..(1075i64) {
                multiply(&mut remainder, r, &mut work);
                { let _pv2 = (((bbp_rt::idx_nobc(&(remainder.limbs)[..], (33i64) as usize)).wrapping_shr((19i64) as u32)) as u8); (digits).push(_pv2) };
                { let _ix3 = (33i64) as usize; let _rhs4 = (bbp_rt::idx_nobc(&(remainder.limbs)[..], (33i64) as usize) & 524287u64); remainder.limbs[_ix3] = _rhs4; }
                normalize(&mut remainder);
                multiply(&mut lower, r, &mut work);
                multiply(&mut upper, r, &mut work);
                let mut below: i64 = { let _a5: Natural = *(&remainder); let _a6: Natural = *(&lower); compare(&_a5, &_a6, &mut work) };
                let mut rest: Natural = { let _a7: Natural = *(&remainder); subtract(denominator, &_a7, &mut work) };
                let mut above: i64 = { let _a8: Natural = *(&rest); let _a9: Natural = *(&upper); compare(&_a8, &_a9, &mut work) };
                let mut down: bool = ((below < 0i64) || (inclusive && (below == 0i64)));
                let mut up: bool = ((above < 0i64) || (inclusive && (above == 0i64)));
                if (!(down) && !(up)) {
                    continue;
                }
                let mut side: i64 = { let _a10: Natural = *(&remainder); let _a11: Natural = *(&half); compare(&_a10, &_a11, &mut work) };
                let mut parity: i64 = 0i64;
                for &d in (digits)[..].iter() {
                    parity = (((parity).wrapping_mul(radix)).wrapping_add(((d) as i64)) & 1i64);
                }
                if (up && ((!(down) || (side > 0i64)) || ((side == 0i64) && (parity != 0i64)))) {
                    let mut at: i64 = ((digits).len() as i64);
                    while (at > 0i64) {
                        at = (at).wrapping_sub(1i64);
                        digits[(at) as usize] = (digits[(at) as usize]).wrapping_add(1u8);
                        if (((bbp_rt::idx_nobc(&(digits)[..], (at) as usize)) as i64) != radix) {
                            break;
                        }
                        digits[(at) as usize] = 0u8;
                        if (at == 0i64) {
                            { let _rn12 = ((((digits).len() as i64)).wrapping_add(1i64)) as usize; let _rv13 = 0u8; (digits).resize_with_val(_rn12, _rv13) };
                            digits[(0i64) as usize] = 1u8;
                            integer_len = (integer_len).wrapping_add(1i64);
                        }
                    }
                }
                break;
            }
        }
    }
    while ((((digits).len() as i64) > integer_len) && (digits[((((digits).len() as i64)).wrapping_sub(1i64)) as usize] == 0u8)) {
        { let _rn14 = ((((digits).len() as i64)).wrapping_sub(1i64)) as usize; (digits).truncate_checked(_rn14) };
    }
    if (x < 0.0f64) {
        (out).push(45u8);
    }
    let alphabet: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz" as &[u8];
    for (_i15, &d) in (digits)[..].iter().enumerate() {
        let at: i64 = _i15 as i64;
        if (at == integer_len) {
            (out).push(46u8);
        }
        { let _pv16 = alphabet[(d) as usize]; (out).push(_pv16) };
    }
    return (work).wrapping_add(((out).len() as i64));
}

pub fn shifted(value: u64, shift: i64) -> Natural {
    let mut n: Natural = Natural { limbs: [0u64; 80i64 as usize], used: 0i64, };
    for bit in 0i64..(64i64) {
        if ((value & (1u64).wrapping_shl((bit) as u32)) != 0u64) {
            let mut at: i64 = (shift).wrapping_add(bit);
            { let _ix0 = ((at / 32i64)) as usize; let _rhs1 = (n.limbs[((at / 32i64)) as usize] | (1u64).wrapping_shl((bbp_rt::euclid_mod(at, 32i64)) as u32)); n.limbs[_ix0] = _rhs1; }
            n.used = ((at / 32i64)).wrapping_add(1i64);
        }
    }
    return n;
}

pub fn divide(n: &mut Natural, by: u64, work: &mut i64) -> u8 {
    let mut rest: u64 = 0u64;
    let mut i: i64 = n.used;
    *work = (*work).wrapping_add(n.used);
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        let mut v: u64 = ((rest).wrapping_shl((32i64) as u32) | n.limbs[(i) as usize]);
        { let _ix0 = (i) as usize; let _rhs1 = (v / by); n.limbs[_ix0] = _rhs1; }
        rest = (v % by);
    }
    normalize(n);
    return ((rest) as u8);
}

pub fn normalize(n: &mut Natural) {
    while ((n.used > 0i64) && (n.limbs[((n.used).wrapping_sub(1i64)) as usize] == 0u64)) {
        n.used = (n.used).wrapping_sub(1i64);
    }
}

pub fn multiply(n: &mut Natural, by: u64, work: &mut i64) {
    let mut carry: u64 = 0u64;
    *work = (*work).wrapping_add(n.used);
    for i in 0i64..(n.used) {
        carry = (carry).wrapping_add((n.limbs[(i) as usize]).wrapping_mul(by));
        { let _ix0 = (i) as usize; let _rhs1 = (carry & 4294967295u64); n.limbs[_ix0] = _rhs1; }
        carry = (carry).wrapping_shr((32i64) as u32);
    }
    if (carry != 0u64) {
        bbp_rt::goose_assert((n.used < ((n.limbs).len() as i64)), 77);
        { let _ix2 = (n.used) as usize; let _rhs3 = carry; n.limbs[_ix2] = _rhs3; }
        n.used = (n.used).wrapping_add(1i64);
    }
}

pub fn compare(a: &Natural, b: &Natural, work: &mut i64) -> i64 {
    *work = (*work).wrapping_add(1i64);
    if (a.used != b.used) {
        return if (a.used < b.used) {
            -1i64
        } else { 1i64 };
    }
    let mut i: i64 = a.used;
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        *work = (*work).wrapping_add(1i64);
        if (a.limbs[(i) as usize] != bbp_rt::idx_nobc(&(b.limbs)[..], (i) as usize)) {
            return if (bbp_rt::idx_nobc(&(a.limbs)[..], (i) as usize) < bbp_rt::idx_nobc(&(b.limbs)[..], (i) as usize)) {
                -1i64
            } else { 1i64 };
        }
    }
    return 0i64;
}

pub fn subtract(mut a: Natural, b: &Natural, work: &mut i64) -> Natural {
    let mut out: Natural = a;
    let mut borrow: u64 = 0u64;
    *work = (*work).wrapping_add(a.used);
    for i in 0i64..(a.used) {
        let mut v: u64 = (((4294967296u64).wrapping_add(a.limbs[(i) as usize])).wrapping_sub(bbp_rt::idx_nobc(&(b.limbs)[..], (i) as usize))).wrapping_sub(borrow);
        { let _ix0 = (i) as usize; let _rhs1 = (v & 4294967295u64); out.limbs[_ix0] = _rhs1; }
        borrow = if (v < 4294967296u64) {
            1u64
        } else { 0u64 };
    }
    bbp_rt::goose_assert((borrow == 0u64), 97);
    normalize(&mut out);
    return out;
}

pub fn append_fixed(out: &mut bbp_rt::ArenaVec<u8>, x: f64, places: i64) -> i64 {
    if (((x != x) || (x >= 1e+21f64)) || (x <= -1e+21f64)) {
        append_decimal(out, x);
        return ((out).len() as i64);
    }
    if (x < 0.0f64) {
        (out).push(45u8);
    }
    let mut digits: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut work: i64 = 0i64;
    let mut n: i64 = { let _a0 = if (x < 0.0f64) {
        (-(x))
    } else { x }; exact_decimal(_a0, &mut digits, &mut work) };
    let mut point: i64 = { let _a1 = (n).wrapping_add(places); round_digits(&mut digits, n, _a1) };
    append_plain(out, &(digits)[..], point, places);
    return (work).wrapping_add(((out).len() as i64));
}

pub fn exact_decimal(x: f64, digits: &mut bbp_rt::ArenaVec<u8>, work: &mut i64) -> i64 {
    if (x == 0.0f64) {
        (digits).push(48u8);
        *work = (*work).wrapping_add(1i64);
        return 1i64;
    }
    let mut b: u64 = bits(x);
    let mut biased: i64 = ((((b).wrapping_shr((52i64) as u32) & 2047u64)) as i64);
    let mut m: u64 = ((b & 4503599627370495u64) | if (biased == 0i64) {
        0u64
    } else { 4503599627370496u64 });
    let mut e: i64 = (crate::gs_std_std::max__i64(biased, 1i64)).wrapping_sub(1075i64);
    while ((e < 0i64) && ((m & 1u64) == 0u64)) {
        m = (m).wrapping_shr((1i64) as u32);
        e = (e).wrapping_add(1i64);
        *work = (*work).wrapping_add(1i64);
    }
    let mut n: Natural = shifted(m, crate::gs_std_std::max__i64(e, 0i64));
    for i in 0i64..(crate::gs_std_std::max__i64((e).wrapping_neg(), 0i64)) {
        multiply(&mut n, 5u64, work);
    }
    let mut reverse: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    while (n.used > 0i64) {
        { let _pv0 = (48u8).wrapping_add(divide(&mut n, 10u64, work)); (reverse).push(_pv0) };
    }
    let mut i: i64 = ((reverse).len() as i64);
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        { let _pv1 = bbp_rt::idx_nobc(&(reverse)[..], (i) as usize); (digits).push(_pv1) };
        *work = (*work).wrapping_add(1i64);
    }
    return (((digits).len() as i64)).wrapping_sub(crate::gs_std_std::max__i64((e).wrapping_neg(), 0i64));
}

pub fn round_digits(digits: &mut bbp_rt::ArenaVec<u8>, point: i64, keep: i64) -> i64 {
    if (keep >= ((digits).len() as i64)) {
        return point;
    }
    let mut up: bool = ((keep >= 0i64) && (bbp_rt::idx_nobc(&(digits)[..], (keep) as usize) >= 53u8));
    { let _rn0 = (crate::gs_std_std::max__i64(keep, 0i64)) as usize; (digits).truncate_checked(_rn0) };
    if up {
        let mut i: i64 = ((digits).len() as i64);
        while ((i > 0i64) && (bbp_rt::idx_nobc(&(digits)[..], ((i).wrapping_sub(1i64)) as usize) == 57u8)) {
            i = (i).wrapping_sub(1i64);
            digits[(i) as usize] = 48u8;
        }
        if (i == 0i64) {
            { let _rn1 = ((((digits).len() as i64)).wrapping_add(1i64)) as usize; let _rv2 = 48u8; (digits).resize_with_val(_rn1, _rv2) };
            digits[(0i64) as usize] = 49u8;
            return (point).wrapping_add(1i64);
        }
        digits[((i).wrapping_sub(1i64)) as usize] = (digits[((i).wrapping_sub(1i64)) as usize]).wrapping_add(1u8);
    }
    if (((digits).len() as i64) == 0i64) {
        (digits).push(48u8);
        return 1i64;
    }
    return point;
}

pub fn append_plain(out: &mut bbp_rt::ArenaVec<u8>, digits: &[u8], point: i64, places: i64) {
    if (point <= 0i64) {
        (out).push(48u8);
    } else { { for i in 0i64..(point) {
            { let _pv0 = if (i < ((digits).len() as i64)) {
                bbp_rt::idx_nobc(&(digits)[..], (i) as usize)
            } else { 48u8 }; (out).push(_pv0) };
        } } }
    if (places > 0i64) {
        (out).push(46u8);
        for i in 0i64..(places) {
            let mut at: i64 = (point).wrapping_add(i);
            { let _pv1 = if ((at >= 0i64) && (at < ((digits).len() as i64))) {
                bbp_rt::idx_nobc(&(digits)[..], (at) as usize)
            } else { 48u8 }; (out).push(_pv1) };
        }
    }
}

pub fn append_significant(out: &mut bbp_rt::ArenaVec<u8>, x: f64, precision: i64, exponential: bool) -> i64 {
    if (((x != x) || (x > 1.7976931348623157e+308f64)) || (x < -1.7976931348623157e+308f64)) {
        append_decimal(out, x);
        return ((out).len() as i64);
    }
    if (x < 0.0f64) {
        (out).push(45u8);
    }
    let mut magnitude: f64 = if (x < 0.0f64) {
        (-(x))
    } else { x };
    let mut digits: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut work: i64 = 0i64;
    let mut point: i64 = 1i64;
    if (precision == 0i64) {
        if (magnitude == 0.0f64) {
            (digits).push(48u8);
        } else {
            point = shortest(magnitude, &mut digits);
        }
    } else {
        point = exact_decimal(magnitude, &mut digits, &mut work);
        point = round_digits(&mut digits, point, precision);
        (digits).resize_with_val((precision) as usize, 48u8);
    }
    if ((exponential || (point <= -6i64)) || (point > precision)) {
        append_exponent(out, &(digits)[..], point);
    } else {
        { let _a0 = crate::gs_std_std::max__i64((((digits).len() as i64)).wrapping_sub(point), 0i64); append_plain(out, &(digits)[..], point, _a0) };
    }
    return (work).wrapping_add(((out).len() as i64));
}

pub fn append_exponent(out: &mut bbp_rt::ArenaVec<u8>, digits: &[u8], point: i64) {
    { let _pv0 = digits[(0i64) as usize]; (out).push(_pv0) };
    if (((digits).len() as i64) > 1i64) {
        (out).push(46u8);
        (out).append_slice(&(&(digits)[(1i64) as usize..])[..]);
    }
    (out).push(101u8);
    { let _pv1 = if (point > 0i64) {
        43u8
    } else { 45u8 }; (out).push(_pv1) };
    { let _out = &mut *(out); bbp_rt::fmt_write(_out, &(if (point > 0i64) {
        (point).wrapping_sub(1i64)
    } else { (1i64).wrapping_sub(point) })); };
}

pub fn parse_int__u16(t: &[u16], radix_in: i64) -> (f64, i64) {
    let mut i: i64 = 0i64;
    let mut negative: bool = false;
    if ((i < ((t).len() as i64)) && ((bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 43u16) || (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u16))) {
        negative = (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u16);
        i = (i).wrapping_add(1i64);
    }
    let mut radix: i64 = radix_in;
    let mut strip: bool = true;
    if (radix != 0i64) {
        if ((radix < 2i64) || (radix > 36i64)) {
            return (f64::NAN, i);
        }
        if (radix != 16i64) {
            strip = false;
        }
    } else {
        radix = 10i64;
    }
    if (((strip && ((((t).len() as i64)).wrapping_sub(i) >= 2i64)) && (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 48u16)) && ((t[((i).wrapping_add(1i64)) as usize] == 120u16) || (bbp_rt::idx_nobc(&(t)[..], ((i).wrapping_add(1i64)) as usize) == 88u16))) {
        i = (i).wrapping_add(2i64);
        radix = 16i64;
    }
    let mut limbs: bbp_rt::ArenaVec<u64> = bbp_rt::ArenaVec::new();
    let mut any: bool = false;
    let mut r: u64 = ((radix) as u64);
    while (i < ((t).len() as i64)) {
        let mut c: u16 = bbp_rt::idx_nobc(&(t)[..], (i) as usize);
        let mut d: i64 = if ((c >= 48u16) && (c <= 57u16)) {
            (((c).wrapping_sub(48u16)) as i64)
        } else if ((c >= 97u16) && (c <= 122u16)) {
            ((((c).wrapping_sub(97u16)).wrapping_add(10u16)) as i64)
        } else if ((c >= 65u16) && (c <= 90u16)) {
            ((((c).wrapping_sub(65u16)).wrapping_add(10u16)) as i64)
        } else { 99i64 };
        if (d >= radix) {
            break;
        }
        any = true;
        let mut carry: u64 = ((d) as u64);
        for k in 0i64..(((limbs).len() as i64)) {
            carry = (carry).wrapping_add((bbp_rt::idx_nobc(&(limbs)[..], (k) as usize)).wrapping_mul(r));
            { let _ix0 = (k) as usize; let _rhs1 = (carry & 4294967295u64); limbs[_ix0] = _rhs1; }
            carry = (carry).wrapping_shr((32i64) as u32);
        }
        if (carry != 0u64) {
            if (((limbs).len() as i64) == 32i64) {
                return (if negative {
                    f64::NEG_INFINITY
                } else { f64::INFINITY }, (i).wrapping_add(1i64));
            }
            (limbs).push(carry);
        }
        i = (i).wrapping_add(1i64);
    }
    let mut read: i64 = crate::gs_std_std::min__i64((i).wrapping_add(1i64), ((t).len() as i64));
    if !(any) {
        return (f64::NAN, read);
    }
    let mut v: f64 = limbs_value(&(limbs)[..]);
    return (if negative {
        (-(v))
    } else { v }, read);
}

pub fn limbs_value(limbs: &[u64]) -> f64 {
    if (((limbs).len() as i64) == 0i64) {
        return 0.0f64;
    }
    if (((limbs).len() as i64) <= 2i64) {
        let mut x: u64 = if (((limbs).len() as i64) == 2i64) {
            ((bbp_rt::idx_nobc(&(limbs)[..], (1i64) as usize)).wrapping_shl((32i64) as u32) | bbp_rt::idx_nobc(&(limbs)[..], (0i64) as usize))
        } else { bbp_rt::idx_nobc(&(limbs)[..], (0i64) as usize) };
        if (x <= 9007199254740992u64) {
            let mut small: i64 = ((x) as i64);
            let mut v: f64 = ((small) as f64);
            return v;
        }
    }
    let mut mant: u64 = 0u64;
    let mut dropped: i64 = 0i64;
    let mut sticky: bool = false;
    let mut k: i64 = (((limbs).len() as i64)).wrapping_sub(1i64);
    while (k >= 0i64) {
        let mut bit: i64 = 31i64;
        while (bit >= 0i64) {
            let mut b: u64 = ((bbp_rt::idx_nobc(&(limbs)[..], (k) as usize)).wrapping_shr((bit) as u32) & 1u64);
            if ((mant).wrapping_shr((63i64) as u32) == 0u64) {
                mant = ((mant).wrapping_shl((1i64) as u32) | b);
            } else {
                dropped = (dropped).wrapping_add(1i64);
                if (b != 0u64) {
                    sticky = true;
                }
            }
            bit = (bit).wrapping_sub(1i64);
        }
        k = (k).wrapping_sub(1i64);
    }
    return round_integer(mant, dropped, sticky);
}

pub fn round_integer(mant: u64, dropped: i64, sticky: bool) -> f64 {
    if (mant == 0u64) {
        return 0.0f64;
    }
    let mut length: i64 = 0i64;
    while ((length < 64i64) && ((mant).wrapping_shr((length) as u32) != 0u64)) {
        length = (length).wrapping_add(1i64);
    }
    let mut shift: i64 = if (length > 53i64) {
        (length).wrapping_sub(53i64)
    } else { 0i64 };
    let mut m: u64 = (mant).wrapping_shr((shift) as u32);
    if (shift > 0i64) {
        let mut rest: u64 = (mant & ((1u64).wrapping_shl((shift) as u32)).wrapping_sub(1u64));
        let mut half: u64 = (1u64).wrapping_shl(((shift).wrapping_sub(1i64)) as u32);
        if ((rest > half) || ((rest == half) && (sticky || ((m & 1u64) == 1u64)))) {
            m = (m).wrapping_add(1u64);
        }
    }
    let mut scale: i64 = (shift).wrapping_add(dropped);
    if (scale > 1023i64) {
        return f64::INFINITY;
    }
    let mut mi: i64 = ((m) as i64);
    let mut v: f64 = ((mi) as f64);
    while ((scale >= 32i64) && (v != f64::INFINITY)) {
        v = (v * 4294967296.0f64);
        scale = (scale).wrapping_sub(32i64);
    }
    while ((scale > 0i64) && (v != f64::INFINITY)) {
        v = (v * 2.0f64);
        scale = (scale).wrapping_sub(1i64);
    }
    return v;
}

pub fn parse_float__u16(t: &[u16]) -> (f64, i64) {
    let mut i: i64 = 0i64;
    let mut negative: bool = false;
    if ((i < ((t).len() as i64)) && ((bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 43u16) || (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u16))) {
        negative = (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u16);
        i = (i).wrapping_add(1i64);
    }
    let infinity: &[u8] = b"Infinity" as &[u8];
    if ((((t).len() as i64)).wrapping_sub(i) >= ((infinity).len() as i64)) {
        let mut same: bool = true;
        for (_i0, &c) in (infinity)[..].iter().enumerate() {
            let j: i64 = _i0 as i64;
            if (t[((i).wrapping_add(j)) as usize] != ((c) as u16)) {
                same = false;
            }
        }
        if same {
            return (if negative {
                f64::NEG_INFINITY
            } else { f64::INFINITY }, (i).wrapping_add(((infinity).len() as i64)));
        }
    }
    let mut state: i64 = 0i64;
    let mut any: bool = false;
    let mut digits: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut fraction: i64 = 0i64;
    let mut dropped: i64 = 0i64;
    let mut sticky: bool = false;
    let mut exponent: i64 = 0i64;
    let mut exponent_negative: bool = false;
    while (i < ((t).len() as i64)) {
        let mut c: u16 = bbp_rt::idx_nobc(&(t)[..], (i) as usize);
        let mut digit: bool = ((c >= 48u16) && (c <= 57u16));
        let mut next: i64 = -1i64;
        if digit {
            next = if (state <= 2i64) {
                2i64
            } else if (state <= 4i64) {
                4i64
            } else { 7i64 };
        } else if (c == 46u16) {
            next = if (state == 0i64) {
                3i64
            } else if (state == 2i64) {
                4i64
            } else { -1i64 };
        } else if ((c == 101u16) || (c == 69u16)) {
            next = if ((state == 2i64) || (state == 4i64)) {
                5i64
            } else { -1i64 };
        } else if ((c == 43u16) || (c == 45u16)) {
            next = if (state == 5i64) {
                6i64
            } else { -1i64 };
        }
        if (next < 0i64) {
            break;
        }
        if (next == 7i64) {
            exponent = crate::gs_std_std::min__i64(((exponent).wrapping_mul(10i64)).wrapping_add((((c).wrapping_sub(48u16)) as i64)), 4000000000i64);
        } else if ((state == 5i64) && (c == 45u16)) {
            exponent_negative = true;
        } else if digit {
            any = true;
            if (next == 4i64) {
                fraction = (fraction).wrapping_add(1i64);
            }
            if ((c != 48u16) || (((digits).len() as i64) > 0i64)) {
                if (((digits).len() as i64) < 1100i64) {
                    { let _pv1 = ((c) as u8); (digits).push(_pv1) };
                } else {
                    dropped = (dropped).wrapping_add(1i64);
                    if (c != 48u16) {
                        sticky = true;
                    }
                }
            }
        }
        state = next;
        i = (i).wrapping_add(1i64);
    }
    let mut read: i64 = crate::gs_std_std::min__i64((i).wrapping_add(1i64), ((t).len() as i64));
    if !(any) {
        return (f64::NAN, read);
    }
    if (((digits).len() as i64) == 0i64) {
        return (if negative {
            -0.0f64
        } else { 0.0f64 }, read);
    }
    let mut shift: i64 = (dropped).wrapping_sub(fraction);
    if (state == 7i64) {
        shift = (shift).wrapping_add(if exponent_negative {
            (exponent).wrapping_neg()
        } else { exponent });
    }
    if sticky {
        (digits).push(49u8);
        shift = (shift).wrapping_sub(1i64);
    }
    (digits).push(101u8);
    { let _out = &mut (digits); bbp_rt::fmt_write(_out, &(shift)); };
    let (mut v, mut ok) = crate::gs_std_std::parse_flt(&mut (digits)[..]);
    if !(ok) {
        return (f64::NAN, read);
    }
    return (if negative {
        (-(v))
    } else { v }, read);
}

pub fn parse_int__u8(t: &[u8], radix_in: i64) -> (f64, i64) {
    let mut i: i64 = 0i64;
    let mut negative: bool = false;
    if ((i < ((t).len() as i64)) && ((bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 43u8) || (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u8))) {
        negative = (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u8);
        i = (i).wrapping_add(1i64);
    }
    let mut radix: i64 = radix_in;
    let mut strip: bool = true;
    if (radix != 0i64) {
        if ((radix < 2i64) || (radix > 36i64)) {
            return (f64::NAN, i);
        }
        if (radix != 16i64) {
            strip = false;
        }
    } else {
        radix = 10i64;
    }
    if (((strip && ((((t).len() as i64)).wrapping_sub(i) >= 2i64)) && (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 48u8)) && ((t[((i).wrapping_add(1i64)) as usize] == 120u8) || (bbp_rt::idx_nobc(&(t)[..], ((i).wrapping_add(1i64)) as usize) == 88u8))) {
        i = (i).wrapping_add(2i64);
        radix = 16i64;
    }
    let mut limbs: bbp_rt::ArenaVec<u64> = bbp_rt::ArenaVec::new();
    let mut any: bool = false;
    let mut r: u64 = ((radix) as u64);
    while (i < ((t).len() as i64)) {
        let mut c: u8 = bbp_rt::idx_nobc(&(t)[..], (i) as usize);
        let mut d: i64 = if ((c >= 48u8) && (c <= 57u8)) {
            (((c).wrapping_sub(48u8)) as i64)
        } else if ((c >= 97u8) && (c <= 122u8)) {
            ((((c).wrapping_sub(97u8)).wrapping_add(10u8)) as i64)
        } else if ((c >= 65u8) && (c <= 90u8)) {
            ((((c).wrapping_sub(65u8)).wrapping_add(10u8)) as i64)
        } else { 99i64 };
        if (d >= radix) {
            break;
        }
        any = true;
        let mut carry: u64 = ((d) as u64);
        for k in 0i64..(((limbs).len() as i64)) {
            carry = (carry).wrapping_add((bbp_rt::idx_nobc(&(limbs)[..], (k) as usize)).wrapping_mul(r));
            { let _ix0 = (k) as usize; let _rhs1 = (carry & 4294967295u64); limbs[_ix0] = _rhs1; }
            carry = (carry).wrapping_shr((32i64) as u32);
        }
        if (carry != 0u64) {
            if (((limbs).len() as i64) == 32i64) {
                return (if negative {
                    f64::NEG_INFINITY
                } else { f64::INFINITY }, (i).wrapping_add(1i64));
            }
            (limbs).push(carry);
        }
        i = (i).wrapping_add(1i64);
    }
    let mut read: i64 = crate::gs_std_std::min__i64((i).wrapping_add(1i64), ((t).len() as i64));
    if !(any) {
        return (f64::NAN, read);
    }
    let mut v: f64 = limbs_value(&(limbs)[..]);
    return (if negative {
        (-(v))
    } else { v }, read);
}

pub fn parse_float__u8(t: &[u8]) -> (f64, i64) {
    let mut i: i64 = 0i64;
    let mut negative: bool = false;
    if ((i < ((t).len() as i64)) && ((bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 43u8) || (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u8))) {
        negative = (bbp_rt::idx_nobc(&(t)[..], (i) as usize) == 45u8);
        i = (i).wrapping_add(1i64);
    }
    let infinity: &[u8] = b"Infinity" as &[u8];
    if ((((t).len() as i64)).wrapping_sub(i) >= ((infinity).len() as i64)) {
        let mut same: bool = true;
        for (_i0, &c) in (infinity)[..].iter().enumerate() {
            let j: i64 = _i0 as i64;
            if (t[((i).wrapping_add(j)) as usize] != c) {
                same = false;
            }
        }
        if same {
            return (if negative {
                f64::NEG_INFINITY
            } else { f64::INFINITY }, (i).wrapping_add(((infinity).len() as i64)));
        }
    }
    let mut state: i64 = 0i64;
    let mut any: bool = false;
    let mut digits: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut fraction: i64 = 0i64;
    let mut dropped: i64 = 0i64;
    let mut sticky: bool = false;
    let mut exponent: i64 = 0i64;
    let mut exponent_negative: bool = false;
    while (i < ((t).len() as i64)) {
        let mut c: u8 = bbp_rt::idx_nobc(&(t)[..], (i) as usize);
        let mut digit: bool = ((c >= 48u8) && (c <= 57u8));
        let mut next: i64 = -1i64;
        if digit {
            next = if (state <= 2i64) {
                2i64
            } else if (state <= 4i64) {
                4i64
            } else { 7i64 };
        } else if (c == 46u8) {
            next = if (state == 0i64) {
                3i64
            } else if (state == 2i64) {
                4i64
            } else { -1i64 };
        } else if ((c == 101u8) || (c == 69u8)) {
            next = if ((state == 2i64) || (state == 4i64)) {
                5i64
            } else { -1i64 };
        } else if ((c == 43u8) || (c == 45u8)) {
            next = if (state == 5i64) {
                6i64
            } else { -1i64 };
        }
        if (next < 0i64) {
            break;
        }
        if (next == 7i64) {
            exponent = crate::gs_std_std::min__i64(((exponent).wrapping_mul(10i64)).wrapping_add((((c).wrapping_sub(48u8)) as i64)), 4000000000i64);
        } else if ((state == 5i64) && (c == 45u8)) {
            exponent_negative = true;
        } else if digit {
            any = true;
            if (next == 4i64) {
                fraction = (fraction).wrapping_add(1i64);
            }
            if ((c != 48u8) || (((digits).len() as i64) > 0i64)) {
                if (((digits).len() as i64) < 1100i64) {
                    (digits).push(c);
                } else {
                    dropped = (dropped).wrapping_add(1i64);
                    if (c != 48u8) {
                        sticky = true;
                    }
                }
            }
        }
        state = next;
        i = (i).wrapping_add(1i64);
    }
    let mut read: i64 = crate::gs_std_std::min__i64((i).wrapping_add(1i64), ((t).len() as i64));
    if !(any) {
        return (f64::NAN, read);
    }
    if (((digits).len() as i64) == 0i64) {
        return (if negative {
            -0.0f64
        } else { 0.0f64 }, read);
    }
    let mut shift: i64 = (dropped).wrapping_sub(fraction);
    if (state == 7i64) {
        shift = (shift).wrapping_add(if exponent_negative {
            (exponent).wrapping_neg()
        } else { exponent });
    }
    if sticky {
        (digits).push(49u8);
        shift = (shift).wrapping_sub(1i64);
    }
    (digits).push(101u8);
    { let _out = &mut (digits); bbp_rt::fmt_write(_out, &(shift)); };
    let (mut v, mut ok) = crate::gs_std_std::parse_flt(&mut (digits)[..]);
    if !(ok) {
        return (f64::NAN, read);
    }
    return (if negative {
        (-(v))
    } else { v }, read);
}

