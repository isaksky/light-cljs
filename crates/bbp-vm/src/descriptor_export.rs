// Emitted from crates/big-boy-pants-js/src/descriptor_export.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct DescriptorKeys {
    pub nil: crate::value::Value,
    pub boolean_tag: crate::value::Value,
    pub number_tag: crate::value::Value,
    pub string_tag: crate::value::Value,
    pub vector: crate::value::Value,
    pub list: crate::value::Value,
    pub cons: crate::value::Value,
    pub map: crate::value::Value,
    pub tail: crate::value::Value,
    pub first: crate::value::Value,
    pub rest: crate::value::Value,
    pub length: crate::value::Value,
    pub push: crate::value::Value,
    pub remove: crate::value::Value,
    pub next: crate::value::Value,
    pub object_ctor: crate::value::Value,
    pub same: crate::value::Value,
    pub active: crate::value::Value,
    pub peak: crate::value::Value,
    pub maximum: crate::value::Value,
    pub filter: crate::value::Value,
    pub weak_set: crate::value::Value,
    pub entry: crate::value::Value,
    pub item: crate::value::Value,
    pub hash: crate::value::Value,
}
unsafe impl bbp_rt::Pod for DescriptorKeys {}
impl Default for DescriptorKeys {
    fn default() -> Self {
        Self {
            nil: crate::value::js_hole(),
            boolean_tag: crate::value::js_hole(),
            number_tag: crate::value::js_hole(),
            string_tag: crate::value::js_hole(),
            vector: crate::value::js_hole(),
            list: crate::value::js_hole(),
            cons: crate::value::js_hole(),
            map: crate::value::js_hole(),
            tail: crate::value::js_hole(),
            first: crate::value::js_hole(),
            rest: crate::value::js_hole(),
            length: crate::value::js_hole(),
            push: crate::value::js_hole(),
            remove: crate::value::js_hole(),
            next: crate::value::js_hole(),
            object_ctor: crate::value::js_hole(),
            same: crate::value::js_hole(),
            active: crate::value::js_hole(),
            peak: crate::value::js_hole(),
            maximum: crate::value::js_hole(),
            filter: crate::value::js_hole(),
            weak_set: crate::value::js_hole(),
            entry: crate::value::js_hole(),
            item: crate::value::js_hole(),
            hash: crate::value::js_hole(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ExportItem {
    pub value: crate::value::Value,
    pub depth: i64,
    pub tag: crate::value::Value,
    pub token: crate::value::Value,
    pub a: crate::value::Value,
    pub b: crate::value::Value,
    pub start: i64,
    pub count: i64,
    pub metadata: i64,
    pub output: crate::value::Value,
}
unsafe impl bbp_rt::Pod for ExportItem {}
impl Default for ExportItem {
    fn default() -> Self {
        Self {
            value: crate::value::Value::default(),
            depth: 0i64,
            tag: crate::value::js_hole(),
            token: crate::value::js_null(),
            a: crate::value::js_undefined(),
            b: crate::value::js_undefined(),
            start: 0i64,
            count: (((-(1i64))) as i64),
            metadata: (((-(1i64))) as i64),
            output: crate::value::js_hole(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct ExportPlan {
    pub cost: i64,
    pub arrays: i64,
    pub bound: i64,
    pub numbers: bool,
    pub pairs: bool,
    pub lists: bool,
    pub items: bbp_rt::ArenaVec<ExportItem>,
}
impl Default for ExportPlan {
    fn default() -> Self {
        Self {
            cost: 0i64,
            arrays: 0i64,
            bound: 2048i64,
            numbers: false,
            pairs: false,
            lists: false,
            items: bbp_rt::ArenaVec::new(),
        }
    }
}

pub fn environment_snapshots(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    if (((args).len() as i64) != 9i64) {
        return crate::value::js_undefined();
    }
    
    
    
    let mut root: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut values: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize);
    let mut limits: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (2i64) as usize);
    let mut tag: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), root, 0i64);
    let mut pairs: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), root, 3i64);
    let mut limit: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), limits, 0i64);
    let mut depth: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), limits, 1i64);
    if (((((((((((((!(crate::value::is_string(tag)) || !({ let _a0 = job.heap.intrinsic_keys.descriptors.map; crate::source_vm::same_text(&*(job.heap), tag, _a0) })) || !(crate::value::is_null(crate::compiler_intrinsics::dense_slot(&*(job.heap), root, 1i64)))) || !(crate::value::is_null(crate::compiler_intrinsics::dense_slot(&*(job.heap), root, 2i64)))) || !(crate::source_vm::dense_access(job, pairs))) || ({ let _a1 = ((crate::value::id(pairs)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.length > 64u32)) || !(crate::source_vm::dense_access(job, limits))) || ({ let _a2 = ((crate::value::id(limits)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.length != 2u32)) || !(crate::value::is_number(limit))) || !(crate::value::is_number(depth))) || (crate::source_vm::number_index(limit) < 1i64)) || (crate::source_vm::number_index(depth) < 0i64)) || !(crate::collections::is_collection(&*(job.heap), values, 0i64))) || !(crate::compiler_fields::ordinary_map_get(job.heap, values))) {
        return crate::value::js_undefined();
    }
    let mut proto: crate::value::Value = crate::value::object(crate::realm::array_prototype_row());
    if ((((((((!({ let _a3 = { let _a4 = job.heap.intrinsic_keys.descriptors.filter; crate::compiler_intrinsics::data_slot(job.heap, pairs, _a4) }; let _a5 = crate::realm::Builtin::ArrayPrototypeFilter; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a3, _a5) }) || ({ let _a6 = job.heap.intrinsic_keys.registry.ctor; crate::compiler_intrinsics::data_slot(job.heap, pairs, _a6) } != crate::value::object(crate::realm::array_constructor_row()))) || !({ let _a7 = { let _a8 = job.heap.intrinsic_keys.descriptors.map; crate::compiler_intrinsics::data_slot(job.heap, proto, _a8) }; let _a9 = crate::realm::Builtin::ArrayPrototypeMap; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a7, _a9) })) || ({ let _a10 = job.heap.intrinsic_keys.registry.ctor; crate::compiler_intrinsics::data_slot(job.heap, proto, _a10) } != crate::value::object(crate::realm::array_constructor_row()))) || !(crate::array_callbacks::intrinsic_species(job.heap))) || { let _a11 = ((crate::value::id(limits)) as i64); let _a12 = crate::value::symbol_value(0i64); crate::source_vm::find_own(job.heap, _a11, _a12) }.found) || !(crate::compiler_dispatch::plain_spread(job.heap, true))) || { let _a13 = job.heap.intrinsic_keys.descriptors.weak_set; crate::source_vm::lexical_entry(job, _a13) }.found) || ({ let _a14 = job.heap.global; let _a15 = job.heap.intrinsic_keys.descriptors.weak_set; crate::compiler_intrinsics::data_slot(job.heap, _a14, _a15) } != crate::value::object(crate::realm::weak_set_row()))) {
        return crate::value::js_undefined();
    }
    let mut encode: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (8i64) as usize);
    if ((!(crate::value::is_object(encode)) || ({ let _a16 = ((crate::value::id(encode)) as i64); crate::source_vm::node(&*(job.heap), _a16) }.kind != 2i8)) || !({ let _a17 = ((crate::value::id(encode)) as i64); crate::source_vm::writable(&*(job), _a17) })) {
        return crate::value::js_undefined();
    }
    let mut peak: crate::source_vm::Own = { let _a18 = ((crate::value::id(encode)) as i64); let _a19 = job.heap.intrinsic_keys.descriptors.peak; crate::source_vm::find_own(job.heap, _a18, _a19) };
    let mut field: crate::source_vm::Own = { let _a20 = ((crate::value::id(encode)) as i64); let _a21 = job.heap.intrinsic_keys.descriptors.active; crate::source_vm::find_own(job.heap, _a20, _a21) };
    let mut active: crate::value::Value = field.value;
    if ((((((((((!(peak.found) || ((peak.attrs & crate::source_vm::attr_writable()) == 0u8)) || (crate::source_vm::number_index(peak.value) < 0i64)) || !(field.found)) || !(crate::source_vm::dense_access(job, active))) || !({ let _a22 = ((crate::value::id(active)) as i64); crate::source_vm::writable(&*(job), _a22) })) || ({ let _a23 = ((crate::value::id(active)) as i64); crate::source_vm::node(&*(job.heap), _a23) }.length != 0u32)) || !({ let _a24 = { let _a25 = job.heap.intrinsic_keys.descriptors.push; crate::compiler_intrinsics::data_slot(job.heap, active, _a25) }; let _a26 = crate::realm::Builtin::ArrayPrototypePush; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a24, _a26) })) || !({ let _a27 = { let _a28 = job.heap.intrinsic_keys.imports.pop; crate::compiler_intrinsics::data_slot(job.heap, active, _a28) }; let _a29 = crate::realm::Builtin::ArrayPrototypePop; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a27, _a29) })) || { let _a30 = job.heap.intrinsic_keys.hashing.math; crate::source_vm::lexical_entry(job, _a30) }.found) || !({ let _a31 = { let _a32 = { let _a33 = job.heap.global; let _a34 = job.heap.intrinsic_keys.hashing.math; crate::compiler_intrinsics::data_slot(job.heap, _a33, _a34) }; let _a35 = job.heap.intrinsic_keys.descriptors.maximum; crate::compiler_intrinsics::data_slot(job.heap, _a32, _a35) }; let _a36 = crate::realm::Builtin::MathMax; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a31, _a36) })) {
        return crate::value::js_undefined();
    }
    let mut highest: i64 = crate::source_vm::number_index(peak.value);
    let mut visitor: [crate::value::Value; 9] = [
        active, limit, depth, bbp_rt::idx_nobc(&(args)[..], (3i64) as usize), bbp_rt::idx_nobc(&(args)[..], (4i64) as usize), bbp_rt::idx_nobc(&(args)[..], (5i64) as usize), bbp_rt::idx_nobc(&(args)[..], (6i64) as usize), crate::value::object(crate::realm::weak_set_prototype_row()), bbp_rt::idx_nobc(&(args)[..], (7i64) as usize)
    ];
    if !(export_ready(job, &(visitor)[..], true)) {
        return crate::value::js_undefined();
    }
    let mut plan: ExportPlan = ExportPlan { cost: 0i64, arrays: 0i64, bound: 2048i64, numbers: false, pairs: false, lists: false, items: bbp_rt::ArenaVec::new(), };
    let mut roots: bbp_rt::InlineVec<i64, 32> = bbp_rt::InlineVec::new();
    for i in 0u32..({ let _a37 = ((crate::value::id(pairs)) as i64); crate::source_vm::node(&*(job.heap), _a37) }.length) {
        let mut child: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), pairs, ((i) as i64));
        if crate::value::is_hole(child) {
            return crate::value::js_undefined();
        }
        if ((i % 2u32) == 0u32) {
            continue;
        }
        let mut kind: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), child, 0i64);
        if !(crate::value::is_string(kind)) {
            return crate::value::js_undefined();
        }
        if { let _a38 = job.heap.intrinsic_keys.imports.environment; crate::source_vm::same_text(&*(job.heap), kind, _a38) } {
            continue;
        }
        let mut pos: i64 = crate::compiler_intrinsics::mapped_row(job.heap, values, child);
        if (pos < 0i64) {
            return crate::value::js_undefined();
        }
        let mut v: crate::value::Value = { let _a39 = (((({ let _a40 = ((crate::value::id(values)) as i64); crate::source_vm::node(&*(job.heap), _a40) }.start) as i64)).wrapping_add((pos).wrapping_mul(crate::collections::entry_stride(0i64)))).wrapping_add(1i64); crate::source_vm::slot(&*(job.heap), _a39) };
        let mut at: i64 = ((plan.items).len() as i64);
        (roots).push(at);
        plan.cost = 0i64;
        if !(add_item(&mut plan, v, 0i64)) {
            return crate::value::js_undefined();
        }
        while (at < ((plan.items).len() as i64)) {
            let mut p: ExportItem = bbp_rt::idx_nobc(&(plan.items)[..], (at) as usize);
            if (((((((p.depth) as f64) > crate::value::num(depth)) || !(plan_item(job, &mut plan, &mut p, &(visitor)[..], true))) || (((plan.cost) as f64) > crate::value::num(limit))) || (((((job.frames).len() as i64)).wrapping_add((4i64).wrapping_mul(p.depth))).wrapping_add(24i64) >= job.heap.limits.frames)) || ((((((job.locals).len() as i64)).wrapping_add(((job.operands).len() as i64))).wrapping_add((128i64).wrapping_mul(p.depth))).wrapping_add(1536i64) >= job.heap.limits.stack)) {
                return crate::value::js_undefined();
            }
            plan.items[(at) as usize] = p;
            at = (at).wrapping_add(1i64);
        }
        highest = crate::gs_std_std::max__i64(highest, plan.cost);
        if (((plan.items).len() as i64) > 2048i64) {
            return crate::value::js_undefined();
        }
    }
    if (((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a41 = ((((plan.items).len() as i64)).wrapping_add(plan.arrays)).wrapping_add(1i64); crate::source_vm::nodes_fit(&*(job.heap), _a41) })) || !({ let _a42 = (6i64).wrapping_mul(((plan.items).len() as i64)); crate::source_vm::values_fit(&*(job.heap), _a42) })) {
        return crate::value::js_undefined();
    }
    if (((roots).len() as i64) == 0i64) {
        return crate::regexp_object::new_array(job.heap, &[]);
    }
    let mut output: crate::value::Value = { let _a43 = bbp_rt::idx_nobc(&(args)[..], (3i64) as usize); emit_descriptors(job.heap, &mut plan, _a43, &(roots)[..]) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        { let _a44 = ((crate::value::id(encode)) as i64); let _a45 = peak.index; let _a46 = crate::value::number(((highest) as f64)); crate::source_vm::write_own(job.heap, _a44, _a45, _a46) };
    }
    return output;
}

