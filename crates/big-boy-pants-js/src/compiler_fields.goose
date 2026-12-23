import std;
import .source_vm;
import .compiler_intrinsics;
import .realm;

namespace source;

// The service installs its private protocol tables before the application
// floor. Several lookups happen on every get, comparison or sequence step.
// Remember how to reach a field, never the result of reading it: demand
// and extension hooks change during compilation.
struct FieldPosition {
    name: Value = js_hole(), shape: u32 = 0, offset: i64 = -1,
}

struct PrototypeField {
    owner:  Value = js_hole(), method: Value = js_hole(), shape: u32 = 0,
    offset: i64   = 0, receiver_shape: u32 = 0,
}
struct CompilerFields {
    on:             FieldPosition  = FieldPosition {}, builtin: FieldPosition = FieldPosition {}, program: FieldPosition = FieldPosition {},
    extended:       FieldPosition  = FieldPosition {}, names: FieldPosition = FieldPosition {},
    info:           FieldPosition  = FieldPosition {}, demand: FieldPosition = FieldPosition {}, slots: FieldPosition = FieldPosition {}, mask: FieldPosition = FieldPosition {},
    key:            FieldPosition  = FieldPosition {}, bit: FieldPosition = FieldPosition {},
    brand_add:      FieldPosition  = FieldPosition {}, brand_has: FieldPosition = FieldPosition {}, brand_proto: FieldPosition = FieldPosition {},
    global_array:   FieldPosition  = FieldPosition {}, global_object: FieldPosition = FieldPosition {}, global_math: FieldPosition = FieldPosition {},
    array_is_array: FieldPosition  = FieldPosition {}, array_from: FieldPosition = FieldPosition {}, math_imul: FieldPosition = FieldPosition {},
    hooks_impl:     FieldPosition  = FieldPosition {}, hooks_ext: FieldPosition = FieldPosition {},
    hooks_pred:     FieldPosition  = FieldPosition {}, pred_slot: FieldPosition = FieldPosition {}, hooks_satisfies: FieldPosition = FieldPosition {},
    root_proxy:     FieldPosition  = FieldPosition {}, reg: FieldPosition = FieldPosition {}, demand_host: FieldPosition = FieldPosition {},
    proto_slice:    FieldPosition  = FieldPosition {}, proto_ctor: FieldPosition = FieldPosition {}, proto_push: FieldPosition = FieldPosition {},
    call:           PrototypeField = PrototypeField {}, get: PrototypeField = PrototypeField {}, has: PrototypeField = PrototypeField {},
}
inline fn field_kind_ok(kind: i8) -> bool {
    return kind == node_kind::Object || kind == node_kind::Closure || kind == node_kind::Builtin || kind == node_kind::Array;
}
// Only non-indexed, non-length own properties of bootstrap objects.
fn field_position(h: Heap&, example: Value, name: Value) -> FieldPosition {
    if !example.is_object() || !field_kind_ok(node(h, example.id()).kind) || !name.is_string() { return FieldPosition { name: name }; }
    let p = find_own(h, example.id(), name);
    if !p.found { return FieldPosition { name: name }; }
    let n .= node(h, example.id());
    return FieldPosition { name: name, shape: if n.initialized() { 0 } else { n.shape_id() }, offset: p.index };
}

fn prototype_field(h: Heap&, id: i64, name: Value, method: Builtin, example: Value = js_hole()) -> PrototypeField {
    let parent .= node(h, id);
    if parent.initialized() || parent.shape_id() == 0 { return PrototypeField {}; }
    let p = find_own(h, id, name);
    if !p.found || !builtin_slot(h, p.value, method) { return PrototypeField {}; }
    var shape: u32 = 0;
    if example.is_object() && !node(h, example.id()).initialized() && !find_own(h, example.id(), name).found {
        shape = node(h, example.id()).shape_id();
    }
    return PrototypeField { owner: object(id), method: p.value, shape: parent.shape_id(), offset: p.index, receiver_shape: shape };
}

