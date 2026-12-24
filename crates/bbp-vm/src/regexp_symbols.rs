// Emitted from crates/big-boy-pants-js/src/regexp_symbols.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const dispatch_pc__Match: i64 = 0i64;
pub const dispatch_pc__Flags: i64 = 1i64;
pub const dispatch_pc__Method: i64 = 2i64;
pub const dispatch_pc__Delegate: i64 = 3i64;
pub const dispatch_pc__Text: i64 = 4i64;
pub const dispatch_pc__Created: i64 = 5i64;
pub const dispatch_pc__Invoke: i64 = 6i64;
pub const sym_pc__Input: i64 = 0i64;
pub const sym_pc__Constructor: i64 = 1i64;
pub const sym_pc__Species: i64 = 2i64;
pub const sym_pc__Flags: i64 = 3i64;
pub const sym_pc__Created: i64 = 4i64;
pub const sym_pc__CopyIndex: i64 = 5i64;
pub const sym_pc__CopySet: i64 = 6i64;
pub const sym_pc__Reset: i64 = 7i64;
pub const sym_pc__Exec: i64 = 8i64;
pub const sym_pc__ExecResult: i64 = 9i64;
pub const sym_pc__LastIndex: i64 = 10i64;
pub const sym_pc__MatchText: i64 = 11i64;
pub const sym_pc__Advance: i64 = 12i64;
pub const sym_pc__AdvanceSet: i64 = 13i64;
pub const sym_pc__SearchSaved: i64 = 14i64;
pub const sym_pc__SearchZero: i64 = 15i64;
pub const sym_pc__SearchCurrent: i64 = 16i64;
pub const sym_pc__SearchRestore: i64 = 17i64;
pub const sym_pc__SearchIndex: i64 = 18i64;
pub const sym_pc__SplitLimit: i64 = 19i64;
pub const sym_pc__SplitLoop: i64 = 20i64;
pub const sym_pc__SplitSet: i64 = 21i64;
pub const sym_pc__SplitEnd: i64 = 22i64;
pub const sym_pc__SplitLength: i64 = 23i64;
pub const sym_pc__SplitCapture: i64 = 24i64;
pub const sym_reg__Out: i64 = 0i64;
pub const sym_reg__Result: i64 = 1i64;
pub const sym_reg__P: i64 = 2i64;
pub const sym_reg__Q: i64 = 3i64;
pub const sym_reg__Captures: i64 = 4i64;
pub const sym_reg__Capture: i64 = 5i64;

pub fn symbols_native(mut b: crate::realm::Builtin) -> bool {
    return (((((string_symbol(b) || (b == crate::realm::Builtin::RegExpPrototypeMatch)) || (b == crate::realm::Builtin::RegExpPrototypeMatchAll)) || (b == crate::realm::Builtin::RegExpPrototypeSearch)) || (b == crate::realm::Builtin::RegExpPrototypeSplit)) || (b == crate::realm::Builtin::RegExpStringIteratorPrototypeNext));
}

#[inline(always)]
pub fn string_symbol(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::StringPrototypeMatch) || (b == crate::realm::Builtin::StringPrototypeMatchAll)) || (b == crate::realm::Builtin::StringPrototypeSearch));
}

#[inline(always)]
pub const fn sym_registers() -> i64 {
    return 6i64;
}

pub fn start_symbols(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    let mut o: crate::value::Value = crate::source_vm::form_value(job.heap, receiver);
    let mut first: crate::value::Value = { let _a0 = crate::realm::arg(args, 0i64); crate::source_vm::form_value(job.heap, _a0) };
    let mut second: crate::value::Value = { let _a1 = crate::realm::arg(args, 1i64); crate::source_vm::form_value(job.heap, _a1) };
    if string_symbol(b) {
        start_dispatch(job, b, o, first, base);
        return;
    }
    if (b == crate::realm::Builtin::RegExpStringIteratorPrototypeNext) {
        start_next(job, o, base);
        return;
    }
    let mut at: i64 = push_symbol(job, b, o, first, second, base);
    if (at >= 0i64) {
        symbols_run(job, at, b);
    }
}

pub fn start_dispatch(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut o: crate::value::Value, mut regexp: crate::value::Value, base: i64) {
    
    if (crate::value::tag(o) <= 1i64) {
        { let _a0 = if (b == crate::realm::Builtin::StringPrototypeMatch) {
            b"String.prototype.match called on null or undefined" as &[u8]
        } else if (b == crate::realm::Builtin::StringPrototypeMatchAll) {
            b"String.prototype.matchAll called on null or undefined" as &[u8]
        } else { b"String.prototype.search called on null or undefined" as &[u8] }; crate::realm::type_error(job, _a0) };
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv1 = crate::source_vm::Frame { function: -1i64, pc: 2i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: o, argument_count: 0i64, input: regexp, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::RegExp { which: b, }, }; (job.frames).push(_pv1) };
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (crate::value::tag(regexp) <= 1i64) {
        job.frames[(at) as usize].pc = 4i64;
        crate::array_methods::push_operand(job, o);
    } else if ((b == crate::realm::Builtin::StringPrototypeMatchAll) && crate::value::is_object(regexp)) {
        job.frames[(at) as usize].pc = 0i64;
        crate::regexp_object::start_is_regexp(job, b, regexp);
    } else {
        { let _a2 = dispatch_symbol(b); crate::regexp_replace::get_any(job, b, regexp, _a2) };
    }
    symbols_run(job, at, b);
}

