// Emitted from crates/big-boy-pants-js/src/numeric_calls.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct InlineCall {
    pub callee: crate::value::Value,
    pub function: crate::source_vm::Function,
    pub pc: i64,
    pub base: i64,
    pub operands: i64,
    pub argc: i64,
}
unsafe impl bbp_rt::Pod for InlineCall {}
impl Default for InlineCall {
    fn default() -> Self {
        Self {
            callee: crate::value::Value::default(),
            function: crate::source_vm::Function::default(),
            pc: 0i64,
            base: 0i64,
            operands: 0i64,
            argc: 0i64,
        }
    }
}

pub fn resume_inline(job: &mut crate::source_vm::Job<'_>, cache: &mut crate::numeric_loop::LoopCache, allowance: i64) -> i64 {
    if (((job.frames).len() as i64) == 0i64) {
        crate::source_vm::invalidate_loops(cache);
        return -1i64;
    }
    let top = job.frames[(((job.frames).len() as i64).wrapping_sub(1i64)) as usize];
    if ((top.pc != cache.header) || (top.local_base != cache.base)) {
        crate::source_vm::invalidate_loops(cache);
        return -1i64;
    }
    let t: &mut crate::numeric_loop::NumericTrace = &mut cache.scratch[(0i64) as usize].trace;
    if (t.calls && !(allow_call_loop(&*(job)))) {
        crate::source_vm::invalidate_loops(cache);
        return 0i64;
    }
    if (allowance < t.steps) {
        return -1i64;
    }
    let (mut n, mut cost) = { let _a0 = crate::gs_std_std::min__i64(allowance, (job.heap.limits.steps).wrapping_sub(job.steps)); let _a1 = (job.heap.limits.work).wrapping_sub(job.heap.work); crate::numeric_loop::run_numeric_loop(t, job, _a0, _a1) };
    finish_inline(job, cache, allowance, n, cost);
    return n;
}

pub fn allow_call_loop(job: &crate::source_vm::Job<'_>) -> bool {
    
    return (((((job.inline_calls && (job.heap.limits.steps == 9223372036854775807i64)) && (job.heap.limits.work == 9223372036854775807i64)) && ((((job.frames).len() as i64)).wrapping_add(9i64) < job.heap.limits.frames)) && (((((job.locals).len() as i64)).wrapping_add(((job.operands).len() as i64))).wrapping_add(512i64) < job.heap.limits.stack)) && (job.protected_nodes == 0i64));
}

pub fn finish_inline(job: &mut crate::source_vm::Job<'_>, cache: &mut crate::numeric_loop::LoopCache, allowance: i64, n: i64, cost: i64) {
    let t: &mut crate::numeric_loop::NumericTrace = &mut cache.scratch[(0i64) as usize].trace;
    t.committed = (t.committed).wrapping_add(n);
    if ((n == 0i64) || ((allowance).wrapping_sub(n) >= t.steps)) {
        cache.inline_ready = false;
        cache.visited = (t.committed <= t.steps);
        cache.active = false;
    }
    job.steps = (job.steps).wrapping_add(n);
    job.heap.work = (job.heap.work).wrapping_add((n).wrapping_add(cost));
}

pub fn trace_key(h: &crate::source_vm::Heap, mut key: crate::value::Value) -> crate::value::Value {
    if (!(crate::value::is_string(key)) || (((h.keys).len() as i64) == 0i64)) {
        return crate::value::js_undefined();
    }
    let mut s: crate::source_vm::Str = { let _a0 = ((crate::value::sid(key)) as i64); crate::source_vm::header(h, _a0) };
    if s.key {
        return key;
    }
    if (s.len > 128u32) {
        return crate::value::js_undefined();
    }
    let mut hash: u32 = crate::source_vm::key_hash__cref_Heap_Str(h, s);
    let mut mask: i64 = (((h.keys).len() as i64)).wrapping_sub(1i64);
    let mut i: i64 = (((hash) as i64) & mask);
    while (h.keys[(i) as usize].row != crate::value::no_row()) {
        let mut slot: crate::source_vm::KeySlot = bbp_rt::idx_nobc(&(h.keys)[..], (i) as usize);
        if ((slot.hash == hash) && { let _a1 = crate::value::string_value(((slot.row) as i64)); crate::source_vm::same_text(h, _a1, key) }) {
            return crate::value::string_value(((slot.row) as i64));
        }
        i = ((i).wrapping_add(1i64) & mask);
    }
    return crate::value::js_undefined();
}

pub fn trace_cell(h: &crate::source_vm::Heap, mut cell: crate::value::Value) -> crate::value::Value {
    if !(crate::value::is_object(cell)) {
        return crate::value::js_hole();
    }
    let row: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(cell)) as i64); crate::source_vm::node(h, _a0) });
    if ((row.kind != 3i8) || !(crate::source_vm::initialized(&row))) {
        return crate::value::js_hole();
    }
    return row.value;
}

pub fn trace_field(h: &crate::source_vm::Heap, o: i64, mut k: crate::value::Value) -> crate::value::Value {
    let n: crate::source_vm::Node = *(crate::source_vm::node(h, o));
    if crate::source_vm::initialized(&n) {
        if (crate::source_vm::key_count(&n) > 4096u32) {
            return crate::value::js_hole();
        }
        let mut i: i64 = ((crate::source_vm::key_count(&n)) as i64);
        while (i > 0i64) {
            i = (i).wrapping_sub(1i64);
            let mut p: crate::source_vm::Property = crate::source_vm::dict_at(h, o, i);
            if (p.key == k) {
                return p.value;
            }
        }
    } else {
        let mut s: u32 = crate::source_vm::shape_id(&n);
        while (s != 0u32) {
            let item: crate::source_vm::Shape = *(crate::source_vm::shape_row(h, ((s) as i64)));
            if (item.key == k) {
                return { let _a0 = (((item.count).wrapping_sub(1u32)) as i64); crate::source_vm::slot_value(h, o, _a0) };
            }
            s = item.parent;
        }
    }
    return crate::value::js_hole();
}

