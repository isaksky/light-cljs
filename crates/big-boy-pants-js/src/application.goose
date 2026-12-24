import std;
import os;
import binary;
import .source_vm;
import .vm;
import .session_wire;
import .session_common;
import .realm;
import .snapshot;
import .service_image;
import .reclaim;
import .compiler_intrinsics;
import .templates;
import .regexp_object;
import .jit;
import .aot_services;
import .application_fork;

namespace application;

extern fn chan_param(handle: u64, which: i64) -> i64 = "bbp_chan_param";
extern fn chan_image_len(handle: u64) -> i64 = "bbp_chan_image_len";
extern fn chan_image_read(handle: u64, offset: i64, count: i64, out: u8[>..]&) -> bool = "bbp_chan_image_read";
extern fn chan_cancelled(handle: u64) -> bool = "bbp_chan_is_cancelled";
extern fn chan_push_drops(handle: u64, raw: const u8[:]) = "bbp_chan_push_drops";
extern fn chan_send_rep(handle: u64, tag: i64, data: const u8[:], used: i64) = "bbp_chan_send_rep";
extern fn chan_wait_req_len(handle: u64) -> i64 = "bbp_chan_wait_req_len";
extern fn chan_req_is_restore(handle: u64) -> bool = "bbp_chan_req_is_restore";
extern fn chan_take_req(handle: u64, out: u8[>..]&) = "bbp_chan_take_req";
extern fn chan_skip_req(handle: u64) = "bbp_chan_skip_req";
extern fn chan_worker_exited(handle: u64, ok: bool, reason: const u8[:]) = "bbp_chan_worker_exited";

fn tag_code(tag: const u8[:]) -> i64 {
    if tag == "OK" { return 1; }
    if tag == "EXPORT" { return 2; }
    if tag == "ERROR" { return 3; }
    if tag == "HOST" { return 4; }
    if tag == "GROW" { return 5; }
    if tag == "MEMORY" { return 6; }
    if tag == "FAULT" { return 7; }
    if tag == "FORK" { return 8; }
    if tag == "REFUSE" { return 9; }
    if tag == "DROP" { return 11; }
    return 7;
}

