import std;
import .source_vm;
import .compiler_intrinsics;
import .compiler_chunks;
import .compiler_dispatch;
import .realm;
import .array_callbacks;
import .export_schema;
import .collections;
import .private;
import .regexp_object;

namespace source;

// Fast path for the compiler's private, versioned form descriptors. An
// expansion that can run user code goes to compilerFormBridge.encode, which
// owns all diagnostics, lazy realization, conversion budgets and snapshots.
// During the read-only walk no JS allocations or observable writes occur.
// Each edge gets its own output, including repeated occurrences of a value.
struct DescriptorKeys {
    nil:        Value = js_hole(), boolean_tag: Value = js_hole(), number_tag: Value = js_hole(),
    string_tag: Value = js_hole(), vector: Value = js_hole(), list: Value = js_hole(),
    cons:       Value = js_hole(), map: Value = js_hole(),
    tail:       Value = js_hole(), first: Value = js_hole(), rest: Value = js_hole(),
    length:     Value = js_hole(), push: Value = js_hole(), remove: Value = js_hole(),
    next:       Value = js_hole(), object_ctor: Value = js_hole(), same: Value = js_hole(),
    active:     Value = js_hole(), peak: Value = js_hole(), maximum: Value = js_hole(),
    filter:     Value = js_hole(), weak_set: Value = js_hole(), entry: Value = js_hole(), item: Value = js_hole(), hash: Value = js_hole(),
}
fn descriptor_keys(h: Heap&, t: Value) -> DescriptorKeys {
    return DescriptorKeys {
        nil:        key_named(h, "nil"), boolean_tag: key_named(h, "bool"), number_tag: key_named(h, "number"),
        string_tag: key_named(h, "string"), vector: key_named(h, "vector"), list: key_named(h, "list"),
        cons:       key_named(h, "cons"), map: key_named(h, "map"),
        tail:       key_named(h, "tail$LKEY"), first: key_named(h, "first$LKEY"), rest: key_named(h, "rest$LKEY"),
        length:     key_named(h, "count$LKEY"), push: key_named(h, "push"), remove: key_named(h, "delete"),
        next:       key_named(h, "next"), object_ctor: key_named(h, "Object"), same: key_named(h, "is"),
        active:     key_named(h, "active"), peak: key_named(h, "peak"), maximum: key_named(h, "max"),
        filter:     key_named(h, "filter"), weak_set: key_named(h, "WeakSet"), entry: binding(h, t, "entryPrototype"), item: key_named(h, "value"), hash: key_named(h, "h"),
    };
}

struct ExportItem {
    value: Value, depth: i64,
    tag:   Value = js_hole(), token: Value = js_null(), a: Value = js_undefined(), b: Value = js_undefined(),
    start: i64   = 0, count: i64 = -1, metadata: i64 = -1, output: Value = js_hole(),
}
struct ExportPlan {
    cost:    i64             = 0, arrays: i64 = 0, bound: i64 = 2048,
    numbers: bool            = false, pairs: bool = false, lists: bool = false,
    items:   ExportItem[>..] = [],
}
fn add_item(plan: ExportPlan&, v: Value, depth: i64) -> bool {
    if plan.cost >= plan.bound || depth > 48 || v.is_hole() { return false; }
    plan.items.push(ExportItem { value: v, depth: depth });
    plan.cost += 1;
    return true;
}

fn mapped_token(h: const Heap&, table: Value, key: Value) -> Value {
    let p = find_entry(h, table.id(), key, entry_hash(h, key));
    if p < 0 { return js_null(); }
    let map .= node(h, table.id());
    let token = slot(h, map.start + p * entry_stride(map.length) + 1);
    return if token.is_undefined() { js_null() } else { token };
}

