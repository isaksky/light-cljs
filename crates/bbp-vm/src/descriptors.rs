// Emitted from crates/big-boy-pants-js/src/descriptors.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct PropertyDescriptor {
    pub value: crate::value::Value,
    pub get: crate::value::Value,
    pub set: crate::value::Value,
    pub has_value: bool,
    pub has_writable: bool,
    pub has_get: bool,
    pub has_set: bool,
    pub has_enumerable: bool,
    pub has_configurable: bool,
    pub writable: bool,
    pub enumerable: bool,
    pub configurable: bool,
}
unsafe impl bbp_rt::Pod for PropertyDescriptor {}
impl Default for PropertyDescriptor {
    fn default() -> Self {
        Self {
            value: crate::value::js_undefined(),
            get: crate::value::js_undefined(),
            set: crate::value::js_undefined(),
            has_value: false,
            has_writable: false,
            has_get: false,
            has_set: false,
            has_enumerable: false,
            has_configurable: false,
            writable: false,
            enumerable: false,
            configurable: false,
        }
    }
}

#[inline(always)]
pub fn own_descriptor_reads(mut b: crate::realm::Builtin) -> bool {
    return ((b == crate::realm::Builtin::ObjectGetOwnPropertyDescriptor) || (b == crate::realm::Builtin::ReflectGetOwnPropertyDescriptor));
}

#[inline(always)]
pub fn descriptor_native(mut b: crate::realm::Builtin) -> bool {
    return (((b == crate::realm::Builtin::ObjectDefineProperty) || (b == crate::realm::Builtin::ObjectDefineProperties)) || (b == crate::realm::Builtin::ReflectDefineProperty));
}

pub fn reflect_own_descriptor(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut target: crate::value::Value, mut k: crate::value::Value) -> crate::value::Value {
    if !(crate::value::is_object(target)) {
        return crate::realm::type_error(job, b"Reflect.getOwnPropertyDescriptor: the target is not an object" as &[u8]);
    }
    return crate::realm::own_descriptor(job, b, target, k);
}

pub fn reflect_delete(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut target: crate::value::Value, mut kv: crate::value::Value) -> crate::value::Value {
    
    if !(crate::value::is_object(target)) {
        return crate::realm::type_error(job, b"Reflect.deleteProperty: the target is not an object" as &[u8]);
    }
    let mut k: crate::value::Value = crate::realm::property_key(job, b, kv);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (!({ let _a0 = ((crate::value::id(target)) as i64); crate::source_vm::writable(&*(job), _a0) }) && !({ let _a1 = ((crate::value::id(target)) as i64); crate::regexp_object::shared_regexp(&*(job.heap), _a1) })) {
        crate::source_vm::image_write(job, k, b"" as &[u8]);
        return crate::value::js_undefined();
    }
    if (crate::value::is_string(k) && (crate::source_vm::key_is(job.heap, k, b"length" as &[u8]) || crate::source_vm::key_is(job.heap, k, b"name" as &[u8]))) {
        crate::source_vm::prepare_function(job, target, k, true);
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut ok: bool = crate::source_vm::delete_property(job.heap, target, k);
    return if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::value::boolean(ok)
    } else { crate::value::js_undefined() };
}

