// From crates/big-boy-pants-js:
// goose build --debug src/jit_tests.goose -o /tmp/jit-tests && BBP_JIT=verify /tmp/jit-tests
import std;
import .vm;
import .source_vm;
import .export_schema;
import .jit;
import .js_lower;
import .property_cache;
import .compiler_intrinsics;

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

// The installed CellOf and its four-instruction body agree on null.
// Only a real activation pays for the body, local and saved arguments.
struct CallMeter {
    used: i64, steps: i64, work: i64, status: tiny::Status, fault: source::Fault, function: i64, pc: i64,
}
fn call_meter<Backend>(h: source::Heap&, backend: Backend&, target: source::Value, args: const source::Value[:], fuel: i64, remaining: i64 = -1) -> CallMeter {
    var job = source::Job { heap: h, inline_calls: true }; var loops = source::LoopCache {};
    h.work = 0;
    assert(source::start(job, target, args));
    h.work = if remaining < 0 { 0 } else { h.limits.work - remaining };
    let before = h.work;
    let used = source::execute(job, fuel, loops, backend);
    if job.status == tiny::Status.Ready {
        // This cut leaves the intrinsic's result in its caller, before Return.
        assert(job.operands.len == 1 && job.operands[0].is_undefined());
        assert(source::cancel(job) && job.fault == source::Fault.Cancelled);
    }
    assert(job.result.is_undefined());
    let result = CallMeter { used, job.steps, h.work - before, job.status, job.fault, job.fault_function, job.fault_pc };
    assert(source::retire(job));
    return result;
}

fn install_table(h: source::Heap&) -> source::Value {
    assert(source::initialize(h));
    var init = source::Job { heap: h };
    assert(source::start(init, source::closure(h, 0, []), []));
    assert(source::run(init, -1) == tiny::Outcome.Complete);
    let table = init.result; assert(source::retire(init));
    source::install_intrinsics(h, table);
    h.shape_sites_cache.resize(source::shape_sites, source::ShapeSite {});
    h.dictionary_sites.resize(source::shape_sites, 0);
    return table;
}

fn predicate_miss(h: source::Heap&, cache: jit::Cache&, run: source::Value, args: const source::Value[:], method: bool, prefix: i64, pc: i64, expected: CallMeter) {
    var portable = source::Portable {}; let frames = h.limits.frames;
    // With insufficient frame headroom the same installed closure
    // must enter its body, even on the final instruction of a slice.
    h.limits.frames = 16;
    let miss = call_meter(h, portable, run, args, 256);
    assert(miss.steps == expected.steps + 4 && miss.work == expected.work + 7);
    var fallback = source::Job { heap: h, inline_calls: true }; var cold = source::LoopCache {};
    assert(source::start(fallback, run, args)); h.work = 0;
    assert(source::execute(fallback, prefix + 1, cold, cache) == prefix + 1);
    assert(fallback.frames.len == 2 && fallback.frames[0].pc == pc + 1);
    let frame = fallback.frames[1]; let body = h.code.functions[frame.function];
    assert(frame.callee == args[0] && frame.pc == body.start && frame.argument_count == 2);
    assert(frame.receiver == (if method { source::number(42) } else { source::js_undefined() }));
    let first = frame.local_base + body.locals;
    assert(fallback.locals[first].is_null() && fallback.locals[first + 1] == source::number(6));
    assert(source::execute(fallback, 256, cold, cache) + prefix + 1 == miss.used);
    assert(fallback.status == tiny::Status.Complete && fallback.result.is_undefined());
    assert(fallback.steps == miss.steps && h.work == miss.work && source::retire(fallback));
    h.limits.frames = frames;
}

fn method_limits(h: source::Heap&, cache: jit::Cache&, run: source::Value, args: const source::Value[:], start: i64) {
    var portable = source::Portable {};
    // Load, Dup, GetNamed and the four-unit lazy name probe.
    // With a field cache Dup can fuse the same read.
    for cached in [false, true] {
        if cached { h.field_cache.resize(source::field_sites, source::FieldSite {}); }
        let edge = call_meter(h, portable, run, args, 256, 7);
        assert(edge.fault == source::Fault.WorkLimit && edge.steps == 3);
        assert(edge.work == 7 && edge.used == 4 && edge.pc == start + 3);
        assert(call_meter(h, cache, run, args, 256, 7) == edge);
        // One unit short, the probe fails at GetNamed without debiting four.
        let short = call_meter(h, portable, run, args, 256, 6);
        assert(short.fault == source::Fault.WorkLimit && short.steps == 3);
        assert(short.work == 3 && short.used == 3 && short.pc == start + 2);
        assert(call_meter(h, cache, run, args, 256, 6) == short);
    }
    // A simultaneous slice cut wins over the next instruction fault.
    var job = source::Job { heap: h, inline_calls: true }; var loops = source::LoopCache {};
    h.work = 0; assert(source::start(job, run, args));
    h.work = h.limits.work - 7;
    assert(source::run_application(job, 3, loops, cache) == tiny::Outcome.Yielded);
    assert(job.steps == 3 && h.work == h.limits.work && job.frames[0].pc == start + 3);
    assert(source::run_application(job, 1, loops, cache) == tiny::Outcome.Failed);
    assert(job.fault == source::Fault.WorkLimit && job.fault_pc == start + 3 && job.steps == 3);
    assert(source::retire(job));
    h.field_cache.clear();
}

