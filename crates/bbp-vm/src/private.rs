// Emitted from crates/big-boy-pants-js/src/private.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

pub fn has_private(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return (crate::value::is_object(v) && (crate::value::is_symbol({ let _a0: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a1) }); crate::source_vm::metadata(&_a0, &(heap.extras)[..]) }) || (private_row(heap, v) >= 0i64)));
}

pub fn private_row(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> i64 {
    if !(crate::value::is_object(v)) {
        return -1i64;
    }
    let mut m: crate::value::Value = { let _a0: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a1) }); crate::source_vm::metadata(&_a0, &(heap.extras)[..]) };
    if (!(crate::value::is_object(m)) || !(private_holder((({ let _a2 = ((crate::value::id(v)) as i64); crate::source_vm::node(heap, _a2) }.kind) as i64)))) {
        return -1i64;
    }
    return if ({ let _a3 = ((crate::value::id(m)) as i64); crate::source_vm::node(heap, _a3) }.kind == 29i8) {
        ((crate::value::id(m)) as i64)
    } else { -1i64 };
}

pub const fn private_holder(kind: i64) -> bool {
    return ((kind == 24i64) || crate::snapshot::named(kind));
}

pub fn private_storage(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> i64 {
    let mut index: i64 = private_row(&*(heap), v);
    if (index >= 0i64) {
        return index;
    }
    let mut name: crate::value::Value = { let _a0: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(heap), _a1) }); crate::source_vm::metadata(&_a0, &(heap.extras)[..]) };
    let mut row: crate::value::Value = { let _a2 = crate::source_vm::Node { kind: 29i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a2) };
    if !(crate::value::is_object(row)) {
        return -1i64;
    }
    if (crate::value::is_symbol(name) && !({ let _a3 = ((crate::value::id(row)) as i64); let _a4 = crate::source_vm::Property { key: name, value: crate::value::js_undefined(), attrs: crate::source_vm::attr_writable(), }; crate::source_vm::dict_append(heap, _a3, _a4) })) {
        return -1i64;
    }
    { let _a5 = ((crate::value::id(v)) as i64); let _a6 = crate::source_vm::compact_link(row); crate::source_vm::set_metadata(heap, _a5, _a6) };
    return ((crate::value::id(row)) as i64);
}

pub fn private_find(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, mut name: crate::value::Value) -> (i64, crate::source_vm::Property) {
    if crate::value::is_object(v) {
        let mut inline_name: crate::value::Value = { let _a0: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(heap), _a1) }); crate::source_vm::metadata(&_a0, &(heap.extras)[..]) };
        if crate::value::is_symbol(inline_name) {
            if (crate::source_vm::charge(heap, 1i64) && (inline_name == name)) {
                return (0i64, crate::source_vm::Property { key: name, value: crate::value::js_undefined(), attrs: crate::source_vm::attr_writable(), });
            }
            return (-1i64, crate::source_vm::Property { key: crate::value::js_undefined(), value: crate::value::js_undefined(), attrs: 0u8, });
        }
    }
    let mut r: i64 = private_row(&*(heap), v);
    if (r < 0i64) {
        return (-1i64, crate::source_vm::Property { key: crate::value::js_undefined(), value: crate::value::js_undefined(), attrs: 0u8, });
    }
    let mut w: i64 = crate::source_vm::key_word(name);
    for i in 0u32..(crate::source_vm::key_count(crate::source_vm::node(&*(heap), r))) {
        if !(crate::source_vm::charge(heap, 1i64)) {
            return (-1i64, crate::source_vm::Property { key: crate::value::js_undefined(), value: crate::value::js_undefined(), attrs: 0u8, });
        }
        let mut p: crate::source_vm::Property = crate::source_vm::dict_at(&*(heap), r, ((i) as i64));
        if (crate::source_vm::key_word(p.key) == w) {
            return (((i) as i64), p);
        }
    }
    return (-1i64, crate::source_vm::Property { key: crate::value::js_undefined(), value: crate::value::js_undefined(), attrs: 0u8, });
}

