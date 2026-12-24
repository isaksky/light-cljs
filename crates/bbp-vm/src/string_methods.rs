// Emitted from crates/big-boy-pants-js/src/string_methods.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct HtmlMethod {
    pub which: crate::realm::Builtin,
    pub tag: bbp_rt::InlineVec<u8, 6>,
    pub attribute: bbp_rt::InlineVec<u8, 5>,
}
impl Default for HtmlMethod {
    fn default() -> Self {
        Self {
            which: crate::realm::Builtin::MacroReaderFunction,
            tag: bbp_rt::InlineVec::new(),
            attribute: bbp_rt::InlineVec::from_slice(b""),
        }
    }
}

pub const string_pc__Points: i64 = 0i64;
pub const string_pc__PointValue: i64 = 1i64;
pub const string_pc__Match: i64 = 2i64;
pub const string_pc__Needle: i64 = 3i64;
pub const string_pc__Position: i64 = 4i64;
pub const string_pc__Scan: i64 = 5i64;
pub const string_pc__Raw: i64 = 6i64;
pub const string_pc__Length: i64 = 7i64;
pub const string_pc__Piece: i64 = 8i64;
pub const string_pc__PieceCopy: i64 = 9i64;
pub const string_pc__Substitution: i64 = 10i64;
pub const string_pc__SubstitutionCopy: i64 = 11i64;
pub const string_pc__WellFormed: i64 = 12i64;
pub const string_pc__Finish: i64 = 13i64;
pub const HTML_METHODS: [HtmlMethod; 13] = [
    HtmlMethod { which: crate::realm::Builtin::StringPrototypeAnchor, tag: bbp_rt::InlineVec::from_copy_slice(b"a"), attribute: bbp_rt::InlineVec::from_copy_slice(b"name"), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeBig, tag: bbp_rt::InlineVec::from_copy_slice(b"big"), attribute: bbp_rt::InlineVec::from_copy_slice(b""), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeBlink, tag: bbp_rt::InlineVec::from_copy_slice(b"blink"), attribute: bbp_rt::InlineVec::from_copy_slice(b""), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeBold, tag: bbp_rt::InlineVec::from_copy_slice(b"b"), attribute: bbp_rt::InlineVec::from_copy_slice(b""), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeFixed, tag: bbp_rt::InlineVec::from_copy_slice(b"tt"), attribute: bbp_rt::InlineVec::from_copy_slice(b""), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeFontcolor, tag: bbp_rt::InlineVec::from_copy_slice(b"font"), attribute: bbp_rt::InlineVec::from_copy_slice(b"color"), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeFontsize, tag: bbp_rt::InlineVec::from_copy_slice(b"font"), attribute: bbp_rt::InlineVec::from_copy_slice(b"size"), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeItalics, tag: bbp_rt::InlineVec::from_copy_slice(b"i"), attribute: bbp_rt::InlineVec::from_copy_slice(b""), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeLink, tag: bbp_rt::InlineVec::from_copy_slice(b"a"), attribute: bbp_rt::InlineVec::from_copy_slice(b"href"), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeSmall, tag: bbp_rt::InlineVec::from_copy_slice(b"small"), attribute: bbp_rt::InlineVec::from_copy_slice(b""), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeStrike, tag: bbp_rt::InlineVec::from_copy_slice(b"strike"), attribute: bbp_rt::InlineVec::from_copy_slice(b""), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeSub, tag: bbp_rt::InlineVec::from_copy_slice(b"sub"), attribute: bbp_rt::InlineVec::from_copy_slice(b""), }, HtmlMethod { which: crate::realm::Builtin::StringPrototypeSup, tag: bbp_rt::InlineVec::from_copy_slice(b"sup"), attribute: bbp_rt::InlineVec::from_copy_slice(b""), }
];
pub const string_pc__PadFill: i64 = 14i64;
pub const string_pc__SplitMethod: i64 = 15i64;
pub const string_pc__SplitDelegate: i64 = 16i64;
pub const string_pc__SplitText: i64 = 17i64;
pub const string_pc__SplitLimit: i64 = 18i64;
pub const string_pc__SplitSeparator: i64 = 19i64;
pub const string_pc__SplitScan: i64 = 20i64;

#[inline(always)]
pub fn string_native(mut b: crate::realm::Builtin) -> bool {
    return ((((((string_points(b) || string_search(b)) || string_well_formed(b)) || (b == crate::realm::Builtin::StringRaw)) || string_pad(b)) || (b == crate::realm::Builtin::StringPrototypeSplit)) || crate::string_case::string_locale_case(b));
}

#[inline(always)]
pub fn string_points(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::StringFromCharCode) || (b == crate::realm::Builtin::StringFromCodePoint));
}

#[inline(always)]
pub fn string_search(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::StringPrototypeIndexOf) || (b == crate::realm::Builtin::StringPrototypeLastIndexOf)) || string_predicate(b));
}

#[inline(always)]
pub fn string_predicate(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::StringPrototypeIncludes) || (b == crate::realm::Builtin::StringPrototypeStartsWith)) || (b == crate::realm::Builtin::StringPrototypeEndsWith));
}

#[inline(always)]
pub fn string_well_formed(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::StringPrototypeIsWellFormed) || (b == crate::realm::Builtin::StringPrototypeToWellFormed));
}

#[inline(always)]
pub fn string_pad(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::StringPrototypePadStart) || (b == crate::realm::Builtin::StringPrototypePadEnd));
}