#[inline(always)]
fn plain_proto_coll(h: &crate::source_vm::Heap, v: crate::value::Value, kind: i64, proto_row: i64) -> bool {
    if !crate::collections::is_collection(h, v, kind) {
        return false;
    }
    let n = crate::source_vm::node(h, crate::value::id(v) as i64);
    crate::source_vm::key_count(n) == 0u32
        && !crate::source_vm::initialized(n)
        && crate::source_vm::proto(n, &(h.extras)[..]) == crate::value::object(proto_row)
}

pub fn export_ready(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value], fresh: bool) -> bool {
    let mut unseen: crate::value::Value = args[(3i64) as usize];
    let mut borrowed: crate::value::Value = args[(4i64) as usize];
    let mut primitives: crate::value::Value = args[(5i64) as usize];
    let mut active: crate::value::Value = args[(7i64) as usize];
    if job.heap.resolution.export_clean_epoch == job.heap.resolution.proto_epoch
        && crate::value::is_symbol(job.heap.intrinsic_keys.brand_id)
        && {
            let b_obj = job.heap.intrinsic_keys.brand;
            let b_fp = job.heap.intrinsic_keys.fields.brand_has;
            crate::compiler_fields::field_value(job.heap, b_obj, &b_fp) == job.heap.intrinsic_keys.brand_has
        }
        && (fresh || plain_proto_coll(&*(job.heap), active, 3i64, crate::realm::weak_set_prototype_row()))
        && plain_proto_coll(&*(job.heap), borrowed, 2i64, crate::realm::weak_map_prototype_row())
        && plain_proto_coll(&*(job.heap), primitives, 0i64, crate::realm::map_prototype_row())
        && plain_proto_coll(&*(job.heap), job.heap.intrinsic_keys.callable_values, 2i64, crate::realm::weak_map_prototype_row())
        && (crate::value::is_null(unseen)
            || (plain_proto_coll(&*(job.heap), unseen, 1i64, crate::realm::set_prototype_row())
                && crate::source_vm::writable(&*(job), crate::value::id(unseen) as i64)))
        && crate::source_vm::clean_indices(job.heap)
    {
        return true;
    }
    if (((((((((((!(crate::value::is_symbol(job.heap.intrinsic_keys.brand_id)) || ({ let _a0 = job.heap.intrinsic_keys.brand; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.brand_has); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != job.heap.intrinsic_keys.brand_has)) || (!(fresh) && !(crate::collections::is_collection(&*(job.heap), active, 3i64)))) || !({ let _a2 = { let _a3 = job.heap.intrinsic_keys.add; crate::compiler_intrinsics::data_slot(job.heap, active, _a3) }; let _a4 = crate::realm::Builtin::WeakSetPrototypeAdd; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a2, _a4) })) || !({ let _a5 = { let _a6 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, active, _a6) }; let _a7 = crate::realm::Builtin::WeakSetPrototypeHas; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a5, _a7) })) || !({ let _a8 = { let _a9 = job.heap.intrinsic_keys.descriptors.remove; crate::compiler_intrinsics::data_slot(job.heap, active, _a9) }; let _a10 = crate::realm::Builtin::WeakSetPrototypeDelete; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a8, _a10) })) || !(crate::collections::is_collection(&*(job.heap), borrowed, 2i64))) || !({ let _a11 = { let _a12 = job.heap.intrinsic_keys.get; crate::compiler_intrinsics::data_slot(job.heap, borrowed, _a12) }; let _a13 = crate::realm::Builtin::WeakMapPrototypeGet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a11, _a13) })) || !(crate::collections::is_collection(&*(job.heap), primitives, 0i64))) || !({ let _a14 = { let _a15 = job.heap.intrinsic_keys.get; crate::compiler_intrinsics::data_slot(job.heap, primitives, _a15) }; let _a16 = crate::realm::Builtin::MapPrototypeGet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a14, _a16) })) || !({ let _a17 = job.heap.intrinsic_keys.callable_values; crate::collections::is_collection(&*(job.heap), _a17, 2i64) })) || !({ let _a18 = { let _a19 = job.heap.intrinsic_keys.callable_values; let _a20 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, _a19, _a20) }; let _a21 = crate::realm::Builtin::WeakMapPrototypeHas; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a18, _a21) })) {
        return false;
    }
    if (!(crate::value::is_null(unseen)) && ((!(crate::collections::is_collection(&*(job.heap), unseen, 1i64)) || !({ let _a22 = ((crate::value::id(unseen)) as i64); crate::source_vm::writable(&*(job), _a22) })) || !({ let _a23 = { let _a24 = job.heap.intrinsic_keys.descriptors.remove; crate::compiler_intrinsics::data_slot(job.heap, unseen, _a24) }; let _a25 = crate::realm::Builtin::SetPrototypeDelete; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a23, _a25) }))) {
        return false;
    }
    let ok = crate::source_vm::clean_indices(job.heap) && { let _a26 = { let _a27 = crate::value::object(crate::realm::array_prototype_row()); let _a28: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.proto_push); crate::compiler_fields::field_value(job.heap, _a27, &_a28) }; let _a29 = crate::realm::Builtin::ArrayPrototypePush; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a26, _a29) };
    if ok && !fresh
        && plain_proto_coll(&*(job.heap), active, 3i64, crate::realm::weak_set_prototype_row())
        && plain_proto_coll(&*(job.heap), borrowed, 2i64, crate::realm::weak_map_prototype_row())
        && plain_proto_coll(&*(job.heap), primitives, 0i64, crate::realm::map_prototype_row())
        && plain_proto_coll(&*(job.heap), job.heap.intrinsic_keys.callable_values, 2i64, crate::realm::weak_map_prototype_row())
        && (crate::value::is_null(unseen) || plain_proto_coll(&*(job.heap), unseen, 1i64, crate::realm::set_prototype_row()))
    {
        let set_del_ok = !crate::value::is_null(unseen) || {
            let sp = crate::value::object(crate::realm::set_prototype_row());
            let rem = job.heap.intrinsic_keys.descriptors.remove;
            let slot = crate::compiler_intrinsics::data_slot(job.heap, sp, rem);
            crate::compiler_intrinsics::builtin_slot(&*(job.heap), slot, crate::realm::Builtin::SetPrototypeDelete)
        };
        if set_del_ok
            && crate::source_vm::watch_proto(job.heap, crate::realm::weak_set_prototype_row())
            && crate::source_vm::watch_proto(job.heap, crate::realm::weak_map_prototype_row())
            && crate::source_vm::watch_proto(job.heap, crate::realm::map_prototype_row())
            && crate::source_vm::watch_proto(job.heap, crate::realm::set_prototype_row())
            && crate::source_vm::watch_proto(job.heap, crate::realm::array_prototype_row())
            && crate::source_vm::watch_proto(job.heap, crate::realm::object_prototype_row())
        {
            job.heap.resolution.export_clean_epoch = job.heap.resolution.proto_epoch;
        }
    }
    return ok;
}

