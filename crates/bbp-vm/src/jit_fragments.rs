// Emitted from crates/big-boy-pants-js/src/jit_fragments.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const fragment_sites: i64 = 16384i64;
pub const fragment_limit: i64 = 1280i64;
pub const fragment_warmup: i64 = 640i64;
pub const min_fragment_steps: i64 = 8i64;

#[inline(always)]
pub fn fragment_ready(cache: &mut crate::jit::Cache, pc: i64, room: i64) -> i64 {
    
    if (!(cache.fragments_enabled) || (room < 8i64)) {
        return -1i64;
    }
    let mut site: i64 = ((pc ^ (pc).wrapping_shr((14i64) as u32)) & 16383i64);
    if (((cache.sites).len() as i64) != 0i64) {
        let mut route: u16 = cache.sites[(site) as usize];
        if (route == 65535u16) {
            return -1i64;
        }
        if (route < 640u16) {
            { let _ix0 = (site) as usize; let _rhs1 = (route).wrapping_add(1u16); cache.sites[_ix0] = _rhs1; }
            return -1i64;
        }
    }
    return site;
}

pub fn invoke_fragment(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, top: i64, pc_in: i64, allowance: i64, ran_in: i64, used_in: i64, site: i64) -> (i64, i64, i64, i64) {
    
    
    let mut used: i64 = used_in;
    if (ran_in != 0i64) {
        owner.steps = (owner.steps).wrapping_add(ran_in);
        owner.heap.work = (owner.heap.work).wrapping_add(ran_in);
        used = (used).wrapping_add(ran_in);
    }
    let mut left: i64 = crate::source_vm::fuel(&*(owner), allowance, used);
    if (((left < 8i64) || (owner.protected_nodes != 0i64)) || crate::value::is_object(owner.root_receiver)) {
        return (pc_in, 0i64, used, left);
    }
    if (((cache.sites).len() as i64) == 0i64) {
        if (((crate::jit::memory(&*(cache))).wrapping_add(32768i64)).wrapping_add(cache.page_size) > cache.call_spare) {
            return (pc_in, 0i64, used, left);
        }
        (cache.sites).resize_with_val((16384i64) as usize, 0u16);
        return (pc_in, 0i64, used, left);
    }
    let fr: crate::source_vm::Frame = owner.frames[(top) as usize];
    
    if (!(crate::value::is_object(fr.callee)) || (((crate::value::id(fr.callee)) as i64) >= ((owner.heap.nodes).len() as i64))) {
        return (pc_in, 0i64, used, left);
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(fr.callee)) as i64); crate::source_vm::node(&*(owner.heap), _a0) });
    if ((n.kind != 2i8) || (((n.function) as i64) != fr.function)) {
        return (pc_in, 0i64, used, left);
    }
    let mut id: i64 = ((((cache.sites[(site) as usize]) as i64)).wrapping_sub(640i64)).wrapping_sub(1i64);
    if (id < 0i64) {
        id = compile_fragment(cache, owner, fr, pc_in);
        if (id < 0i64) {
            cache.sites[(site) as usize] = 65535u16;
            cache.fragment_rejected = (cache.fragment_rejected).wrapping_add(1i64);
            return (pc_in, 0i64, used, left);
        }
        { let _ix1 = (site) as usize; let _rhs2 = (((641i64).wrapping_add(id)) as u16); cache.sites[_ix1] = _rhs2; }
    }
    let mut primary: i64 = id;
    loop {
        let entry: crate::jit::Fragment = cache.fragments[(id) as usize];
        if (((((((((entry.pc != pc_in) || (entry.function != fr.function)) || (entry.steps > left)) || (((owner.heap.constants).len() as i64) < entry.constants)) || (((owner.heap.constants).len() as i64) == 0i64)) || (((owner.heap.values).len() as i64) == 0i64)) || ((((owner.operands).len() as i64)).wrapping_sub(fr.operand_base) != entry.depth)) || ((fr.local_base).wrapping_add(entry.locals) > ((owner.locals).len() as i64))) || (n.count < owner.heap.code.functions[(fr.function) as usize].captures)) {
            return (pc_in, 0i64, used, left);
        }
        if ((entry.nested > 0i64) && (((((owner.frames).len() as i64)).wrapping_add(6i64) >= owner.heap.limits.frames) || ((((((owner.operands).len() as i64)).wrapping_add(((owner.locals).len() as i64))).wrapping_add(256i64)).wrapping_add(36i64) >= owner.heap.limits.stack))) {
            return (pc_in, 0i64, used, left);
        }
        let mut work: i64 = entry.work;
        if (entry.types.count != 0u8) {
            let mut i: i64 = (((entry.types.input) as i64)).wrapping_sub(2i64);
            let mut v: crate::value::Value = if (i < entry.locals) {
                owner.locals[((fr.local_base).wrapping_add(i)) as usize]
            } else { owner.operands[(((fr.operand_base).wrapping_add(i)).wrapping_sub(entry.locals)) as usize] };
            let mut extra: i64 = crate::jit_calls_plan::spelling_work(&*(owner.heap), v);
            if (extra < 0i64) {
                return (pc_in, 0i64, used, left);
            }
            work = (work).wrapping_add((extra).wrapping_mul(((entry.types.count) as i64)));
        }
        if ((work > ((owner.heap.limits.work).wrapping_sub(owner.heap.work)).wrapping_sub(entry.steps)) || (entry.dense && !(crate::source_vm::clean_indices(owner.heap)))) {
            return (pc_in, 0i64, used, left);
        }
        { let _ix3 = (127i64) as usize; let _rhs4 = ((n.start) as u64); cache.arguments[_ix3] = _rhs4; }
        { let _ix5 = (0i64) as usize; let _rhs6 = fr.callee.word; cache.arguments[_ix5] = _rhs6; }
        { let _ix7 = (1i64) as usize; let _rhs8 = fr.receiver.word; cache.arguments[_ix7] = _rhs8; }
        let mut hit: bool = if cache.verify {
            verify_fragment(cache, owner, &fr, &entry, work)
        } else { run_fragment(cache, owner, &fr, &entry) };
        if !(hit) {
            cache.fragment_misses = (cache.fragment_misses).wrapping_add(1i64);
            if (id == primary) {
                if (entry.alternate >= 0i64) {
                    id = entry.alternate;
                    continue;
                }
                if (((entry.alternate == -1i64) && (entry.misses >= 63i64)) && ((entry.misses).wrapping_mul(4i64) >= entry.hits)) {
                    let mut other: i64 = compile_fragment(cache, owner, fr, pc_in);
                    { let _ix9 = (primary) as usize; let _rhs10 = if (other >= 0i64) {
                        other
                    } else { -2i64 }; cache.fragments[_ix9].alternate = _rhs10; }
                    if (other >= 0i64) {
                        id = other;
                        continue;
                    }
                }
            }
            let site_entry: &mut crate::jit::Fragment = &mut cache.fragments[(primary) as usize];
            site_entry.misses = (site_entry.misses).wrapping_add(1i64);
            if ((site_entry.misses >= 192i64) && (site_entry.misses > site_entry.hits)) {
                cache.sites[(site) as usize] = 65535u16;
            }
            return (pc_in, 0i64, used, left);
        }
        owner.heap.work = (owner.heap.work).wrapping_add(work);
        cache.fragment_nested = (cache.fragment_nested).wrapping_add(entry.nested);
        cache.fragments[(primary) as usize].hits = (cache.fragments[(primary) as usize].hits).wrapping_add(1i64);
        cache.fragment_hits = (cache.fragment_hits).wrapping_add(1i64);
        cache.fragment_steps = (cache.fragment_steps).wrapping_add(entry.steps);
        if (left > (owner.heap.limits.work).wrapping_sub(owner.heap.work)) {
            left = (owner.heap.limits.work).wrapping_sub(owner.heap.work);
        }
        return (entry.next, entry.steps, used, left);
    }
}

