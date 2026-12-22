import std;
import .source_vm;
import .compiler_intrinsics;
import .compiler_hash;
import .descriptor_export;
import .realm;

namespace source;

struct VectorKeys {
    vector_seq:     Value = Value.Empty, view_next: Value = Value.Empty, hash_method: Value = Value.Empty,
    hash_test:      Value = Value.Empty, hash_path: Value = Value.Empty, map_hash: Value = Value.Empty,
    named_hash:     Value = Value.Empty, vector_hash: Value = Value.Empty, set_hash: Value = Value.Empty,
    impl:           Value = Value.Empty, builtin_fn: Value = Value.Empty, native_hash: Value = Value.Empty,
    caller:         Value = Value.Empty, hash: Value = Value.Empty, stored: Value = Value.Empty,
    implements_key: Value = Value.Empty, builtin: Value = Value.Empty, number_ctor: Value = Value.Empty,
    floor:          Value = Value.Empty, finite: Value = Value.Empty, safe_integer: Value = Value.Empty,
    includes:       Value = Value.Empty, hash_name: Value = Value.Empty,
}
fn vector_keys(h: Heap&, t: Value) -> VectorKeys {
    return VectorKeys {
        vector_seq:   binding(h, t, "vectorSeq"), view_next: binding(h, t, "viewNext"),
        hash_method:  binding(h, t, "hashKey"), hash_test: binding(h, t, "hashTest"),
        hash_path:    binding(h, t, "hashPath"), map_hash: binding(h, t, "mapHash"),
        named_hash:   binding(h, t, "namedHash"), vector_hash: binding(h, t, "vectorHash"),
        set_hash:     binding(h, t, "setHash"), impl: binding(h, t, "implementsHook"),
        builtin_fn:   binding(h, t, "builtin"), native_hash: binding(h, t, "hashableValue"),
        caller:       key_named(h, "callerTail$LKEY"), hash: key_named(h, "hash"),
        stored:       key_named(h, "hash$LKEY"), implements_key: key_named(h, "implements"),
        builtin:      key_named(h, "builtin"), number_ctor: key_named(h, "Number"),
        floor:        key_named(h, "floor"), finite: key_named(h, "isFinite"),
        safe_integer: key_named(h, "isSafeInteger"), includes: key_named(h, "includes"),
        hash_name:    key_named(h, "IHash"),
    };
}

// A small vector's seq, first and next consume the actual dense tail.
// Validate methods against their live protocol descriptors, including
// extension demand, before omitting any temporary IndexedSeq allocations.
fn seq_method(job: Job&, v: Value, key: Value, expected: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys;
    return expected.is_object() && known_method(job, Intrinsic.Extended, [v, key, number(1)]) == expected &&
        builtin_slot(h, data_slot(h, expected, k.call_key), Builtin.FunctionPrototypeCall);
}

fn vector_walk(job: Job&) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let s .= k.sequences;
    let proto = k.cells.indexed_class;
    return data_slot(h, k.slot_first, k.on) == boolean(false) && data_slot(h, s.hooks, s.program_method) == s.extended &&
        ordinary_views(h) && seq_method(job, proto, s.first_key, s.view_first) && seq_method(job, proto, s.next_key, k.vectors.view_next);
}

fn vector_tail(job: Job&, value: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    if !value.is_object() || node(h, value.id()).kind != node_kind::Object || data_slot(h, value, k.kind) != number(runtime_class::Vector) { return Value.Empty; }
    let count = number_index(data_slot(h, value, k.count));
    if count < 1 || count > 32 || !seq_method(job, value, k.sequences.seq_key, k.vectors.vector_seq) ||
        data_slot(h, value, k.vectors.caller).is_hole() { return Value.Empty; }
    let tail = data_slot(h, value, k.descriptors.tail);
    if !tail.is_object() || node(h, tail.id()).kind != node_kind::Array || node(h, tail.id()).length != count ||
        node(h, tail.id()).initialized { return Value.Empty; }
    return tail;
}

