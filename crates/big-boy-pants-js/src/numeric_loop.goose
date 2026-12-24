import std;
import math;
import .source_vm;
import .numeric_calls;
import .service_code;
import .buffers;
import .property_cache;
import .export_schema;

namespace source;

// A trace lives inside a job. It is dropped before every
// collection, suspension or image change. Only straight
// paths through validated bytecode with an empty operand stack at both
// ends are eligible. Recording reads the heap but never executes a helper.
// A guard failure discards the entire unfinished iteration. The VM then
// resumes at the header, with even the locations of faults unchanged.
enum LoopOp { Add, Sub, Mul, Div, Rem, Eq, Lt, Le, Gt, Ge, GuardTrue, GuardFalse, Index, Element, ViewRead, Not, Inc, Dec, Neg,
    Bitwise, NaN, Finite, Integer, SafeInteger, Decimal, ParseDecimal, Select }
enum LoopType { Number, Bool, Box, Collection, Constant, Arguments }
struct LoopIns { op: LoopOp, a: i64, b: i64 = 0, out: i64 = 0, bound: i64 = 0 }
struct LoopRead { slot: i64, reg: i64, original: Value }
struct LoopWrite { slot: i64, reg: i64 }
// An existing, writable, own data property carried around the loop.
// The owner and slot identify aliases even through prototype lookups.
struct LoopMember { owner: i64, slot: i64, initial: i64, reg: i64 }
struct LoopEntry { value: f64, cost: i64 = 0 }
struct NumericTrace {
    calls:   bool             = false,
    steps:   i64              = 0, extra: i64 = 0, committed: i64 = 0,
    reads:   LoopRead[..128]  = [], writes: LoopWrite[..128] = [],
    cycles:  LoopWrite[..128] = [], code: LoopIns[..128] = [],
    regs:    f64[..128]       = [], data: LoopEntry[..256] = [],
    output:  i64              = -1, append_reg: i64 = 0, append_if: i64 = -1, output_index: i64 = -1,
    members: LoopMember[..16] = [],
}
root struct LoopCache {
    header:         i64  = -1, base: i64 = -1, visited: bool = false,
    inline_ready:   bool = false, active: bool = false, scratch: LoopScratch[>..] = [],
    realm:          i64  = -1, reclaims: i64 = 0,
    native_enabled: bool = false, native_attempted: bool = false, native_page: i64 = -1,
    // A successful trace is a hint about the *code* only. At a later
    // entry, including in another closure, record using the current
    // bindings and shapes before interpreting a warm-up iteration.
    entries: i64[64] = [-1; 64],
}
struct LoopReg { kind: LoopType, object: Value = js_undefined() }
struct Recorder {
    slots:       i64[..128]     = [], initial: i64[..128] = [], stack: i64[..128] = [],
    types:       LoopReg[..128] = [], arrays: i64[..8] = [],
    cold_callee: i64            = -1,
}

// A plan may die every few iterations (for example at the end of a
// short array). Allocate only on demand and reuse the bounded work
// arrays until invalidation. Only live prefixes contain VM references.
struct LoopScratch { trace: NumericTrace = NumericTrace {}, recorder: Recorder = Recorder {} }

// Append one immutable default on first use. Rebuilding the nested bounded
// arrays here clears and copies several large temporaries after each effect.
const EMPTY_LOOP_SCRATCH: LoopScratch[1] = [LoopScratch {}];
fn prepare_loop(cache: LoopCache&) {
    cache.active = false; cache.native_attempted = false; cache.native_page = -1;
    if cache.scratch.len == 0 { cache.scratch.append(EMPTY_LOOP_SCRATCH); return; }
    let t .= cache.scratch[0].trace;
    t.calls = false; t.steps = 0; t.extra = 0; t.committed = 0;
    t.reads.clear(); t.writes.clear(); t.cycles.clear(); t.code.clear();
    t.regs.clear(); t.data.clear(); t.members.clear();
    t.output = -1; t.append_reg = 0; t.append_if = -1; t.output_index = -1;
    let r .= cache.scratch[0].recorder;
    r.slots.clear(); r.initial.clear(); r.stack.clear(); r.types.clear(); r.arrays.clear();
    r.cold_callee = -1;
}

