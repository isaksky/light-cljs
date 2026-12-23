import std;
import .vm;
import .application;
import .application_fork;
import .snapshot;
import .templates;
import .session_common;
import .source_vm;
import .compiler_intrinsics;
import .compiler_registry;
import .compiler_fields;
import .compiler_vector;
import .compiler_hash;
import .collections;
import .realm;
import .regexp_object;
import .descriptor_import;
import .reclaim;

namespace s = source;

fn collection_for(h: s::Heap&, flavor: i64) -> s::Value {
    return s::new_collection(h, flavor, s::object(s::collection_prototype_row(flavor)));
}
fn child(h: s::Heap&, parent: s::Value) -> s::Value {
    return s::allocate(h, s::Node { kind: node_kind::Object }.with_parent(s::compact_link(parent)));
}
fn probe(j: s::Job&, receiver: s::Value, key: s::Value, want: s::Value, op: s::Intrinsic = s::Intrinsic.Builtin) {
    var ordinary = true;
    assert(s::known_method_plan(j, op, receiver, key, 2, ordinary) == want);
    assert(!ordinary && j.heap.fault == s::Fault.None);
}
// At the largest admitted node limit the spare threshold exceeds 1 MiB.
// Reconstruct the prior grant from the unchanged tables and 2048 names.
fn admission(code: s::Code&) {
    var h = s::Heap { code: code, limits: application::limits(536870912, 1048576) };
    assert(s::initialize(h));
    let base = retained(h);
    application::enable_caches(h, 2097152);
    assert(h.resolution.watch_words == 131072);
    let unchanged = bytes_of(h.demand_sites).len + bytes_of(h.shape_sites_cache).len + bytes_of(h.proto_sites).len +
        bytes_of(h.method_sites).len + bytes_of(h.lexical_misses).len + bytes_of(h.root_sites).len +
        bytes_of(h.transition_cache).len + bytes_of(h.dictionary_sites).len + bytes_of(h.initializers).len + bytes_of(h.field_cache).len;
    let fixed = unchanged + 2048 * 8;
    assert(retained(h) == base + fixed);
    let grant = fixed + 1048576;
    s::clear_lookup_indexes(h);
    application::enable_caches(h, grant - 1);
    assert(retained(h) == base && h.name_sites.len == 0 && h.resolution.watch_words == 0);
    application::enable_caches(h, grant);
    assert(h.name_sites.len == s::protocol_blocks && bytes_of(h.name_sites).len == 16384);
    assert(s::watch_proto(h, 8388607) && retained(h) == base + grant);
}
// Give all four paths one selector but distinct work after demand.
fn clients(j: s::Job&, receiver: s::Value, keyword: s::Value, key: s::Value, ok: bool) {
    let miss = s::js_hole();
    assert(s::direct_lookup(j, [receiver, keyword]) == (if ok { s::number(11) } else { miss }));
    assert(s::direct_hash(j, receiver, true) == (if ok { s::number(17) } else { miss }));
    assert(s::sequence_result(j, s::Intrinsic.Seq, receiver) == (if ok { receiver } else { miss }));
    assert(s::protocol_test(j, s::Intrinsic.Satisfies, [key, receiver]) == (if ok { s::boolean(true) } else { miss }));
    assert(j.heap.fault == s::Fault.None);
}
fn exercise(code: s::Code&, metered: bool) {
    var h = s::Heap { code: code, limits: application::limits(67108864, 1048576) };
    assert(s::initialize(h));
    let host = s::closure(h, 0, []);
    let table = s::allocate(h, s::Node { kind: node_kind::Object });
    let gate = collection_for(h, collection::Set);
    let entries = collection_for(h, collection::Map);
    let selectors = collection_for(h, collection::Map);
    let types = collection_for(h, collection::Set);
    let names = collection_for(h, collection::WeakMap);
    let registry = s::new_array(h, [host, entries]);
    assert(s::install_field(h, table, "registry", registry) && s::install_field(h, table, "typeNames", names));
    assert(s::install_field(h, table, "demandHost", host) && s::install_field(h, table, "extended", gate));
    let key = s::allocate(h, s::Node { kind: node_kind::Object });
    let hooks = s::allocate(h, s::Node { kind: node_kind::Object });
    let paths = s::allocate(h, s::Node { kind: node_kind::Object });
    let lookup_names = collection_for(h, collection::Map);
    let owned = s::new_array(h, []);
    assert(s::set_element(h, owned, runtime_class::ArrayMap, s::boolean(true)));
    assert(s::install_field(h, table, "owned", owned) && s::install_field(h, table, "methodNames", lookup_names));
    assert(s::install_field(h, table, "slotFirst", paths) && s::install_field(h, table, "operationPaths", paths));
    assert(s::install_field(h, paths, "on", s::boolean(false)) && s::install_field(h, paths, "get", host));
    assert(s::install_field(h, table, "protocolHooks", hooks));
    assert(s::install_field(h, hooks, "programMethod", host) && s::install_field(h, hooks, "implements", host) &&
        s::install_field(h, hooks, "builtin", host));
    assert(s::install_field(h, table, "hashTest", key) && s::install_field(h, table, "lookupKey", key));
    assert(s::install_field(h, table, "seqKey", key) && s::install_field(h, table, "hashKey", key));
    assert(s::install_field(h, table, "getPath", host) && s::install_field(h, table, "arrayMap2", host));
    assert(s::install_field(h, table, "selfSeqSlot", host) && s::install_field(h, table, "mapHash", host));
    assert(s::install_field(h, table, "builtin", host) && s::install_field(h, table, "implementsHook", host));
    assert(s::install_field(h, table, "extendedMethod", host));
    s::install_intrinsics(h, table);
    let k .= h.intrinsic_keys;
    let name = s::key_named(h, "IProbe"); let tag = k.registry.object_type;
    let a = s::key_named(h, "A"); let b = s::key_named(h, "B");
    let parent = s::allocate(h, s::Node { kind: node_kind::Object });
    let receiver = child(h, parent);
    let ctor = s::object(s::object_constructor_row());
    let method = s::key_named(h, "cljs$probe"); let bits = s::key_named(h, "cljs$mask");
    let mask = s::new_array(h, [bits, s::number(1)]);
    let info = s::allocate(h, s::Node { kind: node_kind::Object });
    let slots = s::allocate(h, s::Node { kind: node_kind::Object });
    assert(s::put(h, parent, method, host) && s::put(h, parent, bits, s::number(1)));
    assert(s::put(h, info, k.mask, mask) && s::put(h, key, k.info, info));
    assert(s::put(h, key, k.demand, name) && s::put(h, key, k.slots, slots) && s::put_element(h, slots.id(), 2, method));
    assert(s::put_element(h, slots.id(), 1, method) && s::put(h, info, k.hashing.protocol_name, name));
    assert(s::put(h, key, k.mask, bits) && s::put(h, key, k.bit, s::number(1)) && s::put(h, key, k.key, a));
    assert(s::put_entry(h, lookup_names.id(), a, name));
    let keyword = s::allocate(h, s::Node { kind: node_kind::Object });
    assert(s::put(h, keyword, k.kind, s::number(runtime_class::Keyword)) && s::put(h, keyword, k.fqn, a));
    assert(s::put(h, parent, k.kind, s::number(runtime_class::ArrayMap)) && s::put(h, parent, k.vectors.stored, s::number(17)));
    assert(s::put(h, parent, k.array, s::new_array(h, [keyword, s::number(11)])));
    // Distinct string rows at all four collection comparisons.
    assert(s::put_entry(h, gate.id(), s::text(h, "IProbe"), s::js_undefined()));
    assert(s::put_entry(h, entries.id(), s::text(h, "IProbe"), selectors));
    assert(s::put_entry(h, selectors.id(), s::text(h, "object"), types));
    assert(s::put_entry(h, types.id(), s::text(h, "A"), s::js_undefined()));
    assert(s::put_entry(h, names.id(), ctor, a));
    if metered { h.limits.work = h.work + 100000; }
    application::enable_caches(h, 1048576);
    var j = s::Job { heap: h };
    let work = h.work;
    probe(j, receiver, key, host);
    if metered {
        let cost = h.work - work;
        assert(cost > 0 && h.name_sites.len == 0);
        h.limits.work = h.work + cost - 1;
        var ordinary = false;
        s::known_method_plan(j, s::Intrinsic.Builtin, receiver, key, 2, ordinary);
        assert(h.fault == s::Fault.WorkLimit && h.resolution.completed_epoch == 0);
        return;
    }
    assert(bytes_of(h.name_sites).len == 16384);
    let slot = s::method_index(method_op::Builtin, key.id(), 2, 0, parent.id());
    var proof = s::CompletedDemandSite { protocol: name.sid() };
    let i = s::completion_index(h, receiver, proof);
    assert(h.resolution.completed_epoch != 0 && h.name_sites[i].done.epoch == h.resolution.completed_epoch);
    assert(h.method_sites[slot].epoch == 0 && h.work == work);
    let method_slot = slot & (s::protocol_blocks - 1);
    assert(h.name_sites[method_slot].method.epoch == h.resolution.completed_epoch);
    let spelling = (method.sid() >> 3) & (s::protocol_blocks - 1);
    let lane = method.sid() & 7;
    h.name_sites[spelling].names[lane] = s::NameSite {};
    // A sibling should hit without consulting the spelling or selector.
    h.name_sites[i].done = s::CompletedDemandSite {};
    probe(j, child(h, parent), key, host);
    assert(h.name_sites[spelling].names[lane].text == s::no_row() && h.name_sites[i].done.epoch == 0);
    assert(s::no_demand(j, name, receiver));
    // A real hit leaves the outer Map hint cold even at the last unit.
    let pos = s::shape_index(name.sid(), entries.id());
    h.dictionary_sites[pos] = s::no_row();
    let bytes = retained(h); h.work = h.limits.work;
    probe(j, receiver, key, host);
    assert(s::no_demand(j, name, receiver));
    assert(h.work == h.limits.work && retained(h) == bytes && h.dictionary_sites[pos] == s::no_row());
    h.work = work;
    let miss = s::js_hole();
    var gate_row: u32 = 0;
    assert(s::demand_absent(j, name, receiver, gate_row) && gate_row == s::no_row());
    assert(s::repeated_demand(j, name, child(h, parent), gate.id()));
    // A bucket address alone never grants a method. Exercise every tag
    // while holding the address fixed and a real method in the bucket.
    assert(s::completed_method(j, slot, method_op::Builtin, key.id(), 2, 0, parent.id()) == host);
    assert(s::completed_method(j, slot, method_op::Extended, key.id(), 2, 0, parent.id()).is_hole());
    assert(s::completed_method(j, slot, method_op::Builtin, slots.id(), 2, 0, parent.id()).is_hole());
    assert(s::completed_method(j, slot, method_op::Builtin, key.id(), 1, 0, parent.id()).is_hole());
    assert(s::completed_method(j, slot, method_op::Builtin, key.id(), 2, 1, parent.id()).is_hole());
    assert(s::completed_method(j, slot, method_op::Builtin, key.id(), 2, 0, ctor.id()).is_hole());
    let words = h.resolution.watch_words;
    h.resolution.watch_words = 0;
    assert(!s::repeated_demand(j, name, receiver, gate.id()));
    assert(s::completed_method(j, slot, method_op::Builtin, key.id(), 2, 0, parent.id()).is_hole());
    h.resolution.watch_words = words;
    let steps = h.limits.steps;
    h.limits.steps = 1000;
    assert(!s::repeated_demand(j, name, receiver, gate.id()));
    assert(s::completed_method(j, slot, method_op::Builtin, key.id(), 2, 0, parent.id()).is_hole());
    h.limits.steps = steps;
    h.fault = s::Fault.WorkLimit;
    assert(!s::repeated_demand(j, name, receiver, gate.id()));
    assert(s::completed_method(j, slot, method_op::Builtin, key.id(), 2, 0, parent.id()).is_hole());
    h.fault = s::Fault.None;
    s::reset_completed(h);
    clients(j, receiver, keyword, key, true);
    assert(s::repeated_demand(j, name, receiver, gate.id()));
    let lookup = s::method_index(method_op::DirectLookup, key.id(), 2, 0, parent.id());
    assert(h.method_sites[lookup].op != method_op::DirectLookup);
    let direct = lookup & (s::protocol_blocks - 1);
    let eleven = s::number(11);
    assert(s::direct_lookup(j, [receiver, keyword]) == eleven);
    assert(h.name_sites[direct].method.op == method_op::DirectLookup);
    assert(h.name_sites[direct].method.epoch == h.resolution.completed_epoch);
    // Evict the proof of membership alone. Changing the array value
    // leaves method selection intact. Neither the answer nor the array
    // is retained in the method certificate.
    h.name_sites[i].done = s::CompletedDemandSite {};
    h.name_sites[spelling].names[lane] = s::NameSite {};
    let values = s::data_slot(h, receiver, k.array);
    assert(s::set_element(h, values, 1, s::number(22)));
    assert(s::direct_lookup(j, [receiver, keyword]) == s::number(22));
    assert(h.name_sites[i].done.epoch == 0 && h.name_sites[spelling].names[lane].text == s::no_row());
    assert(s::set_element(h, values, 1, eleven));
    assert(s::direct_lookup(j, [receiver, keyword, eleven]).is_hole());
    // The two distinct key fields and the method-name Map must all
    // remain live even when the receiver is unchanged.
    assert(s::put(h, key, k.bit, s::number(2)));
    assert(s::direct_lookup(j, [receiver, keyword]).is_hole());
    assert(s::put(h, key, k.bit, s::number(1)));
    assert(s::direct_lookup(j, [receiver, keyword]) == eleven);
    assert(s::put(h, key, k.key, b) && s::direct_lookup(j, [receiver, keyword]).is_hole());
    assert(s::put(h, key, k.key, a) && s::direct_lookup(j, [receiver, keyword]) == eleven);
    assert(s::put_entry(h, lookup_names.id(), a, s::js_undefined()));
    assert(s::direct_lookup(j, [receiver, keyword]).is_hole());
    assert(s::put_entry(h, lookup_names.id(), a, name) && s::direct_lookup(j, [receiver, keyword]) == eleven);
    assert(s::put_element(h, slots.id(), 2, bits) && s::direct_lookup(j, [receiver, keyword]).is_hole());
    assert(s::put_element(h, slots.id(), 2, method) && s::direct_lookup(j, [receiver, keyword]) == eleven);
    let local = child(h, parent);
    assert(s::put(h, local, bits, s::number(1)) && s::direct_lookup(j, [local, keyword]) == eleven);
    assert(s::put(h, local, bits, s::number(0)) && s::direct_lookup(j, [local, keyword]).is_hole());
    assert(s::clear_entries(h, types.id()));
    clients(j, receiver, keyword, key, false);
    assert(s::put_entry(h, types.id(), a, s::js_undefined()));
    clients(j, receiver, keyword, key, true);
    var sibling = s::Job { heap: h };
    s::declare_lexical(sibling, k.registry.array, s::allocate(h, s::Node { kind: node_kind::Binding }), true);
    probe(sibling, receiver, key, miss);
    clients(sibling, receiver, keyword, key, false);
    probe(j, receiver, key, host);
    // A cleared gate yields a real absence plan. Reinsertion must retire
    // it and run demand again before the inherited method can be used.
    assert(s::clear_entries(h, gate.id()));
    assert(s::known_method(j, s::Intrinsic.Builtin, [receiver, key, s::number(2)]) == host);
    assert(h.method_sites[slot].epoch == h.resolution.proto_epoch);
    assert(s::put_entry(h, names.id(), ctor, b) && s::put_entry(h, gate.id(), name, s::js_undefined()));
    probe(j, receiver, key, miss);
    assert(s::put_entry(h, names.id(), ctor, a));
    probe(j, receiver, key, host);
    let empty = collection_for(h, collection::Map); let none = collection_for(h, collection::Set);
    for pair in [[names, ctor, b, a], [entries, name, empty, selectors], [selectors, tag, none, types]] {
        let proto = h.resolution.proto_epoch;
        assert(s::put_entry(h, pair[0].id(), pair[1], pair[2]) && h.resolution.proto_epoch == proto);
        probe(j, receiver, key, miss);
        assert(s::put_entry(h, pair[0].id(), pair[1], pair[3]));
        probe(j, receiver, key, host);
    }
    for pair in [[types, a, s::js_undefined()], [selectors, tag, types], [entries, name, selectors]] {
        assert(s::clear_entries(h, pair[0].id()));
        probe(j, receiver, key, miss);
        assert(s::put_entry(h, pair[0].id(), pair[1], pair[2]));
        probe(j, receiver, key, host);
    }
    s::remove_entry(h, names.id(), 0);
    probe(j, receiver, key, miss);
    assert(s::put_entry(h, types.id(), s::js_undefined(), s::js_undefined()));
    probe(j, receiver, key, host);
    assert(s::put_entry(h, names.id(), ctor, b));
    probe(j, receiver, key, miss);
    assert(s::put_entry(h, names.id(), ctor, a));
    probe(j, receiver, key, host);
    assert(s::set_element(h, registry, 0, ctor));
    probe(j, receiver, key, miss);
    assert(s::set_element(h, registry, 0, host));
    probe(j, receiver, key, host);
    assert(s::set_element(h, registry, 1, empty));
    probe(j, receiver, key, miss);
    assert(s::set_element(h, registry, 1, entries));
    probe(j, receiver, key, host);
    assert(s::put(h, table, k.registry.demand, ctor));
    probe(j, receiver, key, miss);
    assert(s::put(h, table, k.registry.demand, host));
    probe(j, receiver, key, host);
    for pair in [[s::object(s::map_prototype_row()), k.get], [s::object(s::weak_map_prototype_row()), k.get],
        [s::object(s::set_prototype_row()), k.has], [s::object(s::array_constructor_row()), k.registry.is_array]] {
        let original = s::find_own(h, pair[0].id(), pair[1]).value;
        assert(s::put(h, pair[0], pair[1], host));
        probe(j, receiver, key, miss);
        assert(s::put(h, pair[0], pair[1], original));
        probe(j, receiver, key, host);
    }
    // Both Maps can alias. A setter-only shadow must force fallback.
    assert(s::put_entry(h, entries.id(), tag, types) && s::put_entry(h, entries.id(), name, entries));
    probe(j, receiver, key, host);
    assert(s::define_own(h, entries.id(), k.get, host, s::attrs_accessor(), half::Setter));
    probe(j, receiver, key, miss);
    assert(s::delete_own(h, entries.id(), k.get));
    probe(j, receiver, key, host);
    assert(s::put_entry(h, entries.id(), tag, none));
    probe(j, receiver, key, miss);
    assert(s::put_entry(h, entries.id(), name, selectors));
    probe(j, receiver, key, host);
    // Descriptor and arity edits, inherited results and current .call.
    assert(s::put_element(h, slots.id(), 2, bits));
    probe(j, receiver, key, s::number(1), s::Intrinsic.KeyMethod);
    probe(j, receiver, key, miss);
    assert(s::put_element(h, slots.id(), 2, method));
    probe(j, receiver, key, host);
    assert(s::put(h, parent, method, ctor));
    probe(j, receiver, key, ctor);
    assert(s::put(h, parent, method, host));
    probe(j, receiver, key, host);
    assert(s::materialize_function(h, host.id()));
    assert(s::direct_lookup(j, [receiver, keyword]) == eleven);
    assert(s::put(h, host, k.call_key, ctor));
    assert(s::direct_lookup(j, [receiver, keyword]).is_hole());
    assert(s::known_ordinary_method(j, s::Intrinsic.Builtin, receiver, key, 2).is_hole());
    assert(s::delete_own(h, host.id(), k.call_key));
    assert(s::known_ordinary_method(j, s::Intrinsic.Builtin, receiver, key, 2) == host);
    let own = child(h, parent);
    assert(s::put(h, own, method, host));
    probe(j, own, key, host);
    assert(s::put(h, own, method, ctor));
    probe(j, own, key, ctor);
    let twin = child(h, parent);
    assert(s::put_entry(h, names.id(), host, b));
    assert(s::put(h, twin, k.registry.ctor, ctor));
    probe(j, twin, key, host);
    assert(!s::repeated_demand(j, name, twin, gate.id()));
    assert(s::put(h, twin, k.registry.ctor, host));
    probe(j, twin, key, miss);
    // A missing or primitive constructor cannot borrow a previous proof
    // even when undefined is in the type Set.
    assert(s::put(h, parent, k.registry.ctor, s::js_undefined()));
    assert(!s::no_demand(j, name, receiver));
    assert(s::put(h, parent, k.registry.ctor, ctor));
    assert(s::no_demand(j, name, receiver));
    let orphan = child(h, s::js_null());
    assert(!s::no_demand(j, name, orphan));
    let num = s::number(7);
    let proto = s::primitive_prototype(num);
    let num_ctor = s::find_own(h, proto.id(), k.registry.ctor).value;
    assert(s::put_entry(h, names.id(), num_ctor, a) && s::put_entry(h, selectors.id(), k.descriptors.number_tag, types));
    assert(s::no_demand(j, name, num) && s::repeated_demand(j, name, s::number(8), gate.id()));
    assert(!s::no_demand(j, name, a) && !s::no_demand(j, name, s::boolean(true)));
    assert(s::put(h, proto, k.registry.ctor, host) && !s::no_demand(j, name, num));
    assert(s::put(h, proto, k.registry.ctor, num_ctor) && s::no_demand(j, name, num));
    assert(s::put_entry(h, selectors.id(), k.descriptors.string_tag, types));
    assert(s::no_demand(j, name, a) && s::repeated_demand(j, name, b, gate.id()));
    assert(s::put_entry(h, selectors.id(), k.descriptors.number_tag, none));
    assert(s::no_demand(j, name, a) && !s::no_demand(j, name, num));
    for side in [half::Getter, half::Setter] {
        assert(s::define_own(h, parent.id(), k.registry.ctor, host, s::attrs_accessor(), side));
        probe(j, receiver, key, miss);
        assert(s::delete_own(h, parent.id(), k.registry.ctor));
        probe(j, receiver, key, host);
    }
    assert(s::set_prototype(h, receiver.id(), s::js_null()));
    probe(j, receiver, key, miss);
    assert(s::set_prototype(h, receiver.id(), parent));
    probe(j, receiver, key, host, s::Intrinsic.Extended);
    let local_mask = child(h, parent);
    assert(s::put(h, local_mask, bits, s::number(1)));
    probe(j, local_mask, key, host, s::Intrinsic.Extended);
    assert(s::put(h, local_mask, bits, s::number(0)));
    probe(j, local_mask, key, miss, s::Intrinsic.Extended);
    // Cover the mask alias path as well as normal indexed stores.
    probe(j, receiver, key, host, s::Intrinsic.Extended);
    assert(s::expand_descriptor(h, mask.id(), 2, a, s::js_null(), s::js_null()));
    probe(j, receiver, key, miss, s::Intrinsic.Extended);
    assert(s::set_element(h, mask, 1, s::number(1)));
    probe(j, receiver, key, host, s::Intrinsic.Extended);
    assert(s::set_element(h, mask, 1, s::number(2)));
    probe(j, receiver, key, miss, s::Intrinsic.Extended);
    assert(s::set_element(h, mask, 1, s::number(1)));
    probe(j, receiver, key, host, s::Intrinsic.Extended);
    // A bulk stack write to the registry must retire the proof.
    assert(s::expand_descriptor(h, registry.id(), 2, a, s::js_null(), s::js_null()));
    probe(j, receiver, key, miss, s::Intrinsic.Extended);
    assert(s::set_element(h, registry, 1, entries));
    probe(j, receiver, key, host);
    assert(s::put(h, key, k.slots, parent));
    probe(j, receiver, key, miss);
    assert(s::put(h, key, k.slots, slots));
    probe(j, receiver, key, host);
    // A change to the protocol can invalidate the selector without
    // removing the method, changing the receiver or clearing either Map.
    assert(s::put_entry(h, gate.id(), b, s::js_undefined()));
    probe(j, receiver, key, host);
    assert(s::put(h, key, k.demand, b));
    probe(j, receiver, key, miss);
    assert(s::put(h, key, k.demand, name));
    probe(j, receiver, key, host);
    let before = h.resolution.completed_epoch;
    h.resolution.root_epoch = 4294967295;
    s::bump_root_epoch(h);
    assert(h.resolution.root_epoch == 1 && h.resolution.completed_epoch == before);
    assert(s::repeated_demand(j, name, receiver, gate.id()));
    let alias = types.id() + 128 * s::protocol_blocks;
    s::note_completed_write(h, alias);
    assert(h.resolution.completed_epoch == before);
    // Raise the watermark as a later publication would. The same
    // folded bit can now retire the proof, never authorize a hit.
    s::watch_completed(h, alias + 1);
    s::note_completed_write(h, alias);
    assert(h.resolution.completed_epoch != before);
    probe(j, receiver, key, host);
    h.resolution.completed_epoch = 4294967295;
    assert(s::put_entry(h, names.id(), ctor, b));
    assert(h.resolution.completed_epoch == 0 && h.resolution.completed_end == 0);
    assert(h.name_sites[i].done.epoch == 0 && h.name_sites[method_slot].method.epoch == 0);
    probe(j, receiver, key, miss);
    assert(s::put_entry(h, names.id(), ctor, a));
    probe(j, receiver, key, host);
    assert(s::start(j, host, []));
    let gone = s::allocate(h, s::Node { kind: node_kind::Object });
    let moving = s::allocate(h, s::Node { kind: node_kind::Object });
    assert(s::put_entry(h, names.id(), gone, b) && s::put_entry(h, names.id(), moving, a));
    assert(s::put(h, parent, k.registry.ctor, moving));
    probe(j, receiver, key, host);
    s::reclaim(j);
    assert(h.resolution.completed_epoch == 0 && h.resolution.completed_end == 0);
    assert(h.name_sites[i].done.epoch == 0 && h.name_sites[method_slot].method.epoch == 0);
    assert(s::find_own(h, parent.id(), k.registry.ctor).value == gone);
    probe(j, receiver, key, host);
    assert(s::put_entry(h, names.id(), gone, b));
    probe(j, receiver, key, miss);
    assert(s::retire(j));
    s::clear_lookup_indexes(h);
    assert(h.name_sites.len == 0 && h.resolution.completed_epoch == 0);
}

