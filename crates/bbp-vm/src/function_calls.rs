// Emitted from crates/big-boy-pants-js/src/function_calls.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn is_constructor(heap: &crate::source_vm::Heap, mut f: crate::value::Value) -> bool {
    let mut t: crate::value::Value = f;
    while (crate::proxy::is_proxy(heap, t) || is_bound(heap, t)) {
        t = { let _a0 = ((crate::value::id(t)) as i64); crate::source_vm::node(heap, _a0) }.value;
    }
    if !(crate::value::is_object(t)) {
        return false;
    }
    let mut kind: i8 = { let _a1 = ((crate::value::id(t)) as i64); crate::source_vm::node(heap, _a1) }.kind;
    if (kind == 2i8) {
        return ({ let _a2 = ((crate::value::id(t)) as i64); crate::source_vm::constructor_kind(heap, _a2) } != 0i64);
    }
    return ((kind == 4i8) && constructor_builtin({ let _a3 = ((crate::value::id(t)) as i64); crate::realm::builtin_of(heap, _a3) }));
}

#[inline(always)]
pub fn is_bound(heap: &crate::source_vm::Heap, mut f: crate::value::Value) -> bool {
    return (crate::value::is_object(f) && ({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(heap, _a0) }.kind == 25i8));
}

pub fn constructor_builtin(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::Object | crate::realm::Builtin::Function | crate::realm::Builtin::Array | crate::realm::Builtin::Error | crate::realm::Builtin::EvalError | crate::realm::Builtin::RangeError | crate::realm::Builtin::ReferenceError | crate::realm::Builtin::SyntaxError | crate::realm::Builtin::TypeError | crate::realm::Builtin::URIError | crate::realm::Builtin::InternalError | crate::realm::Builtin::Number | crate::realm::Builtin::String | crate::realm::Builtin::Boolean | crate::realm::Builtin::Proxy | crate::realm::Builtin::SymbolFunction | crate::realm::Builtin::RegExp | crate::realm::Builtin::Map | crate::realm::Builtin::Set | crate::realm::Builtin::WeakMap | crate::realm::Builtin::WeakSet | crate::realm::Builtin::Date | crate::realm::Builtin::Promise | crate::realm::Builtin::ArrayBuffer | crate::realm::Builtin::DataView | crate::realm::Builtin::Int8Array | crate::realm::Builtin::Uint8Array | crate::realm::Builtin::Uint8ClampedArray | crate::realm::Builtin::Int16Array | crate::realm::Builtin::Uint16Array | crate::realm::Builtin::Int32Array | crate::realm::Builtin::Uint32Array | crate::realm::Builtin::Float32Array | crate::realm::Builtin::Float64Array | crate::realm::Builtin::BigInt64Array | crate::realm::Builtin::BigUint64Array => true,
        crate::realm::Builtin::Identical | crate::realm::Builtin::Range => false,
        _ => runtime_leaf(b),
    };
}

pub fn runtime_leaf(mut b: crate::realm::Builtin) -> bool {
    for &leaf in (crate::realm::RUNTIME_LEAVES)[..].iter() {
        if (leaf.which == b) {
            return true;
        }
    }
    return false;
}

pub fn start_bound(job: &mut crate::source_vm::Job<'_>, mut f: crate::value::Value, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64, constructs: bool) {
    
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    if (((args).len() as i64) > ((job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))).wrapping_sub(base)) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    let mut copied: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    (copied).append_slice(&(args)[..]);
    (job.operands).truncate_checked((base) as usize);
    (job.operands).append_slice(&(&(copied)[..])[..]);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 3i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: f, receiver: receiver, argument_count: 0i64, input: f, output: crate::value::number(0.0f64), index: 0i64, native: crate::source_vm::Native::Forward { construct: constructs, }, }; (job.frames).push(_pv0) };
}

pub fn is_callable(heap: &crate::source_vm::Heap, mut f: crate::value::Value) -> bool {
    return (crate::array_callbacks::callable(heap, f) || (crate::proxy::is_proxy(heap, f) && crate::proxy::proxy_callable(heap, f)));
}

