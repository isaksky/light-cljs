import std;
import binary;
import .source_vm;
import .snapshot;

namespace services;

// An image compiled and validated by this binary's own build. Keep the
// framing and type checks of Goose's flat codec. Limit transient storage
// to a single block even for the largest program and property tables.
fn pack<T>(out: u8[>..]&, rows: const T[:]) {
    assert(pack_bounded(out, rows, 0x7fffffffffffffff));
}
fn pack_bounded<T>(out: u8[>..]&, rows: const T[:], cap: i64) -> bool {
    if rows.len == 0 { return true; }
    let batch = max(1, 65536 / (bytes_of(rows).len / rows.len));
    var i: i64 = 0;
    while i < rows.len {
        let next = min(i + batch, rows.len);
        var data = to_bytes(rows[i..next]);
        if data.len + 4 > cap - out.len { return false; }
        binary::write_u32le(out, data.len as u32);
        out.append(data); i = next;
    }
    return true;
}
fn read<T>(data: const u8[:], at: i64&, n: i64, rows: T[>..]&, prefix: i64 = 0) -> bool {
    if n < prefix || n > 8388608 || rows.len != prefix { return false; }
    while rows.len < n {
        let size, ok = binary::read_u32le(data, at);
        if !ok || size > 65536 + 10 || size > data.len - at - 4 { return false; }
        at += 4;
        var part, valid = from_bytes<T[>..]>(data[at..(at + size)]);
        if !valid || part.len == 0 || part.len > n - rows.len { return false; }
        rows.append(part); at += size;
    }
    return true;
}

// The instruction stream dominates the frozen image. Most arguments, stack
// depths, bytecode offsets and source spans fit in one or two bytes. Encode
// them losslessly without a second full-size table during process startup.
fn write_word(out: u8[>..]&, value: i64) {
    var word = value;
    while word >= 128 {
        out.push(((word & 127) | 128) as u8);
        word >>= 7;
    }
    out.push(word as u8);
}
fn write_ops(out: u8[>..]&, ops: const source::Op[:]) {
    var previous: i64 = 0;
    for op in ops {
        out.push(op.code);
        write_word(out, 2 * (op.depth as i64 + 1) + (if op.direct_eval { 1 } else { 0 }));
        write_word(out, op.arg);
        write_word(out, op.offset);
        let delta: i64 = op.start - previous;
        write_word(out, if delta < 0 { -2 * delta - 1 } else { 2 * delta });
        write_word(out, op.end - op.start);
        previous = op.start;
    }
}
// Only direct-eval sites and regexp literals are indexed by instruction
// address outside their function. Install those bodies in program order
// so both indexes stay sorted without changing a captured regexp's ID.
fn indexed_bodies(c: source::Code&, total: i64) -> bool {
    var site: i64 = 0; var pattern: i64 = 0; var start: i64 = 0;
    for f, id in c.functions {
        if f.start != start || f.count > total - start { return false; }
        start += f.count;
        if (site >= c.sites.len || c.sites[site].op >= start) &&
            (pattern >= c.patterns.len || c.patterns[pattern].op >= start) { continue; }
        let base = c.ins.len;
        while site < c.sites.len && c.sites[site].op < start {
            c.sites[site].op = (base + (c.sites[site].op - f.start)) as u32; site += 1;
        }
        while pattern < c.patterns.len && c.patterns[pattern].op < start {
            c.patterns[pattern].op = (base + (c.patterns[pattern].op - f.start)) as u32; pattern += 1;
        }
        if !source::thaw(c, id) { return false; }
    }
    while pattern < c.patterns.len {
        if c.patterns[pattern].op != total || c.patterns[pattern].literal { return false; }
        c.patterns[pattern].op = c.ins.len as u32;
        pattern += 1;
    }
    return start == total && site == c.sites.len;
}

