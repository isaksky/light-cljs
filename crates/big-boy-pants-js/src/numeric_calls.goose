import std;
import math;
import .source_vm;
import .numeric_loop;
import .buffers;
import .export_schema;
import .realm;
import .compiler_intrinsics;

namespace source;

// In the application evaluator a direct arithmetic expression often crosses
// several ordinary JS functions (including Function.prototype.call). Follow
// those calls without executing any user code. Only immutable observations
// within one run of the trace can be folded. A caller never retains the plan
// over an interpreted instruction, an effect, a yield or a collection.
struct InlineCall {
    callee: Value, function: Function, pc: i64,
    base:   i64, operands: i64, argc: i64,
}

// Look up an existing key without interning or mutating a property cache.
fn trace_key(h: const Heap&, key: Value) -> Value {
    if !key.is_string() || h.keys.len == 0 { return js_undefined(); }
    let s = header(h, key.sid());
    if s.key { return key; }
    if s.len > 128 { return js_undefined(); }
    let hash = key_hash(h, s); let mask = h.keys.len - 1;
    var i = hash & mask;
    while h.keys[i].row != no_row() {
        let slot = h.keys[i];
        if slot.hash == hash && same_text(h, string_value(slot.row), key) { return string_value(slot.row); }
        i = (i + 1) & mask;
    }
    return js_undefined();
}
fn trace_field(h: const Heap&, o: i64, k: Value) -> Value {
    let n .= node(h, o);
    if n.initialized() {
        if n.key_count() > 4096 { return js_hole(); }
        var i = n.key_count() as i64;
        while i > 0 { i -= 1; let p = dict_at(h, o, i); if p.key == k { return p.value; } }
    } else {
        var s = n.shape_id();
        while s != 0 {
            let item .= shape_row(h, s);
            if item.key == k { return slot_value(h, o, item.count - 1); }
            s = item.parent;
        }
    }
    return js_hole();
}
// A numeric property may turn out to be written later in the trace.
// Remember every access by its actual owner and slot, independently of
// the object through which it was read. Read-only rows fold to constants.
fn member_slot(t: NumericTrace&, r: Recorder&, h: const Heap&, o: i64, key: Value, write: bool) -> i64 {
    var s = node(h, o).shape_id();
    while s != 0 {
        let item .= shape_row(h, s);
        if item.key == key {
            if write && item.attrs & attr_writable() == 0 { return -1; }
            let index = item.count - 1;
            for field, i in t.members { if field.owner == o && field.slot == index { return i; } }
            let v = slot_value(h, o, index);
            if !v.is_number() || t.members.len >= 16 { return -1; }
            let reg = loop_reg(t, r, v.num()); let at = t.members.len;
            t.members.push(LoopMember { owner: o, slot: index, initial: reg, reg: reg });
            return at;
        }
        s = item.parent;
    }
    return -1;
}
// Only plain data properties are folded. Accessors, proxy traps, exotic
// object kinds, missing properties and lazy prototypes end recording.
fn inline_member(t: NumericTrace&, r: Recorder&, h: const Heap&, value: Value, name: Value) -> bool {
    let key = trace_key(h, name);
    if !key.is_string() { return false; }
    if h.shape_sites_cache.len != shape_sites || h.dictionary_sites.len != shape_sites { return false; }
    if value.is_object() && lazy_function(h, value.id()) && key == find_key(h, "call") { t.extra += 4; }
    var obj = value;
    for i in 8 {
        if !obj.is_object() { break; }
        let n .= node(h, obj.id());
        if n.kind != node_kind::Object && n.kind != node_kind::Closure && n.kind != node_kind::Builtin { break; }
        if n.kind == node_kind::Object && n.run_count() != 0 { break; }
        if n.kind == node_kind::Closure && key != find_key(h, "call") { return false; }
        let field = trace_field(h, obj.id(), key);
        if field.is_number() && n.kind == node_kind::Object && !n.initialized() {
            let found = member_slot(t, r, h, obj.id(), key, false);
            if found < 0 { return false; }
            r.stack.push(t.members[found].reg); return true;
        }
        if !field.is_hole() { return inline_push(t, r, field); }
        obj = prototype(h, obj.id());
    }
    return false;
}
fn inline_store(t: NumericTrace&, r: Recorder&, job: const Job&, name: Value) -> bool {
    let h .= job.heap;
    let src = r.stack.pop(); let obj = r.types[r.stack.pop()].object;
    if !obj.is_object() || obj.id() < job.floor.nodes || !writable(job, obj.id()) || obj == job.root_receiver ||
        r.types[src].kind != LoopType.Number { return false; }
    let n .= node(h, obj.id());
    if n.kind != node_kind::Object || n.run_count() != 0 || n.initialized() { return false; }
    let key = trace_key(h, name);
    if !key.is_string() { return false; }
    let found = member_slot(t, r, h, obj.id(), key, true);
    if found < 0 { return false; }
    t.members[found].reg = src;
    r.stack.push(src);
    return true;
}
fn trace_cell(h: const Heap&, cell: Value) -> Value {
    if !cell.is_object() { return js_hole(); }
    let row .= node(h, cell.id());
    if row.kind != node_kind::Binding || !row.initialized() { return js_hole(); }
    return row.value;
}
fn inline_global(t: NumericTrace&, r: Recorder&, job: const Job&, name: Value) -> bool {
    let h .= job.heap;
    let key = trace_key(h, name);
    if !key.is_string() { return false; }
    if job.lexicals.is_object() {
        let v = trace_field(h, job.lexicals.id(), key);
        if !v.is_hole() { return inline_push(t, r, trace_cell(h, v)); }
    }
    return inline_member(t, r, h, h.global, key);
}
fn inline_value(t: NumericTrace&, r: Recorder&, v: Value) -> i64 {
    if v.is_number() { return loop_reg(t, r, v.num()); }
    if v.is_bool() { return loop_reg(t, r, if v.flag() { 1 } else { 0 }, LoopType.Bool); }
    if v.is_object() || v.is_undefined() || v == js_null() {
        return loop_reg(t, r, 0, LoopType.Constant, v);
    }
    return -1;
}
fn inline_push(t: NumericTrace&, r: Recorder&, v: Value) -> bool {
    let reg = inline_value(t, r, v);
    if reg < 0 { return false; }
    r.stack.push(reg); return true;
}
fn trace_comparison(t: NumericTrace&, r: Recorder&, op: u8) -> bool {
    if r.stack.len < 2 { return false; }
    let a = r.stack[r.stack.len - 2]; let b = r.stack[r.stack.len - 1];
    let lhs = r.types[a]; let rhs = r.types[b];
    if lhs.kind == LoopType.Number && rhs.kind == LoopType.Number { return record_binary(t, r, op, false); }
    if op != opcode::StrictEq && op != opcode::LooseEq { return false; }
    if lhs.kind == LoopType.Arguments || rhs.kind == LoopType.Arguments { return false; }
    r.stack.pop(); r.stack.pop();
    if lhs.kind == LoopType.Bool && rhs.kind == LoopType.Bool {
        let result = loop_reg(t, r, loop_math(LoopOp.Eq, t.regs[a], t.regs[b]), LoopType.Bool);
        t.code.push(LoopIns { op: LoopOp.Eq, a: a, b: b, out: result });
        r.stack.push(result); return true;
    }
    if op == opcode::StrictEq {
        return inline_push(t, r, boolean(lhs.kind == LoopType.Constant && rhs.kind == LoopType.Constant && lhs.object == rhs.object));
    }
    let x = lhs.kind == LoopType.Constant && !lhs.object.is_object();
    let y = rhs.kind == LoopType.Constant && !rhs.object.is_object();
    // Loose equality against a nullish operand cannot call ToPrimitive.
    return (x || y) && inline_push(t, r, boolean(x && y));
}