fn clean_entries(h: Heap&) -> bool {
    let k .= h.intrinsic_keys; let d .= k.descriptors;
    let entries = d.entry;
    let array = object(array_prototype_row());
    let iterator = find_own(h, array.id(), symbol_value(well_known::Iterator));
    if !iterator.found || !builtin_slot(h, iterator.value, Builtin.ArrayPrototypeValues) ||
       !builtin_slot(h, data_slot(h, object(array_iterator_prototype_row()), d.next), Builtin.ArrayIteratorPrototypeNext) { return false; }
    // A fresh ArrayMapEntry must not consult an inherited setter.
    if !entries.is_object() || node(h, entries.id()).kind != node_kind::Object ||
        prototype(h, entries.id()) != object(object_prototype_row()) { return false; }
    for key in [k.key, d.item, d.hash] {
        if find_own(h, entries.id(), key).found || find_own(h, object_prototype_row(), key).found { return false; }
    }
    return true;
}
fn export_ready(job: Job&, args: const Value[:], fresh: bool = false) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.descriptors;
    let unseen = args[3]; let borrowed = args[4]; let primitives = args[5]; let active = args[7];
    if !k.brand_id.is_symbol() || field_value(h, k.brand, k.fields.brand_has) != k.brand_has ||
        (!fresh && !is_collection(h, active, collection::WeakSet)) ||
        !builtin_slot(h, data_slot(h, active, k.add), Builtin.WeakSetPrototypeAdd) ||
        !builtin_slot(h, data_slot(h, active, k.has), Builtin.WeakSetPrototypeHas) ||
        !builtin_slot(h, data_slot(h, active, d.remove), Builtin.WeakSetPrototypeDelete) ||
        !is_collection(h, borrowed, collection::WeakMap) || !builtin_slot(h, data_slot(h, borrowed, k.get), Builtin.WeakMapPrototypeGet) ||
        !is_collection(h, primitives, collection::Map) || !builtin_slot(h, data_slot(h, primitives, k.get), Builtin.MapPrototypeGet) ||
        !is_collection(h, k.callable_values, collection::WeakMap) ||
        !builtin_slot(h, data_slot(h, k.callable_values, k.has), Builtin.WeakMapPrototypeHas) { return false; }
    if !unseen.is_null() && (!is_collection(h, unseen, collection::Set) || !writable(job, unseen.id()) ||
        !builtin_slot(h, data_slot(h, unseen, d.remove), Builtin.SetPrototypeDelete)) { return false; }
    return clean_indices(h) && builtin_slot(h, field_value(h, object(array_prototype_row()), k.fields.proto_push), Builtin.ArrayPrototypePush);
}

// Many forms are vectors with just a tail, array maps, or small lists.
// Inspect only live dense elements. Holes and array-like values may run JS.
fn plan_array(h: Heap&, p: ExportItem&, plan: ExportPlan&, kind: i64) -> bool {
    let k .= h.intrinsic_keys; let d .= k.descriptors;
    let vector = kind == runtime_class::Vector;
    let a = data_slot(h, p.value, if vector { d.tail } else { k.array });
    if !a.is_object() || node(h, a.id()).kind != node_kind::Array || node(h, a.id()).initialized() { return false; }
    let length: i64 = node(h, a.id()).length;
    if vector {
        let count = data_slot(h, p.value, k.count);
        if !count.is_number() || count.num() != length || length > 32 { return false; }
        p.tag = d.vector;
    } else {
        if length > 64 || (length & 1) != 0 { return false; }
        if !plan.pairs && !clean_entries(h) { return false; }
        plan.pairs = true; p.tag = d.map;
    }
    p.start = plan.items.len; p.count = length;
    for i in length { if !add_item(plan, dense_slot(h, a, i), p.depth + 1) { return false; } }
    plan.arrays += 1;
    return true;
}

// A view's rest ordinarily constructs one IndexedSeqCell per subsequent
// element. Prove that all those fresh cells see the same class and that
// none of the skipped field writes or reads can invoke JavaScript.
fn ordinary_views(h: Heap&) -> bool {
    let k .= h.intrinsic_keys; let c .= k.cells;
    let proto = c.indexed_class;
    return can_stamp(h) && data_slot(h, proto, k.kind) == number(runtime_class::IndexedSeq) &&
        data_slot(h, proto, c.cell) == c.indexed_seq && data_slot(h, proto, c.vec).is_undefined() &&
        data_slot(h, proto, k.cell).is_undefined() &&
        chunk_prototype(h, c.indexed_seq, proto, [k.array, c.i, c.indexed, c.view]);
}

