// Emitted from crates/big-boy-pants-js/src/regexp_set_match.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn set_match__u16(m: &mut crate::regexp_match::Matcher, ops: &[crate::program::PatternOp], mut op: crate::program::PatternOp, input: &[u16], pos: i64, pc: i64) -> (i64, i64) {
    let mut reverse: bool = (op.kind == 27u8);
    let mut fold: bool = ((op.flags & 1u8) != 0u8);
    let (mut c, mut w) = set_read__u16(input, pos, reverse);
    let mut starts: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut widths: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut i: i64 = ((op.a) as i64);
    let mut end: i64 = (i).wrapping_add(((op.b) as i64));
    while (i < end) {
        if !(crate::regexp_match::spend(m, 1i64)) {
            return (2i64, pos);
        }
        let mut x: crate::program::PatternOp = ops[(i) as usize];
        i = (i).wrapping_add(1i64);
        let mut kind: i64 = ((x.kind) as i64);
        let mut a: i64 = ((x.a) as i64);
        if (kind == 35i64) {
            let mut start: i64 = starts[((((starts).len() as i64)).wrapping_sub(1i64)) as usize];
            if (((widths).len() as i64) > start) {
                (widths).truncate_checked((start) as usize);
            } else if (c >= 0i64) {
                (widths).push(w);
            }
            continue;
        }
        if (((kind == 32i64) || (kind == 33i64)) || (kind == 34i64)) {
            let mut right: i64 = (starts).pop_checked();
            if !({ let _a0 = starts[((((starts).len() as i64)).wrapping_sub(1i64)) as usize]; combine_widths(m, &mut widths, _a0, right, kind) }) {
                return (2i64, pos);
            }
            continue;
        }
        { let _pv1 = ((widths).len() as i64); (starts).push(_pv1) };
        match kind {
            31i64 => {
                emoji_widths__u16(m, &mut widths, a, input, pos, reverse, fold);
            },
            29i64 => {
                let mut width: i64 = string_width__u16(m, &(ops)[(i) as usize..((i).wrapping_add(a)) as usize], input, pos, reverse, fold);
                if (width >= 0i64) {
                    (widths).push(width);
                }
                i = (i).wrapping_add(a);
            },
            28i64 => {
                if ((c >= 0i64) && property_contains(m, &(ops)[(i) as usize..((i).wrapping_add(a)) as usize], c, fold)) {
                    (widths).push(w);
                }
                i = (i).wrapping_add(a);
            },
            17i64 => if ((c >= 0i64) && if fold {
                crate::regexp_case::in_range(c, a, ((x.b) as i64), true)
            } else { ((c >= a) && (c <= ((x.b) as i64))) }) {
                (widths).push(w);
            },
            _ => if ((c >= 0i64) && crate::regexp_match::class_escape(a, c, fold)) {
                (widths).push(w);
            },
        }
        if (m.used > m.allowance) {
            return (2i64, pos);
        }
    }
    if (((widths).len() as i64) == 0i64) {
        return (0i64, pos);
    }
    let mut longest: i64 = (widths).pop_nobc();
    for &width in (widths)[..].iter() {
        if !({ let _a2 = if reverse {
            (pos).wrapping_sub(width)
        } else { (pos).wrapping_add(width) }; crate::regexp_match::save(m, pc, _a2, 0u8) }) {
            return (2i64, pos);
        }
    }
    return (1i64, if reverse {
        (pos).wrapping_sub(longest)
    } else { (pos).wrapping_add(longest) });
}

pub fn set_read__u16(input: &[u16], at: i64, reverse: bool) -> (i64, i64) {
    if reverse {
        if (at > 0i64) {
            return crate::regexp_match::previous_character__u16(input, at, true);
        }
    } else if (at < ((input).len() as i64)) {
        return crate::regexp_match::character__u16(input, at, true);
    }
    return (-1i64, 0i64);
}