// One private process per interactive session (or a contained in-process
// worker thread when chan != 0). The compiler's service closure is the only
// entry point. A call suspended on a host request stays on its own VM stack,
// including when the callback invokes another unit.
fn frame_size(bin_frame: bool = false) -> i64 {
    if bin_frame {
        var hdr: u8[>..] = [];
        if !read_exact(hdr, 4) { return 0; }
        let n_u, ok = binary::read_u32le(hdr, 0);
        let n: i64 = n_u;
        return if ok && n > 0 && n <= session_wire::max_bytes { n } else { 0 };
    }
    var header: u8[>..] = [];
    if !read_line(header) { return 0; }
    let n, ok = parse_int(header);
    return if ok && n > 0 && n <= session_wire::max_bytes { n } else { 0 };
}
fn input(bytes: u8[>..]&, chan: u64 = 0, bin_frame: bool = false) -> bool {
    if chan != 0 {
        let n = chan_wait_req_len(chan);
        if n <= 0 || n > session_wire::max_bytes { return false; }
        bytes.clear();
        chan_take_req(chan, bytes);
        return true;
    }
    let n = frame_size(bin_frame);
    bytes.clear();
    return n > 0 && read_exact(bytes, n);
}
fn outer_input(bytes: u8[>..]&, available: i64, heap: source::Heap&, native: jit::Cache&, chan: u64 = 0, bin_frame: bool = false) -> bool {
    if chan != 0 {
        let n = chan_wait_req_len(chan);
        if n <= 0 || n > session_wire::max_bytes { return false; }
        if n > available && chan_req_is_restore(chan) {
            let before = retained(heap) + jit::memory(native);
            source::clear_indexes(heap, true); jit::trim_cache(native);
            if n > available + before - retained(heap) {
                chan_skip_req(chan);
                send("MEMORY", "Insufficient BBP restore share", 0, chan, bin_frame);
                return false;
            }
        }
        bytes.clear();
        chan_take_req(chan, bytes);
        return true;
    }
    let n = frame_size(bin_frame);
    if n == 0 { return false; }
    bytes.clear();
    if n > available && n >= 7 {
        if !read_exact(bytes, 7) { return false; }
        if bytes == "RESTORE" {
            // An oversized restore may fit after retiring disposable indexes.
            let before = retained(heap) + jit::memory(native);
            source::clear_indexes(heap, true); jit::trim_cache(native);
            if n <= available + before - retained(heap) { return read_exact(bytes, n - 7); }
            // Drain the frame before replying so a writer on a full pipe
            // can finish and observe MEMORY. Never buffer the whole image.
            var left = n - 7;
            while left > 0 {
                let size = min(left, 4096); bytes.clear();
                if !read_exact(bytes, size) { return false; }
                left -= size;
            }
            send("MEMORY", "Insufficient BBP restore share", 0, 0, bin_frame); return false;
        }
        return read_exact(bytes, n - 7);
    }
    return read_exact(bytes, n);
}
fn send(tag: const u8[:], data: const u8[:], used: i64 = 0, chan: u64 = 0, bin_frame: bool = false) {
    if chan != 0 {
        chan_send_rep(chan, tag_code(tag), data, used);
        return;
    }
    if bin_frame {
        var hdr: u8[>..] = [];
        hdr.push(tag_code(tag) as u8);
        hdr.push(0); hdr.push(0); hdr.push(0);
        binary::write_u32le(hdr, data.len as u32);
        binary::write_i64le(hdr, used);
        if data.len <= 4096 && tag != "FORK" {
            hdr.append(data);
            write_stdout(hdr);
        } else {
            write_stdout(hdr);
            if data.len > 0 { write_stdout(data); }
        }
        flush_stdout();
        return;
    }
    // stdout is unbuffered. Keep the temporary copy local to this send,
    // and never duplicate a project image or a large service result.
    if data.len <= 4096 && tag != "FORK" {
        var frame: u8[>..] = [];
        format(frame, tag, " ", data.len, " ", used, "\n");
        frame.append(data);
        write_stdout(frame);
    } else {
        print(tag, " ", data.len, " ", used); write_stdout(data);
    }
    flush_stdout();
}
// Retire a batch at the next service boundary. Contiguous IDs are
// common. Neither this report nor a grow request is a JS callback.
fn release_handles(heap: source::Heap&, bytes: u8[>..]&, chan: u64 = 0, bin_frame: bool = false) {
    if heap.released.len == 0 { return; }
    if chan != 0 {
        chan_push_drops(chan, bytes_of(heap.released));
        heap.released.clear();
        return;
    }
    if bin_frame {
        bytes.clear(); var i: i64 = 0;
        while i < heap.released.len {
            let first: u32 = heap.released[i]; var last = first; i += 1;
            while i < heap.released.len && heap.released[i] == last + 1 {
                last += 1; i += 1;
            }
            binary::write_u32le(bytes, first);
            binary::write_u32le(bytes, last);
            if bytes.len >= 65536 { send("DROP", bytes, 0, 0, true); bytes.clear(); }
        }
        if bytes.len > 0 { send("DROP", bytes, 0, 0, true); }
        heap.released.clear();
        return;
    }
    bytes.clear(); var i: i64 = 0;
    while i < heap.released.len {
        let first: i64 = heap.released[i]; var last = first; i += 1;
        while i < heap.released.len && heap.released[i] == last + 1 {
            last += 1; i += 1;
        }
        format(bytes, first, " ", last, " ");
        if bytes.len >= 65536 { send("DROP", bytes); bytes.clear(); }
    }
    if bytes.len > 0 { send("DROP", bytes); }
    heap.released.clear();
}
fn fail(msg: const u8[:], chan: u64 = 0, bin_frame: bool = false) { send("FAULT", msg, 0, chan, bin_frame); }
fn message(job: source::Job&, out: u8[>..]&) {
    if !source::describe_uncaught(out, job) {
        source::describe_fault(out, job.heap.code, job);
        if job.fault_pc >= 0 && job.fault_pc < job.heap.code.ins.len {
            let start, end = source::op_span(job.heap.code, job.fault_pc, job.fault_function); format(out, " at source bytes ", start, "..", end);
        }
    }
}
fn receive(heap: source::Heap&, bytes: u8[>..]&, chan: u64 = 0, bin_wire: bool = false) -> source::Value, bool {
    if !input(bytes, chan, bin_wire) { return source::js_undefined(), false; }
    return parse_request(heap, bytes, bin_wire);
}
fn parse_request(heap: source::Heap&, bytes: const u8[:], bin_wire: bool = false) -> source::Value, bool {
    if bin_wire {
        return session_wire::read_bin(heap, bytes);
    }
    var elements: source::Value[>..] = []; var at: i64 = 0;
    let v, ok = session_wire::read_value(heap, bytes, at, elements, 0);
    return v, ok && at == bytes.len;
}
// The compiler has already checked the argument snapshots and will
// export the next successful call's result. Keep only scalar IDs, limits
// and an optional trace frame across collection. A nested request enters
// through the suspended JS service and never reaches this queue.
struct Export {
    requested: bool          = false,
    id:        source::Value = source::js_undefined(), frame: source::Value = source::js_undefined(),
    nodes:     source::Value = source::js_undefined(), depth: source::Value = source::js_undefined(),
}
fn export_after(h: source::Heap&, request: source::Value) -> Export {
    let args = source::dense_slot(h, request, 2);
    let depth = source::dense_slot(h, args, 4);
    if !depth.is_number() { return Export {}; }
    let name = source::dense_slot(h, request, 1);
    let nodes = source::dense_slot(h, args, 3);
    let frame = source::dense_slot(h, request, 3);
    if !name.is_string() || !source::key_is(h, name, "call") || !nodes.is_number() ||
        (!frame.is_hole() && !frame.is_number()) { return Export {}; }
    return Export { requested: true, frame: if frame.is_hole() { source::js_undefined() } else { frame }, nodes: nodes, depth: depth };
}
fn next_request(h: source::Heap&, bytes: u8[>..]&, pending: Export&, bin_wire: bool = false) -> source::Value, bool {
    if pending.requested {
        let args = source::new_array(h, [pending.id, pending.nodes, pending.depth]);
        let frame = pending.frame;
        pending = Export {};
        let call = source::key_named(h, "call"); let name = source::key_named(h, "exportForm");
        let message = if frame.is_undefined() {
            source::new_array(h, [call, name, args])
        } else {
            source::new_array(h, [call, name, args, frame])
        };
        return message, h.fault == source::Fault.None;
    }
    let v, ok = parse_request(h, bytes, bin_wire);
    if ok { pending = export_after(h, v); }
    return v, ok;
}
fn exchange(job: source::Job&, bytes: u8[>..]&, chan: u64 = 0, bin_wire: bool = false) -> bool {
    if job.effect_kind != source::code(source::Builtin.External) || job.effect_count != 1 { return false; }
    let req = job.effect_args[0];
    if req.is_object() {
        let r .= source::node(job.heap, req.id());
        if r.kind == node_kind::Array && r.length == 1 && !r.initialized() {
            let tag = source::dense_slot(job.heap, req, 0);
            if tag.is_string() {
                if source::key_is(job.heap, tag, "objectBytes") {
                    let size = retained(job.heap) + bytes_of(job.heap.strings).len;
                    return source::deliver_effect(job, source::number(size));
                }
                if source::key_is(job.heap, tag, "collect") {
                    source::reclaim(job); return source::deliver_effect(job, source::js_null());
                }
            }
        }
    }
    bytes.clear();
    let encoded = if bin_wire {
        session_wire::encode_bin(job.heap, req, bytes)
    } else {
        session_wire::encode(job.heap, req, bytes)
    };
    if !encoded { return false; }
    send("HOST", bytes, 0, chan, bin_wire);
    let response, ok = receive(job.heap, bytes, chan, bin_wire);
    return ok && source::deliver_effect(job, response);
}
fn limits(limit: i64, stack_limit: i64) -> source::Limits {
    return source::Limits { nodes: min(8388608, limit / 64), values: min(16777216, limit / 8),
        units: min(16777216, limit / 2), properties: min(8388608, limit / 16),
        work:  0x7fffffffffffffff, steps: 0x7fffffffffffffff,
        frames: min(10000, max(16, stack_limit / 128)), stack: min(1048576, stack_limit), buffer_bytes: limit };
}

