// Emitted from crates/big-boy-pants-js/src/compiler_registry.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct RegistryKeys {
    pub names: crate::value::Value,
    pub reg: crate::value::Value,
    pub demand: crate::value::Value,
    pub ctor: crate::value::Value,
    pub array: crate::value::Value,
    pub is_array: crate::value::Value,
    pub object_type: crate::value::Value,
    pub at: crate::value::Value,
    pub unit: crate::value::Value,
    pub bundle: crate::value::Value,
    pub once: crate::value::Value,
    pub state: crate::value::Value,
    pub ready: crate::value::Value,
    pub root_proxy: crate::value::Value,
    pub overlay: crate::value::Value,
    pub products: crate::value::Value,
    pub group: crate::value::Value,
    pub order: crate::value::Value,
    pub frontier: crate::value::Value,
    pub cursor: crate::value::Value,
    pub reads: crate::value::Value,
    pub epoch: crate::value::Value,
    pub result: crate::value::Value,
}
unsafe impl bbp_rt::Pod for RegistryKeys {}
impl Default for RegistryKeys {
    fn default() -> Self {
        Self {
            names: crate::value::js_hole(),
            reg: crate::value::js_hole(),
            demand: crate::value::js_hole(),
            ctor: crate::value::js_hole(),
            array: crate::value::js_hole(),
            is_array: crate::value::js_hole(),
            object_type: crate::value::js_hole(),
            at: crate::value::js_hole(),
            unit: crate::value::js_hole(),
            bundle: crate::value::js_hole(),
            once: crate::value::js_hole(),
            state: crate::value::js_hole(),
            ready: crate::value::js_hole(),
            root_proxy: crate::value::js_hole(),
            overlay: crate::value::js_hole(),
            products: crate::value::js_hole(),
            group: crate::value::js_hole(),
            order: crate::value::js_hole(),
            frontier: crate::value::js_hole(),
            cursor: crate::value::js_hole(),
            reads: crate::value::js_hole(),
            epoch: crate::value::js_hole(),
            result: crate::value::js_hole(),
        }
    }
}

