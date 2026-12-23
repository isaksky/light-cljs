import std;
import .source_vm;
import .snapshot;
import .service_image;
import .application_fork;
import .jit_calls_emit;
import .session_common;
import .export_schema;

fn contains_bytes(code: const u8[:], part: const u8[:]) -> bool {
    for i in (code.len - part.len + 1) { if code[i..(i + part.len)] == part { return true; } }
    return false;
}
// Check the guard, shape and load together. The packed load must read
// just the low halfword at byte 4 and zero-extend it.
fn parent_guard(arm: bool, action: calls::Action) {
    var e = calls::Emitter { arm: arm };
    assert(calls::read(e, calls::Step { action: action, out: 2, left: 1 }));
    var expected = calls::Emitter { arm: arm };
    let mask = node_flag::Initialized | node_flag::Indexed | parent_bits::Mask;
    if action == calls::Action.Parent { calls::check_flags(expected, mask, parent_bits::Object); }
    else { calls::check_flags(expected, mask | (meta_bits::Object & meta_bits::Symbol), parent_bits::Extended | meta_bits::Object); }
    calls::check_field(expected, layout::Shape, 0);
    if action == calls::Action.Parent { calls::load_u32(expected, layout::ParentRow); }
    else if arm { expected.bytes.append([0x29, 0x41, 0x40, 0x78]); } // ldurh w9,[x9,#4]
    else { expected.bytes.append([0x0f, 0xb7, 0x40, 0x04]); } // movzx eax,word [rax+4]
    assert(contains_bytes(e.bytes, expected.bytes));
}
fn layout() {
    assert(calls::layout_ok());
    assert(bytes_of([source::Node { kind: node_kind::Object }]).len == 48);
    assert(bytes_of([source::NodeExtra { .. }]).len == 16);
    for arm in [false, true] {
        parent_guard(arm, calls::Action.Parent);
        parent_guard(arm, calls::Action.PackedParent);
        var e = calls::Emitter { arm: arm, locals: 1 };
        for i in 6 { assert(calls::read(e, calls::Step { action: calls::Action.Field, out: 2, left: 1, right: i })); }
        for action in [calls::Action.Parent, calls::Action.Absent, calls::Action.DefaultParent, calls::Action.Dictionary, calls::Action.Length, calls::Action.Element, calls::Action.FunctionParent, calls::Action.Cell, calls::Action.Capture] {
            assert(calls::read(e, calls::Step { action: action, out: 2, left: 1, right: 0 }));
        }
        assert(e.exits.len > 0);
    }
    var code = source::Code {};
    var h = source::Heap { code: code };
    let limit: u32 = 4294967295;
    let raw = source::Node { kind: node_kind::Object, small: 64, shape_or_count: limit, value: source::number(-0.0), namespace_value: source::number(0.0 / 0.0) };
    let o = source::allocate(h, raw).id();
    let work = h.work;
    source::set_parent(h, o, source::object_link(limit));
    source::set_capacity(h, o, 255); assert(h.extras.len == 0);
    source::set_metadata(h, o, source::NodeLink.Symbol { row: limit });
    for capacity in [0, 255, 256, 16777215] {
        source::set_capacity(h, o, capacity);
        let n = h.nodes[o];
        assert(n.key_count() == 64 && n.shape_id() == limit && n.key_capacity(h.extras) == capacity);
        assert(n.proto(h.extras) == source::object(limit) && n.metadata(h.extras) == source::symbol_value(limit));
        assert(n.value.word == raw.value.word && n.namespace_value.word == raw.namespace_value.word);
    }
    for i in 10 { source::set_parent(h, o, source::object_link(i)); }
    assert(h.extras.len == 1 && h.work == work);
    let clone = source::allocate(h, h.nodes[o]).id();
    source::set_node(h, o, raw);
    assert(h.extras.len == 2 && h.nodes[o].implicit_parent() && h.nodes[clone].proto(h.extras) == source::object(9));
    let r = source::allocate(h, source::Node { kind: node_kind::KeyList, shape_or_count: limit }).id();
    for capacity in [255, 256, 65535, 65536, 4294967295] {
        source::set_capacity(h, r, capacity);
        assert(h.nodes[r].key_count() == limit && h.nodes[r].key_capacity(h.extras) == capacity && h.nodes[r].extended() == (capacity > 65535));
    }
    let before = h.extras.len;
    h.limits.nodes = h.nodes.len;
    assert(!source::allocate(h, h.nodes[clone]).is_object() && h.extras.len == before && h.fault == source::Fault.MemoryLimit);
}
// Exercise the encoding with synthetic bit patterns. Full-width IDs here
// are for storage checks only. The collector and images use real edges.
fn pairs() {
    var c = source::Code {};
    var h = source::Heap { code: c };
    let initial = retained(h);
    let fields = [source::number(-0.0), source::number(0.0 / 0.0), source::number(1.0 / 0.0), source::number(-12345.25)];
    var packed = 0;
    for symbol in [false, true] {
        for p in [0, 65535, 65536, 4294967295] {
            for m in [0, 65535, 65536, 4294967295] {
                let v = if symbol { source::symbol_value(m) } else { source::object(m) };
                let before = h.extras.len;
                let o = source::shaped_object(h, 1, fields, source::object_link(p), source::compact_link(v)).id();
                let n = h.nodes[o];
                let short = p <= 65535 && m <= 65535;
                assert(n.packed_pair() == short && n.extended() == !short && source::valid_storage(n, h.extras, o));
                assert(n.proto(h.extras) == source::object(p) && n.metadata(h.extras) == v);
                for f, i in fields { assert(source::inline_field(n, i).word == f.word); }
                if short { packed += 1; assert(h.extras.len == before && n.link == (p | (m << 16))); }
                else { assert(h.extras.len == before + 1 && n.link == before); }
            }
        }
    }
    assert(packed == 8 && h.nodes.len == 32 && h.extras.len == 24 && retained(h) - initial == 32 * 48 + 24 * 16);
    let row = source::Node { kind: node_kind::Object, flags: node_flag::Immutable | node_flag::NonExtensible };
    let o = source::allocate_meta(h, row, source::object_link(4294967295)).id();
    source::set_parent(h, o, source::NodeLink.Null);
    assert(h.nodes[o].metadata(h.extras) == source::object(4294967295) && h.nodes[o].proto(h.extras).is_null());
    source::set_metadata(h, o, source::NodeLink.Null);
    source::set_parent(h, o, source::object_link(4294967295));
    assert(h.nodes[o].metadata(h.extras).is_null() && h.nodes[o].proto(h.extras) == source::object(4294967295));
    source::set_parent(h, o, source::NodeLink.Empty);
    source::set_metadata(h, o, source::NodeLink.Symbol { row: 4294967295 });
    assert(h.nodes[o].implicit_parent() && h.nodes[o].metadata(h.extras) == source::symbol_value(4294967295));
    source::set_metadata(h, o, source::NodeLink.Symbol { row: 65535 });
    source::set_parent(h, o, source::object_link(65535));
    let clone = source::allocate(h, h.nodes[o]).id();
    assert(h.nodes[clone].packed_pair() && h.nodes[clone].link == 4294967295 && h.extras.len == 24);
    source::set_parent(h, o, source::NodeLink.Null);
    assert(h.nodes[o].metadata(h.extras) == source::symbol_value(65535) && h.nodes[o].proto(h.extras).is_null());
    source::set_parent(h, o, source::object_link(65535));
    source::make_records(h, o, 0, 7, 65535);
    assert(h.nodes[o].packed_pair() && h.nodes[o].key_count() == 7 && h.nodes[o].key_capacity(h.extras) == 65535);
    source::set_capacity(h, o, 65536);
    assert(h.nodes[o].extended() && h.nodes[o].key_capacity(h.extras) == 65536 && h.nodes[o].metadata(h.extras) == source::symbol_value(65535));
    source::set_node(h, o, h.nodes[clone]);
    assert(h.nodes[o].extended() && h.nodes[o].immutable() && h.nodes[o].non_extensible() && h.extras.len == 25);
    assert(source::plain_nodes([h.nodes[o]], h.extras) == source::plain_nodes([h.nodes[clone]], h.extras));
    source::set_metadata(h, clone, source::NodeLink.Undefined);
    assert(h.nodes[clone].proto(h.extras) == source::object(65535) && h.nodes[clone].metadata(h.extras).is_undefined());
    assert(h.nodes[o].metadata(h.extras) == source::symbol_value(65535));
}
fn names() {
    var code = source::Code {};
    var h = source::Heap { code: code };
    for early in [false, true] {
        let a = source::allocate(h, source::Node { kind: node_kind::Object }.with_parent(source::object_link(0)));
        let o = a.id();
        source::set_metadata(h, o, source::object_link(0));
        let index = source::key_named(h, "0");
        for i in 260 {
            if i == (if early { 0 } else { 64 }) {
                assert(source::define_own(h, o, index, source::number(1000), source::attrs_data()));
                if !early { assert(h.nodes[o].key_capacity(h.extras) == 61); }
            }
            let k = source::key_named(h, str("p", i));
            assert(source::define_own(h, o, k, source::number(i), source::attrs_data()));
            assert(h.nodes[o].key_count() == i + 1 && h.nodes[o].initialized() == (i >= 64));
        }
        for i in 260 { let k = source::key_named(h, str("p", i)); assert(source::find_own(h, o, k).value == source::number(i)); }
        let k = source::key_named(h, "p3"); assert(source::delete_own(h, o, k));
        assert(source::define_own(h, o, k, source::number(-1), source::attrs_data()));
        assert(source::find_own(h, o, k).index == 259 && h.nodes[o].indexed());
    }
    assert(h.extras.len == 0 && h.fault == source::Fault.None);
}
fn body(c: source::Code&) {
    c.functions.push(source::Function { start: 0, count: 2, constants: 0, children: 0, params: 0, locals: 0, captures: 0, strict: true });
    source::install_ops(c, [source::Op { code: opcode::Undefined, arg: 0, offset: 0, start: 0, end: 0, depth: 0 },
        source::Op { code: opcode::Return, arg: 0, offset: 1, start: 0, end: 0, depth: 1 }]);
    c.valid = true; c.cold.push(0);
}
fn collect_twice(sticky: bool) {
    var c = source::Code {}; body(c);
    var h = source::Heap { code: c }; assert(source::initialize(h));
    let entry = source::closure(h, 0, []);
    let fixed = source::allocate(h, source::Node { kind: node_kind::Object });
    let floor = source::tops(h); let start = h.extras.len;
    var sites: source::TemplateSite[>..] = [];
    var root = source::js_undefined();
    for pass in 2 {
        let dead = source::allocate(h, source::Node { kind: node_kind::Object });
        let sym = if pass == 0 { source::new_symbol(h, source::js_undefined(), false) } else { source::allocate(h, source::Node { kind: node_kind::Object }) };
        let parent = source::allocate(h, source::Node { kind: node_kind::Object });
        root = source::allocate(h, source::Node { kind: node_kind::Object });
        for v in [dead, root, fixed] {
            if sticky { source::set_capacity(h, v.id(), 256); source::set_capacity(h, v.id(), 0); }
            source::set_parent(h, v.id(), source::compact_link(parent));
            source::set_metadata(h, v.id(), source::compact_link(sym));
        }
        forks::collect(h, floor, entry, root, sites);
        assert(h.reclaims == pass + 1 && h.extras.len == start + (if sticky { 2 } else { 0 }) && root.id() == floor.nodes + 2);
        for v in [fixed, root] {
            let n = h.nodes[v.id()]; assert(source::valid_storage(n, h.extras, v.id()));
            assert(n.extended() == sticky && n.packed_pair() == !sticky);
            let expected = if pass == 0 { source::symbol_at(floor.nodes) } else { source::object(floor.nodes) };
            assert(n.proto(h.extras) == source::object(floor.nodes + 1) && n.metadata(h.extras) == expected);
        }
    }
}
fn main() {
    layout(); pairs(); plans(); print("layout passed");
    names(); print("named storage passed");
    collect_twice(false); collect_twice(true); weak_edges(false); weak_edges(true); print("collector passed");
    images(); print("images passed"); }
