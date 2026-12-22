import std;
import .source_vm;
import .numeric_loop;

namespace jit;

// One straight-line path, one backedge, no calls. Persistent registers
// contain the most recent complete iteration. Instructions never overwrite
// them. Every guard jumps to the same exit before the parallel assignment.
// Inputs and outputs use disjoint parts of a flat array of doubles.
let output_base:    i64 = 128;
let one_slot:       i64 = 272;
let scratch:        i64 = 21;
let max_code_bytes: i64 = 4096;
enum Use { Value, Require, Reject }
struct Operation {
    op:       source::LoopOp, a: i64, b: i64 = 0, result: i64 = 0,
    selector: i64                            = 0, use: Use = Use.Value,
}
struct Access { reg: i64, slot: i64 }
struct Copy { dst: i64, src: i64 }
struct Body {
    loads: Access[..21]     = [], saves: Access[..21] = [],
    ops:   Operation[..128] = [], moves: Copy[..42] = [],
}
struct Allocation {
    last: i64[128] = [-1; 128], defined: bool[128] = [false; 128],
    regs: i64[128] = [-1; 128], available: i64,
}
fn take(a: Allocation&) -> i64 {
    if a.available == 0 { return -1; }
    let reg = ctz(a.available as u64);
    a.available = a.available & (a.available - 1);
    return reg;
}
fn comparison(op: source::LoopOp) -> bool {
    return match op { Eq, Lt, Le, Gt, Ge => true, _ => false };
}
fn is_guard(op: source::LoopOp) -> bool {
    return op == source::LoopOp.GuardTrue || op == source::LoopOp.GuardFalse;
}
fn binary_op(op: source::LoopOp) -> bool {
    return match op { Add, Sub, Mul, Div, Eq, Lt, Le, Gt, Ge, Select => true, _ => false };
}
fn record_use(a: Allocation&, reg: i64, count: i64, at: i64) -> bool {
    if reg < 0 || reg >= count { return false; }
    a.last[reg] = at;
    return true;
}
fn lifetimes(t: const source::NumericTrace&, a: Allocation&) -> bool {
    if t.output >= 0 || t.code.len == 0 || t.steps <= 0 { return false; }
    for ins, i in t.code {
        if !record_use(a, ins.a, t.regs.len, i) { return false; }
        if is_guard(ins.op) { continue; }
        if binary_op(ins.op) {
            if !record_use(a, ins.b, t.regs.len, i) { return false; }
            if ins.op == source::LoopOp.Select && !record_use(a, ins.bound, t.regs.len, i) { return false; }
        } else {
            match ins.op { Inc, Dec, Neg, Not => {}, _ => { return false; } }
        }
        if ins.out < 0 || ins.out >= t.regs.len || a.defined[ins.out] || a.last[ins.out] >= 0 { return false; }
        a.defined[ins.out] = true;
    }
    for w in t.writes { if !record_use(a, w.reg, t.regs.len, t.code.len) { return false; } }
    for m in t.members { if !record_use(a, m.reg, t.regs.len, t.code.len) { return false; } }
    return true;
}
// At the backedge all sources must be read before any destination they
// alias is written. A cycle, including a simple swap, uses one scratch.
fn parallel_copies(body: Body&, copies: Copy[..21]&) {
    while copies.len > 0 {
        var found = false;
        for move, i in copies {
            var needed = false;
            for other in copies { if other.src == move.dst { needed = true; break; } }
            if needed { continue; }
            body.moves.push(move);
            copies[i] = copies[copies.len - 1]; copies.pop();
            found = true; break;
        }
        if !found {
            let reg = copies[0].dst;
            body.moves.push(Copy { src: reg, dst: scratch });
            for i in copies.len { if copies[i].src == reg { copies[i].src = scratch; } }
        }
    }
}
fn pin(a: Allocation&, body: Body&, initial: i64, n: i64) -> bool {
    let reg = take(a);
    if reg < 0 { return false; }
    if initial >= 0 {
        if initial >= n || a.defined[initial] || a.regs[initial] >= 0 { return false; }
        a.regs[initial] = reg;
        body.loads.push(Access { reg: reg, slot: initial });
    }
    let target = Access { reg: reg, slot: output_base + body.saves.len };
    if initial < 0 { body.loads.push(target); }
    body.saves.push(target); return true;
}
fn expire(a: Allocation&, reg: i64, at: i64) {
    if a.defined[reg] && a.last[reg] == at { a.available |= 1 << a.regs[reg]; }
}
fn select_ops(t: const source::NumericTrace&, a: Allocation&, body: Body&) -> bool {
    var i: i64 = 0;
    while i < t.code.len {
        let ins = t.code[i]; let at = i; i += 1;
        let lhs = a.regs[ins.a];
        if lhs < 0 { return false; }
        expire(a, ins.a, at);
        var op = Operation { op: ins.op, a: lhs };
        if is_guard(ins.op) { body.ops.push(op); continue; }
        if binary_op(ins.op) {
            op.b = a.regs[ins.b]; if op.b < 0 { return false; }
            expire(a, ins.b, at);
            if ins.op == source::LoopOp.Select {
                op.selector = a.regs[ins.bound]; if op.selector < 0 { return false; }
                expire(a, ins.bound, at);
            }
        }
        if a.last[ins.out] < 0 { continue; }
        // A comparison used only by the immediately following guard can
        // branch on flags, without constructing a JS Boolean.
        if comparison(ins.op) && i < t.code.len && a.last[ins.out] == i &&
            is_guard(t.code[i].op) && t.code[i].a == ins.out {
            op.use = if t.code[i].op == source::LoopOp.GuardTrue { Use.Require } else { Use.Reject };
            i += 1;
        } else {
            op.result = take(a); if op.result < 0 { return false; }
            a.regs[ins.out] = op.result;
        }
        body.ops.push(op);
    }
    return true;
}
// A bounded linear scan suffices for a single block. Values read on
// every iteration, including invariant inputs, live across the backedge.
// Trace lengths and register pressure are reasons to keep interpreting.
fn plan(t: const source::NumericTrace&, count: i64, body: Body&) -> bool {
    if count < 1 || count > scratch || t.writes.len + t.members.len > count { return false; }
    var a = Allocation { available: (1 << count) - 1 };
    if !lifetimes(t, a) { return false; }
    for w in t.writes {
        var initial: i64 = -1;
        for cycle in t.cycles { if cycle.slot == w.slot { initial = cycle.reg; break; } }
        if !pin(a, body, initial, t.regs.len) { return false; }
    }
    for m in t.members { if !pin(a, body, m.initial, t.regs.len) { return false; } }
    for i in t.regs.len {
        if a.last[i] < 0 || a.defined[i] || a.regs[i] >= 0 { continue; }
        let r = take(a); if r < 0 { return false; }
        a.regs[i] = r; body.loads.push(Access { reg: r, slot: i });
    }
    if !select_ops(t, a, body) { return false; }
    var copies: Copy[..21] = [];
    for dest, i in body.saves {
        let value = if i < t.writes.len { t.writes[i].reg } else { t.members[i - t.writes.len].reg };
        let src = a.regs[value]; if src < 0 { return false; }
        if src != dest.reg { copies.push(Copy { src: src, dst: dest.reg }); }
    }
    parallel_copies(body, copies);
    return true;
}