fn bootstrap(code: source::Code&, heap: source::Heap&, bytes: const u8[:],
             roots: snapshot::Binding[>..]&) -> bool {
    if !source::load_bytes(code, bytes) || !source::initialize(heap) { return false; }
    let host = source::builtin(heap, source::code(source::Builtin.External));
    if !source::install_field(heap, heap.global, "__lightSessionHost", host) { return false; }
    var job = source::Job { heap: heap, effects_enabled: true, writable_code: code };
    let entry = source::closure(heap, 0, []);
    if !source::start(job, entry, []) { return false; }
    defer { source::retire(job); }
    // The canonical services create a closure. They cannot consult the
    // embedder while constructing their initial state.
    if source::run(job, -1) != tiny::Outcome.Complete || job.fault != source::Fault.None { return false; }
    roots.push(snapshot::Binding { id: 0, generation: 1, value: job.result });
    roots.push(snapshot::Binding { id: 1, generation: 1, value: job.lexicals });
    return true;
}

// Only the build invokes this. An ordinary script never supplies snapshot
// bytes. The fresh heap owns everything the captured closures refer to.
fn freeze(input_path: const u8[:], output_path: const u8[:]) {
    var code = source::Code {}; var heap = source::Heap { code: code };
    var roots: snapshot::Binding[>..] = [];
    var image: u8[>..]                = [];
    assert(read_file(input_path, image));
    assert(bootstrap(code, heap, image, roots));
    var control = snapshot::Control {};
    var frozen = snapshot::capture(heap, roots, control);
    if control.error != snapshot::Error.None { print("Service snapshot: ", control.error); abort("Cannot freeze the service heap"); }
    var result: u8[>..] = [];
    services::encode(frozen, code.heights, result);
    assert(write_file(output_path, result));
}

