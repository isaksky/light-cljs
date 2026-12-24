//! `#![no_std]` Goose `format(...)`, `str(...)`, and `print(...)` formatting.
//!
//! Includes a pure `#![no_std]` port of Goose's Burger-Dybvig shortest-digit
//! float algorithm (`gs_float_digits` / `gs_fmt_float` / `gs_f64_digits`) so
//! both `Number.prototype.toString` and `GooseDisplay` for `f32`/`f64` match
//! Goose's exact round-ties-to-even digits and float formatting.

use crate::arena::ArenaVec;
use crate::inline_vec::InlineVec;
use core::fmt::Write as _;

struct ArenaFmt<'a>(&'a mut ArenaVec<u8>);

impl core::fmt::Write for ArenaFmt<'_> {
    #[inline]
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.0.append_slice(s.as_bytes());
        Ok(())
    }
}

pub trait GooseDisplay {
    fn write_goose(&self, out: &mut ArenaVec<u8>);
}

#[inline]
pub fn fmt_write<T: GooseDisplay + ?Sized>(out: &mut ArenaVec<u8>, val: &T) {
    val.write_goose(out);
}

impl<T: GooseDisplay + ?Sized> GooseDisplay for &T {
    #[inline]
    fn write_goose(&self, out: &mut ArenaVec<u8>) {
        (**self).write_goose(out);
    }
}

impl<T: GooseDisplay + ?Sized> GooseDisplay for &mut T {
    #[inline]
    fn write_goose(&self, out: &mut ArenaVec<u8>) {
        (**self).write_goose(out);
    }
}

impl GooseDisplay for [u8] {
    #[inline]
    fn write_goose(&self, out: &mut ArenaVec<u8>) {
        out.append_slice(self);
    }
}

impl<const N: usize> GooseDisplay for [u8; N] {
    #[inline]
    fn write_goose(&self, out: &mut ArenaVec<u8>) {
        out.append_slice(self);
    }
}

impl GooseDisplay for ArenaVec<u8> {
    #[inline]
    fn write_goose(&self, out: &mut ArenaVec<u8>) {
        out.append_slice(self.as_slice());
    }
}

impl<const N: usize> GooseDisplay for InlineVec<u8, N> {
    #[inline]
    fn write_goose(&self, out: &mut ArenaVec<u8>) {
        out.append_slice(self.as_slice());
    }
}

impl GooseDisplay for str {
    #[inline]
    fn write_goose(&self, out: &mut ArenaVec<u8>) {
        out.append_slice(self.as_bytes());
    }
}

impl GooseDisplay for bool {
    #[inline]
    fn write_goose(&self, out: &mut ArenaVec<u8>) {
        out.append_slice(if *self { b"true" } else { b"false" });
    }
}

macro_rules! impl_display_fmt {
    ($($t:ty),*) => {
        $(
            impl GooseDisplay for $t {
                #[inline]
                fn write_goose(&self, out: &mut ArenaVec<u8>) {
                    let _ = write!(ArenaFmt(out), "{}", self);
                }
            }
        )*
    };
}

impl_display_fmt!(i8, i16, i32, i64, u8, u16, u32, u64);

// ---- Burger-Dybvig shortest float digits & Goose float formatting --------

#[derive(Clone, Copy)]
struct Big {
    n: usize,
    d: [u32; 36],
}

impl Big {
    #[inline]
    fn zero() -> Self {
        Self { n: 0, d: [0u32; 36] }
    }

    #[inline]
    fn set(&mut self, v: u64, sh: i32) {
        let w = (sh >> 5) as usize;
        let b = (sh & 31) as u32;
        let lo = v << b;
        let hi = if b != 0 { v >> (64 - b) } else { 0 };
        for i in 0..w {
            self.d[i] = 0;
        }
        self.d[w] = lo as u32;
        self.d[w + 1] = (lo >> 32) as u32;
        self.d[w + 2] = hi as u32;
        let mut n = w + 3;
        while n > 0 && self.d[n - 1] == 0 {
            n -= 1;
        }
        self.n = n;
    }

