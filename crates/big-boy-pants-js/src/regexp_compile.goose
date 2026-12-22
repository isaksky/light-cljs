import std;
import .regexp_parse;
import .js_image;

namespace regexp;

// Lower the parser's flat alternatives to the matcher's explicit
// backtracking machine using an iterative frame stack bounded by the
// compilation work allowance. Only op positions, not byte offsets, occur
// here. Member ranges are rebased once the instruction count is known.
struct EmitFrame {
    branch:      i64  = 0, term: i64 = 0, split: i64 = -1, exits: i64 = -1,
    started:     bool = false, reverse: bool = false,
    close_kind:  Atom = Atom.Alternative, close_id: i64 = 0,
    repeat_head: i64  = -1,
}
fn instruction(p: Parser&, kind: i64, a: i64 = 0, b: i64 = 0, c: i64 = 0, d: i64 = 0, flags: i64 = 0) -> i64 {
    if !spend(p, 1) { return 0; }
    let i = p.ops.len;
    if i >= 1048576 { problem(p, "Regular expression program limit exceeded", regexp_failure::Limit); return 0; }
    p.ops.push(Op { kind: kind, a: a, b: b, c: c, d: d, flags: flags }); return i;
}
fn reference(p: Parser&, t: Term, reverse: bool) {
    let first = p.members.len;
    if t.b == 0 {
        member(p, regexp_op::Capture, t.a);
    } else {
        for group, id in p.groups {
            if !spend(p, 1) { return; }
            if group.count != t.b { continue; }
            if !spend(p, t.b) { return; }
            if p.names[group.start..(group.start + group.count)] == p.names[t.a..(t.a + t.b)] {
                member(p, regexp_op::Capture, id);
                if p.failure != regexp_failure::None { return; }
            }
        }
    }
    if p.failure != regexp_failure::None { return; }
    if first == p.members.len { problem(p, "Invalid named capture referenced"); return; }
    instruction(p, if reverse { regexp_op::ReverseBackreference } else { regexp_op::Backreference }, first, p.members.len - first, 0, 0, t.flags);
}
fn emit_leaf_atom(p: Parser&, t: Term, reverse: bool) {
    match t.kind {
        Char => { instruction(p, if reverse { regexp_op::ReverseChar } else { regexp_op::Char }, t.a, 0, 0, 0, t.flags); },
        Class => { instruction(p, if reverse { regexp_op::ReverseClass } else { regexp_op::Class }, t.a, t.b, 0, 0, t.flags); },
        Set => { instruction(p, if reverse { regexp_op::ReverseSet } else { regexp_op::Set }, t.a, t.b, 0, 0, t.flags); },
        Assert => { instruction(p, regexp_op::Assert, t.a, 0, 0, 0, t.flags); },
        Dot => { instruction(p, if reverse { regexp_op::ReverseDot } else { regexp_op::Dot }, 0, 0, 0, 0, t.flags); },
        Backreference => { reference(p, t, reverse); },
        _ => { problem(p, "Invalid regular expression alternative"); },
    }
}
// Leaves close immediately. A group defers the same repeat epilogue
// until its branches and closing capture or assertion are complete.
fn begin_repeat(p: Parser&, t: Term) -> i64 {
    if t.min_count < 0 { return -1; }
    let slot = p.repeats; p.repeats += 1;
    instruction(p, regexp_op::RepeatInit, slot);
    let head = instruction(p, regexp_op::RepeatHead, slot, t.min_count, t.max_count, 0, if t.greedy { regexp_op_flag::Greedy } else { 0 });
    instruction(p, regexp_op::RepeatBegin, slot);
    if t.first_group <= t.last_group { instruction(p, regexp_op::Clear, t.first_group, t.last_group); }
    return head;
}
fn end_repeat(p: Parser&, head: i64) {
    if head < 0 || p.failure != regexp_failure::None { return; }
    let repeat = p.ops[head];
    instruction(p, regexp_op::RepeatEnd, repeat.a, repeat.b, head);
    if p.failure == regexp_failure::None { p.ops[head].d = p.ops.len; }
}
// Each concatenation belongs to a single alternative and is emitted once.
// Reverse only its term links. Alternatives retain source priority and
// captures retain their parse-time numbers. Nested assertions set their
// own direction, ordinary groups inherit the enclosing direction.
fn reverse_terms(p: Parser&, first: i64) -> i64 {
    var current = first; var head: i64 = 0;
    while current != 0 {
        if !spend(p, 1) { return head; }
        let next = p.terms[current].next;
        p.terms[current].next = head; head = current; current = next;
    }
    return head;
}
fn emit_branches(p: Parser&, first: i64, reverse: bool) {
    var stack: EmitFrame[>..<] = [EmitFrame { branch: first, reverse: reverse }];
    while stack.len > 0 && p.failure == regexp_failure::None {
        if !spend(p, 1) { break; }
        let top = stack.len - 1;
        if stack[top].branch == 0 {
            let f = stack.pop();
            var exits = f.exits;
            while exits >= 0 && p.failure == regexp_failure::None {
                if !spend(p, 1) { break; }
                let prev = p.ops[exits].a; p.ops[exits].a = p.ops.len; exits = prev;
            }
            if p.failure != regexp_failure::None { break; }
            if f.close_kind == Atom.Group {
                if f.close_id > 0 { instruction(p, if f.reverse { regexp_op::ReverseEnd } else { regexp_op::End }, f.close_id); }
            } else if f.close_kind == Atom.Look || f.close_kind == Atom.Behind {
                instruction(p, regexp_op::LookEnd);
                if p.failure == regexp_failure::None { p.ops[f.close_id].a = p.ops.len; }
            }
            end_repeat(p, f.repeat_head);
            continue;
        }
        if !stack[top].started {
            let branch = stack[top].branch;
            let rev = stack[top].reverse;
            let bt = p.terms[branch];
            var split: i64 = -1;
            if bt.next != 0 { split = instruction(p, regexp_op::Split); }
            if p.failure != regexp_failure::None { break; }
            let term = if rev { reverse_terms(p, bt.a) } else { bt.a };
            if p.failure != regexp_failure::None { break; }
            stack[top].started = true;
            stack[top].split = split;
            stack[top].term = term;
        }
        let term_idx = stack[top].term;
        if term_idx == 0 {
            let split = stack[top].split;
            if split >= 0 {
                let jump = instruction(p, regexp_op::Jump, stack[top].exits);
                if p.failure != regexp_failure::None { break; }
                stack[top].exits = jump;
                p.ops[split].a = p.ops.len;
            }
            stack[top].branch = p.terms[stack[top].branch].next;
            stack[top].started = false;
            continue;
        }
        let item = p.terms[term_idx];
        stack[top].term = item.next;
        let rev = stack[top].reverse;
        let head = begin_repeat(p, item);
        if p.failure != regexp_failure::None { break; }
        if item.kind == Atom.Group || item.kind == Atom.Look || item.kind == Atom.Behind {
            var close_id: i64 = 0; var child_reverse = rev;
            if item.kind == Atom.Group {
                close_id = item.b;
                if item.b > 0 { instruction(p, regexp_op::Start, item.b); }
            } else {
                close_id = instruction(p, regexp_op::Look, 0, 0, 0, 0, item.flags);
                child_reverse = item.kind == Atom.Behind;
            }
            if p.failure != regexp_failure::None { break; }
            stack.push(EmitFrame {
                branch:     item.a, reverse: child_reverse,
                close_kind: item.kind, close_id: close_id, repeat_head: head,
            });
        } else {
            emit_leaf_atom(p, item, rev);
            end_repeat(p, head);
        }
    }
}
fn write_op(out: js::Output&, op: Op, instructions: i64) {
    let a = match op.kind {
        regexp_op::Class, regexp_op::Backreference, regexp_op::ReverseClass, regexp_op::ReverseBackreference, regexp_op::Set, regexp_op::ReverseSet => op.a + instructions,
        _ => op.a,
    };
    for v in [op.kind | (op.flags << 8), a, op.b, op.c, op.d] { out.pattern_ops.push(v as u32); }
}
fn compile_budgeted(out: js::Output&, input: const u16[:], flags: const u16[:], instruction_row: i64, allowance: i64) -> i64, i64 {
    var p = Parser { allowance: allowance }; let root = parse(p, input, flags);
    if p.failure == regexp_failure::None { emit_branches(p, root, false); instruction(p, regexp_op::Accept); }
    if p.failure == regexp_failure::None && (p.ops.len + p.members.len + p.groups.len - 1 + out.pattern_ops.len / 5 > 1048576 || p.names.len + out.pattern_units.len > 1048576) {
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
    return p.failure, p.work;
}
fn compile(out: js::Output&, input: const u16[:], flags: const u16[:], instruction_row: i64) -> i64 {
    let failure, _ = compile_budgeted(out, input, flags, instruction_row, max_compile_steps());
    return failure;
}
fn compile_runtime_budgeted(bytes: u8[>..]&, input: const u16[:], flags: const u16[:], allowance: i64) -> i64 {
    var out = js::Output {}; let _, spent = compile_budgeted(out, input, flags, pattern_row::Runtime, allowance); js::write_patterns(bytes, out);
    return spent;
}
fn compile_runtime(bytes: u8[>..]&, input: const u16[:], flags: const u16[:]) {
    let _ = compile_runtime_budgeted(bytes, input, flags, max_compile_steps());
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
