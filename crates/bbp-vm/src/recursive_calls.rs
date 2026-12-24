// Emitted from crates/big-boy-pants-js/src/recursive_calls.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[derive(Clone, PartialEq)]
pub struct CallMemo {
    pub active: bool,
    pub target: crate::value::Value,
    pub floor: i64,
    pub blocked: i64,
    pub rows: bbp_rt::ArenaVec<ScalarResult>,
}
impl Default for CallMemo {
    fn default() -> Self {
        Self {
            active: false,
            target: crate::value::js_undefined(),
            floor: 0i64,
            blocked: (((-(1i64))) as i64),
            rows: bbp_rt::ArenaVec::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct ScalarResult {
    pub args: bbp_rt::InlineVec<crate::value::Value, 4>,
    pub value: crate::value::Value,
    pub depth: i64,
    pub stack: i64,
}
impl Default for ScalarResult {
    fn default() -> Self {
        Self {
            args: bbp_rt::InlineVec::new(),
            value: crate::value::Value::default(),
            depth: 0i64,
            stack: 0i64,
        }
    }
}

pub fn reuse_call(owner: &mut CallMemo, job: &crate::source_vm::Job<'_>, top: i64, f: &crate::source_vm::Function) -> crate::value::Value {
    
    let frame: crate::source_vm::Frame = *(&job.frames[(top) as usize]);
    if !(owner.active) {
        if (((((top == 0i64) || (frame.function == owner.blocked)) || (job.frames[((top).wrapping_sub(1i64)) as usize].callee != frame.callee)) || (job.protected_nodes != 0i64)) || !({ let _a0 = frame.argument_count; can_start_memo(&*(job.heap), _a0) })) {
            return crate::value::js_hole();
        }
        let mut args: i64 = (frame.local_base).wrapping_add(((f.locals) as i64));
        for i in 0i64..(frame.argument_count) {
            if !(scalar_input(job.locals[((args).wrapping_add(i)) as usize])) {
                return crate::value::js_hole();
            }
        }
        owner.active = true;
        owner.floor = top;
        owner.target = frame.callee;
        (owner.rows).clear();
    }
    if ((f.generator || f.asynchronous) || !(crate::value::is_undefined(frame.input))) {
        owner.active = false;
        return crate::value::js_hole();
    }
    if ((frame.callee != owner.target) || (frame.argument_count > 4i64)) {
        return crate::value::js_hole();
    }
    let mut args: i64 = (frame.local_base).wrapping_add(((f.locals) as i64));
    let mut space: i64 = (((job.locals).len() as i64)).wrapping_add(((job.operands).len() as i64));
    let mut i: i64 = ((owner.rows).len() as i64);
    while (i > 0i64) {
        i = (i).wrapping_sub(1i64);
        let hit: &mut ScalarResult = &mut owner.rows[(i) as usize];
        if (((top > hit.depth) || (space > hit.stack)) || (frame.argument_count != ((hit.args).len() as i64))) {
            continue;
        }
        let mut equal: bool = true;
        for (_i1, &a) in (hit.args)[..].iter().enumerate() {
            let j: i64 = _i1 as i64;
            if !(crate::source_vm::same_bits(job.locals[((args).wrapping_add(j)) as usize], a)) {
                equal = false;
                break;
            }
        }
        if equal {
            return hit.value;
        }
    }
    return crate::value::js_hole();
}

#[inline(always)]
pub fn can_start_memo(h: &crate::source_vm::Heap, argc: i64) -> bool {
    return ((argc <= 4i64) && crate::source_vm::unlimited_application(h));
}

#[inline(always)]
pub fn scalar_input(mut v: crate::value::Value) -> bool {
    return (((crate::value::is_number(v) || crate::value::is_bool(v)) || crate::value::is_null(v)) || crate::value::is_undefined(v));
}

pub fn read_only_step(job: &crate::source_vm::Job<'_>, mut op: crate::source_vm::Ins, f: &crate::source_vm::Function, at: i64) -> bool {
    
    let mut n: i64 = ((job.operands).len() as i64);
    return match op {
        crate::source_vm::Ins::Const { .. } | crate::source_vm::Ins::ConstTest { .. } | crate::source_vm::Ins::Undefined | crate::source_vm::Ins::Load { .. } | crate::source_vm::Ins::LoadGetNamed { .. } | crate::source_vm::Ins::LoadGetNamedStore { .. } | crate::source_vm::Ins::LoadJumpUnless { .. } | crate::source_vm::Ins::LoadLoad { .. } | crate::source_vm::Ins::LoadConst { .. } | crate::source_vm::Ins::Store { .. } | crate::source_vm::Ins::Pop | crate::source_vm::Ins::Dup | crate::source_vm::Ins::DupGetNamed { .. } | crate::source_vm::Ins::DupGetNamedLoad { .. } | crate::source_vm::Ins::DupStorePop { .. } | crate::source_vm::Ins::DupAnd { .. } | crate::source_vm::Ins::DupOr { .. } | crate::source_vm::Ins::DupPresent { .. } | crate::source_vm::Ins::DupNullish { .. } | crate::source_vm::Ins::Dup2 | crate::source_vm::Ins::Dup3 | crate::source_vm::Ins::Not | crate::source_vm::Ins::NotBranch { .. } | crate::source_vm::Ins::Callee | crate::source_vm::Ins::Capture { .. } | crate::source_vm::Ins::CaptureRead { .. } | crate::source_vm::Ins::CaptureReadLoad { .. } | crate::source_vm::Ins::CaptureReadConst { .. } | crate::source_vm::Ins::CapturePair { .. } | crate::source_vm::Ins::Global | crate::source_vm::Ins::Return => true,
        crate::source_vm::Ins::Jump { to: j__to, } => {
            struct _Payload { to: u32, }
            let j = _Payload { to: j__to, };
            (((j.to) as i64) > at)
        },
        crate::source_vm::Ins::JumpUnless { to: j__to, } => {
            struct _Payload { to: u32, }
            let j = _Payload { to: j__to, };
            (((j.to) as i64) > at)
        },
        crate::source_vm::Ins::Binary { .. } | crate::source_vm::Ins::StrictEq | crate::source_vm::Ins::StrictEqJumpUnless { .. } | crate::source_vm::Ins::StrictEqNot | crate::source_vm::Ins::StrictEqNotBranch { .. } | crate::source_vm::Ins::Numeric2 => (scalar_input(job.operands[((n).wrapping_sub(1i64)) as usize]) && scalar_input(job.operands[((n).wrapping_sub(2i64)) as usize])),
        crate::source_vm::Ins::Unary { .. } => scalar_input(job.operands[((n).wrapping_sub(1i64)) as usize]),
        crate::source_vm::Ins::ReadCell => !(crate::value::is_hole({ let _a0 = job.operands[((n).wrapping_sub(1i64)) as usize]; crate::numeric_calls::trace_cell(&*(job.heap), _a0) })),
        crate::source_vm::Ins::Arguments | crate::source_vm::Ins::ArgumentsStore { .. } => (f.strict && (at == ((f.start) as i64))),
        crate::source_vm::Ins::GetNamed { k: g__k, } => {
            struct _Payload { k: u16, }
            let g = _Payload { k: g__k, };
            { let _a1 = job.operands[((n).wrapping_sub(1i64)) as usize]; let _a2 = job.heap.constants[((f.constants).wrapping_add(((g.k) as u32))) as usize]; ordinary_read(&*(job.heap), _a1, _a2) }
        },
        crate::source_vm::Ins::GetIndexed => { let _a3 = job.operands[((n).wrapping_sub(2i64)) as usize]; let _a4 = bbp_rt::idx_nobc(&(job.operands)[..], ((n).wrapping_sub(1i64)) as usize); ordinary_read(&*(job.heap), _a3, _a4) },
        crate::source_vm::Ins::GetGlobal { k: g__k, throws: g__throws, } => {
            struct _Payload { k: u16, throws: bool, }
            let g = _Payload { k: g__k, throws: g__throws, };
            {
                let mut key: crate::value::Value = { let _a5 = job.heap.constants[((f.constants).wrapping_add(((g.k) as u32))) as usize]; crate::numeric_calls::trace_key(&*(job.heap), _a5) };
                if !(crate::value::is_string(key)) {
                    return false;
                }
                if crate::value::is_object(job.lexicals) {
                    let mut b: crate::value::Value = { let _a6 = ((crate::value::id(job.lexicals)) as i64); crate::numeric_calls::trace_field(&*(job.heap), _a6, key) };
                    if !(crate::value::is_hole(b)) {
                        return !(crate::value::is_hole(crate::numeric_calls::trace_cell(&*(job.heap), b)));
                    }
                }
                { let _a7 = job.heap.global; ordinary_read(&*(job.heap), _a7, key) }
            }
        },
        crate::source_vm::Ins::Call { argc: c__argc, } => {
            struct _Payload { argc: u16, }
            let c = _Payload { argc: c__argc, };
            { let _a8 = ((c.argc) as i64); closure_call(job, _a8, false) }
        },
        crate::source_vm::Ins::CallMethod { argc: c__argc, } => {
            struct _Payload { argc: u16, }
            let c = _Payload { argc: c__argc, };
            { let _a9 = ((c.argc) as i64); closure_call(job, _a9, true) }
        },
        crate::source_vm::Ins::CallIterNext { .. } => closure_call(job, 0i64, true),
        _ => false,
    };
}

pub fn ordinary_read(h: &crate::source_vm::Heap, mut v: crate::value::Value, mut name: crate::value::Value) -> bool {
    let mut key: crate::value::Value = crate::numeric_calls::trace_key(h, name);
    if !(crate::value::is_string(key)) {
        return false;
    }
    let mut current: crate::value::Value = v;
    for _ in 0i64..(6i64) {
        if !(crate::value::is_object(current)) {
            return false;
        }
        let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(current)) as i64); crate::source_vm::node(h, _a0) });
        if ((n.kind == 2i8) || (n.kind == 4i8)) {
            if (key != crate::source_vm::find_key(h, b"call" as &[u8])) {
                return false;
            }
        } else if ((n.kind != 0i8) || (crate::source_vm::run_count(&n) != 0u32)) {
            return false;
        }
        if (crate::source_vm::initialized(&n) && (crate::source_vm::key_count(&n) > 4096u32)) {
            return false;
        }
        let mut field: crate::value::Value = { let _a1 = ((crate::value::id(current)) as i64); crate::numeric_calls::trace_field(h, _a1, key) };
        if !(crate::value::is_hole(field)) {
            return !(crate::value::is_accessor(field));
        }
        current = { let _a2 = ((crate::value::id(current)) as i64); crate::realm::prototype(h, _a2) };
    }
    return false;
}

