// Emitted from crates/big-boy-pants-js/src/compiler_comparison.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ComparisonKeys {
    pub pair_name: crate::value::Value,
    pub path: crate::value::Value,
    pub date: crate::value::Value,
    pub count_key: crate::value::Value,
    pub count_path: crate::value::Value,
    pub counted: crate::value::Value,
    pub equiv: crate::value::Value,
    pub sequences: crate::value::Value,
    pub sequential_test: crate::value::Value,
    pub counted_test: crate::value::Value,
    pub satisfies_fn: crate::value::Value,
    pub v_count: crate::value::Value,
    pub a_count: crate::value::Value,
    pub m_count: crate::value::Value,
    pub seq_key: crate::value::Value,
    pub satisfies: crate::value::Value,
    pub sets_has: crate::value::Value,
    pub uuids: crate::value::Value,
    pub uuids_has: crate::value::Value,
    pub vars: crate::value::Value,
    pub vars_has: crate::value::Value,
    pub queues: crate::value::Value,
    pub queues_has: crate::value::Value,
    pub compared: crate::value::Value,
    pub compared_key: crate::value::Value,
    pub named: crate::value::Value,
    pub named_key: crate::value::Value,
}
unsafe impl bbp_rt::Pod for ComparisonKeys {}
impl Default for ComparisonKeys {
    fn default() -> Self {
        Self {
            pair_name: crate::value::js_hole(),
            path: crate::value::js_hole(),
            date: crate::value::js_hole(),
            count_key: crate::value::js_hole(),
            count_path: crate::value::js_hole(),
            counted: crate::value::js_hole(),
            equiv: crate::value::js_hole(),
            sequences: crate::value::js_hole(),
            sequential_test: crate::value::js_hole(),
            counted_test: crate::value::js_hole(),
            satisfies_fn: crate::value::js_hole(),
            v_count: crate::value::js_hole(),
            a_count: crate::value::js_hole(),
            m_count: crate::value::js_hole(),
            seq_key: crate::value::js_hole(),
            satisfies: crate::value::js_hole(),
            sets_has: crate::value::js_hole(),
            uuids: crate::value::js_hole(),
            uuids_has: crate::value::js_hole(),
            vars: crate::value::js_hole(),
            vars_has: crate::value::js_hole(),
            queues: crate::value::js_hole(),
            queues_has: crate::value::js_hole(),
            compared: crate::value::js_hole(),
            compared_key: crate::value::js_hole(),
            named: crate::value::js_hole(),
            named_key: crate::value::js_hole(),
        }
    }
}

pub fn compare_pair(job: &mut crate::source_vm::Job<'_>, mut left: crate::value::Value, mut right: crate::value::Value) -> crate::value::Value {
    
    if (((((left != right) && crate::value::is_object(left)) && crate::value::is_object(right)) && ({ let _a0 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, left, _a0) } == crate::value::number(1.0f64))) && ({ let _a1 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, right, _a1) } == crate::value::number(1.0f64))) {
        return vector_pair(job, left, right);
    }
    return scalar_pair(job, left, right);
}

