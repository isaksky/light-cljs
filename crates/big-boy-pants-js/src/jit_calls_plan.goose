import std;
import .source_vm;
import .compiler_intrinsics;
import .numeric_calls;
import .export_schema;
import .realm;

namespace calls;

// Compile a path through ordinary JS calls. Each row is defined once. Its
// sample is used only while recording. Generated code receives fresh
// arguments, closures and table bases on every invocation. No sample row
// number in a collectible table may be embedded in the code.
enum Type { Any, Literal, Number, Boolean, Constant }
struct Row { value: source::Value, kind: Type = Type.Any }
enum Action {
    Literal, Constant, CheckNumber, CheckWord, CheckObject, CheckReference, CheckClosure, FunctionParent, FunctionMember, CheckCall,
    Capture, Cell, Field, Dictionary, Parent, PackedParent, DefaultParent, Absent, Element, Indexed, Length, Identical, Nullish, Invert, Arithmetic, Compare, IsNumber, IsKind, CheckKind,
}
struct Step {
    action: Action, out: i64 = -1, left: i64 = -1, right: i64 = -1,
    index:  i64              = 0, word: u64 = 0,
}
let max_rows = 128;
let max_steps = 192;
let max_args = 6;
let max_frames = 6;
// For a primitive predicate, one input can vary freely. Its live
// spelling determines both the intern probe and comparison work.
struct TypeWork { input: u8 = 0, count: u8 = 0 }
struct Plan {
    types:  TypeWork   = TypeWork {}, variable_work: i64 = 0,
    rows:   Row[..128] = [], code: Step[..192] = [],
    result: i64        = -1, cost: i64 = 0, work: i64 = 0, calls: i64 = 0, reads: i64 = 0, dense: bool = false, required_strings: i64 = 0,
}
struct Activation {
    callee: i64, receiver: i64, row: source::Function,
    pc:     i64, base: i64, operands: i64, count: i64, arguments: i64 = -1,
}
struct State {
    frames:  Activation[..6] = [],
    slots:   i64[..128]      = [], stack: i64[..128] = [],
    missing: i64             = -1,
}
fn input(plan: Plan&, value: source::Value) -> i64 {
    let n = plan.rows.len; plan.rows.push(Row { value: value }); return n;
}
fn emit(plan: Plan&, value: source::Value, kind: Type, action: Action, left: i64 = -1, right: i64 = -1, index: i64 = 0, word: u64 = 0) -> i64 {
    let n = plan.rows.len;
    plan.rows.push(Row { value: value, kind: kind });
    plan.code.push(Step { action: action, out: n, left: left, right: right, index: index, word: word });
    return n;
}
fn literal(plan: Plan&, value: source::Value) -> i64 {
    assert(value.is_number() || value.is_undefined() || value.is_null() || value.is_bool());
    return emit(plan, value, Type.Literal, Action.Literal, -1, -1, 0, value.word);
}
fn numeric(plan: Plan&, i: i64) -> bool {
    if !plan.rows[i].value.is_number() { return false; }
    if plan.rows[i].kind == Type.Any {
        plan.code.push(Step { action: Action.CheckNumber, left: i });
        plan.rows[i].kind = Type.Number;
    }
    return true;
}
// A branch is guarded before its chosen successor. If the path changes,
// the original Call instruction is still completely intact.
fn guard_truth(plan: Plan&, i: i64) -> bool {
    let r = plan.rows[i];
    if r.kind == Type.Literal || r.kind == Type.Constant { return true; }
    if r.value.is_bool() || r.value.is_null() || r.value.is_undefined() {
        plan.code.push(Step { action: Action.CheckWord, left: i, word: r.value.word }); return true;
    }
    if r.value.is_object() { plan.code.push(Step { action: Action.CheckObject, left: i }); return true; }
    return false;
}
inline fn closure(h: const source::Heap&, v: source::Value, nested: bool = false) -> i64 {
    if !v.is_object() || v.id() >= h.nodes.len { return -1; }
    let n .= source::node(h, v.id());
    if n.kind != node_kind::Closure { return -1; }
    if v.id() < h.intrinsics.len {
        // These predicates have ordinary bytecode definitions. A nested
        // call may follow that definition with an identity guard. Never
        // follow a service stub whose implementation is a host operation.
        // With finite meters the interpreter's intrinsic may complete in
        // the Call itself, without entering its bytecode body.
        match h.intrinsics[v.id()] {
            None => {},
            KeywordOf, SymbolOf, MapOf, HoldsVector, VectorStore, IsCell, CellOf, IsLazy, LazyOf, IsView, ViewOf => {
                if !nested || h.limits.work != 0x7fffffffffffffff || h.limits.steps != 0x7fffffffffffffff { return -1; }
            },
            _ => { return -1; },
        }
    }
    return n.function;
}
fn push_frame(plan: Plan&, s: State&, h: const source::Heap&, callee: i64, receiver: i64, args: const i64[:], depth: i64) -> bool {
    let fid = closure(h, plan.rows[callee].value, s.frames.len > 0);
    if fid < 0 || fid >= h.code.functions.len || fid < h.code.cold.len && h.code.cold[fid] != 0 || s.frames.len >= max_frames { return false; }
    let row = h.code.functions[fid];
    if row.asynchronous || row.generator || row.kind >= constructor::BaseClass || row.eval || row.locals + s.slots.len > max_rows { return false; }
    // A checked frame materializes arguments even on a shallow path.
    // The native stack reservation covers max_rows virtual operands.
    if depth + h.code.heights[fid] > max_rows && row.count > 0 && source::op_code(h.code, row.start) == opcode::NewArguments { return false; }
    if s.frames.len > 0 {
        // The same bytecode can belong to many closures. Check the
        // function ID and the identity of any service binding.
        let id = plan.rows[callee].value.id();
        let fixed = if id < h.intrinsics.len { id as i64 } else { -1 };
        plan.code.push(Step { action: Action.CheckClosure, left: callee, right: fixed, index: fid, word: h.intrinsics.len as u64 });
    }
    s.frames.push(Activation { callee: callee, receiver: receiver, row: row, pc: row.start, base: s.slots.len, operands: depth, count: args.len });
    for i in row.locals { s.slots.push(if i < row.params && i < args.len { args[i] } else { s.missing }); }
    plan.calls += 1; plan.work += row.locals + args.len;
    return true;
}
// JS generated for ClojureScript invokes ordinary functions through
// .call. A closure's own fields can shadow the builtin, and its prototype
// and the property on that prototype can each be replaced.
fn call_member(plan: Plan&, h: const source::Heap&, a: i64, key: source::Value) -> i64 {
    let id = plan.rows[a].value.id(); let n .= source::node(h, id);
    if n.extended() || n.initialized() || !n.implicit_parent() || source::prototype(h, id) != source::object(source::function_prototype_row()) { return -1; }
    var shape = n.shape_id();
    while shape != 0 {
        let prop .= source::shape_row(h, shape);
        if prop.key == key { return -1; }
        shape = prop.parent;
    }
    let fn_proto = source::object(source::function_prototype_row());
    let parent .= source::node(h, fn_proto.id());
    if parent.initialized() || parent.kind != node_kind::Builtin { return -1; }
    shape = parent.shape_id();
    while shape != 0 {
        let prop .= source::shape_row(h, shape);
        if prop.key == key {
            let pos = prop.count - 1;
            let v = source::shaped_value(h, parent, pos);
            if v.is_accessor() || v.is_hole() { return -1; }
            // read_field tests lazy closures for the virtual property
            // 'name'. Its four-byte length matches 'call'. The guarded
            // shape determines key_count on a non-dictionary closure.
            if source::lazy_function(h, id) { plan.work += 4; }
            let p = emit(plan, fn_proto, Type.Any, Action.FunctionParent, a, n.function, n.shape_id());
            plan.reads += 1;
            return emit(plan, v, Type.Any, Action.FunctionMember, p, pos, parent.shape_id());
        }
        shape = prop.parent;
    }
    return -1;
}

