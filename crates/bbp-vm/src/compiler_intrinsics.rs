// Emitted from crates/big-boy-pants-js/src/compiler_intrinsics.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(u8)]
#[derive(Clone, Copy, PartialEq)]
pub enum Intrinsic {
    None,
    Equal,
    TestCounted,
    TestSequential,
    TestSeq,
    TestMap,
    TestSet,
    TestVector,
    TestList,
    TestColl,
    TestMapEntry,
    TestChunkedSeq,
    EqualPair,
    AppendOne,
    ReaderCopy,
    NotStructural,
    FoldRange,
    ReduceVector,
    PushTail,
    EditIntegerMap,
    Hash,
    MapCall,
    VectorCall,
    Lookup,
    VectorFromArray,
    LazySequence,
    Cons,
    List,
    Str,
    EncodePairs,
    DirectCount,
    SwapAtom,
    AtomRead,
    HashNodeAssoc,
    VisitTrie,
    BuildTrie,
    Nth,
    CallOne,
    CallTwo,
    FixedOne,
    FixedTwo,
    IsReduced,
    ReducePath,
    Meta,
    MetaSlot,
    MetaOf,
    PreservedMeta,
    ResetAtom,
    LazyRealized,
    LazyStep,
    VectorNth,
    CoreMethod,
    NthPath,
    CountPath,
    ConjPath,
    VectorConj,
    SameItems,
    HashOrdered,
    HashPath,
    DefaultAtom,
    Deref,
    HashChars,
    HashNamed,
    HashInt,
    MixCollectionHash,
    HashNodeFind,
    Implements,
    Satisfies,
    ViewOf,
    IsView,
    LazyOf,
    IsLazy,
    ChunkedConsOf,
    IsChunkedCons,
    ChunkOf,
    IsMapTransient,
    TransientSetOf,
    IsTransientCell,
    IsTransient,
    IsAtomCell,
    QueueHas,
    RecordTypeOf,
    IsTypeValue,
    Decode,
    ReadyRoot,
    Demanded,
    ReduceChunk,
    ChunkItem,
    Encode,
    Seq,
    First,
    Rest,
    Next,
    Stamp,
    Stamped,
    Get,
    Keyword,
    KeywordOf,
    SymbolOf,
    VectorStore,
    HoldsVector,
    IsEntry,
    MapOf,
    CellOf,
    IsCell,
    RuntimeKind,
    OwnedKind,
    KindIn,
    SlotWrites,
    Extended,
    Builtin,
    KeyMethod,
    ArrayIndex,
    EnvironmentSnapshots,
}
unsafe impl bbp_rt::Pod for Intrinsic {}
impl bbp_rt::GooseDisplay for Intrinsic {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Intrinsic::None => b"Intrinsic.None",
            Intrinsic::Equal => b"Intrinsic.Equal",
            Intrinsic::TestCounted => b"Intrinsic.TestCounted",
            Intrinsic::TestSequential => b"Intrinsic.TestSequential",
            Intrinsic::TestSeq => b"Intrinsic.TestSeq",
            Intrinsic::TestMap => b"Intrinsic.TestMap",
            Intrinsic::TestSet => b"Intrinsic.TestSet",
            Intrinsic::TestVector => b"Intrinsic.TestVector",
            Intrinsic::TestList => b"Intrinsic.TestList",
            Intrinsic::TestColl => b"Intrinsic.TestColl",
            Intrinsic::TestMapEntry => b"Intrinsic.TestMapEntry",
            Intrinsic::TestChunkedSeq => b"Intrinsic.TestChunkedSeq",
            Intrinsic::EqualPair => b"Intrinsic.EqualPair",
            Intrinsic::AppendOne => b"Intrinsic.AppendOne",
            Intrinsic::ReaderCopy => b"Intrinsic.ReaderCopy",
            Intrinsic::NotStructural => b"Intrinsic.NotStructural",
            Intrinsic::FoldRange => b"Intrinsic.FoldRange",
            Intrinsic::ReduceVector => b"Intrinsic.ReduceVector",
            Intrinsic::PushTail => b"Intrinsic.PushTail",
            Intrinsic::EditIntegerMap => b"Intrinsic.EditIntegerMap",
            Intrinsic::Hash => b"Intrinsic.Hash",
            Intrinsic::MapCall => b"Intrinsic.MapCall",
            Intrinsic::VectorCall => b"Intrinsic.VectorCall",
            Intrinsic::Lookup => b"Intrinsic.Lookup",
            Intrinsic::VectorFromArray => b"Intrinsic.VectorFromArray",
            Intrinsic::LazySequence => b"Intrinsic.LazySequence",
            Intrinsic::Cons => b"Intrinsic.Cons",
            Intrinsic::List => b"Intrinsic.List",
            Intrinsic::Str => b"Intrinsic.Str",
            Intrinsic::EncodePairs => b"Intrinsic.EncodePairs",
            Intrinsic::DirectCount => b"Intrinsic.DirectCount",
            Intrinsic::SwapAtom => b"Intrinsic.SwapAtom",
            Intrinsic::AtomRead => b"Intrinsic.AtomRead",
            Intrinsic::HashNodeAssoc => b"Intrinsic.HashNodeAssoc",
            Intrinsic::VisitTrie => b"Intrinsic.VisitTrie",
            Intrinsic::BuildTrie => b"Intrinsic.BuildTrie",
            Intrinsic::Nth => b"Intrinsic.Nth",
            Intrinsic::CallOne => b"Intrinsic.CallOne",
            Intrinsic::CallTwo => b"Intrinsic.CallTwo",
            Intrinsic::FixedOne => b"Intrinsic.FixedOne",
            Intrinsic::FixedTwo => b"Intrinsic.FixedTwo",
            Intrinsic::IsReduced => b"Intrinsic.IsReduced",
            Intrinsic::ReducePath => b"Intrinsic.ReducePath",
            Intrinsic::Meta => b"Intrinsic.Meta",
            Intrinsic::MetaSlot => b"Intrinsic.MetaSlot",
            Intrinsic::MetaOf => b"Intrinsic.MetaOf",
            Intrinsic::PreservedMeta => b"Intrinsic.PreservedMeta",
            Intrinsic::ResetAtom => b"Intrinsic.ResetAtom",
            Intrinsic::LazyRealized => b"Intrinsic.LazyRealized",
            Intrinsic::LazyStep => b"Intrinsic.LazyStep",
            Intrinsic::VectorNth => b"Intrinsic.VectorNth",
            Intrinsic::CoreMethod => b"Intrinsic.CoreMethod",
            Intrinsic::NthPath => b"Intrinsic.NthPath",
            Intrinsic::CountPath => b"Intrinsic.CountPath",
            Intrinsic::ConjPath => b"Intrinsic.ConjPath",
            Intrinsic::VectorConj => b"Intrinsic.VectorConj",
            Intrinsic::SameItems => b"Intrinsic.SameItems",
            Intrinsic::HashOrdered => b"Intrinsic.HashOrdered",
            Intrinsic::HashPath => b"Intrinsic.HashPath",
            Intrinsic::DefaultAtom => b"Intrinsic.DefaultAtom",
            Intrinsic::Deref => b"Intrinsic.Deref",
            Intrinsic::HashChars => b"Intrinsic.HashChars",
            Intrinsic::HashNamed => b"Intrinsic.HashNamed",
            Intrinsic::HashInt => b"Intrinsic.HashInt",
            Intrinsic::MixCollectionHash => b"Intrinsic.MixCollectionHash",
            Intrinsic::HashNodeFind => b"Intrinsic.HashNodeFind",
            Intrinsic::Implements => b"Intrinsic.Implements",
            Intrinsic::Satisfies => b"Intrinsic.Satisfies",
            Intrinsic::ViewOf => b"Intrinsic.ViewOf",
            Intrinsic::IsView => b"Intrinsic.IsView",
            Intrinsic::LazyOf => b"Intrinsic.LazyOf",
            Intrinsic::IsLazy => b"Intrinsic.IsLazy",
            Intrinsic::ChunkedConsOf => b"Intrinsic.ChunkedConsOf",
            Intrinsic::IsChunkedCons => b"Intrinsic.IsChunkedCons",
            Intrinsic::ChunkOf => b"Intrinsic.ChunkOf",
            Intrinsic::IsMapTransient => b"Intrinsic.IsMapTransient",
            Intrinsic::TransientSetOf => b"Intrinsic.TransientSetOf",
            Intrinsic::IsTransientCell => b"Intrinsic.IsTransientCell",
            Intrinsic::IsTransient => b"Intrinsic.IsTransient",
            Intrinsic::IsAtomCell => b"Intrinsic.IsAtomCell",
            Intrinsic::QueueHas => b"Intrinsic.QueueHas",
            Intrinsic::RecordTypeOf => b"Intrinsic.RecordTypeOf",
            Intrinsic::IsTypeValue => b"Intrinsic.IsTypeValue",
            Intrinsic::Decode => b"Intrinsic.Decode",
            Intrinsic::ReadyRoot => b"Intrinsic.ReadyRoot",
            Intrinsic::Demanded => b"Intrinsic.Demanded",
            Intrinsic::ReduceChunk => b"Intrinsic.ReduceChunk",
            Intrinsic::ChunkItem => b"Intrinsic.ChunkItem",
            Intrinsic::Encode => b"Intrinsic.Encode",
            Intrinsic::Seq => b"Intrinsic.Seq",
            Intrinsic::First => b"Intrinsic.First",
            Intrinsic::Rest => b"Intrinsic.Rest",
            Intrinsic::Next => b"Intrinsic.Next",
            Intrinsic::Stamp => b"Intrinsic.Stamp",
            Intrinsic::Stamped => b"Intrinsic.Stamped",
            Intrinsic::Get => b"Intrinsic.Get",
            Intrinsic::Keyword => b"Intrinsic.Keyword",
            Intrinsic::KeywordOf => b"Intrinsic.KeywordOf",
            Intrinsic::SymbolOf => b"Intrinsic.SymbolOf",
            Intrinsic::VectorStore => b"Intrinsic.VectorStore",
            Intrinsic::HoldsVector => b"Intrinsic.HoldsVector",
            Intrinsic::IsEntry => b"Intrinsic.IsEntry",
            Intrinsic::MapOf => b"Intrinsic.MapOf",
            Intrinsic::CellOf => b"Intrinsic.CellOf",
            Intrinsic::IsCell => b"Intrinsic.IsCell",
            Intrinsic::RuntimeKind => b"Intrinsic.RuntimeKind",
            Intrinsic::OwnedKind => b"Intrinsic.OwnedKind",
            Intrinsic::KindIn => b"Intrinsic.KindIn",
            Intrinsic::SlotWrites => b"Intrinsic.SlotWrites",
            Intrinsic::Extended => b"Intrinsic.Extended",
            Intrinsic::Builtin => b"Intrinsic.Builtin",
            Intrinsic::KeyMethod => b"Intrinsic.KeyMethod",
            Intrinsic::ArrayIndex => b"Intrinsic.ArrayIndex",
            Intrinsic::EnvironmentSnapshots => b"Intrinsic.EnvironmentSnapshots",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct IntrinsicKeys {
    pub fields: crate::compiler_fields::CompilerFields,
    pub map_cell: crate::compiler_trie::MapCellKeys,
    pub walk: crate::compiler_reduce::WalkKeys,
    pub folds: crate::compiler_folds::FoldKeys,
    pub comparison: crate::compiler_comparison::ComparisonKeys,
    pub trie: crate::compiler_trie::TrieKeys,
    pub routing_shape: u32,
    pub paths: crate::compiler_values::ValuePathKeys,
    pub dispatch: crate::compiler_dispatch::DispatchKeys,
    pub vectors: crate::compiler_vector::VectorKeys,
    pub atoms: crate::compiler_atom::AtomKeys,
    pub hashing: crate::compiler_hash::HashKeys,
    pub cells: CellKeys,
    pub registry: crate::compiler_registry::RegistryKeys,
    pub chunks: crate::compiler_chunks::ChunkKeys,
    pub imports: crate::descriptor_import::ImportKeys,
    pub descriptors: crate::descriptor_export::DescriptorKeys,
    pub sequences: SequenceKeys,
    pub equiv_key: crate::value::Value,
    pub callable_values: crate::value::Value,
    pub identifier: crate::value::Value,
    pub name: crate::value::Value,
    pub keyword: crate::value::Value,
    pub symbol: crate::value::Value,
    pub meta: crate::value::Value,
    pub brand: crate::value::Value,
    pub brand_has: crate::value::Value,
    pub brand_add: crate::value::Value,
    pub brand_id: crate::value::Value,
    pub parent: crate::value::Value,
    pub instance_proto: crate::value::Value,
    pub add: crate::value::Value,
    pub prototype_name: crate::value::Value,
    pub lookup_key: crate::value::Value,
    pub example2: crate::value::Value,
    pub example3: crate::value::Value,
    pub type_slot: i64,
    pub name_slot: i64,
    pub array2: crate::value::Value,
    pub array3: crate::value::Value,
    pub slot_first: crate::value::Value,
    pub op_paths: crate::value::Value,
    pub get_path: crate::value::Value,
    pub no_branch: crate::value::Value,
    pub method_names: crate::value::Value,
    pub field_index: crate::value::Value,
    pub members: crate::value::Value,
    pub call_key: crate::value::Value,
    pub on: crate::value::Value,
    pub key: crate::value::Value,
    pub bit: crate::value::Value,
    pub table: crate::value::Value,
    pub keywords: crate::value::Value,
    pub owned: crate::value::Value,
    pub kind: crate::value::Value,
    pub fqn: crate::value::Value,
    pub spelling: crate::value::Value,
    pub count: crate::value::Value,
    pub array: crate::value::Value,
    pub cell: crate::value::Value,
    pub get: crate::value::Value,
    pub has: crate::value::Value,
    pub extended: crate::value::Value,
    pub info: crate::value::Value,
    pub mask: crate::value::Value,
    pub demand: crate::value::Value,
    pub slots: crate::value::Value,
    pub iequiv: crate::value::Value,
    pub equiv: crate::value::Value,
    pub keyword_equiv: crate::value::Value,
    pub symbol_equiv: crate::value::Value,
}
unsafe impl bbp_rt::Pod for IntrinsicKeys {}
impl Default for IntrinsicKeys {
    fn default() -> Self {
        Self {
            fields: crate::compiler_fields::CompilerFields { on: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, builtin: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, program: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, extended: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, names: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, info: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, demand: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, slots: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, mask: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, key: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, bit: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, brand_add: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, brand_has: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, brand_proto: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, global_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, global_object: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, global_math: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, array_is_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, array_from: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, math_imul: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, hooks_impl: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, hooks_ext: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, hooks_pred: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, pred_slot: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, hooks_satisfies: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, root_proxy: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, reg: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, demand_host: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, proto_slice: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, proto_ctor: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, proto_push: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: (((-(1i64))) as i64), }, call: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, get: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, has: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, },
            map_cell: crate::compiler_trie::MapCellKeys { ctor: crate::value::js_hole(), proto: crate::value::js_hole(), brand: crate::value::js_hole(), parent: crate::value::js_hole(), instance: crate::value::js_hole(), identity: crate::value::js_hole(), shape: 0u32, nil_key: crate::value::js_hole(), },
            walk: crate::compiler_reduce::WalkKeys { entry: [crate::value::js_hole(); 2i64 as usize], vector: [crate::value::js_hole(); 2i64 as usize], fixed: [crate::value::js_hole(); 2i64 as usize], fn_call: crate::value::js_hole(), sequence: crate::value::js_hole(), walk: crate::value::js_hole(), integer: crate::value::js_hole(), reduced: crate::value::js_hole(), slots: crate::value::js_hole(), },
            folds: crate::compiler_folds::FoldKeys { mapper: crate::value::js_hole(), filter: crate::value::js_hole(), inc: crate::value::js_hole(), dec: crate::value::js_hole(), identity: crate::value::js_hole(), odd: crate::value::js_hole(), even: crate::value::js_hole(), zero: crate::value::js_hole(), positive: crate::value::js_hole(), negative: crate::value::js_hole(), integer: crate::value::js_hole(), numeric: crate::value::js_hole(), fn_name: crate::value::js_hole(), nan: crate::value::js_hole(), parse_int: crate::value::js_hole(), parse_float: crate::value::js_hole(), },
            comparison: crate::compiler_comparison::ComparisonKeys { pair_name: crate::value::js_hole(), path: crate::value::js_hole(), date: crate::value::js_hole(), count_key: crate::value::js_hole(), count_path: crate::value::js_hole(), counted: crate::value::js_hole(), equiv: crate::value::js_hole(), sequences: crate::value::js_hole(), sequential_test: crate::value::js_hole(), counted_test: crate::value::js_hole(), satisfies_fn: crate::value::js_hole(), v_count: crate::value::js_hole(), a_count: crate::value::js_hole(), m_count: crate::value::js_hole(), seq_key: crate::value::js_hole(), satisfies: crate::value::js_hole(), sets_has: crate::value::js_hole(), uuids: crate::value::js_hole(), uuids_has: crate::value::js_hole(), vars: crate::value::js_hole(), vars_has: crate::value::js_hole(), queues: crate::value::js_hole(), queues_has: crate::value::js_hole(), compared: crate::value::js_hole(), compared_key: crate::value::js_hole(), named: crate::value::js_hole(), named_key: crate::value::js_hole(), },
            trie: crate::compiler_trie::TrieKeys { put: crate::value::js_hole(), writer: crate::value::js_hole(), example: crate::value::js_hole(), capacity: crate::value::js_hole(), count: crate::value::js_hole(), bitmap: crate::value::js_hole(), array: crate::value::js_hole(), edit: crate::value::js_hole(), dead: crate::value::js_hole(), persistent: crate::value::js_hole(), old: crate::value::js_hole(), entry: crate::value::js_hole(), literal: crate::value::js_hole(), example_entry: crate::value::js_hole(), value: crate::value::js_hole(), },
            routing_shape: 0u32,
            paths: crate::compiler_values::ValuePathKeys { meta_slot: crate::value::js_hole(), extension: crate::value::js_hole(), meta_key: crate::value::js_hole(), watches: crate::value::js_hole(), method_name: crate::value::js_hole(), },
            dispatch: crate::compiler_dispatch::DispatchKeys { get_key: crate::value::js_hole(), get_val: crate::value::js_hole(), maps: crate::value::js_hole(), sets: crate::value::js_hole(), maps_has: crate::value::js_hole(), sets_get: crate::value::js_hole(), array_lookup: crate::value::js_hole(), hash_lookup: crate::value::js_hole(), array_key: crate::value::js_hole(), hash_key: crate::value::js_hole(), arities: (((-(1i64))) as i64), resolved: (((-(1i64))) as i64), nth: crate::value::js_hole(), count: crate::value::js_hole(), conj: crate::value::js_hole(), from: crate::value::js_hole(), native: crate::value::js_hole(), external: crate::value::js_hole(), external_key: crate::value::js_hole(), cell: crate::value::js_hole(), dispatcher: crate::value::js_hole(), size: crate::value::js_hole(), default_name: crate::value::js_hole(), null_name: crate::value::js_hole(), bool_name: crate::value::js_hole(), array_name: crate::value::js_hole(), },
            vectors: crate::compiler_vector::VectorKeys { conj_method: crate::value::js_hole(), hash_seq: crate::value::js_hole(), hash_seq_key: crate::value::js_hole(), indexed: crate::value::js_hole(), flat_set: crate::value::js_hole(), array_map: crate::value::js_hole(), hash_map: crate::value::js_hole(), view_rest: crate::value::js_hole(), sub: crate::value::js_hole(), shift: crate::value::js_hole(), root: crate::value::js_hole(), vector_seq: crate::value::js_hole(), view_next: crate::value::js_hole(), hash_method: crate::value::js_hole(), hash_test: crate::value::js_hole(), hash_path: crate::value::js_hole(), map_hash: crate::value::js_hole(), named_hash: crate::value::js_hole(), vector_hash: crate::value::js_hole(), set_hash: crate::value::js_hole(), impl_: crate::value::js_hole(), builtin_fn: crate::value::js_hole(), native_hash: crate::value::js_hole(), caller: crate::value::js_hole(), hash: crate::value::js_hole(), stored: crate::value::js_hole(), implements_key: crate::value::js_hole(), builtin: crate::value::js_hole(), number_ctor: crate::value::js_hole(), floor: crate::value::js_hole(), finite: crate::value::js_hole(), safe_integer: crate::value::js_hole(), includes: crate::value::js_hole(), hash_name: crate::value::js_hole(), mask_name: crate::value::js_hole(), marker_name: crate::value::js_hole(), arity_two: crate::value::js_hole(), minimum: crate::value::js_hole(), editor: crate::value::js_hole(), },
            atoms: crate::compiler_atom::AtomKeys { ctor: crate::value::js_hole(), array_map: crate::value::js_hole(), map_proto: crate::value::js_hole(), empty_map: crate::value::js_hole(), loadable: crate::value::js_hole(), hooks: crate::value::js_hole(), is_loadable: crate::value::js_hole(), atom_proto: crate::value::js_hole(), key: crate::value::js_hole(), method: crate::value::js_hole(), builtin_fn: crate::value::js_hole(), meta: crate::value::js_hole(), validator: crate::value::js_hole(), instance_test: crate::value::js_hole(), builtin: crate::value::js_hole(), slot: crate::value::js_hole(), update: [crate::value::js_hole(); 3i64 as usize], },
            hashing: crate::compiler_hash::HashKeys { pred: crate::value::js_hole(), slot: crate::value::js_hole(), drop: crate::value::js_hole(), map_test: crate::value::js_hole(), set_test: crate::value::js_hole(), vector_test: crate::value::js_hole(), list_test: crate::value::js_hole(), coll_test: crate::value::js_hole(), entry_test: crate::value::js_hole(), chunked_test: crate::value::js_hole(), entry: crate::value::js_hole(), named: crate::value::js_hole(), multi_fns: crate::value::js_hole(), multi_has: crate::value::js_hole(), sentinel: crate::value::js_hole(), math: crate::value::js_hole(), imul: crate::value::js_hole(), char_code_at: crate::value::js_hole(), entry_kind: crate::value::js_hole(), protocol_name: crate::value::js_hole(), native: crate::value::js_hole(), kinds: crate::value::js_hole(), marker: crate::value::js_hole(), },
            cells: CellKeys { indexed_seq: crate::value::js_hole(), indexed_class: crate::value::js_hole(), lazy_fn: crate::value::js_hole(), sequence: crate::value::js_hole(), chunk: crate::value::js_hole(), state: crate::value::js_hole(), atom_state: crate::value::js_hole(), record: crate::value::js_hole(), view: crate::value::js_hole(), indexed: crate::value::js_hole(), cell: crate::value::js_hole(), i: crate::value::js_hole(), vec: crate::value::js_hole(), base: crate::value::js_hole(), chunked: crate::value::js_hole(), },
            registry: crate::compiler_registry::RegistryKeys { names: crate::value::js_hole(), reg: crate::value::js_hole(), demand: crate::value::js_hole(), ctor: crate::value::js_hole(), array: crate::value::js_hole(), is_array: crate::value::js_hole(), object_type: crate::value::js_hole(), at: crate::value::js_hole(), unit: crate::value::js_hole(), bundle: crate::value::js_hole(), once: crate::value::js_hole(), state: crate::value::js_hole(), ready: crate::value::js_hole(), root_proxy: crate::value::js_hole(), overlay: crate::value::js_hole(), products: crate::value::js_hole(), group: crate::value::js_hole(), order: crate::value::js_hole(), frontier: crate::value::js_hole(), cursor: crate::value::js_hole(), reads: crate::value::js_hole(), epoch: crate::value::js_hole(), result: crate::value::js_hole(), },
            chunks: crate::compiler_chunks::ChunkKeys { chunk_type: crate::value::js_hole(), cons_type: crate::value::js_hole(), chunk_class: crate::value::js_hole(), cons_class: crate::value::js_hole(), comparisons: crate::value::js_hole(), count: crate::value::js_hole(), nth: crate::value::js_hole(), drop: crate::value::js_hole(), first: crate::value::js_hole(), rest: crate::value::js_hole(), next: crate::value::js_hole(), sum: crate::value::js_hole(), difference: crate::value::js_hole(), product: crate::value::js_hole(), quotient: crate::value::js_hole(), off: crate::value::js_hole(), end: crate::value::js_hole(), step: crate::value::js_hole(), hash: crate::value::js_hole(), chunk: crate::value::js_hole(), more: crate::value::js_hole(), seq_key: crate::value::js_hole(), next_key: crate::value::js_hole(), first_key: crate::value::js_hole(), rest_key: crate::value::js_hole(), nth_key: crate::value::js_hole(), count_key: crate::value::js_hole(), drop_key: crate::value::js_hole(), },
            imports: crate::descriptor_import::ImportKeys { pop: crate::value::js_hole(), set_method: crate::value::js_hole(), environment: crate::value::js_hole(), character: crate::value::js_hole(), set_tag: crate::value::js_hole(), regex: crate::value::js_hole(), instant: crate::value::js_hole(), uuid: crate::value::js_hole(), queue: crate::value::js_hole(), js_array: crate::value::js_hole(), js_object: crate::value::js_hole(), slash: crate::value::js_hole(), slice: crate::value::js_hole(), generated: crate::value::js_hole(), symbol: crate::value::js_hole(), vector: crate::value::js_hole(), list: crate::value::js_hole(), empty: crate::value::js_hole(), },
            descriptors: crate::descriptor_export::DescriptorKeys { nil: crate::value::js_hole(), boolean_tag: crate::value::js_hole(), number_tag: crate::value::js_hole(), string_tag: crate::value::js_hole(), vector: crate::value::js_hole(), list: crate::value::js_hole(), cons: crate::value::js_hole(), map: crate::value::js_hole(), tail: crate::value::js_hole(), first: crate::value::js_hole(), rest: crate::value::js_hole(), length: crate::value::js_hole(), push: crate::value::js_hole(), remove: crate::value::js_hole(), next: crate::value::js_hole(), object_ctor: crate::value::js_hole(), same: crate::value::js_hole(), active: crate::value::js_hole(), peak: crate::value::js_hole(), maximum: crate::value::js_hole(), filter: crate::value::js_hole(), weak_set: crate::value::js_hole(), entry: crate::value::js_hole(), item: crate::value::js_hole(), hash: crate::value::js_hole(), },
            sequences: SequenceKeys { lazy_cell: crate::value::js_hole(), cons_cell: crate::value::js_hole(), seq_protocol: crate::value::js_hole(), seq_key: crate::value::js_hole(), first_key: crate::value::js_hole(), rest_key: crate::value::js_hole(), next_key: crate::value::js_hole(), hooks: crate::value::js_hole(), program_method: crate::value::js_hole(), extended: crate::value::js_hole(), index: crate::value::js_hole(), empty: crate::value::js_hole(), self_seq: crate::value::js_hole(), cell_seq: crate::value::js_hole(), empty_seq: crate::value::js_hole(), view_seq: crate::value::js_hole(), cell_first: crate::value::js_hole(), empty_first: crate::value::js_hole(), view_first: crate::value::js_hole(), list_rest: crate::value::js_hole(), cell_rest: crate::value::js_hole(), empty_rest: crate::value::js_hole(), list_next: crate::value::js_hole(), empty_next: crate::value::js_hole(), },
            equiv_key: crate::value::js_hole(),
            callable_values: crate::value::js_hole(),
            identifier: crate::value::js_hole(),
            name: crate::value::js_hole(),
            keyword: crate::value::js_hole(),
            symbol: crate::value::js_hole(),
            meta: crate::value::js_hole(),
            brand: crate::value::js_hole(),
            brand_has: crate::value::js_hole(),
            brand_add: crate::value::js_hole(),
            brand_id: crate::value::js_hole(),
            parent: crate::value::js_hole(),
            instance_proto: crate::value::js_hole(),
            add: crate::value::js_hole(),
            prototype_name: crate::value::js_hole(),
            lookup_key: crate::value::js_hole(),
            example2: crate::value::js_hole(),
            example3: crate::value::js_hole(),
            type_slot: (((-(1i64))) as i64),
            name_slot: (((-(1i64))) as i64),
            array2: crate::value::js_hole(),
            array3: crate::value::js_hole(),
            slot_first: crate::value::js_hole(),
            op_paths: crate::value::js_hole(),
            get_path: crate::value::js_hole(),
            no_branch: crate::value::js_hole(),
            method_names: crate::value::js_hole(),
            field_index: crate::value::js_hole(),
            members: crate::value::js_hole(),
            call_key: crate::value::js_hole(),
            on: crate::value::js_hole(),
            key: crate::value::js_hole(),
            bit: crate::value::js_hole(),
            table: crate::value::js_hole(),
            keywords: crate::value::js_hole(),
            owned: crate::value::js_hole(),
            kind: crate::value::js_hole(),
            fqn: crate::value::js_hole(),
            spelling: crate::value::js_hole(),
            count: crate::value::js_hole(),
            array: crate::value::js_hole(),
            cell: crate::value::js_hole(),
            get: crate::value::js_hole(),
            has: crate::value::js_hole(),
            extended: crate::value::js_hole(),
            info: crate::value::js_hole(),
            mask: crate::value::js_hole(),
            demand: crate::value::js_hole(),
            slots: crate::value::js_hole(),
            iequiv: crate::value::js_hole(),
            equiv: crate::value::js_hole(),
            keyword_equiv: crate::value::js_hole(),
            symbol_equiv: crate::value::js_hole(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct CellKeys {
    pub indexed_seq: crate::value::Value,
    pub indexed_class: crate::value::Value,
    pub lazy_fn: crate::value::Value,
    pub sequence: crate::value::Value,
    pub chunk: crate::value::Value,
    pub state: crate::value::Value,
    pub atom_state: crate::value::Value,
    pub record: crate::value::Value,
    pub view: crate::value::Value,
    pub indexed: crate::value::Value,
    pub cell: crate::value::Value,
    pub i: crate::value::Value,
    pub vec: crate::value::Value,
    pub base: crate::value::Value,
    pub chunked: crate::value::Value,
}
unsafe impl bbp_rt::Pod for CellKeys {}
impl Default for CellKeys {
    fn default() -> Self {
        Self {
            indexed_seq: crate::value::js_hole(),
            indexed_class: crate::value::js_hole(),
            lazy_fn: crate::value::js_hole(),
            sequence: crate::value::js_hole(),
            chunk: crate::value::js_hole(),
            state: crate::value::js_hole(),
            atom_state: crate::value::js_hole(),
            record: crate::value::js_hole(),
            view: crate::value::js_hole(),
            indexed: crate::value::js_hole(),
            cell: crate::value::js_hole(),
            i: crate::value::js_hole(),
            vec: crate::value::js_hole(),
            base: crate::value::js_hole(),
            chunked: crate::value::js_hole(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct SequenceKeys {
    pub lazy_cell: crate::value::Value,
    pub cons_cell: crate::value::Value,
    pub seq_protocol: crate::value::Value,
    pub seq_key: crate::value::Value,
    pub first_key: crate::value::Value,
    pub rest_key: crate::value::Value,
    pub next_key: crate::value::Value,
    pub hooks: crate::value::Value,
    pub program_method: crate::value::Value,
    pub extended: crate::value::Value,
    pub index: crate::value::Value,
    pub empty: crate::value::Value,
    pub self_seq: crate::value::Value,
    pub cell_seq: crate::value::Value,
    pub empty_seq: crate::value::Value,
    pub view_seq: crate::value::Value,
    pub cell_first: crate::value::Value,
    pub empty_first: crate::value::Value,
    pub view_first: crate::value::Value,
    pub list_rest: crate::value::Value,
    pub cell_rest: crate::value::Value,
    pub empty_rest: crate::value::Value,
    pub list_next: crate::value::Value,
    pub empty_next: crate::value::Value,
}
unsafe impl bbp_rt::Pod for SequenceKeys {}
impl Default for SequenceKeys {
    fn default() -> Self {
        Self {
            lazy_cell: crate::value::js_hole(),
            cons_cell: crate::value::js_hole(),
            seq_protocol: crate::value::js_hole(),
            seq_key: crate::value::js_hole(),
            first_key: crate::value::js_hole(),
            rest_key: crate::value::js_hole(),
            next_key: crate::value::js_hole(),
            hooks: crate::value::js_hole(),
            program_method: crate::value::js_hole(),
            extended: crate::value::js_hole(),
            index: crate::value::js_hole(),
            empty: crate::value::js_hole(),
            self_seq: crate::value::js_hole(),
            cell_seq: crate::value::js_hole(),
            empty_seq: crate::value::js_hole(),
            view_seq: crate::value::js_hole(),
            cell_first: crate::value::js_hole(),
            empty_first: crate::value::js_hole(),
            view_first: crate::value::js_hole(),
            list_rest: crate::value::js_hole(),
            cell_rest: crate::value::js_hole(),
            empty_rest: crate::value::js_hole(),
            list_next: crate::value::js_hole(),
            empty_next: crate::value::js_hole(),
        }
    }
}

pub const runtime_class__Vector: i64 = 1i64;
pub const runtime_class__Entry: i64 = 3i64;
pub const runtime_class__TransientVector: i64 = 4i64;
pub const runtime_class__IndexedSeq: i64 = 5i64;
pub const runtime_class__ChunkedSeq: i64 = 6i64;
pub const runtime_class__LastView: i64 = 11i64;
pub const runtime_class__List: i64 = 12i64;
pub const runtime_class__EmptyList: i64 = 13i64;
pub const runtime_class__Cons: i64 = 14i64;
pub const runtime_class__Lazy: i64 = 16i64;
pub const runtime_class__ChunkedCons: i64 = 17i64;
pub const runtime_class__Chunk: i64 = 18i64;
pub const runtime_class__Keyword: i64 = 20i64;
pub const runtime_class__Symbol: i64 = 21i64;
pub const runtime_class__ArrayMap: i64 = 28i64;
pub const runtime_class__HashMap: i64 = 29i64;
pub const runtime_class__TreeMap: i64 = 30i64;
pub const runtime_class__TransientArrayMap: i64 = 31i64;
pub const runtime_class__TransientHashMap: i64 = 32i64;
pub const runtime_class__Set: i64 = 33i64;
pub const runtime_class__TransientSet: i64 = 34i64;
pub const runtime_class__Reduced: i64 = 35i64;
pub const runtime_class__Queue: i64 = 36i64;
pub const runtime_class__Atom: i64 = 38i64;
pub const runtime_class__Program: i64 = 64i64;
pub const runtime_class__Record: i64 = 65i64;
pub const max_intrinsic_args: i64 = 9i64;

#[inline]
pub fn data_slot(h: &mut crate::source_vm::Heap, mut receiver: crate::value::Value, mut key: crate::value::Value) -> crate::value::Value {
    if (!(crate::value::is_string(key)) || !(crate::value::is_object(receiver))) {
        return crate::value::js_hole();
    }
    if ((((h.proto_sites).len() as i64) == 8192i64) && (h.fault == crate::source_vm::Fault::None)) {
        let n = crate::source_vm::node(&*(h), ((crate::value::id(receiver)) as i64));
        let shape: u32 = crate::source_vm::shape_id(n);
        if ((!(crate::source_vm::initialized(n)) && (n.kind != 22i8)) && (shape < 16777216u32)) {
            let kw: u32 = crate::value::sid(key);
            let ptag: u32 = crate::source_vm::parent_tag(&*(h), n);
            let idx: i64 = crate::source_vm::proto_index(shape, ptag, kw);
            let site = bbp_rt::idx_nobc(&(h.proto_sites)[..], (idx) as usize);
            if (site.key == kw) {
                if ((site.shape_meta == crate::source_vm::proto_meta(shape, 1u8, n.kind)) && (site.epoch == h.resolution.cache_epoch)) {
                    let v: crate::value::Value = crate::source_vm::shaped_value(&*(h), n, (site.aux) as i64);
                    return if crate::value::is_accessor(v) {
                        crate::value::js_hole()
                    } else { v };
                }
                if (((site.epoch == h.resolution.proto_epoch) && (site.aux == ptag)) && ((site.shape_meta == crate::source_vm::proto_meta(shape, 2u8, n.kind)) || (site.shape_meta == crate::source_vm::proto_meta(shape, 3u8, n.kind)))) {
                    return site.value;
                }
            }
            return data_slot_slow(h, receiver, key, idx, ptag);
        }
    }
    return { let _a2 = crate::value::no_row(); data_slot_slow(h, receiver, key, -1i64, _a2) };
}

#[cold]
#[inline(never)]
pub fn data_slot_slow(h: &mut crate::source_vm::Heap, mut receiver: crate::value::Value, mut key: crate::value::Value, idx: i64, ptag: u32) -> crate::value::Value {
    let rnode: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(h), _a0) });
    let mut cacheable: bool = (idx >= 0i64);
    let mut kw: u32 = crate::value::sid(key);
    let mut v: crate::value::Value = receiver;
    let mut watched: bool = true;
    for hop in 0i64..(4i64) {
        let mut o: u32 = crate::value::id(v);
        let n: crate::source_vm::Node = *(crate::source_vm::node(&*(h), ((o) as i64)));
        let mut kind: i8 = n.kind;
        if (((((kind != 0i8) && (kind != 1i8)) && (kind != 35i8)) && (kind != 2i8)) && (kind != 4i8)) {
            return crate::value::js_hole();
        }
        if (((kind == 2i8) && crate::source_vm::lazy_function(&*(h), ((o) as i64))) && ((key == h.intrinsic_keys.hashing.protocol_name) || (key == h.intrinsic_keys.prototype_name))) {
            return crate::value::js_hole();
        }
        if ((hop > 0i64) && !(crate::source_vm::watch_proto(h, ((o) as i64)))) {
            watched = false;
        }
        if ((!(crate::source_vm::initialized(&n)) && (((h.shape_sites_cache).len() as i64) == 4096i64)) && (h.fault == crate::source_vm::Fault::None)) {
            if (crate::source_vm::shape_id(&n) != 0u32) {
                let mut w: i64 = ((kw) as i64);
                let site: &mut crate::source_vm::ShapeSite = &mut h.shape_sites_cache[(crate::source_vm::shape_index(((crate::source_vm::shape_id(&n)) as i64), w)) as usize];
                let mut position: i64 = -1i64;
                if ((site.shape == crate::source_vm::shape_id(&n)) && (site.key == w)) {
                    position = (((site.count) as i64)).wrapping_sub(1i64);
                } else {
                    let (mut row, _) = { let _a1 = ((crate::source_vm::shape_id(&n)) as i64); crate::source_vm::shape_find(h, _a1, key) };
                    position = row;
                }
                if (position >= 0i64) {
                    let mut value: crate::value::Value = crate::source_vm::shaped_value(&*(h), &n, position);
                    if crate::value::is_accessor(value) {
                        return crate::value::js_hole();
                    }
                    if cacheable {
                        if (hop == 0i64) {
                            { let _a2 = crate::source_vm::ProtoSite { value: crate::value::js_hole(), epoch: h.resolution.cache_epoch, shape_meta: crate::source_vm::proto_meta(crate::source_vm::shape_id(&rnode), 1u8, rnode.kind), key: kw, aux: ((position) as u32), }; store_proto_site(h, idx, _a2) };
                        } else if (watched && (ptag != crate::value::no_row())) {
                            { let _a3 = crate::source_vm::ProtoSite { value: value, epoch: h.resolution.proto_epoch, shape_meta: crate::source_vm::proto_meta(crate::source_vm::shape_id(&rnode), 2u8, rnode.kind), key: kw, aux: ptag, }; store_proto_site(h, idx, _a3) };
                        }
                    }
                    return value;
                }
            }
        } else {
            let mut p: crate::source_vm::Own = crate::source_vm::find_own(h, ((o) as i64), key);
            if p.found {
                if crate::value::is_accessor(p.value) {
                    return crate::value::js_hole();
                }
                if (((cacheable && (hop > 0i64)) && watched) && (ptag != crate::value::no_row())) {
                    { let _a4 = crate::source_vm::ProtoSite { value: p.value, epoch: h.resolution.proto_epoch, shape_meta: crate::source_vm::proto_meta(crate::source_vm::shape_id(&rnode), 2u8, rnode.kind), key: kw, aux: ptag, }; store_proto_site(h, idx, _a4) };
                }
                return p.value;
            }
        }
        v = match crate::source_vm::parent_link(&n, &(h.extras)[..]) {
            crate::source_vm::NodeLink::Object { row: p__row, } => {
                struct _Payload { row: u32, }
                let p = _Payload { row: p__row, };
                crate::value::object(((p.row) as i64))
            },
            crate::source_vm::NodeLink::Empty => crate::realm::kind_prototype(&*(h), ((o) as i64)),
            crate::source_vm::NodeLink::Null => crate::value::js_null(),
            _ => crate::value::js_hole(),
        };
        if !(crate::value::is_object(v)) {
            if crate::value::is_null(v) {
                if ((cacheable && watched) && (ptag != crate::value::no_row())) {
                    { let _a5 = crate::source_vm::ProtoSite { value: crate::value::js_undefined(), epoch: h.resolution.proto_epoch, shape_meta: crate::source_vm::proto_meta(crate::source_vm::shape_id(&rnode), 3u8, rnode.kind), key: kw, aux: ptag, }; store_proto_site(h, idx, _a5) };
                }
                return crate::value::js_undefined();
            }
            return crate::value::js_hole();
        }
    }
    return crate::value::js_hole();
}

pub fn store_proto_site(h: &mut crate::source_vm::Heap, idx: i64, mut entry: crate::source_vm::ProtoSite) {
    if ((idx >= 0i64) && (idx < ((h.proto_sites).len() as i64))) {
        h.proto_sites[(idx) as usize] = entry;
    }
}

#[inline(always)]
pub fn dense_slot(h: &crate::source_vm::Heap, mut a: crate::value::Value, i: i64) -> crate::value::Value {
    if (!(crate::value::is_object(a)) || (i < 0i64)) {
        return crate::value::js_hole();
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(h, _a0) });
    if ((((n.kind != 1i8) || crate::source_vm::initialized(&n)) || (i >= ((n.count) as i64))) || (i >= ((n.length) as i64))) {
        return crate::value::js_hole();
    }
    return crate::source_vm::array_slot(h, &n, i);
}

#[inline(always)]
pub fn builtin_slot(h: &crate::source_vm::Heap, mut v: crate::value::Value, mut b: crate::realm::Builtin) -> bool {
    return ((crate::value::is_object(v) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a0) }.kind == 4i8)) && crate::realm::builtin_code_is({ let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a1) }.function, b));
}

