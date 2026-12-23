import std;
import .source_vm;
import .compiler_intrinsics;
import .realm;
import .proxy;

fn plain(h: source::Heap&, parent: source::Value = source::js_null()) -> source::Value {
    return source::allocate(h, source::Node { kind: node_kind::Object, parent_link: source::compact_link(parent) });
}
fn put(h: source::Heap&, o: source::Value, k: source::Value, v: source::Value) {
    assert(source::define_own(h, o.id(), k, v, source::attrs_data(), half::Complete));
}
fn read_twice(h: source::Heap&, o: source::Value, k: source::Value, want: source::Value, mode: u8) {
    assert(source::data_slot(h, o, k) == want);
    let n .= source::node(h, o.id());
    let tag = source::parent_tag(h, n);
    let site = h.proto_sites[source::proto_index(n.shape_id(), tag, k.sid())];
    assert(site.key == k.sid() && site.shape_meta == source::proto_meta(n.shape_id(), mode, n.kind));
    if mode == proto_mode::Own { assert(site.epoch == h.resolution.cache_epoch); }
    else { assert(site.epoch == h.resolution.proto_epoch && site.aux == tag && site.value == want); }
    let work = h.work;
    assert(source::data_slot(h, o, k) == want && h.work == work && h.fault == source::Fault.None);
}
fn hits(code: source::Code&) {
    var h = source::Heap { code: code, limits: source::Limits { work: 0x7fffffffffffffff, steps: 0x7fffffffffffffff } };
    h.proto_sites.resize(source::proto_sites_len, source::ProtoSite {});
    h.shape_sites_cache.resize(source::shape_sites, source::ShapeSite {});
    h.resolution.watch_words = 1;
    let one = source::number(1); let two = source::number(2);
    let a = plain(h); let b = plain(h); let o = plain(h, a);
    let k = source::key_named(h, "k");
    read_twice(h, o, k, source::js_undefined(), proto_mode::Absent);
    put(h, a, k, one);
    read_twice(h, o, k, one, proto_mode::Inherited);
    // A matching shape, key and epoch still require the same parent.
    let idx = source::proto_index(0, a.id(), k.sid());
    h.proto_sites[idx].aux = b.id();
    h.proto_sites[idx].value = two;
    read_twice(h, o, k, one, proto_mode::Inherited);
    put(h, b, k, two);
    assert(source::set_prototype(h, o.id(), b));
    read_twice(h, o, k, two, proto_mode::Inherited);
    h.resolution.proto_epoch = 4294967295;
    put(h, b, k, one);
    assert(h.resolution.proto_epoch == 1);
    read_twice(h, o, k, one, proto_mode::Inherited);
    put(h, o, k, source::js_undefined());
    read_twice(h, o, k, source::js_undefined(), proto_mode::Own);
    put(h, o, k, two);
    read_twice(h, o, k, two, proto_mode::Own);
    let keys = [k, source::key_named(h, "b"), source::key_named(h, "c"), source::key_named(h, "d"), source::key_named(h, "e")];
    for i in 1..keys.len { put(h, o, keys[i], source::number(i)); }
    for i in 1..keys.len { read_twice(h, o, keys[i], source::number(i), proto_mode::Own); }
    let shape = source::node(h, o.id()).shape_id();
    read_twice(h, o, k, two, proto_mode::Own);
    // A stale own position must miss even if the key and shape match.
    let own = source::proto_index(shape, b.id(), k.sid());
    h.proto_sites[own].aux = 1;
    h.proto_sites[own].epoch = 0;
    read_twice(h, o, k, two, proto_mode::Own);
    let getter = source::allocate(h, source::Node { kind: node_kind::Builtin });
    let accessor = source::accessor_value(source::add_accessor(h, source::Pair { get: getter }));
    put(h, o, k, accessor);
    assert(source::node(h, o.id()).shape_id() == shape && source::data_slot(h, o, k).is_hole());
    assert(source::delete_own(h, o.id(), k) && source::node(h, o.id()).initialized());
    assert(source::data_slot(h, o, k) == one);
    assert(source::data_slot(h, o, one).is_hole() && source::data_slot(h, one, k).is_hole());
    let wrapper = source::allocate(h, source::Node { kind: node_kind::Wrapper });
    let wrap = source::proto_index(0, source::parent_tag(h, source::node(h, wrapper.id())), k.sid());
    h.proto_sites[wrap] = source::ProtoSite { value: source::js_undefined(), epoch: h.resolution.proto_epoch,
        shape_meta: source::proto_meta(0, proto_mode::Absent, node_kind::Wrapper), key: k.sid(),
        aux: source::parent_tag(h, source::node(h, wrapper.id())) };
    assert(source::data_slot(h, wrapper, k).is_hole());
    let proxy = source::allocate(h, source::Node { kind: node_kind::Proxy, value: a, namespace_value: b });
    assert(source::data_slot(h, plain(h, proxy), k).is_hole());
    assert(h.fault == source::Fault.None);
    // Pending faults bypass both lookup and publication.
    let empty = plain(h);
    read_twice(h, empty, k, source::js_undefined(), proto_mode::Absent);
    let miss = source::proto_index(0, source::parent_tag(h, source::node(h, empty.id())), k.sid());
    h.proto_sites[miss].value = one;
    h.fault = source::Fault.WorkLimit;
    assert(source::data_slot(h, empty, k).is_undefined());
    assert(h.fault == source::Fault.WorkLimit && h.proto_sites[miss].value == one);
    print("slot work=", h.work);
}
fn metered(code: source::Code&, budget: i64) {
    var h = source::Heap { code: code };
    let p = plain(h); let o = plain(h, p);
    let one = source::number(1); let k = source::key_named(h, "k");
    put(h, p, k, one); put(h, o, source::key_named(h, "x"), one);
    let start = h.work;
    h.limits.work = start + budget;
    let got = source::data_slot(h, o, k);
    assert(h.work == start + min(2, budget));
    if budget < 2 { assert(h.fault == source::Fault.WorkLimit); }
    else { assert(got == one && h.fault == source::Fault.None); }
}
fn main() {
    var code = source::Code {};
    hits(code);
    for i in 4 { metered(code, i); }
    print("slot cuts passed");
}
