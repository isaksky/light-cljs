import std;
import .source_vm;
import .compiler_fields;
import .compiler_intrinsics;
import .compiler_comparison;
import .realm;

namespace source;

// The JS runtime and form image use the same 32-bit mix functions. Only
// bypass JavaScript when all its operands and observable method reads have
// their ordinary meanings in this realm.
struct HashKeys {
    pred:         Value = js_hole(), slot: Value = js_hole(), drop: Value = js_hole(),
    map_test:     Value = js_hole(), set_test: Value = js_hole(), vector_test: Value = js_hole(), list_test: Value = js_hole(),
    coll_test:    Value = js_hole(), entry_test: Value = js_hole(), chunked_test: Value = js_hole(),
    entry:        Value = js_hole(), named: Value = js_hole(), multi_fns: Value = js_hole(), multi_has: Value = js_hole(),
    sentinel:     Value = js_hole(), math: Value = js_hole(), imul: Value = js_hole(),
    char_code_at: Value = js_hole(), entry_kind: Value = js_hole(), protocol_name: Value = js_hole(),
    native:       Value = js_hole(), kinds: Value = js_hole(), marker: Value = js_hole(),
}
fn hash_keys(h: Heap&, t: Value) -> HashKeys {
    return HashKeys {
        pred:       key_named(h, "pred"), slot: key_named(h, "slot"), drop: binding(h, t, "dropValue"),
        map_test:   binding(h, t, "mapTest"), set_test: binding(h, t, "setTest"), vector_test: binding(h, t, "vectorTest"), list_test: binding(h, t, "listTest"),
        coll_test:  binding(h, t, "collTest"), entry_test: binding(h, t, "entryTest"), chunked_test: binding(h, t, "chunkedTest"),
        entry:      binding(h, t, "mapEntryValue"), named: binding(h, t, "namedValue"),
        multi_fns:  binding(h, t, "multiFns"), multi_has: binding(h, t, "multiHas"),
        sentinel:   binding(h, t, "protocolSentinel"), math: key_named(h, "Math"),
        imul:       key_named(h, "imul"), char_code_at: key_named(h, "charCodeAt"),
        entry_kind: key_named(h, "kind"), protocol_name: key_named(h, "name"),
        native:     key_named(h, "native"), kinds: key_named(h, "kinds"),
        marker:     key_named(h, "marker"),
    };
}

fn original_imul(job: Job&) -> bool {
    let h .= job.heap; let keys .= h.intrinsic_keys.hashing;
    let f .= h.intrinsic_keys.fields;
    return !lexical_entry(job, keys.math).found &&
        builtin_slot(h, field_value(h, field_value(h, h.global, f.global_math), f.math_imul), Builtin.MathImul);
}
fn original_chars(h: Heap&, s: Value) -> bool {
    if !s.is_string() { return false; }
    let method = find_own(h, primitive_prototype(s).id(), h.intrinsic_keys.hashing.char_code_at);
    return method.found && builtin_slot(h, method.value, Builtin.StringPrototypeCharCodeAt);
}
fn compiler_hash(job: Job&, op: Intrinsic, args: const Value[:]) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    let v = arg(args, 0);
    if !original_imul(job) { return js_hole(); }
    if op == Intrinsic.HashChars {
        if !original_chars(h, v) { return js_hole(); }
        return number(signed32(hash_chars(h, v)));
    }
    if op == Intrinsic.HashNamed {
        let name = data_slot(h, v, k.name); let ns = data_slot(h, v, k.identifier);
        if !original_chars(h, name) || (!ns.is_null() && !ns.is_undefined() && !ns.is_string()) { return js_hole(); }
        return number(signed32(hash_named(h, name, ns)));
    }
    if !v.is_number() { return js_hole(); }
    let basis = to_uint32(v.num()) as u32;
    if op == Intrinsic.HashInt {
        // The JS special case tests the value before conversion to int.
        if v.num() == 0 { return number(0); }
        return number(signed32(mix_collection_hash(basis, 4)));
    }
    let count = arg(args, 1);
    if !count.is_number() { return js_hole(); }
    return number(signed32(mix_collection_hash(basis, to_uint32(count.num()))));
}

