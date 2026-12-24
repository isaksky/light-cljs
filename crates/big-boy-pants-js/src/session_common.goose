import std;
import os;
import .source_vm;
import .program;
import .js_lower;

// Session input, image validation and memory accounting shared by both
// the compiler coordinator and a persistent application heap.
fn retained(heap: const source::Heap&) -> i64 { return heap.buffer_end + bytes_of(heap.field_cache).len + bytes_of(heap.intrinsics).len + bytes_of(heap.tokens).len + bytes_of(heap.released).len + bytes_of(heap.name_sites).len + bytes_of(heap.demand_sites).len + bytes_of(heap.shape_sites_cache).len + bytes_of(heap.proto_watch).len + bytes_of(heap.proto_sites).len + bytes_of(heap.method_sites).len + bytes_of(heap.lexical_misses).len + bytes_of(heap.root_sites).len + bytes_of(heap.initializers).len + bytes_of(heap.dictionary_sites).len + bytes_of(heap.dict_dir).len + bytes_of(heap.dict_buckets).len + bytes_of(heap.transition_cache).len + bytes_of(heap.pattern_cache).len + bytes_of(heap.pattern_chars).len + bytes_of(heap.nodes).len + bytes_of(heap.extras).len + bytes_of(heap.values).len + bytes_of(heap.fills).len + bytes_of(heap.filled).len + bytes_of(heap.properties).len + bytes_of(heap.units).len + heap.latin1.len + bytes_of(heap.constants).len + heap.source_bytes.len + bytes_of(heap.source_ranges).len + bytes_of(heap.locations).len + bytes_of(heap.shapes).len + bytes_of(heap.accessors).len + bytes_of(heap.keys).len + bytes_of(heap.conts).len; }
fn read_exact(out: u8[>..]&, count: i64) -> bool {
    let before = out.len;
    return count == 0 || (count > 0 && read_stdin(out, count) && out.len - before == count);
}
fn compile_source(code: source::Code&, input: const u8[:], reason: u8[>..]&) -> i64 {
    var tree = js::Tree { inherited_strict: true }; var bytes: u8[>..] = [];
    if !js::compile(tree, input, bytes) {
        format(reason, if tree.refused { "Unsupported" } else { "SyntaxError" }, " emitted-byte=", tree.error_at, " ");
        for c in tree.message { reason.push(if c < 32 { 32 } else { c }); } return -1;
    }
    if code.functions.len == 0 {
        if !source::load_bytes(code, bytes) { format(reason, "Invalid program ", code.error, " pc=", code.error_pc); return -1; }
        return 0;
    }
    var part = source::Code {};
    if !source::load_bytes(part, bytes) { format(reason, "Invalid program ", part.error, " pc=", part.error_pc); return -1; }
    return source::append_code(code, part);
}

fn table_bytes(code: const source::Code&, heap: const source::Heap&) -> i64 {
    return code.image.len + bytes_of(code.cold).len + bytes_of(code.source_bytes).len + bytes_of(code.functions).len + bytes_of(code.constants).len + bytes_of(code.children).len + bytes_of(code.ins).len + code.depths.len + bytes_of(code.deep_depths).len + code.spans.len + bytes_of(code.span_meta).len + bytes_of(code.units).len + bytes_of(code.strings).len + bytes_of(code.heights).len
         + bytes_of(code.sites).len + bytes_of(code.site_sources).len + code.site_records.len + bytes_of(code.patterns).len + bytes_of(code.pattern_ops).len + retained(heap) + bytes_of(heap.strings).len;
}
