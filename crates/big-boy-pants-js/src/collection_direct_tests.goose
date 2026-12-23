import std;
import .application;
import .application_fork;
import .program;
import .js_lower;
import .source_vm;
import .snapshot;
import .vm;

// Focused regressions for guarded direct Map/Set array construction
// (collections.goose: presizing, empty-array fast path, prototype/iterator
// overrides, side effects, mutation, abrupt completion, suspendability,
// reclamation, snapshots and resource limits).

let unbounded: i64 = 0x7fffffffffffffff;

fn add(out: u8[>..]&, line: const u8[:]) {
    out.append(line);
    out.push('\n');
}

fn compile_js(src: const u8[:], data: u8[>..]&) {
    var tree = js::Tree { inherited_strict: true };
    if !js::compile(tree, src, data) {
        print("compile failed at ", tree.error_at, ": ", tree.message);
        assert(false);
    }
    assert(program::validate(data) == program::Error.None);
}

fn run_script(src: const u8[:], metered: bool) -> f64 {
    var bytes: u8[>..] = [];
    compile_js(src, bytes);
    var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
    var code = source::Code {}; assert(source::load(code, image));
    let lim = if metered { source::Limits {} } else { source::Limits { steps: unbounded, work: unbounded } };
    var heap = source::Heap { code: code, limits: lim };
    assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap, writable_code: code };
    assert(source::start(job, entry, []));
    let outcome = source::run(job, -1);
    let result = job.result;
    let fault = job.fault;
    let thrown = job.thrown;
    if outcome != tiny::Outcome.Complete || thrown {
        var text: u8[>..] = [];
        source::canonical(heap, result, text);
        print("script failed: outcome=", outcome, " fault=", fault, " thrown=", thrown, " result=", text);
        source::retire(job);
        assert(false);
    }
    assert(source::retire(job));
    var c = snapshot::Control {};
    let snap = snapshot::capture(heap, [], c);
    if c.error != snapshot::Error.None { print("snapshot capture failed: ", c.error); assert(false); }
    var v = snapshot::Control {};
    assert(snapshot::validate(snap, v));
    assert(result.is_number());
    return result.num();
}

