import std;
import .application;
import .application_fork;
import .session_common;
import .service_image;
import .snapshot;
import .source_vm;
import .numeric_loop;
import .property_cache;
import .compiler_intrinsics;
import .reclaim;
import .export_schema;
import .vm;

let spare = 1048576;
// A rejected recording leaves a live prefix. Both an immediate retry and
// the first attempt after invalidation must start from the same empty state.
fn loop_scratch() {
    var code = source::Code {};
    code.ins.append([source::Ins.Load { slot: 0 }, source::Ins.Unary { op: opcode::Inc },
        source::Ins.Store { slot: 0 }, source::Ins.Jump { to: 0 }]);
    let f = source::Function { start: 0, count: 4, constants: 0, children: 0, params: 1, locals: 1, captures: 0, strict: true };
    var h = source::Heap { code: code };
    var job = source::Job { heap: h };
    job.locals.push(source::number(7));
    var loops = source::LoopCache {};
    var other = source::LoopCache {};
    source::prepare_loop(other);
    other.scratch[0].trace.steps = 23;
    for cold in [false, true] {
        source::prepare_loop(loops);
        code.ins[2] = source::Ins.Return;
        let failed .= loops.scratch[0];
        assert(!source::record_loop(failed.trace, failed.recorder, job, 0, f, 0));
        assert(failed.trace.reads.len == 1 && failed.recorder.types.len == 2);
        if cold {
            source::invalidate_loops(loops);
            assert(loops.scratch.len == 0);
        }
        source::prepare_loop(loops);
        code.ins[2] = source::Ins.Store { slot: 0 };
        let next .= loops.scratch[0];
        assert(source::record_loop(next.trace, next.recorder, job, 0, f, 0));
        let t .= next.trace;
        assert(t.steps == 4 && t.reads.len == 1 && t.writes.len == 1 && t.cycles.len == 1);
        assert(t.code.len == 1 && t.regs.len == 2 && t.regs[1] == 8);
        assert(t.output == -1 && t.append_if == -1 && t.output_index == -1);
        assert(next.recorder.slots.len == 1 && next.recorder.types.len == 2 && next.recorder.stack.len == 0);
        let ran, cost = source::run_numeric_loop(t, job, 1024, 1024);
        assert(ran == 1024 && cost == 0 && job.locals[0] == source::number(263));
        job.locals[0] = source::number(7);
        assert(other.scratch[0].trace.steps == 23);
    }
}
fn cold(h: const source::Heap&) {
    assert(h.resolution.completed_epoch == 0 && h.resolution.completed_end == 0);
    assert(h.proto_watch.len == 0 && h.resolution.watch_words == 0 && h.field_cache.len == 0);
    assert(h.proto_sites.len == 0 && h.method_sites.len == 0 && h.root_sites.len == 0 && h.lexical_misses.len == 0);
    assert(h.shape_sites_cache.len == 0 && h.dictionary_sites.len == 0 && h.transition_cache.len == 0 && h.initializers.len == 0);
    assert(h.name_sites.len == 0 && h.demand_sites.len == 0 && h.pattern_cache.len == 0 && h.pattern_chars.len == 0);
    assert(h.resolution.proto_epoch == 1 && h.resolution.cache_epoch == 1 && h.resolution.root_epoch == 1);
    assert(h.resolution.spread_epoch_both == 0 && h.resolution.spread_epoch_iter == 0 && h.resolution.root_view.shape == 0);
    assert(h.resolution.names_watch == -1 && h.resolution.external_watch == -1 && h.resolution.demand_watch == -1);
}
fn admission(h: source::Heap&) {
    let before = retained(h);
    application::enable_caches(h, spare - 1);
    cold(h);
    let a = source::Node { kind: node_kind::Array };
    let array = source::allocate(h, a);
    let key = source::key_named(h, "length");
    let bytes = retained(h);
    for _ in 2 {
        let work = h.work;
        assert(source::read_field(h, 7, array, key) == source::number(0));
        assert(h.work == work + 6 && retained(h) == bytes);
    }
    cold(h);
    application::enable_caches(h, spare);
    let fixed = retained(h) - bytes;
    let last = 64 * h.resolution.watch_words - 1;
    assert(last >= 0 && !source::watch_proto(h, -1) && source::watch_proto(h, last));
    assert(!source::watch_proto(h, last + 1) && retained(h) - bytes <= spare);
    print("fixed=", fixed, " watch=", bytes_of(h.proto_watch).len, " last=", last);
    source::clear_lookup_indexes(h);
    assert(retained(h) == bytes && bytes > before);
    let nodes = h.limits.nodes;
    h.limits.nodes = 8388608;
    application::enable_caches(h, spare);
    cold(h);
    application::enable_caches(h, 2 * spare);
    assert(source::watch_proto(h, 8388607) && !source::watch_proto(h, 8388608));
    assert(retained(h) - bytes == fixed + spare);
    source::clear_lookup_indexes(h);
    h.limits.nodes = nodes;
}
fn wrapping(h: source::Heap&, value: i64) {
    application::enable_caches(h, spare);
    let p = source::allocate(h, source::Node { kind: node_kind::Object });
    let o = source::allocate(h, source::Node { kind: node_kind::Object }.with_parent(source::compact_link(p)));
    assert(source::install_field(h, p, "alpha", source::number(value)));
    let k = source::key_named(h, "alpha");
    assert(source::read_field(h, 12, o, k) == source::number(value));
    assert(h.resolution.proto_epoch == 1 && h.proto_watch.len != 0);
    h.resolution.spread_epoch_both = 1; h.resolution.spread_epoch_iter = 1;
    h.method_sites[0].epoch = 1; h.root_sites[0].epoch = 1; h.proto_sites[0].epoch = 1;
    h.resolution.proto_epoch = 4294967295; h.resolution.root_epoch = 4294967295;
    assert(source::put(h, p, k, source::number(value + 1)));
    assert(h.resolution.proto_epoch == 1 && h.resolution.root_epoch == 1 && h.resolution.spread_epoch_both == 0 && h.resolution.spread_epoch_iter == 0);
    assert(h.method_sites[0].epoch == 0 && h.root_sites[0].epoch == 0 && h.proto_sites[0].epoch == 0);
    assert(source::read_field(h, 12, o, k) == source::number(value + 1));
    print("realm=", h.identity, " after wrap=", value + 1);
}
fn relocate(h: source::Heap&) {
    var job = source::Job { heap: h };
    assert(source::start(job, source::closure(h, 0, []), []));
    let gone = source::allocate(h, source::Node { kind: node_kind::Object });
    let live = source::allocate(h, source::Node { kind: node_kind::Object });
    job.result = live;
    h.resolution.cache_epoch = 4294967295;
    h.lexical_misses[0].epoch = 1; h.proto_sites[0].epoch = 1;
    h.root_sites[0] = source::RootSite { epoch: h.resolution.root_epoch, value: gone };
    h.method_sites[0] = source::MethodSite { epoch: h.resolution.proto_epoch, result: gone };
    assert(source::watch_collection(h, h.resolution.names_watch, gone.id()));
    h.resolution.root_view.shape = 2; h.dictionary_sites[0] = 7;
    let work = h.work;
    // Keep a borrowed row and the registered job live across the trim.
    // The collection below must still move the result and clear the sites.
    let charge = table_bytes(h.code, h);
    let row .= source::node(h, live.id());
    var trimmed = false;
    application::trim_setup_once(trimmed, charge, spare, charge + 2 * spare - 1);
    assert(!trimmed);
    application::trim_setup_once(trimmed, charge, spare, charge + 2 * spare);
    assert(trimmed && row.kind == node_kind::Object && job.result == live);
    assert(table_bytes(h.code, h) == charge && h.root_sites[0].value == gone);
    source::reclaim(job);
    assert(job.result == gone && h.nodes.len == live.id() && h.work == work);
    assert(h.proto_watch.len == 0 && h.resolution.root_view.shape == 0 && h.resolution.names_watch == -1 && h.dictionary_sites[0] == 0);
    assert(h.resolution.cache_epoch == 1 && h.lexical_misses[0].epoch == 0 && h.proto_sites[0].epoch == 0);
    assert(h.method_sites[0].epoch != h.resolution.proto_epoch && h.root_sites[0].epoch != h.resolution.root_epoch);
    for site in h.field_cache { assert(site.mode == field_mode::None); }
    assert(source::retire(job));
    print("relocated ", live.id(), " to ", gone.id());
}
fn images(code: source::Code&) {
    var h = source::Heap { code: code, limits: application::limits(67108864, 1048576) };
    var bindings: snapshot::Binding[>..] = [];
    assert(source::initialize(h));
    var ctl = snapshot::Control {};
    let base = snapshot::capture(h, bindings, ctl);
    assert(ctl.error == snapshot::Error.None);
    var packed: u8[>..] = [];
    services::encode(base, code.heights, packed);
    let initial = table_bytes(code, h);
    admission(h); wrapping(h, 11); relocate(h);
    assert(snapshot::reset(code, h, bindings));
    cold(h); assert(table_bytes(code, h) == 0);
    application::enable_caches(h, spare); cold(h);
    assert(snapshot::restore(base, code, h, bindings, source::reserve_identity(), ctl));
    cold(h); assert(table_bytes(code, h) == initial);
    wrapping(h, 99);
    assert(snapshot::truncate(base, [], source::reserve_identity(), code, h, bindings));
    assert(snapshot::pristine(base, h.identity, code, h, bindings));
    cold(h);
    application::enable_caches(h, spare);
    assert(snapshot::extend(base, base, [], code, h, bindings, source::reserve_identity(), ctl));
    cold(h);
    let delta, ok = snapshot::delta(base, base);
    application::enable_caches(h, spare);
    assert(ok && snapshot::install_definition(delta, base, code, h, bindings, source::reserve_identity(), ctl));
    cold(h);
    assert(snapshot::reset(code, h, bindings));
    assert(services::install(packed, code, h, bindings));
    cold(h); assert(code.cold.len != 0);
    application::enable_caches(h, spare);
    assert(snapshot::reset(code, h, bindings));
    cold(h); assert(table_bytes(code, h) == 0);
    assert(snapshot::restore(base, code, h, bindings, source::reserve_identity(), ctl));
    cold(h); assert(table_bytes(code, h) == initial);
    print("snapshot and service image reset passed");
}
fn compiler_guards(code: source::Code&) {
    var h = source::Heap { code: code, limits: application::limits(67108864, 1048576) };
    assert(source::initialize(h));
    application::enable_caches(h, spare);
    var j = source::Job { heap: h };
    // The native and numeric plans include the cold key probes. A field
    // hit must still charge them and fetch the current length.
    let a = source::allocate(h, source::Node { kind: node_kind::Array });
    let length = source::key_named(h, "length");
    let f = source::closure(h, 0, []);
    let call_key = source::key_named(h, "call");
    assert(source::lazy_function(h, f.id()));
    assert(source::read_field(h, 20, f, call_key).is_object());
    assert(source::read_field(h, 21, a, length) == source::number(0));
    assert(source::set_element(h, a, 0, source::number(3)));
    let before = h.work;
    assert(source::read_field(h, 20, f, call_key).is_object() && h.work == before + 4);
    assert(source::read_field(h, 21, a, length) == source::number(1) && h.work == before + 10);

    let key = source::key_named(h, "cljs$proof");
    let n = source::number(5);
    assert(source::primitive_lacks(h, n, key));
    assert(source::data_slot(h, source::primitive_prototype(n), key).is_hole());
    let arr = source::allocate(h, source::Node { kind: node_kind::Array });
    let child = source::allocate(h, source::Node { kind: node_kind::Object }.with_parent(source::compact_link(arr)));
    assert(source::data_slot(h, child, key).is_undefined());
    assert(!source::absent_or_null(h, child, key));

    let name = source::key_named(h, "Array");
    h.intrinsic_keys.registry.array = name;
    let binding = source::allocate(h, source::Node { kind: node_kind::Binding });
    source::declare_lexical(j, key, binding, true);
    assert(!source::lexical_entry(j, name).found);
    let receiver = source::allocate(h, source::Node { kind: node_kind::Object });
    let desc = source::allocate(h, source::Node { kind: node_kind::Object });
    let parent = source::parent_tag(h, source::node(h, receiver.id()));
    let slot = source::method_index(method_op::Builtin, desc.id(), 1, 0, parent);
    h.method_sites[slot] = source::MethodSite { result: source::js_undefined(), epoch: h.resolution.proto_epoch,
        key: desc.id(), parent: parent, arity: 1, op: method_op::Builtin, kind: node_kind::Object, flags: 2 };
    let call = [receiver, desc, source::number(1)];
    assert(source::known_method(j, source::Intrinsic.Builtin, call).is_undefined());
    // Independent lexical records can have the same number of declarations.
    assert(source::read_global(j, 37, name).is_object());
    var sibling = source::Job { heap: h };
    source::declare_lexical(sibling, name, binding, true);
    assert(source::read_global(sibling, 37, name).is_hole());
    let other = source::allocate(h, source::Node { kind: node_kind::Binding });
    source::declare_lexical(j, name, other, true);
    assert(source::lexical_entry(j, name).found);
    assert(source::known_method(j, source::Intrinsic.Builtin, call).is_hole());
    assert(h.fault == source::Fault.None);
    print("wrapper, mixed chain and lexical override passed");
}
fn budget(code: source::Code&, limit: i64, complete: bool) -> i64 {
    var h = source::Heap { code: code, limits: application::limits(67108864, 1048576) };
    assert(source::initialize(h));
    application::enable_caches(h, spare);
    var job = source::Job { heap: h, inline_calls: true };
    assert(source::start(job, source::closure(h, 0, []), []));
    h.work = 0; h.limits.work = limit;
    var loops = source::LoopCache {}; var backend = source::Portable {};
    let outcome = source::run_application(job, 512, loops, backend);
    cold(h);
    assert(h.work <= limit);
    if complete { assert(outcome == tiny::Outcome.Complete && job.result == source::number(42)); }
    else { assert(outcome == tiny::Outcome.Failed && job.fault == source::Fault.WorkLimit); }
    assert(source::retire(job));
    return h.work;
}
// Restore over a dirty receiver with identical row numbers but a different
// cached result. Its bootstrap bindings stay local and its plans start cold.
fn fork_cache(code: source::Code&) {
    let limit = 67108864;
    var h = source::Heap { code: code, limits: application::limits(limit, spare) };
    assert(source::initialize(h));
    let entry = source::closure(h, 0, []);
    var lex = source::js_undefined();
    var sites: source::TemplateSite[>..] = [];
    let roots = forks::bindings(entry, lex);
    let base = snapshot::heap_ends(h, roots);
    let floor = source::tops(h);
    h.intrinsics.resize(h.nodes.len, source::Intrinsic.None);
    h.intrinsic_keys.table = h.global;
    application::enable_caches(h, spare);
    let p = source::allocate(h, source::Node { kind: node_kind::Object });
    let o = source::allocate(h, source::Node { kind: node_kind::Object }.with_parent(source::compact_link(p)));
    assert(source::install_field(h, p, "alpha", source::number(41)));
    assert(source::install_field(h, h.global, "child", o));
    assert(source::read_field(h, 12, o, source::key_named(h, "alpha")) == source::number(41));
    h.resolution.proto_epoch = 4294967295; h.resolution.cache_epoch = 4294967295;
    h.resolution.root_epoch = 4294967295;
    forks::collect(h, floor, entry, lex, sites);
    assert(h.resolution.proto_epoch == 1 && h.resolution.cache_epoch == 1 && h.resolution.root_epoch == 1);
    var image: u8[>..] = [];
    assert(forks::encode(h, entry, lex, sites, base, limit, limit, image));
    let child = source::get(h, h.global, source::key_named(h, "child"));
    let parent = source::node(h, child.id()).proto(h.extras);
    let key = source::key_named(h, "alpha");
    assert(source::put(h, parent, key, source::number(77)));
    assert(source::read_field(h, 12, child, key) == source::number(77));
    assert(h.proto_watch.len > 0);
    let prior = h.identity;
    var loops = source::LoopCache { realm: prior, reclaims: h.reclaims, native_page: 3, active: true, inline_ready: true };
    loops.entries[0] = 0; loops.scratch.push(source::LoopScratch {});
    source::reset_loops(loops);
    assert(loops.realm == -1 && loops.entries[0] == -1 && loops.scratch.len == 0);
    assert(!loops.inline_ready && !loops.active && loops.native_page == -1);
    h.resolution.completed_epoch = 1;
    h.name_sites[0].done = source::CompletedDemandSite { epoch: 1, gate: child.id() };
    h.name_sites[0].method = source::CompletedMethod { epoch: 1, result: child.id() };
    source::watch_completed(h, child.id());
    assert(forks::install(image, code, h, entry, lex, sites, base, limit));
    cold(h);
    assert(h.identity != prior && h.reclaims == 0 && h.intrinsics.len == floor.nodes && h.intrinsic_keys.table == h.global);
    let required = table_bytes(code, h);
    application::enable_caches(h, spare);
    assert(table_bytes(code, h) > required && h.proto_watch.len == 0);
    let restored = source::get(h, h.global, source::key_named(h, "child"));
    let name = source::key_named(h, "alpha");
    assert(source::read_field(h, 12, restored, name) == source::number(41));
    assert(h.proto_watch.len > 0);
    h.resolution.proto_epoch = 4294967295;
    assert(source::put(h, source::node(h, restored.id()).proto(h.extras), name, source::number(42)));
    assert(h.resolution.proto_epoch == 1 && source::read_field(h, 12, restored, name) == source::number(42));
    source::clear_lookup_indexes(h);
    assert(table_bytes(code, h) == required);
    print("fork restore, cold sites, local bindings and watched mutation passed");
}
// A field site without shape hints takes two charged probes to reach x
// behind y. Splitting just before the store settles the prefix separately.
fn cold_store(code: source::Code&, pc: i64, limit: i64, split: bool) {
    var h = source::Heap { code: code };
    assert(source::initialize(h));
    h.field_cache.resize(source::field_sites, source::FieldSite {});
    let o = source::allocate(h, source::Node { kind: node_kind::Object });
    assert(source::put(h, o, source::key_named(h, "x"), source::number(0)));
    assert(source::put(h, o, source::key_named(h, "y"), source::number(0)));
    var job = source::Job { heap: h, inline_calls: true };
    assert(source::start(job, source::closure(h, 1, []), [o]));
    h.work = 0; h.limits.work = limit;
    var loops = source::LoopCache {}; var backend = source::Portable {};
    if split { assert(source::execute(job, 2, loops, backend) == 2); }
    source::execute(job, 64, loops, backend);
    assert(h.work == limit && job.steps == (if limit == 6 { 4 } else { 3 }));
    assert(source::slot_value(h, o.id(), 0) == source::number(if limit >= 5 { 1 } else { 0 }));
    if limit < 6 {
        assert(job.fault == source::Fault.WorkLimit && job.fault_function == 1);
        assert(job.fault_pc == (if limit == 5 { pc + 1 } else { pc }));
    } else { assert(job.status == tiny::Status.Complete && job.result == source::number(1)); }
    assert(source::retire(job));
}
// Adding a fifth field crosses the soft value limit. Both the cold and
// cached transition must leave the assignment result rooted before Return.
fn spill_store(code: source::Code&, pc: i64, warm: bool) {
    var h = source::Heap { code: code, limits: application::limits(67108864, 1048576) };
    assert(source::initialize(h));
    application::enable_caches(h, spare);
    var loops = source::LoopCache {}; var backend = source::Portable {};
    for i in 2 {
        if i == 0 && !warm { continue; }
        let o = source::allocate(h, source::Node { kind: node_kind::Object }.with_parent(source::NodeLink.Null));
        for k in "abcd" { assert(source::put(h, o, source::key_named(h, [k]), source::number(0))); }
        var job = source::Job { heap: h, inline_calls: true };
        assert(source::start(job, source::closure(h, 1, []), [o]));
        if i == 1 {
            let site = h.field_cache[source::field_index(pc, source::node(h, o.id()).shape_id())];
            assert((site.mode == field_mode::WriteTransition) == warm);
            h.slack.values = h.limits.values - (h.values.len - h.image.values);
            assert(source::execute(job, 64, loops, backend) == 3 && h.reclaim && job.frames[0].pc == pc + 1);
            assert(source::slot_value(h, o.id(), 4) == source::number(1));
            assert(job.operands.len == 1 && job.operands[0] == source::number(1));
        }
        assert(source::run_application(job, 64, loops, backend) == tiny::Outcome.Complete);
        assert(h.reclaims == i && job.result == source::number(1) && source::retire(job));
    }
}
fn store_boundaries() {
    var code = source::Code {}; var reason: u8[>..] = [];
    assert(compile_source(code, "o=>o.x=1", reason) == 0);
    let pc = code.functions[1].start + 2;
    assert(source::op_code(code, pc) == opcode::PutFieldStrict && source::op_code(code, pc + 1) == opcode::Return);
    for n in 3..7 { cold_store(code, pc, n, false); cold_store(code, pc, n, true); }
    spill_store(code, pc, false); spill_store(code, pc, true);
}
fn dict_hash_index(code: source::Code&) {
    var h = source::Heap { code: code, limits: application::limits(67108864, 1048576) };
    assert(source::initialize(h));
    application::enable_caches(h, spare);
    assert(h.dict_dir.len == 0 && h.dict_buckets.len == 0);
    // Build a dictionary object past shape_limit (64) -> 120 keys.
    let o = source::allocate(h, source::Node { kind: node_kind::Object });
    var keys: source::Value[>..] = [];
    for i in 120 {
        let k = source::key_named(h, str("prop_", i));
        keys.push(k);
        assert(source::put(h, o, k, source::number(i * 10 + 1)));
    }
    assert(source::node(h, o.id()).initialized() && source::node(h, o.id()).key_count() == 120);
    // Clear global hint cache so every lookup exercises the per-dict hash index.
    for i in h.dictionary_sites.len { h.dictionary_sites[i] = 0; }
    for i in 120 {
        let found = source::find_own(h, o.id(), keys[i]);
        assert(found.found && found.index == i && found.value == source::number(i * 10 + 1));
    }
    assert(h.dict_dir.len == source::dict_dir_size && h.dict_buckets.len >= 256);
    // Negative lookups (absent keys) must resolve in O(1) via empty bucket.
    for i in 32 {
        let miss = source::key_named(h, str("missing_", i));
        assert(!source::find_own(h, o.id(), miss).found);
    }
    // Incremental append without regrow + regrow past capacity.
    for i in 120..260 {
        let k = source::key_named(h, str("prop_", i));
        keys.push(k);
        assert(source::put(h, o, k, source::number(i * 10 + 1)));
    }
    for i in h.dictionary_sites.len { h.dictionary_sites[i] = 0; }
    for i in 260 {
        let found = source::find_own(h, o.id(), keys[i]);
        assert(found.found && found.index == i && found.value == source::number(i * 10 + 1));
    }
    // Symbol key inside dictionary.
    let sym = source::symbol_value(well_known::ToStringTag);
    assert(source::put(h, o, sym, source::number(999)));
    for i in h.dictionary_sites.len { h.dictionary_sites[i] = 0; }
    let sf = source::find_own(h, o.id(), sym);
    assert(sf.found && sf.value == source::number(999));
    // Delete shifts later records down and bumps dictionary_revision; re-append
    // restores the exact same key_count so revision-based invalidation is tested.
    let del_k = keys[50];
    assert(source::delete_own(h, o.id(), del_k));
    assert(!source::find_own(h, o.id(), del_k).found);
    let rep_k = source::key_named(h, "replacement_50");
    assert(source::put(h, o, rep_k, source::number(5050)));
    for i in h.dictionary_sites.len { h.dictionary_sites[i] = 0; }
    assert(!source::find_own(h, o.id(), del_k).found);
    let rf = source::find_own(h, o.id(), rep_k);
    assert(rf.found && rf.value == source::number(5050));
    let shifted = source::find_own(h, o.id(), keys[259]);
    assert(shifted.found && shifted.value == source::number(2591));
    // Dictionary-mode array length truncation shifts/drops indexed entries
    // and must invalidate the per-dictionary hash index via dictionary_revision.
    let arr = source::allocate(h, source::Node { kind: node_kind::Array });
    for i in 70 {
        let k = source::key_named(h, str(100000 + i * 2));
        assert(source::put(h, arr, k, source::number(i + 1)));
    }
    let named = source::key_named(h, "tag");
    assert(source::put(h, arr, named, source::number(777)));
    assert(source::node(h, arr.id()).initialized());
    for i in h.dictionary_sites.len { h.dictionary_sites[i] = 0; }
    assert(source::find_own(h, arr.id(), source::key_named(h, "100138")).found);
    assert(source::dictionary_length(h, arr, 20));
    for i in 65 {
        let k = source::key_named(h, str("after_", i));
        assert(source::put(h, arr, k, source::number(1000 + i)));
    }
    for i in h.dictionary_sites.len { h.dictionary_sites[i] = 0; }
    assert(!source::find_own(h, arr.id(), source::key_named(h, "100138")).found);
    let tf = source::find_own(h, arr.id(), named);
    assert(tf.found && tf.value == source::number(777));
    let af = source::find_own(h, arr.id(), source::key_named(h, "after_64"));
    assert(af.found && af.value == source::number(1064));
    // Reclaim clears disposable dict_dir & dict_buckets, then rebuilds cleanly.
    var job = source::Job { heap: h };
    assert(source::start(job, source::closure(h, 0, []), []));
    job.result = o;
    source::reclaim(job);
    assert(h.dict_dir.len == 0 && h.dict_buckets.len == 0);
    let after = source::find_own(h, job.result.id(), source::key_named(h, "replacement_50"));
    assert(after.found && after.value == source::number(5050));
    assert(h.dict_dir.len == source::dict_dir_size);
    assert(source::retire(job));
    source::clear_lookup_indexes(h);
    assert(h.dict_dir.len == 0 && h.dict_buckets.len == 0);
    print("hash-indexed dictionary tests passed");
}
fn main() {
    loop_scratch();
    store_boundaries();
    var code = source::Code {}; var reason: u8[>..] = [];
    assert(compile_source(code, "(()=>{const o={}; o.x=42; return 42;})()", reason) == 0);
    dict_hash_index(code);
    images(code);
    fork_cache(code);
    compiler_guards(code);
    let total = budget(code, 1000, true);
    for cut in total { budget(code, cut, false); }
    assert(budget(code, total, true) == total);
    print("write work cuts through ", total, " passed");
    var other = source::Code {};
    assert(compile_source(other, "(()=>{const a=[1,2]; const o={}; o.x=a.length; return o.x+40;})()", reason) == 0);
    let reads = budget(other, 1000, true);
    assert(budget(other, reads, true) == reads);
    for cut in reads { budget(other, cut, false); }
    var h = source::Heap { code: other, limits: application::limits(67108864, 1048576) };
    assert(source::initialize(h));
    application::enable_caches(h, spare);
    var loops = source::LoopCache {}; var backend = source::Portable {};
    for _ in 2 {
        var job = source::Job { heap: h, inline_calls: true };
        assert(source::start(job, source::closure(h, 0, []), []));
        assert(source::run_application(job, 512, loops, backend) == tiny::Outcome.Complete);
        assert(job.result == source::number(42) && source::retire(job));
    }
    assert(h.field_cache.len == source::field_sites);
    // A step limit alone retires the application tables before even a
    // one-instruction slice. This job reuses the two warmed read sites.
    var resumed = source::Job { heap: h, inline_calls: true };
    assert(source::start(resumed, source::closure(h, 0, []), []));
    assert(source::run_application(resumed, 1, loops, backend) == tiny::Outcome.Yielded);
    h.limits.steps = resumed.steps + 1;
    assert(source::run_application(resumed, 1, loops, backend) == tiny::Outcome.Yielded);
    cold(h);
    assert(source::run_application(resumed, 512, loops, backend) == tiny::Outcome.Failed);
    assert(resumed.fault == source::Fault.InstructionLimit && resumed.steps == h.limits.steps);
    assert(source::retire(resumed));
    print("finite read work=", reads, " and warm application reads passed");
}
