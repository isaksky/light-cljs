import std;
import .program;
import .source_vm;
import .vm;
import .heap_program;
import .snapshot;
import dictionary;

fn decode(code: source::Code&, bytes: const u8[:]) {
    var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
    assert(source::load(code, image));
}
// Everything same_state compares, flattened so the two differential sides of
// one logical session image can run in separate thread programs, each with
// its own heap (light-cljs-794).
struct State {
    thrown:     bool = false, status: tiny::Status = tiny::Status.Ready, steps: i64 = 0, claimed: bool = false, fault: source::Fault = source::Fault.None, fault_pc: i64 = -1, fault_function: i64 = -1,
    registered: bool = false, live_jobs: i64 = 0, result: u8[] = [], frames: u8[] = [], locals: u8[] = [], operands: u8[] = [], writes: u8[] = [],
    nodes:      u8[] = [], values: u8[] = [], properties: u8[] = [], units: u16[] = [], latin1: u8[] = [], identity: i64 = 0, work: i64 = 0, heap_fault: source::Fault = source::Fault.None,
    shapes:     u8[] = [], accessors: u8[] = [], keys: u8[] = [],
    // Continuations and promise jobs (light-cljs-790).
    conts: u8[] = [], queue: u8[] = [], draining: bool = false, entry: u8[] = [], handlers: u8[] = [],
    // The global lexical record (light-cljs-824).
    lexicals: u8[] = [],
    // The template objects by site (light-cljs-862).
    templates: u8[] = [],
    // The Math.random stream's state (light-cljs-901).
    random: u64 = 0,
}
fn state(a: source::Job&) -> State {
    return State {
        thrown:     a.thrown, status: a.status, steps: a.steps, claimed: a.claimed, fault: a.fault, fault_pc: a.fault_pc, fault_function: a.fault_function,
        registered: a.registered, live_jobs: a.heap.live_jobs, result: source::plain_rows([a.result]), frames: source::plain_rows(a.frames), locals: source::plain_rows(a.locals), operands: source::plain_rows(a.operands), writes: source::plain_rows(a.writes),
        nodes:      source::plain_nodes(a.heap.nodes, a.heap.extras), values: source::plain_rows(a.heap.values), properties: source::plain_rows(a.heap.properties), units: copy(a.heap.units), latin1: copy(a.heap.latin1), identity: a.heap.identity, work: a.heap.work, heap_fault: a.heap.fault,
        shapes:     source::plain_rows(a.heap.shapes), accessors: source::plain_rows(a.heap.accessors), keys: str(bytes_of(a.heap.keys)),
        conts:      source::plain_rows(a.heap.conts), queue: source::plain_rows(a.queue[a.queue_head..]), draining: a.draining, entry: source::plain_rows([a.entry]), handlers: handler_rows(a.handlers),
        lexicals:   source::plain_rows([a.lexicals]), templates: str(bytes_of(a.templates)), random: a.heap.random,
    };
}
fn handler_rows(handlers: const source::Handler[:]) -> u8[] {
    var out: u8[>..] = [];
    for h in handlers { out.append(bytes_of([h.frame, h.pc, h.operands, h.locals])); out.push(source::handler_code(h.kind)); source::plain_bytes(h.value, out); }
    return copy(out);
}
fn same_state(a: const State&, b: const State&) {
    // Byte comparisons preserve NaNs and signed zero in every explicit field.
    assert(a.thrown == b.thrown && a.status == b.status && a.steps == b.steps && a.claimed == b.claimed && a.fault == b.fault && a.fault_pc == b.fault_pc && a.fault_function == b.fault_function);
    assert(a.registered == b.registered && a.live_jobs == b.live_jobs);
    assert(a.result == b.result);
    assert(a.frames == b.frames);
    assert(a.locals == b.locals);
    assert(a.operands == b.operands);
    assert(a.writes == b.writes);
    assert(a.nodes == b.nodes);
    assert(a.values == b.values);
    assert(a.properties == b.properties);
    assert(a.shapes == b.shapes && a.accessors == b.accessors && a.keys == b.keys);
    assert(a.conts == b.conts && a.queue == b.queue && a.draining == b.draining && a.entry == b.entry && a.handlers == b.handlers && a.lexicals == b.lexicals && a.templates == b.templates && a.random == b.random);
    assert(a.units[..] == b.units[..] && a.latin1[..] == b.latin1[..] && a.identity == b.identity && a.work == b.work && a.heap_fault == b.heap_fault);
}
struct Run { status: tiny::Status, steps: i64, identity: i64 = 0 }
// States that differ only in Latin-1 bytes are different states.
thread_fn latin1_state_differs(a: State, b: State) { same_state(a, b); }
fn latin1_state_check() {
    let a = State { latin1: [97, 98] }; let b = State { latin1: [97, 99] };
    assert(thread_wait(thread_spawn_contained(latin1_state_differs, copy(a), copy(a))));
    assert(!thread_wait(thread_spawn_contained(latin1_state_differs, copy(a), copy(b))));
}
// Global properties a script case runs over (light-cljs-824), defined
// before its job starts as Object.defineProperty would (the realm does not
// implement it yet): 1, `probe`, a configurable, enumerable accessor of the
// image's functions probeGet and probeSet; 2, `reserved` = 1, neither
// writable, enumerable nor configurable; 3, `reserved` = 1, writable and
// enumerable but not configurable. 4 to 6 are the getters the cases below
// name.
fn install(heap: source::Heap&, setup: i64) {
    if setup == 0 { return; }
    let global = heap.global.id();
    if setup == 1 {
        let k = source::key_named(heap, "probe"); let attrs = source::attr_enumerable() | source::attr_configurable();
        assert(source::define_own(heap, global, k, source::closure(heap, named_function(heap.code, "probeGet"), []), attrs, 1));
        assert(source::define_own(heap, global, k, source::closure(heap, named_function(heap.code, "probeSet"), []), attrs, 2));
    } else if setup == 4 {
        // `hooked`: an object whose Symbol.toPrimitive is an accessor with
        // hookGet as its getter (to-primitive-getter.js).
        let hooked = source::allocate(heap, source::Node { kind: node_kind::Object }); let attrs = source::attr_configurable();
        assert(source::define_own(heap, hooked.id(), source::symbol_value(well_known::ToPrimitive), source::closure(heap, named_function(heap.code, "hookGet"), []), attrs, 1));
        assert(source::define_own(heap, global, source::key_named(heap, "hooked"), hooked, source::attr_writable() | source::attr_configurable()));
    } else if setup == 5 {
        // `probe` on Number.prototype and String.prototype: an accessor of
        // probeGet and probeSet (primitive-receiver.js).
        let k = source::key_named(heap, "probe"); let attrs = source::attr_configurable();
        for t in [0, 1] {
            let proto = source::wrapper_prototype_row(t);
            assert(source::define_own(heap, proto, k, source::closure(heap, named_function(heap.code, "probeGet"), []), attrs, 1));
            assert(source::define_own(heap, proto, k, source::closure(heap, named_function(heap.code, "probeSet"), []), attrs, 2));
        }
    } else if setup == 6 {
        // instanceof's getters (instanceof-hooks.js): `prototype` on
        // Function.prototype, an accessor with protoGet as its getter, and
        // `hooked`, an ordinary object whose Symbol.hasInstance is an
        // accessor with hookGet as its getter.
        let attrs = source::attr_configurable();
        assert(source::define_own(heap, source::function_prototype_row(), source::key_named(heap, "prototype"), source::closure(heap, named_function(heap.code, "protoGet"), []), attrs, 1));
        let hooked = source::allocate(heap, source::Node { kind: node_kind::Object });
        assert(source::define_own(heap, hooked.id(), source::symbol_value(well_known::HasInstance), source::closure(heap, named_function(heap.code, "hookGet"), []), attrs, 1));
        assert(source::define_own(heap, global, source::key_named(heap, "hooked"), hooked, source::attr_writable() | source::attr_configurable()));
    } else if setup == 8 {
        // bind's metadata targets (bound-metadata.js, light-cljs-852):
        // closures of `target` whose own `length` and `name` are replaced.
        let attrs = source::attr_configurable(); let length = source::key_named(heap, "length"); let name = source::key_named(heap, "name");
        let names:   const u8[:][7] = ["getters", "throwing", "odd", "wide", "fraction", "nan", "negative"];
        let lengths: f64[7]         = [0, 0, 0, 1.0 / 0.0, 4.8, 0.0 / 0.0, -1.0 / 0.0];
        for global_name, i in names {
            let f = source::closure(heap, named_function(heap.code, "target"), []);
            assert(source::materialize_function(heap, f.id()));
            if i == 0 {
                assert(source::define_own(heap, f.id(), length, source::closure(heap, named_function(heap.code, "lenGet"), []), attrs, 1));
                assert(source::define_own(heap, f.id(), name, source::closure(heap, named_function(heap.code, "nameGet"), []), attrs, 1));
            } else if i == 1 {
                assert(source::define_own(heap, f.id(), length, source::closure(heap, named_function(heap.code, "lenThrow"), []), attrs, 1));
            } else if i == 2 {
                assert(source::define_own(heap, f.id(), length, source::text(heap, "3"), attrs) && source::define_own(heap, f.id(), name, source::number(7), attrs));
            } else {
                assert(source::define_own(heap, f.id(), length, source::number(lengths[i]), attrs));
            }
            assert(source::define_own(heap, global, source::key_named(heap, global_name), f, source::attr_writable() | source::attr_configurable()));
        }
    } else if setup == 9 {
        // The light-cljs runtime (`__lightNativeRuntime`, boot_runtime), for
        // the callbacks of mapv, a deferred map and swap!
        // (runtime-conversions.js, light-cljs-900).
        let rt = source::boot_runtime(heap);
        assert(rt.is_object());
    } else if setup == 7 {
        // for-of's @@iterator getter (for-of.js, light-cljs-843): `hooked`,
        // an ordinary object whose Symbol.iterator is an accessor with
        // hookGet as its getter.
        let hooked = source::allocate(heap, source::Node { kind: node_kind::Object });
        assert(source::define_own(heap, hooked.id(), source::symbol_value(well_known::Iterator), source::closure(heap, named_function(heap.code, "hookGet"), []), source::attr_configurable(), 1));
        assert(source::define_own(heap, global, source::key_named(heap, "hooked"), hooked, source::attr_writable() | source::attr_configurable()));
    } else {
        let k = source::key_named(heap, "reserved");
        assert(source::define_own(heap, global, k, source::number(1), if setup == 2 { 0 } else { source::attr_writable() | source::attr_enumerable() }));
    }
    assert(heap.fault == source::Fault.None);
}
// The function whose code is named `name`, which captures nothing.
fn named_function(code: const source::Code&, name: const u8[:]) -> i64 {
    for f, i in code.functions {
        if f.name_len != name.len || f.captures != 0 { continue; }
        var same = true;
        for c, j in name { if code.units[f.name_start + j] != c { same = false; } }
        if same { return i; }
    }
    abort("no function of that name");
    return -1;
}
// The uncut run: its result, fault, counts and identity, and its final
// state, in which every cut's side a must end too.
thread_fn check_run(bytes: u8[], expected: u8[], fault: source::Fault, setup: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap)); install(heap, setup);
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap, writable_code: code }; assert(source::start(job, entry, []));
    assert(source::run(job, -1) == (if fault == source::Fault.None { tiny::Outcome.Complete } else { tiny::Outcome.Failed }));
    assert(job.fault == fault);
    if fault == source::Fault.None {
        var output: u8[>..] = []; source::canonical(heap, job.result, output); assert(output[..] == expected);
    } else if fault == source::Fault.Unsupported {
        // The fault names the unimplemented opcode it stopped at.
        var text: u8[>..] = []; source::describe_fault(text, code, job); assert(text[..] == expected);
        assert(job.fault_opcode == source::op_code(code, job.fault_pc) && !job.thrown);
    } else if expected.len > 0 {
        // A named built-in step an UnsupportedOperand did not implement.
        var text: u8[>..] = []; source::describe_fault(text, code, job); assert(text[..] == expected);
    }
    assert(qput(Run { status: job.status, steps: job.steps, identity: heap.identity }));
    assert(qput(state(job)));
}
// One uncut run of `bytes` with limits.stack `stack` (0: the default) that
// completes with `expected`; 65,536 `next` calls pass the default
// instruction and work limits, so those are lifted (as conformance.goose
// lifts them).
thread_fn spread_limits(bytes: u8[], stack: i64, expected: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code, limits: source::Limits { steps: 1 << 40, work: 1 << 40 } }; assert(source::initialize(heap));
    if stack > 0 { heap.limits.stack = stack; }
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap, writable_code: code }; assert(source::start(job, entry, []));
    let outcome = source::run(job, -1);
    if outcome != tiny::Outcome.Complete { var fault: u8[>..] = []; source::describe_fault(fault, code, job); print("spread_limits: ", fault); }
    assert(outcome == tiny::Outcome.Complete);
    // The result is the ASCII text `expected`, canonical as UTF-16 units.
    var output: u8[>..] = []; source::canonical(heap, job.result, output);
    var want:   u8[>..] = []; want.append("utf16:[");
    for c, i in expected { if i > 0 { want.append(","); } format(want, c as i64); }
    want.append("]");
    if output[..] != want[..] { print("spread_limits: ", output); }
    assert(output[..] == want[..]);
}
// Budget cuts (light-cljs-801, light-cljs-927). For every cut c from 0 to the
// uncut run's steps, two fresh runs: side a stops after one in-place slice
// of c instructions and resumes to its end; side b runs c one-instruction
// slices and then the rest uncut. Their states when they started, at the cut
// and at their ends must be equal, and side a's end must be the uncut run's.
// A sweep lane runs both sides of a cut, one after the other on its renewed
// heap; lane i takes every sweep_lanes-th cut from i. With --sampled (the
// debug build in smoke.bb) a long image is cut at check_survey's points
// only; the native build cuts every instruction.
// Side a's states when it started, at the cut and at its end.
struct Sides { start: State, at: State, done: State }
fn cut_side(code: source::Code&, heap: source::Heap&, cut: i64, run: Run, fault: source::Fault) -> Sides {
    let e1 = source::closure(heap, 0, []);
    var a = source::Job { heap: heap, writable_code: code };
    assert(source::start(a, e1, []));
    let before = heap.work;
    assert(source::run(a, 0) == tiny::Outcome.Yielded && a.steps == 0 && heap.work == before);
    let start = state(a);
    source::run(a, cut);
    let at = state(a);
    assert(source::claim(a) == (a.status == tiny::Status.Ready));
    if a.claimed {
        assert(source::run(a, 1) == tiny::Outcome.Busy);
        source::run_claimed(a, 0);
    }
    source::run(a, -1); let done = state(a);
    assert(a.status == run.status && a.fault == fault && a.steps == run.steps);
    let stable = a.steps; source::run(a, -1); assert(a.steps == stable);
    assert(source::retire(a));
    return Sides { start: copy(start), at: copy(at), done: copy(done) };
}
// Side b of the same cut, one instruction a slice, against side a's states.
fn step_side(code: source::Code&, heap: source::Heap&, cut: i64, a: const Sides&) {
    let e2 = source::closure(heap, 0, []);
    var b = source::Job { heap: heap, writable_code: code };
    assert(source::start(b, e2, []));
    let started = state(b); same_state(a.start, started);
    for i in cut { source::run(b, 1); }
    let cut_b = state(b); same_state(a.at, cut_b);
    source::run(b, -1); let done_b = state(b); same_state(a.done, done_b);
    assert(source::retire(b));
}
// The sampled cuts of one image, in order.
struct Cuts { at: i64[] }
// The points a lane ran.
struct Swept { points: i64 }
thread_fn check_lane(bytes: u8[], run: Run, fault: source::Fault, setup: i64, done: State, lane: i64, lanes: i64, every: bool, cuts: i64[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; var heap = source::Heap { code: code }; var bindings: snapshot::Binding[>..] = [];
    var points: i64 = 0;
    var i = lane;
    while i < (if every { run.steps + 1 } else { cuts.len }) {
        let cut = if every { i } else { cuts[i] };
        // Differential executions of one logical session image: values carry
        // no session, so only the heap's arena label differs, and both sides
        // take the uncut run's.
        renew(code, heap, bindings, bytes, setup); heap.identity = run.identity;
        let a = cut_side(code, heap, cut, run, fault); same_state(done, a.done);
        renew(code, heap, bindings, bytes, setup); heap.identity = run.identity;
        step_side(code, heap, cut, a);
        points += 1; i += lanes;
    }
    assert(qput(Swept { points: points }));
}
fn check(bytes: const u8[:], expected: const u8[:], fault: source::Fault = source::Fault.None, setup: i64 = 0) {
    heap_program::join(thread_spawn(check_run, str(bytes), str(expected), fault, setup)); let run = qget<Run>(); let done = qget<State>();
    let started = clock_ns();
    let every = !sampled || !long_sweep(run.steps);
    let cuts = survey(bytes, setup, run.steps, every);
    // A sampled list always has the image's first and last cut.
    assert(every || cuts.at.len >= 2 && cuts.at[0] == 0 && cuts.at[cuts.at.len - 1] == run.steps);
    var lanes: i64[>..] = [];
    for i in sweep_lanes { lanes.push(thread_spawn(check_lane, str(bytes), run, fault, setup, copy(done), i, sweep_lanes, every, copy(cuts.at))); }
    var points: i64 = 0;
    for lane in lanes { heap_program::join(lane); let s = qget<Swept>(); points += s.points; }
    assert(points == (if every { run.steps + 1 } else { cuts.at.len }));
    progress("budget cuts", run.steps, "step", points, every, started);
}
// Sweep lanes (light-cljs-927). A lane is a thread program with one heap,
// which runs one fresh run after another: renew empties the heap and its
// code with the worker reset (snapshot::reset) and builds them again as a
// new thread program builds them, decoded, initialized and installed, and
// starts over the fields the reset leaves to a job's end. A thread program
// of its own for every run spent most of the sweeps' time creating and
// mapping it (half of it system time), and running several at once made
// that cost grow. main sets `sampled` (the --sampled argument) and
// sweep_lanes, the lanes a sweep runs at once, before any sweep.
var sampled:     bool = false;
var sweep_lanes: i64  = 1;
fn renew(code: source::Code&, heap: source::Heap&, bindings: snapshot::Binding[>..]&, bytes: const u8[:], setup: i64) {
    assert(snapshot::reset(code, heap, bindings));
    heap.pending = source::js_undefined(); heap.proxy_method = -1; heap.proxy_at = source::js_undefined(); heap.proxy_key = source::js_undefined();
    heap.slack = source::Slack {}; heap.reclaim = false; heap.reclaims = 0;
    decode(code, bytes); assert(source::initialize(heap)); install(heap, setup);
}
// A long sweep's progress line, so a slow build never looks hung.
fn progress(what: const u8[:], count: i64, unit: const u8[:], points: i64, every: bool, started: i64) {
    if count < 1000 { return; }
    print("serial source VM: ", what, " of a ", count, "-", unit, " image: ", points, if every { " (every one)" } else { " sampled" }, " in ", (clock_ns() - started) / 1000000, " ms");
}
// The sampled cuts (--sampled) of an image longer than 2 * sample_points
// steps: its first and last sample_edge, every stride-th, every one where a
// native frame or a promise job runs next (a resumable frame's state), and
// the first of each kind of boundary: an instruction followed by another,
// keyed by both opcodes and whether the frame depth changed. One run in
// one-instruction slices finds them.
let sample_points: i64 = 128;
let sample_edge:   i64 = 16;
// Whether --sampled reduces a sweep over `count` points.
fn long_sweep(count: i64) -> bool { return count > 2 * sample_points; }
thread_fn check_survey(bytes: u8[], setup: i64, steps: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap)); install(heap, setup);
    let entry = source::closure(heap, 0, []);
    var b = source::Job { heap: heap, writable_code: code }; assert(source::start(b, entry, []));
    var seen = dictionary<i64, bool> {}; let stride = max(1, (steps + sample_points - 1) / sample_points);
    var cuts: i64[>..] = [];
    var depth = b.frames.len; var previous = resume_key(code, b);
    for cut in (steps + 1) {
        let next = resume_key(code, b);
        if sampled_cut(seen, stride, cut, steps, previous, next, b.frames.len != depth) { cuts.push(cut); }
        depth = b.frames.len; previous = next;
        if cut < steps { source::run(b, 1); }
    }
    assert(qput(Cuts { at: copy(cuts) }));
}
fn survey(bytes: const u8[:], setup: i64, steps: i64, every: bool) -> Cuts {
    if every { return Cuts { at: [] }; }
    heap_program::join(thread_spawn(check_survey, str(bytes), setup, steps)); return qget<Cuts>();
}
// What runs next: a bytecode frame's opcode (an opaque key), or -1 for a
// native frame or a promise job.
fn resume_key(code: const source::Code&, job: const source::Job&) -> i64 {
    if job.frames.len == 0 { return -1; }
    let f = job.frames[job.frames.len - 1];
    return if f.function < 0 { -1 } else { source::op_code(code, f.pc) };
}
fn sampled_cut(seen: dictionary<i64, bool>&, stride: i64, cut: i64, steps: i64, previous: i64, next: i64, moved: bool) -> bool {
    if next < 0 { return true; }
    assert(previous < 65535 && next < 65535);
    let first = seen.insert(((previous + 1) * 65536 + next) * 2 + (if moved { 1 } else { 0 }), true);
    return first || cut < sample_edge || cut > steps - sample_edge || cut % stride == 0;
}
// Limit points (light-cljs-801). The dispatch loop runs a frame in place and
// takes the exact limit checks only when its fuel is spent; one instruction a
// slice spends it every instruction, which is the per-step check. For every
// instruction limit, work limit above the started job, and stack limit up to
// what the run needs, one uncut run and one run in slices of one instruction
// must stop at the same instruction with the same fault and counts, and
// leave the same state. kind 0 limits.steps, 1 limits.work, 2 limits.stack.
// Sweep lanes run them (light-cljs-927), the uncut run and then the sliced
// one on the lane's renewed heap, lane i taking every sweep_lanes-th limit
// from i. With --sampled a long count is limited at sampled_limit's points
// only; the native build limits every point.
struct Need { steps: i64, work: i64, stack: i64 }
thread_fn limit_need(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap }; assert(source::start(job, entry, []));
    let work = heap.work;
    // The most values the locals and operands hold together, as the stack
    // limit counts them (light-cljs-786).
    var stack: i64 = 0;
    while source::run(job, 1) == tiny::Outcome.Yielded { stack = max(stack, job.locals.len + job.operands.len); }
    assert(job.status == tiny::Status.Complete && job.fault == source::Fault.None);
    assert(qput(Need { steps: job.steps, work: heap.work - work, stack: stack }));
}
// The state a run under one limit leaves, uncut or one instruction a slice.
fn limited(heap: source::Heap&, kind: i64, limit: i64, sliced: bool) -> State {
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap }; assert(source::start(job, entry, []));
    if kind == 0 { heap.limits.steps = limit; } else if kind == 1 { heap.limits.work = heap.work + limit; } else { heap.limits.stack = limit; }
    if sliced { while source::run(job, 1) == tiny::Outcome.Yielded {} } else { source::run(job, -1); }
    // Neither count overruns its limit, not even by instructions run in place.
    assert(job.steps <= heap.limits.steps && heap.work <= heap.limits.work);
    let left = state(job); assert(source::retire(job));
    return left;
}
thread_fn limit_lane(bytes: u8[], need: Need, lane: i64, lanes: i64, every: bool) {
    defer { heap_program::finish(); }
    var code = source::Code {}; var heap = source::Heap { code: code }; var bindings: snapshot::Binding[>..] = [];
    var points: i64 = 0;
    for kind in 3 {
        let count = if kind == 0 { need.steps } else if kind == 1 { need.work } else { need.stack };
        var limit = lane;
        while limit <= count {
            if every || sampled_limit(kind, limit, count) {
                renew(code, heap, bindings, bytes, 0); let whole = limited(heap, kind, limit, false);
                // The sliced run takes the uncut run's identity, as one logical session.
                renew(code, heap, bindings, bytes, 0); heap.identity = whole.identity; let sliced = limited(heap, kind, limit, true);
                same_state(whole, sliced);
                // A work limit a helper's own charge meets fails with that
                // helper's fault (key_is, for one, answers false and its caller
                // reports UnsupportedOperand), on both sides alike.
                let fault = if kind == 0 { source::Fault.InstructionLimit } else { source::Fault.StackLimit };
                if limit < count { assert(whole.status == tiny::Status.Failed && (kind == 1 || whole.fault == fault)); }
                if kind == 0 { assert(whole.steps == min(limit, need.steps)); }
                if limit == count { assert(whole.status == tiny::Status.Complete); }
                points += 1;
            }
            limit += lanes;
        }
    }
    assert(qput(Swept { points: points }));
}
fn limit_points(bytes: const u8[:]) {
    heap_program::join(thread_spawn(limit_need, str(bytes))); let need = qget<Need>();
    let started = clock_ns();
    var lanes: i64[>..] = [];
    for i in sweep_lanes { lanes.push(thread_spawn(limit_lane, str(bytes), need, i, sweep_lanes, !sampled)); }
    var points: i64 = 0;
    for lane in lanes { heap_program::join(lane); let s = qget<Swept>(); points += s.points; }
    progress("limit points", need.steps + need.work + need.stack, "point", points, !sampled, started);
}
// The sampled limits (--sampled): every stack limit (a run needs few), and
// of a longer instruction or work count its first and last sample_edge
// points and every stride-th.
fn sampled_limit(kind: i64, limit: i64, count: i64) -> bool {
    let stride = max(1, (count + sample_points - 1) / sample_points);
    return kind == 2 || !long_sweep(count) || limit < sample_edge || limit > count - sample_edge || limit % stride == 0;
}
// The sampled sweeps' choices (light-cljs-927) on made-up runs, so a
// change to them shows here and not as a debug build that quietly tests
// less.
fn sampling_policy() {
    assert(!long_sweep(2 * sample_points) && long_sweep(2 * sample_points + 1));
    // A 1,000-step image: stride 8, edges 0..15 and 985..1000.
    var seen = dictionary<i64, bool> {};
    let steps: i64 = 1000; let stride = max(1, (steps + sample_points - 1) / sample_points);
    assert(stride == 8);
    for cut in sample_edge { assert(sampled_cut(seen, stride, cut, steps, opcode::Add, opcode::Add, false)); }
    for cut in (steps - sample_edge + 1)..(steps + 1) { assert(sampled_cut(seen, stride, cut, steps, opcode::Add, opcode::Add, false)); }
    // A boundary seen before is cut on the stride only.
    assert(!sampled_cut(seen, stride, 17, steps, opcode::Add, opcode::Add, false) && sampled_cut(seen, stride, 24, steps, opcode::Add, opcode::Add, false));
    // The first of each boundary is cut once: an instruction pair, in order,
    // and the same pair across a frame-depth change.
    assert(sampled_cut(seen, stride, 17, steps, opcode::Add, opcode::Return, false) && !sampled_cut(seen, stride, 18, steps, opcode::Add, opcode::Return, false));
    assert(sampled_cut(seen, stride, 19, steps, opcode::Add, opcode::Return, true) && !sampled_cut(seen, stride, 21, steps, opcode::Add, opcode::Return, true));
    assert(sampled_cut(seen, stride, 22, steps, opcode::Return, opcode::Add, false) && !sampled_cut(seen, stride, 23, steps, opcode::Return, opcode::Add, false));
    // A native frame or a promise job next (resume_key -1) is always cut.
    assert(sampled_cut(seen, stride, 25, steps, opcode::Add, -1, false) && sampled_cut(seen, stride, 26, steps, opcode::Add, -1, false));
    // Limits: every stack limit; every point of a short count; of a long
    // one (257 points: stride 3) its edges and stride only.
    assert(sampled_limit(2, 100, 1000) && sampled_limit(0, 100, 2 * sample_points) && sampled_limit(1, 101, 2 * sample_points));
    let count = 2 * sample_points + 1;
    assert(sampled_limit(1, 5, count) && sampled_limit(1, count - 15, count) && sampled_limit(0, 99, count));
    assert(!sampled_limit(1, 100, count) && !sampled_limit(0, count - 16, count) && !sampled_limit(1, 16, count));
}
fn limits(bytes: const u8[:]) {
    for kind in 3 { heap_program::join(thread_spawn(initialization_limit, str(bytes), kind)); }
    for kind in 6 { heap_program::join(thread_spawn(execution_limit, str(bytes), kind)); }
    heap_program::join(thread_spawn(stale_owner, str(bytes))); let object = qget<Stale>();
    heap_program::join(thread_spawn(stale_other, str(bytes), object.value));
}
thread_fn initialization_limit(bytes: u8[], kind: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    // The realm (light-cljs-788) participates in the unit and work budgets.
    // Initialization imports each code string's units; every realm object
    // stays in shape mode, so the realm takes no property row (light-cljs-800).
    {
        var text: i64 = 0; for s in code.strings { text += s.len; }
        var limit = source::Limits {};
        if kind == 0 { limit.properties = 0; }
        if kind == 1 { limit.units = text; }
        if kind == 2 { limit.work = text + code.constants.len + 1; }
        var heap = source::Heap { code: code, limits: limit };
        if kind == 0 { assert(source::initialize(heap) && heap.properties.len == 0 && !source::node(heap, heap.global.id()).initialized() && source::node(heap, heap.global.id()).key_count() > 1); return; }
        assert(!source::initialize(heap));
        assert(heap.fault == (if kind == 2 { source::Fault.WorkLimit } else { source::Fault.MemoryLimit }));
    }
}
thread_fn execution_limit(bytes: u8[], kind: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    {
        var limit = source::Limits {};
        if kind == 0 { limit.steps = 1; }
        if kind == 1 { limit.frames = 1; }
        if kind == 2 { limit.stack = 1; }
        if kind == 3 { limit.nodes = 2; }
        if kind == 4 { limit.values = 0; }
        var heap = source::Heap { code: code, limits: limit };
        if !source::initialize(heap) { assert(heap.fault == source::Fault.MemoryLimit); return; }
        if kind == 5 { heap.limits.work = heap.work + 2; }
        let entry = source::closure(heap, 0, []);
        var job = source::Job { heap: heap };
        source::start(job, entry, []); source::run(job, -1);
        assert(job.status == tiny::Status.Failed);
        assert(job.fault == (if kind == 0 { source::Fault.InstructionLimit } else if kind == 1 || kind == 2 { source::Fault.StackLimit } else if kind == 5 { source::Fault.WorkLimit } else { source::Fault.MemoryLimit }));
    }
}
// A handle past a heap's rows is stale there. Values carry no session
// (light-cljs-785): an in-range handle from another heap is not detectable,
// because each thread program owns exactly one heap (light-cljs-794).
struct Stale { value: source::Value }
thread_fn stale_owner(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let object = source::allocate(heap, source::Node { kind: node_kind::Object });
    for i in 200 { source::allocate(heap, source::Node { kind: node_kind::Object }); }
    assert(source::valid(heap, object));
    assert(qput(Stale { value: source::object(heap.nodes.len - 1) }));
    heap.fault = source::Fault.None;
    assert(!source::valid(heap, source::object(heap.nodes.len)));
}
thread_fn stale_other(bytes: u8[], object: source::Value) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var other = source::Heap { code: code }; assert(source::initialize(other));
    assert(!source::valid(other, object) && other.fault == source::Fault.StaleID);
}
fn malformed(bytes: const u8[:]) {
    var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
    let l = program::layout(bytes);
    var bad: u8[>..] = []; bad.append(bytes);
    // Replace the entry instruction with a same-width consumer at depth zero.
    let first = program::word(bytes, l.functions); let at = l.instructions + first * 20;
    let width = program::word(bytes, at) >> 16;
    let descriptor: i64 = if width == 0 { 5 } else if width == 2 { 131588 } else { 262926 };
    for i in 4 { bad[at + i] = ((descriptor >> (i * 8)) & 255) as u8; bad[at + 4 + i] = 0; }
    assert(program::install(image, bad) == program::Error.None);
    var code = source::Code {}; assert(!source::load(code, image));
    assert(code.error == tiny::LoadError.Underflow);
}
thread_fn factory(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap }; assert(source::start(job, entry, []));
    assert(source::run(job, -1) == tiny::Outcome.Complete && job.result.is_object());
    assert(source::node(heap, job.result.id()).kind == node_kind::Closure);
}
// Row helpers name their table (light-cljs-800): in a contained worker, a
// row that another table holds but that is past this table fails by this
// table's name. One case a helper family.
struct WrongRow { family: i64 }
thread_fn wrong_row(probe: WrongRow) {
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/calls.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap)); source::boot_runtime(heap);
    // Interned keys add string headers over existing units (light-cljs-787):
    // pad the Latin-1 table so its length stays past every other table's,
    // and overflow value runs: pad the nodes past values and source ranges.
    while heap.nodes.len <= heap.values.len + heap.source_ranges.len { heap.nodes.push(source::Node { kind: node_kind::Object }); }
    while heap.latin1.len <= heap.strings.len + heap.nodes.len + heap.properties.len + heap.constants.len { heap.latin1.push(97); }
    let f = code.functions[0]; let big = heap.latin1.len;
    match probe.family {
        0 => { assert(heap.nodes.len < big); source::node(heap, heap.nodes.len); },
        1 => { assert(heap.nodes.len < big); source::node_mut(heap, heap.nodes.len).kind = node_kind::Object; },
        2 => { assert(heap.values.len < heap.nodes.len); source::slot(heap, heap.values.len); },
        3 => { source::run(heap, 0, heap.values.len + 1); },
        4 => { assert(heap.properties.len < big); source::property_row(heap, heap.properties.len); },
        5 => { assert(heap.strings.len < big); source::header(heap, heap.strings.len); },
        6 => { assert(heap.constants.len < big); source::constant(heap, f, heap.constants.len - f.constants); },
        7 => { assert(heap.source_ranges.len < heap.nodes.len); source::source_range(heap, heap.source_ranges.len); },
        // A header whose run is past its unit table (only a corrupted row can say so).
        8 => { heap.strings.push(source::Str { start: big as u32, len: 1, wide: true }); source::utf16(heap, source::string_value((heap.strings.len - 1) as u32)); },
        _ => { heap.strings.push(source::Str { start: heap.latin1.len as u32, len: 1, wide: false }); source::unit(heap, source::string_value((heap.strings.len - 1) as u32), 0); },
    }
}
// Strings are Latin-1 (one byte a unit) when every unit fits, else UTF-16,
// canonically, through every operation that makes one (light-cljs-800).
thread_fn latin1_strings() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/calls.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    for s in heap.strings { assert(!s.wide); }
    let units = heap.units.len; let latin1 = heap.latin1.len;
    let a = source::string(heap, [99 as u16, 97, 102, 233]);
    assert(!source::header(heap, a.sid()).wide && heap.latin1.len == latin1 + 4 && heap.units.len == units);
    let w = source::string(heap, [0x263A as u16, 97]);
    assert(source::header(heap, w.sid()).wide && heap.units.len == units + 2 && heap.latin1.len == latin1 + 4);
    let b = source::string(heap, [99 as u16, 97, 102, 233]);
    assert(source::same_text(heap, a, b) && source::equal(heap, a, b) && !source::same_text(heap, a, w) && !source::equal(heap, a, w));
    let ab = source::binary_value(heap, 73, a, b); assert(!source::header(heap, ab.sid()).wide && source::str_len(heap, ab) == 8);
    let aw = source::binary_value(heap, 73, a, w);
    assert(source::header(heap, aw.sid()).wide && source::utf16(heap, aw) == [99 as u16, 97, 102, 233, 0x263A, 97]);
    assert(source::unit(heap, a, 3) == 233 && source::unit(heap, w, 0) == 0x263A);
    assert(source::binary_value(heap, 74, a, w).flag() && !source::binary_value(heap, 75, a, w).flag());
    // One unit of a wide string that fits Latin-1 is a Latin-1 string.
    let one = source::form_nth(heap, w, 1); assert(!source::header(heap, one.sid()).wide && source::unit(heap, one, 0) == 97);
    var out: u8[>..] = []; source::canonical(heap, aw, out); assert(out == "utf16:[99,97,102,233,9786,97]");
    let k = source::key(heap, source::number(42)); assert(!source::header(heap, k.sid()).wide && source::index(heap, k) == 42 && source::key_is(heap, k, "42"));
    print("serial source VM: Latin-1 and UTF-16 strings stay canonical through make, concatenate, compare, index and print");
}
// ToString of primitives and `+` with a string operand (light-cljs-826)
// take exactly their result's units from the unit limit; without the room
// they fail MemoryLimit and add no rows. Converted primitives are Latin-1;
// a wide string operand keeps the result wide.
thread_fn primitive_to_string_limits() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/calls.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let narrow = source::text(heap, "ab"); let wide = source::string(heap, [0x263A as u16]);
    var strings = heap.strings.len; var latin1 = heap.latin1.len; let units = heap.units.len;
    heap.limits.units = source::unit_rows(heap) + 2;
    assert(source::to_string(heap, source::number(1.5)).is_undefined() && heap.fault == source::Fault.MemoryLimit && heap.strings.len == strings && heap.latin1.len == latin1);
    heap.fault = source::Fault.None; heap.limits.units = source::unit_rows(heap) + 3;
    let s = source::to_string(heap, source::number(1.5));
    assert(heap.fault == source::Fault.None && !source::header(heap, s.sid()).wide && source::key_is(heap, s, "1.5") && heap.strings.len == strings + 1 && heap.latin1.len == latin1 + 3);
    strings = heap.strings.len; latin1 = heap.latin1.len;
    heap.limits.units = source::unit_rows(heap) + 5;
    assert(source::binary_value(heap, opcode::Plus, narrow, source::boolean(true)).is_undefined() && heap.fault == source::Fault.MemoryLimit && heap.strings.len == strings && heap.latin1.len == latin1);
    heap.fault = source::Fault.None; heap.limits.units = source::unit_rows(heap) + 6;
    let t = source::binary_value(heap, opcode::Plus, narrow, source::boolean(true));
    assert(heap.fault == source::Fault.None && !source::header(heap, t.sid()).wide && source::key_is(heap, t, "abtrue") && heap.latin1.len == latin1 + 6 && heap.units.len == units);
    strings = heap.strings.len; latin1 = heap.latin1.len;
    heap.limits.units = source::unit_rows(heap) + 4;
    assert(source::binary_value(heap, opcode::Plus, source::nil(), wide).is_undefined() && heap.fault == source::Fault.MemoryLimit && heap.strings.len == strings && heap.units.len == units);
    heap.fault = source::Fault.None; heap.limits.units = source::unit_rows(heap) + 5;
    let w = source::binary_value(heap, opcode::Plus, source::nil(), wide);
    assert(heap.fault == source::Fault.None && source::header(heap, w.sid()).wide && source::utf16(heap, w) == [110 as u16, 117, 108, 108, 0x263A] && heap.units.len == units + 5 && heap.latin1.len == latin1);
    // Without a string operand `+` adds; a symbol beside a string is a
    // TypeError that adds nothing.
    assert(source::binary_value(heap, opcode::Plus, source::boolean(true), source::nil()).num() == 1);
    strings = heap.strings.len;
    assert(source::binary_value(heap, opcode::Plus, narrow, source::symbol_value(0)).is_undefined() && heap.fault == source::Fault.TypeError && heap.strings.len == strings);
    heap.fault = source::Fault.None;
    print("serial source VM: primitive ToString and mixed + take exactly their units; Latin-1 unless a string side is wide");
}
// StringToNumber (light-cljs-827) charges one work unit a code unit of the
// string, Latin-1 or UTF-16 alike, and fails WorkLimit without the room;
// ToNumber of a symbol is a TypeError, and `==` with one converts nothing.
thread_fn string_to_number_budget() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/calls.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let narrow = source::text(heap, " 0x1f\n"); let wide = source::string(heap, [0x3000 as u16, 52, 50, 0xFEFF]);
    for s, i in [narrow, wide] {
        let n = source::str_len(heap, s); let expected = [31.0, 42.0][i];
        heap.limits.work = heap.work + n - 1;
        source::numeric(heap, s); assert(heap.fault == source::Fault.WorkLimit);
        heap.fault = source::Fault.None; heap.limits.work = heap.work + n;
        assert(source::numeric(heap, s) == expected && heap.fault == source::Fault.None && heap.work == heap.limits.work);
    }
    heap.limits.work = heap.work + 1000;
    let x = source::numeric(heap, source::string(heap, [49 as u16, 0x0661])); assert(x != x && heap.fault == source::Fault.None);
    let symbol = source::symbol_value(0);
    source::numeric(heap, symbol); assert(heap.fault == source::Fault.TypeError); heap.fault = source::Fault.None;
    assert(!source::binary_value(heap, opcode::LooseEq, symbol, source::number(1)).flag() && heap.fault == source::Fault.None);
    assert(source::binary_value(heap, opcode::LooseEq, narrow, source::number(31)).flag() && source::binary_value(heap, opcode::CompareGt, narrow, source::boolean(true)).flag());
    // The runtime's inc is `x + 1`: a string concatenates, not converts.
    let inc = source::native_value(heap, 1, [source::text(heap, "4")]); assert(heap.fault == source::Fault.None && source::key_is(heap, inc, "41"));
    assert(source::native_value(heap, 1, [source::boolean(true)]).num() == 2);
    print("serial source VM: StringToNumber charges its units, Latin-1 or UTF-16; a symbol's ToNumber is a TypeError");
}
// Arguments objects (light-cljs-854) through the Goose API: fnRest reads an
// unchanged object's run and any other through ToLength of its `length`
// and its elements, allocating only the suffix it returns; descriptors
// redefine elements, `length` and `callee` as an ordinary object's do; the
// heap still validates as a snapshot.
thread_fn arguments_objects(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let length = source::key_named(heap, "length"); let callee = source::key_named(heap, "callee");
    let fresh = source::new_arguments(heap, [source::number(7), source::number(8), source::number(9)], source::js_undefined(), false);
    let rest = source::native_value(heap, 15, [fresh, source::number(1)]);
    assert(heap.fault == source::Fault.None && source::form_count(heap, rest) == 2 && source::form_nth(heap, rest, 0).num() == 8);
    // ToLength of a numeric string, NaN, a negative number, a fraction and
    // no `length` at all; a hole reads through the prototype as undefined.
    let lengths: source::Value[5] = [source::text(heap, "1"), source::number(0.0 / 0.0), source::number(-3), source::number(2.5), source::js_undefined()];
    let counts:  i64[5]           = [1, 0, 0, 2, 0];
    for v, i in lengths {
        let a = source::new_arguments(heap, [source::number(7), source::number(8), source::number(9)], source::js_undefined(), false);
        if v.is_undefined() { assert(source::delete_property(heap, a, length)); } else { assert(source::put(heap, a, length, v)); }
        let r = source::native_value(heap, 15, [a, source::number(0)]);
        assert(heap.fault == source::Fault.None && source::form_count(heap, r) == counts[i]);
    }
    let holed = source::new_arguments(heap, [source::number(1), source::number(2)], source::js_undefined(), false);
    assert(source::delete_property(heap, holed, source::index_key(heap, 0)) && source::put(heap, holed, length, source::number(3)));
    // Only the suffix needs rows: one row left, a one-element suffix fits.
    let saved = heap.limits.values;
    heap.limits.values = heap.values.len - heap.image.values + 1;
    let tail = source::native_value(heap, 15, [holed, source::number(2)]);
    assert(heap.fault == source::Fault.None && source::form_count(heap, tail) == 1 && source::form_nth(heap, tail, 0).is_undefined());
    heap.limits.values = saved;
    let whole = source::native_value(heap, 15, [holed, source::number(0)]);
    assert(heap.fault == source::Fault.None && source::form_count(heap, whole) == 3 && source::form_nth(heap, whole, 0).is_undefined() && source::form_nth(heap, whole, 1).num() == 2);
    // Redefinitions: a non-writable element leaves the run, refuses writes
    // and keeps its value; `length` becomes non-enumerable-only; the unmapped
    // `callee` accessor is non-configurable.
    let d = source::new_arguments(heap, [source::number(4), source::number(5)], source::js_undefined(), false);
    let zero = source::index_key(heap, 0);
    assert(source::define_property(heap, d, zero, source::number(6), source::attr_enumerable() | source::attr_configurable()));
    assert(source::object_element(heap, d.id(), 0).is_hole() && source::get(heap, d, zero).num() == 6);
    assert(!source::put(heap, d, zero, source::number(1)) && heap.fault == source::Fault.TypeError); heap.fault = source::Fault.None;
    assert(source::get(heap, d, zero).num() == 6);
    assert(source::define_property(heap, d, length, source::number(9), 0) && source::get(heap, d, length).num() == 9);
    assert(!source::put(heap, d, length, source::number(1)) && heap.fault == source::Fault.TypeError); heap.fault = source::Fault.None;
    assert(!source::define_property(heap, d, callee, source::number(1), source::attrs_data()) && heap.fault == source::Fault.None);
    assert(!source::delete_property(heap, d, callee));
    var keys:  source::Value[>..] = []; assert(source::own_keys(heap, d, keys));
    var names: u8[>..]            = [];
    for k in keys { if k.is_string() { var units: u16[>..] = []; source::append_utf16(heap, k, units); for u in units { names.push(u as u8); } names.push(44); } }
    assert(names[..] == "0,1,length,callee,");
    // A mapped object's `callee` is configurable data.
    let m = source::new_arguments(heap, [], source::number(3), true);
    assert(source::get(heap, m, callee).num() == 3 && source::define_property(heap, m, callee, source::number(4), source::attr_writable()) && source::get(heap, m, callee).num() == 4);
    assert(image_valid(heap));
    mapped_arguments_links(heap);
    print("serial source VM: arguments objects: fnRest over changed lengths and holes, suffix-only rows, element/length/callee redefinition passed");
}
// Mapped arguments objects (light-cljs-860): the links NewMappedArguments
// makes, the [[DefineOwnProperty]] and [[Delete]] rules that keep or cut
// them (Object.defineProperty is not on Goose yet, so these run here), and
// snapshot validation of the links.
fn mapped_arguments_links(heap: source::Heap&) {
    let zero = source::index_key(heap, 0); let one = source::index_key(heap, 1); let two = source::index_key(heap, 2); let length = source::key_named(heap, "length");
    var params: source::Value[3] = [source::number(1), source::number(2), source::js_undefined()];
    // Two arguments, three parameters: indices 0 and 1 are mapped, the third
    // parameter's cell is ordinary and holds its value.
    let a = source::new_mapped_arguments(heap, [source::number(1), source::number(2)], source::number(5), params[..]);
    assert(heap.fault == source::Fault.None && source::get(heap, a, source::key_named(heap, "callee")).num() == 5);
    assert(source::node(heap, params[0].id()).kind == node_kind::MappedBinding && source::node(heap, params[2].id()).kind == node_kind::Binding);
    assert(source::mapped_cell_of(heap, a.id(), 0) == params[0].id() && source::mapped_cell_of(heap, a.id(), 1) == params[1].id() && source::mapped_cell_of(heap, a.id(), 2) == -1);
    assert(image_valid(heap));
    // A value redefinition writes through and keeps the link, even with
    // other attributes (the element moves to a shape key or record).
    assert(source::define_property(heap, a, zero, source::number(6), source::attrs_data()) && source::mapped_cell_of(heap, a.id(), 0) >= 0 && source::mapped_value(heap, a.id(), 0, params[0].id()).num() == 6 && source::node(heap, params[0].id()).namespace_value.is_null());
    assert(source::define_property(heap, a, zero, source::number(8), source::attr_writable() | source::attr_configurable()) && source::object_element(heap, a.id(), 0).is_hole());
    assert(source::mapped_cell_of(heap, a.id(), 0) >= 0 && source::mapped_value(heap, a.id(), 0, params[0].id()).num() == 8 && source::node(heap, params[0].id()).namespace_value == zero);
    assert(image_valid(heap));
    // Parameter writes (CellSet's path) and object writes still meet at the
    // moved property, in shape mode and after a delete made the object a
    // dictionary.
    source::mapped_write(heap, a.id(), 0, params[0].id(), source::number(11));
    assert(heap.fault == source::Fault.None && source::get(heap, a, zero).num() == 11);
    assert(source::put(heap, a, zero, source::number(12)) && source::mapped_value(heap, a.id(), 0, params[0].id()).num() == 12);
    assert(source::delete_property(heap, a, length) && source::node(heap, a.id()).initialized() && source::mapped_cell_of(heap, a.id(), 0) >= 0);
    source::mapped_write(heap, a.id(), 0, params[0].id(), source::number(13));
    assert(heap.fault == source::Fault.None && source::get(heap, a, zero).num() == 13 && source::mapped_value(heap, a.id(), 0, params[0].id()).num() == 13);
    assert(source::put(heap, a, zero, source::number(8)) && source::mapped_value(heap, a.id(), 0, params[0].id()).num() == 8);
    assert(image_valid(heap));
    // Snapshots refuse a moved cell whose key is not its index's text, and
    // one that keeps no key while its element is gone.
    let moved = source::node(heap, params[0].id()).namespace_value;
    for wrong in [length, one, source::js_null()] {
        source::node_mut(heap, params[0].id()).namespace_value = wrong;
        assert(!image_valid_quiet(heap));
    }
    source::node_mut(heap, params[0].id()).namespace_value = moved;
    assert(image_valid(heap));
    // A non-writable redefinition unmaps after writing through: the
    // parameter keeps the defined value.
    assert(source::define_property(heap, a, zero, source::number(7), source::attr_configurable()) && source::mapped_cell_of(heap, a.id(), 0) == -1);
    assert(source::node(heap, params[0].id()).kind == node_kind::Binding && source::node(heap, params[0].id()).value.num() == 7);
    // An accessor unmaps first: the parameter keeps its old value.
    let getter = source::allocate(heap, source::Node { kind: node_kind::Object });
    assert(source::define_property(heap, a, one, getter, source::attr_configurable(), 1) && source::mapped_cell_of(heap, a.id(), 1) == -1);
    assert(source::node(heap, params[1].id()).kind == node_kind::Binding && source::node(heap, params[1].id()).value.num() == 2);
    // An index past the arguments was never mapped.
    assert(source::define_property(heap, a, two, source::number(3), source::attrs_data()) && source::node(heap, params[2].id()).value.is_undefined());
    assert(image_valid(heap));
    // A delete unmaps with the value it had; a non-configurable index is
    // not deleted and stays mapped.
    var q: source::Value[2] = [source::number(4), source::number(5)];
    let b = source::new_mapped_arguments(heap, [source::number(4), source::number(5)], source::js_undefined(), q[..]);
    assert(source::put(heap, b, zero, source::number(9)) && source::delete_property(heap, b, zero) && source::mapped_cell_of(heap, b.id(), 0) == -1);
    assert(source::node(heap, q[0].id()).kind == node_kind::Binding && source::node(heap, q[0].id()).value.num() == 9 && source::get(heap, b, zero).is_undefined());
    assert(source::define_property(heap, b, one, source::number(5), source::attr_writable() | source::attr_enumerable()) && !source::delete_property(heap, b, one) && source::mapped_cell_of(heap, b.id(), 1) == q[1].id());
    assert(image_valid(heap));
    // Snapshots refuse a cell its map does not list, and a map entry that
    // names another index.
    let map = source::node(heap, b.id()).namespace_value.id();
    let entry = source::slot(heap, source::node(heap, map).start + 1);
    source::set_slot(heap, source::node(heap, map).start + 1, source::js_undefined());
    assert(!image_valid_quiet(heap));
    source::set_slot(heap, source::node(heap, map).start + 1, entry);
    source::node_mut(heap, q[1].id()).length = 0;
    assert(!image_valid_quiet(heap));
    source::node_mut(heap, q[1].id()).length = 1;
    assert(image_valid(heap));
    // A map belongs to one arguments object: a second one naming it is
    // refused, so validation scans each map once.
    let other = source::new_arguments(heap, [], source::js_undefined(), true);
    source::node_mut(heap, other.id()).namespace_value = source::node(heap, b.id()).namespace_value;
    assert(!image_valid_quiet(heap));
    source::node_mut(heap, other.id()).namespace_value = source::js_null();
    assert(image_valid(heap));
}
fn image_valid_quiet(heap: const source::Heap&) -> bool {
    var c = snapshot::Control { bytes: 1 << 40, work: 1 << 40 };
    let none: snapshot::Binding[] = [];
    return snapshot::validate_heap(heap, none, c);
}
// Small objects keep their first four property values in the header's
// inline slots; the fifth spills into an overflow run of values, and the keys
// live in shared shapes (light-cljs-800, light-cljs-787).
thread_fn inline_slots() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/calls.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let o = source::allocate(heap, source::Node { kind: node_kind::Object }); let rows = heap.properties.len; let slots = heap.values.len;
    let a = source::text(heap, "a"); let b = source::text(heap, "b"); let c = source::text(heap, "c");
    assert(source::put(heap, o, a, source::number(1)) && source::put(heap, o, b, source::number(2)));
    assert(heap.properties.len == rows && heap.values.len == slots && source::node(heap, o.id()).key_count() == 2 && source::node(heap, o.id()).key_capacity(heap.extras) == 0);
    // Overwriting an inline value allocates nothing.
    let shapes = heap.shapes.len;
    assert(source::put(heap, o, a, source::number(10)) && heap.properties.len == rows && heap.shapes.len == shapes);
    assert(source::put(heap, o, c, source::number(3)));
    let n = source::node(heap, o.id());
    assert(n.key_count() == 3 && n.key_capacity(heap.extras) == 0 && heap.properties.len == rows && heap.values.len == slots && source::overflow(n) == 0 && source::shape_row(heap, n.shape_id()).count == 3);
    for k, i in [a, b, c] { let v, found = source::own_property(heap, o, k); assert(found && v.num() == [10.0, 2.0, 3.0][i]); }
    let none, missing = source::own_property(heap, o, source::text(heap, "d")); assert(!missing && none.is_undefined());
    // A sparse write turns an array into a dictionary array of records;
    // cutting its length clears the cut-off record.
    let array = source::allocate(heap, source::Node { kind: node_kind::Array }); let before = heap.properties.len;
    assert(source::set_element(heap, array, 0, source::number(5)) && source::set_element(heap, array, 5000, source::number(6)));
    let d = source::node(heap, array.id()); assert(d.initialized() && d.key_count() == 2 && d.key_capacity(heap.extras) == 4 && heap.properties.len == before + 4);
    assert(source::put(heap, array, source::text(heap, "length"), source::number(1)));
    let cut = source::node(heap, array.id()); assert(cut.key_count() == 1 && cut.length == 1 && source::dict_at(heap, array.id(), 1).key.is_undefined());
    let kept, present = source::own_element(heap, array, 0); assert(present && kept.num() == 5);
    print("serial source VM: four inline property slots, then an overflow run; dictionary arrays keep records");
}
thread_fn extended_slots() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/calls.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    let base = job.operands.len;
    assert(source::add_values(heap, [], 7) >= 0);
    assert(source::allocate(heap, source::Node { kind: node_kind::Object }).is_object());
    let holder = source::allocate(heap, source::Node { kind: node_kind::Object });
    assert(source::push_operand(job, holder));
    let initial = heap.values.len;
    for index in 4 { let name = [(97 + index) as u8];
        let child = source::allocate(heap, source::Node { kind: node_kind::Object });
        assert(source::put(heap, holder, source::text(heap, name), child));
    }
    assert(heap.values.len == initial && image_valid(heap));
    let old = source::get(heap, holder, source::text(heap, "d"));
    source::reclaim(job);
    let obj = job.operands[base];
    let v = source::get(heap, obj, source::text(heap, "d"));
    assert(v.is_object() && v.id() < old.id() && image_valid(heap));
    let c = source::get(heap, obj, source::text(heap, "c"));
    assert(c.is_object() && c.id() + 1 == v.id());
    source::store_extra(source::node_mut(heap, obj.id()), 3, source::object(heap.nodes.len));
    assert(!image_valid_quiet(heap));
    source::store_extra(source::node_mut(heap, obj.id()), 3, v);
    assert(source::put(heap, obj, source::text(heap, "e"), source::number(-5)));
    assert(source::put(heap, obj, source::text(heap, "f"), source::number(6)));
    assert(source::put(heap, obj, source::text(heap, "1"), source::number(7)));
    assert(source::get(heap, obj, source::text(heap, "d")) == v && image_valid(heap));
    assert(source::get(heap, obj, source::text(heap, "c")) == c);
    assert(source::get(heap, obj, source::text(heap, "e")).num() == -5);
    assert(source::get(heap, obj, source::text(heap, "f")).num() == 6);
    assert(source::object_element(heap, obj.id(), 1).num() == 7);
    assert(source::to_dictionary(heap, obj.id()) && image_valid(heap));
    source::reclaim(job);
    assert(image_valid(heap));
    let final_object = job.operands[base];
    assert(source::get(heap, final_object, source::text(heap, "d")).is_object());
    assert(source::object_element(heap, final_object.id(), 1).num() == 7);
    source::retire(job);
    print("four inline fields, GC, invalid link, overflow, index, dictionary and second GC ok");
}
fn wrong_rows() {
    let tables = ["table nodes", "table nodes", "table values", "table values", "table properties", "table strings", "table constants", "table source_ranges", "table units", "table latin1"];
    for name, family in tables {
        var why: u8[>..] = [];
        assert(!thread_wait(thread_spawn_contained(wrong_row, WrongRow { family: family }), why) && find(why, name) >= 0);
    }
    print("serial source VM: every row helper family refuses a wrong-table row by its table name");
}
// describe_fault appends Job.detail on every fault kind (light-cljs-915):
// after an Unsupported fault's operation too, its spaces as dashes and a
// control character as `?`, bounded at description_limit units.
thread_fn fault_details() {
    defer { heap_program::finish(); }
    var code = source::Code {}; var heap = source::Heap { code: code };
    var job = source::Job { heap: heap, writable_code: code };
    job.fault = source::Fault.Unsupported; job.fault_opcode = opcode::Construct;
    var text: u8[>..] = []; source::describe_fault(text, code, job); assert(text[..] == "Fault.Unsupported:construct");
    for c in "a step\n" { job.detail.push(c); }
    text.clear(); source::describe_fault(text, code, job); assert(text[..] == "Fault.Unsupported:construct:a-step?");
    job.fault = source::Fault.NativeBoundary; job.fault_opcode = -1; job.detail.clear();
    for i in source::description_limit() + 5 { job.detail.push(120); }
    text.clear(); source::describe_fault(text, code, job);
    let head = "Fault.NativeBoundary:";
    assert(text.len == head.len + source::description_limit() + 3 && text[..head.len] == head && text[(text.len - 3)..] == "...");
    print("serial source VM: a fault's description carries Job.detail on every fault kind, bounded");
}
fn number_formatting_checks() {
    let bytes = embed_file("../corpus/serial/number-formatting.gsp");
    check(bytes, "boolean:true");
    limit_points(bytes);
    for slice in [1, 5, 61] { heap_program::join(thread_spawn(reclaim_cuts, str(bytes), str("boolean:true"), slice, 1)); }
    heap_program::join(thread_spawn(number_formatting_saving, str(bytes)));
    heap_program::join(thread_spawn(number_formatting_work, str(bytes)));
    heap_program::join(thread_spawn(number_digit_limits, str(bytes)));
}
// The Pants number_*_digit_conversion_is_bounded tests: direct strings,
// valueOf results and fallback toString results, 4096 versus 4097 UTF-16
// units. Wide strings start with whitespace accepted by StringToNumber.
// Nonfinite receivers still convert their argument before returning.
thread_fn number_digit_limits(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    for method in 3 {
        for length in [4096, 4097] { for wide in [false, true] { for shape in 3 { for receiver in [1.0, 1.0 / 0.0] {
            var units: u16[>..] = [];
            for i in length - 1 { units.push(if wide && i == 0 { 0x2000 } else { '0' }); }
            units.push('2');
            let text = source::string(heap, units);
            let name = source::text(heap, match method { 0 => "toFixed", 1 => "toExponential", _ => "toPrecision" });
            let entry = source::closure(heap, named_function(code, "boundedDigits"), []);
            var job = source::Job { heap: heap };
            assert(source::start(job, entry, [text, name, source::number(shape), source::boolean(length > 4096), source::number(receiver)]));
            while source::run(job, 1) == tiny::Outcome.Yielded { heap.reclaim = true; source::reclaim(job); }
            if job.status != tiny::Status.Complete || !job.result.is_bool() || !job.result.flag() { print("digit limit: method ", method, " length ", length, " wide ", wide, " shape ", shape, " receiver ", receiver); }
            assert(job.status == tiny::Status.Complete && job.result.is_bool() && job.result.flag());
            assert(source::retire(job));
        } } } }
    }
    print("serial source VM: Number digit conversions bound direct, valueOf and fallback strings at 4096 UTF-16 units, collected at every cut");
}
// Restore every yielded state while a formatting Coerce frame is live,
// including getter/valueOf bodies after their observable log writes and
// Convert awaiting and consuming their results. Finish each in a fresh
// worker; the JavaScript callback log requires every conversion exactly once.
thread_fn number_formatting_saved(image: snapshot::Snapshot, stack: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; var heap = source::Heap { code: code }; var bindings: snapshot::Binding[>..] = []; var c = snapshot::Control {};
    assert(snapshot::restore(image, code, heap, bindings, source::reserve_identity(), c));
    var job = source::Job { heap: heap };
    assert(source::resume_stack(job, stack)); job.registered = true; heap.live_jobs += 1;
    assert(source::run(job, -1) == tiny::Outcome.Complete && job.result.is_bool() && job.result.flag());
    assert(source::retire(job));
}
struct NumberConversionCoverage {
    started:  bool = false, getter: bool = false, getter_result: bool = false,
    value_of: bool = false, value_of_result: bool = false, converted: bool = false,
}
thread_fn number_formatting_saving(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    var coverage: NumberConversionCoverage[4] = [NumberConversionCoverage {}, NumberConversionCoverage {}, NumberConversionCoverage {}, NumberConversionCoverage {}];
    var stack:    i64                         = -1; var saved: i64 = 0;
    while source::run(job, 1) == tiny::Outcome.Yielded {
        var which: i64 = -1;
        for f, i in job.frames {
            match f.native {
                Coerce m => {
                    which = match m.which { NumberPrototypeToString => 0, NumberPrototypeToFixed => 1, NumberPrototypeToExponential => 2, NumberPrototypeToPrecision => 3, _ => -1 };
                    if which < 0 { continue; }
                    let seen .= coverage[which]; seen.started = true;
                    if i + 1 >= job.frames.len { continue; }
                    let conversion = job.frames[i + 1];
                    match conversion.native {
                        Convert c => {
                            let running = i + 2 < job.frames.len;
                            if conversion.pc == convert_pc::Getter { if running { seen.getter = true; } else { seen.getter_result = true; } }
                            if conversion.pc == convert_pc::Result { if running { seen.value_of = true; } else { seen.value_of_result = true; } }
                            if conversion.index > 0 { seen.converted = true; }
                        },
                        _ => {},
                    }
                },
                _ => {},
            }
        }
        if which < 0 { continue; }
        saved += 1;
        stack = source::suspend_stack(job, stack); assert(stack >= 0);
        var c = snapshot::Control {}; let image = snapshot::capture(heap, [], c, 0, true); assert(c.error == snapshot::Error.None);
        heap_program::join(thread_spawn(number_formatting_saved, copy(image), stack));
        assert(source::resume_stack(job, stack));
    }
    for c in coverage { assert(c.started && c.getter && c.getter_result && c.value_of && c.value_of_result && c.converted); }
    assert(saved > 4 && job.status == tiny::Status.Complete && job.result.is_bool() && job.result.flag());
    assert(source::retire(job));
    print("serial source VM: Number formatting restored at all ", saved, " conversion cuts, including running getters/valueOf and pending results for all four methods");
}
// Digit work is charged even when the returned string is short. A limit
// sufficient for the result's allocation alone must still refuse the call.
thread_fn number_formatting_work(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap };
    for b in [source::Builtin.NumberPrototypeToString, source::Builtin.NumberPrototypeToFixed, source::Builtin.NumberPrototypeToExponential, source::Builtin.NumberPrototypeToPrecision] {
        let count: i64 = if b == source::Builtin.NumberPrototypeToString { 7 } else { 2 };
        let before = heap.work;
        let value = source::number_to_string(job, b, source::number(1.3), [source::number(count)]);
        assert(heap.fault == source::Fault.None && value.is_string());
        let allowance = 2 * source::str_len(heap, value) + 64;
        assert(heap.work - before > allowance);
        let limit = heap.limits.work; heap.limits.work = heap.work + allowance;
        source::number_to_string(job, b, source::number(1.3), [source::number(count)]);
        assert(heap.fault == source::Fault.WorkLimit); heap.fault = source::Fault.None; heap.limits.work = limit;
    }
}
fn main() {
    // --sampled: smoke.bb's debug build samples the long sweeps; the native
    // build, without it, runs every budget cut and limit point.
    let arguments = args();
    sampled = arguments.len == 2 && arguments[1] == "--sampled";
    let strings = arguments.len == 2 && arguments[1] == "--strings";
    let collections = arguments.len == 2 && arguments[1] == "--collections";
    let numbers = arguments.len == 2 && arguments[1] == "--numbers";
    let dates_only = arguments.len == 2 && arguments[1] == "--dates";
    assert(arguments.len == 1 || sampled || strings || collections || numbers || dates_only);
    // Goose tests use a fixed clock (light-cljs-940; date.goose): every
    // thread program this one spawns inherits it with its globals.
    source::date_clock = clock_mode::Fixed; source::date_clock_time = 1506098258091.0;
    sweep_lanes = min(8, max(1, hardware_threads() / 3));
    print("serial source VM: ", if sampled { "sampled" } else { "every" }, " budget cut and limit point, ", sweep_lanes, " sweep lanes");
    if collections { maps_and_sets(); collection_iteration_checks(); return; }
    if dates_only { dates(); return; }
    number_formatting_checks();
    if numbers { return; }
    string_methods_checks();
    if strings { return; }
    sampling_policy();
    array_lengths(); latin1_state_check();
    wrong_rows();
    heap_program::join(thread_spawn(fault_details));
    heap_program::join(thread_spawn(latin1_strings)); heap_program::join(thread_spawn(primitive_to_string_limits)); heap_program::join(thread_spawn(string_to_number_budget)); heap_program::join(thread_spawn(inline_slots)); heap_program::join(thread_spawn(extended_slots));
    check(embed_file("../corpus/synthetic/arithmetic.gsp"), "number:27.5");
    check(embed_file("../corpus/synthetic/control_flow.gsp"), "number:7307.0");
    check(embed_file("../corpus/synthetic/wide.gsp"), "number:299.0");
    check(embed_file("../corpus/synthetic/unicode.gsp"), "utf16:[55357,56832,55296]");
    check(embed_file("../corpus/serial/calls.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/arguments.gsp"), "boolean:true");
    argument_limits(embed_file("../corpus/serial/arguments.gsp"));
    heap_program::join(thread_spawn(arguments_objects, str(embed_file("../corpus/serial/arguments.gsp"))));
    check(embed_file("../corpus/serial/captures.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/mutations.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/control.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/numbers.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/strings.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/global-undefined.gsp"), "undefined");
    check(embed_file("../corpus/serial/global-this.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/global-missing.gsp"), "", source::Fault.ReferenceError);
    check(embed_file("../corpus/serial/negative-zero.gsp"), "number:-0");
    check(embed_file("../corpus/serial/nan.gsp"), "number:NaN");
    check(embed_file("../corpus/serial/tdz.gsp"), "", source::Fault.ReferenceError);
    check(embed_file("../corpus/serial/type-error.gsp"), "", source::Fault.TypeError);
    check(embed_file("../corpus/serial/not-callable.gsp"), "", source::Fault.TypeError);
    // +"3" converts by StringToNumber since light-cljs-827 (the Pants
    // engine's expectation in rust/src/frontend/goose.rs is the same).
    check(embed_file("../corpus/serial/unsupported-coercion.gsp"), "number:3.0");
    // StringToNumber charges work inside the dispatch loop's unary,
    // ToNumberPair and binary arms: at every work limit an uncut run and a
    // run in one-instruction slices stop alike and never overrun it.
    check(embed_file("../corpus/serial/string-to-number.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/string-to-number.gsp"));
    // ({}).toString() is the realm's Object.prototype.toString (light-cljs-788).
    check(embed_file("../corpus/serial/unsupported-prototype.gsp"), "utf16:[91,111,98,106,101,99,116,32,79,98,106,101,99,116,93]");
    // Every opcode exports (light-cljs-783): `new Date` on a dead path and in
    // a dead nested function never runs; a `using` declaration reached
    // (explicit resource management, light-cljs-772; after a construction,
    // light-cljs-831, and inside a for-of loop over a user iterable,
    // light-cljs-843, where `instanceof` would run, light-cljs-834) fails by
    // name even under a `catch`. A class constructor cannot be called.
    check(embed_file("../corpus/serial/unsupported-dead.gsp"), "number:7.0");
    check(embed_file("../corpus/serial/unsupported-reached.gsp"), "Fault.Unsupported:using_check", source::Fault.Unsupported);
    class_kinds(embed_file("../corpus/serial/calls.gsp"));
    check(embed_file("../corpus/serial/dormant-constants.gsp"), "number:7.0");
    check(embed_file("../corpus/serial/bigint-reached.gsp"), "Fault.Unsupported:const(BigInt)", source::Fault.Unsupported);
    bigint_constants(embed_file("../corpus/serial/dormant-constants.gsp"));
    // Direct eval (light-cljs-858): reached, it compiles in the caller's
    // scope and runs; replacing the global `eval` makes the marked call
    // ordinary; an indirect eval compiles and runs (light-cljs-856). Spread
    // arguments from a generator are collected (light-cljs-843) and checked
    // (light-cljs-850), and the marked call_spread of %eval% is a direct eval
    // too; the spread variants are checked at decode (direct_eval_decode). A
    // loop in direct eval code stops and resumes at every limit.
    check(embed_file("../corpus/serial/direct-eval-reached.gsp"), "number:2.0");
    check(embed_file("../corpus/serial/direct-eval-spread.gsp"), "number:2.0");
    check(embed_file("../corpus/serial/direct-eval-loop.gsp"), "number:25.0");
    // Spread-argument limits (light-cljs-850): collection stops after
    // exactly 65,536 `next` calls and 65,535 arguments enter; under a
    // 128-value stack limit both spread calls are a catchable StackLimit
    // (InternalError), Number's before it converts its first argument.
    heap_program::join(thread_spawn(spread_limits, str(embed_file("../corpus/serial/spread-limits.gsp")), 0, str("RangeError:65536:65535:1:1")));
    heap_program::join(thread_spawn(spread_limits, str(embed_file("../corpus/serial/spread-limits.gsp")), 128, str("RangeError:65536:InternalError:InternalError:0")));
    direct_eval_decode(embed_file("../corpus/serial/direct-eval-spread.gsp"));
    check(embed_file("../corpus/serial/direct-eval-replaced.gsp"), "number:2.0");
    check(embed_file("../corpus/serial/indirect-eval.gsp"), "number:2.0");
    // A loop in eval code stops and resumes at every limit (light-cljs-856).
    check(embed_file("../corpus/serial/eval-loop.gsp"), "number:25.0");
    // So do the Function constructor's conversions, in its DynamicFunction
    // frame, and the function it compiles (light-cljs-857).
    check(embed_file("../corpus/serial/function-constructor.gsp"), "number:25.0");
    // So do the Error constructors' ErrorConstruct frames and
    // Error.prototype.toString's ErrorText frame (light-cljs-870).
    check(embed_file("../corpus/serial/error-frames.gsp"), "boolean:true");
    // So do Object.defineProperty's, Reflect.defineProperty's and
    // Object.defineProperties's Descriptor frames, their key conversion and
    // built-in getters and setters on the general call path (light-cljs-881).
    check(embed_file("../corpus/serial/define-property-frames.gsp"), "boolean:true");
    // An array's object `length` converting twice above a Descriptor frame
    // and above a trapless proxy's [[DefineOwnProperty]] frame
    // (light-cljs-898), at every cut and limit.
    check(embed_file("../corpus/serial/array-length-definition.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/array-length-definition.gsp"));
    // Objects made non-extensible, sealed and frozen (light-cljs-882).
    check(embed_file("../corpus/serial/integrity-levels.gsp"), "boolean:true");
    // The Object statics that expose own keys (light-cljs-884): their Statics
    // frames, iterator closing and proxy traps at every budget cut.
    check(embed_file("../corpus/serial/object-statics.gsp"), "boolean:true");
    // Built-in receiver and argument conversions in Coerce frames
    // (light-cljs-900): object arguments whose valueOf and toString run
    // above the frame, one that throws and a symbol, at every budget cut.
    check(embed_file("../corpus/serial/number-conversions.gsp"), "boolean:true");
    // and the callbacks of mapv, a deferred map and swap! (setup 9 boots
    // the light-cljs runtime).
    check(embed_file("../corpus/serial/runtime-conversions.gsp"), "boolean:true", source::Fault.None, 9);
    // Math (light-cljs-901): Math.sumPrecise's SumPrecise frame over a user
    // iterator, its iterator closing and Math's Coerce frames at every budget
    // cut; and the Math.random stream across the job's promise jobs.
    check(embed_file("../corpus/serial/math-sum-precise.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/math-random.gsp"), "boolean:true");
    for call in 2 { heap_program::join(thread_spawn(sum_precise_limit, str(embed_file("../corpus/serial/math-sum-precise.gsp")), call)); }
    // A generator function's `constructor` is %GeneratorFunction%, pending
    // for the generators area (light-cljs-768), never Function.
    check(embed_file("../corpus/serial/function-kind-constructor.gsp"), "Fault.UnsupportedOperand:pending-constructor", source::Fault.UnsupportedOperand);
    fixed_cells(embed_file("../corpus/serial/mutations.gsp"));
    heap_program::join(thread_spawn(failed_job_isolation, str(embed_file("../corpus/serial/calls.gsp"))));
    allocation_limits(embed_file("../corpus/serial/mutations.gsp"), embed_file("../corpus/serial/strings.gsp"));
    flow_errors(embed_file("../corpus/serial/control.gsp"));
    heap_program::join(thread_spawn(runtime_boundary, str(embed_file("../corpus/branches-helper-0.pants.gsp"))));
    limits(embed_file("../corpus/serial/captures.gsp"));
    for image in [embed_file("../corpus/serial/calls.gsp"), embed_file("../corpus/serial/captures.gsp"), embed_file("../corpus/serial/control.gsp"), embed_file("../corpus/serial/arguments.gsp"), embed_file("../corpus/serial/mutations.gsp")] { limit_points(image); }
    heap_program::join(thread_spawn(factory, str(embed_file("../corpus/closure-captured.pants.gsp"))));
    malformed(embed_file("../corpus/serial/captures.gsp"));
    heap_program::join(thread_spawn(instruction_limit));
    control_flow();
    continuations();
    reclamation();
    duplicates();

    properties();
    scripts();
    primitive_methods();
    maps_and_sets();
    collection_iteration_checks();
    dates();
    regexp_boundaries();
    regexp_replace_limits();
    regexp_symbol_limits();
    key_enumeration();
    named_properties();
    heap_program::join(thread_spawn(realm_model, str(embed_file("../corpus/serial/calls.gsp"))));
    for which in 4 { heap_program::join(thread_spawn(to_object_opcode, which)); }
    for which in 9 { heap_program::join(thread_spawn(environment_opcodes, true, which)); heap_program::join(thread_spawn(environment_opcodes, false, which)); }
    // Image comparisons are bit-exact: NaN matches itself, -0 differs from +0.
    assert(source::same_bits(source::number(0.0 / 0.0), source::number(0.0 / 0.0)) && !source::same_bits(source::number(0.0), source::number(-0.0)));
    print("serial source VM: calls/captures/cells/properties/truth/UTF16/errors, exact slices and limits passed");
}
// Reclamation inside a job (light-cljs-847; reclaim.goose). Whether the
// heap's tables validate as a snapshot does (snapshot::validate): every
// link in range, runs exclusive, the key index whole.
fn image_valid(heap: const source::Heap&) -> bool {
    var c = snapshot::Control { bytes: 1 << 40, work: 1 << 40 };
    let none: snapshot::Binding[] = [];
    let ok = snapshot::validate_heap(heap, none, c);
    if !ok { print("reclaimed heap does not validate: ", c.error); }
    return ok;
}
// A collection after every slice of `slice` instructions (every budget cut
// for 1), whether or not the job passed a margin: the run ends with the
// uncut run's value, and the heap validates after every `every`th
// collection. Every live value a frame, a native frame, a suspended
// generator or async function, a promise or the job queue holds survives
// the slides.
thread_fn reclaim_cuts(bytes: u8[], expected: u8[], slice: i64, every: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []);
    // Eval code compiles into the heap's code (tagged-templates).
    var job = source::Job { heap: heap, writable_code: code }; assert(source::start(job, entry, []));
    var cuts: i64 = 0;
    while source::run(job, slice) == tiny::Outcome.Yielded && !job.effect_pending {
        heap.reclaim = true; source::reclaim(job); cuts += 1;
        assert(heap.reclaims == cuts && !heap.reclaim);
        if cuts % every == 0 { assert(image_valid(heap)); }
    }
    if job.status != tiny::Status.Complete { var fault: u8[>..] = []; source::describe_fault(fault, code, job); print("reclaim_cuts: slice ", slice, " cut ", cuts, " ", fault, " function=", job.fault_function, " pc=", job.fault_pc, " thrown=", job.thrown); flush_stdout(); }
    assert(job.status == tiny::Status.Complete && (cuts > 0 || slice > 1));
    var output: u8[>..] = []; source::canonical(heap, job.result, output); assert(output[..] == expected);
    assert(image_valid(heap));
    source::retire(job);
}
// Whether every Map and Set of the heap finds each live key at its entry
// (light-cljs-943; collections.goose find_entry).
fn collections_consistent(heap: const source::Heap&) -> bool {
    for o in heap.nodes.len {
        let n = heap.nodes[o];
        if n.kind != node_kind::Collection || n.count == 0 { continue; }
        let flavor: i64 = n.length; let stride = source::entry_stride(flavor); let start: i64 = n.start; let used: i64 = n.function;
        for p in used {
            let k = heap.values[start + p * stride];
            if !k.is_hole() && source::find_entry(heap, o, k, source::entry_hash(heap, k)) != p { return false; }
        }
    }
    return true;
}
// map-set-construction.js (light-cljs-943) in slices of 7 instructions, a
// collection inside the job at every cut: the collections that move the
// maps' object and symbol keys rebuild their indexes, every collection
// finds each of its keys afterwards, and the job's lookups answer.
thread_fn collection_rehash(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    while source::run(job, 7) == tiny::Outcome.Yielded && !job.effect_pending {
        heap.reclaim = true; source::reclaim(job);
        assert(collections_consistent(heap));
    }
    if job.status != tiny::Status.Complete || heap.rehashes == 0 { var fault: u8[>..] = []; source::describe_fault(fault, code, job); print("collection_rehash: ", job.status, " ", fault, " rehashes ", heap.rehashes, " reclaims ", heap.reclaims); flush_stdout(); }
    assert(job.status == tiny::Status.Complete && heap.rehashes > 0);
    var output: u8[>..] = []; source::canonical(heap, job.result, output); assert(output[..] == "boolean:true");
    assert(image_valid(heap));
    source::retire(job);
}
// An image run without an instruction budget, as the conformance runner
// runs scripts: it ends with `fault` (true when none) after at least
// `minimum` collections and at most `maximum`. A job that stays below its
// margins collects nothing. The margins are the job's: set when it starts,
// gone once it retires.
thread_fn reclaim_run(bytes: u8[], fault: source::Fault, minimum: i64, maximum: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code, limits: source::Limits { steps: 1 << 50, work: 1 << 50 } }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap }; assert(source::start(job, entry, []));
    assert(heap.slack.nodes == (heap.limits.nodes - heap.nodes.len) / 2 && heap.slack.values > 0 && heap.slack.units > 0);
    let outcome = source::run(job, -1);
    if heap.reclaims < minimum || heap.reclaims > maximum { print("collections: ", heap.reclaims); }
    assert(job.fault == fault && heap.reclaims >= minimum && heap.reclaims <= maximum);
    if fault == source::Fault.None {
        assert(outcome == tiny::Outcome.Complete);
        var output: u8[>..] = []; source::canonical(heap, job.result, output); assert(output[..] == "boolean:true");
    } else { assert(outcome == tiny::Outcome.Failed); }
    assert(image_valid(heap));
    source::retire(job);
    assert(heap.slack.nodes == 0 && heap.slack.units == 0 && !heap.reclaim);
}
// The write log through a collection: its first `observed` entry, a string
// only the log still names, survives where the job keeps logged values and
// reads undefined where it does not.
thread_fn reclaim_observed(bytes: u8[], logged: bool) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code, limits: source::Limits { steps: 1 << 50, work: 1 << 50 } }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap, logged_values: logged }; assert(source::start(job, entry, []));
    assert(source::run(job, -1) == tiny::Outcome.Complete && heap.reclaims >= 1);
    var first = source::js_null();
    for w in job.writes { if first.is_null() && source::key_is(heap, w.key, "observed") { first = w.value; } }
    var text: u8[>..] = []; source::canonical(heap, first, text);
    assert(text[..] == (if logged { "utf16:[118,49]" } else { "undefined" }));
    assert(image_valid(heap));
    source::retire(job);
}
// A collection that discards a mapped parameter's arguments object
// (light-cljs-867) at the job's work limit: the parameter's value, a fresh
// string the redefinition moved to a shape key (or, `dictionary`, a record)
// of the object, is read without charging work, kept and relocated, and the
// cell becomes an ordinary binding holding it.
thread_fn mapped_reclaim_work_limit(bytes: u8[], dictionary: bool) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap }; assert(source::start(job, entry, []));
    // Garbage below the object, so the slide moves the cell and its value.
    for i in 8 { assert(source::allocate(heap, source::Node { kind: node_kind::Object }).is_object()); }
    let kept = source::text(heap, "kept");
    var params: source::Value[2] = [source::number(1), source::number(2)];
    let a = source::new_mapped_arguments(heap, [source::number(1), source::number(2)], source::js_undefined(), params[..]);
    let zero = source::index_key(heap, 0);
    assert(source::define_property(heap, a, zero, kept, source::attr_writable() | source::attr_configurable()) && source::object_element(heap, a.id(), 0).is_hole());
    if dictionary { assert(source::delete_property(heap, a, source::key_named(heap, "length")) && source::node(heap, a.id()).initialized()); }
    assert(heap.fault == source::Fault.None && source::node(heap, params[0].id()).namespace_value == zero);
    job.operands.push(params[0]);
    let nodes = heap.nodes.len; let work = heap.work;
    heap.limits.work = heap.work;
    heap.reclaim = true; source::reclaim(job);
    assert(heap.reclaims == 1 && heap.fault == source::Fault.None && heap.work == work && heap.nodes.len < nodes);
    let c = job.operands.pop();
    assert(c.id() < params[0].id() && source::node(heap, c.id()).kind == node_kind::Binding);
    var text: u8[>..] = []; source::canonical(heap, source::node(heap, c.id()).value, text);
    if text[..] != "utf16:[107,101,112,116]" { print("detached value: ", text); }
    assert(text[..] == "utf16:[107,101,112,116]");
    assert(image_valid(heap));
    source::retire(job);
}
// Math.sumPrecise's element limit (light-cljs-901; the Pants engine's
// element_limit_raises_range_error_before_type_validation): math-sum-precise.js
// run one step a slice, with the count of its `call`th SumPrecise frame
// fast-forwarded to 2^53 - 1 once it holds one element. The next element is
// a RangeError, checked before its type, that closes the iterator: a Number
// in call 0, uncaught, so the job fails RangeError; the string "2" in call
// 1, inside a try whose catch sees no TypeError, so the case answers false.
thread_fn sum_precise_limit(bytes: u8[], call: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap, writable_code: code }; assert(source::start(job, source::closure(heap, 0, []), []));
    var calls: i64 = -1; var inside = false; var set = false;
    while source::run(job, 1) == tiny::Outcome.Yielded {
        var at: i64 = -1;
        for f, i in job.frames { match f.native { SumPrecise => { at = i; }, _ => {} } }
        if at >= 0 && !inside { calls += 1; }
        inside = at >= 0;
        if !set && at >= 0 && calls == call && job.frames[at].index == 1 { job.frames[at].index = sum_layout::MaxElements; set = true; }
    }
    assert(set);
    if call == 0 { assert(job.status == tiny::Status.Failed && job.fault == source::Fault.RangeError); }
    else {
        assert(job.status == tiny::Status.Complete);
        var output: u8[>..] = []; source::canonical(heap, job.result, output); assert(output[..] == "boolean:false");
    }
    source::retire(job);
}
fn reclamation() {
    for dictionary in [false, true] { heap_program::join(thread_spawn(mapped_reclaim_work_limit, str(embed_file("../corpus/serial/calls.gsp")), dictionary)); }
    // 600,000 garbage objects, arrays, strings and closures: each loop
    // passes a margin, and the live set stays small.
    heap_program::join(thread_spawn(reclaim_run, str(embed_file("../corpus/serial/reclaim-loops.gsp")), source::Fault.None, 6, 64));
    // A collection inside a running and a suspended generator, a promise
    // job with a pending promise and two suspended async functions, a
    // for-of body and map's callbacks: one in each of the eight churns.
    heap_program::join(thread_spawn(reclaim_run, str(embed_file("../corpus/serial/reclaim-roots.gsp")), source::Fault.None, 8, 16));
    // Strings that pass the unit margin within a few instructions, and a
    // held set near the node limit that the job drops and then needs freed.
    heap_program::join(thread_spawn(reclaim_run, str(embed_file("../corpus/serial/reclaim-bursts.gsp")), source::Fault.None, 3, 32));
    for logged in [false, true] { heap_program::join(thread_spawn(reclaim_observed, str(embed_file("../corpus/serial/reclaim-observed.gsp")), logged)); }
    // A live set over the node limit still ends MemoryLimit, after the
    // collections that could not free enough.
    heap_program::join(thread_spawn(reclaim_run, str(embed_file("../corpus/serial/reclaim-live.gsp")), source::Fault.MemoryLimit, 1, 8));
    // Closures keep 300 mapped parameters whose arguments objects, each
    // holding a 4,000-element array, only those parameters' cells name: the
    // collections detach the cells and discard the objects, so the job
    // completes within the value limit it would otherwise pass
    // (light-cljs-867).
    heap_program::join(thread_spawn(reclaim_run, str(embed_file("../corpus/serial/sloppy-mapped-reclaim.gsp")), source::Fault.None, 1, 16));
    // Jobs that stay small never collect.
    heap_program::join(thread_spawn(reclaim_run, str(embed_file("../corpus/serial/generators.gsp")), source::Fault.None, 0, 0));
    heap_program::join(thread_spawn(reclaim_run, str(embed_file("../corpus/serial/async.gsp")), source::Fault.None, 0, 0));
    // Forced collections at every budget cut and at other phases.
    for image in [embed_file("../corpus/serial/generators.gsp"), embed_file("../corpus/serial/async.gsp"), embed_file("../corpus/serial/generator-loop.gsp"), embed_file("../corpus/serial/for-of.gsp"), embed_file("../corpus/serial/builtin-iterators.gsp"),
                  embed_file("../corpus/serial/native-frame.gsp"), embed_file("../corpus/serial/array-callbacks.gsp"), embed_file("../corpus/serial/array-callback-methods.gsp"), embed_file("../corpus/serial/array-mutators.gsp"), embed_file("../corpus/serial/array-to-spliced.gsp"), embed_file("../corpus/serial/array-sort.gsp"), embed_file("../corpus/serial/array-copy.gsp"), embed_file("../corpus/serial/array-push-join.gsp"), embed_file("../corpus/serial/bound-functions.gsp"), embed_file("../corpus/serial/sloppy-function-text.gsp"), embed_file("../corpus/serial/sloppy-arguments-objects.gsp"), embed_file("../corpus/serial/sloppy-mapped-arguments.gsp"), embed_file("../corpus/serial/sloppy-with.gsp"), embed_file("../corpus/serial/to-primitive.gsp"), embed_file("../corpus/serial/finally.gsp"),
                  embed_file("../corpus/serial/proxy-for-in.gsp"), embed_file("../corpus/serial/proxy-get.gsp"), embed_file("../corpus/serial/proxy-set-delete.gsp"), embed_file("../corpus/serial/proxy-traps.gsp"), embed_file("../corpus/serial/proxy-integrity.gsp"), embed_file("../corpus/serial/proxy-copy.gsp"), embed_file("../corpus/serial/for-in.gsp"), embed_file("../corpus/serial/object-rest.gsp"), embed_file("../corpus/serial/accessors.gsp"), embed_file("../corpus/serial/prototypes.gsp"),
                  embed_file("../corpus/serial/deletes.gsp"), embed_file("../corpus/serial/captures.gsp"), embed_file("../corpus/serial/calls.gsp"), embed_file("../corpus/serial/strings.gsp"), embed_file("../corpus/serial/construct.gsp"),
                  embed_file("../corpus/serial/array-names.gsp"), embed_file("../corpus/serial/function-names.gsp"), embed_file("../corpus/serial/index-keys.gsp"), embed_file("../corpus/serial/mutations.gsp"), embed_file("../corpus/serial/tagged-templates.gsp"), embed_file("../corpus/serial/error-frames.gsp"), embed_file("../corpus/serial/define-property-frames.gsp"), embed_file("../corpus/serial/array-length-definition.gsp"), embed_file("../corpus/serial/integrity-levels.gsp"), embed_file("../corpus/serial/object-statics.gsp"), embed_file("../corpus/serial/number-conversions.gsp"), embed_file("../corpus/serial/symbols.gsp"), embed_file("../corpus/serial/regexp-construction.gsp"), embed_file("../corpus/serial/regexp-exec.gsp"), embed_file("../corpus/serial/regexp-replace.gsp"), embed_file("../corpus/serial/regexp-symbols.gsp"), embed_file("../corpus/serial/regexp-form-values.gsp"), embed_file("../corpus/serial/classes.gsp"), embed_file("../corpus/serial/derived-classes.gsp"), embed_file("../corpus/serial/private-elements.gsp"), embed_file("../corpus/serial/math-sum-precise.gsp"), embed_file("../corpus/serial/math-random.gsp"),
                  embed_file("../corpus/serial/map-set-construction.gsp"), embed_file("../corpus/serial/weak-collections.gsp")] {
        for slice in [1, 5, 61] { heap_program::join(thread_spawn(reclaim_cuts, str(image), str("boolean:true"), slice, if slice == 1 { 211 } else { 1 })); }
    }
    print("serial source VM: reclamation inside a job past its margins, at every budget cut, and MemoryLimit over a live set passed");
}
// Control flow (light-cljs-786). Each runs in a thread program of its own.
fn control_flow() {
    // try/catch/finally with return, break, continue and throw through and
    // out of finally blocks, nested finally; and `+` on objects, whose
    // valueOf runs in a native ToPrimitive frame and whose exception unwinds
    // through it. Every budget cut matches the uncut run.
    check(embed_file("../corpus/serial/finally.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/native-frame.gsp"), "boolean:true");
    // ToPrimitive in every operator family (light-cljs-828): arithmetic,
    // relational, `==`, unary and `++`, a template substitution, property
    // keys, Symbol.toPrimitive's hints and a getter-supplied method, each
    // conversion once at every cut.
    check(embed_file("../corpus/serial/to-primitive.gsp"), "boolean:true");
    // A Symbol.toPrimitive getter the test installs: its function, null,
    // non-callable and throwing results.
    check(embed_file("../corpus/serial/to-primitive-getter.gsp"), "boolean:true", source::Fault.None, 4);
    // instanceof (light-cljs-834): getters of Symbol.hasInstance and
    // `prototype` the test installs, user methods and their exceptions run
    // above the operator's HasInstance native frame at every cut.
    check(embed_file("../corpus/serial/instanceof-hooks.gsp"), "boolean:true", source::Fault.None, 6);
    // for-of (light-cljs-843): GetIterator's phases (a user @@iterator
    // method, a `next` getter and, with setup 7, an @@iterator getter the
    // test installs), `next`, the body and `return`, each cut resuming with
    // the same result; each limit met uncut or one instruction a slice stops
    // at the same point.
    check(embed_file("../corpus/serial/for-of.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/for-of.gsp"), "boolean:true", source::Fault.None, 7);
    heap_program::join(thread_spawn(iterator_getter_ran, str(embed_file("../corpus/serial/for-of.gsp"))));
    limit_points(embed_file("../corpus/serial/for-of.gsp"));
    // The built-in iterators (light-cljs-844): `length` getters, valueOf and
    // element getters above %ArrayIteratorPrototype%.next's native frame,
    // keys and entries, a string's code points and a String object's
    // ToString above String.prototype[@@iterator]'s, at every cut and limit.
    check(embed_file("../corpus/serial/builtin-iterators.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/builtin-iterators.gsp"));
    for shape in 2 { for boundary in 4 { heap_program::join(thread_spawn(iterator_source, str(embed_file("../corpus/serial/builtin-iterator-receiver.gsp")), shape, boundary)); } }
    // for-in over proxies (light-cljs-845): handler getters, traps that
    // loop, a key list's `length` and element getters and a descriptor's
    // field getters in Proxy frames above a ForIn frame, at every cut and
    // limit; a proxy's [[Get]] and [[HasProperty]] traps, forwarding and
    // invariant checks in Proxy frames above the reader (light-cljs-890).
    check(embed_file("../corpus/serial/proxy-for-in.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/proxy-for-in.gsp"));
    check(embed_file("../corpus/serial/proxy-get.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/proxy-get.gsp"));
    // A proxy's [[Set]] and [[Delete]] (light-cljs-890): trap values,
    // receivers and both answer modes, a forwarded setter, a restart on a
    // proxy of the target's chain, an array's `length` conversions and the
    // invariants; and the traps of light-cljs-891 (apply, construct,
    // defineProperty, the extensibility and prototype traps with a proxy
    // target's in their invariants, a revocable proxy), at every cut and
    // limit (light-cljs-896).
    check(embed_file("../corpus/serial/proxy-set-delete.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/proxy-set-delete.gsp"));
    check(embed_file("../corpus/serial/proxy-traps.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/proxy-traps.gsp"));
    // Object.seal, freeze, isSealed and isFrozen of a proxy above their
    // Statics frame, and a proxy target's isExtensible, ownKeys and
    // getOwnPropertyDescriptor in the ownKeys invariants (light-cljs-897),
    // at every cut and limit.
    check(embed_file("../corpus/serial/proxy-integrity.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/proxy-integrity.gsp"));
    // Object spread, object rest and getOwnPropertyDescriptor of a proxy
    // above CopyData and Descriptor frames, and a proxy target's
    // getOwnPropertyDescriptor and isExtensible in that trap's invariants
    // (light-cljs-895), at every cut and limit.
    check(embed_file("../corpus/serial/proxy-copy.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/proxy-copy.gsp"));
    // map and forEach (light-cljs-789): their callbacks, getters and the
    // length's valueOf run in the built-in's native frame.
    check(embed_file("../corpus/serial/array-callbacks.gsp"), "boolean:true");
    // filter, reduce, some, every, the find family, flatMap and the search
    // methods (light-cljs-908): deleting callbacks, a species constructor
    // behind getters, conversions and a proxy's has trap.
    check(embed_file("../corpus/serial/array-callback-methods.gsp"), "boolean:true");
    // pop, shift, unshift, splice, reverse, fill and copyWithin
    // (light-cljs-909): every Get, HasProperty, Set and delete a step of
    // its own, over holes, accessors, a proxy and a species constructor.
    check(embed_file("../corpus/serial/array-mutators.gsp"), "boolean:true");
    // and toSpliced, which the Pants engine lacks.
    check(embed_file("../corpus/serial/array-to-spliced.gsp"), "boolean:true");
    // sort and toSorted (light-cljs-910): every comparison, conversion,
    // read and write of the merge sort a step of its own.
    check(embed_file("../corpus/serial/array-sort.gsp"), "boolean:true");
    // slice, concat, flat, toReversed, with, Array.of and Array.from
    // (light-cljs-911), Array.from's iterator closed under its handler.
    check(embed_file("../corpus/serial/array-copy.gsp"), "boolean:true");
    // push, join and toString (light-cljs-842): a push onto an array-like
    // through its `length` getter, valueOf and setters, and joins whose
    // elements and separator run toString, at every cut.
    check(embed_file("../corpus/serial/array-push-join.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/array-push-join.gsp"));
    push_receivers(embed_file("../corpus/serial/array-push-receiver.gsp"));
    join_limits(embed_file("../corpus/serial/array-join-strings.gsp"));
    // Bound functions (light-cljs-852) through Forward frames, at every
    // cut and limit point.
    check(embed_file("../corpus/serial/bound-functions.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/bound-functions.gsp"));
    // bind's metadata reads from targets the test prepares: getters above
    // the Bind frame, a throwing getter, non-number lengths, a non-string
    // name, at every cut.
    check(embed_file("../corpus/serial/bound-metadata.gsp"), "boolean:true", source::Fault.None, 8);
    // Function.prototype.toString from the image's source text and
    // %ThrowTypeError% as the caller/arguments accessors (light-cljs-853),
    // at every cut and limit point.
    check(embed_file("../corpus/serial/sloppy-function-text.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/sloppy-function-text.gsp"));
    text_kinds(embed_file("../corpus/serial/function-text-kinds.gsp"));
    // Arguments objects as ordinary objects (light-cljs-854): writes,
    // deletes, for-in and `callee` of unmapped and mapped objects, at every
    // cut (and collection, in reclamation). No limit points: its rows catch
    // TypeErrors, so a stack limit there is caught as any RangeError is.
    check(embed_file("../corpus/serial/sloppy-arguments-objects.gsp"), "boolean:true");
    // Mapped arguments objects (light-cljs-860): parameters aliased through
    // closures, after their calls, across yields and after deletes, at
    // every cut and limit point (and collection, in reclamation).
    check(embed_file("../corpus/serial/sloppy-mapped-arguments.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/sloppy-mapped-arguments.gsp"));
    // `with` statements (light-cljs-855): object environments, @@unscopables
    // and accessors in native frames, at every cut and limit point.
    check(embed_file("../corpus/serial/sloppy-with.gsp"), "boolean:true");
    limit_points(embed_file("../corpus/serial/sloppy-with.gsp"));
    // Tagged templates (light-cljs-862): per-site template objects through
    // loops, a generator, closures, eval code and a Function body, and
    // frozen arrays, at every cut (and collection, in reclamation). No
    // limit points: its rows catch TypeErrors.
    check(embed_file("../corpus/serial/tagged-templates.gsp"), "boolean:true");
    // [[Construct]] (light-cljs-831): ordinary functions with new.target and
    // the return override, through finally and a generator yielding inside
    // the constructor, the realm's constructors and a non-constructor's
    // TypeError, at every cut; F patched to a base class constructs alike
    // and to a derived class throws a ReferenceError at its first `this`.
    check(embed_file("../corpus/serial/construct.gsp"), "boolean:true");
    construct_kinds(embed_file("../corpus/serial/construct.gsp"));
    // 9,999 frames of f above the entry frame fit the 10,000-frame limit, and
    // a deeper recursion is caught; one frame less fails it uncaught.
    let depth = embed_file("../corpus/serial/depth.gsp");
    heap_program::join(thread_spawn(depth_limit, str(depth), 10000, source::Fault.None));
    heap_program::join(thread_spawn(depth_limit, str(depth), 9999, source::Fault.StackLimit));
    for sliced in [false, true] {
        heap_program::join(thread_spawn(cancelled_job, str(embed_file("../corpus/serial/cancel.gsp")), sliced, 0));
        heap_program::join(thread_spawn(cancelled_job, str(embed_file("../corpus/serial/cancel-break.gsp")), sliced, 1));
        heap_program::join(thread_spawn(cancelled_job, str(embed_file("../corpus/serial/loop.gsp")), sliced, 2));
        heap_program::join(thread_spawn(cancelled_job, str(embed_file("../corpus/serial/cancel-fault.gsp")), sliced, 3));
        heap_program::join(thread_spawn(cancelled_job, str(embed_file("../corpus/serial/cancel.gsp")), sliced, 4));
        for mode in 3 { heap_program::join(thread_spawn(cancelled_for_of, str(embed_file("../corpus/serial/cancel-for-of.gsp")), sliced, mode)); }
        heap_program::join(thread_spawn(cancelled_eval, str(embed_file("../corpus/serial/cancel-eval.gsp")), sliced, str("inner ")));
        heap_program::join(thread_spawn(cancelled_eval, str(embed_file("../corpus/serial/cancel-direct-eval.gsp")), sliced, str("inner outer ")));
        if !sliced { heap_program::join(thread_spawn(eval_source_limit, str(embed_file("../corpus/serial/eval-source-limit.gsp")))); }
    }
    heap_program::join(thread_spawn(pending_completions, str(embed_file("../corpus/serial/calls.gsp"))));
    print("serial source VM: finally/completions, native ToPrimitive frames, 10,000-frame depth and cancellation passed");
}
// Array.prototype.push onto a receiver in rows the job did not allocate
// (light-cljs-842, decision 3): a dense array, a dictionary array, an
// array-like object and an empty dense array, below the job's protected or
// owned rows or in a foreign range, with 0, 1 and 2 items. Each faults
// NativeBoundary in push's native frame and leaves every node, value and
// property row as it was; the same receivers the job may write take the push.
fn push_receivers(bytes: const u8[:]) {
    for receiver in 4 { for boundary in 4 { for n in 3 { heap_program::join(thread_spawn(push_receiver, str(bytes), receiver, boundary, n)); } } }
}
thread_fn push_receiver(bytes: u8[], receiver: i64, boundary: i64, n: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let start = heap.nodes.len;
    let o = source::allocate(heap, source::Node { kind: if receiver == 2 { node_kind::Object } else { node_kind::Array } });
    if receiver <= 1 { assert(source::put(heap, o, source::text(heap, "0"), source::number(1)) && source::put(heap, o, source::text(heap, "1"), source::number(2))); }
    if receiver == 1 { assert(source::put(heap, o, source::text(heap, "9000"), source::number(3)) && source::node(heap, o.id()).initialized()); }
    if receiver == 2 { assert(source::put(heap, o, source::text(heap, "length"), source::number(1))); }
    let end = heap.nodes.len;
    let length: i64 = if receiver == 0 { 2 } else if receiver == 1 { 9001 } else if receiver == 2 { 1 } else { 0 };
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap };
    if boundary == 0 { job.protected_nodes = end; } else if boundary == 1 { job.owned_nodes = end; } else if boundary == 2 { job.foreign.push(start as u32); job.foreign.push(end as u32); }
    assert(source::start(job, entry, [o, source::number(n)]));
    let nodes = source::plain_nodes(heap.nodes, heap.extras); let values = source::plain_rows(heap.values); let properties = source::plain_rows(heap.properties);
    let outcome = source::run(job, -1);
    if boundary == 3 {
        assert(outcome == tiny::Outcome.Complete && job.result.num() == length + n);
        let after = source::get(heap, o, source::text(heap, "length"));
        assert(heap.fault == source::Fault.None && after.num() == length + n);
        return;
    }
    // The refusal is push's (its native frame, function -1), not a read's.
    assert(outcome == tiny::Outcome.Failed && job.fault == source::Fault.NativeBoundary && job.fault_function == -1);
    assert(source::plain_nodes(heap.nodes, heap.extras) == nodes && source::plain_rows(heap.values) == values && source::plain_rows(heap.properties) == properties);
}
// The built-in array iterators over a source the job did not allocate
// (builtin-iterator-receiver.js, light-cljs-844, decision 3): a dense array
// (shape 0) or an array-like (1) below the job's protected or owned rows,
// in a foreign range, or the job's own (boundary 3). A cursor only reads
// its source: values(), entries() and, for the array, for-of complete with
// the same result and leave every row the source had as it was.
thread_fn iterator_source(bytes: u8[], shape: i64, boundary: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let start = heap.nodes.len;
    let o = source::allocate(heap, source::Node { kind: if shape == 0 { node_kind::Array } else { node_kind::Object } });
    assert(source::put(heap, o, source::text(heap, "0"), source::number(1)) && source::put(heap, o, source::text(heap, "1"), source::number(2)));
    if shape == 1 { assert(source::put(heap, o, source::text(heap, "length"), source::number(2))); }
    let end = heap.nodes.len;
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap };
    if boundary == 0 { job.protected_nodes = end; } else if boundary == 1 { job.owned_nodes = end; } else if boundary == 2 { job.foreign.push(start as u32); job.foreign.push(end as u32); }
    assert(source::start(job, entry, [o]));
    let nodes = source::plain_nodes(heap.nodes[..end], heap.extras); let values = source::plain_rows(heap.values); let properties = source::plain_rows(heap.properties);
    assert(source::run(job, -1) == tiny::Outcome.Complete);
    assert(source::key_is(heap, job.result, if shape == 0 { "120112" } else { "1201" }));
    assert(source::plain_nodes(heap.nodes[..end], heap.extras) == nodes && source::plain_rows(heap.values)[..values.len] == values[..] && source::plain_rows(heap.properties)[..properties.len] == properties[..]);
}
// Array.prototype.join's pieces (light-cljs-842): long Latin-1 and UTF-16
// elements and separators, a null element. The uncut join gives the
// expected units in their canonical encoding; a work limit below the pieces'
// code units fails WorkLimit, and a unit limit below them MemoryLimit, both
// in join's native frame; exactly enough units completes.
fn join_limits(bytes: const u8[:]) {
    for wide in 2 { for mode in 4 { heap_program::join(thread_spawn(join_limit, str(bytes), wide, mode)); } }
}
thread_fn join_limit(bytes: u8[], wide: i64, mode: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var narrow_units:    u8[>..]  = []; for i in 400 { narrow_units.push((97 + i % 26) as u8); }
    var wide_units:      u16[>..] = []; for i in 300 { wide_units.push(((if wide == 1 { 256 } else { 65 }) + i % 50) as u16); }
    var separator_units: u16[>..] = []; for i in 50 { separator_units.push(if wide == 1 && i == 0 { 8364 } else { 45 }); }
    let narrow = source::text(heap, narrow_units); let other = source::string(heap, wide_units); let separator = source::string(heap, separator_units);
    let a = source::allocate(heap, source::Node { kind: node_kind::Array });
    let elements: source::Value[5] = [narrow, other, narrow, source::js_null(), narrow];
    for v, i in elements { assert(source::set_element(heap, a, i, v)); }
    // The joined units, as the join builds them.
    var expected: u16[>..] = [];
    for v, i in elements {
        if i > 0 { expected.append(separator_units); }
        if v.is_string() { source::append_utf16(heap, v, expected); }
    }
    let total = expected.len; assert(total == 3 * 400 + 300 + 4 * 50);
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap };
    assert(source::start(job, entry, [a, separator]));
    if mode == 1 { heap.limits.work = heap.work + total - 1; }
    if mode == 2 { heap.limits.units = source::unit_rows(heap) + total - 1; }
    if mode == 3 { heap.limits.units = source::unit_rows(heap) + total; }
    let outcome = source::run(job, -1);
    if mode == 1 || mode == 2 {
        assert(outcome == tiny::Outcome.Failed && job.fault == (if mode == 1 { source::Fault.WorkLimit } else { source::Fault.MemoryLimit }) && job.fault_function == -1);
        return;
    }
    assert(outcome == tiny::Outcome.Complete && job.result.is_string());
    assert(source::utf16(heap, job.result)[..] == expected[..] && source::header(heap, job.result.sid()).wide == (wide == 1));
}
// Generators, async functions and promise jobs (light-cljs-790;
// continuations.goose). Every budget cut matches the uncut run, so
// suspension, resumption and the job queue are data the loop resumes at
// any instruction or promise job.
fn continuations() {
    // A generator yielding through finally blocks, return() and throw() on
    // suspended generators, an exception completing one, re-entry.
    check(embed_file("../corpus/serial/generators.gsp"), "boolean:true");
    // Async functions awaiting fulfilled values and a rejected promise, the
    // order of several queued reactions and an adoption; a wrong order is
    // an unhandled rejection, which fails the job.
    check(embed_file("../corpus/serial/async.gsp"), "boolean:true");
    // An async entry completes with its promise's value; a promise that
    // never settles fails the job by name.
    check(embed_file("../corpus/serial/async-entry.gsp"), "utf16:[120,121]");
    check(embed_file("../corpus/serial/unsettled.gsp"), "", source::Fault.Unsettled);
    // Adoption follows the visible `then`: without one, a returned promise
    // is the value.
    check(embed_file("../corpus/serial/promise-then.gsp"), "utf16:[115,97,109,101,55]");
    heap_program::join(thread_spawn(continuation_rows, str(embed_file("../corpus/serial/generator-loop.gsp"))));
    for handled in [false, true] { heap_program::join(thread_spawn(rejection_outcomes, str(embed_file("../corpus/serial/async.gsp")), handled)); }
    heap_program::join(thread_spawn(rejected_resume, str(embed_file("../corpus/serial/generator-limit.gsp"))));
    for mode in 2 { for sliced in [false, true] { heap_program::join(thread_spawn(cancelled_continuation, str(embed_file("../corpus/serial/cancel-suspended.gsp")), mode, sliced)); } }
    print("serial source VM: generators, async functions and promise jobs as continuation records passed");
}
// 2,000 yields and 2,000 awaits reuse their activations' rows: no value
// rows per step, no continuation row per yield and one (the awaited
// value's promise) per await.
thread_fn continuation_rows(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let values = heap.values.len; let conts = heap.conts.len;
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    assert(source::run(job, -1) == tiny::Outcome.Complete && job.result.is_bool() && job.result.flag());
    assert(heap.values.len - values < 64 && heap.conts.len - conts < 2000 + 64 && heap.conts.len - conts >= 2000);
    assert(source::retire(job));
}
// A resumption the frame limit refuses leaves the generator suspended, at
// its start and at a yield (the Pants engine's
// generator_rejected_resume_preserves_suspension).
thread_fn rejected_resume(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code, limits: source::Limits { frames: 3 } }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    assert(source::run(job, -1) == tiny::Outcome.Complete && source::key_is(heap, job.result, "InternalError;Y7;InternalError;Y8;"));
    assert(source::retire(job));
}
// Cancellation (decision 4): the running activation's finally block runs,
// a yield or await in it ends that block, and the suspended generator's
// finally block never runs; mode 0 a resumed generator, mode 1 an async
// function a promise job resumed.
thread_fn cancelled_continuation(bytes: u8[], mode: i64, sliced: bool) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), [source::number(mode)]));
    assert(source::run(job, 2000) == tiny::Outcome.Yielded && job.draining == (mode == 1));
    let looped = job.writes.len; assert(looped > 0);
    assert(source::cancel(job));
    if sliced { while source::run(job, 1) == tiny::Outcome.Yielded {} } else { source::run(job, -1); }
    assert(job.status == tiny::Status.Failed && job.fault == source::Fault.Cancelled && !job.thrown);
    var expected: u8[>..] = []; for i in looped { expected.append("looped "); } expected.append("cleaned ");
    assert(written(heap, job)[..] == expected[..]);
    assert(source::retire(job));
}
// The job queue's ends, on hand-made promises in a job's heap: a rejection
// a reaction handles is no report (p adopted by q, q's reaction settling p
// again, a no-op), one nothing handles fails the job UnhandledRejection
// with its reason as the thrown value, once the entry's own jobs ran.
thread_fn rejection_outcomes(bytes: u8[], handled: bool) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    {
        var heap = source::Heap { code: code }; assert(source::initialize(heap));
        var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
        let p = source::new_promise(heap); let q = source::new_promise(heap);
        if handled { source::add_reaction(job, p.id(), q.id(), false); source::add_reaction(job, q.id(), p.id(), false); }
        source::settle_promise(job, p.id(), source::text(heap, "r"), true);
        assert(heap.fault == source::Fault.None && job.rejections.len == (if handled { 0 } else { 1 }) && job.queue.len == (if handled { 1 } else { 0 }));
        let outcome = source::run(job, -1);
        if handled {
            assert(outcome == tiny::Outcome.Complete && job.result.is_bool() && job.result.flag());
            assert(source::promise_state(heap, q.id()).state == promise_status::Rejected && source::promise_state(heap, q.id()).handled && source::promise_state(heap, p.id()).state == promise_status::Rejected);
        } else {
            assert(outcome == tiny::Outcome.Failed && job.fault == source::Fault.UnhandledRejection && job.thrown && source::key_is(heap, job.result, "r"));
        }
        assert(source::retire(job));
    }
}
// The property model (light-cljs-787): accessors (a getter's frame, a
// setter's native frame, an exception through it), prototype chains, `in`,
// delete and a strict assignment without a setter, every budget cut
// matching the uncut run; then the model's Goose functions.
fn properties() {
    check(embed_file("../corpus/serial/accessors.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/prototypes.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/deletes.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/getter-only.gsp"), "", source::Fault.TypeError);
    heap_program::join(thread_spawn(property_model));
    print("serial source VM: shapes, interned keys, attributes, accessors, dictionary mode, own-key order and prototype chains passed");
}
fn key(heap: source::Heap&, name: const u8[:]) -> source::Value { return source::key_named(heap, name); }
// Scripts (light-cljs-824): top-level declarations, global name resolution
// and the declaration checks, every budget cut matching the uncut run. The
// checks run over global properties the test installs (install): one script
// cannot make the oracles agree there, since the Pants engine reserves
// `undefined`, `NaN` and `Infinity` at compile time where QuickJS throws at
// run time.
// Reads and calls on primitive bases make no wrapper (light-cljs-833,
// decision 2): primitive-methods.js run for `rounds` rounds of number,
// string and boolean method calls; publishes its result and the node rows
// the job added.
struct Rounds { result: f64, rows: i64 }
thread_fn primitive_rounds(bytes: u8[], rounds: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []);
    let nodes = heap.nodes.len;
    var job = source::Job { heap: heap }; assert(source::start(job, entry, [source::number(rounds)]));
    assert(source::run(job, -1) == tiny::Outcome.Complete && job.fault == source::Fault.None);
    assert(qput(Rounds { result: job.result.num(), rows: heap.nodes.len - nodes }));
}
// RegExp matching's limits and ownership (light-cljs-933;
// regexp-boundaries.js, one run of each mode): a search, then a match's
// group copies, past the job's remaining work fail WorkLimit, which
// JavaScript cannot catch, the first before lastIndex is written and the
// second after; RegExp rows a later job does not own fault NativeBoundary
// when a global or sticky search would write their lastIndex, in the
// template's layout and in a dictionary one, and a plain one matches; and
// the d flag's reserve and five thousand group names complete.
fn regexp_boundaries() {
    let bytes = embed_file("../corpus/serial/regexp-boundaries.gsp");
    heap_program::join(thread_spawn(regexp_work_limit, str(bytes), 0, 1.0));
    heap_program::join(thread_spawn(regexp_work_limit, str(bytes), 1, 8192.0));
    heap_program::join(thread_spawn(regexp_image_rows, str(bytes)));
    heap_program::join(thread_spawn(regexp_boundary_reserve, str(bytes)));
    print("serial source VM: RegExp matching past the job's work fails WorkLimit (before and after the lastIndex write), an image RegExp's lastIndex write faults NativeBoundary, and the d flag's reserve and many group names pass");
}
// Mode `mode` with 600,000 units of work left at its start: WorkLimit,
// not thrown, its one RegExp's lastIndex `last`.
thread_fn regexp_work_limit(bytes: u8[], mode: i64, last: f64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    heap.limits.work = heap.work + 600000;
    var job = source::Job { heap: heap, writable_code: code };
    let m: f64 = mode;
    assert(source::start(job, source::closure(heap, 0, []), [source::number(m)]));
    assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.WorkLimit && !job.thrown);
    var found: i64 = 0;
    for n in heap.nodes { if n.kind == node_kind::RegExp { found += 1; assert(n.namespace_value.is_number() && n.namespace_value.num() == last); } }
    assert(found == 1 && source::retire(job));
}
fn regexp_member(heap: source::Heap&, o: source::Value, name: const u8[:]) -> source::Value {
    let v, getter = source::lookup(heap, o, source::key_named(heap, name));
    assert(heap.fault == source::Fault.None && !getter.is_object());
    return v;
}
// Mode 2's RegExps, made by one job, matched by later jobs that do not
// own them (Job.owned_nodes, as a reused worker's image rows are).
thread_fn regexp_image_rows(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var first = source::Job { heap: heap, writable_code: code };
    let two: f64 = 2;
    assert(source::start(first, source::closure(heap, 0, []), [source::number(two)]) && source::run(first, -1) == tiny::Outcome.Complete);
    let holder = first.result; assert(source::retire(first));
    let run = regexp_member(heap, holder, "run");
    let names: source::Name[4] = [source::Name { text: "plain" }, source::Name { text: "g" }, source::Name { text: "y" }, source::Name { text: "dict" }];
    for name, i in names {
        let r = regexp_member(heap, holder, name.text);
        assert(source::is_regexp_object(heap, r) && source::node(heap, r.id()).initialized() == (i == 3));
        var job = source::Job { heap: heap, owned_nodes: heap.nodes.len, writable_code: code };
        assert(source::start(job, run, [r, source::text(heap, "ba")], holder));
        let outcome = source::run(job, -1);
        if i == 0 { assert(outcome == tiny::Outcome.Complete && job.result.is_object()); }
        else {
            var detail: u16[>..] = []; for c in "write to an image row: lastIndex" { detail.push(c); }
            assert(outcome == tiny::Outcome.Failed && job.fault == source::Fault.NativeBoundary && job.detail[..] == detail[..]);
        }
        assert(source::retire(job));
        let last = regexp_member(heap, r, "lastIndex"); assert(last.is_number() && last.num() == 0);
    }
}
// Replacement's limits and ownership (light-cljs-934; regexp-replace-limits.js).
// The symbol methods' limits and ownership (light-cljs-937;
// regexp-symbol-limits.js): mode 0 bounded by its allowance alone (true),
// mode 1 with 600,000 units of work left (WorkLimit, as replace's), and
// image rows: a global RegExp's lastIndex reset and a live iterator's next
// fault NativeBoundary, a plain RegExp matches and searches, a done
// iterator answers.
fn regexp_symbol_limits() {
    let bytes = embed_file("../corpus/serial/regexp-symbol-limits.gsp");
    heap_program::join(thread_spawn(replace_allowance, str(bytes)));
    heap_program::join(thread_spawn(replace_work_limit, str(bytes), 1));
    heap_program::join(thread_spawn(symbol_image_rows, str(bytes)));
    print("serial source VM: the RegExp symbol methods past their allowance throw a catchable RangeError (execs, match strings, split pieces and captures), past the job's work WorkLimit; an image RegExp's lastIndex reset and an image iterator's next fault NativeBoundary");
}
// A later job's call of the image holder's `call` on its `argument` and
// "xa": the string `expected`, the number 1 for neither, or with `detail`
// NativeBoundary.
struct SymbolProbe { call: u8[..8], argument: u8[..8], expected: u8[..8], detail: u8[..64] = "" }
thread_fn symbol_image_rows(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var first = source::Job { heap: heap, writable_code: code };
    let two: f64 = 2;
    assert(source::start(first, source::closure(heap, 0, []), [source::number(two)]) && source::run(first, -1) == tiny::Outcome.Complete);
    let holder = first.result; assert(source::retire(first));
    let probes: SymbolProbe[5] = [
        SymbolProbe { call: "match", argument: "plain", expected: "1:a" }, SymbolProbe { call: "search", argument: "plain", expected: "" },
        SymbolProbe { call: "match", argument: "g", expected: "", detail: "write to an image row: lastIndex" },
        SymbolProbe { call: "next", argument: "done", expected: "true" }, SymbolProbe { call: "next", argument: "live", expected: "", detail: "write to an image row: an iterator's position" },
    ];
    for p in probes {
        let f = regexp_member(heap, holder, p.call); let a = regexp_member(heap, holder, p.argument);
        var job = source::Job { heap: heap, owned_nodes: heap.nodes.len, writable_code: code };
        assert(source::start(job, f, [a, source::text(heap, "xa")], holder));
        let outcome = source::run(job, -1);
        if p.detail.len > 0 {
            var detail: u16[>..] = []; for c in p.detail { detail.push(c); }
            assert(outcome == tiny::Outcome.Failed && job.fault == source::Fault.NativeBoundary && job.detail[..] == detail[..]);
        } else if p.expected.len > 0 { assert(outcome == tiny::Outcome.Complete && source::key_is(heap, job.result, p.expected)); }
        else { assert(outcome == tiny::Outcome.Complete && job.result.is_number() && job.result.num() == 1); }
        assert(source::retire(job));
    }
    let last = regexp_member(heap, regexp_member(heap, holder, "g"), "lastIndex"); assert(last.is_number() && last.num() == 0);
}
fn regexp_replace_limits() {
    let bytes = embed_file("../corpus/serial/regexp-replace-limits.gsp");
    heap_program::join(thread_spawn(replace_allowance, str(bytes)));
    heap_program::join(thread_spawn(replace_work_limit, str(bytes), 1));
    heap_program::join(thread_spawn(replace_work_limit, str(bytes), 3));
    heap_program::join(thread_spawn(replace_image_rows, str(bytes)));
    replace_scan_quantum();
    print("serial source VM: replacement past its allowance is a catchable RangeError (output, collected groups, template scans before a later name, capture counts), its units spent once; past the job's work WorkLimit (output, a search string's scan); an image RegExp's lastIndex reset faults NativeBoundary; scans run in bounded quanta");
}
// Mode 0, its operations (several million units of work, more than a
// million code units) bounded by their allowance alone: true.
thread_fn replace_allowance(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    heap.limits.work = heap.work + (1 << 40); heap.limits.units = 1 << 24;
    var job = source::Job { heap: heap, writable_code: code };
    let zero: f64 = 0;
    assert(source::start(job, source::closure(heap, 0, []), [source::number(zero)]) && source::run(job, -1) == tiny::Outcome.Complete);
    var output: u8[>..] = []; source::canonical(heap, job.result, output); assert(output[..] == "boolean:true");
    assert(source::retire(job));
}
// Mode 1 (a replacement's output) or 3 (a search string's scan) with
// 600,000 units of work left at its start: WorkLimit, not thrown, within
// that work.
thread_fn replace_work_limit(bytes: u8[], mode: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    heap.limits.work = heap.work + 600000;
    var job = source::Job { heap: heap, writable_code: code };
    let m: f64 = mode;
    assert(source::start(job, source::closure(heap, 0, []), [source::number(m)]));
    assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.WorkLimit && !job.thrown && heap.work <= heap.limits.work);
    assert(source::retire(job));
}
// A search string's scan (regexp_replace.goose find_units) stops once its
// quantum of work is spent and resumes from the first candidate it did not
// try: 'b' after 200,000 'a's is found in four quanta of 65,536.
fn replace_scan_quantum() {
    var hay: u8[>..] = []; hay.resize(200000, 97); hay.push(98);
    let needle: u8[] = [98];
    var from: i64 = 0; var quanta: i64 = 0; var found: i64 = -2;
    while found == -2 {
        var next: i64 = 0; var work: i64 = 0;
        found, next, work = source::find_units(hay[..], needle[..], from, source::scan_quantum());
        assert(work <= source::scan_quantum() && (found != -2 || next > from));
        from = next; quanta += 1;
    }
    assert(found == 200000 && quanta == 4);
    let missing: u8[] = [99];
    var p: i64 = 0; var next: i64 = 0; var work: i64 = 0;
    p, next, work = source::find_units(hay[..], missing[..], 199999, source::scan_quantum());
    assert(p == -1 && next == 200001);
}
// Mode 2's RegExps, made by one job, replaced with by later jobs that do
// not own them: the plain one replaces, the global one's lastIndex reset
// faults NativeBoundary before it writes.
thread_fn replace_image_rows(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var first = source::Job { heap: heap, writable_code: code };
    let two: f64 = 2;
    assert(source::start(first, source::closure(heap, 0, []), [source::number(two)]) && source::run(first, -1) == tiny::Outcome.Complete);
    let holder = first.result; assert(source::retire(first));
    let run = regexp_member(heap, holder, "run");
    let names: source::Name[2] = [source::Name { text: "plain" }, source::Name { text: "g" }];
    for name, i in names {
        let r = regexp_member(heap, holder, name.text);
        var job = source::Job { heap: heap, owned_nodes: heap.nodes.len, writable_code: code };
        assert(source::start(job, run, [r, source::text(heap, "xa")], holder));
        let outcome = source::run(job, -1);
        if i == 0 { assert(outcome == tiny::Outcome.Complete && source::key_is(heap, job.result, "x[a]")); }
        else {
            var detail: u16[>..] = []; for c in "write to an image row: lastIndex" { detail.push(c); }
            assert(outcome == tiny::Outcome.Failed && job.fault == source::Fault.NativeBoundary && job.detail[..] == detail[..]);
        }
        assert(source::retire(job));
        let last = regexp_member(heap, r, "lastIndex"); assert(last.is_number() && last.num() == 0);
    }
}
// Mode 3, its searches (about 8 million units of work) bounded by their
// allowance alone, as conformance.goose runs scripts: true.
thread_fn regexp_boundary_reserve(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    heap.limits.work = heap.work + (1 << 40);
    var job = source::Job { heap: heap, writable_code: code };
    let three: f64 = 3;
    assert(source::start(job, source::closure(heap, 0, []), [source::number(three)]) && source::run(job, -1) == tiny::Outcome.Complete);
    var output: u8[>..] = []; source::canonical(heap, job.result, output); assert(output[..] == "boolean:true");
    assert(source::retire(job));
}
// Map and Set (light-cljs-943): the constructors' Collection frames over a
// user iterator, getter entries, a subclass's `set`, a closing TypeError
// and the array fast path, and maps keyed by job objects and symbols, at
// every budget cut (and, in reclamation_cases, with a collection at every
// cut, after which every lookup still answers).
fn maps_and_sets() {
    check(embed_file("../corpus/serial/map-set-construction.gsp"), "boolean:true");
    heap_program::join(thread_spawn(collection_rehash, str(embed_file("../corpus/serial/map-set-construction.gsp"))));
    heap_program::join(thread_spawn(collection_image_rows, str(embed_file("../corpus/serial/map-set-image.gsp"))));
    print("serial source VM: Map and Set construction at every budget cut, their indexes rebuilt by collections that move their keys, and collections a later job does not own read but not written");
    weak_maps_and_sets();
}
// Date objects (light-cljs-940): setters, the constructor, Date.UTC, toJSON
// and @@toPrimitive whose conversions run above their Date frames, at every
// budget cut and with a collection at every cut (the frames hold the Date,
// its time value read first, converted fields and newTarget), with the
// tests' fixed clock and, in a thread program of its own, with none: then
// Date.now(), new Date() and Date() throw a catchable RangeError.
thread_fn date_clockless(bytes: u8[]) {
    defer { heap_program::finish(); }
    source::date_clock = clock_mode::None; check(bytes, "number:0.0");
}
// Dates as compile-time values (light-cljs-940): form equality, hash and
// compare by time value and the printer's `#inst`, as the V8 build's
// structuralEqualPair, hash, compareKeys and printHost.
// Whether MakeDate(MakeDay(y, m, d), 0) is exact and the day before the epoch.
fn exact_day(y: f64, m: f64, d: f64) -> bool { let f: f64[7] = [y, m, d, 0.0, 0.0, 0.0, 0.0]; let exact, t = source::fields_time(f); return exact && t == -86400000.0; }
fn date_form_values() {
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/date-setters.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap };
    let nan: f64 = 0.0 / 0.0;
    let a = source::new_date(job, 1506098258091.0, source::js_undefined()); let b = source::new_date(job, 1506098258091.0, source::js_undefined());
    let c = source::new_date(job, 0.0, source::js_undefined()); let n = source::new_date(job, nan, source::js_undefined()); let m = source::new_date(job, nan, source::js_undefined());
    let early = source::new_date(job, -62198755200000.0, source::js_undefined());
    assert(heap.fault == source::Fault.None);
    assert(source::form_equal(heap, a, b) && !source::form_equal(heap, a, c) && source::form_equal(heap, n, n) && !source::form_equal(heap, n, m));
    assert(!source::form_equal(heap, a, source::number(1506098258091.0)) && !source::form_equal(heap, source::number(1506098258091.0), a));
    // 1506098258091 | 0 is -1435262805.
    let h = source::hash_value(heap, a); let z = source::hash_value(heap, n);
    assert(heap.fault == source::Fault.None && h.num() == -1435262805.0 && z.num() == 0.0 && source::same_bits(h, source::hash_value(heap, b)));
    var r = source::Rejected {};
    let up, e1 = source::compare_values(heap, a, c, r); let down, e2 = source::compare_values(heap, c, a, r); let same, e3 = source::compare_values(heap, n, c, r);
    assert(up == 1 && down == -1 && same == 0 && e1 == source::CoreError.None && e2 == source::CoreError.None && e3 == source::CoreError.None);
    let x, e4 = source::compare_values(heap, a, source::number(1.0), r); let y, e5 = source::compare_values(heap, source::number(1.0), a, r);
    assert(e4 == source::CoreError.CompareValues && e5 == source::CoreError.CompareValues);
    var out: u8[>..] = [];
    source::canonical(heap, source::pr_str(job, source::Builtin.PrStr, [a, early]), out);
    assert(heap.fault == source::Fault.None);
    var expected: u8[>..] = []; source::canonical(heap, source::text(heap, "#inst \"2017-09-22T16:37:38.091-00:00\" #inst \"-000001-01-01T00:00:00.000-00:00\""), expected);
    assert(out[..] == expected[..]);
    // An invalid Date's toISOString throws, as in the V8 build.
    source::pr_str(job, source::Builtin.PrStr, [n]);
    assert(heap.fault == source::Fault.RangeError);
    heap.fault = source::Fault.None; job.detail.clear();
    // A Date with an own property could answer through its own valueOf or
    // toISOString in the V8 build: the form operations and the printer fail
    // by name instead of reading its slot.
    assert(source::install_field(heap, b, "valueOf", source::number(5.0)));
    assert(!source::form_equal(heap, a, b) && heap.fault == source::Fault.NativeBoundary); heap.fault = source::Fault.None;
    source::hash_value(heap, b); assert(heap.fault == source::Fault.NativeBoundary); heap.fault = source::Fault.None;
    let w, e6 = source::compare_values(heap, a, b, r); assert(e6 == source::CoreError.Boundary);
    source::pr_str(job, source::Builtin.PrStr, [b]); assert(heap.fault == source::Fault.UnsupportedOperand); heap.fault = source::Fault.None; job.detail.clear();
    assert(!source::form_equal(heap, a, source::object(source::date_prototype_row())) && heap.fault == source::Fault.None);
    // MakeDay's exact day count for years within ±2.5e16 (the Pants
    // engine's date_utc_huge_year_cancellation rows and a year of 1e16),
    // where a day the size of the year cancels back into range.
    assert(exact_day(35184372088833.0, 0.0, -12850828021936060.0) && exact_day(35184372088833.0, 2.0, -12850828021936120.0) && exact_day(-35184372088833.0, 0.0, 12850828023375116.0) && exact_day(-35184372088833.0, 2.0, 12850828023375056.0) && exact_day(10000000000000000.0, 0.0, -3652424999999280640.0));
    // Beyond ±2.5e16 the day is approximate: a sum far outside TimeClip's
    // range is NaN after TimeClip, one that could cancel is refused.
    let far:    f64[7] = [1e20, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]; let far_exact, far_t = source::fields_time(far); assert(far_exact && source::time_clip(far_t) != source::time_clip(far_t));
    let cancel: f64[7] = [1e20, 0.0, -36524250000000000000000.0, 0.0, 0.0, 0.0, 0.0]; let cancel_exact, cancel_t = source::fields_time(cancel); assert(!cancel_exact);
}
fn dates() {
    date_form_values();
    let image = embed_file("../corpus/serial/date-setters.gsp");
    check(image, "number:1.0");
    heap_program::join(thread_spawn(date_clockless, str(image)));
    for slice in [1, 5, 61] { heap_program::join(thread_spawn(reclaim_cuts, str(image), str("number:1.0"), slice, if slice == 1 { 211 } else { 1 })); }
    print("serial source VM: Date frames at every budget cut and collection, with a fixed clock and with none");
}
// WeakMap and WeakSet (light-cljs-945): the same Collection frames over a
// user iterator, a subclass's `set`, keys they cannot hold closing the
// iterator and leaving the fast path, keyed by job objects and symbols, at
// every budget cut (and, in reclamation_cases, with a collection at every
// cut), their indexes rebuilt by collections that move their keys; and
// weak collections a later job does not own, read but not written.
fn weak_maps_and_sets() {
    heap_program::join(thread_spawn(weak_waiting_values));
    let bytes = embed_file("../corpus/serial/weak-collections.gsp");
    check(bytes, "boolean:true");
    heap_program::join(thread_spawn(collection_rehash, str(bytes)));
    heap_program::join(thread_spawn(weak_image_rows, str(embed_file("../corpus/serial/weak-collections-image.gsp"))));
    print("serial source VM: WeakMap and WeakSet construction at every budget cut, their indexes rebuilt by collections that move their keys, and weak collections a later job does not own read but not written");
}
// Two WeakMaps wait for the same key. Resolving a mapped parameter
// exposes that key after ordinary tracing finishes. Its arguments object
// is itself a weak key in a dead cycle, so its cell must detach.
thread_fn weak_waiting_values() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/calls.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    // Reserve one writable run below the job's floor.
    let proto = source::object(source::weak_map_prototype_row());
    let fixed = source::new_collection(heap, collection::WeakMap, proto);
    assert(source::rebuild_run(heap, fixed.id()));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    let base = job.operands.len;
    let other = source::allocate(heap, source::Node { kind: node_kind::Object });
    let key = source::allocate(heap, source::Node { kind: node_kind::Object });
    var params: source::Value[1] = [key];
    let dead = source::new_mapped_arguments(heap, [key], source::js_undefined(), params[..]);
    assert(source::push_operand(job, params[0]));
    let next = source::new_symbol(heap, source::js_undefined(), false);
    let sibling = source::allocate(heap, source::Node { kind: node_kind::Object });
    assert(source::put(heap, sibling, source::text(heap, "tag"), source::number(17)));
    for i in 3 {
        let m = if i == 1 { fixed } else { source::new_collection(heap, collection::WeakMap, proto) };
        assert(source::push_operand(job, m));
        assert(source::put_entry(heap, m.id(), dead, other) && source::put_entry(heap, m.id(), other, dead));
        assert(source::put_entry(heap, m.id(), if i == 2 { next } else { key }, if i == 0 { next } else if i == 1 { sibling } else { source::number(42) }));
    }
    source::reclaim(job);
    let cell = source::node(heap, job.operands[base].id());
    let live = cell.value;
    assert(cell.kind == node_kind::Binding && live.is_object() && live.id() < key.id());
    var chained = source::js_undefined();
    for i in 3 {
        let m = job.operands[base + 1 + i];
        let n = source::node(heap, m.id());
        let k = if i == 2 { chained } else { live };
        assert(source::collection_size(n) == 1 && source::find_entry(heap, m.id(), k, source::entry_hash(heap, k)) == 0);
        let v = source::slot(heap, n.start + 1);
        if i == 0 { assert(v.is_symbol() && source::symbol_node(v) < source::symbol_node(next)); chained = v; }
        else if i == 1 { assert(v.is_object() && source::get(heap, v, source::text(heap, "tag")) == source::number(17)); }
        else { assert(v == source::number(42)); }
    }
    assert(image_valid(heap));
    job.operands[base] = source::js_undefined();
    source::reclaim(job);
    for i in 3 { assert(source::collection_size(source::node(heap, job.operands[base + 1 + i].id())) == 0); }
    assert(image_valid(heap)); source::retire(job);
}
// weak-collections-image.js (light-cljs-945): a job's WeakMap and WeakSet,
// refused by a publication and kept by a snapshot, read by later jobs that
// do not own them (a key they cannot hold still a TypeError for set and
// add), whose writes fault NativeBoundary, the collections unchanged.
thread_fn weak_image_rows(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let floor = heap.nodes.len;
    var first = source::Job { heap: heap };
    assert(source::start(first, source::closure(heap, 0, []), []) && source::run(first, -1) == tiny::Outcome.Complete);
    let holder = first.result; assert(source::retire(first));
    let m = regexp_member(heap, holder, "m"); let w = regexp_member(heap, holder, "w"); let k = regexp_member(heap, holder, "k"); let s = regexp_member(heap, holder, "s");
    assert(source::is_collection(heap, m, collection::WeakMap) && source::is_collection(heap, w, collection::WeakSet) && !source::is_collection(heap, m, collection::Map));
    // A publication of either fails by name (the holder's symbol would
    // fail first, as symbol-unshareable).
    for root in [m, w] {
        var thunks = false; var initial: source::Initial[>..] = [];
        let refused = source::publish_cells(heap, root, floor, thunks, initial);
        assert(refused[..] == "collection-unshareable a Map, Set, WeakMap or WeakSet made by a job (a mutable JavaScript object)");
    }
    assert(image_valid(heap));
    {
        var job = source::Job { heap: heap, owned_nodes: heap.nodes.len };
        assert(source::start(job, regexp_member(heap, holder, "read"), [m, w, k, s], holder) && source::run(job, -1) == tiny::Outcome.Complete);
        assert(source::key_is(heap, job.result, "abtruefalsetruetruefalsefalseundefinedTypeErrorTypeError"));
        assert(source::retire(job));
    }
    let writers: source::Name[4] = [source::Name { text: "setMap" }, source::Name { text: "deleteMap" }, source::Name { text: "addSet" }, source::Name { text: "deleteSet" }];
    for wr, i in writers {
        var job = source::Job { heap: heap, owned_nodes: heap.nodes.len };
        assert(source::start(job, regexp_member(heap, holder, wr.text), [m, w, k], holder));
        var detail: u16[>..] = []; for c in (if i < 2 { "write to an image row: a WeakMap entry" } else { "write to an image row: a WeakSet entry" }) { detail.push(c); }
        assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.NativeBoundary && job.detail[..] == detail[..]);
        assert(source::retire(job));
        assert(source::collection_size(source::node(heap, m.id())) == 2 && source::collection_size(source::node(heap, w.id())) == 2);
    }
    assert(image_valid(heap));
}
// Live Map and Set cursors and callbacks (light-cljs-944), at every cut,
// limit and forced collection; direct churn keeps a cursor alive while
// compacting the same small run 100,000 times.
fn collection_iteration_checks() {
    let bytes = embed_file("../corpus/serial/map-set-iteration.gsp");
    check(bytes, "boolean:true");
    limit_points(bytes);
    heap_program::join(thread_spawn(reclaim_cuts, str(bytes), "boolean:true", 1, 1));
    heap_program::join(thread_spawn(collection_churn, str(bytes)));
    print("serial Map and Set iteration: every budget cut, limits, forced collection and bounded churn with live cursors");
}
thread_fn collection_churn(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    for flavor in [collection::Map, collection::Set] {
        // Dead rows before the live objects make reclamation move them.
        source::allocate(heap, source::Node { kind: node_kind::Object });
        var m = source::new_collection(heap, flavor, source::object(if flavor == collection::Map { source::map_prototype_row() } else { source::set_prototype_row() }));
        for i in 4 { assert(source::put_entry(heap, m.id(), source::number(i), source::number(i * 10))); }
        let method = if flavor == collection::Map { source::Builtin.MapPrototypeKeys } else { source::Builtin.SetPrototypeValues };
        let next = if flavor == collection::Map { source::Builtin.MapIteratorPrototypeNext } else { source::Builtin.SetIteratorPrototypeNext };
        var cursor = source::collection_iterator(job, method, m);
        let first = source::collection_next(job, next, cursor);
        assert(source::get(heap, first, source::text(heap, "value")) == source::number(0));
        for i in 3 { source::remove_entry(heap, m.id(), i); }
        let held = heap.values.len;
        for i in 100000 {
            assert(source::put_entry(heap, m.id(), source::number(9), source::number(i)));
            let p = source::find_entry(heap, m.id(), source::number(9), source::entry_hash(heap, source::number(9))); assert(p >= 0);
            source::remove_entry(heap, m.id(), p);
        }
        assert(source::entry_capacity(source::node(heap, m.id())) == source::collection_minimum() && heap.values.len == held);
        assert(source::put_entry(heap, m.id(), source::number(9), source::number(90)));
        let base = job.operands.len; assert(source::push_operand(job, m) && source::push_operand(job, cursor));
        heap.reclaim = true; source::reclaim(job);
        m = job.operands[base]; cursor = job.operands[base + 1];
        assert(image_valid(heap));
        for expected in [3, 9] {
            let r = source::collection_next(job, next, cursor);
            assert(source::get(heap, r, source::text(heap, "value")) == source::number(expected));
        }
        let done = source::collection_next(job, next, cursor);
        assert(source::get(heap, done, source::text(heap, "done")) == source::boolean(true) && source::node(heap, cursor.id()).value.is_undefined());
        assert(image_valid(heap));
        job.operands.resize(base);
    }
    assert(heap.fault == source::Fault.None); assert(source::retire(job));
}
// map-set-image.js (light-cljs-943): a job's Map and Set, refused by a
// publication and kept by a snapshot, read by later jobs that do not own
// them, whose writes fault NativeBoundary, the collections unchanged.
thread_fn collection_image_rows(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let floor = heap.nodes.len;
    var first = source::Job { heap: heap };
    assert(source::start(first, source::closure(heap, 0, []), []) && source::run(first, -1) == tiny::Outcome.Complete);
    let holder = first.result; assert(source::retire(first));
    // A publication that reaches the job's collections fails by name
    // (cells.goose publish_cells), and the image with them, keyword-form
    // keys included, validates as a snapshot.
    var thunks = false; var initial: source::Initial[>..] = [];
    let refused = source::publish_cells(heap, holder, floor, thunks, initial);
    assert(refused[..] == "collection-unshareable a Map, Set, WeakMap or WeakSet made by a job (a mutable JavaScript object)");
    var sc = snapshot::Control {}; let image = snapshot::capture(heap, [], sc); assert(sc.error == snapshot::Error.None && image.nodes.len == heap.nodes.len);
    let m = regexp_member(heap, holder, "m"); let s = regexp_member(heap, holder, "s"); let k = regexp_member(heap, holder, "k");
    assert(source::is_collection(heap, m, collection::Map) && source::is_collection(heap, s, collection::Set));
    {
        var job = source::Job { heap: heap, owned_nodes: heap.nodes.len };
        assert(source::start(job, regexp_member(heap, holder, "read"), [m, s, k], holder) && source::run(job, -1) == tiny::Outcome.Complete);
        assert(source::key_is(heap, job.result, "ab4truetruetrue2undefinedfalsefalsecdfalse"));
        assert(source::retire(job));
    }
    // Iteration reads image collections, but advancing a cursor made by
    // the earlier job would write an image row (light-cljs-944).
    {
        var job = source::Job { heap: heap, owned_nodes: heap.nodes.len };
        assert(source::start(job, regexp_member(heap, holder, "iterate"), [m, s, k], holder) && source::run(job, -1) == tiny::Outcome.Complete);
        assert(job.result == source::boolean(true)); assert(source::retire(job));
    }
    for field in [source::Name { text: "it" }, source::Name { text: "si" }] {
        let cursor = regexp_member(heap, holder, field.text); let before = source::node(heap, cursor.id());
        var job = source::Job { heap: heap, owned_nodes: heap.nodes.len };
        assert(source::start(job, regexp_member(heap, holder, "advance"), [cursor], holder));
        assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.NativeBoundary);
        assert(source::node(heap, cursor.id()).value == before.value && source::node(heap, cursor.id()).namespace_value == before.namespace_value);
        assert(source::retire(job));
    }
    let writers: source::Name[6] = [source::Name { text: "setMap" }, source::Name { text: "deleteMap" }, source::Name { text: "clearMap" }, source::Name { text: "addSet" }, source::Name { text: "deleteSet" }, source::Name { text: "clearSet" }];
    for w, i in writers {
        let target = if i < 3 { m } else { s };
        var job = source::Job { heap: heap, owned_nodes: heap.nodes.len };
        assert(source::start(job, regexp_member(heap, holder, w.text), [target, k], holder));
        var detail: u16[>..] = []; for c in (if i < 3 { "write to an image row: a Map entry" } else { "write to an image row: a Set entry" }) { detail.push(c); }
        assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.NativeBoundary && job.detail[..] == detail[..]);
        assert(source::retire(job));
        assert(source::collection_size(source::node(heap, m.id())) == 4 && source::collection_size(source::node(heap, s.id())) == 2);
    }
}
fn primitive_methods() {
    let bytes = embed_file("../corpus/serial/primitive-methods.gsp");
    check(bytes, "number:400.0");
    heap_program::join(thread_spawn(primitive_rounds, str(bytes), 0)); let none = qget<Rounds>();
    heap_program::join(thread_spawn(primitive_rounds, str(bytes), 300)); let many = qget<Rounds>();
    assert(none.result == 0 && many.result == 600 && many.rows == none.rows);
    // A Symbol base reads and writes through %Symbol.prototype%
    // (light-cljs-885), and symbol rows, keys and the Symbol.for registry
    // survive every budget cut.
    check(embed_file("../corpus/serial/symbol-base-read.gsp"), "utf16:[120,83,121,109,98,111,108,40,120,41,117,110,100,101,102,105,110,101,100]");
    check(embed_file("../corpus/serial/symbol-base-write.gsp"), "number:1.0");
    check(embed_file("../corpus/serial/symbols.gsp"), "boolean:true");
    // RegExp objects (light-cljs-932): the RegExp, flags and toString
    // frames over getters and conversions, literals and run-time patterns
    // (job code rows) at every budget cut.
    check(embed_file("../corpus/serial/regexp-construction.gsp"), "boolean:true");
    // Compilation failures (light-cljs-932): a literal's SyntaxError when
    // evaluated, the step limit's RangeError and invalid flags, all
    // caught; then a live lookbehind literal's named fault, uncaught.
    check(embed_file("../corpus/serial/regexp-failures.gsp"), "Fault.UnsupportedOperand:RegExp:-lookbehind", source::Fault.UnsupportedOperand);
    // Matching (light-cljs-933): exec's and test's frames over conversions,
    // a user exec and an `exec` getter, lastIndex updates, named groups,
    // indices and Unicode mode, with many match results made and dropped,
    // at every budget cut. The search's step limit is a catchable
    // RangeError (in regexp-failures above); a case-insensitive instruction
    // that runs fails by name until Canonicalize (light-cljs-936).
    check(embed_file("../corpus/serial/regexp-exec.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/regexp-ignore-case.gsp"), "Fault.UnsupportedOperand:test:-case-insensitive-matching", source::Fault.UnsupportedOperand);
    // Replacement (light-cljs-934): a global @@replace whose replacer runs
    // for every match and whose empty matches advance lastIndex through a
    // user exec's valueOf, a generic receiver's lastIndex accessors and
    // result getters, `$<name>` through a groups getter, and replaceAll
    // over string patterns, at every budget cut.
    check(embed_file("../corpus/serial/regexp-replace.gsp"), "boolean:true");
    // match, matchAll, search and split (light-cljs-937): a global @@match
    // over a delegating exec whose empty matches convert lastIndex, a
    // generic receiver's @@search, a matchAll iteration and a split over
    // objects a species getter's constructor makes, whose exec, lastIndex
    // reads and limit run user code, and many matches, iterators and
    // pieces made and dropped, at every budget cut.
    check(embed_file("../corpus/serial/regexp-symbols.gsp"), "boolean:true");
    // and on a primitive regexp: the symbol method read from its prototype
    // through a getter, called with the primitive and the receiver
    // unconverted; the realm's method refusing it; a null one falling back.
    check(embed_file("../corpus/serial/regexp-symbols-primitive.gsp"), "boolean:true");
    // Shareable regex values (light-cljs-935): __rt.formRegex's RegExp
    // matching, replacing and branded as any, its lastIndex fixed at 0
    // (writes of 0 accepted, others and freezing a TypeError, nothing
    // added), RegExp(r) itself and new RegExp(r) a copy, and refused
    // patterns, at every budget cut.
    check(embed_file("../corpus/serial/regexp-form-values.gsp"), "boolean:true");
    // Base classes (light-cljs-886): class constructors with their eager
    // prototypes, methods, accessors, instance fields run by the
    // constructor's frame, static fields and blocks, and Reflect.construct
    // with a newTarget, at every budget cut.
    check(embed_file("../corpus/serial/classes.gsp"), "boolean:true");
    // Derived classes (light-cljs-887): super() with the derived `this`
    // cell (read early by an arrow, bound by another), default derived
    // constructors, Array and Error parents and a built-in's newTarget
    // getter, at every budget cut.
    check(embed_file("../corpus/serial/derived-classes.gsp"), "boolean:true");
    // Private class elements (light-cljs-889): fresh private names per
    // class evaluation, fields, methods, accessors and static elements, the
    // constructor-return trick on an array, a frozen object and a proxy,
    // and a brand check across classes, at every budget cut.
    check(embed_file("../corpus/serial/private-elements.gsp"), "boolean:true");
}
fn scripts() {
    check(embed_file("../corpus/serial/script-declarations.gsp"), "boolean:true");
    // Primitive receivers (light-cljs-833): realm-prototype accessors
    // installed for the script see the primitive itself, and a sloppy
    // script's functions box a primitive `this`.
    check(embed_file("../corpus/serial/primitive-receiver.gsp"), "boolean:true", source::Fault.None, 5);
    check(embed_file("../corpus/serial/sloppy-this.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/script-setter.gsp"), "boolean:true", source::Fault.None, 1);
    let function = embed_file("../corpus/serial/script-reserved-function.gsp");
    check(function, "number:1.0");
    check(function, "Fault.SyntaxError:cannot-declare-global-'reserved'", source::Fault.SyntaxError, 2);
    check(function, "number:1.0", source::Fault.None, 3);
    let lexical = embed_file("../corpus/serial/script-reserved-let.gsp");
    check(lexical, "number:2.0");
    for setup in [2, 3] { check(lexical, "Fault.SyntaxError:cannot-declare-global-lexical-'reserved'", source::Fault.SyntaxError, setup); }
    check(embed_file("../corpus/serial/script-reserved-var.gsp"), "boolean:true", source::Fault.None, 2);
    // Static throws name the binding by its source text, non-ASCII too; a
    // generator and an async function keep the script's bindings across a
    // yield and an await.
    check(embed_file("../corpus/serial/script-throw-messages.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/script-suspension.gsp"), "boolean:true");
    heap_program::join(thread_spawn(protected_declarations, str(embed_file("../corpus/serial/script-declarations.gsp"))));
    heap_program::join(thread_spawn(lexical_reset, str(embed_file("../corpus/serial/script-declarations.gsp"))));
    print("serial source VM: script declarations, global names, a global accessor and declaration checks passed");
}
// A compiler job's global object is protected (Job.protected_nodes): the
// script's first declaration instruction faults NativeBoundary and nothing
// is declared.
thread_fn protected_declarations(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; job.protected_nodes = heap.nodes.len;
    assert(source::start(job, source::closure(heap, 0, []), []));
    let properties = heap.properties.len; let nodes = heap.nodes.len;
    assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.NativeBoundary && job.steps == 1);
    assert(!source::own_entry(heap, heap.global, key(heap, "count")).found && job.lexicals.is_undefined());
    assert(heap.properties.len == properties && heap.nodes.len == nodes);
    assert(source::retire(job));
}
// The record is the job's: a reused job's reset drops it.
thread_fn lexical_reset(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    assert(source::run(job, -1) == tiny::Outcome.Complete && job.lexicals.is_object());
    assert(source::retire(job) && source::reset(job) && job.lexicals.is_undefined());
}
// The realm (light-cljs-788): its fixed rows and default prototypes, a
// built-in's and a runtime leaf's own `length` and `name` (configurable
// only), the well-known symbols as values, and a pending property that
// fails by name.
thread_fn realm_model(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    assert(heap.nodes.len == source::realm_nodes() && source::realm_valid(heap.nodes, heap.extras, heap.values, heap.accessors, heap.global, heap.call_method));
    // Symbol's pending names are its own, not its neighbour's (light-cljs-806).
    let object_fn = source::get(heap, source::object(source::global_row()), source::text(heap, "Object"));
    let symbol_fn = source::get(heap, source::object(source::global_row()), source::text(heap, "Symbol"));
    let descriptor = source::get(heap, object_fn, source::text(heap, "getOwnPropertyDescriptor"));
    assert(symbol_fn.id() == source::symbol_row() && descriptor.is_object() && source::node(heap, descriptor.id()).kind == node_kind::Builtin && heap.fault == source::Fault.None);
    assert(source::own_entry(heap, symbol_fn, key(heap, "for")).found && !source::own_entry(heap, descriptor, key(heap, "for")).found && !source::own_entry(heap, descriptor, key(heap, "prototype")).found);
    // Symbol.keyFor is a built-in since light-cljs-885.
    let key_for = source::get(heap, symbol_fn, source::text(heap, "keyFor")); assert(heap.fault == source::Fault.None && key_for.is_object() && source::builtin_of(heap, key_for.id()) == source::Builtin.SymbolKeyFor);
    let a = source::allocate(heap, source::Node { kind: node_kind::Array }); let o = source::allocate(heap, source::Node { kind: node_kind::Object });
    assert(source::prototype(heap, a.id()) == source::object(source::array_prototype_row()) && source::prototype(heap, o.id()) == source::object(source::object_prototype_row()));
    assert(source::prototype(heap, source::object_prototype_row()).is_null() && source::prototype(heap, heap.call_method.id()) == source::object(source::function_prototype_row()));
    let rt = source::boot_runtime(heap);
    let core = source::get(heap, rt, source::text(heap, "core")); let inc = source::get(heap, core, source::text(heap, "inc"));
    for f in [inc, heap.call_method] {
        let name = source::own_entry(heap, f, key(heap, "name")); let length = source::own_entry(heap, f, key(heap, "length"));
        assert(name.found && length.found && name.attrs == source::attr_configurable() && length.attrs == source::attr_configurable() && length.value.num() == 1);
    }
    assert(source::key_is(heap, source::get(heap, inc, source::text(heap, "name")), "inc") && source::key_is(heap, source::get(heap, heap.call_method, source::text(heap, "name")), "call"));
    let symbol = source::get(heap, heap.global, source::text(heap, "Symbol"));
    let iterator = source::get(heap, symbol, source::text(heap, "iterator"));
    assert(heap.fault == source::Fault.None && iterator.is_symbol() && source::valid(heap, iterator) && source::equal(heap, iterator, source::symbol_value(0)));
    var text: u8[>..] = []; source::canonical(heap, iterator, text); assert(text[..] == "symbol");
    // A pending name (`filter` was one until light-cljs-908).
    source::get(heap, a, source::text(heap, "toLocaleString")); assert(heap.fault == source::Fault.UnsupportedOperand);
    heap.fault = source::Fault.None; assert(source::key_is(heap, heap.pending, "toLocaleString")); heap.pending = source::js_undefined();
    assert(source::has_property(heap, a, key(heap, "toLocaleString")) && source::has_property(heap, a, key(heap, "filter")) && !source::has_property(heap, o, key(heap, "filter")));
    // map and forEach are real built-ins (light-cljs-789), with length 1.
    let map = source::get(heap, a, source::text(heap, "map")); let for_each = source::get(heap, a, source::text(heap, "forEach"));
    assert(heap.fault == source::Fault.None && source::builtin_of(heap, map.id()) == source::Builtin.ArrayPrototypeMap && source::builtin_of(heap, for_each.id()) == source::Builtin.ArrayPrototypeForEach);
    assert(source::key_is(heap, source::get(heap, for_each, source::text(heap, "name")), "forEach") && source::get(heap, map, source::text(heap, "length")).num() == 1);
    // The primitive wrappers (light-cljs-832): the prototypes are wrapper
    // objects of +0, "" and false inheriting Object.prototype, each its
    // constructor's `prototype`.
    for name, t in ["Number", "String", "Boolean"] {
        let p = source::object(source::wrapper_prototype_row(t)); let c = source::get(heap, heap.global, source::text(heap, name));
        assert(source::node(heap, p.id()).kind == node_kind::Wrapper && source::wrapper_type(source::node(heap, p.id()).value) == t && source::prototype(heap, p.id()) == source::object(source::object_prototype_row()));
        assert(c.id() == source::wrapper_constructor_row(t) && source::get(heap, c, source::text(heap, "prototype")) == p && source::get(heap, p, source::text(heap, "constructor")) == c);
    }
    // A String object's `length` and indices are exotic own properties: read
    // from its string, listed first, refused to writes, definitions that
    // change them and deletes; its other keys are ordinary.
    let s = source::allocate(heap, source::Node { kind: node_kind::Wrapper, value: source::text(heap, "ab") }.with_parent(source::object_link(source::wrapper_prototype_row(1))));
    let length = source::own_entry(heap, s, key(heap, "length")); let second = source::own_entry(heap, s, key(heap, "1"));
    assert(length.found && length.attrs == 0 && length.value.num() == 2 && second.found && second.attrs == source::attr_enumerable() && source::key_is(heap, second.value, "b"));
    assert(!source::own_entry(heap, s, key(heap, "2")).found && source::has_property(heap, s, key(heap, "0")) && heap.fault == source::Fault.None);
    let setter, accepted = source::write(heap, s, source::text(heap, "0"), source::number(1)); assert(!accepted && setter.is_undefined() && heap.fault == source::Fault.None);
    assert(!source::delete_property(heap, s, key(heap, "length")) && !source::delete_property(heap, s, key(heap, "1")) && heap.fault == source::Fault.None);
    assert(!source::define_property(heap, s, key(heap, "0"), source::text(heap, "z"), source::attr_enumerable()) && source::define_property(heap, s, key(heap, "0"), source::text(heap, "a"), source::attr_enumerable()));
    assert(source::put(heap, s, source::text(heap, "x"), source::number(3)) && source::put(heap, s, source::text(heap, "7"), source::number(4)));
    var keys: source::Value[>..] = []; assert(source::own_keys(heap, s, keys) && keys.len == 5);
    for name, i in ["0", "1", "7", "length", "x"] { assert(source::key_is(heap, keys[i], name)); }
    assert(source::delete_property(heap, s, key(heap, "7")) && !source::own_entry(heap, s, key(heap, "7")).found && heap.fault == source::Fault.None);
    print("serial source VM: realm rows, prototypes, built-in and runtime leaf metadata, well-known symbols, pending names and primitive wrappers passed");
}
// The ToObject opcode (176, a `with` statement's object; light-cljs-832),
// in a synthetic function `x => ToObject(x)` (no compiled source reaches it
// without `with`'s other opcodes): a string becomes a new String object
// inheriting String.prototype, a number and a boolean their wrappers, an
// object stays itself, and null is a TypeError (catchable: fault_type).
thread_fn to_object_opcode(which: i64) {
    defer { heap_program::finish(); }
    var synthetic = source::Code {};
    synthetic.functions.push(source::Function { start: 0, count: 3, constants: 0, children: 0, params: 1, locals: 1, captures: 0, strict: true });
    var ops: source::Op[>..] = [];
    for op, i in [opcode::GetLocal, opcode::ToObject, opcode::Return] { ops.push(source::Op { code: op as u8, arg: 0, offset: [0, 3, 4][i] as u32, start: 0, end: 0, depth: [0, 1, 1][i] as i32 }); }
    source::install_ops(synthetic, ops); synthetic.valid = true;
    var code = source::Code {}; let f = source::append_code(code, synthetic);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let input = match which { 0 => source::text(heap, "ab"), 1 => source::number(5), 2 => source::object(source::global_row()), _ => source::js_null() };
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, f, []), [input]));
    let outcome = source::run(job, -1);
    if which == 3 {
        let message = "cannot convert to object";
        assert(outcome == tiny::Outcome.Failed && job.fault == source::Fault.TypeError && job.detail.len == message.len);
        for c, i in message { assert(job.detail[i] == c); }
        return;
    }
    assert(outcome == tiny::Outcome.Complete && job.result.is_object());
    let n = source::node(heap, job.result.id());
    if which == 2 { assert(job.result == input); return; }
    assert(n.kind == node_kind::Wrapper && source::same_value(heap, n.value, input) && source::prototype(heap, job.result.id()) == source::object(source::wrapper_prototype_row(source::wrapper_type(input))));
    if which == 0 { assert(source::own_entry(heap, job.result, key(heap, "length")).value.num() == 2); }
}
// IsCell and IsObject (174 and 175; light-cljs-855), in synthetic functions
// `x => IsCell(x)` and `x => IsObject(x)` (compiled code reaches a binding
// cell environment only through a sloppy direct eval): a binding cell is a
// cell and no JavaScript object; an ordinary object, an array, a function
// and a wrapper are objects and no cells; primitives are neither.
thread_fn environment_opcodes(cell: bool, which: i64) {
    defer { heap_program::finish(); }
    var synthetic = source::Code {};
    synthetic.functions.push(source::Function { start: 0, count: 3, constants: 0, children: 0, params: 1, locals: 1, captures: 0, strict: true });
    let test = if cell { opcode::IsCell } else { opcode::IsObject };
    var ops: source::Op[>..] = [];
    for op, i in [opcode::GetLocal, test, opcode::Return] { ops.push(source::Op { code: op as u8, arg: 0, offset: [0, 3, 4][i] as u32, start: 0, end: 0, depth: [0, 1, 1][i] as i32 }); }
    source::install_ops(synthetic, ops); synthetic.valid = true;
    var code = source::Code {}; let f = source::append_code(code, synthetic);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let input: source::Value = match which {
        0 => source::allocate(heap, source::Node { kind: node_kind::Binding }), 1 => source::object(source::global_row()), 2 => source::object(source::array_prototype_row()),
        3 => source::object(source::function_prototype_row()), 4 => source::object(source::wrapper_prototype_row(1)), 5 => source::text(heap, "ab"), 6 => source::number(5),
        7 => source::js_null(), _ => source::symbol_value(well_known::Unscopables),
    };
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, f, []), [input]));
    assert(source::run(job, -1) == tiny::Outcome.Complete);
    let expected = if cell { which == 0 } else { which >= 1 && which <= 4 };
    assert(job.result == source::boolean(expected));
}
thread_fn property_model() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/calls.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    // Objects built with the same keys in the same order share their shapes;
    // another order makes other shapes. Keys are interned: a new string of
    // the same text names the same key.
    let p = source::allocate(heap, source::Node { kind: node_kind::Object }); let q = source::allocate(heap, source::Node { kind: node_kind::Object }); let r = source::allocate(heap, source::Node { kind: node_kind::Object });
    assert(source::put(heap, p, source::text(heap, "x"), source::number(1)) && source::put(heap, p, source::text(heap, "y"), source::number(2)));
    let shapes = heap.shapes.len;
    assert(source::put(heap, q, source::text(heap, "x"), source::number(3)) && source::put(heap, q, source::text(heap, "y"), source::number(4)) && heap.shapes.len == shapes);
    assert(source::put(heap, r, source::text(heap, "y"), source::number(5)) && source::put(heap, r, source::text(heap, "x"), source::number(6)) && heap.shapes.len == shapes + 2);
    assert(source::node(heap, p.id()).shape_id() == source::node(heap, q.id()).shape_id() && source::node(heap, p.id()).shape_id() != source::node(heap, r.id()).shape_id());
    let fresh = source::text(heap, "x"); assert(source::intern(heap, fresh) == key(heap, "x") && fresh != key(heap, "x"));
    assert(source::get(heap, q, source::text(heap, "y")).num() == 4 && source::get(heap, r, source::text(heap, "y")).num() == 5);
    // Attributes: a non-writable, non-configurable property refuses
    // assignment (a TypeError for put, as in strict code; no fault from
    // write, which sloppy code ignores), a changed value or attribute and
    // delete, and accepts a definition that changes nothing.
    let o = source::allocate(heap, source::Node { kind: node_kind::Object }); let x = key(heap, "x");
    assert(source::define_own(heap, o.id(), x, source::number(1), source::attr_enumerable()));
    assert(!source::put(heap, o, source::text(heap, "x"), source::number(2)) && heap.fault == source::Fault.TypeError); heap.fault = source::Fault.None;
    let setter, accepted = source::write(heap, o, source::text(heap, "x"), source::number(2)); assert(!accepted && setter.is_undefined() && heap.fault == source::Fault.None);
    assert(source::define_own(heap, o.id(), x, source::number(1), source::attr_enumerable()) && !source::node(heap, o.id()).initialized());
    assert(!source::define_own(heap, o.id(), x, source::number(2), source::attr_enumerable()) && !source::define_own(heap, o.id(), x, source::number(1), source::attrs_data()));
    assert(!source::delete_property(heap, o, x) && heap.fault == source::Fault.None && source::get(heap, o, x).num() == 1);
    // Changing a configurable property's attributes moves the object to
    // dictionary mode, keeping values and order.
    let y = key(heap, "y"); assert(source::define_own(heap, o.id(), y, source::number(7), source::attrs_data()));
    assert(source::define_own(heap, o.id(), y, source::number(8), source::attr_writable() | source::attr_configurable()) && source::node(heap, o.id()).initialized() && source::node(heap, o.id()).shape_id() == 0);
    assert(source::get(heap, o, x).num() == 1 && source::get(heap, o, y).num() == 8 && source::dict_at(heap, o.id(), 1).attrs == 5);
    // Accessors, own and inherited: lookup returns the getter and assign the
    // setter, for the dispatch loop to run with the original receiver; a
    // getter-only property refuses assignment; a Goose get of an accessor
    // fails UnsupportedOperand (no frame can run there).
    let getter = source::closure(heap, 0, []); let setter_fn = source::closure(heap, 0, []);
    let base = source::allocate(heap, source::Node { kind: node_kind::Object }); let a = key(heap, "a"); let g = key(heap, "g");
    assert(source::define_own(heap, base.id(), a, getter, source::attrs_accessor(), 1) && source::define_own(heap, base.id(), a, setter_fn, source::attrs_accessor(), 2));
    assert(source::define_own(heap, base.id(), g, getter, source::attrs_accessor(), 1) && heap.accessors.len == 23); // after the realm's pending pair, its caller/arguments pair (light-cljs-853), its __proto__ pair (light-cljs-883), Symbol.prototype's description pair (light-cljs-885), RegExp's eleven getter pairs (light-cljs-932), Map's and Set's size and @@species getter pairs (light-cljs-943) and Array's @@species getter pair (light-cljs-908)
    let child = source::allocate(heap, source::Node { kind: node_kind::Object }); assert(source::set_prototype(heap, child.id(), base));
    for target in [base, child] {
        let v, found = source::lookup(heap, target, a); assert(v.is_undefined() && found == getter);
        let f, ok = source::assign(heap, target, a, source::number(1)); assert(ok && f == setter_fn);
        let none, refused = source::assign(heap, target, g, source::number(1)); assert(!refused && none.is_undefined() && heap.fault == source::Fault.None);
    }
    source::get(heap, child, a); assert(heap.fault == source::Fault.UnsupportedOperand); heap.fault = source::Fault.None;
    assert(!source::node(heap, child.id()).initialized() && source::node(heap, child.id()).key_count() == 0);
    // Deletion moves a shaped object to dictionary mode; later records move
    // down and new ones append, in creation order.
    let d = source::allocate(heap, source::Node { kind: node_kind::Object });
    for ch in "abc" { assert(source::put(heap, d, source::text(heap, [ch]), source::number(1))); }
    assert(source::delete_property(heap, d, key(heap, "b")) && source::node(heap, d.id()).initialized() && source::node(heap, d.id()).key_count() == 2);
    assert(source::delete_property(heap, d, key(heap, "missing")) && source::put(heap, d, source::text(heap, "e"), source::number(2)));
    var order: source::Value[>..] = []; assert(source::own_keys(heap, d, order) && order.len == 3 && source::key_is(heap, order[0], "a") && source::key_is(heap, order[1], "c") && source::key_is(heap, order[2], "e"));
    // Own-key order: array indices ascending, then strings in creation
    // order, then symbols in creation order.
    let mixed = source::allocate(heap, source::Node { kind: node_kind::Object }); let iterator: source::Value = source::symbol_value(0);
    for name in [source::text(heap, "b"), source::text(heap, "10"), source::text(heap, "a")] { assert(source::put(heap, mixed, name, source::number(1))); }
    assert(source::define_own(heap, mixed.id(), iterator, source::number(1), source::attrs_data()) && source::define_own(heap, mixed.id(), source::symbol_value(2), source::number(2), source::attrs_data()));
    for name in [source::text(heap, "2"), source::text(heap, "4294967295"), source::text(heap, "c"), source::text(heap, "01")] { assert(source::put(heap, mixed, name, source::number(1))); }
    var all: source::Value[>..] = []; assert(source::own_keys(heap, mixed, all) && all.len == 9);
    let expected = ["2", "10", "b", "a", "4294967295", "c", "01"];
    for name, i in expected { assert(source::key_is(heap, all[i], name)); }
    assert(source::symbol_index(all[7]) == 0 && source::symbol_index(all[8]) == 2);
    // Symbol keys through the public entry points: get, put, has, delete and
    // an inherited read.
    let heir = source::allocate(heap, source::Node { kind: node_kind::Object }); assert(source::set_prototype(heap, heir.id(), mixed));
    assert(source::get(heap, mixed, iterator).num() == 1 && source::put(heap, mixed, iterator, source::number(5)) && source::get(heap, heir, iterator).num() == 5);
    assert(source::has_property(heap, heir, iterator) && source::put(heap, heir, iterator, source::number(6)) && source::get(heap, mixed, iterator).num() == 5);
    assert(source::delete_property(heap, heir, iterator) && source::get(heap, heir, iterator).num() == 5 && heap.fault == source::Fault.None);
    // A non-configurable accessor accepts its own getter again and refuses
    // another function or attributes.
    let fixed = source::allocate(heap, source::Node { kind: node_kind::Object }); let pairs = heap.accessors.len;
    assert(source::define_own(heap, fixed.id(), g, getter, source::attr_enumerable(), 1) && heap.accessors.len == pairs + 1);
    assert(source::define_own(heap, fixed.id(), g, getter, source::attr_enumerable(), 1) && heap.accessors.len == pairs + 1);
    assert(!source::define_own(heap, fixed.id(), g, setter_fn, source::attr_enumerable(), 1) && !source::define_own(heap, fixed.id(), g, getter, source::attrs_accessor(), 1));
    assert(!source::define_own(heap, fixed.id(), g, setter_fn, source::attr_enumerable(), 2) && heap.fault == source::Fault.None);
    // A three-object chain: reads find each level's property and the nearest
    // shadowing one; a cycle is refused.
    let c1 = source::allocate(heap, source::Node { kind: node_kind::Object }); let c2 = source::allocate(heap, source::Node { kind: node_kind::Object }); let c3 = source::allocate(heap, source::Node { kind: node_kind::Object });
    assert(source::set_prototype(heap, c2.id(), c1) && source::set_prototype(heap, c3.id(), c2));
    assert(source::put(heap, c1, source::text(heap, "deep"), source::number(1)) && source::put(heap, c1, source::text(heap, "s"), source::number(1)) && source::put(heap, c2, source::text(heap, "s"), source::number(2)));
    assert(source::get(heap, c3, source::text(heap, "deep")).num() == 1 && source::get(heap, c3, source::text(heap, "s")).num() == 2 && source::has_property(heap, c3, key(heap, "deep")));
    assert(source::get(heap, c3, source::text(heap, "nothing")).is_undefined() && heap.fault == source::Fault.None);
    assert(!source::set_prototype(heap, c1.id(), c3) && source::node(heap, c1.id()).implicit_parent());
    // The chain ends at the realm's Object.prototype (light-cljs-788): its
    // built-in toString is found, and a name it defines but this VM does not
    // implement (a pending property) fails by name; under a null prototype
    // both are simply absent.
    let found = source::get(heap, c3, source::text(heap, "toString")); assert(heap.fault == source::Fault.None && found.is_object() && source::node(heap, found.id()).kind == node_kind::Builtin);
    // (Object.prototype has no pending name since light-cljs-884: an array
    // reads Array.prototype's pending `toLocaleString`; `at` was that
    // name until light-cljs-908.)
    let listing = source::allocate(heap, source::Node { kind: node_kind::Array });
    source::get(heap, listing, source::text(heap, "toLocaleString")); assert(heap.fault == source::Fault.UnsupportedOperand); heap.fault = source::Fault.None;
    assert(source::set_prototype(heap, c1.id(), source::nil()) && source::get(heap, c3, source::text(heap, "toString")).is_undefined() && source::get(heap, c3, source::text(heap, "toLocaleString")).is_undefined() && heap.fault == source::Fault.None);
    // Past shape_limit() keys an object turns to dictionary mode.
    let big = source::allocate(heap, source::Node { kind: node_kind::Object });
    for i in source::shape_limit() + 1 { assert(source::put(heap, big, source::text(heap, str("k", i)), source::number(i))); }
    assert(source::node(heap, big.id()).initialized() && source::get(heap, big, source::text(heap, "k3")).num() == 3 && source::get(heap, big, source::text(heap, "k64")).num() == 64);
}
// Named properties of arrays and functions (light-cljs-805): arrays' names
// through sparse, length-cut and dictionary arrays, closures' properties and
// an ordinary function's lazy `prototype`, a function's `name`
// (light-cljs-806), ToPrimitive through getters, and the gaps that still
// fail by name (an array method, a generator's `prototype`),
// every budget cut matching the uncut run; then the Goose functions.
fn named_properties() {
    check(embed_file("../corpus/serial/array-names.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/function-names.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/getter-value-of.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/function-name.gsp"), "utf16:[102]");
    check(embed_file("../corpus/serial/function-keys.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/unsupported-array-method.gsp"), "", source::Fault.UnsupportedOperand);
    // A generator function's `prototype` (light-cljs-790; an explicit gap before).
    check(embed_file("../corpus/serial/unsupported-generator-prototype.gsp"), "boolean:true");
    heap_program::join(thread_spawn(named_model));
    print("serial source VM: arrays' and functions' named properties, lazy prototypes and ToPrimitive getters passed");
}
thread_fn named_model() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/function-names.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    // A dense array keeps names in a shape beside its run; listing gives
    // indices, `length`, then names. A sparse write moves it to dictionary
    // mode with its names after its index records, and a shorter length
    // keeps them.
    let a = source::allocate(heap, source::Node { kind: node_kind::Array });
    assert(source::put(heap, a, source::text(heap, "0"), source::number(0)) && source::put(heap, a, source::text(heap, "tag"), source::number(1)) && source::put(heap, a, source::text(heap, "more"), source::number(2)));
    let n = source::node(heap, a.id()); assert(!n.initialized() && n.key_count() == 2 && n.shape_id() != 0 && n.length == 1);
    var keys: source::Value[>..] = []; assert(source::own_keys(heap, a, keys) && keys.len == 4);
    for name, i in ["0", "length", "tag", "more"] { assert(source::key_is(heap, keys[i], name)); }
    assert(source::put(heap, a, source::text(heap, "9000"), source::number(9)));
    let d = source::node(heap, a.id()); assert(d.initialized() && d.shape_id() == 0 && d.key_count() == 4 && d.count == 0 && source::get(heap, a, source::text(heap, "more")).num() == 2);
    assert(source::put(heap, a, source::text(heap, "length"), source::number(1)) && source::node(heap, a.id()).key_count() == 3 && source::get(heap, a, source::text(heap, "tag")).num() == 1);
    assert(source::get(heap, a, source::text(heap, "9000")).is_undefined() && source::delete_property(heap, a, key(heap, "tag")) && source::node(heap, a.id()).key_count() == 2);
    // A delete of a dense array's name moves its elements to records too.
    let b = source::allocate(heap, source::Node { kind: node_kind::Array });
    assert(source::put(heap, b, source::text(heap, "0"), source::number(5)) && source::put(heap, b, source::text(heap, "x"), source::number(6)) && source::put(heap, b, source::text(heap, "y"), source::number(7)));
    assert(source::delete_property(heap, b, key(heap, "x")) && source::node(heap, b.id()).initialized() && source::get(heap, b, source::text(heap, "0")).num() == 5 && source::get(heap, b, source::text(heap, "y")).num() == 7);
    // The pending %Array.prototype%: its pending names fail by name, other
    // names are absent; its @@iterator is `values` (light-cljs-844) and its
    // @@unscopables the realm's null-prototype object (light-cljs-855).
    source::get(heap, b, source::text(heap, "toLocaleString")); assert(heap.fault == source::Fault.UnsupportedOperand); heap.fault = source::Fault.None;
    let unscopables = source::get(heap, b, source::symbol_value(well_known::Unscopables));
    assert(heap.fault == source::Fault.None && unscopables == source::object(source::array_unscopables_row()) && source::prototype(heap, unscopables.id()).is_null());
    assert(source::get(heap, unscopables, source::text(heap, "flatMap")) == source::boolean(true) && source::get(heap, unscopables, source::text(heap, "push")).is_undefined());
    let u = source::own_entry(heap, source::object(source::array_prototype_row()), source::symbol_value(well_known::Unscopables));
    assert(u.found && u.attrs == source::attr_configurable());
    // Its names are JavaScript's to change: the realm stays valid after a
    // delete and an addition (snapshot validation).
    assert(source::delete_property(heap, unscopables, key(heap, "values")) && source::put(heap, unscopables, source::text(heap, "extra"), source::number(1)) && heap.fault == source::Fault.None);
    assert(source::realm_valid(heap.nodes, heap.extras, heap.values, heap.accessors, heap.global, heap.call_method));
    assert(source::get(heap, b, source::symbol_value(well_known::Iterator)) == source::get(heap, b, source::text(heap, "values")) && heap.fault == source::Fault.None);
    assert(source::get(heap, b, source::text(heap, "other")).is_undefined() && heap.fault == source::Fault.None);
    // A closure (light-cljs-806): `length` and `name` come from its code row
    // and are configurable only; while lazy, reads, `in` and key listing
    // answer them and an ordinary function's `prototype` without making
    // them, and a Goose caller's change fails by name. Once made, they come
    // first in creation order and `prototype` is non-configurable. An arrow
    // (constructor kind 0) has no `prototype`.
    var ordinary: i64 = -1; var arrow: i64 = -1;
    for f, i in heap.code.functions { if f.captures == 0 && f.kind == constructor::Ordinary && ordinary < 0 && i > 0 { ordinary = i; } if f.captures == 0 && f.kind == constructor::None && arrow < 0 && i > 0 { arrow = i; } }
    assert(ordinary > 0 && arrow > 0);
    let f = source::closure(heap, ordinary, []); let g = source::closure(heap, arrow, []);
    assert(source::lazy_prototype(heap, f.id()) && !source::lazy_prototype(heap, g.id()) && source::lazy_function(heap, g.id()));
    let fname = source::get(heap, f, source::text(heap, "name"));
    assert(fname.is_string() && source::str_len(heap, fname) == heap.code.functions[ordinary].name_len && source::get(heap, g, source::text(heap, "length")).num() == heap.code.functions[arrow].length && heap.fault == source::Fault.None);
    assert(source::own_entry(heap, f, key(heap, "length")).attrs == source::attr_configurable() && source::own_entry(heap, f, key(heap, "name")).attrs == source::attr_configurable() && source::has_property(heap, g, key(heap, "name")));
    var lazy: source::Value[>..] = []; assert(source::own_keys(heap, f, lazy) && lazy.len == 3);
    for name, i in ["length", "name", "prototype"] { assert(source::key_is(heap, lazy[i], name)); }
    // `in` and delete answer a lazy prototype without making it (the Pants
    // engine's function::probe).
    assert(source::has_property(heap, f, key(heap, "prototype")) && !source::delete_property(heap, f, key(heap, "prototype")) && source::lazy_prototype(heap, f.id()) && heap.fault == source::Fault.None);
    source::get(heap, f, source::text(heap, "prototype")); assert(heap.fault == source::Fault.UnsupportedOperand); heap.fault = source::Fault.None;
    assert(!source::put(heap, f, source::text(heap, "x"), source::number(1)) && heap.fault == source::Fault.UnsupportedOperand); heap.fault = source::Fault.None;
    assert(!source::delete_property(heap, g, key(heap, "name")) && heap.fault == source::Fault.UnsupportedOperand); heap.fault = source::Fault.None;
    assert(source::lazy_function(heap, f.id()) && source::lazy_function(heap, g.id()));
    assert(source::materialize_function(heap, f.id()) && !source::lazy_prototype(heap, f.id()) && source::same_text(heap, source::get(heap, f, source::text(heap, "name")), fname));
    let p = source::get(heap, f, source::text(heap, "prototype"));
    assert(p.is_object() && source::get(heap, p, source::text(heap, "constructor")) == f && source::own_entry(heap, f, key(heap, "prototype")).attrs == source::attr_writable() && source::own_entry(heap, f, key(heap, "length")).attrs == source::attr_configurable());
    assert(source::put(heap, f, source::text(heap, "x"), source::number(1)) && source::get(heap, f, source::text(heap, "x")).num() == 1 && !source::delete_property(heap, f, key(heap, "prototype")));
    var made: source::Value[>..] = []; assert(source::own_keys(heap, f, made) && made.len == 4);
    for name, i in ["length", "name", "prototype", "x"] { assert(source::key_is(heap, made[i], name)); }
    assert(source::delete_property(heap, f, key(heap, "x")) && source::node(heap, f.id()).initialized() && source::get(heap, f, source::text(heap, "x")).is_undefined() && source::get(heap, f, source::text(heap, "prototype")) == p);
    // Without `name` and `length` a closure is not lazy again: `name` is
    // Function.prototype's, the empty string.
    assert(source::delete_property(heap, f, key(heap, "name")) && source::delete_property(heap, f, key(heap, "length")) && !source::lazy_function(heap, f.id()) && !source::own_entry(heap, f, key(heap, "name")).found && source::get(heap, f, source::text(heap, "name")).is_string() && source::str_len(heap, source::get(heap, f, source::text(heap, "name"))) == 0);
    assert(source::get(heap, g, source::text(heap, "prototype")).is_undefined() && source::materialize_function(heap, g.id()) && source::put(heap, g, source::text(heap, "y"), source::number(2)) && source::get(heap, g, source::text(heap, "call")) == heap.call_method);
    var arrow_keys: source::Value[>..] = []; assert(source::own_keys(heap, g, arrow_keys) && arrow_keys.len == 3);
    for name, i in ["length", "name", "y"] { assert(source::key_is(heap, arrow_keys[i], name)); }
    // Inherited: Function.prototype.toString (light-cljs-853) and
    // Object.prototype.propertyIsEnumerable (light-cljs-884).
    let to_text = source::get(heap, g, source::text(heap, "toString")); assert(heap.fault == source::Fault.None && to_text.is_object() && source::builtin_of(heap, to_text.id()) == source::Builtin.FunctionPrototypeToString);
    let enumerable = source::get(heap, g, source::text(heap, "propertyIsEnumerable")); assert(heap.fault == source::Fault.None && enumerable.is_object() && source::builtin_of(heap, enumerable.id()) == source::Builtin.ObjectPrototypePropertyIsEnumerable);
    // Snapshots validate arrays' and closures' shapes and records.
    var c = snapshot::Control {};
    let saved = snapshot::capture(heap, [snapshot::Binding { id: 0, generation: 1, value: f }, snapshot::Binding { id: 1, generation: 1, value: g }, snapshot::Binding { id: 2, generation: 1, value: a }, snapshot::Binding { id: 3, generation: 1, value: b }], c);
    assert(c.error == snapshot::Error.None && snapshot::validate(saved, c) && c.error == snapshot::Error.None);
}
// Key enumeration (light-cljs-804): for-in over a three-object chain with
// shadowing and deletion during the loop, object rest and spread (a getter
// run from a CopyData native frame, an exception through it), and ordinary
// objects' index keys, every budget cut matching the uncut run; then the
// element runs and key lists' Goose functions.
fn key_enumeration() {
    check(embed_file("../corpus/serial/for-in.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/object-rest.gsp"), "boolean:true");
    check(embed_file("../corpus/serial/index-keys.gsp"), "boolean:true");
    // The new instructions run in place or push a native frame: each limit,
    // met uncut or one instruction a slice, stops at the same point.
    limit_points(embed_file("../corpus/serial/object-rest.gsp"));
    heap_program::join(thread_spawn(element_runs));
    heap_program::join(thread_spawn(for_in_rechecks));
    print("serial source VM: for-in, object rest/spread, ordinary objects' element runs and key lists passed");
}
thread_fn element_runs() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/calls.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    // Index-keyed data properties go to the element run, names to the shape:
    // the shape holds only the name, and objects with the same names but
    // other indices share it.
    let o = source::allocate(heap, source::Node { kind: node_kind::Object }); let p = source::allocate(heap, source::Node { kind: node_kind::Object });
    assert(source::put(heap, o, source::text(heap, "3"), source::number(3)) && source::put(heap, o, source::text(heap, "name"), source::number(1)) && source::put(heap, o, source::text(heap, "0"), source::number(0)));
    let n = source::node(heap, o.id());
    assert(n.key_count() == 1 && n.count >= 4 && source::object_element(heap, o.id(), 3).num() == 3 && source::object_element(heap, o.id(), 1).is_hole());
    assert(source::put(heap, p, source::text(heap, "name"), source::number(2)) && source::put(heap, p, source::text(heap, "7"), source::number(7)) && source::node(heap, p.id()).shape_id() == n.shape_id());
    // "01", "4294967295" and an index far past the run are shape keys.
    let rows = heap.values.len;
    assert(source::put(heap, o, source::text(heap, "01"), source::number(9)) && source::put(heap, o, source::text(heap, "4294967295"), source::number(9)) && source::put(heap, o, source::text(heap, "1000000"), source::number(9)));
    assert(source::node(heap, o.id()).key_count() == 4 && heap.values.len < rows + 16);
    var order: source::Value[>..] = []; assert(source::own_keys(heap, o, order) && order.len == 6);
    for name, i in ["0", "3", "1000000", "name", "01", "4294967295"] { assert(source::key_is(heap, order[i], name)); }
    // An accessor or other attributes under an element's key move it to the
    // shape; the element becomes a hole. A data definition with every
    // attribute keeps it an element.
    let getter = source::closure(heap, 0, []);
    assert(source::define_own(heap, o.id(), key(heap, "0"), source::number(5), source::attrs_data()) && source::object_element(heap, o.id(), 0).num() == 5);
    assert(source::define_own(heap, o.id(), key(heap, "0"), getter, source::attrs_accessor(), 1) && source::object_element(heap, o.id(), 0).is_hole());
    let entry = source::own_entry(heap, o, key(heap, "0")); assert(entry.found && !entry.element && source::is_accessor(entry.value));
    assert(source::define_own(heap, o.id(), key(heap, "3"), source::number(4), source::attr_writable() | source::attr_configurable()) && source::object_element(heap, o.id(), 3).is_hole());
    let hidden = source::own_entry(heap, o, key(heap, "3")); assert(hidden.found && hidden.attrs == 5 && hidden.value.num() == 4);
    var after: source::Value[>..] = []; assert(source::own_keys(heap, o, after) && after.len == 6 && source::key_is(heap, after[0], "0") && source::key_is(heap, after[1], "3"));
    // Delete, read through a prototype, and assignment to an inherited
    // element's key: an own element on the receiver.
    assert(source::put(heap, p, source::text(heap, "2"), source::number(2)) && source::delete_property(heap, p, key(heap, "2")) && source::object_element(heap, p.id(), 2).is_hole() && !source::has_property(heap, p, key(heap, "2")));
    let heir = source::allocate(heap, source::Node { kind: node_kind::Object }); assert(source::set_prototype(heap, heir.id(), p));
    assert(source::get(heap, heir, source::text(heap, "7")).num() == 7 && source::put(heap, heir, source::text(heap, "7"), source::number(8)));
    assert(source::object_element(heap, heir.id(), 7).num() == 8 && source::object_element(heap, p.id(), 7).num() == 7);
    // Own property keys with their attributes: an array's elements, then its
    // non-enumerable `length`.
    var listed: source::OwnKey[>..] = []; let a = source::allocate(heap, source::Node { kind: node_kind::Array });
    assert(source::set_element(heap, a, 1, source::number(1)) && source::own_property_keys(heap, a, listed) && listed.len == 2 && listed[0].index == 1 && listed[0].attrs == 7 && listed[1].attrs == 1);
    // A key list keeps string keys (or every key) as records.
    var keys: source::OwnKey[>..] = []; assert(source::own_property_keys(heap, o, keys));
    let list = source::key_list(heap, o, keys, false); let l = source::node(heap, list.id());
    assert(l.kind == node_kind::KeyList && l.key_count() == 6 && l.key_capacity(heap.extras) >= 6 && l.start == 0 && l.length == 0 && source::dict_at(heap, list.id(), 0).attrs == source::attrs_accessor());
    assert(heap.fault == source::Fault.None);
}
// ForInNext against attributes (light-cljs-804): a non-enumerable own `x`
// hides an enumerable inherited `x`; a key made non-enumerable after the
// listing, before its turn, is skipped; the prototype's other key follows,
// then the walk ends at the pending %Object.prototype%. An element run of
// holes alone still costs its scan.
fn next_key(job: source::Job&, it: source::Value) -> source::Value {
    job.operands.push(it); source::for_in_next(job); assert(job.heap.fault == source::Fault.None);
    let more = job.operands.pop(); let k = job.operands.pop();
    assert(more.flag() == (k.is_string())); return k;
}
thread_fn for_in_rechecks() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/calls.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let p = source::allocate(heap, source::Node { kind: node_kind::Object }); let o = source::allocate(heap, source::Node { kind: node_kind::Object }); assert(source::set_prototype(heap, o.id(), p));
    assert(source::put(heap, p, source::text(heap, "x"), source::number(1)) && source::put(heap, p, source::text(heap, "y"), source::number(1)));
    let hidden = source::attr_writable() | source::attr_configurable();
    assert(source::define_own(heap, o.id(), key(heap, "x"), source::number(2), hidden));
    for ch in "abc" { assert(source::put(heap, o, source::text(heap, [ch]), source::number(1))); }
    var job = source::Job { heap: heap };
    job.operands.push(o); source::for_in_start(job); assert(heap.fault == source::Fault.None); let it = job.operands.pop();
    assert(source::key_is(heap, next_key(job, it), "a"));
    assert(source::define_own(heap, o.id(), key(heap, "b"), source::number(2), hidden));
    assert(source::key_is(heap, next_key(job, it), "c"));
    assert(source::key_is(heap, next_key(job, it), "y"));
    assert(next_key(job, it).is_undefined() && next_key(job, it).is_undefined());
    // Holes alone: the scan of a 64-slot run is charged before it runs.
    let e = source::allocate(heap, source::Node { kind: node_kind::Object });
    assert(source::put(heap, e, source::text(heap, "63"), source::number(1)) && source::delete_property(heap, e, key(heap, "63")) && source::node(heap, e.id()).count == 64);
    heap.limits.work = heap.work + 32;
    var none: source::Value[>..] = []; assert(!source::own_keys(heap, e, none) && heap.fault == source::Fault.WorkLimit && none.len == 0);
}
thread_fn depth_limit(bytes: u8[], frames: i64, fault: source::Fault) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    assert(heap.limits.frames == 10000 && heap.limits.stack == 1048576);
    heap.limits.frames = frames;
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap }; assert(source::start(job, entry, []));
    let outcome = source::run(job, -1);
    if fault == source::Fault.None {
        assert(outcome == tiny::Outcome.Complete && job.result.is_bool() && job.result.flag());
    } else { assert(outcome == tiny::Outcome.Failed && job.fault == fault && !job.thrown); }
}
// The keys of the job's named writes, in order, as one string.
fn written(heap: source::Heap&, job: const source::Job&) -> u8[>..] {
    var out: u8[>..] = [];
    // A Symbol key (`it[Symbol.iterator] = ...`) reads as @@.
    for w in job.writes { if w.key.is_symbol() { out.append("@@"); } else { for u in source::utf16(heap, w.key) { out.push(u as u8); } } out.push(' '); }
    return out;
}
// mode 0 cancel.js, 1 cancel-break.js, 2 loop.js (no finally block), 3
// cancel-fault.js, 4 cancel.js with the instruction limit two steps into the
// cleanup. A cancellation delivered between runs runs the finally blocks,
// innermost first, never the catch block, then fails the job Cancelled; a
// break out of the cleanup's finally block, an exception escaping it or a
// limit ends the cleanup, still Cancelled; with no finally block the job
// fails at once.
thread_fn cancelled_job(bytes: u8[], sliced: bool, mode: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []);
    var job = source::Job { heap: heap }; assert(source::start(job, entry, []));
    assert(source::run(job, 500) == tiny::Outcome.Yielded);
    let looped = job.writes.len;
    assert(source::cancel(job));
    if mode == 2 { assert(job.status == tiny::Status.Failed && job.fault == source::Fault.Cancelled && !source::cancel(job)); return; }
    // A second delivery while the cleanup runs changes nothing.
    assert(source::cancel(job));
    // The innermost finally block runs with a pending cancellation.
    let top = job.frames.len - 1;
    assert(job.status == tiny::Status.Ready && source::own(job, top, source::HandlerKind.Cancel));
    assert(source::pending_value(job, top, 172).flag() && !source::pending_value(job, top, 118).flag() && source::pending_value(job, top, 170).is_undefined());
    if mode == 4 { heap.limits.steps = job.steps + 2; }
    if sliced { while source::run(job, 1) == tiny::Outcome.Yielded {} } else { source::run(job, -1); }
    assert(job.status == tiny::Status.Failed && job.fault == source::Fault.Cancelled && !job.thrown);
    // Cleanup wrote only the finally blocks' keys after the loop's.
    let keys = written(heap, job);
    var expected: u8[>..] = []; for i in looped { expected.append("looped "); }
    expected.append(if mode == 0 { "inner outer " } else if mode == 4 { "" } else { "inner " });
    assert(keys[..] == expected[..]);
}
// With setup 7, for-of.js iterates `hooked`: its @@iterator getter ran once
// (the job wrote `reads` on the object the test installed).
thread_fn iterator_getter_ran(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap)); install(heap, 7);
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    assert(source::run(job, -1) == tiny::Outcome.Complete && job.result.flag());
    let hooked = source::get(heap, heap.global, source::key_named(heap, "hooked"));
    assert(source::get(heap, hooked, source::key_named(heap, "reads")).num() == 1);
}
// Cancellation inside a for-of loop (cancel-for-of.js, light-cljs-843;
// decision 4): mode 0 in the body, 1 inside `next`, 2 in the body with a
// `return` that throws. The cleanup runs the body's finally block (not in
// mode 1), then `return` once, never the catch block around the loop; the
// job fails Cancelled whatever `return` did.
thread_fn cancelled_for_of(bytes: u8[], sliced: bool, mode: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), [source::number(mode)]));
    assert(source::run(job, 500) == tiny::Outcome.Yielded);
    // The keys written before the cancellation: the iterator's, then the
    // loop's.
    var expected = written(heap, job); assert(find(expected[..], "looped ") >= 0);
    assert(source::cancel(job) && job.status == tiny::Status.Ready);
    if sliced { while source::run(job, 1) == tiny::Outcome.Yielded {} } else { source::run(job, -1); }
    assert(job.status == tiny::Status.Failed && job.fault == source::Fault.Cancelled && !job.thrown);
    let keys = written(heap, job);
    expected.append(if mode == 1 { "closed " } else { "inner closed " });
    assert(keys[..] == expected[..]);
}
// Cancellation inside eval code (cancel-eval.js, light-cljs-856, and
// cancel-direct-eval.js, light-cljs-858; decision 4): the eval's frame is
// one of the dispatch loop's, so its finally block runs, then the caller's
// (the writes end with `tail`), and the caller's catch block never does;
// the job fails Cancelled.
thread_fn cancelled_eval(bytes: u8[], sliced: bool, tail: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap, writable_code: code }; assert(source::start(job, source::closure(heap, 0, []), []));
    assert(source::run(job, 500) == tiny::Outcome.Yielded);
    // The eval code's frame runs above the caller's.
    assert(job.frames.len == 2 && code.functions[job.frames[1].function].eval);
    var expected = written(heap, job); assert(find(expected[..], "looped ") >= 0);
    assert(source::cancel(job) && job.status == tiny::Status.Ready);
    if sliced { while source::run(job, 1) == tiny::Outcome.Yielded {} } else { source::run(job, -1); }
    assert(job.status == tiny::Status.Failed && job.fault == source::Fault.Cancelled && !job.thrown);
    let keys = written(heap, job);
    expected.append(tail);
    assert(keys[..] == expected[..]);
}
// Run-time code stays within what a snapshot admits (eval-source-limit.js,
// light-cljs-856): the compilation that would pass 8 MiB of code source
// fails MemoryLimit, uncaught, and leaves the code as it was.
thread_fn eval_source_limit(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code, limits: source::Limits { units: 1 << 26, work: 1 << 40, steps: 1 << 40 } }; assert(source::initialize(heap));
    var job = source::Job { heap: heap, writable_code: code }; assert(source::start(job, source::closure(heap, 0, []), []));
    assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.MemoryLimit && !job.thrown);
    assert(code.source_bytes.len <= 8388608 && code.source_bytes.len > 8388608 - 524300 && code.depths.len == code.ins.len);
    assert(source::retire(job));
}
// PendingThrow, PendingException and PendingCancel read the frame's
// innermost entry only; an entry of another frame reads as none.
thread_fn pending_completions(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    job.handlers.push(source::Handler { frame: 0, pc: 0, operands: 0, locals: 0, kind: source::HandlerKind.Throw, value: source::number(5) });
    assert(source::pending_value(job, 0, 118).flag() && source::pending_value(job, 0, 170).num() == 5 && !source::pending_value(job, 0, 172).flag());
    assert(!source::pending_value(job, 1, 118).flag() && source::pending_value(job, 1, 170).is_undefined());
    job.handlers[0].kind = source::HandlerKind.Normal;
    assert(!source::pending_value(job, 0, 118).flag() && source::pending_value(job, 0, 170).is_undefined());
    assert(source::retire(job));
}
thread_fn instruction_limit() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/loop.gsp"));
    var heap = source::Heap { code: code, limits: source::Limits { steps: 100 } }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []); var job = source::Job { heap: heap }; assert(source::start(job, entry, []));
    assert(source::run(job, -1) == tiny::Outcome.Failed && job.fault == source::Fault.InstructionLimit && job.steps == 100);
}
fn array_lengths() {
    heap_program::join(thread_spawn(array_length_bounds));
    // Exercise every work boundary through the length cut, including its
    // final charge, against exactly the same array contents.
    for cut in 40 { heap_program::join(thread_spawn(array_length_cut, cut)); }
    heap_program::join(thread_spawn(sparse_array));
    print("temporary arrays: shorter/zero/extension/deleted holes, numeric bounds, atomic work, retained-slot rejection and sparse records passed");
}
thread_fn array_length_bounds() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/mutations.gsp"));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let array = source::allocate(heap, source::Node { kind: node_kind::Array }); let length = source::text(heap, "length");
    for i in 4 { assert(source::put(heap, array, source::key(heap, source::number(i)), source::number(i + 10))); }
    assert(source::put(heap, array, length, source::number(2)));
    assert(source::get(heap, array, source::key(heap, source::number(1))).num() == 11);
    assert(source::get(heap, array, source::key(heap, source::number(2))).is_undefined());
    assert(source::put(heap, array, length, source::number(4)));
    assert(source::get(heap, array, source::key(heap, source::number(3))).is_undefined());
    assert(source::put(heap, array, source::key(heap, source::number(2)), source::number(99)));
    assert(source::get(heap, array, source::key(heap, source::number(2))).num() == 99);
    assert(source::put(heap, array, length, source::number(0)) && source::node(heap, array.id()).key_count() == 0);
    assert(source::put(heap, array, length, source::number(3)));
    for i in 3 { assert(source::get(heap, array, source::key(heap, source::number(i))).is_undefined()); }
    for n in [-1.0, 1.5, 0.0 / 0.0, 1.0 / 0.0, 4294967296.0] {
        assert(!source::put(heap, array, length, source::number(n)) && heap.fault == source::Fault.RangeError);
        heap.fault = source::Fault.None; assert(source::node(heap, array.id()).length == 3);
    }
    // A primitive converts first (ArraySetLength's ToNumber, light-cljs-893).
    assert(!source::put(heap, array, length, source::text(heap, "-1")) && heap.fault == source::Fault.RangeError);
    heap.fault = source::Fault.None;
    assert(source::put(heap, array, length, source::text(heap, " 3 ")) && source::put(heap, array, length, source::boolean(true)) && source::node(heap, array.id()).length == 1);
    assert(source::put(heap, array, length, source::number(3)));
    assert(!source::put(heap, array, length, source::number(heap.limits.values + 1)) && heap.fault == source::Fault.MemoryLimit);
    heap.fault = source::Fault.None;
    assert(source::put(heap, array, source::key(heap, source::number(1)), source::number(7)));
    let before = copy(heap.properties); let slots = copy(heap.values); let records = source::node(heap, array.id()).key_count();
    heap.limits.work = heap.work + 8;
    assert(!source::put(heap, array, length, source::number(0)) && heap.fault == source::Fault.WorkLimit);
    assert(source::node(heap, array.id()).length == 3 && source::node(heap, array.id()).key_count() == records && source::plain_rows(heap.properties) == source::plain_rows(before) && source::plain_rows(heap.values) == source::plain_rows(slots));
    heap.fault = source::Fault.None; heap.limits = source::Limits {};
    // Elements live in the array's own value run (light-cljs-785), so the
    // value-slot limit, not the property limit, bounds a growing array.
    let retained = heap.values.len; heap.limits.values = retained; let capacity = source::node(heap, array.id()).count;
    assert(source::put(heap, array, length, source::number(0)));
    assert(!source::put(heap, array, source::key(heap, source::number(capacity)), source::number(1)) && heap.fault == source::Fault.MemoryLimit);
    assert(heap.values.len == retained && source::node(heap, array.id()).length == 0 && heap.properties.len == before.len);
}
thread_fn array_length_cut(cut: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/mutations.gsp"));
    {
        var h = source::Heap { code: code }; assert(source::initialize(h));
        let a = source::allocate(h, source::Node { kind: node_kind::Array }); let k = source::text(h, "length");
        for i in 4 { assert(source::put(h, a, source::key(h, source::number(i)), source::number(i))); }
        let nodes = copy(h.nodes); let extras = copy(h.extras); let properties = copy(h.properties); let values = copy(h.values);
        h.limits.work = h.work + cut;
        let ok = source::put(h, a, k, source::number(2));
        if !ok { assert(h.fault == source::Fault.WorkLimit && source::plain_nodes(h.nodes, h.extras) == source::plain_nodes(nodes, extras) && source::plain_rows(h.properties) == source::plain_rows(properties) && source::plain_rows(h.values) == source::plain_rows(values)); }
        else { assert(h.nodes[a.id()].length == 2); }
    }
}
// Sparse writes far past the run use index-keyed records, so two
// elements near the value-slot limit still fit (Sol review, light-cljs-785).
thread_fn sparse_array() {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, embed_file("../corpus/serial/mutations.gsp"));
    {
        var h = source::Heap { code: code }; assert(source::initialize(h));
        let realm = h.values.len;
        let a = source::allocate(h, source::Node { kind: node_kind::Array }); let k = source::text(h, "length");
        assert(source::put(h, a, source::key(h, source::number(0)), source::number(5)));
        assert(source::put(h, a, source::key(h, source::number(524287)), source::number(1)));
        assert(source::put(h, a, source::key(h, source::number(524288)), source::number(2)));
        assert(h.nodes[a.id()].initialized() && h.nodes[a.id()].count == 0 && h.nodes[a.id()].length == 524289 && h.values.len - realm < 1024);
        assert(source::get(h, a, source::key(h, source::number(524287))).num() + source::get(h, a, source::key(h, source::number(524288))).num() == 3);
        assert(source::get(h, a, source::key(h, source::number(0))).num() == 5 && source::get(h, a, source::key(h, source::number(7))).is_undefined());
        assert(source::put(h, a, k, source::number(524288)) && source::get(h, a, source::key(h, source::number(524288))).is_undefined() && source::get(h, a, source::key(h, source::number(524287))).num() == 1);
    }
}
fn argument_limits(bytes: const u8[:]) {
    for op in [opcode::NewArguments, opcode::Rest] { for limit in 4 { heap_program::join(thread_spawn(argument_limit, str(bytes), op, limit)); } }
}
thread_fn argument_limit(bytes: u8[], op: i64, limit: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    {
        var function: i64 = -1;
        for f, i in code.functions {
            if f.captures != 0 { continue; }
            for pc in f.start..(f.start + f.count) { if source::op_code(code, pc) == op { function = i; break; } }
            if function >= 0 { break; }
        }
        assert(function >= 0);
        {
            var heap = source::Heap { code: code }; assert(source::initialize(heap));
            let entry = source::closure(heap, function, []);
            if limit == 0 { heap.limits.stack = code.functions[function].locals + 2; }
            if limit == 1 { heap.limits.nodes = heap.nodes.len - heap.image.nodes; }
            if limit == 2 {
                if op == opcode::NewArguments { heap.limits.values = heap.values.len - heap.image.values + 2; }
                // A rest array keeps its elements in value slots (light-cljs-785).
                else { heap.limits.values = heap.values.len - heap.image.values; }
            }
            if limit == 3 { heap.limits.work = heap.work + code.functions[function].locals + 3; }
            var job = source::Job { heap: heap };
            source::start(job, entry, [source::number(1), source::number(2), source::number(3)]);
            assert(source::run(job, -1) == tiny::Outcome.Failed);
            assert(job.fault == (if limit == 0 { source::Fault.StackLimit } else if limit == 3 { source::Fault.WorkLimit } else { source::Fault.MemoryLimit }));
            assert(source::retire(job) && source::reset(job) && job.locals.len == 0);
        }
    }
}

