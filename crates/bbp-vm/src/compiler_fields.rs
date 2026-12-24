// Emitted from crates/big-boy-pants-js/src/compiler_fields.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct CompilerFields {
    pub on: FieldPosition,
    pub builtin: FieldPosition,
    pub program: FieldPosition,
    pub extended: FieldPosition,
    pub names: FieldPosition,
    pub info: FieldPosition,
    pub demand: FieldPosition,
    pub slots: FieldPosition,
    pub mask: FieldPosition,
    pub key: FieldPosition,
    pub bit: FieldPosition,
    pub brand_add: FieldPosition,
    pub brand_has: FieldPosition,
    pub brand_proto: FieldPosition,
    pub global_array: FieldPosition,
    pub global_object: FieldPosition,
    pub global_math: FieldPosition,
    pub array_is_array: FieldPosition,
    pub array_from: FieldPosition,
    pub math_imul: FieldPosition,
    pub hooks_impl: FieldPosition,
    pub hooks_ext: FieldPosition,
    pub hooks_pred: FieldPosition,
    pub pred_slot: FieldPosition,
    pub hooks_satisfies: FieldPosition,
    pub root_proxy: FieldPosition,
    pub reg: FieldPosition,
    pub demand_host: FieldPosition,
    pub proto_slice: FieldPosition,
    pub proto_ctor: FieldPosition,
    pub proto_push: FieldPosition,
    pub call: PrototypeField,
    pub get: PrototypeField,
    pub has: PrototypeField,
}
unsafe impl bbp_rt::Pod for CompilerFields {}
impl Default for CompilerFields {
    fn default() -> Self {
        Self {
            on: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            builtin: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            program: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            extended: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            names: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            info: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            demand: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            slots: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            mask: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            key: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            bit: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            brand_add: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            brand_has: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            brand_proto: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            global_array: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            global_object: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            global_math: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            array_is_array: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            array_from: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            math_imul: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            hooks_impl: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            hooks_ext: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            hooks_pred: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            pred_slot: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            hooks_satisfies: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            root_proxy: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            reg: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            demand_host: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            proto_slice: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            proto_ctor: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            proto_push: FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), },
            call: PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, },
            get: PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, },
            has: PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct FieldPosition {
    pub name: crate::value::Value,
    pub shape: u32,
    pub offset: i64,
}
unsafe impl bbp_rt::Pod for FieldPosition {}
impl Default for FieldPosition {
    fn default() -> Self {
        Self {
            name: crate::value::js_hole(),
            shape: 0u32,
            offset: (((-(1i64))) as i64),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct PrototypeField {
    pub owner: crate::value::Value,
    pub method: crate::value::Value,
    pub shape: u32,
    pub offset: i64,
    pub receiver_shape: u32,
}
unsafe impl bbp_rt::Pod for PrototypeField {}
impl Default for PrototypeField {
    fn default() -> Self {
        Self {
            owner: crate::value::js_hole(),
            method: crate::value::js_hole(),
            shape: 0u32,
            offset: 0i64,
            receiver_shape: 0u32,
        }
    }
}

#[inline(always)]
pub fn field_value(h: &mut crate::source_vm::Heap, mut obj: crate::value::Value, site: &FieldPosition) -> crate::value::Value {
    if (crate::value::is_object(obj) && (site.offset >= 0i64)) {
        let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(obj)) as i64); crate::source_vm::node(&*(h), _a0) });
        if field_kind_ok(n.kind) {
            if (((site.shape != 0u32) && (site.shape == crate::source_vm::shape_id(&n))) && !(crate::source_vm::initialized(&n))) {
                let mut v: crate::value::Value = { let _a1 = site.offset; crate::source_vm::shaped_value(&*(h), &n, _a1) };
                return if crate::value::is_accessor(v) {
                    crate::value::js_hole()
                } else { v };
            }
            if (crate::source_vm::initialized(&n) && (site.offset < ((crate::source_vm::key_count(&n)) as i64))) {
                let mut p: crate::source_vm::Property = { let _a2 = ((crate::value::id(obj)) as i64); let _a3 = site.offset; crate::source_vm::dict_at(&*(h), _a2, _a3) };
                if (p.key == site.name) {
                    return if crate::value::is_accessor(p.value) {
                        crate::value::js_hole()
                    } else { p.value };
                }
            }
        }
    }
    return { let _a4 = site.name; crate::compiler_intrinsics::data_slot(h, obj, _a4) };
}

