import std;
import os;
import .vm;
import .number_text;
import .source_vm;
import .buffers;
import .numeric_loop;
import .numeric_calls;
import .jit_plan;
import .jit_calls;
import .jit_fragments;
import .jit_calls_emit;
import .jit_arm64;
import .jit_x64;
import .jit_method;
import .jit_method_rt;
import .aot_services;

namespace jit;

// C supplies the OS mapping and the indirect call. Only generated code
// reads VM data. A numeric loop takes a bank of doubles and
// a positive iteration limit, and returns the number of completed trips.
extern fn page_size() -> i64 = "bbp_jit_page_size";
extern fn is_arm() -> bool = "bbp_jit_arm64";
extern fn publish(bytes: const u8&, count: i64, capacity: i64) -> u64 = "bbp_jit_publish";
extern fn enter(address: u64, data: f64&, limit: i64) -> i64 = "bbp_jit_enter";
extern fn drop_page(address: u64, capacity: i64) = "bbp_jit_drop";
extern fn drop_stack(base: u64, size: i64) = "bbp_jit_stack_free";

struct Page { address: u64, start: i64, size: i64 }
// One call cache per interactive realm. The route is a hint. The
// function ID and arity must still match before entering a page.
struct CallPage {
    address: u64, function: i64, argc: i64, steps: i64, work: i64,
    nested:  i64, reads: i64, constants: i64, dense: bool, types: calls::TypeWork,
    hits:    i64 = 0, misses: i64 = 0,
}
let call_pages = 24;
let call_entries = 256;
let route_count = 8192;
// A fragment keeps only code and frame dimensions. Values and table
// addresses are supplied by the active frame on every entry.
struct Fragment {
    address: u64 = 0, function: i64, pc: i64, next: i64, steps: i64, work: i64,
    nested:  i64, constants: i64, locals: i64, depth: i64, end: i64, dense: bool, types: calls::TypeWork,
    hits:    i64 = 0, misses: i64 = 0, alternate: i64 = -1,
}
struct AotPropIC {
    value:   source::Value = source::js_hole(),
    shape:   u32           = 0,
    aux:     u32           = 0,
    aux2:    u32           = 0,
    reclaim: u32           = 0,
    mode:    u8            = 0,
    kind:    i8            = 0,
}
root struct Cache {
    realm:              i64                        = -1, string_floor: i64 = 0, unlimited: bool = false, cached: bool = false,
    fragments_enabled:  bool                       = false, sites: u16[>..] = [], fragments: Fragment[>..] = [],
    images:             u64[>..]                   = [], tail: u8[>..] = [], tail_first: i64 = 0,
    fragment_compiled:  i64                        = 0, fragment_steps: i64 = 0, fragment_hits: i64 = 0,
    fragment_misses:    i64                        = 0, fragment_rejected: i64 = 0, fragment_nested: i64 = 0,
    calls_enabled:      bool                       = false, call_spare: i64 = 0,
    route:              u16[>..]                   = [], functions: CallPage[>..] = [], call_pages: Page[..24] = [],
    call_keys:          u8[>..]                    = [], call_reused: i64 = 0, arguments: u64[128] = [0; 128],
    call_compiled:      i64                        = 0, call_steps: i64 = 0, call_hits: i64 = 0, call_misses: i64 = 0,
    call_inlined:       i64                        = 0, call_reads: i64 = 0, call_rejected: i64 = 0,
    word_inputs:        WordInput[..128]           = [], integer_plans: i64 = 0,
    page_size:          i64                        = 0, arm: bool = false, enabled: bool = false,
    bank:               f64[>..]                   = [], pages: Page[..8] = [],
    keys:               u8[>..]                    = [], buffer: u8[>..] = [],
    verify:             bool                       = false, report: bool = false, compiled: i64 = 0, reused: i64 = 0,
    iterations:         i64                        = 0, exits: i64 = 0, skipped: i64 = 0, reported: i64 = 0, retries: i64 = 0,
    aot_enabled:        bool                       = false, aot_report: bool = false,
    aot_depth:          i64                        = 0, aot_steps_left: i64 = 0, aot_steps_used: i64 = 0,
    aot_status:         i64                        = 0, aot_exc: source::Value = source::js_undefined(),
    aot_entries:        i64                        = 0, aot_direct_calls: i64 = 0, aot_slow_calls: i64 = 0,
    aot_deopts:         i64                        = 0, aot_throws: i64 = 0,
    aot_ic_realm:       i64                        = -1,
    aot_prop_ic:        AotPropIC[>..]             = [],
    aot_memo:           source::CallMemo           = source::CallMemo {},
    aot_args:           source::Value[>..<]        = [],
    aot_deopt_frames:   source::AotDeoptFrame[>..] = [],
    aot_deopt_vals:     source::Value[>..]         = [],
    aot_deopt_handlers: source::Handler[>..]       = [],
    aot_tail_frames:    source::Frame[>..]         = [],
    aot_tail_locals:    source::Value[>..]         = [],
    aot_tail_operands:  source::Value[>..]         = [],
    aot_tail_handlers:  source::Handler[>..]       = [],
    aot_tail_lb:        i64                        = 0, aot_tail_ob: i64 = 0, aot_tail_frame: i64 = 0,
    aot_deopt_reexec:   bool                       = false,
    // Whole-function ARM64 Baseline/Method JIT state (session-local, never in snapshots)
    method_enabled:        bool                      = false, method_report: bool = false, method_ready: bool = false,
    method_realm:          i64                       = -1, method_code_len: i64 = 0, method_str_reclaims: i64 = -1,
    method_chunks:         Page[>..]                 = [],
    method_fallback_pages: Page[>..]                 = [],
    method_stack:          u64                       = 0,
    method_fn_ptrs:        u64[>..]                  = [],
    method_osr_ptrs:       u64[>..]                  = [],
    method_hot:            u16[>..]                  = [],
    method_ics:            method_jit::MethodIC[>..] = [],
    method_ic_used:        i64                       = 0,
    method_sync_valid:     bool                      = false,
    method_sync_epoch:     u32                       = 0,
    method_sync_comp:      i64                       = 0,
    method_sync_nf:        i64                       = 0,
    method_sync_intr:      i64                       = 0,
    method_sync_consts:    i64                       = 0,
    method_sync_reclaims:  i64                       = 0,
    method_sync_pwatch:    i64                       = 0,
    method_sync_omit:      i64                       = 0,
    method_sync_minw:      i64                       = 0,
    method_sync_lex_sig:   u64                       = 0,
    method_sync_nodes_ok:  bool                      = false,
    method_sync_vals_ok:   bool                      = false,
    method_sync_zero_base: bool                      = true,
    method_ctx:            method_jit::MethodCtx     = method_jit::MethodCtx {},
    method_stubs:          method_jit::StubOffsets   = method_jit::StubOffsets {},
    method_stubs_addr:     u64                       = 0,
    method_compiled:       i64                       = 0, method_rejected: i64 = 0,
    method_entries:        i64                       = 0, method_yields: i64 = 0,
    method_deopts:         i64                       = 0, method_throws: i64 = 0,
    method_bytes:          i64                       = 0,
    method_yield_hist:     i64[56]                   = [0; 56],
    method_call_slow_hist: i64[10]                   = [0; 10],
}
fn open(c: Cache&) {
    var mode: u8[>..] = [];
    c.aot_enabled = true;
    if env("BBP_AOT", mode) {
        if mode == "off" { c.aot_enabled = false; }
        else if mode == "stats" { c.aot_report = true; }
    }
    c.page_size = page_size(); c.arm = is_arm();
    let jit_capable = c.page_size >= max_code_bytes;
    var jit_off = false;
    mode.clear();
    if env("BBP_JIT", mode) {
        if mode == "off" { jit_off = true; }
        else { c.verify = mode == "verify"; c.report = c.verify || mode == "stats"; }
    }
    c.enabled = !jit_off && jit_capable;
    // Opt-in via BBP_METHOD_JIT=on|stats: under matched PGO=on release builds, build-time
    // AOT (top300) beats Method JIT on Penpot/Malli/HoneySQL because of coroutine yields
    // on compiler intrinsics/builtins and per-worker JIT compilation/code-cache overhead.
    mode.clear();
    var m_explicit_on = false;
    if env("BBP_METHOD_JIT", mode) {
        if mode == "on" { m_explicit_on = true; }
        else if mode == "stats" { m_explicit_on = true; c.method_report = true; }
    }
    c.method_enabled = jit_capable && c.arm && m_explicit_on;
    mode.clear();
    var calls_explicit_on = false;
    var calls_explicit_off = false;
    if env("BBP_JIT_CALLS", mode) {
        if mode == "off" { calls_explicit_off = true; }
        else if mode == "on" { calls_explicit_on = true; }
    }
    c.calls_enabled = c.enabled && !calls_explicit_off && (!c.method_enabled || calls_explicit_on) && calls::layout_ok();
    mode.clear();
    var frag_explicit_on = false;
    var frag_explicit_off = false;
    if env("BBP_JIT_FRAGMENTS", mode) {
        if mode == "off" { frag_explicit_off = true; }
        else if mode == "on" { frag_explicit_on = true; }
    }
    c.fragments_enabled = c.calls_enabled && !frag_explicit_off && (!c.method_enabled || frag_explicit_on);
}
fn drop_method(c: Cache&) {
    for ch in c.method_chunks { drop_page(ch.address, ch.size); }
    c.method_chunks.clear();
    for pg in c.method_fallback_pages { drop_page(pg.address, pg.size); }
    c.method_fallback_pages.clear();
    if c.method_stack != 0 {
        drop_stack(c.method_stack, method_jit::method_stack_size);
        c.method_stack = 0;
    }
    c.method_fn_ptrs.clear();
    c.method_osr_ptrs.clear();
    c.method_hot.clear();
    c.method_ics.clear();
    c.method_ic_used = 0;
    c.method_sync_valid = false;
    c.method_stubs_addr = 0;
    c.method_realm = -1;
    c.method_code_len = 0;
    c.method_str_reclaims = -1;
    c.method_ready = false;
    c.method_ctx = method_jit::MethodCtx {};
}
fn discard(c: Cache&) {
    for page in c.pages { drop_page(page.address, c.page_size); }
    c.pages.clear(); c.keys.clear();
}
fn drop_calls(c: Cache&) {
    for page in c.call_pages { drop_page(page.address, c.page_size); }
    c.call_pages.clear(); c.call_keys.clear();
    c.functions.clear(); c.route.clear();
    for address in c.images { drop_page(address, c.page_size); }
    c.fragments.clear(); c.sites.clear(); c.images.clear(); c.tail.clear(); c.tail_first = 0;
}
fn trim_cache(c: Cache&) {
    drop_calls(c);
    if c.method_ctx.depth == 0 { drop_method(c); }
    discard(c); c.bank.clear(); c.buffer.clear();
    c.aot_prop_ic.clear(); c.aot_ic_realm = -1;
}
fn report(c: Cache&, last: bool = false) {
    if !c.report { return; }
    let events = c.compiled + c.reused + c.exits + c.skipped + c.iterations;
    if events == c.reported && (!last || events != 0) { return; }
    c.reported = events;
    write_stderr(str("BBP JIT compiled=", c.compiled, " reused=", c.reused, " iterations=", c.iterations,
        " exits=", c.exits, " skipped=", c.skipped, " retries=", c.retries, " integer=", c.integer_plans, "\n"));
}
fn close(c: Cache&) {
    if (c.report || c.aot_report) && (c.aot_entries > 0 || c.aot_direct_calls > 0) {
        write_stderr(str("BBP AOT entries=", c.aot_entries, " direct=", c.aot_direct_calls, " slow=", c.aot_slow_calls,
            " deopts=", c.aot_deopts, " throws=", c.aot_throws, "\n"));
    }
    if (c.report || c.method_report) && (c.method_compiled > 0 || c.method_entries > 0) {
        write_stderr(str("BBP method compiled=", c.method_compiled, " rejected=", c.method_rejected,
            " entries=", c.method_entries, " yields=", c.method_yields, " deopts=", c.method_deopts,
            " throws=", c.method_throws, " bytes=", c.method_bytes, " ics=", c.method_ic_used,
            " chunks=", c.method_chunks.len, "\n"));
        if c.method_report && c.method_yields > 0 {
            var yline: u8[>..] = [];
            format(yline, "BBP method yield_ops:");
            for yi in 56 {
                if c.method_yield_hist[yi] > 0 {
                    format(yline, " ", yi, "=", c.method_yield_hist[yi]);
                }
            }
            format(yline, "\n");
            write_stderr(yline[..]);
            var cs_sum: i64 = 0;
            for ci in 10 { cs_sum += c.method_call_slow_hist[ci]; }
            if cs_sum > 0 {
                write_stderr(str("BBP method call_slow: non_obj=", c.method_call_slow_hist[0],
                    " intr=", c.method_call_slow_hist[1], " builtin=", c.method_call_slow_hist[2],
                    " bound=", c.method_call_slow_hist[3], " blacklist=", c.method_call_slow_hist[4],
                    " warm=", c.method_call_slow_hist[5], " depth=", c.method_call_slow_hist[6],
                    " steps=", c.method_call_slow_hist[7], " stack=", c.method_call_slow_hist[8],
                    " other=", c.method_call_slow_hist[9], "\n"));
            }
        }
    }
    if c.report && (c.fragments_enabled || c.fragment_compiled > 0) {
        write_stderr(str("BBP fragments compiled=", c.fragment_compiled, " hits=", c.fragment_hits, " steps=", c.fragment_steps,
            " nested=", c.fragment_nested, " misses=", c.fragment_misses, " rejected=", c.fragment_rejected, " pages=", c.images.len, "\n"));
    }
    if c.report && c.calls_enabled {
        write_stderr(str("BBP JS compiled=", c.call_compiled, " shared=", c.call_reused, " calls=", c.call_hits, " steps=", c.call_steps,
            " nested=", c.call_inlined, " fields=", c.call_reads, " misses=", c.call_misses, " rejected=", c.call_rejected, "\n"));
    }
    report(c, true); discard(c); drop_calls(c); drop_method(c); c.aot_prop_ic.clear(); c.aot_ic_realm = -1; c.aot_memo.rows.clear();
}
fn memory(c: const Cache&) -> i64 {
    var method_code_mem: i64 = 0;
    for ch in c.method_chunks { method_code_mem += ch.size; }
    for pg in c.method_fallback_pages { method_code_mem += pg.size; }
    let method_stack_mem = if c.method_stack != 0 { method_jit::method_stack_size } else { 0 };
    return c.page_size * (c.pages.len + c.call_pages.len + c.images.len) + method_code_mem + method_stack_mem +
        bytes_of(c.sites).len + bytes_of(c.fragments).len + bytes_of(c.images).len + c.tail.len +
        bytes_of(c.functions).len + c.call_keys.len + bytes_of(c.route).len + c.keys.len + c.buffer.len + bytes_of(c.bank).len +
        bytes_of(c.aot_prop_ic).len + bytes_of(c.method_fn_ptrs).len + bytes_of(c.method_osr_ptrs).len + bytes_of(c.method_hot).len + bytes_of(c.method_ics).len;
}
// The trace disallows array writes. No JS, callback, or collection can
// intervene between slices of one activation. Copy each distinct run just
// once, including on a page cache hit. A hole or a variable-cost map lookup
// leaves the whole activation with the portable interpreter.
fn fill_bank(c: Cache&, h: const source::Heap&, t: const source::NumericTrace&, body: const Body&) -> bool {
    c.bank.resize(body.width, 0);
    c.bank[one_slot] = 1; c.bank[one_slot + 1] = -0.0;
    for table in body.tables {
        if table.op == source::LoopOp.Element {
            if table.start > h.values.len - table.count { return false; }
            for i in table.count {
                let value = source::slot(h, table.start + i);
                if !value.is_number() { return false; }
                c.bank[table.offset + i] = value.num();
            }
        } else if table.op == source::LoopOp.ViewRead {
            if table.start >= h.nodes.len { return false; }
            let view .= source::node(h, table.start);
            if !source::typed(view) || source::big_view(view.function) || source::view_count(view) != table.count { return false; }
            for i in table.count { c.bank[table.offset + i] = source::view_number(h, view, i); }
        } else {
            if table.start > t.data.len - table.count { return false; }
            for i in table.count {
                let cell = t.data[table.start + i];
                if cell.cost != 0 { return false; }
                c.bank[table.offset + i] = cell.value;
            }
        }
    }
    return true;
}
fn integer_tables(c: const Cache&) -> bool {
    for n in c.bank[table_base..] { if !fits_integer(n, entry_bound) { return false; } }
    return true;
}
// Compare entire code sequences. Slots are offsets in the current bank,
// never embedded JS values, program counters, shapes or heap addresses.
// Every new path has already been recorded against the current realm.
fn compile(c: Cache&, h: const source::Heap&, t: const source::NumericTrace&, spare: i64, floating: bool) -> i64 {
    var body = Body {};
    c.word_inputs.clear();
    c.buffer.clear();
    var words = !floating && word_plan(t, if c.arm { arm64::word_registers } else { x64::word_registers }, body, c.word_inputs, !c.arm);
    loop {
        if !words {
            body = Body {}; c.word_inputs.clear();
            if !plan(t, if c.arm { arm64::available } else { x64::available }, body) { return -1; }
        }
        let needed = memory(c) - bytes_of(c.bank).len + body.width * 8;
        if needed > spare { discard(c); }
        if body.width * 8 > spare { trim_cache(c); return -1; }
        if !fill_bank(c, h, t, body) { c.bank.resize(table_base); return -1; }
        if !words || integer_tables(c) { break; }
        words = false;
    }
    let ok = if c.arm { arm64::encode(body, c.buffer, words) } else { x64::encode(body, c.buffer, words) };
    if !ok || c.buffer.len == 0 || c.buffer.len > c.page_size { return -1; }
    if memory(c) > spare { discard(c); }
    if memory(c) > spare { trim_cache(c); return -1; }
    if words { c.integer_plans += 1; }
    for page, i in c.pages {
        if c.buffer.len == page.size && c.buffer[..] == c.keys[page.start..(page.start + page.size)] {
            c.reused += 1; return i;
        }
    }
    if c.pages.len == 8 || memory(c) + c.page_size + c.buffer.len > spare { discard(c); }
    if memory(c) + c.page_size + c.buffer.len > spare { trim_cache(c); return -1; }
    let address = publish(c.buffer[0], c.buffer.len, c.page_size);
    if address == 0 { c.enabled = false; return -1; }
    c.compiled += 1;
    c.pages.push(Page { address: address, start: c.keys.len, size: c.buffer.len });
    c.keys.append(c.buffer[..]);
    return c.pages.len - 1;
}
fn equal_value(actual: f64, expected: f64) -> bool {
    return (actual != actual && expected != expected) || number::bits(actual) == number::bits(expected);
}
fn invoke(c: Cache&, page: i64, job: source::Job&, t: source::NumericTrace&, limit: i64) -> i64, bool {
    let bank = c.bank[..];
    for n, i in t.regs { bank[i] = n; }
    let result = enter(c.pages[page].address, bank[0], limit);
    let retry = result < 0;
    let runs = if retry { -1 - result } else { result };
    assert(runs >= 0 && runs <= limit);
    // In verification mode the leaf has only touched our scratch bank.
    // Execute the same slice in Goose and compare every visible write,
    // including the sign of zero. Keep the interpreter's state.
    if c.verify {
        // A native range check can reject inputs accepted by the more
        // general numeric interpreter. Verify only the committed prefix
        // on that exit. Ordinary guards must still agree on the trip count.
        let bound = if retry { runs } else { limit };
        let n, cost = source::run_numeric_loop(t, job, bound * t.steps, bound * (t.steps + t.extra));
        assert(n == runs * t.steps && cost == runs * t.extra);
        if runs > 0 {
            for w, i in t.writes { assert(equal_value(bank[output_base + i], job.locals[w.slot].num())); }
            for f, i in t.members { assert(equal_value(bank[output_base + t.writes.len + i],
                source::slot_value(job.heap, f.owner, f.slot).num())); }
        }
        return runs, retry;
    }
    if runs == 0 { return 0, retry; }
    for dst, i in t.writes { job.locals[dst.slot] = source::number(bank[output_base + i]); }
    for field, i in t.members {
        let value = bank[output_base + t.writes.len + i];
        source::set_slot_value(job.heap, field.owner, field.slot, source::number(value));
        t.regs[field.initial] = value;
    }
    return runs, retry;
}
// A sustained path first completes thousands of bytecodes in the
// portable trace interpreter.
// Suspensions, collection, and a failed guard all invalidate that path.
fn advance(c: Cache&, loops: source::LoopCache&, job: source::Job&, spare: i64) -> bool {
    // These batches allocate nothing and cannot call out. Bound their
    // size independently of the allocating interpreter's collection
    // interval. This also bounds the distance walked by an index counter.
    let allowance = batch_steps;
    if !c.enabled || !loops.inline_ready || job.heap.reclaim || (loops.native_attempted && loops.native_page < 0) { return false; }
    if loops.realm != job.heap.identity || loops.reclaims != job.heap.reclaims { return false; }
    let t .= loops.scratch[0].trace;
    if t.calls && !source::allow_call_loop(job) { return false; }
    if t.committed < 4096 || t.steps <= 0 || allowance < t.steps { return false; }
    let fuel = source::fuel(job, allowance, 0);
    let limit = min(fuel / t.steps, (job.heap.limits.work - job.heap.work) / (t.steps + t.extra));
    if limit <= 0 || !source::claim(job) { return false; }
    defer { job.claimed = false; }
    if !source::load_loop(t, job) { return false; }
    // A large running total can outgrow an integer plan between
    // batches. Switch this activation to the floating-point leaf once,
    // with the same loop header and remaining instruction budget.
    let widen = loops.native_attempted && c.word_inputs.len > 0 && !integer_inputs(t, c.word_inputs);
    if !loops.native_attempted || widen {
        if widen { c.retries += 1; }
        loops.native_attempted = true;
        loops.native_page = compile(c, job.heap, t, spare, widen);
        if loops.native_page < 0 { c.skipped += 1; loops.native_enabled = c.enabled; return false; }
    }
    let runs, retry = invoke(c, loops.native_page, job, t, limit);
    c.iterations += runs;
    if retry {
        // The portable plan handles the remaining operands at the same
        // loop header. Don't respecialize it again on every short slice.
        assert(runs < limit);
        c.retries += 1;
        loops.native_page = -1;
        if runs == 0 { return false; }
        source::finish_inline(job, loops, runs * t.steps, runs * t.steps, runs * t.extra);
        return true;
    }
    if runs < limit { c.exits += 1; }
    source::finish_inline(job, loops, allowance, runs * t.steps, runs * t.extra);
    return true;
}

// A standalone script keeps the ordinary limits and write log. Numeric
// backedges can use the tier, but application-only call inlining stays off.
fn evaluate(c: Cache&, job: source::Job&) -> tiny::Outcome {
    if !c.enabled { return source::run(job, -1); }
    var loops = source::LoopCache { native_enabled: true };
    let allowance = 8192;
    loop {
        if loops.inline_ready && advance(c, loops, job, 0x7fffffffffffffff) { continue; }
        let result = source::run_application(job, allowance, loops, c);
        if result != tiny::Outcome.Yielded || job.effect_pending { return result; }
    }
}
