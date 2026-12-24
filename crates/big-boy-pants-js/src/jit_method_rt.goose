import std;
import .source_vm;
import .jit;
import .jit_method;
import .aot_runtime;
import .property_cache;
import .compiler_intrinsics;
import .export_schema;
import .realm;
import .vm;

namespace source;

extern fn method_alloc_chunk(size: i64) -> u64 = "bbp_jit_alloc_chunk";
extern fn method_write_chunk(chunk: u64, offset: i64, bytes: const u8&, size: i64) -> bool = "bbp_jit_write_chunk";
extern fn method_stack_alloc(size: i64, page_size: i64) -> u64 = "bbp_jit_stack_alloc";
extern fn method_stack_free(base: u64, size: i64) = "bbp_jit_stack_free";
extern fn method_ptr_u8(p: const u8&) -> u64 = "bbp_jit_ptr_u8";
extern fn method_ptr_u64(p: const u64&) -> u64 = "bbp_jit_ptr_u64";
extern fn method_read_u64(addr: u64, index: i64) -> u64 = "bbp_jit_read_u64";
extern fn method_bind_nodes(nodes: Node[>..]&, elem_size: i64, out_base: u64&, out_hdr: u64&, out_stk: u64&) -> bool = "bbp_jit_bind_rref";
extern fn method_bind_values(values: Value[>..]&, elem_size: i64, out_base: u64&, out_hdr: u64&, out_stk: u64&) -> bool = "bbp_jit_bind_rref";
extern fn method_start_trampoline(ctx: u64&) -> i64 = "bbp_jit_method_start";
extern fn method_resume_trampoline(ctx: u64&) -> i64 = "bbp_jit_method_resume";
extern fn method_yield_addr() -> u64 = "bbp_jit_method_yield_addr";

let method_ic_initial:      i64 = 256;   // 8 KiB upfront (grows lazily on demand)
let method_ic_capacity:     i64 = 65536; // 2 MiB max
let method_code_budget_max: i64 = 8388608; // 8 MiB max executable code

fn method_find_builtin(which: Builtin) -> u64 {
    for i in BUILTINS.len {
        if BUILTINS[i].which == which { return i as u64; }
    }
    return 0xffffffff;
}

// Publish ARM64 code bytes into the W^X code arena (MAP_JIT chunk or RW->RX fallback page).
fn method_publish(cache: jit::Cache&, bytes: const u8[:]) -> u64 {
    let c .= owner_ref(cache);
    if bytes.len == 0 || c.call_spare <= 0 { return 0; }
    let budget = min(c.call_spare, method_code_budget_max);
    // Try packing into current MAP_JIT chunk
    if c.method_chunks.len > 0 {
        let last = c.method_chunks.len - 1;
        let aligned = (c.method_chunks[last].start + 15) & ~15;
        if aligned + bytes.len <= c.method_chunks[last].size {
            if method_write_chunk(c.method_chunks[last].address, aligned, bytes[0], bytes.len) {
                let addr = c.method_chunks[last].address + (aligned as u64);
                c.method_chunks[last].start = aligned + bytes.len;
                c.method_bytes += bytes.len;
                return addr;
            }
        }
    }
    // Allocate a new MAP_JIT chunk
    let want = max(method_jit::method_chunk_size, ((bytes.len + c.page_size - 1) / c.page_size) * c.page_size);
    if jit::memory(c) + want <= budget {
        let chunk = method_alloc_chunk(want);
        if chunk != 0 {
            if method_write_chunk(chunk, 0, bytes[0], bytes.len) {
                c.method_chunks.push(jit::Page { address: chunk, start: bytes.len, size: want });
                c.method_bytes += bytes.len;
                return chunk;
            }
            jit::drop_page(chunk, want);
        }
    }
    // Non-MAP_JIT fallback: publish standalone RX page
    if bytes.len <= c.page_size && jit::memory(c) + c.page_size <= budget {
        let addr = jit::publish(bytes[0], bytes.len, c.page_size);
        if addr != 0 {
            c.method_fallback_pages.push(jit::Page { address: addr, start: 0, size: c.page_size });
            c.method_bytes += bytes.len;
            return addr;
        }
    }
    return 0;
}

// Lazily initialize the JIT stack, shared ARM64 stubs, and IC table.
fn method_ensure_init(cache: jit::Cache&, h: Heap&) -> bool {
    let c .= owner_ref(cache);
    if !c.method_enabled || !c.arm || c.page_size <= 0 { return false; }
    // Reset tables if Code shrunk/replaced (new realm with different Code)
    if c.method_ready && (h.code.functions.len < c.method_code_len || c.method_realm != h.identity) {
        if c.method_ctx.depth == 0 {
            if h.code.functions.len < c.method_code_len {
                jit::drop_method(c);
            } else {
                // Same Code, new realm: clear ICs & typeof string cache
                for i in c.method_ic_used { c.method_ics[i] = method_jit::MethodIC {}; }
                c.method_realm = h.identity;
                c.method_str_reclaims = -1;
                c.method_sync_valid = false;
            }
        }
    }
    if !c.method_ready {
        let min_need = method_jit::method_stack_size + method_jit::method_chunk_size + method_ic_initial * 32;
        if c.call_spare <= 0 || jit::memory(c) + min_need > c.call_spare { return false; }
        if !method_jit::layout_ok() { c.method_enabled = false; return false; }
        let stk = method_stack_alloc(method_jit::method_stack_size, c.page_size);
        if stk == 0 { c.method_enabled = false; return false; }
        c.method_stack = stk;
        c.buffer.clear();
        let stubs = method_jit::emit_stubs(c.buffer);
        let addr = method_publish(c, c.buffer[..]);
        c.buffer.clear();
        if addr == 0 {
            method_stack_free(stk, method_jit::method_stack_size);
            c.method_stack = 0;
            c.method_enabled = false;
            return false;
        }
        c.method_stubs = stubs;
        c.method_stubs_addr = addr;
        c.method_ics.resize(method_ic_initial, method_jit::MethodIC {});
        c.method_ic_used = 0;
        c.method_realm = h.identity;
        c.method_str_reclaims = -1;
        c.method_ready = true;
        // Bind immutable stub pointers into MethodCtx
        c.method_ctx.yield_fn = method_yield_addr();
        c.method_ctx.stub_get_named = addr + (stubs.get_named as u64);
        c.method_ctx.stub_set_named = addr + (stubs.set_named as u64);
        c.method_ctx.stub_get_global = addr + (stubs.get_global as u64);
        c.method_ctx.stub_get_elem = addr + (stubs.get_elem as u64);
        c.method_ctx.stub_set_elem = addr + (stubs.set_elem as u64);
        c.method_ctx.stub_call = addr + (stubs.call as u64);
        c.method_ctx.stub_call_method = addr + (stubs.call_method as u64);
        c.method_ctx.stub_alloc_node = addr + (stubs.alloc_node as u64);
        c.method_ctx.stub_alloc_clos = addr + (stubs.alloc_clos as u64);
        c.method_ctx.stub_strict_eq = addr + (stubs.strict_eq as u64);
        c.method_ctx.stub_truthy = addr + (stubs.truthy as u64);
        c.method_ctx.stub_typeof = addr + (stubs.typeof_op as u64);
        c.method_ctx.stub_binary_slow = addr + (stubs.binary_slow as u64);
        c.method_ctx.stub_append = addr + (stubs.append as u64);
        c.method_ctx.stub_array_iter_step = addr + (stubs.array_iter_step as u64);
        c.method_ctx.bid_array_is_array = method_find_builtin(Builtin.ArrayIsArray);
        c.method_ctx.bid_array_push = method_find_builtin(Builtin.ArrayPrototypePush);
        c.method_ctx.bid_array_pop = method_find_builtin(Builtin.ArrayPrototypePop);
        c.method_ctx.bid_str_char_code_at = method_find_builtin(Builtin.StringPrototypeCharCodeAt);
        c.method_ctx.bid_array_iter_next = method_find_builtin(Builtin.ArrayIteratorPrototypeNext);
        c.method_ctx.stack_limit = stk + (c.page_size as u64) + 8192;
        c.method_ctx.max_depth = method_jit::method_max_depth;
    }
    let nf = h.code.functions.len;
    if c.method_fn_ptrs.len < nf {
        c.method_fn_ptrs.resize(nf, 0);
        c.method_osr_ptrs.resize(nf, 0);
        c.method_hot.resize(nf, 0);
        c.method_code_len = nf;
    }
    return true;
}

