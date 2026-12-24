// Emitted from crates/big-boy-pants-js/src/integer.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[derive(Clone, PartialEq)]
pub struct Int {
    pub negative: bool,
    pub d: bbp_rt::ArenaVec<u16>,
}
impl Default for Int {
    fn default() -> Self {
        Self {
            negative: false,
            d: bbp_rt::ArenaVec::new(),
        }
    }
}

pub fn format_digits(a: &mut Int, radix: i64, out: &mut bbp_rt::ArenaVec<u8>) {
    if (((a.d).len() as i64) == 0i64) {
        (out).push(48u8);
        return;
    }
    if a.negative {
        (out).push(45u8);
    }
    let mut start: i64 = ((out).len() as i64);
    let alphabet: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz" as &[u8];
    let mut group: i64 = radix;
    let mut width: i64 = 1i64;
    while ((group).wrapping_mul(radix) <= 2147483647i64) {
        group = (group).wrapping_mul(radix);
        width = (width).wrapping_add(1i64);
    }
    while (((a.d).len() as i64) > 0i64) {
        let mut remainder: i64 = divide_word(a, group);
        for j in 0i64..(width) {
            { let _pv0 = alphabet[(bbp_rt::euclid_mod(remainder, radix)) as usize]; (out).push(_pv0) };
            remainder /= radix;
            if ((((a.d).len() as i64) == 0i64) && (remainder == 0i64)) {
                break;
            }
        }
    }
    for i in 0i64..(((((out).len() as i64)).wrapping_sub(start) / 2i64)) {
        let mut other: i64 = ((((out).len() as i64)).wrapping_sub(i)).wrapping_sub(1i64);
        let mut digit: u8 = out[((start).wrapping_add(i)) as usize];
        { let _ix1 = ((start).wrapping_add(i)) as usize; let _rhs2 = out[(other) as usize]; out[_ix1] = _rhs2; }
        out[(other) as usize] = digit;
    }
}

pub fn divide_word(a: &mut Int, divisor: i64) -> i64 {
    let mut carry: i64 = 0i64;
    let mut i: i64 = ((a.d).len() as i64);
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        carry = ((carry).wrapping_mul(65536i64)).wrapping_add(((bbp_rt::idx_nobc(&(a.d)[..], (i) as usize)) as i64));
        { let _ix0 = (i) as usize; let _rhs1 = (((carry / divisor)) as u16); a.d[_ix0] = _rhs1; }
        carry = bbp_rt::euclid_mod(carry, divisor);
    }
    trim(a);
    return carry;
}

pub fn trim(v: &mut Int) {
    while ((((v.d).len() as i64) != 0i64) && (bbp_rt::idx_nobc(&(v.d)[..], ((((v.d).len() as i64)).wrapping_sub(1i64)) as usize) == 0u16)) {
        (v.d).pop_nobc();
    }
    if (((v.d).len() as i64) == 0i64) {
        v.negative = false;
    }
}

pub fn signed(out: &mut Int) {
    if ((((out.d).len() as i64) > 0i64) && ((bbp_rt::idx_nobc(&(out.d)[..], ((((out.d).len() as i64)).wrapping_sub(1i64)) as usize) & 32768u16) != 0u16)) {
        let mut carry: i64 = 1i64;
        for i in 0i64..(((out.d).len() as i64)) {
            let mut x: i64 = ((65535i64).wrapping_sub(((bbp_rt::idx_nobc(&(out.d)[..], (i) as usize)) as i64))).wrapping_add(carry);
            { let _ix0 = (i) as usize; let _rhs1 = (((x & 65535i64)) as u16); out.d[_ix0] = _rhs1; }
            carry = (x).wrapping_shr((16i64) as u32);
        }
        out.negative = true;
    }
    trim(out);
}

pub fn append_digit(a: &mut Int, radix: i64, digit: i64) {
    let mut carry: i64 = digit;
    for i in 0i64..(((a.d).len() as i64)) {
        carry = (carry).wrapping_add((radix).wrapping_mul(((bbp_rt::idx_nobc(&(a.d)[..], (i) as usize)) as i64)));
        { let _ix0 = (i) as usize; let _rhs1 = (((carry & 65535i64)) as u16); a.d[_ix0] = _rhs1; }
        carry = (carry).wrapping_shr((16i64) as u32);
    }
    while (carry != 0i64) {
        { let _pv2 = (((carry & 65535i64)) as u16); (a.d).push(_pv2) };
        carry = (carry).wrapping_shr((16i64) as u32);
    }
}

