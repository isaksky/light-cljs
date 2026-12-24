// Emitted from crates/big-boy-pants-js/src/property_cache.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct FieldSite {
    pub value: crate::value::Value,
    pub site: u32,
    pub shape: u32,
    pub requested: u32,
    pub aux: u32,
    pub aux2: u32,
    pub mode: u8,
    pub kind: i8,
    pub absent: bool,
}
unsafe impl bbp_rt::Pod for FieldSite {}
impl Default for FieldSite {
    fn default() -> Self {
        Self {
            value: crate::value::js_hole(),
            site: 4294967295u32,
            shape: 0u32,
            requested: 0u32,
            aux: 4294967295u32,
            aux2: 0u32,
            mode: 0u8,
            kind: 0i8,
            absent: false,
        }
    }
}

pub const field_mode__None: u8 = 0u8;
pub const field_mode__OwnShape: u8 = 1u8;
pub const field_mode__OwnDict: u8 = 2u8;
pub const field_mode__ProtoValue: u8 = 3u8;
pub const field_mode__ArrayLength: u8 = 4u8;
pub const field_mode__StringLength: u8 = 5u8;
pub const field_mode__StringProtoValue: u8 = 6u8;
pub const field_mode__PrimProtoValue: u8 = 7u8;
pub const field_mode__Literal: u8 = 8u8;
pub const field_mode__WriteOwn: u8 = 9u8;
pub const field_mode__WriteTransition: u8 = 10u8;
pub const field_sites: i64 = 8192i64;

pub fn read_named(owner: &mut crate::source_vm::Job<'_>, pc: i64, mut receiver: crate::value::Value, mut name: crate::value::Value) -> crate::value::Value {
    
    
    let mut value: crate::value::Value = read_field(owner.heap, pc, receiver, name, false);
    if ((((((crate::value::is_hole(value) && (owner.heap.fault == crate::source_vm::Fault::None)) && (((owner.heap.proto_sites).len() as i64) != 0i64)) && crate::value::is_object(receiver)) && ({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(owner.heap), _a0) }.kind == 24i8)) && (owner.protected_nodes == 0i64)) && !(crate::value::is_object(owner.root_receiver))) {
        return crate::compiler_registry::root_proxy_value(owner, receiver, name);
    }
    return value;
}

