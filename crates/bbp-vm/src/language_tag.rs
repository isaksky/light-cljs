// Emitted from crates/big-boy-pants-js/src/language_tag.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn language_subtag(units: &[u16]) -> i64 {
    if ((((units).len() as i64) == 0i64) || (((units).len() as i64) >= 512i64)) {
        return -1i64;
    }
    let mut text: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    for &u in (units)[..].iter() {
        if (u >= 128u16) {
            return -1i64;
        }
        { let _pv0 = if ((u >= 65u16) && (u <= 90u16)) {
            (((u).wrapping_add(32u16)) as u8)
        } else { ((u) as u8) }; (text).push(_pv0) };
    }
    let mut starts: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut ends: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut begin: i64 = 0i64;
    for (_i1, &c) in (text)[..].iter().enumerate() {
        let i: i64 = _i1 as i64;
        if (c == 45u8) {
            (starts).push(begin);
            (ends).push(i);
            begin = (i).wrapping_add(1i64);
        }
    }
    (starts).push(begin);
    { let _pv2 = ((text).len() as i64); (ends).push(_pv2) };
    let mut n: i64 = ((starts).len() as i64);
    if (n >= 64i64) {
        return -1i64;
    }
    for k in 0i64..(n) {
        if (ends[(k) as usize] == bbp_rt::idx_nobc(&(starts)[..], (k) as usize)) {
            return -1i64;
        }
    }
    let mut i: i64 = base_end(&(text)[..], &(starts)[..], &(ends)[..], 0i64, n);
    if (i < 0i64) {
        return -1i64;
    }
    let mut seen: u64 = 0u64;
    while (i < n) {
        let mut singleton: &mut [u8] = &mut (text)[(bbp_rt::idx_nobc(&(starts)[..], (i) as usize)) as usize..(ends[(i) as usize]) as usize];
        if ((((singleton).len() as i64) != 1i64) || !(alnum(&*(singleton)))) {
            return -1i64;
        }
        let mut c: u8 = bbp_rt::idx_nobc(&(singleton)[..], (0i64) as usize);
        let mut shift: i64 = if digit(c) {
            ((((c).wrapping_sub(48u8)).wrapping_add(26u8)) as i64)
        } else { (((c).wrapping_sub(97u8)) as i64) };
        let mut bit: u64 = (1u64).wrapping_shl((shift) as u32);
        if ((seen & bit) != 0u64) {
            return -1i64;
        }
        seen = (seen | bit);
        i = (i).wrapping_add(1i64);
        let mut start: i64 = i;
        if (c == 120u8) {
            if (i == n) {
                return -1i64;
            }
            for k in (i)..(n) {
                if (((ends[(k) as usize]).wrapping_sub(bbp_rt::idx_nobc(&(starts)[..], (k) as usize)) > 8i64) || !(alnum(&(text)[(bbp_rt::idx_nobc(&(starts)[..], (k) as usize)) as usize..(bbp_rt::idx_nobc(&(ends)[..], (k) as usize)) as usize]))) {
                    return -1i64;
                }
            }
            return bbp_rt::idx_nobc(&(ends)[..], (0i64) as usize);
        }
        while ((i < n) && ((ends[(i) as usize]).wrapping_sub(bbp_rt::idx_nobc(&(starts)[..], (i) as usize)) != 1i64)) {
            i = (i).wrapping_add(1i64);
        }
        if (start == i) {
            return -1i64;
        }
        if (c == 117u8) {
            if !(unicode_extension(&(text)[..], &(starts)[..], &(ends)[..], start, i)) {
                return -1i64;
            }
        } else {
            for k in (start)..(i) {
                let mut len: i64 = (ends[(k) as usize]).wrapping_sub(starts[(k) as usize]);
                if (((len < 2i64) || (len > 8i64)) || !(alnum(&(text)[(bbp_rt::idx_nobc(&(starts)[..], (k) as usize)) as usize..(bbp_rt::idx_nobc(&(ends)[..], (k) as usize)) as usize]))) {
                    return -1i64;
                }
            }
            if ((c == 116u8) && !(transform_extension(&(text)[..], &(starts)[..], &(ends)[..], start, i))) {
                return -1i64;
            }
        }
    }
    return bbp_rt::idx_nobc(&(ends)[..], (0i64) as usize);
}

pub fn base_end(text: &[u8], starts: &[i64], ends: &[i64], from: i64, to: i64) -> i64 {
    if !(language(&(text)[(starts[(from) as usize]) as usize..(ends[(from) as usize]) as usize])) {
        return -1i64;
    }
    let mut i: i64 = (from).wrapping_add(1i64);
    if ((i < to) && script(&(text)[(starts[(i) as usize]) as usize..(ends[(i) as usize]) as usize])) {
        i = (i).wrapping_add(1i64);
    }
    if ((i < to) && region(&(text)[(starts[(i) as usize]) as usize..(ends[(i) as usize]) as usize])) {
        i = (i).wrapping_add(1i64);
    }
    let mut variants: i64 = i;
    while ((i < to) && ((ends[(i) as usize]).wrapping_sub(starts[(i) as usize]) != 1i64)) {
        let v: &[u8] = &(text)[(starts[(i) as usize]) as usize..(ends[(i) as usize]) as usize];
        if !(variant(v)) {
            return -1i64;
        }
        for k in (variants)..(i) {
            if same(&(text)[(bbp_rt::idx_nobc(&(starts)[..], (k) as usize)) as usize..(bbp_rt::idx_nobc(&(ends)[..], (k) as usize)) as usize], v) {
                return -1i64;
            }
        }
        i = (i).wrapping_add(1i64);
    }
    return i;
}

