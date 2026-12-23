import std;
import .collection_direct_tests;
import .collections;

// At capacity four these keys all start at slot seven. Probe across the
// wrap and a tombstone, then compact in place and grow with the same keys.
fn probe_script() {
    let script = """
        const m = new Map([[7, 1], [14, 2], [17, 3]]), t = new Set([7, 14, 17]);
        m.delete(7); t.delete(7);
        m.set(14, 4).set(19, 5); t.add(14).add(19);
        m.delete(17); t.delete(17);
        for (const k of [34, 47, 71]) { m.set(k, k); t.add(k); }
        if ([...m.keys()].join(',') !== '14,19,34,47,71' || [...t].join(',') !== '14,19,34,47,71')
          throw 'probe order';
        for (const [k, v] of m) if (!t.has(k) || m.get(k) !== v) throw 'reindex';
        if (m.get(14) !== 4 || t.has(7) || m.has(17)) throw 'tombstone';

        m.clear();
        const a = Symbol('x'), b = Symbol('x'), o = {}, other = {};
        const big = 100000000000000000000001n;
        const keys = [-0, NaN, Infinity, -Infinity, null, undefined, true, false, o, other, a, b,
                      'ab', '\u03b1b', 1n, 1, '1', big];
        for (let i = 0; i < keys.length; i++) m.set(keys[i], i);
        for (let i = 0; i < keys.length; i++) if (m.get(keys[i]) !== i) throw 'key identity';
        if (!Object.is([...m.keys()][0], 0) || m.get(0) !== 0 || !m.has(0 / 0)) throw 'number';
        const suffix = 'b';
        m.set('a' + suffix, 30).set('\u03b1' + suffix, 31).set(100000000000000000000002n - 1n, 32);
        if (m.size !== keys.length || m.get('ab') !== 30 || m.get('\u03b1b') !== 31 ||
            m.get(big) !== 32) throw 'value equality';

        const wm = new WeakMap(), ws = new WeakSet(), reg = Symbol.for('x');
        wm.set(a, 1).set(o, 2).set(Symbol.iterator, 3); ws.add(a).add(o).add(Symbol.iterator);
        if (wm.get(a) !== 1 || wm.get(o) !== 2 || wm.get(Symbol.iterator) !== 3 || ws.has(b) ||
            !ws.has(a) || !ws.has(o) || !ws.has(Symbol.iterator) || wm.has(reg)) throw 'weak';
        let refused = false;
        try { ws.add(reg); } catch (e) { refused = e instanceof TypeError; }
        refused && wm.delete(a) && !wm.has(a) && ws.delete(o) && !ws.has(o) ? 1 : 0;
        """;
    for metered in [true, false] { assert(run_script(script, metered) == 1); }
}

fn probe_array_keys() {
    let script = """
        const obj = {}, sym = Symbol(), tail = 'b';
        const keys = ['ab', '\u03b1b', obj, sym, NaN, -0, 9n, '9', 9,
                      'a' + tail, '\u03b1' + tail, obj, sym, 0 / 0, 0, 10n - 1n];
        const pairs = keys.map((key, i) => [key, i]);
        const m = new Map(pairs), s = new Set(keys);
        if (s.size !== 9 || m.size !== 9 || [...m.values()].join() !== '9,10,11,12,13,14,15,7,8')
          throw 'duplicate or order';
        let i = 0;
        for (const k of s) {
          if (!Object.is(k, [...m.keys()][i++]) || !m.has(k)) throw 'key';
        }
        if (!Object.is([...s][5], 0)) throw 'minus zero';
        pairs[9][1] = 90;
        keys[9] = 'new';
        const later = new Map(pairs), again = new Set(keys);
        for (let j = 0; j < 20; j++) { m.set(j, j); s.add(j); }
        later !== m && later.get('ab') === 90 && m.get('ab') === 9 &&
          again !== s && again.has('new') && !s.has('new') && s.has(sym) && m.get(obj) === 11 ? 1 : 0;
        """;
    for metered in [true, false] { assert(run_script(script, metered) == 1); }
}

// Stop after an equal string in a different row. A stale third key
// faults before charging, a live third key would exceed the work limit.
fn probe_fill_faults(stale: bool) {
    var code = source::Code {};
    var h = source::Heap { code: code };
    let a = source::text(h, "ab"); let b = source::text(h, "ab");
    assert(a.word != b.word);
    let last = if stale { source::string_value(h.strings.len) } else { a };
    let start = source::add_values(h, [a, b, last]);
    let s = source::new_collection(h, collection::Set, source::js_hole());
    h.limits.work = h.work + 16 + 6;
    source::fill_presized_array(h, s.id(), start, 3, false, 4, 2);
    assert(h.fault == (if stale { source::Fault.StaleID } else { source::Fault.WorkLimit }));
    assert(h.work == h.limits.work);
    let n = source::node(h, s.id());
    assert(n.function == 1 && n.value.num() == 1 && n.namespace_value.num() == 1);
    assert(source::slot(h, n.start).word == a.word);
}

fn probe_keyword(h: source::Heap&, fresh: bool) -> source::Value {
    return source::allocate(h, source::Node { kind: node_kind::Keyword, flags: if fresh { node_flag::Initialized } else { 0 }, value: source::text(h, "k"), namespace_value: source::text(h, "ns") });
}