// Stop recording before a charged numeric read. The fragment builder
// can still compile the prefix. Recheck these facts in machine code
// because arrays and prototype links can change after recording.
fn element(h: const source::Heap&, array: source::Value, index: i64) -> source::Value {
    let n .= source::node(h, array.id());
    if n.extended() || n.non_extensible() || n.function != 0 || !n.implicit_parent() { return source::js_hole(); }
    return source::dense_slot(h, array, index);
}

// Read through at most two prototype links. A negative lookup requires
// reaching null through verified shapes. Never infer absence from a
// dictionary length, and never depend on yesterday's property value.
fn field(plan: Plan&, h: const source::Heap&, source_row: i64, name: source::Value, constant: i64) -> i64 {
    var a = source_row;
    let receiver = plan.rows[a].value;
    if !receiver.is_object() || receiver.id() >= h.nodes.len { return -1; }
    if source::node(h, receiver.id()).kind == node_kind::Array {
        if narrow(h, name) == "length" {
            plan.reads += 1; plan.work += 6; // key_is(length)
            return emit(plan, source::number(source::node(h, receiver.id()).length), Type.Number, Action.Length, a);
        }
        let offset = source::number_index(name);
        if offset < 0 || offset >= 4096 { return -1; }
        let v = element(h, receiver, offset);
        if v.is_accessor() || v.is_hole() { return -1; }
        plan.dense = true;
        plan.reads += 1; return emit(plan, v, Type.Any, Action.Element, a, -1, offset);
    }
    // Without the application lookup caches, a cold shape or
    // dictionary walk can charge a variable number of entries.
    if h.shape_sites_cache.len != source::shape_sites || h.dictionary_sites.len != source::shape_sites { return -1; }
    let key = source::trace_key(h, name);
    if !key.is_string() { return -1; }
    if source::node(h, receiver.id()).kind == node_kind::Closure && narrow(h, key) == "call" {
        return call_member(plan, h, source_row, key);
    }
    for _ in 3 {
        let object = plan.rows[a].value;
        if !object.is_object() || object.id() >= h.nodes.len { return -1; }
        let n .= source::node(h, object.id());
        if n.kind != node_kind::Object || n.run_count() != 0 { return -1; }
        if n.initialized() {
            // Only a positive lookup can use a dictionary position. Load
            // the key from the live constant table after every collection.
            if constant < 0 || h.constants[constant] != key { return -1; }
            // A live run can grow past the encodable positions after recording.
            var pos = min(n.key_count() as i64, 4096);
            while pos > 0 {
                pos -= 1;
                let entry = source::dict_at(h, object.id(), pos);
                if entry.key != key { continue; }
                if entry.value.is_hole() || entry.value.is_accessor() { return -1; }
                plan.reads += 1;
                return emit(plan, entry.value, Type.Any, Action.Dictionary, a, constant, pos);
            }
            return -1;
        }
        var shape = n.shape_id();
        for _ in 128 {
            if shape == 0 { break; }
            let entry .= source::shape_row(h, shape);
            if entry.key == key {
                let pos = entry.count - 1;
                let v = source::shaped_value(h, n, pos);
                if v.is_hole() || v.is_accessor() { return -1; }
                plan.reads += 1;
                return emit(plan, v, Type.Any, Action.Field, a, pos, n.shape_id());
            }
            shape = entry.parent;
        }
        // A packed pair carries its parent inline. An extension index
        // requires a table that native calls cannot access.
        if shape != 0 || n.indirect_parent() && !n.packed_pair() { return -1; }
        if n.proto(h.extras).is_null() {
            plan.reads += 1;
            return emit(plan, source::js_undefined(), Type.Literal, Action.Absent, a, -1, n.shape_id());
        }
        let parent = source::prototype(h, object.id());
        if !parent.is_object() { return -1; }
        let action = if n.implicit_parent() { Action.DefaultParent } else if n.packed_pair() { Action.PackedParent } else { Action.Parent };
        a = emit(plan, parent, Type.Any, action, a, -1, n.shape_id());
    }
    return -1;
}