fn plan_indexed(h: Heap&, view: Value, depth: i64, plan: ExportPlan&) -> bool {
    let k .= h.intrinsic_keys; let c .= k.cells;
    let arr = data_slot(h, view, k.array);
    let i = number_index(data_slot(h, view, c.i));
    if i < 0 || !arr.is_object() || node(h, arr.id()).kind != node_kind::Array || node(h, arr.id()).initialized() ||
        !data_slot(h, view, c.vec).is_undefined() || !data_slot(h, view, k.cell).is_undefined() { return false; }
    let n: i64 = node(h, arr.id()).length;
    if i >= n { return true; }
    let name = data_slot(h, view, c.view);
    if i + 1 < n && (!name.is_string() || same_text(h, name, c.chunked) || data_slot(h, view, c.indexed).is_hole() ||
            data_slot(h, view, c.cell) != c.indexed_seq || !ordinary_views(h)) { return false; }
    // The caller paid for the current step. A nonempty indexed sequence
    // takes one additional step per item, including its terminal null.
    if n - i > (plan.bound - plan.cost) / 2 { return false; }
    plan.cost += n - i;
    for j in i..n { if !add_item(plan, dense_slot(h, arr, j), depth) { return false; } }
    return true;
}

// Account for every sequence step, including the final null or empty
// list. The cap also bounds work on cyclic tails, which the JS path names.
fn export_object(h: Heap&, v: Value) -> bool {
    if !v.is_object() || node(h, v.id()).kind != node_kind::Object { return false; }
    let brand = h.intrinsic_keys.brand_id;
    if node(h, v.id()).metadata(h.extras) == brand { return true; }
    // Singleton values such as the empty list are already stamped in the
    // boot image. Their private names live in a private-field dictionary.
    let at, _ = private_find(h, v, brand);
    return at >= 0;
}
fn plan_list(job: Job&, p: ExportItem&, plan: ExportPlan&, literals: Value) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.descriptors;
    if !plan.lists {
        if lexical_entry(job, d.weak_set).found || !builtin_slot(h, data_slot(h, h.global, d.weak_set), Builtin.WeakSet) ||
            !builtin_slot(h, data_slot(h, object(weak_set_prototype_row()), k.has), Builtin.WeakSetPrototypeHas) ||
            !builtin_slot(h, data_slot(h, object(weak_set_prototype_row()), k.add), Builtin.WeakSetPrototypeAdd) ||
            !is_collection(h, literals, collection::WeakMap) || !builtin_slot(h, data_slot(h, literals, k.has), Builtin.WeakMapPrototypeHas) { return false; }
        plan.lists = true;
    }
    if find_entry(h, literals.id(), p.value, entry_hash(h, p.value)) >= 0 { return false; }
    var current = p.value;
    p.tag = d.list; p.start = plan.items.len;
    loop {
        plan.cost += 1;
        if plan.cost > plan.bound { return false; }
        if current.is_null() || current.is_undefined() { break; }
        if !export_object(h, current) { return false; }
        let kind = class_index(data_slot(h, current, k.kind));
        if kind == runtime_class::IndexedSeq {
            if !plan_indexed(h, current, p.depth + 1, plan) { return false; }
            break;
        }
        if kind < runtime_class::List || kind > runtime_class::Cons { return false; }
        let cell = data_slot(h, current, k.cell);
        if cell.is_string() && same_text(h, cell, d.list) {
            let n = data_slot(h, current, d.length);
            if n.is_hole() { return false; }
            if n.is_number() && n.num() == 0 { break; }
        } else if !cell.is_string() || !same_text(h, cell, d.cons) { return false; }
        if !add_item(plan, data_slot(h, current, d.first), p.depth + 1) { return false; }
        current = data_slot(h, current, d.rest);
    }
    p.count = plan.items.len - p.start;
    plan.arrays += 1;
    return true;
}

