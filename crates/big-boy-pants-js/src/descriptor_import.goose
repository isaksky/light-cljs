import std;
import .source_vm;
import .compiler_intrinsics;
import .collections;
import .realm;

namespace source;

// Both compilerFormBridge.decode and macroArguments visit the same tree
// in post-order. Consume a run of ordinary stack operations and primitive
// leaves. Stop at the exact JS continuation (including its pending metadata)
// before doing anything that can invoke a constructor, user method or getter.
struct ImportKeys {
    pop:       Value = Value.Empty, set_method: Value = Value.Empty, environment: Value = Value.Empty,
    character: Value = Value.Empty, set_tag: Value = Value.Empty, regex: Value = Value.Empty,
    instant:   Value = Value.Empty, uuid: Value = Value.Empty, queue: Value = Value.Empty,
    js_array:  Value = Value.Empty, js_object: Value = Value.Empty,
}
fn import_keys(h: Heap&, t: Value) -> ImportKeys {
    return ImportKeys {
        pop:         key_named(h, "pop"), set_method: key_named(h, "set"),
        environment: key_named(h, "environment"), character: key_named(h, "character"),
        set_tag:     key_named(h, "set"), regex: key_named(h, "regex"),
        instant:     key_named(h, "instant"), uuid: key_named(h, "uuid"),
        queue:       key_named(h, "queue"), js_array: key_named(h, "js-array"),
        js_object:   key_named(h, "js-object"),
    };
}

fn import_stack(job: Job&, args: const Value[:]) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys;
    let pending = args[0]; let values = args[1]; let borrowed = args[4]; let primitives = args[5];
    if !dense_access(job, pending) || !writable(job, pending.id()) ||
        !builtin_slot(h, data_slot(h, pending, k.descriptors.push), Builtin.ArrayPrototypePush) ||
        !builtin_slot(h, data_slot(h, pending, k.imports.pop), Builtin.ArrayPrototypePop) ||
        !is_collection(h, values, collection::Map) || !writable(job, values.id()) ||
        !builtin_slot(h, data_slot(h, values, k.get), Builtin.MapPrototypeGet) ||
        !builtin_slot(h, data_slot(h, values, k.imports.set_method), Builtin.MapPrototypeSet) ||
        !is_collection(h, borrowed, collection::WeakMap) || !writable(job, borrowed.id()) ||
        !builtin_slot(h, data_slot(h, borrowed, k.imports.set_method), Builtin.WeakMapPrototypeSet) ||
        !is_collection(h, primitives, collection::Map) || !writable(job, primitives.id()) ||
        !builtin_slot(h, data_slot(h, primitives, k.imports.set_method), Builtin.MapPrototypeSet) { return false; }
    return true;
}

// Descriptor arrays are private but still use the current realm. A short
// array may observe a prototype property past the end. Only omit the read
// if that chain is clear (clean_indices) and the prototype is unchanged.
fn import_field(h: Heap&, a: Value, i: i64) -> Value {
    if !a.is_object() { return Value.Empty; }
    let row .= node(h, a.id());
    if row.kind != node_kind::Array || row.initialized { return Value.Empty; }
    if i < row.length { return dense_slot(h, a, i); }
    return if row.proto.is_hole() { Value.Undefined } else { Value.Empty };
}

fn expand_descriptor(h: Heap&, stack: i64, top: i64, tag: Value, meta: Value, payload: Value) -> bool {
    let k .= h.intrinsic_keys; let d .= k.descriptors; let b .= k.imports;
    let many = same_text(h, tag, d.list) || same_text(h, tag, d.vector) || same_text(h, tag, d.map) || same_text(h, tag, b.set_tag);
    let one = !many && (same_text(h, tag, b.regex) || same_text(h, tag, b.instant) || same_text(h, tag, b.uuid) ||
        same_text(h, tag, b.queue) || same_text(h, tag, b.js_array) || same_text(h, tag, b.js_object));
    var count: i64 = if one { 1 } else { 0 };
    if many {
        if !payload.is_object() || node(h, payload.id()).kind != node_kind::Array || node(h, payload.id()).initialized { return false; }
        count = node(h, payload.id()).length;
        if count > 16384 { return false; }
        for i in count { if dense_slot(h, payload, i).is_hole() { return false; } }
    }
    let metadata = !meta.is_null() && !meta.is_undefined();
    let end = top + 2 * count + (if metadata { 2 } else { 0 });
    if end > node(h, stack).count && !element_room(h, stack, end - 1) { return false; }
    let start: i64 = node(h, stack).start;
    set_slot(h, start + top - 1, boolean(true));
    var pos = start + top;
    if metadata {
        set_slot(h, pos, meta); set_slot(h, pos + 1, boolean(false)); pos += 2;
    }
    for j in count {
        let child = if many { dense_slot(h, payload, count - 1 - j) } else { payload };
        set_slot(h, pos, child); set_slot(h, pos + 1, boolean(false)); pos += 2;
    }
    node_mut(h, stack).length = end as u32;
    return true;
}

