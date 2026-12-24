// Emitted from crates/big-boy-pants-js/src/date_strings.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct DateInput {
    pub value: crate::value::Value,
    pub i: i64,
    pub end: i64,
}
unsafe impl bbp_rt::Pod for DateInput {}
impl Default for DateInput {
    fn default() -> Self {
        Self {
            value: crate::value::Value::default(),
            i: 0i64,
            end: 0i64,
        }
    }
}

pub fn date_text(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, time: f64) -> crate::value::Value {
    let (mut valid, mut f) = crate::date::date_fields(time);
    if !(valid) {
        return crate::source_vm::text(job.heap, b"Invalid Date" as &[u8]);
    }
    let mut utc: bool = (b == crate::realm::Builtin::DatePrototypeToUTCString);
    let days: &[u8] = b"SunMonTueWedThuFriSat" as &[u8];
    let months: &[u8] = b"JanFebMarAprMayJunJulAugSepOctNovDec" as &[u8];
    let mut out: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    if (b != crate::realm::Builtin::DatePrototypeToTimeString) {
        (out).append_slice(&(&(days)[((3i64).wrapping_mul(f.weekday)) as usize..(((3i64).wrapping_mul(f.weekday)).wrapping_add(3i64)) as usize])[..]);
        if utc {
            (out).push(44u8);
        }
        (out).push(32u8);
        if utc {
            { let _a0 = f.date; crate::date::append_padded(&mut out, _a0, 2i64) };
            (out).push(32u8);
        }
        (out).append_slice(&(&(months)[((3i64).wrapping_mul(f.month)) as usize..(((3i64).wrapping_mul(f.month)).wrapping_add(3i64)) as usize])[..]);
        (out).push(32u8);
        if !(utc) {
            { let _a1 = f.date; crate::date::append_padded(&mut out, _a1, 2i64) };
            (out).push(32u8);
        }
        if (f.year < 0i64) {
            (out).push(45u8);
        }
        { let _a2 = crate::gs_std_std::abs__i64(f.year); crate::date::append_padded(&mut out, _a2, 4i64) };
    }
    if (b != crate::realm::Builtin::DatePrototypeToDateString) {
        if (((out).len() as i64) > 0i64) {
            (out).push(32u8);
        }
        { let _a3 = f.hours; crate::date::append_padded(&mut out, _a3, 2i64) };
        (out).push(58u8);
        { let _a4 = f.minutes; crate::date::append_padded(&mut out, _a4, 2i64) };
        (out).push(58u8);
        { let _a5 = f.seconds; crate::date::append_padded(&mut out, _a5, 2i64) };
        (out).append_slice(&(b" GMT" as &[u8])[..]);
        if !(utc) {
            (out).append_slice(&(b"+0000 (Coordinated Universal Time)" as &[u8])[..]);
        }
    }
    if !({ let _a6 = ((out).len() as i64); crate::source_vm::charge(job.heap, _a6) }) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::text(job.heap, &(out)[..]);
}