pub fn add_item(plan: &mut ExportPlan, mut v: crate::value::Value, depth: i64) -> bool {
    if (((plan.cost >= plan.bound) || (depth > 48i64)) || crate::value::is_hole(v)) {
        return false;
    }
    { let _pv0 = ExportItem { value: v, depth: depth, tag: crate::value::js_hole(), token: crate::value::js_null(), a: crate::value::js_undefined(), b: crate::value::js_undefined(), start: 0i64, count: -1i64, metadata: -1i64, output: crate::value::js_hole(), }; (plan.items).push(_pv0) };
    plan.cost = (plan.cost).wrapping_add(1i64);
    return true;
}

pub fn plan_item(job: &mut crate::source_vm::Job<'_>, plan: &mut ExportPlan, p: &mut ExportItem, args: &[crate::value::Value], fresh: bool) -> bool {
    
    
    
    let mut v: crate::value::Value = p.value;
    let mut key: crate::value::Value = v;
    let mut table: crate::value::Value = args[(5i64) as usize];
    if crate::value::is_string(v) {
        p.tag = job.heap.intrinsic_keys.descriptors.string_tag;
        p.a = v;
    } else if crate::value::is_null(v) {
        p.tag = job.heap.intrinsic_keys.descriptors.nil;
    } else if crate::value::is_bool(v) {
        p.tag = job.heap.intrinsic_keys.descriptors.boolean_tag;
        p.a = v;
    } else if crate::value::is_number(v) {
        if !(plan.numbers) {
            if { let _a0 = job.heap.intrinsic_keys.descriptors.object_ctor; crate::source_vm::lexical_entry(job, _a0) }.found {
                return false;
            }
            let mut ctor: crate::value::Value = { let _a1 = job.heap.global; let _a2: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_object); crate::compiler_fields::field_value(job.heap, _a1, &_a2) };
            if (!({ let _a3 = crate::realm::Builtin::Object; crate::compiler_intrinsics::builtin_slot(&*(job.heap), ctor, _a3) }) || !({ let _a4 = { let _a5 = job.heap.intrinsic_keys.descriptors.same; crate::compiler_intrinsics::data_slot(job.heap, ctor, _a5) }; let _a6 = crate::realm::Builtin::ObjectIs; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a4, _a6) })) {
                return false;
            }
            plan.numbers = true;
        }
        p.tag = job.heap.intrinsic_keys.descriptors.number_tag;
        p.a = v;
        if ((crate::value::num(v) == 0.0f64) && ((1.0f64 / crate::value::num(v)) < 0.0f64)) {
            key = args[(6i64) as usize];
        }
    } else if export_object(job.heap, v) {
        let mut kind: i64 = crate::compiler_intrinsics::fast_class_index(job.heap, v);
        let mut code: u32 = crate::collections::entry_hash(&*(job.heap), v);
        if (({ let _a8 = ((crate::value::id(job.heap.intrinsic_keys.callable_values)) as i64); crate::collections::find_entry(&*(job.heap), _a8, v, code) } >= 0i64) || (!(fresh) && ({ let _a9 = ((crate::value::id(args[(7i64) as usize])) as i64); crate::collections::find_entry(&*(job.heap), _a9, v, code) } >= 0i64))) {
            return false;
        }
        if (kind != 20i64) {
            table = bbp_rt::idx_nobc(&(args)[..], (4i64) as usize);
        }
        if ((kind == 20i64) || (kind == 21i64)) {
            let mut keyword: bool = (kind == 20i64);
            p.tag = if keyword {
                job.heap.intrinsic_keys.keyword
            } else { job.heap.intrinsic_keys.symbol };
            let mut text: crate::value::Value = { let _a10 = if keyword {
                job.heap.intrinsic_keys.fqn
            } else { job.heap.intrinsic_keys.spelling }; crate::compiler_intrinsics::data_slot(job.heap, v, _a10) };
            p.a = { let _a11 = job.heap.intrinsic_keys.identifier; crate::compiler_intrinsics::data_slot(job.heap, v, _a11) };
            p.b = { let _a12 = job.heap.intrinsic_keys.name; crate::compiler_intrinsics::data_slot(job.heap, v, _a12) };
            if ((!(crate::value::is_string(text)) || (!(crate::value::is_string(p.a)) && !(crate::value::is_null(p.a)))) || !(crate::value::is_string(p.b))) {
                return false;
            }
        } else if ((kind == 1i64) || (kind == 28i64)) {
            if (fresh && ({ let _a13 = if (kind == 1i64) {
                job.heap.intrinsic_keys.descriptors.tail
            } else { job.heap.intrinsic_keys.array }; crate::compiler_intrinsics::data_slot(job.heap, v, _a13) } == bbp_rt::idx_nobc(&(args)[..], (0i64) as usize))) {
                return false;
            }
            if !(plan_array(job.heap, p, plan, kind)) {
                return false;
            }
        } else if ((kind == 5i64) || ((kind >= 12i64) && (kind <= 14i64))) {
            if (fresh || !({ let _a14 = args[(8i64) as usize]; plan_list(job, p, plan, _a14) })) {
                return false;
            }
        } else {
            return false;
        }
        let mut meta: crate::value::Value = { let _a15 = job.heap.intrinsic_keys.meta; crate::compiler_intrinsics::data_slot(job.heap, v, _a15) };
        if crate::value::is_hole(meta) {
            return false;
        }
        if crate::value::is_undefined(meta) {
            if !({ let _a16 = job.heap.intrinsic_keys.meta; crate::compiler_intrinsics::absent_or_null(job.heap, v, _a16) }) {
                return false;
            }
        } else if !(crate::value::is_null(meta)) {
            p.metadata = ((plan.items).len() as i64);
            if !({ let _a17 = (p.depth).wrapping_add(1i64); add_item(plan, meta, _a17) }) {
                return false;
            }
        }
        if (crate::value::is_null(meta) || crate::value::is_undefined(meta)) {
            let mut cell: crate::value::Value = { let _a18 = job.heap.intrinsic_keys.cell; crate::compiler_intrinsics::data_slot(job.heap, v, _a18) };
            if (!(crate::value::is_undefined(cell)) && (!(crate::value::is_string(cell)) || (!({ let _a19 = job.heap.intrinsic_keys.descriptors.list; crate::source_vm::same_text(&*(job.heap), cell, _a19) }) && !({ let _a20 = job.heap.intrinsic_keys.descriptors.cons; crate::source_vm::same_text(&*(job.heap), cell, _a20) })))) {
                return false;
            }
        }
    } else {
        return false;
    }
    p.token = mapped_token(&*(job.heap), table, key);
    return true;
}