// Refresh typeof string constants once per realm / GC generation.
fn method_ensure_typeof_strings(cache: jit::Cache&, h: Heap&) {
    let c .= owner_ref(cache);
    if c.method_str_reclaims == h.reclaims && c.method_realm == h.identity { return; }
    let s_und = type_name(h, js_undefined());
    let s_obj = type_name(h, js_null());
    let s_bol = type_name(h, boolean(true));
    let s_num = type_name(h, number(0));
    let s_str = type_name(h, s_und);
    let s_sym = type_name(h, symbol_value(well_known::Iterator));
    let s_big = key_named(h, "bigint");
    let s_fun = key_named(h, "function");
    if h.fault != Fault.None { return; }
    c.method_ctx.str_undefined = s_und.word;
    c.method_ctx.str_object = s_obj.word;
    c.method_ctx.str_boolean = s_bol.word;
    c.method_ctx.str_number = s_num.word;
    c.method_ctx.str_string = s_str.word;
    c.method_ctx.str_symbol = s_sym.word;
    c.method_ctx.str_bigint = s_big.word;
    c.method_ctx.str_function = s_fun.word;
    c.method_str_reclaims = h.reclaims;
}

// Sync mutable VM/Heap pointers and bounds into MethodCtx before entering/resuming ARM64 code.
fn method_sync_ctx(cache: jit::Cache&, owner: Job&) {
    let c .= owner_ref(cache);
    let job .= owner_ref(owner);
    let h .= job.heap;
    let ctx .= c.method_ctx;

    var nb: u64 = 0; var nh: u64 = 0; var ns: u64 = 0;
    let nodes_ok = method_bind_nodes(h.nodes, layout::Size, nb, nh, ns);
    ctx.nodes_base = nb; ctx.nodes_hdr = nh; ctx.nodes_stk = ns;
    let n_lim = h.image.nodes + h.limits.nodes - h.slack.nodes;
    ctx.nodes_bump_limit = if nodes_ok && h.fault == Fault.None && !h.reclaim && n_lim > 0 { n_lim } else { 0 };

    var vb: u64 = 0; var vh: u64 = 0; var vs: u64 = 0;
    let vals_ok = method_bind_values(h.values, 8, vb, vh, vs);
    ctx.values_base = vb; ctx.values_hdr = vh; ctx.values_stk = vs;
    let v_lim = h.image.values + h.limits.values - h.slack.values - (h.omitted - h.image.omitted);
    ctx.values_bump_limit = if vals_ok && h.fault == Fault.None && !h.reclaim && v_lim > 0 { v_lim } else { 0 };

    ctx.constants_base = if h.constants.len > 0 { method_ptr_u8(bytes_of(h.constants)[0]) } else { 0 };
    ctx.constants_len = h.constants.len;
    ctx.ic_base = if c.method_ics.len > 0 { method_ptr_u8(bytes_of(c.method_ics)[0]) } else { 0 };

    let nf = h.code.functions.len;
    if c.method_fn_ptrs.len < nf {
        c.method_fn_ptrs.resize(nf, 0);
        c.method_osr_ptrs.resize(nf, 0);
        c.method_hot.resize(nf, 0);
        c.method_code_len = nf;
    }
    ctx.fn_table_base = if c.method_fn_ptrs.len > 0 { method_ptr_u64(c.method_fn_ptrs[0]) } else { 0 };
    ctx.fn_table_len = c.method_fn_ptrs.len;
    ctx.hot_base = if c.method_hot.len > 0 { method_ptr_u8(bytes_of(c.method_hot)[0]) } else { 0 };

    ctx.intrinsics_base = if h.intrinsics.len > 0 { method_ptr_u8(bytes_of(h.intrinsics)[0]) } else { 0 };
    ctx.intrinsics_len = h.intrinsics.len;

    ctx.reclaims = h.reclaims as u32;
    ctx.proto_epoch = h.resolution.proto_epoch;
    ctx.call_method = h.call_method.word;
    ctx.global_id = if h.global.is_object() { h.global.id() } else { -1 };
    ctx.lexicals_sig = if !job.lexicals.is_object() { 0 }
        else { ((job.lexicals.id() as u64) << 32) | node(h, job.lexicals.id()).key_count() };
    ctx.properties_base = if h.properties.len > 0 { method_ptr_u8(bytes_of(h.properties)[0]) } else { 0 };
    ctx.strings_base = if h.strings.len > 0 { method_ptr_u8(bytes_of(h.strings)[0]) } else { 0 };
    ctx.strings_len = h.strings.len;
    ctx.narrow_base = if h.latin1.len > 0 { method_ptr_u8(h.latin1[0]) } else { 0 };
    ctx.clean_indices = if clean_indices(h) { 1 } else { 0 };

    let base_w = max(max(job.protected_nodes, job.owned_nodes), h.resolution.completed_end);
    ctx.min_writable = if job.foreign.len == 0 { base_w } else { 0x7fffffffffffffff };
    ctx.proto_watch_base = if h.proto_watch.len > 0 { method_ptr_u64(h.proto_watch[0]) } else { 0 };
    ctx.proto_watch_bits = h.proto_watch.len * 64;

    c.method_sync_valid = true;
    c.method_sync_epoch = h.resolution.proto_epoch;
    c.method_sync_comp = h.resolution.completed_end;
    c.method_sync_nf = nf;
    c.method_sync_intr = h.intrinsics.len;
    c.method_sync_consts = h.constants.len;
    c.method_sync_reclaims = h.reclaims;
    c.method_sync_pwatch = h.proto_watch.len;
    c.method_sync_omit = h.omitted;
    c.method_sync_minw = ctx.min_writable;
    c.method_sync_lex_sig = ctx.lexicals_sig;
    c.method_sync_nodes_ok = ctx.nodes_bump_limit > 0;
    c.method_sync_vals_ok = ctx.values_bump_limit > 0;
    c.method_sync_zero_base = ctx.properties_base == 0 || ctx.narrow_base == 0 ||
        ctx.strings_base == 0 || ctx.proto_watch_base == 0;
}

// Fast incremental sync used on BOTH method_run_loop entry and yield resume.
// Avoids out-of-line clean_indices(h) calls unless Array.prototype/Object.prototype changed.
inline fn method_sync_fast(c: jit::Cache&, job: Job&, force_full: bool) {
    let h .= job.heap;
    c.method_ctx.strings_len = h.strings.len;
    let cur_lex_sig: u64 = if !job.lexicals.is_object() { 0 }
        else { ((job.lexicals.id() as u64) << 32) | node(h, job.lexicals.id()).key_count() };
    let base_w = max(max(job.protected_nodes, job.owned_nodes), h.resolution.completed_end);
    let cur_minw = if job.foreign.len == 0 { base_w } else { 0x7fffffffffffffff };
    let need_full = force_full || !c.method_sync_valid ||
        h.resolution.proto_epoch != c.method_sync_epoch ||
        ((h.resolution.completed_end ^ c.method_sync_comp) |
            (h.code.functions.len ^ c.method_sync_nf) | (h.intrinsics.len ^ c.method_sync_intr) |
            (h.constants.len ^ c.method_sync_consts) | (h.reclaims ^ c.method_sync_reclaims) |
            (h.proto_watch.len ^ c.method_sync_pwatch) | (cur_minw ^ c.method_sync_minw)) != 0 ||
        cur_lex_sig != c.method_sync_lex_sig ||
        (c.method_sync_zero_base && ((c.method_ctx.properties_base == 0 && h.properties.len > 0) ||
            (c.method_ctx.narrow_base == 0 && h.latin1.len > 0) ||
            (c.method_ctx.strings_base == 0 && h.strings.len > 0) ||
            (c.method_ctx.proto_watch_base == 0 && h.proto_watch.len > 0)));
    if need_full {
        method_sync_ctx(c, job);
    } else {
        if c.method_ctx.clean_indices == 0 {
            c.method_ctx.clean_indices = if clean_indices(h) { 1 } else { 0 };
        } else if h.global.is_object() {
            let ap .= node(h, array_prototype_row());
            let op .= node(h, object_prototype_row());
            if ap.length != 0 || op.shape_id() != h.clean_object_shape || op.run_count() != 0 || op.initialized() {
                c.method_ctx.clean_indices = if clean_indices(h) { 1 } else { 0 };
            }
        }
        if h.omitted != c.method_sync_omit || h.reclaim || h.fault != Fault.None {
            c.method_sync_omit = h.omitted;
            let n_lim = h.image.nodes + h.limits.nodes - h.slack.nodes;
            c.method_ctx.nodes_bump_limit = if c.method_sync_nodes_ok && h.fault == Fault.None && !h.reclaim && n_lim > 0 { n_lim } else { 0 };
            let v_lim = h.image.values + h.limits.values - h.slack.values - (h.omitted - h.image.omitted);
            c.method_ctx.values_bump_limit = if c.method_sync_vals_ok && h.fault == Fault.None && !h.reclaim && v_lim > 0 { v_lim } else { 0 };
        }
    }
}