pub fn call_accessor(job: &mut crate::source_vm::Job<'_>, mut f: crate::value::Value, mut o: crate::value::Value, args: &[crate::value::Value]) {
    
    let (mut done, mut v) = { let _a0 = ((args).len() as i64); accessor_builtin(job, f, o, _a0) };
    if done {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::array_methods::push_operand(job, v);
        }
        return;
    }
    if (!(crate::value::is_object(f)) || (((crate::value::id(f)) as i64) >= ((job.heap.nodes).len() as i64))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut kind: i8 = { let _a1 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.kind;
    if (kind == 2i8) {
        { let _a2 = ((job.operands).len() as i64); let _a3 = crate::value::js_undefined(); crate::source_vm::push_frame(job, f, o, args, false, _a2, _a3) };
        return;
    }
    if (kind == 24i8) {
        if ((((args).len() as i64) == 0i64) && crate::proxy::is_hit(&*(job.heap), f)) {
            crate::proxy::proxy_get(job, f, o);
        } else {
            { let _a4 = ((job.operands).len() as i64); crate::proxy::proxy_call(job, f, o, args, _a4, false) };
        }
        return;
    }
    if ((kind != 4i8) && (kind != 25i8)) {
        job.heap.fault = crate::source_vm::Fault::TypeError;
        return;
    }
    { let _a5 = ((job.operands).len() as i64); start_bound(job, f, o, args, _a5, false) };
}

pub fn accessor_builtin(job: &mut crate::source_vm::Job<'_>, mut f: crate::value::Value, mut receiver: crate::value::Value, argc: i64) -> (bool, crate::value::Value) {
    if !(is_throw_type_error(&*(job.heap), f)) {
        return (false, crate::value::js_undefined());
    }
    return (true, throw_type_error(job, receiver, argc));
}

pub fn is_throw_type_error(heap: &crate::source_vm::Heap, mut f: crate::value::Value) -> bool {
    return ((crate::value::is_object(f) && ({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(heap, _a0) }.kind == 4i8)) && ({ let _a1 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(heap, _a1) } == crate::realm::Builtin::ThrowTypeError));
}

pub fn throw_type_error(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value, argc: i64) -> crate::value::Value {
    
    if (((argc == 0i64) && crate::value::is_object(receiver)) && ({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 2i8)) {
        let f: crate::source_vm::Function = *(&job.heap.code.functions[({ let _a1 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.function) as usize]);
        if (!(f.strict) && (f.kind == 1i64)) {
            return crate::value::js_undefined();
        }
    }
    return crate::realm::type_error(job, b"invalid property access" as &[u8]);
}

#[inline(always)]
pub fn forwarding(mut b: crate::realm::Builtin) -> bool {
    return ((((b == crate::realm::Builtin::FunctionPrototypeCall) || (b == crate::realm::Builtin::FunctionPrototypeApply)) || (b == crate::realm::Builtin::ReflectApply)) || (b == crate::realm::Builtin::ReflectConstruct));
}

pub fn start_forward(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    { let _a0 = crate::value::object(crate::realm::realm_function_row(b)); start_bound(job, _a0, receiver, args, base, false) };
}

pub fn start_bind(job: &mut crate::source_vm::Job<'_>, mut target: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    if !(is_callable(&*(job.heap), target)) {
        crate::realm::type_error(job, b"not a function" as &[u8]);
        return;
    }
    if crate::proxy::is_proxy(&*(job.heap), target) {
        crate::proxy::proxy_fault(job.heap, 0i64);
        return;
    }
    let mut first: i64 = crate::gs_std_std::min__i64(((args).len() as i64), 1i64);
    let mut count: i64 = (((args).len() as i64)).wrapping_sub(first);
    if (!(crate::source_vm::values_fit(&*(job.heap), count)) || !(crate::source_vm::nodes_fit(&*(job.heap), 1i64))) {
        crate::source_vm::memory(job.heap);
        return;
    }
    if !(crate::source_vm::charge(job.heap, count)) {
        return;
    }
    let mut at: i64 = { let _a0 = crate::value::js_undefined(); crate::source_vm::add_values(job.heap, &(args)[(first) as usize..], 0i64, _a0) };
    if (at < 0i64) {
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::memory(job.heap);
        }
        return;
    }
    let mut f: crate::value::Value = { let _a1 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 25i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: ((at) as u32), count: ((count) as u32), value: target, namespace_value: crate::realm::arg(args, 0i64), }, crate::source_vm::compact_link(bound_prototype(&*(job.heap), target))); crate::source_vm::allocate(job.heap, _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv2 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: target, receiver: f, argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::number(0.0f64), index: 0i64, native: crate::source_vm::Native::Bind, }; (job.frames).push(_pv2) };
}

