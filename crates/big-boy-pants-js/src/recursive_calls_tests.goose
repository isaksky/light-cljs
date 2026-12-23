import std;
import .vm;
import .source_vm;
import .compiler_intrinsics;
import .js_lower;

// A minimal service table. The JS fallback and the registered ResetAtom
// both write the state once and return the value in these cases.
fn check(body: const u8[:], expected: i64, resume_loop: bool = false) {
    let prefix: const u8[:] = if resume_loop { "while(n===0) { ++a.state; n=-1; } " } else { "" };
    let script = str("(() => {",
        "const a = {state:0, validator:null, watches:null};",
        "function resetAtom(v, x, pair) { v.state = x; return x; }",
        "function f(n) { ", prefix, "if(n===2) return f(1); ", body, " }",
        "return {resetAtom, run: () => 10 * f(2) + a.state};",
        "})()");
    var tree = js::Tree { inherited_strict: true }; var bytes: u8[>..] = [];
    var code = source::Code {};
    assert(js::compile(tree, script, bytes) && source::load_bytes(code, bytes));
    var h = source::Heap { code: code, limits: source::Limits { steps: 0x7fffffffffffffff, work: 0x7fffffffffffffff } };
    assert(source::initialize(h));
    var init = source::Job { heap: h };
    assert(source::start(init, source::closure(h, 0, []), []));
    assert(source::run(init, -1) == tiny::Outcome.Complete);
    let table = init.result;
    assert(source::retire(init));
    source::install_intrinsics(h, table);
    let target = source::binding(h, table, "resetAtom");
    assert(h.intrinsics[target.id()] == source::Intrinsic.ResetAtom);
    var job = source::Job { heap: h, inline_calls: true };
    assert(source::start(job, source::binding(h, table, "run"), []));
    if resume_loop {
        // Stop on the first backedge. The parameter changed but the
        // saved argument is still zero. Resume in one long slice.
        loop {
            assert(source::run(job, 1) == tiny::Outcome.Yielded);
            let frame = job.frames[job.frames.len - 1];
            if frame.function < 0 || frame.argument_count != 1 { continue; }
            let f .= code.functions[frame.function];
            if frame.pc == f.start && job.locals[frame.local_base] == source::number(-1) {
                assert(job.locals[frame.local_base + f.locals] == source::number(0));
                break;
            }
        }
    }
    assert(source::run(job, 8192) == tiny::Outcome.Complete);
    assert(job.result == source::number(expected));
    assert(source::retire(job));
}

fn main() {
    // A resumed loop header is not a new call. Both leaves must increment.
    check("if(n===1) { f(0); return f(0); } return a.state;", 22, true);
    // Both leaves must run, including when Function.prototype.call forwards.
    check("if(n) { f(0); return f(0); } return resetAtom(a,a.state+1,false);", 22);
    check("if(n) { f(0); return f(0); } return resetAtom.call(null,a,a.state+1,false);", 22);
    // A write between two identical reads must also end reuse.
    check("if(n) { f(0); resetAtom(a,9,false); return f(0); } return a.state;", 99);
}
