import std;
import .source_vm;
import .realm;
import .compiler_registry;

namespace source;

// A realm-local direct-mapped cache for ordinary data property loads. Retain
// own positions (never own values) and prototype-watched inherited/absent
// resolutions guarded by heap.resolution.proto_epoch. Dictionary entries can move even
// without a change in size, so recheck their keys as well. No accessor, proxy
// or exotic lookup is cached.
let field_mode::None: u8 = 0;
let field_mode::OwnShape: u8 = 1;
let field_mode::OwnDict: u8 = 2;
let field_mode::ProtoValue: u8 = 3;
let field_mode::ArrayLength: u8 = 4;
let field_mode::StringLength: u8 = 5;
let field_mode::StringProtoValue: u8 = 6;
let field_mode::PrimProtoValue: u8 = 7;
let field_mode::Literal: u8 = 8;
let field_mode::WriteOwn: u8 = 9;
let field_mode::WriteTransition: u8 = 10;

// Direct-mapped cache entry. Charge the actual packed stride in retained().
// aux holds a slot, parent tag or next shape. aux2 guards a dictionary
// key or prototype epoch. requested is the computed key or transition parent.
struct FieldSite {
    value:     Value = js_hole(),
    site:      u32   = 4294967295,
    shape:     u32   = 0,
    requested: u32   = 0,
    aux:       u32   = 4294967295,
    aux2:      u32   = 0,
    mode:      u8    = 0,
    kind:      i8    = 0,
    absent:    bool  = false,
}
let field_sites = 8192;

// Distant instructions can share their low bits. A single JS site may also
// alternate between an internal node and a leaf. Use both the source PC and
// the receiver shape/kind to place entries, and always compare both on a hit.
inline fn field_index(pc: i64, shape: u32) -> i64 {
    let mixed = pc * 1619 + (shape as i64) * 997;
    return (mixed ^ (mixed >> 11)) & (field_sites - 1);
}
inline fn field_family(n: const Node&, name: Value, computed: bool) -> u32 {
    let base = if n.kind == node_kind::Object { n.shape_id() } else { n.shape_id() ^ ((n.kind as u32) << 16) };
    return if computed { base ^ name.sid() } else { base };
}

// Shapes do not distinguish an empty array from an ordinary object.
// Even without an element run, its virtual length shadows deeper properties.
inline fn plain_proto_node(h: Heap&, p: const Node&, name: Value) -> bool {
    return p.run_count() == 0 && (p.kind == node_kind::Object || p.kind == node_kind::Builtin ||
        p.kind == node_kind::Array && !key_is(h, name, "length"));
}

fn resolve_primitive_field(h: Heap&, site: FieldSite&, pc: i64, value: Value, name: Value, is_str: bool) -> Value {
    let spc = pc as u32;
    if is_str {
        if key_is(h, name, "length") {
            site = FieldSite { site: spc, requested: name.sid(), mode: field_mode::StringLength };
            return number(str_len(h, value));
        }
        if index(h, name) >= 0 { return js_hole(); }
    }
    let key = intern(h, name);
    if !key.is_string() || h.fault != Fault.None { return js_hole(); }
    var owner = primitive_prototype(value).id();
    var watched: i64[..4] = [];
    for hop in 4 {
        let row .= node(h, owner);
        if hop == 0 {
            if row.kind != node_kind::Wrapper || row.run_count() != 0 { return js_hole(); }
        } else if !plain_proto_node(h, row, key) { return js_hole(); }
        watched.push(owner);
        let found = find_own(h, owner, key);
        if h.fault != Fault.None { return js_hole(); }
        if found.found {
            if found.value.is_accessor() { return js_hole(); }
            var ok = true;
            for w in watched { if !watch_proto(h, w) { ok = false; break; } }
            if ok {
                let tag: u32 = if is_str { 0 } else if value.is_number() { 1 } else { 2 };
                site = FieldSite { value: found.value, site: spc, shape: tag, requested: name.sid(),
                    aux2: h.resolution.proto_epoch, mode: if is_str { field_mode::StringProtoValue } else { field_mode::PrimProtoValue } };
            }
            return found.value;
        }
        let next = prototype(h, owner);
        if next.is_null() {
            var ok = true;
            for w in watched { if !watch_proto(h, w) { ok = false; break; } }
            if ok {
                let tag: u32 = if is_str { 0 } else if value.is_number() { 1 } else { 2 };
                site = FieldSite { value: js_undefined(), site: spc, shape: tag, requested: name.sid(),
                    aux2: h.resolution.proto_epoch, mode: if is_str { field_mode::StringProtoValue } else { field_mode::PrimProtoValue }, absent: true };
            }
            return js_undefined();
        }
        if !next.is_object() { return js_hole(); }
        owner = next.id();
    }
    return js_hole();
}