pub fn record_calls(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, job: &mut crate::source_vm::Job<'_>, lb: i64, f: &crate::source_vm::Function, header_pc: i64) -> bool {
    
    if (((f.locals > 128u32) || ((lb).wrapping_add(((f.locals) as i64)) > ((job.locals).len() as i64))) || !(allow_call_loop(&*(job)))) {
        return false;
    }
    let mut outer: crate::source_vm::Frame = job.frames[((((job.frames).len() as i64)).wrapping_sub(1i64)) as usize];
    let mut frames: bbp_rt::InlineVec<InlineCall, 8> = bbp_rt::InlineVec::from_slice(&[InlineCall { callee: outer.callee, function: (*f), pc: header_pc, base: 0i64, operands: 0i64, argc: outer.argument_count, }]);
    for i in 0u32..(f.locals) {
        (r.slots).push(-1i64);
        (r.initial).push(-1i64);
    }
    let mut predicated_call: i64 = -1i64;
    let mut merge_end: i64 = -1i64;
    let mut condition: i64 = -1i64;
    while ((((t.steps < 224i64) && (((t.regs).len() as i64) < 128i64)) && (((t.code).len() as i64) < 128i64)) && (((r.stack).len() as i64) < 128i64)) {
        let mut top: i64 = (((frames).len() as i64)).wrapping_sub(1i64);
        let mut frame: InlineCall = frames[(top) as usize];
        let mut row: crate::source_vm::Function = frame.function;
        let mut pc: i64 = frame.pc;
        if ((pc < ((row.start) as i64)) || (pc >= (((row.start).wrapping_add(row.count)) as i64))) {
            return false;
        }
        if (pc == merge_end) {
            merge_end = -1i64;
        }
        frames[(top) as usize].pc = (frames[(top) as usize].pc).wrapping_add(1i64);
        let mut ins: crate::source_vm::Ins = job.heap.code.ins[(pc) as usize];
        t.steps = (t.steps).wrapping_add(1i64);
        match ins {
            crate::source_vm::Ins::Const { k: c__k, } => {
                struct _Payload { k: u16, }
                let c = _Payload { k: c__k, };
                if !({ let _a0 = job.heap.constants[((row.constants).wrapping_add(((c.k) as u32))) as usize]; inline_push(t, r, _a0) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::ConstTest { k: c__k, nullish: c__nullish, } => {
                struct _Payload { k: u16, nullish: bool, }
                let c = _Payload { k: c__k, nullish: c__nullish, };
                if !({ let _a1 = job.heap.constants[((row.constants).wrapping_add(((c.k) as u32))) as usize]; inline_push(t, r, _a1) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::Undefined => if !({ let _a2 = crate::value::js_undefined(); inline_push(t, r, _a2) }) {
                return false;
            },
            crate::source_vm::Ins::Load { .. } | crate::source_vm::Ins::LoadGetNamed { .. } | crate::source_vm::Ins::LoadGetNamedStore { .. } | crate::source_vm::Ins::LoadJumpUnless { .. } | crate::source_vm::Ins::LoadLoad { .. } | crate::source_vm::Ins::LoadConst { .. } => {
                let (_, _, mut slot_u32) = crate::source_vm::op_parts(ins);
                let mut index: i64 = (frame.base).wrapping_add(((slot_u32) as i64));
                if (r.slots[(index) as usize] < 0i64) {
                    if (top != 0i64) {
                        return false;
                    }
                    let mut v: crate::value::Value = job.locals[((lb).wrapping_add(index)) as usize];
                    let mut reg: i64 = inline_value(t, r, v);
                    if (reg < 0i64) {
                        return false;
                    }
                    r.slots[(index) as usize] = reg;
                    r.initial[(index) as usize] = reg;
                    { let _pv3 = crate::numeric_loop::LoopRead { slot: (lb).wrapping_add(index), reg: reg, original: v, }; (t.reads).push(_pv3) };
                }
                if ((r.types[(r.slots[(index) as usize]) as usize].kind == crate::numeric_loop::LoopType::Arguments) && (((pc).wrapping_add(1i64) >= (((row.start).wrapping_add(row.count)) as i64)) || ({ let _a4 = (pc).wrapping_add(1i64); crate::source_vm::op_code(&job.heap.code, _a4) } != 79i64))) {
                    return false;
                }
                { let _pv5 = bbp_rt::idx_nobc(&(r.slots)[..], (index) as usize); (r.stack).push(_pv5) };
            },
            crate::source_vm::Ins::Store { slot: s__slot, } => {
                struct _Payload { slot: u16, }
                let s = _Payload { slot: s__slot, };
                {
                    if (((r.stack).len() as i64) <= frame.operands) {
                        return false;
                    }
                    let mut src: i64 = (r.stack).pop_checked();
                    let mut index: i64 = (frame.base).wrapping_add(((s.slot) as i64));
                    if (merge_end < 0i64) {
                        r.slots[(index) as usize] = src;
                        continue;
                    }
                    let mut old: i64 = r.slots[(index) as usize];
                    if (old < 0i64) {
                        if ((top != 0i64) || (((t.regs).len() as i64) >= 127i64)) {
                            return false;
                        }
                        let mut incoming: crate::value::Value = job.locals[((lb).wrapping_add(index)) as usize];
                        if !(crate::value::is_number(incoming)) {
                            return false;
                        }
                        old = { let _a6 = crate::value::num(incoming); let _a7 = crate::numeric_loop::LoopType::Number; let _a8 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a6, _a7, _a8) };
                        r.initial[(index) as usize] = old;
                        { let _pv9 = crate::numeric_loop::LoopRead { slot: (lb).wrapping_add(index), reg: old, original: incoming, }; (t.reads).push(_pv9) };
                    }
                    if ((r.types[(src) as usize].kind != crate::numeric_loop::LoopType::Number) || (r.types[(old) as usize].kind != crate::numeric_loop::LoopType::Number)) {
                        return false;
                    }
                    let mut merged: i64 = { let _a10 = if (t.regs[(condition) as usize] != 0.0f64) {
                        t.regs[(src) as usize]
                    } else { t.regs[(old) as usize] }; let _a11 = crate::numeric_loop::LoopType::Number; let _a12 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a10, _a11, _a12) };
                    { let _pv13 = crate::numeric_loop::LoopIns { op: crate::numeric_loop::LoopOp::Select, a: src, b: old, out: merged, bound: condition, }; (t.code).push(_pv13) };
                    r.slots[(index) as usize] = merged;
                }
            },
            crate::source_vm::Ins::Capture { .. } | crate::source_vm::Ins::CaptureRead { .. } | crate::source_vm::Ins::CaptureReadLoad { .. } | crate::source_vm::Ins::CaptureReadConst { .. } | crate::source_vm::Ins::CapturePair { .. } => {
                let (_, _, mut cslot) = crate::source_vm::op_parts(ins);
                if !(crate::value::is_object(frame.callee)) {
                    return false;
                }
                let closure: crate::source_vm::Node = *({ let _a14 = ((crate::value::id(frame.callee)) as i64); crate::source_vm::node(&*(job.heap), _a14) });
                if (((closure.kind != 2i8) || (cslot >= closure.count)) || !({ let _a15 = { let _a16 = (((closure.start).wrapping_add(cslot)) as i64); crate::source_vm::slot(&*(job.heap), _a16) }; inline_push(t, r, _a15) })) {
                    return false;
                }
            },
            crate::source_vm::Ins::ReadCell => {
                let mut cell: crate::value::Value = r.types[((r.stack).pop_checked()) as usize].object;
                if !({ let _a17 = trace_cell(&*(job.heap), cell); inline_push(t, r, _a17) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::GetGlobal { k: g__k, throws: g__throws, } => {
                struct _Payload { k: u16, throws: bool, }
                let g = _Payload { k: g__k, throws: g__throws, };
                if !({ let _a18 = job.heap.constants[((row.constants).wrapping_add(((g.k) as u32))) as usize]; inline_global(t, r, &*(job), _a18) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::Global => if !({ let _a19 = job.heap.global; inline_push(t, r, _a19) }) {
                return false;
            },
            crate::source_vm::Ins::Arguments | crate::source_vm::Ins::ArgumentsStore { .. } => {
                if ((((((top == 0i64) || !(row.strict)) || (pc != ((row.start) as i64))) || (row.count < 2u32)) || ({ let _a20 = (pc).wrapping_add(1i64); crate::source_vm::op_code(&job.heap.code, _a20) } != 4i64)) || ((frame.operands).wrapping_add(((job.heap.code.heights[({ let _a21 = ((crate::value::id(frame.callee)) as i64); crate::source_vm::node(&*(job.heap), _a21) }.function) as usize]) as i64)) > 128i64)) {
                    return false;
                }
                let mut reg: i64 = { let _a22 = ((frame.argc) as f64); let _a23 = crate::numeric_loop::LoopType::Arguments; let _a24 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a22, _a23, _a24) };
                (r.stack).push(reg);
            },
            crate::source_vm::Ins::GetNamed { k: g__k, } => {
                struct _Payload { k: u16, }
                let g = _Payload { k: g__k, };
                {
                    let mut key: crate::value::Value = job.heap.constants[((row.constants).wrapping_add(((g.k) as u32))) as usize];
                    let mut a: i64 = (r.stack).pop_checked();
                    if (r.types[(a) as usize].kind == crate::numeric_loop::LoopType::Arguments) {
                        let mut length: crate::value::Value = crate::source_vm::find_key(&*(job.heap), b"length" as &[u8]);
                        if (!(crate::value::is_string(length)) || !(crate::source_vm::same_text(&*(job.heap), key, length))) {
                            return false;
                        }
                        t.extra = (t.extra).wrapping_add(6i64);
                        let mut reg: i64 = { let _a25 = t.regs[(a) as usize]; let _a26 = crate::numeric_loop::LoopType::Number; let _a27 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a25, _a26, _a27) };
                        (r.stack).push(reg);
                    } else if (crate::value::is_object(r.types[(a) as usize].object) && ({ let _a28 = ((crate::value::id(r.types[(a) as usize].object)) as i64); crate::source_vm::node(&*(job.heap), _a28) }.kind == 1i8)) {
                        if !({ let _a29 = r.types[(a) as usize].object; inline_array_member(t, r, &*(job.heap), _a29, key) }) {
                            return false;
                        }
                    } else if (crate::value::is_object(r.types[(a) as usize].object) && ({ let _a30 = ((crate::value::id(r.types[(a) as usize].object)) as i64); crate::source_vm::node(&*(job.heap), _a30) }.kind == 38i8)) {
                        if !({ let _a31 = r.types[(a) as usize].object; inline_view_length(t, r, &*(job.heap), _a31, key) }) {
                            return false;
                        }
                    } else if !({ let _a32 = r.types[(a) as usize].object; inline_member(t, r, &*(job.heap), _a32, key) }) {
                        return false;
                    }
                }
            },
            crate::source_vm::Ins::GetIndexed => if !(inline_index(t, r, job)) {
                return false;
            },
            crate::source_vm::Ins::SetIndexed { .. } => if !(inline_element_store(t, r, job)) {
                return false;
            },
            crate::source_vm::Ins::SetNamed { k: s__k, strict: s__strict, } => {
                struct _Payload { k: u16, strict: bool, }
                let s = _Payload { k: s__k, strict: s__strict, };
                if !({ let _a33 = job.heap.constants[((row.constants).wrapping_add(((s.k) as u32))) as usize]; inline_store(t, r, &*(job), _a33) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::Dup | crate::source_vm::Ins::DupGetNamed { .. } | crate::source_vm::Ins::DupGetNamedLoad { .. } | crate::source_vm::Ins::DupStorePop { .. } | crate::source_vm::Ins::DupAnd { .. } | crate::source_vm::Ins::DupOr { .. } | crate::source_vm::Ins::DupPresent { .. } | crate::source_vm::Ins::DupNullish { .. } => {
                let mut a: i64 = r.stack[((((r.stack).len() as i64)).wrapping_sub(1i64)) as usize];
                (r.stack).push(a);
            },
            crate::source_vm::Ins::Pop => {
                (r.stack).pop_checked();
            },
            crate::source_vm::Ins::Binary { op: b__op, } => {
                struct _Payload { op: u8, }
                let b = _Payload { op: b__op, };
                if !({ let _a34 = b.op; trace_comparison(t, r, _a34) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::StrictEq | crate::source_vm::Ins::StrictEqJumpUnless { .. } | crate::source_vm::Ins::StrictEqNot | crate::source_vm::Ins::StrictEqNotBranch { .. } => if !(trace_comparison(t, r, 11u8)) {
                return false;
            },
            crate::source_vm::Ins::Unary { op: u__op, } => {
                struct _Payload { op: u8, }
                let u = _Payload { op: u__op, };
                if !({ let _a35 = u.op; crate::numeric_loop::record_unary(t, r, _a35) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::TypeOf => {
                if (((pc).wrapping_add(2i64) >= (((row.start).wrapping_add(row.count)) as i64)) || (((r.stack).len() as i64) <= frame.operands)) {
                    return false;
                }
                let mut value: crate::numeric_loop::LoopReg = r.types[((r.stack).pop_checked()) as usize];
                let mut constant: crate::value::Value = match job.heap.code.ins[((pc).wrapping_add(1i64)) as usize] {
                    crate::source_vm::Ins::Const { k: c__k, } => {
                        struct _Payload { k: u16, }
                        let c = _Payload { k: c__k, };
                        job.heap.constants[((row.constants).wrapping_add(((c.k) as u32))) as usize]
                    },
                    crate::source_vm::Ins::ConstTest { k: c__k, nullish: c__nullish, } => {
                        struct _Payload { k: u16, nullish: bool, }
                        let c = _Payload { k: c__k, nullish: c__nullish, };
                        job.heap.constants[((row.constants).wrapping_add(((c.k) as u32))) as usize]
                    },
                    _ => crate::value::js_undefined(),
                };
                let mut eq: bool = ({ let _a36 = (pc).wrapping_add(2i64); crate::source_vm::op_code(&job.heap.code, _a36) } == 11i64);
                if (!(eq) || !(crate::value::is_string(constant))) {
                    return false;
                }
                let actual: &[u8] = if (value.kind == crate::numeric_loop::LoopType::Number) {
                    b"number" as &[u8]
                } else if (value.kind == crate::numeric_loop::LoopType::Bool) {
                    b"boolean" as &[u8]
                } else if (((value.kind == crate::numeric_loop::LoopType::Constant) && crate::value::is_object(value.object)) && ({ let _a37 = ((crate::value::id(value.object)) as i64); crate::source_vm::node(&*(job.heap), _a37) }.kind == 0i8)) {
                    b"object" as &[u8]
                } else {
                    return false;
                };
                if !(crate::value::is_string(crate::source_vm::find_key(&*(job.heap), actual))) {
                    return false;
                }
                t.extra = (t.extra).wrapping_add((((2i64).wrapping_mul(((actual).len() as i64))).wrapping_add(1i64)).wrapping_add(crate::source_vm::str_len(&*(job.heap), constant)));
                if !({ let _a38 = crate::value::boolean(crate::iterators::step_name(&*(job.heap), constant, actual)); inline_push(t, r, _a38) }) {
                    return false;
                }
                frames[(top) as usize].pc = (frames[(top) as usize].pc).wrapping_add(2i64);
                t.steps = (t.steps).wrapping_add(2i64);
            },
            crate::source_vm::Ins::Numeric2 => if ((r.types[(r.stack[((((r.stack).len() as i64)).wrapping_sub(1i64)) as usize]) as usize].kind != crate::numeric_loop::LoopType::Number) || (r.types[(r.stack[((((r.stack).len() as i64)).wrapping_sub(2i64)) as usize]) as usize].kind != crate::numeric_loop::LoopType::Number)) {
                return false;
            },
            crate::source_vm::Ins::Not | crate::source_vm::Ins::NotBranch { .. } => {
                let mut a: i64 = (r.stack).pop_checked();
                if (r.types[(a) as usize].kind != crate::numeric_loop::LoopType::Bool) {
                    return false;
                }
                let mut dst: i64 = { let _a39 = (1.0f64 - t.regs[(a) as usize]); let _a40 = crate::numeric_loop::LoopType::Bool; let _a41 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a39, _a40, _a41) };
                { let _pv42 = crate::numeric_loop::LoopIns { op: crate::numeric_loop::LoopOp::Not, a: a, b: 0i64, out: dst, bound: 0i64, }; (t.code).push(_pv42) };
                (r.stack).push(dst);
            },
            crate::source_vm::Ins::JumpUnless { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    let mut a: i64 = (r.stack).pop_checked();
                    let mut yes: bool = (t.regs[(a) as usize] != 0.0f64);
                    if (r.types[(a) as usize].kind == crate::numeric_loop::LoopType::Bool) {
                        if { let _a43 = (pc).wrapping_add(1i64); let _a44 = ((j.to) as i64); assignment_branch(&*(job.heap), _a43, _a44) } {
                            merge_end = ((j.to) as i64);
                            condition = a;
                            continue;
                        }
                        if ((t.output < 0i64) && { let _a45 = (pc).wrapping_add(1i64); let _a46 = ((j.to) as i64); append_branch(&*(job.heap), _a45, _a46) }) {
                            t.append_if = a;
                            predicated_call = (((j.to).wrapping_sub(2u32)) as i64);
                            continue;
                        }
                        { let _pv47 = crate::numeric_loop::LoopIns { op: if yes {
                            crate::numeric_loop::LoopOp::GuardTrue
                        } else { crate::numeric_loop::LoopOp::GuardFalse }, a: a, b: 0i64, out: 0i64, bound: 0i64, }; (t.code).push(_pv47) };
                    } else if (r.types[(a) as usize].kind == crate::numeric_loop::LoopType::Constant) {
                        yes = { let _a48 = r.types[(a) as usize].object; crate::source_vm::truthy(&*(job.heap), _a48) };
                    } else {
                        return false;
                    }
                    if !(yes) {
                        if (((j.to) as i64) <= pc) {
                            return false;
                        }
                        { let _ix49 = (top) as usize; let _rhs50 = ((j.to) as i64); frames[_ix49].pc = _rhs50; }
                    }
                }
            },
            crate::source_vm::Ins::Jump { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    if ((top == 0i64) && (((j.to) as i64) == header_pc)) {
                        if (((r.stack).len() as i64) != 0i64) {
                            return false;
                        }
                        return crate::numeric_loop::finish_loop(t, &*(r), f, lb);
                    }
                    if (((j.to) as i64) <= pc) {
                        return false;
                    }
                    { let _ix51 = (top) as usize; let _rhs52 = ((j.to) as i64); frames[_ix51].pc = _rhs52; }
                }
            },
            crate::source_vm::Ins::Call { argc: c__argc, } => {
                struct _Payload { argc: u16, }
                let c = _Payload { argc: c__argc, };
                if !({ let _a53 = ((c.argc) as i64); inline_enter(t, r, &*(job.heap), &mut frames, _a53, false) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::CallMethod { argc: c__argc, } => {
                struct _Payload { argc: u16, }
                let c = _Payload { argc: c__argc, };
                {
                    let mut unused: bool = (((pc).wrapping_add(1i64) < (((row.start).wrapping_add(row.count)) as i64)) && match job.heap.code.ins[((pc).wrapping_add(1i64)) as usize] {
                        crate::source_vm::Ins::Pop => true,
                        _ => false,
                    });
                    if (((c.argc == 1u16) && unused) && inline_append(t, r, job)) {
                        frames[(top) as usize].pc = (frames[(top) as usize].pc).wrapping_add(1i64);
                        t.steps = (t.steps).wrapping_add(1i64);
                    } else if ((pc == predicated_call) || !({ let _a54 = ((c.argc) as i64); inline_enter(t, r, &*(job.heap), &mut frames, _a54, true) })) {
                        return false;
                    }
                }
            },
            crate::source_vm::Ins::CallIterNext { .. } => if ((pc == predicated_call) || !(inline_enter(t, r, &*(job.heap), &mut frames, 0i64, true))) {
                return false;
            },
            crate::source_vm::Ins::Return => {
                if (((top == 0i64) || (((r.stack).len() as i64) != (frame.operands).wrapping_add(1i64))) || (r.types[(r.stack[((((r.stack).len() as i64)).wrapping_sub(1i64)) as usize]) as usize].kind == crate::numeric_loop::LoopType::Arguments)) {
                    return false;
                }
                { let _rn55 = (frame.base) as usize; (r.slots).truncate_checked(_rn55) };
                (frames).pop_nobc();
            },
            _ => {
                return false;
            },
        }
    }
    return false;
}

pub fn inline_push(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, mut v: crate::value::Value) -> bool {
    let mut reg: i64 = inline_value(t, r, v);
    if (reg < 0i64) {
        return false;
    }
    (r.stack).push(reg);
    return true;
}

pub fn inline_value(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, mut v: crate::value::Value) -> i64 {
    if crate::value::is_number(v) {
        return { let _a0 = crate::value::num(v); let _a1 = crate::numeric_loop::LoopType::Number; let _a2 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a0, _a1, _a2) };
    }
    if crate::value::is_bool(v) {
        return { let _a3 = if crate::value::flag(v) {
            1.0f64
        } else { 0.0f64 }; let _a4 = crate::numeric_loop::LoopType::Bool; let _a5 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a3, _a4, _a5) };
    }
    if ((crate::value::is_object(v) || crate::value::is_undefined(v)) || (v == crate::value::js_null())) {
        return { let _a6 = crate::numeric_loop::LoopType::Constant; crate::numeric_loop::loop_reg(t, r, 0.0f64, _a6, v) };
    }
    return -1i64;
}

pub fn inline_global(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, job: &crate::source_vm::Job<'_>, mut name: crate::value::Value) -> bool {
    
    let mut key: crate::value::Value = trace_key(&*(job.heap), name);
    if !(crate::value::is_string(key)) {
        return false;
    }
    if crate::value::is_object(job.lexicals) {
        let mut v: crate::value::Value = { let _a0 = ((crate::value::id(job.lexicals)) as i64); trace_field(&*(job.heap), _a0, key) };
        if !(crate::value::is_hole(v)) {
            return { let _a1 = trace_cell(&*(job.heap), v); inline_push(t, r, _a1) };
        }
    }
    return { let _a2 = job.heap.global; inline_member(t, r, &*(job.heap), _a2, key) };
}

pub fn inline_member(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, h: &crate::source_vm::Heap, mut value: crate::value::Value, mut name: crate::value::Value) -> bool {
    let mut key: crate::value::Value = trace_key(h, name);
    if !(crate::value::is_string(key)) {
        return false;
    }
    if ((((h.shape_sites_cache).len() as i64) != 4096i64) || (((h.dictionary_sites).len() as i64) != 4096i64)) {
        return false;
    }
    if ((crate::value::is_object(value) && { let _a0 = ((crate::value::id(value)) as i64); crate::source_vm::lazy_function(h, _a0) }) && (key == crate::source_vm::find_key(h, b"call" as &[u8]))) {
        t.extra = (t.extra).wrapping_add(4i64);
    }
    let mut obj: crate::value::Value = value;
    for i in 0i64..(8i64) {
        if !(crate::value::is_object(obj)) {
            break;
        }
        let n: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(obj)) as i64); crate::source_vm::node(h, _a1) });
        if (((n.kind != 0i8) && (n.kind != 2i8)) && (n.kind != 4i8)) {
            break;
        }
        if ((n.kind == 0i8) && (crate::source_vm::run_count(&n) != 0u32)) {
            break;
        }
        if ((n.kind == 2i8) && (key != crate::source_vm::find_key(h, b"call" as &[u8]))) {
            return false;
        }
        let mut field: crate::value::Value = { let _a2 = ((crate::value::id(obj)) as i64); trace_field(h, _a2, key) };
        if ((crate::value::is_number(field) && (n.kind == 0i8)) && !(crate::source_vm::initialized(&n))) {
            let mut found: i64 = { let _a3 = ((crate::value::id(obj)) as i64); member_slot(t, r, h, _a3, key, false) };
            if (found < 0i64) {
                return false;
            }
            { let _pv4 = t.members[(found) as usize].reg; (r.stack).push(_pv4) };
            return true;
        }
        if !(crate::value::is_hole(field)) {
            return inline_push(t, r, field);
        }
        obj = { let _a5 = ((crate::value::id(obj)) as i64); crate::realm::prototype(h, _a5) };
    }
    return false;
}

pub fn member_slot(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, h: &crate::source_vm::Heap, o: i64, mut key: crate::value::Value, write: bool) -> i64 {
    let mut s: u32 = crate::source_vm::shape_id(crate::source_vm::node(h, o));
    while (s != 0u32) {
        let item: crate::source_vm::Shape = *(crate::source_vm::shape_row(h, ((s) as i64)));
        if (item.key == key) {
            if (write && ((item.attrs & crate::source_vm::attr_writable()) == 0u8)) {
                return -1i64;
            }
            let mut index: u32 = (item.count).wrapping_sub(1u32);
            for (_i0, &field) in (t.members)[..].iter().enumerate() {
                let i: i64 = _i0 as i64;
                if ((field.owner == o) && (field.slot == ((index) as i64))) {
                    return i;
                }
            }
            let mut v: crate::value::Value = crate::source_vm::slot_value(h, o, ((index) as i64));
            if (!(crate::value::is_number(v)) || (((t.members).len() as i64) >= 16i64)) {
                return -1i64;
            }
            let mut reg: i64 = { let _a1 = crate::value::num(v); let _a2 = crate::numeric_loop::LoopType::Number; let _a3 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a1, _a2, _a3) };
            let mut at: i64 = ((t.members).len() as i64);
            { let _pv4 = crate::numeric_loop::LoopMember { owner: o, slot: ((index) as i64), initial: reg, reg: reg, }; (t.members).push(_pv4) };
            return at;
        }
        s = item.parent;
    }
    return -1i64;
}

pub fn inline_array_member(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, h: &crate::source_vm::Heap, mut value: crate::value::Value, mut key: crate::value::Value) -> bool {
    let row: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(value)) as i64); crate::source_vm::node(h, _a0) });
    if (!(crate::source_vm::implicit_parent(&row)) || crate::source_vm::initialized(&row)) {
        return false;
    }
    let mut name: crate::value::Value = trace_key(h, key);
    if !(crate::value::is_string(name)) {
        return false;
    }
    if (name == crate::source_vm::find_key(h, b"length" as &[u8])) {
        t.extra = (t.extra).wrapping_add(6i64);
        return ({ let _a1 = ((crate::value::id(value)) as i64); inline_array(r, &*(t), _a1) } && { let _a2 = crate::value::number(((row.length) as f64)); inline_push(t, r, _a2) });
    }
    if (name != crate::source_vm::find_key(h, b"push" as &[u8])) {
        return false;
    }
    let mut method: crate::value::Value = { let _a3 = ((crate::value::id(value)) as i64); trace_field(h, _a3, name) };
    if crate::value::is_hole(method) {
        method = { let _a4 = crate::realm::array_prototype_row(); trace_field(h, _a4, name) };
    }
    return inline_push(t, r, method);
}

pub fn inline_array(r: &mut crate::numeric_loop::Recorder, t: &crate::numeric_loop::NumericTrace, o: i64) -> bool {
    if (t.output == o) {
        return false;
    }
    for &id in (r.arrays)[..].iter() {
        if (id == o) {
            return true;
        }
    }
    if (((r.arrays).len() as i64) >= 8i64) {
        return false;
    }
    (r.arrays).push(o);
    return true;
}

pub fn inline_view_length(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, h: &crate::source_vm::Heap, mut v: crate::value::Value, mut key: crate::value::Value) -> bool {
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a0) });
    let mut name: crate::value::Value = trace_key(h, key);
    if ((((!(crate::buffers::typed(&n)) || !(crate::value::is_string(name))) || (name != crate::source_vm::find_key(h, b"length" as &[u8]))) || crate::source_vm::initialized(&n)) || !(crate::value::is_hole({ let _a1 = ((crate::value::id(v)) as i64); trace_field(h, _a1, name) }))) {
        return false;
    }
    let mut proto: i64 = crate::realm::view_prototype_row(((n.function) as i64));
    if (((({ let _a2 = ((crate::value::id(v)) as i64); crate::realm::prototype(h, _a2) } != crate::value::object(proto)) || crate::source_vm::initialized(crate::source_vm::node(h, proto))) || !(crate::value::is_hole(trace_field(h, proto, name)))) || (crate::realm::prototype(h, proto) != crate::value::object(crate::realm::typed_prototype_row()))) {
        return false;
    }
    let mut field: crate::value::Value = { let _a3 = crate::realm::typed_prototype_row(); trace_field(h, _a3, name) };
    if (!(crate::value::is_accessor(field)) || (crate::source_vm::pair(h, field).get != crate::value::object(crate::realm::realm_function_row(crate::realm::Builtin::TypedLength)))) {
        return false;
    }
    return { let _a4 = crate::value::number(((crate::buffers::view_count(&n)) as f64)); inline_push(t, r, _a4) };
}

pub fn inline_index(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, job: &mut crate::source_vm::Job<'_>) -> bool {
    
    if (((r.stack).len() as i64) < 2i64) {
        return false;
    }
    let mut k: i64 = (r.stack).pop_nobc();
    let mut ref_: crate::value::Value = r.types[((r.stack).pop_nobc()) as usize].object;
    if (!(crate::value::is_object(ref_)) || (r.types[(k) as usize].kind != crate::numeric_loop::LoopType::Number)) {
        return false;
    }
    let row: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(ref_)) as i64); crate::source_vm::node(&*(job.heap), _a0) });
    if crate::source_vm::direct_number_view(&*(job), ref_) {
        let mut count: i64 = crate::buffers::view_count(&row);
        let mut x: f64 = t.regs[(k) as usize];
        if (!(((x >= 0.0f64) && (x < ((count) as f64)))) || (x != crate::gs_std_math::trunc__f64(x))) {
            return false;
        }
        let mut reg: i64 = { let _a1 = { let _a2 = ((x) as i64); crate::buffers::view_number(&*(job.heap), &row, _a2) }; let _a3 = crate::numeric_loop::LoopType::Number; let _a4 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a1, _a3, _a4) };
        { let _pv5 = crate::numeric_loop::LoopIns { op: crate::numeric_loop::LoopOp::ViewRead, a: k, b: ((crate::value::id(ref_)) as i64), out: reg, bound: count, }; (t.code).push(_pv5) };
        (r.stack).push(reg);
        return true;
    }
    if ((!(crate::source_vm::dense_access(job, ref_)) || crate::source_vm::bitmap_array(&row)) || !({ let _a6 = ((crate::value::id(ref_)) as i64); inline_array(r, &*(t), _a6) })) {
        return false;
    }
    let mut bound: u32 = crate::gs_std_std::min__u32(row.length, row.count);
    let mut x: f64 = t.regs[(k) as usize];
    if (!(((x >= 0.0f64) && (x < ((bound) as f64)))) || (x != crate::gs_std_math::trunc__f64(x))) {
        return false;
    }
    let mut value: crate::value::Value = { let _a7 = (((row.start) as i64)).wrapping_add(((x) as i64)); crate::source_vm::slot(&*(job.heap), _a7) };
    if !(crate::value::is_number(value)) {
        return false;
    }
    let mut reg: i64 = { let _a8 = crate::value::num(value); let _a9 = crate::numeric_loop::LoopType::Number; let _a10 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a8, _a9, _a10) };
    { let _pv11 = crate::numeric_loop::LoopIns { op: crate::numeric_loop::LoopOp::Element, a: k, b: ((row.start) as i64), out: reg, bound: ((bound) as i64), }; (t.code).push(_pv11) };
    (r.stack).push(reg);
    return true;
}

