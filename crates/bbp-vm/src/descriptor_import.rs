// Emitted from crates/big-boy-pants-js/src/descriptor_import.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ImportKeys {
    pub pop: crate::value::Value,
    pub set_method: crate::value::Value,
    pub environment: crate::value::Value,
    pub character: crate::value::Value,
    pub set_tag: crate::value::Value,
    pub regex: crate::value::Value,
    pub instant: crate::value::Value,
    pub uuid: crate::value::Value,
    pub queue: crate::value::Value,
    pub js_array: crate::value::Value,
    pub js_object: crate::value::Value,
    pub slash: crate::value::Value,
    pub slice: crate::value::Value,
    pub generated: crate::value::Value,
    pub symbol: crate::value::Value,
    pub vector: crate::value::Value,
    pub list: crate::value::Value,
    pub empty: crate::value::Value,
}
unsafe impl bbp_rt::Pod for ImportKeys {}
impl Default for ImportKeys {
    fn default() -> Self {
        Self {
            pop: crate::value::js_hole(),
            set_method: crate::value::js_hole(),
            environment: crate::value::js_hole(),
            character: crate::value::js_hole(),
            set_tag: crate::value::js_hole(),
            regex: crate::value::js_hole(),
            instant: crate::value::js_hole(),
            uuid: crate::value::js_hole(),
            queue: crate::value::js_hole(),
            js_array: crate::value::js_hole(),
            js_object: crate::value::js_hole(),
            slash: crate::value::js_hole(),
            slice: crate::value::js_hole(),
            generated: crate::value::js_hole(),
            symbol: crate::value::js_hole(),
            vector: crate::value::js_hole(),
            list: crate::value::js_hole(),
            empty: crate::value::js_hole(),
        }
    }
}

pub fn decode_descriptors(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> bool {
    if ((((args).len() as i64) != 9i64) || !(import_stack(job, args))) {
        return false;
    }
    
    let mut stack: u32 = crate::value::id(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize));
    for _ in 0i64..(4096i64) {
        let mut top: i64 = ((crate::source_vm::node(&*(job.heap), ((stack) as i64)).length) as i64);
        if (top == 0i64) {
            return true;
        }
        if ((top < 2i64) || (top > ((crate::source_vm::node(&*(job.heap), ((stack) as i64)).count) as i64))) {
            return false;
        }
        let mut row: crate::value::Value = { let _a0 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); let _a1 = (top).wrapping_sub(2i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), _a0, _a1) };
        let mut ready: crate::value::Value = { let _a2 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); let _a3 = (top).wrapping_sub(1i64); crate::compiler_intrinsics::dense_slot(&*(job.heap), _a2, _a3) };
        if (!(crate::value::is_bool(ready)) || (row == bbp_rt::idx_nobc(&(args)[..], (0i64) as usize))) {
            return false;
        }
        let mut tag: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), row, 0i64);
        let mut meta: crate::value::Value = import_field(job.heap, row, 2i64);
        let mut payload: crate::value::Value = import_field(job.heap, row, 3i64);
        if (((!(crate::value::is_string(tag)) || crate::value::is_hole(meta)) || crate::value::is_hole(payload)) || (payload == bbp_rt::idx_nobc(&(args)[..], (0i64) as usize))) {
            return false;
        }
        if (ready == crate::value::boolean(false)) {
            if !(expand_descriptor(job.heap, ((stack) as i64), top, tag, meta, payload)) {
                return false;
            }
            continue;
        }
        if ((!(crate::value::is_null(meta)) && !(crate::value::is_undefined(meta))) || !(import_leaf(job, args, row, tag, payload))) {
            return false;
        }
        crate::source_vm::note_completed_write(job.heap, ((stack) as i64));
        { let _a4 = (top).wrapping_sub(1i64); let _a5 = crate::source_vm::hole(); crate::source_vm::write_array_slot(job.heap, ((stack) as i64), _a4, _a5) };
        { let _a6 = (top).wrapping_sub(2i64); let _a7 = crate::source_vm::hole(); crate::source_vm::write_array_slot(job.heap, ((stack) as i64), _a6, _a7) };
        crate::source_vm::node_mut(job.heap, ((stack) as i64)).length = (((top).wrapping_sub(2i64)) as u32);
    }
    return false;
}

