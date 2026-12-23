// From crates/big-boy-pants-js:
// goose build --debug src/jit_tests.goose -o /tmp/jit-tests && BBP_JIT=verify /tmp/jit-tests
import std;
import .vm;
import .source_vm;
import .export_schema;
import .jit;
import .js_lower;
import .property_cache;

// (f, x) => f(x) with x => x + 3 and 8. The caller spends four work
// units on entry and three instructions reaching the callee. Give the
// callee exactly 'work' units and 'fuel' instructions from there.
fn check<Backend>(code: source::Code&, backend: Backend&, work: i64, fuel: i64) {
    var heap = source::Heap { code: code };
    heap.constants.push(source::number(3));
    heap.values.push(source::js_undefined());
    for i: u32 in 2 { heap.nodes.push(source::Node { kind: node_kind::Closure, function: i }); }
    var job = source::Job { heap: heap, inline_calls: true };
    var loops = source::LoopCache {};
    heap.limits.work = 7 + work;
    assert(source::enter(job, source::object(0), source::js_undefined(), [source::object(1), source::number(8)]));
    let used = source::execute(job, 3 + fuel, loops, backend);
    assert(heap.work <= heap.limits.work);
    // A local and a saved argument cost two additional units of work.
    let ran = min(fuel, work - 2);
    assert(job.steps == 3 + ran && heap.work == 7 + 2 + ran);
    if ran < fuel {
        assert(job.fault == source::Fault.WorkLimit && used == job.steps + 1);
        assert(job.fault_function == 1 && job.fault_pc == 4 + ran);
    } else {
        assert(job.status == tiny::Status.Ready && used == job.steps);
        assert(job.frames.len == (if ran == 4 { 1 } else { 2 }));
        assert(job.operands.len == 1 && job.operands[0] == source::number(11));
    }
}

fn boundaries<Backend>(code: source::Code&, backend: Backend&) {
    check(code, backend, 6, 4); // exact fit
    check(code, backend, 5, 4); // fault at Return
    check(code, backend, 4, 4); // fault at Add
    check(code, backend, 6, 3); // yield before Return
}

// Reading a lazy closure's length pays six work units before the field
// probe misses. Splitting just before GetNamed prevents fusion.
fn named_miss(script: const u8[:], prefix: i64) {
    var tree = js::Tree { inherited_strict: true }; var data: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, script, data) && source::load_bytes(code, data));
    let pc = code.functions[1].start + prefix;
    assert(source::op_code(code, pc - 1) == (if prefix == 1 { opcode::GetLocal } else { opcode::Dup }));
    assert(source::op_code(code, pc) == opcode::GetField);
    for low in [false, true] {
        var work: i64 = 0;
        for split in [true, false] {
            var h = source::Heap { code: code, limits: source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff } };
            assert(source::initialize(h));
            h.field_cache.resize(source::field_sites, source::FieldSite {});
            var job = source::Job { heap: h, inline_calls: true };
            let f = source::closure(h, 1, []);
            assert(source::start(job, f, [f]));
            // Keep dispatch unmetered even when the key test cannot fit.
            h.work = if low { h.limits.work - 5 } else { 0 };
            var loops = source::LoopCache {}; var cache = jit::Cache {};
            if split { assert(source::run_application(job, prefix, loops, cache) == tiny::Outcome.Yielded); }
            let outcome = source::run_application(job, 512, loops, cache);
            if low {
                assert(outcome == tiny::Outcome.Failed && job.fault == source::Fault.WorkLimit);
                assert(job.fault_function == 1 && job.fault_pc == pc && job.steps == prefix + 1);
            } else { assert(outcome == tiny::Outcome.Complete && job.result == source::number(1)); }
            if split { work = h.work; } else { assert(h.work == work); }
            assert(source::retire(job));
        }
    }
}

// A right-hand object guard survives a number becoming a keyword on
// the left. Two distinct keyword rows require the charged text comparison.
fn keyword_identity() {
    var tree = js::Tree { inherited_strict: true }; var data: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, "[(f,x,y)=>f(x,y)===true,(x,y)=>x===y]", data) && source::load_bytes(code, data));
    var h = source::Heap { code: code };
    assert(source::initialize(h));
    let caller = source::closure(h, 1, []); let eq = source::closure(h, 2, []);
    let obj = source::allocate(h, source::Node { kind: node_kind::Object });
    let row = source::Node { kind: node_kind::Keyword, value: source::key_named(h, "abc"), namespace_value: source::js_null() };
    let kw = source::allocate(h, row); let other = source::allocate(h, row);
    for fragments in [false, true] {
        var cache = jit::Cache {};
        jit::open(cache); cache.report = false; cache.verify = true; cache.call_spare = 1048576;
        defer { jit::close(cache); }
        if !cache.calls_enabled || fragments && !cache.fragments_enabled { continue; }
        if fragments { cache.sites.resize(source::fragment_sites, source::fragment_warmup); }
        else { cache.route.resize(jit::route_count, source::hot_call); }
        for pair, i in [[source::number(1), obj], [kw, obj], [obj, obj], [kw, other]] {
            var job = source::Job { heap: h, inline_calls: true };
            var loops = source::LoopCache {};
            assert(source::start(job, caller, [eq, pair[0], pair[1]]));
            let start = h.work;
            assert(source::run_application(job, 512, loops, cache) == tiny::Outcome.Complete);
            assert(job.result == source::boolean(i >= 2));
            assert(job.steps == code.functions[1].count + code.functions[2].count);
            // The call saves two arguments and initializes two locals.
            assert(h.work - start == job.steps + 4 + (if i == 3 { 3 } else { 0 }));
            assert((if fragments { cache.fragment_hits } else { cache.call_hits }) == min(i + 1, 3));
            assert(source::retire(job));
        }
    }
}