pub fn inline_element_store(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, job: &mut crate::source_vm::Job<'_>) -> bool {
    if ((t.output >= 0i64) || (((r.stack).len() as i64) < 3i64)) {
        return false;
    }
    let mut src: i64 = (r.stack).pop_nobc();
    let mut index: i64 = (r.stack).pop_nobc();
    let mut dest: crate::value::Value = r.types[((r.stack).pop_nobc()) as usize].object;
    if (((((r.types[(src) as usize].kind != crate::numeric_loop::LoopType::Number) || (r.types[(index) as usize].kind != crate::numeric_loop::LoopType::Number)) || !(crate::source_vm::dense_access(job, dest))) || crate::source_vm::bitmap_array({ let _a0 = ((crate::value::id(dest)) as i64); crate::source_vm::node(&*(job.heap), _a0) })) || !({ let _a1 = ((crate::value::id(dest)) as i64); crate::source_vm::writable(&*(job), _a1) })) {
        return false;
    }
    for &id in (r.arrays)[..].iter() {
        if (id == ((crate::value::id(dest)) as i64)) {
            return false;
        }
    }
    t.output = ((crate::value::id(dest)) as i64);
    t.append_reg = src;
    t.output_index = index;
    (r.stack).push(src);
    return true;
}

pub fn inline_store(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, job: &crate::source_vm::Job<'_>, mut name: crate::value::Value) -> bool {
    
    let mut src: i64 = (r.stack).pop_checked();
    let mut obj: crate::value::Value = r.types[((r.stack).pop_checked()) as usize].object;
    if ((((!(crate::value::is_object(obj)) || (((crate::value::id(obj)) as i64) < job.floor.nodes)) || !({ let _a0 = ((crate::value::id(obj)) as i64); crate::source_vm::writable(job, _a0) })) || (obj == job.root_receiver)) || (r.types[(src) as usize].kind != crate::numeric_loop::LoopType::Number)) {
        return false;
    }
    let n: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(obj)) as i64); crate::source_vm::node(&*(job.heap), _a1) });
    if (((n.kind != 0i8) || (crate::source_vm::run_count(&n) != 0u32)) || crate::source_vm::initialized(&n)) {
        return false;
    }
    let mut key: crate::value::Value = trace_key(&*(job.heap), name);
    if !(crate::value::is_string(key)) {
        return false;
    }
    let mut found: i64 = { let _a2 = ((crate::value::id(obj)) as i64); member_slot(t, r, &*(job.heap), _a2, key, true) };
    if (found < 0i64) {
        return false;
    }
    t.members[(found) as usize].reg = src;
    (r.stack).push(src);
    return true;
}

