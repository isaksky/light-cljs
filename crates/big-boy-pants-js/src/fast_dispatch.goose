import std;
import .source_vm;
import .export_schema;
import .value;
import .realm;
import .property_cache;
import .recursive_calls;

namespace source;

// Compact 64-bit packed instruction opcodes for fast dispatch loops.
// Layout:
//   bits [7:0]   opcode (pack_op::*)
//   bits [23:8]  a (u16: slot, k, argc, binop, unop, sloppy)
//   bits [39:24] b (u16: k, slot2, local)  -- OR bits [31:24] d (u8 flags) + bits [63:32] to (u32 target PC)
//   bits [47:40] c (u8: dst for LoadGetNamedStore)
let pack_op::Cold: u8 = 0;
let pack_op::Const: u8 = 1;
let pack_op::ConstTest: u8 = 2;
let pack_op::Undefined: u8 = 3;
let pack_op::Load: u8 = 4;
let pack_op::LoadGetNamed: u8 = 5;
let pack_op::LoadGetNamedStore: u8 = 6;
let pack_op::LoadJumpUnless: u8 = 7;
let pack_op::LoadLoad: u8 = 8;
let pack_op::LoadConst: u8 = 9;
let pack_op::Store: u8 = 10;
let pack_op::Pop: u8 = 11;
let pack_op::Dup: u8 = 12;
let pack_op::DupGetNamed: u8 = 13;
let pack_op::DupGetNamedLoad: u8 = 14;
let pack_op::DupStorePop: u8 = 15;
let pack_op::DupAnd: u8 = 16;
let pack_op::DupOr: u8 = 17;
let pack_op::DupPresent: u8 = 18;
let pack_op::DupNullish: u8 = 19;
let pack_op::Dup2: u8 = 20;
let pack_op::Dup3: u8 = 21;
let pack_op::StrictEq: u8 = 22;
let pack_op::StrictEqJumpUnless: u8 = 23;
let pack_op::StrictEqNot: u8 = 24;
let pack_op::StrictEqNotBranch: u8 = 25;
let pack_op::Binary: u8 = 26;
let pack_op::Unary: u8 = 27;
let pack_op::Numeric2: u8 = 28;
let pack_op::Not: u8 = 29;
let pack_op::NotBranch: u8 = 30;
let pack_op::Jump: u8 = 31;
let pack_op::JumpUnless: u8 = 32;
let pack_op::Return: u8 = 33;
let pack_op::Call: u8 = 34;
let pack_op::CallMethod: u8 = 35;
let pack_op::ArgumentsStore: u8 = 36;
let pack_op::Callee: u8 = 37;
let pack_op::Capture: u8 = 38;
let pack_op::CaptureRead: u8 = 39;
let pack_op::CaptureReadLoad: u8 = 40;
let pack_op::CaptureReadConst: u8 = 41;
let pack_op::CapturePair: u8 = 42;
let pack_op::ReadCell: u8 = 43;
let pack_op::GetNamed: u8 = 44;
let pack_op::This: u8 = 45;
let pack_op::Global: u8 = 46;

let fast_exit::Step: i64 = 0;
let fast_exit::Fuel: i64 = 1;
let fast_exit::Fragment: i64 = 2;
let fast_exit::Backedge: i64 = 3;
let fast_exit::LoopEntry: i64 = 4;
let fast_exit::Grow: i64 = 5;

let pack_flag::LazyFnKey: u64 = 1 << 48;
let pack_flag::LenKey: u64 = 1 << 49;
let pack_flag::GetIndexedNext: u64 = 1 << 50;

fn const_name_eq(c: const Code&, f_consts: i64, k: u64, lit: const u8[:]) -> bool {
    let ci = f_consts + (k as i64);
    if ci < 0 || ci >= c.constants.len { return false; }
    let v = c.constants[ci];
    if !v.is_string() { return false; }
    let sid: i64 = v.sid();
    if sid < 0 || sid >= c.strings.len { return false; }
    let s .= c.strings[sid];
    if s.len != lit.len { return false; }
    let base: i64 = s.start;
    if base + s.len > c.units.len { return false; }
    for i in s.len { if c.units[base + i] != lit[i] { return false; } }
    return true;
}

fn named_key_flags(c: const Code&, f_consts: i64, k: u64) -> u64 {
    if const_name_eq(c, f_consts, k, "length") { return pack_flag::LazyFnKey | pack_flag::LenKey; }
    if const_name_eq(c, f_consts, k, "name") || const_name_eq(c, f_consts, k, "prototype") { return pack_flag::LazyFnKey; }
    return 0;
}

inline fn pack_abc(op: u8, a: u64 = 0, b: u64 = 0, c: u64 = 0) -> u64 {
    return op | ((a & 65535) << 8) | ((b & 65535) << 24) | ((c & 255) << 40);
}
inline fn pack_jump(op: u8, a: u64, d: u64, to: u32) -> u64 {
    return op | ((a & 65535) << 8) | ((d & 255) << 24) | ((to as u64) << 32);
}

fn pack_ins(c: const Code&, f_consts: i64, pc: i64, end: i64) -> u64 {
    return match c.ins[pc] {
        Const x => pack_abc(pack_op::Const, x.k),
        ConstTest x => {
            let skip: i64 = if x.nullish { 3 } else { 2 };
            var d:  u64 = if x.nullish { 1 } else { 0 };
            var to: u32 = (pc + 1 + skip) as u32;
            if pc + skip < end {
                match c.ins[pc + skip] {
                    JumpUnless j => { d |= 2; to = j.to; },
                    _ => {},
                }
            }
            pack_jump(pack_op::ConstTest, x.k, d, to)
        },
        Undefined => pack_abc(pack_op::Undefined),
        Load x => pack_abc(pack_op::Load, x.slot),
        LoadGetNamed x => pack_abc(pack_op::LoadGetNamed, x.slot, x.k) | named_key_flags(c, f_consts, x.k),
        LoadGetNamedStore x => pack_abc(pack_op::LoadGetNamedStore, x.slot, x.k, x.dst) | named_key_flags(c, f_consts, x.k),
        LoadJumpUnless x => {
            let target = pc + 1 + x.rel;
            if target >= 0 { pack_jump(pack_op::LoadJumpUnless, x.slot, 0, target as u32) } else { 0 }
        },
        LoadLoad x => {
            let gi: u64 = if pc + 2 < end && (match c.ins[pc + 2] { GetIndexed => true, _ => false }) { pack_flag::GetIndexedNext } else { 0 };
            pack_abc(pack_op::LoadLoad, x.a, x.b) | gi
        },
        LoadConst x => {
            let gi: u64 = if pc + 2 < end && (match c.ins[pc + 2] { GetIndexed => true, _ => false }) { pack_flag::GetIndexedNext } else { 0 };
            pack_abc(pack_op::LoadConst, x.slot, x.k) | gi
        },
        Store x => pack_abc(pack_op::Store, x.slot),
        Pop => pack_abc(pack_op::Pop),
        Dup => pack_abc(pack_op::Dup),
        DupGetNamed x => pack_abc(pack_op::DupGetNamed, 0, x.k) | named_key_flags(c, f_consts, x.k),
        DupGetNamedLoad x => pack_abc(pack_op::DupGetNamedLoad, x.slot, x.k) | named_key_flags(c, f_consts, x.k),
        DupStorePop x => pack_abc(pack_op::DupStorePop, x.slot),
        DupAnd x => {
            let has_pop: u64 = if pc + 2 < end && (match c.ins[pc + 2] { Pop => true, _ => false }) { 1 } else { 0 };
            pack_jump(pack_op::DupAnd, 0, has_pop, x.to)
        },
        DupOr x => {
            let has_pop: u64 = if pc + 3 < end && (match c.ins[pc + 3] { Pop => true, _ => false }) { 1 } else { 0 };
            pack_jump(pack_op::DupOr, 0, has_pop, x.to)
        },
        DupPresent x => {
            let has_pop: u64 = if pc + 4 < end && (match c.ins[pc + 4] { Pop => true, _ => false }) { 1 } else { 0 };
            pack_jump(pack_op::DupPresent, 0, has_pop, x.to)
        },
        DupNullish x => {
            let has_pop: u64 = if pc + 5 < end && (match c.ins[pc + 5] { Pop => true, _ => false }) { 1 } else { 0 };
            pack_jump(pack_op::DupNullish, 0, has_pop, x.to)
        },
        Dup2 => pack_abc(pack_op::Dup2),
        Dup3 => pack_abc(pack_op::Dup3),
        StrictEq => pack_abc(pack_op::StrictEq),
        StrictEqJumpUnless x => pack_jump(pack_op::StrictEqJumpUnless, 0, 0, x.to),
        StrictEqNot => pack_abc(pack_op::StrictEqNot),
        StrictEqNotBranch x => pack_jump(pack_op::StrictEqNotBranch, 0, 0, x.to),
        Binary x => pack_abc(pack_op::Binary, x.op),
        Unary x => pack_abc(pack_op::Unary, x.op),
        Numeric2 => pack_abc(pack_op::Numeric2),
        Not => pack_abc(pack_op::Not),
        NotBranch x => pack_jump(pack_op::NotBranch, 0, 0, x.to),
        Jump x => pack_jump(pack_op::Jump, 0, 0, x.to),
        JumpUnless x => pack_jump(pack_op::JumpUnless, 0, 0, x.to),
        Return => pack_abc(pack_op::Return),
        Call x => pack_abc(pack_op::Call, x.argc),
        CallMethod x => pack_abc(pack_op::CallMethod, x.argc),
        ArgumentsStore x => pack_abc(pack_op::ArgumentsStore, x.slot),
        Callee => pack_abc(pack_op::Callee),
        Capture x => pack_abc(pack_op::Capture, x.slot),
        CaptureRead x => pack_abc(pack_op::CaptureRead, x.slot),
        CaptureReadLoad x => pack_abc(pack_op::CaptureReadLoad, x.slot, x.local),
        CaptureReadConst x => pack_abc(pack_op::CaptureReadConst, x.slot, x.k),
        CapturePair x => pack_abc(pack_op::CapturePair, x.a, x.b),
        ReadCell => pack_abc(pack_op::ReadCell),
        GetNamed x => pack_abc(pack_op::GetNamed, 0, x.k) | named_key_flags(c, f_consts, x.k),
        This x => pack_abc(pack_op::This, if x.sloppy { 1 } else { 0 }),
        Global => pack_abc(pack_op::Global),
        _ => 0,
    };
}