pub fn bound_prototype(heap: &crate::source_vm::Heap, mut target: crate::value::Value) -> crate::value::Value {
    let mut p: crate::value::Value = { let _a0: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(target)) as i64); crate::source_vm::node(heap, _a1) }); crate::source_vm::proto(&_a0, &(heap.extras)[..]) };
    return if ((crate::value::is_hole(p) && crate::value::is_object(heap.global)) && ({ let _a2 = ((crate::value::id(target)) as i64); crate::source_vm::node(heap, _a2) }.kind == 2i8)) {
        { let _a3 = ((crate::value::id(target)) as i64); crate::realm::prototype(heap, _a3) }
    } else { p };
}

pub fn function_text(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value) -> crate::value::Value {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::FunctionPrototypeToString;
    if !(is_callable(&*(job.heap), receiver)) {
        return crate::realm::type_error(job, b"not a function" as &[u8]);
    }
    let (mut has, mut text) = source_text(job, receiver);
    if has {
        return text;
    }
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"name" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let (mut name, mut getter) = crate::source_vm::lookup(job.heap, receiver, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (crate::value::is_object(getter) || crate::value::is_object(name)) {
        return crate::realm::unsupported_step(job, b, b"a name getter or object name outside a native frame" as &[u8]);
    }
    return native_text(job, receiver, name);
}

pub fn source_text(job: &mut crate::source_vm::Job<'_>, mut f: crate::value::Value) -> (bool, crate::value::Value) {
    
    if ({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 2i8) {
        return (false, crate::value::js_undefined());
    }
    let code: crate::source_vm::Function = *(&job.heap.code.functions[({ let _a1 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.function) as usize]);
    if !(code.has_text) {
        return (false, crate::value::js_undefined());
    }
    if !({ let _a2 = (((code.text_end).wrapping_sub(code.text_start)) as i64); crate::source_vm::charge(job.heap, _a2) }) {
        return (true, crate::value::js_undefined());
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    if !(crate::source_vm::append_utf8(&mut units, &(job.heap.code.source_bytes)[(code.text_start) as usize..(code.text_end) as usize])) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return (true, crate::value::js_undefined());
    }
    return (true, crate::source_vm::string(job.heap, &(units)[..]));
}

pub fn native_text(job: &mut crate::source_vm::Job<'_>, mut f: crate::value::Value, mut name: crate::value::Value) -> crate::value::Value {
    
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    for &c in (native_prefix(&*(job.heap), f))[..].iter() {
        (units).push(((c) as u16));
    }
    if crate::value::is_string(name) {
        crate::source_vm::append_utf16(&*(job.heap), name, &mut units);
    } else if !(crate::value::is_undefined(name)) {
        let mut bytes: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
        if !(crate::source_vm::primitive_text(job.heap, name, &mut bytes)) {
            if ((job.heap.fault == crate::source_vm::Fault::TypeError) && (((job.detail).len() as i64) == 0i64)) {
                for &c in (b"Cannot convert a Symbol value to a string" as &[u8])[..].iter() {
                    (job.detail).push(((c) as u16));
                }
            }
            return crate::value::js_undefined();
        }
        for &c in (bytes)[..].iter() {
            (units).push(((c) as u16));
        }
    }
    for &c in (b"() {\n    [native code]\n}" as &[u8])[..].iter() {
        (units).push(((c) as u16));
    }
    return crate::source_vm::string(job.heap, &(units)[..]);
}

pub fn native_prefix<'a>(heap: &'a crate::source_vm::Heap, mut f: crate::value::Value) -> &'a [u8] {
    if ({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(heap, _a0) }.kind != 2i8) {
        return b"function " as &[u8];
    }
    let code: &crate::source_vm::Function = &heap.code.functions[({ let _a1 = ((crate::value::id(f)) as i64); crate::source_vm::node(heap, _a1) }.function) as usize];
    return if (code.generator && code.asynchronous) {
        b"async function *" as &[u8]
    } else if code.generator {
        b"function *" as &[u8]
    } else if code.asynchronous {
        b"async function " as &[u8]
    } else { b"function " as &[u8] };
}

pub fn start_function_text(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value, base: i64) {
    
    if !(is_callable(&*(job.heap), receiver)) {
        crate::realm::type_error(job, b"not a function" as &[u8]);
        return;
    }
    let (mut has, mut text) = source_text(job, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if has {
        (job.operands).truncate_checked((base) as usize);
        crate::source_vm::deliver(job, text);
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: receiver, receiver: crate::value::js_undefined(), argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::FunctionText, }; (job.frames).push(_pv0) };
    { let _a1 = crate::realm::Builtin::FunctionPrototypeToString; crate::array_methods::get_named(job, _a1, receiver, b"name" as &[u8]) };
}

pub fn forward_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, constructs: bool) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    match frame.pc {
        0i64 => {
            let (mut len, mut done) = { let _a0 = if constructs {
                crate::realm::Builtin::ReflectConstruct
            } else { crate::realm::Builtin::FunctionPrototypeApply }; crate::array_methods::length_value(job, _a0) };
            if !(done) {
                return;
            }
            if (len > ((max_list_arguments()) as f64)) {
                (job.detail).clear();
                for &c in (b"too many arguments" as &[u8])[..].iter() {
                    (job.detail).push(((c) as u16));
                }
                job.heap.fault = crate::source_vm::Fault::RangeError;
                return;
            }
            { let _ix1 = (at) as usize; let _rhs2 = ((len) as i64); job.frames[_ix1].argument_count = _rhs2; }
            job.frames[(at) as usize].pc = 1i64;
        },
        1i64 => {
            let mut k: i64 = frame.index;
            if (k >= frame.argument_count) {
                job.frames[(at) as usize].pc = 3i64;
                return;
            }
            let mut o: crate::value::Value = frame.input;
            if ((({ let _a3 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.kind == 1i8) && !(crate::source_vm::initialized({ let _a4 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a4) }))) && crate::source_vm::implicit_parent({ let _a5 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a5) })) {
                let (mut v, _) = crate::source_vm::own_element(job.heap, o, k);
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return;
                }
                if crate::array_methods::push_operand(job, v) {
                    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
                }
                return;
            }
            let mut key: crate::value::Value = crate::source_vm::index_key(job.heap, k);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let (mut v, mut getter) = crate::source_vm::lookup(job.heap, o, key);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if crate::value::is_object(getter) {
                job.frames[(at) as usize].pc = 2i64;
                { let _a6 = crate::realm::Builtin::FunctionPrototypeApply; crate::array_callbacks::run_getter(job, _a6, getter, o) };
                return;
            }
            if crate::array_methods::push_operand(job, v) {
                job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
            }
        },
        2i64 => {
            job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
            job.frames[(at) as usize].pc = 1i64;
        },
        _ => {
            forward_run(job, at, constructs);
        },
    }
}

