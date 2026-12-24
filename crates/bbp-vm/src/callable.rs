// Emitted from crates/big-boy-pants-js/src/callable.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[derive(Clone, PartialEq)]
pub struct Publication {
    pub version: i64,
    pub base: crate::snapshot::Header,
    pub image: crate::snapshot::Snapshot,
}
impl Default for Publication {
    fn default() -> Self {
        Self {
            version: 1i64,
            base: crate::snapshot::Header::default(),
            image: crate::snapshot::Snapshot::default(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Visit {
    pub id: i64,
    pub next: i64,
}
unsafe impl bbp_rt::Pod for Visit {}
impl Default for Visit {
    fn default() -> Self {
        Self {
            id: 0i64,
            next: 0i64,
        }
    }
}

pub fn decode_install(bytes: &[u8], mut base: crate::snapshot::Header, heap: &mut crate::source_vm::Heap, c: &mut crate::snapshot::Control, live: bool) -> crate::value::Value {
    if ((((bytes).len() as i64) > c.bytes) || !({ let _a0 = ((bytes).len() as i64); crate::snapshot::poll(c, _a0) })) {
        { let _a1 = crate::snapshot::Error::Bytes; fail(c, _a1) };
        return crate::value::js_undefined();
    }
    let (mut records, mut ok) = decode_publications(&(bytes)[..]);
    if (!(ok) || (((records).len() as i64) != 1i64)) {
        { let _a2 = crate::snapshot::Error::Length; fail(c, _a2) };
        return crate::value::js_undefined();
    }
    for p in (records)[..].iter() {
        return install(p, base, heap, c, live);
    }
    return crate::value::js_undefined();
}

pub fn fail(c: &mut crate::snapshot::Control, mut e: crate::snapshot::Error) -> bool {
    return crate::snapshot::reject(c, e);
}

pub fn install(p: &Publication, mut expected: crate::snapshot::Header, heap: &mut crate::source_vm::Heap, c: &mut crate::snapshot::Control, live: bool) -> crate::value::Value {
    if ((!(heap.code.valid) || (heap.fault != crate::source_vm::Fault::None)) || ((heap.live_jobs != 0i64) && !((live && (heap.live_jobs == 1i64))))) {
        { let _a0 = crate::snapshot::Error::Boundary; fail(c, _a0) };
        return crate::value::js_undefined();
    }
    if !(crate::snapshot::validate__Snapshot(&p.image, c, &[], false, &[], 0i64, 0i64)) {
        return crate::value::js_undefined();
    }
    let mut ids: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut slots: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    if !(graph(p, expected, &*(heap), &mut ids, &mut slots, c)) {
        return crate::value::js_undefined();
    }
    
    let mut e: [i64; 28] = expected.ends;
    let mut delta: [i64; 6] = [(((heap.code.source_bytes).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (0i64) as usize)), (((heap.code.functions).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (1i64) as usize)), (((heap.code.constants).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (2i64) as usize)), (((heap.code.children).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (3i64) as usize)), (((heap.code.ins).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (4i64) as usize)), (((heap.code.units).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (5i64) as usize))];
    let mut lengths: [i64; 6] = [((p.image.code_bytes).len() as i64), ((p.image.functions).len() as i64), ((p.image.code_constants).len() as i64), ((p.image.children).len() as i64), ((p.image.ops).len() as i64), ((p.image.code_units).len() as i64)];
    for i in 0i64..(6i64) {
        if ((bbp_rt::idx_nobc(&(lengths)[..], (i) as usize)).wrapping_add(bbp_rt::idx_nobc(&(delta)[..], (i) as usize)) > 8388608i64) {
            { let _a1 = crate::snapshot::Error::Bytes; fail(c, _a1) };
            return crate::value::js_undefined();
        }
    }
    if ((((((((p.image.sites).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (21i64) as usize)) > (8388608i64).wrapping_sub(((heap.code.sites).len() as i64))) || ((((p.image.site_sources).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (22i64) as usize)) > (8388608i64).wrapping_sub(((heap.code.site_sources).len() as i64)))) || ((((p.image.site_records).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (23i64) as usize)) > (8388608i64).wrapping_sub(((heap.code.site_records).len() as i64)))) || ((((p.image.patterns).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (24i64) as usize)) > (8388608i64).wrapping_sub(((heap.code.patterns).len() as i64)))) || ((((p.image.pattern_ops).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (25i64) as usize)) > (8388608i64).wrapping_sub(((heap.code.pattern_ops).len() as i64)))) {
        { let _a2 = crate::snapshot::Error::Bytes; fail(c, _a2) };
        return crate::value::js_undefined();
    }
    let mut count: i64 = 0i64;
    for &id in (slots)[..].iter() {
        if crate::snapshot::has_values(&p.image.nodes[(id) as usize]) {
            count = (count).wrapping_add(((p.image.nodes[(id) as usize].count) as i64));
        }
    }
    if (((((((((!({ let _a3 = ((slots).len() as i64); crate::source_vm::nodes_fit(&*(heap), _a3) }) || !(crate::source_vm::values_fit(&*(heap), count))) || !({ let _a4 = (((p.image.units).len() as i64)).wrapping_add(((p.image.latin1).len() as i64)); crate::source_vm::units_fit(&*(heap), _a4) })) || (((p.image.strings).len() as i64) > (heap.limits.units).wrapping_sub((((heap.strings).len() as i64)).wrapping_sub(heap.image.strings)))) || ((((p.image.code_constants).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (2i64) as usize)) > (heap.limits.values).wrapping_sub(((heap.constants).len() as i64)))) || (((p.image.bytes).len() as i64) > (8388608i64).wrapping_sub(((heap.source_bytes).len() as i64)))) || (((p.image.sources).len() as i64) > (1048576i64).wrapping_sub(((heap.source_ranges).len() as i64)))) || (((p.image.locations).len() as i64) > (8388608i64).wrapping_sub(((heap.locations).len() as i64)))) || ((((p.image.functions).len() as i64)).wrapping_add(bbp_rt::idx_nobc(&(delta)[..], (1i64) as usize)) > 65536i64)) || ((((p.image.code_bytes).len() as i64)).wrapping_add(bbp_rt::idx_nobc(&(delta)[..], (0i64) as usize)) > 8388608i64)) {
        { let _a5 = crate::snapshot::Error::Bytes; fail(c, _a5) };
        return crate::value::js_undefined();
    }
    let mut empty: bbp_rt::ArenaVec<crate::snapshot::Binding> = bbp_rt::ArenaVec::new();
    let mut cost: i64 = (((crate::snapshot::heap_footprint(&*(heap), &(empty)[..])).wrapping_add((2i64).wrapping_mul(crate::snapshot::footprint__Snapshot(&(p.image))))).wrapping_add(((bbp_rt::bytes_of(&(ids)[..])).len() as i64))).wrapping_add(((bbp_rt::bytes_of(&(slots)[..])).len() as i64));
    if ((cost > c.bytes) || !({ let _a6 = ((crate::snapshot::payload_bytes__Snapshot(&(p.image))).wrapping_add(count)).wrapping_add(((slots).len() as i64)); crate::snapshot::poll(c, _a6) })) {
        { let _a7 = crate::snapshot::Error::Bytes; fail(c, _a7) };
        return crate::value::js_undefined();
    }
    let mut sources: i64 = ((heap.source_ranges).len() as i64);
    let mut locations: i64 = ((heap.locations).len() as i64);
    let mut fn_from: i64 = ((heap.code.functions).len() as i64);
    for &f in (&(p.image.functions)[(bbp_rt::idx_nobc(&(e)[..], (1i64) as usize)) as usize..])[..].iter() {
        let mut n: crate::source_vm::Function = f;
        n.start = (n.start).wrapping_add(((bbp_rt::idx_nobc(&(delta)[..], (4i64) as usize)) as u32));
        n.constants = (n.constants).wrapping_add(((bbp_rt::idx_nobc(&(delta)[..], (2i64) as usize)) as u32));
        n.children = (n.children).wrapping_add(((bbp_rt::idx_nobc(&(delta)[..], (3i64) as usize)) as u32));
        n.name_start = (n.name_start).wrapping_add(((bbp_rt::idx_nobc(&(delta)[..], (5i64) as usize)) as u32));
        if n.has_text {
            n.text_start = (n.text_start).wrapping_add(((bbp_rt::idx_nobc(&(delta)[..], (0i64) as usize)) as u32));
            n.text_end = (n.text_end).wrapping_add(((bbp_rt::idx_nobc(&(delta)[..], (0i64) as usize)) as u32));
        }
        (heap.code.functions).push(n);
    }
    let mut code_strings: i64 = (((heap.code.strings).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (14i64) as usize));
    for &r in (&(p.image.code_strings)[(bbp_rt::idx_nobc(&(e)[..], (14i64) as usize)) as usize..])[..].iter() {
        { let _pv8 = crate::source_vm::Str { start: (r.start).wrapping_add(((bbp_rt::idx_nobc(&(delta)[..], (5i64) as usize)) as u32)), len: r.len, wide: true, key: false, }; (heap.code.strings).push(_pv8) };
    }
    for &v in (&(p.image.code_constants)[(bbp_rt::idx_nobc(&(e)[..], (2i64) as usize)) as usize..])[..].iter() {
        { let _pv9 = crate::bigint::shift_text(v, code_strings); (heap.code.constants).push(_pv9) };
    }
    for &id in (&(p.image.children)[(bbp_rt::idx_nobc(&(e)[..], (3i64) as usize)) as usize..])[..].iter() {
        { let _pv10 = ((shifted(((id) as i64), bbp_rt::idx_nobc(&(e)[..], (1i64) as usize), bbp_rt::idx_nobc(&(delta)[..], (1i64) as usize))) as u32); (heap.code.children).push(_pv10) };
    }
    let mut site_sources: i64 = (((heap.code.site_sources).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (22i64) as usize));
    let mut site_records: i64 = (((heap.code.site_records).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (23i64) as usize));
    for &x in (&(p.image.sites)[(bbp_rt::idx_nobc(&(e)[..], (21i64) as usize)) as usize..])[..].iter() {
        let mut n: crate::source_vm::Site = x;
        n.op = (n.op).wrapping_add(((bbp_rt::idx_nobc(&(delta)[..], (4i64) as usize)) as u32));
        n.sources = (n.sources).wrapping_add(((site_sources) as u32));
        n.record = (n.record).wrapping_add(((site_records) as u32));
        (heap.code.sites).push(n);
    }
    (heap.code.site_sources).append_slice(&(&(p.image.site_sources)[(bbp_rt::idx_nobc(&(e)[..], (22i64) as usize)) as usize..])[..]);
    (heap.code.site_records).append_slice(&(&(p.image.site_records)[(bbp_rt::idx_nobc(&(e)[..], (23i64) as usize)) as usize..])[..]);
    let mut pattern_ops: i64 = (((heap.code.pattern_ops).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (25i64) as usize));
    let mut patterns: i64 = (((heap.code.patterns).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(e)[..], (24i64) as usize));
    for &x in (&(p.image.patterns)[(bbp_rt::idx_nobc(&(e)[..], (24i64) as usize)) as usize..])[..].iter() {
        let mut n: crate::program::Pattern = x;
        n.op = (n.op).wrapping_add(((bbp_rt::idx_nobc(&(delta)[..], (4i64) as usize)) as u32));
        n.start = (n.start).wrapping_add(((pattern_ops) as u32));
        n.units = (n.units).wrapping_add(((bbp_rt::idx_nobc(&(delta)[..], (5i64) as usize)) as u32));
        (heap.code.patterns).push(n);
    }
    (heap.code.pattern_ops).append_slice(&(&(p.image.pattern_ops)[(bbp_rt::idx_nobc(&(e)[..], (25i64) as usize)) as usize..])[..]);
    (heap.code.units).append_slice(&(&(p.image.code_units)[(bbp_rt::idx_nobc(&(e)[..], (5i64) as usize)) as usize..])[..]);
    (heap.code.source_bytes).append_slice(&(&(p.image.code_bytes)[(bbp_rt::idx_nobc(&(e)[..], (0i64) as usize)) as usize..])[..]);
    { let _a11 = bbp_rt::idx_nobc(&(delta)[..], (0i64) as usize); let _a12 = bbp_rt::idx_nobc(&(delta)[..], (4i64) as usize); crate::source_vm::append_validated_ops(&mut heap.code, fn_from, &(p.image.ops)[(bbp_rt::idx_nobc(&(e)[..], (4i64) as usize)) as usize..], _a11, _a12) };
    let mut strings: i64 = (((heap.strings).len() as i64)).wrapping_sub(bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize));
    let mut units: i64 = crate::source_vm::add_units(heap, &(p.image.units)[..]);
    let mut latin1: i64 = crate::source_vm::add_latin1(heap, &(p.image.latin1)[..]);
    let mut bytes: i64 = crate::source_vm::add_source_bytes(heap, &(p.image.bytes)[..]);
    for &r in (&(p.image.strings)[(bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize)) as usize..])[..].iter() {
        { let _a13 = (((r.start) as i64)).wrapping_add(if r.wide {
            units
        } else { latin1 }); let _a14 = ((r.len) as i64); let _a15 = r.wide; crate::source_vm::string_ref(heap, _a13, _a14, _a15) };
    }
    for &v in (&(p.image.constants)[(bbp_rt::idx_nobc(&(e)[..], (2i64) as usize)) as usize..])[..].iter() {
        { let _a16: [crate::value::Value; 1] = [{ let _a17 = bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize); relocated(v, &(ids)[..], _a17, strings) }]; crate::source_vm::add_constants(heap, &_a16[..]) };
    }
    for &r in (p.image.sources)[..].iter() {
        { let _a18 = crate::source_vm::shifted_source(r, bytes); crate::source_vm::add_source_range(heap, _a18) };
    }
    for &site in (p.image.locations)[..].iter() {
        let mut rebased: crate::source_vm::Location = site;
        rebased.source = (rebased.source).wrapping_add(((sources) as u32));
        crate::source_vm::add_location(heap, rebased);
    }
    {
        let mut _fi19: usize = 0;
        while _fi19 < (slots).len() {
            let _cur20 = _fi19; _fi19 += 1;
            let id: i64 = (slots)[_cur20];
            let mut n: crate::source_vm::Node = p.image.nodes[(id) as usize];
            n.value = { let _a21 = n.value; let _a22 = bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize); relocated(_a21, &(ids)[..], _a22, strings) };
            n.namespace_value = { let _a23 = n.namespace_value; let _a24 = bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize); relocated(_a23, &(ids)[..], _a24, strings) };
            n = { let _a25 = { let _a26 = { let _a27: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a27, &(p.image.extras)[..]) }; let _a28 = bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize); relocated(_a26, &(ids)[..], _a28, strings) }; crate::source_vm::transfer_node(n, &(p.image.extras)[..], _a25) };
            if (n.kind == 2i8) {
                n.function = ((shifted(((n.function) as i64), bbp_rt::idx_nobc(&(e)[..], (1i64) as usize), bbp_rt::idx_nobc(&(delta)[..], (1i64) as usize))) as u32);
            }
            if (n.kind == 34i8) {
                n.function = ((shifted(((n.function) as i64), bbp_rt::idx_nobc(&(e)[..], (24i64) as usize), patterns)) as u32);
            }
            if crate::snapshot::has_values(&n) {
                n.start = ((((heap.values).len() as i64)) as u32);
                for &v in (&(p.image.values)[(p.image.nodes[(id) as usize].start) as usize..((p.image.nodes[(id) as usize].start).wrapping_add(n.count)) as usize])[..].iter() {
                    { let _a29: [crate::value::Value; 1] = [{ let _a30 = bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize); relocated(v, &(ids)[..], _a30, strings) }]; let _a31 = crate::value::js_undefined(); crate::source_vm::add_values(heap, &_a29[..], 0i64, _a31) };
                }
            }
            if (crate::source_vm::site_row(&n) != crate::value::no_row()) {
                { let _a32 = (crate::source_vm::site_row(&n)).wrapping_add(((locations) as u32)); crate::source_vm::set_site_row(&mut n, _a32) };
            }
            { let _a33: [crate::source_vm::Node; 1] = [n]; let _a34 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::add_nodes(heap, &_a33[..], 0i64, _a34) };
        }
    }
    c.copied_bytes = (c.copied_bytes).wrapping_add(crate::snapshot::payload_bytes__Snapshot(&(p.image)));
    return { let _a35 = p.image.bindings[(0i64) as usize].value; let _a36 = bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize); relocated(_a35, &(ids)[..], _a36, strings) };
}