pub fn start_string_method(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    if (string_pad(b) || (b == crate::realm::Builtin::StringPrototypeSplit)) {
        start_string_transform(job, b, receiver, args, base);
        return;
    }
    if crate::string_case::string_locale_case(b) {
        crate::string_case::start_locale_case(job, b, receiver, args, base);
        return;
    }
    
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    let mut needle: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut position: crate::value::Value = crate::realm::arg(args, 1i64);
    if (string_points(b) || (b == crate::realm::Builtin::StringRaw)) {
        if (((args).len() as i64) > ((job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))).wrapping_sub(base)) {
            job.heap.fault = crate::source_vm::Fault::StackLimit;
            return;
        }
        let mut copied: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
        (copied).append_slice(&(args)[..]);
        let mut o: crate::value::Value = if (b == crate::realm::Builtin::StringRaw) {
            { let _a0 = crate::realm::arg(&(copied)[..], 0i64); crate::realm::to_object(job, _a0) }
        } else { crate::value::js_undefined() };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        (job.operands).truncate_checked((base) as usize);
        (job.operands).append_slice(&(&(copied)[..])[..]);
        { let _pv1 = crate::source_vm::Frame { function: -1i64, pc: if (b == crate::realm::Builtin::StringRaw) {
            6i64
        } else { 0i64 }, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: o, argument_count: ((copied).len() as i64), input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::StringMethod { which: b, }, }; (job.frames).push(_pv1) };
        if (b == crate::realm::Builtin::StringRaw) {
            crate::array_methods::get_named(job, b, o, b"raw" as &[u8]);
        }
        return;
    }
    let mut s: crate::value::Value = string_receiver(job, b, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv2 = crate::source_vm::Frame { function: -1i64, pc: if string_well_formed(b) {
        12i64
    } else { 3i64 }, local_base: ((job.locals).len() as i64), operand_base: base, callee: position, receiver: s, argument_count: 0i64, input: needle, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::StringMethod { which: b, }, }; (job.frames).push(_pv2) };
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if string_search(b) {
        if (string_predicate(b) && crate::regexp_object::start_is_regexp(job, b, needle)) {
            job.frames[(at) as usize].pc = 2i64;
        } else {
            crate::array_methods::push_operand(job, needle);
        }
    }
}

pub fn start_string_transform(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    let mut o: crate::value::Value = crate::source_vm::form_value(job.heap, receiver);
    let mut first: crate::value::Value = { let _a0 = crate::realm::arg(args, 0i64); crate::source_vm::form_value(job.heap, _a0) };
    let mut second: crate::value::Value = { let _a1 = crate::realm::arg(args, 1i64); crate::source_vm::form_value(job.heap, _a1) };
    if (crate::value::is_null(o) || crate::value::is_undefined(o)) {
        crate::realm::type_error(job, b"String method requires a receiver" as &[u8]);
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    if string_pad(b) {
        let mut s: crate::value::Value = string_receiver(job, b, o);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut len: f64 = crate::coerce::to_length(crate::realm::primitive_number(job, b, first));
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if (len <= ((crate::source_vm::str_len(&*(job.heap), s)) as f64)) {
            (job.operands).truncate_checked((base) as usize);
            crate::source_vm::deliver(job, s);
            return;
        }
        (job.operands).truncate_checked((base) as usize);
        { let _pv2 = crate::source_vm::Frame { function: -1i64, pc: 14i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::number(len), receiver: s, argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::StringMethod { which: b, }, }; (job.frames).push(_pv2) };
        { let _a3 = if crate::value::is_undefined(second) {
            crate::source_vm::key_named(job.heap, b" " as &[u8])
        } else { second }; crate::array_methods::push_operand(job, _a3) };
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv4 = crate::source_vm::Frame { function: -1i64, pc: if (crate::value::is_undefined(first) || crate::value::is_null(first)) {
        17i64
    } else { 15i64 }, local_base: ((job.locals).len() as i64), operand_base: base, callee: second, receiver: o, argument_count: 0i64, input: first, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::StringMethod { which: b, }, }; (job.frames).push(_pv4) };
    if (crate::value::is_undefined(first) || crate::value::is_null(first)) {
        crate::array_methods::push_operand(job, o);
    } else {
        { let _a5 = crate::value::symbol_value(14i64); crate::regexp_replace::get_any(job, b, first, _a5) };
    }
}

pub fn string_receiver(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut v: crate::value::Value) -> crate::value::Value {
    let mut r: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    if (crate::value::is_undefined(r) || crate::value::is_null(r)) {
        return crate::realm::type_error(job, b"String method requires a receiver" as &[u8]);
    }
    return crate::realm::primitive_string(job, b, r);
}

#[inline(always)]
pub const fn string_lead(u: i64) -> bool {
    return ((u >= 55296i64) && (u <= 56319i64));
}

#[inline(always)]
pub const fn string_trail(u: i64) -> bool {
    return ((u >= 56320i64) && (u <= 57343i64));
}

pub fn string_result_room(job: &mut crate::source_vm::Job<'_>, len: f64) -> bool {
    if (len > ((max_string_length()) as f64)) {
        crate::array_copy::range_error(job, b"string too long" as &[u8]);
        return false;
    }
    
    if (!({ let _a0 = ((len) as i64); crate::source_vm::units_fit(&*(job.heap), _a0) }) || ((((job.heap.strings).len() as i64)).wrapping_sub(job.heap.image.strings) >= job.heap.limits.units)) {
        return crate::source_vm::memory(job.heap);
    }
    return { let _a1 = ((len) as i64); crate::source_vm::charge(job.heap, _a1) };
}

#[inline(always)]
pub const fn max_string_length() -> i64 {
    return 1073741823i64;
}

pub fn string_transform_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    let mut s: crate::value::Value = string_receiver(job, b, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    match b {
        crate::realm::Builtin::StringPrototypeSubstring | crate::realm::Builtin::StringPrototypeSubstr | crate::realm::Builtin::StringPrototypeSlice => {
            return string_extract(job, b, s, args);
        },
        crate::realm::Builtin::StringPrototypeConcat => {
            return string_concat(job, b, s, args);
        },
        crate::realm::Builtin::StringPrototypeRepeat => {
            return { let _a0 = crate::realm::arg(args, 0i64); string_repeat(job, b, s, _a0) };
        },
        crate::realm::Builtin::StringPrototypeTrim | crate::realm::Builtin::StringPrototypeTrimStart | crate::realm::Builtin::StringPrototypeTrimEnd => {
            return string_trim(job, b, s);
        },
        _ => {
            return string_html(job, b, s, args);
        },
    }
}

pub fn string_extract(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut s: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), s);
    let mut first: f64 = crate::coerce::to_integer_or_infinity({ let _a0 = crate::realm::arg(args, 0i64); crate::realm::primitive_number(job, b, _a0) });
    let mut end_arg: crate::value::Value = { let _a1 = crate::realm::arg(args, 1i64); crate::source_vm::form_value(job.heap, _a1) };
    let mut second: f64 = if crate::value::is_undefined(end_arg) {
        ((len) as f64)
    } else { crate::coerce::to_integer_or_infinity(crate::realm::primitive_number(job, b, end_arg)) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut start: i64 = if (b == crate::realm::Builtin::StringPrototypeSubstring) {
        ((crate::gs_std_std::min__f64(crate::gs_std_std::max__f64(first, 0.0f64), ((len) as f64))) as i64)
    } else { string_relative(first, len) };
    let mut end: i64 = if (b == crate::realm::Builtin::StringPrototypeSubstring) {
        ((crate::gs_std_std::min__f64(crate::gs_std_std::max__f64(second, 0.0f64), ((len) as f64))) as i64)
    } else if (b == crate::realm::Builtin::StringPrototypeSubstr) {
        (start).wrapping_add(((crate::gs_std_std::min__f64(crate::gs_std_std::max__f64(second, 0.0f64), (((len).wrapping_sub(start)) as f64))) as i64))
    } else { string_relative(second, len) };
    if ((b == crate::realm::Builtin::StringPrototypeSubstring) && (start > end)) {
        let mut swap: i64 = start;
        start = end;
        end = swap;
    }
    end = crate::gs_std_std::max__i64(start, end);
    if !({ let _a2 = (end).wrapping_sub(start); crate::source_vm::charge(job.heap, _a2) }) {
        return crate::value::js_undefined();
    }
    return crate::regexp_object::substring(job.heap, s, start, end);
}

