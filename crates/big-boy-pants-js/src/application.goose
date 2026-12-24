import std;
import os;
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
import .application_fork;

namespace application;

// One private process per interactive session. The compiler's service
// closure is the only entry point. A call suspended on a host request stays
// on its own VM stack, including when the callback invokes another unit.
fn frame_size() -> i64 {
    var header: u8[>..] = [];
    if !read_line(header) { return 0; }
    let n, ok = parse_int(header);
    return if ok && n > 0 && n <= session_wire::max_bytes { n } else { 0 };
}
fn input(bytes: u8[>..]&) -> bool {
    let n = frame_size();
    bytes.clear();
    return n > 0 && read_exact(bytes, n);
}
fn outer_input(bytes: u8[>..]&, available: i64, heap: source::Heap&, native: jit::Cache&) -> bool {
    let n = frame_size();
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
            send("MEMORY", "Insufficient BBP restore share"); return false;
        }
        return read_exact(bytes, n - 7);
    }
    return read_exact(bytes, n);
}
fn send(tag: const u8[:], data: const u8[:], used: i64 = 0) {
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
fn release_handles(heap: source::Heap&, bytes: u8[>..]&) {
    if heap.released.len == 0 { return; }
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
fn fail(msg: const u8[:]) { send("FAULT", msg); }
fn message(job: source::Job&, out: u8[>..]&) {
    if !source::describe_uncaught(out, job) {
        source::describe_fault(out, job.heap.code, job);
        if job.fault_pc >= 0 && job.fault_pc < job.heap.code.ins.len {
            let start, end = source::op_span(job.heap.code, job.fault_pc, job.fault_function); format(out, " at source bytes ", start, "..", end);
        }
    }
}
fn receive(heap: source::Heap&, bytes: u8[>..]&) -> source::Value, bool {
    if !input(bytes) { return source::js_undefined(), false; }
    return parse_request(heap, bytes);
}
fn parse_request(heap: source::Heap&, bytes: const u8[:]) -> source::Value, bool {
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
fn next_request(h: source::Heap&, bytes: u8[>..]&, pending: Export&) -> source::Value, bool {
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
    let v, ok = parse_request(h, bytes);
    if ok { pending = export_after(h, v); }
    return v, ok;
}
fn exchange(job: source::Job&, bytes: u8[>..]&) -> bool {
    if job.effect_kind != source::code(source::Builtin.External) || job.effect_count != 1 { return false; }
    bytes.clear();
    if !session_wire::encode(job.heap, job.effect_args[0], bytes) { return false; }
    if bytes == "[\"objectBytes\"]" {
        let size = retained(job.heap) + bytes_of(job.heap.strings).len;
        return source::deliver_effect(job, source::number(size));
    }
    if bytes == "[\"collect\"]" {
        source::reclaim(job); return source::deliver_effect(job, source::js_null());
    }
    send("HOST", bytes);
    let response, ok = receive(job.heap, bytes);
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

fn serve(memory: const u8[:], stack: const u8[:]) {
    let limit, mem_ok = parse_int(memory); let stack_limit, stack_ok = parse_int(stack);
    if !mem_ok || !stack_ok || limit < 1 || stack_limit < 1 { fail("Invalid BBP session limits"); return; }
    var code = source::Code {}; var heap = source::Heap { code: code, limits: limits(limit, stack_limit) };
    var roots: snapshot::Binding[>..] = [];
    {
        var image: u8[>..] = [];
        if !input(image) { return; }
        if !bootstrap(code, heap, image, roots) { fail("Invalid BBP service image"); return; }
    }
    dispatch(code, heap, roots, limit);
}

// Private entry of the statically linked CLI. `image` is the output of
// freeze() embedded at link time. Read-only for the entire process. Never
// accept a replacement from a file, command-line argument, or pipe.
fn embedded(image: const u8[:], limit: i64, stack_limit: i64) {
    if limit < 1 || stack_limit < 1 { fail("Invalid BBP session limits"); return; }
    var code = source::Code {}; var heap = source::Heap { code: code };
    var roots: snapshot::Binding[>..] = [];
    if !services::install(image, code, heap, roots) { fail("Invalid embedded BBP services"); return; }
    heap.limits = limits(limit, stack_limit);
    dispatch(code, heap, roots, limit);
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

fn dispatch(code: source::Code&, heap: source::Heap&, roots: const snapshot::Binding[:], limit: i64) {
    if roots.len != 2 || table_bytes(code, heap) > limit { send("MEMORY", "JavaScript memory limit exceeded"); return; }
    // A standalone evaluator owns its full limit. An isolate in a compiler
    // build starts with its guaranteed share. Ask the coordinator for
    // additional bytes only if the live tables still need them after GC.
    var grant = limit;
    var share: u8[>..] = [];
    if env("BBP_SESSION_SHARE", share) {
        let base, valid = parse_int(share);
        if !valid || base < 1 || base > limit { fail("Invalid BBP build share"); return; }
        if table_bytes(code, heap) > base { send("MEMORY", "Insufficient BBP build share"); return; }
        grant = base;
    }
    // Only paired hosts understand compact snapshot replies.
    var wire: u8[>..] = [];
    let compact = env("BBP_SNAPSHOT_WIRE", wire) && wire == "1";
    var entry = roots[0].value; var lexicals = roots[1].value;
    if entry.is_object() && source::node(heap, entry.id()).kind == node_kind::Array {
        let api = source::dense_slot(heap, entry, 0);
        let table = source::dense_slot(heap, entry, 1);
        if !api.is_object() || !table.is_object() { fail("Invalid BBP service bindings"); return; }
        source::install_intrinsics(heap, table);
        if heap.fault != source::Fault.None || table_bytes(code, heap) > grant { send("MEMORY", "JavaScript memory limit exceeded"); return; }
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
    send("OK", "null", initial);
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
        // Neither the previous response nor job-local loop scratch should
        // overlap a RESTORE frame admitted against the idle grant.
        reply.clear();
        source::invalidate_loops(loops);
        // Only this outer loop accepts fork controls. A nested callback
        // still requires a data frame. A pending automatic export always
        // runs before the next input is read.
        if !pending.requested {
            if !outer_input(bytes, available, heap, native) { return; }
            let save = bytes.len >= 5 && bytes[..5] == "FORK ";
            let restore = bytes.len >= 7 && bytes[..7] == "RESTORE";
            if save || restore {
                let idle = clean && heap.live_jobs == 0 && heap.fault == source::Fault.None &&
                    heap.released.len == 0 && code.valid;
                if save {
                    let cap, valid = parse_int(bytes[5..]);
                    if !idle || !valid || cap <= 0 {
                        send("REFUSE", "Invalid fork boundary or capacity", table_bytes(code, heap) + bytes_of(templates).len + jit::memory(native)); continue;
                    }
                    let before = table_bytes(code, heap) + bytes_of(templates).len + jit::memory(native);
                    if forks::collection_bytes(heap, floor) + bytes_of(templates).len > grant - before {
                        send("REFUSE", "Insufficient BBP fork collection share", before); continue;
                    }
                    forks::collect(heap, floor, entry, lexicals, templates);
                    release_handles(heap, bytes);
                    let used = table_bytes(code, heap) + bytes_of(templates).len + jit::memory(native);
                    available = grant - used;
                    if heap.tokens.len != 0 { send("REFUSE", "Live compiler tokens", used); continue; }
                    let room = grant - used - forks::scratch - 8 * code.cold.len;
                    var image: u8[>..] = [];
                    if !forks::encode(heap, entry, lexicals, templates, base, grant - jit::memory(native), min(room, min(cap, session_wire::max_bytes - 7)), image) {
                        send("REFUSE", "Unsupported state or image too large", used); continue;
                    }
                    send("FORK", image, used);
                    continue;
                }
                if !idle || restored || heap.tokens.len != 0 { fail("Unsafe BBP restore boundary"); return; }
                source::reset_loops(loops); jit::trim_cache(native); native.realm = -1;
                // Retire the worker's optional tables before charging the install.
                source::clear_indexes(heap, true);
                if !forks::install(bytes[7..], code, heap, entry, lexicals, templates, base, grant) {
                    if heap.fault == source::Fault.MemoryLimit { send("MEMORY", "Insufficient BBP restore share"); return; }
                    fail("Invalid BBP project snapshot"); return;
                }
                let required = table_bytes(code, heap) + bytes_of(templates).len;
                // The frame and validation scratch are dead. Admit optional
                // tables against the ordinary grant, as at initial dispatch.
                bytes.clear();
                enable_caches(heap, grant - required);
                let live = table_bytes(code, heap) + bytes_of(templates).len;
                available = grant - live; restored = true;
                next_collection = live + growth_interval;
                send("OK", "null", live);
                continue;
            }
        }

        heap.work = 0; heap.fault = source::Fault.None;
        var job = source::Job { heap: heap, lexicals: lexicals, effects_enabled: true, writable_code: code };
        job.rejection_observer = entry;
        job.inline_calls = true;
        job.templates.append(templates[..]);
        defer { source::retire(job); }
        let v, ok = next_request(heap, bytes, pending);
        if !ok {
            if heap.fault == source::Fault.MemoryLimit { send("MEMORY", "JavaScript memory limit exceeded"); }
            return;
        }
        let reply_kind = session_wire::reply_kind(heap, source::dense_slot(heap, v, 1), compact);
        if !source::start(job, entry, [v]) { message(job, reply); fail(reply); return; }
        job.floor = floor;
        // When a preceding call allocated a large backing store, recover
        // unreachable buffers before a new request can consume its budget.
        if heap.buffer_end > grant / 4 { heap.reclaim = true; }
        native.call_spare = grant - table_bytes(code, heap) - bytes_of(job.templates).len;
        loop {
            // Only compact short arrays on large heaps near their grant.
            // Use the existing collection schedule and safe points.
            job.pack_arrays = heap.nodes.len >= 131072 && next_collection >= grant;
            let allowance = 8192;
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
                    send("GROW", "", needed);
                    if !input(share) { return; }
                    let offered, valid = parse_int(share);
                    if !valid || offered < grant || offered > limit { fail("Invalid BBP heap grant"); return; }
                    grant = offered;
                }
                if needed > grant { send("MEMORY", "JavaScript memory limit exceeded"); return; }
            }
            if job.effect_pending {
                if !exchange(job, bytes) { fail("Invalid BBP callback frame"); return; }
            }
            if outcome != tiny::Outcome.Yielded { break; }
        }
        clean = job.status == tiny::Status.Complete && job.fault == source::Fault.None &&
            !job.effect_pending && job.frames.len == 0 && job.queue_head == job.queue.len &&
            job.rejection_head == job.rejections.len && job.claims == 0;
        if native.report { native.total_steps += job.steps; jit::report(native); }
        lexicals = job.lexicals;
        templates.clear(); templates.append(job.templates[..]);
        release_handles(heap, bytes);
        if job.fault == source::Fault.MemoryLimit { send("MEMORY", "JavaScript memory limit exceeded"); return; }
        if job.fault != source::Fault.None {
            pending = Export {};
            message(job, reply);
            if (!job.thrown && !source::catchable(job.fault)) || job.fault == source::Fault.StackLimit { fail(reply); return; }
            let used = table_bytes(code, heap) + bytes_of(templates).len + jit::memory(native);
            available = grant - used;
            send("ERROR", reply, used); continue;
        }
        if !session_wire::encode(heap, job.result, reply, reply_kind) { fail("Unsupported BBP service result"); return; }
        let used = table_bytes(code, heap) + bytes_of(templates).len + jit::memory(native);
        available = grant - used;
        if pending.requested && job.result.is_number() {
            // Publish this job before the next job can emit callbacks,
            // provenance releases or an error. The compiler reads in order.
            pending.id = job.result;
            send("EXPORT", reply, used);
        } else {
            pending = Export {};
            send("OK", reply, used);
        }
    }
}
