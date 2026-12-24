// Emitted from crates/big-boy-pants-js/src/compiler_dispatch.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct DispatchKeys {
    pub get_key: crate::value::Value,
    pub get_val: crate::value::Value,
    pub maps: crate::value::Value,
    pub sets: crate::value::Value,
    pub maps_has: crate::value::Value,
    pub sets_get: crate::value::Value,
    pub array_lookup: crate::value::Value,
    pub hash_lookup: crate::value::Value,
    pub array_key: crate::value::Value,
    pub hash_key: crate::value::Value,
    pub arities: i64,
    pub resolved: i64,
    pub nth: crate::value::Value,
    pub count: crate::value::Value,
    pub conj: crate::value::Value,
    pub from: crate::value::Value,
    pub native: crate::value::Value,
    pub external: crate::value::Value,
    pub external_key: crate::value::Value,
    pub cell: crate::value::Value,
    pub dispatcher: crate::value::Value,
    pub size: crate::value::Value,
    pub default_name: crate::value::Value,
    pub null_name: crate::value::Value,
    pub bool_name: crate::value::Value,
    pub array_name: crate::value::Value,
}
unsafe impl bbp_rt::Pod for DispatchKeys {}
impl Default for DispatchKeys {
    fn default() -> Self {
        Self {
            get_key: crate::value::js_hole(),
            get_val: crate::value::js_hole(),
            maps: crate::value::js_hole(),
            sets: crate::value::js_hole(),
            maps_has: crate::value::js_hole(),
            sets_get: crate::value::js_hole(),
            array_lookup: crate::value::js_hole(),
            hash_lookup: crate::value::js_hole(),
            array_key: crate::value::js_hole(),
            hash_key: crate::value::js_hole(),
            arities: (((-(1i64))) as i64),
            resolved: (((-(1i64))) as i64),
            nth: crate::value::js_hole(),
            count: crate::value::js_hole(),
            conj: crate::value::js_hole(),
            from: crate::value::js_hole(),
            native: crate::value::js_hole(),
            external: crate::value::js_hole(),
            external_key: crate::value::js_hole(),
            cell: crate::value::js_hole(),
            dispatcher: crate::value::js_hole(),
            size: crate::value::js_hole(),
            default_name: crate::value::js_hole(),
            null_name: crate::value::js_hole(),
            bool_name: crate::value::js_hole(),
            array_name: crate::value::js_hole(),
        }
    }
}