pub fn twos(a: &Int, i: i64, carry: &mut i64) -> i64 {
    if !(a.negative) {
        return limb(a, i);
    }
    let mut value: i64 = ((65535i64).wrapping_sub(limb(a, i))).wrapping_add((*carry));
    *carry = (value).wrapping_shr((16i64) as u32);
    return (value & 65535i64);
}

#[inline(always)]
pub fn limb(a: &Int, i: i64) -> i64 {
    return if (i < ((a.d).len() as i64)) {
        ((a.d[(i) as usize]) as i64)
    } else { 0i64 };
}

pub fn from_number(out: &mut Int, x: f64) {
    let mut n: f64 = crate::gs_std_math::trunc__f64(crate::gs_std_std::abs__f64(x));
    while (n > 0.0f64) {
        let mut q: f64 = crate::gs_std_math::trunc__f64((n / 65536.0f64));
        { let _pv0 = (((n - (q * 65536.0f64))) as u16); (out.d).push(_pv0) };
        n = q;
    }
    out.negative = ((x < 0.0f64) && (((out.d).len() as i64) > 0i64));
}

pub fn bits(a: &Int) -> i64 {
    if (((a.d).len() as i64) == 0i64) {
        return 0i64;
    }
    let mut n: i64 = ((((a.d).len() as i64)).wrapping_sub(1i64)).wrapping_mul(16i64);
    let mut top: u16 = bbp_rt::idx_nobc(&(a.d)[..], ((((a.d).len() as i64)).wrapping_sub(1i64)) as usize);
    while (top != 0u16) {
        top = (top).wrapping_shr((1i64) as u32);
        n = (n).wrapping_add(1i64);
    }
    return n;
}

pub fn narrow(out: &mut Int, a: &Int, width: i64, unsigned: bool) {
    if (width == 0i64) {
        return;
    }
    let mut n: i64 = ((width).wrapping_add(15i64) / 16i64);
    let mut carry: i64 = 1i64;
    for i in 0i64..(n) {
        { let _pv0 = ((twos(a, i, &mut carry)) as u16); (out.d).push(_pv0) };
    }
    let mut keep: i64 = (bbp_rt::euclid_mod((width).wrapping_sub(1i64), 16i64)).wrapping_add(1i64);
    let mut mask: i64 = ((1i64).wrapping_shl((keep) as u32)).wrapping_sub(1i64);
    let mut last: i64 = (((out.d[((n).wrapping_sub(1i64)) as usize]) as i64) & mask);
    if (!(unsigned) && ((last & (1i64).wrapping_shl(((keep).wrapping_sub(1i64)) as u32)) != 0i64)) {
        last |= (65535i64).wrapping_sub(mask);
    }
    { let _ix1 = ((n).wrapping_sub(1i64)) as usize; let _rhs2 = ((last) as u16); out.d[_ix1] = _rhs2; }
    if unsigned {
        trim(out);
    } else {
        signed(out);
    }
}

pub fn to_number(a: &Int) -> f64 {
    let mut n: i64 = bits(a);
    if (n > 1024i64) {
        return if a.negative {
            f64::NEG_INFINITY
        } else { f64::INFINITY };
    }
    let mut low: i64 = crate::gs_std_std::max__i64(0i64, (n).wrapping_sub(53i64));
    let mut top: i64 = 0i64;
    let mut i: i64 = n;
    while (i > low) {
        i = (i).wrapping_sub(1i64);
        top = ((top).wrapping_mul(2i64)).wrapping_add(bit(a, i));
    }
    if (((low > 0i64) && ({ let _a0 = (low).wrapping_sub(1i64); bit(a, _a0) } != 0i64)) && (((top & 1i64) != 0i64) || { let _a1 = (low).wrapping_sub(1i64); below(a, _a1) })) {
        top = (top).wrapping_add(1i64);
    }
    let mut x: f64 = ((top) as f64);
    for j in 0i64..(low) {
        x *= 2.0f64;
    }
    return if a.negative {
        (-(x))
    } else { x };
}

pub fn bit(a: &Int, i: i64) -> i64 {
    return (({ let _a0 = (i / 16i64); limb(a, _a0) }).wrapping_shr((bbp_rt::euclid_mod(i, 16i64)) as u32) & 1i64);
}