// Compile function `fid` on demand (thawing cold bytecode if needed).
fn method_compile_fn(cache: jit::Cache&, owner: Job&, fid: i64) -> u64 {
    let c .= owner_ref(cache);
    let job .= owner_ref(owner);
    let h .= job.heap;
    if fid < 0 || fid >= h.code.functions.len { return 1; }
    if c.method_fn_ptrs.len <= fid {
        c.method_fn_ptrs.resize(h.code.functions.len, 0);
        c.method_osr_ptrs.resize(h.code.functions.len, 0);
        c.method_hot.resize(h.code.functions.len, 0);
        c.method_code_len = h.code.functions.len;
        c.method_sync_valid = false;
    }
    let existing = c.method_fn_ptrs[fid];
    if existing != 0 { return existing; }
    // Thaw cold function from embedded service image on demand
    if fid < h.code.cold.len && h.code.cold[fid] != 0 {
        let wc = job.writable_code;
        if !wc || !thaw(wc, fid) {
            c.method_fn_ptrs[fid] = 1;
            c.method_rejected += 1;
            return 1;
        }
    }
    c.buffer.clear();
    let spare_bytes = max(0, c.call_spare - jit::memory(c));
    let ic_cap = min(method_ic_capacity, c.method_ics.len + spare_bytes / 32);
    let ok, next_ic, osr_off = method_jit::compile_function(h.code, fid, c.buffer, c.method_ic_used, ic_cap);
    if !ok || c.buffer.len == 0 {
        c.buffer.clear();
        c.method_fn_ptrs[fid] = 1;
        c.method_rejected += 1;
        return 1;
    }
    if next_ic > c.method_ics.len {
        let grow = min(ic_cap, max(next_ic, c.method_ics.len * 2));
        let target_len = if jit::memory(c) + (grow - c.method_ics.len) * 32 <= c.call_spare { grow } else { next_ic };
        if jit::memory(c) + (target_len - c.method_ics.len) * 32 > c.call_spare {
            c.buffer.clear();
            c.method_fn_ptrs[fid] = 1;
            c.method_rejected += 1;
            return 1;
        }
        c.method_ics.resize(target_len, method_jit::MethodIC {});
        c.method_ctx.ic_base = method_ptr_u8(bytes_of(c.method_ics)[0]);
    }
    let addr = method_publish(c, c.buffer[..]);
    c.buffer.clear();
    if addr == 0 {
        c.method_fn_ptrs[fid] = 1;
        c.method_rejected += 1;
        return 1;
    }
    c.method_ic_used = next_ic;
    c.method_fn_ptrs[fid] = addr;
    c.method_osr_ptrs[fid] = if osr_off > 0 { addr + (osr_off as u64) } else { 0 };
    c.method_compiled += 1;
    return addr;
}

fn method_str_eq(h: const Heap&, v: Value, text: const u8[:]) -> bool {
    if !v.is_string() { return false; }
    let s = header(h, v.sid());
    if s.len != text.len { return false; }
    for j in text.len {
        if unit(h, v, j) != text[j] { return false; }
    }
    return true;
}

// Store a 2-way MRU GetNamed IC entry (shifts previous distinct valid way-0 entry into way-1).
inline fn method_store_get_ic(c: jit::Cache&, ic_id: i64, gen: u32, entry: method_jit::MethodIC) {
    let prev = c.method_ics[ic_id];
    if ic_id + 1 < c.method_ics.len && prev.reclaim == gen && prev.mode != ic_mode::Empty &&
        !(prev.mode == entry.mode && prev.shape == entry.shape && prev.kind == entry.kind && prev.aux == entry.aux && prev.val == entry.val) {
        c.method_ics[ic_id + 1] = prev;
    }
    c.method_ics[ic_id] = entry;
}

// Populate MethodIC[ic_id..ic_id+1] from a successful GetNamed field_cache hit.
fn method_populate_get_ic(cache: jit::Cache&, h: const Heap&, ic_id: i64, site_pc: i64, receiver: Value, name: Value) {
    let c .= owner_ref(cache);
    if ic_id < 0 || ic_id >= c.method_ics.len || h.field_cache.len == 0 || !name.is_string() { return; }
    let gen = h.reclaims as u32;
    if !receiver.is_object() {
        if receiver.is_string() {
            let fc .= h.field_cache[field_index(site_pc, 0x53545200)];
            if fc.site != (site_pc as u32) { return; }
            if fc.mode == field_mode::StringLength {
                method_store_get_ic(c, ic_id, gen, method_jit::MethodIC { reclaim: gen, mode: ic_mode::StringLength });
            } else if fc.mode == field_mode::StringProtoValue {
                method_store_get_ic(c, ic_id, gen, method_jit::MethodIC {
                    val: fc.value.word, aux2: fc.aux2, reclaim: gen, mode: ic_mode::StringProtoValue,
                });
            }
            return;
        }
        if receiver.is_number() || receiver.is_bool() {
            let tag: u32 = if receiver.is_number() { 1 } else { 2 };
            let fc .= h.field_cache[field_index(site_pc, 0x50524900 | tag)];
            if fc.site == (site_pc as u32) && fc.mode == field_mode::PrimProtoValue && fc.shape == tag {
                method_store_get_ic(c, ic_id, gen, method_jit::MethodIC {
                    val:  fc.value.word, aux2: fc.aux2, reclaim: gen,
                    mode: if receiver.is_number() { ic_mode::NumberProtoValue } else { ic_mode::BoolProtoValue },
                });
            }
        }
        return;
    }
    let o = receiver.id();
    let rec .= node(h, o);
    if rec.kind == node_kind::Proxy { return; }
    let is_lazy_prop = rec.kind == node_kind::Closure &&
        (method_str_eq(h, name, "length") || method_str_eq(h, name, "name") || method_str_eq(h, name, "prototype"));
    if is_lazy_prop && lazy_function(h, o) { return; }
    let fc .= h.field_cache[field_index(site_pc, field_family(rec, name, false))];
    if fc.site != (site_pc as u32) || fc.kind != rec.kind { return; }
    if fc.mode == field_mode::ArrayLength {
        method_store_get_ic(c, ic_id, gen, method_jit::MethodIC {
            reclaim: gen, mode: ic_mode::ArrayLength, kind: node_kind::Array,
        });
        return;
    }
    if rec.indexed() { return; }
    if rec.initialized() {
        if fc.mode == field_mode::OwnDict && fc.aux < rec.key_count() {
            let entry = dict_at(h, o, fc.aux);
            if entry.key.is_string() && !entry.value.is_accessor() {
                method_store_get_ic(c, ic_id, gen, method_jit::MethodIC {
                    val: entry.key.word, aux: fc.aux, reclaim: gen, mode: ic_mode::OwnDict, kind: fc.kind,
                });
            }
        }
        return;
    }
    if fc.mode == field_mode::OwnShape {
        let local = inline_slots(rec);
        let slot: i64 = fc.aux;
        var mode: u8  = ic_mode::OwnOverflow;
        var aux:  u32 = 0;
        if slot >= 0 && slot < local {
            if slot == 0 && rec.kind != node_kind::RegExp { mode = ic_mode::OwnInline0; }
            else if slot == 1 || (slot == 0 && rec.kind == node_kind::RegExp) { mode = ic_mode::OwnInline1; }
            else if slot == 2 { mode = ic_mode::OwnInline2; }
            else { mode = ic_mode::OwnInline3; }
        } else {
            aux = (slot - local) as u32;
        }
        method_store_get_ic(c, ic_id, gen, method_jit::MethodIC {
            shape: fc.shape, aux: aux, reclaim: gen, mode: mode, kind: fc.kind,
        });
        return;
    }
    if fc.mode == field_mode::ProtoValue && !is_lazy_prop {
        let pbits = rec.flags & parent_bits::Mask;
        if pbits == parent_bits::Extended { return; }
        let prow = if pbits == parent_bits::Object { rec.link } else { 0 };
        method_store_get_ic(c, ic_id, gen, method_jit::MethodIC {
            val:     fc.value.word, shape: fc.shape, aux: prow, aux2: fc.aux2,
            reclaim: gen, mode: ic_mode::ProtoValue, kind: fc.kind, parent: pbits,
        });
    }
}

