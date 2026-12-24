import std;
import .source_vm;
import .jit;
import .compiler_intrinsics;
import .property_cache;
import .construct_cache;
import .iterators;
import .export_schema;
import .realm;
import .vm;
import .service_code;

namespace source;

// AOT execution status codes stored in jit::Cache.aot_status.
let aot_status::Ok: i64 = 0;
let aot_status::Throw: i64 = 1;
let aot_status::Fault: i64 = 2;
let aot_status::Deopt: i64 = 3;
let aot_max_depth: i64 = 96;

inline fn aot_arg(argc: i64, a0: Value, a1: Value, a2: Value, a3: Value, extra: const Value[:], extra_base: i64, i: i64) -> Value {
    if i < 0 || i >= argc { return js_undefined(); }
    if i == 0 { return a0; }
    if i == 1 { return a1; }
    if i == 2 { return a2; }
    if i == 3 { return a3; }
    return extra[extra_base + i - 4];
}

// Initialize or reset the per-site inline property cache on realm change.
fn aot_ensure_ic(h_in: const Heap&, cache: jit::Cache&, n_sites: i64) {
    let h .= heap_view(h_in);
    let c .= owner_ref(cache);
    if c.aot_ic_realm != h.identity || c.aot_prop_ic.len < n_sites {
        c.aot_prop_ic.clear();
        c.aot_prop_ic.resize(n_sites, jit::AotPropIC {});
        c.aot_ic_realm = h.identity;
    }
}

// Convert a catchable Heap.fault into an AOT Throw (or uncatchable Fault).
fn aot_capture_fault(owner: Job&, cache: jit::Cache&) {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let fault = job.heap.fault;
    if fault == Fault.None { return; }
    if catchable(fault) {
        job.heap.fault = Fault.None;
        let frame = if job.frames.len > 0 { job.frames[job.frames.len - 1] } else { Frame { function: -1, pc: -1, local_base: 0, operand_base: 0, callee: js_undefined(), receiver: js_undefined() } };
        let message = fault_message(job, fault, frame);
        let err = if job.heap.fault == Fault.None { error_object(job.heap, fault_type(fault), error_code(fault), message) } else { js_undefined() };
        job.detail.clear();
        if job.heap.fault == Fault.None {
            c.aot_exc = err;
            c.aot_status = aot_status::Throw;
            c.aot_throws += 1;
            return;
        }
    }
    c.aot_status = aot_status::Fault;
}

// Drain nested interpreted or native frames pushed above `orig_frames` by an AOT helper.
// Returns true if the nested execution finished cleanly (job.frames.len == orig_frames).
recursive fn aot_drain_nested(
    owner:       Job&, loops: LoopCache&, cache: jit::Cache&,
    orig_frames: i64, orig_ob: i64, orig_lb: i64, orig_h: i64,
    reexec:      bool = false,
) -> bool {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let h .= job.heap;
    let saved_floor = job.aot_floor;
    job.aot_floor = orig_frames;
    c.aot_memo.active = false;
    while job.status == tiny::Status.Ready && !job.effect_pending && !h.reclaim &&
        job.frames.len > orig_frames && c.aot_steps_left > 0 && job.aot_exc.is_hole() {
        if job.frames[job.frames.len - 1].function < 0 {
            native_step(job);
            c.aot_steps_used += 1;
            c.aot_steps_left -= 1;
        } else {
            let ran = dispatch_from(job, c.aot_steps_left, loops, cache, c.aot_memo, orig_frames, MeteredFalse {});
            c.aot_steps_used += ran;
            c.aot_steps_left -= ran;
        }
    }
    job.aot_floor = saved_floor;
    if !job.aot_exc.is_hole() {
        c.aot_exc = job.aot_exc;
        job.aot_exc = js_hole();
        c.aot_status = aot_status::Throw;
        c.aot_throws += 1;
        job.locals.resize(orig_lb);
        job.operands.resize(orig_ob);
        job.handlers.resize(orig_h);
        return false;
    }
    if h.fault != Fault.None {
        aot_capture_fault(job, cache);
        if job.frames.len > orig_frames { unwind_natives(job, orig_frames); job.frames.resize(orig_frames); }
        job.locals.resize(orig_lb);
        job.operands.resize(orig_ob);
        job.handlers.resize(orig_h);
        return false;
    }
    if job.status != tiny::Status.Ready {
        if job.thrown {
            c.aot_exc = job.result;
            c.aot_status = aot_status::Throw;
            c.aot_throws += 1;
            job.status = tiny::Status.Ready;
            job.thrown = false;
            job.result = js_undefined();
            if job.frames.len > orig_frames { unwind_natives(job, orig_frames); job.frames.resize(orig_frames); }
            job.locals.resize(orig_lb);
            job.operands.resize(orig_ob);
            job.handlers.resize(orig_h);
        } else {
            c.aot_status = aot_status::Fault;
        }
        return false;
    }
    if job.frames.len > orig_frames {
        // Suspended on effect_pending, heap.reclaim, or fuel exhaustion: detach tail frames.
        c.aot_tail_frames.clear();
        c.aot_tail_locals.clear();
        c.aot_tail_operands.clear();
        c.aot_tail_handlers.clear();
        c.aot_tail_frame = orig_frames;
        c.aot_tail_lb = orig_lb;
        c.aot_tail_ob = orig_ob;
        for i in orig_frames..job.frames.len { c.aot_tail_frames.push(job.frames[i]); }
        for i in orig_lb..job.locals.len { c.aot_tail_locals.push(job.locals[i]); }
        for i in orig_ob..job.operands.len { c.aot_tail_operands.push(job.operands[i]); }
        for i in orig_h..job.handlers.len { c.aot_tail_handlers.push(job.handlers[i]); }
        job.frames.resize(orig_frames);
        job.locals.resize(orig_lb);
        job.operands.resize(orig_ob);
        job.handlers.resize(orig_h);
        c.aot_deopt_reexec = reexec;
        c.aot_status = aot_status::Deopt;
        c.aot_deopts += 1;
        return false;
    }
    return true;
}

