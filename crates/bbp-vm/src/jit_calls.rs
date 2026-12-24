// Emitted from crates/big-boy-pants-js/src/jit_calls.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const hot_call: i64 = 512i64;
pub const call_disabled: i64 = 65535i64;

#[inline(always)]
pub fn prepare_dispatch(c: &mut crate::jit::Cache, job: &crate::source_vm::Job<'_>, unlimited: bool) {
    
    let mut cached: bool = ((((job.heap.shape_sites_cache).len() as i64) == 4096i64) && (((job.heap.dictionary_sites).len() as i64) == 4096i64));
    if ((((c.realm != job.heap.identity) || (c.unlimited != unlimited)) || (c.cached != cached)) || (job.floor.strings < c.string_floor)) {
        if ((((c.functions).len() as i64) != 0i64) || (((c.fragments).len() as i64) != 0i64)) {
            crate::jit::drop_calls(c);
        }
        c.realm = job.heap.identity;
        c.unlimited = unlimited;
        c.cached = cached;
    }
    c.string_floor = job.floor.strings;
}

#[inline(always)]
pub fn call_jit_hot(cache: &mut crate::jit::Cache, job: &crate::source_vm::Job<'_>, fid: i64, argc: i64) -> bool {
    
    if (((!(cache.calls_enabled) || (argc > 6i64)) || (job.protected_nodes != 0i64)) || crate::value::is_object(job.root_receiver)) {
        return false;
    }
    if (((cache.route).len() as i64) == 0i64) {
        return true;
    }
    let mut index: i64 = (fid & 8191i64);
    let mut route: u16 = cache.route[(index) as usize];
    if (route == 65535u16) {
        return false;
    }
    if (route < 512u16) {
        cache.route[(index) as usize] = (cache.route[(index) as usize]).wrapping_add(1u16);
        return false;
    }
    return true;
}

pub fn run_prepared_call(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, top: i64, pc: i64, mut target: crate::value::Value, mut receiver: crate::value::Value, first: i64, base: i64, allowance: i64, ran_in: i64, used_in: i64) -> (bool, i64, i64, i64) {
    
    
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
    owner.frames[(top) as usize].pc = pc;
    let mut steps: i64 = prepared_call(cache, owner, target, receiver, first, base, left);
    if (steps > 0i64) {
        owner.steps = (owner.steps).wrapping_add(steps);
        owner.heap.work = (owner.heap.work).wrapping_add(steps);
        used = (used).wrapping_add(steps);
        left = crate::source_vm::fuel(&*(owner), allowance, used);
        return (true, 0i64, used, left);
    }
    return (false, 0i64, used, left);
}

