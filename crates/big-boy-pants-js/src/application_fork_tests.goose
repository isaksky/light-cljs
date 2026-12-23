import std;
import .application_fork;
import .session_common;
import .buffers;
import .export_schema;

// A decoded prefix and a variable suffix exercise both peak phases.
fn body(c: source::Code&, pairs: i64) {
    c.functions.push(source::Function { start: c.ins.len as u32, count: (2 * pairs) as u32, constants: 0, children: 0, params: 0, locals: 0, captures: 0, strict: true });
    var ops: source::Op[>..] = [];
    for i in pairs {
        ops.push(source::Op { code: opcode::Undefined, arg: 0, offset: (2 * i) as u32, start: 0, end: 0, depth: 0 });
        let op = if i + 1 == pairs { opcode::Return } else { opcode::Pop };
        ops.push(source::Op { code: op as u8, arg: 0, offset: (2 * i + 1) as u32, start: 0, end: 0, depth: 1 });
    }
    source::install_ops(c, ops);
}

fn boundary(pairs: i64) {
    var c = source::Code {};
    body(c, 1); c.valid = true; c.cold.push(0);
    var h = source::Heap { code: c };
    assert(source::initialize(h));
    let entry = source::closure(h, 0, []);
    var lex = source::js_undefined();
    let roots = forks::bindings(entry, lex);
    let base = snapshot::heap_ends(h, roots);
    let top = source::tops(h);
    h.image = top; h.limits.nodes = 1;
    body(c, pairs);
    assert(source::new_buffer(h, 8192).is_object());
    h.buffer_data.push(1);
    var sites: source::TemplateSite[>..] = [];
    var wire:  u8[>..]                   = [];
    assert(forks::encode(h, entry, lex, sites, base, 4194304, 4194304, wire));
    let n = snapshot::heap_ends(h, roots);
    let decoded = (bytes_of([source::Ins.Pop]).len + 1 + bytes_of([source::DeepDepth {}]).len + 8) * 2 * pairs + 4 + bytes_of([source::SpanMeta {}]).len;
    let validation = forks::validation_bytes(n);
    assert((decoded > validation) == (pairs > 1));

    // Dirty receiver. Even truncating to the common prefix is destructive.
    h.nodes.resize(top.nodes); h.buffer_data.clear(); h.buffer_end = 0;
    body(c, 1);
    let prior = h.identity;
    let old = table_bytes(c, h);
    let frame = 7 + wire.len;
    let grant = old + frame + forks::scratch + 8 + wire.len + 8191 + max(validation, decoded);
    assert(!forks::install(wire, c, h, entry, lex, sites, base, grant - 1));
    assert(h.fault == source::Fault.MemoryLimit && h.identity == prior && table_bytes(c, h) == old);
    assert(c.ins.len == n[4] + 2 && c.functions.len == 3);
    h.fault = source::Fault.None;
    // The buffer needs the only node above the image. Reserve it on the receiver.
    assert(n[6] == top.nodes + h.limits.nodes);
    source::reserve_rows(h, 1, 0, 0, 0);
    assert(!forks::install(wire, c, h, entry, lex, sites, base, 4194304));
    assert(h.fault == source::Fault.None && h.identity == prior && table_bytes(c, h) == old);
    assert(c.ins.len == n[4] + 2 && c.functions.len == 3 && h.nodes.len == top.nodes);
    h.image = top;
    assert(forks::install(wire, c, h, entry, lex, sites, base, grant));
    assert(h.identity != prior && h.buffer_end == 8192 && c.ins.len == n[4] && c.functions.len == 2);
    // Corrupt body remains a hard validation failure, even with ample room.
    assert(!forks::install(wire[..^1], c, h, entry, lex, sites, base, 4194304));
    assert(h.fault == source::Fault.None);
}

fn main() {
    let limits = source::Limits { nodes: 1, values: 1, properties: 1, units: 2, shapes: 2, conts: 1 };
    let top = source::Tops { nodes: 1, values: 1, properties: 1, units: 1, latin1: 1, shapes: 1, accessors: 1, conts: 1 };
    var n: i64[28] = [2; 28];
    assert(forks::rows_fit(n, top, limits));
    for i in [6, 7, 8, 9, 15, 16, 17, 18, 20] {
        n[i] += 1;
        assert(!forks::rows_fit(n, top, limits));
        n[i] -= 1;
    }
    boundary(1); boundary(512);
    print("project restore grant and allocator boundaries passed");
}