pub fn combine_widths(m: &mut crate::regexp_match::Matcher, widths: &mut bbp_rt::ArenaVec<i64>, left: i64, right: i64, kind: i64) -> bool {
    let mut a: i64 = left;
    let mut b: i64 = right;
    let mut result: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    while ((a < right) || (b < ((widths).len() as i64))) {
        if !(crate::regexp_match::spend(m, 1i64)) {
            return false;
        }
        if ((b == ((widths).len() as i64)) || ((a < right) && (widths[(a) as usize] < widths[(b) as usize]))) {
            if (kind != 33i64) {
                { let _pv0 = widths[(a) as usize]; (result).push(_pv0) };
            }
            a = (a).wrapping_add(1i64);
        } else if ((a == right) || (widths[(b) as usize] < widths[(a) as usize])) {
            if (kind == 32i64) {
                { let _pv1 = widths[(b) as usize]; (result).push(_pv1) };
            }
            b = (b).wrapping_add(1i64);
        } else {
            if (kind != 34i64) {
                { let _pv2 = widths[(a) as usize]; (result).push(_pv2) };
            }
            a = (a).wrapping_add(1i64);
            b = (b).wrapping_add(1i64);
        }
    }
    (widths).truncate_checked((left) as usize);
    (widths).append_slice(&(&(result)[..])[..]);
    return true;
}

pub fn emoji_widths__u16(m: &mut crate::regexp_match::Matcher, widths: &mut bbp_rt::ArenaVec<i64>, id: i64, input: &[u16], pos: i64, reverse: bool, fold: bool) {
    let trie: &[u32] = if reverse {
        &(crate::regexp_emoji::regexp__EMOJI_REVERSE)[..]
    } else { &(crate::regexp_emoji::regexp__EMOJI_FORWARD)[..] };
    let mut row: i64 = 0i64;
    let mut width: i64 = 0i64;
    while (trie[((row).wrapping_add(3i64)) as usize] != 0u32) {
        if !(crate::regexp_match::spend(m, 1i64)) {
            return;
        }
        let (mut point, mut w) = { let _a0 = if reverse {
            (pos).wrapping_sub(width)
        } else { (pos).wrapping_add(width) }; set_read__u16(input, _a0, reverse) };
        if (point < 0i64) {
            return;
        }
        let mut c: i64 = point;
        if fold {
            let aliases: &[u32] = &(crate::regexp_emoji::regexp__EMOJI_FOLD)[..];
            let mut i: i64 = crate::regexp_case::lower_bound(aliases, c);
            if ((i < ((aliases).len() as i64)) && (((aliases[(i) as usize]) as i64) == c)) {
                c = ((aliases[((i).wrapping_add(1i64)) as usize]) as i64);
            }
        }
        width = (width).wrapping_add(w);
        let mut lo: i64 = ((trie[((row).wrapping_add(2i64)) as usize]) as i64);
        let mut hi: i64 = (lo).wrapping_add(((bbp_rt::idx_nobc(&(trie)[..], ((row).wrapping_add(3i64)) as usize)) as i64));
        let mut end: i64 = hi;
        while (lo < hi) {
            if !(crate::regexp_match::spend(m, 1i64)) {
                return;
            }
            let mut mid: i64 = ((lo).wrapping_add(hi) / 2i64);
            if (((trie[((4i64).wrapping_mul(mid)) as usize]) as i64) < c) {
                lo = (mid).wrapping_add(1i64);
            } else {
                hi = mid;
            }
        }
        if ((lo == end) || (((trie[((4i64).wrapping_mul(lo)) as usize]) as i64) != c)) {
            return;
        }
        row = (4i64).wrapping_mul(lo);
        let mut mask: i64 = ((trie[((row).wrapping_add(1i64)) as usize]) as i64);
        if ((mask != 0i64) && ((id == 6i64) || ((mask & (1i64).wrapping_shl((id) as u32)) != 0i64))) {
            (widths).push(width);
        }
    }
}

pub fn string_width__u16(m: &mut crate::regexp_match::Matcher, rows: &[crate::program::PatternOp], input: &[u16], pos: i64, reverse: bool, fold: bool) -> i64 {
    let mut width: i64 = 0i64;
    for i in 0i64..(((rows).len() as i64)) {
        if !(crate::regexp_match::spend(m, 1i64)) {
            return -1i64;
        }
        let (mut c, mut w) = { let _a0 = if reverse {
            (pos).wrapping_sub(width)
        } else { (pos).wrapping_add(width) }; set_read__u16(input, _a0, reverse) };
        let mut expected: u32 = rows[(if reverse {
            ((((rows).len() as i64)).wrapping_sub(i)).wrapping_sub(1i64)
        } else { i }) as usize].a;
        if ((c < 0i64) || ((c != ((expected) as i64)) && (!(fold) || (crate::regexp_case::canonical(c, true) != crate::regexp_case::canonical(((expected) as i64), true))))) {
            return -1i64;
        }
        width = (width).wrapping_add(w);
    }
    return width;
}

