import std;
import .source_vm;
import .jit;
import .jit_calls;
import .jit_calls_plan;
import .jit_calls_emit;
import .export_schema;

namespace source;

extern fn enter_fragment(address: u64, bank: u64&, nodes: const u8&, values: const u8&, constants: const u8&,
    node_count: i64, value_count: i64, locals: u64&, operands: u64&, properties: const u8&, property_count: i64) -> i64 = "bbp_jit_fragment";

let fragment_sites = 16384;
let fragment_limit = 1280;
// Allow room for second paths under the existing entry cap.
let fragment_warmup = 640;
let min_fragment_steps = 8;

// Pack small leaves into a page. Keep a byte copy only of the last page.
// Publish a new RX mapping before retiring the previous mapping. No leaf
// can be running while this session compiles or updates its entry points.
fn publish_fragment(cache: jit::Cache&, bytes: const u8[:], entry_bytes: i64) -> u64 {
    let c .= owner_ref(cache);
    if bytes.len == 0 || bytes.len > c.page_size { return 0; }
    let aligned = (c.tail.len + 15) & ~15;
    let fresh = c.images.len == 0 || aligned + bytes.len > c.page_size;
    let start = if fresh { 0 } else { aligned };
    let growth = start + bytes.len - c.tail.len + (if fresh { c.page_size + 8 } else { 0 });
    if jit::memory(c) + entry_bytes + growth > c.call_spare { return 0; }
    c.tail.resize(start, 0); c.tail.append(bytes);
    let address = jit::publish(c.tail[0], c.tail.len, c.page_size);
    if address == 0 {
        c.fragments_enabled = false; c.tail.clear(); return 0;
    }
    if fresh {
        c.images.push(address); c.tail_first = c.fragments.len;
    } else {
        let old = c.images[c.images.len - 1];
        for i in c.tail_first..c.fragments.len {
            c.fragments[i].address = address + (c.fragments[i].address - old);
        }
        c.images[c.images.len - 1] = address;
        jit::drop_page(old, c.page_size);
    }
    return address + (start as u64);
}

// Preserve the initial rows even if tracing fails. Verification uses them
// to check that a guard miss left every live frame word intact.
fn record_fragment(p: calls::Plan&, s: calls::State&, owner: const Job&, fr: const Frame&, pc: i64, mode: calls::Trace, exit_pc: i64 = -1, exit_steps: i64 = -1) -> bool {
    let job .= job_const_view(owner);
    let h .= job.heap; let f = h.code.functions[fr.function];
    let callee = calls::input(p, fr.callee);
    let receiver = calls::input(p, fr.receiver);
    for i in f.locals { s.slots.push(calls::input(p, job.locals[fr.local_base + i])); }
    for v in job.operands[fr.operand_base..] { s.stack.push(calls::input(p, v)); }
    s.missing = calls::literal(p, js_undefined());
    s.frames.push(calls::Activation { callee: callee, receiver: receiver, row: f, pc: pc, base: 0, operands: 0, count: fr.argument_count });
    // The interpreter can defer materializing strict arguments until a
    // local read. That slot must stay on the interpreter path.
    if f.strict && f.count >= 2 && (match h.code.ins[f.start] { Arguments, ArgumentsStore => true, _ => false }) {
        match h.code.ins[f.start + 1] { Store st => { s.frames[0].arguments = st.slot; }, _ => {} }
    }
    return calls::trace(p, h, s, mode, exit_pc, exit_steps);
}

fn compile_fragment(cache: jit::Cache&, owner: const Job&, fr: const Frame&, pc: i64) -> i64 {
    let c .= owner_ref(cache); let job .= job_const_view(owner);
    if c.fragments.len >= fragment_limit { return -1; }
    let h .= job.heap; let f .= h.code.functions[fr.function];
    let depth = job.operands.len - fr.operand_base;
    if f.eval || f.generator || f.asynchronous || f.kind >= constructor::BaseClass || f.locals == 0 ||
        fr.local_base + f.locals > job.locals.len || depth < 0 || calls::frame_start + f.locals + depth + 1 > calls::capture_base { return -1; }
    var p = calls::Plan {}; var s = calls::State {};
    if !record_fragment(p, s, job, fr, pc, calls::Trace.Inline) {
        // The failed instruction may already have popped values or entered
        // a callee. Rebuild from the original frame, stopping before
        // the root instruction that started it. Never reuse partial IR.
        let stop = s.frames[0].pc - 1;
        if stop <= pc { return -1; }
        p = calls::Plan {}; s = calls::State {};
        if !record_fragment(p, s, job, fr, pc, calls::Trace.Inline, stop) || s.frames[0].pc != stop { return -1; }
    }
    if p.required_strings > job.floor.strings || p.cost < min_fragment_steps || p.rows.len > calls::capture_base || s.stack.len + f.locals > calls::max_rows { return -1; }
    var e = calls::Emitter { arm: c.arm, locals: f.locals, depth: depth };
    for r, i in s.slots {
        if r != calls::frame_start + i { e.writes.push(calls::FrameWrite { row: r, index: i, operand: false }); }
    }
    for r, i in s.stack {
        // A newly pushed operand has no previous value, even if the
        // producing temporary happens to have the same row number.
        if i >= depth || r != calls::frame_start + f.locals + i { e.writes.push(calls::FrameWrite { row: r, index: i, operand: true }); }
    }
    if !calls::lower(e, p, min(c.page_size, 4096)) { return -1; }
    var entry = jit::Fragment { function: fr.function, pc: pc, next: s.frames[0].pc, steps: p.cost, work: p.work - p.variable_work,
        nested: p.calls, constants: h.constants.len, locals: f.locals, depth: depth, end: s.stack.len, dense: p.dense, types: p.types };
    entry.address = publish_fragment(c, e.bytes, bytes_of([entry]).len);
    if entry.address == 0 { return -1; }
    c.fragments.push(entry); c.fragment_compiled += 1;
    return c.fragments.len - 1;
}