fn loop_reg(t: NumericTrace&, r: Recorder&, n: f64, kind: LoopType = LoopType.Number, object: Value = js_undefined()) -> i64 {
    let i = t.regs.len;
    r.types.push(LoopReg { kind: kind, object: object });
    t.regs.push(n);
    return i;
}

fn loop_value(t: NumericTrace&, r: Recorder&, h: const Heap&, v: Value) -> i64 {
    if v.is_number() { return loop_reg(t, r, v.num()); }
    if v.is_bool() { return loop_reg(t, r, if v.flag() { 1 } else { 0 }, LoopType.Bool); }
    if !v.is_object() || v.id() >= h.nodes.len { return -1; }
    let row .= h.nodes[v.id()];
    // Scalar NaNs compare equal by identity before form_equal unboxes.
    if row.kind == node_kind::Scalar && row.value.is_number() && row.value.num() == row.value.num() {
        return loop_reg(t, r, row.value.num(), LoopType.Box, v);
    }
    if row.kind == node_kind::Vector || row.kind == node_kind::Map {
        return loop_reg(t, r, if row.kind == node_kind::Map { row.count / 2 } else { row.count }, LoopType.Collection, v);
    }
    return -1;
}

inline fn loop_number(kind: LoopType) -> bool { return kind == LoopType.Number || kind == LoopType.Box; }
inline fn safe_integer(n: f64) -> bool {
    return n >= -9007199254740991.0 && n <= 9007199254740991.0 && trunc(n) == n;
}
inline fn loop_math(op: LoopOp, a: f64, b: f64, selector: i64 = 0) -> f64 {
    return match op {
        Add => a + b, Sub => a - b, Mul => a * b, Div => a / b, Rem => a % b,
        Inc => a + 1, Dec => a - 1, Neg => -a,
        Bitwise => bitwise(selector, a, b),
        NaN => if a != a { 1.0 } else { 0.0 },
        Finite => if a - a == 0 { 1.0 } else { 0.0 },
        Integer => if a - a == 0 && trunc(a) == a { 1.0 } else { 0.0 },
        SafeInteger => if safe_integer(a) { 1.0 } else { 0.0 },
        Decimal, ParseDecimal => if a == 0 { 0.0 } else { a },
        Eq => if a == b { 1.0 } else { 0.0 }, Lt => if a < b { 1.0 } else { 0.0 },
        Le => if a <= b { 1.0 } else { 0.0 }, Gt => if a > b { 1.0 } else { 0.0 },
        Ge => if a >= b { 1.0 } else { 0.0 }, _ => 0.0,
    };
}
fn record_binary(t: NumericTrace&, r: Recorder&, op: i64, unbox: bool) -> bool {
    if r.stack.len < 2 { return false; }
    let b = r.stack.pop(); let a = r.stack.pop();
    if unbox {
        if !loop_number(r.types[a].kind) || !loop_number(r.types[b].kind) { return false; }
    } else if r.types[a].kind != LoopType.Number || r.types[b].kind != LoopType.Number { return false; }
    var flag = false;
    let action = match op {
        opcode::Add, opcode::Plus => LoopOp.Add, opcode::Sub => LoopOp.Sub, opcode::Mul => LoopOp.Mul,
        opcode::Div => LoopOp.Div, opcode::Rem => LoopOp.Rem,
        opcode::BitAnd, opcode::BitOr, opcode::BitXor, opcode::Shl, opcode::Sar, opcode::UShr => LoopOp.Bitwise,
        opcode::StrictEq, opcode::LooseEq => { flag = true; LoopOp.Eq },
        opcode::Lt, opcode::CompareLt => { flag = true; LoopOp.Lt },
        opcode::Gt, opcode::CompareGt => { flag = true; LoopOp.Gt },
        opcode::Le, opcode::CompareLe => { flag = true; LoopOp.Le },
        opcode::Ge, opcode::CompareGe => { flag = true; LoopOp.Ge },
        _ => { return false; },
    };
    let value = loop_math(action, t.regs[a], t.regs[b], op);
    let reg = loop_reg(t, r, value, if flag { LoopType.Bool } else { LoopType.Number });
    t.code.push(LoopIns { op: action, a: a, b: b, out: reg, bound: op });
    r.stack.push(reg);
    return true;
}