pub fn new_private_name(job: &mut crate::source_vm::Job<'_>, mut description: crate::value::Value) {
    let mut s: crate::value::Value = crate::symbols::new_symbol(job.heap, description, false);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.operands).push(s);
    }
}

pub fn get_private(job: &mut crate::source_vm::Job<'_>) {
    
    let mut name: crate::value::Value = (job.operands).pop_checked();
    let mut object: crate::value::Value = (job.operands).pop_checked();
    if (!(private_name(job, name)) || !(crate::source_vm::valid(job.heap, object))) {
        return;
    }
    let (mut i, mut p) = private_find(job.heap, object, name);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (i < 0i64) {
        private_error(job);
        return;
    }
    if !(crate::value::is_accessor(p.value)) {
        { let _pv0 = p.value; (job.operands).push(_pv0) };
        return;
    }
    let mut getter: crate::value::Value = { let _a1 = p.value; crate::source_vm::pair(&*(job.heap), _a1) }.get;
    if !(crate::value::is_object(getter)) {
        crate::realm::type_error(job, b"private accessor has no getter" as &[u8]);
        return;
    }
    if ({ let _a2 = ((crate::value::id(getter)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind == 2i8) {
        crate::source_vm::enter(job, getter, object, &[]);
    } else {
        crate::function_calls::call_accessor(job, getter, object, &[]);
    }
}

pub fn private_name(job: &mut crate::source_vm::Job<'_>, mut name: crate::value::Value) -> bool {
    if (crate::source_vm::symbol_node(name) < 0i64) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    return crate::source_vm::valid(job.heap, name);
}

pub fn private_error(job: &mut crate::source_vm::Job<'_>) {
    crate::realm::type_error(job, b"invalid private member receiver or operation" as &[u8]);
}

pub fn put_private(job: &mut crate::source_vm::Job<'_>) {
    
    let mut value: crate::value::Value = (job.operands).pop_checked();
    let mut name: crate::value::Value = (job.operands).pop_checked();
    let mut object: crate::value::Value = (job.operands).pop_checked();
    if ((!(private_name(job, name)) || !(crate::source_vm::valid(job.heap, object))) || !(crate::source_vm::valid(job.heap, value))) {
        return;
    }
    let (mut i, mut p) = private_find(job.heap, object, name);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (i < 0i64) {
        private_error(job);
        return;
    }
    if crate::value::is_accessor(p.value) {
        let mut setter: crate::value::Value = { let _a0 = p.value; crate::source_vm::pair(&*(job.heap), _a0) }.set;
        if !(crate::value::is_object(setter)) {
            private_error(job);
            return;
        }
        crate::source_vm::call_setter(job, setter, object, value, value);
        return;
    }
    if ((p.attrs & crate::source_vm::attr_writable()) == 0u8) {
        private_error(job);
        return;
    }
    if !({ let _a1 = ((crate::value::id(object)) as i64); crate::source_vm::writable(&*(job), _a1) }) {
        { let _a2 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a2, b"a private field" as &[u8]) };
        return;
    }
    if (!(crate::value::is_undefined(value)) || !(crate::value::is_symbol({ let _a3: crate::source_vm::Node = *({ let _a4 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(job.heap), _a4) }); crate::source_vm::metadata(&_a3, &(job.heap.extras)[..]) }))) {
        let mut row: i64 = private_storage(job.heap, object);
        if (row < 0i64) {
            return;
        }
        let mut q: crate::source_vm::Property = p;
        q.value = value;
        crate::source_vm::set_dict_at(job.heap, row, i, q);
    }
    (job.operands).push(value);
}

pub fn private_in(job: &mut crate::source_vm::Job<'_>) {
    
    let mut object: crate::value::Value = (job.operands).pop_checked();
    let mut name: crate::value::Value = (job.operands).pop_checked();
    if (!(private_name(job, name)) || !(crate::source_vm::valid(job.heap, object))) {
        return;
    }
    if !(crate::source_vm::javascript_object(&*(job.heap), object)) {
        crate::realm::type_error(job, b"private brand check on a non-object" as &[u8]);
        return;
    }
    let (mut i, mut p) = private_find(job.heap, object, name);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        { let _pv0 = crate::value::boolean((i >= 0i64)); (job.operands).push(_pv0) };
    }
}

