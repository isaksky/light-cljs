import std;
import binary;
import .numeric_loop;
import .jit_plan;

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
struct Fixup { at: i64, condition: i64 }
fn body_op(out: u8[>..]&, exits: Fixup[..128]&, inst: jit::Operation) -> bool {
    let a = fp(inst.a); let b = fp(inst.b); let dst = fp(inst.result);
    match inst.op {
        Add => { operation(out, fadd, dst, a, b); },
        Sub => { operation(out, fsub, dst, a, b); },
        Mul => { operation(out, fmul, dst, a, b); },
        Div => { operation(out, fdiv, dst, a, b); },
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
fn encode(body: const jit::Body&, out: u8[>..]&) -> bool {
    var exits: Fixup[..128] = [];
    emit(out, bti_c); emit(out, clear_count); emit(out, load_zero); emit(out, load_one);
    for input in body.loads { emit(out, load | (input.slot << 10) | fp(input.reg)); }
    let header = out.len;
    for op in body.ops { if !body_op(out, exits, op) { return false; } }
    for move in body.moves { operation(out, fmov, fp(move.dst), fp(move.src)); }
    emit(out, inc_count); emit(out, cmp_limit); emit(out, jump(header - out.len, lo));
    for fix in exits {
        let instruction = jump(out.len - fix.at, fix.condition);
        for i in 4 { out[fix.at + i] = (instruction >> (i * 8)) as! u8; }
    }
    for save in body.saves { emit(out, store | (save.slot << 10) | fp(save.reg)); }
    emit(out, return_count); emit(out, ret);
    return out.len <= jit::max_code_bytes;
}