// Settle a slow-path VM operation that wrote its result onto job.operands[orig_ob]
// (or pushed frames / set heap.fault).
recursive fn aot_settle_op(
    owner:       Job&, loops: LoopCache&, cache: jit::Cache&,
    orig_frames: i64, orig_ob: i64, orig_lb: i64, orig_h: i64, has_result: bool,
) -> Value {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    if job.heap.fault != Fault.None {
        aot_capture_fault(job, cache);
        if job.frames.len > orig_frames { unwind_natives(job, orig_frames); job.frames.resize(orig_frames); }
        job.locals.resize(orig_lb);
        job.operands.resize(orig_ob);
        job.handlers.resize(orig_h);
        return js_undefined();
    }
    if job.frames.len > orig_frames {
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) {
            return js_undefined();
        }
    }
    if job.effect_pending {
        c.aot_status = aot_status::Deopt;
        c.aot_deopts += 1;
        job.operands.resize(orig_ob);
        return js_undefined();
    }
    if has_result && job.operands.len > orig_ob {
        let res = job.operands[orig_ob];
        job.operands.resize(orig_ob);
        return res;
    }
    job.operands.resize(orig_ob);
    return js_undefined();
}

// ---- Fast inline & slow-path operations called by generated AOT functions ----

inline fn aot_truthy(h_in: const Heap&, v: Value) -> bool {
    if v.is_object() { return true; }
    if v.is_bool() { return v.flag(); }
    if v.is_null() || v.is_undefined() { return false; }
    return truthy_slow(h_in, v);
}

inline fn aot_eq_hit(x: Value, y: Value) -> i64 {
    if x.is_number() && y.is_number() { return if x.num() == y.num() { 1 } else { 0 }; }
    if x.word == y.word && !x.is_number() { return 1; }
    if x.tag() != y.tag() { return 0; }
    return -1;
}

inline fn aot_cell_hit(h_in: const Heap&, c: Value) -> Value {
    let h .= heap_view(h_in);
    if c.is_object() && c.id() < h.nodes.len {
        let row .= node(h, c.id());
        if row.kind == node_kind::Binding && row.initialized() { return row.value; }
    }
    return js_hole();
}

inline fn aot_prop_hit(h_in: const Heap&, ic: const jit::AotPropIC&, receiver: Value) -> Value {
    let h .= heap_view(h_in);
    if !receiver.is_object() { return js_hole(); }
    let o = receiver.id();
    let rec .= node(h, o);
    if ic.mode == field_mode::OwnShape && rec.kind == ic.kind && !rec.initialized() && rec.shape_id() == ic.shape &&
        ic.reclaim == (h.reclaims as u32) && (rec.kind != node_kind::Object || rec.run_count() == 0) {
        let v = shaped_value(h, rec, ic.aux);
        return if !v.is_accessor() { v } else { js_hole() };
    }
    if ic.mode == field_mode::ProtoValue && rec.kind == ic.kind && !rec.initialized() && rec.shape_id() == ic.shape &&
        ic.reclaim == (h.reclaims as u32) && ic.aux2 == h.resolution.proto_epoch && ic.aux == parent_tag(h, rec) &&
        (rec.kind != node_kind::Object || rec.run_count() == 0) {
        return ic.value;
    }
    if ic.mode == field_mode::ArrayLength && rec.kind == node_kind::Array {
        return number(rec.length);
    }
    return js_hole();
}

inline fn aot_prop_hit_lazy(h_in: const Heap&, ic: const jit::AotPropIC&, receiver: Value) -> Value {
    let h .= heap_view(h_in);
    if !receiver.is_object() || lazy_function(h, receiver.id()) { return js_hole(); }
    return aot_prop_hit(h, ic, receiver);
}

inline fn aot_global_hit(owner: const Job&, ic: const jit::AotPropIC&) -> Value {
    let job .= job_const_view(owner);
    let h .= job.heap;
    if ic.mode == field_mode::OwnShape && ic.reclaim == (h.reclaims as u32) && !job.lexicals.is_object() && h.global.is_object() {
        let gn .= node(h, h.global.id());
        if !gn.initialized() && gn.shape_id() == ic.shape && gn.run_count() == 0 {
            let v = shaped_value(h, gn, ic.aux);
            return if !v.is_accessor() { v } else { js_hole() };
        }
    }
    return js_hole();
}

inline fn aot_can_direct(owner: const Job&, cache: jit::Cache&, callee: Value, expected_fid: i64) -> bool {
    let job .= job_const_view(owner);
    let c .= owner_ref(cache);
    let h .= job.heap;
    if !callee.is_object() { return false; }
    let tid: i64 = callee.id();
    if tid >= h.nodes.len || (tid < h.intrinsics.len && h.intrinsics[tid] != Intrinsic.None) { return false; }
    let tn .= node(h, tid);
    if tn.kind == node_kind::Closure && tn.function == expected_fid &&
        c.aot_depth < aot_max_depth && job.frames.len + c.aot_depth + 2 < h.limits.frames && !h.reclaim && c.aot_steps_left > 0 {
        if c.aot_report || c.report { c.aot_direct_calls += 1; }
        return true;
    }
    return false;
}

inline fn aot_is_function(h_in: const Heap&, v: Value) -> bool {
    let h .= heap_view(h_in);
    if !v.is_object() { return false; }
    let k = node(h, v.id()).kind;
    return k == node_kind::Closure || k == node_kind::Builtin || k == node_kind::BoundFunction ||
        (k == node_kind::Proxy && proxy_callable(h, v));
}