#[inline(always)]
fn plain_import_coll(h: &crate::source_vm::Heap, v: crate::value::Value, kind: i64, proto_row: i64) -> bool {
    if !crate::collections::is_collection(h, v, kind) {
        return false;
    }
    let n = crate::source_vm::node(h, crate::value::id(v) as i64);
    crate::source_vm::key_count(n) == 0u32
        && !crate::source_vm::initialized(n)
        && crate::source_vm::proto(n, &(h.extras)[..]) == crate::value::object(proto_row)
}

#[inline(always)]
fn plain_import_array(h: &crate::source_vm::Heap, v: crate::value::Value) -> bool {
    let n = crate::source_vm::node(h, crate::value::id(v) as i64);
    crate::source_vm::key_count(n) == 0u32
        && !crate::source_vm::initialized(n)
        && crate::source_vm::implicit_parent(n)
}

pub fn import_stack(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> bool {
    let mut pending: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut values: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize);
    let mut borrowed: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (4i64) as usize);
    let mut primitives: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (5i64) as usize);
    if job.heap.resolution.import_clean_epoch == job.heap.resolution.proto_epoch
        && crate::source_vm::dense_access(job, pending)
        && crate::source_vm::writable(&*(job), crate::value::id(pending) as i64)
        && plain_import_array(&*(job.heap), pending)
        && plain_import_coll(&*(job.heap), values, 0i64, crate::realm::map_prototype_row())
        && crate::source_vm::writable(&*(job), crate::value::id(values) as i64)
        && plain_import_coll(&*(job.heap), borrowed, 2i64, crate::realm::weak_map_prototype_row())
        && crate::source_vm::writable(&*(job), crate::value::id(borrowed) as i64)
        && plain_import_coll(&*(job.heap), primitives, 0i64, crate::realm::map_prototype_row())
        && crate::source_vm::writable(&*(job), crate::value::id(primitives) as i64)
    {
        return true;
    }
    if (((((((((((((!(crate::source_vm::dense_access(job, pending)) || !({ let _a0 = ((crate::value::id(pending)) as i64); crate::source_vm::writable(&*(job), _a0) })) || !({ let _a1 = { let _a2 = job.heap.intrinsic_keys.descriptors.push; crate::compiler_intrinsics::data_slot(job.heap, pending, _a2) }; let _a3 = crate::realm::Builtin::ArrayPrototypePush; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a1, _a3) })) || !({ let _a4 = { let _a5 = job.heap.intrinsic_keys.imports.pop; crate::compiler_intrinsics::data_slot(job.heap, pending, _a5) }; let _a6 = crate::realm::Builtin::ArrayPrototypePop; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a4, _a6) })) || !(crate::collections::is_collection(&*(job.heap), values, 0i64))) || !({ let _a7 = ((crate::value::id(values)) as i64); crate::source_vm::writable(&*(job), _a7) })) || !({ let _a8 = { let _a9 = job.heap.intrinsic_keys.get; crate::compiler_intrinsics::data_slot(job.heap, values, _a9) }; let _a10 = crate::realm::Builtin::MapPrototypeGet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a8, _a10) })) || !({ let _a11 = { let _a12 = job.heap.intrinsic_keys.imports.set_method; crate::compiler_intrinsics::data_slot(job.heap, values, _a12) }; let _a13 = crate::realm::Builtin::MapPrototypeSet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a11, _a13) })) || !(crate::collections::is_collection(&*(job.heap), borrowed, 2i64))) || !({ let _a14 = ((crate::value::id(borrowed)) as i64); crate::source_vm::writable(&*(job), _a14) })) || !({ let _a15 = { let _a16 = job.heap.intrinsic_keys.imports.set_method; crate::compiler_intrinsics::data_slot(job.heap, borrowed, _a16) }; let _a17 = crate::realm::Builtin::WeakMapPrototypeSet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a15, _a17) })) || !(crate::collections::is_collection(&*(job.heap), primitives, 0i64))) || !({ let _a18 = ((crate::value::id(primitives)) as i64); crate::source_vm::writable(&*(job), _a18) })) || !({ let _a19 = { let _a20 = job.heap.intrinsic_keys.imports.set_method; crate::compiler_intrinsics::data_slot(job.heap, primitives, _a20) }; let _a21 = crate::realm::Builtin::MapPrototypeSet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a19, _a21) })) {
        return false;
    }
    if plain_import_array(&*(job.heap), pending)
        && plain_import_coll(&*(job.heap), values, 0i64, crate::realm::map_prototype_row())
        && plain_import_coll(&*(job.heap), borrowed, 2i64, crate::realm::weak_map_prototype_row())
        && plain_import_coll(&*(job.heap), primitives, 0i64, crate::realm::map_prototype_row())
    {
        if crate::source_vm::watch_proto(job.heap, crate::realm::array_prototype_row())
            && crate::source_vm::watch_proto(job.heap, crate::realm::map_prototype_row())
            && crate::source_vm::watch_proto(job.heap, crate::realm::weak_map_prototype_row())
            && crate::source_vm::watch_proto(job.heap, crate::realm::object_prototype_row())
        {
            job.heap.resolution.import_clean_epoch = job.heap.resolution.proto_epoch;
        }
    }
    return true;
}

