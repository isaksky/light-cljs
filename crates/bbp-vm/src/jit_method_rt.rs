// Emitted from crates/big-boy-pants-js/src/jit_method_rt.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const method_ic_initial: i64 = 256i64;
pub const method_ic_capacity: i64 = 65536i64;
pub const method_code_budget_max: i64 = 8388608i64;

pub fn method_try_enter(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, top: i64, fid: i64, allowance: i64, used_in: i64) -> (bool, i64) {
    
    if (!(cache.method_enabled) || !(cache.arm)) {
        return (false, used_in);
    }
    
    
    if ((owner.heap.reclaim || (cache.aot_depth != 0i64)) || (cache.method_ctx.depth >= 96i64)) {
        return (false, used_in);
    }
    let mut left: i64 = crate::source_vm::fuel(&*(owner), allowance, used_in);
    if (left <= 0i64) {
        return (false, used_in);
    }
    let mut code_ptr: u64 = method_prepare_fn(cache, owner, fid);
    if (code_ptr == 0u64) {
        return (false, used_in);
    }
    let mut fr: crate::source_vm::Frame = owner.frames[(top) as usize];
    let f: crate::source_vm::Function = *(&owner.heap.code.functions[(fid) as usize]);
    let mut argc: i64 = fr.argument_count;
    let mut arg_start: i64 = (fr.local_base).wrapping_add(((f.locals) as i64));
    let mut a0: crate::value::Value = if (argc > 0i64) {
        owner.locals[(arg_start) as usize]
    } else { crate::value::js_undefined() };
    let mut a1: crate::value::Value = if (argc > 1i64) {
        owner.locals[((arg_start).wrapping_add(1i64)) as usize]
    } else { crate::value::js_undefined() };
    let mut a2: crate::value::Value = if (argc > 2i64) {
        owner.locals[((arg_start).wrapping_add(2i64)) as usize]
    } else { crate::value::js_undefined() };
    let mut a3: crate::value::Value = if (argc > 3i64) {
        owner.locals[((arg_start).wrapping_add(3i64)) as usize]
    } else { crate::value::js_undefined() };
    let mut mark: i64 = ((cache.aot_args).len() as i64);
    for j in (4i64)..(argc) {
        { let _pv0 = owner.locals[((arg_start).wrapping_add(j)) as usize]; (cache.aot_args).push(_pv0) };
    }
    let mut extra_ptr: u64 = if (argc > 4i64) {
        method_ptr_u8(&bbp_rt::bytes_of(&(cache.aot_args)[..])[((mark).wrapping_mul(8i64)) as usize])
    } else { 0u64 };
    let (mut st, mut res, mut exc, mut steps) = { let _a1 = fr.callee; let _a2 = fr.receiver; method_run_loop(cache, owner, loops, code_ptr, _a1, _a2, argc, a0, a1, a2, a3, extra_ptr, left) };
    (cache.aot_args).truncate_checked((mark) as usize);
    if (st < 0i64) {
        return (false, used_in);
    }
    owner.steps = (owner.steps).wrapping_add(steps);
    owner.heap.work = (owner.heap.work).wrapping_add(steps);
    let mut used: i64 = (used_in).wrapping_add(steps);
    (owner.frames).pop_checked();
    { let _rn3 = (fr.local_base) as usize; (owner.locals).truncate_checked(_rn3) };
    { let _rn4 = (fr.operand_base) as usize; (owner.operands).truncate_checked(_rn4) };
    if (st == 0i64) {
        crate::source_vm::deliver(owner, res);
        return (true, used);
    }
    if (st == 3i64) {
        crate::aot_runtime::aot_finish_deopt(owner, cache);
        return (true, used);
    }
    if (st == 1i64) {
        crate::source_vm::raise(owner, exc, fr);
        return (true, used);
    }
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        { let _a5 = owner.heap.fault; crate::source_vm::fail(owner, _a5, fr) };
    }
    return (true, used);
}

const SHARED_IC_MAX: i64 = 28672i64;

#[inline(always)]
fn stub_offsets_to_arr(s: &crate::jit_method::StubOffsets) -> [i64; 15] {
    [
        s.get_named, s.set_named, s.get_global, s.get_elem, s.set_elem,
        s.call, s.call_method, s.alloc_node, s.alloc_clos, s.strict_eq,
        s.truthy, s.typeof_op, s.binary_slow, s.append, s.array_iter_step,
    ]
}

#[inline(always)]
fn stub_offsets_from_arr(a: &[i64; 15]) -> crate::jit_method::StubOffsets {
    crate::jit_method::StubOffsets {
        get_named: a[0], set_named: a[1], get_global: a[2], get_elem: a[3], set_elem: a[4],
        call: a[5], call_method: a[6], alloc_node: a[7], alloc_clos: a[8], strict_eq: a[9],
        truthy: a[10], typeof_op: a[11], binary_slow: a[12], append: a[13], array_iter_step: a[14],
    }
}

#[inline]
fn method_ensure_ics(cache: &mut crate::jit::Cache, needed: i64) -> bool {
    let cur = (cache.method_ics).len() as i64;
    if needed <= cur {
        return true;
    }
    if needed > 65536i64 {
        return false;
    }
    let grow = crate::gs_std_std::min__i64(65536i64, crate::gs_std_std::max__i64(needed, cur.wrapping_mul(2i64)));
    let mem = crate::jit::memory(&*(cache));
    let target_len = if mem.wrapping_add(grow.wrapping_sub(cur).wrapping_mul(32i64)) <= cache.call_spare {
        grow
    } else {
        needed
    };
    if mem.wrapping_add(target_len.wrapping_sub(cur).wrapping_mul(32i64)) > cache.call_spare {
        return false;
    }
    let zero_ic = crate::jit_method::MethodIC {
        val: 0u64, shape: 0u32, aux: 0u32, aux2: 0u32, reclaim: 0u32,
        mode: 0u8, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: 0u32,
    };
    (cache.method_ics).resize_with_val(target_len as usize, zero_ic);
    cache.method_ctx.ic_base = cache.method_ics.as_ptr() as u64;
    true
}

pub fn method_prepare_fn(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, fid: i64) -> u64 {
    if !(method_ensure_init(cache, owner.heap)) {
        return 0u64;
    }
    if ((fid < 0i64) || (fid >= ((cache.method_fn_ptrs).len() as i64))) {
        return 0u64;
    }
    let mut ptr: u64 = bbp_rt::idx_nobc(&(cache.method_fn_ptrs)[..], (fid) as usize);
    if (ptr >= 4096u64) {
        return ptr;
    }
    if (ptr == 1u64) {
        return 0u64;
    }
    if (fid < cache.method_shared_limit) {
        let mut osr: u64 = 0u64;
        let mut wm: i64 = 0i64;
        let sp: u64 = bbp_rt::externs::bbp_jit_shared_fn_get(fid, &mut osr, &mut wm);
        if (sp >= 4096u64) {
            if method_ensure_ics(cache, wm) {
                cache.method_fn_ptrs[(fid) as usize] = sp;
                cache.method_osr_ptrs[(fid) as usize] = osr;
                return sp;
            }
            return 0u64;
        }
        if (sp == 1u64) {
            cache.method_fn_ptrs[(fid) as usize] = 1u64;
            return 0u64;
        }
    }
    let mut cnt: u16 = (cache.method_hot[(fid) as usize]).wrapping_add(1u16);
    cache.method_hot[(fid) as usize] = cnt;
    if (((cnt) as i64) < 16i64) {
        return 0u64;
    }
    let mut compiled: u64 = method_compile_fn(cache, owner, fid);
    return if (compiled >= 4096u64) {
        compiled
    } else { 0u64 };
}

pub fn method_ensure_init(cache: &mut crate::jit::Cache, h: &mut crate::source_vm::Heap) -> bool {
    if ((!(cache.method_enabled) || !(cache.arm)) || (cache.page_size <= 0i64)) {
        return false;
    }
    if (cache.method_ready && ((((h.code.functions).len() as i64) < cache.method_code_len) || (cache.method_realm != h.identity))) {
        if (cache.method_ctx.depth != 0i64) {
            return false;
        }
        crate::jit::drop_method(cache);
    }
    if !(cache.method_ready) {
        if ((cache.call_spare <= 0i64) || ((crate::jit::memory(&*(cache))).wrapping_add(73728i64) > cache.call_spare)) {
            return false;
        }
        if !(crate::jit_method::layout_ok()) {
            cache.method_enabled = false;
            return false;
        }
        cache.method_stack = 0u64;
        if (cache.method_shared_limit > 0i64) {
            let sig: u64 = ((cache.method_shared_limit as u64) << 32) ^ ((h.code.image.len() as u64) | 1u64);
            if !(bbp_rt::externs::bbp_jit_shared_init(sig, cache.method_shared_limit)) {
                cache.method_shared_limit = 0i64;
            }
        }
        let mut stubs: crate::jit_method::StubOffsets = crate::jit_method::StubOffsets::default();
        let mut addr: u64 = 0u64;
        if (cache.method_shared_limit > 0i64) {
            let mut off_arr: [i64; 15] = [0i64; 15];
            addr = bbp_rt::externs::bbp_jit_shared_stubs_get(&mut off_arr);
            if (addr != 0u64) {
                stubs = stub_offsets_from_arr(&off_arr);
            } else {
                (cache.buffer).clear();
                stubs = crate::jit_method::emit_stubs(&mut cache.buffer);
                off_arr = stub_offsets_to_arr(&stubs);
                addr = bbp_rt::externs::bbp_jit_shared_stubs_publish(&(cache.buffer)[..], &off_arr);
                (cache.buffer).clear();
            }
        }
        if (addr == 0u64) {
            (cache.buffer).clear();
            stubs = crate::jit_method::emit_stubs(&mut cache.buffer);
            let _buf = bbp_rt::ArenaVec::from_slice(&(cache.buffer)[..]);
            addr = method_publish(cache, &_buf[..]);
            (cache.buffer).clear();
        }
        if (addr == 0u64) {
            cache.method_enabled = false;
            return false;
        }
        cache.method_stubs = stubs;
        cache.method_stubs_addr = addr;
        { let _rn0 = (256i64) as usize; let _rv1 = crate::jit_method::MethodIC { val: 0u64, shape: 0u32, aux: 0u32, aux2: 0u32, reclaim: 0u32, mode: 0u8, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: 0u32, }; (cache.method_ics).resize_with_val(_rn0, _rv1) };
        cache.method_ic_used = if (cache.method_shared_limit > 0i64) { SHARED_IC_MAX } else { 0i64 };
        cache.method_realm = h.identity;
        cache.method_str_reclaims = -1i64;
        cache.method_ready = true;
        cache.method_ctx.yield_fn = method_yield_addr();
        cache.method_ctx.values_stk = bbp_method_direct_yield as *const () as usize as u64;
        cache.method_ctx.direct_calls = bbp_method_direct_intrinsic as *const () as usize as i64;
        cache.method_ctx.ic_hits = bbp_method_direct_builtin as *const () as usize as i64;
        cache.method_ctx.ic_misses = bbp_method_direct_get_elem as *const () as usize as i64;
        cache.method_ctx.inline_allocs = bbp_method_direct_get_named as *const () as usize as i64;
        cache.method_ctx.direct_binary = bbp_method_direct_binary as *const () as usize as u64;
        cache.method_ctx.direct_set_named = bbp_method_direct_set_named as *const () as usize as u64;
        cache.method_ctx.direct_set_elem = bbp_method_direct_set_elem as *const () as usize as u64;
        cache.method_ctx.direct_define_named = bbp_method_direct_define_named as *const () as usize as u64;
        cache.method_ctx.direct_construct = bbp_method_direct_construct as *const () as usize as u64;
        cache.method_ctx.direct_make_args = bbp_method_direct_make_args as *const () as usize as u64;
        cache.method_ctx.direct_in = bbp_method_direct_in as *const () as usize as u64;
        cache.method_ctx.direct_get_iter = bbp_method_direct_get_iter as *const () as usize as u64;
        cache.method_ctx.stub_get_named = (addr).wrapping_add(((stubs.get_named) as u64));
        cache.method_ctx.stub_set_named = (addr).wrapping_add(((stubs.set_named) as u64));
        cache.method_ctx.stub_get_global = (addr).wrapping_add(((stubs.get_global) as u64));
        cache.method_ctx.stub_get_elem = (addr).wrapping_add(((stubs.get_elem) as u64));
        cache.method_ctx.stub_set_elem = (addr).wrapping_add(((stubs.set_elem) as u64));
        cache.method_ctx.stub_call = (addr).wrapping_add(((stubs.call) as u64));
        cache.method_ctx.stub_call_method = (addr).wrapping_add(((stubs.call_method) as u64));
        cache.method_ctx.stub_alloc_node = (addr).wrapping_add(((stubs.alloc_node) as u64));
        cache.method_ctx.stub_alloc_clos = (addr).wrapping_add(((stubs.alloc_clos) as u64));
        cache.method_ctx.stub_strict_eq = (addr).wrapping_add(((stubs.strict_eq) as u64));
        cache.method_ctx.stub_truthy = (addr).wrapping_add(((stubs.truthy) as u64));
        cache.method_ctx.stub_typeof = (addr).wrapping_add(((stubs.typeof_op) as u64));
        cache.method_ctx.stub_binary_slow = (addr).wrapping_add(((stubs.binary_slow) as u64));
        cache.method_ctx.stub_append = (addr).wrapping_add(((stubs.append) as u64));
        cache.method_ctx.stub_array_iter_step = (addr).wrapping_add(((stubs.array_iter_step) as u64));
        cache.method_ctx.bid_array_is_array = method_find_builtin(crate::realm::Builtin::ArrayIsArray);
        cache.method_ctx.bid_array_push = method_find_builtin(crate::realm::Builtin::ArrayPrototypePush);
        cache.method_ctx.bid_array_pop = method_find_builtin(crate::realm::Builtin::ArrayPrototypePop);
        cache.method_ctx.bid_str_char_code_at = method_find_builtin(crate::realm::Builtin::StringPrototypeCharCodeAt);
        cache.method_ctx.bid_array_iter_next = method_find_builtin(crate::realm::Builtin::ArrayIteratorPrototypeNext);
        cache.method_ctx.bid_fn_apply = method_find_builtin(crate::realm::Builtin::FunctionPrototypeApply);
        cache.method_ctx.stack_limit = bbp_rt::externs::bbp_jit_stack_limit();
        cache.method_ctx.max_depth = 96i64;
        let mut nf0: i64 = ((h.code.functions).len() as i64);
        if (nf0 > 0i64) {
            (cache.method_fn_ptrs).resize_with_val((nf0) as usize, 0u64);
            (cache.method_osr_ptrs).resize_with_val((nf0) as usize, 0u64);
            (cache.method_hot).resize_with_val((nf0) as usize, 0u16);
            cache.method_code_len = nf0;
            if (cache.method_shared_limit > 0i64) {
                let wm = bbp_rt::externs::bbp_jit_shared_snapshot(&mut (cache.method_fn_ptrs)[..], &mut (cache.method_osr_ptrs)[..]);
                if (wm > 0i64) && !method_ensure_ics(cache, wm) {
                    // Budget too tight for pre-warmed ICs; clear adopted pointers cleanly.
                    for p in (cache.method_fn_ptrs)[..].iter_mut() { *p = 0u64; }
                    for p in (cache.method_osr_ptrs)[..].iter_mut() { *p = 0u64; }
                }
            }
        }
    }
    let mut nf: i64 = ((h.code.functions).len() as i64);
    if (((cache.method_fn_ptrs).len() as i64) < nf) {
        (cache.method_fn_ptrs).resize_with_val((nf) as usize, 0u64);
        (cache.method_osr_ptrs).resize_with_val((nf) as usize, 0u64);
        (cache.method_hot).resize_with_val((nf) as usize, 0u16);
        cache.method_code_len = nf;
    }
    return true;
}

pub fn method_publish(cache: &mut crate::jit::Cache, bytes: &[u8]) -> u64 {
    
    if ((((bytes).len() as i64) == 0i64) || (cache.call_spare <= 0i64)) {
        return 0u64;
    }
    let mut budget: i64 = crate::gs_std_std::min__i64(cache.call_spare, 8388608i64);
    if (((cache.method_chunks).len() as i64) > 0i64) {
        let mut last: i64 = (((cache.method_chunks).len() as i64)).wrapping_sub(1i64);
        let mut aligned: i64 = ((cache.method_chunks[(last) as usize].start).wrapping_add(15i64) & -16i64);
        if ((aligned).wrapping_add(((bytes).len() as i64)) <= cache.method_chunks[(last) as usize].size) {
            if { let _a0 = cache.method_chunks[(last) as usize].address; let _a2 = ((bytes).len() as i64); method_write_chunk(_a0, aligned, &bytes[0], _a2) } {
                let mut addr: u64 = (cache.method_chunks[(last) as usize].address).wrapping_add(((aligned) as u64));
                { let _ix3 = (last) as usize; let _rhs4 = (aligned).wrapping_add(((bytes).len() as i64)); cache.method_chunks[_ix3].start = _rhs4; }
                cache.method_bytes = (cache.method_bytes).wrapping_add(((bytes).len() as i64));
                return addr;
            }
        }
    }
    let mut want: i64 = crate::gs_std_std::max__i64(65536i64, ((((((bytes).len() as i64)).wrapping_add(cache.page_size)).wrapping_sub(1i64) / cache.page_size)).wrapping_mul(cache.page_size));
    if ((crate::jit::memory(&*(cache))).wrapping_add(want) <= budget) {
        let mut chunk: u64 = method_alloc_chunk(want);
        if (chunk != 0u64) {
            if { let _a6 = ((bytes).len() as i64); method_write_chunk(chunk, 0i64, &bytes[0], _a6) } {
                { let _pv7 = crate::jit::Page { address: chunk, start: ((bytes).len() as i64), size: want, }; (cache.method_chunks).push(_pv7) };
                cache.method_bytes = (cache.method_bytes).wrapping_add(((bytes).len() as i64));
                return chunk;
            }
            crate::jit::drop_page(chunk, want);
        }
    }
    if ((((bytes).len() as i64) <= cache.page_size) && ((crate::jit::memory(&*(cache))).wrapping_add(cache.page_size) <= budget)) {
        let mut addr: u64 = { let _a9 = ((bytes).len() as i64); let _a10 = cache.page_size; crate::jit::publish(&bytes[(0i64) as usize], _a9, _a10) };
        if (addr != 0u64) {
            { let _pv11 = crate::jit::Page { address: addr, start: 0i64, size: cache.page_size, }; (cache.method_fallback_pages).push(_pv11) };
            cache.method_bytes = (cache.method_bytes).wrapping_add(((bytes).len() as i64));
            return addr;
        }
    }
    return 0u64;
}