pub fn dispatch_symbol(mut b: crate::realm::Builtin) -> crate::value::Value {
    let mut s: i64 = if (b == crate::realm::Builtin::StringPrototypeMatch) {
        10i64
    } else if (b == crate::realm::Builtin::StringPrototypeMatchAll) {
        11i64
    } else { 12i64 };
    return crate::value::symbol_value(((((s) as u32)) as i64));
}

pub fn symbols_run(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    let mut n: i64 = 0i64;
    while (((job.heap.fault == crate::source_vm::Fault::None) && ((((job.frames).len() as i64)).wrapping_sub(1i64) == at)) && (n < crate::regexp_replace::replace_chain())) {
        let mut done: bool = if string_symbol(b) {
            dispatch_phase(job, at, b)
        } else { symbol_phase(job, at, b) };
        if done {
            return;
        }
        n = (n).wrapping_add(1i64);
    }
}

pub fn dispatch_phase(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> bool {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    if (((job.operands).len() as i64) != (f.operand_base).wrapping_add(1i64)) {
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
                job.frames[(at) as usize].pc = 2i64;
                { let _a2 = f.input; let _a3 = dispatch_symbol(b); crate::regexp_replace::get_any(job, b, _a2, _a3) };
            }
        },
        1i64 => {
            if (crate::value::tag({ let _a4 = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize]; crate::source_vm::form_value(job.heap, _a4) }) <= 1i64) {
                crate::realm::type_error(job, b"RegExp flags are undefined or null" as &[u8]);
                return true;
            }
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            if !(crate::regexp_replace::has_unit(&*(job.heap), s, 103i64)) {
                crate::realm::type_error(job, b"matchAll requires a global RegExp" as &[u8]);
                return true;
            }
            job.frames[(at) as usize].pc = 2i64;
            { let _a5 = f.input; let _a6 = dispatch_symbol(b); crate::regexp_replace::get_any(job, b, _a5, _a6) };
        },
        2i64 => {
            let mut m: crate::value::Value = { let _a7 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a7) };
            if (crate::value::tag(m) <= 1i64) {
                job.frames[(at) as usize].pc = 4i64;
                { let _a8 = f.receiver; crate::array_methods::push_operand(job, _a8) };
                return false;
            }
            if !(crate::function_calls::is_callable(&*(job.heap), m)) {
                dispatch_not_callable(job, b);
                return true;
            }
            if (crate::value::is_object(f.input) && { let _a9 = dispatch_method(b); crate::collections::builtin_is(&*(job.heap), m, _a9) }) {
                { let _a10 = dispatch_method(b); let _a11 = f.input; let _a12 = f.receiver; let _a13 = crate::value::js_undefined(); symbol_takeover(job, at, _a10, _a11, _a12, _a13) };
                return true;
            }
            job.frames[(at) as usize].pc = 3i64;
            { let _a14 = f.input; let _a15: [crate::value::Value; 1] = [f.receiver]; crate::function_calls::call_accessor(job, m, _a14, &_a15[..]) };
        },
        3i64 => {
            { let _a16 = (job.operands).pop_checked(); crate::source_vm::finish_native(job, f, _a16) };
            return true;
        },
        4i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            job.frames[(at) as usize].receiver = s;
            job.frames[(at) as usize].pc = 5i64;
            let mut flags: crate::value::Value = if (b == crate::realm::Builtin::StringPrototypeMatchAll) {
                crate::source_vm::key_named(job.heap, b"g" as &[u8])
            } else { crate::value::js_undefined() };
            if ((((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a17 = crate::value::object(crate::realm::regexp_row()); crate::array_methods::push_operand(job, _a17) })) || !({ let _a18 = f.input; crate::array_methods::push_operand(job, _a18) })) || !(crate::array_methods::push_operand(job, flags))) {
                return true;
            }
            { let _a19 = crate::value::js_hole(); crate::source_vm::construct(job, 2i64, _a19) };
        },
        5i64 => {
            let mut rx: crate::value::Value = (job.operands).pop_checked();
            if (!(crate::value::is_object(rx)) || !(crate::value::is_string(f.receiver))) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            job.frames[(at) as usize].callee = rx;
            job.frames[(at) as usize].pc = 6i64;
            { let _a20 = dispatch_symbol(b); crate::regexp_object::get_key(job, b, rx, _a20) };
        },
        6i64 => {
            let mut m: crate::value::Value = { let _a21 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a21) };
            if (!(crate::value::is_object(f.callee)) || !(crate::value::is_string(f.receiver))) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            if !(crate::function_calls::is_callable(&*(job.heap), m)) {
                dispatch_not_callable(job, b);
                return true;
            }
            if { let _a22 = dispatch_method(b); crate::collections::builtin_is(&*(job.heap), m, _a22) } {
                { let _a23 = dispatch_method(b); let _a24 = f.callee; let _a25 = f.receiver; let _a26 = crate::value::js_undefined(); symbol_takeover(job, at, _a23, _a24, _a25, _a26) };
                return true;
            }
            job.frames[(at) as usize].pc = 3i64;
            { let _a27 = f.callee; let _a28: [crate::value::Value; 1] = [f.receiver]; crate::function_calls::call_accessor(job, m, _a27, &_a28[..]) };
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return true;
        },
    }
    return false;
}