pub fn read_field(owner: &mut crate::source_vm::Heap, pc: i64, mut value: crate::value::Value, mut name: crate::value::Value, computed: bool) -> crate::value::Value {
    
    if !(crate::value::is_string(name)) {
        return crate::value::js_hole();
    }
    if ((crate::value::is_object(value) && { let _a0 = ((crate::value::id(value)) as i64); crate::source_vm::lazy_function(&*(owner), _a0) }) && ((crate::source_vm::key_is(owner, name, b"length" as &[u8]) || crate::source_vm::key_is(owner, name, b"name" as &[u8])) || crate::source_vm::key_is(owner, name, b"prototype" as &[u8]))) {
        return crate::value::js_hole();
    }
    if (((owner.field_cache).len() as i64) == 0i64) {
        if !(crate::value::is_object(value)) {
            return crate::value::js_hole();
        }
        let mut scratch: FieldSite = FieldSite { value: crate::value::js_hole(), site: 4294967295u32, shape: 0u32, requested: 0u32, aux: 4294967295u32, aux2: 0u32, mode: 0u8, kind: 0i8, absent: false, };
        return { let _a1 = ((crate::value::id(value)) as i64); resolve_field(owner, &mut scratch, pc, _a1, name) };
    }
    let mut spc: u32 = ((pc) as u32);
    if !(crate::value::is_object(value)) {
        if !(crate::value::is_object(owner.global)) {
            return crate::value::js_hole();
        }
        if crate::value::is_string(value) {
            let mut family: u32 = if computed {
                (1398034944u32 ^ crate::value::sid(name))
            } else { 1398034944u32 };
            let cache_idx = (field_index(pc, family)) as usize;
            let mut cache: FieldSite = owner.field_cache[cache_idx];
            if ((cache.site == spc) && (!(computed) || (cache.requested == crate::value::sid(name)))) {
                if (cache.mode == 5u8) {
                    return if crate::source_vm::charge(owner, 6i64) {
                        crate::value::number(((crate::source_vm::str_len(&*(owner), value)) as f64))
                    } else { crate::value::js_hole() };
                }
                if ((cache.mode == 6u8) && (cache.aux2 == owner.resolution.proto_epoch)) {
                    return cache.value;
                }
            }
            let _res = resolve_primitive_field(owner, &mut cache, pc, value, name, true);
            owner.field_cache[cache_idx] = cache;
            return _res;
        }
        if (crate::value::is_number(value) || crate::value::is_bool(value)) {
            let mut tag: u32 = if crate::value::is_number(value) {
                1u32
            } else { 2u32 };
            let mut family: u32 = if computed {
                ((1347569920u32 | tag) ^ crate::value::sid(name))
            } else { (1347569920u32 | tag) };
            let cache_idx = (field_index(pc, family)) as usize;
            let mut cache: FieldSite = owner.field_cache[cache_idx];
            if (((((cache.site == spc) && (cache.mode == 7u8)) && (cache.shape == tag)) && (cache.aux2 == owner.resolution.proto_epoch)) && (!(computed) || (cache.requested == crate::value::sid(name)))) {
                return cache.value;
            }
            let _res = resolve_primitive_field(owner, &mut cache, pc, value, name, false);
            owner.field_cache[cache_idx] = cache;
            return _res;
        }
        return crate::value::js_hole();
    }
    let mut o: u32 = crate::value::id(value);
    let receiver: crate::source_vm::Node = *(crate::source_vm::node(&*(owner), ((o) as i64)));
    if (receiver.kind == 24i8) {
        return crate::value::js_hole();
    }
    let cache_idx = (field_index(pc, field_family(&receiver, name, computed))) as usize;
    let mut cache: FieldSite = owner.field_cache[cache_idx];
    if (((cache.site == spc) && (cache.kind == receiver.kind)) && (!(computed) || (cache.requested == crate::value::sid(name)))) {
        if ((((cache.mode == 1u8) && !(crate::source_vm::initialized(&receiver))) && (crate::source_vm::shape_id(&receiver) == cache.shape)) && ((receiver.kind != 0i8) || (crate::source_vm::run_count(&receiver) == 0u32))) {
            let mut v: crate::value::Value = { let _a2 = ((cache.aux) as i64); crate::source_vm::shaped_value(&*(owner), &receiver, _a2) };
            return if crate::value::is_accessor(v) {
                crate::value::js_hole()
            } else { v };
        }
        if ((((((cache.mode == 3u8) && !(crate::source_vm::initialized(&receiver))) && (crate::source_vm::shape_id(&receiver) == cache.shape)) && (cache.aux2 == owner.resolution.proto_epoch)) && (cache.aux == crate::source_vm::parent_tag(&*(owner), &receiver))) && ((receiver.kind != 0i8) || (crate::source_vm::run_count(&receiver) == 0u32))) {
            return cache.value;
        }
        if ((((cache.mode == 2u8) && crate::source_vm::initialized(&receiver)) && (cache.aux < crate::source_vm::key_count(&receiver))) && ((receiver.kind != 0i8) || (crate::source_vm::run_count(&receiver) == 0u32))) {
            let mut entry: crate::source_vm::Property = { let _a3 = ((cache.aux) as i64); crate::source_vm::dict_at(&*(owner), ((o) as i64), _a3) };
            if (crate::value::is_string(entry.key) && (crate::value::sid(entry.key) == cache.aux2)) {
                return if crate::value::is_accessor(entry.value) {
                    crate::value::js_hole()
                } else { entry.value };
            }
        }
        if (cache.mode == 4u8) {
            return if crate::source_vm::charge(owner, 6i64) {
                crate::value::number(((receiver.length) as f64))
            } else { crate::value::js_hole() };
        }
    }
    let _res = resolve_field(owner, &mut cache, pc, ((o) as i64), name);
    owner.field_cache[cache_idx] = cache;
    return _res;
}