pub fn import_field(h: &mut crate::source_vm::Heap, mut a: crate::value::Value, i: i64) -> crate::value::Value {
    if !(crate::value::is_object(a)) {
        return crate::value::js_hole();
    }
    let row: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(h), _a0) });
    if ((row.kind != 1i8) || crate::source_vm::initialized(&row)) {
        return crate::value::js_hole();
    }
    if (i < ((row.length) as i64)) {
        return crate::compiler_intrinsics::dense_slot(&*(h), a, i);
    }
    return if crate::source_vm::implicit_parent(&row) {
        crate::value::js_undefined()
    } else { crate::value::js_hole() };
}

pub fn expand_descriptor(h: &mut crate::source_vm::Heap, stack: i64, top: i64, mut tag: crate::value::Value, mut meta: crate::value::Value, mut payload: crate::value::Value) -> bool {
    
    
    
    let mut many: bool = ((({ let _a0 = h.intrinsic_keys.descriptors.list; crate::source_vm::same_text(&*(h), tag, _a0) } || { let _a1 = h.intrinsic_keys.descriptors.vector; crate::source_vm::same_text(&*(h), tag, _a1) }) || { let _a2 = h.intrinsic_keys.descriptors.map; crate::source_vm::same_text(&*(h), tag, _a2) }) || { let _a3 = h.intrinsic_keys.imports.set_tag; crate::source_vm::same_text(&*(h), tag, _a3) });
    let mut one: bool = (!(many) && ((((({ let _a4 = h.intrinsic_keys.imports.regex; crate::source_vm::same_text(&*(h), tag, _a4) } || { let _a5 = h.intrinsic_keys.imports.instant; crate::source_vm::same_text(&*(h), tag, _a5) }) || { let _a6 = h.intrinsic_keys.imports.uuid; crate::source_vm::same_text(&*(h), tag, _a6) }) || { let _a7 = h.intrinsic_keys.imports.queue; crate::source_vm::same_text(&*(h), tag, _a7) }) || { let _a8 = h.intrinsic_keys.imports.js_array; crate::source_vm::same_text(&*(h), tag, _a8) }) || { let _a9 = h.intrinsic_keys.imports.js_object; crate::source_vm::same_text(&*(h), tag, _a9) }));
    let mut count: i64 = if one {
        1i64
    } else { 0i64 };
    if many {
        if ((!(crate::value::is_object(payload)) || ({ let _a10 = ((crate::value::id(payload)) as i64); crate::source_vm::node(&*(h), _a10) }.kind != 1i8)) || crate::source_vm::initialized({ let _a11 = ((crate::value::id(payload)) as i64); crate::source_vm::node(&*(h), _a11) })) {
            return false;
        }
        count = (({ let _a12 = ((crate::value::id(payload)) as i64); crate::source_vm::node(&*(h), _a12) }.length) as i64);
        if (count > 16384i64) {
            return false;
        }
        for i in 0i64..(count) {
            if crate::value::is_hole(crate::compiler_intrinsics::dense_slot(&*(h), payload, i)) {
                return false;
            }
        }
    }
    let mut metadata: bool = (!(crate::value::is_null(meta)) && !(crate::value::is_undefined(meta)));
    let mut end: i64 = ((top).wrapping_add((2i64).wrapping_mul(count))).wrapping_add(if metadata {
        2i64
    } else { 0i64 });
    if ((end > ((crate::source_vm::node(&*(h), stack).count) as i64)) && !({ let _a13 = (end).wrapping_sub(1i64); crate::source_vm::element_room(h, stack, _a13) })) {
        return false;
    }
    crate::source_vm::note_completed_write(h, stack);
    { let _a14 = (top).wrapping_sub(1i64); let _a15 = crate::value::boolean(true); crate::source_vm::write_array_slot(h, stack, _a14, _a15) };
    let mut pos: i64 = top;
    if metadata {
        crate::source_vm::write_array_slot(h, stack, pos, meta);
        { let _a16 = (pos).wrapping_add(1i64); let _a17 = crate::value::boolean(false); crate::source_vm::write_array_slot(h, stack, _a16, _a17) };
        pos = (pos).wrapping_add(2i64);
    }
    for j in 0i64..(count) {
        let mut child: crate::value::Value = if many {
            { let _a18 = ((count).wrapping_sub(1i64)).wrapping_sub(j); crate::compiler_intrinsics::dense_slot(&*(h), payload, _a18) }
        } else { payload };
        crate::source_vm::write_array_slot(h, stack, pos, child);
        { let _a19 = (pos).wrapping_add(1i64); let _a20 = crate::value::boolean(false); crate::source_vm::write_array_slot(h, stack, _a19, _a20) };
        pos = (pos).wrapping_add(2i64);
    }
    crate::source_vm::node_mut(h, stack).length = ((end) as u32);
    return true;
}

