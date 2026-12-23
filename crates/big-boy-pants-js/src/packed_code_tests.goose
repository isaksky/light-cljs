import std;
import .source_vm;
import .snapshot;
import .service_image;
import .js_lower;
import .export_schema;
import .program;
import .vm;
import .realm;
import .application_fork;

fn compile_gsp(src: const u8[:]) -> u8[>..] {
    var tree = js::Tree { inherited_strict: true };
    var out: u8[>..] = [];
    assert(js::compile(tree, src, out));
    return out;
}

fn check_ins_roundtrip() {
    // Verify 5-byte Ins size.
    assert(bytes_of([source::Ins.Pop]).len == 5);
    // Test every assigned opcode (width 0, 2, 4) and direct_eval flag.
    for oc in 256 {
        let d = export_descriptor(oc);
        if d < 0 { continue; }
        let width = d >> 16;
        let arg: u32 = if width == 0 { 0 } else if oc == opcode::ThrowError { throw_kind::DeleteSuper } else if oc == opcode::FormOp { form_op::CljCount } else if width == 2 { 65535 } else { 456789 };
        let op = source::Op { code: oc as u8, direct_eval: false, arg: arg, offset: 0, start: 0, end: 0, depth: 0 };
        let ins = source::instruction(op);
        let c, de, a = source::op_parts(ins);
        assert(c == op.code && de == false && a == op.arg);
        if export_direct_eval_call(oc) {
            let de_arg: u32 = if width == 0 { 0 } else { 7 };
            let op2 = source::Op { code: oc as u8, direct_eval: true, arg: de_arg, offset: 0, start: 0, end: 0, depth: 0 };
            let ins2 = source::instruction(op2);
            let c2, de2, a2 = source::op_parts(ins2);
            assert(c2 == op2.code && de2 == true && a2 == op2.arg);
        }
    }
    // Check shift_ins on all target-bearing variants including fused branches.
    let shifted = [
        source::shift_ins(source::Ins.Jump { to: 10 }, 50),
        source::shift_ins(source::Ins.JumpUnless { to: 11 }, 50),
        source::shift_ins(source::Ins.Try { to: 12 }, 50),
        source::shift_ins(source::Ins.PushFinally { to: 13 }, 50),
        source::shift_ins(source::Ins.NotBranch { to: 14 }, 50),
        source::shift_ins(source::Ins.DupAnd { to: 15 }, 50),
        source::shift_ins(source::Ins.DupOr { to: 16 }, 50),
        source::shift_ins(source::Ins.DupPresent { to: 17 }, 50),
        source::shift_ins(source::Ins.DupNullish { to: 18 }, 50),
        source::shift_ins(source::Ins.StrictEqJumpUnless { to: 19 }, 50),
        source::shift_ins(source::Ins.StrictEqNotBranch { to: 20 }, 50),
        source::shift_ins(source::Ins.CallIterNext { done_to: 21 }, 50),
    ];
    let ok0 = match shifted[0] { Jump j => j.to == 60, _ => false }; assert(ok0);
    let ok1 = match shifted[1] { JumpUnless j => j.to == 61, _ => false }; assert(ok1);
    let ok2 = match shifted[2] { Try j => j.to == 62, _ => false }; assert(ok2);
    let ok3 = match shifted[3] { PushFinally j => j.to == 63, _ => false }; assert(ok3);
    let ok4 = match shifted[4] { NotBranch j => j.to == 64, _ => false }; assert(ok4);
    let ok5 = match shifted[5] { DupAnd j => j.to == 65, _ => false }; assert(ok5);
    let ok6 = match shifted[6] { DupOr j => j.to == 66, _ => false }; assert(ok6);
    let ok7 = match shifted[7] { DupPresent j => j.to == 67, _ => false }; assert(ok7);
    let ok8 = match shifted[8] { DupNullish j => j.to == 68, _ => false }; assert(ok8);
    let ok9 = match shifted[9] { StrictEqJumpUnless j => j.to == 69, _ => false }; assert(ok9);
    let ok10 = match shifted[10] { StrictEqNotBranch j => j.to == 70, _ => false }; assert(ok10);
    let ok11 = match shifted[11] { CallIterNext j => j.done_to == 71, _ => false }; assert(ok11);
}

