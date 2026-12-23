import std;
import .source_vm;
import .compiler_fields;
import .collections;
import .realm;
import .numeric_calls;
import .private;
import .regexp_object;
import .descriptor_export;
import .descriptor_import;
import .compiler_chunks;
import .compiler_folds;
import .compiler_registry;
import .compiler_dispatch;
import .compiler_reduce;
import .compiler_hash;
import .compiler_values;
import .compiler_trie;
import .compiler_atom;
import .compiler_vector;
import .compiler_comparison;
import .construct_cache;
import .regexp_replace;

namespace source;

// A specialization must identify the original *closure*, never a spelling
// (including Function.name) or a function index shared by different
// activations. The application installs these bindings once, before its GC
// floor. The stand-alone JS VM and metered macro jobs do not install them.
// js_hole() is a miss. A probe never calls JS, writes an object or observes
// a getter, so a miss can enter the original closure with the same arguments.
enum Intrinsic { None, Equal, TestCounted, TestSequential, TestSeq, TestMap, TestSet, TestVector, TestList, TestColl, TestMapEntry, TestChunkedSeq, EqualPair, AppendOne, ReaderCopy, NotStructural, FoldRange, ReduceVector, PushTail, EditIntegerMap, Hash, MapCall, VectorCall, Lookup, VectorFromArray, LazySequence, Cons, List, Str, EncodePairs, DirectCount, SwapAtom, AtomRead, HashNodeAssoc, VisitTrie, BuildTrie, Nth, CallOne, CallTwo, FixedOne, FixedTwo, IsReduced, ReducePath, Meta, MetaSlot, MetaOf, PreservedMeta, ResetAtom, LazyRealized, LazyStep, VectorNth, CoreMethod, NthPath, CountPath, ConjPath, VectorConj, SameItems, HashOrdered, HashPath, DefaultAtom, Deref, HashChars, HashNamed, HashInt, MixCollectionHash, HashNodeFind, Implements, Satisfies, ViewOf, IsView, LazyOf, IsLazy, ChunkedConsOf, IsChunkedCons, ChunkOf, IsMapTransient, TransientSetOf, IsTransientCell, IsTransient, IsAtomCell, QueueHas, RecordTypeOf, IsTypeValue, Decode, ReadyRoot, Demanded, ReduceChunk, ChunkItem, Encode, Seq, First, Rest, Next, Stamp, Stamped, Get, Keyword, KeywordOf, SymbolOf, VectorStore, HoldsVector, IsEntry, MapOf, CellOf, IsCell, RuntimeKind, OwnedKind, KindIn, SlotWrites, Extended, Builtin, KeyMethod, ArrayIndex, EnvironmentSnapshots }
struct IntrinsicKeys {
    fields:      CompilerFields = CompilerFields {},
    map_cell:    MapCellKeys    = MapCellKeys {},
    walk:        WalkKeys       = WalkKeys {},
    folds:       FoldKeys       = FoldKeys {},
    comparison:  ComparisonKeys = ComparisonKeys {},
    trie:        TrieKeys       = TrieKeys {}, routing_shape: u32 = 0,
    paths:       ValuePathKeys  = ValuePathKeys {},
    dispatch:    DispatchKeys   = DispatchKeys {},
    vectors:     VectorKeys     = VectorKeys {},
    atoms:       AtomKeys       = AtomKeys {},
    hashing:     HashKeys       = HashKeys {},
    cells:       CellKeys       = CellKeys {},
    registry:    RegistryKeys   = RegistryKeys {},
    chunks:      ChunkKeys      = ChunkKeys {},
    imports:     ImportKeys     = ImportKeys {},
    descriptors: DescriptorKeys = DescriptorKeys {},
    sequences:   SequenceKeys   = SequenceKeys {},
    equiv_key:   Value          = js_hole(), callable_values: Value = js_hole(), identifier: Value = js_hole(), name: Value = js_hole(),
    keyword:     Value          = js_hole(), symbol: Value = js_hole(), meta: Value = js_hole(),
    brand:       Value          = js_hole(), brand_has: Value = js_hole(), brand_add: Value = js_hole(), brand_id: Value = js_hole(),
    parent:      Value          = js_hole(), instance_proto: Value = js_hole(),
    add:         Value          = js_hole(), prototype_name: Value = js_hole(),
    lookup_key:  Value          = js_hole(), example2: Value = js_hole(), example3: Value = js_hole(),
    type_slot:   i64            = -1, name_slot: i64 = -1, array2: Value = js_hole(), array3: Value = js_hole(),
    slot_first:  Value          = js_hole(), op_paths: Value = js_hole(), get_path: Value = js_hole(),
    no_branch:   Value          = js_hole(), method_names: Value = js_hole(),
    field_index: Value          = js_hole(), members: Value = js_hole(), call_key: Value = js_hole(),
    on:          Value          = js_hole(), key: Value = js_hole(), bit: Value = js_hole(),
    table:       Value          = js_hole(), keywords: Value = js_hole(), owned: Value = js_hole(),
    kind:        Value          = js_hole(), fqn: Value = js_hole(), spelling: Value = js_hole(),
    count:       Value          = js_hole(), array: Value = js_hole(), cell: Value = js_hole(),
    get:         Value          = js_hole(), has: Value = js_hole(), extended: Value = js_hole(),
    info:        Value          = js_hole(), mask: Value = js_hole(), demand: Value = js_hole(),
    slots:       Value          = js_hole(), iequiv: Value = js_hole(), equiv: Value = js_hole(), keyword_equiv: Value = js_hole(), symbol_equiv: Value = js_hole(),
}
// Class layout IDs from js_runtime.js (kinds). They are not VM node tags.
let runtime_class::Vector = 1;
let runtime_class::Entry = 3;
let runtime_class::TransientVector = 4;
let runtime_class::IndexedSeq = 5;
let runtime_class::ChunkedSeq = 6;
let runtime_class::LastView = 11;
let runtime_class::List = 12;
let runtime_class::EmptyList = 13;
let runtime_class::Cons = 14;
let runtime_class::Lazy = 16;
let runtime_class::ChunkedCons = 17;
let runtime_class::Chunk = 18;
let runtime_class::Keyword = 20;
let runtime_class::Symbol = 21;
let runtime_class::ArrayMap = 28;
let runtime_class::HashMap = 29;
let runtime_class::TreeMap = 30;
let runtime_class::TransientArrayMap = 31;
let runtime_class::TransientHashMap = 32;
let runtime_class::Set = 33;
let runtime_class::TransientSet = 34;
let runtime_class::Reduced = 35;
let runtime_class::Queue = 36;
let runtime_class::Atom = 38;
let runtime_class::Program = 64;
let runtime_class::Record = 65;