fn plan_item(job: Job&, plan: ExportPlan&, p: ExportItem&, args: const Value[:], fresh: bool = false) -> bool {
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.descriptors;
    let v = p.value;
    var key = v; var table = args[5];
    if v.is_string() { p.tag = d.string_tag; p.a = v; }
    else if v.is_null() { p.tag = d.nil; }
    else if v.is_bool() { p.tag = d.boolean_tag; p.a = v; }
    else if v.is_number() {
        if !plan.numbers {
            if lexical_entry(job, d.object_ctor).found { return false; }
            let ctor = field_value(h, h.global, k.fields.global_object);
            if !builtin_slot(h, ctor, Builtin.Object) || !builtin_slot(h, data_slot(h, ctor, d.same), Builtin.ObjectIs) { return false; }
            plan.numbers = true;
        }
        p.tag = d.number_tag; p.a = v;
        if v.num() == 0 && 1.0 / v.num() < 0 { key = args[6]; }
    } else if export_object(h, v) {
        let kind = class_index(data_slot(h, v, k.kind));
        let code = entry_hash(h, v);
        if find_entry(h, k.callable_values.id(), v, code) >= 0 || (!fresh && find_entry(h, args[7].id(), v, code) >= 0) { return false; }
        if kind != runtime_class::Keyword { table = args[4]; }
        if kind == runtime_class::Keyword || kind == runtime_class::Symbol {
            let keyword = kind == runtime_class::Keyword;
            p.tag = if keyword { k.keyword } else { k.symbol };
            let text = data_slot(h, v, if keyword { k.fqn } else { k.spelling });
            p.a = data_slot(h, v, k.identifier); p.b = data_slot(h, v, k.name);
            if !text.is_string() || (!p.a.is_string() && !p.a.is_null()) || !p.b.is_string() { return false; }
        } else if kind == runtime_class::Vector || kind == runtime_class::ArrayMap {
            if fresh && data_slot(h, v, if kind == runtime_class::Vector { d.tail } else { k.array }) == args[0] { return false; }
            if !plan_array(h, p, plan, kind) { return false; }
        } else if kind == runtime_class::IndexedSeq || kind >= runtime_class::List && kind <= runtime_class::Cons {
            if fresh || !plan_list(job, p, plan, args[8]) { return false; }
        } else { return false; }
        let meta = data_slot(h, v, k.meta);
        if meta.is_hole() { return false; }
        if meta.is_undefined() {
            if !absent_or_null(h, v, k.meta) { return false; }
        } else if !meta.is_null() {
            p.metadata = plan.items.len;
            if !add_item(plan, meta, p.depth + 1) { return false; }
        }
        if meta.is_null() || meta.is_undefined() {
            let cell = data_slot(h, v, k.cell);
            if !cell.is_undefined() && (!cell.is_string() || !same_text(h, cell, d.list) && !same_text(h, cell, d.cons)) { return false; }
        }
    } else { return false; }
    p.token = mapped_token(h, table, key);
    return true;
}

