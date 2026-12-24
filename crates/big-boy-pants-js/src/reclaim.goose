import std;
import .source_vm;
import .snapshot;
import .continuations;
import .ephemerons;

namespace source;

// Reclamation inside a job (light-cljs-847; docs/javascript-coverage.md,
// decision 3, "Reclamation inside a job"). A job's garbage is otherwise
// reclaimed only when its worker truncates its tables after the job; a
// long-running job whose live set is small can still pass a table's row
// limit. Past a trigger, the job *evacuates in place*: it finds every row
// above its floor that a root reaches, slides those rows down over the dead
// ones in their table order, and rewrites every link to them through a
// remap. Rows stay plain u32 IDs (decision 2); there is no free list, no
// mark bit in any row and no write barrier.
//
// Cost before the trigger: the limit check every allocation function
// already makes, against a lowered limit, and a flag the dispatch loop's
// fuel reads (below). Each table's check compares against its limit
// less a margin (Heap.slack); passing that soft limit takes the check's cold
// path (exhausted), which, when the row still fits the real limit, zeroes
// the table's margin, asks for a collection (Heap.reclaim) and lets the
// allocation go on. A job that never passes the soft limit never collects
// and its tables are byte for byte what they were without this.
//
// The collection runs at the next safe point: the top of run_claimed's
// loop, where every value the job holds is in its own state (frames,
// operands, handlers ...) or in rows, never in a Goose local. Asking for a
// collection also spends the dispatch loop's fuel (source_vm.goose, fuel),
// so execute returns to that point after the instruction that asked; a
// native step returns there after every step, and bytecode runs in slices of
// at most reclaim_interval() instructions besides. The margin leaves half
// the remaining rows for what that instruction or step still allocates.
//
// The floor (Job.floor) is each table's length when the job started: rows
// below it (the image, a continuation's earlier rows, the arguments the host
// made) never move, so a value the host held across the run stays valid.
// Every row below the floor is a root, and every link it holds into the
// job's rows is rewritten; that also covers the service rows and image runs
// a job may write. The other roots: every shape's key (shapes are a
// transition cache and are kept), the code constants, the heap's global,
// call method, pending key and proxy record (proxy.goose), and the job's
// frames, locals, operands, handlers, result, lexicals, template objects (templates.goose), root
// receiver, entry, effect arguments and
// frame, promise queue from its head, unhandled rejections, cell rows (a
// publication's rows whole, so its identities stay consecutive), foreign
// ranges (whole, so they stay ranges) and the keys of its write log. The
// write log's objects are weak, and so are its values unless the job keeps
// them (Job.logged_values, for a host that reads them: execute.goose's
// typed outcome): one that only the log names becomes undefined there (the
// compiler counts entries and reads keys). The interned-key index is weak
// too: it is rebuilt from the live key headers. So is the index of a Map or
// Set (light-cljs-943; collections.goose) whose object or symbol-row keys
// moved, since those keys hash by their rows (rehash_collections), and of a
// WeakMap or WeakSet. Writable weak collections keep a value only for a
// live key (ephemerons.goose). A locked publication and a non-moving
// inspection via reach retain their original complete graphs.
//
// The pass reaches the same links snapshot::validate checks: a node's
// values, element or capture run (has_values), shape-mode overflow run or
// dictionary records (key_capacity rows, spare ones included), a generator's
// activation and a promise's state; an activation's frame, handler and slot
// runs (capacity rows); a promise's result, reactions and activation; a
// reaction's promise; a string's code units (a view keeps its units, and an
// interned key the units of the text it was made from). A live row's link
// to a row this pass did not keep is a bug in the root set: it aborts rather
// than leaving a dangling row.
//
// After a collection the margin is half of what is left below each limit,
// or none (no further collection of that table) once fewer than
// reclaim_minimum() rows are left: a job whose live set stays that near a
// limit still ends MemoryLimit, as without reclamation, while one whose live
// set only came near it collects again and goes on once that set shrinks.

// Each table's margin below its limit (Limits); 0 disables the trigger.
struct Slack { nodes: i64 = 0, values: i64 = 0, properties: i64 = 0, units: i64 = 0, strings: i64 = 0, shapes: i64 = 0, conts: i64 = 0 }
// Rows a limit must leave free for a collection to be worth starting.
inline fn reclaim_minimum() -> i64 { return 4096; }
// The most instructions run_claimed lets one execute call run.
inline fn reclaim_interval() -> i64 { return 4096; }

// The cold path of a table's limit check (room): `count` more rows passed
// the limit less its margin. Within the limit itself, ask for a collection
// and allow them; otherwise MemoryLimit, as before.
fn exhausted(heap: Heap&, used: i64, limit: i64, slack: i64&, count: i64) -> bool {
    if slack > 0 && count >= 0 && count <= limit - used { slack = 0; heap.reclaim = true; return true; }
    return memory(heap);
}
fn margin(limit: i64, used: i64) -> i64 {
    let left = limit - used;
    return if left >= reclaim_minimum() { left / 2 } else { 0 };
}
fn set_margins(heap: Heap&) {
    heap.slack = Slack {
        nodes:      margin(heap.limits.nodes, heap.nodes.len - heap.image.nodes), values: margin(heap.limits.values, value_rows(heap)),
        properties: margin(heap.limits.properties, heap.properties.len - heap.image.properties), units: margin(heap.limits.units, unit_rows(heap)),
        strings:    margin(heap.limits.units, heap.strings.len - heap.image.strings), shapes: margin(heap.limits.shapes, heap.shapes.len + heap.accessors.len - heap.image.shapes - heap.image.accessors),
        conts:      margin(heap.limits.conts, heap.conts.len - heap.image.conts),
    };
}
// A job starts or resumes: its floor is the tables' lengths now.
fn arm(job: Job&) { job.floor = tops(job.heap); job.reclaimable = true; job.heap.reclaim = false; set_margins(job.heap); }
// The job ends: no margins, so the host's allocations see only the limits.
fn disarm(job: Job&) {
    if !job.reclaimable { return; }
    job.reclaimable = false; job.heap.slack = Slack {}; job.heap.reclaim = false;
}