#[inline(always)]
pub const fn field_kind_ok(kind: i8) -> bool {
    return ((((kind == 0i8) || (kind == 2i8)) || (kind == 4i8)) || (kind == 1i8));
}

#[inline(always)]
pub fn ordinary_map_get(h: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    
    return ({ let _a0: PrototypeField = *(&h.intrinsic_keys.fields.get); plain_collection(&*(h), v, &_a0) } || { let _a1 = { let _a2 = h.intrinsic_keys.get; crate::compiler_intrinsics::data_slot(h, v, _a2) }; let _a3 = crate::realm::Builtin::MapPrototypeGet; crate::compiler_intrinsics::builtin_slot(&*(h), _a1, _a3) });
}

#[inline(always)]
pub fn plain_collection(h: &crate::source_vm::Heap, mut v: crate::value::Value, field: &PrototypeField) -> bool {
    if (!(crate::value::is_object(field.owner)) || !(crate::value::is_object(v))) {
        return false;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a0) });
    return ((((crate::source_vm::key_count(&n) == 0u32) && (n.kind == 35i8)) && (crate::source_vm::proto(&n, &(h.extras)[..]) == field.owner)) && live_method(h, field));
}

#[inline(always)]
pub fn live_method(h: &crate::source_vm::Heap, field: &PrototypeField) -> bool {
    let p: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(field.owner)) as i64); crate::source_vm::node(h, _a0) });
    return ((!(crate::source_vm::initialized(&p)) && (crate::source_vm::shape_id(&p) == field.shape)) && ({ let _a1 = field.offset; crate::source_vm::shaped_value(h, &p, _a1) } == field.method));
}

#[inline(always)]
pub fn ordinary_set_has(h: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    
    return ({ let _a0: PrototypeField = *(&h.intrinsic_keys.fields.has); plain_collection(&*(h), v, &_a0) } || { let _a1 = { let _a2 = h.intrinsic_keys.has; crate::compiler_intrinsics::data_slot(h, v, _a2) }; let _a3 = crate::realm::Builtin::SetPrototypeHas; crate::compiler_intrinsics::builtin_slot(&*(h), _a1, _a3) });
}

#[inline(always)]
pub fn ordinary_call(h: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    
    
    if (crate::value::is_object(v) && crate::value::is_object(h.intrinsic_keys.fields.call.owner)) {
        let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(h), _a0) });
        if (((n.kind == 2i8) && !(crate::source_vm::initialized(&n))) && ((crate::source_vm::shape_id(&n) == 0u32) || ((h.intrinsic_keys.fields.call.receiver_shape != 0u32) && (crate::source_vm::shape_id(&n) == h.intrinsic_keys.fields.call.receiver_shape)))) {
            let mut ordinary_proto: bool = match crate::source_vm::parent_link(&n, &(h.extras)[..]) {
                crate::source_vm::NodeLink::Empty => (((crate::value::is_object(h.global) && (((n.function) as i64) < ((h.code.functions).len() as i64))) && !(h.code.functions[(n.function) as usize].generator)) && !(h.code.functions[(n.function) as usize].asynchronous)),
                crate::source_vm::NodeLink::Object { row: p__row, } => {
                    struct _Payload { row: u32, }
                    let p = _Payload { row: p__row, };
                    (p.row == crate::value::id(h.intrinsic_keys.fields.call.owner))
                },
                _ => false,
            };
            if (ordinary_proto && live_method(&*(h), &*(&(h.intrinsic_keys.fields.call)))) {
                return true;
            }
        }
    }
    return ordinary_call_slow(h, v);
}

pub fn ordinary_call_slow(h: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    
    return { let _a0 = { let _a1 = h.intrinsic_keys.call_key; crate::compiler_intrinsics::data_slot(h, v, _a1) }; let _a2 = crate::realm::Builtin::FunctionPrototypeCall; crate::compiler_intrinsics::builtin_slot(&*(h), _a0, _a2) };
}