pub fn root_proxy_value(job: &mut crate::source_vm::Job<'_>, mut proxy: crate::value::Value, mut name: crate::value::Value) -> crate::value::Value {
    
    
    
    if ((((!(crate::value::is_string(name)) || !(crate::value::is_object(job.heap.intrinsic_keys.table))) || (job.heap.fault != crate::source_vm::Fault::None)) || ((((job.frames).len() as i64)).wrapping_add(16i64) >= job.heap.limits.frames)) || (((((job.locals).len() as i64)).wrapping_add(((job.operands).len() as i64))).wrapping_add(1024i64) >= job.heap.limits.stack)) {
        return crate::value::js_hole();
    }
    if crate::source_vm::initialized({ let _a0 = ((crate::value::id(proxy)) as i64); crate::source_vm::node(&*(job.heap), _a0) }) {
        return crate::value::js_hole();
    }
    if (((job.heap.root_sites).len() as i64) == 512i64) {
        let mut kw: u32 = crate::value::sid(name);
        let site: crate::source_vm::RootSite = job.heap.root_sites[(((kw ^ (kw).wrapping_shr((9i64) as u32)) & 511u32)) as usize];
        if (((site.epoch == job.heap.resolution.root_epoch) && (site.key == kw)) && (site.proxy == crate::value::id(proxy))) {
            let mut view: crate::value::Value = crate::value::object(((site.view) as i64));
            
            if ({ let _a1 = job.heap.resolution.root_view.overlay; let _a2 = job.heap.intrinsic_keys.registry.overlay; view_slot(job.heap, view, _a1, _a2) } == crate::value::boolean(false)) {
                let mut cursor: crate::value::Value = { let _a3 = job.heap.resolution.root_view.cursor; let _a4 = job.heap.intrinsic_keys.registry.cursor; view_slot(job.heap, view, _a3, _a4) };
                if (crate::value::is_number(cursor) && (site.synced >= crate::value::num(cursor))) {
                    let mut ok: bool = true;
                    if (site.frontier_min >= 0.0f64) {
                        let mut frontier: crate::value::Value = { let _a5 = job.heap.resolution.root_view.frontier; let _a6 = job.heap.intrinsic_keys.registry.frontier; view_slot(job.heap, view, _a5, _a6) };
                        if (!(crate::value::is_number(frontier)) || !((site.frontier_min <= crate::value::num(frontier)))) {
                            ok = false;
                        }
                    }
                    let mut reads: crate::value::Value = { let _a7 = job.heap.resolution.root_view.reads; let _a8 = job.heap.intrinsic_keys.registry.reads; view_slot(job.heap, view, _a7, _a8) };
                    let mut epoch: crate::value::Value = { let _a9 = job.heap.resolution.root_view.epoch; let _a10 = job.heap.intrinsic_keys.registry.epoch; view_slot(job.heap, view, _a9, _a10) };
                    if (crate::value::is_hole(reads) || crate::value::is_hole(epoch)) {
                        ok = false;
                    }
                    if (((site.unit >= 0i32) && !(crate::value::is_null(reads))) && (!(crate::value::is_number(epoch)) || ({ let _a11 = crate::value::object(((site.tables4) as i64)); let _a12 = ((site.unit) as i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), _a11, _a12) } != epoch))) {
                        ok = false;
                    }
                    if ok {
                        return site.value;
                    }
                }
            }
        }
    }
    let mut roots: crate::value::Value = { let _a13 = job.heap.intrinsic_keys.table; let _a14: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.root_proxy); crate::compiler_fields::field_value(job.heap, _a13, &_a14) };
    if (crate::compiler_intrinsics::dense_slot(&*(job.heap), roots, 0i64) != proxy) {
        return crate::value::js_hole();
    }
    let mut target: crate::value::Value = { let _a15 = ((crate::value::id(proxy)) as i64); crate::source_vm::node(&*(job.heap), _a15) }.value;
    if ((!(crate::value::is_object(target)) || ({ let _a16 = ((crate::value::id(target)) as i64); crate::source_vm::node(&*(job.heap), _a16) }.kind != 0i8)) || (crate::source_vm::key_count({ let _a17 = ((crate::value::id(target)) as i64); crate::source_vm::node(&*(job.heap), _a17) }) != 0u32)) {
        return crate::value::js_hole();
    }
    let mut handler: crate::value::Value = { let _a18 = ((crate::value::id(proxy)) as i64); crate::source_vm::node(&*(job.heap), _a18) }.namespace_value;
    if ((!(crate::value::is_object(handler)) || ({ let _a19 = ((crate::value::id(handler)) as i64); crate::source_vm::node(&*(job.heap), _a19) }.kind != 0i8)) || ({ let _a20 = job.heap.intrinsic_keys.get; crate::compiler_intrinsics::data_slot(job.heap, handler, _a20) } != crate::compiler_intrinsics::dense_slot(&*(job.heap), roots, 1i64))) {
        return crate::value::js_hole();
    }
    let mut view: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), roots, 3i64);
    if (!(crate::value::is_object(view)) || ({ let _a21 = job.heap.intrinsic_keys.registry.overlay; crate::compiler_intrinsics::data_slot(job.heap, view, _a21) } != crate::value::boolean(false))) {
        return crate::value::js_hole();
    }
    let mut watched_proxy: bool = (((({ let _a22 = ((crate::value::id(job.heap.intrinsic_keys.table)) as i64); crate::source_vm::watch_proto(job.heap, _a22) } && { let _a23 = ((crate::value::id(roots)) as i64); crate::source_vm::watch_proto(job.heap, _a23) }) && { let _a24 = ((crate::value::id(proxy)) as i64); crate::source_vm::watch_proto(job.heap, _a24) }) && { let _a25 = ((crate::value::id(target)) as i64); crate::source_vm::watch_proto(job.heap, _a25) }) && { let _a26 = ((crate::value::id(handler)) as i64); crate::source_vm::watch_proto(job.heap, _a26) });
    let mut args: [crate::value::Value; 5] = [crate::compiler_intrinsics::dense_slot(&*(job.heap), roots, 2i64), name, { let _a27 = job.heap.intrinsic_keys.registry.cursor; crate::compiler_intrinsics::data_slot(job.heap, view, _a27) }, { let _a28 = job.heap.intrinsic_keys.registry.reads; crate::compiler_intrinsics::data_slot(job.heap, view, _a28) }, { let _a29 = job.heap.intrinsic_keys.registry.epoch; crate::compiler_intrinsics::data_slot(job.heap, view, _a29) }];
    if (crate::value::is_hole(bbp_rt::idx_nobc(&(args)[..], (3i64) as usize)) || crate::value::is_hole(bbp_rt::idx_nobc(&(args)[..], (4i64) as usize))) {
        return crate::value::js_hole();
    }
    return { let _a30 = if watched_proxy {
        crate::value::id(proxy)
    } else { crate::value::no_row() }; ready_root(job.heap, &(args)[..], view, _a30) };
}

