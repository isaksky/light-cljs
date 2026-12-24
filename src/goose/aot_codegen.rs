//! Build-time AOT compiler lowering validated `bbp-services.gsp` bytecode into
//! native Goose functions (`aot_services.goose`).
//!
//! Included directly from `build.rs` via `mod aot_codegen;` so zero extra build
//! dependencies are required.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

const HW_FIRST: u64 = 0xfff0_0001;
const HW_UNDEFINED: u64 = HW_FIRST + 2;
const HW_NULL: u64 = HW_FIRST + 3;
const HW_BOOL: u64 = HW_FIRST + 4;

#[derive(Clone, Debug)]
struct GspFunction {
    id: usize,
    start: usize,
    count: usize,
    constants: usize,
    constant_count: usize,
    children: usize,
    #[allow(dead_code)]
    child_count: usize,
    params: usize,
    locals: usize,
    captures: usize,
    strict: bool,
    kind: u8,
    generator: bool,
    asynchronous: bool,
}

#[derive(Clone, Copy, Debug)]
enum GspConst {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    String { start: usize, len: usize },
    Symbol,
    BigInt,
}

#[derive(Clone, Copy, Debug)]
struct GspOp {
    op: u8,
    direct_eval: bool,
    arg: u32,
    offset: u32,
}

struct GspProgram {
    functions: Vec<GspFunction>,
    constants: Vec<GspConst>,
    children: Vec<u32>,
    ops: Vec<GspOp>,
    units: Vec<u16>,
    hash: u64,
}

fn read_u32(bs: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bs[off], bs[off + 1], bs[off + 2], bs[off + 3]])
}

fn read_u16(bs: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([bs[off], bs[off + 1]])
}

