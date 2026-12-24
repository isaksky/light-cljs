// Emitted from crates/big-boy-pants-js/src/aot_runtime.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const aot_status__Ok: i64 = 0i64;
pub const aot_status__Throw: i64 = 1i64;
pub const aot_status__Fault: i64 = 2i64;
pub const aot_status__Deopt: i64 = 3i64;
pub const aot_max_depth: i64 = 96i64;

pub fn aot_get_named_miss(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, ic_id: i64, site_pc: i64, mut receiver: crate::value::Value, mut name: crate::value::Value) -> crate::value::Value {
    
    
    
    if (((owner.heap.field_cache).len() as i64) != 0i64) {
        let mut v: crate::value::Value = crate::property_cache::read_named(owner, site_pc, receiver, name);
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            return crate::value::js_undefined();
        }
        if !(crate::value::is_hole(v)) {
            if (((ic_id >= 0i64) && (ic_id < ((cache.aot_prop_ic).len() as i64))) && crate::value::is_object(receiver)) {
                let mut o: u32 = crate::value::id(receiver);
                let rec: crate::source_vm::Node = *(crate::source_vm::node(&*(owner.heap), ((o) as i64)));
                if ((rec.kind != 24i8) && !(crate::source_vm::lazy_function(&*(owner.heap), ((o) as i64)))) {
                    let fc: &mut crate::property_cache::FieldSite = &mut owner.heap.field_cache[(crate::property_cache::field_index(site_pc, crate::property_cache::field_family(&rec, name, false))) as usize];
                    if (((fc.site == ((site_pc) as u32)) && (fc.kind == rec.kind)) && (((fc.mode == 1u8) || (fc.mode == 3u8)) || (fc.mode == 4u8))) {
                        { let _ix0 = (ic_id) as usize; let _rhs1 = crate::jit::AotPropIC { value: fc.value, shape: fc.shape, aux: fc.aux, aux2: fc.aux2, reclaim: ((owner.heap.reclaims) as u32), mode: fc.mode, kind: fc.kind, }; cache.aot_prop_ic[_ix0] = _rhs1; }
                    }
                }
            }
            return v;
        }
    }
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(receiver);
    { let _a2 = crate::value::js_hole(); crate::source_vm::get_property(owner, name, true, _a2) };
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_capture_fault(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache) {
    
    
    let mut fault: crate::source_vm::Fault = owner.heap.fault;
    if (fault == crate::source_vm::Fault::None) {
        return;
    }
    if crate::source_vm::catchable(fault) {
        owner.heap.fault = crate::source_vm::Fault::None;
        let mut frame: crate::source_vm::Frame = if (((owner.frames).len() as i64) > 0i64) {
            bbp_rt::idx_nobc(&(owner.frames)[..], ((((owner.frames).len() as i64)).wrapping_sub(1i64)) as usize)
        } else { crate::source_vm::Frame { function: -1i64, pc: -1i64, local_base: 0i64, operand_base: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::None, } };
        let mut message: crate::value::Value = crate::realm::fault_message(owner, fault, frame);
        let mut err: crate::value::Value = if (owner.heap.fault == crate::source_vm::Fault::None) {
            { let _a0 = crate::realm::fault_type(fault); let _a1 = crate::source_vm::error_code(fault); crate::realm::error_object(owner.heap, _a0, _a1, message) }
        } else { crate::value::js_undefined() };
        (owner.detail).clear();
        if (owner.heap.fault == crate::source_vm::Fault::None) {
            cache.aot_exc = err;
            cache.aot_status = 1i64;
            cache.aot_throws = (cache.aot_throws).wrapping_add(1i64);
            return;
        }
    }
    cache.aot_status = 2i64;
}

pub fn aot_settle_op(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, orig_frames: i64, orig_ob: i64, orig_lb: i64, orig_h: i64, has_result: bool) -> crate::value::Value {
    
    
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        if (((owner.frames).len() as i64) > orig_frames) {
            crate::source_vm::unwind_natives(owner, orig_frames);
            (owner.frames).truncate_checked((orig_frames) as usize);
        }
        (owner.locals).truncate_checked((orig_lb) as usize);
        (owner.operands).truncate_checked((orig_ob) as usize);
        (owner.handlers).truncate_checked((orig_h) as usize);
        return crate::value::js_undefined();
    }
    if (((owner.frames).len() as i64) > orig_frames) {
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, false)) {
            return crate::value::js_undefined();
        }
    }
    if owner.effect_pending {
        cache.aot_status = 3i64;
        cache.aot_deopts = (cache.aot_deopts).wrapping_add(1i64);
        (owner.operands).truncate_checked((orig_ob) as usize);
        return crate::value::js_undefined();
    }
    if (has_result && (((owner.operands).len() as i64) > orig_ob)) {
        let mut res: crate::value::Value = bbp_rt::idx_nobc(&(owner.operands)[..], (orig_ob) as usize);
        (owner.operands).truncate_checked((orig_ob) as usize);
        return res;
    }
    (owner.operands).truncate_checked((orig_ob) as usize);
    return crate::value::js_undefined();
}