fn fixed_cells(bytes: const u8[:]) {
    // Synthetic opcode variation of a source image, not a const-source claim.
    let l = program::layout(bytes); var variant: u8[>..] = []; variant.append(bytes);
    var changed = false;
    for i in program::word(bytes, 24) {
        let at = l.instructions + i * 20;
        if program::word(bytes, at) == export_descriptor(opcode::NewCell) { variant[at] = opcode::NewFixedCell; changed = true; }
    }
    assert(changed); check(variant, "", source::Fault.ConstAssignment);
}
thread_fn failed_job_isolation(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []);
    // A malformed foreign argument fails before entering any frame. A later
    // job still executes on the same initialized session and closure.
    var bad = source::Job { heap: heap };
    assert(!source::start(bad, entry, [source::object(heap.nodes.len + 1)]));
    assert(bad.fault == source::Fault.StaleID && !bad.claimed);
    // So does one through a callable proxy (light-cljs-891), before any
    // argument array is made.
    let p = source::allocate(heap, source::Node { kind: node_kind::Proxy, value: entry, namespace_value: entry }.with_parent(source::NodeLink.Null));
    let rows = heap.nodes.len;
    var proxied = source::Job { heap: heap };
    assert(!source::start(proxied, p, [source::object(heap.nodes.len + 1)]));
    assert(proxied.fault == source::Fault.StaleID && !proxied.claimed && heap.nodes.len == rows);
    var good = source::Job { heap: heap }; assert(source::start(good, entry, []));
    assert(source::run(good, -1) == tiny::Outcome.Complete);
    assert(source::equal(heap, good.result, source::boolean(true)));
}
fn allocation_limits(bytes: const u8[:], strings: const u8[:]) {
    for mode in 3 { heap_program::join(thread_spawn(allocation_limit, str(bytes), str(strings), mode)); }
}
thread_fn allocation_limit(bytes: u8[], strings: u8[], mode: i64) {
    defer { heap_program::finish(); }
    {
        // Array elements need no key strings (light-cljs-785), so the unit
        // limit is exercised by string indexing instead.
        var code = source::Code {}; decode(code, if mode == 1 { strings } else { bytes });
        var heap = source::Heap { code: code }; assert(source::initialize(heap));
        let entry = source::closure(heap, 0, []);
        if mode == 0 { heap.limits.properties = 0; }
        if mode == 1 { heap.limits.units = heap.units.len - heap.image.units; }
        if mode == 2 { heap.limits.values = 0; }
        var job = source::Job { heap: heap }; assert(source::start(job, entry, []));
        let outcome = source::run(job, -1); assert(outcome == tiny::Outcome.Failed && job.fault == source::Fault.MemoryLimit);
    }
}

