// Emitted from crates/big-boy-pants-js/src/compiler_hash.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct HashKeys {
    pub pred: crate::value::Value,
    pub slot: crate::value::Value,
    pub drop: crate::value::Value,
    pub map_test: crate::value::Value,
    pub set_test: crate::value::Value,
    pub vector_test: crate::value::Value,
    pub list_test: crate::value::Value,
    pub coll_test: crate::value::Value,
    pub entry_test: crate::value::Value,
    pub chunked_test: crate::value::Value,
    pub entry: crate::value::Value,
    pub named: crate::value::Value,
    pub multi_fns: crate::value::Value,
    pub multi_has: crate::value::Value,
    pub sentinel: crate::value::Value,
    pub math: crate::value::Value,
    pub imul: crate::value::Value,
    pub char_code_at: crate::value::Value,
    pub entry_kind: crate::value::Value,
    pub protocol_name: crate::value::Value,
    pub native: crate::value::Value,
    pub kinds: crate::value::Value,
    pub marker: crate::value::Value,
}
unsafe impl bbp_rt::Pod for HashKeys {}
impl Default for HashKeys {
    fn default() -> Self {
        Self {
            pred: crate::value::js_hole(),
            slot: crate::value::js_hole(),
            drop: crate::value::js_hole(),
            map_test: crate::value::js_hole(),
            set_test: crate::value::js_hole(),
            vector_test: crate::value::js_hole(),
            list_test: crate::value::js_hole(),
            coll_test: crate::value::js_hole(),
            entry_test: crate::value::js_hole(),
            chunked_test: crate::value::js_hole(),
            entry: crate::value::js_hole(),
            named: crate::value::js_hole(),
            multi_fns: crate::value::js_hole(),
            multi_has: crate::value::js_hole(),
            sentinel: crate::value::js_hole(),
            math: crate::value::js_hole(),
            imul: crate::value::js_hole(),
            char_code_at: crate::value::js_hole(),
            entry_kind: crate::value::js_hole(),
            protocol_name: crate::value::js_hole(),
            native: crate::value::js_hole(),
            kinds: crate::value::js_hole(),
            marker: crate::value::js_hole(),
        }
    }
}