fn resolve_field(h: Heap&, site: FieldSite&, pc: i64, receiver: i64, name: Value) -> Value {
    let spc = pc as u32;
    let rec .= node(h, receiver);
    let rkind = rec.kind;
    if rkind == node_kind::Object {
        if rec.run_count() != 0 { return js_hole(); }
    } else if rkind == node_kind::Array {
        if key_is(h, name, "length") {
            site = FieldSite { site: spc, requested: name.sid(), mode: field_mode::ArrayLength, kind: node_kind::Array };
            return number(rec.length);
        }
        if rec.initialized() || index(h, name) >= 0 { return js_hole(); }
    } else if rkind == node_kind::Collection || rkind == node_kind::Date || rkind == node_kind::ArrayBuffer {
        // own_entry uses ordinary shape/dictionary lookup for every key.
    } else if rkind != node_kind::Closure && rkind != node_kind::Builtin { return js_hole(); }
    let key = intern(h, name);
    if !key.is_string() || h.fault != Fault.None { return js_hole(); }
    let shape = rec.shape_id();
    let found = find_own(h, receiver, key);
    if h.fault != Fault.None { return js_hole(); }
    if found.found {
        if found.value.is_accessor() { return js_hole(); }
        site = FieldSite { site: spc, shape: shape, requested: name.sid(), aux: found.index as u32,
            aux2: key.sid(), mode: if rec.initialized() { field_mode::OwnDict } else { field_mode::OwnShape }, kind: rkind };
        return found.value;
    }
    // An absent key on a dictionary cannot be guarded by a shape.
    if rec.initialized() { return js_hole(); }
    let ptag = parent_tag(h, rec);
    var owner = receiver;
    var watched: i64[..3] = [];
    for _ in 3 {
        let next = prototype(h, owner);
        if next.is_null() {
            if ptag != no_row() {
                var ok = true;
                for w in watched { if !watch_proto(h, w) { ok = false; break; } }
                if ok {
                    site = FieldSite { value: js_undefined(), site: spc, shape: shape, requested: name.sid(),
                        aux: ptag, aux2: h.resolution.proto_epoch, mode: field_mode::ProtoValue, kind: rkind, absent: true };
                    return js_undefined();
                }
            }
            site = FieldSite {};
            return js_undefined();
        }
        if !next.is_object() { return js_hole(); }
        owner = next.id();
        let row .= node(h, owner);
        if !plain_proto_node(h, row, key) { return js_hole(); }
        watched.push(owner);
        let entry = find_own(h, owner, key);
        if h.fault != Fault.None { return js_hole(); }
        if entry.found {
            if entry.value.is_accessor() { return js_hole(); }
            if ptag != no_row() {
                var ok = true;
                for w in watched { if !watch_proto(h, w) { ok = false; break; } }
                if ok {
                    site = FieldSite { value: entry.value, site: spc, shape: shape, requested: name.sid(),
                        aux: ptag, aux2: h.resolution.proto_epoch, mode: field_mode::ProtoValue, kind: rkind };
                    return entry.value;
                }
            }
            site = FieldSite {};
            return entry.value;
        }
    }
    return js_hole();
}