fn binding(h: Heap&, table: Value, name: const u8[:]) -> Value {
    let value, found = own_property(h, table, key_named(h, name));
    return if found { value } else { js_hole() };
}
fn bind_intrinsic(h: Heap&, table: Value, name: const u8[:], op: Intrinsic) {
    let value = binding(h, table, name);
    if value.is_object() && value.id() < h.intrinsics.len && node(h, value.id()).kind == node_kind::Closure {
        h.intrinsics[value.id()] = op;
    }
}
fn install_intrinsics(h: Heap&, table: Value) {
    if !table.is_object() || node(h, table.id()).kind != node_kind::Object { return; }
    if h.resolution.completed_epoch != 0 { reset_completed(h); }
    h.intrinsics.resize(h.nodes.len, Intrinsic.None);
    bind_intrinsic(h, table, "isCounted", Intrinsic.TestCounted);
    bind_intrinsic(h, table, "isSequential", Intrinsic.TestSequential);
    bind_intrinsic(h, table, "isSeq", Intrinsic.TestSeq);
    bind_intrinsic(h, table, "isMap", Intrinsic.TestMap);
    bind_intrinsic(h, table, "isSet", Intrinsic.TestSet);
    bind_intrinsic(h, table, "isVector", Intrinsic.TestVector);
    bind_intrinsic(h, table, "isList", Intrinsic.TestList);
    bind_intrinsic(h, table, "isColl", Intrinsic.TestColl);
    bind_intrinsic(h, table, "isMapEntry", Intrinsic.TestMapEntry);
    bind_intrinsic(h, table, "isChunkedSeq", Intrinsic.TestChunkedSeq);
    bind_intrinsic(h, table, "equal", Intrinsic.Equal);
    bind_intrinsic(h, table, "foldRangeSteps", Intrinsic.FoldRange);
    bind_intrinsic(h, table, "vectorReduce", Intrinsic.ReduceVector);
    bind_intrinsic(h, table, "vectorPushTail", Intrinsic.PushTail);
    bind_intrinsic(h, table, "editIntegerMap", Intrinsic.EditIntegerMap);
    bind_intrinsic(h, table, "hash", Intrinsic.Hash);
    bind_intrinsic(h, table, "bbpDecode", Intrinsic.Decode);
    bind_intrinsic(h, table, "bbpEnvironmentSnapshots", Intrinsic.EnvironmentSnapshots);
    bind_intrinsic(h, table, "bbpReaderCopy", Intrinsic.ReaderCopy);
    bind_intrinsic(h, table, "mapCall", Intrinsic.MapCall);
    bind_intrinsic(h, table, "vectorCall", Intrinsic.VectorCall);
    bind_intrinsic(h, table, "lookup", Intrinsic.Lookup);
    bind_intrinsic(h, table, "vectorFromArray", Intrinsic.VectorFromArray);
    bind_intrinsic(h, table, "lazySequence", Intrinsic.LazySequence);
    bind_intrinsic(h, table, "cons", Intrinsic.Cons);
    bind_intrinsic(h, table, "list", Intrinsic.List);
    bind_intrinsic(h, table, "str", Intrinsic.Str);
    bind_intrinsic(h, table, "viewOf", Intrinsic.ViewOf);
    bind_intrinsic(h, table, "isView", Intrinsic.IsView);
    bind_intrinsic(h, table, "lazyOf", Intrinsic.LazyOf);
    bind_intrinsic(h, table, "isLazy", Intrinsic.IsLazy);
    bind_intrinsic(h, table, "chunkedConsOf", Intrinsic.ChunkedConsOf);
    bind_intrinsic(h, table, "isChunkedCons", Intrinsic.IsChunkedCons);
    bind_intrinsic(h, table, "chunkOf", Intrinsic.ChunkOf);
    bind_intrinsic(h, table, "isMapTransient", Intrinsic.IsMapTransient);
    bind_intrinsic(h, table, "transientSetOf", Intrinsic.TransientSetOf);
    bind_intrinsic(h, table, "isTransientCell", Intrinsic.IsTransientCell);
    bind_intrinsic(h, table, "isTransient", Intrinsic.IsTransient);
    bind_intrinsic(h, table, "isAtomCell", Intrinsic.IsAtomCell);
    bind_intrinsic(h, table, "queueHas", Intrinsic.QueueHas);
    bind_intrinsic(h, table, "recordTypeOf", Intrinsic.RecordTypeOf);
    bind_intrinsic(h, table, "isTypeValue", Intrinsic.IsTypeValue);
    bind_intrinsic(h, table, "hashChars", Intrinsic.HashChars);
    bind_intrinsic(h, table, "hashNamed", Intrinsic.HashNamed);
    bind_intrinsic(h, table, "hashInt", Intrinsic.HashInt);
    bind_intrinsic(h, table, "mixCollectionHash", Intrinsic.MixCollectionHash);
    bind_intrinsic(h, table, "hashNodeFind", Intrinsic.HashNodeFind);
    bind_intrinsic(h, table, "implementsHook", Intrinsic.Implements);
    bind_intrinsic(h, table, "satisfiesHook", Intrinsic.Satisfies);
    bind_intrinsic(h, table, "atom", Intrinsic.DefaultAtom);
    bind_intrinsic(h, table, "derefProtocol", Intrinsic.Deref);
    bind_intrinsic(h, table, "deref", Intrinsic.AtomRead);
    bind_intrinsic(h, table, "swap", Intrinsic.SwapAtom);
    bind_intrinsic(h, table, "bbpSameItems", Intrinsic.SameItems);
    bind_intrinsic(h, table, "equalPair", Intrinsic.EqualPair);
    bind_intrinsic(h, table, "bbpNotStructural", Intrinsic.NotStructural);
    bind_intrinsic(h, table, "hashOrderedColl", Intrinsic.HashOrdered);
    bind_intrinsic(h, table, "hashPath", Intrinsic.HashPath);
    bind_intrinsic(h, table, "count", Intrinsic.DirectCount);
    bind_intrinsic(h, table, "conj", Intrinsic.AppendOne);
    bind_intrinsic(h, table, "conj2", Intrinsic.AppendOne);
    bind_intrinsic(h, table, "vectorConj", Intrinsic.VectorConj);
    bind_intrinsic(h, table, "meta", Intrinsic.Meta);
    bind_intrinsic(h, table, "metaSlot", Intrinsic.MetaSlot);
    bind_intrinsic(h, table, "metaOf", Intrinsic.MetaOf);
    bind_intrinsic(h, table, "preservedMeta", Intrinsic.PreservedMeta);
    bind_intrinsic(h, table, "resetAtom", Intrinsic.ResetAtom);
    bind_intrinsic(h, table, "lazyRealized", Intrinsic.LazyRealized);
    bind_intrinsic(h, table, "lazyStep", Intrinsic.LazyStep);
    bind_intrinsic(h, table, "vectorNth", Intrinsic.VectorNth);
    bind_intrinsic(h, table, "hashNodeAssoc", Intrinsic.HashNodeAssoc);
    bind_intrinsic(h, table, "bbpVisitTrie", Intrinsic.VisitTrie);
    bind_intrinsic(h, table, "bbpBuildTrie", Intrinsic.BuildTrie);
    bind_intrinsic(h, table, "bbpReadyRoot", Intrinsic.ReadyRoot);
    bind_intrinsic(h, table, "bbpDemanded", Intrinsic.Demanded);
    bind_intrinsic(h, table, "bbpReduceChunk", Intrinsic.ReduceChunk);
    bind_intrinsic(h, table, "chunkItem", Intrinsic.ChunkItem);
    bind_intrinsic(h, table, "bbpEncode", Intrinsic.Encode);
    bind_intrinsic(h, table, "bbpEncodePairs", Intrinsic.EncodePairs);
    bind_intrinsic(h, table, "stamp", Intrinsic.Stamp);
    bind_intrinsic(h, table, "stamped", Intrinsic.Stamped);
    bind_intrinsic(h, table, "get", Intrinsic.Get);
    bind_intrinsic(h, table, "seq", Intrinsic.Seq);
    bind_intrinsic(h, table, "first", Intrinsic.First);
    bind_intrinsic(h, table, "rest", Intrinsic.Rest);
    bind_intrinsic(h, table, "next", Intrinsic.Next);
    bind_intrinsic(h, table, "keyword", Intrinsic.Keyword);
    bind_intrinsic(h, table, "keywordOf", Intrinsic.KeywordOf);
    bind_intrinsic(h, table, "symbolOf", Intrinsic.SymbolOf);
    bind_intrinsic(h, table, "vectorStore", Intrinsic.VectorStore);
    bind_intrinsic(h, table, "holdsVector", Intrinsic.HoldsVector);
    bind_intrinsic(h, table, "isEntryCell", Intrinsic.IsEntry);
    bind_intrinsic(h, table, "mapOf", Intrinsic.MapOf);
    bind_intrinsic(h, table, "cellOf", Intrinsic.CellOf);
    bind_intrinsic(h, table, "isCell", Intrinsic.IsCell);
    bind_intrinsic(h, table, "runtimeKind", Intrinsic.RuntimeKind);
    bind_intrinsic(h, table, "ownedKind", Intrinsic.OwnedKind);
    bind_intrinsic(h, table, "kindIn", Intrinsic.KindIn);
    bind_intrinsic(h, table, "slotWrites", Intrinsic.SlotWrites);
    bind_intrinsic(h, table, "extendedMethod", Intrinsic.Extended);
    bind_intrinsic(h, table, "builtin", Intrinsic.Builtin);
    bind_intrinsic(h, table, "keyMethod", Intrinsic.KeyMethod);
    bind_intrinsic(h, table, "arrayIndex", Intrinsic.ArrayIndex);
    let two = binding(h, table, "record2"); let three = binding(h, table, "record3");
    let witness = binding(h, table, "witness"); let storage = private_row(h, witness);
    let identity = if storage >= 0 && node(h, storage).key_count() == 1 { dict_at(h, storage, 0).key }
        else if witness.is_object() { node(h, witness.id()).metadata(h.extras) } else { js_hole() };
    h.intrinsic_keys = IntrinsicKeys {
        folds:       fold_keys(h, table),
        comparison:  comparison_keys(h, table),
        trie:        trie_keys(h, table),
        paths:       valuepath_keys(h, table),
        vectors:     vector_keys(h, table),
        atoms:       atom_keys(h, table),
        hashing:     hash_keys(h, table),
        cells:       cell_keys(h, table),
        registry:    registry_keys(h, table),
        chunks:      chunk_keys(h, table),
        imports:     import_keys(h, table),
        descriptors: descriptor_keys(h, table), sequences: sequence_keys(h, table),
        equiv_key:   binding(h, table, "equivKey"), callable_values: binding(h, table, "ifnValues"),
        identifier:  key_named(h, "ns$LKEY"), name: key_named(h, "name$LKEY"),
        keyword:     key_named(h, "keyword"), symbol: key_named(h, "symbol"), meta: key_named(h, "meta$LKEY"),
        brand:       binding(h, table, "stampBrand"), brand_has: binding(h, table, "has"), brand_add: binding(h, table, "add"), brand_id: identity,
        parent:      binding(h, table, "parent"), instance_proto: binding(h, table, "instancePrototype"),
        add:         key_named(h, "add"), prototype_name: key_named(h, "prototype"),
        lookup_key:  binding(h, table, "lookupKey"), example2: two, example3: three,
        type_slot:   capture_slot(h, three, binding(h, table, "exampleType"), false), name_slot: capture_slot(h, two, js_hole(), true),
        array2:      binding(h, table, "arrayMap2"), array3: binding(h, table, "arrayMap3"),
        slot_first:  binding(h, table, "slotFirst"), op_paths: binding(h, table, "operationPaths"), get_path: binding(h, table, "getPath"),
        no_branch:   binding(h, table, "noBranch"), method_names: key_named(h, "methodNames"), field_index: key_named(h, "fieldIndex"),
        members:     key_named(h, "members"), call_key: key_named(h, "call"), on: key_named(h, "on"),
        key:         key_named(h, "key"), bit: key_named(h, "bit"), table: table, keywords: binding(h, table, "internedKeywords"), owned: binding(h, table, "owned"),
        kind:        key_named(h, "cljs$lang$kind$$LKEY"), fqn: key_named(h, "fqn$LKEY"), spelling: key_named(h, "str$LKEY"),
        count:       key_named(h, "cnt$LKEY"), array: key_named(h, "arr$LKEY"), cell: key_named(h, "cell$LKEY"),
        get:         key_named(h, "get"), has: key_named(h, "has"), extended: key_named(h, "extended"),
        info:        key_named(h, "info"), mask: key_named(h, "mask"), demand: key_named(h, "demand"), slots: key_named(h, "slots"),
        iequiv: key_named(h, "IEquiv"), equiv: key_named(h, "cljs$core$IEquiv$_equiv$arity$2$LKEY"), keyword_equiv: binding(h, table, "keywordEquiv"), symbol_equiv: binding(h, table, "symbolEquiv") };
    h.intrinsic_keys.dispatch = install_dispatch(h, table);
    h.intrinsic_keys.walk = install_walk(h, table);
    h.intrinsic_keys.routing_shape = trie_layout(h);
    h.intrinsic_keys.fields = compiler_fields(h);
    h.intrinsic_keys.map_cell = map_cell_keys(h, table);
}