pub fn method_find_builtin(mut which: crate::realm::Builtin) -> u64 {
    for i in 0i64..(470i64) {
        if (crate::realm::BUILTINS[(i) as usize].which == which) {
            return ((i) as u64);
        }
    }
    return 4294967295u64;
}

pub fn method_compile_fn(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, fid: i64) -> u64 {
    
    
    
    if ((fid < 0i64) || (fid >= ((owner.heap.code.functions).len() as i64))) {
        return 1u64;
    }
    if (((cache.method_fn_ptrs).len() as i64) <= fid) {
        { let _rn0 = (((owner.heap.code.functions).len() as i64)) as usize; let _rv1 = 0u64; (cache.method_fn_ptrs).resize_with_val(_rn0, _rv1) };
        { let _rn2 = (((owner.heap.code.functions).len() as i64)) as usize; let _rv3 = 0u64; (cache.method_osr_ptrs).resize_with_val(_rn2, _rv3) };
        { let _rn4 = (((owner.heap.code.functions).len() as i64)) as usize; let _rv5 = 0u16; (cache.method_hot).resize_with_val(_rn4, _rv5) };
        cache.method_code_len = ((owner.heap.code.functions).len() as i64);
        cache.method_sync_valid = false;
    }
    let mut existing: u64 = cache.method_fn_ptrs[(fid) as usize];
    if (existing != 0u64) {
        return existing;
    }
    if (fid < cache.method_shared_limit) {
        let mut s_exist: u64 = 0u64;
        let mut s_osr: u64 = 0u64;
        let mut s_ic_start: i64 = 0i64;
        let mut s_ic_limit: i64 = 0i64;
        if bbp_rt::externs::bbp_jit_shared_compile_begin(fid, &mut s_exist, &mut s_osr, &mut s_ic_start, &mut s_ic_limit) {
            let mut thawed_ok = true;
            if ((fid < ((owner.heap.code.cold).len() as i64)) && (bbp_rt::idx_nobc(&(owner.heap.code.cold)[..], (fid) as usize) != 0u32)) {
                if (!owner.can_write_code || !(crate::service_code::thaw(&mut owner.heap.code, fid))) {
                    thawed_ok = false;
                }
            }
            if !thawed_ok {
                let _ = bbp_rt::externs::bbp_jit_shared_compile_finish(fid, &[], 0i64, s_ic_start, false);
                if owner.can_write_code {
                    cache.method_fn_ptrs[(fid) as usize] = 1u64;
                    cache.method_rejected = (cache.method_rejected).wrapping_add(1i64);
                }
                return 1u64;
            }
            (cache.buffer).clear();
            let (ok, next_ic, osr_off) = crate::jit_method::compile_function(&owner.heap.code, fid, &mut cache.buffer, s_ic_start, s_ic_limit);
            let rejected = !ok || cache.buffer.is_empty();
            let addr = bbp_rt::externs::bbp_jit_shared_compile_finish(fid, &(cache.buffer)[..], osr_off, next_ic, rejected);
            (cache.buffer).clear();
            if (addr < 4096u64) {
                cache.method_fn_ptrs[(fid) as usize] = 1u64;
                cache.method_rejected = (cache.method_rejected).wrapping_add(1i64);
                return 1u64;
            }
            if !method_ensure_ics(cache, next_ic) {
                cache.method_fn_ptrs[(fid) as usize] = 1u64;
                cache.method_rejected = (cache.method_rejected).wrapping_add(1i64);
                return 1u64;
            }
            cache.method_fn_ptrs[(fid) as usize] = addr;
            cache.method_osr_ptrs[(fid) as usize] = if (osr_off > 0i64) { addr.wrapping_add(osr_off as u64) } else { 0u64 };
            cache.method_compiled = (cache.method_compiled).wrapping_add(1i64);
            return addr;
        } else if (s_exist >= 4096u64) {
            if method_ensure_ics(cache, s_ic_start) {
                cache.method_fn_ptrs[(fid) as usize] = s_exist;
                cache.method_osr_ptrs[(fid) as usize] = s_osr;
                return s_exist;
            }
            cache.method_fn_ptrs[(fid) as usize] = 1u64;
            return 1u64;
        } else if (s_exist == 1u64) {
            cache.method_fn_ptrs[(fid) as usize] = 1u64;
            return 1u64;
        }
        // Else s_exist == 0 (shared IC space full): fall through to private compile.
    }
    if ((fid < ((owner.heap.code.cold).len() as i64)) && (bbp_rt::idx_nobc(&(owner.heap.code.cold)[..], (fid) as usize) != 0u32)) {
        if (!owner.can_write_code || !(crate::service_code::thaw(&mut owner.heap.code, fid))) {
            cache.method_fn_ptrs[(fid) as usize] = 1u64;
            cache.method_rejected = (cache.method_rejected).wrapping_add(1i64);
            return 1u64;
        }
    }
    (cache.buffer).clear();
    let mut spare_bytes: i64 = crate::gs_std_std::max__i64(0i64, (cache.call_spare).wrapping_sub(crate::jit::memory(&*(cache))));
    let mut ic_cap: i64 = crate::gs_std_std::min__i64(65536i64, (((cache.method_ics).len() as i64)).wrapping_add((spare_bytes / 32i64)));
    let (mut ok, mut next_ic, mut osr_off) = { let _a6 = cache.method_ic_used; crate::jit_method::compile_function(&owner.heap.code, fid, &mut cache.buffer, _a6, ic_cap) };
    if (!(ok) || (((cache.buffer).len() as i64) == 0i64)) {
        (cache.buffer).clear();
        cache.method_fn_ptrs[(fid) as usize] = 1u64;
        cache.method_rejected = (cache.method_rejected).wrapping_add(1i64);
        return 1u64;
    }
    if (next_ic > ((cache.method_ics).len() as i64)) {
        let mut grow: i64 = crate::gs_std_std::min__i64(ic_cap, crate::gs_std_std::max__i64(next_ic, (((cache.method_ics).len() as i64)).wrapping_mul(2i64)));
        let mut target_len: i64 = if ((crate::jit::memory(&*(cache))).wrapping_add(((grow).wrapping_sub(((cache.method_ics).len() as i64))).wrapping_mul(32i64)) <= cache.call_spare) {
            grow
        } else { next_ic };
        if ((crate::jit::memory(&*(cache))).wrapping_add(((target_len).wrapping_sub(((cache.method_ics).len() as i64))).wrapping_mul(32i64)) > cache.call_spare) {
            (cache.buffer).clear();
            cache.method_fn_ptrs[(fid) as usize] = 1u64;
            cache.method_rejected = (cache.method_rejected).wrapping_add(1i64);
            return 1u64;
        }
        { let _rn7 = (target_len) as usize; let _rv8 = crate::jit_method::MethodIC { val: 0u64, shape: 0u32, aux: 0u32, aux2: 0u32, reclaim: 0u32, mode: 0u8, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: 0u32, }; (cache.method_ics).resize_with_val(_rn7, _rv8) };
        cache.method_ctx.ic_base = method_ptr_u8(&bbp_rt::bytes_of(&(cache.method_ics)[..])[(0i64) as usize]);
    }
    let _buf = bbp_rt::ArenaVec::from_slice(&(cache.buffer)[..]);
    let mut addr: u64 = method_publish(cache, &_buf[..]);
    (cache.buffer).clear();
    if (addr == 0u64) {
        cache.method_fn_ptrs[(fid) as usize] = 1u64;
        cache.method_rejected = (cache.method_rejected).wrapping_add(1i64);
        return 1u64;
    }
    cache.method_ic_used = next_ic;
    cache.method_fn_ptrs[(fid) as usize] = addr;
    { let _ix9 = (fid) as usize; let _rhs10 = if (osr_off > 0i64) {
        (addr).wrapping_add(((osr_off) as u64))
    } else { 0u64 }; cache.method_osr_ptrs[_ix9] = _rhs10; }
    cache.method_compiled = (cache.method_compiled).wrapping_add(1i64);
    return addr;
}

#[inline(always)]
fn method_sync_if_dirty(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>) {
    let h = &*owner.heap;
    let mc = &cache.method_ctx;
    let dirty = ((h.nodes.as_ptr() as u64) ^ mc.nodes_base)
        | ((h.values.as_ptr() as u64) ^ mc.values_base)
        | ((h.properties.as_ptr() as u64) ^ mc.properties_base)
        | ((h.strings.as_ptr() as u64) ^ mc.strings_base)
        | ((h.latin1.as_ptr() as u64) ^ mc.narrow_base)
        | ((h.constants.as_ptr() as u64) ^ mc.constants_base)
        | ((h.intrinsics.as_ptr() as u64) ^ mc.intrinsics_base)
        | ((h.proto_watch.as_ptr() as u64) ^ mc.proto_watch_base)
        | (((h.strings.len() as i64) ^ mc.strings_len) as u64)
        | (((h.omitted) ^ cache.method_sync_omit) as u64)
        | (((h.reclaims) ^ cache.method_sync_reclaims) as u64)
        | ((h.resolution.proto_epoch as u64) ^ mc.proto_epoch)
        | (((h.resolution.completed_end) ^ cache.method_sync_comp) as u64)
        | (h.reclaim as u64)
        | ((h.fault != crate::source_vm::Fault::None) as u64);
    if dirty != 0 {
        method_sync_fast(cache, owner, false);
    }
}

