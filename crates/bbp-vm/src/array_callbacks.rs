// Emitted from crates/big-boy-pants-js/src/array_callbacks.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub const callbacks_pc__Length: i64 = 0i64;
pub const callbacks_pc__Visit: i64 = 1i64;
pub const callbacks_pc__Element: i64 = 2i64;
pub const callbacks_pc__Result: i64 = 3i64;
pub const callbacks_pc__Has: i64 = 4i64;
pub const callbacks_pc__Constructor: i64 = 5i64;
pub const callbacks_pc__Species: i64 = 6i64;
pub const callbacks_pc__Created: i64 = 7i64;
pub const callbacks_pc__Stored: i64 = 8i64;
pub const callbacks_pc__InnerLength: i64 = 9i64;
pub const callbacks_pc__InnerVisit: i64 = 10i64;
pub const callbacks_pc__InnerHas: i64 = 11i64;
pub const callbacks_pc__InnerElement: i64 = 12i64;
pub const callbacks_pc__InnerStored: i64 = 13i64;
pub const callbacks_slot__Seeded: i64 = 0i64;
pub const callbacks_slot__Kept: i64 = 0i64;
pub const callbacks_slot__Inner: i64 = 0i64;
pub const callbacks_slot__To: i64 = 1i64;
pub const callbacks_slot__InnerIndex: i64 = 2i64;
pub const callbacks_slot__InnerLength: i64 = 3i64;

#[inline(always)]
pub fn callable(heap: &crate::source_vm::Heap, mut f: crate::value::Value) -> bool {
    return (crate::value::is_object(f) && ((({ let _a0 = ((crate::value::id(f)) as i64); crate::source_vm::node(heap, _a0) }.kind == 2i8) || ({ let _a1 = ((crate::value::id(f)) as i64); crate::source_vm::node(heap, _a1) }.kind == 4i8)) || ({ let _a2 = ((crate::value::id(f)) as i64); crate::source_vm::node(heap, _a2) }.kind == 25i8)));
}

pub fn native_start(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    if (b == crate::realm::Builtin::TypedSet) {
        crate::buffers::start_view_copy(job, b, receiver, args, base);
        return;
    }
    if crate::collections::collection_for_each(b) {
        crate::collections::start_collection_for_each(job, b, receiver, args, base);
        return;
    }
    if crate::string_methods::string_native(b) {
        crate::string_methods::start_string_method(job, b, receiver, args, base);
        return;
    }
    if crate::promises::promise_builtin(b) {
        crate::promises::start_promise(job, b, receiver, args, base);
        return;
    }
    if crate::json::json_builtin(b) {
        crate::json::start_json(job, b, args, base);
        return;
    }
    if crate::date::date_native(b) {
        crate::date::start_date(job, b, receiver, args, base);
        return;
    }
    if ((b == crate::realm::Builtin::Swap) || (b == crate::realm::Builtin::SwapVals)) {
        let mut copied: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
        (copied).append_slice(&(args)[..]);
        crate::cells::start_swap(job, b, &(copied)[..], base);
        return;
    }
    if crate::function_calls::forwarding(b) {
        crate::function_calls::start_forward(job, b, receiver, args, base);
        return;
    }
    if (b == crate::realm::Builtin::FunctionPrototypeBind) {
        crate::function_calls::start_bind(job, receiver, args, base);
        return;
    }
    if (b == crate::realm::Builtin::Eval) {
        crate::runtime_compile::start_indirect_eval(job, args, base);
        return;
    }
    if (b == crate::realm::Builtin::Function) {
        { let _a0 = crate::value::js_undefined(); crate::runtime_compile::start_dynamic_function(job, args, base, _a0) };
        return;
    }
    if crate::continuations::generator_method(b) {
        { let _a1 = crate::realm::arg(args, 0i64); crate::continuations::start_resume(job, b, receiver, _a1, base) };
        return;
    }
    if (b == crate::realm::Builtin::FunctionPrototypeHasInstance) {
        { let _a2 = crate::realm::arg(args, 0i64); crate::source_vm::start_function_has_instance(job, receiver, _a2, base) };
        return;
    }
    if (b == crate::realm::Builtin::IsInstance) {
        { let _a3 = crate::realm::arg(args, 0i64); let _a4 = crate::realm::arg(args, 1i64); crate::source_vm::start_is_instance(job, _a3, _a4, base) };
        return;
    }
    if crate::descriptors::descriptor_native(b) {
        crate::descriptors::start_descriptor(job, b, args, base);
        return;
    }
    if crate::prototypes::prototype_native(b) {
        crate::prototypes::start_prototype(job, b, receiver, args, base);
        return;
    }
    if crate::object_statics::statics_native(b) {
        crate::object_statics::start_statics(job, b, receiver, args, base);
        return;
    }
    if (b == crate::realm::Builtin::MathSumPrecise) {
        { let _a5 = crate::realm::arg(args, 0i64); crate::math_object::start_sum_precise(job, _a5, base) };
        return;
    }
    if crate::regexp_object::regexp_native(b) {
        crate::regexp_object::start_regexp_native(job, b, receiver, args, base);
        return;
    }
    if crate::iterators::iterator_native(b) {
        crate::iterators::start_iterator(job, b, receiver, base);
        return;
    }
    if crate::array_search::array_search(b) {
        crate::array_search::start_array_search(job, b, receiver, args, base);
        return;
    }
    if crate::array_copy::copier_static(b) {
        crate::array_copy::start_array_static(job, b, receiver, args, base);
        return;
    }
    if crate::array_mutators::array_mutator(b) {
        start_mutator_or_slice(job, b, receiver, args, base);
        return;
    }
    if array_callback(b) {
        start_array_callbacks(job, b, receiver, args, base);
        return;
    }
    let mut r: i64 = crate::array_methods::start_array_method(job, b, receiver, args, base);
    if (r >= 0i64) {
        (job.operands).truncate_checked((base) as usize);
        { let _pv6 = crate::value::number(((r) as f64)); (job.operands).push(_pv6) };
    }
}