#[inline(always)]
pub const fn max_list_arguments() -> i64 {
    return 65535i64;
}

pub fn forward_run(job: &mut crate::source_vm::Job<'_>, at: i64, constructs: bool) {
    
    let mut base: i64 = job.frames[(at) as usize].operand_base;
    loop {
        if { let _a0 = job.frames[(at) as usize].callee; is_bound(&*(job.heap), _a0) } {
            if !(bound_hop(job, at, constructs)) {
                return;
            }
            continue;
        }
        if constructs {
            break;
        }
        let mut f: crate::value::Value = job.frames[(at) as usize].callee;
        if (!(crate::value::is_object(f)) || ({ let _a1 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.kind != 4i8)) {
            break;
        }
        let mut b: crate::realm::Builtin = { let _a2 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(job.heap), _a2) };
        if !(forwarding(b)) {
            break;
        }
        let mut hops: f64 = (crate::value::num(job.frames[(at) as usize].output) + 1.0f64);
        if (hops > (((job.heap.limits.frames).wrapping_sub(((job.frames).len() as i64))) as f64)) {
            job.heap.fault = crate::source_vm::Fault::StackLimit;
            return;
        }
        { let _ix3 = (at) as usize; let _rhs4 = crate::value::number(hops); job.frames[_ix3].output = _rhs4; }
        let mut count: i64 = (((job.operands).len() as i64)).wrapping_sub(base);
        let mut a0: crate::value::Value = if (count > 0i64) {
            job.operands[(base) as usize]
        } else { crate::value::js_undefined() };
        let mut a1: crate::value::Value = if (count > 1i64) {
            job.operands[((base).wrapping_add(1i64)) as usize]
        } else { crate::value::js_undefined() };
        let mut a2: crate::value::Value = if (count > 2i64) {
            job.operands[((base).wrapping_add(2i64)) as usize]
        } else { crate::value::js_undefined() };
        let mut this_value: crate::value::Value = job.frames[(at) as usize].receiver;
        if (b == crate::realm::Builtin::FunctionPrototypeCall) {
            if !(is_callable(&*(job.heap), this_value)) {
                crate::realm::type_error(job, b"not a function" as &[u8]);
                return;
            }
            job.frames[(at) as usize].callee = this_value;
            job.frames[(at) as usize].receiver = a0;
            if (count > 0i64) {
                for i in (base)..((((job.operands).len() as i64)).wrapping_sub(1i64)) {
                    { let _ix5 = (i) as usize; let _rhs6 = bbp_rt::idx_nobc(&(job.operands)[..], ((i).wrapping_add(1i64)) as usize); job.operands[_ix5] = _rhs6; }
                }
                (job.operands).pop_checked();
            }
            continue;
        }
        let mut target: crate::value::Value = this_value;
        let mut receiver: crate::value::Value = a0;
        let mut list: crate::value::Value = a1;
        if (b == crate::realm::Builtin::FunctionPrototypeApply) {
            if !(is_callable(&*(job.heap), target)) {
                crate::realm::type_error(job, b"not a function" as &[u8]);
                return;
            }
            if (crate::value::tag(list) <= 1i64) {
                (job.operands).truncate_checked((base) as usize);
                job.frames[(at) as usize].callee = target;
                job.frames[(at) as usize].receiver = receiver;
                continue;
            }
        } else if (b == crate::realm::Builtin::ReflectApply) {
            target = a0;
            receiver = a1;
            list = a2;
            if !(is_callable(&*(job.heap), target)) {
                crate::realm::type_error(job, b"not a function" as &[u8]);
                return;
            }
        } else {
            target = a0;
            list = a1;
            receiver = if (count > 2i64) {
                a2
            } else { a0 };
            if (!(is_constructor(&*(job.heap), target)) || !(is_constructor(&*(job.heap), receiver))) {
                crate::realm::type_error(job, b"not a constructor" as &[u8]);
                return;
            }
        }
        if !(crate::value::is_object(list)) {
            crate::realm::type_error(job, b"an argument list must be an object" as &[u8]);
            return;
        }
        (job.operands).truncate_checked((base) as usize);
        job.frames[(at) as usize].callee = target;
        job.frames[(at) as usize].receiver = receiver;
        job.frames[(at) as usize].input = list;
        job.frames[(at) as usize].index = 0i64;
        if (b == crate::realm::Builtin::ReflectConstruct) {
            { let _ix7 = (at) as usize; let _rhs8 = crate::source_vm::Native::Forward { construct: true, }; job.frames[_ix7].native = _rhs8; }
        }
        if !(begin_list(job, at, list)) {
            return;
        }
        return;
    }
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut f: crate::value::Value = frame.callee;
    let mut receiver: crate::value::Value = frame.receiver;
    let mut argc: i64 = (((job.operands).len() as i64)).wrapping_sub(base);
    if constructs {
        (job.frames).pop_nobc();
        if { let _a9 = crate::value::js_undefined(); crate::coerce::coerces(&*(job.heap), f, _a9, &(job.operands)[(base) as usize..], true) } {
            let _cargs = bbp_rt::SmallSlice::<_, 8>::from_slice(&(job.operands)[(base) as usize..]);
            { let _a10 = crate::value::js_undefined(); crate::coerce::start_coerce(job, f, _a10, &_cargs[..], base, true, receiver) };
            return;
        }
        { let _pv11 = crate::value::js_undefined(); (job.operands).push(_pv11) };
        let mut i: i64 = (((job.operands).len() as i64)).wrapping_sub(1i64);
        while (i > base) {
            { let _ix12 = (i) as usize; let _rhs13 = bbp_rt::idx_nobc(&(job.operands)[..], ((i).wrapping_sub(1i64)) as usize); job.operands[_ix12] = _rhs13; }
            i = (i).wrapping_sub(1i64);
        }
        job.operands[(base) as usize] = f;
        crate::source_vm::construct(job, argc, receiver);
        return;
    }
    let mut kind: i64 = if crate::value::is_object(f) {
        (({ let _a14 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a14) }.kind) as i64)
    } else { -1i64 };
    if (kind != 4i64) {
        (job.frames).pop_nobc();
        let _pargs = bbp_rt::SmallSlice::<_, 8>::from_slice(&(job.operands)[(base) as usize..]);
        if { let _a15 = crate::value::js_undefined(); crate::source_vm::push_frame(job, f, receiver, &_pargs[..], false, base, _a15) } {
            (job.operands).truncate_checked((base) as usize);
        }
        return;
    }
    let mut b: crate::realm::Builtin = { let _a16 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(job.heap), _a16) };
    let mut id: i64 = (({ let _a17 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a17) }.function) as i64);
    let args = bbp_rt::SmallSlice::<_, 8>::from_slice(&(job.operands)[(base) as usize..]);
    if crate::coerce::coerces(&*(job.heap), f, receiver, &args[..], false) {
        (job.frames).pop_nobc();
        { let _a18 = crate::value::js_undefined(); crate::coerce::start_coerce(job, f, receiver, &args[..], base, false, _a18) };
        return;
    }
    if (((b == crate::realm::Builtin::Vec) || (b == crate::realm::Builtin::Into)) && crate::source_vm::demand_maps(job, &args[..], false)) {
        return;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if ((b == crate::realm::Builtin::Mapv) && (((args).len() as i64) == 2i64)) {
        crate::realm::unsupported_step(job, b, b"called through a forwarding built-in" as &[u8]);
        return;
    }
    (job.frames).pop_checked();
    if crate::cells::forces(job.heap, b, &args[..]) {
        { let _a19 = args[(0i64) as usize]; crate::cells::start_force(job, b, _a19, base) };
        return;
    }
    if (b == crate::realm::Builtin::FunctionPrototypeToString) {
        start_function_text(job, receiver, base);
        return;
    }
    if crate::realm::conditional_native(b) {
        crate::realm::start_conditional_native(job, b, receiver, &args[..], base);
        return;
    }
    if crate::array_callbacks::native_builtin(b) {
        crate::array_callbacks::native_start(job, b, receiver, &args[..], base);
        return;
    }
    if ((b == crate::realm::Builtin::Gensym) && (job.gensym_next > 0i64)) {
        let mut v: crate::value::Value = crate::source_vm::gensym(job, &args[..]);
        (job.operands).truncate_checked((base) as usize);
        (job.operands).push(v);
        return;
    }
    if crate::realm::effect_builtin(b) {
        crate::source_vm::request_effect(job, id, &args[..], frame);
        (job.operands).truncate_checked((base) as usize);
        return;
    }
    let mut v: crate::value::Value = crate::proxy::call_plain(job, f, receiver, &args[..]);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.operands).truncate_checked((base) as usize);
        crate::source_vm::deliver(job, v);
    }
}

