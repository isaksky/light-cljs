// Emitted from crates/big-boy-pants-js/src/regexp_object.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct FlagName {
    pub name: bbp_rt::InlineVec<u8, 12>,
    pub letter: u8,
}
impl Default for FlagName {
    fn default() -> Self {
        Self {
            name: bbp_rt::InlineVec::new(),
            letter: 0u8,
        }
    }
}

pub const regexp_pc__Match: i64 = 0i64;
pub const regexp_pc__Constructor: i64 = 1i64;
pub const regexp_pc__Source: i64 = 2i64;
pub const regexp_pc__Flags: i64 = 3i64;
pub const regexp_pc__Prototype: i64 = 4i64;
pub const regexp_pc__PatternText: i64 = 5i64;
pub const regexp_pc__FlagsText: i64 = 6i64;
pub const regexp_state__Identity: i64 = 1i64;
pub const regexp_state__Branded: i64 = 2i64;
pub const regexp_state__IsRegExp: i64 = 4i64;
pub const regexp_state__Prototype: i64 = 8i64;
pub const FLAG_NAMES: [FlagName; 8] = [FlagName { name: bbp_rt::InlineVec::from_copy_slice(b"hasIndices"), letter: 100u8, }, FlagName { name: bbp_rt::InlineVec::from_copy_slice(b"global"), letter: 103u8, }, FlagName { name: bbp_rt::InlineVec::from_copy_slice(b"ignoreCase"), letter: 105u8, }, FlagName { name: bbp_rt::InlineVec::from_copy_slice(b"multiline"), letter: 109u8, }, FlagName { name: bbp_rt::InlineVec::from_copy_slice(b"dotAll"), letter: 115u8, }, FlagName { name: bbp_rt::InlineVec::from_copy_slice(b"unicode"), letter: 117u8, }, FlagName { name: bbp_rt::InlineVec::from_copy_slice(b"unicodeSets"), letter: 118u8, }, FlagName { name: bbp_rt::InlineVec::from_copy_slice(b"sticky"), letter: 121u8, }];
pub const FLAG_GETTERS: [crate::realm::Builtin; 8] = [crate::realm::Builtin::RegExpPrototypeHasIndices, crate::realm::Builtin::RegExpPrototypeGlobal, crate::realm::Builtin::RegExpPrototypeIgnoreCase, crate::realm::Builtin::RegExpPrototypeMultiline, crate::realm::Builtin::RegExpPrototypeDotAll, crate::realm::Builtin::RegExpPrototypeUnicode, crate::realm::Builtin::RegExpPrototypeUnicodeSets, crate::realm::Builtin::RegExpPrototypeSticky];
pub const exec_pc__Input: i64 = 0i64;
pub const exec_pc__Exec: i64 = 1i64;
pub const exec_pc__Result: i64 = 2i64;
pub const exec_pc__LastIndex: i64 = 3i64;

pub fn regexp_accessor(mut b: crate::realm::Builtin) -> bool {
    if (((b == crate::realm::Builtin::RegExpPrototypeFlags) || (b == crate::realm::Builtin::RegExpPrototypeSource)) || (b == crate::realm::Builtin::RegExpSpecies)) {
        return true;
    }
    for &g in (FLAG_GETTERS)[..].iter() {
        if (g == b) {
            return true;
        }
    }
    return false;
}

pub fn result_property(heap: &mut crate::source_vm::Heap, mut o: crate::value::Value, name: &[u8], mut v: crate::value::Value) -> bool {
    let mut k: crate::value::Value = crate::source_vm::key_named(heap, name);
    return ((heap.fault == crate::source_vm::Fault::None) && { let _a0 = ((crate::value::id(o)) as i64); let _a1 = crate::source_vm::attrs_data(); crate::source_vm::add_own(heap, _a0, k, v, _a1) });
}

pub fn regexp_native(mut b: crate::realm::Builtin) -> bool {
    return ((((((b == crate::realm::Builtin::RegExp) || (b == crate::realm::Builtin::RegExpPrototypeFlags)) || (b == crate::realm::Builtin::RegExpPrototypeToString)) || regexp_matching(b)) || crate::regexp_replace::replace_native(b)) || crate::regexp_symbols::symbols_native(b));
}

#[inline(always)]
pub fn regexp_matching(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::RegExpPrototypeExec) || (b == crate::realm::Builtin::RegExpPrototypeTest));
}

pub fn start_is_regexp(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut v: crate::value::Value) -> bool {
    if !(crate::value::is_object(v)) {
        return false;
    }
    { let _a0 = crate::value::symbol_value(10i64); get_key(job, b, v, _a0) };
    return true;
}

pub fn get_key(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut o: crate::value::Value, mut k: crate::value::Value) {
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, o, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(getter) {
        crate::array_callbacks::run_getter(job, b, getter, o);
    } else {
        crate::array_methods::push_operand(job, v);
    }
}

pub fn new_array(heap: &mut crate::source_vm::Heap, values: &[crate::value::Value]) -> crate::value::Value {
    let mut start: i64 = { let _a0 = crate::value::js_undefined(); crate::source_vm::add_values(heap, values, 0i64, _a0) };
    if (start < 0i64) {
        if (heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::memory(heap);
        }
        return crate::value::js_undefined();
    }
    return { let _a1 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: ((((values).len() as i64)) as u32), start: ((start) as u32), count: ((((values).len() as i64)) as u32), value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a1) };
}

pub fn shared_regexp_wording(job: &mut crate::source_vm::Job<'_>, mut object: crate::value::Value) {
    if ((((job.heap.fault != crate::source_vm::Fault::TypeError) || (((job.detail).len() as i64) > 0i64)) || !(crate::value::is_object(object))) || !({ let _a0 = ((crate::value::id(object)) as i64); shared_regexp(&*(job.heap), _a0) })) {
        return;
    }
    for &c in (shared_last_index_message())[..].iter() {
        (job.detail).push(((c) as u16));
    }
}

pub fn shared_regexp(heap: &crate::source_vm::Heap, o: i64) -> bool {
    return (((o >= 0i64) && (o < ((heap.nodes).len() as i64))) && shared_regexp_node(crate::source_vm::node(heap, o)));
}

#[inline(always)]
pub fn shared_regexp_node(n: &crate::source_vm::Node) -> bool {
    return ((n.kind == 34i8) && crate::source_vm::immutable(n));
}

pub fn shared_last_index_message<'a>() -> &'a [u8] {
    return b"unsupported operation: a shared regex value's lastIndex stays 0 (global and sticky regexes are not shared)" as &[u8];
}

#[inline(always)]
pub fn stateful_pattern(p: &crate::program::Pattern) -> bool {
    return ((p.flags & 130u8) != 0u8);
}

