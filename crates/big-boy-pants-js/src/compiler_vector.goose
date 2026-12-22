import std;
import .source_vm;
import .compiler_intrinsics;
import .compiler_hash;
import .array_callbacks;
import .compiler_trie;
import .descriptor_export;
import .realm;
import .construct_cache;
import .regexp_object;

namespace source;

struct VectorKeys {
    conj_method:    Value = Value.Empty,
    hash_seq:       Value = Value.Empty, hash_seq_key: Value = Value.Empty,
    indexed:        Value = Value.Empty, flat_set: Value = Value.Empty, array_map: Value = Value.Empty, hash_map: Value = Value.Empty,
    view_rest:      Value = Value.Empty, sub: Value = Value.Empty, shift: Value = Value.Empty, root: Value = Value.Empty,
    vector_seq:     Value = Value.Empty, view_next: Value = Value.Empty, hash_method: Value = Value.Empty,
    hash_test:      Value = Value.Empty, hash_path: Value = Value.Empty, map_hash: Value = Value.Empty,
    named_hash:     Value = Value.Empty, vector_hash: Value = Value.Empty, set_hash: Value = Value.Empty,
    impl:           Value = Value.Empty, builtin_fn: Value = Value.Empty, native_hash: Value = Value.Empty,
    caller:         Value = Value.Empty, hash: Value = Value.Empty, stored: Value = Value.Empty,
    implements_key: Value = Value.Empty, builtin: Value = Value.Empty, number_ctor: Value = Value.Empty,
    floor:          Value = Value.Empty, finite: Value = Value.Empty, safe_integer: Value = Value.Empty,
    includes:       Value = Value.Empty, hash_name: Value = Value.Empty,
    mask_name:      Value = Value.Empty, marker_name: Value = Value.Empty, arity_two: Value = Value.Empty,
    minimum:        Value = Value.Empty, editor: Value = Value.Empty,
}
fn vector_keys(h: Heap&, t: Value) -> VectorKeys {
    return VectorKeys {
        conj_method:  binding(h, t, "vectorAppend"),
        hash_seq:     binding(h, t, "hashSequential"), hash_seq_key: key_named(h, "hashSequential"),
        indexed:      key_named(h, "indexed"), flat_set: key_named(h, "set"), array_map: key_named(h, "array-map"), hash_map: key_named(h, "hash-map"),
        view_rest:    binding(h, t, "viewRest"), sub: key_named(h, "sub$LKEY"), shift: key_named(h, "shift$LKEY"), root: key_named(h, "root$LKEY"),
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
        hash_name:    key_named(h, "IHash"), mask_name: key_named(h, "cljs$lang$protocol_mask$partition0$$LKEY"),
        marker_name:  key_named(h, "cljs$core$IHash$$LKEY"), arity_two: key_named(h, "cljs$core$IFn$_invoke$arity$2"),
        minimum:      key_named(h, "min"), editor: key_named(h, "edit$LKEY"),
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

// For unextended primitive receivers the native hashableValue test
// returns false. Verify its includes call as well as every observable read
// in primitiveHash. Keep long string walks interruptible in JavaScript.
fn scalar_hash(job: Job&, value: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.vectors; let b .= k.hashing;
    if value.is_number() {
        if !(value.num() >= -9007199254740991.0 && value.num() <= 9007199254740991.0) || value.num() != trunc(value.num()) { return Value.Empty; }
    } else if value.is_string() && str_len(h, value) > 1024 { return Value.Empty; }
    if !primitive_lacks(h, value, k.kind) { return Value.Empty; }
    let info = data_slot(h, p.hash_test, k.info);
    let mask = data_slot(h, info, k.mask);
    if data_slot(h, info, b.native) != p.native_hash || !data_slot(h, info, b.kinds).is_null() ||
        !dense_slot(h, mask, 1).is_number() || !primitive_lacks(h, value, protocol_key(h, dense_slot(h, mask, 0))) ||
        !primitive_lacks(h, value, protocol_key(h, data_slot(h, info, b.marker))) ||
        !no_demand(job, p.hash_name, value) ||
        !builtin_slot(h, data_slot(h, object(array_prototype_row()), p.includes), Builtin.ArrayPrototypeIncludes) { return Value.Empty; }
    if value.is_string() {
        if !original_imul(job) || !original_chars(h, value) { return Value.Empty; }
        return number(signed32(hash_int(string_hash(h, value))));
    }
    if value.is_bool() { return number(if value == boolean(true) { 1231 } else { 1237 }); }
    return integer_hash(job, value);
}

// hashOf either redirects through slotWrites or reads operationPaths.hash.
// In demand mode both lead to hashPath when the live table agrees.
fn direct_hash(job: Job&, value: Value, path: bool) -> Value {
    var store: i64 = -1;
    let hash = plan_hash(job, value, path, store);
    if store >= 0 && hash.is_number() && job.heap.fault == Fault.None {
        write_own(job.heap, value.id(), store, hash);
    }
    return hash;
}
fn plan_hash(job: Job&, value: Value, path: bool, store: i64&) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.vectors;
    if !path {
        if data_slot(h, k.slot_first, k.on) != boolean(false) { return immediate_hash(job, value); }
        if runtime_value(h, Intrinsic.SlotWrites, value).is_hole() ||
            data_slot(h, k.op_paths, p.hash) != p.hash_path { return Value.Empty; }
    }
    // Only the outer request can compute a new vector hash. A nested
    // uncached item must run its own methods and publish in JS order.
    var vector = false;
    let result = known_hash(job, value, store, vector);
    if !vector { return result; }
    if data_slot(h, k.chunks.comparisons, k.on).is_hole() || !p.hash_seq.is_object() ||
        data_slot(h, k.atoms.hooks, p.hash_seq_key) != p.hash_seq { return Value.Empty; }
    let index = trie_field(job, value, p.stored);
    if index < 0 { return Value.Empty; }
    let hash = vector_items_hash(job, value);
    if hash.is_number() { store = index; }
    return hash;
}

// The ordinary (non-demand) Number path in hash and hashOf. Check
// both prototype reads before omitting protocol dispatch or its getter.
fn immediate_hash(job: Job&, value: Value) -> Value {
    if !value.is_number() || !(value.num() >= -9007199254740991.0 && value.num() <= 9007199254740991.0) ||
        value.num() != trunc(value.num()) { return Value.Empty; }
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.vectors;
    if data_slot(h, k.slot_first, k.on) != boolean(true) || !data_slot(h, k.op_paths, p.hash).is_undefined() ||
        !primitive_lacks(h, value, k.kind) || !primitive_lacks(h, value, p.mask_name) ||
        !primitive_lacks(h, value, p.marker_name) { return Value.Empty; }
    return integer_hash(job, value);
}

fn integer_hash(job: Job&, value: Value) -> Value {
    let h .= job.heap; let p .= h.intrinsic_keys.vectors; let b .= h.intrinsic_keys.hashing;
    if lexical_entry(job, p.number_ctor).found || lexical_entry(job, b.math).found { return Value.Empty; }
    let num = data_slot(h, h.global, p.number_ctor);
    if !builtin_slot(h, data_slot(h, num, p.safe_integer), Builtin.NumberIsSafeInteger) ||
        !builtin_slot(h, data_slot(h, num, p.finite), Builtin.NumberIsFinite) ||
        !builtin_slot(h, data_slot(h, data_slot(h, h.global, b.math), p.floor), Builtin.MathFloor) { return Value.Empty; }
    return number(signed32(number_hash(value.num())));
}

// The first hash of a named value fills an existing cache field. Report
// that write separately so a failed map plan never publishes part of it.
fn named_cache(job: Job&, v: Value, store: i64&) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    let kind = class_index(data_slot(h, v, k.kind));
    if kind != runtime_class::Keyword && kind != runtime_class::Symbol { return Value.Empty; }
    let index = trie_field(job, v, k.vectors.stored);
    if index < 0 || !original_imul(job) { return Value.Empty; }
    let name = data_slot(h, v, k.name); let ns = data_slot(h, v, k.identifier);
    if !original_chars(h, name) || (!ns.is_null() && !ns.is_undefined() && !original_chars(h, ns)) { return Value.Empty; }
    var hash = hash_named(h, name, ns);
    if kind == runtime_class::Keyword { hash += 2654435769; }
    store = index;
    return number(signed32(hash));
}
fn known_hash(job: Job&, value: Value, store: i64&, vector: bool&) -> Value {
    if value.is_null() || value.is_undefined() { return number(0); }
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.vectors;
    let hooks = k.sequences.hooks;
    if data_slot(h, k.slot_first, k.on) != boolean(false) || data_slot(h, hooks, p.implements_key) != p.impl { return Value.Empty; }
    if value.is_number() || value.is_string() || value.is_bool() { return scalar_hash(job, value); }
    if !value.is_object() || node(h, value.id()).kind != node_kind::Object { return Value.Empty; }
    let cached = data_slot(h, value, p.stored);
    if (!cached.is_number() && !cached.is_null()) || data_slot(h, hooks, p.builtin) != p.builtin_fn ||
        protocol_test(job, Intrinsic.Implements, [p.hash_test, value]) != boolean(true) { return Value.Empty; }
    let method = known_method(job, Intrinsic.Builtin, [value, p.hash_method, number(1)]);
    if !method.is_object() || !builtin_slot(h, data_slot(h, method, k.call_key), Builtin.FunctionPrototypeCall) { return Value.Empty; }
    if cached.is_null() {
        vector = method == p.vector_hash;
        return if method == p.named_hash { named_cache(job, value, store) } else { Value.Empty };
    }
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
        var store: i64 = -1;
        var vector = false;
        let result = known_hash(job, item, store, vector);
        if store >= 0 || !result.is_number() { return Value.Empty; }
        hash = hash * 31 + (to_uint32(result.num()) as u32);
    }
    return number(signed32(mix_collection_hash(hash, n)));
}