pub fn cached_mapping(h: &mut crate::source_vm::Heap, mut table: crate::value::Value, mut key: crate::value::Value) -> crate::value::Value {
    if ((!(crate::collections::is_collection(&*(h), table, 0i64)) || crate::value::is_hole(key)) || !(crate::compiler_fields::ordinary_map_get(h, table))) {
        return crate::value::js_hole();
    }
    let mut k: crate::value::Value = crate::collections::canonical_key(key);
    let mut row: i64 = mapped_row(h, table, k);
    return if (row < 0i64) {
        crate::value::js_hole()
    } else { { let _a0 = (((({ let _a1 = ((crate::value::id(table)) as i64); crate::source_vm::node(&*(h), _a1) }.start) as i64)).wrapping_add((row).wrapping_mul(crate::collections::entry_stride(0i64)))).wrapping_add(1i64); crate::source_vm::slot(&*(h), _a0) } };
}

pub fn mapped_row(h: &mut crate::source_vm::Heap, mut table: crate::value::Value, mut key: crate::value::Value) -> i64 {
    let mut o: u32 = crate::value::id(table);
    if ((((h.dictionary_sites).len() as i64) != 4096i64) || (!(crate::value::is_object(key)) && !(crate::value::is_string(key)))) {
        return { let _a0 = crate::collections::entry_hash(&*(h), key); crate::collections::find_entry(&*(h), ((o) as i64), key, _a0) };
    }
    let mut w: i64 = if crate::value::is_object(key) {
        ((crate::value::id(key)) as i64)
    } else { ((crate::value::sid(key)) as i64) };
    let mut index: i64 = crate::source_vm::shape_index(w, ((o) as i64));
    let mut hint: u32 = h.dictionary_sites[(index) as usize];
    let map: crate::source_vm::Node = *(crate::source_vm::node(&*(h), ((o) as i64)));
    if ((hint < map.function) && { let _a1 = { let _a2 = (((map.start) as i64)).wrapping_add((((hint) as i64)).wrapping_mul(crate::collections::entry_stride(0i64))); crate::source_vm::slot(&*(h), _a2) }; crate::collections::same_entry_key(&*(h), _a1, key) }) {
        return ((hint) as i64);
    }
    let mut pos: i64 = { let _a3 = crate::collections::entry_hash(&*(h), key); crate::collections::find_entry(&*(h), ((o) as i64), key, _a3) };
    if (pos >= 0i64) {
        { let _ix4 = (index) as usize; let _rhs5 = ((pos) as u32); h.dictionary_sites[_ix4] = _rhs5; }
    }
    return pos;
}