pub fn graph(p: &Publication, mut expected: crate::snapshot::Header, heap: &crate::source_vm::Heap, ids: &mut bbp_rt::ArenaVec<i64>, slots: &mut bbp_rt::ArenaVec<i64>, c: &mut crate::snapshot::Control) -> bool {
    if ((p.version != 1i64) || (&(bbp_rt::bytes_of(&([p.base])[..]))[..] != &(bbp_rt::bytes_of(&([expected])[..]))[..])) {
        return { let _a0 = crate::snapshot::Error::Version; fail(c, _a0) };
    }
    
    let mut base: i64 = bbp_rt::idx_nobc(&(expected.ends)[..], (6i64) as usize);
    if ((((base < 0i64) || (base > ((p.image.nodes).len() as i64))) || (((p.image.bindings).len() as i64) != 1i64)) || !(crate::value::is_object(p.image.bindings[(0i64) as usize].value))) {
        return { let _a1 = crate::snapshot::Error::Link; fail(c, _a1) };
    }
    let mut root_kind: i8 = p.image.nodes[(crate::value::id(p.image.bindings[(0i64) as usize].value)) as usize].kind;
    if (((((root_kind != 2i8) && (root_kind != 18i8)) && ((root_kind < 5i8) || (root_kind > 12i8))) && !(crate::source_vm::shared_struct(p.image.nodes[(crate::value::id(p.image.bindings[(0i64) as usize].value)) as usize]))) && !({ let _a2 = p.image.nodes[(crate::value::id(p.image.bindings[(0i64) as usize].value)) as usize]; crate::snapshot::shared_regexp_layout__Snapshot(&(p.image), _a2) })) {
        return { let _a3 = crate::snapshot::Error::Link; fail(c, _a3) };
    }
    if !(code_matches(p, heap, c)) {
        return false;
    }
    if ((!(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(expected.ends)[..], (9i64) as usize), ((p.image.units).len() as i64))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(expected.ends)[..], (9i64) as usize), ((heap.units).len() as i64)))) || !({ let _a4 = bbp_rt::idx_nobc(&(expected.ends)[..], (9i64) as usize); crate::snapshot::poll(c, _a4) })) {
        return { let _a5 = crate::snapshot::Error::Link; fail(c, _a5) };
    }
    if (&(&(p.image.units)[..(bbp_rt::idx_nobc(&(expected.ends)[..], (9i64) as usize)) as usize])[..] != &(&(heap.units)[..(bbp_rt::idx_nobc(&(expected.ends)[..], (9i64) as usize)) as usize])[..]) {
        return { let _a6 = crate::snapshot::Error::Link; fail(c, _a6) };
    }
    if (((!(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(expected.ends)[..], (16i64) as usize), ((p.image.latin1).len() as i64))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(expected.ends)[..], (16i64) as usize), ((heap.latin1).len() as i64)))) || !({ let _a7 = bbp_rt::idx_nobc(&(expected.ends)[..], (16i64) as usize); crate::snapshot::poll(c, _a7) })) || (&(&(p.image.latin1)[..(bbp_rt::idx_nobc(&(expected.ends)[..], (16i64) as usize)) as usize])[..] != &(&(heap.latin1)[..(bbp_rt::idx_nobc(&(expected.ends)[..], (16i64) as usize)) as usize])[..])) {
        return { let _a8 = crate::snapshot::Error::Link; fail(c, _a8) };
    }
    if ((!(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize), ((p.image.strings).len() as i64))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize), ((heap.strings).len() as i64)))) || (&(bbp_rt::bytes_of(&(&(p.image.strings)[..(bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize)) as usize])[..]))[..] != &(bbp_rt::bytes_of(&(&(heap.strings)[..(bbp_rt::idx_nobc(&(expected.ends)[..], (15i64) as usize)) as usize])[..]))[..])) {
        return { let _a9 = crate::snapshot::Error::Link; fail(c, _a9) };
    }
    if !({ let _a10 = (((p.image.nodes).len() as i64)).wrapping_mul(2i64); crate::snapshot::poll(c, _a10) }) {
        return false;
    }
    { let _rn11 = (((p.image.nodes).len() as i64)) as usize; let _rv12 = -1i64; (ids).resize_with_val(_rn11, _rv12) };
    let mut colors: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    { let _rn13 = (((p.image.nodes).len() as i64)) as usize; let _rv14 = 0u8; (colors).resize_with_val(_rn13, _rv14) };
    let mut stack: bbp_rt::ArenaVec<Visit> = bbp_rt::ArenaVec::from_slice(&[Visit { id: ((crate::value::id(p.image.bindings[(0i64) as usize].value)) as i64), next: 0i64, }]);
    while (((stack).len() as i64) > 0i64) {
        if !(crate::snapshot::poll(c, 1i64)) {
            return false;
        }
        let mut id: i64 = stack[((((stack).len() as i64)).wrapping_sub(1i64)) as usize].id;
        let mut n: crate::source_vm::Node = p.image.nodes[(id) as usize];
        if (bbp_rt::idx_nobc(&(colors)[..], (id) as usize) == 0u8) {
            colors[(id) as usize] = 1u8;
            if (id < base) {
                if ((base >= crate::realm::realm_nodes()) && crate::realm::realm_intrinsic(id)) {
                    if !(base_node(p, heap, id, c)) {
                        return false;
                    }
                    ids[(id) as usize] = id;
                    colors[(id) as usize] = 2u8;
                    (stack).pop_nobc();
                    continue;
                }
                if ((((n.kind == 1i8) || ((n.kind == 3i8) && (!(crate::source_vm::immutable(&n)) || !(crate::source_vm::initialized(&n))))) || (n.kind == 27i8)) || (n.kind == 26i8)) {
                    return { let _a15 = crate::snapshot::Error::Unsupported; fail(c, _a15) };
                }
                if !(base_node(p, heap, id, c)) {
                    return false;
                }
                ids[(id) as usize] = id;
            } else if crate::snapshot::shared_regexp_layout__Snapshot(&(p.image), n) {
                { let _ix16 = (id) as usize; let _rhs17 = (((heap.nodes).len() as i64)).wrapping_add(((slots).len() as i64)); ids[_ix16] = _rhs17; }
                (slots).push(id);
            } else {
                if (((((n.kind == 0i8) || (n.kind == 1i8)) || (((n.kind > 12i8) && (n.kind != 18i8)) && !(crate::source_vm::shared_struct(n)))) || !({ let _a18: crate::source_vm::Node = *(&n); crate::source_vm::bare_node(&_a18, &(p.image.extras)[..]) })) || ((n.kind == 3i8) && (!(crate::source_vm::immutable(&n)) || !(crate::source_vm::initialized(&n))))) {
                    return { let _a19 = crate::snapshot::Error::Unsupported; fail(c, _a19) };
                }
                { let _ix20 = (id) as usize; let _rhs21 = (((heap.nodes).len() as i64)).wrapping_add(((slots).len() as i64)); ids[_ix20] = _rhs21; }
                (slots).push(id);
            }
        }
        let mut i: i64 = stack[((((stack).len() as i64)).wrapping_sub(1i64)) as usize].next;
        let mut edges: i64 = edge_count(&(p.image), n, c);
        if (c.error != crate::snapshot::Error::None) {
            return false;
        }
        if (i == edges) {
            colors[(id) as usize] = 2u8;
            (stack).pop_nobc();
            continue;
        }
        let _top = ((stack).len() as i64).wrapping_sub(1i64) as usize;
        stack[_top].next = (stack[_top].next).wrapping_add(1i64);
        let mut v: crate::value::Value = edge(&(p.image), n, i, c);
        if (c.error != crate::snapshot::Error::None) {
            return false;
        }
        if (crate::source_vm::symbol_node(v) >= 0i64) {
            return { let _a22 = crate::snapshot::Error::Unsupported; fail(c, _a22) };
        }
        if !(crate::value::is_object(v)) {
            continue;
        }
        if ((id < base) && (((crate::value::id(v)) as i64) >= base)) {
            return { let _a23 = crate::snapshot::Error::Link; fail(c, _a23) };
        }
        if (colors[(crate::value::id(v)) as usize] == 1u8) {
            let mut inside: bool = false;
            for &f in (stack)[..].iter() {
                if !(crate::snapshot::poll(c, 1i64)) {
                    return false;
                }
                if (f.id == ((crate::value::id(v)) as i64)) {
                    inside = true;
                }
                if ((inside && (p.image.nodes[(f.id) as usize].kind != 2i8)) && (p.image.nodes[(f.id) as usize].kind != 3i8)) {
                    return { let _a24 = crate::snapshot::Error::Unsupported; fail(c, _a24) };
                }
            }
        } else if (colors[(crate::value::id(v)) as usize] == 0u8) {
            { let _pv25 = Visit { id: ((crate::value::id(v)) as i64), next: 0i64, }; (stack).push(_pv25) };
        }
    }
    return true;
}