fn compiler_fields(h: Heap&) -> CompilerFields {
    let k .= h.intrinsic_keys; let s .= k.sequences;
    let math_obj = data_slot(h, h.global, k.hashing.math);
    let pred_obj = data_slot(h, s.hooks, k.hashing.pred);
    let arr_ctor = object(array_constructor_row());
    let arr_proto = object(array_prototype_row());
    return CompilerFields {
        on:              field_position(h, k.slot_first, k.on),
        builtin:         field_position(h, s.hooks, k.vectors.builtin), program: field_position(h, s.hooks, s.program_method),
        extended:        field_position(h, k.table, k.extended), names: field_position(h, k.table, k.method_names),
        info:            field_position(h, k.equiv_key, k.info), demand: field_position(h, k.equiv_key, k.demand),
        slots:           field_position(h, k.equiv_key, k.slots), mask: field_position(h, k.equiv_key, k.mask),
        key:             field_position(h, k.equiv_key, k.key), bit: field_position(h, k.equiv_key, k.bit),
        brand_add:       field_position(h, k.brand, k.add), brand_has: field_position(h, k.brand, k.has),
        brand_proto:     field_position(h, k.brand, k.prototype_name),
        global_array:    field_position(h, h.global, k.registry.array), global_object: field_position(h, h.global, k.descriptors.object_ctor),
        global_math:     field_position(h, h.global, k.hashing.math),
        array_is_array:  field_position(h, arr_ctor, k.registry.is_array), array_from: field_position(h, arr_ctor, k.dispatch.from),
        math_imul:       field_position(h, math_obj, k.hashing.imul),
        hooks_impl:      field_position(h, s.hooks, k.vectors.implements_key), hooks_ext: field_position(h, s.hooks, k.dispatch.external_key),
        hooks_pred:      field_position(h, s.hooks, k.hashing.pred), pred_slot: field_position(h, pred_obj, k.hashing.slot),
        hooks_satisfies: field_position(h, s.hooks, k.comparison.satisfies),
        root_proxy:      field_position(h, k.table, k.registry.root_proxy), reg: field_position(h, k.table, k.registry.reg),
        demand_host:     field_position(h, k.table, k.registry.demand),
        proto_slice:     field_position(h, arr_proto, k.imports.slice), proto_ctor: field_position(h, arr_proto, k.registry.ctor),
        proto_push:      field_position(h, arr_proto, k.descriptors.push),
        call:            prototype_field(h, function_prototype_row(), k.call_key, Builtin.FunctionPrototypeCall, k.keyword_equiv),
        get:             prototype_field(h, map_prototype_row(), k.get, Builtin.MapPrototypeGet),
        has:             prototype_field(h, set_prototype_row(), k.has, Builtin.SetPrototypeHas),
    };
}

// A shape fixes names and positions (and shape != 0 proves a Closure is
// non-lazy). A dictionary can move properties even without changing its
// length, so check the actual key there.
inline fn field_value(h: Heap&, obj: Value, site: const FieldPosition&) -> Value {
    if obj.is_object() && site.offset >= 0 {
        let n .= node(h, obj.id());
        if field_kind_ok(n.kind) {
            if site.shape != 0 && site.shape == n.shape_id() && !n.initialized() {
                let v = shaped_value(h, n, site.offset);
                return if v.is_accessor() { js_hole() } else { v };
            }
            if n.initialized() && site.offset < n.key_count() {
                let p = dict_at(h, obj.id(), site.offset);
                if p.key == site.name { return if p.value.is_accessor() { js_hole() } else { p.value }; }
            }
        }
    }
    return data_slot(h, obj, site.name);
}

// Only an empty collection property table or the observed closure shape
// proves there is no shadow. Verify the live prototype and its method too.
inline fn live_method(h: const Heap&, field: const PrototypeField&) -> bool {
    let p .= node(h, field.owner.id());
    return !p.initialized() && p.shape_id() == field.shape && shaped_value(h, p, field.offset) == field.method;
}
inline fn plain_collection(h: const Heap&, v: Value, field: const PrototypeField&) -> bool {
    if !field.owner.is_object() || !v.is_object() { return false; }
    let n .= node(h, v.id());
    return n.key_count() == 0 && n.kind == node_kind::Collection && n.proto(h.extras) == field.owner && live_method(h, field);
}
inline fn ordinary_set_has(h: Heap&, v: Value) -> bool {
    let k .= h.intrinsic_keys;
    return plain_collection(h, v, k.fields.has) || builtin_slot(h, data_slot(h, v, k.has), Builtin.SetPrototypeHas);
}
inline fn ordinary_map_get(h: Heap&, v: Value) -> bool {
    let k .= h.intrinsic_keys;
    return plain_collection(h, v, k.fields.get) || builtin_slot(h, data_slot(h, v, k.get), Builtin.MapPrototypeGet);
}
fn ordinary_call_slow(h: Heap&, v: Value) -> bool {
    let k .= h.intrinsic_keys;
    return builtin_slot(h, data_slot(h, v, k.call_key), Builtin.FunctionPrototypeCall);
}
inline fn ordinary_call(h: Heap&, v: Value) -> bool {
    let k .= h.intrinsic_keys; let site .= k.fields.call;
    if v.is_object() && site.owner.is_object() {
        let n .= node(h, v.id());
        if n.kind == node_kind::Closure && !n.initialized() &&
            (n.shape_id() == 0 || (site.receiver_shape != 0 && n.shape_id() == site.receiver_shape)) {
            let ordinary_proto = match n.parent_link(h.extras) {
                Empty => h.global.is_object() && n.function < h.code.functions.len &&
                    !h.code.functions[n.function].generator && !h.code.functions[n.function].asynchronous,
                Object p => p.row == site.owner.id(),
                _ => false,
            };
            if ordinary_proto && live_method(h, site) { return true; }
        }
    }
    return ordinary_call_slow(h, v);
}
