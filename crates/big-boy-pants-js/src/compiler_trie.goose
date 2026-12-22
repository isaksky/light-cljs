import std;
import .source_vm;
import .compiler_intrinsics;
import .compiler_dispatch;
import .realm;
import .array_callbacks;
import .regexp_object;

namespace source;

struct TrieKeys {
    example: Value = Value.Empty, capacity: Value = Value.Empty, count: Value = Value.Empty,
    bitmap:  Value = Value.Empty, array: Value = Value.Empty, edit: Value = Value.Empty,
    dead:    Value = Value.Empty, persistent: Value = Value.Empty, old: Value = Value.Empty,
    entry:   Value = Value.Empty, literal: Value = Value.Empty, example_entry: Value = Value.Empty, value: Value = Value.Empty,
}
fn trie_keys(h: Heap&, t: Value) -> TrieKeys {
    return TrieKeys {
        example: binding(h, t, "bitmapExample"), capacity: key_named(h, "capacity"),
        count:   key_named(h, "count"), bitmap: key_named(h, "bitmap"),
        array:   key_named(h, "array"), edit: key_named(h, "edit"),
        dead:    key_named(h, "dead"), persistent: key_named(h, "persistent"),
        old:     key_named(h, "old"), entry: key_named(h, "entry"),
        literal: key_named(h, "lit$LKEY"), example_entry: binding(h, t, "trieEntry"), value: key_named(h, "value"),
    };
}

// The hash trie has two routing node kinds. Both use the shape of the
// exact same bitmapNode literal, captured before the application starts.
// The shape belongs to the boot image and its field order is checked here.
fn trie_layout(h: Heap&) -> u32 {
    let k .= h.intrinsic_keys; let t .= k.trie;
    if !t.example.is_object() { return 0; }
    let n .= node(h, t.example.id());
    if n.kind != node_kind::Object || n.key_count != 5 || n.initialized || n.shape == 0 { return 0; }
    for key, i in [k.hashing.entry_kind, k.slots, t.edit, t.capacity, t.count] {
        let p = find_own(h, t.example.id(), key);
        if !p.found || p.index != i || p.attrs != attrs_data() || p.value.is_accessor() { return 0; }
    }
    return n.shape;
}

struct TrieLevel {
    kind: Value, slots: Value, index: i64, count: Value, capacity: Value,
}
struct ReplaceLeaf {
    slot: Value = Value.Empty, key: Value = Value.Empty, hash: Value = Value.Empty,
    old:  i64   = -1, result: i64 = -1, new_key: i64 = -1, new_hash: i64 = -1,
}
fn trie_field(job: Job&, obj: Value, key: Value) -> i64 {
    let h .= job.heap;
    if !obj.is_object() || node(h, obj.id()).kind != node_kind::Object || !writable(job, obj.id()) { return -1; }
    let p = find_own(h, obj.id(), key);
    return if p.found && !p.value.is_accessor() && p.attrs & attr_writable() != 0 { p.index } else { -1 };
}
fn matching_leaf(job: Job&, leaf: ReplaceLeaf&, slot: Value, entry: Value, result: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let t .= k.trie;
    if slot == entry || slot == result || entry == result { return false; }
    let incoming = data_slot(h, entry, k.key); let stored = data_slot(h, slot, k.key);
    // Only hashKeyTest's first comparison. Equality dispatch, collisions
    // and a split that might rehash keys all stay in JavaScript.
    if stored.is_hole() || incoming.is_hole() || !equal(h, incoming, stored) { return false; }
    let hash = data_slot(h, slot, k.vectors.hash);
    if hash.is_hole() { return false; }
    leaf.slot = slot; leaf.key = stored; leaf.hash = hash;
    leaf.old = trie_field(job, result, t.old);
    leaf.result = trie_field(job, result, t.entry);
    leaf.new_key = trie_field(job, entry, k.key);
    leaf.new_hash = trie_field(job, entry, k.vectors.hash);
    return leaf.old >= 0 && leaf.result >= 0 && leaf.new_key >= 0 && leaf.new_hash >= 0;
}