pub fn code_matches(p: &Publication, heap: &crate::source_vm::Heap, c: &mut crate::snapshot::Control) -> bool {
    
    let mut e: [i64; 28] = p.base.ends;
    if !({ let _a0 = ((heap.code.ins).len() as i64); code_prefix_head(p, &(heap.code.source_bytes)[..], &(heap.code.functions)[..], &(heap.code.constants)[..], &(heap.code.children)[..], _a0, &(heap.code.units)[..], &(heap.code.strings)[..], &(heap.code.sites)[..], &(heap.code.site_sources)[..], &(heap.code.site_records)[..], &(heap.code.patterns)[..], &(heap.code.pattern_ops)[..], c) }) {
        return false;
    }
    return if { let _a1 = bbp_rt::idx_nobc(&(e)[..], (1i64) as usize); crate::source_vm::ops_match(&heap.code, &(p.image.ops)[..(bbp_rt::idx_nobc(&(e)[..], (4i64) as usize)) as usize], _a1) } {
        true
    } else { { let _a2 = crate::snapshot::Error::Code; fail(c, _a2) } };
}

pub fn code_prefix_head(p: &Publication, bytes: &[u8], functions: &[crate::source_vm::Function], constants: &[crate::value::Value], children: &[u32], ops_len: i64, units: &[u16], strings: &[crate::source_vm::Str], sites: &[crate::source_vm::Site], site_sources: &[crate::source_vm::SiteSource], site_records: &[u8], patterns: &[crate::program::Pattern], pattern_ops: &[crate::program::PatternOp], c: &mut crate::snapshot::Control) -> bool {
    
    let mut e: [i64; 28] = p.base.ends;
    if (((!(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (24i64) as usize), ((p.image.patterns).len() as i64))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (24i64) as usize), ((patterns).len() as i64)))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (25i64) as usize), ((p.image.pattern_ops).len() as i64)))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (25i64) as usize), ((pattern_ops).len() as i64)))) {
        return { let _a0 = crate::snapshot::Error::Code; fail(c, _a0) };
    }
    if !({ let _a1 = (bbp_rt::idx_nobc(&(e)[..], (24i64) as usize)).wrapping_add(bbp_rt::idx_nobc(&(e)[..], (25i64) as usize)); crate::snapshot::poll(c, _a1) }) {
        return false;
    }
    if ((&(bbp_rt::bytes_of(&(&(p.image.patterns)[..(bbp_rt::idx_nobc(&(e)[..], (24i64) as usize)) as usize])[..]))[..] != &(bbp_rt::bytes_of(&(&(patterns)[..(bbp_rt::idx_nobc(&(e)[..], (24i64) as usize)) as usize])[..]))[..]) || (&(bbp_rt::bytes_of(&(&(p.image.pattern_ops)[..(bbp_rt::idx_nobc(&(e)[..], (25i64) as usize)) as usize])[..]))[..] != &(bbp_rt::bytes_of(&(&(pattern_ops)[..(bbp_rt::idx_nobc(&(e)[..], (25i64) as usize)) as usize])[..]))[..])) {
        return { let _a2 = crate::snapshot::Error::Code; fail(c, _a2) };
    }
    for &x in (&(p.image.patterns)[(bbp_rt::idx_nobc(&(e)[..], (24i64) as usize)) as usize..])[..].iter() {
        if !(crate::snapshot::poll(c, 1i64)) {
            return false;
        }
        if (((((x.op) as i64) < bbp_rt::idx_nobc(&(e)[..], (4i64) as usize)) || (((x.start) as i64) < bbp_rt::idx_nobc(&(e)[..], (25i64) as usize))) || ((x.unit_count > 0u32) && (((x.units) as i64) < bbp_rt::idx_nobc(&(e)[..], (5i64) as usize)))) {
            return { let _a3 = crate::snapshot::Error::Code; fail(c, _a3) };
        }
    }
    if (((((!(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (21i64) as usize), ((p.image.sites).len() as i64))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (21i64) as usize), ((sites).len() as i64)))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (22i64) as usize), ((p.image.site_sources).len() as i64)))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (22i64) as usize), ((site_sources).len() as i64)))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (23i64) as usize), ((p.image.site_records).len() as i64)))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (23i64) as usize), ((site_records).len() as i64)))) {
        return { let _a4 = crate::snapshot::Error::Code; fail(c, _a4) };
    }
    if !({ let _a5 = ((bbp_rt::idx_nobc(&(e)[..], (21i64) as usize)).wrapping_add(bbp_rt::idx_nobc(&(e)[..], (22i64) as usize))).wrapping_add(bbp_rt::idx_nobc(&(e)[..], (23i64) as usize)); crate::snapshot::poll(c, _a5) }) {
        return false;
    }
    if (((&(bbp_rt::bytes_of(&(&(p.image.sites)[..(bbp_rt::idx_nobc(&(e)[..], (21i64) as usize)) as usize])[..]))[..] != &(bbp_rt::bytes_of(&(&(sites)[..(bbp_rt::idx_nobc(&(e)[..], (21i64) as usize)) as usize])[..]))[..]) || (&(bbp_rt::bytes_of(&(&(p.image.site_sources)[..(bbp_rt::idx_nobc(&(e)[..], (22i64) as usize)) as usize])[..]))[..] != &(bbp_rt::bytes_of(&(&(site_sources)[..(bbp_rt::idx_nobc(&(e)[..], (22i64) as usize)) as usize])[..]))[..])) || (&(&(p.image.site_records)[..(bbp_rt::idx_nobc(&(e)[..], (23i64) as usize)) as usize])[..] != &(&(site_records)[..(bbp_rt::idx_nobc(&(e)[..], (23i64) as usize)) as usize])[..])) {
        return { let _a6 = crate::snapshot::Error::Code; fail(c, _a6) };
    }
    for &x in (&(p.image.sites)[(bbp_rt::idx_nobc(&(e)[..], (21i64) as usize)) as usize..])[..].iter() {
        if !(crate::snapshot::poll(c, 1i64)) {
            return false;
        }
        if (((((x.op) as i64) < bbp_rt::idx_nobc(&(e)[..], (4i64) as usize)) || (((x.sources) as i64) < bbp_rt::idx_nobc(&(e)[..], (22i64) as usize))) || (((x.record) as i64) < bbp_rt::idx_nobc(&(e)[..], (23i64) as usize))) {
            return { let _a7 = crate::snapshot::Error::Code; fail(c, _a7) };
        }
    }
    let mut lengths: [i64; 6] = [((p.image.code_bytes).len() as i64), ((p.image.functions).len() as i64), ((p.image.code_constants).len() as i64), ((p.image.children).len() as i64), ((p.image.ops).len() as i64), ((p.image.code_units).len() as i64)];
    let mut destination: [i64; 6] = [((bytes).len() as i64), ((functions).len() as i64), ((constants).len() as i64), ((children).len() as i64), ops_len, ((units).len() as i64)];
    for i in 0i64..(6i64) {
        if (!(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (i) as usize), bbp_rt::idx_nobc(&(lengths)[..], (i) as usize))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (i) as usize), bbp_rt::idx_nobc(&(destination)[..], (i) as usize)))) {
            return { let _a8 = crate::snapshot::Error::Code; fail(c, _a8) };
        }
    }
    if ((!(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (14i64) as usize), ((p.image.code_strings).len() as i64))) || !(crate::snapshot::range(0i64, bbp_rt::idx_nobc(&(e)[..], (14i64) as usize), ((strings).len() as i64)))) || (&(bbp_rt::bytes_of(&(&(p.image.code_strings)[..(bbp_rt::idx_nobc(&(e)[..], (14i64) as usize)) as usize])[..]))[..] != &(bbp_rt::bytes_of(&(&(strings)[..(bbp_rt::idx_nobc(&(e)[..], (14i64) as usize)) as usize])[..]))[..])) {
        return { let _a9 = crate::snapshot::Error::Code; fail(c, _a9) };
    }
    if !({ let _a10 = (((((bbp_rt::idx_nobc(&(e)[..], (0i64) as usize)).wrapping_add(bbp_rt::idx_nobc(&(e)[..], (1i64) as usize))).wrapping_add(bbp_rt::idx_nobc(&(e)[..], (2i64) as usize))).wrapping_add(bbp_rt::idx_nobc(&(e)[..], (3i64) as usize))).wrapping_add(bbp_rt::idx_nobc(&(e)[..], (4i64) as usize))).wrapping_add(bbp_rt::idx_nobc(&(e)[..], (5i64) as usize)); crate::snapshot::poll(c, _a10) }) {
        return false;
    }
    if (((((&(&(p.image.code_bytes)[..(bbp_rt::idx_nobc(&(e)[..], (0i64) as usize)) as usize])[..] != &(&(bytes)[..(bbp_rt::idx_nobc(&(e)[..], (0i64) as usize)) as usize])[..]) || (&(bbp_rt::bytes_of(&(&(p.image.functions)[..(bbp_rt::idx_nobc(&(e)[..], (1i64) as usize)) as usize])[..]))[..] != &(bbp_rt::bytes_of(&(&(functions)[..(bbp_rt::idx_nobc(&(e)[..], (1i64) as usize)) as usize])[..]))[..])) || (&(crate::source_vm::plain_rows(&(p.image.code_constants)[..(bbp_rt::idx_nobc(&(e)[..], (2i64) as usize)) as usize]))[..] != &(crate::source_vm::plain_rows(&(constants)[..(bbp_rt::idx_nobc(&(e)[..], (2i64) as usize)) as usize]))[..])) || (&(&(p.image.children)[..(bbp_rt::idx_nobc(&(e)[..], (3i64) as usize)) as usize])[..] != &(&(children)[..(bbp_rt::idx_nobc(&(e)[..], (3i64) as usize)) as usize])[..])) || (&(&(p.image.code_units)[..(bbp_rt::idx_nobc(&(e)[..], (5i64) as usize)) as usize])[..] != &(&(units)[..(bbp_rt::idx_nobc(&(e)[..], (5i64) as usize)) as usize])[..])) {
        return { let _a11 = crate::snapshot::Error::Code; fail(c, _a11) };
    }
    for &f in (&(p.image.functions)[(bbp_rt::idx_nobc(&(e)[..], (1i64) as usize)) as usize..])[..].iter() {
        if !(crate::snapshot::poll(c, 1i64)) {
            return false;
        }
        if (((((((f.start) as i64) < bbp_rt::idx_nobc(&(e)[..], (4i64) as usize)) || (((f.constants) as i64) < bbp_rt::idx_nobc(&(e)[..], (2i64) as usize))) || (((f.children) as i64) < bbp_rt::idx_nobc(&(e)[..], (3i64) as usize))) || ((f.name_len > 0u32) && (((f.name_start) as i64) < bbp_rt::idx_nobc(&(e)[..], (5i64) as usize)))) || (f.has_text && (((f.text_start) as i64) < bbp_rt::idx_nobc(&(e)[..], (0i64) as usize)))) {
            return { let _a12 = crate::snapshot::Error::Code; fail(c, _a12) };
        }
    }
    for &op in (&(p.image.ops)[(bbp_rt::idx_nobc(&(e)[..], (4i64) as usize)) as usize..])[..].iter() {
        if !(crate::snapshot::poll(c, 1i64)) {
            return false;
        }
        if (((op.start) as i64) < bbp_rt::idx_nobc(&(e)[..], (0i64) as usize)) {
            return { let _a13 = crate::snapshot::Error::Code; fail(c, _a13) };
        }
    }
    for &v in (&(p.image.code_constants)[(bbp_rt::idx_nobc(&(e)[..], (2i64) as usize)) as usize..])[..].iter() {
        if !(crate::snapshot::poll(c, 1i64)) {
            return false;
        }
        if ((crate::value::is_string(v) || crate::value::is_bigint(v)) && (((crate::bigint::text_id(v)) as i64) < bbp_rt::idx_nobc(&(e)[..], (14i64) as usize))) {
            return { let _a14 = crate::snapshot::Error::Code; fail(c, _a14) };
        }
    }
    for &r in (&(p.image.code_strings)[(bbp_rt::idx_nobc(&(e)[..], (14i64) as usize)) as usize..])[..].iter() {
        if !(crate::snapshot::poll(c, 1i64)) {
            return false;
        }
        if (((r.start) as i64) < bbp_rt::idx_nobc(&(e)[..], (5i64) as usize)) {
            return { let _a15 = crate::snapshot::Error::Code; fail(c, _a15) };
        }
    }
    return true;
}