fn set_word(bytes: u8[:], at: i64, n: i64) { for i in 4 { bytes[at + i] = ((n >> (i * 8)) & 255) as u8; } }
// GSP function kinds and constant tags (light-cljs-783): calling a class
// constructor throws TypeError; a Symbol constant validates and pushes its
// well-known symbol (light-cljs-855: calls.js's last number, 5, becomes
// Symbol.unscopables, so its final `===` is false); unknown kinds and tags
// are refused before installation.
fn class_kinds(bytes: const u8[:]) {
    let l = program::layout(bytes); let functions = program::word(bytes, 12); assert(functions > 1);
    var image = program::Image {};
    for kind in [2, 3, 4, 5] {
        var patched: u8[>..] = []; patched.append(bytes);
        // The source-text bit (light-cljs-853) stays as exported.
        for id in 1..functions { let at = l.functions + id * function_row::Bytes + 48; set_word(patched[..], at, 1 | (kind << 8) | (program::word(bytes, at) & function_row::SourceText)); }
        if kind == 5 { assert(program::install(image, patched) == program::Error.Operation); continue; }
        check(patched, "", source::Fault.TypeError);
    }
    var number: i64 = -1;
    for i in program::word(bytes, 16) { if program::word(bytes, l.constants + i * 12) == constant::Number { number = i; } }
    assert(number >= 0);
    for tag, i in [constant::Symbol, constant::Symbol, value_tag::Object, constant::BigInt + 1] {
        var patched: u8[>..] = []; patched.append(bytes); let at = l.constants + number * 12;
        set_word(patched[..], at, tag); set_word(patched[..], at + 4, if i == 1 { 15 } else { 7 }); set_word(patched[..], at + 8, 0);
        if i > 0 { assert(program::install(image, patched) == program::Error.Operation); continue; }
        check(patched, "boolean:false");
    }
}
// construct.js with F's constructor kind patched (light-cljs-831): as a
// base class (light-cljs-886) `new F(2)` constructs as before; as a derived
// class (light-cljs-887) its `this.x = x` before any super() is a
// ReferenceError, here uncaught; with no constructor
// kind (a method's or an arrow's) it is a TypeError, here uncaught.
fn construct_kinds(bytes: const u8[:]) {
    var code = source::Code {}; decode(code, bytes);
    let id = named_function(code, "F"); let l = program::layout(bytes); let at = l.functions + id * function_row::Bytes + 48;
    for kind in [constructor::BaseClass, constructor::DerivedClass, constructor::None] {
        var patched: u8[>..] = []; patched.append(bytes);
        set_word(patched[..], at, (program::word(bytes, at) & ~(255 << 8)) | (kind << 8));
        if kind == constructor::None { check(patched, "", source::Fault.TypeError); }
        else if kind == constructor::BaseClass { check(patched, "boolean:true"); }
        else { check(patched, "", source::Fault.ReferenceError); }
    }
}
// Function.prototype.toString by function kind (light-cljs-853): the image
// as exported gives each source text; with every function row's source text
// cleared (flag and range), QuickJS's native form with its prefix by kind.
fn utf16_text(t: const u8[:]) -> u8[] {
    var out: u8[>..] = []; out.append("utf16:[");
    for c, i in t { if i > 0 { out.push(44); } format(out, c as i64); }
    out.push(93); return str(out);
}
fn text_kinds(bytes: const u8[:]) {
    check(bytes, utf16_text("function a() {}|function* b() {}|async function c() {}|async function* d() {}"));
    let l = program::layout(bytes); var patched: u8[>..] = []; patched.append(bytes);
    for id in program::word(bytes, 12) {
        let at = l.functions + id * function_row::Bytes;
        set_word(patched[..], at + 48, program::word(bytes, at + 48) & ~function_row::SourceText); set_word(patched[..], at + 52, 0); set_word(patched[..], at + 56, 0);
    }
    let native = "() {\n    [native code]\n}";
    check(patched, utf16_text(str("function a", native, "|function *b", native, "|async function c", native, "|async function *d", native)));
}
fn set_unit(bytes: u8[:], at: i64, n: i64) { bytes[at] = (n & 255) as u8; bytes[at + 1] = ((n >> 8) & 255) as u8; }
// The image's direct-eval mark (light-cljs-823) survives load on exactly the
// site's call_spread, which decodes to a spread DirectEval; each marked or
// unmarked call opcode decodes as its variant.
fn direct_eval_decode(bytes: const u8[:]) {
    var code = source::Code {}; decode(code, bytes);
    var marked: i64 = 0;
    for ins, i in code.ins {
        let oc, de, _ = source::op_parts(ins);
        if de {
            marked += 1; assert(oc == opcode::CallSpread);
            let spread = match code.ins[i] { DirectEval d => d.spread && !d.method, _ => false }; assert(spread);
        }
    }
    assert(marked == 1);
    for n in [opcode::Call, opcode::CallMethod, opcode::CallSpread, opcode::CallMethodSpread] {
        for flag in [false, true] {
            let ins = source::instruction(source::Op { code: n as u8, direct_eval: flag, arg: 0, offset: 0, start: 0, end: 0 });
            let ok = match ins {
                DirectEval d => flag && d.method == (n == opcode::CallMethod || n == opcode::CallMethodSpread) && d.spread == (n == opcode::CallSpread || n == opcode::CallMethodSpread),
                Call => !flag && n == opcode::Call, CallMethod => !flag && n == opcode::CallMethod, CallSpread s => !flag && (n == opcode::CallSpread || n == opcode::CallMethodSpread) && s.method == (n == opcode::CallMethodSpread),
                _ => false,
            };
            assert(ok);
        }
    }
}
// Exported BigInt constants (sign unit, then 16-bit digits without a high
// zero digit) and selector operands validate before installation, including
// on dead paths; a failed install keeps the previous image.
fn bigint_constants(bytes: const u8[:]) {
    let l = program::layout(bytes); var zero: i64 = -1; var wide: i64 = -1; var bigints: i64 = 0;
    for i in program::word(bytes, 16) {
        let at = l.constants + i * 12;
        if program::word(bytes, at) != constant::BigInt { continue; }
        bigints += 1; let len = program::word(bytes, at + 8);
        if len == 1 { zero = at; } else if len > 2 { wide = at; }
    }
    assert(bigints >= 5 && zero >= 0 && wide >= 0);
    var image = program::Image {}; assert(program::install(image, bytes) == program::Error.None);
    let start = program::word(bytes, wide + 4); let len = program::word(bytes, wide + 8);
    for mode in 6 {
        var bad: u8[>..] = []; bad.append(bytes);
        if mode == 0 { set_unit(bad[..], l.units + 2 * start, 2); }                  // sign must be 0 or 1
        if mode == 1 { set_unit(bad[..], l.units + 2 * (start + len - 1), 0); }      // high zero digit
        if mode == 2 { set_unit(bad[..], l.units + 2 * program::word(bytes, zero + 4), 1); } // negative zero
        if mode == 3 { set_word(bad[..], wide + 8, 0); }                               // no sign unit
        if mode == 4 { set_word(bad[..], wide + 8, program::word(bytes, 28) + 1); }   // past the pool
        if mode == 5 {
            // An unknown ThrowError selector in the dead branch.
            var found = false;
            for i in program::word(bytes, 24) { let at = l.instructions + i * 20; if (program::word(bytes, at) & 255) == opcode::ThrowError { set_word(bad[..], at + 4, export_selector_count(opcode::ThrowError)); found = true; } }
            assert(found);
        }
        let expected = if mode == 3 || mode == 4 { program::Error.Reference } else { program::Error.Operation };
        assert(program::install(image, bad) == expected);
        assert(image.valid && image.bytes[..] == bytes);
    }
}
fn flow_errors(bytes: const u8[:]) {
    let l = program::layout(bytes); let start = program::word(bytes, l.functions); let count = program::word(bytes, l.functions + 4);
    var original = source::Code {}; decode(original, bytes);
    var orig_ops: source::Op[>..] = []; source::export_ops(original, orig_ops);
    var end:      i64             = -1; for i in start..(start + count) { if orig_ops[i].code == opcode::Return && orig_ops[i].depth >= 0 { end = l.instructions + i * 20; break; } }
    assert(end >= 0);
    var bad: u8[>..] = []; bad.append(bytes); for i in start..(start + count) { if orig_ops[i].code == opcode::Return { set_word(bad[..], l.instructions + i * 20, export_descriptor(opcode::Pop)); } }
    var image = program::Image {}; assert(program::install(image, bad) == program::Error.None);
    var falling = source::Code {}; assert(!source::load(falling, image) && falling.error == tiny::LoadError.Fallthrough);
    bad.clear(); bad.append(bytes);
    var changed = false;
    for i in count {
        let at = l.instructions + (start + i) * 20;
        if (program::word(bytes, at) & 255) == opcode::JumpIfFalse { assert(orig_ops[start + i + 2].depth == 1); set_word(bad[..], at + 4, orig_ops[start + i + 2].offset); changed = true; break; }
    }
    assert(changed && program::install(image, bad) == program::Error.None);
    var joined = source::Code {}; let accepted = source::load(joined, image); assert(!accepted && joined.error == tiny::LoadError.Join);
}
thread_fn runtime_boundary(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []); var factory_job = source::Job { heap: heap }; assert(source::start(factory_job, entry, []));
    assert(source::run(factory_job, -1) == tiny::Outcome.Complete);
    var job = source::Job { heap: heap }; assert(source::start(job, factory_job.result, [source::js_undefined()]));
    assert(source::run(job, -1) == tiny::Outcome.Complete);
    assert(source::form_kind(heap, job.result) == node_kind::Vector && source::form_count(heap, job.result) == 2);
    assert(source::form_nth(heap, job.result, 0).num() == 2 && source::form_nth(heap, job.result, 1).num() == 3);
}
// dup2 and dup3 (light-cljs-830). A hand-assembled one-function image (the
// layout source_tests.goose's depth_limit writes) pushes three distinct
// values, an object, undefined and an array; dup2 or dup3 copies the top two
// or three in order, which the test reads one instruction at a time; then
// width - 1 pops leave the lowest copy on top, and the function returns it.
fn push_word(bytes: u8[>..]&, value: i64) { for i in 4 { bytes.push(((value >> (8 * i)) & 255) as u8); } }
fn duplicate_image(dup: i64, width: i64) -> u8[] {
    var ops: i64[>..] = [opcode::NewObject, opcode::Undefined, opcode::NewArray, dup];
    for i in (width - 1) { ops.push(opcode::Pop); }
    ops.push(opcode::Return);
    var bytes: u8[>..] = []; bytes.append("GSP\0");
    // Version 7, no source, one function, no constants or children.
    for n in [7, 0, 1, 0, 0, ops.len, 0] { push_word(bytes, n); }
    // The function: its instruction run, no constants, children, parameters,
    // locals, captures, name or source text; flags 1 marks it strict.
    for n in [0, ops.len, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0] { push_word(bytes, n); }
    for op, i in ops { for n in [export_descriptor(op), 0, 0, 0, i] { push_word(bytes, n); } }
    // Empty eval-site and regular-expression sections.
    for n in [0, 0, 0, 0, 0, 0] { push_word(bytes, n); }
    return str(bytes);
}
thread_fn duplicate_run(bytes: u8[], width: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    assert(match code.ins[3] { Dup2 => width == 2, Dup3 => width == 3, _ => false });
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    let entry = source::closure(heap, 0, []); var job = source::Job { heap: heap }; assert(source::start(job, entry, []));
    for i in 4 { assert(source::run(job, 1) == tiny::Outcome.Yielded); }
    var seen: source::Value[>..] = []; for v in job.operands { seen.push(v); }
    assert(seen.len == 3 + width);
    assert(seen[0].is_object() && seen[1].is_undefined() && seen[2].is_object() && !source::same_value(heap, seen[0], seen[2]));
    for i in width { assert(source::same_value(heap, seen[3 - width + i], seen[3 + i])); }
    while source::run(job, 1) == tiny::Outcome.Yielded {}
    assert(job.status == tiny::Status.Complete && job.fault == source::Fault.None);
    assert(source::same_value(heap, job.result, seen[3]));
}
fn duplicates() {
    heap_program::join(thread_spawn(duplicate_run, duplicate_image(opcode::Dup2, 2), 2));
    heap_program::join(thread_spawn(duplicate_run, duplicate_image(opcode::Dup3, 3), 3));
}