// Values dominate the temporary relocation maps, especially when sparse
// arrays or dead closures leave long runs empty. A bit records reachability.
// Each block later gets the count of live values strictly before it. One
// extra bit covers a pointer to the end of the table, even on a word boundary.
struct ValueBlock { live: u64 = 0, before: u32 = 0, scalar: bool = false }
// Collection runs end with empty entries and numeric hash buckets. Keep
// the space, but only the used entries can hold links. A complete block
// of scalars slides without a visit to each slot.
fn keep_run(e: Evacuation&, start: i64, stop: i64, scalar: bool) {
    let floor = e.floor.values;
    if stop <= floor || stop <= start { return; }
    let a = max(0, start - floor); let b = stop - floor;
    let first = a >> 6; let end = b >> 6;
    let left = ~(0 as u64) << (a & 63);
    let right = ((1 as u64) << (b & 63)) - 1;
    if first == end { e.values[first].live |= left & right; return; }
    if (a & 63) != 0 { e.values[first].live |= left; }
    for i in ((a + 63) >> 6)..end {
        e.values[i].live = ~(0 as u64);
        if scalar { e.values[i].scalar = true; }
    }
    e.values[end].live |= right;
}
fn number(blocks: ValueBlock[>..]&) {
    var before: u32 = 0;
    for i in blocks.len {
        blocks[i].before = before;
        before += popcount(blocks[i].live) as u32;
    }
}
inline fn moved_row(blocks: const ValueBlock[:], floor: i64, r: i64) -> i64 {
    if r < floor { return r; }
    let index = r - floor;
    let word .= blocks[index >> 6];
    let mask = ((1 as u64) << (index & 63)) - 1;
    return floor + word.before + popcount(word.live & mask);
}
fn slide_values(e: const Evacuation&, rows: Value[>..]&) {
    let floor = e.floor.values;
    for r in floor { relink(e, rows[r]); }
    var dest = floor;
    for word, i in e.values {
        var mask = word.live;
        if mask == ~(0 as u64) {
            let from = floor + (i << 6);
            if dest != from { rows[dest..(dest + 64)].move_from(rows[from..(from + 64)]); }
            if !word.scalar { for r in dest..(dest + 64) { relink(e, rows[r]); } }
            dest += 64;
            continue;
        }
        while mask != 0 {
            let r = floor + (i << 6) + ctz(mask);
            if r != dest { rows[dest] = rows[r]; }
            relink(e, rows[dest]);
            dest += 1;
            mask &= mask - 1;
        }
    }
    rows.resize(dest);
}

// Except for value blocks each table gets an entry per row at or above
// the floor, plus a sentinel. Bit zero marks a reachable row. A node's
// upper bits hold the one-based head of its pending WeakMap values.
// Marking a key preserves that head until trace_node runs. After number()
// each entry counts the preceding live rows and the sentinel holds the total.
root struct Evacuation {
    growth:  ArrayGrowth[>..] = [],
    omitted: i64              = 0,
    floor:   Tops             = Tops {},
    nodes:   u32[>..]         = [], values: ValueBlock[>..] = [], properties: u32[>..] = [], strings: u32[>..] = [],
    units:   ValueBlock[>..]  = [], latin1: ValueBlock[>..] = [], accessors: u32[>..] = [], conts: u32[>..] = [],
    work:    i64[>..<]        = [], pending: i64[>..<] = [],
    // Node and string rows below this bound stay put after numbering.
    stable: i64 = 0,
    // Mapped parameter cells above the floor (weak links, mark_cells) and
    // the value each would keep once detached.
    cells:      i64[>..]          = [], kept_values: Value[>..] = [],
    weak_floor: i64               = 0x7fffffffffffffff, weak_foreign: u32[>..] = [],
    weak_maps:  u32[>..]          = [], weak_fixed: bool[>..] = [],
    waiting:    WaitingValue[>..] = [],
}
inline fn evac_view(e: const Evacuation&) -> const Evacuation& { return e; }
// An object, symbol row (light-cljs-885) or string link (an accessor
// pair's halves hold no accessor).
fn mark_link(evac: Evacuation&, h: const Heap&, v: Value) {
    let e .= owner_ref(evac); let heap .= heap_view(h);
    if v.is_object() { mark_object(e, v.payload()); return; }
    if v.is_string() { mark_string(e, heap, v.payload()); return; }
    if v.is_bigint() { mark_string(e, heap, v.payload()); return; }
    if v.is_symbol() { let r = symbol_node(v); if r >= 0 { mark_object(e, r); } }
}
fn mark_other(evac: Evacuation&, h: const Heap&, v: Value) {
    let e .= owner_ref(evac); let heap .= heap_view(h);
    if v.is_accessor() {
        let a = v.payload();
        let i = a - e.floor.accessors;
        if i >= 0 && e.accessors[i] == 0 { e.accessors[i] = 1; let p = accessor_row(heap, a); mark_link(e, heap, p.get); mark_link(e, heap, p.set); }
        return;
    }
    mark_link(e, heap, v);
}
inline fn mark(evac: Evacuation&, h: const Heap&, v: Value) {
    let e .= owner_ref(evac); let heap .= heap_view(h);
    if v.is_object() { mark_object(e, v.payload()); return; }
    if v.is_string() || v.is_bigint() || v.is_symbol() || v.is_accessor() { mark_other(e, heap, v); }
}
fn mark_string(evac: Evacuation&, h: const Heap&, s: i64) {
    let e .= owner_ref(evac); let heap .= heap_view(h);
    let i = s - e.floor.strings;
    if i < 0 || e.strings[i] != 0 { return; }
    e.strings[i] = 1;
    let r = header(heap, s); let floor = if r.wide { e.floor.units } else { e.floor.latin1 };
    let start: i64 = r.start; let first = max(start, floor); let end = start + r.len;
    if end <= first { return; }
    if r.wide { mark_text(e.units[..], first - floor, end - floor); }
    else { mark_text(e.latin1[..], first - floor, end - floor); }
}
inline fn mark_object(evac: Evacuation&, row: i64) {
    let e .= owner_ref(evac);
    let i = row - e.floor.nodes;
    if i >= 0 && e.nodes[i] & 1 == 0 { e.nodes[i] |= 1; e.work.push(row); }
}
// The rows of a run at or above the floor, and what they hold.
fn mark_values(e: Evacuation&, heap: const Heap&, start: i64, count: i64) {
    let floor = e.floor.values;
    let end = start + count - floor;
    var i = max(0, start - floor);
    while i < end {
        let word .= e.values[i >> 6];
        let offset = i & 63;
        let width = min(end - i, 64 - offset);
        let mask = (~(0 as u64) >> (64 - width)) << offset;
        var fresh = mask & ~word.live;
        word.live |= mask;
        // Trace in row order, once per slot even for overlapping runs.
        let base = floor + i - offset;
        while fresh != 0 {
            mark(e, heap, slot(heap, base + ctz(fresh)));
            fresh &= fresh - 1;
        }
        i += width;
    }
}
fn mark_properties(e: Evacuation&, heap: const Heap&, start: i64, count: i64) {
    for r in max(start, e.floor.properties)..(start + count) {
        let i = r - e.floor.properties;
        if e.properties[i] == 0 { e.properties[i] = 1; let p = property_row(heap, r); mark(e, heap, p.key); mark(e, heap, p.value); }
    }
}
fn mark_cont(e: Evacuation&, r: u32) {
    if r == no_row() { return; }
    let i = r - e.floor.conts;
    if i >= 0 && e.conts[i] == 0 { e.conts[i] = 1; e.pending.push(r); }
}
fn mark_conts(e: Evacuation&, first: u32, capacity: u32) {
    if capacity == 0 || first == no_row() { return; }
    for k in capacity { mark_cont(e, first + k); }
}
// Array runs are exclusive. Shrink them before marking. When the new
// layout needs more space, keep the old run intact until after the slide.
struct ArrayGrowth { start: u32 = 0, owner: u32 = 0, extra: i64 = 0 }
fn prepare_array(e: Evacuation&, h: Heap&, o: i64, pack: bool) {
    let n .= node_mut(h, o);
    if n.kind != node_kind::Array || n.start < e.floor.values { return; }
    let packed = bitmap_array(n);
    if !packed && (!pack || n.function != 0 || n.initialized() || n.non_extensible() ||
        n.count < 9 || n.count > 32 || n.count != n.length) { return; }
    let width = element_width(n, h.values);
    if n.count <= 32 {
        if packed && fill_index(slot(h, n.start)) == 0 {
            var dirty = false;
            for i in 1..width { if slot(h, n.start + i).is_hole() { dirty = true; break; } }
            if !dirty { return; }
        }
        var mask:  u32         = 0;
        var items: Value[..32] = [];
        for i in n.count {
            let v = array_slot(h, n, i);
            if v.is_hole() { mask |= (1 as u32) << i; } else { items.push(v); }
        }
        if items.len + 4 <= n.count {
            if items.len + 1 <= width {
                set_slot(h, n.start, bitmap_header(mask, 0));
                for v, i in items { set_slot(h, n.start + 1 + i, v); }
                n.function |= array_flag::Bitmap;
            } else {
                e.growth.push(ArrayGrowth { start: n.start, owner: o as u32, extra: items.len + 1 - width });
            }
            return;
        }
    }
    if packed { e.growth.push(ArrayGrowth { start: n.start, owner: o as u32, extra: n.count - width }); }
}