pub fn protocol_test(job: &mut crate::source_vm::Job<'_>, mut op: crate::compiler_intrinsics::Intrinsic, args: &[crate::value::Value]) -> crate::value::Value {
    
    
    
    let mut proto_arg: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut receiver: crate::value::Value = crate::realm::arg(args, 1i64);
    let mut skip_mask: bool = (crate::realm::arg(args, 2i64) == crate::value::boolean(true));
    let mut cache_idx: i64 = -1i64;
    let mut rshape: u32 = 0u32;
    let mut rkind: i8 = 0i8;
    let mut ptag: u32 = crate::value::no_row();
    let mut mop: u8 = if (op == crate::compiler_intrinsics::Intrinsic::Implements) {
        4u8
    } else { 5u8 };
    let mut mask_flag: u8 = if skip_mask {
        1u8
    } else { 0u8 };
    if (((((((job.heap.method_sites).len() as i64) == 2048i64) && crate::compiler_intrinsics::compiler_watches_fit(&*(job.heap))) && (job.heap.fault == crate::source_vm::Fault::None)) && crate::value::is_object(receiver)) && crate::value::is_object(proto_arg)) {
        let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) });
        if !(crate::source_vm::initialized(&n)) {
            ptag = crate::source_vm::parent_tag(&*(job.heap), &n);
            if (ptag != crate::value::no_row()) {
                rshape = crate::source_vm::shape_id(&n);
                rkind = n.kind;
                cache_idx = crate::source_vm::method_index(mop, ((crate::value::id(proto_arg)) as i64), ((mask_flag) as i64), rshape, ptag);
                let site: &mut crate::source_vm::MethodSite = &mut job.heap.method_sites[(cache_idx) as usize];
                if (((((((site.epoch == job.heap.resolution.proto_epoch) && (site.op == mop)) && (site.key == crate::value::id(proto_arg))) && (site.arity == mask_flag)) && (site.shape == rshape)) && (site.kind == rkind)) && (site.parent == ptag)) {
                    return site.result;
                }
            }
        }
    }
    let mut info: crate::value::Value = { let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.info); crate::compiler_fields::field_value(job.heap, proto_arg, &_a1) };
    if !(crate::value::is_object(receiver)) {
        if ((((((((op == crate::compiler_intrinsics::Intrinsic::Implements) && crate::value::is_string(receiver)) && crate::value::is_object(job.heap.intrinsic_keys.hashing.named)) && ({ let _a2 = job.heap.intrinsic_keys.hashing.native; crate::compiler_intrinsics::data_slot(job.heap, info, _a2) } == job.heap.intrinsic_keys.hashing.named)) && crate::value::is_null({ let _a3 = job.heap.intrinsic_keys.hashing.kinds; crate::compiler_intrinsics::data_slot(job.heap, info, _a3) })) && crate::value::is_object(job.heap.intrinsic_keys.hashing.multi_has)) && ({ let _a4 = job.heap.intrinsic_keys.hashing.multi_fns; let _a5 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, _a4, _a5) } == job.heap.intrinsic_keys.hashing.multi_has)) && plain_protocol(job, info, receiver)) {
            return crate::value::boolean(false);
        }
        return crate::value::js_hole();
    }
    let mut name: crate::value::Value = { let _a6 = job.heap.intrinsic_keys.hashing.protocol_name; crate::compiler_intrinsics::data_slot(job.heap, info, _a6) };
    if ((!(crate::value::is_string(name)) || (crate::source_vm::str_len(&*(job.heap), name) == 0i64)) || crate::value::is_hole({ let _a7 = job.heap.intrinsic_keys.hashing.native; crate::compiler_intrinsics::data_slot(job.heap, info, _a7) })) {
        return crate::value::js_hole();
    }
    let mut mask: crate::value::Value = { let _a8 = job.heap.intrinsic_keys.mask; crate::compiler_intrinsics::data_slot(job.heap, info, _a8) };
    let mut kinds: crate::value::Value = { let _a9 = job.heap.intrinsic_keys.hashing.kinds; crate::compiler_intrinsics::data_slot(job.heap, info, _a9) };
    if crate::value::is_hole(kinds) {
        return crate::value::js_hole();
    }
    let mut bit: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), mask, 1i64);
    let mut field: crate::value::Value = { let _a10 = crate::compiler_intrinsics::dense_slot(&*(job.heap), mask, 0i64); crate::compiler_intrinsics::protocol_key(job.heap, _a10) };
    let mut bits: crate::value::Value = crate::compiler_intrinsics::data_slot(job.heap, receiver, field);
    let mut entry: bool = ((((op == crate::compiler_intrinsics::Intrinsic::Implements) && crate::value::is_object(job.heap.intrinsic_keys.hashing.entry)) && crate::value::is_null(kinds)) && ({ let _a11 = job.heap.intrinsic_keys.hashing.native; crate::compiler_intrinsics::data_slot(job.heap, info, _a11) } == job.heap.intrinsic_keys.hashing.entry));
    if ((!(entry) || !(crate::value::is_undefined(mask))) && (!(crate::value::is_number(bit)) || !(crate::value::is_number(bits)))) {
        return crate::value::js_hole();
    }
    let mut hit: bool = ((crate::value::is_number(bit) && !(skip_mask)) && ((crate::source_vm::to_uint32(crate::value::num(bits)) & crate::source_vm::to_uint32(crate::value::num(bit))) != 0i64));
    if (hit && (op == crate::compiler_intrinsics::Intrinsic::Implements)) {
        if (((((((cache_idx >= 0i64) && crate::value::is_object(info)) && crate::value::is_object(mask)) && !({ let _a12 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(job.heap, _a12, field) }.found)) && { let _a13 = ((crate::value::id(proto_arg)) as i64); crate::source_vm::watch_proto(job.heap, _a13) }) && { let _a14 = ((crate::value::id(info)) as i64); crate::source_vm::watch_proto(job.heap, _a14) }) && { let _a15 = ((crate::value::id(mask)) as i64); crate::source_vm::watch_proto(job.heap, _a15) }) {
            { let _ix16 = (cache_idx) as usize; let _rhs17 = crate::source_vm::MethodSite { result: crate::value::boolean(true), epoch: job.heap.resolution.proto_epoch, key: crate::value::id(proto_arg), shape: rshape, parent: ptag, arity: mask_flag, op: mop, kind: rkind, flags: 0u8, }; job.heap.method_sites[_ix16] = _rhs17; }
        }
        return crate::value::boolean(true);
    }
    let mut dset: u32 = crate::value::no_row();
    if !(crate::compiler_intrinsics::demand_absent__ref_Job_Value_2(job, name, receiver, &mut dset)) {
        return crate::value::js_hole();
    }
    if hit {
        if (((((((((((cache_idx >= 0i64) && (dset != crate::value::no_row())) && crate::value::is_object(info)) && crate::value::is_object(mask)) && !({ let _a18 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(job.heap, _a18, field) }.found)) && { let _a19 = ((crate::value::id(proto_arg)) as i64); crate::source_vm::watch_proto(job.heap, _a19) }) && { let _a20 = ((crate::value::id(info)) as i64); crate::source_vm::watch_proto(job.heap, _a20) }) && { let _a21 = ((crate::value::id(mask)) as i64); crate::source_vm::watch_proto(job.heap, _a21) }) && { let _a22 = ((crate::value::id(job.heap.intrinsic_keys.table)) as i64); crate::source_vm::watch_proto(job.heap, _a22) }) && crate::source_vm::watch_collection(job.heap, 0u8, ((dset) as i64))) && { let _a23 = crate::realm::set_prototype_row(); crate::source_vm::watch_proto(job.heap, _a23) }) {
            { let _ix24 = (cache_idx) as usize; let _rhs25 = crate::source_vm::MethodSite { result: crate::value::boolean(true), epoch: job.heap.resolution.proto_epoch, key: crate::value::id(proto_arg), shape: rshape, parent: ptag, arity: mask_flag, op: mop, kind: rkind, flags: 0u8, }; job.heap.method_sites[_ix24] = _rhs25; }
        }
        return crate::value::boolean(true);
    }
    let mut marker: crate::value::Value = { let _a26 = { let _a27 = job.heap.intrinsic_keys.hashing.marker; crate::compiler_intrinsics::data_slot(job.heap, info, _a27) }; crate::compiler_intrinsics::protocol_key(job.heap, _a26) };
    let mut present: crate::value::Value = crate::compiler_intrinsics::data_slot(job.heap, receiver, marker);
    if (crate::value::is_hole(present) || crate::value::is_hole(job.heap.intrinsic_keys.hashing.sentinel)) {
        return crate::value::js_hole();
    }
    if (present == job.heap.intrinsic_keys.hashing.sentinel) {
        if (((((((((((cache_idx >= 0i64) && (dset != crate::value::no_row())) && crate::value::is_object(info)) && (!(crate::value::is_string(field)) || !({ let _a28 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(job.heap, _a28, field) }.found))) && !({ let _a29 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(job.heap, _a29, marker) }.found)) && { let _a30 = ((crate::value::id(proto_arg)) as i64); crate::source_vm::watch_proto(job.heap, _a30) }) && { let _a31 = ((crate::value::id(info)) as i64); crate::source_vm::watch_proto(job.heap, _a31) }) && (!(crate::value::is_object(mask)) || { let _a32 = ((crate::value::id(mask)) as i64); crate::source_vm::watch_proto(job.heap, _a32) })) && { let _a33 = ((crate::value::id(job.heap.intrinsic_keys.table)) as i64); crate::source_vm::watch_proto(job.heap, _a33) }) && crate::source_vm::watch_collection(job.heap, 0u8, ((dset) as i64))) && { let _a34 = crate::realm::set_prototype_row(); crate::source_vm::watch_proto(job.heap, _a34) }) {
            { let _ix35 = (cache_idx) as usize; let _rhs36 = crate::source_vm::MethodSite { result: crate::value::boolean(true), epoch: job.heap.resolution.proto_epoch, key: crate::value::id(proto_arg), shape: rshape, parent: ptag, arity: mask_flag, op: mop, kind: rkind, flags: 0u8, }; job.heap.method_sites[_ix35] = _rhs36; }
        }
        return crate::value::boolean(true);
    }
    if entry {
        return { let _a37 = crate::compiler_intrinsics::Intrinsic::IsEntry; crate::compiler_intrinsics::runtime_value(job.heap, _a37, receiver) };
    }
    let mut kind: crate::value::Value = { let _a38 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(job.heap, receiver, _a38) };
    if (crate::value::is_null(kinds) && ((kind == crate::value::number(16.0f64)) || (kind == crate::value::number(5.0f64)))) {
        let mut native: crate::value::Value = { let _a39 = job.heap.intrinsic_keys.hashing.native; crate::compiler_intrinsics::data_slot(job.heap, info, _a39) };
        if !(crate::value::is_object(native)) {
            return crate::value::js_hole();
        }
        if ((((kind == crate::value::number(16.0f64)) && ((native == job.heap.intrinsic_keys.hashing.drop) || (native == job.heap.intrinsic_keys.comparison.counted))) && crate::value::is_undefined({ let _a40 = job.heap.intrinsic_keys.cell; crate::compiler_intrinsics::data_slot(job.heap, receiver, _a40) })) && ({ let _a41 = crate::compiler_intrinsics::Intrinsic::IsLazy; crate::compiler_intrinsics::runtime_value(job.heap, _a41, receiver) } == crate::value::boolean(true))) {
            return crate::value::boolean(false);
        }
        if ((native == job.heap.intrinsic_keys.comparison.counted) && ({ let _a42 = crate::compiler_intrinsics::Intrinsic::IsView; crate::compiler_intrinsics::runtime_value(job.heap, _a42, receiver) } == crate::value::boolean(true))) {
            let mut view: crate::value::Value = { let _a43 = job.heap.intrinsic_keys.cells.view; crate::compiler_intrinsics::data_slot(job.heap, receiver, _a43) };
            if (crate::value::is_string(view) && { let _a44 = job.heap.intrinsic_keys.vectors.indexed; crate::source_vm::same_text(&*(job.heap), view, _a44) }) {
                return crate::value::boolean(true);
            }
        }
    }
    if (((crate::value::is_number(kind) && (crate::value::num(kind) < 64.0f64)) && crate::source_vm::truthy(&*(job.heap), kinds)) && crate::source_vm::truthy(&*(job.heap), bits)) {
        if ((((((((((((cache_idx >= 0i64) && (dset != crate::value::no_row())) && crate::value::is_object(info)) && (!(crate::value::is_string(field)) || !({ let _a45 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(job.heap, _a45, field) }.found))) && !({ let _a46 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(job.heap, _a46, marker) }.found)) && !({ let _a47 = ((crate::value::id(receiver)) as i64); let _a48 = job.heap.intrinsic_keys.kind; crate::source_vm::find_own(job.heap, _a47, _a48) }.found)) && { let _a49 = ((crate::value::id(proto_arg)) as i64); crate::source_vm::watch_proto(job.heap, _a49) }) && { let _a50 = ((crate::value::id(info)) as i64); crate::source_vm::watch_proto(job.heap, _a50) }) && (!(crate::value::is_object(mask)) || { let _a51 = ((crate::value::id(mask)) as i64); crate::source_vm::watch_proto(job.heap, _a51) })) && { let _a52 = ((crate::value::id(job.heap.intrinsic_keys.table)) as i64); crate::source_vm::watch_proto(job.heap, _a52) }) && crate::source_vm::watch_collection(job.heap, 0u8, ((dset) as i64))) && { let _a53 = crate::realm::set_prototype_row(); crate::source_vm::watch_proto(job.heap, _a53) }) {
            { let _ix54 = (cache_idx) as usize; let _rhs55 = crate::source_vm::MethodSite { result: crate::value::boolean(false), epoch: job.heap.resolution.proto_epoch, key: crate::value::id(proto_arg), shape: rshape, parent: ptag, arity: mask_flag, op: mop, kind: rkind, flags: 0u8, }; job.heap.method_sites[_ix54] = _rhs55; }
        }
        return crate::value::boolean(false);
    }
    return crate::value::js_hole();
}