pub fn import_leaf(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value], mut row: crate::value::Value, mut tag: crate::value::Value, mut payload: crate::value::Value) -> bool {
    
    
    
    let mut reuse: bool = (bbp_rt::idx_nobc(&(args)[..], (3i64) as usize) == crate::value::boolean(true));
    let mut id: crate::value::Value = import_field(job.heap, row, 1i64);
    let mut b: crate::value::Value = import_field(job.heap, row, 4i64);
    if (crate::value::is_hole(id) || crate::value::is_hole(b)) {
        return false;
    }
    let mut slot_id: crate::value::Value = crate::value::js_undefined();
    let mut update: crate::value::Value = crate::value::js_undefined();
    if !(reuse) {
        slot_id = import_field(job.heap, row, 5i64);
        if ((!(crate::value::is_null(slot_id)) && !(crate::value::is_undefined(slot_id))) && ((((crate::source_vm::number_index(slot_id) < 0i64) || !({ let _a0 = bbp_rt::idx_nobc(&(args)[..], (7i64) as usize); crate::collections::is_collection(&*(job.heap), _a0, 0i64) })) || !({ let _a1 = ((crate::value::id(bbp_rt::idx_nobc(&(args)[..], (7i64) as usize))) as i64); crate::source_vm::writable(&*(job), _a1) })) || !({ let _a2 = { let _a3 = bbp_rt::idx_nobc(&(args)[..], (7i64) as usize); let _a4 = job.heap.intrinsic_keys.imports.set_method; crate::compiler_intrinsics::data_slot(job.heap, _a3, _a4) }; let _a5 = crate::realm::Builtin::MapPrototypeSet; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a2, _a5) }))) {
            return false;
        }
        if (({ let _a6 = ((crate::value::id(row)) as i64); crate::source_vm::node(&*(job.heap), _a6) }.length > 6u32) && (row != bbp_rt::idx_nobc(&(args)[..], (8i64) as usize))) {
            let mut index: i64 = crate::source_vm::number_index(crate::compiler_intrinsics::dense_slot(&*(job.heap), row, 6i64));
            update = { let _a7 = { let _a8 = bbp_rt::idx_nobc(&(args)[..], (8i64) as usize); crate::compiler_intrinsics::dense_slot(&*(job.heap), _a8, 6i64) }; crate::compiler_intrinsics::dense_slot(&*(job.heap), _a7, index) };
            if ((((update == bbp_rt::idx_nobc(&(args)[..], (0i64) as usize)) || !(crate::source_vm::dense_access(job, update))) || !({ let _a9 = ((crate::value::id(update)) as i64); crate::source_vm::writable(&*(job), _a9) })) || !(crate::value::is_null(crate::compiler_intrinsics::dense_slot(&*(job.heap), update, 1i64)))) {
                return false;
            }
        }
    }
    let mut keyword: bool = { let _a10 = job.heap.intrinsic_keys.keyword; crate::source_vm::same_text(&*(job.heap), tag, _a10) };
    let mut value: crate::value::Value = crate::value::js_hole();
    if reuse {
        value = { let _a11 = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize); crate::compiler_intrinsics::cached_mapping(job.heap, _a11, row) };
    } else if { let _a12 = job.heap.intrinsic_keys.descriptors.nil; crate::source_vm::same_text(&*(job.heap), tag, _a12) } {
        value = crate::value::js_null();
    } else if ((({ let _a13 = job.heap.intrinsic_keys.descriptors.boolean_tag; crate::source_vm::same_text(&*(job.heap), tag, _a13) } || { let _a14 = job.heap.intrinsic_keys.descriptors.number_tag; crate::source_vm::same_text(&*(job.heap), tag, _a14) }) || { let _a15 = job.heap.intrinsic_keys.descriptors.string_tag; crate::source_vm::same_text(&*(job.heap), tag, _a15) }) || { let _a16 = job.heap.intrinsic_keys.imports.character; crate::source_vm::same_text(&*(job.heap), tag, _a16) }) {
        value = payload;
    } else if keyword {
        value = crate::compiler_intrinsics::existing_keyword(job.heap, payload, b);
    } else if { let _a17 = job.heap.intrinsic_keys.descriptors.map; crate::source_vm::same_text(&*(job.heap), tag, _a17) } {
        value = { let _a18 = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize); import_map(job, _a18, payload) };
    } else if { let _a19 = job.heap.intrinsic_keys.symbol; crate::source_vm::same_text(&*(job.heap), tag, _a19) } {
        value = import_symbol(job, payload, b);
    } else if ({ let _a20 = job.heap.intrinsic_keys.descriptors.list; crate::source_vm::same_text(&*(job.heap), tag, _a20) } || { let _a21 = job.heap.intrinsic_keys.descriptors.vector; crate::source_vm::same_text(&*(job.heap), tag, _a21) }) {
        value = { let _a22 = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize); let _a23 = { let _a24 = job.heap.intrinsic_keys.descriptors.vector; crate::source_vm::same_text(&*(job.heap), tag, _a24) }; import_sequence(job, _a22, payload, _a23) };
    } else if { let _a25 = job.heap.intrinsic_keys.imports.environment; crate::source_vm::same_text(&*(job.heap), tag, _a25) } {
        if ((!(crate::value::is_null(id)) || crate::value::is_object(update)) || !(crate::value::is_undefined(slot_id))) {
            return false;
        }
        value = { let _a26 = bbp_rt::idx_nobc(&(args)[..], (7i64) as usize); crate::compiler_intrinsics::cached_mapping(job.heap, _a26, payload) };
    }
    if crate::value::is_hole(value) {
        return false;
    }
    if ((!(crate::value::is_null(id)) && !(crate::value::is_undefined(id))) && !((crate::value::is_number(id) && (crate::value::num(id) == 0.0f64)))) {
        if (crate::value::is_object(value) && !(keyword)) {
            let mut kind: i8 = { let _a27 = ((crate::value::id(value)) as i64); crate::source_vm::node(&*(job.heap), _a27) }.kind;
            if ((kind != 0i8) && (kind != 1i8)) {
                return false;
            }
            if !({ let _a28 = ((crate::value::id(bbp_rt::idx_nobc(&(args)[..], (4i64) as usize))) as i64); crate::collections::put_entry(job.heap, _a28, value, id) }) {
                return false;
            }
        } else if (bbp_rt::idx_nobc(&(args)[..], (2i64) as usize) != crate::value::boolean(true)) {
            let mut key: crate::value::Value = value;
            if crate::value::is_number(value) {
                if { let _a29 = job.heap.intrinsic_keys.descriptors.object_ctor; crate::source_vm::lexical_entry(job, _a29) }.found {
                    return false;
                }
                let mut ctor: crate::value::Value = { let _a30 = job.heap.global; let _a31: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_object); crate::compiler_fields::field_value(job.heap, _a30, &_a31) };
                if (!({ let _a32 = crate::realm::Builtin::Object; crate::compiler_intrinsics::builtin_slot(&*(job.heap), ctor, _a32) }) || !({ let _a33 = { let _a34 = job.heap.intrinsic_keys.descriptors.same; crate::compiler_intrinsics::data_slot(job.heap, ctor, _a34) }; let _a35 = crate::realm::Builtin::ObjectIs; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a33, _a35) })) {
                    return false;
                }
                if ((crate::value::num(value) == 0.0f64) && ((1.0f64 / crate::value::num(value)) < 0.0f64)) {
                    key = bbp_rt::idx_nobc(&(args)[..], (6i64) as usize);
                }
            }
            if !({ let _a36 = ((crate::value::id(bbp_rt::idx_nobc(&(args)[..], (5i64) as usize))) as i64); crate::collections::put_entry(job.heap, _a36, key, id) }) {
                return false;
            }
        }
    }
    if reuse {
        return true;
    }
    if !({ let _a37 = ((crate::value::id(bbp_rt::idx_nobc(&(args)[..], (1i64) as usize))) as i64); crate::collections::put_entry(job.heap, _a37, row, value) }) {
        return false;
    }
    if (crate::value::is_number(slot_id) && !({ let _a38 = ((crate::value::id(bbp_rt::idx_nobc(&(args)[..], (7i64) as usize))) as i64); crate::collections::put_entry(job.heap, _a38, slot_id, value) })) {
        return false;
    }
    if crate::value::is_object(update) {
        { let _a39 = ((crate::value::id(update)) as i64); crate::source_vm::note_completed_write(job.heap, _a39) };
        { let _a40 = ((crate::value::id(update)) as i64); crate::source_vm::write_array_slot(job.heap, _a40, 1i64, row) };
    }
    return true;
}

