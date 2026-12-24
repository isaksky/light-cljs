// Emitted from crates/big-boy-pants-js/src/templates.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct TemplateSite {
    pub op: u32,
    pub object: u32,
}
unsafe impl bbp_rt::Pod for TemplateSite {}
impl Default for TemplateSite {
    fn default() -> Self {
        Self {
            op: 0u32,
            object: 0u32,
        }
    }
}

pub fn template_object(job: &mut crate::source_vm::Job<'_>, at: i64, count: i64) {
    
    let mut base: i64 = (((job.operands).len() as i64)).wrapping_sub((2i64).wrapping_mul(count));
    if ((count <= 0i64) || (base < job.frames[((((job.frames).len() as i64)).wrapping_sub(1i64)) as usize].operand_base)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut i: i64 = ((job.templates).len() as i64);
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        if (((job.templates[(i) as usize].op) as i64) == at) {
            (job.operands).truncate_checked((base) as usize);
            { let _pv0 = crate::value::object(((job.templates[(i) as usize].object) as i64)); (job.operands).push(_pv0) };
            return;
        }
    }
    let mut cooked: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut raw: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for k in 0i64..(count) {
        let mut c: crate::value::Value = job.operands[((base).wrapping_add((2i64).wrapping_mul(k))) as usize];
        let mut r: crate::value::Value = job.operands[(((base).wrapping_add((2i64).wrapping_mul(k))).wrapping_add(1i64)) as usize];
        if (((!((crate::value::is_string(c) || crate::value::is_undefined(c))) || !(crate::value::is_string(r))) || !(crate::source_vm::valid(job.heap, c))) || !(crate::source_vm::valid(job.heap, r))) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return;
        }
        (cooked).push(c);
        (raw).push(r);
    }
    if (!(crate::source_vm::nodes_fit(&*(job.heap), 2i64)) || !({ let _a1 = (2i64).wrapping_mul(count); crate::source_vm::values_fit(&*(job.heap), _a1) })) {
        crate::source_vm::memory(job.heap);
        return;
    }
    if !({ let _a2 = (2i64).wrapping_mul(count); crate::source_vm::charge(job.heap, _a2) }) {
        return;
    }
    let mut raw_start: i64 = { let _a3 = crate::value::js_undefined(); crate::source_vm::add_values(job.heap, &(raw)[..], 0i64, _a3) };
    if (raw_start < 0i64) {
        return;
    }
    let mut raw_array: crate::value::Value = { let _a4 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: ((count) as u32), start: ((raw_start) as u32), count: ((count) as u32), value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a4) };
    if !(crate::value::is_object(raw_array)) {
        return;
    }
    { let _a5 = ((crate::value::id(raw_array)) as i64); freeze_template(job.heap, _a5) };
    let mut cooked_start: i64 = { let _a6 = crate::value::js_undefined(); crate::source_vm::add_values(job.heap, &(cooked)[..], 0i64, _a6) };
    if (cooked_start < 0i64) {
        return;
    }
    let mut template: crate::value::Value = { let _a7 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: ((count) as u32), start: ((cooked_start) as u32), count: ((count) as u32), value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a7) };
    if !(crate::value::is_object(template)) {
        return;
    }
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"raw" as &[u8]);
    if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a8 = ((crate::value::id(template)) as i64); crate::source_vm::add_own(job.heap, _a8, k, raw_array, 0u8) })) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::memory(job.heap);
        }
        return;
    }
    { let _a9 = ((crate::value::id(template)) as i64); freeze_template(job.heap, _a9) };
    { let _pv10 = TemplateSite { op: ((at) as u32), object: crate::value::id(template), }; (job.templates).push(_pv10) };
    (job.operands).truncate_checked((base) as usize);
    (job.operands).push(template);
}

pub fn freeze_template(heap: &mut crate::source_vm::Heap, o: i64) {
    crate::source_vm::node_mut(heap, o).function = (((crate::source_vm::node(&*(heap), o).function | 4u32) | 8u32) | 1u32);
    crate::source_vm::set_flag(crate::source_vm::node_mut(heap, o), 4u8, true);
}

