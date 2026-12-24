// Emitted from crates/big-boy-pants-js/src/regexp_case.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn canonical(c: i64, unicode: bool) -> i64 {
    if (c < 128i64) {
        if ((unicode && (c >= 65i64)) && (c <= 90i64)) {
            return (c).wrapping_add(32i64);
        }
        if ((!(unicode) && (c >= 97i64)) && (c <= 122i64)) {
            return (c).wrapping_sub(32i64);
        }
        return c;
    }
    let mapping: &[u32] = if unicode {
        &(crate::regexp_folds::regexp__SIMPLE_FOLD)[..]
    } else { &(crate::regexp_folds::regexp__LEGACY_UPPER)[..] };
    let mut i: i64 = lower_bound(mapping, c);
    if ((i < ((mapping).len() as i64)) && (((mapping[(i) as usize]) as i64) == c)) {
        return ((mapping[((i).wrapping_add(1i64)) as usize]) as i64);
    }
    return c;
}

pub fn lower_bound(table: &[u32], key: i64) -> i64 {
    let mut lo: i64 = 0i64;
    let mut hi: i64 = (((table).len() as i64) / 2i64);
    while (lo < hi) {
        let mut mid: i64 = ((lo).wrapping_add(hi) / 2i64);
        if (((table[((mid).wrapping_mul(2i64)) as usize]) as i64) < key) {
            lo = (mid).wrapping_add(1i64);
        } else {
            hi = mid;
        }
    }
    return (lo).wrapping_mul(2i64);
}

pub fn in_range(c: i64, lo: i64, hi: i64, unicode: bool) -> bool {
    if ((c >= lo) && (c <= hi)) {
        return true;
    }
    let mut folded: i64 = canonical(c, unicode);
    if ((folded >= lo) && (folded <= hi)) {
        return true;
    }
    if (hi < 128i64) {
        return (((((unicode && (folded >= 97i64)) && (folded <= 122i64)) && ((folded).wrapping_sub(32i64) >= lo)) && ((folded).wrapping_sub(32i64) <= hi)) || ((((!(unicode) && (folded >= 65i64)) && (folded <= 90i64)) && ((folded).wrapping_add(32i64) >= lo)) && ((folded).wrapping_add(32i64) <= hi)));
    }
    let inverse: &[u32] = if unicode {
        &(crate::regexp_folds::regexp__SIMPLE_FOLD_INVERSE)[..]
    } else { &(crate::regexp_folds::regexp__LEGACY_UPPER_INVERSE)[..] };
    let mut i: i64 = lower_bound(inverse, folded);
    while ((i < ((inverse).len() as i64)) && (((inverse[(i) as usize]) as i64) == folded)) {
        let mut target: u32 = inverse[((i).wrapping_add(1i64)) as usize];
        if ((((target) as i64) >= lo) && (((target) as i64) <= hi)) {
            return true;
        }
        i = (i).wrapping_add(2i64);
    }
    return false;
}

