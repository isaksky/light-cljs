// Emitted from crates/big-boy-pants-js/src/jit_plan.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Use {
    Value,
    Require,
    Reject,
}
unsafe impl bbp_rt::Pod for Use {}
impl bbp_rt::GooseDisplay for Use {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Use::Value => b"Use.Value",
            Use::Require => b"Use.Require",
            Use::Reject => b"Use.Reject",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct WordInput {
    pub slot: i64,
    pub limit: i64,
}
unsafe impl bbp_rt::Pod for WordInput {}
impl Default for WordInput {
    fn default() -> Self {
        Self {
            slot: 0i64,
            limit: ((entry_bound) as i64),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Operation {
    pub op: crate::numeric_loop::LoopOp,
    pub a: i64,
    pub b: i64,
    pub result: i64,
    pub selector: i64,
    pub use_: Use,
    pub offset: i64,
    pub masked: bool,
}
unsafe impl bbp_rt::Pod for Operation {}
impl Default for Operation {
    fn default() -> Self {
        Self {
            op: crate::numeric_loop::LoopOp::Add,
            a: 0i64,
            b: 0i64,
            result: 0i64,
            selector: 0i64,
            use_: Use::Value,
            offset: 0i64,
            masked: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Access {
    pub reg: i64,
    pub slot: i64,
}
unsafe impl bbp_rt::Pod for Access {}
impl Default for Access {
    fn default() -> Self {
        Self {
            reg: 0i64,
            slot: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Reload {
    pub at: i64,
    pub reg: i64,
    pub slot: i64,
}
unsafe impl bbp_rt::Pod for Reload {}
impl Default for Reload {
    fn default() -> Self {
        Self {
            at: 0i64,
            reg: 0i64,
            slot: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Copy {
    pub dst: i64,
    pub src: i64,
}
unsafe impl bbp_rt::Pod for Copy {}
impl Default for Copy {
    fn default() -> Self {
        Self {
            dst: 0i64,
            src: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Table {
    pub op: crate::numeric_loop::LoopOp,
    pub start: i64,
    pub count: i64,
    pub offset: i64,
}
unsafe impl bbp_rt::Pod for Table {}
impl Default for Table {
    fn default() -> Self {
        Self {
            op: crate::numeric_loop::LoopOp::Add,
            start: 0i64,
            count: 0i64,
            offset: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Body {
    pub counter: i64,
    pub descending: bool,
    pub tables: bbp_rt::InlineVec<Table, 16>,
    pub width: i64,
    pub loads: bbp_rt::InlineVec<Access, 21>,
    pub saves: bbp_rt::InlineVec<Access, 21>,
    pub reloads: bbp_rt::InlineVec<Reload, 128>,
    pub outputs: bbp_rt::InlineVec<Access, 15>,
    pub ops: bbp_rt::InlineVec<Operation, 128>,
    pub moves: bbp_rt::InlineVec<Copy, 42>,
}
impl Default for Body {
    fn default() -> Self {
        Self {
            counter: (((-(1i64))) as i64),
            descending: false,
            tables: bbp_rt::InlineVec::new(),
            width: ((table_base) as i64),
            loads: bbp_rt::InlineVec::new(),
            saves: bbp_rt::InlineVec::new(),
            reloads: bbp_rt::InlineVec::new(),
            outputs: bbp_rt::InlineVec::new(),
            ops: bbp_rt::InlineVec::new(),
            moves: bbp_rt::InlineVec::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Allocation {
    pub last: [i64; 128],
    pub defined: [bool; 128],
    pub regs: [i64; 128],
    pub available: i64,
}
unsafe impl bbp_rt::Pod for Allocation {}
impl Default for Allocation {
    fn default() -> Self {
        Self {
            last: [(((-(1i64))) as i64); 128i64 as usize],
            defined: [false; 128i64 as usize],
            regs: [(((-(1i64))) as i64); 128i64 as usize],
            available: 0i64,
        }
    }
}

pub const output_base: i64 = 128i64;
pub const one_slot: i64 = 272i64;
pub const table_base: i64 = 274i64;
pub const table_limit: i64 = 16384i64;
pub const scratch: i64 = 21i64;
pub const max_code_bytes: i64 = 4096i64;
pub const batch_steps: i64 = 131072i64;
pub const entry_bound: i64 = 4294967296i64;
pub const loop_bound: i64 = 8589934592i64;
pub const sum_entry: i64 = 562949953421312i64;
pub const sum_bound: i64 = 1688849860263936i64;

pub fn integer_inputs(t: &crate::numeric_loop::NumericTrace, inputs: &[WordInput]) -> bool {
    for &input in (inputs)[..].iter() {
        if !(fits_integer(t.regs[(input.slot) as usize], input.limit)) {
            return false;
        }
    }
    return true;
}

pub fn fits_integer(n: f64, limit: i64) -> bool {
    return ((((n >= (((limit).wrapping_neg()) as f64)) && (n <= ((limit) as f64))) && (n == crate::gs_std_math::trunc__f64(n))) && ((n != 0.0f64) || ((1.0f64 / n) > 0.0f64)));
}

pub fn word_plan(t: &crate::numeric_loop::NumericTrace, count: i64, body: &mut Body, inputs: &mut bbp_rt::InlineVec<WordInput, 128>, spare_outputs: bool) -> bool {
    if !(word_path(t)) {
        return false;
    }
    if !(plan(t, count, body, false)) {
        if !(spare_outputs) {
            return false;
        }
        *body = Body { counter: -1i64, descending: false, tables: bbp_rt::InlineVec::new(), width: 274i64, loads: bbp_rt::InlineVec::new(), saves: bbp_rt::InlineVec::new(), reloads: bbp_rt::InlineVec::new(), outputs: bbp_rt::InlineVec::new(), ops: bbp_rt::InlineVec::new(), moves: bbp_rt::InlineVec::new(), };
        if !(plan(t, count, body, true)) {
            return false;
        }
    }
    for &op in (body.ops)[..].iter() {
        if ((is_guard(op.op) || (op.op == crate::numeric_loop::LoopOp::Not)) || (comparison(op.op) && (op.use_ == Use::Value))) {
            return false;
        }
    }
    for &load in (body.loads)[..].iter() {
        if (load.slot < 128i64) {
            { let _pv0 = WordInput { slot: load.slot, limit: 4294967296i64, }; (inputs).push(_pv0) };
        }
    }
    for &load in (body.reloads)[..].iter() {
        { let _pv1 = WordInput { slot: load.slot, limit: 4294967296i64, }; (inputs).push(_pv1) };
    }
    body.counter = -1i64;
    return (((((inputs).len() as i64) > 0i64) && word_ranges(t, inputs)) && integer_inputs(t, &((*inputs))[..]));
}

pub fn word_path(t: &crate::numeric_loop::NumericTrace) -> bool {
    let mut candidate: bool = false;
    for &ins in (t.code)[..].iter() {
        match ins.op {
            crate::numeric_loop::LoopOp::Bitwise | crate::numeric_loop::LoopOp::Add | crate::numeric_loop::LoopOp::Sub | crate::numeric_loop::LoopOp::Element | crate::numeric_loop::LoopOp::Index | crate::numeric_loop::LoopOp::ViewRead => {
                candidate = true;
            },
            crate::numeric_loop::LoopOp::Inc | crate::numeric_loop::LoopOp::Dec | crate::numeric_loop::LoopOp::Not | crate::numeric_loop::LoopOp::Eq | crate::numeric_loop::LoopOp::Lt | crate::numeric_loop::LoopOp::Le | crate::numeric_loop::LoopOp::Gt | crate::numeric_loop::LoopOp::Ge | crate::numeric_loop::LoopOp::GuardTrue | crate::numeric_loop::LoopOp::GuardFalse => {
            },
            _ => {
                return false;
            },
        }
    }
    return candidate;
}

pub fn plan(t: &crate::numeric_loop::NumericTrace, count: i64, body: &mut Body, separate: bool) -> bool {
    if (((count < 1i64) || (count > 21i64)) || ((((t.writes).len() as i64)).wrapping_add(((t.members).len() as i64)) > 21i64)) {
        return false;
    }
    if allocate(t, count, body, false, separate) {
        return true;
    }
    *body = Body { counter: -1i64, descending: false, tables: bbp_rt::InlineVec::new(), width: 274i64, loads: bbp_rt::InlineVec::new(), saves: bbp_rt::InlineVec::new(), reloads: bbp_rt::InlineVec::new(), outputs: bbp_rt::InlineVec::new(), ops: bbp_rt::InlineVec::new(), moves: bbp_rt::InlineVec::new(), };
    return allocate(t, count, body, true, separate);
}

pub fn allocate(t: &crate::numeric_loop::NumericTrace, count: i64, body: &mut Body, delayed: bool, separate: bool) -> bool {
    let mut a: Allocation = Allocation { last: [-1i64; 128i64 as usize], defined: [false; 128i64 as usize], regs: [-1i64; 128i64 as usize], available: ((1i64).wrapping_shl((count) as u32)).wrapping_sub(1i64), };
    if !(lifetimes(t, &mut a)) {
        return false;
    }
    {
        let mut _fi0: usize = 0;
        while _fi0 < (t.writes).len() {
            let _cur1 = _fi0; _fi0 += 1;
            let w: crate::numeric_loop::LoopWrite = (t.writes)[_cur1];
            let i: i64 = _cur1 as i64;
            let mut initial: i64 = -1i64;
            for &cycle in (t.cycles)[..].iter() {
                if (cycle.slot == w.slot) {
                    initial = cycle.reg;
                    break;
                }
            }
            if ((initial < 0i64) && separate) {
                if (((body.outputs).len() as i64) == 15i64) {
                    return false;
                }
                { let _pv2 = Access { reg: w.reg, slot: (128i64).wrapping_add(i), }; (body.outputs).push(_pv2) };
            } else if !({ let _a3 = ((t.regs).len() as i64); pin(&mut a, body, initial, _a3, i) }) {
                return false;
            }
        }
    }
    {
        let mut _fi4: usize = 0;
        while _fi4 < (t.members).len() {
            let _cur5 = _fi4; _fi4 += 1;
            let m: crate::numeric_loop::LoopMember = (t.members)[_cur5];
            let i: i64 = _cur5 as i64;
            if !({ let _a6 = m.initial; let _a7 = ((t.regs).len() as i64); let _a8 = (((t.writes).len() as i64)).wrapping_add(i); pin(&mut a, body, _a6, _a7, _a8) }) {
                return false;
            }
        }
    }
    for i in 0i64..(((t.regs).len() as i64)) {
        if (((bbp_rt::idx_nobc(&(a.last)[..], (i) as usize) < 0i64) || bbp_rt::idx_nobc(&(a.defined)[..], (i) as usize)) || (bbp_rt::idx_nobc(&(a.regs)[..], (i) as usize) >= 0i64)) {
            continue;
        }
        if (delayed && (bbp_rt::idx_nobc(&(a.last)[..], (i) as usize) < ((t.code).len() as i64))) {
            continue;
        }
        let mut r: i64 = take(&mut a);
        if (r < 0i64) {
            return false;
        }
        a.regs[(i) as usize] = r;
        { let _pv9 = Access { reg: r, slot: i, }; (body.loads).push(_pv9) };
    }
    if !(select_ops(t, &mut a, body)) {
        return false;
    }
    let mut copies: bbp_rt::InlineVec<Copy, 21> = bbp_rt::InlineVec::new();
    for i in 0i64..(((body.outputs).len() as i64)) {
        let mut reg: i64 = a.regs[(body.outputs[(i) as usize].reg) as usize];
        if (reg < 0i64) {
            return false;
        }
        body.outputs[(i) as usize].reg = reg;
    }
    for &dest in (body.saves)[..].iter() {
        let mut i: i64 = (dest.slot).wrapping_sub(128i64);
        let mut value: i64 = if (i < ((t.writes).len() as i64)) {
            t.writes[(i) as usize].reg
        } else { t.members[((i).wrapping_sub(((t.writes).len() as i64))) as usize].reg };
        let mut src: i64 = a.regs[(value) as usize];
        if (src < 0i64) {
            return false;
        }
        if (src != dest.reg) {
            { let _pv10 = Copy { dst: dest.reg, src: src, }; (copies).push(_pv10) };
        }
    }
    { let _a11: Allocation = *(&a); index_counter(t, &_a11, body) };
    parallel_copies(body, &mut copies);
    return true;
}

pub fn lifetimes(t: &crate::numeric_loop::NumericTrace, a: &mut Allocation) -> bool {
    if (((t.output >= 0i64) || (((t.code).len() as i64) == 0i64)) || (t.steps <= 0i64)) {
        return false;
    }
    for (_i0, &ins) in (t.code)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if !({ let _a1 = ins.a; let _a2 = ((t.regs).len() as i64); record_use(a, _a1, _a2, i) }) {
            return false;
        }
        if is_guard(ins.op) {
            continue;
        }
        if binary_op(ins.op) {
            if !({ let _a3 = ins.b; let _a4 = ((t.regs).len() as i64); record_use(a, _a3, _a4, i) }) {
                return false;
            }
            if ((ins.op == crate::numeric_loop::LoopOp::Select) && !({ let _a5 = ins.bound; let _a6 = ((t.regs).len() as i64); record_use(a, _a5, _a6, i) })) {
                return false;
            }
        } else { match ins.op {
                crate::numeric_loop::LoopOp::Inc | crate::numeric_loop::LoopOp::Dec | crate::numeric_loop::LoopOp::Neg | crate::numeric_loop::LoopOp::Not | crate::numeric_loop::LoopOp::Index | crate::numeric_loop::LoopOp::Element | crate::numeric_loop::LoopOp::ViewRead => {
                },
                _ => {
                    return false;
                },
            } }
        if ((((ins.out < 0i64) || (ins.out >= ((t.regs).len() as i64))) || a.defined[(ins.out) as usize]) || (a.last[(ins.out) as usize] >= 0i64)) {
            return false;
        }
        { let _ix7 = (ins.out) as usize; let _rhs8 = true; a.defined[_ix7] = _rhs8; }
    }
    for &w in (t.writes)[..].iter() {
        if !({ let _a9 = w.reg; let _a10 = ((t.regs).len() as i64); let _a11 = ((t.code).len() as i64); record_use(a, _a9, _a10, _a11) }) {
            return false;
        }
    }
    for &m in (t.members)[..].iter() {
        if !({ let _a12 = m.reg; let _a13 = ((t.regs).len() as i64); let _a14 = ((t.code).len() as i64); record_use(a, _a12, _a13, _a14) }) {
            return false;
        }
    }
    return true;
}

pub fn record_use(a: &mut Allocation, reg: i64, count: i64, at: i64) -> bool {
    if ((reg < 0i64) || (reg >= count)) {
        return false;
    }
    a.last[(reg) as usize] = at;
    return true;
}

pub fn is_guard(mut op: crate::numeric_loop::LoopOp) -> bool {
    return ((op == crate::numeric_loop::LoopOp::GuardTrue) || (op == crate::numeric_loop::LoopOp::GuardFalse));
}

pub fn binary_op(mut op: crate::numeric_loop::LoopOp) -> bool {
    return match op {
        crate::numeric_loop::LoopOp::Add | crate::numeric_loop::LoopOp::Sub | crate::numeric_loop::LoopOp::Mul | crate::numeric_loop::LoopOp::Div | crate::numeric_loop::LoopOp::Rem | crate::numeric_loop::LoopOp::Bitwise | crate::numeric_loop::LoopOp::Eq | crate::numeric_loop::LoopOp::Lt | crate::numeric_loop::LoopOp::Le | crate::numeric_loop::LoopOp::Gt | crate::numeric_loop::LoopOp::Ge | crate::numeric_loop::LoopOp::Select => true,
        _ => false,
    };
}

pub fn pin(a: &mut Allocation, body: &mut Body, initial: i64, n: i64, output: i64) -> bool {
    let mut reg: i64 = take(a);
    if (reg < 0i64) {
        return false;
    }
    if (initial >= 0i64) {
        if (((initial >= n) || bbp_rt::idx_nobc(&(a.defined)[..], (initial) as usize)) || (bbp_rt::idx_nobc(&(a.regs)[..], (initial) as usize) >= 0i64)) {
            return false;
        }
        a.regs[(initial) as usize] = reg;
        { let _pv0 = Access { reg: reg, slot: initial, }; (body.loads).push(_pv0) };
    }
    let mut target: Access = Access { reg: reg, slot: (128i64).wrapping_add(output), };
    if (initial < 0i64) {
        (body.loads).push(target);
    }
    (body.saves).push(target);
    return true;
}

pub fn take(a: &mut Allocation) -> i64 {
    if (a.available == 0i64) {
        return -1i64;
    }
    let mut reg: i64 = crate::gs_std_std::ctz(((a.available) as u64));
    a.available = (a.available & (a.available).wrapping_sub(1i64));
    return reg;
}

pub fn select_ops(t: &crate::numeric_loop::NumericTrace, a: &mut Allocation, body: &mut Body) -> bool {
    let mut i: i64 = 0i64;
    while (i < ((t.code).len() as i64)) {
        let mut ins: crate::numeric_loop::LoopIns = t.code[(i) as usize];
        let mut at: i64 = i;
        i = (i).wrapping_add(1i64);
        let mut masked: bool = masked_read(t, &*(a), at);
        if ((!({ let _a0 = ins.a; require_input(a, body, _a0) }) || ((!(masked) && binary_op(ins.op)) && !({ let _a1 = ins.b; require_input(a, body, _a1) }))) || ((ins.op == crate::numeric_loop::LoopOp::Select) && !({ let _a2 = ins.bound; require_input(a, body, _a2) }))) {
            return false;
        }
        let mut lhs: i64 = a.regs[(ins.a) as usize];
        { let _a3 = ins.a; expire(a, _a3, at) };
        if masked {
            ins = t.code[(i) as usize];
            i = (i).wrapping_add(1i64);
        }
        let mut op: Operation = Operation { op: ins.op, a: lhs, b: 0i64, result: 0i64, selector: 0i64, use_: Use::Value, offset: 0i64, masked: masked, };
        if is_guard(ins.op) {
            (body.ops).push(op);
            continue;
        }
        if binary_op(ins.op) {
            op.b = a.regs[(ins.b) as usize];
            { let _a4 = ins.b; expire(a, _a4, at) };
            if (ins.op == crate::numeric_loop::LoopOp::Bitwise) {
                op.selector = ins.bound;
            }
            if (ins.op == crate::numeric_loop::LoopOp::Select) {
                op.selector = a.regs[(ins.bound) as usize];
                { let _a5 = ins.bound; expire(a, _a5, at) };
            }
        }
        if table_read(ins.op) {
            if (ins.op == crate::numeric_loop::LoopOp::ViewRead) {
                op.op = crate::numeric_loop::LoopOp::Element;
            }
            op.offset = locate_table(body, ins);
            if (op.offset < 0i64) {
                return false;
            }
            op.selector = ins.bound;
        }
        if (a.last[(ins.out) as usize] < 0i64) {
            if table_read(ins.op) {
                op.result = 21i64;
                (body.ops).push(op);
            }
            continue;
        }
        let mut consumed: i64 = if comparison(ins.op) {
            { let _a6 = ins.out; guard_length(t, &*(a), i, _a6) }
        } else { 0i64 };
        if (consumed > 0i64) {
            i = (i).wrapping_add(consumed);
            let mut positive: bool = (t.code[((i).wrapping_sub(1i64)) as usize].op == crate::numeric_loop::LoopOp::GuardTrue);
            op.use_ = if (positive == (consumed == 1i64)) {
                Use::Require
            } else { Use::Reject };
        } else {
            op.result = take(a);
            if (op.result < 0i64) {
                return false;
            }
            { let _ix7 = (ins.out) as usize; let _rhs8 = op.result; a.regs[_ix7] = _rhs8; }
        }
        (body.ops).push(op);
    }
    return true;
}

pub fn masked_read(t: &crate::numeric_loop::NumericTrace, a: &Allocation, at: i64) -> bool {
    let mut ins: crate::numeric_loop::LoopIns = t.code[(at) as usize];
    let mut next: i64 = (at).wrapping_add(1i64);
    if (((((ins.op != crate::numeric_loop::LoopOp::Bitwise) || (ins.bound != 63i64)) || (next >= ((t.code).len() as i64))) || (a.last[(ins.out) as usize] != next)) || a.defined[(ins.b) as usize]) {
        return false;
    }
    let mut load: crate::numeric_loop::LoopIns = bbp_rt::idx_nobc(&(t.code)[..], (next) as usize);
    if (((((!(table_read(load.op)) || (load.a != ins.out)) || (load.bound < 2i64)) || (load.bound > 16384i64)) || ((load.bound & (load.bound).wrapping_sub(1i64)) != 0i64)) || (t.regs[(ins.b) as usize] != (((load.bound).wrapping_sub(1i64)) as f64))) {
        return false;
    }
    for &cycle in (t.cycles)[..].iter() {
        if (cycle.reg == ins.b) {
            return false;
        }
    }
    for &member in (t.members)[..].iter() {
        if (member.initial == ins.b) {
            return false;
        }
    }
    return true;
}

#[inline(always)]
pub fn table_read(mut op: crate::numeric_loop::LoopOp) -> bool {
    return (((op == crate::numeric_loop::LoopOp::Element) || (op == crate::numeric_loop::LoopOp::Index)) || (op == crate::numeric_loop::LoopOp::ViewRead));
}

pub fn require_input(a: &mut Allocation, body: &mut Body, slot: i64) -> bool {
    if (a.regs[(slot) as usize] >= 0i64) {
        return true;
    }
    if bbp_rt::idx_nobc(&(a.defined)[..], (slot) as usize) {
        return false;
    }
    let mut reg: i64 = take(a);
    if (reg < 0i64) {
        return false;
    }
    a.regs[(slot) as usize] = reg;
    a.defined[(slot) as usize] = true;
    { let _pv0 = Reload { at: ((body.ops).len() as i64), reg: reg, slot: slot, }; (body.reloads).push(_pv0) };
    return true;
}

pub fn expire(a: &mut Allocation, reg: i64, at: i64) {
    if (a.defined[(reg) as usize] && (bbp_rt::idx_nobc(&(a.last)[..], (reg) as usize) == at)) {
        a.available |= (1i64).wrapping_shl((bbp_rt::idx_nobc(&(a.regs)[..], (reg) as usize)) as u32);
    }
}

pub fn locate_table(body: &mut Body, mut ins: crate::numeric_loop::LoopIns) -> i64 {
    if ((ins.b < 0i64) || (ins.bound <= 0i64)) {
        return -1i64;
    }
    for &table in (body.tables)[..].iter() {
        if (((table.op == ins.op) && (table.start == ins.b)) && (table.count == ins.bound)) {
            return table.offset;
        }
    }
    let mut offset: i64 = body.width;
    if ((((body.tables).len() as i64) == 16i64) || (ins.bound > (16658i64).wrapping_sub(offset))) {
        return -1i64;
    }
    { let _pv0 = Table { op: ins.op, start: ins.b, count: ins.bound, offset: offset, }; (body.tables).push(_pv0) };
    body.width = (body.width).wrapping_add(ins.bound);
    return offset;
}

pub fn comparison(mut op: crate::numeric_loop::LoopOp) -> bool {
    return match op {
        crate::numeric_loop::LoopOp::Eq | crate::numeric_loop::LoopOp::Lt | crate::numeric_loop::LoopOp::Le | crate::numeric_loop::LoopOp::Gt | crate::numeric_loop::LoopOp::Ge => true,
        _ => false,
    };
}

pub fn guard_length(t: &crate::numeric_loop::NumericTrace, a: &Allocation, next: i64, output: i64) -> i64 {
    if (((next >= ((t.code).len() as i64)) || (a.last[(output) as usize] != next)) || (t.code[(next) as usize].a != output)) {
        return 0i64;
    }
    let mut inst: crate::numeric_loop::LoopIns = bbp_rt::idx_nobc(&(t.code)[..], (next) as usize);
    if is_guard(inst.op) {
        return 1i64;
    }
    if (((((inst.op == crate::numeric_loop::LoopOp::Not) && ((next).wrapping_add(1i64) < ((t.code).len() as i64))) && (a.last[(inst.out) as usize] == (next).wrapping_add(1i64))) && (t.code[((next).wrapping_add(1i64)) as usize].a == inst.out)) && is_guard(t.code[((next).wrapping_add(1i64)) as usize].op)) {
        return 2i64;
    }
    return 0i64;
}

pub fn index_counter(t: &crate::numeric_loop::NumericTrace, a: &Allocation, body: &mut Body) {
    for &ins in (t.code)[..].iter() {
        if ((ins.op != crate::numeric_loop::LoopOp::Inc) && (ins.op != crate::numeric_loop::LoopOp::Dec)) {
            continue;
        }
        let mut advances: bool = false;
        for &cycle in (t.cycles)[..].iter() {
            if (cycle.reg != ins.a) {
                continue;
            }
            for &w in (t.writes)[..].iter() {
                if ((w.slot == cycle.slot) && (w.reg == ins.out)) {
                    advances = true;
                }
            }
        }
        for &m in (t.members)[..].iter() {
            if ((m.initial == ins.a) && (m.reg == ins.out)) {
                advances = true;
            }
        }
        if !(advances) {
            continue;
        }
        let mut reg: i64 = a.regs[(ins.a) as usize];
        for &op in (body.ops)[..].iter() {
            if (table_read(op.op) && (op.a == reg)) {
                body.counter = reg;
                body.descending = (ins.op == crate::numeric_loop::LoopOp::Dec);
                return;
            }
        }
    }
}

pub fn parallel_copies(body: &mut Body, copies: &mut bbp_rt::InlineVec<Copy, 21>) {
    while (((copies).len() as i64) > 0i64) {
        let mut found: bool = false;
        {
            let mut _fi0: usize = 0;
            while _fi0 < (copies).len() {
                let _cur1 = _fi0; _fi0 += 1;
                let move_: Copy = (copies)[_cur1];
                let i: i64 = _cur1 as i64;
                let mut needed: bool = false;
                for &other in (copies)[..].iter() {
                    if (other.src == move_.dst) {
                        needed = true;
                        break;
                    }
                }
                if needed {
                    continue;
                }
                (body.moves).push(move_);
                { let _ix2 = (i) as usize; let _rhs3 = bbp_rt::idx_nobc(&(copies)[..], ((((copies).len() as i64)).wrapping_sub(1i64)) as usize); copies[_ix2] = _rhs3; }
                (copies).pop_nobc();
                found = true;
                break;
            }
        }
        if !(found) {
            let mut reg: i64 = copies[(0i64) as usize].dst;
            { let _pv4 = Copy { dst: 21i64, src: reg, }; (body.moves).push(_pv4) };
            for i in 0i64..(((copies).len() as i64)) {
                if (copies[(i) as usize].src == reg) {
                    copies[(i) as usize].src = 21i64;
                }
            }
        }
    }
}

pub fn word_ranges(t: &crate::numeric_loop::NumericTrace, inputs: &mut bbp_rt::InlineVec<WordInput, 128>) -> bool {
    let mut bound: [i64; 128] = [8589934592i64; 128i64 as usize];
    let mut step: [i64; 128] = [-1i64; 128i64 as usize];
    for i in 0i64..(((inputs).len() as i64)) {
        let mut slot: i64 = inputs[(i) as usize].slot;
        if !(fits_integer(t.regs[(slot) as usize], 1i64)) {
            continue;
        }
        let mut fixed: bool = true;
        for &cycle in (t.cycles)[..].iter() {
            if (cycle.reg == slot) {
                fixed = false;
            }
        }
        for &member in (t.members)[..].iter() {
            if (member.initial == slot) {
                fixed = false;
            }
        }
        if fixed {
            bound[(slot) as usize] = 1i64;
            inputs[(i) as usize].limit = 1i64;
        }
    }
    for &ins in (t.code)[..].iter() {
        if ((ins.op != crate::numeric_loop::LoopOp::Add) && (ins.op != crate::numeric_loop::LoopOp::Sub)) {
            continue;
        }
        if ((bound[(ins.b) as usize] > 1i64) && { let _a0 = ins.a; let _a1 = ins.out; feeds_back(t, _a0, _a1) }) {
            { let _ix2 = (ins.a) as usize; let _rhs3 = 1688849860263936i64; bound[_ix2] = _rhs3; }
        }
        if ((bound[(ins.a) as usize] > 1i64) && { let _a4 = ins.b; let _a5 = ins.out; feeds_back(t, _a4, _a5) }) {
            { let _ix6 = (ins.b) as usize; let _rhs7 = 1688849860263936i64; bound[_ix6] = _rhs7; }
        }
    }
    for i in 0i64..(((inputs).len() as i64)) {
        if (bound[(inputs[(i) as usize].slot) as usize] == 1688849860263936i64) {
            inputs[(i) as usize].limit = 562949953421312i64;
        }
    }
    for &ins in (t.code)[..].iter() {
        if is_guard(ins.op) {
            continue;
        }
        match ins.op {
            crate::numeric_loop::LoopOp::Bitwise | crate::numeric_loop::LoopOp::Element | crate::numeric_loop::LoopOp::Index | crate::numeric_loop::LoopOp::ViewRead => {
                { let _ix8 = (ins.out) as usize; let _rhs9 = 4294967296i64; bound[_ix8] = _rhs9; }
            },
            crate::numeric_loop::LoopOp::Add | crate::numeric_loop::LoopOp::Sub => {
                { let _ix10 = (ins.out) as usize; let _rhs11 = (bound[(ins.a) as usize]).wrapping_add(bound[(ins.b) as usize]); bound[_ix10] = _rhs11; }
                if ((bound[(ins.b) as usize] <= 1i64) || ((bound[(ins.a) as usize] == 1688849860263936i64) && (bound[(ins.b) as usize] <= 8589934592i64))) {
                    { let _ix12 = (ins.out) as usize; let _rhs13 = ins.a; step[_ix12] = _rhs13; }
                }
                if ((bound[(ins.a) as usize] <= 1i64) || ((bound[(ins.b) as usize] == 1688849860263936i64) && (bound[(ins.a) as usize] <= 8589934592i64))) {
                    { let _ix14 = (ins.out) as usize; let _rhs15 = ins.b; step[_ix14] = _rhs15; }
                }
            },
            crate::numeric_loop::LoopOp::Inc | crate::numeric_loop::LoopOp::Dec => {
                { let _ix16 = (ins.out) as usize; let _rhs17 = (bound[(ins.a) as usize]).wrapping_add(1i64); bound[_ix16] = _rhs17; }
                { let _ix18 = (ins.out) as usize; let _rhs19 = ins.a; step[_ix18] = _rhs19; }
            },
            _ => {
                { let _ix20 = (ins.out) as usize; let _rhs21 = 1i64; bound[_ix20] = _rhs21; }
            },
        }
        if (bound[(ins.out) as usize] >= 9007199254740992i64) {
            return false;
        }
    }
    for &cycle in (t.cycles)[..].iter() {
        for &w in (t.writes)[..].iter() {
            if (((w.slot == cycle.slot) && (bound[(w.reg) as usize] > 8589934592i64)) && (step[(w.reg) as usize] != cycle.reg)) {
                return false;
            }
        }
    }
    for &m in (t.members)[..].iter() {
        if ((bound[(m.reg) as usize] > 8589934592i64) && (step[(m.reg) as usize] != m.initial)) {
            return false;
        }
    }
    return true;
}

pub fn feeds_back(t: &crate::numeric_loop::NumericTrace, before: i64, after: i64) -> bool {
    for &m in (t.members)[..].iter() {
        if ((m.initial == before) && (m.reg == after)) {
            return true;
        }
    }
    for &cycle in (t.cycles)[..].iter() {
        if (cycle.reg != before) {
            continue;
        }
        for &w in (t.writes)[..].iter() {
            if ((w.slot == cycle.slot) && (w.reg == after)) {
                return true;
            }
        }
    }
    return false;
}

