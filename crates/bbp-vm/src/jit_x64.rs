// Emitted from crates/big-boy-pants-js/src/jit_x64.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const available: i64 = 13i64;
pub const temporary: i64 = 13i64;
pub const zero: i64 = 14i64;
pub const one: i64 = 15i64;
pub const scalar: u8 = 242u8;
pub const packed: u8 = 102u8;
pub const load: u8 = 16u8;
pub const store: u8 = 17u8;
pub const movapd: u8 = 40u8;
pub const ucomisd: u8 = 46u8;
pub const andpd: u8 = 84u8;
pub const xorpd: u8 = 87u8;
pub const addsd: u8 = 88u8;
pub const mulsd: u8 = 89u8;
pub const subsd: u8 = 92u8;
pub const divsd: u8 = 94u8;
pub const cmpsd: u8 = 194u8;
pub const below: u8 = 130u8;
pub const above_equal: u8 = 131u8;
pub const equal: u8 = 132u8;
pub const unequal: u8 = 133u8;
pub const above: u8 = 135u8;
pub const parity: u8 = 138u8;
pub const endbr64: [u8; 4] = [243u8, 15u8, 30u8, 250u8];
pub const clear_count: [u8; 2] = [49u8, 192u8];
pub const r10: i64 = 10i64;
pub const inc_r10d: [u8; 3] = [65u8, 255u8, 194u8];
pub const dec_r10d: [u8; 3] = [65u8, 255u8, 202u8];
pub const inc_count: [u8; 3] = [72u8, 255u8, 192u8];
pub const cmp_limit: [u8; 3] = [72u8, 57u8, 240u8];
pub const ret: u8 = 195u8;
pub const cvttsd2si: u8 = 44u8;
pub const cvtsi2sd: u8 = 42u8;
pub const overflow: u8 = 128u8;
pub const rcx: i64 = 1i64;
pub const rdx: i64 = 2i64;
pub const r8: i64 = 8i64;
pub const skip_retry: [u8; 2] = [235u8, 3u8];
pub const retry_count: [u8; 3] = [72u8, 247u8, 208u8];
pub const word_registers: i64 = 5i64;

pub fn encode(body: &crate::jit_plan::Body, out: &mut bbp_rt::ArenaVec<u8>, words: bool) -> bool {
    let mut exits: bbp_rt::InlineVec<i64, 256> = bbp_rt::InlineVec::new();
    let mut retries: bbp_rt::InlineVec<i64, 642> = bbp_rt::InlineVec::new();
    (out).append_slice(&(&(endbr64)[..])[..]);
    (out).append_slice(&(&(clear_count)[..])[..]);
    if !(words) {
        register(out, 102u8, 87u8, 14i64, 14i64, false);
        access(out, 16u8, 15i64, 272i64);
    }
    for &input in (body.loads)[..].iter() {
        { let _a0 = input.reg; let _a1 = input.slot; input_load(out, _a0, _a1, words) };
    }
    if (body.counter >= 0i64) {
        { let _a2 = xmm(body.counter); exact_word(out, &mut retries, 10i64, _a2) };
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
        } else if !({ let _a6 = body.counter; body_op(out, &mut exits, &mut retries, op, _a6) }) {
            return false;
        }
    }
    for (_i7, &output) in (body.outputs)[..].iter().enumerate() {
        let i: i64 = _i7 as i64;
        { let _a8 = (i).wrapping_add(1i64); let _a9 = gp(output.reg); register(out, 102u8, 110u8, _a8, _a9, true) };
    }
    for &move_ in (body.moves)[..].iter() {
        if words {
            { let _a10 = gp(move_.dst); let _a11 = gp(move_.src); word_copy(out, _a10, _a11) };
        } else {
            { let _a12 = xmm(move_.dst); let _a13 = xmm(move_.src); copy(out, _a12, _a13) };
        }
    }
    if (body.counter >= 0i64) {
        if body.descending {
            (out).append_slice(&(&(dec_r10d)[..])[..]);
        } else {
            (out).append_slice(&(&(inc_r10d)[..])[..]);
        }
    }
    (out).append_slice(&(&(inc_count)[..])[..]);
    (out).append_slice(&(&(cmp_limit)[..])[..]);
    let mut back: i64 = branch(out, 130u8);
    resolve(out, back, header);
    if (((retries).len() as i64) > 0i64) {
        (out).append_slice(&(&(skip_retry)[..])[..]);
        for &pos in (retries)[..].iter() {
            { let _a14 = ((out).len() as i64); resolve(out, pos, _a14) };
        }
        (out).append_slice(&(&(retry_count)[..])[..]);
    }
    for &pos in (exits)[..].iter() {
        { let _a15 = ((out).len() as i64); resolve(out, pos, _a15) };
    }
    for &save in (body.saves)[..].iter() {
        if words {
            { let _a16 = gp(save.reg); register(out, 242u8, 42u8, 0i64, _a16, true) };
            { let _a17 = save.slot; access(out, 17u8, 0i64, _a17) };
        } else {
            { let _a18 = xmm(save.reg); let _a19 = save.slot; access(out, 17u8, _a18, _a19) };
        }
    }
    for (_i20, &output) in (body.outputs)[..].iter().enumerate() {
        let i: i64 = _i20 as i64;
        { let _a21 = (i).wrapping_add(1i64); register(out, 102u8, 126u8, _a21, 2i64, true) };
        register(out, 242u8, 42u8, 0i64, 2i64, true);
        { let _a22 = output.slot; access(out, 17u8, 0i64, _a22) };
    }
    (out).push(195u8);
    return (((out).len() as i64) <= 4096i64);
}