// A miss is side-effect free. Each successful descriptor is complete before
// starting the next one, including the latest borrowed or scalar provenance.
fn import_leaf(job: Job&, args: const Value[:], row: Value, tag: Value, payload: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.descriptors;
    let reuse = args[3] == boolean(true);
    let id = import_field(h, row, 1); let b = import_field(h, row, 4);
    if id.is_hole() || b.is_hole() { return false; }
    if !reuse {
        let slot_id = import_field(h, row, 5);
        if !slot_id.is_null() && !slot_id.is_undefined() { return false; }
    }
    let keyword = same_text(h, tag, k.keyword);
    var value = Value.Empty;
    if reuse { value = cached_mapping(h, args[1], row); }
    else if same_text(h, tag, d.nil) { value = Value.Null; }
    else if same_text(h, tag, d.boolean_tag) || same_text(h, tag, d.number_tag) || same_text(h, tag, d.string_tag) ||
        same_text(h, tag, k.imports.character) { value = payload; }
    else if keyword { value = existing_keyword(h, payload, b); }
    else if same_text(h, tag, k.imports.environment) {
        value = cached_mapping(h, args[7], payload);
        return !value.is_hole() && put_entry(h, args[1].id(), row, value);
    }
    if value.is_hole() { return false; }
    if !id.is_null() && !id.is_undefined() && !(id.is_number() && id.num() == 0) {
        if value.is_object() && !keyword {
            let kind = node(h, value.id()).kind;
            if kind != node_kind::Object && kind != node_kind::Array { return false; }
            if !put_entry(h, args[4].id(), value, id) { return false; }
        } else if args[2] != boolean(true) {
            var key = value;
            if value.is_number() {
                if lexical_entry(job, d.object_ctor).found { return false; }
                let ctor = data_slot(h, h.global, d.object_ctor);
                if !builtin_slot(h, ctor, Builtin.Object) || !builtin_slot(h, data_slot(h, ctor, d.same), Builtin.ObjectIs) { return false; }
                if value.num() == 0 && 1.0 / value.num() < 0 { key = args[6]; }
            }
            if !put_entry(h, args[5].id(), key, id) { return false; }
        }
    }
    return reuse || put_entry(h, args[1].id(), row, value);
}

fn decode_descriptors(job: Job&, args: const Value[:]) -> bool {
    if args.len != 8 || !import_stack(job, args) { return false; }
    let h .= job.heap; let stack = args[0].id();
    // Bound a single call even if a replaced JS method retained and edited
    // the stack, e.g. by introducing a cycle.
    for _ in 4096 {
        let top: i64 = node(h, stack).length;
        if top == 0 { return true; }
        if top < 2 || top > node(h, stack).count { return false; }
        let row = dense_slot(h, args[0], top - 2);
        let ready = dense_slot(h, args[0], top - 1);
        if !ready.is_bool() || row == args[0] { return false; }
        let tag = dense_slot(h, row, 0); let meta = import_field(h, row, 2); let payload = import_field(h, row, 3);
        if !tag.is_string() || meta.is_hole() || payload.is_hole() || payload == args[0] { return false; }
        if ready == boolean(false) {
            if !expand_descriptor(h, stack, top, tag, meta, payload) { return false; }
            continue;
        }
        if (!meta.is_null() && !meta.is_undefined()) || !import_leaf(job, args, row, tag, payload) { return false; }
        let start: i64 = node(h, stack).start;
        set_slot(h, start + top - 1, hole()); set_slot(h, start + top - 2, hole());
        node_mut(h, stack).length = (top - 2) as u32;
    }
    return false;
}
