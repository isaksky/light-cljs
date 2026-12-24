// Emitted from crates/big-boy-pants-js/src/compiler_atom.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct AtomKeys {
    pub ctor: crate::value::Value,
    pub array_map: crate::value::Value,
    pub map_proto: crate::value::Value,
    pub empty_map: crate::value::Value,
    pub loadable: crate::value::Value,
    pub hooks: crate::value::Value,
    pub is_loadable: crate::value::Value,
    pub atom_proto: crate::value::Value,
    pub key: crate::value::Value,
    pub method: crate::value::Value,
    pub builtin_fn: crate::value::Value,
    pub meta: crate::value::Value,
    pub validator: crate::value::Value,
    pub instance_test: crate::value::Value,
    pub builtin: crate::value::Value,
    pub slot: crate::value::Value,
    pub update: [crate::value::Value; 3],
}
unsafe impl bbp_rt::Pod for AtomKeys {}
impl Default for AtomKeys {
    fn default() -> Self {
        Self {
            ctor: crate::value::js_hole(),
            array_map: crate::value::js_hole(),
            map_proto: crate::value::js_hole(),
            empty_map: crate::value::js_hole(),
            loadable: crate::value::js_hole(),
            hooks: crate::value::js_hole(),
            is_loadable: crate::value::js_hole(),
            atom_proto: crate::value::js_hole(),
            key: crate::value::js_hole(),
            method: crate::value::js_hole(),
            builtin_fn: crate::value::js_hole(),
            meta: crate::value::js_hole(),
            validator: crate::value::js_hole(),
            instance_test: crate::value::js_hole(),
            builtin: crate::value::js_hole(),
            slot: crate::value::js_hole(),
            update: [crate::value::js_hole(); 3i64 as usize],
        }
    }
}