fn test_direct_regressions() {
    var s: u8[>..] = [];
    add(s, "var rows = 0, failed = 0;");
    add(s, "function row(ok) { rows++; if (ok !== true && failed === 0) failed = rows; }");
    add(s, "function errName(fn) { try { fn(); return 'none'; } catch (e) { return e && e.name ? e.name : String(e); } }");
    // 1. Empty array fast path: distinct identities, mutable, independent
    add(s, "{ const m1 = new Map([]), m2 = new Map([]), s1 = new Set([]), s2 = new Set([]);");
    add(s, "  row(m1 !== m2 && s1 !== s2 && m1.size === 0 && s1.size === 0);");
    add(s, "  m1.set('a', 1); s1.add('x');");
    add(s, "  row(m1.get('a') === 1 && m2.size === 0 && s1.has('x') && s2.size === 0); }");
    // 2. Empty array still observes prototype/iterator overrides, getters, deletions, non-callable adder
    add(s, "{ const origAdd = Set.prototype.add; let got = 0;");
    add(s, "  Object.defineProperty(Set.prototype, 'add', { configurable: true, get() { got++; return origAdd; } });");
    add(s, "  try { const x = new Set([]); row(got === 1 && x.size === 0); }");
    add(s, "  finally { Object.defineProperty(Set.prototype, 'add', { configurable: true, writable: true, value: origAdd }); } }");
    add(s, "{ const origSet = Map.prototype.set; Map.prototype.set = 123;");
    add(s, "  try { row(errName(() => new Map([])) === 'TypeError'); } finally { Map.prototype.set = origSet; } }");
    add(s, "{ const origSet = Map.prototype.set; let calls = 0; delete Map.prototype.set;");
    add(s, "  Object.prototype.set = function (k, v) { calls++; return origSet.call(this, k, v * 2); };");
    add(s, "  try { const m0 = new Map([]); const m1 = new Map([['a', 3], ['b', 4]]);");
    add(s, "        row(m0.size === 0 && calls === 2 && m1.get('a') === 6 && m1.get('b') === 8); }");
    add(s, "  finally { delete Object.prototype.set; Object.defineProperty(Map.prototype, 'set', { configurable: true, writable: true, value: origSet }); } }");
    add(s, "{ const origIter = Array.prototype[Symbol.iterator]; let got = 0;");
    add(s, "  Object.defineProperty(Array.prototype, Symbol.iterator, { configurable: true, get() { got++; return origIter; } });");
    add(s, "  try { const x = new Set([]); row(got === 1 && x.size === 0); }");
    add(s, "  finally { Object.defineProperty(Array.prototype, Symbol.iterator, { configurable: true, writable: true, value: origIter }); } }");
    add(s, "{ const ip = Object.getPrototypeOf([][Symbol.iterator]()); const origNext = ip.next; let calls = 0;");
    add(s, "  ip.next = function () { calls++; return origNext.call(this); };");
    add(s, "  try { const x = new Set([]); row(calls === 1 && x.size === 0); } finally { ip.next = origNext; } }");
    add(s, "{ const a = []; a[Symbol.iterator] = function* () { yield 'own'; };");
    add(s, "  const x = new Set(a); row(x.size === 1 && x.has('own'));");
    add(s, "  row(errName(() => new Set(Object.setPrototypeOf([], null))) === 'TypeError'); }");
    // 3. Side effects & mutation during mid-array handoff (leave_fast)
    add(s, "{ const a = [1, 2, , 4]; let log = [];");
    add(s, "  Object.defineProperty(Object.prototype, 2, { configurable: true, get() { log.push('get2'); a[0] = 99; a.push(5); return 3; } });");
    add(s, "  try { const x = new Set(a); row(log.join(',') === 'get2' && [...x].join(',') === '1,2,3,4,5'); }");
    add(s, "  finally { delete Object.prototype[2]; } }");
    add(s, "{ const a = [['k1', 1], ['k2', 2], null, ['k4', 4]];");
    add(s, "  a[2] = { get 0() { a[0][1] = 999; a.push(['k5', 5]); return 'k3'; }, get 1() { return 3; } };");
    add(s, "  const m = new Map(a); row(m.size === 5 && m.get('k1') === 1 && m.get('k3') === 3 && m.get('k5') === 5); }");
    add(s, "{ const a = [['k1', 1], null, ['k3', 3]];");
    add(s, "  a[1] = { get 0() { a.length = 0; return 'k2'; }, get 1() { return 2; } };");
    add(s, "  const m = new Map(a); row(m.size === 2 && m.get('k1') === 1 && m.get('k2') === 2 && !m.has('k3')); }");
    add(s, "{ let reads = 0; Object.defineProperty(Array.prototype, 0, { configurable: true, get() { reads++; return 'fromProto0'; } });");
    add(s, "  try { const m = new Map([['a', 1], [, 2]]); row(reads === 1 && m.size === 2 && m.get('a') === 1 && m.get('fromProto0') === 2); }");
    add(s, "  finally { delete Array.prototype[0]; } }");
    add(s, "{ let reads = 0; Object.defineProperty(Array.prototype, 1, { configurable: true, get() { reads++; return 'fromProto1'; } });");
    add(s, "  try { const m = new Map([['a', 1], ['b']]); row(reads === 1 && m.size === 2 && m.get('b') === 'fromProto1'); }");
    add(s, "  finally { delete Array.prototype[1]; } }");
    add(s, "{ let log = []; const p = new Proxy(['pk', 'pv'], { get(t, k, r) { log.push(String(k)); return Reflect.get(t, k, r); } });");
    add(s, "  const m = new Map([['a', 1], p]); row(log.join(',') === '0,1' && m.size === 2 && m.get('pk') === 'pv'); }");
    add(s, "{ let log = []; const pa = new Proxy([['a', 1]], { get(t, k, r) { if (k === Symbol.iterator) log.push('iter'); return Reflect.get(t, k, r); } });");
    add(s, "  const m = new Map(pa); row(log.join(',') === 'iter' && m.size === 1 && m.get('a') === 1); }");
    add(s, "{ const pair = ['a', 1]; let hits = 0; Object.defineProperty(pair, 1, { configurable: true, get() { hits++; return 42; } });");
    add(s, "  const m = new Map([['x', 0], pair]); row(hits === 1 && m.get('a') === 42 && m.get('x') === 0); }");
    // A nested constructor can mutate the outer source, the adder and
    // IteratorPrototype.next. The outer walk already captured both methods.
    add(s, "{ const ip = Object.getPrototypeOf([][Symbol.iterator]());");
    add(s, "  const set = Map.prototype.set, next = ip.next, log = [];");
    add(s, "  const a = [['a',1], { get 0() {");
    add(s, "    log.push(new Map([['n', 9]]).get('n'));");
    add(s, "    Map.prototype.set = ip.next = function(){ throw 'late lookup'; };");
    add(s, "    a.push(['z',4]); return 'b'; }, get 1() { log.push(2); return 2; } }, ['a',3]];");
    add(s, "  let m; try { m = new Map(...[a]); } finally { Map.prototype.set = set; ip.next = next; }");
    add(s, "  const it = m.keys(); const first = it.next().value; m.delete('b'); m.set('b',5);");
    add(s, "  row(first === 'a' && [...it].join(',') === 'z,b' && m.get('a') === 3 && log.join(',') === '9,2'); }");
    add(s, "{ const p = Set.prototype.add, data = [1]; let order = '';");
    add(s, "  Object.defineProperty(Set.prototype, 'add', { configurable: true, get(){ order += 'a'; data.push(2); return p; }});");
    add(s, "  Object.defineProperty(data, Symbol.iterator, { get(){ order += 'i'; return Array.prototype.values; }});");
    add(s, "  try { const x = new Set(data); row(order === 'ai' && x.has(2)); }");
    add(s, "  finally { Object.defineProperty(Set.prototype,'add',{ configurable:true,writable:true,value:p }); } }");
    // 4. Abrupt completion and IteratorClose (%ArrayIteratorPrototype%.return)
    add(s, "{ const ip = Object.getPrototypeOf([][Symbol.iterator]()); let closed = 0, selfOk = false;");
    add(s, "  ip.return = function () { closed++; selfOk = Object.getPrototypeOf(this) === ip; return { done: true }; };");
    add(s, "  try { let caught = null; try { new Map([['a', 1], 'bad', ['b', 2]]); } catch (e) { caught = e; }");
    add(s, "        row(caught instanceof TypeError && closed === 1 && selfOk); } finally { delete ip.return; } }");
    add(s, "{ const ip = Object.getPrototypeOf([][Symbol.iterator]()); let closed = 0;");
    add(s, "  ip.return = function () { closed++; throw 99; };");
    add(s, "  try { let caught = null; try { new Map([['a', 1], { get 0() { throw 42; } }]); } catch (e) { caught = e; }");
    add(s, "        row(caught === 42 && closed === 1); } finally { delete ip.return; } }");
    add(s, "{ const ip = Object.getPrototypeOf([][Symbol.iterator]()); let closed = 0;");
    add(s, "  ip.return = function () { closed++; return { done: true }; };");
    add(s, "  Object.defineProperty(Object.prototype, 1, { configurable: true, get() { throw 77; } });");
    add(s, "  try { let caught = null; try { new Set([1, , 3]); } catch (e) { caught = e; }");
    add(s, "        row(caught === 77 && closed === 0); } finally { delete Object.prototype[1]; delete ip.return; } }");
    // 5. Subclasses with getter pre-populating `this`
    add(s, "{ class PreMap extends Map { get set() { Map.prototype.set.call(this, 'pre', 0); return Map.prototype.set; } }");
    add(s, "  const m = new PreMap([['a', 1], ['b', 2]]); row(m.size === 3 && [...m.keys()].join(',') === 'pre,a,b'); }");
    // 6. Frozen/sealed arrays, 3-element pairs, duplicates, -0/NaN, and chunk boundary (>4096)
    add(s, "{ const a = Object.freeze([Object.freeze(['a', 1, 'ignored']), Object.freeze(['b', 2]), Object.freeze(['a', 3])]);");
    add(s, "  const m = new Map(a); row(m.size === 2 && m.get('a') === 3 && m.get('b') === 2 && [...m.keys()].join(',') === 'a,b');");
    add(s, "  const x = new Set(Object.seal([-0, 0, NaN, NaN, 'k', 'k'])); row(x.size === 3 && Object.is([...x][0], 0)); }");
    add(s, "{ const big = []; for (let i = 0; i < 4096; i++) big.push(['k' + i, i]);");
    add(s, "  const m = new Map(big); row(m.size === 4096 && m.get('k0') === 0 && m.get('k4095') === 4095); }");
    add(s, "{ const huge = []; for (let i = 0; i < 5000; i++) huge.push(['h' + i, i]);");
    add(s, "  const m = new Map(huge); row(m.size === 5000 && m.get('h0') === 0 && m.get('h4095') === 4095 && m.get('h4999') === 4999); }");
    add(s, "{ const hh = []; for (let i = 0; i < 4600; i++) hh.push(i); delete hh[4500];");
    add(s, "  const x = new Set(hh); row(x.size === 4600 && x.has(undefined) && !x.has(4500) && x.has(4599)); }");
    add(s, "failed === 0 ? rows : -failed;");

    let n_unmetered = run_script(s, false);
    assert(n_unmetered == 28);
    let n_metered = run_script(s, true);
    assert(n_metered == n_unmetered);
    print("  ok direct regressions (unmetered & metered): ", n_unmetered as i64, "/", n_unmetered as i64);
}