pub fn import_map(job: &mut crate::source_vm::Job<'_>, mut values: crate::value::Value, mut payload: crate::value::Value) -> crate::value::Value {
    
    
    if (!(crate::value::is_object(payload)) || ({ let _a0 = ((crate::value::id(payload)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 1i8)) {
        return crate::value::js_hole();
    }
    let mut length: u32 = { let _a1 = ((crate::value::id(payload)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.length;
    if (((length > 16u32) || ((length % 2u32) != 0u32)) || !({ let _a2 = { let _a3 = crate::value::object(crate::realm::array_prototype_row()); let _a4: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.proto_push); crate::compiler_fields::field_value(job.heap, _a3, &_a4) }; let _a5 = crate::realm::Builtin::ArrayPrototypePush; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a2, _a5) })) {
        return crate::value::js_hole();
    }
    let mut pairs: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if !(mapped_items(job, payload, values, false, &mut pairs)) {
        return crate::value::js_hole();
    }
    let mut used: i64 = 0i64;
    for i in 0i64..((((pairs).len() as i64) / 2i64)) {
        let mut key: crate::value::Value = pairs[((i).wrapping_mul(2i64)) as usize];
        let mut value: crate::value::Value = pairs[(((i).wrapping_mul(2i64)).wrapping_add(1i64)) as usize];
        let mut at: i64 = -1i64;
        if (((crate::value::is_string(key) || crate::value::is_number(key)) || crate::value::is_null(key)) || crate::value::is_undefined(key)) {
            for j in 0i64..((used / 2i64)) {
                let mut other: crate::value::Value = pairs[((j).wrapping_mul(2i64)) as usize];
                if (crate::source_vm::equal(job.heap, key, other) || ((crate::value::is_null(key) || crate::value::is_undefined(key)) && (crate::value::is_null(other) || crate::value::is_undefined(other)))) {
                    at = (j).wrapping_mul(2i64);
                    break;
                }
            }
        } else if crate::value::is_object(key) {
            let mut index: crate::value::Value = crate::compiler_intrinsics::named_position(job, &(pairs)[..(used) as usize], key, 0i64);
            if !(crate::value::is_number(index)) {
                return crate::value::js_hole();
            }
            at = ((crate::value::num(index)) as i64);
        } else {
            return crate::value::js_hole();
        }
        if (at < 0i64) {
            at = used;
            pairs[(at) as usize] = key;
            used = (used).wrapping_add(2i64);
        }
        { let _ix6 = ((at).wrapping_add(1i64)) as usize; let _rhs7 = value; pairs[_ix6] = _rhs7; }
    }
    if (!(crate::source_vm::nodes_fit(&*(job.heap), 2i64)) || !(crate::source_vm::values_fit(&*(job.heap), used))) {
        return crate::value::js_hole();
    }
    let mut array: crate::value::Value = crate::regexp_object::new_array(job.heap, &(pairs)[..(used) as usize]);
    return { let _a8 = job.heap.intrinsic_keys.atoms.array_map; let _a9: [crate::value::Value; 2] = [crate::value::number((((used / 2i64)) as f64)), array]; crate::construct_cache::stamped_cell(job.heap, _a8, &_a9[..]) };
}

pub fn mapped_items(job: &mut crate::source_vm::Job<'_>, mut a: crate::value::Value, mut values: crate::value::Value, vector: bool, out: &mut bbp_rt::ArenaVec<crate::value::Value>) -> bool {
    
    
    if ((((!(crate::source_vm::dense_access(job, a)) || ({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.length > if vector {
        32u32
    } else { 512u32 })) || !({ let _a1 = { let _a2 = job.heap.intrinsic_keys.descriptors.map; crate::compiler_intrinsics::data_slot(job.heap, a, _a2) }; let _a3 = crate::realm::Builtin::ArrayPrototypeMap; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a1, _a3) })) || ({ let _a4 = job.heap.intrinsic_keys.registry.ctor; crate::compiler_intrinsics::data_slot(job.heap, a, _a4) } != crate::value::object(crate::realm::array_constructor_row()))) || !(crate::array_callbacks::intrinsic_species(job.heap))) {
        return false;
    }
    if vector {
        let mut proto: crate::value::Value = crate::value::object(crate::realm::array_prototype_row());
        if ((({ let _a5 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a5) }.found || !({ let _a6 = { let _a7 = { let _a8 = job.heap.global; let _a9: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.global_array); crate::compiler_fields::field_value(job.heap, _a8, &_a9) }; let _a10: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.array_is_array); crate::compiler_fields::field_value(job.heap, _a7, &_a10) }; let _a11 = crate::realm::Builtin::ArrayIsArray; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a6, _a11) })) || !({ let _a12 = { let _a13 = job.heap.intrinsic_keys.imports.slice; crate::compiler_intrinsics::data_slot(job.heap, proto, _a13) }; let _a14 = crate::realm::Builtin::ArrayPrototypeSlice; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a12, _a14) })) || ({ let _a15 = job.heap.intrinsic_keys.registry.ctor; crate::compiler_intrinsics::data_slot(job.heap, proto, _a15) } != crate::value::object(crate::realm::array_constructor_row()))) {
            return false;
        }
    }
    for i in 0u32..({ let _a16 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a16) }.length) {
        let mut child: crate::value::Value = crate::compiler_intrinsics::dense_slot(&*(job.heap), a, ((i) as i64));
        if crate::value::is_hole(child) {
            return false;
        }
        let mut row: i64 = { let _a17 = ((crate::value::id(values)) as i64); let _a18 = crate::collections::entry_hash(&*(job.heap), child); crate::collections::find_entry(&*(job.heap), _a17, child, _a18) };
        if (row < 0i64) {
            return false;
        }
        { let _pv19 = { let _a20 = (((({ let _a21 = ((crate::value::id(values)) as i64); crate::source_vm::node(&*(job.heap), _a21) }.start) as i64)).wrapping_add((row).wrapping_mul(crate::collections::entry_stride(0i64)))).wrapping_add(1i64); crate::source_vm::slot(&*(job.heap), _a20) }; (out).push(_pv19) };
    }
    return true;
}