pub fn no_external_method(job: &mut crate::source_vm::Job<'_>, mut key: crate::value::Value, mut receiver: crate::value::Value) -> bool {
    
    
    
    let mut methods: crate::value::Value = job.heap.intrinsic_keys.dispatch.native;
    if ((((!(crate::collections::is_collection(&*(job.heap), methods, 0i64)) || (crate::collections::collection_size({ let _a0 = ((crate::value::id(methods)) as i64); crate::source_vm::node(&*(job.heap), _a0) }) != 0i64)) || ({ let _a1 = ((crate::value::id(methods)) as i64); crate::realm::prototype(&*(job.heap), _a1) } != crate::value::object(crate::realm::map_prototype_row()))) || { let _a2 = ((crate::value::id(methods)) as i64); let _a3 = job.heap.intrinsic_keys.dispatch.size; crate::source_vm::find_own(job.heap, _a2, _a3) }.found) || ({ let _a4 = job.heap.intrinsic_keys.sequences.hooks; let _a5: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.hooks_ext); crate::compiler_fields::field_value(job.heap, _a4, &_a5) } != job.heap.intrinsic_keys.dispatch.external)) {
        return false;
    }
    let mut size: crate::source_vm::Own = { let _a6 = crate::realm::map_prototype_row(); let _a7 = job.heap.intrinsic_keys.dispatch.size; crate::source_vm::find_own(job.heap, _a6, _a7) };
    if ((!(size.found) || !(crate::value::is_accessor(size.value))) || !({ let _a8 = { let _a9 = size.value; crate::source_vm::pair(&*(job.heap), _a9) }.get; let _a10 = crate::realm::Builtin::MapPrototypeSize; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a8, _a10) })) {
        return false;
    }
    let mut cell: crate::value::Value = { let _a11 = job.heap.intrinsic_keys.dispatch.cell; crate::compiler_intrinsics::data_slot(job.heap, key, _a11) };
    if !(crate::value::is_object(cell)) {
        return false;
    }
    let mut fn_value: crate::value::Value = { let _a12 = job.heap.intrinsic_keys.dispatch.dispatcher; crate::compiler_intrinsics::data_slot(job.heap, cell, _a12) };
    if crate::value::is_hole(fn_value) {
        return false;
    }
    let mut nil: bool = (crate::value::is_null(receiver) || crate::value::is_undefined(receiver));
    if (!(nil) && ({ let _a13 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a13) }.found || !({ let _a14 = { let _a15 = { let _a16 = job.heap.global; let _a17: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(job.heap, _a16, &_a17) }; let _a18: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.array_is_array); crate::compiler_fields::field_value(job.heap, _a15, &_a18) }; let _a19 = crate::realm::Builtin::ArrayIsArray; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a14, _a19) }))) {
        return false;
    }
    if (crate::value::is_undefined(fn_value) || crate::value::is_null(fn_value)) {
        return true;
    }
    let mut name: crate::value::Value = job.heap.intrinsic_keys.dispatch.null_name;
    if !(nil) {
        if crate::value::is_string(receiver) {
            name = job.heap.intrinsic_keys.descriptors.string_tag;
        } else if crate::value::is_number(receiver) {
            name = job.heap.intrinsic_keys.descriptors.number_tag;
        } else if crate::value::is_bool(receiver) {
            name = job.heap.intrinsic_keys.dispatch.bool_name;
        } else if (crate::value::is_object(receiver) && ({ let _a20 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a20) }.kind == 0i8)) {
            name = job.heap.intrinsic_keys.registry.object_type;
        } else if (crate::value::is_object(receiver) && ({ let _a21 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a21) }.kind == 1i8)) {
            name = job.heap.intrinsic_keys.dispatch.array_name;
        } else {
            return false;
        }
    }
    let mut method: crate::value::Value = crate::compiler_intrinsics::data_slot(job.heap, fn_value, name);
    if crate::value::is_hole(method) {
        return false;
    }
    let mut choice: crate::value::Value = if (crate::value::is_null(method) || crate::value::is_undefined(method)) {
        { let _a22 = job.heap.intrinsic_keys.dispatch.default_name; crate::compiler_intrinsics::data_slot(job.heap, fn_value, _a22) }
    } else { method };
    return (!(crate::value::is_hole(choice)) && !(crate::source_vm::truthy(&*(job.heap), choice)));
}