fn run_fragment(cache: jit::Cache&, owner: Job&, fr: const Frame&, entry: const jit::Fragment&) -> bool {
    let c .= owner_ref(cache); let job .= owner_ref(owner);
    let h .= job.heap;
    let base = fr.operand_base; let saved = job.operands.len;
    // Supply an address even for an empty stack. Only the final commit
    // may store here, and it cannot address anything past the exit depth.
    let target = base + max(1, entry.end);
    if target > saved { job.operands.resize(target, js_undefined()); }
    let properties = if h.properties.len == 0 { bytes_of(h.nodes) } else { bytes_of(h.properties) };
    let hit = enter_fragment(entry.address, c.arguments[0], bytes_of(h.nodes)[0], bytes_of(h.values)[0], bytes_of(h.constants)[0],
        h.nodes.len, h.values.len, job.locals[fr.local_base].word, job.operands[base].word, properties[0], h.properties.len) != 0;
    let size = if hit { base + entry.end } else { saved };
    if job.operands.len != size { job.operands.resize(size); }
    return hit;
}

fn verify_fragment(cache: jit::Cache&, owner: Job&, fr: const Frame&, entry: const jit::Fragment&, work: i64) -> bool {
    let c .= owner_ref(cache); let job .= owner_ref(owner);
    var p = calls::Plan {}; var s = calls::State {};
    let valid = record_fragment(p, s, job, fr, entry.pc, calls::Trace.Inline, entry.next, entry.steps);
    let hit = run_fragment(c, job, fr, entry);
    if hit && (!valid || s.frames.len != 1 || s.frames[0].pc != entry.next || s.slots.len != entry.locals ||
        s.stack.len != entry.end || p.work != work || p.calls != entry.nested || p.cost != entry.steps) {
        abort("native fragment diverged from the bytecode path");
    }
    for i in entry.locals {
        let r = if hit { s.slots[i] } else { calls::frame_start + i };
        if job.locals[fr.local_base + i].word != p.rows[r].value.word { abort("native fragment changed a local"); }
    }
    let depth = if hit { entry.end } else { entry.depth };
    if job.operands.len != fr.operand_base + depth { abort("native fragment changed stack depth"); }
    for i in depth {
        let r = if hit { s.stack[i] } else { calls::frame_start + entry.locals + i };
        if job.operands[fr.operand_base + i].word != p.rows[r].value.word { abort("native fragment changed an operand"); }
    }
    return hit;
}

// Count visits before allocating code. A hash collision never establishes
// identity. Both the PC and function must match on each native entry.
inline fn fragment_ready(cache: jit::Cache&, pc: i64, room: i64) -> i64 {
    let c .= owner_ref(cache);
    if !c.fragments_enabled || room < min_fragment_steps { return -1; }
    let site = (pc ^ (pc >> 14)) & (fragment_sites - 1);
    if c.sites.len != 0 {
        let route = c.sites[site];
        if route == call_disabled { return -1; }
        if route < fragment_warmup { c.sites[site] = route + 1; return -1; }
    }
    return site;
}

