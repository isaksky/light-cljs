import std;
import .source_vm;
import .compiler_fields;
import .compiler_intrinsics;
import .realm;
import .descriptor_export;

namespace source;

// Only the compiler's private service realm installs these references.
// The array and all protocol methods remain mutable. Re-read them at each
// entry, before folding a chunk or fetching an item after a callback.
struct ChunkKeys {
    chunk_type: Value = js_hole(), cons_type: Value = js_hole(), chunk_class: Value = js_hole(),
    cons_class: Value = js_hole(), comparisons: Value = js_hole(), count: Value = js_hole(),
    nth:        Value = js_hole(), drop: Value = js_hole(), first: Value = js_hole(),
    rest:       Value = js_hole(), next: Value = js_hole(), sum: Value = js_hole(),
    difference: Value = js_hole(), product: Value = js_hole(), quotient: Value = js_hole(),
    off:        Value = js_hole(), end: Value = js_hole(), step: Value = js_hole(),
    hash:       Value = js_hole(), chunk: Value = js_hole(), more: Value = js_hole(),
    seq_key:    Value = js_hole(), next_key: Value = js_hole(), first_key: Value = js_hole(),
    rest_key:   Value = js_hole(), nth_key: Value = js_hole(), count_key: Value = js_hole(),
    drop_key:   Value = js_hole(),
}
fn chunk_keys(h: Heap&, t: Value) -> ChunkKeys {
    return ChunkKeys {
        chunk_type:  binding(h, t, "ArrayChunkCell"), cons_type: binding(h, t, "ChunkedConsCell"),
        chunk_class: binding(h, t, "chunkClass"), cons_class: binding(h, t, "consClass"),
        comparisons: binding(h, t, "fieldComparisons"), count: binding(h, t, "arrayChunkCountSlot"),
        nth:         binding(h, t, "arrayChunkNth2Slot"), drop: binding(h, t, "arrayChunkDropFirstSlot"),
        first:       binding(h, t, "chunkFirstMethod"), rest: binding(h, t, "chunkRestMethod"),
        next:        binding(h, t, "chunkNextMethod"), sum: binding(h, t, "sumStep"),
        difference:  binding(h, t, "differenceStep"), product: binding(h, t, "productStep"),
        quotient:    binding(h, t, "quotientStep"), off: key_named(h, "off$LKEY"),
        end:         key_named(h, "end$LKEY"), step: key_named(h, "step$LKEY"),
        hash:        key_named(h, "hash$LKEY"), chunk: key_named(h, "chunk$LKEY"),
        more:        key_named(h, "more$LKEY"), seq_key: key_named(h, "cljs$core$ISeqable$_seq$arity$1$LKEY"),
        next_key:    key_named(h, "cljs$core$INext$_next$arity$1$LKEY"), first_key: key_named(h, "cljs$core$ISeq$_first$arity$1$LKEY"),
        rest_key:    key_named(h, "cljs$core$ISeq$_rest$arity$1$LKEY"), nth_key: key_named(h, "cljs$core$IIndexed$_nth$arity$2$LKEY"),
        count_key:   key_named(h, "cljs$core$ICounted$_count$arity$1$LKEY"), drop_key: key_named(h, "cljs$core$IChunk$_drop_first$arity$1$LKEY"),
    };
}

fn chunk_method(h: Heap&, obj: Value, key: Value, method: Value) -> bool {
    return method.is_object() && data_slot(h, obj, key) == method &&
        ordinary_call(h, method);
}

fn chunk_item(h: Heap&, args: const Value[:]) -> Value {
    let k .= h.intrinsic_keys; let c .= k.chunks;
    if args.len != 3 || !args[1].is_undefined() || !args[0].is_object() ||
        field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(true) || data_slot(h, c.comparisons, k.on) != boolean(true) { return js_hole(); }
    let v = args[0]; let i = number_index(args[2]);
    if i < 0 || !export_object(h, v) || data_slot(h, v, k.kind) != number(runtime_class::Chunk) ||
        !chunk_method(h, v, c.nth_key, c.nth) { return js_hole(); }
    let start = number_index(data_slot(h, v, c.off)); let end = number_index(data_slot(h, v, c.end));
    let step = data_slot(h, v, c.step);
    let items = data_slot(h, v, k.array);
    if start < 0 || start + i >= end || (items.is_hole() || items.is_undefined()) { return js_hole(); }
    if step.is_null() { return dense_slot(h, items, start + i); }
    let first = data_slot(h, v, k.descriptors.first);
    if !first.is_number() || !step.is_number() { return js_hole(); }
    return number(first.num() + args[2].num() * step.num());
}