pub fn base_node(p: &Publication, heap: &crate::source_vm::Heap, id: i64, c: &mut crate::snapshot::Control) -> bool {
    
    let mut n: crate::source_vm::Node = p.image.nodes[(id) as usize];
    if ((((id >= ((heap.nodes).len() as i64)) || !({ let _a0: crate::source_vm::Node = *(&n); crate::source_vm::valid_storage(&_a0, &(p.image.extras)[..], id) })) || !({ let _a1: crate::source_vm::Node = *(&heap.nodes[(id) as usize]); crate::source_vm::valid_storage(&_a1, &(heap.extras)[..], id) })) || !({ let _a2 = bbp_rt::idx_nobc(&(heap.nodes)[..], (id) as usize); same__Node_Node(n, _a2, &(p.image.extras)[..], &(heap.extras)[..]) })) {
        return { let _a3 = crate::snapshot::Error::Link; fail(c, _a3) };
    }
    if crate::snapshot::has_values(&n) {
        if !(crate::snapshot::range(((n.start) as i64), ((n.count) as i64), ((heap.values).len() as i64))) {
            return { let _a4 = crate::snapshot::Error::Link; fail(c, _a4) };
        }
        for i in 0u32..(n.count) {
            if !(crate::snapshot::poll(c, 1i64)) {
                return false;
            }
            if !(same__Value_Value(p.image.values[((n.start).wrapping_add(i)) as usize], heap.values[((n.start).wrapping_add(i)) as usize])) {
                return { let _a5 = crate::snapshot::Error::Link; fail(c, _a5) };
            }
        }
    }
    if crate::snapshot::shaped(&n) {
        let mut spilled: i64 = crate::source_vm::overflow(&n);
        if !(crate::snapshot::range(((n.keys) as i64), spilled, ((heap.values).len() as i64))) {
            return { let _a6 = crate::snapshot::Error::Link; fail(c, _a6) };
        }
        for at in (((n.keys) as i64))..((((n.keys) as i64)).wrapping_add(spilled)) {
            if !(crate::snapshot::poll(c, 1i64)) {
                return false;
            }
            if (!(same__Value_Value(p.image.values[(at) as usize], heap.values[(at) as usize])) || !({ let _a7 = bbp_rt::idx_nobc(&(p.image.values)[..], (at) as usize); same_pair(&(p.image), heap, _a7) })) {
                return { let _a8 = crate::snapshot::Error::Link; fail(c, _a8) };
            }
        }
        for i in 0i64..(crate::gs_std_std::min__i64(crate::source_vm::inline_slots__cref_Node(&n), ((crate::source_vm::key_count(&n)) as i64))) {
            if !({ let _a9 = { let _a10: crate::source_vm::Node = *(&n); crate::source_vm::inline_field(&_a10, i) }; same_pair(&(p.image), heap, _a9) }) {
                return { let _a11 = crate::snapshot::Error::Link; fail(c, _a11) };
            }
        }
        let mut at: i64 = ((crate::source_vm::shape_id(&n)) as i64);
        while (at != 0i64) {
            if !(crate::snapshot::poll(c, 1i64)) {
                return false;
            }
            if (at >= ((heap.shapes).len() as i64)) {
                return { let _a12 = crate::snapshot::Error::Link; fail(c, _a12) };
            }
            let mut a: crate::source_vm::Shape = p.image.shapes[(at) as usize];
            let mut b: crate::source_vm::Shape = bbp_rt::idx_nobc(&(heap.shapes)[..], (at) as usize);
            if ((((a.parent != b.parent) || !(same__Value_Value(a.key, b.key))) || (a.attrs != b.attrs)) || (a.count != b.count)) {
                return { let _a13 = crate::snapshot::Error::Link; fail(c, _a13) };
            }
            at = ((a.parent) as i64);
        }
    } else if crate::snapshot::dictionary(&n) {
        if !(crate::snapshot::range(((n.keys) as i64), ((crate::source_vm::key_count(&n)) as i64), ((heap.properties).len() as i64))) {
            return { let _a14 = crate::snapshot::Error::Link; fail(c, _a14) };
        }
        for at in (n.keys)..((n.keys).wrapping_add(crate::source_vm::key_count(&n))) {
            if !(crate::snapshot::poll(c, 1i64)) {
                return false;
            }
            let mut a: crate::source_vm::Property = p.image.properties[(at) as usize];
            let mut b: crate::source_vm::Property = heap.properties[(at) as usize];
            if (((!(same__Value_Value(a.key, b.key)) || !(same__Value_Value(a.value, b.value))) || (a.attrs != b.attrs)) || !({ let _a15 = a.value; same_pair(&(p.image), heap, _a15) })) {
                return { let _a16 = crate::snapshot::Error::Link; fail(c, _a16) };
            }
        }
    }
    return true;
}