// A non-full tail appends at most 32 values. new Array(length + 1)
// and the element assignments must be ordinary. A source getter, inherited
// index, subvector, or changed constructor resumes the canonical JS loop.
fn append_vector(job: Job&, args: const Value[:]) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.vectors;
    let v = arg(args, 0);
    if !v.is_object() || node(h, v.id()).kind != node_kind::Object { return Value.Empty; }
    let sub = data_slot(h, v, p.sub);
    if sub.is_hole() || truthy(h, sub) { return Value.Empty; }
    let count = number_index(data_slot(h, v, k.count));
    if count < 0 || count >= 2147483647 || count != 0 && (count & 31) == 0 { return Value.Empty; }
    let shift = data_slot(h, v, p.shift); let root = data_slot(h, v, p.root);
    let tail = data_slot(h, v, k.descriptors.tail);
    if shift.is_hole() || root.is_hole() || !tail.is_object() || node(h, tail.id()).kind != node_kind::Array ||
        node(h, tail.id()).initialized || node(h, tail.id()).length != (count & 31) || !clean_indices(h) ||
        lexical_entry(job, k.registry.array).found || data_slot(h, h.global, k.registry.array) != object(array_constructor_row()) { return Value.Empty; }
    let n = count & 31;
    if !nodes_fit(h, 2) || !values_fit(h, n + 5) { return Value.Empty; }
    var items: Value[32] = [Value.Undefined; 32];
    for i in n {
        items[i] = dense_slot(h, tail, i);
        if items[i].is_hole() { return Value.Empty; }
    }
    items[n] = arg(args, 1);
    let result = new_array(h, items[..(n + 1)]);
    return stamped_cell(h, k.imports.vector, [arg(args, 2), number(count + 1), shift, root, result, Value.Null]);
}