fn encode(s: const snapshot::Snapshot&, heights: const u32[:], out: u8[>..]&) {
    assert(heights.len == s.functions.len);
    pack(out, [s.header]);
    pack(out, s.code_bytes);
    pack(out, s.functions);
    // freeze computed maximum operand depths during control-flow validation.
    pack(out, heights);
    pack(out, s.code_constants);
    pack(out, s.children);
    var packed: u8[>..] = []; var offsets: u32[>..] = [];
    for f in s.functions {
        offsets.push(packed.len as u32);
        write_ops(packed, s.ops[f.start..(f.start + f.count)]);
    }
    pack(out, offsets);
    binary::write_u32le(out, packed.len as u32);
    out.append(packed);
    pack(out, s.code_units);
    pack(out, s.nodes); pack(out, s.extras);
    pack(out, s.values);
    pack(out, s.properties);
    pack(out, s.units);
    pack(out, s.constants);
    pack(out, s.bytes);
    pack(out, s.sources);
    pack(out, s.bindings);
    pack(out, s.code_strings);
    pack(out, s.strings);
    pack(out, s.latin1);
    pack(out, s.shapes);
    pack(out, s.accessors);
    pack(out, s.keys);
    pack(out, s.conts);
    pack(out, s.sites);
    pack(out, s.site_sources);
    pack(out, s.site_records);
    pack(out, s.patterns);
    pack(out, s.pattern_ops);
    pack(out, s.buffer_data);
    pack(out, s.locations);
}

// The only input is the read-only image captured and verified by freeze
// before linking. External scripts, artifacts and child messages always
// take their separate validated loaders.
fn install(image: const u8[:], code: source::Code&, heap: source::Heap&, roots: snapshot::Binding[>..]&) -> bool {
    var at: i64 = 0; var headers: snapshot::Header[>..] = [];
    if !read(image, at, 1, headers) { return false; }
    let header = headers[0];
    if header.version != snapshot::VERSION || header.allocator != 1 { return false; }
    let n = header.ends;
    if !read(image, at, n[0], code.source_bytes) { return false; }
    if !read(image, at, n[1], code.functions) || !read(image, at, n[1], code.heights) { return false; }
    if !read(image, at, n[2], code.constants) { return false; }
    if !read(image, at, n[3], code.children) { return false; }
    if !read(image, at, n[1], code.cold) { return false; }
    code.span_meta.resize(code.functions.len, source::SpanMeta {});
    let size, ok = binary::read_u32le(image, at);
    if !ok || size > image.len - at - 4 || image.len > 4294967295 { return false; }
    at += 4;
    for i in code.cold.len {
        if code.cold[i] >= size { return false; }
        code.cold[i] += 1;
    }
    code.image.push(0); code.image.append(image[at..(at + size)]);
    at += size;
    if !read(image, at, n[5], code.units) { return false; }
    if header.extras < 0 || header.extras > n[6] || !read(image, at, n[6], heap.nodes) || !read(image, at, header.extras, heap.extras) { return false; }
    var extended: i64 = 0;
    for row, i in heap.nodes {
        if !snapshot::storage_fits(row, heap.extras, i, n) { return false; }
        if row.extended() { extended += 1; }
    }
    if extended != heap.extras.len { return false; }
    if !read(image, at, n[7], heap.values) { return false; }
    if !read(image, at, n[8], heap.properties) { return false; }
    if !read(image, at, n[9], heap.units) { return false; }
    if !read(image, at, n[10], heap.constants) { return false; }
    if !read(image, at, n[11], heap.source_bytes) { return false; }
    if !read(image, at, n[12], heap.source_ranges) { return false; }
    if !read(image, at, n[13], roots) { return false; }
    if !read(image, at, n[14], code.strings) { return false; }
    if !read(image, at, n[15], heap.strings) { return false; }
    if !read(image, at, n[16], heap.latin1) { return false; }
    if !read(image, at, n[17], heap.shapes) { return false; }
    if !read(image, at, n[18], heap.accessors) { return false; }
    if !read(image, at, n[19], heap.keys) { return false; }
    if !read(image, at, n[20], heap.conts) { return false; }
    if !read(image, at, n[21], code.sites) { return false; }
    if !read(image, at, n[22], code.site_sources) { return false; }
    if !read(image, at, n[23], code.site_records) { return false; }
    if !read(image, at, n[24], code.patterns) { return false; }
    if !read(image, at, n[25], code.pattern_ops) { return false; }
    if !read(image, at, n[26], heap.buffer_data) || header.buffer_end < heap.buffer_data.len { return false; }
    if !read(image, at, n[27], heap.locations) { return false; }
    if at != image.len || !indexed_bodies(code, n[4]) { return false; }
    code.decoded = code.functions.len; code.valid = true;
    var id = source::reserve_identity();
    while id == header.base || id == header.checkpoint { id = source::reserve_identity(); }
    snapshot::state(header, id, heap);
    heap.interned = snapshot::interned(heap);
    return true;
}