fn record_unary(t: NumericTrace&, r: Recorder&, op: u8) -> bool {
    if r.stack.len == 0 || r.types[r.stack[r.stack.len - 1]].kind != LoopType.Number { return false; }
    let action = match op {
        opcode::Neg => LoopOp.Neg, opcode::Inc => LoopOp.Inc, opcode::Dec => LoopOp.Dec,
        opcode::ToNumber, opcode::ToNumeric => { return true; },
        _ => { return false; },
    };
    let a = r.stack.pop();
    let reg = loop_reg(t, r, loop_math(action, t.regs[a], 0));
    t.code.push(LoopIns { op: action, a: a, b: a, out: reg });
    r.stack.push(reg);
    return true;
}

// Pack an immutable vector or dense numeric map once. Each map cell keeps
// the exact number of structural comparisons the ordinary lookup charges.
// Reject mixed keys, missing indices, duplicates and boxed results. All
// impure conversions and out-of-bounds accesses stay with the interpreter.
fn record_index(t: NumericTrace&, r: Recorder&, h: const Heap&, fallback: bool) -> bool {
    if r.stack.len < (if fallback { 3 } else { 2 }) { return false; }
    if fallback { r.stack.pop(); }
    let k = r.stack.pop(); let a = r.stack.pop();
    if r.types[a].kind != LoopType.Collection || !loop_number(r.types[k].kind) { return false; }
    let row .= h.nodes[r.types[a].object.id()];
    let m = row.kind == node_kind::Map;
    let count = if m { row.count / 2 } else { row.count };
    let n = t.regs[k];
    if !(n >= 0 && n < count) || n != trunc(n) || count > 256 - t.data.len { return false; }
    let start = t.data.len;
    for i in count { t.data.push(LoopEntry { value: 0 }); }
    for i in count {
        var at: i64 = i;
        if m {
            let key = slot(h, row.start + i * 2);
            if !key.is_number() || !(key.num() >= 0 && key.num() < count) || key.num() != trunc(key.num()) { return false; }
            at = key.num() as i64;
            if t.data[start + at].cost != 0 { return false; }
        }
        let v = slot(h, row.start + (if m { i * 2 + 1 } else { i }));
        if !v.is_number() { return false; }
        t.data[start + at] = LoopEntry { value: v.num(), cost: if m { i + 1 } else { 0 } };
    }
    let out = loop_reg(t, r, t.data[start + (n as i64)].value);
    t.code.push(LoopIns { op: LoopOp.Index, a: k, b: start, out: out, bound: count });
    r.stack.push(out);
    return true;
}

fn record_form(t: NumericTrace&, r: Recorder&, h: const Heap&, op: i64) -> bool {
    if r.stack.len == 0 { return false; }
    let a = r.stack[r.stack.len - 1]; let kind = r.types[a].kind;
    match op {
        form_op::Value => {
            // Boxed inputs are guarded by identity. Never convert a plain
            // alias of a box to its payload in a local write.
            if kind == LoopType.Box {
                let reg = loop_reg(t, r, t.regs[a]);
                r.stack[r.stack.len - 1] = reg;
            }
            return true;
        },
        form_op::CljTruth => { return kind == LoopType.Bool; },
        form_op::Equals => { t.extra += 1; return record_binary(t, r, opcode::StrictEq, true); },
        form_op::Count, form_op::CljCount => {
            if kind != LoopType.Collection { return false; }
            t.extra += 1; // demand_map
            let reg = loop_reg(t, r, t.regs[a]);
            r.stack[r.stack.len - 1] = reg;
            return true;
        },
        form_op::CljGet, form_op::Get, form_op::CljGet2 => {
            return record_index(t, r, h, op != form_op::CljGet2);
        },
        _ => { return false; },
    }
}