#[inline(always)]
pub fn view_slot(h: &mut crate::source_vm::Heap, mut view: crate::value::Value, slot_idx: i32, mut fallback: crate::value::Value) -> crate::value::Value {
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(view)) as i64); crate::source_vm::node(&*(h), _a0) });
    if (((slot_idx >= 0i32) && !(crate::source_vm::initialized(&n))) && (crate::source_vm::shape_id(&n) == h.resolution.root_view.shape)) {
        let mut v: crate::value::Value = crate::source_vm::shaped_value(&*(h), &n, ((slot_idx) as i64));
        return if crate::value::is_accessor(v) {
            crate::value::js_hole()
        } else { v };
    }
    return crate::compiler_intrinsics::data_slot(h, view, fallback);
}

pub fn ready_root(h: &mut crate::source_vm::Heap, args: &[crate::value::Value], mut view: crate::value::Value, proxy_row: u32) -> crate::value::Value {
    
    
    if (((((args).len() as i64) != 5i64) || !(crate::value::is_string(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)))) {
        return crate::value::js_hole();
    }
    let mut tables: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut name: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize);
    let mut kw: u32 = crate::value::sid(name);
    let mut idx: u32 = ((kw ^ (kw).wrapping_shr((9i64) as u32)) & 511u32);
    if (((!(crate::value::is_object(view)) && (((h.root_sites).len() as i64) == 512i64)) && (h.fault == crate::source_vm::Fault::None)) && crate::value::is_object(tables)) {
        let site: crate::source_vm::RootSite = h.root_sites[(idx) as usize];
        if ((((((site.epoch == h.resolution.root_epoch) && (site.key == kw)) && (site.proxy == crate::value::no_row())) && (site.view == crate::value::id(tables))) && (site.synced >= crate::value::num(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)))) && ((crate::value::is_null(bbp_rt::idx_nobc(&(args)[..], (3i64) as usize)) || (site.unit < 0i32)) || (crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (4i64) as usize)) && ({ let _a0 = crate::value::object(((site.tables4) as i64)); let _a1 = ((site.unit) as i64); crate::compiler_intrinsics::dense_slot(&*(h), _a0, _a1) } == bbp_rt::idx_nobc(&(args)[..], (4i64) as usize))))) {
            return site.value;
        }
    }
    let mut overlays: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), tables, 1i64);
    let mut installing: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), tables, 2i64);
    if (!(crate::collections::is_collection(&*(h), overlays, 0i64)) || !({ let _a2 = { let _a3 = h.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(h, overlays, _a3) }; let _a4 = crate::realm::Builtin::MapPrototypeHas; crate::compiler_intrinsics::builtin_slot(&*(h), _a2, _a4) })) {
        return crate::value::js_hole();
    }
    if ({ let _a5 = ((crate::value::id(overlays)) as i64); let _a6 = crate::collections::entry_hash(&*(h), name); crate::collections::find_entry(&*(h), _a5, name, _a6) } >= 0i64) {
        return if crate::value::is_object(view) {
            crate::compiler_intrinsics::cached_mapping(h, overlays, name)
        } else { crate::value::js_hole() };
    }
    if (((!(crate::value::is_object(installing)) || ({ let _a7 = ((crate::value::id(installing)) as i64); crate::source_vm::node(&*(h), _a7) }.kind != 1i8)) || ({ let _a8 = ((crate::value::id(installing)) as i64); crate::source_vm::node(&*(h), _a8) }.length != 0u32)) || !({ let _a9 = { let _a10 = h.intrinsic_keys.registry.at; crate::compiler_intrinsics::data_slot(h, installing, _a10) }; let _a11 = crate::realm::Builtin::ArrayPrototypeAt; crate::compiler_intrinsics::builtin_slot(&*(h), _a9, _a11) })) {
        return crate::value::js_hole();
    }
    let mut synced_map: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), tables, 3i64);
    let mut synced: crate::value::Value = crate::compiler_intrinsics::cached_mapping(h, synced_map, name);
    if (!(crate::value::is_number(synced)) || !((crate::value::num(synced) >= crate::value::num(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize))))) {
        return crate::value::js_hole();
    }
    let mut rows_map: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), tables, 0i64);
    let mut row: crate::value::Value = crate::compiler_intrinsics::cached_mapping(h, rows_map, name);
    if (!(crate::value::is_object(row)) || ({ let _a12 = ((crate::value::id(row)) as i64); crate::source_vm::node(&*(h), _a12) }.kind != 0i8)) {
        return crate::value::js_hole();
    }
    let mut bundle: crate::value::Value = { let _a13 = h.intrinsic_keys.registry.bundle; crate::compiler_intrinsics::data_slot(h, row, _a13) };
    if crate::value::is_hole(bundle) {
        return crate::value::js_hole();
    }
    let mut owner: crate::value::Value = row;
    let mut frontier_min: f64 = -1.0f64;
    if crate::source_vm::truthy(&*(h), bundle) {
        if ((!(crate::value::is_object(view)) || !(crate::value::is_object(bundle))) || ({ let _a14 = h.intrinsic_keys.registry.unit; crate::compiler_intrinsics::data_slot(h, row, _a14) } != crate::value::number(-1.0f64))) {
            return crate::value::js_hole();
        }
        if !({ let _a15 = { let _a16 = h.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(h, rows_map, _a16) }; let _a17 = crate::realm::Builtin::MapPrototypeHas; crate::compiler_intrinsics::builtin_slot(&*(h), _a15, _a17) }) {
            return crate::value::js_hole();
        }
        let mut group: crate::value::Value = { let _a18 = h.intrinsic_keys.registry.group; crate::compiler_intrinsics::data_slot(h, bundle, _a18) };
        if crate::value::is_hole(group) {
            return crate::value::js_hole();
        }
        if (group != crate::value::boolean(true)) {
            let mut order: crate::value::Value = { let _a19 = h.intrinsic_keys.registry.order; crate::compiler_intrinsics::data_slot(h, bundle, _a19) };
            let mut frontier: crate::value::Value = { let _a20 = h.intrinsic_keys.registry.frontier; crate::compiler_intrinsics::data_slot(h, view, _a20) };
            if ((!(crate::value::is_number(order)) || !(crate::value::is_number(frontier))) || !((crate::value::num(order) <= crate::value::num(frontier)))) {
                return crate::value::js_hole();
            }
            if (crate::value::num(order) < 0.0f64) {
                return crate::value::js_hole();
            }
            frontier_min = crate::value::num(order);
        }
        owner = bundle;
    } else {
        let mut previous: crate::value::Value = { let _a21 = h.intrinsic_keys.registry.once; crate::compiler_intrinsics::data_slot(h, row, _a21) };
        if (crate::value::is_hole(previous) || crate::source_vm::truthy(&*(h), previous)) {
            return crate::value::js_hole();
        }
    }
    let mut unit: crate::value::Value = { let _a22 = h.intrinsic_keys.registry.unit; crate::compiler_intrinsics::data_slot(h, owner, _a22) };
    if !(crate::value::is_number(unit)) {
        return crate::value::js_hole();
    }
    let mut state: crate::value::Value = { let _a23 = h.intrinsic_keys.registry.state; crate::compiler_intrinsics::data_slot(h, owner, _a23) };
    if (!(crate::value::is_string(state)) || !({ let _a24 = h.intrinsic_keys.registry.ready; crate::source_vm::same_text(&*(h), state, _a24) })) {
        return crate::value::js_hole();
    }
    let mut tables4: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), tables, 4i64);
    let mut unit_i: i32 = -1i32;
    let mut cacheable_unit: bool = true;
    if (crate::value::num(unit) >= 0.0f64) {
        let mut u: i64 = crate::source_vm::number_index(unit);
        if !(crate::value::is_null(bbp_rt::idx_nobc(&(args)[..], (3i64) as usize))) {
            if (((u < 0i64) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (4i64) as usize)))) || (crate::compiler_intrinsics::dense_slot(&*(h), tables4, u) != bbp_rt::idx_nobc(&(args)[..], (4i64) as usize))) {
                return crate::value::js_hole();
            }
        }
        if ((u >= 0i64) && (u < 2147483647i64)) {
            unit_i = ((u) as i32);
        } else {
            cacheable_unit = false;
        }
    }
    let mut result: crate::value::Value = row;
    let mut products: crate::value::Value = crate::value::js_hole();
    if crate::value::is_object(view) {
        if (owner == row) {
            result = { let _a25 = h.intrinsic_keys.registry.result; crate::compiler_intrinsics::data_slot(h, row, _a25) };
        } else {
            products = { let _a26 = h.intrinsic_keys.registry.products; crate::compiler_intrinsics::data_slot(h, bundle, _a26) };
            if (!(crate::collections::is_collection(&*(h), products, 0i64)) || !({ let _a27 = { let _a28 = h.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(h, products, _a28) }; let _a29 = crate::realm::Builtin::MapPrototypeHas; crate::compiler_intrinsics::builtin_slot(&*(h), _a27, _a29) })) {
                return crate::value::js_hole();
            }
            result = crate::compiler_intrinsics::cached_mapping(h, products, name);
        }
        if crate::value::is_hole(result) {
            return crate::value::js_hole();
        }
    }
    if ((((((((((((((cacheable_unit && (((h.root_sites).len() as i64) == 512i64)) && crate::compiler_intrinsics::compiler_watches_fit(&*(h))) && (h.fault == crate::source_vm::Fault::None)) && crate::value::is_object(tables4)) && { let _a30 = ((crate::value::id(tables)) as i64); crate::source_vm::watch_proto(h, _a30) }) && { let _a31 = ((crate::value::id(overlays)) as i64); crate::source_vm::watch_proto(h, _a31) }) && { let _a32 = ((crate::value::id(installing)) as i64); crate::source_vm::watch_proto(h, _a32) }) && { let _a33 = ((crate::value::id(synced_map)) as i64); crate::source_vm::watch_proto(h, _a33) }) && { let _a34 = ((crate::value::id(rows_map)) as i64); crate::source_vm::watch_proto(h, _a34) }) && { let _a35 = ((crate::value::id(row)) as i64); crate::source_vm::watch_proto(h, _a35) }) && { let _a36 = ((crate::value::id(owner)) as i64); crate::source_vm::watch_proto(h, _a36) }) && { let _a37 = crate::realm::map_prototype_row(); crate::source_vm::watch_proto(h, _a37) }) && { let _a38 = crate::realm::array_prototype_row(); crate::source_vm::watch_proto(h, _a38) }) && (!(crate::value::is_object(products)) || { let _a39 = ((crate::value::id(products)) as i64); crate::source_vm::watch_proto(h, _a39) })) {
        if (crate::value::is_object(view) && (proxy_row != crate::value::no_row())) {
            cache_root_view(h, view);
            { let _ix40 = (idx) as usize; let _rhs41 = crate::source_vm::RootSite { value: result, synced: crate::value::num(synced), frontier_min: frontier_min, epoch: h.resolution.root_epoch, proxy: proxy_row, key: kw, tables4: crate::value::id(tables4), view: crate::value::id(view), unit: unit_i, }; h.root_sites[_ix40] = _rhs41; }
        } else if !(crate::value::is_object(view)) {
            { let _ix42 = (idx) as usize; let _rhs43 = crate::source_vm::RootSite { value: result, synced: crate::value::num(synced), frontier_min: -1.0f64, epoch: h.resolution.root_epoch, proxy: crate::value::no_row(), key: kw, tables4: crate::value::id(tables4), view: crate::value::id(tables), unit: unit_i, }; h.root_sites[_ix42] = _rhs43; }
        }
    }
    return result;
}