// Publish only after every edge and guard succeeded. Children have higher
// indices, so reverse order constructs arrays without JS recursion. There
// is no need to deduplicate objects or expose aliases to the descriptor user.
fn emit_descriptors(h: Heap&, plan: ExportPlan&, unseen: Value, roots: const i64[:]) -> Value {
    var i = plan.items.len;
    var items: Value[>..] = [];
    while i > 0 {
        i -= 1;
        let row .= plan.items[i];
        let metadata = if row.metadata < 0 { js_null() } else { plan.items[row.metadata].output };
        var a = row.a;
        if row.count >= 0 {
            items.clear();
            for j in row.count { items.push(plan.items[row.start + j].output); }
            a = new_array(h, items);
            if h.fault != Fault.None { return js_undefined(); }
        }
        // The pair visitor already has a map parent on the JS stack.
        row.output = if i == 0 && row.value.is_hole() { a } else { new_array(h, [row.tag, row.token, metadata, a, row.b]) };
        if h.fault != Fault.None { return js_undefined(); }
    }
    var result = js_undefined();
    if roots.len == 0 { result = new_array(h, [plan.items[0].output, number(plan.cost)]); }
    else {
        items.clear();
        for index in roots { items.push(plan.items[index].output); }
        result = new_array(h, items);
    }
    if h.fault == Fault.None && unseen.is_object() {
        for row in plan.items {
            let v = row.value;
            if !v.is_object() { continue; }
            let p = find_entry(h, unseen.id(), v, entry_hash(h, v));
            if p >= 0 { remove_entry(h, unseen.id(), p); }
        }
    }
    return result;
}
// mapTraversal has run, including any effects and the traversal cache.
// The original iterator's key/value pairs can be read in a block only
// from a dense ordinary array. Build no output until all edges qualify.
fn plan_pairs(h: Heap&, plan: ExportPlan&, entries: Value) -> bool {
    let k .= h.intrinsic_keys;
    let n .= node(h, entries.id());
    if n.kind != node_kind::Array || n.initialized() || !n.implicit_parent() || n.length == 0 ||
        n.length > n.count || n.length > 4096 ||
        find_own(h, entries.id(), symbol_value(well_known::Iterator)).found || !plain_spread(h, true) { return false; }
    // The synthetic first row carries no visit cost. Each key, value,
    // literal, list step and metadata node pays its usual visit cost.
    plan.bound = 8192;
    plan.items.push(ExportItem { value: js_hole(), depth: 0, start: 1, count: 2 * n.length });
    plan.arrays += 1;
    for i in n.length {
        let e = dense_slot(h, entries, i);
        if !e.is_object() || node(h, e.id()).kind != node_kind::Object ||
           !add_item(plan, data_slot(h, e, k.key), 1) ||
           !add_item(plan, data_slot(h, e, k.descriptors.item), 1) { return false; }
    }
    return true;
}
fn encode_descriptors(job: Job&, args: const Value[:], pairs: bool) -> Value {
    if args.len != 9 || !args[0].is_object() || !args[1].is_number() || !args[2].is_number() || !export_ready(job, args) { return js_undefined(); }
    let h .= job.heap;
    var plan = ExportPlan {};
    var i: i64 = 0;
    if pairs {
        if !plan_pairs(h, plan, args[0]) { return js_undefined(); }
        i = 1;
    } else if !add_item(plan, args[0], 0) { return js_undefined(); }
    while i < plan.items.len {
        var p = plan.items[i];
        if p.depth > args[2].num() || !plan_item(job, plan, p, args) || plan.cost > args[1].num() ||
            job.frames.len + 4 * p.depth + 16 >= h.limits.frames ||
            job.locals.len + job.operands.len + 128 * p.depth + 1024 >= h.limits.stack { return js_undefined(); }
        plan.items[i] = p;
        i += 1;
    }
    if h.fault != Fault.None || !nodes_fit(h, plan.items.len + plan.arrays + 1) || !values_fit(h, 6 * plan.items.len + 2) { return js_undefined(); }
    return emit_descriptors(h, plan, args[3], []);
}
// The JavaScript bridge has decoded the entire map and populated unseen.
// Only replace the filter and map over fresh components. Every output has
// its own node/depth budget, even when two slots hold the same value.
// Never commit an unseen deletion if a later snapshot needs JavaScript.
fn environment_snapshots(job: Job&, args: const Value[:]) -> Value {
    if args.len != 9 { return js_undefined(); }
    let h .= job.heap; let k .= h.intrinsic_keys; let d .= k.descriptors;
    let root = args[0]; let values = args[1]; let limits = args[2];
    let tag = dense_slot(h, root, 0); let pairs = dense_slot(h, root, 3);
    let limit = dense_slot(h, limits, 0); let depth = dense_slot(h, limits, 1);
    if !tag.is_string() || !same_text(h, tag, d.map) || !dense_slot(h, root, 1).is_null() || !dense_slot(h, root, 2).is_null() ||
        !dense_access(job, pairs) || node(h, pairs.id()).length > 64 ||
        !dense_access(job, limits) || node(h, limits.id()).length != 2 || !limit.is_number() || !depth.is_number() ||
        number_index(limit) < 1 || number_index(depth) < 0 || !is_collection(h, values, collection::Map) || !ordinary_map_get(h, values) { return js_undefined(); }
    let proto = object(array_prototype_row());
    if !builtin_slot(h, data_slot(h, pairs, d.filter), Builtin.ArrayPrototypeFilter) ||
        data_slot(h, pairs, k.registry.ctor) != object(array_constructor_row()) ||
        !builtin_slot(h, data_slot(h, proto, d.map), Builtin.ArrayPrototypeMap) ||
        data_slot(h, proto, k.registry.ctor) != object(array_constructor_row()) || !intrinsic_species(h) ||
        find_own(h, limits.id(), symbol_value(well_known::Iterator)).found || !plain_spread(h, true) ||
        lexical_entry(job, d.weak_set).found || data_slot(h, h.global, d.weak_set) != object(weak_set_row()) { return js_undefined(); }
    // encode creates a private empty WeakSet for each component. Check
    // its original methods without constructing or exposing any set.
    // encode.active temporarily holds a cost callback. Only elide the
    // balanced push/pop on an idle, ordinary stack. Decline if a payload
    // could observe that stack as its own backing array.
    let encode = args[8];
    if !encode.is_object() || node(h, encode.id()).kind != node_kind::Closure || !writable(job, encode.id()) { return js_undefined(); }
    let peak = find_own(h, encode.id(), d.peak);
    let field = find_own(h, encode.id(), d.active);
    let active = field.value;
    if !peak.found || peak.attrs & attr_writable() == 0 || number_index(peak.value) < 0 ||
        !field.found || !dense_access(job, active) || !writable(job, active.id()) || node(h, active.id()).length != 0 ||
        !builtin_slot(h, data_slot(h, active, d.push), Builtin.ArrayPrototypePush) ||
        !builtin_slot(h, data_slot(h, active, k.imports.pop), Builtin.ArrayPrototypePop) ||
        lexical_entry(job, k.hashing.math).found || !builtin_slot(h, data_slot(h, data_slot(h, h.global, k.hashing.math), d.maximum), Builtin.MathMax) { return js_undefined(); }
    var highest = number_index(peak.value);
    let visitor = [active, limit, depth, args[3], args[4], args[5], args[6], object(weak_set_prototype_row()), args[7]];
    if !export_ready(job, visitor, true) { return js_undefined(); }
    var plan = ExportPlan {};
    var roots: i64[..32] = [];
    for i in node(h, pairs.id()).length {
        let child = dense_slot(h, pairs, i);
        if child.is_hole() { return js_undefined(); }
        if i % 2 == 0 { continue; }
        let kind = dense_slot(h, child, 0);
        if !kind.is_string() { return js_undefined(); }
        if same_text(h, kind, k.imports.environment) { continue; }
        let pos = mapped_row(h, values, child);
        if pos < 0 { return js_undefined(); }
        let v = slot(h, node(h, values.id()).start + pos * entry_stride(collection::Map) + 1);
        var at = plan.items.len;
        roots.push(at);
        plan.cost = 0;
        if !add_item(plan, v, 0) { return js_undefined(); }
        while at < plan.items.len {
            var p = plan.items[at];
            if p.depth > depth.num() || !plan_item(job, plan, p, visitor, true) || plan.cost > limit.num() ||
                job.frames.len + 4 * p.depth + 24 >= h.limits.frames ||
                job.locals.len + job.operands.len + 128 * p.depth + 1536 >= h.limits.stack { return js_undefined(); }
            plan.items[at] = p;
            at += 1;
        }
        highest = max(highest, plan.cost);
        if plan.items.len > 2048 { return js_undefined(); }
    }
    if h.fault != Fault.None || !nodes_fit(h, plan.items.len + plan.arrays + 1) || !values_fit(h, 6 * plan.items.len) { return js_undefined(); }
    if roots.len == 0 { return new_array(h, []); }
    let output = emit_descriptors(h, plan, args[3], roots);
    if h.fault == Fault.None { write_own(h, encode.id(), peak.index, number(highest)); }
    return output;
}