// Numeric builtins use the resolved function identity. Numeric parseFloat
// round-trips through the shortest decimal representation, losing the sign
// of zero. parseInt is equivalent only for a safe integer in base ten.
fn inline_builtin(t: NumericTrace&, r: Recorder&, h: const Heap&, target: Value, base: i64, first: i64) -> bool {
    let count = r.stack.len - first;
    if count < 1 { return false; }
    let a = r.stack[first];
    if r.types[a].kind != LoopType.Number { return false; }
    let c = node(h, target.id()).function;
    if c >= BUILTINS.len { return false; }
    var b = a;
    var kind = LoopType.Bool;
    let op = match BUILTINS[c].which {
        IsNaN, NumberIsNaN => LoopOp.NaN,
        IsFinite, NumberIsFinite => LoopOp.Finite,
        NumberIsInteger => LoopOp.Integer,
        NumberIsSafeInteger => LoopOp.SafeInteger,
        ParseFloat => { kind = LoopType.Number; LoopOp.Decimal },
        ParseInt => {
            if count < 2 { return false; }
            b = r.stack[first + 1];
            if r.types[b].kind != LoopType.Number || t.regs[b] != 10.0 || !safe_integer(t.regs[a]) { return false; }
            kind = LoopType.Number; LoopOp.ParseDecimal
        },
        _ => { return false; },
    };
    let result = loop_reg(t, r, loop_math(op, t.regs[a], t.regs[b]), kind);
    t.code.push(LoopIns { op: op, a: a, b: b, out: result });
    r.stack.resize(base); r.stack.push(result);
    return true;
}
fn inline_enter(t: NumericTrace&, r: Recorder&, h: const Heap&, frames: InlineCall[..8]&, count: i64, method: bool) -> bool {
    if frames.len >= 8 || count > 32 { return false; }
    let base = r.stack.len - count - (if method { 2 } else { 1 });
    if base < frames[frames.len - 1].operands { return false; }
    var first = r.stack.len - count;
    var target = r.types[r.stack[first - 1]].object;
    if !target.is_object() { return false; }
    if method && node(h, target.id()).kind == node_kind::Builtin && builtin_code_is(node(h, target.id()).function, Builtin.FunctionPrototypeCall) {
        if count == 0 { return false; }
        target = r.types[r.stack[base]].object; first += 1;
    }
    if !target.is_object() { return false; }
    if node(h, target.id()).kind == node_kind::Builtin { return inline_builtin(t, r, h, target, base, first); }
    if node(h, target.id()).kind != node_kind::Closure { return false; }
    if r.stack.len - first <= max_intrinsic_args && !bytecode_only(h, target) { return false; }
    // Unlike reusable call pages, this trace fixes the closure itself.
    if frames[frames.len - 1].callee == target && can_start_memo(h, r.stack.len - first) { return false; }
    let id = node(h, target.id()).function;
    // Recording must never cause a code install or follow an unmapped PC; report
    // cold callees so start_inline can thaw them between recording attempts.
    if id < h.code.cold.len && h.code.cold[id] != 0 {
        r.cold_callee = id;
        return false;
    }
    let f = h.code.functions[id];
    if f.generator || f.asynchronous || f.kind >= constructor::BaseClass || f.eval ||
        r.slots.len + f.locals > 128 || f.params > r.stack.len - first { return false; }
    t.extra += f.locals + r.stack.len - first;
    let locals = r.slots.len;
    for i in f.locals { r.slots.push(if i < f.params { r.stack[first + i] } else { -1 }); }
    frames.push(InlineCall { callee: target, function: f, pc: f.start, base: locals, operands: base, argc: r.stack.len - first });
    r.stack.resize(base);
    return true;
}

