// Emitted from crates/big-boy-pants-js/src/regexp_replace.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Token {
    pub kind: i64,
    pub next: i64,
    pub a: i64,
    pub b: i64,
    pub scanned: i64,
}
unsafe impl bbp_rt::Pod for Token {}
impl Default for Token {
    fn default() -> Self {
        Self {
            kind: 0i64,
            next: 0i64,
            a: 0i64,
            b: 0i64,
            scanned: 0i64,
        }
    }
}

pub const replace_pc__Match: i64 = 0i64;
pub const replace_pc__Flags: i64 = 1i64;
pub const replace_pc__Method: i64 = 2i64;
pub const replace_pc__Delegate: i64 = 3i64;
pub const replace_pc__Text: i64 = 4i64;
pub const replace_pc__Search: i64 = 5i64;
pub const replace_pc__Replacement: i64 = 6i64;
pub const replace_pc__Scan: i64 = 7i64;
pub const replace_pc__Callback: i64 = 8i64;
pub const symbol_pc__Input: i64 = 0i64;
pub const symbol_pc__Replacement: i64 = 1i64;
pub const symbol_pc__Flags: i64 = 2i64;
pub const symbol_pc__Reset: i64 = 3i64;
pub const symbol_pc__Exec: i64 = 4i64;
pub const symbol_pc__ExecResult: i64 = 5i64;
pub const symbol_pc__LastIndex: i64 = 6i64;
pub const symbol_pc__MatchText: i64 = 7i64;
pub const symbol_pc__Advance: i64 = 8i64;
pub const symbol_pc__AdvanceSet: i64 = 9i64;
pub const symbol_pc__Render: i64 = 10i64;
pub const symbol_pc__Length: i64 = 11i64;
pub const symbol_pc__Matched: i64 = 12i64;
pub const symbol_pc__Position: i64 = 13i64;
pub const symbol_pc__Capture: i64 = 14i64;
pub const symbol_pc__Groups: i64 = 15i64;
pub const symbol_pc__Callback: i64 = 16i64;
pub const symbol_pc__Named: i64 = 17i64;
pub const symbol_flag__Global: i64 = 1i64;
pub const symbol_flag__Unicode: i64 = 2i64;
pub const symbol_reg__Next: i64 = 0i64;
pub const symbol_reg__Position: i64 = 1i64;
pub const symbol_reg__Captures: i64 = 2i64;
pub const symbol_reg__Template: i64 = 3i64;
pub const symbol_reg__Close: i64 = 4i64;
pub const symbol_reg__Charged: i64 = 5i64;
pub const token__Literal: i64 = 0i64;
pub const token__Dollar: i64 = 1i64;
pub const token__Match: i64 = 2i64;
pub const token__Prefix: i64 = 3i64;
pub const token__Suffix: i64 = 4i64;
pub const token__Capture: i64 = 5i64;
pub const token__Named: i64 = 6i64;

#[inline(always)]
pub fn replace_native(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::StringPrototypeReplace) || (b == crate::realm::Builtin::StringPrototypeReplaceAll)) || (b == crate::realm::Builtin::RegExpPrototypeReplace));
}

pub fn get_any(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut o: crate::value::Value, mut k: crate::value::Value) {
    
    let (mut v, mut getter) = crate::source_vm::read(job.heap, o, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(getter) {
        crate::array_callbacks::run_getter(job, b, getter, o);
    } else {
        crate::array_methods::push_operand(job, v);
    }
}

pub fn concat_pieces(heap: &mut crate::source_vm::Heap, pieces: &[crate::value::Value]) -> crate::value::Value {
    let mut total: i64 = 0i64;
    let mut count: i64 = 0i64;
    let mut wide: bool = false;
    let mut only: crate::value::Value = crate::value::js_undefined();
    for &p in (pieces)[..].iter() {
        if !(crate::value::is_string(p)) {
            heap.fault = crate::source_vm::Fault::InvalidState;
            return crate::value::js_undefined();
        }
        let mut h: crate::source_vm::Str = { let _a0 = ((crate::value::sid(p)) as i64); crate::source_vm::header(&*(heap), _a0) };
        if (h.len == 0u32) {
            continue;
        }
        total = (total).wrapping_add(((h.len) as i64));
        count = (count).wrapping_add(1i64);
        only = p;
        if h.wide {
            wide = true;
        }
    }
    if (count == 0i64) {
        return crate::source_vm::key_named(heap, b"" as &[u8]);
    }
    if (count == 1i64) {
        return only;
    }
    if (!(crate::source_vm::units_fit(&*(heap), total)) || ((((heap.strings).len() as i64)).wrapping_sub(heap.image.strings) >= heap.limits.units)) {
        crate::source_vm::memory(heap);
        return crate::value::js_undefined();
    }
    if wide {
        let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
        for &p in (pieces)[..].iter() {
            crate::source_vm::append_utf16(&*(heap), p, &mut out);
        }
        return crate::source_vm::import_text(heap, &(out)[..]);
    }
    let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    for &p in (pieces)[..].iter() {
        (bytes).append_slice(&({ let _a1 = { let _a2 = ((crate::value::sid(p)) as i64); crate::source_vm::header(&*(heap), _a2) }; crate::source_vm::narrow_run(&*(heap), _a1) })[..]);
    }
    return { let _a3 = crate::source_vm::add_latin1(heap, &(bytes)[..]); let _a4 = ((bytes).len() as i64); crate::source_vm::string_ref(heap, _a3, _a4, false) };
}

pub fn start_replace(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    let mut o: crate::value::Value = crate::source_vm::form_value(job.heap, receiver);
    let mut first: crate::value::Value = { let _a0 = crate::realm::arg(args, 0i64); crate::source_vm::form_value(job.heap, _a0) };
    let mut second: crate::value::Value = { let _a1 = crate::realm::arg(args, 1i64); crate::source_vm::form_value(job.heap, _a1) };
    if (b == crate::realm::Builtin::RegExpPrototypeReplace) {
        start_symbol_replace(job, o, first, second, base);
        return;
    }
    if (crate::value::tag(o) <= 1i64) {
        { let _a2 = if (b == crate::realm::Builtin::StringPrototypeReplace) {
            b"String.prototype.replace called on null or undefined" as &[u8]
        } else { b"String.prototype.replaceAll called on null or undefined" as &[u8] }; crate::realm::type_error(job, _a2) };
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv3 = crate::source_vm::Frame { function: -1i64, pc: 2i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: second, receiver: o, argument_count: 0i64, input: first, output: crate::value::number(0.0f64), index: 0i64, native: crate::source_vm::Native::RegExp { which: b, }, }; (job.frames).push(_pv3) };
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (crate::value::tag(first) <= 1i64) {
        replace_ask_text(job, at);
    } else if ((b == crate::realm::Builtin::StringPrototypeReplaceAll) && crate::value::is_object(first)) {
        job.frames[(at) as usize].pc = 0i64;
        crate::regexp_object::start_is_regexp(job, b, first);
    } else {
        replace_ask_method(job, at, b, first);
    }
    replace_run(job, at, b);
}

pub fn start_symbol_replace(job: &mut crate::source_vm::Job<'_>, mut rx: crate::value::Value, mut string: crate::value::Value, mut replacement: crate::value::Value, base: i64) {
    let mut at: i64 = push_symbol_replace(job, rx, string, replacement, base);
    if (at >= 0i64) {
        { let _a0 = crate::realm::Builtin::RegExpPrototypeReplace; replace_run(job, at, _a0) };
    }
}

pub fn push_symbol_replace(job: &mut crate::source_vm::Job<'_>, mut rx: crate::value::Value, mut string: crate::value::Value, mut replacement: crate::value::Value, base: i64) -> i64 {
    
    if !(crate::value::is_object(rx)) {
        crate::realm::type_error(job, b"RegExp.prototype[Symbol.replace] called on a non-object" as &[u8]);
        return -1i64;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return -1i64;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: replacement, receiver: rx, argument_count: 0i64, input: string, output: crate::value::number(0.0f64), index: 0i64, native: crate::source_vm::Native::RegExp { which: crate::realm::Builtin::RegExpPrototypeReplace, }, }; (job.frames).push(_pv0) };
    for r in 0i64..(symbol_registers()) {
        if !({ let _a1 = crate::value::number(if (r == 4i64) {
            -1.0f64
        } else { 0.0f64 }); crate::array_methods::push_operand(job, _a1) }) {
            return -1i64;
        }
    }
    if !(crate::array_methods::push_operand(job, string)) {
        return -1i64;
    }
    return (((job.frames).len() as i64)).wrapping_sub(1i64);
}