// String statics and methods (light-cljs-903): the existing every-cut,
// limit and collection checks, plus saved continuations in each distinct
// StringMethod phase, restored into a fresh thread program's heap.
fn string_methods_checks() {
    for bytes, i in [embed_file("../corpus/serial/string-methods.gsp"), embed_file("../corpus/serial/string-scans.gsp"), embed_file("../corpus/serial/string-split.gsp"), embed_file("../corpus/serial/string-case.gsp")] {
        check(bytes, "boolean:true");
        limit_points(bytes);
        heap_program::join(thread_spawn(reclaim_cuts, str(bytes), str("boolean:true"), 1, 1));
        // string-case.js reads locale lists (light-cljs-905).
        heap_program::join(thread_spawn(string_saving, str(bytes), i == 3));
    }
    language_tags();
    // CreateHTML runs no StringMethod frame: no saved phases (light-cljs-904).
    let html = embed_file("../corpus/serial/string-html.gsp");
    check(html, "boolean:true"); limit_points(html);
    heap_program::join(thread_spawn(reclaim_cuts, str(html), str("boolean:true"), 1, 1));
    heap_program::join(thread_spawn(string_large, str(embed_file("../corpus/serial/string-scans.gsp"))));
    print("serial String methods: every budget cut, limits, collection, saved phases and 65,536 arguments passed");
}
// The locale tags toLocaleUpperCase and toLocaleLowerCase accept
// (light-cljs-905; language_tag.goose): the Pants engine's
// intl_language_tag_parse_and_canonicalize vectors (rust/src/intl/tag.rs)
// and its legacy collation aliases, which QuickJS and Node reject, so no
// oracle-compared case holds them.
fn language_tags() {
    let valid = ["EN-latn-us", "de-u-co-phonebook", "en-u-nu-latn-ca-gregory", "sh", "in-ID", "en-554", "en-u-kn-true", "en-u-kn-yes-ms-imperial-tz-cnckg", "en-t-a0-names", "en-fonipa-1996", "en-t-z0-foo-a0-bar", "en-u-foo-foo-ca-gregory-ca-buddhist", "en-u-kb-yes-kc-yes-kh-yes-kk-yes-kn-yes", "en-u-zzz-aaa-ca-islamicc", "en-b-foo-a-bar-x-Z-A", "ja-Latn-hepburn-heploc", "en-t-DE-latn-de-h0-hybrid", "tr-u-co-dictionary", "lt-LT", "az-Latn-AZ"];
    let invalid = ["", "en-", "x", "123", "abcd", "en_US", "en-abc", "en-u", "en-a-a-foo", "en-u-a1-foo", "en-t-h0", "en-t-de-h0", "en-abcde-ABCDE", "en-a-foo-a-bar", "en-x", "en-x-123456789", "en-ü", "tr-u-co-dictionarx", "tr-u-ca-dictionary", "-en", "en--us"];
    for t in valid {
        var units: u16[>..] = []; for c in t { units.push(c); }
        assert(locale::language_subtag(units) == 2);
    }
    var trv: u16[>..] = []; for c in "trv-u-co-phonebk" { trv.push(c); }
    assert(locale::language_subtag(trv) == 3);
    for t in invalid { var units: u16[>..] = []; for c in t { units.push(c); } assert(locale::language_subtag(units) == -1); }
    var wide: u16[>..] = []; for c in "en-" { wide.push(c); } wide.push(0xfc);
    assert(locale::language_subtag(wide) == -1);
}
thread_fn string_large(bytes: u8[]) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code, limits: source::Limits { steps: 1 << 40, work: 1 << 40 } }; assert(source::initialize(heap));
    // The JavaScript apply/spread argument-list limit is 65,535 (QuickJS:
    // 65,534). The String native itself accepts a larger argument run.
    var arguments: source::Value[>..] = [];
    for i in 65536 { arguments.push(source::number(i)); }
    var job = source::Job { heap: heap, registered: true }; heap.live_jobs += 1;
    source::native_start(job, source::Builtin.StringFromCharCode, source::js_undefined(), arguments, 0);
    assert(source::run(job, -1) == tiny::Outcome.Complete && source::str_len(heap, job.result) == 65536);
    for i in 65536 { assert(source::unit(heap, job.result, i) == i); }
    assert(source::retire(job));
}
thread_fn string_saved(image: snapshot::Snapshot, stack: i64) {
    defer { heap_program::finish(); }
    var code = source::Code {}; var heap = source::Heap { code: code }; var bindings: snapshot::Binding[>..] = []; var c = snapshot::Control {};
    assert(snapshot::restore(image, code, heap, bindings, source::reserve_identity(), c));
    var job = source::Job { heap: heap };
    assert(source::resume_stack(job, stack)); job.registered = true; heap.live_jobs += 1;
    assert(source::run(job, -1) == tiny::Outcome.Complete && job.result.is_bool() && job.result.flag());
    assert(source::retire(job));
}
thread_fn string_saving(bytes: u8[], locale_lists: bool) {
    defer { heap_program::finish(); }
    var code = source::Code {}; decode(code, bytes);
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap }; assert(source::start(job, source::closure(heap, 0, []), []));
    var seen = dictionary<i64, bool> {}; var stack: i64 = -1; var saved: i64 = 0;
    // The padding and split phases whose top frame lost its operand was
    // refused (light-cljs-904), by pc.
    var refused = dictionary<i64, bool> {}; var splitting = false; var locales = false;
    while source::run(job, 1) == tiny::Outcome.Yielded {
        var sample = false;
        for f, i in job.frames {
            match f.native {
                StringMethod m => {
                    let top = i + 1 == job.frames.len;
                    let key = (source::code(m.which) as i64) * 1000 + f.pc * 4 + (if f.index > 0 { 1 } else { 0 }) + (if top { 2 } else { 0 });
                    if !seen.contains(key) { seen.insert(key, true); sample = true; }
                },
                _ => {},
            }
        }
        if !sample { continue; }
        stack = source::suspend_stack(job, stack); assert(stack >= 0);
        var c = snapshot::Control {}; let image = snapshot::capture(heap, [], c, 0, true);
        assert(c.error == snapshot::Error.None);
        // A phase that no StringMethod implements is never admitted.
        var bad = copy(image); var changed = false;
        let a = source::activation(heap, stack);
        for i in a.frame_count {
            let row = a.frames + i;
            match bad.conts[row] {
                Frame x => { var f = x.f; match f.native { StringMethod => { f.pc = 100; bad.conts[row] = source::Cont.Frame { f: f }; changed = true; }, _ => {} } },
                _ => {},
            }
        }
        var invalid = snapshot::Control {}; assert(changed && !snapshot::validate(bad, invalid) && invalid.error == snapshot::Error.Link);
        for i in a.frame_count {
            let row = a.frames + i;
            match image.conts[row] {
                Frame x => { match x.f.native {
                    StringMethod m => {
                        if m.which == source::Builtin.StringPrototypeSplit && x.f.pc == string_pc::SplitScan {
                            var broken = copy(image);
                            broken.values[a.values + a.locals + x.f.operand_base] = source::js_undefined();
                            var why = snapshot::Control {}; assert(!snapshot::validate(broken, why) && why.error == snapshot::Error.Link);
                        }
                        if (m.which == source::Builtin.StringPrototypeSplit || source::string_pad(m.which) || source::string_locale_case(m.which)) && i + 1 == a.frame_count {
                            if source::string_locale_case(m.which) { locales = true; } else { splitting = true; }
                            var absent = copy(image);
                            var shortened = a; shortened.operands -= 1;
                            absent.conts[stack] = source::Cont.Activation { a: shortened };
                            var missing = snapshot::Control {}; assert(!snapshot::validate(absent, missing) && missing.error == snapshot::Error.Link);
                            refused.insert(x.f.pc, true);
                        }
                    },
                    _ => {},
                } },
                _ => {},
            }
        }
        heap_program::join(thread_spawn(string_saved, copy(image), stack));
        assert(source::resume_stack(job, stack)); saved += 1;
    }
    assert(saved > 0 && job.status == tiny::Status.Complete && job.result.is_bool() && job.result.flag());
    if splitting { for pc in string_pc::PadFill..(string_pc::SplitScan + 1) { assert(refused.contains(pc)); } }
    // A locale list's frame on top owns its awaited value, none at the
    // next element (light-cljs-905).
    assert(locales == locale_lists);
    if locales { for pc in string_pc::LocaleLength..(string_pc::LocaleValue + 1) { assert(refused.contains(pc)); } }
    assert(source::retire(job));
}
