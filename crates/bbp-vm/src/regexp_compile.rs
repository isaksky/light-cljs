// Emitted from crates/big-boy-pants-js/src/regexp_compile.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct EmitFrame {
    pub branch: i64,
    pub term: i64,
    pub split: i64,
    pub exits: i64,
    pub started: bool,
    pub reverse: bool,
    pub close_kind: crate::regexp_parse::Atom,
    pub close_id: i64,
    pub repeat_head: i64,
}
unsafe impl bbp_rt::Pod for EmitFrame {}
impl Default for EmitFrame {
    fn default() -> Self {
        Self {
            branch: 0i64,
            term: 0i64,
            split: (((-(1i64))) as i64),
            exits: (((-(1i64))) as i64),
            started: false,
            reverse: false,
            close_kind: crate::regexp_parse::Atom::Alternative,
            close_id: 0i64,
            repeat_head: (((-(1i64))) as i64),
        }
    }
}

pub fn literal(p: &mut crate::js_syntax::Tree, o: &mut crate::js_image::Output, mut t: crate::js_lexer::Token) {
    let source: &[u8] = crate::js_syntax::text(&*(p), t);
    let mut slash: i64 = (((source).len() as i64)).wrapping_sub(1i64);
    while ((slash > 0i64) && (bbp_rt::idx_nobc(&(source)[..], (slash) as usize) != 47u8)) {
        slash = (slash).wrapping_sub(1i64);
    }
    if (slash == 0i64) {
        crate::js_syntax::fail_at(p, t, b"Unterminated regular expression" as &[u8], false);
        return;
    }
    let mut flags: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut pattern: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    crate::js_lexer::decode(&mut flags, &(source)[((slash).wrapping_add(1i64)) as usize..], false, true);
    crate::js_lexer::decode(&mut pattern, &(source)[(1i64) as usize..(slash) as usize], false, true);
    let mut failure: i64 = { let _a0 = ((o.ops).len() as i64); compile(o, &(pattern)[..], &(flags)[..], _a0) };
    if (failure == 1i64) {
        crate::js_syntax::fail_at(p, t, b"Invalid regular expression" as &[u8], false);
        return;
    }
    let mut start: i64 = ((o.units).len() as i64);
    (o.units).append_slice(&(&(flags)[..])[..]);
    (o.units).push(0u16);
    (o.units).append_slice(&(&(pattern)[..])[..]);
    let mut k: i64 = crate::js_image::finish_string(o, start);
    crate::js_image::emit(o, 115i64, k);
}

pub fn compile(out: &mut crate::js_image::Output, input: &[u16], flags: &[u16], instruction_row: i64) -> i64 {
    let (mut failure, _) = { let _a0 = crate::regexp_parse::max_compile_steps(); compile_budgeted(out, input, flags, instruction_row, _a0) };
    return failure;
}

