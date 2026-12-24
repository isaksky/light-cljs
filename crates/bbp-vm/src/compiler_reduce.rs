// Emitted from crates/big-boy-pants-js/src/compiler_reduce.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct WalkKeys {
    pub entry: [crate::value::Value; 2],
    pub vector: [crate::value::Value; 2],
    pub fixed: [crate::value::Value; 2],
    pub fn_call: crate::value::Value,
    pub sequence: crate::value::Value,
    pub walk: crate::value::Value,
    pub integer: crate::value::Value,
    pub reduced: crate::value::Value,
    pub slots: crate::value::Value,
}
unsafe impl bbp_rt::Pod for WalkKeys {}
impl Default for WalkKeys {
    fn default() -> Self {
        Self {
            entry: [crate::value::js_hole(); 2i64 as usize],
            vector: [crate::value::js_hole(); 2i64 as usize],
            fixed: [crate::value::js_hole(); 2i64 as usize],
            fn_call: crate::value::js_hole(),
            sequence: crate::value::js_hole(),
            walk: crate::value::js_hole(),
            integer: crate::value::js_hole(),
            reduced: crate::value::js_hole(),
            slots: crate::value::js_hole(),
        }
    }
}

pub fn forward_callback(job: &mut crate::source_vm::Job<'_>, mut op: crate::compiler_intrinsics::Intrinsic, first: i64, base: i64) -> bool {
    
    
    let mut unary: bool = (op == crate::compiler_intrinsics::Intrinsic::CallOne);
    if (((((job.operands).len() as i64)).wrapping_sub(first) != if unary {
        2i64
    } else { 3i64 }) || !({ let _a0 = job.heap.intrinsic_keys.walk.fn_call; let _a1 = crate::realm::Builtin::FunctionPrototypeCall; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a0, _a1) })) {
        return false;
    }
    let mut f: crate::value::Value = job.operands[(first) as usize];
    let mut step: crate::value::Value = { let _a2 = if unary {
        0i64
    } else { 1i64 }; fixed_callback(job.heap, f, _a2) };
    if crate::value::is_hole(step) {
        return false;
    }
    let mut callee: crate::value::Value = if crate::value::is_null(step) {
        f
    } else { step };
    if (((!(crate::value::is_object(callee)) || ({ let _a3 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.kind != 2i8)) || ((!(crate::value::is_null(step)) && unary) && ({ let _a4 = job.heap.intrinsic_keys.call_key; crate::compiler_intrinsics::data_slot(job.heap, step, _a4) } != job.heap.intrinsic_keys.walk.fn_call))) || (job.heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    let mut receiver: crate::value::Value = if crate::value::is_null(step) {
        crate::value::js_null()
    } else if unary {
        f
    } else { crate::value::js_undefined() };
    if { let _a5 = crate::value::js_undefined(); crate::source_vm::enter_closure_operands(job, callee, receiver, (first).wrapping_add(1i64), false, base, _a5) } {
        (job.operands).truncate_checked((base) as usize);
    }
    return true;
}

pub fn fixed_callback(h: &mut crate::source_vm::Heap, mut f: crate::value::Value, slot: i64) -> crate::value::Value {
    if (!(crate::value::is_object(f)) || ({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(h), _a0) }.kind != 2i8)) {
        return crate::value::js_hole();
    }
    
    if ({ let _a1 = h.intrinsic_keys.call_key; crate::compiler_intrinsics::data_slot(h, f, _a1) } != h.intrinsic_keys.walk.fn_call) {
        return crate::value::js_hole();
    }
    let mut step: crate::value::Value = { let _a2 = bbp_rt::idx_nobc(&(h.intrinsic_keys.walk.fixed)[..], (slot) as usize); crate::compiler_intrinsics::data_slot(h, f, _a2) };
    if crate::value::is_hole(step) {
        return crate::value::js_hole();
    }
    return if crate::source_vm::truthy(&*(h), step) {
        step
    } else { crate::value::js_null() };
}

pub fn forward_walk(job: &mut crate::source_vm::Job<'_>, first: i64, base: i64) -> bool {
    
    if ((((job.operands).len() as i64)).wrapping_sub(first) != 3i64) {
        return false;
    }
    let mut source: crate::value::Value = job.operands[((first).wrapping_add(2i64)) as usize];
    let mut target: crate::value::Value = select_walk(job, source);
    if ((!(crate::value::is_object(target)) || ({ let _a0 = ((crate::value::id(target)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 2i8)) || (job.heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    let mut args: [crate::value::Value; 4] = [source, job.operands[(first) as usize], job.operands[((first).wrapping_add(1i64)) as usize], crate::value::number(3.0f64)];
    if { let _a1 = crate::value::js_undefined(); let _a2 = crate::value::js_undefined(); crate::source_vm::enter_closure(job, target, _a1, &(args)[..], false, base, _a2) } {
        (job.operands).truncate_checked((base) as usize);
    }
    return true;
}

pub fn select_walk(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> crate::value::Value {
    
    
    
    if ((!(crate::value::is_object(v)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) || !(crate::value::is_undefined({ let _a1 = job.heap.intrinsic_keys.walk.slots; crate::compiler_intrinsics::data_slot(job.heap, v, _a1) }))) {
        return crate::value::js_hole();
    }
    let mut kind: i64 = crate::compiler_intrinsics::class_index({ let _a2 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, v, _a2) });
    let mut cell: crate::value::Value = { let _a3 = job.heap.intrinsic_keys.cell; crate::compiler_intrinsics::data_slot(job.heap, v, _a3) };
    if crate::value::is_hole(cell) {
        return crate::value::js_hole();
    }
    if ((kind == 1i64) || (kind == 3i64)) {
        let mut count: i64 = crate::source_vm::number_index({ let _a4 = job.heap.intrinsic_keys.count; crate::compiler_intrinsics::data_slot(job.heap, v, _a4) });
        if ((((count < 0i64) || (count > 32i64)) || !(crate::value::is_undefined(cell))) || !(crate::value::is_undefined({ let _a5 = job.heap.intrinsic_keys.vectors.sub; crate::compiler_intrinsics::data_slot(job.heap, v, _a5) }))) {
            return crate::value::js_hole();
        }
        return job.heap.intrinsic_keys.walk.walk;
    }
    if (!(crate::value::is_object(job.heap.intrinsic_keys.dispatch.maps_has)) || ({ let _a6 = job.heap.intrinsic_keys.dispatch.maps; let _a7 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, _a6, _a7) } != job.heap.intrinsic_keys.dispatch.maps_has)) {
        return crate::value::js_hole();
    }
    if ((kind == 28i64) || (kind == 29i64)) {
        if (!(crate::value::is_undefined(cell)) || ({ let _a8 = crate::compiler_intrinsics::Intrinsic::MapOf; crate::compiler_intrinsics::runtime_value(job.heap, _a8, v) } != v)) {
            return crate::value::js_hole();
        }
        return job.heap.intrinsic_keys.walk.walk;
    }
    if (((kind == 16i64) && crate::value::is_undefined(cell)) && ({ let _a9 = crate::compiler_intrinsics::Intrinsic::IsLazy; crate::compiler_intrinsics::runtime_value(job.heap, _a9, v) } == crate::value::boolean(true))) {
        return job.heap.intrinsic_keys.walk.sequence;
    }
    if (((((kind >= 12i64) && (kind <= 14i64)) && crate::value::is_string(cell)) && ({ let _a10 = job.heap.intrinsic_keys.descriptors.list; crate::source_vm::same_text(&*(job.heap), cell, _a10) } || { let _a11 = job.heap.intrinsic_keys.descriptors.cons; crate::source_vm::same_text(&*(job.heap), cell, _a11) })) && crate::value::is_undefined({ let _a12 = job.heap.intrinsic_keys.walk.integer; crate::compiler_intrinsics::data_slot(job.heap, v, _a12) })) {
        return job.heap.intrinsic_keys.walk.sequence;
    }
    return crate::value::js_hole();
}

pub fn indexed_item(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    if ((((((args).len() as i64) < 2i64) || (((args).len() as i64) > 3i64)) || !(crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize)))) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) {
        return crate::value::js_hole();
    }
    
    
    
    let mut v: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut index: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize);
    let mut slot: i64 = (((args).len() as i64)).wrapping_sub(2i64);
    if (((({ let _a0 = job.heap.intrinsic_keys.slot_first; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != crate::value::boolean(false)) || ({ let _a2 = crate::compiler_intrinsics::Intrinsic::SlotWrites; crate::compiler_intrinsics::runtime_value(job.heap, _a2, v) } != crate::value::boolean(true))) || ({ let _a3 = job.heap.intrinsic_keys.sequences.hooks; let _a4: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.program); crate::compiler_fields::field_value(job.heap, _a3, &_a4) } != job.heap.intrinsic_keys.sequences.extended)) || !(crate::compiler_dispatch::plain_spread(job.heap, false))) {
        return crate::value::js_hole();
    }
    let mut method: crate::value::Value = { let _a5 = crate::compiler_intrinsics::Intrinsic::Extended; let _a6: [crate::value::Value; 3] = [v, job.heap.intrinsic_keys.dispatch.nth, crate::value::number(((((args).len() as i64)) as f64))]; crate::compiler_intrinsics::known_method(job, _a5, &_a6[..]) };
    if (!(crate::value::is_object(method)) || !(crate::compiler_fields::ordinary_call(job.heap, method))) {
        return crate::value::js_hole();
    }
    if (method == bbp_rt::idx_nobc(&(job.heap.intrinsic_keys.walk.vector)[..], (slot) as usize)) {
        return crate::compiler_values::indexed_vector(job.heap, v, index);
    }
    if ((method == bbp_rt::idx_nobc(&(job.heap.intrinsic_keys.walk.entry)[..], (slot) as usize)) && ((crate::value::num(index) == 0.0f64) || (crate::value::num(index) == 1.0f64))) {
        return { let _a7 = { let _a8 = job.heap.intrinsic_keys.descriptors.tail; crate::compiler_intrinsics::data_slot(job.heap, v, _a8) }; let _a9 = ((crate::value::num(index)) as i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), _a7, _a9) };
    }
    return crate::value::js_hole();
}

pub fn reduced_test(h: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    if !(crate::value::is_object(v)) {
        return crate::value::boolean(false);
    }
    let mut kind: i8 = { let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(h), _a0) }.kind;
    if ((kind == 2i8) || (kind == 4i8)) {
        return crate::value::boolean(false);
    }
    let mut tag: crate::value::Value = { let _a1 = h.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(h, v, _a1) };
    if crate::value::is_hole(tag) {
        return crate::value::js_hole();
    }
    if (tag != crate::value::number(35.0f64)) {
        return crate::value::boolean(false);
    }
    let mut field: crate::value::Value = { let _a2 = h.intrinsic_keys.walk.reduced; crate::compiler_intrinsics::data_slot(h, v, _a2) };
    return if (crate::value::is_hole(field) || crate::value::is_undefined(field)) {
        crate::value::js_hole()
    } else { crate::value::boolean(true) };
}



pub fn install_walk(h: &mut crate::source_vm::Heap, mut table: crate::value::Value) -> WalkKeys {
    { let _a0 = crate::compiler_intrinsics::Intrinsic::Nth; crate::compiler_intrinsics::bind_intrinsic(h, table, b"nth" as &[u8], _a0) };
    { let _a1 = crate::compiler_intrinsics::Intrinsic::CallOne; crate::compiler_intrinsics::bind_intrinsic(h, table, b"call1" as &[u8], _a1) };
    { let _a2 = crate::compiler_intrinsics::Intrinsic::CallTwo; crate::compiler_intrinsics::bind_intrinsic(h, table, b"call2" as &[u8], _a2) };
    { let _a3 = crate::compiler_intrinsics::Intrinsic::FixedOne; crate::compiler_intrinsics::bind_intrinsic(h, table, b"fixedFn1" as &[u8], _a3) };
    { let _a4 = crate::compiler_intrinsics::Intrinsic::FixedTwo; crate::compiler_intrinsics::bind_intrinsic(h, table, b"fixedFn2" as &[u8], _a4) };
    { let _a5 = crate::compiler_intrinsics::Intrinsic::IsReduced; crate::compiler_intrinsics::bind_intrinsic(h, table, b"isReduced" as &[u8], _a5) };
    { let _a6 = crate::compiler_intrinsics::Intrinsic::ReducePath; crate::compiler_intrinsics::bind_intrinsic(h, table, b"bbpReducePath" as &[u8], _a6) };
    return WalkKeys { entry: [crate::compiler_intrinsics::binding(h, table, b"entryNthSlot" as &[u8]), crate::compiler_intrinsics::binding(h, table, b"entryNth3" as &[u8])], vector: [crate::compiler_intrinsics::binding(h, table, b"vectorNth2" as &[u8]), crate::compiler_intrinsics::binding(h, table, b"vectorNth3" as &[u8])], fixed: [crate::source_vm::key_named(h, b"cljs$core$IFn$_invoke$arity$1" as &[u8]), crate::source_vm::key_named(h, b"cljs$core$IFn$_invoke$arity$2" as &[u8])], fn_call: crate::compiler_intrinsics::binding(h, table, b"fnCall" as &[u8]), sequence: crate::compiler_intrinsics::binding(h, table, b"seqReduce" as &[u8]), walk: crate::compiler_intrinsics::binding(h, table, b"reduceWalk" as &[u8]), integer: crate::source_vm::key_named(h, b"integer$LKEY" as &[u8]), reduced: crate::source_vm::key_named(h, b"val$LKEY" as &[u8]), slots: crate::source_vm::key_named(h, b"slots$LKEY" as &[u8]), };
}