pub fn trace_comparison(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, op: u8) -> bool {
    if (((r.stack).len() as i64) < 2i64) {
        return false;
    }
    let mut a: i64 = bbp_rt::idx_nobc(&(r.stack)[..], ((((r.stack).len() as i64)).wrapping_sub(2i64)) as usize);
    let mut b: i64 = bbp_rt::idx_nobc(&(r.stack)[..], ((((r.stack).len() as i64)).wrapping_sub(1i64)) as usize);
    let mut lhs: crate::numeric_loop::LoopReg = r.types[(a) as usize];
    let mut rhs: crate::numeric_loop::LoopReg = r.types[(b) as usize];
    if ((lhs.kind == crate::numeric_loop::LoopType::Number) && (rhs.kind == crate::numeric_loop::LoopType::Number)) {
        return crate::numeric_loop::record_binary(t, r, ((op) as i64), false);
    }
    if ((op != 11u8) && (op != 41u8)) {
        return false;
    }
    if ((lhs.kind == crate::numeric_loop::LoopType::Arguments) || (rhs.kind == crate::numeric_loop::LoopType::Arguments)) {
        return false;
    }
    (r.stack).pop_nobc();
    (r.stack).pop_nobc();
    if ((lhs.kind == crate::numeric_loop::LoopType::Bool) && (rhs.kind == crate::numeric_loop::LoopType::Bool)) {
        let mut result: i64 = { let _a0 = crate::numeric_loop::loop_math(crate::numeric_loop::LoopOp::Eq, t.regs[(a) as usize], t.regs[(b) as usize], 0i64); let _a1 = crate::numeric_loop::LoopType::Bool; let _a2 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a0, _a1, _a2) };
        { let _pv3 = crate::numeric_loop::LoopIns { op: crate::numeric_loop::LoopOp::Eq, a: a, b: b, out: result, bound: 0i64, }; (t.code).push(_pv3) };
        (r.stack).push(result);
        return true;
    }
    if (op == 11u8) {
        return { let _a4 = crate::value::boolean((((lhs.kind == crate::numeric_loop::LoopType::Constant) && (rhs.kind == crate::numeric_loop::LoopType::Constant)) && (lhs.object == rhs.object))); inline_push(t, r, _a4) };
    }
    let mut x: bool = ((lhs.kind == crate::numeric_loop::LoopType::Constant) && !(crate::value::is_object(lhs.object)));
    let mut y: bool = ((rhs.kind == crate::numeric_loop::LoopType::Constant) && !(crate::value::is_object(rhs.object)));
    return ((x || y) && { let _a5 = crate::value::boolean((x && y)); inline_push(t, r, _a5) });
}