pub fn export_object(h: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    if (!(crate::value::is_object(v)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(h), _a0) }.kind != 0i8)) {
        return false;
    }
    let mut brand: crate::value::Value = h.intrinsic_keys.brand_id;
    if ({ let _a1: crate::source_vm::Node = *({ let _a2 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(h), _a2) }); crate::source_vm::metadata(&_a1, &(h.extras)[..]) } == brand) {
        return true;
    }
    let (mut at, _) = crate::private::private_find(h, v, brand);
    return (at >= 0i64);
}

pub fn plan_array(h: &mut crate::source_vm::Heap, p: &mut ExportItem, plan: &mut ExportPlan, kind: i64) -> bool {
    
    
    let mut vector: bool = (kind == 1i64);
    let mut a: crate::value::Value = { let _a0 = p.value; let _a1 = if vector {
        h.intrinsic_keys.descriptors.tail
    } else { h.intrinsic_keys.array }; crate::compiler_intrinsics::data_slot(h, _a0, _a1) };
    if ((!(crate::value::is_object(a)) || ({ let _a2 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(h), _a2) }.kind != 1i8)) || crate::source_vm::initialized({ let _a3 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(h), _a3) })) {
        return false;
    }
    let mut length: i64 = (({ let _a4 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(h), _a4) }.length) as i64);
    if vector {
        let mut count: crate::value::Value = { let _a5 = p.value; let _a6 = h.intrinsic_keys.count; crate::compiler_intrinsics::data_slot(h, _a5, _a6) };
        if ((!(crate::value::is_number(count)) || (crate::value::num(count) != ((length) as f64))) || (length > 32i64)) {
            return false;
        }
        p.tag = h.intrinsic_keys.descriptors.vector;
    } else {
        if ((length > 64i64) || ((length & 1i64) != 0i64)) {
            return false;
        }
        if (!(plan.pairs) && !(clean_entries(h))) {
            return false;
        }
        plan.pairs = true;
        p.tag = h.intrinsic_keys.descriptors.map;
    }
    p.start = ((plan.items).len() as i64);
    p.count = length;
    for i in 0i64..(length) {
        if !({ let _a7 = crate::compiler_intrinsics::dense_slot(&*(h), a, i); let _a8 = (p.depth).wrapping_add(1i64); add_item(plan, _a7, _a8) }) {
            return false;
        }
    }
    plan.arrays = (plan.arrays).wrapping_add(1i64);
    return true;
}