pub fn plain_protocol(job: &mut crate::source_vm::Job<'_>, mut info: crate::value::Value, mut v: crate::value::Value) -> bool {
    
    
    
    let mut mask: crate::value::Value = { let _a0 = job.heap.intrinsic_keys.mask; crate::compiler_intrinsics::data_slot(job.heap, info, _a0) };
    if (!(crate::value::is_undefined(mask)) && (!(crate::value::is_number(crate::compiler_intrinsics::dense_slot(&*(job.heap), mask, 1i64))) || !({ let _a1 = { let _a2 = crate::compiler_intrinsics::dense_slot(&*(job.heap), mask, 0i64); crate::compiler_intrinsics::protocol_key(job.heap, _a2) }; crate::compiler_intrinsics::primitive_lacks(job.heap, v, _a1) }))) {
        return false;
    }
    let mut name: crate::value::Value = { let _a3 = job.heap.intrinsic_keys.hashing.protocol_name; crate::compiler_intrinsics::data_slot(job.heap, info, _a3) };
    return (((((!(crate::value::is_undefined(job.heap.intrinsic_keys.hashing.sentinel)) && !(crate::value::is_hole(job.heap.intrinsic_keys.hashing.sentinel))) && (crate::source_vm::str_len(&*(job.heap), name) > 0i64)) && { let _a4 = { let _a5 = { let _a6 = job.heap.intrinsic_keys.hashing.marker; crate::compiler_intrinsics::data_slot(job.heap, info, _a6) }; crate::compiler_intrinsics::protocol_key(job.heap, _a5) }; crate::compiler_intrinsics::primitive_lacks(job.heap, v, _a4) }) && { let _a7 = job.heap.intrinsic_keys.kind; crate::compiler_intrinsics::primitive_lacks(job.heap, v, _a7) }) && crate::compiler_intrinsics::no_demand(job, name, v));
}

