// Emitted from crates/big-boy-pants-js/src/compiler_vector.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct VectorKeys {
    pub conj_method: crate::value::Value,
    pub hash_seq: crate::value::Value,
    pub hash_seq_key: crate::value::Value,
    pub indexed: crate::value::Value,
    pub flat_set: crate::value::Value,
    pub array_map: crate::value::Value,
    pub hash_map: crate::value::Value,
    pub view_rest: crate::value::Value,
    pub sub: crate::value::Value,
    pub shift: crate::value::Value,
    pub root: crate::value::Value,
    pub vector_seq: crate::value::Value,
    pub view_next: crate::value::Value,
    pub hash_method: crate::value::Value,
    pub hash_test: crate::value::Value,
    pub hash_path: crate::value::Value,
    pub map_hash: crate::value::Value,
    pub named_hash: crate::value::Value,
    pub vector_hash: crate::value::Value,
    pub set_hash: crate::value::Value,
    pub impl_: crate::value::Value,
    pub builtin_fn: crate::value::Value,
    pub native_hash: crate::value::Value,
    pub caller: crate::value::Value,
    pub hash: crate::value::Value,
    pub stored: crate::value::Value,
    pub implements_key: crate::value::Value,
    pub builtin: crate::value::Value,
    pub number_ctor: crate::value::Value,
    pub floor: crate::value::Value,
    pub finite: crate::value::Value,
    pub safe_integer: crate::value::Value,
    pub includes: crate::value::Value,
    pub hash_name: crate::value::Value,
    pub mask_name: crate::value::Value,
    pub marker_name: crate::value::Value,
    pub arity_two: crate::value::Value,
    pub minimum: crate::value::Value,
    pub editor: crate::value::Value,
}
unsafe impl bbp_rt::Pod for VectorKeys {}
impl Default for VectorKeys {
    fn default() -> Self {
        Self {
            conj_method: crate::value::js_hole(),
            hash_seq: crate::value::js_hole(),
            hash_seq_key: crate::value::js_hole(),
            indexed: crate::value::js_hole(),
            flat_set: crate::value::js_hole(),
            array_map: crate::value::js_hole(),
            hash_map: crate::value::js_hole(),
            view_rest: crate::value::js_hole(),
            sub: crate::value::js_hole(),
            shift: crate::value::js_hole(),
            root: crate::value::js_hole(),
            vector_seq: crate::value::js_hole(),
            view_next: crate::value::js_hole(),
            hash_method: crate::value::js_hole(),
            hash_test: crate::value::js_hole(),
            hash_path: crate::value::js_hole(),
            map_hash: crate::value::js_hole(),
            named_hash: crate::value::js_hole(),
            vector_hash: crate::value::js_hole(),
            set_hash: crate::value::js_hole(),
            impl_: crate::value::js_hole(),
            builtin_fn: crate::value::js_hole(),
            native_hash: crate::value::js_hole(),
            caller: crate::value::js_hole(),
            hash: crate::value::js_hole(),
            stored: crate::value::js_hole(),
            implements_key: crate::value::js_hole(),
            builtin: crate::value::js_hole(),
            number_ctor: crate::value::js_hole(),
            floor: crate::value::js_hole(),
            finite: crate::value::js_hole(),
            safe_integer: crate::value::js_hole(),
            includes: crate::value::js_hole(),
            hash_name: crate::value::js_hole(),
            mask_name: crate::value::js_hole(),
            marker_name: crate::value::js_hole(),
            arity_two: crate::value::js_hole(),
            minimum: crate::value::js_hole(),
            editor: crate::value::js_hole(),
        }
    }
}