pub fn aot_drain_nested(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, orig_frames: i64, orig_ob: i64, orig_lb: i64, orig_h: i64, reexec: bool) -> bool {
    
    
    
    let mut saved_floor: i64 = owner.aot_floor;
    owner.aot_floor = orig_frames;
    cache.aot_memo.active = false;
    while ((((((owner.status == crate::vm::Status::Ready) && !(owner.effect_pending)) && !(owner.heap.reclaim)) && (((owner.frames).len() as i64) > orig_frames)) && (cache.aot_steps_left > 0i64)) && crate::value::is_hole(owner.aot_exc)) {
        if (owner.frames[((((owner.frames).len() as i64)).wrapping_sub(1i64)) as usize].function < 0i64) {
            crate::source_vm::native_step(owner);
            cache.aot_steps_used = (cache.aot_steps_used).wrapping_add(1i64);
            cache.aot_steps_left = (cache.aot_steps_left).wrapping_sub(1i64);
        } else {
            let mut memo = core::mem::take(&mut cache.aot_memo);
            let mut ran: i64 = { let _a0 = cache.aot_steps_left; let _a1 = crate::source_vm::MeteredFalse { }; crate::source_vm::dispatch_from__Cache_MeteredFalse(owner, _a0, loops, cache, &mut memo, orig_frames, _a1) };
            cache.aot_memo = memo;
            cache.aot_steps_used = (cache.aot_steps_used).wrapping_add(ran);
            cache.aot_steps_left = (cache.aot_steps_left).wrapping_sub(ran);
        }
    }
    owner.aot_floor = saved_floor;
    if !(crate::value::is_hole(owner.aot_exc)) {
        cache.aot_exc = owner.aot_exc;
        owner.aot_exc = crate::value::js_hole();
        cache.aot_status = 1i64;
        cache.aot_throws = (cache.aot_throws).wrapping_add(1i64);
        (owner.locals).truncate_checked((orig_lb) as usize);
        (owner.operands).truncate_checked((orig_ob) as usize);
        (owner.handlers).truncate_checked((orig_h) as usize);
        return false;
    }
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        if (((owner.frames).len() as i64) > orig_frames) {
            crate::source_vm::unwind_natives(owner, orig_frames);
            (owner.frames).truncate_checked((orig_frames) as usize);
        }
        (owner.locals).truncate_checked((orig_lb) as usize);
        (owner.operands).truncate_checked((orig_ob) as usize);
        (owner.handlers).truncate_checked((orig_h) as usize);
        return false;
    }
    if (owner.status != crate::vm::Status::Ready) {
        if owner.thrown {
            cache.aot_exc = owner.result;
            cache.aot_status = 1i64;
            cache.aot_throws = (cache.aot_throws).wrapping_add(1i64);
            owner.status = crate::vm::Status::Ready;
            owner.thrown = false;
            owner.result = crate::value::js_undefined();
            if (((owner.frames).len() as i64) > orig_frames) {
                crate::source_vm::unwind_natives(owner, orig_frames);
                (owner.frames).truncate_checked((orig_frames) as usize);
            }
            (owner.locals).truncate_checked((orig_lb) as usize);
            (owner.operands).truncate_checked((orig_ob) as usize);
            (owner.handlers).truncate_checked((orig_h) as usize);
        } else {
            cache.aot_status = 2i64;
        }
        return false;
    }
    if (((owner.frames).len() as i64) > orig_frames) {
        (cache.aot_tail_frames).clear();
        (cache.aot_tail_locals).clear();
        (cache.aot_tail_operands).clear();
        (cache.aot_tail_handlers).clear();
        cache.aot_tail_frame = orig_frames;
        cache.aot_tail_lb = orig_lb;
        cache.aot_tail_ob = orig_ob;
        for i in (orig_frames)..(((owner.frames).len() as i64)) {
            { let _pv2 = bbp_rt::idx_nobc(&(owner.frames)[..], (i) as usize); (cache.aot_tail_frames).push(_pv2) };
        }
        for i in (orig_lb)..(((owner.locals).len() as i64)) {
            { let _pv3 = bbp_rt::idx_nobc(&(owner.locals)[..], (i) as usize); (cache.aot_tail_locals).push(_pv3) };
        }
        for i in (orig_ob)..(((owner.operands).len() as i64)) {
            { let _pv4 = bbp_rt::idx_nobc(&(owner.operands)[..], (i) as usize); (cache.aot_tail_operands).push(_pv4) };
        }
        for i in (orig_h)..(((owner.handlers).len() as i64)) {
            { let _pv5 = bbp_rt::idx_nobc(&(owner.handlers)[..], (i) as usize); (cache.aot_tail_handlers).push(_pv5) };
        }
        (owner.frames).truncate_checked((orig_frames) as usize);
        (owner.locals).truncate_checked((orig_lb) as usize);
        (owner.operands).truncate_checked((orig_ob) as usize);
        (owner.handlers).truncate_checked((orig_h) as usize);
        cache.aot_deopt_reexec = reexec;
        cache.aot_status = 3i64;
        cache.aot_deopts = (cache.aot_deopts).wrapping_add(1i64);
        return false;
    }
    return true;
}

pub fn aot_set_named(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, site_pc: i64, mut object: crate::value::Value, mut name: crate::value::Value, mut value: crate::value::Value, strict: bool) -> crate::value::Value {
    
    
    if (((((owner.heap.field_cache).len() as i64) != 0i64) && (owner.protected_nodes == 0i64)) && !(crate::value::is_object(owner.root_receiver))) {
        let mut wr: i64 = 0i64;
        let mut wu: i64 = 0i64;
        let mut wl: i64 = 1000000i64;
        let mut wrote: bool = crate::property_cache::write_field(owner, site_pc, object, name, value, -1i64, &mut wr, &mut wu, &mut wl);
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            return crate::value::js_undefined();
        }
        if wrote {
            return value;
        }
    }
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(object);
    crate::source_vm::set_property(owner, value, name, false, strict);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_get_global_miss(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, ic_id: i64, site_pc: i64, mut k: crate::value::Value, throws: bool) -> crate::value::Value {
    
    
    
    let mut fast: crate::value::Value = crate::property_cache::read_global(owner, site_pc, k);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    if !(crate::value::is_hole(fast)) {
        if (((((((owner.heap.field_cache).len() as i64) != 0i64) && (ic_id >= 0i64)) && (ic_id < ((cache.aot_prop_ic).len() as i64))) && !(crate::value::is_object(owner.lexicals))) && crate::value::is_object(owner.heap.global)) {
            let g: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(owner.heap.global)) as i64); crate::source_vm::node(&*(owner.heap), _a0) });
            if (((g.kind == 0i8) && !(crate::source_vm::initialized(&g))) && (crate::source_vm::run_count(&g) == 0u32)) {
                let fc: &mut crate::property_cache::FieldSite = &mut owner.heap.field_cache[(crate::property_cache::field_index(site_pc, crate::source_vm::shape_id(&g))) as usize];
                if (((fc.site == ((site_pc) as u32)) && (fc.mode == 1u8)) && !(fc.absent)) {
                    { let _ix1 = (ic_id) as usize; let _rhs2 = crate::jit::AotPropIC { value: crate::value::js_hole(), shape: fc.shape, aux: fc.aux, aux2: 0u32, reclaim: ((owner.heap.reclaims) as u32), mode: 1u8, kind: 0i8, }; cache.aot_prop_ic[_ix1] = _rhs2; }
                }
            }
        }
        return fast;
    }
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    crate::source_vm::get_global(owner, k, throws);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_get_elem(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, site_pc: i64, mut object: crate::value::Value, mut index_val: crate::value::Value) -> crate::value::Value {
    
    
    if (crate::value::is_string(index_val) && (((owner.heap.field_cache).len() as i64) != 0i64)) {
        let mut r: crate::value::Value = crate::property_cache::read_field(owner.heap, site_pc, object, index_val, true);
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            return crate::value::js_undefined();
        }
        if !(crate::value::is_hole(r)) {
            return r;
        }
    }
    let mut i: i64 = crate::source_vm::number_index(index_val);
    if ((i >= 0i64) && crate::source_vm::dense_access(owner, object)) {
        let (mut e, _) = crate::source_vm::own_element(owner.heap, object, i);
        return e;
    }
    if crate::source_vm::object_hit(&*(owner), object, i) {
        return { let _a0 = ((({ let _a1 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(owner.heap), _a1) }.start) as i64)).wrapping_add(i); crate::source_vm::slot(&*(owner.heap), _a0) };
    }
    if ((i >= 0i64) && crate::source_vm::direct_number_view(&*(owner), object)) {
        let view: crate::source_vm::Node = *({ let _a2 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(owner.heap), _a2) });
        return if (i < crate::buffers::view_count(&view)) {
            crate::value::number(crate::buffers::view_number(&*(owner.heap), &view, i))
        } else { crate::value::js_undefined() };
    }
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    let mut kv: crate::value::Value = index_val;
    if crate::source_vm::key_converts(&*(owner.heap), object, kv) {
        (owner.operands).push(object);
        (owner.operands).push(kv);
        { let _a3 = crate::source_vm::Hint::String; crate::source_vm::start_convert(owner, _a3, false, 1i64, 1i64) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            (owner.operands).truncate_checked((orig_ob) as usize);
            return crate::value::js_undefined();
        }
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
            return crate::value::js_undefined();
        }
        kv = owner.operands[((orig_ob).wrapping_add(1i64)) as usize];
        (owner.operands).truncate_checked((orig_ob) as usize);
    }
    if (crate::value::tag(object) <= 1i64) {
        { let _a4 = crate::value::js_undefined(); crate::source_vm::base_error(owner, object, _a4, false, false) };
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    let mut k: crate::value::Value = crate::source_vm::key(owner.heap, kv);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    (owner.operands).push(object);
    { let _a5 = crate::value::js_hole(); crate::source_vm::get_property(owner, k, false, _a5) };
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_set_elem(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut object: crate::value::Value, mut index_val: crate::value::Value, mut value: crate::value::Value, strict: bool) -> crate::value::Value {
    
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    let mut kv: crate::value::Value = index_val;
    if crate::source_vm::key_converts(&*(owner.heap), object, kv) {
        (owner.operands).push(object);
        (owner.operands).push(kv);
        (owner.operands).push(value);
        { let _a0 = crate::source_vm::Hint::String; crate::source_vm::start_convert(owner, _a0, false, 1i64, 2i64) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            (owner.operands).truncate_checked((orig_ob) as usize);
            return crate::value::js_undefined();
        }
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
            return crate::value::js_undefined();
        }
        kv = owner.operands[((orig_ob).wrapping_add(1i64)) as usize];
        (owner.operands).truncate_checked((orig_ob) as usize);
    }
    let mut i: i64 = crate::source_vm::number_index(kv);
    if (((i >= 0i64) && crate::source_vm::dense_access(owner, object)) && { let _a1 = ((crate::value::id(object)) as i64); crate::source_vm::writable(&*(owner), _a1) }) {
        if crate::source_vm::valid(owner.heap, value) {
            crate::source_vm::set_element(owner.heap, object, i, value);
        }
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            return crate::value::js_undefined();
        }
        return value;
    }
    if (crate::source_vm::object_hit(&*(owner), object, i) && { let _a2 = ((crate::value::id(object)) as i64); crate::source_vm::writable(&*(owner), _a2) }) {
        if crate::source_vm::valid(owner.heap, value) {
            { let _a3 = ((crate::value::id(object)) as i64); crate::source_vm::store_element(owner.heap, _a3, i, value) };
        }
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            return crate::value::js_undefined();
        }
        return value;
    }
    if (((((i >= 0i64) && crate::value::is_number(value)) && crate::source_vm::direct_number_view(&*(owner), object)) && { let _a4 = ((crate::value::id(object)) as i64); crate::source_vm::writable(&*(owner), _a4) }) && { let _a5 = ((crate::value::id({ let _a6 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(owner.heap), _a6) }.value)) as i64); crate::source_vm::writable(&*(owner), _a5) }) {
        { let _a7 = { let _a8 = ((crate::value::id(object)) as i64); *(crate::source_vm::node(&*(owner.heap), _a8)) }; crate::buffers::view_store(owner.heap, _a7, i, value) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            return crate::value::js_undefined();
        }
        return value;
    }
    let mut k: crate::value::Value = crate::source_vm::key(owner.heap, kv);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    (owner.operands).push(object);
    crate::source_vm::set_property(owner, value, k, false, strict);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_closure(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, child_fid: i64, caps_base: i64, caps_len: i64, mut home: crate::value::Value) -> crate::value::Value {
    
    
    let mut v: crate::value::Value = crate::source_vm::closure(owner.heap, child_fid, &(cache.aot_args)[(caps_base) as usize..((caps_base).wrapping_add(caps_len)) as usize], home);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    return v;
}

