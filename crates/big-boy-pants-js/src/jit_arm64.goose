import std;
import binary;
import .numeric_loop;
import .jit_plan;
import .export_schema;

namespace arm64;

// AAPCS64 leaf. x0 points to the number bank, x1 is the positive iteration
// limit and x2 counts completed iterations. Never touch v8-v15 or the stack.
// The fields below are the fixed bits of A64 scalar double instructions.
let available:    i64 = 21;
let zero:         i64 = 30;
let one:          i64 = 31;
let bti_c:        i64 = 0xd503245f;
let clear_count:  i64 = 0xaa1f03e2;
let inc_count:    i64 = 0x91000442;
let cmp_limit:    i64 = 0xeb01005f;
let return_count: i64 = 0xaa0203e0;
let ret:          i64 = 0xd65f03c0;
let load:         i64 = 0xfd400000;
let store:        i64 = 0xfd000000;
let load_zero:    i64 = 0x9e6703fe;
let load_one:     i64 = 0x1e6e101f;
let fadd:         i64 = 0x1e602800;
let fsub:         i64 = 0x1e603800;
let fmul:         i64 = 0x1e600800;
let fdiv:         i64 = 0x1e601800;
let fneg:         i64 = 0x1e614000;
let fmov:         i64 = 0x1e604000;
let fcmp:         i64 = 0x1e602000;
let fcsel:        i64 = 0x1e600c00;
let branch:       i64 = 0x54000000;
let eq:           i64 = 0;
let ne:           i64 = 1;
let lo:           i64 = 3;
let mi:           i64 = 4;
let ls:           i64 = 9;
let ge:           i64 = 10;
let gt:           i64 = 12;

fn fp(r: i64) -> i64 {
    assert(r >= 0 && r <= jit::scratch);
    return if r < 8 { r } else { r + 8 };
}
fn emit(out: u8[>..]&, word: i64) { binary::write_u32le(out, word as u32); }
fn operation(out: u8[>..]&, word: i64, dst: i64, a: i64, b: i64 = 0) {
    emit(out, word | dst | (a << 5) | (b << 16));
}
fn jump(delta: i64, condition: i64) -> i64 {
    assert(delta % 4 == 0 && delta >= -1048576 && delta < 1048576);
    return branch | (((delta >> 2) & 0x7ffff) << 5) | condition;
}
// A local conversion miss leaves the completed count complemented.
// The normal path jumps past the MVN to the shared output stores.
let skip_retry:  i64 = 0x14000002;
let retry_count: i64 = 0xaa2203e2;
let fmov_to_x:   i64 = 0x9e660000;
let exponent_x5: i64 = 0xd374f8a5; // ubfx x5, x5, #52, #11
let cmp_exp63:   i64 = 0xf110f8bf; // cmp x5, #1086
let fcvtzs_x:    i64 = 0x9e780000;
let fcvtzs_w:    i64 = 0x1e780000;
let scvtf_w:     i64 = 0x1e620000;
let ucvtf_w:     i64 = 0x1e630000;
let cmp_zero_w:  i64 = 0x7100001f;
let sdiv_w:      i64 = 0x1ac00c00;
let msub_w:      i64 = 0x1b008000;
let hs:          i64 = 2;