pub fn prepared_call(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, mut target: crate::value::Value, mut receiver: crate::value::Value, first: i64, base: i64, left: i64) -> i64 {
    
    
    if (((!(cache.calls_enabled) || ((((owner.operands).len() as i64)).wrapping_sub(first) > 6i64)) || (owner.protected_nodes != 0i64)) || crate::value::is_object(owner.root_receiver)) {
        return 0i64;
    }
    
    let mut fid: i64 = crate::jit_calls_plan::closure(&*(owner.heap), target);
    if (fid < 0i64) {
        return 0i64;
    }
    if (((cache.route).len() as i64) == 0i64) {
        if (cache.call_spare < ((crate::jit::memory(&*(cache))).wrapping_add(16384i64)).wrapping_add(cache.page_size)) {
            return 0i64;
        }
        (cache.route).resize_with_val((8192i64) as usize, 0u16);
    }
    let mut index: i64 = (fid & 8191i64);
    let mut route: u16 = cache.route[(index) as usize];
    if (route == 65535u16) {
        return 0i64;
    }
    if (route < 512u16) {
        cache.route[(index) as usize] = (cache.route[(index) as usize]).wrapping_add(1u16);
        return 0i64;
    }
    if ((owner.frames[((((owner.frames).len() as i64)).wrapping_sub(1i64)) as usize].callee == target) && { let _a0 = (((owner.operands).len() as i64)).wrapping_sub(first); crate::recursive_calls::can_start_memo(&*(owner.heap), _a0) }) {
        return 0i64;
    }
    let mut page: i64 = ((((route) as i64)).wrapping_sub(512i64)).wrapping_sub(1i64);
    if (page < 0i64) {
        let _args = bbp_rt::SmallSlice::<_, 8>::from_slice(&(owner.operands)[(first) as usize..]);
        page = compile_call(cache, owner, fid, target, receiver, &_args[..]);
        if (page < 0i64) {
            cache.route[(index) as usize] = 65535u16;
            cache.call_rejected = (cache.call_rejected).wrapping_add(1i64);
            return 0i64;
        }
        { let _ix1 = (index) as usize; let _rhs2 = (((513i64).wrapping_add(page)) as u16); cache.route[_ix1] = _rhs2; }
    }
    let p: &mut crate::jit::CallPage = &mut cache.functions[(page) as usize];
    if (left < p.steps) {
        return 0i64;
    }
    if (((((((p.function != fid) || (p.argc != (((owner.operands).len() as i64)).wrapping_sub(first))) || (((owner.heap.constants).len() as i64) < p.constants)) || (((owner.heap.constants).len() as i64) == 0i64)) || (((owner.heap.values).len() as i64) == 0i64)) || ((((owner.frames).len() as i64)).wrapping_add(6i64) >= owner.heap.limits.frames)) || (((((owner.locals).len() as i64)).wrapping_add(((owner.operands).len() as i64))).wrapping_add(292i64) >= owner.heap.limits.stack)) {
        return 0i64;
    }
    let mut work: i64 = p.work;
    if (p.types.count != 0u8) {
        let mut extra_work: i64 = { let _a3 = owner.operands[(((first).wrapping_add(((p.types.input) as i64))).wrapping_sub(2i64)) as usize]; crate::jit_calls_plan::spelling_work(&*(owner.heap), _a3) };
        if (extra_work < 0i64) {
            return 0i64;
        }
        work = (work).wrapping_add((extra_work).wrapping_mul(((p.types.count) as i64)));
    }
    if (((owner.heap.limits.work).wrapping_sub(owner.heap.work) < (p.steps).wrapping_add(work)) || (p.dense && !(crate::source_vm::clean_indices(owner.heap)))) {
        return 0i64;
    }
    { let _ix4 = (0i64) as usize; let _rhs5 = target.word; cache.arguments[_ix4] = _rhs5; }
    { let _ix6 = (1i64) as usize; let _rhs7 = receiver.word; cache.arguments[_ix6] = _rhs7; }
    for i in 0i64..(p.argc) {
        { let _ix8 = ((i).wrapping_add(2i64)) as usize; let _rhs9 = owner.operands[((first).wrapping_add(i)) as usize].word; cache.arguments[_ix8] = _rhs9; }
    }
    if ({ let _a10 = p.address; let _a14 = ((owner.heap.nodes).len() as i64); let _a15 = ((owner.heap.values).len() as i64); enter_call(_a10, &mut cache.arguments[(0i64) as usize], &bbp_rt::bytes_of(&(owner.heap.nodes)[..])[0], &bbp_rt::bytes_of(&(owner.heap.values)[..])[0], &bbp_rt::bytes_of(&(owner.heap.constants)[..])[0], _a14, _a15) } == 0i64) {
        p.misses = (p.misses).wrapping_add(1i64);
        cache.call_misses = (cache.call_misses).wrapping_add(1i64);
        if ((p.misses >= 64i64) && (p.misses > p.hits)) {
            cache.route[(index) as usize] = 65535u16;
        }
        return 0i64;
    }
    let mut result: crate::value::Value = crate::value::Value { word: bbp_rt::idx_nobc(&(cache.arguments)[..], (0i64) as usize), };
    if cache.verify {
        { let _a16 = p.steps; verify_call(&*(owner.heap), target, receiver, &(owner.operands)[(first) as usize..], result, _a16, work) };
    }
    p.hits = (p.hits).wrapping_add(1i64);
    cache.call_hits = (cache.call_hits).wrapping_add(1i64);
    cache.call_steps = (cache.call_steps).wrapping_add(p.steps);
    cache.call_reads = (cache.call_reads).wrapping_add(p.reads);
    cache.call_inlined = (cache.call_inlined).wrapping_add(p.nested);
    owner.heap.work = (owner.heap.work).wrapping_add(work);
    (owner.operands).truncate_checked((base) as usize);
    (owner.operands).push(result);
    return p.steps;
}