pub fn below(a: &Int, i: i64) -> bool {
    for j in 0i64..(crate::gs_std_std::min__i64(((a.d).len() as i64), (i / 16i64))) {
        if (a.d[(j) as usize] != 0u16) {
            return true;
        }
    }
    return (({ let _a0 = (i / 16i64); limb(a, _a0) } & ((1i64).wrapping_shl((bbp_rt::euclid_mod(i, 16i64)) as u32)).wrapping_sub(1i64)) != 0i64);
}

pub fn compare(a: &Int, b: &Int) -> i64 {
    if (a.negative != b.negative) {
        return if a.negative {
            -1i64
        } else { 1i64 };
    }
    let mut n: i64 = absolute(a, b);
    return if a.negative {
        (n).wrapping_neg()
    } else { n };
}

pub fn absolute(a: &Int, b: &Int) -> i64 {
    if (((a.d).len() as i64) != ((b.d).len() as i64)) {
        return if (((a.d).len() as i64) < ((b.d).len() as i64)) {
            -1i64
        } else { 1i64 };
    }
    let mut i: i64 = ((a.d).len() as i64);
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        if (bbp_rt::idx_nobc(&(a.d)[..], (i) as usize) != bbp_rt::idx_nobc(&(b.d)[..], (i) as usize)) {
            return if (bbp_rt::idx_nobc(&(a.d)[..], (i) as usize) < bbp_rt::idx_nobc(&(b.d)[..], (i) as usize)) {
                -1i64
            } else { 1i64 };
        }
    }
    return 0i64;
}

pub fn add(out: &mut Int, a: &Int, b: &Int, minus: bool) {
    let mut sign: bool = (b.negative != minus);
    if (a.negative == sign) {
        add_abs(out, a, b);
        out.negative = (a.negative && (((out.d).len() as i64) != 0i64));
    } else if (absolute(a, b) >= 0i64) {
        copy(out, a);
        subtract_abs(out, b);
    } else {
        copy(out, b);
        out.negative = sign;
        subtract_abs(out, a);
    }
}

pub fn add_abs(out: &mut Int, a: &Int, b: &Int) {
    let mut carry: i64 = 0i64;
    for i in 0i64..(crate::gs_std_std::max__i64(((a.d).len() as i64), ((b.d).len() as i64))) {
        carry = (carry).wrapping_add((limb(a, i)).wrapping_add(limb(b, i)));
        { let _pv0 = (((carry & 65535i64)) as u16); (out.d).push(_pv0) };
        carry = (carry).wrapping_shr((16i64) as u32);
    }
    if (carry > 0i64) {
        { let _pv1 = ((carry) as u16); (out.d).push(_pv1) };
    }
}

pub fn copy(out: &mut Int, v: &Int) {
    (out.d).clear();
    (out.d).append_slice(&(&(v.d)[..])[..]);
    out.negative = v.negative;
}

pub fn subtract_abs(a: &mut Int, b: &Int) {
    let mut borrow: i64 = 0i64;
    for i in 0i64..(((a.d).len() as i64)) {
        let mut difference: i64 = ((((bbp_rt::idx_nobc(&(a.d)[..], (i) as usize)) as i64)).wrapping_sub(limb(b, i))).wrapping_sub(borrow);
        { let _ix0 = (i) as usize; let _rhs1 = (((difference & 65535i64)) as u16); a.d[_ix0] = _rhs1; }
        borrow = if (difference < 0i64) {
            1i64
        } else { 0i64 };
    }
    trim(a);
}

pub fn multiply(out: &mut Int, a: &Int, b: &Int) {
    if ((((a.d).len() as i64) == 0i64) || (((b.d).len() as i64) == 0i64)) {
        return;
    }
    { let _rn0 = ((((a.d).len() as i64)).wrapping_add(((b.d).len() as i64))) as usize; let _rv1 = 0u16; (out.d).resize_with_val(_rn0, _rv1) };
    for (_i2, &x) in (a.d)[..].iter().enumerate() {
        let i: i64 = _i2 as i64;
        let mut carry: i64 = 0i64;
        for (_i3, &y) in (b.d)[..].iter().enumerate() {
            let j: i64 = _i3 as i64;
            carry = (carry).wrapping_add(((((x) as i64)).wrapping_mul(((y) as i64))).wrapping_add(((out.d[((i).wrapping_add(j)) as usize]) as i64)));
            { let _ix4 = ((i).wrapping_add(j)) as usize; let _rhs5 = (((carry & 65535i64)) as u16); out.d[_ix4] = _rhs5; }
            carry = (carry).wrapping_shr((16i64) as u32);
        }
        { let _ix6 = ((i).wrapping_add(((b.d).len() as i64))) as usize; let _rhs7 = ((carry) as u16); out.d[_ix6] = _rhs7; }
    }
    out.negative = (a.negative != b.negative);
    trim(out);
}