fn test_presizing_and_limits() {
    // 1. Verify single-shot presizing produces exact power-of-two capacity with no rebuilds.
    {
        let src = "const a = []; for (let i = 0; i < 100; i++) a.push(['k' + i, i]); new Map(a);";
        var bytes: u8[>..] = []; compile_js(src, bytes);
        var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
        var code = source::Code {}; assert(source::load(code, image));
        var heap = source::Heap { code: code, limits: source::Limits { steps: unbounded, work: unbounded } };
        assert(source::initialize(heap));
        var job = source::Job { heap: heap, writable_code: code };
        assert(source::start(job, source::closure(heap, 0, []), []));
        assert(source::run(job, -1) == tiny::Outcome.Complete && !job.thrown);
        assert(job.result.is_object());
        let n = source::node(heap, job.result.id());
        assert(n.kind == node_kind::Collection && n.count == 128 * 5 && n.function == 100 && source::collection_size(n) == 100);
        assert(source::retire(job));
        var c = snapshot::Control {};
        let snap = snapshot::capture(heap, [], c);
        assert(c.error == snapshot::Error.None);
        var v = snapshot::Control {};
        assert(snapshot::validate(snap, v));
    }

    // 2. Metered InstructionLimit still triggers on new Set(arr).
    {
        let src = "new Set([1,2,3]).size;";
        var bytes: u8[>..] = []; compile_js(src, bytes);
        var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
        var code = source::Code {}; assert(source::load(code, image));
        var heap = source::Heap { code: code, limits: source::Limits { steps: unbounded, work: unbounded } };
        assert(source::initialize(heap));
        var job = source::Job { heap: heap, writable_code: code };
        defer { source::retire(job); }
        assert(source::start(job, source::closure(heap, 0, []), []));
        before_construct(job);
        heap.limits.steps = job.steps + 3;
        assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.InstructionLimit && job.steps == heap.limits.steps);
    }

    // 3. Metered WorkLimit still triggers and never exceeds heap.limits.work.
    {
        let src = "new Set(['key_1','key_2']).size;";
        var bytes: u8[>..] = []; compile_js(src, bytes);
        var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
        var code = source::Code {}; assert(source::load(code, image));
        var heap = source::Heap { code: code };
        assert(source::initialize(heap));
        var job = source::Job { heap: heap, writable_code: code };
        defer { source::retire(job); }
        assert(source::start(job, source::closure(heap, 0, []), []));
        before_construct(job);
        assert(source::run(job, 2) == tiny::Outcome.Yielded);
        heap.limits.work = heap.work + 1;
        assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.WorkLimit && heap.work <= heap.limits.work);
    }

    // 4. Budget-sliced execution (slice = 7) with in-job reclamation and object/symbol keys.
    {
        var s: u8[>..] = [];
        add(s, "let drop = []; for (let i = 0; i < 30; i++) drop.push({ d: i });");
        add(s, "const objs = [], syms = [], pairs = [];");
        add(s, "for (let i = 0; i < 40; i++) {");
        add(s, "  let o = { id: i }, sym = Symbol('s' + i);");
        add(s, "  objs.push(o); syms.push(sym); pairs.push([o, i]); pairs.push([sym, i + 100]); }");
        add(s, "const m = new Map(pairs); const e = new Map([]); drop = null;");
        add(s, "let ok = m.size === 80 && e.size === 0;");
        add(s, "for (let i = 0; i < 40; i++) { if (m.get(objs[i]) !== i || m.get(syms[i]) !== i + 100) ok = false; }");
        add(s, "ok ? 1 : 0;");
        var bytes: u8[>..] = []; compile_js(s, bytes);
        var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
        var code = source::Code {}; assert(source::load(code, image));
        var heap = source::Heap { code: code };
        assert(source::initialize(heap));
        var job = source::Job { heap: heap, writable_code: code };
        assert(source::start(job, source::closure(heap, 0, []), []));
        var cuts: i64 = 0;
        while source::run(job, 7) == tiny::Outcome.Yielded && !job.effect_pending {
            heap.reclaim = true; source::reclaim(job); cuts += 1;
        }
        assert(job.status == tiny::Status.Complete && !job.thrown && job.result.is_number() && job.result.num() == 1 && cuts > 50 && heap.rehashes > 0);
        assert(source::retire(job));
        var c = snapshot::Control {};
        let snap = snapshot::capture(heap, [], c);
        assert(c.error == snapshot::Error.None);
        var v = snapshot::Control {};
        assert(snapshot::validate(snap, v));
    }

    // 5. Tight limits.values on an array of duplicates must NOT fail with spurious MemoryLimit.
    {
        let src = "const a = []; for (let i = 0; i < 1500; i++) a.push(7); new Set(a).size;";
        var bytes: u8[>..] = []; compile_js(src, bytes);
        var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
        var code = source::Code {}; assert(source::load(code, image));
        var heap = source::Heap { code: code, limits: source::Limits { steps: unbounded, work: unbounded } };
        assert(source::initialize(heap));
        heap.limits.values = heap.values.len + 4500;
        var job = source::Job { heap: heap, writable_code: code };
        defer { source::retire(job); }
        assert(source::start(job, source::closure(heap, 0, []), []));
        assert(source::run(job, -1) == tiny::Outcome.Complete && !job.thrown && job.result.is_number() && job.result.num() == 1);
    }

    // 6. Unmetered job with dead value garbage before new Map(arr) reclaims cleanly instead of spurious MemoryLimit.
    {
        var s: u8[>..] = [];
        add(s, "for (let r = 0; r < 12; r++) { const junk = []; for (let i = 0; i < 600; i++) junk.push(i); }");
        add(s, "const a = []; for (let i = 0; i < 300; i++) a.push(['k' + i, i]);");
        add(s, "const m = new Map(a); m.size === 300 && m.get('k299') === 299 ? 1 : 0;");
        var bytes: u8[>..] = []; compile_js(s, bytes);
        var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
        var code = source::Code {}; assert(source::load(code, image));
        var heap = source::Heap { code: code, limits: source::Limits { steps: unbounded, work: unbounded } };
        assert(source::initialize(heap));
        heap.limits.values = heap.values.len + 12000;
        var job = source::Job { heap: heap, writable_code: code };
        defer { source::retire(job); }
        assert(source::start(job, source::closure(heap, 0, []), []));
        assert(source::run(job, -1) == tiny::Outcome.Complete && !job.thrown && job.result.is_number() && job.result.num() == 1 && heap.reclaims >= 1);
    }

    // 7. Tight limits.frames still triggers StackLimit on new Map([]).
    {
        let src = "function f() { return new Map([]); } f();";
        var bytes: u8[>..] = []; compile_js(src, bytes);
        var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
        var code = source::Code {}; assert(source::load(code, image));
        var heap = source::Heap { code: code, limits: source::Limits { frames: 2, steps: unbounded, work: unbounded } };
        assert(source::initialize(heap));
        var job = source::Job { heap: heap, writable_code: code };
        defer { source::retire(job); }
        assert(source::start(job, source::closure(heap, 0, []), []));
        assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.StackLimit);
    }

    print("  ok presizing, limits, suspendability, reclamation and snapshots: 7/7");
}