pub fn compiler_hash(job: &mut crate::source_vm::Job<'_>, mut op: crate::compiler_intrinsics::Intrinsic, args: &[crate::value::Value]) -> crate::value::Value {
    
    
    let mut v: crate::value::Value = crate::realm::arg(args, 0i64);
    if !(original_imul(job)) {
        return crate::value::js_hole();
    }
    if (op == crate::compiler_intrinsics::Intrinsic::HashChars) {
        if !(original_chars(job.heap, v)) {
            return crate::value::js_hole();
        }
        return crate::value::number(((crate::source_vm::signed32(((crate::source_vm::hash_chars(&*(job.heap), v)) as i64))) as f64));
    }
    if (op == crate::compiler_intrinsics::Intrinsic::HashNamed) {
        let mut name: crate::value::Value = { let _a0 = job.heap.intrinsic_keys.name; crate::compiler_intrinsics::data_slot(job.heap, v, _a0) };
        let mut ns: crate::value::Value = { let _a1 = job.heap.intrinsic_keys.identifier; crate::compiler_intrinsics::data_slot(job.heap, v, _a1) };
        if (!(original_chars(job.heap, name)) || ((!(crate::value::is_null(ns)) && !(crate::value::is_undefined(ns))) && !(crate::value::is_string(ns)))) {
            return crate::value::js_hole();
        }
        return crate::value::number(((crate::source_vm::signed32(((crate::source_vm::hash_named(&*(job.heap), name, ns)) as i64))) as f64));
    }
    if !(crate::value::is_number(v)) {
        return crate::value::js_hole();
    }
    let mut basis: u32 = ((crate::source_vm::to_uint32(crate::value::num(v))) as u32);
    if (op == crate::compiler_intrinsics::Intrinsic::HashInt) {
        if (crate::value::num(v) == 0.0f64) {
            return crate::value::number(0.0f64);
        }
        return crate::value::number(((crate::source_vm::signed32(((crate::source_vm::mix_collection_hash(basis, 4i64)) as i64))) as f64));
    }
    let mut count: crate::value::Value = crate::realm::arg(args, 1i64);
    if !(crate::value::is_number(count)) {
        return crate::value::js_hole();
    }
    return crate::value::number(((crate::source_vm::signed32(((crate::source_vm::mix_collection_hash(basis, crate::source_vm::to_uint32(crate::value::num(count)))) as i64))) as f64));
}

