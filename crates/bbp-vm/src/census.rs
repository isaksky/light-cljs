// Emitted from crates/big-boy-pants-js/src/census.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Census {
    pub nodes: i64,
    pub values: i64,
    pub properties: i64,
    pub units: i64,
    pub dead_nodes: i64,
    pub dead_values: i64,
    pub dead_properties: i64,
    pub dead_units: i64,
}
unsafe impl bbp_rt::Pod for Census {}
impl Default for Census {
    fn default() -> Self {
        Self {
            nodes: 0i64,
            values: 0i64,
            properties: 0i64,
            units: 0i64,
            dead_nodes: 0i64,
            dead_values: 0i64,
            dead_properties: 0i64,
            dead_units: 0i64,
        }
    }
}

pub fn take(heap: &crate::source_vm::Heap, roots: &[crate::value::Value]) -> Census {
    let mut nodes: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn0 = (((heap.nodes).len() as i64)) as usize; let _rv1 = false; (nodes).resize_with_val(_rn0, _rv1) };
    let mut values: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn2 = (((heap.values).len() as i64)) as usize; let _rv3 = false; (values).resize_with_val(_rn2, _rv3) };
    let mut properties: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn4 = (((heap.properties).len() as i64)) as usize; let _rv5 = false; (properties).resize_with_val(_rn4, _rv5) };
    let mut units: bbp_rt::ArenaVec<bool> = bbp_rt::ArenaVec::new();
    { let _rn6 = ((((heap.units).len() as i64)).wrapping_add(crate::source_vm::latin1_len(heap))) as usize; let _rv7 = false; (units).resize_with_val(_rn6, _rv7) };
    let mut work: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut saved: i64 = 0i64;
    for &v in (roots)[..].iter() {
        mark(heap, v, &mut nodes, &mut units, &mut work);
    }
    for &v in (heap.constants)[..].iter() {
        mark(heap, v, &mut nodes, &mut units, &mut work);
    }
    { let _a8 = heap.global; mark(heap, _a8, &mut nodes, &mut units, &mut work) };
    { let _a9 = heap.call_method; mark(heap, _a9, &mut nodes, &mut units, &mut work) };
    while (((work).len() as i64) > 0i64) {
        let mut id: i64 = (work).pop_nobc();
        let mut n: crate::source_vm::Node = *(crate::source_vm::node(heap, id));
        { let _a10 = n.value; mark(heap, _a10, &mut nodes, &mut units, &mut work) };
        { let _a11 = n.namespace_value; mark(heap, _a11, &mut nodes, &mut units, &mut work) };
        { let _a12 = { let _a13: crate::source_vm::Node = *(&n); crate::source_vm::metadata(&_a13, &(heap.extras)[..]) }; mark(heap, _a12, &mut nodes, &mut units, &mut work) };
        if crate::source_vm::bitmap_array(&n) {
            let mut width: i64 = { let _a14: crate::source_vm::Node = *(&n); crate::source_vm::element_width(&_a14, &(heap.values)[..]) };
            saved = (saved).wrapping_add((((n.count) as i64)).wrapping_sub(width));
            for i in 0i64..(width) {
                { let _ix15 = ((((n.start) as i64)).wrapping_add(i)) as usize; let _rhs16 = true; values[_ix15] = _rhs16; }
            }
            for i in 0u32..(n.count) {
                { let _a17 = { let _a18: crate::source_vm::Node = *(&n); crate::source_vm::array_slot(heap, &_a18, ((i) as i64)) }; mark(heap, _a17, &mut nodes, &mut units, &mut work) };
            }
        } else if crate::snapshot::has_values(&n) {
            for row in (n.start)..((n.start).wrapping_add(n.count)) {
                if (((row) as i64) < ((values).len() as i64)) {
                    values[(row) as usize] = true;
                    { let _a19 = crate::source_vm::slot(heap, ((row) as i64)); mark(heap, _a19, &mut nodes, &mut units, &mut work) };
                }
            }
        }
        { let _a20 = { let _a21: crate::source_vm::Node = *(&n); crate::source_vm::proto(&_a21, &(heap.extras)[..]) }; mark(heap, _a20, &mut nodes, &mut units, &mut work) };
        if ((n.kind == 20i8) && (n.function != crate::value::no_row())) {
            { let _a22 = n.function; mark_activation(heap, _a22, &mut values, &mut nodes, &mut units, &mut work) };
        }
        if (n.kind == 21i8) {
            let mut s: crate::continuations::PromiseState = crate::continuations::promise_state(heap, id);
            { let _a23 = s.result; mark(heap, _a23, &mut nodes, &mut units, &mut work) };
            if (s.activation != crate::value::no_row()) {
                { let _a24 = s.activation; mark_activation(heap, _a24, &mut values, &mut nodes, &mut units, &mut work) };
            }
            let mut at: u32 = s.first;
            while (at != crate::value::no_row()) {
                let mut r: crate::continuations::Reaction = crate::continuations::reaction(heap, ((at) as i64));
                { let _a25 = crate::value::object(((r.target) as i64)); mark(heap, _a25, &mut nodes, &mut units, &mut work) };
                at = r.next;
            }
        }
        if crate::snapshot::shaped(&n) {
            for i in 0i64..(crate::gs_std_std::min__i64(crate::source_vm::inline_slots__cref_Node(&n), ((crate::source_vm::key_count(&n)) as i64))) {
                { let _a26 = { let _a27: crate::source_vm::Node = *(&n); crate::source_vm::inline_field(&_a27, i) }; mark_slot(heap, _a26, &mut nodes, &mut units, &mut work) };
            }
            for row in (((n.keys) as i64))..(crate::gs_std_std::min__i64((((n.keys) as i64)).wrapping_add(crate::source_vm::overflow(&n)), ((values).len() as i64))) {
                values[(row) as usize] = true;
                { let _a28 = crate::source_vm::slot(heap, row); mark_slot(heap, _a28, &mut nodes, &mut units, &mut work) };
            }
        } else if crate::snapshot::record_run(&n) {
            for p in (((n.keys) as i64))..(crate::gs_std_std::min__i64((((n.keys).wrapping_add(crate::source_vm::key_count(&n))) as i64), ((properties).len() as i64))) {
                properties[(p) as usize] = true;
                let mut record: crate::source_vm::Property = *(crate::source_vm::property_row(heap, p));
                { let _a29 = record.key; mark(heap, _a29, &mut nodes, &mut units, &mut work) };
                { let _a30 = record.value; mark_slot(heap, _a30, &mut nodes, &mut units, &mut work) };
            }
        }
    }
    for &s in (heap.shapes)[..].iter() {
        { let _a31 = s.key; mark(heap, _a31, &mut nodes, &mut units, &mut work) };
    }
    let mut c: Census = Census { nodes: ((heap.nodes).len() as i64), values: (((heap.values).len() as i64)).wrapping_add(heap.omitted), properties: ((heap.properties).len() as i64), units: (((heap.units).len() as i64)).wrapping_add(crate::source_vm::latin1_len(heap)), dead_nodes: 0i64, dead_values: 0i64, dead_properties: 0i64, dead_units: 0i64, };
    c.dead_values = (heap.omitted).wrapping_sub(saved);
    for &live in (nodes)[..].iter() {
        if !(live) {
            c.dead_nodes = (c.dead_nodes).wrapping_add(1i64);
        }
    }
    for &live in (values)[..].iter() {
        if !(live) {
            c.dead_values = (c.dead_values).wrapping_add(1i64);
        }
    }
    for &live in (properties)[..].iter() {
        if !(live) {
            c.dead_properties = (c.dead_properties).wrapping_add(1i64);
        }
    }
    for &live in (units)[..].iter() {
        if !(live) {
            c.dead_units = (c.dead_units).wrapping_add(1i64);
        }
    }
    return c;
}