pub fn compile_call(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, fid: i64, mut target: crate::value::Value, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> i64 {
    
    
    
    if (((cache.functions).len() as i64) >= 256i64) {
        return -1i64;
    }
    let mut p: crate::jit_calls_plan::Plan = crate::jit_calls_plan::Plan { types: crate::jit_calls_plan::TypeWork { input: 0u8, count: 0u8, }, variable_work: 0i64, rows: bbp_rt::InlineVec::new(), code: bbp_rt::InlineVec::new(), result: -1i64, cost: 0i64, work: 0i64, calls: 0i64, reads: 0i64, dense: false, required_strings: 0i64, cold_callee: -1i64, };
    let mut ok: bool = false;
    for _ in 0i64..(7i64) {
        p = crate::jit_calls_plan::Plan { types: crate::jit_calls_plan::TypeWork { input: 0u8, count: 0u8, }, variable_work: 0i64, rows: bbp_rt::InlineVec::new(), code: bbp_rt::InlineVec::new(), result: -1i64, cost: 0i64, work: 0i64, calls: 0i64, reads: 0i64, dense: false, required_strings: 0i64, cold_callee: -1i64, };
        ok = crate::jit_calls_plan::record(&mut p, &*(owner.heap), target, receiver, args);
        if (!(ok) && (p.cold_callee >= 0i64)) {
            if (owner.can_write_code && { let _a0 = p.cold_callee; crate::service_code::thaw(&mut owner.heap.code, _a0) }) {
                continue;
            }
        }
        break;
    }
    if ((!(ok) || (p.required_strings > cache.string_floor)) || (p.cost < 3i64)) {
        return -1i64;
    }
    let mut e: crate::jit_calls_emit::Emitter = crate::jit_calls_emit::Emitter { arm: cache.arm, bytes: bbp_rt::ArenaVec::new(), exits: bbp_rt::ArenaVec::new(), locals: 0i64, depth: 0i64, writes: bbp_rt::InlineVec::new(), uses: [0u16; 128i64 as usize], last_slot: -1i64, last_begin: -1i64, last_end: -1i64, };
    if !({ let _a1: crate::jit_calls_plan::Plan = *(&p); let _a2 = crate::gs_std_std::min__i64(cache.page_size, 4096i64); crate::jit_calls_emit::lower(&mut e, &_a1, _a2) }) {
        return -1i64;
    }
    let mut entry: crate::jit::CallPage = crate::jit::CallPage { address: 0u64, function: fid, argc: ((args).len() as i64), steps: p.cost, work: (p.work).wrapping_sub(p.variable_work), nested: (p.calls).wrapping_sub(1i64), reads: p.reads, constants: ((owner.heap.constants).len() as i64), dense: p.dense, types: p.types, hits: 0i64, misses: 0i64, };
    let mut remaining: i64 = ((cache.call_spare).wrapping_sub(crate::jit::memory(&*(cache)))).wrapping_sub(((bbp_rt::bytes_of(&([entry])[..])).len() as i64));
    if (remaining < 0i64) {
        return -1i64;
    }
    let mut address: u64 = 0u64;
    for &page in (cache.call_pages)[..].iter() {
        if ((page.size == ((e.bytes).len() as i64)) && (&(&(e.bytes)[..])[..] == &(&(cache.call_keys)[(page.start) as usize..((page.start).wrapping_add(page.size)) as usize])[..])) {
            address = page.address;
            cache.call_reused = (cache.call_reused).wrapping_add(1i64);
            break;
        }
    }
    if (address == 0u64) {
        if ((((cache.call_pages).len() as i64) >= 24i64) || ((cache.page_size).wrapping_add(((e.bytes).len() as i64)) > remaining)) {
            return -1i64;
        }
        address = { let _a4 = ((e.bytes).len() as i64); let _a5 = cache.page_size; crate::jit::publish(&e.bytes[(0i64) as usize], _a4, _a5) };
        if (address == 0u64) {
            cache.calls_enabled = false;
            return -1i64;
        }
        { let _pv6 = crate::jit::Page { address: address, start: ((cache.call_keys).len() as i64), size: ((e.bytes).len() as i64), }; (cache.call_pages).push(_pv6) };
        (cache.call_keys).append_slice(&(&(e.bytes)[..])[..]);
    }
    entry.address = address;
    (cache.functions).push(entry);
    cache.call_compiled = (cache.call_compiled).wrapping_add(1i64);
    return (((cache.functions).len() as i64)).wrapping_sub(1i64);
}

pub fn verify_call(heap_owner: &crate::source_vm::Heap, mut target: crate::value::Value, mut receiver: crate::value::Value, args: &[crate::value::Value], mut result: crate::value::Value, steps: i64, work: i64) {
    
    let mut p: crate::jit_calls_plan::Plan = crate::jit_calls_plan::Plan { types: crate::jit_calls_plan::TypeWork { input: 0u8, count: 0u8, }, variable_work: 0i64, rows: bbp_rt::InlineVec::new(), code: bbp_rt::InlineVec::new(), result: -1i64, cost: 0i64, work: 0i64, calls: 0i64, reads: 0i64, dense: false, required_strings: 0i64, cold_callee: -1i64, };
    if (((!(crate::jit_calls_plan::record(&mut p, heap_owner, target, receiver, args)) || (p.cost != steps)) || (p.work != work)) || (p.rows[(p.result) as usize].value != result)) {
        bbp_rt::goose_abort(&(b"native JavaScript call diverged from the bytecode path" as &[u8])[..]);
    }
}

#[inline(always)]
pub fn enter_call(address: u64, bank: &mut u64, nodes: &u8, values: &u8, constants: &u8, node_count: i64, value_count: i64) -> i64 { bbp_rt::externs::bbp_jit_call(address, bank, nodes, values, constants, node_count, value_count) }