pub fn vector_view(h: &mut crate::source_vm::Heap, mut v: crate::value::Value, mut method: crate::value::Value) -> crate::value::Value {
    
    
    
    if (method == h.intrinsic_keys.vectors.vector_seq) {
        let mut count: i64 = crate::source_vm::number_index({ let _a0 = h.intrinsic_keys.count; crate::compiler_intrinsics::data_slot(h, v, _a0) });
        if (count == 0i64) {
            return crate::value::js_null();
        }
        if ((count < 0i64) || (count > 32i64)) {
            return crate::value::js_hole();
        }
        let mut a: crate::value::Value = { let _a1 = h.intrinsic_keys.descriptors.tail; crate::compiler_intrinsics::data_slot(h, v, _a1) };
        let mut caller: crate::value::Value = { let _a2 = h.intrinsic_keys.vectors.caller; crate::compiler_intrinsics::data_slot(h, v, _a2) };
        if ((!(crate::value::is_object(a)) || ({ let _a3 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(h), _a3) }.kind != 1i8)) || crate::value::is_hole(caller)) {
            return crate::value::js_hole();
        }
        let mut indexed: crate::value::Value = if crate::source_vm::truthy(&*(h), caller) {
            crate::value::boolean(true)
        } else { crate::value::number(2.0f64) };
        return { let _a4 = h.intrinsic_keys.cells.indexed_seq; let _a5: [crate::value::Value; 4] = [a, crate::value::number(0.0f64), indexed, h.intrinsic_keys.vectors.indexed]; crate::construct_cache::stamped_cell(h, _a4, &_a5[..]) };
    }
    if ((method != h.intrinsic_keys.vectors.view_next) && (method != h.intrinsic_keys.vectors.view_rest)) {
        return crate::value::js_hole();
    }
    let mut arr: crate::value::Value = { let _a6 = h.intrinsic_keys.array; crate::compiler_intrinsics::data_slot(h, v, _a6) };
    let mut kind: crate::value::Value = { let _a7 = h.intrinsic_keys.cells.view; crate::compiler_intrinsics::data_slot(h, v, _a7) };
    if ((!(crate::value::is_object(arr)) || ({ let _a8 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(h), _a8) }.kind != 1i8)) || !(crate::value::is_string(kind))) {
        return crate::value::js_hole();
    }
    if (!({ let _a9 = h.intrinsic_keys.vectors.indexed; crate::source_vm::same_text(&*(h), kind, _a9) }) && ((method == h.intrinsic_keys.vectors.view_rest) || ((!({ let _a10 = h.intrinsic_keys.vectors.flat_set; crate::source_vm::same_text(&*(h), kind, _a10) }) && !({ let _a11 = h.intrinsic_keys.vectors.hash_map; crate::source_vm::same_text(&*(h), kind, _a11) })) && !({ let _a12 = h.intrinsic_keys.vectors.array_map; crate::source_vm::same_text(&*(h), kind, _a12) })))) {
        return crate::value::js_hole();
    }
    let mut i: i64 = crate::source_vm::number_index({ let _a13 = h.intrinsic_keys.cells.i; crate::compiler_intrinsics::data_slot(h, v, _a13) });
    if (i < 0i64) {
        return crate::value::js_hole();
    }
    if ((i).wrapping_add(1i64) >= (({ let _a14 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(h), _a14) }.length) as i64)) {
        return if (method == h.intrinsic_keys.vectors.view_next) {
            crate::value::js_null()
        } else { h.intrinsic_keys.sequences.empty };
    }
    let mut indexed: crate::value::Value = { let _a15 = h.intrinsic_keys.cells.indexed; crate::compiler_intrinsics::data_slot(h, v, _a15) };
    if crate::value::is_hole(indexed) {
        return crate::value::js_hole();
    }
    return { let _a16 = h.intrinsic_keys.cells.indexed_seq; let _a17: [crate::value::Value; 4] = [arr, crate::value::number((((i).wrapping_add(1i64)) as f64)), indexed, kind]; crate::construct_cache::stamped_cell(h, _a16, &_a17[..]) };
}

pub fn append_vector(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    
    
    let mut v: crate::value::Value = crate::realm::arg(args, 0i64);
    if (!(crate::value::is_object(v)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) {
        return crate::value::js_hole();
    }
    let mut sub: crate::value::Value = { let _a1 = job.heap.intrinsic_keys.vectors.sub; crate::compiler_intrinsics::data_slot(job.heap, v, _a1) };
    if (crate::value::is_hole(sub) || crate::source_vm::truthy(&*(job.heap), sub)) {
        return crate::value::js_hole();
    }
    let mut count: i64 = crate::source_vm::number_index({ let _a2 = job.heap.intrinsic_keys.count; crate::compiler_intrinsics::data_slot(job.heap, v, _a2) });
    if (((count < 0i64) || (count >= 2147483647i64)) || ((count != 0i64) && ((count & 31i64) == 0i64))) {
        return crate::value::js_hole();
    }
    let mut shift: crate::value::Value = { let _a3 = job.heap.intrinsic_keys.vectors.shift; crate::compiler_intrinsics::data_slot(job.heap, v, _a3) };
    let mut root: crate::value::Value = { let _a4 = job.heap.intrinsic_keys.vectors.root; crate::compiler_intrinsics::data_slot(job.heap, v, _a4) };
    let mut tail: crate::value::Value = { let _a5 = job.heap.intrinsic_keys.descriptors.tail; crate::compiler_intrinsics::data_slot(job.heap, v, _a5) };
    if ((((((((crate::value::is_hole(shift) || crate::value::is_hole(root)) || !(crate::value::is_object(tail))) || ({ let _a6 = ((crate::value::id(tail)) as i64); crate::source_vm::node(&*(job.heap), _a6) }.kind != 1i8)) || crate::source_vm::initialized({ let _a7 = ((crate::value::id(tail)) as i64); crate::source_vm::node(&*(job.heap), _a7) })) || ((({ let _a8 = ((crate::value::id(tail)) as i64); crate::source_vm::node(&*(job.heap), _a8) }.length) as i64) != (count & 31i64))) || !(crate::source_vm::clean_indices(job.heap))) || { let _a9 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a9) }.found) || ({ let _a10 = job.heap.global; let _a11: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(job.heap, _a10, &_a11) } != crate::value::object(crate::realm::array_constructor_row()))) {
        return crate::value::js_hole();
    }
    let mut n: i64 = (count & 31i64);
    if (!(crate::source_vm::nodes_fit(&*(job.heap), 2i64)) || !({ let _a12 = (n).wrapping_add(5i64); crate::source_vm::values_fit(&*(job.heap), _a12) })) {
        return crate::value::js_hole();
    }
    let mut items: [crate::value::Value; 32] = [crate::value::js_undefined(); 32i64 as usize];
    for i in 0i64..(n) {
        { let _ix13 = (i) as usize; let _rhs14 = crate::compiler_intrinsics::dense_slot(&*(job.heap), tail, i); items[_ix13] = _rhs14; }
        if crate::value::is_hole(bbp_rt::idx_nobc(&(items)[..], (i) as usize)) {
            return crate::value::js_hole();
        }
    }
    { let _ix15 = (n) as usize; let _rhs16 = crate::realm::arg(args, 1i64); items[_ix15] = _rhs16; }
    let mut result: crate::value::Value = crate::regexp_object::new_array(job.heap, &(items)[..((n).wrapping_add(1i64)) as usize]);
    return { let _a17 = job.heap.intrinsic_keys.imports.vector; let _a18: [crate::value::Value; 6] = [crate::realm::arg(args, 2i64), crate::value::number((((count).wrapping_add(1i64)) as f64)), shift, root, result, crate::value::js_null()]; crate::construct_cache::stamped_cell(job.heap, _a17, &_a18[..]) };
}

