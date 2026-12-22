import std;
import math;
import .source_vm;
import .compiler_intrinsics;
import .realm;

namespace source;

struct ValuePathKeys {
    meta_slot: Value = Value.Empty, extension: Value = Value.Empty, meta_key: Value = Value.Empty,
    watches:   Value = Value.Empty, method_name: Value = Value.Empty,
}
fn valuepath_keys(h: Heap&, t: Value) -> ValuePathKeys {
    return ValuePathKeys {
        meta_slot:   binding(h, t, "metaSlot"), extension: binding(h, t, "metaExtension"),
        meta_key:    binding(h, t, "metaKey"), watches: key_named(h, "watches"),
        method_name: key_named(h, "cljs$core$IMeta$_meta$arity$1$LKEY"),
    };
}

// The service's metaSlot is the same closure for all collection classes.
// Keep the live extension switch, demand and .call reads. In particular,
// a missing field, an explicit undefined, and an extension that returns
// undefined are different cases in preservedMeta.
fn collection_meta(job: Job&, op: Intrinsic, v: Value) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let p .= k.paths;
    if !v.is_object() || node(h, v.id()).kind != node_kind::Object { return Value.Empty; }
    if op != Intrinsic.MetaSlot {
        if op != Intrinsic.MetaOf && data_slot(h, k.slot_first, k.on) != boolean(false) { return Value.Empty; }
        if !p.meta_slot.is_object() || data_slot(h, k.sequences.hooks, k.sequences.program_method) != k.sequences.extended ||
           known_method(job, Intrinsic.Extended, [v, p.meta_key, number(1)]) != p.meta_slot ||
           !builtin_slot(h, data_slot(h, p.meta_slot, k.call_key), Builtin.FunctionPrototypeCall) { return Value.Empty; }
    }
    let extensions = data_slot(h, p.extension, k.on);
    if !extensions.is_bool() { return Value.Empty; }
    if extensions.flag() && (lexical_entry(job, k.descriptors.object_ctor).found ||
        !builtin_slot(h, data_slot(h, h.global, k.descriptors.object_ctor), Builtin.Object) ||
        !data_slot(h, object(object_prototype_row()), p.method_name).is_undefined()) { return Value.Empty; }
    let m = data_slot(h, v, k.meta);
    if m.is_undefined() && extensions.flag() && !absent_or_null(h, v, k.meta) { return Value.Empty; }
    return if m.is_undefined() { Value.Null } else { m };
}

// Reset with neither validation nor watches has one effect, a write to
// the original atom's data field. An accessor, frozen field or watch list
// must go through the JS path in its original order.
fn simple_reset(job: Job&, args: const Value[:]) -> Value {
    if args.len != 3 || args[2] != boolean(false) { return Value.Empty; }
    let h .= job.heap; let k .= h.intrinsic_keys; let v = args[0];
    if !v.is_object() || node(h, v.id()).kind != node_kind::Object || !writable(job, v.id()) { return Value.Empty; }
    let state = find_own(h, v.id(), k.cells.atom_state);
    if !state.found || state.value.is_accessor() || (state.attrs & attr_writable()) == 0 ||
       !data_slot(h, v, k.atoms.validator).is_null() || !data_slot(h, v, k.paths.watches).is_null() || h.fault != Fault.None { return Value.Empty; }
    write_own(h, v.id(), state.index, args[1]);
    return args[1];
}

// A realized sequence never invokes the thunk. lazyRealized additionally
// peels and rewrites nested wrappers, so leave that case in JavaScript.
fn forced_value(h: Heap&, op: Intrinsic, v: Value) -> Value {
    let k .= h.intrinsic_keys;
    if !data_slot(h, v, k.cells.lazy_fn).is_null() { return Value.Empty; }
    let x = data_slot(h, v, k.cells.sequence);
    if op == Intrinsic.LazyStep || x.is_null() || x.is_undefined() { return x; }
    let kind = data_slot(h, x, k.kind);
    return if kind.is_hole() || kind == number(runtime_class::Lazy) { Value.Empty } else { x };
}

// vectorNth uses a range check followed by a bitwise index. A fractional
// in-range Number still selects its truncated offset. Only read present
// elements, including at intermediate trie levels.
fn indexed_vector(h: Heap&, v: Value, index: Value) -> Value {
    if !index.is_number() || !(index.num() >= 0) { return Value.Empty; }
    let k .= h.intrinsic_keys;
    let n = number_index(data_slot(h, v, k.count));
    if n <= 0 || n > 2147483647 || index.num() >= n { return Value.Empty; }
    let i = trunc(index.num()) as i64;
    var a = data_slot(h, v, k.descriptors.tail);
    if !a.is_object() { return Value.Empty; }
    if n > 32 && i < ((n - 1) & -32) {
        a = data_slot(h, v, k.vectors.root);
        var shift = number_index(data_slot(h, v, k.vectors.shift));
        if shift < 0 || shift > 30 { return Value.Empty; }
        while shift > 0 { a = dense_slot(h, a, (i >> shift) & 31); if !a.is_object() { return Value.Empty; } shift -= 5; }
    }
    return dense_slot(h, a, i & 31);
}