pub fn regexp_program<'a>(heap: &'a crate::source_vm::Heap, o: i64) -> &'a crate::program::Pattern {
    return &heap.code.patterns[(crate::source_vm::node(heap, o).function) as usize];
}

pub fn regexp_payload(heap: &mut crate::source_vm::Heap, o: i64, out: &mut bbp_rt::ArenaVec<u16>) -> bool {
    let mut bits: u8 = regexp_program(&*(heap), o).flags;
    let mut letters: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    for (_i0, &f) in (FLAG_NAMES)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if ((f.letter != 118u8) && ((bits & (1u8).wrapping_shl((i) as u32)) != 0u8)) {
            { let _pv1 = ((f.letter) as u16); (letters).push(_pv1) };
        }
    }
    if (((letters).len() as i64) > 0i64) {
        (out).push(40u16);
        (out).push(63u16);
        (out).append_slice(&(&(letters)[..])[..]);
        (out).push(41u16);
    }
    return { let _a2 = crate::source_vm::node(&*(heap), o).value; escape_units(heap, _a2, out) };
}

pub fn escape_units(heap: &mut crate::source_vm::Heap, mut pattern: crate::value::Value, out: &mut bbp_rt::ArenaVec<u16>) -> bool {
    let mut n: i64 = crate::source_vm::str_len(&*(heap), pattern);
    if (n == 0i64) {
        for &c in (b"(?:)" as &[u8])[..].iter() {
            (out).push(((c) as u16));
        }
        return true;
    }
    if !(crate::source_vm::charge(heap, n)) {
        return false;
    }
    let mut escaped: bool = false;
    let mut class: bool = false;
    for i in 0i64..(n) {
        let mut c: u16 = crate::source_vm::unit(&*(heap), pattern, i);
        if ((((c == 10u16) || (c == 13u16)) || (c == 8232u16)) || (c == 8233u16)) {
            if escaped {
                (out).pop_checked();
            }
            let text: &[u8] = if (c == 10u16) {
                b"\\n" as &[u8]
            } else if (c == 13u16) {
                b"\\r" as &[u8]
            } else if (c == 8232u16) {
                b"\\u2028" as &[u8]
            } else { b"\\u2029" as &[u8] };
            for &b in (text)[..].iter() {
                (out).push(((b) as u16));
            }
            escaped = false;
            continue;
        }
        if ((!(escaped) && (c == 47u16)) && !(class)) {
            (out).push(92u16);
        }
        if (!(escaped) && (c == 91u16)) {
            class = true;
        }
        if (!(escaped) && (c == 93u16)) {
            class = false;
        }
        (out).push(c);
        escaped = (!(escaped) && (c == 92u16));
    }
    return true;
}

pub fn last_index_key(heap: &crate::source_vm::Heap) -> crate::value::Value {
    return heap.shapes[(crate::source_vm::shape_id({ let _a0 = crate::realm::regexp_template_row(); crate::source_vm::node(heap, _a0) })) as usize].key;
}

pub fn shared_last_index(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    if (crate::value::is_number(v) && (crate::value::num(v) == 0.0f64)) {
        return true;
    }
    heap.fault = crate::source_vm::Fault::TypeError;
    return false;
}

pub fn substring(heap: &mut crate::source_vm::Heap, mut s: crate::value::Value, start: i64, end: i64) -> crate::value::Value {
    let mut h: crate::source_vm::Str = { let _a0 = ((crate::value::sid(s)) as i64); crate::source_vm::header(&*(heap), _a0) };
    if ((start == 0i64) && (end == ((h.len) as i64))) {
        return s;
    }
    if !(h.wide) {
        return { let _a1 = (((h.start) as i64)).wrapping_add(start); let _a2 = (end).wrapping_sub(start); crate::source_vm::string_ref(heap, _a1, _a2, false) };
    }
    if crate::source_vm::fits_latin1(&(crate::source_vm::wide_run(&*(heap), h))[(start) as usize..(end) as usize]) {
        let _tmp = bbp_rt::SmallSlice::<_, 8>::from_slice(&(crate::source_vm::wide_run(&*(heap), h))[(start) as usize..(end) as usize]);
        return crate::source_vm::import_text(heap, &_tmp[..]);
    }
    return { let _a3 = (((h.start) as i64)).wrapping_add(start); let _a4 = (end).wrapping_sub(start); crate::source_vm::string_ref(heap, _a3, _a4, true) };
}

pub fn regexp_string(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut o: crate::value::Value) -> crate::value::Value {
    
    if !(intrinsic_reads(&*(job.heap), o)) {
        return crate::realm::unsupported_step(job, b, b"ToString of a RegExp with properties of its own" as &[u8]);
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::from_slice(&[47u16]);
    if !({ let _a0 = { let _a1 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value; escape_units(job.heap, _a0, &mut units) }) {
        return crate::value::js_undefined();
    }
    (units).push(47u16);
    let mut f: crate::value::Value = { let _a2 = (({ let _a3 = ((crate::value::id(o)) as i64); regexp_program(&*(job.heap), _a3) }.flags) as i64); flags_text(job.heap, _a2) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    crate::source_vm::append_utf16(&*(job.heap), f, &mut units);
    return crate::source_vm::string(job.heap, &(units)[..]);
}

pub fn intrinsic_reads(heap: &crate::source_vm::Heap, mut o: crate::value::Value) -> bool {
    return ((is_regexp_object(heap, o) && template_layout(heap, o)) && crate::source_vm::same_bits({ let _a0: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(o)) as i64); crate::source_vm::node(heap, _a1) }); crate::source_vm::proto(&_a0, &(heap.extras)[..]) }, crate::value::object(crate::realm::regexp_prototype_row())));
}

pub fn is_regexp_object(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return ((crate::value::is_object(v) && (((crate::value::id(v)) as i64) < ((heap.nodes).len() as i64))) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) }.kind == 34i8));
}

pub fn template_layout(heap: &crate::source_vm::Heap, mut r: crate::value::Value) -> bool {
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(r)) as i64); crate::source_vm::node(heap, _a0) });
    return (((n.kind == 34i8) && !(crate::source_vm::initialized(&n))) && (crate::source_vm::shape_id(&n) == crate::source_vm::shape_id({ let _a1 = crate::realm::regexp_template_row(); crate::source_vm::node(heap, _a1) })));
}

pub fn flags_text(heap: &mut crate::source_vm::Heap, bits: i64) -> crate::value::Value {
    let mut text: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    for (_i0, &f) in (FLAG_NAMES)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if ((bits & (1i64).wrapping_shl((i) as u32)) != 0i64) {
            { let _pv1 = f.letter; (text).push(_pv1) };
        }
    }
    return crate::source_vm::key_named(heap, &(text)[..]);
}