#[inline(always)]
fn method_direct_capture_fault(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>) -> u64 {
    cache.aot_status = 0i64;
    crate::aot_runtime::aot_capture_fault(owner, cache);
    method_sync_fast(cache, owner, false);
    if cache.aot_status == 1i64 {
        cache.method_ctx.status = 1i64;
        cache.method_ctx.exc_val = cache.aot_exc.word;
    } else {
        cache.method_ctx.status = 2i64;
    }
    cache.aot_status = 0i64;
    crate::value::js_undefined().word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_intrinsic(
    ctx: *mut crate::jit_method::MethodCtx,
    iop_raw: u64,
    argc: i64,
    a0: u64,
    a1: u64,
    a2: u64,
    a3: u64,
    extra_ptr: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    if !owner.inline_calls
        || owner.heap.fault != crate::source_vm::Fault::None
        || argc > 9i64
        || ((owner.frames.len() as i64).wrapping_add(16i64) >= owner.heap.limits.frames)
        || (((owner.locals.len() as i64).wrapping_add(owner.operands.len() as i64)).wrapping_add(1024i64)
            >= owner.heap.limits.stack)
    {
        return crate::value::js_hole().word;
    }
    let iop: crate::compiler_intrinsics::Intrinsic = unsafe { core::mem::transmute(iop_raw as u8) };
    let ir: crate::value::Value = if iop == crate::compiler_intrinsics::Intrinsic::Seq
        || iop == crate::compiler_intrinsics::Intrinsic::First
        || iop == crate::compiler_intrinsics::Intrinsic::Rest
        || iop == crate::compiler_intrinsics::Intrinsic::Next
    {
        let v0 = if argc > 0i64 {
            crate::value::Value { word: a0 }
        } else {
            crate::value::js_undefined()
        };
        crate::compiler_intrinsics::sequence_result__ref_Job_Intrinsic_2(owner, iop, v0)
    } else if argc <= 4i64 {
        let buf = [
            crate::value::Value { word: a0 },
            crate::value::Value { word: a1 },
            crate::value::Value { word: a2 },
            crate::value::Value { word: a3 },
        ];
        let n = if argc < 0i64 { 0usize } else { argc as usize };
        crate::compiler_intrinsics::intrinsic_result(owner, iop, &buf[..n])
    } else {
        let mut buf = [
            crate::value::Value { word: a0 },
            crate::value::Value { word: a1 },
            crate::value::Value { word: a2 },
            crate::value::Value { word: a3 },
            crate::value::js_undefined(),
            crate::value::js_undefined(),
            crate::value::js_undefined(),
            crate::value::js_undefined(),
            crate::value::js_undefined(),
        ];
        for j in 4i64..argc {
            buf[j as usize] = crate::value::Value {
                word: method_read_u64(extra_ptr, j.wrapping_sub(4i64)),
            };
        }
        crate::compiler_intrinsics::intrinsic_result(owner, iop, &buf[..(argc as usize)])
    };
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    method_sync_if_dirty(cache, owner);
    ir.word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_builtin(
    ctx: *mut crate::jit_method::MethodCtx,
    bid_and_method: u64,
    argc: i64,
    a0: u64,
    a1: u64,
    a2: u64,
    a3: u64,
    recv_w: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let bid: u32 = (bid_and_method & 0xffff_ffffu64) as u32;
    let is_m: bool = (bid_and_method >> 32) != 0u64;
    if !owner.inline_calls
        || owner.heap.fault != crate::source_vm::Fault::None
        || argc > 4i64
        || bid == 3u32
        || bid == 4u32
        || bid == 14u32
        || (bid as i64) >= 470i64
    {
        return crate::value::js_hole().word;
    }
    let buf = [
        crate::value::Value { word: a0 },
        crate::value::Value { word: a1 },
        crate::value::Value { word: a2 },
        crate::value::Value { word: a3 },
    ];
    let n = if argc < 0i64 { 0usize } else { argc as usize };
    let bargs = &buf[..n];
    let recv_b = crate::value::Value { word: recv_w };
    let mut res = crate::value::js_hole();
    if is_m {
        let qv = crate::source_vm::quick_method(
            owner,
            crate::realm::BUILTINS[bid as usize].which,
            recv_b,
            bargs,
        );
        if owner.heap.fault != crate::source_vm::Fault::None {
            return method_direct_capture_fault(cache, owner);
        }
        if !crate::value::is_hole(qv) {
            res = qv;
        }
    }
    if crate::value::is_hole(res) {
        let sv = crate::numeric_calls::scalar_call(&*(owner.heap), bid, bargs);
        if !crate::value::is_hole(sv) {
            res = sv;
        }
    }
    if crate::value::is_hole(res) && bid >= 9u32 {
        let bw = crate::realm::BUILTINS[bid as usize].which;
        let cal = crate::value::Value { word: cache.method_ctx.arg0 };
        if !crate::coerce::coerces(&*(owner.heap), cal, recv_b, bargs, false)
            && !crate::cells::forces(owner.heap, bw, bargs)
            && bw != crate::realm::Builtin::FunctionPrototypeToString
            && !crate::realm::conditional_native(bw)
            && !crate::array_callbacks::native_builtin(bw)
            && bw != crate::realm::Builtin::ProxyRevoke
        {
            res = crate::realm::call_builtin(owner, bid as i64, recv_b, bargs);
            if owner.heap.fault != crate::source_vm::Fault::None {
                return method_direct_capture_fault(cache, owner);
            }
        }
    }
    if crate::value::is_hole(res) {
        return crate::value::js_hole().word;
    }
    let mut force_sync = false;
    if cache.method_ctx.clean_indices != 0u64 && crate::value::is_object(owner.heap.global) {
        let ap = &owner.heap.nodes[crate::realm::array_prototype_row() as usize];
        let op = &owner.heap.nodes[crate::realm::object_prototype_row() as usize];
        if ap.length != 0u32
            || crate::source_vm::shape_id(op) != owner.heap.clean_object_shape
            || crate::source_vm::run_count(op) != 0u32
            || crate::source_vm::initialized(op)
        {
            force_sync = true;
        }
    }
    if force_sync {
        method_sync_fast(cache, owner, false);
    } else {
        method_sync_if_dirty(cache, owner);
    }
    res.word
}

#[inline]
fn method_direct_read_plain_prop(
    heap: &mut crate::source_vm::Heap,
    object: crate::value::Value,
    name: crate::value::Value,
) -> crate::value::Value {
    if !crate::value::is_object(object) || !crate::value::is_string(name) {
        return crate::value::js_hole();
    }
    let o = crate::value::id(object) as i64;
    if o >= (heap.nodes.len() as i64) {
        return crate::value::js_hole();
    }
    let rec = *crate::source_vm::node(&*(heap), o);
    if rec.kind == 24i8 || (rec.kind == 0i8 && crate::source_vm::run_count(&rec) != 0u32) {
        return crate::value::js_hole();
    }
    if rec.kind != 0i8 && rec.kind != 2i8 && rec.kind != 4i8 && rec.kind != 1i8 && rec.kind != 35i8 && rec.kind != 36i8 && rec.kind != 37i8 {
        return crate::value::js_hole();
    }
    if crate::source_vm::lazy_function(&*(heap), o)
        && (crate::source_vm::key_is(heap, name, b"length")
            || crate::source_vm::key_is(heap, name, b"name")
            || crate::source_vm::key_is(heap, name, b"prototype"))
    {
        return crate::value::js_hole();
    }
    if rec.kind == 1i8 {
        if crate::source_vm::key_is(heap, name, b"length") {
            return crate::value::number(rec.length as f64);
        }
        if crate::source_vm::index(heap, name) >= 0i64 {
            return crate::value::js_hole();
        }
    }
    let key = crate::source_vm::intern(heap, name);
    if !crate::value::is_string(key) || heap.fault != crate::source_vm::Fault::None {
        return crate::value::js_hole();
    }
    let mut cur = o;
    for hop in 0i64..6i64 {
        if hop > 0i64 {
            let row = *crate::source_vm::node(&*(heap), cur);
            if !crate::property_cache::plain_proto_node(heap, &row, key) {
                return crate::value::js_hole();
            }
        }
        let found = crate::source_vm::find_own(heap, cur, key);
        if heap.fault != crate::source_vm::Fault::None {
            return crate::value::js_hole();
        }
        if found.found {
            if crate::value::is_accessor(found.value) {
                return crate::value::js_hole();
            }
            return found.value;
        }
        let next = crate::realm::prototype(&*(heap), cur);
        if crate::value::is_null(next) {
            return crate::value::js_undefined();
        }
        if !crate::value::is_object(next) {
            return crate::value::js_hole();
        }
        cur = crate::value::id(next) as i64;
    }
    crate::value::js_hole()
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_get_elem(
    ctx: *mut crate::jit_method::MethodCtx,
    obj_w: u64,
    key_w: u64,
    spc: i64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let object = crate::value::Value { word: obj_w };
    let index_val = crate::value::Value { word: key_w };
    if crate::value::is_string(index_val) && !owner.heap.field_cache.is_empty() {
        let r = crate::property_cache::read_field(owner.heap, spc, object, index_val, true);
        if owner.heap.fault != crate::source_vm::Fault::None {
            return method_direct_capture_fault(cache, owner);
        }
        if !crate::value::is_hole(r) {
            method_sync_if_dirty(cache, owner);
            return r.word;
        }
    }
    let i = crate::source_vm::number_index(index_val);
    if i >= 0i64 {
        if crate::source_vm::dense_access(owner, object) {
            let (e, _) = crate::source_vm::own_element(owner.heap, object, i);
            method_sync_if_dirty(cache, owner);
            return e.word;
        }
        if crate::value::is_string(object) {
            let slen = crate::source_vm::str_len(&*(owner.heap), object);
            if i < slen {
                let r = crate::source_vm::unit_string(owner.heap, object, i);
                if owner.heap.fault != crate::source_vm::Fault::None {
                    return method_direct_capture_fault(cache, owner);
                }
                method_sync_if_dirty(cache, owner);
                return r.word;
            }
        }
    }
    if crate::source_vm::object_hit(&*(owner), object, i) {
        let start = crate::source_vm::node(&*(owner.heap), crate::value::id(object) as i64).start as i64;
        return crate::source_vm::slot(&*(owner.heap), start.wrapping_add(i)).word;
    }
    if i >= 0i64 && crate::source_vm::direct_number_view(&*(owner), object) {
        let view = *crate::source_vm::node(&*(owner.heap), crate::value::id(object) as i64);
        let r = if i < crate::buffers::view_count(&view) {
            crate::value::number(crate::buffers::view_number(&*(owner.heap), &view, i))
        } else {
            crate::value::js_undefined()
        };
        return r.word;
    }
    if crate::value::is_string(index_val) && crate::value::is_object(object) {
        let p = method_direct_read_plain_prop(owner.heap, object, index_val);
        if owner.heap.fault != crate::source_vm::Fault::None {
            return method_direct_capture_fault(cache, owner);
        }
        if !crate::value::is_hole(p) {
            method_sync_if_dirty(cache, owner);
            return p.word;
        }
        if crate::source_vm::dense_access(owner, object) {
            let si = crate::source_vm::index(owner.heap, index_val);
            if si >= 0i64 {
                let (e, _) = crate::source_vm::own_element(owner.heap, object, si);
                method_sync_if_dirty(cache, owner);
                return e.word;
            }
        }
    }
    crate::value::js_hole().word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_get_named(
    ctx: *mut crate::jit_method::MethodCtx,
    recv_w: u64,
    ic_id: i64,
    spc: i64,
    name_w: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let recv = crate::value::Value { word: recv_w };
    let name = crate::value::Value { word: name_w };
    if !owner.heap.field_cache.is_empty() {
        let v = crate::property_cache::read_named(owner, spc, recv, name);
        if owner.heap.fault != crate::source_vm::Fault::None {
            return method_direct_capture_fault(cache, owner);
        }
        if !crate::value::is_hole(v) {
            if ic_id >= 0i64 {
                method_populate_get_ic(cache, &*(owner.heap), ic_id, spc, recv, name);
            }
            method_sync_if_dirty(cache, owner);
            return v.word;
        }
    }
    let p = method_direct_read_plain_prop(owner.heap, recv, name);
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    if !crate::value::is_hole(p) {
        method_sync_if_dirty(cache, owner);
        return p.word;
    }
    crate::value::js_hole().word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_binary(
    ctx: *mut crate::jit_method::MethodCtx,
    x_w: u64,
    y_w: u64,
    op_raw: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let op = (op_raw & 255u64) as u8;
    let x = crate::value::Value { word: x_w };
    let y = crate::value::Value { word: y_w };
    if crate::value::is_number(x) && crate::value::is_number(y) {
        return crate::source_vm::arithmetic(op as i64, crate::value::num(x), crate::value::num(y)).word;
    }
    if op == 41u8
        && (crate::value::is_null(x)
            || crate::value::is_undefined(x)
            || crate::value::is_null(y)
            || crate::value::is_undefined(y))
        && !crate::value::is_bigint(x)
        && !crate::value::is_bigint(y)
    {
        return crate::value::boolean(
            (crate::value::is_null(x) || crate::value::is_undefined(x))
                && (crate::value::is_null(y) || crate::value::is_undefined(y)),
        )
        .word;
    }
    if (crate::value::is_object(x) || crate::value::is_object(y))
        && crate::source_vm::binary_converts(&*(owner.heap), op as i64, x, y)
    {
        return crate::value::js_hole().word;
    }
    let v = crate::source_vm::binary_value(owner.heap, op as i64, x, y);
    if owner.heap.fault == crate::source_vm::Fault::TypeError && op == 73u8 {
        crate::source_vm::symbol_detail(owner, op as i64, x, y);
    }
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    method_sync_if_dirty(cache, owner);
    v.word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_set_named(
    ctx: *mut crate::jit_method::MethodCtx,
    obj_w: u64,
    val_w: u64,
    ic_id: i64,
    spc: i64,
    name_w: u64,
    _strict: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    if owner.heap.field_cache.is_empty()
        || owner.protected_nodes != 0i64
        || crate::value::is_object(owner.root_receiver)
    {
        return crate::value::js_hole().word;
    }
    let obj = crate::value::Value { word: obj_w };
    let val = crate::value::Value { word: val_w };
    let name = crate::value::Value { word: name_w };
    let mut wr = 0i64;
    let mut wu = 0i64;
    let mut wl = 1000000i64;
    let wrote = crate::property_cache::write_field(owner, spc, obj, name, val, -1i64, &mut wr, &mut wu, &mut wl);
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    if wrote {
        if ic_id >= 0i64 {
            method_populate_set_ic(cache, &*(owner.heap), ic_id, spc, obj);
        }
        method_sync_if_dirty(cache, owner);
        return val.word;
    }
    crate::value::js_hole().word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_set_elem(
    ctx: *mut crate::jit_method::MethodCtx,
    obj_w: u64,
    idx_w: u64,
    val_w: u64,
    _strict: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let object = crate::value::Value { word: obj_w };
    let kv = crate::value::Value { word: idx_w };
    let value = crate::value::Value { word: val_w };
    if crate::source_vm::key_converts(&*(owner.heap), object, kv) {
        return crate::value::js_hole().word;
    }
    let i = crate::source_vm::number_index(kv);
    if i >= 0i64 && crate::source_vm::dense_access(owner, object) && crate::source_vm::writable(&*(owner), crate::value::id(object) as i64) {
        if crate::source_vm::valid(owner.heap, value) {
            crate::source_vm::set_element(owner.heap, object, i, value);
        }
        if owner.heap.fault != crate::source_vm::Fault::None {
            return method_direct_capture_fault(cache, owner);
        }
        method_sync_if_dirty(cache, owner);
        return value.word;
    }
    if crate::source_vm::object_hit(&*(owner), object, i) && crate::source_vm::writable(&*(owner), crate::value::id(object) as i64) {
        if crate::source_vm::valid(owner.heap, value) {
            crate::source_vm::store_element(owner.heap, crate::value::id(object) as i64, i, value);
        }
        if owner.heap.fault != crate::source_vm::Fault::None {
            return method_direct_capture_fault(cache, owner);
        }
        method_sync_if_dirty(cache, owner);
        return value.word;
    }
    if i >= 0i64
        && crate::value::is_number(value)
        && crate::source_vm::direct_number_view(&*(owner), object)
        && crate::source_vm::writable(&*(owner), crate::value::id(object) as i64)
        && crate::source_vm::writable(
            &*(owner),
            crate::value::id(crate::source_vm::node(&*(owner.heap), crate::value::id(object) as i64).value) as i64,
        )
    {
        let view = *crate::source_vm::node(&*(owner.heap), crate::value::id(object) as i64);
        crate::buffers::view_store(owner.heap, view, i, value);
        if owner.heap.fault != crate::source_vm::Fault::None {
            return method_direct_capture_fault(cache, owner);
        }
        method_sync_if_dirty(cache, owner);
        return value.word;
    }
    crate::value::js_hole().word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_define_named(
    ctx: *mut crate::jit_method::MethodCtx,
    obj_w: u64,
    val_w: u64,
    spc: i64,
    key_w: u64,
    half_raw: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let half = (half_raw & 255u64) as u8;
    let obj = crate::value::Value { word: obj_w };
    let val = crate::value::Value { word: val_w };
    let key = crate::value::Value { word: key_w };
    if half != 0u8 || !crate::value::is_object(obj) || !crate::value::is_string(key) {
        return crate::value::js_hole().word;
    }
    let o = crate::value::id(obj) as i64;
    if o >= (owner.heap.nodes.len() as i64) || !crate::source_vm::writable(&*(owner), o) {
        return crate::value::js_hole().word;
    }
    let row = *crate::source_vm::node(&*(owner.heap), o);
    if row.kind != 0i8 || crate::source_vm::non_extensible(&row) || crate::source_vm::run_count(&row) != 0u32 {
        return crate::value::js_hole().word;
    }
    let orig_ob = owner.operands.len();
    owner.operands.push(obj);
    crate::property_cache::literal_field(owner, spc, key, val);
    if owner.heap.fault != crate::source_vm::Fault::None {
        owner.operands.truncate_checked(orig_ob);
        return method_direct_capture_fault(cache, owner);
    }
    let res = if owner.operands.len() > orig_ob {
        owner.operands[orig_ob]
    } else {
        obj
    };
    owner.operands.truncate_checked(orig_ob);
    method_sync_if_dirty(cache, owner);
    res.word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_construct(
    ctx: *mut crate::jit_method::MethodCtx,
    callee_w: u64,
    argc: i64,
    a0: u64,
    a1: u64,
    a2: u64,
    a3: u64,
    extra_ptr: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let callee = crate::value::Value { word: callee_w };
    if owner.inline_calls
        && !owner.heap.initializers.is_empty()
        && crate::value::is_object(callee)
        && ((crate::value::id(callee) as i64) < (owner.heap.nodes.len() as i64))
    {
        let cid = crate::value::id(callee) as i64;
        if crate::source_vm::node(&*(owner.heap), cid).kind == 2i8
            && !crate::source_vm::lazy_function(&*(owner.heap), cid)
        {
            let p = crate::source_vm::find_own(owner.heap, cid, owner.heap.intrinsic_keys.prototype_name);
            if p.found
                && !crate::value::is_accessor(p.value)
                && !crate::realm::is_pending(p.value)
                && crate::value::is_object(p.value)
            {
                let id = crate::source_vm::node(&*(owner.heap), cid).function as i64;
                let body = *(&owner.heap.code.functions[id as usize]);
                if body.strict
                    && (body.kind == 1i64 || body.kind == 2i64)
                    && !body.generator
                    && !body.asynchronous
                    && body.count >= 4u32
                    && body.count <= 64u32
                    && (id >= (owner.heap.code.cold.len() as i64)
                        || bbp_rt::idx_nobc(&(owner.heap.code.cold)[..], id as usize) == 0u32)
                    && ((owner.frames.len() as i64) < owner.heap.limits.frames)
                    && (((body.locals as i64)
                        .wrapping_add(argc)
                        .wrapping_add(owner.heap.code.heights[id as usize] as i64))
                        <= (owner.heap.limits.stack)
                            .wrapping_sub(owner.locals.len() as i64)
                            .wrapping_sub(owner.operands.len() as i64))
                {
                    let orig_ob = owner.operands.len() as i64;
                    owner.operands.push(callee);
                    if argc > 0i64 {
                        owner.operands.push(crate::value::Value { word: a0 });
                    }
                    if argc > 1i64 {
                        owner.operands.push(crate::value::Value { word: a1 });
                    }
                    if argc > 2i64 {
                        owner.operands.push(crate::value::Value { word: a2 });
                    }
                    if argc > 3i64 {
                        owner.operands.push(crate::value::Value { word: a3 });
                    }
                    for j in 4i64..argc {
                        owner.operands.push(crate::value::Value {
                            word: method_read_u64(extra_ptr, j.wrapping_sub(4i64)),
                        });
                    }
                    let ok = crate::construct_cache::initialize_fields(owner, callee, p.value, orig_ob, id);
                    if ok && owner.heap.fault == crate::source_vm::Fault::None {
                        let res = owner.operands[orig_ob as usize];
                        owner.operands.truncate_checked(orig_ob as usize);
                        method_sync_if_dirty(cache, owner);
                        return res.word;
                    }
                    owner.operands.truncate_checked(orig_ob as usize);
                    if owner.heap.fault != crate::source_vm::Fault::None {
                        return method_direct_capture_fault(cache, owner);
                    }
                }
            }
        } else if crate::source_vm::node(&*(owner.heap), cid).kind == 4i8 {
            let bid = crate::source_vm::node(&*(owner.heap), cid).function as i64;
            if bid >= 0i64 && bid < 470i64 {
                let bw = crate::realm::BUILTINS[bid as usize].which;
                match bw {
                    crate::realm::Builtin::Map
                    | crate::realm::Builtin::Set
                    | crate::realm::Builtin::WeakMap
                    | crate::realm::Builtin::WeakSet => {
                        let a0_v = crate::value::Value { word: a0 };
                        if argc == 0i64 || (argc == 1i64 && (crate::value::is_undefined(a0_v) || crate::value::is_null(a0_v))) {
                            let p = crate::source_vm::find_own(owner.heap, cid, owner.heap.intrinsic_keys.prototype_name);
                            if !p.found || (!crate::value::is_accessor(p.value) && !crate::realm::is_pending(p.value)) {
                                let flavor = crate::collections::constructor_flavor(bw);
                                let proto = if p.found && crate::value::is_object(p.value) {
                                    p.value
                                } else {
                                    crate::value::object(crate::collections::collection_prototype_row(flavor))
                                };
                                let res = crate::collections::new_collection(owner.heap, flavor, proto);
                                if owner.heap.fault != crate::source_vm::Fault::None {
                                    return method_direct_capture_fault(cache, owner);
                                }
                                method_sync_if_dirty(cache, owner);
                                return res.word;
                            }
                        }
                    }
                    crate::realm::Builtin::Array => {
                        if argc == 0i64 && cid == crate::realm::array_constructor_row() {
                            let p = crate::source_vm::find_own(owner.heap, cid, owner.heap.intrinsic_keys.prototype_name);
                            if p.found && p.value == crate::value::object(crate::realm::array_prototype_row()) {
                                let res = crate::regexp_object::new_array(owner.heap, &[]);
                                if owner.heap.fault != crate::source_vm::Fault::None {
                                    return method_direct_capture_fault(cache, owner);
                                }
                                method_sync_if_dirty(cache, owner);
                                return res.word;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    crate::value::js_hole().word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_make_args(
    ctx: *mut crate::jit_method::MethodCtx,
    fid_m: i64,
    flags: u64,
    fp: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let rest = (flags & 1u64) != 0u64;
    let skip = (flags >> 1) as i64;
    let meta = method_read_u64(fp, 5i64);
    let argc_m = (meta >> 32) as i64;
    let cal_m = crate::value::Value { word: method_read_u64(fp, 6i64) };
    let ex_m = method_read_u64(fp, 8i64);
    let m0 = crate::value::Value { word: method_read_u64(fp, 10i64) };
    let m1 = crate::value::Value { word: method_read_u64(fp, 11i64) };
    let m2 = crate::value::Value { word: method_read_u64(fp, 12i64) };
    let m3 = crate::value::Value { word: method_read_u64(fp, 13i64) };
    let orig_lb = owner.locals.len() as i64;
    let orig_ob = owner.operands.len() as i64;
    let f = *(&owner.heap.code.functions[fid_m as usize]);
    let fake_lb = orig_lb.wrapping_sub(f.locals as i64);
    if argc_m > 0i64 {
        owner.locals.push(m0);
    }
    if argc_m > 1i64 {
        owner.locals.push(m1);
    }
    if argc_m > 2i64 {
        owner.locals.push(m2);
    }
    if argc_m > 3i64 {
        owner.locals.push(m3);
    }
    for j in 4i64..argc_m {
        owner.locals.push(crate::value::Value {
            word: method_read_u64(ex_m, j.wrapping_sub(4i64)),
        });
    }
    let here = crate::source_vm::Frame {
        function: fid_m,
        pc: f.start as i64,
        local_base: fake_lb,
        operand_base: orig_ob,
        callee: cal_m,
        receiver: crate::value::js_undefined(),
        argument_count: argc_m,
        input: crate::value::js_undefined(),
        output: crate::value::js_undefined(),
        index: 0i64,
        native: crate::source_vm::Native::None,
    };
    crate::source_vm::arguments(owner, here, &f, rest, skip);
    owner.locals.truncate_checked(orig_lb as usize);
    if owner.heap.fault != crate::source_vm::Fault::None {
        owner.operands.truncate_checked(orig_ob as usize);
        return method_direct_capture_fault(cache, owner);
    }
    let res = owner.operands[orig_ob as usize];
    owner.operands.truncate_checked(orig_ob as usize);
    method_sync_if_dirty(cache, owner);
    res.word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_in(
    ctx: *mut crate::jit_method::MethodCtx,
    key_w: u64,
    obj_w: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let kv = crate::value::Value { word: key_w };
    let object = crate::value::Value { word: obj_w };
    if !crate::value::is_object(object) {
        owner.heap.fault = crate::source_vm::Fault::TypeError;
        return method_direct_capture_fault(cache, owner);
    }
    if crate::source_vm::convertible(&*(owner.heap), kv) {
        return crate::value::js_hole().word;
    }
    if !crate::source_vm::valid(owner.heap, object) || !crate::source_vm::key_valid(owner.heap, kv) {
        return method_direct_capture_fault(cache, owner);
    }
    let k = crate::source_vm::key(owner.heap, kv);
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    let key = crate::source_vm::intern(owner.heap, k);
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    let found = crate::source_vm::has_property(owner.heap, object, key);
    if crate::proxy::proxy_pending(&*(owner.heap), 5i64) {
        owner.heap.proxy_method = -1i64;
        return crate::value::js_hole().word;
    }
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    method_sync_if_dirty(cache, owner);
    crate::value::boolean(found).word
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_get_iter(
    ctx: *mut crate::jit_method::MethodCtx,
    val_w: u64,
) -> u64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let raw = crate::value::Value { word: val_w };
    if !crate::source_vm::valid(owner.heap, raw) {
        return method_direct_capture_fault(cache, owner);
    }
    let v = crate::source_vm::form_value(owner.heap, raw);
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    if crate::value::tag(v) <= 1i64 {
        return crate::value::js_hole().word;
    }
    if crate::value::is_object(v) && crate::source_vm::node(&*(owner.heap), crate::value::id(v) as i64).kind == 24i8 {
        return crate::value::js_hole().word;
    }
    if !crate::source_vm::iteration_object(owner, v, b"the iterable") {
        return method_direct_capture_fault(cache, owner);
    }
    let (m, getter) = crate::source_vm::read(owner.heap, v, crate::value::symbol_value(0i64));
    if owner.heap.fault != crate::source_vm::Fault::None {
        if owner.heap.fault == crate::source_vm::Fault::UnsupportedOperand {
            crate::source_vm::primitive_gap(owner, v);
        }
        return method_direct_capture_fault(cache, owner);
    }
    if crate::value::is_object(getter) || !crate::value::is_object(m) {
        return crate::value::js_hole().word;
    }
    let mid = crate::value::id(m) as i64;
    if crate::source_vm::node(&*(owner.heap), mid).kind != 4i8 {
        return crate::value::js_hole().word;
    }
    let b = crate::realm::builtin_of(&*(owner.heap), mid);
    let pure_iter = b == crate::realm::Builtin::ArrayPrototypeValues
        || b == crate::realm::Builtin::StringPrototypeIterator
        || b == crate::realm::Builtin::MapPrototypeEntries
        || b == crate::realm::Builtin::MapPrototypeKeys
        || b == crate::realm::Builtin::MapPrototypeValues
        || b == crate::realm::Builtin::SetPrototypeValues
        || b == crate::realm::Builtin::IteratorPrototypeIterator;
    if !pure_iter {
        return crate::value::js_hole().word;
    }
    let it = if b == crate::realm::Builtin::IteratorPrototypeIterator {
        v
    } else if b == crate::realm::Builtin::StringPrototypeIterator && crate::value::is_string(v) {
        crate::iterators::string_cursor(owner, b, v)
    } else {
        crate::proxy::call_plain(owner, m, v, &[])
    };
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    let it = crate::source_vm::form_value(owner.heap, it);
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    if !crate::value::is_object(it) || !crate::source_vm::iteration_object(owner, it, b"the iterator") {
        if owner.heap.fault == crate::source_vm::Fault::None {
            crate::realm::type_error(owner, b"iterator must be an object");
        }
        return method_direct_capture_fault(cache, owner);
    }
    let k = crate::source_vm::key_named(owner.heap, b"next");
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    let (next, next_getter) = crate::source_vm::lookup(owner.heap, it, k);
    if owner.heap.fault != crate::source_vm::Fault::None {
        return method_direct_capture_fault(cache, owner);
    }
    if crate::value::is_object(next_getter) {
        return crate::value::js_hole().word;
    }
    let orig_ob = owner.operands.len();
    crate::source_vm::get_iterator_done(owner, -1i64, it, next);
    if owner.heap.fault != crate::source_vm::Fault::None {
        owner.operands.truncate_checked(orig_ob);
        return method_direct_capture_fault(cache, owner);
    }
    let res = owner.operands[orig_ob];
    owner.operands.truncate_checked(orig_ob);
    method_sync_if_dirty(cache, owner);
    res.word
}

#[repr(C)]
struct MethodDirectFrame {
    cache: *mut crate::jit::Cache,
    owner: *mut crate::source_vm::Job<'static>,
    loops: *mut crate::numeric_loop::LoopCache,
    left: i64,
    total_steps: i64,
    track_stats: bool,
}

#[unsafe(no_mangle)]
pub extern "C" fn bbp_method_direct_yield(op: i64, ctx: *mut crate::jit_method::MethodCtx) -> i64 {
    let frame_ptr = unsafe { (*ctx).nodes_stk as *mut MethodDirectFrame };
    let frame = unsafe { &mut *frame_ptr };
    let cache = unsafe { &mut *frame.cache };
    let owner = unsafe { &mut *frame.owner };
    let loops = unsafe { &mut *frame.loops };
    let left = frame.left;
    let track_stats = frame.track_stats;

    if track_stats {
        cache.method_yields = (cache.method_yields).wrapping_add(1i64);
        if ((op >= 0i64) && (op < 56i64)) {
            cache.method_yield_hist[(op) as usize] = (cache.method_yield_hist[(op) as usize]).wrapping_add(1i64);
        }
    }
    let mut ran_now: i64 = (cache.method_ctx.steps_initial).wrapping_sub(cache.method_ctx.steps_left);
    if (ran_now > 0i64) {
        frame.total_steps = (frame.total_steps).wrapping_add(ran_now);
    }
    cache.aot_steps_left = crate::gs_std_std::max__i64(0i64, (left).wrapping_sub(frame.total_steps));
    cache.aot_steps_used = 0i64;
    cache.aot_status = 0i64;
    let mut g0: u64 = cache.method_ctx.arg0;
    let mut g1: u64 = cache.method_ctx.arg1;
    let mut g2: u64 = cache.method_ctx.arg2;
    let mut g3: u64 = cache.method_ctx.arg3;
    let mut g4: u64 = cache.method_ctx.arg4;
    let mut g5: u64 = cache.method_ctx.arg5;
    let mut g6: u64 = cache.method_ctx.arg6;
    let mut g7: u64 = cache.method_ctx.arg7;
    let mut res: crate::value::Value = crate::value::js_undefined();
    let mut res2: crate::value::Value = crate::value::js_undefined();
    let mut raw_ret: u64 = 0u64;
    let mut use_raw_ret: bool = false;
    match op {
            1i64 => {
                let mut recv: crate::value::Value = crate::value::Value { word: g0, };
                let mut ic_id: i64 = ((g1) as i64);
                let mut spc: i64 = ((g2) as i64);
                let mut name: crate::value::Value = crate::value::Value { word: g3, };
                res = crate::aot_runtime::aot_get_named_miss(owner, loops, cache, -1i64, spc, recv, name);
                if ((cache.aot_status == 0i64) && (ic_id >= 0i64)) {
                    method_populate_get_ic(cache, &*(owner.heap), ic_id, spc, recv, name);
                }
            },
            2i64 => {
                let mut obj: crate::value::Value = crate::value::Value { word: g0, };
                let mut val: crate::value::Value = crate::value::Value { word: g1, };
                let mut ic_id: i64 = ((g2) as i64);
                let mut spc: i64 = ((g3) as i64);
                let mut name: crate::value::Value = crate::value::Value { word: g4, };
                let mut strict: bool = (g5 != 0u64);
                res = crate::aot_runtime::aot_set_named(owner, loops, cache, spc, obj, name, val, strict);
                if ((cache.aot_status == 0i64) && (ic_id >= 0i64)) {
                    method_populate_set_ic(cache, &*(owner.heap), ic_id, spc, obj);
                }
            },
            3i64 => {
                let mut ic_id: i64 = ((g0) as i64);
                let mut spc: i64 = ((g1) as i64);
                let mut name: crate::value::Value = crate::value::Value { word: g2, };
                let mut throws: bool = (g3 != 0u64);
                res = crate::aot_runtime::aot_get_global_miss(owner, loops, cache, -1i64, spc, name, throws);
                if ((cache.aot_status == 0i64) && (ic_id >= 0i64)) {
                    method_populate_global_ic(cache, owner, ic_id, spc, name);
                }
            },
            4i64 => {
                res = { let _a0 = ((g2) as i64); let _a1 = crate::value::Value { word: g0, }; let _a2 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_get_elem(owner, loops, cache, _a0, _a1, _a2) };
            },
            5i64 => {
                res = { let _a3 = crate::value::Value { word: g0, }; let _a4 = crate::value::Value { word: g1, }; let _a5 = crate::value::Value { word: g2, }; let _a6 = (g3 != 0u64); crate::aot_runtime::aot_set_elem(owner, loops, cache, _a3, _a4, _a5, _a6) };
            },
            6i64 => {
                let mut k: i8 = (((g0 & 255u64)) as i8);
                let mut fl: u8 = (((g1 & 255u64)) as u8);
                let mut ln: u32 = ((g2) as u32);
                res = { let _a7 = crate::source_vm::Node { kind: k, flags: fl, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: ln, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(owner.heap, _a7) };
                if (owner.heap.fault != crate::source_vm::Fault::None) {
                    crate::aot_runtime::aot_capture_fault(owner, cache);
                }
            },
            7i64 => {
                let mut cfid: i64 = ((g0) as i64);
                let mut ncaps: i64 = ((g1) as i64);
                let mut mark: i64 = ((cache.aot_args).len() as i64);
                for j in 0i64..(ncaps) {
                    { let _pv8 = crate::value::Value { word: method_read_u64(g2, j), }; (cache.aot_args).push(_pv8) };
                }
                res = { let _a9 = crate::value::Value { word: g3, }; crate::aot_runtime::aot_closure(owner, cache, cfid, mark, ncaps, _a9) };
                (cache.aot_args).truncate_checked((mark) as usize);
            },
            8i64 | 9i64 => {
                let mut cal: crate::value::Value = crate::value::Value { word: g0, };
                let mut is_m: bool = (op == 9i64);
                let mut argc_c: i64 = ((g2) as i64);
                if cache.method_report {
                    let mut cat: i64 = 9i64;
                    if (!(crate::value::is_object(cal)) || (((crate::value::id(cal)) as i64) >= ((owner.heap.nodes).len() as i64))) {
                        cat = 0i64;
                    } else if ((((crate::value::id(cal)) as i64) < ((owner.heap.intrinsics).len() as i64)) && (owner.heap.intrinsics[(crate::value::id(cal)) as usize] != crate::compiler_intrinsics::Intrinsic::None)) {
                        cat = 1i64;
                    } else {
                        let mut k: i8 = { let _a10 = ((crate::value::id(cal)) as i64); crate::source_vm::node(&*(owner.heap), _a10) }.kind;
                        if (k == 4i8) {
                            cat = 2i64;
                        } else if (k == 25i8) {
                            cat = 3i64;
                        } else if (k == 2i8) {
                            let mut tfid: i64 = (({ let _a11 = ((crate::value::id(cal)) as i64); crate::source_vm::node(&*(owner.heap), _a11) }.function) as i64);
                            if (cache.method_ctx.depth >= cache.method_ctx.max_depth) {
                                cat = 6i64;
                            } else if (cache.method_ctx.steps_left <= 0i64) {
                                cat = 7i64;
                            } else if (cache.method_ctx.jit_sp <= cache.method_ctx.stack_limit) {
                                cat = 8i64;
                            } else if ((tfid < ((cache.method_fn_ptrs).len() as i64)) && (cache.method_fn_ptrs[(tfid) as usize] == 1u64)) {
                                cat = 4i64;
                            } else if ((tfid < ((cache.method_fn_ptrs).len() as i64)) && (cache.method_fn_ptrs[(tfid) as usize] == 0u64)) {
                                cat = 5i64;
                            }
                        }
                    }
                    cache.method_call_slow_hist[(cat) as usize] = (cache.method_call_slow_hist[(cat) as usize]).wrapping_add(1i64);
                }
                let mut handled: bool = false;
                if (((owner.inline_calls && (owner.heap.fault == crate::source_vm::Fault::None)) && crate::value::is_object(cal)) && (((crate::value::id(cal)) as i64) < ((owner.heap.nodes).len() as i64))) {
                    let mut cid: i64 = ((crate::value::id(cal)) as i64);
                    if (((((cid < ((owner.heap.intrinsics).len() as i64)) && (owner.heap.intrinsics[(cid) as usize] != crate::compiler_intrinsics::Intrinsic::None)) && (argc_c <= 9i64)) && ((((owner.frames).len() as i64)).wrapping_add(16i64) < owner.heap.limits.frames)) && (((((owner.locals).len() as i64)).wrapping_add(((owner.operands).len() as i64))).wrapping_add(1024i64) < owner.heap.limits.stack)) {
                        let mut iop: crate::compiler_intrinsics::Intrinsic = owner.heap.intrinsics[(cid) as usize];
                        let mut iargs: bbp_rt::InlineVec<crate::value::Value, 9> = bbp_rt::InlineVec::new();
                        if (argc_c > 0i64) {
                            { let _pv12 = crate::value::Value { word: g3, }; (iargs).push(_pv12) };
                        }
                        if (argc_c > 1i64) {
                            { let _pv13 = crate::value::Value { word: g4, }; (iargs).push(_pv13) };
                        }
                        if (argc_c > 2i64) {
                            { let _pv14 = crate::value::Value { word: g5, }; (iargs).push(_pv14) };
                        }
                        if (argc_c > 3i64) {
                            { let _pv15 = crate::value::Value { word: g6, }; (iargs).push(_pv15) };
                        }
                        if (argc_c > 4i64) {
                            for j in (4i64)..(argc_c) {
                                { let _pv16 = crate::value::Value { word: method_read_u64(g7, (j).wrapping_sub(4i64)), }; (iargs).push(_pv16) };
                            }
                        }
                        let mut ir: crate::value::Value = if ((((iop == crate::compiler_intrinsics::Intrinsic::Seq) || (iop == crate::compiler_intrinsics::Intrinsic::First)) || (iop == crate::compiler_intrinsics::Intrinsic::Rest)) || (iop == crate::compiler_intrinsics::Intrinsic::Next)) {
                            { let _a17 = crate::realm::arg(&(iargs)[..], 0i64); crate::compiler_intrinsics::sequence_result__ref_Job_Intrinsic_2(owner, iop, _a17) }
                        } else { crate::compiler_intrinsics::intrinsic_result(owner, iop, &(iargs)[..]) };
                        if (owner.heap.fault != crate::source_vm::Fault::None) {
                            crate::aot_runtime::aot_capture_fault(owner, cache);
                            handled = true;
                        } else if !(crate::value::is_hole(ir)) {
                            res = ir;
                            handled = true;
                        }
                    } else if ((crate::source_vm::node(&*(owner.heap), cid).kind == 4i8) && (argc_c <= 4i64)) {
                        let mut bid: u32 = crate::source_vm::node(&*(owner.heap), cid).function;
                        if ((((bid != 3u32) && (bid != 4u32)) && (bid != 14u32)) && (((bid) as i64) < 470i64)) {
                            let mut bargs: bbp_rt::InlineVec<crate::value::Value, 4> = bbp_rt::InlineVec::new();
                            if (argc_c > 0i64) {
                                { let _pv18 = crate::value::Value { word: g3, }; (bargs).push(_pv18) };
                            }
                            if (argc_c > 1i64) {
                                { let _pv19 = crate::value::Value { word: g4, }; (bargs).push(_pv19) };
                            }
                            if (argc_c > 2i64) {
                                { let _pv20 = crate::value::Value { word: g5, }; (bargs).push(_pv20) };
                            }
                            if (argc_c > 3i64) {
                                { let _pv21 = crate::value::Value { word: g6, }; (bargs).push(_pv21) };
                            }
                            let mut recv_b: crate::value::Value = crate::value::Value { word: g1, };
                            if is_m {
                                let mut qv: crate::value::Value = { let _a22 = crate::realm::BUILTINS[(bid) as usize].which; crate::source_vm::quick_method(owner, _a22, recv_b, &(bargs)[..]) };
                                if (owner.heap.fault != crate::source_vm::Fault::None) {
                                    crate::aot_runtime::aot_capture_fault(owner, cache);
                                    handled = true;
                                } else if !(crate::value::is_hole(qv)) {
                                    res = qv;
                                    handled = true;
                                }
                            }
                            if !(handled) {
                                let mut sv: crate::value::Value = crate::numeric_calls::scalar_call(&*(owner.heap), bid, &(bargs)[..]);
                                if !(crate::value::is_hole(sv)) {
                                    res = sv;
                                    handled = true;
                                }
                            }
                            if (!(handled) && (bid >= 9u32)) {
                                let mut bw: crate::realm::Builtin = crate::realm::BUILTINS[(bid) as usize].which;
                                if (((((!(crate::coerce::coerces(&*(owner.heap), cal, recv_b, &(bargs)[..], false)) && !(crate::cells::forces(owner.heap, bw, &(bargs)[..]))) && (bw != crate::realm::Builtin::FunctionPrototypeToString)) && !(crate::realm::conditional_native(bw))) && !(crate::array_callbacks::native_builtin(bw))) && (bw != crate::realm::Builtin::ProxyRevoke)) {
                                    res = crate::realm::call_builtin(owner, ((bid) as i64), recv_b, &(bargs)[..]);
                                    if (owner.heap.fault != crate::source_vm::Fault::None) {
                                        crate::aot_runtime::aot_capture_fault(owner, cache);
                                    }
                                    handled = true;
                                }
                            }
                        }
                    }
                }
                if !(handled) {
                    let mut mark: i64 = ((cache.aot_args).len() as i64);
                    for j in (4i64)..(argc_c) {
                        { let _pv23 = crate::value::Value { word: method_read_u64(g7, (j).wrapping_sub(4i64)), }; (cache.aot_args).push(_pv23) };
                    }
                    res = { let _a24 = crate::value::Value { word: g1, }; let _a25 = crate::value::Value { word: g3, }; let _a26 = crate::value::Value { word: g4, }; let _a27 = crate::value::Value { word: g5, }; let _a28 = crate::value::Value { word: g6, }; crate::aot_runtime::aot_call_slow(owner, loops, cache, cal, _a24, argc_c, _a25, _a26, _a27, _a28, mark, is_m, false) };
                    (cache.aot_args).truncate_checked((mark) as usize);
                }
            },
            53i64 | 54i64 => {
                let cal: crate::value::Value = crate::value::Value { word: g0 };
                let is_m: bool = op == 54i64;
                let argc_c: i64 = g2 as i64;
                let mark: i64 = (cache.aot_args).len() as i64;
                for j in 4i64..argc_c {
                    let _pv = crate::value::Value {
                        word: method_read_u64(g7, j.wrapping_sub(4i64)),
                    };
                    (cache.aot_args).push(_pv);
                }
                res = crate::aot_runtime::aot_call_slow(
                    owner,
                    loops,
                    cache,
                    cal,
                    crate::value::Value { word: g1 },
                    argc_c,
                    crate::value::Value { word: g3 },
                    crate::value::Value { word: g4 },
                    crate::value::Value { word: g5 },
                    crate::value::Value { word: g6 },
                    mark,
                    is_m,
                    false,
                );
                (cache.aot_args).truncate_checked(mark as usize);
            },
            10i64 | 52i64 => {
                let mut is_m: bool = (op == 52i64);
                let mut cal: crate::value::Value = crate::value::Value { word: g0, };
                let mut tfid: i64 = (({ let _a29 = ((crate::value::id(cal)) as i64); crate::source_vm::node(&*(owner.heap), _a29) }.function) as i64);
                let mut compiled_ptr: u64 = method_compile_fn(cache, owner, tfid);
                if ((compiled_ptr >= 4096u64) && !(owner.heap.reclaim)) {
                    raw_ret = compiled_ptr;
                    use_raw_ret = true;
                } else {
                    let mut argc_c: i64 = ((g2) as i64);
                    let mut mark: i64 = ((cache.aot_args).len() as i64);
                    for j in (4i64)..(argc_c) {
                        { let _pv30 = crate::value::Value { word: method_read_u64(g7, (j).wrapping_sub(4i64)), }; (cache.aot_args).push(_pv30) };
                    }
                    res2 = { let _a31 = crate::value::Value { word: g1, }; let _a32 = crate::value::Value { word: g3, }; let _a33 = crate::value::Value { word: g4, }; let _a34 = crate::value::Value { word: g5, }; let _a35 = crate::value::Value { word: g6, }; crate::aot_runtime::aot_call_slow(owner, loops, cache, cal, _a31, argc_c, _a32, _a33, _a34, _a35, mark, is_m, false) };
                    (cache.aot_args).truncate_checked((mark) as usize);
                    raw_ret = 0u64;
                    use_raw_ret = true;
                }
            },
            31i64 => {
                let mut argc_c: i64 = ((g2) as i64);
                let mut mark: i64 = ((cache.aot_args).len() as i64);
                for j in (4i64)..(argc_c) {
                    { let _pv36 = crate::value::Value { word: method_read_u64(g7, (j).wrapping_sub(4i64)), }; (cache.aot_args).push(_pv36) };
                }
                res = { let _a37 = crate::value::Value { word: g0, }; let _a38 = crate::value::Value { word: g3, }; let _a39 = crate::value::Value { word: g4, }; let _a40 = crate::value::Value { word: g5, }; let _a41 = crate::value::Value { word: g6, }; crate::aot_runtime::aot_construct(owner, loops, cache, _a37, argc_c, _a38, _a39, _a40, _a41, mark) };
                (cache.aot_args).truncate_checked((mark) as usize);
            },
            32i64 => {
                let mut flags: i64 = ((g3) as i64);
                let mut is_m: bool = ((flags & 1i64) != 0i64);
                let mut is_c: bool = ((flags & 2i64) != 0i64);
                res = { let _a42 = crate::value::Value { word: g0, }; let _a43 = crate::value::Value { word: g1, }; let _a44 = crate::value::Value { word: g2, }; crate::aot_runtime::aot_call_spread(owner, loops, cache, _a42, _a43, _a44, is_m, is_c) };
            },
            11i64 => {
                let mut eq: bool = { let _a45 = crate::value::Value { word: g0, }; let _a46 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_strict_eq_slow(owner, cache, _a45, _a46) };
                raw_ret = if eq {
                    1u64
                } else { 0u64 };
                use_raw_ret = true;
            },
            12i64 => {
                let mut tr: bool = { let _a47 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_truthy(&*(owner.heap), _a47) };
                raw_ret = if tr {
                    1u64
                } else { 0u64 };
                use_raw_ret = true;
            },
            13i64 => {
                res = { let _a48 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_typeof(owner, cache, _a48) };
            },
            14i64 => {
                res = { let _a49 = (((g2 & 255u64)) as u8); let _a50 = crate::value::Value { word: g0, }; let _a51 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_binary(owner, loops, cache, _a49, _a50, _a51) };
            },
            15i64 => {
                res = { let _a52 = (((g1 & 255u64)) as u8); let _a53 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_unary(owner, loops, cache, _a52, _a53) };
            },
            16i64 => {
                { let (_ma54_0, _ma54_1) = { let _a55 = crate::value::Value { word: g0, }; let _a56 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_numeric2(owner, loops, cache, _a55, _a56) }; res = _ma54_0; res2 = _ma54_1; }
            },
            17i64 => {
                res = { let _a57 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_read_cell(owner, cache, _a57) };
            },
            18i64 => {
                { let _a58 = crate::value::Value { word: g0, }; let _a59 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_init_cell(owner, cache, _a58, _a59) };
            },
            19i64 => {
                { let _a60 = crate::value::Value { word: g0, }; let _a61 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_write_cell(owner, cache, _a60, _a61) };
            },
            20i64 => {
                res = { let _a62 = ((g2) as i64); let _a63 = crate::value::Value { word: g0, }; let _a64 = crate::value::Value { word: g3, }; let _a65 = crate::value::Value { word: g1, }; let _a66 = (((g4 & 255u64)) as u8); crate::aot_runtime::aot_define_named(owner, loops, cache, _a62, _a63, _a64, _a65, _a66) };
            },
            21i64 => {
                res = { let _a67 = crate::value::Value { word: g0, }; let _a68 = crate::value::Value { word: g1, }; let _a69 = crate::value::Value { word: g2, }; let _a70 = (((g3 & 255u64)) as u8); crate::aot_runtime::aot_define_elem(owner, loops, cache, _a67, _a68, _a69, _a70) };
            },
            22i64 => {
                res = { let _a71 = crate::value::Value { word: g0, }; let _a72 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_append(owner, loops, cache, _a71, _a72) };
            },
            23i64 => {
                res = { let _a73 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_append_hole(owner, cache, _a73) };
            },
            24i64 => {
                res = { let _a74 = crate::value::Value { word: g0, }; let _a75 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_set_proto(owner, loops, cache, _a74, _a75) };
            },
            25i64 => {
                res = { let _a76 = crate::value::Value { word: g0, }; let _a77 = crate::value::Value { word: g1, }; let _a78 = (g2 != 0u64); crate::aot_runtime::aot_delete(owner, loops, cache, _a76, _a77, _a78) };
            },
            26i64 => {
                res = { let _a79 = crate::value::Value { word: g0, }; let _a80 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_in(owner, loops, cache, _a79, _a80) };
            },
            27i64 => {
                res = { let _a81 = crate::value::Value { word: g0, }; let _a82 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_instanceof(owner, loops, cache, _a81, _a82) };
            },
            28i64 => {
                res = { let _a83 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_to_string(owner, loops, cache, _a83) };
            },
            29i64 => {
                res = { let _a84 = crate::value::Value { word: g0, }; let _a85 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_to_property_key(owner, loops, cache, _a84, _a85) };
            },
            30i64 => {
                let mut flags: i64 = ((g3) as i64);
                res = { let _a86 = (((g0 & 255u64)) as u8); let _a87 = crate::value::Value { word: g1, }; let _a88 = crate::value::Value { word: g2, }; let _a89 = ((flags & 1i64) != 0i64); let _a90 = ((flags & 2i64) != 0i64); crate::aot_runtime::aot_global_op(owner, loops, cache, _a86, _a87, _a88, _a89, _a90) };
            },
            47i64 => {
                res = owner.heap.global;
            },
            33i64 => {
                let mut fp: u64 = cache.method_ctx.jit_fp;
                let mut fid_m: i64 = ((g0) as i64);
                let mut rest: bool = ((g1 & 1u64) != 0u64);
                let mut skip: i64 = (((g1).wrapping_shr((1i64) as u32)) as i64);
                let mut meta: u64 = method_read_u64(fp, 5i64);
                let mut argc_m: i64 = (((meta).wrapping_shr((32i64) as u32)) as i64);
                let mut cal_m: crate::value::Value = crate::value::Value { word: method_read_u64(fp, 6i64), };
                let mut ex_m: u64 = method_read_u64(fp, 8i64);
                let mut m0: crate::value::Value = crate::value::Value { word: method_read_u64(fp, 10i64), };
                let mut m1: crate::value::Value = crate::value::Value { word: method_read_u64(fp, 11i64), };
                let mut m2: crate::value::Value = crate::value::Value { word: method_read_u64(fp, 12i64), };
                let mut m3: crate::value::Value = crate::value::Value { word: method_read_u64(fp, 13i64), };
                let mut mark: i64 = ((cache.aot_args).len() as i64);
                for j in (4i64)..(argc_m) {
                    { let _pv91 = crate::value::Value { word: method_read_u64(ex_m, (j).wrapping_sub(4i64)), }; (cache.aot_args).push(_pv91) };
                }
                res = crate::aot_runtime::aot_make_arguments(owner, cache, fid_m, cal_m, argc_m, m0, m1, m2, m3, mark, rest, skip);
                (cache.aot_args).truncate_checked((mark) as usize);
            },
            34i64 => {
                res = { let _a92 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_this(owner, cache, _a92, false, true) };
            },
            35i64 => {
                res = { let _a93 = ((g0) as i64); let _a94 = ((g1) as i64); let _a95 = crate::value::Value { word: g2, }; crate::aot_runtime::aot_regexp(owner, cache, _a93, _a94, _a95) };
            },
            36i64 => {
                res = { let _a96 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_get_iterator(owner, loops, cache, _a96, false) };
            },
            37i64 => {
                { let _a97 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_require_object(owner, cache, _a97) };
            },
            38i64 => {
                { let _a98 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_require_coercible(owner, cache, _a98) };
            },
            39i64 => {
                { let _a99 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_check_spread(owner, cache, _a99) };
            },
            40i64 => {
                res = { let _a100 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_for_in_start(owner, loops, cache, _a100) };
            },
            41i64 => {
                { let (_ma101_0, _ma101_1) = { let _a102 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_for_in_next(owner, loops, cache, _a102) }; res = _ma101_0; res2 = _ma101_1; }
            },
            42i64 => {
                res = { let _a103 = crate::value::Value { word: g0, }; crate::aot_runtime::aot_own_keys(owner, loops, cache, _a103) };
            },
            43i64 => {
                res = { let _a104 = crate::value::Value { word: g0, }; let _a105 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_is_enumerable(owner, loops, cache, _a104, _a105) };
            },
            44i64 => {
                res = { let _a106 = crate::value::Value { word: g0, }; let _a107 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_copy_data(owner, loops, cache, _a106, _a107) };
            },
            45i64 => {
                { let _a108 = (((g0 & 255u64)) as u8); let _a109 = ((g1) as i64); crate::aot_runtime::aot_throw_error(owner, cache, _a108, _a109) };
            },
            49i64 => {
                let mut v: crate::value::Value = crate::value::Value { word: g0, };
                res = crate::value::boolean(((crate::value::is_object(v) && (((crate::value::id(v)) as i64) < ((owner.heap.nodes).len() as i64))) && ({ let _a110 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(owner.heap), _a110) }.kind == 3i8)));
            },
            48i64 => {
                let (mut st, mut iv) = { let _a111 = crate::value::Value { word: g0, }; let _a112 = crate::value::Value { word: g1, }; crate::aot_runtime::aot_array_iter_step(owner, _a111, _a112) };
                raw_ret = ((st) as u64);
                res2 = iv;
                use_raw_ret = true;
            },
            50i64 => {
                res = { let _a113 = ((g0) as i64); let _a114 = ((g1) as i64); method_run_form_op(owner, loops, cache, _a113, _a114, g2) };
            },
            51i64 => {
                res = { let _a115 = ((g0) as i64); let _a116 = ((g1) as i64); method_run_literal_op(owner, cache, _a115, _a116, g2) };
            },
            46i64 => if ((owner.heap.reclaim || owner.effect_pending) || (frame.total_steps >= left)) {
                cache.aot_status = 3i64;
                cache.aot_deopts = (cache.aot_deopts).wrapping_add(1i64);
            },
            _ => {
                cache.aot_status = 3i64;
                cache.aot_deopts = (cache.aot_deopts).wrapping_add(1i64);
            },
        }
        frame.total_steps = (frame.total_steps).wrapping_add(cache.aot_steps_used);
        let mut st: i64 = cache.aot_status;
        if (st == 3i64) {
            cache.method_deopts = (cache.method_deopts).wrapping_add(1i64);
            { let _a117 = cache.method_ctx.jit_fp; method_deopt_walk(owner, cache, _a117) };
            return 3i64;
        }
        { let _a118 = ((op == 6i64) || (op == 7i64)); method_sync_fast(cache, owner, _a118) };
        if (st == 0i64) {
            cache.method_ctx.status = 0i64;
            cache.method_ctx.ret_val = if use_raw_ret {
                raw_ret
            } else { res.word };
            cache.method_ctx.ret_val2 = res2.word;
        } else if (st == 1i64) {
            cache.method_ctx.status = 1i64;
            cache.method_ctx.exc_val = cache.aot_exc.word;
            cache.method_ctx.ret_val = crate::value::js_undefined().word;
        } else {
            cache.method_ctx.status = 2i64;
            cache.method_ctx.ret_val = crate::value::js_undefined().word;
        }
        let mut rem: i64 = if (owner.heap.reclaim || owner.effect_pending) {
            0i64
        } else { crate::gs_std_std::max__i64(0i64, (left).wrapping_sub(frame.total_steps)) };
        cache.method_ctx.steps_left = rem;
        cache.method_ctx.steps_initial = rem;
        cache.aot_status = 0i64;
        return 0i64;
    }

pub fn method_run_loop(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, code_ptr: u64, mut callee: crate::value::Value, mut receiver: crate::value::Value, argc: i64, mut a0: crate::value::Value, mut a1: crate::value::Value, mut a2: crate::value::Value, mut a3: crate::value::Value, extra_ptr: u64, left: i64) -> (i64, crate::value::Value, crate::value::Value, i64) {
    let stack_lim: u64 = bbp_rt::externs::bbp_jit_stack_limit();
    if (bbp_rt::externs::bbp_jit_current_sp() <= (stack_lim).wrapping_add(32768u64)) {
        return (-1i64, crate::value::js_undefined(), crate::value::js_undefined(), 0i64);
    }
    let mut prev_jit_sp: u64 = cache.method_ctx.jit_sp;
    let mut prev_jit_fp: u64 = cache.method_ctx.jit_fp;
    let mut prev_host_sp: u64 = cache.method_ctx.host_sp;
    let mut prev_nodes_stk: u64 = cache.method_ctx.nodes_stk;
    let mut prev_steps_left: i64 = cache.method_ctx.steps_left;
    let mut prev_steps_init: i64 = cache.method_ctx.steps_initial;
    let mut prev_depth: i64 = cache.method_ctx.depth;
    let mut prev_status: i64 = cache.method_ctx.status;
    let mut prev_exc: u64 = cache.method_ctx.exc_val;
    let mut prev_aot_left: i64 = cache.aot_steps_left;
    let mut prev_aot_used: i64 = cache.aot_steps_used;
    let mut prev_aot_status: i64 = cache.aot_status;
    let mut prev_aot_exc: crate::value::Value = cache.aot_exc;
    method_ensure_typeof_strings(cache, owner.heap);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        return (2i64, crate::value::js_undefined(), crate::value::js_undefined(), 0i64);
    }
    method_sync_fast(cache, owner, false);
    let mut track_stats: bool = (cache.report || cache.method_report);
    cache.method_ctx.stack_limit = stack_lim;
    cache.method_ctx.jit_sp = 0u64;
    cache.method_ctx.jit_fp = 0u64;
    cache.method_ctx.entry_code = code_ptr;
    cache.method_ctx.steps_left = left;
    cache.method_ctx.steps_initial = left;
    cache.method_ctx.status = 0i64;
    cache.method_ctx.exc_val = 0u64;
    cache.method_ctx.arg0 = callee.word;
    cache.method_ctx.arg1 = receiver.word;
    cache.method_ctx.arg2 = ((argc) as u64);
    cache.method_ctx.arg3 = a0.word;
    cache.method_ctx.arg4 = a1.word;
    cache.method_ctx.arg5 = a2.word;
    cache.method_ctx.arg6 = a3.word;
    cache.method_ctx.arg7 = extra_ptr;
    cache.method_ctx.values_stk = bbp_method_direct_yield as *const () as usize as u64;
    cache.method_ctx.direct_calls = bbp_method_direct_intrinsic as *const () as usize as i64;
    cache.method_ctx.ic_hits = bbp_method_direct_builtin as *const () as usize as i64;
    cache.method_ctx.ic_misses = bbp_method_direct_get_elem as *const () as usize as i64;
    cache.method_ctx.inline_allocs = bbp_method_direct_get_named as *const () as usize as i64;
    cache.method_ctx.direct_binary = bbp_method_direct_binary as *const () as usize as u64;
    cache.method_ctx.direct_set_named = bbp_method_direct_set_named as *const () as usize as u64;
    cache.method_ctx.direct_set_elem = bbp_method_direct_set_elem as *const () as usize as u64;
    cache.method_ctx.direct_define_named = bbp_method_direct_define_named as *const () as usize as u64;
    cache.method_ctx.direct_construct = bbp_method_direct_construct as *const () as usize as u64;
    cache.method_ctx.direct_make_args = bbp_method_direct_make_args as *const () as usize as u64;
    cache.method_ctx.direct_in = bbp_method_direct_in as *const () as usize as u64;
    cache.method_ctx.direct_get_iter = bbp_method_direct_get_iter as *const () as usize as u64;
    cache.aot_steps_left = left;
    cache.aot_steps_used = 0i64;
    cache.aot_status = 0i64;
    if track_stats {
        cache.method_entries = (cache.method_entries).wrapping_add(1i64);
    }
    let cache_ptr: *mut crate::jit::Cache = cache as *mut _;
    let mut frame = MethodDirectFrame {
        cache: cache_ptr,
        owner: (owner as *mut crate::source_vm::Job<'_>) as *mut crate::source_vm::Job<'static>,
        loops: loops as *mut crate::numeric_loop::LoopCache,
        left,
        total_steps: 0i64,
        track_stats,
    };
    let rc: i64 = unsafe {
        (*cache_ptr).method_ctx.nodes_stk = (&mut frame as *mut MethodDirectFrame) as u64;
        bbp_rt::externs::bbp_jit_method_start_ptr(&raw mut (*cache_ptr).method_ctx.host_sp)
    };
    let mut total_steps: i64 = frame.total_steps;
    let (final_status, final_val, final_exc) = if (rc == 3i64) {
        (3i64, crate::value::js_undefined(), crate::value::js_undefined())
    } else {
        let mut ran_tail: i64 = crate::gs_std_std::max__i64(0i64, (cache.method_ctx.steps_initial).wrapping_sub(cache.method_ctx.steps_left));
        total_steps = (total_steps).wrapping_add(ran_tail);
        let st = cache.method_ctx.status;
        if ((st == 1i64) && track_stats) {
            cache.method_throws = (cache.method_throws).wrapping_add(1i64);
        }
        (
            st,
            crate::value::Value { word: cache.method_ctx.ret_val },
            crate::value::Value { word: cache.method_ctx.exc_val },
        )
    };
    cache.method_ctx.jit_sp = prev_jit_sp;
    cache.method_ctx.jit_fp = prev_jit_fp;
    cache.method_ctx.host_sp = prev_host_sp;
    cache.method_ctx.nodes_stk = prev_nodes_stk;
    cache.method_ctx.steps_left = prev_steps_left;
    cache.method_ctx.steps_initial = prev_steps_init;
    cache.method_ctx.depth = prev_depth;
    cache.method_ctx.status = prev_status;
    cache.method_ctx.exc_val = prev_exc;
    cache.aot_steps_left = prev_aot_left;
    cache.aot_steps_used = prev_aot_used;
    cache.aot_status = prev_aot_status;
    cache.aot_exc = prev_aot_exc;
    return (final_status, final_val, final_exc, total_steps);
}

pub fn method_ensure_typeof_strings(cache: &mut crate::jit::Cache, h: &mut crate::source_vm::Heap) {
    
    if ((cache.method_str_reclaims == h.reclaims) && (cache.method_realm == h.identity)) {
        return;
    }
    let mut s_und: crate::value::Value = { let _a0 = crate::value::js_undefined(); crate::realm::type_name(h, _a0) };
    let mut s_obj: crate::value::Value = { let _a1 = crate::value::js_null(); crate::realm::type_name(h, _a1) };
    let mut s_bol: crate::value::Value = { let _a2 = crate::value::boolean(true); crate::realm::type_name(h, _a2) };
    let mut s_num: crate::value::Value = { let _a3 = crate::value::number(0.0f64); crate::realm::type_name(h, _a3) };
    let mut s_str: crate::value::Value = crate::realm::type_name(h, s_und);
    let mut s_sym: crate::value::Value = { let _a4 = crate::value::symbol_value(0i64); crate::realm::type_name(h, _a4) };
    let mut s_big: crate::value::Value = crate::source_vm::key_named(h, b"bigint" as &[u8]);
    let mut s_fun: crate::value::Value = crate::source_vm::key_named(h, b"function" as &[u8]);
    if (h.fault != crate::source_vm::Fault::None) {
        return;
    }
    cache.method_ctx.str_undefined = s_und.word;
    cache.method_ctx.str_object = s_obj.word;
    cache.method_ctx.str_boolean = s_bol.word;
    cache.method_ctx.str_number = s_num.word;
    cache.method_ctx.str_string = s_str.word;
    cache.method_ctx.str_symbol = s_sym.word;
    cache.method_ctx.str_bigint = s_big.word;
    cache.method_ctx.str_function = s_fun.word;
    cache.method_str_reclaims = h.reclaims;
}

#[inline(always)]
pub fn method_sync_fast(c: &mut crate::jit::Cache, job: &mut crate::source_vm::Job<'_>, force_full: bool) {
    
    c.method_ctx.strings_len = ((job.heap.strings).len() as i64);
    let mut cur_lex_sig: u64 = if !(crate::value::is_object(job.lexicals)) {
        0u64
    } else { ((((crate::value::id(job.lexicals)) as u64)).wrapping_shl((32i64) as u32) | ((crate::source_vm::key_count({ let _a0 = ((crate::value::id(job.lexicals)) as i64); crate::source_vm::node(&*(job.heap), _a0) })) as u64)) };
    let mut cell_w: i64 = crate::gs_std_std::max__i64(job.protected_nodes, job.owned_nodes);
    c.method_ctx.cell_min_writable = if (((job.foreign).len() as i64) == 0i64) {
        cell_w
    } else { 9223372036854775807i64 };
    let mut base_w: i64 = crate::gs_std_std::max__i64(cell_w, job.heap.resolution.completed_end);
    let mut cur_minw: i64 = if (((job.foreign).len() as i64) == 0i64) {
        base_w
    } else { 9223372036854775807i64 };
    let mut need_full: bool = (((((force_full || !(c.method_sync_valid)) || (job.heap.resolution.proto_epoch != c.method_sync_epoch)) || ((((((((job.heap.resolution.completed_end ^ c.method_sync_comp) | (((job.heap.code.functions).len() as i64) ^ c.method_sync_nf)) | (((job.heap.intrinsics).len() as i64) ^ c.method_sync_intr)) | (((job.heap.constants).len() as i64) ^ c.method_sync_consts)) | (job.heap.reclaims ^ c.method_sync_reclaims)) | (((job.heap.proto_watch).len() as i64) ^ c.method_sync_pwatch)) | (cur_minw ^ c.method_sync_minw)) != 0i64)) || (cur_lex_sig != c.method_sync_lex_sig)) || (c.method_sync_zero_base && (((((c.method_ctx.properties_base == 0u64) && (((job.heap.properties).len() as i64) > 0i64)) || ((c.method_ctx.narrow_base == 0u64) && (((job.heap.latin1).len() as i64) > 0i64))) || ((c.method_ctx.strings_base == 0u64) && (((job.heap.strings).len() as i64) > 0i64))) || ((c.method_ctx.proto_watch_base == 0u64) && (((job.heap.proto_watch).len() as i64) > 0i64)))));
    if need_full {
        method_sync_ctx(c, job);
    } else {
        if (c.method_ctx.clean_indices == 0u64) {
            c.method_ctx.clean_indices = if crate::source_vm::clean_indices(job.heap) {
                1u64
            } else { 0u64 };
        } else if crate::value::is_object(job.heap.global) {
            let ap: crate::source_vm::Node = *({ let _a1 = crate::realm::array_prototype_row(); crate::source_vm::node(&*(job.heap), _a1) });
            let op: crate::source_vm::Node = *({ let _a2 = crate::realm::object_prototype_row(); crate::source_vm::node(&*(job.heap), _a2) });
            if ((((ap.length != 0u32) || (crate::source_vm::shape_id(&op) != job.heap.clean_object_shape)) || (crate::source_vm::run_count(&op) != 0u32)) || crate::source_vm::initialized(&op)) {
                c.method_ctx.clean_indices = if crate::source_vm::clean_indices(job.heap) {
                    1u64
                } else { 0u64 };
            }
        }
        if (((job.heap.omitted != c.method_sync_omit) || job.heap.reclaim) || (job.heap.fault != crate::source_vm::Fault::None)) {
            c.method_sync_omit = job.heap.omitted;
        }
        // Always refresh ArenaVec base pointers and cap-clamped bump limits in case any
        // ArenaVec grew and relocated during a direct yield call.
        c.method_ctx.nodes_base = job.heap.nodes.as_ptr() as u64;
        c.method_ctx.values_base = job.heap.values.as_ptr() as u64;
        c.method_ctx.constants_base = job.heap.constants.as_ptr() as u64;
        c.method_ctx.ic_base = c.method_ics.as_ptr() as u64;
        c.method_ctx.fn_table_base = c.method_fn_ptrs.as_ptr() as u64;
        c.method_ctx.hot_base = c.method_hot.as_ptr() as u64;
        c.method_ctx.intrinsics_base = job.heap.intrinsics.as_ptr() as u64;
        c.method_ctx.properties_base = job.heap.properties.as_ptr() as u64;
        c.method_ctx.strings_base = job.heap.strings.as_ptr() as u64;
        c.method_ctx.narrow_base = job.heap.latin1.as_ptr() as u64;
        c.method_ctx.proto_watch_base = job.heap.proto_watch.as_ptr() as u64;
        let n_cap: i64 = job.heap.nodes.cap() as i64;
        let n_lim: i64 = crate::gs_std_std::min__i64(n_cap, ((job.heap.image.nodes).wrapping_add(job.heap.limits.nodes)).wrapping_sub(job.heap.slack.nodes));
        c.method_ctx.nodes_bump_limit = if (((job.heap.fault == crate::source_vm::Fault::None) && !(job.heap.reclaim)) && (n_lim > 0i64)) {
            n_lim
        } else { 0i64 };
        let v_cap: i64 = job.heap.values.cap() as i64;
        let v_lim: i64 = crate::gs_std_std::min__i64(v_cap, (((job.heap.image.values).wrapping_add(job.heap.limits.values)).wrapping_sub(job.heap.slack.values)).wrapping_sub((job.heap.omitted).wrapping_sub(job.heap.image.omitted)));
        c.method_ctx.values_bump_limit = if (((job.heap.fault == crate::source_vm::Fault::None) && !(job.heap.reclaim)) && (v_lim > 0i64)) {
            v_lim
        } else { 0i64 };
    }
}

pub fn method_sync_ctx(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>) {
    let mut nb: u64 = 0u64;
    let mut nh: u64 = 0u64;
    let mut ns: u64 = 0u64;
    let mut nodes_ok: bool = method_bind_nodes(&mut owner.heap.nodes, 48i64, &mut nb, &mut nh, &mut ns);
    cache.method_ctx.nodes_base = nb;
    cache.method_ctx.nodes_hdr = nh;
    // NOTE: do NOT overwrite cache.method_ctx.nodes_stk (holds active MethodDirectFrame*).
    let mut n_lim: i64 = crate::gs_std_std::min__i64(owner.heap.nodes.cap() as i64, ((owner.heap.image.nodes).wrapping_add(owner.heap.limits.nodes)).wrapping_sub(owner.heap.slack.nodes));
    cache.method_ctx.nodes_bump_limit = if (((nodes_ok && (owner.heap.fault == crate::source_vm::Fault::None)) && !(owner.heap.reclaim)) && (n_lim > 0i64)) {
        n_lim
    } else { 0i64 };
    let mut vb: u64 = 0u64;
    let mut vh: u64 = 0u64;
    let mut vs: u64 = 0u64;
    let mut vals_ok: bool = method_bind_values(&mut owner.heap.values, 8i64, &mut vb, &mut vh, &mut vs);
    cache.method_ctx.values_base = vb;
    cache.method_ctx.values_hdr = vh;
    // NOTE: do NOT overwrite cache.method_ctx.values_stk (holds bbp_method_direct_yield fn ptr).
    let mut v_lim: i64 = crate::gs_std_std::min__i64(owner.heap.values.cap() as i64, (((owner.heap.image.values).wrapping_add(owner.heap.limits.values)).wrapping_sub(owner.heap.slack.values)).wrapping_sub((owner.heap.omitted).wrapping_sub(owner.heap.image.omitted)));
    cache.method_ctx.values_bump_limit = if (((vals_ok && (owner.heap.fault == crate::source_vm::Fault::None)) && !(owner.heap.reclaim)) && (v_lim > 0i64)) {
        v_lim
    } else { 0i64 };
    cache.method_ctx.constants_base = if (((owner.heap.constants).len() as i64) > 0i64) {
        method_ptr_u8(&bbp_rt::bytes_of(&(owner.heap.constants)[..])[(0i64) as usize])
    } else { 0u64 };
    cache.method_ctx.constants_len = ((owner.heap.constants).len() as i64);
    cache.method_ctx.ic_base = if (((cache.method_ics).len() as i64) > 0i64) {
        method_ptr_u8(&bbp_rt::bytes_of(&(cache.method_ics)[..])[(0i64) as usize])
    } else { 0u64 };
    let mut nf: i64 = ((owner.heap.code.functions).len() as i64);
    if (((cache.method_fn_ptrs).len() as i64) < nf) {
        (cache.method_fn_ptrs).resize_with_val((nf) as usize, 0u64);
        (cache.method_osr_ptrs).resize_with_val((nf) as usize, 0u64);
        (cache.method_hot).resize_with_val((nf) as usize, 0u16);
        cache.method_code_len = nf;
    }
    cache.method_ctx.fn_table_base = if (((cache.method_fn_ptrs).len() as i64) > 0i64) {
        method_ptr_u64(&cache.method_fn_ptrs[(0i64) as usize])
    } else { 0u64 };
    cache.method_ctx.fn_table_len = ((cache.method_fn_ptrs).len() as i64);
    cache.method_ctx.hot_base = if (((cache.method_hot).len() as i64) > 0i64) {
        method_ptr_u8(&bbp_rt::bytes_of(&(cache.method_hot)[..])[(0i64) as usize])
    } else { 0u64 };
    cache.method_ctx.intrinsics_base = if (((owner.heap.intrinsics).len() as i64) > 0i64) {
        method_ptr_u8(&bbp_rt::bytes_of(&(owner.heap.intrinsics)[..])[(0i64) as usize])
    } else { 0u64 };
    cache.method_ctx.intrinsics_len = ((owner.heap.intrinsics).len() as i64);
    cache.method_ctx.reclaims = ((((owner.heap.reclaims) as u32)) as u64);
    cache.method_ctx.proto_epoch = ((owner.heap.resolution.proto_epoch) as u64);
    cache.method_ctx.call_method = owner.heap.call_method.word;
    cache.method_ctx.global_id = if crate::value::is_object(owner.heap.global) {
        ((crate::value::id(owner.heap.global)) as i64)
    } else { -1i64 };
    cache.method_ctx.lexicals_sig = if !(crate::value::is_object(owner.lexicals)) {
        0u64
    } else { ((((crate::value::id(owner.lexicals)) as u64)).wrapping_shl((32i64) as u32) | ((crate::source_vm::key_count({ let _a0 = ((crate::value::id(owner.lexicals)) as i64); crate::source_vm::node(&*(owner.heap), _a0) })) as u64)) };
    cache.method_ctx.properties_base = if (((owner.heap.properties).len() as i64) > 0i64) {
        method_ptr_u8(&bbp_rt::bytes_of(&(owner.heap.properties)[..])[(0i64) as usize])
    } else { 0u64 };
    cache.method_ctx.strings_base = if (((owner.heap.strings).len() as i64) > 0i64) {
        method_ptr_u8(&bbp_rt::bytes_of(&(owner.heap.strings)[..])[(0i64) as usize])
    } else { 0u64 };
    cache.method_ctx.strings_len = ((owner.heap.strings).len() as i64);
    cache.method_ctx.narrow_base = if (((owner.heap.latin1).len() as i64) > 0i64) {
        method_ptr_u8(&owner.heap.latin1[(0i64) as usize])
    } else { 0u64 };
    cache.method_ctx.clean_indices = if crate::source_vm::clean_indices(owner.heap) {
        1u64
    } else { 0u64 };
    let mut cell_w: i64 = crate::gs_std_std::max__i64(owner.protected_nodes, owner.owned_nodes);
    cache.method_ctx.cell_min_writable = if (((owner.foreign).len() as i64) == 0i64) {
        cell_w
    } else { 9223372036854775807i64 };
    let mut base_w: i64 = crate::gs_std_std::max__i64(cell_w, owner.heap.resolution.completed_end);
    cache.method_ctx.min_writable = if (((owner.foreign).len() as i64) == 0i64) {
        base_w
    } else { 9223372036854775807i64 };
    cache.method_ctx.proto_watch_base = if (((owner.heap.proto_watch).len() as i64) > 0i64) {
        method_ptr_u64(&owner.heap.proto_watch[(0i64) as usize])
    } else { 0u64 };
    cache.method_ctx.proto_watch_bits = (((owner.heap.proto_watch).len() as i64)).wrapping_mul(64i64);
    cache.method_sync_valid = true;
    cache.method_sync_epoch = owner.heap.resolution.proto_epoch;
    cache.method_sync_comp = owner.heap.resolution.completed_end;
    cache.method_sync_nf = nf;
    cache.method_sync_intr = ((owner.heap.intrinsics).len() as i64);
    cache.method_sync_consts = ((owner.heap.constants).len() as i64);
    cache.method_sync_reclaims = owner.heap.reclaims;
    cache.method_sync_pwatch = ((owner.heap.proto_watch).len() as i64);
    cache.method_sync_omit = owner.heap.omitted;
    cache.method_sync_minw = cache.method_ctx.min_writable;
    cache.method_sync_lex_sig = cache.method_ctx.lexicals_sig;
    cache.method_sync_nodes_ok = (cache.method_ctx.nodes_bump_limit > 0i64);
    cache.method_sync_vals_ok = (cache.method_ctx.values_bump_limit > 0i64);
    cache.method_sync_zero_base = ((((cache.method_ctx.properties_base == 0u64) || (cache.method_ctx.narrow_base == 0u64)) || (cache.method_ctx.strings_base == 0u64)) || (cache.method_ctx.proto_watch_base == 0u64));
}

pub fn method_populate_get_ic(cache: &mut crate::jit::Cache, h: &crate::source_vm::Heap, ic_id: i64, site_pc: i64, mut receiver: crate::value::Value, mut name: crate::value::Value) {
    
    if ((((ic_id < 0i64) || (ic_id >= ((cache.method_ics).len() as i64))) || (((h.field_cache).len() as i64) == 0i64)) || !(crate::value::is_string(name))) {
        return;
    }
    let mut gen_: u32 = ((h.reclaims) as u32);
    if !(crate::value::is_object(receiver)) {
        if crate::value::is_string(receiver) {
            let fc: crate::property_cache::FieldSite = *(&h.field_cache[(crate::property_cache::field_index(site_pc, 1398034944u32)) as usize]);
            if (fc.site != ((site_pc) as u32)) {
                return;
            }
            if (fc.mode == 5u8) {
                { let _a0 = crate::jit_method::MethodIC { val: 0u64, shape: 0u32, aux: 0u32, aux2: 0u32, reclaim: gen_, mode: 17u8, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: 0u32, }; method_store_get_ic(cache, ic_id, gen_, _a0) };
            } else if (fc.mode == 6u8) {
                { let _a1 = crate::jit_method::MethodIC { val: fc.value.word, shape: 0u32, aux: 0u32, aux2: fc.aux2, reclaim: gen_, mode: 16u8, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: 0u32, }; method_store_get_ic(cache, ic_id, gen_, _a1) };
            }
            return;
        }
        if (crate::value::is_number(receiver) || crate::value::is_bool(receiver)) {
            let mut tag: u32 = if crate::value::is_number(receiver) {
                1u32
            } else { 2u32 };
            let fc: crate::property_cache::FieldSite = *(&h.field_cache[(crate::property_cache::field_index(site_pc, (1347569920u32 | tag))) as usize]);
            if (((fc.site == ((site_pc) as u32)) && (fc.mode == 7u8)) && (fc.shape == tag)) {
                { let _a2 = crate::jit_method::MethodIC { val: fc.value.word, shape: 0u32, aux: 0u32, aux2: fc.aux2, reclaim: gen_, mode: if crate::value::is_number(receiver) {
                    14u8
                } else { 15u8 }, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: 0u32, }; method_store_get_ic(cache, ic_id, gen_, _a2) };
            }
        }
        return;
    }
    let mut o: u32 = crate::value::id(receiver);
    let rec: crate::source_vm::Node = *(crate::source_vm::node(h, ((o) as i64)));
    if (rec.kind == 24i8) {
        return;
    }
    let mut is_lazy_prop: bool = ((rec.kind == 2i8) && ((method_str_eq(h, name, b"length" as &[u8]) || method_str_eq(h, name, b"name" as &[u8])) || method_str_eq(h, name, b"prototype" as &[u8])));
    if (is_lazy_prop && crate::source_vm::lazy_function(h, ((o) as i64))) {
        return;
    }
    let fc: crate::property_cache::FieldSite = *(&h.field_cache[(crate::property_cache::field_index(site_pc, crate::property_cache::field_family(&rec, name, false))) as usize]);
    if ((fc.site != ((site_pc) as u32)) || (fc.kind != rec.kind)) {
        return;
    }
    if (fc.mode == 4u8) {
        { let _a3 = crate::jit_method::MethodIC { val: 0u64, shape: 0u32, aux: 0u32, aux2: 0u32, reclaim: gen_, mode: 7u8, kind: 1i8, parent: 0u8, pad0: 0u8, pad1: 0u32, }; method_store_get_ic(cache, ic_id, gen_, _a3) };
        return;
    }
    if crate::source_vm::indexed(&rec) {
        return;
    }
    if crate::source_vm::initialized(&rec) {
        if ((fc.mode == 2u8) && (fc.aux < crate::source_vm::key_count(&rec))) {
            let mut entry: crate::source_vm::Property = { let _a4 = ((fc.aux) as i64); crate::source_vm::dict_at(h, ((o) as i64), _a4) };
            if (crate::value::is_string(entry.key) && !(crate::value::is_accessor(entry.value))) {
                { let _a5 = crate::jit_method::MethodIC { val: entry.key.word, shape: 0u32, aux: fc.aux, aux2: 0u32, reclaim: gen_, mode: 13u8, kind: fc.kind, parent: 0u8, pad0: 0u8, pad1: 0u32, }; method_store_get_ic(cache, ic_id, gen_, _a5) };
            }
        }
        return;
    }
    if (fc.mode == 1u8) {
        let mut local: i64 = crate::source_vm::inline_slots__cref_Node(&rec);
        let mut slot: i64 = ((fc.aux) as i64);
        let mut mode: u8 = 5u8;
        let mut aux: u32 = 0u32;
        if ((slot >= 0i64) && (slot < local)) {
            if ((slot == 0i64) && (rec.kind != 34i8)) {
                mode = 1u8;
            } else if ((slot == 1i64) || ((slot == 0i64) && (rec.kind == 34i8))) {
                mode = 2u8;
            } else if (slot == 2i64) {
                mode = 3u8;
            } else {
                mode = 4u8;
            }
        } else {
            aux = (((slot).wrapping_sub(local)) as u32);
        }
        { let _a6 = crate::jit_method::MethodIC { val: 0u64, shape: fc.shape, aux: aux, aux2: 0u32, reclaim: gen_, mode: mode, kind: fc.kind, parent: 0u8, pad0: 0u8, pad1: 0u32, }; method_store_get_ic(cache, ic_id, gen_, _a6) };
        return;
    }
    if ((fc.mode == 3u8) && !(is_lazy_prop)) {
        let mut pbits: u8 = (rec.flags & 48u8);
        if (pbits == 48u8) {
            return;
        }
        let mut prow: u32 = if (pbits == 32u8) {
            rec.link
        } else { 0u32 };
        { let _a7 = crate::jit_method::MethodIC { val: fc.value.word, shape: fc.shape, aux: prow, aux2: fc.aux2, reclaim: gen_, mode: 6u8, kind: fc.kind, parent: pbits, pad0: 0u8, pad1: 0u32, }; method_store_get_ic(cache, ic_id, gen_, _a7) };
    }
}

#[inline(always)]
pub fn method_store_get_ic(c: &mut crate::jit::Cache, ic_id: i64, gen_: u32, mut entry: crate::jit_method::MethodIC) {
    let mut prev: crate::jit_method::MethodIC = c.method_ics[(ic_id) as usize];
    if (((((ic_id).wrapping_add(1i64) < ((c.method_ics).len() as i64)) && (prev.reclaim == gen_)) && (prev.mode != 0u8)) && !((((((prev.mode == entry.mode) && (prev.shape == entry.shape)) && (prev.kind == entry.kind)) && (prev.aux == entry.aux)) && (prev.val == entry.val)))) {
        { let _ix0 = ((ic_id).wrapping_add(1i64)) as usize; let _rhs1 = prev; c.method_ics[_ix0] = _rhs1; }
    }
    c.method_ics[(ic_id) as usize] = entry;
}

pub fn method_str_eq(h: &crate::source_vm::Heap, mut v: crate::value::Value, text: &[u8]) -> bool {
    if !(crate::value::is_string(v)) {
        return false;
    }
    let mut s: crate::source_vm::Str = { let _a0 = ((crate::value::sid(v)) as i64); crate::source_vm::header(h, _a0) };
    if (((s.len) as i64) != ((text).len() as i64)) {
        return false;
    }
    for j in 0i64..(((text).len() as i64)) {
        if (crate::source_vm::unit(h, v, j) != ((bbp_rt::idx_nobc(&(text)[..], (j) as usize)) as u16)) {
            return false;
        }
    }
    return true;
}

pub fn method_populate_set_ic(cache: &mut crate::jit::Cache, h: &crate::source_vm::Heap, ic_id: i64, site_pc: i64, mut obj: crate::value::Value) {
    
    if ((((ic_id < 0i64) || (ic_id >= ((cache.method_ics).len() as i64))) || !(crate::value::is_object(obj))) || (((h.field_cache).len() as i64) == 0i64)) {
        return;
    }
    let mut o: u32 = crate::value::id(obj);
    let rec: crate::source_vm::Node = *(crate::source_vm::node(h, ((o) as i64)));
    if (((rec.kind != 0i8) || crate::source_vm::initialized(&rec)) || crate::source_vm::indexed(&rec)) {
        return;
    }
    let fc: crate::property_cache::FieldSite = *(&h.field_cache[(crate::property_cache::field_index(site_pc, crate::source_vm::shape_id(&rec))) as usize]);
    if (((fc.site != ((site_pc) as u32)) || (fc.mode != 9u8)) || (fc.shape != crate::source_vm::shape_id(&rec))) {
        return;
    }
    let mut local: i64 = crate::source_vm::inline_slots__cref_Node(&rec);
    let mut slot: i64 = ((fc.aux) as i64);
    let mut mode: u8 = 12u8;
    let mut aux: u32 = 0u32;
    if ((slot >= 0i64) && (slot < local)) {
        if (slot == 0i64) {
            mode = 8u8;
        } else if (slot == 1i64) {
            mode = 9u8;
        } else if (slot == 2i64) {
            mode = 10u8;
        } else {
            mode = 11u8;
        }
    } else {
        aux = (((slot).wrapping_sub(local)) as u32);
    }
    { let _ix0 = (ic_id) as usize; let _rhs1 = crate::jit_method::MethodIC { val: 0u64, shape: fc.shape, aux: aux, aux2: 0u32, reclaim: ((h.reclaims) as u32), mode: mode, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: 0u32, }; cache.method_ics[_ix0] = _rhs1; }
}

pub fn method_populate_global_ic(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, ic_id: i64, site_pc: i64, mut name: crate::value::Value) {
    
    
    
    if (((ic_id < 0i64) || (ic_id >= ((cache.method_ics).len() as i64))) || !(crate::value::is_string(name))) {
        return;
    }
    let mut lex_id: u32 = 0u32;
    let mut lex_cnt: u32 = 0u32;
    if crate::value::is_object(owner.lexicals) {
        lex_id = crate::value::id(owner.lexicals);
        lex_cnt = crate::source_vm::key_count(crate::source_vm::node(&*(owner.heap), ((lex_id) as i64)));
        let mut canonical: crate::value::Value = crate::source_vm::intern(owner.heap, name);
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut lex: crate::source_vm::Own = crate::source_vm::lexical_entry(owner, canonical);
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if lex.found {
            if { let _a0 = lex.value; crate::source_vm::global_cell(&*(owner.heap), _a0) } {
                { let _ix1 = (ic_id) as usize; let _rhs2 = crate::jit_method::MethodIC { val: lex.value.word, shape: 0u32, aux: 0u32, aux2: lex_cnt, reclaim: ((owner.heap.reclaims) as u32), mode: 18u8, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: lex_id, }; cache.method_ics[_ix1] = _rhs2; }
            }
            return;
        }
    }
    if ((((owner.heap.field_cache).len() as i64) == 0i64) || !(crate::value::is_object(owner.heap.global))) {
        return;
    }
    let mut go: u32 = crate::value::id(owner.heap.global);
    let g: crate::source_vm::Node = *(crate::source_vm::node(&*(owner.heap), ((go) as i64)));
    if ((g.kind != 0i8) || crate::source_vm::indexed(&g)) {
        return;
    }
    let fc: crate::property_cache::FieldSite = owner.heap.field_cache[(crate::property_cache::field_index(site_pc, crate::source_vm::shape_id(&g))) as usize];
    if ((fc.site != ((site_pc) as u32)) || fc.absent) {
        return;
    }
    if crate::source_vm::initialized(&g) {
        if ((fc.mode == 2u8) && (fc.aux < crate::source_vm::key_count(&g))) {
            let mut entry: crate::source_vm::Property = { let _a3 = ((fc.aux) as i64); crate::source_vm::dict_at(&*(owner.heap), ((go) as i64), _a3) };
            if (crate::value::is_string(entry.key) && !(crate::value::is_accessor(entry.value))) {
                { let _ix4 = (ic_id) as usize; let _rhs5 = crate::jit_method::MethodIC { val: entry.key.word, shape: 0u32, aux: fc.aux, aux2: lex_cnt, reclaim: ((owner.heap.reclaims) as u32), mode: 13u8, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: lex_id, }; cache.method_ics[_ix4] = _rhs5; }
            }
        }
        return;
    }
    if (fc.mode != 1u8) {
        return;
    }
    let mut local: i64 = crate::source_vm::inline_slots__cref_Node(&g);
    let mut slot: i64 = ((fc.aux) as i64);
    let mut mode: u8 = 5u8;
    let mut aux: u32 = 0u32;
    if ((slot >= 0i64) && (slot < local)) {
        if (slot == 0i64) {
            mode = 1u8;
        } else if (slot == 1i64) {
            mode = 2u8;
        } else if (slot == 2i64) {
            mode = 3u8;
        } else {
            mode = 4u8;
        }
    } else {
        aux = (((slot).wrapping_sub(local)) as u32);
    }
    { let _ix6 = (ic_id) as usize; let _rhs7 = crate::jit_method::MethodIC { val: 0u64, shape: fc.shape, aux: aux, aux2: lex_cnt, reclaim: ((owner.heap.reclaims) as u32), mode: mode, kind: 0i8, parent: 0u8, pad0: 0u8, pad1: lex_id, }; cache.method_ics[_ix6] = _rhs7; }
}

pub fn method_run_form_op(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, op_id: i64, pop: i64, ops_ptr: u64) -> crate::value::Value {
    
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    for j in 0i64..(pop) {
        { let _pv0 = crate::value::Value { word: method_read_u64(ops_ptr, j), }; (owner.operands).push(_pv0) };
    }
    if ((((op_id == 5i64) || (op_id == 19i64)) || (op_id == 35i64)) || (op_id == 36i64)) {
        loop {
            let _dargs = bbp_rt::ArenaVec::from_slice(&(owner.operands)[(orig_ob) as usize..]);
            let mut demanded: bool = { let _a1 = (op_id == 36i64); crate::source_vm::demand_maps(owner, &_dargs[..], _a1) };
            if (owner.heap.fault != crate::source_vm::Fault::None) {
                crate::aot_runtime::aot_capture_fault(owner, cache);
                (owner.operands).truncate_checked((orig_ob) as usize);
                return crate::value::js_undefined();
            }
            if !(demanded) {
                break;
            }
            if !(crate::aot_runtime::aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
                return crate::value::js_undefined();
            }
        }
    }
    if ((op_id == 82i64) && owner.helpers_enabled) {
        let args = bbp_rt::ArenaVec::from_slice(&(owner.operands)[(orig_ob) as usize..]);
        if (((({ let _a2 = args[(0i64) as usize]; crate::source_vm::valid(owner.heap, _a2) } && crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize))) && ({ let _a3 = ((crate::value::id(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize))) as i64); crate::source_vm::node(&*(owner.heap), _a3) }.kind == 0i8)) && (crate::value::tag(args[(1i64) as usize]) <= 1i64)) && crate::value::is_string(args[(2i64) as usize])) {
            let (mut value, mut found) = { let _a4 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); let _a5 = args[(2i64) as usize]; crate::source_vm::own_property(owner.heap, _a4, _a5) };
            if ((!(found) && (owner.heap.fault == crate::source_vm::Fault::None)) && !(((bbp_rt::idx_nobc(&(args)[..], (0i64) as usize) == owner.root_receiver) || { let _a6 = ((crate::value::id(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize))) as i64); crate::source_vm::writable(&*(owner), _a6) }))) {
                { let _a7 = bbp_rt::idx_nobc(&(args)[..], (2i64) as usize); crate::source_vm::image_write(owner, _a7, b"" as &[u8]) };
            }
            if (!(found) && (owner.heap.fault == crate::source_vm::Fault::None)) {
                let mut dummy: crate::source_vm::Frame = if (((owner.frames).len() as i64) > 0i64) {
                    bbp_rt::idx_nobc(&(owner.frames)[..], ((((owner.frames).len() as i64)).wrapping_sub(1i64)) as usize)
                } else { crate::source_vm::Frame { function: -1i64, pc: -1i64, local_base: 0i64, operand_base: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::None, } };
                crate::source_vm::request_effect(owner, 9i64, &args[..], dummy);
                (owner.operands).truncate_checked((orig_ob) as usize);
                
                cache.aot_status = 3i64;
                cache.aot_deopts = (cache.aot_deopts).wrapping_add(1i64);
                return crate::value::js_undefined();
            }
            let _: crate::value::Value = value;
        }
    }
    let mut val: crate::value::Value = if crate::form_ops::job_form(op_id) {
        let _fargs = bbp_rt::ArenaVec::from_slice(&(owner.operands)[(orig_ob) as usize..]);
        crate::form_ops::job_form_op(owner, op_id, &_fargs[..])
    } else { crate::source_vm::form_op(owner.heap, op_id, &(owner.operands)[(orig_ob) as usize..]) };
    if (owner.heap.fault == crate::source_vm::Fault::HostEffect) {
        crate::source_vm::core_error(owner, op_id, orig_ob);
    }
    (owner.operands).truncate_checked((orig_ob) as usize);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        crate::aot_runtime::aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    return val;
}

pub fn method_run_literal_op(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, kind: i64, count: i64, ops_ptr: u64) -> crate::value::Value {
    
    
    let mut n: i64 = if (kind == 7i64) {
        (count).wrapping_mul(2i64)
    } else { count };
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    for j in 0i64..(n) {
        { let _pv0 = crate::value::Value { word: method_read_u64(ops_ptr, j), }; (owner.operands).push(_pv0) };
    }
    let mut val: crate::value::Value = if (kind == 32i64) {
        crate::form_ops::new_struct(owner.heap, &(owner.operands)[(orig_ob) as usize..])
    } else if ((count == 0i64) && (kind != 7i64)) {
        crate::source_vm::empty_literal(owner.heap, kind)
    } else { { let _a1 = (kind == 7i64); crate::source_vm::form_ordered(owner.heap, kind, &(owner.operands)[(orig_ob) as usize..], _a1) } };
    (owner.operands).truncate_checked((orig_ob) as usize);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        crate::aot_runtime::aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    return val;
}

pub fn method_deopt_walk(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, start_fp: u64) {
    
    
    
    let mut fp: u64 = start_fp;
    while (fp != 0u64) {
        let mut prev_fp: u64 = method_read_u64(fp, 0i64);
        let mut meta: u64 = method_read_u64(fp, 5i64);
        let mut fid: i64 = (((meta & 4294967295u64)) as i64);
        let mut argc: i64 = (((meta).wrapping_shr((32i64) as u32)) as i64);
        let mut callee: crate::value::Value = crate::value::Value { word: method_read_u64(fp, 6i64), };
        let mut receiver: crate::value::Value = crate::value::Value { word: method_read_u64(fp, 7i64), };
        let mut extra_ptr: u64 = method_read_u64(fp, 8i64);
        let mut safepoint: u64 = method_read_u64(fp, 9i64);
        let mut rel_pc: i64 = (((safepoint & 4294967295u64)) as i64);
        let mut op_depth: i64 = ((((safepoint).wrapping_shr((32i64) as u32) & 65535u64)) as i64);
        let mut h_ptr: u64 = method_read_u64(fp, 14i64);
        let mut h_cnt: i64 = ((method_read_u64(fp, 15i64)) as i64);
        let f: crate::source_vm::Function = *(&owner.heap.code.functions[(fid) as usize]);
        let mut locals_len: i64 = ((f.locals) as i64);
        let mut locals_ptr: u64 = (fp).wrapping_add(128u64);
        let mut ops_ptr: u64 = (locals_ptr).wrapping_add((((locals_len).wrapping_mul(8i64)) as u64));
        let mut ls: i64 = ((cache.aot_deopt_vals).len() as i64);
        for j in 0i64..(locals_len) {
            { let _pv0 = crate::value::Value { word: method_read_u64(locals_ptr, j), }; (cache.aot_deopt_vals).push(_pv0) };
        }
        let mut as_idx: i64 = ((cache.aot_deopt_vals).len() as i64);
        for j in 0i64..(argc) {
            let mut w: u64 = if (j < 4i64) {
                method_read_u64(fp, (10i64).wrapping_add(j))
            } else { method_read_u64(extra_ptr, (j).wrapping_sub(4i64)) };
            { let _pv1 = crate::value::Value { word: w, }; (cache.aot_deopt_vals).push(_pv1) };
        }
        let mut os: i64 = ((cache.aot_deopt_vals).len() as i64);
        for j in 0i64..(op_depth) {
            { let _pv2 = crate::value::Value { word: method_read_u64(ops_ptr, j), }; (cache.aot_deopt_vals).push(_pv2) };
        }
        let mut hs: i64 = ((cache.aot_deopt_handlers).len() as i64);
        if ((h_ptr != 0u64) && (h_cnt > 0i64)) {
            for j in 0i64..(h_cnt) {
                let mut base: i64 = (j).wrapping_mul(4i64);
                let mut k: i64 = ((method_read_u64(h_ptr, base)) as i64);
                let mut rpc: i64 = ((method_read_u64(h_ptr, (base).wrapping_add(1i64))) as i64);
                let mut od: i64 = ((method_read_u64(h_ptr, (base).wrapping_add(2i64))) as i64);
                let mut hv: crate::value::Value = crate::value::Value { word: method_read_u64(h_ptr, (base).wrapping_add(3i64)), };
                let mut kind: crate::source_vm::HandlerKind = if (k == 0i64) {
                    crate::source_vm::HandlerKind::Catch
                } else if (k == 1i64) {
                    crate::source_vm::HandlerKind::Finally
                } else if (k == 2i64) {
                    crate::source_vm::HandlerKind::Jump
                } else if (k == 3i64) {
                    crate::source_vm::HandlerKind::Return
                } else if (k == 5i64) {
                    crate::source_vm::HandlerKind::Normal
                } else { crate::source_vm::HandlerKind::Throw };
                { let _pv3 = crate::source_vm::Handler { frame: 0i64, pc: rpc, operands: od, locals: 0i64, kind: kind, value: hv, }; (cache.aot_deopt_handlers).push(_pv3) };
            }
        }
        { let _pv4 = crate::source_vm::AotDeoptFrame { fid: fid, rel_pc: rel_pc, callee: callee, receiver: receiver, argc: argc, locals_start: ls, locals_len: locals_len, args_start: as_idx, args_len: argc, ops_start: os, ops_len: op_depth, handlers_start: hs, handlers_len: h_cnt, }; (cache.aot_deopt_frames).push(_pv4) };
        fp = prev_fp;
    }
}

pub fn method_try_osr(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, top: i64, fid: i64, rel_pc: i64, allowance: i64, ran_in: i64, used_in: i64, left_in: i64) -> (bool, i64, i64, i64) {
    
    if (((!(cache.method_enabled) || !(cache.arm)) || (cache.aot_depth != 0i64)) || (cache.method_ctx.depth >= 96i64)) {
        return (false, ran_in, used_in, left_in);
    }
    
    
    if (owner.heap.reclaim || !(method_ensure_init(cache, owner.heap))) {
        return (false, ran_in, used_in, left_in);
    }
    if (((fid < 0i64) || (fid >= ((cache.method_fn_ptrs).len() as i64))) || (rel_pc < 0i64)) {
        return (false, ran_in, used_in, left_in);
    }
    let mut ptr: u64 = bbp_rt::idx_nobc(&(cache.method_fn_ptrs)[..], (fid) as usize);
    if (ptr == 1u64) {
        return (false, ran_in, used_in, left_in);
    }
    let mut cnt: u16 = cache.method_hot[(fid) as usize];
    if (cnt < 2048u16) {
        { let _ix0 = (fid) as usize; let _rhs1 = (cnt).wrapping_add(1u16); cache.method_hot[_ix0] = _rhs1; }
    }
    if (cnt < 1024u16) {
        return (false, ran_in, used_in, left_in);
    }
    if (ptr == 0u64) {
        ptr = method_compile_fn(cache, owner, fid);
        if (ptr < 4096u64) {
            return (false, ran_in, used_in, left_in);
        }
    }
    let mut osr_ptr: u64 = cache.method_osr_ptrs[(fid) as usize];
    if (osr_ptr < 4096u64) {
        return (false, ran_in, used_in, left_in);
    }
    let stack_lim: u64 = bbp_rt::externs::bbp_jit_stack_limit();
    if (bbp_rt::externs::bbp_jit_current_sp() <= (stack_lim).wrapping_add(32768u64)) {
        return (false, ran_in, used_in, left_in);
    }
    let mut used: i64 = used_in;
    if (ran_in != 0i64) {
        owner.steps = (owner.steps).wrapping_add(ran_in);
        owner.heap.work = (owner.heap.work).wrapping_add(ran_in);
        used = (used).wrapping_add(ran_in);
    }
    let mut left: i64 = crate::source_vm::fuel(&*(owner), allowance, used);
    if (left <= 0i64) {
        return (false, 0i64, used, left);
    }
    let mut fr: crate::source_vm::Frame = owner.frames[(top) as usize];
    let f: crate::source_vm::Function = *(&owner.heap.code.functions[(fid) as usize]);
    let mut argc: i64 = fr.argument_count;
    let mut arg_start: i64 = (fr.local_base).wrapping_add(((f.locals) as i64));
    let mut mark: i64 = ((cache.aot_args).len() as i64);
    for j in (4i64)..(argc) {
        { let _pv2 = owner.locals[((arg_start).wrapping_add(j)) as usize]; (cache.aot_args).push(_pv2) };
    }
    let mut extra_ptr: u64 = if (argc > 4i64) {
        method_ptr_u8(&bbp_rt::bytes_of(&(cache.aot_args)[..])[((mark).wrapping_mul(8i64)) as usize])
    } else { 0u64 };
    let mut locals_ptr: u64 = if ((((f.locals) as i64)).wrapping_add(argc) > 0i64) {
        method_ptr_u8(&bbp_rt::bytes_of(&(owner.locals)[..])[((fr.local_base).wrapping_mul(8i64)) as usize])
    } else { 0u64 };
    let (mut st, mut res, mut exc, mut steps) = { let _a3 = fr.callee; let _a4 = fr.receiver; let _a5 = crate::value::Value { word: locals_ptr, }; let _a6 = crate::value::Value { word: ((rel_pc) as u64), }; let _a7 = crate::value::js_undefined(); let _a8 = crate::value::js_undefined(); method_run_loop(cache, owner, loops, osr_ptr, _a3, _a4, argc, _a5, _a6, _a7, _a8, extra_ptr, left) };
    (cache.aot_args).truncate_checked((mark) as usize);
    if (st < 0i64) {
        return (false, 0i64, used, crate::source_vm::fuel(&*(owner), allowance, used));
    }
    owner.steps = (owner.steps).wrapping_add(steps);
    owner.heap.work = (owner.heap.work).wrapping_add(steps);
    used = (used).wrapping_add(steps);
    (owner.frames).pop_checked();
    { let _rn9 = (fr.local_base) as usize; (owner.locals).truncate_checked(_rn9) };
    { let _rn10 = (fr.operand_base) as usize; (owner.operands).truncate_checked(_rn10) };
    if (st == 0i64) {
        crate::source_vm::deliver(owner, res);
        return (true, 0i64, used, crate::source_vm::fuel(&*(owner), allowance, used));
    }
    if (st == 3i64) {
        crate::aot_runtime::aot_finish_deopt(owner, cache);
        return (true, 0i64, used, crate::source_vm::fuel(&*(owner), allowance, used));
    }
    if (st == 1i64) {
        crate::source_vm::raise(owner, exc, fr);
        return (true, 0i64, used, crate::source_vm::fuel(&*(owner), allowance, used));
    }
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        { let _a11 = owner.heap.fault; crate::source_vm::fail(owner, _a11, fr) };
    }
    return (true, 0i64, used, crate::source_vm::fuel(&*(owner), allowance, used));
}

pub fn method_try_call(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, top: i64, pc: i64, mut target: crate::value::Value, mut receiver: crate::value::Value, first: i64, base: i64, allowance: i64, ran_in: i64, used_in: i64, left_in: i64) -> (bool, i64, i64, i64) {
    
    if (((!(cache.method_enabled) || !(cache.arm)) || (cache.aot_depth != 0i64)) || (cache.method_ctx.depth >= 96i64)) {
        return (false, ran_in, used_in, left_in);
    }
    
    
    if owner.heap.reclaim {
        return (false, ran_in, used_in, left_in);
    }
    let mut fid: i64 = (({ let _a0 = ((crate::value::id(target)) as i64); crate::source_vm::node(&*(owner.heap), _a0) }.function) as i64);
    let mut code_ptr: u64 = method_prepare_fn(cache, owner, fid);
    if (code_ptr == 0u64) {
        return (false, ran_in, used_in, left_in);
    }
    let stack_lim: u64 = bbp_rt::externs::bbp_jit_stack_limit();
    if (bbp_rt::externs::bbp_jit_current_sp() <= (stack_lim).wrapping_add(32768u64)) {
        return (false, ran_in, used_in, left_in);
    }
    let mut used: i64 = used_in;
    if (ran_in != 0i64) {
        owner.steps = (owner.steps).wrapping_add(ran_in);
        owner.heap.work = (owner.heap.work).wrapping_add(ran_in);
        used = (used).wrapping_add(ran_in);
    }
    let mut left: i64 = crate::source_vm::fuel(&*(owner), allowance, used);
    if (left <= 0i64) {
        return (false, 0i64, used, left);
    }
    let mut argc: i64 = (((owner.operands).len() as i64)).wrapping_sub(first);
    let mut a0: crate::value::Value = if (argc > 0i64) {
        owner.operands[(first) as usize]
    } else { crate::value::js_undefined() };
    let mut a1: crate::value::Value = if (argc > 1i64) {
        owner.operands[((first).wrapping_add(1i64)) as usize]
    } else { crate::value::js_undefined() };
    let mut a2: crate::value::Value = if (argc > 2i64) {
        owner.operands[((first).wrapping_add(2i64)) as usize]
    } else { crate::value::js_undefined() };
    let mut a3: crate::value::Value = if (argc > 3i64) {
        owner.operands[((first).wrapping_add(3i64)) as usize]
    } else { crate::value::js_undefined() };
    let mut mark: i64 = ((cache.aot_args).len() as i64);
    for j in (4i64)..(argc) {
        { let _pv1 = owner.operands[((first).wrapping_add(j)) as usize]; (cache.aot_args).push(_pv1) };
    }
    let mut extra_ptr: u64 = if (argc > 4i64) {
        method_ptr_u8(&bbp_rt::bytes_of(&(cache.aot_args)[..])[((mark).wrapping_mul(8i64)) as usize])
    } else { 0u64 };
    (owner.operands).truncate_checked((base) as usize);
    owner.frames[(top) as usize].pc = pc;
    let (mut st, mut res, mut exc, mut steps) = method_run_loop(cache, owner, loops, code_ptr, target, receiver, argc, a0, a1, a2, a3, extra_ptr, left);
    (cache.aot_args).truncate_checked((mark) as usize);
    if (st < 0i64) {
        return (false, 0i64, used, crate::source_vm::fuel(&*(owner), allowance, used));
    }
    owner.steps = (owner.steps).wrapping_add(steps);
    owner.heap.work = (owner.heap.work).wrapping_add(steps);
    used = (used).wrapping_add(steps);
    if (st == 0i64) {
        (owner.operands).push(res);
        return (true, 0i64, used, crate::source_vm::fuel(&*(owner), allowance, used));
    }
    if (st == 3i64) {
        crate::aot_runtime::aot_finish_deopt(owner, cache);
        return (true, 0i64, used, crate::source_vm::fuel(&*(owner), allowance, used));
    }
    if (st == 1i64) {
        { let _a2 = owner.frames[(top) as usize]; crate::source_vm::raise(owner, exc, _a2) };
        return (true, 0i64, used, crate::source_vm::fuel(&*(owner), allowance, used));
    }
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        { let _a3 = owner.heap.fault; let _a4 = owner.frames[(top) as usize]; crate::source_vm::fail(owner, _a3, _a4) };
    }
    return (true, 0i64, used, crate::source_vm::fuel(&*(owner), allowance, used));
}

#[inline(always)]
pub fn method_stack_alloc(size: i64, page_size: i64) -> u64 { bbp_rt::externs::bbp_jit_stack_alloc(size, page_size) }

#[inline(always)]
pub fn method_write_chunk(chunk: u64, offset: i64, bytes: &u8, size: i64) -> bool { bbp_rt::externs::bbp_jit_write_chunk(chunk, offset, bytes, size) }

#[inline(always)]
pub fn method_alloc_chunk(size: i64) -> u64 { bbp_rt::externs::bbp_jit_alloc_chunk(size) }

#[inline(always)]
pub fn method_stack_free(base: u64, size: i64) { bbp_rt::externs::bbp_jit_stack_free(base, size) }

#[inline(always)]
pub fn method_yield_addr() -> u64 { bbp_rt::externs::bbp_jit_method_yield_addr() }

#[inline(always)]
pub fn method_ptr_u8(p: &u8) -> u64 { bbp_rt::externs::bbp_jit_ptr_u8(p) }

#[inline(always)]
pub fn method_bind_nodes(nodes: &mut bbp_rt::ArenaVec<crate::source_vm::Node>, elem_size: i64, out_base: &mut u64, out_hdr: &mut u64, out_stk: &mut u64) -> bool { bbp_rt::externs::bbp_jit_bind_rref(nodes, elem_size, out_base, out_hdr, out_stk) }

#[inline(always)]
pub fn method_bind_values(values: &mut bbp_rt::ArenaVec<crate::value::Value>, elem_size: i64, out_base: &mut u64, out_hdr: &mut u64, out_stk: &mut u64) -> bool { bbp_rt::externs::bbp_jit_bind_rref(values, elem_size, out_base, out_hdr, out_stk) }

#[inline(always)]
pub fn method_ptr_u64(p: &u64) -> u64 { bbp_rt::externs::bbp_jit_ptr_u64(p) }

#[inline(always)]
pub fn method_start_trampoline(ctx: &mut u64) -> i64 { bbp_rt::externs::bbp_jit_method_start(ctx) }

#[inline(always)]
pub fn method_read_u64(addr: u64, index: i64) -> u64 { bbp_rt::externs::bbp_jit_read_u64(addr, index) }

#[inline(always)]
pub fn method_resume_trampoline(ctx: &mut u64) -> i64 { bbp_rt::externs::bbp_jit_method_resume(ctx) }