fn invoke_fragment(cache: jit::Cache&, owner: Job&, top: i64, pc_in: i64, allowance: i64, ran_in: i64, used_in: i64, site: i64) -> i64, i64, i64, i64 {
    let c .= owner_ref(cache); let job .= owner_ref(owner);
    var used = used_in;
    if ran_in != 0 { job.steps += ran_in; job.heap.work += ran_in; used += ran_in; }
    var left = fuel(job, allowance, used);
    if left < min_fragment_steps || job.protected_nodes != 0 || job.root_receiver.is_object() { return pc_in, 0, used, left; }
    if c.sites.len == 0 {
        if jit::memory(c) + fragment_sites * 2 + c.page_size > c.call_spare { return pc_in, 0, used, left; }
        c.sites.resize(fragment_sites, 0); return pc_in, 0, used, left;
    }
    let fr .= job.frames[top]; let h .= job.heap;
    if !fr.callee.is_object() || fr.callee.id() >= h.nodes.len { return pc_in, 0, used, left; }
    let n .= node(h, fr.callee.id());
    if n.kind != node_kind::Closure || n.function != fr.function { return pc_in, 0, used, left; }
    var id = (c.sites[site] as i64) - fragment_warmup - 1;
    if id < 0 {
        id = compile_fragment(c, job, fr, pc_in);
        if id < 0 { c.sites[site] = call_disabled; c.fragment_rejected += 1; return pc_in, 0, used, left; }
        c.sites[site] = (fragment_warmup + 1 + id) as u16;
    }
    // Limit each site to two paths. The primary counts completed
    // visits and misses of both paths combined. A negative alternate
    // is untried (-1) or failed to compile (-2).
    let primary = id;
    loop {
        let entry .= c.fragments[id];
        if entry.pc != pc_in || entry.function != fr.function || entry.steps > left || h.constants.len < entry.constants ||
            h.constants.len == 0 || h.values.len == 0 || job.operands.len - fr.operand_base != entry.depth ||
            fr.local_base + entry.locals > job.locals.len || n.count < h.code.functions[fr.function].captures { return pc_in, 0, used, left; }
        if entry.nested > 0 && (job.frames.len + calls::max_frames >= h.limits.frames ||
            job.operands.len + job.locals.len + 2 * calls::max_rows + calls::max_args * calls::max_frames >= h.limits.stack) { return pc_in, 0, used, left; }
        var work = entry.work;
        if entry.types.count != 0 {
            let i = (entry.types.input as i64) - calls::frame_start;
            let v = if i < entry.locals { job.locals[fr.local_base + i] } else { job.operands[fr.operand_base + i - entry.locals] };
            let extra = calls::spelling_work(h, v);
            if extra < 0 { return pc_in, 0, used, left; }
            work += extra * entry.types.count;
        }
        if work > h.limits.work - h.work - entry.steps || entry.dense && !clean_indices(h) { return pc_in, 0, used, left; }
        c.arguments[calls::capture_base] = n.start;
        c.arguments[0] = fr.callee.word; c.arguments[1] = fr.receiver.word;
        let hit = if c.verify { verify_fragment(c, job, fr, entry, work) } else { run_fragment(c, job, fr, entry) };
        if !hit {
            c.fragment_misses += 1;
            // A failed guard leaves the entire frame available for another
            // path. Link by index because publishing can relocate code.
            if id == primary {
                if entry.alternate >= 0 {
                    id = entry.alternate;
                    continue;
                }
                if entry.alternate == -1 && entry.misses >= 63 && entry.misses * 4 >= entry.hits {
                    let other = compile_fragment(c, job, fr, pc_in);
                    c.fragments[primary].alternate = if other >= 0 { other } else { -2 };
                    if other >= 0 {
                        id = other;
                        continue;
                    }
                }
            }
            let site_entry .= c.fragments[primary];
            site_entry.misses += 1;
            if site_entry.misses >= 192 && site_entry.misses > site_entry.hits { c.sites[site] = call_disabled; }
            return pc_in, 0, used, left;
        }
        // Dispatch resumes with the fragment's steps still unsettled.
        h.work += work;
        c.fragment_nested += entry.nested;
        c.fragments[primary].hits += 1; c.fragment_hits += 1; c.fragment_steps += entry.steps;
        if left > h.limits.work - h.work { left = h.limits.work - h.work; }
        return entry.next, entry.steps, used, left;
    }
}

inline fn fast_dispatch_mode(cache: jit::Cache&) -> u8 {
    let c .= owner_ref(cache);
    return c.dispatch_mode;
}

fn run_fast_dispatch(cache: jit::Cache&, owner: Job&, loops: LoopCache&, memo_blocked: i64, st: FastState&) -> bool {
    let c .= owner_ref(cache);
    if c.dispatch_mode == 0 { return false; }
    let job .= owner_ref(owner);
    let ran_before = st.ran;
    let ok = run_fast_slices(
        c.dispatch_mode, job, loops, c.sites[..], c.route[..],
        c.fragments_enabled, c.calls_enabled,
        fragment_sites, min_fragment_steps, fragment_warmup,
        jit::route_count, hot_call, calls::max_args,
        c.call_builtin, memo_blocked, st,
    );
    if ok && c.report {
        c.fast_entries += 1;
        c.fast_steps += st.ran - ran_before;
    }
    return ok;
}