pub fn vector_tail(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value) -> crate::value::Value {
    
    
    if ((!(crate::value::is_object(value)) || ({ let _a0 = ((crate::value::id(value)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) || ({ let _a1 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, value, _a1) } != crate::value::number(1.0f64))) {
        return crate::value::js_hole();
    }
    let mut count: i64 = crate::source_vm::number_index({ let _a2 = job.heap.intrinsic_keys.count; crate::compiler_intrinsics::data_slot(job.heap, value, _a2) });
    if ((((count < 1i64) || (count > 32i64)) || !({ let _a3 = job.heap.intrinsic_keys.sequences.seq_key; let _a4 = job.heap.intrinsic_keys.vectors.vector_seq; seq_method(job, value, _a3, _a4) })) || crate::value::is_hole({ let _a5 = job.heap.intrinsic_keys.vectors.caller; crate::compiler_intrinsics::data_slot(job.heap, value, _a5) })) {
        return crate::value::js_hole();
    }
    let mut tail: crate::value::Value = { let _a6 = job.heap.intrinsic_keys.descriptors.tail; crate::compiler_intrinsics::data_slot(job.heap, value, _a6) };
    if (((!(crate::value::is_object(tail)) || ({ let _a7 = ((crate::value::id(tail)) as i64); crate::source_vm::node(&*(job.heap), _a7) }.kind != 1i8)) || ((({ let _a8 = ((crate::value::id(tail)) as i64); crate::source_vm::node(&*(job.heap), _a8) }.length) as i64) != count)) || crate::source_vm::initialized({ let _a9 = ((crate::value::id(tail)) as i64); crate::source_vm::node(&*(job.heap), _a9) })) {
        return crate::value::js_hole();
    }
    return tail;
}

pub fn seq_method(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value, mut key: crate::value::Value, mut expected: crate::value::Value) -> bool {
    return (crate::value::is_object(expected) && ({ let _a0 = crate::compiler_intrinsics::Intrinsic::Extended; crate::compiler_intrinsics::known_ordinary_method(job, _a0, v, key, 1i64) } == expected));
}

pub fn vector_walk(job: &mut crate::source_vm::Job<'_>) -> bool {
    
    
    
    let mut proto: crate::value::Value = job.heap.intrinsic_keys.cells.indexed_class;
    return ((((({ let _a0 = job.heap.intrinsic_keys.slot_first; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } == crate::value::boolean(false)) && ({ let _a2 = job.heap.intrinsic_keys.sequences.hooks; let _a3: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.program); crate::compiler_fields::field_value(job.heap, _a2, &_a3) } == job.heap.intrinsic_keys.sequences.extended)) && crate::descriptor_export::ordinary_views(job.heap)) && { let _a4 = job.heap.intrinsic_keys.sequences.first_key; let _a5 = job.heap.intrinsic_keys.sequences.view_first; seq_method(job, proto, _a4, _a5) }) && { let _a6 = job.heap.intrinsic_keys.sequences.next_key; let _a7 = job.heap.intrinsic_keys.vectors.view_next; seq_method(job, proto, _a6, _a7) });
}

pub fn vector_items_hash(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value) -> crate::value::Value {
    
    
    let mut items: crate::value::Value = vector_tail(job, value);
    if (((!(crate::value::is_object(items)) || !(crate::compiler_hash::original_imul(job))) || ({ let _a0 = job.heap.intrinsic_keys.op_paths; let _a1 = job.heap.intrinsic_keys.vectors.hash; crate::compiler_intrinsics::data_slot(job.heap, _a0, _a1) } != job.heap.intrinsic_keys.vectors.hash_path)) || !(vector_walk(job))) {
        return crate::value::js_hole();
    }
    let mut n: i64 = (({ let _a2 = ((crate::value::id(items)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.length) as i64);
    let mut hash: u32 = 1u32;
    for i in 0i64..(n) {
        let mut item: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), items, i);
        if crate::value::is_hole(item) {
            return crate::value::js_hole();
        }
        let mut store: i64 = -1i64;
        let mut vector: bool = false;
        let mut result: crate::value::Value = known_hash(job, item, &mut store, &mut vector);
        if ((store >= 0i64) || !(crate::value::is_number(result))) {
            return crate::value::js_hole();
        }
        hash = ((hash).wrapping_mul(31u32)).wrapping_add(((crate::source_vm::to_uint32(crate::value::num(result))) as u32));
    }
    return crate::value::number(((crate::source_vm::signed32(((crate::source_vm::mix_collection_hash(hash, n)) as i64))) as f64));
}

pub fn known_hash(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value, store: &mut i64, vector: &mut bool) -> crate::value::Value {
    if (crate::value::is_null(value) || crate::value::is_undefined(value)) {
        return crate::value::number(0.0f64);
    }
    
    
    
    let mut hooks: crate::value::Value = job.heap.intrinsic_keys.sequences.hooks;
    if (({ let _a0 = job.heap.intrinsic_keys.slot_first; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != crate::value::boolean(false)) || ({ let _a2: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.hooks_impl); crate::compiler_fields::field_value(job.heap, hooks, &_a2) } != job.heap.intrinsic_keys.vectors.impl_)) {
        return crate::value::js_hole();
    }
    if ((crate::value::is_number(value) || crate::value::is_string(value)) || crate::value::is_bool(value)) {
        return scalar_hash(job, value);
    }
    if (!(crate::value::is_object(value)) || ({ let _a3 = ((crate::value::id(value)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.kind != 0i8)) {
        return crate::value::js_hole();
    }
    let mut cached: crate::value::Value = { let _a4 = job.heap.intrinsic_keys.vectors.stored; crate::compiler_intrinsics::data_slot(job.heap, value, _a4) };
    if (((!(crate::value::is_number(cached)) && !(crate::value::is_null(cached))) || ({ let _a5: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.builtin); crate::compiler_fields::field_value(job.heap, hooks, &_a5) } != job.heap.intrinsic_keys.vectors.builtin_fn)) || ({ let _a6 = crate::compiler_intrinsics::Intrinsic::Implements; let _a7: [crate::value::Value; 2] = [job.heap.intrinsic_keys.vectors.hash_test, value]; crate::compiler_hash::protocol_test(job, _a6, &_a7[..]) } != crate::value::boolean(true))) {
        return crate::value::js_hole();
    }
    let mut method: crate::value::Value = { let _a8 = crate::compiler_intrinsics::Intrinsic::Builtin; let _a9 = job.heap.intrinsic_keys.vectors.hash_method; crate::compiler_intrinsics::known_ordinary_method(job, _a8, value, _a9, 1i64) };
    if !(crate::value::is_object(method)) {
        return crate::value::js_hole();
    }
    if crate::value::is_null(cached) {
        *vector = (method == job.heap.intrinsic_keys.vectors.vector_hash);
        return if (method == job.heap.intrinsic_keys.vectors.named_hash) {
            named_cache(job, value, store)
        } else { crate::value::js_hole() };
    }
    if (method == job.heap.intrinsic_keys.vectors.vector_hash) {
        if crate::value::is_hole({ let _a10 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, value, _a10) }) {
            return crate::value::js_hole();
        }
    } else if (((method != job.heap.intrinsic_keys.vectors.map_hash) && (method != job.heap.intrinsic_keys.vectors.named_hash)) && (method != job.heap.intrinsic_keys.vectors.set_hash)) {
        return crate::value::js_hole();
    }
    return crate::value::number(((crate::source_vm::to_int32(crate::value::num(cached))) as f64));
}

pub fn scalar_hash(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value) -> crate::value::Value {
    
    
    
    
    if crate::value::is_number(value) {
        if (!(((crate::value::num(value) >= -9007199254740991.0f64) && (crate::value::num(value) <= 9007199254740991.0f64))) || (crate::value::num(value) != crate::gs_std_math::trunc__f64(crate::value::num(value)))) {
            return crate::value::js_hole();
        }
    } else if (crate::value::is_string(value) && (crate::source_vm::str_len(&*(job.heap), value) > 1024i64)) {
        return crate::value::js_hole();
    }
    if !({ let _a0 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::primitive_lacks(job.heap, value, _a0) }) {
        return crate::value::js_hole();
    }
    let mut info: crate::value::Value = { let _a1 = job.heap.intrinsic_keys.vectors.hash_test; let _a2: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.info); crate::compiler_fields::field_value(job.heap, _a1, &_a2) };
    let mut mask: crate::value::Value = { let _a3 = job.heap.intrinsic_keys.mask; crate::compiler_intrinsics::data_slot(job.heap, info, _a3) };
    if ((((((({ let _a4 = job.heap.intrinsic_keys.hashing.native; crate::compiler_intrinsics::data_slot(job.heap, info, _a4) } != job.heap.intrinsic_keys.vectors.native_hash) || !(crate::value::is_null({ let _a5 = job.heap.intrinsic_keys.hashing.kinds; crate::compiler_intrinsics::data_slot(job.heap, info, _a5) }))) || !(crate::value::is_number(crate::compiler_intrinsics::dense_slot(&*(job.heap), mask, 1i64)))) || !({ let _a6 = { let _a7 = crate::compiler_intrinsics::dense_slot(&*(job.heap), mask, 0i64); crate::compiler_intrinsics::protocol_key(job.heap, _a7) }; crate::compiler_intrinsics::primitive_lacks(job.heap, value, _a6) })) || !({ let _a8 = { let _a9 = { let _a10 = job.heap.intrinsic_keys.hashing.marker; crate::compiler_intrinsics::data_slot(job.heap, info, _a10) }; crate::compiler_intrinsics::protocol_key(job.heap, _a9) }; crate::compiler_intrinsics::primitive_lacks(job.heap, value, _a8) })) || !({ let _a11 = job.heap.intrinsic_keys.vectors.hash_name; crate::compiler_intrinsics::no_demand(job, _a11, value) })) || !({ let _a12 = { let _a13 = crate::value::object(crate::realm::array_prototype_row()); let _a14 = job.heap.intrinsic_keys.vectors.includes; crate::compiler_intrinsics::data_slot(job.heap, _a13, _a14) }; let _a15 = crate::realm::Builtin::ArrayPrototypeIncludes; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a12, _a15) })) {
        return crate::value::js_hole();
    }
    if crate::value::is_string(value) {
        if (!(crate::compiler_hash::original_imul(job)) || !(crate::compiler_hash::original_chars(job.heap, value))) {
            return crate::value::js_hole();
        }
        return crate::value::number(((crate::source_vm::signed32(((crate::source_vm::hash_int(crate::source_vm::string_hash(&*(job.heap), value))) as i64))) as f64));
    }
    if crate::value::is_bool(value) {
        return crate::value::number(if (value == crate::value::boolean(true)) {
            1231.0f64
        } else { 1237.0f64 });
    }
    return integer_hash(job, value);
}

pub fn integer_hash(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value) -> crate::value::Value {
    
    
    
    if ({ let _a0 = job.heap.intrinsic_keys.vectors.number_ctor; crate::source_vm::lexical_entry(job, _a0) }.found || { let _a1 = job.heap.intrinsic_keys.hashing.math; crate::source_vm::lexical_entry(job, _a1) }.found) {
        return crate::value::js_hole();
    }
    let mut num: crate::value::Value = { let _a2 = job.heap.global; let _a3 = job.heap.intrinsic_keys.vectors.number_ctor; crate::compiler_intrinsics::data_slot(job.heap, _a2, _a3) };
    if ((!({ let _a4 = { let _a5 = job.heap.intrinsic_keys.vectors.safe_integer; crate::compiler_intrinsics::data_slot(job.heap, num, _a5) }; let _a6 = crate::realm::Builtin::NumberIsSafeInteger; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a4, _a6) }) || !({ let _a7 = { let _a8 = job.heap.intrinsic_keys.vectors.finite; crate::compiler_intrinsics::data_slot(job.heap, num, _a8) }; let _a9 = crate::realm::Builtin::NumberIsFinite; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a7, _a9) })) || !({ let _a10 = { let _a11 = { let _a12 = job.heap.global; let _a13 = job.heap.intrinsic_keys.hashing.math; crate::compiler_intrinsics::data_slot(job.heap, _a12, _a13) }; let _a14 = job.heap.intrinsic_keys.vectors.floor; crate::compiler_intrinsics::data_slot(job.heap, _a11, _a14) }; let _a15 = crate::realm::Builtin::MathFloor; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a10, _a15) })) {
        return crate::value::js_hole();
    }
    return crate::value::number(((crate::source_vm::signed32(((crate::source_vm::number_hash(crate::value::num(value))) as i64))) as f64));
}

