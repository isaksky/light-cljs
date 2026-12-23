import std;
import .source_vm;
import .application_fork;
import .session_common;
import .export_schema;
import .jit_calls_plan;
import .census;

// Leave enough room for a valid fork so malformed images fail validation.
let fork_budget = 8 * 1024 * 1024;

// A minimal entry function for heaps that need the built-in realm.
fn initialize_realm(c: source::Code&, h: source::Heap&) {
    c.functions.push(source::Function {
        start: 0, count: 2, constants: 0, children: 0, params: 0, locals: 0, captures: 0, strict: true,
    });
    source::install_ops(c, [
        source::Op { code: opcode::Undefined, arg: 0, offset: 0, start: 0, end: 0, depth: 0 },
        source::Op { code: opcode::Return, arg: 0, offset: 1, start: 0, end: 0, depth: 1 },
    ]);
    c.valid = true;
    c.cold.push(0);
    assert(source::initialize(h));
}

// Application heaps can extend the last run in place.
fn enable_application_growth(h: source::Heap&) {
    h.shape_sites_cache.resize(source::shape_sites, source::ShapeSite {});
}

// Reclaim a single registered job and follow its root if the node moves.
fn evacuate(h: source::Heap&, floor: source::Tops, root: source::Value&, pack: bool = true) {
    var job = source::Job { heap: h, result: root, pack_arrays: pack };
    source::arm(job);
    job.floor = floor;
    job.registered = true;
    h.live_jobs += 1;
    let before = h.reclaims;
    let work = h.work;
    source::reclaim(job);
    assert(h.reclaims == before + 1 && h.work == work && job.steps == 0);
    root = job.result;
    assert(source::retire(job));
}

fn holes(h: source::Heap&, n: i64) -> source::Value {
    let items = [source::js_hole(); 33];
    return source::new_array(h, items[..n]);
}

// One row remains. Copying the tail needs two rows before it can charge
// work. In-place growth needs just one row and charges work first.
fn adjacent_limits() {
    var c = source::Code {};
    var h = source::Heap { code: c };
    let other = holes(h, 1);
    let a = source::new_array(h, [source::number(7)]);
    assert(source::array_length(h, a, source::number(3)));
    h.resolution.watch_words = 1;
    assert(source::watch_proto(h, a.id()));
    let proto = h.resolution.proto_epoch;
    let root = h.resolution.root_epoch;
    let work = h.work;
    h.limits.values = 3;
    h.limits.work = work;
    assert(h.shape_sites_cache.len == 0);
    for fault in [source::Fault.MemoryLimit, source::Fault.WorkLimit] {
        if fault == source::Fault.WorkLimit { enable_application_growth(h); }
        assert(!source::set_element(h, a, 1, source::number(8)) && h.fault == fault);
        assert(h.work == work && h.values.len == 2 && h.nodes[a.id()].start == 1);
        assert(h.nodes[a.id()].count == 1 && h.nodes[a.id()].length == 3);
        assert(h.resolution.proto_epoch == proto && h.resolution.root_epoch == root);
        assert(source::dense_slot(h, other, 0).is_hole() && source::dense_slot(h, a, 0) == source::number(7));
        h.fault = source::Fault.None;
    }
    h.limits.work += 1;
    assert(source::set_element(h, a, 1, source::number(8)));
    assert(h.work == work + 1 && h.values.len == 3 && h.nodes[a.id()].start == 1);
    assert(h.nodes[a.id()].count == 2 && h.nodes[a.id()].length == 3);
    assert(h.resolution.proto_epoch == proto + 2 && h.resolution.root_epoch == root + 2);
    assert(source::dense_slot(h, a, 0) == source::number(7) && source::dense_slot(h, a, 1) == source::number(8));
}

