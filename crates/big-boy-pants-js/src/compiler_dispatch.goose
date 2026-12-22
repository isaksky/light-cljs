import std;
import .source_vm;
import .realm;
import .compiler_intrinsics;
import .compiler_values;
import .compiler_reduce;
import .array_callbacks;
import .collections;

namespace source;

// These are closure capture positions, discovered from one actual coreMethod
// wrapper at bootstrap. A local function with the same name cannot qualify.
struct DispatchKeys {
    get_key:      Value = Value.Empty, get_val: Value = Value.Empty,
    maps:         Value = Value.Empty, sets: Value = Value.Empty, maps_has: Value = Value.Empty, sets_get: Value = Value.Empty,
    array_lookup: Value = Value.Empty, hash_lookup: Value = Value.Empty,
    array_key:    Value = Value.Empty, hash_key: Value = Value.Empty,
    arities:      i64   = -1, resolved: i64 = -1, nth: Value = Value.Empty, count: Value = Value.Empty, conj: Value = Value.Empty,
    from:         Value = Value.Empty, native: Value = Value.Empty, external: Value = Value.Empty, external_key: Value = Value.Empty,
    cell:         Value = Value.Empty, dispatcher: Value = Value.Empty, size: Value = Value.Empty, default_name: Value = Value.Empty,
    null_name:    Value = Value.Empty, bool_name: Value = Value.Empty, array_name: Value = Value.Empty,
}
fn install_dispatch(h: Heap&, t: Value) -> DispatchKeys {
    var result = DispatchKeys {
        get_key:      binding(h, t, "keyProtocol"), get_val: binding(h, t, "valProtocol"),
        maps:         binding(h, t, "maps"), sets: binding(h, t, "sets"), maps_has: binding(h, t, "mapsHas"), sets_get: binding(h, t, "setsGet"),
        array_lookup: binding(h, t, "arrayMapLookup"), hash_lookup: binding(h, t, "hashMapLookup"),
        array_key:    key_named(h, "arrayMapLookup"), hash_key: key_named(h, "hashMapLookup"),
        nth:          binding(h, t, "nthKey"), count: binding(h, t, "countKey"), conj: binding(h, t, "conjKey"),
        from:         key_named(h, "from"), native: binding(h, t, "nativeMethods"), external: binding(h, t, "externalMethod"),
        external_key: key_named(h, "externalMethod"), cell: key_named(h, "cell"), dispatcher: key_named(h, "dispatcher"),
        size:         key_named(h, "size"), default_name: key_named(h, "_"), null_name: key_named(h, "null"),
        bool_name:    key_named(h, "boolean"), array_name: key_named(h, "array"),
    };
    bind_intrinsic(h, t, "nthPath", Intrinsic.NthPath);
    bind_intrinsic(h, t, "countPath", Intrinsic.CountPath);
    bind_intrinsic(h, t, "conjPath", Intrinsic.ConjPath);
    let witness = binding(h, t, "write");
    if !witness.is_object() || node(h, witness.id()).kind != node_kind::Closure { return result; }
    let fn_id = node(h, witness.id()).function;
    for i in node(h, witness.id()).count {
        let value = bound_value(h, witness, i);
        if !value.is_object() { continue; }
        if dense_slot(h, value, 0) == number(2) && node(h, value.id()).length == 1 {
            if result.arities >= 0 { return result; }
            result.arities = i;
        }
        if node(h, value.id()).kind == node_kind::Object && key_is(h, data_slot(h, value, h.intrinsic_keys.key), "IWriter/-write") {
            if result.resolved >= 0 { return result; }
            result.resolved = i;
        }
    }
    if result.resolved < 0 || result.arities < 0 { return result; }
    for n, i in h.nodes {
        if n.kind == node_kind::Closure && n.function == fn_id { h.intrinsics[i] = Intrinsic.CoreMethod; }
    }
    return result;
}