// Populate MethodIC[ic_id] from a successful SetNamed WriteOwn field_cache hit.
fn method_populate_set_ic(cache: jit::Cache&, h: const Heap&, ic_id: i64, site_pc: i64, obj: Value) {
    let c .= owner_ref(cache);
    if ic_id < 0 || ic_id >= c.method_ics.len || !obj.is_object() || h.field_cache.len == 0 { return; }
    let o = obj.id();
    let rec .= node(h, o);
    if rec.kind != node_kind::Object || rec.initialized() || rec.indexed() { return; }
    let fc .= h.field_cache[field_index(site_pc, rec.shape_id())];
    if fc.site != (site_pc as u32) || fc.mode != field_mode::WriteOwn || fc.shape != rec.shape_id() { return; }
    let local = inline_slots(rec);
    let slot: i64 = fc.aux;
    var mode: u8  = ic_mode::WriteOverflow;
    var aux:  u32 = 0;
    if slot >= 0 && slot < local {
        if slot == 0 { mode = ic_mode::WriteInline0; }
        else if slot == 1 { mode = ic_mode::WriteInline1; }
        else if slot == 2 { mode = ic_mode::WriteInline2; }
        else { mode = ic_mode::WriteInline3; }
    } else {
        aux = (slot - local) as u32;
    }
    c.method_ics[ic_id] = method_jit::MethodIC {
        shape: fc.shape, aux: aux, reclaim: h.reclaims as u32, mode: mode, kind: node_kind::Object,
    };
}

// Populate MethodIC[ic_id] for GetGlobal (LexicalCell, OwnShape, or OwnDict hit).
fn method_populate_global_ic(cache: jit::Cache&, owner: Job&, ic_id: i64, site_pc: i64, name: Value) {
    let c .= owner_ref(cache);
    let job .= owner_ref(owner);
    let h .= job.heap;
    if ic_id < 0 || ic_id >= c.method_ics.len || !name.is_string() { return; }
    var lex_id:  u32 = 0;
    var lex_cnt: u32 = 0;
    if job.lexicals.is_object() {
        lex_id = job.lexicals.id();
        lex_cnt = node(h, lex_id).key_count();
        let canonical = intern(h, name);
        if h.fault != Fault.None { return; }
        let lex = lexical_entry(job, canonical);
        if h.fault != Fault.None { return; }
        if lex.found {
            if global_cell(h, lex.value) {
                c.method_ics[ic_id] = method_jit::MethodIC {
                    val:  lex.value.word, aux2: lex_cnt, reclaim: h.reclaims as u32,
                    mode: ic_mode::LexicalCell, pad1: lex_id,
                };
            }
            return;
        }
    }
    if h.field_cache.len == 0 || !h.global.is_object() { return; }
    let go = h.global.id();
    let g .= node(h, go);
    if g.kind != node_kind::Object || g.indexed() { return; }
    let fc .= h.field_cache[field_index(site_pc, g.shape_id())];
    if fc.site != (site_pc as u32) || fc.absent { return; }
    if g.initialized() {
        if fc.mode == field_mode::OwnDict && fc.aux < g.key_count() {
            let entry = dict_at(h, go, fc.aux);
            if entry.key.is_string() && !entry.value.is_accessor() {
                c.method_ics[ic_id] = method_jit::MethodIC {
                    val:     entry.key.word, aux: fc.aux, aux2: lex_cnt,
                    reclaim: h.reclaims as u32, mode: ic_mode::OwnDict, kind: node_kind::Object, pad1: lex_id,
                };
            }
        }
        return;
    }
    if fc.mode != field_mode::OwnShape { return; }
    let local = inline_slots(g);
    let slot: i64 = fc.aux;
    var mode: u8  = ic_mode::OwnOverflow;
    var aux:  u32 = 0;
    if slot >= 0 && slot < local {
        if slot == 0 { mode = ic_mode::OwnInline0; }
        else if slot == 1 { mode = ic_mode::OwnInline1; }
        else if slot == 2 { mode = ic_mode::OwnInline2; }
        else { mode = ic_mode::OwnInline3; }
    } else {
        aux = (slot - local) as u32;
    }
    c.method_ics[ic_id] = method_jit::MethodIC {
        shape: fc.shape, aux: aux, aux2: lex_cnt, reclaim: h.reclaims as u32, mode: mode, kind: node_kind::Object, pad1: lex_id,
    };
}

// Walk the linked x29 frame chain on the JIT stack from innermost to outermost,
// pushing AotDeoptFrame entries onto c.aot_deopt_frames (which aot_finish_deopt
// materializes in reverse: outermost first!).
fn method_deopt_walk(owner: Job&, cache: jit::Cache&, start_fp: u64) {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let h .= job.heap;
    var fp = start_fp;
    while fp != 0 {
        let prev_fp = method_read_u64(fp, fp_off::PrevFp / 8);
        let meta = method_read_u64(fp, fp_off::Meta / 8);
        let fid = (meta & 0xffffffff) as i64;
        let argc = (meta >> 32) as i64;
        let callee = Value { word: method_read_u64(fp, fp_off::Callee / 8) };
        let receiver = Value { word: method_read_u64(fp, fp_off::Receiver / 8) };
        let extra_ptr = method_read_u64(fp, fp_off::ExtraArgs / 8);
        let safepoint = method_read_u64(fp, fp_off::Safepoint / 8);
        let rel_pc = (safepoint & 0xffffffff) as i64;
        let op_depth = ((safepoint >> 32) & 0xffff) as i64;
        let h_ptr = method_read_u64(fp, fp_off::HandlersPtr / 8);
        let h_cnt = method_read_u64(fp, fp_off::HandlerCount / 8) as i64;

        let f .= h.code.functions[fid];
        let locals_len: i64 = f.locals;
        let locals_ptr = fp + (fp_off::HeaderSize as u64);
        let ops_ptr = locals_ptr + ((locals_len * 8) as u64);

        let ls = c.aot_deopt_vals.len;
        for j in locals_len { c.aot_deopt_vals.push(Value { word: method_read_u64(locals_ptr, j) }); }
        let as_idx = c.aot_deopt_vals.len;
        for j in argc {
            let w = if j < 4 { method_read_u64(fp, (fp_off::RawA0 / 8) + j) }
                else { method_read_u64(extra_ptr, j - 4) };
            c.aot_deopt_vals.push(Value { word: w });
        }
        let os = c.aot_deopt_vals.len;
        for j in op_depth { c.aot_deopt_vals.push(Value { word: method_read_u64(ops_ptr, j) }); }
        let hs = c.aot_deopt_handlers.len;
        if h_ptr != 0 && h_cnt > 0 {
            for j in h_cnt {
                let base = j * 4;
                let k = method_read_u64(h_ptr, base) as i64;
                let rpc = method_read_u64(h_ptr, base + 1) as i64;
                let od = method_read_u64(h_ptr, base + 2) as i64;
                let hv = Value { word: method_read_u64(h_ptr, base + 3) };
                let kind = if k == hkind::Catch { HandlerKind.Catch }
                    else if k == hkind::Finally { HandlerKind.Finally }
                    else if k == hkind::Jump { HandlerKind.Jump }
                    else if k == hkind::Return { HandlerKind.Return }
                    else if k == hkind::Normal { HandlerKind.Normal }
                    else { HandlerKind.Throw };
                c.aot_deopt_handlers.push(Handler { frame: 0, pc: rpc, operands: od, locals: 0, kind: kind, value: hv });
            }
        }
        c.aot_deopt_frames.push(AotDeoptFrame {
            fid:          fid, rel_pc: rel_pc, callee: callee, receiver: receiver, argc: argc,
            locals_start: ls, locals_len: locals_len, args_start: as_idx, args_len: argc,
            ops_start:    os, ops_len: op_depth, handlers_start: hs, handlers_len: h_cnt,
        });
        fp = prev_fp;
    }
}