fn check_spans_and_deep_depths() {
    var code = source::Code {};
    code.source_bytes.resize(100000, 'a');
    code.functions.push(source::Function { start: 0, count: 6, constants: 0, children: 0, params: 0, locals: 0, captures: 0, strict: true });
    let ops: source::Op[] = [
        source::Op { code: opcode::Undefined, arg: 0, offset: 0, start: 5000, end: 5010, depth: 0 },
        source::Op { code: opcode::Undefined, arg: 0, offset: 1, start: 5000, end: 5010, depth: 253 },
        source::Op { code: opcode::Undefined, arg: 0, offset: 2, start: 5000, end: 5010, depth: 254 },
        source::Op { code: opcode::Undefined, arg: 0, offset: 3, start: 100, end: 100, depth: 255 },
        source::Op { code: opcode::Undefined, arg: 0, offset: 4, start: 99000, end: 99500, depth: 65536 },
        source::Op { code: opcode::Return, arg: 0, offset: 5, start: 50, end: 55, depth: -1 },
    ];
    source::install_ops(code, ops);
    code.valid = true;
    for want, i in ops {
        assert(source::op_depth(code, i) == want.depth);
        let s, e = source::op_span(code, i, 0);
        assert(s == want.start && e == want.end);
        let s2, e2 = source::op_span(code, i);
        assert(s2 == want.start && e2 == want.end);
    }
    assert(code.deep_depths.len == 3);
    assert(source::ops_match(code, ops, 1));

    // Append a second code and verify span and deep_depth relocation.
    var combined = source::Code {};
    assert(source::append_code(combined, code) == 0);
    assert(source::append_code(combined, code) == 1);
    for want, i in ops {
        let pc = 6 + i;
        assert(source::op_depth(combined, pc) == want.depth);
        let s, e = source::op_span(combined, pc, 1);
        assert(s == want.start + 100000 && e == want.end + 100000);
    }
    assert(combined.deep_depths.len == 6);
}

// A checked GSP must reject a wide non-target before narrowing, an
// interior byte offset as a branch target, and a bad instruction offset.
fn check_bad_images() {
    let good = compile_gsp("function f(x) { if (x) return 1; return 2; } f(1);");
    let layout = program::layout(good);
    var wide = false; var target = false;
    for pc in program::word(good, 24) {
        let at = layout.instructions + 20 * pc;
        let descriptor = program::word(good, at) & 16777215;
        let size = descriptor >> 16;
        if size != 2 && size != 4 { continue; }
        var bad: u8[>..] = []; bad.append(good);
        if size == 2 { bad[at + 6] = 1; wide = true; }
        else {
            let offset = program::word(good, at + 16) + 1;
            for i in 4 { bad[at + 4 + i] = ((offset >> (i * 8)) & 255) as u8; }
            target = true;
        }
        var code = source::Code {};
        assert(!source::load_bytes(code, bad) && !code.valid && code.ins.len == 0);
    }
    assert(wide && target);
    var bad: u8[>..] = []; bad.append(good); bad[layout.instructions + 16] = 1;
    var code = source::Code {};
    assert(!source::load_bytes(code, bad) && !code.valid && code.ins.len == 0);
}

fn nested(code: source::Code&, heap: source::Heap&) {
    let start = code.functions.len;
    let bytes = code.source_bytes.len;
    let pcs = code.ins.len;
    var job = source::Job { heap: heap, writable_code: code };
    let units = source::utf16(heap, source::text(heap, "((x)=>((v)=>x ? x + v : 0)(2))(40);"));
    let root = source::compile_code(job, "eval", units, js::Mode.IndirectEval, false, 0);
    assert(root == start && code.functions.len >= root + 3);
    assert(source::start(job, source::closure(heap, root, []), [], heap.global));
    assert(source::run(job, -1) == tiny::Outcome.Complete && job.result == source::number(42));
    assert(source::retire(job));
    var suffix: source::Op[>..] = [];
    source::export_ops(code, suffix, pcs);
    for f in code.functions[start..] {
        var offset: i64 = 0;
        for pc in f.start..(f.start + f.count) {
            let op = suffix[pc - pcs];
            assert(op.start >= bytes && op.end <= code.source_bytes.len && op.offset == offset);
            if source::branches(op.code) { assert(op.arg >= f.start && op.arg < f.start + f.count); }
            offset += 1 + (export_descriptor(op.code) >> 16);
        }
    }
}