fn finish_loop(t: NumericTrace&, r: const Recorder&, f: const Function&, lb: i64) -> bool {
    for i in f.locals {
        let dst = r.initial[i]; let src = r.slots[i];
        if src == dst { continue; }
        if dst >= 0 && src >= 0 && r.types[src].kind == LoopType.Constant && r.types[dst].kind == LoopType.Constant &&
            r.types[src].object == r.types[dst].object { continue; }
        if src < 0 || r.types[src].kind != LoopType.Number { return false; }
        t.writes.push(LoopWrite { slot: lb + i, reg: src });
        if dst >= 0 {
            if r.types[dst].kind != LoopType.Number { return false; }
            t.cycles.push(LoopWrite { slot: lb + i, reg: dst });
        }
    }
    return true;
}

fn record_loop(t: NumericTrace&, r: Recorder&, job: const Job&, lb: i64, f: const Function&, header: i64) -> bool {
    let h .= job.heap;
    if f.locals > 128 || lb + f.locals > job.locals.len { return false; }
    for i in f.locals { r.slots.push(-1); r.initial.push(-1); }
    var pc = header;
    // Each bytecode contributes at most one register and one instruction.
    // Follow forward branches only. A nested or very long loop is declined.
    while t.steps < 128 && pc >= header && pc < f.start + f.count {
        t.steps += 1;
        let op = h.code.ins[pc]; pc += 1;
        match op {
            Const c => {
                let reg = loop_value(t, r, h, h.constants[f.constants + c.k]);
                if reg < 0 { return false; }
                r.stack.push(reg);
            },
            ConstTest c => {
                let reg = loop_value(t, r, h, h.constants[f.constants + c.k]);
                if reg < 0 { return false; }
                r.stack.push(reg);
            },
            Load l => {
                if l.slot >= f.locals { return false; }
                if r.slots[l.slot] < 0 {
                    let v = job.locals[lb + l.slot];
                    let reg = loop_value(t, r, h, v);
                    if reg < 0 { return false; }
                    t.reads.push(LoopRead { slot: lb + l.slot, reg: reg, original: v });
                    r.slots[l.slot] = reg; r.initial[l.slot] = reg;
                }
                r.stack.push(r.slots[l.slot]);
            },
            LoadGetNamed, LoadGetNamedStore, LoadJumpUnless, LoadLoad, LoadConst => {
                let _, _, slot_u32 = op_parts(op); let slot: i64 = slot_u32;
                if slot >= f.locals { return false; }
                if r.slots[slot] < 0 {
                    let v = job.locals[lb + slot];
                    let reg = loop_value(t, r, h, v);
                    if reg < 0 { return false; }
                    t.reads.push(LoopRead { slot: lb + slot, reg: reg, original: v });
                    r.slots[slot] = reg; r.initial[slot] = reg;
                }
                r.stack.push(r.slots[slot]);
            },
            Store s => {
                if s.slot >= f.locals || r.stack.len == 0 { return false; }
                r.slots[s.slot] = r.stack.pop();
            },
            Dup, DupGetNamed, DupGetNamedLoad, DupStorePop, DupAnd, DupOr, DupPresent, DupNullish => { if r.stack.len == 0 { return false; } let v = r.stack[r.stack.len - 1]; r.stack.push(v); },
            Pop => { if r.stack.len == 0 { return false; } r.stack.pop(); },
            Numeric2 => {
                if r.stack.len < 2 || r.types[r.stack[r.stack.len - 1]].kind != LoopType.Number || r.types[r.stack[r.stack.len - 2]].kind != LoopType.Number { return false; }
            },
            Binary b => { if !record_binary(t, r, b.op, false) { return false; } },
            StrictEq, StrictEqJumpUnless, StrictEqNot, StrictEqNotBranch => { if !record_binary(t, r, opcode::StrictEq, false) { return false; } },
            Unary u => { if !record_unary(t, r, u.op) { return false; } },
            Form x => { if !record_form(t, r, h, x.op) { return false; } },
            JumpUnless j => {
                if r.stack.len == 0 { return false; }
                let a = r.stack.pop();
                if r.types[a].kind != LoopType.Bool { return false; }
                let yes = t.regs[a] != 0;
                t.code.push(LoopIns { op: if yes { LoopOp.GuardTrue } else { LoopOp.GuardFalse }, a: a });
                if !yes { if j.to < pc { return false; } pc = j.to; }
            },
            Jump j => {
                if j.to == header {
                    if r.stack.len != 0 { return false; }
                    if !finish_loop(t, r, f, lb) { return false; }
                    return true;
                }
                if j.to < pc { return false; }
                pc = j.to;
            },
            _ => { return false; },
        }
    }
    return false;
}