// Method and registry entries combine several data_slot reads. Require the
// entire heap to fit the admitted bitmap so none of their inherited
// dependencies can fall outside the watch bitmap. Individual ProtoSites
// still check each watch independently.
inline fn compiler_watches_fit(h: const Heap&) -> bool {
    return h.nodes.len <= h.resolution.watch_words * 64;
}

// Only non-indexed public names used by the compiler. No proxy, exotic
// element, primitive boxing, lazy function property or accessor can pass.
checkfree fn data_slot(h: Heap&, receiver: Value, key: Value) -> Value {
    if !key.is_string() || !receiver.is_object() { return js_hole(); }
    if h.proto_sites.len == proto_sites_len && h.fault == Fault.None {
        let n .= node(h, receiver.id());
        // Wrapper absences belong to primitive_lacks, which starts at the
        // primitive prototype. They cannot authorize an object data read.
        let shape = n.shape_id();
        if !n.initialized() && n.kind != node_kind::Wrapper && shape < 16777216 {
            let kw = key.sid(); let ptag = parent_tag(h, n);
            let idx = proto_index(shape, ptag, kw);
            let site .= h.proto_sites[idx];
            if site.key == kw {
                if site.shape_meta == proto_meta(shape, proto_mode::Own, n.kind) && site.epoch == h.resolution.cache_epoch {
                    let v = shaped_value(h, n, site.aux);
                    return if v.is_accessor() { js_hole() } else { v };
                }
                if site.epoch == h.resolution.proto_epoch && site.aux == ptag &&
                    (site.shape_meta == proto_meta(shape, proto_mode::Inherited, n.kind) ||
                     site.shape_meta == proto_meta(shape, proto_mode::Absent, n.kind)) {
                        return site.value;
                    }
            }
            return data_slot_slow(h, receiver, key, idx, ptag);
        }
    }
    return data_slot_slow(h, receiver, key, -1, no_row());
}
checkfree fn store_proto_site(h: Heap&, idx: i64, entry: ProtoSite) {
    if idx >= 0 && idx < h.proto_sites.len { h.proto_sites[idx] = entry; }
}
// A negative index disables publication, including for metered reads.
checkfree fn data_slot_slow(h: Heap&, receiver: Value, key: Value, idx: i64, ptag: u32) -> Value {
    let rnode .= node(h, receiver.id());
    let cacheable = idx >= 0;
    let kw = key.sid();
    var v = receiver;
    var watched = true;
    for hop in 4 {
        let o = v.id(); let n .= node(h, o); let kind = n.kind;
        if kind != node_kind::Object && kind != node_kind::Array && kind != node_kind::Collection &&
            kind != node_kind::Closure && kind != node_kind::Builtin { return js_hole(); }
        // A lazy closure can supply a virtual property anywhere in the
        // chain. Let the ordinary JS lookup materialize it if needed.
        if kind == node_kind::Closure && lazy_function(h, o) &&
            (key == h.intrinsic_keys.hashing.protocol_name || key == h.intrinsic_keys.prototype_name) { return js_hole(); }
        // A MethodSite or RootSite may depend on this read even when
        // its receiver (e.g. a dictionary-mode Set) has no ProtoSite.
        if hop > 0 && !watch_proto(h, o) { watched = false; }
        // A data read needs just the current field value. Only the
        // unmetered application cache can bypass a full descriptor lookup.
        if !n.initialized() && h.shape_sites_cache.len == shape_sites && h.fault == Fault.None {
            if n.shape_id() != 0 {
                let w: i64 = kw;
                let site .= h.shape_sites_cache[shape_index(n.shape_id(), w)];
                var position: i64 = -1;
                if site.shape == n.shape_id() && site.key == w { position = (site.count as i64) - 1; }
                else { let row, _ = shape_find(h, n.shape_id(), key); position = row; }
                if position >= 0 {
                    let value = shaped_value(h, n, position);
                    if value.is_accessor() { return js_hole(); }
                    if cacheable {
                        if hop == 0 {
                            store_proto_site(h, idx, ProtoSite {
                                epoch: h.resolution.cache_epoch, shape_meta: proto_meta(rnode.shape_id(), proto_mode::Own, rnode.kind),
                                key: kw, aux: position as u32 });
                        } else if watched && ptag != no_row() {
                            store_proto_site(h, idx, ProtoSite {
                                value: value, epoch: h.resolution.proto_epoch, shape_meta: proto_meta(rnode.shape_id(), proto_mode::Inherited, rnode.kind),
                                key: kw, aux: ptag });
                        }
                    }
                    return value;
                }
            }
        } else {
            let p = find_own(h, o, key);
            if p.found {
                if p.value.is_accessor() { return js_hole(); }
                if cacheable && hop > 0 && watched && ptag != no_row() {
                    store_proto_site(h, idx, ProtoSite {
                        value: p.value, epoch: h.resolution.proto_epoch, shape_meta: proto_meta(rnode.shape_id(), proto_mode::Inherited, rnode.kind),
                        key: kw, aux: ptag });
                }
                return p.value;
            }
        }
        v = match n.parent_link(h.extras) {
            Object p => object(p.row),
            Empty => kind_prototype(h, o),
            Null => js_null(),
            _ => js_hole(),
        };
        if !v.is_object() {
            if v.is_null() {
                if cacheable && watched && ptag != no_row() {
                    store_proto_site(h, idx, ProtoSite {
                        value: js_undefined(), epoch: h.resolution.proto_epoch, shape_meta: proto_meta(rnode.shape_id(), proto_mode::Absent, rnode.kind),
                        key: kw, aux: ptag });
                }
                return js_undefined();
            }
            return js_hole();
        }
    }
    return js_hole();
}
inline fn dense_slot(h: const Heap&, a: Value, i: i64) -> Value {
    if !a.is_object() || i < 0 { return js_hole(); }
    let n .= node(h, a.id());
    if n.kind != node_kind::Array || n.initialized() || i >= n.count || i >= n.length { return js_hole(); }
    return array_slot(h, n, i);
}
inline fn builtin_slot(h: const Heap&, v: Value, b: Builtin) -> bool {
    return v.is_object() && node(h, v.id()).kind == node_kind::Builtin && builtin_code_is(node(h, v.id()).function, b);
}
// Hints are shared with property dictionaries. Only trust a position
// after checking the actual key of this Map, even after collection.
fn mapped_row(h: Heap&, table: Value, key: Value) -> i64 {
    let o = table.id();
    if h.dictionary_sites.len != shape_sites || !key.is_object() && !key.is_string() {
        return find_entry(h, o, key, entry_hash(h, key));
    }
    let w: i64 = if key.is_object() { key.id() } else { key.sid() };
    let index = shape_index(w, o);
    let hint = h.dictionary_sites[index];
    let map .= node(h, o);
    if hint < map.function && same_entry_key(h, slot(h, map.start + hint * entry_stride(collection::Map)), key) { return hint; }
    let pos = find_entry(h, o, key, entry_hash(h, key));
    if pos >= 0 { h.dictionary_sites[index] = pos as u32; }
    return pos;
}
fn existing_keyword(h: Heap&, ns: Value, name: Value) -> Value {
    if (!ns.is_null() && !ns.is_undefined() && !ns.is_string()) || !name.is_string() || str_len(h, name) == 0 { return js_hole(); }
    let table = h.intrinsic_keys.keywords;
    if !is_collection(h, table, collection::Map) || !ordinary_map_get(h, table) { return js_hole(); }
    // Match keyword()'s disjoint keys, measured in UTF-16 code units.
    var key = name;
    if ns.is_string() || unit(h, name, 0) == '/' {
        var spelling: u16[>..] = [];
        spelling.push('/');
        if ns.is_string() {
            var digits: u8[>..] = [];
            number::append_decimal(digits, str_len(h, ns));
            for c in digits { spelling.push(c); }
            spelling.push('/');
            append_utf16(h, ns, spelling);
        }
        append_utf16(h, name, spelling);
        if !units_fit(h, spelling.len) { return js_hole(); }
        key = string(h, spelling);
        if !key.is_string() { return js_hole(); }
    }
    let i = mapped_row(h, table, key);
    if i < 0 { return js_hole(); }
    let v = slot(h, node(h, table.id()).start + i * entry_stride(collection::Map) + 1);
    return if truthy(h, v) { v } else { js_hole() };
}
fn class_index(v: Value) -> i64 {
    if !v.is_number() || !(v.num() >= 0 && v.num() < 128) { return -1; }
    return number_index(v);
}
fn kind_bits(args: const Value[:]) -> Value {
    let k = arg(args, 0);
    if !k.is_number() { return js_hole(); }
    let i = class_index(k);
    if i < 0 || i >= 96 { return boolean(false); }
    let bits = arg(args, 1 + i / 32);
    if !bits.is_number() { return js_hole(); }
    return boolean(((to_uint32(bits.num()) >> (i & 31)) & 1) != 0);
}
struct CellKeys {
    indexed_seq: Value = js_hole(), indexed_class: Value = js_hole(), lazy_fn: Value = js_hole(),
    sequence:    Value = js_hole(), chunk: Value = js_hole(), state: Value = js_hole(),
    atom_state:  Value = js_hole(), record: Value = js_hole(), view: Value = js_hole(),
    indexed:     Value = js_hole(), cell: Value = js_hole(), i: Value = js_hole(),
    vec:         Value = js_hole(), base: Value = js_hole(), chunked: Value = js_hole(),
}
fn cell_keys(h: Heap&, t: Value) -> CellKeys {
    return CellKeys {
        indexed_seq: binding(h, t, "IndexedSeqCell"), indexed_class: binding(h, t, "indexedClass"),
        lazy_fn:     key_named(h, "fn$LKEY"), sequence: key_named(h, "s$LKEY"),
        chunk:       key_named(h, "chunk$LKEY"), state: key_named(h, "state$LKEY"),
        atom_state:  key_named(h, "state"), record: key_named(h, "cljs$lang$record$$LKEY"),
        view:        key_named(h, "view$LKEY"), indexed: key_named(h, "indexed$LKEY"),
        cell:        key_named(h, "cljs$lang$cell$$LKEY"), i: key_named(h, "i$LKEY"),
        vec:         key_named(h, "vec$LKEY"), base: key_named(h, "base$LKEY"),
        chunked:     key_named(h, "chunked"),
    };
}