fn check_js_snapshot_and_thaw() {
    let src = "/x/; function f(a, b) { const x = a && b || (a ?? 1); if (!x) return 0; let arr = [1, 2, 3]; let sum = 0; for (const v of arr) sum += v; return sum + x; } function unused(k) { return k + undeclared_name; } [f(2, 3), f(0, 4), f(null, 5), unused];";
    let gsp = compile_gsp(src);
    var code = source::Code {};
    assert(source::load_bytes(code, gsp));
    var heap = source::Heap { code: code };
    assert(source::initialize(heap));
    var job = source::Job { heap: heap, writable_code: code };
    let entry = source::closure(heap, 0, []);
    assert(source::start(job, entry, []));
    assert(source::run(job, -1) == tiny::Outcome.Complete);
    let res = job.result;
    assert(source::retire(job));
    let v0 = source::dense_slot(heap, res, 0);
    let v1 = source::dense_slot(heap, res, 1);
    let v2 = source::dense_slot(heap, res, 2);
    let unused_fn = source::dense_slot(heap, res, 3);
    assert(v0.is_number() && v0.num() == 9.0);
    assert(v1.is_number() && v1.num() == 0.0);
    assert(v2.is_number() && v2.num() == 7.0);

    let roots = forks::bindings(unused_fn, source::js_undefined());
    var short = snapshot::Control { bytes: 1 };
    let refused = snapshot::capture(heap, roots, short);
    assert(short.error == snapshot::Error.Bytes && refused.ops.len == 0);
    var c = snapshot::Control {};
    let snap = snapshot::capture(heap, roots, c);
    assert(c.error == snapshot::Error.None);

    var code2 = source::Code {};
    var heap2 = source::Heap { code: code2 };
    var roots2: snapshot::Binding[>..] = [];
    var rc = snapshot::Control {};
    let id2 = source::reserve_identity();
    assert(snapshot::restore(snap, code2, heap2, roots2, id2, rc));
    assert(snapshot::pristine(snap, id2, code2, heap2, roots2));

    let span_end = code2.spans.len;
    for _ in 2 {
        nested(code2, heap2);
        assert(snapshot::truncate(snap, [], id2, code2, heap2, roots2));
        assert(code2.spans.len == span_end && snapshot::pristine(snap, id2, code2, heap2, roots2));
    }
    assert(snapshot::reset(code2, heap2, roots2));
    assert(code2.depths.len == 0 && code2.spans.len == 0 && code2.span_meta.len == 0);
    assert(snapshot::restore(snap, code2, heap2, roots2, source::reserve_identity(), rc));

    // The regexp pins a prefix. Compile above it before thawing a
    // lower-numbered function, then restore over a dirty child.
    var frozen_bytes: u8[>..] = [];
    services::encode(snap, code.heights, frozen_bytes);
    var code3 = source::Code {};
    var heap3 = source::Heap { code: code3 };
    var roots3: snapshot::Binding[>..] = [];
    assert(services::install(frozen_bytes, code3, heap3, roots3));
    assert(code3.cold.len == snap.functions.len && code3.ins.len < snap.ops.len);
    let base = snapshot::heap_ends(heap3, roots3);
    assert(base[4] > 0);
    nested(code3, heap3);
    let fid = source::node(heap3, unused_fn.id()).function;
    let next = code3.ins.len;
    assert(source::thaw(code3, fid) && code3.functions[fid].start == next);
    var wire: u8[>..] = [];
    let grant = 67108864;
    var sites: source::TemplateSite[>..] = [];
    assert(forks::encode(heap3, unused_fn, source::js_undefined(), sites, base, grant, grant, wire));
    var child = source::Code {}; var receiver = source::Heap { code: child };
    var local: snapshot::Binding[>..] = [];
    assert(services::install(frozen_bytes, child, receiver, local));
    nested(child, receiver);
    var lexical = source::js_undefined();
    assert(forks::install(wire, child, receiver, unused_fn, lexical, sites, base, grant));
    var before: source::Op[>..] = []; var after: source::Op[>..] = [];
    source::export_ops(code3, before); source::export_ops(child, after);
    assert(bytes_of(before) == bytes_of(after) && child.cold == code3.cold && child.heights == code3.heights);
    nested(child, receiver);
    var job3 = source::Job { heap: receiver, writable_code: child };
    assert(source::start(job3, roots3[0].value, [source::number(1)]));
    assert(source::run(job3, -1) == tiny::Outcome.Failed && job3.fault == source::Fault.ReferenceError);
    var desc: u8[>..] = [];
    assert(source::describe_uncaught(desc, job3));
    assert(desc == "ReferenceError: undeclared_name is not defined");
    let fs, fe = source::op_span(child, job3.fault_pc, job3.fault_function);
    assert(child.source_bytes[fs..fe] == "undeclared_name");
    assert(source::retire(job3));
}