pub fn compiler_fields(h: &mut crate::source_vm::Heap) -> CompilerFields {
    
    
    let mut math_obj: crate::value::Value = { let _a0 = h.global; let _a1 = h.intrinsic_keys.hashing.math; crate::compiler_intrinsics::data_slot(h, _a0, _a1) };
    let mut pred_obj: crate::value::Value = { let _a2 = h.intrinsic_keys.sequences.hooks; let _a3 = h.intrinsic_keys.hashing.pred; crate::compiler_intrinsics::data_slot(h, _a2, _a3) };
    let mut arr_ctor: crate::value::Value = crate::value::object(crate::realm::array_constructor_row());
    let mut arr_proto: crate::value::Value = crate::value::object(crate::realm::array_prototype_row());
    return CompilerFields { on: { let _a4 = h.intrinsic_keys.slot_first; let _a5 = h.intrinsic_keys.on; field_position(h, _a4, _a5) }, builtin: { let _a6 = h.intrinsic_keys.sequences.hooks; let _a7 = h.intrinsic_keys.vectors.builtin; field_position(h, _a6, _a7) }, program: { let _a8 = h.intrinsic_keys.sequences.hooks; let _a9 = h.intrinsic_keys.sequences.program_method; field_position(h, _a8, _a9) }, extended: { let _a10 = h.intrinsic_keys.table; let _a11 = h.intrinsic_keys.extended; field_position(h, _a10, _a11) }, names: { let _a12 = h.intrinsic_keys.table; let _a13 = h.intrinsic_keys.method_names; field_position(h, _a12, _a13) }, info: { let _a14 = h.intrinsic_keys.equiv_key; let _a15 = h.intrinsic_keys.info; field_position(h, _a14, _a15) }, demand: { let _a16 = h.intrinsic_keys.equiv_key; let _a17 = h.intrinsic_keys.demand; field_position(h, _a16, _a17) }, slots: { let _a18 = h.intrinsic_keys.equiv_key; let _a19 = h.intrinsic_keys.slots; field_position(h, _a18, _a19) }, mask: { let _a20 = h.intrinsic_keys.equiv_key; let _a21 = h.intrinsic_keys.mask; field_position(h, _a20, _a21) }, key: { let _a22 = h.intrinsic_keys.equiv_key; let _a23 = h.intrinsic_keys.key; field_position(h, _a22, _a23) }, bit: { let _a24 = h.intrinsic_keys.equiv_key; let _a25 = h.intrinsic_keys.bit; field_position(h, _a24, _a25) }, brand_add: { let _a26 = h.intrinsic_keys.brand; let _a27 = h.intrinsic_keys.add; field_position(h, _a26, _a27) }, brand_has: { let _a28 = h.intrinsic_keys.brand; let _a29 = h.intrinsic_keys.has; field_position(h, _a28, _a29) }, brand_proto: { let _a30 = h.intrinsic_keys.brand; let _a31 = h.intrinsic_keys.prototype_name; field_position(h, _a30, _a31) }, global_array: { let _a32 = h.global; let _a33 = h.intrinsic_keys.registry.array; field_position(h, _a32, _a33) }, global_object: { let _a34 = h.global; let _a35 = h.intrinsic_keys.descriptors.object_ctor; field_position(h, _a34, _a35) }, global_math: { let _a36 = h.global; let _a37 = h.intrinsic_keys.hashing.math; field_position(h, _a36, _a37) }, array_is_array: { let _a38 = h.intrinsic_keys.registry.is_array; field_position(h, arr_ctor, _a38) }, array_from: { let _a39 = h.intrinsic_keys.dispatch.from; field_position(h, arr_ctor, _a39) }, math_imul: { let _a40 = h.intrinsic_keys.hashing.imul; field_position(h, math_obj, _a40) }, hooks_impl: { let _a41 = h.intrinsic_keys.sequences.hooks; let _a42 = h.intrinsic_keys.vectors.implements_key; field_position(h, _a41, _a42) }, hooks_ext: { let _a43 = h.intrinsic_keys.sequences.hooks; let _a44 = h.intrinsic_keys.dispatch.external_key; field_position(h, _a43, _a44) }, hooks_pred: { let _a45 = h.intrinsic_keys.sequences.hooks; let _a46 = h.intrinsic_keys.hashing.pred; field_position(h, _a45, _a46) }, pred_slot: { let _a47 = h.intrinsic_keys.hashing.slot; field_position(h, pred_obj, _a47) }, hooks_satisfies: { let _a48 = h.intrinsic_keys.sequences.hooks; let _a49 = h.intrinsic_keys.comparison.satisfies; field_position(h, _a48, _a49) }, root_proxy: { let _a50 = h.intrinsic_keys.table; let _a51 = h.intrinsic_keys.registry.root_proxy; field_position(h, _a50, _a51) }, reg: { let _a52 = h.intrinsic_keys.table; let _a53 = h.intrinsic_keys.registry.reg; field_position(h, _a52, _a53) }, demand_host: { let _a54 = h.intrinsic_keys.table; let _a55 = h.intrinsic_keys.registry.demand; field_position(h, _a54, _a55) }, proto_slice: { let _a56 = h.intrinsic_keys.imports.slice; field_position(h, arr_proto, _a56) }, proto_ctor: { let _a57 = h.intrinsic_keys.registry.ctor; field_position(h, arr_proto, _a57) }, proto_push: { let _a58 = h.intrinsic_keys.descriptors.push; field_position(h, arr_proto, _a58) }, call: { let _a59 = crate::realm::function_prototype_row(); let _a60 = h.intrinsic_keys.call_key; let _a61 = crate::realm::Builtin::FunctionPrototypeCall; let _a62 = h.intrinsic_keys.keyword_equiv; prototype_field(h, _a59, _a60, _a61, _a62) }, get: { let _a63 = crate::realm::map_prototype_row(); let _a64 = h.intrinsic_keys.get; let _a65 = crate::realm::Builtin::MapPrototypeGet; let _a66 = crate::value::js_hole(); prototype_field(h, _a63, _a64, _a65, _a66) }, has: { let _a67 = crate::realm::set_prototype_row(); let _a68 = h.intrinsic_keys.has; let _a69 = crate::realm::Builtin::SetPrototypeHas; let _a70 = crate::value::js_hole(); prototype_field(h, _a67, _a68, _a69, _a70) }, };
}

