import std;
import .source_vm;
import .compiler_fields;
import .compiler_intrinsics;
import .compiler_hash;
import .compiler_vector;
import .realm;
import .export_schema;

namespace source;

struct ComparisonKeys {
    pair_name:    Value = js_hole(), path: Value = js_hole(), date: Value = js_hole(),
    count_key:    Value = js_hole(), count_path: Value = js_hole(), counted: Value = js_hole(),
    equiv:        Value = js_hole(), sequences: Value = js_hole(), sequential_test: Value = js_hole(),
    counted_test: Value = js_hole(), satisfies_fn: Value = js_hole(), v_count: Value = js_hole(),
    a_count:      Value = js_hole(), m_count: Value = js_hole(), seq_key: Value = js_hole(),
    satisfies:    Value = js_hole(),
    sets_has:     Value = js_hole(), uuids: Value = js_hole(), uuids_has: Value = js_hole(),
    vars:         Value = js_hole(), vars_has: Value = js_hole(), queues: Value = js_hole(),
    queues_has:   Value = js_hole(), compared: Value = js_hole(), compared_key: Value = js_hole(),
    named:        Value = js_hole(), named_key: Value = js_hole(),
}
fn comparison_keys(h: Heap&, t: Value) -> ComparisonKeys {
    return ComparisonKeys {
        pair_name:       key_named(h, "equalPair"), path: binding(h, t, "equalPairPath"), date: key_named(h, "Date"),
        count_key:       key_named(h, "count"), count_path: binding(h, t, "countPath"), counted: binding(h, t, "countedValue"),
        equiv:           binding(h, t, "classEquiv"), sequences: binding(h, t, "equivSequential"),
        sequential_test: binding(h, t, "sequentialTest"), counted_test: binding(h, t, "countedTest"),
        satisfies_fn:    binding(h, t, "satisfiesHook"), v_count: binding(h, t, "vectorCountMethod"),
        a_count:         binding(h, t, "arrayCountMethod"), m_count: binding(h, t, "mapCountMethod"),
        seq_key:         key_named(h, "equivSequential"), satisfies: key_named(h, "satisfies"),
        sets_has:        binding(h, t, "setsHas"), uuids: binding(h, t, "uuids"), uuids_has: binding(h, t, "uuidHas"),
        vars:            binding(h, t, "vars"), vars_has: binding(h, t, "varHas"), queues: binding(h, t, "queues"),
        queues_has:      binding(h, t, "queueHas"), compared: binding(h, t, "comparedSeq"), compared_key: key_named(h, "comparedSeq"),
        named:           binding(h, t, "equivNamed"), named_key: key_named(h, "equivNamed"),
    };
}

// Called only after the live IEquiv, symbol and Date paths. A value
// with no runtime kind cannot be a keyword, a record, a collection or a
// named value. Check the right record read and all mutable hooks before
// dropping the remaining structural tests.
fn no_kind(h: Heap&, v: Value) -> bool {
    if v.is_null() || v.is_undefined() { return true; }
    let key = h.intrinsic_keys.kind;
    return if v.is_object() { data_slot(h, v, key).is_undefined() } else { primitive_lacks(h, v, key) };
}
fn not_structural(h: Heap&, left: Value, right: Value) -> bool {
    if !no_kind(h, left) || !no_kind(h, right) { return false; }
    let k .= h.intrinsic_keys; let c .= k.comparison; let d .= k.dispatch;
    return d.maps_has.is_object() && c.sets_has.is_object() && c.uuids_has.is_object() && c.vars_has.is_object() &&
        c.queues_has.is_object() && c.compared.is_object() && c.named.is_object() &&
        data_slot(h, d.maps, k.has) == d.maps_has && data_slot(h, d.sets, k.has) == c.sets_has &&
        data_slot(h, k.atoms.hooks, c.compared_key) == c.compared && data_slot(h, c.queues, k.has) == c.queues_has &&
        data_slot(h, k.atoms.hooks, c.named_key) == c.named && data_slot(h, c.uuids, k.has) == c.uuids_has &&
        data_slot(h, c.vars, k.has) == c.vars_has;
}

