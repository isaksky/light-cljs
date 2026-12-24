import std;
import .vm;
import .source_vm;
import .numeric_loop;
import .export_schema;

// for (;;) { a[i] = i; b.length; ++i; } The store is PC 3. The
// length probe costs six more units, settled after the store.
let trip = 12;
let limit = 0x7fffffffffffffff;
fn begin(job: source::Job&, loops: source::LoopCache&, warm: bool) -> source::Value {
    let h .= job.heap;
    h.limits = source::Limits { work: limit, steps: limit };
    h.constants.push(source::key_named(h, "length"));
    let f = source::allocate(h, source::Node { kind: node_kind::Closure });
    let a = source::allocate(h, source::Node { kind: node_kind::Array });
    let b = source::allocate(h, source::Node { kind: node_kind::Array });
    assert(source::start(job, f, [a, source::number(0), b]));
    if warm && job.inline_calls {
        assert(source::start_inline(loops, job, 0, h.code.functions[0], 0));
        let t .= loops.scratch[0].trace;
        assert(t.output == a.id() && t.steps == trip && t.extra == 6);
    }
    return a;
}
fn written(job: source::Job&, a: source::Value, n: i64) {
    assert(job.heap.fault == source::Fault.None && !job.effect_pending && job.writes.len == 0);
    let row .= source::node(job.heap, a.id());
    assert(row.length == n);
    for i in n { assert(source::array_slot(job.heap, row, i) == source::number(i)); }
    assert(source::retire(job));
}

fn check(code: source::Code&, record: bool, cached: bool, trips: i64, short: bool) {
    var h = source::Heap { code: code };
    if cached { h.shape_sites_cache.resize(source::shape_sites, source::ShapeSite {}); }
    var job = source::Job { heap: h, inline_calls: record };
    var loops = source::LoopCache { realm: h.identity };
    var backend = source::Portable {};
    // A suspended recording can start a slice below the 256 units needed
    // to record at a backedge. The long case records there after two trips
    // with no change of balance mid-run.
    let warm = trips < 32;
    let a = begin(job, loops, warm);
    // A cached tail grows by one. Without the cache the first allocation
    // costs four and the fifth store copies four rows into eight.
    let stores = if cached { trips } else { [0, 4, 5, 6, 7, 19][trips] };
    let steps = trips * trip;
    let work = steps + 6 * trips + stores - (if short { 1 } else { 0 });
    h.work = limit - work;
    let outcome = source::run_application(job, steps, loops, backend);
    assert(loops.entries[0] == (if record { 0 } else { -1 }));
    if record {
        let warmup = if warm { 0 } else { 2 * trip };
        assert(loops.scratch[0].trace.committed == steps - warmup - (if short { trip } else { 0 }));
    }
    assert(h.work == limit && job.locals[1] == source::number(trips));
    assert(job.operands.len == 0 && job.frames[0].function == 0);
    if short {
        assert(outcome == tiny::Outcome.Failed && job.fault == source::Fault.WorkLimit);
        assert(job.steps == steps - 1 && job.fault_function == 0 && job.fault_pc == trip - 1 && job.frames[0].pc == trip - 1);
    } else {
        assert(outcome == tiny::Outcome.Yielded && job.steps == steps && job.frames[0].pc == 0);
        assert(job.fault == source::Fault.None && job.fault_pc == -1);
        assert(source::run_application(job, 1, loops, backend) == tiny::Outcome.Failed);
        assert(job.fault == source::Fault.WorkLimit && job.fault_function == 0 && job.fault_pc == 0);
        assert(job.steps == steps && h.work == limit);
    }
    written(job, a, trips);
}