fn images() {
    var c = source::Code {}; body(c); c.cold.clear();
    var h = source::Heap { code: c }; assert(source::initialize(h));
    let entry = source::closure(h, 0, []);
    let a = source::sized_object(h, 260);
    let o = a.id();
    assert(h.nodes[o].key_capacity(h.extras) == 256 && h.nodes[o].extended());
    let m = source::form_collection(h, node_kind::Map, []);
    source::set_metadata(h, o, source::compact_link(m));
    source::set_parent(h, o, source::compact_link(entry));
    let count = h.extras.len;
    let short = source::allocate_meta(h, source::Node { kind: node_kind::Object }.with_parent(source::compact_link(entry)), source::compact_link(m)).id();
    assert(h.nodes[short].packed_pair() && h.extras.len == count);
    let roots = forks::bindings(entry, a);
    var ctl = snapshot::Control {};
    let base = snapshot::capture(h, roots, ctl); assert(ctl.error == snapshot::Error.None);
    assert(snapshot::footprint(base) == snapshot::heap_footprint(h, roots));
    let i = base.nodes[o].link;
    for mode in 13 {
        var bad = copy(base);
        match mode {
            0 => { bad.header.version -= 1; },
            1 => { bad.header.extras += 1; },
            2 => { bad.nodes[o].link = 4294967295; },
            3 => { bad.nodes[source::object_prototype_row()] = bad.nodes[o]; },
            4 => { bad.extras[i].owner = 0; },
            5 => { bad.extras[i].capacity = 16777216; },
            6 => { bad.extras[i].parent = o; },
            7 => { bad.nodes[o].tail |= node_flag::Immutable; },
            8 => { bad.nodes[short].flags = parent_bits::Extended | meta_bits::Null; },
            9 => { bad.nodes[short].flags = parent_bits::Object | meta_bits::Object; },
            10 => { bad.nodes[short].link |= 65535; },
            11 => { bad.nodes[short].link |= 0xffff0000; },
            _ => { bad.nodes[o].tail = parent_bits::Extended | meta_bits::Object; },
        }
        var reject = snapshot::Control {}; assert(!snapshot::validate(bad, reject));
    }
    var packed: u8[>..] = []; services::encode(base, c.heights, packed);
    {
        var installed = source::Code {}; var target = source::Heap { code: installed };
        var b: snapshot::Binding[>..] = [];
        assert(services::install(packed, installed, target, b));
        assert(target.nodes[short].packed_pair() && target.nodes[short].proto(target.extras) == entry && target.nodes[short].metadata(target.extras) == m);
        assert(target.extras == h.extras && target.nodes[o].metadata(target.extras) == m);
    }
    // A changed extension can leave its owning row byte-for-byte identical.
    source::set_parent(h, o, source::compact_link(source::object(source::object_prototype_row())));
    let only = snapshot::capture(h, roots, ctl); assert(ctl.error == snapshot::Error.None);
    let edge, fits = snapshot::delta(only, base); assert(fits && edge.nodes.len == 0);
    assert(snapshot::rebase(edge, base).extras == only.extras);
    var wrong = copy(edge); wrong.above.extras[i].owner = 0;
    assert(snapshot::rebase(wrong, base).header.version == 0);
    source::set_parent(h, o, source::NodeLink.Null);
    source::set_parent(h, short, source::object_link(source::object_prototype_row()));
    let next = source::allocate(h, h.nodes[o]);
    source::set_parent(h, next.id(), source::compact_link(entry));
    // Give the added owner its own run.
    h.nodes[next.id()].keys = source::add_values(h, [], 256) as u32;
    let changed = snapshot::capture(h, roots, ctl); assert(ctl.error == snapshot::Error.None);
    let service: i64[2] = [o, short];
    assert(snapshot::over_image(changed, base, service) && !snapshot::over_image(changed, base, []));
    let d, ok = snapshot::delta(changed, base); assert(ok);
    let rebuilt = snapshot::rebase(d, base); assert(rebuilt.extras == changed.extras && snapshot::validate(rebuilt, ctl));
    var other = source::Code {}; var receiver = source::Heap { code: other };
    var bindings: snapshot::Binding[>..] = [];
    assert(snapshot::restore(base, other, receiver, bindings, 1001, ctl));
    assert(d.nodes.len == 2 && d.node_rows[1] == short && d.nodes[1].packed_pair());
    for mode in 8 {
        var bad = copy(d);
        if mode == 0 { bad.nodes[0].link = 4294967295; }
        else if mode == 1 { bad.node_rows[0] = 4294967295; }
        else if mode == 2 { bad.above.extras[i].owner = 0; }
        else if mode == 3 { bad.above.extras[i].capacity = 16777215; }
        else if mode == 4 { bad.above.extras[i].meta = 4294967295; }
        else if mode == 5 { bad.nodes[1].link |= 65535; }
        else if mode == 6 { bad.nodes[1].link |= 0xffff0000; }
        else { bad.nodes[0].tail |= meta_bits::Symbol; bad.above.extras[i].meta = 0; }
        var reject = snapshot::Control {};
        assert(!snapshot::install_definition(bad, base, other, receiver, bindings, 1002, reject));
        assert(snapshot::pristine(base, 1001, other, receiver, bindings));
    }
    assert(snapshot::install_definition(d, base, other, receiver, bindings, 1002, ctl));
    assert(snapshot::pristine(changed, 1002, other, receiver, bindings));
    assert(snapshot::truncate(base, service, 1003, other, receiver, bindings));
    assert(snapshot::pristine(base, 1003, other, receiver, bindings));
    assert(snapshot::extend(changed, base, service, other, receiver, bindings, 1004, ctl));
    assert(snapshot::pristine(changed, 1004, other, receiver, bindings));
    var sites: source::TemplateSite[>..] = []; var lex = a;
    var wire:  u8[>..]                   = [];
    c.cold.push(0); other.cold.push(0);
    let sym = source::new_symbol(h, source::js_undefined(), false);
    let brand = source::allocate_meta(h, source::Node { kind: node_kind::Object }.with_parent(source::compact_link(entry)), source::compact_link(sym)).id();
    assert(h.nodes[brand].packed_pair() && h.extras.len == count + 1);
    assert(forks::encode(h, entry, lex, sites, base.header.ends, 8388608, 8388608, wire));
    source::set_metadata(receiver, o, source::NodeLink.Undefined);
    source::set_metadata(receiver, short, source::NodeLink.Undefined);
    assert(forks::install(wire, other, receiver, entry, lex, sites, base.header.ends, 8388608));
    assert(receiver.nodes[brand].packed_pair() && receiver.nodes[brand].proto(receiver.extras) == entry && receiver.nodes[brand].metadata(receiver.extras) == sym);
    assert(receiver.nodes[short].packed_pair() && receiver.nodes[short].metadata(receiver.extras) == m && receiver.nodes[short].proto(receiver.extras) == source::object(source::object_prototype_row()));
    assert(receiver.extras == h.extras && receiver.nodes[o].metadata(receiver.extras) == m);
}