pub fn named_cache(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value, store: &mut i64) -> crate::value::Value {
    
    
    let mut kind: i64 = crate::compiler_intrinsics::class_index({ let _a0 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, v, _a0) });
    if ((kind != 20i64) && (kind != 21i64)) {
        return crate::value::js_hole();
    }
    let mut index: i64 = { let _a1 = job.heap.intrinsic_keys.vectors.stored; crate::compiler_trie::trie_field(job, v, _a1) };
    if ((index < 0i64) || !(crate::compiler_hash::original_imul(job))) {
        return crate::value::js_hole();
    }
    let mut name: crate::value::Value = { let _a2 = job.heap.intrinsic_keys.name; crate::compiler_intrinsics::data_slot(job.heap, v, _a2) };
    let mut ns: crate::value::Value = { let _a3 = job.heap.intrinsic_keys.identifier; crate::compiler_intrinsics::data_slot(job.heap, v, _a3) };
    if (!(crate::compiler_hash::original_chars(job.heap, name)) || ((!(crate::value::is_null(ns)) && !(crate::value::is_undefined(ns))) && !(crate::compiler_hash::original_chars(job.heap, ns)))) {
        return crate::value::js_hole();
    }
    let mut hash: u32 = crate::source_vm::hash_named(&*(job.heap), name, ns);
    if (kind == 20i64) {
        hash = (hash).wrapping_add(2654435769u32);
    }
    *store = index;
    return crate::value::number(((crate::source_vm::signed32(((hash) as i64))) as f64));
}

