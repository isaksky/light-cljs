// Emitted from crates/big-boy-pants-js/src/jit_calls_plan.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Type {
    Any,
    Literal,
    Number,
    Boolean,
    Constant,
}
unsafe impl bbp_rt::Pod for Type {}
impl bbp_rt::GooseDisplay for Type {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Type::Any => b"Type.Any",
            Type::Literal => b"Type.Literal",
            Type::Number => b"Type.Number",
            Type::Boolean => b"Type.Boolean",
            Type::Constant => b"Type.Constant",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Literal,
    Constant,
    CheckNumber,
    CheckWord,
    CheckObject,
    CheckReference,
    CheckClosure,
    FunctionParent,
    FunctionMember,
    CheckCall,
    Capture,
    Cell,
    Field,
    Dictionary,
    Parent,
    PackedParent,
    DefaultParent,
    Absent,
    Element,
    Indexed,
    Length,
    Identical,
    Nullish,
    Invert,
    Arithmetic,
    Compare,
    IsNumber,
    IsKind,
    CheckKind,
}
unsafe impl bbp_rt::Pod for Action {}
impl bbp_rt::GooseDisplay for Action {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Action::Literal => b"Action.Literal",
            Action::Constant => b"Action.Constant",
            Action::CheckNumber => b"Action.CheckNumber",
            Action::CheckWord => b"Action.CheckWord",
            Action::CheckObject => b"Action.CheckObject",
            Action::CheckReference => b"Action.CheckReference",
            Action::CheckClosure => b"Action.CheckClosure",
            Action::FunctionParent => b"Action.FunctionParent",
            Action::FunctionMember => b"Action.FunctionMember",
            Action::CheckCall => b"Action.CheckCall",
            Action::Capture => b"Action.Capture",
            Action::Cell => b"Action.Cell",
            Action::Field => b"Action.Field",
            Action::Dictionary => b"Action.Dictionary",
            Action::Parent => b"Action.Parent",
            Action::PackedParent => b"Action.PackedParent",
            Action::DefaultParent => b"Action.DefaultParent",
            Action::Absent => b"Action.Absent",
            Action::Element => b"Action.Element",
            Action::Indexed => b"Action.Indexed",
            Action::Length => b"Action.Length",
            Action::Identical => b"Action.Identical",
            Action::Nullish => b"Action.Nullish",
            Action::Invert => b"Action.Invert",
            Action::Arithmetic => b"Action.Arithmetic",
            Action::Compare => b"Action.Compare",
            Action::IsNumber => b"Action.IsNumber",
            Action::IsKind => b"Action.IsKind",
            Action::CheckKind => b"Action.CheckKind",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Trace {
    Whole,
    Inline,
}
unsafe impl bbp_rt::Pod for Trace {}
impl bbp_rt::GooseDisplay for Trace {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Trace::Whole => b"Trace.Whole",
            Trace::Inline => b"Trace.Inline",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct TypeWork {
    pub input: u8,
    pub count: u8,
}
unsafe impl bbp_rt::Pod for TypeWork {}
impl Default for TypeWork {
    fn default() -> Self {
        Self {
            input: 0u8,
            count: 0u8,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Row {
    pub value: crate::value::Value,
    pub kind: Type,
}
unsafe impl bbp_rt::Pod for Row {}
impl Default for Row {
    fn default() -> Self {
        Self {
            value: crate::value::Value::default(),
            kind: Type::Any,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Step {
    pub action: Action,
    pub out: i64,
    pub left: i64,
    pub right: i64,
    pub index: i64,
    pub word: u64,
}
unsafe impl bbp_rt::Pod for Step {}
impl Default for Step {
    fn default() -> Self {
        Self {
            action: Action::Literal,
            out: (((-(1i64))) as i64),
            left: (((-(1i64))) as i64),
            right: (((-(1i64))) as i64),
            index: 0i64,
            word: 0u64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Plan {
    pub types: TypeWork,
    pub variable_work: i64,
    pub rows: bbp_rt::InlineVec<Row, 128>,
    pub code: bbp_rt::InlineVec<Step, 192>,
    pub result: i64,
    pub cost: i64,
    pub work: i64,
    pub calls: i64,
    pub reads: i64,
    pub dense: bool,
    pub required_strings: i64,
    pub cold_callee: i64,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            types: TypeWork { input: 0u8, count: 0u8, },
            variable_work: 0i64,
            rows: bbp_rt::InlineVec::new(),
            code: bbp_rt::InlineVec::new(),
            result: (((-(1i64))) as i64),
            cost: 0i64,
            work: 0i64,
            calls: 0i64,
            reads: 0i64,
            dense: false,
            required_strings: 0i64,
            cold_callee: (((-(1i64))) as i64),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Activation {
    pub callee: i64,
    pub receiver: i64,
    pub row: crate::source_vm::Function,
    pub pc: i64,
    pub base: i64,
    pub operands: i64,
    pub count: i64,
    pub arguments: i64,
}
unsafe impl bbp_rt::Pod for Activation {}
impl Default for Activation {
    fn default() -> Self {
        Self {
            callee: 0i64,
            receiver: 0i64,
            row: crate::source_vm::Function::default(),
            pc: 0i64,
            base: 0i64,
            operands: 0i64,
            count: 0i64,
            arguments: (((-(1i64))) as i64),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct State {
    pub frames: bbp_rt::InlineVec<Activation, 6>,
    pub slots: bbp_rt::InlineVec<i64, 128>,
    pub stack: bbp_rt::InlineVec<i64, 128>,
    pub missing: i64,
}
impl Default for State {
    fn default() -> Self {
        Self {
            frames: bbp_rt::InlineVec::new(),
            slots: bbp_rt::InlineVec::new(),
            stack: bbp_rt::InlineVec::new(),
            missing: (((-(1i64))) as i64),
        }
    }
}

pub const max_rows: i64 = 128i64;
pub const max_steps: i64 = 192i64;
pub const max_args: i64 = 6i64;
pub const max_frames: i64 = 6i64;

pub fn input(plan: &mut Plan, mut value: crate::value::Value) -> i64 {
    let mut n: i64 = ((plan.rows).len() as i64);
    { let _pv0 = Row { value: value, kind: Type::Any, }; (plan.rows).push(_pv0) };
    return n;
}

pub fn literal(plan: &mut Plan, mut value: crate::value::Value) -> i64 {
    bbp_rt::goose_assert((((crate::value::is_number(value) || crate::value::is_undefined(value)) || crate::value::is_null(value)) || crate::value::is_bool(value)), 56);
    return { let _a0 = Type::Literal; let _a1 = Action::Literal; let _a2 = value.word; emit(plan, value, _a0, _a1, -1i64, -1i64, 0i64, _a2) };
}

pub fn emit(plan: &mut Plan, mut value: crate::value::Value, mut kind: Type, mut action: Action, left: i64, right: i64, index: i64, word: u64) -> i64 {
    let mut n: i64 = ((plan.rows).len() as i64);
    { let _pv0 = Row { value: value, kind: kind, }; (plan.rows).push(_pv0) };
    { let _pv1 = Step { action: action, out: n, left: left, right: right, index: index, word: word, }; (plan.code).push(_pv1) };
    return n;
}

pub fn trace(plan: &mut Plan, h: &crate::source_vm::Heap, s: &mut State, mut mode: Trace, exit_pc: i64, exit_steps: i64) -> bool {
    let mut origin: i64 = s.frames[(0i64) as usize].pc;
    let mut crossed: bool = false;
    while ((((plan.cost < 192i64) && ((((plan.rows).len() as i64)).wrapping_add(3i64) < 128i64)) && ((((plan.code).len() as i64)).wrapping_add(4i64) < 192i64)) && (((s.stack).len() as i64) < 128i64)) {
        let mut top: i64 = (((s.frames).len() as i64)).wrapping_sub(1i64);
        let mut frame: Activation = s.frames[(top) as usize];
        let mut f: crate::source_vm::Function = frame.row;
        let mut pc: i64 = frame.pc;
        if ((pc < ((f.start) as i64)) || (pc >= (((f.start).wrapping_add(f.count)) as i64))) {
            return false;
        }
        let (mut op_code, mut direct_eval, mut a) = crate::source_vm::op_parts(h.code.ins[(pc) as usize]);
        if (crate::source_vm::op_depth(&h.code, pc) != (((s.stack).len() as i64)).wrapping_sub(frame.operands)) {
            return false;
        }
        let mut root: bool = ((mode != Trace::Whole) && (top == 0i64));
        if (root && (((pc == exit_pc) && ((exit_steps < 0i64) || (plan.cost == exit_steps))) || (crossed && (pc >= origin)))) {
            return true;
        }
        s.frames[(top) as usize].pc = (s.frames[(top) as usize].pc).wrapping_add(1i64);
        plan.cost = (plan.cost).wrapping_add(1i64);
        match op_code {
            1u8 => {
                let mut at: u32 = (f.constants).wrapping_add(a);
                let mut v: crate::value::Value = h.constants[(at) as usize];
                if (((crate::value::is_undefined(v) || crate::value::is_null(v)) || crate::value::is_bool(v)) || crate::value::is_number(v)) {
                    { let _pv0 = literal(plan, v); (s.stack).push(_pv0) };
                } else if ((crate::value::is_string(v) || crate::value::is_symbol(v)) || crate::value::is_bigint(v)) {
                    { let _pv1 = { let _a2 = Type::Constant; let _a3 = Action::Constant; emit(plan, v, _a2, _a3, -1i64, -1i64, ((at) as i64), 0u64) }; (s.stack).push(_pv1) };
                } else {
                    return false;
                }
            },
            2u8 => {
                { let _pv4 = s.missing; (s.stack).push(_pv4) };
            },
            106u8 | 107u8 => {
                if (((((h.shape_sites_cache).len() as i64) != 4096i64) || (((h.dictionary_sites).len() as i64) != 4096i64)) || (h.global != crate::value::object(crate::realm::global_row()))) {
                    return false;
                }
                let name: &[u8] = { let _a5 = h.constants[((f.constants).wrapping_add(a)) as usize]; narrow(h, _a5) };
                if (&(name)[..] == &(b"undefined" as &[u8])[..]) {
                    { let _pv6 = s.missing; (s.stack).push(_pv6) };
                } else if (&(name)[..] == &(b"NaN" as &[u8])[..]) {
                    { let _pv7 = { let _a8 = crate::value::number(f64::NAN); literal(plan, _a8) }; (s.stack).push(_pv7) };
                } else if (&(name)[..] == &(b"Infinity" as &[u8])[..]) {
                    { let _pv9 = { let _a10 = crate::value::number(f64::INFINITY); literal(plan, _a10) }; (s.stack).push(_pv9) };
                } else {
                    return stop_before(plan, s, root);
                }
            },
            45u8 => {
                { let _pv11 = frame.callee; (s.stack).push(_pv11) };
            },
            145u8 => {
                { let _pv12 = frame.receiver; (s.stack).push(_pv12) };
            },
            101u8 => {
                if ((!(f.strict) || (pc != ((f.start) as i64))) || ((pc).wrapping_add(1i64) >= (((f.start).wrapping_add(f.count)) as i64))) {
                    return false;
                }
                let (mut next_code, _, mut next_arg) = crate::source_vm::op_parts(h.code.ins[((pc).wrapping_add(1i64)) as usize]);
                if (next_code != 4u8) {
                    return false;
                }
                s.frames[(top) as usize].arguments = ((next_arg) as i64);
                if root {
                    { let _ix13 = (next_arg) as usize; let _rhs14 = { let _a15 = crate::value::js_hole(); let _a16 = Type::Literal; let _a17 = Action::Literal; let _a18 = crate::value::js_hole().word; emit(plan, _a15, _a16, _a17, -1i64, -1i64, 0i64, _a18) }; s.slots[_ix13] = _rhs14; }
                }
                s.frames[(top) as usize].pc = (s.frames[(top) as usize].pc).wrapping_add(1i64);
                plan.cost = (plan.cost).wrapping_add(1i64);
            },
            3u8 => {
                if (root && ((frame.arguments == ((a) as i64)) || crate::value::is_hole(plan.rows[(s.slots[(a) as usize]) as usize].value))) {
                    return false;
                }
                if (frame.arguments == ((a) as i64)) {
                    if ((pc).wrapping_add(1i64) >= (((f.start).wrapping_add(f.count)) as i64)) {
                        return false;
                    }
                    let (mut next_code, _, mut next_arg) = crate::source_vm::op_parts(h.code.ins[((pc).wrapping_add(1i64)) as usize]);
                    if ((next_code != 79u8) || (&({ let _a19 = h.constants[((f.constants).wrapping_add(next_arg)) as usize]; narrow(h, _a19) })[..] != &(b"length" as &[u8])[..])) {
                        return false;
                    }
                    plan.work = (plan.work).wrapping_add(6i64);
                    { let _pv20 = { let _a21 = crate::value::number(((frame.count) as f64)); literal(plan, _a21) }; (s.stack).push(_pv20) };
                    s.frames[(top) as usize].pc = (s.frames[(top) as usize].pc).wrapping_add(1i64);
                    plan.cost = (plan.cost).wrapping_add(1i64);
                } else {
                    { let _pv22 = s.slots[((frame.base).wrapping_add(((a) as i64))) as usize]; (s.stack).push(_pv22) };
                }
            },
            4u8 => {
                if (frame.arguments == ((a) as i64)) {
                    return false;
                }
                { let _ix23 = ((frame.base).wrapping_add(((a) as i64))) as usize; let _rhs24 = (s.stack).pop_checked(); s.slots[_ix23] = _rhs24; }
            },
            78u8 => {
                if ((pc).wrapping_add(2i64) >= (((f.start).wrapping_add(f.count)) as i64)) {
                    return false;
                }
                let (mut next_code, _, mut next_arg) = crate::source_vm::op_parts(h.code.ins[((pc).wrapping_add(1i64)) as usize]);
                if ((next_code != 1u8) || ({ let _a25 = (pc).wrapping_add(2i64); crate::source_vm::op_code(&h.code, _a25) } != 11i64)) {
                    return false;
                }
                let mut n: i64 = { let _a26 = (s.stack).pop_checked(); let _a27 = h.constants[((f.constants).wrapping_add(next_arg)) as usize]; let _a28 = s.missing; type_test(plan, h, _a26, _a27, _a28) };
                if (n < 0i64) {
                    return false;
                }
                (s.stack).push(n);
                s.frames[(top) as usize].pc = (s.frames[(top) as usize].pc).wrapping_add(2i64);
                plan.cost = (plan.cost).wrapping_add(2i64);
            },
            5u8 => {
                (s.stack).pop_checked();
            },
            6u8 => {
                let mut last: i64 = s.stack[((((s.stack).len() as i64)).wrapping_sub(1i64)) as usize];
                (s.stack).push(last);
            },
            46u8 => {
                let n: crate::source_vm::Node = *({ let _a29 = ((crate::value::id(plan.rows[(frame.callee) as usize].value)) as i64); crate::source_vm::node(h, _a29) });
                if (a >= n.count) {
                    return false;
                }
                let mut v: crate::value::Value = { let _a30 = (((n.start).wrapping_add(a)) as i64); crate::source_vm::slot(h, _a30) };
                if (crate::value::is_hole(v) || crate::value::is_accessor(v)) {
                    return false;
                }
                { let _pv31 = { let _a32 = Type::Any; let _a33 = Action::Capture; let _a34 = frame.callee; emit(plan, v, _a32, _a33, _a34, -1i64, ((a) as i64), 0u64) }; (s.stack).push(_pv31) };
            },
            49u8 => {
                let mut x: i64 = (s.stack).pop_checked();
                let mut binding: crate::value::Value = plan.rows[(x) as usize].value;
                if (!(crate::value::is_object(binding)) || (((crate::value::id(binding)) as i64) >= ((h.nodes).len() as i64))) {
                    return false;
                }
                let cell: crate::source_vm::Node = *({ let _a35 = ((crate::value::id(binding)) as i64); crate::source_vm::node(h, _a35) });
                if ((((cell.kind != 3i8) || !(crate::source_vm::initialized(&cell))) || crate::value::is_hole(cell.value)) || crate::value::is_accessor(cell.value)) {
                    return false;
                }
                { let _pv36 = { let _a37 = cell.value; let _a38 = Type::Any; let _a39 = Action::Cell; emit(plan, _a37, _a38, _a39, x, -1i64, 0i64, 0u64) }; (s.stack).push(_pv36) };
            },
            79u8 | 90u8 => {
                let mut name: crate::value::Value = crate::value::js_undefined();
                let mut index: i64 = -1i64;
                if (op_code == 79u8) {
                    name = h.constants[((f.constants).wrapping_add(a)) as usize];
                } else {
                    let mut slot: i64 = (s.stack).pop_checked();
                    let mut key: Row = plan.rows[(slot) as usize];
                    if crate::value::is_number(key.value) {
                        if (root && (key.kind != Type::Literal)) {
                            index = slot;
                        } else if (key.kind != Type::Literal) {
                            { let _pv40 = Step { action: Action::CheckWord, out: -1i64, left: slot, right: -1i64, index: 0i64, word: key.value.word, }; (plan.code).push(_pv40) };
                        }
                    } else if ((key.kind != Type::Constant) || !(crate::value::is_string(key.value))) {
                        return false;
                    }
                    name = key.value;
                }
                let mut object: i64 = (s.stack).pop_checked();
                if (index >= 0i64) {
                    let mut v: crate::value::Value = plan.rows[(object) as usize].value;
                    let mut offset: i64 = crate::source_vm::number_index(name);
                    if (((!(crate::value::is_object(v)) || (((crate::value::id(v)) as i64) >= ((h.nodes).len() as i64))) || (offset < 0i64)) || (offset > 2147483647i64)) {
                        return false;
                    }
                    let mut value: crate::value::Value = element(h, v, offset);
                    if (crate::value::is_hole(value) || crate::value::is_accessor(value)) {
                        return false;
                    }
                    plan.reads = (plan.reads).wrapping_add(1i64);
                    plan.dense = true;
                    { let _pv41 = { let _a42 = Type::Any; let _a43 = Action::Indexed; emit(plan, value, _a42, _a43, object, index, 0i64, 0u64) }; (s.stack).push(_pv41) };
                    continue;
                }
                let mut constant: i64 = if ((mode != Trace::Whole) && (op_code == 79u8)) {
                    (((f.constants).wrapping_add(a)) as i64)
                } else { -1i64 };
                let mut id: i64 = field(plan, h, object, name, constant);
                if (id < 0i64) {
                    return false;
                }
                (s.stack).push(id);
            },
            113u8 | 114u8 => {
                if !(root) {
                    return false;
                }
                let mut x: i64 = (s.stack).pop_checked();
                let mut one: i64 = { let _a44 = crate::value::number(1.0f64); literal(plan, _a44) };
                let mut z: i64 = { let _a45 = if (op_code == 113u8) {
                    7u8
                } else { 8u8 }; binary_step(plan, h, _a45, x, one) };
                if (z < 0i64) {
                    return false;
                }
                (s.stack).push(z);
            },
            37u8 => if (!({ let _a46 = s.stack[((((s.stack).len() as i64)).wrapping_sub(1i64)) as usize]; numeric(plan, _a46) }) || !({ let _a47 = s.stack[((((s.stack).len() as i64)).wrapping_sub(2i64)) as usize]; numeric(plan, _a47) })) {
                return false;
            },
            36u8 | 112u8 => if !({ let _a48 = s.stack[((((s.stack).len() as i64)).wrapping_sub(1i64)) as usize]; numeric(plan, _a48) }) {
                return false;
            },
            73u8 | 7u8 | 8u8 | 9u8 | 33u8 | 11u8 | 41u8 | 10u8 | 39u8 | 38u8 | 40u8 | 74u8 | 76u8 | 75u8 | 77u8 => {
                let mut y: i64 = (s.stack).pop_checked();
                let mut x: i64 = (s.stack).pop_checked();
                let mut z: i64 = binary_step(plan, h, op_code, x, y);
                if (z < 0i64) {
                    return false;
                }
                (s.stack).push(z);
            },
            12u8 => {
                let mut i: i64 = (s.stack).pop_checked();
                let mut v: crate::value::Value = crate::value::boolean(!({ let _a49 = plan.rows[(i) as usize].value; crate::source_vm::truthy(h, _a49) }));
                if (plan.rows[(i) as usize].kind == Type::Boolean) {
                    { let _pv50 = { let _a51 = Type::Boolean; let _a52 = Action::Invert; emit(plan, v, _a51, _a52, i, -1i64, 0i64, 0u64) }; (s.stack).push(_pv50) };
                } else {
                    if !(guard_truth(plan, i)) {
                        return false;
                    }
                    { let _pv53 = literal(plan, v); (s.stack).push(_pv53) };
                }
            },
            14u8 => {
                let mut i: i64 = (s.stack).pop_checked();
                if !(guard_truth(plan, i)) {
                    return false;
                }
                if !({ let _a54 = plan.rows[(i) as usize].value; crate::source_vm::truthy(h, _a54) }) {
                    if (((a) as i64) <= pc) {
                        return false;
                    }
                    s.frames[(top) as usize].pc = ((a) as i64);
                }
            },
            13u8 => {
                if (((a) as i64) <= pc) {
                    if ((!(root) || crossed) || (((a) as i64) >= origin)) {
                        return stop_before(plan, s, root);
                    }
                    crossed = true;
                }
                s.frames[(top) as usize].pc = ((a) as i64);
            },
            44u8 | 83u8 => {
                if (direct_eval || (a > 6u32)) {
                    return stop_before(plan, s, root);
                }
                let mut first: i64 = (((s.stack).len() as i64)).wrapping_sub(((a) as i64));
                let mut method: bool = (op_code == 83u8);
                let mut base: i64 = (first).wrapping_sub(if method {
                    2i64
                } else { 1i64 });
                if (base < frame.operands) {
                    return false;
                }
                let mut target_row: i64 = s.stack[((first).wrapping_sub(1i64)) as usize];
                let mut this_row: i64 = if method {
                    s.stack[(base) as usize]
                } else { s.missing };
                let mut target_value: crate::value::Value = plan.rows[(target_row) as usize].value;
                if ((((method && crate::value::is_object(target_value)) && (((crate::value::id(target_value)) as i64) < ((h.nodes).len() as i64))) && ({ let _a55 = ((crate::value::id(target_value)) as i64); crate::source_vm::node(h, _a55) }.kind == 4i8)) && ({ let _a56 = ((crate::value::id(target_value)) as i64); crate::realm::builtin_of(h, _a56) } == crate::realm::Builtin::FunctionPrototypeCall)) {
                    let mut recv: i64 = if (a == 0u32) {
                        s.missing
                    } else { s.stack[(first) as usize] };
                    let _arg_start = if (a == 0u32) { first } else { (first).wrapping_add(1i64) } as usize;
                    let _args = bbp_rt::SmallSlice::<_, 8>::from_slice(&(s.stack)[_arg_start..]);
                    if !(push_frame(plan, s, h, this_row, recv, &_args[..], base)) {
                        return stop_before(plan, s, root);
                    }
                    { let _pv57 = Step { action: Action::CheckCall, out: -1i64, left: target_row, right: -1i64, index: 0i64, word: 0u64, }; (plan.code).push(_pv57) };
                } else {
                    let _args = bbp_rt::SmallSlice::<_, 8>::from_slice(&(s.stack)[(first) as usize..]);
                    if !(push_frame(plan, s, h, target_row, this_row, &_args[..], base)) {
                        return stop_before(plan, s, root);
                    }
                }
                (s.stack).truncate_checked((base) as usize);
            },
            15u8 => {
                if root {
                    return stop_before(plan, s, root);
                }
                if (((s.stack).len() as i64) != (frame.operands).wrapping_add(1i64)) {
                    return false;
                }
                if (top == 0i64) {
                    plan.result = (s.stack).pop_checked();
                    return true;
                }
                { let _rn58 = (frame.base) as usize; (s.slots).truncate_checked(_rn58) };
                (s.frames).pop_nobc();
            },
            _ => {
                return stop_before(plan, s, root);
            },
        }
    }
    return false;
}

pub fn narrow<'a>(h: &'a crate::source_vm::Heap, mut v: crate::value::Value) -> &'a [u8] {
    if crate::value::is_string(v) {
        let mut text: crate::source_vm::Str = { let _a0 = ((crate::value::sid(v)) as i64); crate::source_vm::header(h, _a0) };
        if !(text.wide) {
            return crate::source_vm::narrow_run(h, text);
        }
    }
    return b"" as &[u8];
}

pub fn stop_before(plan: &mut Plan, s: &mut State, root: bool) -> bool {
    if !(root) {
        return false;
    }
    s.frames[(0i64) as usize].pc = (s.frames[(0i64) as usize].pc).wrapping_sub(1i64);
    plan.cost = (plan.cost).wrapping_sub(1i64);
    return true;
}

pub fn type_test(plan: &mut Plan, h: &crate::source_vm::Heap, x: i64, mut name: crate::value::Value, inputs: i64) -> i64 {
    if !(crate::value::is_string(name)) {
        return -1i64;
    }
    let mut v: crate::value::Value = plan.rows[(x) as usize].value;
    if (((x >= 2i64) && (x < inputs)) && ((plan.types.count == 0u8) || (((plan.types.input) as i64) == x))) {
        let mut extra: i64 = spelling_work(h, v);
        if (extra < 0i64) {
            return -1i64;
        }
        let mut result: i64 = primitive_test(plan, h, x, name);
        if (result >= 0i64) {
            if (plan.types.count == 0u8) {
                for &spelling in (crate::realm::TYPE_NAMES)[..].iter() {
                    let mut k: crate::value::Value = crate::source_vm::find_key(h, &(spelling.text)[..]);
                    if !(crate::value::is_string(k)) {
                        return -1i64;
                    }
                    plan.required_strings = crate::gs_std_std::max__i64(plan.required_strings, (((crate::value::sid(k)) as i64)).wrapping_add(1i64));
                }
                plan.types.input = ((x) as u8);
            }
            plan.types.count = (plan.types.count).wrapping_add(1u8);
            plan.variable_work = (plan.variable_work).wrapping_add(extra);
            plan.work = (plan.work).wrapping_add(((extra).wrapping_add(1i64)).wrapping_add(crate::source_vm::str_len(h, name)));
            return result;
        }
    }
    if crate::value::is_number(v) {
        if !(numeric(plan, x)) {
            return -1i64;
        }
    } else if crate::value::is_object(v) {
        let mut kind: i8 = { let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a0) }.kind;
        if (kind == 24i8) {
            return -1i64;
        }
        { let _pv1 = Step { action: Action::CheckReference, out: -1i64, left: x, right: -1i64, index: ((kind) as i64), word: 0u64, }; (plan.code).push(_pv1) };
    } else {
        if (crate::value::is_hole(v) || crate::value::is_accessor(v)) {
            return -1i64;
        }
        { let _pv2 = Step { action: Action::CheckKind, out: -1i64, left: x, right: -1i64, index: (((v.word).wrapping_shr((32i64) as u32)) as i64), word: 0u64, }; (plan.code).push(_pv2) };
    }
    let actual: &[u8] = crate::realm::type_spelling(h, v);
    let mut key: crate::value::Value = crate::source_vm::find_key(h, actual);
    if !(crate::value::is_string(key)) {
        return -1i64;
    }
    plan.required_strings = crate::gs_std_std::max__i64(plan.required_strings, (((crate::value::sid(key)) as i64)).wrapping_add(1i64));
    plan.work = (plan.work).wrapping_add((((2i64).wrapping_mul(((actual).len() as i64))).wrapping_add(1i64)).wrapping_add(crate::source_vm::str_len(h, name)));
    return { let _a3 = crate::value::boolean((&(actual)[..] == &(narrow(h, name))[..])); literal(plan, _a3) };
}

pub fn spelling_work(h: &crate::source_vm::Heap, mut v: crate::value::Value) -> i64 {
    if ((crate::value::is_hole(v) || crate::value::is_accessor(v)) || (crate::value::is_object(v) && ((((crate::value::id(v)) as i64) >= ((h.nodes).len() as i64)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a0) }.kind == 24i8)))) {
        return -1i64;
    }
    return (2i64).wrapping_mul(((crate::realm::type_spelling(h, v)).len() as i64));
}

pub fn primitive_test(plan: &mut Plan, h: &crate::source_vm::Heap, x: i64, mut name: crate::value::Value) -> i64 {
    let key: &[u8] = narrow(h, name);
    let mut v: crate::value::Value = plan.rows[(x) as usize].value;
    if (&(key)[..] == &(b"number" as &[u8])[..]) {
        return { let _a0 = crate::value::boolean(crate::value::is_number(v)); let _a1 = Type::Boolean; let _a2 = Action::IsNumber; emit(plan, _a0, _a1, _a2, x, -1i64, 0i64, 0u64) };
    }
    let mut kind: i64 = -1i64;
    if (&(key)[..] == &(b"string" as &[u8])[..]) {
        kind = 4293918727i64;
    } else if (&(key)[..] == &(b"boolean" as &[u8])[..]) {
        kind = 4293918725i64;
    } else if (&(key)[..] == &(b"undefined" as &[u8])[..]) {
        kind = 4293918723i64;
    } else if (&(key)[..] == &(b"symbol" as &[u8])[..]) {
        kind = 4293918729i64;
    } else if (&(key)[..] == &(b"bigint" as &[u8])[..]) {
        kind = 4293918730i64;
    } else {
        return -1i64;
    }
    return { let _a3 = crate::value::boolean(((v.word).wrapping_shr((32i64) as u32) == ((kind) as u64))); let _a4 = Type::Boolean; let _a5 = Action::IsKind; emit(plan, _a3, _a4, _a5, x, -1i64, kind, 0u64) };
}

pub fn numeric(plan: &mut Plan, i: i64) -> bool {
    if !(crate::value::is_number(plan.rows[(i) as usize].value)) {
        return false;
    }
    if (plan.rows[(i) as usize].kind == Type::Any) {
        { let _pv0 = Step { action: Action::CheckNumber, out: -1i64, left: i, right: -1i64, index: 0i64, word: 0u64, }; (plan.code).push(_pv0) };
        { let _ix1 = (i) as usize; let _rhs2 = Type::Number; plan.rows[_ix1].kind = _rhs2; }
    }
    return true;
}

pub fn element(h: &crate::source_vm::Heap, mut array: crate::value::Value, index: i64) -> crate::value::Value {
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(array)) as i64); crate::source_vm::node(h, _a0) });
    if (((crate::source_vm::extended(&n) || crate::source_vm::non_extensible(&n)) || (n.function != 0u32)) || !(crate::source_vm::implicit_parent(&n))) {
        return crate::value::js_hole();
    }
    return crate::compiler_intrinsics::dense_slot(h, array, index);
}

pub fn field(plan: &mut Plan, h: &crate::source_vm::Heap, source_row: i64, mut name: crate::value::Value, constant: i64) -> i64 {
    let mut a: i64 = source_row;
    let mut receiver: crate::value::Value = plan.rows[(a) as usize].value;
    if (!(crate::value::is_object(receiver)) || (((crate::value::id(receiver)) as i64) >= ((h.nodes).len() as i64))) {
        return -1i64;
    }
    if ({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(h, _a0) }.kind == 1i8) {
        if (&(narrow(h, name))[..] == &(b"length" as &[u8])[..]) {
            plan.reads = (plan.reads).wrapping_add(1i64);
            plan.work = (plan.work).wrapping_add(6i64);
            return { let _a1 = crate::value::number((({ let _a2 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(h, _a2) }.length) as f64)); let _a3 = Type::Number; let _a4 = Action::Length; emit(plan, _a1, _a3, _a4, a, -1i64, 0i64, 0u64) };
        }
        let mut offset: i64 = crate::source_vm::number_index(name);
        if ((offset < 0i64) || (offset >= 4096i64)) {
            return -1i64;
        }
        let mut v: crate::value::Value = element(h, receiver, offset);
        if (crate::value::is_accessor(v) || crate::value::is_hole(v)) {
            return -1i64;
        }
        plan.dense = true;
        plan.reads = (plan.reads).wrapping_add(1i64);
        return { let _a5 = Type::Any; let _a6 = Action::Element; emit(plan, v, _a5, _a6, a, -1i64, offset, 0u64) };
    }
    if ((((h.shape_sites_cache).len() as i64) != 4096i64) || (((h.dictionary_sites).len() as i64) != 4096i64)) {
        return -1i64;
    }
    let mut key: crate::value::Value = crate::numeric_calls::trace_key(h, name);
    if !(crate::value::is_string(key)) {
        return -1i64;
    }
    if (({ let _a7 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(h, _a7) }.kind == 2i8) && (&(narrow(h, key))[..] == &(b"call" as &[u8])[..])) {
        return call_member(plan, h, source_row, key);
    }
    for _ in 0i64..(3i64) {
        let mut object: crate::value::Value = plan.rows[(a) as usize].value;
        if (!(crate::value::is_object(object)) || (((crate::value::id(object)) as i64) >= ((h.nodes).len() as i64))) {
            return -1i64;
        }
        let n: crate::source_vm::Node = *({ let _a8 = ((crate::value::id(object)) as i64); crate::source_vm::node(h, _a8) });
        if ((n.kind != 0i8) || (crate::source_vm::run_count(&n) != 0u32)) {
            return -1i64;
        }
        if crate::source_vm::initialized(&n) {
            if ((constant < 0i64) || (h.constants[(constant) as usize] != key)) {
                return -1i64;
            }
            let mut pos: i64 = crate::gs_std_std::min__i64(((crate::source_vm::key_count(&n)) as i64), 4096i64);
            while (pos > 0i64) {
                pos = (pos).wrapping_sub(1i64);
                let mut entry: crate::source_vm::Property = { let _a9 = ((crate::value::id(object)) as i64); crate::source_vm::dict_at(h, _a9, pos) };
                if (entry.key != key) {
                    continue;
                }
                if (crate::value::is_hole(entry.value) || crate::value::is_accessor(entry.value)) {
                    return -1i64;
                }
                plan.reads = (plan.reads).wrapping_add(1i64);
                return { let _a10 = entry.value; let _a11 = Type::Any; let _a12 = Action::Dictionary; emit(plan, _a10, _a11, _a12, a, constant, pos, 0u64) };
            }
            return -1i64;
        }
        let mut shape: u32 = crate::source_vm::shape_id(&n);
        for _ in 0i64..(128i64) {
            if (shape == 0u32) {
                break;
            }
            let entry: crate::source_vm::Shape = *(crate::source_vm::shape_row(h, ((shape) as i64)));
            if (entry.key == key) {
                let mut pos: u32 = (entry.count).wrapping_sub(1u32);
                let mut v: crate::value::Value = crate::source_vm::shaped_value(h, &n, ((pos) as i64));
                if (crate::value::is_hole(v) || crate::value::is_accessor(v)) {
                    return -1i64;
                }
                plan.reads = (plan.reads).wrapping_add(1i64);
                return { let _a13 = Type::Any; let _a14 = Action::Field; let _a15 = ((crate::source_vm::shape_id(&n)) as i64); emit(plan, v, _a13, _a14, a, ((pos) as i64), _a15, 0u64) };
            }
            shape = entry.parent;
        }
        if ((shape != 0u32) || (crate::source_vm::indirect_parent(&n) && !(crate::source_vm::packed_pair(&n)))) {
            return -1i64;
        }
        if crate::value::is_null(crate::source_vm::proto(&n, &(h.extras)[..])) {
            plan.reads = (plan.reads).wrapping_add(1i64);
            return { let _a16 = crate::value::js_undefined(); let _a17 = Type::Literal; let _a18 = Action::Absent; let _a19 = ((crate::source_vm::shape_id(&n)) as i64); emit(plan, _a16, _a17, _a18, a, -1i64, _a19, 0u64) };
        }
        let mut parent: crate::value::Value = { let _a20 = ((crate::value::id(object)) as i64); crate::realm::prototype(h, _a20) };
        if !(crate::value::is_object(parent)) {
            return -1i64;
        }
        let mut action: Action = if crate::source_vm::implicit_parent(&n) {
            Action::DefaultParent
        } else if crate::source_vm::packed_pair(&n) {
            Action::PackedParent
        } else { Action::Parent };
        a = { let _a21 = Type::Any; let _a22 = ((crate::source_vm::shape_id(&n)) as i64); emit(plan, parent, _a21, action, a, -1i64, _a22, 0u64) };
    }
    return -1i64;
}

pub fn call_member(plan: &mut Plan, h: &crate::source_vm::Heap, a: i64, mut key: crate::value::Value) -> i64 {
    let mut id: u32 = crate::value::id(plan.rows[(a) as usize].value);
    let n: crate::source_vm::Node = *(crate::source_vm::node(h, ((id) as i64)));
    if (((crate::source_vm::extended(&n) || crate::source_vm::initialized(&n)) || !(crate::source_vm::implicit_parent(&n))) || (crate::realm::prototype(h, ((id) as i64)) != crate::value::object(crate::realm::function_prototype_row()))) {
        return -1i64;
    }
    let mut shape: u32 = crate::source_vm::shape_id(&n);
    while (shape != 0u32) {
        let prop: crate::source_vm::Shape = *(crate::source_vm::shape_row(h, ((shape) as i64)));
        if (prop.key == key) {
            return -1i64;
        }
        shape = prop.parent;
    }
    let mut fn_proto: crate::value::Value = crate::value::object(crate::realm::function_prototype_row());
    let parent: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(fn_proto)) as i64); crate::source_vm::node(h, _a0) });
    if (crate::source_vm::initialized(&parent) || (parent.kind != 4i8)) {
        return -1i64;
    }
    shape = crate::source_vm::shape_id(&parent);
    while (shape != 0u32) {
        let prop: crate::source_vm::Shape = *(crate::source_vm::shape_row(h, ((shape) as i64)));
        if (prop.key == key) {
            let mut pos: u32 = (prop.count).wrapping_sub(1u32);
            let mut v: crate::value::Value = crate::source_vm::shaped_value(h, &parent, ((pos) as i64));
            if (crate::value::is_accessor(v) || crate::value::is_hole(v)) {
                return -1i64;
            }
            if crate::source_vm::lazy_function(h, ((id) as i64)) {
                plan.work = (plan.work).wrapping_add(4i64);
            }
            let mut p: i64 = { let _a1 = Type::Any; let _a2 = Action::FunctionParent; let _a3 = ((n.function) as i64); let _a4 = ((crate::source_vm::shape_id(&n)) as i64); emit(plan, fn_proto, _a1, _a2, a, _a3, _a4, 0u64) };
            plan.reads = (plan.reads).wrapping_add(1i64);
            return { let _a5 = Type::Any; let _a6 = Action::FunctionMember; let _a7 = ((crate::source_vm::shape_id(&parent)) as i64); emit(plan, v, _a5, _a6, p, ((pos) as i64), _a7, 0u64) };
        }
        shape = prop.parent;
    }
    return -1i64;
}

pub fn binary_step(plan: &mut Plan, h: &crate::source_vm::Heap, code: u8, x: i64, y: i64) -> i64 {
    let mut a: Row = plan.rows[(x) as usize];
    let mut b: Row = plan.rows[(y) as usize];
    if ((code == 11u8) || (code == 41u8)) {
        let mut i: i64 = if (a.kind == Type::Literal) {
            x
        } else { y };
        let mut j: i64 = if (i == x) {
            y
        } else { x };
        let mut marker: Row = bbp_rt::idx_nobc(&(plan.rows)[..], (i) as usize);
        let mut v: crate::value::Value = plan.rows[(j) as usize].value;
        if (marker.kind == Type::Literal) {
            if ((code == 41u8) && (crate::value::is_undefined(marker.value) || crate::value::is_null(marker.value))) {
                return { let _a0 = crate::value::boolean((crate::value::is_undefined(v) || crate::value::is_null(v))); let _a1 = Type::Boolean; let _a2 = Action::Nullish; emit(plan, _a0, _a1, _a2, j, -1i64, 0i64, 0u64) };
            }
            if ((code == 11u8) && ((crate::value::is_bool(marker.value) || crate::value::is_null(marker.value)) || crate::value::is_undefined(marker.value))) {
                return { let _a3 = crate::value::boolean((marker.value == v)); let _a4 = Type::Boolean; let _a5 = Action::Identical; emit(plan, _a3, _a4, _a5, x, y, 0i64, 0u64) };
            }
        }
        if ((code == 11u8) && (crate::value::is_object(a.value) || crate::value::is_object(b.value))) {
            for &obj in ([x, y])[..].iter() {
                let mut v: crate::value::Value = plan.rows[(obj) as usize].value;
                if !(crate::value::is_object(v)) {
                    continue;
                }
                if (((crate::value::id(v)) as i64) >= ((h.nodes).len() as i64)) {
                    return -1i64;
                }
                let mut kind: i8 = { let _a6 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a6) }.kind;
                if (kind == 10i8) {
                    continue;
                }
                { let _pv7 = Step { action: Action::CheckReference, out: -1i64, left: obj, right: -1i64, index: ((kind) as i64), word: 0u64, }; (plan.code).push(_pv7) };
                return { let _a8 = crate::value::boolean((a.value == b.value)); let _a9 = Type::Boolean; let _a10 = Action::Identical; emit(plan, _a8, _a9, _a10, x, y, 0i64, 0u64) };
            }
            return -1i64;
        }
        if ((a.kind == Type::Boolean) && (b.kind == Type::Boolean)) {
            return { let _a11 = crate::value::boolean((a.value == b.value)); let _a12 = Type::Boolean; let _a13 = Action::Identical; emit(plan, _a11, _a12, _a13, x, y, 0i64, 0u64) };
        }
    }
    if (!(numeric(plan, x)) || !(numeric(plan, y))) {
        return -1i64;
    }
    let mut l: f64 = crate::value::num(a.value);
    let mut r: f64 = crate::value::num(b.value);
    if (((((code == 7u8) || (code == 73u8)) || (code == 8u8)) || (code == 9u8)) || (code == 33u8)) {
        let mut n: f64 = match code {
            7u8 | 73u8 => (l + r),
            8u8 => (l - r),
            9u8 => (l * r),
            _ => (l / r),
        };
        return { let _a14 = crate::value::number(n); let _a15 = Type::Number; let _a16 = Action::Arithmetic; emit(plan, _a14, _a15, _a16, x, y, ((code) as i64), 0u64) };
    }
    let mut hit: bool = match code {
        11u8 | 41u8 => (l == r),
        74u8 | 10u8 => (l < r),
        76u8 | 39u8 => (l <= r),
        75u8 | 38u8 => (l > r),
        77u8 | 40u8 => (l >= r),
        _ => {
            return -1i64;
        },
    };
    return { let _a17 = crate::value::boolean(hit); let _a18 = Type::Boolean; let _a19 = Action::Compare; emit(plan, _a17, _a18, _a19, x, y, ((code) as i64), 0u64) };
}

pub fn guard_truth(plan: &mut Plan, i: i64) -> bool {
    let mut r: Row = plan.rows[(i) as usize];
    if ((r.kind == Type::Literal) || (r.kind == Type::Constant)) {
        return true;
    }
    if ((crate::value::is_bool(r.value) || crate::value::is_null(r.value)) || crate::value::is_undefined(r.value)) {
        { let _pv0 = Step { action: Action::CheckWord, out: -1i64, left: i, right: -1i64, index: 0i64, word: r.value.word, }; (plan.code).push(_pv0) };
        return true;
    }
    if crate::value::is_object(r.value) {
        { let _pv1 = Step { action: Action::CheckObject, out: -1i64, left: i, right: -1i64, index: 0i64, word: 0u64, }; (plan.code).push(_pv1) };
        return true;
    }
    return false;
}

pub fn push_frame(plan: &mut Plan, s: &mut State, h: &crate::source_vm::Heap, callee: i64, receiver: i64, args: &[i64], depth: i64) -> bool {
    let mut fid: i64 = { let _a0 = plan.rows[(callee) as usize].value; closure(h, _a0) };
    if (((fid < 0i64) || (fid >= ((h.code.functions).len() as i64))) || (((s.frames).len() as i64) >= 6i64)) {
        return false;
    }
    if ((fid < ((h.code.cold).len() as i64)) && (bbp_rt::idx_nobc(&(h.code.cold)[..], (fid) as usize) != 0u32)) {
        plan.cold_callee = fid;
        return false;
    }
    let mut row: crate::source_vm::Function = bbp_rt::idx_nobc(&(h.code.functions)[..], (fid) as usize);
    if ((((row.asynchronous || row.generator) || (row.kind >= 2i64)) || row.eval) || ((((row.locals) as i64)).wrapping_add(((s.slots).len() as i64)) > 128i64)) {
        return false;
    }
    if ((((depth).wrapping_add(((h.code.heights[(fid) as usize]) as i64)) > 128i64) && (row.count > 0u32)) && ({ let _a1 = ((row.start) as i64); crate::source_vm::op_code(&h.code, _a1) } == 101i64)) {
        return false;
    }
    if (((s.frames).len() as i64) > 0i64) {
        let mut caller: crate::value::Value = plan.rows[(s.frames[((((s.frames).len() as i64)).wrapping_sub(1i64)) as usize].callee) as usize].value;
        if (((({ let _a2 = ((crate::value::id(caller)) as i64); crate::source_vm::node(h, _a2) }.function) as i64) == fid) && { let _a3 = ((args).len() as i64); crate::recursive_calls::can_start_memo(h, _a3) }) {
            return false;
        }
        let mut id: u32 = crate::value::id(plan.rows[(callee) as usize].value);
        let mut fixed: i64 = if (((id) as i64) < ((h.intrinsics).len() as i64)) {
            ((id) as i64)
        } else { -1i64 };
        { let _pv4 = Step { action: Action::CheckClosure, out: -1i64, left: callee, right: fixed, index: fid, word: ((((h.intrinsics).len() as i64)) as u64), }; (plan.code).push(_pv4) };
    }
    { let _pv5 = Activation { callee: callee, receiver: receiver, row: row, pc: ((row.start) as i64), base: ((s.slots).len() as i64), operands: depth, count: ((args).len() as i64), arguments: -1i64, }; (s.frames).push(_pv5) };
    for i in 0u32..(row.locals) {
        { let _pv6 = if ((i < row.params) && (((i) as i64) < ((args).len() as i64))) {
            bbp_rt::idx_nobc(&(args)[..], (i) as usize)
        } else { s.missing }; (s.slots).push(_pv6) };
    }
    plan.calls = (plan.calls).wrapping_add(1i64);
    plan.work = (plan.work).wrapping_add((((row.locals) as i64)).wrapping_add(((args).len() as i64)));
    return true;
}

#[inline(always)]
pub fn closure(h: &crate::source_vm::Heap, mut v: crate::value::Value) -> i64 {
    if (!(crate::value::is_object(v)) || (((crate::value::id(v)) as i64) >= ((h.nodes).len() as i64))) {
        return -1i64;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a0) });
    if ((n.kind != 2i8) || !(crate::compiler_intrinsics::bytecode_only(h, v))) {
        return -1i64;
    }
    return ((n.function) as i64);
}

pub fn record(plan: &mut Plan, h: &crate::source_vm::Heap, mut target: crate::value::Value, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> bool {
    if (((args).len() as i64) > 6i64) {
        return false;
    }
    let mut s: State = State { frames: bbp_rt::InlineVec::new(), slots: bbp_rt::InlineVec::new(), stack: bbp_rt::InlineVec::new(), missing: -1i64, };
    let mut callee: i64 = input(plan, target);
    let mut this_value: i64 = input(plan, receiver);
    let mut initial: bbp_rt::InlineVec<i64, 6> = bbp_rt::InlineVec::new();
    for &v in (args)[..].iter() {
        { let _pv0 = input(plan, v); (initial).push(_pv0) };
    }
    s.missing = { let _a1 = crate::value::js_undefined(); literal(plan, _a1) };
    if !(push_frame(plan, &mut s, h, callee, this_value, &(initial)[..], 0i64)) {
        return false;
    }
    return { let _a2 = Trace::Whole; trace(plan, h, &mut s, _a2, -1i64, -1i64) };
}