pub fn assignment_branch(h: &crate::source_vm::Heap, start: i64, end: i64) -> bool {
    if ((end <= start) || (end > (start).wrapping_add(32i64))) {
        return false;
    }
    let mut depth: i64 = 0i64;
    let mut stored: bool = false;
    for pc in (start)..(end) {
        match h.code.ins[(pc) as usize] {
            crate::source_vm::Ins::Const { .. } | crate::source_vm::Ins::ConstTest { .. } | crate::source_vm::Ins::Load { .. } | crate::source_vm::Ins::LoadGetNamed { .. } | crate::source_vm::Ins::LoadGetNamedStore { .. } | crate::source_vm::Ins::LoadJumpUnless { .. } | crate::source_vm::Ins::LoadLoad { .. } | crate::source_vm::Ins::LoadConst { .. } => {
                depth = (depth).wrapping_add(1i64);
            },
            crate::source_vm::Ins::Dup | crate::source_vm::Ins::DupGetNamed { .. } | crate::source_vm::Ins::DupGetNamedLoad { .. } | crate::source_vm::Ins::DupStorePop { .. } | crate::source_vm::Ins::DupAnd { .. } | crate::source_vm::Ins::DupOr { .. } | crate::source_vm::Ins::DupPresent { .. } | crate::source_vm::Ins::DupNullish { .. } => {
                if (depth == 0i64) {
                    return false;
                }
                depth = (depth).wrapping_add(1i64);
            },
            crate::source_vm::Ins::Unary { .. } | crate::source_vm::Ins::Not | crate::source_vm::Ins::NotBranch { .. } => if (depth == 0i64) {
                return false;
            },
            crate::source_vm::Ins::Numeric2 => if (depth < 2i64) {
                return false;
            },
            crate::source_vm::Ins::Binary { .. } | crate::source_vm::Ins::StrictEq | crate::source_vm::Ins::StrictEqJumpUnless { .. } | crate::source_vm::Ins::StrictEqNot | crate::source_vm::Ins::StrictEqNotBranch { .. } => {
                if (depth < 2i64) {
                    return false;
                }
                depth = (depth).wrapping_sub(1i64);
            },
            crate::source_vm::Ins::Pop => {
                depth = (depth).wrapping_sub(1i64);
            },
            crate::source_vm::Ins::Store { .. } => {
                stored = true;
                depth = (depth).wrapping_sub(1i64);
            },
            _ => {
                return false;
            },
        }
        if (depth < 0i64) {
            return false;
        }
    }
    return (stored && (depth == 0i64));
}