pub fn compile_budgeted(out: &mut crate::js_image::Output, input: &[u16], flags: &[u16], instruction_row: i64, allowance: i64) -> (i64, i64) {
    let mut p: crate::regexp_parse::Parser = crate::regexp_parse::Parser { input: bbp_rt::ArenaVec::new(), flags_text: bbp_rt::ArenaVec::new(), pos: 0i64, flags: 0i64, modifiers: 0i64, unicode: false, failure: 0i64, message: bbp_rt::ArenaVec::new(), terms: bbp_rt::ArenaVec::new(), groups: bbp_rt::ArenaVec::new(), names: bbp_rt::ArenaVec::new(), members: bbp_rt::ArenaVec::new(), ops: bbp_rt::ArenaVec::new(), repeats: 0i64, work: 0i64, allowance: allowance, total_groups: 0i64, named: false, set_size: 0i64, };
    let mut root: i64 = crate::regexp_parse::parse(&mut p, input, flags);
    if (p.failure == 0i64) {
        emit_branches(&mut p, root, false);
        instruction(&mut p, 16i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    }
    if ((p.failure == 0i64) && ((((((((p.ops).len() as i64)).wrapping_add(((p.members).len() as i64))).wrapping_add(((p.groups).len() as i64))).wrapping_sub(1i64)).wrapping_add((((out.pattern_ops).len() as i64) / 5i64)) > 1048576i64) || ((((p.names).len() as i64)).wrapping_add(((out.pattern_units).len() as i64)) > 1048576i64))) {
        crate::regexp_parse::problem(&mut p, b"Regular expression size limit exceeded" as &[u8], 2i64);
    }
    let mut op_start: i64 = (((out.pattern_ops).len() as i64) / 5i64);
    let mut unit_start: i64 = ((out.pattern_units).len() as i64);
    let mut captures: i64 = 0i64;
    let mut repeats: i64 = 0i64;
    let mut instructions: i64 = 0i64;
    let mut members: i64 = 0i64;
    let mut names: i64 = 0i64;
    if (p.failure == 0i64) {
        captures = ((p.groups).len() as i64);
        repeats = p.repeats;
        instructions = ((p.ops).len() as i64);
        members = ((p.members).len() as i64);
        names = (captures).wrapping_sub(1i64);
        for &op in (p.ops)[..].iter() {
            write_op(out, op, instructions);
        }
        for &op in (p.members)[..].iter() {
            write_op(out, op, instructions);
        }
        for &group in (&mut (p.groups)[(1i64) as usize..])[..].iter() {
            { let _a0 = crate::regexp_parse::Op { kind: 20i64, flags: 0i64, a: group.start, b: group.count, c: if (group.count != 0i64) {
                1i64
            } else { 0i64 }, d: 0i64, }; write_op(out, _a0, instructions) };
        }
        (out.pattern_units).append_slice(&(&(p.names)[..])[..]);
    } else {
        (out.pattern_units).append_slice(&(&(p.message)[..])[..]);
    }
    for &v in ([
        instruction_row, p.flags, p.failure, captures, repeats, op_start, instructions, members, names, unit_start, (((out.pattern_units).len() as i64)).wrapping_sub(unit_start)
    ])[..].iter() {
        { let _pv1 = ((v) as u32); (out.patterns).push(_pv1) };
    }
    return (p.failure, p.work);
}

pub fn emit_branches(p: &mut crate::regexp_parse::Parser, first: i64, reverse: bool) {
    let mut stack: bbp_rt::ArenaVec<EmitFrame> = bbp_rt::ArenaVec::from_slice(&[EmitFrame { branch: first, term: 0i64, split: -1i64, exits: -1i64, started: false, reverse: reverse, close_kind: crate::regexp_parse::Atom::Alternative, close_id: 0i64, repeat_head: -1i64, }]);
    while ((((stack).len() as i64) > 0i64) && (p.failure == 0i64)) {
        if !(crate::regexp_parse::spend(p, 1i64)) {
            break;
        }
        let mut top: i64 = (((stack).len() as i64)).wrapping_sub(1i64);
        if (stack[(top) as usize].branch == 0i64) {
            let mut f: EmitFrame = (stack).pop_nobc();
            let mut exits: i64 = f.exits;
            while ((exits >= 0i64) && (p.failure == 0i64)) {
                if !(crate::regexp_parse::spend(p, 1i64)) {
                    break;
                }
                let mut prev: i64 = p.ops[(exits) as usize].a;
                { let _ix0 = (exits) as usize; let _rhs1 = ((p.ops).len() as i64); p.ops[_ix0].a = _rhs1; }
                exits = prev;
            }
            if (p.failure != 0i64) {
                break;
            }
            if (f.close_kind == crate::regexp_parse::Atom::Group) {
                if (f.close_id > 0i64) {
                    { let _a2 = if f.reverse {
                        25i64
                    } else { 6i64 }; let _a3 = f.close_id; instruction(p, _a2, _a3, 0i64, 0i64, 0i64, 0i64) };
                }
            } else if ((f.close_kind == crate::regexp_parse::Atom::Look) || (f.close_kind == crate::regexp_parse::Atom::Behind)) {
                instruction(p, 15i64, 0i64, 0i64, 0i64, 0i64, 0i64);
                if (p.failure == 0i64) {
                    { let _ix4 = (f.close_id) as usize; let _rhs5 = ((p.ops).len() as i64); p.ops[_ix4].a = _rhs5; }
                }
            }
            { let _a6 = f.repeat_head; end_repeat(p, _a6) };
            continue;
        }
        if !(stack[(top) as usize].started) {
            let mut branch: i64 = stack[(top) as usize].branch;
            let mut rev: bool = stack[(top) as usize].reverse;
            let mut bt: crate::regexp_parse::Term = p.terms[(branch) as usize];
            let mut split: i64 = -1i64;
            if (bt.next != 0i64) {
                split = instruction(p, 8i64, 0i64, 0i64, 0i64, 0i64, 0i64);
            }
            if (p.failure != 0i64) {
                break;
            }
            let mut term: i64 = if rev {
                { let _a7 = bt.a; reverse_terms(p, _a7) }
            } else { bt.a };
            if (p.failure != 0i64) {
                break;
            }
            stack[(top) as usize].started = true;
            stack[(top) as usize].split = split;
            stack[(top) as usize].term = term;
        }
        let mut term_idx: i64 = stack[(top) as usize].term;
        if (term_idx == 0i64) {
            let mut split: i64 = stack[(top) as usize].split;
            if (split >= 0i64) {
                let mut jump: i64 = { let _a8 = stack[(top) as usize].exits; instruction(p, 9i64, _a8, 0i64, 0i64, 0i64, 0i64) };
                if (p.failure != 0i64) {
                    break;
                }
                stack[(top) as usize].exits = jump;
                { let _ix9 = (split) as usize; let _rhs10 = ((p.ops).len() as i64); p.ops[_ix9].a = _rhs10; }
            }
            { let _ix11 = (top) as usize; let _rhs12 = p.terms[(stack[(top) as usize].branch) as usize].next; stack[_ix11].branch = _rhs12; }
            stack[(top) as usize].started = false;
            continue;
        }
        let mut item: crate::regexp_parse::Term = p.terms[(term_idx) as usize];
        { let _ix13 = (top) as usize; let _rhs14 = item.next; stack[_ix13].term = _rhs14; }
        let mut rev: bool = stack[(top) as usize].reverse;
        let mut head: i64 = begin_repeat(p, item);
        if (p.failure != 0i64) {
            break;
        }
        if (((item.kind == crate::regexp_parse::Atom::Group) || (item.kind == crate::regexp_parse::Atom::Look)) || (item.kind == crate::regexp_parse::Atom::Behind)) {
            let mut close_id: i64 = 0i64;
            let mut child_reverse: bool = rev;
            if (item.kind == crate::regexp_parse::Atom::Group) {
                close_id = item.b;
                if (item.b > 0i64) {
                    { let _a15 = item.b; instruction(p, 5i64, _a15, 0i64, 0i64, 0i64, 0i64) };
                }
            } else {
                close_id = { let _a16 = item.flags; instruction(p, 14i64, 0i64, 0i64, 0i64, 0i64, _a16) };
                child_reverse = (item.kind == crate::regexp_parse::Atom::Behind);
            }
            if (p.failure != 0i64) {
                break;
            }
            { let _pv17 = EmitFrame { branch: item.a, term: 0i64, split: -1i64, exits: -1i64, started: false, reverse: child_reverse, close_kind: item.kind, close_id: close_id, repeat_head: head, }; (stack).push(_pv17) };
        } else {
            emit_leaf_atom(p, item, rev);
            end_repeat(p, head);
        }
    }
}

pub fn instruction(p: &mut crate::regexp_parse::Parser, kind: i64, a: i64, b: i64, c: i64, d: i64, flags: i64) -> i64 {
    if !(crate::regexp_parse::spend(p, 1i64)) {
        return 0i64;
    }
    let mut i: i64 = ((p.ops).len() as i64);
    if (i >= 1048576i64) {
        crate::regexp_parse::problem(p, b"Regular expression program limit exceeded" as &[u8], 2i64);
        return 0i64;
    }
    { let _pv0 = crate::regexp_parse::Op { kind: kind, flags: flags, a: a, b: b, c: c, d: d, }; (p.ops).push(_pv0) };
    return i;
}

pub fn end_repeat(p: &mut crate::regexp_parse::Parser, head: i64) {
    if ((head < 0i64) || (p.failure != 0i64)) {
        return;
    }
    let mut repeat: crate::regexp_parse::Op = p.ops[(head) as usize];
    { let _a0 = repeat.a; let _a1 = repeat.b; instruction(p, 13i64, _a0, _a1, head, 0i64, 0i64) };
    if (p.failure == 0i64) {
        { let _ix2 = (head) as usize; let _rhs3 = ((p.ops).len() as i64); p.ops[_ix2].d = _rhs3; }
    }
}

pub fn reverse_terms(p: &mut crate::regexp_parse::Parser, first: i64) -> i64 {
    let mut current: i64 = first;
    let mut head: i64 = 0i64;
    while (current != 0i64) {
        if !(crate::regexp_parse::spend(p, 1i64)) {
            return head;
        }
        let mut next: i64 = p.terms[(current) as usize].next;
        p.terms[(current) as usize].next = head;
        head = current;
        current = next;
    }
    return head;
}

pub fn begin_repeat(p: &mut crate::regexp_parse::Parser, mut t: crate::regexp_parse::Term) -> i64 {
    if (t.min_count < 0i64) {
        return -1i64;
    }
    let mut slot: i64 = p.repeats;
    p.repeats = (p.repeats).wrapping_add(1i64);
    instruction(p, 10i64, slot, 0i64, 0i64, 0i64, 0i64);
    let mut head: i64 = { let _a0 = t.min_count; let _a1 = t.max_count; let _a2 = if t.greedy {
        16i64
    } else { 0i64 }; instruction(p, 11i64, slot, _a0, _a1, 0i64, _a2) };
    instruction(p, 12i64, slot, 0i64, 0i64, 0i64, 0i64);
    if (t.first_group <= t.last_group) {
        { let _a3 = t.first_group; let _a4 = t.last_group; instruction(p, 7i64, _a3, _a4, 0i64, 0i64, 0i64) };
    }
    return head;
}

pub fn emit_leaf_atom(p: &mut crate::regexp_parse::Parser, mut t: crate::regexp_parse::Term, reverse: bool) {
    match t.kind {
        crate::regexp_parse::Atom::Char => {
            { let _a0 = if reverse {
                21i64
            } else { 0i64 }; let _a1 = t.a; let _a2 = t.flags; instruction(p, _a0, _a1, 0i64, 0i64, 0i64, _a2) };
        },
        crate::regexp_parse::Atom::Class => {
            { let _a3 = if reverse {
                23i64
            } else { 2i64 }; let _a4 = t.a; let _a5 = t.b; let _a6 = t.flags; instruction(p, _a3, _a4, _a5, 0i64, 0i64, _a6) };
        },
        crate::regexp_parse::Atom::Set => {
            { let _a7 = if reverse {
                27i64
            } else { 26i64 }; let _a8 = t.a; let _a9 = t.b; let _a10 = t.flags; instruction(p, _a7, _a8, _a9, 0i64, 0i64, _a10) };
        },
        crate::regexp_parse::Atom::Assert => {
            { let _a11 = t.a; let _a12 = t.flags; instruction(p, 3i64, _a11, 0i64, 0i64, 0i64, _a12) };
        },
        crate::regexp_parse::Atom::Dot => {
            { let _a13 = if reverse {
                22i64
            } else { 1i64 }; let _a14 = t.flags; instruction(p, _a13, 0i64, 0i64, 0i64, 0i64, _a14) };
        },
        crate::regexp_parse::Atom::Backreference => {
            reference(p, t, reverse);
        },
        _ => {
            crate::regexp_parse::problem(p, b"Invalid regular expression alternative" as &[u8], 1i64);
        },
    }
}

pub fn reference(p: &mut crate::regexp_parse::Parser, mut t: crate::regexp_parse::Term, reverse: bool) {
    let mut first: i64 = ((p.members).len() as i64);
    if (t.b == 0i64) {
        { let _a0 = t.a; crate::regexp_parse::member(p, 19i64, _a0, 0i64) };
    } else { { {
            let mut _fi1: usize = 0;
            while _fi1 < (p.groups).len() {
                let _cur2 = _fi1; _fi1 += 1;
                let group: crate::regexp_parse::Name = (p.groups)[_cur2];
                let id: i64 = _cur2 as i64;
                if !(crate::regexp_parse::spend(p, 1i64)) {
                    return;
                }
                if (group.count != t.b) {
                    continue;
                }
                if !({ let _a3 = t.b; crate::regexp_parse::spend(p, _a3) }) {
                    return;
                }
                if (&(&(p.names)[(group.start) as usize..((group.start).wrapping_add(group.count)) as usize])[..] == &(&(p.names)[(t.a) as usize..((t.a).wrapping_add(t.b)) as usize])[..]) {
                    crate::regexp_parse::member(p, 19i64, id, 0i64);
                    if (p.failure != 0i64) {
                        return;
                    }
                }
            }
        } } }
    if (p.failure != 0i64) {
        return;
    }
    if (first == ((p.members).len() as i64)) {
        crate::regexp_parse::problem(p, b"Invalid named capture referenced" as &[u8], 1i64);
        return;
    }
    { let _a4 = if reverse {
        24i64
    } else { 4i64 }; let _a5 = (((p.members).len() as i64)).wrapping_sub(first); let _a6 = t.flags; instruction(p, _a4, first, _a5, 0i64, 0i64, _a6) };
}

pub fn write_op(out: &mut crate::js_image::Output, mut op: crate::regexp_parse::Op, instructions: i64) {
    let mut a: i64 = match op.kind {
        2i64 | 4i64 | 23i64 | 24i64 | 26i64 | 27i64 => (op.a).wrapping_add(instructions),
        _ => op.a,
    };
    for &v in ([(op.kind | (op.flags).wrapping_shl((8i64) as u32)), a, op.b, op.c, op.d])[..].iter() {
        { let _pv0 = ((v) as u32); (out.pattern_ops).push(_pv0) };
    }
}

pub fn compile_runtime_budgeted(bytes: &mut bbp_rt::ArenaVec<u8>, input: &[u16], flags: &[u16], allowance: i64) -> i64 {
    let mut out: crate::js_image::Output = crate::js_image::Output { rows: bbp_rt::ArenaVec::new(), constants: bbp_rt::ArenaVec::new(), children: bbp_rt::ArenaVec::new(), ops: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), sites: bbp_rt::ArenaVec::new(), sources: bbp_rt::ArenaVec::new(), records: bbp_rt::ArenaVec::new(), patterns: bbp_rt::ArenaVec::new(), pattern_ops: bbp_rt::ArenaVec::new(), pattern_units: bbp_rt::ArenaVec::new(), id: 0i64, pc: 0i64, locals: 0i64, strict: false, constants_start: 0i64, children_start: 0i64, ops_start: 0i64, token: crate::js_lexer::Token { kind: crate::js_lexer::Lexeme::End, start: 0i64, end: 0i64, newline: false, escaped: false, external: false, }, jumps: bbp_rt::ArenaVec::new(), controls: bbp_rt::ArenaVec::new(), early: bbp_rt::ArenaVec::new(), excluded: bbp_rt::ArenaVec::new(), handlers: bbp_rt::ArenaVec::new(), invalid: false, const_buckets: bbp_rt::ArenaVec::new(), };
    let (_, mut spent) = compile_budgeted(&mut out, input, flags, 4294967295i64, allowance);
    crate::js_image::write_patterns(bytes, &out);
    return spent;
}