pub fn vector_pair(job: &mut crate::source_vm::Job<'_>, mut left: crate::value::Value, mut right: crate::value::Value) -> crate::value::Value {
    
    
    
    if ((((((((((((({ let _a0 = job.heap.intrinsic_keys.slot_first; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != crate::value::boolean(false)) || ({ let _a2 = crate::compiler_intrinsics::Intrinsic::SlotWrites; crate::compiler_intrinsics::runtime_value(job.heap, _a2, left) } != crate::value::boolean(true))) || ({ let _a3 = job.heap.intrinsic_keys.sequences.hooks; let _a4: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.builtin); crate::compiler_fields::field_value(job.heap, _a3, &_a4) } != job.heap.intrinsic_keys.vectors.builtin_fn)) || !(crate::value::is_object(job.heap.intrinsic_keys.comparison.equiv))) || ({ let _a5 = crate::compiler_intrinsics::Intrinsic::Builtin; let _a6 = job.heap.intrinsic_keys.equiv_key; crate::compiler_intrinsics::known_ordinary_method(job, _a5, left, _a6, 2i64) } != job.heap.intrinsic_keys.comparison.equiv)) || crate::value::is_hole({ let _a7 = job.heap.intrinsic_keys.chunks.comparisons; let _a8 = job.heap.intrinsic_keys.on; crate::compiler_intrinsics::data_slot(job.heap, _a7, _a8) })) || !(crate::value::is_object(job.heap.intrinsic_keys.comparison.sequences))) || ({ let _a9 = job.heap.intrinsic_keys.atoms.hooks; let _a10 = job.heap.intrinsic_keys.comparison.seq_key; crate::compiler_intrinsics::data_slot(job.heap, _a9, _a10) } != job.heap.intrinsic_keys.comparison.sequences)) || !(crate::value::is_object(job.heap.intrinsic_keys.comparison.satisfies_fn))) || ({ let _a11 = job.heap.intrinsic_keys.sequences.hooks; let _a12 = job.heap.intrinsic_keys.comparison.satisfies; crate::compiler_intrinsics::data_slot(job.heap, _a11, _a12) } != job.heap.intrinsic_keys.comparison.satisfies_fn)) || ({ let _a13 = crate::compiler_intrinsics::Intrinsic::Satisfies; let _a14: [crate::value::Value; 2] = [job.heap.intrinsic_keys.comparison.sequential_test, right]; crate::compiler_hash::protocol_test(job, _a13, &_a14[..]) } != crate::value::boolean(true))) || ({ let _a15 = crate::compiler_intrinsics::Intrinsic::Satisfies; let _a16: [crate::value::Value; 2] = [job.heap.intrinsic_keys.comparison.counted_test, left]; crate::compiler_hash::protocol_test(job, _a15, &_a16[..]) } != crate::value::boolean(true))) || ({ let _a17 = crate::compiler_intrinsics::Intrinsic::Satisfies; let _a18: [crate::value::Value; 2] = [job.heap.intrinsic_keys.comparison.counted_test, right]; crate::compiler_hash::protocol_test(job, _a17, &_a18[..]) } != crate::value::boolean(true))) {
        return crate::value::js_hole();
    }
    let mut count: crate::value::Value = stored_count(job, left);
    let mut other: crate::value::Value = stored_count(job, right);
    if (!(crate::value::is_number(count)) || !(crate::value::is_number(other))) {
        return crate::value::js_hole();
    }
    if (crate::value::num(count) != crate::value::num(other)) {
        return crate::value::boolean(false);
    }
    return compare_vectors(job, left, right);
}

pub fn stored_count(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> crate::value::Value {
    if crate::value::is_string(v) {
        return string_count(job, v);
    }
    
    
    
    if ((((!(crate::value::is_object(v)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) || ({ let _a1 = job.heap.intrinsic_keys.slot_first; let _a2: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a1, &_a2) } != crate::value::boolean(false))) || ({ let _a3 = crate::compiler_intrinsics::Intrinsic::SlotWrites; crate::compiler_intrinsics::runtime_value(job.heap, _a3, v) } != crate::value::boolean(true))) || ({ let _a4 = job.heap.intrinsic_keys.sequences.hooks; let _a5: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.program); crate::compiler_fields::field_value(job.heap, _a4, &_a5) } != job.heap.intrinsic_keys.sequences.extended)) {
        return crate::value::js_hole();
    }
    let mut method: crate::value::Value = { let _a6 = crate::compiler_intrinsics::Intrinsic::Extended; let _a7 = job.heap.intrinsic_keys.dispatch.count; crate::compiler_intrinsics::known_ordinary_method(job, _a6, v, _a7, 1i64) };
    if (!(crate::value::is_object(method)) || (((method != job.heap.intrinsic_keys.comparison.v_count) && (method != job.heap.intrinsic_keys.comparison.a_count)) && (method != job.heap.intrinsic_keys.comparison.m_count))) {
        return crate::value::js_hole();
    }
    return { let _a8 = job.heap.intrinsic_keys.count; crate::compiler_intrinsics::data_slot(job.heap, v, _a8) };
}

