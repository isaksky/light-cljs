// Emitted from crates/big-boy-pants-js/src/coerce.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum ThisStep {
    None,
    String,
    Number,
}
unsafe impl bbp_rt::Pod for ThisStep {}
impl bbp_rt::GooseDisplay for ThisStep {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            ThisStep::None => b"ThisStep.None",
            ThisStep::String => b"ThisStep.String",
            ThisStep::Number => b"ThisStep.Number",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Step {
    None,
    Numeric,
    Number,
    Integer,
    Length,
    Uint16,
    Int32,
    Uint32,
    String,
}
unsafe impl bbp_rt::Pod for Step {}
impl bbp_rt::GooseDisplay for Step {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Step::None => b"Step.None",
            Step::Numeric => b"Step.Numeric",
            Step::Number => b"Step.Number",
            Step::Integer => b"Step.Integer",
            Step::Length => b"Step.Length",
            Step::Uint16 => b"Step.Uint16",
            Step::Int32 => b"Step.Int32",
            Step::Uint32 => b"Step.Uint32",
            Step::String => b"Step.String",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Plan {
    pub this_step: ThisStep,
    pub steps: [Step; 4],
    pub rest: Step,
    pub construct: bool,
}
unsafe impl bbp_rt::Pod for Plan {}
impl Default for Plan {
    fn default() -> Self {
        Self {
            this_step: ThisStep::None,
            steps: [Step::None; 4],
            rest: Step::None,
            construct: false,
        }
    }
}

pub const plan__None: u8 = 0u8;
pub const plan__Number: u8 = 1u8;
pub const plan__String: u8 = 2u8;
pub const plan__Symbol: u8 = 3u8;
pub const plan__OneNumber: u8 = 4u8;
pub const plan__OneString: u8 = 5u8;
pub const plan__ParseInt: u8 = 6u8;
pub const plan__NumberRadix: u8 = 7u8;
pub const plan__TwoNumbers: u8 = 8u8;
pub const plan__Numbers: u8 = 9u8;
pub const plan__TwoUint32: u8 = 10u8;
pub const plan__OneUint32: u8 = 11u8;
pub const plan__StringReceiver: u8 = 12u8;
pub const plan__StringPosition: u8 = 13u8;
pub const plan__StringRange: u8 = 14u8;
pub const plan__StringConcat: u8 = 15u8;
pub const plan__StringAttribute: u8 = 16u8;
pub const plan__BigInt: u8 = 17u8;
pub const plan__BigWidth: u8 = 18u8;
pub const plan__BigRadix: u8 = 19u8;
pub const plan__BinaryView: u8 = 20u8;
pub const plan__TypedSet: u8 = 21u8;
pub const plan__BinaryBig: u8 = 22u8;
pub const PLANS: [Plan; 23] = [
    Plan { this_step: ThisStep::None, steps: [Step::None, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::Numeric, Step::None, Step::None, Step::None], rest: Step::None, construct: true, }, Plan { this_step: ThisStep::None, steps: [Step::String, Step::None, Step::None, Step::None], rest: Step::None, construct: true, }, Plan { this_step: ThisStep::None, steps: [Step::String, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::Number, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::String, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::String, Step::Int32, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::Number, steps: [Step::Integer, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::Number, Step::Number, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::Number, Step::Number, Step::Number, Step::Number], rest: Step::Number, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::Uint32, Step::Uint32, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::Uint32, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::String, steps: [Step::None, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::String, steps: [Step::Integer, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::String, steps: [Step::Integer, Step::Integer, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::String, steps: [Step::String, Step::String, Step::String, Step::String], rest: Step::String, construct: false, }, 
    Plan { this_step: ThisStep::String, steps: [Step::String, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::Numeric, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::Number, Step::Numeric, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::Integer, Step::None, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::None, Step::Number, Step::Number, Step::None], rest: Step::None, construct: true, }, Plan { this_step: ThisStep::None, steps: [Step::None, Step::Number, Step::None, Step::None], rest: Step::None, construct: false, }, Plan { this_step: ThisStep::None, steps: [Step::Number, Step::Numeric, Step::None, Step::None], rest: Step::None, construct: false, }
];

pub fn coerces(heap: &crate::source_vm::Heap, mut f: crate::value::Value, mut receiver: crate::value::Value, args: &[crate::value::Value], constructing: bool) -> bool {
    if ((!(crate::value::is_object(f)) || (((crate::value::id(f)) as i64) >= ((heap.nodes).len() as i64))) || ({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(heap, _a0) }.kind != 4i8)) {
        return false;
    }
    let mut p: u8 = plan_of(heap, f);
    if (p == 0u8) {
        return false;
    }
    if ((p == 21u8) && (!(crate::value::is_object(receiver)) || !(crate::buffers::typed({ let _a1 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(heap, _a1) })))) {
        return false;
    }
    if ((p == 20u8) && (((!(constructing) || (((args).len() as i64) == 0i64)) || !(crate::value::is_object(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize)))) || ({ let _a2 = ((crate::value::id(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize))) as i64); crate::source_vm::node(heap, _a2) }.kind != 37i8))) {
        return false;
    }
    let plan: Plan = *(&PLANS[(p) as usize]);
    if (((p == 19u8) && !(crate::value::is_bigint(receiver))) && !(((crate::value::is_object(receiver) && ({ let _a3 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(heap, _a3) }.kind == 22i8)) && crate::value::is_bigint({ let _a4 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(heap, _a4) }.value)))) {
        return false;
    }
    if (constructing && !(plan.construct)) {
        return false;
    }
    if ((plan.this_step == ThisStep::String) && crate::source_vm::convertible(heap, receiver)) {
        return true;
    }
    for (_i5, &v) in (args)[..].iter().enumerate() {
        let i: i64 = _i5 as i64;
        if ((step_at(&plan, i) != Step::None) && crate::source_vm::convertible(heap, v)) {
            return true;
        }
    }
    return false;
}

#[inline(always)]
pub fn plan_of(heap: &crate::source_vm::Heap, mut f: crate::value::Value) -> u8 {
    return crate::realm::BUILTINS[({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(heap, _a0) }.function) as usize].plan;
}

#[inline(always)]
pub fn step_at(p: &Plan, i: i64) -> Step {
    return if (i < ((p.steps).len() as i64)) {
        p.steps[(i) as usize]
    } else { p.rest };
}

pub fn start_coerce(job: &mut crate::source_vm::Job<'_>, mut f: crate::value::Value, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64, constructing: bool, mut new_target: crate::value::Value) {
    
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    if ((((args).len() as i64)).wrapping_add(1i64) > ((job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))).wrapping_sub(base)) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    let mut copied: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (copied).append_slice(&(args)[..]);
    (job.operands).truncate_checked((base) as usize);
    (job.operands).push(receiver);
    (job.operands).append_slice(&(&(copied)[..])[..]);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: f, receiver: crate::value::js_undefined(), argument_count: ((copied).len() as i64), input: new_target, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::Coerce { which: { let _a1 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(job.heap), _a1) }, construct: constructing, }, }; (job.frames).push(_pv0) };
}

