import std;
import .source_vm;
import .compiler_intrinsics;
import .compiler_dispatch;
import .compiler_chunks;
import .private;
import .compiler_vector;
import .collections;
import .realm;
import .array_callbacks;
import .regexp_object;

namespace source;

// HashMapCell's constructor creates both the hash-map brand and the
// common stamp. Keep their private names and the field layout from the
// initial realm. Ordinary calls of the constructor still run in JS.
struct MapCellKeys {
    ctor:     Value = js_hole(), proto: Value = js_hole(),
    brand:    Value = js_hole(), parent: Value = js_hole(), instance: Value = js_hole(),
    identity: Value = js_hole(), shape: u32 = 0, nil_key: Value = js_hole(),
}
fn map_cell_keys(h: Heap&, t: Value) -> MapCellKeys {
    let k .= h.intrinsic_keys;
    let witness = binding(h, t, "hashBrandExample");
    let example = binding(h, t, "hashMapExample");
    if !witness.is_object() || !example.is_object() { return MapCellKeys {}; }
    let row .= node(h, example.id());
    if row.kind != node_kind::Object || row.key_count != 4 || row.initialized || row.shape == 0 { return MapCellKeys {}; }
    let shape = row.shape;
    let nil_key = key_named(h, "nil$LKEY");
    for key, i in [k.count, k.vectors.root, nil_key, k.trie.literal] {
        let p = find_own(h, example.id(), key);
        if !p.found || p.index != i || p.attrs != attrs_data() || p.value.is_accessor() { return MapCellKeys {}; }
    }
    let storage = private_row(h, witness);
    let identity = if storage >= 0 && node(h, storage).key_count == 1 { dict_at(h, storage, 0).key } else { node(h, witness.id()).metadata() };
    return MapCellKeys {
        ctor:     binding(h, t, "HashMapCell"), proto: prototype(h, example.id()),
        brand:    binding(h, t, "hashMapBrand"), parent: binding(h, t, "hashBrandParent"), instance: binding(h, t, "hashBrandProto"),
        identity: identity, shape: shape, nil_key: nil_key,
    };
}

fn can_make_hash_cell(job: Job&, proto: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let m .= k.map_cell;
    return m.shape != 0 && m.proto == proto && m.identity.is_symbol() && m.brand.is_object() &&
        job.frames.len + 10 < h.limits.frames && job.locals.len + job.operands.len + 256 < h.limits.stack &&
        prototype(h, m.brand.id()) == m.parent && data_slot(h, m.brand, k.prototype_name) == m.instance &&
        chunk_prototype(h, m.ctor, proto, [k.count, k.vectors.root, m.nil_key, k.trie.literal]) &&
        can_stamp(h) && nodes_fit(h, 2) && values_fit(h, 2) &&
        h.properties.len - h.image.properties + 4 <= h.limits.properties && h.fault == Fault.None;
}

fn new_hash_cell(h: Heap&, args: const Value[:]) -> Value {
    let k .= h.intrinsic_keys; let m .= k.map_cell;
    let start = add_values(h, [arg(args, 2), arg(args, 3)]);
    if start < 0 { return js_undefined(); }
    let v = allocate(h, Node { kind: node_kind::Object, keys: start as u32, key_count: 4, key_capacity: 2,
         value: arg(args, 0), namespace_value: arg(args, 1), meta_link: compact_link(m.identity), shape: m.shape, parent_link: compact_link(m.proto) });
    if !v.is_object() { return js_undefined(); }
    let storage = private_storage(h, v);
    if storage < 0 || !dict_append(h, storage, Property { key: k.brand_id, value: js_undefined(), attrs: attr_writable() }) { return js_undefined(); }
    return v;
}

