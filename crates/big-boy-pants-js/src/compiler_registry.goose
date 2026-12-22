import std;
import .source_vm;
import .compiler_fields;
import .realm;
import .collections;
import .compiler_intrinsics;

namespace source;

// Only the boot image can install this registry. Consult the current JS
// tables on every read, including after a registration, redefinition,
// effect, GC or overlay. Never retain a unit, selector or lookup result.
struct RegistryKeys {
    names:       Value = js_hole(), reg: Value = js_hole(), demand: Value = js_hole(),
    ctor:        Value = js_hole(), array: Value = js_hole(), is_array: Value = js_hole(),
    object_type: Value = js_hole(), at: Value = js_hole(), unit: Value = js_hole(),
    bundle:      Value = js_hole(), once: Value = js_hole(), state: Value = js_hole(),
    ready:       Value = js_hole(), root_proxy: Value = js_hole(), overlay: Value = js_hole(),
    products:    Value = js_hole(), group: Value = js_hole(), order: Value = js_hole(), frontier: Value = js_hole(),
    cursor:      Value = js_hole(), reads: Value = js_hole(), epoch: Value = js_hole(), result: Value = js_hole(),
}
fn registry_keys(h: Heap&, t: Value) -> RegistryKeys {
    return RegistryKeys {
        names:       binding(h, t, "typeNames"), reg: key_named(h, "registry"),
        demand:      key_named(h, "demandHost"), ctor: key_named(h, "constructor"),
        array:       key_named(h, "Array"), is_array: key_named(h, "isArray"),
        object_type: key_named(h, "object"), at: key_named(h, "at"),
        unit:        key_named(h, "unit"), bundle: key_named(h, "bundle"),
        once:        key_named(h, "oncePrevious"), state: key_named(h, "state"),
        ready:       key_named(h, "ready"), root_proxy: key_named(h, "rootProxy"), overlay: key_named(h, "overlayMode"),
        products:    key_named(h, "products"), group: key_named(h, "group"), order: key_named(h, "order"), frontier: key_named(h, "declarationFrontier"),
        cursor:      key_named(h, "catalogCursor"), reads: key_named(h, "reads"), epoch: key_named(h, "readEpoch"), result: key_named(h, "value"),
    };
}

// If the JS wrapper asked, return its slot. From the registry proxy, an
// already initialized declaration product or a dynamic binding can also
// answer directly. A missing product may force a previous definition.
fn ready_root(h: Heap&, args: const Value[:], view: Value = js_hole()) -> Value {
    let k .= h.intrinsic_keys; let r .= k.registry;
    if args.len != 5 || !args[1].is_string() || !args[2].is_number() { return js_hole(); }
    let tables = args[0]; let name = args[1];
    let overlays = dense_slot(h, tables, 1);
    let installing = dense_slot(h, tables, 2);
    if !is_collection(h, overlays, collection::Map) ||
        !builtin_slot(h, data_slot(h, overlays, k.has), Builtin.MapPrototypeHas) { return js_hole(); }
    if find_entry(h, overlays.id(), name, entry_hash(h, name)) >= 0 {
        return if view.is_object() { cached_mapping(h, overlays, name) } else { js_hole() };
    }
    if !installing.is_object() || node(h, installing.id()).kind != node_kind::Array || node(h, installing.id()).length != 0 ||
        !builtin_slot(h, data_slot(h, installing, r.at), Builtin.ArrayPrototypeAt) { return js_hole(); }
    let synced = cached_mapping(h, dense_slot(h, tables, 3), name);
    if !synced.is_number() || !(synced.num() >= args[2].num()) { return js_hole(); }
    let row = cached_mapping(h, dense_slot(h, tables, 0), name);
    if !row.is_object() || node(h, row.id()).kind != node_kind::Object { return js_hole(); }
    let bundle = data_slot(h, row, r.bundle);
    if bundle.is_hole() { return js_hole(); }
    var owner = row;
    if truthy(h, bundle) {
        if !view.is_object() || !bundle.is_object() || data_slot(h, row, r.unit) != number(-1) { return js_hole(); }
        // Group bindings do not wind back across a declaration frontier.
        // For all others the initializer may need an earlier declaration.
        if data_slot(h, bundle, r.group) != boolean(true) {
            let order = data_slot(h, bundle, r.order);
            let frontier = data_slot(h, view, r.frontier);
            if !order.is_number() || !frontier.is_number() || !(order.num() <= frontier.num()) { return js_hole(); }
        }
        owner = bundle;
    } else {
        let previous = data_slot(h, row, r.once);
        if previous.is_hole() || truthy(h, previous) { return js_hole(); }
    }
    let unit = data_slot(h, owner, r.unit);
    if !unit.is_number() { return js_hole(); }
    let state = data_slot(h, owner, r.state);
    if !state.is_string() || !same_text(h, state, r.ready) { return js_hole(); }
    // The first traced read must execute noteRead, including its write.
    if !args[3].is_null() && unit.num() >= 0 {
        let index = number_index(unit);
        if index < 0 || !args[4].is_number() || dense_slot(h, dense_slot(h, tables, 4), index) != args[4] { return js_hole(); }
    }
    if !view.is_object() { return row; }
    if owner == row { return data_slot(h, row, r.result); }
    let products = data_slot(h, bundle, r.products);
    if !is_collection(h, products, collection::Map) ||
        !builtin_slot(h, data_slot(h, products, k.has), Builtin.MapPrototypeHas) { return js_hole(); }
    return cached_mapping(h, products, name);
}