pub fn clean_entries(h: &mut crate::source_vm::Heap) -> bool {
    if h.resolution.entries_clean_epoch == h.resolution.proto_epoch {
        return true;
    }
    let mut entries: crate::value::Value = h.intrinsic_keys.descriptors.entry;
    let mut array: crate::value::Value = crate::value::object(crate::realm::array_prototype_row());
    let mut iterator: crate::source_vm::Own = { let _a0 = ((crate::value::id(array)) as i64); let _a1 = crate::value::symbol_value(0i64); crate::source_vm::find_own(h, _a0, _a1) };
    if ((!(iterator.found) || !({ let _a2 = iterator.value; let _a3 = crate::realm::Builtin::ArrayPrototypeValues; crate::compiler_intrinsics::builtin_slot(&*(h), _a2, _a3) })) || !({ let _a4 = { let _a5 = crate::value::object(crate::realm::array_iterator_prototype_row()); let _a6 = h.intrinsic_keys.descriptors.next; crate::compiler_intrinsics::data_slot(h, _a5, _a6) }; let _a7 = crate::realm::Builtin::ArrayIteratorPrototypeNext; crate::compiler_intrinsics::builtin_slot(&*(h), _a4, _a7) })) {
        return false;
    }
    if ((!(crate::value::is_object(entries)) || ({ let _a8 = ((crate::value::id(entries)) as i64); crate::source_vm::node(&*(h), _a8) }.kind != 0i8)) || ({ let _a9 = ((crate::value::id(entries)) as i64); crate::realm::prototype(&*(h), _a9) } != crate::value::object(crate::realm::object_prototype_row()))) {
        return false;
    }
    for &key in ([h.intrinsic_keys.key, h.intrinsic_keys.descriptors.item, h.intrinsic_keys.descriptors.hash])[..].iter() {
        if ({ let _a10 = ((crate::value::id(entries)) as i64); crate::source_vm::find_own(h, _a10, key) }.found || { let _a11 = crate::realm::object_prototype_row(); crate::source_vm::find_own(h, _a11, key) }.found) {
            return false;
        }
    }
    if crate::source_vm::watch_proto(h, crate::realm::array_prototype_row())
        && crate::source_vm::watch_proto(h, crate::realm::array_iterator_prototype_row())
        && crate::source_vm::watch_proto(h, crate::realm::object_prototype_row())
        && crate::source_vm::watch_proto(h, crate::value::id(entries) as i64)
    {
        h.resolution.entries_clean_epoch = h.resolution.proto_epoch;
    }
    return true;
}