// An input can never alias the output. Snapshot only the run position,
// not the array contents. The element instruction guards its index, holes
// and type on each iteration. Recording ends before any observable read.
fn inline_array(r: Recorder&, t: const NumericTrace&, o: i64) -> bool {
    if t.output == o { return false; }
    for id in r.arrays { if id == o { return true; } }
    if r.arrays.len >= 8 { return false; }
    r.arrays.push(o);
    return true;
}
fn inline_index(t: NumericTrace&, r: Recorder&, job: Job&) -> bool {
    let h .= job.heap;
    if r.stack.len < 2 { return false; }
    let k = r.stack.pop(); let ref = r.types[r.stack.pop()].object;
    if !ref.is_object() || r.types[k].kind != LoopType.Number { return false; }
    let row .= node(h, ref.id());
    // A trace can write only ordinary objects and dense JS arrays.
    // Even overlapping views cannot change while this trace runs.
    if direct_number_view(job, ref) {
        let count = view_count(row); let x = t.regs[k];
        if !(x >= 0 && x < count) || x != trunc(x) { return false; }
        let reg = loop_reg(t, r, view_number(h, row, x as i64));
        t.code.push(LoopIns { op: LoopOp.ViewRead, a: k, b: ref.id(), bound: count, out: reg });
        r.stack.push(reg);
        return true;
    }
    // A present slot alone does not rule out key conversion and
    // interning. Recheck on each new recording after a safe point.
    if !dense_access(job, ref) || bitmap_array(row) || !inline_array(r, t, ref.id()) { return false; }
    let bound = min(row.length, row.count);
    let x = t.regs[k];
    if !(x >= 0 && x < bound) || x != trunc(x) { return false; }
    let value = slot(h, row.start + (x as i64));
    if !value.is_number() { return false; }
    let reg = loop_reg(t, r, value.num());
    t.code.push(LoopIns { op: LoopOp.Element, a: k, b: row.start, bound: bound, out: reg });
    r.stack.push(reg);
    return true;
}
// Typed array length is an inherited getter. Require the original
// accessor and prove neither the view nor its concrete prototype shadows it.
fn inline_view_length(t: NumericTrace&, r: Recorder&, h: const Heap&, v: Value, key: Value) -> bool {
    let n .= node(h, v.id());
    let name = trace_key(h, key);
    if !typed(n) || !name.is_string() || name != find_key(h, "length") || n.initialized() || !trace_field(h, v.id(), name).is_hole() { return false; }
    let proto = view_prototype_row(n.function);
    if prototype(h, v.id()) != object(proto) || node(h, proto).initialized() || !trace_field(h, proto, name).is_hole() ||
        prototype(h, proto) != object(typed_prototype_row()) { return false; }
    let field = trace_field(h, typed_prototype_row(), name);
    if !field.is_accessor() || pair(h, field).get != object(realm_function_row(Builtin.TypedLength)) { return false; }
    return inline_push(t, r, number(view_count(n)));
}
fn inline_array_member(t: NumericTrace&, r: Recorder&, h: const Heap&, value: Value, key: Value) -> bool {
    let row .= node(h, value.id());
    if !row.implicit_parent() || row.initialized() { return false; }
    let name = trace_key(h, key);
    if !name.is_string() { return false; }
    if name == find_key(h, "length") {
        t.extra += 6;
        return inline_array(r, t, value.id()) && inline_push(t, r, number(row.length));
    }
    if name != find_key(h, "push") { return false; }
    var method = trace_field(h, value.id(), name);
    if method.is_hole() { method = trace_field(h, array_prototype_row(), name); }
    return inline_push(t, r, method);
}
// A plain dense indexed assignment can also be staged. The live length
// and index are checked on commit. As for push, no read may alias it.
fn inline_element_store(t: NumericTrace&, r: Recorder&, job: Job&) -> bool {
    if t.output >= 0 || r.stack.len < 3 { return false; }
    let src = r.stack.pop(); let index = r.stack.pop(); let dest = r.types[r.stack.pop()].object;
    if r.types[src].kind != LoopType.Number || r.types[index].kind != LoopType.Number ||
        !dense_access(job, dest) || bitmap_array(node(job.heap, dest.id())) || !writable(job, dest.id()) { return false; }
    for id in r.arrays { if id == dest.id() { return false; } }
    t.output = dest.id(); t.append_reg = src; t.output_index = index;
    r.stack.push(src); return true;
}
// A discarded Array.prototype.push result can be committed together
// with the backedge. Nothing in the trace can observe the new length.
fn inline_append(t: NumericTrace&, r: Recorder&, job: Job&) -> bool {
    if r.stack.len < 3 || t.output >= 0 { return false; }
    let top = r.stack.len;
    let method = r.types[r.stack[top - 2]].object;
    if !method.is_object() || node(job.heap, method.id()).kind != node_kind::Builtin ||
        !builtin_code_is(node(job.heap, method.id()).function, Builtin.ArrayPrototypePush) { return false; }
    let dest = r.types[r.stack[top - 3]].object;
    let item = r.stack[top - 1];
    if !dense_access(job, dest) || bitmap_array(node(job.heap, dest.id())) || !writable(job, dest.id()) || r.types[item].kind != LoopType.Number { return false; }
    for id in r.arrays { if id == dest.id() { return false; } }
    t.output = dest.id(); t.append_reg = item; r.stack.resize(top - 3);
    return true;
}