// An empty run may already be separated from the tail. A later plain
// append must still charge the holes omitted from another array.
fn adjacent_append() {
    var c = source::Code {};
    var h = source::Heap { code: c };
    enable_application_growth(h);
    let floor = source::tops(h);
    // Protect the disposable row only during the packing collection.
    let dead = holes(h, 0);
    let fixed = source::tops(h);
    var packed = holes(h, 9);
    evacuate(h, fixed, packed);
    assert(h.omitted == 8 && packed.id() == dead.id() + 1);
    var a = holes(h, 0);
    let other = holes(h, 1);
    h.resolution.watch_words = 1;
    assert(source::watch_proto(h, a.id()));
    let epoch = h.resolution.proto_epoch;
    let root = h.resolution.root_epoch;
    let work = h.work;
    let start = h.values.len;
    h.limits.values = 11;
    h.slack.values = 1;
    assert(source::set_element(h, a, 0, source::number(-0.0)));
    assert(h.reclaim && h.slack.values == 0 && h.work == work + 1);
    assert(h.nodes[a.id()].start == start && h.nodes[a.id()].count == 1 && h.nodes[a.id()].length == 1);
    assert(h.resolution.proto_epoch == epoch + 2 && h.resolution.root_epoch == root + 2);
    assert(source::dense_slot(h, other, 0).is_hole());
    h.limits.work = h.work;
    assert(!source::set_element(h, a, 1, packed) && h.fault == source::Fault.WorkLimit);
    assert(h.work == work + 1 && h.values.len == start + 1);
    assert(h.resolution.proto_epoch == epoch + 2 && h.resolution.root_epoch == root + 2);
    h.fault = source::Fault.None;
    h.limits.work += 2;
    assert(!source::set_element(h, a, 1, packed) && h.fault == source::Fault.MemoryLimit);
    assert(h.work == work + 2 && h.values.len == start + 1);
    assert(h.resolution.proto_epoch == epoch + 2 && h.resolution.root_epoch == root + 2);
    assert(h.nodes[a.id()].count == 1 && h.nodes[a.id()].length == 1);
    h.fault = source::Fault.None;
    h.limits.values += 1;
    assert(source::set_element(h, a, 1, packed));
    assert(h.work == work + 3 && source::value_rows(h) == 12);
    assert(h.resolution.proto_epoch == epoch + 4 && h.resolution.root_epoch == root + 4);
    assert(source::dense_slot(h, a, 0).word == source::number(-0.0).word && source::dense_slot(h, a, 1) == packed);

    // Only the newly appended slot keeps the packed child alive.
    evacuate(h, floor, a);
    let moved = source::dense_slot(h, a, 1);
    assert(h.nodes.len == 2 && moved == dead && moved != packed);
    assert(source::bitmap_array(h.nodes[moved.id()]) && h.nodes[moved.id()].count == 9 && h.nodes[moved.id()].length == 9);
    for i in 9 { assert(source::dense_slot(h, moved, i).is_hole()); }
    assert(h.omitted == 8 && source::value_rows(h) == 11 && !source::values_fit(h, 2));
    assert(source::dense_slot(h, a, 0).word == source::number(-0.0).word);
}

fn hole_threshold() {
    for missing in [3, 4] {
        var c = source::Code {};
        var h = source::Heap { code: c };
        let floor = source::tops(h);
        var a = holes(h, 9);
        for i in (9 - missing) { assert(source::set_element(h, a, i, source::number(i))); }
        evacuate(h, floor, a);
        assert(source::bitmap_array(h.nodes[a.id()]) == (missing == 4));
        for i in 9 {
            let v = source::dense_slot(h, a, i);
            if i >= 9 - missing { assert(v.is_hole()); } else { assert(v == source::number(i)); }
        }
    }
}