#[inline(always)]
pub fn compiler_watches_fit(h: &crate::source_vm::Heap) -> bool {
    return (((h.nodes).len() as i64) <= (h.resolution.watch_words).wrapping_mul(64i64));
}

pub fn can_stamp(h: &mut crate::source_vm::Heap) -> bool {
    
    return ((((crate::value::is_symbol(h.intrinsic_keys.brand_id) && crate::value::is_object(h.intrinsic_keys.brand)) && ({ let _a0 = h.intrinsic_keys.brand; let _a1: crate::compiler_fields::FieldPosition = *(&h.intrinsic_keys.fields.brand_add); crate::compiler_fields::field_value(h, _a0, &_a1) } == h.intrinsic_keys.brand_add)) && ({ let _a2 = ((crate::value::id(h.intrinsic_keys.brand)) as i64); crate::realm::prototype(&*(h), _a2) } == h.intrinsic_keys.parent)) && ({ let _a3 = h.intrinsic_keys.brand; let _a4: crate::compiler_fields::FieldPosition = *(&h.intrinsic_keys.fields.brand_proto); crate::compiler_fields::field_value(h, _a3, &_a4) } == h.intrinsic_keys.instance_proto));
}

#[inline(always)]
pub fn bytecode_only(h: &crate::source_vm::Heap, mut closure: crate::value::Value) -> bool {
    return ((((crate::value::id(closure)) as i64) >= ((h.intrinsics).len() as i64)) || (h.intrinsics[(crate::value::id(closure)) as usize] == Intrinsic::None));
}

#[inline(always)]
pub fn try_intrinsic(job: &mut crate::source_vm::Job<'_>, mut callee: crate::value::Value, mut receiver: crate::value::Value, first: i64, base: i64) -> bool {
    
    if (((crate::value::id(callee)) as i64) >= ((job.heap.intrinsics).len() as i64)) {
        return false;
    }
    let mut op: Intrinsic = job.heap.intrinsics[(crate::value::id(callee)) as usize];
    if (op == Intrinsic::None) {
        return false;
    }
    return run_intrinsic(job, op, callee, receiver, first, base);
}

pub fn run_intrinsic(owner: &mut crate::source_vm::Job<'_>, mut op: Intrinsic, mut callee: crate::value::Value, mut receiver: crate::value::Value, first: i64, base: i64) -> bool {
    
    
    if ((((!(owner.inline_calls) || (owner.heap.fault != crate::source_vm::Fault::None)) || ((((owner.frames).len() as i64)).wrapping_add(16i64) >= owner.heap.limits.frames)) || (((((owner.locals).len() as i64)).wrapping_add(((owner.operands).len() as i64))).wrapping_add(1024i64) >= owner.heap.limits.stack)) || ((((owner.operands).len() as i64)).wrapping_sub(first) > 9i64)) {
        return false;
    }
    if ((((op == Intrinsic::Seq) || (op == Intrinsic::First)) || (op == Intrinsic::Rest)) || (op == Intrinsic::Next)) {
        return invoke_sequence(owner, op, first, base);
    }
    if (((op == Intrinsic::MapCall) || (op == Intrinsic::Lookup)) || (op == Intrinsic::VectorCall)) {
        return crate::compiler_dispatch::callable_lookup(owner, op, receiver, first, base);
    }
    if (op == Intrinsic::SwapAtom) {
        return crate::compiler_atom::forward_swap(owner, first, base);
    }
    if ((op == Intrinsic::CallOne) || (op == Intrinsic::CallTwo)) {
        return crate::compiler_reduce::forward_callback(owner, op, first, base);
    }
    if (op == Intrinsic::ReducePath) {
        return crate::compiler_reduce::forward_walk(owner, first, base);
    }
    if ((((op == Intrinsic::CoreMethod) || (op == Intrinsic::NthPath)) || (op == Intrinsic::CountPath)) || (op == Intrinsic::ConjPath)) {
        return crate::compiler_dispatch::forward_dispatch(owner, op, callee, first, base);
    }
    let _args = bbp_rt::SmallSlice::<_, 8>::from_slice(&(owner.operands)[(first) as usize..]);
    let mut result: crate::value::Value = intrinsic_result(owner, op, &_args[..]);
    if (crate::value::is_hole(result) || (owner.heap.fault != crate::source_vm::Fault::None)) {
        return false;
    }
    (owner.operands).truncate_checked((base) as usize);
    (owner.operands).push(result);
    return true;
}