#[inline(always)]
pub fn string_relative(n: f64, len: i64) -> i64 {
    return if (n < 0.0f64) {
        ((crate::gs_std_std::max__f64((((len) as f64) + n), 0.0f64)) as i64)
    } else { ((crate::gs_std_std::min__f64(n, ((len) as f64))) as i64) };
}

pub fn string_concat(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut s: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut pieces: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::from_slice(&[s]);
    let mut total: i64 = crate::source_vm::str_len(&*(job.heap), s);
    for &a in (args)[..].iter() {
        let mut piece: crate::value::Value = crate::realm::primitive_string(job, b, a);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        let mut n: i64 = crate::source_vm::str_len(&*(job.heap), piece);
        if (n > (max_string_length()).wrapping_sub(total)) {
            crate::array_copy::range_error(job, b"string too long" as &[u8]);
            return crate::value::js_undefined();
        }
        if !(crate::source_vm::charge(job.heap, n)) {
            return crate::value::js_undefined();
        }
        total = (total).wrapping_add(n);
        (pieces).push(piece);
    }
    if !({ let _a0 = crate::source_vm::str_len(&*(job.heap), s); crate::source_vm::charge(job.heap, _a0) }) {
        return crate::value::js_undefined();
    }
    return crate::regexp_replace::concat_pieces(job.heap, &(pieces)[..]);
}

pub fn string_repeat(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut s: crate::value::Value, mut count: crate::value::Value) -> crate::value::Value {
    
    let mut n: f64 = crate::coerce::to_integer_or_infinity(crate::realm::primitive_number(job, b, count));
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if ((n < 0.0f64) || (n == f64::INFINITY)) {
        crate::array_copy::range_error(job, b"invalid repeat count" as &[u8]);
        return crate::value::js_undefined();
    }
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), s);
    if ((n == 0.0f64) || (len == 0i64)) {
        return crate::source_vm::key_named(job.heap, b"" as &[u8]);
    }
    if (n > (((max_string_length()) as f64) / ((len) as f64))) {
        crate::array_copy::range_error(job, b"string too long" as &[u8]);
        return crate::value::js_undefined();
    }
    let mut total: i64 = (((n * ((len) as f64))) as i64);
    if !({ let _a0 = ((total) as f64); string_result_room(job, _a0) }) {
        return crate::value::js_undefined();
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    for i in 0i64..(((n) as i64)) {
        crate::source_vm::append_utf16(&*(job.heap), s, &mut units);
    }
    return crate::source_vm::import_text(job.heap, &(units)[..]);
}