fn set_word(bytes: u8[:], at: i64, n: i64) {
    for i in 4 { bytes[at + i] = ((n >> (8 * i)) & 255) as u8; }
}

// Use two bodies in reverse PC order so both contribute deep rows.
// The jump crosses a dead instruction and lands at a PC above u16.
fn wide_image(n: i64) -> u8[>..] {
    let seed = compile_gsp("function f() {}");
    let l = program::layout(seed);
    assert(program::word(seed, 12) == 2);
    var out:   u8[>..] = []; out.append(seed[..l.instructions]);
    var total: i64     = 0;
    for id in [1, 0] {
        var body = js::Output {};
        let height = if id == 0 { n } else { 300 };
        for _ in height { js::emit(body, opcode::Undefined); }
        let jump = js::emit(body, opcode::Jump);
        js::emit(body, opcode::Pop);
        js::patch(body, jump);
        for _ in (height - 1) { js::emit(body, opcode::Pop); }
        js::emit(body, opcode::Return);
        let f = l.functions + id * function_row::Bytes;
        set_word(out, f, total); set_word(out, f + 4, body.ops.len);
        for ins in body.ops {
            js::write_word(out, ins.descriptor); js::write_word(out, ins.operand);
            js::write_word(out, 0); js::write_word(out, 0); js::write_word(out, ins.pc);
        }
        total += body.ops.len;
    }
    set_word(out, 24, total);
    out.append(seed[l.units..]);
    return out;
}

fn check_wide_image() {
    var code = source::Code {};
    let bytes = wide_image(65536);
    assert(source::load_bytes(code, bytes));
    let pc = code.functions[0].start + 65536;
    let oc, _, target = source::op_parts(code.ins[pc]);
    assert(oc == opcode::Jump && target == pc + 2 && source::op_depth(code, pc + 1) == -1);
    assert(source::op_depth(code, target) == 65536 && source::op_depth(code, 300) == 300);
    var heap = source::Heap { code: code };
    assert(source::initialize(heap));
    let roots: snapshot::Binding[] = [];
    var control = snapshot::Control {};
    let snap = snapshot::capture(heap, roots, control);
    assert(control.error == snapshot::Error.None);
    let cost = snapshot::footprint(snap) + bytes_of(snap.ops).len;
    var validation = snapshot::Control {};
    assert(snapshot::validate(snap, validation));
    var short = snapshot::Control { bytes: cost - 1 };
    let refused = snapshot::capture(heap, roots, short);
    assert(short.error == snapshot::Error.Bytes && refused.ops.len == 0 && short.visited == 0);
    let work = validation.visited + code.ins.len;
    assert(control.visited == work);
    var low = snapshot::Control { work: work - 1 };
    let no = snapshot::capture(heap, roots, low);
    assert(low.error == snapshot::Error.Work && no.ops.len == 0);
    var exact = snapshot::Control { bytes: cost, work: work };
    let saved = snapshot::capture(heap, roots, exact);
    assert(exact.error == snapshot::Error.None && exact.visited == work);
    assert(bytes_of(saved.ops) == bytes_of(snap.ops) && source::ops_match(code, saved.ops, 2));
    var bad = source::Code {};
    let overflow = wide_image(65537);
    assert(!source::load_bytes(bad, overflow) && bad.error == tiny::LoadError.Limits);
}

