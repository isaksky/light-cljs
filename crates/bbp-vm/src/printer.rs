// Emitted from crates/big-boy-pants-js/src/printer.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum PrintKind {
    Seq,
    Map,
    Fields,
    Wrapped,
}
unsafe impl bbp_rt::Pod for PrintKind {}
impl bbp_rt::GooseDisplay for PrintKind {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            PrintKind::Seq => b"PrintKind.Seq",
            PrintKind::Map => b"PrintKind.Map",
            PrintKind::Fields => b"PrintKind.Fields",
            PrintKind::Wrapped => b"PrintKind.Wrapped",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum PrintClose {
    Paren,
    Bracket,
    Brace,
    ObjectEnd,
}
unsafe impl bbp_rt::Pod for PrintClose {}
impl bbp_rt::GooseDisplay for PrintClose {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            PrintClose::Paren => b"PrintClose.Paren",
            PrintClose::Bracket => b"PrintClose.Bracket",
            PrintClose::Brace => b"PrintClose.Brace",
            PrintClose::ObjectEnd => b"PrintClose.ObjectEnd",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct PrintFrame {
    pub kind: PrintKind,
    pub close: PrintClose,
    pub start: i64,
    pub count: i64,
    pub at: i64,
    pub scratch: bool,
}
unsafe impl bbp_rt::Pod for PrintFrame {}
impl Default for PrintFrame {
    fn default() -> Self {
        Self {
            kind: PrintKind::Seq,
            close: PrintClose::Paren,
            start: 0i64,
            count: 0i64,
            at: 0i64,
            scratch: false,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Printer {
    pub out: bbp_rt::ArenaVec<u16>,
    pub frames: bbp_rt::ArenaVec<PrintFrame>,
    pub scratch: bbp_rt::ArenaVec<crate::value::Value>,
}
impl Default for Printer {
    fn default() -> Self {
        Self {
            out: bbp_rt::ArenaVec::new(),
            frames: bbp_rt::ArenaVec::new(),
            scratch: bbp_rt::ArenaVec::new(),
        }
    }
}

pub fn core_str(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    
    if (((args).len() as i64) == 1i64) {
        let mut x: crate::value::Value = { let _a0 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); crate::source_vm::form_value(job.heap, _a0) };
        if crate::value::is_string(x) {
            return x;
        }
    }
    let mut p: Printer = Printer { out: bbp_rt::ArenaVec::new(), frames: bbp_rt::ArenaVec::new(), scratch: bbp_rt::ArenaVec::new(), };
    for &v in (args)[..].iter() {
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return crate::value::js_undefined();
        }
        let mut x: crate::value::Value = crate::source_vm::form_value(job.heap, v);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        match crate::value::parts(x) {
            crate::value::ValueParts::Undefined | crate::value::ValueParts::Null => {
                continue;
            },
            crate::value::ValueParts::String { .. } => {
                if !(emit_string(job, &mut p, x)) {
                    return crate::value::js_undefined();
                }
                continue;
            },
            crate::value::ValueParts::Bool { .. } => {
                { let _a1 = if crate::value::flag(x) {
                    b"true" as &[u8]
                } else { b"false" as &[u8] }; emit(&mut p, _a1) };
                continue;
            },
            crate::value::ValueParts::Number { .. } => {
                { let _a2 = crate::value::num(x); emit_number(&mut p, _a2) };
                continue;
            },
            crate::value::ValueParts::Symbol { .. } => {
                let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
                crate::source_vm::append_descriptive(&*(job.heap), x, &mut units);
                if !({ let _a3 = ((units).len() as i64); room(job, &p, _a3) }) {
                    return crate::value::js_undefined();
                }
                (p.out).append_slice(&(&(units)[..])[..]);
                continue;
            },
            crate::value::ValueParts::Object { .. } => {
            },
            _ => {
                return crate::realm::unsupported_step(job, b, b"a BigInt argument" as &[u8]);
            },
        }
        let mut kind: i8 = { let _a4 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.kind;
        if ((kind == 10i8) || (kind == 9i8)) {
            if !(emit_named(job, &mut p, x)) {
                return crate::value::js_undefined();
            }
            continue;
        }
        if ((((kind == 17i8) || (kind == 18i8)) || (kind == 19i8)) || (kind == 30i8)) {
            emit(&mut p, b"[object Object]" as &[u8]);
            continue;
        }
        if ((((kind >= 5i8) && (kind <= 8i8)) || (kind == 12i8)) || (kind == 15i8)) {
            if !(print_all(job, b, &mut p, x)) {
                return crate::value::js_undefined();
            }
            continue;
        }
        if (!(crate::source_vm::convertible(&*(job.heap), x)) && (kind != 32i8)) {
            return crate::realm::unsupported_step(job, b, b"ToString of a light-cljs runtime value" as &[u8]);
        }
        if (!(emit_object_string(job, b, &mut p, x)) || !(print_rest(job, b, &mut p))) {
            return crate::value::js_undefined();
        }
    }
    return printed(job, &p);
}

pub fn emit_string(job: &mut crate::source_vm::Job<'_>, p: &mut Printer, mut s: crate::value::Value) -> bool {
    if !({ let _a0 = crate::source_vm::str_len(&*(job.heap), s); room(job, &*(p), _a0) }) {
        return false;
    }
    crate::source_vm::append_utf16(&*(job.heap), s, &mut p.out);
    return true;
}

pub fn room(job: &mut crate::source_vm::Job<'_>, p: &Printer, n: i64) -> bool {
    
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if !({ let _a0 = (((p.out).len() as i64)).wrapping_add(n); crate::source_vm::units_fit(&*(job.heap), _a0) }) {
        crate::source_vm::memory(job.heap);
        return false;
    }
    return crate::source_vm::charge(job.heap, n);
}

#[inline(always)]
pub fn emit(p: &mut Printer, text: &[u8]) {
    for &c in (text)[..].iter() {
        (p.out).push(((c) as u16));
    }
}

pub fn emit_number(p: &mut Printer, x: f64) {
    let mut digits: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    crate::number_text::append_decimal(&mut digits, x);
    emit(p, &(digits)[..]);
}

pub fn emit_named(job: &mut crate::source_vm::Job<'_>, p: &mut Printer, mut x: crate::value::Value) -> bool {
    let mut ns: crate::value::Value = { let _a0 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.namespace_value;
    let mut name: crate::value::Value = { let _a1 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value;
    if ({ let _a2 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind == 10i8) {
        (p.out).push(58u16);
    }
    if crate::value::is_string(ns) {
        if !(emit_string(job, p, ns)) {
            return false;
        }
        (p.out).push(47u16);
    }
    return (!(crate::value::is_string(name)) || emit_string(job, p, name));
}

pub fn print_all(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, p: &mut Printer, mut v: crate::value::Value) -> bool {
    if !(print_one(job, b, p, v)) {
        return false;
    }
    return print_rest(job, b, p);
}

pub fn print_one(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, p: &mut Printer, mut v: crate::value::Value) -> bool {
    
    if !(crate::source_vm::charge(job.heap, 1i64)) {
        return false;
    }
    if !({ let _a0 = ((p.out).len() as i64); crate::source_vm::units_fit(&*(job.heap), _a0) }) {
        crate::source_vm::memory(job.heap);
        return false;
    }
    let mut x: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    match crate::value::parts(x) {
        crate::value::ValueParts::Undefined | crate::value::ValueParts::Null => {
            emit(p, b"nil" as &[u8]);
            return true;
        },
        crate::value::ValueParts::Bool { .. } => {
            { let _a1 = if crate::value::flag(x) {
                b"true" as &[u8]
            } else { b"false" as &[u8] }; emit(p, _a1) };
            return true;
        },
        crate::value::ValueParts::Number { .. } => {
            let mut n: f64 = crate::value::num(x);
            if (n != n) {
                emit(p, b"##NaN" as &[u8]);
            } else if (n > 1.7976931348623157e+308f64) {
                emit(p, b"##Inf" as &[u8]);
            } else if (n < -1.7976931348623157e+308f64) {
                emit(p, b"##-Inf" as &[u8]);
            } else if ((n == 0.0f64) && ((1.0f64 / n) < 0.0f64)) {
                emit(p, b"-0.0" as &[u8]);
            } else {
                emit_number(p, n);
            }
            return true;
        },
        crate::value::ValueParts::String { .. } => {
            if !({ let _a2 = ((2i64).wrapping_mul(crate::source_vm::str_len(&*(job.heap), x))).wrapping_add(2i64); room(job, &*(p), _a2) }) {
                return false;
            }
            emit_readable(&*(job.heap), p, x);
            return true;
        },
        crate::value::ValueParts::Object { .. } => {
        },
        crate::value::ValueParts::Symbol { .. } => {
            let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
            for &c in (b"#object[" as &[u8])[..].iter() {
                (units).push(((c) as u16));
            }
            crate::source_vm::append_descriptive(&*(job.heap), x, &mut units);
            (units).push(93u16);
            if !({ let _a3 = ((units).len() as i64); room(job, &*(p), _a3) }) {
                return false;
            }
            (p.out).append_slice(&(&(units)[..])[..]);
            return true;
        },
        _ => {
            crate::realm::unsupported_step(job, b, b"printing a BigInt" as &[u8]);
            return false;
        },
    }
    let n: crate::source_vm::Node = *({ let _a4 = ((crate::value::id(x)) as i64); crate::source_vm::node(&*(job.heap), _a4) });
    let mut kind: i8 = n.kind;
    if ((kind == 10i8) || (kind == 9i8)) {
        return emit_named(job, p, x);
    }
    if ((kind == 5i8) || (kind == 12i8)) {
        emit(p, b"(" as &[u8]);
        return { let _a5 = PrintFrame { kind: PrintKind::Seq, close: PrintClose::Paren, start: ((n.start) as i64), count: ((n.count) as i64), at: 0i64, scratch: false, }; print_open(job, p, _a5) };
    }
    if (kind == 6i8) {
        emit(p, b"[" as &[u8]);
        return { let _a6 = PrintFrame { kind: PrintKind::Seq, close: PrintClose::Bracket, start: ((n.start) as i64), count: ((n.count) as i64), at: 0i64, scratch: false, }; print_open(job, p, _a6) };
    }
    if ((kind == 7i8) || (kind == 8i8)) {
        let mut map: bool = (kind == 7i8);
        let mut stride: i64 = if map {
            2i64
        } else { 1i64 };
        let mut entries: i64 = (((n.count) as i64) / stride);
        let mut frame_kind: PrintKind = if map {
            PrintKind::Map
        } else { PrintKind::Seq };
        if (!(crate::source_vm::hash_ordered(n)) || (entries < 2i64)) {
            { let _a7 = if map {
                b"{" as &[u8]
            } else { b"#{" as &[u8] }; emit(p, _a7) };
            return { let _a8 = PrintFrame { kind: frame_kind, close: PrintClose::Brace, start: ((n.start) as i64), count: ((n.count) as i64), at: 0i64, scratch: false, }; print_open(job, p, _a8) };
        }
        let mut start: i64 = ((n.start) as i64);
        let mut order: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::new();
        if !(crate::source_vm::traversal_order(job.heap, n, &mut order)) {
            if (job.heap.fault == crate::source_vm::Fault::None) {
                { let _a9 = if map {
                    b"the hash order of a map keyed by a JavaScript object" as &[u8]
                } else { b"the hash order of a set holding a JavaScript object" as &[u8] }; crate::realm::unsupported_step(job, b, _a9) };
            }
            return false;
        }
        let mut items: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
        for &i in (order)[..].iter() {
            { let _pv10 = { let _a11 = (start).wrapping_add((i).wrapping_mul(stride)); crate::source_vm::slot(&*(job.heap), _a11) }; (items).push(_pv10) };
            if map {
                { let _pv12 = { let _a13 = ((start).wrapping_add((i).wrapping_mul(stride))).wrapping_add(1i64); crate::source_vm::slot(&*(job.heap), _a13) }; (items).push(_pv12) };
            }
        }
        { let _a14 = if map {
            b"{" as &[u8]
        } else { b"#{" as &[u8] }; emit(p, _a14) };
        return { let _a15 = PrintClose::Brace; print_open_scratch(job, p, frame_kind, _a15, &(items)[..]) };
    }
    if (kind == 17i8) {
        { let _a16 = if (n.length == 0u32) {
            b"#object[cljs.core.Atom {:val " as &[u8]
        } else { b"#object[cljs.core.Volatile {:val " as &[u8] }; emit(p, _a16) };
        let mut inside: [crate::value::Value; 1] = [n.value];
        return { let _a17 = PrintKind::Wrapped; let _a18 = PrintClose::ObjectEnd; print_open_scratch(job, p, _a17, _a18, &(inside)[..]) };
    }
    if (kind == 19i8) {
        { let _a19 = if { let _a20 = n.value; crate::source_vm::truthy(&*(job.heap), _a20) } {
            b"#object[cljs.core.Delay {:status :pending, :val " as &[u8]
        } else { b"#object[cljs.core.Delay {:status :ready, :val " as &[u8] }; emit(p, _a19) };
        let mut inside: [crate::value::Value; 1] = [n.namespace_value];
        return { let _a21 = PrintKind::Wrapped; let _a22 = PrintClose::ObjectEnd; print_open_scratch(job, p, _a21, _a22, &(inside)[..]) };
    }
    if (kind == 18i8) {
        crate::realm::unsupported_step(job, b, b"printing a process-wide atom, volatile or delay" as &[u8]);
        return false;
    }
    if (kind == 15i8) {
        crate::realm::unsupported_step(job, b, b"printing a lazy sequence" as &[u8]);
        return false;
    }
    if (kind == 30i8) {
        crate::realm::unsupported_step(job, b, b"printing a reduced marker" as &[u8]);
        return false;
    }
    if (kind == 32i8) {
        let mut t: crate::source_vm::Node = { let _a23 = ((crate::value::id(n.value)) as i64); *(crate::source_vm::node(&*(job.heap), _a23)) };
        let mut record: bool = (t.length == 1u32);
        let mut head: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
        if record {
            (head).push(35u16);
        } else { { for &c in (b"#object[" as &[u8])[..].iter() {
                (head).push(((c) as u16));
            } } }
        crate::form_ops::type_print_name(job.heap, t, &mut head);
        { let _pv24 = if record {
            123u16
        } else { 32u16 }; (head).push(_pv24) };
        if !({ let _a25 = ((head).len() as i64); room(job, &*(p), _a25) }) {
            return false;
        }
        (p.out).append_slice(&(&(head)[..])[..]);
        if !(record) {
            if !({ let _a26 = PrintFrame { kind: PrintKind::Seq, close: PrintClose::Bracket, start: 0i64, count: 0i64, at: 0i64, scratch: false, }; print_open(job, p, _a26) }) {
                return false;
            }
            return emit_object_string(job, b, p, x);
        }
        let mut items: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
        if !(crate::form_ops::record_pairs(job.heap, x, &mut items)) {
            return false;
        }
        return { let _a27 = PrintKind::Map; let _a28 = PrintClose::Brace; print_open_scratch(job, p, _a27, _a28, &(items)[..]) };
    }
    if (kind == 31i8) {
        crate::realm::unsupported_step(job, b, b"printing a struct type" as &[u8]);
        return false;
    }
    if (kind == 34i8) {
        if !(crate::regexp_object::intrinsic_reads(&*(job.heap), x)) {
            crate::realm::unsupported_step(job, b, b"printing a RegExp with properties of its own" as &[u8]);
            return false;
        }
        let mut s: crate::value::Value = { let _a29 = n.value; crate::regexp_object::escape_pattern(job.heap, _a29) };
        if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a30 = (crate::source_vm::str_len(&*(job.heap), s)).wrapping_add(3i64); room(job, &*(p), _a30) })) {
            return false;
        }
        emit(p, b"#\"" as &[u8]);
        crate::source_vm::append_utf16(&*(job.heap), s, &mut p.out);
        emit(p, b"\"" as &[u8]);
        return true;
    }
    if (kind == 36i8) {
        if !(crate::date::intrinsic_date(&*(job.heap), &n)) {
            crate::realm::unsupported_step(job, b, b"printing a Date with properties of its own or another prototype" as &[u8]);
            return false;
        }
        let mut s: crate::value::Value = { let _a31 = crate::value::num(n.value); crate::date::iso_string(job, _a31) };
        if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a32 = (crate::source_vm::str_len(&*(job.heap), s)).wrapping_add(14i64); room(job, &*(p), _a32) })) {
            return false;
        }
        emit(p, b"#inst \"" as &[u8]);
        crate::source_vm::append_utf16(&*(job.heap), s, &mut p.out);
        (p.out).pop_checked();
        emit(p, b"-00:00\"" as &[u8]);
        return true;
    }
    if (((kind == 2i8) || (kind == 4i8)) || (kind == 25i8)) {
        let mut name: crate::value::Value = { let _a33 = crate::realm::data_get(job, b, x, b"name" as &[u8]); crate::source_vm::form_value(job.heap, _a33) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        emit(p, b"#object[" as &[u8]);
        if (crate::value::is_string(name) && (crate::source_vm::str_len(&*(job.heap), name) > 0i64)) {
            if !(emit_string(job, p, name)) {
                return false;
            }
        } else if !(crate::source_vm::truthy(&*(job.heap), name)) {
            emit(p, b"Function" as &[u8]);
        } else {
            crate::realm::unsupported_step(job, b, b"printing a function whose name is no string" as &[u8]);
            return false;
        }
        emit(p, b"]" as &[u8]);
        return true;
    }
    if is_exception_info(job, x) {
        let mut f: crate::value::Value = crate::realm::data_get(job, b, x, b"toString" as &[u8]);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        if !(crate::array_callbacks::callable(&*(job.heap), f)) {
            crate::realm::type_error(job, b"not a function" as &[u8]);
            return false;
        }
        if ({ let _a34 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a34) }.kind != 4i8) {
            crate::realm::unsupported_step(job, b, b"printing an ExceptionInfo whose toString is JavaScript code" as &[u8]);
            return false;
        }
        return emit_object_string(job, b, p, x);
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if is_error(job, x) {
        let mut c: crate::value::Value = crate::realm::data_get(job, b, x, b"constructor" as &[u8]);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        let mut name: crate::value::Value = crate::value::js_undefined();
        if (crate::value::tag(c) > 1i64) {
            if !(crate::value::is_object(c)) {
                crate::realm::unsupported_step(job, b, b"printing an error whose constructor is a primitive" as &[u8]);
                return false;
            }
            name = { let _a35 = crate::realm::data_get(job, b, c, b"name" as &[u8]); crate::source_vm::form_value(job.heap, _a35) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return false;
            }
        }
        emit(p, b"#object[" as &[u8]);
        if !(crate::source_vm::truthy(&*(job.heap), name)) {
            emit(p, b"Object" as &[u8]);
        } else if crate::value::is_string(name) {
            if !(emit_string(job, p, name)) {
                return false;
            }
        } else {
            let mut t: crate::value::Value = crate::realm::primitive_string(job, b, name);
            if ((job.heap.fault != crate::source_vm::Fault::None) || !(emit_string(job, p, t))) {
                return false;
            }
        }
        emit(p, b" " as &[u8]);
        if !({ let _a36 = PrintFrame { kind: PrintKind::Seq, close: PrintClose::Bracket, start: 0i64, count: 0i64, at: 0i64, scratch: false, }; print_open(job, p, _a36) }) {
            return false;
        }
        return emit_object_string(job, b, p, x);
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    { let _a37 = if (kind == 1i8) {
        b"printing a JavaScript array" as &[u8]
    } else { b"printing a JavaScript object" as &[u8] }; crate::realm::unsupported_step(job, b, _a37) };
    return false;
}

pub fn emit_readable(heap: &crate::source_vm::Heap, p: &mut Printer, mut s: crate::value::Value) {
    (p.out).push(34u16);
    let mut h: crate::source_vm::Str = { let _a0 = ((crate::value::sid(s)) as i64); crate::source_vm::header(heap, _a0) };
    if h.wide {
        for &u in (crate::source_vm::wide_run(heap, h))[..].iter() {
            emit_unit(p, u);
        }
    } else { { for &c in (crate::source_vm::narrow_run(heap, h))[..].iter() {
            emit_unit(p, ((c) as u16));
        } } }
    (p.out).push(34u16);
}

#[inline(always)]
pub fn emit_unit(p: &mut Printer, u: u16) {
    let mut e: u8 = if (u == 34u16) {
        34u8
    } else if (u == 92u16) {
        92u8
    } else if (u == 8u16) {
        98u8
    } else if (u == 12u16) {
        102u8
    } else if (u == 10u16) {
        110u8
    } else if (u == 13u16) {
        114u8
    } else if (u == 9u16) {
        116u8
    } else { 0u8 };
    if (e != 0u8) {
        (p.out).push(92u16);
        (p.out).push(((e) as u16));
    } else {
        (p.out).push(u);
    }
}

pub fn print_open(job: &mut crate::source_vm::Job<'_>, p: &mut Printer, mut f: PrintFrame) -> bool {
    if (((p.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return false;
    }
    (p.frames).push(f);
    return true;
}

pub fn print_open_scratch(job: &mut crate::source_vm::Job<'_>, p: &mut Printer, mut kind: PrintKind, mut close: PrintClose, values: &[crate::value::Value]) -> bool {
    let mut f: PrintFrame = PrintFrame { kind: kind, close: close, start: ((p.scratch).len() as i64), count: ((values).len() as i64), at: 0i64, scratch: true, };
    if !(print_open(job, p, f)) {
        return false;
    }
    (p.scratch).append_slice(&(values)[..]);
    return true;
}

pub fn emit_object_string(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, p: &mut Printer, mut o: crate::value::Value) -> bool {
    
    let (mut exotic, mut getter) = { let _a0 = crate::value::symbol_value(2i64); crate::source_vm::lookup(job.heap, o, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if (crate::value::is_object(getter) || (crate::value::tag(exotic) > 1i64)) {
        crate::realm::unsupported_step(job, b, b"ToString of an object with @@toPrimitive" as &[u8]);
        return false;
    }
    let mut names: [crate::realm::Name; 2] = [crate::realm::Name { text: bbp_rt::InlineVec::from_slice(b"toString"), }, crate::realm::Name { text: bbp_rt::InlineVec::from_slice(b"valueOf"), }];
    for &n in (names)[..].iter() {
        let mut f: crate::value::Value = crate::realm::data_get(job, b, o, &(n.text)[..]);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        if !(crate::array_callbacks::callable(&*(job.heap), f)) {
            continue;
        }
        if ({ let _a1 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.kind != 4i8) {
            crate::realm::unsupported_step(job, b, b"ToString of an object whose method is JavaScript code" as &[u8]);
            return false;
        }
        let mut m: crate::realm::Builtin = { let _a2 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(job.heap), _a2) };
        let mut r: crate::value::Value = match m {
            crate::realm::Builtin::ExceptionInfoPrototypeToString => {
                return print_error_fields(job, b, p, o);
            },
            crate::realm::Builtin::ObjectPrototypeToString => crate::realm::object_tag(job, o),
            crate::realm::Builtin::ErrorPrototypeToString => crate::realm::error_to_string(job, o),
            crate::realm::Builtin::FunctionPrototypeToString => {
                if ((crate::value::is_object(o) && ({ let _a3 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.kind == 4i8)) && crate::function_calls::runtime_leaf({ let _a4 = ((crate::value::id(o)) as i64); crate::realm::builtin_of(&*(job.heap), _a4) })) {
                    crate::realm::unsupported_step(job, b, b"the source text of a light-cljs runtime function" as &[u8]);
                    return false;
                }
                crate::function_calls::function_text(job, o)
            },
            crate::realm::Builtin::ObjectPrototypeValueOf => crate::realm::to_object(job, o),
            crate::realm::Builtin::NumberPrototypeToString => crate::realm::number_to_string(job, m, o, &[]),
            crate::realm::Builtin::NumberPrototypeValueOf => crate::realm::this_primitive(job, m, 0i64, o),
            crate::realm::Builtin::StringPrototypeToString | crate::realm::Builtin::StringPrototypeValueOf => crate::realm::this_primitive(job, m, 1i64, o),
            crate::realm::Builtin::BooleanPrototypeValueOf | crate::realm::Builtin::BooleanPrototypeToString => crate::realm::this_primitive(job, m, 2i64, o),
            crate::realm::Builtin::RegExpPrototypeToString => crate::regexp_object::regexp_string(job, b, o),
            _ => {
                crate::realm::unsupported_step(job, b, b"ToString of an object through this built-in" as &[u8]);
                return false;
            },
        };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        let mut v: crate::value::Value = crate::source_vm::form_value(job.heap, r);
        if crate::value::is_object(v) {
            continue;
        }
        let mut s: crate::value::Value = if (m == crate::realm::Builtin::BooleanPrototypeToString) {
            { let _a5 = if crate::value::flag(v) {
                b"true" as &[u8]
            } else { b"false" as &[u8] }; crate::source_vm::key_named(job.heap, _a5) }
        } else { crate::realm::primitive_string(job, b, v) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        return emit_string(job, p, s);
    }
    crate::realm::type_error(job, b"cannot convert object to primitive value" as &[u8]);
    return false;
}

pub fn print_error_fields(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, p: &mut Printer, mut e: crate::value::Value) -> bool {
    
    let mut m: crate::value::Value = crate::realm::data_get(job, b, e, b"message" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let mut d: crate::value::Value = crate::realm::data_get(job, b, e, b"data" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let mut c: crate::value::Value = crate::realm::data_get(job, b, e, b"cause" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    emit(p, b"#error {:message " as &[u8]);
    let mut fields: [crate::value::Value; 3] = [m, if clj_truth(job.heap, d) {
            d
        } else { crate::value::js_hole() }, if clj_truth(job.heap, c) {
            c
        } else { crate::value::js_hole() }];
    return { let _a0 = PrintKind::Fields; let _a1 = PrintClose::Brace; print_open_scratch(job, p, _a0, _a1, &(fields)[..]) };
}

pub fn clj_truth(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    let mut x: crate::value::Value = crate::source_vm::form_value(heap, v);
    return ((crate::value::tag(x) > 1i64) && !((crate::value::is_bool(x) && !(crate::value::flag(x)))));
}

#[inline(always)]
pub fn is_exception_info(job: &mut crate::source_vm::Job<'_>, mut x: crate::value::Value) -> bool {
    return { let _a0 = crate::value::object(crate::realm::exception_info_prototype_row()); crate::realm::inherits(job, x, _a0) };
}

#[inline(always)]
pub fn is_error(job: &mut crate::source_vm::Job<'_>, mut x: crate::value::Value) -> bool {
    return { let _a0 = crate::value::object(crate::realm::error_prototype_row(0i64)); crate::realm::inherits(job, x, _a0) };
}

pub fn print_rest(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, p: &mut Printer) -> bool {
    
    while (((p.frames).len() as i64) > 0i64) {
        let mut top: i64 = (((p.frames).len() as i64)).wrapping_sub(1i64);
        let mut f: PrintFrame = bbp_rt::idx_nobc(&(p.frames)[..], (top) as usize);
        if (f.at >= f.count) {
            emit(p, match f.close {
                PrintClose::Paren => b")" as &[u8],
                PrintClose::Bracket => b"]" as &[u8],
                PrintClose::Brace => b"}" as &[u8],
                PrintClose::ObjectEnd => b"}]" as &[u8],
            });
            if f.scratch {
                { let _rn0 = (f.start) as usize; (p.scratch).truncate_checked(_rn0) };
            }
            (p.frames).pop_checked();
            continue;
        }
        let mut i: i64 = f.at;
        { let _ix1 = (top) as usize; let _rhs2 = (i).wrapping_add(1i64); p.frames[_ix1].at = _rhs2; }
        let mut x: crate::value::Value = if f.scratch {
            p.scratch[((f.start).wrapping_add(i)) as usize]
        } else { { let _a3 = (f.start).wrapping_add(i); crate::source_vm::slot(&*(job.heap), _a3) } };
        match f.kind {
            PrintKind::Seq => if (i > 0i64) {
                (p.out).push(32u16);
            },
            PrintKind::Map => if (i > 0i64) {
                { let _a4 = if (bbp_rt::euclid_mod(i, 2i64) == 1i64) {
                    b" " as &[u8]
                } else { b", " as &[u8] }; emit(p, _a4) };
            },
            PrintKind::Fields => {
                if crate::value::is_hole(x) {
                    continue;
                }
                if (i == 1i64) {
                    emit(p, b", :data " as &[u8]);
                } else if (i == 2i64) {
                    emit(p, b", :cause " as &[u8]);
                }
            },
            PrintKind::Wrapped => {
            },
        }
        if !(print_one(job, b, p, x)) {
            return false;
        }
    }
    return true;
}

pub fn printed(job: &mut crate::source_vm::Job<'_>, p: &Printer) -> crate::value::Value {
    return crate::source_vm::import_text(job.heap, &(p.out)[..]);
}

pub fn pr_str(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    let mut p: Printer = Printer { out: bbp_rt::ArenaVec::new(), frames: bbp_rt::ArenaVec::new(), scratch: bbp_rt::ArenaVec::new(), };
    for (_i0, &v) in (args)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if (i > 0i64) {
            (p.out).push(32u16);
        }
        if !(print_all(job, b, &mut p, v)) {
            return crate::value::js_undefined();
        }
    }
    return printed(job, &p);
}

pub fn core_identical(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut x: crate::value::Value = { let _a0 = crate::realm::arg(args, 0i64); crate::source_vm::form_value(job.heap, _a0) };
    let mut y: crate::value::Value = { let _a1 = crate::realm::arg(args, 1i64); crate::source_vm::form_value(job.heap, _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    return crate::value::boolean(crate::source_vm::equal(job.heap, x, y));
}

pub fn exception_info_to_string(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value) -> crate::value::Value {
    
    if ((crate::value::tag(receiver) <= 1i64) || crate::value::is_hole(receiver)) {
        return crate::realm::type_error(job, b"cannot read property 'message' of undefined" as &[u8]);
    }
    if !(crate::value::is_object(receiver)) {
        return crate::realm::unsupported_step(job, b, b"a primitive this value" as &[u8]);
    }
    let mut p: Printer = Printer { out: bbp_rt::ArenaVec::new(), frames: bbp_rt::ArenaVec::new(), scratch: bbp_rt::ArenaVec::new(), };
    if (!(print_error_fields(job, b, &mut p, receiver)) || !(print_rest(job, b, &mut p))) {
        return crate::value::js_undefined();
    }
    return printed(job, &p);
}

