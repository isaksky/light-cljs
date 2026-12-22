import std;
import .source_vm;
import .realm;

namespace source;

// A realm-local direct-mapped cache for ordinary data property loads. Retain
// the position, never the value or the receiver. A read rechecks the shape
// of the receiver, the actual prototype (if followed), and the descriptor
// itself. Dictionary entries can move even without a change in size, so
// recheck their keys as well. No accessor, proxy or exotic lookup is cached.
struct FieldSite {
    site:       i64  = -1, shape: u32 = 0, requested: u32 = 0, inherited: bool = false,
    dictionary: bool = false, owner_shape: u32 = 0, slot: u32 = 0,
    key:        u32  = 0, absent: bool = false, lexical_count: u32 = 0,
}
let field_sites = 8192;

// Distant instructions can share their low bits. A single JS site may also
// alternate between an internal node and a leaf. Use both the source PC and
// the receiver shape to place entries, and always compare both on a hit.
inline fn field_index(pc: i64, shape: u32) -> i64 {
    let mixed = pc * 1619 + (shape as i64) * 997;
    return (mixed ^ (mixed >> 11)) & (field_sites - 1);
}

fn ensure_field_sites(h: Heap&, sites: FieldSite[>..]&) {
    sites.resize(field_sites, FieldSite {});
    h.field_cache_bytes = bytes_of(sites).len;
}

// Shapes do not distinguish an empty array from an ordinary object.
// Even without an element run, its virtual length shadows deeper properties.
inline fn plain_proto_node(h: Heap&, p: const Node&, name: Value) -> bool {
    return p.count == 0 && (p.kind == node_kind::Object || p.kind == node_kind::Builtin ||
        p.kind == node_kind::Array && !key_is(h, name, "length"));
}

fn resolve_field(h: Heap&, site: FieldSite&, pc: i64, receiver: i64, name: Value) -> Value {
    let key = intern(h, name);
    if !key.is_string() || h.fault != Fault.None { return js_hole(); }
    let shape = node(h, receiver).shape;
    var owner = receiver;
    var found = find_own(h, owner, key);
    if !found.found {
        // An absent key on a dictionary cannot be guarded by a shape.
        if node(h, receiver).initialized { return js_hole(); }
        let parent = prototype(h, receiver);
        if parent.is_null() { site = FieldSite {}; return js_undefined(); }
        if !parent.is_object() { return js_hole(); }
        owner = parent.id();
        let p .= node(h, owner);
        if !plain_proto_node(h, p, key) { return js_hole(); }
        found = find_own(h, owner, key);
        if !found.found {
            // Absence is stable only up to a checked end of the chain.
            // A shape excludes insertions. A dictionary does not.
            if p.initialized { return js_hole(); }
            if !p.proto().is_null() {
                // A deeper lookup can still use the shape table. Walk the
                // live edges each time instead of caching the whole chain.
                // Invalidate any old hit so read_global takes its fallback.
                site = FieldSite {};
                for _ in 2 {
                    let next = prototype(h, owner);
                    if !next.is_object() { return js_hole(); }
                    owner = next.id();
                    let row .= node(h, owner);
                    if !plain_proto_node(h, row, key) { return js_hole(); }
                    let entry = find_own(h, owner, key);
                    if entry.found { return if entry.value.is_accessor() { js_hole() } else { entry.value }; }
                    if row.proto().is_null() { return js_undefined(); }
                }
                return js_hole();
            }
            if p.kind != node_kind::Object { return js_hole(); }
            site = FieldSite { site: pc, shape: shape, requested: name.sid(), inherited: true, owner_shape: p.shape, absent: true };
            return js_undefined();
        }
    }
    if found.value.is_accessor() { return js_hole(); }
    site = FieldSite { site: pc, shape: shape, requested: name.sid(), inherited: owner != receiver,
        dictionary: node(h, owner).initialized, owner_shape: node(h, owner).shape,
        slot: found.index as u32, key: key.sid() };
    return found.value;
}