fn aot_strict_eq_slow(owner: Job&, cache: jit::Cache&, x: Value, y: Value) -> bool {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let yes = equal(h, x, y);
    if h.fault != Fault.None { aot_capture_fault(job, cache); return false; }
    return yes;
}

recursive fn aot_binary(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&,
    op:    u8, x: Value, y: Value,
) -> Value {
    if x.is_number() && y.is_number() {
        return arithmetic(op, x.num(), y.num());
    }
    if op == opcode::LooseEq && (x.is_null() || x.is_undefined() || y.is_null() || y.is_undefined()) &&
        !x.is_bigint() && !y.is_bigint() {
        return boolean((x.is_null() || x.is_undefined()) && (y.is_null() || y.is_undefined()));
    }
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    var a = x; var b = y;
    if (a.is_object() || b.is_object()) && binary_converts(h, op, a, b) {
        job.operands.push(a); job.operands.push(b);
        start_convert(job, binary_hint(op), false, 2, 2);
        if h.fault != Fault.None {
            aot_capture_fault(job, cache);
            job.operands.resize(orig_ob);
            return js_undefined();
        }
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) {
            return js_undefined();
        }
        a = job.operands[orig_ob];
        b = job.operands[orig_ob + 1];
        job.operands.resize(orig_ob);
    }
    let v = binary_value(h, op, a, b);
    if h.fault == Fault.TypeError && op == opcode::Plus { symbol_detail(job, op, a, b); }
    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return v;
}

recursive fn aot_unary(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&,
    op:    u8, v_in: Value,
) -> Value {
    if v_in.is_number() { return number(unary_number(op, v_in.num())); }
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    var v = v_in;
    if v.is_bigint() {
        let r = big_unary(h, op, v);
        if h.fault == Fault.TypeError { type_error(job, "Cannot convert a BigInt value to a number"); }
        if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
        return r;
    }
    if convertible(h, v) {
        job.operands.push(v);
        start_convert(job, Hint.Number, true, 1, 1);
        if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) { return js_undefined(); }
        v = job.operands[orig_ob];
        job.operands.resize(orig_ob);
        if v.is_number() { return number(unary_number(op, v.num())); }
        if v.is_bigint() {
            let r = big_unary(h, op, v);
            if h.fault == Fault.TypeError { type_error(job, "Cannot convert a BigInt value to a number"); }
            if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
            return r;
        }
    }
    let n = numeric(h, v);
    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return number(unary_number(op, n));
}

recursive fn aot_numeric2(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&,
    a_in:  Value, b_in: Value,
) -> Value, Value {
    if a_in.is_number() && b_in.is_number() { return a_in, b_in; }
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    var a = a_in; var b = b_in;
    if convertible(h, a) || convertible(h, b) {
        job.operands.push(a); job.operands.push(b);
        start_convert(job, Hint.Number, true, 2, 2);
        if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(), js_undefined(); }
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) { return js_undefined(), js_undefined(); }
        a = job.operands[orig_ob]; b = job.operands[orig_ob + 1];
        job.operands.resize(orig_ob);
    }
    let x = if a.is_bigint() { a } else { number(numeric(h, a)) };
    let y = if b.is_bigint() { b } else { number(numeric(h, b)) };
    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(), js_undefined(); }
    return x, y;
}

