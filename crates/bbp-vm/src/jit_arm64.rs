// Emitted from crates/big-boy-pants-js/src/jit_arm64.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Fixup {
    pub at: i64,
    pub condition: i64,
    pub retry: bool,
}
unsafe impl bbp_rt::Pod for Fixup {}
impl Default for Fixup {
    fn default() -> Self {
        Self {
            at: 0i64,
            condition: 0i64,
            retry: false,
        }
    }
}

pub const available: i64 = 21i64;
pub const zero: i64 = 30i64;
pub const one: i64 = 31i64;
pub const bti_c: i64 = 3573752927i64;
pub const clear_count: i64 = 2854159330i64;
pub const inc_count: i64 = 2432697410i64;
pub const cmp_limit: i64 = 3942711391i64;
pub const return_count: i64 = 2852258784i64;
pub const ret: i64 = 3596551104i64;
pub const load: i64 = 4248829952i64;
pub const store: i64 = 4244635648i64;
pub const load_zero: i64 = 2657551358i64;
pub const load_one: i64 = 510529567i64;
pub const fadd: i64 = 509618176i64;
pub const fsub: i64 = 509622272i64;
pub const fmul: i64 = 509609984i64;
pub const fdiv: i64 = 509614080i64;
pub const fneg: i64 = 509689856i64;
pub const fmov: i64 = 509624320i64;
pub const fcmp: i64 = 509616128i64;
pub const fcsel: i64 = 509611008i64;
pub const branch: i64 = 1409286144i64;
pub const eq: i64 = 0i64;
pub const ne: i64 = 1i64;
pub const lo: i64 = 3i64;
pub const mi: i64 = 4i64;
pub const ls: i64 = 9i64;
pub const ge: i64 = 10i64;
pub const gt: i64 = 12i64;
pub const skip_retry: i64 = 335544322i64;
pub const retry_count: i64 = 2854355938i64;
pub const fmov_to_x: i64 = 2657484800i64;
pub const exponent_x5: i64 = 3547658405i64;
pub const cmp_exp63: i64 = 4044421311i64;
pub const fcvtzs_x: i64 = 2658664448i64;
pub const fcvtzs_w: i64 = 511180800i64;
pub const scvtf_w: i64 = 509739008i64;
pub const ucvtf_w: i64 = 509804544i64;
pub const cmp_zero_w: i64 = 1895825439i64;
pub const sdiv_w: i64 = 448793600i64;
pub const msub_w: i64 = 453017600i64;
pub const hs: i64 = 2i64;
pub const constant_w4: i64 = 1384120324i64;
pub const cmp_w3_w4: i64 = 1795424383i64;
pub const add_w3_w4: i64 = 184811619i64;
pub const indexed_load: i64 = 4234369024i64;
pub const mask_w3: i64 = 301989891i64;
pub const inc_w6: i64 = 285213894i64;
pub const dec_w6: i64 = 1358955718i64;
pub const copy_w6: i64 = 705037283i64;
pub const word_registers: i64 = 12i64;