pub fn invoke_sequence(job: &mut crate::source_vm::Job<'_>, mut op: Intrinsic, first: i64, base: i64) -> bool {
    let mut v: crate::value::Value = crate::realm::arg(&(job.operands)[(first) as usize..], 0i64);
    let mut method: crate::value::Value = crate::value::js_hole();
    let mut result: crate::value::Value = sequence_result__ref_Job_Intrinsic(job, op, v, &mut method);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if !(crate::value::is_hole(result)) {
        (job.operands).truncate_checked((base) as usize);
        (job.operands).push(result);
        return true;
    }
    if ((!(crate::value::is_object(method)) || (((crate::value::id(method)) as i64) >= ((job.heap.intrinsics).len() as i64))) || ({ let _a0 = ((crate::value::id(method)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 2i8)) {
        return false;
    }
    if { let _a1: [crate::value::Value; 1] = [v]; let _a2 = crate::value::js_undefined(); crate::source_vm::enter_closure(job, method, v, &_a1[..], false, base, _a2) } {
        (job.operands).truncate_checked((base) as usize);
    }
    return true;
}

pub fn sequence_result__ref_Job_Intrinsic(job: &mut crate::source_vm::Job<'_>, mut op: Intrinsic, mut v: crate::value::Value, resolved: &mut crate::value::Value) -> crate::value::Value {
    
    
    
    if (crate::value::is_null(v) || crate::value::is_undefined(v)) {
        return if (op == Intrinsic::Rest) {
            job.heap.intrinsic_keys.sequences.empty
        } else { crate::value::js_null() };
    }
    if ((((!(crate::value::is_object(v)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) || ({ let _a1 = job.heap.intrinsic_keys.slot_first; let _a2: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a1, &_a2) } != crate::value::boolean(false))) || ({ let _a3 = Intrinsic::SlotWrites; runtime_value(job.heap, _a3, v) } != crate::value::boolean(true))) || ({ let _a4 = job.heap.intrinsic_keys.sequences.hooks; let _a5: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.program); crate::compiler_fields::field_value(job.heap, _a4, &_a5) } != job.heap.intrinsic_keys.sequences.extended)) {
        return crate::value::js_hole();
    }
    let mut key: crate::value::Value = match op {
        Intrinsic::Seq => job.heap.intrinsic_keys.sequences.seq_key,
        Intrinsic::First => job.heap.intrinsic_keys.sequences.first_key,
        Intrinsic::Rest => job.heap.intrinsic_keys.sequences.rest_key,
        _ => job.heap.intrinsic_keys.sequences.next_key,
    };
    let mut method: crate::value::Value = { let _a6 = Intrinsic::Extended; known_ordinary_method(job, _a6, v, key, 1i64) };
    if !(crate::value::is_object(method)) {
        return crate::value::js_hole();
    }
    *resolved = method;
    if (((method == job.heap.intrinsic_keys.sequences.empty_seq) || (method == job.heap.intrinsic_keys.sequences.empty_first)) || (method == job.heap.intrinsic_keys.sequences.empty_next)) {
        return crate::value::js_null();
    }
    if (method == job.heap.intrinsic_keys.sequences.empty_rest) {
        return job.heap.intrinsic_keys.sequences.empty;
    }
    if ((method == job.heap.intrinsic_keys.sequences.cell_seq) || (method == job.heap.intrinsic_keys.sequences.self_seq)) {
        return v;
    }
    if (method == job.heap.intrinsic_keys.sequences.cell_first) {
        return { let _a7 = job.heap.intrinsic_keys.descriptors.first; data_slot(job.heap, v, _a7) };
    }
    if ((method == job.heap.intrinsic_keys.sequences.list_next) || (method == job.heap.intrinsic_keys.sequences.list_rest)) {
        let mut n: crate::value::Value = { let _a8 = job.heap.intrinsic_keys.descriptors.length; data_slot(job.heap, v, _a8) };
        if crate::value::is_hole(n) {
            return crate::value::js_hole();
        }
        if (crate::value::is_number(n) && (crate::value::num(n) == 1.0f64)) {
            return if (method == job.heap.intrinsic_keys.sequences.list_next) {
                crate::value::js_null()
            } else { job.heap.intrinsic_keys.sequences.empty };
        }
        return { let _a9 = job.heap.intrinsic_keys.descriptors.rest; data_slot(job.heap, v, _a9) };
    }
    if (method == job.heap.intrinsic_keys.sequences.cell_rest) {
        let mut value: crate::value::Value = { let _a10 = job.heap.intrinsic_keys.descriptors.rest; data_slot(job.heap, v, _a10) };
        return if (crate::value::is_null(value) || crate::value::is_undefined(value)) {
            job.heap.intrinsic_keys.sequences.empty
        } else { value };
    }
    if (((method == job.heap.intrinsic_keys.vectors.vector_seq) || (method == job.heap.intrinsic_keys.vectors.view_next)) || (method == job.heap.intrinsic_keys.vectors.view_rest)) {
        return crate::compiler_vector::vector_view(job.heap, v, method);
    }
    if ((method == job.heap.intrinsic_keys.sequences.view_seq) || (method == job.heap.intrinsic_keys.sequences.view_first)) {
        let mut a: crate::value::Value = { let _a11 = job.heap.intrinsic_keys.array; data_slot(job.heap, v, _a11) };
        let mut i: i64 = crate::source_vm::number_index({ let _a12 = job.heap.intrinsic_keys.sequences.index; data_slot(job.heap, v, _a12) });
        if (((i < 0i64) || !(crate::value::is_object(a))) || ({ let _a13 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a13) }.kind != 1i8)) {
            return crate::value::js_hole();
        }
        if (i >= (({ let _a14 = ((crate::value::id(a)) as i64); crate::source_vm::node(&*(job.heap), _a14) }.length) as i64)) {
            return crate::value::js_null();
        }
        return if (method == job.heap.intrinsic_keys.sequences.view_seq) {
            v
        } else { dense_slot(&*(job.heap), a, i) };
    }
    return crate::value::js_hole();
}

#[inline(always)]
fn runtime_primary_key(h: &crate::source_vm::Heap, k: i64) -> crate::value::Value {
    match k {
        20 => h.intrinsic_keys.fqn,
        21 => h.intrinsic_keys.spelling,
        1 | 2 | 3 | 4 | 29 | 30 | 32 | 36 => h.intrinsic_keys.count,
        5 | 6 | 7 | 8 | 9 | 10 | 11 | 18 | 28 | 31 => h.intrinsic_keys.array,
        16 => h.intrinsic_keys.cells.lazy_fn,
        17 => h.intrinsic_keys.cells.chunk,
        34 => h.intrinsic_keys.cells.state,
        38 => h.intrinsic_keys.cells.atom_state,
        _ => crate::value::js_hole(),
    }
}

#[inline]
pub fn fast_class_index(h: &mut crate::source_vm::Heap, v: crate::value::Value) -> i64 {
    if crate::value::is_object(v) && ((h.runtime_kind_cache).len() == 256) && (h.fault == crate::source_vm::Fault::None) {
        let n = crate::source_vm::node(&*(h), (crate::value::id(v)) as i64);
        let sh = crate::source_vm::shape_id(n);
        if !crate::source_vm::initialized(n) && n.kind == 0i8 && sh < 16777216u32 {
            let ptag = crate::source_vm::parent_tag(&*(h), n);
            if ptag != crate::value::no_row() {
                let idx = (((sh.wrapping_mul(1619u32)) ^ (ptag.wrapping_mul(257u32))) & 255u32) as usize;
                let site = bbp_rt::idx_nobc(&(h.runtime_kind_cache)[..], idx);
                if site.shape == sh
                    && site.ptag == ptag
                    && site.node_kind == 0i8
                    && site.proto_epoch == h.resolution.proto_epoch
                    && site.cache_epoch == h.resolution.cache_epoch
                    && site.rt_kind != -2i8
                {
                    return site.rt_kind as i64;
                }
            }
        }
    }
    let k_val = { let _a0 = h.intrinsic_keys.kind; data_slot(h, v, _a0) };
    class_index(k_val)
}

pub fn runtime_value(h: &mut crate::source_vm::Heap, mut op: Intrinsic, mut v: crate::value::Value) -> crate::value::Value {
    let mut rk_idx: i64 = -1i64;
    let mut rk_shape: u32 = 0u32;
    let mut rk_ptag: u32 = crate::value::no_row();
    let mut rk_nkind: i8 = 0i8;
    if crate::value::is_object(v) && ((h.proto_sites).len() == 8192) && (h.fault == crate::source_vm::Fault::None) {
        if (h.runtime_kind_cache).is_empty() {
            (h.runtime_kind_cache).resize_with_val(256, crate::source_vm::RuntimeKindSite::default());
        }
        let n = crate::source_vm::node(&*(h), (crate::value::id(v)) as i64);
        let sh = crate::source_vm::shape_id(n);
        if !crate::source_vm::initialized(n) && n.kind == 0i8 && sh < 16777216u32 {
            let ptag = crate::source_vm::parent_tag(&*(h), n);
            if ptag != crate::value::no_row() {
                let idx = (((sh.wrapping_mul(1619u32)) ^ (ptag.wrapping_mul(257u32))) & 255u32) as usize;
                let site = bbp_rt::idx_nobc(&(h.runtime_kind_cache)[..], idx);
                if site.shape == sh
                    && site.ptag == ptag
                    && site.node_kind == 0i8
                    && site.proto_epoch == h.resolution.proto_epoch
                    && site.cache_epoch == h.resolution.cache_epoch
                    && site.rt_kind != -2i8
                {
                    let k = site.rt_kind as i64;
                    if op == Intrinsic::RuntimeKind || op == Intrinsic::SlotWrites {
                        let owned = (k >= 0i64)
                            && (k < 64i64)
                            && (dense_slot(&*(h), h.intrinsic_keys.owned, k) == crate::value::boolean(true));
                        if op == Intrinsic::RuntimeKind {
                            return if owned { crate::value::number(k as f64) } else { crate::value::number(0.0f64) };
                        }
                        if k < 0i64 || k >= 64i64 {
                            return crate::value::boolean(false);
                        }
                        return if owned && k > 0i64 { crate::value::boolean(true) } else { crate::value::js_hole() };
                    }
                    if op == Intrinsic::IsTypeValue {
                        return crate::value::boolean(k >= 64i64);
                    }
                    let matched = match op {
                        Intrinsic::KeywordOf => k == 20i64,
                        Intrinsic::SymbolOf => k == 21i64,
                        Intrinsic::IsEntry => k == 3i64,
                        Intrinsic::VectorStore | Intrinsic::HoldsVector => (k >= 1i64) && (k <= 3i64),
                        Intrinsic::MapOf => (k == 28i64) || (k == 29i64) || (k == 30i64),
                        Intrinsic::IsView | Intrinsic::ViewOf => (k >= 5i64) && (k <= 11i64),
                        Intrinsic::IsLazy | Intrinsic::LazyOf => k == 16i64,
                        Intrinsic::IsChunkedCons | Intrinsic::ChunkedConsOf => k == 17i64,
                        Intrinsic::ChunkOf => k == 18i64,
                        Intrinsic::IsMapTransient => (k == 31i64) || (k == 32i64),
                        Intrinsic::IsTransientCell => k == 4i64,
                        Intrinsic::TransientSetOf => k == 34i64,
                        Intrinsic::IsTransient => (k == 4i64) || (k == 31i64) || (k == 32i64) || (k == 34i64),
                        Intrinsic::IsAtomCell => k == 38i64,
                        Intrinsic::QueueHas => k == 36i64,
                        _ => false,
                    };
                    let is_bool_op = matches!(
                        op,
                        Intrinsic::HoldsVector
                            | Intrinsic::IsEntry
                            | Intrinsic::IsView
                            | Intrinsic::IsLazy
                            | Intrinsic::IsChunkedCons
                            | Intrinsic::IsTransientCell
                            | Intrinsic::IsMapTransient
                            | Intrinsic::IsTransient
                            | Intrinsic::IsAtomCell
                            | Intrinsic::QueueHas
                    );
                    let handled_op = matched
                        || is_bool_op
                        || matches!(
                            op,
                            Intrinsic::KeywordOf
                                | Intrinsic::SymbolOf
                                | Intrinsic::VectorStore
                                | Intrinsic::MapOf
                                | Intrinsic::ViewOf
                                | Intrinsic::LazyOf
                                | Intrinsic::ChunkedConsOf
                                | Intrinsic::ChunkOf
                                | Intrinsic::TransientSetOf
                        );
                    if handled_op {
                        if !matched {
                            return if is_bool_op { crate::value::boolean(false) } else { crate::value::js_undefined() };
                        }
                        if site.field_slot >= 0i8 {
                            let fv = crate::source_vm::shaped_value(&*(h), n, site.field_slot as i64);
                            if !crate::value::is_accessor(fv) && !crate::value::is_undefined(fv) {
                                return if is_bool_op { crate::value::boolean(true) } else { v };
                            }
                        }
                    }
                } else {
                    rk_idx = idx as i64;
                    rk_shape = sh;
                    rk_ptag = ptag;
                    rk_nkind = 0i8;
                }
            }
        }
    }
    let mut kind: crate::value::Value = if ((crate::value::is_null(v) || crate::value::is_undefined(v)) || (!(crate::value::is_object(v)) && { let _a0 = h.intrinsic_keys.kind; primitive_lacks(h, v, _a0) })) {
        crate::value::js_undefined()
    } else { { let _a1 = h.intrinsic_keys.kind; data_slot(h, v, _a1) } };
    if crate::value::is_hole(kind) {
        return crate::value::js_hole();
    }
    let mut k: i64 = class_index(kind);
    if rk_idx >= 0i64 && ((k >= 0i64 && k <= 65i64) || crate::value::is_undefined(kind)) && (h.fault == crate::source_vm::Fault::None) {
        let kw = crate::value::sid(h.intrinsic_keys.kind);
        let pidx = crate::source_vm::proto_index(rk_shape, rk_ptag, kw);
        let ps = bbp_rt::idx_nobc(&(h.proto_sites)[..], pidx as usize);
        if ps.key == kw
            && ps.epoch == h.resolution.proto_epoch
            && ps.aux == rk_ptag
            && (ps.shape_meta == crate::source_vm::proto_meta(rk_shape, 2u8, rk_nkind)
                || ps.shape_meta == crate::source_vm::proto_meta(rk_shape, 3u8, rk_nkind))
        {
            let rt_k: i8 = if crate::value::is_undefined(kind) { -1i8 } else { k as i8 };
            let mut fslot: i8 = -1i8;
            if rt_k >= 0i8 && rk_shape != 0u32 {
                let pkey = runtime_primary_key(&*(h), k);
                if crate::value::is_string(pkey) {
                    let (pos, _) = crate::source_vm::shape_find(h, rk_shape as i64, pkey);
                    if pos >= 0i64 && pos < 127i64 {
                        fslot = pos as i8;
                    }
                }
            }
            h.runtime_kind_cache[rk_idx as usize] = crate::source_vm::RuntimeKindSite {
                shape: rk_shape,
                ptag: rk_ptag,
                proto_epoch: h.resolution.proto_epoch,
                cache_epoch: h.resolution.cache_epoch,
                rt_kind: rt_k,
                field_slot: fslot,
                node_kind: rk_nkind,
                pad: 0u8,
            };
        }
    }
    if ((op == Intrinsic::SlotWrites) || (op == Intrinsic::RuntimeKind)) {
        if ((k < 0i64) && !(crate::value::is_undefined(kind))) {
            return crate::value::js_hole();
        }
        let mut owned: bool = (((k >= 0i64) && (k < 64i64)) && ({ let _a2 = h.intrinsic_keys.owned; dense_slot(&*(h), _a2, k) } == crate::value::boolean(true)));
        if (op == Intrinsic::RuntimeKind) {
            return if owned {
                kind
            } else { crate::value::number(0.0f64) };
        }
        if ((k < 0i64) || (k >= 64i64)) {
            return crate::value::boolean(false);
        }
        return if (owned && (k > 0i64)) {
            crate::value::boolean(true)
        } else { crate::value::js_hole() };
    }
    let mut result: crate::value::Value = crate::value::js_undefined();
    let mut key: crate::value::Value = crate::value::js_hole();
    match op {
        Intrinsic::KeywordOf => if (k == 20i64) {
            key = h.intrinsic_keys.fqn;
        },
        Intrinsic::SymbolOf => if (k == 21i64) {
            key = h.intrinsic_keys.spelling;
        },
        Intrinsic::IsEntry => if (k == 3i64) {
            key = h.intrinsic_keys.count;
        },
        Intrinsic::VectorStore | Intrinsic::HoldsVector => if ((k >= 1i64) && (k <= 3i64)) {
            key = h.intrinsic_keys.count;
        },
        Intrinsic::MapOf => if (k == 28i64) {
            key = h.intrinsic_keys.array;
        } else if ((k == 29i64) || (k == 30i64)) {
            key = h.intrinsic_keys.count;
        },
        Intrinsic::IsCell | Intrinsic::CellOf => if !(crate::value::is_undefined(kind)) {
            key = h.intrinsic_keys.cell;
        },
        Intrinsic::IsView | Intrinsic::ViewOf => {
            if ((k < 0i64) && !(crate::value::is_undefined(kind))) {
                return crate::value::js_hole();
            }
            if ((k >= 5i64) && (k <= 11i64)) {
                key = h.intrinsic_keys.array;
            }
        },
        Intrinsic::IsLazy | Intrinsic::LazyOf => if (k == 16i64) {
            key = h.intrinsic_keys.cells.lazy_fn;
        },
        Intrinsic::IsChunkedCons | Intrinsic::ChunkedConsOf => if (k == 17i64) {
            key = h.intrinsic_keys.cells.chunk;
        },
        Intrinsic::ChunkOf => if (k == 18i64) {
            key = h.intrinsic_keys.array;
        },
        Intrinsic::IsMapTransient | Intrinsic::IsTransient | Intrinsic::TransientSetOf | Intrinsic::IsTransientCell => {
            if ((op == Intrinsic::IsTransient) || (op == Intrinsic::IsMapTransient)) {
                if (k == 31i64) {
                    key = h.intrinsic_keys.array;
                }
                if (k == 32i64) {
                    key = h.intrinsic_keys.count;
                }
            }
            if (((op == Intrinsic::IsTransient) || (op == Intrinsic::IsTransientCell)) && (k == 4i64)) {
                key = h.intrinsic_keys.count;
            }
            if (((op == Intrinsic::IsTransient) || (op == Intrinsic::TransientSetOf)) && (k == 34i64)) {
                key = h.intrinsic_keys.cells.state;
            }
        },
        Intrinsic::IsAtomCell => if (k == 38i64) {
            key = h.intrinsic_keys.cells.atom_state;
        },
        Intrinsic::QueueHas => if (k == 36i64) {
            key = h.intrinsic_keys.count;
        },
        Intrinsic::RecordTypeOf => {
            return if (k == 65i64) {
                { let _a3 = h.intrinsic_keys.cells.record; data_slot(h, v, _a3) }
            } else { crate::value::js_undefined() };
        },
        Intrinsic::IsTypeValue => {
            if crate::value::is_undefined(kind) {
                return crate::value::boolean(false);
            }
            return if crate::value::is_number(kind) {
                crate::value::boolean((crate::value::num(kind) >= 64.0f64))
            } else { crate::value::js_hole() };
        },
        _ => {
            return crate::value::js_hole();
        },
    }
    if !(crate::value::is_hole(key)) {
        let mut field: crate::value::Value = data_slot(h, v, key);
        if crate::value::is_hole(field) {
            return crate::value::js_hole();
        }
        if !(crate::value::is_undefined(field)) {
            result = v;
        } else if (((op != Intrinsic::IsCell) && (op != Intrinsic::CellOf)) && !(((op == Intrinsic::MapOf) && (k == 28i64)))) {
            return crate::value::js_hole();
        }
    }
    return match op {
        Intrinsic::HoldsVector | Intrinsic::IsEntry | Intrinsic::IsCell | Intrinsic::IsView | Intrinsic::IsLazy | Intrinsic::IsChunkedCons | Intrinsic::IsTransientCell | Intrinsic::IsMapTransient | Intrinsic::IsTransient | Intrinsic::IsAtomCell | Intrinsic::QueueHas => crate::value::boolean(crate::value::is_object(result)),
        _ => result,
    };
}

pub fn primitive_lacks(h: &mut crate::source_vm::Heap, mut value: crate::value::Value, mut key: crate::value::Value) -> bool {
    if !(crate::value::is_string(key)) {
        return false;
    }
    let mut p: crate::value::Value = crate::realm::primitive_prototype(value);
    if !(crate::value::is_object(p)) {
        return false;
    }
    let mut po: u32 = crate::value::id(p);
    let pn: crate::source_vm::Node = *(crate::source_vm::node(&*(h), ((po) as i64)));
    let mut kw: u32 = crate::value::sid(key);
    if (((((((h.proto_sites).len() as i64) == 8192i64) && (h.fault == crate::source_vm::Fault::None)) && (pn.kind == 22i8)) && !(crate::source_vm::initialized(&pn))) && (crate::source_vm::shape_id(&pn) < 16777216u32)) {
        let mut ptag: u32 = crate::source_vm::parent_tag(&*(h), &pn);
        let mut idx: i64 = crate::source_vm::proto_index(crate::source_vm::shape_id(&pn), ptag, kw);
        let site: &mut crate::source_vm::ProtoSite = &mut h.proto_sites[(idx) as usize];
        let mut meta: u32 = crate::source_vm::proto_meta(crate::source_vm::shape_id(&pn), 3u8, 22i8);
        if ((((site.key == kw) && (site.shape_meta == meta)) && (site.epoch == h.resolution.proto_epoch)) && (site.aux == ptag)) {
            return true;
        }
        let mut absent: bool = ((((crate::realm::prototype(&*(h), ((po) as i64)) == crate::value::object(crate::realm::object_prototype_row())) && crate::value::is_null({ let _a0 = crate::realm::object_prototype_row(); crate::realm::prototype(&*(h), _a0) })) && !(crate::source_vm::find_own(h, ((po) as i64), key).found)) && !({ let _a1 = crate::realm::object_prototype_row(); crate::source_vm::find_own(h, _a1, key) }.found));
        if (((absent && (ptag != crate::value::no_row())) && crate::source_vm::watch_proto(h, ((po) as i64))) && { let _a2 = crate::realm::object_prototype_row(); crate::source_vm::watch_proto(h, _a2) }) {
            { let _ix3 = (idx) as usize; let _rhs4 = crate::source_vm::ProtoSite { value: crate::value::js_undefined(), epoch: h.resolution.proto_epoch, shape_meta: meta, key: kw, aux: ptag, }; h.proto_sites[_ix3] = _rhs4; }
        }
        return absent;
    }
    return ((((crate::realm::prototype(&*(h), ((po) as i64)) == crate::value::object(crate::realm::object_prototype_row())) && crate::value::is_null({ let _a5 = crate::realm::object_prototype_row(); crate::realm::prototype(&*(h), _a5) })) && !(crate::source_vm::find_own(h, ((po) as i64), key).found)) && !({ let _a6 = crate::realm::object_prototype_row(); crate::source_vm::find_own(h, _a6, key) }.found));
}

pub fn class_index(mut v: crate::value::Value) -> i64 {
    if (!(crate::value::is_number(v)) || !(((crate::value::num(v) >= 0.0f64) && (crate::value::num(v) < 128.0f64)))) {
        return -1i64;
    }
    return crate::source_vm::number_index(v);
}

#[inline(always)]
pub fn known_ordinary_method(job: &mut crate::source_vm::Job<'_>, mut op: Intrinsic, mut receiver: crate::value::Value, mut key: crate::value::Value, arity: i64) -> crate::value::Value {
    let mut ordinary: bool = false;
    let mut method: crate::value::Value = known_method_plan(job, op, receiver, key, arity, &mut ordinary);
    if !(crate::value::is_object(method)) {
        return crate::value::js_hole();
    }
    return if (ordinary || crate::compiler_fields::ordinary_call(job.heap, method)) {
        method
    } else { crate::value::js_hole() };
}

pub fn known_method_plan(job: &mut crate::source_vm::Job<'_>, mut op: Intrinsic, mut receiver: crate::value::Value, mut key: crate::value::Value, arity: i64, ordinary: &mut bool) -> crate::value::Value {
    *ordinary = false;
    
    if (((arity < 1i64) || !(crate::value::is_object(key))) || ((op == Intrinsic::Extended) && !(crate::value::is_object(receiver)))) {
        return crate::value::js_hole();
    }
    let mut mop: u8 = if (op == Intrinsic::Extended) {
        1u8
    } else if (op == Intrinsic::Builtin) {
        2u8
    } else { 3u8 };
    let mut cache_idx: i64 = -1i64;
    let mut rshape: u32 = 0u32;
    let mut rkind: i8 = 0i8;
    let mut ptag: u32 = crate::value::no_row();
    if (((((((job.heap.method_sites).len() as i64) == 2048i64) && compiler_watches_fit(&*(job.heap))) && (job.heap.fault == crate::source_vm::Fault::None)) && crate::value::is_object(receiver)) && (arity < 16i64)) {
        let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) });
        if !(crate::source_vm::initialized(&n)) {
            ptag = crate::source_vm::parent_tag(&*(job.heap), &n);
            if (ptag != crate::value::no_row()) {
                rshape = crate::source_vm::shape_id(&n);
                rkind = n.kind;
                cache_idx = crate::source_vm::method_index(mop, ((crate::value::id(key)) as i64), arity, rshape, ptag);
                let site: crate::source_vm::MethodSite = job.heap.method_sites[(cache_idx) as usize];
                if (((((((site.epoch == job.heap.resolution.proto_epoch) && (site.op == mop)) && (site.key == crate::value::id(key))) && (((site.arity) as i64) == arity)) && (site.shape == rshape)) && (site.kind == rkind)) && (site.parent == ptag)) {
                    if (((site.flags & 2u8) == 0u8) || !({ let _a1 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a1) }.found)) {
                        *ordinary = ((site.flags & 1u8) != 0u8);
                        return site.result;
                    }
                }
                if (((job.heap.resolution.completed_end != 0i64) && (rkind == 0i8)) && !(crate::source_vm::indexed(&n))) {
                    let mut hit: crate::value::Value = { let _a2 = crate::value::id(key); completed_method(job, cache_idx, mop, _a2, arity, rshape, ptag) };
                    if crate::value::is_object(hit) {
                        return hit;
                    }
                }
            }
        }
    }
    
    let mut info: crate::value::Value = crate::value::js_hole();
    let mut mask: crate::value::Value = crate::value::js_hole();
    let mut mask_name: crate::value::Value = crate::value::js_hole();
    if (op == Intrinsic::Extended) {
        info = { let _a3: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.info); crate::compiler_fields::field_value(job.heap, key, &_a3) };
        mask = { let _a4 = job.heap.intrinsic_keys.mask; data_slot(job.heap, info, _a4) };
        mask_name = { let _a5 = dense_slot(&*(job.heap), mask, 0i64); protocol_key(job.heap, _a5) };
        let mut bit: crate::value::Value = dense_slot(&*(job.heap), mask, 1i64);
        let mut bits: crate::value::Value = data_slot(job.heap, receiver, mask_name);
        if ((!(crate::value::is_number(bits)) || !(crate::value::is_number(bit))) || ((crate::source_vm::to_uint32(crate::value::num(bits)) & crate::source_vm::to_uint32(crate::value::num(bit))) == 0i64)) {
            return crate::value::js_hole();
        }
    }
    let mut dset: u32 = crate::value::no_row();
    let mut completed: u32 = 0u32;
    if !({ let _a6 = { let _a7: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.demand); crate::compiler_fields::field_value(job.heap, key, &_a7) }; demand_absent__ref_Job_Value(job, _a6, receiver, &mut dset, &mut completed) }) {
        return crate::value::js_hole();
    }
    let mut slots: crate::value::Value = { let _a8: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.slots); crate::compiler_fields::field_value(job.heap, key, &_a8) };
    if (!(crate::value::is_object(slots)) || ({ let _a9 = ((crate::value::id(slots)) as i64); crate::source_vm::node(&*(job.heap), _a9) }.kind != 0i8)) {
        return crate::value::js_hole();
    }
    let mut name: crate::value::Value = { let _a10 = { let _a11 = ((crate::value::id(slots)) as i64); crate::source_vm::object_element(&*(job.heap), _a11, arity) }; protocol_key(job.heap, _a10) };
    let mut method: crate::value::Value = if crate::value::is_object(receiver) {
        data_slot(job.heap, receiver, name)
    } else if ((crate::value::is_null(receiver) || crate::value::is_undefined(receiver)) || primitive_lacks(job.heap, receiver, name)) {
        crate::value::js_undefined()
    } else { crate::value::js_hole() };
    if crate::value::is_object(method) {
        if (((((cache_idx >= 0i64) && (dset != crate::value::no_row())) && (job.heap.fault == crate::source_vm::Fault::None)) && !({ let _a12 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(job.heap, _a12, name) }.found)) && ((op != Intrinsic::Extended) || !({ let _a13 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(job.heap, _a13, mask_name) }.found))) {
            let mut ok: bool = (((({ let _a14 = ((crate::value::id(key)) as i64); crate::source_vm::watch_proto(job.heap, _a14) } && { let _a15 = ((crate::value::id(slots)) as i64); crate::source_vm::watch_proto(job.heap, _a15) }) && { let _a16 = ((crate::value::id(job.heap.intrinsic_keys.table)) as i64); crate::source_vm::watch_proto(job.heap, _a16) }) && crate::source_vm::watch_collection(job.heap, 0u8, ((dset) as i64))) && { let _a17 = crate::realm::set_prototype_row(); crate::source_vm::watch_proto(job.heap, _a17) });
            if (ok && (op == Intrinsic::Extended)) {
                ok = (((crate::value::is_object(info) && crate::value::is_object(mask)) && { let _a18 = ((crate::value::id(info)) as i64); crate::source_vm::watch_proto(job.heap, _a18) }) && { let _a19 = ((crate::value::id(mask)) as i64); crate::source_vm::watch_proto(job.heap, _a19) });
            }
            if ok {
                let mut ord: bool = ((crate::compiler_fields::ordinary_call(job.heap, method) && { let _a20 = ((crate::value::id(method)) as i64); crate::source_vm::watch_proto(job.heap, _a20) }) && { let _a21 = crate::realm::function_prototype_row(); crate::source_vm::watch_proto(job.heap, _a21) });
                *ordinary = ord;
                { let _ix22 = (cache_idx) as usize; let _rhs23 = crate::source_vm::MethodSite { result: method, epoch: job.heap.resolution.proto_epoch, key: crate::value::id(key), shape: rshape, parent: ptag, arity: ((arity) as u8), op: mop, kind: rkind, flags: if ord {
                    1u8
                } else { 0u8 }, }; job.heap.method_sites[_ix22] = _rhs23; }
            }
        } else if ((completed != 0u32) && (cache_idx >= 0i64)) {
            { let _a24 = crate::value::js_hole(); publish_method(job.heap, completed, cache_idx, mop, key, arity, receiver, slots, name, method, mask_name, info, mask, _a24) };
        }
        return method;
    }
    if (op == Intrinsic::KeyMethod) {
        return method;
    }
    if (((op == Intrinsic::Builtin) && (crate::value::is_null(method) || crate::value::is_undefined(method))) && crate::compiler_dispatch::no_external_method(job, key, receiver)) {
        if ((((((((((cache_idx >= 0i64) && (dset != crate::value::no_row())) && (job.heap.fault == crate::source_vm::Fault::None)) && !({ let _a25 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(job.heap, _a25, name) }.found)) && { let _a26 = ((crate::value::id(key)) as i64); crate::source_vm::watch_proto(job.heap, _a26) }) && { let _a27 = ((crate::value::id(slots)) as i64); crate::source_vm::watch_proto(job.heap, _a27) }) && { let _a28 = ((crate::value::id(job.heap.intrinsic_keys.table)) as i64); crate::source_vm::watch_proto(job.heap, _a28) }) && crate::source_vm::watch_collection(job.heap, 0u8, ((dset) as i64))) && { let _a29 = crate::realm::set_prototype_row(); crate::source_vm::watch_proto(job.heap, _a29) }) && crate::compiler_dispatch::watch_no_external(job.heap, key)) {
            { let _ix30 = (cache_idx) as usize; let _rhs31 = crate::source_vm::MethodSite { result: crate::value::js_undefined(), epoch: job.heap.resolution.proto_epoch, key: crate::value::id(key), shape: rshape, parent: ptag, arity: ((arity) as u8), op: mop, kind: rkind, flags: 2u8, }; job.heap.method_sites[_ix30] = _rhs31; }
        }
        return crate::value::js_undefined();
    }
    return crate::value::js_hole();
}