// Per-site IC miss handler for GetField. Populates c.aot_prop_ic[ic_id] from
// h.field_cache when read_named succeeds on a cacheable receiver.
recursive fn aot_get_named_miss(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&,
    ic_id: i64, site_pc: i64, receiver: Value, name: Value,
) -> Value {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let h .= job.heap;
    if h.field_cache.len != 0 {
        let v = read_named(job, site_pc, receiver, name);
        if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
        if !v.is_hole() {
            if ic_id >= 0 && ic_id < c.aot_prop_ic.len && receiver.is_object() {
                let o = receiver.id();
                let rec .= node(h, o);
                if rec.kind != node_kind::Proxy && !lazy_function(h, o) {
                    let fc .= h.field_cache[field_index(site_pc, field_family(rec, name, false))];
                    if fc.site == (site_pc as u32) && fc.kind == rec.kind &&
                        (fc.mode == field_mode::OwnShape || fc.mode == field_mode::ProtoValue || fc.mode == field_mode::ArrayLength) {
                        c.aot_prop_ic[ic_id] = jit::AotPropIC {
                            value:   fc.value, shape: fc.shape, aux: fc.aux, aux2: fc.aux2,
                            reclaim: h.reclaims as u32, mode: fc.mode, kind: fc.kind,
                        };
                    }
                }
            }
            return v;
        }
    }
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    job.operands.push(receiver);
    get_property(job, name, true);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_get_named(
    owner:   Job&, loops: LoopCache&, cache: jit::Cache&,
    site_pc: i64, receiver: Value, name: Value,
) -> Value {
    return aot_get_named_miss(owner, loops, cache, -1, site_pc, receiver, name);
}

recursive fn aot_set_named(
    owner:   Job&, loops: LoopCache&, cache: jit::Cache&,
    site_pc: i64, object: Value, name: Value, value: Value, strict: bool,
) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if h.field_cache.len != 0 && job.protected_nodes == 0 && !job.root_receiver.is_object() {
        var wr: i64 = 0; var wu: i64 = 0; var wl: i64 = 1000000;
        let wrote = write_field(job, site_pc, object, name, value, -1, wr, wu, wl);
        if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
        if wrote { return value; }
    }
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    job.operands.push(object);
    set_property(job, value, name, false, strict);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_get_elem(
    owner:   Job&, loops: LoopCache&, cache: jit::Cache&,
    site_pc: i64, object: Value, index_val: Value,
) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if index_val.is_string() && h.field_cache.len != 0 {
        let r = read_field(h, site_pc, object, index_val, true);
        if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
        if !r.is_hole() { return r; }
    }
    let i = number_index(index_val);
    if i >= 0 && dense_access(job, object) {
        let e, _ = own_element(h, object, i);
        return e;
    }
    if object_hit(job, object, i) {
        return slot(h, node(h, object.id()).start + i);
    }
    if i >= 0 && direct_number_view(job, object) {
        let view .= node(h, object.id());
        return if i < view_count(view) { number(view_number(h, view, i)) } else { js_undefined() };
    }
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    var kv = index_val;
    if key_converts(h, object, kv) {
        job.operands.push(object); job.operands.push(kv);
        start_convert(job, Hint.String, false, 1, 1);
        if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) { return js_undefined(); }
        kv = job.operands[orig_ob + 1];
        job.operands.resize(orig_ob);
    }
    if object.tag() <= value_tag::Null {
        base_error(job, object, js_undefined(), false, false);
        aot_capture_fault(job, cache);
        return js_undefined();
    }
    let k = key(h, kv);
    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    job.operands.push(object);
    get_property(job, k, false);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_set_elem(
    owner:  Job&, loops: LoopCache&, cache: jit::Cache&,
    object: Value, index_val: Value, value: Value, strict: bool,
) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    var kv = index_val;
    if key_converts(h, object, kv) {
        job.operands.push(object); job.operands.push(kv); job.operands.push(value);
        start_convert(job, Hint.String, false, 1, 2);
        if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) { return js_undefined(); }
        kv = job.operands[orig_ob + 1];
        job.operands.resize(orig_ob);
    }
    let i = number_index(kv);
    if i >= 0 && dense_access(job, object) && writable(job, object.id()) {
        if valid(h, value) { set_element(h, object, i, value); }
        if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
        return value;
    }
    if object_hit(job, object, i) && writable(job, object.id()) {
        if valid(h, value) { store_element(h, object.id(), i, value); }
        if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
        return value;
    }
    if i >= 0 && value.is_number() && direct_number_view(job, object) && writable(job, object.id()) && writable(job, node(h, object.id()).value.id()) {
        view_store(h, node(h, object.id()), i, value);
        if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
        return value;
    }
    let k = key(h, kv);
    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    job.operands.push(object);
    set_property(job, value, k, false, strict);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_get_global_miss(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&,
    ic_id: i64, site_pc: i64, k: Value, throws: bool,
) -> Value {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let h .= job.heap;
    let fast = read_global(job, site_pc, k);
    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    if !fast.is_hole() {
        if h.field_cache.len != 0 && ic_id >= 0 && ic_id < c.aot_prop_ic.len && !job.lexicals.is_object() && h.global.is_object() {
            let g .= node(h, h.global.id());
            if g.kind == node_kind::Object && !g.initialized() && g.run_count() == 0 {
                let fc .= h.field_cache[field_index(site_pc, g.shape_id())];
                if fc.site == (site_pc as u32) && fc.mode == field_mode::OwnShape && !fc.absent {
                    c.aot_prop_ic[ic_id] = jit::AotPropIC {
                        shape: fc.shape, aux: fc.aux, reclaim: h.reclaims as u32,
                        mode:  field_mode::OwnShape, kind: node_kind::Object,
                    };
                }
            }
        }
        return fast;
    }
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    get_global(job, k, throws);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

fn aot_read_cell(owner: Job&, cache: jit::Cache&, c: Value) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if c.is_object() && c.id() < h.nodes.len {
        let row .= node(h, c.id());
        if row.kind == node_kind::Binding && row.initialized() { return row.value; }
    }
    let orig_ob = job.operands.len;
    job.operands.push(c);
    cell(job, opcode::CellGet);
    if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
    let res = job.operands.pop();
    return res;
}

fn aot_init_cell(owner: Job&, cache: jit::Cache&, c: Value, v: Value) {
    let job .= owner_ref(owner);
    let orig_ob = job.operands.len;
    job.operands.push(c); job.operands.push(v);
    cell(job, opcode::CellInit);
    job.operands.resize(orig_ob);
    if job.heap.fault != Fault.None { aot_capture_fault(job, cache); }
}

fn aot_write_cell(owner: Job&, cache: jit::Cache&, c: Value, v: Value) {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if c.is_object() && c.id() < h.nodes.len {
        let row .= node(h, c.id());
        if row.kind == node_kind::Binding && row.initialized() && !row.immutable() && writable(job, c.id()) {
            node_mut(h, c.id()).value = v;
            return;
        }
    }
    let orig_ob = job.operands.len;
    job.operands.push(c); job.operands.push(v);
    cell(job, opcode::CellSet);
    job.operands.resize(orig_ob);
    if h.fault != Fault.None { aot_capture_fault(job, cache); }
}

fn aot_new_cell(owner: Job&, cache: jit::Cache&, immutable: bool, sealable: bool) -> Value {
    let job .= owner_ref(owner);
    let v = allocate(job.heap, Node { kind: node_kind::Binding, flags: if immutable { node_flag::Immutable } else { 0 }, length: if sealable { binding_mode::Sealable } else { binding_mode::Ordinary } });
    if job.heap.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return v;
}

fn aot_new_object(owner: Job&, cache: jit::Cache&, bare: bool) -> Value {
    let job .= owner_ref(owner);
    let v = allocate(job.heap, if bare { Node { kind: node_kind::Object }.with_parent(NodeLink.Null) } else { Node { kind: node_kind::Object } });
    if job.heap.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return v;
}

fn aot_new_array(owner: Job&, cache: jit::Cache&) -> Value {
    let job .= owner_ref(owner);
    let v = allocate(job.heap, Node { kind: node_kind::Array });
    if job.heap.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return v;
}

