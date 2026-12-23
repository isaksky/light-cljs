import std;
import os;
import .source_vm;
import .snapshot;
import .program;

namespace artifact;

// Transitive publication invariants adapt 629899ae:src/value/share.rs and
// tests/publication.rs. Storage is copied/relocated; no shared-memory escape
// hatch, sticky classification bit, waiter registry or producer authority.
struct Key { arena: i64, slot: i64 }
// Both formats store raw Node rows and must agree on their layout.
struct Artifact {
    schema: i64             = snapshot::VERSION, base: i64 = 0, definition: i64 = 0, version: i64 = 1,
    root:   source::Value   = source::js_undefined(), keys: Key[] = [], nodes: source::Node[] = [],
    values: source::Value[] = [], units: u16[] = [], strings: source::Str[] = [], bytes: u8[] = [], sources: source::SourceRange[] = [], locations: source::Location[] = [],
}
struct Entry { key: Key, target: i64, start: i64, count: i64 }
struct Definition { id: i64, version: i64, root: source::Value, start: i64, count: i64 }
root struct Imports {
    base: i64 = 0, session: i64 = 0, entries: Entry[>..] = [], definitions: Definition[>..] = [], signatures: u8[>..] = [], deliveries: u8[>..] = [],
}
enum Error { None, Context, Version, Link, Mutable, Cycle, Conflict, Bytes, Work, Boundary }
struct Control {
    error: Error    = Error.None, work: i64 = 10000000, bytes: i64 = 67108864, visited: i64 = 0,
    nodes: i64      = 0, edges: i64 = 0, copied_nodes: i64 = 0, copied_bytes: i64 = 0, staged_bytes: i64 = 0, export_ns: i64 = 0, import_ns: i64 = 0,
    path:  i64[>..] = [],
}
fn reject(c: Control&, error: Error) -> bool { if c.error == Error.None { c.error = error; } return false; }
fn poll(c: Control&, n: i64 = 1) -> bool {
    if c.error != Error.None { return false; }
    if n < 0 || n > c.work - c.visited { return reject(c, Error.Work); } c.visited += n; return true;
}
fn payload(a: const Artifact&) -> i64 { return bytes_of(a.keys).len + bytes_of(a.nodes).len + bytes_of(a.values).len + bytes_of(a.units).len + bytes_of(a.strings).len + a.bytes.len + bytes_of(a.sources).len + bytes_of(a.locations).len; }
fn footprint(a: const Artifact&) -> i64 { let empty: Artifact[] = [Artifact {}]; return bytes_of(empty).len + payload(a); }
fn context(heap: const source::Heap&, base: const snapshot::Snapshot&, imports: const Imports&, c: Control&) -> bool {
    if heap.live_jobs != 0 || heap.fault != source::Fault.None { return reject(c, Error.Boundary); }
    if base.header.version != snapshot::VERSION || base.header.checkpoint <= 0 || heap.identity <= 0 || heap.nodes.len < base.nodes.len || imports.base != base.header.checkpoint || imports.session != heap.identity { return reject(c, Error.Context); }
    let code .= heap.code;
    if !poll(c, base.code_bytes.len + base.ops.len + base.functions.len + base.code_constants.len + base.children.len + base.code_units.len) { return false; }
    if !code.valid || code.source_bytes != base.code_bytes || bytes_of(code.functions) != bytes_of(base.functions) || source::plain_rows(code.constants) != source::plain_rows(base.code_constants) || code.children != base.children || !source::ops_match(code, base.ops, base.functions.len) || code.units != base.code_units || code.strings != base.code_strings || bytes_of(code.sites) != bytes_of(base.sites) || bytes_of(code.site_sources) != bytes_of(base.site_sources) || code.site_records != base.site_records || bytes_of(code.patterns) != bytes_of(base.patterns) || bytes_of(code.pattern_ops) != bytes_of(base.pattern_ops) { return reject(c, Error.Context); }
    return true;
}
fn origin(heap: const source::Heap&, base: const snapshot::Snapshot&, imports: const Imports&, slot: i64, c: Control&) -> Key {
    if slot < base.nodes.len { return Key { arena: base.header.checkpoint, slot: slot }; }
    for e in imports.entries { if !poll(c) { return Key { arena: 0, slot: 0 }; } if e.target == slot { return e.key; } }
    return Key { arena: heap.identity, slot: slot };
}
fn has_values(n: source::Node) -> bool { return n.kind == node_kind::Closure || n.kind >= node_kind::List && n.kind <= node_kind::Set || n.kind == node_kind::Concat; }
fn edge_count(n: source::Node) -> i64 { return 3 + (if has_values(n) { n.count } else { 0 }); }
fn edge<T>(a: const T&, n: source::Node, i: i64, extras: const source::NodeExtra[:] = []) -> source::Value {
    return match i { 0 => n.value, 1 => n.namespace_value, 2 => n.metadata(extras), _ => a.values[n.start + i - 3] };
}
fn valid_value(a: const Artifact&, v: source::Value) -> bool {
    if !v.valid_encoding() { return false; }
    return match v.parts() { Empty, Symbol, BigInt, Accessor => false, String x => snapshot::range(x.s, 1, a.strings.len) && snapshot::range(a.strings[x.s].start, a.strings[x.s].len, a.units.len), Object o => snapshot::range(o.o, 1, a.nodes.len), _ => true };
}
fn shape(a: const Artifact&, n: source::Node, base: const snapshot::Snapshot&, c: Control&) -> bool {
    // A closure with own properties (light-cljs-805) is mutable like an
    // object, and so is a bound function, which always has them (light-cljs-852),
    // and an arguments object (light-cljs-854) with a mapped parameter's
    // cell and its map (light-cljs-860).
    if n.kind == node_kind::MappedBinding || n.kind == node_kind::ArgumentMap || n.kind == node_kind::Object || n.kind == node_kind::Arguments || n.kind == node_kind::Array || n.kind == node_kind::Closure && (n.key_count() != 0 || n.initialized()) || n.kind == node_kind::BoundFunction || n.kind == node_kind::Binding && (!n.immutable() || !n.initialized()) { return reject(c, Error.Mutable); }
    if !source::valid_flags(n) || !source::valid_storage(n, [], -1) || n.kind < node_kind::Closure || n.kind > node_kind::Concat || !source::bare_node(n, []) { return reject(c, Error.Link); }
    if has_values(n) && !snapshot::range(n.start, n.count, a.values.len) || n.kind == node_kind::Map && n.count % 2 != 0 || (n.kind == node_kind::Map || n.kind == node_kind::Set) && n.length > map_order::Hash || n.kind == node_kind::Concat && n.length > seq_flavor::IntegerRange || n.kind == node_kind::Vector && n.length > vector_flavor::MapEntry || n.kind == node_kind::List && n.length > list_flavor::Cons { return reject(c, Error.Link); }
    if n.kind == node_kind::Closure && (!snapshot::range(n.function, 1, base.functions.len) || n.count != base.functions[n.function].captures) || n.kind == node_kind::Builtin && (n.function > 13 || n.function == 9) { return reject(c, Error.Link); }
    if !valid_value(a, n.value) || !valid_value(a, n.namespace_value) || !valid_value(a, n.metadata([])) { return reject(c, Error.Link); }
    if n.metadata([]).tag() > value_tag::Null && (!n.metadata([]).is_object() || a.nodes[n.metadata([]).id()].kind != node_kind::Map) { return reject(c, Error.Link); }
    if (n.kind == node_kind::Symbol || n.kind == node_kind::Keyword) && (!n.value.is_string() || !n.namespace_value.is_null() && !n.namespace_value.is_string()) || n.kind == node_kind::Scalar && n.value.tag() > value_tag::String { return reject(c, Error.Link); }
    if n.site_row() != source::no_row() && n.site_row() >= a.locations.len || n.form_origin() > 2147483647 { return reject(c, Error.Link); }
    return true;
}
struct Cursor { id: i64, next: i64 = 0 }
// Iterative Tarjan DFS: each node and edge once. The component stack retains
// completed DFS siblings until their entire strongly connected component ends.
// Path stores artifact node IDs from root to the offending node.
fn validate(a: const Artifact&, base: const snapshot::Snapshot&, c: Control&) -> bool {
    let nodes_before = c.nodes;
    if !poll(c) { return false; }
    if a.schema != snapshot::VERSION || a.version <= 0 || a.definition < 0 { return reject(c, Error.Version); }
    if a.base != base.header.checkpoint { return reject(c, Error.Context); }
    if payload(a) > c.bytes || a.nodes.len > 100000 || a.locations.len > 100000 || a.values.len > 1048576 || a.units.len > 1048576 || a.bytes.len > 8388608 { return reject(c, Error.Bytes); }
    if a.keys.len != a.nodes.len || !valid_value(a, a.root) { return reject(c, Error.Link); }
    // Every header is installed, referenced or not.
    if !poll(c, a.strings.len) { return false; }
    for r in a.strings { if !snapshot::range(r.start, r.len, a.units.len) { return reject(c, Error.Link); } }
    for r in a.sources {
        if !source::source_row_ok(r, a.bytes.len) { return reject(c, Error.Link); }
        if !poll(c, r.count + 1) { return false; }
        if source::has_text(r) && !snapshot::utf8(a.bytes[r.start..(r.start + r.count)]) { return reject(c, Error.Link); }
    }
    for site in a.locations {
        if !poll(c) { return false; }
        if !snapshot::valid_location(a.bytes, a.sources, site) { return reject(c, Error.Link); }
    }
    // Installation copies the whole flat value pool, including unused ranges.
    // Validate those links too before relocated() can index the mapping table.
    for v in a.values { if !poll(c) { return false; } if !valid_value(a, v) { return reject(c, Error.Link); } }
    // Sorted provenance index rejects duplicate keys without quadratic graph work.
    var order: i64[>..] = []; for k, i in a.keys {
        if !poll(c) { return false; }
        if k.arena <= 0 || k.arena > 2147483647 || k.slot < 0 || k.slot >= 100000 || k.arena == a.base && k.slot >= base.nodes.len { return reject(c, Error.Link); } order.push(i);
    }
    var levels: i64 = 0; var width = order.len; while width > 1 { width = (width + 1) / 2; levels += 1; }
    if !poll(c, order.len * levels) { return false; }
    sort(order) { x, y => a.keys[x].arena < a.keys[y].arena || a.keys[x].arena == a.keys[y].arena && a.keys[x].slot < a.keys[y].slot };
    for i in 1..order.len { let x = a.keys[order[i - 1]]; let y = a.keys[order[i]]; if x.arena == y.arena && x.slot == y.slot { return reject(c, Error.Link); } }
    var color:     i64[>..]  = []; color.resize(a.nodes.len, 0);
    var index:     i64[>..]  = []; index.resize(a.nodes.len, -1); var low: i64[>..] = []; low.resize(a.nodes.len, -1);
    var parent:    i64[>..]  = []; parent.resize(a.nodes.len, -1);
    var component: i64[>..<] = []; var stack: Cursor[>..<] = [];
    if a.root.is_object() { stack.push(Cursor { id: a.root.id() }); }
    while stack.len > 0 {
        let id = stack[stack.len - 1].id;
        if color[id] == 0 {
            c.path.push(id); if !poll(c) || !shape(a, a.nodes[id], base, c) { return false; }
            color[id] = 1; index[id] = c.nodes - nodes_before; low[id] = index[id]; c.nodes += 1; component.push(id);
        }
        let n = a.nodes[id]; let i = stack[stack.len - 1].next;
        if i == edge_count(n) {
            if low[id] == index[id] {
                var count: i64 = 0; var forbidden: i64 = -1;
                loop {
                    if !poll(c) { return false; }
                    let member = component[component.len - 1]; component.pop(); color[member] = 2; count += 1;
                    if a.nodes[member].kind != node_kind::Closure && a.nodes[member].kind != node_kind::Binding { forbidden = member; }
                    if member == id { break; }
                }
                if count > 1 && forbidden >= 0 {
                    // Recover the root-to-form DFS path even when the form's
                    // frame finished before the SCC's closing cross edge.
                    c.path.clear(); var reversed: i64[>..] = []; var at = forbidden;
                    while at >= 0 { if !poll(c) { return false; } reversed.push(at); at = parent[at]; }
                    for j in reversed.len { c.path.push(reversed[reversed.len - j - 1]); }
                    return reject(c, Error.Cycle);
                }
            }
            stack.pop(); c.path.pop();
            if stack.len > 0 { let previous = stack[stack.len - 1].id; low[previous] = min(low[previous], low[id]); }
            continue;
        }
        stack[stack.len - 1].next += 1;
        if !poll(c) { return false; } c.edges += 1;
        let v = edge(a, n, i); if !valid_value(a, v) { return reject(c, Error.Link); }
        if !v.is_object() || color[v.id()] == 2 { continue; }
        if color[v.id()] == 1 {
            if v.id() == id && n.kind != node_kind::Closure && n.kind != node_kind::Binding { c.path.push(id); return reject(c, Error.Cycle); }
            low[id] = min(low[id], index[v.id()]);
        } else { parent[v.id()] = id; stack.push(Cursor { id: v.id() }); }
    }
    if c.nodes - nodes_before != a.nodes.len { return reject(c, Error.Link); } return true;
}
fn export_value(heap: const source::Heap&, v: source::Value, ids: i64[>..]&, slots: i64[>..]&, units: u16[>..]&, strings: source::Str[>..]&, c: Control&) -> source::Value {
    if v.tag() < value_tag::Undefined || v.tag() > value_tag::Object { reject(c, Error.Link); return source::js_undefined(); }
    if v.is_object() {
        let id = v.id();
        if !snapshot::range(id, 1, heap.nodes.len) { reject(c, Error.Link); return source::js_undefined(); }
        if ids[id] < 0 { ids[id] = slots.len; slots.push(id); } return source::object(ids[id]);
    } else if v.is_string() {
        if !snapshot::range(v.sid(), 1, heap.strings.len) || !poll(c, source::str_len(heap, v)) { reject(c, Error.Link); return source::js_undefined(); }
        strings.push(source::Str { start: units.len as u32, len: source::str_len(heap, v) as u32 }); source::append_utf16(heap, v, units);
        return source::string_value((strings.len - 1) as u32);
    }
    return v;
}
fn export_graph(heap: const source::Heap&, base: const snapshot::Snapshot&, imports: const Imports&, root: source::Value, definition: i64, version: i64, c: Control&) -> Artifact {
    let started = clock_ns(); defer { c.export_ns += clock_ns() - started; }
    if !context(heap, base, imports, c) || !poll(c, heap.nodes.len) { return Artifact {}; }
    if heap.nodes.len > 100000 || heap.source_ranges.len > 1048576 { reject(c, Error.Bytes); return Artifact {}; }
    var ids: i64[>..] = []; ids.resize(heap.nodes.len, -1); var slots: i64[>..] = [];
    if !poll(c, heap.source_ranges.len) { return Artifact {}; }
    var source_ids: i64[>..]          = []; source_ids.resize(heap.source_ranges.len, -1);
    var nodes:      source::Node[>..] = []; var keys: Key[>..] = []; var values: source::Value[>..] = []; var units: u16[>..] = []; var strings: source::Str[>..] = []; var bytes: u8[>..] = []; var sources: source::SourceRange[>..] = []; var locations: source::Location[>..] = [];
    let result = export_value(heap, root, ids, slots, units, strings, c); var cursor: i64 = 0;
    while cursor < slots.len && c.error == Error.None {
        if !poll(c) { break; } let slot = slots[cursor]; var n = source::node(heap, slot);
        // Never read private property graphs; shape() rejects their owners.
        keys.push(origin(heap, base, imports, slot, c));
        n.value = export_value(heap, n.value, ids, slots, units, strings, c); n.namespace_value = export_value(heap, n.namespace_value, ids, slots, units, strings, c); let meta = export_value(heap, n.metadata(heap.extras), ids, slots, units, strings, c);
        if source::bare_node(n, heap.extras) { n = source::transfer_node(n, heap.extras, meta); }
        if has_values(n) {
            if !snapshot::range(n.start, n.count, heap.values.len) || !poll(c, n.count) { reject(c, Error.Link); break; }
            let old = n.start; n.start = values.len as u32;
            for i in n.count { let v = export_value(heap, source::slot(heap, old + i), ids, slots, units, strings, c); values.push(v); }
        }
        if n.site_row() != source::no_row() {
            if n.site_row() >= heap.locations.len { reject(c, Error.Link); break; }
            var site = heap.locations[n.site_row()];
            if site.source >= heap.source_ranges.len { reject(c, Error.Link); break; }
            let original_source = site.source;
            if source_ids[original_source] < 0 {
                let r = heap.source_ranges[original_source];
                if !source::source_row_ok(r, heap.source_bytes.len) || !poll(c, r.count) { reject(c, Error.Link); break; }
                source_ids[original_source] = sources.len;
                if source::has_text(r) { sources.push(source::SourceRange { start: bytes.len as u32, count: r.count }); bytes.append(heap.source_bytes[r.start..(r.start + r.count)]); } else { sources.push(r); }
            }
            site.source = source_ids[original_source] as u32; n.set_site_row(locations.len as u32); locations.push(site);
        }
        nodes.push(n); cursor += 1;
        if bytes_of(nodes).len + bytes_of(keys).len + bytes_of(values).len + bytes_of(units).len + bytes.len + bytes_of(sources).len + bytes_of(locations).len > c.bytes { reject(c, Error.Bytes); }
    }
    if c.error != Error.None { return Artifact {}; }
    var a = Artifact { base: base.header.checkpoint, definition: definition, version: version, root: result, keys: keys[..], nodes: nodes[..], values: values[..], units: units[..], strings: strings[..], bytes: bytes[..], sources: sources[..], locations: locations[..] };
    // Validation owns its visitation counters; exported graphs are independently checked on import.
    if !validate(a, base, c) {
        // No artifact escapes on failure. Report IDs in the caller's source
        // heap so its offending path is inspectable after staging disappears.
        for &id in c.path { id = slots[id]; }
        return Artifact {};
    }
    c.copied_bytes += 2 * payload(a); return a;
}
// Exact canonical per-node bytes use provenance targets, independent of local
// artifact order/pool offsets. Never hash equal occurrences into one identity.
fn signature_bytes<T>(values: const T[:], out: u8[>..]&, c: Control&) -> bool {
    // to_bytes writes a ULEB payload-byte-count followed by bytes_of(values).
    // Charge both before serializing: shared strings can expand a compact
    // artifact into many copies of the same range in its exact signature.
    let payload = bytes_of(values).len; var size = payload + 1; var remaining = payload;
    while remaining >= 128 { remaining /= 128; size += 1; }
    if size > c.bytes - out.len { return reject(c, Error.Bytes); }
    if !poll(c, size) { return false; }
    to_bytes(values, out); c.staged_bytes += size; return true;
}
// Canonical plain bytes for a value and a node's scalar fields: an enum's
// unused payload bytes are not part of its value, so values are never hashed
// with bytes_of directly.
struct ValueSig { tag: i64, number: f64 = 0, a: i64 = 0, b: i64 = 0 }
struct NodeSig { kind: i64, function: i64, count: i64, keys: i64, key_count: i64, key_capacity: i64, length: i64, initialized: bool, immutable: bool, non_extensible: bool, origin: i64, source: i64, span_start: i64, span_end: i64 }
fn node_sig(node: source::Node, site: source::Location, extras: const source::NodeExtra[:] = []) -> NodeSig {
    // Location rows move when the artifact is installed. Sign the resolved site.
    let n = source::sourced(node, -1);
    return NodeSig { kind: n.kind, function: n.function, count: n.count, keys: n.keys, key_count: n.key_count(), key_capacity: n.key_capacity(extras), length: n.length, initialized: n.initialized(), immutable: n.immutable(), non_extensible: n.non_extensible(), origin: node.form_origin(), source: if site.source == source::no_row() { -1 } else { 0 }, span_start: site.start, span_end: site.end };
}
fn scalar_sig(v: source::Value, length: i64) -> ValueSig { return ValueSig { tag: v.tag(), number: v.num(), a: if v.flag() { 1 } else { 0 }, b: length }; }
fn signature_value(a: const Artifact&, v: source::Value, out: u8[>..]&, c: Control&) -> bool {
    if v.is_object() { return signature_bytes([ValueSig { tag: value_tag::Object, a: a.keys[v.id()].slot, b: a.keys[v.id()].arena }], out, c); }
    if !v.is_string() { return signature_bytes([scalar_sig(v, 0)], out, c); }
    let r = a.strings[v.sid()];
    return signature_bytes([scalar_sig(v, r.len)], out, c) && signature_bytes(a.units[r.start..(r.start + r.len)], out, c);
}
fn signature(a: const Artifact&, id: i64, out: u8[>..]&, c: Control&) -> bool {
    let original = a.nodes[id];
    if original.site_row() != source::no_row() && original.site_row() >= a.locations.len { return reject(c, Error.Link); }
    let site = source::location(a.locations, original.site_row());
    if !signature_bytes([node_sig(original, site)], out, c) { return false; }
    for i in edge_count(original) { if !poll(c) || !signature_value(a, edge(a, original, i), out, c) { return false; } }
    if site.source != source::no_row() { let r = a.sources[site.source]; if !source_signature(a.bytes, r, out, c) { return false; } }
    return true;
}
// A source's signature: its text, or an identity source's identity and length.
fn source_signature(bytes: const u8[:], r: source::SourceRange, out: u8[>..]&, c: Control&) -> bool {
    // A leading kind word keeps a text equal to an identity's bytes distinct.
    if !source::has_text(r) { return signature_bytes([1, r.identity, r.count], out, c); }
    return signature_bytes([0], out, c) && signature_bytes(bytes[r.start..(r.start + r.count)], out, c);
}
fn relocated(v: source::Value, mapping: const i64[:], string_start: i64) -> source::Value {
    return match v.parts() { Object o => source::object(mapping[o.o]), String x => source::string_value((x.s + string_start) as u32), _ => v };
}
// The base map is implicit and checked against both the frozen snapshot and
// the destination. This examines one record's edges, never rewalks its DAG.
fn base_signature<T>(s: const T&, slot: i64, checkpoint: i64, out: u8[>..]&, c: Control&) -> bool {
    let original = s.nodes[slot]; if !source::valid_storage(original, s.extras, slot) { return reject(c, Error.Link); }
    if original.site_row() != source::no_row() && original.site_row() >= s.locations.len { return reject(c, Error.Link); }
    let site = source::location(s.locations, original.site_row());
    if !signature_bytes([node_sig(original, site, s.extras)], out, c) { return false; }
    if has_values(original) && !snapshot::range(original.start, original.count, s.values.len) { return reject(c, Error.Link); }
    for i in edge_count(original) {
        if !poll(c) { return false; } let v = edge(s, original, i, s.extras);
        if v.is_object() { if !signature_bytes([ValueSig { tag: value_tag::Object, a: v.id(), b: checkpoint }], out, c) { return false; } }
        else if v.is_string() {
            if !snapshot::range(v.sid(), 1, s.strings.len) { return reject(c, Error.Link); }
            let r = s.strings[v.sid()];
            // Signatures carry UTF-16 units whatever the run's table (light-cljs-800).
            if !snapshot::range(r.start, r.len, if r.wide { s.units.len } else { s.latin1.len }) { return reject(c, Error.Link); }
            if !signature_bytes([scalar_sig(v, r.len)], out, c) { return false; }
            if r.wide { if !signature_bytes(s.units[r.start..(r.start + r.len)], out, c) { return false; } }
            else { var wide: u16[>..] = []; for b in s.latin1[r.start..(r.start + r.len)] { wide.push(b); } if !signature_bytes(wide, out, c) { return false; } }
        } else if !signature_bytes([scalar_sig(v, 0)], out, c) { return false; }
    }
    if site.source != source::no_row() {
        if !snapshot::range(site.source, 1, s.sources.len) { return reject(c, Error.Link); } let r = s.sources[site.source];
        if !source::source_row_ok(r, s.bytes.len) { return reject(c, Error.Link); }
        if !source_signature(s.bytes, r, out, c) { return false; }
    }
    return true;
}
fn import_graph(a: const Artifact&, base: const snapshot::Snapshot&, heap: source::Heap&, imports: Imports&, c: Control&) -> source::Value {
    let started = clock_ns(); defer { c.import_ns += clock_ns() - started; }
    if !context(heap, base, imports, c) || !validate(a, base, c) { return source::js_undefined(); }
    var delivery: u8[>..] = []; to_bytes([a], delivery);
    c.staged_bytes += footprint(a) + delivery.len;
    if delivery.len > c.bytes || !poll(c, delivery.len) { reject(c, Error.Bytes); return source::js_undefined(); }
    for d in imports.definitions {
        if !poll(c) { return source::js_undefined(); }
        if d.id == a.definition {
            if d.version != a.version || delivery != imports.deliveries[d.start..(d.start + d.count)] { reject(c, Error.Conflict); return source::js_undefined(); } return d.root;
        }
    }
    var mapping: i64[>..] = []; var added: Entry[>..] = []; var signatures: u8[>..] = [];
    let empty: snapshot::Binding[] = []; let no_ops: source::Op[] = []; let destination = snapshot::borrow(heap, no_ops, empty, base.header.checkpoint);
    var new_nodes: i64 = 0;
    for k, i in a.keys {
        if !poll(c) { return source::js_undefined(); }
        let start = signatures.len; if !signature(a, i, signatures, c) { return source::js_undefined(); } var target: i64 = -1;
        if k.arena == a.base {
            var expected_bytes: u8[>..] = []; var actual_bytes: u8[>..] = [];
            if !base_signature(base, k.slot, a.base, expected_bytes, c) || !base_signature(destination, k.slot, a.base, actual_bytes, c) { return source::js_undefined(); }
            if expected_bytes != signatures[start..] || actual_bytes != expected_bytes { reject(c, Error.Conflict); return source::js_undefined(); } target = k.slot;
        } else {
            for e in imports.entries {
                if !poll(c) { return source::js_undefined(); }
                if e.key.arena == k.arena && e.key.slot == k.slot {
                    if signatures[start..] != imports.signatures[e.start..(e.start + e.count)] { reject(c, Error.Conflict); return source::js_undefined(); } target = e.target; break;
                }
            }
        }
        if target < 0 { target = heap.nodes.len + new_nodes; new_nodes += 1; added.push(Entry { key: k, target: target, start: imports.signatures.len + start, count: signatures.len - start }); }
        mapping.push(target);
    }
    // Each string takes its own canonical run (Latin-1 or UTF-16).
    var text: i64 = 0; for r in a.strings { text += r.len; }
    if !source::nodes_fit(heap, new_nodes) || !source::values_fit(heap, a.values.len) || !source::units_fit(heap, text) || a.strings.len > heap.limits.units - (heap.strings.len - heap.image.strings) || a.bytes.len > 8388608 - heap.source_bytes.len || a.sources.len > 1048576 - heap.source_ranges.len || a.locations.len > 8388608 - heap.locations.len { reject(c, Error.Bytes); return source::js_undefined(); }
    if imports.entries.len + added.len > 100000 || imports.definitions.len >= 100000 || delivery.len > c.bytes - imports.deliveries.len || signatures.len > c.bytes - imports.signatures.len { reject(c, Error.Bytes); return source::js_undefined(); }
    // Every string header copies its own run, shared units included.
    if !poll(c, a.values.len + max(a.units.len, text) + a.bytes.len + a.sources.len + a.locations.len + a.nodes.len) { return source::js_undefined(); }
    let string_start = heap.strings.len; let value_start = heap.values.len; let source_start = heap.source_ranges.len; let location_start = heap.locations.len;
    // Commit: all validation, comparison, budgets and link resolution finished;
    // the preflight above reserved every row, so no allocation below fails.
    for r in a.strings { source::import_text(heap, a.units[r.start..(r.start + r.len)]); }
    var moved: source::Value[>..] = []; for v in a.values { moved.push(relocated(v, mapping, string_start)); } source::add_values(heap, moved);
    let byte_start = source::add_source_bytes(heap, a.bytes); for r in a.sources { source::add_source_range(heap, source::shifted_source(r, byte_start)); }
    for site in a.locations { var rebased = site; rebased.source += source_start as u32; source::add_location(heap, rebased); }
    for n, i in a.nodes {
        if mapping[i] < heap.nodes.len { continue; } assert(mapping[i] == heap.nodes.len);
        var out = n; out.value = relocated(n.value, mapping, string_start); out.namespace_value = relocated(n.namespace_value, mapping, string_start); out = out.with_metadata(source::compact_link(relocated(n.metadata([]), mapping, string_start)));
        if has_values(n) { out.start += value_start as u32; } if n.site_row() != source::no_row() { out.set_site_row(n.site_row() + location_start as u32); } source::add_nodes(heap, [out]);
    }
    imports.signatures.append(signatures); imports.entries.append(added);
    let root = relocated(a.root, mapping, string_start); let delivery_start = imports.deliveries.len; imports.deliveries.append(delivery);
    imports.definitions.push(Definition { id: a.definition, version: a.version, root: root, start: delivery_start, count: delivery.len });
    // Count actual installed pool/cache records. Existing aliased nodes are
    // excluded; unused appended value/text ranges remain visible in the cost.
    c.copied_nodes += new_nodes;
    c.copied_bytes += new_nodes * bytes_of([source::Node { kind: node_kind::Object }]).len + bytes_of(a.values).len + bytes_of(a.units).len + a.bytes.len + bytes_of(a.sources).len + bytes_of(a.locations).len + signatures.len + bytes_of(added).len + delivery.len + bytes_of([Definition { id: 0, version: 1, root: root, start: 0, count: 0 }]).len;
    return root;
}
// Local checked Goose ABI codec, versioned semantically before publication.
fn encode(a: const Artifact&, base: const snapshot::Snapshot&, out: u8[>..]&, c: Control&) -> bool {
    if !validate(a, base, c) { return false; } var bytes: u8[>..] = []; to_bytes([a], bytes);
    if bytes.len > c.bytes || !poll(c, bytes.len) { return reject(c, Error.Bytes); } out.append(bytes); c.copied_bytes += payload(a) + 2 * bytes.len; return true;
}
fn decode(bytes: const u8[:], base: const snapshot::Snapshot&, c: Control&) -> Artifact[>..] {
    if bytes.len > c.bytes || !poll(c, bytes.len) { reject(c, Error.Bytes); return []; }
    var records, ok = from_bytes<Artifact[>..]>(bytes); if !ok || records.len != 1 { reject(c, Error.Link); return []; }
    for a in records { if !validate(a, base, c) { return []; } }
    c.copied_bytes += 2 * bytes_of(records).len; return copy(records);
}
