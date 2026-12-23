import std;
import .source_vm;
import .compiler_intrinsics;
import .collections;
import .realm;
import .array_callbacks;
import .construct_cache;
import .regexp_object;

namespace source;

// Both compilerFormBridge.decode and macroArguments visit the same tree
// in post-order. Consume a run of stack operations and checked data cells.
// Stop at the exact JS continuation (including pending metadata) before a
// getter, callback, changed constructor or other observable operation.
struct ImportKeys {
    pop:       Value = js_hole(), set_method: Value = js_hole(), environment: Value = js_hole(),
    character: Value = js_hole(), set_tag: Value = js_hole(), regex: Value = js_hole(),
    instant:   Value = js_hole(), uuid: Value = js_hole(), queue: Value = js_hole(),
    js_array:  Value = js_hole(), js_object: Value = js_hole(),
    slash:     Value = js_hole(), slice: Value = js_hole(), generated: Value = js_hole(),
    symbol:    Value = js_hole(), vector: Value = js_hole(), list: Value = js_hole(), empty: Value = js_hole(),
}
fn import_keys(h: Heap&, t: Value) -> ImportKeys {
    return ImportKeys {
        pop:         key_named(h, "pop"), set_method: key_named(h, "set"),
        environment: key_named(h, "environment"), character: key_named(h, "character"),
        set_tag:     key_named(h, "set"), regex: key_named(h, "regex"),
        instant:     key_named(h, "instant"), uuid: key_named(h, "uuid"),
        queue:       key_named(h, "queue"), js_array: key_named(h, "js-array"),
        js_object:   key_named(h, "js-object"),
        slash:       key_named(h, "/"), slice: key_named(h, "slice"), generated: binding(h, t, "generatedNames"),
        symbol:      binding(h, t, "SymbolCell"), vector: binding(h, t, "VectorCell"), list: binding(h, t, "ListCell"), empty: binding(h, t, "EmptyListCell"),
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
    if !a.is_object() { return js_hole(); }
    let row .= node(h, a.id());
    if row.kind != node_kind::Array || row.initialized() { return js_hole(); }
    if i < row.length { return dense_slot(h, a, i); }
    return if row.implicit_parent() { js_undefined() } else { js_hole() };
}

fn expand_descriptor(h: Heap&, stack: i64, top: i64, tag: Value, meta: Value, payload: Value) -> bool {
    let k .= h.intrinsic_keys; let d .= k.descriptors; let b .= k.imports;
    let many = same_text(h, tag, d.list) || same_text(h, tag, d.vector) || same_text(h, tag, d.map) || same_text(h, tag, b.set_tag);
    let one = !many && (same_text(h, tag, b.regex) || same_text(h, tag, b.instant) || same_text(h, tag, b.uuid) ||
        same_text(h, tag, b.queue) || same_text(h, tag, b.js_array) || same_text(h, tag, b.js_object));
    var count: i64 = if one { 1 } else { 0 };
    if many {
        if !payload.is_object() || node(h, payload.id()).kind != node_kind::Array || node(h, payload.id()).initialized() { return false; }
        count = node(h, payload.id()).length;
        if count > 16384 { return false; }
        for i in count { if dense_slot(h, payload, i).is_hole() { return false; } }
    }
    let metadata = !meta.is_null() && !meta.is_undefined();
    let end = top + 2 * count + (if metadata { 2 } else { 0 });
    if end > node(h, stack).count && !element_room(h, stack, end - 1) { return false; }
    note_completed_write(h, stack);
    write_array_slot(h, stack, top - 1, boolean(true));
    var pos = top;
    if metadata {
        write_array_slot(h, stack, pos, meta); write_array_slot(h, stack, pos + 1, boolean(false)); pos += 2;
    }
    for j in count {
        let child = if many { dense_slot(h, payload, count - 1 - j) } else { payload };
        write_array_slot(h, stack, pos, child); write_array_slot(h, stack, pos + 1, boolean(false)); pos += 2;
    }
    node_mut(h, stack).length = end as u32;
    return true;
}

// The current realm's listFromArray and vectorFromArray read a.map,
// ArraySpeciesCreate, and for vectors Array.isArray and a second slice.
// Only ordinary, dense arrays with those original operations are eligible.
fn mapped_items(job: Job&, a: Value, values: Value, vector: bool, out: Value[>..]&) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys;
    if !dense_access(job, a) || node(h, a.id()).length > (if vector { 32 } else { 512 }) ||
        !builtin_slot(h, data_slot(h, a, k.descriptors.map), Builtin.ArrayPrototypeMap) ||
        data_slot(h, a, k.registry.ctor) != object(array_constructor_row()) || !intrinsic_species(h) { return false; }
    if vector {
        let proto = object(array_prototype_row());
        if lexical_entry(job, k.registry.array).found || !builtin_slot(h, field_value(h, field_value(h, h.global, k.fields.global_array), k.fields.array_is_array), Builtin.ArrayIsArray) ||
            !builtin_slot(h, data_slot(h, proto, k.imports.slice), Builtin.ArrayPrototypeSlice) ||
            data_slot(h, proto, k.registry.ctor) != object(array_constructor_row()) { return false; }
    }
    for i in node(h, a.id()).length {
        let child = dense_slot(h, a, i);
        if child.is_hole() { return false; }
        let row = find_entry(h, values.id(), child, entry_hash(h, child));
        if row < 0 { return false; }
        out.push(slot(h, node(h, values.id()).start + row * entry_stride(collection::Map) + 1));
    }
    return true;
}
fn import_sequence(job: Job&, values: Value, payload: Value, vector: bool) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    var items: Value[>..] = [];
    if !mapped_items(job, payload, values, vector, items) { return js_hole(); }
    if vector {
        if !nodes_fit(h, 3) || !values_fit(h, items.len + 4) { return js_hole(); }
        let root = new_array(h, []);
        let tail = new_array(h, items);
        return stamped_cell(h, k.imports.vector, [js_null(), number(items.len), number(5), root, tail, js_null()]);
    }
    if items.len == 0 { return stamped_cell(h, k.imports.empty, []); }
    return stamped_list(h, items);
}
// listFromArray starts at the shared empty list. Only a decoded empty
// form above needs a fresh cell to carry its own provenance and metadata.
fn stamped_list(h: Heap&, items: const Value[:]) -> Value {
    let k .= h.intrinsic_keys;
    if !nodes_fit(h, items.len) || !values_fit(h, items.len * 2) { return js_hole(); }
    var list = k.sequences.empty;
    if !list.is_object() { return js_hole(); }
    for i in items.len {
        list = stamped_cell(h, k.imports.list, [items[items.len - 1 - i], list, number(i + 1)]);
        if list.is_hole() { return js_hole(); }
    }
    return list;
}
// An array map keeps the first equal key and the last value. Use the
// interpreter's guarded name lookup, preserving extension demand and
// custom IEquiv. All other objects need a full equality call.
fn import_map(job: Job&, values: Value, payload: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    if !payload.is_object() || node(h, payload.id()).kind != node_kind::Array { return js_hole(); }
    let length = node(h, payload.id()).length;
    if length > 16 || length % 2 != 0 ||
        !builtin_slot(h, field_value(h, object(array_prototype_row()), k.fields.proto_push), Builtin.ArrayPrototypePush) { return js_hole(); }
    var pairs: Value[>..] = [];
    if !mapped_items(job, payload, values, false, pairs) { return js_hole(); }
    var used: i64 = 0;
    for i in pairs.len / 2 {
        let key = pairs[i * 2]; let value = pairs[i * 2 + 1];
        var at: i64 = -1;
        if key.is_string() || key.is_number() || key.is_null() || key.is_undefined() {
            for j in used / 2 {
                let other = pairs[j * 2];
                if equal(h, key, other) || (key.is_null() || key.is_undefined()) && (other.is_null() || other.is_undefined()) { at = j * 2; break; }
            }
        } else if key.is_object() {
            let index = named_position(job, pairs[..used], key, 0);
            if !index.is_number() { return js_hole(); }
            at = index.num() as i64;
        } else { return js_hole(); }
        if at < 0 { at = used; pairs[at] = key; used += 2; }
        pairs[at + 1] = value;
    }
    if !nodes_fit(h, 2) || !values_fit(h, used) { return js_hole(); }
    let array = new_array(h, pairs[..used]);
    return stamped_cell(h, k.atoms.array_map, [number(used / 2), array]);
}
fn import_symbol(job: Job&, ns: Value, name: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    if !name.is_string() || !ns.is_string() && !ns.is_null() && !ns.is_undefined() { return js_hole(); }
    let generated = k.imports.generated;
    if !ns.is_string() && (!is_collection(h, generated, collection::Set) || !writable(job, generated.id()) ||
        !builtin_slot(h, data_slot(h, generated, k.add), Builtin.SetPrototypeAdd)) { return js_hole(); }
    let space = if ns.is_string() { ns } else { js_null() };
    let spelling = if ns.is_string() { concat_mixed(h, concat_mixed(h, ns, k.imports.slash), name) } else { name };
    let sym = stamped_cell(h, k.imports.symbol, [space, name, spelling, js_null(), js_null()]);
    if !sym.is_object() { return js_hole(); }
    if !ns.is_string() && !put_entry(h, generated.id(), name, js_undefined()) { return js_hole(); }
    return sym;
}

