//! Resolve the executable core to an arena with stable lexical binding IDs.

use std::{borrow::Cow, collections::HashMap, fmt, ops::Range};

use crate::compiler_data::{CompilerLiteralKind, DatumView, Form, FormKind, Origin, Source};
use crate::macro_host::MacroHost;

use crate::{CollectionKind, NodeId, NodeKind, NumberKind, PrefixKind, SyntaxTree};

pub type Span = Range<usize>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct ExprId(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct LocalId(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct StringId(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct NamedLiteralId(pub usize);

/// Names share the owned UTF-16 table with strings, including generated names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NamedLiteral {
    pub namespace: Option<StringId>,
    pub name: StringId,
}

/// The finite executable JavaScript core; independent of interpreter Vars.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum CoreFnId {
    ExecTapFn,
    NamespaceClass,
    TaggedLiteralType,
    IteratorInit,
    IteratorStart,
    IndexedSeqFactory,
    UUIDFactory,
    RangeFactory,
    IntegerRangeFactory,
    PersistentTreeMapFactory,
    PersistentTreeSetFactory,
    PersistentTreeMapSeqFactory,
    EductionFactory,
    MultiFnFactory,
    SeqIterFactory,
    RangedIteratorFactory,
    SeqIterHelper,
    RangedIteratorHelper,
    NamespaceFactory,
    TaggedLiteralFactory,

    CreateNs,
    FindNs,
    NsName,
    TheNs,
    AllNs,
    CurrentNs,
    Assertions,
    CompilerMacroVar,
    SystemTime,
    AddTap,
    RemoveTap,
    TapGreater,
    LoadFile,
    PrintMeta,
    PrintDup,
    FlushOnNewline,
    SetPrintFn,
    SetPrintErrFn,
    StringPrint,
    Flush,
    PrStrWithOpts,
    PrnStrWithOpts,
    PrSequentialWriter,
    PrSeqWriter,
    PrWriterFn,
    PrintMap,
    PrintPrefixMap,
    PrintMetaQ,
    EnableConsolePrint,
    PrintFnBodies,

    MultiFn,
    IMultiFn,
    MakeHierarchy,
    GetGlobalHierarchy,
    Isa,
    Derive,
    Underive,
    Parents,
    Ancestors,
    Descendants,
    Bases,
    Supers,
    RemoveAllMethods,
    ResetMultiFnProtocol,
    AddMethod,
    RemoveMethod,
    RemoveMethodProtocol,
    PreferMethod,
    PreferMethodProtocol,
    Methods,
    MethodsProtocol,
    GetMethod,
    GetMethodProtocol,
    Prefers,
    PrefersProtocol,
    DefaultDispatchVal,
    DefaultDispatchValProtocol,
    DispatchFn,
    DispatchFnProtocol,

    EdnReadString,
    EdnRead,
    ReaderReadString,
    ReaderRead,
    ReaderStringReader,
    ReaderReadLine,
    ReaderInputProvider,
    ReaderParseTimestampFields,
    ReaderParseTimestamp,
    ReaderInitialTagTable,
    ReaderRegisterTagParser,
    ReaderDeregisterTagParser,
    ReaderRegisterDefaultTagParser,
    ReaderDeregisterDefaultTagParser,
    ReaderCurrentInputValue,
    ReaderCurrentInput,
    ReaderWithInput,
    ReaderClose,
    ReadString,
    Read,
    ReadLine,

    Gensym,
    CommandLineArgs,
    PrintErrFn,
    ReplOne,
    ReplTwo,
    ReplThree,
    ReplError,
    SourceFile,
    Eval,
    Macroexpand,
    Macroexpand1,
    Keyword,
    Symbol,
    Vector,
    List,
    HashMap,
    ArrayMap,
    HashSet,
    Dissoc,
    Disj,
    Conj,
    Transient,
    PersistentBang,
    ConjBang,
    AssocBang,
    DissocBang,
    DisjBang,
    PopBang,
    IEditableCollection,
    ITransientCollection,
    ITransientAssociative,
    ITransientMap,
    ITransientVector,
    ITransientSet,
    AsTransientProtocol,
    PersistentBangProtocol,
    ConjBangProtocol,
    AssocBangProtocol,
    DissocBangProtocol,
    DisjoinBangProtocol,
    PopBangProtocol,
    AssocNBangProtocol,
    Assoc,
    Seq,
    SeqToMap,
    First,
    Rest,
    Next,
    Name,
    Namespace,
    Subs,
    Count,
    Nth,
    Get,
    GetIn,
    AssocIn,
    UpdateIn,
    SelectKeys,
    Merge,
    MergeWith,
    SomeVals,
    RequiredGet,
    MinKey,
    MaxKey,
    Reductions,
    Replace,
    Distinct,
    IsDistinct,
    Sort,
    SortBy,
    SomeFn,
    EveryPred,
    Memoize,
    Rand,
    RandInt,
    RandNth,
    ParseLong,
    ParseDouble,
    ParseUuid,
    ParseBoolean,
    IsJsSymbol,
    IsSpecialSymbol,
    ToArray2d,
    IntArray,
    LongArray,
    DoubleArray,
    ObjectArray,
    GroupBy,
    Frequencies,
    Trampoline,
    Comparator,
    UpdateVals,
    UpdateKeys,
    Zipmap,
    Contains,
    Find,
    IsCloneable,
    Every,
    Set,
    Equal,
    Reduce,
    Add,
    Subtract,
    Multiply,
    Divide,
    Inc,
    Dec,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    NumericEqual,
    Max,
    Min,
    Abs,
    Int,
    Long,
    Byte,
    Short,
    Float,
    Double,
    Char,
    Longs,
    Doubles,
    Floats,
    Ints,
    Shorts,
    Chars,
    Bytes,
    Booleans,
    UncheckedInt,
    UncheckedLong,
    UncheckedByte,
    UncheckedChar,
    UncheckedShort,
    UncheckedFloat,
    UncheckedDouble,
    UncheckedAdd,
    UncheckedAddInt,
    UncheckedSubtract,
    UncheckedSubtractInt,
    UncheckedMultiply,
    UncheckedMultiplyInt,
    UncheckedDivideInt,
    UncheckedInc,
    UncheckedIncInt,
    UncheckedDec,
    UncheckedDecInt,
    UncheckedNegate,
    UncheckedNegateInt,
    UncheckedRemainderInt,
    JsMod,
    Mod,
    Quot,
    Rem,
    BitXor,
    BitAnd,
    BitOr,
    BitAndNot,
    BitNot,
    BitClear,
    BitFlip,
    BitSet,
    BitTest,
    BitShiftLeft,
    BitShiftRight,
    BitShiftRightZeroFill,
    UnsignedBitShiftRight,
    BitCount,
    IsZero,
    IsPositive,
    IsNegative,
    IsEven,
    IsOdd,
    IsInteger,
    IsInt,
    IsPositiveInt,
    IsNegativeInt,
    IsNaturalInt,
    IsNumber,
    IsFloat,
    IsDouble,
    IsInfinite,
    IsNaN,
    Boolean,
    IsBoolean,
    IsTrue,
    IsFalse,
    IsNil,
    IsSome,
    IsUndefined,
    Not,
    NotEqual,
    Identity,
    IsAny,
    IsString,
    IsChar,
    IsKeyword,
    IsSymbol,
    IsIdent,
    IsSimpleIdent,
    IsQualifiedIdent,
    IsSimpleKeyword,
    IsQualifiedKeyword,
    IsSimpleSymbol,
    IsQualifiedSymbol,
    KeywordIdentical,
    SymbolIdentical,
    IsFn,
    IsIFn,
    IsArray,
    IsObject,
    IsColl,
    IsList,
    IsSeq,
    IsSeqable,
    IsSequential,
    IsVector,
    IsMap,
    IsSet,
    IsAssociative,
    IsIFind,
    IsCounted,
    IsIndexed,
    IsReduceable,
    IsReversible,
    IsSorted,
    IsRecord,
    IsMapEntry,
    IsChunkedSeq,
    IsEmpty,
    Completing,
    Transduce,
    EnsureReduced,
    HaltWhen,
    Dedupe,
    RandomSample,
    Reduced,
    IsReduced,
    Unreduced,
    Deref,
    Delay,
    DelayFactory,
    LazySeqFactory,
    IsDelay,
    Force,
    Realized,
    IPending,
    RealizedProtocol,
    Nthrest,
    Nthnext,
    Meta,
    WithMeta,
    SortedMap,
    SortedMapBy,
    SortedSet,
    SortedSetBy,
    Subseq,
    Rsubseq,
    MkBoundFn,
    VaryMeta,
    ResetMeta,
    AlterMeta,
    IMeta,
    IWithMeta,
    IMapEntry,
    IFind,
    ISorted,
    IChunkedSeq,
    KeyProtocol,
    ValProtocol,
    FindProtocol,
    SortedSeqProtocol,
    SortedSeqFromProtocol,
    EntryKeyProtocol,
    ComparatorProtocol,
    ChunkedFirstProtocol,
    ChunkedRestProtocol,
    InvokeProtocol,
    WriteAll,
    IsIterable,
    PersistentVector,
    SubvecType,
    PersistentArrayMap,
    PersistentHashMap,
    PersistentTreeMap,
    PersistentTreeSet,
    PersistentTreeMapSeq,
    PersistentHashSet,
    CycleType,
    RepeatType,
    IterateType,
    ListType,
    EmptyList,
    ConsType,
    IndexedSeq,
    LazySeq,
    PersistentQueue,
    KeywordType,
    SymbolType,
    ReducedType,
    UUID,
    MapEntry,
    IRecord,
    ICloneable,
    IPrintWithWriter,
    IWriter,
    Clone,
    PrWriter,
    Write,
    FlushWriter,
    Satisfies,
    Implements,
    ProtocolSentinel,
    FnMarker,
    IList,
    IFn,
    ISeqable,
    ISeq,
    INext,
    ICounted,
    IIndexed,
    ILookup,
    ISequential,
    IAssociative,
    IReduce,
    IKVReduce,
    IVector,
    IMap,
    ICollection,
    IEmptyableCollection,
    ISet,
    IStack,
    IReversible,
    IComparable,
    IIterable,
    ReduceProtocol,
    KvReduceProtocol,
    AssocProtocol,
    AssocNProtocol,
    DissocProtocol,
    ConjProtocol,
    EmptyProtocol,
    DisjoinProtocol,
    PeekProtocol,
    PopProtocol,
    RseqProtocol,
    CompareProtocol,
    Compare,
    IteratorProtocol,
    ReduceKv,
    Subvec,
    EquivMap,
    SeqIter,
    RangedIterator,
    IHash,
    IEquiv,
    HashProtocol,
    EquivProtocol,
    Type,
    SeqProtocol,
    FirstProtocol,
    RestProtocol,
    NextProtocol,
    CountProtocol,
    NthProtocol,
    LookupProtocol,
    ContainsProtocol,

    MetaProtocol,
    WithMetaProtocol,
    Empty,
    Peek,
    Pop,
    Rseq,
    Keys,
    Vals,
    Repeat,
    Cycle,
    Atom,
    Reset,
    Swap,
    ResetVals,
    SwapVals,
    CompareAndSet,
    SetValidator,
    GetValidator,
    AddWatch,
    RemoveWatch,
    NotifyWatches,
    AddWatchProtocol,
    RemoveWatchProtocol,
    DerefProtocol,
    ResetProtocol,
    SwapProtocol,
    Volatile,
    IsVolatile,
    VReset,
    VResetProtocol,
    AtomType,
    AtomFactory,
    VolatileType,
    VolatileFactory,
    IDeref,
    IDerefWithTimeout,
    DerefWithTimeoutProtocol,
    Inst,
    InstMsProtocol,
    IUUID,
    ASeq,
    IAtom,
    IReset,
    ISwap,
    IVolatile,
    IWatchable,
    Update,

    PrStr,
    PrStrStar,
    StringBufferWriter,
    Str,
    Identical,
    IsUuid,
    IsInst,
    InstMs,
    Uuid,
    RePattern,
    ReFind,
    ReMatches,
    ReSeq,
    IsRegex,
    Vec,
    Concat,
    Sequence,
    Eduction,
    EductionType,
    Apply,
    ArraySeq,
    PrimSeq,

    ApplyTo,
    Constantly,
    Complement,
    Comp,
    Partial,
    Juxt,
    Fnil,
    Cons,
    ListStar,
    Iterate,
    Take,
    Range,
    ToArray,
    Array,
    AGet,
    ASet,
    ALength,
    AClone,
    MakeArray,
    IntoArray,
    JsObj,
    JsKeys,
    JsDelete,
    JsIn,
    JsInvoke,
    UncheckedGet,
    UncheckedSet,
    CheckedAGet,
    CheckedASet,
    CheckedAGetStrict,
    CheckedASetStrict,
    Second,
    Ffirst,
    Nfirst,
    Fnext,
    Nnext,
    Reverse,
    Some,
    NotEvery,
    NotAny,
    NotEmpty,
    Run,
    MapSeq,
    Drop,
    Repeatedly,
    Replicate,
    MapIndexed,
    Mapcat,
    Filter,
    Remove,
    Keep,
    KeepIndexed,
    TakeWhile,
    DropWhile,
    TakeLast,
    DropLast,
    TakeNth,
    SplitAt,
    SplitWith,
    Partition,
    PartitionAll,
    PartitionBy,
    Interleave,
    Interpose,
    Dorun,
    Doall,
    BoundedCount,
    Last,
    Butlast,
    Mapv,
    Filterv,
    ChunkFirst,
    ChunkRest,
    ChunkNext,
    ChunkCons,
    ChunkedConsClass,
    ChunkBuffer,
    ChunkBufferClass,
    ChunkAppend,
    Chunk,
    ArrayChunk,
    IChunk,
    IChunkedNext,
    IDrop,
    DropProtocol,
    DropFirstProtocol,
    ChunkedNextProtocol,
    ChunkedSeq,

    Into,
    IsVar,
    Hash,
    HashCombine,
    MixCollectionHash,
    HashOrderedColl,
    HashUnorderedColl,
    HashDouble,
    HashString,
    IntRotateLeft,
    Imul,
    INamed,
    NameProtocol,
    NamespaceProtocol,
    VarClass,
    Test,
    Print,
    Out,
    PrintFn,
    UncheckedArrays,
    PrintNewline,
    PrintReadably,
    PrintLength,
    RandomUuid,
    IsUri,
    Cat,
    RangeClass,
    IntegerRangeClass,
    NodeSeqClass,
    PersistentArrayMapSeqClass,
    ArrayNodeSeqClass,
    RSeqClass,
    BlackNodeClass,
    RedNodeClass,
    TransientVectorClass,
    TransientArrayMapClass,
    TransientHashMapClass,
    TransientHashSetClass,
    ArrayList,
    ArrayListClass,
    ArrayNodeClass,
    ArrayNodeIteratorClass,
    BitmapIndexedNodeClass,
    BoxClass,
    HashCollisionNodeClass,
    HashMapIterClass,
    HashMapLiteClass,
    HashSetIterClass,
    NeverEquivClass,
    ObjMapClass,
    ObjMapIteratorClass,
    SetLiteClass,
    VectorLiteClass,
    VectorLiteIteratorClass,
    VectorNodeClass,
    TreeSeq,
    Flatten,
    Iter,
    Es6IteratorSeq,
    Es6Iterator,
    Es6EntriesIterator,
    Demunge,
    MungeStr,
    Munge,
    EncodeClojureProtocol,
    EncodeKeyProtocol,
    EncodeJsProtocol,
    IEncodeClojure,
    IEncodeJs,
    KeyToJs,
    JsToClj,
    CljToJs,
    IsTaggedLiteral,
    TaggedLiteral,
    PrintlnStr,
    PrintStr,
    PrnStr,
    Newline,
    Pr,
    Prn,
    Println,
    PrintNamespaceMaps,
    PrintLevel,
    Iteration,
    JsIterable,
    Shuffle,
    PartitionVAll,
    PartitionV,
    SplitVAt,
    ExceptionInfo,
    ExInfo,
    ExData,
    ExMessage,
    ExCause,
    IsInstance,
    ThrowableToMap,
}

impl CoreFnId {
    #[doc(hidden)]
    pub fn resolve(name: &str) -> Option<Self> {
        Some(match name {
            "MultiFn" => Self::MultiFn,
            "IMultiFn" => Self::IMultiFn,
            "make-hierarchy" => Self::MakeHierarchy,
            "get-global-hierarchy" => Self::GetGlobalHierarchy,
            "isa?" => Self::Isa,
            "derive" => Self::Derive,
            "underive" => Self::Underive,
            "parents" => Self::Parents,
            "ancestors" => Self::Ancestors,
            "descendants" => Self::Descendants,
            "bases" => Self::Bases,
            "supers" => Self::Supers,
            "remove-all-methods" => Self::RemoveAllMethods,
            "-reset" => Self::ResetMultiFnProtocol,
            "-add-method" => Self::AddMethod,
            "remove-method" => Self::RemoveMethod,
            "-remove-method" => Self::RemoveMethodProtocol,
            "prefer-method" => Self::PreferMethod,
            "-prefer-method" => Self::PreferMethodProtocol,
            "methods" => Self::Methods,
            "-methods" => Self::MethodsProtocol,
            "get-method" => Self::GetMethod,
            "-get-method" => Self::GetMethodProtocol,
            "prefers" => Self::Prefers,
            "-prefers" => Self::PrefersProtocol,
            "default-dispatch-val" => Self::DefaultDispatchVal,
            "-default-dispatch-val" => Self::DefaultDispatchValProtocol,
            "dispatch-fn" => Self::DispatchFn,
            "-dispatch-fn" => Self::DispatchFnProtocol,
            "compiler-edn-read-string" => Self::EdnReadString,
            "compiler-edn-read" => Self::EdnRead,
            "compiler-reader-read-string" => Self::ReaderReadString,
            "compiler-reader-read" => Self::ReaderRead,
            "compiler-reader-string-reader" => Self::ReaderStringReader,
            "compiler-reader-read-line" => Self::ReaderReadLine,
            "compiler-reader-input-provider" => Self::ReaderInputProvider,
            "compiler-reader-parse-timestamp-fields" => Self::ReaderParseTimestampFields,
            "compiler-reader-parse-timestamp" => Self::ReaderParseTimestamp,
            "compiler-reader-initial-tag-table" => Self::ReaderInitialTagTable,
            "compiler-reader-register-tag-parser" => Self::ReaderRegisterTagParser,
            "compiler-reader-deregister-tag-parser" => Self::ReaderDeregisterTagParser,
            "compiler-reader-register-default-tag-parser" => Self::ReaderRegisterDefaultTagParser,
            "compiler-reader-deregister-default-tag-parser" => {
                Self::ReaderDeregisterDefaultTagParser
            }
            "*in*" => Self::ReaderCurrentInputValue,
            "compiler-reader-current-input" => Self::ReaderCurrentInput,
            "compiler-reader-with-input" => Self::ReaderWithInput,
            "compiler-reader-close" => Self::ReaderClose,
            "read-string" => Self::ReadString,
            "read" => Self::Read,
            "read-line" => Self::ReadLine,
            "*1" => Self::ReplOne,
            "*2" => Self::ReplTwo,
            "*3" => Self::ReplThree,
            "*e" => Self::ReplError,
            "*file*" => Self::SourceFile,

            "keyword" => Self::Keyword,
            "symbol" => Self::Symbol,
            "vector" => Self::Vector,
            "list" => Self::List,
            "hash-map" => Self::HashMap,
            "hash-set" => Self::HashSet,
            "dissoc" => Self::Dissoc,
            "disj" => Self::Disj,
            "conj" => Self::Conj,
            "transient" => Self::Transient,
            "persistent!" => Self::PersistentBang,
            "conj!" => Self::ConjBang,
            "assoc!" => Self::AssocBang,
            "dissoc!" => Self::DissocBang,
            "disj!" => Self::DisjBang,
            "pop!" => Self::PopBang,
            "IEditableCollection" => Self::IEditableCollection,
            "ITransientCollection" => Self::ITransientCollection,
            "ITransientAssociative" => Self::ITransientAssociative,
            "ITransientMap" => Self::ITransientMap,
            "ITransientVector" => Self::ITransientVector,
            "ITransientSet" => Self::ITransientSet,
            "-as-transient" => Self::AsTransientProtocol,
            "-persistent!" => Self::PersistentBangProtocol,
            "-conj!" => Self::ConjBangProtocol,
            "-assoc!" => Self::AssocBangProtocol,
            "-dissoc!" => Self::DissocBangProtocol,
            "-disjoin!" => Self::DisjoinBangProtocol,
            "-pop!" => Self::PopBangProtocol,
            "-assoc-n!" => Self::AssocNBangProtocol,
            "assoc" => Self::Assoc,
            "seq" => Self::Seq,
            "seq-to-map-for-destructuring" => Self::SeqToMap,
            "first" => Self::First,
            "rest" => Self::Rest,
            "next" => Self::Next,
            "name" => Self::Name,
            "namespace" => Self::Namespace,
            "subs" => Self::Subs,
            "count" => Self::Count,
            "nth" => Self::Nth,
            "get" => Self::Get,
            "get-in" => Self::GetIn,
            "assoc-in" => Self::AssocIn,
            "update-in" => Self::UpdateIn,
            "select-keys" => Self::SelectKeys,
            "merge" => Self::Merge,
            "merge-with" => Self::MergeWith,
            "some-vals" => Self::SomeVals,
            "req!" => Self::RequiredGet,
            "min-key" => Self::MinKey,
            "max-key" => Self::MaxKey,
            "reductions" => Self::Reductions,
            "replace" => Self::Replace,
            "distinct" => Self::Distinct,
            "distinct?" => Self::IsDistinct,
            "sort" => Self::Sort,
            "sort-by" => Self::SortBy,
            "some-fn" => Self::SomeFn,
            "every-pred" => Self::EveryPred,
            "memoize" => Self::Memoize,
            "rand" => Self::Rand,
            "rand-int" => Self::RandInt,
            "rand-nth" => Self::RandNth,
            "parse-long" => Self::ParseLong,
            "parse-double" => Self::ParseDouble,
            "parse-uuid" => Self::ParseUuid,
            "parse-boolean" => Self::ParseBoolean,
            "js-symbol?" => Self::IsJsSymbol,
            "special-symbol?" => Self::IsSpecialSymbol,
            "to-array-2d" => Self::ToArray2d,
            "int-array" => Self::IntArray,
            "long-array" => Self::LongArray,
            "double-array" => Self::DoubleArray,
            "object-array" => Self::ObjectArray,
            "group-by" => Self::GroupBy,
            "frequencies" => Self::Frequencies,
            "trampoline" => Self::Trampoline,
            "comparator" => Self::Comparator,
            "update-vals" => Self::UpdateVals,
            "update-keys" => Self::UpdateKeys,
            "zipmap" => Self::Zipmap,
            "contains?" => Self::Contains,
            "find" => Self::Find,
            "cloneable?" => Self::IsCloneable,
            "every?" => Self::Every,
            "set" => Self::Set,
            "=" => Self::Equal,
            "reduce" => Self::Reduce,
            "+" => Self::Add,
            "-" => Self::Subtract,
            "*" => Self::Multiply,
            "/" => Self::Divide,
            "inc" => Self::Inc,
            "dec" => Self::Dec,
            "<" => Self::Less,
            "<=" => Self::LessEqual,
            ">" => Self::Greater,
            ">=" => Self::GreaterEqual,
            "==" => Self::NumericEqual,
            "max" => Self::Max,
            "min" => Self::Min,
            "abs" => Self::Abs,
            "int" => Self::Int,
            "long" => Self::Long,
            "byte" => Self::Byte,
            "short" => Self::Short,
            "float" => Self::Float,
            "double" => Self::Double,
            "char" => Self::Char,
            "longs" => Self::Longs,
            "doubles" => Self::Doubles,
            "floats" => Self::Floats,
            "ints" => Self::Ints,
            "shorts" => Self::Shorts,
            "chars" => Self::Chars,
            "bytes" => Self::Bytes,
            "booleans" => Self::Booleans,
            "unchecked-int" => Self::UncheckedInt,
            "unchecked-long" => Self::UncheckedLong,
            "unchecked-byte" => Self::UncheckedByte,
            "unchecked-char" => Self::UncheckedChar,
            "unchecked-short" => Self::UncheckedShort,
            "unchecked-float" => Self::UncheckedFloat,
            "unchecked-double" => Self::UncheckedDouble,
            "unchecked-add" => Self::UncheckedAdd,
            "unchecked-add-int" => Self::UncheckedAddInt,
            "unchecked-subtract" => Self::UncheckedSubtract,
            "unchecked-subtract-int" => Self::UncheckedSubtractInt,
            "unchecked-multiply" => Self::UncheckedMultiply,
            "unchecked-multiply-int" => Self::UncheckedMultiplyInt,
            "unchecked-divide-int" => Self::UncheckedDivideInt,
            "unchecked-inc" => Self::UncheckedInc,
            "unchecked-inc-int" => Self::UncheckedIncInt,
            "unchecked-dec" => Self::UncheckedDec,
            "unchecked-dec-int" => Self::UncheckedDecInt,
            "unchecked-negate" => Self::UncheckedNegate,
            "unchecked-negate-int" => Self::UncheckedNegateInt,
            "unchecked-remainder-int" => Self::UncheckedRemainderInt,
            "js-mod" => Self::JsMod,
            "mod" => Self::Mod,
            "quot" => Self::Quot,
            "rem" => Self::Rem,
            "bit-xor" => Self::BitXor,
            "bit-and" => Self::BitAnd,
            "bit-or" => Self::BitOr,
            "bit-and-not" => Self::BitAndNot,
            "bit-not" => Self::BitNot,
            "bit-clear" => Self::BitClear,
            "bit-flip" => Self::BitFlip,
            "bit-set" => Self::BitSet,
            "bit-test" => Self::BitTest,
            "bit-shift-left" => Self::BitShiftLeft,
            "bit-shift-right" => Self::BitShiftRight,
            "bit-shift-right-zero-fill" => Self::BitShiftRightZeroFill,
            "unsigned-bit-shift-right" => Self::UnsignedBitShiftRight,
            "bit-count" => Self::BitCount,
            "zero?" => Self::IsZero,
            "pos?" => Self::IsPositive,
            "neg?" => Self::IsNegative,
            "even?" => Self::IsEven,
            "odd?" => Self::IsOdd,
            "integer?" => Self::IsInteger,
            "int?" => Self::IsInt,
            "pos-int?" => Self::IsPositiveInt,
            "neg-int?" => Self::IsNegativeInt,
            "nat-int?" => Self::IsNaturalInt,
            "number?" => Self::IsNumber,
            "float?" => Self::IsFloat,
            "double?" => Self::IsDouble,
            "infinite?" => Self::IsInfinite,
            "NaN?" => Self::IsNaN,
            "boolean" => Self::Boolean,
            "boolean?" => Self::IsBoolean,
            "true?" => Self::IsTrue,
            "false?" => Self::IsFalse,
            "nil?" => Self::IsNil,
            "some?" => Self::IsSome,
            "undefined?" => Self::IsUndefined,
            "not" => Self::Not,
            "not=" => Self::NotEqual,
            "identity" => Self::Identity,
            "any?" => Self::IsAny,
            "string?" => Self::IsString,
            "char?" => Self::IsChar,
            "keyword?" => Self::IsKeyword,
            "symbol?" => Self::IsSymbol,
            "ident?" => Self::IsIdent,
            "simple-ident?" => Self::IsSimpleIdent,
            "qualified-ident?" => Self::IsQualifiedIdent,
            "simple-keyword?" => Self::IsSimpleKeyword,
            "qualified-keyword?" => Self::IsQualifiedKeyword,
            "simple-symbol?" => Self::IsSimpleSymbol,
            "qualified-symbol?" => Self::IsQualifiedSymbol,
            "keyword-identical?" => Self::KeywordIdentical,
            "symbol-identical?" => Self::SymbolIdentical,
            "fn?" => Self::IsFn,
            "ifn?" => Self::IsIFn,
            "array?" => Self::IsArray,
            "object?" => Self::IsObject,
            "coll?" => Self::IsColl,
            "list?" => Self::IsList,
            "seq?" => Self::IsSeq,
            "seqable?" => Self::IsSeqable,
            "sequential?" => Self::IsSequential,
            "vector?" => Self::IsVector,
            "map?" => Self::IsMap,
            "set?" => Self::IsSet,
            "associative?" => Self::IsAssociative,
            "ifind?" => Self::IsIFind,
            "counted?" => Self::IsCounted,
            "indexed?" => Self::IsIndexed,
            "reduceable?" => Self::IsReduceable,
            "reversible?" => Self::IsReversible,
            "sorted?" => Self::IsSorted,
            "record?" => Self::IsRecord,
            "map-entry?" => Self::IsMapEntry,
            "chunked-seq?" => Self::IsChunkedSeq,
            "empty?" => Self::IsEmpty,
            "completing" => Self::Completing,
            "transduce" => Self::Transduce,
            "ensure-reduced" => Self::EnsureReduced,
            "halt-when" => Self::HaltWhen,
            "dedupe" => Self::Dedupe,
            "random-sample" => Self::RandomSample,
            "reduced" => Self::Reduced,
            "reduced?" => Self::IsReduced,
            "unreduced" => Self::Unreduced,
            "deref" => Self::Deref,
            "Delay" => Self::Delay,
            "->Delay" => Self::DelayFactory,
            "->LazySeq" => Self::LazySeqFactory,
            "delay?" => Self::IsDelay,
            "force" => Self::Force,
            "realized?" => Self::Realized,
            "IPending" => Self::IPending,
            "-realized?" => Self::RealizedProtocol,
            "nthrest" => Self::Nthrest,
            "nthnext" => Self::Nthnext,
            "meta" => Self::Meta,
            "with-meta" => Self::WithMeta,
            "sorted-map" => Self::SortedMap,
            "sorted-map-by" => Self::SortedMapBy,
            "sorted-set" => Self::SortedSet,
            "sorted-set-by" => Self::SortedSetBy,
            "subseq" => Self::Subseq,
            "rsubseq" => Self::Rsubseq,
            "mk-bound-fn" => Self::MkBoundFn,
            "vary-meta" => Self::VaryMeta,
            "reset-meta!" => Self::ResetMeta,
            "alter-meta!" => Self::AlterMeta,
            "IMeta" => Self::IMeta,
            "IWithMeta" => Self::IWithMeta,
            "IMapEntry" => Self::IMapEntry,
            "IFind" => Self::IFind,
            "ISorted" => Self::ISorted,
            "IChunkedSeq" => Self::IChunkedSeq,
            "-key" | "key" => Self::KeyProtocol,
            "-val" | "val" => Self::ValProtocol,
            "-find" => Self::FindProtocol,
            "-sorted-seq" => Self::SortedSeqProtocol,
            "-sorted-seq-from" => Self::SortedSeqFromProtocol,
            "-entry-key" => Self::EntryKeyProtocol,
            "-comparator" => Self::ComparatorProtocol,
            "-chunked-first" => Self::ChunkedFirstProtocol,
            "-chunked-rest" => Self::ChunkedRestProtocol,
            "-invoke" => Self::InvokeProtocol,
            "write-all" => Self::WriteAll,
            "iterable?" => Self::IsIterable,
            "PersistentVector" | "->PersistentVector" => Self::PersistentVector,
            "Subvec" | "->Subvec" => Self::SubvecType,
            "PersistentArrayMap" | "->PersistentArrayMap" => Self::PersistentArrayMap,
            "PersistentHashMap" | "->PersistentHashMap" => Self::PersistentHashMap,
            "PersistentTreeMap" => Self::PersistentTreeMap,
            "PersistentTreeSet" => Self::PersistentTreeSet,
            "PersistentTreeMapSeq" => Self::PersistentTreeMapSeq,
            "PersistentHashSet" | "->PersistentHashSet" => Self::PersistentHashSet,
            "Cycle" | "->Cycle" => Self::CycleType,
            "Repeat" | "->Repeat" => Self::RepeatType,
            "Iterate" | "->Iterate" => Self::IterateType,
            "List" | "->List" => Self::ListType,
            "EmptyList" | "->EmptyList" => Self::EmptyList,
            "Cons" | "->Cons" => Self::ConsType,
            "IndexedSeq" => Self::IndexedSeq,
            "LazySeq" => Self::LazySeq,
            "PersistentQueue" | "->PersistentQueue" => Self::PersistentQueue,
            "Keyword" | "->Keyword" => Self::KeywordType,
            "Symbol" | "->Symbol" => Self::SymbolType,
            "Reduced" | "->Reduced" => Self::ReducedType,
            "UUID" => Self::UUID,
            "MapEntry" | "->MapEntry" => Self::MapEntry,
            "IRecord" => Self::IRecord,
            "ICloneable" => Self::ICloneable,
            "IPrintWithWriter" => Self::IPrintWithWriter,
            "IWriter" => Self::IWriter,
            "clone" => Self::Clone,
            "-clone" => Self::Clone,
            "-pr-writer" => Self::PrWriter,
            "-write" => Self::Write,
            "-flush" => Self::FlushWriter,
            "satisfies?" => Self::Satisfies,
            "implements?" => Self::Implements,
            "PROTOCOL_SENTINEL" => Self::ProtocolSentinel,
            "Fn" => Self::FnMarker,
            "IList" => Self::IList,
            "IFn" => Self::IFn,
            "ISeqable" => Self::ISeqable,
            "ISeq" => Self::ISeq,
            "INext" => Self::INext,
            "ICounted" => Self::ICounted,
            "IIndexed" => Self::IIndexed,
            "ILookup" => Self::ILookup,
            "ISequential" => Self::ISequential,
            "IAssociative" => Self::IAssociative,
            "IReduce" => Self::IReduce,
            "IKVReduce" => Self::IKVReduce,
            "IVector" => Self::IVector,
            "IMap" => Self::IMap,
            "ICollection" => Self::ICollection,
            "IEmptyableCollection" => Self::IEmptyableCollection,
            "ISet" => Self::ISet,
            "IStack" => Self::IStack,
            "IReversible" => Self::IReversible,
            "IComparable" => Self::IComparable,
            "IIterable" => Self::IIterable,
            "-reduce" => Self::ReduceProtocol,
            "-kv-reduce" => Self::KvReduceProtocol,
            "-assoc" => Self::AssocProtocol,
            "-assoc-n" => Self::AssocNProtocol,
            "-dissoc" => Self::DissocProtocol,
            "-conj" => Self::ConjProtocol,
            "-empty" => Self::EmptyProtocol,
            "-disjoin" => Self::DisjoinProtocol,
            "-peek" => Self::PeekProtocol,
            "-pop" => Self::PopProtocol,
            "-rseq" => Self::RseqProtocol,
            "-compare" => Self::CompareProtocol,
            "compare" => Self::Compare,
            "-iterator" => Self::IteratorProtocol,
            "reduce-kv" => Self::ReduceKv,
            "subvec" => Self::Subvec,
            "equiv-map" => Self::EquivMap,
            "SeqIter" => Self::SeqIter,
            "RangedIterator" => Self::RangedIterator,
            "IHash" => Self::IHash,
            "IEquiv" => Self::IEquiv,
            "-hash" => Self::HashProtocol,
            "-equiv" => Self::EquivProtocol,
            "type" => Self::Type,
            "-seq" => Self::SeqProtocol,
            "-first" => Self::FirstProtocol,
            "-rest" => Self::RestProtocol,
            "-next" => Self::NextProtocol,
            "-count" => Self::CountProtocol,
            "-nth" => Self::NthProtocol,
            "-lookup" => Self::LookupProtocol,
            "-contains-key?" => Self::ContainsProtocol,

            "-meta" => Self::MetaProtocol,
            "-with-meta" => Self::WithMetaProtocol,
            "empty" => Self::Empty,
            "peek" => Self::Peek,
            "pop" => Self::Pop,
            "rseq" => Self::Rseq,
            "keys" => Self::Keys,
            "vals" => Self::Vals,
            "repeat" => Self::Repeat,
            "cycle" => Self::Cycle,
            "atom" => Self::Atom,
            "reset!" => Self::Reset,
            "swap!" => Self::Swap,
            "reset-vals!" => Self::ResetVals,
            "swap-vals!" => Self::SwapVals,
            "compare-and-set!" => Self::CompareAndSet,
            "set-validator!" => Self::SetValidator,
            "get-validator" => Self::GetValidator,
            "add-watch" => Self::AddWatch,
            "remove-watch" => Self::RemoveWatch,
            "-notify-watches" => Self::NotifyWatches,
            "-add-watch" => Self::AddWatchProtocol,
            "-remove-watch" => Self::RemoveWatchProtocol,
            "-deref" => Self::DerefProtocol,
            "-reset!" => Self::ResetProtocol,
            "-swap!" => Self::SwapProtocol,
            "volatile!" => Self::Volatile,
            "volatile?" => Self::IsVolatile,
            "vreset!" => Self::VReset,
            "-vreset!" => Self::VResetProtocol,
            "Atom" => Self::AtomType,
            "->Atom" => Self::AtomFactory,
            "Volatile" => Self::VolatileType,
            "->Volatile" => Self::VolatileFactory,
            "IDeref" => Self::IDeref,
            "IDerefWithTimeout" => Self::IDerefWithTimeout,
            "-deref-with-timeout" => Self::DerefWithTimeoutProtocol,
            "Inst" => Self::Inst,
            "inst-ms*" => Self::InstMsProtocol,
            "IUUID" => Self::IUUID,
            "ASeq" => Self::ASeq,
            "IAtom" => Self::IAtom,
            "IReset" => Self::IReset,
            "ISwap" => Self::ISwap,
            "IVolatile" => Self::IVolatile,
            "IWatchable" => Self::IWatchable,
            "update" => Self::Update,

            "pr-str" => Self::PrStr,
            "pr-str*" => Self::PrStrStar,
            "StringBufferWriter" => Self::StringBufferWriter,
            "->StringBufferWriter" => Self::StringBufferWriter,
            "str" | "str_" => Self::Str,
            "identical?" => Self::Identical,
            "uuid?" => Self::IsUuid,
            "inst?" => Self::IsInst,
            "inst-ms" => Self::InstMs,
            "uuid" => Self::Uuid,
            "re-pattern" => Self::RePattern,
            "re-find" => Self::ReFind,
            "re-seq" => Self::ReSeq,
            "re-matches" => Self::ReMatches,
            "regexp?" => Self::IsRegex,
            "vec" => Self::Vec,
            "concat" => Self::Concat,
            "sequence" => Self::Sequence,
            "eduction" => Self::Eduction,
            "Eduction" => Self::EductionType,
            "apply" => Self::Apply,
            "array-seq" => Self::ArraySeq,
            "prim-seq" => Self::PrimSeq,

            "apply-to" => Self::ApplyTo,
            "constantly" => Self::Constantly,
            "complement" => Self::Complement,
            "comp" => Self::Comp,
            "partial" => Self::Partial,
            "juxt" => Self::Juxt,
            "fnil" => Self::Fnil,
            "cons" => Self::Cons,
            "list*" => Self::ListStar,
            "iterate" => Self::Iterate,
            "take" => Self::Take,
            "range" => Self::Range,
            "to-array" => Self::ToArray,
            "array" => Self::Array,
            "aget" => Self::AGet,
            "aset" => Self::ASet,
            "alength" => Self::ALength,
            "aclone" => Self::AClone,
            "make-array" => Self::MakeArray,
            "into-array" => Self::IntoArray,
            "js-obj" => Self::JsObj,
            "js-keys" => Self::JsKeys,
            "js-delete" => Self::JsDelete,
            "js-in" => Self::JsIn,
            "js-invoke" => Self::JsInvoke,
            "unchecked-get" => Self::UncheckedGet,
            "unchecked-set" => Self::UncheckedSet,
            "checked-aget" => Self::CheckedAGet,
            "checked-aset" => Self::CheckedASet,
            "checked-aget'" => Self::CheckedAGetStrict,
            "checked-aset'" => Self::CheckedASetStrict,

            "second" => Self::Second,
            "ffirst" => Self::Ffirst,
            "nfirst" => Self::Nfirst,
            "fnext" => Self::Fnext,
            "nnext" => Self::Nnext,
            "reverse" => Self::Reverse,
            "some" => Self::Some,
            "not-every?" => Self::NotEvery,
            "not-any?" => Self::NotAny,
            "not-empty" => Self::NotEmpty,
            "run!" => Self::Run,
            "map" => Self::MapSeq,
            "drop" => Self::Drop,
            "repeatedly" => Self::Repeatedly,
            "replicate" => Self::Replicate,
            "map-indexed" => Self::MapIndexed,
            "mapcat" => Self::Mapcat,
            "filter" => Self::Filter,
            "remove" => Self::Remove,
            "keep" => Self::Keep,
            "keep-indexed" => Self::KeepIndexed,
            "take-while" => Self::TakeWhile,
            "drop-while" => Self::DropWhile,
            "take-last" => Self::TakeLast,
            "drop-last" => Self::DropLast,
            "take-nth" => Self::TakeNth,
            "split-at" => Self::SplitAt,
            "split-with" => Self::SplitWith,
            "partition" => Self::Partition,
            "partition-all" => Self::PartitionAll,
            "partition-by" => Self::PartitionBy,
            "interleave" => Self::Interleave,
            "interpose" => Self::Interpose,
            "dorun" => Self::Dorun,
            "doall" => Self::Doall,
            "bounded-count" => Self::BoundedCount,
            "last" => Self::Last,
            "butlast" => Self::Butlast,
            "mapv" => Self::Mapv,
            "filterv" => Self::Filterv,
            "chunk-first" => Self::ChunkFirst,
            "chunk-rest" => Self::ChunkRest,
            "chunk-next" => Self::ChunkNext,
            "chunk-cons" => Self::ChunkCons,
            "ChunkedCons" | "->ChunkedCons" => Self::ChunkedConsClass,
            "ChunkBuffer" | "->ChunkBuffer" => Self::ChunkBufferClass,
            "chunk-buffer" => Self::ChunkBuffer,
            "chunk-append" => Self::ChunkAppend,
            "chunk" => Self::Chunk,
            "ArrayChunk" | "->ArrayChunk" | "array-chunk" => Self::ArrayChunk,
            "IChunk" => Self::IChunk,
            "IChunkedNext" => Self::IChunkedNext,
            "IDrop" => Self::IDrop,
            "-drop" => Self::DropProtocol,
            "-drop-first" => Self::DropFirstProtocol,
            "-chunked-next" => Self::ChunkedNextProtocol,
            "ChunkedSeq" | "->ChunkedSeq" => Self::ChunkedSeq,

            "into" => Self::Into,
            "var?" => Self::IsVar,
            "hash" => Self::Hash,
            "hash-combine" => Self::HashCombine,
            "mix-collection-hash" => Self::MixCollectionHash,
            "hash-ordered-coll" => Self::HashOrderedColl,
            "hash-unordered-coll" => Self::HashUnorderedColl,
            "hash-double" => Self::HashDouble,
            "hash-string" => Self::HashString,
            "int-rotate-left" => Self::IntRotateLeft,
            "imul" => Self::Imul,
            "INamed" => Self::INamed,
            "-name" => Self::NameProtocol,
            "-namespace" => Self::NamespaceProtocol,

            "Var" | "->Var" => Self::VarClass,
            "test" => Self::Test,
            "print" => Self::Print,
            "*out*" => Self::Out,
            "*print-fn*" => Self::PrintFn,
            "*unchecked-arrays*" => Self::UncheckedArrays,
            "*print-newline*" => Self::PrintNewline,
            "*print-readably*" => Self::PrintReadably,
            "*print-length*" => Self::PrintLength,
            "random-uuid" => Self::RandomUuid,
            "uri?" => Self::IsUri,
            "cat" => Self::Cat,
            "Range" => Self::RangeClass,
            "IntegerRange" => Self::IntegerRangeClass,
            "NodeSeq" => Self::NodeSeqClass,
            "PersistentArrayMapSeq" => Self::PersistentArrayMapSeqClass,
            "ArrayNodeSeq" => Self::ArrayNodeSeqClass,
            "RSeq" => Self::RSeqClass,
            "BlackNode" => Self::BlackNodeClass,
            "RedNode" => Self::RedNodeClass,
            "TransientVector" => Self::TransientVectorClass,
            "TransientArrayMap" => Self::TransientArrayMapClass,
            "TransientHashMap" => Self::TransientHashMapClass,
            "TransientHashSet" => Self::TransientHashSetClass,
            "array-list" => Self::ArrayList,
            "ArrayList" => Self::ArrayListClass,
            "ArrayNode" => Self::ArrayNodeClass,
            "ArrayNodeIterator" => Self::ArrayNodeIteratorClass,
            "BitmapIndexedNode" => Self::BitmapIndexedNodeClass,
            "Box" => Self::BoxClass,
            "HashCollisionNode" => Self::HashCollisionNodeClass,
            "HashMapIter" => Self::HashMapIterClass,
            "HashMapLite" => Self::HashMapLiteClass,
            "HashSetIter" => Self::HashSetIterClass,
            "NeverEquiv" => Self::NeverEquivClass,
            "ObjMap" => Self::ObjMapClass,
            "ObjMapIterator" => Self::ObjMapIteratorClass,
            "SetLite" => Self::SetLiteClass,
            "VectorLite" => Self::VectorLiteClass,
            "VectorLiteIterator" => Self::VectorLiteIteratorClass,
            "VectorNode" => Self::VectorNodeClass,
            "tree-seq" => Self::TreeSeq,
            "flatten" => Self::Flatten,
            "iter" => Self::Iter,
            "es6-iterator-seq" => Self::Es6IteratorSeq,
            "es6-iterator" => Self::Es6Iterator,
            "es6-entries-iterator" => Self::Es6EntriesIterator,
            "demunge" => Self::Demunge,
            "munge-str" => Self::MungeStr,
            "munge" => Self::Munge,
            "-js->clj" => Self::EncodeClojureProtocol,
            "-key->js" => Self::EncodeKeyProtocol,
            "-clj->js" => Self::EncodeJsProtocol,
            "IEncodeClojure" => Self::IEncodeClojure,
            "IEncodeJS" => Self::IEncodeJs,
            "key->js" => Self::KeyToJs,
            "js->clj" => Self::JsToClj,
            "clj->js" => Self::CljToJs,
            "tagged-literal?" => Self::IsTaggedLiteral,
            "tagged-literal" => Self::TaggedLiteral,
            "println-str" => Self::PrintlnStr,
            "print-str" => Self::PrintStr,
            "prn-str" => Self::PrnStr,
            "newline" => Self::Newline,
            "pr" => Self::Pr,
            "prn" => Self::Prn,
            "println" => Self::Println,
            "*print-namespace-maps*" => Self::PrintNamespaceMaps,
            "*print-level*" => Self::PrintLevel,
            "iteration" => Self::Iteration,
            "js-iterable?" => Self::JsIterable,
            "shuffle" => Self::Shuffle,
            "partitionv-all" => Self::PartitionVAll,
            "partitionv" => Self::PartitionV,
            "splitv-at" => Self::SplitVAt,
            "ExceptionInfo" => Self::ExceptionInfo,
            "ex-info" => Self::ExInfo,
            "ex-data" => Self::ExData,
            "ex-message" => Self::ExMessage,
            "ex-cause" => Self::ExCause,
            "instance?" => Self::IsInstance,
            "Throwable->map" => Self::ThrowableToMap,
            "gensym" => Self::Gensym,
            "*command-line-args*" => Self::CommandLineArgs,
            "*print-err-fn*" => Self::PrintErrFn,
            "eval" => Self::Eval,
            "macroexpand" => Self::Macroexpand,
            "macroexpand-1" => Self::Macroexpand1,
            "Namespace" => Self::NamespaceClass,
            "TaggedLiteral" => Self::TaggedLiteralType,
            "INIT" => Self::IteratorInit,
            "START" => Self::IteratorStart,
            "->IndexedSeq" => Self::IndexedSeqFactory,
            "->UUID" => Self::UUIDFactory,
            "->Range" => Self::RangeFactory,
            "->IntegerRange" => Self::IntegerRangeFactory,
            "->PersistentTreeMap" => Self::PersistentTreeMapFactory,
            "->PersistentTreeSet" => Self::PersistentTreeSetFactory,
            "->PersistentTreeMapSeq" => Self::PersistentTreeMapSeqFactory,
            "->Eduction" => Self::EductionFactory,
            "->MultiFn" => Self::MultiFnFactory,
            "->SeqIter" => Self::SeqIterFactory,
            "->RangedIterator" => Self::RangedIteratorFactory,
            "seq-iter" => Self::SeqIterHelper,
            "ranged-iterator" => Self::RangedIteratorHelper,
            "->Namespace" => Self::NamespaceFactory,
            "->TaggedLiteral" => Self::TaggedLiteralFactory,

            "create-ns" => Self::CreateNs,
            "find-ns" => Self::FindNs,
            "ns-name" => Self::NsName,
            "the-ns" => Self::TheNs,
            "all-ns" => Self::AllNs,
            "*ns*" => Self::CurrentNs,
            "*assert*" => Self::Assertions,
            "compiler-macro-var*" => Self::CompilerMacroVar,
            "*exec-tap-fn*" => Self::ExecTapFn,
            "system-time" => Self::SystemTime,
            "add-tap" => Self::AddTap,
            "remove-tap" => Self::RemoveTap,
            "tap>" => Self::TapGreater,
            "load-file" => Self::LoadFile,
            "*print-meta*" => Self::PrintMeta,
            "*print-dup*" => Self::PrintDup,
            "*flush-on-newline*" => Self::FlushOnNewline,
            "set-print-fn!" => Self::SetPrintFn,
            "set-print-err-fn!" => Self::SetPrintErrFn,
            "string-print" => Self::StringPrint,
            "flush" => Self::Flush,
            "pr-str-with-opts" => Self::PrStrWithOpts,
            "prn-str-with-opts" => Self::PrnStrWithOpts,
            "pr-sequential-writer" => Self::PrSequentialWriter,
            "pr-seq-writer" => Self::PrSeqWriter,
            "pr-writer" => Self::PrWriterFn,
            "print-map" => Self::PrintMap,
            "print-prefix-map" => Self::PrintPrefixMap,
            "print-meta?" => Self::PrintMetaQ,
            "enable-console-print!" => Self::EnableConsolePrint,
            "*print-fn-bodies*" => Self::PrintFnBodies,
            "array-map" => Self::ArrayMap,
            _ => return None,
        })
    }

    // Selected core operations reject malformed direct calls before execution.
    // Saved function values use each operation's ordinary runtime ABI.
    #[doc(hidden)]
    pub fn accepts_direct_arity(self, arity: usize) -> bool {
        match self {
            Self::SystemTime | Self::AllNs | Self::Flush | Self::EnableConsolePrint => arity == 0,
            Self::FindNs
            | Self::NsName
            | Self::TheNs
            | Self::AddTap
            | Self::RemoveTap
            | Self::TapGreater
            | Self::LoadFile
            | Self::SetPrintFn
            | Self::SetPrintErrFn
            | Self::StringPrint => arity == 1,
            Self::CreateNs => matches!(arity, 1 | 2),
            Self::PrimSeq => matches!(arity, 1 | 2),
            Self::NamespaceClass | Self::CompilerMacroVar => arity == 2,
            Self::Gensym => arity <= 1,
            Self::Eval | Self::Macroexpand | Self::Macroexpand1 => arity == 1,
            Self::AGet => arity >= 2,
            Self::ASet => arity >= 3,
            Self::UncheckedGet | Self::JsDelete | Self::JsIn => arity == 2,
            Self::UncheckedSet => arity == 3,
            Self::ALength => arity == 1,
            Self::Subtract
            | Self::Divide
            | Self::Less
            | Self::LessEqual
            | Self::Greater
            | Self::GreaterEqual
            | Self::NumericEqual
            | Self::UncheckedSubtract
            | Self::UncheckedSubtractInt
            | Self::UncheckedDivideInt => arity >= 1,
            Self::BitXor | Self::BitAnd | Self::BitOr | Self::BitAndNot => arity >= 2,
            Self::Inc
            | Self::Dec
            | Self::Int
            | Self::Byte
            | Self::Short
            | Self::Float
            | Self::Double
            | Self::UncheckedByte
            | Self::UncheckedChar
            | Self::UncheckedShort
            | Self::UncheckedFloat
            | Self::UncheckedDouble
            | Self::UncheckedInc
            | Self::UncheckedIncInt
            | Self::UncheckedDec
            | Self::UncheckedDecInt
            | Self::UncheckedNegate
            | Self::UncheckedNegateInt
            | Self::BitNot
            | Self::IsZero
            | Self::IsPositive
            | Self::IsNegative
            | Self::IsNil
            | Self::IsSome
            | Self::IsUndefined
            | Self::IsNumber
            | Self::IsTrue
            | Self::IsFalse
            | Self::IsString => arity == 1,
            Self::JsMod
            | Self::UncheckedRemainderInt
            | Self::BitClear
            | Self::BitFlip
            | Self::BitSet
            | Self::BitTest
            | Self::BitShiftLeft
            | Self::BitShiftRight
            | Self::BitShiftRightZeroFill
            | Self::UnsignedBitShiftRight
            | Self::Identical
            | Self::IsInstance => arity == 2,
            _ => true,
        }
    }

    #[doc(hidden)]
    pub fn runtime_name(self) -> &'static str {
        match self {
            Self::EdnReadString => "ednReadString",
            Self::EdnRead => "ednRead",
            Self::ReaderReadString => "readerReadString",
            Self::ReaderRead => "readerRead",
            Self::ReaderStringReader => "readerStringReader",
            Self::ReaderReadLine => "readerReadLine",
            Self::ReaderInputProvider => "readerInputProvider",
            Self::ReaderParseTimestampFields => "readerParseTimestampFields",
            Self::ReaderParseTimestamp => "readerParseTimestamp",
            Self::ReaderInitialTagTable => "readerInitialTagTable",
            Self::ReaderRegisterTagParser => "readerRegisterTagParser",
            Self::ReaderDeregisterTagParser => "readerDeregisterTagParser",
            Self::ReaderRegisterDefaultTagParser => "readerRegisterDefaultTagParser",
            Self::ReaderDeregisterDefaultTagParser => "readerDeregisterDefaultTagParser",
            Self::ReaderCurrentInputValue => "readerCurrentInputValue",
            Self::ReaderCurrentInput => "readerCurrentInput",
            Self::ReaderWithInput => "readerWithInput",
            Self::ReaderClose => "readerClose",
            Self::ReadString => "readString",
            Self::Read => "read",
            Self::ReadLine => "readLine",

            Self::Gensym => "gensym",
            Self::CommandLineArgs => "commandLineArgs",
            Self::NamespaceClass => "Namespace",
            Self::TaggedLiteralType => "TaggedLiteral",
            Self::IteratorInit => "iteratorInit",
            Self::IteratorStart => "iteratorStart",
            Self::IndexedSeqFactory => "IndexedSeqFactory",
            Self::UUIDFactory => "UUIDFactory",
            Self::RangeFactory => "RangeFactory",
            Self::IntegerRangeFactory => "IntegerRangeFactory",
            Self::PersistentTreeMapFactory => "PersistentTreeMapFactory",
            Self::PersistentTreeSetFactory => "PersistentTreeSetFactory",
            Self::PersistentTreeMapSeqFactory => "PersistentTreeMapSeqFactory",
            Self::EductionFactory => "EductionFactory",
            Self::MultiFnFactory => "MultiFnFactory",
            Self::SeqIterFactory => "SeqIterFactory",
            Self::RangedIteratorFactory => "RangedIteratorFactory",
            Self::SeqIterHelper => "seqIter",
            Self::RangedIteratorHelper => "rangedIterator",
            Self::NamespaceFactory => "NamespaceFactory",
            Self::TaggedLiteralFactory => "TaggedLiteralFactory",

            Self::CreateNs => "createNs",
            Self::FindNs => "findNs",
            Self::NsName => "nsName",
            Self::TheNs => "theNs",
            Self::AllNs => "allNs",
            Self::CurrentNs => "currentNs",
            Self::Assertions => "assertions",
            Self::CompilerMacroVar => "compilerMacroVar",
            Self::ExecTapFn => "execTapFn",
            Self::SystemTime => "systemTime",
            Self::AddTap => "addTap",
            Self::RemoveTap => "removeTap",
            Self::TapGreater => "tapGreater",
            Self::LoadFile => "loadFile",
            Self::PrintMeta => "printMeta",
            Self::PrintDup => "printDup",
            Self::FlushOnNewline => "flushOnNewline",
            Self::SetPrintFn => "setPrintFn",
            Self::SetPrintErrFn => "setPrintErrFn",
            Self::StringPrint => "stringPrint",
            Self::Flush => "flush",
            Self::PrStrWithOpts => "prStrWithOpts",
            Self::PrnStrWithOpts => "prnStrWithOpts",
            Self::PrSequentialWriter => "prSequentialWriter",
            Self::PrSeqWriter => "prSeqWriter",
            Self::PrWriterFn => "prWriterFn",
            Self::PrintMap => "printMap",
            Self::PrintPrefixMap => "printPrefixMap",
            Self::PrintMetaQ => "printMetaQ",
            Self::EnableConsolePrint => "enableConsolePrint",
            Self::PrintFnBodies => "printFnBodies",
            Self::PrintErrFn => "printErrFn",
            Self::ReplOne => "replOne",
            Self::ReplTwo => "replTwo",
            Self::ReplThree => "replThree",
            Self::ReplError => "replError",
            Self::SourceFile => "sourceFile",
            Self::Eval => "eval",
            Self::Macroexpand => "macroexpand",
            Self::Macroexpand1 => "macroexpand1",
            Self::MultiFn => "MultiFn",
            Self::IMultiFn => "IMultiFn",
            Self::MakeHierarchy => "makeHierarchy",
            Self::GetGlobalHierarchy => "getGlobalHierarchy",
            Self::Isa => "isa",
            Self::Derive => "derive",
            Self::Underive => "underive",
            Self::Parents => "parents",
            Self::Ancestors => "ancestors",
            Self::Descendants => "descendants",
            Self::Bases => "bases",
            Self::Supers => "supers",
            Self::RemoveAllMethods => "removeAllMethods",
            Self::ResetMultiFnProtocol => "removeAllMethods",
            Self::AddMethod => "addMethod",
            Self::RemoveMethod => "removeMethod",
            Self::RemoveMethodProtocol => "removeMethod",
            Self::PreferMethod => "preferMethod",
            Self::PreferMethodProtocol => "preferMethod",
            Self::Methods => "methods",
            Self::MethodsProtocol => "methods",
            Self::GetMethod => "getMethod",
            Self::GetMethodProtocol => "getMethod",
            Self::Prefers => "prefers",
            Self::PrefersProtocol => "prefers",
            Self::DefaultDispatchVal => "defaultDispatchVal",
            Self::DefaultDispatchValProtocol => "defaultDispatchVal",
            Self::DispatchFn => "dispatchFn",
            Self::DispatchFnProtocol => "dispatchFn",
            Self::Keyword => "keyword",
            Self::Symbol => "symbol",
            Self::Vector => "vector",
            Self::List => "list",
            Self::HashMap => "hashMap",
            Self::ArrayMap => "arrayMap",
            Self::HashSet => "hashSet",
            Self::Dissoc => "dissoc",
            Self::Disj => "disj",
            Self::Conj => "conj",
            Self::Transient => "transient",
            Self::PersistentBang => "persistentBang",
            Self::ConjBang => "conjBang",
            Self::AssocBang => "assocBang",
            Self::DissocBang => "dissocBang",
            Self::DisjBang => "disjBang",
            Self::PopBang => "popBang",
            Self::IEditableCollection => "IEditableCollection",
            Self::ITransientCollection => "ITransientCollection",
            Self::ITransientAssociative => "ITransientAssociative",
            Self::ITransientMap => "ITransientMap",
            Self::ITransientVector => "ITransientVector",
            Self::ITransientSet => "ITransientSet",
            Self::AsTransientProtocol => "asTransientProtocol",
            Self::PersistentBangProtocol => "persistentBangProtocol",
            Self::ConjBangProtocol => "conjBangProtocol",
            Self::AssocBangProtocol => "assocBangProtocol",
            Self::DissocBangProtocol => "dissocBangProtocol",
            Self::DisjoinBangProtocol => "disjoinBangProtocol",
            Self::PopBangProtocol => "popBangProtocol",
            Self::AssocNBangProtocol => "assocNBangProtocol",
            Self::Assoc => "assoc",
            Self::Seq => "seq",
            Self::SeqToMap => "seqToMap",
            Self::First => "first",
            Self::Rest => "rest",
            Self::Next => "next",
            Self::Name => "name",
            Self::Namespace => "namespace",
            Self::Subs => "subs",
            Self::Count => "count",
            Self::Nth => "nth",
            Self::Get => "get",
            Self::GetIn => "getIn",
            Self::AssocIn => "assocIn",
            Self::UpdateIn => "updateIn",
            Self::SelectKeys => "selectKeys",
            Self::Merge => "merge",
            Self::MergeWith => "mergeWith",
            Self::SomeVals => "someVals",
            Self::RequiredGet => "requiredGet",
            Self::MinKey => "minKey",
            Self::MaxKey => "maxKey",
            Self::Reductions => "reductions",
            Self::Replace => "replace",
            Self::Distinct => "distinct",
            Self::IsDistinct => "isDistinct",
            Self::Sort => "sort",
            Self::SortBy => "sortBy",
            Self::SomeFn => "someFn",
            Self::EveryPred => "everyPred",
            Self::Memoize => "memoize",
            Self::Rand => "rand",
            Self::RandInt => "randInt",
            Self::RandNth => "randNth",
            Self::ParseLong => "parseLong",
            Self::ParseDouble => "parseDouble",
            Self::ParseUuid => "parseUuid",
            Self::ParseBoolean => "parseBoolean",
            Self::IsJsSymbol => "isJsSymbol",
            Self::IsSpecialSymbol => "isSpecialSymbol",
            Self::ToArray2d => "toArray2d",
            Self::IntArray => "intArray",
            Self::LongArray => "longArray",
            Self::DoubleArray => "doubleArray",
            Self::ObjectArray => "objectArray",
            Self::GroupBy => "groupBy",
            Self::Frequencies => "frequencies",
            Self::Trampoline => "trampoline",
            Self::Comparator => "comparator",
            Self::UpdateVals => "updateVals",
            Self::UpdateKeys => "updateKeys",
            Self::Zipmap => "zipmap",
            Self::Contains => "contains",
            Self::Find => "find",
            Self::IsCloneable => "isCloneable",
            Self::Every => "every",
            Self::Set => "set",
            Self::Equal => "equal",
            Self::Reduce => "reduce",
            Self::Add => "add",
            Self::Subtract => "subtract",
            Self::Multiply => "multiply",
            Self::Divide => "divide",
            Self::Inc => "inc",
            Self::Dec => "dec",
            Self::Less => "less",
            Self::LessEqual => "lessEqual",
            Self::Greater => "greater",
            Self::GreaterEqual => "greaterEqual",
            Self::NumericEqual => "numericEqual",
            Self::Max => "max",
            Self::Min => "min",
            Self::Abs => "abs",
            Self::Int => "int",
            Self::Long => "long",
            Self::Byte => "byte",
            Self::Short => "short",
            Self::Float => "float",
            Self::Double => "double",
            Self::Char => "char",
            Self::Longs => "longs",
            Self::Doubles => "doubles",
            Self::Floats => "floats",
            Self::Ints => "ints",
            Self::Shorts => "shorts",
            Self::Chars => "chars",
            Self::Bytes => "bytes",
            Self::Booleans => "booleans",
            Self::UncheckedInt => "uncheckedInt",
            Self::UncheckedLong => "uncheckedLong",
            Self::UncheckedByte => "uncheckedByte",
            Self::UncheckedChar => "uncheckedChar",
            Self::UncheckedShort => "uncheckedShort",
            Self::UncheckedFloat => "uncheckedFloat",
            Self::UncheckedDouble => "uncheckedDouble",
            Self::UncheckedAdd => "uncheckedAdd",
            Self::UncheckedAddInt => "uncheckedAddInt",
            Self::UncheckedSubtract => "uncheckedSubtract",
            Self::UncheckedSubtractInt => "uncheckedSubtractInt",
            Self::UncheckedMultiply => "uncheckedMultiply",
            Self::UncheckedMultiplyInt => "uncheckedMultiplyInt",
            Self::UncheckedDivideInt => "uncheckedDivideInt",
            Self::UncheckedInc => "uncheckedInc",
            Self::UncheckedIncInt => "uncheckedIncInt",
            Self::UncheckedDec => "uncheckedDec",
            Self::UncheckedDecInt => "uncheckedDecInt",
            Self::UncheckedNegate => "uncheckedNegate",
            Self::UncheckedNegateInt => "uncheckedNegateInt",
            Self::UncheckedRemainderInt => "uncheckedRemainderInt",
            Self::JsMod => "jsMod",
            Self::Mod => "mod",
            Self::Quot => "quot",
            Self::Rem => "rem",
            Self::BitXor => "bitXor",
            Self::BitAnd => "bitAnd",
            Self::BitOr => "bitOr",
            Self::BitAndNot => "bitAndNot",
            Self::BitNot => "bitNot",
            Self::BitClear => "bitClear",
            Self::BitFlip => "bitFlip",
            Self::BitSet => "bitSet",
            Self::BitTest => "bitTest",
            Self::BitShiftLeft => "bitShiftLeft",
            Self::BitShiftRight => "bitShiftRight",
            Self::BitShiftRightZeroFill => "bitShiftRightZeroFill",
            Self::UnsignedBitShiftRight => "unsignedBitShiftRight",
            Self::BitCount => "bitCount",
            Self::IsZero => "isZero",
            Self::IsPositive => "isPositive",
            Self::IsNegative => "isNegative",
            Self::IsEven => "isEven",
            Self::IsOdd => "isOdd",
            Self::IsInteger => "isInteger",
            Self::IsInt => "isInt",
            Self::IsPositiveInt => "isPositiveInt",
            Self::IsNegativeInt => "isNegativeInt",
            Self::IsNaturalInt => "isNaturalInt",
            Self::IsNumber => "isNumber",
            Self::IsFloat => "isFloat",
            Self::IsDouble => "isDouble",
            Self::IsInfinite => "isInfinite",
            Self::IsNaN => "isNaN",
            Self::Boolean => "boolean",
            Self::IsBoolean => "isBoolean",
            Self::IsTrue => "isTrue",
            Self::IsFalse => "isFalse",
            Self::IsNil => "isNil",
            Self::IsSome => "isSome",
            Self::IsUndefined => "isUndefined",
            Self::Not => "not",
            Self::NotEqual => "notEqual",
            Self::Identity => "identity",
            Self::IsAny => "isAny",
            Self::IsString => "isString",
            Self::IsChar => "isChar",
            Self::IsKeyword => "isKeyword",
            Self::IsSymbol => "isSymbol",
            Self::IsIdent => "isIdent",
            Self::IsSimpleIdent => "isSimpleIdent",
            Self::IsQualifiedIdent => "isQualifiedIdent",
            Self::IsSimpleKeyword => "isSimpleKeyword",
            Self::IsQualifiedKeyword => "isQualifiedKeyword",
            Self::IsSimpleSymbol => "isSimpleSymbol",
            Self::IsQualifiedSymbol => "isQualifiedSymbol",
            Self::KeywordIdentical => "keywordIdentical",
            Self::SymbolIdentical => "symbolIdentical",
            Self::IsFn => "isFn",
            Self::IsIFn => "isIFn",
            Self::IsArray => "isArray",
            Self::IsObject => "isObject",
            Self::IsColl => "isColl",
            Self::IsList => "isList",
            Self::IsSeq => "isSeq",
            Self::IsSeqable => "isSeqable",
            Self::IsSequential => "isSequential",
            Self::IsVector => "isVector",
            Self::IsMap => "isMap",
            Self::IsSet => "isSet",
            Self::IsAssociative => "isAssociative",
            Self::IsIFind => "isIFind",
            Self::IsCounted => "isCounted",
            Self::IsIndexed => "isIndexed",
            Self::IsReduceable => "isReduceable",
            Self::IsReversible => "isReversible",
            Self::IsSorted => "isSorted",
            Self::IsRecord => "isRecord",
            Self::IsMapEntry => "isMapEntry",
            Self::IsChunkedSeq => "isChunkedSeq",
            Self::IsEmpty => "isEmpty",
            Self::Completing => "completing",
            Self::Transduce => "transduce",
            Self::EnsureReduced => "ensureReduced",
            Self::HaltWhen => "haltWhen",
            Self::Dedupe => "dedupe",
            Self::RandomSample => "randomSample",
            Self::Reduced => "reduced",
            Self::IsReduced => "isReduced",
            Self::Unreduced => "unreduced",
            Self::Deref => "deref",
            Self::Delay => "Delay",
            Self::DelayFactory => "Delay",
            Self::LazySeqFactory => "LazySeq",
            Self::IsDelay => "isDelay",
            Self::Force => "force",
            Self::Realized => "realized",
            Self::IPending => "IPending",
            Self::RealizedProtocol => "realized",
            Self::Nthrest => "nthrest",
            Self::Nthnext => "nthnext",
            Self::Meta => "meta",
            Self::WithMeta => "withMeta",
            Self::SortedMap => "sortedMap",
            Self::SortedMapBy => "sortedMapBy",
            Self::SortedSet => "sortedSet",
            Self::SortedSetBy => "sortedSetBy",
            Self::Subseq => "subseq",
            Self::Rsubseq => "rsubseq",
            Self::MkBoundFn => "mkBoundFn",
            Self::VaryMeta => "varyMeta",
            Self::ResetMeta => "resetMeta",
            Self::AlterMeta => "alterMeta",
            Self::IMeta => "IMeta",
            Self::IWithMeta => "IWithMeta",
            Self::IMapEntry => "IMapEntry",
            Self::IFind => "IFind",
            Self::ISorted => "ISorted",
            Self::IChunkedSeq => "IChunkedSeq",
            Self::KeyProtocol => "keyProtocol",
            Self::ValProtocol => "valProtocol",
            Self::FindProtocol => "findProtocol",
            Self::SortedSeqProtocol => "sortedSeqProtocol",
            Self::SortedSeqFromProtocol => "sortedSeqFromProtocol",
            Self::EntryKeyProtocol => "entryKeyProtocol",
            Self::ComparatorProtocol => "comparatorProtocol",
            Self::ChunkedFirstProtocol => "chunkedFirstProtocol",
            Self::ChunkedRestProtocol => "chunkedRestProtocol",
            Self::InvokeProtocol => "invokeProtocol",
            Self::WriteAll => "writeAll",
            Self::IsIterable => "isIterable",
            Self::PersistentVector => "PersistentVector",
            Self::SubvecType => "Subvec",
            Self::PersistentArrayMap => "PersistentArrayMap",
            Self::PersistentHashMap => "PersistentHashMap",
            Self::PersistentTreeMap => "PersistentTreeMap",
            Self::PersistentTreeSet => "PersistentTreeSet",
            Self::PersistentTreeMapSeq => "PersistentTreeMapSeq",
            Self::PersistentHashSet => "PersistentHashSet",
            Self::CycleType => "Cycle",
            Self::RepeatType => "Repeat",
            Self::IterateType => "Iterate",
            Self::ListType => "List",
            Self::EmptyList => "EmptyList",
            Self::ConsType => "Cons",
            Self::IndexedSeq => "IndexedSeq",
            Self::LazySeq => "LazySeq",
            Self::PersistentQueue => "PersistentQueue",
            Self::KeywordType => "Keyword",
            Self::SymbolType => "Symbol",
            Self::ReducedType => "Reduced",
            Self::UUID => "UUID",
            Self::MapEntry => "MapEntry",
            Self::IRecord => "IRecord",
            Self::ICloneable => "ICloneable",
            Self::IPrintWithWriter => "IPrintWithWriter",
            Self::IWriter => "IWriter",
            Self::Clone => "clone",
            Self::PrWriter => "prWriter",
            Self::Write => "write",
            Self::FlushWriter => "flushWriter",
            Self::Satisfies => "satisfies",
            Self::Implements => "implements",
            Self::ProtocolSentinel => "protocolSentinel",
            Self::FnMarker => "Fn",
            Self::IList => "IList",
            Self::IFn => "IFn",
            Self::ISeqable => "ISeqable",
            Self::ISeq => "ISeq",
            Self::INext => "INext",
            Self::ICounted => "ICounted",
            Self::IIndexed => "IIndexed",
            Self::ILookup => "ILookup",
            Self::ISequential => "ISequential",
            Self::IAssociative => "IAssociative",
            Self::IReduce => "IReduce",
            Self::IKVReduce => "IKVReduce",
            Self::IVector => "IVector",
            Self::IMap => "IMap",
            Self::ICollection => "ICollection",
            Self::IEmptyableCollection => "IEmptyableCollection",
            Self::ISet => "ISet",
            Self::IStack => "IStack",
            Self::IReversible => "IReversible",
            Self::IComparable => "IComparable",
            Self::IIterable => "IIterable",
            Self::ReduceProtocol => "reduceProtocol",
            Self::KvReduceProtocol => "kvReduceProtocol",
            Self::AssocProtocol => "assocProtocol",
            Self::AssocNProtocol => "assocNProtocol",
            Self::DissocProtocol => "dissocProtocol",
            Self::ConjProtocol => "conjProtocol",
            Self::EmptyProtocol => "emptyProtocol",
            Self::DisjoinProtocol => "disjoinProtocol",
            Self::PeekProtocol => "peekProtocol",
            Self::PopProtocol => "popProtocol",
            Self::RseqProtocol => "rseqProtocol",
            Self::CompareProtocol => "compareProtocol",
            Self::Compare => "compare",
            Self::IteratorProtocol => "iteratorProtocol",
            Self::ReduceKv => "reduceKv",
            Self::Subvec => "subvec",
            Self::EquivMap => "equivMap",
            Self::SeqIter => "SeqIter",
            Self::RangedIterator => "RangedIterator",
            Self::IHash => "IHash",
            Self::IEquiv => "IEquiv",
            Self::HashProtocol => "hashProtocol",
            Self::EquivProtocol => "equivProtocol",
            Self::Type => "type",
            Self::SeqProtocol => "seqProtocol",
            Self::FirstProtocol => "firstProtocol",
            Self::RestProtocol => "restProtocol",
            Self::NextProtocol => "nextProtocol",
            Self::CountProtocol => "countProtocol",
            Self::NthProtocol => "nthProtocol",
            Self::LookupProtocol => "lookupProtocol",
            Self::ContainsProtocol => "containsProtocol",

            Self::MetaProtocol => "metaProtocol",
            Self::WithMetaProtocol => "withMetaProtocol",
            Self::Empty => "empty",
            Self::Peek => "peek",
            Self::Pop => "pop",
            Self::Rseq => "rseq",
            Self::Keys => "keys",
            Self::Vals => "vals",
            Self::Repeat => "repeat",
            Self::Cycle => "cycle",
            Self::Atom => "atom",
            Self::Reset => "reset",
            Self::Swap => "swap",
            Self::ResetVals => "resetVals",
            Self::SwapVals => "swapVals",
            Self::CompareAndSet => "compareAndSet",
            Self::SetValidator => "setValidator",
            Self::GetValidator => "getValidator",
            Self::AddWatch => "addWatch",
            Self::RemoveWatch => "removeWatch",
            Self::NotifyWatches => "notifyWatches",
            Self::AddWatchProtocol => "addWatchProtocol",
            Self::RemoveWatchProtocol => "removeWatchProtocol",
            Self::DerefProtocol => "derefProtocol",
            Self::ResetProtocol => "resetProtocol",
            Self::SwapProtocol => "swapProtocol",
            Self::Volatile => "volatile",
            Self::IsVolatile => "isVolatile",
            Self::VReset => "vreset",
            Self::VResetProtocol => "vresetProtocol",
            Self::AtomType => "Atom",
            Self::AtomFactory => "atomFactory",
            Self::VolatileType => "Volatile",
            Self::VolatileFactory => "volatileFactory",
            Self::IDeref => "IDeref",
            Self::IDerefWithTimeout => "IDerefWithTimeout",
            Self::DerefWithTimeoutProtocol => "derefWithTimeoutProtocol",
            Self::Inst => "Inst",
            Self::InstMsProtocol => "instMsProtocol",
            Self::IUUID => "IUUID",
            Self::ASeq => "ASeq",
            Self::IAtom => "IAtom",
            Self::IReset => "IReset",
            Self::ISwap => "ISwap",
            Self::IVolatile => "IVolatile",
            Self::IWatchable => "IWatchable",
            Self::Update => "update",

            Self::PrStr => "prStr",
            Self::PrStrStar => "prStrStar",
            Self::StringBufferWriter => "StringBufferWriter",
            Self::Str => "str",
            Self::Identical => "identical",
            Self::IsUuid => "isUuid",
            Self::IsInst => "isInst",
            Self::InstMs => "instMs",
            Self::Uuid => "uuid",
            Self::RePattern => "rePattern",
            Self::ReFind => "reFind",
            Self::ReSeq => "reSeq",
            Self::ReMatches => "reMatches",
            Self::IsRegex => "isRegex",
            Self::Vec => "vec",
            Self::Concat => "concat",
            Self::Sequence => "sequence",
            Self::Eduction => "eduction",
            Self::EductionType => "Eduction",
            Self::Apply => "apply",
            Self::ArraySeq => "arraySeq",
            Self::PrimSeq => "primSeq",

            Self::ApplyTo => "applyTo",
            Self::Constantly => "constantly",
            Self::Complement => "complement",
            Self::Comp => "comp",
            Self::Partial => "partial",
            Self::Juxt => "juxt",
            Self::Fnil => "fnil",
            Self::Cons => "cons",
            Self::ListStar => "listStar",
            Self::Iterate => "iterate",
            Self::Take => "take",
            Self::Range => "range",
            Self::ToArray => "toArray",
            Self::Array => "array",
            Self::AGet => "aget",
            Self::ASet => "aset",
            Self::ALength => "alength",
            Self::AClone => "aclone",
            Self::MakeArray => "makeArray",
            Self::IntoArray => "intoArray",
            Self::JsObj => "jsObj",
            Self::JsKeys => "jsKeys",
            Self::JsDelete => "jsDelete",
            Self::JsIn => "jsIn",
            Self::JsInvoke => "jsInvoke",
            Self::UncheckedGet => "uncheckedGet",
            Self::UncheckedSet => "uncheckedSet",
            Self::CheckedAGet => "checkedAget",
            Self::CheckedASet => "checkedAset",
            Self::CheckedAGetStrict => "checkedAgetStrict",
            Self::CheckedASetStrict => "checkedAsetStrict",

            Self::Second => "second",
            Self::Ffirst => "ffirst",
            Self::Nfirst => "nfirst",
            Self::Fnext => "fnext",
            Self::Nnext => "nnext",
            Self::Reverse => "reverse",
            Self::Some => "some",
            Self::NotEvery => "notEvery",
            Self::NotAny => "notAny",
            Self::NotEmpty => "notEmpty",
            Self::Run => "run",
            Self::MapSeq => "mapSeq",
            Self::Drop => "drop",
            Self::Repeatedly => "repeatedly",
            Self::Replicate => "replicate",
            Self::MapIndexed => "mapIndexed",
            Self::Mapcat => "mapcat",
            Self::Filter => "filter",
            Self::Remove => "remove",
            Self::Keep => "keep",
            Self::KeepIndexed => "keepIndexed",
            Self::TakeWhile => "takeWhile",
            Self::DropWhile => "dropWhile",
            Self::TakeLast => "takeLast",
            Self::DropLast => "dropLast",
            Self::TakeNth => "takeNth",
            Self::SplitAt => "splitAt",
            Self::SplitWith => "splitWith",
            Self::Partition => "partition",
            Self::PartitionAll => "partitionAll",
            Self::PartitionBy => "partitionBy",
            Self::Interleave => "interleave",
            Self::Interpose => "interpose",
            Self::Dorun => "dorun",
            Self::Doall => "doall",
            Self::BoundedCount => "boundedCount",
            Self::Last => "last",
            Self::Butlast => "butlast",
            Self::Mapv => "mapv",
            Self::Filterv => "filterv",
            Self::ChunkFirst => "chunkFirst",
            Self::ChunkRest => "chunkRest",
            Self::ChunkNext => "chunkNext",
            Self::ChunkCons => "chunkCons",
            Self::ChunkedConsClass => "ChunkedCons",
            Self::ChunkBuffer => "chunkBuffer",
            Self::ChunkBufferClass => "ChunkBuffer",
            Self::ChunkAppend => "chunkAppend",
            Self::Chunk => "chunk",
            Self::ArrayChunk => "arrayChunk",
            Self::IChunk => "IChunk",
            Self::IChunkedNext => "IChunkedNext",
            Self::IDrop => "IDrop",
            Self::DropProtocol => "dropProtocol",
            Self::DropFirstProtocol => "dropFirstProtocol",
            Self::ChunkedNextProtocol => "chunkedNextProtocol",
            Self::ChunkedSeq => "ChunkedSeq",

            Self::Into => "into",
            Self::IsVar => "isVar",
            Self::Hash => "hash",
            Self::HashCombine => "hashCombine",
            Self::MixCollectionHash => "mixCollectionHash",
            Self::HashOrderedColl => "hashOrderedColl",
            Self::HashUnorderedColl => "hashUnorderedColl",
            Self::HashDouble => "hashDouble",
            Self::HashString => "stringHash",
            Self::IntRotateLeft => "rotateLeft",
            Self::Imul => "imul",
            Self::INamed => "INamed",
            Self::NameProtocol => "nameProtocol",
            Self::NamespaceProtocol => "namespaceProtocol",

            Self::VarClass => "Var",
            Self::Test => "test",
            Self::Print => "printCore",
            Self::Out => "out",
            Self::PrintFn => "printFn",
            Self::UncheckedArrays => "uncheckedArrays",
            Self::PrintNewline => "printNewline",
            Self::PrintReadably => "printReadably",
            Self::PrintLength => "printLength",
            Self::RandomUuid => "randomUuid",
            Self::IsUri => "isUri",
            Self::Cat => "cat",
            Self::RangeClass => "Range",
            Self::IntegerRangeClass => "IntegerRange",
            Self::NodeSeqClass => "NodeSeq",
            Self::PersistentArrayMapSeqClass => "PersistentArrayMapSeq",
            Self::ArrayNodeSeqClass => "ArrayNodeSeq",
            Self::RSeqClass => "RSeq",
            Self::BlackNodeClass => "BlackNode",
            Self::RedNodeClass => "RedNode",
            Self::TransientVectorClass => "TransientVector",
            Self::TransientArrayMapClass => "TransientArrayMap",
            Self::TransientHashMapClass => "TransientHashMap",
            Self::TransientHashSetClass => "TransientHashSet",
            Self::ArrayList => "arrayList",
            Self::ArrayListClass => "ArrayList",
            Self::ArrayNodeClass => "ArrayNode",
            Self::ArrayNodeIteratorClass => "ArrayNodeIterator",
            Self::BitmapIndexedNodeClass => "BitmapIndexedNode",
            Self::BoxClass => "Box",
            Self::HashCollisionNodeClass => "HashCollisionNode",
            Self::HashMapIterClass => "HashMapIter",
            Self::HashMapLiteClass => "HashMapLite",
            Self::HashSetIterClass => "HashSetIter",
            Self::NeverEquivClass => "NeverEquiv",
            Self::ObjMapClass => "ObjMap",
            Self::ObjMapIteratorClass => "ObjMapIterator",
            Self::SetLiteClass => "SetLite",
            Self::VectorLiteClass => "VectorLite",
            Self::VectorLiteIteratorClass => "VectorLiteIterator",
            Self::VectorNodeClass => "VectorNode",
            Self::TreeSeq => "treeSeq",
            Self::Flatten => "flatten",
            Self::Iter => "iter",
            Self::Es6IteratorSeq => "es6IteratorSeq",
            Self::Es6Iterator => "es6Iterator",
            Self::Es6EntriesIterator => "es6EntriesIterator",
            Self::Demunge => "demunge",
            Self::MungeStr => "mungeStr",
            Self::Munge => "munge",
            Self::EncodeClojureProtocol => "encodeClojureProtocol",
            Self::EncodeKeyProtocol => "encodeKeyProtocol",
            Self::EncodeJsProtocol => "encodeJsProtocol",
            Self::IEncodeClojure => "IEncodeClojure",
            Self::IEncodeJs => "IEncodeJS",
            Self::KeyToJs => "keyToJs",
            Self::JsToClj => "jsToClj",
            Self::CljToJs => "cljToJs",
            Self::IsTaggedLiteral => "isTaggedLiteral",
            Self::TaggedLiteral => "taggedLiteral",
            Self::PrintlnStr => "printlnStr",
            Self::PrintStr => "printStr",
            Self::PrnStr => "prnStr",
            Self::Newline => "newline",
            Self::Pr => "pr",
            Self::Prn => "prn",
            Self::Println => "println",
            Self::PrintNamespaceMaps => "printNamespaceMaps",
            Self::PrintLevel => "printLevel",
            Self::Iteration => "iteration",
            Self::JsIterable => "jsIterable",
            Self::Shuffle => "shuffle",
            Self::PartitionVAll => "partitionVAll",
            Self::PartitionV => "partitionV",
            Self::SplitVAt => "splitVAt",
            Self::ExceptionInfo => "ExceptionInfo",
            Self::ExInfo => "exInfo",
            Self::ExData => "exData",
            Self::ExMessage => "exMessage",
            Self::ExCause => "exCause",
            Self::IsInstance => "isInstance",
            Self::ThrowableToMap => "throwableToMap",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct GlobalId(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct JsGlobalId(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct RecurTargetId(pub usize);

#[derive(Clone, Debug, PartialEq)]
pub struct RecurTarget {
    pub params: Vec<LocalId>,
    pub protocol_impl: bool,
    pub receiver_from_this: bool,
    pub used: bool,
    pub argument_slots: Vec<Option<usize>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GlobalBinding {
    /// Active source generation is a type/record descriptor, not an alias.
    pub type_descriptor: bool,
    /// Existence probes may reserve storage before an actual definition.
    pub declared: bool,
    /// Removed on a dev watch or REPL reload. Always `false` in release builds
    /// and for globals never unbound by a reload (such as `exists?` reservations).
    pub unbound: bool,
    pub constant: bool,
    /// Defined by `goog-define`: a `constant` whose literal initializer a build
    /// may replace (`ApplicationOptions::defines`, `--define`).
    pub define: bool,
    pub boolean_tag: bool,
    pub metadata: Option<ExprId>,
    pub namespace: String,
    pub name: String,
    pub span: Span,
    pub source_index: usize,
}

/// The host global holding JavaScript packages required by string libspecs.
/// `["react" :as r]` lowers `r/createElement` to the path
/// `[PACKAGE_REGISTRY, "react", "createElement"]`; the host supplies the object.
pub const PACKAGE_REGISTRY: &str = "lightCljsPackages";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JsGlobal {
    /// Validated JavaScript identifiers, never raw source interpolation. Below
    /// [`PACKAGE_REGISTRY`], the second component is an arbitrary package name;
    /// emitters always quote it.
    pub path: Vec<String>,
}

impl JsGlobal {
    /// The package name and member path of a registry lookup.
    pub fn package(&self) -> Option<(&str, &[String])> {
        match self.path.as_slice() {
            [root, package, members @ ..] if root == PACKAGE_REGISTRY => Some((package, members)),
            _ => None,
        }
    }
}

/// A namespace whose dependencies have already been placed earlier in the slice.
/// The caller validates its first `ns` form and the dependency graph.
pub struct NamespaceInput<'a> {
    pub name: &'a str,
    pub source: &'a str,
    pub syntax: &'a SyntaxTree,
    pub aliases: &'a [(String, String)],
    pub requires: &'a [String],
}

/// Both analysis (including native macro expansion) and emission track value use.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExprContext {
    Value,
    Discard,
    Return,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    Nil,
    Bool(bool),
    Number(f64),
    String(StringId),
    ReaderLiteral {
        kind: CompilerLiteralKind,
        items: Vec<ExprId>,
        /// Quoted #js data keeps its explicit compiler form brand on export.
        quoted: bool,
    },
    /// One executable metadata value, cached independently in a demanded session.
    DefinitionTest {
        value: ExprId,
        unit: usize,
    },
    /// A compile-time namespace view; application emission keeps only value.
    NamespaceView {
        namespace: StringId,
        value: ExprId,
    },
    WithMeta {
        value: ExprId,
        metadata: ExprId,
    },
    Var {
        definition: bool,
        value: ExprId,
        symbol: NamedLiteralId,
        metadata: Option<ExprId>,
    },
    Keyword(NamedLiteralId),
    Symbol(NamedLiteralId),
    List(Vec<ExprId>),
    Vector(Vec<ExprId>),
    Map(Vec<ExprId>),
    Set(Vec<ExprId>),
    /// Canonical source constants whose reader identity survives lowering.
    LiteralMap(Vec<ExprId>),
    LiteralSet(Vec<ExprId>),
    CoreFn(CoreFnId),
    Local(LocalId),
    Global(GlobalId),
    JsGlobal(JsGlobalId),
    ThisAs {
        binding: LocalId,
        body: ExprId,
    },
    JsArguments,
    JsTemplate {
        segments: Vec<String>,
        args: Vec<ExprId>,
    },
    JsIndex {
        receiver: ExprId,
        indices: Vec<ExprId>,
    },
    JsDelete {
        receiver: ExprId,
        key: ExprId,
    },
    QualifiedMethod {
        class: ExprId,
        method: Option<String>,
    },
    CopyArguments(ExprId),
    DefProtocol {
        global: GlobalId,
        methods: Vec<ProtocolMethod>,
        via_metadata: bool,
    },
    ProtocolPredicate {
        protocol: ExprId,
        value: ExprId,
        key: String,
        direct: bool,
    },
    ExtendType {
        instance: bool,
        return_target: bool,
        target: ExprId,
        methods: Vec<(MethodDispatch, FnMethod)>,
    },
    Reify {
        metadata: Option<ExprId>,
        captures: Vec<LocalId>,
        methods: Vec<(MethodDispatch, FnMethod)>,
    },
    DefType {
        record: bool,
        global: GlobalId,
        methods: Vec<(MethodDispatch, FnMethod)>,
        layout: Box<TypeLayout>,
    },
    Construct {
        callee: ExprId,
        args: Vec<ExprId>,
    },
    Assert {
        test: ExprId,
        message: Option<ExprId>,
        form: StringId,
    },
    Def {
        global: GlobalId,
        init: Option<ExprId>,
        test: Option<ExprId>,
        once: bool,
    },
    SetGlobal {
        target: ExprId,
        value: ExprId,
    },
    Binding {
        bindings: Vec<(ExprId, ExprId)>,
        body: ExprId,
    },
    WithOutStr(ExprId),
    Exists(ExprId),
    /// `(light.lazy/loadable target)`: a reference to code a chunked build
    /// may load later, recorded in [`Program::lazy_targets`]. Its value is a
    /// new `light.lazy/Loadable`, and `class` reads that type: a
    /// [`ExprKind::Global`] of it, the only child. The target is no child,
    /// since the site does not read it until the loadable is loaded.
    Loadable {
        target: LazyTargetId,
        class: ExprId,
    },
    /// `(light.lazy/loadable-type)`: the runtime's `Loadable` type, which
    /// `light.lazy/Loadable` holds (`src/compiler_libraries/light/lazy.cljs`).
    /// The runtime owns it so that a program pays only for the parts of a type
    /// it can observe (unit `Loadable` of `src/js_runtime.js`).
    LoadableType,
    /// Resolve checks binding identity in the compiler, value availability in applications.
    BindingExists(ExprId),
    BooleanHint(ExprId),
    Property {
        receiver: ExprId,
        property: String,
    },
    MethodCall {
        receiver: ExprId,
        method: String,
        args: Vec<ExprId>,
    },
    If {
        test: ExprId,
        yes: ExprId,
        no: ExprId,
    },
    Do(Vec<ExprId>),
    Let {
        bindings: Vec<(LocalId, ExprId)>,
        body: ExprId,
    },
    LetFn {
        bindings: Vec<(LocalId, ExprId)>,
        body: ExprId,
    },
    Loop {
        target: RecurTargetId,
        bindings: Vec<(LocalId, ExprId)>,
        body: ExprId,
    },
    Recur {
        target: RecurTargetId,
        args: Vec<ExprId>,
    },
    Throw(ExprId),
    /// `(await x)` inside an `^:async` function: JavaScript `await`.
    Await(ExprId),
    Try {
        body: ExprId,
        catches: Vec<CatchClause>,
        finally: Option<ExprId>,
    },
    Case {
        strict: bool,
        keyword_tests: bool,
        test: ExprId,
        branches: Vec<(ExprId, ExprId)>,
        default: Option<ExprId>,
    },
    Fn {
        name: Option<LocalId>,
        methods: Vec<FnMethod>,
    },
    Call {
        callee: ExprId,
        args: Vec<ExprId>,
    },
    InstanceOf {
        class: ExprId,
        value: ExprId,
    },
}

/// Constructor data is rare and larger than an ordinary expression. Keeping it
/// out of line prevents every AST node from paying for four optional IDs and
/// the field vector. Cloning a definition still owns its independent layout.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeLayout {
    pub constructor: Option<GlobalId>,
    pub body: Option<ExprId>,
    pub masks: Option<ExprId>,
    pub map_constructor: Option<GlobalId>,
    pub fields: Vec<String>,
    /// Whether a declared field is `^:mutable`, `^:unsynchronized-mutable`
    /// or `^:volatile-mutable`. A record's own `__hash` slot does not count.
    pub mutable: bool,
}

/// Each overload owns a separate parameter scope and shares the function name.
#[derive(Clone, Debug, PartialEq)]
pub struct FnMethod {
    pub params: Vec<LocalId>,
    pub rest: Option<LocalId>,
    pub body: ExprId,
    pub target: RecurTargetId,
    pub captures: Vec<LocalId>,
    /// A method of an `^:async` `fn`: an `async function`, whose body may
    /// `await` and whose calls return a Promise. Type methods never are.
    pub asynchronous: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatchClause {
    pub class: Option<ExprId>,
    pub binding: LocalId,
    pub body: ExprId,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum MethodKind {
    Function,
    IFn,
    Protocol,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProtocolMethod {
    pub global: GlobalId,
    pub key: String,
    pub arities: Vec<usize>,
    pub variadic: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MethodDispatch {
    Protocol(String),
    Builtin(String),
}

/// Which file of a namespace a form, diagnostic, warning, or deferred unit
/// originated from. For a single-file namespace this is always [`Self::Runtime`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[doc(hidden)]
pub enum SourceHalf {
    CompileTime,
    #[default]
    Runtime,
}

/// The optional compile-time `.cljc` half of a two-file namespace.
pub(crate) struct CompileHalfInput<'a> {
    pub path: &'a str,
    pub source: &'a str,
    pub syntax: &'a SyntaxTree,
}

/// Bindings recorded while analyzing the compile-time `.cljc` half of a
/// two-file namespace, checked against every definition in the runtime half.
#[derive(Clone)]
pub(crate) struct TwoFileCompileBindings {
    pub compile_path: String,
    pub compile_source: std::sync::Arc<String>,
    pub runtime_path: String,
    pub bindings: HashMap<String, (crate::macro_host::SourceBindingKind, Span)>,
}

/// Two-file namespace identity carried by a [`crate::compilation_session::DefinitionSnapshot`].
#[derive(Clone)]
pub(crate) struct TwoFileDeferred {
    pub in_compile_half: bool,
    pub compile_path: String,
    pub runtime_path: String,
    pub compile_bindings: Option<std::sync::Arc<TwoFileCompileBindings>>,
}

pub(crate) enum TwoFileState {
    Compile {
        compile_path: String,
        compile_source: std::sync::Arc<String>,
        runtime_path: String,
        bindings: HashMap<String, (crate::macro_host::SourceBindingKind, Span)>,
    },
    Runtime {
        compile_bindings: std::sync::Arc<TwoFileCompileBindings>,
    },
    DeferredCompile {
        compile_path: String,
        runtime_path: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
    pub context: ExprContext,
    pub source_index: usize,
    /// True when this expression came from the compile-time `.cljc` half of
    /// a two-file namespace. Packed alongside `context` with zero size growth.
    pub compile_half: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalBinding {
    /// Diagnostic spelling only. References and emitted names use LocalId.
    pub name: String,
    pub span: Span,
    pub source_index: usize,
}

/// Compilation demand is recorded separately from application reachability.
/// A generation can be analyzed for final output without ever being executed
/// by a macro. These owned facts contain no evaluator handles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompilationUse {
    pub name: String,
    pub generation: usize,
    pub analyses: usize,
    pub emissions: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeReaderNamespace {
    pub aliases: Vec<(String, String)>,
    pub refers: Vec<(String, String, String)>,
    pub excludes: Vec<String>,
    pub macros: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub(crate) module: Option<Box<crate::module::LinkedModule>>,
    /// Source namespaces present in this unit, including namespaces without Vars.
    pub namespaces: crate::arena::Arena<String>,
    /// Explicit source reader contexts; runtime reads never consult a loader.
    pub reader_contexts: crate::shared::Shared<
        crate::layered::Layered<String, crate::shared::Shared<RuntimeReaderNamespace>>,
    >,
    pub namespace_entries: crate::shared::Shared<crate::layered::Layered<ExprId, String>>,
    pub compilation_uses: Vec<CompilationUse>,
    pub exprs: crate::arena::Arena<Expr>,
    pub locals: crate::arena::Arena<LocalBinding>,
    pub recur_targets: crate::arena::Arena<RecurTarget>,
    pub protocols: crate::shared::Shared<crate::layered::Layered<GlobalId, Vec<ProtocolMethod>>>,
    pub record_constructors: crate::shared::Shared<crate::layered::LayeredSet<GlobalId>>,
    pub field_bindings:
        crate::shared::Shared<crate::layered::Layered<LocalId, (RecurTargetId, bool)>>,
    pub type_methods: crate::shared::Shared<crate::layered::LayeredSet<RecurTargetId>>,
    /// Runtime macro functions have two implicit parameters but public user arities.
    pub macro_functions: crate::shared::Shared<crate::layered::LayeredSet<ExprId>>,
    pub globals: crate::arena::Arena<GlobalBinding>,
    pub js_globals: crate::arena::Arena<JsGlobal>,
    /// Owned UTF-16 preserves even lone surrogate escapes.
    pub strings: crate::arena::Arena<Vec<u16>>,
    pub named_literals: crate::arena::Arena<NamedLiteral>,
    /// Every `light.lazy/loadable` site, in analysis order; an
    /// [`ExprKind::Loadable`] names its entry.
    pub lazy_targets: crate::shared::Shared<Vec<LazyTarget>>,
    /// The distinct namespaces lazy targets name, in first-site order; a
    /// [`LazyTarget::namespace`] indexes this table.
    pub lazy_namespaces: crate::shared::Shared<Vec<String>>,
    /// Package declarations in dependency and libspec order, keyed by source index.
    pub(crate) packages: crate::shared::Shared<Vec<(usize, PackageRequire)>>,
    /// For a program of several namespace sources, by source index (the
    /// position in `namespaces`): the source indices of the namespaces that
    /// source requires, in its `ns` form's order. Lazy references are not
    /// requires. Empty for a program not analyzed from namespace sources.
    pub namespace_requires: crate::shared::Shared<Vec<Vec<usize>>>,
    /// By source index, whether the source was reached only through lazy
    /// references: it is neither the entry nor a static dependency of it.
    /// Such sources follow the entry; see `NamespaceAnalysis::finish`.
    pub namespace_lazy_only: crate::shared::Shared<Vec<bool>>,
    /// For a program with two-file namespaces, maps each primary `source_index`
    /// to the extra index in [`crate::compiler::SourceFiles`] holding its
    /// compile-time `.cljc` half. Empty when no namespace is two-file.
    pub compile_half_sources: Vec<Option<usize>>,
    pub root: ExprId,
}

impl Program {
    /// Whether the dev build needs a package entry.
    pub fn has_packages(&self) -> bool {
        !self.packages.is_empty()
    }

    /// Whether the source namespace `namespace` declares macros: expanded
    /// code is part of every namespace that uses them, so a change to it
    /// reaches its requirers only by recompiling them.
    pub fn declares_macros(&self, namespace: &str) -> bool {
        self.reader_contexts
            .get(namespace)
            .is_some_and(|context| !context.macros.is_empty())
    }

    /// The index into [`crate::compiler::SourceFiles`] for `expr`: for an
    /// expression from a two-file namespace's compile-time `.cljc` half, this
    /// resolves to its extra `.cljc` entry; otherwise `expr.source_index`.
    pub(crate) fn expr_source_index(&self, expr: &Expr) -> usize {
        if expr.compile_half {
            self.compile_half_sources
                .get(expr.source_index)
                .copied()
                .flatten()
                .unwrap_or(expr.source_index)
        } else {
            expr.source_index
        }
    }

    /// The index into [`crate::compiler::SourceFiles`] for `warning`: for a
    /// warning from a two-file namespace's compile-time `.cljc` half, this
    /// resolves to its extra `.cljc` entry; otherwise `warning.source_index`.
    pub fn warning_source_index(&self, warning: &AnalysisWarning) -> usize {
        if warning.compile_half {
            self.compile_half_sources
                .get(warning.source_index)
                .copied()
                .flatten()
                .unwrap_or(warning.source_index)
        } else {
            warning.source_index
        }
    }

    /// Freeze every table, so a clone shares the entries so far instead of
    /// copying them; see [`crate::arena::Arena::freeze`].
    pub fn freeze(&mut self) {
        self.namespaces.freeze();
        self.exprs.freeze();
        self.locals.freeze();
        self.recur_targets.freeze();
        self.globals.freeze();
        self.js_globals.freeze();
        self.strings.freeze();
        self.named_literals.freeze();
    }

    /// Copy every table into one contiguous run of entries, so a lookup is
    /// an array index instead of a walk down the shared chunk trees; see
    /// [`crate::arena::Arena::unfreeze`]. Entries and IDs are unchanged.
    pub fn unfreeze(&mut self) {
        self.namespaces.unfreeze();
        self.exprs.unfreeze();
        self.locals.unfreeze();
        self.recur_targets.unfreeze();
        self.globals.unfreeze();
        self.js_globals.unfreeze();
        self.strings.unfreeze();
        self.named_literals.unfreeze();
    }

    /// [`Program::unfreeze`] on `slots` CPU work slots (`--jobs N`), unfreezing
    /// independent frozen tables and balanced chunks of `exprs` concurrently
    /// via [`crate::scheduler::map`]. With [`crate::scheduler::Slots::ONE`] or
    /// small tables, runs [`Program::unfreeze`] inline with no thread overhead.
    pub fn unfreeze_with_slots(&mut self, slots: crate::scheduler::Slots) {
        const PARALLEL_TOTAL_THRESHOLD: usize = 4_096;
        const PARALLEL_EXPRS_THRESHOLD: usize = 8_192;

        let total_frozen = self.namespaces.frozen()
            + self.exprs.frozen()
            + self.locals.frozen()
            + self.recur_targets.frozen()
            + self.globals.frozen()
            + self.js_globals.frozen()
            + self.strings.frozen()
            + self.named_literals.frozen();
        if slots == crate::scheduler::Slots::ONE || total_frozen < PARALLEL_TOTAL_THRESHOLD {
            self.unfreeze();
            return;
        }

        enum UnfreezeJob<'a> {
            Namespaces(&'a mut crate::arena::Arena<String>),
            Exprs(&'a mut crate::arena::Arena<Expr>),
            ExprBucket {
                len: usize,
                bucket: crate::arena::FrozenBucket<Expr>,
            },
            Locals(&'a mut crate::arena::Arena<LocalBinding>),
            RecurTargets(&'a mut crate::arena::Arena<RecurTarget>),
            Globals(&'a mut crate::arena::Arena<GlobalBinding>),
            JsGlobals(&'a mut crate::arena::Arena<JsGlobal>),
            Strings(&'a mut crate::arena::Arena<Vec<u16>>),
            NamedLiterals(&'a mut crate::arena::Arena<NamedLiteral>),
        }

        let exprs_frozen = self.exprs.frozen();
        let split_exprs = exprs_frozen >= PARALLEL_EXPRS_THRESHOLD;

        let mut jobs: Vec<(u64, UnfreezeJob<'_>)> = Vec::new();
        if split_exprs {
            let parts = slots.get().saturating_mul(2).min(exprs_frozen).max(1);
            let buckets = self.exprs.take_frozen_buckets(parts);
            for (len, bucket) in buckets {
                jobs.push((len as u64, UnfreezeJob::ExprBucket { len, bucket }));
            }
        } else if exprs_frozen > 0 {
            jobs.push((exprs_frozen as u64, UnfreezeJob::Exprs(&mut self.exprs)));
        }
        if self.namespaces.frozen() > 0 {
            jobs.push((
                self.namespaces.frozen() as u64,
                UnfreezeJob::Namespaces(&mut self.namespaces),
            ));
        }
        if self.locals.frozen() > 0 {
            jobs.push((
                self.locals.frozen() as u64,
                UnfreezeJob::Locals(&mut self.locals),
            ));
        }
        if self.recur_targets.frozen() > 0 {
            jobs.push((
                self.recur_targets.frozen() as u64,
                UnfreezeJob::RecurTargets(&mut self.recur_targets),
            ));
        }
        if self.globals.frozen() > 0 {
            jobs.push((
                self.globals.frozen() as u64,
                UnfreezeJob::Globals(&mut self.globals),
            ));
        }
        if self.js_globals.frozen() > 0 {
            jobs.push((
                self.js_globals.frozen() as u64,
                UnfreezeJob::JsGlobals(&mut self.js_globals),
            ));
        }
        if self.strings.frozen() > 0 {
            jobs.push((
                self.strings.frozen() as u64,
                UnfreezeJob::Strings(&mut self.strings),
            ));
        }
        if self.named_literals.frozen() > 0 {
            jobs.push((
                self.named_literals.frozen() as u64,
                UnfreezeJob::NamedLiterals(&mut self.named_literals),
            ));
        }

        let results = crate::scheduler::map(slots, jobs, |job| match job {
            UnfreezeJob::Namespaces(arena) => {
                arena.unfreeze();
                None
            }
            UnfreezeJob::Exprs(arena) => {
                arena.unfreeze();
                None
            }
            UnfreezeJob::ExprBucket { len, bucket } => {
                Some(crate::arena::Arena::unfreeze_bucket(bucket, len))
            }
            UnfreezeJob::Locals(arena) => {
                arena.unfreeze();
                None
            }
            UnfreezeJob::RecurTargets(arena) => {
                arena.unfreeze();
                None
            }
            UnfreezeJob::Globals(arena) => {
                arena.unfreeze();
                None
            }
            UnfreezeJob::JsGlobals(arena) => {
                arena.unfreeze();
                None
            }
            UnfreezeJob::Strings(arena) => {
                arena.unfreeze();
                None
            }
            UnfreezeJob::NamedLiterals(arena) => {
                arena.unfreeze();
                None
            }
        });

        if split_exprs {
            let buckets: Vec<Vec<Expr>> = results.into_iter().flatten().collect();
            self.exprs.finish_unfreeze_buckets(buckets);
        }
    }

    /// Flatten frozen chunk trees into a direct leaf directory without copying
    /// or moving entries; see [`crate::arena::Arena::flatten_leaves`].
    pub fn flatten_leaves(&mut self) {
        self.namespaces.flatten_leaves();
        self.exprs.flatten_leaves();
        self.locals.flatten_leaves();
        self.recur_targets.flatten_leaves();
        self.globals.flatten_leaves();
        self.js_globals.flatten_leaves();
        self.strings.flatten_leaves();
        self.named_literals.flatten_leaves();
    }

    pub(crate) fn shrink_to_fit(&mut self) {
        self.namespaces.shrink_to_fit();
        self.exprs.shrink_to_fit();
        self.locals.shrink_to_fit();
        self.recur_targets.shrink_to_fit();
        self.globals.shrink_to_fit();
        self.js_globals.shrink_to_fit();
        self.strings.shrink_to_fit();
        self.named_literals.shrink_to_fit();
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct LazyTargetId(pub usize);

/// One `light.lazy/loadable` site: what a chunked build loads for it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LazyTarget {
    /// The [`ExprKind::Loadable`] expression.
    pub site: ExprId,
    /// The target namespace, an index into [`Program::lazy_namespaces`].
    pub namespace: usize,
    /// The target Var, or `None` for a namespace target. Its binding is
    /// reserved like an existence probe's until the namespace defines it.
    pub global: Option<GlobalId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AnalysisErrorKind {
    UnresolvedSymbol(String),
    Unsupported(String),
    InvalidForm(&'static str),
    InvalidBinding,
    DuplicateParameter(String),
    NumberOutOfRange(String),
    MacroExpansion(String),
    /// A `light.lazy/loadable` site whose target is not a defined Var of a
    /// loadable namespace other than the site's own.
    LazyTarget(String),
    /// A binding defined in both halves of a two-file namespace.
    DuplicateDefinition(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalysisError {
    pub kind: AnalysisErrorKind,
    pub span: Span,
}

/// Public source diagnostics are separate from fatal analysis errors. Callers
/// retain warnings emitted before a later error by supplying an output vector.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalysisWarning {
    pub kind: &'static str,
    pub message: String,
    pub span: Span,
    pub source_index: usize,
    /// The originating source file path (or buffer name), when known.
    pub file: Option<String>,
    /// One-based `(line, byte_column)` of `span.start` in the originating
    /// source file, when known.
    pub line_column: Option<(usize, usize)>,
    /// True when this warning originated in the compile-time `.cljc` half.
    pub(crate) compile_half: bool,
}

impl AnalysisWarning {
    /// Module builds load bare package requires for their effects. The
    /// compile-time half and plain registry hosts still have no loader.
    pub fn applies_to_module(&self) -> bool {
        self.compile_half || self.kind != "package-require-no-effect"
    }
}

/// Runtime validation for direct source aget/aset calls. Saved functions retain
/// their ordinary runtime behavior, as in upstream macro expansion.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CheckedArrays {
    #[default]
    Off,
    Warn,
    Error,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AnalysisOptions {
    /// CLJS permits undeclared Vars and conflicting function arities with a
    /// warning. Existing strict entry points retain their error contracts.
    pub warning_mode: bool,
    /// Preserve the existing opt-in static array diagnostics.
    pub checked_arrays: bool,
    /// :checked-arrays :warn/:error runtime validation (also enables diagnostics).
    pub array_checks: CheckedArrays,
}

impl fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            AnalysisErrorKind::UnresolvedSymbol(name) => write!(f, "unresolved symbol: {name}"),
            AnalysisErrorKind::Unsupported(what) => write!(f, "unsupported construct: {what}"),
            AnalysisErrorKind::InvalidForm(message) => f.write_str(message),
            AnalysisErrorKind::InvalidBinding => {
                f.write_str("binding must be an unqualified symbol without '.' and cannot be '&'")
            }
            AnalysisErrorKind::DuplicateParameter(name) => write!(f, "duplicate parameter: {name}"),
            AnalysisErrorKind::MacroExpansion(message) => write!(f, "macro expansion: {message}"),
            AnalysisErrorKind::LazyTarget(message) => f.write_str(message),
            AnalysisErrorKind::DuplicateDefinition(message) => f.write_str(message),
            AnalysisErrorKind::NumberOutOfRange(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for AnalysisError {}

// JVM reader data identity precedes JavaScript lowering: integers and doubles
// remain distinct, while vectors/lists compare by contents and maps unordered.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum ReaderDatum {
    Nil,
    Bool(bool),
    Number(u8, String),
    NonreflexiveNumber(usize),
    ReaderLiteral(u8, String),
    Character(u16),
    String(Vec<u16>),
    Named(bool, Option<Vec<u16>>, Vec<u16>),
    Sequential(Vec<ReaderDatum>),
    Map(Vec<(ReaderDatum, ReaderDatum)>),
    Set(Vec<ReaderDatum>),
}

impl ReaderDatum {
    fn reader_hash(&self) -> Option<u32> {
        use crate::reader_literals::{collection_hash, named_hash, number_hash, string_hash};
        Some(match self {
            Self::Nil => 0,
            Self::Bool(value) => {
                if *value {
                    1231
                } else {
                    1237
                }
            }
            Self::Number(category, spelling) => number_hash(*category, spelling)?,
            Self::NonreflexiveNumber(_) => 0x7ff80000,
            Self::Character(value) => u32::from(*value),
            Self::String(units) => string_hash(units),
            Self::Named(keyword, namespace, name) => {
                named_hash(*keyword, namespace.as_deref(), name)
            }
            Self::Sequential(items) => {
                let mut hash = 1u32;
                for item in items {
                    hash = hash.wrapping_mul(31).wrapping_add(item.reader_hash()?);
                }
                collection_hash(hash, items.len())
            }
            Self::Map(items) => {
                let mut hash = 0u32;
                for (key, value) in items {
                    let entry = 31u32
                        .wrapping_add(key.reader_hash()?)
                        .wrapping_mul(31)
                        .wrapping_add(value.reader_hash()?);
                    hash = hash.wrapping_add(collection_hash(entry, 2));
                }
                collection_hash(hash, items.len())
            }
            Self::Set(items) => {
                let mut hash = 0u32;
                for item in items {
                    hash = hash.wrapping_add(item.reader_hash()?);
                }
                collection_hash(hash, items.len())
            }
            Self::ReaderLiteral(0, uuid) => {
                let bits = u128::from_str_radix(&uuid.replace('-', ""), 16).ok()?;
                (bits ^ (bits >> 32) ^ (bits >> 64) ^ (bits >> 96)) as u32
            }
            Self::ReaderLiteral(1, millis) => {
                let bits = millis.parse::<i64>().ok()? as u64;
                (bits ^ (bits >> 32)) as u32
            }
            Self::ReaderLiteral(_, _) => return None,
        })
    }

    fn lowered_constants(self) -> Self {
        match self {
            Self::Character(value) => Self::String(vec![value]),
            Self::Number(category, spelling) => {
                let value = if category == 1 {
                    u64::from_str_radix(&spelling, 16).ok().map(f64::from_bits)
                } else {
                    spelling.parse::<f64>().ok()
                };
                match value {
                    Some(value) => Self::Number(
                        1,
                        format!("{:x}", if value == 0.0 { 0 } else { value.to_bits() }),
                    ),
                    None => Self::Number(category, spelling),
                }
            }
            Self::Sequential(items) => {
                Self::Sequential(items.into_iter().map(Self::lowered_constants).collect())
            }
            Self::Map(items) => {
                let mut items = items
                    .into_iter()
                    .map(|(key, value)| (key.lowered_constants(), value.lowered_constants()))
                    .collect::<Vec<_>>();
                items.sort();
                Self::Map(items)
            }
            Self::Set(items) => {
                let mut items = items
                    .into_iter()
                    .map(Self::lowered_constants)
                    .collect::<Vec<_>>();
                items.sort();
                Self::Set(items)
            }
            other => other,
        }
    }
}

/// A scope holds IDs, while records live for the entire compilation unit.
#[derive(Default)]
struct Environment {
    scopes: Vec<Vec<LocalId>>,
}

/// The host value bound to a local name by a namespace directive.
#[derive(Clone, Debug, Eq, PartialEq)]
#[doc(hidden)]
pub enum JsRefer {
    /// A dotted host path, resolved exactly like `js/path`.
    Global(String),
    /// A JavaScript package in [`PACKAGE_REGISTRY`], or one of its exports.
    Package(String, Option<String>),
}

#[derive(Clone, Debug, PartialEq)]
#[doc(hidden)]
pub struct PackageRequire {
    pub name: String,
    pub side_effect: bool,
}

#[derive(Clone, Default)]
#[doc(hidden)]
pub struct NamespaceResolution {
    pub packages: Vec<PackageRequire>,
    pub refers: Vec<(String, String, String)>,
    /// For a two-file namespace, parallel `(half, span)` origin for each entry
    /// in `refers` so invalid `:refer` errors report the half that wrote it.
    /// Empty for single-file namespaces.
    pub refer_origins: Vec<(SourceHalf, Span)>,
    pub excludes: Vec<String>,
    pub js_refers: Vec<(String, JsRefer)>,
    /// Whether reader conditionals (`#?`, `#?@`) are allowed (`.lcljs` and `.cljc`).
    pub reader_conditionals: bool,
    pub source_name: Option<String>,
    /// True when the namespace's source is a compiler-owned bundled library
    /// (`src/compiler_libraries.rs`) rather than an explicit source root.
    pub bundled: bool,
}

pub(crate) type DiagnosticArities = HashMap<GlobalId, Vec<(usize, bool)>>;

/// The expression warnings of source `source_index` among `program`'s
/// expressions in `ranges` (its own, in ID order), added to `warnings`.
/// `arities`, the earlier sources' declared arities, is first extended with
/// those `declarations` declare; `checked` holds the source's checked array
/// accesses. `prior_warnings` and `dedup_from` bound the slices of `warnings`
/// that may already hold `invalid-array-access` diagnostics for `source_index`
/// (`warnings[..prior_warnings]` and `warnings[dedup_from..]`), avoiding scans
/// of unrelated namespaces' warnings.
#[allow(clippy::too_many_arguments)]
fn expression_warnings(
    program: &Program,
    ranges: &[std::ops::Range<usize>],
    declarations: &[std::ops::Range<usize>],
    source_index: usize,
    checked: &std::collections::HashSet<ExprId>,
    arities: &mut DiagnosticArities,
    warnings: &mut Vec<AnalysisWarning>,
    prior_warnings: usize,
    dedup_from: usize,
) {
    let mut locals = HashMap::new();
    let record =
        |locals: &mut HashMap<LocalId, u8>, local: LocalId, kind: u8| match locals.entry(local) {
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(kind);
                true
            }
            std::collections::hash_map::Entry::Occupied(mut slot) => {
                let next = *slot.get() | kind;
                if next != *slot.get() {
                    *slot.get_mut() = next;
                    true
                } else {
                    false
                }
            }
        };
    // Each local's type is a finite union. Iterate recurrence edges until
    // no union changes; unknown operands remain unknown, never guessed.
    for _ in 0..=program.locals.len() * 8 {
        let mut changed = false;
        for expr in ranges
            .iter()
            .flat_map(|range| program.exprs.range(range.clone()))
        {
            match &expr.kind {
                ExprKind::Let { bindings, .. } | ExprKind::Loop { bindings, .. } => {
                    for &(local, init) in bindings {
                        let kind = diagnostic_type(program, init, &locals, 0);
                        changed |= record(&mut locals, local, kind);
                    }
                }
                ExprKind::Recur { target, args } => {
                    for (&local, &arg) in program.recur_targets[target.0].params.iter().zip(args) {
                        let kind = diagnostic_type(program, arg, &locals, 0);
                        changed |= record(&mut locals, local, kind);
                    }
                }
                _ => {}
            }
        }
        if !changed {
            break;
        }
    }
    // The namespace loader retains its earlier declaration index. Extend
    // it with this source's finalized expressions, preserving the union of
    // overloads and redefinitions without rescanning the entire program.
    for range in declarations {
        extend_arities(program, range.clone(), arities);
    }
    // Assignment targets are children in the same analyzed unit or namespace,
    // not separate array reads. Scan only `ranges` so checked-array diagnostics
    // stay linear in this source's expressions rather than the whole program's.
    let assignment_targets: std::collections::HashSet<ExprId> = if checked.is_empty() {
        std::collections::HashSet::new()
    } else {
        ranges
            .iter()
            .flat_map(|range| {
                #[cfg(test)]
                EXPRESSION_WARNING_SCANS.with(|scans| scans.set(scans.get() + range.len()));
                program.exprs.range(range.clone())
            })
            .filter_map(|expr| match expr.kind {
                ExprKind::SetGlobal { target, .. } => Some(target),
                _ => None,
            })
            .collect()
    };
    let mut seen_array_warnings: Option<std::collections::HashSet<(bool, usize, usize, String)>> =
        None;
    for (expr_index, expr) in ranges
        .iter()
        .flat_map(|range| (range.start..).zip(program.exprs.range(range.clone())))
    {
        if expr.source_index != source_index {
            continue;
        }
        let mut warning = None;
        let mut arithmetic = Vec::new();
        if let ExprKind::Call { callee, args } = &expr.kind {
            match program.exprs[callee.0].kind {
                ExprKind::CoreFn(core)
                    if matches!(
                        core,
                        CoreFnId::Add | CoreFnId::Subtract | CoreFnId::Multiply | CoreFnId::Divide
                    ) =>
                {
                    let mut types = args
                        .iter()
                        .map(|&arg| diagnostic_type(program, arg, &locals, 0))
                        .collect::<Vec<_>>();
                    if core == CoreFnId::Divide && args.len() == 1 {
                        types.insert(0, DIAGNOSTIC_NUMBER);
                    }
                    let operands = if types.len() <= 2 {
                        vec![types]
                    } else {
                        std::iter::once(types[..2].to_vec())
                            .chain(types[2..].iter().map(|&kind| vec![DIAGNOSTIC_NUMBER, kind]))
                            .collect()
                    };
                    for types in operands {
                        if types.iter().any(|kind| {
                            kind & (DIAGNOSTIC_ANY | DIAGNOSTIC_NUMBER | DIAGNOSTIC_NIL) == 0
                                && *kind != 0
                        }) {
                            let operator = match core {
                                CoreFnId::Add => "+",
                                CoreFnId::Subtract => "-",
                                CoreFnId::Multiply => "*",
                                _ => "/",
                            };
                            arithmetic.push(("invalid-arithmetic", format!("cljs.core/{operator}, all arguments must be numbers, got [{}] instead", types.into_iter().map(diagnostic_type_name).collect::<Vec<_>>().join(" "))));
                        }
                    }
                }
                ExprKind::Global(global) => {
                    let arities = arities.get(&global).map(Vec::as_slice).unwrap_or(&[]);
                    if !arities.is_empty()
                        && !arities.iter().any(|&(fixed, variadic)| {
                            args.len() == fixed || (variadic && args.len() >= fixed)
                        })
                    {
                        let binding = &program.globals[global.0];
                        warning = Some((
                            "fn-arity",
                            format!(
                                "Wrong number of args ({}) passed to {}/{}",
                                args.len(),
                                binding.namespace,
                                binding.name
                            ),
                        ));
                    }
                }
                _ => {}
            }
        }
        if checked.contains(&ExprId(expr_index)) {
            let indexed = match &expr.kind {
                ExprKind::JsIndex { receiver, indices } => {
                    Some((*receiver, indices.as_slice(), None))
                }
                ExprKind::SetGlobal { target, value } => match &program.exprs[target.0].kind {
                    ExprKind::JsIndex { receiver, indices } => {
                        Some((*receiver, indices.as_slice(), Some(*value)))
                    }
                    _ => None,
                },
                ExprKind::Call { callee, args } => match program.exprs[callee.0].kind {
                    ExprKind::CoreFn(CoreFnId::CheckedAGet | CoreFnId::CheckedAGetStrict) => {
                        Some((args[0], &args[1..], None))
                    }
                    ExprKind::CoreFn(CoreFnId::CheckedASet | CoreFnId::CheckedASetStrict) => {
                        Some((args[0], &args[1..args.len() - 1], args.last().copied()))
                    }
                    _ => None,
                },
                _ => None,
            };
            if let Some((receiver, indices, value)) = indexed {
                // The assignment target is a child, not a separate aget.
                let assignment_target =
                    value.is_none() && assignment_targets.contains(&ExprId(expr_index));
                if !assignment_target {
                    let mut types = vec![diagnostic_type(program, receiver, &locals, 0)];
                    types.extend(
                        indices
                            .iter()
                            .map(|&id| diagnostic_type(program, id, &locals, 0)),
                    );
                    if (types[0] & (DIAGNOSTIC_ARRAY | DIAGNOSTIC_ANY) == 0)
                        || types[1..]
                            .iter()
                            .any(|t| t & (DIAGNOSTIC_NUMBER | DIAGNOSTIC_ANY) == 0)
                    {
                        let operator = if value.is_some() { "aset" } else { "aget" };
                        if let Some(value) = value {
                            types.push(diagnostic_type(program, value, &locals, 0));
                        }
                        let required = if value.is_some() {
                            "an array, followed by numeric indices, followed by a value"
                        } else {
                            "an array followed by numeric indices"
                        };
                        let alternative = if value.is_some() {
                            "set"
                        } else if indices.len() > 1 {
                            "getValueByKeys"
                        } else {
                            "get"
                        };
                        warning = Some((
                            "invalid-array-access",
                            format!(
                                "cljs.core/{operator}, arguments must be {required}, got [{}] instead (consider goog.object/{alternative} for object access)",
                                types
                                    .into_iter()
                                    .map(diagnostic_type_name)
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            ),
                        ));
                    }
                }
            }
        }
        for (kind, message) in arithmetic.into_iter().chain(warning) {
            // Some intrinsic lowering shares an indexed child node. Emit
            // each source diagnostic once, retaining separate occurrences.
            let emit = if kind != "invalid-array-access" {
                true
            } else {
                let seen = seen_array_warnings.get_or_insert_with(|| {
                    let start = dedup_from.min(warnings.len());
                    let prior = prior_warnings.min(start);
                    let mut set = std::collections::HashSet::new();
                    for slice in [&warnings[..prior], &warnings[start..]] {
                        #[cfg(test)]
                        EXPRESSION_WARNING_SCANS.with(|scans| scans.set(scans.get() + slice.len()));
                        for w in slice {
                            if w.kind == "invalid-array-access" && w.source_index == source_index {
                                set.insert((
                                    w.compile_half,
                                    w.span.start,
                                    w.span.end,
                                    w.message.clone(),
                                ));
                            }
                        }
                    }
                    set
                });
                #[cfg(test)]
                EXPRESSION_WARNING_SCANS.with(|scans| scans.set(scans.get() + 1));
                seen.insert((
                    expr.compile_half,
                    expr.span.start,
                    expr.span.end,
                    message.clone(),
                ))
            };
            if emit {
                warnings.push(AnalysisWarning {
                    kind,
                    message,
                    span: expr.span.clone(),
                    source_index: expr.source_index,
                    file: None,
                    line_column: None,
                    compile_half: expr.compile_half,
                });
            }
        }
    }
}

/// Order the compilation's warnings by source, half (compile-time before
/// runtime), and offset, stably, as each namespace's expression warnings are
/// added.
fn sort_warnings(warnings: &mut [AnalysisWarning]) {
    if warnings.len() <= 1 {
        return;
    }
    #[cfg(test)]
    WARNING_SORT_ITEMS.with(|items| items.set(items.get() + warnings.len()));
    warnings.sort_by_key(|warning| {
        (
            warning.source_index,
            !warning.compile_half,
            warning.span.start,
        )
    });
}

/// The arities the definitions among `program`'s expressions from `from` on
/// declare, added to `arities`: what an analysis of a form against `program`
/// would find there.
pub(crate) fn extend_declared_arities(
    program: &Program,
    from: usize,
    arities: &mut DiagnosticArities,
) {
    extend_arities(program, from..program.exprs.len(), arities);
}

/// Replace/update `arities` for every definition in `program.exprs[from..]`,
/// used by interactive sessions where `retained` drops definition bodies and
/// deferred top-level definitions wrap their initializer in a 1-element `Do`.
pub(crate) fn update_declared_arities(
    program: &Program,
    from: usize,
    arities: &mut DiagnosticArities,
) {
    for definition in program.exprs.range(from..program.exprs.len()) {
        match &definition.kind {
            ExprKind::DefType { layout, .. } => {
                if let Some(global) = layout.constructor {
                    arities.insert(global, vec![(layout.fields.len(), false)]);
                }
            }
            ExprKind::Def { global, init, .. } => {
                arities.remove(global);
                if let Some(mut init) = *init {
                    loop {
                        match &program.exprs[init.0].kind {
                            ExprKind::WithMeta { value, .. } => init = *value,
                            ExprKind::Do(items) if items.len() == 1 => init = items[0],
                            _ => break,
                        }
                    }
                    if let ExprKind::Fn { methods, .. } = &program.exprs[init.0].kind {
                        arities.insert(
                            *global,
                            methods
                                .iter()
                                .map(|m| (m.params.len(), m.rest.is_some()))
                                .collect(),
                        );
                    }
                }
            }
            _ => {}
        }
    }
}

/// Add the arities the definitions among `program.exprs[from..]` declare:
/// each `fn` a `def` binds, and each type constructor's field count.
fn extend_arities(
    program: &Program,
    range: std::ops::Range<usize>,
    arities: &mut DiagnosticArities,
) {
    for definition in program.exprs.range(range) {
        match &definition.kind {
            ExprKind::DefType { layout, .. } => {
                if let Some(global) = layout.constructor {
                    arities
                        .entry(global)
                        .or_default()
                        .push((layout.fields.len(), false));
                }
            }
            ExprKind::Def {
                global,
                init: Some(init),
                ..
            } => {
                let mut init = *init;
                while let ExprKind::WithMeta { value, .. } = program.exprs[init.0].kind {
                    init = value;
                }
                if let ExprKind::Fn { methods, .. } = &program.exprs[init.0].kind {
                    arities
                        .entry(*global)
                        .or_default()
                        .extend(methods.iter().map(|m| (m.params.len(), m.rest.is_some())));
                }
            }
            _ => {}
        }
    }
}

/// How the check of macro-free units takes a symbol
/// ([`Analyzer::macro_free_form`]).
enum SymbolUse {
    /// It resolves without an engine or an observation.
    Free,
    Ineligible,
    /// As an operator, a call of this core macro, which expands natively
    /// unless the call is one [`crate::native_core_macros`] declines.
    NativeCore(String),
}

/// A definition whose analysis waits for the end of its source's top-level
/// forms, or in warning mode of its own form (see [`Analyzer::drain_deferred`]).
struct DeferredUnit {
    /// The expression the unit's analysis replaces.
    placeholder: ExprId,
    unit: usize,
    /// What the unit's snapshot shares with this program.
    shared: crate::program_fragment::SharedPrefix,
    /// In warning mode, where the unit's warnings go in the source's list: its
    /// length when the top-level form that registered the unit ended. They
    /// come out in the order a drain after every form gave, as upstream
    /// reports them form by form. `None` appends them when drained.
    warnings_at: Option<usize>,
    /// Whether its analysis may enter a compile-time engine: all but a
    /// unit found macro-free ([`Analyzer::macro_free_form`]), judged at
    /// every `--jobs` value so that the coordinator's engine starts at the
    /// same point at every one ([`Analyzer::dispatch_deferred`]).
    may_enter_engine: bool,
    /// Whether this unit was dispatched as macro-free (`macro_free_form` /
    /// `macro_free_bundle` with `unit_slots > 1`): cannot record observations
    /// or define globals, so observation/key settling skips waiting for it.
    macro_free: bool,
    /// Which half of a namespace this deferred unit came from.
    half: SourceHalf,
}

#[cfg(test)]
thread_local! {
    /// How many expressions [`RecordLayouts::extend`] scanned on this
    /// thread, for regressions that a form's analysis scans only what is new.
    pub(crate) static RECORD_LAYOUT_SCANS: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
    /// How many expressions/warnings [`expression_warnings`] scanned on this
    /// thread for checked-array targets and duplicate detection.
    pub(crate) static EXPRESSION_WARNING_SCANS: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
    /// Total warning slice elements passed to [`sort_warnings`] on this thread.
    pub(crate) static WARNING_SORT_ITEMS: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

/// The field count of each record type, from the first [`ExprKind::DefType`]
/// declaring it among a program's first `scanned` expressions, extended over
/// the later ones when a lookup misses and before each top-level form, when
/// the earlier forms' expressions are final. A namespace's analysis keeps it
/// for the next (as [`NamespaceAnalysis`]'s program only grows), a deferred
/// unit's snapshot carries the one its analysis starts from, and an
/// interactive session keeps its retained program's for each form's analysis
/// ([`InteractiveIndexes::record_layouts`]), so that neither a record
/// constructor call nor a top-level form searches every expression the
/// program holds.
#[derive(Clone, Debug, Default)]
pub(crate) struct RecordLayouts {
    scanned: usize,
    fields: crate::layered::Layered<GlobalId, usize>,
}

impl RecordLayouts {
    fn fields(&mut self, exprs: &crate::arena::Arena<Expr>, global: GlobalId) -> Option<usize> {
        // An entry is from the first declaration, which later ones do not
        // replace.
        if let Some(&fields) = self.fields.get(&global) {
            return Some(fields);
        }
        self.extend(exprs);
        self.fields.get(&global).copied()
    }

    pub(crate) fn remove(&mut self, global: GlobalId) -> Option<usize> {
        self.fields.remove(&global)
    }

    pub(crate) fn insert(&mut self, global: GlobalId, fields: usize) {
        self.fields.insert(global, fields);
    }

    pub(crate) fn extend(&mut self, exprs: &crate::arena::Arena<Expr>) {
        if exprs.len() < self.scanned {
            *self = Self::default();
        }
        #[cfg(test)]
        RECORD_LAYOUT_SCANS.with(|scans| scans.set(scans.get() + exprs.len() - self.scanned));
        for expr in exprs.range(self.scanned..exprs.len()) {
            if let ExprKind::DefType { global, layout, .. } = &expr.kind
                && !self.fields.contains_key(global)
            {
                self.fields.insert(*global, layout.fields.len());
            }
        }
        self.scanned = exprs.len();
    }
}

/// A deferred unit analyzed by a drain, whose fragment [`merge_unit`]
/// appends.
struct DrainedUnit {
    placeholder: ExprId,
    unit: usize,
    program: std::sync::Arc<Program>,
    shared: crate::program_fragment::SharedPrefix,
}

/// Give `program` the globals a drained unit's analysis added before its
/// fragment merges, as appending it where it drained did, so that the next
/// namespace resolves them: a new one as the unit has it but without its
/// metadata, which the merge adds, and to an existing one of the same name
/// the flags the unit declared it with. The merge then finds them by name.
/// `withheld` keeps the flags each global it changes had before, the first
/// time it changes it, and a reservation's for a new one.
fn publish_globals(
    program: &mut Program,
    globals: &mut crate::name_index::NameIndex,
    fragment: &Program,
    shared: &crate::program_fragment::SharedPrefix,
    mut withheld: Option<&mut HashMap<GlobalId, GlobalFlags>>,
) {
    for global in fragment
        .globals
        .range(shared.globals()..fragment.globals.len())
    {
        let key = (global.namespace.clone(), global.name.clone());
        match globals.get(&key) {
            Some(&id) => {
                if global.declared {
                    let existing = &mut program.globals[id.0];
                    if let Some(withheld) = withheld.as_deref_mut() {
                        withheld
                            .entry(id)
                            .or_insert_with(|| GlobalFlags::of(existing));
                    }
                    existing.declared = true;
                    existing.unbound = false;
                    existing.type_descriptor = global.type_descriptor;
                    existing.constant = global.constant;
                    existing.define = global.define;
                    existing.boolean_tag = global.boolean_tag;
                }
            }
            None => {
                let id = GlobalId(program.globals.len());
                let mut binding = global.clone();
                binding.metadata = None;
                program.globals.push(binding);
                globals.insert(key, id);
                if let Some(withheld) = withheld.as_deref_mut() {
                    withheld.insert(id, GlobalFlags::default());
                }
            }
        }
    }
}

/// The flags of a global that publishing a unit's globals sets
/// ([`publish_globals`]); a reservation's are all false.
#[derive(Clone, Copy, Debug, Default)]
struct GlobalFlags {
    declared: bool,
    unbound: bool,
    type_descriptor: bool,
    constant: bool,
    define: bool,
    boolean_tag: bool,
}

impl GlobalFlags {
    fn of(binding: &GlobalBinding) -> Self {
        Self {
            declared: binding.declared,
            unbound: binding.unbound,
            type_descriptor: binding.type_descriptor,
            constant: binding.constant,
            define: binding.define,
            boolean_tag: binding.boolean_tag,
        }
    }

    fn restore(self, binding: &mut GlobalBinding) {
        binding.declared = self.declared;
        binding.unbound = self.unbound;
        binding.type_descriptor = self.type_descriptor;
        binding.constant = self.constant;
        binding.define = self.define;
        binding.boolean_tag = self.boolean_tag;
    }
}

/// Append drained unit `drained` of source `source_index` to `program` and
/// index the globals it adds; `release` gives its analysis back to the
/// catalog after. The unit was analyzed from a snapshot of `program`, a
/// prefix of it, so only what it added is appended. Its snapshot-time view
/// of the shared globals must not roll back a later declaration's live
/// metadata or flags, so those stay as they are; of its reader contexts,
/// only `own_namespace`'s is taken when it is given, the one a unit's
/// analysis writes, since the others may predate later refreshes.
fn merge_unit(
    program: &mut Program,
    globals: &mut crate::name_index::NameIndex,
    session: &crate::compilation_session::CompilationSession,
    drained: DrainedUnit,
    source_index: usize,
    own_namespace: Option<&str>,
    release: bool,
) -> ExprId {
    use crate::compile_trace::{Stage, enter};
    let DrainedUnit {
        placeholder,
        unit,
        program: fragment,
        shared,
    } = drained;
    // The append indexes the globals it adds as it adds them.
    let traced = enter(Stage::Append, source_index, None);
    let root = crate::program_fragment::append(
        program,
        &fragment,
        &shared,
        false,
        own_namespace,
        Some(globals),
    );
    drop(traced);
    session.merged_ir(unit);
    if release {
        let _traced = enter(Stage::Release, source_index, None);
        session.release_application_ir(unit);
    }
    let _traced = enter(Stage::Index, source_index, None);
    if session.capturing() {
        let added = fragment
            .globals
            .range(shared.globals()..fragment.globals.len())
            .filter_map(|global| {
                globals
                    .get(&(global.namespace.clone(), global.name.clone()))
                    .map(|id| id.0)
            })
            .collect();
        session.capture_added_globals(unit, added);
    }
    program.exprs[placeholder.0].kind = ExprKind::Do(vec![root]);
    root
}

struct Analyzer<'a> {
    source: &'a str,
    syntax: Cow<'a, SyntaxTree>,
    generated: Vec<Option<Form>>,
    discards: Vec<NodeId>,
    next_discard: usize,
    spellings: Vec<Option<String>>,
    numbers: Vec<Option<Option<f64>>>,
    local_kinds: HashMap<LocalId, (&'static str, Option<usize>)>,
    type_fields: Option<Vec<(String, bool)>>,
    raw_type: bool,
    macro_host: &'a mut MacroHost,
    engine: Option<&'a dyn crate::evaluator::MacroEvaluator>,
    /// Deferred units in registration order, drained when the source's
    /// top-level forms are analyzed.
    deferred: Vec<DeferredUnit>,
    /// For a namespace of a [`NamespaceAnalysis`], the units its drains
    /// analyzed, which merge into the program after the next namespace's
    /// top-level pass; `None` appends each where it drains.
    drained: Option<Vec<DrainedUnit>>,
    /// In warning mode, the globals that drains after a form published for
    /// the namespace's own later forms ([`Analyzer::body`]), with the flags
    /// each had before, a new one's a reservation's; the top-level pass
    /// declaring one again (a definition, `declare` or a type's factory)
    /// takes it out. At the end of the pass the rest get those flags back,
    /// so that later namespaces see them from the namespace's drain point
    /// on ([`Analyzer::withhold_published`]).
    withheld: HashMap<GlobalId, GlobalFlags>,
    /// The units the namespace's dispatch kept for its drain point, in unit
    /// order, and those of them it gave the pool
    /// ([`Analyzer::dispatch_deferred`]).
    dispatched: Option<(Vec<DeferredUnit>, Vec<usize>)>,
    macro_depth: usize,
    analysis_depth: usize,
    macro_source: Option<Source>,
    program: Program,
    env: Environment,
    recur_target: Option<RecurTargetId>,
    globals: crate::name_index::NameIndex,
    namespace: &'a str,
    aliases: &'a [(String, String)],
    requires: &'a [String],
    source_index: usize,
    resolution: NamespaceResolution,
    options: AnalysisOptions,
    unchecked_arrays: bool,
    checked_array_exprs: std::collections::HashSet<ExprId>,
    warnings: &'a mut Vec<AnalysisWarning>,
    resolving_var: bool,
    definition_name: Option<String>,
    top_level: bool,
    /// Whether the innermost function being analyzed is `^:async`, where
    /// `await` may appear (upstream's `:async` environment flag). Every
    /// other function, including `delay`, `lazy-seq` and type methods,
    /// clears it.
    asynchronous: bool,
    /// The first expression this analyzer added: the ones before it are the
    /// shared program it started from, which its own diagnostics skip.
    first_expr: usize,
    /// Whether this analyzer is a deferred unit, whose diagnostics consult
    /// only its own declarations.
    deferred_unit: bool,
    /// Whether the namespace has defined a macro of its own, after which a
    /// warning-mode analysis no longer drains deferred units form by form
    /// ([`Analyzer::drain_deferred`]).
    defines_macros: bool,
    /// Whether the forms register their definitions ahead of their turn
    /// (`InteractiveCompiler::define_ahead`): their units stay registered,
    /// analyzed only if a macro calls them, and are never drained.
    registers_ahead: bool,
    /// In warning mode, the field count of each record this namespace
    /// declared in a deferred unit, for constructor arity warnings before
    /// the unit drains.
    record_fields: HashMap<GlobalId, usize>,
    /// The field count of each record type the program declares, for the
    /// same warnings: what the program's first declaration of it says.
    record_layouts: RecordLayouts,
    /// The reader's view of the namespace for compiler forms, once built.
    reader_view: Option<ReaderView>,
    /// How many of the shared globals seen so far are this namespace's own:
    /// the count up to a position, for macro environments.
    namespace_globals: (usize, crate::arena::Arena<GlobalId>),
    /// In an interactive session, the namespaces its forms address as if
    /// this namespace required them.
    session_namespaces: SessionNamespaces,
    /// What the last macro environment built names for the session, recorded
    /// once an expansion has used it.
    pending_reader_registration: Option<crate::macro_host::ReaderRegistration>,
    /// The CPU work slots its namespace's macro-free units may be analyzed
    /// on (`--jobs N`, [`crate::compilation_session::with_unit_pool`]).
    unit_slots: crate::scheduler::Slots,
    /// Present only while analyzing a two-file namespace (`.cljc` compile-time
    /// half plus `.lcljs`/`.cljs` runtime half). `None` for single-file
    /// namespaces so they pay zero allocation and zero checks.
    two_file: Option<TwoFileState>,
}

/// The reader's view of an analyzer's namespace, kept between forms and
/// extended with the declarations made since it was built.
struct ReaderView {
    view: crate::compiler_reader::NamespaceView,
    /// The globals whose namespace-local refers are already installed.
    globals: usize,
    /// A hash of the inputs a view is rebuilt for rather than extended with:
    /// the aliases, refers, excludes and macro count.
    inputs: u64,
}

fn compiler_syntax<'a>(source: &str, syntax: &'a SyntaxTree) -> (Cow<'a, SyntaxTree>, Vec<NodeId>) {
    if !source.contains("#_")
        || !crate::Tokenizer::new(source).any(|token| token.kind == crate::TokenKind::Discard)
    {
        return (Cow::Borrowed(syntax), Vec::new());
    }
    // Only original source is parsed; semantic/native values are never reparsed.
    let mut parser = crate::Parser::new(source).retaining_discards();
    let mut roots = Vec::new();
    while let Some(root) = parser.read_form().expect("already validated source") {
        roots.push(root);
    }
    let mut discards = parser.discarded().to_vec();
    discards.sort_by_key(|id| parser.nodes()[id.0].span.start);
    let mut nodes = parser.into_nodes();
    // Namespace preparation may have replaced top-level require forms with nil.
    // Retaining discarded forms must preserve those prepared operations.
    let prepared_nil_spans = syntax
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Nil))
        .map(|node| node.span.clone())
        .collect::<std::collections::HashSet<_>>();
    for node in &mut nodes {
        if prepared_nil_spans.contains(&node.span) {
            node.kind = NodeKind::Nil;
        }
    }
    (Cow::Owned(SyntaxTree { nodes, roots }), discards)
}

pub(crate) fn empty_program() -> Program {
    Program {
        namespaces: Default::default(),
        reader_contexts: Default::default(),
        namespace_entries: Default::default(),
        compilation_uses: Vec::new(),
        exprs: Default::default(),
        locals: Default::default(),
        recur_targets: Default::default(),
        protocols: Default::default(),
        record_constructors: Default::default(),
        field_bindings: Default::default(),
        type_methods: Default::default(),
        macro_functions: Default::default(),
        globals: Default::default(),
        js_globals: Default::default(),
        strings: Default::default(),
        named_literals: Default::default(),
        lazy_targets: Default::default(),
        lazy_namespaces: Default::default(),
        packages: Default::default(),
        namespace_requires: Default::default(),
        module: None,
        namespace_lazy_only: Default::default(),
        compile_half_sources: Vec::new(),
        root: ExprId(0),
    }
}

/// Analyze a parser-produced tree against its exact original source buffer.
/// Standalone input has namespace `cljs.user`; filesystem loading is explicit.
pub fn analyze(source: &str, syntax: &SyntaxTree) -> Result<Program, AnalysisError> {
    analyze_with_macros(source, syntax, &mut MacroHost::new())
}

/// Analyze with an explicitly supplied macro host and import configuration.
pub fn analyze_with_macros(
    source: &str,
    syntax: &SyntaxTree,
    macro_host: &mut MacroHost,
) -> Result<Program, AnalysisError> {
    analyze_with_macro_warnings(
        source,
        syntax,
        macro_host,
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
}

pub fn analyze_with_warnings(
    source: &str,
    syntax: &SyntaxTree,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<Program, AnalysisError> {
    analyze_with_macro_warnings(source, syntax, &mut MacroHost::new(), options, warnings)
}

/// Analyze a named source buffer, retaining its identity in definition metadata.
pub fn analyze_named_with_warnings(
    name: &str,
    source: &str,
    syntax: &SyntaxTree,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<Program, AnalysisError> {
    analyze_named_with_macro_warnings(
        name,
        source,
        syntax,
        &mut MacroHost::new(),
        options,
        warnings,
    )
}

fn locate_single_source_warnings(
    file: Option<&str>,
    source: &str,
    warnings: &mut [AnalysisWarning],
) {
    if warnings.is_empty() {
        return;
    }
    let lines = crate::LineIndex::new(source);
    for warning in warnings {
        if let Some(file) = file {
            warning.file = Some(file.to_owned());
        }
        warning.line_column = lines.line_column(warning.span.start);
    }
}

/// [`analyze_named_with_warnings`] with an explicitly supplied macro host, whose
/// settings (such as [`MacroHost::set_assertions`]) apply to the analysis.
pub fn analyze_named_with_macro_warnings(
    name: &str,
    source: &str,
    syntax: &SyntaxTree,
    macro_host: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<Program, AnalysisError> {
    macro_host.begin_compilation();
    let warnings_start = warnings.len();
    let result = analyze_input(
        source,
        syntax,
        macro_host,
        options,
        warnings,
        AnalysisInputState {
            definition_view: Some(NamespaceAnalysisView {
                namespace: "cljs.user",
                aliases: &[],
                requires: &[],
                resolution: NamespaceResolution {
                    source_name: Some(name.to_owned()),
                    ..Default::default()
                },
            }),
            ..Default::default()
        },
    );
    locate_single_source_warnings(Some(name), source, &mut warnings[warnings_start..]);
    result
}

pub fn analyze_with_macro_warnings(
    source: &str,
    syntax: &SyntaxTree,
    macro_host: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
) -> Result<Program, AnalysisError> {
    let warnings_start = warnings.len();
    let result = analyze_input(
        source,
        syntax,
        macro_host,
        options,
        warnings,
        AnalysisInputState::default(),
    );
    locate_single_source_warnings(None, source, &mut warnings[warnings_start..]);
    result
}

/// Start a standalone compilation from an immutable compiler form. Generated
/// spellings and literal payloads enter the analyzer directly, without a reader.
pub fn analyze_compiler_form(form: &Form) -> Result<Program, AnalysisError> {
    let source = form.span().source().clone();
    let syntax = SyntaxTree {
        nodes: vec![],
        roots: vec![],
    };
    analyze_input(
        source.text(),
        &syntax,
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
        AnalysisInputState {
            owned_forms: std::slice::from_ref(form),
            ..Default::default()
        },
    )
}

pub(crate) fn analyze_deferred_form(
    form: &Form,
    host: &mut MacroHost,
    snapshot: &crate::compilation_session::DefinitionSnapshot,
    engine: Option<&dyn crate::evaluator::MacroEvaluator>,
) -> Result<(Program, Vec<AnalysisWarning>), AnalysisError> {
    let mut warnings = vec![];
    // A unit's names depend only on where it was registered, not on when
    // it is analyzed, what was analyzed before it or on which thread.
    let _names = snapshot.names.clone().map(crate::generated_names::enter);
    let evaluator = host.engine.bootstrap.as_ref().map(|b| b.evaluator.clone());
    let engine = engine.or_else(|| {
        evaluator
            .as_ref()
            .map(|e| e.as_ref() as &dyn crate::evaluator::MacroEvaluator)
    });
    let program = analyze_input(
        form.span().source().text(),
        &SyntaxTree {
            nodes: vec![],
            roots: vec![],
        },
        host,
        snapshot.options,
        &mut warnings,
        AnalysisInputState {
            owned_forms: std::slice::from_ref(form),
            definition_view: Some(NamespaceAnalysisView {
                namespace: &snapshot.namespace,
                aliases: &snapshot.aliases,
                requires: &snapshot.requires,
                resolution: snapshot.resolution.clone(),
            }),
            snapshot: Some(snapshot),
            engine,
            previous: None,
            indexes: None,
            ahead: false,
            two_file: None,
        },
    )?;
    Ok((program, warnings))
}

pub(crate) struct NamespaceAnalysisView<'a> {
    pub namespace: &'a str,
    pub aliases: &'a [(String, String)],
    pub requires: &'a [String],
    pub resolution: NamespaceResolution,
}

/// The namespaces an interactive session has entered or defined in, which its
/// forms address as if their namespace required them: the first `len` of an
/// index that only grows, so that a copy taken for a deferred unit keeps its
/// definition-time view without copying the names.
#[derive(Clone, Debug, Default)]
pub(crate) struct SessionNamespaces {
    index: std::sync::Arc<std::sync::RwLock<HashMap<String, usize>>>,
    len: usize,
}

impl SessionNamespaces {
    pub(crate) fn contains(&self, namespace: &str) -> bool {
        self.index
            .read()
            .expect("session namespaces")
            .get(namespace)
            .is_some_and(|&position| position < self.len)
    }
    /// Add `namespace`, which copies taken before do not see.
    pub(crate) fn insert(&mut self, namespace: &str) {
        let mut index = self.index.write().expect("session namespaces");
        if !index.contains_key(namespace) {
            let position = index.len();
            index.insert(namespace.to_owned(), position);
        }
        self.len = index.len();
    }
}

/// What an interactive session keeps beside its retained program and hands
/// each form's analysis, so that no analysis rebuilds them from the whole
/// program: its global names, the globals of the form's namespace in ID
/// order, and its namespaces.
pub(crate) struct InteractiveIndexes<'a> {
    pub names: &'a crate::name_index::NameIndex,
    pub namespace_globals: &'a crate::arena::Arena<GlobalId>,
    pub namespaces: &'a SessionNamespaces,
    /// The arities the retained program's definitions declare.
    pub arities: &'a DiagnosticArities,
    /// The retained program's record layouts, over all its expressions.
    pub record_layouts: &'a RecordLayouts,
    /// The retained program's namespaces, by name, with their positions.
    pub namespace_positions: &'a HashMap<String, usize>,
}

#[derive(Default)]
struct AnalysisInputState<'a> {
    /// The forms analyzed as the top-level forms of the source, already read.
    owned_forms: &'a [Form],
    definition_view: Option<NamespaceAnalysisView<'a>>,
    snapshot: Option<&'a crate::compilation_session::DefinitionSnapshot>,
    engine: Option<&'a dyn crate::evaluator::MacroEvaluator>,
    previous: Option<&'a Program>,
    indexes: Option<InteractiveIndexes<'a>>,
    /// Whether the forms register their definitions ahead of their turn
    /// (`Analyzer::registers_ahead`).
    ahead: bool,
    /// Two-file compile/runtime state carried across forms of one namespace in
    /// interactive/script sessions.
    two_file: Option<&'a mut Option<TwoFileState>>,
}

fn analyze_input(
    source: &str,
    syntax: &SyntaxTree,
    macro_host: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    state: AnalysisInputState<'_>,
) -> Result<Program, AnalysisError> {
    let AnalysisInputState {
        owned_forms,
        definition_view,
        snapshot,
        engine,
        previous,
        indexes,
        ahead,
        mut two_file,
    } = state;
    if definition_view.is_none() && previous.is_none() {
        macro_host.begin_compilation();
    }
    let (syntax, discards) = if !owned_forms.is_empty() {
        // A deferred semantic form has already selected branches and validated
        // source discards. Re-reading the whole source would restore inactive
        // CLJC forms and replay unrelated reader work inside this unit.
        (Cow::Borrowed(syntax), Vec::new())
    } else {
        compiler_syntax(source, syntax)
    };
    let mut roots = syntax.roots.clone();
    let NamespaceAnalysisView {
        namespace,
        aliases,
        requires,
        resolution,
    } = definition_view.unwrap_or(NamespaceAnalysisView {
        namespace: "cljs.user",
        aliases: &[],
        requires: &[],
        resolution: NamespaceResolution::default(),
    });
    // Whether the program analyzed from has the namespace, from the
    // session's index when there is one; a definition snapshot's program has
    // it, as the analysis it was taken from added it before any form.
    let known_namespace = indexes
        .as_ref()
        .filter(|_| previous.is_some())
        .map(|indexes| indexes.namespace_positions.contains_key(namespace))
        .or(snapshot.map(|_| true));
    let mut analyzer = Analyzer {
        source,
        syntax,
        discards,
        next_discard: 0,
        generated: Vec::new(),
        spellings: Vec::new(),
        numbers: Vec::new(),
        local_kinds: HashMap::new(),
        type_fields: None,
        raw_type: false,
        macro_host,
        engine,
        deferred: Vec::new(),
        drained: None,
        withheld: HashMap::new(),
        dispatched: None,
        macro_depth: 0,
        analysis_depth: 0,
        macro_source: owned_forms.first().map(|form| form.span().source().clone()),
        program: empty_program(),
        env: Environment::default(),
        recur_target: None,
        globals: Default::default(),
        namespace,
        aliases,
        requires,
        source_index: 0,
        resolution,
        options,
        unchecked_arrays: snapshot.is_some_and(|s| s.unchecked_arrays),
        checked_array_exprs: Default::default(),
        warnings,
        resolving_var: false,
        definition_name: None,
        top_level: snapshot.is_none(),
        asynchronous: false,
        first_expr: 0,
        deferred_unit: false,
        defines_macros: ahead,
        registers_ahead: ahead,
        record_fields: HashMap::new(),
        record_layouts: snapshot.map_or_else(Default::default, |s| s.record_layouts.clone()),
        reader_view: None,
        namespace_globals: snapshot.map_or_else(Default::default, |s| s.namespace_globals.clone()),
        session_namespaces: Default::default(),
        pending_reader_registration: None,
        unit_slots: crate::scheduler::Slots::ONE,
        two_file: two_file.as_deref_mut().and_then(Option::take).or_else(|| {
            snapshot.and_then(|s| s.two_file.as_ref()).map(|tf| {
                if tf.in_compile_half {
                    TwoFileState::DeferredCompile {
                        compile_path: tf.compile_path.clone(),
                        runtime_path: tf.runtime_path.clone(),
                    }
                } else {
                    TwoFileState::Runtime {
                        compile_bindings: tf
                            .compile_bindings
                            .clone()
                            .expect("runtime half deferred unit carries compile bindings"),
                    }
                }
            })
        }),
    };
    let mut interactive_arities = None;
    if let Some(indexes) = &indexes {
        analyzer.session_namespaces = indexes.namespaces.clone();
    }
    if let Some(previous) = previous {
        analyzer.program = previous.clone();
        if let Some(indexes) = indexes {
            interactive_arities = Some(indexes.arities.clone());
            analyzer.record_layouts = indexes.record_layouts.clone();
            analyzer.globals = indexes.names.clone();
            analyzer.namespace_globals =
                (previous.globals.len(), indexes.namespace_globals.clone());
        } else {
            analyzer.globals = previous
                .globals
                .iter()
                .enumerate()
                .map(|(i, g)| ((g.namespace.clone(), g.name.clone()), GlobalId(i)))
                .collect();
        }
    }
    if let Some(snapshot) = snapshot {
        analyzer.program = snapshot.resolution_program.clone();
        analyzer.globals = snapshot.global_names.clone();
        analyzer.source_index = snapshot.source_index;
        analyzer.definition_name = snapshot.definition_name.clone();
        analyzer.session_namespaces = snapshot.session_namespaces.clone();
    }
    analyzer.first_expr = analyzer.program.exprs.len();
    analyzer.deferred_unit = snapshot.is_some();
    debug_assert!(
        snapshot.is_none() || analyzer.program.namespaces.iter().any(|ns| ns == namespace),
        "a definition snapshot has its namespace"
    );
    if !known_namespace
        .unwrap_or_else(|| analyzer.program.namespaces.iter().any(|ns| ns == namespace))
    {
        analyzer.program.namespaces.push(namespace.into());
    }
    let reader_context = RuntimeReaderNamespace {
        aliases: aliases.to_vec(),
        refers: analyzer.resolution.refers.clone(),
        excludes: analyzer.resolution.excludes.clone(),
        macros: analyzer.macro_host.source_macro_names(namespace),
    };
    if analyzer
        .program
        .reader_contexts
        .get(namespace)
        .is_none_or(|old| **old != reader_context)
    {
        analyzer
            .program
            .reader_contexts
            .insert(namespace.into(), reader_context.into());
    }
    if !owned_forms.is_empty() {
        roots = owned_forms
            .iter()
            .map(|form| analyzer.import_form(form))
            .collect::<Result<_, _>>()?;
    }
    let root = analyzer.body(&roots, 0..source.len(), ExprContext::Return);
    analyzer.program.root = analyzer.drained_before_failure(root)?;
    if let Some(snapshot) = snapshot
        && let Some(unit) = snapshot.definition_test_unit
    {
        // On a pool worker, through its catalog view.
        let (program, warnings) =
            crate::compilation_session::analyze_definition_test(analyzer.macro_host, unit, engine)
                .map_err(|message| AnalysisError {
                    span: analyzer.program.exprs[analyzer.program.root.0].span.clone(),
                    kind: AnalysisErrorKind::MacroExpansion(message),
                })?;
        // The test unit was analyzed from this definition's own snapshot.
        let value = crate::program_fragment::append(
            &mut analyzer.program,
            &program,
            &crate::program_fragment::SharedPrefix::same(&snapshot.resolution_program),
            true,
            None,
            None,
        );
        crate::compilation_session::release_definition_test(analyzer.macro_host, unit);
        analyzer.warnings.extend(warnings);
        let test = analyzer.push(
            ExprKind::DefinitionTest { value, unit },
            analyzer.program.exprs[value.0].span.clone(),
            ExprContext::Value,
        );
        let span = analyzer.program.exprs[analyzer.program.root.0].span.clone();
        let local = LocalId(analyzer.program.locals.len());
        analyzer.program.locals.push(LocalBinding {
            name: "definition-value".into(),
            span: span.clone(),
            source_index: analyzer.source_index,
        });
        let value = analyzer.push(ExprKind::Local(local), span.clone(), ExprContext::Value);
        let target = analyzer.push(
            ExprKind::Property {
                receiver: value,
                property: "cljs$lang$test".into(),
            },
            span.clone(),
            ExprContext::Value,
        );
        let assignment = analyzer.push(
            ExprKind::SetGlobal {
                target,
                value: test,
            },
            span.clone(),
            ExprContext::Discard,
        );
        let body = analyzer.push(
            ExprKind::Do(vec![assignment, value]),
            span.clone(),
            ExprContext::Return,
        );
        analyzer.program.root = analyzer.push(
            ExprKind::Let {
                bindings: vec![(local, analyzer.program.root)],
                body,
            },
            span,
            ExprContext::Return,
        );
    }
    analyzer.refresh_reader_macros();
    let read = analyzer.read_discards_before(source.len());
    analyzer.drained_before_failure(read)?;
    analyzer.drain_deferred()?;
    analyzer.refresh_reader_macros_after_drain();
    // An interactive form's analysis starts from the retained program's
    // arities instead of finding them in its expressions again.
    analyzer.collect_expression_warnings(interactive_arities.as_mut());
    // A session's form leaves its compilation's uses unreported: they are
    // the whole session's, which no form's program needs.
    if snapshot.is_none()
        && previous.is_none()
        && let Some(session) = analyzer.macro_host.session_handle()
    {
        analyzer.program.compilation_uses = session.compilation_uses();
    }
    if let Some(slot) = two_file {
        *slot = analyzer.two_file.take();
    }
    Ok(analyzer.program)
}

/// Analyze validated namespaces in dependency-first order into one shared unit.
pub fn analyze_namespaces(
    inputs: &[NamespaceInput<'_>],
) -> Result<Program, (usize, AnalysisError)> {
    analyze_namespaces_with_macros(inputs, &mut MacroHost::new())
}

pub fn analyze_namespaces_with_macros(
    inputs: &[NamespaceInput<'_>],
    macro_host: &mut MacroHost,
) -> Result<Program, (usize, AnalysisError)> {
    analyze_namespaces_prepared(
        inputs,
        macro_host,
        |_, _| Ok(NamespaceResolution::default()),
    )
}

pub(crate) fn analyze_namespaces_prepared(
    inputs: &[NamespaceInput<'_>],
    macro_host: &mut MacroHost,
    prepare: impl FnMut(&mut MacroHost, usize) -> Result<NamespaceResolution, AnalysisError>,
) -> Result<Program, (usize, AnalysisError)> {
    analyze_namespaces_prepared_with_warnings(
        inputs,
        macro_host,
        AnalysisOptions::default(),
        &mut Vec::new(),
        prepare,
    )
}

#[doc(hidden)]
pub fn analyze_namespaces_prepared_with_warnings(
    inputs: &[NamespaceInput<'_>],
    macro_host: &mut MacroHost,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    mut prepare: impl FnMut(&mut MacroHost, usize) -> Result<NamespaceResolution, AnalysisError>,
) -> Result<Program, (usize, AnalysisError)> {
    let mut analysis = NamespaceAnalysis::new(macro_host);
    analysis.set_initial_warnings(warnings.len());
    // Without artifacts, only a unit can fail a drain point.
    let drained = |outcome: Result<(), DrainError>| match outcome {
        Err(DrainError::Unit(source_index, _, error)) => Err((source_index, error)),
        _ => Ok(()),
    };
    for (source_index, input) in inputs.iter().enumerate() {
        let analyzed = prepare(macro_host, source_index).and_then(|resolution| {
            analysis
                .analyze(
                    input,
                    None,
                    resolution,
                    source_index + 1 == inputs.len(),
                    macro_host,
                    options,
                    warnings,
                )
                .map_err(|(_, error)| error)
        });
        // A failure is reported after every earlier namespace's drain
        // point, whose units come before it, and so whose failure would be
        // reported instead.
        if let Err(error) = analyzed {
            drained(analysis.merge_all(macro_host, warnings))?;
            return Err((source_index, error));
        }
        analysis.hold_warnings(warnings);
        // A namespace's drain point follows the top-level pass of the
        // namespace `DRAIN_LAG` after it.
        while analysis.pending_merges() > DRAIN_LAG {
            if let Err(error) = analysis.merge_front(macro_host, warnings) {
                drained(Err(error))?;
            }
        }
    }
    drained(analysis.merge_all(macro_host, warnings))?;
    analysis
        .finish(inputs.len().saturating_sub(1), true, macro_host)
        .map_err(|(source_index, _, error)| (source_index, error))
}

/// The name of the global that holds the entry namespace's value while the
/// namespaces loaded after it run ([`NamespaceAnalysis::finish`]). No symbol
/// spells it, so no source resolves or redefines it.
pub(crate) const ENTRY_VALUE: &str = "<entry value>";

/// The first-party namespace of `loadable` (a special form) and of the
/// `Loadable` type its sites construct (`src/compiler_libraries/light/lazy.cljs`).
pub(crate) const LAZY_NAMESPACE: &str = "light.lazy";

/// Namespace sources analyzed one after another into one program, each after
/// the sources it requires. A loader adds sources as it reaches them: the
/// targets of the lazy references a source introduced
/// ([`NamespaceAnalysis::lazy_namespaces_since`]) follow everything analyzed
/// before them.
pub(crate) struct NamespaceAnalysis {
    // Only the monotonically appended namespace program shares this index.
    // Deferred/interactive analyses retain their own declaration ranges.
    arities: DiagnosticArities,
    program: Program,
    globals: crate::name_index::NameIndex,
    /// The body of each source, by source index.
    roots: Vec<ExprId>,
    /// The namespaces each source requires, by source index.
    requires: Vec<Vec<String>>,
    /// With `--stats`, the time spent draining deferred units so far
    /// ([`crate::compile_stats::PhaseTimes::deferred_units`]).
    pub(crate) deferred_time: Option<std::time::Duration>,
    /// The CPU work slots each namespace's macro-free units may be
    /// analyzed on (`--jobs N`): one, inline, outside native V8 builds.
    pub(crate) unit_slots: crate::scheduler::Slots,
    /// Whether the namespace analyzed next keeps its units on the calling
    /// thread's isolate whatever `unit_slots` is, analyzed at its drain as
    /// with one slot: a cache blocker or a consumer of one
    /// ([`crate::cache_policy::BlockerReach`]).
    pub(crate) main_isolate: bool,
    /// Indexes over the program that installing artifacts resolves against
    /// ([`crate::artifact_install`]), extended as the program grows.
    install_index: crate::artifact_install::InstallIndex,
    /// The namespaces analyzed or installed whose units have not merged,
    /// oldest first: after the next namespace's top-level pass, the
    /// caller merges each with [`Self::merge_front`].
    pending: std::collections::VecDeque<Pending>,
    /// Stop lookahead until the pending failure reaches its ordered take.
    #[cfg(light_bbp)]
    pub(crate) drain_window_failed: bool,
    /// The namespaces the last namespace's lazy references name, in site
    /// order ([`Self::lazy_namespaces`]).
    last_lazy: Vec<(String, Span, SourceHalf)>,
    /// The program's globals by namespace, which each top-level pass
    /// starts from.
    members: NamespaceMembers,
    /// The program's record layouts, which each top-level pass extends.
    record_layouts: RecordLayouts,
    /// Warnings already in the caller's sink before this compilation started.
    initial_warnings: usize,
    /// Exclusive end of the prefix of `warnings` that completed merges have
    /// contributed to and need one final stable sort (deferred out of
    /// [`Self::merge_front`] so M namespaces do not re-sort the full list M
    /// times).
    sorted_warnings_end: Option<usize>,
}

/// The globals of each namespace, in ID order, among the namespace program's
/// globals so far, extended as the program grows. A namespace's top-level
/// pass starts from its own ([`Analyzer::count_namespace_globals`]) instead
/// of finding them among every global the namespaces before it declared.
#[derive(Default)]
struct NamespaceMembers {
    indexed: usize,
    members: HashMap<String, crate::arena::Arena<GlobalId>>,
    /// The program's namespaces among its first `listed`, so that a pass
    /// finds whether the program has its namespace without reading every
    /// namespace before it.
    listed: usize,
    namespaces: std::collections::HashSet<String>,
}

impl NamespaceMembers {
    /// Whether `namespaces`, the program's, has `namespace`.
    fn lists(&mut self, namespaces: &crate::arena::Arena<String>, namespace: &str) -> bool {
        if namespaces.len() < self.listed {
            self.listed = 0;
            self.namespaces.clear();
        }
        self.namespaces
            .extend(namespaces.range(self.listed..namespaces.len()).cloned());
        self.listed = namespaces.len();
        self.namespaces.contains(namespace)
    }
    /// How many globals `globals` holds, and which of them are `namespace`'s.
    fn of(
        &mut self,
        globals: &crate::arena::Arena<GlobalBinding>,
        namespace: &str,
    ) -> (usize, crate::arena::Arena<GlobalId>) {
        for (index, global) in globals
            .range(self.indexed..globals.len())
            .enumerate()
            .map(|(offset, global)| (self.indexed + offset, global))
        {
            match self.members.get_mut(&global.namespace) {
                Some(ids) => ids.push(GlobalId(index)),
                None => {
                    let mut ids = crate::arena::Arena::default();
                    ids.push(GlobalId(index));
                    self.members.insert(global.namespace.clone(), ids);
                }
            }
        }
        self.indexed = globals.len();
        let own = self.members.get(namespace).cloned().unwrap_or_default();
        (self.indexed, own)
    }
}

/// A namespace whose units merge after the next namespace's top-level pass.
enum Pending {
    Analyzed(DrainedNamespace),
    /// Installed from an artifact, whose bodies install then
    /// ([`crate::artifact_install::install_bodies`]).
    Installed {
        artifact: Box<crate::namespace_artifact::NamespaceArtifact>,
        top: crate::artifact_install::InstalledTop,
        source_index: usize,
        /// The expressions its first part installed.
        exprs: std::ops::Range<usize>,
        /// Its warnings, in the artifact's order, which its drain point
        /// reports (light-cljs-395).
        warnings: Vec<AnalysisWarning>,
    },
}

/// What merging a namespace appended ([`NamespaceAnalysis::merge_front`]).
pub(crate) struct Merged {
    pub(crate) source_index: usize,
    /// Each merged unit's placeholder and the root of its body.
    pub(crate) placeholders: Vec<(ExprId, ExprId)>,
    /// The namespaces its bodies' lazy references name, in site order, with
    /// the first site's span and half, which the loader reads at its drain point.
    pub(crate) lazy: Vec<(String, Span, SourceHalf)>,
    /// An analyzed namespace's warnings in the order its drain point had
    /// them before they were sorted into the compilation's, which its
    /// artifact keeps ([`crate::namespace_artifact::Diagnostics::warnings`]).
    pub(crate) warnings: Vec<AnalysisWarning>,
    /// Each unit its drain point took, by session unit ID in unit order,
    /// with how many of those warnings came before it: those a failure of
    /// that unit keeps.
    pub(crate) kept: Vec<(usize, usize)>,
}

/// A namespace whose analysis returned, with what merging its drained
/// units needs ([`NamespaceAnalysis::merge_front`]).
struct DrainedNamespace {
    namespace: String,
    source_index: usize,
    /// The expressions of its top-level pass.
    top: std::ops::Range<usize>,
    /// The units drained during its top-level pass (in warning mode), whose
    /// globals are published already.
    units: Vec<DrainedUnit>,
    /// The units its dispatch kept for its drain point, in unit order, and
    /// those of them the pool was given ([`Analyzer::dispatch_deferred`]).
    dispatched: Vec<DeferredUnit>,
    pooled: Vec<usize>,
    warnings: HeldWarnings,
    checked_array_exprs: std::collections::HashSet<ExprId>,
    defines_macros: bool,
}

/// Where a namespace's warnings are while it waits for its drain point.
enum HeldWarnings {
    /// In the compilation's list, from this position on: until
    /// [`NamespaceAnalysis::hold_warnings`] takes them out of it.
    Reported(usize),
    /// Taken out of it, so that later namespaces' warnings and earlier
    /// namespaces' merges do not move them; its dispatched units' warning
    /// positions are relative to these.
    Held(Vec<AnalysisWarning>),
    /// Back in the compilation's list from this position on, for the drain
    /// point ([`NamespaceAnalysis::restore_warnings`]).
    Restored(usize),
}

/// How many namespaces' top-level passes the coordinator runs past a
/// namespace's own before that namespace's drain point, where it takes its
/// units' outcomes, publishes their globals and merges their fragments:
/// namespace k is drained right after the top-level pass of k + L. A
/// constant of the compiler, the same at every `--jobs` value, so that the
/// definition order is (docs/compiler-concurrency.md, "As built
/// (light-cljs-391)", where it is chosen from the trace of Penpot's main
/// build).
pub const DRAIN_LAG: usize = 6;

/// Why a namespace's drain point failed ([`NamespaceAnalysis::merge_front`]).
#[derive(Debug)]
pub(crate) enum DrainError {
    /// Its artifact's bodies did not install.
    Install(String),
    /// A unit of the namespace of this source index and half failed.
    Unit(usize, SourceHalf, AnalysisError),
}

impl NamespaceAnalysis {
    /// The program's namespaces so far, which the observation log's loaded
    /// positions index.
    pub(crate) fn program_namespaces(&self) -> &crate::arena::Arena<String> {
        &self.program.namespaces
    }

    pub(crate) fn program(&self) -> &Program {
        &self.program
    }

    pub(crate) fn globals_len(&self) -> usize {
        self.program.globals.len()
    }

    pub(crate) fn has_global_in_namespace_since(&self, since: usize, namespace: &str) -> bool {
        self.program
            .globals
            .range(since..self.program.globals.len())
            .any(|g| g.namespace == namespace)
    }

    /// Whether any `(namespace, name)` key already exists in the canonical
    /// global table at index `>= since` (used to reject speculative overlays
    /// whose added-global suffix would coalesce with an earlier sibling's
    /// publication and shift `UnitCapture::view_globals`).
    pub(crate) fn has_any_global_key_since<'a>(
        &self,
        since: usize,
        keys: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> bool {
        if self.program.globals.len() <= since {
            return false;
        }
        for (namespace, name) in keys {
            if let Some(id) = self.globals.get(&(namespace.to_owned(), name.to_owned()))
                && id.0 >= since
            {
                return true;
            }
        }
        false
    }

    pub(crate) fn new(macro_host: &mut MacroHost) -> Self {
        macro_host.begin_compilation();
        Self::in_compilation()
    }

    /// Empty IR state for a host already attached to this compilation. Starting
    /// another namespace writer must not reset its engine or shared session.
    fn in_compilation() -> Self {
        Self {
            arities: Default::default(),
            program: empty_program(),
            globals: Default::default(),
            roots: Vec::new(),
            requires: Vec::new(),
            deferred_time: None,
            unit_slots: crate::scheduler::Slots::ONE,
            main_isolate: false,
            install_index: Default::default(),
            pending: Default::default(),
            #[cfg(light_bbp)]
            drain_window_failed: false,
            last_lazy: Vec::new(),
            members: Default::default(),
            record_layouts: Default::default(),
            initial_warnings: 0,
            sorted_warnings_end: None,
        }
    }

    /// Record how many warnings were already present in the caller's sink
    /// before this compilation began.
    pub(crate) fn set_initial_warnings(&mut self, len: usize) {
        self.initial_warnings = len;
    }

    /// Apply the deferred stable sort to the prefix of `warnings` produced by
    /// completed merges, once, instead of sorting after every namespace.
    pub(crate) fn flush_sorted_warnings(&mut self, warnings: &mut [AnalysisWarning]) {
        if let Some(end) = self.sorted_warnings_end.take() {
            let end = end.min(warnings.len());
            sort_warnings(&mut warnings[..end]);
        }
    }

    /// Flush the deferred sort only up to `limit`, leaving later partial
    /// warnings from a failing drain point in their form order.
    fn flush_sorted_warnings_up_to(&mut self, warnings: &mut [AnalysisWarning], limit: usize) {
        if let Some(end) = self.sorted_warnings_end.take() {
            let end = end.min(limit).min(warnings.len());
            sort_warnings(&mut warnings[..end]);
        }
    }

    /// The distinct namespaces the lazy references of the namespace last
    /// analyzed or installed name, in site order, with the first site's
    /// span and half: its units' sites included, before they merge.
    pub(crate) fn lazy_namespaces(&self) -> &[(String, Span, SourceHalf)] {
        &self.last_lazy
    }

    /// The distinct namespaces the lazy targets from site `first` on name, in
    /// site order.
    fn lazy_namespaces_since(&self, first: usize) -> Vec<(String, Span, SourceHalf)> {
        let mut namespaces: Vec<(String, Span, SourceHalf)> = Vec::new();
        for target in &self.program.lazy_targets[first..] {
            let namespace = &self.program.lazy_namespaces[target.namespace];
            if !namespaces
                .iter()
                .any(|(existing, _, _)| existing == namespace)
            {
                let expr = &self.program.exprs[target.site.0];
                let half = if expr.compile_half {
                    SourceHalf::CompileTime
                } else {
                    SourceHalf::Runtime
                };
                namespaces.push((namespace.clone(), expr.span.clone(), half));
            }
        }
        namespaces
    }

    /// Analyze the next source, whose dependencies were analyzed before it.
    /// `result` marks the entry namespace, whose value is the program's.
    /// Its units merge once the caller has analyzed or installed the next
    /// one ([`Self::merge_front`]).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn analyze(
        &mut self,
        input: &NamespaceInput<'_>,
        compile_half: Option<CompileHalfInput<'_>>,
        resolution: NamespaceResolution,
        result: bool,
        macro_host: &mut MacroHost,
        options: AnalysisOptions,
        warnings: &mut Vec<AnalysisWarning>,
    ) -> Result<(), (SourceHalf, AnalysisError)> {
        let analyzed = self.analyze_source(
            input,
            compile_half,
            resolution,
            result,
            macro_host,
            options,
            warnings,
        )?;
        self.pending.push_back(Pending::Analyzed(analyzed));
        Ok(())
    }

    /// How many namespaces wait for their drain points.
    pub(crate) fn pending_merges(&self) -> usize {
        self.pending.len()
    }

    /// The previous dispatches in drain order, including macro-free units.
    #[cfg(light_bbp)]
    pub(crate) fn pending_unit_ids(&self) -> Vec<usize> {
        self.pending_dispatches().collect()
    }

    #[cfg(light_bbp)]
    fn pending_dispatches(&self) -> impl Iterator<Item = usize> + Clone + '_ {
        self.pending
            .iter()
            .filter_map(|pending| match pending {
                Pending::Analyzed(namespace) => Some(&namespace.dispatched),
                Pending::Installed { .. } => None,
            })
            .flatten()
            .map(|d| d.unit)
    }

    /// Take the warnings the namespace just analyzed reported out of the
    /// compilation's list, where later namespaces' warnings and earlier
    /// namespaces' merges would move them, until its drain point
    /// ([`HeldWarnings`]). Called once its artifact's first part, which
    /// keeps them, is captured.
    pub(crate) fn hold_warnings(&mut self, warnings: &mut Vec<AnalysisWarning>) {
        if let Some(Pending::Analyzed(drained)) = self.pending.back_mut()
            && let HeldWarnings::Reported(start) = drained.warnings
        {
            let start = start.min(warnings.len());
            for unit in &mut drained.dispatched {
                unit.warnings_at = unit.warnings_at.map(|at| at.saturating_sub(start));
            }
            drained.warnings = HeldWarnings::Held(warnings.split_off(start));
        }
    }

    /// Put the warnings of the oldest namespace waiting for its drain point
    /// back at the end of the compilation's list, before its drain point:
    /// its artifact's bodies part, begun after this, then keeps only the
    /// warnings its drain point adds.
    pub(crate) fn restore_warnings(&mut self, warnings: &mut Vec<AnalysisWarning>) {
        if let Some(Pending::Analyzed(drained)) = self.pending.front_mut()
            && matches!(drained.warnings, HeldWarnings::Held(_))
        {
            let held = std::mem::replace(
                &mut drained.warnings,
                HeldWarnings::Restored(warnings.len()),
            );
            if let HeldWarnings::Held(held) = held {
                warnings.extend(held);
            }
        }
    }

    /// Whether a unit the dispatch of the namespace just analyzed kept on
    /// this thread failed: with one slot, or for a blocker's consumer, the
    /// build stops at once, since it ranks before every later top-level
    /// pass, and its drain point reports it.
    pub(crate) fn kept_unit_failed(&self, macro_host: &MacroHost) -> bool {
        let (Some(Pending::Analyzed(drained)), Some(session)) =
            (self.pending.back(), macro_host.session_handle())
        else {
            return false;
        };
        let mut pooled = drained.pooled.iter().copied().peekable();
        drained
            .dispatched
            .iter()
            .any(|unit| pooled.next_if_eq(&unit.unit).is_none() && session.unit_failed(unit.unit))
    }

    /// Take the observations of the non-`macro_free` units of the pending
    /// namespace `source_index`, in unit order, waiting for the pool's, and
    /// add what they observed to the dependency log now (used at a miss->hit
    /// cache barrier before looking up a later namespace with candidates).
    /// `macro_free` units cannot record observations or execute `def`, so they
    /// are skipped here and finish at their normal `DRAIN_LAG` drain point.
    /// `Err` at the first unit that failed, which its drain point reports.
    pub(crate) fn settle_pending(
        &self,
        source_index: usize,
        macro_host: &MacroHost,
    ) -> Result<(), ()> {
        let Some(session) = macro_host.session_handle() else {
            return Ok(());
        };
        let Some(Pending::Analyzed(drained)) = self.pending.iter().find(
            |pending| matches!(pending, Pending::Analyzed(d) if d.source_index == source_index),
        ) else {
            return Ok(());
        };
        let mut pooled = drained.pooled.iter().copied().peekable();
        for unit in &drained.dispatched {
            let queued = pooled.next_if_eq(&unit.unit).is_some();
            if unit.macro_free {
                continue;
            }
            session.observe_pooled(unit.unit, queued).map_err(drop)?;
        }
        Ok(())
    }

    /// The drain point of the oldest namespace waiting for one
    /// (docs/compiler-concurrency.md, "As built (light-cljs-391)"), right
    /// after the top-level pass of the namespace [`DRAIN_LAG`] after it, or
    /// before the program is finished or a failure is reported: take its
    /// units' outcomes in unit order, waiting for those the pool runs, and
    /// charge them; publish the globals their bodies added; report their
    /// warnings; then append their fragments in unit order, or install its
    /// artifact's bodies, and report the expression warnings that read
    /// them. Returns the namespaces its bodies' lazy references name, in
    /// site order, which the loader reads now. A unit that failed, or an
    /// installation that fails, fails the compilation.
    pub(crate) fn merge_front(
        &mut self,
        macro_host: &MacroHost,
        warnings: &mut Vec<AnalysisWarning>,
    ) -> Result<Option<Merged>, DrainError> {
        let Some(pending) = self.pending.pop_front() else {
            return Ok(None);
        };
        let mut drained = match pending {
            Pending::Analyzed(drained) => drained,
            Pending::Installed {
                mut artifact,
                top,
                source_index,
                exprs,
                warnings: held,
            } => {
                // Its units are charged first, as an analyzed namespace's,
                // and a failure keeps the warnings its drain point had
                // reported before the failing unit, unsorted, as
                // [`Self::drain_dispatched`] does.
                crate::artifact_install::charge_bodies(&artifact, macro_host);
                warnings.extend(held);
                self.sorted_warnings_end = Some(warnings.len());
                let mut lazy: Vec<(String, Span, SourceHalf)> = Vec::new();
                if let Some(bodies) = &artifact.bodies {
                    for target in &bodies.declarations.lazy_targets {
                        if !lazy
                            .iter()
                            .any(|(existing, _, _)| *existing == target.namespace)
                        {
                            let site = &bodies.ir.exprs[target.site.0 as usize];
                            let (start, end) = site.span;
                            let half = if site.compile_half {
                                SourceHalf::CompileTime
                            } else {
                                SourceHalf::Runtime
                            };
                            lazy.push((
                                target.namespace.clone(),
                                start as usize..end as usize,
                                half,
                            ));
                        }
                    }
                }
                let bodies = self.program.exprs.len();
                if let Err(err) = crate::artifact_install::install_bodies(
                    crate::artifact_install::Target {
                        program: &mut self.program,
                        names: &mut self.globals,
                        index: &mut self.install_index,
                        source_index,
                        warnings,
                    },
                    &mut artifact,
                    top,
                ) {
                    self.flush_sorted_warnings(warnings);
                    return Err(DrainError::Install(err));
                }
                for range in [exprs, bodies..self.program.exprs.len()] {
                    extend_arities(&self.program, range, &mut self.arities);
                }
                return Ok(Some(Merged {
                    source_index,
                    placeholders: Vec::new(),
                    lazy,
                    warnings: Vec::new(),
                    kept: Vec::new(),
                }));
            }
        };
        if matches!(drained.warnings, HeldWarnings::Held(_)) {
            self.pending.push_front(Pending::Analyzed(drained));
            self.restore_warnings(warnings);
            let Some(Pending::Analyzed(restored)) = self.pending.pop_front() else {
                unreachable!("the namespace was put back");
            };
            drained = restored;
        }
        // Warning positions are relative to where the namespace's warnings
        // were put back, or absolute if they never left the list.
        let base = match drained.warnings {
            HeldWarnings::Restored(base) => base,
            _ => 0,
        };
        // Where the namespace's warnings begin in the list.
        let from = match drained.warnings {
            HeldWarnings::Restored(at) | HeldWarnings::Reported(at) => at,
            HeldWarnings::Held(_) => unreachable!("the warnings were put back"),
        };
        let mut kept = Vec::new();
        // The globals of the units drained after its forms in warning mode,
        // withheld from later namespaces since its top-level pass
        // ([`Analyzer::withhold_published`]), come first in unit order.
        for unit in &drained.units {
            publish_globals(
                &mut self.program,
                &mut self.globals,
                &unit.program,
                &unit.shared,
                None,
            );
        }
        let session = macro_host.session_handle();
        if let Some(session) = &session {
            let timed = crate::compile_stats::start(self.deferred_time.is_some());
            let traced = crate::compile_trace::enter(
                crate::compile_trace::Stage::Drain,
                drained.source_index,
                None,
            );
            let outcome = self.drain_dispatched(
                session,
                #[cfg(light_bbp)]
                macro_host,
                &mut drained,
                (base, from),
                warnings,
                &mut kept,
            );
            drop(traced);
            if let Some(time) = &mut self.deferred_time {
                crate::compile_stats::add(time, timed);
            }
            if let Err((half, error)) = outcome {
                self.flush_sorted_warnings_up_to(warnings, from);
                return Err(DrainError::Unit(drained.source_index, half, error));
            }
        }
        // Its bodies' lazy references, in the order the program has them.
        let mut lazy: Vec<(String, Span, SourceHalf)> = Vec::new();
        for unit in &drained.units {
            for target in unit.program.lazy_targets.iter() {
                let namespace = &unit.program.lazy_namespaces[target.namespace];
                if target.site.0 >= unit.shared.exprs()
                    && !lazy.iter().any(|(existing, _, _)| existing == namespace)
                {
                    let expr = &unit.program.exprs[target.site.0];
                    let half = if expr.compile_half {
                        SourceHalf::CompileTime
                    } else {
                        SourceHalf::Runtime
                    };
                    lazy.push((namespace.clone(), expr.span.clone(), half));
                }
            }
        }
        let bodies = self.program.exprs.len();
        let mut placeholders = Vec::with_capacity(drained.units.len());
        if let Some(session) = &session {
            for unit in drained.units {
                session.note_drained(unit.unit);
                let placeholder = unit.placeholder;
                let root = merge_unit(
                    &mut self.program,
                    &mut self.globals,
                    session,
                    unit,
                    drained.source_index,
                    Some(&drained.namespace),
                    false,
                );
                placeholders.push((placeholder, root));
            }
            session.reclaim_merged_programs(&kept);
        }
        // Appending restored the reader context of the units' snapshots.
        if drained.defines_macros {
            let macros = macro_host.source_macro_names(&drained.namespace);
            if self.program.reader_contexts[drained.namespace.as_str()].macros != macros {
                self.program
                    .reader_contexts
                    .get_mut(drained.namespace.as_str())
                    .unwrap()
                    .macros = macros;
            }
        }
        let _traced = crate::compile_trace::enter(
            crate::compile_trace::Stage::Warnings,
            drained.source_index,
            None,
        );
        let ranges = [drained.top, bodies..self.program.exprs.len()];
        expression_warnings(
            &self.program,
            &ranges,
            &ranges,
            drained.source_index,
            &drained.checked_array_exprs,
            &mut self.arities,
            warnings,
            self.initial_warnings,
            from,
        );
        let own = warnings[from.min(warnings.len())..].to_vec();
        self.sorted_warnings_end = Some(warnings.len());
        Ok(Some(Merged {
            source_index: drained.source_index,
            placeholders,
            lazy,
            warnings: own,
            kept,
        }))
    }

    /// Take the outcomes of the units `drained`'s dispatch kept, in unit
    /// order, as a drain did before light-cljs-391: a pooled unit's from
    /// the worker that analyzed it, waiting if it runs, and a kept one's
    /// from the catalog; each is charged as it is taken
    /// ([`crate::compilation_session::CompilationSession::analyze_pooled`]),
    /// its globals are published and its warnings go where its form ended
    /// in the namespace's list, from `base`. The first that failed is the
    /// error, and the namespace's warnings end at its. `kept` gets each
    /// unit with how many of the namespace's warnings, which begin at
    /// `from`, there are when it is taken.
    fn drain_dispatched(
        &mut self,
        session: &crate::compilation_session::CompilationSession,
        #[cfg(light_bbp)] macro_host: &MacroHost,
        drained: &mut DrainedNamespace,
        (base, from): (usize, usize),
        warnings: &mut Vec<AnalysisWarning>,
        kept: &mut Vec<(usize, usize)>,
    ) -> Result<(), (SourceHalf, AnalysisError)> {
        let units = std::mem::take(&mut drained.dispatched);
        let mut pooled = drained.pooled.iter().copied().peekable();
        let mut position = units
            .first()
            .and_then(|d| d.warnings_at)
            .map_or(usize::MAX, |at| base + at)
            .min(warnings.len());
        let mut later = warnings.split_off(position).into_iter();
        let mut failure = None;
        let mut units = units.into_iter();
        // BBP borrows the unconsumed slice while draining the current unit.
        #[cfg_attr(not(light_bbp), allow(clippy::while_let_on_iterator))]
        while let Some(DeferredUnit {
            placeholder,
            unit,
            shared,
            warnings_at,
            half,
            #[cfg(light_bbp)]
            macro_free,
            ..
        }) = units.next()
        {
            let at = warnings_at.map_or(usize::MAX, |at| base + at);
            warnings.extend(later.by_ref().take(at.saturating_sub(position)));
            position = position.max(at);
            kept.push((unit, warnings.len().saturating_sub(from)));
            let queued = pooled.next_if_eq(&unit).is_some();
            // Help before releasing the head's hold or registering a wait.
            // A nested demand can then use the real coordinator stack.
            #[cfg(light_bbp)]
            if queued && session.shared().drain_assist_enabled() {
                let rest = units.as_slice().iter().map(|u| u.unit);
                // merge_front popped this namespace. Include every published
                // predecessor, even kept and plain jobs, in the watch. Only
                // cross while an engine head has a producer. An unstarted
                // engine head either wins the claim itself or stops the scan.
                if session.shared().extended_assist() && !macro_free {
                    let prefix = rest.chain(self.pending_dispatches());
                    if session.assist_drain(macro_host, unit, prefix) {
                        self.drain_window_failed = true;
                    }
                } else {
                    session.assist_drain(macro_host, unit, rest);
                }
            }
            let (program, unit_warnings, released) = match session.analyze_drained(unit, queued) {
                Ok(analyzed) => analyzed,
                Err(message) => {
                    failure = Some((
                        half,
                        session.diagnostic(unit).unwrap_or_else(|| AnalysisError {
                            span: self.program.exprs[placeholder.0].span.clone(),
                            kind: AnalysisErrorKind::MacroExpansion(message),
                        }),
                    ));
                    break;
                }
            };
            // Its globals first, then, once every unit's are, the bodies.
            publish_globals(
                &mut self.program,
                &mut self.globals,
                &program,
                &shared,
                None,
            );
            drained.units.push(DrainedUnit {
                placeholder,
                unit,
                program,
                shared,
            });
            if !released {
                let _traced = crate::compile_trace::enter(
                    crate::compile_trace::Stage::Release,
                    drained.source_index,
                    None,
                );
                session.release_application_ir(unit);
            }
            warnings.extend(unit_warnings);
        }
        if failure.is_none() {
            warnings.extend(later);
        }
        failure.map_or(Ok(()), Err)
    }

    /// The drain point of every namespace waiting for one, in order:
    /// before the program is finished, or when a namespace failed, so that
    /// the earlier ones' warnings are reported. The first that fails is the
    /// error, and the namespaces after it are left.
    pub(crate) fn merge_all(
        &mut self,
        macro_host: &MacroHost,
        warnings: &mut Vec<AnalysisWarning>,
    ) -> Result<(), DrainError> {
        while self.merge_front(macro_host, warnings)?.is_some() {}
        self.flush_sorted_warnings(warnings);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn analyze_source(
        &mut self,
        input: &NamespaceInput<'_>,
        compile_half: Option<CompileHalfInput<'_>>,
        resolution: NamespaceResolution,
        result: bool,
        macro_host: &mut MacroHost,
        options: AnalysisOptions,
        warnings: &mut Vec<AnalysisWarning>,
    ) -> Result<DrainedNamespace, (SourceHalf, AnalysisError)> {
        let first_lazy = self.program.lazy_targets.len();
        let mut top = NamespaceTop {
            program: std::mem::replace(&mut self.program, empty_program()),
            globals: std::mem::take(&mut self.globals),
            members: std::mem::take(&mut self.members),
            record_layouts: std::mem::take(&mut self.record_layouts),
            source_index: self.roots.len(),
            unit_slots: self.unit_slots,
            main_isolate: self.main_isolate,
            deferred_time: self.deferred_time.take(),
        };
        let outcome = top.analyze(
            input,
            compile_half,
            resolution,
            result,
            macro_host,
            options,
            warnings,
        );
        // Even a failed pass owns declarations made before its failure. Put
        // those back before reporting the error or draining earlier sources.
        self.program = top.program;
        self.globals = top.globals;
        self.members = top.members;
        self.record_layouts = top.record_layouts;
        self.deferred_time = top.deferred_time;
        let (root, drained) = outcome?;
        self.last_lazy = self.lazy_namespaces_since(first_lazy);
        self.roots.push(root);
        self.requires.push(input.requires.to_vec());
        Ok(drained)
    }
}

/// Owned state for one namespace's top-level pass. The pass needs no borrow of
/// the coordinator's pending merges, roots or capture indexes. The host and
/// warning sink are explicit thread-local arguments; this state and the drained
/// result contain no evaluator handles. Execution is currently inline.
struct NamespaceTop {
    program: Program,
    globals: crate::name_index::NameIndex,
    members: NamespaceMembers,
    record_layouts: RecordLayouts,
    source_index: usize,
    unit_slots: crate::scheduler::Slots,
    main_isolate: bool,
    deferred_time: Option<std::time::Duration>,
}

impl NamespaceTop {
    #[allow(clippy::too_many_arguments)]
    fn analyze(
        &mut self,
        input: &NamespaceInput<'_>,
        compile_half: Option<CompileHalfInput<'_>>,
        resolution: NamespaceResolution,
        result: bool,
        macro_host: &mut MacroHost,
        options: AnalysisOptions,
        warnings: &mut Vec<AnalysisWarning>,
    ) -> Result<(ExprId, DrainedNamespace), (SourceHalf, AnalysisError)> {
        let previous_exempt = macro_host.set_budget_exempt(resolution.bundled);
        let outcome = self.analyze_inner(
            input,
            compile_half,
            resolution,
            result,
            macro_host,
            options,
            warnings,
        );
        macro_host.set_budget_exempt(previous_exempt);
        outcome
    }

    #[allow(clippy::too_many_arguments)]
    fn analyze_inner(
        &mut self,
        input: &NamespaceInput<'_>,
        compile_half: Option<CompileHalfInput<'_>>,
        mut resolution: NamespaceResolution,
        result: bool,
        macro_host: &mut MacroHost,
        options: AnalysisOptions,
        warnings: &mut Vec<AnalysisWarning>,
    ) -> Result<(ExprId, DrainedNamespace), (SourceHalf, AnalysisError)> {
        let source_index = self.source_index;
        let warnings_start = warnings.len();
        // The names its analysis generates, deferred units included, are
        // the same whenever and wherever it runs ([`crate::generated_names`]).
        let discriminator = match &compile_half {
            None => crate::generated_names::namespace_discriminator(input.name, input.source),
            Some(cljc) => {
                let mut combined =
                    String::with_capacity(cljc.source.len() + 1 + input.source.len());
                combined.push_str(cljc.source);
                combined.push('\0');
                combined.push_str(input.source);
                crate::generated_names::namespace_discriminator(input.name, &combined)
            }
        };
        let _names = crate::generated_names::enter_namespace(discriminator);
        let top_level = crate::compile_trace::enter(
            crate::compile_trace::Stage::TopLevel,
            source_index,
            Some(&*macro_host),
        );
        let (mut syntax, mut discards) = compiler_syntax(input.source, input.syntax);
        if resolution.reader_conditionals {
            crate::compiler_reader::select_cljs(input.source, syntax.to_mut(), &mut discards)
                .map_err(|error| (SourceHalf::Runtime, error))?;
        }
        let runtime_roots = syntax.roots.clone();
        let (initial_source, initial_syntax, initial_discards, runtime_stage, two_file) =
            if let Some(cljc) = compile_half {
                let (mut cljc_syntax, mut cljc_discards) =
                    compiler_syntax(cljc.source, cljc.syntax);
                crate::compiler_reader::select_cljs(
                    cljc.source,
                    cljc_syntax.to_mut(),
                    &mut cljc_discards,
                )
                .map_err(|error| (SourceHalf::CompileTime, error))?;
                let cljc_roots = cljc_syntax.roots.clone();
                let runtime_source_name = resolution.source_name.clone();
                let runtime_rc = resolution.reader_conditionals;
                let runtime_path = runtime_source_name
                    .clone()
                    .unwrap_or_else(|| input.name.to_owned());
                let compile_path = cljc.path.to_owned();
                resolution.source_name = Some(compile_path.clone());
                resolution.reader_conditionals = true;
                let state = TwoFileState::Compile {
                    compile_path,
                    compile_source: std::sync::Arc::new(cljc.source.to_owned()),
                    runtime_path,
                    bindings: HashMap::new(),
                };
                (
                    cljc.source,
                    cljc_syntax,
                    cljc_discards,
                    Some((
                        cljc_roots,
                        syntax,
                        discards,
                        runtime_source_name,
                        runtime_rc,
                    )),
                    Some(state),
                )
            } else {
                (input.source, syntax, discards, None, None)
            };
        let namespace_globals = self.members.of(&self.program.globals, input.name);
        let listed = self.members.lists(&self.program.namespaces, input.name);
        let mut analyzer = Analyzer {
            source: initial_source,
            syntax: initial_syntax,
            discards: initial_discards,
            next_discard: 0,
            generated: Vec::new(),
            spellings: Vec::new(),
            numbers: Vec::new(),
            local_kinds: HashMap::new(),
            type_fields: None,
            raw_type: false,
            macro_host,
            engine: None,
            deferred: Vec::new(),
            drained: Some(Vec::new()),
            withheld: HashMap::new(),
            dispatched: None,
            macro_depth: 0,
            analysis_depth: 0,
            macro_source: None,
            program: std::mem::replace(&mut self.program, empty_program()),
            env: Environment::default(),
            recur_target: None,
            globals: std::mem::take(&mut self.globals),
            namespace: input.name,
            aliases: input.aliases,
            requires: input.requires,
            source_index,
            resolution,
            options,
            unchecked_arrays: false,
            checked_array_exprs: Default::default(),
            warnings,
            resolving_var: false,
            definition_name: None,
            top_level: true,
            asynchronous: false,
            first_expr: 0,
            deferred_unit: false,
            defines_macros: false,
            registers_ahead: false,
            record_fields: HashMap::new(),
            record_layouts: std::mem::take(&mut self.record_layouts),
            reader_view: None,
            namespace_globals,
            session_namespaces: Default::default(),
            pending_reader_registration: None,
            // A blocker's consumer registers and drains its units as one
            // slot does: none is found macro-free or given to the pool.
            unit_slots: if self.main_isolate {
                crate::scheduler::Slots::ONE
            } else {
                self.unit_slots
            },
            two_file,
        };
        analyzer.first_expr = analyzer.program.exprs.len();
        let outcome = namespace_forms(
            &mut analyzer,
            input,
            &runtime_roots,
            runtime_stage,
            result,
            &mut self.deferred_time,
            top_level,
            listed,
        );
        analyzer.withhold_published();
        let top = analyzer.first_expr..analyzer.program.exprs.len();
        let units = analyzer.drained.take().unwrap_or_default();
        let checked_array_exprs = std::mem::take(&mut analyzer.checked_array_exprs);
        let defines_macros = analyzer.defines_macros;
        self.program = analyzer.program;
        self.globals = analyzer.globals;
        self.record_layouts = std::mem::take(&mut analyzer.record_layouts);
        let (dispatched, pooled) = analyzer.dispatched.take().unwrap_or_default();
        let root = outcome?;
        Ok((
            root,
            DrainedNamespace {
                namespace: input.name.into(),
                source_index,
                top,
                units,
                dispatched,
                pooled,
                warnings: HeldWarnings::Reported(warnings_start),
                checked_array_exprs,
                defines_macros,
            },
        ))
    }
}

#[cfg(test)]
mod namespace_top_tests {
    use super::*;

    #[test]
    fn owned_top_level_state_and_result_cross_threads_without_engine_handles() {
        fn send<T: Send>() {}
        send::<NamespaceTop>();
        send::<Result<(ExprId, DrainedNamespace), (SourceHalf, AnalysisError)>>();
        let empty = || NamespaceTop {
            program: empty_program(),
            globals: Default::default(),
            members: Default::default(),
            record_layouts: Default::default(),
            source_index: 0,
            unit_slots: crate::scheduler::Slots::ONE,
            main_isolate: false,
            deferred_time: None,
        };
        fn run(mut top: NamespaceTop) -> (NamespaceTop, DrainedNamespace, Vec<AnalysisWarning>) {
            let source = "(ns moved) (+ 1 2)";
            let syntax = crate::parse(source).unwrap();
            let input = NamespaceInput {
                name: "moved",
                source,
                syntax: &syntax,
                aliases: &[],
                requires: &[],
            };
            // Construct the thread-local host on the executing thread.
            let mut host = MacroHost::new();
            host.begin_compilation();
            let mut warnings = Vec::new();
            let (root, drained) = top
                .analyze(
                    &input,
                    None,
                    Default::default(),
                    true,
                    &mut host,
                    Default::default(),
                    &mut warnings,
                )
                .unwrap();
            top.program.root = root;
            (top, drained, warnings)
        }
        let input = empty();
        let (moved, drained, warnings) = std::thread::spawn(move || run(input)).join().unwrap();
        let (inline, inline_drained, inline_warnings) = run(empty());
        assert_eq!(
            crate::emit_js(&moved.program),
            crate::emit_js(&inline.program)
        );
        assert_eq!(drained.top, inline_drained.top);
        assert_eq!(drained.namespace, "moved");
        assert_eq!(warnings, inline_warnings);
    }

    #[test]
    fn failed_top_level_pass_returns_declarations_without_advancing_namespace_roots() {
        let mut host = MacroHost::new();
        let mut analysis = NamespaceAnalysis::new(&mut host);
        let mut warnings = Vec::new();
        for (name, source, fails) in [
            ("first", "(ns first) (def kept 42) kept", false),
            ("broken", "(ns broken) (def retained) missing", true),
        ] {
            let syntax = crate::parse(source).unwrap();
            let input = NamespaceInput {
                name,
                source,
                syntax: &syntax,
                aliases: &[],
                requires: &[],
            };
            let result = analysis.analyze(
                &input,
                None,
                Default::default(),
                true,
                &mut host,
                Default::default(),
                &mut warnings,
            );
            assert_eq!(result.is_err(), fails);
            if let Err((_, error)) = result {
                assert_eq!(
                    error.kind,
                    AnalysisErrorKind::UnresolvedSymbol("missing".into())
                );
            }
        }
        assert_eq!(analysis.roots.len(), 1);
        assert_eq!(analysis.requires.len(), 1);
        assert_eq!(analysis.pending_merges(), 1);
        for (namespace, name) in [("first", "kept"), ("broken", "retained")] {
            let id = analysis
                .globals
                .get(&(namespace.into(), name.into()))
                .unwrap();
            assert!(analysis.program.globals[id.0].declared);
        }
        analysis.merge_all(&host, &mut warnings).unwrap();
        assert_eq!(analysis.pending_merges(), 0);
    }

    #[test]
    fn every_top_level_pass_lists_its_namespace_once_even_when_its_refers_fail() {
        let mut host = MacroHost::new();
        let mut analysis = NamespaceAnalysis::new(&mut host);
        let mut warnings = Vec::new();
        for (name, source, refers, fails) in [
            ("first", "(ns first) (def kept 42) kept", vec![], false),
            (
                "refers",
                "(ns refers) 1",
                vec![("absent".into(), "first".into(), "absent".into())],
                true,
            ),
            ("body", "(ns body) missing", vec![], true),
            ("last", "(ns last) 2", vec![], false),
        ] {
            let syntax = crate::parse(source).unwrap();
            let input = NamespaceInput {
                name,
                source,
                syntax: &syntax,
                aliases: &[],
                requires: &[],
            };
            let resolution = NamespaceResolution {
                refers,
                ..Default::default()
            };
            let result = analysis.analyze(
                &input,
                None,
                resolution,
                true,
                &mut host,
                Default::default(),
                &mut warnings,
            );
            assert_eq!(result.is_err(), fails, "{name}");
        }
        assert_eq!(
            analysis.program.namespaces.to_vec(),
            ["first", "refers", "body", "last"]
        );
    }

    #[test]
    fn a_snapshot_keeps_its_protocols_while_the_program_adds_more() {
        let mut program = empty_program();
        let method = |key: &str, global| ProtocolMethod {
            key: key.into(),
            global: GlobalId(global),
            arities: vec![1],
            variadic: None,
        };
        for index in 0..200 {
            program
                .protocols
                .insert(GlobalId(index), vec![method("-m", index + 1000)]);
        }
        let snapshot = program.clone();
        for index in 200..400 {
            program
                .protocols
                .insert(GlobalId(index), vec![method("-m", index + 1000)]);
        }
        program
            .protocols
            .insert(GlobalId(0), vec![method("-changed", 7)]);
        assert_eq!(snapshot.protocols.len(), 200);
        assert_eq!(snapshot.protocols[&GlobalId(0)], vec![method("-m", 1000)]);
        assert!(!snapshot.protocols.contains_key(&GlobalId(200)));
        assert_eq!(program.protocols.len(), 400);
        assert_eq!(program.protocols[&GlobalId(0)], vec![method("-changed", 7)]);
        assert_eq!(program.protocols.values().count(), 400);
    }

    #[test]
    fn expression_warnings_assignment_targets_and_dedup_scale_linearly() {
        let options = AnalysisOptions {
            warning_mode: true,
            checked_arrays: true,
            ..AnalysisOptions::default()
        };
        let measure = |source: &str| -> (usize, usize) {
            let syntax = crate::parse(source).unwrap();
            let input = NamespaceInput {
                name: "app.main",
                source,
                syntax: &syntax,
                aliases: &[],
                requires: &[],
            };
            let mut host = MacroHost::new();
            let mut warnings = Vec::new();
            EXPRESSION_WARNING_SCANS.with(|s| s.set(0));
            analyze_namespaces_prepared_with_warnings(
                &[input],
                &mut host,
                options,
                &mut warnings,
                |_, _| Ok(NamespaceResolution::default()),
            )
            .unwrap();
            let scans = EXPRESSION_WARNING_SCANS.with(|s| s.get());
            (warnings.len(), scans)
        };

        // Top-level invalid-array-access deduplication: O(W), not O(W^2).
        let build_top = |n: usize| {
            let mut s = String::from("(ns app.main)\n");
            for i in 0..n {
                s.push_str(&format!("(aget (js-obj \"k{i}\" 1) \"k{i}\")\n"));
            }
            s.push_str("1\n");
            s
        };
        let (w_small, scans_small) = measure(&build_top(200));
        let (w_large, scans_large) = measure(&build_top(400));
        assert_eq!(w_small, 200);
        assert_eq!(w_large, 400);
        assert!(
            scans_large <= scans_small * 2 + 64,
            "top-level invalid-array-access scans grew superlinearly: 200 -> {scans_small}, 400 -> {scans_large}"
        );

        // Deferred-unit assignment-target scan: O(N), not O(N^2).
        let build_defns = |n: usize| {
            let mut s = String::from("(ns app.main)\n");
            for i in 0..n {
                s.push_str(&format!(
                    "(defn f{i} [] (aget (js-obj \"k{i}\" 1) \"k{i}\"))\n"
                ));
            }
            s.push_str("f0\n");
            s
        };
        let (w_small, scans_small) = measure(&build_defns(200));
        let (w_large, scans_large) = measure(&build_defns(400));
        assert_eq!(w_small, 200);
        assert_eq!(w_large, 400);
        assert!(
            scans_large <= scans_small * 2 + 64,
            "deferred-unit invalid-array-access scans grew superlinearly: 200 -> {scans_small}, 400 -> {scans_large}"
        );
    }

    #[test]
    fn multi_namespace_warning_sorting_runs_once_instead_of_per_namespace() {
        let options = AnalysisOptions {
            warning_mode: true,
            ..AnalysisOptions::default()
        };
        let measure = |ns_count: usize| -> (Vec<AnalysisWarning>, usize) {
            let names: Vec<String> = (0..ns_count).map(|i| format!("app.m{i}")).collect();
            let sources: Vec<String> = (0..ns_count)
                .map(|i| {
                    let mut s = format!("(ns app.m{i})\n");
                    for j in 0..5 {
                        s.push_str(&format!("(def v{j} missing-{i}-{j})\n"));
                    }
                    s
                })
                .collect();
            let syntaxes: Vec<SyntaxTree> =
                sources.iter().map(|s| crate::parse(s).unwrap()).collect();
            let inputs: Vec<NamespaceInput<'_>> = (0..ns_count)
                .map(|i| NamespaceInput {
                    name: &names[i],
                    source: &sources[i],
                    syntax: &syntaxes[i],
                    aliases: &[],
                    requires: &[],
                })
                .collect();
            let mut host = MacroHost::new();
            let mut warnings = Vec::new();
            WARNING_SORT_ITEMS.with(|items| items.set(0));
            analyze_namespaces_prepared_with_warnings(
                &inputs,
                &mut host,
                options,
                &mut warnings,
                |_, _| Ok(NamespaceResolution::default()),
            )
            .unwrap();
            let sorted_items = WARNING_SORT_ITEMS.with(|items| items.get());
            (warnings, sorted_items)
        };

        let (warnings_small, items_small) = measure(30);
        let (warnings_large, items_large) = measure(60);
        assert_eq!(warnings_small.len(), 150);
        assert_eq!(warnings_large.len(), 300);
        assert_eq!(
            items_small,
            warnings_small.len(),
            "expected a single final sort over {} warnings, got {items_small} sorted items",
            warnings_small.len()
        );
        assert_eq!(
            items_large,
            warnings_large.len(),
            "expected a single final sort over {} warnings, got {items_large} sorted items",
            warnings_large.len()
        );
        // Verify sorted order is preserved across all namespaces and spans.
        for pair in warnings_large.windows(2) {
            let key = |w: &AnalysisWarning| (w.source_index, !w.compile_half, w.span.start);
            assert!(key(&pair[0]) <= key(&pair[1]));
        }
    }
}

#[path = "namespace_publication.rs"]
pub(crate) mod namespace_publication;

type RuntimeStage<'a> = (
    Vec<NodeId>,
    Cow<'a, SyntaxTree>,
    Vec<NodeId>,
    Option<String>,
    bool,
);

/// A namespace's top-level pass and drain ([`NamespaceAnalysis::analyze`]):
/// the value of its body, or the error that stopped it.
#[allow(clippy::too_many_arguments)]
fn namespace_forms<'a>(
    analyzer: &mut Analyzer<'a>,
    input: &NamespaceInput<'a>,
    runtime_roots: &[NodeId],
    runtime_stage: Option<RuntimeStage<'a>>,
    result: bool,
    deferred_time: &mut Option<std::time::Duration>,
    top_level: crate::compile_trace::Span,
    listed: bool,
) -> Result<ExprId, (SourceHalf, AnalysisError)> {
    let source_index = analyzer.source_index;
    {
        // The pass owns its namespace from the start, so a pass that fails,
        // even on its refers below, leaves the namespace in the program, and
        // nothing after the pass looks through every namespace again.
        // Definition snapshots include their own namespace, so analyzing each
        // deferred definition need not insert another copy of its reader data.
        // Whether the program has it already comes from the coordinator's
        // index (`listed`), not from reading every namespace before it.
        debug_assert_eq!(
            listed,
            analyzer
                .program
                .namespaces
                .iter()
                .any(|ns| ns == input.name)
        );
        if !listed {
            analyzer.program.namespaces.push(input.name.into());
        }
        let refers = analyzer.resolution.refers.clone();
        let refer_origins = analyzer.resolution.refer_origins.clone();
        for (idx, (local, namespace, original)) in refers.iter().enumerate() {
            let (err_half, err_span) = refer_origins.get(idx).cloned().unwrap_or_else(|| {
                (
                    SourceHalf::Runtime,
                    input.syntax.nodes[input.syntax.roots[0].0].span.clone(),
                )
            });
            let runtime = if matches!(namespace.as_str(), "cljs.core" | "clojure.core") {
                CoreFnId::resolve(original).is_some()
                    || crate::compiler_names::is_definition_macro(namespace, original)
            } else {
                analyzer
                    .globals
                    .get(&(namespace.clone(), original.clone()))
                    .is_some_and(|g| analyzer.program.globals[g.0].declared)
            };
            let mac = analyzer
                .macro_host
                .resolves_macro(input.name, local, true)
                .map_err(|message| {
                    (
                        err_half,
                        AnalysisError {
                            kind: AnalysisErrorKind::MacroExpansion(message),
                            span: err_span.clone(),
                        },
                    )
                })?;
            if !runtime && !mac {
                return Err((
                    err_half,
                    AnalysisError {
                        kind: AnalysisErrorKind::UnresolvedSymbol(format!(
                            "{namespace}/{original} (:refer does not name a public Var or macro)"
                        )),
                        span: err_span,
                    },
                ));
            }
        }
        let context = if result {
            ExprContext::Return
        } else {
            ExprContext::Discard
        };
        analyzer.program.reader_contexts.insert(
            input.name.into(),
            RuntimeReaderNamespace {
                aliases: input.aliases.to_vec(),
                refers: analyzer.resolution.refers.clone(),
                excludes: analyzer.resolution.excludes.clone(),
                macros: analyzer.macro_host.source_macro_names(input.name),
            }
            .into(),
        );
        let root = if let Some((
            cljc_roots,
            runtime_syntax,
            runtime_discards,
            runtime_source_name,
            runtime_rc,
        )) = runtime_stage
        {
            let has_runtime_forms = runtime_roots.len() > 1;
            let cljc_context = if has_runtime_forms {
                ExprContext::Discard
            } else {
                context
            };
            let cljc_len = analyzer.source.len();
            let cljc_root = analyzer.body(&cljc_roots[1..], 0..cljc_len, cljc_context);
            let cljc_root = analyzer
                .drained_before_failure(cljc_root)
                .map_err(|error| (SourceHalf::CompileTime, error))?;
            let read = analyzer.read_discards_before(cljc_len);
            analyzer
                .drained_before_failure(read)
                .map_err(|error| (SourceHalf::CompileTime, error))?;
            analyzer.refresh_reader_macros();

            // Transition analyzer state to the runtime half of the same namespace.
            if let Some(TwoFileState::Compile {
                compile_path,
                compile_source,
                runtime_path,
                bindings,
            }) = analyzer.two_file.take()
            {
                analyzer.two_file = Some(TwoFileState::Runtime {
                    compile_bindings: std::sync::Arc::new(TwoFileCompileBindings {
                        compile_path,
                        compile_source,
                        runtime_path,
                        bindings,
                    }),
                });
            }
            analyzer.source = input.source;
            analyzer.syntax = runtime_syntax;
            analyzer.discards = runtime_discards;
            analyzer.next_discard = 0;
            analyzer.generated.clear();
            analyzer.spellings.clear();
            analyzer.numbers.clear();
            analyzer.macro_source = None;
            analyzer.reader_view = None;
            analyzer.resolution.source_name = runtime_source_name;
            analyzer.resolution.reader_conditionals = runtime_rc;

            if has_runtime_forms {
                let runtime_root =
                    analyzer.body(&runtime_roots[1..], 0..input.source.len(), context);
                let runtime_root = analyzer
                    .drained_before_failure(runtime_root)
                    .map_err(|error| (SourceHalf::Runtime, error))?;
                let read = analyzer.read_discards_before(input.source.len());
                analyzer
                    .drained_before_failure(read)
                    .map_err(|error| (SourceHalf::Runtime, error))?;
                if cljc_roots.len() > 1 {
                    analyzer.push(
                        ExprKind::Do(vec![cljc_root, runtime_root]),
                        0..input.source.len(),
                        context,
                    )
                } else {
                    runtime_root
                }
            } else {
                let read = analyzer.read_discards_before(input.source.len());
                analyzer
                    .drained_before_failure(read)
                    .map_err(|error| (SourceHalf::Runtime, error))?;
                cljc_root
            }
        } else {
            let root = analyzer.body(&runtime_roots[1..], 0..input.source.len(), context);
            let root = analyzer
                .drained_before_failure(root)
                .map_err(|error| (SourceHalf::Runtime, error))?;
            let read = analyzer.read_discards_before(input.source.len());
            analyzer
                .drained_before_failure(read)
                .map_err(|error| (SourceHalf::Runtime, error))?;
            root
        };
        analyzer.refresh_reader_macros();
        analyzer
            .program
            .namespace_entries
            .insert(root, input.name.into());
        drop(top_level);
        let drained = crate::compile_stats::start(deferred_time.is_some());
        let drain =
            crate::compile_trace::enter(crate::compile_trace::Stage::Drain, source_index, None);
        // The units wait for the namespace's drain point.
        analyzer.dispatch_deferred();
        drop(drain);
        if let Some(time) = deferred_time {
            crate::compile_stats::add(time, drained);
        }
        Ok(root)
    }
}

impl NamespaceAnalysis {
    /// Begin capturing the next namespace's artifact
    /// ([`crate::artifact_capture`]), before its analysis.
    pub(crate) fn begin_capture(
        &mut self,
        warnings: &[AnalysisWarning],
        macro_host: &MacroHost,
    ) -> crate::artifact_capture::CaptureStart {
        crate::artifact_capture::begin(
            &mut self.program,
            self.roots.len(),
            warnings,
            macro_host.session_handle().as_deref(),
        )
    }

    /// Begin capturing what merging the units of source `source_index`
    /// appends ([`Self::finish_bodies`]).
    pub(crate) fn begin_bodies_capture(
        &mut self,
        source_index: usize,
        warnings: &[AnalysisWarning],
        macro_host: &MacroHost,
    ) -> crate::artifact_capture::CaptureStart {
        crate::artifact_capture::begin(
            &mut self.program,
            source_index,
            warnings,
            macro_host.session_handle().as_deref(),
        )
    }

    /// Note where the generated-name allocators stood when the compilation
    /// began, which installation checks artifacts against
    /// ([`crate::generated_names`]).
    pub(crate) fn begin_generated_names(&mut self, from: crate::generated_names::Counters) {
        self.install_index.begin_generated_names(from);
    }
    /// The artifact of the namespace [`Self::analyze`] just completed.
    pub(crate) fn finish_capture(
        &self,
        start: &crate::artifact_capture::CaptureStart,
        input: crate::artifact_capture::CaptureInput<'_>,
        macro_host: &MacroHost,
        warnings: &[AnalysisWarning],
    ) -> Result<crate::namespace_artifact::NamespaceArtifact, String> {
        let root = *self.roots.last().ok_or("no namespace was analyzed")?;
        crate::artifact_capture::finish(
            start,
            crate::artifact_capture::Completed {
                program: &self.program,
                names: &self.globals,
                root,
                source_index: self.roots.len() - 1,
                warnings,
            },
            input,
            macro_host,
        )
    }

    /// Capture into `artifact`, the first part of a namespace's artifact
    /// begun at `top`, what the merge of its units, begun at `start`, just
    /// appended ([`crate::artifact_capture::finish_bodies`]).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn finish_bodies(
        &self,
        artifact: &mut crate::namespace_artifact::NamespaceArtifact,
        top: &crate::artifact_capture::CaptureStart,
        start: &crate::artifact_capture::CaptureStart,
        merged: &Merged,
        units: std::ops::Range<usize>,
        registrations_end: usize,
        macro_host: &MacroHost,
        warnings: &[AnalysisWarning],
        work: crate::macro_host::WorkStart,
    ) -> Result<(), String> {
        crate::artifact_capture::finish_bodies(
            artifact,
            top,
            start,
            crate::artifact_capture::Completed {
                program: &self.program,
                names: &self.globals,
                root: ExprId(0),
                source_index: merged.source_index,
                warnings,
            },
            merged,
            units,
            registrations_end,
            macro_host,
            work,
        )
    }

    /// Install the next source from its artifact in place of analyzing it
    /// ([`crate::artifact_install`]): what [`Self::analyze`] would have
    /// added to the program, the macro host and the compilation session,
    /// at the same source index, without reading the source or executing a
    /// macro. An artifact that does not fit the program is refused before
    /// anything changes, and the caller analyzes the source instead; one
    /// whose declarations fail to register, or whose compilation is
    /// cancelled while it installs, fails the namespace. Its warnings wait
    /// for its drain point, as an analyzed namespace's do, which reports
    /// them all, or those an analysis failing at the same unit would have
    /// (light-cljs-395).
    pub(crate) fn install(
        &mut self,
        artifact: &crate::namespace_artifact::NamespaceArtifact,
        source: &crate::artifact_install::InstallSource<'_>,
        macro_host: &mut MacroHost,
    ) -> Result<(), crate::artifact_install::InstallError> {
        let mut warnings = Vec::new();
        let first_expr = self.program.exprs.len();
        let first_lazy = self.program.lazy_targets.len();
        let first_unit = macro_host.session_handle().map_or(0, |s| s.next_unit());
        let source_index = self.roots.len();
        let root = crate::artifact_install::install(
            crate::artifact_install::Target {
                program: &mut self.program,
                names: &mut self.globals,
                index: &mut self.install_index,
                source_index: self.roots.len(),
                warnings: &mut warnings,
            },
            artifact,
            source,
            macro_host,
        )?;
        // Its bodies' lazy references are read at its drain point.
        self.last_lazy = self.lazy_namespaces_since(first_lazy);
        self.roots.push(root);
        self.requires.push(artifact.declarations.requires.clone());
        self.pending.push_back(Pending::Installed {
            artifact: Box::new(artifact.bodies_only()),
            top: crate::artifact_install::InstalledTop {
                exprs: first_expr,
                first_unit,
            },
            source_index,
            exprs: first_expr..self.program.exprs.len(),
            warnings,
        });
        Ok(())
    }

    /// Consuming counterpart of [`Self::install`] for freshly decoded cache
    /// artifacts that already passed [`NamespaceArtifact::validate_with_depth`],
    /// skipping redundant validation and moving `bodies` without cloning.
    pub(crate) fn install_validated(
        &mut self,
        mut artifact: crate::namespace_artifact::NamespaceArtifact,
        source: &crate::artifact_install::InstallSource<'_>,
        macro_host: &mut MacroHost,
    ) -> Result<(), crate::artifact_install::InstallError> {
        let mut warnings = Vec::new();
        let first_expr = self.program.exprs.len();
        let first_lazy = self.program.lazy_targets.len();
        let first_unit = macro_host.session_handle().map_or(0, |s| s.next_unit());
        let source_index = self.roots.len();
        let root = crate::artifact_install::install_validated(
            crate::artifact_install::Target {
                program: &mut self.program,
                names: &mut self.globals,
                index: &mut self.install_index,
                source_index: self.roots.len(),
                warnings: &mut warnings,
            },
            &mut artifact,
            source,
            macro_host,
        )?;
        // Its bodies' lazy references are read at its drain point.
        self.last_lazy = self.lazy_namespaces_since(first_lazy);
        self.roots.push(root);
        self.requires
            .push(std::mem::take(&mut artifact.declarations.requires));
        self.pending.push_back(Pending::Installed {
            artifact: Box::new(artifact.into_bodies_only()),
            top: crate::artifact_install::InstalledTop {
                exprs: first_expr,
                first_unit,
            },
            source_index,
            exprs: first_expr..self.program.exprs.len(),
            warnings,
        });
        Ok(())
    }

    pub(crate) fn set_defer_registry(&mut self, defer: bool) {
        self.install_index.set_defer_registry(defer);
    }

    pub(crate) fn flush_deferred_registry(&mut self, macro_host: &MacroHost) -> Result<(), String> {
        self.install_index
            .flush_deferred_registry(&self.program, macro_host)
    }

    /// Check the lazy targets and close the program. Its root runs every
    /// source in order. Only expression evaluation needs a result. When
    /// sources reached only through lazy references follow the entry, the
    /// entry's last form stores its value in the [`ENTRY_VALUE`] global and
    /// the root returns that global after those sources have run, so they run
    /// after the namespace that loads them, as a chunk would.
    pub(crate) fn finish(
        self,
        entry: usize,
        evaluate: bool,
        macro_host: &MacroHost,
    ) -> Result<Program, (usize, SourceHalf, AnalysisError)> {
        let Self {
            mut program,
            mut roots,
            requires,
            ..
        } = self;
        let index = program
            .namespaces
            .iter()
            .enumerate()
            .map(|(index, name)| (name.as_str(), index))
            .collect::<HashMap<_, _>>();
        // Every site's target first, then the type every site constructs.
        for check in [lazy_target_error, loadable_type_error] {
            for target in &program.lazy_targets {
                if let Some(message) = check(&program, &index, target) {
                    let site = &program.exprs[target.site.0];
                    let half = if site.compile_half {
                        SourceHalf::CompileTime
                    } else {
                        SourceHalf::Runtime
                    };
                    return Err((
                        site.source_index,
                        half,
                        AnalysisError {
                            kind: AnalysisErrorKind::LazyTarget(message),
                            span: site.span.clone(),
                        },
                    ));
                }
            }
        }
        // `cljs.core` and host namespaces have no source.
        program.namespace_requires = requires
            .iter()
            .map(|names| {
                names
                    .iter()
                    .filter_map(|name| index.get(name.as_str()).copied())
                    .collect()
            })
            .collect();
        program.namespace_lazy_only = (0..roots.len()).map(|source| source > entry).collect();
        if evaluate && entry + 1 < roots.len() {
            let value = entry_value(&mut program, roots[entry], entry);
            roots.push(value);
        }
        program.compilation_uses = macro_host
            .session_handle()
            .map_or_else(Vec::new, |s| s.compilation_uses());
        program.root = ExprId(program.exprs.len());
        program.exprs.push(Expr {
            kind: ExprKind::Do(roots),
            span: 0..0,
            context: ExprContext::Return,
            source_index: 0,
            compile_half: false,
        });
        Ok(program)
    }
}

/// Why lazy target `target` cannot load, given the source index of each
/// namespace of the program: its namespace is missing, or its Var undefined.
fn lazy_target_error(
    program: &Program,
    index: &HashMap<&str, usize>,
    target: &LazyTarget,
) -> Option<String> {
    let namespace = &program.lazy_namespaces[target.namespace];
    if !index.contains_key(namespace.as_str()) {
        Some(format!("lazy target namespace {namespace} not found"))
    } else if let Some(global) = target.global
        && !program.globals[global.0].declared
    {
        Some(format!(
            "lazy target {namespace}/{} is not defined",
            program.globals[global.0].name
        ))
    } else {
        None
    }
}

/// Why the site of `target` cannot construct its `light.lazy/Loadable` when
/// its source runs: `light.lazy` does not run first, or does not define the
/// type. The loader requires `light.lazy` for a source that spells
/// `light.lazy/loadable`; a site a macro writes in a namespace that does not
/// needs the require there.
fn loadable_type_error(
    program: &Program,
    index: &HashMap<&str, usize>,
    target: &LazyTarget,
) -> Option<String> {
    let site = &program.exprs[target.site.0];
    let ExprKind::Loadable { class, .. } = site.kind else {
        unreachable!("a lazy target's site is a loadable")
    };
    let ExprKind::Global(loadable_type) = program.exprs[class.0].kind else {
        unreachable!("a loadable reads its type")
    };
    if index
        .get(LAZY_NAMESPACE)
        .is_none_or(|lazy| *lazy >= site.source_index)
    {
        let namespace = program
            .namespaces
            .get(site.source_index)
            .map_or("its namespace", String::as_str);
        Some(format!(
            "light.lazy/loadable needs {LAZY_NAMESPACE} loaded before {namespace}: require it there"
        ))
    } else if !program.globals[loadable_type.0].declared {
        Some(format!("{LAZY_NAMESPACE}/Loadable is not defined"))
    } else {
        None
    }
}

/// Make the last form of the entry namespace's body `root` store its value in
/// a new [`ENTRY_VALUE`] global, and return a read of that global (or `nil`
/// for an empty body) for the end of the program.
fn entry_value(program: &mut Program, root: ExprId, entry: usize) -> ExprId {
    let push = |program: &mut Program, kind, span: Span, context| {
        program.exprs.push(Expr {
            kind,
            span,
            context,
            source_index: entry,
            compile_half: false,
        });
        ExprId(program.exprs.len() - 1)
    };
    // The last top-level form, inside any `do` forms that end the body.
    let mut body = root;
    while let ExprKind::Do(items) = &program.exprs[body.0].kind
        && let Some(&last) = items.last()
        && matches!(&program.exprs[last.0].kind, ExprKind::Do(inner) if !inner.is_empty())
    {
        body = last;
    }
    let ExprKind::Do(items) = &program.exprs[body.0].kind else {
        unreachable!("a namespace body is a do")
    };
    let Some(&last) = items.last() else {
        return push(program, ExprKind::Nil, 0..0, ExprContext::Return);
    };
    let span = program.exprs[last.0].span.clone();
    let global = GlobalId(program.globals.len());
    program.globals.push(GlobalBinding {
        type_descriptor: false,
        declared: false,
        unbound: false,
        constant: false,
        boolean_tag: false,
        define: false,
        metadata: None,
        namespace: program.namespaces[entry].clone(),
        name: ENTRY_VALUE.into(),
        span: span.clone(),
        source_index: entry,
    });
    let target = push(
        program,
        ExprKind::Global(global),
        span.clone(),
        ExprContext::Value,
    );
    let store = push(
        program,
        ExprKind::SetGlobal {
            target,
            value: last,
        },
        span.clone(),
        ExprContext::Discard,
    );
    let ExprKind::Do(items) = &mut program.exprs[body.0].kind else {
        unreachable!()
    };
    *items.last_mut().unwrap() = store;
    push(program, ExprKind::Global(global), span, ExprContext::Return)
}

const DIAGNOSTIC_NUMBER: u8 = 1;
const DIAGNOSTIC_STRING: u8 = 2;
const DIAGNOSTIC_BOOLEAN: u8 = 4;
const DIAGNOSTIC_OBJECT: u8 = 8;
const DIAGNOSTIC_ARRAY: u8 = 16;
const DIAGNOSTIC_NIL: u8 = 32;
const DIAGNOSTIC_ANY: u8 = 128;

fn diagnostic_type_name(kind: u8) -> String {
    if kind & DIAGNOSTIC_ANY != 0 || kind == 0 {
        return "any".into();
    }
    let names = [
        (DIAGNOSTIC_ARRAY, "array"),
        (DIAGNOSTIC_BOOLEAN, "boolean"),
        (DIAGNOSTIC_NIL, "clj-nil"),
        (DIAGNOSTIC_NUMBER, "number"),
        (DIAGNOSTIC_OBJECT, "object"),
        (DIAGNOSTIC_STRING, "string"),
    ]
    .into_iter()
    .filter_map(|(bit, name)| (kind & bit != 0).then_some(name))
    .collect::<Vec<_>>();
    if names.len() == 1 {
        names[0].into()
    } else {
        format!("#{{{}}}", names.join(" "))
    }
}

fn diagnostic_type(
    program: &Program,
    id: ExprId,
    locals: &HashMap<LocalId, u8>,
    depth: usize,
) -> u8 {
    if depth > 128 {
        return DIAGNOSTIC_ANY;
    }
    let infer = |id| diagnostic_type(program, id, locals, depth + 1);
    match &program.exprs[id.0].kind {
        ExprKind::Number(_) => DIAGNOSTIC_NUMBER,
        ExprKind::String(_) => DIAGNOSTIC_STRING,
        ExprKind::Bool(_) | ExprKind::BooleanHint(_) | ExprKind::InstanceOf { .. } => {
            DIAGNOSTIC_BOOLEAN
        }
        ExprKind::Nil => DIAGNOSTIC_NIL,
        ExprKind::Local(local) => *locals.get(local).unwrap_or(&DIAGNOSTIC_ANY),
        ExprKind::WithMeta { value, .. } => infer(*value),
        ExprKind::Let { body, .. }
        | ExprKind::LetFn { body, .. }
        | ExprKind::Loop { body, .. }
        | ExprKind::ThisAs { body, .. } => infer(*body),
        ExprKind::Do(items) => items.last().map(|&id| infer(id)).unwrap_or(DIAGNOSTIC_NIL),
        ExprKind::If { yes, no, .. } => infer(*yes) | infer(*no),
        ExprKind::Throw(_) | ExprKind::Recur { .. } => 0,
        ExprKind::Try { body, catches, .. } => catches
            .iter()
            .fold(infer(*body), |types, clause| types | infer(clause.body)),
        ExprKind::Call { callee, .. } => match program.exprs[callee.0].kind {
            ExprKind::CoreFn(
                CoreFnId::Add
                | CoreFnId::Subtract
                | CoreFnId::Multiply
                | CoreFnId::Divide
                | CoreFnId::Inc
                | CoreFnId::Dec
                | CoreFnId::Count,
            ) => DIAGNOSTIC_NUMBER,
            ExprKind::CoreFn(CoreFnId::Array | CoreFnId::IntoArray) => DIAGNOSTIC_ARRAY,
            ExprKind::CoreFn(CoreFnId::JsObj) => DIAGNOSTIC_OBJECT,
            _ => DIAGNOSTIC_ANY,
        },
        ExprKind::JsTemplate { segments, .. }
            if segments == &["({})"]
                || (segments.first().is_some_and(|value| value == "({")
                    && segments.last().is_some_and(|value| value == "})")) =>
        {
            DIAGNOSTIC_OBJECT
        }
        _ => DIAGNOSTIC_ANY,
    }
}

impl Analyzer<'_> {
    fn metadata_value(&self, metadata: ExprId, key: &str) -> Option<ExprId> {
        let ExprKind::Map(entries) = &self.program.exprs[metadata.0].kind else {
            return None;
        };
        entries.as_chunks::<2>().0.iter().find_map(|pair| {
            let ExprKind::Keyword(name) = self.program.exprs[pair[0].0].kind else {
                return None;
            };
            let literal = &self.program.named_literals[name.0];
            (literal.namespace.is_none()
                && String::from_utf16_lossy(&self.program.strings[literal.name.0]) == key)
                .then_some(pair[1])
        })
    }

    fn datum_text(&self, value: ExprId) -> String {
        match &self.program.exprs[value.0].kind {
            ExprKind::Symbol(name) | ExprKind::Keyword(name) => {
                let literal = &self.program.named_literals[name.0];
                let namespace = literal
                    .namespace
                    .map(|id| format!("{}/", String::from_utf16_lossy(&self.program.strings[id.0])))
                    .unwrap_or_default();
                let prefix = if matches!(self.program.exprs[value.0].kind, ExprKind::Keyword(_)) {
                    ":"
                } else {
                    ""
                };
                format!(
                    "{prefix}{namespace}{}",
                    String::from_utf16_lossy(&self.program.strings[literal.name.0])
                )
            }
            ExprKind::Vector(items) | ExprKind::List(items) => {
                let (start, end) =
                    if matches!(self.program.exprs[value.0].kind, ExprKind::Vector(_)) {
                        ('[', ']')
                    } else {
                        ('(', ')')
                    };
                format!(
                    "{start}{}{end}",
                    items
                        .iter()
                        .map(|&id| self.datum_text(id))
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            }
            ExprKind::WithMeta { value, .. } => self.datum_text(*value),
            ExprKind::Bool(value) => value.to_string(),
            ExprKind::Nil => "nil".into(),
            _ => "?".into(),
        }
    }

    fn check_private_var(&mut self, node: NodeId, global: GlobalId) {
        let binding = &self.program.globals[global.0];
        if !self.resolving_var
            && binding.namespace != self.namespace
            && binding
                .metadata
                .and_then(|m| self.metadata_value(m, "private"))
                .is_some_and(|id| matches!(self.program.exprs[id.0].kind, ExprKind::Bool(true)))
        {
            self.warn(
                node,
                "private-var-access",
                format!("var: {}/{} is not public", binding.namespace, binding.name),
            );
        }
    }

    fn collect_expression_warnings(&mut self, prior_arities: Option<&mut DiagnosticArities>) {
        let all = self.first_expr..self.program.exprs.len();
        let declarations = if self.deferred_unit || prior_arities.is_some() {
            all.clone()
        } else {
            0..self.program.exprs.len()
        };
        let mut local_arities = DiagnosticArities::new();
        expression_warnings(
            &self.program,
            &[all],
            &[declarations],
            self.source_index,
            &self.checked_array_exprs,
            prior_arities.unwrap_or(&mut local_arities),
            self.warnings,
            0,
            0,
        );
        sort_warnings(self.warnings);
    }

    /// Whether forms generated by a macro nest deeper than analysis allows,
    /// noting the depth checked for the namespace's accounting.
    fn generated_nesting_exceeded(&self) -> bool {
        if self.macro_depth == 0 {
            return false;
        }
        crate::macro_host::WorkMarks::note(
            &self.macro_host.engine.work.analysis_depth,
            self.analysis_depth + 1,
        );
        self.analysis_depth >= crate::macro_host::GENERATED_NESTING_LIMIT
    }

    /// Whether expanding at `depth` exceeds the expansion depth limit,
    /// noting the depth checked for the namespace's accounting.
    fn expansion_depth_exceeded(&self, depth: usize) -> bool {
        crate::macro_host::WorkMarks::note(&self.macro_host.engine.work.macro_depth, depth + 1);
        depth >= self.macro_host.limits.expansion_depth.min(64)
    }

    fn active_half(&self) -> SourceHalf {
        match &self.two_file {
            Some(TwoFileState::Compile { .. } | TwoFileState::DeferredCompile { .. }) => {
                SourceHalf::CompileTime
            }
            _ => SourceHalf::Runtime,
        }
    }

    /// For a two-file namespace, record a binding defined in the compile-time
    /// `.cljc` half, or check a binding defined in the runtime half against
    /// those from the compile-time half. A single-file namespace (`two_file`
    /// is `None`) returns immediately with no allocation or work.
    fn record_or_check_two_file_binding(
        &mut self,
        node: NodeId,
        name: &str,
        kind: crate::macro_host::SourceBindingKind,
    ) -> Result<(), AnalysisError> {
        if self.two_file.is_none() {
            return Ok(());
        }
        let span = self
            .generated
            .get(node.0)
            .and_then(Option::as_ref)
            .map(|form| form.span().bytes())
            .unwrap_or_else(|| self.syntax.nodes[node.0].span.clone());
        if let Some(TwoFileState::Compile { bindings, .. }) = &mut self.two_file {
            // Preserve the first definition's span in the compile-time half.
            // A same-half phase conflict (Var <-> macro) is still reported by
            // `macro_host.register_source_binding`.
            if !bindings
                .get(name)
                .is_some_and(|(prev_kind, _)| *prev_kind != kind)
            {
                bindings.entry(name.to_owned()).or_insert((kind, span));
            }
            return Ok(());
        }
        let conflict = if let Some(TwoFileState::Runtime { compile_bindings }) = &self.two_file {
            compile_bindings
                .bindings
                .get(name)
                .map(|(prev_kind, prev_span)| {
                    let (l1, c1) = crate::LineIndex::new(&compile_bindings.compile_source)
                        .line_column(prev_span.start)
                        .unwrap_or((1, 1));
                    (
                        *prev_kind,
                        compile_bindings.compile_path.clone(),
                        l1,
                        c1,
                        compile_bindings.runtime_path.clone(),
                    )
                })
        } else {
            None
        };
        if let Some((prev_kind, compile_path, l1, c1, runtime_path)) = conflict {
            let (l2, c2) = self
                .generated
                .get(node.0)
                .and_then(Option::as_ref)
                .and_then(|form| {
                    let s = form.span();
                    s.source().line_column(s.bytes().start)
                })
                .or_else(|| self.source_line_column(span.start))
                .unwrap_or((1, 1));
            let kind = if prev_kind == kind {
                AnalysisErrorKind::DuplicateDefinition(format!(
                    "{}/{name} is defined in both halves: at {compile_path}:{l1}:{c1} and at {runtime_path}:{l2}:{c2}",
                    self.namespace
                ))
            } else {
                AnalysisErrorKind::MacroExpansion(format!(
                    "binding {}/{name} cannot change between an ordinary Var and a compile-time macro; use distinct names for the two phases (at {compile_path}:{l1}:{c1} and at {runtime_path}:{l2}:{c2})",
                    self.namespace
                ))
            };
            return Err(AnalysisError { kind, span });
        }
        Ok(())
    }

    fn warn(&mut self, node: NodeId, kind: &'static str, message: String) {
        self.warnings.push(AnalysisWarning {
            kind,
            message,
            span: self.syntax.nodes[node.0].span.clone(),
            source_index: self.source_index,
            file: None,
            line_column: None,
            compile_half: self.active_half() == SourceHalf::CompileTime,
        });
    }
    fn push(&mut self, kind: ExprKind, span: Span, context: ExprContext) -> ExprId {
        // A macro may construct mutation operators and core names without
        // spelling either in source. Publish each resolved write as it is
        // analyzed, before later factories lose access to this unit's IR.
        let id = ExprId(self.program.exprs.len());
        if !self.unchecked_arrays
            && (self.options.checked_arrays || self.options.array_checks != CheckedArrays::Off)
            && matches!(kind, ExprKind::JsIndex { .. } | ExprKind::SetGlobal { .. })
        {
            self.checked_array_exprs.insert(id);
        }
        self.program.exprs.push(Expr {
            kind,
            span,
            context,
            source_index: self.source_index,
            compile_half: self.active_half() == SourceHalf::CompileTime,
        });
        id
    }

    fn error(&self, node: NodeId, kind: AnalysisErrorKind) -> AnalysisError {
        AnalysisError {
            kind,
            span: self.syntax.nodes[node.0].span.clone(),
        }
    }

    fn spelling(&self, node: NodeId) -> &str {
        self.spellings
            .get(node.0)
            .and_then(Option::as_deref)
            .unwrap_or_else(|| &self.source[self.syntax.nodes[node.0].span.clone()])
    }

    fn lookup(&self, name: &str) -> Option<LocalId> {
        self.env
            .scopes
            .iter()
            .rev()
            .flat_map(|scope| scope.iter().rev())
            .copied()
            .find(|id| self.program.locals[id.0].name == name)
    }

    fn binding_name(&self, node: NodeId) -> Result<&str, AnalysisError> {
        self.validate_symbol(node)?;
        let name = self.spelling(node);
        if !matches!(self.syntax.nodes[node.0].kind, NodeKind::Symbol)
            || (name != "/" && name.contains('/'))
            || name.contains('.')
            || name == "&"
        {
            return Err(self.error(node, AnalysisErrorKind::InvalidBinding));
        }
        Ok(name)
    }

    fn bind(&mut self, node: NodeId) -> Result<LocalId, AnalysisError> {
        let name = self.binding_name(node)?.to_owned();
        let id = LocalId(self.program.locals.len());
        self.program.locals.push(LocalBinding {
            name,
            span: self.syntax.nodes[node.0].span.clone(),
            source_index: self.source_index,
        });
        self.env.scopes.last_mut().expect("binding scope").push(id);
        Ok(id)
    }

    fn form(&mut self, id: NodeId, context: ExprContext) -> Result<ExprId, AnalysisError> {
        // A macro-free unit's polls are charged where the unit is.
        if !crate::macro_host::record_poll(|| self.syntax.nodes[id.0].span.clone())
            && let Some(engine) = self.engine
        {
            engine
                .control()
                .poll()
                .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e.to_string())))?;
        }
        if self.generated_nesting_exceeded() {
            return Err(self.error(
                id,
                AnalysisErrorKind::MacroExpansion(
                    "generated runtime form nesting limit exceeded".into(),
                ),
            ));
        }
        self.analysis_depth += 1;
        let previous_top_level = self.top_level;
        let allows_declarations = match &self.syntax.nodes[id.0].kind {
            NodeKind::Collection {
                kind: CollectionKind::List,
                children,
            } => children.first().is_some_and(|id| {
                let name = self.spelling(*id);
                matches!(
                    name,
                    "do" | "def"
                        | "defonce"
                        | "declare"
                        | "goog-define"
                        | "cljs.core/def"
                        | "cljs.core/defonce"
                        | "cljs.core/goog-define"
                        | "cljs.core/declare"
                        | "defmacro"
                        | "cljs.core/defmacro"
                        | "clojure.core/defmacro"
                ) || matches!(
                    name.rsplit('/').next(),
                    Some(
                        "defprotocol" | "deftype" | "defrecord" | "extend-type" | "extend-protocol"
                    )
                ) || (self.lookup(name).is_none()
                    && (self.macro_host.has_javascript_macro(self.namespace, name)
                        || self
                            .macro_host
                            .macro_name(
                                self.namespace,
                                name,
                                self.globals
                                    .get(&(self.namespace.into(), name.into()))
                                    .is_some_and(|g| self.program.globals[g.0].declared)
                                    || self
                                        .resolution
                                        .excludes
                                        .iter()
                                        .any(|excluded| excluded == name),
                            )
                            .is_some()))
            }),
            _ => false,
        };
        self.top_level &= allows_declarations;
        let result = self.form_inner(id, context);
        self.top_level = previous_top_level;
        self.analysis_depth -= 1;
        if previous_top_level && !allows_declarations && self.macro_host.defers_source_units() {
            result.and_then(|expr| self.catalog_definition_group(id, expr))
        } else {
            result
        }
    }

    // Value-use context and legal recurrence are independent: a discarded loop
    // can recur, but a returning IIFE inside an argument cannot recur outward.
    fn non_tail_form(&mut self, id: NodeId, context: ExprContext) -> Result<ExprId, AnalysisError> {
        let previous = self.recur_target.take();
        let result = self.form(id, context);
        self.recur_target = previous;
        result
    }

    fn new_recur_target(&mut self, params: Vec<LocalId>, protocol_impl: bool) -> RecurTargetId {
        let id = RecurTargetId(self.program.recur_targets.len());
        self.program.recur_targets.push(RecurTarget {
            params,
            protocol_impl,
            receiver_from_this: protocol_impl,
            used: false,
            argument_slots: Vec::new(),
        });
        id
    }

    fn recur_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let target = self
            .recur_target
            .ok_or_else(|| self.error(id, AnalysisErrorKind::InvalidForm("Can't recur here")))?;
        let frame = &self.program.recur_targets[target.0];
        let implicit_receiver = frame.protocol_impl && args.len() + 1 == frame.params.len();
        if args.len() + usize::from(implicit_receiver) != frame.params.len() {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("recur argument count mismatch"),
            ));
        }
        let mut values = Vec::with_capacity(frame.params.len());
        if implicit_receiver {
            values.push(self.push(
                ExprKind::Nil,
                self.syntax.nodes[id.0].span.clone(),
                ExprContext::Value,
            ));
        }
        for &arg in args {
            values.push(self.non_tail_form(arg, ExprContext::Value)?);
        }
        self.program.recur_targets[target.0].used = true;
        Ok(self.push(
            ExprKind::Recur {
                target,
                args: values,
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn form_inner(&mut self, id: NodeId, context: ExprContext) -> Result<ExprId, AnalysisError> {
        let node = self.syntax.nodes[id.0].clone();
        if self.generated.get(id.0).and_then(Option::as_ref).is_none() {
            self.read_discards_before(node.span.start)?;
        }
        if self.needs_reader(id) {
            let expanded = self.expand_reader(id)?;
            return self.form(expanded, context);
        }
        if let Some(form) = self.generated.get(id.0).and_then(Option::as_ref).cloned()
            && let DatumView::CompilerLiteral(kind) = form.data().inspect()
        {
            return self.reader_literal(&form, kind, context, false);
        }
        // Keep literal/collection lowering temporaries off every recursive list
        // frame, including in unoptimized builds on the default thread stack.
        if let NodeKind::Collection {
            kind: CollectionKind::List,
            children,
        } = &node.kind
        {
            let value = self.list(id, children, context)?;
            return if matches!(
                self.program.exprs[value.0].kind,
                ExprKind::Fn { .. } | ExprKind::Reify { .. }
            ) {
                self.attach_metadata(id, value, context, false)
            } else {
                Ok(value)
            };
        }
        self.value_form(id, &node, context)
    }

    fn value_form(
        &mut self,
        id: NodeId,
        node: &crate::parser::Node,
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let kind = match &node.kind {
            NodeKind::Nil => ExprKind::Nil,
            NodeKind::Boolean(value) => ExprKind::Bool(*value),
            NodeKind::Number(kind) => {
                let value = self
                    .numbers
                    .get(id.0)
                    .copied()
                    .flatten()
                    .unwrap_or_else(|| number(self.spelling(id), *kind))
                    .ok_or_else(|| {
                        let literal = self.spelling(id);
                        let message = if *kind == NumberKind::Ratio {
                            format!(
                                "non-integral ratio literal {literal} is not a valid ClojureScript constant"
                            )
                        } else {
                            format!("number literal {literal} is not a valid ClojureScript constant")
                        };
                        self.error(id, AnalysisErrorKind::NumberOutOfRange(message))
                    })?;
                ExprKind::Number(value)
            }
            NodeKind::Character(value) => {
                ExprKind::String(self.own_string(value.encode_utf16(&mut [0; 2]).to_vec()))
            }
            NodeKind::SymbolicValue(value) => ExprKind::Number(match value {
                crate::SymbolicValue::Infinity => f64::INFINITY,
                crate::SymbolicValue::NegativeInfinity => f64::NEG_INFINITY,
                crate::SymbolicValue::NaN => f64::NAN,
            }),
            NodeKind::String(value) => {
                let id = StringId(self.program.strings.len());
                self.program.strings.push(value.to_utf16(self.source));
                ExprKind::String(id)
            }
            NodeKind::Keyword { auto_resolve } => self.keyword(id, *auto_resolve)?,
            NodeKind::Collection {
                kind: CollectionKind::Vector,
                children,
            } => ExprKind::Vector(
                children
                    .iter()
                    .map(|&child| self.non_tail_form(child, ExprContext::Value))
                    .collect::<Result<_, _>>()?,
            ),
            NodeKind::Collection {
                kind: CollectionKind::Map,
                children,
            } => {
                self.check_map_keys(children)?;
                let direct = children.len() <= 16
                    && self
                        .source_constant_collision(children.iter().step_by(2).copied(), false)?;
                let ordered = self.source_map_order(id, children)?;
                // Hash map lowering analyzes all keys before values as well:
                // demanded expansion effects follow the same two groups.
                let items = if ordered.len() > 16 {
                    let keys = ordered
                        .iter()
                        .step_by(2)
                        .map(|&child| self.non_tail_form(child, ExprContext::Value))
                        .collect::<Result<Vec<_>, _>>()?;
                    let values = ordered
                        .iter()
                        .skip(1)
                        .step_by(2)
                        .map(|&child| self.non_tail_form(child, ExprContext::Value))
                        .collect::<Result<Vec<_>, _>>()?;
                    keys.into_iter()
                        .zip(values)
                        .flat_map(|(key, value)| [key, value])
                        .collect()
                } else {
                    ordered
                        .iter()
                        .map(|&child| self.non_tail_form(child, ExprContext::Value))
                        .collect::<Result<_, _>>()?
                };
                if direct {
                    ExprKind::LiteralMap(items)
                } else {
                    ExprKind::Map(items)
                }
            }
            NodeKind::Collection {
                kind: CollectionKind::Set,
                children,
            } => {
                self.check_set_members(children, false)?;
                let direct = self.source_constant_collision(children.iter().copied(), false)?;
                let ordered = self.source_set_order(id, children)?;
                let items = ordered
                    .iter()
                    .map(|&child| self.non_tail_form(child, ExprContext::Value))
                    .collect::<Result<_, _>>()?;
                if direct {
                    ExprKind::LiteralSet(items)
                } else {
                    ExprKind::Set(items)
                }
            }
            NodeKind::Symbol => {
                self.validate_symbol(id)?;
                let name = self.spelling(id).to_owned();
                let value = self.resolve(id, &name)?;
                let hinted = matches!(value, ExprKind::Global(g) if self.program.globals[g.0].boolean_tag)
                    || self.metadata_is(id, "tag", "boolean");
                if hinted {
                    let value = self.push(value, node.span.clone(), context);
                    ExprKind::BooleanHint(value)
                } else {
                    value
                }
            }
            NodeKind::Prefix {
                kind: PrefixKind::Quote,
                form,
            } => {
                return self.datum(*form, context);
            }
            other => {
                let description = match other {
                    NodeKind::Number(NumberKind::BigInteger) => "big integers",
                    NodeKind::Number(NumberKind::Decimal) => "decimal literals",
                    NodeKind::Number(NumberKind::Ratio) => "ratios",
                    NodeKind::Character(_) => "characters",
                    NodeKind::SymbolicValue(_) => "symbolic numbers",
                    NodeKind::Regex => "regular expressions",
                    NodeKind::Collection { .. } => {
                        "collection literals or anonymous reader functions"
                    }
                    NodeKind::Prefix { .. } => "reader prefixes (including quote)",
                    NodeKind::Metadata { .. } => "metadata",
                    NodeKind::Tagged { .. } => "tagged literals",
                    NodeKind::Conditional { .. } => "reader conditionals",
                    NodeKind::NamespacedMap { .. } => "namespaced maps",
                    NodeKind::ReadEval { .. } => "reader evaluation",
                    NodeKind::Argument { .. } => "anonymous reader function arguments",
                    _ => unreachable!(),
                };
                return Err(self.error(id, AnalysisErrorKind::Unsupported(description.into())));
            }
        };
        let value = self.push(kind, node.span.clone(), context);
        if matches!(
            node.kind,
            NodeKind::Collection {
                kind: CollectionKind::Vector | CollectionKind::Map | CollectionKind::Set,
                ..
            }
        ) {
            return self.attach_metadata(id, value, context, false);
        }
        Ok(value)
    }

    fn list(
        &mut self,
        id: NodeId,
        children: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&operator, args)) = children.split_first() else {
            return Ok(self.push(
                ExprKind::List(vec![]),
                self.syntax.nodes[id.0].span.clone(),
                context,
            ));
        };
        if matches!(self.syntax.nodes[operator.0].kind, NodeKind::Nil) {
            return Err(self.error(operator, AnalysisErrorKind::InvalidForm("cannot call nil")));
        }
        if matches!(self.syntax.nodes[operator.0].kind, NodeKind::Keyword { .. })
            && !(1..=2).contains(&args.len())
        {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm(
                    "literal keyword calls require one or two arguments",
                ),
            ));
        }
        // Binding forms must be recognized before their children are analyzed.
        if matches!(self.syntax.nodes[operator.0].kind, NodeKind::Symbol) {
            self.validate_symbol(operator)?;
            let operator_name = self.spelling(operator).to_owned();
            if let Some((qualifier, "loadable")) = operator_name.split_once('/')
                && self.alias_target(qualifier) == LAZY_NAMESPACE
            {
                return self.loadable_form(id, args, context);
            }
            if let Some((qualifier, "loadable-type")) = operator_name.split_once('/')
                && self.alias_target(qualifier) == LAZY_NAMESPACE
            {
                if !args.is_empty() {
                    return Err(self.error(
                        id,
                        AnalysisErrorKind::InvalidForm(
                            "light.lazy/loadable-type takes no arguments",
                        ),
                    ));
                }
                let span = self.syntax.nodes[id.0].span.clone();
                return Ok(self.push(ExprKind::LoadableType, span, context));
            }
            let imported_intrinsic = self
                .macro_host
                .definition_macro(self.namespace, &operator_name)
                .or_else(|| {
                    self.resolution
                        .refers
                        .iter()
                        .find(|(local, ns, name)| {
                            local == &operator_name
                                && crate::compiler_names::is_definition_macro(ns, name)
                        })
                        .map(|(_, _, name)| name.clone())
                });
            let intrinsic = match operator_name.split_once('/') {
                Some((qualifier, name))
                    if matches!(qualifier, "cljs.core" | "clojure.core")
                        || self.aliases.iter().any(|(alias, target)| {
                            alias == qualifier
                                && matches!(target.as_str(), "cljs.core" | "clojure.core")
                        }) =>
                {
                    name
                }
                _ => imported_intrinsic.as_deref().unwrap_or(&operator_name),
            };
            let shadowed = !operator_name.contains('/')
                && (self
                    .macro_host
                    .has_source_value(self.namespace, &operator_name)
                    || self
                        .globals
                        .get(&(self.namespace.into(), operator_name.clone()))
                        .is_some_and(|g| self.program.globals[g.0].declared)
                    || (imported_intrinsic.is_none()
                        && self.resolution.excludes.contains(&operator_name))
                    || self.resolution.refers.iter().any(|(name, _, _)| {
                        name == &operator_name && imported_intrinsic.is_none()
                    }));
            if !shadowed
                && self.lookup(&operator_name).is_none()
                && let Some(value) =
                    self.intrinsic_form(id, operator, args, context, intrinsic, &operator_name)?
            {
                return Ok(value);
            }
            if let Some(constructor) = operator_name.strip_suffix('.')
                && !constructor.is_empty()
                && !operator_name.rsplit('/').next().unwrap().starts_with('.')
            {
                let callee = self.resolve(operator, constructor)?;
                let callee = self.push(
                    callee,
                    self.syntax.nodes[operator.0].span.clone(),
                    ExprContext::Value,
                );
                let args = args
                    .iter()
                    .map(|&arg| self.non_tail_form(arg, ExprContext::Value))
                    .collect::<Result<_, _>>()?;
                let args = self.record_constructor_args(operator, callee, args);
                return Ok(self.push(
                    ExprKind::Construct { callee, args },
                    self.syntax.nodes[id.0].span.clone(),
                    context,
                ));
            }
            match operator_name.as_str() {
                "quote" => {
                    if args.len() != 1 {
                        return Err(self.error(
                            id,
                            AnalysisErrorKind::InvalidForm("quote requires one argument"),
                        ));
                    }
                    return self.datum(args[0], context);
                }
                "if" => return self.if_form(id, args, context),
                "do" => {
                    return self.body(
                        args,
                        self.syntax.nodes[id.0].span.clone(),
                        if context == ExprContext::Value && args.len() > 1 {
                            ExprContext::Return
                        } else {
                            context
                        },
                    );
                }
                "let*" => return self.let_form(id, args, context, false),
                "letfn*" => return self.letfn_form(id, args, context),
                "loop*" => return self.let_form(id, args, context, true),
                "recur" => return self.recur_form(id, args, context),
                "try" => return self.try_form(id, args, context),
                "throw" => return self.throw_form(id, args, context),
                "compiler-assert*"
                    if self.generated.get(id.0).and_then(Option::as_ref).is_some() =>
                {
                    return self.assert_form(id, args, context);
                }
                "compiler-namespace-view*"
                    if self.generated.get(id.0).and_then(Option::as_ref).is_some() =>
                {
                    if args.len() != 2 {
                        return Err(self.error(
                            id,
                            AnalysisErrorKind::InvalidForm(
                                "namespace view requires a name and value",
                            ),
                        ));
                    }
                    let NodeKind::String(text) = &self.syntax.nodes[args[0].0].kind else {
                        return Err(self.error(
                            id,
                            AnalysisErrorKind::InvalidForm("namespace view name must be a string"),
                        ));
                    };
                    let units = text.to_utf16(self.source);
                    let value = self.form(args[1], context)?;
                    let namespace = self.own_string(units);
                    return Ok(self.push(
                        ExprKind::NamespaceView { namespace, value },
                        self.syntax.nodes[id.0].span.clone(),
                        context,
                    ));
                }
                "case*" => return self.case_form(id, args, context, false),
                "compiler-case*" if self.generated.get(id.0).and_then(Option::as_ref).is_some() => {
                    return self.case_form(id, args, context, true);
                }
                "fn*" => return self.fn_form(id, args, context),
                "def" => return self.definition(id, args, context, false),
                "set!" => return self.set_form(id, args, context),
                "new" => return self.new_form(id, args, context),
                "." => return self.dot_form(id, args, context),
                "js*" => return self.js_template(id, args, context),
                "var" => return self.var_form(id, args, context),
                name if name.starts_with('.') && name != "." && name != ".." => {
                    return self.interop(id, name, args, context);
                }
                "deftype*" | "defrecord*" => {
                    return self.raw_type_form(id, args, context, operator_name == "defrecord*");
                }
                "ns" | "ns*" if self.analysis_depth > 1 => {
                    return Err(self.error(
                        operator,
                        AnalysisErrorKind::InvalidForm(
                            "Namespace declarations must appear at the top-level.",
                        ),
                    ));
                }
                "ns" | "ns*" | "&" => {
                    return Err(self.error(
                        operator,
                        AnalysisErrorKind::Unsupported(self.spelling(operator).into()),
                    ));
                }
                _ => {}
            }
        }
        self.call_form(id, operator, args, context)
    }

    // Only intrinsic calls retain this lowering frame. Primitive forms and
    // ordinary calls return from this probe before analyzing their children.
    fn intrinsic_form(
        &mut self,
        id: NodeId,
        operator: NodeId,
        args: &[NodeId],
        context: ExprContext,
        intrinsic: &str,
        operator_name: &str,
    ) -> Result<Option<ExprId>, AnalysisError> {
        match intrinsic {
            "defmacro" => self.macro_declaration(id, context).map(Some),
            "delay" | "lazy-seq" => {
                self
                    .deferred_form(id, args, context, intrinsic == "delay")
                    .map(Some)
            }
            "defonce" => self.definition(id, args, context, true).map(Some),
            "goog-define" => self.goog_define(id, args, context).map(Some),
            "declare" => self.declare_form(id, args, context).map(Some),
            "binding" | "with-redefs" => self.binding_form(id, args, context).map(Some),
            "resolve" => self.resolve_form(id, args, context).map(Some),
            "require-macros" | "use-macros" => {
                Err(self.error(operator, AnalysisErrorKind::Unsupported(
                    "legacy macro imports are retired; import macros and functions with ordinary :require from .lcljs/.cljs/.cljc sources".into(),
                )))
            }
            "require" => {
                Err(self.error(
                    operator,
                    AnalysisErrorKind::InvalidForm(
                        "Calls to `require` must appear at the top-level.",
                    ),
                ))
            }
            "exists?" => self.exists_form(id, args, context).map(Some),
            "with-out-str" => {
                let previous = self.recur_target.take();
                let body = self.body(
                    args,
                    self.syntax.nodes[id.0].span.clone(),
                    ExprContext::Discard,
                );
                self.recur_target = previous;
                let body = body?;
                Ok(Some(self.push(
                    ExprKind::WithOutStr(body),
                    self.syntax.nodes[id.0].span.clone(),
                    context,
                )))
            }
            "this-as" => self.this_as(id, args, context).map(Some),
            "await" => self.await_form(id, args, context).map(Some),
            "js-arguments" if args.is_empty() => {
                Ok(Some(self.push(
                    ExprKind::JsArguments,
                    self.syntax.nodes[id.0].span.clone(),
                    context,
                )))
            }
            "copy-arguments" if args.len() == 1 => {
                let dest = self.non_tail_form(args[0], ExprContext::Value)?;
                Ok(Some(self.push(
                    ExprKind::CopyArguments(dest),
                    self.syntax.nodes[id.0].span.clone(),
                    context,
                )))
            }
            "reify" => self.reify_form(id, args, context).map(Some),
            "satisfies?" | "implements?" => {
                self
                    .protocol_predicate_form(id, args, context, intrinsic == "implements?")
                    .map(Some)
            }
            "defmulti" | "defmethod" => {
                if let Some(expanded) = self.expand_macro(id, operator, context)? {
                    let top_level = self.top_level;
                    self.top_level = false;
                    self.macro_depth += 1;
                    let result = if top_level && self.macro_host.defers_source_units() {
                        self.multimethod_declaration_stub(expanded, context, intrinsic == "defmulti")
                    } else {
                        self.form(expanded, context)
                    };
                    self.macro_depth -= 1;
                    self.top_level = top_level;
                    let expr = result?;
                    return self.catalog_bundle(id, expr, intrinsic).map(Some);
                }
                Ok(None)
            }
            "defprotocol" => {
                let expr = self.defprotocol_form(id, args, context)?;
                self.catalog_bundle(id, expr, intrinsic).map(Some)
            }
            "extend-type" => {
                let expr = self.extend_type_form(id, args, context)?;
                self.catalog_bundle(id, expr, intrinsic).map(Some)
            }
            "extend-protocol" => {
                let expr = self.extend_protocol_form(id, args, context)?;
                self.catalog_bundle(id, expr, intrinsic).map(Some)
            }
            "specify!" | "specify" => {
                self
                    .specify_form(id, args, context, operator_name == "specify")
                    .map(Some)
            }
            "deftype" | "defrecord" => {
                let expr = self.type_form(id, args, context, intrinsic == "defrecord")?;
                self.catalog_bundle(id, expr, intrinsic).map(Some)
            }
            "assert" => self.assert_form(id, args, context).map(Some),
            _ => Ok(None),
        }
    }

    // Declaration snapshots and generated forms must not inflate the frame
    // retained by every ordinary list while its children are analyzed.
    fn macro_declaration(
        &mut self,
        id: NodeId,
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        if !self.top_level {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("defmacro declarations must appear at top level"),
            ));
        }
        let form = self
            .compiler_read_form(id)
            .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e.to_string())))?;
        if self.two_file.is_some()
            && let Some(name_form) = form.children().get(1)
            && let DatumView::Symbol(sym) = name_form.data().inspect()
            && sym.namespace().is_none()
        {
            let macro_name = String::from_utf16_lossy(sym.name());
            let name_node = match &self.syntax.nodes[id.0].kind {
                NodeKind::Collection { children, .. } => children.get(1).copied().unwrap_or(id),
                _ => id,
            };
            self.record_or_check_two_file_binding(
                name_node,
                &macro_name,
                crate::macro_host::SourceBindingKind::Macro,
            )?;
        }
        if self.macro_host.tables.bootstrap_seed {
            let lowered = crate::compiler_bootstrap::lower_declaration(&form)
                .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e)))?
                .1;
            let node = self.import_form(&lowered)?;
            return self.form(node, context);
        }
        let snapshot = self.definition_snapshot().0;
        self.macro_host
            .register_javascript_macro(self.namespace, &form, snapshot, self.engine)
            .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e)))?;
        self.defines_macros = true;
        Ok(self.push(ExprKind::Nil, self.syntax.nodes[id.0].span.clone(), context))
    }

    // Keep invocation temporaries outside the recursive special-form dispatch.
    // In debug builds otherwise every nested let/if/body carries the stack frame
    // for macro expansion, interop argument lowering and ordinary invocation.
    fn call_form(
        &mut self,
        id: NodeId,
        operator: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        // Macro lookup uses the current lexical environment and expression
        // context, before ordinary invocation analysis.
        if let Some(expanded) = self.expand_macro(id, operator, context)? {
            self.macro_depth += 1;
            let result = self.form(expanded, context);
            self.macro_depth -= 1;
            return result.map_err(|error| AnalysisError {
                kind: match error.kind {
                    AnalysisErrorKind::MacroExpansion(_)
                    | AnalysisErrorKind::DuplicateDefinition(_) => error.kind,
                    _ => AnalysisErrorKind::MacroExpansion(format!(
                        "generated by {}: {}",
                        self.spelling(operator),
                        error
                    )),
                },
                span: error.span,
            });
        }
        let callee = self.non_tail_form(operator, ExprContext::Value)?;
        // The direct CLJS constructor macros retain distinct reader constants
        // even when character/string or numeric categories lower to equal JS
        // values. Saved function values and apply keep runtime deduplication.
        let positional_constructor = match self.program.exprs[callee.0].kind {
            ExprKind::CoreFn(CoreFnId::ArrayMap) if args.len().is_multiple_of(2) => self
                .source_constant_collision(args.iter().step_by(2).copied(), false)?
                .then_some(true),
            ExprKind::CoreFn(CoreFnId::HashSet) if args.len() <= 8 => self
                .source_constant_collision(args.iter().copied(), false)?
                .then_some(false),
            _ => None,
        };
        if let Some(map) = positional_constructor {
            let items = args
                .iter()
                .map(|&arg| self.non_tail_form(arg, ExprContext::Value))
                .collect::<Result<_, _>>()?;
            return Ok(self.push(
                if map {
                    ExprKind::LiteralMap(items)
                } else {
                    ExprKind::LiteralSet(items)
                },
                self.syntax.nodes[id.0].span.clone(),
                context,
            ));
        }
        if matches!(self.syntax.nodes[operator.0].kind, NodeKind::Symbol)
            && let ExprKind::CoreFn(core) = self.program.exprs[callee.0].kind
            && !core.accepts_direct_arity(args.len())
        {
            return Err(self.error(
                id,
                AnalysisErrorKind::MacroExpansion(format!(
                    "invalid arity for {}: {} arguments",
                    if core == CoreFnId::PrimSeq {
                        "prim-seq"
                    } else {
                        "core numeric/predicate macro"
                    },
                    args.len()
                )),
            ));
        }
        if let ExprKind::CoreFn(core) = self.program.exprs[callee.0].kind
            && matches!(
                core,
                CoreFnId::AGet
                    | CoreFnId::ASet
                    | CoreFnId::UncheckedGet
                    | CoreFnId::UncheckedSet
                    | CoreFnId::JsDelete
            )
        {
            let checks = if self.unchecked_arrays {
                CheckedArrays::Off
            } else {
                self.options.array_checks
            };
            let mut values = args
                .iter()
                .map(|&arg| self.non_tail_form(arg, ExprContext::Value))
                .collect::<Result<Vec<_>, _>>()?;
            if matches!(core, CoreFnId::AGet | CoreFnId::ASet) && checks != CheckedArrays::Off {
                let checked = match (core, checks) {
                    (CoreFnId::AGet, CheckedArrays::Warn) => CoreFnId::CheckedAGet,
                    (CoreFnId::AGet, _) => CoreFnId::CheckedAGetStrict,
                    (CoreFnId::ASet, CheckedArrays::Warn) => CoreFnId::CheckedASet,
                    _ => CoreFnId::CheckedASetStrict,
                };
                let callee = self.push(
                    ExprKind::CoreFn(checked),
                    self.syntax.nodes[operator.0].span.clone(),
                    ExprContext::Value,
                );
                let call = self.push(
                    ExprKind::Call {
                        callee,
                        args: values,
                    },
                    self.syntax.nodes[id.0].span.clone(),
                    context,
                );
                self.checked_array_exprs.insert(call);
                return Ok(call);
            }
            let receiver = values.remove(0);
            let kind = if core == CoreFnId::JsDelete {
                ExprKind::JsDelete {
                    receiver,
                    key: values[0],
                }
            } else {
                let value = matches!(core, CoreFnId::ASet | CoreFnId::UncheckedSet)
                    .then(|| values.pop().unwrap());
                let target = self.push(
                    ExprKind::JsIndex {
                        receiver,
                        indices: values,
                    },
                    self.syntax.nodes[id.0].span.clone(),
                    ExprContext::Value,
                );
                if let Some(value) = value {
                    ExprKind::SetGlobal { target, value }
                } else {
                    return Ok(self.push(
                        self.program.exprs[target.0].kind.clone(),
                        self.syntax.nodes[id.0].span.clone(),
                        context,
                    ));
                }
            };
            return Ok(self.push(kind, self.syntax.nodes[id.0].span.clone(), context));
        }
        let inline_instance = matches!(
            self.program.exprs[callee.0].kind,
            ExprKind::CoreFn(CoreFnId::IsInstance)
        ) && args.len() == 2
            && matches!(self.syntax.nodes[args[0].0].kind, NodeKind::Symbol);
        let args: Vec<_> = args
            .iter()
            .map(|&arg| self.non_tail_form(arg, ExprContext::Value))
            .collect::<Result<_, _>>()?;
        // CLJS's direct instance? macro reads a symbolic class after the value;
        // expression classes and saved function calls retain argument order.
        if inline_instance {
            return Ok(self.push(
                ExprKind::InstanceOf {
                    class: args[0],
                    value: args[1],
                },
                self.syntax.nodes[id.0].span.clone(),
                context,
            ));
        }
        Ok(self.push(
            ExprKind::Call { callee, args },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn resolve(&mut self, id: NodeId, name: &str) -> Result<ExprKind, AnalysisError> {
        if name == "js/-Infinity" {
            return Ok(ExprKind::Number(f64::NEG_INFINITY));
        }
        if matches!(
            name,
            "cljs.core.PersistentQueue.EMPTY" | "cljs.core/PersistentQueue.EMPTY"
        ) {
            return Ok(ExprKind::ReaderLiteral {
                kind: CompilerLiteralKind::Queue,
                items: vec![],
                quoted: false,
            });
        }
        if let Some(local) = self.lookup(name) {
            return Ok(ExprKind::Local(local));
        }
        if self.macro_host.tables.bootstrap_seed
            && self.macro_host.has_source_value(self.namespace, name)
            && !self
                .globals
                .get(&(self.namespace.into(), name.into()))
                .is_some_and(|g| self.program.globals[g.0].declared)
        {
            return Err(self.error(
                id,
                AnalysisErrorKind::Unsupported(format!(
                    "ordinary helper {}/{name} is not available during macro compilation",
                    self.namespace
                )),
            ));
        }
        if self.macro_host.has_javascript_macro(self.namespace, name) {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm(
                    "compile-time macro cannot be consumed as a runtime value; invoke it directly in source so the compiler expands it",
                ),
            ));
        }
        if let Some(name) = name.strip_prefix("cljs.core.")
            && let Some(function) = CoreFnId::resolve(name)
        {
            return Ok(ExprKind::CoreFn(function));
        }
        if let Some((_, target)) = self
            .resolution
            .js_refers
            .iter()
            .find(|(local, _)| local == name)
            .cloned()
            && !self
                .globals
                .get(&(self.namespace.into(), name.into()))
                .is_some_and(|g| self.program.globals[g.0].declared)
        {
            return match target {
                JsRefer::Global(original) => self.resolve(id, &format!("js/{original}")),
                JsRefer::Package(_, Some(member)) if !js_identifier(&member) => Err(self.error(
                    id,
                    AnalysisErrorKind::Unsupported(
                        "JavaScript paths require identifier components".into(),
                    ),
                )),
                // Package names are registry keys, never munged host paths.
                JsRefer::Package(package, member) => Ok(self.js_global(
                    [PACKAGE_REGISTRY.to_owned(), package]
                        .into_iter()
                        .chain(member)
                        .collect(),
                )),
            };
        }
        if name == "cljs.core.ExceptionInfo" {
            return Ok(ExprKind::CoreFn(CoreFnId::ExceptionInfo));
        }
        if let Some(path) = name.strip_prefix("js/") {
            // Standard ClojureScript resolves js/x to a same-named lexical x.
            if let Some(local) = self.lookup(path) {
                self.warn(
                    id,
                    "js-shadowed-by-local",
                    format!("{name} is shadowed by a local"),
                );
                return Ok(ExprKind::Local(local));
            }
            let path = munge_js_path(path);
            if path.iter().any(|part| !js_identifier(part)) {
                return Err(self.error(
                    id,
                    AnalysisErrorKind::Unsupported(
                        "JavaScript paths require identifier components".into(),
                    ),
                ));
            }
            return Ok(self.js_global(path));
        }
        if let Some((class, member)) = name.split_once('/')
            && class != "js"
            && (member == "new" || (member != ".." && member.starts_with('.')))
            && !self
                .aliases
                .iter()
                .any(|(alias, target)| alias == class || target == class)
            && !self.required(class)
        {
            let class = self.resolve(id, class)?;
            let class = self.push(
                class,
                self.syntax.nodes[id.0].span.clone(),
                ExprContext::Value,
            );
            return Ok(ExprKind::QualifiedMethod {
                class,
                method: member.strip_prefix('.').map(str::to_owned),
            });
        }
        // A slash-qualified symbol names a namespace Var before dotted access
        // is considered. Its namespace may begin with a lexical binding's name.
        if !name.contains('/')
            && let Some((root, fields)) = name.split_once('.')
            && (self.lookup(root).is_some()
                || self
                    .resolution
                    .js_refers
                    .iter()
                    .any(|(local, _)| local == root)
                || self
                    .globals
                    .get(&(self.namespace.into(), root.into()))
                    .is_some_and(|g| self.program.globals[g.0].declared))
        {
            let kind = self.resolve(id, root)?;
            return self.dotted_fields(id, kind, fields);
        }
        let core_path = name
            .strip_prefix("cljs.core.")
            .or_else(|| name.strip_prefix("cljs.core/"))
            .or_else(|| name.strip_prefix("clojure.core/"))
            .unwrap_or(name);
        if let Some((class, fields)) = core_path
            .split_once('.')
            .or_else(|| core_path.split_once('/'))
            && matches!(
                class,
                "PersistentVector" | "PersistentArrayMap" | "PersistentHashMap"
            )
        {
            let kind = if core_path == name {
                self.resolve(id, class)?
            } else {
                ExprKind::CoreFn(CoreFnId::resolve(class).unwrap())
            };
            return self.dotted_fields(id, kind, fields);
        }
        if let Some((class, field)) = name.split_once('/')
            && !matches!(class, "cljs.core" | "clojure.core")
            && !self
                .aliases
                .iter()
                .any(|(alias, target)| alias == class || target == class)
            && !self.required(class)
            && (self.lookup(class).is_some()
                || self
                    .resolution
                    .js_refers
                    .iter()
                    .any(|(local, _)| local == class)
                || crate::js_syntax::ECMASCRIPT_GLOBALS.contains(&class))
        {
            let kind = if self.lookup(class).is_some()
                || self
                    .resolution
                    .js_refers
                    .iter()
                    .any(|(local, _)| local == class)
            {
                self.resolve(id, class)?
            } else {
                self.resolve(id, &format!("js/{class}"))?
            };
            return self.dotted_fields(id, kind, field);
        }
        let qualified = (name != "/").then(|| name.split_once('/')).flatten();
        let (namespace, symbol) = if let Some((qualifier, symbol)) = qualified {
            let namespace = self
                .aliases
                .iter()
                .find(|(alias, _)| alias == qualifier)
                .map(|(_, namespace)| namespace.as_str())
                .unwrap_or(qualifier);
            if matches!(namespace, "cljs.core" | "clojure.core") {
                return CoreFnId::resolve(symbol)
                    .map(ExprKind::CoreFn)
                    .ok_or_else(|| {
                        self.error(id, AnalysisErrorKind::UnresolvedSymbol(name.into()))
                    });
            }
            if namespace != self.namespace
                && !self.required(namespace)
                // A namespace the program has already loaded resolves too, as
                // upstream resolves it: macro expansions name the macro
                // namespace's own dependencies, which load before their callers.
                // Either answer is a dependency outside the `ns` form.
                && !match self
                    .program
                    .namespaces
                    .iter()
                    .position(|loaded| loaded == namespace)
                {
                    Some(position) => {
                        let observer = self.source_index;
                        self.macro_host.observe(|log| log.loaded(observer, position));
                        true
                    }
                    None => {
                        let observer = self.source_index;
                        self.macro_host.observe(|log| log.absent(observer, namespace));
                        false
                    }
                }
            {
                // As upstream's analyzer, a symbol marked
                // :cljs.analyzer/no-resolve is not checked: it reads its
                // JavaScript path, which macros guard with `exists?`.
                if self.metadata_is(id, "cljs.analyzer/no-resolve", "true") {
                    return self.resolve(id, &format!("js/{namespace}.{symbol}"));
                }
                if self.options.warning_mode {
                    let namespace = namespace.to_owned();
                    let path = namespace.replace('.', "/").replace('-', "_");
                    self.warn(id, "undeclared-ns", format!("No such namespace: {namespace}, could not locate {path}.lcljs, {path}.cljs, {path}.cljc, or JavaScript source providing \"{namespace}\""));
                    self.warn(
                        id,
                        "undeclared-var",
                        format!("Use of undeclared Var {namespace}/{symbol}"),
                    );
                    return self.resolve(id, &format!("js/{namespace}.{symbol}"));
                }
                return Err(self.error(
                    id,
                    AnalysisErrorKind::UnresolvedSymbol(format!(
                        "{name} (unknown namespace or alias {qualifier})"
                    )),
                ));
            }
            (namespace, symbol)
        } else if let Some((_, namespace, original)) = self
            .resolution
            .refers
            .iter()
            .find(|(local, _, _)| local == name)
        {
            if !self
                .globals
                .get(&(self.namespace.into(), name.into()))
                .is_some_and(|g| self.program.globals[g.0].declared)
            {
                if matches!(namespace.as_str(), "cljs.core" | "clojure.core") {
                    return CoreFnId::resolve(original)
                        .map(ExprKind::CoreFn)
                        .ok_or_else(|| {
                            self.error(id, AnalysisErrorKind::UnresolvedSymbol(name.into()))
                        });
                }
                return self
                    .globals
                    .get(&(namespace.clone(), original.clone()))
                    .filter(|g| self.program.globals[g.0].declared)
                    .copied()
                    .map(ExprKind::Global)
                    .ok_or_else(|| {
                        self.error(id, AnalysisErrorKind::UnresolvedSymbol(name.into()))
                    });
            }
            (self.namespace, name)
        } else {
            (self.namespace, name)
        };
        let resolved = self
            .globals
            .get(&(namespace.into(), symbol.into()))
            .filter(|g| self.program.globals[g.0].declared)
            .copied()
            .map(ExprKind::Global)
            .or_else(|| {
                (qualified.is_none() && !self.resolution.excludes.iter().any(|n| n == name))
                    .then(|| CoreFnId::resolve(name))
                    .flatten()
                    .map(ExprKind::CoreFn)
            });
        if let Some(resolved) = resolved {
            if let ExprKind::Global(global) = resolved {
                self.check_private_var(id, global);
            }
            return Ok(resolved);
        }
        if qualified.is_none() && name.contains('.') {
            // As upstream, `a.b.c` names Var `c` of the loaded namespace `a.b`
            // (malli writes `(implements? malli.core.IntoSchema x)`).
            if let Some((prefix, member)) = name.rsplit_once('.')
                && !member.is_empty()
                && (prefix == self.namespace
                    || self
                        .program
                        .namespaces
                        .iter()
                        .any(|loaded| loaded == prefix))
            {
                return self.resolve(id, &format!("{prefix}/{member}"));
            }
            // Were `prefix` loaded, this would name its Var instead.
            if let Some((prefix, member)) = name.rsplit_once('.')
                && !member.is_empty()
                && crate::compiler::valid_namespace(prefix)
            {
                let observer = self.source_index;
                self.macro_host.observe(|log| log.absent(observer, prefix));
            }
            return self.resolve(id, &format!("js/{name}"));
        }
        let namespace = namespace.to_owned();
        let symbol = symbol.to_owned();
        if self.metadata_is(id, "cljs.analyzer/no-resolve", "true") {
            let global = self.reserve_global(&namespace, &symbol, id);
            return Ok(ExprKind::Global(global));
        }
        self.warn(
            id,
            "undeclared-var",
            format!("Use of undeclared Var {namespace}/{symbol}"),
        );
        if self.options.warning_mode {
            let global = self.reserve_global(&namespace, &symbol, id);
            Ok(ExprKind::Global(global))
        } else {
            Err(self.error(id, AnalysisErrorKind::UnresolvedSymbol(name.into())))
        }
    }

    fn keyword(&mut self, id: NodeId, auto_resolve: bool) -> Result<ExprKind, AnalysisError> {
        let (namespace, name) = self.keyword_name(id, auto_resolve)?;
        let namespace = namespace.map(|units| self.own_string(units));
        let name = self.own_string(name);
        let id = NamedLiteralId(self.program.named_literals.len());
        self.program
            .named_literals
            .push(NamedLiteral { namespace, name });
        Ok(ExprKind::Keyword(id))
    }

    // Reader validation needs the resolved name, but must not insert a dead
    // literal into the executable tables for every identity/hash comparison.
    fn keyword_name(
        &self,
        id: NodeId,
        auto_resolve: bool,
    ) -> Result<(Option<Vec<u16>>, Vec<u16>), AnalysisError> {
        // Macro-produced names are semantic data. Their spans may cover an
        // entire invocation, so they must never be decoded from that source.
        let (namespace, name) = if let Some(form) =
            self.generated.get(id.0).and_then(Option::as_ref)
            && let DatumView::Keyword(name) = form.data().inspect()
        {
            (name.namespace().map(<[u16]>::to_vec), name.name().to_vec())
        } else {
            let raw = &self.spelling(id)[if auto_resolve { 2 } else { 1 }..];
            let (namespace, name) = if raw == "/" {
                (None, raw)
            } else {
                raw.split_once('/')
                    .map_or((None, raw), |(ns, name)| (Some(ns), name))
            };
            let namespace = if auto_resolve {
                match namespace {
                    None => Some(self.namespace.to_owned()),
                    Some(alias) => Some(
                        self.macro_host
                            .reader_aliases(self.namespace, self.aliases, self.requires)
                            .into_iter()
                            .rev()
                            .find(|(candidate, _)| candidate == alias)
                            .map(|(_, target)| target)
                            .or_else(|| self.session_alias(alias))
                            .ok_or_else(|| {
                                self.error(
                                    id,
                                    AnalysisErrorKind::UnresolvedSymbol(format!(
                                        "keyword namespace alias {alias}"
                                    )),
                                )
                            })?,
                    ),
                }
            } else {
                namespace.map(str::to_owned)
            };
            (
                namespace.map(|ns| ns.encode_utf16().collect()),
                name.encode_utf16().collect(),
            )
        };
        Ok((namespace, name))
    }

    fn own_string(&mut self, units: Vec<u16>) -> StringId {
        let id = StringId(self.program.strings.len());
        self.program.strings.push(units);
        id
    }

    fn validate_symbol(&self, id: NodeId) -> Result<(), AnalysisError> {
        if let Some(form) = self.generated.get(id.0).and_then(Option::as_ref)
            && let DatumView::Symbol(name) = form.data().inspect()
            && (String::from_utf16(name.name()).is_err()
                || name
                    .namespace()
                    .is_some_and(|ns| String::from_utf16(ns).is_err()))
        {
            return Err(self.error(
                id,
                AnalysisErrorKind::Unsupported(
                    "non-Unicode executable symbol generated by a macro".into(),
                ),
            ));
        }
        Ok(())
    }

    fn symbol_literal(&mut self, id: NodeId) -> ExprKind {
        let (namespace, name) = self.symbol_name(id);
        let namespace = namespace.map(|ns| self.own_string(ns));
        let name = self.own_string(name);
        let literal = NamedLiteralId(self.program.named_literals.len());
        self.program
            .named_literals
            .push(NamedLiteral { namespace, name });
        ExprKind::Symbol(literal)
    }

    fn symbol_name(&self, id: NodeId) -> (Option<Vec<u16>>, Vec<u16>) {
        if let Some(form) = self.generated.get(id.0).and_then(Option::as_ref)
            && let DatumView::Symbol(name) = form.data().inspect()
        {
            (name.namespace().map(<[u16]>::to_vec), name.name().to_vec())
        } else {
            let raw = self.spelling(id);
            let (namespace, name) = if raw == "/" {
                (None, raw)
            } else {
                raw.split_once('/')
                    .map_or((None, raw), |(ns, name)| (Some(ns), name))
            };
            (
                namespace.map(|ns| ns.encode_utf16().collect()),
                name.encode_utf16().collect(),
            )
        }
    }

    fn check_map_keys(&mut self, children: &[NodeId]) -> Result<(), AnalysisError> {
        let mut seen = std::collections::BTreeSet::new();
        for &key in children.iter().step_by(2) {
            if let Some(data) = self.reader_datum(key)?
                && !seen.insert(data)
            {
                return Err(self.error(key, AnalysisErrorKind::InvalidForm("duplicate map key")));
            }
        }
        Ok(())
    }

    fn source_map_order(
        &mut self,
        id: NodeId,
        children: &[NodeId],
    ) -> Result<Vec<NodeId>, AnalysisError> {
        // Array maps retain source insertion order through eight entries.
        // Macro-computed maps already carry their runtime traversal; only
        // source reader maps acquire JVM hash traversal before lowering.
        if children.len() <= 16
            || self
                .generated
                .get(id.0)
                .and_then(Option::as_ref)
                .is_some_and(|form| {
                    !matches!(form.node().origin, Origin::Source | Origin::Metadata)
                })
        {
            return Ok(children.to_vec());
        }
        let mut entries = Vec::with_capacity(children.len() / 2);
        for pair in children.as_chunks::<2>().0 {
            let Some(data) = self.reader_datum(pair[0])? else {
                return Ok(children.to_vec());
            };
            let Some(hash) = data.reader_hash() else {
                return Ok(children.to_vec());
            };
            entries.push((*pair, matches!(data, ReaderDatum::Nil), hash));
        }
        // Nil precedes the trie. Successive five-bit partitions determine its
        // traversal, while equal-hash collision nodes keep insertion order.
        // Carry whole pairs to retain each key's matching value and source span;
        // hash-map lowering evaluates the ordered keys before ordered values.
        entries.sort_by_key(|(_, nil, hash)| {
            (
                !*nil,
                std::array::from_fn::<_, 7, _>(|i| (hash >> (i * 5)) & 31),
            )
        });
        Ok(entries.into_iter().flat_map(|(pair, _, _)| pair).collect())
    }

    fn source_set_order(
        &mut self,
        id: NodeId,
        children: &[NodeId],
    ) -> Result<Vec<NodeId>, AnalysisError> {
        // A macro-computed set already has its own runtime traversal. Only
        // source reader sets acquire JVM reader traversal before lowering.
        if self
            .generated
            .get(id.0)
            .and_then(Option::as_ref)
            .is_some_and(|form| !matches!(form.node().origin, Origin::Source))
        {
            return Ok(children.to_vec());
        }
        let mut entries = Vec::with_capacity(children.len());
        for &child in children {
            let Some(data) = self.reader_datum(child)? else {
                return Ok(children.to_vec());
            };
            let Some(hash) = data.reader_hash() else {
                return Ok(children.to_vec());
            };
            entries.push((child, matches!(data, ReaderDatum::Nil), hash));
        }
        // The nil entry precedes the hash trie. Trie nodes walk consecutive
        // five-bit partitions; equal-hash collision nodes retain insertion order.
        entries.sort_by_key(|(_, nil, hash)| {
            (
                !*nil,
                std::array::from_fn::<_, 7, _>(|i| (hash >> (i * 5)) & 31),
            )
        });
        Ok(entries.into_iter().map(|(child, _, _)| child).collect())
    }

    fn source_constant_collision(
        &mut self,
        nodes: impl Iterator<Item = NodeId>,
        quoted_collection: bool,
    ) -> Result<bool, AnalysisError> {
        let mut seen = std::collections::BTreeSet::new();
        let mut lowered = std::collections::BTreeSet::new();
        let mut collision = false;
        for mut id in nodes {
            // Only source constants qualify. Quoted data is constant recursively;
            // executable collection forms and symbols retain runtime construction.
            let quoted = match self.syntax.nodes[id.0].kind {
                NodeKind::Prefix {
                    kind: PrefixKind::Quote,
                    form,
                } if !quoted_collection => {
                    id = form;
                    true
                }
                NodeKind::Collection {
                    kind: CollectionKind::List,
                    ref children,
                } if !quoted_collection
                    && children.len() == 2
                    && matches!(self.syntax.nodes[children[0].0].kind, NodeKind::Symbol)
                    && self.spelling(children[0]) == "quote" =>
                {
                    id = children[1];
                    true
                }
                _ => quoted_collection,
            };
            let compiler_integer = self
                .generated
                .get(id.0)
                .and_then(Option::as_ref)
                .is_some_and(|form| {
                    matches!(
                        form.data().inspect(),
                        DatumView::CompilerLiteral(CompilerLiteralKind::BigInteger)
                    )
                });
            if !quoted
                && !compiler_integer
                && !matches!(
                    self.syntax.nodes[id.0].kind,
                    NodeKind::Nil
                        | NodeKind::Boolean(_)
                        | NodeKind::Number(_)
                        | NodeKind::SymbolicValue(_)
                        | NodeKind::Character(_)
                        | NodeKind::String(_)
                        | NodeKind::Keyword { .. }
                )
            {
                return Ok(false);
            }
            let Some(identity) = self.reader_identity(id, false)? else {
                return Ok(false);
            };
            collision |= !lowered.insert(identity.clone().lowered_constants());
            if !seen.insert(identity) {
                return Ok(false);
            }
        }
        // Preserve positional source entries when character or numeric lowering
        // collapses reader identity. Dynamic operands retain runtime construction.
        Ok(collision)
    }

    fn check_set_members(
        &mut self,
        children: &[NodeId],
        _quoted: bool,
    ) -> Result<(), AnalysisError> {
        let mut seen = std::collections::BTreeSet::new();
        for &member in children {
            // The reader rejects identical readable forms before evaluation,
            // including executable forms. Distinct operands retain runtime checks.
            if let Some(data) = self.reader_datum(member)?
                && !seen.insert(data)
            {
                return Err(self.error(
                    member,
                    AnalysisErrorKind::InvalidForm("duplicate set member"),
                ));
            }
        }
        Ok(())
    }

    // The compiler macro bridge preserves all source children, including equal
    // executable set operands. Validate readable duplicates here before
    // native set storage deduplicates the macro's ordinary data projection.
    fn check_compiler_sets(&mut self, root: NodeId) -> Result<(), AnalysisError> {
        let mut pending = vec![(root, false)];
        while let Some((id, quoted)) = pending.pop() {
            match self.syntax.nodes[id.0].kind.clone() {
                NodeKind::Collection { kind, children } => {
                    if kind == CollectionKind::Set {
                        self.check_set_members(&children, quoted)?;
                    }
                    let quotes = quoted
                        || (kind == CollectionKind::List
                            && children.len() == 2
                            && matches!(self.syntax.nodes[children[0].0].kind, NodeKind::Symbol)
                            && self.spelling(children[0]) == "quote");
                    pending.extend(children.into_iter().rev().map(|child| (child, quotes)));
                }
                NodeKind::Prefix { kind, form } => pending.push((
                    form,
                    quoted || matches!(kind, PrefixKind::Quote | PrefixKind::SyntaxQuote),
                )),
                NodeKind::Metadata { metadata, target } => {
                    pending.push((target, quoted));
                    pending.push((metadata, true));
                }
                NodeKind::Tagged { tag, form } => {
                    pending.push((form, quoted));
                    pending.push((tag, true));
                }
                NodeKind::Conditional { branches, .. } => pending.push((branches, quoted)),
                NodeKind::NamespacedMap { map, .. } => pending.push((map, quoted)),
                _ => {}
            }
        }
        Ok(())
    }

    // Read identity directly from owned source/Form nodes, without invoking the
    // native interpreter or reconstructing effectful children from map storage.
    fn reader_datum(&mut self, id: NodeId) -> Result<Option<ReaderDatum>, AnalysisError> {
        self.reader_identity(id, false)
    }

    fn reader_identity(
        &mut self,
        id: NodeId,
        case_numbers: bool,
    ) -> Result<Option<ReaderDatum>, AnalysisError> {
        if self.generated_nesting_exceeded() {
            return Err(self.error(
                id,
                AnalysisErrorKind::MacroExpansion(
                    "generated runtime form nesting limit exceeded".into(),
                ),
            ));
        }
        self.analysis_depth += 1;
        let result = self.reader_datum_inner(id, case_numbers);
        self.analysis_depth -= 1;
        result
    }

    fn reader_datum_inner(
        &mut self,
        id: NodeId,
        case_numbers: bool,
    ) -> Result<Option<ReaderDatum>, AnalysisError> {
        let node = self.syntax.nodes[id.0].clone();
        // Owned macro forms lower characters to JavaScript strings, but reader
        // identity still distinguishes them while validating case constants.
        // Preserve that identity recursively before examining the lowered node.
        if let Some(form) = self.generated.get(id.0).and_then(Option::as_ref)
            && let DatumView::Character(value) = form.data().inspect()
        {
            return Ok(Some(ReaderDatum::Character(value)));
        }
        if let Some(form) = self.generated.get(id.0).and_then(Option::as_ref)
            && let DatumView::CompilerLiteral(kind) = form.data().inspect()
        {
            let payload = form.data().compiler_literal_data().unwrap();
            return Ok(match (kind, payload.inspect()) {
                (CompilerLiteralKind::BigInteger, DatumView::String(text)) => {
                    let text = String::from_utf16_lossy(&text);
                    Some(ReaderDatum::Number(0, text))
                }
                (CompilerLiteralKind::Uuid, DatumView::String(text)) => Some(
                    ReaderDatum::ReaderLiteral(0, String::from_utf16_lossy(&text)),
                ),
                (CompilerLiteralKind::Instant, DatumView::Double(millis)) => {
                    Some(ReaderDatum::ReaderLiteral(1, millis.to_string()))
                }
                _ => None,
            });
        }
        let data = match node.kind {
            NodeKind::Nil => ReaderDatum::Nil,
            NodeKind::Boolean(value) => ReaderDatum::Bool(value),
            NodeKind::Number(kind) => {
                let generated = self.generated.get(id.0).and_then(Option::as_ref);
                // Source decimal forms become Doubles in the macro bridge. The
                // borrowed source occurrence still carries the JVM reader key,
                // including decimal scale normalization and exact integer digits.
                let source_number = generated
                    .filter(|form| matches!(form.node().origin, Origin::Source))
                    .map(|form| {
                        let text = form.span().text().to_owned();
                        let kind = if text.ends_with('M') {
                            NumberKind::Decimal
                        } else if text.ends_with('N') && !text.starts_with("##") {
                            NumberKind::BigInteger
                        } else if text.contains('/') {
                            NumberKind::Ratio
                        } else {
                            kind
                        };
                        (text, kind)
                    });
                if let Some((category, spelling)) = source_number
                    .as_ref()
                    .and_then(|(text, kind)| crate::reader_literals::number_key(text, *kind))
                    .or_else(|| {
                        generated
                            .is_none()
                            .then(|| crate::reader_literals::number_key(self.spelling(id), kind))
                            .flatten()
                    })
                {
                    return Ok(Some(ReaderDatum::Number(category, spelling)));
                }
                let Some(value) = self
                    .numbers
                    .get(id.0)
                    .copied()
                    .flatten()
                    .unwrap_or_else(|| number(self.spelling(id), kind))
                else {
                    return Ok(None);
                };
                // NaN is nonreflexive in the pinned reader's case validation,
                // so repeated NaN constants (including nested ones) can coexist.
                if value.is_nan() {
                    return Ok(if case_numbers {
                        None
                    } else {
                        Some(ReaderDatum::NonreflexiveNumber(id.0))
                    });
                }
                ReaderDatum::Number(
                    u8::from(kind == NumberKind::Float),
                    if kind == NumberKind::Integer {
                        if let Some(form) = self.generated.get(id.0).and_then(Option::as_ref) {
                            match form.data().inspect() {
                                DatumView::Integer(n) => n.to_string(),
                                _ => value.to_string(),
                            }
                        } else {
                            crate::reader_literals::integer_key(self.spelling(id))
                        }
                    } else {
                        format!("{:x}", if value == 0.0 { 0 } else { value.to_bits() })
                    },
                )
            }
            NodeKind::SymbolicValue(value) => match value {
                crate::SymbolicValue::NaN => {
                    return Ok(if case_numbers {
                        None
                    } else {
                        Some(ReaderDatum::NonreflexiveNumber(id.0))
                    });
                }
                crate::SymbolicValue::Infinity => {
                    ReaderDatum::Number(1, format!("{:x}", f64::INFINITY.to_bits()))
                }
                crate::SymbolicValue::NegativeInfinity => {
                    ReaderDatum::Number(1, format!("{:x}", f64::NEG_INFINITY.to_bits()))
                }
            },
            NodeKind::String(value) => ReaderDatum::String(value.to_utf16(self.source)),
            NodeKind::Character(value) => ReaderDatum::Character(value as u16),
            NodeKind::Keyword { auto_resolve } => {
                let (namespace, name) = self.keyword_name(id, auto_resolve)?;
                ReaderDatum::Named(true, namespace, name)
            }
            NodeKind::Symbol => {
                let (namespace, name) = self.symbol_name(id);
                ReaderDatum::Named(false, namespace, name)
            }
            NodeKind::Prefix {
                kind: PrefixKind::Quote,
                form,
            } => {
                let Some(data) = self.reader_identity(form, case_numbers)? else {
                    return Ok(None);
                };
                ReaderDatum::Sequential(vec![
                    ReaderDatum::Named(false, None, "quote".encode_utf16().collect()),
                    data,
                ])
            }
            NodeKind::Collection {
                kind:
                    CollectionKind::List
                    | CollectionKind::Vector
                    | CollectionKind::Map
                    | CollectionKind::Set,
                ref children,
            } => {
                let mut values = Vec::with_capacity(children.len());
                for &child in children {
                    let Some(data) = self.reader_identity(child, case_numbers)? else {
                        return Ok(None);
                    };
                    values.push(data);
                }
                if matches!(
                    node.kind,
                    NodeKind::Collection {
                        kind: CollectionKind::Map,
                        ..
                    }
                ) {
                    let mut pairs = values
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|p| (p[0].clone(), p[1].clone()))
                        .collect::<Vec<_>>();
                    pairs.sort();
                    ReaderDatum::Map(pairs)
                } else if matches!(
                    node.kind,
                    NodeKind::Collection {
                        kind: CollectionKind::Set,
                        ..
                    }
                ) {
                    values.sort();
                    ReaderDatum::Set(values)
                } else {
                    ReaderDatum::Sequential(values)
                }
            }
            _ => return Ok(None),
        };
        Ok(Some(data))
    }

    /// Quote traverses source/owned macro data directly, without resolution,
    /// macro lookup, printing, reparsing, or constructing an interpreter value.
    fn datum(&mut self, id: NodeId, context: ExprContext) -> Result<ExprId, AnalysisError> {
        if self.generated_nesting_exceeded() {
            return Err(self.error(
                id,
                AnalysisErrorKind::MacroExpansion(
                    "generated runtime form nesting limit exceeded".into(),
                ),
            ));
        }
        self.analysis_depth += 1;
        let result = self.datum_inner(id, context);
        self.analysis_depth -= 1;
        result
    }

    fn datum_inner(&mut self, id: NodeId, context: ExprContext) -> Result<ExprId, AnalysisError> {
        let node = self.syntax.nodes[id.0].clone();
        if self.needs_reader(id) {
            let expanded = self.expand_reader(id)?;
            return self.datum(expanded, context);
        }
        if let Some(form) = self.generated.get(id.0).and_then(Option::as_ref).cloned()
            && let DatumView::CompilerLiteral(kind) = form.data().inspect()
        {
            let value = self.reader_literal(&form, kind, context, true)?;
            return self.attach_metadata(id, value, context, true);
        }
        let kind = match node.kind {
            NodeKind::Symbol => self.symbol_literal(id),
            NodeKind::Collection {
                kind:
                    CollectionKind::List
                    | CollectionKind::Vector
                    | CollectionKind::Map
                    | CollectionKind::Set,
                ref children,
            } => {
                if matches!(
                    node.kind,
                    NodeKind::Collection {
                        kind: CollectionKind::Map,
                        ..
                    }
                ) {
                    self.check_map_keys(children)?;
                } else if matches!(
                    node.kind,
                    NodeKind::Collection {
                        kind: CollectionKind::Set,
                        ..
                    }
                ) {
                    self.check_set_members(children, true)?;
                }
                let ordered = if matches!(
                    node.kind,
                    NodeKind::Collection {
                        kind: CollectionKind::Map,
                        ..
                    }
                ) {
                    self.source_map_order(id, children)?
                } else if matches!(
                    node.kind,
                    NodeKind::Collection {
                        kind: CollectionKind::Set,
                        ..
                    }
                ) {
                    self.source_set_order(id, children)?
                } else {
                    children.clone()
                };
                let items = ordered
                    .iter()
                    .map(|&child| self.datum(child, ExprContext::Value))
                    .collect::<Result<_, _>>()?;
                if matches!(
                    node.kind,
                    NodeKind::Collection {
                        kind: CollectionKind::List,
                        ..
                    }
                ) {
                    ExprKind::List(items)
                } else if matches!(
                    node.kind,
                    NodeKind::Collection {
                        kind: CollectionKind::Map,
                        ..
                    }
                ) {
                    if children.len() <= 16
                        && self
                            .source_constant_collision(children.iter().step_by(2).copied(), true)?
                    {
                        ExprKind::LiteralMap(items)
                    } else {
                        ExprKind::Map(items)
                    }
                } else if matches!(
                    node.kind,
                    NodeKind::Collection {
                        kind: CollectionKind::Set,
                        ..
                    }
                ) {
                    // Quoted reader members are distinct constants even when
                    // JavaScript lowering makes two of their values equal.
                    ExprKind::LiteralSet(items)
                } else {
                    ExprKind::Vector(items)
                }
            }
            NodeKind::Prefix {
                kind: PrefixKind::Quote,
                form,
            } => {
                let name = self.own_string("quote".encode_utf16().collect());
                let literal = NamedLiteralId(self.program.named_literals.len());
                self.program.named_literals.push(NamedLiteral {
                    namespace: None,
                    name,
                });
                let head = self.push(
                    ExprKind::Symbol(literal),
                    node.span.clone(),
                    ExprContext::Value,
                );
                let data = self.datum(form, ExprContext::Value)?;
                ExprKind::List(vec![head, data])
            }
            // Only scalar kinds can use ordinary analysis without resolving or
            // executing anything. Other reader facilities keep their errors.
            _ => return self.form(id, context),
        };
        let value = self.push(kind, node.span, context);
        self.attach_metadata(id, value, context, true)
    }

    fn metadata_entry(&self, node: NodeId, key: &str) -> Option<Form> {
        let metadata = self.generated.get(node.0)?.as_ref()?.metadata()?;
        metadata
            .children()
            .as_chunks::<2>()
            .0
            .iter()
            .find_map(|pair| {
                matches!(pair[0].data().inspect(), DatumView::Keyword(name)
                if name.namespace().map(|ns| format!("{}/", String::from_utf16_lossy(ns))).unwrap_or_default() + &String::from_utf16_lossy(name.name()) == key)
                .then(|| pair[1].clone())
            })
    }

    fn metadata_is(&self, node: NodeId, key: &str, expected: &str) -> bool {
        self.metadata_entry(node, key)
            .is_some_and(|v| match v.data().inspect() {
                DatumView::Boolean(value) => expected == if value { "true" } else { "false" },
                DatumView::Symbol(name) => {
                    name.namespace().is_none() && String::from_utf16_lossy(name.name()) == expected
                }
                _ => false,
            })
    }

    fn data_source(&mut self, text: &str) -> Result<ExprId, AnalysisError> {
        let source = Source::new("compiler-definition-metadata", text);
        let form = crate::compiler_reader::read_form(
            &source,
            &crate::compiler_reader::NamespaceView::new(self.namespace, &source),
        )
        .map_err(|e| AnalysisError {
            span: e.span.bytes(),
            kind: AnalysisErrorKind::MacroExpansion(e.to_string()),
        })?
        .expect("metadata form");
        let node = self.import_form(&form)?;
        self.datum(node, ExprContext::Value)
    }

    /// Whether analyzing `form` as a unit registered now can reach no
    /// compile-time engine and change nothing in the macro host, judged from
    /// the resolver as it stands at registration, which the unit's snapshot
    /// freezes (docs/compiler-concurrency.md, "As built (light-cljs-338)").
    /// Conservative: every list whose operator could name a macro other than
    /// the native `let`, `loop`, `fn` and `letfn` (imported, source and
    /// bootstrap macros alike), every intrinsic, nested definition and lazy
    /// reference, every symbol naming a macro, and every qualified or dotted
    /// symbol whose namespace analysis would record as an observation makes
    /// the unit ineligible. Whether the file defines macros does not enter.
    ///
    /// A call of a core macro the analyzer expands natively
    /// ([`crate::native_core_macros`]) is judged by what it expands to there
    /// (light-cljs-432): the walk expands it as analysis will, with stand-ins
    /// for the names it allocates, which come from the unit's scope without
    /// an engine, and goes on in the expansion instead of the call. A call
    /// the native expansion would leave to the engine, a definition's error
    /// among them, makes the unit ineligible, so a macro-free unit's
    /// analysis never declines one.
    fn macro_free_form(&self, form: &Form) -> bool {
        self.macro_free_datum(&form.data(), 0, false)
    }

    /// Whether the declaration bundle `form`, which the top-level pass took
    /// as the intrinsic `intrinsic` with the resolver its unit's snapshot
    /// freezes, is macro-free ([`Self::macro_free_form`], light-cljs-428).
    /// A type, record, protocol or extension is walked as code but for its
    /// methods' names, which name no call: its name, fields, protocols,
    /// targets, signatures, options, method parameters and bodies, so a
    /// method body is judged as a function's. Its analysis registers only
    /// the bundle's own products besides that
    /// ([`crate::macro_host::OwnDeclaration`]). A `defmethod` is judged by
    /// its native expansion, a `-add-method` call of a `fn`, as a call of a
    /// native core macro is. A `defmulti` defines a Var in its expansion
    /// and is never macro-free.
    fn macro_free_bundle(&self, intrinsic: &str, form: &Form) -> bool {
        use crate::compiler_data::DatumKind;
        let datum = form.data();
        let walk = |datum: &crate::compiler_data::Datum| self.macro_free_datum(datum, 1, false);
        if datum.metadata().is_some_and(|metadata| !walk(&metadata)) {
            return false;
        }
        let DatumKind::Collection {
            kind: CollectionKind::List,
            children,
        } = datum.kind()
        else {
            return false;
        };
        let Some((_, args)) = children.split_first() else {
            return false;
        };
        // A method's name is not analyzed as a symbol; the rest of it is.
        let part = |part: &crate::compiler_data::Datum| match part.kind() {
            DatumKind::Collection {
                kind: CollectionKind::List,
                children,
            } => {
                part.metadata().is_none_or(|metadata| walk(&metadata))
                    && children.split_first().is_some_and(|(name, rest)| {
                        matches!(name.kind(), DatumKind::Symbol(_))
                            && name.metadata().is_none_or(|metadata| walk(&metadata))
                            && rest.iter().all(walk)
                    })
            }
            _ => walk(part),
        };
        match intrinsic {
            "deftype" | "defrecord" | "defprotocol" | "extend-type" | "extend-protocol" => {
                args.iter().all(part)
            }
            // Its operator must be the core macro `expand_macro` expands
            // natively, as `symbol_use` judges one beyond the intrinsics.
            "defmethod" => {
                let DatumKind::Symbol(head) = children[0].kind() else {
                    return false;
                };
                let member = String::from_utf16_lossy(head.name());
                let qualifier = head.namespace().map(String::from_utf16_lossy);
                let spelled = match &qualifier {
                    Some(qualifier) => format!("{qualifier}/{member}"),
                    None => member.clone(),
                };
                if !matches!(self.macro_use(&member, qualifier.as_deref(), &spelled, true),
                    SymbolUse::NativeCore(name) if name == "defmethod")
                {
                    return false;
                }
                crate::native_core_macros::native_expansion(
                    "defmethod",
                    &datum,
                    self.namespace,
                    self.macro_host.conversion_node_limit(),
                )
                .is_some_and(|expanded| {
                    self.macro_free_datum(&expanded, 1, true)
                        && self.dropped_arguments_free(args, &expanded)
                })
            }
            _ => false,
        }
    }

    /// Whether `datum` is macro-free ([`Self::macro_free_form`]); with
    /// `expansion`, as part of a native core macro's expansion, whose
    /// generated `compiler-case*` and `cljs.core/lazy-seq` the analyzer
    /// lowers itself.
    fn macro_free_datum(
        &self,
        datum: &crate::compiler_data::Datum,
        depth: usize,
        expansion: bool,
    ) -> bool {
        use crate::compiler_data::DatumKind;
        // Deep forms take the serial path rather than a deep walk here.
        if depth > 256 {
            return false;
        }
        let walk = |datum: &crate::compiler_data::Datum| {
            self.macro_free_datum(datum, depth + 1, expansion)
        };
        // A generated `compiler-case*` reads its call from its metadata as
        // data (`:light-cljs/case-source`), which analysis does not analyze.
        let case = expansion
            && matches!(datum.kind(), DatumKind::Collection {
                kind: CollectionKind::List,
                children,
            } if children.first().is_some_and(|head| matches!(head.kind(),
                DatumKind::Symbol(name) if *name == crate::compiler_data::Name::new(None, "compiler-case*"))));
        if !case
            && let Some(metadata) = datum.metadata()
            && !walk(&metadata)
        {
            return false;
        }
        match datum.kind() {
            DatumKind::Nil
            | DatumKind::Boolean(_)
            | DatumKind::Integer(_)
            | DatumKind::Double(_)
            | DatumKind::Ratio { .. }
            | DatumKind::Character(_)
            | DatumKind::String(_)
            | DatumKind::Keyword(_) => true,
            DatumKind::Symbol(name) => self.macro_free_symbol(name, false),
            DatumKind::CompilerLiteral { payload, .. } => walk(payload),
            DatumKind::Collection {
                kind: CollectionKind::Vector | CollectionKind::Map | CollectionKind::Set,
                children,
            } => children.iter().all(walk),
            DatumKind::Collection {
                kind: CollectionKind::List,
                children,
            } => {
                let Some((operator, args)) = children.split_first() else {
                    return true;
                };
                if let DatumKind::Symbol(name) = operator.kind() {
                    let spelled = name
                        .namespace()
                        .is_none()
                        .then(|| String::from_utf16_lossy(name.name()));
                    if spelled.as_deref() == Some("quote") {
                        return true;
                    }
                    // What a native expansion generates of these the
                    // analyzer lowers as it lowers `case*` and `fn*`.
                    if expansion
                        && (spelled.as_deref() == Some("compiler-case*")
                            || *name
                                == crate::compiler_data::Name::new(Some("cljs.core"), "lazy-seq"))
                    {
                        return args.iter().all(walk);
                    }
                    // A template's named placeholders resolve symbols the
                    // walk does not see.
                    if spelled.as_deref() == Some("js*")
                        && !args.first().is_some_and(|template| {
                            matches!(template.kind(), DatumKind::String(text)
                                if !String::from_utf16_lossy(text)
                                    .split("~{")
                                    .skip(1)
                                    .any(|rest| !rest.starts_with('}')))
                        })
                    {
                        return false;
                    }
                    match self.symbol_use(name, true) {
                        SymbolUse::Free => {}
                        SymbolUse::Ineligible => return false,
                        // Analysis goes on in its expansion, which holds
                        // what of the call it analyzes.
                        SymbolUse::NativeCore(core) => {
                            return crate::native_core_macros::native_expansion(
                                &core,
                                datum,
                                self.namespace,
                                self.macro_host.conversion_node_limit(),
                            )
                            .is_some_and(|expanded| {
                                self.macro_free_datum(&expanded, depth + 1, true)
                                    && self.dropped_arguments_free(args, &expanded)
                            });
                        }
                    }
                } else if !walk(operator) {
                    return false;
                }
                args.iter().all(walk)
            }
            DatumKind::Collection { .. } => false,
        }
    }

    /// Whether what of the arguments `args` of a native core macro's call its
    /// expansion `expanded` leaves out, such as a `js-obj` value whose key
    /// comes again, is free taken as values: a call analysis does not take
    /// as the macro's, its operator a local, analyzes them all. What the
    /// expansion holds, by identity, it walks itself.
    fn dropped_arguments_free(
        &self,
        args: &[crate::compiler_data::Datum],
        expanded: &crate::compiler_data::Datum,
    ) -> bool {
        use crate::compiler_data::{Datum, DatumKind};
        use std::collections::HashSet;
        fn parts(datum: &Datum) -> impl Iterator<Item = Datum> + '_ {
            let children = match datum.kind() {
                DatumKind::Collection { children, .. } => children.to_vec(),
                DatumKind::CompilerLiteral { payload, .. } => vec![payload.clone()],
                _ => Vec::new(),
            };
            children.into_iter().chain(datum.metadata())
        }
        fn record(datum: &Datum, into: &mut HashSet<usize>) {
            into.insert(datum.identity());
            for part in parts(datum) {
                record(&part, into);
            }
        }
        // The argument datums the expansion holds, found without walking
        // into them.
        fn find(datum: &Datum, arguments: &HashSet<usize>, held: &mut HashSet<usize>) {
            if arguments.contains(&datum.identity()) {
                held.insert(datum.identity());
                return;
            }
            for part in parts(datum) {
                find(&part, arguments, held);
            }
        }
        let mut arguments = HashSet::new();
        for arg in args {
            record(arg, &mut arguments);
        }
        let mut held = HashSet::new();
        find(expanded, &arguments, &mut held);
        fn free(analyzer: &Analyzer<'_>, datum: &Datum, held: &HashSet<usize>) -> bool {
            if held.contains(&datum.identity()) {
                return true;
            }
            match datum.kind() {
                // A template's placeholders resolve what the walk does not see.
                DatumKind::Symbol(name) => {
                    *name != crate::compiler_data::Name::new(None, "js*")
                        && analyzer.macro_free_symbol(name, false)
                }
                DatumKind::Collection {
                    kind:
                        CollectionKind::List
                        | CollectionKind::Vector
                        | CollectionKind::Map
                        | CollectionKind::Set,
                    ..
                }
                | DatumKind::CompilerLiteral { .. } => {
                    parts(datum).all(|part| free(analyzer, &part, held))
                }
                DatumKind::Collection { .. } => false,
                _ => parts(datum).all(|part| free(analyzer, &part, held)),
            }
        }
        args.iter().all(|arg| free(self, arg, &held))
    }

    /// Whether symbol `name`, as an operator or a value, resolves without the
    /// macro host's engine or an observation ([`Self::macro_free_form`]).
    fn macro_free_symbol(&self, name: &crate::compiler_data::Name, operator: bool) -> bool {
        matches!(self.symbol_use(name, operator), SymbolUse::Free)
    }

    /// How analysis takes symbol `name` as an operator or a value, for
    /// [`Self::macro_free_form`].
    fn symbol_use(&self, name: &crate::compiler_data::Name, operator: bool) -> SymbolUse {
        let free = |free: bool| {
            if free {
                SymbolUse::Free
            } else {
                SymbolUse::Ineligible
            }
        };
        let member = String::from_utf16_lossy(name.name());
        let qualifier = name.namespace().map(String::from_utf16_lossy);
        let spelled = match &qualifier {
            Some(qualifier) => format!("{qualifier}/{member}"),
            None => member.clone(),
        };
        if let Some(qualifier) = &qualifier {
            let target = self.alias_target(qualifier);
            if !(qualifier == "js"
                || target == self.namespace
                || matches!(target.as_str(), "cljs.core" | "clojure.core")
                || self.aliases.iter().any(|(alias, _)| alias == qualifier)
                || self.requires.contains(&target))
                || target == LAZY_NAMESPACE
            {
                return SymbolUse::Ineligible;
            }
        } else if member.contains('.') {
            // Interop methods and fields, and constructors of undotted names.
            let method = member
                .strip_prefix(".-")
                .or_else(|| member.strip_prefix('.'));
            let constructor = member.strip_suffix('.');
            if !method
                .or(constructor)
                .is_some_and(|rest| !rest.is_empty() && !rest.contains('.'))
            {
                return SymbolUse::Ineligible;
            }
            if method.is_some() {
                return free(operator);
            }
        }
        if operator
            && qualifier.is_none()
            && matches!(
                member.as_str(),
                "if" | "do"
                    | "let*"
                    | "letfn*"
                    | "loop*"
                    | "recur"
                    | "try"
                    | "catch"
                    | "finally"
                    | "throw"
                    | "case*"
                    | "fn*"
                    | "set!"
                    | "new"
                    | "."
                    | "js*"
                    | "&"
            )
        {
            return SymbolUse::Free;
        }
        if matches!(
            member.as_str(),
            "def"
                | "ns"
                | "ns*"
                | "deftype*"
                | "defrecord*"
                | "var"
                | "macroexpand"
                | "macroexpand-1"
        ) {
            return SymbolUse::Ineligible;
        }
        // Any intrinsic the analyzer lowers itself, shadowed or not.
        if self
            .macro_host
            .definition_macro(self.namespace, &spelled)
            .is_some()
            || self.resolution.refers.iter().any(|(local, ns, name)| {
                *local == member && crate::compiler_names::is_definition_macro(ns, name)
            })
            || matches!(
                member.as_str(),
                "defmacro"
                    | "delay"
                    | "lazy-seq"
                    | "defonce"
                    | "goog-define"
                    | "declare"
                    | "binding"
                    | "with-redefs"
                    | "resolve"
                    | "require-macros"
                    | "use-macros"
                    | "require"
                    | "exists?"
                    | "with-out-str"
                    | "this-as"
                    | "await"
                    | "js-arguments"
                    | "copy-arguments"
                    | "reify"
                    | "satisfies?"
                    | "implements?"
                    | "defmulti"
                    | "defmethod"
                    | "defprotocol"
                    | "extend-type"
                    | "extend-protocol"
                    | "specify!"
                    | "specify"
                    | "deftype"
                    | "defrecord"
                    | "assert"
                    | "compiler-assert*"
                    | "compiler-namespace-view*"
                    | "compiler-case*"
                    | "loadable"
                    | "loadable-type"
            )
        {
            return SymbolUse::Ineligible;
        }
        self.macro_use(&member, qualifier.as_deref(), &spelled, operator)
    }

    /// How analysis takes symbol `spelled` (`qualifier`/`member`), which is
    /// no special form or intrinsic it lowers itself, as an operator or a
    /// value, for [`Self::symbol_use`]: whether it names a macro, and which.
    fn macro_use(
        &self,
        member: &str,
        qualifier: Option<&str>,
        spelled: &str,
        operator: bool,
    ) -> SymbolUse {
        let spelled = spelled.to_owned();
        // A core-aliased name resolves as the core one.
        let core = match qualifier {
            Some(qualifier)
                if self.alias_target(qualifier) == "cljs.core"
                    || self.alias_target(qualifier) == "clojure.core" =>
            {
                format!("cljs.core/{member}")
            }
            _ => spelled.clone(),
        };
        if self.macro_host.has_javascript_macro(self.namespace, &core)
            || self
                .macro_host
                .has_javascript_macro(self.namespace, &spelled)
        {
            return SymbolUse::Ineligible;
        }
        // Only core macros expand besides source ones; of those, these four
        // expand natively, with no engine, and so do the calls of those
        // `native_core_macros` expands that it would not leave to one.
        match self.macro_host.macro_name(self.namespace, &core, false) {
            Some((namespace, name))
                if matches!(namespace.as_str(), "cljs.core" | "clojure.core") =>
            {
                if !operator {
                    SymbolUse::Ineligible
                } else if matches!(name.as_str(), "let" | "loop" | "fn" | "letfn") {
                    SymbolUse::Free
                } else if crate::native_core_macros::native(&name) {
                    // A name the namespace shadows is no core macro to
                    // analysis (`Analyzer::expand_macro`): nothing to judge
                    // by expanding it.
                    let shadowed = self.macro_host.has_source_value(self.namespace, &spelled)
                        || self
                            .globals
                            .get(&(self.namespace.into(), spelled.clone()))
                            .is_some_and(|g| self.program.globals[g.0].declared)
                        || self.resolution.excludes.contains(&spelled)
                        || self
                            .resolution
                            .refers
                            .iter()
                            .any(|(local, _, _)| *local == spelled);
                    if shadowed {
                        SymbolUse::Ineligible
                    } else {
                        SymbolUse::NativeCore(name)
                    }
                } else {
                    SymbolUse::Ineligible
                }
            }
            _ => SymbolUse::Free,
        }
    }

    /// A deferred unit's definition-time environment, and what its resolution
    /// program shares with this one for appending the unit's analysis.
    fn definition_snapshot(
        &mut self,
    ) -> (
        crate::compilation_session::DefinitionSnapshot,
        crate::program_fragment::SharedPrefix,
    ) {
        let (resolution_program, shared) =
            crate::program_fragment::resolution_snapshot(&mut self.program);
        self.count_namespace_globals(self.program.globals.len());
        self.namespace_globals.1.freeze();
        let snapshot = crate::compilation_session::DefinitionSnapshot {
            namespace: self.namespace.into(),
            aliases: self.aliases.to_vec(),
            requires: self.requires.to_vec(),
            resolution: self.resolution.clone(),
            resolution_program,
            global_names: self.globals.clone(),
            namespace_globals: self.namespace_globals.clone(),
            record_layouts: self.record_layouts.clone(),
            session_namespaces: self.session_namespaces.clone(),
            options: self.options,
            unchecked_arrays: self.unchecked_arrays,
            source_index: self.source_index,
            definition_name: self.definition_name.clone(),
            definition_test: None,
            definition_test_unit: None,
            extension_frontier: self
                .macro_host
                .session_handle()
                .map_or(0, |s| s.extension_frontier()),
            names: crate::generated_names::child(),
            two_file: self.two_file.as_ref().map(|state| match state {
                TwoFileState::Compile {
                    compile_path,
                    runtime_path,
                    ..
                }
                | TwoFileState::DeferredCompile {
                    compile_path,
                    runtime_path,
                } => std::sync::Arc::new(TwoFileDeferred {
                    in_compile_half: true,
                    compile_path: compile_path.clone(),
                    runtime_path: runtime_path.clone(),
                    compile_bindings: None,
                }),
                TwoFileState::Runtime { compile_bindings } => {
                    std::sync::Arc::new(TwoFileDeferred {
                        in_compile_half: false,
                        compile_path: compile_bindings.compile_path.clone(),
                        runtime_path: compile_bindings.runtime_path.clone(),
                        compile_bindings: Some(compile_bindings.clone()),
                    })
                }
            }),
        };
        (snapshot, shared)
    }

    /// Analyze the deferred units registered so far, in registration
    /// order: once the source's top-level forms are analyzed, and in warning
    /// mode after each form until the namespace defines a macro of its own
    /// (`Analyzer::body`). A macro an initializer expands can then call any
    /// definition of its namespace, as when upstream loads a `.cljc` file as
    /// Clojure before its macros expand (`(declare f)`, a macro calling `f`,
    /// a use, then `(defn f ...)`, as in cuerdas.core).
    ///
    /// Each unit's warnings go where [`DeferredUnit::warnings_at`] says. When a
    /// unit fails, the source's warnings end at that unit's, as if analysis
    /// had stopped at its form.
    fn drain_deferred(&mut self) -> Result<(), AnalysisError> {
        self.drain_deferred_keeping(false)
    }

    /// At the end of a namespace's top-level pass, in warning mode, give the
    /// globals its drains after a form published, and the pass did not
    /// declare again, the flags they had before: a new one stays as a
    /// reservation. Later namespaces then resolve them as they do without
    /// warnings, from the namespace's drain point on, which publishes every
    /// unit's globals ([`NamespaceAnalysis::merge_front`]); they keep their
    /// IDs (docs/compiler-concurrency.md, "As built (light-cljs-391)").
    fn withhold_published(&mut self) {
        for (global, flags) in std::mem::take(&mut self.withheld) {
            flags.restore(&mut self.program.globals[global.0]);
        }
    }

    /// Record the namespace's macros in its reader context.
    fn refresh_reader_macros(&mut self) {
        let macros = self.macro_host.source_macro_names(self.namespace);
        if self.program.reader_contexts[self.namespace].macros != macros {
            self.program
                .reader_contexts
                .get_mut(self.namespace)
                .unwrap()
                .macros = macros;
        }
    }

    /// Appending a drained unit restores the reader context of its snapshot,
    /// which may predate the namespace's later macros, so they are recorded
    /// again, in every mode. As upstream, where the macros a namespace
    /// defines are its Vars, a runtime syntax quote of any of them then
    /// resolves in the namespace, not through cljs.core or a refer.
    fn refresh_reader_macros_after_drain(&mut self) {
        if self.defines_macros {
            self.refresh_reader_macros();
        }
    }

    /// In warning mode, a source failure (`result`) still reports the
    /// warnings of the units registered before it, as a drain after every
    /// form did: they are drained first, keeping the later forms' warnings,
    /// and the failure is the error, whether or not one of them fails.
    fn drained_before_failure<T>(
        &mut self,
        result: Result<T, AnalysisError>,
    ) -> Result<T, AnalysisError> {
        if result.is_err() && self.options.warning_mode {
            // The failure, not a unit's, is reported.
            let _ = self.drain_deferred_keeping(true);
        }
        result
    }

    /// At the end of a namespace's top-level pass, what its drain was
    /// before light-cljs-391: give the build's pool the units it takes, as
    /// one batch in unit order, and analyze the rest on this thread now,
    /// in unit order, recording what each charges
    /// ([`crate::compilation_session::CompilationSession::analyze_held`]);
    /// the first of them that fails ends that. All of them wait for the
    /// namespace's drain point ([`NamespaceAnalysis::merge_front`]), which
    /// takes and charges them in unit order whoever analyzed them, so that
    /// a namespace's units are the program's in the same order at every
    /// `--jobs` value (docs/compiler-concurrency.md, "As built
    /// (light-cljs-391)").
    fn dispatch_deferred(&mut self) {
        if self.registers_ahead {
            return;
        }
        let Some(session) = self.macro_host.session_handle() else {
            return;
        };
        let units = std::mem::take(&mut self.deferred);
        if session.is_local_overlay() {
            // Parallel top-level pass (Stage C): keep deferred units unanalyzed
            // until canonical publication assigns their canonical unit IDs and
            // submits them to the shared unit pool.
            self.dispatched = Some((units, Vec::new()));
            return;
        }
        let pooled_pairs =
            session.hold_and_poolable(units.iter().map(|d| d.unit), self.unit_slots.get() > 1);
        let charged = (
            self.macro_host.engine.expansions.get(),
            self.macro_host.engine.generated_nodes.get(),
        );
        let pooled =
            if !pooled_pairs.is_empty() && session.submit_units(pooled_pairs.clone(), charged) {
                pooled_pairs.into_iter().map(|(id, _)| id).collect()
            } else {
                session.note_charged(charged);
                Vec::new()
            };
        // The coordinator's engine starts here if one of the units may
        // enter one and nothing has started it, at every `--jobs` value: a
        // unit analyzed here would start it inside its analysis, and a
        // worker's unit where it is charged, after later namespaces'
        // top-level passes.
        if units.iter().any(|d| d.may_enter_engine) {
            self.macro_host.start_session_engine();
        }
        let mut given = pooled.iter().copied().peekable();
        for deferred in &units {
            if given.next_if_eq(&deferred.unit).is_some() {
                continue;
            }
            if session.analyze_held(deferred.unit, self.engine).is_err() {
                break;
            }
        }
        self.dispatched = Some((units, pooled));
    }

    fn drain_deferred_keeping(&mut self, keep_later: bool) -> Result<(), AnalysisError> {
        if self.registers_ahead || self.deferred.is_empty() {
            return Ok(());
        }
        let Some(session) = self.macro_host.session_handle() else {
            return Ok(());
        };
        let units = std::mem::take(&mut self.deferred);
        if session.is_local_overlay() {
            return self.drain_local_units(&session, units, keep_later);
        }
        // With `--jobs N`, the build pool analyzes the units given to it,
        // one batch in unit order, while this thread drains every unit in
        // order, as with one slot, waiting for those
        // (docs/compiler-concurrency.md, "As built (light-cljs-339)").
        // Do not submit a 1-unit batch: `drain_units` immediately blocks
        // waiting for it, turning per-form `warning_mode` drains into
        // sequential cross-thread ping-pongs with zero parallelism.
        let pooled_pairs = if self.unit_slots.get() > 1 && units.len() > 1 {
            session.poolable(units.iter().map(|d| d.unit))
        } else {
            Vec::new()
        };
        let charged = (
            self.macro_host.engine.expansions.get(),
            self.macro_host.engine.generated_nodes.get(),
        );
        let pooled: Vec<usize> =
            if !pooled_pairs.is_empty() && session.submit_units(pooled_pairs.clone(), charged) {
                pooled_pairs.into_iter().map(|(id, _)| id).collect()
            } else {
                session.note_charged(charged);
                Vec::new()
            };
        self.drain_units(&session, units, keep_later, &pooled)
    }

    /// Drain local overlay units inline on a parallel namespace worker
    /// (`warning_mode` form-by-form draining).
    fn drain_local_units(
        &mut self,
        session: &crate::compilation_session::CompilationSession,
        units: Vec<DeferredUnit>,
        keep_later: bool,
    ) -> Result<(), AnalysisError> {
        let mut position = units
            .first()
            .and_then(|d| d.warnings_at)
            .unwrap_or(usize::MAX)
            .min(self.warnings.len());
        let mut later = self.warnings.split_off(position).into_iter();
        let mut failure = None;
        for DeferredUnit {
            placeholder,
            unit,
            shared,
            warnings_at,
            ..
        } in units
        {
            let at = warnings_at.unwrap_or(usize::MAX);
            self.warnings
                .extend(later.by_ref().take(at.saturating_sub(position)));
            position = position.max(at);
            let (program, warnings) =
                match session.analyze_local(unit, self.engine, &self.macro_host.engine) {
                    Ok(analyzed) => analyzed,
                    Err(message) => {
                        failure =
                            Some(
                                session
                                    .local_diagnostic(unit)
                                    .unwrap_or_else(|| AnalysisError {
                                        span: self.program.exprs[placeholder.0].span.clone(),
                                        kind: AnalysisErrorKind::MacroExpansion(message),
                                    }),
                            );
                        break;
                    }
                };
            let drained = DrainedUnit {
                placeholder,
                unit,
                program,
                shared,
            };
            if let Some(drained_units) = &mut self.drained {
                publish_globals(
                    &mut self.program,
                    &mut self.globals,
                    &drained.program,
                    &drained.shared,
                    Some(&mut self.withheld),
                );
                drained_units.push(drained);
            }
            self.warnings.extend(warnings);
        }
        if failure.is_none() || keep_later {
            self.warnings.extend(later);
        }
        failure.map_or(Ok(()), Err)
    }

    /// Append `units` in order, analyzing each unless another thread has
    /// ([`Self::drain_deferred_keeping`]).
    fn drain_units(
        &mut self,
        session: &crate::compilation_session::CompilationSession,
        units: Vec<DeferredUnit>,
        keep_later: bool,
        pooled: &[usize],
    ) -> Result<(), AnalysisError> {
        // The pooled units, a subsequence of `units`.
        let mut pooled = pooled.iter().copied().peekable();
        // The source's warnings from the first unit's position on, which the
        // units' warnings are merged into. Positions only grow, and the
        // units without one come last.
        let mut position = units
            .first()
            .and_then(|d| d.warnings_at)
            .unwrap_or(usize::MAX)
            .min(self.warnings.len());
        let mut later = self.warnings.split_off(position).into_iter();
        let mut failure = None;
        for DeferredUnit {
            placeholder,
            unit,
            shared,
            warnings_at,
            ..
        } in units
        {
            let at = warnings_at.unwrap_or(usize::MAX);
            self.warnings
                .extend(later.by_ref().take(at.saturating_sub(position)));
            position = position.max(at);
            let analysis = if pooled.next_if_eq(&unit).is_some() {
                session.analyze_pooled(unit, self.engine)
            } else {
                session.analyze(unit, self.engine)
            };
            let (program, warnings) = match analysis {
                Ok(analyzed) => analyzed,
                Err(message) => {
                    failure = Some(session.diagnostic(unit).unwrap_or_else(|| AnalysisError {
                        span: self.program.exprs[placeholder.0].span.clone(),
                        kind: AnalysisErrorKind::MacroExpansion(message),
                    }));
                    break;
                }
            };
            let drained = DrainedUnit {
                placeholder,
                unit,
                program,
                shared,
            };
            match &mut self.drained {
                // A namespace's units merge after the next namespace's
                // top-level pass ([`NamespaceAnalysis::merge_front`]); the
                // catalog's copy is released now, as when they appended here.
                Some(drained_units) => {
                    publish_globals(
                        &mut self.program,
                        &mut self.globals,
                        &drained.program,
                        &drained.shared,
                        Some(&mut self.withheld),
                    );
                    drained_units.push(drained);
                    let _traced = crate::compile_trace::enter(
                        crate::compile_trace::Stage::Release,
                        self.source_index,
                        None,
                    );
                    session.release_application_ir(unit);
                }
                None => {
                    merge_unit(
                        &mut self.program,
                        &mut self.globals,
                        session,
                        drained,
                        self.source_index,
                        None,
                        true,
                    );
                }
            }
            self.warnings.extend(warnings);
        }
        if failure.is_none() || keep_later {
            self.warnings.extend(later);
        }
        failure.map_or(Ok(()), Err)
    }
    /// `(goog-define name default)`: as upstream, a definition whose default
    /// is a string, number or boolean literal, which a build may replace
    /// (`ApplicationOptions::defines`, `--define ns/name=value`). The Var is a
    /// `^:const` one, so nothing redefines or assigns it, and `Advanced`
    /// substitutes its value at every read (`crate::folding`).
    fn goog_define(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let [name, default] = args else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("goog-define requires a name and a default value"),
            ));
        };
        if !matches!(
            self.syntax.nodes[default.0].kind,
            NodeKind::Boolean(_)
                | NodeKind::Number(_)
                | NodeKind::SymbolicValue(_)
                | NodeKind::String(_)
        ) {
            return Err(self.error(
                *default,
                AnalysisErrorKind::InvalidForm(
                    "goog-define requires a string, number or boolean as default value",
                ),
            ));
        }
        let expr = self.definition(id, args, context, false)?;
        let raw = self.spelling(*name);
        let local = raw
            .rsplit_once('/')
            .map_or(raw, |(_, name)| name)
            .to_owned();
        if let Some(&global) = self.globals.get(&(self.namespace.to_owned(), local)) {
            let binding = &mut self.program.globals[global.0];
            binding.constant = true;
            binding.define = true;
        }
        Ok(expr)
    }

    fn definition(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
        once: bool,
    ) -> Result<ExprId, AnalysisError> {
        self.definition_inner(id, args, context, once, false)
    }

    fn definition_inner(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
        once: bool,
        declared_only: bool,
    ) -> Result<ExprId, AnalysisError> {
        if !(1..=3).contains(&args.len())
            || (once && args.len() != 2)
            || (args.len() == 3
                && !matches!(self.syntax.nodes[args[1].0].kind, NodeKind::String(_)))
        {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm(
                    "def requires a name, optional docstring and initializer",
                ),
            ));
        }
        if args.len() == 1 && context == ExprContext::Value {
            return Err(self.error(id, AnalysisErrorKind::Unsupported("uninitialized def in a value position (the reference emits invalid JavaScript)".into())));
        }
        let raw = self.spelling(args[0]);
        let name = if let Some((namespace, symbol)) = raw.split_once('/')
            && raw != "/"
        {
            self.validate_symbol(args[0])?;
            if namespace != self.namespace || symbol.is_empty() || symbol.contains(['/', '.']) {
                return Err(self.error(args[0], AnalysisErrorKind::InvalidBinding));
            }
            symbol.to_owned()
        } else {
            self.validate_symbol(args[0])?;
            if !matches!(self.syntax.nodes[args[0].0].kind, NodeKind::Symbol) {
                return Err(self.error(args[0], AnalysisErrorKind::InvalidBinding));
            }
            raw.to_owned()
        };
        if name.len() > 1
            && name.starts_with('*')
            && name.ends_with('*')
            && !self.metadata_is(args[0], "dynamic", "true")
        {
            self.warn(args[0], "non-dynamic-earmuffed-var", format!("{name} not declared dynamic and thus is not dynamically rebindable, but its name suggests otherwise. Please either indicate ^:dynamic {name} or change the name"));
        }
        let global = self.bind_declared_global(name, args[0], true)?;
        self.program.globals[global.0].constant = self.metadata_is(args[0], "const", "true");
        self.program.globals[global.0].boolean_tag = self.metadata_is(args[0], "tag", "boolean");
        let test_form = self.metadata_entry(args[0], "test");
        let mut entries = Vec::new();
        if let Some(metadata) = self
            .generated
            .get(args[0].0)
            .and_then(Option::as_ref)
            .and_then(Form::metadata)
        {
            for pair in metadata.children().as_chunks::<2>().0 {
                let key = match pair[0].data().inspect() {
                    DatumView::Keyword(name) if name.namespace().is_none() => {
                        String::from_utf16_lossy(name.name())
                    }
                    _ => String::new(),
                };
                if key == "test" {
                    continue;
                }
                let key_node = self.import_form(&pair[0])?;
                entries.push(self.datum(key_node, ExprContext::Value)?);
                let value = if key == "arglists" && pair[1].children().len() == 2 && pair[1].children().first().is_some_and(|f|
                    matches!(f.data().inspect(), DatumView::Symbol(name) if name.namespace().is_none() && String::from_utf16_lossy(name.name()) == "quote")) {
                    pair[1].children()[1].clone()
                } else { pair[1].clone() };
                let value = self.import_form(&value)?;
                entries.push(self.datum(value, ExprContext::Value)?);
            }
        }
        if args.len() == 3 {
            entries.push(self.data_source(":doc")?);
            entries.push(self.datum(args[1], ExprContext::Value)?);
        }
        self.definition_provenance(id, &mut entries)?;
        let metadata = self.push(
            ExprKind::Map(entries),
            self.syntax.nodes[id.0].span.clone(),
            ExprContext::Value,
        );
        if let Some(previous) = self.program.globals[global.0].metadata
            && self.metadata_value(previous, "declared").is_some()
            && let (Some(declared), Some(defined)) = (
                self.metadata_value(previous, "arglists"),
                self.metadata_value(metadata, "arglists"),
            )
        {
            let declared = self.datum_text(declared);
            let defined = self.datum_text(defined);
            if declared != defined {
                self.warn(
                    args[0],
                    "declared-arglists-mismatch",
                    format!(
                        "{}/{} declared arglists {declared} mismatch defined arglists {defined}",
                        self.namespace, self.program.globals[global.0].name
                    ),
                );
            }
        }
        self.program.globals[global.0].metadata = Some(metadata);
        // A `def` without a value assigns nothing, so it keeps what the
        // Var's last definition with one bound.
        let function = match args.get(if args.len() == 3 { 2 } else { 1 }) {
            Some(&init) => self.function_literal(init),
            None => self.macro_host.runtime_function(&format!(
                "{}/{}",
                self.namespace, self.program.globals[global.0].name
            )),
        };
        if !declared_only {
            let def_name = self.program.globals[global.0].name.clone();
            self.record_or_check_two_file_binding(
                args[0],
                &def_name,
                crate::macro_host::SourceBindingKind::Value,
            )?;
        }
        self.macro_host
            .register_runtime_var(
                self.namespace,
                &self.program.globals[global.0].name,
                self.metadata_is(args[0], "private", "true"),
                function,
            )
            .map_err(|e| self.error(args[0], AnalysisErrorKind::MacroExpansion(e)))?;
        // Registration precedes initializer/test analysis, so both see the live global.
        let previous_definition = self
            .definition_name
            .replace(self.program.globals[global.0].name.clone());
        let initializer = args.get(if args.len() == 3 { 2 } else { 1 }).copied();
        // Deferred initializers are analyzed as independent source units. Their
        // fresh depth cannot make a declaration in this value position legal.
        if let Some(init) = initializer
            && let NodeKind::Collection {
                kind: CollectionKind::List,
                children,
            } = &self.syntax.nodes[init.0].kind
            && let Some(&operator) = children.first()
            && matches!(self.spelling(operator), "ns" | "ns*")
        {
            return Err(self.error(
                operator,
                AnalysisErrorKind::InvalidForm(
                    "Namespace declarations must appear at the top-level.",
                ),
            ));
        }
        if initializer.is_some() {
            self.program.globals[global.0].type_descriptor = false;
        }
        let top_level = self.top_level;
        self.top_level = false;
        let init = if top_level && self.macro_host.defers_source_units() {
            let form = initializer
                .map(|node| self.compiler_read_form(node))
                .transpose()
                .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e.to_string())))?;
            let session = self
                .macro_host
                .session_handle()
                .expect("compilation session");
            // Only `--jobs N` dispatches macro-free units; a `:test` unit
            // is analyzed with its definition, through the session.
            let judged =
                test_form.is_none() && form.as_ref().is_some_and(|form| self.macro_free_form(form));
            let macro_free = self.unit_slots.get() > 1 && judged;
            let (mut snapshot, shared) = self.definition_snapshot();
            snapshot.definition_test = test_form.clone();
            // The build pool takes macro-free units, and with engines of its
            // own every unit but a `:test` one; a namespace kept on the main
            // isolate has one slot here.
            let pooled =
                self.unit_slots.get() > 1 && session.pools(macro_free, test_form.is_some());
            let unit = session
                .register_with_flags(
                    format!("{}/{}", self.namespace, self.program.globals[global.0].name),
                    form,
                    snapshot,
                    self.macro_host.macro_analysis_frame(),
                    once,
                    {
                        let form = self.compiler_read_form(args[0]).map_err(|e| {
                            self.error(id, AnalysisErrorKind::MacroExpansion(e.to_string()))
                        })?;
                        let loc = crate::compiler_data::DiagnosticLocation::from_span(&form.span());
                        format!("{}:{}:{}", loc.source, loc.line, loc.column)
                    },
                    macro_free,
                    pooled,
                )
                .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e)))?;
            Ok(unit.map(|unit| {
                let placeholder = self.push(
                    ExprKind::Nil,
                    self.syntax.nodes[initializer.unwrap().0].span.clone(),
                    ExprContext::Value,
                );
                let half = self.active_half();
                self.deferred.push(DeferredUnit {
                    placeholder,
                    unit,
                    shared,
                    warnings_at: None,
                    may_enter_engine: !judged,
                    macro_free,
                    half,
                });
                placeholder
            }))
        } else {
            initializer
                .map(|init| self.non_tail_form(init, ExprContext::Value))
                .transpose()
        };
        self.top_level = top_level;
        self.definition_name = previous_definition;
        let init = init?;
        if self.metadata_is(args[0], "macro", "true")
            && let Some(init) = init
            && matches!(self.program.exprs[init.0].kind, ExprKind::Fn { .. })
        {
            self.program.macro_functions.insert(init);
        }
        // Deferred units attach the callback while initializing the root in
        // either phase. Attaching it again here would evaluate metadata twice.
        let test = test_form
            .filter(|_| !(top_level && self.macro_host.defers_source_units()))
            .map(|f| {
                let node = self.import_form(&f)?;
                self.non_tail_form(node, ExprContext::Value)
            })
            .transpose()?;
        Ok(self.push(
            ExprKind::Def {
                global,
                init,
                test,
                once,
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn source_line_column(&mut self, offset: usize) -> Option<(usize, usize)> {
        self.macro_source
            .get_or_insert_with(|| {
                Source::new(
                    self.resolution
                        .source_name
                        .as_deref()
                        .unwrap_or(self.namespace),
                    self.source,
                )
            })
            .line_index()
            .line_column(offset)
    }

    fn definition_provenance(
        &mut self,
        id: NodeId,
        entries: &mut Vec<ExprId>,
    ) -> Result<(), AnalysisError> {
        // Compiler provenance is reserved even when the symbol supplies :file.
        // Owned forms also retain REPL line offsets and macro call-site spans;
        // indexing the current text alone would lose those locations.
        let (file, line, column) =
            if let Some(form) = self.generated.get(id.0).and_then(Option::as_ref) {
                let span = form.span();
                let (line, column) = span.source().line_column(span.bytes().start).unwrap();
                (span.source().name().to_owned(), line, column)
            } else {
                let (line, column) = self
                    .source_line_column(self.syntax.nodes[id.0].span.start)
                    .unwrap();
                (
                    self.resolution
                        .source_name
                        .as_deref()
                        .unwrap_or(self.namespace)
                        .to_owned(),
                    line,
                    column,
                )
            };
        entries.push(self.data_source(":file")?);
        let file = self.own_string(file.encode_utf16().collect());
        entries.push(self.push(
            ExprKind::String(file),
            self.syntax.nodes[id.0].span.clone(),
            ExprContext::Value,
        ));
        for (key, value) in [(":line", line.to_string()), (":column", column.to_string())] {
            entries.push(self.data_source(key)?);
            entries.push(self.data_source(&value)?);
        }
        Ok(())
    }

    fn declare_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        // Nonempty declarations have an undefined source value. Keep the
        // uninitialized Def so demand hosts register the declaration without
        // forcing its root; an empty declaration remains nil.
        let mut last = None;
        for &name in args {
            let text = self.spelling(name);
            let local_name = if let Some((namespace, member)) = text.split_once('/') {
                if namespace != self.namespace {
                    return Err(self.error(name, AnalysisErrorKind::InvalidBinding));
                }
                member.to_owned()
            } else {
                self.binding_name(name)?.to_owned()
            };
            let key = (self.namespace.to_owned(), local_name);
            // A declaration after a definition preserves previous analyzer metadata.
            if !self
                .globals
                .get(&key)
                .is_some_and(|g| self.program.globals[g.0].metadata.is_some())
            {
                self.definition_inner(id, &[name], ExprContext::Discard, false, true)?;
                let global = self.globals[&key];
                let marker = self.data_source(":declared")?;
                let yes = self.data_source("true")?;
                let metadata = self.program.globals[global.0].metadata.unwrap();
                if let ExprKind::Map(entries) = &mut self.program.exprs[metadata.0].kind {
                    entries.extend([marker, yes]);
                }
            }
            last = Some(self.globals[&key]);
        }
        let kind = last.map_or(ExprKind::Nil, |global| ExprKind::Def {
            global,
            init: None,
            test: None,
            once: false,
        });
        Ok(self.push(kind, self.syntax.nodes[id.0].span.clone(), context))
    }

    fn var_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        if args.len() != 1 || !matches!(self.syntax.nodes[args[0].0].kind, NodeKind::Symbol) {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("var requires one global symbol"),
            ));
        }
        let name = self.spelling(args[0]).to_owned();
        if let Some((namespace, local, metadata)) =
            self.macro_host.reflected_macro(self.namespace, &name)
        {
            let symbol = self.data_source(&format!("{namespace}/{local}"))?;
            let c = crate::compiler_data::DataBuilder;
            let metadata = metadata.unwrap_or_else(|| {
                c.map(&[(
                    c.keyword(crate::compiler_data::Name::new(None, "macro")),
                    c.boolean(true),
                )])
                .unwrap()
            });
            let quoted = c
                .list(&[
                    c.symbol(crate::compiler_data::Name::new(None, "quote")),
                    metadata,
                ])
                .unwrap();
            let original = self
                .compiler_read_form(id)
                .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e.to_string())))?;
            let expanded = Form::from_expansion(
                quoted,
                &original,
                crate::compiler_data::Name::new(None, "var"),
            );
            let node = self.import_form(&expanded)?;
            let metadata = self.non_tail_form(node, ExprContext::Value)?;
            let callee = self.push(
                ExprKind::CoreFn(CoreFnId::CompilerMacroVar),
                self.syntax.nodes[id.0].span.clone(),
                ExprContext::Value,
            );
            return Ok(self.push(
                ExprKind::Call {
                    callee,
                    args: vec![symbol, metadata],
                },
                self.syntax.nodes[id.0].span.clone(),
                context,
            ));
        }
        let locals = std::mem::take(&mut self.env);
        let previous_var = self.resolving_var;
        self.resolving_var = true;
        let resolved = self.resolve(args[0], &name);
        self.resolving_var = previous_var;
        self.env = locals;
        let resolved = resolved?;
        let (namespace, binding_name, metadata) = match &resolved {
            ExprKind::Global(global) => {
                let b = &self.program.globals[global.0];
                if let Some((namespace, name)) = b.name.rsplit_once('.') {
                    // A dotted definition writes a host path. Taking its Var
                    // resolves that host namespace/name, not the enclosing
                    // CLJS definition's spelling or source metadata.
                    let namespace = namespace.to_owned();
                    let name = name.to_owned();
                    // The public Var metadata expands its :test lookup into
                    // both a truth test and a property read. Both unresolved
                    // host-namespace references deliver analyzer warnings.
                    for _ in 0..2 {
                        if namespace != self.namespace && !self.required(&namespace) {
                            let path = namespace.replace('.', "/").replace('-', "_");
                            self.warn(args[0], "undeclared-ns", format!("No such namespace: {namespace}, could not locate {path}.lcljs, {path}.cljs, {path}.cljc, or JavaScript source providing \"{namespace}\""));
                        }
                        if !self
                            .globals
                            .get(&(namespace.clone(), name.clone()))
                            .is_some_and(|g| self.program.globals[g.0].declared)
                        {
                            self.warn(
                                args[0],
                                "undeclared-var",
                                format!("Use of undeclared Var {namespace}/{name}"),
                            );
                        }
                    }
                    (namespace, name, None)
                } else {
                    (b.namespace.clone(), b.name.clone(), b.metadata)
                }
            }
            ExprKind::CoreFn(core) => {
                // Aliases can share a runtime operation while retaining their
                // own public Var name, documentation and source arity metadata.
                let requested = name.rsplit('/').next().unwrap();
                let entries = || {
                    include_str!("core_var_metadata.tsv")
                        .lines()
                        .filter_map(|row| {
                            let (n, meta) = row.split_once('\t')?;
                            (CoreFnId::resolve(n) == Some(*core)).then_some((n, meta))
                        })
                };
                let canonical = entries()
                    .find(|(n, _)| *n == requested)
                    .or_else(|| entries().next());
                let (name, metadata) = if let Some((n, metadata)) = canonical {
                    (n.to_owned(), Some(self.data_source(metadata)?))
                } else {
                    (name.rsplit('/').next().unwrap().to_owned(), None)
                };
                ("cljs.core".into(), name, metadata)
            }
            _ => {
                return Err(self.error(
                    args[0],
                    AnalysisErrorKind::InvalidForm("var requires a global binding"),
                ));
            }
        };
        let value = self.push(
            resolved,
            self.syntax.nodes[args[0].0].span.clone(),
            ExprContext::Value,
        );
        let namespace = self.own_string(namespace.encode_utf16().collect());
        let name = self.own_string(binding_name.encode_utf16().collect());
        let symbol = NamedLiteralId(self.program.named_literals.len());
        self.program.named_literals.push(NamedLiteral {
            namespace: Some(namespace),
            name,
        });
        Ok(self.push(
            ExprKind::Var {
                definition: true,
                value,
                symbol,
                metadata,
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn resolve_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let symbol = args
            .first()
            .and_then(|&arg| match &self.syntax.nodes[arg.0].kind {
                NodeKind::Prefix {
                    kind: PrefixKind::Quote,
                    form,
                } => Some(*form),
                NodeKind::Collection {
                    kind: CollectionKind::List,
                    children,
                } if children.len() == 2 && self.spelling(children[0]) == "quote" => {
                    Some(children[1])
                }
                _ => None,
            });
        let Some(symbol) = symbol
            .filter(|s| args.len() == 1 && matches!(self.syntax.nodes[s.0].kind, NodeKind::Symbol))
        else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("Argument to resolve must be a quoted symbol"),
            ));
        };
        let name = self.spelling(symbol).to_owned();
        if self
            .macro_host
            .reflected_macro(self.namespace, &name)
            .is_some()
        {
            return self.var_form(id, &[symbol], context);
        }
        let resolved = self.resolve_target(symbol)?;
        let value = if let ExprKind::Local(local) = resolved {
            let (line, column) = self
                .source_line_column(self.program.locals[local.0].span.start)
                .unwrap();
            let metadata = self.data_source(&format!("{{:ns nil :name {name} :doc nil :file nil :line {line} :column {column} :test nil :arglists ()}}"))?;
            let value = self.push(
                resolved,
                self.syntax.nodes[symbol.0].span.clone(),
                ExprContext::Value,
            );
            let name = self.own_string(name.encode_utf16().collect());
            let sym = NamedLiteralId(self.program.named_literals.len());
            self.program.named_literals.push(NamedLiteral {
                namespace: None,
                name,
            });
            self.push(
                ExprKind::Var {
                    definition: false,
                    value,
                    symbol: sym,
                    metadata: Some(metadata),
                },
                self.syntax.nodes[id.0].span.clone(),
                context,
            )
        } else if let ExprKind::Global(global) = resolved {
            let binding = self.program.globals[global.0].clone();
            let value = self.push(
                resolved,
                self.syntax.nodes[symbol.0].span.clone(),
                ExprContext::Value,
            );
            let namespace = self.own_string(binding.namespace.encode_utf16().collect());
            let name = self.own_string(binding.name.encode_utf16().collect());
            let sym = NamedLiteralId(self.program.named_literals.len());
            self.program.named_literals.push(NamedLiteral {
                namespace: Some(namespace),
                name,
            });
            self.push(
                ExprKind::Var {
                    definition: binding.metadata.is_some(),
                    value,
                    symbol: sym,
                    metadata: binding.metadata,
                },
                self.syntax.nodes[id.0].span.clone(),
                context,
            )
        } else {
            self.var_form(id, &[symbol], context)?
        };

        let ExprKind::Var { value: root, .. } = self.program.exprs[value.0].kind else {
            unreachable!()
        };
        let test = self.push(
            ExprKind::BindingExists(root),
            self.syntax.nodes[id.0].span.clone(),
            ExprContext::Value,
        );
        let no = self.push(ExprKind::Nil, self.syntax.nodes[id.0].span.clone(), context);
        Ok(self.push(
            ExprKind::If {
                test,
                yes: value,
                no,
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    /// Target of `(resolve 'sym)`: probes for a local or Var without falling
    /// back to a host `JsGlobal` under `warning_mode`, and inherits
    /// `existence_target`'s suppression of `undeclared-ns`, `undeclared-var`,
    /// and `private-var-access` warnings (matching upstream `resolve` and Var
    /// literals `#'ns/private`), while preserving non-probe warnings such as
    /// `js-shadowed-by-local`.
    fn resolve_target(&mut self, node: NodeId) -> Result<ExprKind, AnalysisError> {
        let saved_warning_mode = self.options.warning_mode;
        self.options.warning_mode = false;
        let resolved = self.existence_target(node);
        self.options.warning_mode = saved_warning_mode;
        resolved
    }

    /// Target of `(exists? sym)` (and `(resolve 'sym)` with `warning_mode`
    /// temporarily disabled): resolves `node` or reserves an undeclared global,
    /// suppressing `undeclared-ns`, `undeclared-var`, and `private-var-access`
    /// probe warnings (matching upstream `exists?`, `resolve`, and Var literals
    /// `#'ns/private`) while preserving non-probe warnings such as
    /// `js-shadowed-by-local`. Under `warning_mode`, `exists?` retains its
    /// host-global fallback for unloaded namespaces.
    fn existence_target(&mut self, node: NodeId) -> Result<ExprKind, AnalysisError> {
        let name = self.spelling(node).to_owned();
        let warnings_len = self.warnings.len();
        let resolved = match self.resolve(node, &name) {
            Ok(value) => Ok(value),
            Err(AnalysisError {
                kind: AnalysisErrorKind::UnresolvedSymbol(_),
                ..
            }) => {
                let (namespace, name) = if let Some((ns, name)) = name.split_once('/') {
                    (self.alias_target(ns), name.to_owned())
                } else {
                    (self.namespace.to_owned(), name)
                };
                let global = self.reserve_global(&namespace, &name, node);
                Ok(ExprKind::Global(global))
            }
            Err(error) => Err(error),
        };
        let mut kept = warnings_len;
        for i in warnings_len..self.warnings.len() {
            if !matches!(
                self.warnings[i].kind,
                "undeclared-ns" | "undeclared-var" | "private-var-access"
            ) {
                self.warnings.swap(kept, i);
                kept += 1;
            }
        }
        self.warnings.truncate(kept);
        resolved
    }

    fn exists_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        if args.len() != 1 {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("exists? requires one argument"),
            ));
        }
        let symbolic = matches!(self.syntax.nodes[args[0].0].kind, NodeKind::Symbol);
        let value = if symbolic {
            let kind = self.existence_target(args[0])?;
            self.push(
                kind,
                self.syntax.nodes[args[0].0].span.clone(),
                ExprContext::Value,
            )
        } else {
            self.non_tail_form(args[0], ExprContext::Value)?
        };
        let kind = if symbolic {
            ExprKind::Exists(value)
        } else {
            let callee = self.push(
                ExprKind::CoreFn(CoreFnId::IsSome),
                self.syntax.nodes[id.0].span.clone(),
                ExprContext::Value,
            );
            ExprKind::Call {
                callee,
                args: vec![value],
            }
        };
        Ok(self.push(kind, self.syntax.nodes[id.0].span.clone(), context))
    }

    /// The namespace `qualifier` names in this namespace: an alias's target,
    /// or the qualifier itself.
    fn alias_target(&self, qualifier: &str) -> String {
        self.aliases
            .iter()
            .find(|(alias, _)| alias == qualifier)
            .map_or(qualifier, |(_, namespace)| namespace.as_str())
            .to_owned()
    }

    /// `(light.lazy/loadable app.editor/start)` or `(light.lazy/loadable
    /// app.editor)`, also through an alias of `light.lazy`: a literal Var or
    /// namespace a chunked build may load later (docs/code-splitting.md, "The
    /// loading API"). The namespace need not be required, and its Var need not
    /// be defined yet: the binding is reserved by name, as an existence probe
    /// reserves one, and the loader analyzes the namespace after this source.
    /// The program reports a Var its namespace never defines once every
    /// namespace is analyzed ([`NamespaceAnalysis::finish`]).
    fn loadable_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let lazy_error = AnalysisErrorKind::LazyTarget;
        let symbol = match args {
            [symbol] if matches!(self.syntax.nodes[symbol.0].kind, NodeKind::Symbol) => *symbol,
            _ => {
                return Err(self.error(
                    if args.len() == 1 { args[0] } else { id },
                    lazy_error(
                        "light.lazy/loadable requires one literal symbol naming a Var or a namespace"
                            .into(),
                    ),
                ));
            }
        };
        self.validate_symbol(symbol)?;
        let spelling = self.spelling(symbol).to_owned();
        let (namespace, name) = match spelling.split_once('/') {
            Some((qualifier, name)) if !qualifier.is_empty() && !name.is_empty() => {
                (self.alias_target(qualifier), Some(name.to_owned()))
            }
            _ => (spelling.clone(), None),
        };
        if !crate::compiler::valid_namespace(&namespace)
            || matches!(namespace.as_str(), "cljs.core" | "clojure.core")
        {
            return Err(self.error(
                symbol,
                lazy_error(format!(
                    "lazy target namespace {namespace} is not a source namespace"
                )),
            ));
        }
        if namespace == self.namespace {
            return Err(self.error(
                symbol,
                lazy_error(format!(
                    "lazy target {spelling} is in the current namespace {namespace}"
                )),
            ));
        }
        let global = name.map(|name| self.reserve_global(&namespace, &name, symbol));
        // The value is a `light.lazy/Loadable`, whose constructor the site reads
        // like any global; the namespace need not be analyzed yet (see
        // `NamespaceAnalysis::finish` for where it must be).
        let span = self.syntax.nodes[id.0].span.clone();
        let loadable_type = self.reserve_global(LAZY_NAMESPACE, "Loadable", id);
        let class = self.push(
            ExprKind::Global(loadable_type),
            span.clone(),
            ExprContext::Value,
        );
        let namespace = match self
            .program
            .lazy_namespaces
            .iter()
            .position(|existing| *existing == namespace)
        {
            Some(index) => index,
            None => {
                self.program.lazy_namespaces.push(namespace);
                self.program.lazy_namespaces.len() - 1
            }
        };
        let target = LazyTargetId(self.program.lazy_targets.len());
        let site = self.push(ExprKind::Loadable { target, class }, span, context);
        self.program.lazy_targets.push(LazyTarget {
            site,
            namespace,
            global,
        });
        Ok(site)
    }

    /// The global `namespace/name`, reserved by name as an existence probe
    /// reserves one when nothing has defined it yet.
    fn reserve_global(&mut self, namespace: &str, name: &str, node: NodeId) -> GlobalId {
        if let Some(&global) = self.globals.get_str(namespace, name) {
            return global;
        }
        let key = (namespace.to_owned(), name.to_owned());
        let global = GlobalId(self.program.globals.len());
        self.program.globals.push(GlobalBinding {
            type_descriptor: false,
            declared: false,
            unbound: false,
            constant: false,
            boolean_tag: false,
            define: false,
            metadata: None,
            namespace: namespace.to_owned(),
            name: name.to_owned(),
            span: self.syntax.nodes[node.0].span.clone(),
            source_index: self.source_index,
        });
        self.globals.insert(key, global);
        global
    }

    fn assignment_target(&mut self, node: NodeId) -> Result<ExprId, AnalysisError> {
        let target = self.non_tail_form(node, ExprContext::Value)?;
        let target = if let ExprKind::BooleanHint(inner) = self.program.exprs[target.0].kind {
            inner
        } else {
            target
        };
        match self.program.exprs[target.0].kind {
            ExprKind::Global(global) if self.program.globals[global.0].constant => {
                return Err(self.error(
                    node,
                    AnalysisErrorKind::InvalidForm("Can't set! a constant"),
                ));
            }
            ExprKind::Local(local)
                if self
                    .program
                    .field_bindings
                    .get(&local)
                    .is_some_and(|(_, mutable)| *mutable) => {}
            ExprKind::Global(_)
            | ExprKind::CoreFn(_)
            | ExprKind::JsGlobal(_)
            | ExprKind::Property { .. } => {}
            _ => {
                return Err(self.error(
                    node,
                    AnalysisErrorKind::InvalidForm("Can't set! local var or non-mutable field"),
                ));
            }
        }
        Ok(target)
    }

    fn set_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        if !(2..=3).contains(&args.len()) {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm(
                    "set! requires a target and value, or object, property and value",
                ),
            ));
        }
        if args.len() == 2
            && matches!(self.syntax.nodes[args[0].0].kind, NodeKind::Symbol)
            && self.spelling(args[0]) == "*unchecked-arrays*"
        {
            self.assignment_target(args[0])?;
            if let NodeKind::Boolean(value) = self.syntax.nodes[args[1].0].kind {
                self.unchecked_arrays = value;
            }
            // Non-REPL CLJS analyzes the RHS, then emits a no-op. In particular,
            // a computed boolean neither changes compiler state nor mutates the
            // runtime Var. Diagnostics and macro expansion still run on the RHS.
            self.non_tail_form(args[1], ExprContext::Value)?;
            return Ok(self.push(ExprKind::Nil, self.syntax.nodes[id.0].span.clone(), context));
        }
        let target = if args.len() == 3 {
            let target = self.dot_form(id, &args[..2], ExprContext::Value)?;
            if !matches!(self.program.exprs[target.0].kind, ExprKind::Property { .. }) {
                return Err(self.error(
                    args[1],
                    AnalysisErrorKind::InvalidForm("set! requires a property target"),
                ));
            }
            target
        } else {
            self.assignment_target(args[0])?
        };
        let value = self.non_tail_form(*args.last().unwrap(), ExprContext::Value)?;
        Ok(self.push(
            ExprKind::SetGlobal { target, value },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn binding_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&names, body)) = args.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("binding requires a vector"),
            ));
        };
        let pairs = self.vector(names, "binding requires a vector")?.to_vec();
        if pairs.len() % 2 != 0 {
            return Err(self.error(
                names,
                AnalysisErrorKind::InvalidForm("binding requires an even number of forms"),
            ));
        }
        let previous = self.recur_target.take();
        let result = (|| {
            let mut bindings = Vec::new();
            for pair in pairs.as_chunks::<2>().0 {
                if !matches!(self.syntax.nodes[pair[0].0].kind, NodeKind::Symbol) {
                    return Err(self.error(
                        pair[0],
                        AnalysisErrorKind::InvalidForm("binding requires global symbols"),
                    ));
                }
                let target = self.assignment_target(pair[0])?;
                let init = self.non_tail_form(pair[1], ExprContext::Value)?;
                bindings.push((target, init));
            }
            let body = self.body(body, self.syntax.nodes[id.0].span.clone(), context)?;
            Ok(self.push(
                ExprKind::Binding { bindings, body },
                self.syntax.nodes[id.0].span.clone(),
                context,
            ))
        })();
        self.recur_target = previous;
        result
    }

    /// `(await x)`, upstream's `cljs.core/await` macro, which asserts
    /// `(:async &env)`: legal only in the body of an `^:async` function, not
    /// in a nested plain function or at the top level.
    fn await_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        if !self.asynchronous {
            return Err(self.error(
                id,
                AnalysisErrorKind::MacroExpansion(
                    "Assert failed: await can only be used in async contexts\n(:async &env)".into(),
                ),
            ));
        }
        let &[value] = args else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("await requires one argument"),
            ));
        };
        let value = self.non_tail_form(value, ExprContext::Value)?;
        Ok(self.push(
            ExprKind::Await(value),
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn this_as(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&name, body)) = args.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("this-as requires a binding"),
            ));
        };
        let span = self.syntax.nodes[id.0].span.clone();
        self.env.scopes.push(Vec::new());
        let result = (|| {
            let local = self.bind(name)?;
            let body = self.body(
                body,
                span.clone(),
                if context == ExprContext::Value {
                    ExprContext::Return
                } else {
                    context
                },
            )?;
            Ok(self.push(
                ExprKind::ThisAs {
                    binding: local,
                    body,
                },
                span,
                context,
            ))
        })();
        self.env.scopes.pop();
        result
    }

    /// Whether `node` is a function literal, as upstream's analyzer marks a
    /// `def` of one `:fn-var`: a `fn*` form or a call of the core `fn`
    /// macro, which `defn` expands to.
    fn function_literal(&self, node: NodeId) -> bool {
        let NodeKind::Collection {
            kind: CollectionKind::List,
            children,
        } = &self.syntax.nodes[node.0].kind
        else {
            return false;
        };
        let Some(&head) = children.first() else {
            return false;
        };
        if !matches!(self.syntax.nodes[head.0].kind, NodeKind::Symbol) {
            return false;
        }
        match self.spelling(head) {
            "fn*" | "cljs.core/fn" | "clojure.core/fn" => true,
            "fn" => {
                self.lookup("fn").is_none()
                    && !self.macro_host.has_source_value(self.namespace, "fn")
                    && !self.resolution.excludes.iter().any(|name| name == "fn")
                    && !self
                        .resolution
                        .refers
                        .iter()
                        .any(|(local, _, _)| local == "fn")
            }
            _ => false,
        }
    }

    /// Bind `self.namespace/name` as a declared global, promoting any existing
    /// reservation (from `exists?`, `resolve`, `loadable`, or warning mode) or
    /// reload-unbound entry so later references resolve to it.
    fn bind_declared_global(
        &mut self,
        name: String,
        node: NodeId,
        reject_constant: bool,
    ) -> Result<GlobalId, AnalysisError> {
        if let Some(&global) = self.globals.get_str(self.namespace, &name) {
            if reject_constant && self.program.globals[global.0].constant {
                return Err(self.error(
                    node,
                    AnalysisErrorKind::InvalidForm("Can't redefine a constant"),
                ));
            }
            if !self.withheld.is_empty() {
                self.withheld.remove(&global);
            }
            let binding = &mut self.program.globals[global.0];
            let was_unbound = binding.unbound;
            binding.declared = true;
            binding.unbound = false;
            if was_unbound {
                self.rebind_namespace_global(global);
            }
            return Ok(global);
        }
        let global = GlobalId(self.program.globals.len());
        let key = (self.namespace.to_owned(), name.clone());
        self.program.globals.push(GlobalBinding {
            type_descriptor: false,
            declared: true,
            unbound: false,
            constant: false,
            boolean_tag: false,
            define: false,
            metadata: None,
            namespace: self.namespace.into(),
            name,
            span: self.syntax.nodes[node.0].span.clone(),
            source_index: self.source_index,
        });
        self.globals.insert(key, global);
        Ok(global)
    }

    /// Declare the global `node` names; `function` says whether its value
    /// is a function, as a protocol method's is.
    fn declare_global(&mut self, node: NodeId, function: bool) -> Result<GlobalId, AnalysisError> {
        let name = self.binding_name(node)?.to_owned();
        self.record_or_check_two_file_binding(
            node,
            &name,
            crate::macro_host::SourceBindingKind::Value,
        )?;
        self.macro_host
            .register_runtime_var(
                self.namespace,
                &name,
                self.metadata_is(node, "private", "true"),
                function,
            )
            .map_err(|e| self.error(node, AnalysisErrorKind::MacroExpansion(e)))?;
        self.bind_declared_global(name, node, false)
    }

    fn protocol_predicate_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
        direct: bool,
    ) -> Result<ExprId, AnalysisError> {
        if args.len() != 2 || !matches!(self.syntax.nodes[args[0].0].kind, NodeKind::Symbol) {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm(
                    "protocol predicate requires a protocol symbol and value",
                ),
            ));
        }
        let spelling = self.spelling(args[0]).to_owned();
        let locals = std::mem::take(&mut self.env);
        let resolved = self.resolve(args[0], &spelling);
        self.env = locals;
        let protocol = self.non_tail_form(args[0], ExprContext::Value)?;
        let value = self.non_tail_form(args[1], ExprContext::Value)?;
        let kind = match resolved {
            Ok(ExprKind::CoreFn(_)) => {
                let callee = self.push(
                    ExprKind::CoreFn(if direct {
                        CoreFnId::Implements
                    } else {
                        CoreFnId::Satisfies
                    }),
                    self.syntax.nodes[id.0].span.clone(),
                    ExprContext::Value,
                );
                ExprKind::Call {
                    callee,
                    args: vec![protocol, value],
                }
            }
            resolved => {
                let key = if let Ok(ExprKind::Global(global)) = resolved {
                    let b = &self.program.globals[global.0];
                    format!("{}/{}", b.namespace, b.name)
                } else if let Some((ns, name)) = spelling.split_once('/') {
                    let ns = self
                        .aliases
                        .iter()
                        .find(|(alias, _)| alias == ns)
                        .map_or(ns, |(_, target)| target.as_str());
                    format!("{ns}/{name}")
                } else {
                    format!("{}/{spelling}", self.namespace)
                };
                ExprKind::ProtocolPredicate {
                    protocol,
                    value,
                    key,
                    direct,
                }
            }
        };
        Ok(self.push(kind, self.syntax.nodes[id.0].span.clone(), context))
    }

    fn protocol_metadata(&mut self, global: GlobalId, entries: Vec<ExprId>) {
        let metadata = self.program.globals[global.0].metadata.unwrap();
        let ExprKind::Map(existing) = &mut self.program.exprs[metadata.0].kind else {
            unreachable!()
        };
        existing.extend(entries);
    }

    // Source macro construction preserves the declaration's metadata, but its
    // dispatch and method bodies are expanded only when the bundle is analyzed.
    fn multimethod_declaration_stub(
        &mut self,
        expanded: NodeId,
        context: ExprContext,
        definition: bool,
    ) -> Result<ExprId, AnalysisError> {
        let NodeKind::Collection { children, .. } = self.syntax.nodes[expanded.0].kind.clone()
        else {
            return Err(self.error(
                expanded,
                AnalysisErrorKind::InvalidForm("invalid multimethod expansion"),
            ));
        };
        let target = children[1];
        if definition {
            let expr = self.definition(expanded, &[target], ExprContext::Discard, false)?;
            if let ExprKind::Def { once, .. } = &mut self.program.exprs[expr.0].kind {
                *once = true;
            }
            self.program.exprs[expr.0].context = context;
            Ok(expr)
        } else {
            let span = self.syntax.nodes[expanded.0].span.clone();
            let target = if matches!(self.syntax.nodes[target.0].kind, NodeKind::Symbol) {
                self.non_tail_form(target, ExprContext::Value)?
            } else {
                self.push(ExprKind::Nil, span.clone(), ExprContext::Value)
            };
            let callee = self.push(
                ExprKind::CoreFn(CoreFnId::AddMethod),
                span.clone(),
                ExprContext::Value,
            );
            Ok(self.push(
                ExprKind::Call {
                    callee,
                    args: vec![target],
                },
                span,
                context,
            ))
        }
    }

    // A value-position owner (let/if/try/etc.) installs nested definitions only
    // when demanded. Keep its already analyzed IR: replaying the source would
    // expand macros twice and lose the original expansion frontier.
    fn catalog_definition_group(
        &mut self,
        id: NodeId,
        expr: ExprId,
    ) -> Result<ExprId, AnalysisError> {
        let Some(session) = self.macro_host.session_handle() else {
            return Ok(expr);
        };
        let mut products = Vec::new();
        let mut pending = vec![expr];
        while let Some(value) = pending.pop() {
            match &self.program.exprs[value.0].kind {
                // Function/method bodies install definitions on invocation, not
                // when the enclosing function or object is constructed.
                ExprKind::Fn { .. }
                | ExprKind::Reify { .. }
                | ExprKind::DefType { .. }
                | ExprKind::ExtendType { .. } => continue,
                ExprKind::Def {
                    global,
                    init: Some(_),
                    ..
                } if !products.contains(global) => {
                    products.push(*global);
                }
                _ => (),
            }
            crate::program_fragment::visit_children(&self.program.exprs[value.0].kind, |child| {
                pending.push(child);
            });
        }
        if products.is_empty() {
            return Ok(expr);
        }
        let form = self
            .compiler_read_form(id)
            .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e.to_string())))?;
        let loc = crate::compiler_data::DiagnosticLocation::from_span(&form.span());
        let snapshot = self.definition_snapshot().0;
        let analyzed = crate::program_fragment::expression_snapshot(&mut self.program, expr);
        session
            .register_bundle(
                &self.program,
                crate::compilation_session::BundleRegistration {
                    products: &products,
                    extensions: &[],
                    once: false,
                    form,
                    snapshot,
                    host: self.macro_host.macro_analysis_frame(),
                    location: format!("{}:{}:{}", loc.source, loc.line, loc.column),
                    analyzed: Some(analyzed),
                },
            )
            .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e)))?;
        Ok(expr)
    }

    /// Only supported source-level top-level declarations are replayable bundles.
    /// Nested declarations, reify and specify! keep ordinary expression semantics.
    /// `intrinsic` is the form's operator as analysis took it.
    fn catalog_bundle(
        &mut self,
        id: NodeId,
        expr: ExprId,
        intrinsic: &str,
    ) -> Result<ExprId, AnalysisError> {
        if !self.top_level || !self.macro_host.defers_source_units() {
            return Ok(expr);
        }
        let Some(session) = self.macro_host.session_handle() else {
            return Ok(expr);
        };
        let mut products = Vec::new();
        // The products whose values are functions: protocol methods and
        // type factories.
        let mut functions = Vec::new();
        let mut once = false;
        let mut extensions = Vec::new();
        let mut work = vec![expr];
        while let Some(value) = work.pop() {
            match &self.program.exprs[value.0].kind {
                ExprKind::Def {
                    global, once: true, ..
                } => {
                    products.push(*global);
                    once = true;
                }
                ExprKind::Call { callee, args }
                    if matches!(
                        self.program.exprs[callee.0].kind,
                        ExprKind::CoreFn(CoreFnId::AddMethod)
                    ) =>
                {
                    let target = args.first().and_then(|target| {
                        if let ExprKind::Global(global) = self.program.exprs[target.0].kind {
                            let binding = &self.program.globals[global.0];
                            session
                                .multifn_target(&format!("{}/{}", binding.namespace, binding.name))
                        } else {
                            None
                        }
                    });
                    // Unknown and computed targets follow the conservative
                    // null-selector policy used by computed extend-type.
                    extensions.push((
                        target.map_or_else(|| "multifn:*".into(), |name| format!("multifn:{name}")),
                        None,
                        format!(
                            "method@{}:{}",
                            self.source_index, self.syntax.nodes[id.0].span.start
                        ),
                    ));
                }
                ExprKind::DefProtocol {
                    global, methods, ..
                } => {
                    products.push(*global);
                    products.extend(methods.iter().map(|m| m.global));
                    functions.extend(methods.iter().map(|m| m.global));
                }
                ExprKind::DefType { global, layout, .. } => {
                    products.push(*global);
                    products.extend(layout.constructor);
                    products.extend(layout.map_constructor);
                    functions.extend(layout.constructor);
                    functions.extend(layout.map_constructor);
                    if self.options.warning_mode {
                        self.record_fields.insert(*global, layout.fields.len());
                    }
                }
                ExprKind::Do(forms) => work.extend(forms.iter().rev()),
                ExprKind::ExtendType {
                    instance,
                    target,
                    methods,
                    ..
                } => {
                    let selector = if *instance {
                        None
                    } else {
                        match &self.program.exprs[target.0].kind {
                            ExprKind::String(s) => {
                                Some(String::from_utf16_lossy(&self.program.strings[s.0]))
                            }
                            ExprKind::Global(g) if self.program.globals[g.0].type_descriptor => {
                                let b = &self.program.globals[g.0];
                                Some(format!("@{}/{}", b.namespace, b.name))
                            }
                            _ => None,
                        }
                    };
                    let identity = match &self.program.exprs[target.0].kind {
                        ExprKind::Global(g) => {
                            let b = &self.program.globals[g.0];
                            format!("{}/{}", b.namespace, b.name)
                        }
                        _ => selector.clone().unwrap_or_else(|| {
                            format!("target@{}", self.program.exprs[target.0].span.start)
                        }),
                    };
                    for (dispatch, method) in methods {
                        let key = match dispatch {
                            MethodDispatch::Protocol(k) | MethodDispatch::Builtin(k) => k,
                        };
                        let protocol = if method.params.is_empty() {
                            key.as_str()
                        } else {
                            key.rsplit_once('/').map_or(key.as_str(), |(p, _)| p)
                        };
                        let entry = (protocol.to_owned(), selector.clone(), identity.clone());
                        if !extensions.contains(&entry) {
                            extensions.push(entry);
                        }
                    }
                }
                _ => (),
            }
        }
        for g in &products {
            let (ns, name) = {
                let b = &self.program.globals[g.0];
                (b.namespace.clone(), b.name.clone())
            };
            if ns == self.namespace {
                self.record_or_check_two_file_binding(
                    id,
                    &name,
                    crate::macro_host::SourceBindingKind::Value,
                )?;
            }
            let function =
                functions.contains(g) || self.macro_host.runtime_function(&format!("{ns}/{name}"));
            self.macro_host
                .register_runtime_var(&ns, &name, false, function)
                .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e)))?;
        }
        let form = self
            .compiler_read_form(id)
            .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e.to_string())))?;
        let loc = crate::compiler_data::DiagnosticLocation::from_span(&form.span());
        // Judged only where several slots dispatch it, so one slot does no
        // new work; the dispatch starts the coordinator's engine for a
        // bundle at every slot count, as before.
        let macro_free = self.unit_slots.get() > 1 && self.macro_free_bundle(intrinsic, &form);
        let pooled = self.unit_slots.get() > 1 && session.pools_bundle(macro_free);
        let (snapshot, shared) = self.definition_snapshot();
        let unit = session
            .register_bundle_with_flags(
                &self.program,
                crate::compilation_session::BundleRegistration {
                    products: &products,
                    extensions: &extensions,
                    once,
                    form,
                    snapshot,
                    host: self.macro_host.macro_analysis_frame(),
                    location: format!("{}:{}:{}", loc.source, loc.line, loc.column),
                    analyzed: None,
                },
                macro_free,
                pooled,
            )
            .map_err(|e| self.error(id, AnalysisErrorKind::MacroExpansion(e)))?;
        self.program.exprs[expr.0].kind = ExprKind::Nil;
        let half = self.active_half();
        self.deferred.push(DeferredUnit {
            placeholder: expr,
            unit,
            shared,
            warnings_at: None,
            may_enter_engine: true,
            macro_free,
            half,
        });
        Ok(expr)
    }

    fn defprotocol_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&name, specs)) = args.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("defprotocol requires a name"),
            ));
        };
        // The protocol and its methods are the bundle's own products: no
        // code is analyzed here, so a macro-free unit may declare them.
        let _declaring = crate::macro_host::OwnDeclaration::enter();
        let global = self.declare_global(name, false)?;
        self.program.globals[global.0].type_descriptor = false;
        self.definition(id, &[name], ExprContext::Discard, false)?;
        let protocol_name = format!("{}/{}", self.namespace, self.program.globals[global.0].name);
        let mut metadata = vec![
            self.data_source(":protocol-symbol")?,
            self.data_source("true")?,
        ];
        let mut methods = Vec::new();
        let mut sigs = Vec::new();
        let mut via_metadata = false;
        let mut specs = specs.iter();
        while let Some(&spec) = specs.next() {
            if matches!(self.syntax.nodes[spec.0].kind, NodeKind::String(_)) {
                metadata.extend([
                    self.data_source(":doc")?,
                    self.datum(spec, ExprContext::Value)?,
                ]);
                continue;
            }
            if matches!(self.syntax.nodes[spec.0].kind, NodeKind::Keyword { .. }) {
                let value = *specs.next().ok_or_else(|| {
                    self.error(
                        spec,
                        AnalysisErrorKind::InvalidForm("protocol option requires a value"),
                    )
                })?;
                if self.spelling(spec) == ":extend-via-metadata" {
                    via_metadata = !matches!(self.spelling(value), "nil" | "false");
                }
                metadata.extend([
                    self.datum(spec, ExprContext::Value)?,
                    self.datum(value, ExprContext::Value)?,
                ]);
                continue;
            }
            let NodeKind::Collection {
                kind: CollectionKind::List,
                children,
            } = self.syntax.nodes[spec.0].kind.clone()
            else {
                return Err(self.error(
                    spec,
                    AnalysisErrorKind::InvalidForm(
                        "protocol methods require a name and parameter vectors",
                    ),
                ));
            };
            let Some((&name, signatures)) = children.split_first() else {
                return Err(self.error(
                    spec,
                    AnalysisErrorKind::InvalidForm("empty protocol method"),
                ));
            };
            let method = self.declare_global(name, true)?;
            self.definition(spec, &[name], ExprContext::Discard, false)?;
            let mut arities = Vec::new();
            let mut variadic = None;
            let mut arglists = Vec::new();
            let mut doc = self.data_source("nil")?;
            for (i, &signature) in signatures.iter().enumerate() {
                if matches!(self.syntax.nodes[signature.0].kind, NodeKind::String(_))
                    && i + 1 == signatures.len()
                {
                    doc = self.datum(signature, ExprContext::Value)?;
                    continue;
                }
                let params =
                    self.vector(signature, "protocol signatures require parameter vectors")?;
                if let Some(index) = params.iter().position(|&p| self.spelling(p) == "&")
                    && (index == 0
                        || index + 2 != params.len()
                        || variadic.replace(index).is_some())
                {
                    return Err(self.error(
                        signature,
                        AnalysisErrorKind::InvalidForm("invalid variadic protocol signature"),
                    ));
                }
                if params.is_empty() {
                    return Err(self.error(
                        signature,
                        AnalysisErrorKind::InvalidForm("protocol methods require a receiver"),
                    ));
                }
                if arities.contains(&params.len()) {
                    return Err(self.error(
                        signature,
                        AnalysisErrorKind::InvalidForm("duplicate protocol method arity"),
                    ));
                }
                arities.push(params.len());
                arglists.push(self.datum(signature, ExprContext::Value)?);
            }
            if arities.is_empty() {
                return Err(self.error(
                    spec,
                    AnalysisErrorKind::InvalidForm("protocol method requires a signature"),
                ));
            }
            let span = self.syntax.nodes[spec.0].span.clone();
            let arglists = self.push(ExprKind::List(arglists), span.clone(), ExprContext::Value);
            let method_metadata = vec![
                self.data_source(":protocol")?,
                self.data_source(&protocol_name)?,
                self.data_source(":doc")?,
                doc,
                self.data_source(":arglists")?,
                arglists,
            ];
            self.protocol_metadata(method, method_metadata);
            let method_name = self.program.globals[method.0].name.clone();
            sigs.push(self.data_source(&format!(":{method_name}"))?);
            let entries = vec![
                self.data_source(":name")?,
                self.datum(name, ExprContext::Value)?,
                self.data_source(":arglists")?,
                arglists,
                self.data_source(":doc")?,
                doc,
            ];
            sigs.push(self.push(ExprKind::Map(entries), span, ExprContext::Value));
            methods.retain(|m: &ProtocolMethod| m.global != method);
            methods.push(ProtocolMethod {
                global: method,
                key: format!("{protocol_name}/{method_name}"),
                arities,
                variadic,
            });
        }
        metadata.push(self.data_source(":sigs")?);
        metadata.push(self.push(
            ExprKind::Map(sigs),
            self.syntax.nodes[id.0].span.clone(),
            ExprContext::Value,
        ));
        self.protocol_metadata(global, metadata);
        self.program.protocols.insert(global, methods.clone());
        Ok(self.push(
            ExprKind::DefProtocol {
                global,
                methods,
                via_metadata,
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn extend_type_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&target, methods)) = args.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("extend-type requires a type"),
            ));
        };
        let target = if matches!(self.syntax.nodes[target.0].kind, NodeKind::Metadata { .. }) {
            self.expand_reader(target)?
        } else {
            target
        };
        if !matches!(
            self.syntax.nodes[target.0].kind,
            NodeKind::Symbol | NodeKind::Nil
        ) {
            return Err(self.error(
                target,
                AnalysisErrorKind::InvalidForm("extension target must be a type symbol or nil"),
            ));
        }
        let instance = self.metadata_entry(target, "extend").is_some_and(|v| matches!(v.data().inspect(), DatumView::Keyword(name) if name.name() == "instance".encode_utf16().collect::<Vec<_>>()));
        let name = self.spelling(target).to_owned();
        let native = !instance
            && matches!(
                name.as_str(),
                "nil"
                    | "default"
                    | "object"
                    | "string"
                    | "symbol"
                    | "bigint"
                    | "number"
                    | "boolean"
                    | "array"
                    | "function"
            );
        let target = if native {
            let native = match name.as_str() {
                "nil" => "null",
                "default" => "_",
                n => n,
            };
            let text = self.own_string(native.encode_utf16().collect());
            self.push(
                ExprKind::String(text),
                self.syntax.nodes[target.0].span.clone(),
                ExprContext::Value,
            )
        } else {
            self.non_tail_form(target, ExprContext::Value)?
        };
        let fields = self.type_fields.clone().unwrap_or_default();
        let methods = self.object_methods(id, methods, &fields, false, native)?;
        Ok(self.push(
            ExprKind::ExtendType {
                instance,
                return_target: false,
                target,
                methods,
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn specify_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
        copy: bool,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&target, methods)) = args.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("specify requires a value"),
            ));
        };
        let mut target = self.non_tail_form(target, ExprContext::Value)?;
        if copy {
            let callee = self.push(
                ExprKind::CoreFn(CoreFnId::Clone),
                self.syntax.nodes[id.0].span.clone(),
                ExprContext::Value,
            );
            target = self.push(
                ExprKind::Call {
                    callee,
                    args: vec![target],
                },
                self.syntax.nodes[id.0].span.clone(),
                ExprContext::Value,
            );
        }
        let methods = self.object_methods(id, methods, &[], false, false)?;
        Ok(self.push(
            ExprKind::ExtendType {
                instance: true,
                return_target: true,
                target,
                methods,
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn extend_protocol_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&protocol, rest)) = args.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("extend-protocol requires a protocol"),
            ));
        };
        let mut specifications: Vec<Vec<NodeId>> = Vec::new();
        let mut i = 0;
        while i < rest.len() {
            let target = rest[i];
            i += 1;
            let mut args = vec![target, protocol];
            while i < rest.len()
                && matches!(
                    self.syntax.nodes[rest[i].0].kind,
                    NodeKind::Collection {
                        kind: CollectionKind::List,
                        ..
                    }
                )
            {
                args.push(rest[i]);
                i += 1;
            }
            if let Some(previous) = specifications
                .iter_mut()
                .find(|previous| self.spelling(previous[0]) == self.spelling(target))
            {
                *previous = args;
            } else {
                specifications.push(args);
            }
        }
        let forms = specifications
            .iter()
            .map(|args| self.extend_type_form(id, args, ExprContext::Discard))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(self.push(
            ExprKind::Do(forms),
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn assert_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        if !(1..=2).contains(&args.len()) {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("assert requires a condition and optional message"),
            ));
        }
        if !self.macro_host.assertions_enabled() {
            return Ok(self.push(ExprKind::Nil, self.syntax.nodes[id.0].span.clone(), context));
        }
        // Print the actual semantic form, including generated pre/post conditions.
        let node = if self
            .generated
            .get(args[0].0)
            .and_then(Option::as_ref)
            .is_some()
        {
            args[0]
        } else {
            self.expand_reader(args[0])?
        };
        let data = self.generated[node.0].as_ref().unwrap().data();
        let text = crate::compiler_data::diagnostic_text(&data);
        let form = self.own_string(text.to_vec());
        let test = self.non_tail_form(node, ExprContext::Value)?;
        let message = args
            .get(1)
            .map(|&arg| self.non_tail_form(arg, ExprContext::Value))
            .transpose()?;
        Ok(self.push(
            ExprKind::Assert {
                test,
                message,
                form,
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    /// Feed method parameters through the same pure fn transform as ordinary
    /// functions, then analyze with the original protocol/IFn recurrence ABI.
    fn source_method(
        &mut self,
        id: NodeId,
        _method: &[NodeId],
        kind: MethodKind,
        fields: &[(String, bool)],
    ) -> Result<FnMethod, AnalysisError> {
        let original = if self.generated.get(id.0).and_then(Option::as_ref).is_some() {
            id
        } else {
            self.expand_reader(id)?
        };
        let type_method = self
            .metadata_entry(original, "cljs.analyzer/type")
            .is_some();
        let original = self.generated[original.0].as_ref().unwrap().clone();
        let builder = crate::compiler_data::DataBuilder;
        let mut values = original
            .children()
            .iter()
            .map(Form::data)
            .collect::<Vec<_>>();
        if values
            .first()
            .is_some_and(|d| matches!(d.inspect(), DatumView::Symbol(_)))
        {
            values.remove(0);
        }
        if self.type_fields.is_some() && values.len() > 1 {
            values[1] = builder
                .list(&[
                    builder.symbol(crate::compiler_data::Name::new(None, "do")),
                    values[1].clone(),
                ])
                .unwrap();
        }
        values.insert(
            0,
            builder.symbol(crate::compiler_data::Name::new(Some("cljs.core"), "fn")),
        );
        let form = Form::from_expansion(
            builder.list(&values).unwrap(),
            &original,
            crate::compiler_data::Name::new(Some("cljs.core"), "fn"),
        );
        let call = self.import_form(&form)?;
        let NodeKind::Collection { children, .. } = self.syntax.nodes[call.0].kind.clone() else {
            unreachable!()
        };
        let expanded = self
            .expand_macro(call, children[0], ExprContext::Value)?
            .unwrap();
        let NodeKind::Collection { children, .. } = self.syntax.nodes[expanded.0].kind.clone()
        else {
            unreachable!()
        };
        let NodeKind::Collection { children, .. } = self.syntax.nodes[children[1].0].kind.clone()
        else {
            unreachable!()
        };
        let method = self.fn_method_with_fields(id, &children, kind, fields, false)?;
        if type_method {
            self.program.type_methods.insert(method.target);
        }
        Ok(method)
    }

    fn object_methods(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        fields: &[(String, bool)],
        strict: bool,
        native: bool,
    ) -> Result<Vec<(MethodDispatch, FnMethod)>, AnalysisError> {
        let mut protocol = None;
        let mut methods = Vec::new();
        // The current protocol and the names of its methods so far, as
        // written, for upstream's `extend-type-invalid-method-shape` warning.
        let mut written: (String, Vec<String>) = Default::default();
        for &arg in args {
            let arg = if matches!(self.syntax.nodes[arg.0].kind, NodeKind::Metadata { .. }) {
                self.expand_reader(arg)?
            } else {
                arg
            };
            if matches!(self.syntax.nodes[arg.0].kind, NodeKind::Symbol) {
                let name = self.spelling(arg).to_owned();
                written = (name.clone(), Vec::new());
                let builtin = match name.split_once('/') {
                    Some((qualifier, local))
                        if matches!(qualifier, "cljs.core" | "clojure.core")
                            || self.aliases.iter().any(|(alias, target)| {
                                alias == qualifier
                                    && matches!(target.as_str(), "cljs.core" | "clojure.core")
                            }) =>
                    {
                        local
                    }
                    _ => &name,
                };
                if matches!(
                    builtin,
                    "IEncodeJS"
                        | "IEncodeClojure"
                        | "IFn"
                        | "Fn"
                        | "IList"
                        | "IPending"
                        | "IDeref"
                        | "IDerefWithTimeout"
                        | "Inst"
                        | "IUUID"
                        | "ASeq"
                        | "IAtom"
                        | "IReset"
                        | "ISwap"
                        | "IVolatile"
                        | "IWatchable"
                        | "IMeta"
                        | "IWithMeta"
                        | "IMapEntry"
                        | "IFind"
                        | "ISorted"
                        | "IChunkedSeq"
                        | "IChunk"
                        | "IChunkedNext"
                        | "IDrop"
                        | "IRecord"
                        | "ICloneable"
                        | "IPrintWithWriter"
                        | "IWriter"
                        | "ISeqable"
                        | "IIndexed"
                        | "ILookup"
                        | "ICounted"
                        | "ISeq"
                        | "INext"
                        | "ISequential"
                        | "IAssociative"
                        | "IReduce"
                        | "IKVReduce"
                        | "IVector"
                        | "IMap"
                        | "ICollection"
                        | "IEmptyableCollection"
                        | "ISet"
                        | "IStack"
                        | "IEditableCollection"
                        | "ITransientCollection"
                        | "ITransientAssociative"
                        | "ITransientMap"
                        | "ITransientVector"
                        | "ITransientSet"
                        | "IMultiFn"
                        | "IReversible"
                        | "IComparable"
                        | "IIterable"
                        | "IHash"
                        | "IEquiv"
                        | "INamed"
                        | "Object"
                ) {
                    protocol = Some(Err(builtin.to_owned()));
                } else {
                    let ExprKind::Global(global) = self.resolve(arg, &name)? else {
                        return Err(self.error(
                            arg,
                            AnalysisErrorKind::InvalidForm("method requires a declared protocol"),
                        ));
                    };
                    if !self.program.protocols.contains_key(&global) {
                        return Err(self.error(
                            arg,
                            AnalysisErrorKind::InvalidForm("method requires a declared protocol"),
                        ));
                    }
                    protocol = Some(Ok(global));
                }
                let key = match protocol.as_ref().unwrap() {
                    Ok(global) => {
                        let b = &self.program.globals[global.0];
                        format!("{}/{}", b.namespace, b.name)
                    }
                    Err(name) => name.clone(),
                };
                if !strict {
                    methods.retain(|(dispatch, _): &(MethodDispatch, FnMethod)| {
                        let existing = match dispatch {
                            MethodDispatch::Builtin(name) | MethodDispatch::Protocol(name) => name,
                        };
                        existing != &key && !existing.starts_with(&format!("{key}/"))
                    });
                }
                let body = self.push(
                    ExprKind::Bool(true),
                    self.syntax.nodes[arg.0].span.clone(),
                    ExprContext::Return,
                );
                let target = self.new_recur_target(Vec::new(), false);
                methods.push((
                    MethodDispatch::Builtin(key),
                    FnMethod {
                        params: Vec::new(),
                        rest: None,
                        body,
                        target,
                        captures: Vec::new(),
                        asynchronous: false,
                    },
                ));
                continue;
            }
            if self.top_level && self.macro_host.defers_source_units() {
                continue;
            }
            let NodeKind::Collection {
                kind: CollectionKind::List,
                children,
            } = self.syntax.nodes[arg.0].kind.clone()
            else {
                return Err(
                    self.error(arg, AnalysisErrorKind::InvalidForm("methods must be lists"))
                );
            };
            let Some((&name, declaration)) = children.split_first() else {
                return Err(self.error(arg, AnalysisErrorKind::InvalidForm("empty method")));
            };
            if !matches!(self.syntax.nodes[name.0].kind, NodeKind::Symbol) {
                return Err(self.error(
                    name,
                    AnalysisErrorKind::InvalidForm("method name must be a symbol"),
                ));
            }
            if self.type_fields.is_some()
                && !self.raw_type
                && declaration.first().is_some_and(|node| {
                    matches!(
                        self.syntax.nodes[node.0].kind,
                        NodeKind::Collection {
                            kind: CollectionKind::List,
                            ..
                        }
                    )
                })
            {
                return Err(self.error(
                    arg,
                    AnalysisErrorKind::InvalidForm("type overloads must use separate method forms"),
                ));
            }
            let spelling = if self.spelling(name) == "/" {
                "/"
            } else {
                self.spelling(name).rsplit('/').next().unwrap()
            }
            .to_owned();
            let Some(protocol) = protocol.as_ref() else {
                return Err(self.error(
                    id,
                    AnalysisErrorKind::InvalidForm("a protocol must precede its methods"),
                ));
            };
            // `extend-type` and `specify!` take a method's arities in one form,
            // `(m ([x] ...) ([x y] ...))`; upstream warns of a method named
            // again under its protocol (light-cljs-1063), whose answers stay
            // upstream's: a host type keeps the last form (`native` below),
            // a prototype each form's arities.
            if !strict {
                let method = self.spelling(name).to_owned();
                if written.1.contains(&method) {
                    let message = format!(
                        "Bad extend-type method shape for protocol {} method {method}, method arities must be grouped together",
                        written.0
                    );
                    self.warn(id, "extend-type-invalid-method-shape", message);
                } else {
                    written.1.push(method);
                }
            }
            let (dispatch, kind, arities) = match protocol {
                Ok(protocol) => {
                    let method = self.program.protocols[protocol]
                        .iter()
                        .find(|m| self.program.globals[m.global.0].name == spelling)
                        .ok_or_else(|| {
                            self.error(
                                name,
                                AnalysisErrorKind::InvalidForm(
                                    "method is not declared by this protocol",
                                ),
                            )
                        })?;
                    (
                        MethodDispatch::Protocol(method.key.clone()),
                        MethodKind::Protocol,
                        method.arities.clone(),
                    )
                }
                Err(protocol) => {
                    let arities = match (protocol.as_str(), spelling.as_str()) {
                        (
                            "IMultiFn",
                            "-reset"
                            | "-methods"
                            | "-prefers"
                            | "-default-dispatch-val"
                            | "-dispatch-fn",
                        ) => vec![1],
                        ("IMultiFn", "-remove-method" | "-get-method") => vec![2],
                        ("IMultiFn", "-add-method" | "-prefer-method") => vec![3],
                        ("IEncodeJS", "-clj->js" | "-key->js") => vec![1],
                        ("IEncodeClojure", "-js->clj") => vec![2],
                        ("IFn", "-invoke") => (1..=22).collect(),
                        ("IReduce", "-reduce") => vec![2, 3],
                        ("IEditableCollection", "-as-transient")
                        | ("ITransientCollection", "-persistent!")
                        | ("ITransientVector", "-pop!") => vec![1],
                        ("ITransientCollection", "-conj!")
                        | ("ITransientMap", "-dissoc!")
                        | ("ITransientSet", "-disjoin!") => vec![2],
                        ("ITransientAssociative", "-assoc!")
                        | ("ITransientVector", "-assoc-n!") => vec![3],
                        ("IMapEntry", "-key" | "-val")
                        | ("IChunkedSeq", "-chunked-first" | "-chunked-rest")
                        | ("IChunkedNext", "-chunked-next")
                        | ("IChunk", "-drop-first")
                        | ("ISorted", "-comparator") => vec![1],
                        ("IDrop", "-drop")
                        | ("IFind", "-find")
                        | ("ISorted", "-sorted-seq" | "-entry-key") => vec![2],
                        ("ISorted", "-sorted-seq-from") => vec![3],
                        ("IKVReduce", "-kv-reduce")
                        | ("IAssociative", "-assoc")
                        | ("IVector", "-assoc-n") => vec![3],
                        ("ICollection", "-conj")
                        | ("IMap", "-dissoc")
                        | ("ISet", "-disjoin")
                        | ("IComparable", "-compare") => vec![2],
                        ("ICloneable", "-clone")
                        | ("IEmptyableCollection", "-empty")
                        | ("IStack", "-peek" | "-pop")
                        | ("IReversible", "-rseq")
                        | ("IIterable", "-iterator")
                        | ("IHash", "-hash")
                        | ("INamed", "-name" | "-namespace")
                        | ("IPending", "-realized?")
                        | ("IDeref", "-deref")
                        | ("Inst", "inst-ms*")
                        | ("IMeta", "-meta")
                        | ("IWriter", "-flush")
                        | ("ISeqable", "-seq")
                        | ("ICounted", "-count")
                        | ("ISeq", "-first" | "-rest")
                        | ("INext", "-next") => vec![1],
                        ("IWriter", "-write")
                        | ("IEquiv", "-equiv")
                        | ("IAssociative", "-contains-key?")
                        | ("IReset", "-reset!")
                        | ("IVolatile", "-vreset!")
                        | ("IWatchable", "-remove-watch")
                        | ("IWithMeta", "-with-meta") => vec![2],
                        ("IDerefWithTimeout", "-deref-with-timeout")
                        | ("IWatchable", "-add-watch" | "-notify-watches")
                        | ("IPrintWithWriter", "-pr-writer") => vec![3],
                        ("ISwap", "-swap!") => vec![2, 3, 4, 5],
                        ("IIndexed", "-nth") | ("ILookup", "-lookup") => vec![2, 3],
                        ("Object", _) => (1..=22).collect(),
                        _ => {
                            return Err(self.error(
                                name,
                                AnalysisErrorKind::InvalidForm(
                                    "method is not declared by this protocol",
                                ),
                            ));
                        }
                    };
                    (
                        MethodDispatch::Builtin(format!("{protocol}/{spelling}")),
                        if protocol == "IFn" {
                            MethodKind::IFn
                        } else {
                            MethodKind::Protocol
                        },
                        arities,
                    )
                }
            };
            if !strict
                && !native
                && matches!(&dispatch, MethodDispatch::Builtin(name) if name == "IFn/-invoke")
                && declaration.first().is_some_and(|n| {
                    matches!(
                        self.syntax.nodes[n.0].kind,
                        NodeKind::Collection {
                            kind: CollectionKind::Vector,
                            ..
                        }
                    )
                })
            {
                return Err(self.error(
                    arg,
                    AnalysisErrorKind::InvalidForm("IFn extension signatures must be grouped"),
                ));
            }
            // A host type's table holds one function per method, as upstream's
            // `(unchecked-set m "number" (fn ...))` of each method form: a
            // later form of the method replaces the earlier, all its arities.
            if native {
                methods.retain(|(key, _)| key != &dispatch);
            }
            let declarations = if declaration.first().is_some_and(|n| {
                matches!(
                    self.syntax.nodes[n.0].kind,
                    NodeKind::Collection {
                        kind: CollectionKind::List,
                        ..
                    }
                )
            }) {
                declaration
                    .iter()
                    .map(|&node| {
                        let NodeKind::Collection { children, .. } =
                            self.syntax.nodes[node.0].kind.clone()
                        else {
                            unreachable!()
                        };
                        (node, children)
                    })
                    .collect::<Vec<_>>()
            } else {
                vec![(arg, declaration.to_vec())]
            };
            for (arg, declaration) in declarations {
                let parsed = self.source_method(
                    arg,
                    &declaration,
                    if native || (!strict && !self.raw_type) {
                        MethodKind::Function
                    } else {
                        kind
                    },
                    fields,
                )?;
                if !native && !strict {
                    self.program.recur_targets[parsed.target.0].receiver_from_this =
                        kind != MethodKind::IFn || parsed.rest.is_some();
                    if !self.raw_type
                        && matches!(&dispatch, MethodDispatch::Builtin(name) if name == "IFn/-invoke")
                        && self.program.recur_targets[parsed.target.0].used
                    {
                        return Err(self.error(arg, AnalysisErrorKind::InvalidForm("IFn extension recur arities differ between call and invoke adapters")));
                    }
                }
                let slot_arity = parsed.params.len() + if parsed.rest.is_some() { 2 } else { 0 };
                if parsed.params.is_empty()
                    || (strict
                        && !matches!(&dispatch, MethodDispatch::Builtin(name) if name.starts_with("Object/"))
                        && !arities.contains(&slot_arity))
                {
                    return Err(self.error(
                        arg,
                        AnalysisErrorKind::InvalidForm("protocol method arity mismatch"),
                    ));
                }
                if strict {
                    if matches!(&dispatch, MethodDispatch::Builtin(name) if name.starts_with("Object/"))
                        && methods
                            .iter()
                            .any(|(key, method): &(MethodDispatch, FnMethod)| {
                                key == &dispatch
                                    && method.params.len()
                                        + if method.rest.is_some() { 2 } else { 0 }
                                        == slot_arity
                            })
                    {
                        return Err(self.error(
                            arg,
                            AnalysisErrorKind::InvalidForm("duplicate protocol method arity"),
                        ));
                    }
                    // Canonical record/type/reify lowering installs each protocol
                    // slot in source order: a later implementation replaces only
                    // this dispatch key and arity, preserving unrelated overloads.
                    methods.retain(|(key, method): &(MethodDispatch, FnMethod)| {
                        key != &dispatch
                            || method.params.len() + if method.rest.is_some() { 2 } else { 0 }
                                != slot_arity
                    });
                }
                methods.push((dispatch.clone(), parsed));
            }
        }
        Ok(methods)
    }

    fn type_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
        record: bool,
    ) -> Result<ExprId, AnalysisError> {
        if args.len() < 2 {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("type requires a name and field vector"),
            ));
        }
        let global = {
            let _declaring = crate::macro_host::OwnDeclaration::enter();
            self.declare_global(args[0], false)?
        };
        self.program.globals[global.0].type_descriptor = true;
        if record {
            self.program.record_constructors.insert(global);
        } else {
            self.program.record_constructors.remove(&global);
        }
        let fields = self.type_field_names(args[1])?;
        if fields
            .iter()
            .enumerate()
            .any(|(i, (name, _))| fields[..i].iter().any(|(previous, _)| previous == name))
        {
            return Err(self.error(
                args[1],
                AnalysisErrorKind::InvalidForm("duplicate type field"),
            ));
        }
        let name = self.program.globals[global.0].name.clone();
        let constructor = self.bind_declared_global(format!("->{name}"), args[0], false)?;
        let map_constructor = record
            .then(|| self.bind_declared_global(format!("map->{name}"), args[0], false))
            .transpose()?;
        for factory in std::iter::once(constructor).chain(map_constructor) {
            let factory_name = self.program.globals[factory.0].name.clone();
            self.record_or_check_two_file_binding(
                args[0],
                &factory_name,
                crate::macro_host::SourceBindingKind::Value,
            )?;
        }
        for (factory, prefix, suffix) in
            std::iter::once((constructor, "Positional factory function for ", ".")).chain(
                map_constructor.map(|factory| {
                    (
                        factory,
                        "Factory function for ",
                        ", taking a map of keywords to field values.",
                    )
                }),
            )
        {
            let doc = format!("{prefix}{}/{name}{suffix}", self.namespace);
            // A map factory consumes one map, independent of the record's fields.
            let parameters = if Some(factory) == map_constructor {
                "m".to_owned()
            } else {
                fields
                    .iter()
                    .map(|(name, _)| name.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let metadata =
                self.data_source(&format!("{{:doc {doc:?} :arglists ([{parameters}])}}"))?;
            let mut provenance = Vec::new();
            self.definition_provenance(id, &mut provenance)?;
            if let ExprKind::Map(entries) = &mut self.program.exprs[metadata.0].kind {
                entries.extend(provenance);
            }
            self.program.globals[factory.0].metadata = Some(metadata);
        }
        let previous_env = std::mem::take(&mut self.env);
        let mut method_fields = fields.clone();
        if record {
            method_fields.extend([
                ("__meta".into(), false),
                ("__extmap".into(), false),
                ("__hash".into(), true),
            ]);
        }
        let previous_fields = self.type_fields.replace(method_fields.clone());
        let previous_raw = std::mem::replace(&mut self.raw_type, false);
        let methods = self.object_methods(id, &args[2..], &method_fields, true, false);
        self.raw_type = previous_raw;
        self.env = previous_env;
        self.type_fields = previous_fields;
        let methods = methods?;
        Ok(self.push(
            ExprKind::DefType {
                record,
                global,
                methods,
                layout: Box::new(TypeLayout {
                    constructor: Some(constructor),
                    body: None,
                    masks: None,
                    map_constructor,
                    mutable: fields.iter().any(|&(_, mutable)| mutable),
                    fields: fields.into_iter().map(|(name, _)| name).collect(),
                }),
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn type_field_names(&mut self, node: NodeId) -> Result<Vec<(String, bool)>, AnalysisError> {
        let node = if self
            .generated
            .get(node.0)
            .and_then(Option::as_ref)
            .is_some()
        {
            node
        } else {
            self.expand_reader(node)?
        };
        self.vector(node, "type fields must be a vector")?
            .iter()
            .map(|&field| {
                let name = self.binding_name(field)?.to_owned();
                let mutable = ["mutable", "unsynchronized-mutable", "volatile-mutable"]
                    .iter()
                    .any(|key| {
                        self.metadata_entry(field, key).is_some_and(|value| {
                            !matches!(
                                value.data().inspect(),
                                DatumView::Nil | DatumView::Boolean(false)
                            )
                        })
                    });
                Ok((name, mutable))
            })
            .collect()
    }

    fn raw_type_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
        record: bool,
    ) -> Result<ExprId, AnalysisError> {
        if !(3..=4).contains(&args.len()) {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm(
                    "deftype* requires a name, fields, protocol masks and optional body",
                ),
            ));
        }
        let global = self.declare_global(args[0], false)?;
        self.program.globals[global.0].type_descriptor = true;
        let masks = self.datum(args[2], ExprContext::Value)?;
        if record {
            self.program.record_constructors.insert(global);
        } else {
            self.program.record_constructors.remove(&global);
        }
        let fields = self.type_field_names(args[1])?;
        if fields
            .iter()
            .enumerate()
            .any(|(i, (name, _))| fields[..i].iter().any(|(previous, _)| previous == name))
        {
            return Err(self.error(
                args[1],
                AnalysisErrorKind::InvalidForm("duplicate type field"),
            ));
        }
        let previous_env = std::mem::take(&mut self.env);
        let mut method_fields = fields.clone();
        if record {
            method_fields.extend([
                ("__meta".into(), false),
                ("__extmap".into(), false),
                ("__hash".into(), true),
            ]);
        }
        let previous_fields = self.type_fields.replace(method_fields.clone());
        let previous_raw = std::mem::replace(&mut self.raw_type, true);
        let body = self.body(
            &args[3..],
            self.syntax.nodes[id.0].span.clone(),
            ExprContext::Value,
        );
        self.raw_type = previous_raw;
        self.env = previous_env;
        self.type_fields = previous_fields;
        let body = body?;
        Ok(self.push(
            ExprKind::DefType {
                record,
                global,
                methods: Vec::new(),
                layout: Box::new(TypeLayout {
                    constructor: None,
                    map_constructor: None,
                    body: Some(body),
                    masks: Some(masks),
                    mutable: fields.iter().any(|&(_, mutable)| mutable),
                    fields: fields.into_iter().map(|(name, _)| name).collect(),
                }),
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn reify_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        // Upstream reify captures the visible lexical environment as fields of
        // an anonymous type, including locals unused by its methods.
        let mut captures = Vec::new();
        let mut names = std::collections::HashSet::new();
        for &local in self.env.scopes.iter().flatten().rev() {
            if names.insert(self.program.locals[local.0].name.clone()) {
                captures.push(local);
            }
        }
        captures.reverse();
        for &arg in args {
            if let NodeKind::Collection {
                kind: CollectionKind::List,
                children,
            } = &self.syntax.nodes[arg.0].kind
                && children.get(1).is_some_and(|node| {
                    matches!(
                        self.syntax.nodes[node.0].kind,
                        NodeKind::Collection {
                            kind: CollectionKind::List,
                            ..
                        }
                    )
                })
            {
                return Err(self.error(
                    arg,
                    AnalysisErrorKind::InvalidForm(
                        "reify overloads must use separate method forms",
                    ),
                ));
            }
        }
        let methods = self.object_methods(id, args, &[], true, false)?;
        Ok(self.push(
            ExprKind::Reify {
                metadata: None,
                captures,
                methods,
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn js_global(&mut self, path: Vec<String>) -> ExprKind {
        let existing = self
            .program
            .js_globals
            .iter()
            .position(|global| global.path == path);
        let global = existing.map(JsGlobalId).unwrap_or_else(|| {
            let id = JsGlobalId(self.program.js_globals.len());
            self.program.js_globals.push(JsGlobal { path });
            id
        });
        ExprKind::JsGlobal(global)
    }

    fn dotted_fields(
        &mut self,
        id: NodeId,
        root: ExprKind,
        fields: &str,
    ) -> Result<ExprKind, AnalysisError> {
        // Package members stay one registry path so bundler output can name
        // each export statically; `r/a.b` is the path react/a/b.
        if let ExprKind::JsGlobal(global) = root
            && self.program.js_globals[global.0].package().is_some()
        {
            let mut path = self.program.js_globals[global.0].path.clone();
            for field in fields.split('.') {
                let member = munge_js_member(field);
                if field.is_empty() {
                    return Err(self.error(
                        id,
                        AnalysisErrorKind::InvalidForm("empty JavaScript property"),
                    ));
                }
                if !js_identifier(&member) {
                    return Err(self.error(
                        id,
                        AnalysisErrorKind::Unsupported(
                            "JavaScript paths require identifier components".into(),
                        ),
                    ));
                }
                path.push(member);
            }
            return Ok(self.js_global(path));
        }
        // A host class's members extend its path, as upstream resolves
        // `Promise/resolve` to `js/Promise.resolve`: a call then keeps the
        // class as `this`. A member that is no identifier stays a property.
        if let ExprKind::JsGlobal(global) = root
            && fields
                .split('.')
                .all(|field| js_identifier(&keyed_js_member(field)))
        {
            let mut path = self.program.js_globals[global.0].path.clone();
            path.extend(fields.split('.').map(keyed_js_member));
            return Ok(self.js_global(path));
        }
        let mut kind = root;
        for field in fields.split('.') {
            if field.is_empty() {
                return Err(self.error(
                    id,
                    AnalysisErrorKind::InvalidForm("empty JavaScript property"),
                ));
            }
            let receiver = self.push(
                kind,
                self.syntax.nodes[id.0].span.clone(),
                ExprContext::Value,
            );
            kind = ExprKind::Property {
                receiver,
                property: keyed_js_member(field),
            };
        }
        Ok(kind)
    }

    fn record_constructor_args(
        &mut self,
        node: NodeId,
        callee: ExprId,
        mut args: Vec<ExprId>,
    ) -> Vec<ExprId> {
        if let ExprKind::Global(global) = self.program.exprs[callee.0].kind
            && self.program.record_constructors.contains(&global)
            && self.metadata_entry(node, "internal-ctor").is_none()
        {
            if let Some(fields) = self.record_fields.get(&global).copied().or_else(|| {
                let fields = self.record_layouts.fields(&self.program.exprs, global);
                debug_assert_eq!(
                    fields,
                    self.program.exprs.iter().find_map(|expr| match &expr.kind {
                        ExprKind::DefType {
                            global: target,
                            layout,
                            ..
                        } if *target == global => Some(layout.fields.len()),
                        _ => None,
                    }),
                    "the first declaration's fields"
                );
                fields
            }) && args.len() != fields
                && args.len() != fields + 2
            {
                self.warn(
                    node,
                    "fn-arity",
                    format!(
                        "Wrong number of args ({}) passed to {}",
                        args.len(),
                        self.program.globals[global.0].name
                    ),
                );
            }
            for _ in 0..3 {
                args.push(self.push(
                    ExprKind::Nil,
                    self.syntax.nodes[node.0].span.clone(),
                    ExprContext::Value,
                ));
            }
        }
        args
    }

    fn new_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&callee, args)) = args.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("new requires a constructor"),
            ));
        };
        let constructor_node = callee;
        let callee = self.non_tail_form(callee, ExprContext::Value)?;
        let args = args
            .iter()
            .map(|&arg| self.non_tail_form(arg, ExprContext::Value))
            .collect::<Result<_, _>>()?;
        let args = self.record_constructor_args(constructor_node, callee, args);
        Ok(self.push(
            ExprKind::Construct { callee, args },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn dot_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        if args.len() < 2 {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("dot requires a receiver and member"),
            ));
        }
        let mut operands = vec![args[0]];
        let member = match self.syntax.nodes[args[1].0].kind.clone() {
            NodeKind::Symbol => {
                operands.extend_from_slice(&args[2..]);
                args[1]
            }
            NodeKind::Collection {
                kind: CollectionKind::List,
                children,
            } if args.len() == 2 && !children.is_empty() => {
                operands.extend_from_slice(&children[1..]);
                children[0]
            }
            _ => {
                return Err(self.error(
                    args[1],
                    AnalysisErrorKind::InvalidForm(
                        "dot member must be a symbol or method call list",
                    ),
                ));
            }
        };
        if !matches!(self.syntax.nodes[member.0].kind, NodeKind::Symbol) {
            return Err(self.error(
                member,
                AnalysisErrorKind::InvalidForm("dot member must be a symbol"),
            ));
        }
        let member = format!(".{}", self.spelling(member).rsplit('/').next().unwrap());
        self.interop(id, &member, &operands, context)
    }

    fn js_template(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&template, operands)) = args.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("js* requires a string template"),
            ));
        };
        if !matches!(self.syntax.nodes[template.0].kind, NodeKind::String(_)) {
            return Err(self.error(
                template,
                AnalysisErrorKind::InvalidForm("js* requires a string template"),
            ));
        }
        let template_expr = self.non_tail_form(template, ExprContext::Value)?;
        let ExprKind::String(string) = self.program.exprs[template_expr.0].kind else {
            unreachable!()
        };
        let source = String::from_utf16(&self.program.strings[string.0]).map_err(|_| {
            self.error(
                template,
                AnalysisErrorKind::InvalidForm("js* template contains an unpaired surrogate"),
            )
        })?;
        let mut segments = Vec::new();
        let mut placeholders = Vec::new();
        let mut tail = source.as_str();
        while let Some(start) = tail.find("~{") {
            let end = tail[start + 2..].find('}').ok_or_else(|| {
                self.error(
                    template,
                    AnalysisErrorKind::InvalidForm("unterminated js* placeholder"),
                )
            })? + start
                + 2;
            segments.push(tail[..start].to_owned());
            placeholders.push(tail[start + 2..end].to_owned());
            tail = &tail[end + 1..];
        }
        segments.push(tail.to_owned());
        let mut args = if operands.is_empty() {
            let mut args = Vec::new();
            for name in placeholders {
                if name.is_empty() {
                    return Err(self.error(
                        template,
                        AnalysisErrorKind::InvalidForm(
                            "js* positional placeholder requires an operand",
                        ),
                    ));
                }
                let kind = self.resolve(template, &name)?;
                args.push(self.push(
                    kind,
                    self.syntax.nodes[template.0].span.clone(),
                    ExprContext::Value,
                ));
            }
            args
        } else {
            if placeholders.len() != operands.len() {
                return Err(self.error(
                    id,
                    AnalysisErrorKind::InvalidForm("js* placeholder count does not match operands"),
                ));
            }
            operands
                .iter()
                .map(|&arg| self.non_tail_form(arg, ExprContext::Value))
                .collect::<Result<_, _>>()?
        };
        // Upstream macros may use `var` to destructure into existing CLJS
        // bindings. Keep those bindings lexical: redeclaration becomes an
        // assignment rather than a second declaration in the generated JS.
        if segments.iter().any(|segment| segment.contains("var"))
            && args
                .iter()
                .any(|arg| matches!(self.program.exprs[arg.0].kind, ExprKind::Local(_)))
        {
            let mut prefix = "__lightJsHole$".to_string();
            while segments.iter().any(|segment| segment.contains(&prefix)) {
                prefix.push('$');
            }
            let names = (0..args.len())
                .map(|i| format!("{prefix}{i}$"))
                .collect::<Vec<_>>();
            let mut source = String::new();
            for (index, segment) in segments.iter().enumerate() {
                source.push_str(segment);
                if let Some(name) = names.get(index) {
                    source.push_str(name);
                }
            }
            let locals = args
                .iter()
                .zip(&names)
                .filter_map(|(arg, name)| {
                    matches!(self.program.exprs[arg.0].kind, ExprKind::Local(_))
                        .then_some(name.as_str())
                })
                .collect::<Vec<_>>();
            if let Some(source) = crate::js_syntax::assign_existing_vars(&source, &locals) {
                let mut rebuilt_segments = Vec::new();
                let mut rebuilt_args = Vec::new();
                let mut tail = source.as_str();
                while let Some(start) = tail.find(&prefix) {
                    let number = start + prefix.len();
                    let end = number + tail[number..].find('$').expect("a placeholder suffix");
                    let index: usize = tail[number..end].parse().expect("a placeholder index");
                    rebuilt_segments.push(tail[..start].to_string());
                    rebuilt_args.push(args[index]);
                    tail = &tail[end + 1..];
                }
                rebuilt_segments.push(tail.to_string());
                segments = rebuilt_segments;
                args = rebuilt_args;
            }
        }
        Ok(self.push(
            ExprKind::JsTemplate { segments, args },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn interop(
        &mut self,
        id: NodeId,
        operator: &str,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let (property, field) = operator
            .strip_prefix(".-")
            .filter(|_| !operator.contains('/'))
            .map(|name| (name, true))
            .unwrap_or((&operator[1..], false));
        if property.is_empty() {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("JavaScript member name must not be empty"),
            ));
        }
        let mut path = munge_js_path(property);
        let property = path.pop().expect("nonempty member");
        if path.iter().any(|part| !js_identifier(part)) || property.is_empty() {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("JavaScript member name must not be empty"),
            ));
        }
        if args.is_empty() || (field && args.len() != 1) {
            return Err(self.error(id, AnalysisErrorKind::InvalidForm("property reads require one receiver; method calls require a receiver followed by arguments")));
        }
        if matches!(self.syntax.nodes[args[0].0].kind, NodeKind::Nil) {
            return Err(self.error(
                args[0],
                AnalysisErrorKind::InvalidForm(
                    "JavaScript member access cannot target literal nil",
                ),
            ));
        }
        let mut receiver = self.non_tail_form(args[0], ExprContext::Value)?;
        for property in path {
            receiver = self.push(
                ExprKind::Property { receiver, property },
                self.syntax.nodes[id.0].span.clone(),
                ExprContext::Value,
            );
        }
        let kind = if field {
            ExprKind::Property { receiver, property }
        } else {
            let args = args[1..]
                .iter()
                .map(|&arg| self.non_tail_form(arg, ExprContext::Value))
                .collect::<Result<_, _>>()?;
            ExprKind::MethodCall {
                receiver,
                method: property,
                args,
            }
        };
        Ok(self.push(kind, self.syntax.nodes[id.0].span.clone(), context))
    }

    fn expand_macro(
        &mut self,
        call: NodeId,
        operator: NodeId,
        context: ExprContext,
    ) -> Result<Option<NodeId>, AnalysisError> {
        if !matches!(self.syntax.nodes[operator.0].kind, NodeKind::Symbol) {
            return Ok(None);
        }
        let name = self.spelling(operator).to_owned();
        if self.lookup(&name).is_some() {
            return Ok(None);
        }
        let call_span = self.syntax.nodes[call.0].span.clone();
        let error = |message| AnalysisError {
            kind: AnalysisErrorKind::MacroExpansion(format!("while expanding {name}: {message}")),
            span: call_span.clone(),
        };
        let core_alias = if let Some((qualifier, member)) = name.split_once('/') {
            self.aliases
                .iter()
                .find(|(alias, target)| {
                    alias == qualifier && matches!(target.as_str(), "cljs.core" | "clojure.core")
                })
                .map(|_| format!("cljs.core/{member}"))
        } else {
            self.resolution
                .refers
                .iter()
                .find(|(local, namespace, _)| local == &name && namespace == "cljs.core")
                .map(|(_, _, member)| format!("cljs.core/{member}"))
        };
        let shadow_core = self.macro_host.has_source_value(self.namespace, &name)
            || self
                .globals
                .get(&(self.namespace.into(), name.clone()))
                .is_some_and(|g| self.program.globals[g.0].declared)
            || self.resolution.excludes.contains(&name)
            || self
                .resolution
                .refers
                .iter()
                .any(|(local, _, _)| local == &name);
        let target = core_alias.as_deref().unwrap_or(&name);
        self.macro_host
            .check_macro_policy(self.namespace, target, shadow_core)
            .map_err(error)?;
        if self.macro_host.has_javascript_macro(self.namespace, target) {
            if self.expansion_depth_exceeded(self.macro_depth) {
                return Err(error(
                    "compiler macro expansion depth limit exceeded".into(),
                ));
            }
            let form = self
                .compiler_read_form(call)
                .map_err(|e| error(e.to_string()))?;
            let locals = self
                .env
                .scopes
                .iter()
                .flat_map(|s| s.iter())
                .map(|id| {
                    let (kind, argument) =
                        self.local_kinds.get(id).copied().unwrap_or(("let", None));
                    (self.program.locals[id.0].name.clone(), id.0, kind, argument)
                })
                .collect::<Vec<_>>();
            let location = self
                .source_line_column(self.syntax.nodes[call.0].span.start)
                .unwrap();
            let env = self
                .macro_host
                .compiler_environment(
                    self.namespace,
                    context,
                    &locals,
                    self.aliases,
                    self.requires,
                    location,
                )
                .map_err(error)?;
            let env = self.array_environment(env).map_err(error)?;
            // A source macro sees the compilation's whole declaration view.
            let source = self.source_index;
            self.macro_host.observe(|log| log.executes(source));
            let _site = crate::macro_host::ExpansionSite::enter(&name, &call_span);
            let result = self
                .macro_host
                .expand_source_javascript(self.namespace, target, &form, &env, self.engine)
                .map_err(error)?;
            self.macro_host
                .register_reader_declarations(self.pending_reader_registration.take());
            if self.macro_host.captures_expansions()
                && let Some(key) = self.macro_host.source_macro_key(self.namespace, target)
                && let Some(declaration) = self.macro_host.tables.javascript_macros.get(&key)
            {
                let definition = declaration.definition();
                let expansion = crate::compilation_session::CapturedExpansion {
                    generation: declaration.generation(),
                    definition_source: definition.source().name().to_owned(),
                    definition: definition.bytes(),
                    key,
                    call: call_span.clone(),
                    source_index: self.source_index,
                };
                self.macro_host.capture_expansion(expansion);
            }
            return self.import_form(&result).map(Some);
        }
        // Canonical quoted source calls expand during analysis in either phase.
        // Nonquoted calls retain the explicit hosted dynamic form service.
        let source_expander = match target.split_once('/') {
            Some(("cljs.core" | "clojure.core", member)) => Some(member),
            None if !shadow_core => Some(target),
            _ => None,
        };
        if let Some(operation @ ("macroexpand" | "macroexpand-1")) = source_expander
            && let Some(expanded) = self.expand_quoted_source(call, operation)?
        {
            return Ok(Some(expanded));
        }
        let core_name = self
            .macro_host
            .macro_name(self.namespace, target, shadow_core)
            .filter(|(ns, _)| matches!(ns.as_str(), "cljs.core" | "clojure.core"))
            .map(|(_, name)| name);
        if let Some(core_name) = core_name.as_ref().filter(|name| {
            matches!(
                name.as_str(),
                "let"
                    | "fn"
                    | "loop"
                    | "letfn"
                    | "defn"
                    | "defn-"
                    | "assert"
                    | "ns-publics"
                    | "ns-interns"
                    | "ns-imports"
                    | "ns-refers"
            )
        }) {
            if self.expansion_depth_exceeded(self.macro_depth) {
                return Err(error(
                    "compiler macro expansion depth limit exceeded".into(),
                ));
            }
            self.check_compiler_sets(call)?;
            let form = self
                .compiler_read_form(call)
                .map_err(|e| error(e.to_string()))?;
            if let Some(expanded) = self
                .macro_host
                .expand_compiler_seed(
                    &form,
                    &crate::compiler_data::Name::new(Some("cljs.core"), core_name),
                    Some((&name, &call_span)),
                    false,
                )
                .map_err(error)?
            {
                return self.import_form(&expanded).map(Some);
            }
        }
        // The hottest core macros expand natively, as their definitions
        // would (light-cljs-426); a call one would reject is left to it.
        if let Some(core_name) = core_name
            .as_deref()
            .filter(|name| crate::native_core_macros::native(name))
        {
            if self.expansion_depth_exceeded(self.macro_depth) {
                return Err(error(
                    "compiler macro expansion depth limit exceeded".into(),
                ));
            }
            self.check_compiler_sets(call)?;
            let form = self
                .compiler_read_form(call)
                .map_err(|e| error(e.to_string()))?;
            if let Some(expanded) = self
                .macro_host
                .expand_core_native(core_name, &form, self.namespace, (&name, &call_span))
                .map_err(error)?
            {
                return self.import_form(&expanded).map(Some);
            }
        }
        if let Some(core_name) = core_name {
            if self.expansion_depth_exceeded(self.macro_depth) {
                return Err(error(
                    "compiler macro expansion depth limit exceeded".into(),
                ));
            }
            self.check_compiler_sets(call)?;
            let form = self
                .compiler_read_form(call)
                .map_err(|e| error(e.to_string()))?;
            let locals = self
                .env
                .scopes
                .iter()
                .flat_map(|s| s.iter())
                .map(|id| {
                    let (kind, argument) =
                        self.local_kinds.get(id).copied().unwrap_or(("let", None));
                    (self.program.locals[id.0].name.clone(), id.0, kind, argument)
                })
                .collect::<Vec<_>>();
            let location = self
                .source_line_column(self.syntax.nodes[call.0].span.start)
                .unwrap();
            let environment = self
                .macro_host
                .compiler_environment(
                    self.namespace,
                    context,
                    &locals,
                    self.aliases,
                    self.requires,
                    location,
                )
                .map_err(error)?;
            let environment = self.array_environment(environment).map_err(error)?;
            let _site = crate::macro_host::ExpansionSite::enter(&name, &call_span);
            let expanded = self
                .macro_host
                .expand_core_javascript(&core_name, &form, &environment, self.engine)
                .map_err(error)?;
            self.macro_host
                .register_reader_declarations(self.pending_reader_registration.take());
            return self.import_form(&expanded).map(Some);
        }
        Ok(None)
    }

    fn expand_quoted_source(
        &mut self,
        call: NodeId,
        operation: &str,
    ) -> Result<Option<NodeId>, AnalysisError> {
        use crate::compiler_data::{DataBuilder, DatumKind, ExpansionOrigin, Form, Name};
        let original = self.compiler_read_form(call).map_err(|e| AnalysisError {
            span: e.span.bytes(),
            kind: AnalysisErrorKind::MacroExpansion(e.to_string()),
        })?;
        let parts = original.children();
        let Some(argument) = parts.get(1) else {
            return Ok(None);
        };
        let quoted = argument.children();
        if !matches!(
            argument.data().kind(),
            DatumKind::Collection {
                kind: CollectionKind::List,
                ..
            }
        ) || !quoted.first().is_some_and(|head| {
            matches!(head.data().kind(),
                DatumKind::Symbol(name) if *name == Name::new(None, "quote"))
        }) {
            return Ok(None);
        }
        let error = |message: String| AnalysisError {
            span: original.span().bytes(),
            kind: AnalysisErrorKind::MacroExpansion(format!(
                "while expanding {operation}: {message}"
            )),
        };
        if parts.len() != 2 || quoted.len() != 2 {
            return Err(error("requires one quoted form".into()));
        }
        let mut form = quoted[1].clone();
        // The canonical macros return non-list data as executable source.
        if !matches!(
            form.data().kind(),
            DatumKind::Collection {
                kind: CollectionKind::List,
                ..
            }
        ) {
            return self.import_form(&form).map(Some);
        }
        for depth in 0..=self.macro_host.limits.expansion_depth.min(64) {
            if !matches!(
                form.data().kind(),
                DatumKind::Collection {
                    kind: CollectionKind::List,
                    ..
                }
            ) {
                break;
            }
            let imported = self.import_form(&form)?;
            let NodeKind::Collection { children, .. } = self.syntax.nodes[imported.0].kind.clone()
            else {
                unreachable!()
            };
            let Some(&operator) = children.first() else {
                break;
            };
            if self.expansion_depth_exceeded(depth) {
                return Err(error(
                    "compiler macro expansion depth limit exceeded".into(),
                ));
            }
            let Some(expanded) = self.expand_macro(imported, operator, ExprContext::Value)? else {
                break;
            };
            form = self
                .compiler_read_form(expanded)
                .map_err(|e| error(e.to_string()))?;
            if operation == "macroexpand-1" {
                break;
            }
        }
        // A quoted reflection expansion still checks the eventual caller's
        // namespace before constructing its returned data. Do not quote the
        // compiler-only guard itself or freeze the first helper caller's view.
        let mut namespace_guards = Vec::new();
        loop {
            let parts = form.children();
            if parts.len() != 3
                || !matches!(parts[0].data().kind(), DatumKind::Symbol(name) if *name == Name::new(None, "compiler-namespace-view*"))
            {
                break;
            }
            namespace_guards.push(parts[1].data());
            form = parts[2].clone();
        }
        let builder = DataBuilder;
        let mut data = builder
            .list(&[builder.symbol(Name::new(None, "quote")), form.data()])
            .map_err(error)?;
        for namespace in namespace_guards.into_iter().rev() {
            data = builder
                .list(&[
                    builder.symbol(Name::new(None, "compiler-namespace-view*")),
                    namespace,
                    data,
                ])
                .map_err(error)?;
        }
        // Preserve each returned subtree's source/argument identity and prior
        // expansions, but attribute this new quotation to the source call.
        fn collect(form: &Form, originals: &mut HashMap<usize, Form>) {
            originals.insert(form.data().identity(), form.clone());
            for child in form.children().into_iter().chain(form.metadata()) {
                collect(&child, originals);
            }
            if let Some(payload) = form.node().compiler_payload.and_then(|id| form.at(id)) {
                collect(&payload, originals);
            }
        }
        let mut originals = HashMap::new();
        collect(&form, &mut originals);
        let result = Form::from_bridge_expansion(
            data,
            &form,
            ExpansionOrigin {
                macro_name: Name::new(Some("cljs.core"), operation),
                call: original.span(),
                definition: None,
                helpers: vec![],
            },
            &originals,
        );
        self.import_form(&result).map(Some)
    }

    fn array_environment(
        &mut self,
        environment: crate::compiler_data::Datum,
    ) -> Result<crate::compiler_data::Datum, String> {
        let c = crate::compiler_data::DataBuilder;
        // A unit's own globals are not the compilation's; the ones it shares
        // are its frozen prefix.
        let shared = if self.deferred_unit {
            self.program.globals.frozen()
        } else {
            self.program.globals.len()
        };
        self.count_namespace_globals(shared);
        let (environment, registration) = self.macro_host.reader_environment(
            environment,
            self.namespace,
            &self.resolution,
            &self.program.globals,
            shared,
            &self.namespace_globals.1,
        )?;
        self.pending_reader_registration = registration;
        let environment = c.assoc(
            &environment,
            &c.keyword(crate::compiler_data::Name::new(
                Some("light-cljs"),
                "unchecked-arrays",
            )),
            &c.boolean(self.unchecked_arrays),
        )?;
        // The calling source's name, as definitions record it in `:file`
        // metadata, so a macro such as `cljs.test/is` can report where it
        // was called.
        let file = self
            .resolution
            .source_name
            .as_deref()
            .unwrap_or(self.namespace)
            .to_owned();
        let environment = c.assoc(
            &environment,
            &c.keyword(crate::compiler_data::Name::new(None, "file")),
            &c.string(file.encode_utf16().collect::<Vec<_>>()),
        )?;
        // Upstream's `&env` has `:async` in an `^:async` function's body,
        // which macros such as `await` read.
        if self.asynchronous {
            return c.assoc(
                &environment,
                &c.keyword(crate::compiler_data::Name::new(None, "async")),
                &c.boolean(true),
            );
        }
        Ok(environment)
    }

    /// Whether `namespace` is one this namespace requires, or, in an
    /// interactive session, another one the session has entered or defined
    /// in, which its forms address as if required.
    fn required(&self, namespace: &str) -> bool {
        self.requires.iter().any(|required| required == namespace)
            || (namespace != self.namespace && self.session_namespaces.contains(namespace))
    }

    /// The namespace `alias` names as a session namespace's own name, where
    /// no alias or require names it: see [`Self::required`].
    fn session_alias(&self, alias: &str) -> Option<String> {
        (alias != self.namespace && self.session_namespaces.contains(alias))
            .then(|| alias.to_owned())
    }

    /// Re-insert a previously reload-unbound global of `self.namespace` into
    /// `self.namespace_globals` if `*seen` has already moved past its ID.
    fn rebind_namespace_global(&mut self, global: GlobalId) {
        if global.0 >= self.namespace_globals.0
            || self.program.globals[global.0].namespace != self.namespace
        {
            return;
        }
        let ids = &mut self.namespace_globals.1;
        let mut list: Vec<GlobalId> = ids.iter().copied().collect();
        match list.binary_search_by_key(&global.0, |id| id.0) {
            Ok(_) => return,
            Err(at) => list.insert(at, global),
        }
        let mut rebuilt = crate::arena::Arena::new();
        rebuilt.extend(list);
        *ids = rebuilt;
        self.reader_view = None;
    }

    /// Snapshots preserve these namespace member IDs, so a new deferred analyzer only
    /// examines declarations added after its definition-time view.
    fn count_namespace_globals(&mut self, shared: usize) -> usize {
        let (seen, ids) = &mut self.namespace_globals;
        debug_assert!(*seen <= shared);
        ids.extend(
            (*seen..shared)
                .zip(self.program.globals.range(*seen..shared))
                .filter_map(|(index, global)| {
                    (global.namespace == self.namespace && !global.unbound)
                        .then_some(GlobalId(index))
                }),
        );
        *seen = shared;
        ids.len()
    }

    fn needs_reader(&self, root: NodeId) -> bool {
        if self
            .generated
            .get(root.0)
            .and_then(Option::as_ref)
            .is_some()
        {
            return false;
        }
        let span = &self.syntax.nodes[root.0].span;
        if self.discards[self.next_discard..]
            .iter()
            .any(|id| span.contains(&self.syntax.nodes[id.0].span.start))
        {
            return true;
        }
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            match &self.syntax.nodes[id.0].kind {
                NodeKind::Regex
                | NodeKind::Tagged { .. }
                | NodeKind::Metadata { .. }
                | NodeKind::NamespacedMap { .. }
                | NodeKind::ReadEval { .. }
                | NodeKind::Collection {
                    kind: CollectionKind::AnonymousFn,
                    ..
                }
                | NodeKind::Prefix {
                    kind:
                        PrefixKind::SyntaxQuote
                        | PrefixKind::Deref
                        | PrefixKind::VarQuote
                        | PrefixKind::Unquote
                        | PrefixKind::UnquoteSplicing,
                    ..
                } => return true,
                NodeKind::Collection { children, .. } => pending.extend(children),
                NodeKind::Prefix { form, .. } => pending.push(*form),
                _ => (),
            }
        }
        false
    }

    fn read_discards_before(&mut self, end: usize) -> Result<(), AnalysisError> {
        while let Some(&id) = self.discards.get(self.next_discard) {
            if self.syntax.nodes[id.0].span.start >= end {
                break;
            }
            self.next_discard += 1;
            self.read_discard(id)?;
        }
        Ok(())
    }

    fn read_discard(&mut self, id: NodeId) -> Result<(), AnalysisError> {
        let check_discard_sets = |analyzer: &mut Self, discard: NodeId| {
            let inner = match analyzer.syntax.nodes[discard.0].kind {
                NodeKind::Discard { form } => form,
                _ => discard,
            };
            analyzer.check_compiler_sets(inner)
        };
        if self.resolution.reader_conditionals {
            check_discard_sets(self, id)?;
        }
        self.compiler_read_form(id).map_err(|e| AnalysisError {
            span: e.span.bytes(),
            kind: AnalysisErrorKind::MacroExpansion(format!("reader: {}", e.message)),
        })?;
        while let Some(&discard) = self.discards.get(self.next_discard) {
            if self.syntax.nodes[discard.0].span.start >= self.syntax.nodes[id.0].span.end {
                break;
            }
            self.next_discard += 1;
            if self.resolution.reader_conditionals {
                check_discard_sets(self, discard)?;
            }
        }
        Ok(())
    }

    fn reader_bindings(&mut self) -> Vec<(String, String, String)> {
        let shared = if self.deferred_unit {
            self.program.globals.frozen()
        } else {
            self.program.globals.len()
        };
        self.count_namespace_globals(shared);
        // Resolve compiler exception class/helper names against the JS core,
        // independently of the native class/Var surface, before
        // applying explicit excludes, refers and namespace definitions below.
        let mut bindings = [
            "ExceptionInfo",
            "ex-info",
            "ex-data",
            "ex-message",
            "ex-cause",
            "instance?",
            "Throwable->map",
        ]
        .into_iter()
        .map(|name| (name.into(), "cljs.core".into(), name.into()))
        .collect::<Vec<_>>();
        bindings.extend(
            self.resolution
                .excludes
                .iter()
                .map(|name| (name.clone(), self.namespace.into(), name.clone())),
        );
        bindings.extend(self.resolution.refers.clone());
        bindings.extend(self.macro_host.reader_refers(self.namespace));
        bindings.extend(
            self.namespace_globals
                .1
                .iter()
                .map(|id| &self.program.globals[id.0])
                .filter(|g| !g.unbound)
                .chain(
                    self.program
                        .globals
                        .range(shared..self.program.globals.len())
                        .filter(|g| g.namespace == self.namespace && !g.unbound),
                )
                .map(|g| (g.name.clone(), g.namespace.clone(), g.name.clone())),
        );
        bindings.extend(
            self.macro_host
                .source_macro_names(self.namespace)
                .into_iter()
                .map(|name| (name.clone(), self.namespace.into(), name)),
        );
        bindings
    }

    fn compiler_read_form(&mut self, id: NodeId) -> Result<Form, crate::compiler_data::ReadError> {
        if let Some(form) = self.generated.get(id.0).and_then(Option::as_ref) {
            return Ok(form.clone());
        }
        self.update_reader_view();
        let source = self.macro_source.as_ref().expect("reader view source");
        let view = &self.reader_view.as_ref().expect("reader view").view;
        // Only the spelling of a binding affects syntax quotation. Resolve
        // names that are actually read against this analyzer's current snapshot.
        let bindings = |name: &crate::compiler_data::Name| {
            let target = if name.namespace().is_some() {
                name
            } else {
                view.refers.get(name)?
            };
            let namespace = String::from_utf16(target.namespace()?).ok()?;
            let member = String::from_utf16(target.name()).ok()?;
            let id = self.globals.get(&(namespace, member))?;
            self.program.globals[id.0].declared.then(|| target.clone())
        };
        self.macro_host.lower_form_in_view(
            source,
            &self.syntax,
            id,
            view,
            &self.discards,
            Some(&bindings),
        )
    }

    /// Build the reader's view of this namespace, or extend the one built for
    /// an earlier form with the declarations since: bindings only grow, so
    /// the view is rebuilt only when its aliases, refers, excludes or macros
    /// changed.
    fn update_reader_view(&mut self) {
        use crate::compiler_data::Name;
        let aliases = self
            .macro_host
            .reader_aliases(self.namespace, self.aliases, self.requires);
        let inputs = {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            aliases.hash(&mut hasher);
            self.resolution.refers.hash(&mut hasher);
            self.macro_host
                .reader_refers(self.namespace)
                .hash(&mut hasher);
            self.resolution.excludes.hash(&mut hasher);
            self.macro_host
                .tables
                .javascript_macros
                .len()
                .hash(&mut hasher);
            hasher.finish()
        };
        if self
            .reader_view
            .as_ref()
            .is_some_and(|cache| cache.inputs != inputs)
        {
            self.reader_view = None;
        }
        if self.reader_view.is_none() {
            let globals = self.reader_bindings();
            let source = self.macro_source.get_or_insert_with(|| {
                Source::new(
                    self.resolution
                        .source_name
                        .as_deref()
                        .unwrap_or(self.namespace),
                    self.source,
                )
            });
            let mut view = crate::compiler_reader::NamespaceView::new(self.namespace, source);
            view.aliases = aliases
                .iter()
                .map(|(a, n)| (Name::new(None, a), Name::new(None, n)))
                .collect();
            view.session_namespaces = Some(self.session_namespaces.clone());
            view.refers = globals
                .iter()
                .map(|(a, n, v)| (Name::new(None, a), Name::new(Some(n), v)))
                .collect();
            view.excludes = self
                .resolution
                .excludes
                .iter()
                .map(|n| Name::new(None, n))
                .collect();
            self.macro_host.register_macro_view(&mut view);
            self.reader_view = Some(ReaderView {
                view,
                globals: self.program.globals.len(),
                inputs,
            });
        }
        let cache = self.reader_view.as_mut().unwrap();
        // A newly introduced local name shadows a refer even before its value
        // is declared. Declared binding precedence is resolved on demand above.
        let added = cache.globals..self.program.globals.len();
        cache.globals = self.program.globals.len();
        for global in self.program.globals.range(added) {
            if global.namespace == self.namespace {
                cache.view.refers.insert(
                    Name::new(None, &global.name),
                    Name::new(Some(&global.namespace), &global.name),
                );
            }
        }
    }
    fn expand_reader(&mut self, id: NodeId) -> Result<NodeId, AnalysisError> {
        self.check_compiler_sets(id)?;
        let form = self.compiler_read_form(id).map_err(|e| AnalysisError {
            span: e.span.bytes(),
            kind: AnalysisErrorKind::MacroExpansion(format!("reader: {}", e.message)),
        })?;
        while self.discards.get(self.next_discard).is_some_and(|discard| {
            self.syntax.nodes[discard.0].span.start < self.syntax.nodes[id.0].span.end
        }) {
            self.next_discard += 1;
        }
        self.import_form(&form)
    }

    fn attach_metadata(
        &mut self,
        id: NodeId,
        value: ExprId,
        context: ExprContext,
        quoted: bool,
    ) -> Result<ExprId, AnalysisError> {
        let metadata = self
            .generated
            .get(id.0)
            .and_then(Option::as_ref)
            .and_then(Form::metadata);
        if let Some(metadata) = metadata {
            let metadata = self.import_form(&metadata)?;
            // CLJS strips reader locations and its private analyzed marker from
            // emitted object metadata, including quoted constants. Definition
            // metadata is stored separately and is not filtered here.
            if let NodeKind::Collection {
                kind: CollectionKind::Map,
                children,
            } = self.syntax.nodes[metadata.0].kind.clone()
            {
                let children: Vec<_> = children
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .filter(|pair| {
                        let Some(form) = self.generated.get(pair[0].0).and_then(Option::as_ref)
                        else {
                            return true;
                        };
                        let DatumView::Keyword(name) = form.data().inspect() else {
                            return true;
                        };
                        let local = String::from_utf16_lossy(name.name());
                        let namespace = name.namespace().map(String::from_utf16_lossy);
                        !(namespace.is_none()
                            && matches!(
                                local.as_str(),
                                "file" | "line" | "column" | "end-column" | "end-line" | "source"
                            )
                            || namespace.as_deref() == Some("cljs.analyzer") && local == "analyzed")
                    })
                    .flatten()
                    .copied()
                    .collect();
                if children.is_empty() {
                    return Ok(value);
                }
                self.syntax.to_mut().nodes[metadata.0].kind = NodeKind::Collection {
                    kind: CollectionKind::Map,
                    children,
                };
            }
            let metadata = if !quoted {
                // Runtime object metadata is evaluated with the value.
                // In letfn this is initializer work, before entering the body.
                self.non_tail_form(metadata, ExprContext::Value)?
            } else {
                self.datum(metadata, ExprContext::Value)?
            };
            if let ExprKind::Reify {
                metadata: initial, ..
            } = &mut self.program.exprs[value.0].kind
            {
                *initial = Some(metadata);
                return Ok(value);
            }
            return Ok(self.push(
                ExprKind::WithMeta { value, metadata },
                self.syntax.nodes[id.0].span.clone(),
                context,
            ));
        }
        Ok(value)
    }

    fn reader_literal(
        &mut self,
        form: &Form,
        kind: CompilerLiteralKind,
        context: ExprContext,
        quoted: bool,
    ) -> Result<ExprId, AnalysisError> {
        let data = form
            .data()
            .compiler_literal_data()
            .expect("compiler literal payload");
        if kind == CompilerLiteralKind::BigInteger {
            let DatumView::String(text) = data.inspect() else {
                unreachable!("integer payload")
            };
            let value = String::from_utf16_lossy(&text)
                .parse::<f64>()
                .expect("validated integer");
            return Ok(self.push(ExprKind::Number(value), form.span().bytes(), context));
        }
        let payload = if let Some(payload) = form.node().compiler_payload.and_then(|id| form.at(id))
        {
            payload
        } else {
            Form::from_data(data, form.span(), form.node().origin.clone())
        };
        let payload = self.import_form(&payload)?;
        let mut items = Vec::new();
        if matches!(
            kind,
            CompilerLiteralKind::JsArray
                | CompilerLiteralKind::JsObject
                | CompilerLiteralKind::Queue
        ) {
            let NodeKind::Collection { children, .. } = self.syntax.nodes[payload.0].kind.clone()
            else {
                unreachable!()
            };
            for (index, child) in children.into_iter().enumerate() {
                if kind == CompilerLiteralKind::JsObject && index % 2 == 0 {
                    let string = match self.generated[child.0].as_ref().unwrap().data().inspect() {
                        DatumView::Keyword(name) => name.name().to_vec(),
                        DatumView::String(text) => text.to_vec(),
                        _ => unreachable!("validated JS key"),
                    };
                    let string = self.own_string(string);
                    items.push(self.push(
                        ExprKind::String(string),
                        form.span().bytes(),
                        ExprContext::Value,
                    ));
                } else {
                    items.push(if quoted {
                        self.datum(child, ExprContext::Value)?
                    } else {
                        self.non_tail_form(child, ExprContext::Value)?
                    });
                }
            }
        } else {
            items.push(self.datum(payload, ExprContext::Value)?);
        }
        Ok(self.push(
            ExprKind::ReaderLiteral {
                kind,
                items,
                quoted,
            },
            form.span().bytes(),
            context,
        ))
    }

    /// Append semantic data directly to a private syntax arena. Spellings are
    /// owned side-table data, never printed/reparsed or sliced from fake source.
    fn import_form(&mut self, form: &Form) -> Result<NodeId, AnalysisError> {
        self.import_form_view(form.view())
    }

    fn import_form_view(
        &mut self,
        form: crate::compiler_data::FormView<'_>,
    ) -> Result<NodeId, AnalysisError> {
        use crate::compiler_data::DatumKind;
        let mut spelling = None;
        let mut numeric = None;
        let unsupported = |what| AnalysisError {
            kind: AnalysisErrorKind::Unsupported(what),
            span: form.span().bytes(),
        };
        let kind = match &form.node().kind {
            FormKind::Collection { kind, .. } => {
                let children = form
                    .children()
                    .map(|child| self.import_form_view(child))
                    .collect::<Result<_, _>>()?;
                NodeKind::Collection {
                    kind: *kind,
                    children,
                }
            }
            FormKind::Scalar => match form.data().kind() {
                DatumKind::Nil => NodeKind::Nil,
                DatumKind::Boolean(value) => NodeKind::Boolean(*value),
                DatumKind::Integer(value) => {
                    numeric = Some(Some(*value as f64));
                    NodeKind::Number(NumberKind::Integer)
                }
                DatumKind::Double(value) => {
                    numeric = Some(Some(*value));
                    NodeKind::Number(NumberKind::Float)
                }
                DatumKind::Keyword(_) => NodeKind::Keyword {
                    auto_resolve: false,
                },
                DatumKind::Ratio {
                    numerator,
                    denominator,
                } => {
                    if *denominator != 1 {
                        return Err(unsupported(
                            "non-integral ratios are not ClojureScript constants".into(),
                        ));
                    }
                    numeric = Some(Some(*numerator as f64));
                    NodeKind::Number(NumberKind::Integer)
                }
                DatumKind::CompilerLiteral { .. } => NodeKind::Regex,
                DatumKind::Character(value) => {
                    NodeKind::String(crate::StringValue::Decoded(vec![*value]))
                }
                DatumKind::String(value) => {
                    NodeKind::String(crate::StringValue::Decoded(value.to_vec()))
                }
                DatumKind::Symbol(name) => {
                    // Invalid Unicode is legal quoted name data. Delay the
                    // executable-name check until analysis knows its context.
                    spelling = Some(
                        String::from_utf16(name.name())
                            .and_then(|local| match name.namespace() {
                                Some(ns) => String::from_utf16(ns)
                                    .map(|namespace| format!("{namespace}/{local}")),
                                None => Ok(local),
                            })
                            .unwrap_or_default(),
                    );
                    NodeKind::Symbol
                }
                DatumKind::Collection { .. } => {
                    return Err(unsupported(format!(
                        "runtime value generated by a macro: {:?}",
                        form.data().inspect()
                    )));
                }
            },
        };
        let id = NodeId(self.syntax.nodes.len());
        self.syntax.to_mut().nodes.push(crate::Node {
            kind,
            span: form.span().bytes(),
        });
        self.generated.resize(id.0, None);
        self.spellings.resize(id.0, None);
        self.numbers.resize(id.0, None);
        self.generated.push(Some(form.to_form()));
        self.spellings.push(spelling);
        self.numbers.push(numeric);
        Ok(id)
    }

    fn body(
        &mut self,
        forms: &[NodeId],
        span: Span,
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let mut exprs = Vec::with_capacity(forms.len());
        for (index, &form) in forms.iter().enumerate() {
            if self.top_level {
                // The earlier forms' expressions are final (a bundle's
                // placeholder is cleared within its own form), so a unit
                // the form registers starts from their record layouts.
                self.record_layouts.extend(&self.program.exprs);
            }
            exprs.push(if index + 1 == forms.len() {
                self.form(form, context)?
            } else {
                self.non_tail_form(form, ExprContext::Discard)?
            });
            // Warning APIs report diagnostics form by form, before any
            // later source failure. Later forms' analysis sees what earlier
            // units define, such as a record's fields for constructor arity
            // warnings, so the units drain after each form until the namespace
            // defines a macro of its own: its macros may call any definition
            // of the namespace, which upstream loads as Clojure before they
            // expand. Its units then drain at the end, as without warnings,
            // and their warnings keep the order a drain here gives. What a
            // drain here publishes is the namespace's own: later namespaces
            // see it from its drain point on, as without warnings
            // ([`Self::withhold_published`]).
            if self.options.warning_mode && !self.deferred.is_empty() {
                if self.defines_macros {
                    let at = self.warnings.len();
                    for deferred in self.deferred.iter_mut().rev() {
                        if deferred.warnings_at.is_some() {
                            break;
                        }
                        deferred.warnings_at = Some(at);
                    }
                } else {
                    self.drain_deferred()?;
                }
            }
        }
        Ok(self.push(ExprKind::Do(exprs), span, context))
    }

    fn if_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        if !(2..=3).contains(&args.len()) {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm(
                    "if requires a test, a then branch, and an optional else branch",
                ),
            ));
        }
        let test = self.non_tail_form(args[0], ExprContext::Value)?;
        let yes = self.form(args[1], context)?;
        let no = if let Some(&no) = args.get(2) {
            self.form(no, context)?
        } else {
            self.push(ExprKind::Nil, self.syntax.nodes[id.0].span.clone(), context)
        };
        Ok(self.push(
            ExprKind::If { test, yes, no },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn vector(&self, id: NodeId, message: &'static str) -> Result<&[NodeId], AnalysisError> {
        match &self.syntax.nodes[id.0].kind {
            NodeKind::Collection {
                kind: CollectionKind::Vector,
                children,
            } => Ok(children),
            _ => Err(self.error(id, AnalysisErrorKind::InvalidForm(message))),
        }
    }

    fn let_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
        is_loop: bool,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&bindings, body)) = args.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("let* requires a binding vector"),
            ));
        };
        let pairs = self
            .vector(bindings, "let* requires a binding vector")?
            .to_vec();
        if !pairs.len().is_multiple_of(2) {
            return Err(self.error(
                bindings,
                AnalysisErrorKind::InvalidForm("let* requires an even number of binding forms"),
            ));
        }
        self.env.scopes.push(Vec::new());
        let result = (|| {
            let mut bindings = Vec::with_capacity(pairs.len() / 2);
            for pair in pairs.as_chunks::<2>().0 {
                self.binding_name(pair[0])?;
                // Own initializer sees outer bindings, but never its new binding.
                let init = self.non_tail_form(pair[1], ExprContext::Value)?;
                let local = self.bind(pair[0])?;
                bindings.push((local, init));
            }
            let span = self.syntax.nodes[id.0].span.clone();
            let target = is_loop.then(|| {
                self.new_recur_target(bindings.iter().map(|(id, _)| *id).collect(), false)
            });
            let previous = self.recur_target;
            if let Some(target) = target {
                self.recur_target = Some(target);
                for &(local, _) in &bindings {
                    self.local_kinds.insert(local, ("loop", None));
                }
            }
            let body = self.body(
                body,
                span.clone(),
                if context == ExprContext::Value {
                    ExprContext::Return
                } else {
                    context
                },
            );
            self.recur_target = previous;
            let body = body?;
            Ok(self.push(
                if let Some(target) = target {
                    ExprKind::Loop {
                        target,
                        bindings,
                        body,
                    }
                } else {
                    ExprKind::Let { bindings, body }
                },
                span,
                context,
            ))
        })();
        self.env.scopes.pop();
        result
    }

    fn letfn_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let Some((&bindings, body)) = args.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("letfn* requires a binding vector"),
            ));
        };
        let pairs = self
            .vector(bindings, "letfn* requires a binding vector")?
            .to_vec();
        if !pairs.len().is_multiple_of(2) {
            return Err(self.error(
                bindings,
                AnalysisErrorKind::InvalidForm("letfn* requires an even number of binding forms"),
            ));
        }
        self.env.scopes.push(Vec::new());
        let result = (|| {
            // Allocate the complete group before analyzing any initializer.
            // Like CLJS's name->initializer map, repeated names keep their last
            // declaration; no discarded initializer is analyzed or evaluated.
            let mut declarations: Vec<(LocalId, NodeId)> = Vec::new();
            for pair in pairs.as_chunks::<2>().0 {
                let name = self.binding_name(pair[0])?;
                if let Some((_, init)) = declarations
                    .iter_mut()
                    .find(|(local, _)| self.program.locals[local.0].name == name)
                {
                    *init = pair[1];
                } else {
                    let local = self.bind(pair[0])?;
                    self.local_kinds.insert(local, ("letfn", None));
                    declarations.push((local, pair[1]));
                }
            }
            let mut bindings = Vec::with_capacity(declarations.len());
            for (local, initializer) in declarations {
                let init = self.non_tail_form(initializer, ExprContext::Value)?;
                let mut function = init;
                while let ExprKind::WithMeta { value, .. } = self.program.exprs[function.0].kind {
                    function = value;
                }
                if !matches!(self.program.exprs[function.0].kind, ExprKind::Fn { .. }) {
                    return Err(self.error(
                        initializer,
                        AnalysisErrorKind::InvalidForm("letfn* initializers must be functions"),
                    ));
                }
                bindings.push((local, init));
            }
            let span = self.syntax.nodes[id.0].span.clone();
            let body = self.body(
                body,
                span.clone(),
                if context == ExprContext::Value {
                    ExprContext::Return
                } else {
                    context
                },
            )?;
            Ok(self.push(ExprKind::LetFn { bindings, body }, span, context))
        })();
        self.env.scopes.pop();
        result
    }

    fn throw_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        if args.len() != 1 {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("throw requires one argument"),
            ));
        }
        let value = self.non_tail_form(args[0], ExprContext::Value)?;
        Ok(self.push(
            ExprKind::Throw(value),
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn try_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let previous = self.recur_target.take();
        let result = (|| {
            let mut body_forms = Vec::new();
            let mut parsed_body = None;
            let mut catches = Vec::new();
            let mut finally = None;
            let body_context = if context == ExprContext::Value {
                ExprContext::Return
            } else {
                context
            };
            for &arg in args {
                let clause = match &self.syntax.nodes[arg.0].kind {
                    NodeKind::Collection {
                        kind: CollectionKind::List,
                        children,
                    } if !children.is_empty() => {
                        Some((self.spelling(children[0]).to_owned(), children.clone()))
                    }
                    _ => None,
                };
                if parsed_body.is_none()
                    && clause
                        .as_ref()
                        .is_some_and(|(name, _)| matches!(name.as_str(), "catch" | "finally"))
                {
                    parsed_body = Some(self.body(
                        &body_forms,
                        self.syntax.nodes[id.0].span.clone(),
                        body_context,
                    )?);
                }
                match clause.as_ref().map(|(name, _)| name.as_str()) {
                    Some("catch") => {
                        let items = &clause.as_ref().unwrap().1;
                        if items.len() < 3
                            || finally.is_some()
                            || catches.iter().any(|c: &CatchClause| c.class.is_none())
                        {
                            return Err(self.error(
                                arg,
                                AnalysisErrorKind::InvalidForm("invalid catch clause"),
                            ));
                        }
                        let default_catch = if let Some(form) =
                            self.generated.get(items[1].0).and_then(Option::as_ref)
                        {
                            matches!(form.data().inspect(), DatumView::Keyword(name)
                                if name.namespace().is_none() && name.name().iter().copied().eq("default".encode_utf16()))
                        } else {
                            self.spelling(items[1]) == ":default"
                        };
                        let class = if default_catch {
                            None
                        } else {
                            Some(self.non_tail_form(items[1], ExprContext::Value)?)
                        };
                        self.env.scopes.push(Vec::new());
                        let parsed = (|| {
                            let binding = self.bind(items[2])?;
                            let body = self.body(
                                &items[3..],
                                self.syntax.nodes[arg.0].span.clone(),
                                body_context,
                            )?;
                            Ok(CatchClause {
                                class,
                                binding,
                                body,
                            })
                        })();
                        self.env.scopes.pop();
                        catches.push(parsed?);
                    }
                    Some("finally") => {
                        if finally.is_some() {
                            return Err(self.error(
                                arg,
                                AnalysisErrorKind::InvalidForm("duplicate finally clause"),
                            ));
                        }
                        finally = Some(self.body(
                            &clause.as_ref().unwrap().1[1..],
                            self.syntax.nodes[arg.0].span.clone(),
                            ExprContext::Discard,
                        )?);
                    }
                    _ if catches.is_empty() && finally.is_none() => body_forms.push(arg),
                    _ => {
                        return Err(self.error(
                            arg,
                            AnalysisErrorKind::InvalidForm(
                                "try body must precede catch and finally clauses",
                            ),
                        ));
                    }
                }
            }
            let body = match parsed_body {
                Some(body) => body,
                None => self.body(
                    &body_forms,
                    self.syntax.nodes[id.0].span.clone(),
                    body_context,
                )?,
            };
            Ok(self.push(
                ExprKind::Try {
                    body,
                    catches,
                    finally,
                },
                self.syntax.nodes[id.0].span.clone(),
                context,
            ))
        })();
        self.recur_target = previous;
        result
    }

    fn case_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
        compiler_macro: bool,
    ) -> Result<ExprId, AnalysisError> {
        if !(3..=4).contains(&args.len()) {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm(
                    "case* requires a selector, grouped tests, branches and optional default",
                ),
            ));
        }
        let mut raw = self
            .vector(args[1], "case* requires a test vector")?
            .to_vec();
        if compiler_macro
            && let Some(metadata) = self
                .generated
                .get(id.0)
                .and_then(Option::as_ref)
                .and_then(Form::metadata)
            && let Some(source) = metadata
                .children()
                .as_chunks::<2>()
                .0
                .iter()
                .find_map(|pair| {
                    matches!(pair[0].data().inspect(), DatumView::Keyword(name)
                    if name == crate::compiler_data::Name::new(Some("light-cljs"), "case-source"))
                    .then(|| pair[1].clone())
                })
        {
            // The core macro executes normally, but its scalar arguments cannot
            // carry reader identity once characters/strings and numeric categories
            // become the same JavaScript primitives. Recover constant groups from the
            // unmodified borrowed whole source, preserving their reader identity
            // and locations. Branches retain the executed macro's grouped shape.
            let clauses = source.children();
            let mut groups = Vec::new();
            for pair in clauses.get(2..).unwrap_or_default().as_chunks::<2>().0 {
                let tests = if matches!(
                    pair[0].node().kind,
                    FormKind::Collection {
                        kind: CollectionKind::List,
                        ..
                    }
                ) {
                    pair[0].children()
                } else {
                    vec![pair[0].clone()]
                };
                let children = tests
                    .iter()
                    .map(|test| self.import_form(test))
                    .collect::<Result<Vec<_>, _>>()?;
                let group = NodeId(self.syntax.nodes.len());
                self.syntax.to_mut().nodes.push(crate::Node {
                    kind: NodeKind::Collection {
                        kind: CollectionKind::Vector,
                        children,
                    },
                    span: pair[0].span().bytes(),
                });
                groups.push(group);
            }
            raw = groups;
        }
        let (pairs, default_node) = {
            if !compiler_macro && !matches!(self.syntax.nodes[args[0].0].kind, NodeKind::Symbol) {
                return Err(self.error(
                    args[0],
                    AnalysisErrorKind::InvalidForm("case* must switch on a symbol"),
                ));
            }
            let thens = self
                .vector(args[2], "case* requires a branch vector")?
                .to_vec();
            if raw.len() != thens.len() {
                return Err(self.error(
                    id,
                    AnalysisErrorKind::InvalidForm("case* test and branch counts differ"),
                ));
            }
            let mut pairs = Vec::new();
            for (tests, then) in raw.into_iter().zip(thens) {
                for &test in self.vector(tests, "case* requires constant groups")? {
                    pairs.extend([test, then]);
                }
            }
            (pairs, args.get(3))
        };
        if !pairs.len().is_multiple_of(2) {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("case* requires constant/branch pairs"),
            ));
        }
        let test = self.non_tail_form(args[0], ExprContext::Value)?;
        let keyword_tests =
            compiler_macro
                && !pairs.is_empty()
                && pairs.as_chunks::<2>().0.iter().all(|pair| {
                    matches!(self.syntax.nodes[pair[0].0].kind, NodeKind::Keyword { .. })
                });
        let mut constants = HashMap::new();
        let mut primitive_tests = true;
        for pair in pairs.as_chunks::<2>().0 {
            match self.syntax.nodes[pair[0].0].kind {
                NodeKind::Number(_)
                | NodeKind::String(_)
                | NodeKind::Character(_)
                | NodeKind::SymbolicValue(_) => {}
                NodeKind::Symbol => {
                    let name = self.spelling(pair[0]).to_owned();
                    if let Ok(kind @ ExprKind::Global(_)) = self.resolve(pair[0], &name) {
                        let value = self.push(
                            kind,
                            self.syntax.nodes[pair[0].0].span.clone(),
                            ExprContext::Value,
                        );
                        if self.case_constant(value) {
                            constants.insert(pair[0], value);
                        } else {
                            primitive_tests = false;
                        }
                    } else {
                        primitive_tests = false;
                    }
                }
                _ => primitive_tests = false,
            }
        }
        let mut branches = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        let mut analyzed_branches = HashMap::new();
        for pair in pairs.as_chunks::<2>().0 {
            if compiler_macro
                && let Some(data) = self.reader_identity(pair[0], true)?
                && !seen.insert(data)
            {
                return Err(self.error(
                    pair[0],
                    AnalysisErrorKind::InvalidForm("duplicate case test constant"),
                ));
            }
            let constant = if primitive_tests && let Some(&value) = constants.get(&pair[0]) {
                value
            } else if compiler_macro
                && matches!(self.syntax.nodes[pair[0].0].kind, NodeKind::Symbol)
            {
                self.datum(pair[0], ExprContext::Value)?
            } else {
                let value = self.non_tail_form(pair[0], ExprContext::Value)?;
                if !compiler_macro && !self.case_constant(value) {
                    return Err(self.error(
                        pair[0],
                        AnalysisErrorKind::InvalidForm(
                            "case* tests must be numbers, strings, or constants",
                        ),
                    ));
                }
                value
            };
            let branch = if let Some(&branch) = analyzed_branches.get(&pair[1]) {
                branch
            } else {
                let branch = self.form(pair[1], context)?;
                analyzed_branches.insert(pair[1], branch);
                branch
            };
            branches.push((constant, branch));
        }
        let default = default_node
            .map(|&arg| self.form(arg, context))
            .transpose()?;
        let default = if !compiler_macro && default.is_none() {
            Some(self.push(ExprKind::Nil, self.syntax.nodes[id.0].span.clone(), context))
        } else {
            default
        };
        Ok(self.push(
            ExprKind::Case {
                strict: !compiler_macro || primitive_tests,
                keyword_tests,
                test,
                branches,
                default,
            },
            self.syntax.nodes[id.0].span.clone(),
            context,
        ))
    }

    fn case_constant(&self, value: ExprId) -> bool {
        match self.program.exprs[value.0].kind {
            ExprKind::Number(_) | ExprKind::String(_) => true,
            ExprKind::Global(global) => {
                self.program.globals[global.0]
                    .metadata
                    .is_some_and(|metadata| {
                        let ExprKind::Map(ref pairs) = self.program.exprs[metadata.0].kind else {
                            return false;
                        };
                        pairs.as_chunks::<2>().0.iter().any(|&[key, value]| {
                            let ExprKind::Keyword(name) = self.program.exprs[key.0].kind else {
                                return false;
                            };
                            let name = &self.program.named_literals[name.0];
                            name.namespace.is_none()
                                && self.program.strings[name.name.0]
                                    == "const".encode_utf16().collect::<Vec<_>>()
                                && !matches!(
                                    self.program.exprs[value.0].kind,
                                    ExprKind::Nil | ExprKind::Bool(false)
                                )
                        })
                    })
            }
            _ => false,
        }
    }

    // Deferred bodies use an ordinary zero-argument function so captured locals,
    // recur targets and exception boundaries follow the existing closure path.
    fn deferred_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
        delay: bool,
    ) -> Result<ExprId, AnalysisError> {
        let span = self.syntax.nodes[id.0].span.clone();
        let parameters = NodeId(self.syntax.nodes.len());
        self.syntax.to_mut().nodes.push(crate::Node {
            kind: NodeKind::Collection {
                kind: CollectionKind::Vector,
                children: vec![],
            },
            span: span.clone(),
        });
        let mut body = vec![parameters];
        body.extend_from_slice(args);
        let thunk = self.fn_form(id, &body, ExprContext::Value)?;
        let nil = self.push(ExprKind::Nil, span.clone(), ExprContext::Value);
        let callee = self.push(
            ExprKind::CoreFn(if delay {
                CoreFnId::Delay
            } else {
                CoreFnId::LazySeq
            }),
            span.clone(),
            ExprContext::Value,
        );
        Ok(self.push(
            ExprKind::Construct {
                callee,
                args: if delay {
                    vec![thunk, nil]
                } else {
                    vec![nil, thunk, nil, nil]
                },
            },
            span,
            context,
        ))
    }

    fn fn_form(
        &mut self,
        id: NodeId,
        args: &[NodeId],
        context: ExprContext,
    ) -> Result<ExprId, AnalysisError> {
        let (name, args) = match args.split_first() {
            Some((&name, rest)) if matches!(self.syntax.nodes[name.0].kind, NodeKind::Symbol) => {
                (Some(name), rest)
            }
            _ => (None, args),
        };
        // Upstream's `fn*` is async when its self-name or its `fn*` symbol
        // has `:async` metadata; `fn` and `defn` move theirs to the `fn*`
        // symbol (`MacroHost::expand_compiler_seed`). `delay` and `lazy-seq`
        // thunks never are.
        let operator = match &self.syntax.nodes[id.0].kind {
            NodeKind::Collection {
                kind: CollectionKind::List,
                children,
            } => children
                .first()
                .copied()
                .filter(|&operator| self.spelling(operator) == "fn*"),
            _ => None,
        };
        let asynchronous = operator.into_iter().chain(name).any(|node| {
            self.metadata_entry(node, "async").is_some_and(|value| {
                !matches!(
                    value.data().inspect(),
                    DatumView::Nil | DatumView::Boolean(false)
                )
            })
        });
        let methods = match args.first().map(|id| &self.syntax.nodes[id.0].kind) {
            Some(NodeKind::Collection {
                kind: CollectionKind::Vector,
                ..
            }) => vec![args.to_vec()],
            _ => {
                if args.is_empty() {
                    return Err(self.error(
                        id,
                        AnalysisErrorKind::InvalidForm("fn* requires a parameter vector"),
                    ));
                }
                args.iter()
                    .map(|&method| match &self.syntax.nodes[method.0].kind {
                        NodeKind::Collection {
                            kind: CollectionKind::List,
                            children,
                        } => {
                            if args.len() > 1 && children.is_empty() {
                                return Err(self.error(
                                    method,
                                    AnalysisErrorKind::InvalidForm(
                                        "fn* requires a parameter vector",
                                    ),
                                ));
                            }
                            Ok(children.clone())
                        }
                        _ => Err(self.error(
                            method,
                            AnalysisErrorKind::InvalidForm(
                                "fn* arities must be lists beginning with a parameter vector",
                            ),
                        )),
                    })
                    .collect::<Result<Vec<_>, _>>()?
            }
        };
        self.env.scopes.push(Vec::new());
        let result = (|| {
            let name = name.map(|name| self.bind(name)).transpose()?;
            if let Some(name) = name {
                self.local_kinds.insert(name, ("fn", None));
            }
            // A plain loop and an out-of-line overload check keep this
            // recursive frame small enough for accepted nesting on a 2 MiB stack.
            let mut analyzed = Vec::with_capacity(methods.len());
            for method in &methods {
                analyzed.push(self.fn_method(id, method, MethodKind::Function, asynchronous)?);
            }
            self.check_fn_overloads(id, name, &analyzed)?;
            let span = self.syntax.nodes[id.0].span.clone();
            Ok(self.push(
                ExprKind::Fn {
                    name,
                    methods: analyzed,
                },
                span,
                context,
            ))
        })();
        self.env.scopes.pop();
        result
    }

    #[inline(never)]
    fn check_fn_overloads(
        &mut self,
        id: NodeId,
        name: Option<LocalId>,
        methods: &[FnMethod],
    ) -> Result<(), AnalysisError> {
        let diagnostic_name = name
            .map(|name| self.program.locals[name.0].name.clone())
            .or_else(|| self.definition_name.clone())
            .unwrap_or_default();
        let mut fixed = std::collections::HashSet::new();
        let mut variadic = None;
        for method in methods {
            if method.rest.is_some() {
                if let Some(previous) = variadic.replace(method.params.len()) {
                    self.warn(
                        id,
                        "multiple-variadic-overloads",
                        format!("{diagnostic_name}: Can't have more than 1 variadic overload"),
                    );
                    if previous == method.params.len() {
                        self.warn(
                            id,
                            "overload-arity",
                            format!("{diagnostic_name}: Can't have 2 overloads with same arity"),
                        );
                    }
                    if self.options.warning_mode {
                        continue;
                    }
                    return Err(self.error(
                        id,
                        AnalysisErrorKind::InvalidForm(
                            "fn* cannot have more than one variadic overload",
                        ),
                    ));
                }
            } else if !fixed.insert(method.params.len()) {
                self.warn(
                    id,
                    "overload-arity",
                    format!("{diagnostic_name}: Can't have 2 overloads with same arity"),
                );
                if self.options.warning_mode {
                    continue;
                }
                return Err(self.error(
                    id,
                    AnalysisErrorKind::InvalidForm(
                        "fn* cannot have two overloads with the same arity",
                    ),
                ));
            }
        }
        if variadic.is_some_and(|max| fixed.iter().any(|&arity| arity > max)) {
            self.warn(id, "variadic-max-arity", format!("{diagnostic_name}: Can't have fixed arity function with more params than variadic function"));
            if !self.options.warning_mode {
                return Err(self.error(
                    id,
                    AnalysisErrorKind::InvalidForm(
                        "fn* fixed arity cannot exceed the variadic fixed prefix",
                    ),
                ));
            }
        }
        if self.generated.get(id.0).and_then(Option::as_ref).is_none()
            && variadic.is_some_and(|prefix| fixed.contains(&(prefix + 1)))
        {
            self.warn(
                id,
                "overload-arity",
                format!("{diagnostic_name}: Can't have 2 overloads with same arity"),
            );
        }
        Ok(())
    }

    fn fn_method(
        &mut self,
        id: NodeId,
        method: &[NodeId],
        method_kind: MethodKind,
        asynchronous: bool,
    ) -> Result<FnMethod, AnalysisError> {
        self.fn_method_with_fields(id, method, method_kind, &[], asynchronous)
    }

    /// One method: a function boundary, whose body may `await` only when
    /// `asynchronous` (upstream analyzes each `fn*` with `:async` set from
    /// its own metadata, so a nested plain `fn` clears it).
    fn fn_method_with_fields(
        &mut self,
        id: NodeId,
        method: &[NodeId],
        method_kind: MethodKind,
        fields: &[(String, bool)],
        asynchronous: bool,
    ) -> Result<FnMethod, AnalysisError> {
        let Some((&parameters, body)) = method.split_first() else {
            return Err(self.error(
                id,
                AnalysisErrorKind::InvalidForm("fn* requires a parameter vector"),
            ));
        };
        let parameters = self
            .vector(parameters, "fn* requires a parameter vector")?
            .to_vec();
        let outer: std::collections::HashSet<_> =
            self.env.scopes.iter().flatten().copied().collect();
        let first_expr = self.program.exprs.len();
        self.env.scopes.push(Vec::new());
        let result = (|| {
            let mut field_locals = Vec::new();
            for (field, mutable) in fields {
                let local = LocalId(self.program.locals.len());
                self.program.locals.push(LocalBinding {
                    name: field.clone(),
                    span: self.syntax.nodes[id.0].span.clone(),
                    source_index: self.source_index,
                });
                self.env.scopes.last_mut().unwrap().push(local);
                self.local_kinds.insert(local, ("field", None));
                field_locals.push((local, *mutable));
            }
            let mut params = Vec::with_capacity(parameters.len());
            let mut rest = None;
            let mut parameters = parameters.into_iter();
            while let Some(parameter) = parameters.next() {
                if self.spelling(parameter) == "&" {
                    let parameter = parameters.next().ok_or_else(|| {
                        self.error(
                            parameter,
                            AnalysisErrorKind::InvalidForm("& requires one rest binding"),
                        )
                    })?;
                    if parameters.next().is_some() {
                        return Err(self.error(
                            parameter,
                            AnalysisErrorKind::InvalidForm("rest binding must be last"),
                        ));
                    }
                    let local = self.bind(parameter)?;
                    self.local_kinds.insert(local, ("arg", Some(params.len())));
                    rest = Some(local);
                    break;
                }
                // CLJS permits repeated parameter symbols: the last binding
                // wins. Unique IDs keep generated strict JavaScript legal.
                let local = self.bind(parameter)?;
                self.local_kinds.insert(local, ("arg", Some(params.len())));
                params.push(local);
            }
            if method_kind != MethodKind::Function
                && let Some(&receiver) = params.first()
            {
                // Canonical type/reify adapters introduce this-as inside the
                // method body, so the receiver shadows even a later formal
                // parameter with the same source name. Keep distinct argument
                // slots and ordinary function last-parameter binding intact.
                let scope = self.env.scopes.last_mut().unwrap();
                scope.retain(|&local| local != receiver);
                scope.push(receiver);
            }
            let span = self.syntax.nodes[id.0].span.clone();
            // CLJS lowers IFn methods by dropping the receiver parameter and
            // binding its source name to this. The analyzer's protocol marker
            // remains on both emitted entries. Their accepted arities intersect
            // at exactly the non-receiver parameter count.
            let target = self.new_recur_target(
                params
                    .iter()
                    .skip(usize::from(method_kind == MethodKind::IFn))
                    .chain(rest.iter())
                    .copied()
                    .collect(),
                method_kind == MethodKind::Protocol,
            );
            let arguments: Vec<_> = params.iter().chain(rest.iter()).copied().collect();
            self.program.recur_targets[target.0].argument_slots = arguments
                .iter()
                .enumerate()
                .skip(usize::from(method_kind == MethodKind::IFn))
                .map(|(index, local)| {
                    (!arguments[index + 1..].iter().any(|later| {
                        self.program.locals[later.0].name == self.program.locals[local.0].name
                    }))
                    .then_some(index)
                })
                .collect();
            if self.type_fields.is_some() && !self.raw_type && method_kind != MethodKind::Function {
                self.program.type_methods.insert(target);
            }
            for &(local, mutable) in &field_locals {
                self.program.field_bindings.insert(local, (target, mutable));
            }
            let previous = self.recur_target.replace(target);
            let outer_asynchronous = std::mem::replace(&mut self.asynchronous, asynchronous);
            let body = self.body(body, span, ExprContext::Return);
            self.asynchronous = outer_asynchronous;
            self.recur_target = previous;
            let body = body?;
            let mut captures = Vec::new();
            for expr in self.program.exprs.tail_from(first_expr) {
                if let ExprKind::Local(local) = expr.kind
                    && outer.contains(&local)
                    && !captures.contains(&local)
                {
                    captures.push(local);
                }
            }
            Ok(FnMethod {
                params,
                rest,
                body,
                target,
                captures,
                asynchronous,
            })
        })();
        self.env.scopes.pop();
        result
    }
}

pub(crate) fn number(text: &str, kind: NumberKind) -> Option<f64> {
    if kind == NumberKind::Float || kind == NumberKind::Decimal {
        return text.trim_end_matches('M').parse::<f64>().ok();
    }
    if kind == NumberKind::Ratio {
        let (n, d) = text.split_once('/')?;
        return crate::reader_literals::integral_ratio(n, d);
    }
    let text = if kind == NumberKind::BigInteger {
        text.strip_suffix('N')?
    } else {
        text
    };
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    let (radix, digits) = if let Some(hex) = unsigned
        .strip_prefix("0x")
        .or_else(|| unsigned.strip_prefix("0X"))
    {
        (16, hex)
    } else if let Some((base, digits)) = unsigned.split_once(['r', 'R']) {
        (base.parse().ok()?, digits)
    } else if unsigned.starts_with('0') {
        (8, unsigned)
    } else {
        (10, unsigned)
    };
    // Decimal parsing supplies correct IEEE rounding even above native integer widths.
    let magnitude = if radix == 10 {
        digits.parse::<f64>().ok()?
    } else if let Ok(n) = u128::from_str_radix(digits, radix) {
        n as f64
    } else {
        // Reader-owned macro arguments preserve exact integer text until the
        // form bridge converts it once. Application literals must round at that
        // same boundary, rather than accumulate rounding at every radix digit.
        crate::reader_literals::integer_key(text)
            .parse::<f64>()
            .ok()?
            .abs()
    };
    Some(if text.starts_with('-') && magnitude != 0.0 {
        -magnitude
    } else {
        magnitude
    })
}

fn js_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_alphabetic() || matches!(c, '_' | '$'))
        && chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | '$'))
}

/// CLJS normalizes double dots before interpreting dots/slashes as host paths.
pub(crate) fn munge_js_path(name: &str) -> Vec<String> {
    name.replace("..", "_DOT__DOT_")
        .replace('/', ".")
        .split('.')
        .map(keyed_js_member)
        .collect()
}

/// A host member as source names it, munged ([`munge_js_member`]), and keyed
/// where it has the shape of a protocol slot (`ns$P$m$arity$N`), marker
/// (`ns$P$`) or mask (`cljs$lang$protocol_mask$partitionN$`): the runtime and
/// emission write those names with the build's key ([`crate::rta::RUNTIME_KEY`],
/// docs/value-layout.md, section 1), so source that names them as members
/// keeps reaching them. The functions' invoke convention
/// (`cljs$core$IFn$_invoke$arity$N`) is not keyed.
pub(crate) fn keyed_js_member(name: &str) -> String {
    let member = munge_js_member(name);
    if protocol_member(&member) {
        member + crate::rta::RUNTIME_KEY
    } else {
        member
    }
}

/// Whether `name` is a keyed name as [`keyed_js_member`] writes one: the
/// shape of a protocol slot, marker or mask followed by the key's
/// placeholder.
pub(crate) fn keyed_name(name: &str) -> bool {
    name.strip_suffix(crate::rta::RUNTIME_KEY)
        .is_some_and(protocol_member)
}

/// Whether the munged `member` has the shape of a protocol slot, marker or
/// mask name ([`keyed_js_member`]).
pub(crate) fn protocol_member(member: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let segments = |s: &str, at_least: usize| {
        let mut count = 0;
        s.split('$').all(|part| {
            count += 1;
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c == '_' || c.is_alphanumeric() || !c.is_ascii())
        }) && count >= at_least
    };
    if let Some(rest) = member.strip_prefix("cljs$lang$protocol_mask$partition") {
        return rest.strip_suffix('$').is_some_and(digits);
    }
    if let Some((stem, arity)) = member.rsplit_once("$arity$") {
        return digits(arity) && stem != "cljs$core$IFn$_invoke" && segments(stem, 3);
    }
    member
        .strip_suffix('$')
        .is_some_and(|stem| segments(stem, 2))
}

/// CLJS host-member munging does not suffix JavaScript reserved words.
pub(crate) fn munge_js_member(name: &str) -> String {
    let mut result = String::new();
    for c in name.chars() {
        result.push_str(match c {
            '-' => "_",
            ':' => "_COLON_",
            '+' => "_PLUS_",
            '>' => "_GT_",
            '<' => "_LT_",
            '=' => "_EQ_",
            '~' => "_TILDE_",
            '!' => "_BANG_",
            '@' => "_CIRCA_",
            '#' => "_SHARP_",
            '\'' => "_SINGLEQUOTE_",
            '"' => "_DOUBLEQUOTE_",
            '%' => "_PERCENT_",
            '^' => "_CARET_",
            '&' => "_AMPERSAND_",
            '*' => "_STAR_",
            '|' => "_BAR_",
            '{' => "_LBRACE_",
            '}' => "_RBRACE_",
            '[' => "_LBRACK_",
            ']' => "_RBRACK_",
            '/' => "$",
            '\\' => "_BSLASH_",
            '?' => "_QMARK_",
            _ => {
                result.push(c);
                continue;
            }
        });
    }
    result
}

/// Advance explicit interactive symbol state without restarting compilation roots.
/// `forms` are the top-level forms of one source, analyzed in turn as one
/// program: one form, or, `ahead` of their turn, the definitions of the rest
/// of a file, whose units a session leaves registered
/// (`InteractiveCompiler::define_ahead`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn analyze_interactive_forms(
    forms: &[Form],
    host: &mut MacroHost,
    previous: Option<&Program>,
    indexes: InteractiveIndexes<'_>,
    definition_view: NamespaceAnalysisView<'_>,
    options: AnalysisOptions,
    warnings: &mut Vec<AnalysisWarning>,
    ahead: bool,
    two_file: Option<&mut Option<TwoFileState>>,
) -> Result<Program, AnalysisError> {
    let source = forms[0].span().source().clone();
    analyze_input(
        source.text(),
        &SyntaxTree {
            nodes: vec![],
            roots: vec![],
        },
        host,
        options,
        warnings,
        AnalysisInputState {
            owned_forms: forms,
            definition_view: Some(definition_view),
            previous,
            indexes: Some(indexes),
            ahead,
            two_file,
            ..Default::default()
        },
    )
}
