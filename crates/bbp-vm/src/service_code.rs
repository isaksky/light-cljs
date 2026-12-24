// Emitted from crates/big-boy-pants-js/src/service_code.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn thaw(c: &mut crate::source_vm::Code, id: i64) -> bool {
    let mut f: crate::source_vm::Function = c.functions[(id) as usize];
    let mut base: i64 = ((c.ins).len() as i64);
    let mut at: i64 = ((c.cold[(id) as usize]) as i64);
    if ((((at == 0i64) || (at > ((c.image).len() as i64))) || (((f.count) as i64) > ((((c.image).len() as i64)).wrapping_sub(at) / 6i64))) || ((base).wrapping_add(((f.count) as i64)) > 4294967295i64)) {
        return false;
    }
    let mut spans: crate::source_vm::SpanWriter = crate::source_vm::SpanWriter { meta: crate::source_vm::SpanMeta { offset: 0u32, base: 0u32, }, previous: 0i64, start: 0u32, end: 0u32, count: 0i64, };
    let mut previous: i64 = 0i64;
    let mut expected: i64 = 0i64;
    for i in 0u32..(f.count) {
        if (at >= ((c.image).len() as i64)) {
            return false;
        }
        let mut code: u8 = c.image[(at) as usize];
        at = (at).wrapping_add(1i64);
        let mut flags: i64 = read_word(&(c.image)[..], &mut at);
        let mut arg: i64 = read_word(&(c.image)[..], &mut at);
        let mut offset: i64 = read_word(&(c.image)[..], &mut at);
        let mut delta: i64 = read_word(&(c.image)[..], &mut at);
        let mut width: i64 = read_word(&(c.image)[..], &mut at);
        let mut start: i64 = (previous).wrapping_add(if ((delta & 1i64) == 0i64) {
            (delta / 2i64)
        } else { (-1i64).wrapping_sub((delta / 2i64)) });
        let mut descriptor: i64 = crate::export_schema::export_descriptor(((code) as i64));
        let mut size: i64 = (descriptor).wrapping_shr((16i64) as u32);
        if (((((((((((((flags < 0i64) || (flags > 131075i64)) || (arg < 0i64)) || (arg > 4294967295i64)) || (offset != expected)) || (descriptor < 0i64)) || ((size == 0i64) && (arg != 0i64))) || ((size == 2i64) && (arg > 65535i64))) || (((flags & 1i64) != 0i64) && !(crate::export_schema::export_direct_eval_call(((code) as i64))))) || (delta < 0i64)) || (width < 0i64)) || (start < 0i64)) || ((start).wrapping_add(width) > ((c.source_bytes).len() as i64))) {
            return false;
        }
        expected = (expected).wrapping_add((1i64).wrapping_add(size));
        let mut op: crate::source_vm::Op = crate::source_vm::Op { code: code, direct_eval: ((flags & 1i64) == 1i64), arg: ((arg) as u32), offset: ((offset) as u32), start: ((start) as u32), end: (((start).wrapping_add(width)) as u32), depth: ((((flags / 2i64)).wrapping_sub(1i64)) as i32), };
        if crate::source_vm::branches(((op.code) as i64)) {
            if ((op.arg < f.start) || (op.arg >= (f.start).wrapping_add(f.count))) {
                return false;
            }
            op.arg = (((base).wrapping_add((((op.arg).wrapping_sub(f.start)) as i64))) as u32);
        }
        { let _pv0 = crate::source_vm::instruction(op); (c.ins).push(_pv0) };
        { let _a1 = (base).wrapping_add(((i) as i64)); let _a2 = ((op.depth) as i64); crate::source_vm::push_depth(c, _a1, _a2) };
        { let _a3 = op.start; let _a4 = op.end; crate::source_vm::add_span(&mut c.spans, &mut spans, _a3, _a4) };
        if (op.code == 14u8) {
            { let _a5 = ((f.constants) as i64); let _a6 = (((c.ins).len() as i64)).wrapping_sub(1i64); crate::source_vm::record_branch(c, base, _a5, _a6) };
        }
        previous = start;
    }
    { let _a7: crate::source_vm::Function = *(&f); crate::source_vm::fuse_function(c, &_a7, base) };
    while (((c.span_meta).len() as i64) <= id) {
        { let _pv8 = crate::source_vm::SpanMeta { offset: 0u32, base: 0u32, }; (c.span_meta).push(_pv8) };
    }
    crate::source_vm::flush_span(&mut c.spans, &mut spans);
    { let _ix9 = (id) as usize; let _rhs10 = spans.meta; c.span_meta[_ix9] = _rhs10; }
    { let _ix11 = (id) as usize; let _rhs12 = ((base) as u32); c.functions[_ix11].start = _rhs12; }
    c.cold[(id) as usize] = 0u32;
    return true;
}

#[inline(always)]
pub fn read_word(data: &[u8], at: &mut i64) -> i64 {
    let mut word: i64 = 0i64;
    for i in 0i64..(5i64) {
        if ((*at) >= ((data).len() as i64)) {
            return -1i64;
        }
        let mut b: u8 = data[((*at)) as usize];
        *at = (*at).wrapping_add(1i64);
        word |= ((((b & 127u8)) as i64)).wrapping_shl(((7i64).wrapping_mul(i)) as u32);
        if (b < 128u8) {
            return word;
        }
    }
    return -1i64;
}