pub fn run_getter(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut g: crate::value::Value, mut o: crate::value::Value) {
    crate::function_calls::call_accessor(job, g, o, &[]);
}

pub fn is_array(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    let mut t: crate::value::Value = v;
    while (crate::value::is_object(t) && ({ let _a0 = ((crate::value::id(t)) as i64); crate::source_vm::node(heap, _a0) }.kind == 24i8)) {
        t = { let _a1 = ((crate::value::id(t)) as i64); crate::source_vm::node(heap, _a1) }.value;
    }
    return (crate::value::is_object(t) && ({ let _a2 = ((crate::value::id(t)) as i64); crate::source_vm::node(heap, _a2) }.kind == 1i8));
}

#[inline(always)]
pub fn callbacks_species(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::ArrayPrototypeMap) || (b == crate::realm::Builtin::ArrayPrototypeFilter)) || (b == crate::realm::Builtin::ArrayPrototypeFlatMap));
}

pub fn start_mutator_or_slice(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    let mut value: crate::value::Value = if ((b == crate::realm::Builtin::ArrayPrototypeSlice) && job.inline_calls) {
        crate::array_copy::plain_slice(job, receiver, args)
    } else { crate::value::js_hole() };
    if crate::value::is_hole(value) {
        crate::array_mutators::start_array_mutator(job, b, receiver, args, base);
    } else if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.operands).truncate_checked((base) as usize);
        (job.operands).push(value);
    }
}

pub fn intrinsic_species(heap: &mut crate::source_vm::Heap) -> bool {
    let mut p: crate::source_vm::Own = { let _a0 = crate::realm::array_constructor_row(); let _a1 = crate::value::symbol_value(8i64); crate::source_vm::find_own(heap, _a0, _a1) };
    if (!(p.found) || !(crate::value::is_accessor(p.value))) {
        return false;
    }
    let mut g: crate::value::Value = { let _a2 = p.value; crate::source_vm::pair(&*(heap), _a2) }.get;
    return ((crate::value::is_object(g) && ({ let _a3 = ((crate::value::id(g)) as i64); crate::source_vm::node(&*(heap), _a3) }.kind == 4i8)) && ({ let _a4 = ((crate::value::id(g)) as i64); crate::realm::builtin_of(&*(heap), _a4) } == crate::realm::Builtin::ArraySpecies));
}

pub fn array_callback(mut b: crate::realm::Builtin) -> bool {
    return match b {
        crate::realm::Builtin::ArrayPrototypeMap | crate::realm::Builtin::ArrayPrototypeForEach | crate::realm::Builtin::ArrayPrototypeFilter | crate::realm::Builtin::ArrayPrototypeReduce | crate::realm::Builtin::ArrayPrototypeReduceRight | crate::realm::Builtin::ArrayPrototypeSome | crate::realm::Builtin::ArrayPrototypeEvery | crate::realm::Builtin::ArrayPrototypeFlatMap | crate::realm::Builtin::ArrayPrototypeFind | crate::realm::Builtin::ArrayPrototypeFindIndex | crate::realm::Builtin::ArrayPrototypeFindLast | crate::realm::Builtin::ArrayPrototypeFindLastIndex => true,
        _ => false,
    };
}