pub fn direct_hash(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value, path: bool) -> crate::value::Value {
    let mut store: i64 = -1i64;
    let mut hash: crate::value::Value = plan_hash(job, value, path, &mut store);
    if (((store >= 0i64) && crate::value::is_number(hash)) && (job.heap.fault == crate::source_vm::Fault::None)) {
        { let _a0 = ((crate::value::id(value)) as i64); crate::source_vm::write_own(job.heap, _a0, store, hash) };
    }
    return hash;
}

pub fn plan_hash(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value, path: bool, store: &mut i64) -> crate::value::Value {
    
    
    
    if !(path) {
        if ({ let _a0 = job.heap.intrinsic_keys.slot_first; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != crate::value::boolean(false)) {
            return immediate_hash(job, value);
        }
        if (crate::value::is_hole({ let _a2 = crate::compiler_intrinsics::Intrinsic::SlotWrites; crate::compiler_intrinsics::runtime_value(job.heap, _a2, value) }) || ({ let _a3 = job.heap.intrinsic_keys.op_paths; let _a4 = job.heap.intrinsic_keys.vectors.hash; crate::compiler_intrinsics::data_slot(job.heap, _a3, _a4) } != job.heap.intrinsic_keys.vectors.hash_path)) {
            return crate::value::js_hole();
        }
    }
    let mut vector: bool = false;
    let mut result: crate::value::Value = known_hash(job, value, store, &mut vector);
    if !(vector) {
        return result;
    }
    if ((crate::value::is_hole({ let _a5 = job.heap.intrinsic_keys.chunks.comparisons; let _a6 = job.heap.intrinsic_keys.on; crate::compiler_intrinsics::data_slot(job.heap, _a5, _a6) }) || !(crate::value::is_object(job.heap.intrinsic_keys.vectors.hash_seq))) || ({ let _a7 = job.heap.intrinsic_keys.atoms.hooks; let _a8 = job.heap.intrinsic_keys.vectors.hash_seq_key; crate::compiler_intrinsics::data_slot(job.heap, _a7, _a8) } != job.heap.intrinsic_keys.vectors.hash_seq)) {
        return crate::value::js_hole();
    }
    let mut index: i64 = { let _a9 = job.heap.intrinsic_keys.vectors.stored; crate::compiler_trie::trie_field(job, value, _a9) };
    if (index < 0i64) {
        return crate::value::js_hole();
    }
    let mut hash: crate::value::Value = vector_items_hash(job, value);
    if crate::value::is_number(hash) {
        *store = index;
    }
    return hash;
}

pub fn immediate_hash(job: &mut crate::source_vm::Job<'_>, mut value: crate::value::Value) -> crate::value::Value {
    if ((!(crate::value::is_number(value)) || !(((crate::value::num(value) >= -9007199254740991.0f64) && (crate::value::num(value) <= 9007199254740991.0f64)))) || (crate::value::num(value) != crate::gs_std_math::trunc__f64(crate::value::num(value)))) {
        return crate::value::js_hole();
    }
    
    
    
    if ((((({ let _a0 = job.heap.intrinsic_keys.slot_first; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != crate::value::boolean(true)) || !(crate::value::is_undefined({ let _a2 = job.heap.intrinsic_keys.op_paths; let _a3 = job.heap.intrinsic_keys.vectors.hash; crate::compiler_intrinsics::data_slot(job.heap, _a2, _a3) }))) || !({ let _a4 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::primitive_lacks(job.heap, value, _a4) })) || !({ let _a5 = job.heap.intrinsic_keys.vectors.mask_name; crate::compiler_intrinsics::primitive_lacks(job.heap, value, _a5) })) || !({ let _a6 = job.heap.intrinsic_keys.vectors.marker_name; crate::compiler_intrinsics::primitive_lacks(job.heap, value, _a6) })) {
        return crate::value::js_hole();
    }
    return integer_hash(job, value);
}

pub fn reduce_vector(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    if (((((args).len() as i64) != 5i64) || !(crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) || ((bbp_rt::idx_nobc(&(args)[..], (4i64) as usize) != crate::value::number(2.0f64)) && (bbp_rt::idx_nobc(&(args)[..], (4i64) as usize) != crate::value::number(3.0f64)))) {
        return crate::value::js_hole();
    }
    
    
    
    
    let mut store: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut rf: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize);
    let mut i: i64 = crate::source_vm::number_index(bbp_rt::idx_nobc(&(args)[..], (3i64) as usize));
    let mut n: i64 = crate::source_vm::number_index({ let _a0 = job.heap.intrinsic_keys.count; crate::compiler_intrinsics::data_slot(job.heap, store, _a0) });
    if (((((((i < 0i64) || (i >= n)) || (n > 2147483647i64)) || ((n).wrapping_sub(i) > 1048576i64)) || !(crate::value::is_undefined({ let _a1 = job.heap.intrinsic_keys.vectors.sub; crate::compiler_intrinsics::data_slot(job.heap, store, _a1) }))) || ({ let _a2 = ((crate::value::id(rf)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind != 2i8)) || !(crate::compiler_fields::ordinary_call(job.heap, rf))) {
        return crate::value::js_hole();
    }
    let mut step: crate::value::Value = { let _a3 = job.heap.intrinsic_keys.vectors.arity_two; crate::compiler_intrinsics::data_slot(job.heap, rf, _a3) };
    if (!(crate::value::is_object(step)) || ((((step != job.heap.intrinsic_keys.chunks.sum) && (step != job.heap.intrinsic_keys.chunks.difference)) && (step != job.heap.intrinsic_keys.chunks.product)) && (step != job.heap.intrinsic_keys.chunks.quotient))) {
        return crate::value::js_hole();
    }
    let mut first: bool = (bbp_rt::idx_nobc(&(args)[..], (4i64) as usize) == crate::value::number(2.0f64));
    if (!(first) && !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)))) {
        return crate::value::js_hole();
    }
    let mut result: f64 = if first {
        0.0f64
    } else { crate::value::num(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)) };
    let mut tail: crate::value::Value = { let _a4 = job.heap.intrinsic_keys.descriptors.tail; crate::compiler_intrinsics::data_slot(job.heap, store, _a4) };
    let mut boundary: i64 = ((n).wrapping_sub(1i64) & -32i64);
    let mut height: i64 = 0i64;
    let mut root: crate::value::Value = crate::value::js_hole();
    if (n > 32i64) {
        let mut math: crate::value::Value = job.heap.intrinsic_keys.hashing.math;
        if (crate::source_vm::lexical_entry(job, math).found || !({ let _a5 = { let _a6 = { let _a7 = job.heap.global; crate::compiler_intrinsics::data_slot(job.heap, _a7, math) }; let _a8 = job.heap.intrinsic_keys.vectors.minimum; crate::compiler_intrinsics::data_slot(job.heap, _a6, _a8) }; let _a9 = crate::realm::Builtin::MathMin; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a5, _a9) })) {
            return crate::value::js_hole();
        }
        if (i < boundary) {
            height = crate::source_vm::number_index({ let _a10 = job.heap.intrinsic_keys.vectors.shift; crate::compiler_intrinsics::data_slot(job.heap, store, _a10) });
            root = { let _a11 = job.heap.intrinsic_keys.vectors.root; crate::compiler_intrinsics::data_slot(job.heap, store, _a11) };
            if (((((height < 5i64) || (height > 30i64)) || (bbp_rt::euclid_mod(height, 5i64) != 0i64)) || crate::value::is_hole(tail)) || crate::value::is_undefined(tail)) {
                return crate::value::js_hole();
            }
        }
    }
    while (i < n) {
        let mut leaf: crate::value::Value = tail;
        if (i < boundary) {
            leaf = root;
            let mut shift: i64 = height;
            while (shift > 0i64) {
                leaf = { let _a12 = ((i).wrapping_shr((shift) as u32) & 31i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), leaf, _a12) };
                shift = (shift).wrapping_sub(5i64);
            }
        }
        let mut stop: i64 = crate::gs_std_std::min__i64(n, ((i | 31i64)).wrapping_add(1i64));
        while (i < stop) {
            let mut item: crate::value::Value = { let _a13 = (i & 31i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), leaf, _a13) };
            if !(crate::value::is_number(item)) {
                return crate::value::js_hole();
            }
            if first {
                result = crate::value::num(item);
                first = false;
            } else if (step == job.heap.intrinsic_keys.chunks.sum) {
                result += crate::value::num(item);
            } else if (step == job.heap.intrinsic_keys.chunks.difference) {
                result -= crate::value::num(item);
            } else if (step == job.heap.intrinsic_keys.chunks.product) {
                result *= crate::value::num(item);
            } else {
                result /= crate::value::num(item);
            }
            i = (i).wrapping_add(1i64);
        }
    }
    return crate::value::number(result);
}