pub fn bound_hop(job: &mut crate::source_vm::Job<'_>, at: i64, constructs: bool) -> bool {
    
    let mut base: i64 = job.frames[(at) as usize].operand_base;
    let mut f: crate::value::Value = job.frames[(at) as usize].callee;
    let mut hops: f64 = (crate::value::num(job.frames[(at) as usize].output) + 1.0f64);
    if (hops > (((job.heap.limits.frames).wrapping_sub(((job.frames).len() as i64))) as f64)) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return false;
    }
    { let _ix0 = (at) as usize; let _rhs1 = crate::value::number(hops); job.frames[_ix0].output = _rhs1; }
    let mut n: crate::source_vm::Node = { let _a2 = ((crate::value::id(f)) as i64); *(crate::source_vm::node(&*(job.heap), _a2)) };
    let mut count: i64 = ((n.count) as i64);
    let mut start: i64 = ((n.start) as i64);
    if (count > ((job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))).wrapping_sub(((job.operands).len() as i64))) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return false;
    }
    if (count > 0i64) {
        let mut top: i64 = ((job.operands).len() as i64);
        if !({ let _a3 = ((top).wrapping_sub(base)).wrapping_add(count); crate::source_vm::charge(job.heap, _a3) }) {
            return false;
        }
        { let _rn4 = ((top).wrapping_add(count)) as usize; let _rv5 = crate::value::js_undefined(); (job.operands).resize_with_val(_rn4, _rv5) };
        let mut i: i64 = (top).wrapping_sub(1i64);
        while (i >= base) {
            { let _ix6 = ((i).wrapping_add(count)) as usize; let _rhs7 = job.operands[(i) as usize]; job.operands[_ix6] = _rhs7; }
            i = (i).wrapping_sub(1i64);
        }
        for k in 0i64..(count) {
            { let _ix8 = ((base).wrapping_add(k)) as usize; let _rhs9 = { let _a10 = (start).wrapping_add(k); crate::source_vm::slot(&*(job.heap), _a10) }; job.operands[_ix8] = _rhs9; }
        }
    }
    if !(constructs) {
        { let _ix11 = (at) as usize; let _rhs12 = n.namespace_value; job.frames[_ix11].receiver = _rhs12; }
    } else if (crate::value::is_object(job.frames[(at) as usize].receiver) && (crate::value::id(job.frames[(at) as usize].receiver) == crate::value::id(f))) {
        { let _ix13 = (at) as usize; let _rhs14 = n.value; job.frames[_ix13].receiver = _rhs14; }
    }
    { let _ix15 = (at) as usize; let _rhs16 = n.value; job.frames[_ix15].callee = _rhs16; }
    return true;
}