fn pack_function(c: Code&, f: const Function&, start: i64) {
    if c.packed.len < c.ins.len { c.packed.resize(c.ins.len, 0); }
    let end = start + f.count;
    for pc in start..end {
        c.packed[pc] = pack_ins(c, f.constants, pc, end);
    }
}

struct FastScratch {
    operands: Value[1024] = [js_undefined(); 1024],
    locals:   Value[1024] = [js_undefined(); 1024],
    frames:   Frame[64]   = [Frame { function: -1, pc: 0, local_base: 0, operand_base: 0, callee: js_undefined(), receiver: js_undefined() }; 64],
}

inline fn fast_entry_ok(w: u64, pc: i64, fast_depth: i64, named_miss: bool) -> bool {
    let op = (w & 255) as u8;
    if op == pack_op::Cold { return false; }
    if op == pack_op::Call || op == pack_op::CallMethod { return false; }
    if op == pack_op::GetNamed && named_miss { return false; }
    if op == pack_op::Return && fast_depth == 0 { return false; }
    if op == pack_op::Jump && ((w >> 32) as i64) < pc { return false; }
    return true;
}

extern fn bbp_dispatch_c(
    mode:              i64,
    prog:              const u64[:],
    locals:            u64&,
    local_cap:         i64,
    stack:             u64&,
    stack_cap:         i64,
    frames_raw:        i64&,
    frame_cap:         i64,
    consts_bytes:      const u8[:],
    consts_len:        i64,
    functions_bytes:   const u8[:],
    functions_len:     i64,
    heights:           const u32[:],
    cold:              const u32[:],
    nodes_bytes:       const u8[:],
    nodes_len:         i64,
    values_bytes:      const u8[:],
    values_len:        i64,
    strings_bytes:     const u8[:],
    strings_len:       i64,
    properties_bytes:  const u8[:],
    properties_len:    i64,
    field_cache_bytes: const u8[:],
    intrinsics_bytes:  const u8[:],
    intrinsics_len:    i64,
    loops_entries:     const i64[:],
    jit_sites:         u16[:],
    jit_route:         u16[:],
    state_words:       i64&,
) = "bbp_dispatch_c";

struct FastState {
    pc:          i64,
    at:          i64,
    sp:          i64,
    lb:          i64,
    ob:          i64,
    top:         i64,
    ltop:        i64,
    fast_depth:  i64,
    ran:         i64,
    left:        i64,
    work_added:  i64,
    work_rem:    i64,
    captures:    i64,
    fid:         i64,
    f_consts:    i64,
    f_strict:    bool,
    named_miss:  bool,
    exit_reason: i64,
}

inline fn next_pow2(n: i64) -> i64 {
    var p: i64 = 16;
    while p < n { p <<= 1; }
    return p;
}

checkfree inline fn fast_truthy(strings: const Str[:], v: Value) -> bool {
    if v.is_object() { return true; }
    if v.is_bool() { return v.flag(); }
    if v.is_null() || v.is_undefined() { return false; }
    if v.is_number() { let n = v.num(); return n != 0 && n == n; }
    if v.is_string() {
        let s: i64 = v.sid();
        return s < strings.len && strings[s].len != 0;
    }
    if v.is_bigint() {
        let b: i64 = v.big_id();
        return b < strings.len && strings[b].len > 1;
    }
    return !v.is_hole();
}

checkfree inline fn fast_strict_eq(node_count: i64, x: Value, y: Value) -> i64 {
    if x.is_number() && y.is_number() { return if x.num() == y.num() { 1 } else { 0 }; }
    if (x.is_null() || x.is_undefined() || x.is_bool()) && (y.is_null() || y.is_undefined() || y.is_bool()) { return if x.word == y.word { 1 } else { 0 }; }
    if x.is_object() && x.id() < node_count {
        if y.word == x.word { return 1; }
        if y.is_null() || y.is_undefined() || y.is_bool() || y.is_number() { return 0; }
    } else if y.is_object() && y.id() < node_count && (x.is_null() || x.is_undefined() || x.is_bool() || x.is_number()) {
        return 0;
    }
    return -1;
}