pub fn compile_fragment(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, mut fr_in: crate::source_vm::Frame, pc: i64) -> i64 {
    
    
    if (((cache.fragments).len() as i64) >= 1280i64) {
        return -1i64;
    }
    
    let f: crate::source_vm::Function = *(&owner.heap.code.functions[(fr_in.function) as usize]);
    let mut depth: i64 = (((owner.operands).len() as i64)).wrapping_sub(fr_in.operand_base);
    if (((((((f.eval || f.generator) || f.asynchronous) || (f.kind >= 2i64)) || (f.locals == 0u32)) || ((fr_in.local_base).wrapping_add(((f.locals) as i64)) > ((owner.locals).len() as i64))) || (depth < 0i64)) || ((((((2u32).wrapping_add(f.locals)) as i64)).wrapping_add(depth)).wrapping_add(1i64) > 127i64)) {
        return -1i64;
    }
    let mut p: crate::jit_calls_plan::Plan = crate::jit_calls_plan::Plan { types: crate::jit_calls_plan::TypeWork { input: 0u8, count: 0u8, }, variable_work: 0i64, rows: bbp_rt::InlineVec::new(), code: bbp_rt::InlineVec::new(), result: -1i64, cost: 0i64, work: 0i64, calls: 0i64, reads: 0i64, dense: false, required_strings: 0i64, cold_callee: -1i64, };
    let mut s: crate::jit_calls_plan::State = crate::jit_calls_plan::State { frames: bbp_rt::InlineVec::new(), slots: bbp_rt::InlineVec::new(), stack: bbp_rt::InlineVec::new(), missing: -1i64, };
    let mut ok: bool = false;
    for _ in 0i64..(7i64) {
        p = crate::jit_calls_plan::Plan { types: crate::jit_calls_plan::TypeWork { input: 0u8, count: 0u8, }, variable_work: 0i64, rows: bbp_rt::InlineVec::new(), code: bbp_rt::InlineVec::new(), result: -1i64, cost: 0i64, work: 0i64, calls: 0i64, reads: 0i64, dense: false, required_strings: 0i64, cold_callee: -1i64, };
        s = crate::jit_calls_plan::State { frames: bbp_rt::InlineVec::new(), slots: bbp_rt::InlineVec::new(), stack: bbp_rt::InlineVec::new(), missing: -1i64, };
        ok = { let _a0: crate::source_vm::Frame = *(&fr_in); let _a1 = crate::jit_calls_plan::Trace::Inline; record_fragment(&mut p, &mut s, &*(owner), &_a0, pc, _a1, -1i64, -1i64) };
        if (p.cold_callee >= 0i64) {
            if (owner.can_write_code && { let _a2 = p.cold_callee; crate::service_code::thaw(&mut owner.heap.code, _a2) }) {
                continue;
            }
        }
        break;
    }
    if !(ok) {
        let mut stop: i64 = (s.frames[(0i64) as usize].pc).wrapping_sub(1i64);
        if (stop <= pc) {
            return -1i64;
        }
        p = crate::jit_calls_plan::Plan { types: crate::jit_calls_plan::TypeWork { input: 0u8, count: 0u8, }, variable_work: 0i64, rows: bbp_rt::InlineVec::new(), code: bbp_rt::InlineVec::new(), result: -1i64, cost: 0i64, work: 0i64, calls: 0i64, reads: 0i64, dense: false, required_strings: 0i64, cold_callee: -1i64, };
        s = crate::jit_calls_plan::State { frames: bbp_rt::InlineVec::new(), slots: bbp_rt::InlineVec::new(), stack: bbp_rt::InlineVec::new(), missing: -1i64, };
        if (!({ let _a3: crate::source_vm::Frame = *(&fr_in); let _a4 = crate::jit_calls_plan::Trace::Inline; record_fragment(&mut p, &mut s, &*(owner), &_a3, pc, _a4, stop, -1i64) }) || (s.frames[(0i64) as usize].pc != stop)) {
            return -1i64;
        }
    }
    if ((((p.required_strings > owner.floor.strings) || (p.cost < 8i64)) || (((p.rows).len() as i64) > 127i64)) || ((((s.stack).len() as i64)).wrapping_add(((f.locals) as i64)) > 128i64)) {
        return -1i64;
    }
    let mut e: crate::jit_calls_emit::Emitter = crate::jit_calls_emit::Emitter { arm: cache.arm, bytes: bbp_rt::ArenaVec::new(), exits: bbp_rt::ArenaVec::new(), locals: ((f.locals) as i64), depth: depth, writes: bbp_rt::InlineVec::new(), uses: [0u16; 128i64 as usize], last_slot: -1i64, last_begin: -1i64, last_end: -1i64, };
    for (_i5, &r) in (s.slots)[..].iter().enumerate() {
        let i: i64 = _i5 as i64;
        if (r != (2i64).wrapping_add(i)) {
            { let _pv6 = crate::jit_calls_emit::FrameWrite { row: r, index: i, operand: false, }; (e.writes).push(_pv6) };
        }
    }
    for (_i7, &r) in (s.stack)[..].iter().enumerate() {
        let i: i64 = _i7 as i64;
        if ((i >= depth) || (r != ((((2u32).wrapping_add(f.locals)) as i64)).wrapping_add(i))) {
            { let _pv8 = crate::jit_calls_emit::FrameWrite { row: r, index: i, operand: true, }; (e.writes).push(_pv8) };
        }
    }
    if !({ let _a9: crate::jit_calls_plan::Plan = *(&p); let _a10 = crate::gs_std_std::min__i64(cache.page_size, 4096i64); crate::jit_calls_emit::lower(&mut e, &_a9, _a10) }) {
        return -1i64;
    }
    let mut entry: crate::jit::Fragment = crate::jit::Fragment { address: 0u64, function: fr_in.function, pc: pc, next: s.frames[(0i64) as usize].pc, steps: p.cost, work: (p.work).wrapping_sub(p.variable_work), nested: p.calls, constants: ((owner.heap.constants).len() as i64), locals: ((f.locals) as i64), depth: depth, end: ((s.stack).len() as i64), dense: p.dense, types: p.types, hits: 0i64, misses: 0i64, alternate: -1i64, };
    entry.address = { let _a11 = ((bbp_rt::bytes_of(&([entry])[..])).len() as i64); publish_fragment(cache, &(e.bytes)[..], _a11) };
    if (entry.address == 0u64) {
        return -1i64;
    }
    (cache.fragments).push(entry);
    cache.fragment_compiled = (cache.fragment_compiled).wrapping_add(1i64);
    return (((cache.fragments).len() as i64)).wrapping_sub(1i64);
}