fn read_field(owner: Heap&, pc: i64, value: Value, name: Value, computed: bool = false) -> Value {
    let h .= owner_ref(owner);
    if !name.is_string() { return js_hole(); }
    // The numeric recorder and native calls account for the lazy key
    // probes on every access, including a warm Function.prototype.call.
    if value.is_object() && lazy_function(h, value.id()) &&
        (key_is(h, name, "length") || key_is(h, name, "name") || key_is(h, name, "prototype")) { return js_hole(); }
    if h.field_cache.len == 0 {
        // Keep the same charged resolver for metered calls without retaining a site.
        if !value.is_object() { return js_hole(); }
        var scratch = FieldSite {};
        return resolve_field(h, scratch, pc, value.id(), name);
    }
    let spc = pc as u32;
    if !value.is_object() {
        if !h.global.is_object() { return js_hole(); }
        if value.is_string() {
            let family: u32 = if computed { 0x53545200 ^ name.sid() } else { 0x53545200 };
            let cache .= h.field_cache[field_index(pc, family)];
            if cache.site == spc && (!computed || cache.requested == name.sid()) {
                if cache.mode == field_mode::StringLength { return if charge(h, 6) { number(str_len(h, value)) } else { js_hole() }; }
                if cache.mode == field_mode::StringProtoValue && cache.aux2 == h.resolution.proto_epoch { return cache.value; }
            }
            return resolve_primitive_field(h, cache, pc, value, name, true);
        }
        if value.is_number() || value.is_bool() {
            let tag:    u32 = if value.is_number() { 1 } else { 2 };
            let family: u32 = if computed { (0x50524900 | tag) ^ name.sid() } else { 0x50524900 | tag };
            let cache .= h.field_cache[field_index(pc, family)];
            if cache.site == spc && cache.mode == field_mode::PrimProtoValue && cache.shape == tag &&
                cache.aux2 == h.resolution.proto_epoch && (!computed || cache.requested == name.sid()) {
                return cache.value;
            }
            return resolve_primitive_field(h, cache, pc, value, name, false);
        }
        return js_hole();
    }
    let o = value.id();
    let receiver .= node(h, o);
    if receiver.kind == node_kind::Proxy { return js_hole(); }
    let cache .= h.field_cache[field_index(pc, field_family(receiver, name, computed))];
    if cache.site == spc && cache.kind == receiver.kind && (!computed || cache.requested == name.sid()) {
        if cache.mode == field_mode::OwnShape && !receiver.initialized() && receiver.shape_id() == cache.shape &&
            (receiver.kind != node_kind::Object || receiver.run_count() == 0) {
            let v = shaped_value(h, receiver, cache.aux);
            return if v.is_accessor() { js_hole() } else { v };
        }
        if cache.mode == field_mode::ProtoValue && !receiver.initialized() && receiver.shape_id() == cache.shape &&
            cache.aux2 == h.resolution.proto_epoch && cache.aux == parent_tag(h, receiver) &&
            (receiver.kind != node_kind::Object || receiver.run_count() == 0) {
            return cache.value;
        }
        if cache.mode == field_mode::OwnDict && receiver.initialized() && cache.aux < receiver.key_count() &&
            (receiver.kind != node_kind::Object || receiver.run_count() == 0) {
            let entry = dict_at(h, o, cache.aux);
            if entry.key.is_string() && entry.key.sid() == cache.aux2 {
                return if entry.value.is_accessor() { js_hole() } else { entry.value };
            }
        }
        if cache.mode == field_mode::ArrayLength {
            // Match key_is(length) on the cold path and in native plans.
            return if charge(h, 6) { number(receiver.length) } else { js_hole() };
        }
    }
    return resolve_field(h, cache, pc, o, name);
}

fn read_named(owner: Job&, pc: i64, receiver: Value, name: Value) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    let value = read_field(h, pc, receiver, name);
    if value.is_hole() && h.fault == Fault.None && h.proto_sites.len != 0 && receiver.is_object() &&
        node(h, receiver.id()).kind == node_kind::Proxy && job.protected_nodes == 0 && !job.root_receiver.is_object() {
        return root_proxy_value(job, receiver, name);
    }
    return value;
}

// The global object can be shared by jobs with different lexical records.
// Reuse the record-aware miss cache before consulting the global field.
fn read_global(owner: Job&, pc: i64, key: Value) -> Value {
    let job .= owner_ref(owner);
    let h .= job.heap;
    if h.field_cache.len == 0 || !h.global.is_object() || !key.is_string() { return js_hole(); }
    if job.lexicals.is_object() {
        let canonical = intern(h, key);
        if h.fault != Fault.None || lexical_entry(job, canonical).found || h.fault != Fault.None { return js_hole(); }
    }
    let value = read_field(h, pc, h.global, key);
    let hit .= h.field_cache[field_index(pc, node(h, h.global.id()).shape_id())];
    return if hit.site == pc && !hit.absent { value } else { js_hole() };
}