pub fn same__Node_Node(mut a: crate::source_vm::Node, mut b: crate::source_vm::Node, left: &[crate::source_vm::NodeExtra], right: &[crate::source_vm::NodeExtra]) -> bool {
    return ((((((((((((((a.kind == b.kind) && (a.function == b.function)) && (a.start == b.start)) && (a.count == b.count)) && (a.keys == b.keys)) && (crate::source_vm::key_count(&a) == crate::source_vm::key_count(&b))) && ({ let _a0: crate::source_vm::Node = *(&a); crate::source_vm::key_capacity(&_a0, left) } == { let _a1: crate::source_vm::Node = *(&b); crate::source_vm::key_capacity(&_a1, right) })) && (a.length == b.length)) && ((a.flags & 15u8) == (b.flags & 15u8))) && same__Value_Value(a.value, b.value)) && same__Value_Value(a.namespace_value, b.namespace_value)) && same__Value_Value({ let _a2: crate::source_vm::Node = *(&a); crate::source_vm::metadata(&_a2, left) }, { let _a3: crate::source_vm::Node = *(&b); crate::source_vm::metadata(&_a3, right) })) && (crate::source_vm::shape_id(&a) == crate::source_vm::shape_id(&b))) && same__Value_Value({ let _a4: crate::source_vm::Node = *(&a); crate::source_vm::proto(&_a4, left) }, { let _a5: crate::source_vm::Node = *(&b); crate::source_vm::proto(&_a5, right) }));
}

