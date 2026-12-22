import std;
import .source_vm;
import .compiler_fields;
import .realm;
import .compiler_intrinsics;
import .compiler_dispatch;
import .compiler_values;

namespace source;

// Keep the public reducer's IReduce dispatch and the original JavaScript
// walks. The private operation beneath the dispatcher can jump to its
// selected walk once all of the intermediate probes are known to be pure.
struct WalkKeys {
    entry:    Value[2] = [js_hole(); 2], vector: Value[2] = [js_hole(); 2], fixed: Value[2] = [js_hole(); 2], fn_call: Value = js_hole(),
    sequence: Value    = js_hole(), walk: Value = js_hole(), integer: Value = js_hole(), reduced: Value = js_hole(), slots: Value = js_hole(),
}
fn install_walk(h: Heap&, table: Value) -> WalkKeys {
    bind_intrinsic(h, table, "nth", Intrinsic.Nth);
    bind_intrinsic(h, table, "call1", Intrinsic.CallOne);
    bind_intrinsic(h, table, "call2", Intrinsic.CallTwo);
    bind_intrinsic(h, table, "fixedFn1", Intrinsic.FixedOne);
    bind_intrinsic(h, table, "fixedFn2", Intrinsic.FixedTwo);
    bind_intrinsic(h, table, "isReduced", Intrinsic.IsReduced);
    bind_intrinsic(h, table, "bbpReducePath", Intrinsic.ReducePath);
    return WalkKeys {
        entry:    [binding(h, table, "entryNthSlot"), binding(h, table, "entryNth3")],
        vector:   [binding(h, table, "vectorNth2"), binding(h, table, "vectorNth3")],
        fixed:    [key_named(h, "cljs$core$IFn$_invoke$arity$1"), key_named(h, "cljs$core$IFn$_invoke$arity$2")],
        fn_call:  binding(h, table, "fnCall"),
        sequence: binding(h, table, "seqReduce"), walk: binding(h, table, "reduceWalk"),
        integer:  key_named(h, "integer$LKEY"), reduced: key_named(h, "val$LKEY"), slots: key_named(h, "slots$LKEY"),
    };
}

// nth2 and nth3 both consult slotWrites on their way to nthPath in a
// compiler session. Only forward through the live IIndexed slot. A
// changed method, nonstandard spread or missing dense entry runs in JS.
fn indexed_item(job: Job&, args: const Value[:]) -> Value {
    if args.len < 2 || args.len > 3 || !args[0].is_object() || !args[1].is_number() { return js_hole(); }
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.walk;
    let v = args[0]; let index = args[1]; let slot = args.len - 2;
    if field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(false) ||
        runtime_value(h, Intrinsic.SlotWrites, v) != boolean(true) ||
        field_value(h, k.sequences.hooks, h.intrinsic_keys.fields.program) != k.sequences.extended ||
        !plain_spread(h, false) { return js_hole(); }
    let method = known_method(job, Intrinsic.Extended, [v, k.dispatch.nth, number(args.len)]);
    if !method.is_object() || !ordinary_call(h, method) { return js_hole(); }
    if method == d.vector[slot] { return indexed_vector(h, v, index); }
    if method == d.entry[slot] && (index.num() == 0 || index.num() == 1) {
        return dense_slot(h, data_slot(h, v, k.descriptors.tail), index.num() as i64);
    }
    return js_hole();
}

fn reduced_test(h: Heap&, v: Value) -> Value {
    if !v.is_object() { return boolean(false); }
    let kind = node(h, v.id()).kind;
    if kind == node_kind::Closure || kind == node_kind::Builtin { return boolean(false); }
    let tag = data_slot(h, v, h.intrinsic_keys.kind);
    if tag.is_hole() { return js_hole(); }
    if tag != number(runtime_class::Reduced) { return boolean(false); }
    let field = data_slot(h, v, h.intrinsic_keys.walk.reduced);
    return if field.is_hole() || field.is_undefined() { js_hole() } else { boolean(true) };
}