// Negative probes on primitives dominate several protocol helpers. These
// are all non-indexed private names, never a String's own length or index.
fn primitive_lacks(h: Heap&, value: Value, key: Value) -> bool {
    if !key.is_string() { return false; }
    let p = primitive_prototype(value);
    if !p.is_object() { return false; }
    let po = p.id();
    let pn .= node(h, po);
    let kw = key.sid();
    if h.proto_sites.len == proto_sites_len && h.fault == Fault.None && pn.kind == node_kind::Wrapper && !pn.initialized() && pn.shape_id() < 16777216 {
        let ptag = parent_tag(h, pn);
        let idx = proto_index(pn.shape_id(), ptag, kw);
        let site .= h.proto_sites[idx];
        let meta = proto_meta(pn.shape_id(), proto_mode::Absent, node_kind::Wrapper);
        if site.key == kw && site.shape_meta == meta && site.epoch == h.resolution.proto_epoch && site.aux == ptag {
            return true;
        }
        let absent = prototype(h, po) == object(object_prototype_row()) &&
            prototype(h, object_prototype_row()).is_null() && !find_own(h, po, key).found && !find_own(h, object_prototype_row(), key).found;
        if absent && ptag != no_row() && watch_proto(h, po) && watch_proto(h, object_prototype_row()) {
            h.proto_sites[idx] = ProtoSite { value: js_undefined(), epoch: h.resolution.proto_epoch, shape_meta: meta,
                key: kw, aux: ptag };
        }
        return absent;
    }
    return prototype(h, po) == object(object_prototype_row()) &&
        prototype(h, object_prototype_row()).is_null() && !find_own(h, po, key).found && !find_own(h, object_prototype_row(), key).found;
}
fn runtime_value(h: Heap&, op: Intrinsic, v: Value) -> Value {
    let keys .= h.intrinsic_keys;
    let kind = if v.is_null() || v.is_undefined() || (!v.is_object() && primitive_lacks(h, v, keys.kind)) { js_undefined() } else { data_slot(h, v, keys.kind) };
    if kind.is_hole() { return js_hole(); }
    let k = class_index(kind);
    if op == Intrinsic.SlotWrites || op == Intrinsic.RuntimeKind {
        if k < 0 && !kind.is_undefined() { return js_hole(); }
        let owned = k >= 0 && k < runtime_class::Program && dense_slot(h, keys.owned, k) == boolean(true);
        if op == Intrinsic.RuntimeKind { return if owned { kind } else { number(0) }; }
        if k < 0 || k >= runtime_class::Program { return boolean(false); }
        return if owned && k > 0 { boolean(true) } else { js_hole() };
    }
    var result = js_undefined();
    var key = js_hole();
    match op {
        KeywordOf => { if k == runtime_class::Keyword { key = keys.fqn; } },
        SymbolOf => { if k == runtime_class::Symbol { key = keys.spelling; } },
        IsEntry => { if k == runtime_class::Entry { key = keys.count; } },
        VectorStore, HoldsVector => { if k >= runtime_class::Vector && k <= runtime_class::Entry { key = keys.count; } },
        MapOf => { if k == runtime_class::ArrayMap { key = keys.array; } else if k == runtime_class::HashMap || k == runtime_class::TreeMap { key = keys.count; } },
        IsCell, CellOf => { if !kind.is_undefined() { key = keys.cell; } },
        IsView, ViewOf => {
            if k < 0 && !kind.is_undefined() { return js_hole(); }
            if k >= runtime_class::IndexedSeq && k <= runtime_class::LastView { key = keys.array; }
        },
        IsLazy, LazyOf => { if k == runtime_class::Lazy { key = keys.cells.lazy_fn; } },
        IsChunkedCons, ChunkedConsOf => { if k == runtime_class::ChunkedCons { key = keys.cells.chunk; } },
        ChunkOf => { if k == runtime_class::Chunk { key = keys.array; } },
        IsMapTransient, IsTransient, TransientSetOf, IsTransientCell => {
            if op == Intrinsic.IsTransient || op == Intrinsic.IsMapTransient {
                if k == runtime_class::TransientArrayMap { key = keys.array; }
                if k == runtime_class::TransientHashMap { key = keys.count; }
            }
            if (op == Intrinsic.IsTransient || op == Intrinsic.IsTransientCell) && k == runtime_class::TransientVector { key = keys.count; }
            if (op == Intrinsic.IsTransient || op == Intrinsic.TransientSetOf) && k == runtime_class::TransientSet { key = keys.cells.state; }
        },
        IsAtomCell => { if k == runtime_class::Atom { key = keys.cells.atom_state; } },
        QueueHas => { if k == runtime_class::Queue { key = keys.count; } },
        RecordTypeOf => { return if k == runtime_class::Record { data_slot(h, v, keys.cells.record) } else { js_undefined() }; },
        IsTypeValue => {
            if kind.is_undefined() { return boolean(false); }
            return if kind.is_number() { boolean(kind.num() >= runtime_class::Program) } else { js_hole() };
        },
        _ => { return js_hole(); },
    }
    if !key.is_hole() {
        let field = data_slot(h, v, key);
        // Some tests use `in`, so undefined is ambiguous.
        if field.is_hole() { return js_hole(); }
        if !field.is_undefined() { result = v; }
        else if op != Intrinsic.IsCell && op != Intrinsic.CellOf && !(op == Intrinsic.MapOf && k == runtime_class::ArrayMap) { return js_hole(); }
    }
    return match op {
        HoldsVector, IsEntry, IsCell, IsView, IsLazy, IsChunkedCons, IsTransientCell, IsMapTransient, IsTransient, IsAtomCell, QueueHas => boolean(result.is_object()),
        _ => result,
    };
}