// A skipped new expression has to create exactly the same plain fields.
// In particular, an inherited setter or non-writable property is observable.
fn chunk_prototype(h: Heap&, ctor: Value, proto: Value, fields: const Value[:]) -> bool {
    if !proto.is_object() || data_slot(h, ctor, h.intrinsic_keys.prototype_name) != proto { return false; }
    var p = proto;
    for _ in 4 {
        if !p.is_object() || node(h, p.id()).kind != node_kind::Object { return false; }
        for key in fields {
            if find_own(h, p.id(), key).found { return false; }
        }
        p = prototype(h, p.id());
        if p.is_null() { return true; }
    }
    return false;
}

// The first reduction and next after the last element are always JS.
// Interior steps are eligible only if every operand is a Number and the
// reducer is an original arithmetic closure. No getter or callback is
// invoked on a miss, even one discovered at the last element.
fn reduce_chunk(h: Heap&, args: const Value[:]) -> Value {
    let k .= h.intrinsic_keys; let c .= k.chunks;
    if args.len != 3 || !args[1].is_object() || !args[2].is_number() { return js_hole(); }
    let current = args[0]; let step = args[1];
    if (step != c.sum && step != c.difference && step != c.product && step != c.quotient) ||
        !export_object(h, current) || prototype(h, current.id()) != c.cons_class ||
        data_slot(h, current, k.kind) != number(runtime_class::ChunkedCons) ||
        field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(true) || data_slot(h, c.comparisons, k.on) != boolean(true) { return js_hole(); }
    let chunk = data_slot(h, current, c.chunk);
    if !export_object(h, chunk) || prototype(h, chunk.id()) != c.chunk_class ||
        data_slot(h, chunk, k.kind) != number(runtime_class::Chunk) || !data_slot(h, chunk, c.step).is_null() { return js_hole(); }
    let items = data_slot(h, chunk, k.array);
    let start = number_index(data_slot(h, chunk, c.off)); let end = number_index(data_slot(h, chunk, c.end));
    if start < 0 || end <= start + 1 || end - start > 64 || !items.is_object() ||
        data_slot(h, chunk, k.descriptors.first).is_hole() || data_slot(h, current, c.more).is_hole() { return js_hole(); }
    if !chunk_method(h, current, c.next_key, c.next) || data_slot(h, current, c.rest_key) != c.rest ||
        data_slot(h, chunk, c.count_key) != c.count || data_slot(h, chunk, c.drop_key) != c.drop ||
        !chunk_method(h, c.cons_class, c.first_key, c.first) || !chunk_method(h, c.cons_class, c.next_key, c.next) ||
        data_slot(h, c.cons_class, c.rest_key) != c.rest || data_slot(h, c.cons_class, c.seq_key) != k.sequences.self_seq ||
        data_slot(h, c.cons_class, k.kind) != number(runtime_class::ChunkedCons) ||
        data_slot(h, c.chunk_class, k.kind) != number(runtime_class::Chunk) ||
        data_slot(h, c.chunk_class, c.nth_key) != c.nth || data_slot(h, c.chunk_class, c.count_key) != c.count ||
        data_slot(h, c.chunk_class, c.drop_key) != c.drop || !can_stamp(h) ||
        !chunk_prototype(h, c.chunk_type, c.chunk_class, [k.array, c.off, c.end, k.descriptors.first, c.step]) ||
        !chunk_prototype(h, c.cons_type, c.cons_class, [c.chunk, c.more, c.hash]) { return js_hole(); }
    var result = args[2].num();
    for i in (start + 1)..end {
        let item = dense_slot(h, items, i);
        if !item.is_number() { return js_hole(); }
        if step == c.sum { result += item.num(); }
        else if step == c.difference { result -= item.num(); }
        else if step == c.product { result *= item.num(); }
        else { result /= item.num(); }
    }
    return number(result);
}
