// Emitted from crates/big-boy-pants-js/src/numeric_loop.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum LoopOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Lt,
    Le,
    Gt,
    Ge,
    GuardTrue,
    GuardFalse,
    Index,
    Element,
    ViewRead,
    Not,
    Inc,
    Dec,
    Neg,
    Bitwise,
    NaN,
    Finite,
    Integer,
    SafeInteger,
    Decimal,
    ParseDecimal,
    Select,
}
unsafe impl bbp_rt::Pod for LoopOp {}
impl bbp_rt::GooseDisplay for LoopOp {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            LoopOp::Add => b"LoopOp.Add",
            LoopOp::Sub => b"LoopOp.Sub",
            LoopOp::Mul => b"LoopOp.Mul",
            LoopOp::Div => b"LoopOp.Div",
            LoopOp::Rem => b"LoopOp.Rem",
            LoopOp::Eq => b"LoopOp.Eq",
            LoopOp::Lt => b"LoopOp.Lt",
            LoopOp::Le => b"LoopOp.Le",
            LoopOp::Gt => b"LoopOp.Gt",
            LoopOp::Ge => b"LoopOp.Ge",
            LoopOp::GuardTrue => b"LoopOp.GuardTrue",
            LoopOp::GuardFalse => b"LoopOp.GuardFalse",
            LoopOp::Index => b"LoopOp.Index",
            LoopOp::Element => b"LoopOp.Element",
            LoopOp::ViewRead => b"LoopOp.ViewRead",
            LoopOp::Not => b"LoopOp.Not",
            LoopOp::Inc => b"LoopOp.Inc",
            LoopOp::Dec => b"LoopOp.Dec",
            LoopOp::Neg => b"LoopOp.Neg",
            LoopOp::Bitwise => b"LoopOp.Bitwise",
            LoopOp::NaN => b"LoopOp.NaN",
            LoopOp::Finite => b"LoopOp.Finite",
            LoopOp::Integer => b"LoopOp.Integer",
            LoopOp::SafeInteger => b"LoopOp.SafeInteger",
            LoopOp::Decimal => b"LoopOp.Decimal",
            LoopOp::ParseDecimal => b"LoopOp.ParseDecimal",
            LoopOp::Select => b"LoopOp.Select",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum LoopType {
    Number,
    Bool,
    Box,
    Collection,
    Constant,
    Arguments,
}
unsafe impl bbp_rt::Pod for LoopType {}
impl bbp_rt::GooseDisplay for LoopType {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            LoopType::Number => b"LoopType.Number",
            LoopType::Bool => b"LoopType.Bool",
            LoopType::Box => b"LoopType.Box",
            LoopType::Collection => b"LoopType.Collection",
            LoopType::Constant => b"LoopType.Constant",
            LoopType::Arguments => b"LoopType.Arguments",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct LoopIns {
    pub op: LoopOp,
    pub a: i64,
    pub b: i64,
    pub out: i64,
    pub bound: i64,
}
unsafe impl bbp_rt::Pod for LoopIns {}
impl Default for LoopIns {
    fn default() -> Self {
        Self {
            op: LoopOp::Add,
            a: 0i64,
            b: 0i64,
            out: 0i64,
            bound: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct LoopRead {
    pub slot: i64,
    pub reg: i64,
    pub original: crate::value::Value,
}
unsafe impl bbp_rt::Pod for LoopRead {}
impl Default for LoopRead {
    fn default() -> Self {
        Self {
            slot: 0i64,
            reg: 0i64,
            original: crate::value::Value::default(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct LoopWrite {
    pub slot: i64,
    pub reg: i64,
}
unsafe impl bbp_rt::Pod for LoopWrite {}
impl Default for LoopWrite {
    fn default() -> Self {
        Self {
            slot: 0i64,
            reg: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct LoopMember {
    pub owner: i64,
    pub slot: i64,
    pub initial: i64,
    pub reg: i64,
}
unsafe impl bbp_rt::Pod for LoopMember {}
impl Default for LoopMember {
    fn default() -> Self {
        Self {
            owner: 0i64,
            slot: 0i64,
            initial: 0i64,
            reg: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct LoopEntry {
    pub value: f64,
    pub cost: i64,
}
unsafe impl bbp_rt::Pod for LoopEntry {}
impl Default for LoopEntry {
    fn default() -> Self {
        Self {
            value: 0.0f64,
            cost: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct NumericTrace {
    pub calls: bool,
    pub steps: i64,
    pub extra: i64,
    pub committed: i64,
    pub reads: bbp_rt::InlineVec<LoopRead, 128>,
    pub writes: bbp_rt::InlineVec<LoopWrite, 128>,
    pub cycles: bbp_rt::InlineVec<LoopWrite, 128>,
    pub code: bbp_rt::InlineVec<LoopIns, 128>,
    pub regs: bbp_rt::InlineVec<f64, 128>,
    pub data: bbp_rt::InlineVec<LoopEntry, 256>,
    pub output: i64,
    pub append_reg: i64,
    pub append_if: i64,
    pub output_index: i64,
    pub members: bbp_rt::InlineVec<LoopMember, 16>,
}
impl Default for NumericTrace {
    fn default() -> Self {
        Self {
            calls: false,
            steps: 0i64,
            extra: 0i64,
            committed: 0i64,
            reads: bbp_rt::InlineVec::new(),
            writes: bbp_rt::InlineVec::new(),
            cycles: bbp_rt::InlineVec::new(),
            code: bbp_rt::InlineVec::new(),
            regs: bbp_rt::InlineVec::new(),
            data: bbp_rt::InlineVec::new(),
            output: (((-(1i64))) as i64),
            append_reg: 0i64,
            append_if: (((-(1i64))) as i64),
            output_index: (((-(1i64))) as i64),
            members: bbp_rt::InlineVec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct LoopCache {
    pub header: i64,
    pub base: i64,
    pub visited: bool,
    pub inline_ready: bool,
    pub active: bool,
    pub scratch: bbp_rt::ArenaVec<LoopScratch>,
    pub realm: i64,
    pub reclaims: i64,
    pub native_enabled: bool,
    pub native_attempted: bool,
    pub native_page: i64,
    pub entries: [i64; 64],
}
impl Default for LoopCache {
    fn default() -> Self {
        Self {
            header: (((-(1i64))) as i64),
            base: (((-(1i64))) as i64),
            visited: false,
            inline_ready: false,
            active: false,
            scratch: bbp_rt::ArenaVec::new(),
            realm: (((-(1i64))) as i64),
            reclaims: 0i64,
            native_enabled: false,
            native_attempted: false,
            native_page: (((-(1i64))) as i64),
            entries: [(((-(1i64))) as i64); 64i64 as usize],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct LoopScratch {
    pub trace: NumericTrace,
    pub recorder: Recorder,
}
impl Default for LoopScratch {
    fn default() -> Self {
        Self {
            trace: NumericTrace { calls: false, steps: 0i64, extra: 0i64, committed: 0i64, reads: bbp_rt::InlineVec::new(), writes: bbp_rt::InlineVec::new(), cycles: bbp_rt::InlineVec::new(), code: bbp_rt::InlineVec::new(), regs: bbp_rt::InlineVec::new(), data: bbp_rt::InlineVec::new(), output: (((-(1i64))) as i64), append_reg: 0i64, append_if: (((-(1i64))) as i64), output_index: (((-(1i64))) as i64), members: bbp_rt::InlineVec::new(), },
            recorder: Recorder { slots: bbp_rt::InlineVec::new(), initial: bbp_rt::InlineVec::new(), stack: bbp_rt::InlineVec::new(), types: bbp_rt::InlineVec::new(), arrays: bbp_rt::InlineVec::new(), cold_callee: (((-(1i64))) as i64), },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Recorder {
    pub slots: bbp_rt::InlineVec<i64, 128>,
    pub initial: bbp_rt::InlineVec<i64, 128>,
    pub stack: bbp_rt::InlineVec<i64, 128>,
    pub types: bbp_rt::InlineVec<LoopReg, 128>,
    pub arrays: bbp_rt::InlineVec<i64, 8>,
    pub cold_callee: i64,
}
impl Default for Recorder {
    fn default() -> Self {
        Self {
            slots: bbp_rt::InlineVec::new(),
            initial: bbp_rt::InlineVec::new(),
            stack: bbp_rt::InlineVec::new(),
            types: bbp_rt::InlineVec::new(),
            arrays: bbp_rt::InlineVec::new(),
            cold_callee: (((-(1i64))) as i64),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct LoopReg {
    pub kind: LoopType,
    pub object: crate::value::Value,
}
unsafe impl bbp_rt::Pod for LoopReg {}
impl Default for LoopReg {
    fn default() -> Self {
        Self {
            kind: LoopType::Number,
            object: crate::value::js_undefined(),
        }
    }
}

pub const EMPTY_LOOP_SCRATCH: [LoopScratch; 1] = [LoopScratch { trace: NumericTrace { calls: false, steps: 0i64, extra: 0i64, committed: 0i64, reads: bbp_rt::InlineVec::new(), writes: bbp_rt::InlineVec::new(), cycles: bbp_rt::InlineVec::new(), code: bbp_rt::InlineVec::new(), regs: bbp_rt::InlineVec::new(), data: bbp_rt::InlineVec::new(), output: -1i64, append_reg: 0i64, append_if: -1i64, output_index: -1i64, members: bbp_rt::InlineVec::new(), }, recorder: Recorder { slots: bbp_rt::InlineVec::new(), initial: bbp_rt::InlineVec::new(), stack: bbp_rt::InlineVec::new(), types: bbp_rt::InlineVec::new(), arrays: bbp_rt::InlineVec::new(), cold_callee: -1i64, }, }];

pub fn run_numeric_loop(t: &mut NumericTrace, job: &mut crate::source_vm::Job<'_>, fuel: i64, work: i64) -> (i64, i64) {
    if !(load_loop(t, &*(job))) {
        return (0i64, 0i64);
    }
    let mut regs: &mut [f64] = &mut (t.regs)[..];
    let mut ran: i64 = 0i64;
    let mut extra: i64 = 0i64;
    let mut code: &mut [LoopIns] = &mut (t.code)[..];
    let mut data: &mut [LoopEntry] = &mut (t.data)[..];
    let mut remaining: i64 = work;
    while (((fuel).wrapping_sub(ran) >= t.steps) && (remaining >= (t.steps).wrapping_add(t.extra))) {
        let mut cost: i64 = t.extra;
        for &op in (code)[..].iter() {
            let mut x: f64 = regs[(op.a) as usize];
            match op.op {
                LoopOp::Not => {
                    { let _ix0 = (op.out) as usize; let _rhs1 = (1.0f64 - x); regs[_ix0] = _rhs1; }
                },
                LoopOp::Select => {
                    { let _ix2 = (op.out) as usize; let _rhs3 = if (regs[(op.bound) as usize] != 0.0f64) {
                        x
                    } else { regs[(op.b) as usize] }; regs[_ix2] = _rhs3; }
                },
                LoopOp::GuardTrue => if (x == 0.0f64) {
                    return (ran, extra);
                },
                LoopOp::GuardFalse => if (x != 0.0f64) {
                    return (ran, extra);
                },
                LoopOp::ViewRead => {
                    if (!(((x >= 0.0f64) && (x < ((op.bound) as f64)))) || (x != crate::gs_std_math::trunc__f64(x))) {
                        return (ran, extra);
                    }
                    { let _ix4 = (op.out) as usize; let _rhs5 = { let _a6: crate::source_vm::Node = *({ let _a7 = op.b; crate::source_vm::node(&*(job.heap), _a7) }); let _a8 = ((x) as i64); crate::buffers::view_number(&*(job.heap), &_a6, _a8) }; regs[_ix4] = _rhs5; }
                },
                LoopOp::Element => {
                    if (!(((x >= 0.0f64) && (x < ((op.bound) as f64)))) || (x != crate::gs_std_math::trunc__f64(x))) {
                        return (ran, extra);
                    }
                    let mut v: crate::value::Value = { let _a9 = (op.b).wrapping_add(((x) as i64)); crate::source_vm::slot(&*(job.heap), _a9) };
                    if !(crate::value::is_number(v)) {
                        return (ran, extra);
                    }
                    { let _ix10 = (op.out) as usize; let _rhs11 = crate::value::num(v); regs[_ix10] = _rhs11; }
                },
                LoopOp::Index => {
                    if (!(((x >= 0.0f64) && (x < ((op.bound) as f64)))) || (x != crate::gs_std_math::trunc__f64(x))) {
                        return (ran, extra);
                    }
                    let mut cell: LoopEntry = data[((op.b).wrapping_add(((x) as i64))) as usize];
                    cost = (cost).wrapping_add(cell.cost);
                    { let _ix12 = (op.out) as usize; let _rhs13 = cell.value; regs[_ix12] = _rhs13; }
                },
                LoopOp::ParseDecimal => {
                    if ((regs[(op.b) as usize] != 10.0f64) || !(safe_integer(x))) {
                        return (ran, extra);
                    }
                    { let _ix14 = (op.out) as usize; let _rhs15 = if (x == 0.0f64) {
                        0.0f64
                    } else { x }; regs[_ix14] = _rhs15; }
                },
                _ => {
                    { let _ix16 = (op.out) as usize; let _rhs17 = loop_math(op.op, x, regs[(op.b) as usize], op.bound); regs[_ix16] = _rhs17; }
                },
            }
        }
        if (remaining < (t.steps).wrapping_add(cost)) {
            break;
        }
        remaining = (remaining).wrapping_sub((t.steps).wrapping_add(cost));
        if ((t.output >= 0i64) && ((t.append_if < 0i64) || (regs[(t.append_if) as usize] != 0.0f64))) {
            
            if crate::source_vm::bitmap_array({ let _a18 = t.output; crate::source_vm::node(&*(job.heap), _a18) }) {
                break;
            }
            let mut len: i64 = (({ let _a19 = t.output; crate::source_vm::node(&*(job.heap), _a19) }.length) as i64);
            let mut index: i64 = len;
            if (t.output_index >= 0i64) {
                let mut x: f64 = regs[(t.output_index) as usize];
                if (!(((x >= 0.0f64) && (x <= ((len) as f64)))) || (x != crate::gs_std_math::trunc__f64(x))) {
                    break;
                }
                index = ((x) as i64);
            }
            let mut count: u32 = { let _a20 = t.output; crate::source_vm::node(&*(job.heap), _a20) }.count;
            if (((index >= job.heap.limits.values) || (index >= 4294967295i64)) || ((index >= ((count) as i64)) && (!({ let _a21 = (index).wrapping_add(1i64); crate::source_vm::values_fit(&*(job.heap), _a21) }) || crate::source_vm::sparse_write(((count) as i64), index)))) {
                break;
            }
            if (remaining < 17179869184i64) {
                if (remaining < 1i64) {
                    break;
                }
                if (index >= ((count) as i64)) {
                    let (_, mut growth, _) = { let _a22 = t.output; crate::source_vm::element_growth(&*(job.heap), _a22, index) };
                    if (remaining < growth) {
                        break;
                    }
                }
            }
            let mut before: i64 = job.heap.work;
            if !({ let _a23 = crate::value::object(t.output); let _a24 = crate::value::number(regs[(t.append_reg) as usize]); crate::source_vm::set_element(job.heap, _a23, index, _a24) }) {
                break;
            }
            remaining = (remaining).wrapping_sub((job.heap.work).wrapping_sub(before));
        }
        for &dst in (t.writes)[..].iter() {
            { let _ix25 = (dst.slot) as usize; let _rhs26 = crate::value::number(regs[(dst.reg) as usize]); job.locals[_ix25] = _rhs26; }
        }
        for &field in (t.members)[..].iter() {
            { let _a27 = field.owner; let _a28 = field.slot; let _a29 = crate::value::number(regs[(field.reg) as usize]); crate::source_vm::set_slot_value(job.heap, _a27, _a28, _a29) };
        }
        for &src in (t.cycles)[..].iter() {
            { let _ix30 = (src.reg) as usize; let _rhs31 = crate::value::num(job.locals[(src.slot) as usize]); regs[_ix30] = _rhs31; }
        }
        for &field in (t.members)[..].iter() {
            { let _ix32 = (field.initial) as usize; let _rhs33 = crate::value::num({ let _a34 = field.owner; let _a35 = field.slot; crate::source_vm::slot_value(&*(job.heap), _a34, _a35) }); regs[_ix32] = _rhs33; }
        }
        ran = (ran).wrapping_add(t.steps);
        extra = (extra).wrapping_add(cost);
    }
    return (ran, extra);
}

pub fn load_loop(t: &mut NumericTrace, job: &crate::source_vm::Job<'_>) -> bool {
    let mut regs: &mut [f64] = &mut (t.regs)[..];
    for &read in (t.reads)[..].iter() {
        if ((read.slot < 0i64) || (read.slot >= ((job.locals).len() as i64))) {
            return false;
        }
        let mut v: crate::value::Value = job.locals[(read.slot) as usize];
        if crate::value::is_number(read.original) {
            if !(crate::value::is_number(v)) {
                return false;
            }
            { let _ix0 = (read.reg) as usize; let _rhs1 = crate::value::num(v); regs[_ix0] = _rhs1; }
        } else if (read.original != v) {
            return false;
        }
    }
    return true;
}

#[inline(always)]
pub fn safe_integer(n: f64) -> bool {
    return (((n >= -9007199254740991.0f64) && (n <= 9007199254740991.0f64)) && (crate::gs_std_math::trunc__f64(n) == n));
}

#[inline(always)]
pub fn loop_math(mut op: LoopOp, a: f64, b: f64, selector: i64) -> f64 {
    return match op {
        LoopOp::Add => (a + b),
        LoopOp::Sub => (a - b),
        LoopOp::Mul => (a * b),
        LoopOp::Div => (a / b),
        LoopOp::Rem => (a % b),
        LoopOp::Inc => (a + 1.0f64),
        LoopOp::Dec => (a - 1.0f64),
        LoopOp::Neg => (-(a)),
        LoopOp::Bitwise => crate::source_vm::bitwise(selector, a, b),
        LoopOp::NaN => if (a != a) {
            1.0f64
        } else { 0.0f64 },
        LoopOp::Finite => if ((a - a) == 0.0f64) {
            1.0f64
        } else { 0.0f64 },
        LoopOp::Integer => if (((a - a) == 0.0f64) && (crate::gs_std_math::trunc__f64(a) == a)) {
            1.0f64
        } else { 0.0f64 },
        LoopOp::SafeInteger => if safe_integer(a) {
            1.0f64
        } else { 0.0f64 },
        LoopOp::Decimal | LoopOp::ParseDecimal => if (a == 0.0f64) {
            0.0f64
        } else { a },
        LoopOp::Eq => if (a == b) {
            1.0f64
        } else { 0.0f64 },
        LoopOp::Lt => if (a < b) {
            1.0f64
        } else { 0.0f64 },
        LoopOp::Le => if (a <= b) {
            1.0f64
        } else { 0.0f64 },
        LoopOp::Gt => if (a > b) {
            1.0f64
        } else { 0.0f64 },
        LoopOp::Ge => if (a >= b) {
            1.0f64
        } else { 0.0f64 },
        _ => 0.0f64,
    };
}

pub fn start_inline(cache: &mut LoopCache, job: &mut crate::source_vm::Job<'_>, lb: i64, f: &crate::source_vm::Function, header: i64) -> bool {
    for _ in 0i64..(9i64) {
        prepare_loop(cache);
        let scratch0 = &mut cache.scratch[(0i64) as usize];
        let plan: &mut NumericTrace = &mut scratch0.trace;
        let rec: &mut Recorder = &mut scratch0.recorder;
        if crate::numeric_calls::record_calls(plan, rec, job, lb, f, header) {
            plan.calls = true;
            crate::numeric_calls::fold_invariants(plan);
            { let _ix0 = ((header & (((cache.entries).len() as i64)).wrapping_sub(1i64))) as usize; let _rhs1 = header; cache.entries[_ix0] = _rhs1; }
            cache.header = header;
            cache.base = lb;
            cache.visited = true;
            cache.inline_ready = true;
            return true;
        }
        if (rec.cold_callee >= 0i64) {
            if (job.can_write_code && { let _a2 = rec.cold_callee; crate::service_code::thaw(&mut job.heap.code, _a2) }) {
                continue;
            }
        }
        return false;
    }
    return false;
}

pub fn prepare_loop(cache: &mut LoopCache) {
    cache.active = false;
    cache.native_attempted = false;
    cache.native_page = -1i64;
    if (((cache.scratch).len() as i64) == 0i64) {
        (cache.scratch).append_slice(&(&(EMPTY_LOOP_SCRATCH)[..])[..]);
        return;
    }
    let t: &mut NumericTrace = &mut cache.scratch[(0i64) as usize].trace;
    t.calls = false;
    t.steps = 0i64;
    t.extra = 0i64;
    t.committed = 0i64;
    (t.reads).clear();
    (t.writes).clear();
    (t.cycles).clear();
    (t.code).clear();
    (t.regs).clear();
    (t.data).clear();
    (t.members).clear();
    t.output = -1i64;
    t.append_reg = 0i64;
    t.append_if = -1i64;
    t.output_index = -1i64;
    let r: &mut Recorder = &mut cache.scratch[(0i64) as usize].recorder;
    (r.slots).clear();
    (r.initial).clear();
    (r.stack).clear();
    (r.types).clear();
    (r.arrays).clear();
    r.cold_callee = -1i64;
}

pub fn loop_reg(t: &mut NumericTrace, r: &mut Recorder, n: f64, mut kind: LoopType, mut object: crate::value::Value) -> i64 {
    let mut i: i64 = ((t.regs).len() as i64);
    { let _pv0 = LoopReg { kind: kind, object: object, }; (r.types).push(_pv0) };
    (t.regs).push(n);
    return i;
}

pub fn record_binary(t: &mut NumericTrace, r: &mut Recorder, op: i64, unbox: bool) -> bool {
    if (((r.stack).len() as i64) < 2i64) {
        return false;
    }
    let mut b: i64 = (r.stack).pop_nobc();
    let mut a: i64 = (r.stack).pop_nobc();
    if unbox {
        if (!(loop_number(r.types[(a) as usize].kind)) || !(loop_number(r.types[(b) as usize].kind))) {
            return false;
        }
    } else if ((r.types[(a) as usize].kind != LoopType::Number) || (r.types[(b) as usize].kind != LoopType::Number)) {
        return false;
    }
    let mut flag: bool = false;
    let mut action: LoopOp = match op {
        7i64 | 73i64 => LoopOp::Add,
        8i64 => LoopOp::Sub,
        9i64 => LoopOp::Mul,
        33i64 => LoopOp::Div,
        34i64 => LoopOp::Rem,
        63i64 | 64i64 | 65i64 | 66i64 | 67i64 | 68i64 => LoopOp::Bitwise,
        11i64 | 41i64 => {
            flag = true;
            LoopOp::Eq
        },
        10i64 | 74i64 => {
            flag = true;
            LoopOp::Lt
        },
        38i64 | 75i64 => {
            flag = true;
            LoopOp::Gt
        },
        39i64 | 76i64 => {
            flag = true;
            LoopOp::Le
        },
        40i64 | 77i64 => {
            flag = true;
            LoopOp::Ge
        },
        _ => {
            return false;
        },
    };
    let mut value: f64 = loop_math(action, t.regs[(a) as usize], t.regs[(b) as usize], op);
    let mut reg: i64 = { let _a0 = if flag {
        LoopType::Bool
    } else { LoopType::Number }; let _a1 = crate::value::js_undefined(); loop_reg(t, r, value, _a0, _a1) };
    { let _pv2 = LoopIns { op: action, a: a, b: b, out: reg, bound: op, }; (t.code).push(_pv2) };
    (r.stack).push(reg);
    return true;
}

#[inline(always)]
pub fn loop_number(mut kind: LoopType) -> bool {
    return ((kind == LoopType::Number) || (kind == LoopType::Box));
}

pub fn record_unary(t: &mut NumericTrace, r: &mut Recorder, op: u8) -> bool {
    if ((((r.stack).len() as i64) == 0i64) || (r.types[(bbp_rt::idx_nobc(&(r.stack)[..], ((((r.stack).len() as i64)).wrapping_sub(1i64)) as usize)) as usize].kind != LoopType::Number)) {
        return false;
    }
    let mut action: LoopOp = match op {
        35u8 => LoopOp::Neg,
        113u8 => LoopOp::Inc,
        114u8 => LoopOp::Dec,
        36u8 | 112u8 => {
            return true;
        },
        _ => {
            return false;
        },
    };
    let mut a: i64 = (r.stack).pop_nobc();
    let mut reg: i64 = { let _a0 = loop_math(action, t.regs[(a) as usize], 0.0f64, 0i64); let _a1 = LoopType::Number; let _a2 = crate::value::js_undefined(); loop_reg(t, r, _a0, _a1, _a2) };
    { let _pv3 = LoopIns { op: action, a: a, b: a, out: reg, bound: 0i64, }; (t.code).push(_pv3) };
    (r.stack).push(reg);
    return true;
}

pub fn finish_loop(t: &mut NumericTrace, r: &Recorder, f: &crate::source_vm::Function, lb: i64) -> bool {
    for i in 0u32..(f.locals) {
        let mut dst: i64 = r.initial[(i) as usize];
        let mut src: i64 = r.slots[(i) as usize];
        if (src == dst) {
            continue;
        }
        if (((((dst >= 0i64) && (src >= 0i64)) && (r.types[(src) as usize].kind == LoopType::Constant)) && (r.types[(dst) as usize].kind == LoopType::Constant)) && (r.types[(src) as usize].object == r.types[(dst) as usize].object)) {
            continue;
        }
        if ((src < 0i64) || (r.types[(src) as usize].kind != LoopType::Number)) {
            return false;
        }
        { let _pv0 = LoopWrite { slot: (lb).wrapping_add(((i) as i64)), reg: src, }; (t.writes).push(_pv0) };
        if (dst >= 0i64) {
            if (r.types[(dst) as usize].kind != LoopType::Number) {
                return false;
            }
            { let _pv1 = LoopWrite { slot: (lb).wrapping_add(((i) as i64)), reg: dst, }; (t.cycles).push(_pv1) };
        }
    }
    return true;
}

pub fn loop_backedge(cache: &mut LoopCache, job: &mut crate::source_vm::Job<'_>, lb: i64, f: &crate::source_vm::Function, header: i64, fuel: i64, work: i64, allow_exit: bool) -> (i64, i64) {
    if ((cache.header != header) || (cache.base != lb)) {
        crate::source_vm::invalidate_loops(cache);
        cache.header = header;
        cache.base = lb;
        return (0i64, 0i64);
    }
    if !(cache.visited) {
        cache.visited = true;
        prepare_loop(cache);
        let scratch: &mut LoopScratch = &mut cache.scratch[(0i64) as usize];
        cache.active = record_loop(&mut scratch.trace, &mut scratch.recorder, &*(job), lb, f, header);
        if (((!(cache.active) && allow_exit) && job.inline_calls) && crate::source_vm::unlimited_application(&*(job.heap))) {
            if start_inline(cache, job, lb, f, header) {
                return (0i64, 0i64);
            }
        }
    }
    if !(cache.active) {
        return (0i64, 0i64);
    }
    let trace: &mut NumericTrace = &mut cache.scratch[(0i64) as usize].trace;
    let (mut ran, mut extra) = run_numeric_loop(trace, job, fuel, work);
    if (((allow_exit && cache.native_enabled) && (ran >= 1024i64)) && ((fuel).wrapping_sub(ran) < trace.steps)) {
        for &cell in (trace.data)[..].iter() {
            if (cell.cost != 0i64) {
                return (ran, extra);
            }
        }
        cache.inline_ready = true;
        cache.active = false;
        trace.committed = ran;
    }
    return (ran, extra);
}

pub fn record_loop(t: &mut NumericTrace, r: &mut Recorder, job: &crate::source_vm::Job<'_>, lb: i64, f: &crate::source_vm::Function, header: i64) -> bool {
    
    if ((f.locals > 128u32) || ((lb).wrapping_add(((f.locals) as i64)) > ((job.locals).len() as i64))) {
        return false;
    }
    for i in 0u32..(f.locals) {
        (r.slots).push(-1i64);
        (r.initial).push(-1i64);
    }
    let mut pc: i64 = header;
    while (((t.steps < 128i64) && (pc >= header)) && (pc < (((f.start).wrapping_add(f.count)) as i64))) {
        t.steps = (t.steps).wrapping_add(1i64);
        let mut op: crate::source_vm::Ins = job.heap.code.ins[(pc) as usize];
        pc = (pc).wrapping_add(1i64);
        match op {
            crate::source_vm::Ins::Const { k: c__k, } => {
                struct _Payload { k: u16, }
                let c = _Payload { k: c__k, };
                {
                    let mut reg: i64 = { let _a0 = job.heap.constants[((f.constants).wrapping_add(((c.k) as u32))) as usize]; loop_value(t, r, &*(job.heap), _a0) };
                    if (reg < 0i64) {
                        return false;
                    }
                    (r.stack).push(reg);
                }
            },
            crate::source_vm::Ins::ConstTest { k: c__k, nullish: c__nullish, } => {
                struct _Payload { k: u16, nullish: bool, }
                let c = _Payload { k: c__k, nullish: c__nullish, };
                {
                    let mut reg: i64 = { let _a1 = job.heap.constants[((f.constants).wrapping_add(((c.k) as u32))) as usize]; loop_value(t, r, &*(job.heap), _a1) };
                    if (reg < 0i64) {
                        return false;
                    }
                    (r.stack).push(reg);
                }
            },
            crate::source_vm::Ins::Load { slot: l__slot, } => {
                struct _Payload { slot: u16, }
                let l = _Payload { slot: l__slot, };
                {
                    if (((l.slot) as u32) >= f.locals) {
                        return false;
                    }
                    if (r.slots[(l.slot) as usize] < 0i64) {
                        let mut v: crate::value::Value = job.locals[((lb).wrapping_add(((l.slot) as i64))) as usize];
                        let mut reg: i64 = loop_value(t, r, &*(job.heap), v);
                        if (reg < 0i64) {
                            return false;
                        }
                        { let _pv2 = LoopRead { slot: (lb).wrapping_add(((l.slot) as i64)), reg: reg, original: v, }; (t.reads).push(_pv2) };
                        { let _ix3 = (l.slot) as usize; let _rhs4 = reg; r.slots[_ix3] = _rhs4; }
                        { let _ix5 = (l.slot) as usize; let _rhs6 = reg; r.initial[_ix5] = _rhs6; }
                    }
                    { let _pv7 = r.slots[(l.slot) as usize]; (r.stack).push(_pv7) };
                }
            },
            crate::source_vm::Ins::LoadGetNamed { .. } | crate::source_vm::Ins::LoadGetNamedStore { .. } | crate::source_vm::Ins::LoadJumpUnless { .. } | crate::source_vm::Ins::LoadLoad { .. } | crate::source_vm::Ins::LoadConst { .. } => {
                let (_, _, mut slot_u32) = crate::source_vm::op_parts(op);
                let mut slot: i64 = ((slot_u32) as i64);
                if (slot >= ((f.locals) as i64)) {
                    return false;
                }
                if (r.slots[(slot) as usize] < 0i64) {
                    let mut v: crate::value::Value = job.locals[((lb).wrapping_add(slot)) as usize];
                    let mut reg: i64 = loop_value(t, r, &*(job.heap), v);
                    if (reg < 0i64) {
                        return false;
                    }
                    { let _pv8 = LoopRead { slot: (lb).wrapping_add(slot), reg: reg, original: v, }; (t.reads).push(_pv8) };
                    r.slots[(slot) as usize] = reg;
                    r.initial[(slot) as usize] = reg;
                }
                { let _pv9 = r.slots[(slot) as usize]; (r.stack).push(_pv9) };
            },
            crate::source_vm::Ins::Store { slot: s__slot, } => {
                struct _Payload { slot: u16, }
                let s = _Payload { slot: s__slot, };
                {
                    if ((((s.slot) as u32) >= f.locals) || (((r.stack).len() as i64) == 0i64)) {
                        return false;
                    }
                    { let _ix10 = (s.slot) as usize; let _rhs11 = (r.stack).pop_nobc(); r.slots[_ix10] = _rhs11; }
                }
            },
            crate::source_vm::Ins::Dup | crate::source_vm::Ins::DupGetNamed { .. } | crate::source_vm::Ins::DupGetNamedLoad { .. } | crate::source_vm::Ins::DupStorePop { .. } | crate::source_vm::Ins::DupAnd { .. } | crate::source_vm::Ins::DupOr { .. } | crate::source_vm::Ins::DupPresent { .. } | crate::source_vm::Ins::DupNullish { .. } => {
                if (((r.stack).len() as i64) == 0i64) {
                    return false;
                }
                let mut v: i64 = bbp_rt::idx_nobc(&(r.stack)[..], ((((r.stack).len() as i64)).wrapping_sub(1i64)) as usize);
                (r.stack).push(v);
            },
            crate::source_vm::Ins::Pop => {
                if (((r.stack).len() as i64) == 0i64) {
                    return false;
                }
                (r.stack).pop_nobc();
            },
            crate::source_vm::Ins::Numeric2 => if (((((r.stack).len() as i64) < 2i64) || (r.types[(bbp_rt::idx_nobc(&(r.stack)[..], ((((r.stack).len() as i64)).wrapping_sub(1i64)) as usize)) as usize].kind != LoopType::Number)) || (r.types[(bbp_rt::idx_nobc(&(r.stack)[..], ((((r.stack).len() as i64)).wrapping_sub(2i64)) as usize)) as usize].kind != LoopType::Number)) {
                return false;
            },
            crate::source_vm::Ins::Binary { op: b__op, } => {
                struct _Payload { op: u8, }
                let b = _Payload { op: b__op, };
                if !({ let _a12 = ((b.op) as i64); record_binary(t, r, _a12, false) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::StrictEq | crate::source_vm::Ins::StrictEqJumpUnless { .. } | crate::source_vm::Ins::StrictEqNot | crate::source_vm::Ins::StrictEqNotBranch { .. } => if !(record_binary(t, r, 11i64, false)) {
                return false;
            },
            crate::source_vm::Ins::Unary { op: u__op, } => {
                struct _Payload { op: u8, }
                let u = _Payload { op: u__op, };
                if !({ let _a13 = u.op; record_unary(t, r, _a13) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::Form { op: x__op, } => {
                struct _Payload { op: u16, }
                let x = _Payload { op: x__op, };
                if !({ let _a14 = ((x.op) as i64); record_form(t, r, &*(job.heap), _a14) }) {
                    return false;
                }
            },
            crate::source_vm::Ins::JumpUnless { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    if (((r.stack).len() as i64) == 0i64) {
                        return false;
                    }
                    let mut a: i64 = (r.stack).pop_nobc();
                    if (r.types[(a) as usize].kind != LoopType::Bool) {
                        return false;
                    }
                    let mut yes: bool = (t.regs[(a) as usize] != 0.0f64);
                    { let _pv15 = LoopIns { op: if yes {
                        LoopOp::GuardTrue
                    } else { LoopOp::GuardFalse }, a: a, b: 0i64, out: 0i64, bound: 0i64, }; (t.code).push(_pv15) };
                    if !(yes) {
                        if (((j.to) as i64) < pc) {
                            return false;
                        }
                        pc = ((j.to) as i64);
                    }
                }
            },
            crate::source_vm::Ins::Jump { to: j__to, } => {
                struct _Payload { to: u32, }
                let j = _Payload { to: j__to, };
                {
                    if (((j.to) as i64) == header) {
                        if (((r.stack).len() as i64) != 0i64) {
                            return false;
                        }
                        if !(finish_loop(t, &*(r), f, lb)) {
                            return false;
                        }
                        return true;
                    }
                    if (((j.to) as i64) < pc) {
                        return false;
                    }
                    pc = ((j.to) as i64);
                }
            },
            _ => {
                return false;
            },
        }
    }
    return false;
}

pub fn loop_value(t: &mut NumericTrace, r: &mut Recorder, h: &crate::source_vm::Heap, mut v: crate::value::Value) -> i64 {
    if crate::value::is_number(v) {
        return { let _a0 = crate::value::num(v); let _a1 = LoopType::Number; let _a2 = crate::value::js_undefined(); loop_reg(t, r, _a0, _a1, _a2) };
    }
    if crate::value::is_bool(v) {
        return { let _a3 = if crate::value::flag(v) {
            1.0f64
        } else { 0.0f64 }; let _a4 = LoopType::Bool; let _a5 = crate::value::js_undefined(); loop_reg(t, r, _a3, _a4, _a5) };
    }
    if (!(crate::value::is_object(v)) || (((crate::value::id(v)) as i64) >= ((h.nodes).len() as i64))) {
        return -1i64;
    }
    let row: crate::source_vm::Node = *(&h.nodes[(crate::value::id(v)) as usize]);
    if (((row.kind == 11i8) && crate::value::is_number(row.value)) && (crate::value::num(row.value) == crate::value::num(row.value))) {
        return { let _a6 = crate::value::num(row.value); let _a7 = LoopType::Box; loop_reg(t, r, _a6, _a7, v) };
    }
    if ((row.kind == 6i8) || (row.kind == 7i8)) {
        return { let _a8 = if (row.kind == 7i8) {
            (((row.count / 2u32)) as f64)
        } else { ((row.count) as f64) }; let _a9 = LoopType::Collection; loop_reg(t, r, _a8, _a9, v) };
    }
    return -1i64;
}

pub fn record_form(t: &mut NumericTrace, r: &mut Recorder, h: &crate::source_vm::Heap, op: i64) -> bool {
    if (((r.stack).len() as i64) == 0i64) {
        return false;
    }
    let mut a: i64 = bbp_rt::idx_nobc(&(r.stack)[..], ((((r.stack).len() as i64)).wrapping_sub(1i64)) as usize);
    let mut kind: LoopType = r.types[(a) as usize].kind;
    match op {
        15i64 => {
            if (kind == LoopType::Box) {
                let mut reg: i64 = { let _a0 = t.regs[(a) as usize]; let _a1 = LoopType::Number; let _a2 = crate::value::js_undefined(); loop_reg(t, r, _a0, _a1, _a2) };
                { let _ix3 = ((((r.stack).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs4 = reg; r.stack[_ix3] = _rhs4; }
            }
            return true;
        },
        18i64 => {
            return (kind == LoopType::Bool);
        },
        11i64 => {
            t.extra = (t.extra).wrapping_add(1i64);
            return record_binary(t, r, 11i64, true);
        },
        5i64 | 19i64 => {
            if (kind != LoopType::Collection) {
                return false;
            }
            t.extra = (t.extra).wrapping_add(1i64);
            let mut reg: i64 = { let _a5 = t.regs[(a) as usize]; let _a6 = LoopType::Number; let _a7 = crate::value::js_undefined(); loop_reg(t, r, _a5, _a6, _a7) };
            { let _ix8 = ((((r.stack).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs9 = reg; r.stack[_ix8] = _rhs9; }
            return true;
        },
        27i64 | 7i64 | 72i64 => {
            return { let _a10 = (op != 72i64); record_index(t, r, h, _a10) };
        },
        _ => {
            return false;
        },
    }
}

pub fn record_index(t: &mut NumericTrace, r: &mut Recorder, h: &crate::source_vm::Heap, fallback: bool) -> bool {
    if (((r.stack).len() as i64) < if fallback {
        3i64
    } else { 2i64 }) {
        return false;
    }
    if fallback {
        (r.stack).pop_nobc();
    }
    let mut k: i64 = (r.stack).pop_checked();
    let mut a: i64 = (r.stack).pop_checked();
    if ((r.types[(a) as usize].kind != LoopType::Collection) || !(loop_number(r.types[(k) as usize].kind))) {
        return false;
    }
    let row: crate::source_vm::Node = *(&h.nodes[(crate::value::id(r.types[(a) as usize].object)) as usize]);
    let mut m: bool = (row.kind == 7i8);
    let mut count: u32 = if m {
        (row.count / 2u32)
    } else { row.count };
    let mut n: f64 = t.regs[(k) as usize];
    if ((!(((n >= 0.0f64) && (n < ((count) as f64)))) || (n != crate::gs_std_math::trunc__f64(n))) || (((count) as i64) > (256i64).wrapping_sub(((t.data).len() as i64)))) {
        return false;
    }
    let mut start: i64 = ((t.data).len() as i64);
    for i in 0u32..(count) {
        { let _pv0 = LoopEntry { value: 0.0f64, cost: 0i64, }; (t.data).push(_pv0) };
    }
    for i in 0u32..(count) {
        let mut at: i64 = ((i) as i64);
        if m {
            let mut key: crate::value::Value = { let _a1 = (((row.start).wrapping_add((i).wrapping_mul(2u32))) as i64); crate::source_vm::slot(h, _a1) };
            if ((!(crate::value::is_number(key)) || !(((crate::value::num(key) >= 0.0f64) && (crate::value::num(key) < ((count) as f64))))) || (crate::value::num(key) != crate::gs_std_math::trunc__f64(crate::value::num(key)))) {
                return false;
            }
            at = ((crate::value::num(key)) as i64);
            if (t.data[((start).wrapping_add(at)) as usize].cost != 0i64) {
                return false;
            }
        }
        let mut v: crate::value::Value = { let _a2 = (((row.start).wrapping_add(if m {
            ((i).wrapping_mul(2u32)).wrapping_add(1u32)
        } else { i })) as i64); crate::source_vm::slot(h, _a2) };
        if !(crate::value::is_number(v)) {
            return false;
        }
        { let _ix3 = ((start).wrapping_add(at)) as usize; let _rhs4 = LoopEntry { value: crate::value::num(v), cost: if m {
            (((i).wrapping_add(1u32)) as i64)
        } else { 0i64 }, }; t.data[_ix3] = _rhs4; }
    }
    let mut out: i64 = { let _a5 = t.data[((start).wrapping_add(((n) as i64))) as usize].value; let _a6 = LoopType::Number; let _a7 = crate::value::js_undefined(); loop_reg(t, r, _a5, _a6, _a7) };
    { let _pv8 = LoopIns { op: LoopOp::Index, a: k, b: start, out: out, bound: ((count) as i64), }; (t.code).push(_pv8) };
    (r.stack).push(out);
    return true;
}