fn layout_and_growth() {
    for len in [0, 1, 2, 8, 9, 31, 32, 33] {
        var code = source::Code {};
        var h = source::Heap { code: code };
        let floor = source::tops(h);
        var a = holes(h, len);
        evacuate(h, floor, a, false);
        assert(h.values.len == len && h.omitted == 0);
        let before = retained(h);
        evacuate(h, floor, a);
        let packed = len >= 9 && len <= 32;
        assert(source::bitmap_array(h.nodes[a.id()]) == packed);
        assert(h.values.len == (if packed { 1 } else { len }));
        assert(h.omitted + h.values.len == len && before - retained(h) == 8 * h.omitted);
        if !packed { continue; }

        // The first fill needs storage, but the logical slots are already charged.
        h.limits.values = len;
        let work = h.work;
        assert(source::set_element(h, a, len - 1, source::js_undefined()));
        assert(h.work == work + 1 && !source::values_fit(h, 1));
        assert(h.fills.len == 1 && h.filled.len == len && retained(h) == before + 16);
        for i in len {
            let v, exists = source::own_element(h, a, i);
            assert(v.is_undefined() && exists == (i == len - 1));
        }
        assert(source::set_element(h, a, 0, source::number(-0.0)));
        assert(source::dense_slot(h, a, 0).word == source::number(-0.0).word);
        // The direct call path must decline bitmap loads, even for a filled slot.
        assert(calls::element(h, a, 0).is_hole());

        // A rejected shrink must leave length and contents intact.
        h.limits.work = h.work;
        assert(!source::array_length(h, a, source::number(0)) && h.fault == source::Fault.WorkLimit);
        h.fault = source::Fault.None;
        h.limits.work += 10000;
        assert(h.nodes[a.id()].length == len && source::dense_slot(h, a, len - 1).is_undefined());
        assert(source::array_length(h, a, source::number(1)));
        assert(source::array_length(h, a, source::number(len)));
        assert(source::dense_slot(h, a, len - 1).is_hole());

        // Only the in-place extension fits under this limit.
        h.limits.values = len + 1;
        assert(!source::set_element(h, a, len, source::number(5)) && h.fault == source::Fault.MemoryLimit);
        h.fault = source::Fault.None;
        assert(h.values.len == 1 && h.omitted == len - 1);
        enable_application_growth(h);
        assert(source::set_element(h, a, len, source::number(5)));
        assert(h.values.len == 2 && h.nodes[a.id()].count == len + 1);
        evacuate(h, floor, a, false);
        assert(source::dense_slot(h, a, len) == source::number(5));
        assert(source::dense_slot(h, a, 0).word == source::number(-0.0).word);
        // A 33-slot array no longer fits a bitmap. Shorter runs keep one
        // header and the two present values after the fill is merged.
        let saved = if len == 32 { 0 } else { len - 2 };
        assert(h.fills.len == 0 && h.filled.len == 0 && h.omitted == saved);
        assert(source::bitmap_array(h.nodes[a.id()]) == (len < 32));
        assert(source::value_rows(h) == len + 1 && !source::values_fit(h, 1));

        // Break adjacency and force a copy. Recreate a fill so we can
        // check that dropping the old run clears both storage tables.
        h.limits.values = 4096;
        if saved > 0 {
            assert(source::set_element(h, a, 1, source::number(11)));
            assert(h.filled.len > 0);
        }
        source::add_values(h, [source::number(17)]);
        assert(source::set_element(h, a, len + 1, source::number(7)));
        assert(!source::bitmap_array(h.nodes[a.id()]) && h.omitted == saved);
        for v in h.values[..(len + 1 - saved)] { assert(v.is_undefined()); }
        for v in h.filled { assert(v.is_undefined()); }
        evacuate(h, floor, a, false);
        assert(h.omitted == 0 && h.fills.len == 0 && h.filled.len == 0);
        if saved > 0 { assert(source::dense_slot(h, a, 1) == source::number(11)); }
        assert(source::dense_slot(h, a, len + 1) == source::number(7));
    }
}

// A fixed array's fill is the only strong path to a moving weak key.
// Dropping it must release the associated compiler handle exactly once.
fn weak_key_in_fill() {
    var c = source::Code {};
    var h = source::Heap { code: c };
    initialize_realm(c, h);
    let map = source::new_collection(h, collection::WeakMap, source::object(source::weak_map_prototype_row()));
    let floor = source::tops(h);
    var a = holes(h, 32);
    evacuate(h, floor, a);
    let fixed = source::tops(h);
    let dead = holes(h, 9);
    let key = source::allocate(h, source::Node { kind: node_kind::Object });
    let token = source::allocate(h, source::Node { kind: node_kind::JsSymbol, function: 73 });
    h.tokens.push(token.id());
    assert(source::put_entry(h, map.id(), key, source::symbol_at(token.id())));
    assert(source::set_element(h, a, 31, key));
    evacuate(h, fixed, a);
    let moved = source::dense_slot(h, a, 31);
    assert(h.omitted == 31 && moved.id() == dead.id());
    assert(source::collection_size(h.nodes[map.id()]) == 1 && h.tokens.len == 1 && h.released.len == 0);
    assert(source::find_entry(h, map.id(), moved, source::entry_hash(h, moved)) == 0);
    assert(source::delete_property(h, a, source::index_key(h, 31)));
    evacuate(h, fixed, a);
    assert(h.fills.len == 0 && h.filled.len == 0);
    assert(h.tokens.len == 0 && h.released.len == 1 && h.released[0] == 73);
    assert(source::collection_size(h.nodes[map.id()]) == 0);
    evacuate(h, floor, a);
    assert(h.omitted == 31 && h.released.len == 1);
}