// Stop at Construct itself so setup cannot satisfy a limit assertion.
fn before_construct(job: source::Job&) {
    loop {
        let top = job.frames[job.frames.len - 1];
        if top.function >= 0 && source::op_code(job.heap.code, top.pc) == opcode::Construct { return; }
        assert(source::run(job, 1) == tiny::Outcome.Yielded);
    }
}

fn test_cut(script: const u8[:], slice: i64, metered: bool, inserted: i64, slots: i64) {
    var bytes: u8[>..] = []; compile_js(script, bytes);
    var code = source::Code {}; assert(source::load_bytes(code, bytes));
    var h = source::Heap { code: code, limits: source::Limits { steps: unbounded, work: unbounded } };
    assert(source::initialize(h));
    application::enable_caches(h, 1048576);
    var job = source::Job { heap: h, writable_code: code };
    assert(source::start(job, source::closure(h, 0, []), []));
    before_construct(job);
    let values = h.values.len; let frames = job.frames.len; let steps = job.steps;
    if metered { h.limits.work = 1 << 62; }
    assert(source::run(job, slice) == tiny::Outcome.Yielded);
    assert(job.steps == steps + slice && h.values.len == values + slots);
    if metered { assert(h.proto_sites.len == 0); }
    if slice == 1 {
        assert(job.frames.len == frames + 1 && job.frames[frames].pc == collection_pc::Adder);
    } else if inserted >= 0 {
        assert(job.frames.len == frames + 1 && job.frames[frames].pc == collection_pc::Fast);
        assert(job.frames[frames].index == inserted);
    } else { assert(job.frames.len == frames); }
    source::reclaim(job);
    assert(source::run(job, -1) == tiny::Outcome.Complete && !job.thrown);
    assert(source::retire(job));
    var c = snapshot::Control {};
    let snap = snapshot::capture(h, [], c);
    assert(c.error == snapshot::Error.None && snapshot::validate(snap, c));
}