pub fn record_fragment(p: &mut crate::jit_calls_plan::Plan, s: &mut crate::jit_calls_plan::State, owner: &crate::source_vm::Job<'_>, fr: &crate::source_vm::Frame, pc: i64, mut mode: crate::jit_calls_plan::Trace, exit_pc: i64, exit_steps: i64) -> bool {
    
    
    let mut f: crate::source_vm::Function = owner.heap.code.functions[(fr.function) as usize];
    let mut callee: i64 = { let _a0 = fr.callee; crate::jit_calls_plan::input(p, _a0) };
    let mut receiver: i64 = { let _a1 = fr.receiver; crate::jit_calls_plan::input(p, _a1) };
    for i in 0u32..(f.locals) {
        { let _pv2 = { let _a3 = owner.locals[((fr.local_base).wrapping_add(((i) as i64))) as usize]; crate::jit_calls_plan::input(p, _a3) }; (s.slots).push(_pv2) };
    }
    for &v in (&(owner.operands)[(fr.operand_base) as usize..])[..].iter() {
        { let _pv4 = crate::jit_calls_plan::input(p, v); (s.stack).push(_pv4) };
    }
    s.missing = { let _a5 = crate::value::js_undefined(); crate::jit_calls_plan::literal(p, _a5) };
    { let _pv6 = crate::jit_calls_plan::Activation { callee: callee, receiver: receiver, row: f, pc: pc, base: 0i64, operands: 0i64, count: fr.argument_count, arguments: -1i64, }; (s.frames).push(_pv6) };
    if ((f.strict && (f.count >= 2u32)) && match owner.heap.code.ins[(f.start) as usize] {
        crate::source_vm::Ins::Arguments | crate::source_vm::Ins::ArgumentsStore { .. } => true,
        _ => false,
    }) {
        match owner.heap.code.ins[((f.start).wrapping_add(1u32)) as usize] {
            crate::source_vm::Ins::Store { slot: st__slot, } => {
                struct _Payload { slot: u16, }
                let st = _Payload { slot: st__slot, };
                {
                    { let _ix7 = (0i64) as usize; let _rhs8 = ((st.slot) as i64); s.frames[_ix7].arguments = _rhs8; }
                }
            },
            _ => {
            },
        }
    }
    return crate::jit_calls_plan::trace(p, &*(owner.heap), s, mode, exit_pc, exit_steps);
}