checkfree inline fn fast_read_ic(
    nodes:         const Node[:],
    values:        const Value[:],
    strings:       const Str[:],
    properties:    const Property[:],
    field_cache:   const FieldSite[:],
    functions:     const Function[:],
    proto_epoch:   u32,
    global_is_obj: bool,
    site_pc:       i64,
    v:             Value,
    lazy_fn_key:   bool,
    work_added:    i64&,
    left:          i64&,
    work_rem:      i64,
    ran:           i64,
) -> Value {
    assert(field_cache.len >= field_sites);
    let spc = site_pc as u32;
    if v.is_object() {
        let o: i64 = v.id();
        if o >= nodes.len { return js_hole(); }
        let rec .= nodes[o];
        if rec.kind == node_kind::Proxy { return js_hole(); }
        if lazy_fn_key && rec.kind == node_kind::Closure && rec.key_count() == 0 && !rec.initialized() { return js_hole(); }
        let fam: u32 = if rec.kind == node_kind::Object { rec.shape_id() } else { rec.shape_id() ^ ((rec.kind as u32) << 16) };
        let mixed = site_pc * 1619 + (fam as i64) * 997;
        let idx = (mixed ^ (mixed >> 11)) & (field_sites - 1);
        let site .= field_cache[idx];
        if site.site == spc && site.kind == rec.kind {
            if site.mode == field_mode::OwnShape && !rec.initialized() && rec.shape_id() == site.shape &&
                (rec.kind != node_kind::Object || rec.run_count() == 0) {
                let local = inline_slots(rec);
                let slot_i: i64 = site.aux;
                var res = js_hole();
                if slot_i < local {
                    res = inline_field(rec, slot_i);
                } else {
                    let row = rec.keys + slot_i - local;
                    if row < 0 || row >= values.len { return js_hole(); }
                    res = values[row];
                }
                return if res.is_accessor() { js_hole() } else { res };
            }
            if site.mode == field_mode::ProtoValue && !rec.initialized() && rec.shape_id() == site.shape &&
                site.aux2 == proto_epoch && (rec.kind != node_kind::Object || rec.run_count() == 0) {
                if !rec.extended() {
                    let pbits = rec.link_tags() & parent_bits::Mask;
                    var ptag: u32 = no_row();
                    if pbits == parent_bits::Object {
                        ptag = if rec.packed_pair() { rec.link & 65535 } else { rec.link };
                    } else if pbits == parent_bits::Null {
                        ptag = 4294967294;
                    } else if pbits == parent_bits::Implicit {
                        if !global_is_obj {
                            ptag = 4294967294;
                        } else if rec.kind != node_kind::Closure {
                            ptag = (4294967040 + (rec.kind as i64)) as u32;
                        } else {
                            let cfid: i64 = rec.function;
                            if cfid >= 0 && cfid < functions.len {
                                let cf .= functions[cfid];
                                if !cf.generator && !cf.asynchronous {
                                    ptag = 4294967040 + node_kind::Closure;
                                }
                            }
                        }
                    }
                    if site.aux == ptag { return site.value; }
                }
            }
            if site.mode == field_mode::OwnDict && rec.initialized() && site.aux < rec.key_count() &&
                (rec.kind != node_kind::Object || rec.run_count() == 0) {
                let row: i64 = (rec.keys as i64) + site.aux;
                if row >= 0 && row < properties.len {
                    let entry .= properties[row];
                    if entry.key.is_string() && entry.key.sid() == site.aux2 {
                        return if entry.value.is_accessor() { js_hole() } else { entry.value };
                    }
                }
            }
            if site.mode == field_mode::ArrayLength {
                if work_rem - work_added - ran >= 6 {
                    work_added += 6;
                    let rem = work_rem - work_added;
                    if left > rem { left = rem; }
                    return number(rec.length);
                }
            }
        }
        return js_hole();
    }
    if v.is_string() && global_is_obj {
        let mixed = site_pc * 1619 + 0x53545200 * 997;
        let idx = (mixed ^ (mixed >> 11)) & (field_sites - 1);
        let site .= field_cache[idx];
        if site.site == spc {
            if site.mode == field_mode::StringLength {
                let s: i64 = v.sid();
                if s < strings.len && work_rem - work_added - ran >= 6 {
                    work_added += 6;
                    let rem = work_rem - work_added;
                    if left > rem { left = rem; }
                    return number(strings[s].len);
                }
            }
            if site.mode == field_mode::StringProtoValue && site.aux2 == proto_epoch {
                return site.value;
            }
        }
    }
    return js_hole();
}