pub fn start_array_callbacks(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    
    let mut callback: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut second: crate::value::Value = crate::realm::arg(args, 1i64);
    let mut seeded: bool = (((args).len() as i64) > 1i64);
    (job.operands).truncate_checked((base) as usize);
    let mut o: crate::value::Value = crate::realm::to_object(job, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"length" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, o, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    if ((callbacks_scratch(b)).wrapping_add(1i64) > ((job.heap.limits.stack).wrapping_sub(((job.locals).len() as i64))).wrapping_sub(base)) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    let mut reduces: bool = callbacks_reducer(b);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: callback, receiver: if reduces {
        crate::value::js_undefined()
    } else { second }, argument_count: 0i64, input: o, output: if (reduces && seeded) {
        second
    } else { crate::value::js_undefined() }, index: 0i64, native: crate::source_vm::Native::ArrayCallbacks { which: b, }, }; (job.frames).push(_pv0) };
    if reduces {
        { let _pv1 = crate::value::boolean(seeded); (job.operands).push(_pv1) };
    } else { { for i in 0i64..(callbacks_scratch(b)) {
            { let _pv2 = if (i == 0i64) {
                crate::value::js_undefined()
            } else { crate::value::number(0.0f64) }; (job.operands).push(_pv2) };
        } } }
    if crate::value::is_object(getter) {
        run_getter(job, b, getter, o);
    } else {
        (job.operands).push(v);
    }
}

#[inline(always)]
pub fn callbacks_scratch(mut b: crate::realm::Builtin) -> i64 {
    return if (b == crate::realm::Builtin::ArrayPrototypeFlatMap) {
        4i64
    } else if (b == crate::realm::Builtin::ArrayPrototypeFilter) {
        2i64
    } else if callbacks_reducer(b) {
        1i64
    } else { 0i64 };
}

#[inline(always)]
pub fn callbacks_reducer(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::ArrayPrototypeReduce) || (b == crate::realm::Builtin::ArrayPrototypeReduceRight));
}

pub fn native_builtin(mut b: crate::realm::Builtin) -> bool {
    return (((((((((((((((((((((((((b == crate::realm::Builtin::TypedSet) || array_callback(b)) || crate::array_search::array_search(b)) || crate::array_mutators::array_mutator(b)) || (b == crate::realm::Builtin::Swap)) || (b == crate::realm::Builtin::SwapVals)) || crate::continuations::generator_method(b)) || (b == crate::realm::Builtin::FunctionPrototypeHasInstance)) || crate::array_methods::array_method(b)) || crate::iterators::iterator_native(b)) || crate::function_calls::forwarding(b)) || (b == crate::realm::Builtin::FunctionPrototypeBind)) || (b == crate::realm::Builtin::Eval)) || (b == crate::realm::Builtin::Function)) || (b == crate::realm::Builtin::IsInstance)) || crate::descriptors::descriptor_native(b)) || crate::prototypes::prototype_native(b)) || crate::object_statics::statics_native(b)) || (b == crate::realm::Builtin::MathSumPrecise)) || crate::regexp_object::regexp_native(b)) || crate::string_methods::string_native(b)) || crate::collections::collection_for_each(b)) || crate::date::date_native(b)) || crate::json::json_builtin(b)) || crate::promises::promise_builtin(b));
}