// Only absence in the current Set can be reused across receivers. A
// completed selector applies to this receiver and frontier alone, so
// leave set_row unset in that case.
fn demand_absent(job: Job&, name: Value, receiver: Value, set_row: u32&) -> bool {
    var ignored: u32 = 0;
    return demand_absent(job, name, receiver, set_row, ignored);
}
// Only the successful selector path can issue a generation. Never
// substitute that proof for absence or reuse it across receiver classes.
fn demand_absent(job: Job&, name: Value, receiver: Value, set_row: u32&, completed: u32&) -> bool {
    completed = 0;
    set_row = no_row();
    let h .= job_view(job).heap; let keys .= h.intrinsic_keys;
    let extended = field_value(h, keys.table, h.intrinsic_keys.fields.extended);
    if !name.is_string() || !is_collection(h, extended, collection::Set) ||
        !ordinary_set_has(h, extended) { return false; }
    // Every insertion advances the Set's position, including insertion
    // after clear. Deletion alone cannot make an absent protocol present.
    // A positive lookup still consults the current declaration frontier.
    let position = node(h, extended.id()).namespace_value.num();
    let index = name.sid() & (h.demand_sites.len - 1);
    if h.demand_sites.len > 0 {
        let seen = h.demand_sites[index];
        if seen.set == extended.id() && seen.protocol == name.sid() && seen.position == position {
            set_row = extended.id();
            return true;
        }
    }
    if h.resolution.completed_end != 0 && repeated_demand(job, name, receiver, extended.id()) {
        completed = h.resolution.completed_epoch;
        return true;
    }
    if find_entry(h, extended.id(), name, entry_hash(h, name)) >= 0 { return known_selector(job, name, receiver, extended.id(), completed); }
    if h.demand_sites.len > 0 { h.demand_sites[index] = DemandSite { set: extended.id(), protocol: name.sid(), position: position }; }
    set_row = extended.id();
    return true;
}
fn no_demand(job: Job&, name: Value, receiver: Value) -> bool {
    var set_row: u32 = no_row();
    return demand_absent(job, name, receiver, set_row);
}
fn protocol_key(h: Heap&, k: Value) -> Value {
    if !k.is_string() { return js_hole(); }
    // Only successful resolutions. A missing name can be installed by JS.
    // Text and interned header rows are immutable until compaction or reset.
    let cached = h.name_sites.len == protocol_blocks;
    let index = (k.sid() >> 3) & (protocol_blocks - 1);
    let lane = k.sid() & 7;
    if cached && h.name_sites[index].names[lane].text == k.sid() { return string_value(h.name_sites[index].names[lane].row); }
    if str_len(h, k) < 5 || unit(h, k, 0) != 'c' { return js_hole(); }
    // All compiler slots start with cljs$. In particular these cannot be
    // length, name, prototype, or a numeric element.
    if unit(h, k, 1) != 'l' || unit(h, k, 2) != 'j' || unit(h, k, 3) != 's' || unit(h, k, 4) != '$' { return js_hole(); }
    let name = trace_key(h, k);
    if cached && name.is_string() { h.name_sites[index].names[lane] = NameSite { text: k.sid(), row: name.sid() }; }
    return name;
}
// Implements the compiler service's interpreterDispatch in build.rs. Its
// resolved slots include runtime methods. The browser dispatcher's filter
// for builtinSlots is absent from this service.
fn known_method(job: Job&, op: Intrinsic, args: const Value[:]) -> Value {
    var unused = false;
    return known_method_plan(job, op, arg(args, 0), arg(args, 1), number_index(arg(args, 2)), unused);
}
inline fn known_ordinary_method(job: Job&, op: Intrinsic, receiver: Value, key: Value, arity: i64) -> Value {
    var ordinary = false;
    let method = known_method_plan(job, op, receiver, key, arity, ordinary);
    if !method.is_object() { return js_hole(); }
    return if ordinary || ordinary_call(job.heap, method) { method } else { js_hole() };
}
// The caller already checked the live kind, shape, parent, cache and
// watch range. The lexical environment can differ even in the same heap.
fn completed_method(job: Job&, index: i64, op: u8, key: u32, arity: i64, shape: u32, parent: u32) -> Value {
    let h .= job.heap;
    if h.name_sites.len != protocol_blocks || h.resolution.completed_end == 0 { return js_hole(); }
    let hit .= h.name_sites[index & (protocol_blocks - 1)].method;
    if hit.epoch != h.resolution.completed_epoch || hit.key != key || hit.op != op || hit.arity != arity ||
        hit.parent != parent || hit.shape != shape || !completion_ready(h) || lexical_entry(job, h.intrinsic_keys.registry.array).found { return js_hole(); }
    return object(hit.result);
}
// Promote the selector only in the same uninterrupted, uncharged lookup.
// Its watches outlive eviction of its hint. data_slot watches inherited
// hops. The private words cover own fields, dense slots and Map contents.
fn publish_method(h: Heap&, epoch: u32, index: i64, op: u8, key: Value, arity: i64, receiver: Value,
    slots: Value, name: Value, method: Value, mask_name: Value, info: Value, mask: Value, names: Value) {
    if epoch == 0 || epoch != h.resolution.completed_epoch || !completion_ready(h) || !method.is_object() ||
        node(h, key.id()).kind != node_kind::Object { return; }
    let n .= node(h, receiver.id());
    if n.kind != node_kind::Object || n.initialized() || n.indexed() || find_own(h, receiver.id(), name).found ||
        op == method_op::Extended && (!info.is_object() || !mask.is_object()) ||
        op == method_op::DirectLookup && !names.is_object() ||
        mask_name.is_string() && find_own(h, receiver.id(), mask_name).found { return; }
    watch_completed(h, key.id()); watch_completed(h, slots.id());
    if op == method_op::Extended { watch_completed(h, info.id()); watch_completed(h, mask.id()); }
    if op == method_op::DirectLookup { watch_completed(h, names.id()); }
    h.name_sites[index & (protocol_blocks - 1)].method = CompletedMethod {
        epoch: epoch, key: key.id(), shape: n.shape_id(), parent: parent_tag(h, n),
        result: method.id(), op: op, arity: arity as u16 };
}
fn known_method_plan(job: Job&, op: Intrinsic, receiver: Value, key: Value, arity: i64, ordinary: bool&) -> Value {
    ordinary = false;
    let h .= job_view(job).heap;
    if arity < 1 || !key.is_object() || op == Intrinsic.Extended && !receiver.is_object() { return js_hole(); }
    let mop = if op == Intrinsic.Extended { method_op::Extended } else if op == Intrinsic.Builtin { method_op::Builtin } else { method_op::KeyMethod };
    var cache_idx: i64 = -1;
    var rshape:    u32 = 0; var rkind: i8 = 0; var ptag: u32 = no_row();
    if h.method_sites.len == method_sites_len && compiler_watches_fit(h) && h.fault == Fault.None && receiver.is_object() && arity < 16 {
        let n .= node(h, receiver.id());
        if !n.initialized() {
            ptag = parent_tag(h, n);
            if ptag != no_row() {
                rshape = n.shape_id(); rkind = n.kind;
                cache_idx = method_index(mop, key.id(), arity, rshape, ptag);
                let site .= h.method_sites[cache_idx];
                if site.epoch == h.resolution.proto_epoch && site.op == mop && site.key == key.id() &&
                    site.arity == arity && site.shape == rshape && site.kind == rkind && site.parent == ptag {
                    if (site.flags & 2) == 0 || !lexical_entry(job, h.intrinsic_keys.registry.array).found {
                        ordinary = (site.flags & 1) != 0;
                        return site.result;
                    }
                }
                if h.resolution.completed_end != 0 && rkind == node_kind::Object && !n.indexed() {
                    let hit = completed_method(job, cache_idx, mop, key.id(), arity, rshape, ptag);
                    if hit.is_object() { return hit; }
                }
            }
        }
    }
    let keys .= h.intrinsic_keys;
    var info = js_hole(); var mask = js_hole(); var mask_name = js_hole();
    if op == Intrinsic.Extended {
        info = field_value(h, key, h.intrinsic_keys.fields.info);
        mask = data_slot(h, info, keys.mask);
        mask_name = protocol_key(h, dense_slot(h, mask, 0)); let bit = dense_slot(h, mask, 1);
        let bits = data_slot(h, receiver, mask_name);
        if !bits.is_number() || !bit.is_number() || (to_uint32(bits.num()) & to_uint32(bit.num())) == 0 { return js_hole(); }
    }
    var dset:      u32 = no_row();
    var completed: u32 = 0;
    if !demand_absent(job, field_value(h, key, h.intrinsic_keys.fields.demand), receiver, dset, completed) { return js_hole(); }
    let slots = field_value(h, key, h.intrinsic_keys.fields.slots);
    if !slots.is_object() || node(h, slots.id()).kind != node_kind::Object { return js_hole(); }
    let name = protocol_key(h, object_element(h, slots.id(), arity));
    let method = if receiver.is_object() { data_slot(h, receiver, name) }
        else if receiver.is_null() || receiver.is_undefined() || primitive_lacks(h, receiver, name) { js_undefined() }
        else { js_hole() };
    if method.is_object() {
        if cache_idx >= 0 && dset != no_row() && h.fault == Fault.None &&
            !find_own(h, receiver.id(), name).found &&
            (op != Intrinsic.Extended || !find_own(h, receiver.id(), mask_name).found) {
            var ok = watch_proto(h, key.id()) && watch_proto(h, slots.id()) &&
                watch_proto(h, keys.table.id()) && watch_collection(h, h.resolution.demand_watch, dset) && watch_proto(h, set_prototype_row());
            if ok && op == Intrinsic.Extended {
                ok = info.is_object() && mask.is_object() && watch_proto(h, info.id()) && watch_proto(h, mask.id());
            }
            if ok {
                let ord = ordinary_call(h, method) && watch_proto(h, method.id()) && watch_proto(h, function_prototype_row());
                ordinary = ord;
                h.method_sites[cache_idx] = MethodSite {
                    result: method, epoch: h.resolution.proto_epoch, key: key.id(),
                    shape:  rshape, parent: ptag, arity: arity as u8,
                    op: mop, kind: rkind, flags: if ord { 1 } else { 0 } };
            }
        } else if completed != 0 && cache_idx >= 0 {
            publish_method(h, completed, cache_idx, mop, key, arity, receiver, slots, name, method, mask_name, info, mask, js_hole());
        }
        return method;
    }
    if op == Intrinsic.KeyMethod { return method; }
    if op == Intrinsic.Builtin && (method.is_null() || method.is_undefined()) &&
        no_external_method(job, key, receiver) {
        if cache_idx >= 0 && dset != no_row() && h.fault == Fault.None &&
            !find_own(h, receiver.id(), name).found &&
            watch_proto(h, key.id()) && watch_proto(h, slots.id()) &&
            watch_proto(h, keys.table.id()) && watch_collection(h, h.resolution.demand_watch, dset) && watch_proto(h, set_prototype_row()) &&
            watch_no_external(h, key) {
            h.method_sites[cache_idx] = MethodSite {
                result: js_undefined(), epoch: h.resolution.proto_epoch, key: key.id(),
                shape:  rshape, parent: ptag, arity: arity as u8,
                op: mop, kind: rkind, flags: 2 };
        }
        return js_undefined();
    }
    return js_hole();
}

