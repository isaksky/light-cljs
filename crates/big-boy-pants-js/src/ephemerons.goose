import std;
import .source_vm;
import .collections;
import .reclaim;

namespace source;

// Entries of a live WeakMap are ephemerons. The map and an independently
// reached key together keep the value alive. No number of objects pointing
// back to their weak keys can keep an otherwise dead cycle alive.
//
// Postpone values using a per-key list, allocated only when a live map
// refers to an unmarked key. When the ordinary marker takes that key off
// its work list, trace the waiting values. In particular a chain can cross
// many WeakMaps without a repeated scan of all their entries.
struct WaitingValue { slot: u32, next: u32 }

fn weak_owner(e: const Evacuation&, o: i64) -> bool {
    if o < e.weak_floor { return false; }
    var i: i64 = 0;
    while i + 1 < e.weak_foreign.len {
        if o >= e.weak_foreign[i] && o < e.weak_foreign[i + 1] { return false; }
        i += 2;
    }
    return true;
}

fn mark_waiting(e: Evacuation&, h: const Heap&, o: i64) {
    if o < e.floor.nodes { return; }
    var p = e.nodes[o - e.floor.nodes] >> 1;
    while p != 0 {
        let entry = e.waiting[p - 1];
        mark(e, h, slot(h, entry.slot));
        p = entry.next;
    }
}

// A well-known symbol has no row. Its negative index is always below
// the floor, and hence live. An interned compiler keyword can also be
// observed through a distinct row with the same name. Keep it strongly.
inline fn weak_row(key: Value) -> i64 {
    return if key.is_object() { key.id() } else { symbol_node(key) };
}
fn trace_weak(e: Evacuation&, h: const Heap&, o: i64) {
    let n .= node(h, o);
    if n.count == 0 { return; }
    e.weak_maps.push(o as u32);
    let start: i64 = n.start;
    if start < e.floor.values {
        // This run predates the job but a newly appended key may not.
        // Exclude its slots from the otherwise strong prefix scan.
        if e.weak_fixed.len == 0 { e.weak_fixed.resize(e.floor.values, false); }
        for i in start..min(start + n.count, e.floor.values) { e.weak_fixed[i] = true; }
    }
    let stride = entry_stride(n.length);
    for i in n.function {
        let at = start + i * stride; let key = slot(h, at);
        if key.is_hole() { continue; }
        if key.is_object() && keyword_key(h, key.id()) { mark(e, h, key); }
        if !valued_flavor(n.length) { continue; }
        let row = weak_row(key);
        if marked_node(e, row) { mark(e, h, slot(h, at + 1)); continue; }
        // Each map is traced once. Its exclusive run uses five slots
        // per entry including the index. With u32 start and count, all
        // runs end below 2^33, so fewer than 2^31 values can wait.
        let k = row - e.floor.nodes;
        e.waiting.push(WaitingValue { slot: (at + 1) as u32, next: e.nodes[k] >> 1 });
        e.nodes[k] = (e.waiting.len << 1) as u32;
    }
}

// No iterator observes weak entries. Compact in insertion order, keeping
// live positions and releasing excess capacity in the movable suffix.
// All links still use old indices here. The normal relocation and rehash
// passes follow, including for a key the collector has to move.
fn sweep_weak(e: Evacuation&, h: Heap&) {
    for o in e.weak_maps {
        let n .= node_mut(h, o);
        let start: i64 = n.start; let stride = entry_stride(n.length);
        var live: i64 = 0;
        for i in n.function {
            let at = start + i * stride; let key = slot(h, at);
            if key.is_hole() || !marked_node(e, weak_row(key)) { continue; }
            if i != live {
                for j in stride { set_slot(h, start + live * stride + j, slot(h, at + j)); }
            }
            live += 1;
        }
        var capacity = entry_capacity(n);
        if start >= e.floor.values { capacity = min(capacity, rebuilt_capacity(live)); }
        let count = capacity * (stride + 2);
        if n.function != live || n.count != count {
            for j in (live * stride)..(capacity * stride) { set_slot(h, start + j, js_hole()); }
            n.function = live as u32;
            n.value = number(live);
            n.count = count as u32;
            reindex_run(h, o);
        }
        let limit = start + live * stride;
        keep_run(e, start, limit, false);
        keep_run(e, limit, start + count, true);
    }
}