pub fn string_trim(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut s: crate::value::Value) -> crate::value::Value {
    
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), s);
    if !(crate::source_vm::charge(job.heap, len)) {
        return crate::value::js_undefined();
    }
    let mut start: i64 = 0i64;
    let mut end: i64 = len;
    if (b != crate::realm::Builtin::StringPrototypeTrimEnd) {
        while ((start < end) && crate::source_vm::str_white_space(crate::source_vm::unit(&*(job.heap), s, start))) {
            start = (start).wrapping_add(1i64);
        }
    }
    if (b != crate::realm::Builtin::StringPrototypeTrimStart) {
        while ((end > start) && crate::source_vm::str_white_space({ let _a0 = (end).wrapping_sub(1i64); crate::source_vm::unit(&*(job.heap), s, _a0) })) {
            end = (end).wrapping_sub(1i64);
        }
    }
    return crate::regexp_object::substring(job.heap, s, start, end);
}

pub fn string_html(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut s: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    for &m in (HTML_METHODS)[..].iter() {
        if (m.which != b) {
            continue;
        }
        let mut a: crate::value::Value = if (((m.attribute).len() as i64) > 0i64) {
            { let _a0 = crate::realm::arg(args, 0i64); crate::realm::primitive_string(job, b, _a0) }
        } else { crate::value::js_undefined() };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        let mut size: i64 = ((5i64).wrapping_add((2i64).wrapping_mul(((m.tag).len() as i64)))).wrapping_add(crate::source_vm::str_len(&*(job.heap), s));
        if (((m.attribute).len() as i64) > 0i64) {
            let mut len: i64 = crate::source_vm::str_len(&*(job.heap), a);
            if !(crate::source_vm::charge(job.heap, len)) {
                return crate::value::js_undefined();
            }
            size = (size).wrapping_add(((((m.attribute).len() as i64)).wrapping_add(4i64)).wrapping_add(len));
            for i in 0i64..(len) {
                if (crate::source_vm::unit(&*(job.heap), a, i) == 34u16) {
                    size = (size).wrapping_add(5i64);
                }
            }
        }
        if !({ let _a1 = ((size) as f64); string_result_room(job, _a1) }) {
            return crate::value::js_undefined();
        }
        let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
        (out).push(60u16);
        for &c in (m.tag)[..].iter() {
            (out).push(((c) as u16));
        }
        if (((m.attribute).len() as i64) > 0i64) {
            (out).push(32u16);
            for &c in (m.attribute)[..].iter() {
                (out).push(((c) as u16));
            }
            (out).push(61u16);
            (out).push(34u16);
            for i in 0i64..(crate::source_vm::str_len(&*(job.heap), a)) {
                let mut u: u16 = crate::source_vm::unit(&*(job.heap), a, i);
                if (u == 34u16) {
                    for &c in (b"&quot;" as &[u8])[..].iter() {
                        (out).push(((c) as u16));
                    }
                } else {
                    (out).push(u);
                }
            }
            (out).push(34u16);
        }
        (out).push(62u16);
        crate::source_vm::append_utf16(&*(job.heap), s, &mut out);
        (out).push(60u16);
        (out).push(47u16);
        for &c in (m.tag)[..].iter() {
            (out).push(((c) as u16));
        }
        (out).push(62u16);
        return crate::source_vm::import_text(job.heap, &(out)[..]);
    }
    job.heap.fault = crate::source_vm::Fault::InvalidState;
    return crate::value::js_undefined();
}

pub fn string_access_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut s: crate::value::Value = string_receiver(job, b, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut p: f64 = crate::coerce::to_integer_or_infinity({ let _a0 = crate::realm::arg(args, 0i64); crate::realm::primitive_number(job, b, _a0) });
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), s);
    if ((b == crate::realm::Builtin::StringPrototypeAt) && (p < 0.0f64)) {
        p += ((len) as f64);
    }
    if !(((p >= 0.0f64) && (p < ((len) as f64)))) {
        return if (b == crate::realm::Builtin::StringPrototypeCharAt) {
            crate::source_vm::key_named(job.heap, b"" as &[u8])
        } else if (b == crate::realm::Builtin::StringPrototypeCharCodeAt) {
            crate::value::number(f64::NAN)
        } else { crate::value::js_undefined() };
    }
    let mut i: i64 = ((p) as i64);
    if ((b == crate::realm::Builtin::StringPrototypeCharAt) || (b == crate::realm::Builtin::StringPrototypeAt)) {
        return crate::source_vm::unit_string(job.heap, s, i);
    }
    let mut u: i64 = ((crate::source_vm::unit(&*(job.heap), s, i)) as i64);
    if (((b == crate::realm::Builtin::StringPrototypeCodePointAt) && string_lead(u)) && ((i).wrapping_add(1i64) < len)) {
        let mut v: i64 = (({ let _a1 = (i).wrapping_add(1i64); crate::source_vm::unit(&*(job.heap), s, _a1) }) as i64);
        if string_trail(v) {
            return crate::value::number((((((65536i64).wrapping_add(((u).wrapping_sub(55296i64)).wrapping_shl((10i64) as u32))).wrapping_add(v)).wrapping_sub(56320i64)) as f64));
        }
    }
    return crate::value::number(((u) as f64));
}

