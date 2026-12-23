import std;
import .source_vm;
import .export_schema;
import .realm;
import .compiler_intrinsics;
import .compiler_trie;
import .numeric_calls;

namespace source;

// An ordinary constructor whose complete body just writes arguments or
// constants to distinct own fields can allocate its final shape immediately.
// These are hints local to a running application. No part of an image, a
// suspended job, or the general quota-accounted interpreter depends on them.
enum FieldInput { Argument { i: u32 }, Constant { i: u32 } }
struct ParentLayout { row: u32, shape: u32, dictionary: bool, count: u32 }
struct Initializer {
    initializer: i64               = -1,
    function:    i64               = -1, shape: u32 = 0, stamp: i64 = -1, revision: i64 = 0,
    ancestors:   ParentLayout[..4] = [], fields: FieldInput[..8] = [],
}
let initializer_sites = 64;

// The check is for ABSENCE, so changes to an existing property's value or
// attributes do not matter. A new key changes the shape or key count. A
// delete followed by an insertion can restore the count but not the revision.
fn same_layout(h: const Heap&, site: const Initializer&, proto: Value) -> bool {
    if site.revision != h.dictionary_revision { return false; }
    var current = proto;
    for parent in site.ancestors {
        if !current.is_object() || current.id() != parent.row { return false; }
        let n .= node(h, parent.row);
        if n.kind != node_kind::Object || n.shape != parent.shape || n.key_count != parent.count || n.initialized != parent.dictionary { return false; }
        current = prototype(h, parent.row);
    }
    return current.is_null();
}

fn plan_initializer(h: Heap&, site: Initializer&, id: i64, proto: Value) -> bool {
    let c .= h.code; let f .= c.functions[id];
    site = Initializer { function: id, revision: h.dictionary_revision };
    var current = proto;
    while current.is_object() {
        if site.ancestors.len >= 4 { return false; }
        let row = current.id(); let n .= node(h, row);
        if n.kind != node_kind::Object { return false; }
        site.ancestors.push(ParentLayout { row: row, shape: n.shape, count: n.key_count, dictionary: n.initialized });
        current = prototype(h, row);
    }
    if !current.is_null() { return false; }
    let end = f.start + f.count;
    var pc:    i64 = f.start;
    var shape: i64 = 0;
    // A base class calls its instance-field initializer even when the
    // class defines only methods. Check the captured function on every
    // hit, since different evaluations can share a constructor body.
    let ins = c.ins[..];
    if f.kind == constructor::BaseClass && pc + 5 <= end &&
        (match ins[pc] { This t => !t.sloppy, _ => false }) &&
        (match ins[pc + 2] { ReadCell => true, _ => false }) &&
        (match ins[pc + 3] { CallMethod m => m.argc == 0, _ => false }) &&
        (match ins[pc + 4] { Pop => true, _ => false }) {
        match ins[pc + 1] { Capture cap => { site.initializer = cap.slot; pc += 5; }, _ => {} }
    }
    while pc + 4 <= end && (match ins[pc] { This t => !t.sloppy, _ => false }) {
        if site.fields.len >= 8 || !(match ins[pc + 3] { Pop => true, _ => false }) { return false; }
        let put_k: i64 = match ins[pc + 2] { SetNamed s => if s.strict { s.k } else { -1 }, _ => -1 };
        if put_k < 0 { return false; }
        let ok_src = match ins[pc + 1] {
            Load l => if l.slot < f.params { site.fields.push(FieldInput.Argument { i: l.slot }); true } else { false },
            Const k => { site.fields.push(FieldInput.Constant { i: k.k }); true },
            ConstTest k => { site.fields.push(FieldInput.Constant { i: k.k }); true },
            _ => false,
        };
        if !ok_src { return false; }
        let name = h.constants[f.constants + put_k];
        if !name.is_string() || index(h, name) >= 0 { return false; }
        let key = trace_key(h, name);
        if !key.is_string() || h.fault != Fault.None { return false; }
        let previous, _ = shape_find(h, shape, key);
        if previous >= 0 { return false; }
        for parent in site.ancestors { if find_own(h, parent.row, key).found { return false; } }
        // Only reuse a path that the ordinary setter has already materialized.
        var child: i64 = if shape < h.shapes.len { shape_row(h, shape).child } else { no_row() };
        while child != no_row() {
            let row .= shape_row(h, child);
            if row.key == key && row.attrs == attrs_data() { break; }
            child = row.sibling;
        }
        if child == no_row() { site.function = -1; return false; }
        shape = child;
        pc += 4;
    }
    // The compiler's stamped classes add one private field at the end.
    // Revalidate the captured closure and the actual private class on a hit.
    if pc + 7 == end &&
        (match ins[pc + 1] { ReadCell => true, _ => false }) &&
        (match ins[pc + 2] { This t => !t.sloppy, _ => false }) &&
        (match ins[pc + 3] { Call call => call.argc == 1, _ => false }) &&
        (match ins[pc + 4] { Pop => true, _ => false }) {
        match ins[pc] { Capture cap => { site.stamp = cap.slot; pc += 5; }, _ => {} }
    }
    if shape == 0 || pc + 2 != end || !(match ins[pc] { Undefined => true, _ => false }) || !(match ins[pc + 1] { Return => true, _ => false }) { return false; }
    site.shape = shape as u32;
    return true;
}