pub fn plan_list(job: &mut crate::source_vm::Job<'_>, p: &mut ExportItem, plan: &mut ExportPlan, mut literals: crate::value::Value) -> bool {
    
    
    
    if !(plan.lists) {
        if ((((({ let _a0 = job.heap.intrinsic_keys.descriptors.weak_set; crate::source_vm::lexical_entry(job, _a0) }.found || !({ let _a1 = { let _a2 = job.heap.global; let _a3 = job.heap.intrinsic_keys.descriptors.weak_set; crate::compiler_intrinsics::data_slot(job.heap, _a2, _a3) }; let _a4 = crate::realm::Builtin::WeakSet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a1, _a4) })) || !({ let _a5 = { let _a6 = crate::value::object(crate::realm::weak_set_prototype_row()); let _a7 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, _a6, _a7) }; let _a8 = crate::realm::Builtin::WeakSetPrototypeHas; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a5, _a8) })) || !({ let _a9 = { let _a10 = crate::value::object(crate::realm::weak_set_prototype_row()); let _a11 = job.heap.intrinsic_keys.add; crate::compiler_intrinsics::data_slot(job.heap, _a10, _a11) }; let _a12 = crate::realm::Builtin::WeakSetPrototypeAdd; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a9, _a12) })) || !(crate::collections::is_collection(&*(job.heap), literals, 2i64))) || !({ let _a13 = { let _a14 = job.heap.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(job.heap, literals, _a14) }; let _a15 = crate::realm::Builtin::WeakMapPrototypeHas; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a13, _a15) })) {
            return false;
        }
        plan.lists = true;
    }
    if ({ let _a16 = ((crate::value::id(literals)) as i64); let _a17 = p.value; let _a18 = { let _a19 = p.value; crate::collections::entry_hash(&*(job.heap), _a19) }; crate::collections::find_entry(&*(job.heap), _a16, _a17, _a18) } >= 0i64) {
        return false;
    }
    let mut current: crate::value::Value = p.value;
    p.tag = job.heap.intrinsic_keys.descriptors.list;
    p.start = ((plan.items).len() as i64);
    loop {
        plan.cost = (plan.cost).wrapping_add(1i64);
        if (plan.cost > plan.bound) {
            return false;
        }
        if (crate::value::is_null(current) || crate::value::is_undefined(current)) {
            break;
        }
        if !(export_object(job.heap, current)) {
            return false;
        }
        let mut kind: i64 = crate::compiler_intrinsics::fast_class_index(job.heap, current);
        if (kind == 5i64) {
            if !({ let _a21 = (p.depth).wrapping_add(1i64); plan_indexed(job.heap, current, _a21, plan) }) {
                return false;
            }
            break;
        }
        if ((kind < 12i64) || (kind > 14i64)) {
            return false;
        }
        let mut cell: crate::value::Value = { let _a22 = job.heap.intrinsic_keys.cell; crate::compiler_intrinsics::data_slot(job.heap, current, _a22) };
        if (crate::value::is_string(cell) && { let _a23 = job.heap.intrinsic_keys.descriptors.list; crate::source_vm::same_text(&*(job.heap), cell, _a23) }) {
            let mut n: crate::value::Value = { let _a24 = job.heap.intrinsic_keys.descriptors.length; crate::compiler_intrinsics::data_slot(job.heap, current, _a24) };
            if crate::value::is_hole(n) {
                return false;
            }
            if (crate::value::is_number(n) && (crate::value::num(n) == 0.0f64)) {
                break;
            }
        } else if (!(crate::value::is_string(cell)) || !({ let _a25 = job.heap.intrinsic_keys.descriptors.cons; crate::source_vm::same_text(&*(job.heap), cell, _a25) })) {
            return false;
        }
        if !({ let _a26 = { let _a27 = job.heap.intrinsic_keys.descriptors.first; crate::compiler_intrinsics::data_slot(job.heap, current, _a27) }; let _a28 = (p.depth).wrapping_add(1i64); add_item(plan, _a26, _a28) }) {
            return false;
        }
        current = { let _a29 = job.heap.intrinsic_keys.descriptors.rest; crate::compiler_intrinsics::data_slot(job.heap, current, _a29) };
    }
    p.count = (((plan.items).len() as i64)).wrapping_sub(p.start);
    plan.arrays = (plan.arrays).wrapping_add(1i64);
    return true;
}

pub fn plan_indexed(h: &mut crate::source_vm::Heap, mut view: crate::value::Value, depth: i64, plan: &mut ExportPlan) -> bool {
    
    
    let mut arr: crate::value::Value = { let _a0 = h.intrinsic_keys.array; crate::compiler_intrinsics::data_slot(h, view, _a0) };
    let mut i: i64 = crate::source_vm::number_index({ let _a1 = h.intrinsic_keys.cells.i; crate::compiler_intrinsics::data_slot(h, view, _a1) });
    if ((((((i < 0i64) || !(crate::value::is_object(arr))) || ({ let _a2 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(h), _a2) }.kind != 1i8)) || crate::source_vm::initialized({ let _a3 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(h), _a3) })) || !(crate::value::is_undefined({ let _a4 = h.intrinsic_keys.cells.vec; crate::compiler_intrinsics::data_slot(h, view, _a4) }))) || !(crate::value::is_undefined({ let _a5 = h.intrinsic_keys.cell; crate::compiler_intrinsics::data_slot(h, view, _a5) }))) {
        return false;
    }
    let mut n: i64 = (({ let _a6 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(h), _a6) }.length) as i64);
    if (i >= n) {
        return true;
    }
    let mut name: crate::value::Value = { let _a7 = h.intrinsic_keys.cells.view; crate::compiler_intrinsics::data_slot(h, view, _a7) };
    if (((i).wrapping_add(1i64) < n) && ((((!(crate::value::is_string(name)) || { let _a8 = h.intrinsic_keys.cells.chunked; crate::source_vm::same_text(&*(h), name, _a8) }) || crate::value::is_hole({ let _a9 = h.intrinsic_keys.cells.indexed; crate::compiler_intrinsics::data_slot(h, view, _a9) })) || ({ let _a10 = h.intrinsic_keys.cells.cell; crate::compiler_intrinsics::data_slot(h, view, _a10) } != h.intrinsic_keys.cells.indexed_seq)) || !(ordinary_views(h)))) {
        return false;
    }
    if ((n).wrapping_sub(i) > ((plan.bound).wrapping_sub(plan.cost) / 2i64)) {
        return false;
    }
    plan.cost = (plan.cost).wrapping_add((n).wrapping_sub(i));
    for j in (i)..(n) {
        if !({ let _a11 = crate::compiler_intrinsics::dense_slot(&*(h), arr, j); add_item(plan, _a11, depth) }) {
            return false;
        }
    }
    return true;
}