// The ordinary string path reaches value.length only after demanding
// ICounted. The mask, marker, kind and slots are still prototype reads,
// even on a primitive, and the store predicates and Array can change.
fn string_count(job: Job&, v: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let c .= k.comparison; let d .= k.dispatch;
    let info = data_slot(h, d.count, k.info);
    if !info.is_object() || !c.counted.is_object() || data_slot(h, info, k.hashing.native) != c.counted ||
        !c.count_path.is_object() || !d.maps_has.is_object() || !c.sets_has.is_object() || !c.queues_has.is_object() ||
        field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(false) || data_slot(h, k.op_paths, c.count_key) != c.count_path ||
        field_value(h, k.sequences.hooks, h.intrinsic_keys.fields.program) != k.sequences.extended ||
        !plain_protocol(job, info, v) || !primitive_lacks(h, v, k.walk.slots) ||
        data_slot(h, d.maps, k.has) != d.maps_has || data_slot(h, d.sets, k.has) != c.sets_has ||
        data_slot(h, c.queues, k.has) != c.queues_has || lexical_entry(job, k.registry.array).found ||
        !builtin_slot(h, field_value(h, field_value(h, h.global, k.fields.global_array), k.fields.array_is_array), Builtin.ArrayIsArray) { return js_hole(); }
    return number(str_len(h, v));
}

// count's slotWrites branch on a built-in class reaches countPath,
// which asks for the live program method before consulting the count.
// These three particular methods just return their receiver's cnt.
fn stored_count(job: Job&, v: Value) -> Value {
    if v.is_string() { return string_count(job, v); }
    let h .= job.heap; let k .= h.intrinsic_keys; let c .= k.comparison;
    if !v.is_object() || node(h, v.id()).kind != node_kind::Object ||
        field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(false) ||
        runtime_value(h, Intrinsic.SlotWrites, v) != boolean(true) ||
        field_value(h, k.sequences.hooks, h.intrinsic_keys.fields.program) != k.sequences.extended { return js_hole(); }
    let method = known_method(job, Intrinsic.Extended, [v, k.dispatch.count, number(1)]);
    if !method.is_object() || (method != c.v_count && method != c.a_count && method != c.m_count) ||
        !ordinary_call(h, method) { return js_hole(); }
    return data_slot(h, v, k.count);
}

// equalPair first accepts strict identity. Otherwise, follow only the
// private compiler demand path, including the live protocol method.
// Nothing here calls JavaScript. A changed method or an observable read
// leaves both arguments intact for the ordinary comparison.
fn scalar_pair(job: Job&, left: Value, right: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let c .= k.comparison;
    if equal(h, left, right) { return boolean(true); }
    if field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(false) { return js_hole(); }
    if left.is_object() {
        let kind = class_index(data_slot(h, left, k.kind));
        if kind != runtime_class::Keyword && kind != runtime_class::Symbol { return js_hole(); }
        let method = if kind == runtime_class::Keyword { k.keyword_equiv } else { k.symbol_equiv };
        if !method.is_object() || runtime_value(h, Intrinsic.SlotWrites, left) != boolean(true) ||
            field_value(h, k.sequences.hooks, h.intrinsic_keys.fields.builtin) != k.vectors.builtin_fn ||
            known_method(job, Intrinsic.Builtin, [left, k.equiv_key, number(2)]) != method ||
            !ordinary_call(h, method) { return js_hole(); }
        let op = if kind == runtime_class::Keyword { Intrinsic.KeywordOf } else { Intrinsic.SymbolOf };
        let a = runtime_value(h, op, left); let b = runtime_value(h, op, right);
        if a.is_hole() || b.is_hole() { return js_hole(); }
        if a.is_undefined() || b.is_undefined() { return boolean(false); }
        let name = if kind == runtime_class::Keyword { k.fqn } else { k.spelling };
        let x = data_slot(h, left, name); let y = data_slot(h, right, name);
        return if x.is_string() && y.is_string() { boolean(equal(h, x, y)) } else { js_hole() };
    }
    if !c.path.is_object() || data_slot(h, k.op_paths, c.pair_name) != c.path { return js_hole(); }
    if left.is_null() || left.is_undefined() { return boolean(right.is_null() || right.is_undefined()); }
    // structuralEqualPair tests instanceof Date before rejecting
    // unrecognized primitives. A replacement @@hasInstance can run JS
    // even for a number. The ordinary method always rejects primitives.
    if !left.is_number() && !left.is_string() && !left.is_bool() || right.is_object() ||
        field_value(h, k.sequences.hooks, h.intrinsic_keys.fields.builtin) != k.vectors.builtin_fn ||
        !known_method(job, Intrinsic.Builtin, [left, k.equiv_key, number(2)]).is_undefined() ||
        !not_structural(h, left, right) || lexical_entry(job, c.date).found { return js_hole(); }
    let date = data_slot(h, h.global, c.date);
    if !builtin_slot(h, date, Builtin.Date) || prototype(h, date.id()) != object(function_prototype_row()) { return js_hole(); }
    let key = symbol_value(well_known::HasInstance);
    let method = find_own(h, function_prototype_row(), key);
    if find_own(h, date.id(), key).found || !method.found || !builtin_slot(h, method.value, Builtin.FunctionPrototypeHasInstance) { return js_hole(); }
    return boolean(false);
}

