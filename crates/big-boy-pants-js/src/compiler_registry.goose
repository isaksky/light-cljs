import std;
import .source_vm;
import .realm;
import .collections;
import .compiler_intrinsics;

namespace source;

// Only the boot image can install this registry. Consult the current JS
// tables on every read, including after a registration, redefinition,
// effect, GC or overlay. Never retain a unit, selector or lookup result.
struct RegistryKeys {
    names:       Value = Value.Empty, reg: Value = Value.Empty, demand: Value = Value.Empty,
    ctor:        Value = Value.Empty, array: Value = Value.Empty, is_array: Value = Value.Empty,
    object_type: Value = Value.Empty, at: Value = Value.Empty, unit: Value = Value.Empty,
    bundle:      Value = Value.Empty, once: Value = Value.Empty, state: Value = Value.Empty,
    ready:       Value = Value.Empty, root_proxy: Value = Value.Empty, overlay: Value = Value.Empty,
    products:    Value = Value.Empty, group: Value = Value.Empty, order: Value = Value.Empty, frontier: Value = Value.Empty,
    cursor:      Value = Value.Empty, reads: Value = Value.Empty, epoch: Value = Value.Empty, result: Value = Value.Empty,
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
fn ready_root(h: Heap&, args: const Value[:], view: Value = Value.Empty) -> Value {
    let k .= h.intrinsic_keys; let r .= k.registry;
    if args.len != 5 || !args[1].is_string() || !args[2].is_number() { return Value.Empty; }
    let tables = args[0]; let name = args[1];
    let overlays = dense_slot(h, tables, 1);
    let installing = dense_slot(h, tables, 2);
    if !is_collection(h, overlays, collection::Map) ||
        !builtin_slot(h, data_slot(h, overlays, k.has), Builtin.MapPrototypeHas) { return Value.Empty; }
    if find_entry(h, overlays.id(), name, entry_hash(h, name)) >= 0 {
        return if view.is_object() { cached_mapping(h, overlays, name) } else { Value.Empty };
    }
    if !installing.is_object() || node(h, installing.id()).kind != node_kind::Array || node(h, installing.id()).length != 0 ||
        !builtin_slot(h, data_slot(h, installing, r.at), Builtin.ArrayPrototypeAt) { return Value.Empty; }
    let synced = cached_mapping(h, dense_slot(h, tables, 3), name);
    if !synced.is_number() || !(synced.num() >= args[2].num()) { return Value.Empty; }
    let row = cached_mapping(h, dense_slot(h, tables, 0), name);
    if !row.is_object() || node(h, row.id()).kind != node_kind::Object { return Value.Empty; }
    let bundle = data_slot(h, row, r.bundle);
    if bundle.is_hole() { return Value.Empty; }
    var owner = row;
    if truthy(h, bundle) {
        if !view.is_object() || !bundle.is_object() || data_slot(h, row, r.unit) != number(-1) { return Value.Empty; }
        // Group bindings do not wind back across a declaration frontier.
        // For all others the initializer may need an earlier declaration.
        if data_slot(h, bundle, r.group) != boolean(true) {
            let order = data_slot(h, bundle, r.order);
            let frontier = data_slot(h, view, r.frontier);
            if !order.is_number() || !frontier.is_number() || !(order.num() <= frontier.num()) { return Value.Empty; }
        }
        owner = bundle;
    } else {
        let previous = data_slot(h, row, r.once);
        if previous.is_hole() || truthy(h, previous) { return Value.Empty; }
    }
    let unit = data_slot(h, owner, r.unit);
    if !unit.is_number() { return Value.Empty; }
    let state = data_slot(h, owner, r.state);
    if !state.is_string() || !same_text(h, state, r.ready) { return Value.Empty; }
    // The first traced read must execute noteRead, including its write.
    if !args[3].is_null() && unit.num() >= 0 {
        let index = number_index(unit);
        if index < 0 || !args[4].is_number() || dense_slot(h, dense_slot(h, tables, 4), index) != args[4] { return Value.Empty; }
    }
    if !view.is_object() { return row; }
    if owner == row { return data_slot(h, row, r.result); }
    let products = data_slot(h, bundle, r.products);
    if !is_collection(h, products, collection::Map) ||
        !builtin_slot(h, data_slot(h, products, k.has), Builtin.MapPrototypeHas) { return Value.Empty; }
    return cached_mapping(h, products, name);
}

// A read of the registry's own demand proxy may avoid the trap frame and
// force() call when both are effect-free. An own target property can impose
// a proxy invariant. A substituted handler, missing field, changed view,
// first traced read or accessor always runs ordinary [[Get]].
fn root_proxy_value(job: Job&, proxy: Value, name: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let r .= k.registry;
    if !name.is_string() || !k.table.is_object() || h.fault != Fault.None ||
        job.frames.len + 16 >= h.limits.frames || job.locals.len + job.operands.len + 1024 >= h.limits.stack { return Value.Empty; }
    let roots = data_slot(h, k.table, r.root_proxy);
    if dense_slot(h, roots, 0) != proxy { return Value.Empty; }
    let target = node(h, proxy.id()).value;
    if !target.is_object() || node(h, target.id()).kind != node_kind::Object ||
        node(h, target.id()).key_count != 0 { return Value.Empty; }
    let handler = node(h, proxy.id()).namespace_value;
    if !handler.is_object() || node(h, handler.id()).kind != node_kind::Object ||
        data_slot(h, handler, k.get) != dense_slot(h, roots, 1) { return Value.Empty; }
    let view = dense_slot(h, roots, 3);
    if data_slot(h, view, r.overlay) != boolean(false) { return Value.Empty; }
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
        builtin_slot(h, data_slot(h, types, h.intrinsic_keys.has), Builtin.SetPrototypeHas) &&
        find_entry(h, types.id(), type_name, entry_hash(h, type_name)) >= 0;
}

fn known_selector(job: Job&, protocol: Value, receiver: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let r .= k.registry;
    if !receiver.is_number() && !receiver.is_string() &&
        (!receiver.is_object() || node(h, receiver.id()).kind != node_kind::Object) { return false; }
    let registry = data_slot(h, k.table, r.reg);
    let demand = dense_slot(h, registry, 0);
    // A program can itself set a declaration hook. Only the registered
    // closure and an ordinary constructor read admit this shortcut.
    if !demand.is_object() || demand != data_slot(h, k.table, r.demand) ||
        !is_collection(h, r.names, collection::WeakMap) ||
        !builtin_slot(h, data_slot(h, r.names, k.get), Builtin.WeakMapPrototypeGet) ||
        lexical_entry(job, r.array).found ||
        !builtin_slot(h, data_slot(h, data_slot(h, h.global, r.array), r.is_array), Builtin.ArrayIsArray) { return false; }
    var ctor = Value.Empty;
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
    let type_name = if row < 0 { Value.Undefined } else { slot(h, node(h, r.names.id()).start + row * entry_stride(collection::WeakMap) + 1) };
    return completed_demand(h, dense_slot(h, registry, 1), protocol, tag, type_name);
}