pub fn push_tail(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    if (((((args).len() as i64) != 5i64) || !(crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (4i64) as usize)))) || !(crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (3i64) as usize)))) {
        return crate::value::js_hole();
    }
    
    let mut key: crate::value::Value = job.heap.intrinsic_keys.vectors.editor;
    let mut count: i64 = crate::source_vm::number_index(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize));
    let mut shift: i64 = crate::source_vm::number_index(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize));
    if (((((count < 32i64) || (shift < 5i64)) || (shift > 30i64)) || (bbp_rt::euclid_mod(shift, 5i64) != 0i64)) || !(crate::source_vm::clean_indices(job.heap))) {
        return crate::value::js_hole();
    }
    let mut array: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (2i64) as usize);
    while (shift > 0i64) {
        if (!(crate::value::is_object(array)) || !({ let _a0 = ((crate::value::id(array)) as i64); crate::source_vm::writable(&*(job), _a0) })) {
            return crate::value::js_hole();
        }
        let a: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(array)) as i64); crate::source_vm::node(&*(job.heap), _a1) });
        if ((((((a.kind != 1i8) || crate::source_vm::initialized(&a)) || !(crate::source_vm::implicit_parent(&a))) || (crate::source_vm::array_flags(&a) != 0u32)) || crate::source_vm::non_extensible(&a)) || (crate::compiler_intrinsics::data_slot(job.heap, array, key) != bbp_rt::idx_nobc(&(args)[..], (4i64) as usize))) {
            return crate::value::js_hole();
        }
        let mut index: i64 = (((count).wrapping_sub(1i64)).wrapping_shr((shift) as u32) & 31i64);
        if (shift == 5i64) {
            if !({ let _a2 = bbp_rt::idx_nobc(&(args)[..], (3i64) as usize); crate::source_vm::set_element(job.heap, array, index, _a2) }) {
                return crate::value::js_undefined();
            }
            return bbp_rt::idx_nobc(&(args)[..], (2i64) as usize);
        }
        array = crate::compiler_intrinsics::dense_slot(&*(job.heap), array, index);
        shift = (shift).wrapping_sub(5i64);
    }
    return crate::value::js_hole();
}