pub fn aot_call_slow(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut callee: crate::value::Value, mut receiver: crate::value::Value, argc: i64, mut a0: crate::value::Value, mut a1: crate::value::Value, mut a2: crate::value::Value, mut a3: crate::value::Value, extra_base: i64, is_method: bool, is_construct: bool) -> crate::value::Value {
    
    
    
    if (cache.aot_report || cache.report) {
        cache.aot_slow_calls = (cache.aot_slow_calls).wrapping_add(1i64);
    }
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    if (is_method && !(is_construct)) {
        (owner.operands).push(receiver);
    }
    (owner.operands).push(callee);
    for i in 0i64..(argc) {
        { let _pv0 = aot_arg(argc, a0, a1, a2, a3, &(cache.aot_args)[..], extra_base, i); (owner.operands).push(_pv0) };
    }
    if is_construct {
        let mut used: i64 = 0i64;
        let mut base: i64 = orig_ob;
        if crate::cells::constructible(owner.heap, callee) {
            call_for_aot(owner, orig_ob, argc, false);
        } else {
            let mut first: i64 = (base).wrapping_add(1i64);
            if { let _a1 = crate::value::js_undefined(); crate::coerce::coerces(&*(owner.heap), callee, _a1, &(owner.operands)[(first) as usize..], true) } {
                let _cargs = bbp_rt::SmallSlice::<_, 8>::from_slice(&(owner.operands)[(first) as usize..]);
                { let _a2 = crate::value::js_undefined(); crate::coerce::start_coerce(owner, callee, _a2, &_cargs[..], base, true, callee) };
            } else if ((argc == 1i64) && crate::collections::direct_collection(owner, callee, -1i64, &mut used)) {
            } else {
                { let _a3 = crate::value::js_hole(); crate::source_vm::construct(owner, argc, _a3) };
            }
        }
    } else { loop {
            let mut demanded: bool = crate::source_vm::demand_call(owner, argc, is_method);
            if (owner.heap.fault != crate::source_vm::Fault::None) {
                break;
            }
            if !(demanded) {
                call_for_aot(owner, orig_ob, argc, is_method);
                break;
            }
            if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
                return crate::value::js_undefined();
            }
        } }
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

#[inline(always)]
pub fn aot_arg(argc: i64, mut a0: crate::value::Value, mut a1: crate::value::Value, mut a2: crate::value::Value, mut a3: crate::value::Value, extra: &[crate::value::Value], extra_base: i64, i: i64) -> crate::value::Value {
    if ((i < 0i64) || (i >= argc)) {
        return crate::value::js_undefined();
    }
    if (i == 0i64) {
        return a0;
    }
    if (i == 1i64) {
        return a1;
    }
    if (i == 2i64) {
        return a2;
    }
    if (i == 3i64) {
        return a3;
    }
    return extra[(((extra_base).wrapping_add(i)).wrapping_sub(4i64)) as usize];
}

pub fn call_for_aot(owner: &mut crate::source_vm::Job<'_>, base: i64, argc: i64, method: bool) {
    
    
    let mut callee: crate::value::Value = owner.operands[((base).wrapping_add(if method {
        1i64
    } else { 0i64 })) as usize];
    let mut first: i64 = (((owner.operands).len() as i64)).wrapping_sub(argc);
    if (crate::value::is_object(callee) && ({ let _a0 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(owner.heap), _a0) }.kind == 2i8)) {
        let mut receiver: crate::value::Value = if method {
            bbp_rt::idx_nobc(&(owner.operands)[..], (base) as usize)
        } else { crate::value::js_undefined() };
        if crate::compiler_intrinsics::try_intrinsic(owner, callee, receiver, first, base) {
            return;
        }
        if { let _a1 = crate::value::js_undefined(); crate::source_vm::enter_closure_operands(owner, callee, receiver, first, false, base, _a1) } {
            (owner.operands).truncate_checked((base) as usize);
        }
        return;
    }
    if (method && (callee == owner.heap.call_method)) {
        let mut target: crate::value::Value = bbp_rt::idx_nobc(&(owner.operands)[..], (base) as usize);
        if (crate::value::is_object(target) && ({ let _a2 = ((crate::value::id(target)) as i64); crate::source_vm::node(&*(owner.heap), _a2) }.kind == 2i8)) {
            let mut this_v: crate::value::Value = if (argc > 0i64) {
                owner.operands[((base).wrapping_add(2i64)) as usize]
            } else { crate::value::js_undefined() };
            let mut f2: i64 = crate::gs_std_std::min__i64((base).wrapping_add(3i64), ((owner.operands).len() as i64));
            if crate::compiler_intrinsics::try_intrinsic(owner, target, this_v, f2, base) {
                return;
            }
            if { let _a3 = crate::value::js_undefined(); crate::source_vm::enter_closure_operands(owner, target, this_v, f2, false, base, _a3) } {
                (owner.operands).truncate_checked((base) as usize);
            }
            return;
        }
    }
    if ((owner.inline_calls && crate::value::is_object(callee)) && ({ let _a4 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(owner.heap), _a4) }.kind == 4i8)) {
        let mut id: u32 = { let _a5 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(owner.heap), _a5) }.function;
        let mut v: crate::value::Value = if (method && (((id) as i64) < 467i64)) {
            let _qargs = bbp_rt::SmallSlice::<_, 8>::from_slice(&(owner.operands)[(first) as usize..]);
            { let _a6 = crate::realm::BUILTINS[(id) as usize].which; let _a7 = bbp_rt::idx_nobc(&(owner.operands)[..], (base) as usize); crate::source_vm::quick_method(owner, _a6, _a7, &_qargs[..]) }
        } else { crate::value::js_hole() };
        if (!(crate::value::is_hole(v)) || (owner.heap.fault != crate::source_vm::Fault::None)) {
            (owner.operands).truncate_checked((base) as usize);
            (owner.operands).push(v);
            return;
        }
        let mut scalar: crate::value::Value = crate::numeric_calls::scalar_call(&*(owner.heap), id, &(owner.operands)[(first) as usize..]);
        if !(crate::value::is_hole(scalar)) {
            (owner.operands).truncate_checked((base) as usize);
            (owner.operands).push(scalar);
            return;
        }
    }
    { let _a8 = (((owner.frames).len() as i64)).wrapping_sub(1i64); crate::source_vm::call(owner, _a8, 0i64, argc, method) };
}