pub fn encode(body: &crate::jit_plan::Body, out: &mut bbp_rt::ArenaVec<u8>, words: bool) -> bool {
    let mut exits: bbp_rt::InlineVec<Fixup, 385> = bbp_rt::InlineVec::new();
    emit(out, 3573752927i64);
    emit(out, 2854159330i64);
    if !(words) {
        emit(out, 2657551358i64);
        emit(out, 510529567i64);
    }
    for &input in (body.loads)[..].iter() {
        { let _a0 = input.reg; let _a1 = input.slot; input_load(out, _a0, _a1, words) };
    }
    if (body.counter >= 0i64) {
        { let _a2 = fp(body.counter); exact_word(out, &mut exits, 6i64, _a2) };
    }
    let mut header: i64 = ((out).len() as i64);
    let mut next: i64 = 0i64;
    for (_i3, &op) in (body.ops)[..].iter().enumerate() {
        let i: i64 = _i3 as i64;
        while ((next < ((body.reloads).len() as i64)) && (body.reloads[(next) as usize].at == i)) {
            let mut input: crate::jit_plan::Reload = bbp_rt::idx_nobc(&(body.reloads)[..], (next) as usize);
            { let _a4 = input.reg; let _a5 = input.slot; input_load(out, _a4, _a5, words) };
            next = (next).wrapping_add(1i64);
        }
        if words {
            if !(word_op(out, &mut exits, op)) {
                return false;
            }
        } else if !({ let _a6 = body.counter; body_op(out, &mut exits, op, _a6) }) {
            return false;
        }
    }
    for &move_ in (body.moves)[..].iter() {
        if words {
            { let _a7 = gp(move_.dst); let _a8 = gp(move_.src); operation(out, 2852127712i64, _a7, 0i64, _a8) };
        } else {
            { let _a9 = fp(move_.dst); let _a10 = fp(move_.src); operation(out, 509624320i64, _a9, _a10, 0i64) };
        }
    }
    if (body.counter >= 0i64) {
        { let _a11 = if body.descending {
            1358955718i64
        } else { 285213894i64 }; emit(out, _a11) };
    }
    emit(out, 2432697410i64);
    emit(out, 3942711391i64);
    { let _a12 = jump((header).wrapping_sub(((out).len() as i64)), 3i64); emit(out, _a12) };
    for &fix in (exits)[..].iter() {
        if fix.retry {
            emit(out, 335544322i64);
            emit(out, 2854355938i64);
            break;
        }
    }
    for &fix in (exits)[..].iter() {
        let mut target: i64 = if fix.retry {
            (((out).len() as i64)).wrapping_sub(4i64)
        } else { ((out).len() as i64) };
        let mut instruction: i64 = jump((target).wrapping_sub(fix.at), fix.condition);
        for i in 0i64..(4i64) {
            { let _ix13 = ((fix.at).wrapping_add(i)) as usize; let _rhs14 = (((instruction).wrapping_shr(((i).wrapping_mul(8i64)) as u32)) as u8); out[_ix13] = _rhs14; }
        }
    }
    for &save in (body.saves)[..].iter() {
        if words {
            { let _a15 = gp(save.reg); operation(out, 2657222656i64, 0i64, _a15, 0i64) };
            { let _a16 = (4244635648i64 | (save.slot).wrapping_shl((10i64) as u32)); emit(out, _a16) };
        } else {
            { let _a17 = ((4244635648i64 | (save.slot).wrapping_shl((10i64) as u32)) | fp(save.reg)); emit(out, _a17) };
        }
    }
    emit(out, 2852258784i64);
    emit(out, 3596551104i64);
    return (((out).len() as i64) <= 4096i64);
}

pub fn emit(out: &mut bbp_rt::ArenaVec<u8>, word: i64) {
    { let _a0 = ((word) as u32); crate::gs_std_binary::write_u32le(out, _a0) };
}

pub fn input_load(out: &mut bbp_rt::ArenaVec<u8>, r: i64, slot: i64, words: bool) {
    if words {
        if (slot >= 128i64) {
            return;
        }
        { let _a0 = (4248829952i64 | (slot).wrapping_shl((10i64) as u32)); emit(out, _a0) };
        { let _a1 = gp(r); operation(out, 2658664448i64, _a1, 0i64, 0i64) };
    } else {
        { let _a2 = ((4248829952i64 | (slot).wrapping_shl((10i64) as u32)) | fp(r)); emit(out, _a2) };
    }
}

pub fn gp(r: i64) -> i64 {
    bbp_rt::goose_assert(((r >= 0i64) && ((r < 12i64) || (r == 21i64))), 183);
    return if (r == 21i64) {
        15i64
    } else { (3i64).wrapping_add(r) };
}

pub fn operation(out: &mut bbp_rt::ArenaVec<u8>, word: i64, dst: i64, a: i64, b: i64) {
    { let _a0 = (((word | dst) | (a).wrapping_shl((5i64) as u32)) | (b).wrapping_shl((16i64) as u32)); emit(out, _a0) };
}