pub fn mark(heap: &crate::source_vm::Heap, mut v: crate::value::Value, nodes: &mut bbp_rt::ArenaVec<bool>, units: &mut bbp_rt::ArenaVec<bool>, work: &mut bbp_rt::ArenaVec<i64>) {
    if ((crate::value::is_object(v) && (((crate::value::id(v)) as i64) < ((nodes).len() as i64))) && !(nodes[(crate::value::id(v)) as usize])) {
        { let _ix0 = (crate::value::id(v)) as usize; let _rhs1 = true; nodes[_ix0] = _rhs1; }
        { let _pv2 = ((crate::value::id(v)) as i64); (work).push(_pv2) };
    }
    if (crate::value::is_string(v) && (((crate::value::sid(v)) as i64) < ((heap.strings).len() as i64))) {
        let mut r: crate::source_vm::Str = heap.strings[(crate::value::sid(v)) as usize];
        let mut base: i64 = if r.wide {
            0i64
        } else { ((heap.units).len() as i64) };
        let mut length: i64 = if r.wide {
            ((heap.units).len() as i64)
        } else { crate::source_vm::latin1_len(heap) };
        if ((r.len > 0u32) && (((r.len) as i64) <= (length).wrapping_sub(((r.start) as i64)))) {
            for i in (r.start)..((r.start).wrapping_add(r.len)) {
                { let _ix3 = ((base).wrapping_add(((i) as i64))) as usize; let _rhs4 = true; units[_ix3] = _rhs4; }
            }
        }
    }
}