fn ready_initializer(h: Heap&, site: Initializer&, id: i64, proto: Value) -> bool {
    // A change to an unrelated dictionary can invalidate the absence
    // check. Re-read the chain once instead of disabling a hot site.
    if site.function != id || site.shape != 0 && !same_layout(h, site, proto) {
        if !plan_initializer(h, site, id, proto) { return false; }
    } else if site.shape == 0 { return false; }
    return true;
}

fn initialize_fields(owner: Job&, callee: Value, proto: Value, base: i64, id: i64) -> bool {
    let job .= owner_ref(owner); let h .= job.heap;
    if h.initializers.len == 0 { return false; }
    if callee == h.intrinsic_keys.map_cell.ctor && can_make_hash_cell(job, proto) {
        let result = new_hash_cell(h, job.operands[(base + 1)..]);
        job.operands.resize(base + 1);
        job.operands[base] = result;
        return true;
    }
    let site .= h.initializers[id & (initializer_sites - 1)];
    if !ready_initializer(h, site, id, proto) { return false; }
    let result = construct_fields(job, site, callee, proto, job.operands[(base + 1)..]);
    if result.is_hole() || h.fault != Fault.None { return false; }
    job.operands.resize(base + 1);
    job.operands[base] = result;
    return true;
}

fn construct_fields(job: Job&, site: const Initializer&, callee: Value, proto: Value, args: const Value[:]) -> Value {
    let h .= job.heap;
    if site.initializer >= 0 {
        let fn_value = trace_cell(h, slot(h, node(h, callee.id()).start + site.initializer));
        if !fn_value.is_object() || node(h, fn_value.id()).kind != node_kind::Closure { return js_hole(); }
        let id = node(h, fn_value.id()).function;
        let code .= h.code; let f .= code.functions[id];
        if id < code.cold.len && code.cold[id] != 0 || f.generator || f.asynchronous || f.kind >= constructor::BaseClass ||
            f.count != 2 || !(match code.ins[f.start] { Undefined => true, _ => false }) || !(match code.ins[f.start + 1] { Return => true, _ => false }) ||
            job.frames.len + 2 >= h.limits.frames || job.locals.len + job.operands.len + f.locals + code.functions[site.function].locals + 8 >= h.limits.stack { return js_hole(); }
    }
    var brand = js_undefined();
    if site.stamp >= 0 {
        let fn_value = trace_cell(h, slot(h, node(h, callee.id()).start + site.stamp));
        if !fn_value.is_object() || fn_value.id() >= h.intrinsics.len || h.intrinsics[fn_value.id()] != Intrinsic.Stamp ||
            !can_stamp(h) || job.frames.len + 8 >= h.limits.frames || job.locals.len + job.operands.len + 256 >= h.limits.stack { return js_hole(); }
        brand = h.intrinsic_keys.brand_id;
    }
    if h.fault != Fault.None { return js_hole(); }
    return initialized_object(h, site, proto, args, brand);
}

// The descriptor decoder constructs the very same stamped cells as the
// interpreter. Use a checked, materialized constructor plan for both. A
// cold, edited or effectful prototype falls back to real JS construction.
fn stamped_cell(h: Heap&, callee: Value, args: const Value[:]) -> Value {
    if h.initializers.len == 0 || !callee.is_object() || node(h, callee.id()).kind != node_kind::Closure { return js_hole(); }
    let id = node(h, callee.id()).function;
    let code .= h.code; let f .= code.functions[id];
    if !f.strict || f.kind != constructor::Ordinary || f.generator || f.asynchronous ||
        f.count < 6 || f.count > 44 || id < code.cold.len && code.cold[id] != 0 { return js_hole(); }
    let p = find_own(h, callee.id(), h.intrinsic_keys.prototype_name);
    if !p.found || !p.value.is_object() { return js_hole(); }
    let site .= h.initializers[id & (initializer_sites - 1)];
    if !ready_initializer(h, site, id, p.value) || site.stamp < 0 || site.initializer >= 0 { return js_hole(); }
    let stamp = trace_cell(h, slot(h, node(h, callee.id()).start + site.stamp));
    if !stamp.is_object() || stamp.id() >= h.intrinsics.len || h.intrinsics[stamp.id()] != Intrinsic.Stamp ||
        !can_stamp(h) || h.fault != Fault.None { return js_hole(); }
    return initialized_object(h, site, p.value, args, h.intrinsic_keys.brand_id);
}

fn initialized_object(h: Heap&, site: const Initializer&, proto: Value, args: const Value[:], brand: Value) -> Value {
    let id = site.function;
    let count = site.fields.len;
    var items: Value[8] = [js_undefined(); 8];
    for input, i in site.fields {
        items[i] = match input {
            Argument a => arg(args, a.i),
            Constant k => h.constants[h.code.functions[id].constants + k.i],
        };
    }
    let tail = max(0, count - inline_slots());
    if !nodes_fit(h, 1) || !values_fit(h, tail) { return js_hole(); }
    var start: i64 = 0;
    if tail > 0 { start = add_values(h, items[inline_slots()..count]); if start < 0 { return js_hole(); } }
    return allocate(h, Node { kind: node_kind::Object, keys: start as u32, key_count: count as u32, key_capacity: tail as u32,
         value: items[0], namespace_value: items[1], meta_link: compact_link(brand), shape: site.shape, parent_link: compact_link(proto) });
}