pub fn same__Value_Value(mut a: crate::value::Value, mut b: crate::value::Value) -> bool {
    return crate::source_vm::same_bits(a, b);
}

pub fn same_pair(s: &crate::snapshot::Snapshot, heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return match crate::value::parts(v) {
        crate::value::ValueParts::Accessor { a: x__a, } => {
            struct _Payload { a: u32, }
            let x = _Payload { a: x__a, };
            (((((x.a) as i64) < ((heap.accessors).len() as i64)) && same__Value_Value(s.accessors[(x.a) as usize].get, heap.accessors[(x.a) as usize].get)) && same__Value_Value(s.accessors[(x.a) as usize].set, heap.accessors[(x.a) as usize].set))
        },
        _ => true,
    };
}

pub fn edge_count(s: &crate::snapshot::Snapshot, mut n: crate::source_vm::Node, c: &mut crate::snapshot::Control) -> i64 {
    let mut count: u32 = (4u32).wrapping_add(if crate::snapshot::has_values(&n) {
        n.count
    } else { 0u32 });
    if !({ let _a0 = ((crate::source_vm::key_count(&n)) as i64); crate::snapshot::poll(c, _a0) }) {
        return -1i64;
    }
    return (((count).wrapping_add((2u32).wrapping_mul(crate::source_vm::key_count(&n)))) as i64);
}