pub fn divide(q: &mut Int, r: &mut Int, a: &Int, b: &Int) {
    if (absolute(a, b) < 0i64) {
        copy(r, a);
        return;
    }
    if (((b.d).len() as i64) == 1i64) {
        copy(q, a);
        let mut rem: i64 = { let _a0 = ((b.d[(0i64) as usize]) as i64); divide_word(q, _a0) };
        if (rem != 0i64) {
            { let _pv1 = ((rem) as u16); (r.d).push(_pv1) };
        }
    } else {
        { let _rn2 = (((a.d).len() as i64)) as usize; let _rv3 = 0u16; (q.d).resize_with_val(_rn2, _rv3) };
        let mut i: i64 = bits(a);
        while (i > 0i64) {
            i = (i).wrapping_sub(1i64);
            { let _a4 = bit(a, i); append_digit(r, 2i64, _a4) };
            if (absolute(&*(r), b) >= 0i64) {
                subtract_abs(r, b);
                q.d[((i / 16i64)) as usize] |= (((1i64).wrapping_shl((bbp_rt::euclid_mod(i, 16i64)) as u32)) as u16);
            }
        }
        trim(q);
    }
    q.negative = ((((q.d).len() as i64) != 0i64) && (a.negative != b.negative));
    r.negative = ((((r.d).len() as i64) != 0i64) && a.negative);
}

pub fn count(a: &Int, bound: i64) -> i64 {
    if (((a.d).len() as i64) > 3i64) {
        return bound;
    }
    let mut n: i64 = 0i64;
    let mut i: i64 = ((a.d).len() as i64);
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        n = ((n).wrapping_mul(65536i64)).wrapping_add(((bbp_rt::idx_nobc(&(a.d)[..], (i) as usize)) as i64));
    }
    return crate::gs_std_std::min__i64(n, bound);
}

pub fn shift(out: &mut Int, a: &Int, n: i64, left: bool) {
    if (((a.d).len() as i64) == 0i64) {
        return;
    }
    let mut words: i64 = (n / 16i64);
    let mut rest: i64 = bbp_rt::euclid_mod(n, 16i64);
    if left {
        (out.d).resize_with_val((words) as usize, 0u16);
        let mut carry: i64 = 0i64;
        {
            let mut _fi0: usize = 0;
            while _fi0 < (a.d).len() {
                let _cur1 = _fi0; _fi0 += 1;
                let digit: u16 = (a.d)[_cur1];
                carry |= (((digit) as i64)).wrapping_shl((rest) as u32);
                { let _pv2 = (((carry & 65535i64)) as u16); (out.d).push(_pv2) };
                carry = (carry).wrapping_shr((16i64) as u32);
            }
        }
        if (carry != 0i64) {
            { let _pv3 = ((carry) as u16); (out.d).push(_pv3) };
        }
    } else {
        if (words < ((a.d).len() as i64)) {
            for i in (words)..(((a.d).len() as i64)) {
                let mut current: i64 = ((limb(a, i)).wrapping_shr((rest) as u32) | ({ let _a4 = (i).wrapping_add(1i64); limb(a, _a4) }).wrapping_shl(((16i64).wrapping_sub(rest)) as u32));
                { let _pv5 = (((current & 65535i64)) as u16); (out.d).push(_pv5) };
            }
            trim(out);
        }
        if (a.negative && below(a, n)) {
            append_digit(out, 1i64, 1i64);
        }
    }
    out.negative = (a.negative && (((out.d).len() as i64) > 0i64));
}

pub fn bitwise(out: &mut Int, a: &Int, b: &Int, op: i64) {
    let mut left: i64 = 1i64;
    let mut right: i64 = 1i64;
    for i in 0i64..((crate::gs_std_std::max__i64(((a.d).len() as i64), ((b.d).len() as i64))).wrapping_add(1i64)) {
        let mut x: i64 = twos(a, i, &mut left);
        let mut y: i64 = twos(b, i, &mut right);
        let mut digit: i64 = match op {
            63i64 => (x & y),
            64i64 => (x | y),
            65i64 => (x ^ y),
            _ => (65535i64).wrapping_sub(x),
        };
        { let _pv0 = ((digit) as u16); (out.d).push(_pv0) };
    }
    signed(out);
}