// Growth is bounded by the logical rows already reserved. Restore space
// from right to left so no unread row is overwritten and the same run
// remains adjacent to the tail for the next metered append.
fn expand_arrays(e: Evacuation&, h: Heap&) {
    sort(e.growth) { a, b => a.start < b.start };
    var extra: i64 = 0;
    for i in e.growth.len { extra += e.growth[i].extra; e.growth[i].extra = extra; }
    var end = h.values.len;
    // Oversized private arenas can keep their split representation.
    // No node or sentinel may acquire a truncated row index.
    if extra > 4294967295 - end { e.growth.clear(); return; }
    h.values.resize(end + extra, js_hole());
    e.omitted -= extra;
    var i = e.growth.len;
    while i > 0 {
        i -= 1;
        let g = e.growth[i];
        var n = node(h, g.owner);
        let start = moved_row(e.values[..], e.floor.values, g.start);
        n.start = start as u32;
        let prefix = min(n.count, 32);
        let header = slot(h, start);
        let saved = popcount(header.payload()) - 1;
        let after = start + prefix - saved;
        // The suffix beyond bit 31 moves with the intervening runs.
        h.values[(after + extra)..(end + extra)].move_from(h.values[after..end]);
        end = start;
        let before = if i == 0 { 0 } else { e.growth[i - 1].extra };
        let plain = extra - before == saved;
        extra = before;
        let dest = start + before;
        // Primary links slid with values. Only fill links still need fixing.
        let index = fill_index(header);
        if index != 0 {
            let at = h.fills[index - 1].start;
            for j in saved + 1 { relink(e, h.filled[at + j]); }
        }
        var mask:  u32         = 0;
        var items: Value[..32] = [];
        for j in prefix {
            let v = array_slot(h, n, j);
            if !plain && v.is_hole() { mask |= (1 as u32) << j; } else { items.push(v); }
        }
        if plain { node_mut(h, g.owner).function &= ~array_flag::Bitmap; }
        else { set_slot(h, dest, bitmap_header(mask, 0)); }
        let first = if plain { dest } else { dest + 1 };
        for v, j in items { set_slot(h, first + j, v); }
    }
}