pub fn dispatch_not_callable(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin) {
    { let _a0 = if (b == crate::realm::Builtin::StringPrototypeMatch) {
        b"Symbol.match is not a function" as &[u8]
    } else if (b == crate::realm::Builtin::StringPrototypeMatchAll) {
        b"Symbol.matchAll is not a function" as &[u8]
    } else { b"Symbol.search is not a function" as &[u8] }; crate::realm::type_error(job, _a0) };
}

pub fn dispatch_method(mut b: crate::realm::Builtin) -> crate::realm::Builtin {
    return if (b == crate::realm::Builtin::StringPrototypeMatch) {
        crate::realm::Builtin::RegExpPrototypeMatch
    } else if (b == crate::realm::Builtin::StringPrototypeMatchAll) {
        crate::realm::Builtin::RegExpPrototypeMatchAll
    } else { crate::realm::Builtin::RegExpPrototypeSearch };
}

pub fn symbol_takeover(job: &mut crate::source_vm::Job<'_>, at: i64, mut which: crate::realm::Builtin, mut rx: crate::value::Value, mut string: crate::value::Value, mut limit: crate::value::Value) {
    let mut base: i64 = job.frames[(at) as usize].operand_base;
    (job.frames).pop_nobc();
    (job.operands).truncate_checked((base) as usize);
    push_symbol(job, which, rx, string, limit, base);
}

pub fn push_symbol(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut rx: crate::value::Value, mut string: crate::value::Value, mut limit: crate::value::Value, base: i64) -> i64 {
    if !(crate::value::is_object(rx)) {
        crate::realm::type_error(job, match b {
            crate::realm::Builtin::RegExpPrototypeMatch => b"RegExp.prototype[Symbol.match] called on a non-object" as &[u8],
            crate::realm::Builtin::RegExpPrototypeMatchAll => b"RegExp.prototype[Symbol.matchAll] called on a non-object" as &[u8],
            crate::realm::Builtin::RegExpPrototypeSearch => b"RegExp.prototype[Symbol.search] called on a non-object" as &[u8],
            _ => b"RegExp.prototype[Symbol.split] called on a non-object" as &[u8],
        });
        return -1i64;
    }
    let mut at: i64 = symbol_frame(job, b, rx, string, limit, base);
    if ((at < 0i64) || !(crate::array_methods::push_operand(job, string))) {
        return -1i64;
    }
    return at;
}

pub fn symbol_frame(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut rx: crate::value::Value, mut input: crate::value::Value, mut callee: crate::value::Value, base: i64) -> i64 {
    
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return -1i64;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: callee, receiver: rx, argument_count: 0i64, input: input, output: crate::value::number(0.0f64), index: 0i64, native: crate::source_vm::Native::RegExp { which: b, }, }; (job.frames).push(_pv0) };
    for r in 0i64..(sym_registers()) {
        if !({ let _a1 = if (r >= 2i64) {
            crate::value::number(0.0f64)
        } else { crate::value::js_undefined() }; crate::array_methods::push_operand(job, _a1) }) {
            return -1i64;
        }
    }
    return (((job.frames).len() as i64)).wrapping_sub(1i64);
}