// Detaching the mapped cell discovers the otherwise weak key. Only
// that key may keep its value. The value's parent points back to the
// key and its metadata points to a compiler token. An unreachable cycle releases its token.
fn weak_edges(sticky: bool) {
    var c = source::Code {}; body(c);
    var h = source::Heap { code: c }; assert(source::initialize(h));
    let entry = source::closure(h, 0, []);
    let map = source::new_collection(h, collection::WeakMap, source::object(source::weak_map_prototype_row()));
    let floor = source::tops(h); let start = h.extras.len;
    var sites: source::TemplateSite[>..] = [];
    var cell = source::js_undefined();
    for id in [71, 72] {
        let key = source::allocate(h, source::Node { kind: node_kind::Object });
        let token = source::allocate(h, source::Node { kind: node_kind::JsSymbol, function: id as u32 });
        h.tokens.push(token.id());
        let value = source::allocate_meta(h, source::Node { kind: node_kind::Object }.with_parent(source::compact_link(key)), source::compact_link(source::symbol_at(token.id())));
        if sticky { source::set_capacity(h, value.id(), 256); source::set_capacity(h, value.id(), 0); }
        assert(source::put_entry(h, map.id(), key, value));
        if id == 72 {
            var params: source::Value[1] = [key];
            assert(source::new_mapped_arguments(h, [key], entry, params[..]).is_object());
            cell = params[0];
        }
    }
    forks::collect(h, floor, entry, cell, sites);
    let binding = h.nodes[cell.id()]; let n = h.nodes[map.id()];
    assert(binding.kind == node_kind::Binding && source::collection_size(n) == 1);
    assert(source::find_entry(h, map.id(), binding.value, source::entry_hash(h, binding.value)) == 0);
    let value = h.nodes[h.values[n.start + 1].id()];
    assert(value.proto(h.extras) == binding.value && value.metadata(h.extras) == source::symbol_at(h.tokens[0]));
    assert(h.released.len == 1 && h.released[0] == 71 && value.packed_pair() == !sticky && h.extras.len == start + (if sticky { 1 } else { 0 }));
    cell = source::js_undefined();
    forks::collect(h, floor, entry, cell, sites);
    assert(h.tokens.len == 0 && h.released.len == 2 && h.released[1] == 72 && h.extras.len == start);
}