pub fn cache_root_view(h: &mut crate::source_vm::Heap, mut view: crate::value::Value) {
    if !(crate::value::is_object(view)) {
        return;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(view)) as i64); crate::source_vm::node(&*(h), _a0) });
    if ((((n.kind != 0i8) || crate::source_vm::initialized(&n)) || (crate::source_vm::shape_id(&n) == 0u32)) || (crate::source_vm::shape_id(&n) == h.resolution.root_view.shape)) {
        return;
    }
    
    let mut f_ov: crate::source_vm::Own = { let _a1 = ((crate::value::id(view)) as i64); let _a2 = h.intrinsic_keys.registry.overlay; crate::source_vm::find_own(h, _a1, _a2) };
    let mut f_cu: crate::source_vm::Own = { let _a3 = ((crate::value::id(view)) as i64); let _a4 = h.intrinsic_keys.registry.cursor; crate::source_vm::find_own(h, _a3, _a4) };
    let mut f_fr: crate::source_vm::Own = { let _a5 = ((crate::value::id(view)) as i64); let _a6 = h.intrinsic_keys.registry.frontier; crate::source_vm::find_own(h, _a5, _a6) };
    let mut f_rd: crate::source_vm::Own = { let _a7 = ((crate::value::id(view)) as i64); let _a8 = h.intrinsic_keys.registry.reads; crate::source_vm::find_own(h, _a7, _a8) };
    let mut f_ep: crate::source_vm::Own = { let _a9 = ((crate::value::id(view)) as i64); let _a10 = h.intrinsic_keys.registry.epoch; crate::source_vm::find_own(h, _a9, _a10) };
    if ((((f_ov.found && f_cu.found) && f_fr.found) && f_rd.found) && f_ep.found) {
        h.resolution.root_view = crate::source_vm::RootView { shape: crate::source_vm::shape_id(&n), overlay: ((f_ov.index) as i32), cursor: ((f_cu.index) as i32), frontier: ((f_fr.index) as i32), reads: ((f_rd.index) as i32), epoch: ((f_ep.index) as i32), };
    }
}