recursive fn aot_append(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&,
    arr:   Value, val: Value,
) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if dense(job, arr) && writable(job, arr.id()) {
        let end = node(h, arr.id()).length;
        if valid(h, val) { set_element(h, arr, end, val); }
        if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
        return arr;
    }
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    job.operands.push(arr);
    let k = if valid(h, arr) && arr.is_object() && node(h, arr.id()).kind == node_kind::Array { key(h, number(node(h, arr.id()).length)) } else { h.fault = Fault.TypeError; js_undefined() };
    set_property(job, val, k, true, true);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

fn aot_append_hole(owner: Job&, cache: jit::Cache&, arr: Value) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if !dense(job, arr) { h.fault = Fault.TypeError; aot_capture_fault(job, cache); return js_undefined(); }
    if !writable(job, arr.id()) { image_write(job, js_undefined(), "an array's elements"); aot_capture_fault(job, cache); return js_undefined(); }
    if !array_length(h, arr, number((node(h, arr.id()).length as f64) + 1)) { aot_capture_fault(job, cache); return js_undefined(); }
    return arr;
}

recursive fn aot_define_named(
    owner:   Job&, loops: LoopCache&, cache: jit::Cache&,
    site_pc: i64, obj: Value, key_val: Value, val: Value, half: u8,
) -> Value {
    let job .= owner_ref(owner);
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    job.operands.push(obj);
    if half == 0 { literal_field(job, site_pc, key_val, val); }
    else { define_field(job, key_val, val, half); }
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_define_elem(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&,
    obj:   Value, key_in: Value, val: Value, half: u8,
) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    var kv = key_in;
    if key_converts(h, obj, kv) {
        job.operands.push(obj); job.operands.push(kv); job.operands.push(val);
        start_convert(job, Hint.String, false, 1, 2);
        if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) { return js_undefined(); }
        kv = job.operands[orig_ob + 1];
        job.operands.resize(orig_ob);
    }
    let k = key(h, kv);
    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    job.operands.push(obj);
    define_field(job, k, val, half);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

fn aot_closure(owner: Job&, cache: jit::Cache&, child_fid: i64, caps_base: i64, caps_len: i64, home: Value) -> Value {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let v = closure(job.heap, child_fid, c.aot_args[caps_base..(caps_base + caps_len)], home);
    if job.heap.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return v;
}

fn aot_typeof(owner: Job&, cache: jit::Cache&, v: Value) -> Value {
    let job .= owner_ref(owner);
    let r = type_name(job.heap, v);
    if job.heap.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return r;
}

recursive fn aot_to_string(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&, v_in: Value,
) -> Value {
    if v_in.is_string() { return v_in; }
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    var v = v_in;
    if convertible(h, v) {
        job.operands.push(v);
        start_convert(job, Hint.String, false, 1, 1);
        if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) { return js_undefined(); }
        v = job.operands[orig_ob];
        job.operands.resize(orig_ob);
        if v.is_string() { return v; }
    }
    if v.is_object() && valid(h, v) {
        unsupported_detail(job, "ToString of a light-cljs runtime value");
        aot_capture_fault(job, cache);
        return js_undefined();
    }
    let r = to_string(h, v);
    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return r;
}

fn aot_this(owner: Job&, cache: jit::Cache&, receiver: Value, strict: bool, sloppy: bool) -> Value {
    if receiver.is_object() || !sloppy || strict { return receiver; }
    let job .= owner_ref(owner);
    if receiver.is_undefined() || receiver.is_null() { return job.heap.global; }
    let boxed = to_object(job, receiver);
    if job.heap.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
    return boxed;
}

fn aot_make_arguments(
    owner: Job&, cache: jit::Cache&, fid: i64, callee: Value, argc: i64,
    a0:    Value, a1: Value, a2: Value, a3: Value, extra_base: i64, rest: bool, skip: i64,
) -> Value {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let h .= job.heap;
    let orig_lb = job.locals.len;
    let orig_ob = job.operands.len;
    let f .= h.code.functions[fid];
    let fake_lb = orig_lb - f.locals;
    for i in argc {
        job.locals.push(aot_arg(argc, a0, a1, a2, a3, c.aot_args, extra_base, i));
    }
    let here = Frame { function: fid, pc: f.start, local_base: fake_lb, operand_base: orig_ob, callee: callee, receiver: js_undefined(), argument_count: argc };
    arguments(job, here, f, rest, skip);
    job.locals.resize(orig_lb);
    if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
    let res = job.operands[orig_ob];
    job.operands.resize(orig_ob);
    return res;
}

fn aot_regexp(owner: Job&, cache: jit::Cache&, fid: i64, rel_pc: i64, flags_str: Value) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_ob = job.operands.len;
    let at = h.code.functions[fid].start + rel_pc;
    regexp_literal(job, at, flags_str);
    if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
    let res = job.operands[orig_ob];
    job.operands.resize(orig_ob);
    return res;
}