// An array map compares an interned keyword by identity first and fqn
// second. Consult the keyword's method and demand gate only if the first
// identity comparison fails. A hole, overridden protocol, or getter is a miss.
fn keyword_index(job: Job&, args: const Value[:]) -> Value {
    let h .= job.heap;
    let arr = arg(args, 0); let key = arg(args, 1); let from = arg(args, 2);
    let i = if from.is_undefined() { 0 } else { number_index(from) };
    if i < 0 || !arr.is_object() || node(h, arr.id()).kind != node_kind::Array ||
        node(h, arr.id()).initialized() || !key.is_object() { return js_hole(); }
    let length: i64 = node(h, arr.id()).length;
    if length > 128 || length > node(h, arr.id()).count { return js_hole(); }
    let row .= node(h, arr.id());
    if bitmap_array(row) {
        var items: Value[..128] = [];
        for j in length { items.push(array_slot(h, row, j)); }
        return named_position(job, items, key, i);
    }
    return named_position(job, run(h, row.start, length), key, i);
}

// arrayIndexOf uses equalPair for symbols. On an ordinary symbol the
// slotWrites wrapper selects equalPairPath. Verify the actual method on
// the first nonidentical comparison, then compare the live spellings.
fn named_position(job: Job&, items: const Value[:], key: Value, start: i64) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    if data_slot(h, key, k.kind) != number(runtime_class::Symbol) { return keyword_position(job, items, key, start); }
    let spelling = data_slot(h, key, k.spelling);
    if !spelling.is_string() { return js_hole(); }
    var checked = false;
    var i = start;
    while i < items.len {
        let other = items[i];
        if other == key { return number(i); }
        if !checked {
            if field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(false) ||
                runtime_value(h, Intrinsic.SlotWrites, key) != boolean(true) ||
                field_value(h, k.sequences.hooks, h.intrinsic_keys.fields.builtin) != k.vectors.builtin_fn ||
                !k.symbol_equiv.is_object() || known_method(job, Intrinsic.Builtin, [key, k.equiv_key, number(2)]) != k.symbol_equiv ||
                !ordinary_call(h, k.symbol_equiv) { return js_hole(); }
            checked = true;
        }
        if data_slot(h, other, k.kind) != number(runtime_class::Symbol) { return js_hole(); }
        let text = data_slot(h, other, k.spelling);
        if !text.is_string() { return js_hole(); }
        if same_text(h, text, spelling) { return number(i); }
        i += 2;
    }
    return number(-1);
}

fn keyword_position(job: Job&, items: const Value[:], key: Value, start: i64) -> Value {
    let h .= job.heap;
    if runtime_value(h, Intrinsic.KeywordOf, key) != key { return js_hole(); }
    let keys .= h.intrinsic_keys; let fqn = data_slot(h, key, keys.fqn);
    if !fqn.is_string() { return js_hole(); }
    var checked = false;
    var i = start;
    while i < items.len {
        let other = items[i];
        if other.is_hole() { return js_hole(); }
        if other == key { return number(i); }
        if !checked {
            let slots = field_value(h, keys.equiv_key, h.intrinsic_keys.fields.slots);
            if !slots.is_object() || node(h, slots.id()).kind != node_kind::Object ||
                protocol_key(h, object_element(h, slots.id(), 2)) != keys.equiv ||
                data_slot(h, key, keys.equiv) != keys.keyword_equiv || !no_demand(job, keys.iequiv, key) { return js_hole(); }
            checked = true;
        }
        if !other.is_undefined() && !other.is_null() {
            let spelling = data_slot(h, other, keys.fqn);
            if !spelling.is_string() { return js_hole(); }
            if same_text(h, spelling, fqn) {
                let test = runtime_value(h, Intrinsic.KeywordOf, other);
                if test.is_hole() { return js_hole(); }
                if !test.is_undefined() { return number(i); }
            }
        }
        i += 2;
    }
    return number(-1);
}

// The compiler's brand class has one undefined private field and a
// superclass that returns its first argument. Its only observable write
// is adding that field. Keep the original class, method and prototype
// guards and commit the field only after the final check.
fn can_stamp(h: Heap&) -> bool {
    let k .= h.intrinsic_keys;
    return k.brand_id.is_symbol() && k.brand.is_object() && field_value(h, k.brand, k.fields.brand_add) == k.brand_add &&
        prototype(h, k.brand.id()) == k.parent && field_value(h, k.brand, k.fields.brand_proto) == k.instance_proto;
}
fn stamp_value(job: Job&, v: Value, test: bool) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys;
    if !k.brand_id.is_symbol() || !k.brand.is_object() { return js_hole(); }
    if test {
        if field_value(h, k.brand, k.fields.brand_has) != k.brand_has { return js_hole(); }
        if !v.is_object() { return boolean(false); }
        let i, _ = private_find(h, v, k.brand_id);
        return boolean(i >= 0);
    }
    if !v.is_object() || node(h, v.id()).kind != node_kind::Object || !node(h, v.id()).metadata(h.extras).is_undefined() ||
        !writable(job, v.id()) || !can_stamp(h) { return js_hole(); }
    set_metadata(h, v.id(), compact_link(k.brand_id));
    return js_undefined();
}
// Reader templates are private to the transport. Their only leaves are
// immutable strings. Keep the nested arrays in the registration unshared
// even when the runtime's registration method has been replaced.
recursive fn copy_reader_row(h: Heap&, v: Value, depth: i64) -> Value {
    if v.is_string() { return v; }
    if depth == 0 || !v.is_object() { return js_hole(); }
    let n = node(h, v.id());
    if n.kind != node_kind::Array || n.initialized() || n.length != n.count { return js_hole(); }
    let start = add_values(h, [], n.length);
    if start < 0 { return js_undefined(); }
    for i in n.length {
        let item = array_slot(h, n, i);
        let copied = if item.is_string() { item } else { copy_reader_row(h, item, depth - 1) };
        if copied.is_hole() || h.fault != Fault.None { return js_hole(); }
        set_slot(h, start + i, copied);
    }
    return allocate(h, Node { kind: node_kind::Array, length: n.length, start: start as u32, count: n.length });
}
fn intrinsic_result(job: Job&, op: Intrinsic, args: const Value[:]) -> Value {
    let h .= job.heap;
    let v = arg(args, 0);
    return match op {
        ReaderCopy => copy_reader_row(h, v, 3),
        Decode => boolean(decode_descriptors(job, args)),
        EnvironmentSnapshots => environment_snapshots(job, args),
        LazySequence => stamped_cell(h, h.intrinsic_keys.sequences.lazy_cell, [v, js_null(), js_null()]),
        List => stamped_list(h, args),
        Cons => cons_cell(job, args),
        Str => string_parts(job, args),
        ViewOf, IsView, LazyOf, IsLazy, ChunkedConsOf, IsChunkedCons, ChunkOf, IsMapTransient, TransientSetOf, IsTransientCell, IsTransient, IsAtomCell, QueueHas, RecordTypeOf, IsTypeValue => runtime_value(h, op, v),
        HashChars, HashNamed, HashInt, MixCollectionHash => compiler_hash(job, op, args),
        HashNodeFind => find_hash_entry(job, args),
        DirectCount => stored_count(job, v),
        TestCounted, TestSequential, TestSeq, TestMap, TestSet, TestVector, TestList, TestColl, TestMapEntry, TestChunkedSeq => predicate(job, op, v),
        Implements, Satisfies => protocol_test(job, op, args),
        DefaultAtom => new_atom(job, args),
        Deref => deref_atom(job, v),
        AtomRead => if !field_value(h, h.intrinsic_keys.slot_first, h.intrinsic_keys.fields.on).is_hole() { deref_atom(job, v) } else { js_hole() },
        SameItems => boolean(compare_vectors(job, v, arg(args, 1)) == boolean(true)),
        Equal => if args.len < 2 { boolean(true) } else if args.len == 2 { compare_pair(job, v, args[1]) } else { js_hole() },
        EqualPair => compare_pair(job, v, arg(args, 1)),
        NotStructural => boolean(not_structural(h, v, arg(args, 1))),
        HashOrdered => vector_items_hash(job, v),
        HashPath => direct_hash(job, v, true),
        Hash => direct_hash(job, v, false),
        ReduceVector => reduce_vector(job, args),
        FoldRange => fold_range(job, args),
        PushTail => push_tail(job, args),
        EditIntegerMap => edit_integer_map(job, args),
        AppendOne => if args.len == 2 { append_one(job, v, args[1]) } else { js_hole() },
        VectorConj => append_vector(job, args),
        Meta, MetaSlot, MetaOf, PreservedMeta => collection_meta(job, op, v),
        ResetAtom => simple_reset(job, args),
        LazyStep, LazyRealized => forced_value(h, op, v),
        VectorNth => indexed_vector(h, v, arg(args, 1)),
        VectorFromArray => vector_from_items(job, v, arg(args, 1)),
        HashNodeAssoc => trie_assoc(job, args),
        VisitTrie => boolean(visit_trie(job, v, arg(args, 1))),
        BuildTrie => build_trie(job, args),
        Nth => indexed_item(job, args),
        FixedOne, FixedTwo => fixed_callback(h, v, if op == Intrinsic.FixedOne { 0 } else { 1 }),
        IsReduced => reduced_test(h, v),
        CallOne, CallTwo, ReducePath => js_hole(),
        ReadyRoot => ready_root(h, args),
        Demanded => boolean(args.len == 4 && completed_demand(h, args[0], args[1], args[2], args[3])),
        ReduceChunk => reduce_chunk(h, args),
        ChunkItem => chunk_item(h, args),
        Encode, EncodePairs => encode_descriptors(job, args, op == Intrinsic.EncodePairs),
        Stamp, Stamped => stamp_value(job, v, op == Intrinsic.Stamped),
        Get => direct_lookup(job, args),
        Seq, First, Rest, Next => js_hole(),
        Keyword => existing_keyword(h, v, arg(args, 1)),
        KeywordOf, SymbolOf, VectorStore, HoldsVector, IsEntry, MapOf, CellOf, IsCell, RuntimeKind, SlotWrites => runtime_value(h, op, v),
        OwnedKind => if v.is_number() { if class_index(v) < 0 { boolean(false) } else { dense_slot(h, h.intrinsic_keys.owned, class_index(v)) } } else { js_hole() },
        KindIn => kind_bits(args),
        Extended, Builtin, KeyMethod => known_method(job, op, args),
        ArrayIndex => keyword_index(job, args),
        MapCall, VectorCall, Lookup, SwapAtom, CoreMethod, NthPath, CountPath, ConjPath, None => js_hole(),
    };
}
// A call can finish inside invoke_direct even at the end of a slice.
// Only unregistered closures always pay for a bytecode activation.
inline fn bytecode_only(h: const Heap&, closure: Value) -> bool {
    return closure.id() >= h.intrinsics.len || h.intrinsics[closure.id()] == Intrinsic.None;
}
let max_intrinsic_args = 9;
fn run_intrinsic(owner: Job&, op: Intrinsic, callee: Value, receiver: Value, first: i64, base: i64) -> bool {
    let job .= owner_ref(owner); let h .= job.heap;
    if !job.inline_calls || h.fault != Fault.None ||
        job.frames.len + 16 >= h.limits.frames || job.locals.len + job.operands.len + 1024 >= h.limits.stack ||
        job.operands.len - first > max_intrinsic_args { return false; }
    if op == Intrinsic.Seq || op == Intrinsic.First || op == Intrinsic.Rest || op == Intrinsic.Next {
        return invoke_sequence(job, op, first, base);
    }
    if op == Intrinsic.MapCall || op == Intrinsic.Lookup || op == Intrinsic.VectorCall {
        return callable_lookup(job, op, receiver, first, base);
    }
    if op == Intrinsic.SwapAtom { return forward_swap(job, first, base); }
    if op == Intrinsic.CallOne || op == Intrinsic.CallTwo { return forward_callback(job, op, first, base); }
    if op == Intrinsic.ReducePath { return forward_walk(job, first, base); }
    if op == Intrinsic.CoreMethod || op == Intrinsic.NthPath || op == Intrinsic.CountPath || op == Intrinsic.ConjPath {
        return forward_dispatch(job, op, callee, first, base);
    }
    let result = intrinsic_result(job, op, job.operands[first..]);
    if result.is_hole() || h.fault != Fault.None { return false; }
    job.operands.resize(base);
    job.operands.push(result);
    return true;
}
inline fn try_intrinsic(job: Job&, callee: Value, receiver: Value, first: i64, base: i64) -> bool {
    let h .= job.heap;
    if callee.id() >= h.intrinsics.len { return false; }
    let op = h.intrinsics[callee.id()];
    if op == Intrinsic.None { return false; }
    return run_intrinsic(job, op, callee, receiver, first, base);
}