fn main() {
    keyword_identity();
    named_miss("f=>f.length", 1);
    named_miss("f=>f.length ||= 2", 2);
    var code = source::Code {};
    code.functions.push(source::Function { start: 0, count: 4, constants: 0, children: 0, params: 2, locals: 2, captures: 0, strict: true });
    code.functions.push(source::Function { start: 4, count: 4, constants: 0, children: 0, params: 1, locals: 1, captures: 0, strict: true });
    var ops: source::Op[>..] = [];
    for op, i in [opcode::GetLocal, opcode::GetLocal, opcode::Call, opcode::Return, opcode::GetLocal, opcode::Const, opcode::Add, opcode::Return] {
        ops.push(source::Op { code: op as u8, arg: [0, 1, 1, 0, 0, 0, 0, 0][i] as u32, offset: 0, start: 0, end: 0, depth: [0, 1, 2, 1][i % 4] as i32 });
    }
    source::install_ops(code, ops);
    var portable = source::Portable {};
    boundaries(code, portable);
    var cache = jit::Cache {};
    jit::open(cache);
    let enabled = cache.calls_enabled;
    if enabled {
        cache.call_spare = 1048576;
        cache.route.resize(jit::route_count, 0);
        cache.route[1] = source::hot_call;
    }
    boundaries(code, cache);
    assert(cache.call_hits == (if enabled { 1 } else { 0 }));
    probes(enabled, cache.fragments_enabled);
    jit::close(cache);
}

// Feed actual frontend output to the application dispatcher. Warm only
// the requested tier. An unopened cache runs the same bytecode portably.
struct Observation {
    traced: bool, work: i64, steps: i64, fault: source::Fault, function: i64, pc: i64, result: source::Value, hit: bool, hits: i64,
}
fn observe(code: source::Code&, native: bool, fragments: bool, limits: source::Limits, slice: i64 = 512, cached: bool = true) -> Observation {
    var heap = source::Heap { code: code };
    assert(source::initialize(heap));
    if cached {
        heap.shape_sites_cache.resize(source::shape_sites, source::ShapeSite {});
        heap.dictionary_sites.resize(source::shape_sites, 0);
    }
    var job = source::Job { heap: heap, inline_calls: true };
    assert(source::start(job, source::closure(heap, 0, []), []));
    heap.work = 0; heap.limits = limits;
    var loops = source::LoopCache {};
    var cache = jit::Cache {};
    if native {
        jit::open(cache);
        cache.report = false; cache.call_spare = 1048576;
        if fragments { cache.sites.resize(source::fragment_sites, source::fragment_warmup); }
        else { cache.route.resize(jit::route_count, source::hot_call); }
    }
    defer { jit::close(cache); }
    var outcome = tiny::Outcome.Yielded;
    for _ in 512 {
        let before = job.steps;
        outcome = source::run_application(job, slice, loops, cache);
        assert(job.steps - before <= slice && heap.work <= limits.work && job.steps <= limits.steps);
        if outcome != tiny::Outcome.Yielded { break; }
    }
    assert(outcome == tiny::Outcome.Complete || outcome == tiny::Outcome.Failed);
    assert(heap.work <= limits.work && job.steps <= limits.steps);
    let hit = if fragments { cache.fragment_hits != 0 } else { cache.call_hits != 0 };
    var traced = false;
    for header in loops.entries { if header >= 0 { traced = true; } }
    return Observation { traced: traced, work: heap.work, steps: job.steps, fault: job.fault, function: job.fault_function, pc: job.fault_pc, result: job.result, hit: hit, hits: if fragments { cache.fragment_hits } else { cache.call_hits } };
}