pub fn escape_pattern(heap: &mut crate::source_vm::Heap, mut pattern: crate::value::Value) -> crate::value::Value {
    if (crate::source_vm::str_len(&*(heap), pattern) == 0i64) {
        return crate::source_vm::key_named(heap, b"(?:)" as &[u8]);
    }
    let mut out: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    if !(escape_units(heap, pattern, &mut out)) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::string(heap, &(out)[..]);
}

pub fn define_shared_regexp(job: &mut crate::source_vm::Job<'_>, mut k: crate::value::Value, mut d: crate::descriptors::PropertyDescriptor) -> bool {
    
    if ((((!(crate::source_vm::same_bits(k, last_index_key(&*(job.heap)))) || d.has_get) || d.has_set) || (d.has_configurable && d.configurable)) || (d.has_enumerable && d.enumerable)) {
        return false;
    }
    if (d.has_writable && !(d.writable)) {
        crate::realm::type_error(job, shared_writable_message());
        return false;
    }
    if (d.has_value && !({ let _a0 = d.value; shared_last_index(job.heap, _a0) })) {
        job.heap.fault = crate::source_vm::Fault::None;
        crate::realm::type_error(job, shared_last_index_message());
        return false;
    }
    return true;
}

pub fn shared_writable_message<'a>() -> &'a [u8] {
    return b"unsupported operation: a shared regex value's lastIndex stays writable" as &[u8];
}

pub fn regexp_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value) -> crate::value::Value {
    
    if (b == crate::realm::Builtin::RegExpSpecies) {
        return receiver;
    }
    let mut own: bool = is_regexp_object(&*(job.heap), receiver);
    let mut prototype: bool = (crate::value::is_object(receiver) && (((crate::value::id(receiver)) as i64) == crate::realm::regexp_prototype_row()));
    if (b == crate::realm::Builtin::RegExpPrototypeSource) {
        if own {
            return { let _a0 = { let _a1 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value; escape_pattern(job.heap, _a0) };
        }
        if prototype {
            return crate::source_vm::key_named(job.heap, b"(?:)" as &[u8]);
        }
        return crate::realm::type_error(job, b"RegExp.prototype.source getter called on a non-RegExp" as &[u8]);
    }
    for (_i2, &g) in (FLAG_GETTERS)[..].iter().enumerate() {
        let i: i64 = _i2 as i64;
        if (g != b) {
            continue;
        }
        if own {
            return crate::value::boolean((({ let _a3 = ((crate::value::id(receiver)) as i64); regexp_program(&*(job.heap), _a3) }.flags & (1u8).wrapping_shl((i) as u32)) != 0u8));
        }
        if prototype {
            return crate::value::js_undefined();
        }
        return crate::realm::type_error(job, b"RegExp flag getter called on a non-RegExp" as &[u8]);
    }
    job.heap.fault = crate::source_vm::Fault::InvalidState;
    return crate::value::js_undefined();
}

pub fn start_regexp_native(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    if (b == crate::realm::Builtin::RegExp) {
        { let _a0 = crate::value::js_undefined(); start_regexp(job, args, base, _a0) };
        return;
    }
    if regexp_matching(b) {
        { let _a1 = crate::realm::arg(args, 0i64); start_exec(job, b, receiver, _a1, base) };
        return;
    }
    if crate::regexp_replace::replace_native(b) {
        crate::regexp_replace::start_replace(job, b, receiver, args, base);
        return;
    }
    if crate::regexp_symbols::symbols_native(b) {
        crate::regexp_symbols::start_symbols(job, b, receiver, args, base);
        return;
    }
    
    if !(crate::value::is_object(receiver)) {
        { let _a2 = if (b == crate::realm::Builtin::RegExpPrototypeFlags) {
            b"RegExp.prototype.flags getter called on a non-object" as &[u8]
        } else { b"RegExp.prototype.toString called on a non-object" as &[u8] }; crate::realm::type_error(job, _a2) };
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv3 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: receiver, argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::RegExp { which: b, }, }; (job.frames).push(_pv3) };
    crate::array_methods::get_named(job, b, receiver, if (b == crate::realm::Builtin::RegExpPrototypeFlags) {
        &(FLAG_NAMES[(0i64) as usize].name)[..]
    } else { b"source" as &[u8] });
}

