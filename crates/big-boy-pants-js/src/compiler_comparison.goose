import std;
import .source_vm;
import .compiler_intrinsics;
import .compiler_hash;
import .compiler_vector;
import .realm;

namespace source;

struct ComparisonKeys {
    count_key:    Value = Value.Empty, count_path: Value = Value.Empty, counted: Value = Value.Empty,
    equiv:        Value = Value.Empty, sequences: Value = Value.Empty, sequential_test: Value = Value.Empty,
    counted_test: Value = Value.Empty, satisfies_fn: Value = Value.Empty, v_count: Value = Value.Empty,
    a_count:      Value = Value.Empty, m_count: Value = Value.Empty, seq_key: Value = Value.Empty,
    satisfies:    Value = Value.Empty,
    sets_has:     Value = Value.Empty, uuids: Value = Value.Empty, uuids_has: Value = Value.Empty,
    vars:         Value = Value.Empty, vars_has: Value = Value.Empty, queues: Value = Value.Empty,
    queues_has:   Value = Value.Empty, compared: Value = Value.Empty, compared_key: Value = Value.Empty,
    named:        Value = Value.Empty, named_key: Value = Value.Empty,
}
fn comparison_keys(h: Heap&, t: Value) -> ComparisonKeys {
    return ComparisonKeys {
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
        data_slot(h, k.slot_first, k.on) != boolean(false) || data_slot(h, k.op_paths, c.count_key) != c.count_path ||
        data_slot(h, k.sequences.hooks, k.sequences.program_method) != k.sequences.extended ||
        !plain_protocol(job, info, v) || !primitive_lacks(h, v, k.walk.slots) ||
        data_slot(h, d.maps, k.has) != d.maps_has || data_slot(h, d.sets, k.has) != c.sets_has ||
        data_slot(h, c.queues, k.has) != c.queues_has || lexical_entry(job, k.registry.array).found ||
        !builtin_slot(h, data_slot(h, data_slot(h, h.global, k.registry.array), k.registry.is_array), Builtin.ArrayIsArray) { return Value.Empty; }
    return number(str_len(h, v));
}

// count's slotWrites branch on a built-in class reaches countPath,
// which asks for the live program method before consulting the count.
// These three particular methods just return their receiver's cnt.
fn stored_count(job: Job&, v: Value) -> Value {
    if v.is_string() { return string_count(job, v); }
    let h .= job.heap; let k .= h.intrinsic_keys; let c .= k.comparison;
    if !v.is_object() || node(h, v.id()).kind != node_kind::Object ||
        data_slot(h, k.slot_first, k.on) != boolean(false) ||
        runtime_value(h, Intrinsic.SlotWrites, v) != boolean(true) ||
        data_slot(h, k.sequences.hooks, k.sequences.program_method) != k.sequences.extended { return Value.Empty; }
    let method = known_method(job, Intrinsic.Extended, [v, k.dispatch.count, number(1)]);
    if !method.is_object() || (method != c.v_count && method != c.a_count && method != c.m_count) ||
        !builtin_slot(h, data_slot(h, method, k.call_key), Builtin.FunctionPrototypeCall) { return Value.Empty; }
    return data_slot(h, v, k.count);
}

// hashKeyTest and equalPair share the strict-identity case. A vector is
// never a keyword. Only handle the nonidentical case if the class, demand
// gates, live IEquiv, ISequential and ICounted methods and the actual
// traversal are all ordinary. A single differing item resumes JS, which
// may call an arbitrary user-defined equality function.
fn known_equal(job: Job&, left: Value, right: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let c .= k.comparison;
    if equal(h, left, right) { return true; }
    if !left.is_object() || !right.is_object() ||
        data_slot(h, left, k.kind) != number(runtime_class::Vector) ||
        data_slot(h, right, k.kind) != number(runtime_class::Vector) ||
        data_slot(h, k.slot_first, k.on) != boolean(false) ||
        runtime_value(h, Intrinsic.SlotWrites, left) != boolean(true) ||
        data_slot(h, k.sequences.hooks, k.vectors.builtin) != k.vectors.builtin_fn ||
        !c.equiv.is_object() || known_method(job, Intrinsic.Builtin, [left, k.equiv_key, number(2)]) != c.equiv ||
        !builtin_slot(h, data_slot(h, c.equiv, k.call_key), Builtin.FunctionPrototypeCall) ||
        data_slot(h, k.chunks.comparisons, k.on).is_hole() ||
        !c.sequences.is_object() || data_slot(h, k.atoms.hooks, c.seq_key) != c.sequences ||
        !c.satisfies_fn.is_object() || data_slot(h, k.sequences.hooks, c.satisfies) != c.satisfies_fn ||
        protocol_test(job, Intrinsic.Satisfies, [c.sequential_test, right]) != boolean(true) ||
        protocol_test(job, Intrinsic.Satisfies, [c.counted_test, left]) != boolean(true) ||
        protocol_test(job, Intrinsic.Satisfies, [c.counted_test, right]) != boolean(true) { return false; }
    let count = stored_count(job, left);
    return count.is_number() && count == stored_count(job, right) && same_vector_items(job, left, right);
}
