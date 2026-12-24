// Emitted from crates/big-boy-pants-js/src/iterators.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum ArrayStep {
    Miss,
    Item,
    Done,
}
unsafe impl bbp_rt::Pod for ArrayStep {}
impl bbp_rt::GooseDisplay for ArrayStep {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            ArrayStep::Miss => b"ArrayStep.Miss",
            ArrayStep::Item => b"ArrayStep.Item",
            ArrayStep::Done => b"ArrayStep.Done",
        };
        out.append_slice(tag);
    }
}

pub const iteration__Values: i64 = 0i64;
pub const iteration__Keys: i64 = 1i64;
pub const iteration__Entries: i64 = 2i64;
pub const iteration__CodePoints: i64 = 3i64;
pub const iteration__MapKeys: i64 = 4i64;
pub const iteration__MapValues: i64 = 5i64;
pub const iteration__MapEntries: i64 = 6i64;
pub const iteration__SetValues: i64 = 7i64;
pub const iteration__SetEntries: i64 = 8i64;
pub const iteration__RegExpString: i64 = 9i64;

pub fn array_iterator(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value) -> crate::value::Value {
    
    let mut v: crate::value::Value = crate::source_vm::form_value(job.heap, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut o: crate::value::Value = crate::realm::to_object(job, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (crate::value::is_object(job.root_receiver) && (o == job.root_receiver)) {
        { let _a0 = ((crate::realm::code(b)) as i64); crate::source_vm::builtin_boundary(job, _a0, b"the compiler roots object as the receiver" as &[u8]) };
        return crate::value::js_undefined();
    }
    if !(crate::source_vm::convertible(&*(job.heap), o)) {
        return crate::realm::unsupported_step(job, b, b"a light-cljs runtime value as the receiver" as &[u8]);
    }
    let mut iteration: i64 = if (b == crate::realm::Builtin::ArrayPrototypeKeys) {
        1i64
    } else if (b == crate::realm::Builtin::ArrayPrototypeEntries) {
        2i64
    } else { 0i64 };
    return new_cursor(job, o, iteration);
}

pub fn new_cursor(job: &mut crate::source_vm::Job<'_>, mut source: crate::value::Value, iteration: i64) -> crate::value::Value {
    let mut proto: i64 = if (iteration == 3i64) {
        crate::realm::string_iterator_prototype_row()
    } else { crate::realm::array_iterator_prototype_row() };
    return { let _a0 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 23i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: ((iteration) as u32), length: 0u32, start: 0u32, count: 0u32, value: source, namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(proto)); crate::source_vm::allocate(job.heap, _a0) };
}

pub fn string_iterator_next(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value) -> crate::value::Value {
    
    if !(is_cursor(&*(job.heap), receiver, true)) {
        return crate::realm::type_error(job, b"not a String Iterator" as &[u8]);
    }
    let mut c: u32 = crate::value::id(receiver);
    let mut s: crate::value::Value = crate::source_vm::node(&*(job.heap), ((c) as i64)).value;
    if crate::value::is_undefined(s) {
        return { let _a0 = crate::value::js_undefined(); crate::continuations::iter_result(job, _a0, true) };
    }
    if !(crate::source_vm::writable(&*(job), ((c) as i64))) {
        { let _a1 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a1, b"an iterator's position" as &[u8]) };
        return crate::value::js_undefined();
    }
    let mut i: i64 = ((crate::source_vm::node(&*(job.heap), ((c) as i64)).length) as i64);
    let mut n: i64 = crate::source_vm::str_len(&*(job.heap), s);
    if (i >= n) {
        crate::source_vm::node_mut(job.heap, ((c) as i64)).value = crate::value::js_undefined();
        return { let _a2 = crate::value::js_undefined(); crate::continuations::iter_result(job, _a2, true) };
    }
    let mut u: u16 = crate::source_vm::unit(&*(job.heap), s, i);
    let mut pair: bool = (((((u >= 55296u16) && (u <= 56319u16)) && ((i).wrapping_add(1i64) < n)) && ({ let _a3 = (i).wrapping_add(1i64); crate::source_vm::unit(&*(job.heap), s, _a3) } >= 56320u16)) && ({ let _a4 = (i).wrapping_add(1i64); crate::source_vm::unit(&*(job.heap), s, _a4) } <= 57343u16));
    let mut piece: crate::value::Value = if pair {
        { let _a5: [u16; 2] = [u, { let _a6 = (i).wrapping_add(1i64); crate::source_vm::unit(&*(job.heap), s, _a6) }]; crate::source_vm::string(job.heap, &_a5[..]) }
    } else { { let _a7: [u16; 1] = [u]; crate::source_vm::string(job.heap, &_a7[..]) } };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    crate::source_vm::node_mut(job.heap, ((c) as i64)).length = (((i).wrapping_add(if pair {
        2i64
    } else { 1i64 })) as u32);
    return crate::continuations::iter_result(job, piece, false);
}