fn bin_wire_env() -> bool {
    var bwire_env: u8[>..] = [];
    return env("BBP_BINARY_WIRE", bwire_env) && bwire_env == "1";
}

// FNV-1a-64 hash matching src/goose/aot_codegen.rs::fnv1a64 so out-of-process
// application sessions (including scripts/profile.bb PGO training) enable AOT
// iff the loaded GSP image matches the compiled AOT image.
fn aot_hash_gsp(bytes: const u8[:]) -> u64 {
    var h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= b;
        h *= 0x00000100000001b3;
    }
    return if h == 0 { 1 } else { h };
}

fn serve(memory: const u8[:], stack: const u8[:]) {
    let bin_wire = bin_wire_env();
    let limit, mem_ok = parse_int(memory); let stack_limit, stack_ok = parse_int(stack);
    if !mem_ok || !stack_ok || limit < 1 || stack_limit < 1 { fail("Invalid BBP session limits", 0, bin_wire); return; }
    var code = source::Code {}; var heap = source::Heap { code: code, limits: limits(limit, stack_limit) };
    var roots: snapshot::Binding[>..] = [];
    {
        var image: u8[>..] = [];
        if !input(image, 0, bin_wire) { return; }
        let aot_match = source::aot_image_hash() != 0 && aot_hash_gsp(image) == source::aot_image_hash();
        if !bootstrap(code, heap, image, roots) { fail("Invalid BBP service image", 0, bin_wire); return; }
        code.aot_enabled = aot_match;
    }
    dispatch(code, heap, roots, limit);
}

// Private entry of the statically linked CLI. `image` is the output of
// freeze() embedded at link time. Read-only for the entire process. Never
// accept a replacement from a file, command-line argument, or pipe.
fn embedded(image: const u8[:], limit: i64, stack_limit: i64) {
    let bin_wire = bin_wire_env();
    if limit < 1 || stack_limit < 1 { fail("Invalid BBP session limits", 0, bin_wire); return; }
    var code = source::Code {}; var heap = source::Heap { code: code };
    var roots: snapshot::Binding[>..] = [];
    if !services::install(image, code, heap, roots) { fail("Invalid embedded BBP services", 0, bin_wire); return; }
    code.aot_enabled = source::aot_image_hash() != 0;
    heap.limits = limits(limit, stack_limit);
    dispatch(code, heap, roots, limit);
}

// Stream the process-shared read-only embedded service image directly in
// 64 KiB blocks so each in-process worker avoids allocating a temporary
// multi-megabyte copy of the entire image at startup.
fn read_chan<T>(chan: u64, image_len: i64, at: i64&, n: i64, rows: T[>..]&, scratch: u8[>..]&, prefix: i64 = 0) -> bool {
    if n < prefix || n > 8388608 || rows.len != prefix { return false; }
    while rows.len < n {
        if 4 > image_len - at { return false; }
        scratch.clear();
        if !chan_image_read(chan, at, 4, scratch) { return false; }
        let size, ok = binary::read_u32le(scratch, 0);
        if !ok || size > 65536 + 10 || size > image_len - at - 4 { return false; }
        at += 4;
        scratch.clear();
        if !chan_image_read(chan, at, size, scratch) { return false; }
        var part, valid = from_bytes<T[>..]>(scratch);
        if !valid || part.len == 0 || part.len > n - rows.len { return false; }
        rows.append(part); at += size;
    }
    return true;
}

