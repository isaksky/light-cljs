// Emitted from crates/big-boy-pants-js/src/regexp_sets.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct SetFrame {
    pub inverted: bool,
    pub first: bool,
    pub operation: i64,
    pub strings: bool,
}
unsafe impl bbp_rt::Pod for SetFrame {}
impl Default for SetFrame {
    fn default() -> Self {
        Self {
            inverted: false,
            first: true,
            operation: (((-(1i64))) as i64),
            strings: false,
        }
    }
}

pub fn unicode_set(p: &mut crate::regexp_parse::Parser) -> crate::regexp_parse::Term {
    let mut first: i64 = ((p.members).len() as i64);
    let mut frames: bbp_rt::ArenaVec<SetFrame> = bbp_rt::ArenaVec::new();
    let mut frame: SetFrame = SetFrame { inverted: crate::regexp_parse::eat(p, 94i64), first: true, operation: -1i64, strings: false, };
    while (p.failure == 0i64) {
        if (crate::regexp_parse::peek(&*(p), 0i64) < 0i64) {
            crate::regexp_parse::problem(p, b"Unterminated character class" as &[u8], 1i64);
            break;
        }
        if crate::regexp_parse::eat(p, 93i64) {
            if frame.first {
                crate::regexp_parse::member(p, 28i64, 0i64, 0i64);
            }
            if frame.inverted {
                if frame.strings {
                    crate::regexp_parse::problem(p, b"Cannot complement a string set" as &[u8], 1i64);
                    break;
                }
                crate::regexp_parse::member(p, 35i64, 0i64, 0i64);
            }
            if (((frames).len() as i64) == 0i64) {
                break;
            }
            let mut strings: bool = frame.strings;
            frame = (frames).pop_nobc();
            set_operand(p, &mut frame, strings);
            continue;
        }
        if !(frame.first) {
            set_operator(p, &mut frame);
        }
        if (p.failure != 0i64) {
            break;
        }
        if crate::regexp_parse::eat(p, 91i64) {
            (frames).push(frame);
            frame = SetFrame { inverted: crate::regexp_parse::eat(p, 94i64), first: true, operation: -1i64, strings: false, };
        } else {
            let mut strings: bool = set_leaf(p, &mut frame);
            if (p.failure == 0i64) {
                set_operand(p, &mut frame, strings);
            }
        }
    }
    return crate::regexp_parse::Term { kind: crate::regexp_parse::Atom::Set, a: first, b: (((p.members).len() as i64)).wrapping_sub(first), flags: (p.modifiers & 1i64), next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, };
}

pub fn set_operand(p: &mut crate::regexp_parse::Parser, frame: &mut SetFrame, strings: bool) {
    if frame.first {
        frame.first = false;
        frame.strings = strings;
        return;
    }
    { let _a0 = frame.operation; crate::regexp_parse::member(p, _a0, 0i64, 0i64) };
    if (frame.operation == 32i64) {
        frame.strings = (frame.strings || strings);
    }
    if (frame.operation == 33i64) {
        frame.strings = (frame.strings && strings);
    }
}

pub fn set_operator(p: &mut crate::regexp_parse::Parser, frame: &mut SetFrame) {
    let mut op: i64 = 32i64;
    if ((crate::regexp_parse::peek(&*(p), 0i64) == 38i64) && (crate::regexp_parse::peek(&*(p), 1i64) == 38i64)) {
        if (crate::regexp_parse::peek(&*(p), 2i64) == 38i64) {
            crate::regexp_parse::problem(p, b"Invalid intersection" as &[u8], 1i64);
            return;
        }
        op = 33i64;
    } else if ((crate::regexp_parse::peek(&*(p), 0i64) == 45i64) && (crate::regexp_parse::peek(&*(p), 1i64) == 45i64)) {
        op = 34i64;
    }
    if ((frame.operation >= 0i64) && (frame.operation != op)) {
        crate::regexp_parse::problem(p, b"Mixed class set operations" as &[u8], 1i64);
        return;
    }
    frame.operation = op;
    if (op != 32i64) {
        p.pos = (p.pos).wrapping_add(2i64);
    }
}