pub fn is_cursor(heap: &crate::source_vm::Heap, mut v: crate::value::Value, strings: bool) -> bool {
    if ((!(crate::value::is_object(v)) || (((crate::value::id(v)) as i64) >= ((heap.nodes).len() as i64))) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a0) }.kind != 23i8)) {
        return false;
    }
    let mut kind: u32 = { let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a1) }.function;
    return if strings {
        (kind == 3u32)
    } else { (kind <= 2u32) };
}

pub const fn map_iteration(kind: i64) -> bool {
    return ((kind >= 4i64) && (kind <= 6i64));
}

pub const fn set_iteration(kind: i64) -> bool {
    return ((kind == 7i64) || (kind == 8i64));
}

#[inline(always)]
pub fn iterator_native(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::ArrayIteratorPrototypeNext) || (b == crate::realm::Builtin::StringPrototypeIterator));
}

pub fn start_iterator(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, base: i64) {
    (job.operands).truncate_checked((base) as usize);
    if (b == crate::realm::Builtin::StringPrototypeIterator) {
        start_string_iterator(job, receiver);
        return;
    }
    array_next(job, receiver);
}

pub fn start_string_iterator(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::StringPrototypeIterator;
    let mut v: crate::value::Value = crate::source_vm::form_value(job.heap, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (crate::value::tag(v) <= 1i64) {
        crate::realm::type_error(job, b"String.prototype[Symbol.iterator] called on null or undefined" as &[u8]);
        return;
    }
    if crate::value::is_object(v) {
        if !(crate::source_vm::convertible(&*(job.heap), v)) {
            crate::realm::unsupported_step(job, b, b"ToString of a light-cljs runtime value" as &[u8]);
            return;
        }
        if (({ let _a0 = crate::value::js_undefined(); let _a1 = crate::value::js_undefined(); push_iterator_frame(job, b, _a0, _a1) } >= 0i64) && crate::array_methods::push_operand(job, v)) {
            { let _a2 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a2, true, 1i64, 1i64) };
        }
        return;
    }
    let mut s: crate::value::Value = string_cursor(job, b, v);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::array_methods::push_operand(job, s);
    }
}

pub fn push_iterator_frame(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut cursor: crate::value::Value, mut source: crate::value::Value) -> i64 {
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return -1i64;
    }
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: ((job.operands).len() as i64), callee: crate::value::js_undefined(), receiver: source, argument_count: 0i64, input: cursor, output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::BuiltinIterator { which: b, }, }; (job.frames).push(_pv0) };
    return (((job.frames).len() as i64)).wrapping_sub(1i64);
}