pub fn import_symbol(job: &mut crate::source_vm::Job<'_>, mut ns: crate::value::Value, mut name: crate::value::Value) -> crate::value::Value {
    
    
    if (!(crate::value::is_string(name)) || ((!(crate::value::is_string(ns)) && !(crate::value::is_null(ns))) && !(crate::value::is_undefined(ns)))) {
        return crate::value::js_hole();
    }
    let mut generated: crate::value::Value = job.heap.intrinsic_keys.imports.generated;
    if (!(crate::value::is_string(ns)) && ((!(crate::collections::is_collection(&*(job.heap), generated, 1i64)) || !({ let _a0 = ((crate::value::id(generated)) as i64); crate::source_vm::writable(&*(job), _a0) })) || !({ let _a1 = { let _a2 = job.heap.intrinsic_keys.add; crate::compiler_intrinsics::data_slot(job.heap, generated, _a2) }; let _a3 = crate::realm::Builtin::SetPrototypeAdd; crate::compiler_intrinsics::builtin_slot(&*(job.heap), _a1, _a3) }))) {
        return crate::value::js_hole();
    }
    let mut space: crate::value::Value = if crate::value::is_string(ns) {
        ns
    } else { crate::value::js_null() };
    let mut spelling: crate::value::Value = if crate::value::is_string(ns) {
        { let _a4 = { let _a5 = job.heap.intrinsic_keys.imports.slash; crate::source_vm::concat_mixed(job.heap, ns, _a5) }; crate::source_vm::concat_mixed(job.heap, _a4, name) }
    } else { name };
    let mut sym: crate::value::Value = { let _a6 = job.heap.intrinsic_keys.imports.symbol; let _a7: [crate::value::Value; 5] = [space, name, spelling, crate::value::js_null(), crate::value::js_null()]; crate::construct_cache::stamped_cell(job.heap, _a6, &_a7[..]) };
    if !(crate::value::is_object(sym)) {
        return crate::value::js_hole();
    }
    if (!(crate::value::is_string(ns)) && !({ let _a8 = ((crate::value::id(generated)) as i64); let _a9 = crate::value::js_undefined(); crate::collections::put_entry(job.heap, _a8, name, _a9) })) {
        return crate::value::js_hole();
    }
    return sym;
}