struct Fixup { at: i64, condition: i64, retry: bool = false }
fn retry_if(out: u8[>..]&, exits: Fixup[..385]&, condition: i64) {
    exits.push(Fixup { at: out.len, condition: condition, retry: true });
    emit(out, branch);
}
// Truncate in 64 bits before using the low word. FCVTZS saturates at
// the boundary, so check the biased exponent before trusting the result.
fn truncate_word(out: u8[>..]&, exits: Fixup[..385]&, dst: i64, src: i64) {
    operation(out, fmov_to_x, 5, src);
    emit(out, exponent_x5); emit(out, cmp_exp63); retry_if(out, exits, hs);
    operation(out, fcvtzs_x, dst, src);
}
fn logical_bits(op: i64) -> i64 {
    return match op {
        opcode::BitAnd => 0x0a000000, opcode::BitOr => 0x2a000000, opcode::BitXor => 0x4a000000,
        opcode::Shl => 0x1ac02000, opcode::Sar => 0x1ac02800, opcode::UShr => 0x1ac02400,
        _ => 0,
    };
}
fn logical(out: u8[>..]&, exits: Fixup[..385]&, op: i64, dst: i64, a: i64, b: i64) -> bool {
    let word = logical_bits(op);
    if word == 0 { return false; }
    truncate_word(out, exits, 3, a);
    truncate_word(out, exits, 4, b);
    operation(out, word, 3, 3, 4);
    operation(out, if op == opcode::UShr { ucvtf_w } else { scvtf_w }, dst, 3);
    return true;
}
fn exact_word(out: u8[>..]&, exits: Fixup[..385]&, dst: i64, src: i64) {
    operation(out, fcvtzs_w, dst, src);
    operation(out, scvtf_w, fp(jit::scratch), dst);
    operation(out, fcmp, 0, fp(jit::scratch), src);
    retry_if(out, exits, ne); // includes unordered
}
fn remainder(out: u8[>..]&, exits: Fixup[..385]&, dst: i64, a: i64, b: i64) {
    exact_word(out, exits, 3, a); exact_word(out, exits, 4, b);
    operation(out, cmp_zero_w, 0, 4); retry_if(out, exits, eq);
    // w3 - (w3 / w4) * w4. The low word is also zero for INT_MIN % -1.
    operation(out, sdiv_w, 5, 3, 4);
    operation(out, msub_w | (3 << 10), 3, 5, 4);
    operation(out, cmp_zero_w, 0, 3);
    // Remainder zero inherits the dividend's sign, even when a == dst.
    operation(out, fmul, fp(jit::scratch), a, zero);
    operation(out, scvtf_w, dst, 3);
    operation(out, fcsel | (eq << 12), dst, fp(jit::scratch), dst);
}
// movz w4, #imm16, cmp w3, w4, add w3, w3, w4, ldr dN, [x0, w3, uxtw #3].
let constant_w4:  i64 = 0x52800004;
let cmp_w3_w4:    i64 = 0x6b04007f;
let add_w3_w4:    i64 = 0x0b040063;
let indexed_load: i64 = 0xfc635800;
let mask_w3:      i64 = 0x12000003; // and w3, wN, #low_bits
let inc_w6:       i64 = 0x110004c6;
let dec_w6:       i64 = 0x510004c6;
let copy_w6:      i64 = 0x2a0603e3; // mov w3, w6
fn body_op(out: u8[>..]&, exits: Fixup[..385]&, inst: jit::Operation, counter: i64) -> bool {
    let a = fp(inst.a); let b = fp(inst.b); let dst = fp(inst.result);
    match inst.op {
        Add => { operation(out, fadd, dst, a, b); },
        Sub => { operation(out, fsub, dst, a, b); },
        Mul => { operation(out, fmul, dst, a, b); },
        Div => { operation(out, fdiv, dst, a, b); },
        Bitwise => { return logical(out, exits, inst.selector, dst, a, b); },
        Rem => { remainder(out, exits, dst, a, b); },
        Element, Index => {
            if inst.selector <= 0 || inst.offset < jit::table_base ||
                inst.offset + inst.selector > 65535 { return false; }
            if inst.masked {
                if inst.a != counter { truncate_word(out, exits, 3, a); }
                let index = if inst.a == counter { 6 } else { 3 };
                let width = ctz(inst.selector as u64);
                emit(out, mask_w3 | (index << 5) | ((width - 1) << 10));
            } else {
                if inst.a == counter { emit(out, copy_w6); } else { exact_word(out, exits, 3, a); }
                emit(out, constant_w4 | (inst.selector << 5)); emit(out, cmp_w3_w4);
                // Unsigned comparison rejects negative indices too.
                exits.push(Fixup { at: out.len, condition: hs }); emit(out, branch);
            }
            emit(out, constant_w4 | (inst.offset << 5)); emit(out, add_w3_w4);
            emit(out, indexed_load | dst);
        },
        Inc => { operation(out, fadd, dst, a, one); },
        Dec => { operation(out, fsub, dst, a, one); },
        Neg => { operation(out, fneg, dst, a); },
        Not => { operation(out, fsub, dst, one, a); },
        Select => {
            operation(out, fcmp, 0, fp(inst.selector), zero);
            operation(out, fcsel | (ne << 12), dst, a, b);
        },
        GuardTrue, GuardFalse => {
            operation(out, fcmp, 0, a, zero);
            exits.push(Fixup { at: out.len, condition: if inst.op == source::LoopOp.GuardTrue { eq } else { ne } });
            emit(out, branch);
        },
        Eq, Lt, Le, Gt, Ge => {
            // MI and LS exclude the unordered FCMP result (NZCV = 0011).
            let cond = match inst.op { Eq => eq, Lt => mi, Le => ls, Gt => gt, _ => ge };
            operation(out, fcmp, 0, a, b);
            if inst.use == jit::Use.Value {
                operation(out, fcsel | (cond << 12), dst, one, zero);
            } else {
                exits.push(Fixup { at: out.len, condition: if inst.use == jit::Use.Require { cond ^ 1 } else { cond } });
                emit(out, branch);
            }
        },
        _ => { return false; },
    }
    return true;
}
// The integer leaf keeps x0, x1, x2 for the common ABI and uses
// x3-x14 for values. x15 breaks cycles in the parallel assignment.
let word_registers: i64 = 12;
fn gp(r: i64) -> i64 {
    assert(r >= 0 && (r < word_registers || r == jit::scratch));
    return if r == jit::scratch { 15 } else { 3 + r };
}
fn input_load(out: u8[>..]&, r: i64, slot: i64, words: bool) {
    if words {
        if slot >= jit::output_base { return; }
        emit(out, load | (slot << 10));
        operation(out, fcvtzs_x, gp(r), 0);
    } else { emit(out, load | (slot << 10) | fp(r)); }
}
fn word_op(out: u8[>..]&, exits: Fixup[..385]&, op: jit::Operation) -> bool {
    let a = gp(op.a); let b = gp(op.b); let dst = gp(op.result);
    match op.op {
        Add => { operation(out, 0x8b000000, dst, a, b); },
        Sub => { operation(out, 0xcb000000, dst, a, b); },
        Inc => { operation(out, 0x91000400, dst, a); },
        Dec => { operation(out, 0xd1000400, dst, a); },
        Element, Index => {
            // x16 and x17 are volatile temporaries in this leaf. Check
            // the full-width index before narrowing it to an array offset.
            if op.masked {
                let width = ctz(op.selector as u64);
                operation(out, 0x12000000 | ((width - 1) << 10), 16, a);
            } else {
                emit(out, 0x52800011 | (op.selector << 5)); // mov w17, bound
                operation(out, 0xeb000000, 31, a, 17);
                exits.push(Fixup { at: out.len, condition: hs }); emit(out, branch);
                operation(out, 0xaa0003e0, 16, 0, a);
            }
            emit(out, 0x52800011 | (op.offset << 5)); // mov w17, offset
            emit(out, 0x0b110210); // add w16, w16, w17
            emit(out, 0xfc705800); // ldr d0, [x0, w16, uxtw #3]
            operation(out, fcvtzs_x, dst, 0);
        },
        Bitwise => {
            let bits = logical_bits(op.selector);
            if bits == 0 { return false; }
            operation(out, bits, dst, a, b);
            if op.selector != opcode::UShr { operation(out, 0x93407c00, dst, dst); } // sxtw
        },
        Eq, Lt, Le, Gt, Ge => {
            let cond = match op.op { Eq => eq, Lt => ge ^ 1, Le => gt ^ 1, Gt => gt, _ => ge };
            operation(out, 0xeb000000, 31, a, b); // cmp xA, xB
            exits.push(Fixup { at: out.len, condition: if op.use == jit::Use.Require { cond ^ 1 } else { cond } });
            emit(out, branch);
        },
        _ => { return false; },
    }
    return true;
}
fn encode(body: const jit::Body&, out: u8[>..]&, words: bool = false) -> bool {
    var exits: Fixup[..385] = [];
    emit(out, bti_c); emit(out, clear_count);
    if !words { emit(out, load_zero); emit(out, load_one); }
    for input in body.loads { input_load(out, input.reg, input.slot, words); }
    if body.counter >= 0 { exact_word(out, exits, 6, fp(body.counter)); }
    let header = out.len;
    var next: i64 = 0;
    for op, i in body.ops {
        while next < body.reloads.len && body.reloads[next].at == i {
            let input = body.reloads[next];
            input_load(out, input.reg, input.slot, words);
            next += 1;
        }
        if words { if !word_op(out, exits, op) { return false; } }
        else if !body_op(out, exits, op, body.counter) { return false; }
    }
    for move in body.moves {
        if words { operation(out, 0xaa0003e0, gp(move.dst), 0, gp(move.src)); } // mov xD, xS
        else { operation(out, fmov, fp(move.dst), fp(move.src)); }
    }
    if body.counter >= 0 { emit(out, if body.descending { dec_w6 } else { inc_w6 }); }
    emit(out, inc_count); emit(out, cmp_limit); emit(out, jump(header - out.len, lo));
    for fix in exits {
        if fix.retry { emit(out, skip_retry); emit(out, retry_count); break; }
    }
    for fix in exits {
        let target = if fix.retry { out.len - 4 } else { out.len };
        let instruction = jump(target - fix.at, fix.condition);
        for i in 4 { out[fix.at + i] = (instruction >> (i * 8)) as! u8; }
    }
    for save in body.saves {
        if words {
            operation(out, 0x9e620000, 0, gp(save.reg)); // scvtf d0, xN
            emit(out, store | (save.slot << 10));
        } else { emit(out, store | (save.slot << 10) | fp(save.reg)); }
    }
    emit(out, return_count); emit(out, ret);
    return out.len <= jit::max_code_bytes;
}