pub fn array_callbacks_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut base: i64 = frame.operand_base;
    if (((((job.operands).len() as i64) < (base).wrapping_add(callbacks_scratch(b))) || ((frame.pc >= 9i64) && (b != crate::realm::Builtin::ArrayPrototypeFlatMap))) || (((frame.pc >= 5i64) && (frame.pc <= 8i64)) && !(callbacks_species(b)))) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    match frame.pc {
        0i64 => {
            let mut v: crate::value::Value = { let _a0 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a0) };
            if crate::value::is_object(v) {
                if !(crate::source_vm::convertible(&*(job.heap), v)) {
                    crate::realm::unsupported_step(job, b, b"ToNumber of a light-cljs runtime value" as &[u8]);
                    return;
                }
                (job.operands).push(v);
                { let _a1 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a1, true, 1i64, 1i64) };
                return;
            }
            let mut n: f64 = crate::source_vm::numeric(job.heap, v);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            let mut len: f64 = if !((n > 0.0f64)) {
                0.0f64
            } else { crate::gs_std_std::min__f64(crate::gs_std_math::trunc__f64(n), 9007199254740991.0f64) };
            if !({ let _a2 = frame.callee; crate::function_calls::is_callable(&*(job.heap), _a2) }) {
                crate::realm::type_error(job, b"not a function" as &[u8]);
                return;
            }
            { let _ix3 = (at) as usize; let _rhs4 = ((len) as i64); job.frames[_ix3].argument_count = _rhs4; }
            { let _ix5 = (at) as usize; let _rhs6 = if callbacks_backward(b) {
                (((len) as i64)).wrapping_sub(1i64)
            } else { 0i64 }; job.frames[_ix5].index = _rhs6; }
            job.frames[(at) as usize].pc = 1i64;
            if (callbacks_species(b) && !(species_begin(job, at, b))) {
                return;
            }
            array_visit(job, at, b);
        },
        2i64 => {
            let mut v: crate::value::Value = (job.operands).pop_checked();
            job.frames[(at) as usize].pc = 1i64;
            array_element(job, at, b, v);
        },
        3i64 => {
            let mut r: crate::value::Value = (job.operands).pop_checked();
            job.frames[(at) as usize].pc = 1i64;
            match b {
                crate::realm::Builtin::ArrayPrototypeMap => if !({ let _a7 = frame.output; let _a8 = frame.index; array_store(job, at, _a7, _a8, r, 8i64) }) {
                    return;
                },
                crate::realm::Builtin::ArrayPrototypeFilter => if crate::source_vm::truthy(&*(job.heap), r) {
                    let mut to: f64 = crate::value::num(job.operands[((base).wrapping_add(1i64)) as usize]);
                    { let _ix9 = ((base).wrapping_add(1i64)) as usize; let _rhs10 = crate::value::number((to + 1.0f64)); job.operands[_ix9] = _rhs10; }
                    if !({ let _a11 = frame.output; let _a12 = ((to) as i64); let _a13 = job.operands[((base).wrapping_add(0i64)) as usize]; array_store(job, at, _a11, _a12, _a13, 8i64) }) {
                        return;
                    }
                },
                crate::realm::Builtin::ArrayPrototypeSome => if crate::source_vm::truthy(&*(job.heap), r) {
                    { let _a14 = crate::value::boolean(true); crate::source_vm::finish_native(job, frame, _a14) };
                    return;
                },
                crate::realm::Builtin::ArrayPrototypeEvery => if !(crate::source_vm::truthy(&*(job.heap), r)) {
                    { let _a15 = crate::value::boolean(false); crate::source_vm::finish_native(job, frame, _a15) };
                    return;
                },
                crate::realm::Builtin::ArrayPrototypeFind | crate::realm::Builtin::ArrayPrototypeFindLast => if crate::source_vm::truthy(&*(job.heap), r) {
                    { let _a16 = frame.output; crate::source_vm::finish_native(job, frame, _a16) };
                    return;
                },
                crate::realm::Builtin::ArrayPrototypeFindIndex | crate::realm::Builtin::ArrayPrototypeFindLastIndex => if crate::source_vm::truthy(&*(job.heap), r) {
                    { let _a17 = crate::value::number(((frame.index) as f64)); crate::source_vm::finish_native(job, frame, _a17) };
                    return;
                },
                crate::realm::Builtin::ArrayPrototypeReduce | crate::realm::Builtin::ArrayPrototypeReduceRight => {
                    job.frames[(at) as usize].output = r;
                },
                crate::realm::Builtin::ArrayPrototypeFlatMap => {
                    flatten_begin(job, at, r);
                    return;
                },
                _ => {
                },
            }
            callbacks_advance(job, at, b);
            array_visit(job, at, b);
        },
        4i64 => {
            job.frames[(at) as usize].pc = 1i64;
            if { let _a18 = (job.operands).pop_checked(); crate::source_vm::truthy(&*(job.heap), _a18) } {
                array_get(job, at, b);
            } else {
                callbacks_advance(job, at, b);
            }
        },
        5i64 => {
            job.frames[(at) as usize].pc = 1i64;
            if { let _a19 = (job.operands).pop_checked(); species_constructor(job, at, b, _a19) } {
                array_visit(job, at, b);
            }
        },
        6i64 => {
            job.frames[(at) as usize].pc = 1i64;
            if { let _a20 = (job.operands).pop_checked(); species_value(job, at, b, _a20) } {
                array_visit(job, at, b);
            }
        },
        7i64 => {
            { let _ix21 = (at) as usize; let _rhs22 = (job.operands).pop_checked(); job.frames[_ix21].output = _rhs22; }
            job.frames[(at) as usize].pc = 1i64;
        },
        8i64 => {
            (job.operands).pop_checked();
            job.frames[(at) as usize].pc = 1i64;
            callbacks_advance(job, at, b);
        },
        9i64 => {
            let (mut len, mut done) = crate::array_methods::length_value(job, b);
            if !(done) {
                return;
            }
            { let _ix23 = ((base).wrapping_add(3i64)) as usize; let _rhs24 = crate::value::number(len); job.operands[_ix23] = _rhs24; }
            job.frames[(at) as usize].pc = 10i64;
        },
        10i64 => {
            flatten_visit(job, at);
        },
        11i64 => {
            job.frames[(at) as usize].pc = 10i64;
            if { let _a25 = (job.operands).pop_checked(); crate::source_vm::truthy(&*(job.heap), _a25) } {
                flatten_get(job, at);
            } else {
                { let _ix26 = ((base).wrapping_add(2i64)) as usize; let _rhs27 = crate::value::number((crate::value::num(bbp_rt::idx_nobc(&(job.operands)[..], ((base).wrapping_add(2i64)) as usize)) + 1.0f64)); job.operands[_ix26] = _rhs27; }
            }
        },
        12i64 => {
            let mut v: crate::value::Value = (job.operands).pop_checked();
            flatten_element(job, at, v);
        },
        13i64 => {
            (job.operands).pop_checked();
            job.frames[(at) as usize].pc = 10i64;
        },
        _ => {
            array_visit(job, at, b);
        },
    }
}