pub fn field_position(h: &mut crate::source_vm::Heap, mut example: crate::value::Value, mut name: crate::value::Value) -> FieldPosition {
    if ((!(crate::value::is_object(example)) || !(field_kind_ok({ let _a0 = ((crate::value::id(example)) as i64); crate::source_vm::node(&*(h), _a0) }.kind))) || !(crate::value::is_string(name))) {
        return FieldPosition { name: name, shape: 0u32, offset: -1i64, };
    }
    let mut p: crate::source_vm::Own = { let _a1 = ((crate::value::id(example)) as i64); crate::source_vm::find_own(h, _a1, name) };
    if !(p.found) {
        return FieldPosition { name: name, shape: 0u32, offset: -1i64, };
    }
    let n: crate::source_vm::Node = *({ let _a2 = ((crate::value::id(example)) as i64); crate::source_vm::node(&*(h), _a2) });
    return FieldPosition { name: name, shape: if crate::source_vm::initialized(&n) {
        0u32
    } else { crate::source_vm::shape_id(&n) }, offset: p.index, };
}

pub fn prototype_field(h: &mut crate::source_vm::Heap, id: i64, mut name: crate::value::Value, mut method: crate::realm::Builtin, mut example: crate::value::Value) -> PrototypeField {
    let parent: crate::source_vm::Node = *(crate::source_vm::node(&*(h), id));
    if (crate::source_vm::initialized(&parent) || (crate::source_vm::shape_id(&parent) == 0u32)) {
        return PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, };
    }
    let mut p: crate::source_vm::Own = crate::source_vm::find_own(h, id, name);
    if (!(p.found) || !({ let _a0 = p.value; crate::compiler_intrinsics::builtin_slot(&*(h), _a0, method) })) {
        return PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, };
    }
    let mut shape: u32 = 0u32;
    if ((crate::value::is_object(example) && !(crate::source_vm::initialized({ let _a1 = ((crate::value::id(example)) as i64); crate::source_vm::node(&*(h), _a1) }))) && !({ let _a2 = ((crate::value::id(example)) as i64); crate::source_vm::find_own(h, _a2, name) }.found)) {
        shape = crate::source_vm::shape_id({ let _a3 = ((crate::value::id(example)) as i64); crate::source_vm::node(&*(h), _a3) });
    }
    return PrototypeField { owner: crate::value::object(id), method: p.value, shape: crate::source_vm::shape_id(&parent), offset: p.index, receiver_shape: shape, };
}