pub fn parse_date(h: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> f64 {
    let mut nan: f64 = crate::date::date_nan();
    let mut n: i64 = crate::source_vm::str_len(&*(h), v);
    if !(crate::source_vm::charge(h, n)) {
        return nan;
    }
    let mut s: DateInput = DateInput { value: v, i: 0i64, end: n, };
    while ((s.i < s.end) && crate::source_vm::str_white_space({ let _a0 = s.i; crate::source_vm::unit(&*(h), v, _a0) })) {
        s.i = (s.i).wrapping_add(1i64);
    }
    while ((s.i < s.end) && crate::source_vm::str_white_space({ let _a1 = (s.end).wrapping_sub(1i64); crate::source_vm::unit(&*(h), v, _a1) })) {
        s.end = (s.end).wrapping_sub(1i64);
    }
    let mut year: i64 = 0i64;
    let mut month: i64 = 1i64;
    let mut day: i64 = 1i64;
    let mut spelled: bool = date_weekday(&*(h), &mut s);
    if spelled {
        let mut utc: bool = date_take(&*(h), &mut s, 44i64);
        if !(date_take(&*(h), &mut s, 32i64)) {
            return nan;
        }
        if utc {
            day = date_number(&*(h), &mut s, 1i64, 2i64);
            if !(date_take(&*(h), &mut s, 32i64)) {
                return nan;
            }
            month = date_month(&*(h), &mut s);
        } else {
            month = date_month(&*(h), &mut s);
            if !(date_take(&*(h), &mut s, 32i64)) {
                return nan;
            }
            day = date_number(&*(h), &mut s, 1i64, 2i64);
        }
        if !(date_take(&*(h), &mut s, 32i64)) {
            return nan;
        }
        let mut negative: bool = date_take(&*(h), &mut s, 45i64);
        year = date_number(&*(h), &mut s, 4i64, 6i64);
        if (year < 0i64) {
            return nan;
        }
        if negative {
            year = (year).wrapping_neg();
        }
    } else {
        let mut negative: bool = date_take(&*(h), &mut s, 45i64);
        let mut width: i64 = if (negative || date_take(&*(h), &mut s, 43i64)) {
            6i64
        } else { 4i64 };
        year = date_number(&*(h), &mut s, width, width);
        if ((year < 0i64) || (negative && (year == 0i64))) {
            return nan;
        }
        if negative {
            year = (year).wrapping_neg();
        }
        if date_take(&*(h), &mut s, 45i64) {
            month = date_number(&*(h), &mut s, 2i64, 2i64);
            if date_take(&*(h), &mut s, 45i64) {
                day = date_number(&*(h), &mut s, 2i64, 2i64);
            }
        }
    }
    if ((((month < 1i64) || (month > 12i64)) || (day < 1i64)) || (day > 31i64)) {
        return nan;
    }
    let mut hour: i64 = 0i64;
    let mut minute: i64 = 0i64;
    let mut second: i64 = 0i64;
    let mut ms: i64 = 0i64;
    let mut zone: i64 = 0i64;
    if (date_take(&*(h), &mut s, 32i64) || (!(spelled) && date_word(&*(h), &mut s, b"T" as &[u8]))) {
        hour = date_number(&*(h), &mut s, 2i64, 2i64);
        if (((hour < 0i64) || (hour > 24i64)) || !(date_take(&*(h), &mut s, 58i64))) {
            return nan;
        }
        minute = date_number(&*(h), &mut s, 2i64, 2i64);
        if ((minute < 0i64) || (minute > 59i64)) {
            return nan;
        }
        if date_take(&*(h), &mut s, 58i64) {
            second = date_number(&*(h), &mut s, 2i64, 2i64);
            if ((second < 0i64) || (second > 59i64)) {
                return nan;
            }
            if date_take(&*(h), &mut s, 46i64) {
                if !(date_digit({ let _a2: DateInput = *(&s); date_peek(&*(h), &_a2) })) {
                    return nan;
                }
                let mut scale: i64 = 100i64;
                while date_digit({ let _a3: DateInput = *(&s); date_peek(&*(h), &_a3) }) {
                    let mut digit: i64 = ({ let _a4: DateInput = *(&s); date_peek(&*(h), &_a4) }).wrapping_sub(48i64);
                    if ((hour == 24i64) && (digit != 0i64)) {
                        return nan;
                    }
                    ms = (ms).wrapping_add((digit).wrapping_mul(scale));
                    scale /= 10i64;
                    s.i = (s.i).wrapping_add(1i64);
                }
            }
        }
        if ((hour == 24i64) && ((minute != 0i64) || (second != 0i64))) {
            return nan;
        }
        if (spelled && !(date_word(&*(h), &mut s, b" GMT" as &[u8]))) {
            return nan;
        }
        let mut west: bool = date_take(&*(h), &mut s, 45i64);
        if (west || date_take(&*(h), &mut s, 43i64)) {
            let mut zh: i64 = date_number(&*(h), &mut s, 2i64, 2i64);
            date_take(&*(h), &mut s, 58i64);
            let mut zm: i64 = date_number(&*(h), &mut s, 2i64, 2i64);
            if ((((zh < 0i64) || (zh > 23i64)) || (zm < 0i64)) || (zm > 59i64)) {
                return nan;
            }
            zone = (((zh).wrapping_mul(60i64)).wrapping_add(zm)).wrapping_mul(if west {
                -1i64
            } else { 1i64 });
        } else if !(spelled) {
            date_word(&*(h), &mut s, b"Z" as &[u8]);
        }
        if spelled {
            date_word(&*(h), &mut s, b" (Coordinated Universal Time)" as &[u8]);
        }
    } else if !(spelled) {
        date_word(&*(h), &mut s, b"Z" as &[u8]);
    }
    if (s.i != s.end) {
        return nan;
    }
    let (mut days, mut exact) = crate::date::make_day(((year) as f64), (((month).wrapping_sub(1i64)) as f64), ((day) as f64));
    if !(exact) {
        return nan;
    }
    return crate::date::time_clip(crate::date::make_date(days, crate::date::make_time(((hour) as f64), (((minute).wrapping_sub(zone)) as f64), ((second) as f64), ((ms) as f64))));
}

pub fn date_weekday(h: &crate::source_vm::Heap, s: &mut DateInput) -> bool {
    let names: &[u8] = b"SunMonTueWedThuFriSat" as &[u8];
    for i in 0i64..(7i64) {
        if date_word(h, s, &(names)[((3i64).wrapping_mul(i)) as usize..(((3i64).wrapping_mul(i)).wrapping_add(3i64)) as usize]) {
            return true;
        }
    }
    return false;
}

pub fn date_word(h: &crate::source_vm::Heap, s: &mut DateInput, word: &[u8]) -> bool {
    if ((s.end).wrapping_sub(s.i) < ((word).len() as i64)) {
        return false;
    }
    for (_i0, &c) in (word)[..].iter().enumerate() {
        let j: i64 = _i0 as i64;
        let mut code: u16 = { let _a1 = s.value; let _a2 = (s.i).wrapping_add(j); crate::source_vm::unit(h, _a1, _a2) };
        if ((code != ((c) as u16)) && !(((((c >= 65u8) && (c <= 90u8)) && (code == (((c).wrapping_add(32u8)) as u16))) || (((c >= 97u8) && (c <= 122u8)) && (code == (((c).wrapping_sub(32u8)) as u16)))))) {
            return false;
        }
    }
    s.i = (s.i).wrapping_add(((word).len() as i64));
    return true;
}

pub fn date_take(h: &crate::source_vm::Heap, s: &mut DateInput, c: i64) -> bool {
    if (date_peek(h, &*(s)) != c) {
        return false;
    }
    s.i = (s.i).wrapping_add(1i64);
    return true;
}

#[inline(always)]
pub fn date_peek(h: &crate::source_vm::Heap, s: &DateInput) -> i64 {
    return if (s.i < s.end) {
        (({ let _a0 = s.value; let _a1 = s.i; crate::source_vm::unit(h, _a0, _a1) }) as i64)
    } else { -1i64 };
}

pub fn date_number(h: &crate::source_vm::Heap, s: &mut DateInput, min_digits: i64, max_digits: i64) -> i64 {
    let mut result: i64 = 0i64;
    for i in 0i64..(max_digits) {
        let mut c: i64 = date_peek(h, &*(s));
        if !(date_digit(c)) {
            return if (i >= min_digits) {
                result
            } else { -1i64 };
        }
        result = (((result).wrapping_mul(10i64)).wrapping_add(c)).wrapping_sub(48i64);
        s.i = (s.i).wrapping_add(1i64);
    }
    return result;
}

#[inline(always)]
pub const fn date_digit(c: i64) -> bool {
    return ((c >= 48i64) && (c <= 57i64));
}

pub fn date_month(h: &crate::source_vm::Heap, s: &mut DateInput) -> i64 {
    let months: &[u8] = b"JanFebMarAprMayJunJulAugSepOctNovDec" as &[u8];
    for i in 0i64..(12i64) {
        if date_word(h, s, &(months)[((3i64).wrapping_mul(i)) as usize..(((3i64).wrapping_mul(i)).wrapping_add(3i64)) as usize]) {
            return (i).wrapping_add(1i64);
        }
    }
    return -1i64;
}