// Guard object identity when it suffices. Keyword and string comparisons
// may need to inspect contents, even when the references differ.
fn binary_step(plan: Plan&, h: const source::Heap&, code: u8, x: i64, y: i64) -> i64 {
    let a = plan.rows[x]; let b = plan.rows[y];
    if code == opcode::StrictEq || code == opcode::LooseEq {
        let i = if a.kind == Type.Literal { x } else { y };
        let j = if i == x { y } else { x };
        let marker = plan.rows[i]; let v = plan.rows[j].value;
        if marker.kind == Type.Literal {
            if code == opcode::LooseEq && (marker.value.is_undefined() || marker.value.is_null()) {
                return emit(plan, source::boolean(v.is_undefined() || v.is_null()), Type.Boolean, Action.Nullish, j);
            }
            if code == opcode::StrictEq && (marker.value.is_bool() || marker.value.is_null() || marker.value.is_undefined()) {
                return emit(plan, source::boolean(marker.value == v), Type.Boolean, Action.Identical, x, y);
            }
        }
        // A non-keyword object is strictly equal only to its own
        // reference. On replay the unguarded operand may have become a
        // keyword. The original identity guard still suffices on either side.
        if code == opcode::StrictEq && (a.value.is_object() || b.value.is_object()) {
            for obj in [x, y] {
                let v = plan.rows[obj].value;
                if !v.is_object() { continue; }
                if v.id() >= h.nodes.len { return -1; }
                let kind = source::node(h, v.id()).kind;
                if kind == node_kind::Keyword { continue; }
                plan.code.push(Step { action: Action.CheckReference, left: obj, index: kind });
                return emit(plan, source::boolean(a.value == b.value), Type.Boolean, Action.Identical, x, y);
            }
            return -1;
        }
        if a.kind == Type.Boolean && b.kind == Type.Boolean {
            return emit(plan, source::boolean(a.value == b.value), Type.Boolean, Action.Identical, x, y);
        }
    }
    if !numeric(plan, x) || !numeric(plan, y) { return -1; }
    let l = a.value.num(); let r = b.value.num();
    if code == opcode::Add || code == opcode::Plus || code == opcode::Sub || code == opcode::Mul || code == opcode::Div {
        let n = match code { opcode::Add, opcode::Plus => l + r, opcode::Sub => l - r, opcode::Mul => l * r, _ => l / r };
        return emit(plan, source::number(n), Type.Number, Action.Arithmetic, x, y, code);
    }
    let hit = match code {
        opcode::StrictEq, opcode::LooseEq => l == r,
        opcode::CompareLt, opcode::Lt => l < r, opcode::CompareLe, opcode::Le => l <= r,
        opcode::CompareGt, opcode::Gt => l > r, opcode::CompareGe, opcode::Ge => l >= r,
        _ => { return -1; },
    };
    return emit(plan, source::boolean(hit), Type.Boolean, Action.Compare, x, y, code);
}
fn narrow(h: const source::Heap&, v: source::Value) -> const u8[:] {
    if v.is_string() {
        let text = source::header(h, v.sid());
        if !text.wide { return source::narrow_run(h, text); }
    }
    return "";
}
// key_named charges the actual spelling plus one. Strict equality
// charges both strings even when their interned rows are identical.
// A primitive test can still compare the live tag even when its
// spelling (and therefore its charge) varies across calls.
fn primitive_test(plan: Plan&, h: const source::Heap&, x: i64, name: source::Value) -> i64 {
    let key = narrow(h, name);
    let v = plan.rows[x].value;
    if key == "number" { return emit(plan, source::boolean(v.is_number()), Type.Boolean, Action.IsNumber, x); }
    var kind: i64 = -1;
    if key == "string" { kind = high_word::String; }
    else if key == "boolean" { kind = high_word::Bool; }
    else if key == "undefined" { kind = high_word::Undefined; }
    else if key == "symbol" { kind = high_word::Symbol; }
    else if key == "bigint" { kind = high_word::BigInt; }
    else { return -1; }
    return emit(plan, source::boolean((v.word >> 32) == (kind as u64)), Type.Boolean, Action.IsKind, x, -1, kind);
}