pub fn define_accessor_half(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, mut kv: crate::value::Value, mut f: crate::value::Value) -> crate::value::Value {
    
    let mut o: crate::value::Value = crate::realm::to_object(job, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if !(crate::function_calls::is_callable(&*(job.heap), f)) {
        return { let _a0 = if (b == crate::realm::Builtin::ObjectPrototypeDefineGetter) {
            b"invalid getter" as &[u8]
        } else { b"invalid setter" as &[u8] }; crate::realm::type_error(job, _a0) };
    }
    let mut k: crate::value::Value = crate::realm::property_key(job, b, kv);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut d: PropertyDescriptor = PropertyDescriptor { value: crate::value::js_undefined(), get: crate::value::js_undefined(), set: crate::value::js_undefined(), has_value: false, has_writable: false, has_get: false, has_set: false, has_enumerable: true, has_configurable: true, writable: false, enumerable: true, configurable: true, };
    if (b == crate::realm::Builtin::ObjectPrototypeDefineGetter) {
        d.has_get = true;
        d.get = f;
    } else {
        d.has_set = true;
        d.set = f;
    }
    let mut ok: bool = define_descriptor(job, o, k, d);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if !(ok) {
        { let _a1 = crate::source_vm::Fault::TypeError; crate::source_vm::named_error(job, _a1, b"cannot redefine property '" as &[u8], k, b"'" as &[u8]) };
    }
    return crate::value::js_undefined();
}

pub fn define_descriptor(job: &mut crate::source_vm::Job<'_>, mut object: crate::value::Value, mut k: crate::value::Value, mut d: PropertyDescriptor) -> bool {
    
    let mut o: i64 = ((crate::value::id(object)) as i64);
    if (crate::source_vm::node(&*(job.heap), o).kind == 24i8) {
        crate::proxy::proxy_fault(job.heap, 7i64);
        return false;
    }
    if crate::regexp_object::shared_regexp_node(crate::source_vm::node(&*(job.heap), o)) {
        return crate::regexp_object::define_shared_regexp(job, k, d);
    }
    let mut owned: bool = crate::source_vm::writable(&*(job), o);
    if (!(owned) && (!(crate::source_vm::listable(job, object)) || crate::source_vm::lazy_function(&*(job.heap), o))) {
        crate::source_vm::image_write(job, k, b"" as &[u8]);
        return false;
    }
    if owned {
        crate::source_vm::prepare_function(job, object, k, true);
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let mut current: crate::source_vm::Own = crate::source_vm::own_entry(job.heap, object, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if (current.found && crate::realm::is_pending(current.value)) {
        crate::realm::pending_fault(job.heap, k);
        return false;
    }
    if ((crate::source_vm::node(&*(job.heap), o).kind == 1i8) && crate::source_vm::key_is(job.heap, k, b"length" as &[u8])) {
        return define_length(job, object, k, current, d, owned);
    }
    let mut accessor: bool = accessor_descriptor(d);
    if !(owned) {
        if define_unchanged(job.heap, current, d) {
            return true;
        }
        crate::source_vm::image_write(job, k, b"" as &[u8]);
        return false;
    }
    if !(current.found) {
        if crate::source_vm::non_extensible(crate::source_vm::node(&*(job.heap), o)) {
            return false;
        }
        if accessor {
            let mut a: i64 = { let _a0 = crate::source_vm::Pair { get: d.get, set: d.set, }; crate::source_vm::add_accessor(job.heap, _a0) };
            if (a < 0i64) {
                return false;
            }
            return { let _a1 = crate::value::accessor_value(((((a) as u32)) as i64)); let _a2 = flag_attrs(false, d.enumerable, d.configurable); crate::source_vm::define_property(job.heap, object, k, _a1, _a2, 3i64) };
        }
        return { let _a3 = d.value; let _a4 = flag_attrs(d.writable, d.enumerable, d.configurable); crate::source_vm::define_property(job.heap, object, k, _a3, _a4, 3i64) };
    }
    let mut was_accessor: bool = crate::value::is_accessor(current.value);
    let mut fns: crate::source_vm::Pair = { let _a5 = current.value; crate::source_vm::pair(&*(job.heap), _a5) };
    let mut was_enumerable: bool = ((current.attrs & crate::source_vm::attr_enumerable()) != 0u8);
    let mut was_writable: bool = ((current.attrs & crate::source_vm::attr_writable()) != 0u8);
    if ((current.attrs & crate::source_vm::attr_configurable()) == 0u8) {
        if (d.has_configurable && d.configurable) {
            return false;
        }
        if (d.has_enumerable && (d.enumerable != was_enumerable)) {
            return false;
        }
        if ((accessor && !(was_accessor)) || (data_descriptor(d) && was_accessor)) {
            return false;
        }
        if was_accessor {
            if ((d.has_get && !({ let _a6 = d.get; let _a7 = fns.get; crate::source_vm::same_value(job.heap, _a6, _a7) })) || (d.has_set && !({ let _a8 = d.set; let _a9 = fns.set; crate::source_vm::same_value(job.heap, _a8, _a9) }))) {
                return false;
            }
        } else if !(was_writable) {
            if (d.has_writable && d.writable) {
                return false;
            }
            if (d.has_value && !({ let _a10 = d.value; let _a11 = current.value; crate::source_vm::same_value(job.heap, _a10, _a11) })) {
                return false;
            }
        }
    }
    let mut enumerable: bool = if d.has_enumerable {
        d.enumerable
    } else { was_enumerable };
    let mut configurable: bool = if d.has_configurable {
        d.configurable
    } else { ((current.attrs & crate::source_vm::attr_configurable()) != 0u8) };
    if (accessor || (was_accessor && !(data_descriptor(d)))) {
        let mut get: crate::value::Value = if d.has_get {
            d.get
        } else if was_accessor {
            fns.get
        } else { crate::value::js_undefined() };
        let mut set: crate::value::Value = if d.has_set {
            d.set
        } else if was_accessor {
            fns.set
        } else { crate::value::js_undefined() };
        let mut attrs: u8 = flag_attrs(false, enumerable, configurable);
        if (((was_accessor && (attrs == current.attrs)) && crate::source_vm::same_bits(get, fns.get)) && crate::source_vm::same_bits(set, fns.set)) {
            return true;
        }
        let mut a: i64 = { let _a12 = crate::source_vm::Pair { get: get, set: set, }; crate::source_vm::add_accessor(job.heap, _a12) };
        if (a < 0i64) {
            return false;
        }
        return { let _a13 = crate::value::accessor_value(((((a) as u32)) as i64)); crate::source_vm::define_property(job.heap, object, k, _a13, attrs, 3i64) };
    }
    let mut value: crate::value::Value = if d.has_value {
        d.value
    } else if was_accessor {
        crate::value::js_undefined()
    } else { current.value };
    let mut w: bool = if d.has_writable {
        d.writable
    } else if was_accessor {
        false
    } else { was_writable };
    let mut attrs: u8 = flag_attrs(w, enumerable, configurable);
    if ((!(was_accessor) && (attrs == current.attrs)) && (!(d.has_value) || { let _a14 = current.value; crate::source_vm::same_value(job.heap, value, _a14) })) {
        return true;
    }
    return crate::source_vm::define_property(job.heap, object, k, value, attrs, 3i64);
}

pub fn define_length(job: &mut crate::source_vm::Job<'_>, mut object: crate::value::Value, mut k: crate::value::Value, mut current: crate::source_vm::Own, mut d: PropertyDescriptor, owned: bool) -> bool {
    
    if !(owned) {
        if define_unchanged(job.heap, current, d) {
            return true;
        }
        crate::source_vm::image_write(job, k, b"" as &[u8]);
        return false;
    }
    let mut length: f64 = crate::value::num(current.value);
    if d.has_value {
        let mut n: f64 = { let _a0 = crate::realm::Builtin::ObjectDefineProperty; let _a1 = d.value; crate::realm::primitive_number(job, _a0, _a1) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return false;
        }
        let mut u: f64 = ((crate::source_vm::to_uint32(n)) as f64);
        if (u != n) {
            (job.detail).clear();
            for &c in (b"invalid array length" as &[u8])[..].iter() {
                (job.detail).push(((c) as u16));
            }
            job.heap.fault = crate::source_vm::Fault::RangeError;
            return false;
        }
        length = u;
    }
    let mut was_writable: bool = ((current.attrs & crate::source_vm::attr_writable()) != 0u8);
    if ((accessor_descriptor(d) || (d.has_configurable && d.configurable)) || (d.has_enumerable && d.enumerable)) {
        return false;
    }
    if (!(was_writable) && ((d.has_writable && d.writable) || (length != crate::value::num(current.value)))) {
        return false;
    }
    let mut w: bool = if d.has_writable {
        d.writable
    } else { was_writable };
    if ((w == was_writable) && (length == crate::value::num(current.value))) {
        return true;
    }
    return { let _a2 = crate::value::number(length); let _a3 = if w {
        crate::source_vm::attr_writable()
    } else { 0u8 }; crate::source_vm::define_property(job.heap, object, k, _a2, _a3, 3i64) };
}

pub fn define_unchanged(heap: &mut crate::source_vm::Heap, mut current: crate::source_vm::Own, mut d: PropertyDescriptor) -> bool {
    if !(current.found) {
        return false;
    }
    let mut was_accessor: bool = crate::value::is_accessor(current.value);
    if (d.has_configurable && (d.configurable != ((current.attrs & crate::source_vm::attr_configurable()) != 0u8))) {
        return false;
    }
    if (d.has_enumerable && (d.enumerable != ((current.attrs & crate::source_vm::attr_enumerable()) != 0u8))) {
        return false;
    }
    if was_accessor {
        if data_descriptor(d) {
            return false;
        }
        let mut fns: crate::source_vm::Pair = { let _a0 = current.value; crate::source_vm::pair(&*(heap), _a0) };
        return ((!(d.has_get) || crate::source_vm::same_bits(d.get, fns.get)) && (!(d.has_set) || crate::source_vm::same_bits(d.set, fns.set)));
    }
    if accessor_descriptor(d) {
        return false;
    }
    return ((!(d.has_writable) || (d.writable == ((current.attrs & crate::source_vm::attr_writable()) != 0u8))) && (!(d.has_value) || { let _a1 = d.value; let _a2 = current.value; crate::source_vm::same_value(heap, _a1, _a2) }));
}

#[inline(always)]
pub fn data_descriptor(mut d: PropertyDescriptor) -> bool {
    return (d.has_value || d.has_writable);
}

#[inline(always)]
pub fn accessor_descriptor(mut d: PropertyDescriptor) -> bool {
    return (d.has_get || d.has_set);
}

#[inline(always)]
pub const fn flag_attrs(writable: bool, enumerable: bool, configurable: bool) -> u8 {
    return ((if writable {
        crate::source_vm::attr_writable()
    } else { 0u8 } | if enumerable {
        crate::source_vm::attr_enumerable()
    } else { 0u8 }) | if configurable {
        crate::source_vm::attr_configurable()
    } else { 0u8 });
}

pub fn lookup_accessor_half(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, mut receiver: crate::value::Value, mut kv: crate::value::Value) -> crate::value::Value {
    
    let mut at: crate::value::Value = crate::realm::to_object(job, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut k: crate::value::Value = crate::realm::property_key(job, b, kv);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    loop {
        if ({ let _a0 = ((crate::value::id(at)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 24i8) {
            crate::proxy::proxy_fault(job.heap, 2i64);
            return crate::value::js_undefined();
        }
        let mut own: crate::source_vm::Own = crate::source_vm::enumerable_entry(job.heap, at, k);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if own.found {
            if crate::realm::is_pending(own.value) {
                crate::realm::pending_fault(job.heap, k);
                return crate::value::js_undefined();
            }
            if !(crate::value::is_accessor(own.value)) {
                return crate::value::js_undefined();
            }
            let mut fns: crate::source_vm::Pair = { let _a1 = own.value; crate::source_vm::pair(&*(job.heap), _a1) };
            return if (b == crate::realm::Builtin::ObjectPrototypeLookupGetter) {
                fns.get
            } else { fns.set };
        }
        let mut proto: crate::value::Value = { let _a2 = ((crate::value::id(at)) as i64); crate::realm::prototype(&*(job.heap), _a2) };
        if (!(crate::value::is_object(proto)) || !(crate::source_vm::charge(job.heap, 1i64))) {
            return crate::value::js_undefined();
        }
        at = proto;
    }
}

pub fn start_descriptor(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value], base: i64) {
    
    let mut target: crate::value::Value = crate::realm::arg(args, 0i64);
    if !(crate::value::is_object(target)) {
        { let _a0 = if (b == crate::realm::Builtin::ReflectDefineProperty) {
            b"Reflect.defineProperty: the target is not an object" as &[u8]
        } else { b"Object.defineProperty called on non-object" as &[u8] }; crate::realm::type_error(job, _a0) };
        return;
    }
    if (b == crate::realm::Builtin::ObjectDefineProperties) {
        let mut props: crate::value::Value = { let _a1 = crate::realm::arg(args, 1i64); crate::realm::to_object(job, _a1) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut keys: bbp_rt::ArenaVec<crate::source_vm::OwnKey> = bbp_rt::ArenaVec::new();
        if (!(crate::source_vm::listable(job, props)) || !(crate::source_vm::own_property_keys(job.heap, props, &mut keys))) {
            return;
        }
        let mut list: crate::value::Value = crate::source_vm::key_list(job.heap, props, &(keys)[..], true);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        (job.operands).truncate_checked((base) as usize);
        { let _pv2 = crate::source_vm::Frame { function: -1i64, pc: 1i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: target, output: list, index: 0i64, native: crate::source_vm::Native::Descriptor { which: b, }, }; (job.frames).push(_pv2) };
        { let _a3 = (((job.frames).len() as i64)).wrapping_sub(1i64); visit_properties(job, _a3, b) };
        return;
    }
    let mut kv: crate::value::Value = crate::realm::arg(args, 1i64);
    let mut attributes: crate::value::Value = crate::realm::arg(args, 2i64);
    let mut converts: bool = (crate::value::is_object(kv) && crate::source_vm::convertible(&*(job.heap), kv));
    let mut k: crate::value::Value = if converts {
        crate::value::js_undefined()
    } else { crate::realm::property_key(job, b, kv) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv4 = crate::source_vm::Frame { function: -1i64, pc: if converts {
        0i64
    } else { 2i64 }, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: attributes, argument_count: 0i64, input: target, output: k, index: 0i64, native: crate::source_vm::Native::Descriptor { which: b, }, }; (job.frames).push(_pv4) };
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if converts {
        (job.operands).push(kv);
        { let _a5 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a5, false, 1i64, 1i64) };
        return;
    }
    if begin_descriptor(job, at, b, attributes) {
        define_one(job, at, b);
    }
}

pub fn visit_properties(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    let mut list: i64 = ((crate::value::id(job.frames[(at) as usize].output)) as i64);
    loop {
        let mut i: i64 = job.frames[(at) as usize].argument_count;
        if (i >= ((crate::source_vm::key_count(crate::source_vm::node(&*(job.heap), list))) as i64)) {
            define_all(job, at);
            return;
        }
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return;
        }
        let mut props: crate::value::Value = crate::source_vm::node(&*(job.heap), list).value;
        let mut k: crate::value::Value = { let _a0 = (((crate::source_vm::node(&*(job.heap), list).keys) as i64)).wrapping_add(i); crate::source_vm::property_row(&*(job.heap), _a0) }.key;
        let mut own: crate::source_vm::Own = crate::source_vm::enumerable_entry(job.heap, props, k);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if (!(own.found) || ((own.attrs & crate::source_vm::attr_enumerable()) == 0u8)) {
            { let _a1 = (((crate::source_vm::node(&*(job.heap), list).keys) as i64)).wrapping_add(i); crate::source_vm::property_mut(job.heap, _a1) }.value = crate::value::js_null();
            job.frames[(at) as usize].argument_count = (job.frames[(at) as usize].argument_count).wrapping_add(1i64);
            continue;
        }
        crate::source_vm::prepare_function(job, props, k, false);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let (mut v, mut getter) = crate::source_vm::lookup(job.heap, props, k);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if crate::value::is_object(getter) {
            job.frames[(at) as usize].pc = 1i64;
            crate::array_callbacks::run_getter(job, b, getter, props);
            return;
        }
        if (!(begin_descriptor(job, at, b, v)) || !(keep_descriptor(job, at))) {
            return;
        }
    }
}

pub fn define_all(job: &mut crate::source_vm::Job<'_>, at: i64) {
    job.frames[(at) as usize].index = 0i64;
    define_from(job, at);
}

pub fn define_from(job: &mut crate::source_vm::Job<'_>, at: i64) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut list: i64 = ((crate::value::id(frame.output)) as i64);
    for i in (frame.index)..(((crate::source_vm::key_count(crate::source_vm::node(&*(job.heap), list))) as i64)) {
        let mut r: crate::source_vm::Property = { let _a0 = (((crate::source_vm::node(&*(job.heap), list).keys) as i64)).wrapping_add(i); *(crate::source_vm::property_row(&*(job.heap), _a0)) };
        if !(crate::value::is_object(r.value)) {
            continue;
        }
        if { let _a1 = frame.input; crate::proxy::is_proxy(&*(job.heap), _a1) } {
            job.frames[(at) as usize].index = i;
            job.frames[(at) as usize].pc = 4i64;
            { let _a2 = frame.input; let _a3 = r.key; let _a4 = crate::value::js_undefined(); let _a5 = r.value; let _a6 = ((job.operands).len() as i64); crate::proxy::proxy_push(job, 7i64, _a2, _a3, _a4, _a5, 0i64, _a6) };
            return;
        }
        let mut d: PropertyDescriptor = { let _a7 = r.value; descriptor_of(job.heap, _a7) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut converts: bool = { let _a8 = frame.input; let _a9 = r.key; length_definition(job.heap, _a8, _a9, d) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if converts {
            job.frames[(at) as usize].index = i;
            { let _a10 = d.value; convert_length(job, at, 5i64, _a10) };
            return;
        }
        if !({ let _a11 = frame.input; let _a12 = r.key; define_entry(job, _a11, _a12, d) }) {
            return;
        }
    }
    { let _a13 = frame.input; crate::source_vm::finish_native(job, frame, _a13) };
}

pub fn descriptor_of(heap: &mut crate::source_vm::Heap, mut d: crate::value::Value) -> PropertyDescriptor {
    let mut r: PropertyDescriptor = PropertyDescriptor { value: crate::value::js_undefined(), get: crate::value::js_undefined(), set: crate::value::js_undefined(), has_value: false, has_writable: false, has_get: false, has_set: false, has_enumerable: false, has_configurable: false, writable: false, enumerable: false, configurable: false, };
    let (mut value, mut has_value) = crate::proxy::field_of(heap, d, 2i64);
    r.value = value;
    r.has_value = has_value;
    let (mut get, mut has_get) = crate::proxy::field_of(heap, d, 4i64);
    r.get = get;
    r.has_get = has_get;
    let (mut set, mut has_set) = crate::proxy::field_of(heap, d, 5i64);
    r.set = set;
    r.has_set = has_set;
    let (mut w, mut has_w) = crate::proxy::field_of(heap, d, 3i64);
    r.writable = (has_w && crate::value::flag(w));
    r.has_writable = has_w;
    let (mut e, mut has_e) = crate::proxy::field_of(heap, d, 0i64);
    r.enumerable = (has_e && crate::value::flag(e));
    r.has_enumerable = has_e;
    let (mut c, mut has_c) = crate::proxy::field_of(heap, d, 1i64);
    r.configurable = (has_c && crate::value::flag(c));
    r.has_configurable = has_c;
    return r;
}

pub fn length_definition(heap: &mut crate::source_vm::Heap, mut object: crate::value::Value, mut k: crate::value::Value, mut d: PropertyDescriptor) -> bool {
    if (((!(d.has_value) || !({ let _a0 = d.value; crate::source_vm::convertible(&*(heap), _a0) })) || !(crate::value::is_object(object))) || ({ let _a1 = ((crate::value::id(object)) as i64); crate::source_vm::node(&*(heap), _a1) }.kind != 1i8)) {
        return false;
    }
    return crate::source_vm::key_is(heap, k, b"length" as &[u8]);
}

pub fn convert_length(job: &mut crate::source_vm::Job<'_>, at: i64, pc: i64, mut value: crate::value::Value) {
    job.frames[(at) as usize].pc = pc;
    if (crate::array_methods::push_operand(job, value) && crate::array_methods::push_operand(job, value)) {
        { let _a0 = crate::source_vm::Hint::Number; crate::source_vm::start_convert(job, _a0, true, 2i64, 2i64) };
    }
}

pub fn define_entry(job: &mut crate::source_vm::Job<'_>, mut object: crate::value::Value, mut k: crate::value::Value, mut d: PropertyDescriptor) -> bool {
    let mut ok: bool = define_descriptor(job, object, k, d);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if !(ok) {
        { let _a0 = crate::source_vm::Fault::TypeError; crate::source_vm::named_error(job, _a0, b"cannot redefine property '" as &[u8], k, b"'" as &[u8]) };
        return false;
    }
    if ((d.has_value && !(accessor_descriptor(d))) && crate::value::is_string(k)) {
        { let _a1 = d.value; crate::source_vm::record(job, object, k, _a1) };
    }
    return true;
}

pub fn begin_descriptor(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut v: crate::value::Value) -> bool {
    
    if !(crate::value::is_object(v)) {
        crate::realm::type_error(job, b"Property description must be an object" as &[u8]);
        return false;
    }
    let mut d: crate::value::Value = crate::proxy::new_descriptor(job.heap);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    job.frames[(at) as usize].receiver = v;
    job.frames[(at) as usize].callee = d;
    job.frames[(at) as usize].index = 0i64;
    job.frames[(at) as usize].pc = 2i64;
    return (crate::proxy::descriptor_fields(job, at, b, 2i64) && crate::proxy::descriptor_valid(job, d, b));
}

pub fn keep_descriptor(job: &mut crate::source_vm::Job<'_>, at: i64) -> bool {
    
    let mut list: i64 = ((crate::value::id(job.frames[(at) as usize].output)) as i64);
    let mut i: i64 = job.frames[(at) as usize].argument_count;
    if (i >= ((crate::source_vm::key_count(crate::source_vm::node(&*(job.heap), list))) as i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    { let _a0 = (((crate::source_vm::node(&*(job.heap), list).keys) as i64)).wrapping_add(i); crate::source_vm::property_mut(job.heap, _a0) }.value = job.frames[(at) as usize].callee;
    job.frames[(at) as usize].argument_count = (job.frames[(at) as usize].argument_count).wrapping_add(1i64);
    { let _ix1 = (at) as usize; let _rhs2 = crate::value::js_undefined(); job.frames[_ix1].callee = _rhs2; }
    { let _ix3 = (at) as usize; let _rhs4 = crate::value::js_undefined(); job.frames[_ix3].receiver = _rhs4; }
    job.frames[(at) as usize].pc = 1i64;
    return true;
}

pub fn define_one(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    if { let _a0 = frame.input; crate::proxy::is_proxy(&*(job.heap), _a0) } {
        job.frames[(at) as usize].pc = 4i64;
        { let _a1 = frame.input; let _a2 = frame.output; let _a3 = crate::value::js_undefined(); let _a4 = frame.callee; let _a5 = ((job.operands).len() as i64); crate::proxy::proxy_push(job, 7i64, _a1, _a2, _a3, _a4, 0i64, _a5) };
        return;
    }
    let mut d: PropertyDescriptor = { let _a6 = frame.callee; descriptor_of(job.heap, _a6) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut converts: bool = { let _a7 = frame.input; let _a8 = frame.output; length_definition(job.heap, _a7, _a8, d) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if converts {
        { let _a9 = d.value; convert_length(job, at, 5i64, _a9) };
        return;
    }
    define_with(job, at, b, d);
}

pub fn define_with(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: crate::realm::Builtin, mut d: PropertyDescriptor) {
    
    let mut frame: crate::source_vm::Frame = job.frames[(at) as usize];
    let mut ok: bool = { let _a0 = frame.input; let _a1 = frame.output; define_descriptor(job, _a0, _a1, d) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (b == crate::realm::Builtin::ReflectDefineProperty) {
        { let _a2 = crate::value::boolean(ok); crate::source_vm::finish_native(job, frame, _a2) };
        return;
    }
    if !(ok) {
        { let _a3 = crate::source_vm::Fault::TypeError; let _a4 = frame.output; crate::source_vm::named_error(job, _a3, b"cannot redefine property '" as &[u8], _a4, b"'" as &[u8]) };
        return;
    }
    if (d.has_value && !(accessor_descriptor(d))) {
        { let _a5 = frame.input; let _a6 = frame.output; let _a7 = d.value; crate::source_vm::record(job, _a5, _a6, _a7) };
    }
    { let _a8 = frame.input; crate::source_vm::finish_native(job, frame, _a8) };
}

pub fn start_reflect_delete(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value], base: i64) {
    let mut r: crate::value::Value = { let _a0 = crate::realm::arg(args, 0i64); let _a1 = crate::realm::arg(args, 1i64); reflect_delete(job, b, _a0, _a1) };
    if crate::proxy::proxy_pending(&*(job.heap), 6i64) {
        (job.operands).truncate_checked((base) as usize);
        { let _a2 = crate::value::js_undefined(); let _a3 = crate::value::js_undefined(); crate::proxy::proxy_take(job, 6i64, _a2, _a3, false) };
        return;
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        (job.operands).truncate_checked((base) as usize);
        crate::source_vm::deliver(job, r);
    }
}

pub fn start_own_descriptor(job: &mut crate::source_vm::Job<'_>, mut b: crate::realm::Builtin, args: &[crate::value::Value], base: i64) {
    
    let mut target: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut kv: crate::value::Value = crate::realm::arg(args, 1i64);
    if !(crate::proxy::is_proxy(&*(job.heap), target)) {
        let mut r: crate::value::Value = if (b == crate::realm::Builtin::ReflectGetOwnPropertyDescriptor) {
            reflect_own_descriptor(job, b, target, kv)
        } else { crate::realm::own_descriptor(job, b, target, kv) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            (job.operands).truncate_checked((base) as usize);
            crate::source_vm::deliver(job, r);
        }
        return;
    }
    let mut k: crate::value::Value = crate::realm::property_key(job, b, kv);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 6i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: crate::value::js_undefined(), argument_count: 0i64, input: target, output: k, index: 0i64, native: crate::source_vm::Native::Descriptor { which: b, }, }; (job.frames).push(_pv0) };
    { let _a1 = crate::value::js_undefined(); let _a2 = crate::value::js_undefined(); crate::proxy::proxy_start(job, 2i64, target, k, _a1, _a2, false) };
}

pub fn converted_descriptor(job: &mut crate::source_vm::Job<'_>, mut d: crate::value::Value) -> PropertyDescriptor {
    let mut n: crate::value::Value = crate::source_vm::converted_length(job);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return PropertyDescriptor { value: crate::value::js_undefined(), get: crate::value::js_undefined(), set: crate::value::js_undefined(), has_value: false, has_writable: false, has_get: false, has_set: false, has_enumerable: false, has_configurable: false, writable: false, enumerable: false, configurable: false, };
    }
    let mut r: PropertyDescriptor = descriptor_of(job.heap, d);
    r.value = n;
    return r;
}

pub fn descriptor_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: crate::realm::Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if (frame.pc == 5i64) {
        if (b != crate::realm::Builtin::ObjectDefineProperties) {
            let mut d: PropertyDescriptor = { let _a0 = frame.callee; converted_descriptor(job, _a0) };
            if (job.heap.fault == crate::source_vm::Fault::None) {
                define_with(job, at, b, d);
            }
            return;
        }
        let mut r: crate::source_vm::Property = { let _a1 = ((({ let _a2 = ((crate::value::id(frame.output)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.keys) as i64)).wrapping_add(frame.index); *(crate::source_vm::property_row(&*(job.heap), _a1)) };
        let mut d: PropertyDescriptor = { let _a3 = r.value; converted_descriptor(job, _a3) };
        if ((job.heap.fault != crate::source_vm::Fault::None) || !({ let _a4 = frame.input; let _a5 = r.key; define_entry(job, _a4, _a5, d) })) {
            return;
        }
        job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
        define_from(job, at);
        return;
    }
    let mut v: crate::value::Value = (job.operands).pop_checked();
    match frame.pc {
        6i64 => {
            if crate::value::is_undefined(v) {
                crate::source_vm::finish_native(job, frame, v);
                return;
            }
            if (!(crate::value::is_object(v)) || ({ let _a6 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a6) }.kind != 16i8)) {
                job.heap.fault = crate::source_vm::Fault::InvalidState;
                return;
            }
            let mut o: crate::value::Value = crate::object_statics::descriptor_fields_object(job.heap, v);
            if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::source_vm::finish_native(job, frame, o);
            }
        },
        0i64 => {
            let mut k: crate::value::Value = crate::realm::property_key(job, b, v);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            job.frames[(at) as usize].output = k;
            if { let _a7 = frame.receiver; begin_descriptor(job, at, b, _a7) } {
                define_one(job, at, b);
            }
        },
        1i64 => if (begin_descriptor(job, at, b, v) && keep_descriptor(job, at)) {
            visit_properties(job, at, b);
        },
        2i64 => {
            if ((!(crate::proxy::descriptor_field(job, at, v, b)) || !(crate::proxy::descriptor_fields(job, at, b, 2i64))) || !({ let _a8 = job.frames[(at) as usize].callee; crate::proxy::descriptor_valid(job, _a8, b) })) {
                return;
            }
            if (b == crate::realm::Builtin::ObjectDefineProperties) {
                if keep_descriptor(job, at) {
                    visit_properties(job, at, b);
                }
            } else {
                define_one(job, at, b);
            }
        },
        3i64 => {
            if ((!({ let _a9 = crate::source_vm::truthy(&*(job.heap), v); crate::proxy::descriptor_present(job, at, b, 2i64, _a9) }) || !(crate::proxy::descriptor_fields(job, at, b, 2i64))) || !({ let _a10 = job.frames[(at) as usize].callee; crate::proxy::descriptor_valid(job, _a10, b) })) {
                return;
            }
            if (b == crate::realm::Builtin::ObjectDefineProperties) {
                if keep_descriptor(job, at) {
                    visit_properties(job, at, b);
                }
            } else {
                define_one(job, at, b);
            }
        },
        4i64 => {
            let mut ok: bool = crate::source_vm::truthy(&*(job.heap), v);
            if (b == crate::realm::Builtin::ReflectDefineProperty) {
                { let _a11 = crate::value::boolean(ok); crate::source_vm::finish_native(job, frame, _a11) };
                return;
            }
            let mut k: crate::value::Value = if (b == crate::realm::Builtin::ObjectDefineProperties) {
                { let _a12 = ((({ let _a13 = ((crate::value::id(frame.output)) as i64); crate::source_vm::node(&*(job.heap), _a13) }.keys) as i64)).wrapping_add(frame.index); crate::source_vm::property_row(&*(job.heap), _a12) }.key
            } else { frame.output };
            if !(ok) {
                { let _a14 = crate::source_vm::Fault::TypeError; crate::source_vm::named_error(job, _a14, b"cannot redefine property '" as &[u8], k, b"'" as &[u8]) };
                return;
            }
            if (b == crate::realm::Builtin::ObjectDefineProperty) {
                { let _a15 = frame.input; crate::source_vm::finish_native(job, frame, _a15) };
                return;
            }
            job.frames[(at) as usize].index = (job.frames[(at) as usize].index).wrapping_add(1i64);
            define_from(job, at);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
        },
    }
}