    #[inline]
    fn mul(&mut self, m: u32) {
        let mut c: u64 = 0;
        let m64 = m as u64;
        for i in 0..self.n {
            c += (self.d[i] as u64) * m64;
            self.d[i] = c as u32;
            c >>= 32;
        }
        if c != 0 {
            self.d[self.n] = c as u32;
            self.n += 1;
        }
    }

    #[inline]
    fn mul_pow10(&mut self, mut k: i32) {
        while k >= 9 {
            self.mul(1_000_000_000u32);
            k -= 9;
        }
        while k > 0 {
            self.mul(10);
            k -= 1;
        }
    }

    #[inline]
    fn cmp(&self, b: &Self) -> i32 {
        if self.n != b.n {
            return if self.n < b.n { -1 } else { 1 };
        }
        let mut i = self.n;
        while i > 0 {
            i -= 1;
            if self.d[i] != b.d[i] {
                return if self.d[i] < b.d[i] { -1 } else { 1 };
            }
        }
        0
    }

    #[inline]
    fn add_into(t: &mut Self, a: &Self, b: &Self) {
        let n = if a.n > b.n { a.n } else { b.n };
        let mut c: u64 = 0;
        for i in 0..n {
            let av = if i < a.n { a.d[i] as u64 } else { 0 };
            let bv = if i < b.n { b.d[i] as u64 } else { 0 };
            c += av + bv;
            t.d[i] = c as u32;
            c >>= 32;
        }
        t.n = n;
        if c != 0 {
            t.d[t.n] = c as u32;
            t.n += 1;
        }
    }

    #[inline]
    fn sub(&mut self, b: &Self) {
        let mut borrow: u64 = 0;
        for i in 0..self.n {
            let bv = if i < b.n { b.d[i] as u64 } else { 0 };
            let x = (self.d[i] as u64).wrapping_sub(bv).wrapping_sub(borrow);
            self.d[i] = x as u32;
            borrow = x >> 63;
        }
        while self.n > 0 && self.d[self.n - 1] == 0 {
            self.n -= 1;
        }
    }
}

fn float_digits(f: u64, e: i32, bits: u32, emin: i32, dig: &mut [u8; 20]) -> (usize, i32) {
    let mut r = Big::zero();
    let mut s = Big::zero();
    let mut mp = Big::zero();
    let mut mlo = Big::zero();
    let mut t = Big::zero();

    let even = (f & 1) == 0;
    let asym = f == (1u64 << (bits - 1)) && e > emin;
    let asym_i = if asym { 1 } else { 0 };
    let up = if e > 0 { e } else { 0 };
    let mut lg = e - 1;
    let mut n = 0usize;

    r.set(f, up + 1 + asym_i);
    s.set(1, up - e + 1 + asym_i);
    mp.set(1, up + asym_i);
    mlo.set(1, up);

    let mut g = f;
    while g != 0 {
        lg += 1;
        g >>= 1;
    }
    let mut k = if lg > 0 {
        ((lg * 78913) >> 18) + 1
    } else {
        -((-lg * 78913) >> 18)
    };
    if k >= 0 {
        s.mul_pow10(k);
    } else {
        r.mul_pow10(-k);
        mp.mul_pow10(-k);
        if asym {
            mlo.mul_pow10(-k);
        }
    }
    Big::add_into(&mut t, &r, &mp);
    let c = t.cmp(&s);
    if if even { c >= 0 } else { c > 0 } {
        s.mul(10);
        k += 1;
    }
    loop {
        let mut d: u8 = 0;
        r.mul(10);
        mp.mul(10);
        if asym {
            mlo.mul(10);
        }
        while r.cmp(&s) >= 0 {
            r.sub(&s);
            d += 1;
        }
        let mm = if asym { &mlo } else { &mp };
        let c_lo = r.cmp(mm);
        let low = if even { c_lo <= 0 } else { c_lo < 0 };
        Big::add_into(&mut t, &r, &mp);
        let c_hi = t.cmp(&s);
        let mut high = if even { c_hi >= 0 } else { c_hi > 0 };
        if !low && !high {
            dig[n] = b'0' + d;
            n += 1;
            continue;
        }
        if low && high {
            Big::add_into(&mut t, &r, &r);
            let c_mid = t.cmp(&s);
            high = c_mid > 0 || (c_mid == 0 && (d & 1) != 0);
        }
        dig[n] = b'0' + d + (if high { 1 } else { 0 });
        n += 1;
        return (n, k);
    }
}