fn spelling_work(h: const source::Heap&, v: source::Value) -> i64 {
    if v.is_hole() || v.is_accessor() || v.is_object() && (v.id() >= h.nodes.len || source::node(h, v.id()).kind == node_kind::Proxy) { return -1; }
    return 2 * source::type_spelling(h, v).len;
}
fn type_test(plan: Plan&, h: const source::Heap&, x: i64, name: source::Value, inputs: i64) -> i64 {
    if !name.is_string() { return -1; }
    let v = plan.rows[x].value;
    // Only entry inputs are available for preflight. Computed values
    // and tests of another input use the guarded, fixed charge below.
    if x >= 2 && x < inputs && (plan.types.count == 0 || plan.types.input == x) {
        let extra = spelling_work(h, v);
        if extra < 0 { return -1; }
        let result = primitive_test(plan, h, x, name);
        if result >= 0 {
            if plan.types.count == 0 {
                for spelling in source::TYPE_NAMES {
                    let k = source::find_key(h, spelling.text);
                    if !k.is_string() { return -1; }
                    plan.required_strings = max(plan.required_strings, (k.sid() as i64) + 1);
                }
                plan.types.input = x as u8;
            }
            plan.types.count += 1; plan.variable_work += extra;
            plan.work += extra + 1 + source::str_len(h, name);
            return result;
        }
    }
    if v.is_number() { if !numeric(plan, x) { return -1; } }
    else if v.is_object() {
        let kind = source::node(h, v.id()).kind;
        if kind == node_kind::Proxy { return -1; }
        plan.code.push(Step { action: Action.CheckReference, left: x, index: kind });
    } else {
        if v.is_hole() || v.is_accessor() { return -1; }
        plan.code.push(Step { action: Action.CheckKind, left: x, index: (v.word >> 32) as i64 });
    }
    let actual = source::type_spelling(h, v);
    // The intern table is weak above the realm floor. A later
    // collection must not turn a charged hit into an allocation.
    let key = source::find_key(h, actual);
    if !key.is_string() { return -1; }
    plan.required_strings = max(plan.required_strings, (key.sid() as i64) + 1);
    plan.work += 2 * actual.len + 1 + source::str_len(h, name);
    return literal(plan, source::boolean(actual == narrow(h, name)));
}
// No interpreter state changes while recording. Validated operand depths
// also bound all pops, even across an inlined invocation.
fn record(plan: Plan&, h: const source::Heap&, target: source::Value, receiver: source::Value, args: const source::Value[:]) -> bool {
    if args.len > max_args { return false; }
    var s = State {};
    let callee = input(plan, target); let this_value = input(plan, receiver);
    var initial: i64[..6] = [];
    for v in args { initial.push(input(plan, v)); }
    s.missing = literal(plan, source::js_undefined());
    if !push_frame(plan, s, h, callee, this_value, initial, 0) { return false; }
    return trace(plan, h, s, Trace.Whole);
}