pub fn completed_method(job: &mut crate::source_vm::Job<'_>, index: i64, op: u8, key: u32, arity: i64, shape: u32, parent: u32) -> crate::value::Value {
    
    if ((((job.heap.name_sites).len() as i64) != 128i64) || (job.heap.resolution.completed_end == 0i64)) {
        return crate::value::js_hole();
    }
    let hit: crate::source_vm::CompletedMethod = job.heap.name_sites[((index & 127i64)) as usize].method;
    if ((((((((hit.epoch != job.heap.resolution.completed_epoch) || (hit.key != key)) || (hit.op != ((op) as u16))) || (((hit.arity) as i64) != arity)) || (hit.parent != parent)) || (hit.shape != shape)) || !(crate::compiler_registry::completion_ready(&*(job.heap)))) || { let _a0 = job.heap.intrinsic_keys.registry.array; crate::source_vm::lexical_entry(job, _a0) }.found) {
        return crate::value::js_hole();
    }
    return crate::value::object(((hit.result) as i64));
}

pub fn protocol_key(h: &mut crate::source_vm::Heap, mut k: crate::value::Value) -> crate::value::Value {
    if !(crate::value::is_string(k)) {
        return crate::value::js_hole();
    }
    let mut cached: bool = (((h.name_sites).len() as i64) == 128i64);
    let mut index: u32 = ((crate::value::sid(k)).wrapping_shr((3i64) as u32) & 127u32);
    let mut lane: u32 = (crate::value::sid(k) & 7u32);
    if (cached && (h.name_sites[(index) as usize].names[(lane) as usize].text == crate::value::sid(k))) {
        return crate::value::string_value(((h.name_sites[(index) as usize].names[(lane) as usize].row) as i64));
    }
    if ((crate::source_vm::str_len(&*(h), k) < 5i64) || (crate::source_vm::unit(&*(h), k, 0i64) != 99u16)) {
        return crate::value::js_hole();
    }
    if ((((crate::source_vm::unit(&*(h), k, 1i64) != 108u16) || (crate::source_vm::unit(&*(h), k, 2i64) != 106u16)) || (crate::source_vm::unit(&*(h), k, 3i64) != 115u16)) || (crate::source_vm::unit(&*(h), k, 4i64) != 36u16)) {
        return crate::value::js_hole();
    }
    let mut name: crate::value::Value = crate::numeric_calls::trace_key(&*(h), k);
    if (cached && crate::value::is_string(name)) {
        { let _ix0 = (lane) as usize; let _rhs1 = crate::source_vm::NameSite { text: crate::value::sid(k), row: crate::value::sid(name), }; h.name_sites[(index) as usize].names[_ix0] = _rhs1; }
    }
    return name;
}

pub fn demand_absent__ref_Job_Value(job: &mut crate::source_vm::Job<'_>, mut name: crate::value::Value, mut receiver: crate::value::Value, set_row: &mut u32, completed: &mut u32) -> bool {
    *completed = 0u32;
    *set_row = crate::value::no_row();
    
    
    let mut extended: crate::value::Value = { let _a0 = job.heap.intrinsic_keys.table; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.extended); crate::compiler_fields::field_value(job.heap, _a0, &_a1) };
    if ((!(crate::value::is_string(name)) || !(crate::collections::is_collection(&*(job.heap), extended, 1i64))) || !(crate::compiler_fields::ordinary_set_has(job.heap, extended))) {
        return false;
    }
    let mut position: f64 = crate::value::num({ let _a2 = ((crate::value::id(extended)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.namespace_value);
    let mut index: i64 = (((crate::value::sid(name)) as i64) & (((job.heap.demand_sites).len() as i64)).wrapping_sub(1i64));
    if (((job.heap.demand_sites).len() as i64) > 0i64) {
        let mut seen: crate::source_vm::DemandSite = job.heap.demand_sites[(index) as usize];
        if (((seen.set == crate::value::id(extended)) && (seen.protocol == crate::value::sid(name))) && (seen.position == position)) {
            *set_row = crate::value::id(extended);
            return true;
        }
    }
    if ((job.heap.resolution.completed_end != 0i64) && { let _a3 = crate::value::id(extended); crate::compiler_registry::repeated_demand(job, name, receiver, _a3) }) {
        *completed = job.heap.resolution.completed_epoch;
        return true;
    }
    if ({ let _a4 = ((crate::value::id(extended)) as i64); let _a5 = crate::collections::entry_hash(&*(job.heap), name); crate::collections::find_entry(&*(job.heap), _a4, name, _a5) } >= 0i64) {
        return { let _a6 = crate::value::id(extended); crate::compiler_registry::known_selector(job, name, receiver, _a6, completed) };
    }
    if (((job.heap.demand_sites).len() as i64) > 0i64) {
        { let _ix7 = (index) as usize; let _rhs8 = crate::source_vm::DemandSite { set: crate::value::id(extended), protocol: crate::value::sid(name), position: position, }; job.heap.demand_sites[_ix7] = _rhs8; }
    }
    *set_row = crate::value::id(extended);
    return true;
}

pub fn publish_method(h: &mut crate::source_vm::Heap, epoch: u32, index: i64, op: u8, mut key: crate::value::Value, arity: i64, mut receiver: crate::value::Value, mut slots: crate::value::Value, mut name: crate::value::Value, mut method: crate::value::Value, mut mask_name: crate::value::Value, mut info: crate::value::Value, mut mask: crate::value::Value, mut names: crate::value::Value) {
    if (((((epoch == 0u32) || (epoch != h.resolution.completed_epoch)) || !(crate::compiler_registry::completion_ready(&*(h)))) || !(crate::value::is_object(method))) || ({ let _a0 = ((crate::value::id(key)) as i64); crate::source_vm::node(&*(h), _a0) }.kind != 0i8)) {
        return;
    }
    let n: crate::source_vm::Node = *({ let _a1 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(h), _a1) });
    if (((((((n.kind != 0i8) || crate::source_vm::initialized(&n)) || crate::source_vm::indexed(&n)) || { let _a2 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(h, _a2, name) }.found) || ((op == 1u8) && (!(crate::value::is_object(info)) || !(crate::value::is_object(mask))))) || ((op == 6u8) && !(crate::value::is_object(names)))) || (crate::value::is_string(mask_name) && { let _a3 = ((crate::value::id(receiver)) as i64); crate::source_vm::find_own(h, _a3, mask_name) }.found)) {
        return;
    }
    { let _a4 = ((crate::value::id(key)) as i64); crate::source_vm::watch_completed(h, _a4) };
    { let _a5 = ((crate::value::id(slots)) as i64); crate::source_vm::watch_completed(h, _a5) };
    if (op == 1u8) {
        { let _a6 = ((crate::value::id(info)) as i64); crate::source_vm::watch_completed(h, _a6) };
        { let _a7 = ((crate::value::id(mask)) as i64); crate::source_vm::watch_completed(h, _a7) };
    }
    if (op == 6u8) {
        { let _a8 = ((crate::value::id(names)) as i64); crate::source_vm::watch_completed(h, _a8) };
    }
    { let _ix9 = ((index & 127i64)) as usize; let _rhs10 = crate::source_vm::CompletedMethod { epoch: epoch, key: crate::value::id(key), shape: crate::source_vm::shape_id(&n), parent: crate::source_vm::parent_tag(&*(h), &n), result: crate::value::id(method), op: ((op) as u16), arity: ((arity) as u16), }; h.name_sites[_ix9].method = _rhs10; }
}

pub fn known_method(job: &mut crate::source_vm::Job<'_>, mut op: Intrinsic, args: &[crate::value::Value]) -> crate::value::Value {
    let mut unused: bool = false;
    return { let _a0 = crate::realm::arg(args, 0i64); let _a1 = crate::realm::arg(args, 1i64); let _a2 = crate::source_vm::number_index(crate::realm::arg(args, 2i64)); known_method_plan(job, op, _a0, _a1, _a2, &mut unused) };
}

pub fn absent_or_null(h: &mut crate::source_vm::Heap, mut obj: crate::value::Value, mut key: crate::value::Value) -> bool {
    let mut v: crate::value::Value = obj;
    for _ in 0i64..(4i64) {
        if (!(crate::value::is_object(v)) || ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(h), _a0) }.kind != 0i8)) {
            return false;
        }
        let mut found: crate::source_vm::Own = { let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::find_own(h, _a1, key) };
        if found.found {
            return crate::value::is_null(found.value);
        }
        v = { let _a2 = ((crate::value::id(v)) as i64); crate::realm::prototype(&*(h), _a2) };
        if crate::value::is_null(v) {
            return true;
        }
    }
    return false;
}

pub fn bound_value(h: &crate::source_vm::Heap, mut fn_value: crate::value::Value, i: i64) -> crate::value::Value {
    if (!(crate::value::is_object(fn_value)) || (i < 0i64)) {
        return crate::value::js_hole();
    }
    let n: crate::source_vm::Node = *({ let _a0 = ((crate::value::id(fn_value)) as i64); crate::source_vm::node(h, _a0) });
    if ((n.kind != 2i8) || (i >= ((n.count) as i64))) {
        return crate::value::js_hole();
    }
    let mut v: crate::value::Value = { let _a1 = (((n.start) as i64)).wrapping_add(i); crate::source_vm::slot(h, _a1) };
    return if (crate::value::is_object(v) && ({ let _a2 = ((crate::value::id(v)) as i64); crate::source_vm::node(h, _a2) }.kind == 3i8)) {
        crate::numeric_calls::trace_cell(h, v)
    } else { v };
}

pub fn intrinsic_result(job: &mut crate::source_vm::Job<'_>, mut op: Intrinsic, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut v: crate::value::Value = crate::realm::arg(args, 0i64);
    return match op {
        Intrinsic::ReaderCopy => copy_reader_row(job.heap, v, 3i64),
        Intrinsic::Decode => crate::value::boolean(crate::descriptor_import::decode_descriptors(job, args)),
        Intrinsic::EnvironmentSnapshots => crate::descriptor_export::environment_snapshots(job, args),
        Intrinsic::LazySequence => { let _a0 = job.heap.intrinsic_keys.sequences.lazy_cell; let _a1: [crate::value::Value; 3] = [v, crate::value::js_null(), crate::value::js_null()]; crate::construct_cache::stamped_cell(job.heap, _a0, &_a1[..]) },
        Intrinsic::List => crate::descriptor_import::stamped_list(job.heap, args),
        Intrinsic::Cons => cons_cell(job, args),
        Intrinsic::Str => string_parts(job, args),
        Intrinsic::ViewOf | Intrinsic::IsView | Intrinsic::LazyOf | Intrinsic::IsLazy | Intrinsic::ChunkedConsOf | Intrinsic::IsChunkedCons | Intrinsic::ChunkOf | Intrinsic::IsMapTransient | Intrinsic::TransientSetOf | Intrinsic::IsTransientCell | Intrinsic::IsTransient | Intrinsic::IsAtomCell | Intrinsic::QueueHas | Intrinsic::RecordTypeOf | Intrinsic::IsTypeValue => runtime_value(job.heap, op, v),
        Intrinsic::HashChars | Intrinsic::HashNamed | Intrinsic::HashInt | Intrinsic::MixCollectionHash => crate::compiler_hash::compiler_hash(job, op, args),
        Intrinsic::HashNodeFind => crate::compiler_hash::find_hash_entry(job, args),
        Intrinsic::DirectCount => crate::compiler_comparison::stored_count(job, v),
        Intrinsic::TestCounted | Intrinsic::TestSequential | Intrinsic::TestSeq | Intrinsic::TestMap | Intrinsic::TestSet | Intrinsic::TestVector | Intrinsic::TestList | Intrinsic::TestColl | Intrinsic::TestMapEntry | Intrinsic::TestChunkedSeq => crate::compiler_hash::predicate(job, op, v),
        Intrinsic::Implements | Intrinsic::Satisfies => crate::compiler_hash::protocol_test(job, op, args),
        Intrinsic::DefaultAtom => crate::compiler_atom::new_atom(job, args),
        Intrinsic::Deref => crate::compiler_atom::deref_atom(job, v),
        Intrinsic::AtomRead => if !(crate::value::is_hole({ let _a2 = job.heap.intrinsic_keys.slot_first; let _a3: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a2, &_a3) })) {
            crate::compiler_atom::deref_atom(job, v)
        } else { crate::value::js_hole() },
        Intrinsic::SameItems => crate::value::boolean(({ let _a4 = crate::realm::arg(args, 1i64); crate::compiler_comparison::compare_vectors(job, v, _a4) } == crate::value::boolean(true))),
        Intrinsic::Equal => if (((args).len() as i64) < 2i64) {
            crate::value::boolean(true)
        } else if (((args).len() as i64) == 2i64) {
            { let _a5 = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize); crate::compiler_comparison::compare_pair(job, v, _a5) }
        } else { crate::value::js_hole() },
        Intrinsic::EqualPair => { let _a6 = crate::realm::arg(args, 1i64); crate::compiler_comparison::compare_pair(job, v, _a6) },
        Intrinsic::NotStructural => crate::value::boolean({ let _a7 = crate::realm::arg(args, 1i64); crate::compiler_comparison::not_structural(job.heap, v, _a7) }),
        Intrinsic::HashOrdered => crate::compiler_vector::vector_items_hash(job, v),
        Intrinsic::HashPath => crate::compiler_vector::direct_hash(job, v, true),
        Intrinsic::Hash => crate::compiler_vector::direct_hash(job, v, false),
        Intrinsic::ReduceVector => crate::compiler_vector::reduce_vector(job, args),
        Intrinsic::FoldRange => crate::compiler_folds::fold_range(job, args),
        Intrinsic::PushTail => crate::compiler_vector::push_tail(job, args),
        Intrinsic::EditIntegerMap => crate::compiler_trie::edit_integer_map(job, args),
        Intrinsic::AppendOne => if (((args).len() as i64) == 2i64) {
            { let _a8 = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize); crate::compiler_dispatch::append_one(job, v, _a8) }
        } else { crate::value::js_hole() },
        Intrinsic::VectorConj => crate::compiler_vector::append_vector(job, args),
        Intrinsic::Meta | Intrinsic::MetaSlot | Intrinsic::MetaOf | Intrinsic::PreservedMeta => crate::compiler_values::collection_meta(job, op, v),
        Intrinsic::ResetAtom => crate::compiler_values::simple_reset(job, args),
        Intrinsic::LazyStep | Intrinsic::LazyRealized => crate::compiler_values::forced_value(job.heap, op, v),
        Intrinsic::VectorNth => { let _a9 = crate::realm::arg(args, 1i64); crate::compiler_values::indexed_vector(job.heap, v, _a9) },
        Intrinsic::VectorFromArray => { let _a10 = crate::realm::arg(args, 1i64); crate::compiler_vector::vector_from_items(job, v, _a10) },
        Intrinsic::HashNodeAssoc => crate::compiler_trie::trie_assoc(job, args),
        Intrinsic::VisitTrie => crate::value::boolean({ let _a11 = crate::realm::arg(args, 1i64); crate::compiler_trie::visit_trie(job, v, _a11) }),
        Intrinsic::BuildTrie => crate::compiler_trie::build_trie(job, args),
        Intrinsic::Nth => crate::compiler_reduce::indexed_item(job, args),
        Intrinsic::FixedOne | Intrinsic::FixedTwo => { let _a12 = if (op == Intrinsic::FixedOne) {
            0i64
        } else { 1i64 }; crate::compiler_reduce::fixed_callback(job.heap, v, _a12) },
        Intrinsic::IsReduced => crate::compiler_reduce::reduced_test(job.heap, v),
        Intrinsic::CallOne | Intrinsic::CallTwo | Intrinsic::ReducePath => crate::value::js_hole(),
        Intrinsic::ReadyRoot => { let _a13 = crate::value::js_hole(); crate::compiler_registry::ready_root(job.heap, args, _a13, 4294967295u32) },
        Intrinsic::Demanded => crate::value::boolean(((((args).len() as i64) == 4i64) && { let _a14 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); let _a15 = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize); let _a16 = bbp_rt::idx_nobc(&(args)[..], (2i64) as usize); let _a17 = bbp_rt::idx_nobc(&(args)[..], (3i64) as usize); crate::compiler_registry::completed_demand__ref_Heap_Value_2(job.heap, _a14, _a15, _a16, _a17) })),
        Intrinsic::ReduceChunk => crate::compiler_chunks::reduce_chunk(job.heap, args),
        Intrinsic::ChunkItem => crate::compiler_chunks::chunk_item(job.heap, args),
        Intrinsic::Encode | Intrinsic::EncodePairs => { let _a18 = (op == Intrinsic::EncodePairs); crate::descriptor_export::encode_descriptors(job, args, _a18) },
        Intrinsic::Stamp | Intrinsic::Stamped => { let _a19 = (op == Intrinsic::Stamped); stamp_value(job, v, _a19) },
        Intrinsic::Get => direct_lookup(job, args),
        Intrinsic::Seq | Intrinsic::First | Intrinsic::Rest | Intrinsic::Next => crate::value::js_hole(),
        Intrinsic::Keyword => { let _a20 = crate::realm::arg(args, 1i64); existing_keyword(job.heap, v, _a20) },
        Intrinsic::KeywordOf | Intrinsic::SymbolOf | Intrinsic::VectorStore | Intrinsic::HoldsVector | Intrinsic::IsEntry | Intrinsic::MapOf | Intrinsic::CellOf | Intrinsic::IsCell | Intrinsic::RuntimeKind | Intrinsic::SlotWrites => runtime_value(job.heap, op, v),
        Intrinsic::OwnedKind => if crate::value::is_number(v) {
            if (class_index(v) < 0i64) {
                crate::value::boolean(false)
            } else { { let _a21 = job.heap.intrinsic_keys.owned; let _a22 = class_index(v); dense_slot(&*(job.heap), _a21, _a22) } }
        } else { crate::value::js_hole() },
        Intrinsic::KindIn => kind_bits(args),
        Intrinsic::Extended | Intrinsic::Builtin | Intrinsic::KeyMethod => known_method(job, op, args),
        Intrinsic::ArrayIndex => keyword_index(job, args),
        Intrinsic::MapCall | Intrinsic::VectorCall | Intrinsic::Lookup | Intrinsic::SwapAtom | Intrinsic::CoreMethod | Intrinsic::NthPath | Intrinsic::CountPath | Intrinsic::ConjPath | Intrinsic::None => crate::value::js_hole(),
    };
}