// Helper: execute one Form op from JIT stack operands
recursive fn method_run_form_op(owner: Job&, loops: LoopCache&, cache: jit::Cache&, op_id: i64, pop: i64, ops_ptr: u64) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    for j in pop { job.operands.push(Value { word: method_read_u64(ops_ptr, j) }); }
    if op_id == form_op::Count || op_id == form_op::CljCount || op_id == form_op::CljConcat || op_id == form_op::CljConcatAll {
        loop {
            let demanded = demand_maps(job, job.operands[orig_ob..], op_id == form_op::CljConcatAll);
            if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
            if !demanded { break; }
            if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h) { return js_undefined(); }
        }
    }
    if op_id == form_op::CljReadRoot && job.helpers_enabled {
        let args = job.operands[orig_ob..];
        if valid(h, args[0]) && args[0].is_object() && node(h, args[0].id()).kind == node_kind::Object && args[1].tag() <= value_tag::Null && args[2].is_string() {
            let value, found = own_property(h, args[0], args[2]);
            if !found && h.fault == Fault.None && !(args[0] == job.root_receiver || writable(job, args[0].id())) { image_write(job, args[2]); }
            if !found && h.fault == Fault.None {
                let dummy = if job.frames.len > 0 { job.frames[job.frames.len - 1] } else { Frame { function: -1, pc: -1, local_base: 0, operand_base: 0, callee: js_undefined(), receiver: js_undefined() } };
                request_effect(job, 9, args, dummy);
                job.operands.resize(orig_ob);
                let c .= owner_ref(cache);
                c.aot_status = aot_status::Deopt;
                c.aot_deopts += 1;
                return js_undefined();
            }
            let _ = value;
        }
    }
    let val = if job_form(op_id) { job_form_op(job, op_id, job.operands[orig_ob..]) } else { form_op(h, op_id, job.operands[orig_ob..]) };
    if h.fault == Fault.HostEffect { core_error(job, op_id, orig_ob); }
    job.operands.resize(orig_ob);
    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return val;
}

// Helper: execute one Literal op from JIT stack operands
fn method_run_literal_op(owner: Job&, cache: jit::Cache&, kind: i64, count: i64, ops_ptr: u64) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let n = if kind == node_kind::Map { count * 2 } else { count };
    let orig_ob = job.operands.len;
    for j in n { job.operands.push(Value { word: method_read_u64(ops_ptr, j) }); }
    let val = if kind == node_kind::Struct { new_struct(h, job.operands[orig_ob..]) }
        else if count == 0 && kind != node_kind::Map { empty_literal(h, kind) }
        else { form_ordered(h, kind, job.operands[orig_ob..], kind == node_kind::Map) };
    job.operands.resize(orig_ob);
    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return val;
}

