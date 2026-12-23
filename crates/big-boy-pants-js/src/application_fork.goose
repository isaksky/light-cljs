import std;
import .session_common;
import .service_image;
import .templates;
import .reclaim;

namespace forks;

// Private to a single compiler and its prepared children. The host must
// supply the same bindings in the same order and own no outstanding IDs.
// No native code, external handles, cache entries or allocator authorities
// cross the pipe. Only the service program prefix is shared by convention.
// Every mutable table is copied, even below the original GC floor.
struct Header {
    snapshot: snapshot::Header,
    omitted:  i64, fills: i64, filled: i64,
    base:     i64[28], templates: i64, cold: i64,
}
struct Body { start: u32, cold: u32 }
let scratch = 262144; // Block codec, header and bindings.

// Scratch for the largest validation scans. The code pass can have its
// occupancy bitmap and site-owner map live together. The property pass
// holds the string bitmap and a prototype path of up to nodes.len rows.
fn validation_bytes(n: i64[28]) -> i64 {
    return max(max(snapshot::code_scratch(n[4], n[21], n[25]), n[15] + 9 * n[6]), max(n[7], n[8]));
}

fn bindings(entry: source::Value, lexicals: source::Value) -> snapshot::Binding[2] {
    return [snapshot::Binding { id: 0, generation: 1, value: entry },
            snapshot::Binding { id: 1, generation: 1, value: lexicals }];
}

// The idle collection precedes image sizing. Bound its Evacuation tables
// while the entire donor is still charged. Each movable object and cont
// enters its work stack once. Each mapped parameter can save one value.
fn collection_bytes(h: const source::Heap&, floor: source::Tops) -> i64 {
    let t = source::tops(h);
    let nodes = t.nodes - floor.nodes; let conts = t.conts - floor.conts;
    let rows = nodes + conts + (t.properties - floor.properties) + (t.strings - floor.strings) + (t.accessors - floor.accessors);
    let blocks = (t.values - floor.values) / 64 + (t.units - floor.units) / 64 + (t.latin1 - floor.latin1) / 64 + 3;
    let maps = 4 * (rows + 5) + bytes_of([source::ValueBlock {}]).len * blocks;
    let pending = 8 * (nodes + conts) + (8 + bytes_of([source::js_undefined()]).len) * nodes;
    // Weak runs are exclusive. A waiting value uses two u32s per five
    // slots. The prefix bitmap and list of weak owners include base rows.
    let weak = 8 * (t.values / 5) + floor.values + 4 * t.nodes;
    // A growing bitmap run needs one sort record and at most its
    // omitted rows while the old fill table is still charged. Count
    // candidates before tracing, even if the owner will die.
    var growth: i64 = 0;
    if h.omitted > floor.omitted {
        for n in h.nodes {
            if !source::bitmap_array(n) || n.start < floor.values { continue; }
            let header = h.values[n.start];
            if n.count > 32 || source::fill_index(header) != 0 {
                growth += bytes_of([source::ArrayGrowth {}]).len + 8 * (popcount(header.payload()) - 1);
            }
        }
    }
    // Reindex copies occupied key slots. A dead token can add one DROP ID.
    return maps + pending + weak + growth + 8 * h.interned + bytes_of(h.tokens).len + scratch;
}

// Give the normal weak fixed point and compactor precisely the roots of
// an idle realm. No JS runs, and the previous request's result is dead.
fn collect(heap: source::Heap&, floor: source::Tops, entry: source::Value, lexicals: source::Value&, sites: source::TemplateSite[>..]&) {
    var job = source::Job { heap: heap, lexicals: lexicals, rejection_observer: entry };
    source::arm(job);
    job.floor = floor;
    job.registered = true;
    heap.live_jobs += 1;
    job.templates.append(sites);
    source::reclaim(job);
    lexicals = job.lexicals;
    sites.clear(); sites.append(job.templates);
    source::retire(job);
}