// Reverse fill order and a later plain tail distinguish order-preserving
// compaction from appending each normalized run after the other owners.
fn adjacent_runs(pack: bool) -> i64 {
    var c = source::Code {};
    var h = source::Heap { code: c };
    enable_application_growth(h);
    let floor = source::tops(h);
    var root = holes(h, 6);
    let a = holes(h, 9);
    let gap = holes(h, 32);
    let b = holes(h, 32);
    let d = holes(h, 32);
    let tail = holes(h, 8);
    for v, i in [a, gap, b, d, tail] { assert(source::set_element(h, root, i, v)); }
    for i in 5 { assert(source::set_element(h, a, i, source::number(i))); }
    for i in 28 { assert(source::set_element(h, d, i, source::number(i))); }
    assert(source::set_element(h, b, 23, tail));
    evacuate(h, floor, root, pack);

    let prior = forks::collection_bytes(h, floor);
    assert(source::set_element(h, b, 31, d));
    assert(source::set_element(h, gap, 0, a));
    assert(source::set_element(h, a, 8, b));
    if pack {
        let extra = 3 * bytes_of([source::ArrayGrowth {}]).len + 8 * (30 + 31 + 3);
        assert(forks::collection_bytes(h, floor) == prior + extra);
    }
    assert(source::set_element(h, root, 1, source::js_undefined()));
    assert(source::array_length(h, d, source::number(4)));
    assert(source::array_length(h, d, source::number(32)));

    let work = h.work;
    h.limits.work = work;
    evacuate(h, floor, root, false);
    assert(h.work == work && h.fills.len == 0 && h.filled.len == 0);
    assert(h.omitted == (if pack { 29 + 27 } else { 0 }));
    let second = source::dense_slot(h, root, 2);
    let third = source::dense_slot(h, root, 3);
    let last = source::dense_slot(h, root, 4);
    assert(source::dense_slot(h, a, 8) == second && !source::bitmap_array(h.nodes[a.id()]));
    assert(source::dense_slot(h, second, 23) == last && source::dense_slot(h, second, 31) == third);
    assert(source::dense_slot(h, third, 3) == source::number(3) && source::dense_slot(h, third, 4).is_hole());
    assert(source::value_rows(h) == 87 && h.nodes[last.id()].start + 8 == h.values.len);

    // One more slot fits only at the tail.
    h.limits.work = work + 1;
    h.limits.values = 88;
    assert(!source::set_element(h, second, 32, root) && h.fault == source::Fault.MemoryLimit);
    h.fault = source::Fault.None;
    assert(source::set_element(h, last, 8, root) && h.work == work + 1);
    assert(source::value_rows(h) == 88 && !source::values_fit(h, 1));
    return h.work;
}

// A fixed run can grow across the floor. A later run may move even
// when its owner is protected, and its fill may precede a fixed fill.
fn runs_across_floor() {
    var c = source::Code {};
    var h = source::Heap { code: c };
    enable_application_growth(h);
    let floor = source::tops(h);
    var a = holes(h, 32);
    evacuate(h, floor, a);
    var fixed = source::tops(h);
    for i in 32..129 { assert(source::set_element(h, a, i, source::number(i))); }
    let b = holes(h, 32);
    assert(source::set_element(h, a, 120, b));
    evacuate(h, fixed, a);
    assert(h.omitted == 62 && h.values.len == 99);

    fixed.nodes = h.nodes.len;
    assert(source::set_element(h, b, 15, a));
    assert(source::set_element(h, a, 31, b));
    // Neither an invalid owner nor a stale backlink may survive collection.
    h.fills.push(source::ArrayFill { owner: 4294967295, start: 4294967295 });
    h.fills.push(source::ArrayFill { owner: a.id(), start: 4294967295 });
    evacuate(h, fixed, a, false);
    assert(h.omitted == 61 && h.fills.len == 1 && h.fills[0].owner == a.id() && h.fills[0].start == 0);
    assert(source::dense_slot(h, b, 15) == a && source::dense_slot(h, a, 31) == b);

    assert(source::set_element(h, b, 16, b));
    evacuate(h, floor, a, false);
    assert(!source::bitmap_array(h.nodes[a.id()]) && h.nodes[b.id()].start == 129);
    assert(h.omitted == 29 && h.fills.len == 0 && source::value_rows(h) == 161);
    for i in 32..129 {
        assert(source::dense_slot(h, a, i) == (if i == 120 { b } else { source::number(i) }));
    }
    assert(calls::element(h, a, 64) == source::number(64));
    assert(source::dense_slot(h, b, 15) == a && source::dense_slot(h, b, 16) == b);
    assert(source::array_length(h, b, source::number(0)));
    assert(source::array_length(h, b, source::number(32)));
    assert(source::set_element(h, b, 0, a));
    evacuate(h, floor, a, false);
    assert(h.omitted == 30 && h.fills.len == 0 && source::dense_slot(h, b, 0) == a);
}