pub fn vector_from_items(job: &mut crate::source_vm::Job<'_>, mut items: crate::value::Value, mut hash: crate::value::Value) -> crate::value::Value {
    
    
    if ((((!(crate::compiler_trie::ordinary_routing_slots(job.heap, items)) || !(crate::array_callbacks::intrinsic_species(job.heap))) || { let _a0 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a0) }.found) || ({ let _a1 = job.heap.global; let _a2: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(job.heap, _a1, &_a2) } != crate::value::object(crate::realm::array_constructor_row()))) || !({ let _a3 = { let _a4 = crate::value::object(crate::realm::array_constructor_row()); let _a5: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.array_is_array); crate::compiler_fields::field_value(job.heap, _a4, &_a5) }; let _a6 = crate::realm::Builtin::ArrayIsArray; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a3, _a6) })) {
        return crate::value::js_hole();
    }
    let mut n: i64 = (({ let _a7 = ((crate::value::id(items)) as i64); crate::source_vm::node(&*(job.heap), _a7) }.length) as i64);
    if (!(crate::source_vm::nodes_fit(&*(job.heap), 3i64)) || !({ let _a8 = (n).wrapping_add(4i64); crate::source_vm::values_fit(&*(job.heap), _a8) })) {
        return crate::value::js_hole();
    }
    let mut elements: bbp_rt::InlineVec<crate::value::Value, 32> = bbp_rt::InlineVec::new();
    for i in 0i64..(n) {
        let mut v: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), items, i);
        if crate::value::is_hole(v) {
            return crate::value::js_hole();
        }
        (elements).push(v);
    }
    let mut tail: crate::value::Value = crate::regexp_object::new_array(job.heap, &(elements)[..]);
    let mut root: crate::value::Value = crate::regexp_object::new_array(job.heap, &[]);
    return { let _a9 = job.heap.intrinsic_keys.imports.vector; let _a10: [crate::value::Value; 6] = [crate::value::js_null(), crate::value::number(((n) as f64)), crate::value::number(5.0f64), root, tail, if crate::value::is_undefined(hash) {
        crate::value::js_null()
    } else { hash }]; crate::construct_cache::stamped_cell(job.heap, _a9, &_a10[..]) };
}