// Reenter the same leaf after an extension frontier clear and a method edit.
// The fallback is observable. No method invocation or result may be memoized.
fn recursive_dispatch() {
    let script = str("(() => {",
        "const p = {cljs$probe: () => 1}, v = Object.create(p);",
        "const slots = {}; slots[2] = 'cljs$probe'; const key = {slots, demand:'IProbe'};",
        "const typeNames = new WeakMap(); typeNames.set(Object,'A');",
        "const types = new Set(); types.add('A'); const inner = new Map(); inner.set('object',types);",
        "const outer = new Map(); outer.set('IProbe',inner); const extended = new Set(); extended.add('IProbe');",
        "let reads=0; function demandHost() {} function builtin(v,k,n) { v.constructor; return () => 2; }",
        "function f(n) { if(n===2) return f(1); if(!n) return builtin(v,key,2)();",
        "const a = f(0) + f(0); types.clear(); const b = f(0);",
        "types.add('A'); p.cljs$probe = () => 3; const c=f(0);",
        "Object.defineProperty(p,'constructor',{get(){reads++; return Object;}});",
        "return 10000*a + 1000*b + 100*c + 10*f(0) + reads; }",
        "const registry = [demandHost,outer];",
        "function interrupted(){try {return f(0)+f(0);} finally {registry.shift();}}",
        "function resume(){",
        "if(f(0)!==2) throw 'stale after shift'; registry.unshift(demandHost);",
        "if(f(0)!==1) throw 'cold'; registry.reverse();",
        "if(f(0)!==2) throw 'stale after reverse'; registry.reverse();",
        "if(f(0)!==1) throw 'cold'; registry.copyWithin(1,0,1);",
        "if(f(0)!==2) throw 'stale after copy'; registry[1]=outer;",
        "return f(2); }",
        "return {typeNames,extended,registry,demandHost,builtin,interrupted,run:resume}; })()");
    var code = s::Code {}; var reason: u8[>..] = [];
    assert(compile_source(code, script, reason) == 0);
    var h = s::Heap { code: code, limits: application::limits(67108864, 1048576) };
    assert(s::initialize(h));
    var init = s::Job { heap: h };
    assert(s::start(init, s::closure(h, 0, []), []) && s::run(init, -1) == tiny::Outcome.Complete);
    let table = init.result;
    assert(s::retire(init));
    s::install_intrinsics(h, table);
    application::enable_caches(h, 1048576);
    // Yield just after the first publication. The cancellation handler
    // mutates the watched array before another job resumes dispatch.
    var cut = s::Job { heap: h, inline_calls: true };
    assert(s::start(cut, s::binding(h, table, "interrupted"), []));
    while h.resolution.completed_end == 0 { assert(s::run(cut, 1) == tiny::Outcome.Yielded); }
    assert(s::cancel(cut) && s::run(cut, -1) == tiny::Outcome.Failed);
    assert(cut.fault == s::Fault.Cancelled && h.resolution.completed_end == 0 && s::retire(cut));
    var j = s::Job { heap: h, inline_calls: true };
    assert(s::start(j, s::binding(h, table, "run"), []));
    assert(s::run(j, -1) == tiny::Outcome.Complete && j.result == s::number(22321));
    assert(h.resolution.completed_epoch != 0 && s::retire(j));
}