// A shape overflow run and a detached activation can follow a growing
// array. Neither may retain the compacted offset from before expansion.
fn relocated_properties_and_activation() {
    var c = source::Code {};
    var h = source::Heap { code: c };
    initialize_realm(c, h);
    let floor = source::tops(h);
    var a = holes(h, 32);
    evacuate(h, floor, a);
    let dead = holes(h, 9);
    let child = source::allocate(h, source::Node { kind: node_kind::Object });
    let names = ["one", "two", "three", "four", "five", "six"];
    for name in names {
        assert(source::install_field(h, child, name, a));
    }
    let at = source::add_values(h, [child, a]);
    let frame = source::Activation {
        frames: 0, frame_count: 0, frame_capacity: 0, values: at as u32,
        locals: 2, operands: 0, capacity: 2, handlers: 0, handler_count: 0, handler_capacity: 0,
    };
    h.conts.push(source::Cont.Activation { a: frame });
    let generator = source::allocate(h, source::Node { kind: node_kind::Generator, function: (h.conts.len - 1) as u32 });
    assert(source::set_element(h, a, 9, generator));

    // The child takes the dead node's row. Check both the repacked array
    // and the plain run produced by the second collection.
    for i in 2 {
        evacuate(h, floor, a, false);
        let g = source::dense_slot(h, a, 9);
        let first = source::activation(h, h.nodes[g.id()].function).values;
        assert(h.values[first] == dead && h.values[first + 1] == a);
        assert(h.nodes[dead.id()].key_capacity(h.extras) > 0);
        assert(source::get(h, dead, source::key_named(h, "six")) == a);
        assert(source::bitmap_array(h.nodes[a.id()]) == (i == 0));
        if i == 0 {
            for j in 31 {
                if j != 9 { assert(source::set_element(h, a, j, source::number(j))); }
            }
        }
    }
}

fn validation_visits(h: const source::Heap&, roots: const snapshot::Binding[:], floor: source::Tops) -> i64 {
    let ops: source::Op[0] = [];
    let view = snapshot::borrow(h, ops, roots, source::reserve_identity());
    var ctl = snapshot::Control {};
    assert(snapshot::validate(view, ctl, h.code.cold, true, h.code.ins, floor.nodes, floor.values));
    return ctl.visited;
}

// Corrupt one field at a time and restore the original rows after each rejection.
fn reject_invalid_forks(h: source::Heap&, entry: source::Value, root: source::Value, base: i64[28],
                        inner: source::Value, outer: source::Value) {
    let invalid: u32 = 4294967295;
    let node = h.nodes[inner.id()];
    let outer_start = h.nodes[outer.id()].start;
    let header = h.values[node.start];
    let fill = h.fills[0];
    let value = h.filled[0];
    let omitted = h.omitted;
    assert(fill.owner == outer.id() && source::fill_index(header) == 2);
    for mode in 13 {
        match mode {
            0 => { h.values[node.start] = source::bitmap_header(0, 2); },
            1 => { h.values[node.start] = source::bitmap_header(invalid, 2); },
            2 => { h.fills[0].owner = inner.id(); },
            3 => { h.fills[0].start += 1; },
            4 => { h.nodes[outer.id()].start = node.start; },
            5 => { h.filled[0] = source::object(invalid); },
            6 => { h.values[node.start] = source::bitmap_header(header.payload(), invalid); },
            7 => { h.nodes[inner.id()].length = 1; },
            8 => { h.omitted += 1; },
            9 => { h.fills[0].owner = invalid; },
            10 => { h.fills[0].start = invalid; },
            11 => { h.nodes[inner.id()].start = invalid; },
            _ => { h.nodes[inner.id()].count = invalid; },
        }
        var bad: u8[>..] = [];
        assert(!forks::encode(h, entry, root, [], base, fork_budget, fork_budget, bad));
        h.nodes[inner.id()] = node;
        h.nodes[outer.id()].start = outer_start;
        h.values[node.start] = header;
        h.fills[0] = fill;
        h.filled[0] = value;
        h.omitted = omitted;
    }
}

