// Emitted from crates/big-boy-pants-js/src/js_image.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Handler {
    Catch,
    Finally,
    Pending,
}
unsafe impl bbp_rt::Pod for Handler {}
impl bbp_rt::GooseDisplay for Handler {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Handler::Catch => b"Handler.Catch",
            Handler::Finally => b"Handler.Finally",
            Handler::Pending => b"Handler.Pending",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Instruction {
    pub descriptor: u32,
    pub operand: u32,
    pub start: u32,
    pub end: u32,
    pub pc: u32,
}
unsafe impl bbp_rt::Pod for Instruction {}
impl Default for Instruction {
    fn default() -> Self {
        Self {
            descriptor: 0u32,
            operand: 0u32,
            start: 0u32,
            end: 0u32,
            pc: 0u32,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Jump {
    pub instruction: i64,
    pub level: i64,
    pub continuing: bool,
}
unsafe impl bbp_rt::Pod for Jump {}
impl Default for Jump {
    fn default() -> Self {
        Self {
            instruction: 0i64,
            level: 0i64,
            continuing: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Control {
    pub loop_body: bool,
    pub switch_body: bool,
    pub label: crate::js_lexer::Token,
    pub handlers: i64,
    pub iterator: bool,
}
unsafe impl bbp_rt::Pod for Control {}
impl Default for Control {
    fn default() -> Self {
        Self {
            loop_body: false,
            switch_body: false,
            label: crate::js_lexer::Token::default(),
            handlers: 0i64,
            iterator: false,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Output {
    pub rows: bbp_rt::ArenaVec<u32>,
    pub constants: bbp_rt::ArenaVec<u32>,
    pub children: bbp_rt::ArenaVec<u32>,
    pub ops: bbp_rt::ArenaVec<Instruction>,
    pub units: bbp_rt::ArenaVec<u16>,
    pub sites: bbp_rt::ArenaVec<u32>,
    pub sources: bbp_rt::ArenaVec<u32>,
    pub records: bbp_rt::ArenaVec<u8>,
    pub patterns: bbp_rt::ArenaVec<u32>,
    pub pattern_ops: bbp_rt::ArenaVec<u32>,
    pub pattern_units: bbp_rt::ArenaVec<u16>,
    pub id: i64,
    pub pc: i64,
    pub locals: i64,
    pub strict: bool,
    pub constants_start: i64,
    pub children_start: i64,
    pub ops_start: i64,
    pub token: crate::js_lexer::Token,
    pub jumps: bbp_rt::ArenaVec<Jump>,
    pub controls: bbp_rt::ArenaVec<Control>,
    pub early: bbp_rt::ArenaVec<i64>,
    pub excluded: bbp_rt::ArenaVec<i64>,
    pub handlers: bbp_rt::ArenaVec<Handler>,
    pub invalid: bool,
    pub const_buckets: bbp_rt::ArenaVec<u32>,
}
impl Default for Output {
    fn default() -> Self {
        Self {
            rows: bbp_rt::ArenaVec::new(),
            constants: bbp_rt::ArenaVec::new(),
            children: bbp_rt::ArenaVec::new(),
            ops: bbp_rt::ArenaVec::new(),
            units: bbp_rt::ArenaVec::new(),
            sites: bbp_rt::ArenaVec::new(),
            sources: bbp_rt::ArenaVec::new(),
            records: bbp_rt::ArenaVec::new(),
            patterns: bbp_rt::ArenaVec::new(),
            pattern_ops: bbp_rt::ArenaVec::new(),
            pattern_units: bbp_rt::ArenaVec::new(),
            id: 0i64,
            pc: 0i64,
            locals: 0i64,
            strict: false,
            constants_start: 0i64,
            children_start: 0i64,
            ops_start: 0i64,
            token: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, },
            jumps: bbp_rt::ArenaVec::new(),
            controls: bbp_rt::ArenaVec::new(),
            early: bbp_rt::ArenaVec::new(),
            excluded: bbp_rt::ArenaVec::new(),
            handlers: bbp_rt::ArenaVec::new(),
            invalid: false,
            const_buckets: bbp_rt::ArenaVec::new(),
        }
    }
}

pub fn begin_function(p: &mut crate::js_syntax::Tree, o: &mut Output, id: i64) {
    let mut f: crate::js_syntax::Function = p.functions[(id) as usize];
    o.id = id;
    o.pc = 0i64;
    o.strict = f.strict;
    o.locals = f.locals;
    o.constants_start = (((o.constants).len() as i64) / 3i64);
    o.children_start = ((o.children).len() as i64);
    o.ops_start = ((o.ops).len() as i64);
    o.token = p.nodes[(f.node) as usize].tok;
    o.const_buckets.clear();
}

pub fn emit(o: &mut Output, op: i64, arg: i64) -> i64 {
    let mut at: i64 = ((o.ops).len() as i64);
    let mut code: i64 = crate::export_schema::export_descriptor(op);
    if ((((code < 0i64) || (arg < 0i64)) || (((code).wrapping_shr((16i64) as u32) == 2i64) && (arg > 65535i64))) || (at >= 16777216i64)) {
        o.invalid = true;
        return -1i64;
    }
    { let _pv0 = Instruction { descriptor: ((code) as u32), operand: ((arg) as u32), start: ((o.token.start) as u32), end: ((o.token.end) as u32), pc: ((o.pc) as u32), }; (o.ops).push(_pv0) };
    o.pc = (o.pc).wrapping_add((1i64).wrapping_add((code).wrapping_shr((16i64) as u32)));
    return at;
}

pub fn name_op(p: &mut crate::js_syntax::Tree, o: &mut Output, op: i64, mut t: crate::js_lexer::Token) {
    let mut k: i64 = name_index(p, o, t);
    emit(o, op, k);
}

pub fn name_index(p: &mut crate::js_syntax::Tree, o: &mut Output, mut t: crate::js_lexer::Token) -> i64 {
    let mut first: i64 = ((o.units).len() as i64);
    add_name(p, o, t);
    return finish_string(o, first);
}

pub fn add_name(p: &mut crate::js_syntax::Tree, o: &mut Output, mut t: crate::js_lexer::Token) {
    let s: &[u8] = crate::js_syntax::text(&*(p), t);
    if (t.kind == crate::js_lexer::Lexeme::String) {
        if !({ let _a0 = o.strict; crate::js_lexer::decode(&mut o.units, &(s)[(1i64) as usize..((((s).len() as i64)).wrapping_sub(1i64)) as usize], true, _a0) }) {
            crate::js_syntax::fail_at(p, t, b"Invalid string escape" as &[u8], false);
        }
    } else if (t.kind == crate::js_lexer::Lexeme::Number) {
        let mut n: f64 = { let _a1 = o.strict; numeric_value(p, t, _a1) };
        let mut digits: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        crate::number_text::append_decimal(&mut digits, n);
        crate::js_lexer::decode(&mut o.units, &(digits)[..], false, true);
    } else if !({ let _a2 = t.escaped; crate::js_lexer::decode(&mut o.units, s, _a2, true) }) {
        crate::js_syntax::fail_at(p, t, b"Invalid identifier escape" as &[u8], false);
    }
}

pub fn numeric_value(p: &mut crate::js_syntax::Tree, mut tok: crate::js_lexer::Token, strict: bool) -> f64 {
    let s: &[u8] = crate::js_syntax::text(&*(p), tok);
    let mut t: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    if (((((s).len() as i64) > 1i64) && (bbp_rt::idx_nobc(&(s)[..], (0i64) as usize) == 48u8)) && (crate::js_lexer::digit(((bbp_rt::idx_nobc(&(s)[..], (1i64) as usize)) as i64)) < 10i64)) {
        if strict {
            crate::js_syntax::fail_at(p, tok, b"Leading zero in strict numeric literal" as &[u8], false);
            return 0.0f64;
        }
        let mut octal: bool = true;
        for &c in (s)[..].iter() {
            if (crate::js_lexer::digit(((c) as i64)) >= 8i64) {
                octal = false;
                break;
            }
        }
        if octal {
            (t).append_slice(&(b"0o" as &[u8])[..]);
        }
    }
    for &c in (s)[..].iter() {
        if (c != 95u8) {
            (t).push(c);
        }
    }
    let mut value: f64 = crate::number_text::parse_literal(&(t)[..]);
    if (value != value) {
        crate::js_syntax::fail_at(p, tok, b"Invalid numeric literal" as &[u8], false);
    }
    return value;
}

fn const_hash_scalar(tag: u32, a: u32, b: u32) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325u64;
    h = (h ^ (tag as u64)).wrapping_mul(0x100000001b3u64);
    h = (h ^ (a as u64)).wrapping_mul(0x100000001b3u64);
    h = (h ^ (b as u64)).wrapping_mul(0x100000001b3u64);
    h ^ (h >> 32)
}

fn const_hash_units(units: &[u16]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325u64;
    h = (h ^ 4u64).wrapping_mul(0x100000001b3u64);
    h = (h ^ (units.len() as u64)).wrapping_mul(0x100000001b3u64);
    for &u in units.iter() {
        h = (h ^ (u as u64)).wrapping_mul(0x100000001b3u64);
    }
    h ^ (h >> 32)
}

fn const_rehash(o: &mut Output, new_cap: usize) {
    let mut buckets: bbp_rt::ArenaVec<u32> = bbp_rt::ArenaVec::new();
    for _ in 0..new_cap {
        buckets.push(0u32);
    }
    let mask = new_cap - 1;
    let total = (o.constants.len() / 3) as i64;
    let count = total - o.constants_start;
    for local in 0..count {
        let row = ((o.constants_start + local) * 3) as usize;
        let tag = o.constants[row];
        let a = o.constants[row + 1];
        let b = o.constants[row + 2];
        let h = if tag == 4u32 {
            let start = a as usize;
            let end = start + (b as usize);
            const_hash_units(&o.units[start..end])
        } else if tag == 1u32 || tag == 2u32 || tag == 3u32 || tag == 6u32 {
            const_hash_scalar(tag, a, b)
        } else {
            continue;
        };
        let mut slot = (h as usize) & mask;
        while buckets[slot] != 0u32 {
            slot = (slot + 1) & mask;
        }
        buckets[slot] = (local + 1) as u32;
    }
    o.const_buckets = buckets;
}

fn const_ensure_capacity(o: &mut Output) {
    let count = (o.constants.len() / 3) as i64 - o.constants_start;
    let cap = o.const_buckets.len();
    if cap == 0 {
        for _ in 0..64 {
            o.const_buckets.push(0u32);
        }
    } else if ((count + 1) as usize).saturating_mul(2) > cap {
        const_rehash(o, cap * 2);
    }
}

fn const_insert(o: &mut Output, local: i64, h: u64) {
    let mask = o.const_buckets.len() - 1;
    let mut slot = (h as usize) & mask;
    while o.const_buckets[slot] != 0u32 {
        slot = (slot + 1) & mask;
    }
    o.const_buckets[slot] = (local + 1) as u32;
}

pub fn finish_string(o: &mut Output, first: i64) -> i64 {
    let mut count: i64 = (((o.units).len() as i64)).wrapping_sub(first);
    if o.const_buckets.len() > 0 {
        let h = const_hash_units(&o.units[first as usize..]);
        let mask = o.const_buckets.len() - 1;
        let mut slot = (h as usize) & mask;
        loop {
            let entry = o.const_buckets[slot];
            if entry == 0u32 {
                break;
            }
            let local = (entry - 1u32) as i64;
            let row = ((o.constants_start + local) * 3) as usize;
            if o.constants[row] == 4u32 && (o.constants[row + 2] as i64) == count {
                let base = o.constants[row + 1] as usize;
                if &o.units[base..base + count as usize] == &o.units[first as usize..] {
                    o.units.truncate_checked(first as usize);
                    return local;
                }
            }
            slot = (slot + 1) & mask;
        }
    }
    return constant_index(o, 4i64, first, count);
}

pub fn constant_index(o: &mut Output, tag: i64, a: i64, b: i64) -> i64 {
    let tag_u = tag as u32;
    let a_u = a as u32;
    let b_u = b as u32;
    if tag_u == 1u32 || tag_u == 2u32 || tag_u == 3u32 || tag_u == 6u32 {
        let h = const_hash_scalar(tag_u, a_u, b_u);
        if o.const_buckets.len() > 0 {
            let mask = o.const_buckets.len() - 1;
            let mut slot = (h as usize) & mask;
            loop {
                let entry = o.const_buckets[slot];
                if entry == 0u32 {
                    break;
                }
                let local = (entry - 1u32) as i64;
                let row = ((o.constants_start + local) * 3) as usize;
                if o.constants[row] == tag_u && o.constants[row + 1] == a_u && o.constants[row + 2] == b_u {
                    return local;
                }
                slot = (slot + 1) & mask;
            }
        }
        const_ensure_capacity(o);
        let mut i: i64 = ((((o.constants).len() as i64) / 3i64)).wrapping_sub(o.constants_start);
        o.constants.push(tag_u);
        o.constants.push(a_u);
        o.constants.push(b_u);
        const_insert(o, i, h);
        return i;
    }
    if tag_u == 4u32 {
        const_ensure_capacity(o);
        let mut i: i64 = ((((o.constants).len() as i64) / 3i64)).wrapping_sub(o.constants_start);
        o.constants.push(tag_u);
        o.constants.push(a_u);
        o.constants.push(b_u);
        let start = a_u as usize;
        let end = start + (b_u as usize);
        let h = const_hash_units(&o.units[start..end]);
        const_insert(o, i, h);
        return i;
    }
    let mut i: i64 = ((((o.constants).len() as i64) / 3i64)).wrapping_sub(o.constants_start);
    o.constants.push(tag_u);
    o.constants.push(a_u);
    o.constants.push(b_u);
    return i;
}

pub fn patch(o: &mut Output, instruction: i64, pc: i64) {
    if (instruction >= 0i64) {
        { let _ix0 = (instruction) as usize; let _rhs1 = ((if (pc >= 0i64) {
            pc
        } else { o.pc }) as u32); o.ops[_ix0].operand = _rhs1; }
    }
}

pub fn temp(o: &mut Output) -> i64 {
    let mut i: i64 = o.locals;
    o.locals = (o.locals).wrapping_add(1i64);
    return i;
}

pub fn push_number(o: &mut Output, n: f64) {
    let mut bits: u64 = crate::number_text::bits(n);
    let mut index: i64 = { let _a0 = (((bits & 4294967295u64)) as i64); let _a1 = (((bits).wrapping_shr((32i64) as u32)) as i64); constant_index(o, 3i64, _a0, _a1) };
    emit(o, 1i64, index);
}

pub fn bigint_literal(p: &mut crate::js_syntax::Tree, o: &mut Output, mut t: crate::js_lexer::Token) {
    let s: &[u8] = crate::js_syntax::text(&*(p), t);
    let mut first: i64 = ((o.units).len() as i64);
    (o.units).push(0u16);
    let mut base: i64 = 10i64;
    let mut pos: i64 = 0i64;
    if ((((s).len() as i64) > 2i64) && (bbp_rt::idx_nobc(&(s)[..], (0i64) as usize) == 48u8)) {
        base = match bbp_rt::idx_nobc(&(s)[..], (1i64) as usize) {
            120u8 | 88u8 => 16i64,
            111u8 | 79u8 => 8i64,
            98u8 | 66u8 => 2i64,
            _ => 10i64,
        };
        if (base != 10i64) {
            pos = 2i64;
        }
    }
    for &c in (&(s)[(pos) as usize..((((s).len() as i64)).wrapping_sub(1i64)) as usize])[..].iter() {
        if (c == 95u8) {
            continue;
        }
        let mut carry: i64 = crate::js_lexer::digit(((c) as i64));
        for i in ((first).wrapping_add(1i64))..(((o.units).len() as i64)) {
            carry = (carry).wrapping_add((base).wrapping_mul(((bbp_rt::idx_nobc(&(o.units)[..], (i) as usize)) as i64)));
            { let _ix0 = (i) as usize; let _rhs1 = (((carry & 65535i64)) as u16); o.units[_ix0] = _rhs1; }
            carry = (carry).wrapping_shr((16i64) as u32);
        }
        if (carry != 0i64) {
            { let _pv2 = ((carry) as u16); (o.units).push(_pv2) };
        }
    }
    let mut k: i64 = { let _a3 = (((o.units).len() as i64)).wrapping_sub(first); constant_index(o, 7i64, first, _a3) };
    emit(o, 1i64, k);
}

pub fn push_null(o: &mut Output) {
    let mut i: i64 = constant_index(o, 1i64, 0i64, 0i64);
    emit(o, 1i64, i);
}

pub fn push_boolean(o: &mut Output, b: bool) {
    let mut i: i64 = { let _a0 = if b {
        1i64
    } else { 0i64 }; constant_index(o, 2i64, _a0, 0i64) };
    emit(o, 1i64, i);
}

pub fn named(o: &mut Output, op: i64, name: &[u8]) {
    let mut index: i64 = string_index(o, name);
    emit(o, op, index);
}

pub fn string_index(o: &mut Output, text: &[u8]) -> i64 {
    let mut first: i64 = ((o.units).len() as i64);
    if !(crate::js_lexer::decode(&mut o.units, text, false, true)) {
        o.invalid = true;
    }
    return finish_string(o, first);
}

pub fn write_word(bytes: &mut bbp_rt::ArenaVec<u8>, value: i64) {
    { let _pv0 = (((value & 255i64)) as u8); (bytes).push(_pv0) };
    { let _pv1 = ((((value).wrapping_shr((8i64) as u32) & 255i64)) as u8); (bytes).push(_pv1) };
    { let _pv2 = ((((value).wrapping_shr((16i64) as u32) & 255i64)) as u8); (bytes).push(_pv2) };
    { let _pv3 = ((((value).wrapping_shr((24i64) as u32) & 255i64)) as u8); (bytes).push(_pv3) };
}

pub fn finish_function(p: &mut crate::js_syntax::Tree, o: &mut Output) {
    let mut f: crate::js_syntax::Function = p.functions[(o.id) as usize];
    let mut x: crate::js_syntax::Node = p.nodes[(f.node) as usize];
    let mut flags: i64 = if f.strict {
        1i64
    } else { 0i64 };
    if f.simple {
        flags |= 524288i64;
    }
    let mut lo: i64 = 0i64;
    let mut hi: i64 = 0i64;
    if (x.kind == crate::js_syntax::Kind::Function) {
        lo = x.tok.start;
        hi = x.d;
        flags |= 262144i64;
        if (f.class_node != 0i64) {
            let mut class_node: crate::js_syntax::Node = p.nodes[(f.class_node) as usize];
            lo = class_node.tok.start;
            hi = class_node.end;
        }
        if ((x.flags & 8i64) != 0i64) {
            flags |= 65536i64;
        }
        if ((x.flags & 16i64) != 0i64) {
            flags |= 131072i64;
        }
        if ((x.flags & 131072i64) != 0i64) {
            flags |= (if ((x.flags & 8650752i64) == 8650752i64) {
                4i64
            } else if ((x.flags & 262144i64) != 0i64) {
                3i64
            } else { 2i64 }).wrapping_shl((8i64) as u32);
        } else if ((x.flags & 29i64) == 0i64) {
            flags |= 256i64;
        }
    }
    let mut name: i64 = ((o.units).len() as i64);
    if ((x.flags & 32i64) != 0i64) {
        crate::js_lexer::decode(&mut o.units, b"get " as &[u8], true, true);
    }
    if ((x.flags & 64i64) != 0i64) {
        crate::js_lexer::decode(&mut o.units, b"set " as &[u8], true, true);
    }
    if (f.name.end > f.name.start) {
        { let _a0 = f.name; add_name(p, o, _a0) };
    }
    let mut count: i64 = ((((o.constants).len() as i64) / 3i64)).wrapping_sub(o.constants_start);
    if ((((o.invalid || (o.locals > 65535i64)) || (count > 65536i64)) || (((o.units).len() as i64) > 16777216i64)) || (((o.constants).len() as i64) > 50331648i64)) {
        { let _a1 = x.tok; crate::js_syntax::fail_at(p, _a1, b"JavaScript program exceeds image limits" as &[u8], true) };
        return;
    }
    for &v in ([
        o.ops_start, (((o.ops).len() as i64)).wrapping_sub(o.ops_start), o.constants_start, count, o.children_start, (((o.children).len() as i64)).wrapping_sub(o.children_start), f.params, o.locals, f.captures, name, (((o.units).len() as i64)).wrapping_sub(name), f.length, flags, lo, hi
    ])[..].iter() {
        { let _pv2 = ((v) as u32); (o.rows).push(_pv2) };
    }
}

pub fn write_image(bytes: &mut bbp_rt::ArenaVec<u8>, p: &crate::js_syntax::Tree, o: &Output) {
    (bytes).append_slice(&(b"GSP\0" as &[u8])[..]);
    write_word(bytes, 7i64);
    for &n in ([((p.source).len() as i64), ((p.functions).len() as i64), (((o.constants).len() as i64) / 3i64), ((o.children).len() as i64), ((o.ops).len() as i64), ((o.units).len() as i64)])[..].iter() {
        write_word(bytes, n);
    }
    (bytes).append_slice(&(&(p.source)[..])[..]);
    words(bytes, &(o.rows)[..]);
    words(bytes, &(o.constants)[..]);
    words(bytes, &(o.children)[..]);
    for &ins in (o.ops)[..].iter() {
        { let _a0 = ((ins.descriptor) as i64); write_word(bytes, _a0) };
        { let _a1 = ((ins.operand) as i64); write_word(bytes, _a1) };
        { let _a2 = ((ins.start) as i64); write_word(bytes, _a2) };
        { let _a3 = ((ins.end) as i64); write_word(bytes, _a3) };
        { let _a4 = ((ins.pc) as i64); write_word(bytes, _a4) };
    }
    write_units(bytes, &(o.units)[..]);
    { let _a5 = (((o.sites).len() as i64) / 5i64); write_word(bytes, _a5) };
    { let _a6 = (((o.sources).len() as i64) / 3i64); write_word(bytes, _a6) };
    { let _a7 = ((o.records).len() as i64); write_word(bytes, _a7) };
    words(bytes, &(o.sites)[..]);
    words(bytes, &(o.sources)[..]);
    (bytes).append_slice(&(&(o.records)[..])[..]);
    write_patterns(bytes, o);
}

pub fn words(bytes: &mut bbp_rt::ArenaVec<u8>, values: &[u32]) {
    for &value in (values)[..].iter() {
        write_word(bytes, ((value) as i64));
    }
}

pub fn write_units(bytes: &mut bbp_rt::ArenaVec<u8>, values: &[u16]) {
    for &value in (values)[..].iter() {
        { let _pv0 = (((value & 255u16)) as u8); (bytes).push(_pv0) };
        { let _pv1 = (((value).wrapping_shr((8i64) as u32)) as u8); (bytes).push(_pv1) };
    }
}

pub fn write_patterns(bytes: &mut bbp_rt::ArenaVec<u8>, o: &Output) {
    { let _a0 = (((o.patterns).len() as i64) / 11i64); write_word(bytes, _a0) };
    { let _a1 = (((o.pattern_ops).len() as i64) / 5i64); write_word(bytes, _a1) };
    { let _a2 = ((o.pattern_units).len() as i64); write_word(bytes, _a2) };
    words(bytes, &(o.patterns)[..]);
    words(bytes, &(o.pattern_ops)[..]);
    write_units(bytes, &(o.pattern_units)[..]);
}