pub fn string_cursor(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut v: crate::value::Value) -> crate::value::Value {
    let mut s: crate::value::Value = crate::realm::primitive_string(job, b, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    return new_cursor(job, s, 3i64);
}

pub fn array_next(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayIteratorPrototypeNext;
    if !(is_cursor(&*(job.heap), receiver, false)) {
        crate::realm::type_error(job, b"not an Array Iterator" as &[u8]);
        return;
    }
    let mut source: crate::value::Value = { let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.value;
    if crate::value::is_undefined(source) {
        { let _a1 = crate::value::js_undefined(); next_result(job, -1i64, _a1, true) };
        return;
    }
    if !({ let _a2 = ((crate::value::id(receiver)) as i64); crate::source_vm::writable(&*(job), _a2) }) {
        { let _a3 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a3, b"an iterator's position" as &[u8]) };
        return;
    }
    let mut i: i64 = (({ let _a4 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.length) as i64);
    if ({ let _a5 = ((crate::value::id(source)) as i64); crate::source_vm::node(&*(job.heap), _a5) }.kind == 1i8) {
        let mut len: f64 = (({ let _a6 = ((crate::value::id(source)) as i64); crate::source_vm::node(&*(job.heap), _a6) }.length) as f64);
        array_next_at(job, -1i64, receiver, source, i, len);
        return;
    }
    let mut at: i64 = push_iterator_frame(job, b, receiver, source);
    if (at < 0i64) {
        return;
    }
    job.frames[(at) as usize].index = i;
    crate::array_methods::get_named(job, b, source, b"length" as &[u8]);
}

pub fn next_result(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value, done: bool) {
    let mut r: crate::value::Value = crate::continuations::iter_result(job, v, done);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (at >= 0i64) {
        { let _a0 = job.frames[(at) as usize]; crate::source_vm::finish_native(job, _a0, r) };
    } else {
        crate::array_methods::push_operand(job, r);
    }
}

pub fn array_next_at(job: &mut crate::source_vm::Job<'_>, at: i64, mut cursor: crate::value::Value, mut source: crate::value::Value, i: i64, len: f64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayIteratorPrototypeNext;
    let mut c: u32 = crate::value::id(cursor);
    if (((i) as f64) >= len) {
        crate::source_vm::node_mut(job.heap, ((c) as i64)).value = crate::value::js_undefined();
        { let _a0 = crate::value::js_undefined(); next_result(job, at, _a0, true) };
        return;
    }
    if ((i).wrapping_add(1i64) >= 4294967295i64) {
        crate::realm::unsupported_step(job, b, b"an index past 2^32 - 2" as &[u8]);
        return;
    }
    crate::source_vm::node_mut(job.heap, ((c) as i64)).length = (((i).wrapping_add(1i64)) as u32);
    if (crate::source_vm::node(&*(job.heap), ((c) as i64)).function == 1u32) {
        { let _a1 = crate::value::number(((i) as f64)); next_result(job, at, _a1, false) };
        return;
    }
    if ({ let _a2 = ((crate::value::id(source)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind == 1i8) {
        let (mut v, mut found) = crate::source_vm::own_element(job.heap, source, i);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if found {
            array_element(job, at, cursor, i, v);
            return;
        }
    }
    let mut k: crate::value::Value = crate::source_vm::index_key(job.heap, i);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, source, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::value::is_object(getter)) {
        array_element(job, at, cursor, i, v);
        return;
    }
    let mut frame: i64 = if (at >= 0i64) {
        at
    } else { push_iterator_frame(job, b, cursor, source) };
    if (frame < 0i64) {
        return;
    }
    job.frames[(frame) as usize].pc = 1i64;
    job.frames[(frame) as usize].index = i;
    crate::array_callbacks::run_getter(job, b, getter, source);
}

pub fn array_element(job: &mut crate::source_vm::Job<'_>, at: i64, mut cursor: crate::value::Value, i: i64, mut v: crate::value::Value) {
    
    if ({ let _a0 = ((crate::value::id(cursor)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.function != 2u32) {
        next_result(job, at, v, false);
        return;
    }
    let mut pair: crate::value::Value = { let _a1 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a1) };
    if (((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a2 = crate::value::number(((i) as f64)); crate::source_vm::set_element(job.heap, pair, 0i64, _a2) })) || !(crate::source_vm::set_element(job.heap, pair, 1i64, v))) {
        return;
    }
    next_result(job, at, pair, false);
}

pub fn iterator_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (b == crate::realm::Builtin::StringPrototypeIterator) {
        let mut s: crate::value::Value = { let _a0 = { let _a1 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a1) }; string_cursor(job, b, _a0) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::finish_native(job, frame, s);
        }
        return;
    }
    if (b != crate::realm::Builtin::ArrayIteratorPrototypeNext) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    match frame.pc {
        0i64 => {
            let (mut len, mut done) = crate::array_methods::length_value(job, b);
            if done {
                { let _a2 = frame.input; let _a3 = frame.receiver; let _a4 = frame.index; array_next_at(job, at, _a2, _a3, _a4, len) };
            }
        },
        1i64 => {
            { let _a5 = frame.input; let _a6 = frame.index; let _a7 = (job.operands).pop_checked(); array_element(job, at, _a5, _a6, _a7) };
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

pub fn step_name(h: &crate::source_vm::Heap, mut v: crate::value::Value, name: &[u8]) -> bool {
    if !(crate::value::is_string(v)) {
        return false;
    }
    let mut s: crate::source_vm::Str = { let _a0 = ((crate::value::sid(v)) as i64); crate::source_vm::header(h, _a0) };
    return (!(s.wide) && (&(crate::source_vm::narrow_run(h, s))[..] == &(name)[..]));
}

pub fn array_iteration_step_fast(owner: &mut crate::source_vm::Job<'_>) -> ArrayStep {
    
    
    let mut base: i64 = (((owner.operands).len() as i64)).wrapping_sub(2i64);
    let mut cursor: crate::value::Value = owner.operands[(base) as usize];
    let mut next: crate::value::Value = bbp_rt::idx_nobc(&(owner.operands)[..], ((base).wrapping_add(1i64)) as usize);
    if (((((!(crate::value::is_object(next)) || ({ let _a0 = ((crate::value::id(next)) as i64); crate::source_vm::node(&*(owner.heap), _a0) }.kind != 4i8)) || !(crate::realm::builtin_code_is({ let _a1 = ((crate::value::id(next)) as i64); crate::source_vm::node(&*(owner.heap), _a1) }.function, crate::realm::Builtin::ArrayIteratorPrototypeNext))) || !(is_cursor(&*(owner.heap), cursor, false))) || !({ let _a2 = ((crate::value::id(cursor)) as i64); crate::source_vm::writable(&*(owner), _a2) })) || ({ let _a3 = ((crate::value::id(cursor)) as i64); crate::source_vm::node(&*(owner.heap), _a3) }.function == 2u32)) {
        return ArrayStep::Miss;
    }
    let mut a: crate::value::Value = { let _a4 = ((crate::value::id(cursor)) as i64); crate::source_vm::node(&*(owner.heap), _a4) }.value;
    let mut i: i64 = (({ let _a5 = ((crate::value::id(cursor)) as i64); crate::source_vm::node(&*(owner.heap), _a5) }.length) as i64);
    if (!(crate::value::is_undefined(a)) && (!(crate::value::is_object(a)) || ({ let _a6 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a6) }.kind != 1i8))) {
        return ArrayStep::Miss;
    }
    if (crate::value::is_undefined(a) || (i >= (({ let _a7 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a7) }.length) as i64))) {
        { let _a8 = ((crate::value::id(cursor)) as i64); crate::source_vm::node_mut(owner.heap, _a8) }.value = crate::value::js_undefined();
        (owner.operands).truncate_checked((base) as usize);
        return ArrayStep::Done;
    }
    if ((i).wrapping_add(1i64) >= 4294967295i64) {
        return ArrayStep::Miss;
    }
    let mut value: crate::value::Value = crate::value::number(((i) as f64));
    if ({ let _a9 = ((crate::value::id(cursor)) as i64); crate::source_vm::node(&*(owner.heap), _a9) }.function == 0u32) {
        if (crate::source_vm::initialized({ let _a10 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a10) }) || (i >= (({ let _a11 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a11) }.count) as i64))) {
            return ArrayStep::Miss;
        }
        value = { let _a12: crate::source_vm::Node = *({ let _a13 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(owner.heap), _a13) }); crate::source_vm::array_slot(&*(owner.heap), &_a12, i) };
        if (crate::value::is_hole(value) || crate::value::is_accessor(value)) {
            return ArrayStep::Miss;
        }
    }
    { let _a14 = ((crate::value::id(cursor)) as i64); crate::source_vm::node_mut(owner.heap, _a14) }.length = (((i).wrapping_add(1i64)) as u32);
    { let _rn15 = ((base).wrapping_add(1i64)) as usize; (owner.operands).truncate_checked(_rn15) };
    owner.operands[(base) as usize] = value;
    return ArrayStep::Item;
}

pub fn array_iteration_record(job: &mut crate::source_vm::Job<'_>, at: i64, constants: i64, base: i64) -> bool {
    
    let ins: &[crate::source_vm::Ins] = &(job.heap.code.ins)[..];
    let mut a: crate::value::Value = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize];
    if (((((!(crate::value::is_object(a)) || ({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 1i8)) || (a == job.root_receiver)) || (((crate::value::id(a)) as i64) < job.protected_nodes)) || (crate::source_vm::key_count({ let _a1 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a1) }) != 0u32)) || ({ let _a2 = ((crate::value::id(a)) as i64); crate::realm::prototype(&*(job.heap), _a2) } != crate::value::object(crate::realm::array_prototype_row()))) {
        return false;
    }
    let mut next_k: i64 = match ins[((at).wrapping_add(2i64)) as usize] {
        crate::source_vm::Ins::GetNamed { k: g__k, } => {
            struct _Payload { k: u16, }
            let g = _Payload { k: g__k, };
            ((g.k) as i64)
        },
        _ => -1i64,
    };
    let mut next_s: i64 = match ins[((at).wrapping_add(3i64)) as usize] {
        crate::source_vm::Ins::Store { slot: s__slot, } => {
            struct _Payload { slot: u16, }
            let s = _Payload { slot: s__slot, };
            ((s.slot) as i64)
        },
        _ => -1i64,
    };
    let mut iter_k: i64 = match ins[((at).wrapping_add(4i64)) as usize] {
        crate::source_vm::Ins::GetNamed { k: g__k, } => {
            struct _Payload { k: u16, }
            let g = _Payload { k: g__k, };
            ((g.k) as i64)
        },
        _ => -1i64,
    };
    let mut iter_s: i64 = match ins[((at).wrapping_add(5i64)) as usize] {
        crate::source_vm::Ins::Store { slot: s__slot, } => {
            struct _Payload { slot: u16, }
            let s = _Payload { slot: s__slot, };
            ((s.slot) as i64)
        },
        _ => -1i64,
    };
    if (((((next_k < 0i64) || (next_s < 0i64)) || (iter_k < 0i64)) || (iter_s < 0i64)) || ({ let _a3 = (at).wrapping_add(1i64); crate::source_vm::op_code(&job.heap.code, _a3) } != 6i64)) {
        return false;
    }
    let mut key: crate::value::Value = job.heap.constants[((constants).wrapping_add(next_k)) as usize];
    if (!(step_name(&*(job.heap), key, b"next" as &[u8])) || !({ let _a4 = job.heap.constants[((constants).wrapping_add(iter_k)) as usize]; step_name(&*(job.heap), _a4, b"iterator" as &[u8]) })) {
        return false;
    }
    let mut symbol: crate::source_vm::Own = { let _a5 = crate::realm::array_prototype_row(); let _a6 = crate::value::symbol_value(0i64); crate::source_vm::find_own(job.heap, _a5, _a6) };
    if (((!(symbol.found) || !(crate::value::is_object(symbol.value))) || ({ let _a7 = ((crate::value::id(symbol.value)) as i64); crate::source_vm::node(&*(job.heap), _a7) }.kind != 4i8)) || !(crate::realm::builtin_code_is({ let _a8 = ((crate::value::id(symbol.value)) as i64); crate::source_vm::node(&*(job.heap), _a8) }.function, crate::realm::Builtin::ArrayPrototypeValues))) {
        return false;
    }
    let mut next: crate::source_vm::Own = { let _a9 = crate::realm::array_iterator_prototype_row(); crate::source_vm::find_own(job.heap, _a9, key) };
    if ((!(next.found) || crate::value::is_accessor(next.value)) || crate::realm::is_pending(next.value)) {
        return false;
    }
    let mut cursor: crate::value::Value = new_cursor(job, a, 0i64);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.operands).pop_checked();
        { let _ix10 = ((base).wrapping_add(next_s)) as usize; let _rhs11 = next.value; job.locals[_ix10] = _rhs11; }
        { let _ix12 = ((base).wrapping_add(iter_s)) as usize; let _rhs13 = cursor; job.locals[_ix12] = _rhs13; }
    }
    return true;
}