// Follow the same 5-bit path as hashNodeFind. An absent ordinary array
// slot is a miss only when no indexed prototype can claim the hole. Any
// comparison that may dispatch user code remains in JS.
fn find_hash_entry(job: Job&, args: const Value[:]) -> Value {
    let h .= job.heap;
    if args.len != 4 || !args[1].is_number() || !args[2].is_number() { return js_hole(); }
    let k .= h.intrinsic_keys;
    var current = args[0]; var shift = to_uint32(args[1].num());
    let code = to_uint32(args[2].num());
    for _ in 7 {
        let slots = data_slot(h, current, k.slots);
        if !slots.is_object() || node(h, slots.id()).kind != node_kind::Array || node(h, slots.id()).initialized() { return js_hole(); }
        let entry = dense_slot(h, slots, (code >> (shift & 31)) & 31);
        if entry.is_hole() {
            return if node(h, slots.id()).implicit_parent() && clean_indices(h) { js_null() } else { js_hole() };
        }
        if entry.is_null() || entry.is_undefined() { return js_null(); }
        let kind = data_slot(h, entry, k.hashing.entry_kind);
        if kind.is_hole() { return js_hole(); }
        if kind.is_undefined() {
            let key = data_slot(h, entry, k.key);
            if key.is_hole() { return js_hole(); }
            if equal(h, args[3], key) { return entry; }
            if !runtime_value(h, Intrinsic.KeywordOf, args[3]).is_undefined() { return js_hole(); }
            let same = compare_pair(job, args[3], key);
            if same.is_hole() { return js_hole(); }
            return if same == boolean(true) { entry } else { js_null() };
        }
        current = entry; shift += 5;
    }
    return js_hole();
}

// Both the programMethod and implements hooks check the mask and
// marker before consulting the protocol's native predicate. All of these
// probes must be side-effect free for a negative result to be usable.
fn plain_protocol(job: Job&, info: Value, v: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.hashing;
    let mask = data_slot(h, info, k.mask);
    if !mask.is_undefined() && (!dense_slot(h, mask, 1).is_number() ||
        !primitive_lacks(h, v, protocol_key(h, dense_slot(h, mask, 0)))) { return false; }
    let name = data_slot(h, info, p.protocol_name);
    return !p.sentinel.is_undefined() && !p.sentinel.is_hole() && str_len(h, name) > 0 &&
        primitive_lacks(h, v, protocol_key(h, data_slot(h, info, p.marker))) && primitive_lacks(h, v, k.kind) &&
        no_demand(job, name, v);
}