pub fn original_imul(job: &mut crate::source_vm::Job<'_>) -> bool {
    
    
    
    return (!({ let _a0 = job.heap.intrinsic_keys.hashing.math; crate::source_vm::lexical_entry(job, _a0) }.found) && { let _a1 = { let _a2 = { let _a3 = job.heap.global; let _a4: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_math); crate::compiler_fields::field_value(job.heap, _a3, &_a4) }; let _a5: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.math_imul); crate::compiler_fields::field_value(job.heap, _a2, &_a5) }; let _a6 = crate::realm::Builtin::MathImul; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a1, _a6) });
}

pub fn original_chars(h: &mut crate::source_vm::Heap, mut s: crate::value::Value) -> bool {
    if !(crate::value::is_string(s)) {
        return false;
    }
    let mut method: crate::source_vm::Own = { let _a0 = ((crate::value::id(crate::realm::primitive_prototype(s))) as i64); let _a1 = h.intrinsic_keys.hashing.char_code_at; crate::source_vm::find_own(h, _a0, _a1) };
    return (method.found && { let _a2 = method.value; let _a3 = crate::realm::Builtin::StringPrototypeCharCodeAt; crate::compiler_intrinsics::builtin_slot(&*(h), _a2, _a3) });
}

pub fn find_hash_entry(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    if (((((args).len() as i64) != 4i64) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)))) {
        return crate::value::js_hole();
    }
    
    let mut current: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut shift: i64 = crate::source_vm::to_uint32(crate::value::num(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)));
    let mut code: i64 = crate::source_vm::to_uint32(crate::value::num(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)));
    for _ in 0i64..(7i64) {
        let mut slots: crate::value::Value = { let _a0 = job.heap.intrinsic_keys.slots; crate::compiler_intrinsics::data_slot(job.heap, current, _a0) };
        if ((!(crate::value::is_object(slots)) || ({ let _a1 = ((crate::value::id(slots)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.kind != 1i8)) || crate::source_vm::initialized({ let _a2 = ((crate::value::id(slots)) as i64); crate::source_vm::node(&*(job.heap), _a2) })) {
            return crate::value::js_hole();
        }
        let mut entry: crate::value::Value = { let _a3 = ((code).wrapping_shr(((shift & 31i64)) as u32) & 31i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), slots, _a3) };
        if crate::value::is_hole(entry) {
            return if (crate::source_vm::implicit_parent({ let _a4 = ((crate::value::id(slots)) as i64); crate::source_vm::node(&*(job.heap), _a4) }) && crate::source_vm::clean_indices(job.heap)) {
                crate::value::js_null()
            } else { crate::value::js_hole() };
        }
        if (crate::value::is_null(entry) || crate::value::is_undefined(entry)) {
            return crate::value::js_null();
        }
        let mut kind: crate::value::Value = { let _a5 = job.heap.intrinsic_keys.hashing.entry_kind; crate::compiler_intrinsics::data_slot(job.heap, entry, _a5) };
        if crate::value::is_hole(kind) {
            return crate::value::js_hole();
        }
        if crate::value::is_undefined(kind) {
            let mut key: crate::value::Value = { let _a6 = job.heap.intrinsic_keys.key; crate::compiler_intrinsics::data_slot(job.heap, entry, _a6) };
            if crate::value::is_hole(key) {
                return crate::value::js_hole();
            }
            if { let _a7 = bbp_rt::idx_nobc(&(args)[..], (3i64) as usize); crate::source_vm::equal(job.heap, _a7, key) } {
                return entry;
            }
            if !(crate::value::is_undefined({ let _a8 = crate::compiler_intrinsics::Intrinsic::KeywordOf; let _a9 = bbp_rt::idx_nobc(&(args)[..], (3i64) as usize); crate::compiler_intrinsics::runtime_value(job.heap, _a8, _a9) })) {
                return crate::value::js_hole();
            }
            let mut same: crate::value::Value = { let _a10 = bbp_rt::idx_nobc(&(args)[..], (3i64) as usize); crate::compiler_comparison::compare_pair(job, _a10, key) };
            if crate::value::is_hole(same) {
                return crate::value::js_hole();
            }
            return if (same == crate::value::boolean(true)) {
                entry
            } else { crate::value::js_null() };
        }
        current = entry;
        shift = (shift).wrapping_add(5i64);
    }
    return crate::value::js_hole();
}

pub fn predicate(job: &mut crate::source_vm::Job<'_>, mut op: crate::compiler_intrinsics::Intrinsic, mut v: crate::value::Value) -> crate::value::Value {
    
    
    
    if (crate::value::is_null(v) || crate::value::is_undefined(v)) {
        if (op == crate::compiler_intrinsics::Intrinsic::TestCounted) {
            return crate::value::boolean(true);
        }
        if ((((op == crate::compiler_intrinsics::Intrinsic::TestMap) || (op == crate::compiler_intrinsics::Intrinsic::TestSet)) || (op == crate::compiler_intrinsics::Intrinsic::TestColl)) || (op == crate::compiler_intrinsics::Intrinsic::TestSeq)) {
            return crate::value::boolean(false);
        }
        return crate::value::js_hole();
    }
    let mut hooks: crate::value::Value = job.heap.intrinsic_keys.sequences.hooks;
    if (({ let _a0 = { let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.hooks_pred); crate::compiler_fields::field_value(job.heap, hooks, &_a1) }; let _a2: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.pred_slot); crate::compiler_fields::field_value(job.heap, _a0, &_a2) } != job.heap.intrinsic_keys.slot_first) || ({ let _a3 = job.heap.intrinsic_keys.slot_first; let _a4: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a3, &_a4) } != crate::value::boolean(false))) {
        return crate::value::js_hole();
    }
    let mut direct: bool = ((op == crate::compiler_intrinsics::Intrinsic::TestChunkedSeq) || (op == crate::compiler_intrinsics::Intrinsic::TestMapEntry));
    let mut method: crate::value::Value = if direct {
        job.heap.intrinsic_keys.vectors.impl_
    } else { job.heap.intrinsic_keys.comparison.satisfies_fn };
    if (!(crate::value::is_object(method)) || ({ let _a5: crate::compiler_fields::FieldPosition = *(if direct {
        &job.heap.intrinsic_keys.fields.hooks_impl
    } else { &job.heap.intrinsic_keys.fields.hooks_satisfies }); crate::compiler_fields::field_value(job.heap, hooks, &_a5) } != method)) {
        return crate::value::js_hole();
    }
    let mut key: crate::value::Value = match op {
        crate::compiler_intrinsics::Intrinsic::TestCounted => job.heap.intrinsic_keys.comparison.counted_test,
        crate::compiler_intrinsics::Intrinsic::TestSequential => job.heap.intrinsic_keys.comparison.sequential_test,
        crate::compiler_intrinsics::Intrinsic::TestSeq => job.heap.intrinsic_keys.sequences.seq_protocol,
        crate::compiler_intrinsics::Intrinsic::TestMap => job.heap.intrinsic_keys.hashing.map_test,
        crate::compiler_intrinsics::Intrinsic::TestSet => job.heap.intrinsic_keys.hashing.set_test,
        crate::compiler_intrinsics::Intrinsic::TestVector => job.heap.intrinsic_keys.hashing.vector_test,
        crate::compiler_intrinsics::Intrinsic::TestList => job.heap.intrinsic_keys.hashing.list_test,
        crate::compiler_intrinsics::Intrinsic::TestColl => job.heap.intrinsic_keys.hashing.coll_test,
        crate::compiler_intrinsics::Intrinsic::TestMapEntry => job.heap.intrinsic_keys.hashing.entry_test,
        crate::compiler_intrinsics::Intrinsic::TestChunkedSeq => job.heap.intrinsic_keys.hashing.chunked_test,
        _ => crate::value::js_hole(),
    };
    return { let _a6 = if direct {
        crate::compiler_intrinsics::Intrinsic::Implements
    } else { crate::compiler_intrinsics::Intrinsic::Satisfies }; let _a7: [crate::value::Value; 2] = [key, v]; protocol_test(job, _a6, &_a7[..]) };
}