pub fn watch_no_external(h: &mut crate::source_vm::Heap, mut key: crate::value::Value) -> bool {
    
    
    let mut cell: crate::value::Value = { let _a0 = h.intrinsic_keys.dispatch.cell; crate::compiler_intrinsics::data_slot(h, key, _a0) };
    if ((!(crate::value::is_object(cell)) || !(crate::value::is_object(h.intrinsic_keys.dispatch.native))) || !(crate::value::is_object(h.global))) {
        return false;
    }
    let mut fn_value: crate::value::Value = { let _a1 = h.intrinsic_keys.dispatch.dispatcher; crate::compiler_intrinsics::data_slot(h, cell, _a1) };
    if ({ let _a2 = h.global; let _a3: crate::compiler_fields::FieldPosition = *(&h.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(h, _a2, &_a3) } != crate::value::object(crate::realm::array_constructor_row())) {
        return false;
    }
    if (((((!({ let _a4 = ((crate::value::id(h.intrinsic_keys.dispatch.native)) as i64); crate::source_vm::watch_collection(h, 1u8, _a4) }) || !({ let _a5 = crate::realm::map_prototype_row(); crate::source_vm::watch_proto(h, _a5) })) || !({ let _a6 = ((crate::value::id(h.intrinsic_keys.sequences.hooks)) as i64); crate::source_vm::watch_proto(h, _a6) })) || !({ let _a7 = ((crate::value::id(cell)) as i64); crate::source_vm::watch_proto(h, _a7) })) || !({ let _a8 = ((crate::value::id(h.global)) as i64); crate::source_vm::watch_proto(h, _a8) })) || !({ let _a9 = crate::realm::array_constructor_row(); crate::source_vm::watch_proto(h, _a9) })) {
        return false;
    }
    return (!(crate::value::is_object(fn_value)) || { let _a10 = ((crate::value::id(fn_value)) as i64); crate::source_vm::watch_proto(h, _a10) });
}

pub fn callable_lookup(job: &mut crate::source_vm::Job<'_>, mut op: crate::compiler_intrinsics::Intrinsic, mut receiver: crate::value::Value, first: i64, base: i64) -> bool {
    let mut args: &mut [crate::value::Value] = &mut (job.operands)[(first) as usize..];
    let mut plain: bool = (op == crate::compiler_intrinsics::Intrinsic::Lookup);
    if ((((args).len() as i64) < 2i64) || ((op == crate::compiler_intrinsics::Intrinsic::MapCall) && (((args).len() as i64) > 3i64))) {
        return false;
    }
    let mut value: crate::value::Value = if plain {
        bbp_rt::idx_nobc(&(args)[..], (0i64) as usize)
    } else { receiver };
    
    
    
    if (!(crate::value::is_object(value)) || ({ let _a0 = ((crate::value::id(value)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) {
        return false;
    }
    let mut kind: i64 = crate::compiler_intrinsics::class_index({ let _a1 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, value, _a1) });
    let mut key: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize);
    if (op == crate::compiler_intrinsics::Intrinsic::VectorCall) {
        if (kind != 1i64) {
            return false;
        }
        let mut item: crate::value::Value = crate::compiler_values::indexed_vector(job.heap, value, key);
        if (crate::value::is_hole(item) || (job.heap.fault != crate::source_vm::Fault::None)) {
            return false;
        }
        (job.operands).truncate_checked((base) as usize);
        (job.operands).push(item);
        return true;
    }
    let mut array: bool = (kind == 28i64);
    if (!(array) && (kind != 29i64)) {
        return false;
    }
    let mut storage: crate::value::Value = { let _a2 = if array {
        job.heap.intrinsic_keys.array
    } else { job.heap.intrinsic_keys.count }; crate::compiler_intrinsics::data_slot(job.heap, value, _a2) };
    if (crate::value::is_hole(storage) || crate::value::is_undefined(storage)) {
        return false;
    }
    if (!(plain) && (!(crate::value::is_object(job.heap.intrinsic_keys.dispatch.maps_has)) || ({ let _a3 = job.heap.intrinsic_keys.dispatch.maps; let _a4 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, _a3, _a4) } != job.heap.intrinsic_keys.dispatch.maps_has))) {
        return false;
    }
    if (!(crate::value::is_object(job.heap.intrinsic_keys.dispatch.sets_get)) || ({ let _a5 = job.heap.intrinsic_keys.dispatch.sets; let _a6 = job.heap.intrinsic_keys.get; crate::compiler_intrinsics::data_slot(job.heap, _a5, _a6) } != job.heap.intrinsic_keys.dispatch.sets_get)) {
        return false;
    }
    let mut hook: crate::value::Value = job.heap.intrinsic_keys.atoms.hooks;
    let mut method: crate::value::Value = if array {
        job.heap.intrinsic_keys.dispatch.array_lookup
    } else { job.heap.intrinsic_keys.dispatch.hash_lookup };
    if (((!(crate::value::is_object(method)) || ({ let _a7 = ((crate::value::id(method)) as i64); crate::source_vm::node(&*(job.heap), _a7) }.kind != 2i8)) || ({ let _a8 = if array {
        job.heap.intrinsic_keys.dispatch.array_key
    } else { job.heap.intrinsic_keys.dispatch.hash_key }; crate::compiler_intrinsics::data_slot(job.heap, hook, _a8) } != method)) || (job.heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    let mut missing: crate::value::Value = if (!(plain) && (((args).len() as i64) == 2i64)) {
        crate::value::js_null()
    } else { crate::realm::arg(&*(args), 2i64) };
    if { let _a9: [crate::value::Value; 3] = [value, key, missing]; let _a10 = crate::value::js_undefined(); crate::source_vm::enter_closure(job, method, hook, &_a9[..], false, base, _a10) } {
        (job.operands).truncate_checked((base) as usize);
    }
    return true;
}

pub fn plain_spread(h: &mut crate::source_vm::Heap, array: bool) -> bool {
    if ((((h.proto_sites).len() as i64) == 8192i64) && (h.fault == crate::source_vm::Fault::None)) {
        if (if array {
            h.resolution.spread_epoch_both
        } else { h.resolution.spread_epoch_iter } == h.resolution.proto_epoch) {
            return true;
        }
    }
    if array {
        let mut iter: crate::source_vm::Own = { let _a0 = crate::realm::array_prototype_row(); let _a1 = crate::value::symbol_value(0i64); crate::source_vm::find_own(h, _a0, _a1) };
        if (!(iter.found) || !({ let _a2 = iter.value; let _a3 = crate::realm::Builtin::ArrayPrototypeValues; crate::compiler_intrinsics::builtin_slot(&*(h), _a2, _a3) })) {
            return false;
        }
    }
    let mut next: crate::source_vm::Own = { let _a4 = crate::realm::array_iterator_prototype_row(); let _a5 = h.intrinsic_keys.descriptors.next; crate::source_vm::find_own(h, _a4, _a5) };
    if (!(next.found) || !({ let _a6 = next.value; let _a7 = crate::realm::Builtin::ArrayIteratorPrototypeNext; crate::compiler_intrinsics::builtin_slot(&*(h), _a6, _a7) })) {
        return false;
    }
    if { let _a8 = crate::realm::array_iterator_prototype_row(); crate::source_vm::watch_proto(h, _a8) } {
        if array {
            if { let _a9 = crate::realm::array_prototype_row(); crate::source_vm::watch_proto(h, _a9) } {
                h.resolution.spread_epoch_both = h.resolution.proto_epoch;
            }
        } else {
            h.resolution.spread_epoch_iter = h.resolution.proto_epoch;
        }
    }
    return true;
}

pub fn append_one(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value, mut item: crate::value::Value) -> crate::value::Value {
    
    
    
    
    if (((((((((((!(crate::value::is_object(v)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) || ({ let _a1 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, v, _a1) } != crate::value::number(1.0f64))) || ({ let _a2 = job.heap.intrinsic_keys.slot_first; let _a3: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a2, &_a3) } != crate::value::boolean(false))) || ({ let _a4 = crate::compiler_intrinsics::Intrinsic::SlotWrites; crate::compiler_intrinsics::runtime_value(job.heap, _a4, v) } != crate::value::boolean(true))) || ({ let _a5 = job.heap.intrinsic_keys.sequences.hooks; let _a6: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.builtin); crate::compiler_fields::field_value(job.heap, _a5, &_a6) } != job.heap.intrinsic_keys.vectors.builtin_fn)) || !(plain_spread(job.heap, false))) || { let _a7 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a7) }.found) || ({ let _a8 = job.heap.global; let _a9: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(job.heap, _a8, &_a9) } != crate::value::object(crate::realm::array_constructor_row()))) || !({ let _a10 = { let _a11 = crate::value::object(crate::realm::array_constructor_row()); let _a12: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.array_from); crate::compiler_fields::field_value(job.heap, _a11, &_a12) }; let _a13 = crate::realm::Builtin::ArrayFrom; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a10, _a13) })) || !(crate::value::is_object(job.heap.intrinsic_keys.vectors.conj_method))) || ({ let _a14 = crate::compiler_intrinsics::Intrinsic::Builtin; let _a15 = job.heap.intrinsic_keys.dispatch.conj; crate::compiler_intrinsics::known_ordinary_method(job, _a14, v, _a15, 2i64) } != job.heap.intrinsic_keys.vectors.conj_method)) {
        return crate::value::js_hole();
    }
    let mut meta: crate::value::Value = { let _a16 = crate::compiler_intrinsics::Intrinsic::PreservedMeta; crate::compiler_values::collection_meta(job, _a16, v) };
    if (crate::value::is_hole(meta) || (job.heap.fault != crate::source_vm::Fault::None)) {
        return crate::value::js_hole();
    }
    return { let _a17: [crate::value::Value; 3] = [v, item, meta]; crate::compiler_vector::append_vector(job, &_a17[..]) };
}