// Execute a compiled ARM64 function on the dedicated JIT stack and service its yields.
// Returns (status, result_value, exc_value, steps_used).
recursive fn method_run_loop(
    cache:    jit::Cache&, owner: Job&, loops: LoopCache&,
    code_ptr: u64, callee: Value, receiver: Value, argc: i64,
    a0:       Value, a1: Value, a2: Value, a3: Value, extra_ptr: u64, left: i64,
) -> i64, Value, Value, i64 {
    let c .= owner_ref(cache);
    let job .= owner_ref(owner);
    let h .= job.heap;

    // Save outer JIT coroutine state so nested JIT -> Builtin/Interp -> JIT works cleanly!
    let prev_jit_sp = c.method_ctx.jit_sp;
    let prev_jit_fp = c.method_ctx.jit_fp;
    let prev_host_sp = c.method_ctx.host_sp;
    let prev_steps_left = c.method_ctx.steps_left;
    let prev_steps_init = c.method_ctx.steps_initial;
    let prev_depth = c.method_ctx.depth;
    let prev_status = c.method_ctx.status;
    let prev_exc = c.method_ctx.exc_val;
    let prev_aot_left = c.aot_steps_left;
    let prev_aot_used = c.aot_steps_used;
    let prev_aot_status = c.aot_status;

    let stack_top = c.method_stack + (method_jit::method_stack_size as u64);
    let start_sp = if prev_jit_sp == 0 { stack_top } else { (prev_jit_sp - 16) & (~15 as u64) };
    if start_sp <= c.method_ctx.stack_limit + 16384 {
        return -1, js_undefined(), js_undefined(), 0;
    }

    method_ensure_typeof_strings(c, h);
    if h.fault != Fault.None {
        return aot_status::Fault, js_undefined(), js_undefined(), 0;
    }
    method_sync_fast(c, job, false);
    let track_stats = c.report || c.method_report;
    c.method_ctx.jit_sp = start_sp;
    c.method_ctx.jit_fp = 0;
    c.method_ctx.entry_code = code_ptr;
    c.method_ctx.steps_left = left;
    c.method_ctx.steps_initial = left;
    c.method_ctx.status = 0;
    c.method_ctx.exc_val = 0;
    c.method_ctx.arg0 = callee.word;
    c.method_ctx.arg1 = receiver.word;
    c.method_ctx.arg2 = argc as u64;
    c.method_ctx.arg3 = a0.word;
    c.method_ctx.arg4 = a1.word;
    c.method_ctx.arg5 = a2.word;
    c.method_ctx.arg6 = a3.word;
    c.method_ctx.arg7 = extra_ptr;
    c.aot_steps_left = left;
    c.aot_steps_used = 0;
    c.aot_status = aot_status::Ok;

    if track_stats { c.method_entries += 1; }
    var total_steps: i64 = 0;
    var op = method_start_trampoline(c.method_ctx.host_sp);

    while op != yield_op::Done {
        if track_stats {
            c.method_yields += 1;
            if op >= 0 && op < 56 { c.method_yield_hist[op] += 1; }
        }
        let ran_now = c.method_ctx.steps_initial - c.method_ctx.steps_left;
        if ran_now > 0 { total_steps += ran_now; }
        c.aot_steps_left = max(0, left - total_steps);
        c.aot_steps_used = 0;
        c.aot_status = aot_status::Ok;

        let g0 = c.method_ctx.arg0;
        let g1 = c.method_ctx.arg1;
        let g2 = c.method_ctx.arg2;
        let g3 = c.method_ctx.arg3;
        let g4 = c.method_ctx.arg4;
        let g5 = c.method_ctx.arg5;
        let g6 = c.method_ctx.arg6;
        let g7 = c.method_ctx.arg7;

        var res = js_undefined();
        var res2 = js_undefined();
        var raw_ret: u64 = 0;
        var use_raw_ret = false;

        match op {
            yield_op::GetNamedMiss => {
                let recv = Value { word: g0 };
                let ic_id = g1 as i64;
                let spc = g2 as i64;
                let name = Value { word: g3 };
                res = aot_get_named_miss(job, loops, c, -1, spc, recv, name);
                if c.aot_status == aot_status::Ok && ic_id >= 0 {
                    method_populate_get_ic(c, h, ic_id, spc, recv, name);
                }
            },
            yield_op::SetNamedMiss => {
                let obj = Value { word: g0 };
                let val = Value { word: g1 };
                let ic_id = g2 as i64;
                let spc = g3 as i64;
                let name = Value { word: g4 };
                let strict = g5 != 0;
                res = aot_set_named(job, loops, c, spc, obj, name, val, strict);
                if c.aot_status == aot_status::Ok && ic_id >= 0 {
                    method_populate_set_ic(c, h, ic_id, spc, obj);
                }
            },
            yield_op::GetGlobalMiss => {
                let ic_id = g0 as i64;
                let spc = g1 as i64;
                let name = Value { word: g2 };
                let throws = g3 != 0;
                res = aot_get_global_miss(job, loops, c, -1, spc, name, throws);
                if c.aot_status == aot_status::Ok && ic_id >= 0 {
                    method_populate_global_ic(c, job, ic_id, spc, name);
                }
            },
            yield_op::GetElemMiss => {
                res = aot_get_elem(job, loops, c, g2 as i64, Value { word: g0 }, Value { word: g1 });
            },
            yield_op::SetElemMiss => {
                res = aot_set_elem(job, loops, c, Value { word: g0 }, Value { word: g1 }, Value { word: g2 }, g3 != 0);
            },
            yield_op::AllocNode => {
                let k = (g0 & 255) as i8;
                let fl = (g1 & 255) as u8;
                let ln = g2 as u32;
                res = allocate(h, Node { kind: k, flags: fl, length: ln });
                if h.fault != Fault.None { aot_capture_fault(job, c); }
            },
            yield_op::AllocClos => {
                let cfid = g0 as i64;
                let ncaps = g1 as i64;
                let mark = c.aot_args.len;
                for j in ncaps { c.aot_args.push(Value { word: method_read_u64(g2, j) }); }
                res = aot_closure(job, c, cfid, mark, ncaps, Value { word: g3 });
                c.aot_args.resize(mark);
            },
            yield_op::CallSlow, yield_op::CallMethodSlow => {
                let cal = Value { word: g0 };
                let is_m = op == yield_op::CallMethodSlow;
                let argc_c = g2 as i64;
                if c.method_report {
                    var cat: i64 = 9;
                    if !cal.is_object() || cal.id() >= h.nodes.len { cat = 0; }
                    else if cal.id() < h.intrinsics.len && h.intrinsics[cal.id()] != Intrinsic.None { cat = 1; }
                    else {
                        let k = node(h, cal.id()).kind;
                        if k == node_kind::Builtin { cat = 2; }
                        else if k == node_kind::BoundFunction { cat = 3; }
                        else if k == node_kind::Closure {
                            let tfid: i64 = node(h, cal.id()).function;
                            if c.method_ctx.depth >= c.method_ctx.max_depth { cat = 6; }
                            else if c.method_ctx.steps_left <= 0 { cat = 7; }
                            else if c.method_ctx.jit_sp <= c.method_ctx.stack_limit { cat = 8; }
                            else if tfid < c.method_fn_ptrs.len && c.method_fn_ptrs[tfid] == 1 { cat = 4; }
                            else if tfid < c.method_fn_ptrs.len && c.method_fn_ptrs[tfid] == 0 { cat = 5; }
                        }
                    }
                    c.method_call_slow_hist[cat] += 1;
                }
                var handled = false;
                if job.inline_calls && h.fault == Fault.None && cal.is_object() && cal.id() < h.nodes.len {
                    let cid: i64 = cal.id();
                    if cid < h.intrinsics.len && h.intrinsics[cid] != Intrinsic.None && argc_c <= 9 &&
                        job.frames.len + 16 < h.limits.frames && job.locals.len + job.operands.len + 1024 < h.limits.stack {
                        let iop = h.intrinsics[cid];
                        var iargs: Value[..9] = [];
                        if argc_c > 0 { iargs.push(Value { word: g3 }); }
                        if argc_c > 1 { iargs.push(Value { word: g4 }); }
                        if argc_c > 2 { iargs.push(Value { word: g5 }); }
                        if argc_c > 3 { iargs.push(Value { word: g6 }); }
                        if argc_c > 4 {
                            for j in 4..argc_c { iargs.push(Value { word: method_read_u64(g7, j - 4) }); }
                        }
                        let ir = if iop == Intrinsic.Seq || iop == Intrinsic.First || iop == Intrinsic.Rest || iop == Intrinsic.Next {
                            sequence_result(job, iop, arg(iargs[..], 0))
                        } else {
                            intrinsic_result(job, iop, iargs[..])
                        };
                        if h.fault != Fault.None {
                            aot_capture_fault(job, c);
                            handled = true;
                        } else if !ir.is_hole() {
                            res = ir;
                            handled = true;
                        }
                    } else if node(h, cid).kind == node_kind::Builtin && argc_c <= 4 {
                        let bid = node(h, cid).function;
                        if bid != 3 && bid != 4 && bid != 14 && bid < BUILTINS.len {
                            var bargs: Value[..4] = [];
                            if argc_c > 0 { bargs.push(Value { word: g3 }); }
                            if argc_c > 1 { bargs.push(Value { word: g4 }); }
                            if argc_c > 2 { bargs.push(Value { word: g5 }); }
                            if argc_c > 3 { bargs.push(Value { word: g6 }); }
                            let recv_b = Value { word: g1 };
                            if is_m {
                                let qv = quick_method(job, BUILTINS[bid].which, recv_b, bargs[..]);
                                if h.fault != Fault.None {
                                    aot_capture_fault(job, c);
                                    handled = true;
                                } else if !qv.is_hole() {
                                    res = qv;
                                    handled = true;
                                }
                            }
                            if !handled {
                                let sv = scalar_call(h, bid, bargs[..]);
                                if !sv.is_hole() {
                                    res = sv;
                                    handled = true;
                                }
                            }
                            if !handled && bid >= 9 {
                                let bw = BUILTINS[bid].which;
                                if !coerces(h, cal, recv_b, bargs[..]) && !forces(h, bw, bargs[..]) &&
                                    bw != Builtin.FunctionPrototypeToString && !conditional_native(bw) &&
                                    !native_builtin(bw) && bw != Builtin.ProxyRevoke {
                                    res = call_builtin(job, bid, recv_b, bargs[..]);
                                    if h.fault != Fault.None { aot_capture_fault(job, c); }
                                    handled = true;
                                }
                            }
                        }
                    }
                }
                if !handled {
                    let mark = c.aot_args.len;
                    for j in 4..argc_c { c.aot_args.push(Value { word: method_read_u64(g7, j - 4) }); }
                    res = aot_call_slow(job, loops, c, cal, Value { word: g1 }, argc_c,
                        Value { word: g3 }, Value { word: g4 }, Value { word: g5 }, Value { word: g6 }, mark, is_m, false);
                    c.aot_args.resize(mark);
                }
            },
            yield_op::CompileAndCall, yield_op::CompileAndCallMethod => {
                let is_m = op == yield_op::CompileAndCallMethod;
                let cal = Value { word: g0 };
                let tfid: i64 = node(h, cal.id()).function;
                let compiled_ptr = method_compile_fn(c, job, tfid);
                if compiled_ptr >= 4096 && !h.reclaim {
                    raw_ret = compiled_ptr;
                    use_raw_ret = true;
                } else {
                    let argc_c = g2 as i64;
                    let mark = c.aot_args.len;
                    for j in 4..argc_c { c.aot_args.push(Value { word: method_read_u64(g7, j - 4) }); }
                    res2 = aot_call_slow(job, loops, c, cal, Value { word: g1 }, argc_c,
                        Value { word: g3 }, Value { word: g4 }, Value { word: g5 }, Value { word: g6 }, mark, is_m, false);
                    c.aot_args.resize(mark);
                    raw_ret = 0;
                    use_raw_ret = true;
                }
            },
            yield_op::Construct => {
                let argc_c = g2 as i64;
                let mark = c.aot_args.len;
                for j in 4..argc_c { c.aot_args.push(Value { word: method_read_u64(g7, j - 4) }); }
                res = aot_construct(job, loops, c, Value { word: g0 }, argc_c,
                    Value { word: g3 }, Value { word: g4 }, Value { word: g5 }, Value { word: g6 }, mark);
                c.aot_args.resize(mark);
            },
            yield_op::CallSpread => {
                let flags = g3 as i64;
                let is_m = (flags & 1) != 0;
                let is_c = (flags & 2) != 0;
                res = aot_call_spread(job, loops, c, Value { word: g0 }, Value { word: g1 }, Value { word: g2 }, is_m, is_c);
            },
            yield_op::StrictEq => {
                let eq = aot_strict_eq_slow(job, c, Value { word: g0 }, Value { word: g1 });
                raw_ret = if eq { 1 } else { 0 };
                use_raw_ret = true;
            },
            yield_op::Truthy => {
                let tr = aot_truthy(h, Value { word: g0 });
                raw_ret = if tr { 1 } else { 0 };
                use_raw_ret = true;
            },
            yield_op::TypeOf => { res = aot_typeof(job, c, Value { word: g0 }); },
            yield_op::Binary => { res = aot_binary(job, loops, c, (g2 & 255) as u8, Value { word: g0 }, Value { word: g1 }); },
            yield_op::Unary => { res = aot_unary(job, loops, c, (g1 & 255) as u8, Value { word: g0 }); },
            yield_op::Numeric2 => { res, res2 = aot_numeric2(job, loops, c, Value { word: g0 }, Value { word: g1 }); },
            yield_op::ReadCell => { res = aot_read_cell(job, c, Value { word: g0 }); },
            yield_op::InitCell => { aot_init_cell(job, c, Value { word: g0 }, Value { word: g1 }); },
            yield_op::WriteCell => { aot_write_cell(job, c, Value { word: g0 }, Value { word: g1 }); },
            yield_op::DefineNamed => {
                res = aot_define_named(job, loops, c, g2 as i64, Value { word: g0 }, Value { word: g3 }, Value { word: g1 }, (g4 & 255) as u8);
            },
            yield_op::DefineElem => {
                res = aot_define_elem(job, loops, c, Value { word: g0 }, Value { word: g1 }, Value { word: g2 }, (g3 & 255) as u8);
            },
            yield_op::Append => { res = aot_append(job, loops, c, Value { word: g0 }, Value { word: g1 }); },
            yield_op::AppendHole => { res = aot_append_hole(job, c, Value { word: g0 }); },
            yield_op::SetProto => { res = aot_set_proto(job, loops, c, Value { word: g0 }, Value { word: g1 }); },
            yield_op::Delete => { res = aot_delete(job, loops, c, Value { word: g0 }, Value { word: g1 }, g2 != 0); },
            yield_op::In => { res = aot_in(job, loops, c, Value { word: g0 }, Value { word: g1 }); },
            yield_op::Instanceof => { res = aot_instanceof(job, loops, c, Value { word: g0 }, Value { word: g1 }); },
            yield_op::ToString => { res = aot_to_string(job, loops, c, Value { word: g0 }); },
            yield_op::ToPropertyKey => { res = aot_to_property_key(job, loops, c, Value { word: g0 }, Value { word: g1 }); },
            yield_op::GlobalOp => {
                let flags = g3 as i64;
                res = aot_global_op(job, loops, c, (g0 & 255) as u8, Value { word: g1 }, Value { word: g2 }, (flags & 1) != 0, (flags & 2) != 0);
            },
            yield_op::GlobalObj => { res = h.global; },
            yield_op::MakeArguments => {
                let fp = c.method_ctx.jit_fp;
                let fid_m = g0 as i64;
                let rest = (g1 & 1) != 0;
                let skip = (g1 >> 1) as i64;
                let meta = method_read_u64(fp, fp_off::Meta / 8);
                let argc_m = (meta >> 32) as i64;
                let cal_m = Value { word: method_read_u64(fp, fp_off::Callee / 8) };
                let ex_m = method_read_u64(fp, fp_off::ExtraArgs / 8);
                let m0 = Value { word: method_read_u64(fp, fp_off::RawA0 / 8) };
                let m1 = Value { word: method_read_u64(fp, fp_off::RawA1 / 8) };
                let m2 = Value { word: method_read_u64(fp, fp_off::RawA2 / 8) };
                let m3 = Value { word: method_read_u64(fp, fp_off::RawA3 / 8) };
                let mark = c.aot_args.len;
                for j in 4..argc_m { c.aot_args.push(Value { word: method_read_u64(ex_m, j - 4) }); }
                res = aot_make_arguments(job, c, fid_m, cal_m, argc_m, m0, m1, m2, m3, mark, rest, skip);
                c.aot_args.resize(mark);
            },
            yield_op::ThisSloppy => { res = aot_this(job, c, Value { word: g0 }, false, true); },
            yield_op::RegExp => { res = aot_regexp(job, c, g0 as i64, g1 as i64, Value { word: g2 }); },
            yield_op::GetIterator => { res = aot_get_iterator(job, loops, c, Value { word: g0 }, false); },
            yield_op::RequireObject => { aot_require_object(job, c, Value { word: g0 }); },
            yield_op::RequireCoerc => { aot_require_coercible(job, c, Value { word: g0 }); },
            yield_op::CheckSpread => { aot_check_spread(job, c, Value { word: g0 }); },
            yield_op::ForInStart => { res = aot_for_in_start(job, loops, c, Value { word: g0 }); },
            yield_op::ForInNext => { res, res2 = aot_for_in_next(job, loops, c, Value { word: g0 }); },
            yield_op::OwnKeys => { res = aot_own_keys(job, loops, c, Value { word: g0 }); },
            yield_op::IsEnumerable => { res = aot_is_enumerable(job, loops, c, Value { word: g0 }, Value { word: g1 }); },
            yield_op::CopyData => { res = aot_copy_data(job, loops, c, Value { word: g0 }, Value { word: g1 }); },
            yield_op::ThrowError => { aot_throw_error(job, c, (g0 & 255) as u8, g1 as i64); },
            yield_op::IsCell => {
                let v = Value { word: g0 };
                res = boolean(v.is_object() && v.id() < h.nodes.len && node(h, v.id()).kind == node_kind::Binding);
            },
            yield_op::ArrayIterStep => {
                let st, iv = aot_array_iter_step(job, Value { word: g0 }, Value { word: g1 });
                raw_ret = st as u64;
                res2 = iv;
                use_raw_ret = true;
            },
            yield_op::FormOp => { res = method_run_form_op(job, loops, c, g0 as i64, g1 as i64, g2); },
            yield_op::LiteralOp => { res = method_run_literal_op(job, c, g0 as i64, g1 as i64, g2); },
            yield_op::BackedgeCheck => {
                if h.reclaim || job.effect_pending || total_steps >= left {
                    c.aot_status = aot_status::Deopt;
                    c.aot_deopts += 1;
                }
            },
            _ => {
                c.aot_status = aot_status::Deopt;
                c.aot_deopts += 1;
            },
        }

        total_steps += c.aot_steps_used;
        let st = c.aot_status;

        if st == aot_status::Deopt {
            c.method_deopts += 1;
            method_deopt_walk(job, c, c.method_ctx.jit_fp);
            c.method_ctx.jit_sp = prev_jit_sp;
            c.method_ctx.jit_fp = prev_jit_fp;
            c.method_ctx.host_sp = prev_host_sp;
            c.method_ctx.steps_left = prev_steps_left;
            c.method_ctx.steps_initial = prev_steps_init;
            c.method_ctx.depth = prev_depth;
            c.method_ctx.status = prev_status;
            c.method_ctx.exc_val = prev_exc;
            c.aot_steps_left = prev_aot_left;
            c.aot_steps_used = prev_aot_used;
            c.aot_status = prev_aot_status;
            return aot_status::Deopt, js_undefined(), js_undefined(), total_steps;
        }

        method_sync_fast(c, job, op == yield_op::AllocNode || op == yield_op::AllocClos);
        if st == aot_status::Ok {
            c.method_ctx.status = 0;
            c.method_ctx.ret_val = if use_raw_ret { raw_ret } else { res.word };
            c.method_ctx.ret_val2 = res2.word;
        } else if st == aot_status::Throw {
            c.method_ctx.status = 1;
            c.method_ctx.exc_val = c.aot_exc.word;
            c.method_ctx.ret_val = js_undefined().word;
        } else {
            c.method_ctx.status = 2;
            c.method_ctx.ret_val = js_undefined().word;
        }
        let rem = if h.reclaim || job.effect_pending { 0 } else { max(0, left - total_steps) };
        c.method_ctx.steps_left = rem;
        c.method_ctx.steps_initial = rem;
        c.aot_status = aot_status::Ok;

        op = method_resume_trampoline(c.method_ctx.host_sp);
    }

    // Root JIT function returned cleanly (or unwound with status != 0)!
    let ran_tail = max(0, c.method_ctx.steps_initial - c.method_ctx.steps_left);
    total_steps += ran_tail;
    let final_status = c.method_ctx.status;
    let final_val = Value { word: c.method_ctx.ret_val };
    let final_exc = Value { word: c.method_ctx.exc_val };
    if final_status == 1 && (c.report || c.method_report) { c.method_throws += 1; }

    // Restore outer JIT coroutine state
    c.method_ctx.jit_sp = prev_jit_sp;
    c.method_ctx.jit_fp = prev_jit_fp;
    c.method_ctx.host_sp = prev_host_sp;
    c.method_ctx.steps_left = prev_steps_left;
    c.method_ctx.steps_initial = prev_steps_init;
    c.method_ctx.depth = prev_depth;
    c.method_ctx.status = prev_status;
    c.method_ctx.exc_val = prev_exc;
    c.aot_steps_left = prev_aot_left;
    c.aot_steps_used = prev_aot_used;
    c.aot_status = prev_aot_status;

    return final_status, final_val, final_exc, total_steps;
}

