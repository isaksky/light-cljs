import std;
import .source_vm;
import .compiler_intrinsics;
import .compiler_comparison;
import .realm;

namespace source;

// The JS runtime and form image use the same 32-bit mix functions. Only
// bypass JavaScript when all its operands and observable method reads have
// their ordinary meanings in this realm.
struct HashKeys {
    entry:        Value = Value.Empty, named: Value = Value.Empty, multi_fns: Value = Value.Empty, multi_has: Value = Value.Empty,
    sentinel:     Value = Value.Empty, math: Value = Value.Empty, imul: Value = Value.Empty,
    char_code_at: Value = Value.Empty, entry_kind: Value = Value.Empty, protocol_name: Value = Value.Empty,
    native:       Value = Value.Empty, kinds: Value = Value.Empty, marker: Value = Value.Empty,
}
fn hash_keys(h: Heap&, t: Value) -> HashKeys {
    return HashKeys {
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
    return !lexical_entry(job, keys.math).found &&
        builtin_slot(h, data_slot(h, data_slot(h, h.global, keys.math), keys.imul), Builtin.MathImul);
}
fn original_chars(h: Heap&, s: Value) -> bool {
    if !s.is_string() { return false; }
    let method = find_own(h, primitive_prototype(s).id(), h.intrinsic_keys.hashing.char_code_at);
    return method.found && builtin_slot(h, method.value, Builtin.StringPrototypeCharCodeAt);
}
fn compiler_hash(job: Job&, op: Intrinsic, args: const Value[:]) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    let v = arg(args, 0);
    if !original_imul(job) { return Value.Empty; }
    if op == Intrinsic.HashChars {
        if !original_chars(h, v) { return Value.Empty; }
        return number(signed32(hash_chars(h, v)));
    }
    if op == Intrinsic.HashNamed {
        let name = data_slot(h, v, k.name); let ns = data_slot(h, v, k.identifier);
        if !original_chars(h, name) || (!ns.is_null() && !ns.is_undefined() && !ns.is_string()) { return Value.Empty; }
        return number(signed32(hash_named(h, name, ns)));
    }
    if !v.is_number() { return Value.Empty; }
    let basis = to_uint32(v.num()) as u32;
    if op == Intrinsic.HashInt {
        // The JS special case tests the value before conversion to int.
        if v.num() == 0 { return number(0); }
        return number(signed32(mix_collection_hash(basis, 4)));
    }
    let count = arg(args, 1);
    if !count.is_number() { return Value.Empty; }
    return number(signed32(mix_collection_hash(basis, to_uint32(count.num()))));
}

// Follow the same 5-bit path as hashNodeFind. An absent ordinary array
// slot is a miss only when no indexed prototype can claim the hole. Any
// comparison that may dispatch user code remains in JS.
fn find_hash_entry(job: Job&, args: const Value[:]) -> Value {
    let h .= job.heap;
    if args.len != 4 || !args[1].is_number() || !args[2].is_number() { return Value.Empty; }
    let k .= h.intrinsic_keys;
    var current = args[0]; var shift = to_uint32(args[1].num());
    let code = to_uint32(args[2].num());
    for _ in 7 {
        let slots = data_slot(h, current, k.slots);
        if !slots.is_object() || node(h, slots.id()).kind != node_kind::Array || node(h, slots.id()).initialized { return Value.Empty; }
        let entry = dense_slot(h, slots, (code >> (shift & 31)) & 31);
        if entry.is_hole() {
            return if node(h, slots.id()).proto().is_hole() && clean_indices(h) { Value.Null } else { Value.Empty };
        }
        if entry.is_null() || entry.is_undefined() { return Value.Null; }
        let kind = data_slot(h, entry, k.hashing.entry_kind);
        if kind.is_hole() { return Value.Empty; }
        if kind.is_undefined() {
            let key = data_slot(h, entry, k.key);
            return if !key.is_hole() && known_equal(job, args[3], key) { entry } else { Value.Empty };
        }
        current = entry; shift += 5;
    }
    return Value.Empty;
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
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.hashing;
    let receiver = arg(args, 1);
    let info = data_slot(h, arg(args, 0), k.info);
    if !receiver.is_object() {
        if op == Intrinsic.Implements && receiver.is_string() && p.named.is_object() &&
            data_slot(h, info, p.native) == p.named && data_slot(h, info, p.kinds).is_null() &&
            p.multi_has.is_object() && data_slot(h, p.multi_fns, k.has) == p.multi_has && plain_protocol(job, info, receiver) {
            return boolean(false);
        }
        return Value.Empty;
    }
    let name = data_slot(h, info, p.protocol_name);
    if !name.is_string() || str_len(h, name) == 0 || data_slot(h, info, p.native).is_hole() { return Value.Empty; }
    let mask = data_slot(h, info, k.mask); let kinds = data_slot(h, info, p.kinds);
    if kinds.is_hole() { return Value.Empty; }
    let bit = dense_slot(h, mask, 1); let field = protocol_key(h, dense_slot(h, mask, 0));
    let bits = data_slot(h, receiver, field);
    let entry = op == Intrinsic.Implements && p.entry.is_object() && kinds.is_null() && data_slot(h, info, p.native) == p.entry;
    if (!entry || !mask.is_undefined()) && (!bit.is_number() || !bits.is_number()) { return Value.Empty; }
    let hit = bit.is_number() && arg(args, 2) != boolean(true) && (to_uint32(bits.num()) & to_uint32(bit.num())) != 0;
    if hit && op == Intrinsic.Implements { return boolean(true); }
    if !no_demand(job, name, receiver) { return Value.Empty; }
    if hit { return boolean(true); }
    let marker = protocol_key(h, data_slot(h, info, p.marker));
    let present = data_slot(h, receiver, marker);
    if present.is_hole() || p.sentinel.is_hole() { return Value.Empty; }
    if present == p.sentinel { return boolean(true); }
    if entry { return runtime_value(h, Intrinsic.IsEntry, receiver); }
    let kind = data_slot(h, receiver, k.kind);
    if kind.is_number() && kind.num() < runtime_class::Program && truthy(h, kinds) && truthy(h, bits) { return boolean(false); }
    return Value.Empty;
}