fn fnv1a64(bs: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bs {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    if h == 0 { 1 } else { h }
}

fn parse_gsp(bs: &[u8]) -> GspProgram {
    assert!(bs.len() >= 32 && &bs[..4] == b"GSP\0", "invalid GSP header");
    assert_eq!(read_u32(bs, 4), 7, "expected GSP version 7");
    let src_len = read_u32(bs, 8) as usize;
    let nf = read_u32(bs, 12) as usize;
    let nc = read_u32(bs, 16) as usize;
    let nch = read_u32(bs, 20) as usize;
    let ni = read_u32(bs, 24) as usize;
    let nu = read_u32(bs, 28) as usize;

    let f_off = 32 + src_len;
    let c_off = f_off + nf * 60;
    let ch_off = c_off + nc * 12;
    let i_off = ch_off + nch * 4;
    let u_off = i_off + ni * 20;

    let mut functions = Vec::with_capacity(nf);
    for id in 0..nf {
        let at = f_off + id * 60;
        let flags = read_u32(bs, at + 48);
        functions.push(GspFunction {
            id,
            start: read_u32(bs, at) as usize,
            count: read_u32(bs, at + 4) as usize,
            constants: read_u32(bs, at + 8) as usize,
            constant_count: read_u32(bs, at + 12) as usize,
            children: read_u32(bs, at + 16) as usize,
            child_count: read_u32(bs, at + 20) as usize,
            params: read_u32(bs, at + 24) as usize,
            locals: read_u32(bs, at + 28) as usize,
            captures: read_u32(bs, at + 32) as usize,
            strict: (flags & 1) != 0,
            kind: ((flags >> 8) & 255) as u8,
            generator: (flags & (1 << 16)) != 0,
            asynchronous: (flags & (1 << 17)) != 0,
        });
    }

    let mut constants = Vec::with_capacity(nc);
    for i in 0..nc {
        let at = c_off + i * 12;
        let tag = read_u32(bs, at);
        let a = read_u32(bs, at + 4);
        let b = read_u32(bs, at + 8);
        let c = match tag {
            0 => GspConst::Undefined,
            1 => GspConst::Null,
            2 => GspConst::Bool(a != 0),
            3 => GspConst::Number(f64::from_bits(((b as u64) << 32) | (a as u64))),
            4 => GspConst::String {
                start: a as usize,
                len: b as usize,
            },
            6 => GspConst::Symbol,
            7 => GspConst::BigInt,
            _ => panic!("unexpected GSP constant tag {tag}"),
        };
        constants.push(c);
    }

    let mut children = Vec::with_capacity(nch);
    for i in 0..nch {
        children.push(read_u32(bs, ch_off + i * 4));
    }

    let mut ops = Vec::with_capacity(ni);
    for i in 0..ni {
        let at = i_off + i * 20;
        let desc = read_u32(bs, at);
        ops.push(GspOp {
            op: (desc & 255) as u8,
            direct_eval: (desc >> 24) != 0,
            arg: read_u32(bs, at + 4),
            offset: read_u32(bs, at + 16),
        });
    }

    let mut units = Vec::with_capacity(nu);
    for i in 0..nu {
        units.push(read_u16(bs, u_off + i * 2));
    }

    GspProgram {
        functions,
        constants,
        children,
        ops,
        units,
        hash: fnv1a64(bs),
    }
}

fn const_is_ascii(prog: &GspProgram, c: GspConst, s: &str) -> bool {
    if let GspConst::String { start, len } = c {
        if len != s.len() {
            return false;
        }
        s.bytes()
            .enumerate()
            .all(|(i, b)| prog.units[start + i] == b as u16)
    } else {
        false
    }
}

fn const_word(c: GspConst) -> Option<u64> {
    match c {
        GspConst::Undefined => Some(HW_UNDEFINED << 32),
        GspConst::Null => Some(HW_NULL << 32),
        GspConst::Bool(v) => Some((HW_BOOL << 32) | if v { 1 } else { 0 }),
        GspConst::Number(d) => {
            let bits = d.to_bits();
            Some(if bits >= (HW_FIRST << 32) {
                0x7ff8_0000_0000_0000
            } else {
                bits
            })
        }
        _ => None,
    }
}

/// Returns `(pops, pushes, flow)` where flow is:
/// 0=Next, 1=Jump, 2=Branch, 3=Catch(target depth+1), 4=End, 5=Finally(target depth+0).
fn op_effect(prog: &GspProgram, f: &GspFunction, ins: GspOp) -> Option<(usize, usize, u8)> {
    let arg = ins.arg as usize;
    let r = match ins.op {
        1 | 2 | 3 | 16 | 42 | 45 | 46 | 47 | 84 | 86 | 87 | 101 | 105 | 106 | 107 | 115 | 118
        | 145 | 170 | 172 | 197 | 198 => (0, 1, 0),
        4 | 5 => (1, 0, 0),
        6 => (1, 2, 0),
        92 => (2, 4, 0),
        167 => (3, 6, 0),
        7 | 8 | 9 | 10 | 11 | 33 | 34 | 38 | 39 | 40 | 41 | 63 | 64 | 65 | 66 | 67 | 68 | 70
        | 73 | 74 | 75 | 76 | 77 | 80 | 81 | 88 | 90 | 95 | 96 | 97 | 98 | 103 | 104 | 119
        | 121 | 129 | 151 | 153 | 180 => (2, 1, 0),
        12 | 35 | 36 | 49 | 69 | 78 | 79 | 85 | 89 | 99 | 112 | 113 | 114 | 116 | 117 | 122
        | 127 | 128 | 174 | 175 | 176 => (1, 1, 0),
        37 | 93 => (2, 2, 0),
        100 => (1, 2, 0),
        48 | 50 => (2, 0, 0),
        91 | 120 | 130 | 152 => (3, 1, 0),
        13 => (0, 0, 1),
        14 => (1, 0, 2),
        15 | 55 => (1, 0, 4),
        56 => (0, 0, 3),
        57 => (0, 0, 5),
        58 | 59 | 60 | 71 | 72 => (0, 0, 0),
        43 => {
            let child_fid = prog.children[f.children + arg] as usize;
            let caps = prog.functions[child_fid].captures;
            (caps, 1, 0)
        }
        102 => {
            let child_fid = prog.children[f.children + arg] as usize;
            let caps = prog.functions[child_fid].captures;
            (1 + caps, 2, 0)
        }
        44 | 94 => (1 + arg, 1, 0),
        83 => (2 + arg, 1, 0),
        179 => (0, 1, 0),
        _ => return None,
    };
    Some(r)
}

fn find_target(ops: &[GspOp], byte_offset: u32) -> Option<usize> {
    ops.binary_search_by_key(&byte_offset, |o| o.offset).ok()
}

struct AnalyzedFn {
    depths: Vec<i32>,
    max_depth: usize,
    has_handlers: bool,
    has_nonscalar_consts: bool,
    /// Local slots that are initialized exclusively by `NewArguments; SetLocal slot` in strict mode.
    deferred_arg_slots: BTreeSet<usize>,
    /// Basic-block leaders: pc -> bb_id.
    bb_map: BTreeMap<usize, usize>,
    bb_starts: Vec<usize>,
}

fn analyze_fn(prog: &GspProgram, f: &GspFunction) -> Option<AnalyzedFn> {
    if f.id == 0 || f.kind >= 2 || f.generator || f.asynchronous || f.count == 0 {
        return None;
    }
    if f.locals > 128 {
        return None;
    }
    let ops = &prog.ops[f.start..f.start + f.count];
    let mut has_handlers = false;
    let mut has_nonscalar_consts = false;
    let mut targets: Vec<Option<usize>> = vec![None; ops.len()];
    let mut effects: Vec<(usize, usize, u8)> = Vec::with_capacity(ops.len());

    for (i, &ins) in ops.iter().enumerate() {
        if ins.direct_eval {
            return None;
        }
        let eff = op_effect(prog, f, ins)?;
        if matches!(ins.op, 56 | 57 | 58 | 59 | 60 | 71 | 72 | 118 | 170 | 172) {
            has_handlers = true;
        }
        if matches!(ins.op, 1 | 79 | 80 | 81 | 103 | 104 | 106 | 107 | 115 | 151) {
            let c = prog.constants[f.constants + ins.arg as usize];
            if ins.op != 1 || const_word(c).is_none() {
                has_nonscalar_consts = true;
            }
        }
        if matches!(eff.2, 1 | 2 | 3 | 5) {
            targets[i] = Some(find_target(ops, ins.arg)?);
        }
        effects.push(eff);
    }

    // Abstract stack depth worklist (same contract as BBP validator).
    let mut depths = vec![-1i32; ops.len()];
    let mut worklist = vec![(0usize, 0i32)];
    while let Some((pc, d)) = worklist.pop() {
        if pc >= ops.len() {
            return None;
        }
        if depths[pc] >= 0 {
            if depths[pc] != d {
                return None;
            }
            continue;
        }
        depths[pc] = d;
        let (pops, pushes, flow) = effects[pc];
        if (d as usize) < pops {
            return None;
        }
        let next_d = d - pops as i32 + pushes as i32;
        if next_d < 0 || next_d > 64 {
            return None;
        }
        match flow {
            0 => {
                if pc + 1 < ops.len() {
                    worklist.push((pc + 1, next_d));
                }
            }
            1 => {
                worklist.push((targets[pc].unwrap(), next_d));
            }
            2 => {
                if pc + 1 < ops.len() {
                    worklist.push((pc + 1, next_d));
                }
                worklist.push((targets[pc].unwrap(), next_d));
            }
            3 => {
                if pc + 1 < ops.len() {
                    worklist.push((pc + 1, next_d));
                }
                worklist.push((targets[pc].unwrap(), next_d + 1));
            }
            5 => {
                if pc + 1 < ops.len() {
                    worklist.push((pc + 1, next_d));
                }
                worklist.push((targets[pc].unwrap(), next_d));
            }
            4 => {}
            _ => return None,
        }
    }

    let max_depth = depths.iter().copied().max().unwrap_or(0).max(0) as usize + 4;
    if max_depth > 64 {
        return None;
    }

    // Detect strict deferred `arguments` slots: `NewArguments; SetLocal slot` with no other SetLocal to `slot`.
    let mut deferred_arg_slots = BTreeSet::new();
    if f.strict {
        let mut arg_written = BTreeSet::new();
        let mut other_written = BTreeSet::new();
        for i in 0..ops.len() {
            if ops[i].op == 4 {
                let slot = ops[i].arg as usize;
                if i > 0 && ops[i - 1].op == 101 && depths[i - 1] >= 0 {
                    arg_written.insert(slot);
                } else {
                    other_written.insert(slot);
                }
            }
        }
        for slot in arg_written {
            if !other_written.contains(&slot) && slot >= f.params {
                deferred_arg_slots.insert(slot);
            }
        }
    }

    // Compute basic-block leaders.
    let mut leaders = BTreeSet::new();
    leaders.insert(0usize);
    for (i, &(_, _, flow)) in effects.iter().enumerate() {
        if depths[i] < 0 {
            continue;
        }
        if let Some(t) = targets[i] {
            leaders.insert(t);
        }
        if matches!(flow, 1 | 2 | 4) && i + 1 < ops.len() && depths[i + 1] >= 0 {
            leaders.insert(i + 1);
        }
        // EndFinally / CallFinally can transfer control dynamically: split after them.
        if matches!(ops[i].op, 60 | 71) && i + 1 < ops.len() && depths[i + 1] >= 0 {
            leaders.insert(i + 1);
        }
    }

    let bb_starts: Vec<usize> = leaders.into_iter().collect();
    let mut bb_map = BTreeMap::new();
    for (idx, &pc) in bb_starts.iter().enumerate() {
        bb_map.insert(pc, idx);
    }

    Some(AnalyzedFn {
        depths,
        max_depth,
        has_handlers,
        has_nonscalar_consts,
        deferred_arg_slots,
        bb_map,
        bb_starts,
    })
}

fn emit_function(out: &mut String, prog: &GspProgram, f: &GspFunction, an: &AnalyzedFn) {
    let fid = f.id;
    let ops = &prog.ops[f.start..f.start + f.count];
    let _ = writeln!(
        out,
        "recursive fn aot_fn_{fid}(owner: Job&, loops: LoopCache&, cache: jit::Cache&, memo: CallMemo&, callee: Value, receiver: Value, argc: i64, a0: Value, a1: Value, a2: Value, a3: Value, extra_base: i64) -> Value {{"
    );
    let _ = writeln!(out, "    let job .= owner_ref(owner); let c .= owner_ref(cache); let h .= job.heap; let code .= h.code;");
    let _ = writeln!(out, "    c.aot_depth += 1; defer {{ c.aot_depth -= 1; }}");
    let _ = writeln!(out, "    c.aot_steps_used += 1; c.aot_steps_left -= 1;");
    if an.has_nonscalar_consts {
        let _ = writeln!(out, "    let cb: i64 = code.functions[{fid}].constants;");
    }
    if f.captures > 0 {
        let _ = writeln!(out, "    let cap_base: i64 = node(h, callee.id()).start;");
    }
    for l in 0..f.locals {
        if l < f.params {
            if l == 0 {
                let _ = writeln!(out, "    var l0 = if argc > 0 {{ a0 }} else {{ js_undefined() }};");
            } else if l == 1 {
                let _ = writeln!(out, "    var l1 = if argc > 1 {{ a1 }} else {{ js_undefined() }};");
            } else if l == 2 {
                let _ = writeln!(out, "    var l2 = if argc > 2 {{ a2 }} else {{ js_undefined() }};");
            } else if l == 3 {
                let _ = writeln!(out, "    var l3 = if argc > 3 {{ a3 }} else {{ js_undefined() }};");
            } else {
                let _ = writeln!(
                    out,
                    "    var l{l} = aot_arg(argc, a0, a1, a2, a3, c.aot_args, extra_base, {l});"
                );
            }
        } else {
            let _ = writeln!(out, "    var l{l} = js_undefined();");
        }
    }
    for s in 0..an.max_depth {
        let _ = writeln!(out, "    var s{s} = js_undefined();");
    }
    if an.has_handlers {
        let _ = writeln!(out, "    var hs: Handler[..16] = [];");
    }
    let _ = writeln!(out, "    var bb: i64 = 0;");
    let _ = writeln!(out, "    var deopt_pc: i64 = -1; var deopt_ops: i64 = 0;");

    // Compact 1-line status check inside the loop; catch/finally unwinding lives
    // once in arm `-1 => { ... }` per function with handlers.
    let emit_check = |out: &mut String, rel_pc_after: usize, live_ops: usize| {
        if an.has_handlers {
            let _ = writeln!(
                out,
                "                if c.aot_status != aot_status::Ok {{ deopt_pc = {rel_pc_after}; deopt_ops = {live_ops}; if c.aot_status == aot_status::Throw && hs.len > 0 {{ bb = -1; continue; }} break; }}"
            );
        } else {
            let _ = writeln!(
                out,
                "                if c.aot_status != aot_status::Ok {{ deopt_pc = {rel_pc_after}; deopt_ops = {live_ops}; break; }}"
            );
        }
    };

    let _ = writeln!(out, "    loop {{");
    let _ = writeln!(out, "        match bb {{");

    for (bb_idx, &start_pc) in an.bb_starts.iter().enumerate() {
        let end_pc = if bb_idx + 1 < an.bb_starts.len() {
            an.bb_starts[bb_idx + 1]
        } else {
            ops.len()
        };
        let _ = writeln!(out, "            {bb_idx} => {{");
        let mut pc = start_pc;
        let mut terminated = false;
        while pc < end_pc {
            let d0 = an.depths[pc];
            if d0 < 0 {
                pc += 1;
                continue;
            }
            let d = d0 as usize;
            let ins = ops[pc];
            let site_pc: i64 = 0x4000_0000i64 + (f.start + pc) as i64;
            let arg = ins.arg as usize;

            // Peephole 1: NewArguments; SetLocal slot (strict deferred arguments)
            if ins.op == 101 && pc + 1 < end_pc && ops[pc + 1].op == 4 {
                let slot = ops[pc + 1].arg as usize;
                if an.deferred_arg_slots.contains(&slot) {
                    let _ = writeln!(out, "                l{slot} = js_hole();");
                    pc += 2;
                    continue;
                }
            }

            // Peephole 2: GetLocal slot (deferred arguments) followed by GetField "length"
            if ins.op == 3 && an.deferred_arg_slots.contains(&arg) {
                if pc + 1 < end_pc && ops[pc + 1].op == 79 {
                    let k = ops[pc + 1].arg as usize;
                    if const_is_ascii(prog, prog.constants[f.constants + k], "length") {
                        let _ = writeln!(
                            out,
                            "                if l{arg}.is_hole() {{ s{d} = number(argc); }} else {{ s{d} = aot_get_named(job, loops, cache, memo, {}, l{arg}, h.constants[cb + {k}]);",
                            0x4000_0000i64 + (f.start + pc + 1) as i64
                        );
                        emit_check(out, pc + 2, d);
                        let _ = writeln!(out, "                }}");
                        pc += 2;
                        continue;
                    }
                }
                // Peephole 2b: GetLocal slot; (GetLocal idx | Const idx); GetElem
                if pc + 2 < end_pc && ops[pc + 2].op == 90 && (ops[pc + 1].op == 3 || ops[pc + 1].op == 1) {
                    let idx_expr = if ops[pc + 1].op == 3 {
                        let islot = ops[pc + 1].arg as usize;
                        if an.deferred_arg_slots.contains(&islot) {
                            None
                        } else {
                            Some(format!("l{islot}"))
                        }
                    } else {
                        let k = ops[pc + 1].arg as usize;
                        const_word(prog.constants[f.constants + k])
                            .map(|w| format!("Value {{ word: {w} }}"))
                    };
                    if let Some(ie) = idx_expr {
                        let _ = writeln!(
                            out,
                            "                if l{arg}.is_hole() {{ let aidx = number_index({ie}); if aidx >= 0 && aidx < argc {{ s{d} = aot_arg(argc, a0, a1, a2, a3, c.aot_args, extra_base, aidx); }} else {{ l{arg} = aot_make_arguments(job, cache, {fid}, callee, argc, a0, a1, a2, a3, extra_base, false, 0); if c.aot_status == aot_status::Ok {{ s{d} = aot_get_elem(job, loops, cache, memo, {}, l{arg}, {ie}); }} }} }} else {{ s{d} = aot_get_elem(job, loops, cache, memo, {}, l{arg}, {ie}); }}",
                            0x4000_0000i64 + (f.start + pc + 2) as i64,
                            0x4000_0000i64 + (f.start + pc + 2) as i64
                        );
                        emit_check(out, pc + 3, d);
                        pc += 3;
                        continue;
                    }
                }
            }

            // Peephole 3: GetCapture slot; CellGet
            if ins.op == 46 && pc + 1 < end_pc && ops[pc + 1].op == 49 {
                let _ = writeln!(
                    out,
                    "                {{ let cc = slot(h, cap_base + {arg}); let cv = aot_read_cell_fast(h, cc); s{d} = if !cv.is_hole() {{ cv }} else {{ aot_read_cell(job, cache, cc) }}; }}"
                );
                emit_check(out, pc + 2, d);
                pc += 2;
                continue;
            }

            // Peephole 3b: Const null/undefined; StrictEq [; JumpIfFalse] or LooseEq [; JumpIfFalse]
            if ins.op == 1 && pc + 1 < end_pc && (ops[pc + 1].op == 11 || ops[pc + 1].op == 41) {
                let cval = prog.constants[f.constants + arg];
                let is_loose = ops[pc + 1].op == 41;
                let fast_pred = match (is_loose, cval) {
                    (true, GspConst::Null | GspConst::Undefined) => {
                        Some(format!("(s{a}.is_null() || s{a}.is_undefined())", a = d - 1))
                    }
                    (false, GspConst::Null) => Some(format!("s{a}.is_null()", a = d - 1)),
                    (false, GspConst::Undefined) => Some(format!("s{a}.is_undefined()", a = d - 1)),
                    (false, GspConst::Bool(true)) => Some(format!("s{a}.flag()", a = d - 1)),
                    (false, GspConst::Bool(false)) => {
                        Some(format!("(s{a}.is_bool() && !s{a}.flag())", a = d - 1))
                    }
                    _ => None,
                };
                if let Some(pred) = fast_pred {
                    let a = d - 1;
                    // Check if followed by Not; JumpIfFalse or JumpIfFalse!
                    if pc + 3 < end_pc && ops[pc + 2].op == 12 && ops[pc + 3].op == 14 {
                        let target_pc = find_target(ops, ops[pc + 3].arg).unwrap();
                        let target_bb = an.bb_map[&target_pc];
                        let fall_bb = an.bb_map[&(pc + 4)];
                        if target_pc <= pc {
                            let bb_ops = (pc + 4 - start_pc) as i64;
                            let _ = writeln!(
                                out,
                                "                if !({pred}) {{ bb = {fall_bb}; }} else {{ c.aot_steps_used += {bb_ops}; c.aot_steps_left -= {bb_ops}; if h.reclaim || c.aot_steps_left <= 0 {{ c.aot_status = aot_status::Deopt; c.aot_deopts += 1; deopt_pc = {target_pc}; deopt_ops = {a}; break; }} bb = {target_bb}; }}"
                            );
                        } else {
                            let _ = writeln!(out, "                bb = if {pred} {{ {target_bb} }} else {{ {fall_bb} }};");
                        }
                        terminated = true;
                        break;
                    }
                    if pc + 2 < end_pc && ops[pc + 2].op == 14 {
                        let target_pc = find_target(ops, ops[pc + 2].arg).unwrap();
                        let target_bb = an.bb_map[&target_pc];
                        let fall_bb = an.bb_map[&(pc + 3)];
                        if target_pc <= pc {
                            let bb_ops = (pc + 3 - start_pc) as i64;
                            let _ = writeln!(
                                out,
                                "                if {pred} {{ bb = {fall_bb}; }} else {{ c.aot_steps_used += {bb_ops}; c.aot_steps_left -= {bb_ops}; if h.reclaim || c.aot_steps_left <= 0 {{ c.aot_status = aot_status::Deopt; c.aot_deopts += 1; deopt_pc = {target_pc}; deopt_ops = {a}; break; }} bb = {target_bb}; }}"
                            );
                        } else {
                            let _ = writeln!(out, "                bb = if {pred} {{ {fall_bb} }} else {{ {target_bb} }};");
                        }
                        terminated = true;
                        break;
                    }
                    let _ = writeln!(out, "                s{a} = boolean({pred});");
                    pc += 2;
                    continue;
                }
            }

            // Peephole 3c: Typeof; Const "string"|"number"|"boolean"|"undefined"|"function"|"object"; StrictEq [; JumpIfFalse]
            if ins.op == 78 && pc + 2 < end_pc && ops[pc + 1].op == 1 && ops[pc + 2].op == 11 {
                let k = ops[pc + 1].arg as usize;
                let cval = prog.constants[f.constants + k];
                let a = d - 1;
                let pred = if const_is_ascii(prog, cval, "string") {
                    Some(format!("s{a}.is_string()"))
                } else if const_is_ascii(prog, cval, "number") {
                    Some(format!("s{a}.is_number()"))
                } else if const_is_ascii(prog, cval, "boolean") {
                    Some(format!("s{a}.is_bool()"))
                } else if const_is_ascii(prog, cval, "undefined") {
                    Some(format!("s{a}.is_undefined()"))
                } else if const_is_ascii(prog, cval, "function") {
                    Some(format!("aot_is_function(h, s{a})"))
                } else if const_is_ascii(prog, cval, "object") {
                    Some(format!("(s{a}.is_null() || (s{a}.is_object() && !aot_is_function(h, s{a})))"))
                } else {
                    None
                };
                if let Some(pred) = pred {
                    if pc + 3 < end_pc && ops[pc + 3].op == 14 {
                        let target_pc = find_target(ops, ops[pc + 3].arg).unwrap();
                        let target_bb = an.bb_map[&target_pc];
                        let fall_bb = an.bb_map[&(pc + 4)];
                        if target_pc > pc {
                            let _ = writeln!(out, "                bb = if {pred} {{ {fall_bb} }} else {{ {target_bb} }};");
                            terminated = true;
                            break;
                        }
                    }
                    let _ = writeln!(out, "                s{a} = boolean({pred});");
                    pc += 3;
                    continue;
                }
            }

            // Peephole 4: StrictEq; JumpIfFalse target
            if ins.op == 11 && pc + 1 < end_pc && ops[pc + 1].op == 14 {
                let target_pc = find_target(ops, ops[pc + 1].arg).unwrap();
                let target_bb = an.bb_map[&target_pc];
                let fall_bb = an.bb_map[&(pc + 2)];
                let a = d - 2;
                let b = d - 1;
                let _ = writeln!(out, "                let eq = aot_strict_eq(job, cache, s{a}, s{b});");
                emit_check(out, pc + 1, a);
                if target_pc <= pc {
                    let bb_ops = (pc + 2 - start_pc) as i64;
                    let _ = writeln!(
                        out,
                        "                if eq {{ bb = {fall_bb}; }} else {{ c.aot_steps_used += {bb_ops}; c.aot_steps_left -= {bb_ops}; if h.reclaim || c.aot_steps_left <= 0 {{ c.aot_status = aot_status::Deopt; c.aot_deopts += 1; deopt_pc = {target_pc}; deopt_ops = {a}; break; }} bb = {target_bb}; }}"
                    );
                } else {
                    let _ = writeln!(out, "                bb = if eq {{ {fall_bb} }} else {{ {target_bb} }};");
                }
                terminated = true;
                break;
            }

            // Peephole 5: Not; JumpIfFalse target
            if ins.op == 12 && pc + 1 < end_pc && ops[pc + 1].op == 14 {
                let target_pc = find_target(ops, ops[pc + 1].arg).unwrap();
                let target_bb = an.bb_map[&target_pc];
                let fall_bb = an.bb_map[&(pc + 2)];
                let a = d - 1;
                if target_pc <= pc {
                    let bb_ops = (pc + 2 - start_pc) as i64;
                    let _ = writeln!(
                        out,
                        "                if !aot_truthy(h, s{a}) {{ bb = {fall_bb}; }} else {{ c.aot_steps_used += {bb_ops}; c.aot_steps_left -= {bb_ops}; if h.reclaim || c.aot_steps_left <= 0 {{ c.aot_status = aot_status::Deopt; c.aot_deopts += 1; deopt_pc = {target_pc}; deopt_ops = {a}; break; }} bb = {target_bb}; }}"
                    );
                } else {
                    let _ = writeln!(out, "                bb = if aot_truthy(h, s{a}) {{ {target_bb} }} else {{ {fall_bb} }};");
                }
                terminated = true;
                break;
            }

            // Emit single instruction
            match ins.op {
                1 => {
                    // Const
                    let c = prog.constants[f.constants + arg];
                    if let Some(w) = const_word(c) {
                        let _ = writeln!(out, "                s{d} = Value {{ word: {w} }};");
                    } else {
                        let _ = writeln!(out, "                s{d} = h.constants[cb + {arg}];");
                    }
                }
                2 => {
                    let _ = writeln!(out, "                s{d} = js_undefined();");
                }
                3 => {
                    if an.deferred_arg_slots.contains(&arg) {
                        let _ = writeln!(
                            out,
                            "                if l{arg}.is_hole() {{ l{arg} = aot_make_arguments(job, cache, {fid}, callee, argc, a0, a1, a2, a3, extra_base, false, 0); }}"
                        );
                        emit_check(out, pc + 1, d);
                    }
                    let _ = writeln!(out, "                s{d} = l{arg};");
                }
                4 => {
                    let _ = writeln!(out, "                l{arg} = s{};", d - 1);
                }
                5 => {}
                6 => {
                    let _ = writeln!(out, "                s{d} = s{};", d - 1);
                }
                92 => {
                    let _ = writeln!(out, "                s{d} = s{}; s{} = s{};", d - 2, d + 1, d - 1);
                }
                167 => {
                    let _ = writeln!(
                        out,
                        "                s{d} = s{}; s{} = s{}; s{} = s{};",
                        d - 3,
                        d + 1,
                        d - 2,
                        d + 2,
                        d - 1
                    );
                }
                11 => {
                    let a = d - 2;
                    let b = d - 1;
                    let _ = writeln!(out, "                s{a} = boolean(aot_strict_eq(job, cache, s{a}, s{b}));");
                    emit_check(out, pc + 1, a);
                }
                12 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = boolean(!aot_truthy(h, s{a}));");
                }
                13 => {
                    let target_pc = find_target(ops, ins.arg).unwrap();
                    let target_bb = an.bb_map[&target_pc];
                    if target_pc <= pc {
                        let bb_ops = (pc + 1 - start_pc) as i64;
                        let _ = writeln!(
                            out,
                            "                c.aot_steps_used += {bb_ops}; c.aot_steps_left -= {bb_ops}; if h.reclaim || c.aot_steps_left <= 0 {{ c.aot_status = aot_status::Deopt; c.aot_deopts += 1; deopt_pc = {target_pc}; deopt_ops = {d}; break; }}"
                        );
                    }
                    let _ = writeln!(out, "                bb = {target_bb};");
                    terminated = true;
                    break;
                }
                14 => {
                    let target_pc = find_target(ops, ins.arg).unwrap();
                    let target_bb = an.bb_map[&target_pc];
                    let fall_bb = an.bb_map[&(pc + 1)];
                    let a = d - 1;
                    if target_pc <= pc {
                        let bb_ops = (pc + 1 - start_pc) as i64;
                        let _ = writeln!(
                            out,
                            "                if aot_truthy(h, s{a}) {{ bb = {fall_bb}; }} else {{ c.aot_steps_used += {bb_ops}; c.aot_steps_left -= {bb_ops}; if h.reclaim || c.aot_steps_left <= 0 {{ c.aot_status = aot_status::Deopt; c.aot_deopts += 1; deopt_pc = {target_pc}; deopt_ops = {a}; break; }} bb = {target_bb}; }}"
                        );
                    } else {
                        let _ = writeln!(out, "                bb = if aot_truthy(h, s{a}) {{ {fall_bb} }} else {{ {target_bb} }};");
                    }
                    terminated = true;
                    break;
                }
                15 => {
                    let a = d - 1;
                    if an.has_handlers {
                        let _ = writeln!(
                            out,
                            "                if hs.len > 0 {{ var ret_fin = false; while hs.len > 0 {{ let hh = hs.pop(); if hh.kind == HandlerKind.Finally {{ hs.push(Handler {{ frame: 0, pc: hh.pc, operands: hh.operands, locals: 0, kind: HandlerKind.Return, value: s{a} }}); bb = hh.pc; ret_fin = true; break; }} }} if ret_fin {{ continue; }} }}"
                        );
                    }
                    let _ = writeln!(out, "                return s{a};");
                    terminated = true;
                    break;
                }
                7 | 8 | 9 | 10 | 33 | 34 | 38 | 39 | 40 | 41 | 63 | 64 | 65 | 66 | 67 | 68 | 70
                | 73 | 74 | 75 | 76 | 77 => {
                    let a = d - 2;
                    let b = d - 1;
                    let op_code = ins.op;
                    // Inline numeric fast path for all arithmetic/comparison/bitwise ops!
                    match op_code {
                        7 | 73 => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() && s{b}.is_number() {{ number(s{a}.num() + s{b}.num()) }} else {{ aot_binary(job, loops, cache, memo, {op_code}, s{a}, s{b}) }};");
                        }
                        8 => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() && s{b}.is_number() {{ number(s{a}.num() - s{b}.num()) }} else {{ aot_binary(job, loops, cache, memo, {op_code}, s{a}, s{b}) }};");
                        }
                        9 => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() && s{b}.is_number() {{ number(s{a}.num() * s{b}.num()) }} else {{ aot_binary(job, loops, cache, memo, {op_code}, s{a}, s{b}) }};");
                        }
                        10 | 74 => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() && s{b}.is_number() {{ boolean(s{a}.num() < s{b}.num()) }} else {{ aot_binary(job, loops, cache, memo, {op_code}, s{a}, s{b}) }};");
                        }
                        38 | 75 => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() && s{b}.is_number() {{ boolean(s{a}.num() > s{b}.num()) }} else {{ aot_binary(job, loops, cache, memo, {op_code}, s{a}, s{b}) }};");
                        }
                        39 | 76 => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() && s{b}.is_number() {{ boolean(s{a}.num() <= s{b}.num()) }} else {{ aot_binary(job, loops, cache, memo, {op_code}, s{a}, s{b}) }};");
                        }
                        40 | 77 => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() && s{b}.is_number() {{ boolean(s{a}.num() >= s{b}.num()) }} else {{ aot_binary(job, loops, cache, memo, {op_code}, s{a}, s{b}) }};");
                        }
                        _ => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() && s{b}.is_number() {{ arithmetic({op_code}, s{a}.num(), s{b}.num()) }} else {{ aot_binary(job, loops, cache, memo, {op_code}, s{a}, s{b}) }};");
                        }
                    }
                    emit_check(out, pc + 1, a);
                }
                35 | 36 | 69 | 112 | 113 | 114 => {
                    let a = d - 1;
                    let op_code = ins.op;
                    match op_code {
                        113 => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() {{ number(s{a}.num() + 1.0) }} else {{ aot_unary(job, loops, cache, memo, {op_code}, s{a}) }};");
                        }
                        114 => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() {{ number(s{a}.num() - 1.0) }} else {{ aot_unary(job, loops, cache, memo, {op_code}, s{a}) }};");
                        }
                        35 => {
                            let _ = writeln!(out, "                s{a} = if s{a}.is_number() {{ number(-s{a}.num()) }} else {{ aot_unary(job, loops, cache, memo, {op_code}, s{a}) }};");
                        }
                        _ => {
                            let _ = writeln!(out, "                s{a} = aot_unary(job, loops, cache, memo, {op_code}, s{a});");
                        }
                    }
                    emit_check(out, pc + 1, a);
                }
                37 => {
                    let a = d - 2;
                    let b = d - 1;
                    let _ = writeln!(out, "                if !s{a}.is_number() || !s{b}.is_number() {{ s{a}, s{b} = aot_numeric2(job, loops, cache, memo, s{a}, s{b}); }}");
                    emit_check(out, pc + 1, a);
                }
                45 => {
                    let _ = writeln!(out, "                s{d} = callee;");
                }
                46 => {
                    let _ = writeln!(out, "                s{d} = slot(h, cap_base + {arg});");
                }
                47 => {
                    let _ = writeln!(out, "                s{d} = aot_new_cell(job, cache, false, false);");
                    emit_check(out, pc + 1, d);
                }
                197 => {
                    let _ = writeln!(out, "                s{d} = aot_new_cell(job, cache, true, false);");
                    emit_check(out, pc + 1, d);
                }
                198 => {
                    let _ = writeln!(out, "                s{d} = aot_new_cell(job, cache, true, true);");
                    emit_check(out, pc + 1, d);
                }
                48 => {
                    let _ = writeln!(out, "                aot_init_cell(job, cache, s{}, s{});", d - 2, d - 1);
                    emit_check(out, pc + 1, d - 2);
                }
                49 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                {{ let cv = aot_read_cell_fast(h, s{a}); s{a} = if !cv.is_hole() {{ cv }} else {{ aot_read_cell(job, cache, s{a}) }}; }}");
                    emit_check(out, pc + 1, a);
                }
                50 => {
                    let _ = writeln!(out, "                aot_write_cell(job, cache, s{}, s{});", d - 2, d - 1);
                    emit_check(out, pc + 1, d - 2);
                }
                78 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_typeof(job, cache, s{a});");
                    emit_check(out, pc + 1, a);
                }
                79 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_get_named(job, loops, cache, memo, {site_pc}, s{a}, h.constants[cb + {arg}]);");
                    emit_check(out, pc + 1, a);
                }
                80 | 151 => {
                    let a = d - 2;
                    let b = d - 1;
                    let strict = ins.op == 151 || f.strict;
                    let _ = writeln!(out, "                s{a} = aot_set_named(job, loops, cache, memo, {site_pc}, s{a}, h.constants[cb + {arg}], s{b}, {strict});");
                    emit_check(out, pc + 1, a);
                }
                90 => {
                    let a = d - 2;
                    let b = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_get_elem(job, loops, cache, memo, {site_pc}, s{a}, s{b});");
                    emit_check(out, pc + 1, a);
                }
                91 | 152 => {
                    let a = d - 3;
                    let b = d - 2;
                    let v = d - 1;
                    let strict = ins.op == 152 || f.strict;
                    let _ = writeln!(out, "                s{a} = aot_set_elem(job, loops, cache, memo, s{a}, s{b}, s{v}, {strict});");
                    emit_check(out, pc + 1, a);
                }
                106 | 107 => {
                    let throws = ins.op == 106;
                    let _ = writeln!(out, "                s{d} = aot_get_global(job, loops, cache, memo, {site_pc}, h.constants[cb + {arg}], {throws});");
                    emit_check(out, pc + 1, d);
                }
                105 => {
                    let _ = writeln!(out, "                s{d} = h.global;");
                }
                86 => {
                    let _ = writeln!(out, "                s{d} = aot_this(job, cache, receiver, {}, true);", f.strict);
                    emit_check(out, pc + 1, d);
                }
                145 => {
                    let _ = writeln!(out, "                s{d} = receiver;");
                }
                16 => {
                    let _ = writeln!(out, "                s{d} = aot_new_object(job, cache, true);");
                    emit_check(out, pc + 1, d);
                }
                84 => {
                    let _ = writeln!(out, "                s{d} = aot_new_object(job, cache, false);");
                    emit_check(out, pc + 1, d);
                }
                87 => {
                    let _ = writeln!(out, "                s{d} = aot_new_array(job, cache);");
                    emit_check(out, pc + 1, d);
                }
                88 => {
                    let a = d - 2;
                    let b = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_append(job, loops, cache, memo, s{a}, s{b});");
                    emit_check(out, pc + 1, a);
                }
                89 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_append_hole(job, cache, s{a});");
                    emit_check(out, pc + 1, a);
                }
                81 | 103 | 104 => {
                    let a = d - 2;
                    let b = d - 1;
                    let half = match ins.op { 81 => 0, 103 => 1, _ => 2 };
                    let _ = writeln!(out, "                s{a} = aot_define_named(job, loops, cache, memo, {site_pc}, s{a}, h.constants[cb + {arg}], s{b}, {half});");
                    emit_check(out, pc + 1, a);
                }
                130 => {
                    let a = d - 3;
                    let b = d - 2;
                    let v = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_define_elem(job, loops, cache, memo, s{a}, s{b}, s{v}, 0);");
                    emit_check(out, pc + 1, a);
                }
                43 | 102 => {
                    let child_fid = prog.children[f.children + arg] as usize;
                    let caps = prog.functions[child_fid].captures;
                    let is_method = ins.op == 102;
                    let cap_start = d - caps;
                    let home_expr = if is_method {
                        format!("s{}", cap_start - 1)
                    } else {
                        "js_undefined()".to_string()
                    };
                    if caps == 0 {
                        let _ = writeln!(out, "                s{cap_start} = aot_closure(job, cache, {child_fid}, 0, 0, {home_expr});");
                    } else {
                        let _ = write!(out, "                {{ let cm = c.aot_args.len;");
                        for ci in 0..caps {
                            let _ = write!(out, " c.aot_args.push(s{});", cap_start + ci);
                        }
                        let _ = writeln!(out, " s{cap_start} = aot_closure(job, cache, {child_fid}, cm, {caps}, {home_expr}); c.aot_args.resize(cm); }}");
                    }
                    emit_check(out, pc + 1, cap_start);
                }
                44 | 83 | 94 => {
                    let is_method = ins.op == 83;
                    let is_construct = ins.op == 94;
                    let base = d - arg - if is_method { 2 } else { 1 };
                    let callee_s = if is_method { base + 1 } else { base };
                    let first_s = callee_s + 1;
                    let recv_expr = if is_method {
                        format!("s{base}")
                    } else {
                        "js_undefined()".to_string()
                    };
                    let a0 = if arg > 0 { format!("s{first_s}") } else { "js_undefined()".to_string() };
                    let a1 = if arg > 1 { format!("s{}", first_s + 1) } else { "js_undefined()".to_string() };
                    let a2 = if arg > 2 { format!("s{}", first_s + 2) } else { "js_undefined()".to_string() };
                    let a3 = if arg > 3 { format!("s{}", first_s + 3) } else { "js_undefined()".to_string() };
                    if arg <= 4 {
                        if is_construct {
                            let _ = writeln!(
                                out,
                                "                s{base} = aot_call_slow(job, loops, cache, memo, s{callee_s}, js_undefined(), {arg}, {a0}, {a1}, {a2}, {a3}, 0, false, true);"
                            );
                        } else {
                            let _ = writeln!(
                                out,
                                "                s{base} = aot_call(job, loops, cache, memo, s{callee_s}, {recv_expr}, {arg}, {a0}, {a1}, {a2}, {a3}, 0, {is_method});"
                            );
                        }
                    } else {
                        let _ = write!(out, "                {{ let am = c.aot_args.len;");
                        for ai in 4..arg {
                            let _ = write!(out, " c.aot_args.push(s{});", first_s + ai);
                        }
                        if is_construct {
                            let _ = writeln!(
                                out,
                                " s{base} = aot_call_slow(job, loops, cache, memo, s{callee_s}, js_undefined(), {arg}, {a0}, {a1}, {a2}, {a3}, am, false, true); c.aot_args.resize(am); }}"
                            );
                        } else {
                            let _ = writeln!(
                                out,
                                " s{base} = aot_call(job, loops, cache, memo, s{callee_s}, {recv_expr}, {arg}, {a0}, {a1}, {a2}, {a3}, am, {is_method}); c.aot_args.resize(am); }}"
                            );
                        }
                    }
                    emit_check(out, pc + 1, base);
                }
                119 | 120 | 121 => {
                    let is_method = ins.op == 120;
                    let is_construct = ins.op == 121;
                    let base = d - if is_method { 3 } else { 2 };
                    let callee_s = if is_method { base + 1 } else { base };
                    let arr_s = d - 1;
                    let recv_expr = if is_method {
                        format!("s{base}")
                    } else {
                        "js_undefined()".to_string()
                    };
                    let _ = writeln!(
                        out,
                        "                s{base} = aot_call_spread(job, loops, cache, memo, s{callee_s}, {recv_expr}, s{arr_s}, {is_method}, {is_construct});"
                    );
                    emit_check(out, pc + 1, base);
                }
                122 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                aot_check_spread(job, cache, s{a});");
                    emit_check(out, pc + 1, a);
                }
                101 => {
                    let _ = writeln!(out, "                s{d} = aot_make_arguments(job, cache, {fid}, callee, argc, a0, a1, a2, a3, extra_base, false, 0);");
                    emit_check(out, pc + 1, d);
                }
                179 => {
                    let _ = writeln!(out, "                s{d} = aot_make_arguments(job, cache, {fid}, callee, argc, a0, a1, a2, a3, extra_base, true, {arg});");
                    emit_check(out, pc + 1, d);
                }
                115 => {
                    let _ = writeln!(out, "                s{d} = aot_regexp(job, cache, {fid}, {pc}, h.constants[cb + {arg}]);");
                    emit_check(out, pc + 1, d);
                }
                85 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_to_string(job, loops, cache, memo, s{a});");
                    emit_check(out, pc + 1, a);
                }
                93 => {
                    let a = d - 2;
                    let b = d - 1;
                    let _ = writeln!(out, "                s{b} = aot_to_property_key(job, loops, cache, memo, s{a}, s{b});");
                    emit_check(out, pc + 1, a);
                }
                95 => {
                    let a = d - 2;
                    let b = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_set_proto(job, loops, cache, memo, s{a}, s{b});");
                    emit_check(out, pc + 1, a);
                }
                96 => {
                    let a = d - 2;
                    let b = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_instanceof(job, loops, cache, memo, s{a}, s{b});");
                    emit_check(out, pc + 1, a);
                }
                97 | 153 => {
                    let a = d - 2;
                    let b = d - 1;
                    let strict = ins.op == 153 || f.strict;
                    let _ = writeln!(out, "                s{a} = aot_delete(job, loops, cache, memo, s{a}, s{b}, {strict});");
                    emit_check(out, pc + 1, a);
                }
                98 => {
                    let a = d - 2;
                    let b = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_in(job, loops, cache, memo, s{a}, s{b});");
                    emit_check(out, pc + 1, a);
                }
                99 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_for_in_start(job, loops, cache, memo, s{a});");
                    emit_check(out, pc + 1, a);
                }
                100 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a}, s{d} = aot_for_in_next(job, loops, cache, memo, s{a});");
                    emit_check(out, pc + 1, a);
                }
                116 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_get_iterator(job, loops, cache, memo, s{a}, false);");
                    emit_check(out, pc + 1, a);
                }
                117 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                aot_require_object(job, cache, s{a});");
                    emit_check(out, pc + 1, a);
                }
                127 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                aot_require_coercible(job, cache, s{a});");
                    emit_check(out, pc + 1, a);
                }
                128 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_own_keys(job, loops, cache, memo, s{a});");
                    emit_check(out, pc + 1, a);
                }
                129 => {
                    let a = d - 2;
                    let b = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_is_enumerable(job, loops, cache, memo, s{a}, s{b});");
                    emit_check(out, pc + 1, a);
                }
                180 => {
                    let a = d - 2;
                    let b = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_copy_data(job, loops, cache, memo, s{a}, s{b});");
                    emit_check(out, pc + 1, a);
                }
                174 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = boolean(s{a}.is_object() && node(h, s{a}.id()).kind == node_kind::Binding);");
                }
                175 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = boolean(javascript_object(h, s{a}));");
                }
                176 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                s{a} = aot_this(job, cache, s{a}, false, true);");
                    emit_check(out, pc + 1, a);
                }
                42 => {
                    let _ = writeln!(out, "                aot_throw_error(job, cache, {}, {fid});", ins.arg);
                    emit_check(out, pc + 1, d);
                }
                55 => {
                    let a = d - 1;
                    let _ = writeln!(out, "                c.aot_exc = s{a}; c.aot_status = aot_status::Throw; c.aot_throws += 1;");
                    emit_check(out, pc + 1, a);
                    terminated = true;
                    break;
                }
                56 => {
                    let target_pc = find_target(ops, ins.arg).unwrap();
                    let target_bb = an.bb_map[&target_pc];
                    let _ = writeln!(
                        out,
                        "                hs.push(Handler {{ frame: 0, pc: {target_bb}, operands: {d}, locals: {target_pc}, kind: HandlerKind.Catch }});"
                    );
                }
                57 => {
                    let target_pc = find_target(ops, ins.arg).unwrap();
                    let target_bb = an.bb_map[&target_pc];
                    let _ = writeln!(
                        out,
                        "                hs.push(Handler {{ frame: 0, pc: {target_bb}, operands: {d}, locals: {target_pc}, kind: HandlerKind.Finally }});"
                    );
                }
                58 => {
                    let _ = writeln!(out, "                if hs.len > 0 {{ hs.pop(); }}");
                }
                59 => {
                    let _ = writeln!(out, "                if hs.len > 0 {{ hs[hs.len - 1].kind = HandlerKind.Normal; }}");
                }
                71 => {
                    let next_bb = an.bb_map[&(pc + 1)];
                    let _ = writeln!(
                        out,
                        "                if hs.len > 0 {{ let tgt = hs[hs.len - 1].pc; hs[hs.len - 1].kind = HandlerKind.Jump; hs[hs.len - 1].pc = {next_bb}; hs[hs.len - 1].locals = {}; bb = tgt; }}",
                        pc + 1
                    );
                    terminated = true;
                    break;
                }
                72 => {
                    let _ = writeln!(out, "                if hs.len > 0 {{ hs.pop(); }}");
                }
                118 => {
                    let _ = writeln!(
                        out,
                        "                s{d} = boolean(hs.len > 0 && hs[hs.len - 1].kind == HandlerKind.Throw);"
                    );
                }
                170 => {
                    let _ = writeln!(
                        out,
                        "                s{d} = if hs.len > 0 && hs[hs.len - 1].kind == HandlerKind.Throw {{ hs[hs.len - 1].value }} else {{ js_undefined() }};"
                    );
                }
                172 => {
                    let _ = writeln!(
                        out,
                        "                s{d} = boolean(hs.len > 0 && hs[hs.len - 1].kind == HandlerKind.Cancel);"
                    );
                }
                60 => {
                    let next_bb = if pc + 1 < ops.len() && an.depths[pc + 1] >= 0 {
                        an.bb_map[&(pc + 1)]
                    } else {
                        0
                    };
                    let _ = writeln!(
                        out,
                        "                if hs.len > 0 {{ let ch = hs.pop(); match ch.kind {{ Return => {{ var rf = false; while hs.len > 0 {{ let hh = hs.pop(); if hh.kind == HandlerKind.Finally {{ hs.push(Handler {{ frame: 0, pc: hh.pc, operands: hh.operands, locals: hh.locals, kind: HandlerKind.Return, value: ch.value }}); bb = hh.pc; rf = true; break; }} }} if rf {{ continue; }} return ch.value; }}, Throw => {{ c.aot_exc = ch.value; c.aot_status = aot_status::Throw; }}, Jump => {{ bb = ch.pc; continue; }}, _ => {{ bb = {next_bb}; continue; }} }} }} else {{ bb = {next_bb}; continue; }}"
                    );
                    emit_check(out, pc + 1, d);
                    terminated = true;
                    break;
                }
                _ => unreachable!("unsupported op {}", ins.op),
            }
            pc += 1;
        }
        if !terminated {
            if bb_idx + 1 < an.bb_starts.len() {
                let _ = writeln!(out, "                bb = {};", bb_idx + 1);
            } else {
                let _ = writeln!(out, "                return js_undefined();");
            }
        }
        let _ = writeln!(out, "            }},");
    }
    if an.has_handlers {
        let mut catch_depths = BTreeSet::new();
        for (i, &ins) in ops.iter().enumerate() {
            if ins.op == 56 && an.depths[i] >= 0 {
                catch_depths.insert(an.depths[i] as usize);
            }
        }
        let _ = writeln!(out, "            -1 => {{");
        let _ = writeln!(out, "                var handled = false;");
        let _ = writeln!(out, "                while hs.len > 0 {{");
        let _ = writeln!(out, "                    let hh = hs.pop();");
        let _ = writeln!(out, "                    if hh.kind == HandlerKind.Catch {{");
        let _ = writeln!(out, "                        c.aot_status = aot_status::Ok; bb = hh.pc;");
        if !catch_depths.is_empty() {
            let _ = write!(out, "                        match hh.operands {{ ");
            for cd in &catch_depths {
                let _ = write!(out, "{cd} => {{ s{cd} = c.aot_exc; }}, ");
            }
            let _ = writeln!(out, "_ => {{}} }}");
        }
        let _ = writeln!(out, "                        handled = true; break;");
        let _ = writeln!(out, "                    }}");
        let _ = writeln!(out, "                    if hh.kind == HandlerKind.Finally {{");
        let _ = writeln!(out, "                        c.aot_status = aot_status::Ok;");
        let _ = writeln!(out, "                        hs.push(Handler {{ frame: 0, pc: hh.pc, operands: hh.operands, locals: hh.locals, kind: HandlerKind.Throw, value: c.aot_exc }});");
        let _ = writeln!(out, "                        bb = hh.pc; handled = true; break;");
        let _ = writeln!(out, "                    }}");
        let _ = writeln!(out, "                }}");
        let _ = writeln!(out, "                if !handled {{ break; }}");
        let _ = writeln!(out, "            }},");
    }
    let _ = writeln!(out, "            _ => {{ return js_undefined(); }},");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "    }}");

    // Shared Deopt frame serializer (runs ONLY on the 0.002% deopt path!).
    let _ = writeln!(out, "    if c.aot_status == aot_status::Deopt && deopt_pc >= 0 {{");
    let _ = writeln!(out, "        let ls = c.aot_deopt_vals.len;");
    for l in 0..f.locals {
        let _ = writeln!(out, "        c.aot_deopt_vals.push(l{l});");
    }
    let _ = writeln!(out, "        let as_ = c.aot_deopt_vals.len;");
    let _ = writeln!(out, "        for ai in argc {{ c.aot_deopt_vals.push(aot_arg(argc, a0, a1, a2, a3, c.aot_args, extra_base, ai)); }}");
    let _ = writeln!(out, "        let os = c.aot_deopt_vals.len;");
    for s in 0..an.max_depth {
        let _ = writeln!(out, "        if {s} < deopt_ops {{ c.aot_deopt_vals.push(s{s}); }}");
    }
    let _ = writeln!(out, "        let hs_s = c.aot_deopt_handlers.len;");
    if an.has_handlers {
        let _ = writeln!(out, "        for hh in hs {{ var dh = hh; dh.pc = hh.locals; c.aot_deopt_handlers.push(dh); }}");
    }
    let _ = writeln!(
        out,
        "        c.aot_deopt_frames.push(AotDeoptFrame {{ fid: {fid}, rel_pc: deopt_pc, callee: callee, receiver: receiver, argc: argc, locals_start: ls, locals_len: {}, args_start: as_, args_len: argc, ops_start: os, ops_len: deopt_ops, handlers_start: hs_s, handlers_len: c.aot_deopt_handlers.len - hs_s }});",
        f.locals
    );
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out, "    return js_undefined();");
    let _ = writeln!(out, "}}");
}

