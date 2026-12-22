import std;
import .source_vm;
import .compiler_intrinsics;
import .compiler_hash;
import .compiler_vector;
import .realm;

namespace source;

struct ComparisonKeys {
    equiv:        Value = Value.Empty, sequences: Value = Value.Empty, sequential_test: Value = Value.Empty,
    counted_test: Value = Value.Empty, satisfies_fn: Value = Value.Empty, v_count: Value = Value.Empty,
    a_count:      Value = Value.Empty, m_count: Value = Value.Empty, seq_key: Value = Value.Empty,
    satisfies:    Value = Value.Empty,
}
fn comparison_keys(h: Heap&, t: Value) -> ComparisonKeys {
    return ComparisonKeys {
        equiv:           binding(h, t, "classEquiv"), sequences: binding(h, t, "equivSequential"),
        sequential_test: binding(h, t, "sequentialTest"), counted_test: binding(h, t, "countedTest"),
        satisfies_fn:    binding(h, t, "satisfiesHook"), v_count: binding(h, t, "vectorCountMethod"),
        a_count:         binding(h, t, "arrayCountMethod"), m_count: binding(h, t, "mapCountMethod"),
        seq_key:         key_named(h, "equivSequential"), satisfies: key_named(h, "satisfies"),
    };
}

// count's slotWrites branch on a built-in class reaches countPath,
// which asks for the live program method before consulting the count.
// These three particular methods just return their receiver's cnt.
fn stored_count(job: Job&, v: Value) -> Value {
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