fn fork_round_trip() {
    var c = source::Code {};
    var h = source::Heap { code: c };
    initialize_realm(c, h);
    let entry = source::closure(h, 0, []);
    var root = source::allocate(h, source::Node { kind: node_kind::Object });
    let key = source::key_named(h, "test");
    let roots = forks::bindings(entry, root);
    let base = snapshot::heap_ends(h, roots);
    let floor = source::tops(h);
    let dead = holes(h, 32);
    let a = holes(h, 9);
    let b = holes(h, 32);
    assert(source::set_element(h, a, 1, source::number(12)));
    assert(source::set_element(h, a, 3, source::js_undefined()));
    assert(source::set_element(h, b, 30, a));
    assert(source::define_own(h, root.id(), key, b, source::attrs_data()));
    assert(source::set_element(h, a, 8, dead));
    evacuate(h, floor, root, false);

    // Snapshot validation and the census must count logical slots.
    let cost = validation_visits(h, roots, floor);
    evacuate(h, floor, root);
    assert(validation_visits(h, roots, floor) == cost);
    assert(h.omitted == 31 + 5 + 30);

    // Drop two nodes, keep a cycle, and move a child reached through a fill.
    assert(source::set_element(h, dead, 1, root));
    assert(source::delete_property(h, a, source::index_key(h, 8)));
    let unused = holes(h, 8);
    let child = source::allocate(h, source::Node { kind: node_kind::Object });
    assert(source::set_element(h, b, 31, child));
    assert(source::set_element(h, a, 0, b));
    assert(h.fills.len == 3 && unused.id() + 1 == child.id());
    evacuate(h, floor, root);
    let moved = source::get(h, root, key);
    let first = source::dense_slot(h, moved, 30);
    let nested = source::dense_slot(h, moved, 31);
    assert(nested.id() == child.id() - 2 && moved.id() == b.id() - 1);
    assert(h.omitted == 34 && h.fills.len == 0 && h.filled.len == 0);
    assert(source::dense_slot(h, first, 0) == moved && source::dense_slot(h, first, 8).is_hole());
    assert(source::dense_slot(h, first, 1) == source::number(12));
    assert(source::dense_slot(h, first, 3).is_undefined());
    assert(census::take(h, [root]).values == h.values.len + h.omitted);

    // Recreate two fills after compaction to exercise fork validation
    // and the codec independently of the normal pre-fork collection.
    assert(source::set_element(h, moved, 1, first));
    assert(source::set_element(h, first, 8, nested));
    assert(h.fills.len == 2 && h.filled.len == 36);
    var sites: source::TemplateSite[>..] = [];
    var wire:  u8[>..]                   = [];
    assert(forks::encode(h, entry, root, sites, base, fork_budget, fork_budget, wire));
    let ends = snapshot::heap_ends(h, roots);
    var constrained = h.limits;
    constrained.values = ends[7] - floor.values + h.omitted - 1;
    assert(!forks::rows_fit(ends, floor, constrained, h.omitted));
    constrained.values += 1;
    assert(forks::rows_fit(ends, floor, constrained, h.omitted));
    reject_invalid_forks(h, entry, root, base, first, moved);

    var other = source::Code {};
    var target = source::Heap { code: other };
    initialize_realm(other, target);
    let same = source::closure(target, 0, []);
    assert(same == entry);
    var lex = source::js_undefined();
    assert(forks::install(wire, other, target, entry, lex, sites, base, fork_budget));
    assert(target.omitted == 34 && target.fills == h.fills && target.filled == h.filled);
    assert(source::get(target, lex, key) == moved);
    assert(source::dense_slot(target, moved, 31) == nested);
    assert(source::dense_slot(target, first, 8) == nested && source::dense_slot(target, moved, 1) == first);

    // The receiver owns its fills. A distant write converts only its array
    // to dictionary storage.
    assert(source::set_element(target, first, 0, nested));
    assert(source::dense_slot(h, first, 0) == moved);
    assert(source::set_element(target, first, 2000, source::number(4)));
    assert(target.nodes[first.id()].initialized() && !source::bitmap_array(target.nodes[first.id()]));
    assert(source::get(target, first, source::index_key(target, 0)) == nested);
    evacuate(target, floor, lex, false);
    assert(target.omitted == 28 && target.fills.len == 0);
}