#[inline(always)]
pub const fn symbol_registers() -> i64 {
    return 6i64;
}

pub fn replace_run(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    let mut n: i64 = 0i64;
    while (((job.heap.fault == crate::source_vm::Fault::None) && ((((job.frames).len() as i64)).wrapping_sub(1i64) == at)) && (n < replace_chain())) {
        let mut done: bool = if (b == crate::realm::Builtin::RegExpPrototypeReplace) {
            symbol_replace_phase(job, at)
        } else { string_replace_phase(job, at, b) };
        if done {
            return;
        }
        n = (n).wrapping_add(1i64);
    }
}

#[inline(always)]
pub const fn replace_chain() -> i64 {
    return 64i64;
}

pub fn symbol_replace_phase(job: &mut crate::source_vm::Job<'_>, at: i64) -> bool {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::RegExpPrototypeReplace;
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    if ((((f.argument_count < 0i64) || (((job.operands).len() as i64) < scratch_base(&*(job), at))) || !(crate::value::is_number(f.output))) || !(crate::value::is_object(f.receiver))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    if (f.pc == 10i64) {
        return symbol_render(job, at);
    }
    if (((job.operands).len() as i64) <= scratch_base(&*(job), at)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    if (f.pc >= 11i64) {
        return symbol_render_phase(job, at);
    }
    if ((f.pc > 1i64) && !(crate::value::is_string(f.input))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    match f.pc {
        0i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            job.frames[(at) as usize].input = s;
            if { let _a0 = f.callee; crate::function_calls::is_callable(&*(job.heap), _a0) } {
                job.frames[(at) as usize].pc = 2i64;
                { let _a1 = f.receiver; crate::array_methods::get_named(job, b, _a1, b"flags" as &[u8]) };
            } else {
                job.frames[(at) as usize].pc = 1i64;
                { let _a2 = f.callee; crate::array_methods::push_operand(job, _a2) };
            }
        },
        1i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            job.frames[(at) as usize].callee = s;
            job.frames[(at) as usize].pc = 2i64;
            { let _a3 = f.receiver; crate::array_methods::get_named(job, b, _a3, b"flags" as &[u8]) };
        },
        2i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            let mut bits: i64 = (if has_unit(&*(job.heap), s, 103i64) {
                1i64
            } else { 0i64 } | if (has_unit(&*(job.heap), s, 117i64) || has_unit(&*(job.heap), s, 118i64)) {
                2i64
            } else { 0i64 });
            job.frames[(at) as usize].index = bits;
            if ((bits & 1i64) == 0i64) {
                symbol_ask_exec(job, at);
                return false;
            }
            job.frames[(at) as usize].pc = 3i64;
            if (!({ let _a4 = f.receiver; put_last_index(job, b, _a4, 0.0f64) }) && (job.heap.fault == crate::source_vm::Fault::None)) {
                symbol_ask_exec(job, at);
            }
        },
        3i64 | 9i64 => {
            (job.operands).pop_checked();
            symbol_ask_exec(job, at);
        },
        4i64 => {
            let mut e: crate::value::Value = { let _a5 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a5) };
            if (crate::function_calls::is_callable(&*(job.heap), e) && !(crate::regexp_object::builtin_exec_function(&*(job.heap), e))) {
                job.frames[(at) as usize].pc = 5i64;
                { let _a6 = f.receiver; let _a7: [crate::value::Value; 1] = [f.input]; crate::function_calls::call_accessor(job, e, _a6, &_a7[..]) };
                return false;
            }
            if !({ let _a8 = f.receiver; crate::regexp_object::is_regexp_object(&*(job.heap), _a8) }) {
                crate::realm::type_error(job, b"RegExp exec method called on an object that is not a RegExp" as &[u8]);
                return true;
            }
            job.frames[(at) as usize].pc = 6i64;
            { let _a9 = f.receiver; ask_last_index(job, b, _a9) };
        },
        6i64 => {
            let (mut last, mut done) = crate::array_methods::length_value(job, b);
            if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            if !({ let _a10 = f.receiver; crate::regexp_object::is_regexp_object(&*(job.heap), _a10) }) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            let mut r: crate::value::Value = { let _a11 = f.receiver; let _a12 = f.input; crate::regexp_object::builtin_exec(job, b, _a11, _a12, last) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return true;
            }
            if crate::value::is_object(r) {
                let mut start: i64 = (({ let _a13 = ((crate::value::id(r)) as i64); crate::source_vm::node(&*(job.heap), _a13) }.start) as i64);
                let mut count: i64 = (({ let _a14 = ((crate::value::id(r)) as i64); crate::source_vm::node(&*(job.heap), _a14) }.count) as i64);
                let mut units: i64 = (count).wrapping_add(1i64);
                for &v in (crate::source_vm::run__cref_Heap_i64(&*(job.heap), start, count))[..].iter() {
                    units = (units).wrapping_add(crate::source_vm::str_len(&*(job.heap), v));
                }
                if !(replace_spend(job, at, units, false)) {
                    return true;
                }
            }
            job.frames[(at) as usize].pc = 5i64;
            crate::array_methods::push_operand(job, r);
            return true;
        },
        5i64 => {
            let mut r: crate::value::Value = { let _a15 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a15) };
            if (!(crate::value::is_null(r)) && !(crate::value::is_object(r))) {
                crate::realm::type_error(job, b"RegExp exec method returned something other than an object or null" as &[u8]);
                return true;
            }
            if crate::value::is_null(r) {
                symbol_begin_render(job, at);
                return false;
            }
            if (!(replace_spend(job, at, 1i64, true)) || !(crate::array_methods::push_operand(job, r))) {
                return true;
            }
            { let _ix16 = (at) as usize; let _rhs17 = (f.argument_count).wrapping_add(1i64); job.frames[_ix16].argument_count = _rhs17; }
            if ((f.index & 1i64) == 0i64) {
                symbol_begin_render(job, at);
                return false;
            }
            let mut k: crate::value::Value = crate::source_vm::index_key(job.heap, 0i64);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return true;
            }
            job.frames[(at) as usize].pc = 7i64;
            crate::regexp_object::get_key(job, b, r, k);
        },
        7i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            if (crate::source_vm::str_len(&*(job.heap), s) > 0i64) {
                symbol_ask_exec(job, at);
                return false;
            }
            job.frames[(at) as usize].pc = 8i64;
            { let _a18 = f.receiver; ask_last_index(job, b, _a18) };
        },
        8i64 => {
            let (mut last, mut done) = crate::array_methods::length_value(job, b);
            if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            let mut next: f64 = { let _a19 = f.input; let _a20 = ((f.index & 2i64) != 0i64); advance_string_index(&*(job.heap), _a19, last, _a20) };
            job.frames[(at) as usize].pc = 9i64;
            if (!({ let _a21 = f.receiver; put_last_index(job, b, _a21, next) }) && (job.heap.fault == crate::source_vm::Fault::None)) {
                symbol_ask_exec(job, at);
            }
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return true;
        },
    }
    return false;
}