pub fn mark_activation(heap: &crate::source_vm::Heap, row: u32, values: &mut bbp_rt::ArenaVec<bool>, nodes: &mut bbp_rt::ArenaVec<bool>, units: &mut bbp_rt::ArenaVec<bool>, work: &mut bbp_rt::ArenaVec<i64>) {
    let mut a: crate::continuations::Activation = crate::continuations::activation(heap, ((row) as i64));
    for i in 0u32..(a.frame_count) {
        let mut f: crate::continuations::SavedFrame = { let _a0 = (((a.frames).wrapping_add(i)) as i64); crate::continuations::saved_frame(heap, _a0) };
        { let _a1 = f.callee; mark(heap, _a1, nodes, units, work) };
        { let _a2 = f.receiver; mark(heap, _a2, nodes, units, work) };
        { let _a3 = f.input; mark(heap, _a3, nodes, units, work) };
        { let _a4 = f.output; mark(heap, _a4, nodes, units, work) };
    }
    let mut first: i64 = ((a.values) as i64);
    for r in (first)..(crate::gs_std_std::min__i64((first).wrapping_add(((a.capacity) as i64)), ((values).len() as i64))) {
        values[(r) as usize] = true;
        { let _a5 = crate::source_vm::slot(heap, r); mark(heap, _a5, nodes, units, work) };
    }
    for i in 0u32..(a.handler_count) {
        match { let _a6 = (((a.handlers).wrapping_add(i)) as i64); crate::continuations::cont_row(heap, _a6) } {
            crate::continuations::Cont::Saved { h: s__h, } => {
                struct _Payload { h: crate::continuations::SavedHandler, }
                let s = _Payload { h: s__h, };
                {
                    { let _a7 = s.h.value; mark(heap, _a7, nodes, units, work) };
                }
            },
            _ => {
            },
        }
    }
}

pub fn mark_slot(heap: &crate::source_vm::Heap, mut v: crate::value::Value, nodes: &mut bbp_rt::ArenaVec<bool>, units: &mut bbp_rt::ArenaVec<bool>, work: &mut bbp_rt::ArenaVec<i64>) {
    if crate::value::is_accessor(v) {
        let mut p: crate::source_vm::Pair = crate::source_vm::pair(heap, v);
        { let _a0 = p.get; mark(heap, _a0, nodes, units, work) };
        { let _a1 = p.set; mark(heap, _a1, nodes, units, work) };
    } else {
        mark(heap, v, nodes, units, work);
    }
}