pub fn publish_fragment(cache: &mut crate::jit::Cache, bytes: &[u8], entry_bytes: i64) -> u64 {
    
    if ((((bytes).len() as i64) == 0i64) || (((bytes).len() as i64) > cache.page_size)) {
        return 0u64;
    }
    let mut aligned: i64 = ((((cache.tail).len() as i64)).wrapping_add(15i64) & -16i64);
    let mut fresh: bool = ((((cache.images).len() as i64) == 0i64) || ((aligned).wrapping_add(((bytes).len() as i64)) > cache.page_size));
    let mut start: i64 = if fresh {
        0i64
    } else { aligned };
    let mut growth: i64 = (((start).wrapping_add(((bytes).len() as i64))).wrapping_sub(((cache.tail).len() as i64))).wrapping_add(if fresh {
        (cache.page_size).wrapping_add(8i64)
    } else { 0i64 });
    if (((crate::jit::memory(&*(cache))).wrapping_add(entry_bytes)).wrapping_add(growth) > cache.call_spare) {
        return 0u64;
    }
    (cache.tail).resize_with_val((start) as usize, 0u8);
    (cache.tail).append_slice(&(bytes)[..]);
    let mut address: u64 = { let _a1 = ((cache.tail).len() as i64); let _a2 = cache.page_size; crate::jit::publish(&cache.tail[(0i64) as usize], _a1, _a2) };
    if (address == 0u64) {
        cache.fragments_enabled = false;
        (cache.tail).clear();
        return 0u64;
    }
    if fresh {
        (cache.images).push(address);
        cache.tail_first = ((cache.fragments).len() as i64);
    } else {
        let mut old: u64 = cache.images[((((cache.images).len() as i64)).wrapping_sub(1i64)) as usize];
        for i in (cache.tail_first)..(((cache.fragments).len() as i64)) {
            { let _ix3 = (i) as usize; let _rhs4 = (address).wrapping_add((cache.fragments[(i) as usize].address).wrapping_sub(old)); cache.fragments[_ix3].address = _rhs4; }
        }
        { let _ix5 = ((((cache.images).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs6 = address; cache.images[_ix5] = _rhs6; }
        crate::jit::drop_page(old, cache.page_size);
    }
    return (address).wrapping_add(((start) as u64));
}

pub fn verify_fragment(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, fr: &crate::source_vm::Frame, entry: &crate::jit::Fragment, work: i64) -> bool {
    
    
    let mut p: crate::jit_calls_plan::Plan = crate::jit_calls_plan::Plan { types: crate::jit_calls_plan::TypeWork { input: 0u8, count: 0u8, }, variable_work: 0i64, rows: bbp_rt::InlineVec::new(), code: bbp_rt::InlineVec::new(), result: -1i64, cost: 0i64, work: 0i64, calls: 0i64, reads: 0i64, dense: false, required_strings: 0i64, cold_callee: -1i64, };
    let mut s: crate::jit_calls_plan::State = crate::jit_calls_plan::State { frames: bbp_rt::InlineVec::new(), slots: bbp_rt::InlineVec::new(), stack: bbp_rt::InlineVec::new(), missing: -1i64, };
    let mut valid: bool = { let _a0 = entry.pc; let _a1 = crate::jit_calls_plan::Trace::Inline; let _a2 = entry.next; let _a3 = entry.steps; record_fragment(&mut p, &mut s, &*(owner), fr, _a0, _a1, _a2, _a3) };
    let mut hit: bool = run_fragment(cache, owner, fr, entry);
    if (hit && (((((((!(valid) || (((s.frames).len() as i64) != 1i64)) || (s.frames[(0i64) as usize].pc != entry.next)) || (((s.slots).len() as i64) != entry.locals)) || (((s.stack).len() as i64) != entry.end)) || (p.work != work)) || (p.calls != entry.nested)) || (p.cost != entry.steps))) {
        bbp_rt::goose_abort(&(b"native fragment diverged from the bytecode path" as &[u8])[..]);
    }
    for i in 0i64..(entry.locals) {
        let mut r: i64 = if hit {
            s.slots[(i) as usize]
        } else { (2i64).wrapping_add(i) };
        if (owner.locals[((fr.local_base).wrapping_add(i)) as usize].word != p.rows[(r) as usize].value.word) {
            bbp_rt::goose_abort(&(b"native fragment changed a local" as &[u8])[..]);
        }
    }
    let mut depth: i64 = if hit {
        entry.end
    } else { entry.depth };
    if (((owner.operands).len() as i64) != (fr.operand_base).wrapping_add(depth)) {
        bbp_rt::goose_abort(&(b"native fragment changed stack depth" as &[u8])[..]);
    }
    for i in 0i64..(depth) {
        let mut r: i64 = if hit {
            s.stack[(i) as usize]
        } else { ((2i64).wrapping_add(entry.locals)).wrapping_add(i) };
        if (owner.operands[((fr.operand_base).wrapping_add(i)) as usize].word != p.rows[(r) as usize].value.word) {
            bbp_rt::goose_abort(&(b"native fragment changed an operand" as &[u8])[..]);
        }
    }
    return hit;
}

pub fn run_fragment(cache: &mut crate::jit::Cache, owner: &mut crate::source_vm::Job<'_>, fr: &crate::source_vm::Frame, entry: &crate::jit::Fragment) -> bool {
    
    
    
    let mut base: i64 = fr.operand_base;
    let mut saved: i64 = ((owner.operands).len() as i64);
    let mut target: i64 = (base).wrapping_add(crate::gs_std_std::max__i64(1i64, entry.end));
    if (target > saved) {
        { let _rn0 = (target) as usize; let _rv1 = crate::value::js_undefined(); (owner.operands).resize_with_val(_rn0, _rv1) };
    }
    let properties: &[u8] = if (((owner.heap.properties).len() as i64) == 0i64) {
        bbp_rt::bytes_of(&(owner.heap.nodes)[..])
    } else { bbp_rt::bytes_of(&(owner.heap.properties)[..]) };
    let mut hit: bool = ({ let _a2 = entry.address; let _a6 = ((owner.heap.nodes).len() as i64); let _a7 = ((owner.heap.values).len() as i64); let _a9 = ((owner.heap.properties).len() as i64); enter_fragment(_a2, &mut cache.arguments[(0i64) as usize], &bbp_rt::bytes_of(&(owner.heap.nodes)[..])[0], &bbp_rt::bytes_of(&(owner.heap.values)[..])[0], &bbp_rt::bytes_of(&(owner.heap.constants)[..])[0], _a6, _a7, &mut owner.locals[(fr.local_base) as usize].word, &mut owner.operands[(base) as usize].word, &properties[(0i64) as usize], _a9) } != 0i64);
    let mut size: i64 = if hit {
        (base).wrapping_add(entry.end)
    } else { saved };
    if (((owner.operands).len() as i64) != size) {
        (owner.operands).truncate_checked((size) as usize);
    }
    return hit;
}

#[inline(always)]
pub fn enter_fragment(address: u64, bank: &mut u64, nodes: &u8, values: &u8, constants: &u8, node_count: i64, value_count: i64, locals: &mut u64, operands: &mut u64, properties: &u8, property_count: i64) -> i64 { bbp_rt::externs::bbp_jit_fragment(address, bank, nodes, values, constants, node_count, value_count, locals, operands, properties, property_count) }