fn install_inprocess(chan: u64, code: source::Code&, heap: source::Heap&, roots: snapshot::Binding[>..]&) -> bool {
    let image_len = chan_image_len(chan);
    if image_len <= 0 || image_len > 4294967295 { return false; }
    var at: i64 = 0; var scratch: u8[>..] = []; var headers: snapshot::Header[>..] = [];
    if !read_chan(chan, image_len, at, 1, headers, scratch) { return false; }
    let header = headers[0];
    if header.version != snapshot::VERSION || header.allocator != 1 { return false; }
    let n = header.ends;
    if !read_chan(chan, image_len, at, n[0], code.source_bytes, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[1], code.functions, scratch) || !read_chan(chan, image_len, at, n[1], code.heights, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[2], code.constants, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[3], code.children, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[1], code.cold, scratch) { return false; }
    code.span_meta.resize(code.functions.len, source::SpanMeta {});
    if 4 > image_len - at { return false; }
    scratch.clear();
    if !chan_image_read(chan, at, 4, scratch) { return false; }
    let size, ok = binary::read_u32le(scratch, 0);
    if !ok || size > image_len - at - 4 { return false; }
    at += 4;
    for i in code.cold.len {
        if code.cold[i] >= size { return false; }
        code.cold[i] += 1;
    }
    code.image.push(0);
    if !chan_image_read(chan, at, size, code.image) { return false; }
    at += size;
    if !read_chan(chan, image_len, at, n[5], code.units, scratch) { return false; }
    if header.extras < 0 || header.extras > n[6] || !read_chan(chan, image_len, at, n[6], heap.nodes, scratch) || !read_chan(chan, image_len, at, header.extras, heap.extras, scratch) { return false; }
    var extended: i64 = 0;
    for row, i in heap.nodes {
        if !snapshot::storage_fits(row, heap.extras, i, n) { return false; }
        if row.extended() { extended += 1; }
    }
    if extended != heap.extras.len { return false; }
    if !read_chan(chan, image_len, at, n[7], heap.values, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[8], heap.properties, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[9], heap.units, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[10], heap.constants, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[11], heap.source_bytes, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[12], heap.source_ranges, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[13], roots, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[14], code.strings, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[15], heap.strings, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[16], heap.latin1, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[17], heap.shapes, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[18], heap.accessors, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[19], heap.keys, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[20], heap.conts, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[21], code.sites, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[22], code.site_sources, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[23], code.site_records, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[24], code.patterns, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[25], code.pattern_ops, scratch) { return false; }
    if !read_chan(chan, image_len, at, n[26], heap.buffer_data, scratch) || header.buffer_end < heap.buffer_data.len { return false; }
    if !read_chan(chan, image_len, at, n[27], heap.locations, scratch) { return false; }
    if at != image_len || !services::indexed_bodies(code, n[4]) { return false; }
    code.decoded = code.functions.len; code.valid = true;
    var id = source::reserve_identity();
    while id == header.base || id == header.checkpoint { id = source::reserve_identity(); }
    snapshot::state(header, id, heap);
    heap.interned = snapshot::interned(heap);
    return true;
}

fn embedded_inprocess(chan: u64) {
    let limit = chan_param(chan, 0);
    let stack_limit = chan_param(chan, 1);
    let share_grant = chan_param(chan, 2);
    let wire_mode = chan_param(chan, 3);
    if limit < 1 || stack_limit < 1 { fail("Invalid BBP session limits", chan); return; }
    var code = source::Code {}; var heap = source::Heap { code: code };
    var roots: snapshot::Binding[>..] = [];
    if !install_inprocess(chan, code, heap, roots) {
        fail("Invalid embedded BBP services", chan); return;
    }
    code.aot_enabled = source::aot_image_hash() != 0;
    trim_memory();
    heap.limits = limits(limit, stack_limit);
    dispatch(code, heap, roots, limit, chan, share_grant, wire_mode);
}