pub fn string_method_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    if (string_pad(b) || (b == crate::realm::Builtin::StringPrototypeSplit)) {
        string_transform_step(job, frame, b);
        return;
    }
    if crate::string_case::string_locale_case(b) {
        crate::string_case::locale_case_step(job, frame, b);
        return;
    }
    if (frame.pc == 13i64) {
        let mut base: i64 = (frame.operand_base).wrapping_add(if (string_points(b) || (b == crate::realm::Builtin::StringRaw)) {
            frame.argument_count
        } else { 0i64 });
        let mut s: crate::value::Value = crate::regexp_replace::concat_pieces(job.heap, &(job.operands)[(base) as usize..]);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::finish_native(job, frame, s);
        }
        return;
    }
    if string_points(b) {
        string_points_step(job, frame, b);
    } else if (b == crate::realm::Builtin::StringRaw) {
        string_raw_step(job, frame);
    } else if string_search(b) {
        string_search_step(job, frame, b);
    } else {
        string_well_formed_step(job, frame, b);
    }
}

pub fn string_transform_step(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    match f.pc {
        14i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            let mut result: crate::value::Value = { let _a0 = f.receiver; let _a1 = crate::value::num(f.callee); string_pad_result(job, b, _a0, s, _a1) };
            if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::source_vm::finish_native(job, f, result);
            }
        },
        15i64 => {
            let mut m: crate::value::Value = { let _a2 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a2) };
            if (crate::value::is_undefined(m) || crate::value::is_null(m)) {
                job.frames[(at) as usize].pc = 17i64;
                { let _a3 = f.receiver; crate::array_methods::push_operand(job, _a3) };
                return;
            }
            if !(crate::function_calls::is_callable(&*(job.heap), m)) {
                crate::realm::type_error(job, b"Symbol.split is not a function" as &[u8]);
                return;
            }
            if (crate::value::is_object(f.input) && { let _a4 = crate::realm::Builtin::RegExpPrototypeSplit; crate::collections::builtin_is(&*(job.heap), m, _a4) }) {
                { let _a5 = crate::realm::Builtin::RegExpPrototypeSplit; let _a6 = f.input; let _a7 = f.receiver; let _a8 = f.callee; crate::regexp_symbols::symbol_takeover(job, at, _a5, _a6, _a7, _a8) };
                return;
            }
            job.frames[(at) as usize].pc = 16i64;
            { let _a9 = f.input; let _a10: [crate::value::Value; 2] = [f.receiver, f.callee]; crate::function_calls::call_accessor(job, m, _a9, &_a10[..]) };
        },
        16i64 => {
            { let _a11 = (job.operands).pop_checked(); crate::source_vm::finish_native(job, f, _a11) };
        },
        17i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            job.frames[(at) as usize].receiver = s;
            job.frames[(at) as usize].pc = 18i64;
            { let _a12 = f.callee; crate::array_methods::push_operand(job, _a12) };
        },
        18i64 => {
            let (mut ready, mut n) = string_number(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            { let _ix13 = (at) as usize; let _rhs14 = crate::value::number(if crate::value::is_undefined(f.callee) {
                4294967295.0f64
            } else { ((crate::source_vm::to_uint32(n)) as f64) }); job.frames[_ix13].callee = _rhs14; }
            job.frames[(at) as usize].pc = 19i64;
            { let _a15 = f.input; crate::array_methods::push_operand(job, _a15) };
        },
        19i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            let mut array: crate::value::Value = crate::regexp_object::new_array(job.heap, &[]);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if (crate::value::num(f.callee) == 0.0f64) {
                crate::source_vm::finish_native(job, f, array);
                return;
            }
            if crate::value::is_undefined(f.input) {
                if { let _a16 = f.receiver; crate::source_vm::set_element(job.heap, array, 0i64, _a16) } {
                    crate::source_vm::finish_native(job, f, array);
                }
                return;
            }
            job.frames[(at) as usize].input = s;
            job.frames[(at) as usize].output = array;
            job.frames[(at) as usize].pc = 20i64;
            { let _a17 = crate::value::number(0.0f64); crate::array_methods::push_operand(job, _a17) };
        },
        20i64 => {
            string_split_scan(job, f);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn string_pad_result(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut s: crate::value::Value, mut filler: crate::value::Value, target: f64) -> crate::value::Value {
    
    let mut len: i64 = crate::source_vm::str_len(&*(job.heap), s);
    let mut fill: i64 = crate::source_vm::str_len(&*(job.heap), filler);
    if (fill == 0i64) {
        return s;
    }
    if !(string_result_room(job, target)) {
        return crate::value::js_undefined();
    }
    let mut extra: i64 = (((target) as i64)).wrapping_sub(len);
    let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    if (b == crate::realm::Builtin::StringPrototypePadEnd) {
        crate::source_vm::append_utf16(&*(job.heap), s, &mut out);
    }
    for i in 0i64..(extra) {
        { let _pv0 = { let _a1 = bbp_rt::euclid_mod(i, fill); crate::source_vm::unit(&*(job.heap), filler, _a1) }; (out).push(_pv0) };
    }
    if (b == crate::realm::Builtin::StringPrototypePadStart) {
        crate::source_vm::append_utf16(&*(job.heap), s, &mut out);
    }
    return crate::source_vm::import_text(job.heap, &(out)[..]);
}

pub fn string_number(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin) -> (bool, f64) {
    
    let mut v: crate::value::Value = { let _a0 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a0) };
    if crate::value::is_object(v) {
        if !(crate::source_vm::convertible(&*(job.heap), v)) {
            crate::realm::unsupported_step(job, b, b"ToNumber of a light-cljs runtime value" as &[u8]);
            return (false, 0.0f64);
        }
        (job.operands).push(v);
        { let _a1 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a1, true, 1i64, 1i64) };
        return (false, 0.0f64);
    }
    return (true, crate::realm::primitive_number(job, b, v));
}