pub fn to_integer_or_infinity(n: f64) -> f64 {
    if (n != n) {
        return 0.0f64;
    }
    let mut t: f64 = crate::gs_std_math::trunc__f64(n);
    return if (t == 0.0f64) {
        0.0f64
    } else { t };
}

pub fn to_length(n: f64) -> f64 {
    let mut t: f64 = to_integer_or_infinity(n);
    return if (t <= 0.0f64) {
        0.0f64
    } else { crate::gs_std_std::min__f64(t, 9007199254740991.0f64) };
}

#[inline(always)]
pub fn to_uint16(n: f64) -> i64 {
    return (crate::source_vm::to_uint32(n) & 65535i64);
}

pub fn coerce_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin, constructing: bool) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut base: i64 = frame.operand_base;
    let mut count: i64 = (frame.argument_count).wrapping_add(1i64);
    if ((frame.pc != 0i64) || (((job.operands).len() as i64) != (base).wrapping_add(count))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let plan: Plan = *(&PLANS[({ let _a0 = frame.callee; plan_of(&*(job.heap), _a0) }) as usize]);
    let mut i: i64 = frame.index;
    while (i < count) {
        let mut slot: i64 = (base).wrapping_add(i);
        let mut v: crate::value::Value = { let _a1 = job.operands[(slot) as usize]; crate::source_vm::form_value(job.heap, _a1) };
        if (i == 0i64) {
            if ((plan.this_step == ThisStep::Number) && (crate::realm::wrapper_type(if (crate::value::is_object(v) && ({ let _a2 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind == 22i8)) {
                { let _a3 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.value
            } else { v }) != 0i64)) {
                break;
            }
            if (plan.this_step == ThisStep::String) {
                if ((crate::value::tag(v) <= 1i64) || crate::value::is_symbol(v)) {
                    break;
                }
                if crate::source_vm::convertible(&*(job.heap), v) {
                    job.frames[(at) as usize].index = i;
                    { let _a4 = crate::source_vm::Hint::String; let _a5 = (((job.operands).len() as i64)).wrapping_sub(slot); crate::source_vm::start_convert(job, _a4, true, 1i64, _a5) };
                    return;
                }
            }
        } else {
            if ((i == 2i64) && ((b == crate::realm::Builtin::BigIntAsIntN) || (b == crate::realm::Builtin::BigIntAsUintN))) {
                let mut width: f64 = { let _a6 = job.operands[((base).wrapping_add(1i64)) as usize]; crate::realm::primitive_number(job, b, _a6) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                if ((crate::gs_std_math::trunc__f64(width) < 0.0f64) || (crate::gs_std_math::trunc__f64(width) > 9007199254740991.0f64)) {
                    break;
                }
                { let _ix7 = ((base).wrapping_add(1i64)) as usize; let _rhs8 = crate::value::number(width); job.operands[_ix7] = _rhs8; }
            }
            let mut step: Step = { let _a9 = (i).wrapping_sub(1i64); step_at(&plan, _a9) };
            if (step != Step::None) {
                if crate::source_vm::convertible(&*(job.heap), v) {
                    job.frames[(at) as usize].index = i;
                    { let _a10 = if (step == Step::String) {
                        crate::source_vm::Hint::String
                    } else { crate::source_vm::Hint::Number }; let _a11 = (step != Step::Numeric); let _a12 = (((job.operands).len() as i64)).wrapping_sub(slot); crate::source_vm::start_convert(job, _a10, _a11, 1i64, _a12) };
                    return;
                }
                if conversion_throws(step, v) {
                    break;
                }
            }
        }
        i = (i).wrapping_add(1i64);
    }
    (job.frames).pop_checked();
    if constructing {
        { let _ix13 = (base) as usize; let _rhs14 = frame.callee; job.operands[_ix13] = _rhs14; }
        { let _a15 = frame.argument_count; let _a16 = frame.input; crate::source_vm::construct(job, _a15, _a16) };
        return;
    }
    let mut receiver: crate::value::Value = job.operands[(base) as usize];
    let mut args: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (args).append_slice(&(&(job.operands)[((base).wrapping_add(1i64)) as usize..])[..]);
    { let _a17 = frame.callee; coerced_body(job, _a17, b, receiver, &(args)[..], base) };
}

#[inline(always)]
pub fn conversion_throws(mut step: Step, mut v: crate::value::Value) -> bool {
    return ((step != Step::Numeric) && (crate::value::is_symbol(v) || ((step != Step::String) && crate::value::is_bigint(v))));
}

pub fn coerced_body(job: &mut crate::source_vm::Job<'_>, mut f: crate::value::Value, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    if crate::array_callbacks::native_builtin(b) {
        crate::array_callbacks::native_start(job, b, receiver, args, base);
        return;
    }
    if crate::realm::conditional_native(b) {
        crate::realm::start_conditional_native(job, b, receiver, args, base);
        return;
    }
    let mut v: crate::value::Value = crate::proxy::call_plain(job, f, receiver, args);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.operands).truncate_checked((base) as usize);
        crate::source_vm::deliver(job, v);
    }
}

