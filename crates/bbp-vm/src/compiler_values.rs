// Emitted from crates/big-boy-pants-js/src/compiler_values.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ValuePathKeys {
    pub meta_slot: crate::value::Value,
    pub extension: crate::value::Value,
    pub meta_key: crate::value::Value,
    pub watches: crate::value::Value,
    pub method_name: crate::value::Value,
}
unsafe impl bbp_rt::Pod for ValuePathKeys {}
impl Default for ValuePathKeys {
    fn default() -> Self {
        Self {
            meta_slot: crate::value::js_hole(),
            extension: crate::value::js_hole(),
            meta_key: crate::value::js_hole(),
            watches: crate::value::js_hole(),
            method_name: crate::value::js_hole(),
        }
    }
}

pub fn indexed_vector(h: &mut crate::source_vm::Heap, mut v: crate::value::Value, mut index: crate::value::Value) -> crate::value::Value {
    if (!(crate::value::is_number(index)) || !((crate::value::num(index) >= 0.0f64))) {
        return crate::value::js_hole();
    }
    
    let mut n: i64 = crate::source_vm::number_index({ let _a0 = h.intrinsic_keys.count; crate::compiler_intrinsics::data_slot(h, v, _a0) });
    if (((n <= 0i64) || (n > 2147483647i64)) || (crate::value::num(index) >= ((n) as f64))) {
        return crate::value::js_hole();
    }
    let mut i: i64 = ((crate::gs_std_math::trunc__f64(crate::value::num(index))) as i64);
    let mut a: crate::value::Value = { let _a1 = h.intrinsic_keys.descriptors.tail; crate::compiler_intrinsics::data_slot(h, v, _a1) };
    if !(crate::value::is_object(a)) {
        return crate::value::js_hole();
    }
    if ((n > 32i64) && (i < ((n).wrapping_sub(1i64) & -32i64))) {
        a = { let _a2 = h.intrinsic_keys.vectors.root; crate::compiler_intrinsics::data_slot(h, v, _a2) };
        let mut shift: i64 = crate::source_vm::number_index({ let _a3 = h.intrinsic_keys.vectors.shift; crate::compiler_intrinsics::data_slot(h, v, _a3) });
        if ((shift < 0i64) || (shift > 30i64)) {
            return crate::value::js_hole();
        }
        while (shift > 0i64) {
            a = { let _a4 = ((i).wrapping_shr((shift) as u32) & 31i64); crate::compiler_intrinsics::dense_slot(&*(h), a, _a4) };
            if !(crate::value::is_object(a)) {
                return crate::value::js_hole();
            }
            shift = (shift).wrapping_sub(5i64);
        }
    }
    return { let _a5 = (i & 31i64); crate::compiler_intrinsics::dense_slot(&*(h), a, _a5) };
}

pub fn collection_meta(job: &mut crate::source_vm::Job<'_>, mut op: crate::compiler_intrinsics::Intrinsic, mut v: crate::value::Value) -> crate::value::Value {
    
    
    
    if (!(crate::value::is_object(v)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) {
        return crate::value::js_hole();
    }
    if (op != crate::compiler_intrinsics::Intrinsic::MetaSlot) {
        if ((op != crate::compiler_intrinsics::Intrinsic::MetaOf) && ({ let _a1 = job.heap.intrinsic_keys.slot_first; let _a2: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a1, &_a2) } != crate::value::boolean(false))) {
            return crate::value::js_hole();
        }
        if (((!(crate::value::is_object(job.heap.intrinsic_keys.paths.meta_slot)) || ({ let _a3 = job.heap.intrinsic_keys.sequences.hooks; let _a4: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.program); crate::compiler_fields::field_value(job.heap, _a3, &_a4) } != job.heap.intrinsic_keys.sequences.extended)) || ({ let _a5 = crate::compiler_intrinsics::Intrinsic::Extended; let _a6: [crate::value::Value; 3] = [v, job.heap.intrinsic_keys.paths.meta_key, crate::value::number(1.0f64)]; crate::compiler_intrinsics::known_method(job, _a5, &_a6[..]) } != job.heap.intrinsic_keys.paths.meta_slot)) || !({ let _a7 = job.heap.intrinsic_keys.paths.meta_slot; crate::compiler_fields::ordinary_call(job.heap, _a7) })) {
            return crate::value::js_hole();
        }
    }
    let mut extensions: crate::value::Value = { let _a8 = job.heap.intrinsic_keys.paths.extension; let _a9 = job.heap.intrinsic_keys.on; crate::compiler_intrinsics::data_slot(job.heap, _a8, _a9) };
    if !(crate::value::is_bool(extensions)) {
        return crate::value::js_hole();
    }
    if (crate::value::flag(extensions) && (({ let _a10 = job.heap.intrinsic_keys.descriptors.object_ctor; crate::source_vm::lexical_entry(job, _a10) }.found || !({ let _a11 = { let _a12 = job.heap.global; let _a13: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_object); crate::compiler_fields::field_value(job.heap, _a12, &_a13) }; let _a14 = crate::realm::Builtin::Object; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a11, _a14) })) || !(crate::value::is_undefined({ let _a15 = crate::value::object(crate::realm::object_prototype_row()); let _a16 = job.heap.intrinsic_keys.paths.method_name; crate::compiler_intrinsics::data_slot(job.heap, _a15, _a16) })))) {
        return crate::value::js_hole();
    }
    let mut m: crate::value::Value = { let _a17 = job.heap.intrinsic_keys.meta; crate::compiler_intrinsics::data_slot(job.heap, v, _a17) };
    if ((crate::value::is_undefined(m) && crate::value::flag(extensions)) && !({ let _a18 = job.heap.intrinsic_keys.meta; crate::compiler_intrinsics::absent_or_null(job.heap, v, _a18) })) {
        return crate::value::js_hole();
    }
    return if crate::value::is_undefined(m) {
        crate::value::js_null()
    } else { m };
}