pub fn append_branch(h: &crate::source_vm::Heap, start: i64, end: i64) -> bool {
    if ((end < (start).wrapping_add(5i64)) || (end > (start).wrapping_add(16i64))) {
        return false;
    }
    if (!(match h.code.ins[((end).wrapping_sub(1i64)) as usize] {
        crate::source_vm::Ins::Pop => true,
        _ => false,
    }) || !(match bbp_rt::idx_nobc(&(h.code.ins)[..], ((end).wrapping_sub(2i64)) as usize) {
        crate::source_vm::Ins::CallMethod { argc: c__argc, } => {
            struct _Payload { argc: u16, }
            let c = _Payload { argc: c__argc, };
            (c.argc == 1u16)
        },
        _ => false,
    })) {
        return false;
    }
    let mut depth: i64 = 0i64;
    for pc in (start)..((end).wrapping_sub(2i64)) {
        match bbp_rt::idx_nobc(&(h.code.ins)[..], (pc) as usize) {
            crate::source_vm::Ins::Const { .. } | crate::source_vm::Ins::ConstTest { .. } | crate::source_vm::Ins::Load { .. } | crate::source_vm::Ins::LoadGetNamed { .. } | crate::source_vm::Ins::LoadGetNamedStore { .. } | crate::source_vm::Ins::LoadJumpUnless { .. } | crate::source_vm::Ins::LoadLoad { .. } | crate::source_vm::Ins::LoadConst { .. } | crate::source_vm::Ins::Capture { .. } | crate::source_vm::Ins::CaptureRead { .. } | crate::source_vm::Ins::CaptureReadLoad { .. } | crate::source_vm::Ins::CaptureReadConst { .. } | crate::source_vm::Ins::CapturePair { .. } => {
                depth = (depth).wrapping_add(1i64);
            },
            crate::source_vm::Ins::Dup | crate::source_vm::Ins::DupGetNamed { .. } | crate::source_vm::Ins::DupGetNamedLoad { .. } | crate::source_vm::Ins::DupStorePop { .. } | crate::source_vm::Ins::DupAnd { .. } | crate::source_vm::Ins::DupOr { .. } | crate::source_vm::Ins::DupPresent { .. } | crate::source_vm::Ins::DupNullish { .. } => {
                if (depth == 0i64) {
                    return false;
                }
                depth = (depth).wrapping_add(1i64);
            },
            crate::source_vm::Ins::ReadCell | crate::source_vm::Ins::GetNamed { .. } => if (depth == 0i64) {
                return false;
            },
            _ => {
                return false;
            },
        }
    }
    return (depth == 3i64);
}