fn check_superinstructions_and_inloop_calls() {
    let src = "(function() { 'use strict'; const capA = 10, capB = 20; function add(a, b) { return a + b; } function sumArgs(k) { let s = arguments.length; for (let i = 0; i < arguments.length; i++) s += arguments[i]; return s + arguments[0] + k; } function walk(node) { if (node === null) return 0; const v = node.v; if (v !== 0 && !node.leaf) return v + walk(node.next); return v; } function fib(n) { return n <= 1 ? n : fib(n - 1) + fib(n - 2); } const obj = { base: 3, m(x) { return this.base + x + capA + capB; }, run(xs) { let t = 0; for (const x of xs) t += this.m(x); return t; } }; const list = { v: 1, leaf: false, next: { v: 2, leaf: false, next: { v: 4, leaf: true, next: null } } }; const a = add(5, 7); const b = add.call(null, 8, 9); const c = obj.run([1, 2, 3]); const d = sumArgs(4, 5, 6); const e = walk(list); const f = fib(10); let g = 0; try { (function() { try { return 1; } finally { g += 100; } })(); } finally { g += 23; } return a * 100000 + b * 10000 + c * 100 + d + e + f + g; })();";
    let gsp = compile_gsp(src);
    var code = source::Code {};
    assert(source::load_bytes(code, gsp));
    var saw_load_named = false; var saw_load_load = false; var saw_load_const = false;
    var saw_dup_named = false; var saw_strict_branch = false; var saw_cap_read = false;
    var saw_args_store = false; var saw_iter_next = false;
    for ins in code.ins {
        match ins {
            LoadGetNamed, LoadGetNamedStore => { saw_load_named = true; },
            LoadLoad => { saw_load_load = true; },
            LoadConst => { saw_load_const = true; },
            DupGetNamed, DupGetNamedLoad => { saw_dup_named = true; },
            StrictEqJumpUnless, StrictEqNotBranch => { saw_strict_branch = true; },
            CaptureRead, CaptureReadLoad, CaptureReadConst => { saw_cap_read = true; },
            ArgumentsStore => { saw_args_store = true; },
            CallIterNext => { saw_iter_next = true; },
            _ => {},
        }
    }
    assert(saw_load_named && saw_load_load && saw_load_const && saw_dup_named && saw_strict_branch && saw_cap_read && saw_args_store && saw_iter_next);

    // Run both metered and unmetered (inline_calls) and verify identical results.
    var metered_val = source::js_undefined();
    {
        var heap = source::Heap { code: code };
        assert(source::initialize(heap));
        var job = source::Job { heap: heap };
        assert(source::start(job, source::closure(heap, 0, []), []));
        defer { source::retire(job); }
        assert(source::run(job, -1) == tiny::Outcome.Complete && job.fault == source::Fault.None);
        metered_val = job.result;
    }
    {
        var heap = source::Heap { code: code, limits: source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff } };
        assert(source::initialize(heap));
        heap.field_cache.resize(source::field_sites, source::FieldSite {});
        var job = source::Job { heap: heap, inline_calls: true };
        assert(source::start(job, source::closure(heap, 0, []), []));
        defer { source::retire(job); }
        assert(source::run(job, -1) == tiny::Outcome.Complete && job.fault == source::Fault.None);
        assert(job.result.is_number() && metered_val.is_number() && job.result.num() == metered_val.num());
    }
}

fn main() {
    check_wide_image();
    check_ins_roundtrip();
    check_bad_images();
    check_spans_and_deep_depths();
    check_js_snapshot_and_thaw();
    check_superinstructions_and_inloop_calls();
    print("packed code checks passed");
}