pub fn simple_reset(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    if ((((args).len() as i64) != 3i64) || (bbp_rt::idx_nobc(&(args)[..], (2i64) as usize) != crate::value::boolean(false))) {
        return crate::value::js_hole();
    }
    
    
    let mut v: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    if ((!(crate::value::is_object(v)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) || !({ let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::writable(&*(job), _a1) })) {
        return crate::value::js_hole();
    }
    let mut state: crate::source_vm::Own = { let _a2 = ((crate::value::id(v)) as i64); let _a3 = job.heap.intrinsic_keys.cells.atom_state; crate::source_vm::find_own(job.heap, _a2, _a3) };
    if (((((!(state.found) || crate::value::is_accessor(state.value)) || ((state.attrs & crate::source_vm::attr_writable()) == 0u8)) || !(crate::value::is_null({ let _a4 = job.heap.intrinsic_keys.atoms.validator; crate::compiler_intrinsics::data_slot(job.heap, v, _a4) }))) || !(crate::value::is_null({ let _a5 = job.heap.intrinsic_keys.paths.watches; crate::compiler_intrinsics::data_slot(job.heap, v, _a5) }))) || (job.heap.fault != crate::source_vm::Fault::None)) {
        return crate::value::js_hole();
    }
    { let _a6 = ((crate::value::id(v)) as i64); let _a7 = state.index; let _a8 = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize); crate::source_vm::write_own(job.heap, _a6, _a7, _a8) };
    return bbp_rt::idx_nobc(&(args)[..], (1i64) as usize);
}

pub fn forced_value(h: &mut crate::source_vm::Heap, mut op: crate::compiler_intrinsics::Intrinsic, mut v: crate::value::Value) -> crate::value::Value {
    
    if !(crate::value::is_null({ let _a0 = h.intrinsic_keys.cells.lazy_fn; crate::compiler_intrinsics::data_slot(h, v, _a0) })) {
        return crate::value::js_hole();
    }
    let mut x: crate::value::Value = { let _a1 = h.intrinsic_keys.cells.sequence; crate::compiler_intrinsics::data_slot(h, v, _a1) };
    if (((op == crate::compiler_intrinsics::Intrinsic::LazyStep) || crate::value::is_null(x)) || crate::value::is_undefined(x)) {
        return x;
    }
    let mut kind: crate::value::Value = { let _a2 = h.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(h, x, _a2) };
    return if (crate::value::is_hole(kind) || (kind == crate::value::number(16.0f64))) {
        crate::value::js_hole()
    } else { x };
}



pub fn valuepath_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> ValuePathKeys {
    return ValuePathKeys { meta_slot: crate::compiler_intrinsics::binding(h, t, b"metaSlot" as &[u8]), extension: crate::compiler_intrinsics::binding(h, t, b"metaExtension" as &[u8]), meta_key: crate::compiler_intrinsics::binding(h, t, b"metaKey" as &[u8]), watches: crate::source_vm::key_named(h, b"watches" as &[u8]), method_name: crate::source_vm::key_named(h, b"cljs$core$IMeta$_meta$arity$1$LKEY" as &[u8]), };
}