struct TrieKeys {
    put:     Value = js_hole(), writer: Value = js_hole(),
    example: Value = js_hole(), capacity: Value = js_hole(), count: Value = js_hole(),
    bitmap:  Value = js_hole(), array: Value = js_hole(), edit: Value = js_hole(),
    dead:    Value = js_hole(), persistent: Value = js_hole(), old: Value = js_hole(),
    entry:   Value = js_hole(), literal: Value = js_hole(), example_entry: Value = js_hole(), value: Value = js_hole(),
}
fn trie_keys(h: Heap&, t: Value) -> TrieKeys {
    return TrieKeys {
        put:     key_named(h, "putHashEntry"), writer: binding(h, t, "putHashEntry"),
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
    slot: Value = js_hole(), key: Value = js_hole(), hash: Value = js_hole(),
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
    var items: Value[32] = [js_hole(); 32];
    var n = p.index + 1;
    if p.slots.is_object() {
        let a .= node(h, p.slots.id());
        n = max(n, a.length);
        let live = min(a.length, a.count);
        for i in live { items[i] = slot(h, a.start + i); }
    }
    items[p.index] = item;
    let slots = new_array(h, items[0..n]);
    if h.fault != Fault.None { return js_undefined(); }
    let start = add_values(h, [edit, p.capacity, p.count]);
    if start < 0 { return js_undefined(); }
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
        a.function & array_flag::Attributed != 0 || find_own(h, slots.id(), symbol_value(well_known::Iterator)).found { return false; }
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
    node_mut(h, ordered.id()).length = (n + leaves.len) as u32; note_proto_write(h, ordered.id());
    return true;
}

// The transient owns this bitmap. The writable shape proves the two
// metadata stores, and the array checks rule out setters and proxies.
// Updating an existing entry or expanding a full bitmap can call JS.
fn owned_insert(job: Job&, current: Value, slots: Value, index: i64, entry: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    let row .= node(h, current.id());
    if row.kind != node_kind::Object || row.initialized || row.shape != k.routing_shape ||
        !writable(job, current.id()) || !dense(job, slots) || !writable(job, slots.id()) { return js_hole(); }
    let slot = dense_slot(h, slots, index);
    if !slot.is_hole() && !slot.is_null() && !slot.is_undefined() { return js_hole(); }
    let capacity = number_index(slot_value(h, current.id(), 3));
    let count = number_index(slot_value(h, current.id(), 4));
    if capacity < 0 || capacity > 64 || count < 0 || count >= 32 || count >= 16 && count >= capacity ||
        h.fault != Fault.None || !values_fit(h, 32) { return js_hole(); }
    if !set_element(h, slots, index, entry) { return js_undefined(); }
    if count >= capacity { write_own(h, current.id(), 3, number(count + 4)); }
    write_own(h, current.id(), 4, number(count + 1));
    return current;
}

// Plan the complete copy before publishing anything to result or entry.
// Shared nodes can be copied once in either a persistent or transient
// update. In-place insertion is limited to a directly owned root.
fn trie_assoc(job: Job&, args: const Value[:]) -> Value {
    if args.len < 6 || args.len > 7 || args.len == 7 && !args[6].is_undefined() && args[6] != boolean(true) ||
       !args[2].is_number() || !args[3].is_object() { return js_hole(); }
    let h .= job.heap; let k .= h.intrinsic_keys; let t .= k.trie;
    if k.routing_shape == 0 || !clean_indices(h) { return js_hole(); }
    var shift = number_index(args[1]); let hash = to_uint32(args[2].num());
    let edit = args[4]; let entry = args[3]; let result = args[5];
    let mutable = edit.is_object();
    if mutable {
        if !data_slot(h, edit, t.persistent).is_undefined() { return js_hole(); }
    } else if !edit.is_null() && !edit.is_undefined() { return js_hole(); }
    var current = args[0];
    var leaf = ReplaceLeaf {};
    var levels: TrieLevel[..7] = [];
    if current.is_object() && !intrinsic_species(h) { return js_hole(); }
    loop {
        if shift < 0 || shift > 30 || levels.len >= 7 { return js_hole(); }
        let index = (hash >> shift) & 31;
        if current.is_null() || current.is_undefined() {
            if lexical_entry(job, k.registry.array).found || field_value(h, h.global, k.fields.global_array) != object(array_constructor_row()) { return js_hole(); }
            levels.push(TrieLevel { kind: t.bitmap, slots: js_null(), index: index, count: number(1), capacity: number(if mutable { 4 } else { 1 }) });
            break;
        }
        let kind = data_slot(h, current, k.hashing.entry_kind);
        let array = kind.is_string() && same_text(h, kind, t.array);
        if !array && !(kind.is_string() && same_text(h, kind, t.bitmap)) { return js_hole(); }
        let slots = data_slot(h, current, k.slots);
        if !ordinary_routing_slots(h, slots) { return js_hole(); }
        if mutable {
            let owner = data_slot(h, current, t.edit);
            if owner.is_hole() { return js_hole(); }
            if owner == edit {
                if levels.len != 0 || array { return js_hole(); }
                return owned_insert(job, current, slots, index, entry);
            }
        }
        let n = number_index(data_slot(h, current, t.count));
        if n < 0 || n > 32 { return js_hole(); }
        let slot = dense_slot(h, slots, index);
        let empty = slot.is_hole() || slot.is_null() || slot.is_undefined();
        if array {
            levels.push(TrieLevel { kind: kind, slots: slots, index: index, count: number(if empty { n + 1 } else { n }), capacity: number(0) });
        } else {
            let capacity = number_index(data_slot(h, current, t.capacity));
            if capacity < 0 || capacity > 64 { return js_hole(); }
            if empty {
                if n >= 16 && (!mutable || n >= capacity) { return js_hole(); }
                let next = if mutable && n >= capacity { n + 4 } else { n + 1 };
                levels.push(TrieLevel { kind: kind, slots: slots, index: index, count: number(n + 1), capacity: number(next) });
                break;
            }
            levels.push(TrieLevel { kind: kind, slots: slots, index: index, count: number(n), capacity: number(if mutable { n + 1 } else { capacity }) });
            let child = data_slot(h, slot, k.hashing.entry_kind);
            if child.is_undefined() {
                if mutable {
                    let dead = data_slot(h, edit, t.dead);
                    if dead.is_hole() || truthy(h, dead) { return js_hole(); }
                }
                if !matching_leaf(job, leaf, slot, entry, result) { return js_hole(); }
                break;
            }
            if !child.is_string() { return js_hole(); }
        }
        current = if empty { js_null() } else { slot };
        shift += 5;
    }
    if h.fault != Fault.None || !nodes_fit(h, 2 * levels.len) || !values_fit(h, 35 * levels.len) { return js_hole(); }
    var i = levels.len; var value = entry;
    while i > 0 {
        i -= 1;
        value = copied_level(h, levels[i], k.routing_shape, edit, value);
        if h.fault != Fault.None { return js_undefined(); }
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
    if args.len != 3 || !args[1].is_number() || !args[2].is_number() { return js_hole(); }
    let map = args[0]; let key = args[1].num();
    if !(key > -2147483647.0 && key < 2147483647.0) || key != trunc(key) { return js_hole(); }
    let h .= job.heap; let k .= h.intrinsic_keys; let t .= k.trie;
    let n = number_index(data_slot(h, map, k.count));
    if n < 9 || !data_slot(h, map, t.literal).is_null() || !t.example_entry.is_object() || !clean_indices(h) { return js_hole(); }
    let bits = to_uint32(key);
    var current = data_slot(h, map, k.vectors.root);
    for depth in 7 {
        if !data_slot(h, current, t.edit).is_null() || trie_field(job, current, t.edit) < 0 { return js_hole(); }
        let slots = data_slot(h, current, k.slots);
        if !slots.is_object() { return js_hole(); }
        let a .= node(h, slots.id());
        if a.kind != node_kind::Array || a.initialized || !a.proto().is_hole() || a.length > 32 { return js_hole(); }
        let index = (bits >> (depth * 5)) & 31;
        let old = dense_slot(h, slots, index);
        if !old.is_hole() { current = old; continue; }
        let kind = data_slot(h, current, k.hashing.entry_kind);
        let count = number_index(data_slot(h, current, t.count));
        if count < 1 || count >= 16 || !kind.is_string() || !same_text(h, kind, t.bitmap) ||
            a.non_extensible || a.function != 0 || !writable(job, slots.id()) { return js_hole(); }
        let size = trie_field(job, map, k.count); let cap = trie_field(job, current, t.capacity);
        let used = trie_field(job, current, t.count);
        if size < 0 || cap < 0 || used < 0 { return js_hole(); }
        let shape = leaf_layout(h); if shape == 0 { return js_hole(); }
        let start = add_values(h, [number(signed32(bits))]);
        if start < 0 { return js_undefined(); }
        let entry = allocate(h, Node { kind: node_kind::Object, keys: start as u32, key_count: 3, key_capacity: 1,
            value: args[1], namespace_value: args[2], shape: shape });
        if h.fault != Fault.None || !set_element(h, slots, index, entry) { return js_undefined(); }
        write_own(h, current.id(), cap, number(count + 1));
        write_own(h, current.id(), used, number(count + 1));
        write_own(h, map.id(), size, number(n + 1));
        return map;
    }
    return js_hole();
}

// While building a small map the JS edit owns every bitmap it creates.
// A retained key can be rehashed on a split. Defer hash cache writes
// until dispatch is known pure. Leave collisions and any unverified
// method or prototype to hashNodeAssoc.
enum Branch { Empty, Leaf { item: u8 }, Child { row: u16 } }
struct Bitmap {
    depth: i64        = 0,
    slots: Branch[32] = [Branch.Empty; 32],
    count: i64        = 0, length: i64 = 0, value: Value = js_hole(),
}

fn insert_branch(job: Job&, pairs: Value, routes: Bitmap[>..]&, hashes: const i64[:], item: i64) -> bool {
    var row: i64 = 0;
    for depth in 7 {
        let i = (hashes[item] >> (depth * 5)) & 31;
        match routes[row].slots[i] {
            Empty => {
                routes[row].slots[i] = Branch.Leaf { item: item as u8 };
                routes[row].length = max(routes[row].length, i + 1);
                routes[row].count += 1;
                return true;
            },
            Child c => { row = c.row; },
            Leaf l => {
                if depth == 6 || hashes[l.item] == hashes[item] { return false; }
                // Only a direct leaf comparison can call IEquiv. Probe the
                // same receiver and key instead of rescanning the prefix.
                let earlier = dense_slot(job.heap, pairs, 2 * l.item);
                let incoming = dense_slot(job.heap, pairs, 2 * item);
                if named_position(job, [earlier, js_undefined()], incoming, 0) != number(-1) { return false; }
                let child = routes.len;
                routes[row].slots[i] = Branch.Child { row: child as u16 };
                row = child;
                let old = (hashes[l.item] >> ((depth + 1) * 5)) & 31;
                routes.push(Bitmap { depth: depth + 1, count: 1, length: old + 1 });
                routes[row].slots[old] = Branch.Leaf { item: l.item };
            },
        }
    }
    return false;
}

// On the seventeenth occupied slot a transient bitmap becomes an array
// of nodes. Splits already have the right shape. Wrap any remaining
// leaves in single-entry children. No insertion can remove a branch.
fn promote_routes(h: Heap&, routes: Bitmap[>..]&, hashes: const i64[:]) -> bool {
    let k .= h.intrinsic_keys;
    for row in routes.len {
        if routes[row].count <= 16 { continue; }
        let proto = object(array_prototype_row());
        if data_slot(h, proto, k.registry.ctor) != object(array_constructor_row()) ||
            !builtin_slot(h, data_slot(h, proto, k.imports.slice), Builtin.ArrayPrototypeSlice) || !intrinsic_species(h) { return false; }
        let depth = routes[row].depth + 1;
        for j in routes[row].length {
            match routes[row].slots[j] {
                Leaf l => {
                    let child = routes.len;
                    let index = (hashes[l.item] >> (depth * 5)) & 31;
                    routes[row].slots[j] = Branch.Child { row: child as u16 };
                    routes.push(Bitmap { depth: depth, count: 1, length: index + 1 });
                    routes[child].slots[index] = Branch.Leaf { item: l.item };
                },
                _ => {},
            }
        }
    }
    return true;
}

fn leaf_layout(h: Heap&) -> u32 {
    let k .= h.intrinsic_keys; let entry = k.trie.example_entry;
    if !entry.is_object() { return 0; }
    let n .= node(h, entry.id());
    if n.kind != node_kind::Object || n.initialized || n.key_count != 3 || n.shape == 0 { return 0; }
    for key, i in [k.key, k.trie.value, k.vectors.hash] {
        let p = find_own(h, entry.id(), key);
        if !p.found || p.index != i || p.attrs != attrs_data() || p.value.is_accessor() { return 0; }
    }
    return n.shape;
}

fn build_trie(job: Job&, args: const Value[:]) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let t .= k.trie;
    if args.len != 4 || k.routing_shape == 0 || !dense_access(job, args[0]) { return js_hole(); }
    let pairs = args[0]; let entries = args[1]; let edit = args[2]; let roots = args[3];
    let length: i64 = node(h, pairs.id()).length;
    if length < 2 || length > 512 || length % 2 != 0 || length > node(h, pairs.id()).count ||
        !dense_access(job, entries) || !writable(job, entries.id()) || node(h, entries.id()).length != 0 ||
        !edit.is_object() || node(h, edit.id()).kind != node_kind::Object ||
        !t.writer.is_object() || data_slot(h, k.atoms.hooks, t.put) != t.writer ||
        !plain_spread(h, true) || !builtin_slot(h, data_slot(h, entries, k.descriptors.push), Builtin.ArrayPrototypePush) ||
        lexical_entry(job, k.registry.array).found || field_value(h, h.global, k.fields.global_array) != object(array_constructor_row()) ||
        !builtin_slot(h, field_value(h, object(array_constructor_row()), k.fields.array_is_array), Builtin.ArrayIsArray) ||
        !is_collection(h, roots, collection::WeakMap) || !writable(job, roots.id()) ||
        !builtin_slot(h, data_slot(h, roots, k.has), Builtin.WeakMapPrototypeHas) ||
        !builtin_slot(h, data_slot(h, roots, k.get), Builtin.WeakMapPrototypeGet) ||
        !builtin_slot(h, data_slot(h, roots, k.imports.set_method), Builtin.WeakMapPrototypeSet) { return js_hole(); }
    // edit, each result object, and the entry literals all have the same
    // ordinary prototype. An inherited accessor on any of these is visible.
    for key in [t.persistent, t.dead, t.old, k.hashing.entry_kind] {
        if !data_slot(h, edit, key).is_undefined() { return js_hole(); }
    }
    let shape = leaf_layout(h); if shape == 0 { return js_hole(); }
    var hashes: i64[>..]    = []; var stores: i64[>..] = [];
    var routes: Bitmap[>..] = []; routes.push(Bitmap {});
    let items = length / 2;
    for i in items {
        let key = dense_slot(h, pairs, 2 * i);
        if !key.is_object() || dense_slot(h, pairs, 2 * i + 1).is_hole() { return js_hole(); }
        let kind = class_index(data_slot(h, key, k.kind));
        if kind != runtime_class::Keyword && kind != runtime_class::Symbol { return js_hole(); }
        var store: i64 = -1;
        let hash = plan_hash(job, key, false, store);
        stores.push(store);
        if !hash.is_number() { return js_hole(); }
        let word = to_uint32(hash.num());
        hashes.push(word);
        if !insert_branch(job, pairs, routes, hashes, i) { return js_hole(); }
    }
    if items > 16 && !promote_routes(h, routes, hashes) { return js_hole(); }
    var needed = items * 2;
    for route in routes { needed += 3 + route.length; }
    if h.fault != Fault.None || !nodes_fit(h, items + routes.len * 2) || !values_fit(h, needed) { return js_hole(); }
    // No user code or speculative exits after this point. Keep lit in
    // insertion order and share its fresh entry objects with the trie.
    var leaves: Value[>..] = [];
    for i in items {
        let hash = number(signed32(hashes[i]));
        if stores[i] >= 0 { write_own(h, dense_slot(h, pairs, i * 2).id(), stores[i], hash); }
        let start = add_values(h, [hash]);
        if start < 0 { return js_undefined(); }
        let key = dense_slot(h, pairs, i * 2); let value = dense_slot(h, pairs, i * 2 + 1);
        leaves.push(allocate(h, Node { kind: node_kind::Object, keys: start as u32, key_count: 3, key_capacity: 1,
            value: key, namespace_value: value, shape: shape }));
        if h.fault != Fault.None { return js_undefined(); }
    }
    for j in routes.len {
        let row .= routes[routes.len - 1 - j];
        var fields: Value[32] = [js_hole(); 32];
        for i in row.length {
            fields[i] = match row.slots[i] {
                Empty => js_hole(),
                Leaf l => leaves[l.item],
                Child c => routes[c.row].value,
            };
        }
        let slots = new_array(h, fields[..row.length]);
        if h.fault != Fault.None { return js_undefined(); }
        let capacity = if row.count > 16 { 0 } else { ((row.count + 3) / 4) * 4 };
        let start = add_values(h, [edit, number(capacity), number(row.count)]);
        if start < 0 { return js_undefined(); }
        row.value = allocate(h, Node { kind: node_kind::Object, keys: start as u32, key_count: 5, key_capacity: 3,
            value: if row.count > 16 { t.array } else { t.bitmap }, namespace_value: slots, shape: k.routing_shape });
        if h.fault != Fault.None { return js_undefined(); }
    }
    let start = add_values(h, leaves);
    if start < 0 { return js_undefined(); }
    let output .= node_mut(h, entries.id());
    output.start = start as u32; output.count = items as u32; output.length = items as u32;
    return routes[0].value;
}
