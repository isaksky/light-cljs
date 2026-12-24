// Emitted from crates/big-boy-pants-js/src/compiler_chunks.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ChunkKeys {
    pub chunk_type: crate::value::Value,
    pub cons_type: crate::value::Value,
    pub chunk_class: crate::value::Value,
    pub cons_class: crate::value::Value,
    pub comparisons: crate::value::Value,
    pub count: crate::value::Value,
    pub nth: crate::value::Value,
    pub drop: crate::value::Value,
    pub first: crate::value::Value,
    pub rest: crate::value::Value,
    pub next: crate::value::Value,
    pub sum: crate::value::Value,
    pub difference: crate::value::Value,
    pub product: crate::value::Value,
    pub quotient: crate::value::Value,
    pub off: crate::value::Value,
    pub end: crate::value::Value,
    pub step: crate::value::Value,
    pub hash: crate::value::Value,
    pub chunk: crate::value::Value,
    pub more: crate::value::Value,
    pub seq_key: crate::value::Value,
    pub next_key: crate::value::Value,
    pub first_key: crate::value::Value,
    pub rest_key: crate::value::Value,
    pub nth_key: crate::value::Value,
    pub count_key: crate::value::Value,
    pub drop_key: crate::value::Value,
}
unsafe impl bbp_rt::Pod for ChunkKeys {}
impl Default for ChunkKeys {
    fn default() -> Self {
        Self {
            chunk_type: crate::value::js_hole(),
            cons_type: crate::value::js_hole(),
            chunk_class: crate::value::js_hole(),
            cons_class: crate::value::js_hole(),
            comparisons: crate::value::js_hole(),
            count: crate::value::js_hole(),
            nth: crate::value::js_hole(),
            drop: crate::value::js_hole(),
            first: crate::value::js_hole(),
            rest: crate::value::js_hole(),
            next: crate::value::js_hole(),
            sum: crate::value::js_hole(),
            difference: crate::value::js_hole(),
            product: crate::value::js_hole(),
            quotient: crate::value::js_hole(),
            off: crate::value::js_hole(),
            end: crate::value::js_hole(),
            step: crate::value::js_hole(),
            hash: crate::value::js_hole(),
            chunk: crate::value::js_hole(),
            more: crate::value::js_hole(),
            seq_key: crate::value::js_hole(),
            next_key: crate::value::js_hole(),
            first_key: crate::value::js_hole(),
            rest_key: crate::value::js_hole(),
            nth_key: crate::value::js_hole(),
            count_key: crate::value::js_hole(),
            drop_key: crate::value::js_hole(),
        }
    }
}

pub fn chunk_prototype(h: &mut crate::source_vm::Heap, mut ctor: crate::value::Value, mut proto: crate::value::Value, fields: &[crate::value::Value]) -> bool {
    if (!(crate::value::is_object(proto)) || ({ let _a0 = h.intrinsic_keys.prototype_name; crate::compiler_intrinsics::data_slot(h, ctor, _a0) } != proto)) {
        return false;
    }
    let mut p: crate::value::Value = proto;
    for _ in 0i64..(4i64) {
        if (!(crate::value::is_object(p)) || ({ let _a1 = ((crate::value::id(p)) as i64); crate::source_vm::node(&*(h), _a1) }.kind != 0i8)) {
            return false;
        }
        for &key in (fields)[..].iter() {
            if { let _a2 = ((crate::value::id(p)) as i64); crate::source_vm::find_own(h, _a2, key) }.found {
                return false;
            }
        }
        p = { let _a3 = ((crate::value::id(p)) as i64); crate::realm::prototype(&*(h), _a3) };
        if crate::value::is_null(p) {
            return true;
        }
    }
    return false;
}