fn load_loop(t: NumericTrace&, job: const Job&) -> bool {
    let regs = t.regs[..];
    for read in t.reads {
        let v = job.locals[read.slot];
        if read.original.is_number() {
            if !v.is_number() { return false; }
            regs[read.reg] = v.num();
        } else if read.original != v { return false; }
    }
    return true;
}

// An iteration is committed only when every guard and both budgets pass.
// The last partial iteration always runs through ordinary dispatch, so
// cancellation, single stepping and the order of limit failures agree.
fn run_numeric_loop(t: NumericTrace&, job: Job&, fuel: i64, work: i64) -> i64, i64 {
    if !load_loop(t, job) { return 0, 0; }
    let regs = t.regs[..];
    var ran: i64 = 0; var extra: i64 = 0;
    let code = t.code[..]; let data = t.data[..];
    var remaining = work;
    while fuel - ran >= t.steps && remaining >= t.steps + t.extra {
        var cost = t.extra;
        for op in code {
            let x = regs[op.a];
            match op.op {
                Not => { regs[op.out] = 1.0 - x; },
                Select => { regs[op.out] = if regs[op.bound] != 0 { x } else { regs[op.b] }; },
                GuardTrue => { if x == 0 { return ran, extra; } },
                GuardFalse => { if x != 0 { return ran, extra; } },
                ViewRead => {
                    if !(x >= 0 && x < op.bound) || x != trunc(x) { return ran, extra; }
                    regs[op.out] = view_number(job.heap, node(job.heap, op.b), x as i64);
                },
                Element => {
                    if !(x >= 0 && x < op.bound) || x != trunc(x) { return ran, extra; }
                    let v = slot(job.heap, op.b + (x as i64));
                    if !v.is_number() { return ran, extra; }
                    regs[op.out] = v.num();
                },
                Index => {
                    if !(x >= 0 && x < op.bound) || x != trunc(x) { return ran, extra; }
                    let cell = data[op.b + (x as i64)];
                    cost += cell.cost; regs[op.out] = cell.value;
                },
                ParseDecimal => {
                    if regs[op.b] != 10.0 || !safe_integer(x) { return ran, extra; }
                    regs[op.out] = if x == 0 { 0.0 } else { x };
                },
                _ => { regs[op.out] = loop_math(op.op, x, regs[op.b], op.bound); },
            }
        }
        if remaining < t.steps + cost { break; }
        remaining -= t.steps + cost;
        // At most one dense write, only to an array never observed by
        // any read in the trace. A later guard can therefore abort the
        // iteration without having performed the write. Growth preserves
        // the original allocation pattern and all earlier slot offsets.
        if t.output >= 0 && (t.append_if < 0 || regs[t.append_if] != 0) {
            let h .= job.heap;
            if bitmap_array(node(h, t.output)) { break; }
            let len = node(h, t.output).length as i64;
            var index = len;
            if t.output_index >= 0 {
                let x = regs[t.output_index];
                if !(x >= 0 && x <= len) || x != trunc(x) { break; }
                index = x as i64;
            }
            let count = node(h, t.output).count;
            if index >= h.limits.values || index >= 4294967295 ||
                index >= count && (!values_fit(h, index + 1) || sparse_write(count, index)) { break; }
            // set_element charges immediately, before finish_inline pays
            // for the trace. A dense write costs at most a doubled u32
            // run plus its old rows. Only price growth near the limit.
            if remaining < (1 << 34) {
                if remaining < 1 { break; }
                if index >= count {
                    let _, growth, _ = element_growth(h, t.output, index);
                    if remaining < growth { break; }
                }
            }
            let before = h.work;
            if !set_element(h, object(t.output), index, number(regs[t.append_reg])) { break; }
            remaining -= h.work - before;
        }
        // Perform parallel assignments in two passes. A swap must see
        // both old values, even when the body contains no arithmetic.
        for dst in t.writes { job.locals[dst.slot] = number(regs[dst.reg]); }
        for field in t.members { set_slot_value(job.heap, field.owner, field.slot, number(regs[field.reg])); }
        for src in t.cycles { regs[src.reg] = job.locals[src.slot].num(); }
        for field in t.members { regs[field.initial] = slot_value(job.heap, field.owner, field.slot).num(); }
        ran += t.steps; extra += cost;
    }
    return ran, extra;
}