// A short branch whose only possible effect is a single discarded
// one-argument method call can be predicated. Require a stack-neutral body
// of plain reads. Normal recording still proves the callee is the original
// Array.prototype.push and the array has no observable element setters.
fn append_branch(h: const Heap&, start: i64, end: i64) -> bool {
    if end < start + 5 || end > start + 16 { return false; }
    if !(match h.code.ins[end - 1] { Pop => true, _ => false }) ||
        !(match h.code.ins[end - 2] { CallMethod c => c.argc == 1, _ => false }) { return false; }
    var depth: i64 = 0;
    for pc in start..(end - 2) {
        match h.code.ins[pc] {
            Const, ConstTest, Load, LoadGetNamed, LoadGetNamedStore, LoadJumpUnless, LoadLoad, LoadConst,
            Capture, CaptureRead, CaptureReadLoad, CaptureReadConst, CapturePair => { depth += 1; },
            Dup, DupGetNamed, DupGetNamedLoad, DupStorePop, DupAnd, DupOr, DupPresent, DupNullish => { if depth == 0 { return false; } depth += 1; },
            ReadCell, GetNamed => { if depth == 0 { return false; } },
            _ => { return false; },
        }
    }
    return depth == 3;
}

// A skipped arithmetic block with balanced operands has no effects except
// its local writes. Merge each write with the incoming register so the
// next iteration may take either path. The recorder still checks all
// operand types before choosing any numeric operation.
fn assignment_branch(h: const Heap&, start: i64, end: i64) -> bool {
    if end <= start || end > start + 32 { return false; }
    var depth: i64 = 0; var stored = false;
    for pc in start..end {
        match h.code.ins[pc] {
            Const, ConstTest, Load, LoadGetNamed, LoadGetNamedStore, LoadJumpUnless, LoadLoad, LoadConst => { depth += 1; },
            Dup, DupGetNamed, DupGetNamedLoad, DupStorePop, DupAnd, DupOr, DupPresent, DupNullish => { if depth == 0 { return false; } depth += 1; },
            Unary, Not, NotBranch => { if depth == 0 { return false; } },
            Numeric2 => { if depth < 2 { return false; } },
            Binary, StrictEq, StrictEqJumpUnless, StrictEqNot, StrictEqNotBranch => { if depth < 2 { return false; } depth -= 1; },
            Pop => { depth -= 1; },
            Store => { stored = true; depth -= 1; },
            _ => { return false; },
        }
        if depth < 0 { return false; }
    }
    return stored && depth == 0;
}