// The spread of a freshly allocated rest array, or of its slice, uses both
// @@iterator and IteratorPrototype.next. A program can replace either.
fn plain_spread(h: Heap&, array: bool) -> bool {
    if array {
        let iter = find_own(h, array_prototype_row(), Value.Symbol { s: well_known::Iterator });
        if !iter.found || !builtin_slot(h, iter.value, Builtin.ArrayPrototypeValues) { return false; }
    }
    let next = find_own(h, array_iterator_prototype_row(), h.intrinsic_keys.descriptors.next);
    return next.found && builtin_slot(h, next.value, Builtin.ArrayIteratorPrototypeNext);
}
fn dispatch_key(job: Job&, wrapper: Value, argc: i64) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.dispatch;
    let arities = bound_value(h, wrapper, d.arities);
    if !dense_access(job, arities) || !plain_spread(h, true) { return Value.Empty; }
    let length = node(h, arities.id()).length;
    if length == 1 {
        let p = object(array_prototype_row());
        if dense_slot(h, arities, 0) != number(argc) || !builtin_slot(h, data_slot(h, p, k.imports.slice), Builtin.ArrayPrototypeSlice) ||
           data_slot(h, p, k.registry.ctor) != object(array_constructor_row()) || !intrinsic_species(h) { return Value.Empty; }
    } else {
        if length < 2 || length > 8 || !builtin_slot(h, data_slot(h, arities, k.vectors.includes), Builtin.ArrayPrototypeIncludes) { return Value.Empty; }
        var found = false;
        for i in length { if dense_slot(h, arities, i) == number(argc) { found = true; break; } }
        if !found { return Value.Empty; }
    }
    return bound_value(h, wrapper, d.resolved);
}

// Fixed arities forward exactly the original arguments and use the first
// one as the receiver. Leave program methods, fallbacks, argument changes,
// missing declarations and unsettled lookups to the JavaScript wrapper.
fn forward_dispatch(job: Job&, op: Intrinsic, callee: Value, first: i64, base: i64) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.dispatch;
    let argc = job.operands.len - first;
    if argc == 0 { return false; }
    let receiver = job.operands[first];
    if !receiver.is_object() { return false; }
    var key = Value.Empty;
    let direct = op == Intrinsic.NthPath || op == Intrinsic.CountPath;
    if direct {
        if data_slot(h, k.sequences.hooks, k.sequences.program_method) != k.sequences.extended { return false; }
        if op == Intrinsic.NthPath {
            if (argc != 2 && argc != 3) || !job.operands[first + 1].is_number() || !plain_spread(h, false) { return false; }
            key = d.nth;
        } else {
            if argc != 1 { return false; }
            key = d.count;
        }
    } else {
        if data_slot(h, k.sequences.hooks, k.vectors.builtin) != k.vectors.builtin_fn { return false; }
        if op == Intrinsic.ConjPath {
            if argc != 2 || !plain_spread(h, false) || lexical_entry(job, k.registry.array).found ||
                data_slot(h, h.global, k.registry.array) != object(array_constructor_row()) ||
                !builtin_slot(h, data_slot(h, object(array_constructor_row()), d.from), Builtin.ArrayFrom) { return false; }
            key = d.conj;
        } else { key = dispatch_key(job, callee, argc); }
    }
    if !key.is_object() { return false; }
    let method = known_method(job, if direct { Intrinsic.Extended } else { Intrinsic.Builtin }, [receiver, key, number(argc)]);
    // A map entry normally has no IMapEntry implementation. Its stock
    // key and val dispatchers fall back to isEntryCell and then nth. Only
    // a proven miss may take that route, and nth still observes its own
    // protocol slot. A replacement can run JS between the two reads.
    if method.is_undefined() && op == Intrinsic.CoreMethod && argc == 1 &&
        (callee == d.get_key || callee == d.get_val) && runtime_value(h, Intrinsic.IsEntry, receiver) == boolean(true) {
        let index = if callee == d.get_key { 0 } else { 1 };
        let item = indexed_item(job, [receiver, number(index)]);
        if !item.is_hole() && h.fault == Fault.None {
            job.operands.resize(base);
            job.operands.push(item);
            return true;
        }
    }
    if !method.is_object() || method.id() >= h.intrinsics.len || node(h, method.id()).kind != node_kind::Closure ||
        !builtin_slot(h, data_slot(h, method, k.call_key), Builtin.FunctionPrototypeCall) || h.fault != Fault.None { return false; }
    if enter_closure(job, method, receiver, job.operands[first..], false, base) { job.operands.resize(base); }
    return true;
}

// Two arguments take conj2, conjOf and then conjPath. Resolve every
// live method before constructing the tail. An accessor or extension
// will run in the JS path, preserving its position relative to metadata.
fn append_one(job: Job&, v: Value, item: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.dispatch; let p .= k.vectors;
    if !v.is_object() || node(h, v.id()).kind != node_kind::Object ||
        data_slot(h, v, k.kind) != number(runtime_class::Vector) ||
        data_slot(h, k.slot_first, k.on) != boolean(false) ||
        runtime_value(h, Intrinsic.SlotWrites, v) != boolean(true) ||
        data_slot(h, k.sequences.hooks, p.builtin) != p.builtin_fn ||
        !plain_spread(h, false) || lexical_entry(job, k.registry.array).found ||
        data_slot(h, h.global, k.registry.array) != object(array_constructor_row()) ||
        !builtin_slot(h, data_slot(h, object(array_constructor_row()), d.from), Builtin.ArrayFrom) ||
        !p.conj_method.is_object() || known_method(job, Intrinsic.Builtin, [v, d.conj, number(2)]) != p.conj_method ||
        !builtin_slot(h, data_slot(h, p.conj_method, k.call_key), Builtin.FunctionPrototypeCall) { return Value.Empty; }
    let meta = collection_meta(job, Intrinsic.PreservedMeta, v);
    if meta.is_hole() || h.fault != Fault.None { return Value.Empty; }
    return append_vector(job, [v, item, meta]);
}