pub fn fp(r: i64) -> i64 {
    bbp_rt::goose_assert(((r >= 0i64) && (r <= 21i64)), 43);
    return if (r < 8i64) {
        r
    } else { (r).wrapping_add(8i64) };
}

pub fn exact_word(out: &mut bbp_rt::ArenaVec<u8>, exits: &mut bbp_rt::InlineVec<Fixup, 385>, dst: i64, src: i64) {
    operation(out, 511180800i64, dst, src, 0i64);
    { let _a0 = fp(21i64); operation(out, 509739008i64, _a0, dst, 0i64) };
    { let _a1 = fp(21i64); operation(out, 509616128i64, 0i64, _a1, src) };
    retry_if(out, exits, 1i64);
}

pub fn retry_if(out: &mut bbp_rt::ArenaVec<u8>, exits: &mut bbp_rt::InlineVec<Fixup, 385>, condition: i64) {
    { let _pv0 = Fixup { at: ((out).len() as i64), condition: condition, retry: true, }; (exits).push(_pv0) };
    emit(out, 1409286144i64);
}

pub fn word_op(out: &mut bbp_rt::ArenaVec<u8>, exits: &mut bbp_rt::InlineVec<Fixup, 385>, mut op: crate::jit_plan::Operation) -> bool {
    let mut a: i64 = gp(op.a);
    let mut b: i64 = gp(op.b);
    let mut dst: i64 = gp(op.result);
    match op.op {
        crate::numeric_loop::LoopOp::Add => {
            operation(out, 2332033024i64, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Sub => {
            operation(out, 3405774848i64, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Inc => {
            operation(out, 2432697344i64, dst, a, 0i64);
        },
        crate::numeric_loop::LoopOp::Dec => {
            operation(out, 3506439168i64, dst, a, 0i64);
        },
        crate::numeric_loop::LoopOp::Element | crate::numeric_loop::LoopOp::Index => {
            if op.masked {
                let mut width: i64 = crate::gs_std_std::ctz(((op.selector) as u64));
                { let _a0 = (301989888i64 | ((width).wrapping_sub(1i64)).wrapping_shl((10i64) as u32)); operation(out, _a0, 16i64, a, 0i64) };
            } else {
                { let _a1 = (1384120337i64 | (op.selector).wrapping_shl((5i64) as u32)); emit(out, _a1) };
                operation(out, 3942645760i64, 31i64, a, 17i64);
                { let _pv2 = Fixup { at: ((out).len() as i64), condition: 2i64, retry: false, }; (exits).push(_pv2) };
                emit(out, 1409286144i64);
                operation(out, 2852127712i64, 16i64, 0i64, a);
            }
            { let _a3 = (1384120337i64 | (op.offset).wrapping_shl((5i64) as u32)); emit(out, _a3) };
            emit(out, 185664016i64);
            emit(out, 4235220992i64);
            operation(out, 2658664448i64, dst, 0i64, 0i64);
        },
        crate::numeric_loop::LoopOp::Bitwise => {
            let mut bits: i64 = logical_bits(op.selector);
            if (bits == 0i64) {
                return false;
            }
            operation(out, bits, dst, a, b);
            if (op.selector != 68i64) {
                operation(out, 2470476800i64, dst, dst, 0i64);
            }
        },
        crate::numeric_loop::LoopOp::Eq | crate::numeric_loop::LoopOp::Lt | crate::numeric_loop::LoopOp::Le | crate::numeric_loop::LoopOp::Gt | crate::numeric_loop::LoopOp::Ge => {
            let mut cond: i64 = match op.op {
                crate::numeric_loop::LoopOp::Eq => 0i64,
                crate::numeric_loop::LoopOp::Lt => 11i64,
                crate::numeric_loop::LoopOp::Le => 13i64,
                crate::numeric_loop::LoopOp::Gt => 12i64,
                _ => 10i64,
            };
            operation(out, 3942645760i64, 31i64, a, b);
            { let _pv4 = Fixup { at: ((out).len() as i64), condition: if (op.use_ == crate::jit_plan::Use::Require) {
                (cond ^ 1i64)
            } else { cond }, retry: false, }; (exits).push(_pv4) };
            emit(out, 1409286144i64);
        },
        _ => {
            return false;
        },
    }
    return true;
}

pub fn logical_bits(op: i64) -> i64 {
    return match op {
        63i64 => 167772160i64,
        64i64 => 704643072i64,
        65i64 => 1241513984i64,
        66i64 => 448798720i64,
        67i64 => 448800768i64,
        68i64 => 448799744i64,
        _ => 0i64,
    };
}

pub fn body_op(out: &mut bbp_rt::ArenaVec<u8>, exits: &mut bbp_rt::InlineVec<Fixup, 385>, mut inst: crate::jit_plan::Operation, counter: i64) -> bool {
    let mut a: i64 = fp(inst.a);
    let mut b: i64 = fp(inst.b);
    let mut dst: i64 = fp(inst.result);
    match inst.op {
        crate::numeric_loop::LoopOp::Add => {
            operation(out, 509618176i64, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Sub => {
            operation(out, 509622272i64, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Mul => {
            operation(out, 509609984i64, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Div => {
            operation(out, 509614080i64, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Bitwise => {
            return { let _a0 = inst.selector; logical(out, exits, _a0, dst, a, b) };
        },
        crate::numeric_loop::LoopOp::Rem => {
            remainder(out, exits, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Element | crate::numeric_loop::LoopOp::Index => {
            if (((inst.selector <= 0i64) || (inst.offset < 274i64)) || ((inst.offset).wrapping_add(inst.selector) > 65535i64)) {
                return false;
            }
            if inst.masked {
                if (inst.a != counter) {
                    truncate_word(out, exits, 3i64, a);
                }
                let mut index: i64 = if (inst.a == counter) {
                    6i64
                } else { 3i64 };
                let mut width: i64 = crate::gs_std_std::ctz(((inst.selector) as u64));
                { let _a1 = ((301989891i64 | (index).wrapping_shl((5i64) as u32)) | ((width).wrapping_sub(1i64)).wrapping_shl((10i64) as u32)); emit(out, _a1) };
            } else {
                if (inst.a == counter) {
                    emit(out, 705037283i64);
                } else {
                    exact_word(out, exits, 3i64, a);
                }
                { let _a2 = (1384120324i64 | (inst.selector).wrapping_shl((5i64) as u32)); emit(out, _a2) };
                emit(out, 1795424383i64);
                { let _pv3 = Fixup { at: ((out).len() as i64), condition: 2i64, retry: false, }; (exits).push(_pv3) };
                emit(out, 1409286144i64);
            }
            { let _a4 = (1384120324i64 | (inst.offset).wrapping_shl((5i64) as u32)); emit(out, _a4) };
            emit(out, 184811619i64);
            { let _a5 = (4234369024i64 | dst); emit(out, _a5) };
        },
        crate::numeric_loop::LoopOp::Inc => {
            operation(out, 509618176i64, dst, a, 31i64);
        },
        crate::numeric_loop::LoopOp::Dec => {
            operation(out, 509622272i64, dst, a, 31i64);
        },
        crate::numeric_loop::LoopOp::Neg => {
            operation(out, 509689856i64, dst, a, 0i64);
        },
        crate::numeric_loop::LoopOp::Not => {
            operation(out, 509622272i64, dst, 31i64, a);
        },
        crate::numeric_loop::LoopOp::Select => {
            { let _a6 = fp(inst.selector); operation(out, 509616128i64, 0i64, _a6, 30i64) };
            operation(out, 509615104i64, dst, a, b);
        },
        crate::numeric_loop::LoopOp::GuardTrue | crate::numeric_loop::LoopOp::GuardFalse => {
            operation(out, 509616128i64, 0i64, a, 30i64);
            { let _pv7 = Fixup { at: ((out).len() as i64), condition: if (inst.op == crate::numeric_loop::LoopOp::GuardTrue) {
                0i64
            } else { 1i64 }, retry: false, }; (exits).push(_pv7) };
            emit(out, 1409286144i64);
        },
        crate::numeric_loop::LoopOp::Eq | crate::numeric_loop::LoopOp::Lt | crate::numeric_loop::LoopOp::Le | crate::numeric_loop::LoopOp::Gt | crate::numeric_loop::LoopOp::Ge => {
            let mut cond: i64 = match inst.op {
                crate::numeric_loop::LoopOp::Eq => 0i64,
                crate::numeric_loop::LoopOp::Lt => 4i64,
                crate::numeric_loop::LoopOp::Le => 9i64,
                crate::numeric_loop::LoopOp::Gt => 12i64,
                _ => 10i64,
            };
            operation(out, 509616128i64, 0i64, a, b);
            if (inst.use_ == crate::jit_plan::Use::Value) {
                { let _a8 = (509611008i64 | (cond).wrapping_shl((12i64) as u32)); operation(out, _a8, dst, 31i64, 30i64) };
            } else {
                { let _pv9 = Fixup { at: ((out).len() as i64), condition: if (inst.use_ == crate::jit_plan::Use::Require) {
                    (cond ^ 1i64)
                } else { cond }, retry: false, }; (exits).push(_pv9) };
                emit(out, 1409286144i64);
            }
        },
        _ => {
            return false;
        },
    }
    return true;
}

pub fn logical(out: &mut bbp_rt::ArenaVec<u8>, exits: &mut bbp_rt::InlineVec<Fixup, 385>, op: i64, dst: i64, a: i64, b: i64) -> bool {
    let mut word: i64 = logical_bits(op);
    if (word == 0i64) {
        return false;
    }
    truncate_word(out, exits, 3i64, a);
    truncate_word(out, exits, 4i64, b);
    operation(out, word, 3i64, 3i64, 4i64);
    { let _a0 = if (op == 68i64) {
        509804544i64
    } else { 509739008i64 }; operation(out, _a0, dst, 3i64, 0i64) };
    return true;
}

pub fn truncate_word(out: &mut bbp_rt::ArenaVec<u8>, exits: &mut bbp_rt::InlineVec<Fixup, 385>, dst: i64, src: i64) {
    operation(out, 2657484800i64, 5i64, src, 0i64);
    emit(out, 3547658405i64);
    emit(out, 4044421311i64);
    retry_if(out, exits, 2i64);
    operation(out, 2658664448i64, dst, src, 0i64);
}

pub fn remainder(out: &mut bbp_rt::ArenaVec<u8>, exits: &mut bbp_rt::InlineVec<Fixup, 385>, dst: i64, a: i64, b: i64) {
    exact_word(out, exits, 3i64, a);
    exact_word(out, exits, 4i64, b);
    operation(out, 1895825439i64, 0i64, 4i64, 0i64);
    retry_if(out, exits, 0i64);
    operation(out, 448793600i64, 5i64, 3i64, 4i64);
    operation(out, 453020672i64, 3i64, 5i64, 4i64);
    operation(out, 1895825439i64, 0i64, 3i64, 0i64);
    { let _a0 = fp(21i64); operation(out, 509609984i64, _a0, a, 30i64) };
    operation(out, 509739008i64, dst, 3i64, 0i64);
    { let _a1 = fp(21i64); operation(out, 509611008i64, dst, _a1, dst) };
}

pub fn jump(delta: i64, condition: i64) -> i64 {
    bbp_rt::goose_assert((((bbp_rt::euclid_mod(delta, 4i64) == 0i64) && (delta >= -1048576i64)) && (delta < 1048576i64)), 51);
    return ((1409286144i64 | (((delta).wrapping_shr((2i64) as u32) & 524287i64)).wrapping_shl((5i64) as u32)) | condition);
}