fn test_fork() {
    // Reuse one realm and warm a changed adder between encoding and restore.
    var s: u8[>..] = [];
    add(s, "if (!globalThis.saved) {");
    add(s, "  let dead = {}, o = {}, sym = Symbol('k'); dead = null;");
    add(s, "  const a = []; for(let i=0;i<80;i++) a.push([i%2 ? o : sym,i]);");
    add(s, "  const m = new Map(a), w = new WeakMap(), t = new WeakSet();");
    add(s, "  m.set(-0,1).set(NaN,2).set(3,4); m.delete(3);");
    add(s, "  w.set(o,10).set(sym,20); t.add(o).add(sym);");
    add(s, "  globalThis.saved = [o,sym,m,new Set([o,sym,o]),w,t];");
    add(s, "} else if (globalThis.dirty) {");
    add(s, "  globalThis.saved[2].set(0,99); globalThis.saved[4].delete(globalThis.saved[0]);");
    add(s, "  Set.prototype.add = function() { return this; };");
    add(s, "}");
    add(s, "(() => { const [o,sym,m,t,w,ws] = globalThis.saved;");
    add(s, " if(!globalThis.dirty && (m.get(0)!==1 || m.get(NaN)!==2 || m.has(3) || w.get(o)!==10 || w.get(sym)!==20 || !ws.has(o) || !ws.has(sym))) return -2;");
    add(s, " if(m.size!==4 || m.get(o)!==79 || m.get(sym)!==78 || !t.has(o) || !t.has(sym)) return -1;");
    add(s, " return new Set([o,sym,o]).size; })();");
    var bytes: u8[>..] = []; compile_js(s, bytes);
    var code = source::Code {}; assert(source::load_bytes(code, bytes));
    let limit = 67108864;
    var h = source::Heap { code: code, limits: application::limits(limit, 1048576) };
    assert(source::initialize(h));
    let entry = source::closure(h, 0, []);
    var lex = source::js_undefined();
    var sites: source::TemplateSite[>..] = [];
    let roots = forks::bindings(entry, lex);
    let base = snapshot::heap_ends(h, roots);
    let floor = source::tops(h);
    var image: u8[>..] = [];
    var loops = source::LoopCache {}; var backend = source::Portable {};
    for i in 3 {
        if i == 1 { assert(source::install_field(h, h.global, "dirty", source::number(1))); }
        if i == 2 {
            assert(forks::install(image, code, h, entry, lex, sites, base, limit));
            assert(h.proto_sites.len == 0);
        }
        application::enable_caches(h, 1048576);
        assert(h.proto_sites.len > 0);
        var job = source::Job { heap: h, writable_code: code, inline_calls: true };
        assert(source::start(job, entry, []));
        assert(source::run_application(job, 8192, loops, backend) == tiny::Outcome.Complete && !job.thrown);
        assert(job.result == source::number(if i == 1 { 0 } else { 2 }));
        assert(source::retire(job));
        if i == 0 {
            forks::collect(h, floor, entry, lex, sites);
            assert(h.rehashes > 0);
            assert(forks::encode(h, entry, lex, sites, base, limit, limit, image));
        }
    }
}

fn main() {
    test_cut("new Set([]);", 1, true, 0, 0);
    test_cut("new Set([]);", 3, false, -1, 0);
    let script = "new Set([0,1,2,3,4,5,6,7,8,9]);";
    test_cut(script, 1, true, 0, 0);
    test_cut(script, 13, true, -1, 112);
    test_cut(script, 1, false, 0, 0);
    test_cut(script, 8, false, 6, 32);
    test_cut(script, 13, false, -1, 64);
    test_cut("new Set([7,7,7,7,7,7,7,7,7,7]);", 13, false, -1, 16);
    test_cut("new Map([[0,0],[0,1],[0,2],[0,3],[0,4],[0,5]]);", 9, false, -1, 20);
    test_fork();
    print("  ok constructor cuts, allocation bounds and fork restore");
    test_direct_regressions();
    test_presizing_and_limits();
    print("ALL COLLECTION DIRECT TESTS PASSED");
}