// A real positive proof must not follow the same shape, parent, protocol
// and gate rows into another state. Exercise the idle fork collector too.
fn fork_demand(code: s::Code&) {
    let limit = 67108864;
    var h = s::Heap { code: code, limits: application::limits(limit, 1048576) };
    assert(s::initialize(h));
    let entry = s::closure(h, 0, []);
    let table = s::allocate(h, s::Node { kind: node_kind::Object });
    let gate = collection_for(h, collection::Set);
    let entries = collection_for(h, collection::Map);
    let names = collection_for(h, collection::WeakMap);
    let registry = s::new_array(h, [entry, entries]);
    assert(s::install_field(h, table, "registry", registry) && s::install_field(h, table, "typeNames", names));
    assert(s::install_field(h, table, "demandHost", entry) && s::install_field(h, table, "extended", gate));
    s::install_intrinsics(h, table);
    let name = s::key_named(h, "IFork");
    let other = s::key_named(h, "unresolved");
    let ctor = h.intrinsic_keys.registry.ctor;
    // Both Map reads share a row. The type Set is the extension gate.
    assert(s::put_entry(h, entries.id(), name, entries));
    assert(s::put_entry(h, entries.id(), h.intrinsic_keys.registry.object_type, gate));
    assert(s::put_entry(h, gate.id(), name, s::js_undefined()));
    assert(s::put_entry(h, names.id(), entry, other));
    let owner = s::allocate(h, s::Node { kind: node_kind::Object });
    let parent = child(h, owner);
    let get_key = h.intrinsic_keys.get;
    let weak_get = s::find_own(h, s::weak_map_prototype_row(), get_key).value;
    assert(s::put(h, parent, get_key, weak_get) && s::set_prototype(h, names.id(), parent));
    let receiver = child(h, parent);
    assert(s::put(h, receiver, other, entry));
    let shape = s::node(h, receiver.id()).shape_id();
    assert(shape != 0);
    var lex = s::js_undefined();
    var sites: s::TemplateSite[>..] = [];
    let roots = forks::bindings(entry, lex);
    let base = snapshot::heap_ends(h, roots);
    let floor = s::tops(h);
    application::enable_caches(h, 1048576);
    // The WeakMap run predates the floor. Only the second new key survives.
    let dead = child(h, s::js_null());
    let live = child(h, s::js_null());
    assert(s::put_entry(h, names.id(), dead, other) && s::put_entry(h, names.id(), live, name));
    assert(s::put(h, owner, ctor, live));
    var j = s::Job { heap: h };
    assert(s::no_demand(j, name, receiver) && s::repeated_demand(j, name, receiver, gate.id()));
    forks::collect(h, floor, entry, lex, sites);
    assert(h.resolution.completed_epoch == 0 && s::collection_size(s::node(h, names.id())) == 2);
    let moved = s::find_own(h, owner.id(), ctor).value;
    assert(moved == dead && s::no_demand(j, name, receiver));
    assert(s::put_entry(h, names.id(), moved, other) && !s::no_demand(j, name, receiver));
    var image: u8[>..] = [];
    assert(forks::encode(h, entry, lex, sites, base, limit, limit, image));
    assert(s::put_entry(h, names.id(), moved, name));
    assert(s::no_demand(j, name, receiver) && s::repeated_demand(j, name, receiver, gate.id()));
    let prior = h.identity;
    assert(forks::install(image, code, h, entry, lex, sites, base, limit));
    assert(h.identity != prior && h.resolution.completed_epoch == 0 && h.name_sites.len == 0);
    application::enable_caches(h, 1048576);
    var restored = s::Job { heap: h };
    assert(s::node(h, receiver.id()).shape_id() == shape && s::node(h, receiver.id()).proto(h.extras) == parent);
    assert(!s::no_demand(restored, name, receiver));
    assert(s::put_entry(h, names.id(), moved, name) && s::no_demand(restored, name, receiver));
    assert(s::repeated_demand(restored, name, receiver, gate.id()));
    // The shared parent also supplies WeakMap.get. A same-slot replacement
    // makes a fresh read ineligible even though no collection changed.
    assert(s::put(h, parent, get_key, entry) && !s::no_demand(restored, name, receiver));
    assert(s::put(h, parent, get_key, weak_get) && s::no_demand(restored, name, receiver));
    // A shadow at the intermediate hop must retire the inherited answer.
    assert(s::put(h, parent, ctor, entry) && !s::no_demand(restored, name, receiver));
    assert(s::delete_own(h, parent.id(), ctor) && s::no_demand(restored, name, receiver));
    assert(s::put(h, owner, ctor, entry) && !s::no_demand(restored, name, receiver));
    assert(h.fault == s::Fault.None);
}

fn main() {
    recursive_dispatch();
    var code = s::Code {}; var reason: u8[>..] = [];
    assert(compile_source(code, "42", reason) == 0);
    admission(code);
    exercise(code, true);
    exercise(code, false);
    fork_demand(code);
}