// A growth affects every later run, including shape overflow and
// activation slots. Zero-width runs can also point to the end sentinel.
inline fn moved_value(e: const Evacuation&, r: i64) -> i64 {
    let row = moved_row(e.values[..], e.floor.values, r);
    if e.growth.len == 0 || r <= e.growth[0].start { return row; }
    var lo: i64 = 0;
    var hi = e.growth.len;
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if e.growth[mid].start < r { lo = mid; } else { hi = mid; }
    }
    return row + e.growth[lo].extra;
}
fn trace_bitmap(e: Evacuation&, h: const Heap&, n: const Node&) {
    let header = slot(h, n.start);
    let saved = popcount(header.payload()) - 1;
    if n.start >= e.floor.values { e.omitted += saved; }
    let end = n.start + n.count - saved;
    keep_run(e, n.start, end, false);
    if fill_index(header) == 0 {
        for r in max(e.floor.values, n.start + 1)..end { mark(e, h, slot(h, r)); }
    } else {
        // Preserve logical order across the two runs. Primary rows
        // below the floor are already roots and are scanned separately.
        for i in n.count {
            let k = bitmap_offset(header.payload(), i);
            if k < 0 || n.start + k >= e.floor.values { mark(e, h, array_slot(h, n, i)); }
        }
    }
}
fn trace_node(e: Evacuation&, heap: const Heap&, o: i64) {
    let n .= node(heap, o);
    // A mapped cell's arguments object is a weak link (mark_cells).
    if n.kind == node_kind::MappedBinding && o >= e.floor.nodes { e.cells.push(o); } else { mark(e, heap, n.value); }
    // A private bridge token can remember a string for a shorter reply.
    // Equal imports may already keep another copy alive as a map key.
    if !weak_payload(n) { mark(e, heap, n.namespace_value); }
    if n.kind == node_kind::Object && !n.initialized() && n.key_count() >= 3 {
        mark(e, heap, inline_field(n, 2));
        if !n.indexed() && n.key_count() >= 4 { mark(e, heap, inline_field(n, 3)); }
    }
    let tags = n.link_tags();
    if tags & meta_bits::Object != 0 { mark_link(e, heap, n.metadata(heap.extras)); }
    if tags & parent_bits::Mask == parent_bits::Object { mark_object(e, n.parent_payload(heap.extras)); }
    if n.kind == node_kind::Collection && weak_flavor(n.length) && weak_owner(e, o) { trace_weak(e, heap, o); }
    else if n.kind == node_kind::Collection {
        let used = n.function * entry_stride(n.length);
        mark_values(e, heap, n.start, used);
        keep_run(e, n.start + used, n.start + n.count, true);
    }
    else if bitmap_array(n) { trace_bitmap(e, heap, n); }
    else if snapshot::has_values(n) { mark_values(e, heap, n.start, n.count); }
    if e.waiting.len != 0 { mark_waiting(e, heap, o); }
    if snapshot::shaped(n) { mark_values(e, heap, n.keys, n.key_capacity(heap.extras)); } else if snapshot::record_run(n) { mark_properties(e, heap, n.keys, n.key_capacity(heap.extras)); }
    if n.kind == node_kind::Generator || n.kind == node_kind::Promise { mark_cont(e, n.function); }
}
fn trace_cont(e: Evacuation&, heap: const Heap&, r: i64) {
    match cont_row(heap, r) {
        Activation x => { mark_conts(e, x.a.frames, x.a.frame_capacity); mark_conts(e, x.a.handlers, x.a.handler_capacity); mark_values(e, heap, x.a.values, x.a.capacity); },
        Saved x => { mark(e, heap, x.h.value); },
        Promise x => { mark(e, heap, x.p.result); mark_cont(e, x.p.first); mark_cont(e, x.p.last); mark_cont(e, x.p.activation); },
        Reaction x => { mark_object(e, x.r.target); mark_cont(e, x.r.next); mark(e, heap, x.r.success); mark(e, heap, x.r.failure); },
        Frame x => { mark(e, heap, x.f.callee); mark(e, heap, x.f.receiver); mark(e, heap, x.f.input); mark(e, heap, x.f.output); },
    }
}
// The node rows reachable from v by the links this pass follows, with no
// floor (light-cljs-919: form_ops.goose's seal walk): afterwards e.nodes[r]
// is nonzero for every row r that v reaches, image rows included. A mapped
// parameter cell's arguments object counts as reached. Nothing is moved,
// rewritten or charged; e is the caller's scratch.
fn reach(e: Evacuation&, heap: const Heap&, v: Value) {
    let lengths = tops(heap);
    e.nodes.resize(lengths.nodes + 1, 0); e.values.resize(lengths.values / 64 + 1, ValueBlock {}); e.properties.resize(lengths.properties + 1, 0);
    e.strings.resize(lengths.strings + 1, 0); e.units.resize(lengths.units / 64 + 1, ValueBlock {}); e.latin1.resize(lengths.latin1 / 64 + 1, ValueBlock {});
    e.accessors.resize(lengths.accessors + 1, 0); e.conts.resize(lengths.conts + 1, 0);
    mark(e, heap, v);
    var resolved: i64 = 0;
    while true {
        while e.work.len > 0 || e.pending.len > 0 {
            while e.work.len > 0 { let o = e.work.pop(); trace_node(e, heap, o); }
            while e.pending.len > 0 { let r = e.pending.pop(); trace_cont(e, heap, r); }
        }
        if resolved == e.cells.len { break; }
        while resolved < e.cells.len { mark_object(e, node(heap, e.cells[resolved]).value.id()); resolved += 1; }
    }
}
fn mark_frame(e: Evacuation&, heap: const Heap&, f: const Frame&) { mark(e, heap, f.callee); mark(e, heap, f.receiver); mark(e, heap, f.input); mark(e, heap, f.output); }
// Node rows row..row + count, whole.
fn mark_range(e: Evacuation&, row: i64, count: i64) { for r in max(row, e.floor.nodes)..(row + count) { mark_object(e, r); } }
fn mark_roots(evac: Evacuation&, owner: const Job&) {
    let e .= owner_ref(evac); let job .= job_const_view(owner);
    let heap .= job.heap;
    for o in e.floor.nodes {
        if heap.omitted != 0 { prepare_array(e, heap, o, false); }
        trace_node(e, heap, o);
    }
    for r in e.floor.values {
        if e.weak_fixed.len == 0 || !e.weak_fixed[r] { mark(e, heap, heap.values[r]); }
    }
    for r in e.floor.properties { let p = heap.properties[r]; mark(e, heap, p.key); mark(e, heap, p.value); }
    for r in e.floor.accessors { let p = heap.accessors[r]; mark_link(e, heap, p.get); mark_link(e, heap, p.set); }
    for r in e.floor.conts { trace_cont(e, heap, r); }
    for s in heap.shapes { mark(e, heap, s.key); }
    for v in heap.constants { mark(e, heap, v); }
    mark(e, heap, heap.global); mark(e, heap, heap.call_method); mark(e, heap, heap.pending); mark(e, heap, heap.proxy_at); mark(e, heap, heap.proxy_key);
    // The Symbol.for registry keeps every registered symbol (light-cljs-885).
    mark(e, heap, heap.registry);
    for f in job.frames { mark_frame(e, heap, f); }
    for v in job.locals { mark(e, heap, v); }
    for v in job.operands { mark(e, heap, v); }
    for h in job.handlers { mark(e, heap, h.value); }
    mark(e, heap, job.result); mark(e, heap, job.lexicals); mark(e, heap, job.root_receiver); mark(e, heap, job.entry); mark(e, heap, job.rejection_observer);
    for v in job.effect_args { mark(e, heap, v); }
    mark_frame(e, heap, job.effect_frame);
    for t in job.queue[job.queue_head..] { mark_object(e, t.target); if t.thenable != no_row() { mark_object(e, t.thenable); } mark(e, heap, t.value); mark(e, heap, t.callback); }
    for r in job.rejections { mark_object(e, r); }
    for t in job.templates { mark_object(e, t.object); }
    for c in job.cell_rows { mark_range(e, c.row, c.count); }
    var i: i64 = 0;
    while i + 1 < job.foreign.len { mark_range(e, job.foreign[i], job.foreign[i + 1] - job.foreign[i]); i += 2; }
    for w in job.writes { mark(e, heap, w.key); if job.logged_values { mark(e, heap, w.value); } }
}