pub fn register(out: &mut bbp_rt::ArenaVec<u8>, prefix: u8, opcode: u8, dst: i64, src: i64, wide: bool) {
    (out).push(prefix);
    if ((wide || (dst >= 8i64)) || (src >= 8i64)) {
        { let _pv0 = ((((if wide {
            72i64
        } else { 64i64 } | ((dst).wrapping_shr((3i64) as u32)).wrapping_shl((2i64) as u32)) | (src).wrapping_shr((3i64) as u32))) as u8); (out).push(_pv0) };
    }
    (out).push(15u8);
    (out).push(opcode);
    { let _pv1 = ((((192i64 | ((dst & 7i64)).wrapping_shl((3i64) as u32)) | (src & 7i64))) as u8); (out).push(_pv1) };
}

pub fn access(out: &mut bbp_rt::ArenaVec<u8>, opcode: u8, r: i64, slot: i64) {
    (out).push(242u8);
    if (r >= 8i64) {
        (out).push(68u8);
    }
    (out).push(15u8);
    (out).push(opcode);
    { let _pv0 = (((135i64 | ((r & 7i64)).wrapping_shl((3i64) as u32))) as u8); (out).push(_pv0) };
    { let _a1 = (((slot).wrapping_mul(8i64)) as u32); crate::gs_std_binary::write_u32le(out, _a1) };
}

pub fn input_load(out: &mut bbp_rt::ArenaVec<u8>, r: i64, slot: i64, words: bool) {
    if !(words) {
        { let _a0 = xmm(r); access(out, 16u8, _a0, slot) };
        return;
    }
    if (slot >= 128i64) {
        return;
    }
    let mut dst: i64 = gp(r);
    (out).push(242u8);
    { let _pv1 = if (dst >= 8i64) {
        76u8
    } else { 72u8 }; (out).push(_pv1) };
    (out).append_slice(&(&[15u8, 44u8, (((135i64 | ((dst & 7i64)).wrapping_shl((3i64) as u32))) as u8)])[..]);
    { let _a2 = (((slot).wrapping_mul(8i64)) as u32); crate::gs_std_binary::write_u32le(out, _a2) };
}

pub fn xmm(r: i64) -> i64 {
    bbp_rt::goose_assert(((r >= 0i64) && ((r < 13i64) || (r == 21i64))), 44);
    return if (r == 21i64) {
        13i64
    } else { r };
}

pub fn gp(r: i64) -> i64 {
    bbp_rt::goose_assert(((r >= 0i64) && ((r < 5i64) || (r == 21i64))), 212);
    if (r == 21i64) {
        return 1i64;
    }
    return if (r == 0i64) {
        2i64
    } else { (r).wrapping_add(7i64) };
}