pub fn set_leaf(p: &mut crate::regexp_parse::Parser, frame: &mut SetFrame) -> bool {
    if ((crate::regexp_parse::peek(&*(p), 0i64) == 92i64) && (crate::regexp_parse::peek(&*(p), 1i64) == 113i64)) {
        return set_strings(p);
    }
    let mut start: i64 = ((p.members).len() as i64);
    let mut a: i64 = set_character(p);
    if (a < 0i64) {
        if (((p.members).len() as i64) == start) {
            crate::regexp_parse::problem(p, b"Expected a class set operand" as &[u8], 1i64);
            return false;
        }
        return (p.members[(start) as usize].kind == 31i64);
    }
    let mut b: i64 = a;
    if ((crate::regexp_parse::peek(&*(p), 0i64) == 45i64) && (crate::regexp_parse::peek(&*(p), 1i64) != 45i64)) {
        if ((frame.operation >= 0i64) && (frame.operation != 32i64)) {
            crate::regexp_parse::problem(p, b"Range in set operation" as &[u8], 1i64);
            return false;
        }
        frame.operation = 32i64;
        p.pos = (p.pos).wrapping_add(1i64);
        b = set_character(p);
        if (b < a) {
            crate::regexp_parse::problem(p, b"Invalid character class range" as &[u8], 1i64);
            return false;
        }
    }
    crate::regexp_parse::member(p, 17i64, a, b);
    return false;
}

pub fn set_strings(p: &mut crate::regexp_parse::Parser) -> bool {
    p.pos = (p.pos).wrapping_add(2i64);
    if !(crate::regexp_parse::eat(p, 123i64)) {
        crate::regexp_parse::problem(p, b"Invalid class string" as &[u8], 1i64);
        return false;
    }
    let mut strings: bool = false;
    let mut first: bool = true;
    while (p.failure == 0i64) {
        let mut header: i64 = ((p.members).len() as i64);
        crate::regexp_parse::member(p, 29i64, 0i64, 0i64);
        while (((p.failure == 0i64) && (crate::regexp_parse::peek(&*(p), 0i64) != 125i64)) && (crate::regexp_parse::peek(&*(p), 0i64) != 124i64)) {
            let mut c: i64 = set_character(p);
            if (c < 0i64) {
                crate::regexp_parse::problem(p, b"Invalid class string character" as &[u8], 1i64);
                return false;
            }
            crate::regexp_parse::member(p, 30i64, c, 0i64);
        }
        if (p.failure != 0i64) {
            return false;
        }
        let mut count: i64 = ((((p.members).len() as i64)).wrapping_sub(header)).wrapping_sub(1i64);
        p.members[(header) as usize].a = count;
        if (count != 1i64) {
            strings = true;
        }
        if !(first) {
            crate::regexp_parse::member(p, 32i64, 0i64, 0i64);
        }
        first = false;
        if crate::regexp_parse::eat(p, 125i64) {
            break;
        }
        p.pos = (p.pos).wrapping_add(1i64);
    }
    return strings;
}

pub fn set_character(p: &mut crate::regexp_parse::Parser) -> i64 {
    if crate::regexp_parse::eat(p, 92i64) {
        return crate::regexp_parse::escape(p, true);
    }
    let mut c: i64 = crate::regexp_parse::peek(&*(p), 0i64);
    for &syntax in (b"()[]{}/-|" as &[u8])[..].iter() {
        if (c == ((syntax) as i64)) {
            crate::regexp_parse::problem(p, b"Invalid set character" as &[u8], 1i64);
            return -1i64;
        }
    }
    if (c == crate::regexp_parse::peek(&*(p), 1i64)) {
        for &reserved in (b"!#$%&*+,.:;<=>?@^`~" as &[u8])[..].iter() {
            if (c == ((reserved) as i64)) {
                crate::regexp_parse::problem(p, b"Reserved double punctuator" as &[u8], 1i64);
                return -1i64;
            }
        }
    }
    return crate::regexp_parse::point(p);
}

pub fn string_property(p: &mut crate::regexp_parse::Parser, key: &[u8], invert: bool) -> bool {
    for (_i0, &name) in (crate::regexp_emoji::regexp__EMOJI_NAMES)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if (&(name)[..] != &(key)[..]) {
            continue;
        }
        if invert {
            crate::regexp_parse::problem(p, b"Cannot complement a string property" as &[u8], 1i64);
        } else if { let _a1 = ((bbp_rt::idx_nobc(&(crate::regexp_emoji::regexp__EMOJI_POINTS)[..], (i) as usize)) as i64); set_budget(p, _a1) } {
            crate::regexp_parse::member(p, 31i64, i, 0i64);
        }
        return true;
    }
    return false;
}

pub fn set_budget(p: &mut crate::regexp_parse::Parser, points: i64) -> bool {
    p.set_size = (p.set_size).wrapping_add(points);
    if (p.set_size <= 1048576i64) {
        return true;
    }
    crate::regexp_parse::problem(p, b"Regular expression set limit exceeded" as &[u8], 2i64);
    return false;
}