recursive fn aot_instanceof(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&, x: Value, target: Value,
) -> Value {
    let job .= owner_ref(owner);
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    job.operands.push(x); job.operands.push(target);
    instanceof_op(job);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_in(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&, k_in: Value, obj: Value,
) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    var kv = k_in;
    if obj.is_object() && convertible(h, kv) {
        job.operands.push(kv); job.operands.push(obj);
        start_convert(job, Hint.String, false, 1, 2);
        if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) { return js_undefined(); }
        kv = job.operands[orig_ob];
        job.operands.resize(orig_ob);
    }
    job.operands.push(kv); job.operands.push(obj);
    in_op(job);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_delete(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&, obj: Value, k_in: Value, strict: bool,
) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    var kv = k_in;
    if key_converts(h, obj, kv) {
        job.operands.push(obj); job.operands.push(kv);
        start_convert(job, Hint.String, false, 1, 1);
        if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) { return js_undefined(); }
        kv = job.operands[orig_ob + 1];
        job.operands.resize(orig_ob);
    }
    job.operands.push(obj); job.operands.push(kv);
    delete_op(job, strict);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_get_iterator(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&, iterable: Value, asynchronous: bool,
) -> Value {
    let job .= owner_ref(owner);
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    job.operands.push(iterable);
    get_iterator_op(job, asynchronous);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

// Fast-path for-of GetIterator on ordinary dense arrays (matches iterators::array_iteration_record).
fn aot_array_iter_record(owner: Job&, cache: jit::Cache&, a: Value, next_key: Value) -> bool, Value, Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if !a.is_object() || node(h, a.id()).kind != node_kind::Array || a == job.root_receiver ||
        a.id() < job.protected_nodes || node(h, a.id()).key_count() != 0 ||
        prototype(h, a.id()) != object(array_prototype_row()) {
        return false, js_undefined(), js_undefined();
    }
    let symbol = find_own(h, array_prototype_row(), symbol_value(well_known::Iterator));
    if !symbol.found || !symbol.value.is_object() || node(h, symbol.value.id()).kind != node_kind::Builtin ||
        !builtin_code_is(node(h, symbol.value.id()).function, Builtin.ArrayPrototypeValues) {
        return false, js_undefined(), js_undefined();
    }
    let next = find_own(h, array_iterator_prototype_row(), next_key);
    if !next.found || next.value.is_accessor() || is_pending(next.value) {
        return false, js_undefined(), js_undefined();
    }
    let cursor = new_cursor(job, a, iteration::Values);
    if h.fault != Fault.None {
        aot_capture_fault(job, cache);
        return false, js_undefined(), js_undefined();
    }
    return true, next.value, cursor;
}

// Fast-path for-of CallIterNext on ordinary ArrayIterator cursors.
// Returns (0=Miss, 1=Item, 2=Done), item_value.
fn aot_array_iter_step(owner: Job&, cursor: Value, next: Value) -> i64, Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if !next.is_object() || node(h, next.id()).kind != node_kind::Builtin ||
        !builtin_code_is(node(h, next.id()).function, Builtin.ArrayIteratorPrototypeNext) ||
        !is_cursor(h, cursor, false) || !writable(job, cursor.id()) ||
        node(h, cursor.id()).function == iteration::Entries {
        return 0, js_undefined();
    }
    let a = node(h, cursor.id()).value;
    let i: i64 = node(h, cursor.id()).length;
    if !a.is_undefined() && (!a.is_object() || node(h, a.id()).kind != node_kind::Array) {
        return 0, js_undefined();
    }
    if a.is_undefined() || i >= node(h, a.id()).length {
        node_mut(h, cursor.id()).value = js_undefined();
        return 2, js_undefined();
    }
    if i + 1 >= 4294967295 { return 0, js_undefined(); }
    var value = number(i);
    if node(h, cursor.id()).function == iteration::Values {
        if node(h, a.id()).initialized() || i >= node(h, a.id()).count { return 0, js_undefined(); }
        value = array_slot(h, node(h, a.id()), i);
        if value.is_hole() || value.is_accessor() { return 0, js_undefined(); }
    }
    node_mut(h, cursor.id()).length = (i + 1) as u32;
    return 1, value;
}

fn aot_require_object(owner: Job&, cache: jit::Cache&, v: Value) {
    let job .= owner_ref(owner);
    if !form_value(job.heap, v).is_object() {
        type_error(job, "iterator must return an object");
        aot_capture_fault(job, cache);
    }
}

fn aot_require_coercible(owner: Job&, cache: jit::Cache&, v: Value) {
    let job .= owner_ref(owner);
    if v.tag() <= value_tag::Null {
        type_error(job, "cannot convert to object");
        aot_capture_fault(job, cache);
    }
}

fn aot_check_spread(owner: Job&, cache: jit::Cache&, a: Value) {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if !a.is_object() || node(h, a.id()).kind != node_kind::Array { h.fault = Fault.TypeError; aot_capture_fault(job, cache); return; }
    if node(h, a.id()).length > 65535 { h.fault = Fault.RangeError; aot_capture_fault(job, cache); }
}

recursive fn aot_for_in_start(owner: Job&, loops: LoopCache&, cache: jit::Cache&, obj: Value) -> Value {
    let job .= owner_ref(owner);
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    job.operands.push(obj);
    for_in_start(job);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_for_in_next(owner: Job&, loops: LoopCache&, cache: jit::Cache&, state: Value) -> Value, Value {
    let job .= owner_ref(owner);
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    job.operands.push(state);
    for_in_next(job);
    if job.heap.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(), js_undefined(); }
    if job.frames.len > orig_frames && !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h) {
        return js_undefined(), js_undefined();
    }
    let a = job.operands[orig_ob];
    let b = job.operands[orig_ob + 1];
    job.operands.resize(orig_ob);
    return a, b;
}

recursive fn aot_to_property_key(owner: Job&, loops: LoopCache&, cache: jit::Cache&, obj: Value, k_in: Value) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    var kv = k_in;
    if key_converts(h, obj, kv) {
        job.operands.push(obj); job.operands.push(kv);
        start_convert(job, Hint.String, false, 1, 1);
        if h.fault != Fault.None { aot_capture_fault(job, cache); job.operands.resize(orig_ob); return js_undefined(); }
        if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true) { return js_undefined(); }
        kv = job.operands[orig_ob + 1];
        job.operands.resize(orig_ob);
    }
    job.operands.push(obj);
    job.operands.push(kv);
    to_property_key(job);
    let res = aot_settle_op(job, loops, cache, orig_frames, orig_ob + 1, orig_lb, orig_h, true);
    job.operands.resize(orig_ob);
    return res;
}