#[inline(always)]
pub fn completion_ready(h: &crate::source_vm::Heap) -> bool {
    return ((((((((((h.name_sites).len() as i64) == 128i64) && (h.fault == crate::source_vm::Fault::None)) && crate::source_vm::unlimited_application(h)) && crate::compiler_intrinsics::compiler_watches_fit(h)) && (((h.proto_sites).len() as i64) == 8192i64)) && (((h.lexical_misses).len() as i64) == 64i64)) && (((h.shape_sites_cache).len() as i64) == 4096i64)) && (((h.dictionary_sites).len() as i64) == 4096i64));
}

pub fn repeated_demand(job: &mut crate::source_vm::Job<'_>, mut protocol: crate::value::Value, mut receiver: crate::value::Value, gate: u32) -> bool {
    
    if ((job.heap.resolution.completed_end == 0i64) || !(completion_ready(&*(job.heap)))) {
        return false;
    }
    let mut key: crate::source_vm::CompletedDemandSite = crate::source_vm::CompletedDemandSite { epoch: 0u32, protocol: crate::value::sid(protocol), gate: 0u32, shape: 0u32, parent: 4294967295u32, primitive: 4294967295u32, };
    let mut i: i64 = completion_index(&*(job.heap), receiver, &mut key);
    if (i < 0i64) {
        return false;
    }
    let hit: &mut crate::source_vm::CompletedDemandSite = &mut job.heap.name_sites[(i) as usize].done;
    return (((((((hit.epoch == job.heap.resolution.completed_epoch) && (hit.protocol == key.protocol)) && (hit.gate == gate)) && (hit.parent == key.parent)) && (hit.shape == key.shape)) && (hit.primitive == key.primitive)) && !({ let _a0 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a0) }.found));
}