fn plans() {
    var c = source::Code {}; var h = source::Heap { code: c };
    h.shape_sites_cache.resize(source::shape_sites, source::ShapeSite {});
    h.dictionary_sites.resize(source::shape_sites, 0);
    let p = source::allocate(h, source::Node { kind: node_kind::Object }.with_parent(source::NodeLink.Null));
    let v = source::allocate(h, source::Node { kind: node_kind::Object }.with_parent(source::compact_link(p)));
    let key = source::key_named(h, "k");
    assert(source::define_own(h, p.id(), key, source::number(7), source::attrs_data()));
    var first = calls::Plan {}; let receiver = calls::input(first, v);
    assert(calls::field(first, h, receiver, key, -1) >= 0 && first.code[0].action == calls::Action.Parent);
    let before = h.work;
    source::set_metadata(h, v.id(), source::object_link(0));
    assert(h.work == before && h.nodes[v.id()].packed_pair() && h.extras.len == 0 && source::parent_tag(h, h.nodes[v.id()]) == p.id());
    for meta in [source::object_link(1), source::compact_link(source::symbol_value(65535))] {
        source::set_metadata(h, v.id(), meta);
        var packed = calls::Plan {}; let second = calls::input(packed, v);
        let result = calls::field(packed, h, second, key, -1);
        assert(result >= 0 && packed.code[0].action == calls::Action.PackedParent && packed.rows[result].value == source::number(7));
    }
    let clone = source::allocate(h, h.nodes[v.id()]);
    source::set_capacity(h, clone.id(), 256); source::set_capacity(h, clone.id(), 0);
    var slow = calls::Plan {}; let probe = calls::input(slow, clone);
    assert(h.nodes[clone.id()].extended() && calls::field(slow, h, probe, key, -1) < 0);
    assert(source::define_own(h, v.id(), key, source::number(8), source::attrs_data()));
    var own = calls::Plan {}; let third = calls::input(own, v);
    assert(calls::field(own, h, third, key, -1) >= 0 && own.code[0].action == calls::Action.Field);
    source::set_capacity(h, v.id(), 256); source::set_capacity(h, v.id(), 0);
    assert(h.nodes[v.id()].extended() && source::parent_tag(h, h.nodes[v.id()]) == p.id());
    var sticky = calls::Plan {}; let next = calls::input(sticky, v);
    assert(calls::field(sticky, h, next, key, -1) >= 0 && sticky.code[0].action == calls::Action.Field);
    let pair = source::add_accessor(h, source::Pair { get: p });
    assert(source::define_own(h, v.id(), key, source::accessor_value(pair), source::attrs_data(), half::Complete));
    var getter = calls::Plan {}; let last = calls::input(getter, v);
    assert(calls::field(getter, h, last, key, -1) < 0);
}
