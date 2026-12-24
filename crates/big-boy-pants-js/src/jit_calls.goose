import std;
import .source_vm;
import .jit;
import .jit_calls_plan;
import .jit_calls_emit;
import .realm;

namespace source;

extern fn enter_call(address: u64, bank: u64&, nodes: const u8&, values: const u8&, constants: const u8&, node_count: i64, value_count: i64) -> i64 = "bbp_jit_call";

// Entries below hot_call count observations. Above it they select a page.
// A collision or an unprofitable specialization leaves the call portable.
let hot_call = 512;
let call_disabled = 65535;

// A host may reuse a backend across slices. Never take a page that
// assumed no recursive reuse or an uncharged lookup under different limits,
// or that depended on another realm's constants and shapes.
inline fn prepare_dispatch(c: jit::Cache&, job: const Job&, unlimited: bool) {
    let h .= job.heap;
    let cached = h.shape_sites_cache.len == shape_sites && h.dictionary_sites.len == shape_sites;
    if c.realm != h.identity || c.unlimited != unlimited || c.cached != cached || job.floor.strings < c.string_floor {
        if c.functions.len != 0 || c.fragments.len != 0 { jit::drop_calls(c); }
        c.realm = h.identity; c.unlimited = unlimited; c.cached = cached;
    }
    c.string_floor = job.floor.strings;
}
fn compile_call(cache: jit::Cache&, owner: Job&, fid: i64, target: Value, receiver: Value, args: const Value[:]) -> i64 {
    let c .= owner_ref(cache); let job .= owner_ref(owner); let heap .= job.heap;
    if c.functions.len >= jit::call_entries { return -1; }
    var p = calls::Plan {};
    var ok = false;
    for _ in calls::max_frames + 1 {
        p = calls::Plan {};
        ok = calls::record(p, heap, target, receiver, args);
        if !ok && p.cold_callee >= 0 {
            let wc = job.writable_code;
            if wc && thaw(wc, p.cold_callee) { continue; }
        }
        break;
    }
    if !ok || p.required_strings > c.string_floor || p.cost < 3 { return -1; }
    var e = calls::Emitter { arm: c.arm };
    if !calls::lower(e, p, min(c.page_size, 4096)) { return -1; }
    // Separate guards and machine bytes from per-function accounting.
    // Repeated predicates in emitted namespaces often generate one leaf.
    var entry = jit::CallPage { address: 0, function: fid, argc: args.len, steps: p.cost, work: p.work - p.variable_work,
        nested: p.calls - 1, reads: p.reads, constants: heap.constants.len, dense: p.dense, types: p.types };
    let remaining = c.call_spare - jit::memory(c) - bytes_of([entry]).len;
    if remaining < 0 { return -1; }
    var address: u64 = 0;
    for page in c.call_pages {
        if page.size == e.bytes.len && e.bytes[..] == c.call_keys[page.start..(page.start + page.size)] {
            address = page.address; c.call_reused += 1; break;
        }
    }
    if address == 0 {
        if c.call_pages.len >= jit::call_pages || c.page_size + e.bytes.len > remaining { return -1; }
        address = jit::publish(e.bytes[0], e.bytes.len, c.page_size);
        if address == 0 { c.calls_enabled = false; return -1; }
        c.call_pages.push(jit::Page { address: address, start: c.call_keys.len, size: e.bytes.len });
        c.call_keys.append(e.bytes);
    }
    entry.address = address; c.functions.push(entry);
    c.call_compiled += 1; return c.functions.len - 1;
}
fn verify_call(heap_owner: const Heap&, target: Value, receiver: Value, args: const Value[:], result: Value, steps: i64, work: i64) {
    let h .= heap_view(heap_owner);
    var p = calls::Plan {};
    if !calls::record(p, h, target, receiver, args) || p.cost != steps || p.work != work ||
        p.rows[p.result].value != result { abort("native JavaScript call diverged from the bytecode path"); }
}
inline fn call_jit_hot(cache: jit::Cache&, job: const Job&, fid: i64, argc: i64) -> bool {
    let c .= owner_ref(cache);
    if !c.calls_enabled || argc > calls::max_args || job.protected_nodes != 0 || job.root_receiver.is_object() { return false; }
    if c.route.len == 0 { return true; }
    let index = fid & (jit::route_count - 1);
    let route = c.route[index];
    if route == call_disabled { return false; }
    if route < hot_call { c.route[index] += 1; return false; }
    return true;
}
fn run_prepared_call(cache: jit::Cache&, owner: Job&, top: i64, pc: i64, target: Value, receiver: Value, first: i64, base: i64, allowance: i64, ran_in: i64, used_in: i64) -> bool, i64, i64, i64 {
    let c .= owner_ref(cache); let job .= owner_ref(owner);
    var used = used_in;
    if ran_in != 0 { job.steps += ran_in; job.heap.work += ran_in; used += ran_in; }
    var left = fuel(job, allowance, used);
    if left <= 0 { return false, 0, used, left; }
    job.frames[top].pc = pc;
    let steps = prepared_call(c, job, target, receiver, first, base, left);
    if steps > 0 {
        job.steps += steps; job.heap.work += steps; used += steps;
        left = fuel(job, allowance, used);
        return true, 0, used, left;
    }
    return false, 0, used, left;
}

