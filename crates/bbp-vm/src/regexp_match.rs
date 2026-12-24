// Emitted from crates/big-boy-pants-js/src/regexp_match.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Choice {
    pub pc: u32,
    pub pos: u32,
    pub trail: u32,
    pub kind: u8,
}
unsafe impl bbp_rt::Pod for Choice {}
impl Default for Choice {
    fn default() -> Self {
        Self {
            pc: 0u32,
            pos: 0u32,
            trail: 0u32,
            kind: 0u8,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Undo {
    pub index: u32,
    pub repeat: bool,
    pub a: i64,
    pub b: i64,
}
unsafe impl bbp_rt::Pod for Undo {}
impl Default for Undo {
    fn default() -> Self {
        Self {
            index: 0u32,
            repeat: false,
            a: 0i64,
            b: 0i64,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Matcher {
    pub caps: bbp_rt::ArenaVec<i64>,
    pub reps: bbp_rt::ArenaVec<i64>,
    pub trail: bbp_rt::ArenaVec<Undo>,
    pub stack: bbp_rt::ArenaVec<Choice>,
    pub used: i64,
    pub allowance: i64,
}
impl Default for Matcher {
    fn default() -> Self {
        Self {
            caps: bbp_rt::ArenaVec::new(),
            reps: bbp_rt::ArenaVec::new(),
            trail: bbp_rt::ArenaVec::new(),
            stack: bbp_rt::ArenaVec::new(),
            used: 0i64,
            allowance: 0i64,
        }
    }
}

pub const match_status__None: i64 = 0i64;
pub const match_status__Matched: i64 = 1i64;
pub const match_status__Limit: i64 = 2i64;
pub const match_status__Invalid: i64 = 4i64;
pub const choice_kind__Choice: u8 = 0u8;
pub const choice_kind__Positive: u8 = 1u8;
pub const choice_kind__Negative: u8 = 2u8;

#[inline(always)]
pub const fn max_match_steps() -> i64 {
    return 1000000i64;
}

pub fn search__u16(m: &mut Matcher, ops: &[crate::program::PatternOp], mut p: crate::program::Pattern, input: &[u16], from: i64) -> i64 {
    let mut unicode: bool = ((p.flags & 96u8) != 0u8);
    let mut sticky: bool = ((p.flags & 128u8) != 0u8);
    let mut len: i64 = ((input).len() as i64);
    m.used = 0i64;
    if (from > len) {
        return 0i64;
    }
    let mut index: i64 = from;
    if ((((unicode && (index > 0i64)) && (index < len)) && trail_surrogate(((bbp_rt::idx_nobc(&(input)[..], (index) as usize)) as i64))) && lead_surrogate(((bbp_rt::idx_nobc(&(input)[..], ((index).wrapping_sub(1i64)) as usize)) as i64))) {
        index = (index).wrapping_sub(1i64);
    }
    let mut groups: i64 = ((p.captures) as i64);
    let mut slots: i64 = ((p.repeats) as i64);
    if (!(spend(m, groups)) || !(spend(m, slots))) {
        return 2i64;
    }
    (m.caps).clear();
    { let _rn0 = ((2i64).wrapping_mul(groups)) as usize; let _rv1 = -1i64; (m.caps).resize_with_val(_rn0, _rv1) };
    (m.reps).clear();
    { let _rn2 = ((2i64).wrapping_mul(slots)) as usize; let _rv3 = 0i64; (m.reps).resize_with_val(_rn2, _rv3) };
    (m.trail).clear();
    (m.stack).clear();
    loop {
        if !(spend(m, 1i64)) {
            return 2i64;
        }
        let mut pc: i64 = 0i64;
        let mut pos: i64 = index;
        let mut matched: bool = false;
        loop {
            if !(spend(m, 1i64)) {
                return 2i64;
            }
            let mut op: crate::program::PatternOp = ops[(pc) as usize];
            let mut kind: i64 = ((op.kind) as i64);
            pc = (pc).wrapping_add(1i64);
            let mut ok: bool = true;
            match kind {
                0i64 => {
                    let mut ignore_case: bool = ((op.flags & 1u8) != 0u8);
                    ok = false;
                    if (pos < len) {
                        let (mut c, mut w) = character__u16(input, pos, unicode);
                        if ((c == ((op.a) as i64)) || (ignore_case && (crate::regexp_case::canonical(c, unicode) == crate::regexp_case::canonical(((op.a) as i64), unicode)))) {
                            pos = (pos).wrapping_add(w);
                            ok = true;
                        }
                    }
                },
                1i64 => {
                    ok = false;
                    if (pos < len) {
                        let (mut c, mut w) = character__u16(input, pos, unicode);
                        if (((op.flags & 4u8) != 0u8) || !(line_terminator(c))) {
                            pos = (pos).wrapping_add(w);
                            ok = true;
                        }
                    }
                },
                2i64 => {
                    ok = false;
                    if (pos < len) {
                        let (mut c, mut w) = character__u16(input, pos, unicode);
                        let mut result: i64 = class_match(m, ops, op, c, unicode);
                        if (result == 2i64) {
                            return result;
                        }
                        if (result == 1i64) {
                            pos = (pos).wrapping_add(w);
                            ok = true;
                        }
                    }
                },
                26i64 | 27i64 => {
                    let (mut result, mut next) = crate::regexp_set_match::set_match__u16(m, ops, op, input, pos, pc);
                    if (result == 2i64) {
                        return result;
                    }
                    ok = (result == 1i64);
                    pos = next;
                },
                3i64 => {
                    let mut a: i64 = ((op.a) as i64);
                    let mut folded: bool = (((op.flags & 1u8) != 0u8) && unicode);
                    let mut previous: i64 = if (pos > 0i64) {
                        ((input[((pos).wrapping_sub(1i64)) as usize]) as i64)
                    } else { -1i64 };
                    let mut next: i64 = if (pos < len) {
                        ((input[(pos) as usize]) as i64)
                    } else { -1i64 };
                    let mut multiline: bool = ((op.flags & 2u8) != 0u8);
                    ok = match a {
                        0i64 => ((pos == 0i64) || (multiline && line_terminator(previous))),
                        1i64 => ((pos == len) || (multiline && line_terminator(next))),
                        2i64 => (word_unit(previous, folded) != word_unit(next, folded)),
                        _ => (word_unit(previous, folded) == word_unit(next, folded)),
                    };
                },
                4i64 => {
                    let mut ignore_case: bool = ((op.flags & 1u8) != 0u8);
                    let mut first: i64 = ((op.a) as i64);
                    let mut count: i64 = ((op.b) as i64);
                    let mut start: i64 = -1i64;
                    let mut end: i64 = -1i64;
                    for &member in (&(ops)[(first) as usize..((first).wrapping_add(count)) as usize])[..].iter() {
                        if !(spend(m, 1i64)) {
                            return 2i64;
                        }
                        let mut g: i64 = ((member.a) as i64);
                        if (m.caps[((2i64).wrapping_mul(g)) as usize] >= 0i64) {
                            start = m.caps[((2i64).wrapping_mul(g)) as usize];
                            end = m.caps[(((2i64).wrapping_mul(g)).wrapping_add(1i64)) as usize];
                            break;
                        }
                    }
                    let mut i: i64 = start;
                    while (i < end) {
                        if !(spend(m, 1i64)) {
                            return 2i64;
                        }
                        let (mut expected, mut width) = character__u16(input, i, unicode);
                        if (pos >= len) {
                            ok = false;
                            break;
                        }
                        let (mut actual, mut actual_width) = character__u16(input, pos, unicode);
                        if ((actual != expected) && (!(ignore_case) || (crate::regexp_case::canonical(actual, unicode) != crate::regexp_case::canonical(expected, unicode)))) {
                            ok = false;
                            break;
                        }
                        pos = (pos).wrapping_add(actual_width);
                        i = (i).wrapping_add(width);
                    }
                },
                5i64 => if !({ let _a4 = ((op.a) as i64); set_group(m, _a4, pos, pos) }) {
                    return 2i64;
                },
                6i64 => {
                    let mut g: i64 = ((op.a) as i64);
                    if ((m.caps[((2i64).wrapping_mul(g)) as usize] < 0i64) || (m.caps[((2i64).wrapping_mul(g)) as usize] > pos)) {
                        return 4i64;
                    }
                    if !({ let _a5 = m.caps[((2i64).wrapping_mul(g)) as usize]; set_group(m, g, _a5, pos) }) {
                        return 2i64;
                    }
                },
                7i64 => {
                    let mut last: i64 = ((op.b) as i64);
                    let mut g: i64 = ((op.a) as i64);
                    while (g <= last) {
                        if !(set_group(m, g, -1i64, -1i64)) {
                            return 2i64;
                        }
                        g = (g).wrapping_add(1i64);
                    }
                },
                8i64 => if !({ let _a6 = ((op.a) as i64); save(m, _a6, pos, 0u8) }) {
                    return 2i64;
                },
                9i64 => {
                    pc = ((op.a) as i64);
                },
                10i64 => if !({ let _a7 = ((op.a) as i64); set_repeat(m, _a7, 0i64, 0i64) }) {
                    return 2i64;
                },
                11i64 => {
                    let mut slot: i64 = ((op.a) as i64);
                    let mut count: i64 = m.reps[((2i64).wrapping_mul(slot)) as usize];
                    if ((op.c != 4294967295u32) && (count >= ((op.c) as i64))) {
                        pc = ((op.d) as i64);
                    } else if (count < ((op.b) as i64)) {
                    } else if ((op.flags & 16u8) != 0u8) {
                        if !({ let _a8 = ((op.d) as i64); save(m, _a8, pos, 0u8) }) {
                            return 2i64;
                        }
                    } else {
                        if !(save(m, pc, pos, 0u8)) {
                            return 2i64;
                        }
                        pc = ((op.d) as i64);
                    }
                },
                12i64 => {
                    let mut slot: i64 = ((op.a) as i64);
                    if !({ let _a9 = m.reps[((2i64).wrapping_mul(slot)) as usize]; set_repeat(m, slot, _a9, pos) }) {
                        return 2i64;
                    }
                },
                13i64 => {
                    let mut slot: i64 = ((op.a) as i64);
                    let mut count: i64 = m.reps[((2i64).wrapping_mul(slot)) as usize];
                    if ((count >= ((op.b) as i64)) && (m.reps[(((2i64).wrapping_mul(slot)).wrapping_add(1i64)) as usize] == pos)) {
                        ok = false;
                    } else {
                        if !({ let _a10 = (count).wrapping_add(1i64); let _a11 = m.reps[(((2i64).wrapping_mul(slot)).wrapping_add(1i64)) as usize]; set_repeat(m, slot, _a10, _a11) }) {
                            return 2i64;
                        }
                        pc = ((op.c) as i64);
                    }
                },
                14i64 => if !({ let _a12 = ((op.a) as i64); let _a13 = if ((op.flags & 32u8) != 0u8) {
                    2u8
                } else { 1u8 }; save(m, _a12, pos, _a13) }) {
                    return 2i64;
                },
                15i64 => loop {
                    if !(spend(m, 1i64)) {
                        return 2i64;
                    }
                    if (((m.stack).len() as i64) == 0i64) {
                        return 4i64;
                    }
                    let mut f: Choice = (m.stack).pop_nobc();
                    if (f.kind == 0u8) {
                        continue;
                    }
                    pc = ((f.pc) as i64);
                    pos = ((f.pos) as i64);
                    if (f.kind == 2u8) {
                        if !({ let _a14 = ((f.trail) as i64); rewind(m, _a14) }) {
                            return 2i64;
                        }
                        ok = false;
                    }
                    break;
                },
                16i64 => {
                    if (pos < index) {
                        return 4i64;
                    }
                    matched = true;
                },
                _ => {
                    let (mut result, mut next) = reverse_read__u16(m, ops, op, input, pos, unicode);
                    if ((result == 2i64) || (result == 4i64)) {
                        return result;
                    }
                    ok = (result == 1i64);
                    pos = next;
                },
            }
            if matched {
                break;
            }
            if ok {
                continue;
            }
            let mut resumed: bool = false;
            while (((m.stack).len() as i64) > 0i64) {
                if !(spend(m, 1i64)) {
                    return 2i64;
                }
                let mut f: Choice = (m.stack).pop_nobc();
                if !({ let _a15 = ((f.trail) as i64); rewind(m, _a15) }) {
                    return 2i64;
                }
                pc = ((f.pc) as i64);
                pos = ((f.pos) as i64);
                if (f.kind != 1u8) {
                    resumed = true;
                    break;
                }
            }
            if !(resumed) {
                break;
            }
        }
        if matched {
            if !(spend(m, groups)) {
                return 2i64;
            }
            if (((p.flags & 1u8) != 0u8) && !({ let _a16 = (groups).wrapping_mul(5i64); spend(m, _a16) })) {
                return 2i64;
            }
            m.caps[(0i64) as usize] = index;
            m.caps[(1i64) as usize] = pos;
            return 1i64;
        }
        if !(rewind(m, 0i64)) {
            return 2i64;
        }
        if (sticky || (index == len)) {
            return 0i64;
        }
        index = advance_index__u16(input, index, unicode);
    }
}

#[inline(always)]
pub const fn trail_surrogate(c: i64) -> bool {
    return ((c >= 56320i64) && (c <= 57343i64));
}

#[inline(always)]
pub const fn lead_surrogate(c: i64) -> bool {
    return ((c >= 55296i64) && (c <= 56319i64));
}

#[inline(always)]
pub fn spend(m: &mut Matcher, n: i64) -> bool {
    m.used = (m.used).wrapping_add(n);
    return (m.used <= m.allowance);
}

#[inline(always)]
pub fn character__u16(input: &[u16], i: i64, unicode: bool) -> (i64, i64) {
    let mut c: i64 = ((input[(i) as usize]) as i64);
    if ((unicode && lead_surrogate(c)) && ((i).wrapping_add(1i64) < ((input).len() as i64))) {
        let mut d: i64 = ((bbp_rt::idx_nobc(&(input)[..], ((i).wrapping_add(1i64)) as usize)) as i64);
        if trail_surrogate(d) {
            return ((((65536i64).wrapping_add(((c).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add(d)).wrapping_sub(56320i64), 2i64);
        }
    }
    return (c, 1i64);
}

#[inline(always)]
pub const fn line_terminator(c: i64) -> bool {
    return ((((c == 10i64) || (c == 13i64)) || (c == 8232i64)) || (c == 8233i64));
}

#[inline(always)]
pub fn class_match(m: &mut Matcher, ops: &[crate::program::PatternOp], mut op: crate::program::PatternOp, c: i64, unicode: bool) -> i64 {
    let mut ignore_case: bool = ((op.flags & 1u8) != 0u8);
    let mut first: i64 = ((op.a) as i64);
    let mut count: i64 = ((op.b) as i64);
    let mut found: bool = false;
    for &member in (&(ops)[(first) as usize..((first).wrapping_add(count)) as usize])[..].iter() {
        if !(spend(m, 1i64)) {
            return 2i64;
        }
        let mut mk: i64 = ((member.kind) as i64);
        found = if (mk == 17i64) {
            if ignore_case {
                crate::regexp_case::in_range(c, ((member.a) as i64), ((member.b) as i64), unicode)
            } else { ((c >= ((member.a) as i64)) && (c <= ((member.b) as i64))) }
        } else { class_escape(((member.a) as i64), c, (ignore_case && unicode)) };
        if found {
            break;
        }
    }
    return if (found != ((op.flags & 8u8) != 0u8)) {
        1i64
    } else { 0i64 };
}

pub fn class_escape(escape: i64, c: i64, folded: bool) -> bool {
    return match escape {
        0i64 => ((c >= 48i64) && (c <= 57i64)),
        1i64 => !(((c >= 48i64) && (c <= 57i64))),
        2i64 => word_unit(c, folded),
        3i64 => !(word_unit(c, folded)),
        4i64 => space_char(c),
        _ => !(space_char(c)),
    };
}

#[inline(always)]
pub const fn word_unit(c: i64, folded: bool) -> bool {
    return ((((((c >= 48i64) && (c <= 57i64)) || ((c >= 65i64) && (c <= 90i64))) || (c == 95i64)) || ((c >= 97i64) && (c <= 122i64))) || (folded && ((c == 383i64) || (c == 8490i64))));
}

pub const fn space_char(c: i64) -> bool {
    return (((((((((((line_terminator(c) || (c == 9i64)) || (c == 11i64)) || (c == 12i64)) || (c == 32i64)) || (c == 160i64)) || (c == 5760i64)) || ((c >= 8192i64) && (c <= 8202i64))) || (c == 8239i64)) || (c == 8287i64)) || (c == 12288i64)) || (c == 65279i64));
}

#[inline(always)]
pub fn previous_character__u16(input: &[u16], i: i64, unicode: bool) -> (i64, i64) {
    let mut c: i64 = ((input[((i).wrapping_sub(1i64)) as usize]) as i64);
    if ((unicode && trail_surrogate(c)) && (i >= 2i64)) {
        let mut d: i64 = ((bbp_rt::idx_nobc(&(input)[..], ((i).wrapping_sub(2i64)) as usize)) as i64);
        if lead_surrogate(d) {
            return ((((65536i64).wrapping_add(((d).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add(c)).wrapping_sub(56320i64), 2i64);
        }
    }
    return (c, 1i64);
}

pub fn save(m: &mut Matcher, pc: i64, pos: i64, kind: u8) -> bool {
    if !(spend(m, 1i64)) {
        return false;
    }
    { let _pv0 = Choice { pc: ((pc) as u32), pos: ((pos) as u32), trail: ((((m.trail).len() as i64)) as u32), kind: kind, }; (m.stack).push(_pv0) };
    return true;
}

pub fn set_group(m: &mut Matcher, g: i64, start: i64, end: i64) -> bool {
    if !(spend(m, 1i64)) {
        return false;
    }
    { let _pv0 = Undo { index: ((g) as u32), repeat: false, a: m.caps[((2i64).wrapping_mul(g)) as usize], b: m.caps[(((2i64).wrapping_mul(g)).wrapping_add(1i64)) as usize], }; (m.trail).push(_pv0) };
    { let _ix1 = ((2i64).wrapping_mul(g)) as usize; let _rhs2 = start; m.caps[_ix1] = _rhs2; }
    { let _ix3 = (((2i64).wrapping_mul(g)).wrapping_add(1i64)) as usize; let _rhs4 = end; m.caps[_ix3] = _rhs4; }
    return true;
}

pub fn set_repeat(m: &mut Matcher, r: i64, count: i64, start: i64) -> bool {
    if !(spend(m, 1i64)) {
        return false;
    }
    { let _pv0 = Undo { index: ((r) as u32), repeat: true, a: m.reps[((2i64).wrapping_mul(r)) as usize], b: m.reps[(((2i64).wrapping_mul(r)).wrapping_add(1i64)) as usize], }; (m.trail).push(_pv0) };
    { let _ix1 = ((2i64).wrapping_mul(r)) as usize; let _rhs2 = count; m.reps[_ix1] = _rhs2; }
    { let _ix3 = (((2i64).wrapping_mul(r)).wrapping_add(1i64)) as usize; let _rhs4 = start; m.reps[_ix3] = _rhs4; }
    return true;
}

pub fn rewind(m: &mut Matcher, to: i64) -> bool {
    while (((m.trail).len() as i64) > to) {
        if !(spend(m, 1i64)) {
            return false;
        }
        let mut u: Undo = (m.trail).pop_checked();
        let mut i: i64 = ((u.index) as i64);
        if u.repeat {
            { let _ix0 = ((2i64).wrapping_mul(i)) as usize; let _rhs1 = u.a; m.reps[_ix0] = _rhs1; }
            { let _ix2 = (((2i64).wrapping_mul(i)).wrapping_add(1i64)) as usize; let _rhs3 = u.b; m.reps[_ix2] = _rhs3; }
        } else {
            { let _ix4 = ((2i64).wrapping_mul(i)) as usize; let _rhs5 = u.a; m.caps[_ix4] = _rhs5; }
            { let _ix6 = (((2i64).wrapping_mul(i)).wrapping_add(1i64)) as usize; let _rhs7 = u.b; m.caps[_ix6] = _rhs7; }
        }
    }
    return true;
}

pub fn reverse_read__u16(m: &mut Matcher, ops: &[crate::program::PatternOp], mut op: crate::program::PatternOp, input: &[u16], pos: i64, unicode: bool) -> (i64, i64) {
    let mut kind: i64 = ((op.kind) as i64);
    let mut ok: bool = true;
    let mut here: i64 = pos;
    match kind {
        21i64 | 22i64 | 23i64 => {
            ok = false;
            if (here > 0i64) {
                let (mut c, mut w) = previous_character__u16(input, here, unicode);
                if (kind == 21i64) {
                    ok = ((c == ((op.a) as i64)) || (((op.flags & 1u8) != 0u8) && (crate::regexp_case::canonical(c, unicode) == crate::regexp_case::canonical(((op.a) as i64), unicode))));
                } else if (kind == 22i64) {
                    ok = (((op.flags & 4u8) != 0u8) || !(line_terminator(c)));
                } else {
                    let mut result: i64 = class_match(m, ops, op, c, unicode);
                    if (result == 2i64) {
                        return (result, pos);
                    }
                    ok = (result == 1i64);
                }
                if ok {
                    here = (here).wrapping_sub(w);
                }
            }
        },
        25i64 => {
            let mut g: i64 = ((op.a) as i64);
            let mut end: i64 = m.caps[((2i64).wrapping_mul(g)) as usize];
            if (end < here) {
                return (4i64, pos);
            }
            if !(set_group(m, g, here, end)) {
                return (2i64, pos);
            }
        },
        24i64 => {
            let mut ignore_case: bool = ((op.flags & 1u8) != 0u8);
            let mut first: i64 = ((op.a) as i64);
            let mut count: i64 = ((op.b) as i64);
            let mut start: i64 = -1i64;
            let mut end: i64 = -1i64;
            for &member in (&(ops)[(first) as usize..((first).wrapping_add(count)) as usize])[..].iter() {
                if !(spend(m, 1i64)) {
                    return (2i64, pos);
                }
                let mut g: i64 = ((member.a) as i64);
                if (m.caps[((2i64).wrapping_mul(g)) as usize] >= 0i64) {
                    start = m.caps[((2i64).wrapping_mul(g)) as usize];
                    end = m.caps[(((2i64).wrapping_mul(g)).wrapping_add(1i64)) as usize];
                    break;
                }
            }
            let mut i: i64 = end;
            while (i > start) {
                if !(spend(m, 1i64)) {
                    return (2i64, pos);
                }
                if (here == 0i64) {
                    ok = false;
                    break;
                }
                let (mut expected, mut width) = previous_character__u16(input, i, unicode);
                let (mut actual, mut actual_width) = previous_character__u16(input, here, unicode);
                if ((actual != expected) && (!(ignore_case) || (crate::regexp_case::canonical(actual, unicode) != crate::regexp_case::canonical(expected, unicode)))) {
                    ok = false;
                    break;
                }
                here = (here).wrapping_sub(actual_width);
                i = (i).wrapping_sub(width);
            }
        },
        _ => {
            return (4i64, pos);
        },
    }
    return (if ok {
        1i64
    } else { 0i64 }, here);
}

pub fn advance_index__u16(input: &[u16], i: i64, unicode: bool) -> i64 {
    if (i >= ((input).len() as i64)) {
        return (i).wrapping_add(1i64);
    }
    let (mut c, mut w) = character__u16(input, i, unicode);
    return (i).wrapping_add(w);
}

pub fn search__u8(m: &mut Matcher, ops: &[crate::program::PatternOp], mut p: crate::program::Pattern, input: &[u8], from: i64) -> i64 {
    let mut unicode: bool = ((p.flags & 96u8) != 0u8);
    let mut sticky: bool = ((p.flags & 128u8) != 0u8);
    let mut len: i64 = ((input).len() as i64);
    m.used = 0i64;
    if (from > len) {
        return 0i64;
    }
    let mut index: i64 = from;
    if ((((unicode && (index > 0i64)) && (index < len)) && trail_surrogate(((bbp_rt::idx_nobc(&(input)[..], (index) as usize)) as i64))) && lead_surrogate(((bbp_rt::idx_nobc(&(input)[..], ((index).wrapping_sub(1i64)) as usize)) as i64))) {
        index = (index).wrapping_sub(1i64);
    }
    let mut groups: i64 = ((p.captures) as i64);
    let mut slots: i64 = ((p.repeats) as i64);
    if (!(spend(m, groups)) || !(spend(m, slots))) {
        return 2i64;
    }
    (m.caps).clear();
    { let _rn0 = ((2i64).wrapping_mul(groups)) as usize; let _rv1 = -1i64; (m.caps).resize_with_val(_rn0, _rv1) };
    (m.reps).clear();
    { let _rn2 = ((2i64).wrapping_mul(slots)) as usize; let _rv3 = 0i64; (m.reps).resize_with_val(_rn2, _rv3) };
    (m.trail).clear();
    (m.stack).clear();
    loop {
        if !(spend(m, 1i64)) {
            return 2i64;
        }
        let mut pc: i64 = 0i64;
        let mut pos: i64 = index;
        let mut matched: bool = false;
        loop {
            if !(spend(m, 1i64)) {
                return 2i64;
            }
            let mut op: crate::program::PatternOp = ops[(pc) as usize];
            let mut kind: i64 = ((op.kind) as i64);
            pc = (pc).wrapping_add(1i64);
            let mut ok: bool = true;
            match kind {
                0i64 => {
                    let mut ignore_case: bool = ((op.flags & 1u8) != 0u8);
                    ok = false;
                    if (pos < len) {
                        let (mut c, mut w) = character__u8(input, pos, unicode);
                        if ((c == ((op.a) as i64)) || (ignore_case && (crate::regexp_case::canonical(c, unicode) == crate::regexp_case::canonical(((op.a) as i64), unicode)))) {
                            pos = (pos).wrapping_add(w);
                            ok = true;
                        }
                    }
                },
                1i64 => {
                    ok = false;
                    if (pos < len) {
                        let (mut c, mut w) = character__u8(input, pos, unicode);
                        if (((op.flags & 4u8) != 0u8) || !(line_terminator(c))) {
                            pos = (pos).wrapping_add(w);
                            ok = true;
                        }
                    }
                },
                2i64 => {
                    ok = false;
                    if (pos < len) {
                        let (mut c, mut w) = character__u8(input, pos, unicode);
                        let mut result: i64 = class_match(m, ops, op, c, unicode);
                        if (result == 2i64) {
                            return result;
                        }
                        if (result == 1i64) {
                            pos = (pos).wrapping_add(w);
                            ok = true;
                        }
                    }
                },
                26i64 | 27i64 => {
                    let (mut result, mut next) = crate::regexp_set_match::set_match__u8(m, ops, op, input, pos, pc);
                    if (result == 2i64) {
                        return result;
                    }
                    ok = (result == 1i64);
                    pos = next;
                },
                3i64 => {
                    let mut a: i64 = ((op.a) as i64);
                    let mut folded: bool = (((op.flags & 1u8) != 0u8) && unicode);
                    let mut previous: i64 = if (pos > 0i64) {
                        ((input[((pos).wrapping_sub(1i64)) as usize]) as i64)
                    } else { -1i64 };
                    let mut next: i64 = if (pos < len) {
                        ((input[(pos) as usize]) as i64)
                    } else { -1i64 };
                    let mut multiline: bool = ((op.flags & 2u8) != 0u8);
                    ok = match a {
                        0i64 => ((pos == 0i64) || (multiline && line_terminator(previous))),
                        1i64 => ((pos == len) || (multiline && line_terminator(next))),
                        2i64 => (word_unit(previous, folded) != word_unit(next, folded)),
                        _ => (word_unit(previous, folded) == word_unit(next, folded)),
                    };
                },
                4i64 => {
                    let mut ignore_case: bool = ((op.flags & 1u8) != 0u8);
                    let mut first: i64 = ((op.a) as i64);
                    let mut count: i64 = ((op.b) as i64);
                    let mut start: i64 = -1i64;
                    let mut end: i64 = -1i64;
                    for &member in (&(ops)[(first) as usize..((first).wrapping_add(count)) as usize])[..].iter() {
                        if !(spend(m, 1i64)) {
                            return 2i64;
                        }
                        let mut g: i64 = ((member.a) as i64);
                        if (m.caps[((2i64).wrapping_mul(g)) as usize] >= 0i64) {
                            start = m.caps[((2i64).wrapping_mul(g)) as usize];
                            end = m.caps[(((2i64).wrapping_mul(g)).wrapping_add(1i64)) as usize];
                            break;
                        }
                    }
                    let mut i: i64 = start;
                    while (i < end) {
                        if !(spend(m, 1i64)) {
                            return 2i64;
                        }
                        let (mut expected, mut width) = character__u8(input, i, unicode);
                        if (pos >= len) {
                            ok = false;
                            break;
                        }
                        let (mut actual, mut actual_width) = character__u8(input, pos, unicode);
                        if ((actual != expected) && (!(ignore_case) || (crate::regexp_case::canonical(actual, unicode) != crate::regexp_case::canonical(expected, unicode)))) {
                            ok = false;
                            break;
                        }
                        pos = (pos).wrapping_add(actual_width);
                        i = (i).wrapping_add(width);
                    }
                },
                5i64 => if !({ let _a4 = ((op.a) as i64); set_group(m, _a4, pos, pos) }) {
                    return 2i64;
                },
                6i64 => {
                    let mut g: i64 = ((op.a) as i64);
                    if ((m.caps[((2i64).wrapping_mul(g)) as usize] < 0i64) || (m.caps[((2i64).wrapping_mul(g)) as usize] > pos)) {
                        return 4i64;
                    }
                    if !({ let _a5 = m.caps[((2i64).wrapping_mul(g)) as usize]; set_group(m, g, _a5, pos) }) {
                        return 2i64;
                    }
                },
                7i64 => {
                    let mut last: i64 = ((op.b) as i64);
                    let mut g: i64 = ((op.a) as i64);
                    while (g <= last) {
                        if !(set_group(m, g, -1i64, -1i64)) {
                            return 2i64;
                        }
                        g = (g).wrapping_add(1i64);
                    }
                },
                8i64 => if !({ let _a6 = ((op.a) as i64); save(m, _a6, pos, 0u8) }) {
                    return 2i64;
                },
                9i64 => {
                    pc = ((op.a) as i64);
                },
                10i64 => if !({ let _a7 = ((op.a) as i64); set_repeat(m, _a7, 0i64, 0i64) }) {
                    return 2i64;
                },
                11i64 => {
                    let mut slot: i64 = ((op.a) as i64);
                    let mut count: i64 = m.reps[((2i64).wrapping_mul(slot)) as usize];
                    if ((op.c != 4294967295u32) && (count >= ((op.c) as i64))) {
                        pc = ((op.d) as i64);
                    } else if (count < ((op.b) as i64)) {
                    } else if ((op.flags & 16u8) != 0u8) {
                        if !({ let _a8 = ((op.d) as i64); save(m, _a8, pos, 0u8) }) {
                            return 2i64;
                        }
                    } else {
                        if !(save(m, pc, pos, 0u8)) {
                            return 2i64;
                        }
                        pc = ((op.d) as i64);
                    }
                },
                12i64 => {
                    let mut slot: i64 = ((op.a) as i64);
                    if !({ let _a9 = m.reps[((2i64).wrapping_mul(slot)) as usize]; set_repeat(m, slot, _a9, pos) }) {
                        return 2i64;
                    }
                },
                13i64 => {
                    let mut slot: i64 = ((op.a) as i64);
                    let mut count: i64 = m.reps[((2i64).wrapping_mul(slot)) as usize];
                    if ((count >= ((op.b) as i64)) && (m.reps[(((2i64).wrapping_mul(slot)).wrapping_add(1i64)) as usize] == pos)) {
                        ok = false;
                    } else {
                        if !({ let _a10 = (count).wrapping_add(1i64); let _a11 = m.reps[(((2i64).wrapping_mul(slot)).wrapping_add(1i64)) as usize]; set_repeat(m, slot, _a10, _a11) }) {
                            return 2i64;
                        }
                        pc = ((op.c) as i64);
                    }
                },
                14i64 => if !({ let _a12 = ((op.a) as i64); let _a13 = if ((op.flags & 32u8) != 0u8) {
                    2u8
                } else { 1u8 }; save(m, _a12, pos, _a13) }) {
                    return 2i64;
                },
                15i64 => loop {
                    if !(spend(m, 1i64)) {
                        return 2i64;
                    }
                    if (((m.stack).len() as i64) == 0i64) {
                        return 4i64;
                    }
                    let mut f: Choice = (m.stack).pop_nobc();
                    if (f.kind == 0u8) {
                        continue;
                    }
                    pc = ((f.pc) as i64);
                    pos = ((f.pos) as i64);
                    if (f.kind == 2u8) {
                        if !({ let _a14 = ((f.trail) as i64); rewind(m, _a14) }) {
                            return 2i64;
                        }
                        ok = false;
                    }
                    break;
                },
                16i64 => {
                    if (pos < index) {
                        return 4i64;
                    }
                    matched = true;
                },
                _ => {
                    let (mut result, mut next) = reverse_read__u8(m, ops, op, input, pos, unicode);
                    if ((result == 2i64) || (result == 4i64)) {
                        return result;
                    }
                    ok = (result == 1i64);
                    pos = next;
                },
            }
            if matched {
                break;
            }
            if ok {
                continue;
            }
            let mut resumed: bool = false;
            while (((m.stack).len() as i64) > 0i64) {
                if !(spend(m, 1i64)) {
                    return 2i64;
                }
                let mut f: Choice = (m.stack).pop_nobc();
                if !({ let _a15 = ((f.trail) as i64); rewind(m, _a15) }) {
                    return 2i64;
                }
                pc = ((f.pc) as i64);
                pos = ((f.pos) as i64);
                if (f.kind != 1u8) {
                    resumed = true;
                    break;
                }
            }
            if !(resumed) {
                break;
            }
        }
        if matched {
            if !(spend(m, groups)) {
                return 2i64;
            }
            if (((p.flags & 1u8) != 0u8) && !({ let _a16 = (groups).wrapping_mul(5i64); spend(m, _a16) })) {
                return 2i64;
            }
            m.caps[(0i64) as usize] = index;
            m.caps[(1i64) as usize] = pos;
            return 1i64;
        }
        if !(rewind(m, 0i64)) {
            return 2i64;
        }
        if (sticky || (index == len)) {
            return 0i64;
        }
        index = advance_index__u8(input, index, unicode);
    }
}

#[inline(always)]
pub fn character__u8(input: &[u8], i: i64, unicode: bool) -> (i64, i64) {
    let mut c: i64 = ((input[(i) as usize]) as i64);
    if ((unicode && lead_surrogate(c)) && ((i).wrapping_add(1i64) < ((input).len() as i64))) {
        let mut d: i64 = ((bbp_rt::idx_nobc(&(input)[..], ((i).wrapping_add(1i64)) as usize)) as i64);
        if trail_surrogate(d) {
            return ((((65536i64).wrapping_add(((c).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add(d)).wrapping_sub(56320i64), 2i64);
        }
    }
    return (c, 1i64);
}

#[inline(always)]
pub fn previous_character__u8(input: &[u8], i: i64, unicode: bool) -> (i64, i64) {
    let mut c: i64 = ((input[((i).wrapping_sub(1i64)) as usize]) as i64);
    if ((unicode && trail_surrogate(c)) && (i >= 2i64)) {
        let mut d: i64 = ((bbp_rt::idx_nobc(&(input)[..], ((i).wrapping_sub(2i64)) as usize)) as i64);
        if lead_surrogate(d) {
            return ((((65536i64).wrapping_add(((d).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add(c)).wrapping_sub(56320i64), 2i64);
        }
    }
    return (c, 1i64);
}

pub fn reverse_read__u8(m: &mut Matcher, ops: &[crate::program::PatternOp], mut op: crate::program::PatternOp, input: &[u8], pos: i64, unicode: bool) -> (i64, i64) {
    let mut kind: i64 = ((op.kind) as i64);
    let mut ok: bool = true;
    let mut here: i64 = pos;
    match kind {
        21i64 | 22i64 | 23i64 => {
            ok = false;
            if (here > 0i64) {
                let (mut c, mut w) = previous_character__u8(input, here, unicode);
                if (kind == 21i64) {
                    ok = ((c == ((op.a) as i64)) || (((op.flags & 1u8) != 0u8) && (crate::regexp_case::canonical(c, unicode) == crate::regexp_case::canonical(((op.a) as i64), unicode))));
                } else if (kind == 22i64) {
                    ok = (((op.flags & 4u8) != 0u8) || !(line_terminator(c)));
                } else {
                    let mut result: i64 = class_match(m, ops, op, c, unicode);
                    if (result == 2i64) {
                        return (result, pos);
                    }
                    ok = (result == 1i64);
                }
                if ok {
                    here = (here).wrapping_sub(w);
                }
            }
        },
        25i64 => {
            let mut g: i64 = ((op.a) as i64);
            let mut end: i64 = m.caps[((2i64).wrapping_mul(g)) as usize];
            if (end < here) {
                return (4i64, pos);
            }
            if !(set_group(m, g, here, end)) {
                return (2i64, pos);
            }
        },
        24i64 => {
            let mut ignore_case: bool = ((op.flags & 1u8) != 0u8);
            let mut first: i64 = ((op.a) as i64);
            let mut count: i64 = ((op.b) as i64);
            let mut start: i64 = -1i64;
            let mut end: i64 = -1i64;
            for &member in (&(ops)[(first) as usize..((first).wrapping_add(count)) as usize])[..].iter() {
                if !(spend(m, 1i64)) {
                    return (2i64, pos);
                }
                let mut g: i64 = ((member.a) as i64);
                if (m.caps[((2i64).wrapping_mul(g)) as usize] >= 0i64) {
                    start = m.caps[((2i64).wrapping_mul(g)) as usize];
                    end = m.caps[(((2i64).wrapping_mul(g)).wrapping_add(1i64)) as usize];
                    break;
                }
            }
            let mut i: i64 = end;
            while (i > start) {
                if !(spend(m, 1i64)) {
                    return (2i64, pos);
                }
                if (here == 0i64) {
                    ok = false;
                    break;
                }
                let (mut expected, mut width) = previous_character__u8(input, i, unicode);
                let (mut actual, mut actual_width) = previous_character__u8(input, here, unicode);
                if ((actual != expected) && (!(ignore_case) || (crate::regexp_case::canonical(actual, unicode) != crate::regexp_case::canonical(expected, unicode)))) {
                    ok = false;
                    break;
                }
                here = (here).wrapping_sub(actual_width);
                i = (i).wrapping_sub(width);
            }
        },
        _ => {
            return (4i64, pos);
        },
    }
    return (if ok {
        1i64
    } else { 0i64 }, here);
}

pub fn advance_index__u8(input: &[u8], i: i64, unicode: bool) -> i64 {
    if (i >= ((input).len() as i64)) {
        return (i).wrapping_add(1i64);
    }
    let (mut c, mut w) = character__u8(input, i, unicode);
    return (i).wrapping_add(w);
}