pub struct AotStats {
    pub total_functions: usize,
    pub compiled_functions: usize,
    pub compiled_insns: usize,
    pub goose_bytes: usize,
}

/// Generate `aot_services.goose` from validated `bbp-services.gsp` bytes.
/// `mode` may be `"off"`, `"all"`, or `"topN"` (with an optional rank file) / `"hotN"`.
pub fn generate(gsp_bytes: &[u8], mode: &str, hot_ids: Option<&[usize]>) -> (String, AotStats) {
    let prog = parse_gsp(gsp_bytes);
    let total_functions = prog.functions.len();

    if mode == "off" {
        let stub = include_str!("../../crates/big-boy-pants-js/src/aot_services.goose").to_string();
        return (
            stub,
            AotStats {
                total_functions,
                compiled_functions: 0,
                compiled_insns: 0,
                goose_bytes: 0,
            },
        );
    }

    let limit_n: Option<usize> = mode.strip_prefix("top").and_then(|s| s.parse().ok());

    let mut analyzed: Vec<(usize, AnalyzedFn)> = Vec::new();
    for f in &prog.functions {
        if let Some(an) = analyze_fn(&prog, f) {
            analyzed.push((f.id, an));
        }
    }

/// Ranked service function IDs from Penpot `app.main` (Step 1 profile, top 500
/// covering 99.38% of all executed service bytecode steps). Used as the default
/// ranking for `LIGHT_CLJS_BBP_AOT=topN` when `LIGHT_CLJS_BBP_AOT_RANKS` is unset.
const DEFAULT_HOT_FIDS: &[usize] = &[
    1262, 2644, 271, 490, 2917, 497, 1598, 1742, 2219, 1040, 2645, 501, 1012, 848, 2877, 2883,
    1858, 824, 1849, 1255, 2875, 815, 910, 575, 1483, 1743, 2099, 488, 138, 615, 1824, 919, 1258,
    656, 2149, 34, 1259, 1261, 286, 1857, 2822, 2798, 1522, 1481, 2854, 653, 2450, 657, 732, 891,
    749, 646, 479, 83, 2451, 1260, 1582, 2340, 2076, 1265, 1550, 2148, 649, 735, 645, 1215, 604,
    477, 1546, 268, 1359, 1637, 1013, 887, 10, 1635, 654, 925, 1071, 2797, 747, 2884, 2646, 1856,
    1360, 1364, 841, 1534, 916, 731, 756, 838, 1475, 352, 491, 1368, 2871, 2341, 2245, 1559, 2339,
    2479, 2642, 2882, 284, 282, 572, 1213, 2170, 2647, 842, 2342, 2848, 251, 1636, 1346, 1855, 86,
    2139, 2169, 23, 733, 1584, 846, 2863, 799, 1590, 843, 512, 1815, 1631, 1894, 1136, 571, 1589,
    475, 2922, 1893, 498, 1235, 890, 22, 274, 639, 623, 2138, 2816, 2864, 117, 2135, 1206, 262,
    1376, 1238, 608, 46, 29, 819, 170, 704, 1229, 680, 844, 922, 2870, 893, 2278, 1351, 892, 443,
    750, 2052, 2519, 2244, 429, 1912, 1200, 1583, 679, 1497, 2130, 830, 683, 1736, 4, 1355, 1650,
    1433, 160, 1909, 1427, 1536, 489, 430, 2827, 2144, 2077, 462, 2888, 1851, 14, 1908, 1595, 978,
    1006, 1588, 102, 825, 1065, 2896, 71, 2220, 1241, 677, 1349, 2876, 1198, 1030, 132, 252, 648,
    2866, 606, 684, 2226, 2167, 1256, 854, 755, 1357, 283, 1033, 105, 182, 266, 143, 461, 1251,
    840, 702, 259, 1347, 2829, 1132, 706, 156, 2243, 685, 340, 1352, 964, 1542, 1520, 2172, 1239,
    1042, 861, 1526, 142, 444, 459, 1600, 1544, 1911, 823, 675, 2792, 961, 2406, 738, 473, 2221,
    619, 1231, 1524, 1485, 930, 2794, 1614, 2343, 873, 1532, 1888, 431, 1134, 1242, 124, 836, 2818,
    570, 2853, 1094, 1540, 261, 1554, 1528, 932, 226, 826, 1581, 827, 1044, 321, 820, 121, 644,
    1632, 2168, 2899, 134, 746, 1931, 939, 219, 647, 2228, 1217, 1007, 1272, 1137, 2125, 1586, 287,
    620, 1556, 1868, 894, 797, 228, 560, 1513, 1014, 969, 277, 957, 280, 618, 2898, 1518, 181, 966,
    87, 1740, 255, 503, 93, 2129, 569, 1895, 800, 638, 1707, 1848, 316, 456, 1847, 558, 2300, 428,
    834, 2912, 2914, 924, 1639, 1365, 1369, 2878, 624, 1096, 1234, 1910, 1218, 1243, 2523, 519,
    499, 2181, 1344, 2276, 2231, 1735, 114, 949, 947, 2815, 92, 507, 435, 302, 2229, 2242, 1216,
    1620, 2641, 1619, 1000, 112, 632, 515, 2913, 2897, 1507, 2614, 2330, 1170, 441, 973, 2217,
    1638, 2224, 1992, 612, 2441, 2087, 2282, 221, 736, 1965, 2227, 2230, 1820, 212, 1046, 2234,
    2789, 1201, 2233, 2235, 514, 1400, 631, 1744, 91, 1675, 963, 1232, 613, 502, 27, 1148, 1199,
    2141, 2143, 1196, 436, 2472, 1838, 954, 1499, 44, 982, 1257, 327, 235, 2817, 936, 1487, 518,
    933, 928, 414, 796, 1203, 2100, 1594, 326, 1407, 2677, 1679, 831, 1219, 2392, 401, 2793, 1673,
    2881, 1482, 1837, 397, 2134, 95, 801, 853, 2412, 1610, 1621, 2171, 535, 1493, 2828, 1630, 455,
    1373, 565, 480, 1700, 292, 2421, 1657, 626, 179, 995, 1149, 1003, 2624,
];

    let selected: Vec<(usize, AnalyzedFn)> = if let Some(k) = limit_n {
        let ranks = hot_ids.unwrap_or(DEFAULT_HOT_FIDS);
        let mut rank_pos = BTreeMap::new();
        for (idx, &fid) in ranks.iter().enumerate() {
            rank_pos.insert(fid, idx);
        }
        analyzed.sort_by_key(|(fid, _)| rank_pos.get(fid).copied().unwrap_or(usize::MAX));
        analyzed.truncate(k);
        analyzed.sort_by_key(|(fid, _)| *fid);
        analyzed
    } else {
        analyzed
    };

    let compiled_functions = selected.len();
    let compiled_insns: usize = selected.iter().map(|(fid, _)| prog.functions[*fid].count).sum();

    let mut out = String::with_capacity(compiled_insns * 120 + 8192);
    out.push_str("import std;\n");
    out.push_str("import .source_vm;\n");
    out.push_str("import .jit;\n");
    out.push_str("import .aot_runtime;\n");
    out.push_str("import .compiler_intrinsics;\n");
    out.push_str("import .realm;\n");
    out.push_str("import .vm;\n");
    out.push_str("import .export_schema;\n\n");
    out.push_str("namespace source;\n\n");

    let _ = writeln!(out, "inline fn aot_image_hash() -> u64 {{ return {}; }}", prog.hash);

    // Compact bitmap lookup for aot_has(fid) -> O(1) 2-instruction check!
    let n_words = (total_functions + 63) / 64;
    let mut bitmap = vec![0u64; n_words];
    for (fid, _) in &selected {
        bitmap[*fid / 64] |= 1u64 << (*fid % 64);
    }
    let _ = write!(out, "let aot_bitmap: u64[{n_words}] = [");
    for (i, w) in bitmap.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "{w}");
    }
    out.push_str("];\n");
    let _ = writeln!(
        out,
        "inline fn aot_has(fid: i64) -> bool {{ return fid >= 0 && fid < {total_functions} && (aot_bitmap[fid >> 6] & ((1 as u64) << (fid & 63))) != 0; }}\n"
    );

    // Emit all compiled service functions.
    for (fid, an) in &selected {
        emit_function(&mut out, &prog, &prog.functions[*fid], an);
    }

    // Emit central dispatch switch over fid (Clang lowers dense match to a single jump table).
    out.push_str("\nrecursive fn aot_dispatch_fn(owner: Job&, loops: LoopCache&, cache: jit::Cache&, memo: CallMemo&, fid: i64, callee: Value, receiver: Value, argc: i64, a0: Value, a1: Value, a2: Value, a3: Value, extra_base: i64) -> Value {\n");
    out.push_str("    return match fid {\n");
    for (fid, _) in &selected {
        let _ = writeln!(
            out,
            "        {fid} => aot_fn_{fid}(owner, loops, cache, memo, callee, receiver, argc, a0, a1, a2, a3, extra_base),"
        );
    }
    out.push_str("        _ => js_undefined(),\n");
    out.push_str("    };\n");
    out.push_str("}\n");

    // Emit unified fast-path AOT call (intrinsic -> direct AOT-to-AOT -> Function.prototype.call unwrap -> slow path).
    out.push_str(
        r#"
recursive fn aot_call(
    owner: Job&, loops: LoopCache&, cache: jit::Cache&, memo: CallMemo&,
    callee_in: Value, receiver_in: Value, argc_in: i64,
    a0_in: Value, a1_in: Value, a2_in: Value, a3_in: Value, extra_base_in: i64,
    is_method: bool
) -> Value {
    let job .= owner_ref(owner);
    let c .= owner_ref(cache);
    let h .= job.heap;
    var callee = callee_in;
    var receiver = receiver_in;
    var argc = argc_in;
    var a0 = a0_in; var a1 = a1_in; var a2 = a2_in; var a3 = a3_in;
    var extra_base = extra_base_in;
    var method = is_method;

    if method && callee.is_object() {
        let cid: i64 = callee.id();
        if cid < h.nodes.len {
            let cn .= node(h, cid);
            if cn.kind == node_kind::Builtin && builtin_code_is(cn.function, Builtin.FunctionPrototypeCall) {
                callee = receiver;
                receiver = if argc > 0 { a0 } else { js_undefined() };
                if argc > 0 {
                    argc -= 1;
                    a0 = a1; a1 = a2; a2 = a3;
                    if argc > 3 { a3 = c.aot_args[extra_base]; extra_base += 1; } else { a3 = js_undefined(); }
                }
                method = true;
            }
        }
    }

    if callee.is_object() {
        let tid: i64 = callee.id();
        if tid < h.nodes.len {
            let tnode .= node(h, tid);
            if tnode.kind == node_kind::Closure {
                // Check compiler intrinsics first (exact same priority as source_vm.goose).
                if tid < h.intrinsics.len && h.intrinsics[tid] != Intrinsic.None {
                    let orig_frames = job.frames.len;
                    let orig_ob = job.operands.len;
                    let orig_lb = job.locals.len;
                    let orig_h = job.handlers.len;
                    for i in argc { job.operands.push(aot_arg(argc, a0, a1, a2, a3, c.aot_args, extra_base, i)); }
                    if try_intrinsic(job, callee, receiver, orig_ob, orig_ob) {
                        if job.frames.len == orig_frames && h.fault == Fault.None && !job.effect_pending && job.operands.len > orig_ob {
                            let iv = job.operands[orig_ob];
                            job.operands.resize(orig_ob);
                            return iv;
                        }
                        return aot_settle_op(job, loops, cache, memo, orig_frames, orig_ob, orig_lb, orig_h, true);
                    }
                    job.operands.resize(orig_ob);
                }
                let cfid: i64 = tnode.function;
                if aot_has(cfid) && c.aot_depth < aot_max_depth &&
                    job.frames.len + c.aot_depth + 2 < h.limits.frames && !h.reclaim && c.aot_steps_left > 0 {
                    c.aot_direct_calls += 1;
                    return aot_dispatch_fn(job, loops, cache, memo, cfid, callee, receiver, argc, a0, a1, a2, a3, extra_base);
                }
            } else if tnode.kind == node_kind::Builtin && job.inline_calls {
                let bid: i64 = tnode.function;
                let orig_ob = job.operands.len;
                for i in argc { job.operands.push(aot_arg(argc, a0, a1, a2, a3, c.aot_args, extra_base, i)); }
                let qv = if method && bid < BUILTINS.len { quick_method(job, BUILTINS[bid].which, receiver, job.operands[orig_ob..]) } else { js_hole() };
                if !qv.is_hole() || h.fault != Fault.None {
                    job.operands.resize(orig_ob);
                    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
                    return qv;
                }
                let sv = scalar_call(h, bid as u32, job.operands[orig_ob..]);
                job.operands.resize(orig_ob);
                if !sv.is_hole() {
                    if h.fault != Fault.None { aot_capture_fault(job, cache); return js_undefined(); }
                    return sv;
                }
            }
        }
    }
    return aot_call_slow(job, loops, cache, memo, callee, receiver, argc, a0, a1, a2, a3, extra_base, method, false);
}

// Entry from source::dispatch_from when top frame is an AOT service function at f.start.
recursive fn aot_try_enter(
    cache: jit::Cache&, owner: Job&, loops: LoopCache&, memo: CallMemo&,
    top: i64, fid: i64, allowance: i64, used_in: i64
) -> bool, i64 {
    let c .= owner_ref(cache);
    if !c.aot_enabled || !aot_has(fid) || c.aot_depth != 0 { return false, used_in; }
    let job .= owner_ref(owner);
    let h .= job.heap;
    if h.reclaim { return false, used_in; }
    let left = fuel(job, allowance, used_in);
    if left <= 0 { return false, used_in; }
    let fr = job.frames[top];
    let f .= h.code.functions[fid];
    let argc = fr.argument_count;
    let arg_start = fr.local_base + f.locals;
    let a0 = if argc > 0 { job.locals[arg_start] } else { js_undefined() };
    let a1 = if argc > 1 { job.locals[arg_start + 1] } else { js_undefined() };
    let a2 = if argc > 2 { job.locals[arg_start + 2] } else { js_undefined() };
    let a3 = if argc > 3 { job.locals[arg_start + 3] } else { js_undefined() };
    let mark = c.aot_args.len;
    for i in 4..argc { c.aot_args.push(job.locals[arg_start + i]); }
    // Keep job.frames[top] on the stack as an anchor frame while AOT runs so
    // job.frames.len >= 1 (aot_floor >= 1, deliver() never ends the entry early,
    // and call() always has a valid frame). Pop it once AOT returns or deopts.
    c.aot_entries += 1;
    c.aot_steps_left = left;
    c.aot_steps_used = 0;
    c.aot_status = aot_status::Ok;
    let res = aot_dispatch_fn(job, loops, cache, memo, fid, fr.callee, fr.receiver, argc, a0, a1, a2, a3, mark);
    c.aot_args.resize(mark);
    let steps = c.aot_steps_used;
    job.steps += steps; h.work += steps;
    let used = used_in + steps;

    // Pop the anchor frame before delivering result, materializing deopt, or raising.
    job.frames.pop();
    job.locals.resize(fr.local_base);
    job.operands.resize(fr.operand_base);

    if c.aot_status == aot_status::Ok {
        deliver(job, res);
        return true, used;
    }
    if c.aot_status == aot_status::Deopt {
        aot_finish_deopt(job, cache);
        return true, used;
    }
    if c.aot_status == aot_status::Throw {
        let exc = c.aot_exc;
        c.aot_status = aot_status::Ok;
        raise(job, exc, fr);
        return true, used;
    }
    c.aot_status = aot_status::Ok;
    if h.fault != Fault.None { fail(job, h.fault, fr); }
    return true, used;
}

// Entry from source::dispatch_from Call / CallMethod fast path without pushing a Frame.
recursive fn aot_try_call(
    cache: jit::Cache&, owner: Job&, loops: LoopCache&, memo: CallMemo&,
    top: i64, pc: i64, target: Value, receiver: Value, first: i64, base: i64,
    allowance: i64, ran_in: i64, used_in: i64
) -> bool, i64, i64, i64 {
    let c .= owner_ref(cache);
    if !c.aot_enabled || c.aot_depth >= aot_max_depth { return false, ran_in, used_in, 0; }
    let job .= owner_ref(owner);
    let h .= job.heap;
    let fid: i64 = node(h, target.id()).function;
    if !aot_has(fid) || h.reclaim { return false, ran_in, used_in, 0; }
    var used = used_in;
    if ran_in != 0 { job.steps += ran_in; h.work += ran_in; used += ran_in; }
    let left = fuel(job, allowance, used);
    if left <= 0 { return false, 0, used, left; }

    let argc = job.operands.len - first;
    let a0 = if argc > 0 { job.operands[first] } else { js_undefined() };
    let a1 = if argc > 1 { job.operands[first + 1] } else { js_undefined() };
    let a2 = if argc > 2 { job.operands[first + 2] } else { js_undefined() };
    let a3 = if argc > 3 { job.operands[first + 3] } else { js_undefined() };
    let mark = c.aot_args.len;
    for i in 4..argc { c.aot_args.push(job.operands[first + i]); }
    job.operands.resize(base);
    job.frames[top].pc = pc;

    let saved_depth = c.aot_depth;
    let saved_left = c.aot_steps_left;
    let saved_used = c.aot_steps_used;
    let saved_status = c.aot_status;
    c.aot_entries += 1;
    c.aot_steps_left = left;
    c.aot_steps_used = 0;
    c.aot_status = aot_status::Ok;

    let res = aot_dispatch_fn(job, loops, cache, memo, fid, target, receiver, argc, a0, a1, a2, a3, mark);
    c.aot_args.resize(mark);
    let steps = c.aot_steps_used;
    let status = c.aot_status;
    let exc = c.aot_exc;
    c.aot_depth = saved_depth;
    c.aot_steps_left = saved_left;
    c.aot_steps_used = saved_used;
    c.aot_status = saved_status;
    job.steps += steps; h.work += steps; used += steps;

    if status == aot_status::Ok {
        job.operands.push(res);
        return true, 0, used, fuel(job, allowance, used);
    }
    if status == aot_status::Deopt {
        aot_finish_deopt(job, cache);
        return true, 0, used, fuel(job, allowance, used);
    }
    if status == aot_status::Throw {
        raise(job, exc, job.frames[top]);
        return true, 0, used, fuel(job, allowance, used);
    }
    if h.fault != Fault.None { fail(job, h.fault, job.frames[top]); }
    return true, 0, used, fuel(job, allowance, used);
}
"#,
    );

    let goose_bytes = out.len();
    (
        out,
        AotStats {
            total_functions,
            compiled_functions,
            compiled_insns,
            goose_bytes,
        },
    )
}