// builtin's negative lookup. Both the external method table and the
// dispatcher's public type slots can change after any evaluation. Never
// memoize this result or skip the first dispatchCell(key) installation.
fn no_external_method(job: Job&, key: Value, receiver: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.dispatch;
    let methods = d.native;
    if !is_collection(h, methods, collection::Map) || collection_size(node(h, methods.id())) != 0 ||
        prototype(h, methods.id()) != object(map_prototype_row()) || find_own(h, methods.id(), d.size).found ||
        data_slot(h, k.sequences.hooks, d.external_key) != d.external { return false; }
    let size = find_own(h, map_prototype_row(), d.size);
    if !size.found || !size.value.is_accessor() || !builtin_slot(h, pair(h, size.value).get, Builtin.MapPrototypeSize) { return false; }
    let cell = data_slot(h, key, d.cell);
    if !cell.is_object() { return false; }
    let fn_value = data_slot(h, cell, d.dispatcher);
    if fn_value.is_hole() { return false; }
    let nil = receiver.is_null() || receiver.is_undefined();
    if !nil && (lexical_entry(job, k.registry.array).found ||
        !builtin_slot(h, data_slot(h, data_slot(h, h.global, k.registry.array), k.registry.is_array), Builtin.ArrayIsArray)) { return false; }
    if fn_value.is_undefined() || fn_value.is_null() { return true; }
    var name = d.null_name;
    if !nil {
        if receiver.is_string() { name = k.descriptors.string_tag; }
        else if receiver.is_number() { name = k.descriptors.number_tag; }
        else if receiver.is_bool() { name = d.bool_name; }
        else if receiver.is_object() && node(h, receiver.id()).kind == node_kind::Object { name = k.registry.object_type; }
        else if receiver.is_object() && node(h, receiver.id()).kind == node_kind::Array { name = d.array_name; }
        else { return false; }
    }
    let method = data_slot(h, fn_value, name);
    if method.is_hole() { return false; }
    let choice = if method.is_null() || method.is_undefined() { data_slot(h, fn_value, d.default_name) } else { method };
    return !choice.is_hole() && !truthy(h, choice);
}

// The compiler's callable map/vector slots are ordinary functions. Keep
// the actual this value for both a method call and Function.prototype.call.
// Accessors, unsupported arities and alternate layouts take the original
// wrapper. The JS map lookup still runs hash and equality with the live key.
fn callable_lookup(job: Job&, op: Intrinsic, receiver: Value, first: i64, base: i64) -> bool {
    let args = job.operands[first..];
    let plain = op == Intrinsic.Lookup;
    if args.len < 2 || op == Intrinsic.MapCall && args.len > 3 { return false; }
    let value = if plain { args[0] } else { receiver };
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.dispatch;
    if !value.is_object() || node(h, value.id()).kind != node_kind::Object { return false; }
    let kind = class_index(data_slot(h, value, k.kind));
    let key = args[1];
    if op == Intrinsic.VectorCall {
        if kind != runtime_class::Vector { return false; }
        let item = indexed_vector(h, value, key);
        if item.is_hole() || h.fault != Fault.None { return false; }
        job.operands.resize(base); job.operands.push(item); return true;
    }
    let array = kind == runtime_class::ArrayMap;
    if !array && kind != runtime_class::HashMap { return false; }
    let storage = data_slot(h, value, if array { k.array } else { k.count });
    if storage.is_hole() || storage.is_undefined() { return false; }
    if !plain && (!d.maps_has.is_object() || data_slot(h, d.maps, k.has) != d.maps_has) { return false; }
    if !d.sets_get.is_object() || data_slot(h, d.sets, k.get) != d.sets_get { return false; }
    let hook = k.atoms.hooks;
    let method = if array { d.array_lookup } else { d.hash_lookup };
    if !method.is_object() || node(h, method.id()).kind != node_kind::Closure ||
        data_slot(h, hook, if array { d.array_key } else { d.hash_key }) != method || h.fault != Fault.None { return false; }
    let missing = if !plain && args.len == 2 { Value.Null } else { arg(args, 2) };
    if enter_closure(job, method, hook, [value, key, missing], false, base) { job.operands.resize(base); }
    return true;
}