pub fn inline_enter(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, h: &crate::source_vm::Heap, frames: &mut bbp_rt::InlineVec<InlineCall, 8>, count: i64, method: bool) -> bool {
    if ((((frames).len() as i64) >= 8i64) || (count > 32i64)) {
        return false;
    }
    let mut base: i64 = ((((r.stack).len() as i64)).wrapping_sub(count)).wrapping_sub(if method {
        2i64
    } else { 1i64 });
    if (base < frames[((((frames).len() as i64)).wrapping_sub(1i64)) as usize].operands) {
        return false;
    }
    let mut first: i64 = (((r.stack).len() as i64)).wrapping_sub(count);
    let mut target: crate::value::Value = r.types[(r.stack[((first).wrapping_sub(1i64)) as usize]) as usize].object;
    if !(crate::value::is_object(target)) {
        return false;
    }
    if ((method && ({ let _a0 = ((crate::value::id(target)) as i64); crate::source_vm::node(h, _a0) }.kind == 4i8)) && crate::realm::builtin_code_is({ let _a1 = ((crate::value::id(target)) as i64); crate::source_vm::node(h, _a1) }.function, crate::realm::Builtin::FunctionPrototypeCall)) {
        if (count == 0i64) {
            return false;
        }
        target = r.types[(r.stack[(base) as usize]) as usize].object;
        first = (first).wrapping_add(1i64);
    }
    if !(crate::value::is_object(target)) {
        return false;
    }
    if ({ let _a2 = ((crate::value::id(target)) as i64); crate::source_vm::node(h, _a2) }.kind == 4i8) {
        return inline_builtin(t, r, h, target, base, first);
    }
    if ({ let _a3 = ((crate::value::id(target)) as i64); crate::source_vm::node(h, _a3) }.kind != 2i8) {
        return false;
    }
    if (((((r.stack).len() as i64)).wrapping_sub(first) <= 9i64) && !(crate::compiler_intrinsics::bytecode_only(h, target))) {
        return false;
    }
    if ((frames[((((frames).len() as i64)).wrapping_sub(1i64)) as usize].callee == target) && { let _a4 = (((r.stack).len() as i64)).wrapping_sub(first); crate::recursive_calls::can_start_memo(h, _a4) }) {
        return false;
    }
    let mut id: u32 = { let _a5 = ((crate::value::id(target)) as i64); crate::source_vm::node(h, _a5) }.function;
    if ((((id) as i64) < ((h.code.cold).len() as i64)) && (bbp_rt::idx_nobc(&(h.code.cold)[..], (id) as usize) != 0u32)) {
        r.cold_callee = ((id) as i64);
        return false;
    }
    let mut f: crate::source_vm::Function = h.code.functions[(id) as usize];
    if (((((f.generator || f.asynchronous) || (f.kind >= 2i64)) || f.eval) || ((((r.slots).len() as i64)).wrapping_add(((f.locals) as i64)) > 128i64)) || (((f.params) as i64) > (((r.stack).len() as i64)).wrapping_sub(first))) {
        return false;
    }
    t.extra = (t.extra).wrapping_add(((((f.locals) as i64)).wrapping_add(((r.stack).len() as i64))).wrapping_sub(first));
    let mut locals: i64 = ((r.slots).len() as i64);
    for i in 0u32..(f.locals) {
        { let _pv6 = if (i < f.params) {
            r.stack[((first).wrapping_add(((i) as i64))) as usize]
        } else { -1i64 }; (r.slots).push(_pv6) };
    }
    { let _pv7 = InlineCall { callee: target, function: f, pc: ((f.start) as i64), base: locals, operands: base, argc: (((r.stack).len() as i64)).wrapping_sub(first), }; (frames).push(_pv7) };
    (r.stack).truncate_checked((base) as usize);
    return true;
}

pub fn inline_builtin(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, h: &crate::source_vm::Heap, mut target: crate::value::Value, base: i64, first: i64) -> bool {
    let mut count: i64 = (((r.stack).len() as i64)).wrapping_sub(first);
    if (count < 1i64) {
        return false;
    }
    let mut a: i64 = r.stack[(first) as usize];
    if (r.types[(a) as usize].kind != crate::numeric_loop::LoopType::Number) {
        return false;
    }
    let mut c: u32 = { let _a0 = ((crate::value::id(target)) as i64); crate::source_vm::node(h, _a0) }.function;
    if (((c) as i64) >= 470i64) {
        return false;
    }
    let mut b: i64 = a;
    let mut kind: crate::numeric_loop::LoopType = crate::numeric_loop::LoopType::Bool;
    let mut op: crate::numeric_loop::LoopOp = match crate::realm::BUILTINS[(c) as usize].which {
        crate::realm::Builtin::IsNaN | crate::realm::Builtin::NumberIsNaN => crate::numeric_loop::LoopOp::NaN,
        crate::realm::Builtin::IsFinite | crate::realm::Builtin::NumberIsFinite => crate::numeric_loop::LoopOp::Finite,
        crate::realm::Builtin::NumberIsInteger => crate::numeric_loop::LoopOp::Integer,
        crate::realm::Builtin::NumberIsSafeInteger => crate::numeric_loop::LoopOp::SafeInteger,
        crate::realm::Builtin::ParseFloat => {
            kind = crate::numeric_loop::LoopType::Number;
            crate::numeric_loop::LoopOp::Decimal
        },
        crate::realm::Builtin::ParseInt => {
            if (count < 2i64) {
                return false;
            }
            b = r.stack[((first).wrapping_add(1i64)) as usize];
            if (((r.types[(b) as usize].kind != crate::numeric_loop::LoopType::Number) || (t.regs[(b) as usize] != 10.0f64)) || !(crate::numeric_loop::safe_integer(t.regs[(a) as usize]))) {
                return false;
            }
            kind = crate::numeric_loop::LoopType::Number;
            crate::numeric_loop::LoopOp::ParseDecimal
        },
        _ => {
            return false;
        },
    };
    let mut result: i64 = { let _a1 = crate::numeric_loop::loop_math(op, t.regs[(a) as usize], t.regs[(b) as usize], 0i64); let _a2 = crate::value::js_undefined(); crate::numeric_loop::loop_reg(t, r, _a1, kind, _a2) };
    { let _pv3 = crate::numeric_loop::LoopIns { op: op, a: a, b: b, out: result, bound: 0i64, }; (t.code).push(_pv3) };
    (r.stack).truncate_checked((base) as usize);
    (r.stack).push(result);
    return true;
}