pub fn begin_list(job: &mut crate::source_vm::Job<'_>, at: i64, mut list: crate::value::Value) -> bool {
    
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(list)) as i64); *(crate::source_vm::node(&*(job.heap), _a0)) };
    if (((n.kind == 1i8) && !(crate::source_vm::initialized(&n))) && crate::source_vm::implicit_parent(&n)) {
        let mut count: i64 = ((n.length) as i64);
        if (count > max_list_arguments()) {
            (job.detail).clear();
            for &c in (b"too many arguments" as &[u8])[..].iter() {
                (job.detail).push(((c) as u16));
            }
            job.heap.fault = crate::source_vm::Fault::RangeError;
            return false;
        }
        if (count > ((job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))).wrapping_sub(((job.operands).len() as i64))) {
            job.heap.fault = crate::source_vm::Fault::StackLimit;
            return false;
        }
        if !(crate::source_vm::charge(job.heap, count)) {
            return false;
        }
        for i in 0i64..(count) {
            let (mut v, _) = crate::source_vm::own_element(job.heap, list, i);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return false;
            }
            (job.operands).push(v);
        }
        job.frames[(at) as usize].argument_count = count;
        job.frames[(at) as usize].index = count;
        job.frames[(at) as usize].pc = 3i64;
        return true;
    }
    job.frames[(at) as usize].pc = 0i64;
    { let _a1 = crate::realm::Builtin::FunctionPrototypeApply; crate::array_methods::get_named(job, _a1, list, b"length" as &[u8]) };
    return (job.heap.fault == crate::source_vm::Fault::None);
}