// Leave the fifth store exactly twelve units after its instruction,
// or eleven so the helper must fail without touching the array.
fn store_cut(code: source::Code&, record: bool, pc: i64, split: bool, cancel: bool) {
    var h = source::Heap { code: code };
    var job = source::Job { heap: h, inline_calls: record };
    var loops = source::LoopCache { realm: h.identity };
    var backend = source::Portable {};
    let a = begin(job, loops, true);
    let prefix = 4 * trip;
    h.work = limit - (prefix + 4 * 6 + 7) - (if pc == 3 { 15 } else { 16 });
    if split {
        assert(source::run_application(job, prefix, loops, backend) == tiny::Outcome.Yielded);
        assert(job.frames[0].pc == 0 && loops.inline_ready == record);
        assert(source::run_application(job, pc, loops, backend) == tiny::Outcome.Yielded);
        assert(job.steps == prefix + pc && job.frames[0].pc == pc && job.fault == source::Fault.None);
        assert(job.operands.len == (if pc == 3 { 3 } else { 1 }));
        assert(h.work == limit - (if pc == 3 { 12 } else { 0 }));
    }
    if cancel {
        assert(source::cancel(job) && job.fault == source::Fault.Cancelled);
        assert(job.steps == prefix + pc && h.work == limit - (if pc == 3 { 12 } else { 0 }));
    } else {
        assert(source::run_application(job, 5 * trip, loops, backend) == tiny::Outcome.Failed);
        assert(job.fault == source::Fault.WorkLimit && job.steps == prefix + 4);
        assert(h.work == limit - (if pc == 3 { 11 } else { 0 }));
    }
    assert(job.fault_function == 0 && job.fault_pc == pc && job.status == tiny::Status.Failed);
    assert(job.locals[1] == source::number(4));
    written(job, a, if pc == 3 { 4 } else { 5 });
}

// A sparse write into a dense array with large length must exit the trace
// cleanly before mutating the heap and match portable dispatch exactly.
fn sparse_cut(code: source::Code&, record: bool) -> i64 {
    var h = source::Heap { code: code };
    var job = source::Job { heap: h, inline_calls: record };
    var loops = source::LoopCache { realm: h.identity };
    var backend = source::Portable {};
    h.limits = source::Limits { work: limit, steps: limit };
    h.constants.push(source::key_named(h, "length"));
    let f = source::allocate(h, source::Node { kind: node_kind::Closure });
    let a = source::allocate(h, source::Node { kind: node_kind::Array, length: 5000 });
    let b = source::allocate(h, source::Node { kind: node_kind::Array });
    assert(source::start(job, f, [a, source::number(2000), b]));
    if record {
        assert(source::start_inline(loops, job, 0, h.code.functions[0], 0));
        let t .= loops.scratch[0].trace;
        assert(t.output == a.id() && t.steps == trip && t.extra == 6);
    }
    let outcome = source::run_application(job, 2 * trip, loops, backend);
    assert(outcome == tiny::Outcome.Yielded && job.fault == source::Fault.None);
    assert(job.steps == 2 * trip && job.locals[1] == source::number(2002));
    if record { assert(loops.scratch[0].trace.committed == 0); }
    assert(source::node(h, a.id()).initialized() && source::node(h, a.id()).length == 5000);
    let v0, f0 = source::own_element(h, a, 2000);
    let v1, f1 = source::own_element(h, a, 2001);
    assert(f0 && v0 == source::number(2000) && f1 && v1 == source::number(2001));
    let work = h.work;
    assert(source::retire(job));
    return work;
}

fn main() {
    var code = source::Code {};
    code.functions.push(source::Function { start: 0, count: trip, constants: 0, children: 0, params: 3, locals: 3, captures: 0, strict: true });
    var ops: source::Op[>..] = [];
    for op, i in [opcode::GetLocal, opcode::GetLocal, opcode::GetLocal, opcode::PutElemStrict, opcode::Pop,
        opcode::GetLocal, opcode::GetField, opcode::Pop, opcode::GetLocal, opcode::Inc, opcode::SetLocal, opcode::Jump] {
        ops.push(source::Op { code: op as u8, arg: [0, 1, 1, 0, 0, 2, 0, 0, 1, 0, 1, 0][i] as u32,
            offset: 0, start: 0, end: 0, depth: [0, 1, 2, 3, 1, 0, 1, 1, 0, 1, 1, 0][i] as i32 });
    }
    source::install_ops(code, ops);
    assert(sparse_cut(code, false) == sparse_cut(code, true));
    for record in [false, true] {
        for pc in [3, 4] {
            store_cut(code, record, pc, false, false);
            store_cut(code, record, pc, true, false);
            store_cut(code, record, pc, true, true);
        }
        for short in [false, true] {
            for trips in [1, 2, 5, 32] { check(code, record, true, trips, short); }
            for trips in [1, 2, 5] { check(code, record, false, trips, short); }
        }
    }
}