#[inline(always)]
pub fn scratch_base(job: &crate::source_vm::Job<'_>, at: i64) -> i64 {
    return (result_base(job, at)).wrapping_add(job.frames[(at) as usize].argument_count);
}

#[inline(always)]
pub fn result_base(job: &crate::source_vm::Job<'_>, at: i64) -> i64 {
    return (job.frames[(at) as usize].operand_base).wrapping_add(symbol_registers());
}

pub fn symbol_render(job: &mut crate::source_vm::Job<'_>, at: i64) -> bool {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut i: i64 = f.index;
    let mut results: i64 = result_base(&*(job), at);
    if (((!(crate::value::is_string(f.input)) || (i < 0i64)) || (i > f.argument_count)) || (((job.operands).len() as i64) != scratch_base(&*(job), at))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    if (i < f.argument_count) {
        let mut r: crate::value::Value = job.operands[((results).wrapping_add(i)) as usize];
        if !(crate::value::is_object(r)) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return true;
        }
        job.frames[(at) as usize].pc = 11i64;
        { let _a0 = crate::realm::Builtin::RegExpPrototypeReplace; crate::array_methods::get_named(job, _a0, r, b"length" as &[u8]) };
        return false;
    }
    let mut s: crate::value::Value = f.input;
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), s);
    let mut next: i64 = register(job, at, 0i64);
    if ((job.heap.fault != crate::source_vm::Fault::None) || (next < 0i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    if (f.argument_count == 0i64) {
        crate::source_vm::finish_native(job, f, s);
        return true;
    }
    if ((len > next) && !({ let _a1 = (len).wrapping_sub(next); replace_spend(job, at, _a1, true) })) {
        return true;
    }
    if (len > next) {
        let mut piece: crate::value::Value = crate::regexp_object::substring(job.heap, s, next, len);
        if ((job.heap.fault != crate::source_vm::Fault::None) || !(crate::array_methods::push_operand(job, piece))) {
            return true;
        }
    }
    let mut r: crate::value::Value = concat_pieces(job.heap, &(job.operands)[(results) as usize..]);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::finish_native(job, f, r);
    }
    return true;
}

pub fn register(job: &mut crate::source_vm::Job<'_>, at: i64, r: i64) -> i64 {
    let mut v: crate::value::Value = job.operands[((job.frames[(at) as usize].operand_base).wrapping_add(r)) as usize];
    if !(crate::value::is_number(v)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return -1i64;
    }
    return ((crate::value::num(v)) as i64);
}