pub fn string_split_scan(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut len: i64 = { let _a0 = f.receiver; crate::source_vm::str_len(&*(job.heap), _a0) };
    let mut size: i64 = { let _a1 = f.input; crate::source_vm::str_len(&*(job.heap), _a1) };
    if (size == 0i64) {
        if (f.index == len) {
            { let _a2 = f.output; crate::source_vm::finish_native(job, f, _a2) };
            return;
        }
        if !({ let _a3 = f.index; let _a4 = (f.index).wrapping_add(1i64); string_split_piece(job, f, _a3, _a4) }) {
            return;
        }
        job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
        if ((({ let _a5 = ((crate::value::id(f.output)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.length) as f64) >= crate::value::num(f.callee)) {
            { let _a6 = f.output; crate::source_vm::finish_native(job, f, _a6) };
        }
        return;
    }
    let mut p: i64 = f.index;
    let mut matched: i64 = f.argument_count;
    for visited in 0i64..(string_quantum()) {
        if (p > (len).wrapping_sub(size)) {
            if { let _a7 = ((crate::value::num(job.operands[(f.operand_base) as usize])) as i64); string_split_piece(job, f, _a7, len) } {
                { let _a8 = f.output; crate::source_vm::finish_native(job, f, _a8) };
            }
            return;
        }
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return;
        }
        if ({ let _a9 = f.receiver; let _a10 = (p).wrapping_add(matched); crate::source_vm::unit(&*(job.heap), _a9, _a10) } == { let _a11 = f.input; crate::source_vm::unit(&*(job.heap), _a11, matched) }) {
            matched = (matched).wrapping_add(1i64);
            if (matched == size) {
                if !({ let _a12 = ((crate::value::num(job.operands[(f.operand_base) as usize])) as i64); string_split_piece(job, f, _a12, p) }) {
                    return;
                }
                p = (p).wrapping_add(size);
                { let _ix13 = (f.operand_base) as usize; let _rhs14 = crate::value::number(((p) as f64)); job.operands[_ix13] = _rhs14; }
                job.frames[(at) as usize].index = p;
                job.frames[(at) as usize].argument_count = 0i64;
                if ((({ let _a15 = ((crate::value::id(f.output)) as i64); crate::source_vm::node(&*(job.heap), _a15) }.length) as f64) >= crate::value::num(f.callee)) {
                    { let _a16 = f.output; crate::source_vm::finish_native(job, f, _a16) };
                }
                return;
            }
        } else {
            p = (p).wrapping_add(1i64);
            matched = 0i64;
        }
    }
    job.frames[(at) as usize].index = p;
    job.frames[(at) as usize].argument_count = matched;
}

pub fn string_split_piece(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame, start: i64, end: i64) -> bool {
    
    if !({ let _a0 = ((end).wrapping_sub(start)).wrapping_add(1i64); crate::source_vm::charge(job.heap, _a0) }) {
        return false;
    }
    let mut s: crate::value::Value = { let _a1 = f.receiver; crate::regexp_object::substring(job.heap, _a1, start, end) };
    return ((job.heap.fault == crate::source_vm::Fault::None) && { let _a2 = f.output; let _a3 = (({ let _a4 = ((crate::value::id(f.output)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.length) as i64); crate::source_vm::set_element(job.heap, _a2, _a3, s) });
}

#[inline(always)]
pub const fn string_quantum() -> i64 {
    return 1024i64;
}

pub fn string_points_step(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut base: i64 = f.operand_base;
    if (f.pc == 1i64) {
        let mut v: crate::value::Value = (job.operands).pop_checked();
        { let _ix0 = ((base).wrapping_add(f.index)) as usize; let _rhs1 = v; job.operands[_ix0] = _rhs1; }
        job.frames[(at) as usize].pc = 0i64;
        return;
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut i: i64 = f.index;
    while ((i < f.argument_count) && (((units).len() as i64) < string_quantum())) {
        let mut v: crate::value::Value = { let _a2 = job.operands[((base).wrapping_add(i)) as usize]; crate::source_vm::form_value(job.heap, _a2) };
        if crate::value::is_object(v) {
            break;
        }
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return;
        }
        let mut n: f64 = crate::realm::primitive_number(job, b, v);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if (b == crate::realm::Builtin::StringFromCharCode) {
            { let _pv3 = ((crate::coerce::to_uint16(n)) as u16); (units).push(_pv3) };
        } else {
            if (!(((n >= 0.0f64) && (n <= 1114111.0f64))) || (crate::gs_std_math::trunc__f64(n) != n)) {
                crate::array_copy::range_error(job, b"invalid code point" as &[u8]);
                return;
            }
            let mut cp: i64 = ((n) as i64);
            if (cp > 65535i64) {
                { let _pv4 = (((55296i64).wrapping_add(((cp).wrapping_sub(65536i64)).wrapping_shr((10i64) as u32))) as u16); (units).push(_pv4) };
                { let _pv5 = (((56320i64).wrapping_add(((cp).wrapping_sub(65536i64) & 1023i64))) as u16); (units).push(_pv5) };
            } else {
                { let _pv6 = ((cp) as u16); (units).push(_pv6) };
            }
        }
        i = (i).wrapping_add(1i64);
    }
    if (((units).len() as i64) > 0i64) {
        let mut s: crate::value::Value = crate::source_vm::import_text(job.heap, &(units)[..]);
        if ((job.heap.fault != crate::source_vm::Fault::None) || !(crate::array_methods::push_operand(job, s))) {
            return;
        }
    }
    job.frames[(at) as usize].index = i;
    if (i == f.argument_count) {
        job.frames[(at) as usize].pc = 13i64;
        return;
    }
    let mut v: crate::value::Value = { let _a7 = job.operands[((base).wrapping_add(i)) as usize]; crate::source_vm::form_value(job.heap, _a7) };
    if crate::value::is_object(v) {
        if !(crate::source_vm::convertible(&*(job.heap), v)) {
            crate::realm::unsupported_step(job, b, b"ToNumber of a light-cljs runtime value" as &[u8]);
            return;
        }
        job.frames[(at) as usize].pc = 1i64;
        if crate::array_methods::push_operand(job, v) {
            { let _a8 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a8, true, 1i64, 1i64) };
        }
    }
}

pub fn string_raw_step(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut b: crate::realm::Builtin = crate::realm::Builtin::StringRaw;
    match f.pc {
        6i64 => {
            let mut raw: crate::value::Value = { let _a0 = (job.operands).pop_checked(); crate::realm::to_object(job, _a0) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            job.frames[(at) as usize].receiver = raw;
            job.frames[(at) as usize].pc = 7i64;
            crate::array_methods::get_named(job, b, raw, b"length" as &[u8]);
        },
        7i64 => {
            let (mut ready, mut n) = string_number(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            let mut len: f64 = crate::coerce::to_length(n);
            if (len == 0.0f64) {
                string_raw_finish(job, f);
                return;
            }
            { let _ix1 = (at) as usize; let _rhs2 = crate::value::number(len); job.frames[_ix1].callee = _rhs2; }
            string_raw_element(job, at);
        },
        8i64 | 10i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            job.frames[(at) as usize].input = s;
            { let _ix3 = (at) as usize; let _rhs4 = crate::value::number(0.0f64); job.frames[_ix3].output = _rhs4; }
            { let _ix5 = (at) as usize; let _rhs6 = if (f.pc == 8i64) {
                9i64
            } else { 11i64 }; job.frames[_ix5].pc = _rhs6; }
        },
        9i64 | 11i64 => {
            let mut len: i64 = { let _a7 = f.input; crate::source_vm::str_len(&*(job.heap), _a7) };
            let mut cursor: i64 = ((crate::value::num(f.output)) as i64);
            let mut end: i64 = crate::gs_std_std::min__i64(len, (cursor).wrapping_add(string_quantum()));
            if !({ let _a8 = (end).wrapping_sub(cursor); crate::source_vm::charge(job.heap, _a8) }) {
                return;
            }
            if (end < len) {
                { let _ix9 = (at) as usize; let _rhs10 = crate::value::number(((end) as f64)); job.frames[_ix9].output = _rhs10; }
                return;
            }
            if !({ let _a11 = f.input; crate::array_methods::push_operand(job, _a11) }) {
                return;
            }
            if (f.pc == 9i64) {
                if ((((f.index).wrapping_add(1i64)) as f64) >= crate::value::num(f.callee)) {
                    job.frames[(at) as usize].pc = 13i64;
                    return;
                }
                if ((f.index).wrapping_add(1i64) < f.argument_count) {
                    job.frames[(at) as usize].pc = 10i64;
                    { let _a12 = job.operands[(((f.operand_base).wrapping_add(f.index)).wrapping_add(1i64)) as usize]; crate::array_methods::push_operand(job, _a12) };
                    return;
                }
            }
            job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
            string_raw_element(job, at);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn string_raw_finish(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame) {
    let mut s: crate::value::Value = crate::regexp_replace::concat_pieces(job.heap, &(job.operands)[((f.operand_base).wrapping_add(f.argument_count)) as usize..]);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::finish_native(job, f, s);
    }
}

pub fn string_raw_element(job: &mut crate::source_vm::Job<'_>, at: i64) {
    let mut f: crate::source_vm::Frame = job.frames[(at) as usize];
    job.frames[(at) as usize].pc = 8i64;
    let mut k: crate::value::Value = { let _a0 = f.index; crate::source_vm::index_key(job.heap, _a0) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        { let _a1 = crate::realm::Builtin::StringRaw; let _a2 = f.receiver; crate::regexp_object::get_key(job, _a1, _a2, k) };
    }
}

pub fn string_search_step(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    match f.pc {
        2i64 => {
            let mut m: crate::value::Value = (job.operands).pop_checked();
            if { let _a0 = f.input; crate::regexp_object::is_regexp_answer(&*(job.heap), _a0, m) } {
                crate::realm::type_error(job, b"String search predicate does not accept a RegExp" as &[u8]);
                return;
            }
            job.frames[(at) as usize].pc = 3i64;
            { let _a1 = f.input; crate::array_methods::push_operand(job, _a1) };
        },
        3i64 => {
            let (mut ready, mut s) = crate::regexp_object::regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            job.frames[(at) as usize].input = s;
            job.frames[(at) as usize].pc = 4i64;
            { let _a2 = f.callee; crate::array_methods::push_operand(job, _a2) };
        },
        4i64 => {
            let (mut ready, mut n) = string_number(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            let mut len: i64 = { let _a3 = f.receiver; crate::source_vm::str_len(&*(job.heap), _a3) };
            let mut size: i64 = { let _a4 = f.input; crate::source_vm::str_len(&*(job.heap), _a4) };
            let mut p: f64 = if (((b == crate::realm::Builtin::StringPrototypeEndsWith) && crate::value::is_undefined(f.callee)) || ((b == crate::realm::Builtin::StringPrototypeLastIndexOf) && (n != n))) {
                ((len) as f64)
            } else { crate::coerce::to_integer_or_infinity(n) };
            let mut start: i64 = ((crate::gs_std_std::min__f64(crate::gs_std_std::max__f64(p, 0.0f64), ((len) as f64))) as i64);
            if (b == crate::realm::Builtin::StringPrototypeEndsWith) {
                start = (start).wrapping_sub(size);
            }
            if (size == 0i64) {
                { let _a5 = string_search_result(b, start); crate::source_vm::finish_native(job, f, _a5) };
                return;
            }
            if (b == crate::realm::Builtin::StringPrototypeLastIndexOf) {
                start = crate::gs_std_std::min__i64(start, (len).wrapping_sub(size));
            }
            if ((start < 0i64) || (start > (len).wrapping_sub(size))) {
                { let _a6 = string_search_result(b, -1i64); crate::source_vm::finish_native(job, f, _a6) };
                return;
            }
            job.frames[(at) as usize].pc = 5i64;
            job.frames[(at) as usize].index = start;
            job.frames[(at) as usize].argument_count = 0i64;
        },
        5i64 => {
            string_scan(job, f, b);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

#[inline(always)]
pub fn string_search_result(mut b: crate::realm::Builtin, p: i64) -> crate::value::Value {
    return if string_predicate(b) {
        crate::value::boolean((p >= 0i64))
    } else { crate::value::number(((p) as f64)) };
}

pub fn string_scan(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut len: i64 = { let _a0 = f.receiver; crate::source_vm::str_len(&*(job.heap), _a0) };
    let mut size: i64 = { let _a1 = f.input; crate::source_vm::str_len(&*(job.heap), _a1) };
    let mut p: i64 = f.index;
    let mut matched: i64 = f.argument_count;
    for visited in 0i64..(string_quantum()) {
        if ((p < 0i64) || (p > (len).wrapping_sub(size))) {
            { let _a2 = string_search_result(b, -1i64); crate::source_vm::finish_native(job, f, _a2) };
            return;
        }
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return;
        }
        if ({ let _a3 = f.receiver; let _a4 = (p).wrapping_add(matched); crate::source_vm::unit(&*(job.heap), _a3, _a4) } == { let _a5 = f.input; crate::source_vm::unit(&*(job.heap), _a5, matched) }) {
            matched = (matched).wrapping_add(1i64);
            if (matched == size) {
                { let _a6 = string_search_result(b, p); crate::source_vm::finish_native(job, f, _a6) };
                return;
            }
        } else {
            if ((b == crate::realm::Builtin::StringPrototypeStartsWith) || (b == crate::realm::Builtin::StringPrototypeEndsWith)) {
                { let _a7 = crate::value::boolean(false); crate::source_vm::finish_native(job, f, _a7) };
                return;
            }
            p = (p).wrapping_add(if (b == crate::realm::Builtin::StringPrototypeLastIndexOf) {
                -1i64
            } else { 1i64 });
            matched = 0i64;
        }
    }
    job.frames[(at) as usize].index = p;
    job.frames[(at) as usize].argument_count = matched;
}

pub fn string_well_formed_step(job: &mut crate::source_vm::Job<'_>, mut f: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut len: i64 = { let _a0 = f.receiver; crate::source_vm::str_len(&*(job.heap), _a0) };
    let mut i: i64 = f.index;
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut end: i64 = crate::gs_std_std::min__i64(len, (i).wrapping_add(string_quantum()));
    while (i < end) {
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return;
        }
        let mut u: i64 = (({ let _a1 = f.receiver; crate::source_vm::unit(&*(job.heap), _a1, i) }) as i64);
        i = (i).wrapping_add(1i64);
        if ((string_lead(u) && (i < len)) && string_trail((({ let _a2 = f.receiver; crate::source_vm::unit(&*(job.heap), _a2, i) }) as i64))) {
            if !(crate::source_vm::charge(job.heap, 1i64)) {
                return;
            }
            if (b == crate::realm::Builtin::StringPrototypeToWellFormed) {
                { let _pv3 = ((u) as u16); (units).push(_pv3) };
                { let _pv4 = { let _a5 = f.receiver; crate::source_vm::unit(&*(job.heap), _a5, i) }; (units).push(_pv4) };
            }
            i = (i).wrapping_add(1i64);
        } else if (string_lead(u) || string_trail(u)) {
            if (b == crate::realm::Builtin::StringPrototypeIsWellFormed) {
                { let _a6 = crate::value::boolean(false); crate::source_vm::finish_native(job, f, _a6) };
                return;
            }
            (units).push(65533u16);
        } else if (b == crate::realm::Builtin::StringPrototypeToWellFormed) {
            { let _pv7 = ((u) as u16); (units).push(_pv7) };
        }
    }
    if (((units).len() as i64) > 0i64) {
        let mut s: crate::value::Value = crate::source_vm::import_text(job.heap, &(units)[..]);
        if ((job.heap.fault != crate::source_vm::Fault::None) || !(crate::array_methods::push_operand(job, s))) {
            return;
        }
    }
    if (i == len) {
        if (b == crate::realm::Builtin::StringPrototypeIsWellFormed) {
            { let _a8 = crate::value::boolean(true); crate::source_vm::finish_native(job, f, _a8) };
        } else {
            job.frames[(at) as usize].index = i;
            job.frames[(at) as usize].pc = 13i64;
        }
    } else {
        job.frames[(at) as usize].index = i;
    }
}