// Shift the first expanding run and the empty end run through every
// offset in a 64-row block. Removing the gap moves every following node.
fn block_offset(offset: i64) {
    var c = source::Code {};
    var h = source::Heap { code: c };
    initialize_realm(c, h);
    enable_application_growth(h);
    let entry = source::closure(h, 0, []);
    var root = source::allocate(h, source::Node { kind: node_kind::Object });
    let key = source::key_named(h, "arrays");
    let roots = forks::bindings(entry, root);
    let base = snapshot::heap_ends(h, roots);
    let floor = source::tops(h);
    let padding = [source::number(13); 128];
    let list = source::new_array(h, padding[..(64 + offset)]);
    assert(source::define_own(h, root.id(), key, list, source::attrs_data()));
    let gap = holes(h, 32);
    let short_array = holes(h, 9);
    let middle = holes(h, 32);
    let growing = holes(h, 32);
    for v, i in [gap, short_array, middle, growing] { assert(source::set_element(h, list, i, v)); }
    for i in 5 { assert(source::set_element(h, short_array, i, middle)); }
    assert(source::set_element(h, middle, 31, growing));
    assert(source::set_element(h, growing, 0, short_array));
    evacuate(h, floor, root);
    assert(h.nodes[short_array.id()].start == floor.values + 65 + offset);

    // Fill in reverse order. After collection the short array becomes
    // plain, the middle one stays packed, and the long one expands.
    let discarded = source::text(h, "remove");
    let text = source::text(h, "move");
    assert(source::set_element(h, growing, 31, text));
    for j in 32..134 { assert(source::set_element(h, growing, j, if j % 2 == 0 { text } else { middle })); }
    assert(source::set_element(h, middle, 0, text));
    assert(source::set_element(h, middle, 1, short_array));
    assert(source::set_element(h, short_array, 5, growing));
    assert(source::set_element(h, list, 0, source::js_undefined()));
    let tail = source::new_array(h, padding[..127]);
    for j in h.nodes[tail.id()].count {
        assert(source::set_element(h, tail, j, if j % 2 == 0 { short_array } else { text }));
    }
    assert(source::set_element(h, list, 4, tail));

    let end_marker = source::new_array(h, []);
    assert(source::set_element(h, list, 5, end_marker));

    let logical = source::value_rows(h);
    let before = h.work;
    evacuate(h, floor, root, false);
    assert(h.work == before && source::value_rows(h) == logical - 32);
    assert(h.omitted == 28 && h.fills.len == 0 && h.filled.len == 0);

    // The live string takes the discarded string's row.
    let moved_text = discarded;
    let short = source::dense_slot(h, list, 1);
    let packed = source::dense_slot(h, list, 2);
    let long_array = source::dense_slot(h, list, 3);
    let moved_tail = source::dense_slot(h, list, 4);
    let empty = source::dense_slot(h, list, 5);
    assert(short == gap && packed == short_array && long_array == middle && moved_tail == growing);
    assert(h.nodes[short.id()].start == floor.values + 64 + offset);
    assert(h.nodes[packed.id()].start == h.nodes[short.id()].start + 9);
    assert(h.nodes[long_array.id()].start == h.nodes[packed.id()].start + 4);
    assert(h.nodes[moved_tail.id()].start == h.nodes[long_array.id()].start + 134);
    assert(h.nodes[empty.id()].start == h.values.len);
    for j in 5 { assert(source::dense_slot(h, short, j) == packed); }
    assert(source::dense_slot(h, short, 5) == long_array);
    assert(source::dense_slot(h, packed, 0) == moved_text);
    assert(source::dense_slot(h, packed, 1) == short && source::dense_slot(h, packed, 31) == long_array);
    assert(source::dense_slot(h, long_array, 0) == short && source::dense_slot(h, long_array, 31) == moved_text);
    assert(source::key_is(h, moved_text, "move"));
    for j in 32..134 { assert(source::dense_slot(h, long_array, j) == (if j % 2 == 0 { moved_text } else { packed })); }
    for j in h.nodes[moved_tail.id()].count {
        assert(source::dense_slot(h, moved_tail, j) == (if j % 2 == 0 { short } else { moved_text }));
    }

    var wire: u8[>..] = [];
    assert(forks::encode(h, entry, root, [], base, fork_budget, fork_budget, wire));
    assert(source::set_element(h, moved_tail, h.nodes[moved_tail.id()].count, packed));
    assert(source::value_rows(h) == logical - 31);
}

fn script_entry(c: source::Code&, h: source::Heap&, script: const u8[:], app: bool = false) -> source::Value {
    var why: u8[>..] = [];
    let fid = compile_source(c, script, why);
    if fid != 0 {
        print(why);
        abort("compile failed");
    }
    assert(source::initialize(h));
    if app { enable_application_growth(h); }
    return source::closure(h, fid, []);
}

fn script_failure(job: const source::Job&) {
    print(job.fault, " ", job.fault_pc, " ", job.detail, " ", job.result);
    abort("script failed");
}