pub fn edge(s: &crate::snapshot::Snapshot, mut n: crate::source_vm::Node, i: i64, c: &mut crate::snapshot::Control) -> crate::value::Value {
    if (i < 4i64) {
        return match i {
            0i64 => n.value,
            1i64 => n.namespace_value,
            2i64 => { let _a0: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a0, &(s.extras)[..]) },
            _ => { let _a1: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a1, &(s.extras)[..]) },
        };
    }
    let mut rest: i64 = (i).wrapping_sub(4i64);
    if crate::snapshot::has_values(&n) {
        if (rest < ((n.count) as i64)) {
            return s.values[((((n.start) as i64)).wrapping_add(rest)) as usize];
        }
        rest = (rest).wrapping_sub(((n.count) as i64));
    }
    let mut k: i64 = (rest / 2i64);
    let mut v: crate::value::Value = if crate::snapshot::dictionary(&n) {
        s.properties[((((n.keys) as i64)).wrapping_add(k)) as usize].value
    } else if (k < crate::source_vm::inline_slots__cref_Node(&n)) {
        { let _a2: crate::source_vm::Node = *(&n); crate::source_vm::inline_field(&_a2, k) }
    } else { s.values[(((((n.keys) as i64)).wrapping_add(k)).wrapping_sub(crate::source_vm::inline_slots__cref_Node(&n))) as usize] };
    return match crate::value::parts(v) {
        crate::value::ValueParts::Accessor { a: x__a, } => {
            struct _Payload { a: u32, }
            let x = _Payload { a: x__a, };
            if (bbp_rt::euclid_mod(rest, 2i64) == 0i64) {
                s.accessors[(x.a) as usize].get
            } else { s.accessors[(x.a) as usize].set }
        },
        _ => if (bbp_rt::euclid_mod(rest, 2i64) == 0i64) {
            v
        } else { crate::value::js_undefined() },
    };
}

pub const fn shifted(n: i64, base: i64, delta: i64) -> i64 {
    return if (n < base) {
        n
    } else { (n).wrapping_add(delta) };
}

pub fn relocated(mut v: crate::value::Value, ids: &[i64], base: i64, strings: i64) -> crate::value::Value {
    return match crate::value::parts(v) {
        crate::value::ValueParts::Object { o: o__o, } => {
            struct _Payload { o: u32, }
            let o = _Payload { o: o__o, };
            crate::value::object(ids[(o.o) as usize])
        },
        crate::value::ValueParts::String { .. } | crate::value::ValueParts::BigInt { .. } => if (((crate::bigint::text_id(v)) as i64) < base) {
            v
        } else { crate::bigint::shift_text(v, strings) },
        _ => v,
    };
}