recursive fn aot_own_keys(owner: Job&, loops: LoopCache&, cache: jit::Cache&, obj: Value) -> Value {
    let job .= owner_ref(owner);
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    job.operands.push(obj);
    own_keys_op(job);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_is_enumerable(owner: Job&, loops: LoopCache&, cache: jit::Cache&, obj: Value, k: Value) -> Value {
    let job .= owner_ref(owner);
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    job.operands.push(obj); job.operands.push(k);
    is_enumerable(job);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_copy_data(owner: Job&, loops: LoopCache&, cache: jit::Cache&, dst: Value, src: Value) -> Value {
    let job .= owner_ref(owner);
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    job.operands.push(dst); job.operands.push(src);
    copy_data(job);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_set_proto(owner: Job&, loops: LoopCache&, cache: jit::Cache&, obj: Value, proto: Value) -> Value {
    let job .= owner_ref(owner);
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    job.operands.push(obj); job.operands.push(proto);
    set_proto(job);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

recursive fn aot_global_op(owner: Job&, loops: LoopCache&, cache: jit::Cache&, op: u8, k: Value, val: Value, has_val: bool, strict: bool) -> Value {
    let job .= owner_ref(owner);
    let orig_frames = job.frames.len; let orig_ob = job.operands.len; let orig_lb = job.locals.len; let orig_h = job.handlers.len;
    if has_val { job.operands.push(val); }
    global_op(job, op, k, strict, false);
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

fn aot_throw_error(owner: Job&, cache: jit::Cache&, kind: u8, fid: i64) {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let f .= h.code.functions[fid];
    let saved_floor = job.aot_floor;
    job.aot_floor = max(1, job.frames.len);
    throw_error(job, kind, f.start, fid);
    job.aot_floor = saved_floor;
    if !job.aot_exc.is_hole() {
        let c .= owner_ref(cache);
        c.aot_exc = job.aot_exc;
        job.aot_exc = js_hole();
        c.aot_status = aot_status::Throw;
        c.aot_throws += 1;
        return;
    }
    aot_capture_fault(job, cache);
}

// Fast-path Construct: tries initialize_fields directly before falling back to aot_call_slow.
recursive fn aot_construct(
    owner:  Job&, loops: LoopCache&, cache: jit::Cache&,
    callee: Value, argc: i64,
    a0:     Value, a1: Value, a2: Value, a3: Value, extra_base: i64,
) -> Value {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let h .= job.heap;
    if job.inline_calls && h.initializers.len != 0 && callee.is_object() && callee.id() < h.nodes.len {
        let cid: i64 = callee.id();
        if node(h, cid).kind == node_kind::Closure && !lazy_function(h, cid) {
            let p = find_own(h, cid, h.intrinsic_keys.prototype_name);
            if p.found && !p.value.is_accessor() && !is_pending(p.value) && p.value.is_object() {
                let id: i64 = node(h, cid).function;
                let code .= h.code;
                let body .= code.functions[id];
                if body.strict && (body.kind == constructor::Ordinary || body.kind == constructor::BaseClass) &&
                    !body.generator && !body.asynchronous && body.count >= 6 && body.count <= 44 &&
                    (id >= code.cold.len || code.cold[id] == 0) && job.frames.len < h.limits.frames &&
                    body.locals + argc + code.heights[id] <= h.limits.stack - job.locals.len - job.operands.len {
                    let orig_ob = job.operands.len;
                    job.operands.push(callee);
                    for i in argc { job.operands.push(aot_arg(argc, a0, a1, a2, a3, c.aot_args, extra_base, i)); }
                    let ok = initialize_fields(job, callee, p.value, orig_ob, id);
                    if ok && h.fault == Fault.None {
                        let res = job.operands[orig_ob];
                        job.operands.resize(orig_ob);
                        return res;
                    }
                    job.operands.resize(orig_ob);
                    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
                }
            }
        }
    }
    return aot_call_slow(job, loops, cache, callee, js_undefined(), argc, a0, a1, a2, a3, extra_base, false, true);
}

// Slow path for Call / CallMethod / Construct calls from AOT code.
recursive fn aot_call_slow(
    owner:     Job&, loops: LoopCache&, cache: jit::Cache&,
    callee:    Value, receiver: Value, argc: i64,
    a0:        Value, a1: Value, a2: Value, a3: Value, extra_base: i64,
    is_method: bool, is_construct: bool,
) -> Value {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let h .= job.heap;
    if c.aot_report || c.report { c.aot_slow_calls += 1; }
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    if is_method && !is_construct { job.operands.push(receiver); }
    job.operands.push(callee);
    for i in argc {
        job.operands.push(aot_arg(argc, a0, a1, a2, a3, c.aot_args, extra_base, i));
    }
    if is_construct {
        var used: i64 = 0;
        let base = orig_ob;
        if constructible(h, callee) {
            call_for_aot(job, orig_ob, argc, false);
        } else {
            let first = base + 1;
            if coerces(h, callee, js_undefined(), job.operands[first..], true) {
                start_coerce(job, callee, js_undefined(), job.operands[first..], base, true, callee);
            } else if argc == 1 && direct_collection(job, callee, -1, used) {
                // done in place
            } else {
                construct(job, argc);
            }
        }
    } else {
        loop {
            let demanded = demand_call(job, argc, is_method);
            if h.fault != Fault.None { break; }
            if !demanded {
                call_for_aot(job, orig_ob, argc, is_method);
                break;
            }
            if !aot_drain_nested(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h) {
                return js_undefined();
            }
        }
    }
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

// Execute a Call or CallMethod from job.operands[base..] without assuming frames[top].pc.
fn call_for_aot(owner: Job&, base: i64, argc: i64, method: bool) {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let callee = job.operands[base + (if method { 1 } else { 0 })];
    let first = job.operands.len - argc;
    if callee.is_object() && node(h, callee.id()).kind == node_kind::Closure {
        let receiver = if method { job.operands[base] } else { js_undefined() };
        if try_intrinsic(job, callee, receiver, first, base) { return; }
        if enter_closure(job, callee, receiver, job.operands[first..], false, base) { job.operands.resize(base); }
        return;
    }
    if method && callee == h.call_method {
        let target = job.operands[base];
        if target.is_object() && node(h, target.id()).kind == node_kind::Closure {
            let this_v = if argc > 0 { job.operands[base + 2] } else { js_undefined() };
            let f2 = min(base + 3, job.operands.len);
            if try_intrinsic(job, target, this_v, f2, base) { return; }
            if enter_closure(job, target, this_v, job.operands[f2..], false, base) { job.operands.resize(base); }
            return;
        }
    }
    if job.inline_calls && callee.is_object() && node(h, callee.id()).kind == node_kind::Builtin {
        let id = node(h, callee.id()).function;
        let v = if method && id < BUILTINS.len { quick_method(job, BUILTINS[id].which, job.operands[base], job.operands[first..]) } else { js_hole() };
        if !v.is_hole() || h.fault != Fault.None {
            job.operands.resize(base); job.operands.push(v);
            return;
        }
        let scalar = scalar_call(h, id, job.operands[first..]);
        if !scalar.is_hole() {
            job.operands.resize(base); job.operands.push(scalar);
            return;
        }
    }
    call(job, job.frames.len - 1, 0, argc, method);
}

recursive fn aot_call_spread(
    owner:  Job&, loops: LoopCache&, cache: jit::Cache&,
    callee: Value, receiver: Value, arr: Value, is_method: bool, is_construct: bool,
) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if !arr.is_object() || node(h, arr.id()).kind != node_kind::Array { h.fault = Fault.TypeError; aot_capture_fault(job, cache); return js_undefined(); }
    let len: i64 = node(h, arr.id()).length;
    if len > 65535 { h.fault = Fault.RangeError; aot_capture_fault(job, cache); return js_undefined(); }
    let orig_frames = job.frames.len;
    let orig_ob = job.operands.len;
    let orig_lb = job.locals.len;
    let orig_h = job.handlers.len;
    if is_method && !is_construct { job.operands.push(receiver); }
    job.operands.push(callee);
    for i in len {
        let e, _ = own_element(h, arr, i);
        job.operands.push(e);
    }
    if is_construct {
        var used: i64 = 0;
        if constructible(h, callee) { call_for_aot(job, orig_ob, len, false); }
        else {
            let first = orig_ob + 1;
            if coerces(h, callee, js_undefined(), job.operands[first..], true) { start_coerce(job, callee, js_undefined(), job.operands[first..], orig_ob, true, callee); }
            else if len == 1 && direct_collection(job, callee, -1, used) {}
            else { construct(job, len); }
        }
    } else {
        call_for_aot(job, orig_ob, len, is_method);
    }
    return aot_settle_op(job, loops, cache, orig_frames, orig_ob, orig_lb, orig_h, true);
}

// Materialize all unwound AOT frames (in reverse: outermost first) + any saved tail frames onto job.
fn aot_finish_deopt(owner: Job&, cache: jit::Cache&) {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let h .= job.heap;
    let code .= h.code;
    let n = c.aot_deopt_frames.len;
    for k in n {
        let df = c.aot_deopt_frames[n - 1 - k];
        if df.fid < code.cold.len && code.cold[df.fid] != 0 {
            let wc = job.writable_code;
            if wc { assert(thaw(wc, df.fid)); }
            else { h.fault = Fault.InvalidState; break; }
        }
        let f .= code.functions[df.fid];
        let lb = job.locals.len;
        let ob = job.operands.len;
        for i in df.locals_len { job.locals.push(c.aot_deopt_vals[df.locals_start + i]); }
        for i in df.args_len { job.locals.push(c.aot_deopt_vals[df.args_start + i]); }
        for i in df.ops_len { job.operands.push(c.aot_deopt_vals[df.ops_start + i]); }
        let frame_idx = job.frames.len;
        let rel = if k == n - 1 && c.aot_deopt_reexec && df.rel_pc > 0 { df.rel_pc - 1 } else { df.rel_pc };
        job.frames.push(Frame {
            function:       df.fid, pc: f.start + rel,
            local_base:     lb, operand_base: ob,
            callee:         df.callee, receiver: df.receiver,
            argument_count: df.argc, input: js_undefined(),
        });
        for i in df.handlers_len {
            var hh = c.aot_deopt_handlers[df.handlers_start + i];
            hh.frame = frame_idx;
            if hh.kind == HandlerKind.Catch || hh.kind == HandlerKind.Finally || hh.kind == HandlerKind.Jump {
                hh.pc = f.start + hh.pc;
            }
            hh.locals = lb + df.locals_len + df.args_len;
            hh.operands = ob + hh.operands;
            job.handlers.push(hh);
        }
    }
    if c.aot_tail_frames.len > 0 {
        let base_frame = job.frames.len;
        let base_lb = job.locals.len;
        let base_ob = job.operands.len;
        let df_off = base_frame - c.aot_tail_frame;
        let lb_off = base_lb - c.aot_tail_lb;
        let ob_off = base_ob - c.aot_tail_ob;
        for v in c.aot_tail_locals { job.locals.push(v); }
        for v in c.aot_tail_operands { job.operands.push(v); }
        for fr in c.aot_tail_frames {
            var nf = fr;
            nf.local_base += lb_off;
            nf.operand_base += ob_off;
            job.frames.push(nf);
        }
        for hh in c.aot_tail_handlers {
            var nh = hh;
            nh.frame += df_off;
            nh.locals += lb_off;
            nh.operands += ob_off;
            job.handlers.push(nh);
        }
        c.aot_tail_frames.clear();
        c.aot_tail_locals.clear();
        c.aot_tail_operands.clear();
        c.aot_tail_handlers.clear();
    }
    c.aot_deopt_frames.clear();
    c.aot_deopt_vals.clear();
    c.aot_deopt_handlers.clear();
    c.aot_deopt_reexec = false;
    c.aot_status = aot_status::Ok;
}