pub fn property_contains(m: &mut crate::regexp_match::Matcher, rows: &[crate::program::PatternOp], c: i64, fold: bool) -> bool {
    if !(fold) {
        return range_contains(m, rows, c);
    }
    let mut key: i64 = crate::regexp_case::canonical(c, true);
    if range_contains(m, rows, key) {
        return true;
    }
    let inverse: &[u32] = &(crate::regexp_folds::regexp__SIMPLE_FOLD_INVERSE)[..];
    let mut i: i64 = crate::regexp_case::lower_bound(inverse, key);
    while (((i < ((inverse).len() as i64)) && (((inverse[(i) as usize]) as i64) == key)) && (m.used <= m.allowance)) {
        if { let _a0 = ((inverse[((i).wrapping_add(1i64)) as usize]) as i64); range_contains(m, rows, _a0) } {
            return true;
        }
        i = (i).wrapping_add(2i64);
    }
    return false;
}

pub fn range_contains(m: &mut crate::regexp_match::Matcher, rows: &[crate::program::PatternOp], c: i64) -> bool {
    let mut lo: i64 = 0i64;
    let mut hi: i64 = ((rows).len() as i64);
    while (lo < hi) {
        if !(crate::regexp_match::spend(m, 1i64)) {
            return false;
        }
        let mut mid: i64 = ((lo).wrapping_add(hi) / 2i64);
        let mut row: crate::program::PatternOp = rows[(mid) as usize];
        if (c < ((row.a) as i64)) {
            hi = mid;
        } else if (c > ((row.b) as i64)) {
            lo = (mid).wrapping_add(1i64);
        } else {
            return true;
        }
    }
    return false;
}

pub fn set_match__u8(m: &mut crate::regexp_match::Matcher, ops: &[crate::program::PatternOp], mut op: crate::program::PatternOp, input: &[u8], pos: i64, pc: i64) -> (i64, i64) {
    let mut reverse: bool = (op.kind == 27u8);
    let mut fold: bool = ((op.flags & 1u8) != 0u8);
    let (mut c, mut w) = set_read__u8(input, pos, reverse);
    let mut starts: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut widths: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut i: i64 = ((op.a) as i64);
    let mut end: i64 = (i).wrapping_add(((op.b) as i64));
    while (i < end) {
        if !(crate::regexp_match::spend(m, 1i64)) {
            return (2i64, pos);
        }
        let mut x: crate::program::PatternOp = ops[(i) as usize];
        i = (i).wrapping_add(1i64);
        let mut kind: i64 = ((x.kind) as i64);
        let mut a: i64 = ((x.a) as i64);
        if (kind == 35i64) {
            let mut start: i64 = starts[((((starts).len() as i64)).wrapping_sub(1i64)) as usize];
            if (((widths).len() as i64) > start) {
                (widths).truncate_checked((start) as usize);
            } else if (c >= 0i64) {
                (widths).push(w);
            }
            continue;
        }
        if (((kind == 32i64) || (kind == 33i64)) || (kind == 34i64)) {
            let mut right: i64 = (starts).pop_checked();
            if !({ let _a0 = starts[((((starts).len() as i64)).wrapping_sub(1i64)) as usize]; combine_widths(m, &mut widths, _a0, right, kind) }) {
                return (2i64, pos);
            }
            continue;
        }
        { let _pv1 = ((widths).len() as i64); (starts).push(_pv1) };
        match kind {
            31i64 => {
                emoji_widths__u8(m, &mut widths, a, input, pos, reverse, fold);
            },
            29i64 => {
                let mut width: i64 = string_width__u8(m, &(ops)[(i) as usize..((i).wrapping_add(a)) as usize], input, pos, reverse, fold);
                if (width >= 0i64) {
                    (widths).push(width);
                }
                i = (i).wrapping_add(a);
            },
            28i64 => {
                if ((c >= 0i64) && property_contains(m, &(ops)[(i) as usize..((i).wrapping_add(a)) as usize], c, fold)) {
                    (widths).push(w);
                }
                i = (i).wrapping_add(a);
            },
            17i64 => if ((c >= 0i64) && if fold {
                crate::regexp_case::in_range(c, a, ((x.b) as i64), true)
            } else { ((c >= a) && (c <= ((x.b) as i64))) }) {
                (widths).push(w);
            },
            _ => if ((c >= 0i64) && crate::regexp_match::class_escape(a, c, fold)) {
                (widths).push(w);
            },
        }
        if (m.used > m.allowance) {
            return (2i64, pos);
        }
    }
    if (((widths).len() as i64) == 0i64) {
        return (0i64, pos);
    }
    let mut longest: i64 = (widths).pop_nobc();
    for &width in (widths)[..].iter() {
        if !({ let _a2 = if reverse {
            (pos).wrapping_sub(width)
        } else { (pos).wrapping_add(width) }; crate::regexp_match::save(m, pc, _a2, 0u8) }) {
            return (2i64, pos);
        }
    }
    return (1i64, if reverse {
        (pos).wrapping_sub(longest)
    } else { (pos).wrapping_add(longest) });
}