pub fn aot_construct(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut callee: crate::value::Value, argc: i64, mut a0: crate::value::Value, mut a1: crate::value::Value, mut a2: crate::value::Value, mut a3: crate::value::Value, extra_base: i64) -> crate::value::Value {
    
    
    
    if (((owner.inline_calls && (((owner.heap.initializers).len() as i64) != 0i64)) && crate::value::is_object(callee)) && (((crate::value::id(callee)) as i64) < ((owner.heap.nodes).len() as i64))) {
        let mut cid: i64 = ((crate::value::id(callee)) as i64);
        if ((crate::source_vm::node(&*(owner.heap), cid).kind == 2i8) && !(crate::source_vm::lazy_function(&*(owner.heap), cid))) {
            let mut p: crate::source_vm::Own = { let _a0 = owner.heap.intrinsic_keys.prototype_name; crate::source_vm::find_own(owner.heap, cid, _a0) };
            if (((p.found && !(crate::value::is_accessor(p.value))) && !(crate::realm::is_pending(p.value))) && crate::value::is_object(p.value)) {
                let mut id: i64 = ((crate::source_vm::node(&*(owner.heap), cid).function) as i64);
                
                let body: crate::source_vm::Function = *(&owner.heap.code.functions[(id) as usize]);
                if ((((((((body.strict && ((body.kind == 1i64) || (body.kind == 2i64))) && !(body.generator)) && !(body.asynchronous)) && (body.count >= 6u32)) && (body.count <= 44u32)) && ((id >= ((owner.heap.code.cold).len() as i64)) || (bbp_rt::idx_nobc(&(owner.heap.code.cold)[..], (id) as usize) == 0u32))) && (((owner.frames).len() as i64) < owner.heap.limits.frames)) && (((((body.locals) as i64)).wrapping_add(argc)).wrapping_add(((owner.heap.code.heights[(id) as usize]) as i64)) <= ((owner.heap.limits.stack).wrapping_sub(((owner.locals).len() as i64))).wrapping_sub(((owner.operands).len() as i64)))) {
                    let mut orig_ob: i64 = ((owner.operands).len() as i64);
                    (owner.operands).push(callee);
                    for i in 0i64..(argc) {
                        { let _pv1 = aot_arg(argc, a0, a1, a2, a3, &(cache.aot_args)[..], extra_base, i); (owner.operands).push(_pv1) };
                    }
                    let mut ok: bool = { let _a2 = p.value; crate::construct_cache::initialize_fields(owner, callee, _a2, orig_ob, id) };
                    if (ok && (owner.heap.fault == crate::source_vm::Fault::None)) {
                        let mut res: crate::value::Value = owner.operands[(orig_ob) as usize];
                        (owner.operands).truncate_checked((orig_ob) as usize);
                        return res;
                    }
                    (owner.operands).truncate_checked((orig_ob) as usize);
                    if (owner.heap.fault != crate::source_vm::Fault::None) {
                        aot_capture_fault(owner, cache);
                        return crate::value::js_undefined();
                    }
                }
            }
        }
    }
    return { let _a3 = crate::value::js_undefined(); aot_call_slow(owner, loops, cache, callee, _a3, argc, a0, a1, a2, a3, extra_base, false, true) };
}

pub fn aot_call_spread(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut callee: crate::value::Value, mut receiver: crate::value::Value, mut arr: crate::value::Value, is_method: bool, is_construct: bool) -> crate::value::Value {
    
    
    if (!(crate::value::is_object(arr)) || ({ let _a0 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(owner.heap), _a0) }.kind != 1i8)) {
        owner.heap.fault = crate::source_vm::Fault::TypeError;
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    let mut len: i64 = (({ let _a1 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(owner.heap), _a1) }.length) as i64);
    if (len > 65535i64) {
        owner.heap.fault = crate::source_vm::Fault::RangeError;
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    if (is_method && !(is_construct)) {
        (owner.operands).push(receiver);
    }
    (owner.operands).push(callee);
    for i in 0i64..(len) {
        let (mut e, _) = crate::source_vm::own_element(owner.heap, arr, i);
        (owner.operands).push(e);
    }
    if is_construct {
        let mut used: i64 = 0i64;
        if crate::cells::constructible(owner.heap, callee) {
            call_for_aot(owner, orig_ob, len, false);
        } else {
            let mut first: i64 = (orig_ob).wrapping_add(1i64);
            if { let _a2 = crate::value::js_undefined(); crate::coerce::coerces(&*(owner.heap), callee, _a2, &(owner.operands)[(first) as usize..], true) } {
                let _cargs = bbp_rt::SmallSlice::<_, 8>::from_slice(&(owner.operands)[(first) as usize..]);
                { let _a3 = crate::value::js_undefined(); crate::coerce::start_coerce(owner, callee, _a3, &_cargs[..], orig_ob, true, callee) };
            } else if ((len == 1i64) && crate::collections::direct_collection(owner, callee, -1i64, &mut used)) {
            } else {
                { let _a4 = crate::value::js_hole(); crate::source_vm::construct(owner, len, _a4) };
            }
        }
    } else {
        call_for_aot(owner, orig_ob, len, is_method);
    }
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_strict_eq_slow(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, mut x: crate::value::Value, mut y: crate::value::Value) -> bool {
    
    
    let mut yes: bool = crate::source_vm::equal(owner.heap, x, y);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return false;
    }
    return yes;
}

#[inline(always)]
pub fn aot_truthy(h_in: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    if crate::value::is_object(v) {
        return true;
    }
    if crate::value::is_bool(v) {
        return crate::value::flag(v);
    }
    if (crate::value::is_null(v) || crate::value::is_undefined(v)) {
        return false;
    }
    return crate::source_vm::truthy_slow(h_in, v);
}

pub fn aot_typeof(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, mut v: crate::value::Value) -> crate::value::Value {
    
    let mut r: crate::value::Value = crate::realm::type_name(owner.heap, v);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    return r;
}