pub fn copy_reader_row(h: &mut crate::source_vm::Heap, mut v: crate::value::Value, depth: i64) -> crate::value::Value {
    if crate::value::is_string(v) {
        return v;
    }
    if ((depth == 0i64) || !(crate::value::is_object(v))) {
        return crate::value::js_hole();
    }
    let mut n: crate::source_vm::Node = { let _a0 = ((crate::value::id(v)) as i64); *(crate::source_vm::node(&*(h), _a0)) };
    if (((n.kind != 1i8) || crate::source_vm::initialized(&n)) || (n.length != n.count)) {
        return crate::value::js_hole();
    }
    let mut start: i64 = { let _a1 = ((n.length) as i64); let _a2 = crate::value::js_undefined(); crate::source_vm::add_values(h, &[], _a1, _a2) };
    if (start < 0i64) {
        return crate::value::js_undefined();
    }
    for i in 0u32..(n.length) {
        let mut item: crate::value::Value = { let _a3: crate::source_vm::Node = *(&n); crate::source_vm::array_slot(&*(h), &_a3, ((i) as i64)) };
        let mut copied: crate::value::Value = if crate::value::is_string(item) {
            item
        } else { { let _a4 = (depth).wrapping_sub(1i64); copy_reader_row(h, item, _a4) } };
        if (crate::value::is_hole(copied) || (h.fault != crate::source_vm::Fault::None)) {
            return crate::value::js_hole();
        }
        { let _a5 = (start).wrapping_add(((i) as i64)); crate::source_vm::set_slot(h, _a5, copied) };
    }
    return { let _a6 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: n.length, start: ((start) as u32), count: n.length, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(h, _a6) };
}

pub fn existing_keyword(h: &mut crate::source_vm::Heap, mut ns: crate::value::Value, mut name: crate::value::Value) -> crate::value::Value {
    if ((((!(crate::value::is_null(ns)) && !(crate::value::is_undefined(ns))) && !(crate::value::is_string(ns))) || !(crate::value::is_string(name))) || (crate::source_vm::str_len(&*(h), name) == 0i64)) {
        return crate::value::js_hole();
    }
    let mut table: crate::value::Value = h.intrinsic_keys.keywords;
    if (!(crate::collections::is_collection(&*(h), table, 0i64)) || !(crate::compiler_fields::ordinary_map_get(h, table))) {
        return crate::value::js_hole();
    }
    let mut key: crate::value::Value = name;
    if (crate::value::is_string(ns) || (crate::source_vm::unit(&*(h), name, 0i64) == 47u16)) {
        let mut spelling: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
        (spelling).push(47u16);
        if crate::value::is_string(ns) {
            let mut digits: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
            { let _a0 = ((crate::source_vm::str_len(&*(h), ns)) as f64); crate::number_text::append_decimal(&mut digits, _a0) };
            for &c in (digits)[..].iter() {
                (spelling).push(((c) as u16));
            }
            (spelling).push(47u16);
            crate::source_vm::append_utf16(&*(h), ns, &mut spelling);
        }
        crate::source_vm::append_utf16(&*(h), name, &mut spelling);
        if !({ let _a1 = ((spelling).len() as i64); crate::source_vm::units_fit(&*(h), _a1) }) {
            return crate::value::js_hole();
        }
        key = crate::source_vm::string(h, &(spelling)[..]);
        if !(crate::value::is_string(key)) {
            return crate::value::js_hole();
        }
    }
    let mut i: i64 = mapped_row(h, table, key);
    if (i < 0i64) {
        return crate::value::js_hole();
    }
    let mut v: crate::value::Value = { let _a2 = (((({ let _a3 = ((crate::value::id(table)) as i64); crate::source_vm::node(&*(h), _a3) }.start) as i64)).wrapping_add((i).wrapping_mul(crate::collections::entry_stride(0i64)))).wrapping_add(1i64); crate::source_vm::slot(&*(h), _a2) };
    return if crate::source_vm::truthy(&*(h), v) {
        v
    } else { crate::value::js_hole() };
}

pub fn named_position(job: &mut crate::source_vm::Job<'_>, items: &[crate::value::Value], mut key: crate::value::Value, start: i64) -> crate::value::Value {
    
    
    if ({ let _a0 = job.heap.intrinsic_keys.kind; data_slot(job.heap, key, _a0) } != crate::value::number(21.0f64)) {
        return keyword_position(job, items, key, start);
    }
    let mut spelling: crate::value::Value = { let _a1 = job.heap.intrinsic_keys.spelling; data_slot(job.heap, key, _a1) };
    if !(crate::value::is_string(spelling)) {
        return crate::value::js_hole();
    }
    let mut checked: bool = false;
    let mut i: i64 = start;
    while (i < ((items).len() as i64)) {
        let mut other: crate::value::Value = bbp_rt::idx_nobc(&(items)[..], (i) as usize);
        if (other == key) {
            return crate::value::number(((i) as f64));
        }
        if !(checked) {
            if (((((({ let _a2 = job.heap.intrinsic_keys.slot_first; let _a3: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a2, &_a3) } != crate::value::boolean(false)) || ({ let _a4 = Intrinsic::SlotWrites; runtime_value(job.heap, _a4, key) } != crate::value::boolean(true))) || ({ let _a5 = job.heap.intrinsic_keys.sequences.hooks; let _a6: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.builtin); crate::compiler_fields::field_value(job.heap, _a5, &_a6) } != job.heap.intrinsic_keys.vectors.builtin_fn)) || !(crate::value::is_object(job.heap.intrinsic_keys.symbol_equiv))) || ({ let _a7 = Intrinsic::Builtin; let _a8: [crate::value::Value; 3] = [key, job.heap.intrinsic_keys.equiv_key, crate::value::number(2.0f64)]; known_method(job, _a7, &_a8[..]) } != job.heap.intrinsic_keys.symbol_equiv)) || !({ let _a9 = job.heap.intrinsic_keys.symbol_equiv; crate::compiler_fields::ordinary_call(job.heap, _a9) })) {
                return crate::value::js_hole();
            }
            checked = true;
        }
        if ({ let _a10 = job.heap.intrinsic_keys.kind; data_slot(job.heap, other, _a10) } != crate::value::number(21.0f64)) {
            return crate::value::js_hole();
        }
        let mut text: crate::value::Value = { let _a11 = job.heap.intrinsic_keys.spelling; data_slot(job.heap, other, _a11) };
        if !(crate::value::is_string(text)) {
            return crate::value::js_hole();
        }
        if crate::source_vm::same_text(&*(job.heap), text, spelling) {
            return crate::value::number(((i) as f64));
        }
        i = (i).wrapping_add(2i64);
    }
    return crate::value::number(-1.0f64);
}

pub fn keyword_position(job: &mut crate::source_vm::Job<'_>, items: &[crate::value::Value], mut key: crate::value::Value, start: i64) -> crate::value::Value {
    
    if ({ let _a0 = Intrinsic::KeywordOf; runtime_value(job.heap, _a0, key) } != key) {
        return crate::value::js_hole();
    }
    
    let mut fqn: crate::value::Value = { let _a1 = job.heap.intrinsic_keys.fqn; data_slot(job.heap, key, _a1) };
    if !(crate::value::is_string(fqn)) {
        return crate::value::js_hole();
    }
    let mut checked: bool = false;
    let mut i: i64 = start;
    while (i < ((items).len() as i64)) {
        let mut other: crate::value::Value = bbp_rt::idx_nobc(&(items)[..], (i) as usize);
        if crate::value::is_hole(other) {
            return crate::value::js_hole();
        }
        if (other == key) {
            return crate::value::number(((i) as f64));
        }
        if !(checked) {
            let mut slots: crate::value::Value = { let _a2 = job.heap.intrinsic_keys.equiv_key; let _a3: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.slots); crate::compiler_fields::field_value(job.heap, _a2, &_a3) };
            if ((((!(crate::value::is_object(slots)) || ({ let _a4 = ((crate::value::id(slots)) as i64); crate::source_vm::node(&*(job.heap), _a4) }.kind != 0i8)) || ({ let _a5 = { let _a6 = ((crate::value::id(slots)) as i64); crate::source_vm::object_element(&*(job.heap), _a6, 2i64) }; protocol_key(job.heap, _a5) } != job.heap.intrinsic_keys.equiv)) || ({ let _a7 = job.heap.intrinsic_keys.equiv; data_slot(job.heap, key, _a7) } != job.heap.intrinsic_keys.keyword_equiv)) || !({ let _a8 = job.heap.intrinsic_keys.iequiv; no_demand(job, _a8, key) })) {
                return crate::value::js_hole();
            }
            checked = true;
        }
        if (!(crate::value::is_undefined(other)) && !(crate::value::is_null(other))) {
            let mut spelling: crate::value::Value = { let _a9 = job.heap.intrinsic_keys.fqn; data_slot(job.heap, other, _a9) };
            if !(crate::value::is_string(spelling)) {
                return crate::value::js_hole();
            }
            if crate::source_vm::same_text(&*(job.heap), spelling, fqn) {
                let mut test: crate::value::Value = { let _a10 = Intrinsic::KeywordOf; runtime_value(job.heap, _a10, other) };
                if crate::value::is_hole(test) {
                    return crate::value::js_hole();
                }
                if !(crate::value::is_undefined(test)) {
                    return crate::value::number(((i) as f64));
                }
            }
        }
        i = (i).wrapping_add(2i64);
    }
    return crate::value::number(-1.0f64);
}

pub fn no_demand(job: &mut crate::source_vm::Job<'_>, mut name: crate::value::Value, mut receiver: crate::value::Value) -> bool {
    let mut set_row: u32 = crate::value::no_row();
    return demand_absent__ref_Job_Value_2(job, name, receiver, &mut set_row);
}

pub fn demand_absent__ref_Job_Value_2(job: &mut crate::source_vm::Job<'_>, mut name: crate::value::Value, mut receiver: crate::value::Value, set_row: &mut u32) -> bool {
    let mut ignored: u32 = 0u32;
    return demand_absent__ref_Job_Value(job, name, receiver, set_row, &mut ignored);
}

pub fn cons_cell(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    
    
    let mut kind: crate::value::Value = crate::realm::arg(args, 2i64);
    let mut tail: crate::value::Value = crate::realm::arg(args, 1i64);
    if (((((!(crate::value::is_object(tail)) || (!(crate::value::is_undefined(kind)) && (!(crate::value::is_string(kind)) || !(crate::source_vm::key_is(job.heap, kind, b"cons" as &[u8]))))) || ({ let _a0 = job.heap.intrinsic_keys.slot_first; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != crate::value::boolean(false))) || !(crate::value::is_object(job.heap.intrinsic_keys.vectors.impl_))) || ({ let _a2 = job.heap.intrinsic_keys.sequences.hooks; let _a3: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.hooks_impl); crate::compiler_fields::field_value(job.heap, _a2, &_a3) } != job.heap.intrinsic_keys.vectors.impl_)) || ({ let _a4 = Intrinsic::Implements; let _a5: [crate::value::Value; 3] = [job.heap.intrinsic_keys.sequences.seq_protocol, tail, crate::value::boolean(false)]; crate::compiler_hash::protocol_test(job, _a4, &_a5[..]) } != crate::value::boolean(true))) {
        return crate::value::js_hole();
    }
    return { let _a6 = job.heap.intrinsic_keys.sequences.cons_cell; let _a7: [crate::value::Value; 2] = [crate::realm::arg(args, 0i64), tail]; crate::construct_cache::stamped_cell(job.heap, _a6, &_a7[..]) };
}

pub fn string_parts(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    if (((args).len() as i64) == 1i64) {
        return { let _a0 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); string_part(job.heap, _a0) };
    }
    if (((args).len() as i64) > 9i64) {
        return crate::value::js_hole();
    }
    for &v in (args)[..].iter() {
        if (((!(crate::value::is_string(v)) && !(crate::value::is_number(v))) && !(crate::value::is_null(v))) && !(crate::value::is_undefined(v))) {
            return crate::value::js_hole();
        }
    }
    let mut pieces: bbp_rt::InlineVec<crate::value::Value, 9> = bbp_rt::InlineVec::new();
    for &v in (args)[..].iter() {
        let mut s: crate::value::Value = string_part(job.heap, v);
        if !(crate::value::is_string(s)) {
            return crate::value::js_hole();
        }
        (pieces).push(s);
    }
    return crate::regexp_replace::concat_pieces(job.heap, &(pieces)[..]);
}

pub fn string_part(h: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    if crate::value::is_string(v) {
        return v;
    }
    if crate::value::is_number(v) {
        return crate::source_vm::to_string(h, v);
    }
    if (crate::value::is_null(v) || crate::value::is_undefined(v)) {
        return crate::source_vm::key_named(h, b"" as &[u8]);
    }
    return crate::value::js_hole();
}

pub fn sequence_result__ref_Job_Intrinsic_2(job: &mut crate::source_vm::Job<'_>, mut op: Intrinsic, mut v: crate::value::Value) -> crate::value::Value {
    let mut method: crate::value::Value = crate::value::js_hole();
    return sequence_result__ref_Job_Intrinsic(job, op, v, &mut method);
}