pub fn set_read__u8(input: &[u8], at: i64, reverse: bool) -> (i64, i64) {
    if reverse {
        if (at > 0i64) {
            return crate::regexp_match::previous_character__u8(input, at, true);
        }
    } else if (at < ((input).len() as i64)) {
        return crate::regexp_match::character__u8(input, at, true);
    }
    return (-1i64, 0i64);
}

pub fn emoji_widths__u8(m: &mut crate::regexp_match::Matcher, widths: &mut bbp_rt::ArenaVec<i64>, id: i64, input: &[u8], pos: i64, reverse: bool, fold: bool) {
    let trie: &[u32] = if reverse {
        &(crate::regexp_emoji::regexp__EMOJI_REVERSE)[..]
    } else { &(crate::regexp_emoji::regexp__EMOJI_FORWARD)[..] };
    let mut row: i64 = 0i64;
    let mut width: i64 = 0i64;
    while (trie[((row).wrapping_add(3i64)) as usize] != 0u32) {
        if !(crate::regexp_match::spend(m, 1i64)) {
            return;
        }
        let (mut point, mut w) = { let _a0 = if reverse {
            (pos).wrapping_sub(width)
        } else { (pos).wrapping_add(width) }; set_read__u8(input, _a0, reverse) };
        if (point < 0i64) {
            return;
        }
        let mut c: i64 = point;
        if fold {
            let aliases: &[u32] = &(crate::regexp_emoji::regexp__EMOJI_FOLD)[..];
            let mut i: i64 = crate::regexp_case::lower_bound(aliases, c);
            if ((i < ((aliases).len() as i64)) && (((aliases[(i) as usize]) as i64) == c)) {
                c = ((aliases[((i).wrapping_add(1i64)) as usize]) as i64);
            }
        }
        width = (width).wrapping_add(w);
        let mut lo: i64 = ((trie[((row).wrapping_add(2i64)) as usize]) as i64);
        let mut hi: i64 = (lo).wrapping_add(((bbp_rt::idx_nobc(&(trie)[..], ((row).wrapping_add(3i64)) as usize)) as i64));
        let mut end: i64 = hi;
        while (lo < hi) {
            if !(crate::regexp_match::spend(m, 1i64)) {
                return;
            }
            let mut mid: i64 = ((lo).wrapping_add(hi) / 2i64);
            if (((trie[((4i64).wrapping_mul(mid)) as usize]) as i64) < c) {
                lo = (mid).wrapping_add(1i64);
            } else {
                hi = mid;
            }
        }
        if ((lo == end) || (((trie[((4i64).wrapping_mul(lo)) as usize]) as i64) != c)) {
            return;
        }
        row = (4i64).wrapping_mul(lo);
        let mut mask: i64 = ((trie[((row).wrapping_add(1i64)) as usize]) as i64);
        if ((mask != 0i64) && ((id == 6i64) || ((mask & (1i64).wrapping_shl((id) as u32)) != 0i64))) {
            (widths).push(width);
        }
    }
}

pub fn string_width__u8(m: &mut crate::regexp_match::Matcher, rows: &[crate::program::PatternOp], input: &[u8], pos: i64, reverse: bool, fold: bool) -> i64 {
    let mut width: i64 = 0i64;
    for i in 0i64..(((rows).len() as i64)) {
        if !(crate::regexp_match::spend(m, 1i64)) {
            return -1i64;
        }
        let (mut c, mut w) = { let _a0 = if reverse {
            (pos).wrapping_sub(width)
        } else { (pos).wrapping_add(width) }; set_read__u8(input, _a0, reverse) };
        let mut expected: u32 = rows[(if reverse {
            ((((rows).len() as i64)).wrapping_sub(i)).wrapping_sub(1i64)
        } else { i }) as usize].a;
        if ((c < 0i64) || ((c != ((expected) as i64)) && (!(fold) || (crate::regexp_case::canonical(c, true) != crate::regexp_case::canonical(((expected) as i64), true))))) {
            return -1i64;
        }
        width = (width).wrapping_add(w);
    }
    return width;
}