pub fn closure_call(job: &crate::source_vm::Job<'_>, count: i64, method: bool) -> bool {
    let mut p: i64 = ((((job.operands).len() as i64)).wrapping_sub(count)).wrapping_sub(1i64);
    let mut callee: crate::value::Value = job.operands[(p) as usize];
    if !(crate::value::is_object(callee)) {
        return false;
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(callee)) as i64); crate::source_vm::node(&*(job.heap), _a0) });
    if (n.kind == 2i8) {
        return crate::compiler_intrinsics::bytecode_only(&*(job.heap), callee);
    }
    if ((method && (n.kind == 4i8)) && crate::realm::builtin_code_is(n.function, crate::realm::Builtin::FunctionPrototypeCall)) {
        let mut target: crate::value::Value = job.operands[((p).wrapping_sub(1i64)) as usize];
        return ((crate::value::is_object(target) && ({ let _a1 = ((crate::value::id(target)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.kind == 2i8)) && crate::compiler_intrinsics::bytecode_only(&*(job.heap), target));
    }
    return false;
}

pub fn remember_result(owner: &mut CallMemo, job: &crate::source_vm::Job<'_>, top: i64, f: &crate::source_vm::Function, mut result: crate::value::Value) {
    
    if (top < owner.floor) {
        owner.active = false;
        return;
    }
    let frame: crate::source_vm::Frame = *(&job.frames[(top) as usize]);
    if ((((frame.callee != owner.target) || (((owner.rows).len() as i64) >= 64i64)) || !(scalar_input(result))) || (frame.argument_count > 4i64)) {
        return;
    }
    let mut row: ScalarResult = ScalarResult { args: bbp_rt::InlineVec::new(), value: result, depth: top, stack: (((job.locals).len() as i64)).wrapping_add(frame.operand_base), };
    let mut args: i64 = (frame.local_base).wrapping_add(((f.locals) as i64));
    for i in 0i64..(frame.argument_count) {
        let mut v: crate::value::Value = job.locals[((args).wrapping_add(i)) as usize];
        if !(scalar_input(v)) {
            return;
        }
        (row.args).push(v);
    }
    (owner.rows).push(row);
}