// Recheck the recorder's policy on resumption too. The caller can
// change the budgets at a slice boundary without a callback or GC.
fn allow_call_loop(job: const Job&) -> bool {
    let limits .= job.heap.limits;
    return job.inline_calls && limits.steps == 0x7fffffffffffffff && limits.work == 0x7fffffffffffffff &&
        job.frames.len + 9 < limits.frames && job.locals.len + job.operands.len + 512 < limits.stack && job.protected_nodes == 0;
}
fn record_calls(t: NumericTrace&, r: Recorder&, job: Job&, lb: i64, f: const Function&, header_pc: i64) -> bool {
    let h .= job.heap;
    if f.locals > 128 || lb + f.locals > job.locals.len || !allow_call_loop(job) { return false; }
    let outer = job.frames[job.frames.len - 1];
    var frames: InlineCall[..8] = [InlineCall { callee: outer.callee, function: f, pc: header_pc, base: 0, operands: 0, argc: outer.argument_count }];
    for i in f.locals { r.slots.push(-1); r.initial.push(-1); }
    var predicated_call: i64 = -1;
    var merge_end:       i64 = -1; var condition: i64 = -1;
    while t.steps < 224 && t.regs.len < 128 && t.code.len < 128 && r.stack.len < 128 {
        let top = frames.len - 1;
        let frame = frames[top]; let row = frame.function;
        let pc = frame.pc;
        if pc < row.start || pc >= row.start + row.count { return false; }
        if pc == merge_end { merge_end = -1; }
        frames[top].pc += 1;
        let ins = h.code.ins[pc];
        t.steps += 1;
        match ins {
            Const c => { if !inline_push(t, r, h.constants[row.constants + c.k]) { return false; } },
            ConstTest c => { if !inline_push(t, r, h.constants[row.constants + c.k]) { return false; } },
            Undefined => { if !inline_push(t, r, js_undefined()) { return false; } },
            Load, LoadGetNamed, LoadGetNamedStore, LoadJumpUnless, LoadLoad, LoadConst => {
                let _, _, slot_u32 = op_parts(ins);
                let index = frame.base + slot_u32;
                if r.slots[index] < 0 {
                    if top != 0 { return false; }
                    let v = job.locals[lb + index];
                    let reg = inline_value(t, r, v);
                    if reg < 0 { return false; }
                    r.slots[index] = reg; r.initial[index] = reg;
                    t.reads.push(LoopRead { slot: lb + index, reg: reg, original: v });
                }
                if r.types[r.slots[index]].kind == LoopType.Arguments &&
                    (pc + 1 >= row.start + row.count || op_code(h.code, pc + 1) != opcode::GetField) { return false; }
                r.stack.push(r.slots[index]);
            },
            Store s => {
                if r.stack.len <= frame.operands { return false; }
                let src = r.stack.pop(); let index = frame.base + s.slot;
                if merge_end < 0 { r.slots[index] = src; continue; }
                var old = r.slots[index];
                if old < 0 {
                    if top != 0 || t.regs.len >= 127 { return false; }
                    let incoming = job.locals[lb + index];
                    if !incoming.is_number() { return false; }
                    old = loop_reg(t, r, incoming.num());
                    r.initial[index] = old; t.reads.push(LoopRead { slot: lb + index, reg: old, original: incoming });
                }
                if r.types[src].kind != LoopType.Number || r.types[old].kind != LoopType.Number { return false; }
                let merged = loop_reg(t, r, if t.regs[condition] != 0 { t.regs[src] } else { t.regs[old] });
                t.code.push(LoopIns { op: LoopOp.Select, a: src, b: old, bound: condition, out: merged });
                r.slots[index] = merged;
            },
            Capture, CaptureRead, CaptureReadLoad, CaptureReadConst, CapturePair => {
                let _, _, cslot = op_parts(ins);
                if !frame.callee.is_object() { return false; }
                let closure .= node(h, frame.callee.id());
                if closure.kind != node_kind::Closure || cslot >= closure.count ||
                    !inline_push(t, r, slot(h, closure.start + cslot)) { return false; }
            },
            ReadCell => {
                let cell = r.types[r.stack.pop()].object;
                if !inline_push(t, r, trace_cell(h, cell)) { return false; }
            },
            GetGlobal g => { if !inline_global(t, r, job, h.constants[row.constants + g.k]) { return false; } },
            Global => { if !inline_push(t, r, h.global) { return false; } },
            Arguments, ArgumentsStore => {
                // Only the interpreter's deferred strict slot avoids
                // materialization. Reserve the checked operand height too.
                if top == 0 || !row.strict || pc != row.start || row.count < 2 ||
                    op_code(h.code, pc + 1) != opcode::SetLocal ||
                    frame.operands + h.code.heights[node(h, frame.callee.id()).function] > 128 { return false; }
                let reg = loop_reg(t, r, frame.argc, LoopType.Arguments);
                r.stack.push(reg);
            },
            GetNamed g => {
                let key = h.constants[row.constants + g.k];
                let a = r.stack.pop();
                if r.types[a].kind == LoopType.Arguments {
                    let length = find_key(h, "length");
                    if !length.is_string() || !same_text(h, key, length) { return false; }
                    t.extra += 6;
                    let reg = loop_reg(t, r, t.regs[a]); r.stack.push(reg);
                } else if r.types[a].object.is_object() && node(h, r.types[a].object.id()).kind == node_kind::Array {
                    if !inline_array_member(t, r, h, r.types[a].object, key) { return false; }
                } else if r.types[a].object.is_object() && node(h, r.types[a].object.id()).kind == node_kind::BinaryView {
                    if !inline_view_length(t, r, h, r.types[a].object, key) { return false; }
                } else if !inline_member(t, r, h, r.types[a].object, key) { return false; }
            },
            GetIndexed => { if !inline_index(t, r, job) { return false; } },
            SetIndexed => { if !inline_element_store(t, r, job) { return false; } },
            SetNamed s => { if !inline_store(t, r, job, h.constants[row.constants + s.k]) { return false; } },
            Dup, DupGetNamed, DupGetNamedLoad, DupStorePop, DupAnd, DupOr, DupPresent, DupNullish => { let a = r.stack[r.stack.len - 1]; r.stack.push(a); },
            Pop => { r.stack.pop(); },
            Binary b => { if !trace_comparison(t, r, b.op) { return false; } },
            StrictEq, StrictEqJumpUnless, StrictEqNot, StrictEqNotBranch => { if !trace_comparison(t, r, opcode::StrictEq) { return false; } },
            Unary u => { if !record_unary(t, r, u.op) { return false; } },
            // A type guard on a number or boolean cannot invoke user
            // code, and recording already requires that precise type.
            TypeOf => {
                if pc + 2 >= row.start + row.count || r.stack.len <= frame.operands { return false; }
                let value = r.types[r.stack.pop()];
                let constant = match h.code.ins[pc + 1] {
                    Const c => h.constants[row.constants + c.k], ConstTest c => h.constants[row.constants + c.k], _ => js_undefined(),
                };
                let eq = op_code(h.code, pc + 2) == opcode::StrictEq;
                if !eq || !constant.is_string() { return false; }
                let actual: const u8[:] = if value.kind == LoopType.Number { "number" }
                    else if value.kind == LoopType.Bool { "boolean" }
                    else if value.kind == LoopType.Constant && value.object.is_object() &&
                        node(h, value.object.id()).kind == node_kind::Object { "object" }
                    else { return false; };
                if !find_key(h, actual).is_string() { return false; }
                t.extra += 2 * actual.len + 1 + str_len(h, constant);
                if !inline_push(t, r, boolean(step_name(h, constant, actual))) { return false; }
                frames[top].pc += 2; t.steps += 2;
            },
            Numeric2 => { if r.types[r.stack[r.stack.len - 1]].kind != LoopType.Number || r.types[r.stack[r.stack.len - 2]].kind != LoopType.Number { return false; } },
            Not, NotBranch => {
                let a = r.stack.pop(); if r.types[a].kind != LoopType.Bool { return false; }
                let dst = loop_reg(t, r, 1.0 - t.regs[a], LoopType.Bool);
                t.code.push(LoopIns { op: LoopOp.Not, a: a, out: dst }); r.stack.push(dst);
            },
            JumpUnless j => {
                let a = r.stack.pop();
                var yes = t.regs[a] != 0;
                if r.types[a].kind == LoopType.Bool {
                    if assignment_branch(h, pc + 1, j.to) {
                        merge_end = j.to; condition = a;
                        continue;
                    }
                    if t.output < 0 && append_branch(h, pc + 1, j.to) {
                        t.append_if = a; predicated_call = j.to - 2;
                        continue;
                    }
                    t.code.push(LoopIns { op: if yes { LoopOp.GuardTrue } else { LoopOp.GuardFalse }, a: a });
                } else if r.types[a].kind == LoopType.Constant {
                    yes = truthy(h, r.types[a].object);
                } else { return false; }
                if !yes { if j.to <= pc { return false; } frames[top].pc = j.to; }
            },
            Jump j => {
                if top == 0 && j.to == header_pc {
                    if r.stack.len != 0 { return false; }
                    return finish_loop(t, r, f, lb);
                }
                if j.to <= pc { return false; }
                frames[top].pc = j.to;
            },
            Call c => { if !inline_enter(t, r, h, frames, c.argc, false) { return false; } },
            CallMethod c => {
                let unused = pc + 1 < row.start + row.count && (match h.code.ins[pc + 1] { Pop => true, _ => false });
                if c.argc == 1 && unused && inline_append(t, r, job) {
                    frames[top].pc += 1; t.steps += 1;
                } else if pc == predicated_call || !inline_enter(t, r, h, frames, c.argc, true) { return false; }
            },
            CallIterNext => {
                if pc == predicated_call || !inline_enter(t, r, h, frames, 0, true) { return false; }
            },
            Return => {
                if top == 0 || r.stack.len != frame.operands + 1 || r.types[r.stack[r.stack.len - 1]].kind == LoopType.Arguments { return false; }
                r.slots.resize(frame.base); frames.pop();
            },
            _ => { return false; },
        }
    }
    return false;
}