pub fn aot_binary(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, op: u8, mut x: crate::value::Value, mut y: crate::value::Value) -> crate::value::Value {
    if (crate::value::is_number(x) && crate::value::is_number(y)) {
        return crate::source_vm::arithmetic(((op) as i64), crate::value::num(x), crate::value::num(y));
    }
    if ((((op == 41u8) && (((crate::value::is_null(x) || crate::value::is_undefined(x)) || crate::value::is_null(y)) || crate::value::is_undefined(y))) && !(crate::value::is_bigint(x))) && !(crate::value::is_bigint(y))) {
        return crate::value::boolean(((crate::value::is_null(x) || crate::value::is_undefined(x)) && (crate::value::is_null(y) || crate::value::is_undefined(y))));
    }
    
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    let mut a: crate::value::Value = x;
    let mut b: crate::value::Value = y;
    if ((crate::value::is_object(a) || crate::value::is_object(b)) && crate::source_vm::binary_converts(&*(owner.heap), ((op) as i64), a, b)) {
        (owner.operands).push(a);
        (owner.operands).push(b);
        { let _a0 = crate::source_vm::binary_hint(((op) as i64)); crate::source_vm::start_convert(owner, _a0, false, 2i64, 2i64) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            (owner.operands).truncate_checked((orig_ob) as usize);
            return crate::value::js_undefined();
        }
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
            return crate::value::js_undefined();
        }
        a = owner.operands[(orig_ob) as usize];
        b = owner.operands[((orig_ob).wrapping_add(1i64)) as usize];
        (owner.operands).truncate_checked((orig_ob) as usize);
    }
    let mut v: crate::value::Value = crate::source_vm::binary_value(owner.heap, ((op) as i64), a, b);
    if ((owner.heap.fault == crate::source_vm::Fault::TypeError) && (op == 73u8)) {
        crate::source_vm::symbol_detail(owner, ((op) as i64), a, b);
    }
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    return v;
}

pub fn aot_unary(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, op: u8, mut v_in: crate::value::Value) -> crate::value::Value {
    if crate::value::is_number(v_in) {
        return crate::value::number(crate::source_vm::unary_number(((op) as i64), crate::value::num(v_in)));
    }
    
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    let mut v: crate::value::Value = v_in;
    if crate::value::is_bigint(v) {
        let mut r: crate::value::Value = crate::bigint::big_unary(owner.heap, ((op) as i64), v);
        if (owner.heap.fault == crate::source_vm::Fault::TypeError) {
            crate::realm::type_error(owner, b"Cannot convert a BigInt value to a number" as &[u8]);
        }
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            return crate::value::js_undefined();
        }
        return r;
    }
    if crate::source_vm::convertible(&*(owner.heap), v) {
        (owner.operands).push(v);
        { let _a0 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(owner, _a0, true, 1i64, 1i64) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            (owner.operands).truncate_checked((orig_ob) as usize);
            return crate::value::js_undefined();
        }
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
            return crate::value::js_undefined();
        }
        v = owner.operands[(orig_ob) as usize];
        (owner.operands).truncate_checked((orig_ob) as usize);
        if crate::value::is_number(v) {
            return crate::value::number(crate::source_vm::unary_number(((op) as i64), crate::value::num(v)));
        }
        if crate::value::is_bigint(v) {
            let mut r: crate::value::Value = crate::bigint::big_unary(owner.heap, ((op) as i64), v);
            if (owner.heap.fault == crate::source_vm::Fault::TypeError) {
                crate::realm::type_error(owner, b"Cannot convert a BigInt value to a number" as &[u8]);
            }
            if (owner.heap.fault != crate::source_vm::Fault::None) {
                aot_capture_fault(owner, cache);
                return crate::value::js_undefined();
            }
            return r;
        }
    }
    let mut n: f64 = crate::source_vm::numeric(owner.heap, v);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    return crate::value::number(crate::source_vm::unary_number(((op) as i64), n));
}

pub fn aot_numeric2(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut a_in: crate::value::Value, mut b_in: crate::value::Value) -> (crate::value::Value, crate::value::Value) {
    if (crate::value::is_number(a_in) && crate::value::is_number(b_in)) {
        return (a_in, b_in);
    }
    
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    let mut a: crate::value::Value = a_in;
    let mut b: crate::value::Value = b_in;
    if (crate::source_vm::convertible(&*(owner.heap), a) || crate::source_vm::convertible(&*(owner.heap), b)) {
        (owner.operands).push(a);
        (owner.operands).push(b);
        { let _a0 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(owner, _a0, true, 2i64, 2i64) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            (owner.operands).truncate_checked((orig_ob) as usize);
            return (crate::value::js_undefined(), crate::value::js_undefined());
        }
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
            return (crate::value::js_undefined(), crate::value::js_undefined());
        }
        a = owner.operands[(orig_ob) as usize];
        b = owner.operands[((orig_ob).wrapping_add(1i64)) as usize];
        (owner.operands).truncate_checked((orig_ob) as usize);
    }
    let mut x: crate::value::Value = if crate::value::is_bigint(a) {
        a
    } else { crate::value::number(crate::source_vm::numeric(owner.heap, a)) };
    let mut y: crate::value::Value = if crate::value::is_bigint(b) {
        b
    } else { crate::value::number(crate::source_vm::numeric(owner.heap, b)) };
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return (crate::value::js_undefined(), crate::value::js_undefined());
    }
    return (x, y);
}

pub fn aot_read_cell(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, mut c: crate::value::Value) -> crate::value::Value {
    
    
    if (crate::value::is_object(c) && (((crate::value::id(c)) as i64) < ((owner.heap.nodes).len() as i64))) {
        let row: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(c)) as i64); crate::source_vm::node(&*(owner.heap), _a0) });
        if ((row.kind == 3i8) && crate::source_vm::initialized(&row)) {
            return row.value;
        }
    }
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    (owner.operands).push(c);
    crate::source_vm::cell(owner, 49i64);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        (owner.operands).truncate_checked((orig_ob) as usize);
        return crate::value::js_undefined();
    }
    let mut res: crate::value::Value = (owner.operands).pop_checked();
    return res;
}

pub fn aot_init_cell(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, mut c: crate::value::Value, mut v: crate::value::Value) {
    
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    (owner.operands).push(c);
    (owner.operands).push(v);
    crate::source_vm::cell(owner, 48i64);
    (owner.operands).truncate_checked((orig_ob) as usize);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
    }
}

pub fn aot_write_cell(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, mut c: crate::value::Value, mut v: crate::value::Value) {
    
    
    if (crate::value::is_object(c) && (((crate::value::id(c)) as i64) < ((owner.heap.nodes).len() as i64))) {
        let row: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(c)) as i64); crate::source_vm::node(&*(owner.heap), _a0) });
        if ((((row.kind == 3i8) && crate::source_vm::initialized(&row)) && !(crate::source_vm::immutable(&row))) && { let _a1 = ((crate::value::id(c)) as i64); crate::source_vm::writable(&*(owner), _a1) }) {
            { let _a2 = ((crate::value::id(c)) as i64); crate::source_vm::node_mut(owner.heap, _a2) }.value = v;
            return;
        }
    }
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    (owner.operands).push(c);
    (owner.operands).push(v);
    crate::source_vm::cell(owner, 50i64);
    (owner.operands).truncate_checked((orig_ob) as usize);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
    }
}