// Pay for required service bindings first. Optional tables and the growing
// watch bitset together fit the spare grant, even at the admission threshold.
fn enable_caches(heap: source::Heap&, spare: i64) {
    if spare < 1048576 || !source::unlimited_application(heap) || heap.proto_sites.len != 0 { return; }
    // A method plan can depend on a prototype visited inside data_slot.
    // Never enable a partial watch range that could miss such a dependency.
    if heap.limits.nodes < 0 || heap.limits.nodes > 8388608 { return; }
    let words = (max(heap.nodes.len, heap.image.nodes + heap.limits.nodes) + 63) / 64;
    let before = retained(heap);
    heap.name_sites.resize(source::protocol_blocks, source::NameBlock {});
    heap.demand_sites.resize(512, source::DemandSite {});
    heap.shape_sites_cache.resize(source::shape_sites, source::ShapeSite {});
    heap.proto_sites.resize(source::proto_sites_len, source::ProtoSite {});
    heap.method_sites.resize(source::method_sites_len, source::MethodSite {});
    heap.lexical_misses.resize(source::lexical_misses_len, source::LexicalMiss {});
    heap.root_sites.resize(source::root_sites_len, source::RootSite {});
    heap.transition_cache.resize(source::shape_sites, 0);
    heap.dictionary_sites.resize(source::shape_sites, 0);
    heap.initializers.resize(source::initializer_sites, source::Initializer {});
    heap.field_cache.resize(source::field_sites, source::FieldSite {});
    let fixed = retained(heap) - before;
    if fixed + words * 8 > spare { source::clear_lookup_indexes(heap); return; }
    heap.resolution.watch_words = words;
}

// Once a full growth interval has survived a collection or restore,
// give back cold setup and compiler scratch. Do this before the next
// slide, while the nursery still occupies the pages it will reuse.
// A partial OS refusal is harmless and must not cause repeated trims.
inline fn trim_setup_once(trimmed: bool&, initial: i64, growth_interval: i64, next_collection: i64) {
    if !trimmed && next_collection >= initial + 2 * growth_interval {
        trimmed = true;
        trim_memory();
    }
}