pub fn vector_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> VectorKeys {
    return VectorKeys { conj_method: crate::compiler_intrinsics::binding(h, t, b"vectorAppend" as &[u8]), hash_seq: crate::compiler_intrinsics::binding(h, t, b"hashSequential" as &[u8]), hash_seq_key: crate::source_vm::key_named(h, b"hashSequential" as &[u8]), indexed: crate::source_vm::key_named(h, b"indexed" as &[u8]), flat_set: crate::source_vm::key_named(h, b"set" as &[u8]), array_map: crate::source_vm::key_named(h, b"array-map" as &[u8]), hash_map: crate::source_vm::key_named(h, b"hash-map" as &[u8]), view_rest: crate::compiler_intrinsics::binding(h, t, b"viewRest" as &[u8]), sub: crate::source_vm::key_named(h, b"sub$LKEY" as &[u8]), shift: crate::source_vm::key_named(h, b"shift$LKEY" as &[u8]), root: crate::source_vm::key_named(h, b"root$LKEY" as &[u8]), vector_seq: crate::compiler_intrinsics::binding(h, t, b"vectorSeq" as &[u8]), view_next: crate::compiler_intrinsics::binding(h, t, b"viewNext" as &[u8]), hash_method: crate::compiler_intrinsics::binding(h, t, b"hashKey" as &[u8]), hash_test: crate::compiler_intrinsics::binding(h, t, b"hashTest" as &[u8]), hash_path: crate::compiler_intrinsics::binding(h, t, b"hashPath" as &[u8]), map_hash: crate::compiler_intrinsics::binding(h, t, b"mapHash" as &[u8]), named_hash: crate::compiler_intrinsics::binding(h, t, b"namedHash" as &[u8]), vector_hash: crate::compiler_intrinsics::binding(h, t, b"vectorHash" as &[u8]), set_hash: crate::compiler_intrinsics::binding(h, t, b"setHash" as &[u8]), impl_: crate::compiler_intrinsics::binding(h, t, b"implementsHook" as &[u8]), builtin_fn: crate::compiler_intrinsics::binding(h, t, b"builtin" as &[u8]), native_hash: crate::compiler_intrinsics::binding(h, t, b"hashableValue" as &[u8]), caller: crate::source_vm::key_named(h, b"callerTail$LKEY" as &[u8]), hash: crate::source_vm::key_named(h, b"hash" as &[u8]), stored: crate::source_vm::key_named(h, b"hash$LKEY" as &[u8]), implements_key: crate::source_vm::key_named(h, b"implements" as &[u8]), builtin: crate::source_vm::key_named(h, b"builtin" as &[u8]), number_ctor: crate::source_vm::key_named(h, b"Number" as &[u8]), floor: crate::source_vm::key_named(h, b"floor" as &[u8]), finite: crate::source_vm::key_named(h, b"isFinite" as &[u8]), safe_integer: crate::source_vm::key_named(h, b"isSafeInteger" as &[u8]), includes: crate::source_vm::key_named(h, b"includes" as &[u8]), hash_name: crate::source_vm::key_named(h, b"IHash" as &[u8]), mask_name: crate::source_vm::key_named(h, b"cljs$lang$protocol_mask$partition0$$LKEY" as &[u8]), marker_name: crate::source_vm::key_named(h, b"cljs$core$IHash$$LKEY" as &[u8]), arity_two: crate::source_vm::key_named(h, b"cljs$core$IFn$_invoke$arity$2" as &[u8]), minimum: crate::source_vm::key_named(h, b"min" as &[u8]), editor: crate::source_vm::key_named(h, b"edit$LKEY" as &[u8]), };
}