// Mapped parameter cells (light-cljs-867; source_vm.goose, "Mapped
// arguments objects"). While index i of an arguments object is mapped, the
// object's own property is the parameter's truth and its cell names the
// object, so a closure that kept one parameter would keep every argument,
// the map and the other cells. That link is weak here: trace_node lists a
// mapped cell above the floor instead of marking its object, and each
// listed cell's current value is marked in its place, which may reach the
// object after all (a parameter holding its own arguments object) or other
// cells, so marking repeats until no cell is left to resolve. An object
// still unmarked then is unreachable but through its cells: each of them
// becomes an ordinary binding holding the value it resolved (detach_cells,
// as unmapping leaves it), and the object, its map and whatever only they
// held are discarded. An object some root reaches keeps its cells mapped,
// and the value marked for them is its own property, which it reaches
// anyway. A cell below the floor is not the job's to change and marks its
// object as before. Only the collection pays: the VM's mapped paths are
// unchanged, and code without mapped objects lists no cells.
inline fn marked_node(e: const Evacuation&, r: i64) -> bool { return r < e.floor.nodes || e.nodes[r - e.floor.nodes] & 1 != 0; }
// Mapped cell c's value, as mapped_value finds it (its object's element, or
// the own data property of the key the cell keeps), but without charging the
// job's work: the collection is not the job's work, and a job at its work
// limit still collects. A cell whose property is gone is a broken invariant.
fn cell_value(heap: const Heap&, c: i64) -> Value {
    let o: i64 = node(heap, c).value.id(); let i: i64 = node(heap, c).length;
    let v = object_element(heap, o, i);
    if !v.is_hole() { return v; }
    let k = node(heap, c).namespace_value;
    var found = js_undefined(); var hit = false;
    if k.is_string() {
        let w = key_word(k);
        if node(heap, o).initialized() {
            var r: i64 = node(heap, o).key_count();
            while r > 0 && !hit { r -= 1; let p = dict_at(heap, o, r); if key_word(p.key) == w { found = p.value; hit = true; } }
        } else {
            var at: i64 = node(heap, o).shape_id();
            while at != 0 && !hit { let s .= shape_row(heap, at); if key_word(s.key) == w { found = slot_value(heap, o, s.count - 1); hit = true; } at = s.parent; }
        }
    }
    if !hit || is_accessor(found) { abort("reclamation could not read a mapped parameter"); }
    return found;
}
// Resolves the listed cells from `resolved` on; returns how many are.
fn mark_cells(e: Evacuation&, heap: const Heap&, resolved: i64) -> i64 {
    var at = resolved;
    while at < e.cells.len {
        let c = e.cells[at]; at += 1;
        var v = js_undefined();
        if !marked_node(e, node(heap, c).value.id()) { v = cell_value(heap, c); mark(e, heap, v); }
        e.kept_values.push(v);
    }
    return at;
}
fn detach_cells(e: const Evacuation&, heap: Heap&) {
    for c, k in e.cells { if !marked_node(e, node(heap, c).value.id()) { detach_cell(heap, c, e.kept_values[k]); } }
}
// After marking: entry i becomes the number of marked rows before floor + i,
// the extra last entry their total. Discard all waiting heads here,
// including those on keys that never became reachable.
fn number(marks: u32[>..]&) {
    var total: u32 = 0;
    for i in marks.len - 1 { let m = marks[i]; marks[i] = total; total += m & 1; }
    marks[marks.len - 1] = total;
}
// Substrings can overlap, even across many blocks. Mark both partial
// words and record the exclusive end of the intervening whole words in
// the first word's spare counter. This takes constant time per range.
fn mark_text(blocks: ValueBlock[:], start: i64, end: i64) {
    if start >= end { return; }
    let first = start >> 6;
    let last = end >> 6;
    let left = ~(0 as u64) << (start & 63);
    let right = ((1 as u64) << (end & 63)) - 1;
    if first == last { blocks[first].live |= left & right; return; }
    blocks[first].live |= left;
    blocks[first].before = max(blocks[first].before, last as u32);
    blocks[last].live |= right;
}

