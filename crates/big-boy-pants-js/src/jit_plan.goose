import std;
import math;
import .source_vm;
import .numeric_loop;
import .export_schema;

namespace jit;

// One straight-line path, one backedge, no calls. Persistent registers
// contain the most recent complete iteration. Instructions never overwrite
// them. Guards leave before the parallel assignment. An unsupported
// numeric input complements the returned trip count to request a retry.
// Inputs and outputs use disjoint parts of a flat array of doubles.
let output_base:    i64 = 128;
let one_slot:       i64 = 272;
let table_base:     i64 = one_slot + 2;
let table_limit:    i64 = 16384;
let scratch:        i64 = 21;
let max_code_bytes: i64 = 4096;
enum Use { Value, Require, Reject }
struct Operation {
    op:       source::LoopOp, a: i64, b: i64 = 0, result: i64 = 0,
    selector: i64                            = 0, use: Use = Use.Value, offset: i64 = 0, masked: bool = false,
}
struct Access { reg: i64, slot: i64 }
struct Reload { at: i64, reg: i64, slot: i64 }
struct Copy { dst: i64, src: i64 }
// Indexed operands name an interval in the numeric bank. A plan records
// which input to copy, but the executable never holds a heap offset.
struct Table { op: source::LoopOp, start: i64, count: i64, offset: i64 }
struct Body {
    counter: i64              = -1, descending: bool = false,
    tables:  Table[..16]      = [], width: i64 = table_base,
    loads:   Access[..21]     = [], saves: Access[..21] = [],
    reloads: Reload[..128]    = [],
    outputs: Access[..15]     = [],
    ops:     Operation[..128] = [], moves: Copy[..42] = [],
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
    return match op { Add, Sub, Mul, Div, Rem, Bitwise, Eq, Lt, Le, Gt, Ge, Select => true, _ => false };
}
inline fn table_read(op: source::LoopOp) -> bool {
    return op == source::LoopOp.Element || op == source::LoopOp.Index || op == source::LoopOp.ViewRead;
}
fn locate_table(body: Body&, ins: source::LoopIns) -> i64 {
    if ins.b < 0 || ins.bound <= 0 { return -1; }
    for table in body.tables {
        if table.op == ins.op && table.start == ins.b && table.count == ins.bound { return table.offset; }
    }
    let offset = body.width;
    if body.tables.len == 16 || ins.bound > table_base + table_limit - offset { return -1; }
    body.tables.push(Table { op: ins.op, start: ins.b, count: ins.bound, offset: offset });
    body.width += ins.bound;
    return offset;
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
            match ins.op { Inc, Dec, Neg, Not, Index, Element, ViewRead => {}, _ => { return false; } }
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
fn pin(a: Allocation&, body: Body&, initial: i64, n: i64, output: i64) -> bool {
    let reg = take(a);
    if reg < 0 { return false; }
    if initial >= 0 {
        if initial >= n || a.defined[initial] || a.regs[initial] >= 0 { return false; }
        a.regs[initial] = reg;
        body.loads.push(Access { reg: reg, slot: initial });
    }
    let target = Access { reg: reg, slot: output_base + output };
    if initial < 0 { body.loads.push(target); }
    body.saves.push(target); return true;
}
fn expire(a: Allocation&, reg: i64, at: i64) {
    if a.defined[reg] && a.last[reg] == at { a.available |= 1 << a.regs[reg]; }
}
// If the invariant inputs did not all fit across the backedge, materialize
// each at first use. Loop-carried values always remain pinned. The input
// bank is read-only throughout a slice, including on a guard exit.
fn require_input(a: Allocation&, body: Body&, slot: i64) -> bool {
    if a.regs[slot] >= 0 { return true; }
    if a.defined[slot] { return false; }
    let reg = take(a);
    if reg < 0 { return false; }
    a.regs[slot] = reg;
    a.defined[slot] = true;
    body.reloads.push(Reload { at: body.ops.len, reg: reg, slot: slot });
    return true;
}
// Fuse a[i & (size - 1)] when size is a power of two. The right
// operand must be invariant throughout this activation, including across
// parallel assignments and writes through a captured object. An index
// used again elsewhere needs its ordinary numeric result.
fn masked_read(t: const source::NumericTrace&, a: const Allocation&, at: i64) -> bool {
    let ins = t.code[at]; let next = at + 1;
    if ins.op != source::LoopOp.Bitwise || ins.bound != opcode::BitAnd || next >= t.code.len ||
        a.last[ins.out] != next || a.defined[ins.b] { return false; }
    let load = t.code[next];
    if !table_read(load.op) || load.a != ins.out || load.bound < 2 || load.bound > table_limit ||
        (load.bound & (load.bound - 1)) != 0 || t.regs[ins.b] != load.bound - 1 { return false; }
    for cycle in t.cycles { if cycle.reg == ins.b { return false; } }
    for member in t.members { if member.initial == ins.b { return false; } }
    return true;
}
// Light-cljs often emits a negation before a branch. The comparison
// produces a Boolean, so a single-use Not simply inverts the branch.
fn guard_length(t: const source::NumericTrace&, a: const Allocation&, next: i64, output: i64) -> i64 {
    if next >= t.code.len || a.last[output] != next || t.code[next].a != output { return 0; }
    let inst = t.code[next];
    if is_guard(inst.op) { return 1; }
    if inst.op == source::LoopOp.Not && next + 1 < t.code.len && a.last[inst.out] == next + 1 &&
        t.code[next + 1].a == inst.out && is_guard(t.code[next + 1].op) { return 2; }
    return 0;
}
fn select_ops(t: const source::NumericTrace&, a: Allocation&, body: Body&) -> bool {
    var i: i64 = 0;
    while i < t.code.len {
        var ins = t.code[i]; let at = i; i += 1;
        let masked = masked_read(t, a, at);
        if !require_input(a, body, ins.a) ||
            !masked && binary_op(ins.op) && !require_input(a, body, ins.b) ||
            ins.op == source::LoopOp.Select && !require_input(a, body, ins.bound) { return false; }
        let lhs = a.regs[ins.a];
        expire(a, ins.a, at);
        if masked { ins = t.code[i]; i += 1; }
        var op = Operation { op: ins.op, a: lhs, masked: masked };
        if is_guard(ins.op) { body.ops.push(op); continue; }
        if binary_op(ins.op) {
            op.b = a.regs[ins.b];
            expire(a, ins.b, at);
            if ins.op == source::LoopOp.Bitwise { op.selector = ins.bound; }
            if ins.op == source::LoopOp.Select {
                op.selector = a.regs[ins.bound];
                expire(a, ins.bound, at);
            }
        }
        if table_read(ins.op) {
            // At native entry a view has already been decoded into
            // the same bank of doubles as a dense array.
            if ins.op == source::LoopOp.ViewRead { op.op = source::LoopOp.Element; }
            op.offset = locate_table(body, ins);
            if op.offset < 0 { return false; }
            op.selector = ins.bound;
        }
        if a.last[ins.out] < 0 {
            // Even a discarded load must leave the trace at an invalid
            // index. JS could observe an inherited property or getter.
            if table_read(ins.op) { op.result = scratch; body.ops.push(op); }
            continue;
        }
        // A comparison used only by the immediately following guard can
        // branch on flags, without constructing a JS Boolean.
        let consumed = if comparison(ins.op) { guard_length(t, a, i, ins.out) } else { 0 };
        if consumed > 0 {
            i += consumed;
            let positive = t.code[i - 1].op == source::LoopOp.GuardTrue;
            op.use = if positive == (consumed == 1) { Use.Require } else { Use.Reject };
        } else {
            op.result = take(a); if op.result < 0 { return false; }
            a.regs[ins.out] = op.result;
        }
        body.ops.push(op);
    }
    return true;
}
// Use an integer copy of a loop-carried index only when its sole
// backedge assignment advances the same input by exactly one. Entry
// checks for an exact signed word. A slice contains at most 131072
// iterations, so every increment is exact in double precision, even
// across the signed word boundary. Low bits remain valid for masking,
// and a negative or out-of-range index still fails an unsigned bound.
fn index_counter(t: const source::NumericTrace&, a: const Allocation&, body: Body&) {
    for ins in t.code {
        if ins.op != source::LoopOp.Inc && ins.op != source::LoopOp.Dec { continue; }
        var advances = false;
        for cycle in t.cycles {
            if cycle.reg != ins.a { continue; }
            for w in t.writes { if w.slot == cycle.slot && w.reg == ins.out { advances = true; } }
        }
        for m in t.members { if m.initial == ins.a && m.reg == ins.out { advances = true; } }
        if !advances { continue; }
        let reg = a.regs[ins.a];
        for op in body.ops {
            if table_read(op.op) && op.a == reg {
                body.counter = reg;
                body.descending = ins.op == source::LoopOp.Dec;
                return;
            }
        }
    }
}
fn allocate(t: const source::NumericTrace&, count: i64, body: Body&, delayed: bool, separate: bool) -> bool {
    var a = Allocation { available: (1 << count) - 1 };
    if !lifetimes(t, a) { return false; }
    for w, i in t.writes {
        var initial: i64 = -1;
        for cycle in t.cycles { if cycle.slot == w.slot { initial = cycle.reg; break; } }
        // A write-only temporary must survive a guard exit but never
        // supplies an input to the next iteration. On a target with a
        // second register file we can save it there at the backedge.
        if initial < 0 && separate {
            if body.outputs.len == 15 { return false; }
            body.outputs.push(Access { reg: w.reg, slot: output_base + i });
        } else if !pin(a, body, initial, t.regs.len, i) { return false; }
    }
    for m, i in t.members { if !pin(a, body, m.initial, t.regs.len, t.writes.len + i) { return false; } }
    for i in t.regs.len {
        if a.last[i] < 0 || a.defined[i] || a.regs[i] >= 0 { continue; }
        if delayed && a.last[i] < t.code.len { continue; }
        let r = take(a); if r < 0 { return false; }
        a.regs[i] = r; body.loads.push(Access { reg: r, slot: i });
    }
    if !select_ops(t, a, body) { return false; }
    var copies: Copy[..21] = [];
    for i in body.outputs.len {
        let reg = a.regs[body.outputs[i].reg];
        if reg < 0 { return false; }
        body.outputs[i].reg = reg;
    }
    for dest in body.saves {
        let i = dest.slot - output_base;
        let value = if i < t.writes.len { t.writes[i].reg } else { t.members[i - t.writes.len].reg };
        let src = a.regs[value]; if src < 0 { return false; }
        if src != dest.reg { copies.push(Copy { src: src, dst: dest.reg }); }
    }
    index_counter(t, a, body);
    parallel_copies(body, copies);
    return true;
}
// Prefer to hoist all loads. Retry the bounded linear scan with shorter
// invariant lifetimes before leaving an overfull trace to the interpreter.
fn plan(t: const source::NumericTrace&, count: i64, body: Body&, separate: bool = false) -> bool {
    if count < 1 || count > scratch || t.writes.len + t.members.len > scratch { return false; }
    if allocate(t, count, body, false, separate) { return true; }
    body = Body {};
    return allocate(t, count, body, true, separate);
}

// Integer loops can stay in general-purpose registers. The leaf
// computes additions and comparisons at full width and narrows to 32 bits
// only at a JS bitwise operation. No negative zero can arise from these
// operations on integer inputs other than negative zero itself.
let batch_steps: i64 = 131072;
let entry_bound: i64 = 1 << 32;
let loop_bound:  i64 = 1 << 33;

let sum_entry: i64 = 1 << 49;
let sum_bound: i64 = sum_entry + batch_steps * loop_bound;
struct WordInput { slot: i64, limit: i64 = entry_bound }
fn fits_integer(n: f64, limit: i64) -> bool {
    return n >= -limit && n <= limit && n == trunc(n) && (n != 0 || 1.0 / n > 0);
}
fn integer_inputs(t: const source::NumericTrace&, inputs: const WordInput[:]) -> bool {
    for input in inputs {
        if !fits_integer(t.regs[input.slot], input.limit) { return false; }
    }
    return true;
}
fn word_path(t: const source::NumericTrace&) -> bool {
    var candidate = false;
    for ins in t.code {
        match ins.op {
            Bitwise, Add, Sub, Element, Index, ViewRead => { candidate = true; },
            Inc, Dec, Not, Eq, Lt, Le, Gt, Ge, GuardTrue, GuardFalse => {},
            _ => { return false; },
        }
    }
    return candidate;
}
fn feeds_back(t: const source::NumericTrace&, before: i64, after: i64) -> bool {
    for m in t.members { if m.initial == before && m.reg == after { return true; } }
    for cycle in t.cycles {
        if cycle.reg != before { continue; }
        for w in t.writes { if w.slot == cycle.slot && w.reg == after { return true; } }
    }
    return false;
}
// Propagate absolute upper bounds over one iteration. Each backedge
// assignment must reproduce the assumed bound or advance its own
// input by a bounded amount. Counters advance by one. Accumulators
// may add or subtract any narrow value per iteration. Separate their
// bounds before propagation so a growing sum cannot feed another sum.
// Intermediate results must be exact as both JS Numbers and integers.
fn word_ranges(t: const source::NumericTrace&, inputs: WordInput[..128]&) -> bool {
    var bound: i64[128] = [loop_bound; 128];
    var step:  i64[128] = [-1; 128];
    // An inlined inc/dec call uses ordinary addition or subtraction
    // with an invariant one. Guard that operand on each batch too.
    for i in inputs.len {
        let slot = inputs[i].slot;
        if !fits_integer(t.regs[slot], 1) { continue; }
        var fixed = true;
        for cycle in t.cycles { if cycle.reg == slot { fixed = false; } }
        for member in t.members { if member.initial == slot { fixed = false; } }
        if fixed { bound[slot] = 1; inputs[i].limit = 1; }
    }
    for ins in t.code {
        if ins.op != source::LoopOp.Add && ins.op != source::LoopOp.Sub { continue; }
        if bound[ins.b] > 1 && feeds_back(t, ins.a, ins.out) { bound[ins.a] = sum_bound; }
        if bound[ins.a] > 1 && feeds_back(t, ins.b, ins.out) { bound[ins.b] = sum_bound; }
    }
    for i in inputs.len {
        if bound[inputs[i].slot] == sum_bound { inputs[i].limit = sum_entry; }
    }
    for ins in t.code {
        if is_guard(ins.op) { continue; }
        match ins.op {
            Bitwise, Element, Index, ViewRead => { bound[ins.out] = entry_bound; },
            Add, Sub => {
                bound[ins.out] = bound[ins.a] + bound[ins.b];
                if bound[ins.b] <= 1 || bound[ins.a] == sum_bound && bound[ins.b] <= loop_bound { step[ins.out] = ins.a; }
                if bound[ins.a] <= 1 || bound[ins.b] == sum_bound && bound[ins.a] <= loop_bound { step[ins.out] = ins.b; }
            },
            Inc, Dec => {
                bound[ins.out] = bound[ins.a] + 1;
                step[ins.out] = ins.a;
            },
            _ => { bound[ins.out] = 1; },
        }
        if bound[ins.out] >= 1 << 53 { return false; }
    }
    for cycle in t.cycles {
        for w in t.writes {
            if w.slot == cycle.slot && bound[w.reg] > loop_bound && step[w.reg] != cycle.reg { return false; }
        }
    }
    for m in t.members {
        if bound[m.reg] > loop_bound && step[m.reg] != m.initial { return false; }
    }
    return true;
}
fn word_plan(t: const source::NumericTrace&, count: i64, body: Body&, inputs: WordInput[..128]&, spare_outputs: bool) -> bool {
    if !word_path(t) { return false; }
    if !plan(t, count, body) {
        if !spare_outputs { return false; }
        body = Body {};
        if !plan(t, count, body, true) { return false; }
    }
    for op in body.ops {
        if is_guard(op.op) || op.op == source::LoopOp.Not || comparison(op.op) && op.use == Use.Value { return false; }
    }
    for load in body.loads { if load.slot < output_base { inputs.push(WordInput { slot: load.slot }); } }
    for load in body.reloads { inputs.push(WordInput { slot: load.slot }); }
    body.counter = -1; // Integer indices already live in general registers.
    return inputs.len > 0 && word_ranges(t, inputs) && integer_inputs(t, inputs);
}