// A populated protocol descriptor admits a mask or marker check. Keep
// satisfies' demand before the mask and implements' demand after the mask.
// Never fill kind caches here: a miss can require executing the native test.
fn protocol_test(job: Job&, op: Intrinsic, args: const Value[:]) -> Value {
    let h .= job_view(job).heap; let k .= h.intrinsic_keys; let p .= k.hashing;
    let proto_arg = arg(args, 0);
    let receiver = arg(args, 1);
    let skip_mask = arg(args, 2) == boolean(true);
    var cache_idx: i64 = -1;
    var rshape:    u32 = 0; var rkind: i8 = 0; var ptag: u32 = no_row();
    let mop = if op == Intrinsic.Implements { method_op::Implements } else { method_op::Satisfies };
    let mask_flag: u8 = if skip_mask { 1 } else { 0 };
    if h.method_sites.len == method_sites_len && compiler_watches_fit(h) && h.fault == Fault.None && receiver.is_object() && proto_arg.is_object() {
        let n .= node(h, receiver.id());
        if !n.initialized() {
            ptag = parent_tag(h, n);
            if ptag != no_row() {
                rshape = n.shape_id(); rkind = n.kind;
                cache_idx = method_index(mop, proto_arg.id(), mask_flag, rshape, ptag);
                let site .= h.method_sites[cache_idx];
                if site.epoch == h.resolution.proto_epoch && site.op == mop && site.key == proto_arg.id() &&
                    site.arity == mask_flag && site.shape == rshape && site.kind == rkind && site.parent == ptag {
                    return site.result;
                }
            }
        }
    }
    let info = field_value(h, proto_arg, h.intrinsic_keys.fields.info);
    if !receiver.is_object() {
        if op == Intrinsic.Implements && receiver.is_string() && p.named.is_object() &&
            data_slot(h, info, p.native) == p.named && data_slot(h, info, p.kinds).is_null() &&
            p.multi_has.is_object() && data_slot(h, p.multi_fns, k.has) == p.multi_has && plain_protocol(job, info, receiver) {
            return boolean(false);
        }
        return js_hole();
    }
    let name = data_slot(h, info, p.protocol_name);
    if !name.is_string() || str_len(h, name) == 0 || data_slot(h, info, p.native).is_hole() { return js_hole(); }
    let mask = data_slot(h, info, k.mask); let kinds = data_slot(h, info, p.kinds);
    if kinds.is_hole() { return js_hole(); }
    let bit = dense_slot(h, mask, 1); let field = protocol_key(h, dense_slot(h, mask, 0));
    let bits = data_slot(h, receiver, field);
    let entry = op == Intrinsic.Implements && p.entry.is_object() && kinds.is_null() && data_slot(h, info, p.native) == p.entry;
    if (!entry || !mask.is_undefined()) && (!bit.is_number() || !bits.is_number()) { return js_hole(); }
    let hit = bit.is_number() && !skip_mask && (to_uint32(bits.num()) & to_uint32(bit.num())) != 0;
    if hit && op == Intrinsic.Implements {
        if cache_idx >= 0 && info.is_object() && mask.is_object() && !find_own(h, receiver.id(), field).found &&
            watch_proto(h, proto_arg.id()) && watch_proto(h, info.id()) && watch_proto(h, mask.id()) {
            h.method_sites[cache_idx] = MethodSite {
                result: boolean(true), epoch: h.resolution.proto_epoch, key: proto_arg.id(),
                shape: rshape, parent: ptag, arity: mask_flag, op: mop, kind: rkind };
        }
        return boolean(true);
    }
    var dset: u32 = no_row();
    if !demand_absent(job, name, receiver, dset) { return js_hole(); }
    if hit {
        if cache_idx >= 0 && dset != no_row() && info.is_object() && mask.is_object() && !find_own(h, receiver.id(), field).found &&
            watch_proto(h, proto_arg.id()) && watch_proto(h, info.id()) && watch_proto(h, mask.id()) &&
            watch_proto(h, k.table.id()) && watch_collection(h, h.resolution.demand_watch, dset) && watch_proto(h, set_prototype_row()) {
            h.method_sites[cache_idx] = MethodSite {
                result: boolean(true), epoch: h.resolution.proto_epoch, key: proto_arg.id(),
                shape: rshape, parent: ptag, arity: mask_flag, op: mop, kind: rkind };
        }
        return boolean(true);
    }
    let marker = protocol_key(h, data_slot(h, info, p.marker));
    let present = data_slot(h, receiver, marker);
    if present.is_hole() || p.sentinel.is_hole() { return js_hole(); }
    if present == p.sentinel {
        if cache_idx >= 0 && dset != no_row() && info.is_object() &&
            (!field.is_string() || !find_own(h, receiver.id(), field).found) &&
            !find_own(h, receiver.id(), marker).found &&
            watch_proto(h, proto_arg.id()) && watch_proto(h, info.id()) &&
            (!mask.is_object() || watch_proto(h, mask.id())) &&
            watch_proto(h, k.table.id()) && watch_collection(h, h.resolution.demand_watch, dset) && watch_proto(h, set_prototype_row()) {
            h.method_sites[cache_idx] = MethodSite {
                result: boolean(true), epoch: h.resolution.proto_epoch, key: proto_arg.id(),
                shape: rshape, parent: ptag, arity: mask_flag, op: mop, kind: rkind };
        }
        return boolean(true);
    }
    if entry { return runtime_value(h, Intrinsic.IsEntry, receiver); }
    let kind = data_slot(h, receiver, k.kind);
    // Lazy seqs can also present a cell. Drop and counted must then read
    // the cell's fields. An indexed view is counted by its current view.
    if kinds.is_null() && (kind == number(runtime_class::Lazy) || kind == number(runtime_class::IndexedSeq)) {
        let native = data_slot(h, info, p.native);
        if !native.is_object() { return js_hole(); }
        if kind == number(runtime_class::Lazy) && (native == p.drop || native == k.comparison.counted) &&
            data_slot(h, receiver, k.cell).is_undefined() && runtime_value(h, Intrinsic.IsLazy, receiver) == boolean(true) {
            return boolean(false);
        }
        if native == k.comparison.counted && runtime_value(h, Intrinsic.IsView, receiver) == boolean(true) {
            let view = data_slot(h, receiver, k.cells.view);
            if view.is_string() && same_text(h, view, k.vectors.indexed) { return boolean(true); }
        }
    }
    if kind.is_number() && kind.num() < runtime_class::Program && truthy(h, kinds) && truthy(h, bits) {
        if cache_idx >= 0 && dset != no_row() && info.is_object() &&
            (!field.is_string() || !find_own(h, receiver.id(), field).found) &&
            !find_own(h, receiver.id(), marker).found && !find_own(h, receiver.id(), k.kind).found &&
            watch_proto(h, proto_arg.id()) && watch_proto(h, info.id()) &&
            (!mask.is_object() || watch_proto(h, mask.id())) &&
            watch_proto(h, k.table.id()) && watch_collection(h, h.resolution.demand_watch, dset) && watch_proto(h, set_prototype_row()) {
            h.method_sites[cache_idx] = MethodSite {
                result: boolean(false), epoch: h.resolution.proto_epoch, key: proto_arg.id(),
                shape: rshape, parent: ptag, arity: mask_flag, op: mop, kind: rkind };
        }
        return boolean(false);
    }
    return js_hole();
}

