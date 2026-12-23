import std;
import .source_vm;
import .compiler_fields;
import .realm;
import .collections;
import .compiler_intrinsics;

namespace source;

// Only the boot image can install this registry. Guard cached entries
// against registry and prototype writes, and recheck the dynamic view
// and trace marks on every read.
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

fn cache_root_view(h: Heap&, view: Value) {
    if !view.is_object() { return; }
    let n .= node(h, view.id());
    if n.kind != node_kind::Object || n.initialized() || n.shape_id() == 0 || n.shape_id() == h.resolution.root_view.shape { return; }
    let r .= h.intrinsic_keys.registry;
    let f_ov = find_own(h, view.id(), r.overlay); let f_cu = find_own(h, view.id(), r.cursor);
    let f_fr = find_own(h, view.id(), r.frontier); let f_rd = find_own(h, view.id(), r.reads);
    let f_ep = find_own(h, view.id(), r.epoch);
    if f_ov.found && f_cu.found && f_fr.found && f_rd.found && f_ep.found {
        h.resolution.root_view = RootView { shape: n.shape_id(), overlay: f_ov.index as i32, cursor: f_cu.index as i32,
            frontier: f_fr.index as i32, reads: f_rd.index as i32, epoch: f_ep.index as i32 };
    }
}
inline fn view_slot(h: Heap&, view: Value, slot_idx: i32, fallback: Value) -> Value {
    let n .= node(h, view.id());
    if slot_idx >= 0 && !n.initialized() && n.shape_id() == h.resolution.root_view.shape {
        let v = shaped_value(h, n, slot_idx);
        return if v.is_accessor() { js_hole() } else { v };
    }
    return data_slot(h, view, fallback);
}