fn copied_level(h: Heap&, p: const TrieLevel&, shape: u32, edit: Value, item: Value) -> Value {
    var items: Value[32] = [Value.Empty; 32];
    var n = p.index + 1;
    if p.slots.is_object() {
        let a .= node(h, p.slots.id());
        n = max(n, a.length);
        let live = min(a.length, a.count);
        for i in live { items[i] = slot(h, a.start + i); }
    }
    items[p.index] = item;
    let slots = new_array(h, items[0..n]);
    if h.fault != Fault.None { return Value.Undefined; }
    let start = add_values(h, [edit, p.capacity, p.count]);
    if start < 0 { return Value.Undefined; }
    return allocate(h, Node { kind: node_kind::Object, keys: start as u32, key_count: 5, key_capacity: 3, value: p.kind, namespace_value: slots, shape: shape });
}

// The plain Array#slice in hashNodeAssoc must have its ordinary constructor
// and species, and preserve holes without running a getter on a prototype.
fn ordinary_routing_slots(h: Heap&, a: Value) -> bool {
    if !a.is_object() { return false; }
    let n .= node(h, a.id()); let k .= h.intrinsic_keys;
    return n.kind == node_kind::Array && !n.initialized && n.proto().is_hole() && n.length <= 32 &&
        data_slot(h, a, k.registry.ctor) == object(array_constructor_row()) &&
        builtin_slot(h, data_slot(h, a, k.imports.slice), Builtin.ArrayPrototypeSlice);
}

// Only the fresh accumulator in hashMapTraversal qualifies. A custom
// iterator, accessor, collision or large tree leaves the entire walk to JS.
// Collect leaves before writing any of them, in ArrayIterator index order.
struct TrieWalk { slots: Value, at: i64 = 0, length: i64 }
fn descend(h: Heap&, walk: TrieWalk[..7]&, current: Value) -> bool {
    let k .= h.intrinsic_keys;
    if !current.is_object() || walk.len >= 7 { return false; }
    let n .= node(h, current.id());
    if n.kind != node_kind::Object || n.initialized || n.shape != k.routing_shape { return false; }
    let kind = slot_value(h, current.id(), 0); let slots = slot_value(h, current.id(), 1);
    if !kind.is_string() || !(same_text(h, kind, k.trie.bitmap) || same_text(h, kind, k.trie.array)) || !slots.is_object() { return false; }
    let a .= node(h, slots.id());
    if a.kind != node_kind::Array || a.initialized || a.length > 32 || !a.proto().is_hole() ||
        a.function & array_flag::Attributed != 0 || find_own(h, slots.id(), Value.Symbol { s: well_known::Iterator }).found { return false; }
    walk.push(TrieWalk { slots: slots, length: a.length });
    return true;
}
fn visit_trie(job: Job&, root: Value, ordered: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys;
    if k.routing_shape == 0 || !dense_access(job, ordered) || !writable(job, ordered.id()) ||
        !plain_spread(h, true) || !builtin_slot(h, data_slot(h, ordered, k.descriptors.push), Builtin.ArrayPrototypePush) { return false; }
    let n = node(h, ordered.id()).length as i64;
    if n > 1 { return false; }
    var walk: TrieWalk[..7] = []; var leaves: Value[..128] = [];
    if !descend(h, walk, root) { return false; }
    var visited: i64 = 0;
    while walk.len > 0 {
        let top .= walk[walk.len - 1];
        if top.at == top.length { walk.pop(); continue; }
        visited += 1; if visited > 2048 { return false; }
        let slot = dense_slot(h, top.slots, top.at); top.at += 1;
        if slot.is_hole() || slot.is_undefined() || slot.is_null() { continue; }
        if !slot.is_object() { return false; }
        let kind = data_slot(h, slot, k.hashing.entry_kind);
        if kind.is_undefined() {
            if leaves.len >= 128 { return false; }
            leaves.push(slot);
        } else if !kind.is_string() || !descend(h, walk, slot) { return false; }
    }
    if h.fault != Fault.None || !values_fit(h, n + leaves.len) { return false; }
    if leaves.len == 0 { return true; }
    if !element_room(h, ordered.id(), n + leaves.len - 1) { return false; }
    let start = node(h, ordered.id()).start + n;
    for leaf, i in leaves { set_slot(h, start + i, leaf); }
    node_mut(h, ordered.id()).length = (n + leaves.len) as u32;
    return true;
}