pub fn inline_append(t: &mut crate::numeric_loop::NumericTrace, r: &mut crate::numeric_loop::Recorder, job: &mut crate::source_vm::Job<'_>) -> bool {
    if ((((r.stack).len() as i64) < 3i64) || (t.output >= 0i64)) {
        return false;
    }
    let mut top: i64 = ((r.stack).len() as i64);
    let mut method: crate::value::Value = r.types[(bbp_rt::idx_nobc(&(r.stack)[..], ((top).wrapping_sub(2i64)) as usize)) as usize].object;
    if ((!(crate::value::is_object(method)) || ({ let _a0 = ((crate::value::id(method)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 4i8)) || !(crate::realm::builtin_code_is({ let _a1 = ((crate::value::id(method)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.function, crate::realm::Builtin::ArrayPrototypePush))) {
        return false;
    }
    let mut dest: crate::value::Value = r.types[(bbp_rt::idx_nobc(&(r.stack)[..], ((top).wrapping_sub(3i64)) as usize)) as usize].object;
    let mut item: i64 = bbp_rt::idx_nobc(&(r.stack)[..], ((top).wrapping_sub(1i64)) as usize);
    if (((!(crate::source_vm::dense_access(job, dest)) || crate::source_vm::bitmap_array({ let _a2 = ((crate::value::id(dest)) as i64); crate::source_vm::node(&*(job.heap), _a2) })) || !({ let _a3 = ((crate::value::id(dest)) as i64); crate::source_vm::writable(&*(job), _a3) })) || (r.types[(item) as usize].kind != crate::numeric_loop::LoopType::Number)) {
        return false;
    }
    for &id in (r.arrays)[..].iter() {
        if (id == ((crate::value::id(dest)) as i64)) {
            return false;
        }
    }
    t.output = ((crate::value::id(dest)) as i64);
    t.append_reg = item;
    { let _rn4 = ((top).wrapping_sub(3i64)) as usize; (r.stack).truncate_checked(_rn4) };
    return true;
}

pub fn fold_invariants(t: &mut crate::numeric_loop::NumericTrace) {
    let mut dynamic: [bool; 128] = [false; 128i64 as usize];
    for &read in (t.cycles)[..].iter() {
        { let _ix0 = (read.reg) as usize; let _rhs1 = true; dynamic[_ix0] = _rhs1; }
    }
    let mut writes: i64 = 0i64;
    for i in 0i64..(((t.members).len() as i64)) {
        let mut field: crate::numeric_loop::LoopMember = bbp_rt::idx_nobc(&(t.members)[..], (i) as usize);
        if (field.reg != field.initial) {
            { let _ix2 = (field.initial) as usize; let _rhs3 = true; dynamic[_ix2] = _rhs3; }
            t.members[(writes) as usize] = field;
            writes = (writes).wrapping_add(1i64);
        }
    }
    (t.members).truncate_checked((writes) as usize);
    let mut kept: i64 = 0i64;
    for i in 0i64..(((t.code).len() as i64)) {
        let mut op: crate::numeric_loop::LoopIns = bbp_rt::idx_nobc(&(t.code)[..], (i) as usize);
        let mut test: bool = ((op.op == crate::numeric_loop::LoopOp::GuardTrue) || (op.op == crate::numeric_loop::LoopOp::GuardFalse));
        let mut variable: bool = ((dynamic[(op.a) as usize] || ((op.op == crate::numeric_loop::LoopOp::Select) && dynamic[(op.bound) as usize])) || ((((!(test) && (op.op != crate::numeric_loop::LoopOp::Not)) && (op.op != crate::numeric_loop::LoopOp::Element)) && (op.op != crate::numeric_loop::LoopOp::ViewRead)) && dynamic[(op.b) as usize]));
        if !(test) {
            { let _ix4 = (op.out) as usize; let _rhs5 = variable; dynamic[_ix4] = _rhs5; }
        }
        if variable {
            t.code[(kept) as usize] = op;
            kept = (kept).wrapping_add(1i64);
        }
    }
    (t.code).truncate_checked((kept) as usize);
}

pub fn scalar_call(heap: &crate::source_vm::Heap, method: u32, args: &[crate::value::Value]) -> crate::value::Value {
    if ((((method) as i64) >= 470i64) || (((args).len() as i64) == 0i64)) {
        return crate::value::js_hole();
    }
    let mut v: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut b: crate::realm::Builtin = crate::realm::BUILTINS[(method) as usize].which;
    if crate::value::is_object(v) {
        let mut kind: i8 = { let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) }.kind;
        if ((kind == 0i8) || (kind == 1i8)) {
            if (b == crate::realm::Builtin::ArrayIsArray) {
                return crate::value::boolean((kind == 1i8));
            }
            if (b == crate::realm::Builtin::ObjectGetPrototypeOf) {
                return { let _a1 = ((crate::value::id(v)) as i64); crate::realm::prototype(heap, _a1) };
            }
        }
        return crate::value::js_hole();
    }
    if !(crate::value::is_number(v)) {
        return crate::value::js_hole();
    }
    let mut x: f64 = crate::value::num(v);
    return match b {
        crate::realm::Builtin::IsNaN | crate::realm::Builtin::NumberIsNaN => crate::value::boolean((x != x)),
        crate::realm::Builtin::IsFinite | crate::realm::Builtin::NumberIsFinite => crate::value::boolean(((x - x) == 0.0f64)),
        crate::realm::Builtin::NumberIsInteger => crate::value::boolean((((x - x) == 0.0f64) && (crate::gs_std_math::trunc__f64(x) == x))),
        crate::realm::Builtin::NumberIsSafeInteger => crate::value::boolean(crate::numeric_loop::safe_integer(x)),
        crate::realm::Builtin::MathFloor | crate::realm::Builtin::MathCeil | crate::realm::Builtin::MathTrunc | crate::realm::Builtin::MathRound | crate::realm::Builtin::MathSqrt | crate::realm::Builtin::MathAbs | crate::realm::Builtin::MathSign => crate::value::number(crate::math_object::math_unary(b, x)),
        crate::realm::Builtin::MathMin | crate::realm::Builtin::MathMax => {
            if ((((args).len() as i64) != 2i64) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) {
                return crate::value::js_hole();
            }
            let mut y: f64 = crate::value::num(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize));
            if (((x != x) || (y != y)) || ((x == 0.0f64) && (y == 0.0f64))) {
                return crate::value::js_hole();
            }
            crate::value::number(if (b == crate::realm::Builtin::MathMin) {
                crate::gs_std_std::min__f64(x, y)
            } else { crate::gs_std_std::max__f64(x, y) })
        },
        _ => crate::value::js_hole(),
    };
}