fn compatible(s: const snapshot::View&, prefix: const source::Ins[:], cold: const u32[:], sites: const source::TemplateSite[:], room: i64, base: i64[28]) -> bool {
    var control = snapshot::Control { bytes: room, work: 67108864 };
    // A job with pending reactions or detached execution cannot branch.
    // Settled promises (including the service's microtask helper) are data.
    for row in s.conts {
        match row {
            Activation, Frame, Saved, Reaction => { return false; },
            Promise x => { if x.p.state == promise_status::Pending { return false; } },
        }
    }
    if !snapshot::validate(s, control, cold, true, prefix, base[6], base[7]) { return false; }
    if s.bindings.len != 2 || !snapshot::object_of(s, s.bindings[0].value, node_kind::Closure) { return false; }
    let lex = s.bindings[1].value;
    if !lex.is_undefined() && !snapshot::object_of(s, lex, node_kind::Object) { return false; }
    for t in sites {
        if t.op >= s.header.ends[4] || snapshot::opcode_at(prefix, s.ops, t.op) != opcode::TemplateObject ||
            t.object >= s.nodes.len || s.nodes[t.object].kind != node_kind::Array ||
            s.nodes[t.object].function & array_flag::Frozen == 0 { return false; }
    }
    return true;
}

fn encode(heap: const source::Heap&, entry: source::Value, lexicals: source::Value, sites: const source::TemplateSite[:],
          base: i64[28], grant: i64, cap: i64, out: u8[>..]&) -> bool {
    let c .= heap.code;
    let h .= heap;
    let roots = bindings(entry, lexicals);
    let checkpoint = source::reserve_identity();
    let ends = snapshot::heap_ends(heap, roots);
    if ends[4] < base[4] { return false; }
    // The suffix Op rows remain live through both phases. Validation
    // finishes before we allocate the body list or any output blocks.
    let spare = grant - table_bytes(c, heap) - bytes_of(sites).len - scratch - source::op_bytes() * (ends[4] - base[4]);
    let bound = min(cap, spare - 8 * c.cold.len);
    if bound <= 0 || validation_bytes(ends) > spare { return false; }
    var ops: source::Op[>..] = [];
    source::export_ops(c, ops, base[4]);
    let s = snapshot::borrow(heap, ops, roots, checkpoint);
    if !compatible(s, c.ins[..base[4]], c.cold, sites, grant, base) { return false; }
    let header = Header { snapshot: s.header, omitted: h.omitted, fills: h.fills.len, filled: h.filled.len, base: base, templates: sites.len, cold: c.cold.len };
    var bodies: Body[>..] = [];
    for offset, id in c.cold { bodies.push(Body { start: c.functions[id].start, cold: offset }); }
    if !services::pack_bounded(out, [header], bound) || !services::pack_bounded(out, bodies, bound) || !services::pack_bounded(out, sites, bound) { return false; }
    if !services::pack_bounded(out, c.source_bytes[base[0]..], bound) { return false; }
    if !services::pack_bounded(out, c.functions[base[1]..], bound) { return false; }
    if !services::pack_bounded(out, c.constants[base[2]..], bound) { return false; }
    if !services::pack_bounded(out, c.children[base[3]..], bound) { return false; }
    if !services::pack_bounded(out, ops, bound) { return false; }
    if !services::pack_bounded(out, c.units[base[5]..], bound) { return false; }
    if !services::pack_bounded(out, h.nodes, bound) || !services::pack_bounded(out, h.extras, bound) { return false; }
    if !services::pack_bounded(out, h.values, bound) || !services::pack_bounded(out, h.fills, bound) || !services::pack_bounded(out, h.filled, bound) { return false; }
    if !services::pack_bounded(out, h.properties, bound) { return false; }
    if !services::pack_bounded(out, h.units, bound) { return false; }
    if !services::pack_bounded(out, h.constants, bound) { return false; }
    if !services::pack_bounded(out, h.source_bytes, bound) { return false; }
    if !services::pack_bounded(out, h.source_ranges, bound) { return false; }
    if !services::pack_bounded(out, roots, bound) { return false; }
    if !services::pack_bounded(out, c.strings[base[14]..], bound) { return false; }
    if !services::pack_bounded(out, h.strings, bound) { return false; }
    if !services::pack_bounded(out, s.latin1, bound) { return false; }
    if !services::pack_bounded(out, h.shapes, bound) { return false; }
    if !services::pack_bounded(out, h.accessors, bound) { return false; }
    if !services::pack_bounded(out, h.keys, bound) { return false; }
    if !services::pack_bounded(out, h.conts, bound) { return false; }
    if !services::pack_bounded(out, c.sites[base[21]..], bound) { return false; }
    if !services::pack_bounded(out, c.site_sources[base[22]..], bound) { return false; }
    if !services::pack_bounded(out, c.site_records[base[23]..], bound) { return false; }
    if !services::pack_bounded(out, c.patterns[base[24]..], bound) { return false; }
    if !services::pack_bounded(out, c.pattern_ops[base[25]..], bound) { return false; }
    if !services::pack_bounded(out, h.buffer_data, bound) { return false; }
    if !services::pack_bounded(out, h.locations, bound) { return false; }
    return true;
}