// Called after the ordinary ISequential and count checks. Only answer
// true: the first nonidentical pair may need user-defined equivalence.
fn same_vector_items(job: Job&, left: Value, right: Value) -> bool {
    let h .= job.heap;
    let a = vector_tail(job, left); if !a.is_object() { return false; }
    let b = vector_tail(job, right);
    if !b.is_object() || node(h, a.id()).length != node(h, b.id()).length { return false; }
    for i in node(h, a.id()).length {
        let x = dense_slot(h, a, i);
        if x.is_hole() || !equal(h, x, dense_slot(h, b, i)) { return false; }
    }
    return vector_walk(job);
}

// For a Number with the original, unextended prototypes the native
// hashableValue test returns false. Verify its includes call as well as
// every global read in primitiveHash. Uncached and nonintegral object
// hashes can execute user code and stay on the original path.
fn numeric_hash(job: Job&, value: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.vectors; let b .= k.hashing;
    if !value.is_number() || !(value.num() >= -9007199254740991.0 && value.num() <= 9007199254740991.0) ||
        value.num() != trunc(value.num()) || !primitive_lacks(h, value, k.kind) { return Value.Empty; }
    let info = data_slot(h, p.hash_test, k.info);
    let mask = data_slot(h, info, k.mask);
    if data_slot(h, info, b.native) != p.native_hash || !data_slot(h, info, b.kinds).is_null() ||
        !dense_slot(h, mask, 1).is_number() || !primitive_lacks(h, value, protocol_key(h, dense_slot(h, mask, 0))) ||
        !primitive_lacks(h, value, protocol_key(h, data_slot(h, info, b.marker))) ||
        !no_demand(job, p.hash_name, value) ||
        !builtin_slot(h, data_slot(h, object(array_prototype_row()), p.includes), Builtin.ArrayPrototypeIncludes) ||
        lexical_entry(job, p.number_ctor).found || lexical_entry(job, b.math).found { return Value.Empty; }
    let num = data_slot(h, h.global, p.number_ctor);
    if !builtin_slot(h, data_slot(h, num, p.safe_integer), Builtin.NumberIsSafeInteger) ||
        !builtin_slot(h, data_slot(h, num, p.finite), Builtin.NumberIsFinite) ||
        !builtin_slot(h, data_slot(h, data_slot(h, h.global, b.math), p.floor), Builtin.MathFloor) { return Value.Empty; }
    return number(signed32(number_hash(value.num())));
}

fn known_hash(job: Job&, value: Value) -> Value {
    if value.is_null() || value.is_undefined() { return number(0); }
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.vectors;
    let hooks = k.sequences.hooks;
    if data_slot(h, k.slot_first, k.on) != boolean(false) || data_slot(h, hooks, p.implements_key) != p.impl { return Value.Empty; }
    if value.is_number() { return numeric_hash(job, value); }
    if !value.is_object() || node(h, value.id()).kind != node_kind::Object { return Value.Empty; }
    let cached = data_slot(h, value, p.stored);
    if !cached.is_number() || data_slot(h, hooks, p.builtin) != p.builtin_fn ||
        protocol_test(job, Intrinsic.Implements, [p.hash_test, value]) != boolean(true) { return Value.Empty; }
    let method = known_method(job, Intrinsic.Builtin, [value, p.hash_method, number(1)]);
    if !method.is_object() || !builtin_slot(h, data_slot(h, method, k.call_key), Builtin.FunctionPrototypeCall) { return Value.Empty; }
    if method == p.vector_hash {
        if data_slot(h, value, k.kind).is_hole() { return Value.Empty; }
    } else if method != p.map_hash && method != p.named_hash && method != p.set_hash { return Value.Empty; }
    return number(to_int32(cached.num()));
}

fn vector_items_hash(job: Job&, value: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    let items = vector_tail(job, value);
    if !items.is_object() || !original_imul(job) || data_slot(h, k.op_paths, k.vectors.hash) != k.vectors.hash_path ||
        !vector_walk(job) { return Value.Empty; }
    let n: i64 = node(h, items.id()).length;
    var hash: u32 = 1;
    for i in n {
        let item = dense_slot(h, items, i);
        if item.is_hole() { return Value.Empty; }
        let result = known_hash(job, item);
        if !result.is_number() { return Value.Empty; }
        hash = hash * 31 + (to_uint32(result.num()) as u32);
    }
    return number(signed32(mix_collection_hash(hash, n)));
}