fn prepared_call(cache: jit::Cache&, owner: Job&, target: Value, receiver: Value, first: i64, base: i64, left: i64) -> i64 {
    let c .= owner_ref(cache); let job .= owner_ref(owner);
    if !c.calls_enabled || job.operands.len - first > calls::max_args || job.protected_nodes != 0 || job.root_receiver.is_object() { return 0; }
    let h .= job.heap;
    let fid = calls::closure(h, target);
    if fid < 0 { return 0; }
    if c.route.len == 0 {
        if c.call_spare < jit::memory(c) + jit::route_count * 2 + c.page_size { return 0; }
        c.route.resize(jit::route_count, 0);
    }
    let index = fid & (jit::route_count - 1);
    let route = c.route[index];
    if route == call_disabled { return 0; }
    if route < hot_call { c.route[index] += 1; return 0; }
    // Even a page for a nonrecursive leaf can start result reuse in its caller.
    if job.frames[job.frames.len - 1].callee == target && can_start_memo(h, job.operands.len - first) { return 0; }
    var page = (route as i64) - hot_call - 1;
    if page < 0 {
        page = compile_call(c, job, fid, target, receiver, job.operands[first..]);
        if page < 0 { c.route[index] = call_disabled; c.call_rejected += 1; return 0; }
        c.route[index] = (hot_call + 1 + page) as u16;
    }
    let p .= c.functions[page];
    // The caller settles the instructions immediately. Work must also
    // cover every activation and charged operation on this path.
    if left < p.steps { return 0; }
    // A recorded path has at most max_rows virtual locals, max_rows
    // operands and max_args saved arguments per inlined activation.
    let extra = 2 * calls::max_rows + calls::max_frames * calls::max_args;
    if p.function != fid || p.argc != job.operands.len - first || h.constants.len < p.constants ||
        h.constants.len == 0 || h.values.len == 0 || job.frames.len + calls::max_frames >= h.limits.frames ||
        job.locals.len + job.operands.len + extra >= h.limits.stack { return 0; }

    var work = p.work;
    if p.types.count != 0 {
        let extra_work = calls::spelling_work(h, job.operands[first + p.types.input - 2]);
        if extra_work < 0 { return 0; }
        work += extra_work * p.types.count;
    }
    if h.limits.work - h.work < p.steps + work || p.dense && !clean_indices(h) { return 0; }
    c.arguments[0] = target.word; c.arguments[1] = receiver.word;
    for i in p.argc { c.arguments[i + 2] = job.operands[first + i].word; }
    if enter_call(p.address, c.arguments[0], bytes_of(h.nodes)[0], bytes_of(h.values)[0], bytes_of(h.constants)[0], h.nodes.len, h.values.len) == 0 {
        p.misses += 1; c.call_misses += 1;
        if p.misses >= 64 && p.misses > p.hits { c.route[index] = call_disabled; }
        return 0;
    }
    let result = Value { word: c.arguments[0] };
    if c.verify { verify_call(h, target, receiver, job.operands[first..], result, p.steps, work); }
    p.hits += 1; c.call_hits += 1; c.call_steps += p.steps;
    c.call_reads += p.reads; c.call_inlined += p.nested;
    h.work += work;
    job.operands.resize(base); job.operands.push(result);
    return p.steps;
}