// Resolve the union of the ranges while replacing the end indices with
// the prefix counts used to relocate string headers. Empty substrings
// may still name the sentinel at the end of an exact multiple of 64.
fn number_units(blocks: ValueBlock[>..]&) {
    var stop:  u32 = 0;
    var total: u32 = 0;
    for i in blocks.len {
        let word .= blocks[i];
        if i < stop { word.live = ~(0 as u64); }
        stop = max(stop, word.before);
        word.before = total;
        total += popcount(word.live) as u32;
    }
}
inline fn kept(marks: const u32[:], floor: i64, r: i64) -> bool { return r < floor || marks[r - floor + 1] != marks[r - floor]; }
// A row's (or a run's start's, kept or not) place after the slide.
inline fn moved_row(marks: const u32[:], floor: i64, r: i64) -> i64 { return if r < floor { r } else { floor + marks[r - floor] }; }
// A link to a row the pass kept.
fn link(marks: const u32[:], floor: i64, r: i64) -> i64 {
    if !kept(marks, floor, r) { abort("reclamation reached a link to a row it did not keep"); }
    return moved_row(marks, floor, r);
}
fn node_link(e: const Evacuation&, r: u32) -> u32 { return link(e.nodes[..], e.floor.nodes, r) as u32; }
fn cont_link(e: const Evacuation&, r: u32) -> u32 { return if r == no_row() { r } else { link(e.conts[..], e.floor.conts, r) as u32 }; }
// The rewrite changes a row only where a link moves, so a row whose links
// all stay keeps its exact bytes (the worker reset compares image rows byte
// for byte, padding included). Each relink rewrites in place and returns
// whether anything changed.
fn reseat(x: u32&, to: i64) -> bool {
    if x == to { return false; }
    x = to as u32; return true;
}
// Before the first gap every row is live and its number is unchanged.
// Symbols encode the node row plus a nonnegative bias. Accessors have
// their own numbering, so always check those. Scalars never need a fixup.
inline fn relink(e: const Evacuation&, v: Value&) -> bool {
    if v.payload() < e.stable && !v.is_accessor() { return false; }
    return relocate(e, v);
}
fn relocate(evac: const Evacuation&, v: Value&) -> bool {
    let e .= evac_view(evac);
    match v.parts() {
        Object x => { if x.o >= e.floor.nodes { let r = node_link(e, x.o); if r != x.o { v = object(r); return true; } } },
        Symbol => { let o = symbol_node(v); if o >= e.floor.nodes { let r = node_link(e, o as u32); if r != o { v = symbol_at(r); return true; } } },
        BigInt x => { if x.b >= e.floor.strings { let r = link(e.strings[..], e.floor.strings, x.b); if r != x.b { v = bigint_value(r as u32); return true; } } },
        String x => { if x.s >= e.floor.strings { let r = link(e.strings[..], e.floor.strings, x.s); if r != x.s { v = string_value(r as u32); return true; } } },
        Accessor x => { if x.a >= e.floor.accessors { let r = link(e.accessors[..], e.floor.accessors, x.a); if r != x.a { v = accessor_value(r as u32); return true; } } },
        _ => {},
    }
    return false;
}
inline fn weak_payload(n: const Node&) -> bool {
    return n.kind == node_kind::JsSymbol && n.function != 0;
}
// A weak link becomes undefined when only it named the row.
fn relink_weak(e: const Evacuation&, v: Value&) -> bool {
    let dead = match v.parts() { Object x => !kept(e.nodes[..], e.floor.nodes, x.o), Symbol => symbol_node(v) >= 0 && !kept(e.nodes[..], e.floor.nodes, symbol_node(v)), String x => !kept(e.strings[..], e.floor.strings, x.s), BigInt x => !kept(e.strings[..], e.floor.strings, x.b), _ => false };
    if dead { v = js_undefined(); return true; }
    return relink(e, v);
}
fn relink(e: const Evacuation&, n: Node&, extras: NodeExtra[:]) -> bool {
    var changed = relink(e, n.value);
    if n.kind == node_kind::Object && !n.initialized() && n.key_count() >= 3 {
        for i in 2..min(inline_slots(n), n.key_count()) {
            var v = inline_field(n, i);
            if relink(e, v) { store_extra(n, i, v); changed = true; }
        }
    }
    let moved = if weak_payload(n) { relink_weak(e, n.namespace_value) } else { relink(e, n.namespace_value) };
    changed = moved || changed;
    // Relocation cannot change either tag. Rewrite just the payloads.
    let tags = n.link_tags();
    if n.packed_pair() {
        // The slide only moves rows down. Both payloads still fit, even
        // after restoring the bias of a relocated symbol.
        let parent = node_link(e, n.link & 65535);
        var meta = n.metadata(extras);
        relink(e, meta);
        changed = reseat(n.link, parent | (meta.payload() << 16)) || changed;
    } else if tags & parent_bits::Mask == parent_bits::Object {
        if n.extended() { let p .= extras[n.link].parent; changed = reseat(p, node_link(e, p)) || changed; }
        else { changed = reseat(n.link, node_link(e, n.link)) || changed; }
    }
    if !n.packed_pair() && tags & meta_bits::Object != 0 {
        var v = n.metadata(extras);
        if relink(e, v) {
            if n.extended() { extras[n.link].meta = v.payload(); } else { n.link = v.payload(); }
            changed = true;
        }
    }
    if snapshot::has_values(n) { changed = reseat(n.start, moved_value(e, n.start)) || changed; }
    if snapshot::shaped(n) { changed = reseat(n.keys, moved_value(e, n.keys)) || changed; } else if snapshot::record_run(n) { changed = reseat(n.keys, moved_row(e.properties[..], e.floor.properties, n.keys)) || changed; }
    if n.kind == node_kind::Generator || n.kind == node_kind::Promise { changed = reseat(n.function, cont_link(e, n.function)) || changed; }
    return changed;
}
fn relink(e: const Evacuation&, p: Property&) -> bool { let a = relink(e, p.key); let b = relink(e, p.value); return a || b; }
fn relink(e: const Evacuation&, p: Pair&) -> bool { let a = relink(e, p.get); let b = relink(e, p.set); return a || b; }
fn relink(e: const Evacuation&, s: Str&) -> bool { return reseat(s.start, if s.wide { moved_row(e.units[..], e.floor.units, s.start) } else { moved_row(e.latin1[..], e.floor.latin1, s.start) }); }
fn relink(e: const Evacuation&, f: SavedFrame&) -> bool {
    var changed = relink(e, f.callee); changed = relink(e, f.receiver) || changed; changed = relink(e, f.input) || changed; changed = relink(e, f.output) || changed; return changed;
}
fn relink(e: const Evacuation&, f: Frame&) -> bool {
    var changed = relink(e, f.callee); changed = relink(e, f.receiver) || changed; changed = relink(e, f.input) || changed; changed = relink(e, f.output) || changed; return changed;
}
fn relink(e: const Evacuation&, c: Cont&) -> bool {
    var changed = false;
    let m: Cont = match c {
        Activation x => {
            var a = x.a;
            if a.frame_capacity > 0 { changed = reseat(a.frames, cont_link(e, a.frames)) || changed; }
            if a.handler_capacity > 0 { changed = reseat(a.handlers, cont_link(e, a.handlers)) || changed; }
            changed = reseat(a.values, moved_value(e, a.values)) || changed;
            Cont.Activation { a: a }
        },
        Saved x => { var h = x.h; changed = relink(e, h.value); Cont.Saved { h: h } },
        Promise x => {
            var p = x.p;
            changed = relink(e, p.result); changed = reseat(p.first, cont_link(e, p.first)) || changed; changed = reseat(p.last, cont_link(e, p.last)) || changed; changed = reseat(p.activation, cont_link(e, p.activation)) || changed;
            Cont.Promise { p: p }
        },
        Reaction x => { var r = x.r; changed = reseat(r.target, node_link(e, r.target)); changed = reseat(r.next, cont_link(e, r.next)) || changed; changed = relink(e, r.success) || changed; changed = relink(e, r.failure) || changed; Cont.Reaction { r: r } },
        Frame x => { var f = x.f; changed = relink(e, f); Cont.Frame { f: f } },
    };
    if changed { c = m; }
    return changed;
}
// Rewrite rows from..floor in place and slide the kept rows above the floor
// down; returns how many rows the table lost.
fn slide<T>(e: const Evacuation&, rows: T[>..]&, marks: const u32[:], floor: i64, from: i64) -> i64 {
    let len = rows.len;
    for r in from..floor { relink(e, rows[r]); }
    for r in floor..len {
        let i = r - floor;
        if marks[i + 1] != marks[i] { let to = floor + marks[i]; if to != r { rows[to] = rows[r]; } relink(e, rows[to]); }
    }
    let count = floor + marks[len - floor];
    rows.resize(count); return len - count;
}
// Copy whole runs in increasing address order. Source and destination
// can overlap. The Latin-1 table keeps a spare tail, while UTF-16 shrinks.
fn slide_text<T>(rows: T[:], blocks: const ValueBlock[:], floor: i64) -> i64 {
    var dest = floor;
    for word, i in blocks {
        var mask = word.live;
        while mask != 0 {
            let offset = ctz(mask);
            let holes = ~(mask >> offset);
            let width = if holes == 0 { 64 } else { ctz(holes) };
            let start = floor + (i << 6) + offset;
            if dest != start { rows[dest..(dest + width)].move_from(rows[start..(start + width)]); }
            dest += width;
            if offset + width == 64 { break; }
            mask &= ~(0 as u64) << (offset + width);
        }
    }
    return dest;
}
// add_latin1 past a collection: over the spare tail first.
fn reuse_latin1(heap: Heap&, bytes: const u8[:]) -> i64 {
    let at = latin1_len(heap); let n = min(bytes.len, heap.latin1_spare);
    for i in n { heap.latin1[at + i] = bytes[i]; }
    heap.latin1_spare -= n;
    if n < bytes.len { heap.latin1.append(bytes[n..]); }
    return at;
}
fn reindex(e: const Evacuation&, heap: Heap&) {
    if heap.keys.len == 0 { return; }
    var old: KeySlot[>..] = [];
    for k in heap.keys { if k.row != no_row() { old.push(k); } }
    for i in heap.keys.len { heap.keys[i] = KeySlot {}; }
    var count: i64 = 0;
    for k in old {
        if !kept(e.strings[..], e.floor.strings, k.row) { continue; }
        index_slot(heap.keys, moved_row(e.strings[..], e.floor.strings, k.row) as u32, k.hash); count += 1;
    }
    heap.interned = count; heap.image_written = true;
}
fn rewrite_job(evac: const Evacuation&, owner: Job&) {
    let e .= evac_view(evac); let job .= owner_ref(owner);
    let heap .= job.heap;
    relink(e, heap.global); relink(e, heap.call_method); relink(e, heap.pending); relink(e, heap.proxy_at); relink(e, heap.proxy_key); relink(e, heap.registry);
    for i in heap.shapes.len { relink(e, heap.shapes[i].key); }
    for i in heap.name_sites.len { heap.name_sites[i] = NameBlock {}; }
    heap.resolution.completed_epoch = 0; heap.resolution.completed_end = 0;
    for i in heap.demand_sites.len { heap.demand_sites[i] = DemandSite {}; }
    for i in heap.shape_sites_cache.len { heap.shape_sites_cache[i] = ShapeSite {}; }
    for i in heap.field_cache.len { heap.field_cache[i] = FieldSite {}; }
    for i in heap.dictionary_sites.len { heap.dictionary_sites[i] = 0; }
    heap.dict_dir.clear(); heap.dict_buckets.clear();
    invalidate_resolution_caches(heap);
    for i in heap.initializers.len { heap.initializers[i] = Initializer {}; }
    for i in heap.transition_cache.len { heap.transition_cache[i] = 0; }
    for i in heap.constants.len { relink(e, heap.constants[i]); }
    for i in job.frames.len { relink(e, job.frames[i]); }
    for i in job.locals.len { relink(e, job.locals[i]); }
    for i in job.operands.len { relink(e, job.operands[i]); }
    for i in job.handlers.len { relink(e, job.handlers[i].value); }
    relink(e, job.result); relink(e, job.lexicals); relink(e, job.root_receiver); relink(e, job.entry); relink(e, job.rejection_observer);
    for i in job.effect_args.len { relink(e, job.effect_args[i]); }
    relink(e, job.effect_frame);
    for i in job.writes.len { relink_weak(e, job.writes[i].object); relink(e, job.writes[i].key); if job.logged_values { relink(e, job.writes[i].value); } else { relink_weak(e, job.writes[i].value); } }
    // The promise queue keeps its tasks from the head on.
    var tasks: Task[>..] = [];
    for t in job.queue[job.queue_head..] { var u = t; u.target = node_link(e, t.target); if t.thenable != no_row() { u.thenable = node_link(e, t.thenable); } relink(e, u.value); relink(e, u.callback); tasks.push(u); }
    job.queue.clear(); job.queue.append(tasks); job.queue_head = 0;
    for i in job.rejections.len { job.rejections[i] = node_link(e, job.rejections[i]); }
    for i in job.templates.len { job.templates[i].object = node_link(e, job.templates[i].object); }
    for i in job.cell_rows.len { job.cell_rows[i].row = moved_row(e.nodes[..], e.floor.nodes, job.cell_rows[i].row); }
    for i in job.foreign.len { job.foreign[i] = moved_row(e.nodes[..], e.floor.nodes, job.foreign[i]) as u32; }
}
// The first gap in the numbered table, or its end if all rows survived.
fn first_gap(marks: const u32[:], floor: i64) -> i64 {
    for i in marks.len - 1 { if marks[i + 1] == marks[i] { return floor + i; } }
    return floor + marks.len - 1;
}
// Rebuild the index of every Map, Set, WeakMap and WeakSet (light-cljs-943,
// light-cljs-945) one of whose live
// keys is an object (but a keyword form, which hashes by its name) or a
// symbol row that the slide moved: those hash by their rows. A collection
// below `owned` is one the job may not write, an image row, whose keys are
// image rows that never move. Charges nothing, as the collection does not.
fn rehash_collections(heap: Heap&, owned: i64, moved: i64) {
    if moved >= heap.nodes.len { return; }
    for o in min(owned, heap.nodes.len)..heap.nodes.len {
        if node(heap, o).kind != node_kind::Collection || node(heap, o).count == 0 { continue; }
        let n = node(heap, o);
        let flavor: i64 = n.length; let stride = entry_stride(flavor); let start: i64 = n.start; let used: i64 = n.function;
        var stale = false; var p: i64 = 0;
        while !stale && p < used {
            let k = slot(heap, start + p * stride);
            match k.parts() { Object x => { stale = x.o >= moved && !keyword_key(heap, x.o); }, Symbol => { stale = symbol_node(k) >= moved; }, _ => {} }
            p += 1;
        }
        if stale { reindex_run(heap, o); heap.rehashes += 1; }
    }
}
// Live buffer owners are still in allocation order. Slide each byte
// range to the left once, preserving any unmaterialized zero suffix.
// Views use relative offsets so aliases need only the usual value relink.
fn compact_buffers(h: Heap&) {
    var cursor: i64 = 0; var written: i64 = 0;
    for i in h.nodes.len {
        if node(h, i).kind != node_kind::ArrayBuffer { continue; }
        let at: i64 = node(h, i).start; let len: i64 = node(h, i).length;
        let used = min(len, max(0, h.buffer_data.len - at));
        assert(cursor <= at);
        if cursor < at {
            for j in used { h.buffer_data[cursor + j] = h.buffer_data[at + j]; }
            node_mut(h, i).start = cursor as u32;
        }
        if used > 0 { written = cursor + used; }
        cursor += len;
    }
    h.buffer_end = cursor; h.buffer_data.resize(written);
}
// The collection, at a safe point (run_claimed). Only the heap's one live
// job collects, and only a job that armed (start, resume_stack).
fn reclaim(job: Job&) {
    let heap .= job.heap; heap.reclaim = false;
    if !job.reclaimable || !job.registered || heap.live_jobs != 1 || heap.fault != Fault.None { return; }
    var e = Evacuation { omitted: min(job.floor.omitted, heap.omitted), floor: job.floor, weak_floor: max(job.protected_nodes, job.owned_nodes) };
    e.weak_foreign.append(job.foreign);
    // Rows below the write boundary are never the job's to move.
    e.floor.nodes = max(e.floor.nodes, max(job.owned_nodes, job.protected_nodes));
    let lengths = tops(heap);
    e.floor = Tops { omitted: e.omitted, nodes: min(e.floor.nodes, lengths.nodes), values: min(e.floor.values, lengths.values), properties: min(e.floor.properties, lengths.properties), units: min(e.floor.units, lengths.units), strings: min(e.floor.strings, lengths.strings), latin1: min(e.floor.latin1, lengths.latin1), shapes: lengths.shapes, accessors: min(e.floor.accessors, lengths.accessors), conts: min(e.floor.conts, lengths.conts) };
    e.nodes.resize(lengths.nodes - e.floor.nodes + 1, 0); e.values.resize((lengths.values - e.floor.values) / 64 + 1, ValueBlock {}); e.properties.resize(lengths.properties - e.floor.properties + 1, 0);
    e.strings.resize(lengths.strings - e.floor.strings + 1, 0); e.units.resize((lengths.units - e.floor.units) / 64 + 1, ValueBlock {}); e.latin1.resize((lengths.latin1 - e.floor.latin1) / 64 + 1, ValueBlock {});
    e.accessors.resize(lengths.accessors - e.floor.accessors + 1, 0); e.conts.resize(lengths.conts - e.floor.conts + 1, 0);
    mark_roots(e, job);
    var resolved: i64 = 0;
    while true {
        while e.work.len > 0 || e.pending.len > 0 {
            while e.work.len > 0 {
                let o = e.work.pop();
                if job.pack_arrays || heap.omitted != 0 { prepare_array(e, heap, o, job.pack_arrays); }
                trace_node(e, heap, o);
            }
            while e.pending.len > 0 { let r = e.pending.pop(); trace_cont(e, heap, r); }
        }
        if resolved == e.cells.len { break; }
        resolved = mark_cells(e, heap, resolved);
    }
    sweep_weak(e, heap);
    detach_cells(e, heap);
    number(e.nodes); number(e.values); number(e.properties); number(e.strings); number_units(e.units); number_units(e.latin1); number(e.accessors); number(e.conts);
    let moved = first_gap(e.nodes[..], e.floor.nodes);
    e.stable = min(moved, first_gap(e.strings[..], e.floor.strings));
    // A compiler handle can escape an invocation through a closure or a
    // returned data structure. Wait for the weak-key fixed point before
    // notifying the host, then rebase the surviving weak row numbers.
    var retained: i64 = 0;
    for row in heap.tokens {
        if kept(e.nodes[..], e.floor.nodes, row) {
            heap.tokens[retained] = moved_row(e.nodes[..], e.floor.nodes, row) as u32;
            retained += 1;
        } else { heap.released.push(node(heap, row).function); }
    }
    heap.tokens.resize(retained);
    // Every table keeps its rows' order, so a run whose rows are all kept
    // stays a run and an earlier row stays earlier.
    slide_values(e, heap.values);
    if e.growth.len != 0 { expand_arrays(e, heap); }
    if heap.fills.len != 0 { slide_fills(e, heap); }
    heap.omitted = e.omitted;
    slide_nodes(e, heap);
    if heap.buffer_end > 0 { compact_buffers(heap); }
    heap.property_rows -= slide(e, heap.properties, e.properties[..], e.floor.properties, 0);
    slide(e, heap.accessors, e.accessors[..], e.floor.accessors, 0);
    slide(e, heap.conts, e.conts[..], e.floor.conts, 0);
    slide(e, heap.strings, e.strings[..], e.floor.strings, e.floor.strings);
    let wide = slide_text(heap.units[..], e.units[..], e.floor.units);
    heap.units.resize(wide);
    let narrow = slide_text(heap.latin1[..], e.latin1[..], e.floor.latin1);
    heap.latin1_spare += latin1_len(heap) - narrow;
    reindex(e, heap);
    rewrite_job(e, job);
    rehash_collections(heap, max(job.owned_nodes, job.protected_nodes), moved);
    heap.reclaims += 1;
    set_margins(heap);
}