pub fn symbol_phase(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> bool {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut top: i64 = (f.operand_base).wrapping_add(sym_registers());
    if (((((!(crate::value::is_number(f.output)) || !(crate::value::is_object(f.receiver))) || (f.index < 0i64)) || (f.index > 3i64)) || (f.argument_count < 0i64)) || (((job.operands).len() as i64) < top)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    if ((f.pc > 0i64) && !(crate::value::is_string(f.input))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    if (f.pc == 20i64) {
        if (((job.operands).len() as i64) != top) {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return true;
        }
        return split_loop(job, at, b);
    }
    if (((job.operands).len() as i64) != (top).wrapping_add(1i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    let mut rx: crate::value::Value = f.receiver;
    let mut s: crate::value::Value = f.input;
    match f.pc {
        0i64 => {
            let (mut ready, mut text) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            job.frames[(at) as usize].input = text;
            if (b == crate::realm::Builtin::RegExpPrototypeMatch) {
                job.frames[(at) as usize].pc = 3i64;
                crate::array_methods::get_named(job, b, rx, b"flags" as &[u8]);
            } else if (b == crate::realm::Builtin::RegExpPrototypeSearch) {
                job.frames[(at) as usize].pc = 14i64;
                crate::regexp_replace::ask_last_index(job, b, rx);
            } else if ((b == crate::realm::Builtin::RegExpPrototypeMatchAll) || (b == crate::realm::Builtin::RegExpPrototypeSplit)) {
                job.frames[(at) as usize].pc = 1i64;
                crate::array_methods::get_named(job, b, rx, b"constructor" as &[u8]);
            } else {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
        },
        1i64 => {
            let mut c: crate::value::Value = { let _a0 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a0) };
            if crate::value::is_undefined(c) {
                { let _a1 = crate::value::object(crate::realm::regexp_row()); sym_put(job, at, 0i64, _a1) };
                sym_ask_flags(job, at, b);
                return false;
            }
            if !(crate::value::is_object(c)) {
                crate::realm::type_error(job, b"RegExp constructor is not an object" as &[u8]);
                return true;
            }
            job.frames[(at) as usize].pc = 2i64;
            { let _a2 = crate::value::symbol_value(8i64); crate::regexp_object::get_key(job, b, c, _a2) };
        },
        2i64 => {
            let mut c: crate::value::Value = { let _a3 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a3) };
            if (crate::value::tag(c) <= 1i64) {
                { let _a4 = crate::value::object(crate::realm::regexp_row()); sym_put(job, at, 0i64, _a4) };
            } else if !(crate::function_calls::is_constructor(&*(job.heap), c)) {
                crate::realm::type_error(job, b"RegExp species is not a constructor" as &[u8]);
                return true;
            } else {
                sym_put(job, at, 0i64, c);
            }
            sym_ask_flags(job, at, b);
        },
        3i64 => {
            let (mut ready, mut flags) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            let mut bits: i64 = (if crate::regexp_replace::has_unit(&*(job.heap), flags, 103i64) {
                1i64
            } else { 0i64 } | if (crate::regexp_replace::has_unit(&*(job.heap), flags, 117i64) || crate::regexp_replace::has_unit(&*(job.heap), flags, 118i64)) {
                2i64
            } else { 0i64 });
            job.frames[(at) as usize].index = bits;
            if (b == crate::realm::Builtin::RegExpPrototypeMatch) {
                if ((bits & 1i64) == 0i64) {
                    sym_ask_exec(job, at, b);
                    return false;
                }
                let mut a: crate::value::Value = crate::regexp_object::new_array(job.heap, &[]);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return true;
                }
                sym_put(job, at, 0i64, a);
                if (!({ let _a5 = crate::value::number(0.0f64); put_index(job, at, b, rx, _a5, 7i64) }) && (job.heap.fault == crate::source_vm::Fault::None)) {
                    sym_ask_exec(job, at, b);
                }
                return false;
            }
            let mut c: crate::value::Value = sym_get(&*(job), at, 0i64);
            if !(crate::value::is_object(c)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            let mut given: crate::value::Value = flags;
            if ((b == crate::realm::Builtin::RegExpPrototypeSplit) && !(crate::regexp_replace::has_unit(&*(job.heap), flags, 121i64))) {
                if !({ let _a6 = (crate::source_vm::str_len(&*(job.heap), flags)).wrapping_add(1i64); crate::source_vm::charge(job.heap, _a6) }) {
                    return true;
                }
                let mut y: crate::value::Value = crate::source_vm::key_named(job.heap, b"y" as &[u8]);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return true;
                }
                given = { let _a7: [crate::value::Value; 2] = [flags, y]; crate::regexp_replace::concat_pieces(job.heap, &_a7[..]) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return true;
                }
            }
            { let _a8 = crate::value::js_undefined(); sym_put(job, at, 0i64, _a8) };
            job.frames[(at) as usize].pc = 4i64;
            if ((!(crate::array_methods::push_operand(job, c)) || !(crate::array_methods::push_operand(job, rx))) || !(crate::array_methods::push_operand(job, given))) {
                return true;
            }
            { let _a9 = crate::value::js_hole(); crate::source_vm::construct(job, 2i64, _a9) };
        },
        4i64 => {
            let mut m: crate::value::Value = (job.operands).pop_checked();
            if !(crate::value::is_object(m)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            if (b == crate::realm::Builtin::RegExpPrototypeMatchAll) {
                job.frames[(at) as usize].callee = m;
                job.frames[(at) as usize].pc = 5i64;
                crate::regexp_replace::ask_last_index(job, b, rx);
                return false;
            }
            let mut a: crate::value::Value = crate::regexp_object::new_array(job.heap, &[]);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return true;
            }
            sym_put(job, at, 0i64, a);
            job.frames[(at) as usize].receiver = m;
            job.frames[(at) as usize].pc = 19i64;
            { let _a10 = f.callee; crate::array_methods::push_operand(job, _a10) };
        },
        5i64 => {
            let (mut last, mut done) = crate::array_methods::length_value(job, b);
            if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            if !(crate::value::is_object(f.callee)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            if (!({ let _a11 = f.callee; let _a12 = crate::value::number(last); put_index(job, at, b, _a11, _a12, 6i64) }) && (job.heap.fault == crate::source_vm::Fault::None)) {
                sym_iterator(job, at);
                return true;
            }
        },
        6i64 => {
            (job.operands).pop_checked();
            sym_iterator(job, at);
            return true;
        },
        7i64 | 21i64 | 15i64 => {
            (job.operands).pop_checked();
            sym_ask_exec(job, at, b);
        },
        8i64 => {
            let mut e: crate::value::Value = { let _a13 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a13) };
            if (crate::function_calls::is_callable(&*(job.heap), e) && !(crate::regexp_object::builtin_exec_function(&*(job.heap), e))) {
                job.frames[(at) as usize].pc = 9i64;
                { let _a14: [crate::value::Value; 1] = [s]; crate::function_calls::call_accessor(job, e, rx, &_a14[..]) };
                return false;
            }
            if !(crate::regexp_object::is_regexp_object(&*(job.heap), rx)) {
                crate::realm::type_error(job, b"RegExp exec method called on an object that is not a RegExp" as &[u8]);
                return true;
            }
            job.frames[(at) as usize].pc = 10i64;
            crate::regexp_replace::ask_last_index(job, b, rx);
        },
        10i64 => {
            let (mut last, mut done) = crate::array_methods::length_value(job, b);
            if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            if !(crate::regexp_object::is_regexp_object(&*(job.heap), rx)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            let mut r: crate::value::Value = crate::regexp_object::builtin_exec(job, b, rx, s, last);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return true;
            }
            job.frames[(at) as usize].pc = 9i64;
            crate::array_methods::push_operand(job, r);
            return true;
        },
        9i64 => {
            let mut r: crate::value::Value = { let _a15 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a15) };
            if (!(crate::value::is_null(r)) && !(crate::value::is_object(r))) {
                crate::realm::type_error(job, b"RegExp exec method returned something other than an object or null" as &[u8]);
                return true;
            }
            return exec_result(job, at, b, r);
        },
        11i64 => {
            let (mut ready, mut text) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            if ((b == crate::realm::Builtin::RegExpPrototypeMatch) && !(sym_append(job, at, text))) {
                return true;
            }
            if (crate::source_vm::str_len(&*(job.heap), text) > 0i64) {
                if (b == crate::realm::Builtin::RegExpStringIteratorPrototypeNext) {
                    { let _a16 = sym_get(&*(job), at, 1i64); next_answer(job, at, _a16, false) };
                    return true;
                }
                sym_ask_exec(job, at, b);
                return false;
            }
            job.frames[(at) as usize].pc = 12i64;
            crate::regexp_replace::ask_last_index(job, b, rx);
        },
        12i64 => {
            let (mut last, mut done) = crate::array_methods::length_value(job, b);
            if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            let mut next: f64 = { let _a17 = ((f.index & 2i64) != 0i64); crate::regexp_replace::advance_string_index(&*(job.heap), s, last, _a17) };
            if ({ let _a18 = crate::value::number(next); put_index(job, at, b, rx, _a18, 13i64) } || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            return after_advance(job, at, b);
        },
        13i64 => {
            (job.operands).pop_checked();
            return after_advance(job, at, b);
        },
        14i64 => {
            let mut previous: crate::value::Value = (job.operands).pop_checked();
            sym_put(job, at, 0i64, previous);
            if { let _a19 = crate::value::number(0.0f64); crate::source_vm::same_value(job.heap, previous, _a19) } {
                sym_ask_exec(job, at, b);
                return false;
            }
            if (!({ let _a20 = crate::value::number(0.0f64); put_index(job, at, b, rx, _a20, 15i64) }) && (job.heap.fault == crate::source_vm::Fault::None)) {
                sym_ask_exec(job, at, b);
            }
        },
        16i64 => {
            let mut current: crate::value::Value = (job.operands).pop_checked();
            let mut previous: crate::value::Value = sym_get(&*(job), at, 0i64);
            if crate::source_vm::same_value(job.heap, current, previous) {
                search_answer(job, at, b);
                return false;
            }
            if (!(put_index(job, at, b, rx, previous, 17i64)) && (job.heap.fault == crate::source_vm::Fault::None)) {
                search_answer(job, at, b);
            }
        },
        17i64 => {
            (job.operands).pop_checked();
            search_answer(job, at, b);
        },
        18i64 => {
            { let _a21 = (job.operands).pop_checked(); sym_answer(job, at, _a21) };
            return true;
        },
        19i64 => {
            let mut lim: f64 = 4294967295.0f64;
            if crate::value::is_undefined(f.callee) {
                (job.operands).pop_checked();
            } else {
                let (mut n, mut done) = crate::regexp_replace::number_value(job, b);
                if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                    return true;
                }
                lim = ((crate::source_vm::to_uint32(n)) as f64);
            }
            { let _ix22 = (at) as usize; let _rhs23 = crate::value::number(lim); job.frames[_ix22].callee = _rhs23; }
            if (lim == 0.0f64) {
                { let _a24 = sym_get(&*(job), at, 0i64); sym_answer(job, at, _a24) };
                return true;
            }
            if (crate::source_vm::str_len(&*(job.heap), s) == 0i64) {
                sym_ask_exec(job, at, b);
                return false;
            }
            { let _a25 = crate::value::number(0.0f64); sym_put(job, at, 2i64, _a25) };
            { let _a26 = crate::value::number(0.0f64); sym_put(job, at, 3i64, _a26) };
            job.frames[(at) as usize].pc = 20i64;
        },
        22i64 => {
            let (mut last, mut done) = crate::array_methods::length_value(job, b);
            if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            let mut p: i64 = sym_number(job, at, 2i64);
            let mut q: i64 = sym_number(job, at, 3i64);
            let mut size: i64 = crate::source_vm::str_len(&*(job.heap), s);
            if ((((job.heap.fault != crate::source_vm::Fault::None) || (p < 0i64)) || (p > q)) || (q >= size)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return true;
            }
            let mut e: f64 = crate::gs_std_std::min__f64(last, ((size) as f64));
            if (e == ((p) as f64)) {
                let mut next: f64 = { let _a27 = ((q) as f64); let _a28 = ((f.index & 2i64) != 0i64); crate::regexp_replace::advance_string_index(&*(job.heap), s, _a27, _a28) };
                { let _a29 = crate::value::number(next); sym_put(job, at, 3i64, _a29) };
                job.frames[(at) as usize].pc = 20i64;
                return false;
            }
            let mut piece: crate::value::Value = crate::regexp_object::substring(job.heap, s, p, q);
            if ((job.heap.fault != crate::source_vm::Fault::None) || !(sym_append(job, at, piece))) {
                return true;
            }
            if split_full(&*(job), at) {
                { let _a30 = sym_get(&*(job), at, 0i64); sym_answer(job, at, _a30) };
                return true;
            }
            { let _a31 = crate::value::number(e); sym_put(job, at, 2i64, _a31) };
            job.frames[(at) as usize].pc = 23i64;
            { let _a32 = sym_get(&*(job), at, 1i64); crate::array_methods::get_named(job, b, _a32, b"length" as &[u8]) };
            return true;
        },
        23i64 => {
            let (mut n, mut done) = crate::array_methods::length_value(job, b);
            if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return true;
            }
            { let _a33 = crate::value::number(if (n >= 1.0f64) {
                (n - 1.0f64)
            } else { 0.0f64 }); sym_put(job, at, 4i64, _a33) };
            { let _a34 = crate::value::number(1.0f64); sym_put(job, at, 5i64, _a34) };
            return split_capture(job, at, b);
        },
        24i64 => {
            let mut v: crate::value::Value = (job.operands).pop_checked();
            let mut i: i64 = sym_number(job, at, 5i64);
            if ((job.heap.fault != crate::source_vm::Fault::None) || !(sym_append(job, at, v))) {
                return true;
            }
            if split_full(&*(job), at) {
                { let _a35 = sym_get(&*(job), at, 0i64); sym_answer(job, at, _a35) };
                return true;
            }
            { let _a36 = crate::value::number((((i).wrapping_add(1i64)) as f64)); sym_put(job, at, 5i64, _a36) };
            split_capture(job, at, b);
            return true;
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return true;
        },
    }
    return false;
}

pub fn split_loop(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> bool {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut p: i64 = sym_number(job, at, 2i64);
    let mut q: i64 = sym_number(job, at, 3i64);
    let mut size: i64 = { let _a0 = f.input; crate::source_vm::str_len(&*(job.heap), _a0) };
    if ((((job.heap.fault != crate::source_vm::Fault::None) || (p > q)) || (q > size)) || !(crate::value::is_number(f.callee))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    if (q < size) {
        if (!({ let _a1 = f.receiver; let _a2 = crate::value::number(((q) as f64)); put_index(job, at, b, _a1, _a2, 21i64) }) && (job.heap.fault == crate::source_vm::Fault::None)) {
            sym_ask_exec(job, at, b);
        }
        return false;
    }
    let mut piece: crate::value::Value = { let _a3 = f.input; crate::regexp_object::substring(job.heap, _a3, p, size) };
    if ((job.heap.fault != crate::source_vm::Fault::None) || !(sym_append(job, at, piece))) {
        return true;
    }
    { let _a4 = sym_get(&*(job), at, 0i64); sym_answer(job, at, _a4) };
    return true;
}

pub fn sym_number(job: &mut crate::source_vm::Job<'_>, at: i64, r: i64) -> i64 {
    let mut v: crate::value::Value = sym_get(&*(job), at, r);
    if (!(crate::value::is_number(v)) || !((crate::value::num(v) >= 0.0f64))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return -1i64;
    }
    return ((crate::value::num(v)) as i64);
}

#[inline(always)]
pub fn sym_get(job: &crate::source_vm::Job<'_>, at: i64, r: i64) -> crate::value::Value {
    return job.operands[((job.frames[(at) as usize].operand_base).wrapping_add(r)) as usize];
}

pub fn put_index(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut o: crate::value::Value, mut v: crate::value::Value, pc: i64) -> bool {
    job.frames[(at) as usize].pc = pc;
    return crate::regexp_replace::put_last_index_value(job, b, o, v);
}

pub fn sym_ask_exec(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    if !(crate::regexp_replace::replace_spend(job, at, 1i64, true)) {
        return;
    }
    job.frames[(at) as usize].pc = 8i64;
    { let _a0 = job.frames[(at) as usize].receiver; crate::array_methods::get_named(job, b, _a0, b"exec" as &[u8]) };
}

pub fn sym_append(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value) -> bool {
    
    let mut a: crate::value::Value = sym_get(&*(job), at, 0i64);
    let mut n: i64 = job.frames[(at) as usize].argument_count;
    if (((!(crate::value::is_object(a)) || ({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 1i8)) || (n < 0i64)) || (n >= 4294967295i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    if (!({ let _a1 = (1i64).wrapping_add(crate::source_vm::str_len(&*(job.heap), v)); crate::regexp_replace::replace_spend(job, at, _a1, true) }) || !(crate::source_vm::set_element(job.heap, a, n, v))) {
        return false;
    }
    { let _ix2 = (at) as usize; let _rhs3 = (n).wrapping_add(1i64); job.frames[_ix2].argument_count = _rhs3; }
    return true;
}

pub fn sym_answer(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value) {
    if (job.heap.fault == crate::source_vm::Fault::None) {
        { let _a0 = job.frames[(at) as usize]; crate::source_vm::finish_native(job, _a0, v) };
    }
}

#[inline(always)]
pub fn sym_put(job: &mut crate::source_vm::Job<'_>, at: i64, r: i64, mut v: crate::value::Value) {
    { let _ix0 = ((job.frames[(at) as usize].operand_base).wrapping_add(r)) as usize; let _rhs1 = v; job.operands[_ix0] = _rhs1; }
}

pub fn sym_ask_flags(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    job.frames[(at) as usize].pc = 3i64;
    { let _a0 = job.frames[(at) as usize].receiver; crate::array_methods::get_named(job, b, _a0, b"flags" as &[u8]) };
}

pub fn sym_iterator(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    if (!(crate::value::is_object(f.callee)) || !(crate::value::is_string(f.input))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut it: crate::value::Value = { let _a0 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 23i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 9u32, length: ((f.index) as u32), start: 0u32, count: 0u32, value: f.callee, namespace_value: f.input, }, crate::source_vm::object_link(crate::realm::regexp_string_iterator_prototype_row())); crate::source_vm::allocate(job.heap, _a0) };
    sym_answer(job, at, it);
}

pub fn exec_result(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut r: crate::value::Value) -> bool {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut global: bool = ((f.index & 1i64) != 0i64);
    match b {
        crate::realm::Builtin::RegExpPrototypeMatch => {
            if crate::value::is_null(r) {
                { let _a0 = if (global && (f.argument_count > 0i64)) {
                    sym_get(&*(job), at, 0i64)
                } else { crate::value::js_null() }; sym_answer(job, at, _a0) };
                return true;
            }
            if !(global) {
                sym_answer(job, at, r);
                return true;
            }
            sym_ask_text(job, at, b, r);
        },
        crate::realm::Builtin::RegExpPrototypeSearch => {
            sym_put(job, at, 1i64, r);
            job.frames[(at) as usize].pc = 16i64;
            { let _a1 = f.receiver; crate::regexp_replace::ask_last_index(job, b, _a1) };
        },
        crate::realm::Builtin::RegExpPrototypeSplit => {
            let mut size: i64 = { let _a2 = f.input; crate::source_vm::str_len(&*(job.heap), _a2) };
            if (size == 0i64) {
                if (crate::value::is_null(r) && !({ let _a3 = f.input; sym_append(job, at, _a3) })) {
                    return true;
                }
                { let _a4 = sym_get(&*(job), at, 0i64); sym_answer(job, at, _a4) };
                return true;
            }
            if crate::value::is_null(r) {
                let mut q: i64 = sym_number(job, at, 3i64);
                if ((job.heap.fault != crate::source_vm::Fault::None) || (q >= size)) {
                    job.heap.fault = crate::source_vm::Fault::InvalidState;
                    return true;
                }
                let mut next: f64 = { let _a5 = f.input; let _a6 = ((q) as f64); let _a7 = ((f.index & 2i64) != 0i64); crate::regexp_replace::advance_string_index(&*(job.heap), _a5, _a6, _a7) };
                { let _a8 = crate::value::number(next); sym_put(job, at, 3i64, _a8) };
                job.frames[(at) as usize].pc = 20i64;
                return false;
            }
            sym_put(job, at, 1i64, r);
            job.frames[(at) as usize].pc = 22i64;
            { let _a9 = f.receiver; crate::regexp_replace::ask_last_index(job, b, _a9) };
        },
        crate::realm::Builtin::RegExpStringIteratorPrototypeNext => {
            if crate::value::is_null(r) {
                { let _a10 = crate::value::js_undefined(); next_answer(job, at, _a10, true) };
                return true;
            }
            if !(global) {
                next_answer(job, at, r, false);
                return true;
            }
            sym_put(job, at, 1i64, r);
            sym_ask_text(job, at, b, r);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return true;
        },
    }
    return false;
}

pub fn sym_ask_text(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut r: crate::value::Value) {
    let mut k: crate::value::Value = crate::source_vm::index_key(job.heap, 0i64);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    job.frames[(at) as usize].pc = 11i64;
    crate::regexp_object::get_key(job, b, r, k);
}

pub fn next_answer(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value, done: bool) {
    
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    if !({ let _a0 = f.callee; regexp_string_cursor(&*(job.heap), _a0) }) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if (done || ((f.index & 1i64) == 0i64)) {
        if !({ let _a1 = ((crate::value::id(f.callee)) as i64); crate::source_vm::writable(&*(job), _a1) }) {
            { let _a2 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a2, b"an iterator's position" as &[u8]) };
            return;
        }
        { let _a3 = ((crate::value::id(f.callee)) as i64); crate::source_vm::node_mut(job.heap, _a3) }.value = crate::value::js_undefined();
        { let _a4 = ((crate::value::id(f.callee)) as i64); crate::source_vm::node_mut(job.heap, _a4) }.namespace_value = crate::value::js_null();
    }
    let mut r: crate::value::Value = crate::continuations::iter_result(job, v, done);
    sym_answer(job, at, r);
}

pub fn regexp_string_cursor(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return (((crate::value::is_object(v) && (((crate::value::id(v)) as i64) < ((heap.nodes).len() as i64))) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) }.kind == 23i8)) && ({ let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a1) }.function == 9u32));
}

