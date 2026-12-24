// Emitted from crates/big-boy-pants-js/src/reclaim.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Slack {
    pub nodes: i64,
    pub values: i64,
    pub properties: i64,
    pub units: i64,
    pub strings: i64,
    pub shapes: i64,
    pub conts: i64,
}
unsafe impl bbp_rt::Pod for Slack {}
impl Default for Slack {
    fn default() -> Self {
        Self {
            nodes: 0i64,
            values: 0i64,
            properties: 0i64,
            units: 0i64,
            strings: 0i64,
            shapes: 0i64,
            conts: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ValueBlock {
    pub live: u64,
    pub before: u32,
    pub scalar: bool,
}
unsafe impl bbp_rt::Pod for ValueBlock {}
impl Default for ValueBlock {
    fn default() -> Self {
        Self {
            live: 0u64,
            before: 0u32,
            scalar: false,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Evacuation {
    pub growth: bbp_rt::ArenaVec<ArrayGrowth>,
    pub omitted: i64,
    pub floor: crate::source_vm::Tops,
    pub nodes: bbp_rt::ArenaVec<u32>,
    pub values: bbp_rt::ArenaVec<ValueBlock>,
    pub properties: bbp_rt::ArenaVec<u32>,
    pub strings: bbp_rt::ArenaVec<u32>,
    pub units: bbp_rt::ArenaVec<ValueBlock>,
    pub latin1: bbp_rt::ArenaVec<ValueBlock>,
    pub accessors: bbp_rt::ArenaVec<u32>,
    pub conts: bbp_rt::ArenaVec<u32>,
    pub work: bbp_rt::ArenaVec<i64>,
    pub pending: bbp_rt::ArenaVec<i64>,
    pub stable: i64,
    pub cells: bbp_rt::ArenaVec<i64>,
    pub kept_values: bbp_rt::ArenaVec<crate::value::Value>,
    pub weak_floor: i64,
    pub weak_foreign: bbp_rt::ArenaVec<u32>,
    pub weak_maps: bbp_rt::ArenaVec<u32>,
    pub weak_fixed: bbp_rt::ArenaVec<bool>,
    pub waiting: bbp_rt::ArenaVec<crate::ephemerons::WaitingValue>,
}
impl Default for Evacuation {
    fn default() -> Self {
        Self {
            growth: bbp_rt::ArenaVec::new(),
            omitted: 0i64,
            floor: crate::source_vm::Tops { omitted: 0i64, nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, latin1: 0i64, shapes: 0i64, accessors: 0i64, conts: 0i64, },
            nodes: bbp_rt::ArenaVec::new(),
            values: bbp_rt::ArenaVec::new(),
            properties: bbp_rt::ArenaVec::new(),
            strings: bbp_rt::ArenaVec::new(),
            units: bbp_rt::ArenaVec::new(),
            latin1: bbp_rt::ArenaVec::new(),
            accessors: bbp_rt::ArenaVec::new(),
            conts: bbp_rt::ArenaVec::new(),
            work: bbp_rt::ArenaVec::new(),
            pending: bbp_rt::ArenaVec::new(),
            stable: 0i64,
            cells: bbp_rt::ArenaVec::new(),
            kept_values: bbp_rt::ArenaVec::new(),
            weak_floor: 9223372036854775807i64,
            weak_foreign: bbp_rt::ArenaVec::new(),
            weak_maps: bbp_rt::ArenaVec::new(),
            weak_fixed: bbp_rt::ArenaVec::new(),
            waiting: bbp_rt::ArenaVec::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ArrayGrowth {
    pub start: u32,
    pub owner: u32,
    pub extra: i64,
}
unsafe impl bbp_rt::Pod for ArrayGrowth {}
impl Default for ArrayGrowth {
    fn default() -> Self {
        Self {
            start: 0u32,
            owner: 0u32,
            extra: 0i64,
        }
    }
}

#[inline(always)]
pub fn slack_field(slack: &mut Slack, which: u8) -> &mut i64 {
    match which {
        0 => &mut slack.nodes,
        1 => &mut slack.values,
        2 => &mut slack.properties,
        3 => &mut slack.units,
        4 => &mut slack.strings,
        5 => &mut slack.shapes,
        _ => &mut slack.conts,
    }
}

pub fn exhausted(heap: &mut crate::source_vm::Heap, used: i64, limit: i64, which: u8, count: i64) -> bool {
    let slack = slack_field(&mut heap.slack, which);
    if ((((*slack) > 0i64) && (count >= 0i64)) && (count <= (limit).wrapping_sub(used))) {
        *slack = 0i64;
        heap.reclaim = true;
        return true;
    }
    return crate::source_vm::memory(heap);
}

pub fn reuse_latin1(heap: &mut crate::source_vm::Heap, bytes: &[u8]) -> i64 {
    let mut at: i64 = crate::source_vm::latin1_len(&*(heap));
    let mut n: i64 = crate::gs_std_std::min__i64(((bytes).len() as i64), heap.latin1_spare);
    for i in 0i64..(n) {
        { let _ix0 = ((at).wrapping_add(i)) as usize; let _rhs1 = bytes[(i) as usize]; heap.latin1[_ix0] = _rhs1; }
    }
    heap.latin1_spare = (heap.latin1_spare).wrapping_sub(n);
    if (n < ((bytes).len() as i64)) {
        (heap.latin1).append_slice(&(&(bytes)[(n) as usize..])[..]);
    }
    return at;
}

pub fn disarm(job: &mut crate::source_vm::Job<'_>) {
    if !(job.reclaimable) {
        return;
    }
    job.reclaimable = false;
    job.heap.slack = Slack { nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, shapes: 0i64, conts: 0i64, };
    job.heap.reclaim = false;
}

pub fn arm(job: &mut crate::source_vm::Job<'_>) {
    job.floor = crate::source_vm::tops(&*(job.heap));
    job.reclaimable = true;
    job.heap.reclaim = false;
    set_margins(job.heap);
}

pub fn set_margins(heap: &mut crate::source_vm::Heap) {
    heap.slack = Slack { nodes: margin(heap.limits.nodes, (((heap.nodes).len() as i64)).wrapping_sub(heap.image.nodes)), values: margin(heap.limits.values, crate::source_vm::value_rows(&*(heap))), properties: margin(heap.limits.properties, (((heap.properties).len() as i64)).wrapping_sub(heap.image.properties)), units: margin(heap.limits.units, crate::source_vm::unit_rows(&*(heap))), strings: margin(heap.limits.units, (((heap.strings).len() as i64)).wrapping_sub(heap.image.strings)), shapes: margin(heap.limits.shapes, (((((heap.shapes).len() as i64)).wrapping_add(((heap.accessors).len() as i64))).wrapping_sub(heap.image.shapes)).wrapping_sub(heap.image.accessors)), conts: margin(heap.limits.conts, (((heap.conts).len() as i64)).wrapping_sub(heap.image.conts)), };
}

pub fn margin(limit: i64, used: i64) -> i64 {
    let mut left: i64 = (limit).wrapping_sub(used);
    return if (left >= reclaim_minimum()) {
        (left / 2i64)
    } else { 0i64 };
}

#[inline(always)]
pub const fn reclaim_minimum() -> i64 {
    return 4096i64;
}

pub fn reclaim(job: &mut crate::source_vm::Job<'_>) {
    
    job.heap.reclaim = false;
    if (((!(job.reclaimable) || !(job.registered)) || (job.heap.live_jobs != 1i64)) || (job.heap.fault != crate::source_vm::Fault::None)) {
        return;
    }
    let mut e: Evacuation = Evacuation { growth: bbp_rt::ArenaVec::new(), omitted: crate::gs_std_std::min__i64(job.floor.omitted, job.heap.omitted), floor: job.floor, nodes: bbp_rt::ArenaVec::new(), values: bbp_rt::ArenaVec::new(), properties: bbp_rt::ArenaVec::new(), strings: bbp_rt::ArenaVec::new(), units: bbp_rt::ArenaVec::new(), latin1: bbp_rt::ArenaVec::new(), accessors: bbp_rt::ArenaVec::new(), conts: bbp_rt::ArenaVec::new(), work: bbp_rt::ArenaVec::new(), pending: bbp_rt::ArenaVec::new(), stable: 0i64, cells: bbp_rt::ArenaVec::new(), kept_values: bbp_rt::ArenaVec::new(), weak_floor: crate::gs_std_std::max__i64(job.protected_nodes, job.owned_nodes), weak_foreign: bbp_rt::ArenaVec::new(), weak_maps: bbp_rt::ArenaVec::new(), weak_fixed: bbp_rt::ArenaVec::new(), waiting: bbp_rt::ArenaVec::new(), };
    (e.weak_foreign).append_slice(&(&(job.foreign)[..])[..]);
    e.floor.nodes = crate::gs_std_std::max__i64(e.floor.nodes, crate::gs_std_std::max__i64(job.owned_nodes, job.protected_nodes));
    let mut lengths: crate::source_vm::Tops = crate::source_vm::tops(&*(job.heap));
    e.floor = crate::source_vm::Tops { omitted: e.omitted, nodes: crate::gs_std_std::min__i64(e.floor.nodes, lengths.nodes), values: crate::gs_std_std::min__i64(e.floor.values, lengths.values), properties: crate::gs_std_std::min__i64(e.floor.properties, lengths.properties), units: crate::gs_std_std::min__i64(e.floor.units, lengths.units), strings: crate::gs_std_std::min__i64(e.floor.strings, lengths.strings), latin1: crate::gs_std_std::min__i64(e.floor.latin1, lengths.latin1), shapes: lengths.shapes, accessors: crate::gs_std_std::min__i64(e.floor.accessors, lengths.accessors), conts: crate::gs_std_std::min__i64(e.floor.conts, lengths.conts), };
    { let _rn0 = (((lengths.nodes).wrapping_sub(e.floor.nodes)).wrapping_add(1i64)) as usize; let _rv1 = 0u32; (e.nodes).resize_with_val(_rn0, _rv1) };
    { let _rn2 = ((((lengths.values).wrapping_sub(e.floor.values) / 64i64)).wrapping_add(1i64)) as usize; let _rv3 = ValueBlock { live: 0u64, before: 0u32, scalar: false, }; (e.values).resize_with_val(_rn2, _rv3) };
    { let _rn4 = (((lengths.properties).wrapping_sub(e.floor.properties)).wrapping_add(1i64)) as usize; let _rv5 = 0u32; (e.properties).resize_with_val(_rn4, _rv5) };
    { let _rn6 = (((lengths.strings).wrapping_sub(e.floor.strings)).wrapping_add(1i64)) as usize; let _rv7 = 0u32; (e.strings).resize_with_val(_rn6, _rv7) };
    { let _rn8 = ((((lengths.units).wrapping_sub(e.floor.units) / 64i64)).wrapping_add(1i64)) as usize; let _rv9 = ValueBlock { live: 0u64, before: 0u32, scalar: false, }; (e.units).resize_with_val(_rn8, _rv9) };
    { let _rn10 = ((((lengths.latin1).wrapping_sub(e.floor.latin1) / 64i64)).wrapping_add(1i64)) as usize; let _rv11 = ValueBlock { live: 0u64, before: 0u32, scalar: false, }; (e.latin1).resize_with_val(_rn10, _rv11) };
    { let _rn12 = (((lengths.accessors).wrapping_sub(e.floor.accessors)).wrapping_add(1i64)) as usize; let _rv13 = 0u32; (e.accessors).resize_with_val(_rn12, _rv13) };
    { let _rn14 = (((lengths.conts).wrapping_sub(e.floor.conts)).wrapping_add(1i64)) as usize; let _rv15 = 0u32; (e.conts).resize_with_val(_rn14, _rv15) };
    mark_roots(&mut e, job);
    let mut resolved: i64 = 0i64;
    while true {
        while ((((e.work).len() as i64) > 0i64) || (((e.pending).len() as i64) > 0i64)) {
            while (((e.work).len() as i64) > 0i64) {
                let mut o: i64 = (e.work).pop_nobc();
                if (job.pack_arrays || (job.heap.omitted != 0i64)) {
                    { let _a16 = job.pack_arrays; prepare_array(&mut e, job.heap, o, _a16) };
                }
                trace_node(&mut e, &*(job.heap), o);
            }
            while (((e.pending).len() as i64) > 0i64) {
                let mut r: i64 = (e.pending).pop_nobc();
                trace_cont(&mut e, &*(job.heap), r);
            }
        }
        if (resolved == ((e.cells).len() as i64)) {
            break;
        }
        resolved = mark_cells(&mut e, &*(job.heap), resolved);
    }
    crate::ephemerons::sweep_weak(&mut e, job.heap);
    detach_cells(&e, job.heap);
    number__ref_vec_u32(&mut e.nodes);
    number__ref_vec_ValueBlock(&mut e.values);
    number__ref_vec_u32(&mut e.properties);
    number__ref_vec_u32(&mut e.strings);
    number_units(&mut e.units);
    number_units(&mut e.latin1);
    number__ref_vec_u32(&mut e.accessors);
    number__ref_vec_u32(&mut e.conts);
    let mut moved: i64 = { let _a17 = e.floor.nodes; first_gap(&(e.nodes)[..], _a17) };
    e.stable = crate::gs_std_std::min__i64(moved, { let _a18 = e.floor.strings; first_gap(&(e.strings)[..], _a18) });
    let mut retained: i64 = 0i64;
    {
        let mut _fi19: usize = 0;
        while _fi19 < (job.heap.tokens).len() {
            let _cur20 = _fi19; _fi19 += 1;
            let row: u32 = (job.heap.tokens)[_cur20];
            if { let _a21 = e.floor.nodes; kept(&(e.nodes)[..], _a21, ((row) as i64)) } {
                { let _ix22 = (retained) as usize; let _rhs23 = (({ let _a24 = e.floor.nodes; moved_row__cslice_u32_i64(&(e.nodes)[..], _a24, ((row) as i64)) }) as u32); job.heap.tokens[_ix22] = _rhs23; }
                retained = (retained).wrapping_add(1i64);
            } else {
                { let _pv25 = crate::source_vm::node(&*(job.heap), ((row) as i64)).function; (job.heap.released).push(_pv25) };
            }
        }
    }
    (job.heap.tokens).truncate_checked((retained) as usize);
    slide_values(&e, &mut job.heap.values);
    if (((e.growth).len() as i64) != 0i64) {
        expand_arrays(&mut e, job.heap);
    }
    if (((job.heap.fills).len() as i64) != 0i64) {
        slide_fills(&e, job.heap);
    }
    job.heap.omitted = e.omitted;
    slide_nodes(&e, job.heap);
    if (job.heap.buffer_end > 0i64) {
        compact_buffers(job.heap);
    }
    job.heap.property_rows = (job.heap.property_rows).wrapping_sub({ let _a26 = e.floor.properties; slide__Property(&e, &mut job.heap.properties, &(e.properties)[..], _a26, 0i64) });
    { let _a27 = e.floor.accessors; slide__Pair(&e, &mut job.heap.accessors, &(e.accessors)[..], _a27, 0i64) };
    { let _a28 = e.floor.conts; slide__Cont(&e, &mut job.heap.conts, &(e.conts)[..], _a28, 0i64) };
    { let _a29 = e.floor.strings; let _a30 = e.floor.strings; slide__Str(&e, &mut job.heap.strings, &(e.strings)[..], _a29, _a30) };
    let mut wide: i64 = { let _a31 = e.floor.units; slide_text__u16(&mut (job.heap.units)[..], &(e.units)[..], _a31) };
    (job.heap.units).truncate_checked((wide) as usize);
    let mut narrow: i64 = { let _a32 = e.floor.latin1; slide_text__u8(&mut (job.heap.latin1)[..], &(e.latin1)[..], _a32) };
    job.heap.latin1_spare = (job.heap.latin1_spare).wrapping_add((crate::source_vm::latin1_len(&*(job.heap))).wrapping_sub(narrow));
    reindex(&e, job.heap);
    rewrite_job(&e, job);
    { let _a33 = crate::gs_std_std::max__i64(job.owned_nodes, job.protected_nodes); rehash_collections(job.heap, _a33, moved) };
    job.heap.reclaims = (job.heap.reclaims).wrapping_add(1i64);
    set_margins(job.heap);
}

pub fn mark_roots(evac: &mut Evacuation, owner: &mut crate::source_vm::Job<'_>) {
    
    
    
    for o in 0i64..(evac.floor.nodes) {
        if (owner.heap.omitted != 0i64) {
            prepare_array(evac, owner.heap, o, false);
        }
        trace_node(evac, &*(owner.heap), o);
    }
    for r in 0i64..(evac.floor.values) {
        if ((((evac.weak_fixed).len() as i64) == 0i64) || !(evac.weak_fixed[(r) as usize])) {
            { let _a0 = owner.heap.values[(r) as usize]; mark(evac, &*(owner.heap), _a0) };
        }
    }
    for r in 0i64..(evac.floor.properties) {
        let mut p: crate::source_vm::Property = owner.heap.properties[(r) as usize];
        { let _a1 = p.key; mark(evac, &*(owner.heap), _a1) };
        { let _a2 = p.value; mark(evac, &*(owner.heap), _a2) };
    }
    for r in 0i64..(evac.floor.accessors) {
        let mut p: crate::source_vm::Pair = owner.heap.accessors[(r) as usize];
        { let _a3 = p.get; mark_link(evac, &*(owner.heap), _a3) };
        { let _a4 = p.set; mark_link(evac, &*(owner.heap), _a4) };
    }
    if owner.heap.direct_export_valid {
        let n = owner.heap.direct_export_plan.items.len();
        for i in 0..n {
            let item = owner.heap.direct_export_plan.items[i];
            mark(evac, &*(owner.heap), item.value);
            mark(evac, &*(owner.heap), item.tag);
            mark(evac, &*(owner.heap), item.token);
            mark(evac, &*(owner.heap), item.a);
            mark(evac, &*(owner.heap), item.b);
        }
    }
    for r in 0i64..(evac.floor.conts) {
        trace_cont(evac, &*(owner.heap), r);
    }
    {
        let mut _fi5: usize = 0;
        while _fi5 < (owner.heap.shapes).len() {
            let _cur6 = _fi5; _fi5 += 1;
            let s: crate::source_vm::Shape = (owner.heap.shapes)[_cur6];
            { let _a7 = s.key; mark(evac, &*(owner.heap), _a7) };
        }
    }
    {
        let mut _fi8: usize = 0;
        while _fi8 < (owner.heap.constants).len() {
            let _cur9 = _fi8; _fi8 += 1;
            let v: crate::value::Value = (owner.heap.constants)[_cur9];
            mark(evac, &*(owner.heap), v);
        }
    }
    { let _a10 = owner.heap.global; mark(evac, &*(owner.heap), _a10) };
    { let _a11 = owner.heap.call_method; mark(evac, &*(owner.heap), _a11) };
    { let _a12 = owner.heap.pending; mark(evac, &*(owner.heap), _a12) };
    { let _a13 = owner.heap.proxy_at; mark(evac, &*(owner.heap), _a13) };
    { let _a14 = owner.heap.proxy_key; mark(evac, &*(owner.heap), _a14) };
    { let _a15 = owner.heap.registry; mark(evac, &*(owner.heap), _a15) };
    {
        let mut _fi16: usize = 0;
        while _fi16 < (owner.frames).len() {
            let _cur17 = _fi16; _fi16 += 1;
            let f: crate::source_vm::Frame = (owner.frames)[_cur17];
            { let _a18: crate::source_vm::Frame = *(&f); mark_frame(evac, &*(owner.heap), &_a18) };
        }
    }
    {
        let mut _fi19: usize = 0;
        while _fi19 < (owner.locals).len() {
            let _cur20 = _fi19; _fi19 += 1;
            let v: crate::value::Value = (owner.locals)[_cur20];
            mark(evac, &*(owner.heap), v);
        }
    }
    {
        let mut _fi21: usize = 0;
        while _fi21 < (owner.operands).len() {
            let _cur22 = _fi21; _fi21 += 1;
            let v: crate::value::Value = (owner.operands)[_cur22];
            mark(evac, &*(owner.heap), v);
        }
    }
    {
        let mut _fi23: usize = 0;
        while _fi23 < (owner.handlers).len() {
            let _cur24 = _fi23; _fi23 += 1;
            let h: crate::source_vm::Handler = (owner.handlers)[_cur24];
            { let _a25 = h.value; mark(evac, &*(owner.heap), _a25) };
        }
    }
    { let _a26 = owner.result; mark(evac, &*(owner.heap), _a26) };
    { let _a27 = owner.lexicals; mark(evac, &*(owner.heap), _a27) };
    { let _a28 = owner.root_receiver; mark(evac, &*(owner.heap), _a28) };
    { let _a29 = owner.entry; mark(evac, &*(owner.heap), _a29) };
    { let _a30 = owner.rejection_observer; mark(evac, &*(owner.heap), _a30) };
    for &v in (owner.effect_args)[..].iter() {
        mark(evac, &*(owner.heap), v);
    }
    { let _a31: crate::source_vm::Frame = *(&owner.effect_frame); mark_frame(evac, &*(owner.heap), &_a31) };
    for &t in (&(owner.queue)[(owner.queue_head) as usize..])[..].iter() {
        { let _a32 = ((t.target) as i64); mark_object(evac, _a32) };
        if (t.thenable != crate::value::no_row()) {
            { let _a33 = ((t.thenable) as i64); mark_object(evac, _a33) };
        }
        { let _a34 = t.value; mark(evac, &*(owner.heap), _a34) };
        { let _a35 = t.callback; mark(evac, &*(owner.heap), _a35) };
    }
    {
        let mut _fi36: usize = 0;
        while _fi36 < (owner.rejections).len() {
            let _cur37 = _fi36; _fi36 += 1;
            let r: u32 = (owner.rejections)[_cur37];
            mark_object(evac, ((r) as i64));
        }
    }
    {
        let mut _fi38: usize = 0;
        while _fi38 < (owner.templates).len() {
            let _cur39 = _fi38; _fi38 += 1;
            let t: crate::templates::TemplateSite = (owner.templates)[_cur39];
            { let _a40 = ((t.object) as i64); mark_object(evac, _a40) };
        }
    }
    {
        let mut _fi41: usize = 0;
        while _fi41 < (owner.cell_rows).len() {
            let _cur42 = _fi41; _fi41 += 1;
            let c: crate::source_vm::CellRow = (owner.cell_rows)[_cur42];
            { let _a43 = c.row; let _a44 = c.count; mark_range(evac, _a43, _a44) };
        }
    }
    let mut i: i64 = 0i64;
    while ((i).wrapping_add(1i64) < ((owner.foreign).len() as i64)) {
        { let _a45 = ((owner.foreign[(i) as usize]) as i64); let _a46 = (((owner.foreign[((i).wrapping_add(1i64)) as usize]).wrapping_sub(bbp_rt::idx_nobc(&(owner.foreign)[..], (i) as usize))) as i64); mark_range(evac, _a45, _a46) };
        i = (i).wrapping_add(2i64);
    }
    {
        let mut _fi47: usize = 0;
        while _fi47 < (owner.writes).len() {
            let _cur48 = _fi47; _fi47 += 1;
            let w: crate::source_vm::Write = (owner.writes)[_cur48];
            { let _a49 = w.key; mark(evac, &*(owner.heap), _a49) };
            if owner.logged_values {
                { let _a50 = w.value; mark(evac, &*(owner.heap), _a50) };
            }
        }
    }
}

pub fn prepare_array(e: &mut Evacuation, h: &mut crate::source_vm::Heap, o: i64, pack: bool) {
    let n: crate::source_vm::Node = *crate::source_vm::node(&*(h), o);
    if ((n.kind != 1i8) || (((n.start) as i64) < e.floor.values)) {
        return;
    }
    let mut packed: bool = crate::source_vm::bitmap_array(&n);
    if (!(packed) && ((((((!(pack) || (n.function != 0u32)) || crate::source_vm::initialized(&n)) || crate::source_vm::non_extensible(&n)) || (n.count < 9u32)) || (n.count > 32u32)) || (n.count != n.length))) {
        return;
    }
    let mut width: i64 = crate::source_vm::element_width(&n, &(h.values)[..]);
    if (n.count <= 32u32) {
        if (packed && (crate::source_vm::fill_index({ let _a0 = ((n.start) as i64); crate::source_vm::slot(&*(h), _a0) }) == 0i64)) {
            let mut dirty: bool = false;
            for i in (1i64)..(width) {
                if crate::value::is_hole({ let _a1 = (((n.start) as i64)).wrapping_add(i); crate::source_vm::slot(&*(h), _a1) }) {
                    dirty = true;
                    break;
                }
            }
            if !(dirty) {
                return;
            }
        }
        let mut mask: u32 = 0u32;
        let mut items: bbp_rt::InlineVec<crate::value::Value, 32> = bbp_rt::InlineVec::new();
        for i in 0u32..(n.count) {
            let mut v: crate::value::Value = crate::source_vm::array_slot(&*(h), &n, ((i) as i64));
            if crate::value::is_hole(v) {
                mask |= (1u32).wrapping_shl((i) as u32);
            } else {
                (items).push(v);
            }
        }
        if ((((items).len() as i64)).wrapping_add(4i64) <= ((n.count) as i64)) {
            if ((((items).len() as i64)).wrapping_add(1i64) <= width) {
                { let _a2 = ((n.start) as i64); let _a3 = crate::source_vm::bitmap_header(mask, 0i64); crate::source_vm::set_slot(h, _a2, _a3) };
                for (_i4, &v) in (items)[..].iter().enumerate() {
                    let i: i64 = _i4 as i64;
                    { let _a5 = ((((n.start).wrapping_add(1u32)) as i64)).wrapping_add(i); crate::source_vm::set_slot(h, _a5, v) };
                }
                crate::source_vm::node_mut(h, o).function |= 16u32;
            } else {
                { let _pv6 = ArrayGrowth { start: n.start, owner: ((o) as u32), extra: ((((items).len() as i64)).wrapping_add(1i64)).wrapping_sub(width), }; (e.growth).push(_pv6) };
            }
            return;
        }
    }
    if packed {
        { let _pv7 = ArrayGrowth { start: n.start, owner: ((o) as u32), extra: (((n.count) as i64)).wrapping_sub(width), }; (e.growth).push(_pv7) };
    }
}

pub fn trace_node(e: &mut Evacuation, heap: &crate::source_vm::Heap, o: i64) {
    let n: crate::source_vm::Node = *(crate::source_vm::node(heap, o));
    if ((n.kind == 27i8) && (o >= e.floor.nodes)) {
        (e.cells).push(o);
    } else {
        { let _a0 = n.value; mark(e, heap, _a0) };
    }
    if !(weak_payload(&n)) {
        { let _a1 = n.namespace_value; mark(e, heap, _a1) };
    }
    if (((n.kind == 0i8) && !(crate::source_vm::initialized(&n))) && (crate::source_vm::key_count(&n) >= 3u32)) {
        { let _a2 = crate::source_vm::inline_field(&n, 2i64); mark(e, heap, _a2) };
        if (!(crate::source_vm::indexed(&n)) && (crate::source_vm::key_count(&n) >= 4u32)) {
            { let _a3 = crate::source_vm::inline_field(&n, 3i64); mark(e, heap, _a3) };
        }
    }
    let mut tags: u8 = crate::source_vm::link_tags(&n);
    if ((tags & 128u8) != 0u8) {
        { let _a4 = crate::source_vm::metadata(&n, &(heap.extras)[..]); mark_link(e, heap, _a4) };
    }
    if ((tags & 48u8) == 32u8) {
        { let _a5 = ((crate::source_vm::parent_payload(&n, &(heap.extras)[..])) as i64); mark_object(e, _a5) };
    }
    if (((n.kind == 35i8) && crate::collections::weak_flavor(((n.length) as i64))) && crate::ephemerons::weak_owner(&*(e), o)) {
        crate::ephemerons::trace_weak(e, heap, o);
    } else if (n.kind == 35i8) {
        let mut used: i64 = (((n.function) as i64)).wrapping_mul(crate::collections::entry_stride(((n.length) as i64)));
        { let _a6 = ((n.start) as i64); mark_values(e, heap, _a6, used) };
        { let _a7 = (((n.start) as i64)).wrapping_add(used); let _a8 = (((n.start).wrapping_add(n.count)) as i64); keep_run(e, _a7, _a8, true) };
    } else if crate::source_vm::bitmap_array(&n) {
        trace_bitmap(e, heap, &n);
    } else if crate::snapshot::has_values(&n) {
        { let _a9 = ((n.start) as i64); let _a10 = ((n.count) as i64); mark_values(e, heap, _a9, _a10) };
    }
    if (((e.waiting).len() as i64) != 0i64) {
        crate::ephemerons::mark_waiting(e, heap, o);
    }
    if crate::snapshot::shaped(&n) {
        { let _a11 = ((n.keys) as i64); let _a12 = ((crate::source_vm::key_capacity(&n, &(heap.extras)[..])) as i64); mark_values(e, heap, _a11, _a12) };
    } else if crate::snapshot::record_run(&n) {
        { let _a13 = ((n.keys) as i64); let _a14 = ((crate::source_vm::key_capacity(&n, &(heap.extras)[..])) as i64); mark_properties(e, heap, _a13, _a14) };
    }
    if ((n.kind == 20i8) || (n.kind == 21i8)) {
        { let _a15 = n.function; mark_cont(e, _a15) };
    }
}

#[inline(always)]
pub fn mark(evac: &mut Evacuation, h: &crate::source_vm::Heap, mut v: crate::value::Value) {
    
    
    if crate::value::is_object(v) {
        { let _a0 = ((crate::value::payload(v)) as i64); mark_object(evac, _a0) };
        return;
    }
    if (((crate::value::is_string(v) || crate::value::is_bigint(v)) || crate::value::is_symbol(v)) || crate::value::is_accessor(v)) {
        mark_other(evac, h, v);
    }
}

#[inline(always)]
pub fn mark_object(evac: &mut Evacuation, row: i64) {
    
    let mut i: i64 = (row).wrapping_sub(evac.floor.nodes);
    if ((i >= 0i64) && ((evac.nodes[(i) as usize] & 1u32) == 0u32)) {
        evac.nodes[(i) as usize] |= 1u32;
        (evac.work).push(row);
    }
}

pub fn mark_other(evac: &mut Evacuation, h: &crate::source_vm::Heap, mut v: crate::value::Value) {
    
    
    if crate::value::is_accessor(v) {
        let mut a: u32 = crate::value::payload(v);
        let mut i: i64 = (((a) as i64)).wrapping_sub(evac.floor.accessors);
        if ((i >= 0i64) && (evac.accessors[(i) as usize] == 0u32)) {
            evac.accessors[(i) as usize] = 1u32;
            let mut p: crate::source_vm::Pair = crate::source_vm::accessor_row(h, ((a) as i64));
            { let _a0 = p.get; mark_link(evac, h, _a0) };
            { let _a1 = p.set; mark_link(evac, h, _a1) };
        }
        return;
    }
    mark_link(evac, h, v);
}

pub fn mark_link(evac: &mut Evacuation, h: &crate::source_vm::Heap, mut v: crate::value::Value) {
    
    
    if crate::value::is_object(v) {
        { let _a0 = ((crate::value::payload(v)) as i64); mark_object(evac, _a0) };
        return;
    }
    if crate::value::is_string(v) {
        { let _a1 = ((crate::value::payload(v)) as i64); mark_string(evac, h, _a1) };
        return;
    }
    if crate::value::is_bigint(v) {
        { let _a2 = ((crate::value::payload(v)) as i64); mark_string(evac, h, _a2) };
        return;
    }
    if crate::value::is_symbol(v) {
        let mut r: i64 = crate::source_vm::symbol_node(v);
        if (r >= 0i64) {
            mark_object(evac, r);
        }
    }
}

pub fn mark_string(evac: &mut Evacuation, h: &crate::source_vm::Heap, s: i64) {
    
    
    let mut i: i64 = (s).wrapping_sub(evac.floor.strings);
    if ((i < 0i64) || (evac.strings[(i) as usize] != 0u32)) {
        return;
    }
    evac.strings[(i) as usize] = 1u32;
    let mut r: crate::source_vm::Str = crate::source_vm::header(h, s);
    let mut floor: i64 = if r.wide {
        evac.floor.units
    } else { evac.floor.latin1 };
    let mut start: i64 = ((r.start) as i64);
    let mut first: i64 = crate::gs_std_std::max__i64(start, floor);
    let mut end: i64 = (start).wrapping_add(((r.len) as i64));
    if (end <= first) {
        return;
    }
    if r.wide {
        { let _a0 = (first).wrapping_sub(floor); let _a1 = (end).wrapping_sub(floor); mark_text(&mut (evac.units)[..], _a0, _a1) };
    } else {
        { let _a2 = (first).wrapping_sub(floor); let _a3 = (end).wrapping_sub(floor); mark_text(&mut (evac.latin1)[..], _a2, _a3) };
    }
}

pub fn mark_text(blocks: &mut [ValueBlock], start: i64, end: i64) {
    if (start >= end) {
        return;
    }
    let mut first: i64 = (start).wrapping_shr((6i64) as u32);
    let mut last: i64 = (end).wrapping_shr((6i64) as u32);
    let mut left: u64 = (18446744073709551615u64).wrapping_shl(((start & 63i64)) as u32);
    let mut right: u64 = ((1u64).wrapping_shl(((end & 63i64)) as u32)).wrapping_sub(1u64);
    if (first == last) {
        blocks[(first) as usize].live |= (left & right);
        return;
    }
    blocks[(first) as usize].live |= left;
    { let _ix0 = (first) as usize; let _rhs1 = crate::gs_std_std::max__u32(blocks[(first) as usize].before, ((last) as u32)); blocks[_ix0].before = _rhs1; }
    blocks[(last) as usize].live |= right;
}

#[inline(always)]
pub fn weak_payload(n: &crate::source_vm::Node) -> bool {
    return ((n.kind == 28i8) && (n.function != 0u32));
}

#[inline(always)]
pub fn marked_node(e: &Evacuation, r: i64) -> bool {
    return ((r < e.floor.nodes) || ((e.nodes[((r).wrapping_sub(e.floor.nodes)) as usize] & 1u32) != 0u32));
}

pub fn mark_values(e: &mut Evacuation, heap: &crate::source_vm::Heap, start: i64, count: i64) {
    let mut floor: i64 = e.floor.values;
    let mut end: i64 = ((start).wrapping_add(count)).wrapping_sub(floor);
    let mut i: i64 = crate::gs_std_std::max__i64(0i64, (start).wrapping_sub(floor));
    while (i < end) {
        let word: &mut ValueBlock = &mut e.values[((i).wrapping_shr((6i64) as u32)) as usize];
        let mut offset: i64 = (i & 63i64);
        let mut width: i64 = crate::gs_std_std::min__i64((end).wrapping_sub(i), (64i64).wrapping_sub(offset));
        let mut mask: u64 = ((18446744073709551615u64).wrapping_shr(((64i64).wrapping_sub(width)) as u32)).wrapping_shl((offset) as u32);
        let mut fresh: u64 = (mask & !(word.live));
        word.live |= mask;
        let mut base: i64 = ((floor).wrapping_add(i)).wrapping_sub(offset);
        while (fresh != 0u64) {
            { let _a0 = { let _a1 = (base).wrapping_add(crate::gs_std_std::ctz(fresh)); crate::source_vm::slot(heap, _a1) }; mark(e, heap, _a0) };
            fresh &= (fresh).wrapping_sub(1u64);
        }
        i = (i).wrapping_add(width);
    }
}

pub fn keep_run(e: &mut Evacuation, start: i64, stop: i64, scalar: bool) {
    let mut floor: i64 = e.floor.values;
    if ((stop <= floor) || (stop <= start)) {
        return;
    }
    let mut a: i64 = crate::gs_std_std::max__i64(0i64, (start).wrapping_sub(floor));
    let mut b: i64 = (stop).wrapping_sub(floor);
    let mut first: i64 = (a).wrapping_shr((6i64) as u32);
    let mut end: i64 = (b).wrapping_shr((6i64) as u32);
    let mut left: u64 = (18446744073709551615u64).wrapping_shl(((a & 63i64)) as u32);
    let mut right: u64 = ((1u64).wrapping_shl(((b & 63i64)) as u32)).wrapping_sub(1u64);
    if (first == end) {
        e.values[(first) as usize].live |= (left & right);
        return;
    }
    if ((a & 63i64) != 0i64) {
        e.values[(first) as usize].live |= left;
    }
    for i in (((a).wrapping_add(63i64)).wrapping_shr((6i64) as u32))..(end) {
        e.values[(i) as usize].live = 18446744073709551615u64;
        if scalar {
            e.values[(i) as usize].scalar = true;
        }
    }
    e.values[(end) as usize].live |= right;
}

pub fn trace_bitmap(e: &mut Evacuation, h: &crate::source_vm::Heap, n: &crate::source_vm::Node) {
    let mut header: crate::value::Value = { let _a0 = ((n.start) as i64); crate::source_vm::slot(h, _a0) };
    let mut saved: i64 = (crate::gs_std_std::popcount(((crate::value::payload(header)) as u64))).wrapping_sub(1i64);
    if (((n.start) as i64) >= e.floor.values) {
        e.omitted = (e.omitted).wrapping_add(saved);
    }
    let mut end: i64 = ((((n.start).wrapping_add(n.count)) as i64)).wrapping_sub(saved);
    { let _a1 = ((n.start) as i64); keep_run(e, _a1, end, false) };
    if (crate::source_vm::fill_index(header) == 0i64) {
        for r in (crate::gs_std_std::max__i64(e.floor.values, (((n.start).wrapping_add(1u32)) as i64)))..(end) {
            { let _a2 = crate::source_vm::slot(h, r); mark(e, h, _a2) };
        }
    } else { { for i in 0u32..(n.count) {
            let mut k: i64 = crate::source_vm::bitmap_offset(crate::value::payload(header), ((i) as i64));
            if ((k < 0i64) || ((((n.start) as i64)).wrapping_add(k) >= e.floor.values)) {
                { let _a3 = crate::source_vm::array_slot(h, n, ((i) as i64)); mark(e, h, _a3) };
            }
        } } }
}

pub fn mark_properties(e: &mut Evacuation, heap: &crate::source_vm::Heap, start: i64, count: i64) {
    for r in (crate::gs_std_std::max__i64(start, e.floor.properties))..((start).wrapping_add(count)) {
        let mut i: i64 = (r).wrapping_sub(e.floor.properties);
        if (e.properties[(i) as usize] == 0u32) {
            e.properties[(i) as usize] = 1u32;
            let mut p: crate::source_vm::Property = *(crate::source_vm::property_row(heap, r));
            { let _a0 = p.key; mark(e, heap, _a0) };
            { let _a1 = p.value; mark(e, heap, _a1) };
        }
    }
}

pub fn mark_cont(e: &mut Evacuation, r: u32) {
    if (r == crate::value::no_row()) {
        return;
    }
    let mut i: i64 = (((r) as i64)).wrapping_sub(e.floor.conts);
    if ((i >= 0i64) && (e.conts[(i) as usize] == 0u32)) {
        e.conts[(i) as usize] = 1u32;
        (e.pending).push(((r) as i64));
    }
}

pub fn trace_cont(e: &mut Evacuation, heap: &crate::source_vm::Heap, r: i64) {
    match crate::continuations::cont_row(heap, r) {
        crate::continuations::Cont::Activation { a: x__a, } => {
            struct _Payload { a: crate::continuations::Activation, }
            let x = _Payload { a: x__a, };
            {
                { let _a0 = x.a.frames; let _a1 = x.a.frame_capacity; mark_conts(e, _a0, _a1) };
                { let _a2 = x.a.handlers; let _a3 = x.a.handler_capacity; mark_conts(e, _a2, _a3) };
                { let _a4 = ((x.a.values) as i64); let _a5 = ((x.a.capacity) as i64); mark_values(e, heap, _a4, _a5) };
            }
        },
        crate::continuations::Cont::Saved { h: x__h, } => {
            struct _Payload { h: crate::continuations::SavedHandler, }
            let x = _Payload { h: x__h, };
            {
                { let _a6 = x.h.value; mark(e, heap, _a6) };
            }
        },
        crate::continuations::Cont::Promise { p: x__p, } => {
            struct _Payload { p: crate::continuations::PromiseState, }
            let x = _Payload { p: x__p, };
            {
                { let _a7 = x.p.result; mark(e, heap, _a7) };
                { let _a8 = x.p.first; mark_cont(e, _a8) };
                { let _a9 = x.p.last; mark_cont(e, _a9) };
                { let _a10 = x.p.activation; mark_cont(e, _a10) };
            }
        },
        crate::continuations::Cont::Reaction { r: x__r, } => {
            struct _Payload { r: crate::continuations::Reaction, }
            let x = _Payload { r: x__r, };
            {
                { let _a11 = ((x.r.target) as i64); mark_object(e, _a11) };
                { let _a12 = x.r.next; mark_cont(e, _a12) };
                { let _a13 = x.r.success; mark(e, heap, _a13) };
                { let _a14 = x.r.failure; mark(e, heap, _a14) };
            }
        },
        crate::continuations::Cont::Frame { f: x__f, } => {
            struct _Payload { f: crate::continuations::SavedFrame, }
            let x = _Payload { f: x__f, };
            {
                { let _a15 = x.f.callee; mark(e, heap, _a15) };
                { let _a16 = x.f.receiver; mark(e, heap, _a16) };
                { let _a17 = x.f.input; mark(e, heap, _a17) };
                { let _a18 = x.f.output; mark(e, heap, _a18) };
            }
        },
    }
}

pub fn mark_conts(e: &mut Evacuation, first: u32, capacity: u32) {
    if ((capacity == 0u32) || (first == crate::value::no_row())) {
        return;
    }
    for k in 0u32..(capacity) {
        { let _a0 = (first).wrapping_add(k); mark_cont(e, _a0) };
    }
}

pub fn mark_frame(e: &mut Evacuation, heap: &crate::source_vm::Heap, f: &crate::source_vm::Frame) {
    { let _a0 = f.callee; mark(e, heap, _a0) };
    { let _a1 = f.receiver; mark(e, heap, _a1) };
    { let _a2 = f.input; mark(e, heap, _a2) };
    { let _a3 = f.output; mark(e, heap, _a3) };
}

pub fn mark_range(e: &mut Evacuation, row: i64, count: i64) {
    for r in (crate::gs_std_std::max__i64(row, e.floor.nodes))..((row).wrapping_add(count)) {
        mark_object(e, r);
    }
}

pub fn mark_cells(e: &mut Evacuation, heap: &crate::source_vm::Heap, resolved: i64) -> i64 {
    let mut at: i64 = resolved;
    while (at < ((e.cells).len() as i64)) {
        let mut c: i64 = e.cells[(at) as usize];
        at = (at).wrapping_add(1i64);
        let mut v: crate::value::Value = crate::value::js_undefined();
        if !({ let _a0 = ((crate::value::id(crate::source_vm::node(heap, c).value)) as i64); marked_node(&*(e), _a0) }) {
            v = cell_value(heap, c);
            mark(e, heap, v);
        }
        (e.kept_values).push(v);
    }
    return at;
}

pub fn cell_value(heap: &crate::source_vm::Heap, c: i64) -> crate::value::Value {
    let mut o: i64 = ((crate::value::id(crate::source_vm::node(heap, c).value)) as i64);
    let mut i: i64 = ((crate::source_vm::node(heap, c).length) as i64);
    let mut v: crate::value::Value = crate::source_vm::object_element(heap, o, i);
    if !(crate::value::is_hole(v)) {
        return v;
    }
    let mut k: crate::value::Value = crate::source_vm::node(heap, c).namespace_value;
    let mut found: crate::value::Value = crate::value::js_undefined();
    let mut hit: bool = false;
    if crate::value::is_string(k) {
        let mut w: i64 = crate::source_vm::key_word(k);
        if crate::source_vm::initialized(crate::source_vm::node(heap, o)) {
            let mut r: i64 = ((crate::source_vm::key_count(crate::source_vm::node(heap, o))) as i64);
            while ((r > 0i64) && !(hit)) {
                r = (r).wrapping_sub(1i64);
                let mut p: crate::source_vm::Property = crate::source_vm::dict_at(heap, o, r);
                if (crate::source_vm::key_word(p.key) == w) {
                    found = p.value;
                    hit = true;
                }
            }
        } else {
            let mut at: i64 = ((crate::source_vm::shape_id(crate::source_vm::node(heap, o))) as i64);
            while ((at != 0i64) && !(hit)) {
                let s: crate::source_vm::Shape = *(crate::source_vm::shape_row(heap, at));
                if (crate::source_vm::key_word(s.key) == w) {
                    found = { let _a0 = (((s.count).wrapping_sub(1u32)) as i64); crate::source_vm::slot_value(heap, o, _a0) };
                    hit = true;
                }
                at = ((s.parent) as i64);
            }
        }
    }
    if (!(hit) || crate::value::is_accessor(found)) {
        bbp_rt::goose_abort(&(b"reclamation could not read a mapped parameter" as &[u8])[..]);
    }
    return found;
}

pub fn detach_cells(e: &Evacuation, heap: &mut crate::source_vm::Heap) {
    for (_i0, &c) in (e.cells)[..].iter().enumerate() {
        let k: i64 = _i0 as i64;
        if !({ let _a1 = ((crate::value::id(crate::source_vm::node(&*(heap), c).value)) as i64); marked_node(e, _a1) }) {
            { let _a2 = e.kept_values[(k) as usize]; crate::source_vm::detach_cell(heap, c, _a2) };
        }
    }
}

pub fn number__ref_vec_u32(marks: &mut bbp_rt::ArenaVec<u32>) {
    let mut total: u32 = 0u32;
    for i in 0i64..((((marks).len() as i64)).wrapping_sub(1i64)) {
        let mut m: u32 = bbp_rt::idx_nobc(&(marks)[..], (i) as usize);
        marks[(i) as usize] = total;
        total = (total).wrapping_add((m & 1u32));
    }
    { let _ix0 = ((((marks).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs1 = total; marks[_ix0] = _rhs1; }
}

pub fn number__ref_vec_ValueBlock(blocks: &mut bbp_rt::ArenaVec<ValueBlock>) {
    let mut before: u32 = 0u32;
    for i in 0i64..(((blocks).len() as i64)) {
        blocks[(i) as usize].before = before;
        before = (before).wrapping_add(((crate::gs_std_std::popcount(blocks[(i) as usize].live)) as u32));
    }
}

pub fn number_units(blocks: &mut bbp_rt::ArenaVec<ValueBlock>) {
    let mut stop: u32 = 0u32;
    let mut total: u32 = 0u32;
    for i in 0i64..(((blocks).len() as i64)) {
        let word: &mut ValueBlock = &mut blocks[(i) as usize];
        if (i < ((stop) as i64)) {
            word.live = 18446744073709551615u64;
        }
        stop = crate::gs_std_std::max__u32(stop, word.before);
        word.before = total;
        total = (total).wrapping_add(((crate::gs_std_std::popcount(word.live)) as u32));
    }
}

pub fn first_gap(marks: &[u32], floor: i64) -> i64 {
    for i in 0i64..((((marks).len() as i64)).wrapping_sub(1i64)) {
        if (bbp_rt::idx_nobc(&(marks)[..], ((i).wrapping_add(1i64)) as usize) == bbp_rt::idx_nobc(&(marks)[..], (i) as usize)) {
            return (floor).wrapping_add(i);
        }
    }
    return ((floor).wrapping_add(((marks).len() as i64))).wrapping_sub(1i64);
}

#[inline(always)]
pub fn kept(marks: &[u32], floor: i64, r: i64) -> bool {
    return ((r < floor) || (marks[(((r).wrapping_sub(floor)).wrapping_add(1i64)) as usize] != marks[((r).wrapping_sub(floor)) as usize]));
}

#[inline(always)]
pub fn moved_row__cslice_u32_i64(marks: &[u32], floor: i64, r: i64) -> i64 {
    return if (r < floor) {
        r
    } else { (floor).wrapping_add(((marks[((r).wrapping_sub(floor)) as usize]) as i64)) };
}

pub fn slide_values(e: &Evacuation, rows: &mut bbp_rt::ArenaVec<crate::value::Value>) {
    let mut floor: i64 = e.floor.values;
    for r in 0i64..(floor) {
        relink__cref_Evacuation_ref_Value(e, &mut rows[(r) as usize]);
    }
    let mut dest: i64 = floor;
    {
        let mut _fi0: usize = 0;
        while _fi0 < (e.values).len() {
            let _cur1 = _fi0; _fi0 += 1;
            let word: ValueBlock = (e.values)[_cur1];
            let i: i64 = _cur1 as i64;
            let mut mask: u64 = word.live;
            if (mask == 18446744073709551615u64) {
                let mut from: i64 = (floor).wrapping_add((i).wrapping_shl((6i64) as u32));
                if (dest != from) {
                    (rows)[..].copy_within((from) as usize..((from).wrapping_add(64i64)) as usize, (dest) as usize);
                }
                if !(word.scalar) {
                    for r in (dest)..((dest).wrapping_add(64i64)) {
                        relink__cref_Evacuation_ref_Value(e, &mut rows[(r) as usize]);
                    }
                }
                dest = (dest).wrapping_add(64i64);
                continue;
            }
            while (mask != 0u64) {
                let mut r: i64 = ((floor).wrapping_add((i).wrapping_shl((6i64) as u32))).wrapping_add(crate::gs_std_std::ctz(mask));
                if (r != dest) {
                    { let _ix2 = (dest) as usize; let _rhs3 = rows[(r) as usize]; rows[_ix2] = _rhs3; }
                }
                relink__cref_Evacuation_ref_Value(e, &mut rows[(dest) as usize]);
                dest = (dest).wrapping_add(1i64);
                mask &= (mask).wrapping_sub(1u64);
            }
        }
    }
    (rows).truncate_checked((dest) as usize);
}

#[inline(always)]
pub fn relink__cref_Evacuation_ref_Value(e: &Evacuation, v: &mut crate::value::Value) -> bool {
    if ((((crate::value::payload((*v))) as i64) < e.stable) && !(crate::value::is_accessor((*v)))) {
        return false;
    }
    return relocate(e, v);
}

pub fn relocate(evac: &Evacuation, v: &mut crate::value::Value) -> bool {
    let e: &Evacuation = evac_view(evac);
    match crate::value::parts((*v)) {
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            if (((x.o) as i64) >= e.floor.nodes) {
                let mut r: u32 = { let _a0 = x.o; node_link(e, _a0) };
                if (r != x.o) {
                    *v = crate::value::object(((r) as i64));
                    return true;
                }
            }
        },
        crate::value::ValueParts::Symbol { .. } => {
            let mut o: i64 = crate::source_vm::symbol_node((*v));
            if (o >= e.floor.nodes) {
                let mut r: u32 = { let _a1 = ((o) as u32); node_link(e, _a1) };
                if (((r) as i64) != o) {
                    *v = crate::source_vm::symbol_at(((r) as i64));
                    return true;
                }
            }
        },
        crate::value::ValueParts::BigInt { b: x__b, } => {
            struct _Payload { b: u32, }
            let x = _Payload { b: x__b, };
            if (((x.b) as i64) >= e.floor.strings) {
                let mut r: i64 = { let _a2 = e.floor.strings; let _a3 = ((x.b) as i64); link(&(e.strings)[..], _a2, _a3) };
                if (r != ((x.b) as i64)) {
                    *v = crate::value::bigint_value(((((r) as u32)) as i64));
                    return true;
                }
            }
        },
        crate::value::ValueParts::String { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            if (((x.s) as i64) >= e.floor.strings) {
                let mut r: i64 = { let _a4 = e.floor.strings; let _a5 = ((x.s) as i64); link(&(e.strings)[..], _a4, _a5) };
                if (r != ((x.s) as i64)) {
                    *v = crate::value::string_value(((((r) as u32)) as i64));
                    return true;
                }
            }
        },
        crate::value::ValueParts::Accessor { a: x__a, } => {
            struct _Payload { a: u32, }
            let x = _Payload { a: x__a, };
            if (((x.a) as i64) >= e.floor.accessors) {
                let mut r: i64 = { let _a6 = e.floor.accessors; let _a7 = ((x.a) as i64); link(&(e.accessors)[..], _a6, _a7) };
                if (r != ((x.a) as i64)) {
                    *v = crate::value::accessor_value(((((r) as u32)) as i64));
                    return true;
                }
            }
        },
        _ => {
        },
    }
    return false;
}

#[inline(always)]
pub fn evac_view(e: &Evacuation) -> &Evacuation {
    return e;
}

pub fn node_link(e: &Evacuation, r: u32) -> u32 {
    return (({ let _a0 = e.floor.nodes; link(&(e.nodes)[..], _a0, ((r) as i64)) }) as u32);
}

pub fn link(marks: &[u32], floor: i64, r: i64) -> i64 {
    if !(kept(marks, floor, r)) {
        bbp_rt::goose_abort(&(b"reclamation reached a link to a row it did not keep" as &[u8])[..]);
    }
    return moved_row__cslice_u32_i64(marks, floor, r);
}

pub fn expand_arrays(e: &mut Evacuation, h: &mut crate::source_vm::Heap) {
    crate::gs_std_std::sort__ArrayGrowth(&mut (e.growth)[..]);
    let mut extra: i64 = 0i64;
    for i in 0i64..(((e.growth).len() as i64)) {
        extra = (extra).wrapping_add(e.growth[(i) as usize].extra);
        e.growth[(i) as usize].extra = extra;
    }
    let mut end: i64 = ((h.values).len() as i64);
    if (extra > (4294967295i64).wrapping_sub(end)) {
        (e.growth).clear();
        return;
    }
    { let _rn0 = ((end).wrapping_add(extra)) as usize; let _rv1 = crate::value::js_hole(); (h.values).resize_with_val(_rn0, _rv1) };
    e.omitted = (e.omitted).wrapping_sub(extra);
    let mut i: i64 = ((e.growth).len() as i64);
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        let mut g: ArrayGrowth = e.growth[(i) as usize];
        let mut n: crate::source_vm::Node = { let _a2 = ((g.owner) as i64); *(crate::source_vm::node(&*(h), _a2)) };
        let mut start: i64 = { let _a3 = e.floor.values; let _a4 = ((g.start) as i64); moved_row__cslice_ValueBlock_i64(&(e.values)[..], _a3, _a4) };
        n.start = ((start) as u32);
        let mut prefix: u32 = crate::gs_std_std::min__u32(n.count, 32u32);
        let mut header: crate::value::Value = crate::source_vm::slot(&*(h), start);
        let mut saved: i64 = (crate::gs_std_std::popcount(((crate::value::payload(header)) as u64))).wrapping_sub(1i64);
        let mut after: i64 = ((start).wrapping_add(((prefix) as i64))).wrapping_sub(saved);
        (h.values)[..].copy_within((after) as usize..(end) as usize, ((after).wrapping_add(extra)) as usize);
        end = start;
        let mut before: i64 = if (i == 0i64) {
            0i64
        } else { e.growth[((i).wrapping_sub(1i64)) as usize].extra };
        let mut plain: bool = ((extra).wrapping_sub(before) == saved);
        extra = before;
        let mut dest: i64 = (start).wrapping_add(before);
        let mut index: i64 = crate::source_vm::fill_index(header);
        if (index != 0i64) {
            let mut at: u32 = h.fills[((index).wrapping_sub(1i64)) as usize].start;
            for j in 0i64..((saved).wrapping_add(1i64)) {
                relink__cref_Evacuation_ref_Value(&*(e), &mut h.filled[((((at) as i64)).wrapping_add(j)) as usize]);
            }
        }
        let mut mask: u32 = 0u32;
        let mut items: bbp_rt::InlineVec<crate::value::Value, 32> = bbp_rt::InlineVec::new();
        for j in 0u32..(prefix) {
            let mut v: crate::value::Value = { let _a5: crate::source_vm::Node = *(&n); crate::source_vm::array_slot(&*(h), &_a5, ((j) as i64)) };
            if (!(plain) && crate::value::is_hole(v)) {
                mask |= (1u32).wrapping_shl((j) as u32);
            } else {
                (items).push(v);
            }
        }
        if plain {
            { let _a6 = ((g.owner) as i64); crate::source_vm::node_mut(h, _a6) }.function &= 4294967279u32;
        } else {
            { let _a7 = crate::source_vm::bitmap_header(mask, 0i64); crate::source_vm::set_slot(h, dest, _a7) };
        }
        let mut first: i64 = if plain {
            dest
        } else { (dest).wrapping_add(1i64) };
        for (_i8, &v) in (items)[..].iter().enumerate() {
            let j: i64 = _i8 as i64;
            { let _a9 = (first).wrapping_add(j); crate::source_vm::set_slot(h, _a9, v) };
        }
    }
}

#[inline(always)]
pub fn moved_row__cslice_ValueBlock_i64(blocks: &[ValueBlock], floor: i64, r: i64) -> i64 {
    if (r < floor) {
        return r;
    }
    let mut index: i64 = (r).wrapping_sub(floor);
    let word: ValueBlock = *(&blocks[((index).wrapping_shr((6i64) as u32)) as usize]);
    let mut mask: u64 = ((1u64).wrapping_shl(((index & 63i64)) as u32)).wrapping_sub(1u64);
    return ((floor).wrapping_add(((word.before) as i64))).wrapping_add(crate::gs_std_std::popcount((word.live & mask)));
}

pub fn slide_fills(e: &Evacuation, h: &mut crate::source_vm::Heap) {
    let mut entries: i64 = 0i64;
    let mut slots: i64 = 0i64;
    for _i0 in 0..(h.fills).len() {
        let x = h.fills[_i0];
        let i: i64 = _i0 as i64;
        if ((((x.owner) as i64) >= ((h.nodes).len() as i64)) || !({ let _a1 = e.floor.nodes; let _a2 = ((x.owner) as i64); kept(&(e.nodes)[..], _a1, _a2) })) {
            continue;
        }
        let n: crate::source_vm::Node = *({ let _a3 = ((x.owner) as i64); crate::source_vm::node(&*(h), _a3) });
        if !(crate::source_vm::bitmap_array(&n)) {
            continue;
        }
        let mut start: i64 = { let _a4 = ((n.start) as i64); moved_value(e, _a4) };
        let mut header: crate::value::Value = crate::source_vm::slot(&*(h), start);
        if (crate::source_vm::fill_index(header) != (i).wrapping_add(1i64)) {
            continue;
        }
        let mut used: bool = false;
        for j in 0i64..(crate::gs_std_std::popcount(((crate::value::payload(header)) as u64))) {
            if !(crate::value::is_hole(h.filled[((((x.start) as i64)).wrapping_add(j)) as usize])) {
                used = true;
                break;
            }
        }
        if !(used) {
            { let _a5 = crate::source_vm::bitmap_header(crate::value::payload(header), 0i64); crate::source_vm::set_slot(h, start, _a5) };
            continue;
        }
        { let _ix6 = (entries) as usize; let _rhs7 = crate::source_vm::ArrayFill { owner: { let _a8 = x.owner; node_link(e, _a8) }, start: ((slots) as u32), }; h.fills[_ix6] = _rhs7; }
        entries = (entries).wrapping_add(1i64);
        { let _a9 = crate::source_vm::bitmap_header(crate::value::payload(header), entries); crate::source_vm::set_slot(h, start, _a9) };
        for j in 0i64..(crate::gs_std_std::popcount(((crate::value::payload(header)) as u64))) {
            { let _ix10 = (slots) as usize; let _rhs11 = h.filled[((((x.start) as i64)).wrapping_add(j)) as usize]; h.filled[_ix10] = _rhs11; }
            relink__cref_Evacuation_ref_Value(e, &mut h.filled[(slots) as usize]);
            slots = (slots).wrapping_add(1i64);
        }
    }
    (h.fills).truncate_checked((entries) as usize);
    (h.filled).truncate_checked((slots) as usize);
}

#[inline(always)]
pub fn moved_value(e: &Evacuation, r: i64) -> i64 {
    let mut row: i64 = { let _a0 = e.floor.values; moved_row__cslice_ValueBlock_i64(&(e.values)[..], _a0, r) };
    if ((((e.growth).len() as i64) == 0i64) || (r <= ((e.growth[(0i64) as usize].start) as i64))) {
        return row;
    }
    let mut lo: i64 = 0i64;
    let mut hi: i64 = ((e.growth).len() as i64);
    while ((lo).wrapping_add(1i64) < hi) {
        let mut mid: i64 = ((lo).wrapping_add(hi) / 2i64);
        if (((e.growth[(mid) as usize].start) as i64) < r) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    return (row).wrapping_add(e.growth[(lo) as usize].extra);
}

pub fn slide_nodes(e: &Evacuation, h: &mut crate::source_vm::Heap) {
    let mut floor: i64 = e.floor.nodes;
    let marks: &[u32] = &(e.nodes)[..];
    for r in 0i64..(floor) {
        relink__cref_Evacuation_ref_Node(e, &mut h.nodes[(r) as usize], &mut (h.extras)[..]);
    }
    for r in (floor)..(((h.nodes).len() as i64)) {
        if !(kept(marks, floor, r)) {
            continue;
        }
        let mut to: i64 = moved_row__cslice_u32_i64(marks, floor, r);
        if (to != r) {
            { let _ix0 = (to) as usize; let _rhs1 = h.nodes[(r) as usize]; h.nodes[_ix0] = _rhs1; }
        }
        relink__cref_Evacuation_ref_Node(e, &mut h.nodes[(to) as usize], &mut (h.extras)[..]);
    }
    { let _rn2 = ({ let _a3 = ((h.nodes).len() as i64); moved_row__cslice_u32_i64(marks, floor, _a3) }) as usize; (h.nodes).truncate_checked(_rn2) };
    let mut dest: i64 = 0i64;
    for i in 0i64..(((h.extras).len() as i64)) {
        let mut x: crate::source_vm::NodeExtra = bbp_rt::idx_nobc(&(h.extras)[..], (i) as usize);
        if !({ let _a4 = ((x.owner) as i64); kept(marks, floor, _a4) }) {
            continue;
        }
        x.owner = (({ let _a5 = ((x.owner) as i64); moved_row__cslice_u32_i64(marks, floor, _a5) }) as u32);
        let n: &mut crate::source_vm::Node = &mut h.nodes[(x.owner) as usize];
        bbp_rt::goose_assert((crate::source_vm::extended(&*(n)) && (((n.link) as i64) == i)), 924);
        h.extras[(dest) as usize] = x;
        n.link = ((dest) as u32);
        dest = (dest).wrapping_add(1i64);
    }
    (h.extras).truncate_checked((dest) as usize);
}

pub fn relink__cref_Evacuation_ref_Node(e: &Evacuation, n: &mut crate::source_vm::Node, extras: &mut [crate::source_vm::NodeExtra]) -> bool {
    let mut changed: bool = relink__cref_Evacuation_ref_Value(e, &mut n.value);
    if (((n.kind == 0i8) && !(crate::source_vm::initialized(&*(n)))) && (crate::source_vm::key_count(&*(n)) >= 3u32)) {
        for i in (2i64)..(crate::gs_std_std::min__i64(crate::source_vm::inline_slots__cref_Node(&*(n)), ((crate::source_vm::key_count(&*(n))) as i64))) {
            let mut v: crate::value::Value = crate::source_vm::inline_field(&*(n), i);
            if relink__cref_Evacuation_ref_Value(e, &mut v) {
                crate::source_vm::store_extra(n, i, v);
                changed = true;
            }
        }
    }
    let mut moved: bool = if weak_payload(&*(n)) {
        relink_weak(e, &mut n.namespace_value)
    } else { relink__cref_Evacuation_ref_Value(e, &mut n.namespace_value) };
    changed = (moved || changed);
    let mut tags: u8 = crate::source_vm::link_tags(&*(n));
    if crate::source_vm::packed_pair(&*(n)) {
        let mut parent: u32 = { let _a0 = (n.link & 65535u32); node_link(e, _a0) };
        let mut meta: crate::value::Value = crate::source_vm::metadata(&*(n), &*(extras));
        relink__cref_Evacuation_ref_Value(e, &mut meta);
        changed = ({ let _a1 = (((parent | (crate::value::payload(meta)).wrapping_shl((16i64) as u32))) as i64); reseat(&mut n.link, _a1) } || changed);
    } else if ((tags & 48u8) == 32u8) {
        if crate::source_vm::extended(&*(n)) {
            let p: &mut u32 = &mut extras[(n.link) as usize].parent;
            changed = ({ let _a2 = ((node_link(e, (*p))) as i64); reseat(p, _a2) } || changed);
        } else {
            changed = ({ let _a3 = (({ let _a4 = n.link; node_link(e, _a4) }) as i64); reseat(&mut n.link, _a3) } || changed);
        }
    }
    if (!(crate::source_vm::packed_pair(&*(n))) && ((tags & 128u8) != 0u8)) {
        let mut v: crate::value::Value = crate::source_vm::metadata(&*(n), &*(extras));
        if relink__cref_Evacuation_ref_Value(e, &mut v) {
            if crate::source_vm::extended(&*(n)) {
                { let _ix5 = (n.link) as usize; let _rhs6 = crate::value::payload(v); extras[_ix5].meta = _rhs6; }
            } else {
                n.link = crate::value::payload(v);
            }
            changed = true;
        }
    }
    if crate::snapshot::has_values(&*(n)) {
        changed = ({ let _a7 = { let _a8 = ((n.start) as i64); moved_value(e, _a8) }; reseat(&mut n.start, _a7) } || changed);
    }
    if crate::snapshot::shaped(&*(n)) {
        changed = ({ let _a9 = { let _a10 = ((n.keys) as i64); moved_value(e, _a10) }; reseat(&mut n.keys, _a9) } || changed);
    } else if crate::snapshot::record_run(&*(n)) {
        changed = ({ let _a11 = { let _a12 = e.floor.properties; let _a13 = ((n.keys) as i64); moved_row__cslice_u32_i64(&(e.properties)[..], _a12, _a13) }; reseat(&mut n.keys, _a11) } || changed);
    }
    if ((n.kind == 20i8) || (n.kind == 21i8)) {
        changed = ({ let _a14 = (({ let _a15 = n.function; cont_link(e, _a15) }) as i64); reseat(&mut n.function, _a14) } || changed);
    }
    return changed;
}

pub fn relink_weak(e: &Evacuation, v: &mut crate::value::Value) -> bool {
    let mut dead: bool = match crate::value::parts((*v)) {
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            !({ let _a0 = e.floor.nodes; let _a1 = ((x.o) as i64); kept(&(e.nodes)[..], _a0, _a1) })
        },
        crate::value::ValueParts::Symbol { .. } => ((crate::source_vm::symbol_node((*v)) >= 0i64) && !({ let _a2 = e.floor.nodes; let _a3 = crate::source_vm::symbol_node((*v)); kept(&(e.nodes)[..], _a2, _a3) })),
        crate::value::ValueParts::String { s: x__s, } => {
            struct _Payload { s: u32, }
            let x = _Payload { s: x__s, };
            !({ let _a4 = e.floor.strings; let _a5 = ((x.s) as i64); kept(&(e.strings)[..], _a4, _a5) })
        },
        crate::value::ValueParts::BigInt { b: x__b, } => {
            struct _Payload { b: u32, }
            let x = _Payload { b: x__b, };
            !({ let _a6 = e.floor.strings; let _a7 = ((x.b) as i64); kept(&(e.strings)[..], _a6, _a7) })
        },
        _ => false,
    };
    if dead {
        *v = crate::value::js_undefined();
        return true;
    }
    return relink__cref_Evacuation_ref_Value(e, v);
}

pub fn reseat(x: &mut u32, to: i64) -> bool {
    if ((((*x)) as i64) == to) {
        return false;
    }
    *x = ((to) as u32);
    return true;
}

pub fn cont_link(e: &Evacuation, r: u32) -> u32 {
    return if (r == crate::value::no_row()) {
        r
    } else { (({ let _a0 = e.floor.conts; link(&(e.conts)[..], _a0, ((r) as i64)) }) as u32) };
}

pub fn compact_buffers(h: &mut crate::source_vm::Heap) {
    let mut cursor: i64 = 0i64;
    let mut written: i64 = 0i64;
    for i in 0i64..(((h.nodes).len() as i64)) {
        if (crate::source_vm::node(&*(h), i).kind != 37i8) {
            continue;
        }
        let mut at: i64 = ((crate::source_vm::node(&*(h), i).start) as i64);
        let mut len: i64 = ((crate::source_vm::node(&*(h), i).length) as i64);
        let mut used: i64 = crate::gs_std_std::min__i64(len, crate::gs_std_std::max__i64(0i64, (((h.buffer_data).len() as i64)).wrapping_sub(at)));
        bbp_rt::goose_assert((cursor <= at), 802);
        if (cursor < at) {
            for j in 0i64..(used) {
                { let _ix0 = ((cursor).wrapping_add(j)) as usize; let _rhs1 = h.buffer_data[((at).wrapping_add(j)) as usize]; h.buffer_data[_ix0] = _rhs1; }
            }
            crate::source_vm::node_mut(h, i).start = ((cursor) as u32);
        }
        if (used > 0i64) {
            written = (cursor).wrapping_add(used);
        }
        cursor = (cursor).wrapping_add(len);
    }
    h.buffer_end = cursor;
    (h.buffer_data).truncate_checked((written) as usize);
}

pub fn slide__Property(e: &Evacuation, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Property>, marks: &[u32], floor: i64, from: i64) -> i64 {
    let mut len: i64 = ((rows).len() as i64);
    for r in (from)..(floor) {
        relink__cref_Evacuation_ref_Property(e, &mut rows[(r) as usize]);
    }
    for r in (floor)..(len) {
        let mut i: i64 = (r).wrapping_sub(floor);
        if (marks[((i).wrapping_add(1i64)) as usize] != marks[(i) as usize]) {
            let mut to: i64 = (floor).wrapping_add(((bbp_rt::idx_nobc(&(marks)[..], (i) as usize)) as i64));
            if (to != r) {
                { let _ix0 = (to) as usize; let _rhs1 = rows[(r) as usize]; rows[_ix0] = _rhs1; }
            }
            relink__cref_Evacuation_ref_Property(e, &mut rows[(to) as usize]);
        }
    }
    let mut count: i64 = (floor).wrapping_add(((marks[((len).wrapping_sub(floor)) as usize]) as i64));
    (rows).truncate_checked((count) as usize);
    return (len).wrapping_sub(count);
}

pub fn relink__cref_Evacuation_ref_Property(e: &Evacuation, p: &mut crate::source_vm::Property) -> bool {
    let mut a: bool = relink__cref_Evacuation_ref_Value(e, &mut p.key);
    let mut b: bool = relink__cref_Evacuation_ref_Value(e, &mut p.value);
    return (a || b);
}

pub fn slide__Pair(e: &Evacuation, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Pair>, marks: &[u32], floor: i64, from: i64) -> i64 {
    let mut len: i64 = ((rows).len() as i64);
    for r in (from)..(floor) {
        relink__cref_Evacuation_ref_Pair(e, &mut rows[(r) as usize]);
    }
    for r in (floor)..(len) {
        let mut i: i64 = (r).wrapping_sub(floor);
        if (marks[((i).wrapping_add(1i64)) as usize] != marks[(i) as usize]) {
            let mut to: i64 = (floor).wrapping_add(((bbp_rt::idx_nobc(&(marks)[..], (i) as usize)) as i64));
            if (to != r) {
                { let _ix0 = (to) as usize; let _rhs1 = rows[(r) as usize]; rows[_ix0] = _rhs1; }
            }
            relink__cref_Evacuation_ref_Pair(e, &mut rows[(to) as usize]);
        }
    }
    let mut count: i64 = (floor).wrapping_add(((marks[((len).wrapping_sub(floor)) as usize]) as i64));
    (rows).truncate_checked((count) as usize);
    return (len).wrapping_sub(count);
}

pub fn relink__cref_Evacuation_ref_Pair(e: &Evacuation, p: &mut crate::source_vm::Pair) -> bool {
    let mut a: bool = relink__cref_Evacuation_ref_Value(e, &mut p.get);
    let mut b: bool = relink__cref_Evacuation_ref_Value(e, &mut p.set);
    return (a || b);
}

pub fn slide__Cont(e: &Evacuation, rows: &mut bbp_rt::ArenaVec<crate::continuations::Cont>, marks: &[u32], floor: i64, from: i64) -> i64 {
    let mut len: i64 = ((rows).len() as i64);
    for r in (from)..(floor) {
        relink__cref_Evacuation_ref_Cont(e, &mut rows[(r) as usize]);
    }
    for r in (floor)..(len) {
        let mut i: i64 = (r).wrapping_sub(floor);
        if (marks[((i).wrapping_add(1i64)) as usize] != marks[(i) as usize]) {
            let mut to: i64 = (floor).wrapping_add(((bbp_rt::idx_nobc(&(marks)[..], (i) as usize)) as i64));
            if (to != r) {
                { let _ix0 = (to) as usize; let _rhs1 = rows[(r) as usize]; rows[_ix0] = _rhs1; }
            }
            relink__cref_Evacuation_ref_Cont(e, &mut rows[(to) as usize]);
        }
    }
    let mut count: i64 = (floor).wrapping_add(((marks[((len).wrapping_sub(floor)) as usize]) as i64));
    (rows).truncate_checked((count) as usize);
    return (len).wrapping_sub(count);
}

pub fn relink__cref_Evacuation_ref_Cont(e: &Evacuation, c: &mut crate::continuations::Cont) -> bool {
    let mut changed: bool = false;
    let mut m: crate::continuations::Cont = match *(c) {
        crate::continuations::Cont::Activation { a: x__a, } => {
            struct _Payload { a: crate::continuations::Activation, }
            let x = _Payload { a: x__a, };
            {
                let mut a: crate::continuations::Activation = x.a;
                if (a.frame_capacity > 0u32) {
                    changed = ({ let _a0 = (({ let _a1 = a.frames; cont_link(e, _a1) }) as i64); reseat(&mut a.frames, _a0) } || changed);
                }
                if (a.handler_capacity > 0u32) {
                    changed = ({ let _a2 = (({ let _a3 = a.handlers; cont_link(e, _a3) }) as i64); reseat(&mut a.handlers, _a2) } || changed);
                }
                changed = ({ let _a4 = { let _a5 = ((a.values) as i64); moved_value(e, _a5) }; reseat(&mut a.values, _a4) } || changed);
                crate::continuations::Cont::Activation { a: a, }
            }
        },
        crate::continuations::Cont::Saved { h: x__h, } => {
            struct _Payload { h: crate::continuations::SavedHandler, }
            let x = _Payload { h: x__h, };
            {
                let mut h: crate::continuations::SavedHandler = x.h;
                changed = relink__cref_Evacuation_ref_Value(e, &mut h.value);
                crate::continuations::Cont::Saved { h: h, }
            }
        },
        crate::continuations::Cont::Promise { p: x__p, } => {
            struct _Payload { p: crate::continuations::PromiseState, }
            let x = _Payload { p: x__p, };
            {
                let mut p: crate::continuations::PromiseState = x.p;
                changed = relink__cref_Evacuation_ref_Value(e, &mut p.result);
                changed = ({ let _a6 = (({ let _a7 = p.first; cont_link(e, _a7) }) as i64); reseat(&mut p.first, _a6) } || changed);
                changed = ({ let _a8 = (({ let _a9 = p.last; cont_link(e, _a9) }) as i64); reseat(&mut p.last, _a8) } || changed);
                changed = ({ let _a10 = (({ let _a11 = p.activation; cont_link(e, _a11) }) as i64); reseat(&mut p.activation, _a10) } || changed);
                crate::continuations::Cont::Promise { p: p, }
            }
        },
        crate::continuations::Cont::Reaction { r: x__r, } => {
            struct _Payload { r: crate::continuations::Reaction, }
            let x = _Payload { r: x__r, };
            {
                let mut r: crate::continuations::Reaction = x.r;
                changed = { let _a12 = (({ let _a13 = r.target; node_link(e, _a13) }) as i64); reseat(&mut r.target, _a12) };
                changed = ({ let _a14 = (({ let _a15 = r.next; cont_link(e, _a15) }) as i64); reseat(&mut r.next, _a14) } || changed);
                changed = (relink__cref_Evacuation_ref_Value(e, &mut r.success) || changed);
                changed = (relink__cref_Evacuation_ref_Value(e, &mut r.failure) || changed);
                crate::continuations::Cont::Reaction { r: r, }
            }
        },
        crate::continuations::Cont::Frame { f: x__f, } => {
            struct _Payload { f: crate::continuations::SavedFrame, }
            let x = _Payload { f: x__f, };
            {
                let mut f: crate::continuations::SavedFrame = x.f;
                changed = relink__cref_Evacuation_ref_SavedFrame(e, &mut f);
                crate::continuations::Cont::Frame { f: f, }
            }
        },
    };
    if changed {
        *c = m;
    }
    return changed;
}

pub fn relink__cref_Evacuation_ref_SavedFrame(e: &Evacuation, f: &mut crate::continuations::SavedFrame) -> bool {
    let mut changed: bool = relink__cref_Evacuation_ref_Value(e, &mut f.callee);
    changed = (relink__cref_Evacuation_ref_Value(e, &mut f.receiver) || changed);
    changed = (relink__cref_Evacuation_ref_Value(e, &mut f.input) || changed);
    changed = (relink__cref_Evacuation_ref_Value(e, &mut f.output) || changed);
    return changed;
}

pub fn slide__Str(e: &Evacuation, rows: &mut bbp_rt::ArenaVec<crate::source_vm::Str>, marks: &[u32], floor: i64, from: i64) -> i64 {
    let mut len: i64 = ((rows).len() as i64);
    for r in (from)..(floor) {
        relink__cref_Evacuation_ref_Str(e, &mut rows[(r) as usize]);
    }
    for r in (floor)..(len) {
        let mut i: i64 = (r).wrapping_sub(floor);
        if (marks[((i).wrapping_add(1i64)) as usize] != marks[(i) as usize]) {
            let mut to: i64 = (floor).wrapping_add(((bbp_rt::idx_nobc(&(marks)[..], (i) as usize)) as i64));
            if (to != r) {
                { let _ix0 = (to) as usize; let _rhs1 = rows[(r) as usize]; rows[_ix0] = _rhs1; }
            }
            relink__cref_Evacuation_ref_Str(e, &mut rows[(to) as usize]);
        }
    }
    let mut count: i64 = (floor).wrapping_add(((marks[((len).wrapping_sub(floor)) as usize]) as i64));
    (rows).truncate_checked((count) as usize);
    return (len).wrapping_sub(count);
}

pub fn relink__cref_Evacuation_ref_Str(e: &Evacuation, s: &mut crate::source_vm::Str) -> bool {
    return { let _a0 = if s.wide {
        { let _a1 = e.floor.units; let _a2 = ((s.start) as i64); moved_row__cslice_ValueBlock_i64(&(e.units)[..], _a1, _a2) }
    } else { { let _a3 = e.floor.latin1; let _a4 = ((s.start) as i64); moved_row__cslice_ValueBlock_i64(&(e.latin1)[..], _a3, _a4) } }; reseat(&mut s.start, _a0) };
}

pub fn slide_text__u16(rows: &mut [u16], blocks: &[ValueBlock], floor: i64) -> i64 {
    let mut dest: i64 = floor;
    for (_i0, &word) in (blocks)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        let mut mask: u64 = word.live;
        while (mask != 0u64) {
            let mut offset: i64 = crate::gs_std_std::ctz(mask);
            let mut holes: u64 = !((mask).wrapping_shr((offset) as u32));
            let mut width: i64 = if (holes == 0u64) {
                64i64
            } else { crate::gs_std_std::ctz(holes) };
            let mut start: i64 = ((floor).wrapping_add((i).wrapping_shl((6i64) as u32))).wrapping_add(offset);
            if (dest != start) {
                (rows)[..].copy_within((start) as usize..((start).wrapping_add(width)) as usize, (dest) as usize);
            }
            dest = (dest).wrapping_add(width);
            if ((offset).wrapping_add(width) == 64i64) {
                break;
            }
            mask &= (18446744073709551615u64).wrapping_shl(((offset).wrapping_add(width)) as u32);
        }
    }
    return dest;
}

pub fn slide_text__u8(rows: &mut [u8], blocks: &[ValueBlock], floor: i64) -> i64 {
    let mut dest: i64 = floor;
    for (_i0, &word) in (blocks)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        let mut mask: u64 = word.live;
        while (mask != 0u64) {
            let mut offset: i64 = crate::gs_std_std::ctz(mask);
            let mut holes: u64 = !((mask).wrapping_shr((offset) as u32));
            let mut width: i64 = if (holes == 0u64) {
                64i64
            } else { crate::gs_std_std::ctz(holes) };
            let mut start: i64 = ((floor).wrapping_add((i).wrapping_shl((6i64) as u32))).wrapping_add(offset);
            if (dest != start) {
                (rows)[..].copy_within((start) as usize..((start).wrapping_add(width)) as usize, (dest) as usize);
            }
            dest = (dest).wrapping_add(width);
            if ((offset).wrapping_add(width) == 64i64) {
                break;
            }
            mask &= (18446744073709551615u64).wrapping_shl(((offset).wrapping_add(width)) as u32);
        }
    }
    return dest;
}

pub fn reindex(e: &Evacuation, heap: &mut crate::source_vm::Heap) {
    if (((heap.keys).len() as i64) == 0i64) {
        return;
    }
    let mut old: bbp_rt::ArenaVec<crate::source_vm::KeySlot> = bbp_rt::ArenaVec::new();
    for &k in (heap.keys)[..].iter() {
        if (k.row != crate::value::no_row()) {
            (old).push(k);
        }
    }
    for i in 0i64..(((heap.keys).len() as i64)) {
        { let _ix0 = (i) as usize; let _rhs1 = crate::source_vm::KeySlot { row: 4294967295u32, hash: 0u32, }; heap.keys[_ix0] = _rhs1; }
    }
    let mut count: i64 = 0i64;
    for &k in (old)[..].iter() {
        if !({ let _a2 = e.floor.strings; let _a3 = ((k.row) as i64); kept(&(e.strings)[..], _a2, _a3) }) {
            continue;
        }
        { let _a4 = (({ let _a5 = e.floor.strings; let _a6 = ((k.row) as i64); moved_row__cslice_u32_i64(&(e.strings)[..], _a5, _a6) }) as u32); let _a7 = k.hash; crate::source_vm::index_slot(&mut heap.keys, _a4, _a7) };
        count = (count).wrapping_add(1i64);
    }
    heap.interned = count;
    heap.image_written = true;
}

pub fn rewrite_job(evac: &Evacuation, owner: &mut crate::source_vm::Job<'_>) {
    let e: &Evacuation = evac_view(evac);
    
    
    relink__cref_Evacuation_ref_Value(e, &mut owner.heap.global);
    relink__cref_Evacuation_ref_Value(e, &mut owner.heap.call_method);
    relink__cref_Evacuation_ref_Value(e, &mut owner.heap.pending);
    relink__cref_Evacuation_ref_Value(e, &mut owner.heap.proxy_at);
    relink__cref_Evacuation_ref_Value(e, &mut owner.heap.proxy_key);
    relink__cref_Evacuation_ref_Value(e, &mut owner.heap.registry);
    if owner.heap.direct_export_valid {
        let n = owner.heap.direct_export_plan.items.len();
        for i in 0..n {
            relink__cref_Evacuation_ref_Value(e, &mut owner.heap.direct_export_plan.items[i].value);
            relink__cref_Evacuation_ref_Value(e, &mut owner.heap.direct_export_plan.items[i].tag);
            relink__cref_Evacuation_ref_Value(e, &mut owner.heap.direct_export_plan.items[i].token);
            relink__cref_Evacuation_ref_Value(e, &mut owner.heap.direct_export_plan.items[i].a);
            relink__cref_Evacuation_ref_Value(e, &mut owner.heap.direct_export_plan.items[i].b);
        }
    }
    for i in 0i64..(((owner.heap.shapes).len() as i64)) {
        relink__cref_Evacuation_ref_Value(e, &mut owner.heap.shapes[(i) as usize].key);
    }
    for i in 0i64..(((owner.heap.name_sites).len() as i64)) {
        { let _ix0 = (i) as usize; let _rhs1 = crate::source_vm::NameBlock { names: [crate::source_vm::NameSite { text: 4294967295u32, row: 4294967295u32, }; 8i64 as usize], done: crate::source_vm::CompletedDemandSite { epoch: 0u32, protocol: 0u32, gate: 0u32, shape: 0u32, parent: 4294967295u32, primitive: 4294967295u32, }, method: crate::source_vm::CompletedMethod { epoch: 0u32, key: 0u32, shape: 0u32, parent: 0u32, result: 0u32, op: 0u16, arity: 0u16, }, watch: [0u64; 2i64 as usize], }; owner.heap.name_sites[_ix0] = _rhs1; }
    }
    owner.heap.resolution.completed_epoch = 0u32;
    owner.heap.resolution.completed_end = 0i64;
    for i in 0i64..(((owner.heap.demand_sites).len() as i64)) {
        { let _ix2 = (i) as usize; let _rhs3 = crate::source_vm::DemandSite { set: 4294967295u32, protocol: 4294967295u32, position: 0.0f64, }; owner.heap.demand_sites[_ix2] = _rhs3; }
    }
    for i in 0i64..(((owner.heap.shape_sites_cache).len() as i64)) {
        { let _ix4 = (i) as usize; let _rhs5 = crate::source_vm::ShapeSite { key: -1i64, shape: 0u32, count: 0u32, attrs: 0u8, }; owner.heap.shape_sites_cache[_ix4] = _rhs5; }
    }
    for i in 0i64..(((owner.heap.field_cache).len() as i64)) {
        { let _ix6 = (i) as usize; let _rhs7 = crate::property_cache::FieldSite { value: crate::value::js_hole(), site: 4294967295u32, shape: 0u32, requested: 0u32, aux: 4294967295u32, aux2: 0u32, mode: 0u8, kind: 0i8, absent: false, }; owner.heap.field_cache[_ix6] = _rhs7; }
    }
    for i in 0i64..(((owner.heap.dictionary_sites).len() as i64)) {
        owner.heap.dictionary_sites[(i) as usize] = 0u32;
    }
    (owner.heap.dict_dir).clear();
    (owner.heap.dict_buckets).clear();
    crate::source_vm::invalidate_resolution_caches(owner.heap);
    for i in 0i64..(((owner.heap.initializers).len() as i64)) {
        { let _ix8 = (i) as usize; let _rhs9 = crate::construct_cache::Initializer { initializer: -1i64, function: -1i64, shape: 0u32, stamp: -1i64, revision: 0i64, ancestors: bbp_rt::InlineVec::new(), fields: bbp_rt::InlineVec::new(), }; owner.heap.initializers[_ix8] = _rhs9; }
    }
    for i in 0i64..(((owner.heap.transition_cache).len() as i64)) {
        owner.heap.transition_cache[(i) as usize] = 0u32;
    }
    for i in 0i64..(((owner.heap.constants).len() as i64)) {
        relink__cref_Evacuation_ref_Value(e, &mut owner.heap.constants[(i) as usize]);
    }
    for i in 0i64..(((owner.frames).len() as i64)) {
        relink__cref_Evacuation_ref_Frame(e, &mut owner.frames[(i) as usize]);
    }
    for i in 0i64..(((owner.locals).len() as i64)) {
        relink__cref_Evacuation_ref_Value(e, &mut owner.locals[(i) as usize]);
    }
    for i in 0i64..(((owner.operands).len() as i64)) {
        relink__cref_Evacuation_ref_Value(e, &mut owner.operands[(i) as usize]);
    }
    for i in 0i64..(((owner.handlers).len() as i64)) {
        relink__cref_Evacuation_ref_Value(e, &mut owner.handlers[(i) as usize].value);
    }
    relink__cref_Evacuation_ref_Value(e, &mut owner.result);
    relink__cref_Evacuation_ref_Value(e, &mut owner.lexicals);
    relink__cref_Evacuation_ref_Value(e, &mut owner.root_receiver);
    relink__cref_Evacuation_ref_Value(e, &mut owner.entry);
    relink__cref_Evacuation_ref_Value(e, &mut owner.rejection_observer);
    for i in 0i64..(((owner.effect_args).len() as i64)) {
        relink__cref_Evacuation_ref_Value(e, &mut owner.effect_args[(i) as usize]);
    }
    relink__cref_Evacuation_ref_Frame(e, &mut owner.effect_frame);
    for i in 0i64..(((owner.writes).len() as i64)) {
        relink_weak(e, &mut owner.writes[(i) as usize].object);
        relink__cref_Evacuation_ref_Value(e, &mut owner.writes[(i) as usize].key);
        if owner.logged_values {
            relink__cref_Evacuation_ref_Value(e, &mut owner.writes[(i) as usize].value);
        } else {
            relink_weak(e, &mut owner.writes[(i) as usize].value);
        }
    }
    let mut tasks: bbp_rt::ArenaVec<crate::continuations::Task> = bbp_rt::ArenaVec::new();
    for &t in (&mut (owner.queue)[(owner.queue_head) as usize..])[..].iter() {
        let mut u: crate::continuations::Task = t;
        u.target = { let _a10 = t.target; node_link(e, _a10) };
        if (t.thenable != crate::value::no_row()) {
            u.thenable = { let _a11 = t.thenable; node_link(e, _a11) };
        }
        relink__cref_Evacuation_ref_Value(e, &mut u.value);
        relink__cref_Evacuation_ref_Value(e, &mut u.callback);
        (tasks).push(u);
    }
    (owner.queue).clear();
    (owner.queue).append_slice(&(&(tasks)[..])[..]);
    owner.queue_head = 0i64;
    for i in 0i64..(((owner.rejections).len() as i64)) {
        { let _ix12 = (i) as usize; let _rhs13 = { let _a14 = bbp_rt::idx_nobc(&(owner.rejections)[..], (i) as usize); node_link(e, _a14) }; owner.rejections[_ix12] = _rhs13; }
    }
    for i in 0i64..(((owner.templates).len() as i64)) {
        { let _ix15 = (i) as usize; let _rhs16 = { let _a17 = owner.templates[(i) as usize].object; node_link(e, _a17) }; owner.templates[_ix15].object = _rhs16; }
    }
    for i in 0i64..(((owner.cell_rows).len() as i64)) {
        { let _ix18 = (i) as usize; let _rhs19 = { let _a20 = e.floor.nodes; let _a21 = owner.cell_rows[(i) as usize].row; moved_row__cslice_u32_i64(&(e.nodes)[..], _a20, _a21) }; owner.cell_rows[_ix18].row = _rhs19; }
    }
    for i in 0i64..(((owner.foreign).len() as i64)) {
        { let _ix22 = (i) as usize; let _rhs23 = (({ let _a24 = e.floor.nodes; let _a25 = ((bbp_rt::idx_nobc(&(owner.foreign)[..], (i) as usize)) as i64); moved_row__cslice_u32_i64(&(e.nodes)[..], _a24, _a25) }) as u32); owner.foreign[_ix22] = _rhs23; }
    }
}

pub fn relink__cref_Evacuation_ref_Frame(e: &Evacuation, f: &mut crate::source_vm::Frame) -> bool {
    let mut changed: bool = relink__cref_Evacuation_ref_Value(e, &mut f.callee);
    changed = (relink__cref_Evacuation_ref_Value(e, &mut f.receiver) || changed);
    changed = (relink__cref_Evacuation_ref_Value(e, &mut f.input) || changed);
    changed = (relink__cref_Evacuation_ref_Value(e, &mut f.output) || changed);
    return changed;
}

pub fn rehash_collections(heap: &mut crate::source_vm::Heap, owned: i64, moved: i64) {
    if (moved >= ((heap.nodes).len() as i64)) {
        return;
    }
    for o in (crate::gs_std_std::min__i64(owned, ((heap.nodes).len() as i64)))..(((heap.nodes).len() as i64)) {
        if ((crate::source_vm::node(&*(heap), o).kind != 35i8) || (crate::source_vm::node(&*(heap), o).count == 0u32)) {
            continue;
        }
        let mut n: crate::source_vm::Node = *(crate::source_vm::node(&*(heap), o));
        let mut flavor: i64 = ((n.length) as i64);
        let mut stride: i64 = crate::collections::entry_stride(flavor);
        let mut start: i64 = ((n.start) as i64);
        let mut used: i64 = ((n.function) as i64);
        let mut stale: bool = false;
        let mut p: i64 = 0i64;
        while (!(stale) && (p < used)) {
            let mut k: crate::value::Value = { let _a0 = (start).wrapping_add((p).wrapping_mul(stride)); crate::source_vm::slot(&*(heap), _a0) };
            match crate::value::parts(k) {
                crate::value::ValueParts::Object { o: x__o, } => {
                    struct _Payload { o: u32, }
                    let x = _Payload { o: x__o, };
                    {
                        stale = ((((x.o) as i64) >= moved) && !({ let _a1 = ((x.o) as i64); crate::collections::keyword_key(&*(heap), _a1) }));
                    }
                },
                crate::value::ValueParts::Symbol { .. } => {
                    stale = (crate::source_vm::symbol_node(k) >= moved);
                },
                _ => {
                },
            }
            p = (p).wrapping_add(1i64);
        }
        if stale {
            crate::collections::reindex_run(heap, o);
            heap.rehashes = (heap.rehashes).wrapping_add(1i64);
        }
    }
}

#[inline(always)]
pub const fn reclaim_interval() -> i64 {
    return 4096i64;
}

pub fn reach(e: &mut Evacuation, heap: &crate::source_vm::Heap, mut v: crate::value::Value) {
    let mut lengths: crate::source_vm::Tops = crate::source_vm::tops(heap);
    { let _rn0 = ((lengths.nodes).wrapping_add(1i64)) as usize; let _rv1 = 0u32; (e.nodes).resize_with_val(_rn0, _rv1) };
    { let _rn2 = (((lengths.values / 64i64)).wrapping_add(1i64)) as usize; let _rv3 = ValueBlock { live: 0u64, before: 0u32, scalar: false, }; (e.values).resize_with_val(_rn2, _rv3) };
    { let _rn4 = ((lengths.properties).wrapping_add(1i64)) as usize; let _rv5 = 0u32; (e.properties).resize_with_val(_rn4, _rv5) };
    { let _rn6 = ((lengths.strings).wrapping_add(1i64)) as usize; let _rv7 = 0u32; (e.strings).resize_with_val(_rn6, _rv7) };
    { let _rn8 = (((lengths.units / 64i64)).wrapping_add(1i64)) as usize; let _rv9 = ValueBlock { live: 0u64, before: 0u32, scalar: false, }; (e.units).resize_with_val(_rn8, _rv9) };
    { let _rn10 = (((lengths.latin1 / 64i64)).wrapping_add(1i64)) as usize; let _rv11 = ValueBlock { live: 0u64, before: 0u32, scalar: false, }; (e.latin1).resize_with_val(_rn10, _rv11) };
    { let _rn12 = ((lengths.accessors).wrapping_add(1i64)) as usize; let _rv13 = 0u32; (e.accessors).resize_with_val(_rn12, _rv13) };
    { let _rn14 = ((lengths.conts).wrapping_add(1i64)) as usize; let _rv15 = 0u32; (e.conts).resize_with_val(_rn14, _rv15) };
    mark(e, heap, v);
    let mut resolved: i64 = 0i64;
    while true {
        while ((((e.work).len() as i64) > 0i64) || (((e.pending).len() as i64) > 0i64)) {
            while (((e.work).len() as i64) > 0i64) {
                let mut o: i64 = (e.work).pop_nobc();
                trace_node(e, heap, o);
            }
            while (((e.pending).len() as i64) > 0i64) {
                let mut r: i64 = (e.pending).pop_nobc();
                trace_cont(e, heap, r);
            }
        }
        if (resolved == ((e.cells).len() as i64)) {
            break;
        }
        while (resolved < ((e.cells).len() as i64)) {
            { let _a16 = ((crate::value::id({ let _a17 = bbp_rt::idx_nobc(&(e.cells)[..], (resolved) as usize); crate::source_vm::node(heap, _a17) }.value)) as i64); mark_object(e, _a16) };
            resolved = (resolved).wrapping_add(1i64);
        }
    }
}