pub fn exact_word(out: &mut bbp_rt::ArenaVec<u8>, retries: &mut bbp_rt::InlineVec<i64, 642>, dst: i64, src: i64) {
    register(out, 242u8, 44u8, dst, src, false);
    register(out, 242u8, 42u8, 13i64, dst, false);
    register(out, 102u8, 46u8, 13i64, src, false);
    { let _pv0 = branch(out, 133u8); (retries).push(_pv0) };
    { let _pv1 = branch(out, 138u8); (retries).push(_pv1) };
}

pub fn branch(out: &mut bbp_rt::ArenaVec<u8>, cond: u8) -> i64 {
    (out).push(15u8);
    (out).push(cond);
    let mut pos: i64 = ((out).len() as i64);
    crate::gs_std_binary::write_u32le(out, 0u32);
    return pos;
}

pub fn word_op(out: &mut bbp_rt::ArenaVec<u8>, exits: &mut bbp_rt::InlineVec<i64, 256>, mut op: crate::jit_plan::Operation) -> bool {
    let mut dst: i64 = gp(op.result);
    let mut a: i64 = gp(op.a);
    let mut b: i64 = gp(op.b);
    match op.op {
        crate::numeric_loop::LoopOp::Inc | crate::numeric_loop::LoopOp::Dec => {
            word_copy(out, dst, a);
            { let _a0 = if (op.op == crate::numeric_loop::LoopOp::Inc) {
                0i64
            } else { 5i64 }; word_register(out, 131u8, dst, _a0, true) };
            (out).push(1u8);
        },
        crate::numeric_loop::LoopOp::Element | crate::numeric_loop::LoopOp::Index => {
            if op.masked {
                word_register(out, 137u8, 1i64, a, false);
                (out).append_slice(&(&[129u8, 225u8])[..]);
                { let _a1 = (((op.selector).wrapping_sub(1i64)) as u32); crate::gs_std_binary::write_u32le(out, _a1) };
            } else {
                word_register(out, 129u8, a, 7i64, true);
                { let _a2 = ((op.selector) as u32); crate::gs_std_binary::write_u32le(out, _a2) };
                { let _pv3 = branch(out, 131u8); (exits).push(_pv3) };
                word_copy(out, 1i64, a);
            }
            (out).push(242u8);
            { let _pv4 = if (dst >= 8i64) {
                76u8
            } else { 72u8 }; (out).push(_pv4) };
            (out).append_slice(&(&[15u8, 44u8, (((132i64 | ((dst & 7i64)).wrapping_shl((3i64) as u32))) as u8), 207u8])[..]);
            { let _a5 = (((op.offset).wrapping_mul(8i64)) as u32); crate::gs_std_binary::write_u32le(out, _a5) };
        },
        crate::numeric_loop::LoopOp::Add | crate::numeric_loop::LoopOp::Sub | crate::numeric_loop::LoopOp::Bitwise => {
            let mut bits: bool = (op.op == crate::numeric_loop::LoopOp::Bitwise);
            let mut shift: i64 = if !(bits) {
                0i64
            } else { match op.selector {
                    66i64 => 4i64,
                    68i64 => 5i64,
                    67i64 => 7i64,
                    _ => 0i64,
                } };
            if (shift != 0i64) {
                word_register(out, 137u8, 1i64, b, false);
                if (op.selector == 68i64) {
                    word_register(out, 137u8, dst, a, false);
                } else {
                    word_copy(out, dst, a);
                }
                word_register(out, 211u8, dst, shift, false);
            } else {
                let mut code: u8 = if !(bits) {
                    if (op.op == crate::numeric_loop::LoopOp::Add) {
                        1u8
                    } else { 41u8 }
                } else { match op.selector {
                        63i64 => 33u8,
                        64i64 => 9u8,
                        65i64 => 49u8,
                        _ => 0u8,
                    } };
                if (code == 0u8) {
                    return false;
                }
                let mut tmp: i64 = if ((dst == b) && (dst != a)) {
                    1i64
                } else { dst };
                word_copy(out, tmp, a);
                { let _a6 = !(bits); word_register(out, code, tmp, b, _a6) };
                word_copy(out, dst, tmp);
            }
            if (bits && (op.selector != 68i64)) {
                word_register(out, 99u8, dst, dst, true);
            }
        },
        crate::numeric_loop::LoopOp::Eq | crate::numeric_loop::LoopOp::Lt | crate::numeric_loop::LoopOp::Le | crate::numeric_loop::LoopOp::Gt | crate::numeric_loop::LoopOp::Ge => {
            word_register(out, 57u8, a, b, true);
            let mut cond: u8 = match op.op {
                crate::numeric_loop::LoopOp::Eq => 132u8,
                crate::numeric_loop::LoopOp::Lt => 140u8,
                crate::numeric_loop::LoopOp::Le => 142u8,
                crate::numeric_loop::LoopOp::Gt => 143u8,
                _ => 141u8,
            };
            { let _pv7 = { let _a8 = if (op.use_ == crate::jit_plan::Use::Require) {
                (cond ^ 1u8)
            } else { cond }; branch(out, _a8) }; (exits).push(_pv7) };
        },
        _ => {
            return false;
        },
    }
    return true;
}