inline fn read_field(h: Heap&, sites: FieldSite[>..]&, pc: i64, value: Value, name: Value, computed: bool = false) -> Value {
    if !name.is_string() { return js_hole(); }
    // Numeric and boolean primitives have no virtual own properties.
    // An accessor miss still uses the original primitive as its receiver.
    var target = value;
    if (value.is_number() || value.is_bool()) && h.global.is_object() { target = primitive_prototype(value); }
    if !target.is_object() { return js_hole(); }
    let o = target.id();
    let receiver .= node(h, o);
    if receiver.kind == node_kind::Object {
        if receiver.count != 0 { return js_hole(); }
    } else if receiver.kind == node_kind::Array {
        if key_is(h, name, "length") { return number(receiver.length); }
        // The array's element run is independent of its method slots.
        // Keep numbered keys and the exotic length property on their own paths.
        if receiver.initialized || index(h, name) >= 0 { return js_hole(); }
    } else if receiver.kind == node_kind::Collection || receiver.kind == node_kind::Date ||
        receiver.kind == node_kind::ArrayBuffer {
        // own_entry uses ordinary shape/dictionary lookup for every key.
        // A collection's count is the backing store, never index properties.
    } else if receiver.kind == node_kind::Closure || receiver.kind == node_kind::Builtin {
        // A lazy closure supplies these from its code, without shape slots.
        // Builtins always store their names and methods as ordinary fields.
        if lazy_function(h, o) && (key_is(h, name, "length") || key_is(h, name, "name") || key_is(h, name, "prototype")) { return js_hole(); }
    } else if target == value || receiver.count != 0 { return js_hole(); }
    if sites.len == 0 { ensure_field_sites(h, sites); }
    // A computed read may see a different key at the very same PC.
    // The input string is immutable and sites are discarded before GC.
    let family = if computed { receiver.shape ^ name.sid() } else { receiver.shape };
    let cache .= sites[field_index(pc, family)];
    if cache.site == pc && cache.shape == receiver.shape && (!computed || cache.requested == name.sid()) {
        if !cache.inherited && !cache.dictionary && !receiver.initialized {
            let v = shaped_value(h, receiver, cache.slot);
            return if v.is_accessor() { js_hole() } else { v };
        }
        var owner = o;
        if cache.inherited {
            if receiver.initialized { return resolve_field(h, cache, pc, o, name); }
            let p = prototype(h, o);
            if !p.is_object() { return js_hole(); }
            owner = p.id();
            let parent .= node(h, owner);
            if !plain_proto_node(h, parent, name) { return js_hole(); }
            if cache.absent {
                if parent.kind == node_kind::Object && !parent.initialized && parent.proto().is_null() &&
                    parent.shape == cache.owner_shape { return js_undefined(); }
                return resolve_field(h, cache, pc, o, name);
            }
        }
        let row .= node(h, owner);
        var v = js_hole();
        if !cache.dictionary && !row.initialized && row.shape == cache.owner_shape {
            v = shaped_value(h, row, cache.slot);
        } else if cache.dictionary && row.initialized && cache.slot < row.key_count {
            let entry = dict_at(h, owner, cache.slot);
            if entry.key.is_string() && entry.key.sid() == cache.key { v = entry.value; }
        }
        if !v.is_hole() { return if v.is_accessor() { js_hole() } else { v }; }
    }
    return resolve_field(h, cache, pc, o, name);
}

// A global read also depends on the absence of an intervening lexical
// declaration. The private lexical dictionary only grows, by one entry
// per declaration (declare_lexical). Assignment updates the binding cell.
// The public global object's entries can move, so recheck the actual key.
inline fn read_global(job: Job&, sites: FieldSite[>..]&, pc: i64, key: Value) -> Value {
    let h .= job.heap;
    if !h.global.is_object() || !key.is_string() { return js_hole(); }
    let count = if job.lexicals.is_object() { node(h, job.lexicals.id()).key_count } else { 0 as u32 };
    if sites.len == 0 { ensure_field_sites(h, sites); }
    let index = field_index(pc, node(h, h.global.id()).shape);
    let site .= sites[index];
    if count != 0 && (site.site != pc || site.lexical_count != count) {
        let canonical = intern(h, key);
        if h.fault != Fault.None || find_own(h, job.lexicals.id(), canonical).found || h.fault != Fault.None { return js_hole(); }
    }
    let value = read_field(h, sites, pc, h.global, key);
    let hit .= sites[index];
    if hit.site != pc || hit.absent { return js_hole(); }
    hit.lexical_count = count;
    return value;
}

// DefineField on an ordinary literal has no inherited setter lookup.
// Remember a successfully observed single transition at the bytecode site.
// No receiver identity survives the instruction. The same source shape
// and ordinary extensible receiver must be present on the next hit.
fn literal_field(job: Job&, sites: FieldSite[>..]&, pc: i64, key: Value, value: Value) {
    let h .= job.heap; let object = job.operands[job.operands.len - 1];
    if !object.is_object() || !key.is_string() { define_field(job, key, value, 0); return; }
    let o = object.id(); let row .= node(h, o);
    if row.kind != node_kind::Object || row.initialized || row.non_extensible || row.count != 0 ||
        !writable(job, o) { define_field(job, key, value, 0); return; }
    if sites.len == 0 { ensure_field_sites(h, sites); }
    let before = row.shape;
    let site .= sites[field_index(pc, before)];
    if site.site == pc && site.shape == before {
        append_field(h, o, site.owner_shape, value);
        return;
    }
    define_field(job, key, value, 0);
    if h.fault == Fault.None && !row.initialized && row.shape != before && row.shape != 0 {
        let transition .= shape_row(h, row.shape);
        if transition.parent == before && transition.attrs == attrs_data() && index(h, key) < 0 {
            site = FieldSite { site: pc, shape: before, owner_shape: row.shape };
        }
    }
}