#[inline(always)]
pub fn completion_index(h: &crate::source_vm::Heap, mut receiver: crate::value::Value, key: &mut crate::source_vm::CompletedDemandSite) -> i64 {
    if crate::value::is_object(receiver) {
        let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(h, _a0) });
        if (((n.kind != 0i8) || crate::source_vm::initialized(&n)) || crate::source_vm::indexed(&n)) {
            return -1i64;
        }
        key.shape = crate::source_vm::shape_id(&n);
        key.parent = crate::source_vm::parent_tag(h, &n);
        if (key.parent == crate::value::no_row()) {
            return -1i64;
        }
    } else if (crate::value::is_number(receiver) || crate::value::is_string(receiver)) {
        key.primitive = crate::value::id(crate::realm::primitive_prototype(receiver));
    } else {
        return -1i64;
    }
    return (crate::source_vm::proto_index(key.shape, (key.parent ^ key.primitive), key.protocol) & 127i64);
}

pub fn known_selector(job: &mut crate::source_vm::Job<'_>, mut protocol: crate::value::Value, mut receiver: crate::value::Value, gate: u32, completed: &mut u32) -> bool {
    
    
    
    if ((!(crate::value::is_number(receiver)) && !(crate::value::is_string(receiver))) && (!(crate::value::is_object(receiver)) || ({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8))) {
        return false;
    }
    let mut registry: crate::value::Value = { let _a1 = job.heap.intrinsic_keys.table; let _a2: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.reg); crate::compiler_fields::field_value(job.heap, _a1, &_a2) };
    let mut demand: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), registry, 0i64);
    if ((((!(crate::value::is_object(demand)) || (demand != { let _a3 = job.heap.intrinsic_keys.table; let _a4: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.demand_host); crate::compiler_fields::field_value(job.heap, _a3, &_a4) })) || !({ let _a5 = job.heap.intrinsic_keys.registry.names; crate::collections::is_collection(&*(job.heap), _a5, 2i64) })) || !({ let _a6 = { let _a7 = job.heap.intrinsic_keys.registry.names; let _a8 = job.heap.intrinsic_keys.get; crate::compiler_intrinsics::data_slot(job.heap, _a7, _a8) }; let _a9 = crate::realm::Builtin::WeakMapPrototypeGet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a6, _a9) })) || { let _a10 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a10) }.found) {
        return false;
    }
    let mut array_ctor: crate::value::Value = { let _a11 = job.heap.global; let _a12: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(job.heap, _a11, &_a12) };
    if !({ let _a13 = { let _a14: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.array_is_array); crate::compiler_fields::field_value(job.heap, array_ctor, &_a14) }; let _a15 = crate::realm::Builtin::ArrayIsArray; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a13, _a15) }) {
        return false;
    }
    let mut ctor: crate::value::Value = crate::value::js_hole();
    let mut tag: crate::value::Value = job.heap.intrinsic_keys.registry.object_type;
    if crate::value::is_object(receiver) {
        ctor = { let _a16 = job.heap.intrinsic_keys.registry.ctor; crate::compiler_intrinsics::data_slot(job.heap, receiver, _a16) };
    } else {
        let mut p: crate::source_vm::Own = { let _a17 = ((crate::value::id(crate::realm::primitive_prototype(receiver))) as i64); let _a18 = job.heap.intrinsic_keys.registry.ctor; crate::source_vm::find_own(job.heap, _a17, _a18) };
        if (!(p.found) || crate::value::is_accessor(p.value)) {
            return false;
        }
        ctor = p.value;
        tag = if crate::value::is_number(receiver) {
            job.heap.intrinsic_keys.descriptors.number_tag
        } else { job.heap.intrinsic_keys.descriptors.string_tag };
    }
    if !(crate::value::is_object(ctor)) {
        return false;
    }
    let mut row: i64 = { let _a19 = ((crate::value::id(job.heap.intrinsic_keys.registry.names)) as i64); let _a20 = crate::collections::entry_hash(&*(job.heap), ctor); crate::collections::find_entry(&*(job.heap), _a19, ctor, _a20) };
    let mut type_name: crate::value::Value = if (row < 0i64) {
        crate::value::js_undefined()
    } else { { let _a21 = (((({ let _a22 = ((crate::value::id(job.heap.intrinsic_keys.registry.names)) as i64); crate::source_vm::node(&*(job.heap), _a22) }.start) as i64)).wrapping_add((row).wrapping_mul(crate::collections::entry_stride(2i64)))).wrapping_add(1i64); crate::source_vm::slot(&*(job.heap), _a21) } };
    let mut entries: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), registry, 1i64);
    let mut selectors: crate::value::Value = crate::value::js_hole();
    let mut types: crate::value::Value = crate::value::js_hole();
    if !(completed_demand__ref_Heap_Value(job.heap, entries, protocol, tag, type_name, &mut selectors, &mut types)) {
        return false;
    }
    if (((array_ctor == crate::value::object(crate::realm::array_constructor_row())) && ({ let _a23 = ((crate::value::id(ctor)) as i64); crate::source_vm::node(&*(job.heap), _a23) }.kind != 10i8)) && (crate::value::is_string(type_name) || crate::value::is_undefined(type_name))) {
        *completed = publish_demand(job.heap, protocol, receiver, gate, registry, entries, selectors, types);
    }
    return true;
}