pub fn string_count(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> crate::value::Value {
    
    
    
    
    let mut info: crate::value::Value = { let _a0 = job.heap.intrinsic_keys.dispatch.count; let _a1 = job.heap.intrinsic_keys.info; crate::compiler_intrinsics::data_slot(job.heap, _a0, _a1) };
    if ((((((((((((((((!(crate::value::is_object(info)) || !(crate::value::is_object(job.heap.intrinsic_keys.comparison.counted))) || ({ let _a2 = job.heap.intrinsic_keys.hashing.native; crate::compiler_intrinsics::data_slot(job.heap, info, _a2) } != job.heap.intrinsic_keys.comparison.counted)) || !(crate::value::is_object(job.heap.intrinsic_keys.comparison.count_path))) || !(crate::value::is_object(job.heap.intrinsic_keys.dispatch.maps_has))) || !(crate::value::is_object(job.heap.intrinsic_keys.comparison.sets_has))) || !(crate::value::is_object(job.heap.intrinsic_keys.comparison.queues_has))) || ({ let _a3 = job.heap.intrinsic_keys.slot_first; let _a4: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a3, &_a4) } != crate::value::boolean(false))) || ({ let _a5 = job.heap.intrinsic_keys.op_paths; let _a6 = job.heap.intrinsic_keys.comparison.count_key; crate::compiler_intrinsics::data_slot(job.heap, _a5, _a6) } != job.heap.intrinsic_keys.comparison.count_path)) || ({ let _a7 = job.heap.intrinsic_keys.sequences.hooks; let _a8: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.program); crate::compiler_fields::field_value(job.heap, _a7, &_a8) } != job.heap.intrinsic_keys.sequences.extended)) || !(crate::compiler_hash::plain_protocol(job, info, v))) || !({ let _a9 = job.heap.intrinsic_keys.walk.slots; crate::compiler_intrinsics::primitive_lacks(job.heap, v, _a9) })) || ({ let _a10 = job.heap.intrinsic_keys.dispatch.maps; let _a11 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, _a10, _a11) } != job.heap.intrinsic_keys.dispatch.maps_has)) || ({ let _a12 = job.heap.intrinsic_keys.dispatch.sets; let _a13 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, _a12, _a13) } != job.heap.intrinsic_keys.comparison.sets_has)) || ({ let _a14 = job.heap.intrinsic_keys.comparison.queues; let _a15 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, _a14, _a15) } != job.heap.intrinsic_keys.comparison.queues_has)) || { let _a16 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a16) }.found) || !({ let _a17 = { let _a18 = { let _a19 = job.heap.global; let _a20: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(job.heap, _a19, &_a20) }; let _a21: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.array_is_array); crate::compiler_fields::field_value(job.heap, _a18, &_a21) }; let _a22 = crate::realm::Builtin::ArrayIsArray; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a17, _a22) })) {
        return crate::value::js_hole();
    }
    return crate::value::number(((crate::source_vm::str_len(&*(job.heap), v)) as f64));
}