// A read of the registry's own demand proxy may avoid the trap frame and
// force() call when both are effect-free. An own target property can impose
// a proxy invariant. A substituted handler, missing field, changed view,
// first traced read or accessor always runs ordinary [[Get]].
fn root_proxy_value(job: Job&, proxy: Value, name: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let r .= k.registry;
    if !name.is_string() || !k.table.is_object() || h.fault != Fault.None ||
        job.frames.len + 16 >= h.limits.frames || job.locals.len + job.operands.len + 1024 >= h.limits.stack { return js_hole(); }
    let roots = field_value(h, k.table, k.fields.root_proxy);
    if dense_slot(h, roots, 0) != proxy { return js_hole(); }
    let target = node(h, proxy.id()).value;
    if !target.is_object() || node(h, target.id()).kind != node_kind::Object ||
        node(h, target.id()).key_count != 0 { return js_hole(); }
    let handler = node(h, proxy.id()).namespace_value;
    if !handler.is_object() || node(h, handler.id()).kind != node_kind::Object ||
        data_slot(h, handler, k.get) != dense_slot(h, roots, 1) { return js_hole(); }
    let view = dense_slot(h, roots, 3);
    if data_slot(h, view, r.overlay) != boolean(false) { return js_hole(); }
    let args = [dense_slot(h, roots, 2), name, data_slot(h, view, r.cursor),
        data_slot(h, view, r.reads), data_slot(h, view, r.epoch)];
    return ready_root(h, args, view);
}

// Exactly the JS selector cache hit: demanded.get(protocol)?.get(native)
// ?.has(typeName). A miss executes the original declarationDemand so a
// newly registered or pending extension can run before dispatch.
fn completed_demand(h: Heap&, entries: Value, protocol: Value, native: Value, type_name: Value) -> bool {
    if !protocol.is_string() || !native.is_string() || type_name.is_hole() { return false; }
    let types = cached_mapping(h, cached_mapping(h, entries, protocol), native);
    return is_collection(h, types, collection::Set) &&
        ordinary_set_has(h, types) &&
        find_entry(h, types.id(), type_name, entry_hash(h, type_name)) >= 0;
}

fn known_selector(job: Job&, protocol: Value, receiver: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let r .= k.registry;
    if !receiver.is_number() && !receiver.is_string() &&
        (!receiver.is_object() || node(h, receiver.id()).kind != node_kind::Object) { return false; }
    let registry = field_value(h, k.table, k.fields.reg);
    let demand = dense_slot(h, registry, 0);
    // A program can itself set a declaration hook. Only the registered
    // closure and an ordinary constructor read admit this shortcut.
    if !demand.is_object() || demand != field_value(h, k.table, k.fields.demand_host) ||
        !is_collection(h, r.names, collection::WeakMap) ||
        !builtin_slot(h, data_slot(h, r.names, k.get), Builtin.WeakMapPrototypeGet) ||
        lexical_entry(job, r.array).found ||
        !builtin_slot(h, field_value(h, field_value(h, h.global, k.fields.global_array), k.fields.array_is_array), Builtin.ArrayIsArray) { return false; }
    var ctor = js_hole();
    var tag = r.object_type;
    if receiver.is_object() { ctor = data_slot(h, receiver, r.ctor); }
    else {
        let p = find_own(h, primitive_prototype(receiver).id(), r.ctor);
        if !p.found || p.value.is_accessor() { return false; }
        ctor = p.value;
        tag = if receiver.is_number() { k.descriptors.number_tag } else { k.descriptors.string_tag };
    }
    if !ctor.is_object() { return false; }
    let row = find_entry(h, r.names.id(), ctor, entry_hash(h, ctor));
    let type_name = if row < 0 { js_undefined() } else { slot(h, node(h, r.names.id()).start + row * entry_stride(collection::WeakMap) + 1) };
    return completed_demand(h, dense_slot(h, registry, 1), protocol, tag, type_name);
}