pub fn resolve_field(h: &mut crate::source_vm::Heap, site: &mut FieldSite, pc: i64, receiver: i64, mut name: crate::value::Value) -> crate::value::Value {
    let mut spc: u32 = ((pc) as u32);
    let rec: crate::source_vm::Node = *(crate::source_vm::node(&*(h), receiver));
    let mut rkind: i8 = rec.kind;
    if (rkind == 0i8) {
        if (crate::source_vm::run_count(&rec) != 0u32) {
            return crate::value::js_hole();
        }
    } else if (rkind == 1i8) {
        if crate::source_vm::key_is(h, name, b"length" as &[u8]) {
            *site = FieldSite { value: crate::value::js_hole(), site: spc, shape: 0u32, requested: crate::value::sid(name), aux: 4294967295u32, aux2: 0u32, mode: 4u8, kind: 1i8, absent: false, };
            return crate::value::number(((rec.length) as f64));
        }
        if (crate::source_vm::initialized(&rec) || (crate::source_vm::index(h, name) >= 0i64)) {
            return crate::value::js_hole();
        }
    } else if (((rkind == 35i8) || (rkind == 36i8)) || (rkind == 37i8)) {
    } else if ((rkind != 2i8) && (rkind != 4i8)) {
        return crate::value::js_hole();
    }
    let mut key: crate::value::Value = crate::source_vm::intern(h, name);
    if (!(crate::value::is_string(key)) || (h.fault != crate::source_vm::Fault::None)) {
        return crate::value::js_hole();
    }
    let mut shape: u32 = crate::source_vm::shape_id(&rec);
    let mut found: crate::source_vm::Own = crate::source_vm::find_own(h, receiver, key);
    if (h.fault != crate::source_vm::Fault::None) {
        return crate::value::js_hole();
    }
    if found.found {
        if crate::value::is_accessor(found.value) {
            return crate::value::js_hole();
        }
        *site = FieldSite { value: crate::value::js_hole(), site: spc, shape: shape, requested: crate::value::sid(name), aux: ((found.index) as u32), aux2: crate::value::sid(key), mode: if crate::source_vm::initialized(&rec) {
            2u8
        } else { 1u8 }, kind: rkind, absent: false, };
        return found.value;
    }
    if crate::source_vm::initialized(&rec) {
        return crate::value::js_hole();
    }
    let mut ptag: u32 = crate::source_vm::parent_tag(&*(h), &rec);
    let mut owner: i64 = receiver;
    let mut watched: bbp_rt::InlineVec<i64, 3> = bbp_rt::InlineVec::new();
    for _ in 0i64..(3i64) {
        let mut next: crate::value::Value = crate::realm::prototype(&*(h), owner);
        if crate::value::is_null(next) {
            if (ptag != crate::value::no_row()) {
                let mut ok: bool = true;
                for &w in (watched)[..].iter() {
                    if !(crate::source_vm::watch_proto(h, w)) {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    *site = FieldSite { value: crate::value::js_undefined(), site: spc, shape: shape, requested: crate::value::sid(name), aux: ptag, aux2: h.resolution.proto_epoch, mode: 3u8, kind: rkind, absent: true, };
                    return crate::value::js_undefined();
                }
            }
            *site = FieldSite { value: crate::value::js_hole(), site: 4294967295u32, shape: 0u32, requested: 0u32, aux: 4294967295u32, aux2: 0u32, mode: 0u8, kind: 0i8, absent: false, };
            return crate::value::js_undefined();
        }
        if !(crate::value::is_object(next)) {
            return crate::value::js_hole();
        }
        owner = ((crate::value::id(next)) as i64);
        let row: crate::source_vm::Node = *(crate::source_vm::node(&*(h), owner));
        if !(plain_proto_node(h, &row, key)) {
            return crate::value::js_hole();
        }
        (watched).push(owner);
        let mut entry: crate::source_vm::Own = crate::source_vm::find_own(h, owner, key);
        if (h.fault != crate::source_vm::Fault::None) {
            return crate::value::js_hole();
        }
        if entry.found {
            if crate::value::is_accessor(entry.value) {
                return crate::value::js_hole();
            }
            if (ptag != crate::value::no_row()) {
                let mut ok: bool = true;
                for &w in (watched)[..].iter() {
                    if !(crate::source_vm::watch_proto(h, w)) {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    *site = FieldSite { value: entry.value, site: spc, shape: shape, requested: crate::value::sid(name), aux: ptag, aux2: h.resolution.proto_epoch, mode: 3u8, kind: rkind, absent: false, };
                    return entry.value;
                }
            }
            *site = FieldSite { value: crate::value::js_hole(), site: 4294967295u32, shape: 0u32, requested: 0u32, aux: 4294967295u32, aux2: 0u32, mode: 0u8, kind: 0i8, absent: false, };
            return entry.value;
        }
    }
    return crate::value::js_hole();
}

#[inline(always)]
pub fn plain_proto_node(h: &mut crate::source_vm::Heap, p: &crate::source_vm::Node, mut name: crate::value::Value) -> bool {
    return ((crate::source_vm::run_count(p) == 0u32) && (((p.kind == 0i8) || (p.kind == 4i8)) || ((p.kind == 1i8) && !(crate::source_vm::key_is(h, name, b"length" as &[u8])))));
}

#[inline(always)]
pub fn field_index(pc: i64, shape: u32) -> i64 {
    let mut mixed: i64 = ((pc).wrapping_mul(1619i64)).wrapping_add((((shape) as i64)).wrapping_mul(997i64));
    return ((mixed ^ (mixed).wrapping_shr((11i64) as u32)) & 8191i64);
}

pub fn resolve_primitive_field(h: &mut crate::source_vm::Heap, site: &mut FieldSite, pc: i64, mut value: crate::value::Value, mut name: crate::value::Value, is_str: bool) -> crate::value::Value {
    let mut spc: u32 = ((pc) as u32);
    if is_str {
        if crate::source_vm::key_is(h, name, b"length" as &[u8]) {
            *site = FieldSite { value: crate::value::js_hole(), site: spc, shape: 0u32, requested: crate::value::sid(name), aux: 4294967295u32, aux2: 0u32, mode: 5u8, kind: 0i8, absent: false, };
            return crate::value::number(((crate::source_vm::str_len(&*(h), value)) as f64));
        }
        if (crate::source_vm::index(h, name) >= 0i64) {
            return crate::value::js_hole();
        }
    }
    let mut key: crate::value::Value = crate::source_vm::intern(h, name);
    if (!(crate::value::is_string(key)) || (h.fault != crate::source_vm::Fault::None)) {
        return crate::value::js_hole();
    }
    let mut owner: u32 = crate::value::id(crate::realm::primitive_prototype(value));
    let mut watched: bbp_rt::InlineVec<i64, 4> = bbp_rt::InlineVec::new();
    for hop in 0i64..(4i64) {
        let row: crate::source_vm::Node = *(crate::source_vm::node(&*(h), ((owner) as i64)));
        if (hop == 0i64) {
            if ((row.kind != 22i8) || (crate::source_vm::run_count(&row) != 0u32)) {
                return crate::value::js_hole();
            }
        } else if !(plain_proto_node(h, &row, key)) {
            return crate::value::js_hole();
        }
        (watched).push(((owner) as i64));
        let mut found: crate::source_vm::Own = crate::source_vm::find_own(h, ((owner) as i64), key);
        if (h.fault != crate::source_vm::Fault::None) {
            return crate::value::js_hole();
        }
        if found.found {
            if crate::value::is_accessor(found.value) {
                return crate::value::js_hole();
            }
            let mut ok: bool = true;
            for &w in (watched)[..].iter() {
                if !(crate::source_vm::watch_proto(h, w)) {
                    ok = false;
                    break;
                }
            }
            if ok {
                let mut tag: u32 = if is_str {
                    0u32
                } else if crate::value::is_number(value) {
                    1u32
                } else { 2u32 };
                *site = FieldSite { value: found.value, site: spc, shape: tag, requested: crate::value::sid(name), aux: 4294967295u32, aux2: h.resolution.proto_epoch, mode: if is_str {
                    6u8
                } else { 7u8 }, kind: 0i8, absent: false, };
            }
            return found.value;
        }
        let mut next: crate::value::Value = crate::realm::prototype(&*(h), ((owner) as i64));
        if crate::value::is_null(next) {
            let mut ok: bool = true;
            for &w in (watched)[..].iter() {
                if !(crate::source_vm::watch_proto(h, w)) {
                    ok = false;
                    break;
                }
            }
            if ok {
                let mut tag: u32 = if is_str {
                    0u32
                } else if crate::value::is_number(value) {
                    1u32
                } else { 2u32 };
                *site = FieldSite { value: crate::value::js_undefined(), site: spc, shape: tag, requested: crate::value::sid(name), aux: 4294967295u32, aux2: h.resolution.proto_epoch, mode: if is_str {
                    6u8
                } else { 7u8 }, kind: 0i8, absent: true, };
            }
            return crate::value::js_undefined();
        }
        if !(crate::value::is_object(next)) {
            return crate::value::js_hole();
        }
        owner = crate::value::id(next);
    }
    return crate::value::js_hole();
}

#[inline(always)]
pub fn field_family(n: &crate::source_vm::Node, mut name: crate::value::Value, computed: bool) -> u32 {
    let mut base: u32 = if (n.kind == 0i8) {
        crate::source_vm::shape_id(n)
    } else { (crate::source_vm::shape_id(n) ^ (((n.kind) as u32)).wrapping_shl((16i64) as u32)) };
    return if computed {
        (base ^ crate::value::sid(name))
    } else { base };
}

pub fn write_field(owner: &mut crate::source_vm::Job<'_>, pc: i64, mut object: crate::value::Value, mut name: crate::value::Value, mut value: crate::value::Value, allowance: i64, ran: &mut i64, used: &mut i64, left: &mut i64) -> bool {
    
    if (((((owner.heap.field_cache).len() as i64) == 0i64) || !(crate::value::is_object(object))) || !(crate::value::is_string(name))) {
        return false;
    }
    
    let mut o: u32 = crate::value::id(object);
    if ((!(crate::source_vm::valid(owner.heap, object)) || !(crate::source_vm::key_valid(owner.heap, name))) || !(crate::source_vm::valid(owner.heap, value))) {
        return false;
    }
    let row: crate::source_vm::Node = *(crate::source_vm::node(&*(owner.heap), ((o) as i64)));
    if ((((row.kind != 0i8) || crate::source_vm::initialized(&row)) || (crate::source_vm::run_count(&row) != 0u32)) || !(crate::source_vm::writable(&*(owner), ((o) as i64)))) {
        return false;
    }
    let mut spc: u32 = ((pc) as u32);
    let site_idx = (field_index(pc, crate::source_vm::shape_id(&row))) as usize;
    let mut site: FieldSite = owner.heap.field_cache[site_idx];
    if ((site.site == spc) && (site.shape == crate::source_vm::shape_id(&row))) {
        if (site.mode == 9u8) {
            let mut cur: crate::value::Value = { let _a0 = ((site.aux) as i64); crate::source_vm::shaped_value(&*(owner.heap), &row, _a0) };
            if (!(crate::value::is_accessor(cur)) && !(crate::realm::is_pending(cur))) {
                { let _a1 = ((site.aux) as i64); crate::source_vm::set_slot_value(owner.heap, ((o) as i64), _a1, value) };
                return true;
            }
        } else if ((((site.mode == 10u8) && !(crate::source_vm::non_extensible(&row))) && (site.aux2 == owner.heap.resolution.proto_epoch)) && (site.requested == crate::source_vm::parent_tag(&*(owner.heap), &row))) {
            let mut written: bool = { let _a2 = ((site.aux) as i64); crate::source_vm::append_field(owner.heap, ((o) as i64), _a2, value) };
            if owner.heap.reclaim {
                *left = (*ran);
            }
            return written;
        }
    }
    crate::source_vm::settle(owner, ran, used);
    let mut written: bool = resolve_write_field(owner.heap, &mut site, pc, ((o) as i64), name, value);
    owner.heap.field_cache[site_idx] = site;
    *left = crate::source_vm::fuel(&*(owner), allowance, (*used));
    return written;
}

pub fn resolve_write_field(h: &mut crate::source_vm::Heap, site: &mut FieldSite, pc: i64, o: i64, mut name: crate::value::Value, mut value: crate::value::Value) -> bool {
    let mut spc: u32 = ((pc) as u32);
    let row: crate::source_vm::Node = *(crate::source_vm::node(&*(h), o));
    let mut key: crate::value::Value = crate::source_vm::intern(h, name);
    if (!(crate::value::is_string(key)) || (h.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    let mut found: crate::source_vm::Own = crate::source_vm::find_own(h, o, key);
    if (h.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if found.found {
        if ((crate::value::is_accessor(found.value) || ((found.attrs & crate::source_vm::attr_writable()) == 0u8)) || crate::realm::is_pending(found.value)) {
            return false;
        }
        let mut before: u32 = crate::source_vm::shape_id(&row);
        { let _a0 = found.index; crate::source_vm::set_slot_value(h, o, _a0, value) };
        if (h.fault == crate::source_vm::Fault::None) {
            *site = FieldSite { value: crate::value::js_hole(), site: spc, shape: before, requested: 0u32, aux: ((found.index) as u32), aux2: 0u32, mode: 9u8, kind: 0i8, absent: false, };
        }
        return true;
    }
    if (((crate::source_vm::non_extensible(&row) || (((crate::source_vm::key_count(&row)) as i64) >= crate::source_vm::shape_limit())) || (crate::source_vm::index(h, key) >= 0i64)) || (h.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    let mut ptag: u32 = crate::source_vm::parent_tag(&*(h), &row);
    if (ptag == crate::value::no_row()) {
        return false;
    }
    let mut owner: i64 = o;
    let mut watched: bbp_rt::InlineVec<i64, 3> = bbp_rt::InlineVec::new();
    let mut reached_null: bool = false;
    for _ in 0i64..(3i64) {
        let mut next: crate::value::Value = crate::realm::prototype(&*(h), owner);
        if crate::value::is_null(next) {
            reached_null = true;
            break;
        }
        if !(crate::value::is_object(next)) {
            return false;
        }
        owner = ((crate::value::id(next)) as i64);
        let p: crate::source_vm::Node = *(crate::source_vm::node(&*(h), owner));
        if !(plain_proto_node(h, &p, key)) {
            return false;
        }
        (watched).push(owner);
        let mut entry: crate::source_vm::Own = crate::source_vm::find_own(h, owner, key);
        if ((h.fault != crate::source_vm::Fault::None) || entry.found) {
            return false;
        }
    }
    if !(reached_null) {
        return false;
    }
    let mut before: u32 = crate::source_vm::shape_id(&row);
    let mut next_shape: i64 = { let _a1 = crate::source_vm::attrs_data(); crate::source_vm::transition(h, ((before) as i64), key, _a1) };
    if ((next_shape < 0i64) || (h.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    if !(crate::source_vm::append_field(h, o, next_shape, value)) {
        return false;
    }
    let mut ok: bool = true;
    for &w in (watched)[..].iter() {
        if !(crate::source_vm::watch_proto(h, w)) {
            ok = false;
            break;
        }
    }
    if ok {
        *site = FieldSite { value: crate::value::js_hole(), site: spc, shape: before, requested: ptag, aux: ((next_shape) as u32), aux2: h.resolution.proto_epoch, mode: 10u8, kind: 0i8, absent: false, };
    }
    return true;
}

pub fn read_global(owner: &mut crate::source_vm::Job<'_>, pc: i64, mut key: crate::value::Value) -> crate::value::Value {
    
    
    if (((((owner.heap.field_cache).len() as i64) == 0i64) || !(crate::value::is_object(owner.heap.global))) || !(crate::value::is_string(key))) {
        return crate::value::js_hole();
    }
    if crate::value::is_object(owner.lexicals) {
        let mut canonical: crate::value::Value = crate::source_vm::intern(owner.heap, key);
        if (((owner.heap.fault != crate::source_vm::Fault::None) || crate::source_vm::lexical_entry(owner, canonical).found) || (owner.heap.fault != crate::source_vm::Fault::None)) {
            return crate::value::js_hole();
        }
    }
    let mut value: crate::value::Value = { let _a0 = owner.heap.global; read_field(owner.heap, pc, _a0, key, false) };
    let hit_idx = (field_index(pc, crate::source_vm::shape_id({ let _a1 = ((crate::value::id(owner.heap.global)) as i64); crate::source_vm::node(&*(owner.heap), _a1) }))) as usize;
    let hit: FieldSite = owner.heap.field_cache[hit_idx];
    return if ((((hit.site) as i64) == pc) && !(hit.absent)) {
        value
    } else { crate::value::js_hole() };
}

pub fn literal_field(job: &mut crate::source_vm::Job<'_>, pc: i64, mut key: crate::value::Value, mut value: crate::value::Value) {
    
    let mut object: crate::value::Value = job.operands[((((job.operands).len() as i64)).wrapping_sub(1i64)) as usize];
    if (((((job.heap.field_cache).len() as i64) == 0i64) || !(crate::value::is_object(object))) || !(crate::value::is_string(key))) {
        crate::source_vm::define_field(job, key, value, 0u8, false);
        return;
    }
    let mut o: u32 = crate::value::id(object);
    let row: crate::source_vm::Node = *(crate::source_vm::node(&*(job.heap), ((o) as i64)));
    if (((((row.kind != 0i8) || crate::source_vm::initialized(&row)) || crate::source_vm::non_extensible(&row)) || (crate::source_vm::run_count(&row) != 0u32)) || !(crate::source_vm::writable(&*(job), ((o) as i64)))) {
        crate::source_vm::define_field(job, key, value, 0u8, false);
        return;
    }
    let mut spc: u32 = ((pc) as u32);
    let mut before: u32 = crate::source_vm::shape_id(&row);
    let site_idx = (field_index(pc, before)) as usize;
    let site: FieldSite = job.heap.field_cache[site_idx];
    if (((site.site == spc) && (site.mode == 8u8)) && (site.shape == before)) {
        { let _a0 = ((site.aux) as i64); crate::source_vm::append_field(job.heap, ((o) as i64), _a0, value) };
        return;
    }
    crate::source_vm::define_field(job, key, value, 0u8, false);
    if ((((job.heap.fault == crate::source_vm::Fault::None) && !(crate::source_vm::initialized(&row))) && (crate::source_vm::shape_id(&row) != before)) && (crate::source_vm::shape_id(&row) != 0u32)) {
        let transition: crate::source_vm::Shape = *({ let _a1 = ((crate::source_vm::shape_id(&row)) as i64); crate::source_vm::shape_row(&*(job.heap), _a1) });
        if (((transition.parent == before) && (transition.attrs == crate::source_vm::attrs_data())) && (crate::source_vm::index(job.heap, key) < 0i64)) {
            job.heap.field_cache[site_idx] = FieldSite { value: crate::value::js_hole(), site: spc, shape: before, requested: 0u32, aux: crate::source_vm::shape_id(&row), aux2: 0u32, mode: 8u8, kind: 0i8, absent: false, };
        }
    }
}