pub fn compare_vectors(job: &mut crate::source_vm::Job<'_>, mut left: crate::value::Value, mut right: crate::value::Value) -> crate::value::Value {
    
    let mut a: crate::value::Value = crate::compiler_vector::vector_tail(job, left);
    if !(crate::value::is_object(a)) {
        return crate::value::js_hole();
    }
    let mut b: crate::value::Value = crate::compiler_vector::vector_tail(job, right);
    if (!(crate::value::is_object(b)) || ({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.length != { let _a1 = ((crate::value::id(b)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.length)) {
        return crate::value::js_hole();
    }
    for i in 0u32..({ let _a2 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.length) {
        let mut x: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), a, ((i) as i64));
        let mut y: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), b, ((i) as i64));
        if (crate::value::is_hole(x) || crate::value::is_hole(y)) {
            return crate::value::js_hole();
        }
        let mut same: crate::value::Value = scalar_pair(job, x, y);
        if crate::value::is_hole(same) {
            return crate::value::js_hole();
        }
        if (same == crate::value::boolean(false)) {
            return if crate::compiler_vector::vector_walk(job) {
                same
            } else { crate::value::js_hole() };
        }
    }
    return if crate::compiler_vector::vector_walk(job) {
        crate::value::boolean(true)
    } else { crate::value::js_hole() };
}

pub fn scalar_pair(job: &mut crate::source_vm::Job<'_>, mut left: crate::value::Value, mut right: crate::value::Value) -> crate::value::Value {
    
    
    
    if crate::source_vm::equal(job.heap, left, right) {
        return crate::value::boolean(true);
    }
    if ({ let _a0 = job.heap.intrinsic_keys.slot_first; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != crate::value::boolean(false)) {
        return crate::value::js_hole();
    }
    if crate::value::is_object(left) {
        let mut kind: i64 = crate::compiler_intrinsics::class_index({ let _a2 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, left, _a2) });
        if ((kind != 20i64) && (kind != 21i64)) {
            return crate::value::js_hole();
        }
        let mut method: crate::value::Value = if (kind == 20i64) {
            job.heap.intrinsic_keys.keyword_equiv
        } else { job.heap.intrinsic_keys.symbol_equiv };
        if (((!(crate::value::is_object(method)) || ({ let _a3 = crate::compiler_intrinsics::Intrinsic::SlotWrites; crate::compiler_intrinsics::runtime_value(job.heap, _a3, left) } != crate::value::boolean(true))) || ({ let _a4 = job.heap.intrinsic_keys.sequences.hooks; let _a5: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.builtin); crate::compiler_fields::field_value(job.heap, _a4, &_a5) } != job.heap.intrinsic_keys.vectors.builtin_fn)) || ({ let _a6 = crate::compiler_intrinsics::Intrinsic::Builtin; let _a7 = job.heap.intrinsic_keys.equiv_key; crate::compiler_intrinsics::known_ordinary_method(job, _a6, left, _a7, 2i64) } != method)) {
            return crate::value::js_hole();
        }
        let mut op: crate::compiler_intrinsics::Intrinsic = if (kind == 20i64) {
            crate::compiler_intrinsics::Intrinsic::KeywordOf
        } else { crate::compiler_intrinsics::Intrinsic::SymbolOf };
        let mut a: crate::value::Value = crate::compiler_intrinsics::runtime_value(job.heap, op, left);
        let mut b: crate::value::Value = crate::compiler_intrinsics::runtime_value(job.heap, op, right);
        if (crate::value::is_hole(a) || crate::value::is_hole(b)) {
            return crate::value::js_hole();
        }
        if (crate::value::is_undefined(a) || crate::value::is_undefined(b)) {
            return crate::value::boolean(false);
        }
        let mut name: crate::value::Value = if (kind == 20i64) {
            job.heap.intrinsic_keys.fqn
        } else { job.heap.intrinsic_keys.spelling };
        let mut x: crate::value::Value = crate::compiler_intrinsics::data_slot(job.heap, left, name);
        let mut y: crate::value::Value = crate::compiler_intrinsics::data_slot(job.heap, right, name);
        return if (crate::value::is_string(x) && crate::value::is_string(y)) {
            crate::value::boolean(crate::source_vm::equal(job.heap, x, y))
        } else { crate::value::js_hole() };
    }
    if (!(crate::value::is_object(job.heap.intrinsic_keys.comparison.path)) || ({ let _a8 = job.heap.intrinsic_keys.op_paths; let _a9 = job.heap.intrinsic_keys.comparison.pair_name; crate::compiler_intrinsics::data_slot(job.heap, _a8, _a9) } != job.heap.intrinsic_keys.comparison.path)) {
        return crate::value::js_hole();
    }
    if (crate::value::is_null(left) || crate::value::is_undefined(left)) {
        return crate::value::boolean((crate::value::is_null(right) || crate::value::is_undefined(right)));
    }
    if (((((((!(crate::value::is_number(left)) && !(crate::value::is_string(left))) && !(crate::value::is_bool(left))) || crate::value::is_object(right)) || ({ let _a10 = job.heap.intrinsic_keys.sequences.hooks; let _a11: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.builtin); crate::compiler_fields::field_value(job.heap, _a10, &_a11) } != job.heap.intrinsic_keys.vectors.builtin_fn)) || !(crate::value::is_undefined({ let _a12 = crate::compiler_intrinsics::Intrinsic::Builtin; let _a13: [crate::value::Value; 3] = [left, job.heap.intrinsic_keys.equiv_key, crate::value::number(2.0f64)]; crate::compiler_intrinsics::known_method(job, _a12, &_a13[..]) }))) || !(not_structural(job.heap, left, right))) || { let _a14 = job.heap.intrinsic_keys.comparison.date; crate::source_vm::lexical_entry(job, _a14) }.found) {
        return crate::value::js_hole();
    }
    let mut date: crate::value::Value = { let _a15 = job.heap.global; let _a16 = job.heap.intrinsic_keys.comparison.date; crate::compiler_intrinsics::data_slot(job.heap, _a15, _a16) };
    if (!({ let _a17 = crate::realm::Builtin::Date; crate::compiler_intrinsics::builtin_slot(&*(job.heap), date, _a17) }) || ({ let _a18 = ((crate::value::id(date)) as i64); crate::realm::prototype(&*(job.heap), _a18) } != crate::value::object(crate::realm::function_prototype_row()))) {
        return crate::value::js_hole();
    }
    let mut key: crate::value::Value = crate::value::symbol_value(3i64);
    let mut method: crate::source_vm::Own = { let _a19 = crate::realm::function_prototype_row(); crate::source_vm::find_own(job.heap, _a19, key) };
    if (({ let _a20 = ((crate::value::id(date)) as i64); crate::source_vm::find_own(job.heap, _a20, key) }.found || !(method.found)) || !({ let _a21 = method.value; let _a22 = crate::realm::Builtin::FunctionPrototypeHasInstance; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a21, _a22) })) {
        return crate::value::js_hole();
    }
    return crate::value::boolean(false);
}