pub fn aot_define_named(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, site_pc: i64, mut obj: crate::value::Value, mut key_val: crate::value::Value, mut val: crate::value::Value, half: u8) -> crate::value::Value {
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(obj);
    if (half == 0u8) {
        crate::property_cache::literal_field(owner, site_pc, key_val, val);
    } else {
        crate::source_vm::define_field(owner, key_val, val, half, false);
    }
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_define_elem(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut obj: crate::value::Value, mut key_in: crate::value::Value, mut val: crate::value::Value, half: u8) -> crate::value::Value {
    
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    let mut kv: crate::value::Value = key_in;
    if crate::source_vm::key_converts(&*(owner.heap), obj, kv) {
        (owner.operands).push(obj);
        (owner.operands).push(kv);
        (owner.operands).push(val);
        { let _a0 = crate::source_vm::Hint::String; crate::source_vm::start_convert(owner, _a0, false, 1i64, 2i64) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            (owner.operands).truncate_checked((orig_ob) as usize);
            return crate::value::js_undefined();
        }
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
            return crate::value::js_undefined();
        }
        kv = owner.operands[((orig_ob).wrapping_add(1i64)) as usize];
        (owner.operands).truncate_checked((orig_ob) as usize);
    }
    let mut k: crate::value::Value = crate::source_vm::key(owner.heap, kv);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    (owner.operands).push(obj);
    crate::source_vm::define_field(owner, k, val, half, false);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_append(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut arr: crate::value::Value, mut val: crate::value::Value) -> crate::value::Value {
    
    
    if (crate::source_vm::dense(owner, arr) && { let _a0 = ((crate::value::id(arr)) as i64); crate::source_vm::writable(&*(owner), _a0) }) {
        let mut end: u32 = { let _a1 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(owner.heap), _a1) }.length;
        if crate::source_vm::valid(owner.heap, val) {
            crate::source_vm::set_element(owner.heap, arr, ((end) as i64), val);
        }
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            return crate::value::js_undefined();
        }
        return arr;
    }
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(arr);
    let mut k: crate::value::Value = if ((crate::source_vm::valid(owner.heap, arr) && crate::value::is_object(arr)) && ({ let _a2 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(owner.heap), _a2) }.kind == 1i8)) {
        { let _a3 = crate::value::number((({ let _a4 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(owner.heap), _a4) }.length) as f64)); crate::source_vm::key(owner.heap, _a3) }
    } else {
        owner.heap.fault = crate::source_vm::Fault::TypeError;
        crate::value::js_undefined()
    };
    crate::source_vm::set_property(owner, val, k, true, true);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_append_hole(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, mut arr: crate::value::Value) -> crate::value::Value {
    
    
    if !(crate::source_vm::dense(owner, arr)) {
        owner.heap.fault = crate::source_vm::Fault::TypeError;
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    if !({ let _a0 = ((crate::value::id(arr)) as i64); crate::source_vm::writable(&*(owner), _a0) }) {
        { let _a1 = crate::value::js_undefined(); crate::source_vm::image_write(owner, _a1, b"an array's elements" as &[u8]) };
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    if !({ let _a2 = crate::value::number(((({ let _a3 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(owner.heap), _a3) }.length) as f64) + 1.0f64)); crate::source_vm::array_length(owner.heap, arr, _a2) }) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    return arr;
}

pub fn aot_set_proto(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut obj: crate::value::Value, mut proto: crate::value::Value) -> crate::value::Value {
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(obj);
    (owner.operands).push(proto);
    crate::source_vm::set_proto(owner);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_delete(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut obj: crate::value::Value, mut k_in: crate::value::Value, strict: bool) -> crate::value::Value {
    
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    let mut kv: crate::value::Value = k_in;
    if crate::source_vm::key_converts(&*(owner.heap), obj, kv) {
        (owner.operands).push(obj);
        (owner.operands).push(kv);
        { let _a0 = crate::source_vm::Hint::String; crate::source_vm::start_convert(owner, _a0, false, 1i64, 1i64) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            (owner.operands).truncate_checked((orig_ob) as usize);
            return crate::value::js_undefined();
        }
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
            return crate::value::js_undefined();
        }
        kv = owner.operands[((orig_ob).wrapping_add(1i64)) as usize];
        (owner.operands).truncate_checked((orig_ob) as usize);
    }
    (owner.operands).push(obj);
    (owner.operands).push(kv);
    crate::source_vm::delete_op(owner, strict);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_in(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut k_in: crate::value::Value, mut obj: crate::value::Value) -> crate::value::Value {
    
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    let mut kv: crate::value::Value = k_in;
    if (crate::value::is_object(obj) && crate::source_vm::convertible(&*(owner.heap), kv)) {
        (owner.operands).push(kv);
        (owner.operands).push(obj);
        { let _a0 = crate::source_vm::Hint::String; crate::source_vm::start_convert(owner, _a0, false, 1i64, 2i64) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            (owner.operands).truncate_checked((orig_ob) as usize);
            return crate::value::js_undefined();
        }
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
            return crate::value::js_undefined();
        }
        kv = owner.operands[(orig_ob) as usize];
        (owner.operands).truncate_checked((orig_ob) as usize);
    }
    (owner.operands).push(kv);
    (owner.operands).push(obj);
    crate::source_vm::in_op(owner);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_instanceof(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut x: crate::value::Value, mut target: crate::value::Value) -> crate::value::Value {
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(x);
    (owner.operands).push(target);
    crate::source_vm::instanceof_op(owner);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_to_string(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut v_in: crate::value::Value) -> crate::value::Value {
    if crate::value::is_string(v_in) {
        return v_in;
    }
    
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    let mut v: crate::value::Value = v_in;
    if crate::source_vm::convertible(&*(owner.heap), v) {
        (owner.operands).push(v);
        { let _a0 = crate::source_vm::Hint::String; crate::source_vm::start_convert(owner, _a0, false, 1i64, 1i64) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            (owner.operands).truncate_checked((orig_ob) as usize);
            return crate::value::js_undefined();
        }
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
            return crate::value::js_undefined();
        }
        v = owner.operands[(orig_ob) as usize];
        (owner.operands).truncate_checked((orig_ob) as usize);
        if crate::value::is_string(v) {
            return v;
        }
    }
    if (crate::value::is_object(v) && crate::source_vm::valid(owner.heap, v)) {
        crate::continuations::unsupported_detail(owner, b"ToString of a light-cljs runtime value" as &[u8]);
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    let mut r: crate::value::Value = crate::source_vm::to_string(owner.heap, v);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    return r;
}

pub fn aot_to_property_key(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut obj: crate::value::Value, mut k_in: crate::value::Value) -> crate::value::Value {
    
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    let mut kv: crate::value::Value = k_in;
    if crate::source_vm::key_converts(&*(owner.heap), obj, kv) {
        (owner.operands).push(obj);
        (owner.operands).push(kv);
        { let _a0 = crate::source_vm::Hint::String; crate::source_vm::start_convert(owner, _a0, false, 1i64, 1i64) };
        if (owner.heap.fault != crate::source_vm::Fault::None) {
            aot_capture_fault(owner, cache);
            (owner.operands).truncate_checked((orig_ob) as usize);
            return crate::value::js_undefined();
        }
        if !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true)) {
            return crate::value::js_undefined();
        }
        kv = owner.operands[((orig_ob).wrapping_add(1i64)) as usize];
        (owner.operands).truncate_checked((orig_ob) as usize);
    }
    (owner.operands).push(obj);
    (owner.operands).push(kv);
    crate::source_vm::to_property_key(owner);
    let mut res: crate::value::Value = { let _a1 = (orig_ob).wrapping_add(1i64); aot_settle_op(owner, loops, cache, orig_frames, _a1, orig_lb, orig_h, true) };
    (owner.operands).truncate_checked((orig_ob) as usize);
    return res;
}

pub fn aot_global_op(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, op: u8, mut k: crate::value::Value, mut val: crate::value::Value, has_val: bool, strict: bool) -> crate::value::Value {
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    if has_val {
        (owner.operands).push(val);
    }
    crate::source_vm::global_op(owner, op, k, strict, false);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_make_arguments(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, fid: i64, mut callee: crate::value::Value, argc: i64, mut a0: crate::value::Value, mut a1: crate::value::Value, mut a2: crate::value::Value, mut a3: crate::value::Value, extra_base: i64, rest: bool, skip: i64) -> crate::value::Value {
    
    
    
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let f: crate::source_vm::Function = *(&owner.heap.code.functions[(fid) as usize]);
    let mut fake_lb: i64 = (orig_lb).wrapping_sub(((f.locals) as i64));
    for i in 0i64..(argc) {
        { let _pv0 = aot_arg(argc, a0, a1, a2, a3, &(cache.aot_args)[..], extra_base, i); (owner.locals).push(_pv0) };
    }
    let mut here: crate::source_vm::Frame = crate::source_vm::Frame { function: fid, pc: ((f.start) as i64), local_base: fake_lb, operand_base: orig_ob, callee: callee, receiver: crate::value::js_undefined(), argument_count: argc, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::None, };
    crate::source_vm::arguments(owner, here, &f, rest, skip);
    (owner.locals).truncate_checked((orig_lb) as usize);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        (owner.operands).truncate_checked((orig_ob) as usize);
        return crate::value::js_undefined();
    }
    let mut res: crate::value::Value = owner.operands[(orig_ob) as usize];
    (owner.operands).truncate_checked((orig_ob) as usize);
    return res;
}

pub fn aot_this(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, mut receiver: crate::value::Value, strict: bool, sloppy: bool) -> crate::value::Value {
    if ((crate::value::is_object(receiver) || !(sloppy)) || strict) {
        return receiver;
    }
    
    if (crate::value::is_undefined(receiver) || crate::value::is_null(receiver)) {
        return owner.heap.global;
    }
    let mut boxed: crate::value::Value = crate::realm::to_object(owner, receiver);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        return crate::value::js_undefined();
    }
    return boxed;
}