pub fn bind_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut b: crate::realm::Builtin = crate::realm::Builtin::FunctionPrototypeBind;
    match frame.pc {
        0i64 => {
            let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"length" as &[u8]);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let mut own: crate::source_vm::Own = { let _a0 = frame.callee; crate::source_vm::own_entry(job.heap, _a0, k) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            job.frames[(at) as usize].pc = 1i64;
            if !(own.found) {
                { let _a1 = crate::value::js_undefined(); crate::array_methods::push_operand(job, _a1) };
                return;
            }
            let (mut v, mut getter) = { let _a2 = frame.callee; crate::source_vm::lookup(job.heap, _a2, k) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if crate::value::is_object(getter) {
                { let _a3 = frame.callee; crate::array_callbacks::run_getter(job, b, getter, _a3) };
                return;
            }
            crate::array_methods::push_operand(job, v);
        },
        1i64 => {
            let mut v: crate::value::Value = (job.operands).pop_checked();
            let mut l: f64 = 0.0f64;
            if crate::value::is_number(v) {
                let mut bound: f64 = (({ let _a4 = ((crate::value::id(frame.receiver)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.count) as f64);
                let mut d: f64 = (crate::gs_std_math::trunc__f64(crate::value::num(v)) - bound);
                if (d > 0.0f64) {
                    l = d;
                }
            }
            { let _ix5 = (at) as usize; let _rhs6 = crate::value::number(l); job.frames[_ix5].output = _rhs6; }
            job.frames[(at) as usize].pc = 2i64;
            { let _a7 = frame.callee; crate::array_methods::get_named(job, b, _a7, b"name" as &[u8]) };
        },
        _ => {
            let mut name: crate::value::Value = (job.operands).pop_checked();
            let mut prefix: crate::value::Value = crate::source_vm::text(job.heap, b"bound " as &[u8]);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let mut full: crate::value::Value = if crate::value::is_string(name) {
                crate::source_vm::concat_mixed(job.heap, prefix, name)
            } else { prefix };
            let mut length: crate::value::Value = crate::source_vm::key_named(job.heap, b"length" as &[u8]);
            let mut key: crate::value::Value = crate::source_vm::key_named(job.heap, b"name" as &[u8]);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let mut o: u32 = crate::value::id(frame.receiver);
            if (!({ let _a8 = frame.output; let _a9 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(job.heap, ((o) as i64), length, _a8, _a9) }) || !({ let _a10 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(job.heap, ((o) as i64), key, full, _a10) })) {
                if (job.heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::memory(job.heap);
                }
                return;
            }
            { let _a11 = frame.receiver; crate::source_vm::finish_native(job, frame, _a11) };
        },
    }
}

pub fn function_text_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut name: crate::value::Value = (job.operands).pop_checked();
    if crate::value::is_object(name) {
        if !(crate::source_vm::convertible(&*(job.heap), name)) {
            { let _a0 = crate::realm::Builtin::FunctionPrototypeToString; crate::realm::unsupported_step(job, _a0, b"a light-cljs runtime value as the name" as &[u8]) };
            return;
        }
        (job.operands).push(name);
        { let _a1 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a1, true, 1i64, 1i64) };
        return;
    }
    let mut v: crate::value::Value = { let _a2 = frame.callee; native_text(job, _a2, name) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::finish_native(job, frame, v);
    }
}