/// Exact `#![no_std]` equivalent of Goose `gs_f64_digits`.
pub fn f64_digits(x: f64, out: &mut [u8], point: &mut i64) -> i64 {
    if !x.is_finite() || x == 0.0 {
        return 0;
    }
    let b = x.to_bits();
    let bexp = ((b >> 52) & 0x7FF) as i32;
    let frac = b & ((1u64 << 52) - 1);
    let mut buf = [0u8; 20];
    let f = if bexp != 0 { frac | (1u64 << 52) } else { frac };
    let e = (if bexp != 0 { bexp - 1 } else { 0 }) - 1074;
    let (mut n, k) = float_digits(f, e, 53, -1074, &mut buf);
    if n > out.len() {
        n = out.len();
    }
    out[..n].copy_from_slice(&buf[..n]);
    *point = k as i64;
    n as i64
}

fn fmt_float(out: &mut ArenaVec<u8>, neg: bool, frac: u64, bexp: i32, bits: u32, emin: i32) {
    if neg {
        out.push(b'-');
    }
    if frac == 0 && bexp == 0 {
        out.append_slice(b"0.0");
        return;
    }
    let mut dig = [0u8; 20];
    let f = if bexp != 0 { frac | (1u64 << (bits - 1)) } else { frac };
    let e = (if bexp != 0 { bexp - 1 } else { 0 }) + emin;
    let (n, k) = float_digits(f, e, bits, emin, &mut dig);
    let x = k - 1;
    let max_exp = if (n as i32) > 15 { n as i32 } else { 15 };
    if x < -4 || x >= max_exp {
        out.push(dig[0]);
        if n > 1 {
            out.push(b'.');
            out.append_slice(&dig[1..n]);
        }
        out.push(b'e');
        let ax = if x < 0 {
            out.push(b'-');
            -x
        } else {
            out.push(b'+');
            x
        };
        if ax >= 100 {
            out.push(b'0' + (ax / 100) as u8);
        }
        out.push(b'0' + ((ax / 10) % 10) as u8);
        out.push(b'0' + (ax % 10) as u8);
    } else if x < 0 {
        out.append_slice(b"0.");
        for _ in 0..(-1 - x) {
            out.push(b'0');
        }
        out.append_slice(&dig[..n]);
    } else {
        let mut i = 0i32;
        while (i as usize) < n || i <= x {
            if i == x + 1 {
                out.push(b'.');
            }
            out.push(if (i as usize) < n { dig[i as usize] } else { b'0' });
            i += 1;
        }
        if (n as i32) <= x + 1 {
            out.append_slice(b".0");
        }
    }
}

impl GooseDisplay for f64 {
    #[inline]
    fn write_goose(&self, out: &mut ArenaVec<u8>) {
        let v = *self;
        if v.is_nan() {
            out.append_slice(b"nan");
            return;
        }
        if v.is_infinite() {
            out.append_slice(if v > 0.0 { b"inf" } else { b"-inf" });
            return;
        }
        let b = v.to_bits();
        fmt_float(
            out,
            (b >> 63) != 0,
            b & ((1u64 << 52) - 1),
            ((b >> 52) & 0x7FF) as i32,
            53,
            -1074,
        );
    }
}

impl GooseDisplay for f32 {
    #[inline]
    fn write_goose(&self, out: &mut ArenaVec<u8>) {
        let v = *self;
        if v.is_nan() {
            out.append_slice(b"nan");
            return;
        }
        if v.is_infinite() {
            out.append_slice(if v > 0.0 { b"inf" } else { b"-inf" });
            return;
        }
        let b = v.to_bits() as u64;
        fmt_float(
            out,
            (b >> 31) != 0,
            b & 0x7FFFFF,
            ((b >> 23) & 0xFF) as i32,
            24,
            -149,
        );
    }
}