pub fn aot_regexp(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, fid: i64, rel_pc: i64, mut flags_str: crate::value::Value) -> crate::value::Value {
    
    
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut at: i64 = (((owner.heap.code.functions[(fid) as usize].start) as i64)).wrapping_add(rel_pc);
    crate::regexp_object::regexp_literal(owner, at, flags_str);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        (owner.operands).truncate_checked((orig_ob) as usize);
        return crate::value::js_undefined();
    }
    let mut res: crate::value::Value = owner.operands[(orig_ob) as usize];
    (owner.operands).truncate_checked((orig_ob) as usize);
    return res;
}

pub fn aot_get_iterator(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut iterable: crate::value::Value, asynchronous: bool) -> crate::value::Value {
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(iterable);
    crate::source_vm::get_iterator_op(owner, asynchronous);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_require_object(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, mut v: crate::value::Value) {
    
    if !(crate::value::is_object(crate::source_vm::form_value(owner.heap, v))) {
        crate::realm::type_error(owner, b"iterator must return an object" as &[u8]);
        aot_capture_fault(owner, cache);
    }
}

pub fn aot_require_coercible(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, mut v: crate::value::Value) {
    
    if (crate::value::tag(v) <= 1i64) {
        crate::realm::type_error(owner, b"cannot convert to object" as &[u8]);
        aot_capture_fault(owner, cache);
    }
}

pub fn aot_check_spread(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, mut a: crate::value::Value) {
    
    
    if (!(crate::value::is_object(a)) || ({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a0) }.kind != 1i8)) {
        owner.heap.fault = crate::source_vm::Fault::TypeError;
        aot_capture_fault(owner, cache);
        return;
    }
    if ({ let _a1 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a1) }.length > 65535u32) {
        owner.heap.fault = crate::source_vm::Fault::RangeError;
        aot_capture_fault(owner, cache);
    }
}

pub fn aot_for_in_start(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut obj: crate::value::Value) -> crate::value::Value {
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(obj);
    crate::source_vm::for_in_start(owner);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_for_in_next(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut state: crate::value::Value) -> (crate::value::Value, crate::value::Value) {
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(state);
    crate::source_vm::for_in_next(owner);
    if (owner.heap.fault != crate::source_vm::Fault::None) {
        aot_capture_fault(owner, cache);
        (owner.operands).truncate_checked((orig_ob) as usize);
        return (crate::value::js_undefined(), crate::value::js_undefined());
    }
    if ((((owner.frames).len() as i64) > orig_frames) && !(aot_drain_nested(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, false))) {
        return (crate::value::js_undefined(), crate::value::js_undefined());
    }
    let mut a: crate::value::Value = owner.operands[(orig_ob) as usize];
    let mut b: crate::value::Value = owner.operands[((orig_ob).wrapping_add(1i64)) as usize];
    (owner.operands).truncate_checked((orig_ob) as usize);
    return (a, b);
}

pub fn aot_own_keys(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut obj: crate::value::Value) -> crate::value::Value {
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(obj);
    crate::source_vm::own_keys_op(owner);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_is_enumerable(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut obj: crate::value::Value, mut k: crate::value::Value) -> crate::value::Value {
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(obj);
    (owner.operands).push(k);
    crate::source_vm::is_enumerable(owner);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_copy_data(owner: &mut crate::source_vm::Job<'_>, loops: &mut crate::numeric_loop::LoopCache, cache: &mut crate::jit::Cache, mut dst: crate::value::Value, mut src: crate::value::Value) -> crate::value::Value {
    
    let mut orig_frames: i64 = ((owner.frames).len() as i64);
    let mut orig_ob: i64 = ((owner.operands).len() as i64);
    let mut orig_lb: i64 = ((owner.locals).len() as i64);
    let mut orig_h: i64 = ((owner.handlers).len() as i64);
    (owner.operands).push(dst);
    (owner.operands).push(src);
    crate::source_vm::copy_data(owner);
    return aot_settle_op(owner, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

pub fn aot_throw_error(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache, kind: u8, fid: i64) {
    
    
    let f: crate::source_vm::Function = *(&owner.heap.code.functions[(fid) as usize]);
    let mut saved_floor: i64 = owner.aot_floor;
    owner.aot_floor = crate::gs_std_std::max__i64(1i64, ((owner.frames).len() as i64));
    { let _a0 = ((f.start) as i64); crate::source_vm::throw_error(owner, kind, _a0, fid) };
    owner.aot_floor = saved_floor;
    if !(crate::value::is_hole(owner.aot_exc)) {
        
        cache.aot_exc = owner.aot_exc;
        owner.aot_exc = crate::value::js_hole();
        cache.aot_status = 1i64;
        cache.aot_throws = (cache.aot_throws).wrapping_add(1i64);
        return;
    }
    aot_capture_fault(owner, cache);
}

pub fn aot_array_iter_step(owner: &mut crate::source_vm::Job<'_>, mut cursor: crate::value::Value, mut next: crate::value::Value) -> (i64, crate::value::Value) {
    
    
    if (((((!(crate::value::is_object(next)) || ({ let _a0 = ((crate::value::id(next)) as i64); crate::source_vm::node(&*(owner.heap), _a0) }.kind != 4i8)) || !(crate::realm::builtin_code_is({ let _a1 = ((crate::value::id(next)) as i64); crate::source_vm::node(&*(owner.heap), _a1) }.function, crate::realm::Builtin::ArrayIteratorPrototypeNext))) || !(crate::iterators::is_cursor(&*(owner.heap), cursor, false))) || !({ let _a2 = ((crate::value::id(cursor)) as i64); crate::source_vm::writable(&*(owner), _a2) })) || ({ let _a3 = ((crate::value::id(cursor)) as i64); crate::source_vm::node(&*(owner.heap), _a3) }.function == 2u32)) {
        return (0i64, crate::value::js_undefined());
    }
    let mut a: crate::value::Value = { let _a4 = ((crate::value::id(cursor)) as i64); crate::source_vm::node(&*(owner.heap), _a4) }.value;
    let mut i: i64 = (({ let _a5 = ((crate::value::id(cursor)) as i64); crate::source_vm::node(&*(owner.heap), _a5) }.length) as i64);
    if (!(crate::value::is_undefined(a)) && (!(crate::value::is_object(a)) || ({ let _a6 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a6) }.kind != 1i8))) {
        return (0i64, crate::value::js_undefined());
    }
    if (crate::value::is_undefined(a) || (i >= (({ let _a7 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a7) }.length) as i64))) {
        { let _a8 = ((crate::value::id(cursor)) as i64); crate::source_vm::node_mut(owner.heap, _a8) }.value = crate::value::js_undefined();
        return (2i64, crate::value::js_undefined());
    }
    if ((i).wrapping_add(1i64) >= 4294967295i64) {
        return (0i64, crate::value::js_undefined());
    }
    let mut value: crate::value::Value = crate::value::number(((i) as f64));
    if ({ let _a9 = ((crate::value::id(cursor)) as i64); crate::source_vm::node(&*(owner.heap), _a9) }.function == 0u32) {
        if (crate::source_vm::initialized({ let _a10 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a10) }) || (i >= (({ let _a11 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a11) }.count) as i64))) {
            return (0i64, crate::value::js_undefined());
        }
        value = { let _a12: crate::source_vm::Node = *({ let _a13 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a13) }); crate::source_vm::array_slot(&*(owner.heap), &_a12, i) };
        if (crate::value::is_hole(value) || crate::value::is_accessor(value)) {
            return (0i64, crate::value::js_undefined());
        }
    }
    { let _a14 = ((crate::value::id(cursor)) as i64); crate::source_vm::node_mut(owner.heap, _a14) }.length = (((i).wrapping_add(1i64)) as u32);
    return (1i64, value);
}