pub fn forward_swap(job: &mut crate::source_vm::Job<'_>, first: i64, base: i64) -> bool {
    let mut argc: i64 = (((job.operands).len() as i64)).wrapping_sub(first);
    if ((argc < 2i64) || (argc > 4i64)) {
        return false;
    }
    
    let mut target: crate::value::Value = bbp_rt::idx_nobc(&(job.heap.intrinsic_keys.atoms.update)[..], ((argc).wrapping_sub(2i64)) as usize);
    let mut v: crate::value::Value = job.operands[(first) as usize];
    let mut f: crate::value::Value = job.operands[((first).wrapping_add(1i64)) as usize];
    if (((((!(crate::value::is_object(target)) || ({ let _a0 = ((crate::value::id(target)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 2i8)) || ({ let _a1 = crate::compiler_intrinsics::Intrinsic::IsAtomCell; crate::compiler_intrinsics::runtime_value(job.heap, _a1, v) } != crate::value::boolean(true))) || !(crate::compiler_fields::ordinary_call(job.heap, f))) || !(crate::compiler_dispatch::plain_spread(job.heap, true))) || (job.heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    if ((((argc == 3i64) && crate::value::is_object(f)) && (((crate::value::id(f)) as i64) < ((job.heap.intrinsics).len() as i64))) && (job.heap.intrinsics[(crate::value::id(f)) as usize] == crate::compiler_intrinsics::Intrinsic::AppendOne)) {
        
        let mut state: crate::source_vm::Own = { let _a2 = ((crate::value::id(v)) as i64); let _a3 = job.heap.intrinsic_keys.cells.atom_state; crate::source_vm::find_own(job.heap, _a2, _a3) };
        if (((((state.found && !(crate::value::is_accessor(state.value))) && ((state.attrs & crate::source_vm::attr_writable()) != 0u8)) && { let _a4 = ((crate::value::id(v)) as i64); crate::source_vm::writable(&*(job), _a4) }) && crate::value::is_null({ let _a5 = job.heap.intrinsic_keys.atoms.validator; crate::compiler_intrinsics::data_slot(job.heap, v, _a5) })) && crate::value::is_null({ let _a6 = job.heap.intrinsic_keys.paths.watches; crate::compiler_intrinsics::data_slot(job.heap, v, _a6) })) {
            let mut next: crate::value::Value = { let _a7 = state.value; let _a8 = job.operands[((first).wrapping_add(2i64)) as usize]; crate::compiler_dispatch::append_one(job, _a7, _a8) };
            if (!(crate::value::is_hole(next)) && (job.heap.fault == crate::source_vm::Fault::None)) {
                { let _a9 = ((crate::value::id(v)) as i64); let _a10 = state.index; crate::source_vm::write_own(job.heap, _a9, _a10, next) };
                (job.operands).truncate_checked((base) as usize);
                (job.operands).push(next);
                return true;
            }
        }
    }
    if { let _a11 = crate::value::js_undefined(); let _a12 = crate::value::js_undefined(); crate::source_vm::enter_closure_operands(job, target, _a11, first, false, base, _a12) } {
        (job.operands).truncate_checked((base) as usize);
    }
    return true;
}

pub fn new_atom(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    
    let mut callee: crate::value::Value = job.heap.intrinsic_keys.atoms.ctor;
    if ((((((args).len() as i64) > 1i64) || (((job.heap.initializers).len() as i64) == 0i64)) || !(crate::value::is_object(callee))) || ({ let _a0 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 2i8)) {
        return crate::value::js_hole();
    }
    let mut id: u32 = { let _a1 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.function;
    
    let f: crate::source_vm::Function = *(&job.heap.code.functions[(id) as usize]);
    if ((((f.kind != 2i64) || !(f.strict)) || (f.count > 44u32)) || ((((id) as i64) < ((job.heap.code.cold).len() as i64)) && (bbp_rt::idx_nobc(&(job.heap.code.cold)[..], (id) as usize) != 0u32))) {
        return crate::value::js_hole();
    }
    let mut p: crate::source_vm::Own = { let _a2 = ((crate::value::id(callee)) as i64); let _a3 = job.heap.intrinsic_keys.prototype_name; crate::source_vm::find_own(job.heap, _a2, _a3) };
    if ((!(p.found) || (p.value != job.heap.intrinsic_keys.atoms.atom_proto)) || !(crate::value::is_object(p.value))) {
        return crate::value::js_hole();
    }
    let site_idx = ((id & 63u32)) as usize;
    let mut site: crate::construct_cache::Initializer = job.heap.initializers[site_idx];
    let ready = { let _a4 = p.value; crate::construct_cache::ready_initializer(job.heap, &mut site, ((id) as i64), _a4) };
    job.heap.initializers[site_idx] = site;
    if ((!(ready) || (site.stamp < 0i64)) || !(default_atom(job))) {
        return crate::value::js_hole();
    }
    return { let _a5 = p.value; let _a6: [crate::value::Value; 4] = [crate::realm::arg(args, 0i64), crate::value::js_null(), crate::value::js_null(), crate::value::js_null()]; crate::construct_cache::construct_fields(job, &site, callee, _a5, &_a6[..]) };
}

pub fn default_atom(job: &mut crate::source_vm::Job<'_>) -> bool {
    
    
    
    if (((!(crate::compiler_intrinsics::can_stamp(job.heap)) || !({ let _a0 = job.heap.intrinsic_keys.atoms.array_map; let _a1 = job.heap.intrinsic_keys.atoms.map_proto; let _a2: [crate::value::Value; 2] = [job.heap.intrinsic_keys.count, job.heap.intrinsic_keys.array]; crate::compiler_chunks::chunk_prototype(job.heap, _a0, _a1, &_a2[..]) })) || !(crate::value::is_object(job.heap.intrinsic_keys.atoms.empty_map))) || ({ let _a3 = ((crate::value::id(job.heap.intrinsic_keys.atoms.empty_map)) as i64); crate::realm::prototype(&*(job.heap), _a3) } != job.heap.intrinsic_keys.atoms.map_proto)) {
        return false;
    }
    let mut empty: crate::value::Value = job.heap.intrinsic_keys.sequences.empty;
    if (!(crate::value::is_null({ let _a4 = crate::compiler_intrinsics::Intrinsic::Next; crate::compiler_intrinsics::sequence_result__ref_Job_Intrinsic_2(job, _a4, empty) })) || !(crate::value::is_null({ let _a5 = crate::compiler_intrinsics::Intrinsic::Seq; crate::compiler_intrinsics::sequence_result__ref_Job_Intrinsic_2(job, _a5, empty) }))) {
        return false;
    }
    for &name in ([job.heap.intrinsic_keys.atoms.meta, job.heap.intrinsic_keys.atoms.validator])[..].iter() {
        let mut key: crate::value::Value = { let _a6 = crate::value::js_null(); crate::compiler_intrinsics::existing_keyword(job.heap, _a6, name) };
        if (!(crate::value::is_object(key)) || !(crate::value::is_null({ let _a7: [crate::value::Value; 2] = [job.heap.intrinsic_keys.atoms.empty_map, key]; crate::compiler_intrinsics::direct_lookup(job, &_a7[..]) }))) {
            return false;
        }
    }
    return true;
}

pub fn deref_atom(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> crate::value::Value {
    
    
    
    if (((((((!(ordinary_atom(job.heap, v)) || !(crate::value::is_object(job.heap.intrinsic_keys.atoms.method))) || ({ let _a0 = job.heap.intrinsic_keys.sequences.hooks; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.builtin); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != job.heap.intrinsic_keys.atoms.builtin_fn)) || ({ let _a2 = crate::compiler_intrinsics::Intrinsic::Builtin; let _a3: [crate::value::Value; 3] = [v, job.heap.intrinsic_keys.atoms.key, crate::value::number(1.0f64)]; crate::compiler_intrinsics::known_method(job, _a2, &_a3[..]) } != job.heap.intrinsic_keys.atoms.method)) || !({ let _a4 = job.heap.intrinsic_keys.atoms.method; crate::compiler_fields::ordinary_call(job.heap, _a4) })) || { let _a5 = job.heap.intrinsic_keys.descriptors.object_ctor; crate::source_vm::lexical_entry(job, _a5) }.found) || !({ let _a6 = { let _a7 = job.heap.global; let _a8: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_object); crate::compiler_fields::field_value(job.heap, _a7, &_a8) }; let _a9 = crate::realm::Builtin::Object; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a6, _a9) })) || !(crate::value::is_undefined({ let _a10 = crate::value::object(crate::realm::object_prototype_row()); let _a11 = job.heap.intrinsic_keys.atoms.slot; crate::compiler_intrinsics::data_slot(job.heap, _a10, _a11) }))) {
        return crate::value::js_hole();
    }
    let mut state: crate::source_vm::Own = { let _a12 = ((crate::value::id(v)) as i64); let _a13 = job.heap.intrinsic_keys.cells.atom_state; crate::source_vm::find_own(job.heap, _a12, _a13) };
    return if (state.found && !(crate::value::is_accessor(state.value))) {
        state.value
    } else { crate::value::js_hole() };
}

pub fn ordinary_atom(h: &mut crate::source_vm::Heap, mut value: crate::value::Value) -> bool {
    
    
    if ((((((((((!(crate::value::is_object(value)) || ({ let _a0 = ((crate::value::id(value)) as i64); crate::source_vm::node(&*(h), _a0) }.kind != 0i8)) || ({ let _a1 = ((crate::value::id(value)) as i64); crate::realm::prototype(&*(h), _a1) } != h.intrinsic_keys.atoms.atom_proto)) || !(crate::value::is_object(h.intrinsic_keys.atoms.atom_proto))) || ({ let _a2 = ((crate::value::id(h.intrinsic_keys.atoms.atom_proto)) as i64); crate::source_vm::node(&*(h), _a2) }.kind != 0i8)) || ({ let _a3 = ((crate::value::id(h.intrinsic_keys.atoms.atom_proto)) as i64); crate::realm::prototype(&*(h), _a3) } != crate::value::object(crate::realm::object_prototype_row()))) || !(crate::value::is_null({ let _a4 = crate::realm::object_prototype_row(); crate::realm::prototype(&*(h), _a4) }))) || !(crate::value::is_object(h.intrinsic_keys.atoms.loadable))) || ({ let _a5 = ((crate::value::id(h.intrinsic_keys.atoms.loadable)) as i64); crate::realm::prototype(&*(h), _a5) } != crate::value::object(crate::realm::function_prototype_row()))) || !(crate::value::is_object(h.intrinsic_keys.atoms.is_loadable))) || ({ let _a6 = h.intrinsic_keys.atoms.hooks; let _a7 = h.intrinsic_keys.atoms.instance_test; crate::compiler_intrinsics::data_slot(h, _a6, _a7) } != h.intrinsic_keys.atoms.is_loadable)) {
        return false;
    }
    let mut key: crate::value::Value = crate::value::symbol_value(3i64);
    let mut method: crate::source_vm::Own = { let _a8 = crate::realm::function_prototype_row(); crate::source_vm::find_own(h, _a8, key) };
    let mut proto: crate::value::Value = { let _a9 = h.intrinsic_keys.atoms.loadable; let _a10 = h.intrinsic_keys.prototype_name; crate::compiler_intrinsics::data_slot(h, _a9, _a10) };
    return (((((!({ let _a11 = ((crate::value::id(h.intrinsic_keys.atoms.loadable)) as i64); crate::source_vm::find_own(h, _a11, key) }.found) && method.found) && { let _a12 = method.value; let _a13 = crate::realm::Builtin::FunctionPrototypeHasInstance; crate::compiler_intrinsics::builtin_slot(&*(h), _a12, _a13) }) && crate::value::is_object(proto)) && (proto != h.intrinsic_keys.atoms.atom_proto)) && (proto != crate::value::object(crate::realm::object_prototype_row())));
}



pub fn atom_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> AtomKeys {
    return AtomKeys { ctor: crate::compiler_intrinsics::binding(h, t, b"Atom" as &[u8]), array_map: crate::compiler_intrinsics::binding(h, t, b"ArrayMapCell" as &[u8]), map_proto: crate::compiler_intrinsics::binding(h, t, b"arrayMapClass" as &[u8]), empty_map: crate::compiler_intrinsics::binding(h, t, b"emptyArrayMap" as &[u8]), loadable: crate::compiler_intrinsics::binding(h, t, b"Loadable" as &[u8]), hooks: crate::compiler_intrinsics::binding(h, t, b"kindHooks" as &[u8]), is_loadable: crate::compiler_intrinsics::binding(h, t, b"isLoadable" as &[u8]), atom_proto: crate::compiler_intrinsics::binding(h, t, b"atomClass" as &[u8]), key: crate::compiler_intrinsics::binding(h, t, b"derefKey" as &[u8]), method: crate::compiler_intrinsics::binding(h, t, b"atomDeref" as &[u8]), builtin_fn: crate::compiler_intrinsics::binding(h, t, b"builtin" as &[u8]), meta: crate::source_vm::key_named(h, b"meta" as &[u8]), validator: crate::source_vm::key_named(h, b"validator" as &[u8]), instance_test: crate::source_vm::key_named(h, b"isLoadable" as &[u8]), builtin: crate::source_vm::key_named(h, b"builtin" as &[u8]), slot: crate::source_vm::key_named(h, b"cljs$core$IDeref$_deref$arity$1$LKEY" as &[u8]), update: [crate::compiler_intrinsics::binding(h, t, b"swap0" as &[u8]), crate::compiler_intrinsics::binding(h, t, b"swap1" as &[u8]), crate::compiler_intrinsics::binding(h, t, b"swap2" as &[u8])], };
}