fn array_semantics(pack: bool) -> i64, i64 {
    let script = """
        let hits = 0, writes = 0;
        const a = sample;
        const p = Object.create(Array.prototype);
        Object.defineProperty(p, "0", {
          get() { ++hits; return 23; },
          set(x) { writes += x; }
        });
        Object.setPrototypeOf(a, p);
        if (a[0] !== 23 || a[1] !== undefined || !(1 in a) || (2 in a)) throw 1;
        a[0] = 4;
        if (hits !== 1 || writes !== 4 || Object.hasOwn(a, "0")) throw 2;
        Object.setPrototypeOf(a, Array.prototype);
        a[31] = -0;
        a.note = 42;
        if (Object.keys(a).join(",") !== "1,31,note" || !Object.is(a[31], -0)) throw 3;
        if (2 in a.slice() || !(1 in a.slice())) throw 4;
        delete a[1]; a.length = 5; a.length = 32;
        if (31 in a || 1 in a) throw 5;
        for (let i = 0; i < 32; i++) a[i] = i;
        a.reverse(); a.copyWithin(0, 28); a.shift();
        if (a[0] !== 2 || a[30] !== 0 || a.note !== 42) throw 6;
        const b = [...a];
        if (new Set(b).size !== 28 || b.length !== 31) throw 7;
        Object.freeze(a);
        if (!Object.isFrozen(a) || Reflect.set(a, "0", 5) || Reflect.deleteProperty(a, "3")) throw 8;
        globalThis.checked = hits + writes;
        """;
    var c = source::Code {};
    var h = source::Heap { code: c };
    let entry = script_entry(c, h, script);
    let floor = source::tops(h);
    var a = holes(h, 32);
    assert(source::set_element(h, a, 1, source::js_undefined()));
    evacuate(h, floor, a, pack);
    assert(source::bitmap_array(h.nodes[a.id()]) == pack);
    assert(source::install_field(h, h.global, "sample", a));
    var job = source::Job { heap: h };
    assert(source::start(job, entry, []));
    defer { source::retire(job); }
    if source::run(job, -1) != tiny::Outcome.Complete {
        script_failure(job);
    }
    assert(source::get(h, h.global, source::key_named(h, "checked")) == source::number(5));
    return h.work, job.steps;
}

// Collect between short execution slices while a generator holds an
// array iterator. Both execution paths must see writes after suspension.
fn suspended_iterator(pack: bool, app: bool) -> i64, i64 {
    let script = """
        function* values(a) { for (const v of a) yield v; }
        const items = [];
        for (let i = 0; i < 6; i++) {
          let a = [i,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,, i + 1];
          items.push(a);
        }
        let result = 0;
        for (let a of items) {
          const it = values(a);
          const v = it.next().value;
          a[1] = {v: v + 10};
          a[29] = a[1];
          if (it.next().value !== a[29]) throw 2;
          for (let i = 2; i < 29; i++) {
            a[i] = i;
            result += it.next().value;
          }
          result += it.next().value.v;
          result += [...a][29].v;
          for (const [k, x] of a.entries()) if (x === a[1]) result += k;
        }
        globalThis.total = result;
        """;
    var c = source::Code {};
    var h = source::Heap { code: c };
    let entry = script_entry(c, h, script, app);
    var job = source::Job { heap: h, inline_calls: app };
    assert(source::start(job, entry, []));
    job.pack_arrays = pack;
    defer { source::retire(job); }
    var loops = source::LoopCache {};
    var backend = source::Portable {};
    var seen:     i64 = 0;
    var expanded: i64 = 0;
    loop {
        let outcome = if app { source::run_application(job, 101, loops, backend) } else { source::run(job, 101) };
        if outcome == tiny::Outcome.Complete { break; }
        if outcome != tiny::Outcome.Yielded { script_failure(job); }
        if h.omitted > 0 { seen += 1; }
        expanded += h.fills.len;
        source::reclaim(job);
        assert(h.fills.len == 0 && h.filled.len == 0);
    }
    assert(source::get(h, h.global, source::key_named(h, "total")) == source::number(2760));
    if pack { assert(seen > 0 && expanded > 0); }
    else { assert(seen == 0 && expanded == 0); }
    print("application=", app, " packed=", pack, " work=", h.work, " steps=", job.steps,
          " collections=", h.reclaims, " packed slices=", seen, " fills=", expanded);
    return h.work, job.steps;
}

fn main() {
    adjacent_limits();
    adjacent_append();
    hole_threshold();
    layout_and_growth();
    weak_key_in_fill();
    assert(adjacent_runs(false) == adjacent_runs(true));
    runs_across_floor();
    relocated_properties_and_activation();
    fork_round_trip();
    for offset in 64 { block_offset(offset); }

    let work, steps = array_semantics(false);
    let packed_work, packed_steps = array_semantics(true);
    assert(work == packed_work && steps == packed_steps);
    print("array semantics passed, work=", work, " steps=", steps);
    for app in [false, true] {
        let plain_work, plain_steps = suspended_iterator(false, app);
        let bitmap_work, bitmap_steps = suspended_iterator(true, app);
        assert(plain_work == bitmap_work && plain_steps == bitmap_steps);
    }
    print("bitmap array tests passed");
}