pub fn reduce_chunk(h: &mut crate::source_vm::Heap, args: &[crate::value::Value]) -> crate::value::Value {
    
    
    if (((((args).len() as i64) != 3i64) || !(crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) || !(crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)))) {
        return crate::value::js_hole();
    }
    let mut current: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut step: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize);
    if (((((((((step != h.intrinsic_keys.chunks.sum) && (step != h.intrinsic_keys.chunks.difference)) && (step != h.intrinsic_keys.chunks.product)) && (step != h.intrinsic_keys.chunks.quotient)) || !(crate::descriptor_export::export_object(h, current))) || ({ let _a0 = ((crate::value::id(current)) as i64); crate::realm::prototype(&*(h), _a0) } != h.intrinsic_keys.chunks.cons_class)) || ({ let _a1 = h.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(h, current, _a1) } != crate::value::number(17.0f64))) || ({ let _a2 = h.intrinsic_keys.slot_first; let _a3: crate::compiler_fields::FieldPosition = *(&h.intrinsic_keys.fields.on); crate::compiler_fields::field_value(h, _a2, &_a3) } != crate::value::boolean(true))) || ({ let _a4 = h.intrinsic_keys.chunks.comparisons; let _a5 = h.intrinsic_keys.on; crate::compiler_intrinsics::data_slot(h, _a4, _a5) } != crate::value::boolean(true))) {
        return crate::value::js_hole();
    }
    let mut chunk: crate::value::Value = { let _a6 = h.intrinsic_keys.chunks.chunk; crate::compiler_intrinsics::data_slot(h, current, _a6) };
    if (((!(crate::descriptor_export::export_object(h, chunk)) || ({ let _a7 = ((crate::value::id(chunk)) as i64); crate::realm::prototype(&*(h), _a7) } != h.intrinsic_keys.chunks.chunk_class)) || ({ let _a8 = h.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(h, chunk, _a8) } != crate::value::number(18.0f64))) || !(crate::value::is_null({ let _a9 = h.intrinsic_keys.chunks.step; crate::compiler_intrinsics::data_slot(h, chunk, _a9) }))) {
        return crate::value::js_hole();
    }
    let mut items: crate::value::Value = { let _a10 = h.intrinsic_keys.array; crate::compiler_intrinsics::data_slot(h, chunk, _a10) };
    let mut start: i64 = crate::source_vm::number_index({ let _a11 = h.intrinsic_keys.chunks.off; crate::compiler_intrinsics::data_slot(h, chunk, _a11) });
    let mut end: i64 = crate::source_vm::number_index({ let _a12 = h.intrinsic_keys.chunks.end; crate::compiler_intrinsics::data_slot(h, chunk, _a12) });
    if ((((((start < 0i64) || (end <= (start).wrapping_add(1i64))) || ((end).wrapping_sub(start) > 64i64)) || !(crate::value::is_object(items))) || crate::value::is_hole({ let _a13 = h.intrinsic_keys.descriptors.first; crate::compiler_intrinsics::data_slot(h, chunk, _a13) })) || crate::value::is_hole({ let _a14 = h.intrinsic_keys.chunks.more; crate::compiler_intrinsics::data_slot(h, current, _a14) })) {
        return crate::value::js_hole();
    }
    if (((((((((((((((!({ let _a15 = h.intrinsic_keys.chunks.next_key; let _a16 = h.intrinsic_keys.chunks.next; chunk_method(h, current, _a15, _a16) }) || ({ let _a17 = h.intrinsic_keys.chunks.rest_key; crate::compiler_intrinsics::data_slot(h, current, _a17) } != h.intrinsic_keys.chunks.rest)) || ({ let _a18 = h.intrinsic_keys.chunks.count_key; crate::compiler_intrinsics::data_slot(h, chunk, _a18) } != h.intrinsic_keys.chunks.count)) || ({ let _a19 = h.intrinsic_keys.chunks.drop_key; crate::compiler_intrinsics::data_slot(h, chunk, _a19) } != h.intrinsic_keys.chunks.drop)) || !({ let _a20 = h.intrinsic_keys.chunks.cons_class; let _a21 = h.intrinsic_keys.chunks.first_key; let _a22 = h.intrinsic_keys.chunks.first; chunk_method(h, _a20, _a21, _a22) })) || !({ let _a23 = h.intrinsic_keys.chunks.cons_class; let _a24 = h.intrinsic_keys.chunks.next_key; let _a25 = h.intrinsic_keys.chunks.next; chunk_method(h, _a23, _a24, _a25) })) || ({ let _a26 = h.intrinsic_keys.chunks.cons_class; let _a27 = h.intrinsic_keys.chunks.rest_key; crate::compiler_intrinsics::data_slot(h, _a26, _a27) } != h.intrinsic_keys.chunks.rest)) || ({ let _a28 = h.intrinsic_keys.chunks.cons_class; let _a29 = h.intrinsic_keys.chunks.seq_key; crate::compiler_intrinsics::data_slot(h, _a28, _a29) } != h.intrinsic_keys.sequences.self_seq)) || ({ let _a30 = h.intrinsic_keys.chunks.cons_class; let _a31 = h.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(h, _a30, _a31) } != crate::value::number(17.0f64))) || ({ let _a32 = h.intrinsic_keys.chunks.chunk_class; let _a33 = h.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(h, _a32, _a33) } != crate::value::number(18.0f64))) || ({ let _a34 = h.intrinsic_keys.chunks.chunk_class; let _a35 = h.intrinsic_keys.chunks.nth_key; crate::compiler_intrinsics::data_slot(h, _a34, _a35) } != h.intrinsic_keys.chunks.nth)) || ({ let _a36 = h.intrinsic_keys.chunks.chunk_class; let _a37 = h.intrinsic_keys.chunks.count_key; crate::compiler_intrinsics::data_slot(h, _a36, _a37) } != h.intrinsic_keys.chunks.count)) || ({ let _a38 = h.intrinsic_keys.chunks.chunk_class; let _a39 = h.intrinsic_keys.chunks.drop_key; crate::compiler_intrinsics::data_slot(h, _a38, _a39) } != h.intrinsic_keys.chunks.drop)) || !(crate::compiler_intrinsics::can_stamp(h))) || !({ let _a40 = h.intrinsic_keys.chunks.chunk_type; let _a41 = h.intrinsic_keys.chunks.chunk_class; let _a42: [crate::value::Value; 5] = [h.intrinsic_keys.array, h.intrinsic_keys.chunks.off, h.intrinsic_keys.chunks.end, h.intrinsic_keys.descriptors.first, h.intrinsic_keys.chunks.step]; chunk_prototype(h, _a40, _a41, &_a42[..]) })) || !({ let _a43 = h.intrinsic_keys.chunks.cons_type; let _a44 = h.intrinsic_keys.chunks.cons_class; let _a45: [crate::value::Value; 3] = [h.intrinsic_keys.chunks.chunk, h.intrinsic_keys.chunks.more, h.intrinsic_keys.chunks.hash]; chunk_prototype(h, _a43, _a44, &_a45[..]) })) {
        return crate::value::js_hole();
    }
    let mut result: f64 = crate::value::num(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize));
    for i in ((start).wrapping_add(1i64))..(end) {
        let mut item: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(h), items, i);
        if !(crate::value::is_number(item)) {
            return crate::value::js_hole();
        }
        if (step == h.intrinsic_keys.chunks.sum) {
            result += crate::value::num(item);
        } else if (step == h.intrinsic_keys.chunks.difference) {
            result -= crate::value::num(item);
        } else if (step == h.intrinsic_keys.chunks.product) {
            result *= crate::value::num(item);
        } else {
            result /= crate::value::num(item);
        }
    }
    return crate::value::number(result);
}