pub fn hash_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> HashKeys {
    return HashKeys { pred: crate::source_vm::key_named(h, b"pred" as &[u8]), slot: crate::source_vm::key_named(h, b"slot" as &[u8]), drop: crate::compiler_intrinsics::binding(h, t, b"dropValue" as &[u8]), map_test: crate::compiler_intrinsics::binding(h, t, b"mapTest" as &[u8]), set_test: crate::compiler_intrinsics::binding(h, t, b"setTest" as &[u8]), vector_test: crate::compiler_intrinsics::binding(h, t, b"vectorTest" as &[u8]), list_test: crate::compiler_intrinsics::binding(h, t, b"listTest" as &[u8]), coll_test: crate::compiler_intrinsics::binding(h, t, b"collTest" as &[u8]), entry_test: crate::compiler_intrinsics::binding(h, t, b"entryTest" as &[u8]), chunked_test: crate::compiler_intrinsics::binding(h, t, b"chunkedTest" as &[u8]), entry: crate::compiler_intrinsics::binding(h, t, b"mapEntryValue" as &[u8]), named: crate::compiler_intrinsics::binding(h, t, b"namedValue" as &[u8]), multi_fns: crate::compiler_intrinsics::binding(h, t, b"multiFns" as &[u8]), multi_has: crate::compiler_intrinsics::binding(h, t, b"multiHas" as &[u8]), sentinel: crate::compiler_intrinsics::binding(h, t, b"protocolSentinel" as &[u8]), math: crate::source_vm::key_named(h, b"Math" as &[u8]), imul: crate::source_vm::key_named(h, b"imul" as &[u8]), char_code_at: crate::source_vm::key_named(h, b"charCodeAt" as &[u8]), entry_kind: crate::source_vm::key_named(h, b"kind" as &[u8]), protocol_name: crate::source_vm::key_named(h, b"name" as &[u8]), native: crate::source_vm::key_named(h, b"native" as &[u8]), kinds: crate::source_vm::key_named(h, b"kinds" as &[u8]), marker: crate::source_vm::key_named(h, b"marker" as &[u8]), };
}