pub fn aot_finish_deopt(owner: &mut crate::source_vm::Job<'_>, cache: &mut crate::jit::Cache) {
    
    
    
    
    let mut n: i64 = ((cache.aot_deopt_frames).len() as i64);
    for k in 0i64..(n) {
        let mut df: crate::source_vm::AotDeoptFrame = cache.aot_deopt_frames[(((n).wrapping_sub(1i64)).wrapping_sub(k)) as usize];
        if ((df.fid < ((owner.heap.code.cold).len() as i64)) && (owner.heap.code.cold[(df.fid) as usize] != 0u32)) {
            if owner.can_write_code {
                bbp_rt::goose_assert({ let _a0 = df.fid; crate::service_code::thaw(&mut owner.heap.code, _a0) }, 1214);
            } else {
                owner.heap.fault = crate::source_vm::Fault::InvalidState;
                break;
            }
        }
        let f: crate::source_vm::Function = *(&owner.heap.code.functions[(df.fid) as usize]);
        let mut lb: i64 = ((owner.locals).len() as i64);
        let mut ob: i64 = ((owner.operands).len() as i64);
        for i in 0i64..(df.locals_len) {
            { let _pv1 = cache.aot_deopt_vals[((df.locals_start).wrapping_add(i)) as usize]; (owner.locals).push(_pv1) };
        }
        for i in 0i64..(df.args_len) {
            { let _pv2 = cache.aot_deopt_vals[((df.args_start).wrapping_add(i)) as usize]; (owner.locals).push(_pv2) };
        }
        for i in 0i64..(df.ops_len) {
            { let _pv3 = cache.aot_deopt_vals[((df.ops_start).wrapping_add(i)) as usize]; (owner.operands).push(_pv3) };
        }
        let mut frame_idx: i64 = ((owner.frames).len() as i64);
        let mut rel: i64 = if (((k == (n).wrapping_sub(1i64)) && cache.aot_deopt_reexec) && (df.rel_pc > 0i64)) {
            (df.rel_pc).wrapping_sub(1i64)
        } else { df.rel_pc };
        { let _pv4 = crate::source_vm::Frame { function: df.fid, pc: (((f.start) as i64)).wrapping_add(rel), local_base: lb, operand_base: ob, callee: df.callee, receiver: df.receiver, argument_count: df.argc, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::None, }; (owner.frames).push(_pv4) };
        for i in 0i64..(df.handlers_len) {
            let mut hh: crate::source_vm::Handler = cache.aot_deopt_handlers[((df.handlers_start).wrapping_add(i)) as usize];
            hh.frame = frame_idx;
            if (((hh.kind == crate::source_vm::HandlerKind::Catch) || (hh.kind == crate::source_vm::HandlerKind::Finally)) || (hh.kind == crate::source_vm::HandlerKind::Jump)) {
                hh.pc = (((f.start) as i64)).wrapping_add(hh.pc);
            }
            hh.locals = ((lb).wrapping_add(df.locals_len)).wrapping_add(df.args_len);
            hh.operands = (ob).wrapping_add(hh.operands);
            (owner.handlers).push(hh);
        }
    }
    if (((cache.aot_tail_frames).len() as i64) > 0i64) {
        let mut base_frame: i64 = ((owner.frames).len() as i64);
        let mut base_lb: i64 = ((owner.locals).len() as i64);
        let mut base_ob: i64 = ((owner.operands).len() as i64);
        let mut df_off: i64 = (base_frame).wrapping_sub(cache.aot_tail_frame);
        let mut lb_off: i64 = (base_lb).wrapping_sub(cache.aot_tail_lb);
        let mut ob_off: i64 = (base_ob).wrapping_sub(cache.aot_tail_ob);
        for &v in (cache.aot_tail_locals)[..].iter() {
            (owner.locals).push(v);
        }
        for &v in (cache.aot_tail_operands)[..].iter() {
            (owner.operands).push(v);
        }
        for &fr in (cache.aot_tail_frames)[..].iter() {
            let mut nf: crate::source_vm::Frame = fr;
            nf.local_base = (nf.local_base).wrapping_add(lb_off);
            nf.operand_base = (nf.operand_base).wrapping_add(ob_off);
            (owner.frames).push(nf);
        }
        for &hh in (cache.aot_tail_handlers)[..].iter() {
            let mut nh: crate::source_vm::Handler = hh;
            nh.frame = (nh.frame).wrapping_add(df_off);
            nh.locals = (nh.locals).wrapping_add(lb_off);
            nh.operands = (nh.operands).wrapping_add(ob_off);
            (owner.handlers).push(nh);
        }
        (cache.aot_tail_frames).clear();
        (cache.aot_tail_locals).clear();
        (cache.aot_tail_operands).clear();
        (cache.aot_tail_handlers).clear();
    }
    (cache.aot_deopt_frames).clear();
    (cache.aot_deopt_vals).clear();
    (cache.aot_deopt_handlers).clear();
    cache.aot_deopt_reexec = false;
    cache.aot_status = 0i64;
}

