import std;
import binary;
import .numeric_loop;
import .jit_plan;
import .export_schema;

namespace x64;

// System V AMD64 leaf. rdi points to the number bank, rsi is the limit,
// rax is the number of completed iterations. All XMM registers are volatile.
// Only baseline SSE2 instructions. Indexed reads add a checked, scaled index.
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
let r10:         i64   = 10;
let inc_r10d:    u8[3] = [0x41, 0xff, 0xc2];
let dec_r10d:    u8[3] = [0x41, 0xff, 0xca];
let inc_count:   u8[3] = [0x48, 0xff, 0xc0];
let cmp_limit:   u8[3] = [0x48, 0x39, 0xf0];
let ret:         u8    = 0xc3;
fn xmm(r: i64) -> i64 {
    assert(r >= 0 && (r < available || r == jit::scratch));
    return if r == jit::scratch { temporary } else { r };
}
fn register(out: u8[>..]&, prefix: u8, opcode: u8, dst: i64, src: i64, wide: bool = false) {
    out.push(prefix);
    if wide || dst >= 8 || src >= 8 { out.push(((if wide { 0x48 } else { 0x40 }) | ((dst >> 3) << 2) | (src >> 3)) as u8); }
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
// The two integer operands use edx and ecx. A signed 64-bit conversion
// allows fractions and values outside int32. CVTTSD2SI returns INT64_MIN
// for out-of-range or nonfinite inputs. Subtracting one overflows only
// for that sentinel (and for the valid -2^63, which can retry as well).
let cvttsd2si:   u8    = 0x2c;
let cvtsi2sd:    u8    = 0x2a;
let overflow:    u8    = 0x80;
let rcx:         i64   = 1;
let rdx:         i64   = 2;
let r8:          i64   = 8;
let skip_retry:  u8[2] = [0xeb, 0x03];
let retry_count: u8[3] = [0x48, 0xf7, 0xd0];

fn truncate_word(out: u8[>..]&, retries: i64[..642]&, dst: i64, src: i64) {
    register(out, scalar, cvttsd2si, dst, src, true);
    out.append([0x48, 0x83, (0xf8 | dst) as u8, 1]);
    retries.push(branch(out, overflow));
}
fn logical(out: u8[>..]&, retries: i64[..642]&, op: i64, dst: i64, a: i64, b: i64) -> bool {
    truncate_word(out, retries, rdx, a); truncate_word(out, retries, rcx, b);
    match op {
        opcode::BitAnd => { out.append([0x21, 0xca]); },
        opcode::BitOr => { out.append([0x09, 0xca]); },
        opcode::BitXor => { out.append([0x31, 0xca]); },
        opcode::Shl => { out.append([0xd3, 0xe2]); },
        opcode::Sar => { out.append([0xd3, 0xfa]); },
        opcode::UShr => {
            // Zero-extend even for a zero shift, then convert as int64.
            out.append([0x89, 0xd2, 0xd3, 0xea]);
        },
        _ => { return false; },
    }
    register(out, scalar, cvtsi2sd, dst, rdx, op == opcode::UShr);
    return true;
}
fn exact_word(out: u8[>..]&, retries: i64[..642]&, dst: i64, src: i64) {
    register(out, scalar, cvttsd2si, dst, src);
    register(out, scalar, cvtsi2sd, temporary, dst);
    register(out, packed, ucomisd, temporary, src);
    retries.push(branch(out, unequal)); retries.push(branch(out, parity));
}
fn remainder(out: u8[>..]&, retries: i64[..642]&, dst: i64, a: i64, b: i64) {
    exact_word(out, retries, r8, a); exact_word(out, retries, rcx, b);
    out.append([0x85, 0xc9]); retries.push(branch(out, equal));
    // Keep the count in r9 during IDIV. Sign-extend both int32 operands
    // before division, so INT_MIN / -1 is representable and cannot trap.
    out.append([0x49, 0x89, 0xc1, 0x49, 0x63, 0xc0, 0x48, 0x63, 0xc9]);
    out.append([0x48, 0x99, 0x48, 0xf7, 0xf9, 0x4c, 0x89, 0xc8]);
    // Select dividend * 0 for a zero remainder to preserve negative zero.
    // Keep the converted value separate until after the last read of a.
    register(out, scalar, cvtsi2sd, temporary, rdx);
    out.append([0x85, 0xd2]);
    let nonzero = branch(out, unequal);
    copy(out, temporary, a); register(out, scalar, mulsd, temporary, zero);
    resolve(out, nonzero, out.len); copy(out, dst, temporary);
}
fn body_op(out: u8[>..]&, exits: i64[..256]&, retries: i64[..642]&, inst: jit::Operation, counter: i64) -> bool {
    let a = xmm(inst.a); let b = xmm(inst.b); let dst = xmm(inst.result);
    match inst.op {
        Add => { arithmetic(out, addsd, dst, a, b); },
        Sub => { arithmetic(out, subsd, dst, a, b); },
        Mul => { arithmetic(out, mulsd, dst, a, b); },
        Div => { arithmetic(out, divsd, dst, a, b); },
        Bitwise => { return logical(out, retries, inst.selector, dst, a, b); },
        Rem => { remainder(out, retries, dst, a, b); },
        Element, Index => {
            if inst.selector <= 0 || inst.offset < jit::table_base ||
                inst.offset + inst.selector > 65535 { return false; }
            if inst.a == counter { out.append([0x44, 0x89, 0xd1]); } // mov ecx, r10d
            if inst.masked {
                if inst.a != counter { truncate_word(out, retries, rcx, a); }
                // and ecx, bound - 1
                out.append([0x81, 0xe1]); binary::write_u32le(out, (inst.selector - 1) as u32);
            } else {
                if inst.a != counter { exact_word(out, retries, rcx, a); }
                // cmp ecx, bound. Reject negatives as unsigned.
                out.append([0x81, 0xf9]); binary::write_u32le(out, inst.selector as u32);
                exits.push(branch(out, above_equal));
            }
            // movsd xmmN, [rdi + rcx*8 + displacement]
            out.push(scalar); if dst >= 8 { out.push(0x44); }
            out.append([0x0f, load, (0x84 | ((dst & 7) << 3)) as u8, 0xcf]);
            binary::write_u32le(out, (inst.offset * 8) as u32);
        },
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
// Five volatile registers besides the common ABI and the shift count
// in rcx. The allocator can shorten the lifetimes of invariant inputs
// before falling back to the floating-point leaf.
let word_registers: i64 = 5;
fn gp(r: i64) -> i64 {
    assert(r >= 0 && (r < word_registers || r == jit::scratch));
    if r == jit::scratch { return rcx; }
    return if r == 0 { rdx } else { r + 7 };
}
fn word_register(out: u8[>..]&, opcode: u8, dst: i64, src: i64, wide: bool = true) {
    if wide || src >= 8 || dst >= 8 { out.push(((if wide { 0x48 } else { 0x40 }) | ((src >> 3) << 2) | (dst >> 3)) as u8); }
    out.push(opcode); out.push((0xc0 | ((src & 7) << 3) | (dst & 7)) as u8);
}
fn word_copy(out: u8[>..]&, dst: i64, src: i64) {
    if dst != src { word_register(out, 0x89, dst, src); }
}
fn input_load(out: u8[>..]&, r: i64, slot: i64, words: bool) {
    if !words { access(out, load, xmm(r), slot); return; }
    if slot >= jit::output_base { return; }
    // cvttsd2si r64, [rdi + displacement]
    let dst = gp(r);
    out.push(scalar); out.push(if dst >= 8 { 0x4c } else { 0x48 });
    out.append([0x0f, cvttsd2si, (0x87 | ((dst & 7) << 3)) as u8]);
    binary::write_u32le(out, (slot * 8) as u32);
}
fn word_op(out: u8[>..]&, exits: i64[..256]&, op: jit::Operation) -> bool {
    let dst = gp(op.result); let a = gp(op.a); let b = gp(op.b);
    match op.op {
        Inc, Dec => {
            word_copy(out, dst, a);
            // add/sub r64, 1
            word_register(out, 0x83, dst, if op.op == source::LoopOp.Inc { 0 } else { 5 });
            out.push(1);
        },
        Element, Index => {
            if op.masked {
                word_register(out, 0x89, rcx, a, false);
                out.append([0x81, 0xe1]); binary::write_u32le(out, (op.selector - 1) as u32);
            } else {
                word_register(out, 0x81, a, 7); // cmp r64, bound
                binary::write_u32le(out, op.selector as u32);
                exits.push(branch(out, above_equal));
                word_copy(out, rcx, a);
            }
            // cvttsd2si r64, [rdi + rcx*8 + displacement]
            out.push(scalar); out.push(if dst >= 8 { 0x4c } else { 0x48 });
            out.append([0x0f, cvttsd2si, (0x84 | ((dst & 7) << 3)) as u8, 0xcf]);
            binary::write_u32le(out, (op.offset * 8) as u32);
        },
        Add, Sub, Bitwise => {
            let bits = op.op == source::LoopOp.Bitwise;
            let shift: i64 = if !bits { 0 } else {
                match op.selector { opcode::Shl => 4, opcode::UShr => 5, opcode::Sar => 7, _ => 0 }
            };
            if shift != 0 {
                // Preserve the count before overwriting either input.
                // Explicitly zero-extend even for an unsigned shift by 0.
                word_register(out, 0x89, rcx, b, false);
                if op.selector == opcode::UShr { word_register(out, 0x89, dst, a, false); }
                else { word_copy(out, dst, a); }
                word_register(out, 0xd3, dst, shift, false);
            } else {
                let code: u8 = if !bits { if op.op == source::LoopOp.Add { 0x01 } else { 0x29 } } else {
                    match op.selector { opcode::BitAnd => 0x21, opcode::BitOr => 0x09, opcode::BitXor => 0x31, _ => 0 }
                };
                if code == 0 { return false; }
                let tmp = if dst == b && dst != a { rcx } else { dst };
                word_copy(out, tmp, a);
                word_register(out, code, tmp, b, !bits);
                word_copy(out, dst, tmp);
            }
            if bits && op.selector != opcode::UShr { word_register(out, 0x63, dst, dst); } // movsxd
        },
        Eq, Lt, Le, Gt, Ge => {
            word_register(out, 0x39, a, b); // cmp r64, r64
            let cond: u8 = match op.op { Eq => equal, Lt => 0x8c, Le => 0x8e, Gt => 0x8f, _ => 0x8d };
            exits.push(branch(out, if op.use == jit::Use.Require { cond ^ 1 } else { cond }));
        },
        _ => { return false; },
    }
    return true;
}
fn encode(body: const jit::Body&, out: u8[>..]&, words: bool = false) -> bool {
    var exits:   i64[..256] = [];
    var retries: i64[..642] = [];
    out.append(endbr64); out.append(clear_count);
    if !words {
        register(out, packed, xorpd, zero, zero);
        access(out, load, one, jit::one_slot);
    }
    for input in body.loads { input_load(out, input.reg, input.slot, words); }
    if body.counter >= 0 { exact_word(out, retries, r10, xmm(body.counter)); }
    let header = out.len;
    var next: i64 = 0;
    for op, i in body.ops {
        while next < body.reloads.len && body.reloads[next].at == i {
            let input = body.reloads[next];
            input_load(out, input.reg, input.slot, words);
            next += 1;
        }
        if words { if !word_op(out, exits, op) { return false; } }
        else if !body_op(out, exits, retries, op, body.counter) { return false; }
    }
    // XMM1..15 are volatile and unused by the integer leaf. Snapshot
    // write-only locals after the last guard and before parallel copies.
    for output, i in body.outputs { register(out, packed, 0x6e, i + 1, gp(output.reg), true); } // movq xmm, r64
    for move in body.moves {
        if words { word_copy(out, gp(move.dst), gp(move.src)); }
        else { copy(out, xmm(move.dst), xmm(move.src)); }
    }
    if body.counter >= 0 {
        if body.descending { out.append(dec_r10d); } else { out.append(inc_r10d); }
    }
    out.append(inc_count); out.append(cmp_limit);
    let back = branch(out, below); resolve(out, back, header);
    if retries.len > 0 {
        out.append(skip_retry);
        for pos in retries { resolve(out, pos, out.len); }
        out.append(retry_count);
    }
    for pos in exits { resolve(out, pos, out.len); }
    for save in body.saves {
        if words {
            register(out, scalar, cvtsi2sd, 0, gp(save.reg), true);
            access(out, store, 0, save.slot);
        } else { access(out, store, xmm(save.reg), save.slot); }
    }
    for output, i in body.outputs {
        register(out, packed, 0x7e, i + 1, rdx, true); // movq r64, xmm
        register(out, scalar, cvtsi2sd, 0, rdx, true);
        access(out, store, 0, output.slot);
    }
    out.push(ret);
    return out.len <= jit::max_code_bytes;
}