pub fn not_structural(h: &mut crate::source_vm::Heap, mut left: crate::value::Value, mut right: crate::value::Value) -> bool {
    if (!(no_kind(h, left)) || !(no_kind(h, right))) {
        return false;
    }
    
    
    
    return (((((((((((((crate::value::is_object(h.intrinsic_keys.dispatch.maps_has) && crate::value::is_object(h.intrinsic_keys.comparison.sets_has)) && crate::value::is_object(h.intrinsic_keys.comparison.uuids_has)) && crate::value::is_object(h.intrinsic_keys.comparison.vars_has)) && crate::value::is_object(h.intrinsic_keys.comparison.queues_has)) && crate::value::is_object(h.intrinsic_keys.comparison.compared)) && crate::value::is_object(h.intrinsic_keys.comparison.named)) && ({ let _a0 = h.intrinsic_keys.dispatch.maps; let _a1 = h.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(h, _a0, _a1) } == h.intrinsic_keys.dispatch.maps_has)) && ({ let _a2 = h.intrinsic_keys.dispatch.sets; let _a3 = h.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(h, _a2, _a3) } == h.intrinsic_keys.comparison.sets_has)) && ({ let _a4 = h.intrinsic_keys.atoms.hooks; let _a5 = h.intrinsic_keys.comparison.compared_key; crate::compiler_intrinsics::data_slot(h, _a4, _a5) } == h.intrinsic_keys.comparison.compared)) && ({ let _a6 = h.intrinsic_keys.comparison.queues; let _a7 = h.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(h, _a6, _a7) } == h.intrinsic_keys.comparison.queues_has)) && ({ let _a8 = h.intrinsic_keys.atoms.hooks; let _a9 = h.intrinsic_keys.comparison.named_key; crate::compiler_intrinsics::data_slot(h, _a8, _a9) } == h.intrinsic_keys.comparison.named)) && ({ let _a10 = h.intrinsic_keys.comparison.uuids; let _a11 = h.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(h, _a10, _a11) } == h.intrinsic_keys.comparison.uuids_has)) && ({ let _a12 = h.intrinsic_keys.comparison.vars; let _a13 = h.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(h, _a12, _a13) } == h.intrinsic_keys.comparison.vars_has));
}