pub fn ordinary_views(h: &mut crate::source_vm::Heap) -> bool {
    
    
    let mut proto: crate::value::Value = h.intrinsic_keys.cells.indexed_class;
    return (((((crate::compiler_intrinsics::can_stamp(h) && ({ let _a0 = h.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(h, proto, _a0) } == crate::value::number(5.0f64))) && ({ let _a1 = h.intrinsic_keys.cells.cell; crate::compiler_intrinsics::data_slot(h, proto, _a1) } == h.intrinsic_keys.cells.indexed_seq)) && crate::value::is_undefined({ let _a2 = h.intrinsic_keys.cells.vec; crate::compiler_intrinsics::data_slot(h, proto, _a2) })) && crate::value::is_undefined({ let _a3 = h.intrinsic_keys.cell; crate::compiler_intrinsics::data_slot(h, proto, _a3) })) && { let _a4 = h.intrinsic_keys.cells.indexed_seq; let _a5: [crate::value::Value; 4] = [h.intrinsic_keys.array, h.intrinsic_keys.cells.i, h.intrinsic_keys.cells.indexed, h.intrinsic_keys.cells.view]; crate::compiler_chunks::chunk_prototype(h, _a4, proto, &_a5[..]) });
}

pub fn mapped_token(h: &crate::source_vm::Heap, mut table: crate::value::Value, mut key: crate::value::Value) -> crate::value::Value {
    let mut p: i64 = { let _a0 = ((crate::value::id(table)) as i64); let _a1 = crate::collections::entry_hash(h, key); crate::collections::find_entry(h, _a0, key, _a1) };
    if (p < 0i64) {
        return crate::value::js_null();
    }
    let map: crate::source_vm::Node = *({ let _a2 = ((crate::value::id(table)) as i64); crate::source_vm::node(h, _a2) });
    let mut token: crate::value::Value = { let _a3 = ((((map.start) as i64)).wrapping_add((p).wrapping_mul(crate::collections::entry_stride(((map.length) as i64))))).wrapping_add(1i64); crate::source_vm::slot(h, _a3) };
    return if crate::value::is_undefined(token) {
        crate::value::js_null()
    } else { token };
}

pub fn emit_descriptors(h: &mut crate::source_vm::Heap, plan: &mut ExportPlan, mut unseen: crate::value::Value, roots: &[i64]) -> crate::value::Value {
    let mut i: i64 = ((plan.items).len() as i64);
    let mut items: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        let row: ExportItem = plan.items[(i) as usize];
        let mut metadata: crate::value::Value = if (row.metadata < 0i64) {
            crate::value::js_null()
        } else { plan.items[(row.metadata) as usize].output };
        let mut a: crate::value::Value = row.a;
        if (row.count >= 0i64) {
            (items).clear();
            for j in 0i64..(row.count) {
                { let _pv0 = plan.items[((row.start).wrapping_add(j)) as usize].output; (items).push(_pv0) };
            }
            a = crate::regexp_object::new_array(h, &(items)[..]);
            if (h.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
        }
        plan.items[(i) as usize].output = if ((i == 0i64) && crate::value::is_hole(row.value)) {
            a
        } else { { let _a1: [crate::value::Value; 5] = [row.tag, row.token, metadata, a, row.b]; crate::regexp_object::new_array(h, &_a1[..]) } };
        if (h.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    let mut result: crate::value::Value = crate::value::js_undefined();
    if (((roots).len() as i64) == 0i64) {
        result = { let _a2: [crate::value::Value; 2] = [plan.items[(0i64) as usize].output, crate::value::number(((plan.cost) as f64))]; crate::regexp_object::new_array(h, &_a2[..]) };
    } else {
        (items).clear();
        for &index in (roots)[..].iter() {
            { let _pv3 = plan.items[(index) as usize].output; (items).push(_pv3) };
        }
        result = crate::regexp_object::new_array(h, &(items)[..]);
    }
    if ((h.fault == crate::source_vm::Fault::None) && crate::value::is_object(unseen)) {
        for &row in (plan.items)[..].iter() {
            let mut v: crate::value::Value = row.value;
            if !(crate::value::is_object(v)) {
                continue;
            }
            let mut p: i64 = { let _a4 = ((crate::value::id(unseen)) as i64); let _a5 = crate::collections::entry_hash(&*(h), v); crate::collections::find_entry(&*(h), _a4, v, _a5) };
            if (p >= 0i64) {
                { let _a6 = ((crate::value::id(unseen)) as i64); crate::collections::remove_entry(h, _a6, p) };
            }
        }
    }
    return result;
}

pub fn encode_descriptors(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value], pairs: bool) -> crate::value::Value {
    let allow_direct = !pairs && job.heap.direct_export_enabled;
    if allow_direct {
        job.heap.direct_export_enabled = false;
    }
    if (((((((args).len() as i64) != 9i64) || !(crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize)))) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)))) || !(export_ready(job, args, false))) {
        return crate::value::js_undefined();
    }
    
    let mut plan: ExportPlan = ExportPlan { cost: 0i64, arrays: 0i64, bound: 2048i64, numbers: false, pairs: false, lists: false, items: bbp_rt::ArenaVec::new(), };
    let mut i: i64 = 0i64;
    if pairs {
        if !({ let _a0 = args[(0i64) as usize]; plan_pairs(job.heap, &mut plan, _a0) }) {
            return crate::value::js_undefined();
        }
        i = 1i64;
    } else if !({ let _a1 = args[(0i64) as usize]; add_item(&mut plan, _a1, 0i64) }) {
        return crate::value::js_undefined();
    }
    while (i < ((plan.items).len() as i64)) {
        let mut p: ExportItem = bbp_rt::idx_nobc(&(plan.items)[..], (i) as usize);
        if (((((((p.depth) as f64) > crate::value::num(args[(2i64) as usize])) || !(plan_item(job, &mut plan, &mut p, args, false))) || (((plan.cost) as f64) > crate::value::num(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) || (((((job.frames).len() as i64)).wrapping_add((4i64).wrapping_mul(p.depth))).wrapping_add(16i64) >= job.heap.limits.frames)) || ((((((job.locals).len() as i64)).wrapping_add(((job.operands).len() as i64))).wrapping_add((128i64).wrapping_mul(p.depth))).wrapping_add(1024i64) >= job.heap.limits.stack)) {
            return crate::value::js_undefined();
        }
        plan.items[(i) as usize] = p;
        i = (i).wrapping_add(1i64);
    }
    if (((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a2 = ((((plan.items).len() as i64)).wrapping_add(plan.arrays)).wrapping_add(1i64); crate::source_vm::nodes_fit(&*(job.heap), _a2) })) || !({ let _a3 = ((6i64).wrapping_mul(((plan.items).len() as i64))).wrapping_add(2i64); crate::source_vm::values_fit(&*(job.heap), _a3) })) {
        return crate::value::js_undefined();
    }
    if allow_direct
        && crate::value::is_null(args[3])
        && crate::source_vm::node(&*(job.heap), crate::value::id(args[7]) as i64).count == 0u32
        && crate::source_vm::nodes_fit(&*(job.heap), 16i64)
        && crate::source_vm::values_fit(&*(job.heap), 32i64)
    {
        let cost = plan.cost;
        let pair: [crate::value::Value; 2] = [crate::value::js_null(), crate::value::number(cost as f64)];
        let res = crate::regexp_object::new_array(job.heap, &pair[..]);
        if job.heap.fault != crate::source_vm::Fault::None {
            return crate::value::js_undefined();
        }
        job.heap.direct_export_plan = plan;
        job.heap.direct_export_valid = true;
        return res;
    }
    return { let _a4 = args[(3i64) as usize]; emit_descriptors(job.heap, &mut plan, _a4, &[]) };
}