pub fn after_advance(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> bool {
    if (b == crate::realm::Builtin::RegExpStringIteratorPrototypeNext) {
        { let _a0 = sym_get(&*(job), at, 1i64); next_answer(job, at, _a0, false) };
        return true;
    }
    sym_ask_exec(job, at, b);
    return false;
}

pub fn search_answer(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    let mut r: crate::value::Value = sym_get(&*(job), at, 1i64);
    if crate::value::is_null(r) {
        { let _a0 = crate::value::number(-1.0f64); sym_answer(job, at, _a0) };
        return;
    }
    if !(crate::value::is_object(r)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    job.frames[(at) as usize].pc = 18i64;
    crate::array_methods::get_named(job, b, r, b"index" as &[u8]);
}

#[inline(always)]
pub fn split_full(job: &crate::source_vm::Job<'_>, at: i64) -> bool {
    return (((job.frames[(at) as usize].argument_count) as f64) >= crate::value::num(job.frames[(at) as usize].callee));
}

pub fn split_capture(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> bool {
    
    let mut i: i64 = sym_number(job, at, 5i64);
    let mut n: crate::value::Value = sym_get(&*(job), at, 4i64);
    if ((job.heap.fault != crate::source_vm::Fault::None) || !(crate::value::is_number(n))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return true;
    }
    if (((i) as f64) > crate::value::num(n)) {
        { let _a0 = sym_get(&*(job), at, 2i64); sym_put(job, at, 3i64, _a0) };
        job.frames[(at) as usize].pc = 20i64;
        return false;
    }
    let mut k: crate::value::Value = crate::source_vm::index_key(job.heap, i);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return true;
    }
    job.frames[(at) as usize].pc = 24i64;
    { let _a1 = sym_get(&*(job), at, 1i64); crate::regexp_object::get_key(job, b, _a1, k) };
    return false;
}

pub fn start_next(job: &mut crate::source_vm::Job<'_>, mut c: crate::value::Value, base: i64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::RegExpStringIteratorPrototypeNext;
    if !(regexp_string_cursor(&*(job.heap), c)) {
        crate::realm::type_error(job, b"next requires a RegExp String Iterator" as &[u8]);
        return;
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(c)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
    if crate::value::is_undefined(n.value) {
        let mut r: crate::value::Value = { let _a1 = crate::value::js_undefined(); crate::continuations::iter_result(job, _a1, true) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            (job.operands).truncate_checked((base) as usize);
            crate::source_vm::deliver(job, r);
        }
        return;
    }
    if !({ let _a2 = ((crate::value::id(c)) as i64); crate::source_vm::writable(&*(job), _a2) }) {
        { let _a3 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a3, b"an iterator's position" as &[u8]) };
        return;
    }
    if ((!(crate::value::is_object(n.value)) || !(crate::value::is_string(n.namespace_value))) || (n.length > 3u32)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut at: i64 = { let _a4 = n.value; let _a5 = n.namespace_value; symbol_frame(job, b, _a4, _a5, c, base) };
    if (at < 0i64) {
        return;
    }
    { let _ix6 = (at) as usize; let _rhs7 = ((n.length) as i64); job.frames[_ix6].index = _rhs7; }
    sym_ask_exec(job, at, b);
    symbols_run(job, at, b);
}

pub fn symbols_step(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin) {
    { let _a0 = (((job.frames).len() as i64)).wrapping_sub(1i64); symbols_run(job, _a0, b) };
}