// A miss is side-effect free. Each successful descriptor is complete before
// starting the next one, including the latest borrowed or scalar provenance.
fn import_leaf(job: Job&, args: const Value[:], row: Value, tag: Value, payload: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.descriptors;
    let reuse = args[3] == boolean(true);
    let id = import_field(h, row, 1); let b = import_field(h, row, 4);
    if id.is_hole() || b.is_hole() { return false; }
    var slot_id = js_undefined(); var update = js_undefined();
    if !reuse {
        slot_id = import_field(h, row, 5);
        if !slot_id.is_null() && !slot_id.is_undefined() &&
            (number_index(slot_id) < 0 || !is_collection(h, args[7], collection::Map) || !writable(job, args[7].id()) ||
             !builtin_slot(h, data_slot(h, args[7], k.imports.set_method), Builtin.MapPrototypeSet)) { return false; }
        // Environment children reference an update pair on the root by
        // index. Check the entire write before touching provenance. The
        // JS bridge publishes the pairs after its snapshot succeeds.
        if node(h, row.id()).length > 6 && row != args[8] {
            let index = number_index(dense_slot(h, row, 6));
            update = dense_slot(h, dense_slot(h, args[8], 6), index);
            if update == args[0] || !dense_access(job, update) || !writable(job, update.id()) ||
                !dense_slot(h, update, 1).is_null() { return false; }
        }
    }
    let keyword = same_text(h, tag, k.keyword);
    var value = js_hole();
    if reuse { value = cached_mapping(h, args[1], row); }
    else if same_text(h, tag, d.nil) { value = js_null(); }
    else if same_text(h, tag, d.boolean_tag) || same_text(h, tag, d.number_tag) || same_text(h, tag, d.string_tag) ||
        same_text(h, tag, k.imports.character) { value = payload; }
    else if keyword { value = existing_keyword(h, payload, b); }
    else if same_text(h, tag, d.map) { value = import_map(job, args[1], payload); }
    else if same_text(h, tag, k.symbol) { value = import_symbol(job, payload, b); }
    else if same_text(h, tag, d.list) || same_text(h, tag, d.vector) {
        value = import_sequence(job, args[1], payload, same_text(h, tag, d.vector));
    }
    else if same_text(h, tag, k.imports.environment) {
        if !id.is_null() || update.is_object() || !slot_id.is_undefined() { return false; }
        value = cached_mapping(h, args[7], payload);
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
                let ctor = field_value(h, h.global, k.fields.global_object);
                if !builtin_slot(h, ctor, Builtin.Object) || !builtin_slot(h, data_slot(h, ctor, d.same), Builtin.ObjectIs) { return false; }
                if value.num() == 0 && 1.0 / value.num() < 0 { key = args[6]; }
            }
            if !put_entry(h, args[5].id(), key, id) { return false; }
        }
    }
    if reuse { return true; }
    if !put_entry(h, args[1].id(), row, value) { return false; }
    if slot_id.is_number() && !put_entry(h, args[7].id(), slot_id, value) { return false; }
    if update.is_object() { note_completed_write(h, update.id()); write_array_slot(h, update.id(), 1, row); }
    return true;
}

fn decode_descriptors(job: Job&, args: const Value[:]) -> bool {
    if args.len != 9 || !import_stack(job, args) { return false; }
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
        note_completed_write(h, stack);
        write_array_slot(h, stack, top - 1, hole()); write_array_slot(h, stack, top - 2, hole());
        node_mut(h, stack).length = (top - 2) as u32;
    }
    return false;
}