pub fn no_kind(h: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    if (crate::value::is_null(v) || crate::value::is_undefined(v)) {
        return true;
    }
    let mut key: crate::value::Value = h.intrinsic_keys.kind;
    return if crate::value::is_object(v) {
        crate::value::is_undefined(crate::compiler_intrinsics::data_slot(h, v, key))
    } else { crate::compiler_intrinsics::primitive_lacks(h, v, key) };
}



pub fn comparison_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> ComparisonKeys {
    return ComparisonKeys { pair_name: crate::source_vm::key_named(h, b"equalPair" as &[u8]), path: crate::compiler_intrinsics::binding(h, t, b"equalPairPath" as &[u8]), date: crate::source_vm::key_named(h, b"Date" as &[u8]), count_key: crate::source_vm::key_named(h, b"count" as &[u8]), count_path: crate::compiler_intrinsics::binding(h, t, b"countPath" as &[u8]), counted: crate::compiler_intrinsics::binding(h, t, b"countedValue" as &[u8]), equiv: crate::compiler_intrinsics::binding(h, t, b"classEquiv" as &[u8]), sequences: crate::compiler_intrinsics::binding(h, t, b"equivSequential" as &[u8]), sequential_test: crate::compiler_intrinsics::binding(h, t, b"sequentialTest" as &[u8]), counted_test: crate::compiler_intrinsics::binding(h, t, b"countedTest" as &[u8]), satisfies_fn: crate::compiler_intrinsics::binding(h, t, b"satisfiesHook" as &[u8]), v_count: crate::compiler_intrinsics::binding(h, t, b"vectorCountMethod" as &[u8]), a_count: crate::compiler_intrinsics::binding(h, t, b"arrayCountMethod" as &[u8]), m_count: crate::compiler_intrinsics::binding(h, t, b"mapCountMethod" as &[u8]), seq_key: crate::source_vm::key_named(h, b"equivSequential" as &[u8]), satisfies: crate::source_vm::key_named(h, b"satisfies" as &[u8]), sets_has: crate::compiler_intrinsics::binding(h, t, b"setsHas" as &[u8]), uuids: crate::compiler_intrinsics::binding(h, t, b"uuids" as &[u8]), uuids_has: crate::compiler_intrinsics::binding(h, t, b"uuidHas" as &[u8]), vars: crate::compiler_intrinsics::binding(h, t, b"vars" as &[u8]), vars_has: crate::compiler_intrinsics::binding(h, t, b"varHas" as &[u8]), queues: crate::compiler_intrinsics::binding(h, t, b"queues" as &[u8]), queues_has: crate::compiler_intrinsics::binding(h, t, b"queueHas" as &[u8]), compared: crate::compiler_intrinsics::binding(h, t, b"comparedSeq" as &[u8]), compared_key: crate::source_vm::key_named(h, b"comparedSeq" as &[u8]), named: crate::compiler_intrinsics::binding(h, t, b"equivNamed" as &[u8]), named_key: crate::source_vm::key_named(h, b"equivNamed" as &[u8]), };
}
