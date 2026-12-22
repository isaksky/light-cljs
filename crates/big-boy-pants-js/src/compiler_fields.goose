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
    on:       FieldPosition  = FieldPosition {}, builtin: FieldPosition = FieldPosition {}, program: FieldPosition = FieldPosition {},
    extended: FieldPosition  = FieldPosition {}, names: FieldPosition = FieldPosition {},
    info:     FieldPosition  = FieldPosition {}, demand: FieldPosition = FieldPosition {}, slots: FieldPosition = FieldPosition {}, mask: FieldPosition = FieldPosition {},
    call:     PrototypeField = PrototypeField {}, get: PrototypeField = PrototypeField {}, has: PrototypeField = PrototypeField {},
}
fn field_position(h: Heap&, example: Value, name: Value) -> FieldPosition {
    if !example.is_object() || node(h, example.id()).kind != node_kind::Object || !name.is_string() { return FieldPosition { name: name }; }
    let p = find_own(h, example.id(), name);
    if !p.found { return FieldPosition { name: name }; }
    let n .= node(h, example.id());
    return FieldPosition { name: name, shape: if n.initialized { 0 } else { n.shape }, offset: p.index };
}

fn prototype_field(h: Heap&, id: i64, name: Value, method: Builtin, example: Value = js_hole()) -> PrototypeField {
    let parent .= node(h, id);
    if parent.initialized || parent.shape == 0 { return PrototypeField {}; }
    let p = find_own(h, id, name);
    if !p.found || !builtin_slot(h, p.value, method) { return PrototypeField {}; }
    var shape: u32 = 0;
    if example.is_object() && !node(h, example.id()).initialized && !find_own(h, example.id(), name).found {
        shape = node(h, example.id()).shape;
    }
    return PrototypeField { owner: object(id), method: p.value, shape: parent.shape, offset: p.index, receiver_shape: shape };
}

fn compiler_fields(h: Heap&) -> CompilerFields {
    let k .= h.intrinsic_keys; let s .= k.sequences;
    return CompilerFields {
        on:       field_position(h, k.slot_first, k.on),
        builtin:  field_position(h, s.hooks, k.vectors.builtin), program: field_position(h, s.hooks, s.program_method),
        extended: field_position(h, k.table, k.extended), names: field_position(h, k.table, k.method_names),
        info:     field_position(h, k.equiv_key, k.info), demand: field_position(h, k.equiv_key, k.demand),
        slots:    field_position(h, k.equiv_key, k.slots), mask: field_position(h, k.equiv_key, k.mask),
        call:     prototype_field(h, function_prototype_row(), k.call_key, Builtin.FunctionPrototypeCall, k.keyword_equiv),
        get:      prototype_field(h, map_prototype_row(), k.get, Builtin.MapPrototypeGet),
        has:      prototype_field(h, set_prototype_row(), k.has, Builtin.SetPrototypeHas),
    };
}

// A shape fixes names and positions. A dictionary can move properties
// even without changing its length, so check the actual key there.
inline fn field_value(h: Heap&, obj: Value, site: const FieldPosition&) -> Value {
    if obj.is_object() && site.offset >= 0 {
        let n .= node(h, obj.id());
        if n.kind == node_kind::Object {
            if site.shape != 0 && site.shape == n.shape && !n.initialized {
                let v = shaped_value(h, n, site.offset);
                return if v.is_accessor() { js_hole() } else { v };
            }
            if n.initialized && site.offset < n.key_count {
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
    return !p.initialized && p.shape == field.shape && shaped_value(h, p, field.offset) == field.method;
}
inline fn plain_collection(h: const Heap&, v: Value, field: const PrototypeField&) -> bool {
    if !field.owner.is_object() || !v.is_object() { return false; }
    let n .= node(h, v.id());
    return n.key_count == 0 && n.kind == node_kind::Collection && n.proto() == field.owner && live_method(h, field);
}
inline fn ordinary_set_has(h: Heap&, v: Value) -> bool {
    let k .= h.intrinsic_keys;
    return plain_collection(h, v, k.fields.has) || builtin_slot(h, data_slot(h, v, k.has), Builtin.SetPrototypeHas);
}
inline fn ordinary_map_get(h: Heap&, v: Value) -> bool {
    let k .= h.intrinsic_keys;
    return plain_collection(h, v, k.fields.get) || builtin_slot(h, data_slot(h, v, k.get), Builtin.MapPrototypeGet);
}
fn ordinary_call(h: Heap&, v: Value) -> bool {
    let k .= h.intrinsic_keys; let site .= k.fields.call;
    if v.is_object() && site.receiver_shape != 0 {
        let n .= node(h, v.id());
        if n.shape == site.receiver_shape && n.kind == node_kind::Closure && !n.initialized &&
            prototype(h, v.id()) == site.owner && live_method(h, site) { return true; }
    }
    return builtin_slot(h, data_slot(h, v, k.call_key), Builtin.FunctionPrototypeCall);
}
