import std;
import .js_lower;
import .reclaim;
import .snapshot;
import .source_vm;
import .vm;

fn rejected(s: const snapshot::Snapshot&, expected: snapshot::Error) {
    var c = snapshot::Control {};
    assert(!snapshot::validate(s, c) && c.error == expected);
    // Bypass the validating encoder to exercise untrusted input.
    var wire: u8[>..] = []; to_bytes([copy(s)], wire);
    var d = snapshot::Control {};
    let records = snapshot::decode(wire, d);
    assert(records.len == 0 && d.error == expected);
}

fn error_codes(s: const snapshot::Snapshot&) {
    var probe = copy(s);
    let n .= probe.nodes[probe.bindings[0].value.id()];
    for fault in [source::Fault.TypeError, source::Fault.ReferenceError, source::Fault.HostEffect, source::Fault.StackLimit, source::Fault.RangeError, source::Fault.SyntaxError, source::Fault.URIError] {
        n.function = source::error_code(fault);
        var c = snapshot::Control {};
        assert(source::error_fault(n.function) == fault && snapshot::validate(probe, c));
    }
    n.function = source::error_code(source::Fault.URIError) + 1;
    rejected(probe, snapshot::Error.Unsupported);
    n.function = 0xffffffff;
    rejected(probe, snapshot::Error.Unsupported);
    // A constructed error has no hidden fault message.
    n.function = 0;
    rejected(probe, snapshot::Error.Link);
    n.value = source::js_undefined();
    var c = snapshot::Control {}; assert(snapshot::validate(probe, c));
    n.function = source::error_code(source::Fault.SyntaxError);
    n.value = source::number(1);
    rejected(probe, snapshot::Error.Link);
}

fn roundtrip(trigger: const u8[:], name: const u8[:], fault: source::Fault) {
    let script = str("(() => { try { ", trigger, " } catch (e) { ",
        "e.message = 'edited'; e.check = function(again) { if (again) throw this; ",
        "return Object.getPrototypeOf(this) === ", name, ".prototype && this.toString() === '", name, ": edited'; }; return e; } })()");
    var tree = js::Tree {}; var bytes: u8[>..] = [];
    var code = source::Code {}; assert(js::compile(tree, script, bytes) && source::load_bytes(code, bytes));
    var heap = source::Heap { code: code }; assert(source::initialize(heap));
    var job = source::Job { heap: heap, writable_code: code };
    assert(source::start(job, source::closure(heap, 0, []), []));
    while source::run(job, 7) == tiny::Outcome.Yielded { source::reclaim(job); }
    assert(job.fault == source::Fault.None && job.result.is_object());
    let n = source::node(heap, job.result.id());
    assert(n.kind == node_kind::Error && n.function == source::error_code(fault) && n.value.is_string());
    let original = source::utf16(heap, n.value);
    assert(original.len > 0 && source::retire(job));
    let work = heap.work;
    var c = snapshot::Control {};
    let s = snapshot::capture(heap, [snapshot::Binding { id: 1, generation: 1, value: job.result }], c);
    assert(c.error == snapshot::Error.None && c.copied_bytes == snapshot::footprint(s) && heap.work == work);
    if fault == source::Fault.SyntaxError { error_codes(s); }

    var wire: u8[>..] = []; var enc = snapshot::Control {};
    assert(snapshot::encode(s, wire, enc));
    var short = snapshot::Control { work: enc.visited - 1 };
    assert(!snapshot::validate(s, short) && short.error == snapshot::Error.Work);
    var small = snapshot::Control { bytes: enc.snapshot_bytes - 1 };
    assert(!snapshot::validate(s, small) && small.error == snapshot::Error.Bytes);
    var dec = snapshot::Control {}; let records = snapshot::decode(wire, dec);
    assert(dec.error == snapshot::Error.None && records.len == 1 && dec.visited == enc.visited + wire.len);
    var roots: snapshot::Binding[>..] = []; assert(snapshot::reset(code, heap, roots));
    for saved in records {
        var r = snapshot::Control {};
        assert(snapshot::restore(saved, code, heap, roots, source::reserve_identity(), r));
        assert(r.copied_bytes == snapshot::payload_bytes(s) && heap.work == work && snapshot::pristine(s, heap.identity, code, heap, roots));
    }
    let error = roots[0].value;
    let check, found = source::own_property(heap, error, source::text(heap, "check")); assert(found);
    var verify = source::Job { heap: heap };
    assert(source::start(verify, check, [source::boolean(false)], error));
    assert(source::run(verify, -1) == tiny::Outcome.Complete && verify.result == source::boolean(true));
    assert(source::retire(verify));
    // The public message changed before capture. Rethrowing still reports the original.
    var again = source::Job { heap: heap };
    assert(source::start(again, check, [source::boolean(true)], error));
    assert(source::run(again, -1) == tiny::Outcome.Failed && !again.thrown && again.fault == fault);
    assert(again.detail == original && source::retire(again));
}

fn main() {
    roundtrip("(0,eval)('let = ;')", "SyntaxError", source::Fault.SyntaxError);
    roundtrip("decodeURIComponent('%')", "URIError", source::Fault.URIError);
}