pub fn plan_pairs(h: &mut crate::source_vm::Heap, plan: &mut ExportPlan, mut entries: crate::value::Value) -> bool {
    
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(entries)) as i64); crate::source_vm::node(&*(h), _a0) });
    if ((((((((n.kind != 1i8) || crate::source_vm::initialized(&n)) || !(crate::source_vm::implicit_parent(&n))) || (n.length == 0u32)) || (n.length > n.count)) || (n.length > 4096u32)) || { let _a1 = ((crate::value::id(entries)) as i64); let _a2 = crate::value::symbol_value(0i64); crate::source_vm::find_own(h, _a1, _a2) }.found) || !(crate::compiler_dispatch::plain_spread(h, true))) {
        return false;
    }
    plan.bound = 8192i64;
    { let _pv3 = ExportItem { value: crate::value::js_hole(), depth: 0i64, tag: crate::value::js_hole(), token: crate::value::js_null(), a: crate::value::js_undefined(), b: crate::value::js_undefined(), start: 1i64, count: (((2u32).wrapping_mul(n.length)) as i64), metadata: -1i64, output: crate::value::js_hole(), }; (plan.items).push(_pv3) };
    plan.arrays = (plan.arrays).wrapping_add(1i64);
    for i in 0u32..(n.length) {
        let mut e: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), entries, ((i) as i64));
        if (((!(crate::value::is_object(e)) || ({ let _a4 = ((crate::value::id(e)) as i64); crate::source_vm::node(&*(h), _a4) }.kind != 0i8)) || !({ let _a5 = { let _a6 = h.intrinsic_keys.key; crate::compiler_intrinsics::data_slot(h, e, _a6) }; add_item(plan, _a5, 1i64) })) || !({ let _a7 = { let _a8 = h.intrinsic_keys.descriptors.item; crate::compiler_intrinsics::data_slot(h, e, _a8) }; add_item(plan, _a7, 1i64) })) {
            return false;
        }
    }
    return true;
}



pub fn descriptor_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> DescriptorKeys {
    return DescriptorKeys { nil: crate::source_vm::key_named(h, b"nil" as &[u8]), boolean_tag: crate::source_vm::key_named(h, b"bool" as &[u8]), number_tag: crate::source_vm::key_named(h, b"number" as &[u8]), string_tag: crate::source_vm::key_named(h, b"string" as &[u8]), vector: crate::source_vm::key_named(h, b"vector" as &[u8]), list: crate::source_vm::key_named(h, b"list" as &[u8]), cons: crate::source_vm::key_named(h, b"cons" as &[u8]), map: crate::source_vm::key_named(h, b"map" as &[u8]), tail: crate::source_vm::key_named(h, b"tail$LKEY" as &[u8]), first: crate::source_vm::key_named(h, b"first$LKEY" as &[u8]), rest: crate::source_vm::key_named(h, b"rest$LKEY" as &[u8]), length: crate::source_vm::key_named(h, b"count$LKEY" as &[u8]), push: crate::source_vm::key_named(h, b"push" as &[u8]), remove: crate::source_vm::key_named(h, b"delete" as &[u8]), next: crate::source_vm::key_named(h, b"next" as &[u8]), object_ctor: crate::source_vm::key_named(h, b"Object" as &[u8]), same: crate::source_vm::key_named(h, b"is" as &[u8]), active: crate::source_vm::key_named(h, b"active" as &[u8]), peak: crate::source_vm::key_named(h, b"peak" as &[u8]), maximum: crate::source_vm::key_named(h, b"max" as &[u8]), filter: crate::source_vm::key_named(h, b"filter" as &[u8]), weak_set: crate::source_vm::key_named(h, b"WeakSet" as &[u8]), entry: crate::compiler_intrinsics::binding(h, t, b"entryPrototype" as &[u8]), item: crate::source_vm::key_named(h, b"value" as &[u8]), hash: crate::source_vm::key_named(h, b"h" as &[u8]), };
}