pub fn encode_cell(heap: &crate::source_vm::Heap, mut base: crate::snapshot::Header, mut root: crate::value::Value, out: &mut bbp_rt::ArenaVec<u8>, c: &mut crate::snapshot::Control, installed: &mut bbp_rt::ArenaVec<i64>) -> bool {
    let mut bindings: [crate::snapshot::Binding; 1] = [crate::snapshot::Binding { id: 0i64, generation: 1i64, value: root, }];
    if ((5i64).wrapping_mul(crate::snapshot::heap_footprint(heap, &(bindings)[..])) > c.bytes) {
        return { let _a0 = crate::snapshot::Error::Bytes; fail(c, _a0) };
    }
    let mut image: crate::snapshot::Snapshot = { let _a1 = if (heap.identity == 1i64) {
        2i64
    } else { 1i64 }; crate::snapshot::capture(heap, &(bindings)[..], c, _a1, true) };
    if (c.error != crate::snapshot::Error::None) {
        return false;
    }
    let mut p: Publication = Publication { version: 1i64, base: base, image: bbp_rt::goose_copy(&(image)), };
    let mut ids: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut slots: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    if !(graph(&p, base, heap, &mut ids, &mut slots, c)) {
        return false;
    }
    if ((((slots).len() as i64) == 0i64) || (bbp_rt::idx_nobc(&(slots)[..], (0i64) as usize) != ((crate::value::id(root)) as i64))) {
        return { let _a2 = crate::snapshot::Error::Link; fail(c, _a2) };
    }
    for &id in (slots)[..].iter() {
        let mut k: i8 = p.image.nodes[(id) as usize].kind;
        if (((k >= 5i8) && (k <= 12i8)) || (k == 34i8)) {
            { let _ix3 = (id) as usize; let _rhs4 = crate::source_vm::sourced(bbp_rt::idx_nobc(&(p.image.nodes)[..], (id) as usize), -1i64, 4294967295u32); p.image.nodes[_ix3] = _rhs4; }
        }
    }
    (installed).clear();
    (installed).append_slice(&(&(slots)[..])[..]);
    let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    encode_publication(&p, &mut bytes);
    if ((((bytes).len() as i64) > c.bytes) || !({ let _a5 = ((bytes).len() as i64); crate::snapshot::poll(c, _a5) })) {
        return { let _a6 = crate::snapshot::Error::Bytes; fail(c, _a6) };
    }
    (out).append_slice(&(&(bytes)[..])[..]);
    return true;
}

fn write_vec_pod<T: bbp_rt::Pod>(v: &bbp_rt::ArenaVec<T>, out: &mut bbp_rt::ArenaVec<u8>) {
    let raw = bbp_rt::bytes_of(&v[..]);
    let n = raw.len() as u64;
    out.append_slice(&n.to_le_bytes());
    out.append_slice(raw);
}

fn read_vec_pod<T: bbp_rt::Pod>(bytes: &[u8], pos: &mut usize) -> Option<bbp_rt::ArenaVec<T>> {
    if *pos + 8 > bytes.len() { return None; }
    let mut len_b = [0u8; 8];
    len_b.copy_from_slice(&bytes[*pos..*pos + 8]);
    *pos += 8;
    let n = u64::from_le_bytes(len_b) as usize;
    let elem = core::mem::size_of::<T>();
    if *pos + n > bytes.len() || (elem > 0 && n % elem != 0) { return None; }
    let count = if elem == 0 { 0 } else { n / elem };
    let (out, ok) = bbp_rt::from_bytes::<T>(&bytes[*pos..*pos + n]);
    if !ok || out.len() != count { return None; }
    *pos += n;
    Some(out)
}

fn encode_publication(p: &Publication, out: &mut bbp_rt::ArenaVec<u8>) {
    out.append_slice(&p.version.to_le_bytes());
    out.append_slice(bbp_rt::bytes_of(core::slice::from_ref(&p.base)));
    out.append_slice(bbp_rt::bytes_of(core::slice::from_ref(&p.image.header)));
    write_vec_pod(&p.image.code_bytes, out);
    write_vec_pod(&p.image.functions, out);
    write_vec_pod(&p.image.code_constants, out);
    write_vec_pod(&p.image.children, out);
    write_vec_pod(&p.image.ops, out);
    write_vec_pod(&p.image.code_units, out);
    write_vec_pod(&p.image.code_strings, out);
    write_vec_pod(&p.image.extras, out);
    write_vec_pod(&p.image.nodes, out);
    write_vec_pod(&p.image.values, out);
    write_vec_pod(&p.image.properties, out);
    write_vec_pod(&p.image.units, out);
    write_vec_pod(&p.image.strings, out);
    write_vec_pod(&p.image.constants, out);
    write_vec_pod(&p.image.bytes, out);
    write_vec_pod(&p.image.sources, out);
    write_vec_pod(&p.image.locations, out);
    write_vec_pod(&p.image.bindings, out);
    write_vec_pod(&p.image.latin1, out);
    write_vec_pod(&p.image.shapes, out);
    write_vec_pod(&p.image.accessors, out);
    write_vec_pod(&p.image.keys, out);
    write_vec_pod(&p.image.conts, out);
    write_vec_pod(&p.image.sites, out);
    write_vec_pod(&p.image.site_sources, out);
    write_vec_pod(&p.image.site_records, out);
    write_vec_pod(&p.image.patterns, out);
    write_vec_pod(&p.image.pattern_ops, out);
    write_vec_pod(&p.image.buffer_data, out);
}

fn decode_publications(bytes: &[u8]) -> (bbp_rt::ArenaVec<Publication>, bool) {
    let mut pos = 0usize;
    if bytes.len() < 8 { return (bbp_rt::ArenaVec::new(), false); }
    let mut vb = [0u8; 8];
    vb.copy_from_slice(&bytes[0..8]);
    pos += 8;
    let version = i64::from_le_bytes(vb);
    let hdr_sz = core::mem::size_of::<crate::snapshot::Header>();
    if pos + hdr_sz * 2 > bytes.len() { return (bbp_rt::ArenaVec::new(), false); }
    let mut base = crate::snapshot::Header::default();
    let mut header = crate::snapshot::Header::default();
    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr().add(pos), &mut base as *mut _ as *mut u8, hdr_sz);
        pos += hdr_sz;
        core::ptr::copy_nonoverlapping(bytes.as_ptr().add(pos), &mut header as *mut _ as *mut u8, hdr_sz);
        pos += hdr_sz;
    }
    let Some(code_bytes) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(functions) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(code_constants) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(children) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(ops) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(code_units) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(code_strings) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(extras) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(nodes) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(values) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(properties) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(units) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(strings) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(constants) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(sbytes) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(sources) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(locations) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(bindings) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(latin1) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(shapes) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(accessors) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(keys) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(conts) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(sites) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(site_sources) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(site_records) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(patterns) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(pattern_ops) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    let Some(buffer_data) = read_vec_pod(bytes, &mut pos) else { return (bbp_rt::ArenaVec::new(), false); };
    if pos != bytes.len() { return (bbp_rt::ArenaVec::new(), false); }
    let mut out = bbp_rt::ArenaVec::new();
    out.push(Publication {
        version,
        base,
        image: crate::snapshot::Snapshot {
            header, code_bytes, functions, code_constants, children, ops, code_units, code_strings,
            extras, nodes, values, properties, units, strings, constants, bytes: sbytes, sources,
            locations, bindings, latin1, shapes, accessors, keys, conts, sites, site_sources,
            site_records, patterns, pattern_ops, buffer_data,
        },
    });
    (out, true)
}