// Both backends share numeric recording. Finite limits disable call loops.
fn numeric_predicate(h: source::Heap&, repeat: source::Value, f: source::Value, trace: bool) {
    let full = h.limits;
    var portable = source::Portable {};
    var steps: i64 = 0; var work: i64 = 0;
    for unlimited in [false, true] {
        h.limits = if unlimited { full } else { source::Limits {} };
        var job = source::Job { heap: h, inline_calls: true }; var loops = source::LoopCache {};
        assert(source::start(job, repeat, [f])); h.work = 0;
        assert(source::run_application(job, 4096, loops, portable) == tiny::Outcome.Complete);
        assert(job.result == source::number(12));
        var recorded = false;
        for header in loops.entries { if header >= 0 { recorded = true; } }
        assert(recorded == (unlimited && trace));
        if unlimited { assert(job.steps == steps && h.work == work); }
        else { steps = job.steps; work = h.work; }
        assert(source::retire(job));
    }
}

fn installed_calls(method: bool) {
    let call = if method { "f.call(42,null,g(1)+2+3)" } else { "f(null,g(1)+2+3)" };
    // Exactly nine actuals after forwarding can still take the intrinsic.
    let probe = if method { "f.call(42,null,1,2,3,4,5,6,7,8)" } else { "f(null)" };
    let script = str("({run:(f,g)=>", call, ",outer:(run,f,g)=>run(f,g),id:x=>x,cellOf:v=>void v,",
        "repeat:f=>{let i=0;while(i<12){", probe, ";i++}return i},",
        "wide:f=>{let i=0;while(i<12){f.call(42,null,1,2,3,4,5,6,7,8,9);i++}return i}})");
    var tree = js::Tree { inherited_strict: true }; var data: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, script, data) && source::load_bytes(code, data));
    let full = source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff };
    var h = source::Heap { code: code, limits: full };
    let table = install_table(h);
    let run = source::binding(h, table, "run"); let outer = source::binding(h, table, "outer");
    let id = source::binding(h, table, "id"); let f = source::binding(h, table, "cellOf");
    assert(h.intrinsics[f.id()] == source::Intrinsic.CellOf);
    let other = source::closure(h, source::node(h, f.id()).function, []);
    let fid = source::node(h, run.id()).function; let row = code.functions[fid];
    let pc = row.start + row.count - 2;
    assert(source::op_code(code, pc) == (if method { opcode::CallMethod } else { opcode::Call }));
    assert(source::op_code(code, pc + 1) == opcode::Return);
    // The two steps of id and its two activation units belong to the prefix.
    let prefix = pc - row.start + 2;
    var portable = source::Portable {};
    for fragments in [true, false] {
        let target = if fragments { run } else { outer };
        var args: source::Value[..3] = [];
        if !fragments { args.push(run); }
        let slot = args.len; args.push(f); args.push(id);
        for train_plain in [false, true] {
            var cache = jit::Cache {}; jit::open(cache); cache.report = false;
            defer { jit::close(cache); }
            if !cache.calls_enabled || fragments && !cache.fragments_enabled { continue; }
            cache.call_spare = 1048576;
            if fragments { cache.sites.resize(source::fragment_sites, source::fragment_warmup); }
            else { cache.route.resize(jit::route_count, source::hot_call); }
            if train_plain {
                // A page for the same function outside the binding table must miss on f.
                args[slot] = other;
                let plain = call_meter(h, portable, target, args, 256);
                assert(call_meter(h, cache, target, args, 256) == plain);
                assert((if fragments { cache.fragment_hits } else { cache.call_hits }) == 1);
                args[slot] = f;
            }
            let expected = call_meter(h, portable, target, args, 256);
            assert(expected.status == tiny::Status.Complete && expected.steps == expected.used);
            assert(call_meter(h, cache, target, args, 256) == expected);
            assert(cache.call_hits == (if train_plain && !fragments { 1 } else { 0 }));
            if fragments && !train_plain {
                assert(expected.steps == prefix + 2 && expected.work == expected.steps + 2 + (if method { 4 } else { 0 }));
                assert(cache.fragment_hits == 1 && cache.fragments[0].next == pc && cache.fragments[0].steps == prefix);
                // The old fragment fit with this fuel but left no room for Return.
                assert(call_meter(h, cache, run, args, prefix + 5) == expected);
                let cut = call_meter(h, portable, run, args, prefix + 1);
                assert(cut.fault == source::Fault.Cancelled && cut.function == fid && cut.pc == pc + 1);
                assert(call_meter(h, cache, run, args, prefix + 1) == cut);
                predicate_miss(h, cache, run, args, method, prefix, pc, expected);
                if method {
                    method_limits(h, cache, run, args, row.start);
                } else {
                    // Work fits the prefix exactly. Dispatch must stop before Call.
                    let low = call_meter(h, portable, run, args, 256, prefix + 2);
                    assert(low.fault == source::Fault.WorkLimit && low.pc == pc && low.used == prefix + 1);
                    let hits = cache.fragment_hits;
                    assert(call_meter(h, cache, run, args, 256, prefix + 2) == low);
                    assert(cache.fragment_hits == hits + 1);
                }
            }
        }
    }
    h.work = 0;
    numeric_predicate(h, source::binding(h, table, "repeat"), f, false);
    if method { numeric_predicate(h, source::binding(h, table, "wide"), f, true); }
}