fn parity(code: source::Code&, fragments: bool, limits: source::Limits, fault: source::Fault, slice: i64 = 512, cached: bool = true) -> bool {
    let a = observe(code, false, fragments, limits, slice, cached);
    let b = observe(code, true, fragments, limits, slice, cached);
    assert(a.fault == fault && b.fault == fault && a.function == b.function && a.pc == b.pc);
    assert(a.work == b.work && a.steps == b.steps && a.result == b.result);
    return b.hit;
}

fn example(script: const u8[:], hit: bool, fragments: bool = false, minimum: i64 = 1) {
    var tree = js::Tree { inherited_strict: true };
    var data: u8[>..] = [];
    assert(js::compile(tree, script, data));
    var code = source::Code {};
    assert(source::load_bytes(code, data));
    let full = observe(code, false, fragments, source::Limits {});
    let exact = parity(code, fragments, source::Limits { work: full.work, steps: full.steps }, source::Fault.None);
    if hit { assert(exact); }
    let unlimited = source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff };
    let hot = parity(code, fragments, unlimited, source::Fault.None);
    if hit {
        assert(hot);
        if minimum > 1 { assert(observe(code, true, fragments, unlimited).hits >= minimum); }
    }
    parity(code, fragments, source::Limits {}, source::Fault.None, 3);
    parity(code, fragments, source::Limits {}, source::Fault.None, 512, false);
    // Cut inside the property probe or comparison and after native return.
    for cut in 0..full.work {
        parity(code, fragments, source::Limits { work: cut }, source::Fault.WorkLimit);
    }
    parity(code, fragments, source::Limits { steps: full.steps - 1 }, source::Fault.InstructionLimit);
}
// Numeric call recording also runs with an unopened native cache.
fn loop_probe(script: const u8[:], expected: bool) {
    var tree = js::Tree { inherited_strict: true };
    var data: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, script, data) && source::load_bytes(code, data));
    let a = observe(code, false, false, source::Limits {}, 4096);
    let b = observe(code, false, false, source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff }, 4096);
    assert(a.fault == source::Fault.None && b.fault == a.fault && b.result == a.result);
    if a.traced || b.traced != expected || a.work != b.work || a.steps != b.steps {
        print(script, " finite=", a.work, "/", a.steps, " trace=", a.traced, " unlimited=", b.work, "/", b.steps, " trace=", b.traced);
        abort("numeric call-loop metering mismatch");
    }
}
// Reuse both dispatcher caches at the same PC and shape number with
// different slot order. A stale position would give 33 instead of 44.
fn realm_read(script: const u8[:], loops: source::LoopCache&, cache: jit::Cache&) -> source::Value {
    var tree = js::Tree { inherited_strict: true };
    var data: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, script, data) && source::load_bytes(code, data));
    var h = source::Heap { code: code };
    assert(source::initialize(h));
    h.shape_sites_cache.resize(source::shape_sites, source::ShapeSite {});
    h.dictionary_sites.resize(source::shape_sites, 0);
    var job = source::Job { heap: h, inline_calls: true };
    assert(source::start(job, source::closure(h, 0, []), []));
    assert(source::run_application(job, 512, loops, cache) == tiny::Outcome.Complete);
    return job.result;
}
fn probes(calls: bool, fragments: bool) {
    var loops = source::LoopCache {};
    var cache = jit::Cache {};
    assert(realm_read("({a:11,b:22}).a", loops, cache) == source::number(11));
    assert(realm_read("({b:33,a:44}).a", loops, cache) == source::number(44));
    switch_limits(calls, false);
    switch_limits(calls, true);
    switch_limits(calls, false, true);
    // Reuse the same read site after a guard stops matching.
    example("((f)=>f([3])+f(Object.seal([4]))+f(Object.setPrototypeOf([5],null)))(a=>a[0])", calls);
    example("((f)=>{let n=0,a=[4]; f(a); Object.defineProperty(a,0,{get(){return ++n}}); return f(a)+n})(a=>a[0])", calls);
    example("((f)=>f([1])+f(Object.setPrototypeOf([,],{0:2})))(a=>a[0])", calls);
    // Keep a profitable prefix before a charged lookup.
    example("((a,i)=>{let j=i+1;let k=j+1;return a[k]+1})(Object.freeze([1,2,3]),0)", fragments, true);
    example("((f)=>f(3)+f(true)+f(null)+f(undefined)+f({})+f(f))(x=>typeof x==='string' || typeof x==='number')", fragments, true);
    example("((f)=>f(3)+f(true)+f(null)+f(undefined)+f({})+f(f))(x=>typeof x==='number')", calls, false, 6);
    example("((f)=>f([1])+f([true])+f([undefined]))(a=>typeof a[0]==='number')", calls);
    example("((f)=>f(1)+f(new Proxy(function(){},{})))(x=>typeof x==='number')", calls);
    loop_probe("(a=>{let i=0,s=0;while(i<12){s+=a[0]+a.length;i++}return s})([3])", true);
    loop_probe("(a=>{let i=0,s=0;while(i<12){s+=a[0]+a.length;i++}return s})(Object.seal([3]))", false);
    loop_probe("(f=>{let i=0,s=0;while(i<12){s+=f.call(null,i);i++}return s})(function(x){return arguments.length+x})", true);
    example("(x => typeof x === 'number')(3)", calls);
    example("((f) => f(3) === f(undefined))(x => typeof x === 'number')", calls);
    example("(function(x){ return arguments.length })(4)", calls);
    example("((f,x) => f.call(null,x))(x => x + 1, 2)", calls);
    example("((a,i) => a[i] + a.length + 1)([3],0)", calls);
    example("((a,i) => a[i] + a.length + 1)([3],0)", fragments, true);
    example("((f,x) => f(x)+f(x)+1)(x => typeof x === 'number',3)", fragments, true);
    example("((a,i) => a[i])(Object.seal([3]),0)", false);
    example("((a,i) => a[i] + a.length + 1)(Object.setPrototypeOf([3],null),0)", false, true);
    // An array iterator's cursor costs one more than the fused steps.
    example("(()=>{ let v=0; for (let x of [1,2]) v+=x; return v; })()", false);
    example("((f,x)=>f(x)+f(x))(x=>typeof x === 'string',3)", calls);
    example("((f,x)=>f(x)+f(x))(x=>x['prop'],{prop:2})", calls);
    example("((f,x)=>f(x)+f(x))(x=>x['0'],[3])", false);
    example("((a,i)=>a[i]+a.length+1)(Object.freeze([3]),0)", false, true);
    example("((f,x)=>{try{return f(x)}catch(e){return 3}})(x=>{throw x},2)", false);
    // The untaken call makes the frame checked at 305 slots, so the
    // interpreter must allocate the strict arguments object there.
    var script: u8[>..] = [];
    script.append("(function(x){if(x)return arguments.length;return x(");
    for _ in 350 { script.append("0,"); }
    script.append("0);})(true)");
    var tree = js::Tree { inherited_strict: true };
    var data: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, script, data) && source::load_bytes(code, data));
    parity(code, false, source::Limits { stack: 305 }, source::Fault.None);
    parity(code, false, source::Limits { frames: 1 }, source::Fault.StackLimit);
    parity(code, false, source::Limits { stack: 2 }, source::Fault.StackLimit);
}
// A cache can be reused after a host changes the limits between
// slices, including when a numeric call trace is suspended.
fn switch_limits(native: bool, steps: bool, single_step: bool = false) {
    var tree = js::Tree { inherited_strict: true };
    var data: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, "(f=>{let i=0,s=0;while(i<2000){s+=f.call(null,i);i++}return s})(function(x){return arguments.length+x})", data));
    assert(source::load_bytes(code, data));
    var heap = source::Heap { code: code };
    assert(source::initialize(heap));
    heap.shape_sites_cache.resize(source::shape_sites, source::ShapeSite {});
    heap.dictionary_sites.resize(source::shape_sites, 0);
    var job = source::Job { heap: heap, inline_calls: true };
    assert(source::start(job, source::closure(heap, 0, []), []));
    heap.work = 0;
    heap.limits.steps = 0x7fffffffffffffff; heap.limits.work = 0x7fffffffffffffff;
    var loops = source::LoopCache { native_enabled: native };
    var cache = jit::Cache {};
    if native {
        jit::open(cache); cache.report = false; cache.call_spare = 1048576;
        cache.route.resize(jit::route_count, source::hot_call);
    }
    defer { jit::close(cache); }
    assert(source::run_application(job, 8192, loops, cache) == tiny::Outcome.Yielded);
    assert(loops.inline_ready && loops.scratch[0].trace.calls && loops.scratch[0].trace.committed >= 4096);
    if native { assert(cache.functions.len > 0); }
    if single_step {
        let before = job.steps;
        assert(source::run_application(job, 1, loops, cache) == tiny::Outcome.Yielded);
        assert(job.steps == before + 1 && !loops.inline_ready);
        return;
    }
    if steps { heap.limits.steps = job.steps + 513; }
    else { heap.limits.work = heap.work + 513; }
    let expected = observe(code, false, false, heap.limits, 8192);
    assert(!jit::advance(cache, loops, job, 1048576));
    assert(source::run_application(job, 8192, loops, cache) == tiny::Outcome.Failed);
    assert(!loops.inline_ready && cache.functions.len == 0);
    assert(job.fault == (if steps { source::Fault.InstructionLimit } else { source::Fault.WorkLimit }));
    assert(heap.work <= heap.limits.work && job.steps <= heap.limits.steps);
    assert(job.fault == expected.fault && job.fault_function == expected.function && job.fault_pc == expected.pc);
    assert(job.steps == expected.steps && heap.work == expected.work);
}