// Restore replaces rows directly, bypassing source::room. Charge against
// the receiver's allocator tops, which are independent of the GC floor.
// Limits.code counts compilation by one job, not installed program rows.
fn rows_fit(n: i64[28], top: source::Tops, limits: source::Limits, omitted: i64 = 0) -> bool {
    return n[6] - top.nodes <= limits.nodes && n[7] + omitted - top.values - top.omitted <= limits.values &&
        n[8] - top.properties <= limits.properties && n[15] - top.strings <= limits.units &&
        n[9] - top.units + n[16] - top.latin1 <= limits.units &&
        n[17] - top.shapes + n[18] - top.accessors <= limits.shapes &&
        n[20] - top.conts <= limits.conts;
}

// Destructive only on a disposable worker. Rejecting any field retires
// this child. No restored value is used for execution until validation.
fn install(data: const u8[:], c: source::Code&, h: source::Heap&, entry: source::Value, lexicals: source::Value&,
           sites: source::TemplateSite[>..]&, base: i64[28], grant: i64) -> bool {
    // The input frame stays live through decoding. Reserve the codec
    // block and the temporary bootstrap body map before reading a header.
    let room = grant - "RESTORE".len - data.len - scratch - 8 * c.cold.len;
    let spare = room - table_bytes(c, h) - bytes_of(sites).len;
    if spare < 0 { return source::memory(h); }
    var at:      i64         = 0;
    var headers: Header[>..] = [];
    if !services::read(data, at, 1, headers) { return false; }
    let meta = headers[0]; let header = meta.snapshot; let n = header.ends;
    // The session limit bounds a valid buffer. Charge its unwritten tail
    // against the worker share below, with the other restore costs.
    if header.version != snapshot::VERSION || header.extras < 0 || header.extras > n[6] || header.allocator != 1 || meta.base != base || meta.cold != c.cold.len ||
        meta.templates < 0 || meta.templates > n[4] || n[1] > 65536 ||
        !snapshot::same_bits(header.limits, h.limits) || n[13] != 2 ||
        header.buffer_end < n[26] || header.buffer_end > min(4294967295, h.limits.buffer_bytes) { return false; }
    for count, i in n { if count < base[i] || count > 8388608 { return false; } }
    if meta.omitted < 0 || meta.omitted > 8388608 - n[7] || meta.fills < 0 || meta.fills > n[6] ||
        meta.filled < 0 || meta.filled > n[7] + meta.omitted || !rows_fit(n, h.image, h.limits, meta.omitted) { return false; }
    // Every transmitted row occupies at least its in-memory width on the
    // wire. Reserve even the old tables until replacement is complete.
    // Unwritten buffer tails and derived instructions are not on the wire.
    if c.ins.len < base[4] || c.functions.len < base[1] { return false; }
    let suffix = n[4] - base[4];
    // Validation and decoding do not overlap. The frame covers the Op
    // scratch. Charge a depth byte, a possible deep row, and at most
    // eight span bytes per PC (two four-byte varints for <=8 MiB source,
    // with a repeat count amortized over the additional instructions).
    let per_pc = bytes_of([source::Ins.Pop]).len + 1 + bytes_of([source::DeepDepth {}]).len + 8;
    let decoded = per_pc * suffix + (4 + bytes_of([source::SpanMeta {}]).len) * (n[1] - base[1]);
    let extra = data.len + (header.buffer_end - n[26]) + max(decoded, validation_bytes(n));
    if extra > spare { return source::memory(h); }
    // A prepared receiver can have appended code or thawed service
    // bodies since boot. Span streams follow append order, not IDs.
    var span_end = c.spans.len;
    for f, id in c.functions {
        if id < c.cold.len && c.cold[id] != 0 { continue; }
        if f.start >= base[4] { span_end = min(span_end, c.span_meta[id].offset); }
    }
    c.spans.resize(span_end); c.span_meta.resize(base[1]);
    c.heights.resize(base[1]); c.decoded = base[1];
    source::truncate_pcs(c, base[4]);
    // The worker booted from the exact same embedded program. Only a
    // thaw can change the start of a bootstrap function. Never take a
    // cold offset or the packed program itself from the pipe.
    var bodies: Body[>..] = [];
    if !services::read(data, at, meta.cold, bodies) { return false; }
    for b, id in bodies {
        if b.cold != 0 && (c.cold[id] != b.cold || c.functions[id].start != b.start) { return false; }
        if c.cold[id] == 0 && c.functions[id].start != b.start { return false; }
        if c.cold[id] != 0 && b.cold == 0 && b.start < base[4] { return false; }
        c.cold[id] = b.cold;
        c.functions[id].start = b.start;
    }
    sites.clear();
    if !services::read(data, at, meta.templates, sites) { return false; }
    var roots: snapshot::Binding[>..] = [];
    c.source_bytes.resize(base[0]); if !services::read(data, at, n[0], c.source_bytes, base[0]) { return false; }
    c.functions.resize(base[1]); if !services::read(data, at, n[1], c.functions, base[1]) { return false; }
    c.constants.resize(base[2]); if !services::read(data, at, n[2], c.constants, base[2]) { return false; }
    c.children.resize(base[3]); if !services::read(data, at, n[3], c.children, base[3]) { return false; }
    var ops: source::Op[>..] = []; if !services::read(data, at, suffix, ops) { return false; }
    c.units.resize(base[5]); if !services::read(data, at, n[5], c.units, base[5]) { return false; }
    h.nodes.clear(); h.extras.clear(); if !services::read(data, at, n[6], h.nodes) || !services::read(data, at, header.extras, h.extras) { return false; }
    h.omitted = meta.omitted;
    h.values.clear(); if !services::read(data, at, n[7], h.values) { return false; }
    h.fills.clear(); h.filled.clear();
    if !services::read(data, at, meta.fills, h.fills) || !services::read(data, at, meta.filled, h.filled) { return false; }
    h.properties.clear(); if !services::read(data, at, n[8], h.properties) { return false; }
    h.units.clear(); if !services::read(data, at, n[9], h.units) { return false; }
    h.constants.clear(); if !services::read(data, at, n[10], h.constants) { return false; }
    h.source_bytes.clear(); if !services::read(data, at, n[11], h.source_bytes) { return false; }
    h.source_ranges.clear(); if !services::read(data, at, n[12], h.source_ranges) { return false; }
    if !services::read(data, at, n[13], roots) { return false; }
    c.strings.resize(base[14]); if !services::read(data, at, n[14], c.strings, base[14]) { return false; }
    h.strings.clear(); if !services::read(data, at, n[15], h.strings) { return false; }
    h.latin1.clear(); if !services::read(data, at, n[16], h.latin1) { return false; }
    h.shapes.clear(); if !services::read(data, at, n[17], h.shapes) { return false; }
    h.accessors.clear(); if !services::read(data, at, n[18], h.accessors) { return false; }
    h.keys.clear(); if !services::read(data, at, n[19], h.keys) { return false; }
    h.conts.clear(); if !services::read(data, at, n[20], h.conts) { return false; }
    c.sites.resize(base[21]); if !services::read(data, at, n[21], c.sites, base[21]) { return false; }
    c.site_sources.resize(base[22]); if !services::read(data, at, n[22], c.site_sources, base[22]) { return false; }
    c.site_records.resize(base[23]); if !services::read(data, at, n[23], c.site_records, base[23]) { return false; }
    c.patterns.resize(base[24]); if !services::read(data, at, n[24], c.patterns, base[24]) { return false; }
    c.pattern_ops.resize(base[25]); if !services::read(data, at, n[25], c.pattern_ops, base[25]) { return false; }
    h.buffer_data.clear(); if !services::read(data, at, n[26], h.buffer_data) { return false; }
    h.locations.clear(); if !services::read(data, at, n[27], h.locations) { return false; }
    if at != data.len || !source::same_bits(entry, roots[0].value) { return false; }
    h.latin1_spare = 0;
    for f in c.functions[base[1]..] { if f.start < base[4] { return false; } }
    var view = snapshot::borrow(h, ops, roots, header.checkpoint); view.header = header;
    if !compatible(view, c.ins, c.cold, sites, room, base) { return false; }
    var identity = source::reserve_identity();
    while identity == header.base || identity == header.checkpoint { identity = source::reserve_identity(); }
    if identity == 0 { return false; }
    snapshot::state(header, identity, h, true);
    h.interned = snapshot::interned(h);
    h.pending = source::js_undefined(); h.proxy_method = -1;
    h.proxy_at = source::js_undefined(); h.proxy_key = source::js_undefined();
    h.reclaims = 0; h.rehashes = 0;
    source::append_validated_ops(c, base[1], ops);
    if table_bytes(c, h) + bytes_of(sites).len > room { return source::memory(h); }
    lexicals = roots[1].value;
    return true;
}