// DefineField on an ordinary literal has no inherited setter lookup.
// Remember a successfully observed single transition at the bytecode site.
// No receiver identity survives the instruction. The same source shape
// and ordinary extensible receiver must be present on the next hit.
fn literal_field(job: Job&, pc: i64, key: Value, value: Value) {
    let h .= job.heap; let object = job.operands[job.operands.len - 1];
    if h.field_cache.len == 0 || !object.is_object() || !key.is_string() { define_field(job, key, value, 0); return; }
    let o = object.id(); let row .= node(h, o);
    if row.kind != node_kind::Object || row.initialized() || row.non_extensible() || row.run_count() != 0 ||
        !writable(job, o) { define_field(job, key, value, 0); return; }
    let spc = pc as u32;
    let before = row.shape_id();
    let site .= h.field_cache[field_index(pc, before)];
    if site.site == spc && site.mode == field_mode::Literal && site.shape == before {
        append_field(h, o, site.aux, value);
        return;
    }
    define_field(job, key, value, 0);
    if h.fault == Fault.None && !row.initialized() && row.shape_id() != before && row.shape_id() != 0 {
        let transition .= shape_row(h, row.shape_id());
        if transition.parent == before && transition.attrs == attrs_data() && index(h, key) < 0 {
            site = FieldSite { site: spc, shape: before, aux: row.shape_id(), mode: field_mode::Literal };
        }
    }
}

fn resolve_write_field(h: Heap&, site: FieldSite&, pc: i64, o: i64, name: Value, value: Value) -> bool {
    let spc = pc as u32;
    let row .= node(h, o);
    let key = intern(h, name);
    if !key.is_string() || h.fault != Fault.None { return false; }
    let found = find_own(h, o, key);
    if h.fault != Fault.None { return false; }
    if found.found {
        if found.value.is_accessor() || (found.attrs & attr_writable()) == 0 || is_pending(found.value) { return false; }
        let before = row.shape_id();
        set_slot_value(h, o, found.index, value);
        if h.fault == Fault.None {
            site = FieldSite { site: spc, shape: before, aux: found.index as u32, mode: field_mode::WriteOwn, kind: node_kind::Object };
        }
        return true;
    }
    if row.non_extensible() || row.key_count() >= shape_limit() || index(h, key) >= 0 || h.fault != Fault.None { return false; }
    let ptag = parent_tag(h, row);
    if ptag == no_row() { return false; }
    var owner = o;
    var watched: i64[..3] = [];
    var reached_null = false;
    for _ in 3 {
        let next = prototype(h, owner);
        if next.is_null() { reached_null = true; break; }
        if !next.is_object() { return false; }
        owner = next.id();
        let p .= node(h, owner);
        if !plain_proto_node(h, p, key) { return false; }
        watched.push(owner);
        let entry = find_own(h, owner, key);
        if h.fault != Fault.None || entry.found { return false; }
    }
    if !reached_null { return false; }
    let before = row.shape_id();
    let next_shape = transition(h, before, key, attrs_data());
    if next_shape < 0 || h.fault != Fault.None { return false; }
    if !append_field(h, o, next_shape, value) { return false; }
    var ok = true;
    for w in watched { if !watch_proto(h, w) { ok = false; break; } }
    if ok {
        site = FieldSite { site: spc, shape: before, requested: ptag, aux: next_shape as u32,
            aux2: h.resolution.proto_epoch, mode: field_mode::WriteTransition, kind: node_kind::Object };
    }
    return true;
}

fn write_field(owner: Job&, pc: i64, object: Value, name: Value, value: Value, allowance: i64, ran: i64&, used: i64&, left: i64&) -> bool {
    let job .= owner_ref(owner);
    if job.heap.field_cache.len == 0 || !object.is_object() || !name.is_string() { return false; }
    let h .= job.heap; let o = object.id();
    if !valid(h, object) || !key_valid(h, name) || !valid(h, value) { return false; }
    let row .= node(h, o);
    if row.kind != node_kind::Object || row.initialized() || row.run_count() != 0 || !writable(job, o) { return false; }
    let spc = pc as u32;
    let site .= h.field_cache[field_index(pc, row.shape_id())];
    if site.site == spc && site.shape == row.shape_id() {
        if site.mode == field_mode::WriteOwn {
            let cur = shaped_value(h, row, site.aux);
            if !cur.is_accessor() && !is_pending(cur) {
                set_slot_value(h, o, site.aux, value);
                return true;
            }
        } else if site.mode == field_mode::WriteTransition && !row.non_extensible() &&
            site.aux2 == h.resolution.proto_epoch && site.requested == parent_tag(h, row) {
            let written = append_field(h, o, site.aux, value);
            // A cached transition can still grow the overflow slots.
            if h.reclaim { left = ran; }
            return written;
        }
    }
    // Only a miss can charge for lookup. Pay through the store before
    // resolving it, then account for both lookup work and allocation.
    settle(job, ran, used);
    let written = resolve_write_field(h, site, pc, o, name, value);
    left = fuel(job, allowance, used);
    return written;
}