pub fn import_sequence(job: &mut crate::source_vm::Job<'_>, mut values: crate::value::Value, mut payload: crate::value::Value, vector: bool) -> crate::value::Value {
    
    
    let mut items: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if !(mapped_items(job, payload, values, vector, &mut items)) {
        return crate::value::js_hole();
    }
    if vector {
        if (!(crate::source_vm::nodes_fit(&*(job.heap), 3i64)) || !({ let _a0 = (((items).len() as i64)).wrapping_add(4i64); crate::source_vm::values_fit(&*(job.heap), _a0) })) {
            return crate::value::js_hole();
        }
        let mut root: crate::value::Value = crate::regexp_object::new_array(job.heap, &[]);
        let mut tail: crate::value::Value = crate::regexp_object::new_array(job.heap, &(items)[..]);
        return { let _a1 = job.heap.intrinsic_keys.imports.vector; let _a2: [crate::value::Value; 6] = [crate::value::js_null(), crate::value::number(((((items).len() as i64)) as f64)), crate::value::number(5.0f64), root, tail, crate::value::js_null()]; crate::construct_cache::stamped_cell(job.heap, _a1, &_a2[..]) };
    }
    if (((items).len() as i64) == 0i64) {
        return { let _a3 = job.heap.intrinsic_keys.imports.empty; crate::construct_cache::stamped_cell(job.heap, _a3, &[]) };
    }
    return stamped_list(job.heap, &(items)[..]);
}