pub fn define_private(job: &mut crate::source_vm::Job<'_>, op: i64) {
    
    let mut value: crate::value::Value = (job.operands).pop_checked();
    let mut name: crate::value::Value = (job.operands).pop_checked();
    let mut object: crate::value::Value = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize];
    if ((!(private_name(job, name)) || !(crate::source_vm::valid(job.heap, object))) || !(crate::source_vm::valid(job.heap, value))) {
        return;
    }
    if (!(crate::value::is_object(object)) || !(private_holder((({ let _a0 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind) as i64)))) {
        private_error(job);
        return;
    }
    if !({ let _a1 = ((crate::value::id(object)) as i64); crate::source_vm::writable(&*(job), _a1) }) {
        { let _a2 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a2, b"a private field" as &[u8]) };
        return;
    }
    let mut getter: bool = (op == 188i64);
    let mut setter: bool = (op == 189i64);
    let (mut i, mut p) = private_find(job.heap, object, name);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (i >= 0i64) {
        let mut old: crate::source_vm::Pair = { let _a3 = p.value; crate::source_vm::pair(&*(job.heap), _a3) };
        if (crate::value::is_accessor(p.value) && ((getter && crate::value::is_undefined(old.get)) || (setter && crate::value::is_undefined(old.set)))) {
            let mut a: i64 = { let _a4 = if getter {
                crate::source_vm::Pair { get: value, set: old.set, }
            } else { crate::source_vm::Pair { get: old.get, set: value, } }; crate::source_vm::add_accessor(job.heap, _a4) };
            if (a < 0i64) {
                return;
            }
            let mut q: crate::source_vm::Property = p;
            q.value = crate::value::accessor_value(((((a) as u32)) as i64));
            { let _a5 = private_row(&*(job.heap), object); crate::source_vm::set_dict_at(job.heap, _a5, i, q) };
            return;
        }
        crate::realm::type_error(job, b"private member already initialized" as &[u8]);
        return;
    }
    let mut record: crate::source_vm::Property = crate::source_vm::Property { key: name, value: value, attrs: if (op == 186i64) {
        crate::source_vm::attr_writable()
    } else { 0u8 }, };
    if (getter || setter) {
        let mut a: i64 = { let _a6 = if getter {
            crate::source_vm::Pair { get: value, set: crate::value::js_undefined(), }
        } else { crate::source_vm::Pair { get: crate::value::js_undefined(), set: value, } }; crate::source_vm::add_accessor(job.heap, _a6) };
        if (a < 0i64) {
            return;
        }
        record.value = crate::value::accessor_value(((((a) as u32)) as i64));
    }
    if (((job.inline_calls && (op == 186i64)) && crate::value::is_undefined(value)) && crate::value::is_undefined({ let _a7: crate::source_vm::Node = *({ let _a8 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(job.heap), _a8) }); crate::source_vm::metadata(&_a7, &(job.heap.extras)[..]) })) {
        { let _a9 = ((crate::value::id(object)) as i64); let _a10 = crate::source_vm::compact_link(name); crate::source_vm::set_metadata(job.heap, _a9, _a10) };
        return;
    }
    let mut r: i64 = private_storage(job.heap, object);
    if (r >= 0i64) {
        crate::source_vm::dict_append(job.heap, r, record);
    }
}