// Fixed runs and deferred expansions may still need a fill. Check
// the weak owner and exact back-link before moving any nodes.
fn slide_fills(e: const Evacuation&, h: Heap&) {
    var entries: i64 = 0;
    var slots:   i64 = 0;
    for x, i in h.fills {
        if x.owner >= h.nodes.len || !kept(e.nodes[..], e.floor.nodes, x.owner) { continue; }
        let n .= node(h, x.owner);
        if !bitmap_array(n) { continue; }
        let start = moved_value(e, n.start);
        let header = slot(h, start);
        if fill_index(header) != i + 1 { continue; }
        var used = false;
        for j in popcount(header.payload()) { if !h.filled[x.start + j].is_hole() { used = true; break; } }
        if !used { set_slot(h, start, bitmap_header(header.payload(), 0)); continue; }
        h.fills[entries] = ArrayFill { owner: node_link(e, x.owner), start: slots as u32 };
        entries += 1;
        set_slot(h, start, bitmap_header(header.payload(), entries));
        for j in popcount(header.payload()) {
            h.filled[slots] = h.filled[x.start + j];
            relink(e, h.filled[slots]);
            slots += 1;
        }
    }
    h.fills.resize(entries); h.filled.resize(slots);
}

// Extension allocation order can differ from node order. Keep old
// owners through the node slide, then compact extensions in their own
// order and repair both directions. The owner is never a marking edge.
fn slide_nodes(e: const Evacuation&, h: Heap&) {
    let floor = e.floor.nodes; let marks = e.nodes[..];
    for r in floor { relink(e, h.nodes[r], h.extras); }
    for r in floor..h.nodes.len {
        if !kept(marks, floor, r) { continue; }
        let to = moved_row(marks, floor, r);
        if to != r { h.nodes[to] = h.nodes[r]; }
        relink(e, h.nodes[to], h.extras);
    }
    h.nodes.resize(moved_row(marks, floor, h.nodes.len));
    var dest: i64 = 0;
    for i in h.extras.len {
        var x = h.extras[i];
        if !kept(marks, floor, x.owner) { continue; }
        x.owner = moved_row(marks, floor, x.owner) as u32;
        let n .= h.nodes[x.owner]; assert(n.extended() && n.link == i);
        h.extras[dest] = x; n.link = dest as u32; dest += 1;
    }
    h.extras.resize(dest);
}