// Lookup or warm up + compile `fid`. Returns code_ptr >= 4096 if ready to enter, else 0.
fn method_prepare_fn(cache: jit::Cache&, owner: Job&, fid: i64) -> u64 {
    let c .= owner_ref(cache);
    let job .= owner_ref(owner);
    let h .= job.heap;
    if !method_ensure_init(c, h) { return 0; }
    if fid < 0 || fid >= c.method_fn_ptrs.len { return 0; }
    let ptr = c.method_fn_ptrs[fid];
    if ptr >= 4096 { return ptr; }
    if ptr == 1 { return 0; }
    let cnt = c.method_hot[fid] + 1;
    c.method_hot[fid] = cnt;
    if cnt < method_jit::method_warmup { return 0; }
    let compiled = method_compile_fn(c, job, fid);
    return if compiled >= 4096 { compiled } else { 0 };
}

// Entry from source::dispatch_from when top frame is at f.start in an unmetered session.
recursive fn method_try_enter(
    cache: jit::Cache&, owner: Job&, loops: LoopCache&,
    top:   i64, fid: i64, allowance: i64, used_in: i64,
) -> bool, i64 {
    let c .= owner_ref(cache);
    if !c.method_enabled || !c.arm { return false, used_in; }
    let job .= owner_ref(owner);
    let h .= job.heap;
    if h.reclaim || c.method_ctx.depth >= method_jit::method_max_depth { return false, used_in; }
    let left = fuel(job, allowance, used_in);
    if left <= 0 { return false, used_in; }
    let code_ptr = method_prepare_fn(c, job, fid);
    if code_ptr == 0 { return false, used_in; }

    let fr = job.frames[top];
    let f .= h.code.functions[fid];
    let argc = fr.argument_count;
    let arg_start = fr.local_base + f.locals;
    let a0 = if argc > 0 { job.locals[arg_start] } else { js_undefined() };
    let a1 = if argc > 1 { job.locals[arg_start + 1] } else { js_undefined() };
    let a2 = if argc > 2 { job.locals[arg_start + 2] } else { js_undefined() };
    let a3 = if argc > 3 { job.locals[arg_start + 3] } else { js_undefined() };
    let mark = c.aot_args.len;
    for j in 4..argc { c.aot_args.push(job.locals[arg_start + j]); }
    let extra_ptr = if argc > 4 { method_ptr_u8(bytes_of(c.aot_args)[mark * 8]) } else { 0 };

    let st, res, exc, steps = method_run_loop(c, job, loops, code_ptr, fr.callee, fr.receiver, argc, a0, a1, a2, a3, extra_ptr, left);
    c.aot_args.resize(mark);
    if st < 0 { return false, used_in; }

    job.steps += steps; h.work += steps;
    let used = used_in + steps;

    job.frames.pop();
    job.locals.resize(fr.local_base);
    job.operands.resize(fr.operand_base);

    if st == aot_status::Ok {
        deliver(job, res);
        return true, used;
    }
    if st == aot_status::Deopt {
        aot_finish_deopt(job, c);
        return true, used;
    }
    if st == aot_status::Throw {
        raise(job, exc, fr);
        return true, used;
    }
    if h.fault != Fault.None { fail(job, h.fault, fr); }
    return true, used;
}

