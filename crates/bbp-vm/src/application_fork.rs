// Emitted from crates/big-boy-pants-js/src/application_fork.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Header {
    pub snapshot: crate::snapshot::Header,
    pub omitted: i64,
    pub fills: i64,
    pub filled: i64,
    pub base: [i64; 28],
    pub templates: i64,
    pub cold: i64,
}
unsafe impl bbp_rt::Pod for Header {}
impl Default for Header {
    fn default() -> Self {
        Self {
            snapshot: crate::snapshot::Header::default(),
            omitted: 0i64,
            fills: 0i64,
            filled: 0i64,
            base: [0i64; 28],
            templates: 0i64,
            cold: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Body {
    pub start: u32,
    pub cold: u32,
}
unsafe impl bbp_rt::Pod for Body {}
impl Default for Body {
    fn default() -> Self {
        Self {
            start: 0u32,
            cold: 0u32,
        }
    }
}

pub const scratch: i64 = 262144i64;

pub fn collection_bytes(h: &crate::source_vm::Heap, mut floor: crate::source_vm::Tops) -> i64 {
    let mut t: crate::source_vm::Tops = crate::source_vm::tops(h);
    let mut nodes: i64 = (t.nodes).wrapping_sub(floor.nodes);
    let mut conts: i64 = (t.conts).wrapping_sub(floor.conts);
    let mut rows: i64 = ((((nodes).wrapping_add(conts)).wrapping_add((t.properties).wrapping_sub(floor.properties))).wrapping_add((t.strings).wrapping_sub(floor.strings))).wrapping_add((t.accessors).wrapping_sub(floor.accessors));
    let mut blocks: i64 = (((((t.values).wrapping_sub(floor.values) / 64i64)).wrapping_add(((t.units).wrapping_sub(floor.units) / 64i64))).wrapping_add(((t.latin1).wrapping_sub(floor.latin1) / 64i64))).wrapping_add(3i64);
    let mut maps: i64 = ((4i64).wrapping_mul((rows).wrapping_add(5i64))).wrapping_add((((bbp_rt::bytes_of(&([crate::reclaim::ValueBlock { live: 0u64, before: 0u32, scalar: false, }])[..])).len() as i64)).wrapping_mul(blocks));
    let mut pending: i64 = ((8i64).wrapping_mul((nodes).wrapping_add(conts))).wrapping_add(((8i64).wrapping_add(((bbp_rt::bytes_of(&([crate::value::js_undefined()])[..])).len() as i64))).wrapping_mul(nodes));
    let mut weak: i64 = (((8i64).wrapping_mul((t.values / 5i64))).wrapping_add(floor.values)).wrapping_add((4i64).wrapping_mul(t.nodes));
    let mut growth: i64 = 0i64;
    if (h.omitted > floor.omitted) {
        for &n in (h.nodes)[..].iter() {
            if (!(crate::source_vm::bitmap_array(&n)) || (((n.start) as i64) < floor.values)) {
                continue;
            }
            let mut header: crate::value::Value = h.values[(n.start) as usize];
            if ((n.count > 32u32) || (crate::source_vm::fill_index(header) != 0i64)) {
                growth = (growth).wrapping_add((((bbp_rt::bytes_of(&([crate::reclaim::ArrayGrowth { start: 0u32, owner: 0u32, extra: 0i64, }])[..])).len() as i64)).wrapping_add((8i64).wrapping_mul((crate::gs_std_std::popcount(((crate::value::payload(header)) as u64))).wrapping_sub(1i64))));
            }
        }
    }
    return ((((((maps).wrapping_add(pending)).wrapping_add(weak)).wrapping_add(growth)).wrapping_add((8i64).wrapping_mul(h.interned))).wrapping_add(((bbp_rt::bytes_of(&(h.tokens)[..])).len() as i64))).wrapping_add(262144i64);
}

pub fn collect(heap: &mut crate::source_vm::Heap, mut floor: crate::source_vm::Tops, mut entry: crate::value::Value, lexicals: &mut crate::value::Value, sites: &mut bbp_rt::ArenaVec<crate::templates::TemplateSite>) {
    let mut job: crate::source_vm::Job<'_> = crate::source_vm::Job { heap: heap, frames: bbp_rt::ArenaVec::new(), locals: bbp_rt::ArenaVec::new(), operands: bbp_rt::ArenaVec::new(), writes: bbp_rt::ArenaVec::new(), status: crate::vm::Status::Ready, result: crate::value::js_undefined(), handlers: bbp_rt::ArenaVec::new(), fault: crate::source_vm::Fault::None, fault_pc: -1i64, fault_function: -1i64, fault_opcode: -1i64, thrown: false, lexicals: (*lexicals), steps: 0i64, claimed: false, registered: false, effects_enabled: false, effect_pending: false, effect_kind: -1i64, helpers_enabled: false, protected_nodes: 0i64, owned_nodes: 0i64, foreign: bbp_rt::ArenaVec::new(), root_receiver: crate::value::js_undefined(), gensym_prefix: bbp_rt::ArenaVec::new(), gensym_next: 0i64, gensym_log: bbp_rt::ArenaVec::new(), cancelling: false, detail: bbp_rt::ArenaVec::new(), effect_args: [crate::value::js_undefined(); 8i64 as usize], effect_count: 0i64, effect_frame: crate::source_vm::Frame { function: -1i64, pc: -1i64, local_base: 0i64, operand_base: 0i64, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::None, }, cell_rows: bbp_rt::ArenaVec::new(), cell_holder: 0i64, claims: 0i64, can_write_code: false, compiled_ops: 0i64, queue: bbp_rt::ArenaVec::new(), queue_head: 0i64, draining: false, defer_jobs: false, entry: crate::value::js_undefined(), rejections: bbp_rt::ArenaVec::new(), rejection_head: 0i64, rejection_observer: entry, inline_calls: false, floor: crate::source_vm::Tops { omitted: 0i64, nodes: 0i64, values: 0i64, properties: 0i64, units: 0i64, strings: 0i64, latin1: 0i64, shapes: 0i64, accessors: 0i64, conts: 0i64, }, reclaimable: false, pack_arrays: false, logged_values: false, templates: bbp_rt::ArenaVec::new(), aot_floor: 0i64, aot_exc: crate::value::js_hole(), };
    crate::reclaim::arm(&mut job);
    job.floor = floor;
    job.registered = true;
    job.heap.live_jobs = (job.heap.live_jobs).wrapping_add(1i64);
    (job.templates).append_slice(&(&(sites)[..])[..]);
    crate::reclaim::reclaim(&mut job);
    *lexicals = job.lexicals;
    (sites).clear();
    (sites).append_slice(&(&(job.templates)[..])[..]);
    crate::source_vm::retire(&mut job, false);
}

pub fn encode(heap: &crate::source_vm::Heap, mut entry: crate::value::Value, mut lexicals: crate::value::Value, sites: &[crate::templates::TemplateSite], mut base: [i64; 28], grant: i64, cap: i64, out: &mut bbp_rt::ArenaVec<u8>) -> bool {
    
    
    let mut roots: [crate::snapshot::Binding; 2] = bindings(entry, lexicals);
    let mut checkpoint: i64 = crate::source_vm::reserve_identity();
    let mut ends: [i64; 28] = crate::snapshot::heap_ends(heap, &(roots)[..]);
    if (bbp_rt::idx_nobc(&(ends)[..], (4i64) as usize) < bbp_rt::idx_nobc(&(base)[..], (4i64) as usize)) {
        return false;
    }
    let mut spare: i64 = ((((grant).wrapping_sub(crate::session_common::table_bytes(&heap.code, heap))).wrapping_sub(((bbp_rt::bytes_of(&(sites)[..])).len() as i64))).wrapping_sub(262144i64)).wrapping_sub((crate::source_vm::op_bytes()).wrapping_mul((bbp_rt::idx_nobc(&(ends)[..], (4i64) as usize)).wrapping_sub(bbp_rt::idx_nobc(&(base)[..], (4i64) as usize))));
    let mut bound: i64 = crate::gs_std_std::min__i64(cap, (spare).wrapping_sub((8i64).wrapping_mul(((heap.code.cold).len() as i64))));
    if ((bound <= 0i64) || (validation_bytes(ends) > spare)) {
        return false;
    }
    let mut ops: bbp_rt::ArenaVec<crate::source_vm::Op> = bbp_rt::ArenaVec::new();
    { let _a0 = bbp_rt::idx_nobc(&(base)[..], (4i64) as usize); crate::source_vm::export_ops(&heap.code, &mut ops, _a0) };
    let mut s: crate::snapshot::View<'_> = crate::snapshot::borrow(heap, &(ops)[..], &(roots)[..], checkpoint);
    if !({ let _a1: crate::snapshot::View<'_> = *(&s); compatible(&_a1, &(heap.code.ins)[..(bbp_rt::idx_nobc(&(base)[..], (4i64) as usize)) as usize], &(heap.code.cold)[..], sites, grant, base) }) {
        return false;
    }
    let mut header: Header = Header { snapshot: s.header, omitted: heap.omitted, fills: ((heap.fills).len() as i64), filled: ((heap.filled).len() as i64), base: base, templates: ((sites).len() as i64), cold: ((heap.code.cold).len() as i64), };
    let mut bodies: bbp_rt::ArenaVec<Body> = bbp_rt::ArenaVec::new();
    for (_i2, &offset) in (heap.code.cold)[..].iter().enumerate() {
        let id: i64 = _i2 as i64;
        { let _pv3 = Body { start: heap.code.functions[(id) as usize].start, cold: offset, }; (bodies).push(_pv3) };
    }
    if ((!({ let _a4: [Header; 1] = [header]; crate::service_image::pack_bounded__Header_2(out, &_a4[..], bound) }) || !(crate::service_image::pack_bounded__Body(out, &(bodies)[..], bound))) || !(crate::service_image::pack_bounded__TemplateSite(out, sites, bound))) {
        return false;
    }
    if !(crate::service_image::pack_bounded__u8(out, &(heap.code.source_bytes)[(bbp_rt::idx_nobc(&(base)[..], (0i64) as usize)) as usize..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Function(out, &(heap.code.functions)[(bbp_rt::idx_nobc(&(base)[..], (1i64) as usize)) as usize..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Value(out, &(heap.code.constants)[(bbp_rt::idx_nobc(&(base)[..], (2i64) as usize)) as usize..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__u32(out, &(heap.code.children)[(bbp_rt::idx_nobc(&(base)[..], (3i64) as usize)) as usize..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Op(out, &(ops)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__u16(out, &(heap.code.units)[(bbp_rt::idx_nobc(&(base)[..], (5i64) as usize)) as usize..], bound)) {
        return false;
    }
    if (!(crate::service_image::pack_bounded__Node(out, &(heap.nodes)[..], bound)) || !(crate::service_image::pack_bounded__NodeExtra(out, &(heap.extras)[..], bound))) {
        return false;
    }
    if ((!(crate::service_image::pack_bounded__Value(out, &(heap.values)[..], bound)) || !(crate::service_image::pack_bounded__ArrayFill(out, &(heap.fills)[..], bound))) || !(crate::service_image::pack_bounded__Value(out, &(heap.filled)[..], bound))) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Property(out, &(heap.properties)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__u16(out, &(heap.units)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Value(out, &(heap.constants)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__u8(out, &(heap.source_bytes)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__SourceRange(out, &(heap.source_ranges)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Binding(out, &(roots)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Str(out, &(heap.code.strings)[(bbp_rt::idx_nobc(&(base)[..], (14i64) as usize)) as usize..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Str(out, &(heap.strings)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__u8(out, s.latin1, bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Shape(out, &(heap.shapes)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Pair(out, &(heap.accessors)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__KeySlot(out, &(heap.keys)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Cont(out, &(heap.conts)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Site(out, &(heap.code.sites)[(bbp_rt::idx_nobc(&(base)[..], (21i64) as usize)) as usize..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__SiteSource(out, &(heap.code.site_sources)[(bbp_rt::idx_nobc(&(base)[..], (22i64) as usize)) as usize..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__u8(out, &(heap.code.site_records)[(bbp_rt::idx_nobc(&(base)[..], (23i64) as usize)) as usize..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Pattern(out, &(heap.code.patterns)[(bbp_rt::idx_nobc(&(base)[..], (24i64) as usize)) as usize..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__PatternOp(out, &(heap.code.pattern_ops)[(bbp_rt::idx_nobc(&(base)[..], (25i64) as usize)) as usize..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__u8(out, &(heap.buffer_data)[..], bound)) {
        return false;
    }
    if !(crate::service_image::pack_bounded__Location(out, &(heap.locations)[..], bound)) {
        return false;
    }
    return true;
}

pub fn bindings(mut entry: crate::value::Value, mut lexicals: crate::value::Value) -> [crate::snapshot::Binding; 2] {
    return [crate::snapshot::Binding { id: 0i64, generation: 1i64, value: entry, }, crate::snapshot::Binding { id: 1i64, generation: 1i64, value: lexicals, }];
}

pub fn validation_bytes(mut n: [i64; 28]) -> i64 {
    return crate::gs_std_std::max__i64(crate::gs_std_std::max__i64(crate::snapshot::code_scratch(bbp_rt::idx_nobc(&(n)[..], (4i64) as usize), bbp_rt::idx_nobc(&(n)[..], (21i64) as usize), bbp_rt::idx_nobc(&(n)[..], (25i64) as usize)), (bbp_rt::idx_nobc(&(n)[..], (15i64) as usize)).wrapping_add((9i64).wrapping_mul(bbp_rt::idx_nobc(&(n)[..], (6i64) as usize)))), crate::gs_std_std::max__i64(bbp_rt::idx_nobc(&(n)[..], (7i64) as usize), bbp_rt::idx_nobc(&(n)[..], (8i64) as usize)));
}

pub fn compatible(s: &crate::snapshot::View<'_>, prefix: &[crate::source_vm::Ins], cold: &[u32], sites: &[crate::templates::TemplateSite], room: i64, mut base: [i64; 28]) -> bool {
    let mut control: crate::snapshot::Control = crate::snapshot::Control { bytes: room, work: 67108864i64, visited: 0i64, error: crate::snapshot::Error::None, snapshot_bytes: 0i64, copied_bytes: 0i64, validation_peak: 0i64, capture_ns: 0i64, restore_ns: 0i64, };
    for &row in (s.conts)[..].iter() {
        match row {
            crate::continuations::Cont::Activation { .. } | crate::continuations::Cont::Frame { .. } | crate::continuations::Cont::Saved { .. } | crate::continuations::Cont::Reaction { .. } => {
                return false;
            },
            crate::continuations::Cont::Promise { p: x__p, } => {
                struct _Payload { p: crate::continuations::PromiseState, }
                let x = _Payload { p: x__p, };
                if (x.p.state == 0u8) {
                    return false;
                }
            },
        }
    }
    if !({ let _a0 = bbp_rt::idx_nobc(&(base)[..], (6i64) as usize); let _a1 = bbp_rt::idx_nobc(&(base)[..], (7i64) as usize); crate::snapshot::validate__View(s, &mut control, cold, true, prefix, _a0, _a1) }) {
        return false;
    }
    if ((((s.bindings).len() as i64) != 2i64) || !({ let _a2 = s.bindings[(0i64) as usize].value; crate::snapshot::object_of__View(s, _a2, 2i64) })) {
        return false;
    }
    let mut lex: crate::value::Value = s.bindings[(1i64) as usize].value;
    if (!(crate::value::is_undefined(lex)) && !(crate::snapshot::object_of__View(s, lex, 0i64))) {
        return false;
    }
    for &t in (sites)[..].iter() {
        if (((((((t.op) as i64) >= bbp_rt::idx_nobc(&(s.header.ends)[..], (4i64) as usize)) || ({ let _a3 = ((t.op) as i64); crate::snapshot::opcode_at(prefix, s.ops, _a3) } != 111u8)) || (((t.object) as i64) >= ((s.nodes).len() as i64))) || (s.nodes[(t.object) as usize].kind != 1i8)) || ((s.nodes[(t.object) as usize].function & 8u32) == 0u32)) {
            return false;
        }
    }
    return true;
}

pub fn install(data: &[u8], h: &mut crate::source_vm::Heap, mut entry: crate::value::Value, lexicals: &mut crate::value::Value, sites: &mut bbp_rt::ArenaVec<crate::templates::TemplateSite>, mut base: [i64; 28], grant: i64) -> bool {
    let mut room: i64 = ((((grant).wrapping_sub(7i64)).wrapping_sub(((data).len() as i64))).wrapping_sub(262144i64)).wrapping_sub((8i64).wrapping_mul(((h.code.cold).len() as i64)));
    let mut spare: i64 = ((room).wrapping_sub(crate::session_common::heap_table_bytes(&*(h)))).wrapping_sub(((bbp_rt::bytes_of(&(sites)[..])).len() as i64));
    if (spare < 0i64) {
        return crate::source_vm::memory(h);
    }
    let mut at: i64 = 0i64;
    let mut headers: bbp_rt::ArenaVec<Header> = bbp_rt::ArenaVec::new();
    if !(crate::service_image::read__Header(data, &mut at, 1i64, &mut headers, 0i64)) {
        return false;
    }
    let mut meta: Header = headers[(0i64) as usize];
    let mut header: crate::snapshot::Header = meta.snapshot;
    let mut n: [i64; 28] = header.ends;
    if (((((((((((((header.version != 20i64) || (header.extras < 0i64)) || (header.extras > bbp_rt::idx_nobc(&(n)[..], (6i64) as usize))) || (header.allocator != 1i64)) || (&(meta.base)[..] != &(base)[..])) || (meta.cold != ((h.code.cold).len() as i64))) || (meta.templates < 0i64)) || (meta.templates > bbp_rt::idx_nobc(&(n)[..], (4i64) as usize))) || (bbp_rt::idx_nobc(&(n)[..], (1i64) as usize) > 65536i64)) || !(crate::snapshot::same_bits(header.limits, h.limits))) || (bbp_rt::idx_nobc(&(n)[..], (13i64) as usize) != 2i64)) || (header.buffer_end < bbp_rt::idx_nobc(&(n)[..], (26i64) as usize))) || (header.buffer_end > crate::gs_std_std::min__i64(4294967295i64, h.limits.buffer_bytes))) {
        return false;
    }
    for (_i0, &count) in (n)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if ((count < bbp_rt::idx_nobc(&(base)[..], (i) as usize)) || (count > 8388608i64)) {
            return false;
        }
    }
    if (((((((meta.omitted < 0i64) || (meta.omitted > (8388608i64).wrapping_sub(bbp_rt::idx_nobc(&(n)[..], (7i64) as usize)))) || (meta.fills < 0i64)) || (meta.fills > bbp_rt::idx_nobc(&(n)[..], (6i64) as usize))) || (meta.filled < 0i64)) || (meta.filled > (bbp_rt::idx_nobc(&(n)[..], (7i64) as usize)).wrapping_add(meta.omitted))) || !(rows_fit(n, h.image, h.limits, meta.omitted))) {
        return false;
    }
    if ((((h.code.ins).len() as i64) < bbp_rt::idx_nobc(&(base)[..], (4i64) as usize)) || (((h.code.functions).len() as i64) < bbp_rt::idx_nobc(&(base)[..], (1i64) as usize))) {
        return false;
    }
    let mut suffix: i64 = (bbp_rt::idx_nobc(&(n)[..], (4i64) as usize)).wrapping_sub(bbp_rt::idx_nobc(&(base)[..], (4i64) as usize));
    let mut per_pc: i64 = (((((bbp_rt::bytes_of(&([crate::source_vm::Ins::Pop])[..])).len() as i64)).wrapping_add(1i64)).wrapping_add(((bbp_rt::bytes_of(&([crate::source_vm::DeepDepth { pc: 0u32, depth: 0i32, }])[..])).len() as i64))).wrapping_add(8i64);
    let mut decoded: i64 = ((per_pc).wrapping_mul(suffix)).wrapping_add(((4i64).wrapping_add(((bbp_rt::bytes_of(&([crate::source_vm::SpanMeta { offset: 0u32, base: 0u32, }])[..])).len() as i64))).wrapping_mul((bbp_rt::idx_nobc(&(n)[..], (1i64) as usize)).wrapping_sub(bbp_rt::idx_nobc(&(base)[..], (1i64) as usize))));
    let mut extra: i64 = ((((data).len() as i64)).wrapping_add((header.buffer_end).wrapping_sub(bbp_rt::idx_nobc(&(n)[..], (26i64) as usize)))).wrapping_add(crate::gs_std_std::max__i64(decoded, validation_bytes(n)));
    if (extra > spare) {
        return crate::source_vm::memory(h);
    }
    let mut span_end: i64 = ((h.code.spans).len() as i64);
    for (_i1, &f) in (h.code.functions)[..].iter().enumerate() {
        let id: i64 = _i1 as i64;
        if ((id < ((h.code.cold).len() as i64)) && (bbp_rt::idx_nobc(&(h.code.cold)[..], (id) as usize) != 0u32)) {
            continue;
        }
        if (((f.start) as i64) >= bbp_rt::idx_nobc(&(base)[..], (4i64) as usize)) {
            span_end = crate::gs_std_std::min__i64(span_end, ((h.code.span_meta[(id) as usize].offset) as i64));
        }
    }
    (h.code.spans).truncate_checked((span_end) as usize);
    { let _rn2 = (bbp_rt::idx_nobc(&(base)[..], (1i64) as usize)) as usize; (h.code.span_meta).truncate_checked(_rn2) };
    { let _rn3 = (bbp_rt::idx_nobc(&(base)[..], (1i64) as usize)) as usize; (h.code.heights).truncate_checked(_rn3) };
    h.code.decoded = bbp_rt::idx_nobc(&(base)[..], (1i64) as usize);
    { let _a4 = bbp_rt::idx_nobc(&(base)[..], (4i64) as usize); crate::source_vm::truncate_pcs(&mut h.code, _a4) };
    let mut bodies: bbp_rt::ArenaVec<Body> = bbp_rt::ArenaVec::new();
    if !({ let _a5 = meta.cold; crate::service_image::read__Body(data, &mut at, _a5, &mut bodies, 0i64) }) {
        return false;
    }
    let base_ins: i64 = bbp_rt::idx_nobc(&(base)[..], (4i64) as usize);
    for (_i6, &b) in (bodies)[..].iter().enumerate() {
        let id: i64 = _i6 as i64;
        let was_base_thawed: bool = (h.code.cold[(id) as usize] == 0u32)
            && (((h.code.functions[(id) as usize].start) as i64) < base_ins);
        if was_base_thawed {
            if (b.cold != 0u32) || (h.code.functions[(id) as usize].start != b.start) {
                return false;
            }
        } else if b.cold != 0u32 {
            if ((b.cold as i64) >= ((h.code.image).len() as i64))
                || ((h.code.cold[(id) as usize] != 0u32)
                    && ((h.code.cold[(id) as usize] != b.cold)
                        || (h.code.functions[(id) as usize].start != b.start)))
            {
                return false;
            }
        } else if ((b.start) as i64) < base_ins {
            return false;
        }
        { let _ix7 = (id) as usize; let _rhs8 = b.cold; h.code.cold[_ix7] = _rhs8; }
        { let _ix9 = (id) as usize; let _rhs10 = b.start; h.code.functions[_ix9].start = _rhs10; }
    }
    (sites).clear();
    if !({ let _a11 = meta.templates; crate::service_image::read__TemplateSite(data, &mut at, _a11, sites, 0i64) }) {
        return false;
    }
    let mut roots: bbp_rt::ArenaVec<crate::snapshot::Binding> = bbp_rt::ArenaVec::new();
    { let _rn12 = (bbp_rt::idx_nobc(&(base)[..], (0i64) as usize)) as usize; (h.code.source_bytes).truncate_checked(_rn12) };
    if !({ let _a13 = bbp_rt::idx_nobc(&(n)[..], (0i64) as usize); let _a14 = bbp_rt::idx_nobc(&(base)[..], (0i64) as usize); crate::service_image::read__u8(data, &mut at, _a13, &mut h.code.source_bytes, _a14) }) {
        return false;
    }
    { let _rn15 = (bbp_rt::idx_nobc(&(base)[..], (1i64) as usize)) as usize; (h.code.functions).truncate_checked(_rn15) };
    if !({ let _a16 = bbp_rt::idx_nobc(&(n)[..], (1i64) as usize); let _a17 = bbp_rt::idx_nobc(&(base)[..], (1i64) as usize); crate::service_image::read__Function(data, &mut at, _a16, &mut h.code.functions, _a17) }) {
        return false;
    }
    { let _rn18 = (bbp_rt::idx_nobc(&(base)[..], (2i64) as usize)) as usize; (h.code.constants).truncate_checked(_rn18) };
    if !({ let _a19 = bbp_rt::idx_nobc(&(n)[..], (2i64) as usize); let _a20 = bbp_rt::idx_nobc(&(base)[..], (2i64) as usize); crate::service_image::read__Value(data, &mut at, _a19, &mut h.code.constants, _a20) }) {
        return false;
    }
    { let _rn21 = (bbp_rt::idx_nobc(&(base)[..], (3i64) as usize)) as usize; (h.code.children).truncate_checked(_rn21) };
    if !({ let _a22 = bbp_rt::idx_nobc(&(n)[..], (3i64) as usize); let _a23 = bbp_rt::idx_nobc(&(base)[..], (3i64) as usize); crate::service_image::read__u32(data, &mut at, _a22, &mut h.code.children, _a23) }) {
        return false;
    }
    let mut ops: bbp_rt::ArenaVec<crate::source_vm::Op> = bbp_rt::ArenaVec::new();
    if !(crate::service_image::read__Op(data, &mut at, suffix, &mut ops, 0i64)) {
        return false;
    }
    { let _rn24 = (bbp_rt::idx_nobc(&(base)[..], (5i64) as usize)) as usize; (h.code.units).truncate_checked(_rn24) };
    if !({ let _a25 = bbp_rt::idx_nobc(&(n)[..], (5i64) as usize); let _a26 = bbp_rt::idx_nobc(&(base)[..], (5i64) as usize); crate::service_image::read__u16(data, &mut at, _a25, &mut h.code.units, _a26) }) {
        return false;
    }
    (h.nodes).clear();
    (h.extras).clear();
    if (!({ let _a27 = bbp_rt::idx_nobc(&(n)[..], (6i64) as usize); crate::service_image::read__Node(data, &mut at, _a27, &mut h.nodes, 0i64) }) || !({ let _a28 = header.extras; crate::service_image::read__NodeExtra(data, &mut at, _a28, &mut h.extras, 0i64) })) {
        return false;
    }
    h.omitted = meta.omitted;
    (h.values).clear();
    if !({ let _a29 = bbp_rt::idx_nobc(&(n)[..], (7i64) as usize); crate::service_image::read__Value(data, &mut at, _a29, &mut h.values, 0i64) }) {
        return false;
    }
    (h.fills).clear();
    (h.filled).clear();
    if (!({ let _a30 = meta.fills; crate::service_image::read__ArrayFill(data, &mut at, _a30, &mut h.fills, 0i64) }) || !({ let _a31 = meta.filled; crate::service_image::read__Value(data, &mut at, _a31, &mut h.filled, 0i64) })) {
        return false;
    }
    (h.properties).clear();
    if !({ let _a32 = bbp_rt::idx_nobc(&(n)[..], (8i64) as usize); crate::service_image::read__Property(data, &mut at, _a32, &mut h.properties, 0i64) }) {
        return false;
    }
    (h.units).clear();
    if !({ let _a33 = bbp_rt::idx_nobc(&(n)[..], (9i64) as usize); crate::service_image::read__u16(data, &mut at, _a33, &mut h.units, 0i64) }) {
        return false;
    }
    (h.constants).clear();
    if !({ let _a34 = bbp_rt::idx_nobc(&(n)[..], (10i64) as usize); crate::service_image::read__Value(data, &mut at, _a34, &mut h.constants, 0i64) }) {
        return false;
    }
    (h.source_bytes).clear();
    if !({ let _a35 = bbp_rt::idx_nobc(&(n)[..], (11i64) as usize); crate::service_image::read__u8(data, &mut at, _a35, &mut h.source_bytes, 0i64) }) {
        return false;
    }
    (h.source_ranges).clear();
    if !({ let _a36 = bbp_rt::idx_nobc(&(n)[..], (12i64) as usize); crate::service_image::read__SourceRange(data, &mut at, _a36, &mut h.source_ranges, 0i64) }) {
        return false;
    }
    if !({ let _a37 = bbp_rt::idx_nobc(&(n)[..], (13i64) as usize); crate::service_image::read__Binding(data, &mut at, _a37, &mut roots, 0i64) }) {
        return false;
    }
    { let _rn38 = (bbp_rt::idx_nobc(&(base)[..], (14i64) as usize)) as usize; (h.code.strings).truncate_checked(_rn38) };
    if !({ let _a39 = bbp_rt::idx_nobc(&(n)[..], (14i64) as usize); let _a40 = bbp_rt::idx_nobc(&(base)[..], (14i64) as usize); crate::service_image::read__Str(data, &mut at, _a39, &mut h.code.strings, _a40) }) {
        return false;
    }
    (h.strings).clear();
    if !({ let _a41 = bbp_rt::idx_nobc(&(n)[..], (15i64) as usize); crate::service_image::read__Str(data, &mut at, _a41, &mut h.strings, 0i64) }) {
        return false;
    }
    (h.latin1).clear();
    if !({ let _a42 = bbp_rt::idx_nobc(&(n)[..], (16i64) as usize); crate::service_image::read__u8(data, &mut at, _a42, &mut h.latin1, 0i64) }) {
        return false;
    }
    (h.shapes).clear();
    if !({ let _a43 = bbp_rt::idx_nobc(&(n)[..], (17i64) as usize); crate::service_image::read__Shape(data, &mut at, _a43, &mut h.shapes, 0i64) }) {
        return false;
    }
    (h.accessors).clear();
    if !({ let _a44 = bbp_rt::idx_nobc(&(n)[..], (18i64) as usize); crate::service_image::read__Pair(data, &mut at, _a44, &mut h.accessors, 0i64) }) {
        return false;
    }
    (h.keys).clear();
    if !({ let _a45 = bbp_rt::idx_nobc(&(n)[..], (19i64) as usize); crate::service_image::read__KeySlot(data, &mut at, _a45, &mut h.keys, 0i64) }) {
        return false;
    }
    (h.conts).clear();
    if !({ let _a46 = bbp_rt::idx_nobc(&(n)[..], (20i64) as usize); crate::service_image::read__Cont(data, &mut at, _a46, &mut h.conts, 0i64) }) {
        return false;
    }
    { let _rn47 = (bbp_rt::idx_nobc(&(base)[..], (21i64) as usize)) as usize; (h.code.sites).truncate_checked(_rn47) };
    if !({ let _a48 = bbp_rt::idx_nobc(&(n)[..], (21i64) as usize); let _a49 = bbp_rt::idx_nobc(&(base)[..], (21i64) as usize); crate::service_image::read__Site(data, &mut at, _a48, &mut h.code.sites, _a49) }) {
        return false;
    }
    { let _rn50 = (bbp_rt::idx_nobc(&(base)[..], (22i64) as usize)) as usize; (h.code.site_sources).truncate_checked(_rn50) };
    if !({ let _a51 = bbp_rt::idx_nobc(&(n)[..], (22i64) as usize); let _a52 = bbp_rt::idx_nobc(&(base)[..], (22i64) as usize); crate::service_image::read__SiteSource(data, &mut at, _a51, &mut h.code.site_sources, _a52) }) {
        return false;
    }
    { let _rn53 = (bbp_rt::idx_nobc(&(base)[..], (23i64) as usize)) as usize; (h.code.site_records).truncate_checked(_rn53) };
    if !({ let _a54 = bbp_rt::idx_nobc(&(n)[..], (23i64) as usize); let _a55 = bbp_rt::idx_nobc(&(base)[..], (23i64) as usize); crate::service_image::read__u8(data, &mut at, _a54, &mut h.code.site_records, _a55) }) {
        return false;
    }
    { let _rn56 = (bbp_rt::idx_nobc(&(base)[..], (24i64) as usize)) as usize; (h.code.patterns).truncate_checked(_rn56) };
    if !({ let _a57 = bbp_rt::idx_nobc(&(n)[..], (24i64) as usize); let _a58 = bbp_rt::idx_nobc(&(base)[..], (24i64) as usize); crate::service_image::read__Pattern(data, &mut at, _a57, &mut h.code.patterns, _a58) }) {
        return false;
    }
    { let _rn59 = (bbp_rt::idx_nobc(&(base)[..], (25i64) as usize)) as usize; (h.code.pattern_ops).truncate_checked(_rn59) };
    if !({ let _a60 = bbp_rt::idx_nobc(&(n)[..], (25i64) as usize); let _a61 = bbp_rt::idx_nobc(&(base)[..], (25i64) as usize); crate::service_image::read__PatternOp(data, &mut at, _a60, &mut h.code.pattern_ops, _a61) }) {
        return false;
    }
    (h.buffer_data).clear();
    if !({ let _a62 = bbp_rt::idx_nobc(&(n)[..], (26i64) as usize); crate::service_image::read__u8(data, &mut at, _a62, &mut h.buffer_data, 0i64) }) {
        return false;
    }
    (h.locations).clear();
    if !({ let _a63 = bbp_rt::idx_nobc(&(n)[..], (27i64) as usize); crate::service_image::read__Location(data, &mut at, _a63, &mut h.locations, 0i64) }) {
        return false;
    }
    if ((at != ((data).len() as i64)) || !(crate::source_vm::same_bits(entry, roots[(0i64) as usize].value))) {
        return false;
    }
    h.latin1_spare = 0i64;
    for &f in (&mut (h.code.functions)[(bbp_rt::idx_nobc(&(base)[..], (1i64) as usize)) as usize..])[..].iter() {
        if (((f.start) as i64) < bbp_rt::idx_nobc(&(base)[..], (4i64) as usize)) {
            return false;
        }
    }
    let mut view: crate::snapshot::View<'_> = { let _a64 = header.checkpoint; crate::snapshot::borrow(&*(h), &(ops)[..], &(roots)[..], _a64) };
    view.header = header;
    if !({ let _a65: crate::snapshot::View<'_> = *(&view); compatible(&_a65, &(h.code.ins)[..], &(h.code.cold)[..], &((*sites))[..], room, base) }) {
        return false;
    }
    let mut identity: i64 = crate::source_vm::reserve_identity();
    while ((identity == header.base) || (identity == header.checkpoint)) {
        identity = crate::source_vm::reserve_identity();
    }
    if (identity == 0i64) {
        return false;
    }
    { let _a66: crate::snapshot::Header = *(&header); crate::snapshot::state(&_a66, identity, h, true) };
    h.interned = crate::snapshot::interned(&*(h));
    h.pending = crate::value::js_undefined();
    h.proxy_method = -1i64;
    h.proxy_at = crate::value::js_undefined();
    h.proxy_key = crate::value::js_undefined();
    h.reclaims = 0i64;
    h.rehashes = 0i64;
    { let _a67 = bbp_rt::idx_nobc(&(base)[..], (1i64) as usize); crate::source_vm::append_validated_ops(&mut h.code, _a67, &(ops)[..], 0i64, 0i64) };
    if ((crate::session_common::heap_table_bytes(&*(h))).wrapping_add(((bbp_rt::bytes_of(&(sites)[..])).len() as i64)) > room) {
        return crate::source_vm::memory(h);
    }
    *lexicals = roots[(1i64) as usize].value;
    return true;
}

pub fn rows_fit(mut n: [i64; 28], mut top: crate::source_vm::Tops, mut limits: crate::source_vm::Limits, omitted: i64) -> bool {
    return ((((((((bbp_rt::idx_nobc(&(n)[..], (6i64) as usize)).wrapping_sub(top.nodes) <= limits.nodes) && ((((bbp_rt::idx_nobc(&(n)[..], (7i64) as usize)).wrapping_add(omitted)).wrapping_sub(top.values)).wrapping_sub(top.omitted) <= limits.values)) && ((bbp_rt::idx_nobc(&(n)[..], (8i64) as usize)).wrapping_sub(top.properties) <= limits.properties)) && ((bbp_rt::idx_nobc(&(n)[..], (15i64) as usize)).wrapping_sub(top.strings) <= limits.units)) && ((((bbp_rt::idx_nobc(&(n)[..], (9i64) as usize)).wrapping_sub(top.units)).wrapping_add(bbp_rt::idx_nobc(&(n)[..], (16i64) as usize))).wrapping_sub(top.latin1) <= limits.units)) && ((((bbp_rt::idx_nobc(&(n)[..], (17i64) as usize)).wrapping_sub(top.shapes)).wrapping_add(bbp_rt::idx_nobc(&(n)[..], (18i64) as usize))).wrapping_sub(top.accessors) <= limits.shapes)) && ((bbp_rt::idx_nobc(&(n)[..], (20i64) as usize)).wrapping_sub(top.conts) <= limits.conts));
}