// The transient owns this bitmap. The writable shape proves the two
// metadata stores, and the array checks rule out setters and proxies.
// Updating an existing entry or expanding a full bitmap can call JS.
fn owned_insert(job: Job&, current: Value, slots: Value, index: i64, entry: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    let row .= node(h, current.id());
    if row.kind != node_kind::Object || row.initialized || row.shape != k.routing_shape ||
        !writable(job, current.id()) || !dense(job, slots) || !writable(job, slots.id()) { return Value.Empty; }
    let slot = dense_slot(h, slots, index);
    if !slot.is_hole() && !slot.is_null() && !slot.is_undefined() { return Value.Empty; }
    let capacity = number_index(slot_value(h, current.id(), 3));
    let count = number_index(slot_value(h, current.id(), 4));
    if capacity < 0 || capacity > 64 || count < 0 || count >= 32 || count >= 16 && count >= capacity ||
        h.fault != Fault.None || !values_fit(h, 32) { return Value.Empty; }
    if !set_element(h, slots, index, entry) { return Value.Undefined; }
    if count >= capacity { write_own(h, current.id(), 3, number(count + 4)); }
    write_own(h, current.id(), 4, number(count + 1));
    return current;
}

// Plan the complete copy before publishing anything to result or entry.
// Shared nodes can be copied once in either a persistent or transient
// update. In-place insertion is limited to a directly owned root.
fn trie_assoc(job: Job&, args: const Value[:]) -> Value {
    if args.len < 6 || args.len > 7 || args.len == 7 && !args[6].is_undefined() && args[6] != boolean(true) ||
       !args[2].is_number() || !args[3].is_object() { return Value.Empty; }
    let h .= job.heap; let k .= h.intrinsic_keys; let t .= k.trie;
    if k.routing_shape == 0 || !clean_indices(h) { return Value.Empty; }
    var shift = number_index(args[1]); let hash = to_uint32(args[2].num());
    let edit = args[4]; let entry = args[3]; let result = args[5];
    let mutable = edit.is_object();
    if mutable {
        if !data_slot(h, edit, t.persistent).is_undefined() { return Value.Empty; }
    } else if !edit.is_null() && !edit.is_undefined() { return Value.Empty; }
    var current = args[0];
    var leaf = ReplaceLeaf {};
    var levels: TrieLevel[..7] = [];
    if current.is_object() && !intrinsic_species(h) { return Value.Empty; }
    loop {
        if shift < 0 || shift > 30 || levels.len >= 7 { return Value.Empty; }
        let index = (hash >> shift) & 31;
        if current.is_null() || current.is_undefined() {
            if lexical_entry(job, k.registry.array).found || data_slot(h, h.global, k.registry.array) != object(array_constructor_row()) { return Value.Empty; }
            levels.push(TrieLevel { kind: t.bitmap, slots: Value.Null, index: index, count: number(1), capacity: number(if mutable { 4 } else { 1 }) });
            break;
        }
        let kind = data_slot(h, current, k.hashing.entry_kind);
        let array = kind.is_string() && same_text(h, kind, t.array);
        if !array && !(kind.is_string() && same_text(h, kind, t.bitmap)) { return Value.Empty; }
        let slots = data_slot(h, current, k.slots);
        if !ordinary_routing_slots(h, slots) { return Value.Empty; }
        if mutable {
            let owner = data_slot(h, current, t.edit);
            if owner.is_hole() { return Value.Empty; }
            if owner == edit {
                if levels.len != 0 || array { return Value.Empty; }
                return owned_insert(job, current, slots, index, entry);
            }
        }
        let n = number_index(data_slot(h, current, t.count));
        if n < 0 || n > 32 { return Value.Empty; }
        let slot = dense_slot(h, slots, index);
        let empty = slot.is_hole() || slot.is_null() || slot.is_undefined();
        if array {
            levels.push(TrieLevel { kind: kind, slots: slots, index: index, count: number(if empty { n + 1 } else { n }), capacity: number(0) });
        } else {
            let capacity = number_index(data_slot(h, current, t.capacity));
            if capacity < 0 || capacity > 64 { return Value.Empty; }
            if empty {
                if n >= 16 && (!mutable || n >= capacity) { return Value.Empty; }
                let next = if mutable && n >= capacity { n + 4 } else { n + 1 };
                levels.push(TrieLevel { kind: kind, slots: slots, index: index, count: number(n + 1), capacity: number(next) });
                break;
            }
            levels.push(TrieLevel { kind: kind, slots: slots, index: index, count: number(n), capacity: number(if mutable { n + 1 } else { capacity }) });
            let child = data_slot(h, slot, k.hashing.entry_kind);
            if child.is_undefined() {
                if mutable {
                    let dead = data_slot(h, edit, t.dead);
                    if dead.is_hole() || truthy(h, dead) { return Value.Empty; }
                }
                if !matching_leaf(job, leaf, slot, entry, result) { return Value.Empty; }
                break;
            }
            if !child.is_string() { return Value.Empty; }
        }
        current = if empty { Value.Null } else { slot };
        shift += 5;
    }
    if h.fault != Fault.None || !nodes_fit(h, 2 * levels.len) || !values_fit(h, 35 * levels.len) { return Value.Empty; }
    var i = levels.len; var value = entry;
    while i > 0 {
        i -= 1;
        value = copied_level(h, levels[i], k.routing_shape, edit, value);
        if h.fault != Fault.None { return Value.Undefined; }
    }
    if leaf.slot.is_object() {
        write_own(h, result.id(), leaf.old, leaf.slot);
        write_own(h, entry.id(), leaf.new_key, leaf.key);
        write_own(h, entry.id(), leaf.new_hash, leaf.hash);
        write_own(h, result.id(), leaf.result, entry);
    }
    return value;
}