#[inline(always)]
pub fn callbacks_backward(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::ArrayPrototypeReduceRight) || (b == crate::realm::Builtin::ArrayPrototypeFindLast)) || (b == crate::realm::Builtin::ArrayPrototypeFindLastIndex));
}

pub fn species_begin(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> bool {
    
    let mut o: crate::value::Value = job.frames[(at) as usize].input;
    let mut array: bool = crate::proxy::is_array_value(job, o);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if !(array) {
        return species_plain(job, at, b);
    }
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"constructor" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let (mut c, mut getter) = crate::source_vm::lookup(job.heap, o, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = 5i64;
        run_getter(job, b, getter, o);
        return false;
    }
    return species_constructor(job, at, b, c);
}

pub fn species_plain(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> bool {
    let mut a: crate::value::Value = { let _a0 = job.frames[(at) as usize].input; let _a1 = species_length(&*(job), at, b); array_species_create(job, b, _a0, _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    job.frames[(at) as usize].output = a;
    return true;
}

pub fn species_length(job: &crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) -> f64 {
    if (b == crate::realm::Builtin::ArrayPrototypeMap) {
        return ((job.frames[(at) as usize].argument_count) as f64);
    }
    if (b == crate::realm::Builtin::ArrayPrototypeSplice) {
        return crate::value::num(job.operands[((job.frames[(at) as usize].operand_base).wrapping_add(9i64)) as usize]);
    }
    if (b == crate::realm::Builtin::ArrayPrototypeSlice) {
        return crate::value::num(job.operands[((job.frames[(at) as usize].operand_base).wrapping_add(11i64)) as usize]);
    }
    return 0.0f64;
}

pub fn array_species_create(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut o: crate::value::Value, len: f64) -> crate::value::Value {
    
    if (len > 4294967295.0f64) {
        (job.detail).clear();
        for &c in (b"invalid array length" as &[u8])[..].iter() {
            (job.detail).push(((c) as u16));
        }
        job.heap.fault = crate::source_vm::Fault::RangeError;
        return crate::value::js_undefined();
    }
    let mut a: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) };
    if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a1 = crate::value::number(len); crate::source_vm::array_length(job.heap, a, _a1) })) {
        return crate::value::js_undefined();
    }
    if (((((len > 0.0f64) && ({ let _a2 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind == 1i8)) && !(crate::source_vm::initialized({ let _a3 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a3) }))) && (len <= (({ let _a4 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.count) as f64))) && !({ let _a5 = ((crate::value::id(a)) as i64); let _a6 = (((len) as i64)).wrapping_sub(1i64); crate::source_vm::element_room(job.heap, _a5, _a6) })) {
        return crate::value::js_undefined();
    }
    return a;
}