pub fn chunk_method(h: &mut crate::source_vm::Heap, mut obj: crate::value::Value, mut key: crate::value::Value, mut method: crate::value::Value) -> bool {
    return ((crate::value::is_object(method) && (crate::compiler_intrinsics::data_slot(h, obj, key) == method)) && crate::compiler_fields::ordinary_call(h, method));
}

pub fn chunk_item(h: &mut crate::source_vm::Heap, args: &[crate::value::Value]) -> crate::value::Value {
    
    
    if (((((((args).len() as i64) != 3i64) || !(crate::value::is_undefined(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize)))) || !(crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize)))) || ({ let _a0 = h.intrinsic_keys.slot_first; let _a1: crate::compiler_fields::FieldPosition = *(&h.intrinsic_keys.fields.on); crate::compiler_fields::field_value(h, _a0, &_a1) } != crate::value::boolean(true))) || ({ let _a2 = h.intrinsic_keys.chunks.comparisons; let _a3 = h.intrinsic_keys.on; crate::compiler_intrinsics::data_slot(h, _a2, _a3) } != crate::value::boolean(true))) {
        return crate::value::js_hole();
    }
    let mut v: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut i: i64 = crate::source_vm::number_index(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize));
    if ((((i < 0i64) || !(crate::descriptor_export::export_object(h, v))) || ({ let _a4 = h.intrinsic_keys.kind; crate::compiler_intrinsics::data_slot(h, v, _a4) } != crate::value::number(18.0f64))) || !({ let _a5 = h.intrinsic_keys.chunks.nth_key; let _a6 = h.intrinsic_keys.chunks.nth; chunk_method(h, v, _a5, _a6) })) {
        return crate::value::js_hole();
    }
    let mut start: i64 = crate::source_vm::number_index({ let _a7 = h.intrinsic_keys.chunks.off; crate::compiler_intrinsics::data_slot(h, v, _a7) });
    let mut end: i64 = crate::source_vm::number_index({ let _a8 = h.intrinsic_keys.chunks.end; crate::compiler_intrinsics::data_slot(h, v, _a8) });
    let mut step: crate::value::Value = { let _a9 = h.intrinsic_keys.chunks.step; crate::compiler_intrinsics::data_slot(h, v, _a9) };
    let mut items: crate::value::Value = { let _a10 = h.intrinsic_keys.array; crate::compiler_intrinsics::data_slot(h, v, _a10) };
    if (((start < 0i64) || ((start).wrapping_add(i) >= end)) || (crate::value::is_hole(items) || crate::value::is_undefined(items))) {
        return crate::value::js_hole();
    }
    if crate::value::is_null(step) {
        return { let _a11 = (start).wrapping_add(i); crate::compiler_intrinsics::dense_slot(&*(h), items, _a11) };
    }
    let mut first: crate::value::Value = { let _a12 = h.intrinsic_keys.descriptors.first; crate::compiler_intrinsics::data_slot(h, v, _a12) };
    if (!(crate::value::is_number(first)) || !(crate::value::is_number(step))) {
        return crate::value::js_hole();
    }
    return crate::value::number((crate::value::num(first) + (crate::value::num(bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)) * crate::value::num(step))));
}