// Freeze values independent of the backedge, such as an inlined call's
// arity checks. Each register has one definition. Only loop-carried inputs
// can change between successful iterations of this uninterrupted trace.
fn fold_invariants(t: NumericTrace&) {
    var dynamic: bool[128] = [false; 128];
    for read in t.cycles { dynamic[read.reg] = true; }
    var writes: i64 = 0;
    for i in t.members.len {
        let field = t.members[i];
        if field.reg != field.initial {
            dynamic[field.initial] = true; t.members[writes] = field; writes += 1;
        }
    }
    t.members.resize(writes);
    var kept: i64 = 0;
    for i in t.code.len {
        let op = t.code[i];
        let test = op.op == LoopOp.GuardTrue || op.op == LoopOp.GuardFalse;
        let variable = dynamic[op.a] || op.op == LoopOp.Select && dynamic[op.bound] || !test && op.op != LoopOp.Not && op.op != LoopOp.Element && op.op != LoopOp.ViewRead && dynamic[op.b];
        if !test { dynamic[op.out] = variable; }
        if variable { t.code[kept] = op; kept += 1; }
    }
    t.code.resize(kept);
}

// Only bookkeeping can intervene between slices here. Discard the plan
// before a single ordinary instruction executes. Thus a property read's
// value or a closure's environment can never survive an observable write.
fn resume_inline(job: Job&, cache: LoopCache&, allowance: i64) -> i64 {
    let t .= cache.scratch[0].trace;
    if t.calls && !allow_call_loop(job) { invalidate_loops(cache); return 0; }
    if allowance < t.steps { return -1; }
    let n, cost = run_numeric_loop(t, job, min(allowance, job.heap.limits.steps - job.steps), job.heap.limits.work - job.heap.work);
    finish_inline(job, cache, allowance, n, cost);
    return n;
}