enum Trace { Whole, Inline }

// Return control to the interpreter *before* this instruction. Never
// publish a partially recorded callee, or resume in the middle of one.
fn stop_before(plan: Plan&, s: State&, root: bool) -> bool {
    if !root { return false; }
    s.frames[0].pc -= 1; plan.cost -= 1;
    return true;
}

// Whole requires a complete return. Inline can cross a nested call.
// A continuation can cross one backedge into an earlier prefix.
// Stop before re-entering its origin. A matching exit PC alone cannot
// distinguish a full trip from a zero-instruction verification.
fn trace(plan: Plan&, h: const source::Heap&, s: State&, mode: Trace, exit_pc: i64 = -1, exit_steps: i64 = -1) -> bool {
    let origin = s.frames[0].pc;
    var crossed = false;
    while plan.cost < max_steps && plan.rows.len + 3 < max_rows && plan.code.len + 4 < max_steps && s.stack.len < max_rows {
        let top = s.frames.len - 1;
        let frame = s.frames[top]; let f = frame.row; let pc = frame.pc;
        if pc < f.start || pc >= f.start + f.count { return false; }
        let op_code, direct_eval, a = source::op_parts(h.code.ins[pc]);
        if source::op_depth(h.code, pc) != s.stack.len - frame.operands { return false; }
        let root = mode != Trace.Whole && top == 0;
        // During verification the original exit may now be inlineable.
        if root && (pc == exit_pc && (exit_steps < 0 || plan.cost == exit_steps) || crossed && pc >= origin) { return true; }
        s.frames[top].pc += 1; plan.cost += 1;
        match op_code {
            opcode::Const => {
                let at = f.constants + a;
                let v = h.constants[at];
                if v.is_undefined() || v.is_null() || v.is_bool() || v.is_number() { s.stack.push(literal(plan, v)); }
                else if v.is_string() || v.is_symbol() || v.is_bigint() { s.stack.push(emit(plan, v, Type.Constant, Action.Constant, -1, -1, at)); }
                else { return false; }
            },
            opcode::Undefined => { s.stack.push(s.missing); },
            opcode::GetGlobal, opcode::GetGlobalOrUndefined => {
                // The application realm installs these three global data
                // properties as non-writable and non-configurable. A global
                // lexical declaration over any of them is rejected.
                if h.shape_sites_cache.len != source::shape_sites || h.dictionary_sites.len != source::shape_sites ||
                    h.global != source::object(source::global_row()) { return false; }
                let name = narrow(h, h.constants[f.constants + a]);
                if name == "undefined" { s.stack.push(s.missing); }
                else if name == "NaN" { s.stack.push(literal(plan, source::number(0.0 / 0.0))); }
                else if name == "Infinity" { s.stack.push(literal(plan, source::number(1.0 / 0.0))); }
                else { return stop_before(plan, s, root); }
            },
            opcode::CurrentFunction => { s.stack.push(frame.callee); },
            opcode::GetRawThis => { s.stack.push(frame.receiver); },
            opcode::NewArguments => {
                if !f.strict || pc != f.start || pc + 1 >= f.start + f.count { return false; }
                let next_code, _, next_arg = source::op_parts(h.code.ins[pc + 1]);
                if next_code != opcode::SetLocal { return false; }
                s.frames[top].arguments = next_arg;
                if root {
                    // Match the interpreter's deferred strict arguments
                    // slot. Reads and reassignment remain unsupported.
                    s.slots[next_arg] = emit(plan, source::js_hole(), Type.Literal, Action.Literal, -1, -1, 0, source::js_hole().word);
                }
                s.frames[top].pc += 1; plan.cost += 1;
            },
            opcode::GetLocal => {
                if root && (frame.arguments == a || plan.rows[s.slots[a]].value.is_hole()) { return false; }
                if frame.arguments == a {
                    if pc + 1 >= f.start + f.count { return false; }
                    let next_code, _, next_arg = source::op_parts(h.code.ins[pc + 1]);
                    if next_code != opcode::GetField || narrow(h, h.constants[f.constants + next_arg]) != "length" { return false; }
                    plan.work += 6; // read_arguments tests length
                    s.stack.push(literal(plan, source::number(frame.count)));
                    s.frames[top].pc += 1; plan.cost += 1;
                } else { s.stack.push(s.slots[frame.base + a]); }
            },
            opcode::SetLocal => {
                if frame.arguments == a { return false; }
                s.slots[frame.base + a] = s.stack.pop();
            },
            opcode::Typeof => {
                if pc + 2 >= f.start + f.count { return false; }
                let next_code, _, next_arg = source::op_parts(h.code.ins[pc + 1]);
                if next_code != opcode::Const || source::op_code(h.code, pc + 2) != opcode::StrictEq { return false; }
                let n = type_test(plan, h, s.stack.pop(), h.constants[f.constants + next_arg], s.missing);
                if n < 0 { return false; }
                s.stack.push(n); s.frames[top].pc += 2; plan.cost += 2;
            },
            opcode::Pop => { s.stack.pop(); },
            opcode::Dup => { let last = s.stack[s.stack.len - 1]; s.stack.push(last); },
            opcode::GetCapture => {
                let n .= source::node(h, plan.rows[frame.callee].value.id());
                if a >= n.count { return false; }
                let v = source::slot(h, n.start + a);
                if v.is_hole() || v.is_accessor() { return false; }
                s.stack.push(emit(plan, v, Type.Any, Action.Capture, frame.callee, -1, a));
            },
            opcode::CellGet => {
                let x = s.stack.pop(); let binding = plan.rows[x].value;
                if !binding.is_object() || binding.id() >= h.nodes.len { return false; }
                let cell .= source::node(h, binding.id());
                if cell.kind != node_kind::Binding || !cell.initialized() || cell.value.is_hole() || cell.value.is_accessor() { return false; }
                s.stack.push(emit(plan, cell.value, Type.Any, Action.Cell, x));
            },
            opcode::GetField, opcode::GetElem => {
                var name = source::js_undefined();
                var index: i64 = -1;
                if op_code == opcode::GetField { name = h.constants[f.constants + a]; }
                else {
                    let slot = s.stack.pop(); let key = plan.rows[slot];
                    if key.value.is_number() {
                        if root && key.kind != Type.Literal { index = slot; }
                        else if key.kind != Type.Literal { plan.code.push(Step { action: Action.CheckWord, left: slot, word: key.value.word }); }
                    } else if key.kind != Type.Constant || !key.value.is_string() { return false; }
                    name = key.value;
                }
                let object = s.stack.pop();
                if index >= 0 {
                    let v = plan.rows[object].value;
                    let offset = source::number_index(name);
                    if !v.is_object() || v.id() >= h.nodes.len || offset < 0 || offset > 2147483647 { return false; }
                    let value = element(h, v, offset);
                    if value.is_hole() || value.is_accessor() { return false; }
                    plan.reads += 1;
                    plan.dense = true;
                    s.stack.push(emit(plan, value, Type.Any, Action.Indexed, object, index));
                    continue;
                }
                // Only fragments receive the live property table. A computed
                // key has no guaranteed name constant at this instruction.
                let constant = if mode != Trace.Whole && op_code == opcode::GetField { f.constants + a } else { -1 };
                let id = field(plan, h, object, name, constant);
                if id < 0 { return false; }
                s.stack.push(id);
            },
            opcode::Inc, opcode::Dec => {
                if !root { return false; }
                let x = s.stack.pop();
                let one = literal(plan, source::number(1));
                let z = binary_step(plan, h, if op_code == opcode::Inc { opcode::Add } else { opcode::Sub }, x, one);
                if z < 0 { return false; }
                s.stack.push(z);
            },
            opcode::ToNumberPair => {
                if !numeric(plan, s.stack[s.stack.len - 1]) || !numeric(plan, s.stack[s.stack.len - 2]) { return false; }
            },
            opcode::ToNumber, opcode::ToNumeric => { if !numeric(plan, s.stack[s.stack.len - 1]) { return false; } },
            opcode::Plus, opcode::Add, opcode::Sub, opcode::Mul, opcode::Div,
            opcode::StrictEq, opcode::LooseEq, opcode::Lt, opcode::Le, opcode::Gt, opcode::Ge,
            opcode::CompareLt, opcode::CompareLe, opcode::CompareGt, opcode::CompareGe => {
                let y = s.stack.pop(); let x = s.stack.pop();
                let z = binary_step(plan, h, op_code, x, y);
                if z < 0 { return false; }
                s.stack.push(z);
            },
            opcode::Not => {
                let i = s.stack.pop(); let v = source::boolean(!source::truthy(h, plan.rows[i].value));
                if plan.rows[i].kind == Type.Boolean { s.stack.push(emit(plan, v, Type.Boolean, Action.Invert, i)); }
                else {
                    if !guard_truth(plan, i) { return false; }
                    s.stack.push(literal(plan, v));
                }
            },
            opcode::JumpIfFalse => {
                let i = s.stack.pop();
                if !guard_truth(plan, i) { return false; }
                if !source::truthy(h, plan.rows[i].value) {
                    if a <= pc { return false; }
                    s.frames[top].pc = a;
                }
            },
            opcode::Jump => {
                if a <= pc {
                    if !root || crossed || a >= origin { return stop_before(plan, s, root); }
                    crossed = true;
                }
                s.frames[top].pc = a;
            },
            opcode::Call, opcode::CallMethod => {
                if direct_eval || a > max_args { return stop_before(plan, s, root); }
                let first = s.stack.len - a; let method = op_code == opcode::CallMethod;
                let base = first - (if method { 2 } else { 1 });
                if base < frame.operands { return false; }
                let target_row = s.stack[first - 1];
                let this_row = if method { s.stack[base] } else { s.missing };
                let target_value = plan.rows[target_row].value;
                if method && target_value.is_object() && target_value.id() < h.nodes.len && source::node(h, target_value.id()).kind == node_kind::Builtin &&
                    source::builtin_of(h, target_value.id()) == source::Builtin.FunctionPrototypeCall {
                    let recv = if a == 0 { s.missing } else { s.stack[first] };
                    if !push_frame(plan, s, h, this_row, recv, s.stack[(if a == 0 { first } else { first + 1 })..], base) { return stop_before(plan, s, root); }
                    plan.code.push(Step { action: Action.CheckCall, left: target_row });
                } else if !push_frame(plan, s, h, target_row, this_row, s.stack[first..], base) { return stop_before(plan, s, root); }
                s.stack.resize(base);
            },
            opcode::Return => {
                if root { return stop_before(plan, s, root); }
                if s.stack.len != frame.operands + 1 { return false; }
                if top == 0 { plan.result = s.stack.pop(); return true; }
                s.slots.resize(frame.base); s.frames.pop();
            },
            _ => { return stop_before(plan, s, root); },
        }
    }
    // Reaching a resource bound never implies a valid continuation.
    return false;
}