pub fn chunk_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> ChunkKeys {
    return ChunkKeys { chunk_type: crate::compiler_intrinsics::binding(h, t, b"ArrayChunkCell" as &[u8]), cons_type: crate::compiler_intrinsics::binding(h, t, b"ChunkedConsCell" as &[u8]), chunk_class: crate::compiler_intrinsics::binding(h, t, b"chunkClass" as &[u8]), cons_class: crate::compiler_intrinsics::binding(h, t, b"consClass" as &[u8]), comparisons: crate::compiler_intrinsics::binding(h, t, b"fieldComparisons" as &[u8]), count: crate::compiler_intrinsics::binding(h, t, b"arrayChunkCountSlot" as &[u8]), nth: crate::compiler_intrinsics::binding(h, t, b"arrayChunkNth2Slot" as &[u8]), drop: crate::compiler_intrinsics::binding(h, t, b"arrayChunkDropFirstSlot" as &[u8]), first: crate::compiler_intrinsics::binding(h, t, b"chunkFirstMethod" as &[u8]), rest: crate::compiler_intrinsics::binding(h, t, b"chunkRestMethod" as &[u8]), next: crate::compiler_intrinsics::binding(h, t, b"chunkNextMethod" as &[u8]), sum: crate::compiler_intrinsics::binding(h, t, b"sumStep" as &[u8]), difference: crate::compiler_intrinsics::binding(h, t, b"differenceStep" as &[u8]), product: crate::compiler_intrinsics::binding(h, t, b"productStep" as &[u8]), quotient: crate::compiler_intrinsics::binding(h, t, b"quotientStep" as &[u8]), off: crate::source_vm::key_named(h, b"off$LKEY" as &[u8]), end: crate::source_vm::key_named(h, b"end$LKEY" as &[u8]), step: crate::source_vm::key_named(h, b"step$LKEY" as &[u8]), hash: crate::source_vm::key_named(h, b"hash$LKEY" as &[u8]), chunk: crate::source_vm::key_named(h, b"chunk$LKEY" as &[u8]), more: crate::source_vm::key_named(h, b"more$LKEY" as &[u8]), seq_key: crate::source_vm::key_named(h, b"cljs$core$ISeqable$_seq$arity$1$LKEY" as &[u8]), next_key: crate::source_vm::key_named(h, b"cljs$core$INext$_next$arity$1$LKEY" as &[u8]), first_key: crate::source_vm::key_named(h, b"cljs$core$ISeq$_first$arity$1$LKEY" as &[u8]), rest_key: crate::source_vm::key_named(h, b"cljs$core$ISeq$_rest$arity$1$LKEY" as &[u8]), nth_key: crate::source_vm::key_named(h, b"cljs$core$IIndexed$_nth$arity$2$LKEY" as &[u8]), count_key: crate::source_vm::key_named(h, b"cljs$core$ICounted$_count$arity$1$LKEY" as &[u8]), drop_key: crate::source_vm::key_named(h, b"cljs$core$IChunk$_drop_first$arity$1$LKEY" as &[u8]), };
}