fn main() {
    installed_calls(false); installed_calls(true);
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
fn recursive_calls() {
    let script = "({cellOf:v=>void v,via:(r,n)=>void r(n),run:function r(n,f){if(n===2)return f(null,r(1));if(n===1){r(0);return r(0)}return 1}})";
    var tree = js::Tree { inherited_strict: true }; var data: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, script, data) && source::load_bytes(code, data));
    let full = source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff };
    var h = source::Heap { code: code, limits: full };
    let table = install_table(h);
    let run = source::binding(h, table, "run"); let via = source::binding(h, table, "via");
    let f = source::binding(h, table, "cellOf");
    assert(h.intrinsics[f.id()] == source::Intrinsic.CellOf);
    var portable = source::Portable {};
    let args = [source::number(2), f];
    let expected = call_meter(h, portable, run, args, 46);
    assert(expected.status == tiny::Status.Complete && expected.steps == 38 && expected.work == 47);
    for fragments in [true, false] {
        var cache = jit::Cache {}; jit::open(cache); cache.report = false;
        defer { jit::close(cache); }
        if !cache.calls_enabled || fragments && !cache.fragments_enabled { continue; }
        cache.call_spare = 1048576;
        if fragments {
            // A 45-step prefix would count both leaves in full and yield before Return.
            cache.sites.resize(source::fragment_sites, source::fragment_warmup);
            assert(call_meter(h, cache, run, args, 46) == expected);
            assert(cache.fragment_hits == 1 && cache.fragments[0].steps == 8 && cache.fragments[0].nested == 0);
            assert(call_meter(h, cache, run, args, 256) == expected);
            let cut = call_meter(h, portable, run, args, expected.steps - 1);
            assert(cut.fault == source::Fault.Cancelled && cut.function == source::node(h, run.id()).function);
            assert(call_meter(h, cache, run, args, expected.steps - 1) == cut);
        } else {
            // Train a whole page on r(0) from another caller. The first self-call
            // must still seed reuse for the second, even on an existing page.
            cache.route.resize(jit::route_count, source::hot_call);
            let leaf = [run, source::number(0)]; let pair = [run, source::number(1)];
            assert(call_meter(h, cache, via, leaf, 256) == call_meter(h, portable, via, leaf, 256));
            assert(cache.call_hits == 1);
            let reuse = call_meter(h, portable, via, pair, 256);
            assert(call_meter(h, cache, via, pair, 256) == reuse && cache.call_hits == 1);
            // Recording r(1) itself must also stop at its nested self-call.
            jit::drop_calls(cache); cache.route.resize(jit::route_count, source::hot_call);
            assert(call_meter(h, cache, via, pair, 256) == reuse && cache.call_hits == 1);
            jit::drop_calls(cache); cache.route.resize(jit::route_count, source::hot_call);
            h.limits = source::Limits {};
            let finite = call_meter(h, portable, via, pair, 256);
            assert(finite.steps == reuse.steps + 9 && call_meter(h, cache, via, pair, 256) == finite);
            assert(cache.call_hits == 2);
        }
    }
}

fn recursive_loop(script: const u8[:], traced: bool) {
    var tree = js::Tree { inherited_strict: true }; var data: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, script, data) && source::load_bytes(code, data));
    let full = source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff };
    // Both backends record calls. Keep the control below the loop threshold
    // while completing in one slice so its memo remains live.
    let a = observe(code, false, false, full, 255);
    let b = observe(code, false, false, full, 4096);
    assert(a.fault == source::Fault.None && a.steps < 255 && !a.traced && b.traced == traced);
    assert(a.fault == b.fault && a.steps == b.steps && a.work == b.work && a.result == b.result);
}
fn probes(calls: bool, fragments: bool) {
    recursive_calls();
    // Numeric recording can reach a self-call through a captured binding.
    recursive_loop("(()=>{let r=n=>{if(n===1){r(0);return r(0)}return 1};let i=0;while(i<4){r(1);i++}return i})()", false);
    // Warm the loop outside recursion. Its next entry must preserve the
    // read-only check that blocks further reuse at the backward jump.
    recursive_loop("(()=>{let id=x=>x;function r(n){if(n===2){r(1);r(0);return r(0)}var i=0;while(i<n){id(i);i++}return 1}r(3);return r(2)})()", true);
    // The first backedge blocks reuse. Recording on the second would
    // leave dispatch and let the second r(0) skip its body.
    recursive_loop("(()=>{let id=x=>x;function r(n){if(n===4){r(3);r(0);return r(0)}var i=0;while(i<n){id(i);i++}return 1}return r(4)})()", false);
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