// Record lookup functions are instantiated per type. Discover their
// captures from representative closures created by the same compiler.
// Never assume a source order or capture number, even across builds.
fn bound_value(h: const Heap&, fn_value: Value, i: i64) -> Value {
    if !fn_value.is_object() || i < 0 { return js_hole(); }
    let n .= node(h, fn_value.id());
    if n.kind != node_kind::Closure || i >= n.count { return js_hole(); }
    let v = slot(h, n.start + i);
    return if v.is_object() && node(h, v.id()).kind == node_kind::Binding { trace_cell(h, v) } else { v };
}
fn capture_slot(h: const Heap&, closure: Value, sentinel: Value, delegate: bool) -> i64 {
    if !closure.is_object() || node(h, closure.id()).kind != node_kind::Closure { return -1; }
    var result: i64 = -1;
    for i in node(h, closure.id()).count {
        let v = bound_value(h, closure, i);
        if (if delegate { v.is_string() } else { v == sentinel }) {
            if result != -1 { return -1; }
            result = i;
        }
    }
    return result;
}
fn same_template(h: const Heap&, a: Value, b: Value) -> bool {
    return a.is_object() && b.is_object() && node(h, a.id()).kind == node_kind::Closure &&
        node(h, b.id()).kind == node_kind::Closure && node(h, a.id()).function == node(h, b.id()).function;
}
// Only a real Map with its original (possibly inherited) data method can
// answer without running JS. A cache miss may require mutation, so resume
// in the source function before any read that could be observable.
fn cached_mapping(h: Heap&, table: Value, key: Value) -> Value {
    if !is_collection(h, table, collection::Map) || key.is_hole() ||
        !ordinary_map_get(h, table) { return js_hole(); }
    let k = canonical_key(key); let row = mapped_row(h, table, k);
    return if row < 0 { js_hole() } else { slot(h, node(h, table.id()).start + row * entry_stride(collection::Map) + 1) };
}
fn record_field(h: Heap&, method: Value, obj: Value, key: Value, arity: i64) -> Value {
    let k .= h.intrinsic_keys;
    var f = method;
    if arity == 2 {
        if !same_template(h, f, k.example2) { return js_hole(); }
        let name = protocol_key(h, bound_value(h, f, k.name_slot));
        f = data_slot(h, obj, name);
    }
    if !same_template(h, f, k.example3) { return js_hole(); }
    let owner = bound_value(h, f, k.type_slot);
    let pos = cached_mapping(h, data_slot(h, owner, k.field_index), key);
    let i = number_index(pos);
    if i < 0 { return js_hole(); }
    let members = data_slot(h, owner, k.members);
    let field = trace_key(h, dense_slot(h, members, i));
    if !field.is_string() || index(h, field) >= 0 { return js_hole(); }
    let own = find_own(h, obj.id(), field);
    return if own.found && !own.value.is_accessor() { own.value } else { js_hole() };
}
// Only the two successful, already-initialized lookup paths are folded.
// Retain the dynamic method, protocol, method.call, element and descriptor
// checks. In particular a non-built-in Map.get or Set.has is observable.
fn direct_lookup(job: Job&, args: const Value[:]) -> Value {
    let h .= job_view(job).heap;
    if args.len != 2 && args.len != 3 { return js_hole(); }
    let obj = args[0]; let key = args[1];
    if !obj.is_object() || node(h, obj.id()).kind != node_kind::Object { return js_hole(); }
    let k .= h.intrinsic_keys; let resolved = k.lookup_key;
    let kind = class_index(data_slot(h, obj, k.kind));
    if kind != runtime_class::ArrayMap && kind != runtime_class::Record { return js_hole(); }
    if field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(false) || data_slot(h, k.op_paths, k.get) != k.get_path { return js_hole(); }
    var method = js_hole();
    var cache_idx: i64 = -1;
    var rshape:    u32 = 0; var ptag: u32 = no_row();
    let onode .= node(h, obj.id());
    if h.method_sites.len == method_sites_len && compiler_watches_fit(h) && h.fault == Fault.None && !onode.initialized() && resolved.is_object() {
        ptag = parent_tag(h, onode);
        if ptag != no_row() {
            rshape = onode.shape_id();
            cache_idx = method_index(method_op::DirectLookup, resolved.id(), args.len, rshape, ptag);
            let site .= h.method_sites[cache_idx];
            if site.epoch == h.resolution.proto_epoch && site.op == method_op::DirectLookup && site.key == resolved.id() &&
                site.arity == args.len && site.shape == rshape && site.kind == node_kind::Object && site.parent == ptag {
                method = site.result;
            } else if h.resolution.completed_end != 0 && !onode.indexed() {
                method = completed_method(job, cache_idx, method_op::DirectLookup, resolved.id(), args.len, rshape, ptag);
                if method.is_object() && !ordinary_call(h, method) { return js_hole(); }
            }
        }
    }
    if method.is_hole() {
        let mask_name = protocol_key(h, field_value(h, resolved, h.intrinsic_keys.fields.mask));
        let bits = data_slot(h, obj, mask_name);
        let bit = field_value(h, resolved, k.fields.bit);
        if !bits.is_number() || !bit.is_number() || (to_uint32(bits.num()) & to_uint32(bit.num())) == 0 { return js_hole(); }
        let names_map = field_value(h, k.table, k.fields.names);
        let protocol = cached_mapping(h, names_map, field_value(h, resolved, k.fields.key));
        var dset:      u32 = no_row();
        var completed: u32 = 0;
        if !demand_absent(job, protocol, obj, dset, completed) { return js_hole(); }
        let slots = field_value(h, resolved, h.intrinsic_keys.fields.slots);
        if !slots.is_object() || node(h, slots.id()).kind != node_kind::Object { return js_hole(); }
        let name = protocol_key(h, object_element(h, slots.id(), args.len));
        method = data_slot(h, obj, name);
        if !ordinary_call(h, method) { return js_hole(); }
        if cache_idx >= 0 && dset != no_row() && method.is_object() && h.fault == Fault.None &&
            !find_own(h, obj.id(), mask_name).found && !find_own(h, obj.id(), name).found &&
            names_map.is_object() && watch_proto(h, resolved.id()) && watch_proto(h, slots.id()) &&
            watch_proto(h, k.table.id()) && watch_collection(h, h.resolution.demand_watch, dset) && watch_proto(h, set_prototype_row()) &&
            watch_proto(h, method.id()) && watch_proto(h, function_prototype_row()) &&
            watch_collection(h, h.resolution.names_watch, names_map.id()) && watch_proto(h, map_prototype_row()) {
            h.method_sites[cache_idx] = MethodSite {
                result: method, epoch: h.resolution.proto_epoch, key: resolved.id(),
                shape:  rshape, parent: ptag, arity: args.len as u8,
                op: method_op::DirectLookup, kind: node_kind::Object, flags: 1 };
        } else if completed != 0 && cache_idx >= 0 {
            publish_method(h, completed, cache_idx, method_op::DirectLookup, resolved, args.len, obj,
                slots, name, method, mask_name, js_hole(), js_hole(), names_map);
        }
    }
    var result = js_hole();
    if kind == runtime_class::ArrayMap {
        if method != (if args.len == 2 { k.array2 } else { k.array3 }) { return js_hole(); }
        let a = data_slot(h, obj, k.array); let pos = keyword_index(job, [a, key]);
        if !pos.is_number() { return js_hole(); }
        result = if pos.num() >= 0 { dense_slot(h, a, pos.num() as i64 + 1) } else if args.len == 2 { js_null() } else { args[2] };
    } else { result = record_field(h, method, obj, key, args.len); }
    return if result == k.no_branch { js_hole() } else { result };
}

