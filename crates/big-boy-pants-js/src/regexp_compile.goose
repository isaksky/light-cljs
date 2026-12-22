import std;
import .regexp_parse;
import .js_image;

namespace regexp;

// Lower the parser's flat alternatives to the matcher's explicit
// backtracking machine. Only op positions, not byte offsets, occur here.
// Member ranges are rebased once the instruction count is known.
fn instruction(p: Parser&, kind: i64, a: i64 = 0, b: i64 = 0, c: i64 = 0, d: i64 = 0, flags: i64 = 0) -> i64 {
    let i = p.ops.len;
    if i >= 1048576 { problem(p, "Regular expression program limit exceeded", regexp_failure::Limit); return 0; }
    p.ops.push(Op { kind: kind, a: a, b: b, c: c, d: d, flags: flags }); return i;
}
fn reference(p: Parser&, t: Term, reverse: bool) {
    let first = p.members.len;
    if t.b == 0 { member(p, regexp_op::Capture, t.a); }
    else {
        for group, id in p.groups {
            if group.count == t.b && p.names[group.start..(group.start + group.count)] == p.names[t.a..(t.a + t.b)] {
                member(p, regexp_op::Capture, id);
            }
        }
    }
    if first == p.members.len { problem(p, "Invalid named capture referenced"); return; }
    instruction(p, if reverse { regexp_op::ReverseBackreference } else { regexp_op::Backreference }, first, p.members.len - first, 0, 0, t.flags);
}
recursive fn emit_atom(p: Parser&, t: Term, reverse: bool) {
    match t.kind {
        Char => { instruction(p, if reverse { regexp_op::ReverseChar } else { regexp_op::Char }, t.a, 0, 0, 0, t.flags); },
        Class => { instruction(p, if reverse { regexp_op::ReverseClass } else { regexp_op::Class }, t.a, t.b, 0, 0, t.flags); },
        Set => { instruction(p, if reverse { regexp_op::ReverseSet } else { regexp_op::Set }, t.a, t.b, 0, 0, t.flags); },
        Assert => { instruction(p, regexp_op::Assert, t.a, 0, 0, 0, t.flags); },
        Dot => { instruction(p, if reverse { regexp_op::ReverseDot } else { regexp_op::Dot }, 0, 0, 0, 0, t.flags); },
        Backreference => { reference(p, t, reverse); },
        Group => {
            if t.b > 0 { instruction(p, regexp_op::Start, t.b); }
            emit_branches(p, t.a, reverse);
            if t.b > 0 { instruction(p, if reverse { regexp_op::ReverseEnd } else { regexp_op::End }, t.b); }
        },
        Look, Behind => {
            let head = instruction(p, regexp_op::Look, 0, 0, 0, 0, t.flags);
            emit_branches(p, t.a, t.kind == Atom.Behind); instruction(p, regexp_op::LookEnd);
            p.ops[head].a = p.ops.len;
        },
        Alternative => { problem(p, "Invalid regular expression alternative"); },
    }
}
recursive fn emit_term(p: Parser&, t: Term, reverse: bool) {
    if t.min_count < 0 { emit_atom(p, t, reverse); return; }
    let slot = p.repeats; p.repeats += 1;
    instruction(p, regexp_op::RepeatInit, slot);
    let head = instruction(p, regexp_op::RepeatHead, slot, t.min_count, t.max_count, 0, if t.greedy { regexp_op_flag::Greedy } else { 0 });
    instruction(p, regexp_op::RepeatBegin, slot);
    if t.first_group <= t.last_group { instruction(p, regexp_op::Clear, t.first_group, t.last_group); }
    emit_atom(p, t, reverse); instruction(p, regexp_op::RepeatEnd, slot, t.min_count, head);
    p.ops[head].d = p.ops.len;
}
// Each concatenation belongs to a single alternative and is emitted once.
// Reverse only its term links. Alternatives retain source priority and
// captures retain their parse-time numbers. Nested assertions set their
// own direction, ordinary groups inherit the enclosing direction.
fn reverse_terms(p: Parser&, first: i64) -> i64 {
    var current = first; var head: i64 = 0;
    while current != 0 {
        let next = p.terms[current].next;
        p.terms[current].next = head; head = current; current = next;
    }
    return head;
}
recursive fn emit_branches(p: Parser&, first: i64, reverse: bool) {
    var branch = first; var exits: i64 = -1;
    while branch != 0 && p.failure == regexp_failure::None {
        let t = p.terms[branch]; var split: i64 = -1;
        if t.next != 0 { split = instruction(p, regexp_op::Split); }
        var term = if reverse { reverse_terms(p, t.a) } else { t.a };
        while term != 0 && p.failure == regexp_failure::None { let item = p.terms[term]; emit_term(p, item, reverse); term = item.next; }
        if split >= 0 && p.failure == regexp_failure::None {
            exits = instruction(p, regexp_op::Jump, exits); p.ops[split].a = p.ops.len;
        }
        branch = t.next;
    }
    while exits >= 0 && p.failure == regexp_failure::None { let prev = p.ops[exits].a; p.ops[exits].a = p.ops.len; exits = prev; }
}
fn write_op(out: js::Output&, op: Op, instructions: i64) {
    let a = match op.kind {
        regexp_op::Class, regexp_op::Backreference, regexp_op::ReverseClass, regexp_op::ReverseBackreference, regexp_op::Set, regexp_op::ReverseSet => op.a + instructions,
        _ => op.a,
    };
    for v in [op.kind | (op.flags << 8), a, op.b, op.c, op.d] { out.pattern_ops.push(v as u32); }
}
fn compile(out: js::Output&, input: const u16[:], flags: const u16[:], instruction_row: i64) -> i64 {
    var p = Parser {}; let root = parse(p, input, flags);
    if p.failure == regexp_failure::None { emit_branches(p, root, false); instruction(p, regexp_op::Accept); }
    if p.ops.len + p.members.len + p.groups.len - 1 + out.pattern_ops.len / 5 > 1048576 || p.names.len + out.pattern_units.len > 1048576 {
        problem(p, "Regular expression size limit exceeded", regexp_failure::Limit);
    }
    let op_start = out.pattern_ops.len / 5; let unit_start = out.pattern_units.len;
    var captures: i64 = 0; var repeats: i64 = 0; var instructions: i64 = 0; var members: i64 = 0; var names: i64 = 0;
    if p.failure == regexp_failure::None {
        captures = p.groups.len; repeats = p.repeats; instructions = p.ops.len; members = p.members.len; names = captures - 1;
        for op in p.ops { write_op(out, op, instructions); }
        for op in p.members { write_op(out, op, instructions); }
        for group in p.groups[1..] {
            write_op(out, Op { kind: regexp_op::Name, a: group.start, b: group.count, c: if group.count != 0 { 1 } else { 0 } }, instructions);
        }
        out.pattern_units.append(p.names);
    } else { out.pattern_units.append(p.message); }
    for v in [instruction_row, p.flags, p.failure, captures, repeats, op_start, instructions, members, names, unit_start, out.pattern_units.len - unit_start] {
        out.patterns.push(v as u32);
    }
    return p.failure;
}
fn compile_runtime(bytes: u8[>..]&, input: const u16[:], flags: const u16[:]) {
    var out = js::Output {}; compile(out, input, flags, pattern_row::Runtime); js::write_patterns(bytes, out);
}
fn literal(p: js::Tree&, o: js::Output&, t: js::Token) {
    let source = js::text(p, t); var slash = source.len - 1;
    while slash > 0 && source[slash] != '/' { slash -= 1; }
    if slash == 0 { js::fail_at(p, t, "Unterminated regular expression"); return; }
    var flags: u16[>..] = []; var pattern: u16[>..] = [];
    js::decode(flags, source[(slash + 1)..], false); js::decode(pattern, source[1..slash], false);
    let failure = compile(o, pattern, flags, o.ops.len);
    if failure == regexp_failure::Syntax { js::fail_at(p, t, "Invalid regular expression"); return; }
    let start = o.units.len; o.units.append(flags); o.units.push(0); o.units.append(pattern);
    let k = js::finish_string(o, start); js::emit(o, opcode::RegExpLiteral, k);
}
