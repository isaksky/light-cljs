// Emitted from crates/big-boy-pants-js/src/ephemerons.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct WaitingValue {
    pub slot: u32,
    pub next: u32,
}
unsafe impl bbp_rt::Pod for WaitingValue {}
impl Default for WaitingValue {
    fn default() -> Self {
        Self {
            slot: 0u32,
            next: 0u32,
        }
    }
}

pub fn weak_owner(e: &crate::reclaim::Evacuation, o: i64) -> bool {
    if (o < e.weak_floor) {
        return false;
    }
    let mut i: i64 = 0i64;
    while ((i).wrapping_add(1i64) < ((e.weak_foreign).len() as i64)) {
        if ((o >= ((e.weak_foreign[(i) as usize]) as i64)) && (o < ((e.weak_foreign[((i).wrapping_add(1i64)) as usize]) as i64))) {
            return false;
        }
        i = (i).wrapping_add(2i64);
    }
    return true;
}

pub fn trace_weak(e: &mut crate::reclaim::Evacuation, h: &crate::source_vm::Heap, o: i64) {
    let n: crate::source_vm::Node = *(crate::source_vm::node(h, o));
    if (n.count == 0u32) {
        return;
    }
    { let _pv0 = ((o) as u32); (e.weak_maps).push(_pv0) };
    let mut start: i64 = ((n.start) as i64);
    if (start < e.floor.values) {
        if (((e.weak_fixed).len() as i64) == 0i64) {
            { let _rn1 = (e.floor.values) as usize; let _rv2 = false; (e.weak_fixed).resize_with_val(_rn1, _rv2) };
        }
        for i in (start)..(crate::gs_std_std::min__i64((start).wrapping_add(((n.count) as i64)), e.floor.values)) {
            e.weak_fixed[(i) as usize] = true;
        }
    }
    let mut stride: i64 = crate::collections::entry_stride(((n.length) as i64));
    for i in 0u32..(n.function) {
        let mut at: i64 = (start).wrapping_add((((i) as i64)).wrapping_mul(stride));
        let mut key: crate::value::Value = crate::source_vm::slot(h, at);
        if crate::value::is_hole(key) {
            continue;
        }
        if (crate::value::is_object(key) && { let _a3 = ((crate::value::id(key)) as i64); crate::collections::keyword_key(h, _a3) }) {
            crate::reclaim::mark(e, h, key);
        }
        if !(crate::collections::valued_flavor(((n.length) as i64))) {
            continue;
        }
        let mut row: i64 = weak_row(key);
        if crate::reclaim::marked_node(&*(e), row) {
            { let _a4 = { let _a5 = (at).wrapping_add(1i64); crate::source_vm::slot(h, _a5) }; crate::reclaim::mark(e, h, _a4) };
            continue;
        }
        let mut k: i64 = (row).wrapping_sub(e.floor.nodes);
        { let _pv6 = WaitingValue { slot: (((at).wrapping_add(1i64)) as u32), next: (e.nodes[(k) as usize]).wrapping_shr((1i64) as u32), }; (e.waiting).push(_pv6) };
        { let _ix7 = (k) as usize; let _rhs8 = (((((e.waiting).len() as i64)).wrapping_shl((1i64) as u32)) as u32); e.nodes[_ix7] = _rhs8; }
    }
}

#[inline(always)]
pub fn weak_row(mut key: crate::value::Value) -> i64 {
    return if crate::value::is_object(key) {
        ((crate::value::id(key)) as i64)
    } else { crate::source_vm::symbol_node(key) };
}

pub fn mark_waiting(e: &mut crate::reclaim::Evacuation, h: &crate::source_vm::Heap, o: i64) {
    if (o < e.floor.nodes) {
        return;
    }
    let mut p: u32 = (e.nodes[((o).wrapping_sub(e.floor.nodes)) as usize]).wrapping_shr((1i64) as u32);
    while (p != 0u32) {
        let mut entry: WaitingValue = e.waiting[((p).wrapping_sub(1u32)) as usize];
        { let _a0 = { let _a1 = ((entry.slot) as i64); crate::source_vm::slot(h, _a1) }; crate::reclaim::mark(e, h, _a0) };
        p = entry.next;
    }
}

pub fn sweep_weak(e: &mut crate::reclaim::Evacuation, h: &mut crate::source_vm::Heap) {
    for wi in 0..(e.weak_maps).len() {
        let o = e.weak_maps[wi];
        let n: crate::source_vm::Node = *crate::source_vm::node(&*(h), ((o) as i64));
        let mut start: i64 = ((n.start) as i64);
        let mut stride: i64 = crate::collections::entry_stride(((n.length) as i64));
        let mut live: i64 = 0i64;
        for i in 0u32..(n.function) {
            let mut at: i64 = (start).wrapping_add((((i) as i64)).wrapping_mul(stride));
            let mut key: crate::value::Value = crate::source_vm::slot(&*(h), at);
            if (crate::value::is_hole(key) || !({ let _a0 = weak_row(key); crate::reclaim::marked_node(&*(e), _a0) })) {
                continue;
            }
            if (((i) as i64) != live) {
                for j in 0i64..(stride) {
                    { let _a1 = ((start).wrapping_add((live).wrapping_mul(stride))).wrapping_add(j); let _a2 = { let _a3 = (at).wrapping_add(j); crate::source_vm::slot(&*(h), _a3) }; crate::source_vm::set_slot(h, _a1, _a2) };
                }
            }
            live = (live).wrapping_add(1i64);
        }
        let mut capacity: i64 = crate::collections::entry_capacity(&n);
        if (start >= e.floor.values) {
            capacity = crate::gs_std_std::min__i64(capacity, crate::collections::rebuilt_capacity(live));
        }
        let mut count: i64 = (capacity).wrapping_mul((stride).wrapping_add(2i64));
        if ((((n.function) as i64) != live) || (((n.count) as i64) != count)) {
            for j in ((live).wrapping_mul(stride))..((capacity).wrapping_mul(stride)) {
                { let _a4 = (start).wrapping_add(j); let _a5 = crate::value::js_hole(); crate::source_vm::set_slot(h, _a4, _a5) };
            }
            {
                let nm = crate::source_vm::node_mut(h, ((o) as i64));
                nm.function = ((live) as u32);
                nm.value = crate::value::number(((live) as f64));
                nm.count = ((count) as u32);
            }
            crate::collections::reindex_run(h, ((o) as i64));
        }
        let mut limit: i64 = (start).wrapping_add((live).wrapping_mul(stride));
        crate::reclaim::keep_run(e, start, limit, false);
        { let _a6 = (start).wrapping_add(count); crate::reclaim::keep_run(e, limit, _a6, true) };
    }
}