// These public predicates ignore extra arguments. Only skip the wrapper
// when its live hook is the one protocol_test implements. The key may still
// need initialization or declaration demand, in which case JS runs as usual.
fn predicate(job: Job&, op: Intrinsic, v: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.hashing;
    if v.is_null() || v.is_undefined() {
        if op == Intrinsic.TestCounted { return boolean(true); }
        if op == Intrinsic.TestMap || op == Intrinsic.TestSet || op == Intrinsic.TestColl || op == Intrinsic.TestSeq { return boolean(false); }
        return js_hole();
    }
    let hooks = k.sequences.hooks;
    if field_value(h, field_value(h, hooks, k.fields.hooks_pred), k.fields.pred_slot) != k.slot_first ||
        field_value(h, k.slot_first, k.fields.on) != boolean(false) { return js_hole(); }
    let direct = op == Intrinsic.TestChunkedSeq || op == Intrinsic.TestMapEntry;
    let method = if direct { k.vectors.impl } else { k.comparison.satisfies_fn };
    if !method.is_object() || field_value(h, hooks, if direct { k.fields.hooks_impl } else { k.fields.hooks_satisfies }) != method { return js_hole(); }
    let key = match op {
        TestCounted => k.comparison.counted_test,
        TestSequential => k.comparison.sequential_test,
        TestSeq => k.sequences.seq_protocol,
        TestMap => p.map_test,
        TestSet => p.set_test,
        TestVector => p.vector_test,
        TestList => p.list_test,
        TestColl => p.coll_test,
        TestMapEntry => p.entry_test,
        TestChunkedSeq => p.chunked_test,
        _ => js_hole(),
    };
    return protocol_test(job, if direct { Intrinsic.Implements } else { Intrinsic.Satisfies }, [key, v]);
}