pub fn direct_lookup(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    if ((((args).len() as i64) != 2i64) && (((args).len() as i64) != 3i64)) {
        return crate::value::js_hole();
    }
    let mut obj: crate::value::Value = args[(0i64) as usize];
    let mut key: crate::value::Value = args[(1i64) as usize];
    if (!(crate::value::is_object(obj)) || ({ let _a0 = ((crate::value::id(obj)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 0i8)) {
        return crate::value::js_hole();
    }
    
    let mut resolved: crate::value::Value = job.heap.intrinsic_keys.lookup_key;
    let mut kind: i64 = class_index({ let _a1 = job.heap.intrinsic_keys.kind; data_slot(job.heap, obj, _a1) });
    if ((kind != 28i64) && (kind != 65i64)) {
        return crate::value::js_hole();
    }
    if (({ let _a2 = job.heap.intrinsic_keys.slot_first; let _a3: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.on); crate::compiler_fields::field_value(job.heap, _a2, &_a3) } != crate::value::boolean(false)) || ({ let _a4 = job.heap.intrinsic_keys.op_paths; let _a5 = job.heap.intrinsic_keys.get; data_slot(job.heap, _a4, _a5) } != job.heap.intrinsic_keys.get_path)) {
        return crate::value::js_hole();
    }
    let mut method: crate::value::Value = crate::value::js_hole();
    let mut cache_idx: i64 = -1i64;
    let mut rshape: u32 = 0u32;
    let mut ptag: u32 = crate::value::no_row();
    let onode: crate::source_vm::Node = *({ let _a6 = ((crate::value::id(obj)) as i64); crate::source_vm::node(&*(job.heap), _a6) });
    if (((((((job.heap.method_sites).len() as i64) == 2048i64) && compiler_watches_fit(&*(job.heap))) && (job.heap.fault == crate::source_vm::Fault::None)) && !(crate::source_vm::initialized(&onode))) && crate::value::is_object(resolved)) {
        ptag = crate::source_vm::parent_tag(&*(job.heap), &onode);
        if (ptag != crate::value::no_row()) {
            rshape = crate::source_vm::shape_id(&onode);
            cache_idx = crate::source_vm::method_index(6u8, ((crate::value::id(resolved)) as i64), ((args).len() as i64), rshape, ptag);
            let site: &mut crate::source_vm::MethodSite = &mut job.heap.method_sites[(cache_idx) as usize];
            if (((((((site.epoch == job.heap.resolution.proto_epoch) && (site.op == 6u8)) && (site.key == crate::value::id(resolved))) && (((site.arity) as i64) == ((args).len() as i64))) && (site.shape == rshape)) && (site.kind == 0i8)) && (site.parent == ptag)) {
                method = site.result;
            } else if ((job.heap.resolution.completed_end != 0i64) && !(crate::source_vm::indexed(&onode))) {
                method = { let _a7 = crate::value::id(resolved); let _a8 = ((args).len() as i64); completed_method(job, cache_idx, 6u8, _a7, _a8, rshape, ptag) };
                if (crate::value::is_object(method) && !(crate::compiler_fields::ordinary_call(job.heap, method))) {
                    return crate::value::js_hole();
                }
            }
        }
    }
    if crate::value::is_hole(method) {
        let mut mask_name: crate::value::Value = { let _a9 = { let _a10: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.mask); crate::compiler_fields::field_value(job.heap, resolved, &_a10) }; protocol_key(job.heap, _a9) };
        let mut bits: crate::value::Value = data_slot(job.heap, obj, mask_name);
        let mut bit: crate::value::Value = { let _a11: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.bit); crate::compiler_fields::field_value(job.heap, resolved, &_a11) };
        if ((!(crate::value::is_number(bits)) || !(crate::value::is_number(bit))) || ((crate::source_vm::to_uint32(crate::value::num(bits)) & crate::source_vm::to_uint32(crate::value::num(bit))) == 0i64)) {
            return crate::value::js_hole();
        }
        let mut names_map: crate::value::Value = { let _a12 = job.heap.intrinsic_keys.table; let _a13: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.names); crate::compiler_fields::field_value(job.heap, _a12, &_a13) };
        let mut protocol: crate::value::Value = { let _a14 = { let _a15: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.key); crate::compiler_fields::field_value(job.heap, resolved, &_a15) }; cached_mapping(job.heap, names_map, _a14) };
        let mut dset: u32 = crate::value::no_row();
        let mut completed: u32 = 0u32;
        if !(demand_absent__ref_Job_Value(job, protocol, obj, &mut dset, &mut completed)) {
            return crate::value::js_hole();
        }
        let mut slots: crate::value::Value = { let _a16: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.slots); crate::compiler_fields::field_value(job.heap, resolved, &_a16) };
        if (!(crate::value::is_object(slots)) || ({ let _a17 = ((crate::value::id(slots)) as i64); crate::source_vm::node(&*(job.heap), _a17) }.kind != 0i8)) {
            return crate::value::js_hole();
        }
        let mut name: crate::value::Value = { let _a18 = { let _a19 = ((crate::value::id(slots)) as i64); let _a20 = ((args).len() as i64); crate::source_vm::object_element(&*(job.heap), _a19, _a20) }; protocol_key(job.heap, _a18) };
        method = data_slot(job.heap, obj, name);
        if !(crate::compiler_fields::ordinary_call(job.heap, method)) {
            return crate::value::js_hole();
        }
        if ((((((((((((((((cache_idx >= 0i64) && (dset != crate::value::no_row())) && crate::value::is_object(method)) && (job.heap.fault == crate::source_vm::Fault::None)) && !({ let _a21 = ((crate::value::id(obj)) as i64); crate::source_vm::find_own(job.heap, _a21, mask_name) }.found)) && !({ let _a22 = ((crate::value::id(obj)) as i64); crate::source_vm::find_own(job.heap, _a22, name) }.found)) && crate::value::is_object(names_map)) && { let _a23 = ((crate::value::id(resolved)) as i64); crate::source_vm::watch_proto(job.heap, _a23) }) && { let _a24 = ((crate::value::id(slots)) as i64); crate::source_vm::watch_proto(job.heap, _a24) }) && { let _a25 = ((crate::value::id(job.heap.intrinsic_keys.table)) as i64); crate::source_vm::watch_proto(job.heap, _a25) }) && crate::source_vm::watch_collection(job.heap, 0u8, ((dset) as i64))) && { let _a26 = crate::realm::set_prototype_row(); crate::source_vm::watch_proto(job.heap, _a26) }) && { let _a27 = ((crate::value::id(method)) as i64); crate::source_vm::watch_proto(job.heap, _a27) }) && { let _a28 = crate::realm::function_prototype_row(); crate::source_vm::watch_proto(job.heap, _a28) }) && { let _a29 = ((crate::value::id(names_map)) as i64); crate::source_vm::watch_collection(job.heap, 2u8, _a29) }) && { let _a30 = crate::realm::map_prototype_row(); crate::source_vm::watch_proto(job.heap, _a30) }) {
            { let _ix31 = (cache_idx) as usize; let _rhs32 = crate::source_vm::MethodSite { result: method, epoch: job.heap.resolution.proto_epoch, key: crate::value::id(resolved), shape: rshape, parent: ptag, arity: ((((args).len() as i64)) as u8), op: 6u8, kind: 0i8, flags: 1u8, }; job.heap.method_sites[_ix31] = _rhs32; }
        } else if ((completed != 0u32) && (cache_idx >= 0i64)) {
            { let _a33 = ((args).len() as i64); let _a34 = crate::value::js_hole(); let _a35 = crate::value::js_hole(); publish_method(job.heap, completed, cache_idx, 6u8, resolved, _a33, obj, slots, name, method, mask_name, _a34, _a35, names_map) };
        }
    }
    let mut result: crate::value::Value = crate::value::js_hole();
    if (kind == 28i64) {
        if (method != if (((args).len() as i64) == 2i64) {
            job.heap.intrinsic_keys.array2
        } else { job.heap.intrinsic_keys.array3 }) {
            return crate::value::js_hole();
        }
        let mut a: crate::value::Value = { let _a36 = job.heap.intrinsic_keys.array; data_slot(job.heap, obj, _a36) };
        let mut pos: crate::value::Value = { let _a37: [crate::value::Value; 2] = [a, key]; keyword_index(job, &_a37[..]) };
        if !(crate::value::is_number(pos)) {
            return crate::value::js_hole();
        }
        result = if (crate::value::num(pos) >= 0.0f64) {
            { let _a38 = (((crate::value::num(pos)) as i64)).wrapping_add(1i64); dense_slot(&*(job.heap), a, _a38) }
        } else if (((args).len() as i64) == 2i64) {
            crate::value::js_null()
        } else { bbp_rt::idx_nobc(&(args)[..], (2i64) as usize) };
    } else {
        result = { let _a39 = ((args).len() as i64); record_field(job.heap, method, obj, key, _a39) };
    }
    return if (result == job.heap.intrinsic_keys.no_branch) {
        crate::value::js_hole()
    } else { result };
}