pub fn forward_dispatch(job: &mut crate::source_vm::Job<'_>, mut op: crate::compiler_intrinsics::Intrinsic, mut callee: crate::value::Value, first: i64, base: i64) -> bool {
    
    
    
    let mut argc: i64 = (((job.operands).len() as i64)).wrapping_sub(first);
    if (argc == 0i64) {
        return false;
    }
    let mut receiver: crate::value::Value = job.operands[(first) as usize];
    if !(crate::value::is_object(receiver)) {
        return false;
    }
    let mut key: crate::value::Value = crate::value::js_hole();
    let mut direct: bool = ((op == crate::compiler_intrinsics::Intrinsic::NthPath) || (op == crate::compiler_intrinsics::Intrinsic::CountPath));
    if direct {
        if ({ let _a0 = job.heap.intrinsic_keys.sequences.hooks; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.program); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != job.heap.intrinsic_keys.sequences.extended) {
            return false;
        }
        if (op == crate::compiler_intrinsics::Intrinsic::NthPath) {
            if ((((argc != 2i64) && (argc != 3i64)) || !(crate::value::is_number(job.operands[((first).wrapping_add(1i64)) as usize]))) || !(plain_spread(job.heap, false))) {
                return false;
            }
            key = job.heap.intrinsic_keys.dispatch.nth;
        } else {
            if (argc != 1i64) {
                return false;
            }
            key = job.heap.intrinsic_keys.dispatch.count;
        }
    } else {
        if ({ let _a2 = job.heap.intrinsic_keys.sequences.hooks; let _a3: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.builtin); crate::compiler_fields::field_value(job.heap, _a2, &_a3) } != job.heap.intrinsic_keys.vectors.builtin_fn) {
            return false;
        }
        if (op == crate::compiler_intrinsics::Intrinsic::ConjPath) {
            if (((((argc != 2i64) || !(plain_spread(job.heap, false))) || { let _a4 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a4) }.found) || ({ let _a5 = job.heap.global; let _a6: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(job.heap, _a5, &_a6) } != crate::value::object(crate::realm::array_constructor_row()))) || !({ let _a7 = { let _a8 = crate::value::object(crate::realm::array_constructor_row()); let _a9: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.array_from); crate::compiler_fields::field_value(job.heap, _a8, &_a9) }; let _a10 = crate::realm::Builtin::ArrayFrom; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a7, _a10) })) {
                return false;
            }
            key = job.heap.intrinsic_keys.dispatch.conj;
        } else {
            key = dispatch_key(job, callee, argc);
        }
    }
    if !(crate::value::is_object(key)) {
        return false;
    }
    let mut ordinary: bool = false;
    let mut method: crate::value::Value = { let _a11 = if direct {
        crate::compiler_intrinsics::Intrinsic::Extended
    } else { crate::compiler_intrinsics::Intrinsic::Builtin }; crate::compiler_intrinsics::known_method_plan(job, _a11, receiver, key, argc, &mut ordinary) };
    if ((((crate::value::is_undefined(method) && (op == crate::compiler_intrinsics::Intrinsic::CoreMethod)) && (argc == 1i64)) && ((callee == job.heap.intrinsic_keys.dispatch.get_key) || (callee == job.heap.intrinsic_keys.dispatch.get_val))) && ({ let _a12 = crate::compiler_intrinsics::Intrinsic::IsEntry; crate::compiler_intrinsics::runtime_value(job.heap, _a12, receiver) } == crate::value::boolean(true))) {
        let mut index: i64 = if (callee == job.heap.intrinsic_keys.dispatch.get_key) {
            0i64
        } else { 1i64 };
        let mut item: crate::value::Value = { let _a13: [crate::value::Value; 2] = [receiver, crate::value::number(((index) as f64))]; crate::compiler_reduce::indexed_item(job, &_a13[..]) };
        if (!(crate::value::is_hole(item)) && (job.heap.fault == crate::source_vm::Fault::None)) {
            (job.operands).truncate_checked((base) as usize);
            (job.operands).push(item);
            return true;
        }
    }
    if ((((!(crate::value::is_object(method)) || (((crate::value::id(method)) as i64) >= ((job.heap.intrinsics).len() as i64))) || ({ let _a14 = ((crate::value::id(method)) as i64); crate::source_vm::node(&*(job.heap), _a14) }.kind != 2i8)) || !((ordinary || crate::compiler_fields::ordinary_call(job.heap, method)))) || (job.heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    if { let _a15 = crate::value::js_undefined(); crate::source_vm::enter_closure_operands(job, method, receiver, first, false, base, _a15) } {
        (job.operands).truncate_checked((base) as usize);
    }
    return true;
}

pub fn dispatch_key(owner: &mut crate::source_vm::Job<'_>, mut wrapper: crate::value::Value, argc: i64) -> crate::value::Value {
    
    
    
    
    let mut arities: crate::value::Value = { let _a0 = owner.heap.intrinsic_keys.dispatch.arities; crate::compiler_intrinsics::bound_value(&*(owner.heap), wrapper, _a0) };
    if (!(crate::source_vm::dense_access(owner, arities)) || !(plain_spread(owner.heap, true))) {
        return crate::value::js_hole();
    }
    let mut length: u32 = { let _a1 = ((crate::value::id(arities)) as i64); crate::source_vm::node(&*(owner.heap), _a1) }.length;
    if (length == 1u32) {
        let mut p: crate::value::Value = crate::value::object(crate::realm::array_prototype_row());
        if ((((crate::compiler_intrinsics::dense_slot(&*(owner.heap), arities, 0i64) != crate::value::number(((argc) as f64))) || !({ let _a2 = { let _a3: crate::compiler_fields::FieldPosition = *(&owner.heap.intrinsic_keys.fields.proto_slice); crate::compiler_fields::field_value(owner.heap, p, &_a3) }; let _a4 = crate::realm::Builtin::ArrayPrototypeSlice; crate::compiler_intrinsics::builtin_slot(&*(owner.heap), _a2, _a4) })) || ({ let _a5: crate::compiler_fields::FieldPosition = *(&owner.heap.intrinsic_keys.fields.proto_ctor); crate::compiler_fields::field_value(owner.heap, p, &_a5) } != crate::value::object(crate::realm::array_constructor_row()))) || !(crate::array_callbacks::intrinsic_species(owner.heap))) {
            return crate::value::js_hole();
        }
    } else {
        if (((length < 2u32) || (length > 8u32)) || !({ let _a6 = { let _a7 = owner.heap.intrinsic_keys.vectors.includes; crate::compiler_intrinsics::data_slot(owner.heap, arities, _a7) }; let _a8 = crate::realm::Builtin::ArrayPrototypeIncludes; crate::compiler_intrinsics::builtin_slot(&*(owner.heap), _a6, _a8) })) {
            return crate::value::js_hole();
        }
        let mut found: bool = false;
        for i in 0u32..(length) {
            if (crate::compiler_intrinsics::dense_slot(&*(owner.heap), arities, ((i) as i64)) == crate::value::number(((argc) as f64))) {
                found = true;
                break;
            }
        }
        if !(found) {
            return crate::value::js_hole();
        }
    }
    return { let _a9 = owner.heap.intrinsic_keys.dispatch.resolved; crate::compiler_intrinsics::bound_value(&*(owner.heap), wrapper, _a9) };
}



pub fn install_dispatch(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> DispatchKeys {
    let mut result: DispatchKeys = DispatchKeys { get_key: crate::compiler_intrinsics::binding(h, t, b"keyProtocol" as &[u8]), get_val: crate::compiler_intrinsics::binding(h, t, b"valProtocol" as &[u8]), maps: crate::compiler_intrinsics::binding(h, t, b"maps" as &[u8]), sets: crate::compiler_intrinsics::binding(h, t, b"sets" as &[u8]), maps_has: crate::compiler_intrinsics::binding(h, t, b"mapsHas" as &[u8]), sets_get: crate::compiler_intrinsics::binding(h, t, b"setsGet" as &[u8]), array_lookup: crate::compiler_intrinsics::binding(h, t, b"arrayMapLookup" as &[u8]), hash_lookup: crate::compiler_intrinsics::binding(h, t, b"hashMapLookup" as &[u8]), array_key: crate::source_vm::key_named(h, b"arrayMapLookup" as &[u8]), hash_key: crate::source_vm::key_named(h, b"hashMapLookup" as &[u8]), arities: -1i64, resolved: -1i64, nth: crate::compiler_intrinsics::binding(h, t, b"nthKey" as &[u8]), count: crate::compiler_intrinsics::binding(h, t, b"countKey" as &[u8]), conj: crate::compiler_intrinsics::binding(h, t, b"conjKey" as &[u8]), from: crate::source_vm::key_named(h, b"from" as &[u8]), native: crate::compiler_intrinsics::binding(h, t, b"nativeMethods" as &[u8]), external: crate::compiler_intrinsics::binding(h, t, b"externalMethod" as &[u8]), external_key: crate::source_vm::key_named(h, b"externalMethod" as &[u8]), cell: crate::source_vm::key_named(h, b"cell" as &[u8]), dispatcher: crate::source_vm::key_named(h, b"dispatcher" as &[u8]), size: crate::source_vm::key_named(h, b"size" as &[u8]), default_name: crate::source_vm::key_named(h, b"_" as &[u8]), null_name: crate::source_vm::key_named(h, b"null" as &[u8]), bool_name: crate::source_vm::key_named(h, b"boolean" as &[u8]), array_name: crate::source_vm::key_named(h, b"array" as &[u8]), };
    { let _a0 = crate::compiler_intrinsics::Intrinsic::NthPath; crate::compiler_intrinsics::bind_intrinsic(h, t, b"nthPath" as &[u8], _a0) };
    { let _a1 = crate::compiler_intrinsics::Intrinsic::CountPath; crate::compiler_intrinsics::bind_intrinsic(h, t, b"countPath" as &[u8], _a1) };
    { let _a2 = crate::compiler_intrinsics::Intrinsic::ConjPath; crate::compiler_intrinsics::bind_intrinsic(h, t, b"conjPath" as &[u8], _a2) };
    let mut witness: crate::value::Value = crate::compiler_intrinsics::binding(h, t, b"write" as &[u8]);
    if (!(crate::value::is_object(witness)) || ({ let _a3 = ((crate::value::id(witness)) as i64); crate::source_vm::node(&*(h), _a3) }.kind != 2i8)) {
        return result;
    }
    let mut fn_id: u32 = { let _a4 = ((crate::value::id(witness)) as i64); crate::source_vm::node(&*(h), _a4) }.function;
    for i in 0u32..({ let _a5 = ((crate::value::id(witness)) as i64); crate::source_vm::node(&*(h), _a5) }.count) {
        let mut value: crate::value::Value = crate::compiler_intrinsics::bound_value(&*(h), witness, ((i) as i64));
        if !(crate::value::is_object(value)) {
            continue;
        }
        if ((crate::compiler_intrinsics::dense_slot(&*(h), value, 0i64) == crate::value::number(2.0f64)) && ({ let _a6 = ((crate::value::id(value)) as i64); crate::source_vm::node(&*(h), _a6) }.length == 1u32)) {
            if (result.arities >= 0i64) {
                return result;
            }
            result.arities = ((i) as i64);
        }
        if (({ let _a7 = ((crate::value::id(value)) as i64); crate::source_vm::node(&*(h), _a7) }.kind == 0i8) && { let _a8 = { let _a9 = h.intrinsic_keys.key; crate::compiler_intrinsics::data_slot(h, value, _a9) }; crate::source_vm::key_is(h, _a8, b"IWriter/-write" as &[u8]) }) {
            if (result.resolved >= 0i64) {
                return result;
            }
            result.resolved = ((i) as i64);
        }
    }
    if ((result.resolved < 0i64) || (result.arities < 0i64)) {
        return result;
    }
    for (_i10, &n) in (h.nodes)[..].iter().enumerate() {
        let i: i64 = _i10 as i64;
        if ((n.kind == 2i8) && (n.function == fn_id)) {
            { let _ix11 = (i) as usize; let _rhs12 = crate::compiler_intrinsics::Intrinsic::CoreMethod; h.intrinsics[_ix11] = _rhs12; }
        }
    }
    return result;
}