// These methods were read from the actual receiver after extension demand.
// Keep aliasing of caller-owned arrays and the live view kind. A chunked
// tail or a view whose next step invokes a method stays in JS.
fn vector_view(h: Heap&, v: Value, method: Value) -> Value {
    let k .= h.intrinsic_keys; let p .= k.vectors; let c .= k.cells;
    if method == p.vector_seq {
        let count = number_index(data_slot(h, v, k.count));
        if count == 0 { return Value.Null; }
        if count < 0 || count > 32 { return Value.Empty; }
        let a = data_slot(h, v, k.descriptors.tail);
        let caller = data_slot(h, v, p.caller);
        if !a.is_object() || node(h, a.id()).kind != node_kind::Array || caller.is_hole() { return Value.Empty; }
        let indexed = if truthy(h, caller) { boolean(true) } else { number(2) };
        return stamped_cell(h, c.indexed_seq, [a, number(0), indexed, p.indexed]);
    }
    if method != p.view_next && method != p.view_rest { return Value.Empty; }
    let arr = data_slot(h, v, k.array); let kind = data_slot(h, v, c.view);
    if !arr.is_object() || node(h, arr.id()).kind != node_kind::Array || !kind.is_string() { return Value.Empty; }
    if !same_text(h, kind, p.indexed) && (method == p.view_rest || !same_text(h, kind, p.flat_set) &&
          !same_text(h, kind, p.hash_map) && !same_text(h, kind, p.array_map)) { return Value.Empty; }
    let i = number_index(data_slot(h, v, c.i));
    if i < 0 { return Value.Empty; }
    if i + 1 >= node(h, arr.id()).length { return if method == p.view_next { Value.Null } else { k.sequences.empty }; }
    let indexed = data_slot(h, v, c.indexed);
    if indexed.is_hole() { return Value.Empty; }
    return stamped_cell(h, c.indexed_seq, [arr, number(i + 1), indexed, kind]);
}