pub fn stamped_list(h: &mut crate::source_vm::Heap, items: &[crate::value::Value]) -> crate::value::Value {
    
    if (!({ let _a0 = ((items).len() as i64); crate::source_vm::nodes_fit(&*(h), _a0) }) || !({ let _a1 = (((items).len() as i64)).wrapping_mul(2i64); crate::source_vm::values_fit(&*(h), _a1) })) {
        return crate::value::js_hole();
    }
    let mut list: crate::value::Value = h.intrinsic_keys.sequences.empty;
    if !(crate::value::is_object(list)) {
        return crate::value::js_hole();
    }
    for i in 0i64..(((items).len() as i64)) {
        list = { let _a2 = h.intrinsic_keys.imports.list; let _a3: [crate::value::Value; 3] = [items[(((((items).len() as i64)).wrapping_sub(1i64)).wrapping_sub(i)) as usize], list, crate::value::number((((i).wrapping_add(1i64)) as f64))]; crate::construct_cache::stamped_cell(h, _a2, &_a3[..]) };
        if crate::value::is_hole(list) {
            return crate::value::js_hole();
        }
    }
    return list;
}



pub fn import_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> ImportKeys {
    return ImportKeys { pop: crate::source_vm::key_named(h, b"pop" as &[u8]), set_method: crate::source_vm::key_named(h, b"set" as &[u8]), environment: crate::source_vm::key_named(h, b"environment" as &[u8]), character: crate::source_vm::key_named(h, b"character" as &[u8]), set_tag: crate::source_vm::key_named(h, b"set" as &[u8]), regex: crate::source_vm::key_named(h, b"regex" as &[u8]), instant: crate::source_vm::key_named(h, b"instant" as &[u8]), uuid: crate::source_vm::key_named(h, b"uuid" as &[u8]), queue: crate::source_vm::key_named(h, b"queue" as &[u8]), js_array: crate::source_vm::key_named(h, b"js-array" as &[u8]), js_object: crate::source_vm::key_named(h, b"js-object" as &[u8]), slash: crate::source_vm::key_named(h, b"/" as &[u8]), slice: crate::source_vm::key_named(h, b"slice" as &[u8]), generated: crate::compiler_intrinsics::binding(h, t, b"generatedNames" as &[u8]), symbol: crate::compiler_intrinsics::binding(h, t, b"SymbolCell" as &[u8]), vector: crate::compiler_intrinsics::binding(h, t, b"VectorCell" as &[u8]), list: crate::compiler_intrinsics::binding(h, t, b"ListCell" as &[u8]), empty: crate::compiler_intrinsics::binding(h, t, b"EmptyListCell" as &[u8]), };
}
