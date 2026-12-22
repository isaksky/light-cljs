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
    ready:       Value = Value.Empty,
}
fn registry_keys(h: Heap&, t: Value) -> RegistryKeys {
    return RegistryKeys {
        names:       binding(h, t, "typeNames"), reg: key_named(h, "registry"),
        demand:      key_named(h, "demandHost"), ctor: key_named(h, "constructor"),
        array:       key_named(h, "Array"), is_array: key_named(h, "isArray"),
        object_type: key_named(h, "object"), at: key_named(h, "at"),
        unit:        key_named(h, "unit"), bundle: key_named(h, "bundle"),
        once:        key_named(h, "oncePrevious"), state: key_named(h, "state"),
        ready:       key_named(h, "ready"),
    };
}

fn ready_root(h: Heap&, args: const Value[:]) -> Value {
    let k .= h.intrinsic_keys; let r .= k.registry;
    if args.len != 5 || !args[1].is_string() || !args[2].is_number() { return Value.Empty; }
    let tables = args[0]; let name = args[1];
    let overlays = dense_slot(h, tables, 1);
    let installing = dense_slot(h, tables, 2);
    if !is_collection(h, overlays, collection::Map) ||
        !builtin_slot(h, data_slot(h, overlays, k.has), Builtin.MapPrototypeHas) ||
        find_entry(h, overlays.id(), name, entry_hash(h, name)) >= 0 ||
        !installing.is_object() || node(h, installing.id()).kind != node_kind::Array || node(h, installing.id()).length != 0 ||
        !builtin_slot(h, data_slot(h, installing, r.at), Builtin.ArrayPrototypeAt) { return Value.Empty; }
    let synced = cached_mapping(h, dense_slot(h, tables, 3), name);
    if !synced.is_number() || !(synced.num() >= args[2].num()) { return Value.Empty; }
    let row = cached_mapping(h, dense_slot(h, tables, 0), name);
    if !row.is_object() || node(h, row.id()).kind != node_kind::Object { return Value.Empty; }
    let unit = data_slot(h, row, r.unit); let bundle = data_slot(h, row, r.bundle); let previous = data_slot(h, row, r.once);
    if !unit.is_number() || bundle.is_hole() || truthy(h, bundle) || previous.is_hole() || truthy(h, previous) { return Value.Empty; }
    let state = data_slot(h, row, r.state);
    if !state.is_string() || !same_text(h, state, r.ready) { return Value.Empty; }
    // The first traced read must execute noteRead, including its write.
    if !args[3].is_null() && unit.num() >= 0 {
        let index = number_index(unit);
        if index < 0 || !args[4].is_number() || dense_slot(h, dense_slot(h, tables, 4), index) != args[4] { return Value.Empty; }
    }
    return row;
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
