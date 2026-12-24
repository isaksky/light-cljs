// Emitted from crates/big-boy-pants-js/src/symbols.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn symbol_builtin(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    match b {
        crate::realm::Builtin::SymbolFunction => {
            let mut d: crate::value::Value = { let _a0 = crate::realm::arg(args, 0i64); crate::source_vm::form_value(job.heap, _a0) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            if crate::value::is_undefined(d) {
                return new_symbol(job.heap, d, false);
            }
            let mut text: crate::value::Value = crate::realm::primitive_string(job, b, d);
            return if (job.heap.fault == crate::source_vm::Fault::None) {
                new_symbol(job.heap, text, false)
            } else { crate::value::js_undefined() };
        },
        crate::realm::Builtin::SymbolFor => {
            let mut k: crate::value::Value = { let _a1 = crate::realm::arg(args, 0i64); crate::source_vm::form_value(job.heap, _a1) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            let mut text: crate::value::Value = crate::realm::primitive_string(job, b, k);
            return if (job.heap.fault == crate::source_vm::Fault::None) {
                symbol_for(job.heap, text)
            } else { crate::value::js_undefined() };
        },
        crate::realm::Builtin::SymbolKeyFor => {
            let mut s: crate::value::Value = crate::realm::arg(args, 0i64);
            if !(crate::value::is_symbol(s)) {
                return crate::realm::type_error(job, b"not a symbol" as &[u8]);
            }
            return if crate::source_vm::registered_symbol(&*(job.heap), s) {
                { let _a2 = crate::source_vm::symbol_node(s); crate::source_vm::node(&*(job.heap), _a2) }.value
            } else { crate::value::js_undefined() };
        },
        crate::realm::Builtin::SymbolPrototypeToString => {
            let mut s: crate::value::Value = this_symbol(job, receiver);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
            crate::source_vm::append_descriptive(&*(job.heap), s, &mut units);
            if !({ let _a3 = ((units).len() as i64); crate::source_vm::units_fit(&*(job.heap), _a3) }) {
                crate::source_vm::memory(job.heap);
                return crate::value::js_undefined();
            }
            return crate::source_vm::string(job.heap, &(units)[..]);
        },
        crate::realm::Builtin::SymbolPrototypeValueOf | crate::realm::Builtin::SymbolPrototypeToPrimitive => {
            return this_symbol(job, receiver);
        },
        crate::realm::Builtin::SymbolPrototypeDescription => {
            let mut s: crate::value::Value = this_symbol(job, receiver);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            if (crate::source_vm::symbol_node(s) >= 0i64) {
                return { let _a4 = crate::source_vm::symbol_node(s); crate::source_vm::node(&*(job.heap), _a4) }.value;
            }
            let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
            crate::source_vm::append_description(&*(job.heap), s, &mut units);
            return crate::source_vm::string(job.heap, &(units)[..]);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return crate::value::js_undefined();
        },
    }
}

pub fn new_symbol(heap: &mut crate::source_vm::Heap, mut description: crate::value::Value, registered: bool) -> crate::value::Value {
    let mut o: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 28i8, flags: if registered {
        1u8
    } else { 0u8 }, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: description, namespace_value: if registered {
        heap.registry
    } else { crate::value::js_null() }, }; crate::source_vm::allocate(heap, _a0) };
    if !(crate::value::is_object(o)) {
        return crate::value::js_undefined();
    }
    let mut s: crate::value::Value = crate::source_vm::symbol_at(((crate::value::id(o)) as i64));
    if registered {
        heap.registry = s;
    }
    return s;
}

pub fn symbol_for(heap: &mut crate::source_vm::Heap, mut key: crate::value::Value) -> crate::value::Value {
    let mut at: crate::value::Value = heap.registry;
    while !(crate::value::is_null(at)) {
        let mut n: crate::source_vm::Node = { let _a0 = crate::source_vm::symbol_node(at); *(crate::source_vm::node(&*(heap), _a0)) };
        if !({ let _a1 = (1i64).wrapping_add(crate::source_vm::str_len(&*(heap), key)); crate::source_vm::charge(heap, _a1) }) {
            return crate::value::js_undefined();
        }
        if { let _a2 = n.value; crate::source_vm::same_text(&*(heap), _a2, key) } {
            return at;
        }
        at = n.namespace_value;
    }
    return new_symbol(heap, key, true);
}

pub fn this_symbol(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value) -> crate::value::Value {
    
    if crate::value::is_symbol(receiver) {
        return receiver;
    }
    if ((crate::value::is_object(receiver) && ({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 22i8)) && crate::value::is_symbol({ let _a1 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value)) {
        return { let _a2 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.value;
    }
    return crate::realm::type_error(job, b"not a symbol" as &[u8]);
}