fn dispatch(code: source::Code&, heap: source::Heap&, roots: const snapshot::Binding[:], limit: i64, chan: u64 = 0, share_override: i64 = 0, wire_mode: i64 = 0) {
    let bin_wire = if chan != 0 { wire_mode == 1 } else { bin_wire_env() };
    let ok_null: const u8[:] = if bin_wire { "\x00" } else { "null" };
    if roots.len != 2 || table_bytes(code, heap) > limit { send("MEMORY", "JavaScript memory limit exceeded", 0, chan, bin_wire); return; }
    // A standalone evaluator owns its full limit. An isolate in a compiler
    // build starts with its guaranteed share. Ask the coordinator for
    // additional bytes only if the live tables still need them after GC.
    var grant = limit;
    var share: u8[>..] = [];
    if chan != 0 {
        if share_override > 0 {
            if share_override > limit { fail("Invalid BBP build share", chan, bin_wire); return; }
            if table_bytes(code, heap) > share_override { send("MEMORY", "Insufficient BBP build share", 0, chan, bin_wire); return; }
            grant = share_override;
        }
    } else if env("BBP_SESSION_SHARE", share) {
        let base, valid = parse_int(share);
        if !valid || base < 1 || base > limit { fail("Invalid BBP build share", 0, bin_wire); return; }
        if table_bytes(code, heap) > base { send("MEMORY", "Insufficient BBP build share", 0, 0, bin_wire); return; }
        grant = base;
    }
    // Only paired hosts understand compact snapshot replies.
    var wire: u8[>..] = [];
    let compact = if chan != 0 || bin_wire { true } else { env("BBP_SNAPSHOT_WIRE", wire) && wire == "1" };
    var entry = roots[0].value; var lexicals = roots[1].value;
    if entry.is_object() && source::node(heap, entry.id()).kind == node_kind::Array {
        let api = source::dense_slot(heap, entry, 0);
        let table = source::dense_slot(heap, entry, 1);
        if !api.is_object() || !table.is_object() { fail("Invalid BBP service bindings", chan, bin_wire); return; }
        source::install_intrinsics(heap, table);
        if heap.fault != source::Fault.None || table_bytes(code, heap) > grant { send("MEMORY", "JavaScript memory limit exceeded", 0, chan, bin_wire); return; }
        entry = api;
    }
    enable_caches(heap, grant - table_bytes(code, heap));
    let floor = source::tops(heap);
    var bytes: u8[>..] = []; var reply: u8[>..] = [];
    // Keep long sessions bounded even when the host grants a large
    // budget. Grow the collection interval with retained program data so
    // a growing live set is not rescanned on each dispatcher slice.
    let initial = table_bytes(code, heap);
    let growth_interval = 6 * 1024 * 1024;
    var next_collection = initial + growth_interval;
    var trimmed_setup = false;
    send("OK", ok_null, initial, chan, bin_wire);
    // Field sites cache positions in the append-only code and shape tables.
    // Reuse their storage across requests in this realm. Every compaction
    // invalidates them, including a host-requested collection. Loop traces
    // belong to just one job and stop at each host effect.
    var native = jit::Cache {}; jit::open(native);
    defer { jit::close(native); }
    var loops = source::LoopCache { native_enabled: native.enabled };
    // A compiler session is one JS realm. A fresh request gets a new
    // execution stack, but a tagged template keeps its per-site identity.
    var templates: source::TemplateSite[>..] = [];
    var pending = Export {};
    let base = snapshot::heap_ends(heap, roots);
    var available = grant - initial;
    var clean = true; var restored = false;
    loop {
        if chan != 0 && chan_cancelled(chan) { return; }
        // Neither the previous response nor job-local loop scratch should
        // overlap a RESTORE frame admitted against the idle grant.
        reply.clear();
        source::invalidate_loops(loops);
        // Only this outer loop accepts fork controls. A nested callback
        // still requires a data frame. A pending automatic export always
        // runs before the next input is read.
        if !pending.requested {
            if !outer_input(bytes, available, heap, native, chan, bin_wire) { return; }
            let save = bytes.len >= 5 && bytes[..5] == "FORK ";
            let restore = bytes.len >= 7 && bytes[..7] == "RESTORE";
            if save || restore {
                let idle = clean && heap.live_jobs == 0 && heap.fault == source::Fault.None &&
                    heap.released.len == 0 && code.valid;
                if save {
                    let cap, valid = parse_int(bytes[5..]);
                    if !idle || !valid || cap <= 0 {
                        send("REFUSE", "Invalid fork boundary or capacity", table_bytes(code, heap) + bytes_of(templates).len + jit::memory(native), chan, bin_wire); continue;
                    }
                    let before = table_bytes(code, heap) + bytes_of(templates).len + jit::memory(native);
                    if forks::collection_bytes(heap, floor) + bytes_of(templates).len > grant - before {
                        send("REFUSE", "Insufficient BBP fork collection share", before, chan, bin_wire); continue;
                    }
                    forks::collect(heap, floor, entry, lexicals, templates);
                    release_handles(heap, bytes, chan, bin_wire);
                    let used = table_bytes(code, heap) + bytes_of(templates).len + jit::memory(native);
                    available = grant - used;
                    if heap.tokens.len != 0 { send("REFUSE", "Live compiler tokens", used, chan, bin_wire); continue; }
                    let room = grant - used - forks::scratch - 8 * code.cold.len;
                    var image: u8[>..] = [];
                    if !forks::encode(heap, entry, lexicals, templates, base, grant - jit::memory(native), min(room, min(cap, session_wire::max_bytes - 7)), image) {
                        send("REFUSE", "Unsupported state or image too large", used, chan, bin_wire); continue;
                    }
                    send("FORK", image, used, chan, bin_wire);
                    continue;
                }
                if !idle || restored || heap.tokens.len != 0 { fail("Unsafe BBP restore boundary", chan, bin_wire); return; }
                source::reset_loops(loops); jit::trim_cache(native); native.realm = -1;
                // Retire the worker's optional tables before charging the install.
                source::clear_indexes(heap, true);
                if !forks::install(bytes[7..], code, heap, entry, lexicals, templates, base, grant) {
                    if heap.fault == source::Fault.MemoryLimit { send("MEMORY", "Insufficient BBP restore share", 0, chan, bin_wire); return; }
                    fail("Invalid BBP project snapshot", chan, bin_wire); return;
                }
                let required = table_bytes(code, heap) + bytes_of(templates).len;
                // The frame and validation scratch are dead. Admit optional
                // tables against the ordinary grant, as at initial dispatch.
                bytes.clear();
                enable_caches(heap, grant - required);
                let live = table_bytes(code, heap) + bytes_of(templates).len;
                available = grant - live; restored = true;
                next_collection = live + growth_interval;
                send("OK", ok_null, live, chan, bin_wire);
                continue;
            }
        }

        heap.work = 0; heap.fault = source::Fault.None;
        var job = source::Job { heap: heap, lexicals: lexicals, effects_enabled: true, writable_code: code };
        job.rejection_observer = entry;
        job.inline_calls = true;
        job.templates.append(templates[..]);
        defer { source::retire(job); }
        let v, ok = next_request(heap, bytes, pending, bin_wire);
        if !ok {
            if heap.fault == source::Fault.MemoryLimit { send("MEMORY", "JavaScript memory limit exceeded", 0, chan, bin_wire); }
            return;
        }
        let reply_kind = session_wire::reply_kind(heap, source::dense_slot(heap, v, 1), compact);
        if !source::start(job, entry, [v]) { message(job, reply); fail(reply, chan, bin_wire); return; }
        job.floor = floor;
        // When a preceding call allocated a large backing store, recover
        // unreachable buffers before a new request can consume its budget.
        if heap.buffer_end > grant / 4 { heap.reclaim = true; }
        native.call_spare = grant - table_bytes(code, heap) - bytes_of(job.templates).len;
        loop {
            if chan != 0 && chan_cancelled(chan) { return; }
            // Only compact short arrays on large heaps near their grant.
            // Use the existing collection schedule and safe points.
            job.pack_arrays = heap.nodes.len >= 131072 && next_collection >= grant;
            let allowance = if (code.aot_enabled && native.aot_enabled) || native.method_enabled { 65536 } else { 8192 };
            let compiled = loops.inline_ready && loops.native_enabled && jit::advance(native, loops, job,
                grant - table_bytes(code, heap) - bytes_of(job.templates).len);
            let outcome = if compiled { tiny::Outcome.Yielded } else { source::run_unlimited_application(job, allowance, loops, native) };
            if table_bytes(code, heap) + bytes_of(job.templates).len + jit::memory(native) > min(grant, next_collection) {
                source::invalidate_loops(loops);
                trim_setup_once(trimmed_setup, initial, growth_interval, next_collection);
                source::reclaim(job);
                let live = table_bytes(code, heap) + bytes_of(job.templates).len;
                // Code can always be recompiled. Retire it before growing
                // a worker's share or reporting a JavaScript memory fault.
                if live + jit::memory(native) > grant { jit::trim_cache(native); }
                let needed = live + jit::memory(native);
                // Large, mostly live program tables should not buy an
                // unbounded amount of nursery space in every worker.
                let interval = max(growth_interval, (needed - initial) * 3 / 4);
                next_collection = needed + min(25 * 1024 * 1024, interval);
                if needed > grant && needed <= limit {
                    send("GROW", "", needed, chan, bin_wire);
                    if !input(share, chan, bin_wire) { return; }
                    let offered, valid = parse_int(share);
                    if !valid || offered < grant || offered > limit { fail("Invalid BBP heap grant", chan, bin_wire); return; }
                    grant = offered;
                }
                if needed > grant { send("MEMORY", "JavaScript memory limit exceeded", 0, chan, bin_wire); return; }
            }
            if job.effect_pending {
                if !exchange(job, bytes, chan, bin_wire) {
                    if chan != 0 && chan_cancelled(chan) { return; }
                    fail("Invalid BBP callback frame", chan, bin_wire); return;
                }
            }
            if outcome != tiny::Outcome.Yielded { break; }
        }
        clean = job.status == tiny::Status.Complete && job.fault == source::Fault.None &&
            !job.effect_pending && job.frames.len == 0 && job.queue_head == job.queue.len &&
            job.rejection_head == job.rejections.len && job.claims == 0;
        if native.report { jit::report(native); }
        lexicals = job.lexicals;
        templates.clear(); templates.append(job.templates[..]);
        release_handles(heap, bytes, chan, bin_wire);
        if job.fault == source::Fault.MemoryLimit { send("MEMORY", "JavaScript memory limit exceeded", 0, chan, bin_wire); return; }
        if job.fault != source::Fault.None {
            pending = Export {};
            message(job, reply);
            if (!job.thrown && !source::catchable(job.fault)) || job.fault == source::Fault.StackLimit { fail(reply, chan, bin_wire); return; }
            let used = table_bytes(code, heap) + bytes_of(templates).len + jit::memory(native);
            available = grant - used;
            send("ERROR", reply, used, chan, bin_wire); continue;
        }
        let encoded = if bin_wire {
            session_wire::encode_bin(heap, job.result, reply, reply_kind)
        } else {
            session_wire::encode(heap, job.result, reply, reply_kind)
        };
        if !encoded { fail("Unsupported BBP service result", chan, bin_wire); return; }
        let used = table_bytes(code, heap) + bytes_of(templates).len + jit::memory(native);
        available = grant - used;
        if pending.requested && job.result.is_number() {
            // Publish this job before the next job can emit callbacks,
            // provenance releases or an error. The compiler reads in order.
            pending.id = job.result;
            send("EXPORT", reply, used, chan, bin_wire);
        } else {
            pending = Export {};
            send("OK", reply, used, chan, bin_wire);
        }
    }
}