pub fn completed_demand__ref_Heap_Value(h: &mut crate::source_vm::Heap, mut entries: crate::value::Value, mut protocol: crate::value::Value, mut native: crate::value::Value, mut type_name: crate::value::Value, selectors: &mut crate::value::Value, types: &mut crate::value::Value) -> bool {
    if ((!(crate::value::is_string(protocol)) || !(crate::value::is_string(native))) || crate::value::is_hole(type_name)) {
        return false;
    }
    *selectors = crate::compiler_intrinsics::cached_mapping(h, entries, protocol);
    *types = crate::compiler_intrinsics::cached_mapping(h, (*selectors), native);
    return ((crate::collections::is_collection(&*(h), (*types), 1i64) && crate::compiler_fields::ordinary_set_has(h, (*types))) && ({ let _a0 = ((crate::value::id((*types))) as i64); let _a1 = crate::collections::entry_hash(&*(h), type_name); crate::collections::find_entry(&*(h), _a0, type_name, _a1) } >= 0i64));
}

pub fn publish_demand(h: &mut crate::source_vm::Heap, mut protocol: crate::value::Value, mut receiver: crate::value::Value, gate: u32, mut registry: crate::value::Value, mut entries: crate::value::Value, mut selectors: crate::value::Value, mut types: crate::value::Value) -> u32 {
    if !(completion_ready(&*(h))) {
        return 0u32;
    }
    
    let mut key: crate::source_vm::CompletedDemandSite = crate::source_vm::CompletedDemandSite { epoch: 0u32, protocol: crate::value::sid(protocol), gate: gate, shape: 0u32, parent: 4294967295u32, primitive: 4294967295u32, };
    let mut i: i64 = completion_index(&*(h), receiver, &mut key);
    if ((i < 0i64) || (crate::value::is_object(receiver) && { let _a0 = ((crate::value::id(receiver)) as i64); let _a1 = h.intrinsic_keys.registry.ctor; crate::source_vm::find_own(h, _a0, _a1) }.found)) {
        return 0u32;
    }
    let mut rows: [u32; 11] = [
        gate, crate::value::id(h.intrinsic_keys.table), crate::value::id(registry), crate::value::id(h.intrinsic_keys.registry.names), crate::value::id(h.global), ((crate::realm::array_constructor_row()) as u32), crate::value::id(entries), crate::value::id(selectors), crate::value::id(types), ((crate::realm::map_prototype_row()) as u32), ((crate::realm::set_prototype_row()) as u32)
    ];
    for &row in (rows)[..].iter() {
        crate::source_vm::watch_completed(h, ((row) as i64));
    }
    if (key.primitive != crate::value::no_row()) {
        { let _a2 = ((key.primitive) as i64); crate::source_vm::watch_completed(h, _a2) };
    }
    if (h.resolution.completed_epoch == 0u32) {
        h.resolution.completed_epoch = 1u32;
    }
    key.epoch = h.resolution.completed_epoch;
    h.name_sites[(i) as usize].done = key;
    return key.epoch;
}