// Compare dense tails in order. Never skip a nonidentical element that
// could invoke user-defined equality. Validate seq, first and next on
// both success and early return without materializing the view cells.
fn compare_vectors(job: Job&, left: Value, right: Value) -> Value {
    let h .= job.heap;
    let a = vector_tail(job, left); if !a.is_object() { return js_hole(); }
    let b = vector_tail(job, right);
    if !b.is_object() || node(h, a.id()).length != node(h, b.id()).length { return js_hole(); }
    for i in node(h, a.id()).length {
        let x = dense_slot(h, a, i); let y = dense_slot(h, b, i);
        if x.is_hole() || y.is_hole() { return js_hole(); }
        let same = scalar_pair(job, x, y);
        if same.is_hole() { return js_hole(); }
        if same == boolean(false) { return if vector_walk(job) { same } else { js_hole() }; }
    }
    return if vector_walk(job) { boolean(true) } else { js_hole() };
}

fn compare_pair(job: Job&, left: Value, right: Value) -> Value {
    let h .= job.heap;
    if left != right && left.is_object() && right.is_object() &&
        data_slot(h, left, h.intrinsic_keys.kind) == number(runtime_class::Vector) &&
        data_slot(h, right, h.intrinsic_keys.kind) == number(runtime_class::Vector) {
        return vector_pair(job, left, right);
    }
    return scalar_pair(job, left, right);
}

// A vector may have a replacement IEquiv method, and even the
// ISequential and ICounted tests may demand a declaration. Enter the
// tail comparison only after ruling out every such call.
fn vector_pair(job: Job&, left: Value, right: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let c .= k.comparison;
    if field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(false) ||
        runtime_value(h, Intrinsic.SlotWrites, left) != boolean(true) ||
        field_value(h, k.sequences.hooks, h.intrinsic_keys.fields.builtin) != k.vectors.builtin_fn ||
        !c.equiv.is_object() || known_method(job, Intrinsic.Builtin, [left, k.equiv_key, number(2)]) != c.equiv ||
        !ordinary_call(h, c.equiv) ||
        data_slot(h, k.chunks.comparisons, k.on).is_hole() ||
        !c.sequences.is_object() || data_slot(h, k.atoms.hooks, c.seq_key) != c.sequences ||
        !c.satisfies_fn.is_object() || data_slot(h, k.sequences.hooks, c.satisfies) != c.satisfies_fn ||
        protocol_test(job, Intrinsic.Satisfies, [c.sequential_test, right]) != boolean(true) ||
        protocol_test(job, Intrinsic.Satisfies, [c.counted_test, left]) != boolean(true) ||
        protocol_test(job, Intrinsic.Satisfies, [c.counted_test, right]) != boolean(true) { return js_hole(); }
    let count = stored_count(job, left); let other = stored_count(job, right);
    if !count.is_number() || !other.is_number() { return js_hole(); }
    if count.num() != other.num() { return boolean(false); }
    return compare_vectors(job, left, right);
}