// Pure-Goose checkfree inner bytecode dispatch loop over validated flat slices.
// Every array access is proven in-bounds by Goose's BCE pass (zero GS_IDX).
// Stack, locals, and frames use local integer cursors committed on exit.
checkfree fn dispatch_fast_goose(
    prog:              const u64[:],
    locals:            Value[:],
    local_mask:        i64,
    stack:             Value[:],
    stack_mask:        i64,
    frames:            Frame[:],
    frame_mask:        i64,
    consts:            const Value[:],
    functions:         const Function[:],
    heights:           const u32[:],
    cold:              const u32[:],
    nodes:             const Node[:],
    values:            const Value[:],
    strings:           const Str[:],
    properties:        const Property[:],
    field_cache:       const FieldSite[:],
    intrinsics:        const Intrinsic[:],
    loops_entries:     const i64[:],
    jit_sites:         u16[:],
    jit_route:         u16[:],
    proto_epoch:       u32,
    global_val:        Value,
    handler_top:       i64,
    memo_blocked:      i64,
    max_frames:        i64,
    max_stack:         i64,
    loop_header:       i64,
    loop_base:         i64,
    entry_lb:          i64,
    ltop_delta:        i64,
    loop_rejected:     bool,
    fragments_enabled: bool,
    calls_jit_enabled: bool,
    frag_sites_cap:    i64,
    frag_min_steps:    i64,
    frag_warmup:       i64,
    call_route_cap:    i64,
    call_hot:          i64,
    call_max_args:     i64,
    st:                FastState&,
) {
    assert(local_mask >= 0 && local_mask < locals.len);
    assert(stack_mask >= 0 && stack_mask < stack.len);
    assert(frame_mask >= 0 && frame_mask < frames.len);
    assert(field_cache.len >= field_sites);
    assert(loops_entries.len >= 64);

    let local_cap: i64 = local_mask + 1;
    let stack_cap: i64 = stack_mask + 1;
    let frame_cap: i64 = frame_mask + 1;
    let global_is_obj = global_val.is_object();
    let disabled_route: u16 = 65535;

    var pc = st.pc;
    var at = st.at;
    var sp = st.sp;
    var lb = st.lb;
    var ob = st.ob;
    var top = st.top;
    var ltop = st.ltop;
    var fast_depth = st.fast_depth;
    var ran = st.ran;
    var left = st.left;
    var work_added = st.work_added;
    let work_rem = st.work_rem;
    var captures = st.captures;
    var fid = st.fid;
    var f_consts = st.f_consts;
    var f_strict = st.f_strict;
    var named_miss = st.named_miss;
    var exit_reason = fast_exit::Step;

    while pc >= 0 && pc < prog.len {
        if ran >= left { exit_reason = fast_exit::Fuel; break; }
        at = pc;
        let w = prog[pc];
        ran += 1;
        pc = at + 1;
        let op = (w & 255) as u8;
        match op {
            pack_op::Const => {
                let ci = f_consts + (((w >> 8) & 65535) as i64);
                if ci < 0 || ci >= consts.len { pc = at; ran -= 1; break; }
                stack[sp & stack_mask] = consts[ci];
                sp += 1;
                continue;
            },
            pack_op::ConstTest => {
                if left - ran >= 3 {
                    let x = stack[(sp - 1) & stack_mask];
                    if !x.is_bigint() {
                        let d = (w >> 24) & 255;
                        let nullish = (d & 1) != 0;
                        let skip: i64 = if nullish { 3 } else { 2 };
                        sp -= 1; ran += skip; pc += skip;
                        if (x.is_null() || x.is_undefined()) == nullish && (d & 2) != 0 {
                            pc = (w >> 32) as i64;
                        }
                        continue;
                    }
                }
                let ci = f_consts + (((w >> 8) & 65535) as i64);
                if ci < 0 || ci >= consts.len { pc = at; ran -= 1; break; }
                stack[sp & stack_mask] = consts[ci];
                sp += 1;
                continue;
            },
            pack_op::Undefined => {
                stack[sp & stack_mask] = js_undefined();
                sp += 1;
                continue;
            },
            pack_op::Load => {
                let slot_i = ((w >> 8) & 65535) as i64;
                let v = locals[(lb + slot_i) & local_mask];
                if !v.is_hole() {
                    stack[sp & stack_mask] = v;
                    sp += 1;
                    continue;
                }
                pc = at; ran -= 1; break;
            },
            pack_op::LoadGetNamed => {
                let slot_i = ((w >> 8) & 65535) as i64;
                let v = locals[(lb + slot_i) & local_mask];
                if !v.is_hole() {
                    if ran < left {
                        let val = fast_read_ic(nodes, values, strings, properties, field_cache, functions, proto_epoch, global_is_obj, pc, v, (w & pack_flag::LazyFnKey) != 0, work_added, left, work_rem, ran);
                        if !val.is_hole() {
                            named_miss = false;
                            stack[sp & stack_mask] = val;
                            sp += 1;
                            pc += 1; ran += 1;
                            continue;
                        }
                        pc = at; ran -= 1; break;
                    }
                    stack[sp & stack_mask] = v;
                    sp += 1;
                    continue;
                }
                if (w & pack_flag::LenKey) != 0 && ran < left && work_rem - work_added - ran >= 7 {
                    stack[sp & stack_mask] = number(frames[top & frame_mask].argument_count);
                    sp += 1; pc += 1; ran += 1; work_added += 6;
                    let wrem = work_rem - work_added;
                    if left > wrem { left = wrem; }
                    continue;
                }
                pc = at; ran -= 1; break;
            },
            pack_op::LoadGetNamedStore => {
                let slot_i = ((w >> 8) & 65535) as i64;
                let v = locals[(lb + slot_i) & local_mask];
                if !v.is_hole() {
                    if ran < left {
                        let val = fast_read_ic(nodes, values, strings, properties, field_cache, functions, proto_epoch, global_is_obj, pc, v, (w & pack_flag::LazyFnKey) != 0, work_added, left, work_rem, ran);
                        if !val.is_hole() {
                            named_miss = false;
                            pc += 1; ran += 1;
                            if ran < left && loops_entries[(pc + 1) & 63] != pc + 1 {
                                let dst = ((w >> 40) & 255) as i64;
                                locals[(lb + dst) & local_mask] = val;
                                pc += 1; ran += 1;
                                continue;
                            }
                            stack[sp & stack_mask] = val;
                            sp += 1;
                            continue;
                        }
                        pc = at; ran -= 1; break;
                    }
                    stack[sp & stack_mask] = v;
                    sp += 1;
                    continue;
                }
                if (w & pack_flag::LenKey) != 0 && ran < left && work_rem - work_added - ran >= 7 {
                    let n = number(frames[top & frame_mask].argument_count);
                    pc += 1; ran += 1; work_added += 6;
                    let wrem = work_rem - work_added;
                    if left > wrem { left = wrem; }
                    if ran < left && loops_entries[(pc + 1) & 63] != pc + 1 {
                        let dst = ((w >> 40) & 255) as i64;
                        locals[(lb + dst) & local_mask] = n;
                        pc += 1; ran += 1;
                        continue;
                    }
                    stack[sp & stack_mask] = n;
                    sp += 1;
                    continue;
                }
                pc = at; ran -= 1; break;
            },
            pack_op::LoadJumpUnless => {
                let slot_i = ((w >> 8) & 65535) as i64;
                let v = locals[(lb + slot_i) & local_mask];
                if !v.is_hole() {
                    if ran < left {
                        ran += 1;
                        pc = if fast_truthy(strings, v) { pc + 1 } else { (w >> 32) as i64 };
                        continue;
                    }
                    stack[sp & stack_mask] = v;
                    sp += 1;
                    continue;
                }
                pc = at; ran -= 1; break;
            },
            pack_op::LoadLoad => {
                let a = ((w >> 8) & 65535) as i64;
                let v = locals[(lb + a) & local_mask];
                if !v.is_hole() {
                    if ran < left {
                        let b = ((w >> 24) & 65535) as i64;
                        let y = locals[(lb + b) & local_mask];
                        if !y.is_hole() {
                            stack[sp & stack_mask] = v;
                            stack[(sp + 1) & stack_mask] = y;
                            sp += 2; pc += 1; ran += 1;
                            continue;
                        }
                    }
                    stack[sp & stack_mask] = v;
                    sp += 1;
                    continue;
                }
                if top > 0 && (w & pack_flag::GetIndexedNext) != 0 && left - ran >= 2 && fid >= 0 && fid < functions.len {
                    let b = ((w >> 24) & 65535) as i64;
                    let idx = number_index(locals[(lb + b) & local_mask]);
                    if idx >= 0 && idx < frames[top & frame_mask].argument_count {
                        stack[sp & stack_mask] = locals[(lb + functions[fid].locals + idx) & local_mask];
                        sp += 1; pc += 2; ran += 2;
                        continue;
                    }
                }
                pc = at; ran -= 1; break;
            },
            pack_op::LoadConst => {
                let slot_i = ((w >> 8) & 65535) as i64;
                let v = locals[(lb + slot_i) & local_mask];
                if !v.is_hole() {
                    if ran < left {
                        let ci = f_consts + (((w >> 24) & 65535) as i64);
                        if ci < 0 || ci >= consts.len { pc = at; ran -= 1; break; }
                        stack[sp & stack_mask] = v;
                        stack[(sp + 1) & stack_mask] = consts[ci];
                        sp += 2; pc += 1; ran += 1;
                        continue;
                    }
                    stack[sp & stack_mask] = v;
                    sp += 1;
                    continue;
                }
                if top > 0 && (w & pack_flag::GetIndexedNext) != 0 && left - ran >= 2 && fid >= 0 && fid < functions.len {
                    let ci = f_consts + (((w >> 24) & 65535) as i64);
                    if ci >= 0 && ci < consts.len {
                        let idx = number_index(consts[ci]);
                        if idx >= 0 && idx < frames[top & frame_mask].argument_count {
                            stack[sp & stack_mask] = locals[(lb + functions[fid].locals + idx) & local_mask];
                            sp += 1; pc += 2; ran += 2;
                            continue;
                        }
                    }
                }
                pc = at; ran -= 1; break;
            },
            pack_op::Store => {
                let slot_i = ((w >> 8) & 65535) as i64;
                sp -= 1;
                locals[(lb + slot_i) & local_mask] = stack[sp & stack_mask];
                if loops_entries[pc & 63] == pc && memo_blocked < 0 && sp == ob && left - ran >= 256 {
                    exit_reason = fast_exit::LoopEntry;
                    break;
                }
                continue;
            },
            pack_op::Pop => { sp -= 1; continue; },
            pack_op::Dup => {
                let v = stack[(sp - 1) & stack_mask];
                stack[sp & stack_mask] = v;
                sp += 1;
                continue;
            },
            pack_op::DupGetNamed => {
                let v = stack[(sp - 1) & stack_mask];
                if ran < left {
                    let val = fast_read_ic(nodes, values, strings, properties, field_cache, functions, proto_epoch, global_is_obj, pc, v, (w & pack_flag::LazyFnKey) != 0, work_added, left, work_rem, ran);
                    if !val.is_hole() {
                        named_miss = false;
                        stack[sp & stack_mask] = val;
                        sp += 1; pc += 1; ran += 1;
                        continue;
                    }
                    pc = at; ran -= 1; break;
                }
                stack[sp & stack_mask] = v;
                sp += 1;
                continue;
            },
            pack_op::DupGetNamedLoad => {
                let v = stack[(sp - 1) & stack_mask];
                if ran < left {
                    let val = fast_read_ic(nodes, values, strings, properties, field_cache, functions, proto_epoch, global_is_obj, pc, v, (w & pack_flag::LazyFnKey) != 0, work_added, left, work_rem, ran);
                    if !val.is_hole() {
                        named_miss = false;
                        pc += 1; ran += 1;
                        if ran < left {
                            let slot_i = ((w >> 8) & 65535) as i64;
                            let first = locals[(lb + slot_i) & local_mask];
                            if !first.is_hole() {
                                stack[sp & stack_mask] = val;
                                stack[(sp + 1) & stack_mask] = first;
                                sp += 2; pc += 1; ran += 1;
                                continue;
                            }
                        }
                        stack[sp & stack_mask] = val;
                        sp += 1;
                        continue;
                    }
                    pc = at; ran -= 1; break;
                }
                stack[sp & stack_mask] = v;
                sp += 1;
                continue;
            },
            pack_op::DupStorePop => {
                if left - ran >= 2 {
                    let slot_i = ((w >> 8) & 65535) as i64;
                    sp -= 1;
                    locals[(lb + slot_i) & local_mask] = stack[sp & stack_mask];
                    pc += 2; ran += 2;
                    continue;
                }
                let v = stack[(sp - 1) & stack_mask];
                stack[sp & stack_mask] = v;
                sp += 1;
                continue;
            },
            pack_op::DupAnd => {
                let v = stack[(sp - 1) & stack_mask];
                if left - ran >= 5 {
                    ran += 1;
                    if !fast_truthy(strings, v) { pc = (w >> 32) as i64; }
                    else {
                        pc += 1;
                        if ((w >> 24) & 1) != 0 { sp -= 1; pc += 1; ran += 1; }
                    }
                    continue;
                }
                stack[sp & stack_mask] = v; sp += 1; continue;
            },
            pack_op::DupOr => {
                let v = stack[(sp - 1) & stack_mask];
                if left - ran >= 5 {
                    ran += 2;
                    if fast_truthy(strings, v) { pc = (w >> 32) as i64; }
                    else {
                        pc += 2;
                        if ((w >> 24) & 1) != 0 { sp -= 1; pc += 1; ran += 1; }
                    }
                    continue;
                }
                stack[sp & stack_mask] = v; sp += 1; continue;
            },
            pack_op::DupPresent => {
                let v = stack[(sp - 1) & stack_mask];
                if left - ran >= 5 && !v.is_bigint() {
                    ran += 3;
                    if !(v.is_null() || v.is_undefined()) { pc = (w >> 32) as i64; }
                    else {
                        pc += 3;
                        if ((w >> 24) & 1) != 0 { sp -= 1; pc += 1; ran += 1; }
                    }
                    continue;
                }
                stack[sp & stack_mask] = v; sp += 1; continue;
            },
            pack_op::DupNullish => {
                let v = stack[(sp - 1) & stack_mask];
                if left - ran >= 5 && !v.is_bigint() {
                    ran += 4;
                    if v.is_null() || v.is_undefined() { pc = (w >> 32) as i64; }
                    else {
                        pc += 4;
                        if ((w >> 24) & 1) != 0 { sp -= 1; pc += 1; ran += 1; }
                    }
                    continue;
                }
                stack[sp & stack_mask] = v; sp += 1; continue;
            },
            pack_op::Dup2 => {
                let a = stack[(sp - 2) & stack_mask];
                let b = stack[(sp - 1) & stack_mask];
                stack[sp & stack_mask] = a;
                stack[(sp + 1) & stack_mask] = b;
                sp += 2;
                continue;
            },
            pack_op::Dup3 => {
                let a = stack[(sp - 3) & stack_mask];
                let b = stack[(sp - 2) & stack_mask];
                let c = stack[(sp - 1) & stack_mask];
                stack[sp & stack_mask] = a;
                stack[(sp + 1) & stack_mask] = b;
                stack[(sp + 2) & stack_mask] = c;
                sp += 3;
                continue;
            },
            pack_op::StrictEq => {
                let x = stack[(sp - 2) & stack_mask];
                let y = stack[(sp - 1) & stack_mask];
                let r = fast_strict_eq(nodes.len, x, y);
                if r < 0 { pc = at; ran -= 1; break; }
                sp -= 1;
                stack[(sp - 1) & stack_mask] = boolean(r == 1);
                continue;
            },
            pack_op::StrictEqJumpUnless => {
                let x = stack[(sp - 2) & stack_mask];
                let y = stack[(sp - 1) & stack_mask];
                let r = fast_strict_eq(nodes.len, x, y);
                if r < 0 { pc = at; ran -= 1; break; }
                sp -= 2;
                if ran < left { ran += 1; pc = if r == 1 { pc + 1 } else { (w >> 32) as i64 }; }
                else { stack[sp & stack_mask] = boolean(r == 1); sp += 1; }
                continue;
            },
            pack_op::StrictEqNot => {
                let x = stack[(sp - 2) & stack_mask];
                let y = stack[(sp - 1) & stack_mask];
                let r = fast_strict_eq(nodes.len, x, y);
                if r < 0 { pc = at; ran -= 1; break; }
                sp -= 1;
                if ran < left { pc += 1; ran += 1; stack[(sp - 1) & stack_mask] = boolean(r == 0); }
                else { stack[(sp - 1) & stack_mask] = boolean(r == 1); }
                continue;
            },
            pack_op::StrictEqNotBranch => {
                let x = stack[(sp - 2) & stack_mask];
                let y = stack[(sp - 1) & stack_mask];
                let r = fast_strict_eq(nodes.len, x, y);
                if r < 0 { pc = at; ran -= 1; break; }
                sp -= 2;
                if ran < left {
                    pc += 1; ran += 1;
                    if ran < left { pc = if r == 1 { (w >> 32) as i64 } else { pc + 1 }; ran += 1; }
                    else { stack[sp & stack_mask] = boolean(r == 0); sp += 1; }
                } else { stack[sp & stack_mask] = boolean(r == 1); sp += 1; }
                continue;
            },
            pack_op::Binary => {
                let bop = ((w >> 8) & 255) as i64;
                let x = stack[(sp - 2) & stack_mask];
                let y = stack[(sp - 1) & stack_mask];
                if x.is_number() && y.is_number() {
                    sp -= 1;
                    stack[(sp - 1) & stack_mask] = arithmetic(bop, x.num(), y.num());
                    continue;
                }
                if bop == opcode::LooseEq &&
                    (x.is_null() || x.is_undefined() || y.is_null() || y.is_undefined()) &&
                    !x.is_bigint() && !y.is_bigint() {
                    sp -= 1;
                    stack[(sp - 1) & stack_mask] = boolean((x.is_null() || x.is_undefined()) && (y.is_null() || y.is_undefined()));
                    continue;
                }
                pc = at; ran -= 1; break;
            },
            pack_op::Unary => {
                let uop = ((w >> 8) & 255) as i64;
                let v = stack[(sp - 1) & stack_mask];
                if v.is_number() {
                    stack[(sp - 1) & stack_mask] = number(unary_number(uop, v.num()));
                    continue;
                }
                pc = at; ran -= 1; break;
            },
            pack_op::Numeric2 => {
                let x = stack[(sp - 2) & stack_mask];
                let y = stack[(sp - 1) & stack_mask];
                if x.is_number() && y.is_number() { continue; }
                pc = at; ran -= 1; break;
            },
            pack_op::Not => {
                let idx = (sp - 1) & stack_mask;
                stack[idx] = boolean(!fast_truthy(strings, stack[idx]));
                continue;
            },
            pack_op::NotBranch => {
                sp -= 1;
                let v = stack[sp & stack_mask];
                if ran < left {
                    pc = if fast_truthy(strings, v) { (w >> 32) as i64 } else { pc + 1 };
                    ran += 1;
                } else {
                    stack[sp & stack_mask] = boolean(!fast_truthy(strings, v));
                    sp += 1;
                }
                continue;
            },
            pack_op::Jump => {
                pc = (w >> 32) as i64;
                if pc < at && sp == ob && left - ran >= 256 {
                    let real_lb = if top == 0 { entry_lb } else { ltop_delta + lb };
                    if !(loop_rejected && pc == loop_header && real_lb == loop_base) {
                        exit_reason = fast_exit::Backedge;
                        break;
                    }
                    if fragments_enabled && left - ran >= frag_min_steps {
                        if jit_sites.len < 16384 { exit_reason = fast_exit::Fragment; break; }
                        let site = (pc ^ (pc >> 14)) & 16383;
                        let route = jit_sites[site];
                        if route != disabled_route {
                            if route < frag_warmup { jit_sites[site] = route + 1; }
                            else { exit_reason = fast_exit::Fragment; break; }
                        }
                    }
                }
                continue;
            },
            pack_op::JumpUnless => {
                sp -= 1;
                let v = stack[sp & stack_mask];
                if !fast_truthy(strings, v) { pc = (w >> 32) as i64; }
                continue;
            },
            pack_op::Return => {
                if fast_depth > 0 && handler_top < top {
                    sp -= 1;
                    let v = stack[sp & stack_mask];
                    let caller .= frames[(top - 1) & frame_mask];
                    let caller_fid = caller.function;
                    if caller_fid < 0 || caller_fid >= functions.len { sp += 1; pc = at; ran -= 1; break; }
                    let caller_pc = caller.pc;
                    let caller_lb = caller.local_base;
                    let caller_ob = caller.operand_base;
                    let caller_fn = caller.callee;
                    let cf .= functions[caller_fid];
                    var new_cap: i64 = 0;
                    if cf.captures != 0 && caller_fn.is_object() {
                        let cid: i64 = caller_fn.id();
                        if cid >= nodes.len { sp += 1; pc = at; ran -= 1; break; }
                        new_cap = nodes[cid].start;
                    }
                    ltop = lb;
                    sp = ob;
                    stack[sp & stack_mask] = v;
                    sp += 1;
                    top -= 1;
                    fast_depth -= 1;
                    lb = caller_lb;
                    ob = caller_ob;
                    pc = caller_pc;
                    fid = caller_fid;
                    f_consts = cf.constants;
                    f_strict = cf.strict;
                    captures = new_cap;
                    named_miss = false;
                    if fragments_enabled && left - ran >= frag_min_steps {
                        if jit_sites.len < 16384 { exit_reason = fast_exit::Fragment; break; }
                        let site = (pc ^ (pc >> 14)) & 16383;
                        let route = jit_sites[site];
                        if route != disabled_route {
                            if route < frag_warmup { jit_sites[site] = route + 1; }
                            else { exit_reason = fast_exit::Fragment; break; }
                        }
                    }
                    continue;
                }
                pc = at; ran -= 1; break;
            },
            pack_op::Call => {
                let argc = ((w >> 8) & 65535) as i64;
                let base = sp - argc - 1;
                let target = stack[base & stack_mask];
                if target.is_object() {
                    let tid: i64 = target.id();
                    if tid < nodes.len {
                        let tnode .= nodes[tid];
                        if tnode.kind == node_kind::Closure &&
                            (tid >= intrinsics.len || intrinsics[tid] == Intrinsic.None) {
                            let callee_fid: i64 = tnode.function;
                            let first = base + 1;
                            if calls_jit_enabled && left - ran > 0 && argc <= call_max_args {
                                if jit_route.len < 8192 { pc = at; ran -= 1; break; }
                                let ridx = callee_fid & 8191;
                                let route = jit_route[ridx];
                                if route != disabled_route {
                                    if route < call_hot { jit_route[ridx] = route + 1; }
                                    else { pc = at; ran -= 1; break; }
                                }
                            }
                            let cur_callee = frames[top & frame_mask].callee;
                            let may_memo = target == cur_callee && callee_fid != memo_blocked &&
                                argc <= 4 && (argc == 0 || scalar_input(stack[first & stack_mask]));
                            if !may_memo && callee_fid >= 0 && callee_fid < functions.len && callee_fid < heights.len &&
                                (callee_fid >= cold.len || cold[callee_fid] == 0) &&
                                top + 1 < frame_cap && top + 1 < max_frames {
                                let nf .= functions[callee_fid];
                                let cost:    i64 = nf.locals + argc;
                                let nheight: i64 = heights[callee_fid];
                                if nf.kind < constructor::BaseClass && nf.count > 0 &&
                                    nf.start + nf.count <= prog.len &&
                                    ltop + cost <= local_cap && base + nheight < stack_cap &&
                                    cost + nheight <= max_stack - ltop - base &&
                                    cost <= work_rem - work_added - ran {
                                    let new_cap: i64 = if nf.captures != 0 { tnode.start } else { 0 };
                                    frames[top & frame_mask].pc = pc;
                                    work_added += cost;
                                    let wrem = work_rem - work_added;
                                    if left > wrem { left = wrem; }
                                    let new_lb = ltop;
                                    let supplied = min(argc, nf.params);
                                    var i: i64 = 0;
                                    while i < supplied {
                                        locals[(new_lb + i) & local_mask] = stack[(first + i) & stack_mask];
                                        i += 1;
                                    }
                                    while i < nf.locals {
                                        locals[(new_lb + i) & local_mask] = js_undefined();
                                        i += 1;
                                    }
                                    let arg_base = new_lb + nf.locals;
                                    var j: i64 = 0;
                                    while j < argc {
                                        locals[(arg_base + j) & local_mask] = stack[(first + j) & stack_mask];
                                        j += 1;
                                    }
                                    ltop = arg_base + argc;
                                    sp = base;
                                    top += 1;
                                    frames[top & frame_mask] = Frame { function: callee_fid, pc: nf.start, local_base: new_lb, operand_base: base, callee: target, receiver: js_undefined(), argument_count: argc, input: js_undefined() };
                                    fast_depth += 1;
                                    lb = new_lb;
                                    ob = base;
                                    fid = callee_fid;
                                    f_consts = nf.constants;
                                    f_strict = nf.strict;
                                    pc = nf.start;
                                    captures = new_cap;
                                    named_miss = false;
                                    if fragments_enabled && left - ran >= frag_min_steps {
                                        if jit_sites.len < 16384 { exit_reason = fast_exit::Fragment; break; }
                                        let site = (pc ^ (pc >> 14)) & 16383;
                                        let route = jit_sites[site];
                                        if route != disabled_route {
                                            if route < frag_warmup { jit_sites[site] = route + 1; }
                                            else { exit_reason = fast_exit::Fragment; break; }
                                        }
                                    }
                                    continue;
                                }
                            }
                        }
                    }
                }
                pc = at; ran -= 1; break;
            },
            pack_op::CallMethod => {
                let argc = ((w >> 8) & 65535) as i64;
                let base = sp - argc - 2;
                var target = stack[(base + 1) & stack_mask];
                var receiver = stack[base & stack_mask];
                var first = base + 2;
                if target.is_object() {
                    let cid: i64 = target.id();
                    if cid < nodes.len {
                        let cn .= nodes[cid];
                        if cn.kind == node_kind::Builtin && builtin_code_is(cn.function, Builtin.FunctionPrototypeCall) {
                            target = receiver;
                            receiver = if argc > 0 { stack[(base + 2) & stack_mask] } else { js_undefined() };
                            first = min(base + 3, sp);
                        }
                    }
                }
                if target.is_object() {
                    let tid: i64 = target.id();
                    if tid < nodes.len {
                        let tnode .= nodes[tid];
                        if tnode.kind == node_kind::Closure &&
                            (tid >= intrinsics.len || intrinsics[tid] == Intrinsic.None) {
                            let callee_fid: i64 = tnode.function;
                            let n_argc = sp - first;
                            if calls_jit_enabled && left - ran > 0 && n_argc <= call_max_args {
                                if jit_route.len < 8192 { pc = at; ran -= 1; break; }
                                let ridx = callee_fid & 8191;
                                let route = jit_route[ridx];
                                if route != disabled_route {
                                    if route < call_hot { jit_route[ridx] = route + 1; }
                                    else { pc = at; ran -= 1; break; }
                                }
                            }
                            let cur_callee = frames[top & frame_mask].callee;
                            let may_memo = target == cur_callee && callee_fid != memo_blocked &&
                                n_argc <= 4 && (n_argc == 0 || scalar_input(stack[first & stack_mask]));
                            if !may_memo && callee_fid >= 0 && callee_fid < functions.len && callee_fid < heights.len &&
                                (callee_fid >= cold.len || cold[callee_fid] == 0) &&
                                top + 1 < frame_cap && top + 1 < max_frames {
                                let nf .= functions[callee_fid];
                                let cost:    i64 = nf.locals + n_argc;
                                let nheight: i64 = heights[callee_fid];
                                if nf.kind < constructor::BaseClass && nf.count > 0 &&
                                    nf.start + nf.count <= prog.len &&
                                    ltop + cost <= local_cap && base + nheight < stack_cap &&
                                    cost + nheight <= max_stack - ltop - base &&
                                    cost <= work_rem - work_added - ran {
                                    let new_cap: i64 = if nf.captures != 0 { tnode.start } else { 0 };
                                    frames[top & frame_mask].pc = pc;
                                    work_added += cost;
                                    let wrem = work_rem - work_added;
                                    if left > wrem { left = wrem; }
                                    let new_lb = ltop;
                                    let supplied = min(n_argc, nf.params);
                                    var i: i64 = 0;
                                    while i < supplied {
                                        locals[(new_lb + i) & local_mask] = stack[(first + i) & stack_mask];
                                        i += 1;
                                    }
                                    while i < nf.locals {
                                        locals[(new_lb + i) & local_mask] = js_undefined();
                                        i += 1;
                                    }
                                    let arg_base = new_lb + nf.locals;
                                    var j: i64 = 0;
                                    while j < n_argc {
                                        locals[(arg_base + j) & local_mask] = stack[(first + j) & stack_mask];
                                        j += 1;
                                    }
                                    ltop = arg_base + n_argc;
                                    sp = base;
                                    top += 1;
                                    frames[top & frame_mask] = Frame { function: callee_fid, pc: nf.start, local_base: new_lb, operand_base: base, callee: target, receiver: receiver, argument_count: n_argc, input: js_undefined() };
                                    fast_depth += 1;
                                    lb = new_lb;
                                    ob = base;
                                    fid = callee_fid;
                                    f_consts = nf.constants;
                                    f_strict = nf.strict;
                                    pc = nf.start;
                                    captures = new_cap;
                                    named_miss = false;
                                    if fragments_enabled && left - ran >= frag_min_steps {
                                        if jit_sites.len < 16384 { exit_reason = fast_exit::Fragment; break; }
                                        let site = (pc ^ (pc >> 14)) & 16383;
                                        let route = jit_sites[site];
                                        if route != disabled_route {
                                            if route < frag_warmup { jit_sites[site] = route + 1; }
                                            else { exit_reason = fast_exit::Fragment; break; }
                                        }
                                    }
                                    continue;
                                }
                            }
                        }
                    }
                }
                pc = at; ran -= 1; break;
            },
            pack_op::ArgumentsStore => {
                if ran < left {
                    let slot_i = ((w >> 8) & 65535) as i64;
                    locals[(lb + slot_i) & local_mask] = js_hole();
                    ran += 1; pc += 1;
                    continue;
                }
                pc = at; ran -= 1; break;
            },
            pack_op::Callee => {
                stack[sp & stack_mask] = frames[top & frame_mask].callee;
                sp += 1;
                continue;
            },
            pack_op::Capture => {
                let row = captures + (((w >> 8) & 65535) as i64);
                if row < 0 || row >= values.len { pc = at; ran -= 1; break; }
                stack[sp & stack_mask] = values[row];
                sp += 1;
                continue;
            },
            pack_op::CaptureRead => {
                let row = captures + (((w >> 8) & 65535) as i64);
                if row < 0 || row >= values.len { pc = at; ran -= 1; break; }
                let v = values[row];
                if ran < left && v.is_object() {
                    let nid: i64 = v.id();
                    if nid < nodes.len {
                        let binding .= nodes[nid];
                        if binding.kind == node_kind::Binding && binding.initialized() {
                            stack[sp & stack_mask] = binding.value;
                            sp += 1; pc += 1; ran += 1;
                            continue;
                        }
                    }
                }
                stack[sp & stack_mask] = v;
                sp += 1;
                continue;
            },
            pack_op::CaptureReadLoad => {
                let row = captures + (((w >> 8) & 65535) as i64);
                if row < 0 || row >= values.len { pc = at; ran -= 1; break; }
                let v = values[row];
                if ran < left && v.is_object() {
                    let nid: i64 = v.id();
                    if nid < nodes.len {
                        let binding .= nodes[nid];
                        if binding.kind == node_kind::Binding && binding.initialized() {
                            let x = binding.value;
                            pc += 1; ran += 1;
                            if ran < left {
                                let lslot = ((w >> 24) & 65535) as i64;
                                let y = locals[(lb + lslot) & local_mask];
                                if !y.is_hole() {
                                    stack[sp & stack_mask] = x;
                                    stack[(sp + 1) & stack_mask] = y;
                                    sp += 2; pc += 1; ran += 1;
                                    continue;
                                }
                            }
                            stack[sp & stack_mask] = x;
                            sp += 1;
                            continue;
                        }
                    }
                }
                stack[sp & stack_mask] = v;
                sp += 1;
                continue;
            },
            pack_op::CaptureReadConst => {
                let row = captures + (((w >> 8) & 65535) as i64);
                if row < 0 || row >= values.len { pc = at; ran -= 1; break; }
                let v = values[row];
                if ran < left && v.is_object() {
                    let nid: i64 = v.id();
                    if nid < nodes.len {
                        let binding .= nodes[nid];
                        if binding.kind == node_kind::Binding && binding.initialized() {
                            let x = binding.value;
                            pc += 1; ran += 1;
                            if ran < left {
                                let ci = f_consts + (((w >> 24) & 65535) as i64);
                                if ci >= 0 && ci < consts.len {
                                    stack[sp & stack_mask] = x;
                                    stack[(sp + 1) & stack_mask] = consts[ci];
                                    sp += 2; pc += 1; ran += 1;
                                    continue;
                                }
                            }
                            stack[sp & stack_mask] = x;
                            sp += 1;
                            continue;
                        }
                    }
                }
                stack[sp & stack_mask] = v;
                sp += 1;
                continue;
            },
            pack_op::CapturePair => {
                let row_a = captures + (((w >> 8) & 65535) as i64);
                if row_a < 0 || row_a >= values.len { pc = at; ran -= 1; break; }
                let v = values[row_a];
                if ran < left {
                    let row_b = captures + (((w >> 24) & 65535) as i64);
                    if row_b >= 0 && row_b < values.len {
                        stack[sp & stack_mask] = v;
                        stack[(sp + 1) & stack_mask] = values[row_b];
                        sp += 2; pc += 1; ran += 1;
                        continue;
                    }
                }
                stack[sp & stack_mask] = v;
                sp += 1;
                continue;
            },
            pack_op::ReadCell => {
                let idx = (sp - 1) & stack_mask;
                let c = stack[idx];
                if c.is_object() {
                    let nid: i64 = c.id();
                    if nid < nodes.len {
                        let row .= nodes[nid];
                        if row.kind == node_kind::Binding && row.initialized() {
                            stack[idx] = row.value;
                            continue;
                        }
                    }
                }
                pc = at; ran -= 1; break;
            },
            pack_op::GetNamed => {
                if !named_miss {
                    let idx = (sp - 1) & stack_mask;
                    let val = fast_read_ic(nodes, values, strings, properties, field_cache, functions, proto_epoch, global_is_obj, at, stack[idx], (w & pack_flag::LazyFnKey) != 0, work_added, left, work_rem, ran);
                    if !val.is_hole() {
                        stack[idx] = val;
                        continue;
                    }
                }
                pc = at; ran -= 1; break;
            },
            pack_op::This => {
                let receiver = frames[top & frame_mask].receiver;
                let sloppy = ((w >> 8) & 1) != 0;
                if receiver.is_object() || !sloppy || f_strict {
                    stack[sp & stack_mask] = receiver;
                    sp += 1;
                    continue;
                }
                if receiver.is_undefined() || receiver.is_null() {
                    stack[sp & stack_mask] = global_val;
                    sp += 1;
                    continue;
                }
                pc = at; ran -= 1; break;
            },
            pack_op::Global => {
                stack[sp & stack_mask] = global_val;
                sp += 1;
                continue;
            },
            _ => {
                pc = at; ran -= 1; break;
            },
        }
    }

    st.pc = pc;
    st.at = at;
    st.sp = sp;
    st.lb = lb;
    st.ob = ob;
    st.top = top;
    st.ltop = ltop;
    st.fast_depth = fast_depth;
    st.ran = ran;
    st.left = left;
    st.work_added = work_added;
    st.captures = captures;
    st.fid = fid;
    st.f_consts = f_consts;
    st.f_strict = f_strict;
    st.named_miss = named_miss;
    st.exit_reason = exit_reason;
}

