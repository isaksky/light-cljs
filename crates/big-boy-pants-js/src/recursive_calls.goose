import std;
import .source_vm;
import .numeric_calls;
import .realm;
import .compiler_intrinsics;

namespace source;

// Recursion often reaches a subproblem already solved in the same call.
// Reuse only a completed scalar result of the *same closure*. This table
// lives inside a single dispatch slice. Every instruction between recording
// and reuse, in every frame, must pass a read-only check. Even a potential
// getter, coercion, write, builtin or exceptional exit ends the region.
// Captures, dynamic globals and object fields therefore cannot go stale.
// A shallower hit with at least the original stack space also preserves
// the stack limit. Metered jobs never enter this optimization.
struct ScalarResult {
    args: Value[..4] = [], value: Value, depth: i64, stack: i64,
}
root struct CallMemo {
    active: bool = false, target: Value = js_undefined(),
    floor:  i64  = 0, blocked: i64 = -1, rows: ScalarResult[>..] = [],
}

inline fn scalar_input(v: Value) -> bool {
    return v.is_number() || v.is_bool() || v.is_null() || v.is_undefined();
}
fn ordinary_read(h: const Heap&, v: Value, name: Value) -> bool {
    let key = trace_key(h, name);
    if !key.is_string() { return false; }
    var current = v;
    for _ in 6 {
        if !current.is_object() { return false; }
        let n .= node(h, current.id());
        if n.kind == node_kind::Closure || n.kind == node_kind::Builtin {
            if key != find_key(h, "call") { return false; }
        } else if n.kind != node_kind::Object || n.run_count() != 0 { return false; }
        if n.initialized() && n.key_count() > 4096 { return false; }
        let field = trace_field(h, current.id(), key);
        if !field.is_hole() { return !is_accessor(field); }
        current = prototype(h, current.id());
    }
    return false;
}
// invoke_direct tries registered intrinsics even with zero room for prepared
// calls. Their effects can bypass the bytecode checks below (e.g. atom reset).
fn bytecode_only(h: const Heap&, closure: Value) -> bool {
    return closure.id() >= h.intrinsics.len || h.intrinsics[closure.id()] == Intrinsic.None;
}
fn closure_call(job: const Job&, count: i64, method: bool) -> bool {
    let p = job.operands.len - count - 1; let callee = job.operands[p];
    if !callee.is_object() { return false; }
    let n .= node(job.heap, callee.id());
    if n.kind == node_kind::Closure { return bytecode_only(job.heap, callee); }
    if method && n.kind == node_kind::Builtin && builtin_code_is(n.function, Builtin.FunctionPrototypeCall) {
        let target = job.operands[p - 1];
        return target.is_object() && node(job.heap, target.id()).kind == node_kind::Closure && bytecode_only(job.heap, target);
    }
    return false;
}
fn read_only_step(job: const Job&, op: Ins, f: const Function&, at: i64) -> bool {
    let h .= job.heap; let n = job.operands.len;
    return match op {
        Const, ConstTest, Undefined, Load, Store, Pop, Dup, DupAnd, DupOr, DupPresent, DupNullish, Dup2, Dup3, Not, NotBranch, Callee, Capture, Global, Return => true,
        Jump j => j.to > at,
        JumpUnless j => j.to > at,
        Binary, Numeric2 => scalar_input(job.operands[n - 1]) && scalar_input(job.operands[n - 2]),
        Unary => scalar_input(job.operands[n - 1]),
        ReadCell => !trace_cell(h, job.operands[n - 1]).is_hole(),
        Arguments => f.strict && at == f.start,
        GetNamed g => ordinary_read(h, job.operands[n - 1], h.constants[f.constants + g.k]),
        GetIndexed => ordinary_read(h, job.operands[n - 2], job.operands[n - 1]),
        GetGlobal g => {
            let key = trace_key(h, h.constants[f.constants + g.k]);
            if !key.is_string() { return false; }
            if job.lexicals.is_object() {
                let b = trace_field(h, job.lexicals.id(), key);
                if !b.is_hole() { return !trace_cell(h, b).is_hole(); }
            }
            ordinary_read(h, h.global, key)
        },
        Call c => closure_call(job, c.argc, false),
        CallMethod c => closure_call(job, c.argc, true),
        _ => false,
    };
}
fn reuse_call(m: CallMemo&, job: const Job&, top: i64, f: const Function&) -> Value {
    let frame .= job.frames[top];
    if !m.active {
        if top == 0 || frame.function == m.blocked || job.frames[top - 1].callee != frame.callee ||
          job.heap.limits.steps != 0x7fffffffffffffff || job.heap.limits.work != 0x7fffffffffffffff ||
          job.protected_nodes != 0 || frame.argument_count > 4 { return js_hole(); }
        let args = frame.local_base + f.locals;
        for i in frame.argument_count { if !scalar_input(job.locals[args + i]) { return js_hole(); } }
        m.active = true; m.floor = top; m.target = frame.callee; m.rows.clear();
    }
    if f.generator || f.asynchronous || !frame.input.is_undefined() {
        m.active = false; return js_hole();
    }
    if frame.callee != m.target || frame.argument_count > 4 { return js_hole(); }
    let args = frame.local_base + f.locals;
    let space = job.locals.len + job.operands.len;
    var i = m.rows.len;
    while i > 0 {
        i -= 1; let hit .= m.rows[i];
        if top > hit.depth || space > hit.stack || frame.argument_count != hit.args.len { continue; }
        var equal = true;
        for a, j in hit.args { if !same_bits(job.locals[args + j], a) { equal = false; break; } }
        if equal { return hit.value; }
    }
    return js_hole();
}
fn remember_result(m: CallMemo&, job: const Job&, top: i64, f: const Function&, result: Value) {
    if top < m.floor { m.active = false; return; }
    let frame .= job.frames[top];
    if frame.callee != m.target || m.rows.len >= 64 || !scalar_input(result) || frame.argument_count > 4 { return; }
    var row = ScalarResult { value: result, depth: top, stack: job.locals.len + frame.operand_base };
    let args = frame.local_base + f.locals;
    for i in frame.argument_count {
        let v = job.locals[args + i]; if !scalar_input(v) { return; } row.args.push(v);
    }
    m.rows.push(row);
}