// vectorFromArray copies the input before creating the short vector.
// A custom slice, species, hole or accessor belongs to JavaScript.
fn vector_from_items(job: Job&, items: Value, hash: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    if !ordinary_routing_slots(h, items) || !intrinsic_species(h) ||
       lexical_entry(job, k.registry.array).found || data_slot(h, h.global, k.registry.array) != object(array_constructor_row()) ||
       !builtin_slot(h, data_slot(h, object(array_constructor_row()), k.registry.is_array), Builtin.ArrayIsArray) { return Value.Empty; }
    let n: i64 = node(h, items.id()).length;
    if !nodes_fit(h, 3) || !values_fit(h, n + 4) { return Value.Empty; }
    var elements: Value[..32] = [];
    for i in n {
        let v = dense_slot(h, items, i);
        if v.is_hole() { return Value.Empty; }
        elements.push(v);
    }
    let tail = new_array(h, elements);
    let root = new_array(h, []);
    return stamped_cell(h, k.imports.vector, [Value.Null, number(n), number(5), root, tail, if hash.is_undefined() { Value.Null } else { hash }]);
}

// vectorReduce has already received the real reducer, initial value and
// store selected by protocol dispatch. Only skip calls to the four
// original fixed arithmetic steps. All reads are speculative data reads.
// A hole, an accessor or a non-number resumes JS at the original index.
fn reduce_vector(job: Job&, args: const Value[:]) -> Value {
    if args.len != 5 || !args[1].is_object() || (args[4] != number(2) && args[4] != number(3)) { return Value.Empty; }
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.vectors; let c .= k.chunks;
    let store = args[0]; let rf = args[1];
    var i = number_index(args[3]); let n = number_index(data_slot(h, store, k.count));
    if i < 0 || i >= n || n > 2147483647 || n - i > 1048576 || !data_slot(h, store, p.sub).is_undefined() ||
        node(h, rf.id()).kind != node_kind::Closure || !builtin_slot(h, data_slot(h, rf, k.call_key), Builtin.FunctionPrototypeCall) { return Value.Empty; }
    let step = data_slot(h, rf, p.arity_two);
    if !step.is_object() || (step != c.sum && step != c.difference && step != c.product && step != c.quotient) { return Value.Empty; }
    var first = args[4] == number(2);
    if !first && !args[2].is_number() { return Value.Empty; }
    var result = if first { 0.0 } else { args[2].num() };
    let tail = data_slot(h, store, k.descriptors.tail);
    let boundary = (n - 1) & -32;
    var height: i64 = 0; var root = Value.Empty;
    if n > 32 {
        let math = k.hashing.math;
        if lexical_entry(job, math).found || !builtin_slot(h, data_slot(h, data_slot(h, h.global, math), p.minimum), Builtin.MathMin) { return Value.Empty; }
        if i < boundary {
            height = number_index(data_slot(h, store, p.shift)); root = data_slot(h, store, p.root);
            if height < 5 || height > 30 || height % 5 != 0 || tail.is_hole() || tail.is_undefined() { return Value.Empty; }
        }
    }
    while i < n {
        var leaf = tail;
        if i < boundary {
            leaf = root;
            var shift = height;
            while shift > 0 {
                leaf = dense_slot(h, leaf, (i >> shift) & 31);
                shift -= 5;
            }
        }
        let stop = min(n, (i | 31) + 1);
        while i < stop {
            let item = dense_slot(h, leaf, i & 31);
            if !item.is_number() { return Value.Empty; }
            if first { result = item.num(); first = false; }
            else if step == c.sum { result += item.num(); }
            else if step == c.difference { result -= item.num(); }
            else if step == c.product { result *= item.num(); }
            else { result /= item.num(); }
            i += 1;
        }
    }
    return number(result);
}

// vectorPushTail on a transient follows an existing owned path. On a
// missing path or a different edit token, JS must allocate or copy it.
// No parent is changed until all its writes have been proved ordinary.
fn push_tail(job: Job&, args: const Value[:]) -> Value {
    if args.len != 5 || !args[4].is_object() || !args[3].is_object() { return Value.Empty; }
    let h .= job.heap; let key = h.intrinsic_keys.vectors.editor;
    let count = number_index(args[0]); var shift = number_index(args[1]);
    if count < 32 || shift < 5 || shift > 30 || shift % 5 != 0 || !clean_indices(h) { return Value.Empty; }
    var array = args[2];
    while shift > 0 {
        if !array.is_object() || !writable(job, array.id()) { return Value.Empty; }
        let a .= node(h, array.id());
        if a.kind != node_kind::Array || a.initialized || !a.proto().is_hole() || a.function != 0 || a.non_extensible ||
            data_slot(h, array, key) != args[4] { return Value.Empty; }
        let index = ((count - 1) >> shift) & 31;
        if shift == 5 {
            if !set_element(h, array, index, args[3]) { return Value.Undefined; }
            return args[2];
        }
        array = dense_slot(h, array, index);
        shift -= 5;
    }
    return Value.Empty;
}