pub fn replace_spend(job: &mut crate::source_vm::Job<'_>, at: i64, n: i64, job_work: bool) -> bool {
    
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if ((n < 0i64) || !(crate::value::is_number(job.frames[(at) as usize].output))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    let mut spent: i64 = ((crate::value::num(job.frames[(at) as usize].output)) as i64);
    if ((spent < 0i64) || (spent > max_replace_work())) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    let mut left: i64 = (max_replace_work()).wrapping_sub(spent);
    if ((n > left) && (!(job_work) || (left <= (job.heap.limits.work).wrapping_sub(job.heap.work)))) {
        if (job_work && !(crate::source_vm::charge(job.heap, left))) {
            return false;
        }
        return replace_limit(job, at);
    }
    if (job_work && !(crate::source_vm::charge(job.heap, n))) {
        return false;
    }
    { let _ix0 = (at) as usize; let _rhs1 = crate::value::number((((spent).wrapping_add(n)) as f64)); job.frames[_ix0].output = _rhs1; }
    return true;
}

#[inline(always)]
pub const fn max_replace_work() -> i64 {
    return 1000000i64;
}

pub fn replace_limit(job: &mut crate::source_vm::Job<'_>, at: i64) -> bool {
    let mut replacing: bool = match job.frames[(at) as usize].native {
        crate::source_vm::Native::RegExp { which: r__which, } => {
            struct _Payload { which: crate::realm::Builtin, }
            let r = _Payload { which: r__which, };
            replace_native(r.which)
        },
        _ => true,
    };
    (job.detail).clear();
    for &c in (if replacing {
        b"string replacement work limit exceeded" as &[u8]
    } else { b"RegExp symbol work limit exceeded" as &[u8] })[..].iter() {
        (job.detail).push(((c) as u16));
    }
    job.heap.fault = crate::source_vm::Fault::RangeError;
    return false;
}

pub fn symbol_render_phase(job: &mut crate::source_vm::Job<'_>, at: i64) -> bool {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::RegExpPrototypeReplace;
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut i: i64 = f.index;
    let mut scratch: i64 = scratch_base(&*(job), at);
    if (((!(crate::value::is_string(f.input)) || (i < 0i64)) || (i >= f.argument_count)) || !(crate::value::is_object(job.operands[((result_base(&*(job), at)).wrapping_add(i)) as usize]))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    let mut r: crate::value::Value = job.operands[((result_base(&*(job), at)).wrapping_add(i)) as usize];
    let mut held: i64 = ((((job.operands).len() as i64)).wrapping_sub(1i64)).wrapping_sub(scratch);
    match f.pc {
        11i64 => {
            if (held != 0i64) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            let (mut len, mut done) = crate::array_methods::length_value(job, b);
            if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            let mut m: f64 = if (len >= 1.0f64) {
                (len - 1.0f64)
            } else { 0.0f64 };
            if (m > ((max_replace_work()) as f64)) {
                replace_limit(job, at);
                return true;
            }
            if !({ let _a0 = ((m) as i64); replace_spend(job, at, _a0, true) }) {
                return true;
            }
            { let _a1 = ((m) as i64); set_register(job, at, 2i64, _a1) };
            let mut k: crate::value::Value = crate::source_vm::index_key(job.heap, 0i64);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return true;
            }
            job.frames[(at) as usize].pc = 12i64;
            crate::regexp_object::get_key(job, b, r, k);
        },
        12i64 => {
            if (held != 0i64) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (((!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) || !({ let _a2 = crate::source_vm::str_len(&*(job.heap), s); replace_spend(job, at, _a2, true) })) || !(crate::array_methods::push_operand(job, s))) {
                return true;
            }
            job.frames[(at) as usize].pc = 13i64;
            crate::array_methods::get_named(job, b, r, b"index" as &[u8]);
        },
        13i64 => {
            if (held != 1i64) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            let (mut n, mut done) = number_value(job, b);
            if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            let mut p: f64 = if (n != n) {
                0.0f64
            } else { crate::gs_std_std::min__f64(crate::gs_std_std::max__f64(crate::gs_std_math::trunc__f64(n), 0.0f64), (({ let _a3 = f.input; crate::source_vm::str_len(&*(job.heap), _a3) }) as f64)) };
            { let _a4 = ((p) as i64); set_register(job, at, 1i64, _a4) };
            symbol_ask_capture(job, at, r, 1i64);
        },
        14i64 => {
            let mut m: i64 = register(job, at, 2i64);
            if (((job.heap.fault != crate::source_vm::Fault::None) || (held < 1i64)) || (held > m)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            if crate::value::is_undefined({ let _a5 = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize]; crate::source_vm::form_value(job.heap, _a5) }) {
                { let _ix6 = ((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs7 = crate::value::js_undefined(); job.operands[_ix6] = _rhs7; }
            } else {
                let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
                if (((!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) || !({ let _a8 = crate::source_vm::str_len(&*(job.heap), s); replace_spend(job, at, _a8, true) })) || !(crate::array_methods::push_operand(job, s))) {
                    return true;
                }
            }
            { let _a9 = (held).wrapping_add(1i64); symbol_ask_capture(job, at, r, _a9) };
        },
        15i64 => {
            let mut m: i64 = register(job, at, 2i64);
            if ((job.heap.fault != crate::source_vm::Fault::None) || (held != (m).wrapping_add(1i64))) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            let mut g: crate::value::Value = { let _a10 = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize]; crate::source_vm::form_value(job.heap, _a10) };
            { let _ix11 = ((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs12 = g; job.operands[_ix11] = _rhs12; }
            if { let _a13 = f.callee; crate::function_calls::is_callable(&*(job.heap), _a13) } {
                let mut p: i64 = register(job, at, 1i64);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return true;
                }
                let mut args: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
                (args).append_slice(&(&(job.operands)[(scratch) as usize..(((scratch).wrapping_add(1i64)).wrapping_add(m)) as usize])[..]);
                { let _pv14 = crate::value::number(((p) as f64)); (args).push(_pv14) };
                { let _pv15 = f.input; (args).push(_pv15) };
                if !(crate::value::is_undefined(g)) {
                    (args).push(g);
                }
                job.frames[(at) as usize].pc = 16i64;
                { let _a16 = f.callee; let _a17 = crate::value::js_undefined(); crate::function_calls::call_accessor(job, _a16, _a17, &(args)[..]) };
                return false;
            }
            if !(crate::value::is_string(f.callee)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            if !(crate::value::is_undefined(g)) {
                let mut o: crate::value::Value = crate::realm::to_object(job, g);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return true;
                }
                { let _ix18 = ((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs19 = o; job.operands[_ix18] = _rhs19; }
                { let _a20 = { let _a21 = f.callee; template_close(&*(job.heap), _a21) }; set_register(job, at, 4i64, _a20) };
            }
            set_register(job, at, 3i64, 0i64);
            set_register(job, at, 5i64, 0i64);
            symbol_next_named(job, at);
        },
        17i64 => {
            let mut m: i64 = register(job, at, 2i64);
            let mut charged: i64 = register(job, at, 5i64);
            if (((job.heap.fault != crate::source_vm::Fault::None) || (held < (m).wrapping_add(2i64))) || (charged < 0i64)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            if crate::value::is_undefined({ let _a22 = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize]; crate::source_vm::form_value(job.heap, _a22) }) {
                { let _ix23 = ((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize; let _rhs24 = crate::value::js_undefined(); job.operands[_ix23] = _rhs24; }
            } else {
                let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
                if (((!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) || !({ let _a25 = crate::source_vm::str_len(&*(job.heap), s); replace_spend(job, at, _a25, true) })) || !(crate::array_methods::push_operand(job, s))) {
                    return true;
                }
                { let _a26 = (charged).wrapping_add(crate::source_vm::str_len(&*(job.heap), s)); set_register(job, at, 5i64, _a26) };
            }
            symbol_next_named(job, at);
        },
        16i64 => {
            let mut m: i64 = register(job, at, 2i64);
            if ((job.heap.fault != crate::source_vm::Fault::None) || (held != (m).wrapping_add(2i64))) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if ((!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) || !({ let _a27 = crate::source_vm::str_len(&*(job.heap), s); replace_spend(job, at, _a27, true) })) {
                return true;
            }
            symbol_commit(job, at, s);
            return true;
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return true;
        },
    }
    return false;
}

#[inline(always)]
pub fn set_register(job: &mut crate::source_vm::Job<'_>, at: i64, r: i64, n: i64) {
    { let _ix0 = ((job.frames[(at) as usize].operand_base).wrapping_add(r)) as usize; let _rhs1 = crate::value::number(((n) as f64)); job.operands[_ix0] = _rhs1; }
}

pub fn number_value(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin) -> (f64, bool) {
    
    let mut v: crate::value::Value = { let _a0 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a0) };
    if crate::value::is_object(v) {
        if !(crate::source_vm::convertible(&*(job.heap), v)) {
            crate::realm::unsupported_step(job, b, b"ToNumber of a light-cljs runtime value" as &[u8]);
            return (0.0f64, false);
        }
        (job.operands).push(v);
        { let _a1 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a1, true, 1i64, 1i64) };
        return (0.0f64, false);
    }
    let mut n: f64 = crate::realm::primitive_number(job, b, v);
    return (n, (job.heap.fault == crate::source_vm::Fault::None));
}

pub fn symbol_ask_capture(job: &mut crate::source_vm::Job<'_>, at: i64, mut r: crate::value::Value, n: i64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::RegExpPrototypeReplace;
    let mut m: i64 = register(job, at, 2i64);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (n > m) {
        job.frames[(at) as usize].pc = 15i64;
        crate::array_methods::get_named(job, b, r, b"groups" as &[u8]);
        return;
    }
    let mut k: crate::value::Value = crate::source_vm::index_key(job.heap, n);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    job.frames[(at) as usize].pc = 14i64;
    crate::regexp_object::get_key(job, b, r, k);
}

pub fn template_close(heap: &crate::source_vm::Heap, mut t: crate::value::Value) -> i64 {
    let mut j: i64 = (crate::source_vm::str_len(heap, t)).wrapping_sub(1i64);
    while ((j >= 0i64) && (crate::source_vm::unit(heap, t, j) != 62u16)) {
        j = (j).wrapping_sub(1i64);
    }
    return j;
}

pub fn symbol_next_named(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut scratch: i64 = scratch_base(&*(job), at);
    let mut m: i64 = register(job, at, 2i64);
    let mut from: i64 = register(job, at, 3i64);
    let mut close: i64 = register(job, at, 4i64);
    let mut charged: i64 = register(job, at, 5i64);
    let mut p: i64 = register(job, at, 1i64);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut groups: crate::value::Value = job.operands[(((scratch).wrapping_add(1i64)).wrapping_add(m)) as usize];
    let mut t: crate::value::Value = f.callee;
    let mut n: i64 = crate::source_vm::str_len(&*(job.heap), t);
    if ((((((!(crate::value::is_string(t)) || (from < 0i64)) || (from > n)) || (close >= n)) || (charged < 0i64)) || (p < 0i64)) || (p > { let _a0 = f.input; crate::source_vm::str_len(&*(job.heap), _a0) })) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut matched: crate::value::Value = job.operands[(scratch) as usize];
    let mut captures: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (captures).append_slice(&(&(job.operands)[((scratch).wrapping_add(1i64)) as usize..(((scratch).wrapping_add(1i64)).wrapping_add(m)) as usize])[..]);
    let mut i: i64 = from;
    let mut work: i64 = 0i64;
    if !(crate::value::is_undefined(groups)) {
        while (i < n) {
            let mut token: Token = template_token(&*(job.heap), t, i, n, m, true, close);
            work = (work).wrapping_add({ let _a1 = f.input; token_work(&*(job.heap), token, _a1, p, matched, &(captures)[..]) });
            if (token.kind == 6i64) {
                if !(replace_spend(job, at, work, true)) {
                    return;
                }
                { let _a2 = (charged).wrapping_add(work); set_register(job, at, 5i64, _a2) };
                { let _a3 = token.next; set_register(job, at, 3i64, _a3) };
                let mut k: crate::value::Value = crate::regexp_object::name_key(job.heap, &({ let _a4 = token.a; let _a5 = token.b; utf16_range(&*(job.heap), t, _a4, _a5) })[..]);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                job.frames[(at) as usize].pc = 17i64;
                { let _a6 = crate::realm::Builtin::RegExpPrototypeReplace; crate::regexp_object::get_key(job, _a6, groups, k) };
                return;
            }
            if (token.scanned > 0i64) {
                break;
            }
            i = token.next;
        }
    }
    set_register(job, at, 3i64, n);
    let mut values: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (values).append_slice(&(&(job.operands)[(((scratch).wrapping_add(2i64)).wrapping_add(m)) as usize..])[..]);
    let mut r: crate::value::Value = { let _a7 = f.input; let _a8 = !(crate::value::is_undefined(groups)); replacement_text(job, at, t, _a7, p, matched, &(captures)[..], _a8, &(values)[..], charged) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    symbol_commit(job, at, r);
}

pub fn template_token(heap: &crate::source_vm::Heap, mut t: crate::value::Value, i: i64, n: i64, captures: i64, named: bool, close: i64) -> Token {
    if ((crate::source_vm::unit(heap, t, i) != 36u16) || ((i).wrapping_add(1i64) == n)) {
        return Token { kind: 0i64, next: (i).wrapping_add(1i64), a: 0i64, b: 0i64, scanned: 0i64, };
    }
    let mut d: i64 = (({ let _a0 = (i).wrapping_add(1i64); crate::source_vm::unit(heap, t, _a0) }) as i64);
    if (d == 36i64) {
        return Token { kind: 1i64, next: (i).wrapping_add(2i64), a: 0i64, b: 0i64, scanned: 0i64, };
    }
    if (d == 38i64) {
        return Token { kind: 2i64, next: (i).wrapping_add(2i64), a: 0i64, b: 0i64, scanned: 0i64, };
    }
    if (d == 96i64) {
        return Token { kind: 3i64, next: (i).wrapping_add(2i64), a: 0i64, b: 0i64, scanned: 0i64, };
    }
    if (d == 39i64) {
        return Token { kind: 4i64, next: (i).wrapping_add(2i64), a: 0i64, b: 0i64, scanned: 0i64, };
    }
    if ((d >= 48i64) && (d <= 57i64)) {
        let mut index: i64 = (d).wrapping_sub(48i64);
        let mut next: i64 = (i).wrapping_add(2i64);
        if ((i).wrapping_add(2i64) < n) {
            let mut e: i64 = (({ let _a1 = (i).wrapping_add(2i64); crate::source_vm::unit(heap, t, _a1) }) as i64);
            if ((((e >= 48i64) && (e <= 57i64)) && ((((index).wrapping_mul(10i64)).wrapping_add(e)).wrapping_sub(48i64) >= 1i64)) && ((((index).wrapping_mul(10i64)).wrapping_add(e)).wrapping_sub(48i64) <= captures)) {
                index = (((index).wrapping_mul(10i64)).wrapping_add(e)).wrapping_sub(48i64);
                next = (i).wrapping_add(3i64);
            }
        }
        if ((index >= 1i64) && (index <= captures)) {
            return Token { kind: 5i64, next: next, a: index, b: 0i64, scanned: 0i64, };
        }
        return Token { kind: 0i64, next: (i).wrapping_add(1i64), a: 0i64, b: 0i64, scanned: 0i64, };
    }
    if ((d == 60i64) && named) {
        if (close < (i).wrapping_add(2i64)) {
            return Token { kind: 0i64, next: (i).wrapping_add(1i64), a: 0i64, b: 0i64, scanned: ((n).wrapping_sub(i)).wrapping_sub(2i64), };
        }
        let mut j: i64 = (i).wrapping_add(2i64);
        while (crate::source_vm::unit(heap, t, j) != 62u16) {
            j = (j).wrapping_add(1i64);
        }
        return Token { kind: 6i64, next: (j).wrapping_add(1i64), a: (i).wrapping_add(2i64), b: j, scanned: ((j).wrapping_sub(i)).wrapping_sub(1i64), };
    }
    return Token { kind: 0i64, next: (i).wrapping_add(1i64), a: 0i64, b: 0i64, scanned: 0i64, };
}

pub fn token_work(heap: &crate::source_vm::Heap, mut token: Token, mut s: crate::value::Value, position: i64, mut matched: crate::value::Value, captures: &[crate::value::Value]) -> i64 {
    let mut len: i64 = crate::source_vm::str_len(heap, s);
    let mut units: i64 = match token.kind {
        2i64 => crate::source_vm::str_len(heap, matched),
        3i64 => position,
        4i64 => (len).wrapping_sub(crate::gs_std_std::min__i64((position).wrapping_add(crate::source_vm::str_len(heap, matched)), len)),
        5i64 => { let _a0 = captures[((token.a).wrapping_sub(1i64)) as usize]; crate::source_vm::str_len(heap, _a0) },
        6i64 => 0i64,
        _ => 1i64,
    };
    return ((1i64).wrapping_add(token.scanned)).wrapping_add(units);
}

pub fn utf16_range(heap: &crate::source_vm::Heap, mut s: crate::value::Value, start: i64, end: i64) -> bbp_rt::ArenaVec<u16> {
    let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    append_range(heap, s, start, end, &mut out);
    return out;
}

pub fn append_range(heap: &crate::source_vm::Heap, mut s: crate::value::Value, start: i64, end: i64, out: &mut bbp_rt::ArenaVec<u16>) {
    if (start >= end) {
        return;
    }
    let mut h: crate::source_vm::Str = { let _a0 = ((crate::value::sid(s)) as i64); crate::source_vm::header(heap, _a0) };
    if h.wide {
        (out).append_slice(&(&(crate::source_vm::wide_run(heap, h))[(start) as usize..(end) as usize])[..]);
    } else { { for &c in (&(crate::source_vm::narrow_run(heap, h))[(start) as usize..(end) as usize])[..].iter() {
            (out).push(((c) as u16));
        } } }
}

pub fn replacement_text(job: &mut crate::source_vm::Job<'_>, at: i64, mut t: crate::value::Value, mut s: crate::value::Value, position: i64, mut matched: crate::value::Value, captures: &[crate::value::Value], named: bool, values: &[crate::value::Value], charged: i64) -> crate::value::Value {
    
    if (((((!(crate::value::is_string(t)) || !(crate::value::is_string(s))) || !(crate::value::is_string(matched))) || (position < 0i64)) || (position > crate::source_vm::str_len(&*(job.heap), s))) || (charged < 0i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    if !(has_unit(&*(job.heap), t, 36i64)) {
        if !({ let _a0 = (2i64).wrapping_mul(crate::source_vm::str_len(&*(job.heap), t)); replace_spend(job, at, _a0, true) }) {
            return crate::value::js_undefined();
        }
        return t;
    }
    let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut work: i64 = { let _a1 = (replace_budget(&*(job), at)).wrapping_add(charged); substitute(&*(job.heap), t, s, position, matched, captures, named, values, &mut out, _a1) };
    if (work < charged) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    if !({ let _a2 = (work).wrapping_sub(charged); replace_spend(job, at, _a2, true) }) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::import_text(job.heap, &(out)[..]);
}

pub fn has_unit(heap: &crate::source_vm::Heap, mut s: crate::value::Value, c: i64) -> bool {
    for i in 0i64..(crate::source_vm::str_len(heap, s)) {
        if (((crate::source_vm::unit(heap, s, i)) as i64) == c) {
            return true;
        }
    }
    return false;
}

pub fn replace_budget(job: &crate::source_vm::Job<'_>, at: i64) -> i64 {
    let mut left: i64 = (max_replace_work()).wrapping_sub(((crate::value::num(job.frames[(at) as usize].output)) as i64));
    return crate::gs_std_std::min__i64(left, (job.heap.limits.work).wrapping_sub(job.heap.work));
}

pub fn substitute(heap: &crate::source_vm::Heap, mut t: crate::value::Value, mut s: crate::value::Value, position: i64, mut matched: crate::value::Value, captures: &[crate::value::Value], named: bool, values: &[crate::value::Value], out: &mut bbp_rt::ArenaVec<u16>, budget: i64) -> i64 {
    let mut n: i64 = crate::source_vm::str_len(heap, t);
    let mut len: i64 = crate::source_vm::str_len(heap, s);
    let mut tail: i64 = crate::gs_std_std::min__i64((position).wrapping_add(crate::source_vm::str_len(heap, matched)), len);
    let mut close: i64 = if named {
        template_close(heap, t)
    } else { -1i64 };
    let mut i: i64 = 0i64;
    let mut k: i64 = 0i64;
    let mut work: i64 = 0i64;
    while ((i < n) && (work <= budget)) {
        let mut token: Token = { let _a0 = ((captures).len() as i64); template_token(heap, t, i, n, _a0, named, close) };
        let mut before: i64 = ((out).len() as i64);
        match token.kind {
            1i64 => {
                (out).push(36u16);
            },
            2i64 => {
                { let _a1 = crate::source_vm::str_len(heap, matched); append_range(heap, matched, 0i64, _a1, out) };
            },
            3i64 => {
                append_range(heap, s, 0i64, position, out);
            },
            4i64 => {
                append_range(heap, s, tail, len, out);
            },
            5i64 => {
                let mut c: crate::value::Value = captures[((token.a).wrapping_sub(1i64)) as usize];
                if crate::value::is_string(c) {
                    crate::source_vm::append_utf16(heap, c, out);
                }
            },
            6i64 => {
                if ((k < ((values).len() as i64)) && crate::value::is_string(values[(k) as usize])) {
                    { let _a2 = values[(k) as usize]; crate::source_vm::append_utf16(heap, _a2, out) };
                }
                k = (k).wrapping_add(1i64);
            },
            _ => {
                { let _pv3 = crate::source_vm::unit(heap, t, i); (out).push(_pv3) };
            },
        }
        work = (work).wrapping_add((((1i64).wrapping_add(token.scanned)).wrapping_add(((out).len() as i64))).wrapping_sub(before));
        i = token.next;
    }
    return work;
}

pub fn symbol_commit(job: &mut crate::source_vm::Job<'_>, at: i64, mut r: crate::value::Value) {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut s: crate::value::Value = f.input;
    let mut scratch: i64 = scratch_base(&*(job), at);
    let mut next: i64 = register(job, at, 0i64);
    let mut p: i64 = register(job, at, 1i64);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (((((!(crate::value::is_string(r)) || !(crate::value::is_string(s))) || (p < 0i64)) || (p > crate::source_vm::str_len(&*(job.heap), s))) || (next < 0i64)) || (((job.operands).len() as i64) <= scratch)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut matched: crate::value::Value = job.operands[(scratch) as usize];
    let mut piece: crate::value::Value = crate::source_vm::key_named(job.heap, b"" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (p >= next) {
        if !({ let _a0 = ((p).wrapping_sub(next)).wrapping_add(crate::source_vm::str_len(&*(job.heap), r)); replace_spend(job, at, _a0, true) }) {
            return;
        }
        if (p > next) {
            let mut before: crate::value::Value = crate::regexp_object::substring(job.heap, s, next, p);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            piece = if (crate::source_vm::str_len(&*(job.heap), r) == 0i64) {
                before
            } else { { let _a1: [crate::value::Value; 2] = [before, r]; concat_pieces(job.heap, &_a1[..]) } };
        } else {
            piece = r;
        }
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        { let _a2 = (p).wrapping_add(crate::source_vm::str_len(&*(job.heap), matched)); set_register(job, at, 0i64, _a2) };
    }
    (job.operands).truncate_checked((scratch) as usize);
    { let _ix3 = ((result_base(&*(job), at)).wrapping_add(f.index)) as usize; let _rhs4 = piece; job.operands[_ix3] = _rhs4; }
    { let _ix5 = (at) as usize; let _rhs6 = (f.index).wrapping_add(1i64); job.frames[_ix5].index = _rhs6; }
    job.frames[(at) as usize].pc = 10i64;
}

pub fn symbol_ask_exec(job: &mut crate::source_vm::Job<'_>, at: i64) {
    if !(replace_spend(job, at, 1i64, true)) {
        return;
    }
    job.frames[(at) as usize].pc = 4i64;
    { let _a0 = crate::realm::Builtin::RegExpPrototypeReplace; let _a1 = job.frames[(at) as usize].receiver; crate::array_methods::get_named(job, _a0, _a1, b"exec" as &[u8]) };
}

pub fn put_last_index(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut rx: crate::value::Value, n: f64) -> bool {
    return { let _a0 = crate::value::number(n); put_last_index_value(job, b, rx, _a0) };
}

pub fn put_last_index_value(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut rx: crate::value::Value, mut v: crate::value::Value) -> bool {
    
    let mut k: crate::value::Value = crate::regexp_object::last_index_key(&*(job.heap));
    if (crate::regexp_object::template_layout(&*(job.heap), rx) && { let _a0 = ((crate::value::id(rx)) as i64); crate::source_vm::writable(&*(job), _a0) }) {
        { let _a1 = ((crate::value::id(rx)) as i64); crate::source_vm::node_mut(job.heap, _a1) }.namespace_value = v;
        { let _a2 = ((crate::value::id(rx)) as i64); crate::source_vm::note_proto_write(job.heap, _a2) };
        crate::source_vm::record(job, rx, k, v);
        return false;
    }
    return crate::array_methods::set_or_throw(job, b, rx, k, v);
}

pub fn ask_last_index(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut rx: crate::value::Value) {
    
    if crate::regexp_object::template_layout(&*(job.heap), rx) {
        { let _a0 = { let _a1 = ((crate::value::id(rx)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.namespace_value; crate::array_methods::push_operand(job, _a0) };
        return;
    }
    { let _a2 = crate::regexp_object::last_index_key(&*(job.heap)); crate::regexp_object::get_key(job, b, rx, _a2) };
}

pub fn symbol_begin_render(job: &mut crate::source_vm::Job<'_>, at: i64) {
    job.frames[(at) as usize].pc = 10i64;
    job.frames[(at) as usize].index = 0i64;
    set_register(job, at, 0i64, 0i64);
}

pub fn advance_string_index(heap: &crate::source_vm::Heap, mut s: crate::value::Value, i: f64, unicode: bool) -> f64 {
    let mut h: crate::source_vm::Str = { let _a0 = ((crate::value::sid(s)) as i64); crate::source_vm::header(heap, _a0) };
    let mut len: i64 = ((h.len) as i64);
    if ((!(unicode) || !(h.wide)) || ((i + 1.0f64) >= ((len) as f64))) {
        return (i + 1.0f64);
    }
    return (({ let _a1 = ((i) as i64); crate::regexp_match::advance_index__u16(crate::source_vm::wide_run(heap, h), _a1, true) }) as f64);
}

pub fn string_replace_phase(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> bool {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    if (f.pc == 7i64) {
        return replace_scan(job, at, b);
    }
    if ((((job.operands).len() as i64) <= f.operand_base) || !(crate::value::is_number(f.output))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    match f.pc {
        0i64 => {
            let mut m: crate::value::Value = (job.operands).pop_checked();
            if { let _a0 = f.input; crate::regexp_object::is_regexp_answer(&*(job.heap), _a0, m) } {
                job.frames[(at) as usize].pc = 1i64;
                { let _a1 = f.input; crate::array_methods::get_named(job, b, _a1, b"flags" as &[u8]) };
            } else {
                { let _a2 = f.input; replace_ask_method(job, at, b, _a2) };
            }
        },
        1i64 => {
            if (crate::value::tag({ let _a3 = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize]; crate::source_vm::form_value(job.heap, _a3) }) <= 1i64) {
                crate::realm::type_error(job, b"RegExp flags are undefined or null" as &[u8]);
                return true;
            }
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            if !(has_unit(&*(job.heap), s, 103i64)) {
                crate::realm::type_error(job, b"replaceAll requires a global RegExp" as &[u8]);
                return true;
            }
            { let _a4 = f.input; replace_ask_method(job, at, b, _a4) };
        },
        2i64 => {
            let mut m: crate::value::Value = { let _a5 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a5) };
            if (crate::value::tag(m) <= 1i64) {
                replace_ask_text(job, at);
                return false;
            }
            if !(crate::function_calls::is_callable(&*(job.heap), m)) {
                crate::realm::type_error(job, b"Symbol.replace is not a function" as &[u8]);
                return true;
            }
            if (((crate::value::is_object(f.input) && crate::value::is_object(m)) && ({ let _a6 = ((crate::value::id(m)) as i64); crate::source_vm::node(&*(job.heap), _a6) }.kind == 4i8)) && ({ let _a7 = ((crate::value::id(m)) as i64); crate::realm::builtin_of(&*(job.heap), _a7) } == crate::realm::Builtin::RegExpPrototypeReplace)) {
                (job.frames).pop_nobc();
                { let _rn8 = (f.operand_base) as usize; (job.operands).truncate_checked(_rn8) };
                { let _a9 = f.input; let _a10 = f.receiver; let _a11 = f.callee; let _a12 = f.operand_base; push_symbol_replace(job, _a9, _a10, _a11, _a12) };
                return true;
            }
            job.frames[(at) as usize].pc = 3i64;
            { let _a13 = f.input; let _a14: [crate::value::Value; 2] = [f.receiver, f.callee]; crate::function_calls::call_accessor(job, m, _a13, &_a14[..]) };
        },
        3i64 => {
            { let _a15 = (job.operands).pop_checked(); crate::source_vm::finish_native(job, f, _a15) };
            return true;
        },
        4i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            job.frames[(at) as usize].receiver = s;
            job.frames[(at) as usize].pc = 5i64;
            { let _a16 = f.input; crate::array_methods::push_operand(job, _a16) };
        },
        5i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            job.frames[(at) as usize].input = s;
            if { let _a17 = f.callee; crate::function_calls::is_callable(&*(job.heap), _a17) } {
                replace_begin_scan(job, at);
            } else {
                job.frames[(at) as usize].pc = 6i64;
                { let _a18 = f.callee; crate::array_methods::push_operand(job, _a18) };
            }
        },
        6i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            job.frames[(at) as usize].callee = s;
            replace_begin_scan(job, at);
        },
        8i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if ((!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) || !({ let _a19 = crate::source_vm::str_len(&*(job.heap), s); replace_spend(job, at, _a19, true) })) {
                return true;
            }
            { let _a20 = f.index; replace_commit(job, at, b, _a20, s) };
            return true;
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return true;
        },
    }
    return false;
}

pub fn replace_scan(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> bool {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut s: crate::value::Value = f.receiver;
    let mut t: crate::value::Value = f.input;
    if (((((((!(crate::value::is_string(s)) || !(crate::value::is_string(t))) || !(crate::value::is_number(f.output))) || (f.index < 0i64)) || (f.index > (crate::source_vm::str_len(&*(job.heap), s)).wrapping_add(1i64))) || (f.argument_count < 0i64)) || (f.argument_count > crate::source_vm::str_len(&*(job.heap), s))) || (((job.operands).len() as i64) < f.operand_base)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    let (mut p, mut next) = { let _a0 = f.index; index_of(job.heap, s, t, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return true;
    }
    if (p == -2i64) {
        job.frames[(at) as usize].index = next;
        return true;
    }
    if (p < 0i64) {
        replace_finish(job, at);
        return true;
    }
    if !(replace_spend(job, at, 2i64, true)) {
        return true;
    }
    if { let _a1 = f.callee; crate::function_calls::is_callable(&*(job.heap), _a1) } {
        if !({ let _a2 = crate::source_vm::str_len(&*(job.heap), t); replace_spend(job, at, _a2, true) }) {
            return true;
        }
        job.frames[(at) as usize].index = p;
        job.frames[(at) as usize].pc = 8i64;
        { let _a3 = f.callee; let _a4 = crate::value::js_undefined(); let _a5: [crate::value::Value; 3] = [t, crate::value::number(((p) as f64)), s]; crate::function_calls::call_accessor(job, _a3, _a4, &_a5[..]) };
        return true;
    }
    let mut r: crate::value::Value = { let _a6 = f.callee; replacement_text(job, at, _a6, s, p, t, &[], false, &[], 0i64) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return true;
    }
    replace_commit(job, at, b, p, r);
    return true;
}

pub fn index_of(heap: &mut crate::source_vm::Heap, mut s: crate::value::Value, mut t: crate::value::Value, from: i64) -> (i64, i64) {
    let mut hs: crate::source_vm::Str = { let _a0 = ((crate::value::sid(s)) as i64); crate::source_vm::header(&*(heap), _a0) };
    let mut ht: crate::source_vm::Str = { let _a1 = ((crate::value::sid(t)) as i64); crate::source_vm::header(&*(heap), _a1) };
    let mut quantum: i64 = crate::gs_std_std::min__i64(scan_quantum(), ((heap.limits.work).wrapping_sub(heap.work)).wrapping_add(1i64));
    let mut p: i64 = -1i64;
    let mut next: i64 = from;
    let mut work: i64 = 0i64;
    if hs.wide {
        if ht.wide {
            { let (_ma2_0, _ma2_1, _ma2_2) = find_units__u16_u16(crate::source_vm::wide_run(&*(heap), hs), crate::source_vm::wide_run(&*(heap), ht), from, quantum); p = _ma2_0; next = _ma2_1; work = _ma2_2; }
        } else {
            { let (_ma3_0, _ma3_1, _ma3_2) = find_units__u16_u8(crate::source_vm::wide_run(&*(heap), hs), crate::source_vm::narrow_run(&*(heap), ht), from, quantum); p = _ma3_0; next = _ma3_1; work = _ma3_2; }
        }
    } else if ht.wide {
        { let (_ma4_0, _ma4_1, _ma4_2) = find_units__u8_u16(crate::source_vm::narrow_run(&*(heap), hs), crate::source_vm::wide_run(&*(heap), ht), from, quantum); p = _ma4_0; next = _ma4_1; work = _ma4_2; }
    } else {
        { let (_ma5_0, _ma5_1, _ma5_2) = find_units__u8_u8(crate::source_vm::narrow_run(&*(heap), hs), crate::source_vm::narrow_run(&*(heap), ht), from, quantum); p = _ma5_0; next = _ma5_1; work = _ma5_2; }
    }
    if !(crate::source_vm::charge(heap, work)) {
        return (-1i64, from);
    }
    return (p, next);
}

#[inline(always)]
pub const fn scan_quantum() -> i64 {
    return 65536i64;
}

pub fn find_units__u16_u16(hay: &[u16], needle: &[u16], from: i64, quantum: i64) -> (i64, i64, i64) {
    let mut n: i64 = ((hay).len() as i64);
    let mut m: i64 = ((needle).len() as i64);
    if ((from < 0i64) || (from > n)) {
        return (-1i64, from, 1i64);
    }
    if (m == 0i64) {
        return (from, from, 1i64);
    }
    let mut first: i64 = ((bbp_rt::idx_nobc(&(needle)[..], (0i64) as usize)) as i64);
    let mut work: i64 = 1i64;
    let mut i: i64 = from;
    while (m <= (n).wrapping_sub(i)) {
        if (work >= quantum) {
            return (-2i64, i, work);
        }
        work = (work).wrapping_add(1i64);
        let mut c: i64 = ((hay[(i) as usize]) as i64);
        if (c == first) {
            let mut j: i64 = 1i64;
            while (j < m) {
                let mut x: i64 = ((hay[((i).wrapping_add(j)) as usize]) as i64);
                let mut y: i64 = ((bbp_rt::idx_nobc(&(needle)[..], (j) as usize)) as i64);
                if (x != y) {
                    break;
                }
                j = (j).wrapping_add(1i64);
            }
            work = (work).wrapping_add((j).wrapping_sub(1i64));
            if (j == m) {
                return (i, i, work);
            }
        }
        i = (i).wrapping_add(1i64);
    }
    return (-1i64, i, work);
}

pub fn find_units__u16_u8(hay: &[u16], needle: &[u8], from: i64, quantum: i64) -> (i64, i64, i64) {
    let mut n: i64 = ((hay).len() as i64);
    let mut m: i64 = ((needle).len() as i64);
    if ((from < 0i64) || (from > n)) {
        return (-1i64, from, 1i64);
    }
    if (m == 0i64) {
        return (from, from, 1i64);
    }
    let mut first: i64 = ((bbp_rt::idx_nobc(&(needle)[..], (0i64) as usize)) as i64);
    let mut work: i64 = 1i64;
    let mut i: i64 = from;
    while (m <= (n).wrapping_sub(i)) {
        if (work >= quantum) {
            return (-2i64, i, work);
        }
        work = (work).wrapping_add(1i64);
        let mut c: i64 = ((hay[(i) as usize]) as i64);
        if (c == first) {
            let mut j: i64 = 1i64;
            while (j < m) {
                let mut x: i64 = ((hay[((i).wrapping_add(j)) as usize]) as i64);
                let mut y: i64 = ((bbp_rt::idx_nobc(&(needle)[..], (j) as usize)) as i64);
                if (x != y) {
                    break;
                }
                j = (j).wrapping_add(1i64);
            }
            work = (work).wrapping_add((j).wrapping_sub(1i64));
            if (j == m) {
                return (i, i, work);
            }
        }
        i = (i).wrapping_add(1i64);
    }
    return (-1i64, i, work);
}

pub fn find_units__u8_u16(hay: &[u8], needle: &[u16], from: i64, quantum: i64) -> (i64, i64, i64) {
    let mut n: i64 = ((hay).len() as i64);
    let mut m: i64 = ((needle).len() as i64);
    if ((from < 0i64) || (from > n)) {
        return (-1i64, from, 1i64);
    }
    if (m == 0i64) {
        return (from, from, 1i64);
    }
    let mut first: i64 = ((bbp_rt::idx_nobc(&(needle)[..], (0i64) as usize)) as i64);
    let mut work: i64 = 1i64;
    let mut i: i64 = from;
    while (m <= (n).wrapping_sub(i)) {
        if (work >= quantum) {
            return (-2i64, i, work);
        }
        work = (work).wrapping_add(1i64);
        let mut c: i64 = ((hay[(i) as usize]) as i64);
        if (c == first) {
            let mut j: i64 = 1i64;
            while (j < m) {
                let mut x: i64 = ((hay[((i).wrapping_add(j)) as usize]) as i64);
                let mut y: i64 = ((bbp_rt::idx_nobc(&(needle)[..], (j) as usize)) as i64);
                if (x != y) {
                    break;
                }
                j = (j).wrapping_add(1i64);
            }
            work = (work).wrapping_add((j).wrapping_sub(1i64));
            if (j == m) {
                return (i, i, work);
            }
        }
        i = (i).wrapping_add(1i64);
    }
    return (-1i64, i, work);
}

pub fn find_units__u8_u8(hay: &[u8], needle: &[u8], from: i64, quantum: i64) -> (i64, i64, i64) {
    let mut n: i64 = ((hay).len() as i64);
    let mut m: i64 = ((needle).len() as i64);
    if ((from < 0i64) || (from > n)) {
        return (-1i64, from, 1i64);
    }
    if (m == 0i64) {
        return (from, from, 1i64);
    }
    let mut first: i64 = ((bbp_rt::idx_nobc(&(needle)[..], (0i64) as usize)) as i64);
    let mut work: i64 = 1i64;
    let mut i: i64 = from;
    while (m <= (n).wrapping_sub(i)) {
        if (work >= quantum) {
            return (-2i64, i, work);
        }
        work = (work).wrapping_add(1i64);
        let mut c: i64 = ((hay[(i) as usize]) as i64);
        if (c == first) {
            let mut j: i64 = 1i64;
            while (j < m) {
                let mut x: i64 = ((hay[((i).wrapping_add(j)) as usize]) as i64);
                let mut y: i64 = ((bbp_rt::idx_nobc(&(needle)[..], (j) as usize)) as i64);
                if (x != y) {
                    break;
                }
                j = (j).wrapping_add(1i64);
            }
            work = (work).wrapping_add((j).wrapping_sub(1i64));
            if (j == m) {
                return (i, i, work);
            }
        }
        i = (i).wrapping_add(1i64);
    }
    return (-1i64, i, work);
}

pub fn replace_finish(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut s: crate::value::Value = f.receiver;
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), s);
    let mut next: i64 = f.argument_count;
    if ((next == 0i64) && (((job.operands).len() as i64) == f.operand_base)) {
        crate::source_vm::finish_native(job, f, s);
        return;
    }
    if !({ let _a0 = (len).wrapping_sub(next); replace_spend(job, at, _a0, true) }) {
        return;
    }
    if (len > next) {
        let mut piece: crate::value::Value = crate::regexp_object::substring(job.heap, s, next, len);
        if ((job.heap.fault != crate::source_vm::Fault::None) || !(crate::array_methods::push_operand(job, piece))) {
            return;
        }
    }
    let mut r: crate::value::Value = concat_pieces(job.heap, &(job.operands)[(f.operand_base) as usize..]);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::finish_native(job, f, r);
    }
}

pub fn replace_commit(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, p: i64, mut r: crate::value::Value) {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut s: crate::value::Value = f.receiver;
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), s);
    let mut m: i64 = { let _a0 = f.input; crate::source_vm::str_len(&*(job.heap), _a0) };
    let mut next: i64 = f.argument_count;
    if (((!(crate::value::is_string(s)) || !(crate::value::is_string(r))) || (p < next)) || ((p).wrapping_add(m) > len)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if !({ let _a1 = (p).wrapping_sub(next); replace_spend(job, at, _a1, true) }) {
        return;
    }
    if (p > next) {
        let mut piece: crate::value::Value = crate::regexp_object::substring(job.heap, s, next, p);
        if ((job.heap.fault != crate::source_vm::Fault::None) || !(crate::array_methods::push_operand(job, piece))) {
            return;
        }
    }
    if ((crate::source_vm::str_len(&*(job.heap), r) > 0i64) && !(crate::array_methods::push_operand(job, r))) {
        return;
    }
    { let _ix2 = (at) as usize; let _rhs3 = (p).wrapping_add(m); job.frames[_ix2].argument_count = _rhs3; }
    { let _ix4 = (at) as usize; let _rhs5 = if (b == crate::realm::Builtin::StringPrototypeReplaceAll) {
        (p).wrapping_add(crate::gs_std_std::max__i64(1i64, m))
    } else { (len).wrapping_add(1i64) }; job.frames[_ix4].index = _rhs5; }
    job.frames[(at) as usize].pc = 7i64;
}

pub fn replace_ask_method(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut search: crate::value::Value) {
    job.frames[(at) as usize].pc = 2i64;
    { let _a0 = crate::value::symbol_value(13i64); get_any(job, b, search, _a0) };
}

pub fn replace_ask_text(job: &mut crate::source_vm::Job<'_>, at: i64) {
    job.frames[(at) as usize].pc = 4i64;
    { let _a0 = job.frames[(at) as usize].receiver; crate::array_methods::push_operand(job, _a0) };
}

pub fn replace_begin_scan(job: &mut crate::source_vm::Job<'_>, at: i64) {
    job.frames[(at) as usize].pc = 7i64;
    job.frames[(at) as usize].index = 0i64;
    job.frames[(at) as usize].argument_count = 0i64;
}

pub fn replace_step(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin) {
    { let _a0 = (((job.frames).len() as i64)).wrapping_sub(1i64); replace_run(job, _a0, b) };
}