pub fn species_constructor(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut c: crate::value::Value) -> bool {
    
    if (crate::value::is_undefined(c) || ((crate::value::is_object(c) && (((crate::value::id(c)) as i64) == crate::realm::array_constructor_row())) && intrinsic_species(job.heap))) {
        return species_plain(job, at, b);
    }
    if !(crate::value::is_object(c)) {
        crate::realm::type_error(job, b"array constructor is not an object" as &[u8]);
        return false;
    }
    let (mut s, mut getter) = { let _a0 = crate::value::symbol_value(8i64); crate::source_vm::lookup(job.heap, c, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = 6i64;
        run_getter(job, b, getter, c);
        return false;
    }
    return species_value(job, at, b, s);
}

pub fn species_value(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut s: crate::value::Value) -> bool {
    
    if ((crate::value::tag(s) <= 1i64) || (crate::value::is_object(s) && (((crate::value::id(s)) as i64) == crate::realm::array_constructor_row()))) {
        return species_plain(job, at, b);
    }
    if !(crate::function_calls::is_constructor(&*(job.heap), s)) {
        crate::realm::type_error(job, b"species is not a constructor" as &[u8]);
        return false;
    }
    if (!(crate::array_methods::push_operand(job, s)) || !({ let _a0 = crate::value::number(species_length(&*(job), at, b)); crate::array_methods::push_operand(job, _a0) })) {
        return false;
    }
    job.frames[(at) as usize].pc = 7i64;
    { let _a1 = crate::value::js_hole(); crate::source_vm::construct(job, 1i64, _a1) };
    return false;
}

pub fn array_visit(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    let mut k: i64 = job.frames[(at) as usize].index;
    let mut o: crate::value::Value = job.frames[(at) as usize].input;
    if ((k < 0i64) || (k >= job.frames[(at) as usize].argument_count)) {
        array_finish(job, at, b);
        return;
    }
    if (({ let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 1i8) && !(crate::source_vm::initialized({ let _a1 = ((crate::value::id(o)) as i64); crate::source_vm::node(&*(job.heap), _a1) }))) {
        let (mut v, mut found) = crate::source_vm::own_element(job.heap, o, k);
        if found {
            array_element(job, at, b, v);
            return;
        }
    }
    if callbacks_finder(b) {
        array_get(job, at, b);
        return;
    }
    let mut key: crate::value::Value = crate::source_vm::index_key(job.heap, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut has: bool = crate::source_vm::has_property(job.heap, o, key);
    if crate::proxy::proxy_pending(&*(job.heap), 5i64) {
        job.frames[(at) as usize].pc = 4i64;
        { let _a2 = crate::value::js_undefined(); let _a3 = crate::value::js_undefined(); crate::proxy::proxy_take(job, 5i64, _a2, _a3, false) };
        return;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(has) {
        callbacks_advance(job, at, b);
        return;
    }
    array_get(job, at, b);
}

pub fn array_finish(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    if (callbacks_reducer(b) && !(crate::value::flag(job.operands[((frame.operand_base).wrapping_add(0i64)) as usize]))) {
        crate::realm::type_error(job, b"reduce of empty array with no initial value" as &[u8]);
        return;
    }
    let mut r: crate::value::Value = match b {
        crate::realm::Builtin::ArrayPrototypeMap | crate::realm::Builtin::ArrayPrototypeFilter | crate::realm::Builtin::ArrayPrototypeFlatMap | crate::realm::Builtin::ArrayPrototypeReduce | crate::realm::Builtin::ArrayPrototypeReduceRight => frame.output,
        crate::realm::Builtin::ArrayPrototypeSome => crate::value::boolean(false),
        crate::realm::Builtin::ArrayPrototypeEvery => crate::value::boolean(true),
        crate::realm::Builtin::ArrayPrototypeFindIndex | crate::realm::Builtin::ArrayPrototypeFindLastIndex => crate::value::number(-1.0f64),
        _ => crate::value::js_undefined(),
    };
    crate::source_vm::finish_native(job, frame, r);
}

pub fn array_element(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut v: crate::value::Value) {
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut base: i64 = frame.operand_base;
    if callbacks_reducer(b) {
        if !(crate::value::flag(job.operands[((base).wrapping_add(0i64)) as usize])) {
            { let _ix0 = ((base).wrapping_add(0i64)) as usize; let _rhs1 = crate::value::boolean(true); job.operands[_ix0] = _rhs1; }
            job.frames[(at) as usize].output = v;
            job.frames[(at) as usize].pc = 1i64;
            callbacks_advance(job, at, b);
            return;
        }
        let mut args: [crate::value::Value; 4] = [frame.output, v, crate::value::number(((frame.index) as f64)), frame.input];
        array_call(job, at, b, &(args)[..]);
        return;
    }
    if (b == crate::realm::Builtin::ArrayPrototypeFilter) {
        { let _ix2 = ((base).wrapping_add(0i64)) as usize; let _rhs3 = v; job.operands[_ix2] = _rhs3; }
    } else if callbacks_finder(b) {
        job.frames[(at) as usize].output = v;
    }
    let mut args: [crate::value::Value; 3] = [v, crate::value::number(((frame.index) as f64)), frame.input];
    array_call(job, at, b, &(args)[..]);
}

#[inline(always)]
pub fn callbacks_advance(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(if callbacks_backward(b) {
        -1i64
    } else { 1i64 });
}

pub fn array_call(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, args: &[crate::value::Value]) {
    
    job.frames[(at) as usize].pc = 3i64;
    let mut f: crate::value::Value = job.frames[(at) as usize].callee;
    let mut this_arg: crate::value::Value = job.frames[(at) as usize].receiver;
    if crate::function_calls::is_bound(&*(job.heap), f) {
        { let _a0 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, f, this_arg, args, _a0, false) };
        return;
    }
    if crate::proxy::is_proxy(&*(job.heap), f) {
        { let _a1 = ((job.operands).len() as i64); crate::proxy::proxy_call(job, f, this_arg, args, _a1, false) };
        return;
    }
    if ({ let _a2 = ((crate::value::id(f)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind == 4i8) {
        let mut cb: crate::realm::Builtin = { let _a3 = ((crate::value::id(f)) as i64); crate::realm::builtin_of(&*(job.heap), _a3) };
        if crate::coerce::coerces(&*(job.heap), f, this_arg, args, false) {
            { let _a4 = ((job.operands).len() as i64); let _a5 = crate::value::js_undefined(); crate::coerce::start_coerce(job, f, this_arg, args, _a4, false, _a5) };
            return;
        }
        if crate::cells::forces(job.heap, cb, args) {
            { let _a6 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); let _a7 = ((job.operands).len() as i64); crate::cells::start_force(job, cb, _a6, _a7) };
            return;
        }
        if crate::function_calls::forwarding(cb) {
            { let _a8 = ((job.operands).len() as i64); native_start(job, cb, this_arg, args, _a8) };
            return;
        }
        if ((((crate::object_statics::statics_native(cb) || (cb == crate::realm::Builtin::MathSumPrecise)) || crate::regexp_object::regexp_native(cb)) || crate::date::date_native(cb)) || crate::json::json_builtin(cb)) {
            { let _a9 = ((job.operands).len() as i64); native_start(job, cb, this_arg, args, _a9) };
            return;
        }
        if crate::realm::conditional_native(cb) {
            { let _a10 = ((job.operands).len() as i64); crate::realm::start_conditional_native(job, cb, this_arg, args, _a10) };
            return;
        }
        if ((crate::realm::effect_builtin(cb) || (cb == crate::realm::Builtin::Mapv)) || (cb == crate::realm::Builtin::MapSeq)) {
            crate::realm::unsupported_step(job, b, b"a host-effect built-in callback" as &[u8]);
            return;
        }
        if native_builtin(cb) {
            { let _a11 = ((job.operands).len() as i64); crate::function_calls::start_bound(job, f, this_arg, args, _a11, false) };
            return;
        }
        let mut r: crate::value::Value = crate::proxy::call_plain(job, f, this_arg, args);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            (job.operands).push(r);
        }
        return;
    }
    { let _a12 = ((job.operands).len() as i64); let _a13 = crate::value::js_undefined(); crate::source_vm::push_frame(job, f, this_arg, args, false, _a12, _a13) };
}

#[inline(always)]
pub fn callbacks_finder(mut b: crate::realm::Builtin) -> bool {
    return ((((b == crate::realm::Builtin::ArrayPrototypeFind) || (b == crate::realm::Builtin::ArrayPrototypeFindIndex)) || (b == crate::realm::Builtin::ArrayPrototypeFindLast)) || (b == crate::realm::Builtin::ArrayPrototypeFindLastIndex));
}

pub fn array_get(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    let mut o: crate::value::Value = job.frames[(at) as usize].input;
    let mut key: crate::value::Value = { let _a0 = job.frames[(at) as usize].index; crate::source_vm::index_key(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, o, key);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = 2i64;
        run_getter(job, b, getter, o);
        return;
    }
    array_element(job, at, b, v);
}

pub fn array_store(job: &mut crate::source_vm::Job<'_>, at: i64, mut a: crate::value::Value, i: i64, mut v: crate::value::Value, wait: i64) -> bool {
    
    if ((crate::source_vm::dense(job, a) && { let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::writable(&*(job), _a0) }) && !(crate::source_vm::initialized({ let _a1 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a1) }))) {
        return crate::source_vm::set_element(job.heap, a, i, v);
    }
    let mut k: crate::value::Value = crate::source_vm::index_key(job.heap, i);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if crate::proxy::is_proxy(&*(job.heap), a) {
        let mut d: crate::value::Value = crate::proxy::new_descriptor(job.heap);
        if ((job.heap.fault != crate::source_vm::Fault::None) || !((((crate::proxy::set_field(job.heap, d, 2i64, v) && { let _a2 = crate::value::boolean(true); crate::proxy::set_field(job.heap, d, 3i64, _a2) }) && { let _a3 = crate::value::boolean(true); crate::proxy::set_field(job.heap, d, 0i64, _a3) }) && { let _a4 = crate::value::boolean(true); crate::proxy::set_field(job.heap, d, 1i64, _a4) }))) {
            return false;
        }
        job.frames[(at) as usize].pc = wait;
        { let _a5 = crate::value::js_undefined(); let _a6 = ((job.operands).len() as i64); crate::proxy::proxy_push(job, 7i64, a, k, _a5, d, 1i64, _a6) };
        return false;
    }
    return { let _a7 = crate::descriptors::PropertyDescriptor { value: v, get: crate::value::js_undefined(), set: crate::value::js_undefined(), has_value: true, has_writable: true, has_get: false, has_set: false, has_enumerable: true, has_configurable: true, writable: true, enumerable: true, configurable: true, }; crate::descriptors::define_entry(job, a, k, _a7) };
}

pub fn flatten_begin(job: &mut crate::source_vm::Job<'_>, at: i64, mut r: crate::value::Value) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeFlatMap;
    let mut base: i64 = job.frames[(at) as usize].operand_base;
    let mut flat: bool = crate::proxy::is_array_value(job, r);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(flat) {
        if flatten_store(job, at, r, 8i64) {
            callbacks_advance(job, at, b);
        }
        return;
    }
    { let _ix0 = ((base).wrapping_add(0i64)) as usize; let _rhs1 = r; job.operands[_ix0] = _rhs1; }
    { let _ix2 = ((base).wrapping_add(2i64)) as usize; let _rhs3 = crate::value::number(0.0f64); job.operands[_ix2] = _rhs3; }
    job.frames[(at) as usize].pc = 9i64;
    crate::array_methods::get_named(job, b, r, b"length" as &[u8]);
}

pub fn flatten_store(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value, wait: i64) -> bool {
    let mut base: i64 = job.frames[(at) as usize].operand_base;
    let mut to: f64 = crate::value::num(job.operands[((base).wrapping_add(1i64)) as usize]);
    if (to >= crate::array_methods::max_safe_integer()) {
        crate::realm::type_error(job, b"array-like length exceeds 2^53 - 1" as &[u8]);
        return false;
    }
    { let _ix0 = ((base).wrapping_add(1i64)) as usize; let _rhs1 = crate::value::number((to + 1.0f64)); job.operands[_ix0] = _rhs1; }
    return { let _a2 = job.frames[(at) as usize].output; let _a3 = ((to) as i64); array_store(job, at, _a2, _a3, v, wait) };
}

pub fn flatten_visit(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeFlatMap;
    let mut base: i64 = job.frames[(at) as usize].operand_base;
    let mut e: crate::value::Value = job.operands[((base).wrapping_add(0i64)) as usize];
    let mut j: i64 = ((crate::value::num(job.operands[((base).wrapping_add(2i64)) as usize])) as i64);
    if (j >= ((crate::value::num(job.operands[((base).wrapping_add(3i64)) as usize])) as i64)) {
        { let _ix0 = ((base).wrapping_add(0i64)) as usize; let _rhs1 = crate::value::js_undefined(); job.operands[_ix0] = _rhs1; }
        job.frames[(at) as usize].pc = 1i64;
        callbacks_advance(job, at, b);
        return;
    }
    if (({ let _a2 = ((crate::value::id(e)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind == 1i8) && !(crate::source_vm::initialized({ let _a3 = ((crate::value::id(e)) as i64); crate::source_vm::node(&*(job.heap), _a3) }))) {
        let (mut v, mut found) = crate::source_vm::own_element(job.heap, e, j);
        if found {
            flatten_element(job, at, v);
            return;
        }
    }
    let mut key: crate::value::Value = crate::source_vm::index_key(job.heap, j);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut has: bool = crate::source_vm::has_property(job.heap, e, key);
    if crate::proxy::proxy_pending(&*(job.heap), 5i64) {
        job.frames[(at) as usize].pc = 11i64;
        { let _a4 = crate::value::js_undefined(); let _a5 = crate::value::js_undefined(); crate::proxy::proxy_take(job, 5i64, _a4, _a5, false) };
        return;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(has) {
        { let _ix6 = ((base).wrapping_add(2i64)) as usize; let _rhs7 = crate::value::number((((j).wrapping_add(1i64)) as f64)); job.operands[_ix6] = _rhs7; }
        return;
    }
    flatten_get(job, at);
}

pub fn flatten_element(job: &mut crate::source_vm::Job<'_>, at: i64, mut v: crate::value::Value) {
    let mut base: i64 = job.frames[(at) as usize].operand_base;
    { let _ix0 = ((base).wrapping_add(2i64)) as usize; let _rhs1 = crate::value::number((crate::value::num(bbp_rt::idx_nobc(&(job.operands)[..], ((base).wrapping_add(2i64)) as usize)) + 1.0f64)); job.operands[_ix0] = _rhs1; }
    job.frames[(at) as usize].pc = 10i64;
    flatten_store(job, at, v, 13i64);
}

pub fn flatten_get(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut b: crate::realm::Builtin = crate::realm::Builtin::ArrayPrototypeFlatMap;
    let mut base: i64 = job.frames[(at) as usize].operand_base;
    let mut e: crate::value::Value = job.operands[((base).wrapping_add(0i64)) as usize];
    let mut key: crate::value::Value = { let _a0 = ((crate::value::num(job.operands[((base).wrapping_add(2i64)) as usize])) as i64); crate::source_vm::index_key(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, e, key);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = 12i64;
        run_getter(job, b, getter, e);
        return;
    }
    flatten_element(job, at, v);
}