// fixedFn2 is read once by seqReduceFrom and once per item by reduceWalk.
// Respect both timings, including a method replaced inside a callback.
fn fixed_callback(h: Heap&, f: Value, slot: i64) -> Value {
    if !f.is_object() || node(h, f.id()).kind != node_kind::Closure { return js_hole(); }
    let k .= h.intrinsic_keys;
    if data_slot(h, f, k.call_key) != k.walk.fn_call { return js_hole(); }
    let step = data_slot(h, f, k.walk.fixed[slot]);
    if step.is_hole() { return js_hole(); }
    return if truthy(h, step) { step } else { js_null() };
}
fn forward_callback(job: Job&, op: Intrinsic, first: i64, base: i64) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys;
    let unary = op == Intrinsic.CallOne;
    if job.operands.len - first != (if unary { 2 } else { 3 }) ||
        !builtin_slot(h, k.walk.fn_call, Builtin.FunctionPrototypeCall) { return false; }
    let f = job.operands[first];
    let step = fixed_callback(h, f, if unary { 0 } else { 1 });
    if step.is_hole() { return false; }
    let callee = if step.is_null() { f } else { step };
    if !callee.is_object() || node(h, callee.id()).kind != node_kind::Closure ||
        (!step.is_null() && unary && data_slot(h, step, k.call_key) != k.walk.fn_call) || h.fault != Fault.None { return false; }
    // call1 invokes f.call(fn, a), but call2 invokes f(a, b).
    let receiver = if step.is_null() { js_null() } else if unary { f } else { js_undefined() };
    if enter_closure(job, callee, receiver, job.operands[(first + 1)..], false, base) { job.operands.resize(base); }
    return true;
}

fn select_walk(job: Job&, v: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.walk;
    if !v.is_object() || node(h, v.id()).kind != node_kind::Object ||
        !data_slot(h, v, d.slots).is_undefined() { return js_hole(); }
    let kind = class_index(data_slot(h, v, k.kind));
    let cell = data_slot(h, v, k.cell);
    if cell.is_hole() { return js_hole(); }
    if kind == runtime_class::Vector || kind == runtime_class::Entry {
        let count = number_index(data_slot(h, v, k.count));
        if count < 0 || count > 32 || !cell.is_undefined() || !data_slot(h, v, k.vectors.sub).is_undefined() { return js_hole(); }
        return d.walk;
    }
    // All remaining eligible classes pass through maps.has. A record has
    // a distinct kind and can never be a plain ArrayMap or HashMap.
    if !k.dispatch.maps_has.is_object() || data_slot(h, k.dispatch.maps, k.has) != k.dispatch.maps_has { return js_hole(); }
    if kind == runtime_class::ArrayMap || kind == runtime_class::HashMap {
        if !cell.is_undefined() || runtime_value(h, Intrinsic.MapOf, v) != v { return js_hole(); }
        return d.walk;
    }
    if kind == runtime_class::Lazy && cell.is_undefined() && runtime_value(h, Intrinsic.IsLazy, v) == boolean(true) { return d.sequence; }
    if kind >= runtime_class::List && kind <= runtime_class::Cons && cell.is_string() &&
        (same_text(h, cell, k.descriptors.list) || same_text(h, cell, k.descriptors.cons)) &&
        data_slot(h, v, d.integer).is_undefined() { return d.sequence; }
    return js_hole();
}
fn forward_walk(job: Job&, first: i64, base: i64) -> bool {
    let h .= job.heap;
    if job.operands.len - first != 3 { return false; }
    let source = job.operands[first + 2];
    let target = select_walk(job, source);
    if !target.is_object() || node(h, target.id()).kind != node_kind::Closure || h.fault != Fault.None { return false; }
    let args = [source, job.operands[first], job.operands[first + 1], number(3)];
    if enter_closure(job, target, js_undefined(), args, false, base) { job.operands.resize(base); }
    return true;
}
