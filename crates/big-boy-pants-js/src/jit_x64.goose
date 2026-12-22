import std;
import binary;
import .numeric_loop;
import .jit_plan;

namespace x64;

// System V AMD64 leaf. rdi points to the number bank, rsi is the limit,
// rax is the number of completed iterations. All XMM registers are volatile.
// Only baseline SSE2 instructions. Each access is a scalar base+disp32.
let available:   i64   = 13;
let temporary:   i64   = 13;
let zero:        i64   = 14;
let one:         i64   = 15;
let scalar:      u8    = 0xf2;
let packed:      u8    = 0x66;
let load:        u8    = 0x10;
let store:       u8    = 0x11;
let movapd:      u8    = 0x28;
let ucomisd:     u8    = 0x2e;
let andpd:       u8    = 0x54;
let xorpd:       u8    = 0x57;
let addsd:       u8    = 0x58;
let mulsd:       u8    = 0x59;
let subsd:       u8    = 0x5c;
let divsd:       u8    = 0x5e;
let cmpsd:       u8    = 0xc2;
let below:       u8    = 0x82;
let above_equal: u8    = 0x83;
let equal:       u8    = 0x84;
let unequal:     u8    = 0x85;
let above:       u8    = 0x87;
let parity:      u8    = 0x8a;
let endbr64:     u8[4] = [0xf3, 0x0f, 0x1e, 0xfa];
let clear_count: u8[2] = [0x31, 0xc0];
let inc_count:   u8[3] = [0x48, 0xff, 0xc0];
let cmp_limit:   u8[3] = [0x48, 0x39, 0xf0];
let ret:         u8    = 0xc3;
fn xmm(r: i64) -> i64 {
    assert(r >= 0 && (r < available || r == jit::scratch));
    return if r == jit::scratch { temporary } else { r };
}
fn register(out: u8[>..]&, prefix: u8, opcode: u8, dst: i64, src: i64) {
    out.push(prefix);
    if dst >= 8 || src >= 8 { out.push((0x40 | ((dst >> 3) << 2) | (src >> 3)) as u8); }
    out.push(0x0f); out.push(opcode);
    out.push((0xc0 | ((dst & 7) << 3) | (src & 7)) as u8);
}
fn access(out: u8[>..]&, opcode: u8, r: i64, slot: i64) {
    out.push(scalar);
    if r >= 8 { out.push(0x44); }
    out.push(0x0f); out.push(opcode);
    out.push((0x87 | ((r & 7) << 3)) as u8);
    binary::write_u32le(out, (slot * 8) as u32);
}
fn copy(out: u8[>..]&, dst: i64, src: i64) {
    if src != dst { register(out, packed, movapd, dst, src); }
}
// SSE2 has two-address instructions. The allocator may reuse the last
// use of the right operand, even for noncommutative operations.
fn arithmetic(out: u8[>..]&, opcode: u8, dst: i64, a: i64, b: i64) {
    let target = if dst == b && a != b { temporary } else { dst };
    copy(out, target, a);
    register(out, scalar, opcode, target, b);
    copy(out, dst, target);
}
fn branch(out: u8[>..]&, cond: u8) -> i64 {
    out.push(0x0f); out.push(cond);
    let pos = out.len; binary::write_u32le(out, 0); return pos;
}
fn resolve(out: u8[>..]&, pos: i64, target: i64) {
    let delta = (target - pos - 4) as i32;
    for i in 4 { out[pos + i] = (delta >> (i * 8)) as! u8; }
}
fn compare(out: u8[>..]&, exits: i64[..256]&, inst: jit::Operation) {
    if inst.use == jit::Use.Value {
        let swap = inst.op == source::LoopOp.Gt || inst.op == source::LoopOp.Ge;
        copy(out, temporary, if swap { inst.b } else { inst.a });
        register(out, scalar, cmpsd, temporary, if swap { inst.a } else { inst.b });
        out.push(match inst.op { Eq => 0, Lt, Gt => 1, _ => 2 });
        register(out, packed, andpd, temporary, one); copy(out, inst.result, temporary);
        return;
    }
    // JA and JAE are both false when unordered. Equality must separately
    // exclude the parity flag because unordered also sets the zero flag.
    let reverse = inst.op == source::LoopOp.Lt || inst.op == source::LoopOp.Le;
    register(out, packed, ucomisd, if reverse { inst.b } else { inst.a }, if reverse { inst.a } else { inst.b });
    var skip: i64 = -1;
    if inst.op == source::LoopOp.Eq {
        let unordered = branch(out, parity);
        if inst.use == jit::Use.Require { exits.push(unordered); } else { skip = unordered; }
    }
    let cond = match inst.op { Eq => equal, Gt, Lt => above, _ => above_equal };
    exits.push(branch(out, if inst.use == jit::Use.Require { cond ^ 1 } else { cond }));
    if skip >= 0 { resolve(out, skip, out.len); }
}
fn body_op(out: u8[>..]&, exits: i64[..256]&, inst: jit::Operation) -> bool {
    let a = xmm(inst.a); let b = xmm(inst.b); let dst = xmm(inst.result);
    match inst.op {
        Add => { arithmetic(out, addsd, dst, a, b); },
        Sub => { arithmetic(out, subsd, dst, a, b); },
        Mul => { arithmetic(out, mulsd, dst, a, b); },
        Div => { arithmetic(out, divsd, dst, a, b); },
        Inc => { arithmetic(out, addsd, dst, a, one); },
        Dec => { arithmetic(out, subsd, dst, a, one); },
        Not => { arithmetic(out, subsd, dst, one, a); },
        Neg => {
            access(out, load, temporary, jit::one_slot + 1);
            copy(out, dst, a); register(out, packed, xorpd, dst, temporary);
        },
        Select => {
            register(out, packed, ucomisd, xmm(inst.selector), zero);
            copy(out, temporary, a);
            let skip = branch(out, unequal); copy(out, temporary, b);
            resolve(out, skip, out.len); copy(out, dst, temporary);
        },
        GuardTrue, GuardFalse => {
            register(out, packed, ucomisd, a, zero);
            exits.push(branch(out, if inst.op == source::LoopOp.GuardTrue { equal } else { unequal }));
        },
        Eq, Lt, Le, Gt, Ge => { compare(out, exits, inst); },
        _ => { return false; },
    }
    return true;
}
fn encode(body: const jit::Body&, out: u8[>..]&) -> bool {
    var exits: i64[..256] = [];
    out.append(endbr64); out.append(clear_count);
    register(out, packed, xorpd, zero, zero);
    access(out, load, one, jit::one_slot);
    for input in body.loads { access(out, load, xmm(input.reg), input.slot); }
    let header = out.len;
    for op in body.ops { if !body_op(out, exits, op) { return false; } }
    for move in body.moves { copy(out, xmm(move.dst), xmm(move.src)); }
    out.append(inc_count); out.append(cmp_limit);
    let back = branch(out, below); resolve(out, back, header);
    for pos in exits { resolve(out, pos, out.len); }
    for save in body.saves { access(out, store, xmm(save.reg), save.slot); }
    out.push(ret);
    return out.len <= jit::max_code_bytes;
}