fn start_inline(cache: LoopCache&, job: Job&, lb: i64, f: const Function&, header: i64) -> bool {
    for _ in 9 {
        prepare_loop(cache);
        let plan .= cache.scratch[0].trace;
        let rec .= cache.scratch[0].recorder;
        if record_calls(plan, rec, job, lb, f, header) {
            plan.calls = true; fold_invariants(plan);
            cache.entries[header & (cache.entries.len - 1)] = header;
            cache.header = header; cache.base = lb; cache.visited = true;
            cache.inline_ready = true;
            return true;
        }
        if rec.cold_callee >= 0 {
            let wc = job.writable_code;
            if wc && thaw(wc, rec.cold_callee) { continue; }
        }
        return false;
    }
    return false;
}

// Keep the plan over the dispatcher's short safe-point slices. Only the
// second backedge attempts to record, at most once for any stretch of
// identical backedges. An untraceable loop keeps running without recording.
// An inline trace leaves dispatch and loses its blocked recursive
// function. Arithmetic traces can still run in place in that case.
fn loop_backedge(cache: LoopCache&, job: Job&, lb: i64, f: const Function&, header: i64, fuel: i64, work: i64, allow_exit: bool) -> i64, i64 {
    if cache.header != header || cache.base != lb {
        cache.header = header; cache.base = lb; cache.visited = false;
        cache.active = false; return 0, 0;
    }
    if !cache.visited {
        cache.visited = true;
        prepare_loop(cache);
        let scratch .= cache.scratch[0];
        cache.active = record_loop(scratch.trace, scratch.recorder, job, lb, f, header);
        if !cache.active && allow_exit && job.inline_calls && unlimited_application(job.heap) {
            if start_inline(cache, job, lb, f, header) { return 0, 0; }
        }
    }
    if !cache.active { return 0, 0; }
    let trace .= cache.scratch[0].trace;
    let ran, extra = run_numeric_loop(trace, job, fuel, work);
    // A sustained arithmetic loop can use the same safe point as an
    // inlined trace. Metered sessions still check both budgets.
    if allow_exit && cache.native_enabled && ran >= 1024 && fuel - ran < trace.steps {
        // An Index into a map has a different lookup charge at each
        // position. Keep that data-dependent budget in run_numeric_loop.
        for cell in trace.data { if cell.cost != 0 { return ran, extra; } }
        cache.inline_ready = true; cache.active = false;
        trace.committed = ran;
    }
    return ran, extra;
}
