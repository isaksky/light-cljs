// Emitted from crates/big-boy-pants-js/src/regexp_parse.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Atom {
    Char,
    Dot,
    Assert,
    Class,
    Set,
    Group,
    Look,
    Behind,
    Backreference,
    Alternative,
}
unsafe impl bbp_rt::Pod for Atom {}
impl bbp_rt::GooseDisplay for Atom {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Atom::Char => b"Atom.Char",
            Atom::Dot => b"Atom.Dot",
            Atom::Assert => b"Atom.Assert",
            Atom::Class => b"Atom.Class",
            Atom::Set => b"Atom.Set",
            Atom::Group => b"Atom.Group",
            Atom::Look => b"Atom.Look",
            Atom::Behind => b"Atom.Behind",
            Atom::Backreference => b"Atom.Backreference",
            Atom::Alternative => b"Atom.Alternative",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Term {
    pub kind: Atom,
    pub a: i64,
    pub b: i64,
    pub flags: i64,
    pub next: i64,
    pub first_group: i64,
    pub last_group: i64,
    pub min_count: i64,
    pub max_count: i64,
    pub greedy: bool,
}
unsafe impl bbp_rt::Pod for Term {}
impl Default for Term {
    fn default() -> Self {
        Self {
            kind: Atom::Char,
            a: 0i64,
            b: 0i64,
            flags: 0i64,
            next: 0i64,
            first_group: 0i64,
            last_group: 0i64,
            min_count: (((-(1i64))) as i64),
            max_count: 0i64,
            greedy: true,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Op {
    pub kind: i64,
    pub flags: i64,
    pub a: i64,
    pub b: i64,
    pub c: i64,
    pub d: i64,
}
unsafe impl bbp_rt::Pod for Op {}
impl Default for Op {
    fn default() -> Self {
        Self {
            kind: 0i64,
            flags: 0i64,
            a: 0i64,
            b: 0i64,
            c: 0i64,
            d: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Name {
    pub start: i64,
    pub count: i64,
}
unsafe impl bbp_rt::Pod for Name {}
impl Default for Name {
    fn default() -> Self {
        Self {
            start: 0i64,
            count: 0i64,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Parser {
    pub input: bbp_rt::ArenaVec<u16>,
    pub flags_text: bbp_rt::ArenaVec<u16>,
    pub pos: i64,
    pub flags: i64,
    pub modifiers: i64,
    pub unicode: bool,
    pub failure: i64,
    pub message: bbp_rt::ArenaVec<u16>,
    pub terms: bbp_rt::ArenaVec<Term>,
    pub groups: bbp_rt::ArenaVec<Name>,
    pub names: bbp_rt::ArenaVec<u16>,
    pub members: bbp_rt::ArenaVec<Op>,
    pub ops: bbp_rt::ArenaVec<Op>,
    pub repeats: i64,
    pub work: i64,
    pub allowance: i64,
    pub total_groups: i64,
    pub named: bool,
    pub set_size: i64,
}
impl Default for Parser {
    fn default() -> Self {
        Self {
            input: bbp_rt::ArenaVec::new(),
            flags_text: bbp_rt::ArenaVec::new(),
            pos: 0i64,
            flags: 0i64,
            modifiers: 0i64,
            unicode: false,
            failure: ((crate::export_schema::regexp_failure__None) as i64),
            message: bbp_rt::ArenaVec::new(),
            terms: bbp_rt::ArenaVec::new(),
            groups: bbp_rt::ArenaVec::new(),
            names: bbp_rt::ArenaVec::new(),
            members: bbp_rt::ArenaVec::new(),
            ops: bbp_rt::ArenaVec::new(),
            repeats: 0i64,
            work: 0i64,
            allowance: ((max_compile_steps()) as i64),
            total_groups: 0i64,
            named: false,
            set_size: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ParseFrame {
    pub first: i64,
    pub last: i64,
    pub tail: i64,
    pub old_modifiers: i64,
    pub before_group: i64,
    pub id: i64,
    pub flags: i64,
    pub kind: Atom,
}
unsafe impl bbp_rt::Pod for ParseFrame {}
impl Default for ParseFrame {
    fn default() -> Self {
        Self {
            first: 0i64,
            last: 0i64,
            tail: 0i64,
            old_modifiers: 0i64,
            before_group: 0i64,
            id: 0i64,
            flags: 0i64,
            kind: Atom::Alternative,
        }
    }
}

#[inline(always)]
pub const fn max_compile_steps() -> i64 {
    return 1000000i64;
}

pub fn parse(p: &mut Parser, pattern: &[u16], flags: &[u16]) -> i64 {
    parse_flags(p, flags);
    if (p.failure != 0i64) {
        return 0i64;
    }
    if (((pattern).len() as i64) > 1048576i64) {
        problem(p, b"Regular expression size limit exceeded" as &[u8], 2i64);
        return 0i64;
    }
    if !({ let _a0 = (((pattern).len() as i64)).wrapping_add(1i64); spend(p, _a0) }) {
        return 0i64;
    }
    (p.input).append_slice(&(pattern)[..]);
    { let _pv1 = Name { start: 0i64, count: 0i64, }; (p.groups).push(_pv1) };
    { let _pv2 = Term { kind: Atom::Alternative, a: 0i64, b: 0i64, flags: 0i64, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, }; (p.terms).push(_pv2) };
    count_groups(p);
    let mut root: i64 = alternatives(p);
    if ((p.failure == 0i64) && (p.pos < ((p.input).len() as i64))) {
        problem(p, b"Unmatched ')'" as &[u8], 1i64);
    }
    return root;
}

pub fn parse_flags(p: &mut Parser, flags: &[u16]) {
    (p.flags_text).clear();
    (p.flags_text).append_slice(flags);
    for &c in (flags)[..].iter() {
        let mut bit: i64 = match c {
            100u16 => 1i64,
            103u16 => 2i64,
            105u16 => 4i64,
            109u16 => 8i64,
            115u16 => 16i64,
            117u16 => 32i64,
            118u16 => 64i64,
            121u16 => 128i64,
            _ => 0i64,
        };
        if ((bit == 0i64) || ((p.flags & bit) != 0i64)) {
            p.flags = 0i64;
            if (p.failure == 0i64) {
                p.failure = 1i64;
                for &ch in (b"Invalid flags supplied to RegExp constructor '" as &[u8])[..].iter() {
                    (p.message).push(((ch) as u16));
                }
                (p.message).append_slice(flags);
                (p.message).push(39u16);
            }
            return;
        }
        p.flags |= bit;
    }
    if ((p.flags & 96i64) == 96i64) {
        if (p.failure == 0i64) {
            p.failure = 1i64;
            for &ch in (b"Invalid flags supplied to RegExp constructor '" as &[u8])[..].iter() {
                (p.message).push(((ch) as u16));
            }
            (p.message).append_slice(flags);
            (p.message).push(39u16);
        }
        p.flags = 0i64;
        return;
    }
    p.unicode = ((p.flags & 96i64) != 0i64);
    if ((p.flags & 4i64) != 0i64) {
        p.modifiers |= 1i64;
    }
    if ((p.flags & 16i64) != 0i64) {
        p.modifiers |= 4i64;
    }
    if ((p.flags & 8i64) != 0i64) {
        p.modifiers |= 2i64;
    }
}

pub fn problem(p: &mut Parser, reason: &[u8], kind: i64) {
    if (p.failure != 0i64) {
        return;
    }
    p.failure = kind;
    if (kind == 1i64) {
        for &c in (b"Invalid regular expression: /" as &[u8])[..].iter() {
            (p.message).push(((c) as u16));
        }
        (p.message).append_slice(&(p.input)[..]);
        (p.message).push(47u16);
        (p.message).append_slice(&(p.flags_text)[..]);
        (p.message).push(58u16);
        (p.message).push(32u16);
    }
    for &c in (reason)[..].iter() {
        (p.message).push(((c) as u16));
    }
}

#[inline(always)]
pub fn spend(p: &mut Parser, n: i64) -> bool {
    if (p.failure != 0i64) {
        return false;
    }
    p.work = (p.work).wrapping_add(n);
    if (p.work <= p.allowance) {
        return true;
    }
    problem(p, b"regular expression step limit exceeded" as &[u8], 2i64);
    return false;
}

pub fn count_groups(p: &mut Parser) {
    let mut bracket: bool = false;
    let mut i: i64 = 0i64;
    while (i < ((p.input).len() as i64)) {
        let mut ch: u16 = bbp_rt::idx_nobc(&(p.input)[..], (i) as usize);
        i = (i).wrapping_add(1i64);
        if (ch == 92u16) {
            i = (i).wrapping_add(1i64);
            continue;
        }
        if (ch == 91u16) {
            bracket = true;
        }
        if (ch == 93u16) {
            bracket = false;
        }
        if ((ch != 40u16) || bracket) {
            continue;
        }
        if ((i < ((p.input).len() as i64)) && (bbp_rt::idx_nobc(&(p.input)[..], (i) as usize) == 63u16)) {
            if (((((i).wrapping_add(2i64) >= ((p.input).len() as i64)) || (bbp_rt::idx_nobc(&(p.input)[..], ((i).wrapping_add(1i64)) as usize) != 60u16)) || (bbp_rt::idx_nobc(&(p.input)[..], ((i).wrapping_add(2i64)) as usize) == 61u16)) || (bbp_rt::idx_nobc(&(p.input)[..], ((i).wrapping_add(2i64)) as usize) == 33u16)) {
                continue;
            }
            p.named = true;
        }
        p.total_groups = (p.total_groups).wrapping_add(1i64);
    }
}

pub fn alternatives(p: &mut Parser) -> i64 {
    let mut root: i64 = { let _a0 = Term { kind: Atom::Alternative, a: 0i64, b: 0i64, flags: 0i64, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, }; put_term(p, _a0) };
    if (p.failure != 0i64) {
        return 0i64;
    }
    let mut frames: bbp_rt::ArenaVec<ParseFrame> = bbp_rt::ArenaVec::from_slice(&[ParseFrame { first: root, last: root, tail: 0i64, old_modifiers: p.modifiers, before_group: 0i64, id: 0i64, flags: 0i64, kind: Atom::Alternative, }]);
    while (p.failure == 0i64) {
        let mut c: i64 = peek(&*(p), 0i64);
        if (c < 0i64) {
            if (((frames).len() as i64) > 1i64) {
                problem(p, b"Unterminated group" as &[u8], 1i64);
            }
            break;
        }
        if (c == 124i64) {
            p.pos = (p.pos).wrapping_add(1i64);
            let mut branch: i64 = { let _a1 = Term { kind: Atom::Alternative, a: 0i64, b: 0i64, flags: 0i64, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, }; put_term(p, _a1) };
            if (p.failure != 0i64) {
                break;
            }
            let mut top: i64 = (((frames).len() as i64)).wrapping_sub(1i64);
            { let _ix2 = (frames[(top) as usize].last) as usize; let _rhs3 = branch; p.terms[_ix2].next = _rhs3; }
            frames[(top) as usize].last = branch;
            frames[(top) as usize].tail = 0i64;
            continue;
        }
        if (c == 41i64) {
            if (((frames).len() as i64) == 1i64) {
                break;
            }
            p.pos = (p.pos).wrapping_add(1i64);
            close_group(p, &mut frames);
            continue;
        }
        if (c == 40i64) {
            p.pos = (p.pos).wrapping_add(1i64);
            open_group(p, &mut frames);
            continue;
        }
        let mut before: i64 = ((p.groups).len() as i64);
        let mut t: Term = atom(p);
        if (p.failure != 0i64) {
            break;
        }
        t.first_group = before;
        t.last_group = (((p.groups).len() as i64)).wrapping_sub(1i64);
        quantifier(p, &mut t);
        if (p.failure != 0i64) {
            break;
        }
        append_term(p, &mut frames, t);
    }
    return root;
}

pub fn put_term(p: &mut Parser, mut t: Term) -> i64 {
    if !(spend(p, 1i64)) {
        return 0i64;
    }
    let mut n: i64 = ((p.terms).len() as i64);
    if (n >= 1048576i64) {
        problem(p, b"Regular expression size limit exceeded" as &[u8], 2i64);
        return 0i64;
    }
    (p.terms).push(t);
    return n;
}

pub fn peek(p: &Parser, delta: i64) -> i64 {
    return if ((p.pos).wrapping_add(delta) < ((p.input).len() as i64)) {
        ((p.input[((p.pos).wrapping_add(delta)) as usize]) as i64)
    } else { -1i64 };
}

pub fn close_group(p: &mut Parser, frames: &mut bbp_rt::ArenaVec<ParseFrame>) {
    let mut f: ParseFrame = (frames).pop_checked();
    p.modifiers = f.old_modifiers;
    let mut t: Term = Term { kind: f.kind, a: f.first, b: f.id, flags: f.flags, next: 0i64, first_group: f.before_group, last_group: (((p.groups).len() as i64)).wrapping_sub(1i64), min_count: -1i64, max_count: 0i64, greedy: true, };
    quantifier(p, &mut t);
    if (p.failure != 0i64) {
        return;
    }
    append_term(p, frames, t);
}

pub fn quantifier(p: &mut Parser, term: &mut Term) {
    let mut low: i64 = 0i64;
    let mut high: i64 = 4294967295i64;
    let mut saved: i64 = p.pos;
    if eat(p, 63i64) {
        high = 1i64;
    } else if eat(p, 43i64) {
        low = 1i64;
    } else if eat(p, 42i64) {
    } else if eat(p, 123i64) {
        { let (_ma0_0, _ma0_1) = repeat_bounds(p); low = _ma0_0; high = _ma0_1; }
        if (low < 0i64) {
            p.pos = saved;
            if p.unicode {
                if (term.kind == Atom::Assert) {
                    problem(p, b"Lone quantifier brackets" as &[u8], 1i64);
                } else {
                    problem(p, b"Incomplete quantifier" as &[u8], 1i64);
                }
            }
            return;
        }
        if (high < low) {
            problem(p, b"Numbers out of order in quantifier" as &[u8], 1i64);
            return;
        }
    } else {
        return;
    }
    if (term.kind == Atom::Assert) {
        problem(p, b"Nothing to repeat" as &[u8], 1i64);
        return;
    }
    if ((term.kind == Atom::Behind) || ((term.kind == Atom::Look) && p.unicode)) {
        problem(p, b"Invalid quantifier" as &[u8], 1i64);
        return;
    }
    term.min_count = low;
    term.max_count = high;
    term.greedy = !(eat(p, 63i64));
}

pub fn eat(p: &mut Parser, c: i64) -> bool {
    if (peek(&*(p), 0i64) != c) {
        return false;
    }
    p.pos = (p.pos).wrapping_add(1i64);
    return true;
}

pub fn repeat_bounds(p: &mut Parser) -> (i64, i64) {
    let mut low: i64 = number(p);
    let mut high: i64 = low;
    if eat(p, 44i64) {
        high = number(p);
        if (high < 0i64) {
            high = 4294967295i64;
        }
    }
    if ((low < 0i64) || !(eat(p, 125i64))) {
        return (-1i64, -1i64);
    }
    return (low, high);
}

pub fn number(p: &mut Parser) -> i64 {
    let mut start: i64 = p.pos;
    let mut n: i64 = 0i64;
    while (crate::js_lexer::digit(peek(&*(p), 0i64)) < 10i64) {
        n = crate::gs_std_std::min__i64(4294967294i64, (((n).wrapping_mul(10i64)).wrapping_add(take(p))).wrapping_sub(48i64));
    }
    return if (start == p.pos) {
        -1i64
    } else { n };
}

pub fn take(p: &mut Parser) -> i64 {
    if (p.pos >= ((p.input).len() as i64)) {
        return -1i64;
    }
    let mut ch: u16 = p.input[(p.pos) as usize];
    p.pos = (p.pos).wrapping_add(1i64);
    return ((ch) as i64);
}

pub fn append_term(p: &mut Parser, frames: &mut bbp_rt::ArenaVec<ParseFrame>, mut t: Term) {
    let mut item: i64 = put_term(p, t);
    if (p.failure != 0i64) {
        return;
    }
    let mut top: i64 = (((frames).len() as i64)).wrapping_sub(1i64);
    if (frames[(top) as usize].tail == 0i64) {
        { let _ix0 = (frames[(top) as usize].last) as usize; let _rhs1 = item; p.terms[_ix0].a = _rhs1; }
    } else {
        { let _ix2 = (frames[(top) as usize].tail) as usize; let _rhs3 = item; p.terms[_ix2].next = _rhs3; }
    }
    frames[(top) as usize].tail = item;
}

pub fn open_group(p: &mut Parser, frames: &mut bbp_rt::ArenaVec<ParseFrame>) {
    if !(spend(p, 1i64)) {
        return;
    }
    let mut before_group: i64 = ((p.groups).len() as i64);
    let mut old: i64 = p.modifiers;
    let mut capture: bool = true;
    let mut kind: Atom = Atom::Group;
    let mut negative: bool = false;
    let mut name: Name = Name { start: 0i64, count: 0i64, };
    if eat(p, 63i64) {
        capture = false;
        if eat(p, 60i64) {
            if ((peek(&*(p), 0i64) == 61i64) || (peek(&*(p), 0i64) == 33i64)) {
                kind = Atom::Behind;
                negative = (take(p) == 33i64);
            } else {
                name = read_name(p);
                capture = true;
            }
        } else if ((peek(&*(p), 0i64) == 61i64) || (peek(&*(p), 0i64) == 33i64)) {
            kind = Atom::Look;
            negative = (take(p) == 33i64);
        } else if !(eat(p, 58i64)) {
            group_modifiers(p);
        }
    }
    if (p.failure != 0i64) {
        return;
    }
    let mut id: i64 = 0i64;
    if capture {
        id = ((p.groups).len() as i64);
        (p.groups).push(name);
    }
    let mut branch: i64 = { let _a0 = Term { kind: Atom::Alternative, a: 0i64, b: 0i64, flags: 0i64, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, }; put_term(p, _a0) };
    if (p.failure != 0i64) {
        return;
    }
    let mut flags: i64 = if ((kind != Atom::Group) && negative) {
        32i64
    } else { 0i64 };
    { let _pv1 = ParseFrame { first: branch, last: branch, tail: 0i64, old_modifiers: old, before_group: before_group, id: id, flags: flags, kind: kind, }; (frames).push(_pv1) };
}

pub fn read_name(p: &mut Parser) -> Name {
    let mut start: i64 = ((p.names).len() as i64);
    while ((peek(&*(p), 0i64) != -1i64) && (peek(&*(p), 0i64) != 62i64)) {
        let mut c: i64 = point(p);
        if ((c == 92i64) && eat(p, 117i64)) {
            c = unicode_escape(p);
        }
        if !(crate::js_lexer::identifier_char(c, (((p.names).len() as i64) == start))) {
            problem(p, b"Invalid capture group name" as &[u8], 1i64);
            return Name { start: 0i64, count: 0i64, };
        }
        crate::js_lexer::append_point(&mut p.names, c);
    }
    if (!(eat(p, 62i64)) || (((p.names).len() as i64) == start)) {
        problem(p, b"Invalid capture group name" as &[u8], 1i64);
    }
    return Name { start: start, count: (((p.names).len() as i64)).wrapping_sub(start), };
}

pub fn point(p: &mut Parser) -> i64 {
    let mut c: i64 = take(p);
    if ((((p.unicode && (c >= 55296i64)) && (c <= 56319i64)) && (peek(&*(p), 0i64) >= 56320i64)) && (peek(&*(p), 0i64) <= 57343i64)) {
        let mut trail: i64 = take(p);
        return (((65536i64).wrapping_add(((c).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add(trail)).wrapping_sub(56320i64);
    }
    return c;
}

pub fn unicode_escape(p: &mut Parser) -> i64 {
    let mut brace: bool = (peek(&*(p), 0i64) == 123i64);
    let mut c: i64 = hex(p, 4i64);
    if (c < 0i64) {
        return 117i64;
    }
    if ((((((p.unicode && !(brace)) && (c >= 55296i64)) && (c <= 56319i64)) && (peek(&*(p), 0i64) == 92i64)) && (peek(&*(p), 1i64) == 117i64)) && (peek(&*(p), 2i64) != 123i64)) {
        let mut saved: i64 = p.pos;
        p.pos = (p.pos).wrapping_add(2i64);
        let mut d: i64 = hex(p, 4i64);
        if ((d >= 56320i64) && (d <= 57343i64)) {
            return (((65536i64).wrapping_add(((c).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add(d)).wrapping_sub(56320i64);
        }
        p.pos = saved;
    }
    return c;
}

pub fn hex(p: &mut Parser, length: i64) -> i64 {
    let mut start: i64 = p.pos;
    let mut brace: bool = (((length == 4i64) && p.unicode) && eat(p, 123i64));
    let mut digits: i64 = p.pos;
    let mut code: i64 = 0i64;
    while ((brace || ((p.pos).wrapping_sub(digits) < length)) && (crate::js_lexer::digit(peek(&*(p), 0i64)) < 16i64)) {
        code = crate::gs_std_std::min__i64(1114112i64, ((code).wrapping_mul(16i64)).wrapping_add(crate::js_lexer::digit(take(p))));
    }
    if (((brace && ((digits == p.pos) || !(eat(p, 125i64)))) || (!(brace) && ((p.pos).wrapping_sub(digits) != length))) || (code > 1114111i64)) {
        p.pos = start;
        if p.unicode {
            problem(p, b"Invalid escape" as &[u8], 1i64);
        }
        return -1i64;
    }
    return code;
}

pub fn group_modifiers(p: &mut Parser) {
    let mut enable: i64 = 0i64;
    let mut disable: i64 = 0i64;
    let mut removing: bool = false;
    while ((peek(&*(p), 0i64) != 58i64) && (peek(&*(p), 0i64) >= 0i64)) {
        let mut c: i64 = take(p);
        if ((c == 45i64) && !(removing)) {
            removing = true;
            continue;
        }
        let mut bit: i64 = match c {
            105i64 => 1i64,
            109i64 => 2i64,
            115i64 => 4i64,
            _ => 0i64,
        };
        if (bit == 0i64) {
            problem(p, b"Invalid group" as &[u8], 1i64);
            return;
        }
        if (((enable | disable) & bit) != 0i64) {
            problem(p, b"Repeated flag in flag group" as &[u8], 1i64);
            return;
        }
        if removing {
            disable |= bit;
        } else {
            enable |= bit;
        }
    }
    if (!(eat(p, 58i64)) || (removing && (disable == 0i64))) {
        problem(p, b"Invalid group" as &[u8], 1i64);
        return;
    }
    p.modifiers = ((p.modifiers | enable) & !(disable));
}

pub fn atom(p: &mut Parser) -> Term {
    let mut c: i64 = point(p);
    let mut fold: i64 = (p.modifiers & 1i64);
    let mut boundary: i64 = (fold | (p.modifiers & 2i64));
    if (c == 91i64) {
        return character_class(p);
    }
    if (c == 46i64) {
        return Term { kind: Atom::Dot, a: 0i64, b: 0i64, flags: (p.modifiers & 4i64), next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, };
    }
    if ((c == 94i64) || (c == 36i64)) {
        return Term { kind: Atom::Assert, a: if (c == 94i64) {
            0i64
        } else { 1i64 }, b: 0i64, flags: boundary, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, };
    }
    if (c == 92i64) {
        let mut after: i64 = peek(&*(p), 0i64);
        if ((after == 98i64) || (after == 66i64)) {
            p.pos = (p.pos).wrapping_add(1i64);
            return Term { kind: Atom::Assert, a: if (after == 98i64) {
                2i64
            } else { 3i64 }, b: 0i64, flags: boundary, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, };
        }
        if ((after >= 49i64) && (after <= 57i64)) {
            let mut saved: i64 = p.pos;
            let mut ref_: i64 = number(p);
            if (ref_ <= p.total_groups) {
                return Term { kind: Atom::Backreference, a: ref_, b: 0i64, flags: fold, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, };
            }
            if p.unicode {
                problem(p, b"Invalid backreference" as &[u8], 1i64);
            }
            p.pos = saved;
        }
        if ((after == 107i64) && (p.unicode || p.named)) {
            p.pos = (p.pos).wrapping_add(1i64);
            if !(eat(p, 60i64)) {
                problem(p, b"Invalid named backreference" as &[u8], 1i64);
            }
            let mut key: Name = read_name(p);
            return Term { kind: Atom::Backreference, a: key.start, b: key.count, flags: fold, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, };
        }
        let mut start: i64 = ((p.members).len() as i64);
        let mut literal: i64 = escape(p, false);
        if (literal < 0i64) {
            let mut kind: Atom = if ((p.flags & 64i64) != 0i64) {
                Atom::Set
            } else { Atom::Class };
            return Term { kind: kind, a: start, b: (((p.members).len() as i64)).wrapping_sub(start), flags: fold, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, };
        }
        return Term { kind: Atom::Char, a: literal, b: 0i64, flags: fold, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, };
    }
    if ((c == 123i64) && !(p.unicode)) {
        let mut saved: i64 = p.pos;
        let (mut low, _) = repeat_bounds(p);
        p.pos = saved;
        if (low >= 0i64) {
            problem(p, b"Nothing to repeat" as &[u8], 1i64);
        }
    }
    if (((c == 42i64) || (c == 43i64)) || (c == 63i64)) {
        problem(p, b"Nothing to repeat" as &[u8], 1i64);
    }
    if (p.unicode && ((c == 123i64) || (c == 125i64))) {
        problem(p, b"Lone quantifier brackets" as &[u8], 1i64);
    }
    if (p.unicode && (c == 93i64)) {
        problem(p, b"Invalid regular expression character" as &[u8], 1i64);
    }
    return Term { kind: Atom::Char, a: c, b: 0i64, flags: fold, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, };
}

pub fn character_class(p: &mut Parser) -> Term {
    if ((p.flags & 64i64) != 0i64) {
        return crate::regexp_sets::unicode_set(p);
    }
    let mut first: i64 = ((p.members).len() as i64);
    let mut inverted: bool = eat(p, 94i64);
    while (((peek(&*(p), 0i64) >= 0i64) && (peek(&*(p), 0i64) != 93i64)) && (p.failure == 0i64)) {
        let mut a: i64 = class_character(p);
        if (((peek(&*(p), 0i64) == 45i64) && (peek(&*(p), 1i64) != 93i64)) && (peek(&*(p), 1i64) >= 0i64)) {
            p.pos = (p.pos).wrapping_add(1i64);
            let mut b: i64 = class_character(p);
            if ((a < 0i64) || (b < 0i64)) {
                if p.unicode {
                    problem(p, b"Invalid character class range" as &[u8], 1i64);
                    break;
                }
                if (a >= 0i64) {
                    member(p, 17i64, a, a);
                }
                member(p, 17i64, 45i64, 45i64);
                if (b >= 0i64) {
                    member(p, 17i64, b, b);
                }
            } else if (b < a) {
                problem(p, b"Range out of order in character class" as &[u8], 1i64);
                break;
            } else {
                member(p, 17i64, a, b);
            }
        } else if (a >= 0i64) {
            member(p, 17i64, a, a);
        }
    }
    if !(eat(p, 93i64)) {
        problem(p, b"Unterminated character class" as &[u8], 1i64);
    }
    let mut flags: i64 = (p.modifiers & 1i64);
    return Term { kind: Atom::Class, a: first, b: (((p.members).len() as i64)).wrapping_sub(first), flags: if inverted {
        (flags | 8i64)
    } else { flags }, next: 0i64, first_group: 0i64, last_group: 0i64, min_count: -1i64, max_count: 0i64, greedy: true, };
}

pub fn member(p: &mut Parser, kind: i64, a: i64, b: i64) {
    if !(spend(p, 1i64)) {
        return;
    }
    if (((p.members).len() as i64) >= 1048576i64) {
        problem(p, b"Regular expression member limit exceeded" as &[u8], 2i64);
        return;
    }
    { let _pv0 = Op { kind: kind, flags: 0i64, a: a, b: b, c: 0i64, d: 0i64, }; (p.members).push(_pv0) };
}

pub fn escape(p: &mut Parser, bracket: bool) -> i64 {
    let mut c: i64 = point(p);
    if (c < 0i64) {
        problem(p, b"Trailing backslash" as &[u8], 1i64);
        return -1i64;
    }
    let mut kind: i64 = match c {
        100i64 => 0i64,
        68i64 => 1i64,
        119i64 => 2i64,
        87i64 => 3i64,
        115i64 => 4i64,
        83i64 => 5i64,
        _ => -1i64,
    };
    if (kind >= 0i64) {
        member(p, 18i64, kind, 0i64);
        return -1i64;
    }
    if (((c == 112i64) || (c == 80i64)) && p.unicode) {
        { let _a0 = (c == 80i64); property(p, _a0, bracket) };
        return -1i64;
    }
    if (c == 117i64) {
        return unicode_escape(p);
    }
    if (c == 120i64) {
        let mut n: i64 = hex(p, 2i64);
        return if (n < 0i64) {
            120i64
        } else { n };
    }
    if (c == 110i64) {
        return 10i64;
    }
    if (c == 114i64) {
        return 13i64;
    }
    if (c == 102i64) {
        return 12i64;
    }
    if (c == 116i64) {
        return 9i64;
    }
    if (c == 118i64) {
        return 11i64;
    }
    if (c == 98i64) {
        return 8i64;
    }
    if ((c == 99i64) && (((peek(&*(p), 0i64) >= 97i64) && (peek(&*(p), 0i64) <= 122i64)) || ((peek(&*(p), 0i64) >= 65i64) && (peek(&*(p), 0i64) <= 90i64)))) {
        return (take(p) & 31i64);
    }
    if ((c == 99i64) && !(p.unicode)) {
        if (bracket && ((crate::js_lexer::digit(peek(&*(p), 0i64)) < 10i64) || (peek(&*(p), 0i64) == 95i64))) {
            return (take(p) & 31i64);
        }
        p.pos = (p.pos).wrapping_sub(1i64);
        return 92i64;
    }
    if ((c == 48i64) && (crate::js_lexer::digit(peek(&*(p), 0i64)) >= 10i64)) {
        return 0i64;
    }
    if (!(p.unicode) && (crate::js_lexer::digit(c) <= 7i64)) {
        let mut value: i64 = crate::js_lexer::digit(c);
        let mut count: i64 = if (value < 4i64) {
            2i64
        } else { 1i64 };
        for i in 0i64..(count) {
            if (crate::js_lexer::digit(peek(&*(p), 0i64)) > 7i64) {
                break;
            }
            value = ((8i64).wrapping_mul(value)).wrapping_add(crate::js_lexer::digit(take(p)));
        }
        return value;
    }
    if p.unicode {
        for &ok in (b"^$\\.*+?()[]{}|/" as &[u8])[..].iter() {
            if (c == ((ok) as i64)) {
                return c;
            }
        }
        if (bracket && (c == 45i64)) {
            return c;
        }
        if (bracket && ((p.flags & 64i64) != 0i64)) {
            for &ok in (b"&-!#%,:;<=>@`~" as &[u8])[..].iter() {
                if (c == ((ok) as i64)) {
                    return c;
                }
            }
        }
        problem(p, b"Invalid escape" as &[u8], 1i64);
    }
    return c;
}

pub fn property(p: &mut Parser, invert: bool, bracket: bool) {
    if !(eat(p, 123i64)) {
        problem(p, b"Invalid Unicode property escape" as &[u8], 1i64);
        return;
    }
    let mut key: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    while ((peek(&*(p), 0i64) != 125i64) && (peek(&*(p), 0i64) >= 0i64)) {
        let mut c: i64 = take(p);
        if (c > 127i64) {
            problem(p, b"Invalid Unicode property name" as &[u8], 1i64);
            return;
        }
        { let _pv0 = ((c) as u8); (key).push(_pv0) };
    }
    if !(eat(p, 125i64)) {
        problem(p, b"Unterminated Unicode property escape" as &[u8], 1i64);
        return;
    }
    let mut sets: bool = ((p.flags & 64i64) != 0i64);
    if (sets && crate::regexp_sets::string_property(p, &(key)[..], invert)) {
        return;
    }
    let mut group: crate::regexp_properties::Group = crate::regexp_properties::Group::Binary;
    let mut start: i64 = 0i64;
    for (_i1, &c) in (key)[..].iter().enumerate() {
        let i: i64 = _i1 as i64;
        if (c != 61u8) {
            continue;
        }
        let mut prefix: &mut [u8] = &mut (key)[..(i) as usize];
        start = (i).wrapping_add(1i64);
        if ((&(prefix)[..] == &(b"gc" as &[u8])[..]) || (&(prefix)[..] == &(b"General_Category" as &[u8])[..])) {
            group = crate::regexp_properties::Group::Category;
        } else if ((&(prefix)[..] == &(b"sc" as &[u8])[..]) || (&(prefix)[..] == &(b"Script" as &[u8])[..])) {
            group = crate::regexp_properties::Group::Script;
        } else if ((&(prefix)[..] == &(b"scx" as &[u8])[..]) || (&(prefix)[..] == &(b"Script_Extensions" as &[u8])[..])) {
            group = crate::regexp_properties::Group::ScriptExtensions;
        } else {
            if bracket {
                problem(p, b"Invalid property name in character class" as &[u8], 1i64);
            } else {
                problem(p, b"Unknown Unicode property" as &[u8], 1i64);
            }
            return;
        }
        break;
    }
    for &row in (crate::regexp_properties::PROPERTIES)[..].iter() {
        if ((row.group != group) && !(((start == 0i64) && (row.group == crate::regexp_properties::Group::Category)))) {
            continue;
        }
        if !(alias(row.aliases, &(key)[(start) as usize..])) {
            continue;
        }
        if sets {
            if !({ let _a2 = ((row.count) as i64); crate::regexp_sets::set_budget(p, _a2) }) {
                return;
            }
            { let _a3 = (((row.count / 2u32)) as i64); member(p, 28i64, _a3, 0i64) };
        }
        let mut next: i64 = 0i64;
        for i in 0u32..((row.count / 2u32)) {
            let mut j: u32 = (row.start).wrapping_add((2u32).wrapping_mul(i));
            let mut a: u32 = crate::regexp_properties::RANGES[(j) as usize];
            let mut b: u32 = crate::regexp_properties::RANGES[((j).wrapping_add(1u32)) as usize];
            if (sets || !(invert)) {
                member(p, 17i64, ((a) as i64), ((b) as i64));
            } else if (next < ((a) as i64)) {
                { let _a4 = (((a).wrapping_sub(1u32)) as i64); member(p, 17i64, next, _a4) };
            }
            if (p.failure != 0i64) {
                return;
            }
            next = (((b) as i64)).wrapping_add(1i64);
        }
        if (sets && invert) {
            member(p, 35i64, 0i64, 0i64);
        } else if (invert && (next <= 1114111i64)) {
            member(p, 17i64, next, 1114111i64);
        }
        return;
    }
    if bracket {
        problem(p, b"Invalid property name in character class" as &[u8], 1i64);
    } else {
        problem(p, b"Unknown Unicode property" as &[u8], 1i64);
    }
}

pub fn alias(list: &[u8], key: &[u8]) -> bool {
    let mut start: i64 = 0i64;
    for i in 0i64..((((list).len() as i64)).wrapping_add(1i64)) {
        if ((i == ((list).len() as i64)) || (bbp_rt::idx_nobc(&(list)[..], (i) as usize) == 44u8)) {
            if (&(&(list)[(start) as usize..(i) as usize])[..] == &(key)[..]) {
                return true;
            }
            start = (i).wrapping_add(1i64);
        }
    }
    return false;
}

pub fn class_character(p: &mut Parser) -> i64 {
    if eat(p, 92i64) {
        return escape(p, true);
    }
    return point(p);
}