fn run_fast_slices(
    mode:              u8,
    job:               Job&,
    loops:             LoopCache&,
    jit_sites:         u16[:],
    jit_route:         u16[:],
    fragments_enabled: bool,
    calls_jit_enabled: bool,
    frag_sites_cap:    i64,
    frag_min_steps:    i64,
    frag_warmup:       i64,
    call_route_cap:    i64,
    call_hot:          i64,
    call_max_args:     i64,
    call_builtin_code: u32,
    memo_blocked:      i64,
    st:                FastState&,
) -> bool {
    if mode == 0 { return false; }
    let heap .= job.heap;
    let code .= heap.code;
    if code.packed.len != code.ins.len || code.packed.len == 0 || heap.field_cache.len < field_sites ||
        heap.constants.len == 0 || code.functions.len == 0 || code.heights.len == 0 || heap.nodes.len == 0 { return false; }

    let handler_top0: i64 = if job.handlers.len == 0 { -1 } else { job.handlers[job.handlers.len - 1].frame };
    let loop_rejected = loops.visited && !loops.active;
    let unguarded_env = job.protected_nodes == 0 && !job.root_receiver.is_object();

    if mode != 1 {
        var flags: i64 = 0;
        if loop_rejected { flags |= 1; }
        if fragments_enabled && unguarded_env { flags |= 2; }
        if calls_jit_enabled && unguarded_env { flags |= 4; }
        let pad_val = js_undefined();
        let pad_frame = Frame { function: -1, pc: 0, local_base: 0, operand_base: 0, callee: pad_val, receiver: pad_val };
        var sw: i64[32] = [
            st.pc, st.at, st.sp, st.lb, st.ob, st.top, st.ltop, st.fast_depth,
            st.ran, st.left, st.work_added, st.work_rem, st.captures, st.fid,
            st.f_consts, if st.f_strict { 1 } else { 0 }, if st.named_miss { 1 } else { 0 },
            st.exit_reason,
            heap.resolution.proto_epoch, call_builtin_code, heap.global.word as! i64,
            handler_top0, memo_blocked, heap.limits.frames, heap.limits.stack,
            loops.header, loops.base, flags,
            frag_min_steps, frag_warmup, call_hot, call_max_args,
        ];
        var op_pad:  i64 = 64;
        var loc_pad: i64 = 64;
        var fr_pad:  i64 = 8;
        loop {
            let cur_height: i64 = code.heights[sw[13]];
            let need_op = max(sw[2], sw[4] + cur_height);
            let op_cap = max(need_op + 1, min(heap.limits.stack, need_op + op_pad));
            let loc_cap = max(sw[6] + 1, min(heap.limits.stack, sw[6] + loc_pad));
            let fr_cap = max(sw[5] + 1, min(heap.limits.frames, sw[5] + 1 + fr_pad));
            if job.operands.len < op_cap { job.operands.resize(op_cap, pad_val); }
            if job.locals.len < loc_cap { job.locals.resize(loc_cap, pad_val); }
            if job.frames.len < fr_cap { job.frames.resize(fr_cap, pad_frame); }

            bbp_dispatch_c(
                mode,
                code.packed[..],
                job.locals[0].word,
                job.locals.len,
                job.operands[0].word,
                job.operands.len,
                job.frames[0].function,
                job.frames.len,
                bytes_of(heap.constants),
                heap.constants.len,
                bytes_of(code.functions),
                code.functions.len,
                code.heights[..],
                code.cold[..],
                bytes_of(heap.nodes),
                heap.nodes.len,
                bytes_of(heap.values),
                heap.values.len,
                bytes_of(heap.strings),
                heap.strings.len,
                bytes_of(heap.properties),
                heap.properties.len,
                bytes_of(heap.field_cache),
                bytes_of(heap.intrinsics),
                heap.intrinsics.len,
                loops.entries[..],
                jit_sites,
                jit_route,
                sw[0],
            );

            if sw[17] == fast_exit::Grow && op_pad < 4096 {
                op_pad <<= 2; loc_pad <<= 2; fr_pad <<= 2;
                continue;
            }
            break;
        }

        if sw[17] == fast_exit::Grow { sw[17] = fast_exit::Step; }
        job.operands.resize(sw[2]);
        job.locals.resize(sw[6]);
        job.frames.resize(sw[5] + 1);

        st.pc = sw[0];
        st.at = sw[1];
        st.sp = sw[2];
        st.lb = sw[3];
        st.ob = sw[4];
        st.top = sw[5];
        st.ltop = sw[6];
        st.fast_depth = sw[7];
        st.ran = sw[8];
        st.left = sw[9];
        st.work_added = sw[10];
        st.captures = sw[12];
        st.fid = sw[13];
        st.f_consts = sw[14];
        st.f_strict = sw[15] != 0;
        st.named_miss = sw[16] != 0;
        st.exit_reason = sw[17];

        if st.work_added != 0 {
            heap.work += st.work_added;
            st.work_added = 0;
        }
        return true;
    }

    let top0 = st.top;
    let lb0 = st.lb;
    let ob0 = st.ob;
    let sp0 = st.sp;
    let ltop0 = st.ltop;
    let fast_depth0 = st.fast_depth;
    let depth0 = sp0 - ob0;
    let entry_locals: i64 = code.functions[st.fid].locals;
    let cur_height:   i64 = code.heights[st.fid];
    if depth0 < 0 || depth0 > 512 || cur_height >= 1024 || entry_locals > 512 || lb0 + entry_locals > ltop0 { return false; }

    if loops.fast_scratch.len == 0 { loops.fast_scratch.push(FastScratch {}); }
    let sc .= loops.fast_scratch[0];

    let rel_handler_top = handler_top0 - top0;
    let max_frames_rel = min(64, heap.limits.frames - top0);
    let stack_avail = heap.limits.stack - (ltop0 - entry_locals) - ob0;
    let ltop_delta = ltop0 - entry_locals;

    var entry_frame = job.frames[top0];
    entry_frame.local_base = 0;
    entry_frame.operand_base = 0;

    st.sp = depth0;
    st.lb = 0;
    st.ob = 0;
    st.top = 0;
    st.ltop = entry_locals;
    st.fast_depth = 0;

    for i in depth0 { sc.operands[i] = job.operands[ob0 + i]; }
    for i in entry_locals { sc.locals[i] = job.locals[lb0 + i]; }
    sc.frames[0] = entry_frame;
    dispatch_fast_goose(
        code.packed[..],
        sc.locals[..], 1023,
        sc.operands[..], 1023,
        sc.frames[..], 63,
        heap.constants[..],
        code.functions[..],
        code.heights[..],
        code.cold[..],
        heap.nodes[..],
        heap.values[..],
        heap.strings[..],
        heap.properties[..],
        heap.field_cache[..],
        heap.intrinsics[..],
        loops.entries[..],
        jit_sites,
        jit_route,
        heap.resolution.proto_epoch,
        heap.global,
        rel_handler_top,
        memo_blocked,
        max_frames_rel,
        stack_avail,
        loops.header,
        loops.base,
        lb0,
        ltop_delta,
        loop_rejected,
        fragments_enabled && unguarded_env,
        calls_jit_enabled && unguarded_env,
        frag_sites_cap,
        frag_min_steps,
        frag_warmup,
        call_route_cap,
        call_hot,
        call_max_args,
        st,
    );
    for i in entry_locals { job.locals[lb0 + i] = sc.locals[i]; }
    if st.top == 0 {
        let new_op_len = ob0 + st.sp;
        if new_op_len <= sp0 {
            for i in st.sp { job.operands[ob0 + i] = sc.operands[i]; }
            if new_op_len < sp0 { job.operands.resize(new_op_len); }
        } else {
            for i in depth0 { job.operands[ob0 + i] = sc.operands[i]; }
            job.operands.append(sc.operands[depth0..st.sp]);
        }
        st.lb = lb0;
        st.ob = ob0;
        st.top = top0;
        st.ltop = ltop0;
        st.sp = new_op_len;
        st.fast_depth = fast_depth0;
    } else {
        job.frames[top0].pc = sc.frames[0].pc;
        if st.ltop > entry_locals { job.locals.append(sc.locals[entry_locals..st.ltop]); }
        job.operands.resize(ob0);
        if st.sp > 0 { job.operands.append(sc.operands[0..st.sp]); }
        for fi in 1..(st.top + 1) {
            var fr = sc.frames[fi];
            fr.local_base = ltop_delta + fr.local_base;
            fr.operand_base = ob0 + fr.operand_base;
            job.frames.push(fr);
        }
        st.lb = ltop_delta + st.lb;
        st.ob = ob0 + st.ob;
        st.top = top0 + st.top;
        st.ltop = job.locals.len;
        st.sp = job.operands.len;
        st.fast_depth = fast_depth0 + st.fast_depth;
    }

    if st.work_added != 0 {
        heap.work += st.work_added;
        st.work_added = 0;
    }
    return true;
}
