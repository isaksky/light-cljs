import std;
import .source_vm;
import .compiler_fields;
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
    get_key:      Value = js_hole(), get_val: Value = js_hole(),
    maps:         Value = js_hole(), sets: Value = js_hole(), maps_has: Value = js_hole(), sets_get: Value = js_hole(),
    array_lookup: Value = js_hole(), hash_lookup: Value = js_hole(),
    array_key:    Value = js_hole(), hash_key: Value = js_hole(),
    arities:      i64   = -1, resolved: i64 = -1, nth: Value = js_hole(), count: Value = js_hole(), conj: Value = js_hole(),
    from:         Value = js_hole(), native: Value = js_hole(), external: Value = js_hole(), external_key: Value = js_hole(),
    cell:         Value = js_hole(), dispatcher: Value = js_hole(), size: Value = js_hole(), default_name: Value = js_hole(),
    null_name:    Value = js_hole(), bool_name: Value = js_hole(), array_name: Value = js_hole(),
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
    if h.proto_sites.len == proto_sites_len && h.fault == Fault.None {
        if (if array { h.resolution.spread_epoch_both } else { h.resolution.spread_epoch_iter }) == h.resolution.proto_epoch { return true; }
    }
    if array {
        let iter = find_own(h, array_prototype_row(), symbol_value(well_known::Iterator));
        if !iter.found || !builtin_slot(h, iter.value, Builtin.ArrayPrototypeValues) { return false; }
    }
    let next = find_own(h, array_iterator_prototype_row(), h.intrinsic_keys.descriptors.next);
    if !next.found || !builtin_slot(h, next.value, Builtin.ArrayIteratorPrototypeNext) { return false; }
    if watch_proto(h, array_iterator_prototype_row()) {
        if array {
            if watch_proto(h, array_prototype_row()) { h.resolution.spread_epoch_both = h.resolution.proto_epoch; }
        } else { h.resolution.spread_epoch_iter = h.resolution.proto_epoch; }
    }
    return true;
}
fn dispatch_key(owner: Job&, wrapper: Value, argc: i64) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.dispatch;
    let arities = bound_value(h, wrapper, d.arities);
    if !dense_access(job, arities) || !plain_spread(h, true) { return js_hole(); }
    let length = node(h, arities.id()).length;
    if length == 1 {
        let p = object(array_prototype_row());
        if dense_slot(h, arities, 0) != number(argc) || !builtin_slot(h, field_value(h, p, k.fields.proto_slice), Builtin.ArrayPrototypeSlice) ||
           field_value(h, p, k.fields.proto_ctor) != object(array_constructor_row()) || !intrinsic_species(h) { return js_hole(); }
    } else {
        if length < 2 || length > 8 || !builtin_slot(h, data_slot(h, arities, k.vectors.includes), Builtin.ArrayPrototypeIncludes) { return js_hole(); }
        var found = false;
        for i in length { if dense_slot(h, arities, i) == number(argc) { found = true; break; } }
        if !found { return js_hole(); }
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
    var key = js_hole();
    let direct = op == Intrinsic.NthPath || op == Intrinsic.CountPath;
    if direct {
        if field_value(h, k.sequences.hooks, h.intrinsic_keys.fields.program) != k.sequences.extended { return false; }
        if op == Intrinsic.NthPath {
            if (argc != 2 && argc != 3) || !job.operands[first + 1].is_number() || !plain_spread(h, false) { return false; }
            key = d.nth;
        } else {
            if argc != 1 { return false; }
            key = d.count;
        }
    } else {
        if field_value(h, k.sequences.hooks, h.intrinsic_keys.fields.builtin) != k.vectors.builtin_fn { return false; }
        if op == Intrinsic.ConjPath {
            if argc != 2 || !plain_spread(h, false) || lexical_entry(job, k.registry.array).found ||
                field_value(h, h.global, k.fields.global_array) != object(array_constructor_row()) ||
                !builtin_slot(h, field_value(h, object(array_constructor_row()), k.fields.array_from), Builtin.ArrayFrom) { return false; }
            key = d.conj;
        } else { key = dispatch_key(job, callee, argc); }
    }
    if !key.is_object() { return false; }
    var ordinary = false;
    let method = known_method_plan(job, if direct { Intrinsic.Extended } else { Intrinsic.Builtin }, receiver, key, argc, ordinary);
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
        !(ordinary || ordinary_call(h, method)) || h.fault != Fault.None { return false; }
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
        field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(false) ||
        runtime_value(h, Intrinsic.SlotWrites, v) != boolean(true) ||
        field_value(h, k.sequences.hooks, k.fields.builtin) != p.builtin_fn ||
        !plain_spread(h, false) || lexical_entry(job, k.registry.array).found ||
        field_value(h, h.global, k.fields.global_array) != object(array_constructor_row()) ||
        !builtin_slot(h, field_value(h, object(array_constructor_row()), k.fields.array_from), Builtin.ArrayFrom) ||
        !p.conj_method.is_object() || known_ordinary_method(job, Intrinsic.Builtin, v, d.conj, 2) != p.conj_method { return js_hole(); }
    let meta = collection_meta(job, Intrinsic.PreservedMeta, v);
    if meta.is_hole() || h.fault != Fault.None { return js_hole(); }
    return append_vector(job, [v, item, meta]);
}

