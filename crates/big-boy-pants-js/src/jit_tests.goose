// From crates/big-boy-pants-js:
// goose build --debug src/jit_tests.goose -o /tmp/jit-tests && BBP_JIT=verify /tmp/jit-tests
import std;
import .vm;
import .source_vm;
import .export_schema;
import .jit;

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

fn main() {
    var code = source::Code {};
    code.functions.push(source::Function { start: 0, count: 4, constants: 0, children: 0, params: 2, locals: 2, captures: 0, strict: true });
    code.functions.push(source::Function { start: 4, count: 4, constants: 0, children: 0, params: 1, locals: 1, captures: 0, strict: true });
    for op, i in [opcode::GetLocal, opcode::GetLocal, opcode::Call, opcode::Return, opcode::GetLocal, opcode::Const, opcode::Add, opcode::Return] {
        code.ops.push(source::Op { code: op as u8, arg: [0, 1, 1, 0, 0, 0, 0, 0][i] as u32, offset: 0, start: 0, end: 0, depth: [0, 1, 2, 1][i % 4] as i32 });
    }
    source::decode(code);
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
    jit::close(cache);
}