pub fn start_regexp(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value], base: i64, mut nt: crate::value::Value) {
    
    let mut pattern: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut flags: crate::value::Value = crate::realm::arg(args, 1i64);
    let mut state: i64 = if (crate::value::is_undefined(nt) && crate::value::is_undefined(flags)) {
        1i64
    } else { 0i64 };
    let mut p: crate::value::Value = pattern;
    let mut f: crate::value::Value = flags;
    if is_regexp_object(&*(job.heap), pattern) {
        state |= 2i64;
        p = { let _a0 = ((crate::value::id(pattern)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value;
        if crate::value::is_undefined(flags) {
            f = { let _a1 = (({ let _a2 = ((crate::value::id(pattern)) as i64); regexp_program(&*(job.heap), _a2) }.flags) as i64); flags_text(job.heap, _a1) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
        }
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv3 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: nt, receiver: pattern, argument_count: 0i64, input: p, output: f, index: state, native: crate::source_vm::Native::RegExp { which: crate::realm::Builtin::RegExp, }, }; (job.frames).push(_pv3) };
    if !({ let _a4 = crate::realm::Builtin::RegExp; start_is_regexp(job, _a4, pattern) }) {
        { let _a5 = crate::value::js_undefined(); crate::array_methods::push_operand(job, _a5) };
    }
}

pub fn start_exec(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut r: crate::value::Value, mut input: crate::value::Value, base: i64) {
    
    if (b == crate::realm::Builtin::RegExpPrototypeTest) {
        if !(crate::value::is_object(r)) {
            crate::realm::type_error(job, b"RegExp.prototype.test called on a non-object" as &[u8]);
            return;
        }
    } else if !(is_regexp_object(&*(job.heap), r)) {
        crate::realm::type_error(job, b"RegExp.prototype.exec called on an object that is not a RegExp" as &[u8]);
        return;
    }
    let mut v: crate::value::Value = crate::source_vm::form_value(job.heap, input);
    if crate::value::is_object(v) {
        let mut at: i64 = { let _a0 = crate::value::js_undefined(); exec_frame(job, -1i64, b, r, _a0, base, 0i64) };
        if ((at < 0i64) || !(crate::array_methods::push_operand(job, v))) {
            return;
        }
        let (mut ready, mut s) = regexp_text(job, b);
        return;
    }
    let mut s: crate::value::Value = crate::realm::primitive_string(job, b, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    exec_string(job, -1i64, b, r, s, base);
}

pub fn exec_frame(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut r: crate::value::Value, mut s: crate::value::Value, base: i64, pc: i64) -> i64 {
    if (at >= 0i64) {
        job.frames[(at) as usize].pc = pc;
        job.frames[(at) as usize].input = s;
        return at;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return -1i64;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: pc, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: r, argument_count: 0i64, input: s, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::RegExp { which: b, }, }; (job.frames).push(_pv0) };
    return (((job.frames).len() as i64)).wrapping_sub(1i64);
}

pub fn regexp_text(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin) -> (bool, crate::value::Value) {
    
    let mut v: crate::value::Value = { let _a0 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a0) };
    if crate::value::is_object(v) {
        if !(crate::source_vm::convertible(&*(job.heap), v)) {
            crate::realm::unsupported_step(job, b, b"ToString of a light-cljs runtime value" as &[u8]);
            return (false, crate::value::js_undefined());
        }
        (job.operands).push(v);
        { let _a1 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a1, true, 1i64, 1i64) };
        return (false, crate::value::js_undefined());
    }
    return (true, crate::realm::primitive_string(job, b, v));
}

pub fn exec_string(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut r: crate::value::Value, mut s: crate::value::Value, base: i64) {
    
    if (b == crate::realm::Builtin::RegExpPrototypeExec) {
        exec_last_index(job, at, b, r, s, base);
        return;
    }
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"exec" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, r, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(getter) {
        let mut f: i64 = exec_frame(job, at, b, r, s, base, 1i64);
        if (f >= 0i64) {
            crate::array_callbacks::run_getter(job, b, getter, r);
        }
        return;
    }
    exec_method(job, at, b, r, s, v, base);
}

pub fn exec_last_index(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut r: crate::value::Value, mut s: crate::value::Value, base: i64) {
    
    let mut v: crate::value::Value = crate::value::js_undefined();
    let mut getter: crate::value::Value = crate::value::js_undefined();
    if template_layout(&*(job.heap), r) {
        v = { let _a0 = ((crate::value::id(r)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.namespace_value;
    } else {
        { let (_ma1_0, _ma1_1) = { let _a2 = last_index_key(&*(job.heap)); crate::source_vm::lookup(job.heap, r, _a2) }; v = _ma1_0; getter = _ma1_1; }
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
    }
    if crate::value::is_object(getter) {
        let mut f: i64 = exec_frame(job, at, b, r, s, base, 3i64);
        if (f >= 0i64) {
            crate::array_callbacks::run_getter(job, b, getter, r);
        }
        return;
    }
    let mut x: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    if crate::value::is_object(x) {
        let mut f: i64 = exec_frame(job, at, b, r, s, base, 3i64);
        if ((f < 0i64) || !(crate::array_methods::push_operand(job, x))) {
            return;
        }
        let (mut last, mut done) = crate::array_methods::length_value(job, b);
        return;
    }
    let mut n: f64 = crate::realm::primitive_number(job, b, x);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    { let _a3 = { let _a4 = if !((n > 0.0f64)) {
        0.0f64
    } else { crate::gs_std_std::min__f64(crate::gs_std_math::trunc__f64(n), crate::array_methods::max_safe_integer()) }; builtin_exec(job, b, r, s, _a4) }; exec_answer(job, at, base, _a3) };
}

pub fn builtin_exec(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut r: crate::value::Value, mut s: crate::value::Value, last: f64) -> crate::value::Value {
    
    let mut test: bool = (b == crate::realm::Builtin::RegExpPrototypeTest);
    let mut p: crate::program::Pattern = { let _a0 = ((crate::value::id(r)) as i64); *(regexp_program(&*(job.heap), _a0)) };
    let mut stateful: bool = ((p.flags & 130u8) != 0u8);
    let mut h: crate::source_vm::Str = { let _a1 = ((crate::value::sid(s)) as i64); crate::source_vm::header(&*(job.heap), _a1) };
    let mut len: i64 = ((h.len) as i64);
    let mut from: i64 = 0i64;
    if stateful {
        if (last > ((len) as f64)) {
            if !(set_last_index(job, b, r, 0i64)) {
                return crate::value::js_undefined();
            }
            return if test {
                crate::value::boolean(false)
            } else { crate::value::js_null() };
        }
        from = ((last) as i64);
    }
    let mut m: crate::regexp_match::Matcher = crate::regexp_match::Matcher { caps: bbp_rt::ArenaVec::new(), reps: bbp_rt::ArenaVec::new(), trail: bbp_rt::ArenaVec::new(), stack: bbp_rt::ArenaVec::new(), used: 0i64, allowance: 0i64, };
    m.allowance = crate::gs_std_std::min__i64(crate::regexp_match::max_match_steps(), (job.heap.limits.work).wrapping_sub(job.heap.work));
    let mut first: i64 = ((p.start) as i64);
    let mut count: i64 = (((p.instructions).wrapping_add(p.members)) as i64);
    let ops: &[crate::program::PatternOp] = &(job.heap.code.pattern_ops)[(first) as usize..((first).wrapping_add(count)) as usize];
    let mut status: i64 = if h.wide {
        crate::regexp_match::search__u16(&mut m, ops, p, crate::source_vm::wide_run(&*(job.heap), h), from)
    } else { crate::regexp_match::search__u8(&mut m, ops, p, crate::source_vm::narrow_run(&*(job.heap), h), from) };
    if (status == 2i64) {
        { let _a2 = m.allowance; step_limit(job, &m, _a2) };
        return crate::value::js_undefined();
    }
    if (status == 4i64) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    if !({ let _a3 = m.used; crate::source_vm::charge(job.heap, _a3) }) {
        return crate::value::js_undefined();
    }
    if (status == 0i64) {
        if (stateful && !(set_last_index(job, b, r, 0i64))) {
            return crate::value::js_undefined();
        }
        return if test {
            crate::value::boolean(false)
        } else { crate::value::js_null() };
    }
    if (stateful && !({ let _a4 = m.caps[(1i64) as usize]; set_last_index(job, b, r, _a4) })) {
        return crate::value::js_undefined();
    }
    let mut units: i64 = 0i64;
    for g in 0u32..(p.captures) {
        let mut i: i64 = ((g) as i64);
        if (m.caps[((2i64).wrapping_mul(i)) as usize] >= 0i64) {
            units = (units).wrapping_add((m.caps[(((2i64).wrapping_mul(i)).wrapping_add(1i64)) as usize]).wrapping_sub(bbp_rt::idx_nobc(&(m.caps)[..], ((2i64).wrapping_mul(i)) as usize)));
        }
    }
    if (units > (m.allowance).wrapping_sub(m.used)) {
        { let _a5 = (m.allowance).wrapping_sub(m.used); step_limit(job, &m, _a5) };
        return crate::value::js_undefined();
    }
    if !(crate::source_vm::charge(job.heap, units)) {
        return crate::value::js_undefined();
    }
    if test {
        return crate::value::boolean(true);
    }
    return match_array(job, s, p, &(m.caps)[..]);
}

pub fn set_last_index(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut r: crate::value::Value, n: i64) -> bool {
    
    let mut k: crate::value::Value = last_index_key(&*(job.heap));
    if (template_layout(&*(job.heap), r) && { let _a0 = ((crate::value::id(r)) as i64); crate::source_vm::writable(&*(job), _a0) }) {
        { let _a1 = ((crate::value::id(r)) as i64); crate::source_vm::node_mut(job.heap, _a1) }.namespace_value = crate::value::number(((n) as f64));
        { let _a2 = ((crate::value::id(r)) as i64); crate::source_vm::note_proto_write(job.heap, _a2) };
        { let _a3 = crate::value::number(((n) as f64)); crate::source_vm::record(job, r, k, _a3) };
        return (job.heap.fault == crate::source_vm::Fault::None);
    }
    if { let _a4 = crate::value::number(((n) as f64)); crate::array_methods::set_or_throw(job, b, r, k, _a4) } {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
    }
    return (job.heap.fault == crate::source_vm::Fault::None);
}

pub fn step_limit(job: &mut crate::source_vm::Job<'_>, m: &crate::regexp_match::Matcher, unspent: i64) {
    
    if (m.allowance < crate::regexp_match::max_match_steps()) {
        job.heap.fault = crate::source_vm::Fault::WorkLimit;
        return;
    }
    if !(crate::source_vm::charge(job.heap, unspent)) {
        return;
    }
    (job.detail).clear();
    for &c in (b"regular expression step limit exceeded" as &[u8])[..].iter() {
        (job.detail).push(((c) as u16));
    }
    job.heap.fault = crate::source_vm::Fault::RangeError;
}

pub fn match_array(job: &mut crate::source_vm::Job<'_>, mut s: crate::value::Value, mut p: crate::program::Pattern, caps: &[i64]) -> crate::value::Value {
    
    let mut groups: i64 = ((p.captures) as i64);
    let mut values: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    for g in 0i64..(groups) {
        { let _pv0 = if (caps[((2i64).wrapping_mul(g)) as usize] < 0i64) {
            crate::value::js_undefined()
        } else { { let _a1 = caps[((2i64).wrapping_mul(g)) as usize]; let _a2 = caps[(((2i64).wrapping_mul(g)).wrapping_add(1i64)) as usize]; substring(job.heap, s, _a1, _a2) } }; (values).push(_pv0) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    let mut a: crate::value::Value = new_array(job.heap, &(values)[..]);
    if (((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a3 = crate::value::number(((caps[(0i64) as usize]) as f64)); result_property(job.heap, a, b"index" as &[u8], _a3) })) || !(result_property(job.heap, a, b"input" as &[u8], s))) {
        return crate::value::js_undefined();
    }
    let mut indices: bool = ((p.flags & 1u8) != 0u8);
    let mut pairs: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    if indices {
        for g in 0i64..(groups) {
            if (caps[((2i64).wrapping_mul(g)) as usize] < 0i64) {
                { let _pv4 = crate::value::js_undefined(); (pairs).push(_pv4) };
                continue;
            }
            let mut start: f64 = ((caps[((2i64).wrapping_mul(g)) as usize]) as f64);
            let mut end: f64 = ((caps[(((2i64).wrapping_mul(g)).wrapping_add(1i64)) as usize]) as f64);
            { let _pv5 = { let _a6: [crate::value::Value; 2] = [crate::value::number(start), crate::value::number(end)]; new_array(job.heap, &_a6[..]) }; (pairs).push(_pv5) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
        }
    }
    let mut keys: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut named: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut named_pairs: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut group_keys: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut order: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    let mut names: i64 = ((((p.start).wrapping_add(p.instructions)).wrapping_add(p.members)) as i64);
    for g in 0i64..(groups) {
        { let _pv7 = crate::value::js_undefined(); (group_keys).push(_pv7) };
        if ((g == 0i64) || (job.heap.code.pattern_ops[(((names).wrapping_add(g)).wrapping_sub(1i64)) as usize].c == 0u32)) {
            continue;
        }
        let mut row: crate::program::PatternOp = job.heap.code.pattern_ops[(((names).wrapping_add(g)).wrapping_sub(1i64)) as usize];
        let mut at: i64 = (((p.units).wrapping_add(row.a)) as i64);
        let mut n: i64 = ((row.b) as i64);
        let _name_u = bbp_rt::SmallSlice::<_, 8>::from_slice(&(job.heap.code.units)[(at) as usize..((at).wrapping_add(n)) as usize]);
        let mut k: crate::value::Value = name_key(job.heap, &_name_u[..]);
        if ((job.heap.fault != crate::source_vm::Fault::None) || !(crate::source_vm::charge(job.heap, 1i64))) {
            return crate::value::js_undefined();
        }
        group_keys[(g) as usize] = k;
        let mut sid: i64 = ((crate::value::sid(k)) as i64);
        { let _pv8 = ((sid).wrapping_mul(4294967296i64)).wrapping_add(g); (order).push(_pv8) };
    }
    crate::gs_std_std::sort__i64(&mut (order)[..]);
    let mut first: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    (first).resize_with_val((groups) as usize, -1i64);
    let mut slot: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
    (slot).resize_with_val((groups) as usize, -1i64);
    for (_i9, &x) in (order)[..].iter().enumerate() {
        let i: i64 = _i9 as i64;
        let mut g: i64 = bbp_rt::euclid_mod(x, 4294967296i64);
        { let _ix10 = (g) as usize; let _rhs11 = if ((i > 0i64) && ((bbp_rt::idx_nobc(&(order)[..], ((i).wrapping_sub(1i64)) as usize) / 4294967296i64) == (x / 4294967296i64))) {
            first[(bbp_rt::euclid_mod(bbp_rt::idx_nobc(&(order)[..], ((i).wrapping_sub(1i64)) as usize), 4294967296i64)) as usize]
        } else { g }; first[_ix10] = _rhs11; }
    }
    for g in (1i64)..(groups) {
        if (bbp_rt::idx_nobc(&(first)[..], (g) as usize) < 0i64) {
            continue;
        }
        if (bbp_rt::idx_nobc(&(first)[..], (g) as usize) == g) {
            { let _ix12 = (g) as usize; let _rhs13 = ((keys).len() as i64); slot[_ix12] = _rhs13; }
            { let _pv14 = group_keys[(g) as usize]; (keys).push(_pv14) };
            { let _pv15 = values[(g) as usize]; (named).push(_pv15) };
            { let _pv16 = if indices {
                pairs[(g) as usize]
            } else { crate::value::js_undefined() }; (named_pairs).push(_pv16) };
            continue;
        }
        let mut j: i64 = slot[(bbp_rt::idx_nobc(&(first)[..], (g) as usize)) as usize];
        if !(crate::value::is_undefined(values[(g) as usize])) {
            { let _ix17 = (j) as usize; let _rhs18 = bbp_rt::idx_nobc(&(values)[..], (g) as usize); named[_ix17] = _rhs18; }
            if indices {
                { let _ix19 = (j) as usize; let _rhs20 = pairs[(g) as usize]; named_pairs[_ix19] = _rhs20; }
            }
        }
    }
    let mut group_object: crate::value::Value = crate::value::js_undefined();
    let mut pair_groups: crate::value::Value = crate::value::js_undefined();
    let mut has_names: bool = (((keys).len() as i64) > 0i64);
    if has_names {
        group_object = { let _a21 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::NodeLink::Null); crate::source_vm::allocate(job.heap, _a21) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        for (_i22, &k) in (keys)[..].iter().enumerate() {
            let j: i64 = _i22 as i64;
            if !({ let _a23 = ((crate::value::id(group_object)) as i64); let _a24 = named[(j) as usize]; let _a25 = crate::source_vm::attrs_data(); crate::source_vm::add_own(job.heap, _a23, k, _a24, _a25) }) {
                return crate::value::js_undefined();
            }
        }
    }
    if !(result_property(job.heap, a, b"groups" as &[u8], group_object)) {
        return crate::value::js_undefined();
    }
    if indices {
        let mut pa: crate::value::Value = new_array(job.heap, &(pairs)[..]);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if has_names {
            pair_groups = { let _a26 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::NodeLink::Null); crate::source_vm::allocate(job.heap, _a26) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            for (_i27, &k) in (keys)[..].iter().enumerate() {
                let j: i64 = _i27 as i64;
                if !({ let _a28 = ((crate::value::id(pair_groups)) as i64); let _a29 = named_pairs[(j) as usize]; let _a30 = crate::source_vm::attrs_data(); crate::source_vm::add_own(job.heap, _a28, k, _a29, _a30) }) {
                    return crate::value::js_undefined();
                }
            }
        }
        if (!(result_property(job.heap, pa, b"groups" as &[u8], pair_groups)) || !(result_property(job.heap, a, b"indices" as &[u8], pa))) {
            return crate::value::js_undefined();
        }
    }
    return a;
}

pub fn name_key(heap: &mut crate::source_vm::Heap, units: &[u16]) -> crate::value::Value {
    if crate::source_vm::fits_latin1(units) {
        let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        for &u in (units)[..].iter() {
            { let _pv0 = ((u) as u8); (bytes).push(_pv0) };
        }
        return crate::source_vm::key_named(heap, &(bytes)[..]);
    }
    let mut t: crate::value::Value = crate::source_vm::string(heap, units);
    return if (heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::intern(heap, t)
    } else { crate::value::js_undefined() };
}

pub fn exec_answer(job: &mut crate::source_vm::Job<'_>, at: i64, base: i64, mut v: crate::value::Value) {
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (at >= 0i64) {
        { let _a0 = job.frames[(at) as usize]; crate::source_vm::finish_native(job, _a0, v) };
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    if (((job.frames).len() as i64) == 0i64) {
        crate::source_vm::deliver(job, v);
    } else {
        crate::array_methods::push_operand(job, v);
    }
}

pub fn exec_method(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut r: crate::value::Value, mut s: crate::value::Value, mut f: crate::value::Value, base: i64) {
    
    if (crate::function_calls::is_callable(&*(job.heap), f) && !(builtin_exec_function(&*(job.heap), f))) {
        let mut x: i64 = exec_frame(job, at, b, r, s, base, 2i64);
        if (x >= 0i64) {
            { let _a0: [crate::value::Value; 1] = [s]; crate::function_calls::call_accessor(job, f, r, &_a0[..]) };
        }
        return;
    }
    if !(is_regexp_object(&*(job.heap), r)) {
        crate::realm::type_error(job, b"RegExp.prototype.test called on an object that is neither a RegExp nor has a callable exec" as &[u8]);
        return;
    }
    exec_last_index(job, at, b, r, s, base);
}

pub fn builtin_exec_function(heap: &crate::source_vm::Heap, mut f: crate::value::Value) -> bool {
    return ((crate::value::is_object(f) && ({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(heap, _a0) }.kind == 4i8)) && ({ let _a1 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(heap, _a1) } == crate::realm::Builtin::RegExpPrototypeExec));
}

pub fn is_regexp_answer(heap: &crate::source_vm::Heap, mut v: crate::value::Value, mut matcher: crate::value::Value) -> bool {
    return if crate::value::is_undefined(matcher) {
        is_regexp_object(heap, v)
    } else { crate::source_vm::truthy(heap, matcher) };
}

pub fn regexp_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    match b {
        crate::realm::Builtin::RegExp => {
            regexp_constructor_step(job, frame);
        },
        crate::realm::Builtin::RegExpPrototypeFlags => {
            regexp_flags_step(job, frame);
        },
        crate::realm::Builtin::RegExpPrototypeToString => {
            regexp_to_string_step(job, frame);
        },
        crate::realm::Builtin::RegExpPrototypeExec | crate::realm::Builtin::RegExpPrototypeTest => {
            exec_step(job, frame, b);
        },
        crate::realm::Builtin::StringPrototypeReplace | crate::realm::Builtin::StringPrototypeReplaceAll | crate::realm::Builtin::RegExpPrototypeReplace => {
            crate::regexp_replace::replace_step(job, b);
        },
        _ => if crate::regexp_symbols::symbols_native(b) {
            crate::regexp_symbols::symbols_step(job, b);
        } else {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn regexp_constructor_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut b: crate::realm::Builtin = crate::realm::Builtin::RegExp;
    if (((job.operands).len() as i64) <= frame.operand_base) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    match frame.pc {
        0i64 => {
            let mut m: crate::value::Value = (job.operands).pop_checked();
            let mut state: i64 = frame.index;
            if { let _a0 = frame.receiver; is_regexp_answer(&*(job.heap), _a0, m) } {
                state |= 4i64;
            } else {
                state &= -2i64;
            }
            job.frames[(at) as usize].index = state;
            if ((state & 1i64) != 0i64) {
                regexp_read(job, at, 1i64);
            } else {
                regexp_after_match(job, at);
            }
        },
        1i64 => {
            let mut c: crate::value::Value = (job.operands).pop_checked();
            if (crate::value::is_object(c) && (((crate::value::id(c)) as i64) == crate::realm::regexp_row())) {
                { let _a1 = frame.receiver; crate::source_vm::finish_native(job, frame, _a1) };
                return;
            }
            regexp_after_match(job, at);
        },
        2i64 => {
            { let _ix2 = (at) as usize; let _rhs3 = (job.operands).pop_checked(); job.frames[_ix2].input = _rhs3; }
            regexp_read(job, at, 3i64);
        },
        3i64 => {
            { let _ix4 = (at) as usize; let _rhs5 = (job.operands).pop_checked(); job.frames[_ix4].output = _rhs5; }
            regexp_read(job, at, 4i64);
        },
        4i64 => {
            let mut p: crate::value::Value = (job.operands).pop_checked();
            { let _ix6 = (at) as usize; let _rhs7 = if crate::value::is_object(p) {
                p
            } else { crate::value::object(crate::realm::regexp_prototype_row()) }; job.frames[_ix6].callee = _rhs7; }
            { let _ix8 = (at) as usize; let _rhs9 = (frame.index | 8i64); job.frames[_ix8].index = _rhs9; }
            regexp_read(job, at, 5i64);
        },
        5i64 => {
            let (mut ready, mut s) = regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            job.frames[(at) as usize].input = s;
            regexp_read(job, at, 6i64);
        },
        6i64 => {
            let (mut ready, mut s) = regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            let mut r: i64 = { let _a10 = frame.input; crate::runtime_compile::compile_pattern(job, _a10, s) };
            if (r < 0i64) {
                return;
            }
            let mut o: crate::value::Value = { let _a11 = frame.input; let _a12 = frame.callee; new_regexp(job, r, _a11, _a12) };
            if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::source_vm::finish_native(job, frame, o);
            }
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn regexp_read(job: &mut crate::source_vm::Job<'_>, at: i64, pc: i64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::RegExp;
    job.frames[(at) as usize].pc = pc;
    let mut f: crate::source_vm::Frame = bbp_rt::idx_nobc(&(job.frames)[..], (at) as usize);
    match pc {
        1i64 => {
            { let _a0 = f.receiver; crate::array_methods::get_named(job, b, _a0, b"constructor" as &[u8]) };
        },
        2i64 => {
            { let _a1 = f.receiver; crate::array_methods::get_named(job, b, _a1, b"source" as &[u8]) };
        },
        3i64 => if crate::value::is_undefined(f.output) {
            { let _a2 = f.receiver; crate::array_methods::get_named(job, b, _a2, b"flags" as &[u8]) };
        } else {
            { let _a3 = f.output; crate::array_methods::push_operand(job, _a3) };
        },
        4i64 => {
            if !(crate::value::is_object(f.callee)) {
                { let _a4 = crate::value::js_undefined(); crate::array_methods::push_operand(job, _a4) };
                return;
            }
            let (mut proto, mut getter) = { let _a5 = f.callee; crate::source_vm::closure_prototype(job, _a5) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if crate::value::is_object(getter) {
                { let _a6 = f.callee; crate::array_callbacks::run_getter(job, b, getter, _a6) };
            } else {
                { let _a7 = if crate::value::is_object(proto) {
                    proto
                } else { crate::value::js_undefined() }; crate::array_methods::push_operand(job, _a7) };
            }
        },
        5i64 => {
            { let _a8 = if crate::value::is_undefined(f.input) {
                crate::source_vm::key_named(job.heap, b"" as &[u8])
            } else { f.input }; crate::array_methods::push_operand(job, _a8) };
        },
        6i64 => {
            { let _a9 = if crate::value::is_undefined(f.output) {
                crate::source_vm::key_named(job.heap, b"" as &[u8])
            } else { f.output }; crate::array_methods::push_operand(job, _a9) };
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn regexp_after_match(job: &mut crate::source_vm::Job<'_>, at: i64) {
    let mut state: i64 = job.frames[(at) as usize].index;
    { let _a0 = if (((state & 4i64) != 0i64) && ((state & 2i64) == 0i64)) {
        2i64
    } else { 4i64 }; regexp_read(job, at, _a0) };
}

pub fn new_regexp(job: &mut crate::source_vm::Job<'_>, program: i64, mut source: crate::value::Value, mut proto: crate::value::Value) -> crate::value::Value {
    
    let t: crate::source_vm::Node = *({ let _a0 = crate::realm::regexp_template_row(); crate::source_vm::node(&*(job.heap), _a0) });
    return { let _a1 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 34i8, flags: 0u8, small: 1u8, tail: 0u8, link: 0u32, shape_or_count: crate::source_vm::shape_id(&t), keys: 0u32, function: ((program) as u32), length: 0u32, start: 0u32, count: 0u32, value: source, namespace_value: crate::value::number(0.0f64), }, crate::source_vm::compact_link(proto)); crate::source_vm::allocate(job.heap, _a1) };
}

pub fn regexp_flags_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (((frame.pc < 0i64) || (frame.pc >= 8i64)) || (((job.operands).len() as i64) <= frame.operand_base)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut v: crate::value::Value = (job.operands).pop_checked();
    let mut bits: i64 = (frame.argument_count | if crate::source_vm::truthy(&*(job.heap), v) {
        (1i64).wrapping_shl((frame.pc) as u32)
    } else { 0i64 });
    if ((frame.pc).wrapping_add(1i64) == 8i64) {
        let mut s: crate::value::Value = flags_text(job.heap, bits);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::finish_native(job, frame, s);
        }
        return;
    }
    job.frames[(at) as usize].argument_count = bits;
    { let _ix0 = (at) as usize; let _rhs1 = (frame.pc).wrapping_add(1i64); job.frames[_ix0].pc = _rhs1; }
    { let _a2 = crate::realm::Builtin::RegExpPrototypeFlags; let _a3 = frame.receiver; crate::array_methods::get_named(job, _a2, _a3, &(FLAG_NAMES[((frame.pc).wrapping_add(1i64)) as usize].name)[..]) };
}

pub fn regexp_to_string_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut b: crate::realm::Builtin = crate::realm::Builtin::RegExpPrototypeToString;
    if (((frame.pc < 0i64) || (frame.pc > 1i64)) || (((job.operands).len() as i64) <= frame.operand_base)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let (mut ready, mut s) = regexp_text(job, b);
    if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
        return;
    }
    if (frame.pc == 0i64) {
        job.frames[(at) as usize].input = s;
        job.frames[(at) as usize].pc = 1i64;
        { let _a0 = frame.receiver; crate::array_methods::get_named(job, b, _a0, b"flags" as &[u8]) };
        return;
    }
    if !(crate::value::is_string(frame.input)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::from_slice(&[47u16]);
    { let _a1 = frame.input; crate::source_vm::append_utf16(&*(job.heap), _a1, &mut units) };
    (units).push(47u16);
    crate::source_vm::append_utf16(&*(job.heap), s, &mut units);
    let mut text: crate::value::Value = crate::source_vm::string(job.heap, &(units)[..]);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::finish_native(job, frame, text);
    }
}

pub fn exec_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (((job.operands).len() as i64) <= frame.operand_base) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    match frame.pc {
        0i64 => {
            let (mut ready, mut s) = regexp_text(job, b);
            if (!(ready) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            { let _a0 = frame.receiver; let _a1 = frame.operand_base; exec_string(job, at, b, _a0, s, _a1) };
        },
        1i64 => {
            let mut f: crate::value::Value = (job.operands).pop_checked();
            { let _a2 = frame.receiver; let _a3 = frame.input; let _a4 = frame.operand_base; exec_method(job, at, b, _a2, _a3, f, _a4) };
        },
        2i64 => {
            let mut v: crate::value::Value = (job.operands).pop_checked();
            if crate::value::is_null(v) {
                { let _a5 = crate::value::boolean(false); crate::source_vm::finish_native(job, frame, _a5) };
                return;
            }
            if !(crate::value::is_object(v)) {
                crate::realm::type_error(job, b"RegExp exec method returned something other than an object or null" as &[u8]);
                return;
            }
            { let _a6 = crate::value::boolean(true); crate::source_vm::finish_native(job, frame, _a6) };
        },
        3i64 => {
            let (mut last, mut done) = crate::array_methods::length_value(job, b);
            if (!(done) || (job.heap.fault != crate::source_vm::Fault::None)) {
                return;
            }
            { let _a7 = frame.operand_base; let _a8 = { let _a9 = frame.receiver; let _a10 = frame.input; builtin_exec(job, b, _a9, _a10, last) }; exec_answer(job, at, _a7, _a8) };
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn form_regex(job: &mut crate::source_vm::Job<'_>, mut source: crate::value::Value, mut flags: crate::value::Value) -> crate::value::Value {
    
    if (!(crate::value::is_string(source)) || !(crate::value::is_string(flags))) {
        return crate::realm::type_error(job, b"formRegex expects regex source and flags strings" as &[u8]);
    }
    let mut r: i64 = crate::runtime_compile::compile_pattern(job, source, flags);
    if (r < 0i64) {
        if (job.heap.fault != crate::source_vm::Fault::SyntaxError) {
            return crate::value::js_undefined();
        }
        let mut message: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
        for &c in (b"formRegex expects valid regex source and flags: " as &[u8])[..].iter() {
            (message).push(((c) as u16));
        }
        (message).append_slice(&(&(job.detail)[..])[..]);
        (job.detail).clear();
        (job.detail).append_slice(&(&(message)[..])[..]);
        job.heap.fault = crate::source_vm::Fault::TypeError;
        return crate::value::js_undefined();
    }
    if stateful_pattern(&job.heap.code.patterns[(r) as usize]) {
        return crate::realm::type_error(job, b"formRegex expects regex flags without g or y" as &[u8]);
    }
    return new_shared_regexp(job.heap, r, source);
}

pub fn new_shared_regexp(heap: &mut crate::source_vm::Heap, program: i64, mut source: crate::value::Value) -> crate::value::Value {
    let t: crate::source_vm::Node = *({ let _a0 = crate::realm::regexp_template_row(); crate::source_vm::node(&*(heap), _a0) });
    return { let _a1 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 34i8, flags: 6u8, small: 1u8, tail: 0u8, link: 0u32, shape_or_count: crate::source_vm::shape_id(&t), keys: 0u32, function: ((program) as u32), length: 0u32, start: 0u32, count: 0u32, value: source, namespace_value: crate::value::number(0.0f64), }, crate::source_vm::object_link(crate::realm::regexp_prototype_row())); crate::source_vm::allocate(heap, _a1) };
}

pub fn regexp_literal(job: &mut crate::source_vm::Job<'_>, at: i64, mut encoded: crate::value::Value) {
    
    let mut r: i64 = literal_program(&job.heap.code, at);
    if ((r < 0i64) || !(crate::value::is_string(encoded))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut p: crate::program::Pattern = job.heap.code.patterns[(r) as usize];
    if (p.failure != 0u8) {
        pattern_failure(job, p);
        return;
    }
    let mut s: crate::source_vm::Str = { let _a0 = ((crate::value::sid(encoded)) as i64); crate::source_vm::header(&*(job.heap), _a0) };
    let mut split: i64 = 0i64;
    while ((split < ((s.len) as i64)) && (crate::source_vm::unit(&*(job.heap), encoded, split) != 0u16)) {
        split = (split).wrapping_add(1i64);
    }
    if (split >= ((s.len) as i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut source: crate::value::Value = { let _a1 = ((((s.start) as i64)).wrapping_add(split)).wrapping_add(1i64); let _a2 = ((((s.len) as i64)).wrapping_sub(split)).wrapping_sub(1i64); let _a3 = s.wide; crate::source_vm::string_ref(job.heap, _a1, _a2, _a3) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut o: crate::value::Value = { let _a4 = crate::value::object(crate::realm::regexp_prototype_row()); new_regexp(job, r, source, _a4) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::array_methods::push_operand(job, o);
    }
}

pub fn literal_program(code: &crate::source_vm::Code, op: i64) -> i64 {
    let mut lo: i64 = 0i64;
    let mut hi: i64 = ((code.patterns).len() as i64);
    while (lo < hi) {
        let mut mid: i64 = (lo).wrapping_add(((hi).wrapping_sub(lo) / 2i64));
        if (((code.patterns[(mid) as usize].op) as i64) < op) {
            lo = (mid).wrapping_add(1i64);
        } else {
            hi = mid;
        }
    }
    while ((lo < ((code.patterns).len() as i64)) && (((code.patterns[(lo) as usize].op) as i64) == op)) {
        if code.patterns[(lo) as usize].literal {
            return lo;
        }
        lo = (lo).wrapping_add(1i64);
    }
    return -1i64;
}

pub fn pattern_failure(job: &mut crate::source_vm::Job<'_>, mut p: crate::program::Pattern) {
    
    (job.detail).clear();
    if (p.failure == 3u8) {
        for &c in (b"RegExp: " as &[u8])[..].iter() {
            (job.detail).push(((c) as u16));
        }
    }
    (job.detail).append_slice(&(&(job.heap.code.units)[(p.units) as usize..((p.units).wrapping_add(p.unit_count)) as usize])[..]);
    job.heap.fault = if (p.failure == 1u8) {
        crate::source_vm::Fault::SyntaxError
    } else if (p.failure == 2u8) {
        crate::source_vm::Fault::RangeError
    } else { crate::source_vm::Fault::UnsupportedOperand };
}