pub fn completed_demand__ref_Heap_Value_2(h: &mut crate::source_vm::Heap, mut entries: crate::value::Value, mut protocol: crate::value::Value, mut native: crate::value::Value, mut type_name: crate::value::Value) -> bool {
    let mut selectors: crate::value::Value = crate::value::js_hole();
    let mut types: crate::value::Value = crate::value::js_hole();
    return completed_demand__ref_Heap_Value(h, entries, protocol, native, type_name, &mut selectors, &mut types);
}



pub fn registry_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> RegistryKeys {
    return RegistryKeys { names: crate::compiler_intrinsics::binding(h, t, b"typeNames" as &[u8]), reg: crate::source_vm::key_named(h, b"registry" as &[u8]), demand: crate::source_vm::key_named(h, b"demandHost" as &[u8]), ctor: crate::source_vm::key_named(h, b"constructor" as &[u8]), array: crate::source_vm::key_named(h, b"Array" as &[u8]), is_array: crate::source_vm::key_named(h, b"isArray" as &[u8]), object_type: crate::source_vm::key_named(h, b"object" as &[u8]), at: crate::source_vm::key_named(h, b"at" as &[u8]), unit: crate::source_vm::key_named(h, b"unit" as &[u8]), bundle: crate::source_vm::key_named(h, b"bundle" as &[u8]), once: crate::source_vm::key_named(h, b"oncePrevious" as &[u8]), state: crate::source_vm::key_named(h, b"state" as &[u8]), ready: crate::source_vm::key_named(h, b"ready" as &[u8]), root_proxy: crate::source_vm::key_named(h, b"rootProxy" as &[u8]), overlay: crate::source_vm::key_named(h, b"overlayMode" as &[u8]), products: crate::source_vm::key_named(h, b"products" as &[u8]), group: crate::source_vm::key_named(h, b"group" as &[u8]), order: crate::source_vm::key_named(h, b"order" as &[u8]), frontier: crate::source_vm::key_named(h, b"declarationFrontier" as &[u8]), cursor: crate::source_vm::key_named(h, b"catalogCursor" as &[u8]), reads: crate::source_vm::key_named(h, b"reads" as &[u8]), epoch: crate::source_vm::key_named(h, b"readEpoch" as &[u8]), result: crate::source_vm::key_named(h, b"value" as &[u8]), };
}