pub fn language(s: &[u8]) -> bool {
    return ((((((s).len() as i64) >= 2i64) && (((s).len() as i64) <= 3i64)) || ((((s).len() as i64) >= 5i64) && (((s).len() as i64) <= 8i64))) && alpha(s));
}

pub fn alpha(s: &[u8]) -> bool {
    for &c in (s)[..].iter() {
        if !(letter(c)) {
            return false;
        }
    }
    return true;
}

#[inline(always)]
pub const fn letter(c: u8) -> bool {
    return ((c >= 97u8) && (c <= 122u8));
}

pub fn script(s: &[u8]) -> bool {
    return ((((s).len() as i64) == 4i64) && alpha(s));
}

pub fn region(s: &[u8]) -> bool {
    if (((s).len() as i64) == 2i64) {
        return alpha(s);
    }
    if (((s).len() as i64) != 3i64) {
        return false;
    }
    for &c in (s)[..].iter() {
        if !(digit(c)) {
            return false;
        }
    }
    return true;
}

#[inline(always)]
pub const fn digit(c: u8) -> bool {
    return ((c >= 48u8) && (c <= 57u8));
}

pub fn variant(s: &[u8]) -> bool {
    return (alnum(s) && (((((s).len() as i64) >= 5i64) && (((s).len() as i64) <= 8i64)) || ((((s).len() as i64) == 4i64) && digit(bbp_rt::idx_nobc(&(s)[..], (0i64) as usize)))));
}

pub fn alnum(s: &[u8]) -> bool {
    for &c in (s)[..].iter() {
        if (!(letter(c)) && !(digit(c))) {
            return false;
        }
    }
    return true;
}

pub fn same(a: &[u8], b: &[u8]) -> bool {
    if (((a).len() as i64) != ((b).len() as i64)) {
        return false;
    }
    for (_i0, &c) in (a)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if (c != bbp_rt::idx_nobc(&(b)[..], (i) as usize)) {
            return false;
        }
    }
    return true;
}

pub fn unicode_extension(text: &[u8], starts: &[i64], ends: &[i64], from: i64, to: i64) -> bool {
    let mut j: i64 = from;
    while ((j < to) && ((ends[(j) as usize]).wrapping_sub(starts[(j) as usize]) != 2i64)) {
        if !(unicode_type(&(text)[(starts[(j) as usize]) as usize..(ends[(j) as usize]) as usize])) {
            return false;
        }
        j = (j).wrapping_add(1i64);
    }
    while (j < to) {
        let key: &[u8] = &(text)[(starts[(j) as usize]) as usize..(ends[(j) as usize]) as usize];
        if (!(alnum(key)) || !(letter(key[(1i64) as usize]))) {
            return false;
        }
        j = (j).wrapping_add(1i64);
        let mut first: i64 = j;
        while ((j < to) && ((ends[(j) as usize]).wrapping_sub(starts[(j) as usize]) != 2i64)) {
            j = (j).wrapping_add(1i64);
        }
        if (first < j) {
            let value: &[u8] = &(text)[(starts[(first) as usize]) as usize..(ends[((j).wrapping_sub(1i64)) as usize]) as usize];
            if (!((same(key, b"co" as &[u8]) && (same(value, b"phonebook" as &[u8]) || same(value, b"dictionary" as &[u8])))) && !(unicode_type(value))) {
                return false;
            }
        }
    }
    return true;
}

pub fn unicode_type(s: &[u8]) -> bool {
    let mut len: i64 = 0i64;
    for &c in (s)[..].iter() {
        if (c == 45u8) {
            if ((len < 3i64) || (len > 8i64)) {
                return false;
            }
            len = 0i64;
        } else if (letter(c) || digit(c)) {
            len = (len).wrapping_add(1i64);
        } else {
            return false;
        }
    }
    return ((len >= 3i64) && (len <= 8i64));
}

pub fn transform_extension(text: &[u8], starts: &[i64], ends: &[i64], from: i64, to: i64) -> bool {
    let mut first: i64 = from;
    while ((first < to) && !(field_key(&(text)[(starts[(first) as usize]) as usize..(ends[(first) as usize]) as usize]))) {
        first = (first).wrapping_add(1i64);
    }
    if ((first > from) && (base_end(text, starts, ends, from, first) != first)) {
        return false;
    }
    let mut k: i64 = first;
    while (k < to) {
        k = (k).wrapping_add(1i64);
        let mut values: i64 = k;
        while ((k < to) && !(field_key(&(text)[(starts[(k) as usize]) as usize..(ends[(k) as usize]) as usize]))) {
            if !(unicode_type(&(text)[(starts[(k) as usize]) as usize..(ends[(k) as usize]) as usize])) {
                return false;
            }
            k = (k).wrapping_add(1i64);
        }
        if (k == values) {
            return false;
        }
    }
    return true;
}

#[inline(always)]
pub fn field_key(s: &[u8]) -> bool {
    return (((((s).len() as i64) == 2i64) && letter(bbp_rt::idx_nobc(&(s)[..], (0i64) as usize))) && digit(bbp_rt::idx_nobc(&(s)[..], (1i64) as usize)));
}