// builtin's negative lookup. Both the external method table and the
// dispatcher's public type slots can change after any evaluation. Only
// reuse a watched miss after the first dispatchCell(key) installation.
fn no_external_method(job: Job&, key: Value, receiver: Value) -> bool {
    let h .= job_view(job).heap; let k .= h.intrinsic_keys; let d .= k.dispatch;
    let methods = d.native;
    if !is_collection(h, methods, collection::Map) || collection_size(node(h, methods.id())) != 0 ||
        prototype(h, methods.id()) != object(map_prototype_row()) || find_own(h, methods.id(), d.size).found ||
        field_value(h, k.sequences.hooks, k.fields.hooks_ext) != d.external { return false; }
    let size = find_own(h, map_prototype_row(), d.size);
    if !size.found || !size.value.is_accessor() || !builtin_slot(h, pair(h, size.value).get, Builtin.MapPrototypeSize) { return false; }
    let cell = data_slot(h, key, d.cell);
    if !cell.is_object() { return false; }
    let fn_value = data_slot(h, cell, d.dispatcher);
    if fn_value.is_hole() { return false; }
    let nil = receiver.is_null() || receiver.is_undefined();
    if !nil && (lexical_entry(job, k.registry.array).found ||
        !builtin_slot(h, field_value(h, field_value(h, h.global, k.fields.global_array), k.fields.array_is_array), Builtin.ArrayIsArray)) { return false; }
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

fn watch_no_external(h: Heap&, key: Value) -> bool {
    let k .= h.intrinsic_keys; let d .= k.dispatch;
    let cell = data_slot(h, key, d.cell);
    if !cell.is_object() || !d.native.is_object() || !h.global.is_object() { return false; }
    let fn_value = data_slot(h, cell, d.dispatcher);
    // A replacement Array may initially expose the original isArray.
    // Watching the realm constructor would miss a later change to it.
    if field_value(h, h.global, k.fields.global_array) != object(array_constructor_row()) { return false; }
    if !watch_collection(h, h.resolution.external_watch, d.native.id()) || !watch_proto(h, map_prototype_row()) ||
        !watch_proto(h, k.sequences.hooks.id()) || !watch_proto(h, cell.id()) ||
        !watch_proto(h, h.global.id()) || !watch_proto(h, array_constructor_row()) { return false; }
    return !fn_value.is_object() || watch_proto(h, fn_value.id());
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
    let missing = if !plain && args.len == 2 { js_null() } else { arg(args, 2) };
    if enter_closure(job, method, hook, [value, key, missing], false, base) { job.operands.resize(base); }
    return true;
}