pub fn keyword_index(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut arr: crate::value::Value = crate::realm::arg(args, 0i64);
    let mut key: crate::value::Value = crate::realm::arg(args, 1i64);
    let mut from: crate::value::Value = crate::realm::arg(args, 2i64);
    let mut i: i64 = if crate::value::is_undefined(from) {
        0i64
    } else { crate::source_vm::number_index(from) };
    if (((((i < 0i64) || !(crate::value::is_object(arr))) || ({ let _a0 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 1i8)) || crate::source_vm::initialized({ let _a1 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(job.heap), _a1) })) || !(crate::value::is_object(key))) {
        return crate::value::js_hole();
    }
    let mut length: i64 = (({ let _a2 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.length) as i64);
    if ((length > 128i64) || (length > (({ let _a3 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.count) as i64))) {
        return crate::value::js_hole();
    }
    let row: crate::source_vm::Node = *({ let _a4 = ((crate::value::id(arr)) as i64); crate::source_vm::node(&*(job.heap), _a4) });
    if crate::source_vm::bitmap_array(&row) {
        let mut items: bbp_rt::InlineVec<crate::value::Value, 128> = bbp_rt::InlineVec::new();
        for j in 0i64..(length) {
            { let _pv5 = crate::source_vm::array_slot(&*(job.heap), &row, j); (items).push(_pv5) };
        }
        return named_position(job, &(items)[..], key, i);
    }
    let _run = bbp_rt::SmallSlice::<_, 8>::from_slice({ let _a6 = ((row.start) as i64); crate::source_vm::run__cref_Heap_i64(&*(job.heap), _a6, length) });
    return named_position(job, &_run[..], key, i);
}

pub fn record_field(h: &mut crate::source_vm::Heap, mut method: crate::value::Value, mut obj: crate::value::Value, mut key: crate::value::Value, arity: i64) -> crate::value::Value {
    
    let mut f: crate::value::Value = method;
    if (arity == 2i64) {
        if !({ let _a0 = h.intrinsic_keys.example2; same_template(&*(h), f, _a0) }) {
            return crate::value::js_hole();
        }
        let mut name: crate::value::Value = { let _a1 = { let _a2 = h.intrinsic_keys.name_slot; bound_value(&*(h), f, _a2) }; protocol_key(h, _a1) };
        f = data_slot(h, obj, name);
    }
    if !({ let _a3 = h.intrinsic_keys.example3; same_template(&*(h), f, _a3) }) {
        return crate::value::js_hole();
    }
    let mut owner: crate::value::Value = { let _a4 = h.intrinsic_keys.type_slot; bound_value(&*(h), f, _a4) };
    let mut pos: crate::value::Value = { let _a5 = { let _a6 = h.intrinsic_keys.field_index; data_slot(h, owner, _a6) }; cached_mapping(h, _a5, key) };
    let mut i: i64 = crate::source_vm::number_index(pos);
    if (i < 0i64) {
        return crate::value::js_hole();
    }
    let mut members: crate::value::Value = { let _a7 = h.intrinsic_keys.members; data_slot(h, owner, _a7) };
    let mut field: crate::value::Value = { let _a8 = dense_slot(&*(h), members, i); crate::numeric_calls::trace_key(&*(h), _a8) };
    if (!(crate::value::is_string(field)) || (crate::source_vm::index(h, field) >= 0i64)) {
        return crate::value::js_hole();
    }
    let mut own: crate::source_vm::Own = { let _a9 = ((crate::value::id(obj)) as i64); crate::source_vm::find_own(h, _a9, field) };
    return if (own.found && !(crate::value::is_accessor(own.value))) {
        own.value
    } else { crate::value::js_hole() };
}

pub fn same_template(h: &crate::source_vm::Heap, mut a: crate::value::Value, mut b: crate::value::Value) -> bool {
    return ((((crate::value::is_object(a) && crate::value::is_object(b)) && ({ let _a0 = ((crate::value::id(a)) as i64); crate::source_vm::node(h, _a0) }.kind == 2i8)) && ({ let _a1 = ((crate::value::id(b)) as i64); crate::source_vm::node(h, _a1) }.kind == 2i8)) && ({ let _a2 = ((crate::value::id(a)) as i64); crate::source_vm::node(h, _a2) }.function == { let _a3 = ((crate::value::id(b)) as i64); crate::source_vm::node(h, _a3) }.function));
}

pub fn stamp_value(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value, test: bool) -> crate::value::Value {
    
    
    if (!(crate::value::is_symbol(job.heap.intrinsic_keys.brand_id)) || !(crate::value::is_object(job.heap.intrinsic_keys.brand))) {
        return crate::value::js_hole();
    }
    if test {
        if ({ let _a0 = job.heap.intrinsic_keys.brand; let _a1: crate::compiler_fields::FieldPosition = *(&job.heap.intrinsic_keys.fields.brand_has); crate::compiler_fields::field_value(job.heap, _a0, &_a1) } != job.heap.intrinsic_keys.brand_has) {
            return crate::value::js_hole();
        }
        if !(crate::value::is_object(v)) {
            return crate::value::boolean(false);
        }
        let (mut i, _) = { let _a2 = job.heap.intrinsic_keys.brand_id; crate::private::private_find(job.heap, v, _a2) };
        return crate::value::boolean((i >= 0i64));
    }
    if ((((!(crate::value::is_object(v)) || ({ let _a3 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.kind != 0i8)) || !(crate::value::is_undefined({ let _a4: crate::source_vm::Node = *({ let _a5 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(job.heap), _a5) }); crate::source_vm::metadata(&_a4, &(job.heap.extras)[..]) }))) || !({ let _a6 = ((crate::value::id(v)) as i64); crate::source_vm::writable(&*(job), _a6) })) || !(can_stamp(job.heap))) {
        return crate::value::js_hole();
    }
    { let _a7 = ((crate::value::id(v)) as i64); let _a8 = crate::source_vm::compact_link(job.heap.intrinsic_keys.brand_id); crate::source_vm::set_metadata(job.heap, _a7, _a8) };
    return crate::value::js_undefined();
}

pub fn kind_bits(args: &[crate::value::Value]) -> crate::value::Value {
    let mut k: crate::value::Value = crate::realm::arg(args, 0i64);
    if !(crate::value::is_number(k)) {
        return crate::value::js_hole();
    }
    let mut i: i64 = class_index(k);
    if ((i < 0i64) || (i >= 96i64)) {
        return crate::value::boolean(false);
    }
    let mut bits: crate::value::Value = { let _a0 = (1i64).wrapping_add((i / 32i64)); crate::realm::arg(args, _a0) };
    if !(crate::value::is_number(bits)) {
        return crate::value::js_hole();
    }
    return crate::value::boolean((((crate::source_vm::to_uint32(crate::value::num(bits))).wrapping_shr(((i & 31i64)) as u32) & 1i64) != 0i64));
}



pub fn bind_intrinsic(h: &mut crate::source_vm::Heap, mut table: crate::value::Value, name: &[u8], mut op: Intrinsic) {
    let mut value: crate::value::Value = binding(h, table, name);
    if ((crate::value::is_object(value) && (((crate::value::id(value)) as i64) < ((h.intrinsics).len() as i64))) && ({ let _a0 = ((crate::value::id(value)) as i64); crate::source_vm::node(&*(h), _a0) }.kind == 2i8)) {
        { let _ix1 = (crate::value::id(value)) as usize; let _rhs2 = op; h.intrinsics[_ix1] = _rhs2; }
    }
}

pub fn binding(h: &mut crate::source_vm::Heap, mut table: crate::value::Value, name: &[u8]) -> crate::value::Value {
    let (mut value, mut found) = { let _a0 = crate::source_vm::key_named(h, name); crate::source_vm::own_property(h, table, _a0) };
    return if found {
        value
    } else { crate::value::js_hole() };
}

pub fn capture_slot(h: &crate::source_vm::Heap, mut closure: crate::value::Value, mut sentinel: crate::value::Value, delegate: bool) -> i64 {
    if (!(crate::value::is_object(closure)) || ({ let _a0 = ((crate::value::id(closure)) as i64); crate::source_vm::node(h, _a0) }.kind != 2i8)) {
        return -1i64;
    }
    let mut result: i64 = -1i64;
    for i in 0u32..({ let _a1 = ((crate::value::id(closure)) as i64); crate::source_vm::node(h, _a1) }.count) {
        let mut v: crate::value::Value = bound_value(h, closure, ((i) as i64));
        if if delegate {
            crate::value::is_string(v)
        } else { (v == sentinel) } {
            if (result != -1i64) {
                return -1i64;
            }
            result = ((i) as i64);
        }
    }
    return result;
}

pub fn cell_keys(h: &mut crate::source_vm::Heap, mut t: crate::value::Value) -> CellKeys {
    return CellKeys { indexed_seq: binding(h, t, b"IndexedSeqCell" as &[u8]), indexed_class: binding(h, t, b"indexedClass" as &[u8]), lazy_fn: crate::source_vm::key_named(h, b"fn$LKEY" as &[u8]), sequence: crate::source_vm::key_named(h, b"s$LKEY" as &[u8]), chunk: crate::source_vm::key_named(h, b"chunk$LKEY" as &[u8]), state: crate::source_vm::key_named(h, b"state$LKEY" as &[u8]), atom_state: crate::source_vm::key_named(h, b"state" as &[u8]), record: crate::source_vm::key_named(h, b"cljs$lang$record$$LKEY" as &[u8]), view: crate::source_vm::key_named(h, b"view$LKEY" as &[u8]), indexed: crate::source_vm::key_named(h, b"indexed$LKEY" as &[u8]), cell: crate::source_vm::key_named(h, b"cljs$lang$cell$$LKEY" as &[u8]), i: crate::source_vm::key_named(h, b"i$LKEY" as &[u8]), vec: crate::source_vm::key_named(h, b"vec$LKEY" as &[u8]), base: crate::source_vm::key_named(h, b"base$LKEY" as &[u8]), chunked: crate::source_vm::key_named(h, b"chunked" as &[u8]), };
}

pub fn install_intrinsics(h: &mut crate::source_vm::Heap, mut table: crate::value::Value) {
    if (!(crate::value::is_object(table)) || ({ let _a0 = ((crate::value::id(table)) as i64); crate::source_vm::node(&*(h), _a0) }.kind != 0i8)) {
        return;
    }
    if (h.resolution.completed_epoch != 0u32) {
        crate::source_vm::reset_completed(h);
    }
    { let _rn1 = (((h.nodes).len() as i64)) as usize; let _rv2 = Intrinsic::None; (h.intrinsics).resize_with_val(_rn1, _rv2) };
    { let _a3 = Intrinsic::TestCounted; bind_intrinsic(h, table, b"isCounted" as &[u8], _a3) };
    { let _a4 = Intrinsic::TestSequential; bind_intrinsic(h, table, b"isSequential" as &[u8], _a4) };
    { let _a5 = Intrinsic::TestSeq; bind_intrinsic(h, table, b"isSeq" as &[u8], _a5) };
    { let _a6 = Intrinsic::TestMap; bind_intrinsic(h, table, b"isMap" as &[u8], _a6) };
    { let _a7 = Intrinsic::TestSet; bind_intrinsic(h, table, b"isSet" as &[u8], _a7) };
    { let _a8 = Intrinsic::TestVector; bind_intrinsic(h, table, b"isVector" as &[u8], _a8) };
    { let _a9 = Intrinsic::TestList; bind_intrinsic(h, table, b"isList" as &[u8], _a9) };
    { let _a10 = Intrinsic::TestColl; bind_intrinsic(h, table, b"isColl" as &[u8], _a10) };
    { let _a11 = Intrinsic::TestMapEntry; bind_intrinsic(h, table, b"isMapEntry" as &[u8], _a11) };
    { let _a12 = Intrinsic::TestChunkedSeq; bind_intrinsic(h, table, b"isChunkedSeq" as &[u8], _a12) };
    { let _a13 = Intrinsic::Equal; bind_intrinsic(h, table, b"equal" as &[u8], _a13) };
    { let _a14 = Intrinsic::FoldRange; bind_intrinsic(h, table, b"foldRangeSteps" as &[u8], _a14) };
    { let _a15 = Intrinsic::ReduceVector; bind_intrinsic(h, table, b"vectorReduce" as &[u8], _a15) };
    { let _a16 = Intrinsic::PushTail; bind_intrinsic(h, table, b"vectorPushTail" as &[u8], _a16) };
    { let _a17 = Intrinsic::EditIntegerMap; bind_intrinsic(h, table, b"editIntegerMap" as &[u8], _a17) };
    { let _a18 = Intrinsic::Hash; bind_intrinsic(h, table, b"hash" as &[u8], _a18) };
    { let _a19 = Intrinsic::Decode; bind_intrinsic(h, table, b"bbpDecode" as &[u8], _a19) };
    { let _a20 = Intrinsic::EnvironmentSnapshots; bind_intrinsic(h, table, b"bbpEnvironmentSnapshots" as &[u8], _a20) };
    { let _a21 = Intrinsic::ReaderCopy; bind_intrinsic(h, table, b"bbpReaderCopy" as &[u8], _a21) };
    { let _a22 = Intrinsic::MapCall; bind_intrinsic(h, table, b"mapCall" as &[u8], _a22) };
    { let _a23 = Intrinsic::VectorCall; bind_intrinsic(h, table, b"vectorCall" as &[u8], _a23) };
    { let _a24 = Intrinsic::Lookup; bind_intrinsic(h, table, b"lookup" as &[u8], _a24) };
    { let _a25 = Intrinsic::VectorFromArray; bind_intrinsic(h, table, b"vectorFromArray" as &[u8], _a25) };
    { let _a26 = Intrinsic::LazySequence; bind_intrinsic(h, table, b"lazySequence" as &[u8], _a26) };
    { let _a27 = Intrinsic::Cons; bind_intrinsic(h, table, b"cons" as &[u8], _a27) };
    { let _a28 = Intrinsic::List; bind_intrinsic(h, table, b"list" as &[u8], _a28) };
    { let _a29 = Intrinsic::Str; bind_intrinsic(h, table, b"str" as &[u8], _a29) };
    { let _a30 = Intrinsic::ViewOf; bind_intrinsic(h, table, b"viewOf" as &[u8], _a30) };
    { let _a31 = Intrinsic::IsView; bind_intrinsic(h, table, b"isView" as &[u8], _a31) };
    { let _a32 = Intrinsic::LazyOf; bind_intrinsic(h, table, b"lazyOf" as &[u8], _a32) };
    { let _a33 = Intrinsic::IsLazy; bind_intrinsic(h, table, b"isLazy" as &[u8], _a33) };
    { let _a34 = Intrinsic::ChunkedConsOf; bind_intrinsic(h, table, b"chunkedConsOf" as &[u8], _a34) };
    { let _a35 = Intrinsic::IsChunkedCons; bind_intrinsic(h, table, b"isChunkedCons" as &[u8], _a35) };
    { let _a36 = Intrinsic::ChunkOf; bind_intrinsic(h, table, b"chunkOf" as &[u8], _a36) };
    { let _a37 = Intrinsic::IsMapTransient; bind_intrinsic(h, table, b"isMapTransient" as &[u8], _a37) };
    { let _a38 = Intrinsic::TransientSetOf; bind_intrinsic(h, table, b"transientSetOf" as &[u8], _a38) };
    { let _a39 = Intrinsic::IsTransientCell; bind_intrinsic(h, table, b"isTransientCell" as &[u8], _a39) };
    { let _a40 = Intrinsic::IsTransient; bind_intrinsic(h, table, b"isTransient" as &[u8], _a40) };
    { let _a41 = Intrinsic::IsAtomCell; bind_intrinsic(h, table, b"isAtomCell" as &[u8], _a41) };
    { let _a42 = Intrinsic::QueueHas; bind_intrinsic(h, table, b"queueHas" as &[u8], _a42) };
    { let _a43 = Intrinsic::RecordTypeOf; bind_intrinsic(h, table, b"recordTypeOf" as &[u8], _a43) };
    { let _a44 = Intrinsic::IsTypeValue; bind_intrinsic(h, table, b"isTypeValue" as &[u8], _a44) };
    { let _a45 = Intrinsic::HashChars; bind_intrinsic(h, table, b"hashChars" as &[u8], _a45) };
    { let _a46 = Intrinsic::HashNamed; bind_intrinsic(h, table, b"hashNamed" as &[u8], _a46) };
    { let _a47 = Intrinsic::HashInt; bind_intrinsic(h, table, b"hashInt" as &[u8], _a47) };
    { let _a48 = Intrinsic::MixCollectionHash; bind_intrinsic(h, table, b"mixCollectionHash" as &[u8], _a48) };
    { let _a49 = Intrinsic::HashNodeFind; bind_intrinsic(h, table, b"hashNodeFind" as &[u8], _a49) };
    { let _a50 = Intrinsic::Implements; bind_intrinsic(h, table, b"implementsHook" as &[u8], _a50) };
    { let _a51 = Intrinsic::Satisfies; bind_intrinsic(h, table, b"satisfiesHook" as &[u8], _a51) };
    { let _a52 = Intrinsic::DefaultAtom; bind_intrinsic(h, table, b"atom" as &[u8], _a52) };
    { let _a53 = Intrinsic::Deref; bind_intrinsic(h, table, b"derefProtocol" as &[u8], _a53) };
    { let _a54 = Intrinsic::AtomRead; bind_intrinsic(h, table, b"deref" as &[u8], _a54) };
    { let _a55 = Intrinsic::SwapAtom; bind_intrinsic(h, table, b"swap" as &[u8], _a55) };
    { let _a56 = Intrinsic::SameItems; bind_intrinsic(h, table, b"bbpSameItems" as &[u8], _a56) };
    { let _a57 = Intrinsic::EqualPair; bind_intrinsic(h, table, b"equalPair" as &[u8], _a57) };
    { let _a58 = Intrinsic::NotStructural; bind_intrinsic(h, table, b"bbpNotStructural" as &[u8], _a58) };
    { let _a59 = Intrinsic::HashOrdered; bind_intrinsic(h, table, b"hashOrderedColl" as &[u8], _a59) };
    { let _a60 = Intrinsic::HashPath; bind_intrinsic(h, table, b"hashPath" as &[u8], _a60) };
    { let _a61 = Intrinsic::DirectCount; bind_intrinsic(h, table, b"count" as &[u8], _a61) };
    { let _a62 = Intrinsic::AppendOne; bind_intrinsic(h, table, b"conj" as &[u8], _a62) };
    { let _a63 = Intrinsic::AppendOne; bind_intrinsic(h, table, b"conj2" as &[u8], _a63) };
    { let _a64 = Intrinsic::VectorConj; bind_intrinsic(h, table, b"vectorConj" as &[u8], _a64) };
    { let _a65 = Intrinsic::Meta; bind_intrinsic(h, table, b"meta" as &[u8], _a65) };
    { let _a66 = Intrinsic::MetaSlot; bind_intrinsic(h, table, b"metaSlot" as &[u8], _a66) };
    { let _a67 = Intrinsic::MetaOf; bind_intrinsic(h, table, b"metaOf" as &[u8], _a67) };
    { let _a68 = Intrinsic::PreservedMeta; bind_intrinsic(h, table, b"preservedMeta" as &[u8], _a68) };
    { let _a69 = Intrinsic::ResetAtom; bind_intrinsic(h, table, b"resetAtom" as &[u8], _a69) };
    { let _a70 = Intrinsic::LazyRealized; bind_intrinsic(h, table, b"lazyRealized" as &[u8], _a70) };
    { let _a71 = Intrinsic::LazyStep; bind_intrinsic(h, table, b"lazyStep" as &[u8], _a71) };
    { let _a72 = Intrinsic::VectorNth; bind_intrinsic(h, table, b"vectorNth" as &[u8], _a72) };
    { let _a73 = Intrinsic::HashNodeAssoc; bind_intrinsic(h, table, b"hashNodeAssoc" as &[u8], _a73) };
    { let _a74 = Intrinsic::VisitTrie; bind_intrinsic(h, table, b"bbpVisitTrie" as &[u8], _a74) };
    { let _a75 = Intrinsic::BuildTrie; bind_intrinsic(h, table, b"bbpBuildTrie" as &[u8], _a75) };
    { let _a76 = Intrinsic::ReadyRoot; bind_intrinsic(h, table, b"bbpReadyRoot" as &[u8], _a76) };
    { let _a77 = Intrinsic::Demanded; bind_intrinsic(h, table, b"bbpDemanded" as &[u8], _a77) };
    { let _a78 = Intrinsic::ReduceChunk; bind_intrinsic(h, table, b"bbpReduceChunk" as &[u8], _a78) };
    { let _a79 = Intrinsic::ChunkItem; bind_intrinsic(h, table, b"chunkItem" as &[u8], _a79) };
    { let _a80 = Intrinsic::Encode; bind_intrinsic(h, table, b"bbpEncode" as &[u8], _a80) };
    { let _a81 = Intrinsic::EncodePairs; bind_intrinsic(h, table, b"bbpEncodePairs" as &[u8], _a81) };
    { let _a82 = Intrinsic::Stamp; bind_intrinsic(h, table, b"stamp" as &[u8], _a82) };
    { let _a83 = Intrinsic::Stamped; bind_intrinsic(h, table, b"stamped" as &[u8], _a83) };
    { let _a84 = Intrinsic::Get; bind_intrinsic(h, table, b"get" as &[u8], _a84) };
    { let _a85 = Intrinsic::Seq; bind_intrinsic(h, table, b"seq" as &[u8], _a85) };
    { let _a86 = Intrinsic::First; bind_intrinsic(h, table, b"first" as &[u8], _a86) };
    { let _a87 = Intrinsic::Rest; bind_intrinsic(h, table, b"rest" as &[u8], _a87) };
    { let _a88 = Intrinsic::Next; bind_intrinsic(h, table, b"next" as &[u8], _a88) };
    { let _a89 = Intrinsic::Keyword; bind_intrinsic(h, table, b"keyword" as &[u8], _a89) };
    { let _a90 = Intrinsic::KeywordOf; bind_intrinsic(h, table, b"keywordOf" as &[u8], _a90) };
    { let _a91 = Intrinsic::SymbolOf; bind_intrinsic(h, table, b"symbolOf" as &[u8], _a91) };
    { let _a92 = Intrinsic::VectorStore; bind_intrinsic(h, table, b"vectorStore" as &[u8], _a92) };
    { let _a93 = Intrinsic::HoldsVector; bind_intrinsic(h, table, b"holdsVector" as &[u8], _a93) };
    { let _a94 = Intrinsic::IsEntry; bind_intrinsic(h, table, b"isEntryCell" as &[u8], _a94) };
    { let _a95 = Intrinsic::MapOf; bind_intrinsic(h, table, b"mapOf" as &[u8], _a95) };
    { let _a96 = Intrinsic::CellOf; bind_intrinsic(h, table, b"cellOf" as &[u8], _a96) };
    { let _a97 = Intrinsic::IsCell; bind_intrinsic(h, table, b"isCell" as &[u8], _a97) };
    { let _a98 = Intrinsic::RuntimeKind; bind_intrinsic(h, table, b"runtimeKind" as &[u8], _a98) };
    { let _a99 = Intrinsic::OwnedKind; bind_intrinsic(h, table, b"ownedKind" as &[u8], _a99) };
    { let _a100 = Intrinsic::KindIn; bind_intrinsic(h, table, b"kindIn" as &[u8], _a100) };
    { let _a101 = Intrinsic::SlotWrites; bind_intrinsic(h, table, b"slotWrites" as &[u8], _a101) };
    { let _a102 = Intrinsic::Extended; bind_intrinsic(h, table, b"extendedMethod" as &[u8], _a102) };
    { let _a103 = Intrinsic::Builtin; bind_intrinsic(h, table, b"builtin" as &[u8], _a103) };
    { let _a104 = Intrinsic::KeyMethod; bind_intrinsic(h, table, b"keyMethod" as &[u8], _a104) };
    { let _a105 = Intrinsic::ArrayIndex; bind_intrinsic(h, table, b"arrayIndex" as &[u8], _a105) };
    let mut two: crate::value::Value = binding(h, table, b"record2" as &[u8]);
    let mut three: crate::value::Value = binding(h, table, b"record3" as &[u8]);
    let mut witness: crate::value::Value = binding(h, table, b"witness" as &[u8]);
    let mut storage: i64 = crate::private::private_row(&*(h), witness);
    let mut identity: crate::value::Value = if ((storage >= 0i64) && (crate::source_vm::key_count(crate::source_vm::node(&*(h), storage)) == 1u32)) {
        crate::source_vm::dict_at(&*(h), storage, 0i64).key
    } else if crate::value::is_object(witness) {
        { let _a106: crate::source_vm::Node = *({ let _a107 = ((crate::value::id(witness)) as i64); crate::source_vm::node(&*(h), _a107) }); crate::source_vm::metadata(&_a106, &(h.extras)[..]) }
    } else { crate::value::js_hole() };
    h.intrinsic_keys = IntrinsicKeys { fields: crate::compiler_fields::CompilerFields { on: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, builtin: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, program: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, extended: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, names: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, info: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, demand: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, slots: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, mask: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, key: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, bit: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_add: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_has: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, brand_proto: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_object: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, global_math: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, array_is_array: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, array_from: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, math_imul: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_impl: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_ext: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_pred: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, pred_slot: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, hooks_satisfies: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, root_proxy: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, reg: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, demand_host: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_slice: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_ctor: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, proto_push: crate::compiler_fields::FieldPosition { name: crate::value::js_hole(), shape: 0u32, offset: -1i64, }, call: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, get: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, has: crate::compiler_fields::PrototypeField { owner: crate::value::js_hole(), method: crate::value::js_hole(), shape: 0u32, offset: 0i64, receiver_shape: 0u32, }, }, map_cell: crate::compiler_trie::MapCellKeys { ctor: crate::value::js_hole(), proto: crate::value::js_hole(), brand: crate::value::js_hole(), parent: crate::value::js_hole(), instance: crate::value::js_hole(), identity: crate::value::js_hole(), shape: 0u32, nil_key: crate::value::js_hole(), }, walk: crate::compiler_reduce::WalkKeys { entry: [crate::value::js_hole(); 2i64 as usize], vector: [crate::value::js_hole(); 2i64 as usize], fixed: [crate::value::js_hole(); 2i64 as usize], fn_call: crate::value::js_hole(), sequence: crate::value::js_hole(), walk: crate::value::js_hole(), integer: crate::value::js_hole(), reduced: crate::value::js_hole(), slots: crate::value::js_hole(), }, folds: crate::compiler_folds::fold_keys(h, table), comparison: crate::compiler_comparison::comparison_keys(h, table), trie: crate::compiler_trie::trie_keys(h, table), routing_shape: 0u32, paths: crate::compiler_values::valuepath_keys(h, table), dispatch: crate::compiler_dispatch::DispatchKeys { get_key: crate::value::js_hole(), get_val: crate::value::js_hole(), maps: crate::value::js_hole(), sets: crate::value::js_hole(), maps_has: crate::value::js_hole(), sets_get: crate::value::js_hole(), array_lookup: crate::value::js_hole(), hash_lookup: crate::value::js_hole(), array_key: crate::value::js_hole(), hash_key: crate::value::js_hole(), arities: -1i64, resolved: -1i64, nth: crate::value::js_hole(), count: crate::value::js_hole(), conj: crate::value::js_hole(), from: crate::value::js_hole(), native: crate::value::js_hole(), external: crate::value::js_hole(), external_key: crate::value::js_hole(), cell: crate::value::js_hole(), dispatcher: crate::value::js_hole(), size: crate::value::js_hole(), default_name: crate::value::js_hole(), null_name: crate::value::js_hole(), bool_name: crate::value::js_hole(), array_name: crate::value::js_hole(), }, vectors: crate::compiler_vector::vector_keys(h, table), atoms: crate::compiler_atom::atom_keys(h, table), hashing: crate::compiler_hash::hash_keys(h, table), cells: cell_keys(h, table), registry: crate::compiler_registry::registry_keys(h, table), chunks: crate::compiler_chunks::chunk_keys(h, table), imports: crate::descriptor_import::import_keys(h, table), descriptors: crate::descriptor_export::descriptor_keys(h, table), sequences: sequence_keys(h, table), equiv_key: binding(h, table, b"equivKey" as &[u8]), callable_values: binding(h, table, b"ifnValues" as &[u8]), identifier: crate::source_vm::key_named(h, b"ns$LKEY" as &[u8]), name: crate::source_vm::key_named(h, b"name$LKEY" as &[u8]), keyword: crate::source_vm::key_named(h, b"keyword" as &[u8]), symbol: crate::source_vm::key_named(h, b"symbol" as &[u8]), meta: crate::source_vm::key_named(h, b"meta$LKEY" as &[u8]), brand: binding(h, table, b"stampBrand" as &[u8]), brand_has: binding(h, table, b"has" as &[u8]), brand_add: binding(h, table, b"add" as &[u8]), brand_id: identity, parent: binding(h, table, b"parent" as &[u8]), instance_proto: binding(h, table, b"instancePrototype" as &[u8]), add: crate::source_vm::key_named(h, b"add" as &[u8]), prototype_name: crate::source_vm::key_named(h, b"prototype" as &[u8]), lookup_key: binding(h, table, b"lookupKey" as &[u8]), example2: two, example3: three, type_slot: { let _a108 = binding(h, table, b"exampleType" as &[u8]); capture_slot(&*(h), three, _a108, false) }, name_slot: { let _a109 = crate::value::js_hole(); capture_slot(&*(h), two, _a109, true) }, array2: binding(h, table, b"arrayMap2" as &[u8]), array3: binding(h, table, b"arrayMap3" as &[u8]), slot_first: binding(h, table, b"slotFirst" as &[u8]), op_paths: binding(h, table, b"operationPaths" as &[u8]), get_path: binding(h, table, b"getPath" as &[u8]), no_branch: binding(h, table, b"noBranch" as &[u8]), method_names: crate::source_vm::key_named(h, b"methodNames" as &[u8]), field_index: crate::source_vm::key_named(h, b"fieldIndex" as &[u8]), members: crate::source_vm::key_named(h, b"members" as &[u8]), call_key: crate::source_vm::key_named(h, b"call" as &[u8]), on: crate::source_vm::key_named(h, b"on" as &[u8]), key: crate::source_vm::key_named(h, b"key" as &[u8]), bit: crate::source_vm::key_named(h, b"bit" as &[u8]), table: table, keywords: binding(h, table, b"internedKeywords" as &[u8]), owned: binding(h, table, b"owned" as &[u8]), kind: crate::source_vm::key_named(h, b"cljs$lang$kind$$LKEY" as &[u8]), fqn: crate::source_vm::key_named(h, b"fqn$LKEY" as &[u8]), spelling: crate::source_vm::key_named(h, b"str$LKEY" as &[u8]), count: crate::source_vm::key_named(h, b"cnt$LKEY" as &[u8]), array: crate::source_vm::key_named(h, b"arr$LKEY" as &[u8]), cell: crate::source_vm::key_named(h, b"cell$LKEY" as &[u8]), get: crate::source_vm::key_named(h, b"get" as &[u8]), has: crate::source_vm::key_named(h, b"has" as &[u8]), extended: crate::source_vm::key_named(h, b"extended" as &[u8]), info: crate::source_vm::key_named(h, b"info" as &[u8]), mask: crate::source_vm::key_named(h, b"mask" as &[u8]), demand: crate::source_vm::key_named(h, b"demand" as &[u8]), slots: crate::source_vm::key_named(h, b"slots" as &[u8]), iequiv: crate::source_vm::key_named(h, b"IEquiv" as &[u8]), equiv: crate::source_vm::key_named(h, b"cljs$core$IEquiv$_equiv$arity$2$LKEY" as &[u8]), keyword_equiv: binding(h, table, b"keywordEquiv" as &[u8]), symbol_equiv: binding(h, table, b"symbolEquiv" as &[u8]), };
    h.intrinsic_keys.dispatch = crate::compiler_dispatch::install_dispatch(h, table);
    h.intrinsic_keys.walk = crate::compiler_reduce::install_walk(h, table);
    h.intrinsic_keys.routing_shape = crate::compiler_trie::trie_layout(h);
    h.intrinsic_keys.fields = crate::compiler_fields::compiler_fields(h);
    h.intrinsic_keys.map_cell = crate::compiler_trie::map_cell_keys(h, table);
}

pub fn sequence_keys(h: &mut crate::source_vm::Heap, mut table: crate::value::Value) -> SequenceKeys {
    return SequenceKeys { lazy_cell: binding(h, table, b"LazySeqCell" as &[u8]), cons_cell: binding(h, table, b"ConsCell" as &[u8]), seq_protocol: binding(h, table, b"seqProtocol" as &[u8]), seq_key: binding(h, table, b"seqKey" as &[u8]), first_key: binding(h, table, b"firstKey" as &[u8]), rest_key: binding(h, table, b"restKey" as &[u8]), next_key: binding(h, table, b"nextKey" as &[u8]), hooks: binding(h, table, b"protocolHooks" as &[u8]), program_method: crate::source_vm::key_named(h, b"programMethod" as &[u8]), extended: binding(h, table, b"extendedMethod" as &[u8]), index: crate::source_vm::key_named(h, b"i$LKEY" as &[u8]), empty: binding(h, table, b"emptyList" as &[u8]), self_seq: binding(h, table, b"selfSeqSlot" as &[u8]), cell_seq: binding(h, table, b"cellSeqSlot" as &[u8]), empty_seq: binding(h, table, b"emptySeqSlot" as &[u8]), view_seq: binding(h, table, b"viewSeqSlot" as &[u8]), cell_first: binding(h, table, b"cellFirstSlot" as &[u8]), empty_first: binding(h, table, b"emptyFirstSlot" as &[u8]), view_first: binding(h, table, b"viewFirstSlot" as &[u8]), list_rest: binding(h, table, b"listRestSlot" as &[u8]), cell_rest: binding(h, table, b"cellRestSlot" as &[u8]), empty_rest: binding(h, table, b"emptyRestSlot" as &[u8]), list_next: binding(h, table, b"listNextSlot" as &[u8]), empty_next: binding(h, table, b"emptyNextSlot" as &[u8]), };
}