// The JS compiler runtime creates a fresh, unaliased map for this loop.
// It only calls editIntegerMap for direct integer hashes. Handle a single
// insertion into a bitmap with room. Splitting a leaf, changing node kind,
// replacing a value, or invalidating a literal index is still done in JS.
fn edit_integer_map(job: Job&, args: const Value[:]) -> Value {
    if args.len != 3 || !args[1].is_number() || !args[2].is_number() { return Value.Empty; }
    let map = args[0]; let key = args[1].num();
    if !(key > -2147483647.0 && key < 2147483647.0) || key != trunc(key) { return Value.Empty; }
    let h .= job.heap; let k .= h.intrinsic_keys; let t .= k.trie;
    let n = number_index(data_slot(h, map, k.count));
    if n < 9 || !data_slot(h, map, t.literal).is_null() || !t.example_entry.is_object() || !clean_indices(h) { return Value.Empty; }
    let bits = to_uint32(key);
    var current = data_slot(h, map, k.vectors.root);
    for depth in 7 {
        if !data_slot(h, current, t.edit).is_null() || trie_field(job, current, t.edit) < 0 { return Value.Empty; }
        let slots = data_slot(h, current, k.slots);
        if !slots.is_object() { return Value.Empty; }
        let a .= node(h, slots.id());
        if a.kind != node_kind::Array || a.initialized || !a.proto().is_hole() || a.length > 32 { return Value.Empty; }
        let index = (bits >> (depth * 5)) & 31;
        let old = dense_slot(h, slots, index);
        if !old.is_hole() { current = old; continue; }
        let kind = data_slot(h, current, k.hashing.entry_kind);
        let count = number_index(data_slot(h, current, t.count));
        if count < 1 || count >= 16 || !kind.is_string() || !same_text(h, kind, t.bitmap) ||
            a.non_extensible || a.function != 0 || !writable(job, slots.id()) { return Value.Empty; }
        let size = trie_field(job, map, k.count); let cap = trie_field(job, current, t.capacity);
        let used = trie_field(job, current, t.count);
        if size < 0 || cap < 0 || used < 0 { return Value.Empty; }
        let example .= node(h, t.example_entry.id());
        if example.kind != node_kind::Object || example.initialized || example.key_count != 3 || example.shape == 0 { return Value.Empty; }
        let shape = example.shape;
        for field, i in [k.key, t.value, k.vectors.hash] {
            let p = find_own(h, t.example_entry.id(), field);
            if !p.found || p.index != i || p.attrs != attrs_data() { return Value.Empty; }
        }
        let start = add_values(h, [number(signed32(bits))]);
        if start < 0 { return Value.Undefined; }
        let entry = allocate(h, Node { kind: node_kind::Object, keys: start as u32, key_count: 3, key_capacity: 1,
            value: args[1], namespace_value: args[2], shape: shape });
        if h.fault != Fault.None || !set_element(h, slots, index, entry) { return Value.Undefined; }
        write_own(h, current.id(), cap, number(count + 1));
        write_own(h, current.id(), used, number(count + 1));
        write_own(h, map.id(), size, number(n + 1));
        return map;
    }
    return Value.Empty;
}
