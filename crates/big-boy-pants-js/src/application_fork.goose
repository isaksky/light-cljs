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
    base:     i64[28], templates: i64, cold: i64,
}
struct Body { start: u32, cold: u32 }
let scratch = 262144; // Block codec, header and bindings.

// Scratch for the largest validation scans. The code pass can have its
// occupancy bitmap and site-owner map live together. The property pass
// holds the string bitmap and a prototype path of up to nodes.len rows.
fn validation_bytes(n: i64[28]) -> i64 {
    return max(max(5 * n[4], n[15] + 9 * n[6]), max(n[25], max(n[7], n[8])));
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
    // Reindex copies occupied key slots. A dead token can add one DROP ID.
    return maps + pending + weak + 8 * h.interned + bytes_of(h.tokens).len + scratch;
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

fn compatible(s: const snapshot::View&, cold: const u32[:], sites: const source::TemplateSite[:], room: i64) -> bool {
    var control = snapshot::Control { bytes: room, work: 67108864 };
    // A job with pending reactions or detached execution cannot branch.
    // Settled promises (including the service's microtask helper) are data.
    for row in s.conts {
        match row {
            Activation, Frame, Saved, Reaction => { return false; },
            Promise x => { if x.p.state == promise_status::Pending { return false; } },
        }
    }
    if !snapshot::validate(s, control, cold, true) { return false; }
    if s.bindings.len != 2 || !snapshot::object_of(s, s.bindings[0].value, node_kind::Closure) { return false; }
    let lex = s.bindings[1].value;
    if !lex.is_undefined() && !snapshot::object_of(s, lex, node_kind::Object) { return false; }
    for t in sites {
        if t.op >= s.ops.len || s.ops[t.op].code != opcode::TemplateObject ||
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
    let s = snapshot::borrow(heap, roots, checkpoint);
    if cap <= 0 || c.cold.len * 8 > cap ||
        validation_bytes(s.header.ends) > grant - table_bytes(c, heap) - bytes_of(sites).len ||
        !compatible(s, c.cold, sites, grant) { return false; }
    let header = Header { snapshot: s.header, base: base, templates: sites.len, cold: c.cold.len };
    var bodies: Body[>..] = [];
    for offset, id in c.cold { bodies.push(Body { start: c.functions[id].start, cold: offset }); }
    if !services::pack_bounded(out, [header], cap) || !services::pack_bounded(out, bodies, cap) || !services::pack_bounded(out, sites, cap) { return false; }
    if !services::pack_bounded(out, c.source_bytes[base[0]..], cap) { return false; }
    if !services::pack_bounded(out, c.functions[base[1]..], cap) { return false; }
    if !services::pack_bounded(out, c.constants[base[2]..], cap) { return false; }
    if !services::pack_bounded(out, c.children[base[3]..], cap) { return false; }
    if !services::pack_bounded(out, c.ops[base[4]..], cap) { return false; }
    if !services::pack_bounded(out, c.units[base[5]..], cap) { return false; }
    if !services::pack_bounded(out, h.nodes, cap) { return false; }
    if !services::pack_bounded(out, h.values, cap) { return false; }
    if !services::pack_bounded(out, h.properties, cap) { return false; }
    if !services::pack_bounded(out, h.units, cap) { return false; }
    if !services::pack_bounded(out, h.constants, cap) { return false; }
    if !services::pack_bounded(out, h.source_bytes, cap) { return false; }
    if !services::pack_bounded(out, h.source_ranges, cap) { return false; }
    if !services::pack_bounded(out, roots, cap) { return false; }
    if !services::pack_bounded(out, c.strings[base[14]..], cap) { return false; }
    if !services::pack_bounded(out, h.strings, cap) { return false; }
    if !services::pack_bounded(out, s.latin1, cap) { return false; }
    if !services::pack_bounded(out, h.shapes, cap) { return false; }
    if !services::pack_bounded(out, h.accessors, cap) { return false; }
    if !services::pack_bounded(out, h.keys, cap) { return false; }
    if !services::pack_bounded(out, h.conts, cap) { return false; }
    if !services::pack_bounded(out, c.sites[base[21]..], cap) { return false; }
    if !services::pack_bounded(out, c.site_sources[base[22]..], cap) { return false; }
    if !services::pack_bounded(out, c.site_records[base[23]..], cap) { return false; }
    if !services::pack_bounded(out, c.patterns[base[24]..], cap) { return false; }
    if !services::pack_bounded(out, c.pattern_ops[base[25]..], cap) { return false; }
    if !services::pack_bounded(out, h.buffer_data, cap) { return false; }
    if !services::pack_bounded(out, h.locations, cap) { return false; }
    return true;
}

// Destructive only on a disposable worker. Rejecting any field retires
// this child. No restored value is used for execution until validation.
fn install(data: const u8[:], c: source::Code&, h: source::Heap&, entry: source::Value, lexicals: source::Value&,
           sites: source::TemplateSite[>..]&, base: i64[28], room: i64) -> bool {
    var at:      i64         = 0;
    var headers: Header[>..] = [];
    if !services::read(data, at, 1, headers) { return false; }
    let meta = headers[0]; let header = meta.snapshot; let n = header.ends;
    // The session limit bounds a valid buffer. Charge its unwritten tail
    // against the worker share below, with the other restore costs.
    if header.version != snapshot::VERSION || meta.base != base || meta.cold != c.cold.len ||
        !snapshot::same_bits(header.limits, h.limits) || n[13] != 2 ||
        header.buffer_end < n[26] || header.buffer_end > min(4294967295, h.limits.buffer_bytes) { return false; }
    for count, i in n { if count < base[i] || count > 8388608 { return false; } }
    // Every transmitted row occupies at least its in-memory width on the
    // wire. Reserve even the old tables until replacement is complete.
    // Unwritten buffer tails and derived instructions are not on the wire.
    let one: source::Ins[1] = [source::Ins.Pop];
    let extra = data.len + (header.buffer_end - n[26]) + bytes_of(one).len * n[4] + 4 * n[1];
    if extra + validation_bytes(n) > room - table_bytes(c, h) - bytes_of(sites).len { return source::memory(h); }
    // The worker booted from the exact same embedded program. Only a
    // thaw can change the start of a bootstrap function. Never take a
    // cold offset or the packed program itself from the pipe.
    var bodies: Body[>..] = [];
    if !services::read(data, at, meta.cold, bodies) { return false; }
    for b, id in bodies {
        if b.cold != 0 && (c.cold[id] != b.cold || c.functions[id].start != b.start) { return false; }
        if c.cold[id] == 0 && c.functions[id].start != b.start { return false; }
        c.cold[id] = b.cold;
        c.functions[id].start = b.start;
    }
    sites.clear();
    if meta.templates < 0 || meta.templates > n[4] || !services::read(data, at, meta.templates, sites) { return false; }
    var roots: snapshot::Binding[>..] = [];
    c.source_bytes.resize(base[0]); if !services::read(data, at, n[0], c.source_bytes, base[0]) { return false; }
    c.functions.resize(base[1]); if !services::read(data, at, n[1], c.functions, base[1]) { return false; }
    c.constants.resize(base[2]); if !services::read(data, at, n[2], c.constants, base[2]) { return false; }
    c.children.resize(base[3]); if !services::read(data, at, n[3], c.children, base[3]) { return false; }
    c.ops.resize(base[4]); if !services::read(data, at, n[4], c.ops, base[4]) { return false; }
    c.units.resize(base[5]); if !services::read(data, at, n[5], c.units, base[5]) { return false; }
    h.nodes.clear(); if !services::read(data, at, n[6], h.nodes) { return false; }
    h.values.clear(); if !services::read(data, at, n[7], h.values) { return false; }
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
    var view = snapshot::borrow(h, roots, header.checkpoint); view.header = header;
    if !compatible(view, c.cold, sites, room) { return false; }
    var identity = source::reserve_identity();
    while identity == header.base || identity == header.checkpoint { identity = source::reserve_identity(); }
    if identity == 0 { return false; }
    snapshot::state(header, identity, h);
    h.interned = snapshot::interned(h);
    h.pending = source::js_undefined(); h.proxy_method = -1;
    h.proxy_at = source::js_undefined(); h.proxy_key = source::js_undefined();
    h.clean_object_shape = 0; h.field_cache_bytes = 0; h.dictionary_revision = 0;
    source::clear_indexes(h);
    var heights: u32[>..] = []; heights.append(c.heights[..c.cold.len]);
    c.heights.clear(); c.ins.clear(); c.decoded = 0;
    source::decode(c, heights);
    lexicals = roots[1].value;
    return true;
}