pub fn word_copy(out: &mut bbp_rt::ArenaVec<u8>, dst: i64, src: i64) {
    if (dst != src) {
        word_register(out, 137u8, dst, src, true);
    }
}

pub fn word_register(out: &mut bbp_rt::ArenaVec<u8>, opcode: u8, dst: i64, src: i64, wide: bool) {
    if ((wide || (src >= 8i64)) || (dst >= 8i64)) {
        { let _pv0 = ((((if wide {
            72i64
        } else { 64i64 } | ((src).wrapping_shr((3i64) as u32)).wrapping_shl((2i64) as u32)) | (dst).wrapping_shr((3i64) as u32))) as u8); (out).push(_pv0) };
    }
    (out).push(opcode);
    { let _pv1 = ((((192i64 | ((src & 7i64)).wrapping_shl((3i64) as u32)) | (dst & 7i64))) as u8); (out).push(_pv1) };
}

pub fn body_op(out: &mut bbp_rt::ArenaVec<u8>, exits: &mut bbp_rt::InlineVec<i64, 256>, retries: &mut bbp_rt::InlineVec<i64, 642>, mut inst: crate::jit_plan::Operation, counter: i64) -> bool {
    let mut a: i64 = xmm(inst.a);
    let mut b: i64 = xmm(inst.b);
    let mut dst: i64 = xmm(inst.result);
    match inst.op {
        crate::numeric_loop::LoopOp::Add => {
            arithmetic(out, 88u8, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Sub => {
            arithmetic(out, 92u8, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Mul => {
            arithmetic(out, 89u8, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Div => {
            arithmetic(out, 94u8, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Bitwise => {
            return { let _a0 = inst.selector; logical(out, retries, _a0, dst, a, b) };
        },
        crate::numeric_loop::LoopOp::Rem => {
            remainder(out, retries, dst, a, b);
        },
        crate::numeric_loop::LoopOp::Element | crate::numeric_loop::LoopOp::Index => {
            if (((inst.selector <= 0i64) || (inst.offset < 274i64)) || ((inst.offset).wrapping_add(inst.selector) > 65535i64)) {
                return false;
            }
            if (inst.a == counter) {
                (out).append_slice(&(&[68u8, 137u8, 209u8])[..]);
            }
            if inst.masked {
                if (inst.a != counter) {
                    truncate_word(out, retries, 1i64, a);
                }
                (out).append_slice(&(&[129u8, 225u8])[..]);
                { let _a1 = (((inst.selector).wrapping_sub(1i64)) as u32); crate::gs_std_binary::write_u32le(out, _a1) };
            } else {
                if (inst.a != counter) {
                    exact_word(out, retries, 1i64, a);
                }
                (out).append_slice(&(&[129u8, 249u8])[..]);
                { let _a2 = ((inst.selector) as u32); crate::gs_std_binary::write_u32le(out, _a2) };
                { let _pv3 = branch(out, 131u8); (exits).push(_pv3) };
            }
            (out).push(242u8);
            if (dst >= 8i64) {
                (out).push(68u8);
            }
            (out).append_slice(&(&[15u8, 16u8, (((132i64 | ((dst & 7i64)).wrapping_shl((3i64) as u32))) as u8), 207u8])[..]);
            { let _a4 = (((inst.offset).wrapping_mul(8i64)) as u32); crate::gs_std_binary::write_u32le(out, _a4) };
        },
        crate::numeric_loop::LoopOp::Inc => {
            arithmetic(out, 88u8, dst, a, 15i64);
        },
        crate::numeric_loop::LoopOp::Dec => {
            arithmetic(out, 92u8, dst, a, 15i64);
        },
        crate::numeric_loop::LoopOp::Not => {
            arithmetic(out, 92u8, dst, 15i64, a);
        },
        crate::numeric_loop::LoopOp::Neg => {
            access(out, 16u8, 13i64, 273i64);
            copy(out, dst, a);
            register(out, 102u8, 87u8, dst, 13i64, false);
        },
        crate::numeric_loop::LoopOp::Select => {
            { let _a5 = xmm(inst.selector); register(out, 102u8, 46u8, _a5, 14i64, false) };
            copy(out, 13i64, a);
            let mut skip: i64 = branch(out, 133u8);
            copy(out, 13i64, b);
            { let _a6 = ((out).len() as i64); resolve(out, skip, _a6) };
            copy(out, dst, 13i64);
        },
        crate::numeric_loop::LoopOp::GuardTrue | crate::numeric_loop::LoopOp::GuardFalse => {
            register(out, 102u8, 46u8, a, 14i64, false);
            { let _pv7 = { let _a8 = if (inst.op == crate::numeric_loop::LoopOp::GuardTrue) {
                132u8
            } else { 133u8 }; branch(out, _a8) }; (exits).push(_pv7) };
        },
        crate::numeric_loop::LoopOp::Eq | crate::numeric_loop::LoopOp::Lt | crate::numeric_loop::LoopOp::Le | crate::numeric_loop::LoopOp::Gt | crate::numeric_loop::LoopOp::Ge => {
            compare(out, exits, inst);
        },
        _ => {
            return false;
        },
    }
    return true;
}

pub fn arithmetic(out: &mut bbp_rt::ArenaVec<u8>, opcode: u8, dst: i64, a: i64, b: i64) {
    let mut target: i64 = if ((dst == b) && (a != b)) {
        13i64
    } else { dst };
    copy(out, target, a);
    register(out, 242u8, opcode, target, b, false);
    copy(out, dst, target);
}

pub fn copy(out: &mut bbp_rt::ArenaVec<u8>, dst: i64, src: i64) {
    if (src != dst) {
        register(out, 102u8, 40u8, dst, src, false);
    }
}

pub fn logical(out: &mut bbp_rt::ArenaVec<u8>, retries: &mut bbp_rt::InlineVec<i64, 642>, op: i64, dst: i64, a: i64, b: i64) -> bool {
    truncate_word(out, retries, 2i64, a);
    truncate_word(out, retries, 1i64, b);
    match op {
        63i64 => {
            (out).append_slice(&(&[33u8, 202u8])[..]);
        },
        64i64 => {
            (out).append_slice(&(&[9u8, 202u8])[..]);
        },
        65i64 => {
            (out).append_slice(&(&[49u8, 202u8])[..]);
        },
        66i64 => {
            (out).append_slice(&(&[211u8, 226u8])[..]);
        },
        67i64 => {
            (out).append_slice(&(&[211u8, 250u8])[..]);
        },
        68i64 => {
            (out).append_slice(&(&[137u8, 210u8, 211u8, 234u8])[..]);
        },
        _ => {
            return false;
        },
    }
    { let _a0 = (op == 68i64); register(out, 242u8, 42u8, dst, 2i64, _a0) };
    return true;
}

pub fn truncate_word(out: &mut bbp_rt::ArenaVec<u8>, retries: &mut bbp_rt::InlineVec<i64, 642>, dst: i64, src: i64) {
    register(out, 242u8, 44u8, dst, src, true);
    (out).append_slice(&(&[72u8, 131u8, (((248i64 | dst)) as u8), 1u8])[..]);
    { let _pv0 = branch(out, 128u8); (retries).push(_pv0) };
}

pub fn remainder(out: &mut bbp_rt::ArenaVec<u8>, retries: &mut bbp_rt::InlineVec<i64, 642>, dst: i64, a: i64, b: i64) {
    exact_word(out, retries, 8i64, a);
    exact_word(out, retries, 1i64, b);
    (out).append_slice(&(&[133u8, 201u8])[..]);
    { let _pv0 = branch(out, 132u8); (retries).push(_pv0) };
    (out).append_slice(&(&[
        73u8, 137u8, 193u8, 73u8, 99u8, 192u8, 72u8, 99u8, 201u8
    ])[..]);
    (out).append_slice(&(&[72u8, 153u8, 72u8, 247u8, 249u8, 76u8, 137u8, 200u8])[..]);
    register(out, 242u8, 42u8, 13i64, 2i64, false);
    (out).append_slice(&(&[133u8, 210u8])[..]);
    let mut nonzero: i64 = branch(out, 133u8);
    copy(out, 13i64, a);
    register(out, 242u8, 89u8, 13i64, 14i64, false);
    { let _a1 = ((out).len() as i64); resolve(out, nonzero, _a1) };
    copy(out, dst, 13i64);
}

pub fn resolve(out: &mut bbp_rt::ArenaVec<u8>, pos: i64, target: i64) {
    let mut delta: i32 = ((((target).wrapping_sub(pos)).wrapping_sub(4i64)) as i32);
    for i in 0i64..(4i64) {
        { let _ix0 = ((pos).wrapping_add(i)) as usize; let _rhs1 = (((delta).wrapping_shr(((i).wrapping_mul(8i64)) as u32)) as u8); out[_ix0] = _rhs1; }
    }
}

pub fn compare(out: &mut bbp_rt::ArenaVec<u8>, exits: &mut bbp_rt::InlineVec<i64, 256>, mut inst: crate::jit_plan::Operation) {
    if (inst.use_ == crate::jit_plan::Use::Value) {
        let mut swap: bool = ((inst.op == crate::numeric_loop::LoopOp::Gt) || (inst.op == crate::numeric_loop::LoopOp::Ge));
        { let _a0 = if swap {
            inst.b
        } else { inst.a }; copy(out, 13i64, _a0) };
        { let _a1 = if swap {
            inst.a
        } else { inst.b }; register(out, 242u8, 194u8, 13i64, _a1, false) };
        { let _pv2 = match inst.op {
            crate::numeric_loop::LoopOp::Eq => 0u8,
            crate::numeric_loop::LoopOp::Lt | crate::numeric_loop::LoopOp::Gt => 1u8,
            _ => 2u8,
        }; (out).push(_pv2) };
        register(out, 102u8, 84u8, 13i64, 15i64, false);
        { let _a3 = inst.result; copy(out, _a3, 13i64) };
        return;
    }
    let mut reverse: bool = ((inst.op == crate::numeric_loop::LoopOp::Lt) || (inst.op == crate::numeric_loop::LoopOp::Le));
    { let _a4 = if reverse {
        inst.b
    } else { inst.a }; let _a5 = if reverse {
        inst.a
    } else { inst.b }; register(out, 102u8, 46u8, _a4, _a5, false) };
    let mut skip: i64 = -1i64;
    if (inst.op == crate::numeric_loop::LoopOp::Eq) {
        let mut unordered: i64 = branch(out, 138u8);
        if (inst.use_ == crate::jit_plan::Use::Require) {
            (exits).push(unordered);
        } else {
            skip = unordered;
        }
    }
    let mut cond: u8 = match inst.op {
        crate::numeric_loop::LoopOp::Eq => 132u8,
        crate::numeric_loop::LoopOp::Gt | crate::numeric_loop::LoopOp::Lt => 135u8,
        _ => 131u8,
    };
    { let _pv6 = { let _a7 = if (inst.use_ == crate::jit_plan::Use::Require) {
        (cond ^ 1u8)
    } else { cond }; branch(out, _a7) }; (exits).push(_pv6) };
    if (skip >= 0i64) {
        { let _a8 = ((out).len() as i64); resolve(out, skip, _a8) };
    }
}