fn finish_inline(job: Job&, cache: LoopCache&, allowance: i64, n: i64, cost: i64) {
    let t .= cache.scratch[0].trace;
    t.committed += n;
    if n == 0 || allowance - n >= t.steps {
        cache.inline_ready = false;
        // Avoid immediately rebuilding a plan that exits after one
        // iteration on a path with alternating conditions.
        // Count across slices. A productive loop may reach its next
        // guard one iteration after a scheduler boundary.
        cache.visited = t.committed <= t.steps;
        cache.active = false;
    }
    job.steps += n; job.heap.work += n + cost;
}

// When the function value is the actual builtin and no argument requires
// conversion, these calls cannot run JavaScript or schedule a native frame.
// A replaced method, a proxy or a coercible argument takes normal dispatch.
fn scalar_call(heap: const Heap&, method: u32, args: const Value[:]) -> Value {
    if method >= BUILTINS.len || args.len == 0 { return js_hole(); }
    let v = args[0]; let b = BUILTINS[method].which;
    if v.is_object() {
        let kind = node(heap, v.id()).kind;
        if kind == node_kind::Object || kind == node_kind::Array {
            if b == Builtin.ArrayIsArray { return boolean(kind == node_kind::Array); }
            if b == Builtin.ObjectGetPrototypeOf { return prototype(heap, v.id()); }
        }
        return js_hole();
    }
    if !v.is_number() { return js_hole(); }
    let x = v.num();
    return match b {
        IsNaN, NumberIsNaN => boolean(x != x),
        IsFinite, NumberIsFinite => boolean(x - x == 0),
        NumberIsInteger => boolean(x - x == 0 && trunc(x) == x),
        NumberIsSafeInteger => boolean(safe_integer(x)),
        MathFloor, MathCeil, MathTrunc, MathRound, MathSqrt, MathAbs, MathSign => number(math_unary(b, x)),
        MathMin, MathMax => {
            if args.len != 2 || !args[1].is_number() { return js_hole(); }
            let y = args[1].num();
            // The variadic path handles NaNs and the ordering of signed zeros.
            if x != x || y != y || x == 0 && y == 0 { return js_hole(); }
            number(if b == Builtin.MathMin { min(x, y) } else { max(x, y) })
        },
        _ => js_hole(),
    };
}