// On-Stack Replacement (OSR) at backward jumps in hot once-called functions (e.g. rangeReduce).
// Triggers at >= 1024 loop trips (strictly after numeric loop JIT's 640-trip compilation window).
recursive fn method_try_osr(
    cache:     jit::Cache&, owner: Job&, loops: LoopCache&,
    top:       i64, fid: i64, rel_pc: i64,
    allowance: i64, ran_in: i64, used_in: i64, left_in: i64,
) -> bool, i64, i64, i64 {
    let c .= owner_ref(cache);
    if !c.method_enabled || !c.arm || c.method_ctx.depth >= method_jit::method_max_depth { return false, ran_in, used_in, left_in; }
    let job .= owner_ref(owner);
    let h .= job.heap;
    if h.reclaim || !method_ensure_init(c, h) { return false, ran_in, used_in, left_in; }
    if fid < 0 || fid >= c.method_fn_ptrs.len || rel_pc < 0 { return false, ran_in, used_in, left_in; }
    var ptr = c.method_fn_ptrs[fid];
    if ptr == 1 { return false, ran_in, used_in, left_in; }
    let cnt = c.method_hot[fid];
    if cnt < 2048 { c.method_hot[fid] = cnt + 1; }
    if cnt < 1024 { return false, ran_in, used_in, left_in; }
    if ptr == 0 {
        ptr = method_compile_fn(c, job, fid);
        if ptr < 4096 { return false, ran_in, used_in, left_in; }
    }
    let osr_ptr = c.method_osr_ptrs[fid];
    if osr_ptr < 4096 { return false, ran_in, used_in, left_in; }
    let stack_top = c.method_stack + (method_jit::method_stack_size as u64);
    let check_sp = if c.method_ctx.jit_sp == 0 { stack_top } else { (c.method_ctx.jit_sp - 16) & (~15 as u64) };
    if check_sp <= c.method_ctx.stack_limit + 16384 { return false, ran_in, used_in, left_in; }

    var used = used_in;
    if ran_in != 0 { job.steps += ran_in; h.work += ran_in; used += ran_in; }
    let left = fuel(job, allowance, used);
    if left <= 0 { return false, 0, used, left; }

    let fr = job.frames[top];
    let f .= h.code.functions[fid];
    let argc = fr.argument_count;
    let arg_start = fr.local_base + f.locals;
    let mark = c.aot_args.len;
    for j in 4..argc { c.aot_args.push(job.locals[arg_start + j]); }
    let extra_ptr = if argc > 4 { method_ptr_u8(bytes_of(c.aot_args)[mark * 8]) } else { 0 };
    let locals_ptr = if f.locals + argc > 0 { method_ptr_u8(bytes_of(job.locals)[fr.local_base * 8]) } else { 0 };

    let st, res, exc, steps = method_run_loop(
        c, job, loops, osr_ptr, fr.callee, fr.receiver, argc,
        Value { word: locals_ptr }, Value { word: rel_pc as u64 }, js_undefined(), js_undefined(), extra_ptr, left,
    );
    c.aot_args.resize(mark);
    if st < 0 { return false, 0, used, fuel(job, allowance, used); }

    job.steps += steps; h.work += steps; used += steps;
    job.frames.pop();
    job.locals.resize(fr.local_base);
    job.operands.resize(fr.operand_base);

    if st == aot_status::Ok {
        deliver(job, res);
        return true, 0, used, fuel(job, allowance, used);
    }
    if st == aot_status::Deopt {
        aot_finish_deopt(job, c);
        return true, 0, used, fuel(job, allowance, used);
    }
    if st == aot_status::Throw {
        raise(job, exc, fr);
        return true, 0, used, fuel(job, allowance, used);
    }
    if h.fault != Fault.None { fail(job, h.fault, fr); }
    return true, 0, used, fuel(job, allowance, used);
}

// Entry from source::dispatch_from Call / CallMethod fast path without pushing a Frame.
recursive fn method_try_call(
    cache:     jit::Cache&, owner: Job&, loops: LoopCache&,
    top:       i64, pc: i64, target: Value, receiver: Value, first: i64, base: i64,
    allowance: i64, ran_in: i64, used_in: i64, left_in: i64,
) -> bool, i64, i64, i64 {
    let c .= owner_ref(cache);
    if !c.method_enabled || !c.arm || c.method_ctx.depth >= method_jit::method_max_depth { return false, ran_in, used_in, left_in; }
    let job .= owner_ref(owner);
    let h .= job.heap;
    if h.reclaim { return false, ran_in, used_in, left_in; }
    let fid: i64 = node(h, target.id()).function;
    let code_ptr = method_prepare_fn(c, job, fid);
    if code_ptr == 0 { return false, ran_in, used_in, left_in; }
    let stack_top = c.method_stack + (method_jit::method_stack_size as u64);
    let check_sp = if c.method_ctx.jit_sp == 0 { stack_top } else { (c.method_ctx.jit_sp - 16) & (~15 as u64) };
    if check_sp <= c.method_ctx.stack_limit + 16384 { return false, ran_in, used_in, left_in; }

    var used = used_in;
    if ran_in != 0 { job.steps += ran_in; h.work += ran_in; used += ran_in; }
    let left = fuel(job, allowance, used);
    if left <= 0 { return false, 0, used, left; }

    let argc = job.operands.len - first;
    let a0 = if argc > 0 { job.operands[first] } else { js_undefined() };
    let a1 = if argc > 1 { job.operands[first + 1] } else { js_undefined() };
    let a2 = if argc > 2 { job.operands[first + 2] } else { js_undefined() };
    let a3 = if argc > 3 { job.operands[first + 3] } else { js_undefined() };
    let mark = c.aot_args.len;
    for j in 4..argc { c.aot_args.push(job.operands[first + j]); }
    let extra_ptr = if argc > 4 { method_ptr_u8(bytes_of(c.aot_args)[mark * 8]) } else { 0 };
    job.operands.resize(base);
    job.frames[top].pc = pc;

    let st, res, exc, steps = method_run_loop(c, job, loops, code_ptr, target, receiver, argc, a0, a1, a2, a3, extra_ptr, left);
    c.aot_args.resize(mark);
    if st < 0 {
        // Restore stack? We only return -1 if JIT stack is near full; avoid mutating before checking!
        // Since we already popped args, push an explicit frame fallback cleanly via enter_closure?
        // Actually check stack headroom BEFORE popping args! (Handled below by depth < max_depth.)
        return false, 0, used, fuel(job, allowance, used);
    }

    job.steps += steps; h.work += steps; used += steps;
    if st == aot_status::Ok {
        job.operands.push(res);
        return true, 0, used, fuel(job, allowance, used);
    }
    if st == aot_status::Deopt {
        aot_finish_deopt(job, c);
        return true, 0, used, fuel(job, allowance, used);
    }
    if st == aot_status::Throw {
        raise(job, exc, job.frames[top]);
        return true, 0, used, fuel(job, allowance, used);
    }
    if h.fault != Fault.None { fail(job, h.fault, job.frames[top]); }
    return true, 0, used, fuel(job, allowance, used);
}