// If the JS wrapper asked, return its slot. From the registry proxy, an
// already initialized declaration product or a dynamic binding can also
// answer directly. A missing product may force a previous definition.
fn ready_root(h: Heap&, args: const Value[:], view: Value = js_hole(), proxy_row: u32 = 4294967295) -> Value {
    let k .= h.intrinsic_keys; let r .= k.registry;
    if args.len != 5 || !args[1].is_string() || !args[2].is_number() { return js_hole(); }
    let tables = args[0]; let name = args[1];
    let kw = name.sid();
    let idx = (kw ^ (kw >> 9)) & (root_sites_len - 1);
    if !view.is_object() && h.root_sites.len == root_sites_len && h.fault == Fault.None && tables.is_object() {
        let site .= h.root_sites[idx];
        if site.epoch == h.resolution.root_epoch && site.key == kw && site.proxy == no_row() && site.view == tables.id() &&
            site.synced >= args[2].num() &&
            (args[3].is_null() || site.unit < 0 || (args[4].is_number() && dense_slot(h, object(site.tables4), site.unit) == args[4])) {
            return site.value;
        }
    }
    let overlays = dense_slot(h, tables, 1);
    let installing = dense_slot(h, tables, 2);
    if !is_collection(h, overlays, collection::Map) ||
        !builtin_slot(h, data_slot(h, overlays, k.has), Builtin.MapPrototypeHas) { return js_hole(); }
    if find_entry(h, overlays.id(), name, entry_hash(h, name)) >= 0 {
        return if view.is_object() { cached_mapping(h, overlays, name) } else { js_hole() };
    }
    if !installing.is_object() || node(h, installing.id()).kind != node_kind::Array || node(h, installing.id()).length != 0 ||
        !builtin_slot(h, data_slot(h, installing, r.at), Builtin.ArrayPrototypeAt) { return js_hole(); }
    let synced_map = dense_slot(h, tables, 3);
    let synced = cached_mapping(h, synced_map, name);
    if !synced.is_number() || !(synced.num() >= args[2].num()) { return js_hole(); }
    let rows_map = dense_slot(h, tables, 0);
    let row = cached_mapping(h, rows_map, name);
    if !row.is_object() || node(h, row.id()).kind != node_kind::Object { return js_hole(); }
    let bundle = data_slot(h, row, r.bundle);
    if bundle.is_hole() { return js_hole(); }
    var owner = row;
    var frontier_min: f64 = -1.0;
    if truthy(h, bundle) {
        if !view.is_object() || !bundle.is_object() || data_slot(h, row, r.unit) != number(-1) { return js_hole(); }
        // Bundles go through declarationSlot and ensureName, which
        // calls slots.has even when the name is already synchronized.
        if !builtin_slot(h, data_slot(h, rows_map, k.has), Builtin.MapPrototypeHas) { return js_hole(); }
        // Group bindings do not wind back across a declaration frontier.
        // For all others the initializer may need an earlier declaration.
        let group = data_slot(h, bundle, r.group);
        if group.is_hole() { return js_hole(); }
        if group != boolean(true) {
            let order = data_slot(h, bundle, r.order);
            let frontier = data_slot(h, view, r.frontier);
            if !order.is_number() || !frontier.is_number() || !(order.num() <= frontier.num()) { return js_hole(); }
            // Reserve the negative sentinel for entries without a frontier.
            if order.num() < 0 { return js_hole(); }
            frontier_min = order.num();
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
    let tables4 = dense_slot(h, tables, 4);
    var unit_i: i32 = -1;
    var cacheable_unit = true;
    // The first traced read must execute noteRead, including its write.
    if unit.num() >= 0 {
        let u = number_index(unit);
        if !args[3].is_null() {
            if u < 0 || !args[4].is_number() || dense_slot(h, tables4, u) != args[4] { return js_hole(); }
        }
        if u >= 0 && u < 2147483647 { unit_i = u as i32; } else { cacheable_unit = false; }
    }
    var result = row;
    var products = js_hole();
    if view.is_object() {
        if owner == row { result = data_slot(h, row, r.result); }
        else {
            products = data_slot(h, bundle, r.products);
            if !is_collection(h, products, collection::Map) ||
                !builtin_slot(h, data_slot(h, products, k.has), Builtin.MapPrototypeHas) { return js_hole(); }
            result = cached_mapping(h, products, name);
        }
        if result.is_hole() { return js_hole(); }
    }
    if cacheable_unit && h.root_sites.len == root_sites_len && compiler_watches_fit(h) && h.fault == Fault.None && tables4.is_object() &&
        watch_proto(h, tables.id()) && watch_proto(h, overlays.id()) && watch_proto(h, installing.id()) &&
        watch_proto(h, synced_map.id()) && watch_proto(h, rows_map.id()) && watch_proto(h, row.id()) &&
        watch_proto(h, owner.id()) && watch_proto(h, map_prototype_row()) && watch_proto(h, array_prototype_row()) &&
        (!products.is_object() || watch_proto(h, products.id())) {
        if view.is_object() && proxy_row != no_row() {
            cache_root_view(h, view);
            h.root_sites[idx] = RootSite {
                value: result, synced: synced.num(), frontier_min: frontier_min, epoch: h.resolution.root_epoch,
                proxy: proxy_row, key: kw, tables4: tables4.id(), view: view.id(), unit: unit_i };
        } else if !view.is_object() {
            h.root_sites[idx] = RootSite {
                value: result, synced: synced.num(), frontier_min: -1.0, epoch: h.resolution.root_epoch,
                proxy: no_row(), key: kw, tables4: tables4.id(), view: tables.id(), unit: unit_i };
        }
    }
    return result;
}

// A read of the registry's own demand proxy may avoid the trap frame and
// force() call when both are effect-free. An own target property can impose
// a proxy invariant. A substituted handler, missing field, changed view,
// first traced read or accessor always runs ordinary [[Get]].
fn root_proxy_value(job: Job&, proxy: Value, name: Value) -> Value {
    let h .= job_view(job).heap; let k .= h.intrinsic_keys; let r .= k.registry;
    if !name.is_string() || !k.table.is_object() || h.fault != Fault.None ||
        job.frames.len + 16 >= h.limits.frames || job.locals.len + job.operands.len + 1024 >= h.limits.stack { return js_hole(); }
    // Revocation leaves the target and handler in place. Neither a hit
    // nor a fresh lookup may bypass the ordinary proxy TypeError.
    if node(h, proxy.id()).initialized() { return js_hole(); }
    if h.root_sites.len == root_sites_len {
        let kw = name.sid();
        let site .= h.root_sites[(kw ^ (kw >> 9)) & (root_sites_len - 1)];
        if site.epoch == h.resolution.root_epoch && site.key == kw && site.proxy == proxy.id() {
            let view = object(site.view);
            let rv .= h.resolution.root_view;
            if view_slot(h, view, rv.overlay, r.overlay) == boolean(false) {
                let cursor = view_slot(h, view, rv.cursor, r.cursor);
                if cursor.is_number() && site.synced >= cursor.num() {
                    var ok = true;
                    if site.frontier_min >= 0 {
                        let frontier = view_slot(h, view, rv.frontier, r.frontier);
                        if !frontier.is_number() || !(site.frontier_min <= frontier.num()) { ok = false; }
                    }
                    // force reads both arguments even for an untraced unit.
                    let reads = view_slot(h, view, rv.reads, r.reads);
                    let epoch = view_slot(h, view, rv.epoch, r.epoch);
                    if reads.is_hole() || epoch.is_hole() { ok = false; }
                    if site.unit >= 0 && !reads.is_null() &&
                        (!epoch.is_number() || dense_slot(h, object(site.tables4), site.unit) != epoch) { ok = false; }
                    if ok { return site.value; }
                }
            }
        }
    }
    let roots = field_value(h, k.table, k.fields.root_proxy);
    if dense_slot(h, roots, 0) != proxy { return js_hole(); }
    let target = node(h, proxy.id()).value;
    if !target.is_object() || node(h, target.id()).kind != node_kind::Object ||
        node(h, target.id()).key_count() != 0 { return js_hole(); }
    let handler = node(h, proxy.id()).namespace_value;
    if !handler.is_object() || node(h, handler.id()).kind != node_kind::Object ||
        data_slot(h, handler, k.get) != dense_slot(h, roots, 1) { return js_hole(); }
    let view = dense_slot(h, roots, 3);
    if !view.is_object() || data_slot(h, view, r.overlay) != boolean(false) { return js_hole(); }
    let watched_proxy = watch_proto(h, k.table.id()) && watch_proto(h, roots.id()) &&
        watch_proto(h, proxy.id()) && watch_proto(h, target.id()) && watch_proto(h, handler.id());
    let args = [dense_slot(h, roots, 2), name, data_slot(h, view, r.cursor),
        data_slot(h, view, r.reads), data_slot(h, view, r.epoch)];
    if args[3].is_hole() || args[4].is_hole() { return js_hole(); }
    return ready_root(h, args, view, if watched_proxy { proxy.id() } else { no_row() });
}

// Exactly the JS selector cache hit: demanded.get(protocol)?.get(native)
// ?.has(typeName). A miss executes the original declarationDemand so a
// newly registered or pending extension can run before dispatch.
fn completed_demand(h: Heap&, entries: Value, protocol: Value, native: Value, type_name: Value) -> bool {
    var selectors = js_hole(); var types = js_hole();
    return completed_demand(h, entries, protocol, native, type_name, selectors, types);
}
fn completed_demand(h: Heap&, entries: Value, protocol: Value, native: Value, type_name: Value, selectors: Value&, types: Value&) -> bool {
    if !protocol.is_string() || !native.is_string() || type_name.is_hole() { return false; }
    selectors = cached_mapping(h, entries, protocol);
    types = cached_mapping(h, selectors, native);
    return is_collection(h, types, collection::Set) &&
        ordinary_set_has(h, types) &&
        find_entry(h, types.id(), type_name, entry_hash(h, type_name)) >= 0;
}

// Object proofs require an inherited constructor. A shape fixes its
// absence on the receiver, and data_slot watches the inherited path.
// A primitive instead depends on its exact wrapper prototype's own slot.
inline fn completion_index(h: const Heap&, receiver: Value, key: CompletedDemandSite&) -> i64 {
    if receiver.is_object() {
        let n .= node(h, receiver.id());
        if n.kind != node_kind::Object || n.initialized() || n.indexed() { return -1; }
        key.shape = n.shape_id(); key.parent = parent_tag(h, n);
        if key.parent == no_row() { return -1; }
    } else if receiver.is_number() || receiver.is_string() {
        key.primitive = primitive_prototype(receiver).id();
    } else { return -1; }
    return proto_index(key.shape, key.parent ^ key.primitive, key.protocol) & (protocol_blocks - 1);
}
inline fn completion_ready(h: const Heap&) -> bool {
    return h.name_sites.len == protocol_blocks && h.fault == Fault.None && unlimited_application(h) &&
        compiler_watches_fit(h) && h.proto_sites.len == proto_sites_len && h.lexical_misses.len == lexical_misses_len &&
        h.shape_sites_cache.len == shape_sites && h.dictionary_sites.len == shape_sites;
}
fn repeated_demand(job: Job&, protocol: Value, receiver: Value, gate: u32) -> bool {
    let h .= job.heap;
    // Admission is all-or-nothing. clear_lookup_indexes drops the
    // generation with the tables. Limits and faults can change in place.
    if h.resolution.completed_end == 0 || !completion_ready(h) { return false; }
    var key = CompletedDemandSite { protocol: protocol.sid() };
    let i = completion_index(h, receiver, key);
    if i < 0 { return false; }
    let hit .= h.name_sites[i].done;
    return hit.epoch == h.resolution.completed_epoch && hit.protocol == key.protocol && hit.gate == gate &&
        hit.parent == key.parent && hit.shape == key.shape && hit.primitive == key.primitive &&
        !lexical_entry(job, h.intrinsic_keys.registry.array).found;
}
fn publish_demand(h: Heap&, protocol: Value, receiver: Value, gate: u32, registry: Value, entries: Value, selectors: Value, types: Value) -> u32 {
    if !completion_ready(h) { return 0; }
    let k .= h.intrinsic_keys;
    var key = CompletedDemandSite { protocol: protocol.sid(), gate: gate };
    let i = completion_index(h, receiver, key);
    if i < 0 || receiver.is_object() && find_own(h, receiver.id(), k.registry.ctor).found { return 0; }
    // Cover own reads, the dense registry pair, collection contents and
    // the live prototype shortcuts in plain_collection. Inherited reads
    // already participate in bump_proto_epoch, including WeakMap.get.
    let rows = [gate, k.table.id(), registry.id(), k.registry.names.id(), h.global.id(), array_constructor_row() as u32,
        entries.id(), selectors.id(), types.id(), map_prototype_row() as u32, set_prototype_row() as u32];
    for row in rows { watch_completed(h, row); }
    if key.primitive != no_row() { watch_completed(h, key.primitive); }
    if h.resolution.completed_epoch == 0 { h.resolution.completed_epoch = 1; }
    key.epoch = h.resolution.completed_epoch;
    h.name_sites[i].done = key;
    return key.epoch;
}
fn known_selector(job: Job&, protocol: Value, receiver: Value, gate: u32, completed: u32&) -> bool {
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
        lexical_entry(job, r.array).found { return false; }
    let array_ctor = field_value(h, h.global, k.fields.global_array);
    if !builtin_slot(h, field_value(h, array_ctor, k.fields.array_is_array), Builtin.ArrayIsArray) { return false; }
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
    let entries = dense_slot(h, registry, 1);
    var selectors = js_hole(); var types = js_hole();
    if !completed_demand(h, entries, protocol, tag, type_name, selectors, types) { return false; }
    if array_ctor == object(array_constructor_row()) && node(h, ctor.id()).kind != node_kind::Keyword &&
        (type_name.is_string() || type_name.is_undefined()) {
        completed = publish_demand(h, protocol, receiver, gate, registry, entries, selectors, types);
    }
    return true;
}