// The bridge has already tested the private stamp, the cycle set and the
// quotas. A null metadata field differs from an own undefined field: the
// latter must still be visited, including its error. Inherited fields and
// accessors are checked before taking the ordinary keyword/symbol path.
fn absent_or_null(h: Heap&, obj: Value, key: Value) -> bool {
    // data_slot also accepts chains through arrays, functions and
    // collections. Its negative result cannot prove this object-only walk.
    var v = obj;
    for _ in 4 {
        if !v.is_object() || node(h, v.id()).kind != node_kind::Object { return false; }
        let found = find_own(h, v.id(), key);
        if found.found { return found.value.is_null(); }
        v = prototype(h, v.id());
        if v.is_null() { return true; }
    }
    return false;
}
// The sequence operations all consult the installed protocol methods.
// Forward data-field reads only for the actual implementations held in
// this realm, after checking the same mask, demand gate and call method.
struct SequenceKeys {
    lazy_cell:  Value = js_hole(), cons_cell: Value = js_hole(), seq_protocol: Value = js_hole(),
    seq_key:    Value = js_hole(), first_key: Value = js_hole(), rest_key: Value = js_hole(), next_key: Value = js_hole(),
    hooks:      Value = js_hole(), program_method: Value = js_hole(), extended: Value = js_hole(),
    index:      Value = js_hole(), empty: Value = js_hole(), self_seq: Value = js_hole(),
    cell_seq:   Value = js_hole(), empty_seq: Value = js_hole(), view_seq: Value = js_hole(),
    cell_first: Value = js_hole(), empty_first: Value = js_hole(), view_first: Value = js_hole(),
    list_rest:  Value = js_hole(), cell_rest: Value = js_hole(), empty_rest: Value = js_hole(),
    list_next:  Value = js_hole(), empty_next: Value = js_hole(),
}
fn sequence_keys(h: Heap&, table: Value) -> SequenceKeys {
    return SequenceKeys {
        lazy_cell:  binding(h, table, "LazySeqCell"), cons_cell: binding(h, table, "ConsCell"), seq_protocol: binding(h, table, "seqProtocol"),
        seq_key:    binding(h, table, "seqKey"), first_key: binding(h, table, "firstKey"), rest_key: binding(h, table, "restKey"), next_key: binding(h, table, "nextKey"),
        hooks:      binding(h, table, "protocolHooks"), program_method: key_named(h, "programMethod"), extended: binding(h, table, "extendedMethod"),
        index:      key_named(h, "i$LKEY"), empty: binding(h, table, "emptyList"), self_seq: binding(h, table, "selfSeqSlot"),
        cell_seq:   binding(h, table, "cellSeqSlot"), empty_seq: binding(h, table, "emptySeqSlot"), view_seq: binding(h, table, "viewSeqSlot"),
        cell_first: binding(h, table, "cellFirstSlot"), empty_first: binding(h, table, "emptyFirstSlot"), view_first: binding(h, table, "viewFirstSlot"),
        list_rest:  binding(h, table, "listRestSlot"), cell_rest: binding(h, table, "cellRestSlot"), empty_rest: binding(h, table, "emptyRestSlot"),
        list_next:  binding(h, table, "listNextSlot"), empty_next: binding(h, table, "emptyNextSlot"),
    };
}
// Some sequence methods (notably lazy sequences) must run JavaScript.
// Once the live protocol slot and .call have been proved, enter that
// exact method once with the receiver as its sole argument. Its body
// still owns realization, nested dispatch and any observable effects.
fn invoke_sequence(job: Job&, op: Intrinsic, first: i64, base: i64) -> bool {
    let v = arg(job.operands[first..], 0);
    var method = js_hole();
    let result = sequence_result(job, op, v, method);
    if job.heap.fault != Fault.None { return false; }
    if !result.is_hole() {
        job.operands.resize(base);
        job.operands.push(result);
        return true;
    }
    if !method.is_object() || method.id() >= job.heap.intrinsics.len ||
        node(job.heap, method.id()).kind != node_kind::Closure { return false; }
    if enter_closure(job, method, v, [v], false, base) { job.operands.resize(base); }
    return true;
}
// Non-calling probes used to recognize canonical runtime methods.
fn sequence_result(job: Job&, op: Intrinsic, v: Value) -> Value {
    var method = js_hole();
    return sequence_result(job, op, v, method);
}
fn sequence_result(job: Job&, op: Intrinsic, v: Value, resolved: Value&) -> Value {
    let h .= job.heap;
    let k .= h.intrinsic_keys; let s .= k.sequences;
    if v.is_null() || v.is_undefined() { return if op == Intrinsic.Rest { s.empty } else { js_null() }; }
    if !v.is_object() || node(h, v.id()).kind != node_kind::Object || field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(false) ||
        runtime_value(h, Intrinsic.SlotWrites, v) != boolean(true) || field_value(h, s.hooks, h.intrinsic_keys.fields.program) != s.extended { return js_hole(); }
    let key = match op { Seq => s.seq_key, First => s.first_key, Rest => s.rest_key, _ => s.next_key };
    let method = known_ordinary_method(job, Intrinsic.Extended, v, key, 1);
    if !method.is_object() { return js_hole(); }
    resolved = method;
    if method == s.empty_seq || method == s.empty_first || method == s.empty_next { return js_null(); }
    if method == s.empty_rest { return s.empty; }
    if method == s.cell_seq || method == s.self_seq { return v; }
    if method == s.cell_first { return data_slot(h, v, k.descriptors.first); }
    if method == s.list_next || method == s.list_rest {
        let n = data_slot(h, v, k.descriptors.length);
        if n.is_hole() { return js_hole(); }
        if n.is_number() && n.num() == 1 { return if method == s.list_next { js_null() } else { s.empty }; }
        return data_slot(h, v, k.descriptors.rest);
    }
    if method == s.cell_rest {
        let value = data_slot(h, v, k.descriptors.rest);
        return if value.is_null() || value.is_undefined() { s.empty } else { value };
    }
    if method == k.vectors.vector_seq || method == k.vectors.view_next || method == k.vectors.view_rest {
        return vector_view(h, v, method);
    }
    if method == s.view_seq || method == s.view_first {
        let a = data_slot(h, v, k.array); let i = number_index(data_slot(h, v, s.index));
        if i < 0 || !a.is_object() || node(h, a.id()).kind != node_kind::Array { return js_hole(); }
        if i >= node(h, a.id()).length { return js_null(); }
        return if method == s.view_seq { v } else { dense_slot(h, a, i) };
    }
    return js_hole();
}

// Only the ordinary Cons branch can skip conversion of the tail. A
// nil tail makes a list, and a non-ISeq tail must go through JS seq.
fn cons_cell(job: Job&, args: const Value[:]) -> Value {
    let h .= job.heap; let k .= h.intrinsic_keys; let s .= k.sequences;
    let kind = arg(args, 2); let tail = arg(args, 1);
    if !tail.is_object() || !kind.is_undefined() && (!kind.is_string() || !key_is(h, kind, "cons")) ||
        field_value(h, k.slot_first, h.intrinsic_keys.fields.on) != boolean(false) ||
        !k.vectors.impl.is_object() || field_value(h, s.hooks, k.fields.hooks_impl) != k.vectors.impl ||
        protocol_test(job, Intrinsic.Implements, [s.seq_protocol, tail, boolean(false)]) != boolean(true) { return js_hole(); }
    return stamped_cell(h, s.cons_cell, [arg(args, 0), tail]);
}

// strOne uses template conversion for a number. Other non-string values
// can read String, consult a protocol or call user conversion hooks.
fn string_part(h: Heap&, v: Value) -> Value {
    if v.is_string() { return v; }
    if v.is_number() { return to_string(h, v); }
    if v.is_null() || v.is_undefined() { return key_named(h, ""); }
    return js_hole();
}
fn string_parts(job: Job&, args: const Value[:]) -> Value {
    if args.len == 1 { return string_part(job.heap, args[0]); }
    if args.len > 9 { return js_hole(); }
    for v in args {
        if !v.is_string() && !v.is_number() && !v.is_null() && !v.is_undefined() { return js_hole(); }
    }
    var pieces: Value[..9] = [];
    for v in args {
        let s = string_part(job.heap, v);
        if !s.is_string() { return js_hole(); }
        pieces.push(s);
    }
    return concat_pieces(job, pieces);
}