fn probe_keys(h: source::Heap&) {
    let m = source::new_collection(h, collection::Map, source::object(source::map_prototype_row()));
    let a = probe_keyword(h, false); let b = probe_keyword(h, false);
    let fresh = probe_keyword(h, true); let other = probe_keyword(h, true);
    let neg = source::Value { word: 0x8000000000000000 };
    let nan1 = source::Value { word: 0x7ff8000000000001 };
    let nan2 = source::Value { word: 0x7ff8000000000002 };
    let stored = [neg, nan1, a, fresh, other];
    let queries = [neg, nan2, b, fresh, other];
    let s = source::new_collection(h, collection::Set, source::object(source::set_prototype_row()));
    let start = source::add_values(h, stored);
    assert(source::add_values(h, queries) == start + stored.len);
    source::fill_presized_array(h, s.id(), start, 10, false, 16, 2);
    assert(source::collection_size(source::node(h, s.id())) == stored.len);
    for k, i in queries { assert(source::find_entry(h, s.id(), k, source::entry_hash(h, k)) == i); }
    for k, i in stored { assert(source::put_entry(h, m.id(), k, source::number(i))); }
    assert(source::slot(h, source::node(h, m.id()).start) == source::number(0));
    for k, i in queries {
        assert(source::find_entry(h, m.id(), k, source::entry_hash(h, k)) == i);
        assert(source::put_entry(h, m.id(), k, source::number(i + 10)));
    }
    assert(source::collection_size(source::node(h, m.id())) == stored.len);
    source::remove_entry(h, m.id(), 0);
    // Hash zero probes the deleted zero's slot.
    for marker in [source::js_hole(), source::accessor_value(0)] {
        assert(!source::same_entry_key(h, marker, marker));
        assert(source::find_entry(h, m.id(), marker, 0) == -1);
    }
    var c = snapshot::Control {};
    let snap = snapshot::capture(h, [], c);
    assert(c.error == snapshot::Error.None && snapshot::validate(snap, c));
}

fn probe_limits(h: source::Heap&) {
    let m = source::new_collection(h, collection::Map, source::object(source::map_prototype_row()));
    let key = source::text(h, "cost");
    var job = source::Job { heap: h };
    for method in [source::Builtin.MapPrototypeGet, source::Builtin.MapPrototypeHas, source::Builtin.MapPrototypeDelete, source::Builtin.MapPrototypeSet] {
        let before = h.work;
        h.limits.work = before + 4;
        source::collection_builtin(job, method, m, [key, key]);
        assert(h.fault == source::Fault.WorkLimit && h.work == before && source::node(h, m.id()).count == 0);
        h.fault = source::Fault.None;
    }
    h.limits.work = unbounded;
    for i in 4 { assert(source::put_entry(h, m.id(), source::number(i), key)); }
    h.limits.values = h.values.len - h.image.values;
    assert(!source::put_entry(h, m.id(), key, key) && h.fault == source::Fault.MemoryLimit);
    h.fault = source::Fault.None;
    for i in 4 { assert(source::find_entry(h, m.id(), source::number(i), source::entry_hash(h, source::number(i))) == i); }

    job.owned_nodes = h.nodes.len;
    let zero = source::number(0);
    assert(source::collection_builtin(job, source::Builtin.MapPrototypeGet, m, [zero]) == key);
    assert(source::collection_builtin(job, source::Builtin.MapPrototypeDelete, m, [key]) == source::boolean(false));
    assert(h.fault == source::Fault.None);
    for method in [source::Builtin.MapPrototypeSet, source::Builtin.MapPrototypeDelete] {
        source::collection_builtin(job, method, m, [zero, zero]);
        assert(h.fault == source::Fault.NativeBoundary);
        h.fault = source::Fault.None;
    }
    assert(source::collection_builtin(job, source::Builtin.MapPrototypeGet, m, [zero]) == key);

    let t = source::new_collection(h, collection::Set, source::object(source::set_prototype_row()));
    h.limits.values += 64;
    assert(source::put_entry(h, t.id(), key, key));
    source::node_mut(h, t.id()).namespace_value = source::number(source::collection_position_limit());
    assert(source::put_entry(h, t.id(), key, key));
    assert(!source::put_entry(h, t.id(), m, key) && h.fault == source::Fault.WorkLimit);
    assert(source::collection_size(source::node(h, t.id())) == 1);
}

fn main() {
    for p in [0, 1, 2, 3, 7, 8, 255, 256, 65535, 65536, 536870911] {
        assert(source::index_pos(source::number(p)) == p);
    }
    assert(source::index_pos(source::Value { word: 0x8000000000000000 }) == 0);
    probe_script();
    probe_array_keys();
    probe_fill_faults(false);
    probe_fill_faults(true);
    var bytes: u8[>..] = []; compile_js("0;", bytes);
    var code = source::Code {}; assert(source::load_bytes(code, bytes));
    var h = source::Heap { code: code }; assert(source::initialize(h));
    probe_keys(h);
    probe_limits(h);
    print("Collection probes passed");
}
