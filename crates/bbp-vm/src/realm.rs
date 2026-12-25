// Emitted from crates/big-boy-pants-js/src/realm.goose
#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum Builtin {
    MacroReaderFunction,
    Inc,
    Mapv,
    Vec,
    Into,
    Gensym,
    SharedIncrement,
    SharedRead,
    External,
    Retired,
    VectorFromArray,
    ListFromArray,
    MapFromArray,
    SetFromArray,
    FunctionPrototypeCall,
    FnRest,
    Sequence,
    MapSeq,
    List,
    Symbol,
    IntrinsicRegExp,
    FunctionPrototype,
    Object,
    Function,
    Array,
    Error,
    EvalError,
    RangeError,
    ReferenceError,
    SyntaxError,
    TypeError,
    URIError,
    InternalError,
    ObjectGetPrototypeOf,
    ObjectIs,
    ObjectHasOwn,
    ObjectPrototypeHasOwnProperty,
    ObjectPrototypeValueOf,
    ObjectPrototypeToString,
    ArrayIsArray,
    ErrorPrototypeToString,
    SymbolFunction,
    ObjectGetOwnPropertyDescriptor,
    NativeCoreBinding,
    ArrayPrototypeMap,
    ArrayPrototypeForEach,
    Atom,
    Deref,
    Reset,
    Swap,
    CompareAndSet,
    SwapVals,
    ResetVals,
    Volatile,
    Vreset,
    AddWatch,
    RemoveWatch,
    SetValidator,
    Delay,
    Force,
    Realized,
    IsDelay,
    NativeConstruct,
    GeneratorPrototypeNext,
    GeneratorPrototypeReturn,
    GeneratorPrototypeThrow,
    IteratorPrototypeIterator,
    Eval,
    Number,
    String,
    Boolean,
    NumberPrototypeValueOf,
    NumberPrototypeToString,
    StringPrototypeValueOf,
    StringPrototypeToString,
    BooleanPrototypeValueOf,
    BooleanPrototypeToString,
    FunctionPrototypeHasInstance,
    ArrayPrototypePush,
    ArrayPrototypeJoin,
    ArrayPrototypeToString,
    ArrayPrototypeValues,
    ArrayPrototypeKeys,
    ArrayPrototypeEntries,
    ArrayIteratorPrototypeNext,
    StringPrototypeIterator,
    StringIteratorPrototypeNext,
    Proxy,
    FunctionPrototypeApply,
    ReflectApply,
    ReflectConstruct,
    FunctionPrototypeBind,
    FunctionPrototypeToString,
    ThrowTypeError,
    NativeInterop,
    DeclarationReceiver,
    ExInfo,
    ExData,
    ExMessage,
    ExCause,
    GetIn,
    ExceptionInfo,
    IsInstance,
    Str,
    PrStr,
    Identical,
    ExceptionInfoPrototypeToString,
    Range,
    ObjectDefineProperty,
    ObjectDefineProperties,
    ReflectDefineProperty,
    ReflectGetOwnPropertyDescriptor,
    ReflectDeleteProperty,
    ObjectPrototypeDefineGetter,
    ObjectPrototypeDefineSetter,
    ObjectPrototypeLookupGetter,
    ObjectPrototypeLookupSetter,
    ObjectPreventExtensions,
    ObjectIsExtensible,
    ObjectSeal,
    ObjectIsSealed,
    ObjectFreeze,
    ObjectIsFrozen,
    ReflectIsExtensible,
    ReflectPreventExtensions,
    ObjectCreate,
    ObjectSetPrototypeOf,
    ObjectPrototypeIsPrototypeOf,
    ObjectPrototypeProtoGetter,
    ObjectPrototypeProtoSetter,
    ReflectGetPrototypeOf,
    ReflectSetPrototypeOf,
    ObjectKeys,
    ObjectValues,
    ObjectEntries,
    ObjectGetOwnPropertyNames,
    ObjectGetOwnPropertySymbols,
    ObjectGetOwnPropertyDescriptors,
    ObjectAssign,
    ObjectFromEntries,
    ObjectGroupBy,
    ObjectPrototypePropertyIsEnumerable,
    ObjectPrototypeToLocaleString,
    ReflectOwnKeys,
    ReflectHas,
    SymbolFor,
    SymbolKeyFor,
    SymbolPrototypeToString,
    SymbolPrototypeValueOf,
    SymbolPrototypeDescription,
    SymbolPrototypeToPrimitive,
    ReflectGet,
    ReflectSet,
    ProxyRevocable,
    ProxyRevoke,
    IsNaN,
    IsFinite,
    ParseInt,
    ParseFloat,
    NumberIsNaN,
    NumberIsFinite,
    NumberIsInteger,
    NumberIsSafeInteger,
    MathMin,
    MathMax,
    MathAbs,
    MathFloor,
    MathCeil,
    MathRound,
    MathSqrt,
    MathAcos,
    MathAsin,
    MathAtan,
    MathAtan2,
    MathCos,
    MathExp,
    MathLog,
    MathPow,
    MathSin,
    MathTan,
    MathTrunc,
    MathSign,
    MathCosh,
    MathSinh,
    MathTanh,
    MathAcosh,
    MathAsinh,
    MathAtanh,
    MathExpm1,
    MathLog1p,
    MathLog2,
    MathLog10,
    MathCbrt,
    MathHypot,
    MathRandom,
    MathF16round,
    MathFround,
    MathImul,
    MathClz32,
    MathSumPrecise,
    NativeType,
    ProductTarget,
    RegExp,
    RegExpPrototypeFlags,
    RegExpPrototypeSource,
    RegExpPrototypeGlobal,
    RegExpPrototypeIgnoreCase,
    RegExpPrototypeMultiline,
    RegExpPrototypeDotAll,
    RegExpPrototypeUnicode,
    RegExpPrototypeUnicodeSets,
    RegExpPrototypeSticky,
    RegExpPrototypeHasIndices,
    RegExpPrototypeToString,
    RegExpSpecies,
    RegExpPrototypeMatch,
    RegExpPrototypeExec,
    RegExpPrototypeTest,
    StringPrototypeReplace,
    StringPrototypeReplaceAll,
    RegExpPrototypeReplace,
    Map,
    MapPrototypeSet,
    MapPrototypeGet,
    MapPrototypeHas,
    MapPrototypeDelete,
    MapPrototypeClear,
    MapPrototypeSize,
    MapSpecies,
    Set,
    SetPrototypeAdd,
    SetPrototypeHas,
    SetPrototypeDelete,
    SetPrototypeClear,
    SetPrototypeSize,
    SetSpecies,
    ArraySpecies,
    ArrayPrototypeFilter,
    ArrayPrototypeReduce,
    ArrayPrototypeReduceRight,
    ArrayPrototypeSome,
    ArrayPrototypeEvery,
    ArrayPrototypeFlatMap,
    ArrayPrototypeFind,
    ArrayPrototypeFindIndex,
    ArrayPrototypeFindLast,
    ArrayPrototypeFindLastIndex,
    ArrayPrototypeIndexOf,
    ArrayPrototypeLastIndexOf,
    ArrayPrototypeIncludes,
    ArrayPrototypeAt,
    ArrayPrototypePop,
    ArrayPrototypeShift,
    ArrayPrototypeUnshift,
    ArrayPrototypeSplice,
    ArrayPrototypeReverse,
    ArrayPrototypeFill,
    ArrayPrototypeCopyWithin,
    ArrayPrototypeToSpliced,
    ArrayPrototypeSort,
    ArrayPrototypeToSorted,
    ArrayPrototypeSlice,
    ArrayPrototypeConcat,
    ArrayPrototypeFlat,
    ArrayPrototypeToReversed,
    ArrayPrototypeWith,
    ArrayOf,
    ArrayFrom,
    StringFromCharCode,
    StringFromCodePoint,
    StringRaw,
    StringPrototypeCharAt,
    StringPrototypeCharCodeAt,
    StringPrototypeCodePointAt,
    StringPrototypeAt,
    StringPrototypeIndexOf,
    StringPrototypeLastIndexOf,
    StringPrototypeIncludes,
    StringPrototypeStartsWith,
    StringPrototypeEndsWith,
    StringPrototypeIsWellFormed,
    StringPrototypeToWellFormed,
    MapPrototypeKeys,
    MapPrototypeValues,
    MapPrototypeEntries,
    MapPrototypeForEach,
    MapIteratorPrototypeNext,
    SetPrototypeValues,
    SetPrototypeEntries,
    SetPrototypeForEach,
    SetIteratorPrototypeNext,
    NumberPrototypeToFixed,
    NumberPrototypeToExponential,
    NumberPrototypeToPrecision,
    StringPrototypeSubstring,
    StringPrototypeSubstr,
    StringPrototypeSlice,
    StringPrototypeConcat,
    StringPrototypePadStart,
    StringPrototypePadEnd,
    StringPrototypeRepeat,
    StringPrototypeTrim,
    StringPrototypeTrimStart,
    StringPrototypeTrimEnd,
    StringPrototypeSplit,
    StringPrototypeAnchor,
    StringPrototypeBig,
    StringPrototypeBlink,
    StringPrototypeBold,
    StringPrototypeFixed,
    StringPrototypeFontcolor,
    StringPrototypeFontsize,
    StringPrototypeItalics,
    StringPrototypeLink,
    StringPrototypeSmall,
    StringPrototypeStrike,
    StringPrototypeSub,
    StringPrototypeSup,
    StringPrototypeToUpperCase,
    StringPrototypeToLowerCase,
    StringPrototypeToLocaleUpperCase,
    StringPrototypeToLocaleLowerCase,
    StringPrototypeNormalize,
    WeakMap,
    WeakMapPrototypeSet,
    WeakMapPrototypeGet,
    WeakMapPrototypeHas,
    WeakMapPrototypeDelete,
    WeakSet,
    WeakSetPrototypeAdd,
    WeakSetPrototypeHas,
    WeakSetPrototypeDelete,
    StringPrototypeMatch,
    StringPrototypeMatchAll,
    StringPrototypeSearch,
    RegExpPrototypeMatchAll,
    RegExpPrototypeSearch,
    RegExpPrototypeSplit,
    RegExpStringIteratorPrototypeNext,
    Date,
    DateNow,
    DateUTC,
    DatePrototypeValueOf,
    DatePrototypeToPrimitive,
    DatePrototypeToISOString,
    DatePrototypeGetTimezoneOffset,
    DatePrototypeGetTime,
    DatePrototypeGetYear,
    DatePrototypeGetFullYear,
    DatePrototypeGetUTCFullYear,
    DatePrototypeGetMonth,
    DatePrototypeGetUTCMonth,
    DatePrototypeGetDate,
    DatePrototypeGetUTCDate,
    DatePrototypeGetHours,
    DatePrototypeGetUTCHours,
    DatePrototypeGetMinutes,
    DatePrototypeGetUTCMinutes,
    DatePrototypeGetSeconds,
    DatePrototypeGetUTCSeconds,
    DatePrototypeGetMilliseconds,
    DatePrototypeGetUTCMilliseconds,
    DatePrototypeGetDay,
    DatePrototypeGetUTCDay,
    DatePrototypeSetTime,
    DatePrototypeSetMilliseconds,
    DatePrototypeSetUTCMilliseconds,
    DatePrototypeSetSeconds,
    DatePrototypeSetUTCSeconds,
    DatePrototypeSetMinutes,
    DatePrototypeSetUTCMinutes,
    DatePrototypeSetHours,
    DatePrototypeSetUTCHours,
    DatePrototypeSetDate,
    DatePrototypeSetUTCDate,
    DatePrototypeSetMonth,
    DatePrototypeSetUTCMonth,
    DatePrototypeSetYear,
    DatePrototypeSetFullYear,
    DatePrototypeSetUTCFullYear,
    DatePrototypeToJSON,
    JsonParse,
    JsonStringify,
    Promise,
    PromiseResolve,
    PromiseReject,
    PromiseThen,
    PromiseCatch,
    PromiseFinally,
    ResolveCapability,
    RejectCapability,
    PromiseAll,
    PromiseAllSettled,
    PromiseRace,
    PromiseAny,
    PromiseWithResolvers,
    PromiseTry,
    BigIntFunction,
    BigIntAsIntN,
    BigIntAsUintN,
    BigIntValueOf,
    BigIntToString,
    BigIntToLocaleString,
    ArrayBuffer,
    DataView,
    Int8Array,
    Uint8Array,
    Uint8ClampedArray,
    Int16Array,
    Uint16Array,
    Int32Array,
    Uint32Array,
    Float32Array,
    Float64Array,
    BigInt64Array,
    BigUint64Array,
    BufferIsView,
    BufferSlice,
    BufferByteLength,
    DataBuffer,
    DataByteLength,
    DataByteOffset,
    TypedBuffer,
    TypedByteLength,
    TypedByteOffset,
    TypedLength,
    TypedSet,
    TypedSlice,
    TypedSubarray,
    DataGetInt8,
    DataSetInt8,
    DataGetUint8,
    DataSetUint8,
    DataGetInt16,
    DataSetInt16,
    DataGetUint16,
    DataSetUint16,
    DataGetInt32,
    DataSetInt32,
    DataGetUint32,
    DataSetUint32,
    DataGetFloat32,
    DataSetFloat32,
    DataGetFloat64,
    DataSetFloat64,
    DataGetBigInt64,
    DataSetBigInt64,
    DataGetBigUint64,
    DataSetBigUint64,
    EncodeURI,
    EncodeURIComponent,
    DecodeURI,
    DecodeURIComponent,
    Escape,
    Unescape,
    RegExpEscape,
    DateParse,
    DatePrototypeToString,
    DatePrototypeToDateString,
    DatePrototypeToTimeString,
    DatePrototypeToUTCString,
    AsyncIteratorIdentity,
    AsyncGeneratorNext,
    AsyncGeneratorReturn,
    AsyncGeneratorThrow,
    PromiseSpecies,
    CaptureCapability,
    ErrorIsError,
    ErrorStackGet,
    ErrorStackSet,
}
unsafe impl bbp_rt::Pod for Builtin {}
impl bbp_rt::GooseDisplay for Builtin {
    fn write_goose(&self, out: &mut bbp_rt::ArenaVec<u8>) {
        let tag: &[u8] = match self {
            Builtin::MacroReaderFunction => b"Builtin.MacroReaderFunction",
            Builtin::Inc => b"Builtin.Inc",
            Builtin::Mapv => b"Builtin.Mapv",
            Builtin::Vec => b"Builtin.Vec",
            Builtin::Into => b"Builtin.Into",
            Builtin::Gensym => b"Builtin.Gensym",
            Builtin::SharedIncrement => b"Builtin.SharedIncrement",
            Builtin::SharedRead => b"Builtin.SharedRead",
            Builtin::External => b"Builtin.External",
            Builtin::Retired => b"Builtin.Retired",
            Builtin::VectorFromArray => b"Builtin.VectorFromArray",
            Builtin::ListFromArray => b"Builtin.ListFromArray",
            Builtin::MapFromArray => b"Builtin.MapFromArray",
            Builtin::SetFromArray => b"Builtin.SetFromArray",
            Builtin::FunctionPrototypeCall => b"Builtin.FunctionPrototypeCall",
            Builtin::FnRest => b"Builtin.FnRest",
            Builtin::Sequence => b"Builtin.Sequence",
            Builtin::MapSeq => b"Builtin.MapSeq",
            Builtin::List => b"Builtin.List",
            Builtin::Symbol => b"Builtin.Symbol",
            Builtin::IntrinsicRegExp => b"Builtin.IntrinsicRegExp",
            Builtin::FunctionPrototype => b"Builtin.FunctionPrototype",
            Builtin::Object => b"Builtin.Object",
            Builtin::Function => b"Builtin.Function",
            Builtin::Array => b"Builtin.Array",
            Builtin::Error => b"Builtin.Error",
            Builtin::EvalError => b"Builtin.EvalError",
            Builtin::RangeError => b"Builtin.RangeError",
            Builtin::ReferenceError => b"Builtin.ReferenceError",
            Builtin::SyntaxError => b"Builtin.SyntaxError",
            Builtin::TypeError => b"Builtin.TypeError",
            Builtin::URIError => b"Builtin.URIError",
            Builtin::InternalError => b"Builtin.InternalError",
            Builtin::ObjectGetPrototypeOf => b"Builtin.ObjectGetPrototypeOf",
            Builtin::ObjectIs => b"Builtin.ObjectIs",
            Builtin::ObjectHasOwn => b"Builtin.ObjectHasOwn",
            Builtin::ObjectPrototypeHasOwnProperty => b"Builtin.ObjectPrototypeHasOwnProperty",
            Builtin::ObjectPrototypeValueOf => b"Builtin.ObjectPrototypeValueOf",
            Builtin::ObjectPrototypeToString => b"Builtin.ObjectPrototypeToString",
            Builtin::ArrayIsArray => b"Builtin.ArrayIsArray",
            Builtin::ErrorPrototypeToString => b"Builtin.ErrorPrototypeToString",
            Builtin::SymbolFunction => b"Builtin.SymbolFunction",
            Builtin::ObjectGetOwnPropertyDescriptor => b"Builtin.ObjectGetOwnPropertyDescriptor",
            Builtin::NativeCoreBinding => b"Builtin.NativeCoreBinding",
            Builtin::ArrayPrototypeMap => b"Builtin.ArrayPrototypeMap",
            Builtin::ArrayPrototypeForEach => b"Builtin.ArrayPrototypeForEach",
            Builtin::Atom => b"Builtin.Atom",
            Builtin::Deref => b"Builtin.Deref",
            Builtin::Reset => b"Builtin.Reset",
            Builtin::Swap => b"Builtin.Swap",
            Builtin::CompareAndSet => b"Builtin.CompareAndSet",
            Builtin::SwapVals => b"Builtin.SwapVals",
            Builtin::ResetVals => b"Builtin.ResetVals",
            Builtin::Volatile => b"Builtin.Volatile",
            Builtin::Vreset => b"Builtin.Vreset",
            Builtin::AddWatch => b"Builtin.AddWatch",
            Builtin::RemoveWatch => b"Builtin.RemoveWatch",
            Builtin::SetValidator => b"Builtin.SetValidator",
            Builtin::Delay => b"Builtin.Delay",
            Builtin::Force => b"Builtin.Force",
            Builtin::Realized => b"Builtin.Realized",
            Builtin::IsDelay => b"Builtin.IsDelay",
            Builtin::NativeConstruct => b"Builtin.NativeConstruct",
            Builtin::GeneratorPrototypeNext => b"Builtin.GeneratorPrototypeNext",
            Builtin::GeneratorPrototypeReturn => b"Builtin.GeneratorPrototypeReturn",
            Builtin::GeneratorPrototypeThrow => b"Builtin.GeneratorPrototypeThrow",
            Builtin::IteratorPrototypeIterator => b"Builtin.IteratorPrototypeIterator",
            Builtin::Eval => b"Builtin.Eval",
            Builtin::Number => b"Builtin.Number",
            Builtin::String => b"Builtin.String",
            Builtin::Boolean => b"Builtin.Boolean",
            Builtin::NumberPrototypeValueOf => b"Builtin.NumberPrototypeValueOf",
            Builtin::NumberPrototypeToString => b"Builtin.NumberPrototypeToString",
            Builtin::StringPrototypeValueOf => b"Builtin.StringPrototypeValueOf",
            Builtin::StringPrototypeToString => b"Builtin.StringPrototypeToString",
            Builtin::BooleanPrototypeValueOf => b"Builtin.BooleanPrototypeValueOf",
            Builtin::BooleanPrototypeToString => b"Builtin.BooleanPrototypeToString",
            Builtin::FunctionPrototypeHasInstance => b"Builtin.FunctionPrototypeHasInstance",
            Builtin::ArrayPrototypePush => b"Builtin.ArrayPrototypePush",
            Builtin::ArrayPrototypeJoin => b"Builtin.ArrayPrototypeJoin",
            Builtin::ArrayPrototypeToString => b"Builtin.ArrayPrototypeToString",
            Builtin::ArrayPrototypeValues => b"Builtin.ArrayPrototypeValues",
            Builtin::ArrayPrototypeKeys => b"Builtin.ArrayPrototypeKeys",
            Builtin::ArrayPrototypeEntries => b"Builtin.ArrayPrototypeEntries",
            Builtin::ArrayIteratorPrototypeNext => b"Builtin.ArrayIteratorPrototypeNext",
            Builtin::StringPrototypeIterator => b"Builtin.StringPrototypeIterator",
            Builtin::StringIteratorPrototypeNext => b"Builtin.StringIteratorPrototypeNext",
            Builtin::Proxy => b"Builtin.Proxy",
            Builtin::FunctionPrototypeApply => b"Builtin.FunctionPrototypeApply",
            Builtin::ReflectApply => b"Builtin.ReflectApply",
            Builtin::ReflectConstruct => b"Builtin.ReflectConstruct",
            Builtin::FunctionPrototypeBind => b"Builtin.FunctionPrototypeBind",
            Builtin::FunctionPrototypeToString => b"Builtin.FunctionPrototypeToString",
            Builtin::ThrowTypeError => b"Builtin.ThrowTypeError",
            Builtin::NativeInterop => b"Builtin.NativeInterop",
            Builtin::DeclarationReceiver => b"Builtin.DeclarationReceiver",
            Builtin::ExInfo => b"Builtin.ExInfo",
            Builtin::ExData => b"Builtin.ExData",
            Builtin::ExMessage => b"Builtin.ExMessage",
            Builtin::ExCause => b"Builtin.ExCause",
            Builtin::GetIn => b"Builtin.GetIn",
            Builtin::ExceptionInfo => b"Builtin.ExceptionInfo",
            Builtin::IsInstance => b"Builtin.IsInstance",
            Builtin::Str => b"Builtin.Str",
            Builtin::PrStr => b"Builtin.PrStr",
            Builtin::Identical => b"Builtin.Identical",
            Builtin::ExceptionInfoPrototypeToString => b"Builtin.ExceptionInfoPrototypeToString",
            Builtin::Range => b"Builtin.Range",
            Builtin::ObjectDefineProperty => b"Builtin.ObjectDefineProperty",
            Builtin::ObjectDefineProperties => b"Builtin.ObjectDefineProperties",
            Builtin::ReflectDefineProperty => b"Builtin.ReflectDefineProperty",
            Builtin::ReflectGetOwnPropertyDescriptor => b"Builtin.ReflectGetOwnPropertyDescriptor",
            Builtin::ReflectDeleteProperty => b"Builtin.ReflectDeleteProperty",
            Builtin::ObjectPrototypeDefineGetter => b"Builtin.ObjectPrototypeDefineGetter",
            Builtin::ObjectPrototypeDefineSetter => b"Builtin.ObjectPrototypeDefineSetter",
            Builtin::ObjectPrototypeLookupGetter => b"Builtin.ObjectPrototypeLookupGetter",
            Builtin::ObjectPrototypeLookupSetter => b"Builtin.ObjectPrototypeLookupSetter",
            Builtin::ObjectPreventExtensions => b"Builtin.ObjectPreventExtensions",
            Builtin::ObjectIsExtensible => b"Builtin.ObjectIsExtensible",
            Builtin::ObjectSeal => b"Builtin.ObjectSeal",
            Builtin::ObjectIsSealed => b"Builtin.ObjectIsSealed",
            Builtin::ObjectFreeze => b"Builtin.ObjectFreeze",
            Builtin::ObjectIsFrozen => b"Builtin.ObjectIsFrozen",
            Builtin::ReflectIsExtensible => b"Builtin.ReflectIsExtensible",
            Builtin::ReflectPreventExtensions => b"Builtin.ReflectPreventExtensions",
            Builtin::ObjectCreate => b"Builtin.ObjectCreate",
            Builtin::ObjectSetPrototypeOf => b"Builtin.ObjectSetPrototypeOf",
            Builtin::ObjectPrototypeIsPrototypeOf => b"Builtin.ObjectPrototypeIsPrototypeOf",
            Builtin::ObjectPrototypeProtoGetter => b"Builtin.ObjectPrototypeProtoGetter",
            Builtin::ObjectPrototypeProtoSetter => b"Builtin.ObjectPrototypeProtoSetter",
            Builtin::ReflectGetPrototypeOf => b"Builtin.ReflectGetPrototypeOf",
            Builtin::ReflectSetPrototypeOf => b"Builtin.ReflectSetPrototypeOf",
            Builtin::ObjectKeys => b"Builtin.ObjectKeys",
            Builtin::ObjectValues => b"Builtin.ObjectValues",
            Builtin::ObjectEntries => b"Builtin.ObjectEntries",
            Builtin::ObjectGetOwnPropertyNames => b"Builtin.ObjectGetOwnPropertyNames",
            Builtin::ObjectGetOwnPropertySymbols => b"Builtin.ObjectGetOwnPropertySymbols",
            Builtin::ObjectGetOwnPropertyDescriptors => b"Builtin.ObjectGetOwnPropertyDescriptors",
            Builtin::ObjectAssign => b"Builtin.ObjectAssign",
            Builtin::ObjectFromEntries => b"Builtin.ObjectFromEntries",
            Builtin::ObjectGroupBy => b"Builtin.ObjectGroupBy",
            Builtin::ObjectPrototypePropertyIsEnumerable => b"Builtin.ObjectPrototypePropertyIsEnumerable",
            Builtin::ObjectPrototypeToLocaleString => b"Builtin.ObjectPrototypeToLocaleString",
            Builtin::ReflectOwnKeys => b"Builtin.ReflectOwnKeys",
            Builtin::ReflectHas => b"Builtin.ReflectHas",
            Builtin::SymbolFor => b"Builtin.SymbolFor",
            Builtin::SymbolKeyFor => b"Builtin.SymbolKeyFor",
            Builtin::SymbolPrototypeToString => b"Builtin.SymbolPrototypeToString",
            Builtin::SymbolPrototypeValueOf => b"Builtin.SymbolPrototypeValueOf",
            Builtin::SymbolPrototypeDescription => b"Builtin.SymbolPrototypeDescription",
            Builtin::SymbolPrototypeToPrimitive => b"Builtin.SymbolPrototypeToPrimitive",
            Builtin::ReflectGet => b"Builtin.ReflectGet",
            Builtin::ReflectSet => b"Builtin.ReflectSet",
            Builtin::ProxyRevocable => b"Builtin.ProxyRevocable",
            Builtin::ProxyRevoke => b"Builtin.ProxyRevoke",
            Builtin::IsNaN => b"Builtin.IsNaN",
            Builtin::IsFinite => b"Builtin.IsFinite",
            Builtin::ParseInt => b"Builtin.ParseInt",
            Builtin::ParseFloat => b"Builtin.ParseFloat",
            Builtin::NumberIsNaN => b"Builtin.NumberIsNaN",
            Builtin::NumberIsFinite => b"Builtin.NumberIsFinite",
            Builtin::NumberIsInteger => b"Builtin.NumberIsInteger",
            Builtin::NumberIsSafeInteger => b"Builtin.NumberIsSafeInteger",
            Builtin::MathMin => b"Builtin.MathMin",
            Builtin::MathMax => b"Builtin.MathMax",
            Builtin::MathAbs => b"Builtin.MathAbs",
            Builtin::MathFloor => b"Builtin.MathFloor",
            Builtin::MathCeil => b"Builtin.MathCeil",
            Builtin::MathRound => b"Builtin.MathRound",
            Builtin::MathSqrt => b"Builtin.MathSqrt",
            Builtin::MathAcos => b"Builtin.MathAcos",
            Builtin::MathAsin => b"Builtin.MathAsin",
            Builtin::MathAtan => b"Builtin.MathAtan",
            Builtin::MathAtan2 => b"Builtin.MathAtan2",
            Builtin::MathCos => b"Builtin.MathCos",
            Builtin::MathExp => b"Builtin.MathExp",
            Builtin::MathLog => b"Builtin.MathLog",
            Builtin::MathPow => b"Builtin.MathPow",
            Builtin::MathSin => b"Builtin.MathSin",
            Builtin::MathTan => b"Builtin.MathTan",
            Builtin::MathTrunc => b"Builtin.MathTrunc",
            Builtin::MathSign => b"Builtin.MathSign",
            Builtin::MathCosh => b"Builtin.MathCosh",
            Builtin::MathSinh => b"Builtin.MathSinh",
            Builtin::MathTanh => b"Builtin.MathTanh",
            Builtin::MathAcosh => b"Builtin.MathAcosh",
            Builtin::MathAsinh => b"Builtin.MathAsinh",
            Builtin::MathAtanh => b"Builtin.MathAtanh",
            Builtin::MathExpm1 => b"Builtin.MathExpm1",
            Builtin::MathLog1p => b"Builtin.MathLog1p",
            Builtin::MathLog2 => b"Builtin.MathLog2",
            Builtin::MathLog10 => b"Builtin.MathLog10",
            Builtin::MathCbrt => b"Builtin.MathCbrt",
            Builtin::MathHypot => b"Builtin.MathHypot",
            Builtin::MathRandom => b"Builtin.MathRandom",
            Builtin::MathF16round => b"Builtin.MathF16round",
            Builtin::MathFround => b"Builtin.MathFround",
            Builtin::MathImul => b"Builtin.MathImul",
            Builtin::MathClz32 => b"Builtin.MathClz32",
            Builtin::MathSumPrecise => b"Builtin.MathSumPrecise",
            Builtin::NativeType => b"Builtin.NativeType",
            Builtin::ProductTarget => b"Builtin.ProductTarget",
            Builtin::RegExp => b"Builtin.RegExp",
            Builtin::RegExpPrototypeFlags => b"Builtin.RegExpPrototypeFlags",
            Builtin::RegExpPrototypeSource => b"Builtin.RegExpPrototypeSource",
            Builtin::RegExpPrototypeGlobal => b"Builtin.RegExpPrototypeGlobal",
            Builtin::RegExpPrototypeIgnoreCase => b"Builtin.RegExpPrototypeIgnoreCase",
            Builtin::RegExpPrototypeMultiline => b"Builtin.RegExpPrototypeMultiline",
            Builtin::RegExpPrototypeDotAll => b"Builtin.RegExpPrototypeDotAll",
            Builtin::RegExpPrototypeUnicode => b"Builtin.RegExpPrototypeUnicode",
            Builtin::RegExpPrototypeUnicodeSets => b"Builtin.RegExpPrototypeUnicodeSets",
            Builtin::RegExpPrototypeSticky => b"Builtin.RegExpPrototypeSticky",
            Builtin::RegExpPrototypeHasIndices => b"Builtin.RegExpPrototypeHasIndices",
            Builtin::RegExpPrototypeToString => b"Builtin.RegExpPrototypeToString",
            Builtin::RegExpSpecies => b"Builtin.RegExpSpecies",
            Builtin::RegExpPrototypeMatch => b"Builtin.RegExpPrototypeMatch",
            Builtin::RegExpPrototypeExec => b"Builtin.RegExpPrototypeExec",
            Builtin::RegExpPrototypeTest => b"Builtin.RegExpPrototypeTest",
            Builtin::StringPrototypeReplace => b"Builtin.StringPrototypeReplace",
            Builtin::StringPrototypeReplaceAll => b"Builtin.StringPrototypeReplaceAll",
            Builtin::RegExpPrototypeReplace => b"Builtin.RegExpPrototypeReplace",
            Builtin::Map => b"Builtin.Map",
            Builtin::MapPrototypeSet => b"Builtin.MapPrototypeSet",
            Builtin::MapPrototypeGet => b"Builtin.MapPrototypeGet",
            Builtin::MapPrototypeHas => b"Builtin.MapPrototypeHas",
            Builtin::MapPrototypeDelete => b"Builtin.MapPrototypeDelete",
            Builtin::MapPrototypeClear => b"Builtin.MapPrototypeClear",
            Builtin::MapPrototypeSize => b"Builtin.MapPrototypeSize",
            Builtin::MapSpecies => b"Builtin.MapSpecies",
            Builtin::Set => b"Builtin.Set",
            Builtin::SetPrototypeAdd => b"Builtin.SetPrototypeAdd",
            Builtin::SetPrototypeHas => b"Builtin.SetPrototypeHas",
            Builtin::SetPrototypeDelete => b"Builtin.SetPrototypeDelete",
            Builtin::SetPrototypeClear => b"Builtin.SetPrototypeClear",
            Builtin::SetPrototypeSize => b"Builtin.SetPrototypeSize",
            Builtin::SetSpecies => b"Builtin.SetSpecies",
            Builtin::ArraySpecies => b"Builtin.ArraySpecies",
            Builtin::ArrayPrototypeFilter => b"Builtin.ArrayPrototypeFilter",
            Builtin::ArrayPrototypeReduce => b"Builtin.ArrayPrototypeReduce",
            Builtin::ArrayPrototypeReduceRight => b"Builtin.ArrayPrototypeReduceRight",
            Builtin::ArrayPrototypeSome => b"Builtin.ArrayPrototypeSome",
            Builtin::ArrayPrototypeEvery => b"Builtin.ArrayPrototypeEvery",
            Builtin::ArrayPrototypeFlatMap => b"Builtin.ArrayPrototypeFlatMap",
            Builtin::ArrayPrototypeFind => b"Builtin.ArrayPrototypeFind",
            Builtin::ArrayPrototypeFindIndex => b"Builtin.ArrayPrototypeFindIndex",
            Builtin::ArrayPrototypeFindLast => b"Builtin.ArrayPrototypeFindLast",
            Builtin::ArrayPrototypeFindLastIndex => b"Builtin.ArrayPrototypeFindLastIndex",
            Builtin::ArrayPrototypeIndexOf => b"Builtin.ArrayPrototypeIndexOf",
            Builtin::ArrayPrototypeLastIndexOf => b"Builtin.ArrayPrototypeLastIndexOf",
            Builtin::ArrayPrototypeIncludes => b"Builtin.ArrayPrototypeIncludes",
            Builtin::ArrayPrototypeAt => b"Builtin.ArrayPrototypeAt",
            Builtin::ArrayPrototypePop => b"Builtin.ArrayPrototypePop",
            Builtin::ArrayPrototypeShift => b"Builtin.ArrayPrototypeShift",
            Builtin::ArrayPrototypeUnshift => b"Builtin.ArrayPrototypeUnshift",
            Builtin::ArrayPrototypeSplice => b"Builtin.ArrayPrototypeSplice",
            Builtin::ArrayPrototypeReverse => b"Builtin.ArrayPrototypeReverse",
            Builtin::ArrayPrototypeFill => b"Builtin.ArrayPrototypeFill",
            Builtin::ArrayPrototypeCopyWithin => b"Builtin.ArrayPrototypeCopyWithin",
            Builtin::ArrayPrototypeToSpliced => b"Builtin.ArrayPrototypeToSpliced",
            Builtin::ArrayPrototypeSort => b"Builtin.ArrayPrototypeSort",
            Builtin::ArrayPrototypeToSorted => b"Builtin.ArrayPrototypeToSorted",
            Builtin::ArrayPrototypeSlice => b"Builtin.ArrayPrototypeSlice",
            Builtin::ArrayPrototypeConcat => b"Builtin.ArrayPrototypeConcat",
            Builtin::ArrayPrototypeFlat => b"Builtin.ArrayPrototypeFlat",
            Builtin::ArrayPrototypeToReversed => b"Builtin.ArrayPrototypeToReversed",
            Builtin::ArrayPrototypeWith => b"Builtin.ArrayPrototypeWith",
            Builtin::ArrayOf => b"Builtin.ArrayOf",
            Builtin::ArrayFrom => b"Builtin.ArrayFrom",
            Builtin::StringFromCharCode => b"Builtin.StringFromCharCode",
            Builtin::StringFromCodePoint => b"Builtin.StringFromCodePoint",
            Builtin::StringRaw => b"Builtin.StringRaw",
            Builtin::StringPrototypeCharAt => b"Builtin.StringPrototypeCharAt",
            Builtin::StringPrototypeCharCodeAt => b"Builtin.StringPrototypeCharCodeAt",
            Builtin::StringPrototypeCodePointAt => b"Builtin.StringPrototypeCodePointAt",
            Builtin::StringPrototypeAt => b"Builtin.StringPrototypeAt",
            Builtin::StringPrototypeIndexOf => b"Builtin.StringPrototypeIndexOf",
            Builtin::StringPrototypeLastIndexOf => b"Builtin.StringPrototypeLastIndexOf",
            Builtin::StringPrototypeIncludes => b"Builtin.StringPrototypeIncludes",
            Builtin::StringPrototypeStartsWith => b"Builtin.StringPrototypeStartsWith",
            Builtin::StringPrototypeEndsWith => b"Builtin.StringPrototypeEndsWith",
            Builtin::StringPrototypeIsWellFormed => b"Builtin.StringPrototypeIsWellFormed",
            Builtin::StringPrototypeToWellFormed => b"Builtin.StringPrototypeToWellFormed",
            Builtin::MapPrototypeKeys => b"Builtin.MapPrototypeKeys",
            Builtin::MapPrototypeValues => b"Builtin.MapPrototypeValues",
            Builtin::MapPrototypeEntries => b"Builtin.MapPrototypeEntries",
            Builtin::MapPrototypeForEach => b"Builtin.MapPrototypeForEach",
            Builtin::MapIteratorPrototypeNext => b"Builtin.MapIteratorPrototypeNext",
            Builtin::SetPrototypeValues => b"Builtin.SetPrototypeValues",
            Builtin::SetPrototypeEntries => b"Builtin.SetPrototypeEntries",
            Builtin::SetPrototypeForEach => b"Builtin.SetPrototypeForEach",
            Builtin::SetIteratorPrototypeNext => b"Builtin.SetIteratorPrototypeNext",
            Builtin::NumberPrototypeToFixed => b"Builtin.NumberPrototypeToFixed",
            Builtin::NumberPrototypeToExponential => b"Builtin.NumberPrototypeToExponential",
            Builtin::NumberPrototypeToPrecision => b"Builtin.NumberPrototypeToPrecision",
            Builtin::StringPrototypeSubstring => b"Builtin.StringPrototypeSubstring",
            Builtin::StringPrototypeSubstr => b"Builtin.StringPrototypeSubstr",
            Builtin::StringPrototypeSlice => b"Builtin.StringPrototypeSlice",
            Builtin::StringPrototypeConcat => b"Builtin.StringPrototypeConcat",
            Builtin::StringPrototypePadStart => b"Builtin.StringPrototypePadStart",
            Builtin::StringPrototypePadEnd => b"Builtin.StringPrototypePadEnd",
            Builtin::StringPrototypeRepeat => b"Builtin.StringPrototypeRepeat",
            Builtin::StringPrototypeTrim => b"Builtin.StringPrototypeTrim",
            Builtin::StringPrototypeTrimStart => b"Builtin.StringPrototypeTrimStart",
            Builtin::StringPrototypeTrimEnd => b"Builtin.StringPrototypeTrimEnd",
            Builtin::StringPrototypeSplit => b"Builtin.StringPrototypeSplit",
            Builtin::StringPrototypeAnchor => b"Builtin.StringPrototypeAnchor",
            Builtin::StringPrototypeBig => b"Builtin.StringPrototypeBig",
            Builtin::StringPrototypeBlink => b"Builtin.StringPrototypeBlink",
            Builtin::StringPrototypeBold => b"Builtin.StringPrototypeBold",
            Builtin::StringPrototypeFixed => b"Builtin.StringPrototypeFixed",
            Builtin::StringPrototypeFontcolor => b"Builtin.StringPrototypeFontcolor",
            Builtin::StringPrototypeFontsize => b"Builtin.StringPrototypeFontsize",
            Builtin::StringPrototypeItalics => b"Builtin.StringPrototypeItalics",
            Builtin::StringPrototypeLink => b"Builtin.StringPrototypeLink",
            Builtin::StringPrototypeSmall => b"Builtin.StringPrototypeSmall",
            Builtin::StringPrototypeStrike => b"Builtin.StringPrototypeStrike",
            Builtin::StringPrototypeSub => b"Builtin.StringPrototypeSub",
            Builtin::StringPrototypeSup => b"Builtin.StringPrototypeSup",
            Builtin::StringPrototypeToUpperCase => b"Builtin.StringPrototypeToUpperCase",
            Builtin::StringPrototypeToLowerCase => b"Builtin.StringPrototypeToLowerCase",
            Builtin::StringPrototypeToLocaleUpperCase => b"Builtin.StringPrototypeToLocaleUpperCase",
            Builtin::StringPrototypeToLocaleLowerCase => b"Builtin.StringPrototypeToLocaleLowerCase",
            Builtin::StringPrototypeNormalize => b"Builtin.StringPrototypeNormalize",
            Builtin::WeakMap => b"Builtin.WeakMap",
            Builtin::WeakMapPrototypeSet => b"Builtin.WeakMapPrototypeSet",
            Builtin::WeakMapPrototypeGet => b"Builtin.WeakMapPrototypeGet",
            Builtin::WeakMapPrototypeHas => b"Builtin.WeakMapPrototypeHas",
            Builtin::WeakMapPrototypeDelete => b"Builtin.WeakMapPrototypeDelete",
            Builtin::WeakSet => b"Builtin.WeakSet",
            Builtin::WeakSetPrototypeAdd => b"Builtin.WeakSetPrototypeAdd",
            Builtin::WeakSetPrototypeHas => b"Builtin.WeakSetPrototypeHas",
            Builtin::WeakSetPrototypeDelete => b"Builtin.WeakSetPrototypeDelete",
            Builtin::StringPrototypeMatch => b"Builtin.StringPrototypeMatch",
            Builtin::StringPrototypeMatchAll => b"Builtin.StringPrototypeMatchAll",
            Builtin::StringPrototypeSearch => b"Builtin.StringPrototypeSearch",
            Builtin::RegExpPrototypeMatchAll => b"Builtin.RegExpPrototypeMatchAll",
            Builtin::RegExpPrototypeSearch => b"Builtin.RegExpPrototypeSearch",
            Builtin::RegExpPrototypeSplit => b"Builtin.RegExpPrototypeSplit",
            Builtin::RegExpStringIteratorPrototypeNext => b"Builtin.RegExpStringIteratorPrototypeNext",
            Builtin::Date => b"Builtin.Date",
            Builtin::DateNow => b"Builtin.DateNow",
            Builtin::DateUTC => b"Builtin.DateUTC",
            Builtin::DatePrototypeValueOf => b"Builtin.DatePrototypeValueOf",
            Builtin::DatePrototypeToPrimitive => b"Builtin.DatePrototypeToPrimitive",
            Builtin::DatePrototypeToISOString => b"Builtin.DatePrototypeToISOString",
            Builtin::DatePrototypeGetTimezoneOffset => b"Builtin.DatePrototypeGetTimezoneOffset",
            Builtin::DatePrototypeGetTime => b"Builtin.DatePrototypeGetTime",
            Builtin::DatePrototypeGetYear => b"Builtin.DatePrototypeGetYear",
            Builtin::DatePrototypeGetFullYear => b"Builtin.DatePrototypeGetFullYear",
            Builtin::DatePrototypeGetUTCFullYear => b"Builtin.DatePrototypeGetUTCFullYear",
            Builtin::DatePrototypeGetMonth => b"Builtin.DatePrototypeGetMonth",
            Builtin::DatePrototypeGetUTCMonth => b"Builtin.DatePrototypeGetUTCMonth",
            Builtin::DatePrototypeGetDate => b"Builtin.DatePrototypeGetDate",
            Builtin::DatePrototypeGetUTCDate => b"Builtin.DatePrototypeGetUTCDate",
            Builtin::DatePrototypeGetHours => b"Builtin.DatePrototypeGetHours",
            Builtin::DatePrototypeGetUTCHours => b"Builtin.DatePrototypeGetUTCHours",
            Builtin::DatePrototypeGetMinutes => b"Builtin.DatePrototypeGetMinutes",
            Builtin::DatePrototypeGetUTCMinutes => b"Builtin.DatePrototypeGetUTCMinutes",
            Builtin::DatePrototypeGetSeconds => b"Builtin.DatePrototypeGetSeconds",
            Builtin::DatePrototypeGetUTCSeconds => b"Builtin.DatePrototypeGetUTCSeconds",
            Builtin::DatePrototypeGetMilliseconds => b"Builtin.DatePrototypeGetMilliseconds",
            Builtin::DatePrototypeGetUTCMilliseconds => b"Builtin.DatePrototypeGetUTCMilliseconds",
            Builtin::DatePrototypeGetDay => b"Builtin.DatePrototypeGetDay",
            Builtin::DatePrototypeGetUTCDay => b"Builtin.DatePrototypeGetUTCDay",
            Builtin::DatePrototypeSetTime => b"Builtin.DatePrototypeSetTime",
            Builtin::DatePrototypeSetMilliseconds => b"Builtin.DatePrototypeSetMilliseconds",
            Builtin::DatePrototypeSetUTCMilliseconds => b"Builtin.DatePrototypeSetUTCMilliseconds",
            Builtin::DatePrototypeSetSeconds => b"Builtin.DatePrototypeSetSeconds",
            Builtin::DatePrototypeSetUTCSeconds => b"Builtin.DatePrototypeSetUTCSeconds",
            Builtin::DatePrototypeSetMinutes => b"Builtin.DatePrototypeSetMinutes",
            Builtin::DatePrototypeSetUTCMinutes => b"Builtin.DatePrototypeSetUTCMinutes",
            Builtin::DatePrototypeSetHours => b"Builtin.DatePrototypeSetHours",
            Builtin::DatePrototypeSetUTCHours => b"Builtin.DatePrototypeSetUTCHours",
            Builtin::DatePrototypeSetDate => b"Builtin.DatePrototypeSetDate",
            Builtin::DatePrototypeSetUTCDate => b"Builtin.DatePrototypeSetUTCDate",
            Builtin::DatePrototypeSetMonth => b"Builtin.DatePrototypeSetMonth",
            Builtin::DatePrototypeSetUTCMonth => b"Builtin.DatePrototypeSetUTCMonth",
            Builtin::DatePrototypeSetYear => b"Builtin.DatePrototypeSetYear",
            Builtin::DatePrototypeSetFullYear => b"Builtin.DatePrototypeSetFullYear",
            Builtin::DatePrototypeSetUTCFullYear => b"Builtin.DatePrototypeSetUTCFullYear",
            Builtin::DatePrototypeToJSON => b"Builtin.DatePrototypeToJSON",
            Builtin::JsonParse => b"Builtin.JsonParse",
            Builtin::JsonStringify => b"Builtin.JsonStringify",
            Builtin::Promise => b"Builtin.Promise",
            Builtin::PromiseResolve => b"Builtin.PromiseResolve",
            Builtin::PromiseReject => b"Builtin.PromiseReject",
            Builtin::PromiseThen => b"Builtin.PromiseThen",
            Builtin::PromiseCatch => b"Builtin.PromiseCatch",
            Builtin::PromiseFinally => b"Builtin.PromiseFinally",
            Builtin::ResolveCapability => b"Builtin.ResolveCapability",
            Builtin::RejectCapability => b"Builtin.RejectCapability",
            Builtin::PromiseAll => b"Builtin.PromiseAll",
            Builtin::PromiseAllSettled => b"Builtin.PromiseAllSettled",
            Builtin::PromiseRace => b"Builtin.PromiseRace",
            Builtin::PromiseAny => b"Builtin.PromiseAny",
            Builtin::PromiseWithResolvers => b"Builtin.PromiseWithResolvers",
            Builtin::PromiseTry => b"Builtin.PromiseTry",
            Builtin::BigIntFunction => b"Builtin.BigIntFunction",
            Builtin::BigIntAsIntN => b"Builtin.BigIntAsIntN",
            Builtin::BigIntAsUintN => b"Builtin.BigIntAsUintN",
            Builtin::BigIntValueOf => b"Builtin.BigIntValueOf",
            Builtin::BigIntToString => b"Builtin.BigIntToString",
            Builtin::BigIntToLocaleString => b"Builtin.BigIntToLocaleString",
            Builtin::ArrayBuffer => b"Builtin.ArrayBuffer",
            Builtin::DataView => b"Builtin.DataView",
            Builtin::Int8Array => b"Builtin.Int8Array",
            Builtin::Uint8Array => b"Builtin.Uint8Array",
            Builtin::Uint8ClampedArray => b"Builtin.Uint8ClampedArray",
            Builtin::Int16Array => b"Builtin.Int16Array",
            Builtin::Uint16Array => b"Builtin.Uint16Array",
            Builtin::Int32Array => b"Builtin.Int32Array",
            Builtin::Uint32Array => b"Builtin.Uint32Array",
            Builtin::Float32Array => b"Builtin.Float32Array",
            Builtin::Float64Array => b"Builtin.Float64Array",
            Builtin::BigInt64Array => b"Builtin.BigInt64Array",
            Builtin::BigUint64Array => b"Builtin.BigUint64Array",
            Builtin::BufferIsView => b"Builtin.BufferIsView",
            Builtin::BufferSlice => b"Builtin.BufferSlice",
            Builtin::BufferByteLength => b"Builtin.BufferByteLength",
            Builtin::DataBuffer => b"Builtin.DataBuffer",
            Builtin::DataByteLength => b"Builtin.DataByteLength",
            Builtin::DataByteOffset => b"Builtin.DataByteOffset",
            Builtin::TypedBuffer => b"Builtin.TypedBuffer",
            Builtin::TypedByteLength => b"Builtin.TypedByteLength",
            Builtin::TypedByteOffset => b"Builtin.TypedByteOffset",
            Builtin::TypedLength => b"Builtin.TypedLength",
            Builtin::TypedSet => b"Builtin.TypedSet",
            Builtin::TypedSlice => b"Builtin.TypedSlice",
            Builtin::TypedSubarray => b"Builtin.TypedSubarray",
            Builtin::DataGetInt8 => b"Builtin.DataGetInt8",
            Builtin::DataSetInt8 => b"Builtin.DataSetInt8",
            Builtin::DataGetUint8 => b"Builtin.DataGetUint8",
            Builtin::DataSetUint8 => b"Builtin.DataSetUint8",
            Builtin::DataGetInt16 => b"Builtin.DataGetInt16",
            Builtin::DataSetInt16 => b"Builtin.DataSetInt16",
            Builtin::DataGetUint16 => b"Builtin.DataGetUint16",
            Builtin::DataSetUint16 => b"Builtin.DataSetUint16",
            Builtin::DataGetInt32 => b"Builtin.DataGetInt32",
            Builtin::DataSetInt32 => b"Builtin.DataSetInt32",
            Builtin::DataGetUint32 => b"Builtin.DataGetUint32",
            Builtin::DataSetUint32 => b"Builtin.DataSetUint32",
            Builtin::DataGetFloat32 => b"Builtin.DataGetFloat32",
            Builtin::DataSetFloat32 => b"Builtin.DataSetFloat32",
            Builtin::DataGetFloat64 => b"Builtin.DataGetFloat64",
            Builtin::DataSetFloat64 => b"Builtin.DataSetFloat64",
            Builtin::DataGetBigInt64 => b"Builtin.DataGetBigInt64",
            Builtin::DataSetBigInt64 => b"Builtin.DataSetBigInt64",
            Builtin::DataGetBigUint64 => b"Builtin.DataGetBigUint64",
            Builtin::DataSetBigUint64 => b"Builtin.DataSetBigUint64",
            Builtin::EncodeURI => b"Builtin.EncodeURI",
            Builtin::EncodeURIComponent => b"Builtin.EncodeURIComponent",
            Builtin::DecodeURI => b"Builtin.DecodeURI",
            Builtin::DecodeURIComponent => b"Builtin.DecodeURIComponent",
            Builtin::Escape => b"Builtin.Escape",
            Builtin::Unescape => b"Builtin.Unescape",
            Builtin::RegExpEscape => b"Builtin.RegExpEscape",
            Builtin::DateParse => b"Builtin.DateParse",
            Builtin::DatePrototypeToString => b"Builtin.DatePrototypeToString",
            Builtin::DatePrototypeToDateString => b"Builtin.DatePrototypeToDateString",
            Builtin::DatePrototypeToTimeString => b"Builtin.DatePrototypeToTimeString",
            Builtin::DatePrototypeToUTCString => b"Builtin.DatePrototypeToUTCString",
            Builtin::AsyncIteratorIdentity => b"Builtin.AsyncIteratorIdentity",
            Builtin::AsyncGeneratorNext => b"Builtin.AsyncGeneratorNext",
            Builtin::AsyncGeneratorReturn => b"Builtin.AsyncGeneratorReturn",
            Builtin::AsyncGeneratorThrow => b"Builtin.AsyncGeneratorThrow",
            Builtin::PromiseSpecies => b"Builtin.PromiseSpecies",
            Builtin::CaptureCapability => b"Builtin.CaptureCapability",
            Builtin::ErrorIsError => b"Builtin.ErrorIsError",
            Builtin::ErrorStackGet => b"Builtin.ErrorStackGet",
            Builtin::ErrorStackSet => b"Builtin.ErrorStackSet",
        };
        out.append_slice(tag);
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct BuiltinInfo {
    pub which: Builtin,
    pub name: bbp_rt::InlineVec<u8, 32>,
    pub length: u8,
    pub plan: u8,
}
impl Default for BuiltinInfo {
    fn default() -> Self {
        Self {
            which: Builtin::MacroReaderFunction,
            name: bbp_rt::InlineVec::new(),
            length: 0u8,
            plan: 0u8,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Name {
    pub text: bbp_rt::InlineVec<u8, 24>,
}
impl Default for Name {
    fn default() -> Self {
        Self {
            text: bbp_rt::InlineVec::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct NumberConstant {
    pub name: Name,
    pub value: f64,
}
impl Default for NumberConstant {
    fn default() -> Self {
        Self {
            name: Name::default(),
            value: 0.0f64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Method {
    pub which: Builtin,
    pub holder: i64,
}
unsafe impl bbp_rt::Pod for Method {}
impl Default for Method {
    fn default() -> Self {
        Self {
            which: Builtin::MacroReaderFunction,
            holder: 0i64,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct PendingName {
    pub holder: i64,
    pub key: bbp_rt::InlineVec<u8, 32>,
    pub symbol: i64,
}
impl Default for PendingName {
    fn default() -> Self {
        Self {
            holder: 0i64,
            key: bbp_rt::InlineVec::new(),
            symbol: (((-(1i64))) as i64),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Leaf {
    pub core: bool,
    pub key: bbp_rt::InlineVec<u8, 24>,
    pub which: Builtin,
}
impl Default for Leaf {
    fn default() -> Self {
        Self {
            core: false,
            key: bbp_rt::InlineVec::new(),
            which: Builtin::MacroReaderFunction,
        }
    }
}

pub const BUILTINS: [BuiltinInfo; 470] = [
    BuiltinInfo { which: Builtin::MacroReaderFunction, name: bbp_rt::InlineVec::from_copy_slice(b"macroReaderFunction"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Inc, name: bbp_rt::InlineVec::from_copy_slice(b"inc"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Mapv, name: bbp_rt::InlineVec::from_copy_slice(b"mapv"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Vec, name: bbp_rt::InlineVec::from_copy_slice(b"vec"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Into, name: bbp_rt::InlineVec::from_copy_slice(b"into"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Gensym, name: bbp_rt::InlineVec::from_copy_slice(b"gensym"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SharedIncrement, name: bbp_rt::InlineVec::from_copy_slice(b"sharedIncrement"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SharedRead, name: bbp_rt::InlineVec::from_copy_slice(b"sharedRead"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::External, name: bbp_rt::InlineVec::from_copy_slice(b"external"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Retired, name: bbp_rt::InlineVec::from_copy_slice(b""), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::VectorFromArray, name: bbp_rt::InlineVec::from_copy_slice(b"vectorFromArray"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ListFromArray, name: bbp_rt::InlineVec::from_copy_slice(b"listFromArray"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapFromArray, name: bbp_rt::InlineVec::from_copy_slice(b"mapFromArray"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetFromArray, name: bbp_rt::InlineVec::from_copy_slice(b"setFromArray"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::FunctionPrototypeCall, name: bbp_rt::InlineVec::from_copy_slice(b"call"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::FnRest, name: bbp_rt::InlineVec::from_copy_slice(b"fnRest"), length: 2u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::Sequence, name: bbp_rt::InlineVec::from_copy_slice(b"sequence"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapSeq, name: bbp_rt::InlineVec::from_copy_slice(b"mapSeq"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::List, name: bbp_rt::InlineVec::from_copy_slice(b"list"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Symbol, name: bbp_rt::InlineVec::from_copy_slice(b"symbol"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::IntrinsicRegExp, name: bbp_rt::InlineVec::from_copy_slice(b"intrinsicRegExp"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::FunctionPrototype, name: bbp_rt::InlineVec::from_copy_slice(b""), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Object, name: bbp_rt::InlineVec::from_copy_slice(b"Object"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Function, name: bbp_rt::InlineVec::from_copy_slice(b"Function"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Array, name: bbp_rt::InlineVec::from_copy_slice(b"Array"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Error, name: bbp_rt::InlineVec::from_copy_slice(b"Error"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::EvalError, name: bbp_rt::InlineVec::from_copy_slice(b"EvalError"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RangeError, name: bbp_rt::InlineVec::from_copy_slice(b"RangeError"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReferenceError, name: bbp_rt::InlineVec::from_copy_slice(b"ReferenceError"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SyntaxError, name: bbp_rt::InlineVec::from_copy_slice(b"SyntaxError"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::TypeError, name: bbp_rt::InlineVec::from_copy_slice(b"TypeError"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::URIError, name: bbp_rt::InlineVec::from_copy_slice(b"URIError"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::InternalError, name: bbp_rt::InlineVec::from_copy_slice(b"InternalError"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectGetPrototypeOf, name: bbp_rt::InlineVec::from_copy_slice(b"getPrototypeOf"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectIs, name: bbp_rt::InlineVec::from_copy_slice(b"is"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectHasOwn, name: bbp_rt::InlineVec::from_copy_slice(b"hasOwn"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypeHasOwnProperty, name: bbp_rt::InlineVec::from_copy_slice(b"hasOwnProperty"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypeValueOf, name: bbp_rt::InlineVec::from_copy_slice(b"valueOf"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayIsArray, name: bbp_rt::InlineVec::from_copy_slice(b"isArray"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ErrorPrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SymbolFunction, name: bbp_rt::InlineVec::from_copy_slice(b"Symbol"), length: 0u8, plan: 3u8, }, BuiltinInfo { which: Builtin::ObjectGetOwnPropertyDescriptor, name: bbp_rt::InlineVec::from_copy_slice(b"getOwnPropertyDescriptor"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::NativeCoreBinding, name: bbp_rt::InlineVec::from_copy_slice(b"nativeCoreBinding"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeMap, name: bbp_rt::InlineVec::from_copy_slice(b"map"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeForEach, name: bbp_rt::InlineVec::from_copy_slice(b"forEach"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Atom, name: bbp_rt::InlineVec::from_copy_slice(b"atom"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Deref, name: bbp_rt::InlineVec::from_copy_slice(b"deref"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::Reset, name: bbp_rt::InlineVec::from_copy_slice(b"reset"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Swap, name: bbp_rt::InlineVec::from_copy_slice(b"swap"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::CompareAndSet, name: bbp_rt::InlineVec::from_copy_slice(b"compareAndSet"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SwapVals, name: bbp_rt::InlineVec::from_copy_slice(b"swapVals"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ResetVals, name: bbp_rt::InlineVec::from_copy_slice(b"resetVals"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Volatile, name: bbp_rt::InlineVec::from_copy_slice(b"volatile"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Vreset, name: bbp_rt::InlineVec::from_copy_slice(b"vreset"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::AddWatch, name: bbp_rt::InlineVec::from_copy_slice(b"addWatch"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RemoveWatch, name: bbp_rt::InlineVec::from_copy_slice(b"removeWatch"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetValidator, name: bbp_rt::InlineVec::from_copy_slice(b"setValidator"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Delay, name: bbp_rt::InlineVec::from_copy_slice(b"Delay"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Force, name: bbp_rt::InlineVec::from_copy_slice(b"force"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Realized, name: bbp_rt::InlineVec::from_copy_slice(b"realized"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::IsDelay, name: bbp_rt::InlineVec::from_copy_slice(b"isDelay"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::NativeConstruct, name: bbp_rt::InlineVec::from_copy_slice(b"nativeConstruct"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::GeneratorPrototypeNext, name: bbp_rt::InlineVec::from_copy_slice(b"next"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::GeneratorPrototypeReturn, name: bbp_rt::InlineVec::from_copy_slice(b"return"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::GeneratorPrototypeThrow, name: bbp_rt::InlineVec::from_copy_slice(b"throw"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::IteratorPrototypeIterator, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.iterator]"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Eval, name: bbp_rt::InlineVec::from_copy_slice(b"eval"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Number, name: bbp_rt::InlineVec::from_copy_slice(b"Number"), length: 1u8, plan: 1u8, }, BuiltinInfo { which: Builtin::String, name: bbp_rt::InlineVec::from_copy_slice(b"String"), length: 1u8, plan: 2u8, }, BuiltinInfo { which: Builtin::Boolean, name: bbp_rt::InlineVec::from_copy_slice(b"Boolean"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::NumberPrototypeValueOf, name: bbp_rt::InlineVec::from_copy_slice(b"valueOf"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::NumberPrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 1u8, plan: 7u8, }, BuiltinInfo { which: Builtin::StringPrototypeValueOf, name: bbp_rt::InlineVec::from_copy_slice(b"valueOf"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringPrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::BooleanPrototypeValueOf, name: bbp_rt::InlineVec::from_copy_slice(b"valueOf"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::BooleanPrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::FunctionPrototypeHasInstance, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.hasInstance]"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypePush, name: bbp_rt::InlineVec::from_copy_slice(b"push"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeJoin, name: bbp_rt::InlineVec::from_copy_slice(b"join"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::ArrayPrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeValues, name: bbp_rt::InlineVec::from_copy_slice(b"values"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeKeys, name: bbp_rt::InlineVec::from_copy_slice(b"keys"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeEntries, name: bbp_rt::InlineVec::from_copy_slice(b"entries"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayIteratorPrototypeNext, name: bbp_rt::InlineVec::from_copy_slice(b"next"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringPrototypeIterator, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.iterator]"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringIteratorPrototypeNext, name: bbp_rt::InlineVec::from_copy_slice(b"next"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Proxy, name: bbp_rt::InlineVec::from_copy_slice(b"Proxy"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::FunctionPrototypeApply, name: bbp_rt::InlineVec::from_copy_slice(b"apply"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectApply, name: bbp_rt::InlineVec::from_copy_slice(b"apply"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectConstruct, name: bbp_rt::InlineVec::from_copy_slice(b"construct"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::FunctionPrototypeBind, name: bbp_rt::InlineVec::from_copy_slice(b"bind"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::FunctionPrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ThrowTypeError, name: bbp_rt::InlineVec::from_copy_slice(b""), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::NativeInterop, name: bbp_rt::InlineVec::from_copy_slice(b"nativeInterop"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DeclarationReceiver, name: bbp_rt::InlineVec::from_copy_slice(b"declarationReceiver"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::ExInfo, name: bbp_rt::InlineVec::from_copy_slice(b"exInfo"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ExData, name: bbp_rt::InlineVec::from_copy_slice(b"exData"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ExMessage, name: bbp_rt::InlineVec::from_copy_slice(b"exMessage"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ExCause, name: bbp_rt::InlineVec::from_copy_slice(b"exCause"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::GetIn, name: bbp_rt::InlineVec::from_copy_slice(b"getIn"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ExceptionInfo, name: bbp_rt::InlineVec::from_copy_slice(b"ExceptionInfo"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::IsInstance, name: bbp_rt::InlineVec::from_copy_slice(b"isInstance"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Str, name: bbp_rt::InlineVec::from_copy_slice(b"str"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PrStr, name: bbp_rt::InlineVec::from_copy_slice(b"prStr"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Identical, name: bbp_rt::InlineVec::from_copy_slice(b"identical"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ExceptionInfoPrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b""), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Range, name: bbp_rt::InlineVec::from_copy_slice(b"range"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectDefineProperty, name: bbp_rt::InlineVec::from_copy_slice(b"defineProperty"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectDefineProperties, name: bbp_rt::InlineVec::from_copy_slice(b"defineProperties"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectDefineProperty, name: bbp_rt::InlineVec::from_copy_slice(b"defineProperty"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectGetOwnPropertyDescriptor, name: bbp_rt::InlineVec::from_copy_slice(b"getOwnPropertyDescriptor"), length: 2u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::ReflectDeleteProperty, name: bbp_rt::InlineVec::from_copy_slice(b"deleteProperty"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypeDefineGetter, name: bbp_rt::InlineVec::from_copy_slice(b"__defineGetter__"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypeDefineSetter, name: bbp_rt::InlineVec::from_copy_slice(b"__defineSetter__"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypeLookupGetter, name: bbp_rt::InlineVec::from_copy_slice(b"__lookupGetter__"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypeLookupSetter, name: bbp_rt::InlineVec::from_copy_slice(b"__lookupSetter__"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPreventExtensions, name: bbp_rt::InlineVec::from_copy_slice(b"preventExtensions"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectIsExtensible, name: bbp_rt::InlineVec::from_copy_slice(b"isExtensible"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectSeal, name: bbp_rt::InlineVec::from_copy_slice(b"seal"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectIsSealed, name: bbp_rt::InlineVec::from_copy_slice(b"isSealed"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectFreeze, name: bbp_rt::InlineVec::from_copy_slice(b"freeze"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectIsFrozen, name: bbp_rt::InlineVec::from_copy_slice(b"isFrozen"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectIsExtensible, name: bbp_rt::InlineVec::from_copy_slice(b"isExtensible"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectPreventExtensions, name: bbp_rt::InlineVec::from_copy_slice(b"preventExtensions"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectCreate, name: bbp_rt::InlineVec::from_copy_slice(b"create"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectSetPrototypeOf, name: bbp_rt::InlineVec::from_copy_slice(b"setPrototypeOf"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypeIsPrototypeOf, name: bbp_rt::InlineVec::from_copy_slice(b"isPrototypeOf"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::ObjectPrototypeProtoGetter, name: bbp_rt::InlineVec::from_copy_slice(b"get __proto__"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypeProtoSetter, name: bbp_rt::InlineVec::from_copy_slice(b"set __proto__"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectGetPrototypeOf, name: bbp_rt::InlineVec::from_copy_slice(b"getPrototypeOf"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectSetPrototypeOf, name: bbp_rt::InlineVec::from_copy_slice(b"setPrototypeOf"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectKeys, name: bbp_rt::InlineVec::from_copy_slice(b"keys"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectValues, name: bbp_rt::InlineVec::from_copy_slice(b"values"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectEntries, name: bbp_rt::InlineVec::from_copy_slice(b"entries"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectGetOwnPropertyNames, name: bbp_rt::InlineVec::from_copy_slice(b"getOwnPropertyNames"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectGetOwnPropertySymbols, name: bbp_rt::InlineVec::from_copy_slice(b"getOwnPropertySymbols"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectGetOwnPropertyDescriptors, name: bbp_rt::InlineVec::from_copy_slice(b"getOwnPropertyDescriptors"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectAssign, name: bbp_rt::InlineVec::from_copy_slice(b"assign"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectFromEntries, name: bbp_rt::InlineVec::from_copy_slice(b"fromEntries"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectGroupBy, name: bbp_rt::InlineVec::from_copy_slice(b"groupBy"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypePropertyIsEnumerable, name: bbp_rt::InlineVec::from_copy_slice(b"propertyIsEnumerable"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ObjectPrototypeToLocaleString, name: bbp_rt::InlineVec::from_copy_slice(b"toLocaleString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectOwnKeys, name: bbp_rt::InlineVec::from_copy_slice(b"ownKeys"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::ReflectHas, name: bbp_rt::InlineVec::from_copy_slice(b"has"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SymbolFor, name: bbp_rt::InlineVec::from_copy_slice(b"for"), length: 1u8, plan: 3u8, }, BuiltinInfo { which: Builtin::SymbolKeyFor, name: bbp_rt::InlineVec::from_copy_slice(b"keyFor"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SymbolPrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SymbolPrototypeValueOf, name: bbp_rt::InlineVec::from_copy_slice(b"valueOf"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SymbolPrototypeDescription, name: bbp_rt::InlineVec::from_copy_slice(b"get description"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SymbolPrototypeToPrimitive, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.toPrimitive]"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectGet, name: bbp_rt::InlineVec::from_copy_slice(b"get"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ReflectSet, name: bbp_rt::InlineVec::from_copy_slice(b"set"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ProxyRevocable, name: bbp_rt::InlineVec::from_copy_slice(b"revocable"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ProxyRevoke, name: bbp_rt::InlineVec::from_copy_slice(b""), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::IsNaN, name: bbp_rt::InlineVec::from_copy_slice(b"isNaN"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::IsFinite, name: bbp_rt::InlineVec::from_copy_slice(b"isFinite"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::ParseInt, name: bbp_rt::InlineVec::from_copy_slice(b"parseInt"), length: 2u8, plan: 6u8, }, BuiltinInfo { which: Builtin::ParseFloat, name: bbp_rt::InlineVec::from_copy_slice(b"parseFloat"), length: 1u8, plan: 5u8, }, BuiltinInfo { which: Builtin::NumberIsNaN, name: bbp_rt::InlineVec::from_copy_slice(b"isNaN"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::NumberIsFinite, name: bbp_rt::InlineVec::from_copy_slice(b"isFinite"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::NumberIsInteger, name: bbp_rt::InlineVec::from_copy_slice(b"isInteger"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::NumberIsSafeInteger, name: bbp_rt::InlineVec::from_copy_slice(b"isSafeInteger"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MathMin, name: bbp_rt::InlineVec::from_copy_slice(b"min"), length: 2u8, plan: 9u8, }, BuiltinInfo { which: Builtin::MathMax, name: bbp_rt::InlineVec::from_copy_slice(b"max"), length: 2u8, plan: 9u8, }, BuiltinInfo { which: Builtin::MathAbs, name: bbp_rt::InlineVec::from_copy_slice(b"abs"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathFloor, name: bbp_rt::InlineVec::from_copy_slice(b"floor"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathCeil, name: bbp_rt::InlineVec::from_copy_slice(b"ceil"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathRound, name: bbp_rt::InlineVec::from_copy_slice(b"round"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathSqrt, name: bbp_rt::InlineVec::from_copy_slice(b"sqrt"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathAcos, name: bbp_rt::InlineVec::from_copy_slice(b"acos"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathAsin, name: bbp_rt::InlineVec::from_copy_slice(b"asin"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathAtan, name: bbp_rt::InlineVec::from_copy_slice(b"atan"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathAtan2, name: bbp_rt::InlineVec::from_copy_slice(b"atan2"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::MathCos, name: bbp_rt::InlineVec::from_copy_slice(b"cos"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathExp, name: bbp_rt::InlineVec::from_copy_slice(b"exp"), length: 1u8, plan: 4u8, }, 
    BuiltinInfo { which: Builtin::MathLog, name: bbp_rt::InlineVec::from_copy_slice(b"log"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathPow, name: bbp_rt::InlineVec::from_copy_slice(b"pow"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::MathSin, name: bbp_rt::InlineVec::from_copy_slice(b"sin"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathTan, name: bbp_rt::InlineVec::from_copy_slice(b"tan"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathTrunc, name: bbp_rt::InlineVec::from_copy_slice(b"trunc"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathSign, name: bbp_rt::InlineVec::from_copy_slice(b"sign"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathCosh, name: bbp_rt::InlineVec::from_copy_slice(b"cosh"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathSinh, name: bbp_rt::InlineVec::from_copy_slice(b"sinh"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathTanh, name: bbp_rt::InlineVec::from_copy_slice(b"tanh"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathAcosh, name: bbp_rt::InlineVec::from_copy_slice(b"acosh"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathAsinh, name: bbp_rt::InlineVec::from_copy_slice(b"asinh"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathAtanh, name: bbp_rt::InlineVec::from_copy_slice(b"atanh"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathExpm1, name: bbp_rt::InlineVec::from_copy_slice(b"expm1"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathLog1p, name: bbp_rt::InlineVec::from_copy_slice(b"log1p"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathLog2, name: bbp_rt::InlineVec::from_copy_slice(b"log2"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathLog10, name: bbp_rt::InlineVec::from_copy_slice(b"log10"), length: 1u8, plan: 4u8, }, 
    BuiltinInfo { which: Builtin::MathCbrt, name: bbp_rt::InlineVec::from_copy_slice(b"cbrt"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathHypot, name: bbp_rt::InlineVec::from_copy_slice(b"hypot"), length: 2u8, plan: 9u8, }, BuiltinInfo { which: Builtin::MathRandom, name: bbp_rt::InlineVec::from_copy_slice(b"random"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MathF16round, name: bbp_rt::InlineVec::from_copy_slice(b"f16round"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathFround, name: bbp_rt::InlineVec::from_copy_slice(b"fround"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::MathImul, name: bbp_rt::InlineVec::from_copy_slice(b"imul"), length: 2u8, plan: 10u8, }, BuiltinInfo { which: Builtin::MathClz32, name: bbp_rt::InlineVec::from_copy_slice(b"clz32"), length: 1u8, plan: 11u8, }, BuiltinInfo { which: Builtin::MathSumPrecise, name: bbp_rt::InlineVec::from_copy_slice(b"sumPrecise"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::NativeType, name: bbp_rt::InlineVec::from_copy_slice(b"nativeType"), length: 8u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ProductTarget, name: bbp_rt::InlineVec::from_copy_slice(b"__lightCompilerProductTarget"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExp, name: bbp_rt::InlineVec::from_copy_slice(b"RegExp"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeFlags, name: bbp_rt::InlineVec::from_copy_slice(b"get flags"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeSource, name: bbp_rt::InlineVec::from_copy_slice(b"get source"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeGlobal, name: bbp_rt::InlineVec::from_copy_slice(b"get global"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeIgnoreCase, name: bbp_rt::InlineVec::from_copy_slice(b"get ignoreCase"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeMultiline, name: bbp_rt::InlineVec::from_copy_slice(b"get multiline"), length: 0u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::RegExpPrototypeDotAll, name: bbp_rt::InlineVec::from_copy_slice(b"get dotAll"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeUnicode, name: bbp_rt::InlineVec::from_copy_slice(b"get unicode"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeUnicodeSets, name: bbp_rt::InlineVec::from_copy_slice(b"get unicodeSets"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeSticky, name: bbp_rt::InlineVec::from_copy_slice(b"get sticky"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeHasIndices, name: bbp_rt::InlineVec::from_copy_slice(b"get hasIndices"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpSpecies, name: bbp_rt::InlineVec::from_copy_slice(b"get [Symbol.species]"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeMatch, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.match]"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeExec, name: bbp_rt::InlineVec::from_copy_slice(b"exec"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeTest, name: bbp_rt::InlineVec::from_copy_slice(b"test"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringPrototypeReplace, name: bbp_rt::InlineVec::from_copy_slice(b"replace"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringPrototypeReplaceAll, name: bbp_rt::InlineVec::from_copy_slice(b"replaceAll"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeReplace, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.replace]"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Map, name: bbp_rt::InlineVec::from_copy_slice(b"Map"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapPrototypeSet, name: bbp_rt::InlineVec::from_copy_slice(b"set"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapPrototypeGet, name: bbp_rt::InlineVec::from_copy_slice(b"get"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::MapPrototypeHas, name: bbp_rt::InlineVec::from_copy_slice(b"has"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapPrototypeDelete, name: bbp_rt::InlineVec::from_copy_slice(b"delete"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapPrototypeClear, name: bbp_rt::InlineVec::from_copy_slice(b"clear"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapPrototypeSize, name: bbp_rt::InlineVec::from_copy_slice(b"get size"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapSpecies, name: bbp_rt::InlineVec::from_copy_slice(b"get [Symbol.species]"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Set, name: bbp_rt::InlineVec::from_copy_slice(b"Set"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetPrototypeAdd, name: bbp_rt::InlineVec::from_copy_slice(b"add"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetPrototypeHas, name: bbp_rt::InlineVec::from_copy_slice(b"has"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetPrototypeDelete, name: bbp_rt::InlineVec::from_copy_slice(b"delete"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetPrototypeClear, name: bbp_rt::InlineVec::from_copy_slice(b"clear"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetPrototypeSize, name: bbp_rt::InlineVec::from_copy_slice(b"get size"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetSpecies, name: bbp_rt::InlineVec::from_copy_slice(b"get [Symbol.species]"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArraySpecies, name: bbp_rt::InlineVec::from_copy_slice(b"get [Symbol.species]"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeFilter, name: bbp_rt::InlineVec::from_copy_slice(b"filter"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeReduce, name: bbp_rt::InlineVec::from_copy_slice(b"reduce"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeReduceRight, name: bbp_rt::InlineVec::from_copy_slice(b"reduceRight"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::ArrayPrototypeSome, name: bbp_rt::InlineVec::from_copy_slice(b"some"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeEvery, name: bbp_rt::InlineVec::from_copy_slice(b"every"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeFlatMap, name: bbp_rt::InlineVec::from_copy_slice(b"flatMap"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeFind, name: bbp_rt::InlineVec::from_copy_slice(b"find"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeFindIndex, name: bbp_rt::InlineVec::from_copy_slice(b"findIndex"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeFindLast, name: bbp_rt::InlineVec::from_copy_slice(b"findLast"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeFindLastIndex, name: bbp_rt::InlineVec::from_copy_slice(b"findLastIndex"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeIndexOf, name: bbp_rt::InlineVec::from_copy_slice(b"indexOf"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeLastIndexOf, name: bbp_rt::InlineVec::from_copy_slice(b"lastIndexOf"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeIncludes, name: bbp_rt::InlineVec::from_copy_slice(b"includes"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeAt, name: bbp_rt::InlineVec::from_copy_slice(b"at"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypePop, name: bbp_rt::InlineVec::from_copy_slice(b"pop"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeShift, name: bbp_rt::InlineVec::from_copy_slice(b"shift"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeUnshift, name: bbp_rt::InlineVec::from_copy_slice(b"unshift"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeSplice, name: bbp_rt::InlineVec::from_copy_slice(b"splice"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeReverse, name: bbp_rt::InlineVec::from_copy_slice(b"reverse"), length: 0u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::ArrayPrototypeFill, name: bbp_rt::InlineVec::from_copy_slice(b"fill"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeCopyWithin, name: bbp_rt::InlineVec::from_copy_slice(b"copyWithin"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeToSpliced, name: bbp_rt::InlineVec::from_copy_slice(b"toSpliced"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeSort, name: bbp_rt::InlineVec::from_copy_slice(b"sort"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeToSorted, name: bbp_rt::InlineVec::from_copy_slice(b"toSorted"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeSlice, name: bbp_rt::InlineVec::from_copy_slice(b"slice"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeConcat, name: bbp_rt::InlineVec::from_copy_slice(b"concat"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeFlat, name: bbp_rt::InlineVec::from_copy_slice(b"flat"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeToReversed, name: bbp_rt::InlineVec::from_copy_slice(b"toReversed"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayPrototypeWith, name: bbp_rt::InlineVec::from_copy_slice(b"with"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayOf, name: bbp_rt::InlineVec::from_copy_slice(b"of"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayFrom, name: bbp_rt::InlineVec::from_copy_slice(b"from"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringFromCharCode, name: bbp_rt::InlineVec::from_copy_slice(b"fromCharCode"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringFromCodePoint, name: bbp_rt::InlineVec::from_copy_slice(b"fromCodePoint"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringRaw, name: bbp_rt::InlineVec::from_copy_slice(b"raw"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringPrototypeCharAt, name: bbp_rt::InlineVec::from_copy_slice(b"charAt"), length: 1u8, plan: 13u8, }, 
    BuiltinInfo { which: Builtin::StringPrototypeCharCodeAt, name: bbp_rt::InlineVec::from_copy_slice(b"charCodeAt"), length: 1u8, plan: 13u8, }, BuiltinInfo { which: Builtin::StringPrototypeCodePointAt, name: bbp_rt::InlineVec::from_copy_slice(b"codePointAt"), length: 1u8, plan: 13u8, }, BuiltinInfo { which: Builtin::StringPrototypeAt, name: bbp_rt::InlineVec::from_copy_slice(b"at"), length: 1u8, plan: 13u8, }, BuiltinInfo { which: Builtin::StringPrototypeIndexOf, name: bbp_rt::InlineVec::from_copy_slice(b"indexOf"), length: 1u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeLastIndexOf, name: bbp_rt::InlineVec::from_copy_slice(b"lastIndexOf"), length: 1u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeIncludes, name: bbp_rt::InlineVec::from_copy_slice(b"includes"), length: 1u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeStartsWith, name: bbp_rt::InlineVec::from_copy_slice(b"startsWith"), length: 1u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeEndsWith, name: bbp_rt::InlineVec::from_copy_slice(b"endsWith"), length: 1u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeIsWellFormed, name: bbp_rt::InlineVec::from_copy_slice(b"isWellFormed"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeToWellFormed, name: bbp_rt::InlineVec::from_copy_slice(b"toWellFormed"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::MapPrototypeKeys, name: bbp_rt::InlineVec::from_copy_slice(b"keys"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapPrototypeValues, name: bbp_rt::InlineVec::from_copy_slice(b"values"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapPrototypeEntries, name: bbp_rt::InlineVec::from_copy_slice(b"entries"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapPrototypeForEach, name: bbp_rt::InlineVec::from_copy_slice(b"forEach"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::MapIteratorPrototypeNext, name: bbp_rt::InlineVec::from_copy_slice(b"next"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetPrototypeValues, name: bbp_rt::InlineVec::from_copy_slice(b"values"), length: 0u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::SetPrototypeEntries, name: bbp_rt::InlineVec::from_copy_slice(b"entries"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetPrototypeForEach, name: bbp_rt::InlineVec::from_copy_slice(b"forEach"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::SetIteratorPrototypeNext, name: bbp_rt::InlineVec::from_copy_slice(b"next"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::NumberPrototypeToFixed, name: bbp_rt::InlineVec::from_copy_slice(b"toFixed"), length: 1u8, plan: 7u8, }, BuiltinInfo { which: Builtin::NumberPrototypeToExponential, name: bbp_rt::InlineVec::from_copy_slice(b"toExponential"), length: 1u8, plan: 7u8, }, BuiltinInfo { which: Builtin::NumberPrototypeToPrecision, name: bbp_rt::InlineVec::from_copy_slice(b"toPrecision"), length: 1u8, plan: 7u8, }, BuiltinInfo { which: Builtin::StringPrototypeSubstring, name: bbp_rt::InlineVec::from_copy_slice(b"substring"), length: 2u8, plan: 14u8, }, BuiltinInfo { which: Builtin::StringPrototypeSubstr, name: bbp_rt::InlineVec::from_copy_slice(b"substr"), length: 2u8, plan: 14u8, }, BuiltinInfo { which: Builtin::StringPrototypeSlice, name: bbp_rt::InlineVec::from_copy_slice(b"slice"), length: 2u8, plan: 14u8, }, BuiltinInfo { which: Builtin::StringPrototypeConcat, name: bbp_rt::InlineVec::from_copy_slice(b"concat"), length: 1u8, plan: 15u8, }, BuiltinInfo { which: Builtin::StringPrototypePadStart, name: bbp_rt::InlineVec::from_copy_slice(b"padStart"), length: 1u8, plan: 13u8, }, BuiltinInfo { which: Builtin::StringPrototypePadEnd, name: bbp_rt::InlineVec::from_copy_slice(b"padEnd"), length: 1u8, plan: 13u8, }, BuiltinInfo { which: Builtin::StringPrototypeRepeat, name: bbp_rt::InlineVec::from_copy_slice(b"repeat"), length: 1u8, plan: 13u8, }, BuiltinInfo { which: Builtin::StringPrototypeTrim, name: bbp_rt::InlineVec::from_copy_slice(b"trim"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeTrimStart, name: bbp_rt::InlineVec::from_copy_slice(b"trimStart"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeTrimEnd, name: bbp_rt::InlineVec::from_copy_slice(b"trimEnd"), length: 0u8, plan: 12u8, }, 
    BuiltinInfo { which: Builtin::StringPrototypeSplit, name: bbp_rt::InlineVec::from_copy_slice(b"split"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringPrototypeAnchor, name: bbp_rt::InlineVec::from_copy_slice(b"anchor"), length: 1u8, plan: 16u8, }, BuiltinInfo { which: Builtin::StringPrototypeBig, name: bbp_rt::InlineVec::from_copy_slice(b"big"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeBlink, name: bbp_rt::InlineVec::from_copy_slice(b"blink"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeBold, name: bbp_rt::InlineVec::from_copy_slice(b"bold"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeFixed, name: bbp_rt::InlineVec::from_copy_slice(b"fixed"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeFontcolor, name: bbp_rt::InlineVec::from_copy_slice(b"fontcolor"), length: 1u8, plan: 16u8, }, BuiltinInfo { which: Builtin::StringPrototypeFontsize, name: bbp_rt::InlineVec::from_copy_slice(b"fontsize"), length: 1u8, plan: 16u8, }, BuiltinInfo { which: Builtin::StringPrototypeItalics, name: bbp_rt::InlineVec::from_copy_slice(b"italics"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeLink, name: bbp_rt::InlineVec::from_copy_slice(b"link"), length: 1u8, plan: 16u8, }, BuiltinInfo { which: Builtin::StringPrototypeSmall, name: bbp_rt::InlineVec::from_copy_slice(b"small"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeStrike, name: bbp_rt::InlineVec::from_copy_slice(b"strike"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeSub, name: bbp_rt::InlineVec::from_copy_slice(b"sub"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeSup, name: bbp_rt::InlineVec::from_copy_slice(b"sup"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeToUpperCase, name: bbp_rt::InlineVec::from_copy_slice(b"toUpperCase"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeToLowerCase, name: bbp_rt::InlineVec::from_copy_slice(b"toLowerCase"), length: 0u8, plan: 12u8, }, 
    BuiltinInfo { which: Builtin::StringPrototypeToLocaleUpperCase, name: bbp_rt::InlineVec::from_copy_slice(b"toLocaleUpperCase"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeToLocaleLowerCase, name: bbp_rt::InlineVec::from_copy_slice(b"toLocaleLowerCase"), length: 0u8, plan: 12u8, }, BuiltinInfo { which: Builtin::StringPrototypeNormalize, name: bbp_rt::InlineVec::from_copy_slice(b"normalize"), length: 0u8, plan: 16u8, }, BuiltinInfo { which: Builtin::WeakMap, name: bbp_rt::InlineVec::from_copy_slice(b"WeakMap"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::WeakMapPrototypeSet, name: bbp_rt::InlineVec::from_copy_slice(b"set"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::WeakMapPrototypeGet, name: bbp_rt::InlineVec::from_copy_slice(b"get"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::WeakMapPrototypeHas, name: bbp_rt::InlineVec::from_copy_slice(b"has"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::WeakMapPrototypeDelete, name: bbp_rt::InlineVec::from_copy_slice(b"delete"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::WeakSet, name: bbp_rt::InlineVec::from_copy_slice(b"WeakSet"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::WeakSetPrototypeAdd, name: bbp_rt::InlineVec::from_copy_slice(b"add"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::WeakSetPrototypeHas, name: bbp_rt::InlineVec::from_copy_slice(b"has"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::WeakSetPrototypeDelete, name: bbp_rt::InlineVec::from_copy_slice(b"delete"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringPrototypeMatch, name: bbp_rt::InlineVec::from_copy_slice(b"match"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringPrototypeMatchAll, name: bbp_rt::InlineVec::from_copy_slice(b"matchAll"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::StringPrototypeSearch, name: bbp_rt::InlineVec::from_copy_slice(b"search"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeMatchAll, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.matchAll]"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::RegExpPrototypeSearch, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.search]"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpPrototypeSplit, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.split]"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RegExpStringIteratorPrototypeNext, name: bbp_rt::InlineVec::from_copy_slice(b"next"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Date, name: bbp_rt::InlineVec::from_copy_slice(b"Date"), length: 7u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DateNow, name: bbp_rt::InlineVec::from_copy_slice(b"now"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DateUTC, name: bbp_rt::InlineVec::from_copy_slice(b"UTC"), length: 7u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeValueOf, name: bbp_rt::InlineVec::from_copy_slice(b"valueOf"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeToPrimitive, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.toPrimitive]"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeToISOString, name: bbp_rt::InlineVec::from_copy_slice(b"toISOString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetTimezoneOffset, name: bbp_rt::InlineVec::from_copy_slice(b"getTimezoneOffset"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetTime, name: bbp_rt::InlineVec::from_copy_slice(b"getTime"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetYear, name: bbp_rt::InlineVec::from_copy_slice(b"getYear"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetFullYear, name: bbp_rt::InlineVec::from_copy_slice(b"getFullYear"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetUTCFullYear, name: bbp_rt::InlineVec::from_copy_slice(b"getUTCFullYear"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetMonth, name: bbp_rt::InlineVec::from_copy_slice(b"getMonth"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetUTCMonth, name: bbp_rt::InlineVec::from_copy_slice(b"getUTCMonth"), length: 0u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::DatePrototypeGetDate, name: bbp_rt::InlineVec::from_copy_slice(b"getDate"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetUTCDate, name: bbp_rt::InlineVec::from_copy_slice(b"getUTCDate"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetHours, name: bbp_rt::InlineVec::from_copy_slice(b"getHours"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetUTCHours, name: bbp_rt::InlineVec::from_copy_slice(b"getUTCHours"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetMinutes, name: bbp_rt::InlineVec::from_copy_slice(b"getMinutes"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetUTCMinutes, name: bbp_rt::InlineVec::from_copy_slice(b"getUTCMinutes"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetSeconds, name: bbp_rt::InlineVec::from_copy_slice(b"getSeconds"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetUTCSeconds, name: bbp_rt::InlineVec::from_copy_slice(b"getUTCSeconds"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetMilliseconds, name: bbp_rt::InlineVec::from_copy_slice(b"getMilliseconds"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetUTCMilliseconds, name: bbp_rt::InlineVec::from_copy_slice(b"getUTCMilliseconds"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetDay, name: bbp_rt::InlineVec::from_copy_slice(b"getDay"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeGetUTCDay, name: bbp_rt::InlineVec::from_copy_slice(b"getUTCDay"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetTime, name: bbp_rt::InlineVec::from_copy_slice(b"setTime"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetMilliseconds, name: bbp_rt::InlineVec::from_copy_slice(b"setMilliseconds"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetUTCMilliseconds, name: bbp_rt::InlineVec::from_copy_slice(b"setUTCMilliseconds"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetSeconds, name: bbp_rt::InlineVec::from_copy_slice(b"setSeconds"), length: 2u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::DatePrototypeSetUTCSeconds, name: bbp_rt::InlineVec::from_copy_slice(b"setUTCSeconds"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetMinutes, name: bbp_rt::InlineVec::from_copy_slice(b"setMinutes"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetUTCMinutes, name: bbp_rt::InlineVec::from_copy_slice(b"setUTCMinutes"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetHours, name: bbp_rt::InlineVec::from_copy_slice(b"setHours"), length: 4u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetUTCHours, name: bbp_rt::InlineVec::from_copy_slice(b"setUTCHours"), length: 4u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetDate, name: bbp_rt::InlineVec::from_copy_slice(b"setDate"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetUTCDate, name: bbp_rt::InlineVec::from_copy_slice(b"setUTCDate"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetMonth, name: bbp_rt::InlineVec::from_copy_slice(b"setMonth"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetUTCMonth, name: bbp_rt::InlineVec::from_copy_slice(b"setUTCMonth"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetYear, name: bbp_rt::InlineVec::from_copy_slice(b"setYear"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetFullYear, name: bbp_rt::InlineVec::from_copy_slice(b"setFullYear"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeSetUTCFullYear, name: bbp_rt::InlineVec::from_copy_slice(b"setUTCFullYear"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeToJSON, name: bbp_rt::InlineVec::from_copy_slice(b"toJSON"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::JsonParse, name: bbp_rt::InlineVec::from_copy_slice(b"parse"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::JsonStringify, name: bbp_rt::InlineVec::from_copy_slice(b"stringify"), length: 3u8, plan: 0u8, }, BuiltinInfo { which: Builtin::Promise, name: bbp_rt::InlineVec::from_copy_slice(b"Promise"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::PromiseResolve, name: bbp_rt::InlineVec::from_copy_slice(b"resolve"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseReject, name: bbp_rt::InlineVec::from_copy_slice(b"reject"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseThen, name: bbp_rt::InlineVec::from_copy_slice(b"then"), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseCatch, name: bbp_rt::InlineVec::from_copy_slice(b"catch"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseFinally, name: bbp_rt::InlineVec::from_copy_slice(b"finally"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ResolveCapability, name: bbp_rt::InlineVec::from_copy_slice(b""), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::RejectCapability, name: bbp_rt::InlineVec::from_copy_slice(b""), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseAll, name: bbp_rt::InlineVec::from_copy_slice(b"all"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseAllSettled, name: bbp_rt::InlineVec::from_copy_slice(b"allSettled"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseRace, name: bbp_rt::InlineVec::from_copy_slice(b"race"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseAny, name: bbp_rt::InlineVec::from_copy_slice(b"any"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseWithResolvers, name: bbp_rt::InlineVec::from_copy_slice(b"withResolvers"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseTry, name: bbp_rt::InlineVec::from_copy_slice(b"try"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::BigIntFunction, name: bbp_rt::InlineVec::from_copy_slice(b"BigInt"), length: 1u8, plan: 17u8, }, BuiltinInfo { which: Builtin::BigIntAsIntN, name: bbp_rt::InlineVec::from_copy_slice(b"asIntN"), length: 2u8, plan: 18u8, }, BuiltinInfo { which: Builtin::BigIntAsUintN, name: bbp_rt::InlineVec::from_copy_slice(b"asUintN"), length: 2u8, plan: 18u8, }, 
    BuiltinInfo { which: Builtin::BigIntValueOf, name: bbp_rt::InlineVec::from_copy_slice(b"valueOf"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::BigIntToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 1u8, plan: 19u8, }, BuiltinInfo { which: Builtin::BigIntToLocaleString, name: bbp_rt::InlineVec::from_copy_slice(b"toLocaleString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ArrayBuffer, name: bbp_rt::InlineVec::from_copy_slice(b"ArrayBuffer"), length: 1u8, plan: 1u8, }, BuiltinInfo { which: Builtin::DataView, name: bbp_rt::InlineVec::from_copy_slice(b"DataView"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::Int8Array, name: bbp_rt::InlineVec::from_copy_slice(b"Int8Array"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::Uint8Array, name: bbp_rt::InlineVec::from_copy_slice(b"Uint8Array"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::Uint8ClampedArray, name: bbp_rt::InlineVec::from_copy_slice(b"Uint8ClampedArray"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::Int16Array, name: bbp_rt::InlineVec::from_copy_slice(b"Int16Array"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::Uint16Array, name: bbp_rt::InlineVec::from_copy_slice(b"Uint16Array"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::Int32Array, name: bbp_rt::InlineVec::from_copy_slice(b"Int32Array"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::Uint32Array, name: bbp_rt::InlineVec::from_copy_slice(b"Uint32Array"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::Float32Array, name: bbp_rt::InlineVec::from_copy_slice(b"Float32Array"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::Float64Array, name: bbp_rt::InlineVec::from_copy_slice(b"Float64Array"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::BigInt64Array, name: bbp_rt::InlineVec::from_copy_slice(b"BigInt64Array"), length: 3u8, plan: 20u8, }, BuiltinInfo { which: Builtin::BigUint64Array, name: bbp_rt::InlineVec::from_copy_slice(b"BigUint64Array"), length: 3u8, plan: 20u8, }, 
    BuiltinInfo { which: Builtin::BufferIsView, name: bbp_rt::InlineVec::from_copy_slice(b"isView"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::BufferSlice, name: bbp_rt::InlineVec::from_copy_slice(b"slice"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::BufferByteLength, name: bbp_rt::InlineVec::from_copy_slice(b"get byteLength"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DataBuffer, name: bbp_rt::InlineVec::from_copy_slice(b"get buffer"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DataByteLength, name: bbp_rt::InlineVec::from_copy_slice(b"get byteLength"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DataByteOffset, name: bbp_rt::InlineVec::from_copy_slice(b"get byteOffset"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::TypedBuffer, name: bbp_rt::InlineVec::from_copy_slice(b"get buffer"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::TypedByteLength, name: bbp_rt::InlineVec::from_copy_slice(b"get byteLength"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::TypedByteOffset, name: bbp_rt::InlineVec::from_copy_slice(b"get byteOffset"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::TypedLength, name: bbp_rt::InlineVec::from_copy_slice(b"get length"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::TypedSet, name: bbp_rt::InlineVec::from_copy_slice(b"set"), length: 1u8, plan: 21u8, }, BuiltinInfo { which: Builtin::TypedSlice, name: bbp_rt::InlineVec::from_copy_slice(b"slice"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::TypedSubarray, name: bbp_rt::InlineVec::from_copy_slice(b"subarray"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::DataGetInt8, name: bbp_rt::InlineVec::from_copy_slice(b"getInt8"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::DataSetInt8, name: bbp_rt::InlineVec::from_copy_slice(b"setInt8"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::DataGetUint8, name: bbp_rt::InlineVec::from_copy_slice(b"getUint8"), length: 1u8, plan: 4u8, }, 
    BuiltinInfo { which: Builtin::DataSetUint8, name: bbp_rt::InlineVec::from_copy_slice(b"setUint8"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::DataGetInt16, name: bbp_rt::InlineVec::from_copy_slice(b"getInt16"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::DataSetInt16, name: bbp_rt::InlineVec::from_copy_slice(b"setInt16"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::DataGetUint16, name: bbp_rt::InlineVec::from_copy_slice(b"getUint16"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::DataSetUint16, name: bbp_rt::InlineVec::from_copy_slice(b"setUint16"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::DataGetInt32, name: bbp_rt::InlineVec::from_copy_slice(b"getInt32"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::DataSetInt32, name: bbp_rt::InlineVec::from_copy_slice(b"setInt32"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::DataGetUint32, name: bbp_rt::InlineVec::from_copy_slice(b"getUint32"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::DataSetUint32, name: bbp_rt::InlineVec::from_copy_slice(b"setUint32"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::DataGetFloat32, name: bbp_rt::InlineVec::from_copy_slice(b"getFloat32"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::DataSetFloat32, name: bbp_rt::InlineVec::from_copy_slice(b"setFloat32"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::DataGetFloat64, name: bbp_rt::InlineVec::from_copy_slice(b"getFloat64"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::DataSetFloat64, name: bbp_rt::InlineVec::from_copy_slice(b"setFloat64"), length: 2u8, plan: 8u8, }, BuiltinInfo { which: Builtin::DataGetBigInt64, name: bbp_rt::InlineVec::from_copy_slice(b"getBigInt64"), length: 1u8, plan: 4u8, }, BuiltinInfo { which: Builtin::DataSetBigInt64, name: bbp_rt::InlineVec::from_copy_slice(b"setBigInt64"), length: 2u8, plan: 22u8, }, BuiltinInfo { which: Builtin::DataGetBigUint64, name: bbp_rt::InlineVec::from_copy_slice(b"getBigUint64"), length: 1u8, plan: 4u8, }, 
    BuiltinInfo { which: Builtin::DataSetBigUint64, name: bbp_rt::InlineVec::from_copy_slice(b"setBigUint64"), length: 2u8, plan: 22u8, }, BuiltinInfo { which: Builtin::EncodeURI, name: bbp_rt::InlineVec::from_copy_slice(b"encodeURI"), length: 1u8, plan: 5u8, }, BuiltinInfo { which: Builtin::EncodeURIComponent, name: bbp_rt::InlineVec::from_copy_slice(b"encodeURIComponent"), length: 1u8, plan: 5u8, }, BuiltinInfo { which: Builtin::DecodeURI, name: bbp_rt::InlineVec::from_copy_slice(b"decodeURI"), length: 1u8, plan: 5u8, }, BuiltinInfo { which: Builtin::DecodeURIComponent, name: bbp_rt::InlineVec::from_copy_slice(b"decodeURIComponent"), length: 1u8, plan: 5u8, }, BuiltinInfo { which: Builtin::Escape, name: bbp_rt::InlineVec::from_copy_slice(b"escape"), length: 1u8, plan: 5u8, }, BuiltinInfo { which: Builtin::Unescape, name: bbp_rt::InlineVec::from_copy_slice(b"unescape"), length: 1u8, plan: 5u8, }, BuiltinInfo { which: Builtin::RegExpEscape, name: bbp_rt::InlineVec::from_copy_slice(b"escape"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DateParse, name: bbp_rt::InlineVec::from_copy_slice(b"parse"), length: 1u8, plan: 5u8, }, BuiltinInfo { which: Builtin::DatePrototypeToString, name: bbp_rt::InlineVec::from_copy_slice(b"toString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeToDateString, name: bbp_rt::InlineVec::from_copy_slice(b"toDateString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeToTimeString, name: bbp_rt::InlineVec::from_copy_slice(b"toTimeString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::DatePrototypeToUTCString, name: bbp_rt::InlineVec::from_copy_slice(b"toUTCString"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::AsyncIteratorIdentity, name: bbp_rt::InlineVec::from_copy_slice(b"[Symbol.asyncIterator]"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::AsyncGeneratorNext, name: bbp_rt::InlineVec::from_copy_slice(b"next"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::AsyncGeneratorReturn, name: bbp_rt::InlineVec::from_copy_slice(b"return"), length: 1u8, plan: 0u8, }, 
    BuiltinInfo { which: Builtin::AsyncGeneratorThrow, name: bbp_rt::InlineVec::from_copy_slice(b"throw"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::PromiseSpecies, name: bbp_rt::InlineVec::from_copy_slice(b"get [Symbol.species]"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::CaptureCapability, name: bbp_rt::InlineVec::from_copy_slice(b""), length: 2u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ErrorIsError, name: bbp_rt::InlineVec::from_copy_slice(b"isError"), length: 1u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ErrorStackGet, name: bbp_rt::InlineVec::from_copy_slice(b"get stack"), length: 0u8, plan: 0u8, }, BuiltinInfo { which: Builtin::ErrorStackSet, name: bbp_rt::InlineVec::from_copy_slice(b"set stack"), length: 1u8, plan: 0u8, }
];
pub const function_kind__Generator: i64 = 0i64;
pub const function_kind__Async: i64 = 1i64;
pub const function_kind__AsyncGenerator: i64 = 2i64;
pub const FUNCTION_KIND_TAGS: [Name; 3] = [Name { text: bbp_rt::InlineVec::from_copy_slice(b"GeneratorFunction"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"AsyncFunction"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"AsyncGeneratorFunction"), }];
pub const UNSCOPABLE_NAMES: [Name; 16] = [
    Name { text: bbp_rt::InlineVec::from_copy_slice(b"at"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"copyWithin"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"entries"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"fill"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"find"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"findIndex"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"findLast"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"findLastIndex"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"flat"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"flatMap"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"includes"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"keys"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"toReversed"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"toSorted"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"toSpliced"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"values"), }
];
pub const WRAPPER_NAMES: [Name; 3] = [Name { text: bbp_rt::InlineVec::from_copy_slice(b"Number"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"String"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"Boolean"), }];
pub const WRAPPER_BUILTINS: [Builtin; 3] = [Builtin::Number, Builtin::String, Builtin::Boolean];
pub const ERROR_NAMES: [Name; 8] = [Name { text: bbp_rt::InlineVec::from_copy_slice(b"Error"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"EvalError"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"RangeError"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"ReferenceError"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"SyntaxError"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"TypeError"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"URIError"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"InternalError"), }];
pub const NUMBER_CONSTANTS: [NumberConstant; 8] = [NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"MAX_VALUE"), }, value: 1.7976931348623157e+308f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"MIN_VALUE"), }, value: 4.9406564584124654e-324f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"NaN"), }, value: f64::NAN, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"NEGATIVE_INFINITY"), }, value: f64::NEG_INFINITY, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"POSITIVE_INFINITY"), }, value: f64::INFINITY, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"EPSILON"), }, value: 2.2204460492503131e-16f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"MAX_SAFE_INTEGER"), }, value: 9007199254740991.0f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"MIN_SAFE_INTEGER"), }, value: -9007199254740991.0f64, }];
pub const MATH_CONSTANTS: [NumberConstant; 8] = [NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"E"), }, value: 2.7182818284590451f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"LN10"), }, value: 2.3025850929940459f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"LN2"), }, value: 0.69314718055994529f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"LOG2E"), }, value: 1.4426950408889634f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"LOG10E"), }, value: 0.43429448190325182f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"PI"), }, value: 3.1415926535897931f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"SQRT1_2"), }, value: 0.70710678118654757f64, }, NumberConstant { name: Name { text: bbp_rt::InlineVec::from_copy_slice(b"SQRT2"), }, value: 1.4142135623730951f64, }];
pub const ERROR_BUILTINS: [Builtin; 8] = [Builtin::Error, Builtin::EvalError, Builtin::RangeError, Builtin::ReferenceError, Builtin::SyntaxError, Builtin::TypeError, Builtin::URIError, Builtin::InternalError];
pub const REALM_FUNCTIONS: [Method; 397] = [
    Method { which: Builtin::FunctionPrototypeCall, holder: 2i64, }, Method { which: Builtin::ObjectGetPrototypeOf, holder: 12i64, }, Method { which: Builtin::ObjectIs, holder: 12i64, }, Method { which: Builtin::ObjectHasOwn, holder: 12i64, }, Method { which: Builtin::ObjectPrototypeHasOwnProperty, holder: 1i64, }, Method { which: Builtin::ObjectPrototypeValueOf, holder: 1i64, }, Method { which: Builtin::ObjectPrototypeToString, holder: 1i64, }, Method { which: Builtin::ArrayIsArray, holder: 14i64, }, Method { which: Builtin::ErrorPrototypeToString, holder: 4i64, }, Method { which: Builtin::ObjectGetOwnPropertyDescriptor, holder: 12i64, }, Method { which: Builtin::SymbolFunction, holder: 0i64, }, Method { which: Builtin::ArrayPrototypeMap, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeForEach, holder: 3i64, }, Method { which: Builtin::GeneratorPrototypeNext, holder: 24i64, }, Method { which: Builtin::GeneratorPrototypeReturn, holder: 24i64, }, Method { which: Builtin::GeneratorPrototypeThrow, holder: 24i64, }, 
    Method { which: Builtin::IteratorPrototypeIterator, holder: 23i64, }, Method { which: Builtin::Eval, holder: 0i64, }, Method { which: Builtin::NumberPrototypeToString, holder: 26i64, }, Method { which: Builtin::NumberPrototypeValueOf, holder: 26i64, }, Method { which: Builtin::StringPrototypeToString, holder: 27i64, }, Method { which: Builtin::StringPrototypeValueOf, holder: 27i64, }, Method { which: Builtin::BooleanPrototypeToString, holder: 28i64, }, Method { which: Builtin::BooleanPrototypeValueOf, holder: 28i64, }, Method { which: Builtin::FunctionPrototypeHasInstance, holder: 2i64, }, Method { which: Builtin::ArrayPrototypePush, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeJoin, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeToString, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeValues, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeKeys, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeEntries, holder: 3i64, }, Method { which: Builtin::ArrayIteratorPrototypeNext, holder: 32i64, }, 
    Method { which: Builtin::StringPrototypeIterator, holder: 27i64, }, Method { which: Builtin::StringIteratorPrototypeNext, holder: 33i64, }, Method { which: Builtin::Proxy, holder: 0i64, }, Method { which: Builtin::FunctionPrototypeApply, holder: 2i64, }, Method { which: Builtin::ReflectApply, holder: 34i64, }, Method { which: Builtin::ReflectConstruct, holder: 34i64, }, Method { which: Builtin::FunctionPrototypeBind, holder: 2i64, }, Method { which: Builtin::FunctionPrototypeToString, holder: 2i64, }, Method { which: Builtin::ThrowTypeError, holder: 2i64, }, Method { which: Builtin::ObjectDefineProperty, holder: 12i64, }, Method { which: Builtin::ObjectDefineProperties, holder: 12i64, }, Method { which: Builtin::ReflectDefineProperty, holder: 34i64, }, Method { which: Builtin::ReflectGetOwnPropertyDescriptor, holder: 34i64, }, Method { which: Builtin::ReflectDeleteProperty, holder: 34i64, }, Method { which: Builtin::ObjectPrototypeDefineGetter, holder: 1i64, }, Method { which: Builtin::ObjectPrototypeDefineSetter, holder: 1i64, }, 
    Method { which: Builtin::ObjectPrototypeLookupGetter, holder: 1i64, }, Method { which: Builtin::ObjectPrototypeLookupSetter, holder: 1i64, }, Method { which: Builtin::ObjectPreventExtensions, holder: 12i64, }, Method { which: Builtin::ObjectIsExtensible, holder: 12i64, }, Method { which: Builtin::ObjectSeal, holder: 12i64, }, Method { which: Builtin::ObjectIsSealed, holder: 12i64, }, Method { which: Builtin::ObjectFreeze, holder: 12i64, }, Method { which: Builtin::ObjectIsFrozen, holder: 12i64, }, Method { which: Builtin::ReflectIsExtensible, holder: 34i64, }, Method { which: Builtin::ReflectPreventExtensions, holder: 34i64, }, Method { which: Builtin::ObjectCreate, holder: 12i64, }, Method { which: Builtin::ObjectSetPrototypeOf, holder: 12i64, }, Method { which: Builtin::ObjectPrototypeIsPrototypeOf, holder: 1i64, }, Method { which: Builtin::ObjectPrototypeProtoGetter, holder: 1i64, }, Method { which: Builtin::ObjectPrototypeProtoSetter, holder: 1i64, }, Method { which: Builtin::ReflectGetPrototypeOf, holder: 34i64, }, 
    Method { which: Builtin::ReflectSetPrototypeOf, holder: 34i64, }, Method { which: Builtin::ObjectAssign, holder: 12i64, }, Method { which: Builtin::ObjectEntries, holder: 12i64, }, Method { which: Builtin::ObjectFromEntries, holder: 12i64, }, Method { which: Builtin::ObjectGetOwnPropertyDescriptors, holder: 12i64, }, Method { which: Builtin::ObjectGetOwnPropertyNames, holder: 12i64, }, Method { which: Builtin::ObjectGetOwnPropertySymbols, holder: 12i64, }, Method { which: Builtin::ObjectGroupBy, holder: 12i64, }, Method { which: Builtin::ObjectKeys, holder: 12i64, }, Method { which: Builtin::ObjectValues, holder: 12i64, }, Method { which: Builtin::ObjectPrototypePropertyIsEnumerable, holder: 1i64, }, Method { which: Builtin::ObjectPrototypeToLocaleString, holder: 1i64, }, Method { which: Builtin::ReflectHas, holder: 34i64, }, Method { which: Builtin::ReflectOwnKeys, holder: 34i64, }, Method { which: Builtin::SymbolFor, holder: symbol_row(), }, Method { which: Builtin::SymbolKeyFor, holder: symbol_row(), }, 
    Method { which: Builtin::SymbolPrototypeToString, holder: 41i64, }, Method { which: Builtin::SymbolPrototypeValueOf, holder: 41i64, }, Method { which: Builtin::SymbolPrototypeDescription, holder: 41i64, }, Method { which: Builtin::SymbolPrototypeToPrimitive, holder: 41i64, }, Method { which: Builtin::ReflectGet, holder: 34i64, }, Method { which: Builtin::ReflectSet, holder: 34i64, }, Method { which: Builtin::ProxyRevocable, holder: proxy_row(), }, Method { which: Builtin::ParseInt, holder: 0i64, }, Method { which: Builtin::ParseFloat, holder: 0i64, }, Method { which: Builtin::IsNaN, holder: 0i64, }, Method { which: Builtin::IsFinite, holder: 0i64, }, Method { which: Builtin::NumberIsNaN, holder: 29i64, }, Method { which: Builtin::NumberIsFinite, holder: 29i64, }, Method { which: Builtin::NumberIsInteger, holder: 29i64, }, Method { which: Builtin::NumberIsSafeInteger, holder: 29i64, }, Method { which: Builtin::MathMin, holder: math_row(), }, 
    Method { which: Builtin::MathMax, holder: math_row(), }, Method { which: Builtin::MathAbs, holder: math_row(), }, Method { which: Builtin::MathFloor, holder: math_row(), }, Method { which: Builtin::MathCeil, holder: math_row(), }, Method { which: Builtin::MathRound, holder: math_row(), }, Method { which: Builtin::MathSqrt, holder: math_row(), }, Method { which: Builtin::MathAcos, holder: math_row(), }, Method { which: Builtin::MathAsin, holder: math_row(), }, Method { which: Builtin::MathAtan, holder: math_row(), }, Method { which: Builtin::MathAtan2, holder: math_row(), }, Method { which: Builtin::MathCos, holder: math_row(), }, Method { which: Builtin::MathExp, holder: math_row(), }, Method { which: Builtin::MathLog, holder: math_row(), }, Method { which: Builtin::MathPow, holder: math_row(), }, Method { which: Builtin::MathSin, holder: math_row(), }, Method { which: Builtin::MathTan, holder: math_row(), }, 
    Method { which: Builtin::MathTrunc, holder: math_row(), }, Method { which: Builtin::MathSign, holder: math_row(), }, Method { which: Builtin::MathCosh, holder: math_row(), }, Method { which: Builtin::MathSinh, holder: math_row(), }, Method { which: Builtin::MathTanh, holder: math_row(), }, Method { which: Builtin::MathAcosh, holder: math_row(), }, Method { which: Builtin::MathAsinh, holder: math_row(), }, Method { which: Builtin::MathAtanh, holder: math_row(), }, Method { which: Builtin::MathExpm1, holder: math_row(), }, Method { which: Builtin::MathLog1p, holder: math_row(), }, Method { which: Builtin::MathLog2, holder: math_row(), }, Method { which: Builtin::MathLog10, holder: math_row(), }, Method { which: Builtin::MathCbrt, holder: math_row(), }, Method { which: Builtin::MathHypot, holder: math_row(), }, Method { which: Builtin::MathRandom, holder: math_row(), }, Method { which: Builtin::MathF16round, holder: math_row(), }, 
    Method { which: Builtin::MathFround, holder: math_row(), }, Method { which: Builtin::MathImul, holder: math_row(), }, Method { which: Builtin::MathClz32, holder: math_row(), }, Method { which: Builtin::MathSumPrecise, holder: math_row(), }, Method { which: Builtin::RegExp, holder: 0i64, }, Method { which: Builtin::RegExpPrototypeFlags, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeSource, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeGlobal, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeIgnoreCase, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeMultiline, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeDotAll, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeUnicode, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeUnicodeSets, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeSticky, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeHasIndices, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeToString, holder: regexp_prototype_row(), }, 
    Method { which: Builtin::RegExpSpecies, holder: regexp_row(), }, Method { which: Builtin::RegExpPrototypeMatch, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeExec, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeTest, holder: regexp_prototype_row(), }, Method { which: Builtin::StringPrototypeReplace, holder: 27i64, }, Method { which: Builtin::StringPrototypeReplaceAll, holder: 27i64, }, Method { which: Builtin::RegExpPrototypeReplace, holder: regexp_prototype_row(), }, Method { which: Builtin::Map, holder: 0i64, }, Method { which: Builtin::MapPrototypeSet, holder: map_prototype_row(), }, Method { which: Builtin::MapPrototypeGet, holder: map_prototype_row(), }, Method { which: Builtin::MapPrototypeHas, holder: map_prototype_row(), }, Method { which: Builtin::MapPrototypeDelete, holder: map_prototype_row(), }, Method { which: Builtin::MapPrototypeClear, holder: map_prototype_row(), }, Method { which: Builtin::MapPrototypeSize, holder: map_prototype_row(), }, Method { which: Builtin::MapSpecies, holder: map_row(), }, Method { which: Builtin::Set, holder: 0i64, }, 
    Method { which: Builtin::SetPrototypeAdd, holder: set_prototype_row(), }, Method { which: Builtin::SetPrototypeHas, holder: set_prototype_row(), }, Method { which: Builtin::SetPrototypeDelete, holder: set_prototype_row(), }, Method { which: Builtin::SetPrototypeClear, holder: set_prototype_row(), }, Method { which: Builtin::SetPrototypeSize, holder: set_prototype_row(), }, Method { which: Builtin::SetSpecies, holder: set_row(), }, Method { which: Builtin::ArraySpecies, holder: 14i64, }, Method { which: Builtin::ArrayPrototypeFilter, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeReduce, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeReduceRight, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeSome, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeEvery, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeFlatMap, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeFind, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeFindIndex, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeFindLast, holder: 3i64, }, 
    Method { which: Builtin::ArrayPrototypeFindLastIndex, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeIndexOf, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeLastIndexOf, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeIncludes, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeAt, holder: 3i64, }, Method { which: Builtin::ArrayPrototypePop, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeShift, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeUnshift, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeSplice, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeReverse, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeFill, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeCopyWithin, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeToSpliced, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeSort, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeToSorted, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeSlice, holder: 3i64, }, 
    Method { which: Builtin::ArrayPrototypeConcat, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeFlat, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeToReversed, holder: 3i64, }, Method { which: Builtin::ArrayPrototypeWith, holder: 3i64, }, Method { which: Builtin::ArrayOf, holder: 14i64, }, Method { which: Builtin::ArrayFrom, holder: 14i64, }, Method { which: Builtin::StringFromCharCode, holder: 30i64, }, Method { which: Builtin::StringFromCodePoint, holder: 30i64, }, Method { which: Builtin::StringRaw, holder: 30i64, }, Method { which: Builtin::StringPrototypeCharAt, holder: 27i64, }, Method { which: Builtin::StringPrototypeCharCodeAt, holder: 27i64, }, Method { which: Builtin::StringPrototypeCodePointAt, holder: 27i64, }, Method { which: Builtin::StringPrototypeAt, holder: 27i64, }, Method { which: Builtin::StringPrototypeIndexOf, holder: 27i64, }, Method { which: Builtin::StringPrototypeLastIndexOf, holder: 27i64, }, Method { which: Builtin::StringPrototypeIncludes, holder: 27i64, }, 
    Method { which: Builtin::StringPrototypeStartsWith, holder: 27i64, }, Method { which: Builtin::StringPrototypeEndsWith, holder: 27i64, }, Method { which: Builtin::StringPrototypeIsWellFormed, holder: 27i64, }, Method { which: Builtin::StringPrototypeToWellFormed, holder: 27i64, }, Method { which: Builtin::MapPrototypeKeys, holder: map_prototype_row(), }, Method { which: Builtin::MapPrototypeValues, holder: map_prototype_row(), }, Method { which: Builtin::MapPrototypeEntries, holder: map_prototype_row(), }, Method { which: Builtin::MapPrototypeForEach, holder: map_prototype_row(), }, Method { which: Builtin::MapIteratorPrototypeNext, holder: map_iterator_prototype_row(), }, Method { which: Builtin::SetPrototypeValues, holder: set_prototype_row(), }, Method { which: Builtin::SetPrototypeEntries, holder: set_prototype_row(), }, Method { which: Builtin::SetPrototypeForEach, holder: set_prototype_row(), }, Method { which: Builtin::SetIteratorPrototypeNext, holder: set_iterator_prototype_row(), }, Method { which: Builtin::NumberPrototypeToFixed, holder: wrapper_prototype_row(0i64), }, Method { which: Builtin::NumberPrototypeToExponential, holder: wrapper_prototype_row(0i64), }, Method { which: Builtin::NumberPrototypeToPrecision, holder: wrapper_prototype_row(0i64), }, 
    Method { which: Builtin::StringPrototypeSubstring, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeSubstr, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeSlice, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeConcat, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypePadStart, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypePadEnd, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeRepeat, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeTrim, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeTrimStart, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeTrimEnd, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeSplit, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeAnchor, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeBig, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeBlink, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeBold, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeFixed, holder: wrapper_prototype_row(1i64), }, 
    Method { which: Builtin::StringPrototypeFontcolor, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeFontsize, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeItalics, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeLink, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeSmall, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeStrike, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeSub, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeSup, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeToUpperCase, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeToLowerCase, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeToLocaleUpperCase, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeToLocaleLowerCase, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeNormalize, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::WeakMap, holder: 0i64, }, Method { which: Builtin::WeakMapPrototypeSet, holder: weak_map_prototype_row(), }, Method { which: Builtin::WeakMapPrototypeGet, holder: weak_map_prototype_row(), }, 
    Method { which: Builtin::WeakMapPrototypeHas, holder: weak_map_prototype_row(), }, Method { which: Builtin::WeakMapPrototypeDelete, holder: weak_map_prototype_row(), }, Method { which: Builtin::WeakSet, holder: 0i64, }, Method { which: Builtin::WeakSetPrototypeAdd, holder: weak_set_prototype_row(), }, Method { which: Builtin::WeakSetPrototypeHas, holder: weak_set_prototype_row(), }, Method { which: Builtin::WeakSetPrototypeDelete, holder: weak_set_prototype_row(), }, Method { which: Builtin::StringPrototypeMatch, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeMatchAll, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::StringPrototypeSearch, holder: wrapper_prototype_row(1i64), }, Method { which: Builtin::RegExpPrototypeMatchAll, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeSearch, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpPrototypeSplit, holder: regexp_prototype_row(), }, Method { which: Builtin::RegExpStringIteratorPrototypeNext, holder: regexp_string_iterator_prototype_row(), }, Method { which: Builtin::Date, holder: 0i64, }, Method { which: Builtin::DateNow, holder: date_row(), }, Method { which: Builtin::DateUTC, holder: date_row(), }, 
    Method { which: Builtin::DatePrototypeValueOf, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeToPrimitive, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeToISOString, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetTimezoneOffset, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetTime, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetYear, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetFullYear, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetUTCFullYear, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetMonth, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetUTCMonth, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetDate, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetUTCDate, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetHours, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetUTCHours, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetMinutes, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetUTCMinutes, holder: date_prototype_row(), }, 
    Method { which: Builtin::DatePrototypeGetSeconds, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetUTCSeconds, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetMilliseconds, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetUTCMilliseconds, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetDay, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeGetUTCDay, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetTime, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetMilliseconds, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetUTCMilliseconds, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetSeconds, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetUTCSeconds, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetMinutes, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetUTCMinutes, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetHours, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetUTCHours, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetDate, holder: date_prototype_row(), }, 
    Method { which: Builtin::DatePrototypeSetUTCDate, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetMonth, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetUTCMonth, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetYear, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetFullYear, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeSetUTCFullYear, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeToJSON, holder: date_prototype_row(), }, Method { which: Builtin::JsonParse, holder: json_row(), }, Method { which: Builtin::JsonStringify, holder: json_row(), }, Method { which: Builtin::Promise, holder: global_row(), }, Method { which: Builtin::PromiseResolve, holder: promise_row(), }, Method { which: Builtin::PromiseReject, holder: promise_row(), }, Method { which: Builtin::PromiseThen, holder: promise_prototype_row(), }, Method { which: Builtin::PromiseCatch, holder: promise_prototype_row(), }, Method { which: Builtin::PromiseFinally, holder: promise_prototype_row(), }, Method { which: Builtin::PromiseAll, holder: promise_row(), }, 
    Method { which: Builtin::PromiseAllSettled, holder: promise_row(), }, Method { which: Builtin::PromiseRace, holder: promise_row(), }, Method { which: Builtin::PromiseAny, holder: promise_row(), }, Method { which: Builtin::PromiseWithResolvers, holder: promise_row(), }, Method { which: Builtin::PromiseTry, holder: promise_row(), }, Method { which: Builtin::BigIntFunction, holder: global_row(), }, Method { which: Builtin::BigIntAsIntN, holder: bigint_row(), }, Method { which: Builtin::BigIntAsUintN, holder: bigint_row(), }, Method { which: Builtin::BigIntValueOf, holder: bigint_prototype_row(), }, Method { which: Builtin::BigIntToString, holder: bigint_prototype_row(), }, Method { which: Builtin::BigIntToLocaleString, holder: bigint_prototype_row(), }, Method { which: Builtin::ArrayBuffer, holder: global_row(), }, Method { which: Builtin::DataView, holder: global_row(), }, Method { which: Builtin::Int8Array, holder: global_row(), }, Method { which: Builtin::Uint8Array, holder: global_row(), }, Method { which: Builtin::Uint8ClampedArray, holder: global_row(), }, 
    Method { which: Builtin::Int16Array, holder: global_row(), }, Method { which: Builtin::Uint16Array, holder: global_row(), }, Method { which: Builtin::Int32Array, holder: global_row(), }, Method { which: Builtin::Uint32Array, holder: global_row(), }, Method { which: Builtin::Float32Array, holder: global_row(), }, Method { which: Builtin::Float64Array, holder: global_row(), }, Method { which: Builtin::BigInt64Array, holder: global_row(), }, Method { which: Builtin::BigUint64Array, holder: global_row(), }, Method { which: Builtin::BufferIsView, holder: buffer_row(), }, Method { which: Builtin::BufferSlice, holder: buffer_prototype_row(), }, Method { which: Builtin::BufferByteLength, holder: buffer_prototype_row(), }, Method { which: Builtin::DataBuffer, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataByteLength, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataByteOffset, holder: view_prototype_row(0i64), }, Method { which: Builtin::TypedBuffer, holder: typed_prototype_row(), }, Method { which: Builtin::TypedByteLength, holder: typed_prototype_row(), }, 
    Method { which: Builtin::TypedByteOffset, holder: typed_prototype_row(), }, Method { which: Builtin::TypedLength, holder: typed_prototype_row(), }, Method { which: Builtin::TypedSet, holder: typed_prototype_row(), }, Method { which: Builtin::TypedSlice, holder: typed_prototype_row(), }, Method { which: Builtin::TypedSubarray, holder: typed_prototype_row(), }, Method { which: Builtin::DataGetInt8, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataSetInt8, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataGetUint8, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataSetUint8, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataGetInt16, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataSetInt16, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataGetUint16, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataSetUint16, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataGetInt32, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataSetInt32, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataGetUint32, holder: view_prototype_row(0i64), }, 
    Method { which: Builtin::DataSetUint32, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataGetFloat32, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataSetFloat32, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataGetFloat64, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataSetFloat64, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataGetBigInt64, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataSetBigInt64, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataGetBigUint64, holder: view_prototype_row(0i64), }, Method { which: Builtin::DataSetBigUint64, holder: view_prototype_row(0i64), }, Method { which: Builtin::EncodeURI, holder: global_row(), }, Method { which: Builtin::EncodeURIComponent, holder: global_row(), }, Method { which: Builtin::DecodeURI, holder: global_row(), }, Method { which: Builtin::DecodeURIComponent, holder: global_row(), }, Method { which: Builtin::Escape, holder: global_row(), }, Method { which: Builtin::Unescape, holder: global_row(), }, Method { which: Builtin::RegExpEscape, holder: regexp_row(), }, 
    Method { which: Builtin::DateParse, holder: date_row(), }, Method { which: Builtin::DatePrototypeToString, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeToDateString, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeToTimeString, holder: date_prototype_row(), }, Method { which: Builtin::DatePrototypeToUTCString, holder: date_prototype_row(), }, Method { which: Builtin::AsyncIteratorIdentity, holder: async_iterator_row(), }, Method { which: Builtin::AsyncGeneratorNext, holder: async_generator_row(), }, Method { which: Builtin::AsyncGeneratorReturn, holder: async_generator_row(), }, Method { which: Builtin::AsyncGeneratorThrow, holder: async_generator_row(), }, Method { which: Builtin::PromiseSpecies, holder: promise_row(), }, Method { which: Builtin::ErrorIsError, holder: error_constructor_row(0i64), }, Method { which: Builtin::ErrorStackGet, holder: 4i64, }, Method { which: Builtin::ErrorStackSet, holder: 4i64, }
];
pub const PENDING: [PendingName; 44] = [
    PendingName { holder: 3i64, key: bbp_rt::InlineVec::from_copy_slice(b"toLocaleString"), symbol: -1i64, }, PendingName { holder: 38i64, key: bbp_rt::InlineVec::from_copy_slice(b"constructor"), symbol: -1i64, }, PendingName { holder: 39i64, key: bbp_rt::InlineVec::from_copy_slice(b"constructor"), symbol: -1i64, }, PendingName { holder: 40i64, key: bbp_rt::InlineVec::from_copy_slice(b"constructor"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"constructor"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"drop"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"every"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"filter"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"find"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"flatMap"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"forEach"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"map"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"reduce"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"some"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"take"), symbol: -1i64, }, PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b"toArray"), symbol: -1i64, }, 
    PendingName { holder: 23i64, key: bbp_rt::InlineVec::from_copy_slice(b""), symbol: 4i64, }, PendingName { holder: 24i64, key: bbp_rt::InlineVec::from_copy_slice(b"constructor"), symbol: -1i64, }, PendingName { holder: 14i64, key: bbp_rt::InlineVec::from_copy_slice(b"fromAsync"), symbol: -1i64, }, PendingName { holder: 0i64, key: bbp_rt::InlineVec::from_copy_slice(b"AggregateError"), symbol: -1i64, }, PendingName { holder: 0i64, key: bbp_rt::InlineVec::from_copy_slice(b"Atomics"), symbol: -1i64, }, PendingName { holder: 0i64, key: bbp_rt::InlineVec::from_copy_slice(b"FinalizationRegistry"), symbol: -1i64, }, PendingName { holder: date_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"toLocaleString"), symbol: -1i64, }, PendingName { holder: date_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"toLocaleDateString"), symbol: -1i64, }, PendingName { holder: date_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"toLocaleTimeString"), symbol: -1i64, }, PendingName { holder: 0i64, key: bbp_rt::InlineVec::from_copy_slice(b"Iterator"), symbol: -1i64, }, PendingName { holder: 0i64, key: bbp_rt::InlineVec::from_copy_slice(b"Intl"), symbol: -1i64, }, PendingName { holder: 0i64, key: bbp_rt::InlineVec::from_copy_slice(b"SharedArrayBuffer"), symbol: -1i64, }, PendingName { holder: 0i64, key: bbp_rt::InlineVec::from_copy_slice(b"WeakRef"), symbol: -1i64, }, PendingName { holder: 26i64, key: bbp_rt::InlineVec::from_copy_slice(b"toLocaleString"), symbol: -1i64, }, PendingName { holder: 27i64, key: bbp_rt::InlineVec::from_copy_slice(b"localeCompare"), symbol: -1i64, }, PendingName { holder: regexp_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"compile"), symbol: -1i64, }, 
    PendingName { holder: map_row(), key: bbp_rt::InlineVec::from_copy_slice(b"groupBy"), symbol: -1i64, }, PendingName { holder: map_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"getOrInsert"), symbol: -1i64, }, PendingName { holder: map_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"getOrInsertComputed"), symbol: -1i64, }, PendingName { holder: set_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"isDisjointFrom"), symbol: -1i64, }, PendingName { holder: set_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"isSubsetOf"), symbol: -1i64, }, PendingName { holder: set_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"isSupersetOf"), symbol: -1i64, }, PendingName { holder: set_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"intersection"), symbol: -1i64, }, PendingName { holder: set_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"difference"), symbol: -1i64, }, PendingName { holder: set_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"symmetricDifference"), symbol: -1i64, }, PendingName { holder: set_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"union"), symbol: -1i64, }, PendingName { holder: weak_map_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"getOrInsert"), symbol: -1i64, }, PendingName { holder: weak_map_prototype_row(), key: bbp_rt::InlineVec::from_copy_slice(b"getOrInsertComputed"), symbol: -1i64, }
];
pub const TYPE_NAMES: [Name; 8] = [Name { text: bbp_rt::InlineVec::from_copy_slice(b"undefined"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"object"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"boolean"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"number"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"string"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"symbol"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"bigint"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"function"), }];
pub const RUNTIME_LEAVES: [Leaf; 50] = [
    Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"macroReaderFunction"), which: Builtin::MacroReaderFunction, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"inc"), which: Builtin::Inc, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"mapv"), which: Builtin::Mapv, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"vec"), which: Builtin::Vec, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"into"), which: Builtin::Into, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"sequence"), which: Builtin::Sequence, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"mapSeq"), which: Builtin::MapSeq, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"list"), which: Builtin::List, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"symbol"), which: Builtin::Symbol, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"intrinsicRegExp"), which: Builtin::IntrinsicRegExp, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"gensym"), which: Builtin::Gensym, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"vectorFromArray"), which: Builtin::VectorFromArray, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"listFromArray"), which: Builtin::ListFromArray, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"mapFromArray"), which: Builtin::MapFromArray, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"setFromArray"), which: Builtin::SetFromArray, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"fnRest"), which: Builtin::FnRest, }, 
    Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"nativeCoreBinding"), which: Builtin::NativeCoreBinding, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"atom"), which: Builtin::Atom, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"deref"), which: Builtin::Deref, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"reset"), which: Builtin::Reset, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"swap"), which: Builtin::Swap, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"compareAndSet"), which: Builtin::CompareAndSet, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"swapVals"), which: Builtin::SwapVals, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"resetVals"), which: Builtin::ResetVals, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"volatile"), which: Builtin::Volatile, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"vreset"), which: Builtin::Vreset, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"addWatch"), which: Builtin::AddWatch, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"removeWatch"), which: Builtin::RemoveWatch, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"setValidator"), which: Builtin::SetValidator, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"derefProtocol"), which: Builtin::Deref, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"vresetProtocol"), which: Builtin::Vreset, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"Delay"), which: Builtin::Delay, }, 
    Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"force"), which: Builtin::Force, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"realized"), which: Builtin::Realized, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"isDelay"), which: Builtin::IsDelay, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"nativeConstruct"), which: Builtin::NativeConstruct, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"nativeInterop"), which: Builtin::NativeInterop, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"declarationReceiver"), which: Builtin::DeclarationReceiver, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"exInfo"), which: Builtin::ExInfo, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"exData"), which: Builtin::ExData, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"exMessage"), which: Builtin::ExMessage, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"exCause"), which: Builtin::ExCause, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"getIn"), which: Builtin::GetIn, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"ExceptionInfo"), which: Builtin::ExceptionInfo, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"isInstance"), which: Builtin::IsInstance, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"str"), which: Builtin::Str, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"prStr"), which: Builtin::PrStr, }, Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"identical"), which: Builtin::Identical, }, 
    Leaf { core: true, key: bbp_rt::InlineVec::from_copy_slice(b"range"), which: Builtin::Range, }, Leaf { core: false, key: bbp_rt::InlineVec::from_copy_slice(b"nativeType"), which: Builtin::NativeType, }
];
pub const COPIED_ERROR_FIELDS: [Name; 7] = [Name { text: bbp_rt::InlineVec::from_copy_slice(b"name"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"description"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"number"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"fileName"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"lineNumber"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"columnNumber"), }, Name { text: bbp_rt::InlineVec::from_copy_slice(b"stack"), }];

#[inline(always)]
pub const fn symbol_row() -> i64 {
    return (fixed_rows()).wrapping_add(10i64);
}

#[inline(always)]
pub const fn fixed_rows() -> i64 {
    return (async_generator_row()).wrapping_add(1i64);
}

#[inline(always)]
pub const fn async_generator_row() -> i64 {
    return (async_iterator_row()).wrapping_add(1i64);
}

#[inline(always)]
pub const fn async_iterator_row() -> i64 {
    return view_prototype_row(12i64);
}

#[inline(always)]
pub const fn view_prototype_row(t: i64) -> i64 {
    return (57i64).wrapping_add(t);
}

#[inline(always)]
pub const fn proxy_row() -> i64 {
    return (fixed_rows()).wrapping_add(34i64);
}

#[inline(always)]
pub const fn math_row() -> i64 {
    return 42i64;
}

#[inline(always)]
pub const fn regexp_prototype_row() -> i64 {
    return 43i64;
}

#[inline(always)]
pub const fn regexp_row() -> i64 {
    return (fixed_rows()).wrapping_add(132i64);
}

#[inline(always)]
pub const fn map_prototype_row() -> i64 {
    return 45i64;
}

#[inline(always)]
pub const fn map_row() -> i64 {
    return (fixed_rows()).wrapping_add(151i64);
}

#[inline(always)]
pub const fn set_prototype_row() -> i64 {
    return 46i64;
}

#[inline(always)]
pub const fn set_row() -> i64 {
    return (fixed_rows()).wrapping_add(159i64);
}

#[inline(always)]
pub const fn map_iterator_prototype_row() -> i64 {
    return 47i64;
}

#[inline(always)]
pub const fn set_iterator_prototype_row() -> i64 {
    return 48i64;
}

#[inline(always)]
pub const fn wrapper_prototype_row(t: i64) -> i64 {
    return (26i64).wrapping_add(t);
}

#[inline(always)]
pub const fn weak_map_prototype_row() -> i64 {
    return 49i64;
}

#[inline(always)]
pub const fn weak_set_prototype_row() -> i64 {
    return 50i64;
}

#[inline(always)]
pub const fn regexp_string_iterator_prototype_row() -> i64 {
    return 51i64;
}

#[inline(always)]
pub const fn date_row() -> i64 {
    return (fixed_rows()).wrapping_add(269i64);
}

#[inline(always)]
pub const fn date_prototype_row() -> i64 {
    return 52i64;
}

#[inline(always)]
pub const fn json_row() -> i64 {
    return 53i64;
}

#[inline(always)]
pub const fn global_row() -> i64 {
    return 0i64;
}

#[inline(always)]
pub const fn promise_row() -> i64 {
    return (fixed_rows()).wrapping_add(313i64);
}

#[inline(always)]
pub const fn promise_prototype_row() -> i64 {
    return 25i64;
}

#[inline(always)]
pub const fn bigint_row() -> i64 {
    return (fixed_rows()).wrapping_add(325i64);
}

#[inline(always)]
pub const fn bigint_prototype_row() -> i64 {
    return 54i64;
}

#[inline(always)]
pub const fn buffer_row() -> i64 {
    return (fixed_rows()).wrapping_add(331i64);
}

#[inline(always)]
pub const fn buffer_prototype_row() -> i64 {
    return 55i64;
}

#[inline(always)]
pub const fn typed_prototype_row() -> i64 {
    return 56i64;
}

pub fn build_realm(heap: &mut crate::source_vm::Heap) -> bool {
    if ((((heap.nodes).len() as i64) != 0i64) || (((heap.accessors).len() as i64) != 0i64)) {
        heap.fault = crate::source_vm::Fault::InvalidState;
        return false;
    }
    if ({ let _a0 = crate::source_vm::Pair { get: crate::value::js_undefined(), set: crate::value::js_undefined(), }; crate::source_vm::add_accessor(heap, _a0) } != 0i64) {
        return false;
    }
    let mut empty: crate::value::Value = crate::source_vm::key_named(heap, b"" as &[u8]);
    if (heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let mut rows: bbp_rt::ArenaVec<crate::source_vm::Node> = bbp_rt::ArenaVec::new();
    { let _pv1 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv1) };
    { let _pv2 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::NodeLink::Null); (rows).push(_pv2) };
    { let _pv3 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code(Builtin::FunctionPrototype), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv3) };
    { let _pv4 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv4) };
    for t in 0i64..(8i64) {
        { let _pv5 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(if (t == 0i64) {
            object_prototype_row()
        } else { error_prototype_row(0i64) })); (rows).push(_pv5) };
    }
    { let _pv6 = crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code(Builtin::Object), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv6) };
    { let _pv7 = crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code(Builtin::Function), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv7) };
    { let _pv8 = crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code(Builtin::Array), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv8) };
    for (_i9, &b) in (ERROR_BUILTINS)[..].iter().enumerate() {
        let t: i64 = _i9 as i64;
        { let _pv10 = if (t == 0i64) {
            crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code(b), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }
        } else { crate::source_vm::with_parent(crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code(b), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(error_constructor_row(0i64))) }; (rows).push(_pv10) };
    }
    { let _pv11 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv11) };
    { let _pv12 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(iterator_prototype_row())); (rows).push(_pv12) };
    { let _pv13 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv13) };
    let mut wrapped: [crate::value::Value; 3] = [crate::value::number(0.0f64), empty, crate::value::boolean(false)];
    for &v in (wrapped)[..].iter() {
        { let _pv14 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 22i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: v, namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv14) };
    }
    for &b in (WRAPPER_BUILTINS)[..].iter() {
        { let _pv15 = crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code(b), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv15) };
    }
    { let _pv16 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(iterator_prototype_row())); (rows).push(_pv16) };
    { let _pv17 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(iterator_prototype_row())); (rows).push(_pv17) };
    { let _pv18 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv18) };
    { let _pv19 = crate::source_vm::Node { kind: 14i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv19) };
    { let _pv20 = crate::source_vm::Node { kind: 14i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv20) };
    { let _pv21 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::NodeLink::Null); (rows).push(_pv21) };
    for k in 0i64..(3i64) {
        { let _pv22 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(function_prototype_row())); (rows).push(_pv22) };
    }
    { let _pv23 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv23) };
    { let _pv24 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv24) };
    { let _pv25 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv25) };
    { let _pv26 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::NodeLink::Null); (rows).push(_pv26) };
    { let _pv27 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv27) };
    { let _pv28 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv28) };
    { let _pv29 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(iterator_prototype_row())); (rows).push(_pv29) };
    { let _pv30 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(iterator_prototype_row())); (rows).push(_pv30) };
    { let _pv31 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv31) };
    { let _pv32 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv32) };
    { let _pv33 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(iterator_prototype_row())); (rows).push(_pv33) };
    { let _pv34 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv34) };
    { let _pv35 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv35) };
    { let _pv36 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv36) };
    { let _pv37 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv37) };
    { let _pv38 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv38) };
    for t in 0i64..(12i64) {
        { let _pv39 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(if (t == 0i64) {
            object_prototype_row()
        } else { typed_prototype_row() })); (rows).push(_pv39) };
    }
    { let _pv40 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(object_prototype_row())); (rows).push(_pv40) };
    { let _pv41 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(async_iterator_row())); (rows).push(_pv41) };
    bbp_rt::goose_assert((((rows).len() as i64) == fixed_rows()), 1417);
    for &m in (REALM_FUNCTIONS)[..].iter() {
        { let _pv42 = crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code(m.which), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv42) };
    }
    { let _pv43 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(error_prototype_row(0i64))); (rows).push(_pv43) };
    { let _pv44 = crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code(Builtin::ExceptionInfo), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv44) };
    { let _pv45 = crate::source_vm::Node { kind: 4i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code(Builtin::ExceptionInfoPrototypeToString), length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv45) };
    for k in (5i64)..(9i64) {
        { let _pv46 = crate::source_vm::Node { kind: ((k) as i8), flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; (rows).push(_pv46) };
    }
    if (!({ let _a47 = ((rows).len() as i64); crate::source_vm::charge(heap, _a47) }) || ({ let _a48 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::add_nodes(heap, &(rows)[..], 0i64, _a48) } != 0i64)) {
        if (heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::memory(heap);
        }
        return false;
    }
    heap.global = crate::value::object(global_row());
    for o in 0i64..(((rows).len() as i64)) {
        if ((rows[(o) as usize].kind == 4i8) && !(builtin_metadata(heap, o))) {
            return false;
        }
    }
    let mut pairs: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::from_slice(&[object_constructor_row(), object_prototype_row(), function_constructor_row(), function_prototype_row(), array_constructor_row(), array_prototype_row()]);
    let mut i: i64 = 0i64;
    while (i < ((pairs).len() as i64)) {
        if !({ let _a49 = bbp_rt::idx_nobc(&(pairs)[..], (i) as usize); let _a50 = pairs[((i).wrapping_add(1i64)) as usize]; link_constructor(heap, _a49, _a50) }) {
            return false;
        }
        i = (i).wrapping_add(2i64);
    }
    for t in 0i64..(3i64) {
        if !({ let _a51 = wrapper_constructor_row(t); let _a52 = wrapper_prototype_row(t); link_constructor(heap, _a51, _a52) }) {
            return false;
        }
    }
    for t in 0i64..(8i64) {
        let mut p: i64 = error_prototype_row(t);
        if ((!({ let _a53 = error_constructor_row(t); link_constructor(heap, _a53, p) }) || !({ let _a54 = crate::source_vm::key_named(heap, &(ERROR_NAMES[(t) as usize].text)[..]); let _a55 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, p, b"name" as &[u8], _a54, _a55) })) || !({ let _a56 = crate::source_vm::key_named(heap, b"" as &[u8]); let _a57 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, p, b"message" as &[u8], _a56, _a57) })) {
            return false;
        }
    }
    let mut thrower_pair: crate::value::Value = crate::value::js_undefined();
    for (_i58, &m) in (REALM_FUNCTIONS)[..].iter().enumerate() {
        let j: i64 = _i58 as i64;
        if (m.which == Builtin::AsyncIteratorIdentity) {
            if !({ let _a59 = m.holder; let _a60 = crate::value::symbol_value(1i64); let _a61 = crate::value::object((fixed_rows()).wrapping_add(j)); let _a62 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, _a59, _a60, _a61, _a62) }) {
                return false;
            }
            continue;
        }
        if ((m.which == Builtin::IteratorPrototypeIterator) || (m.which == Builtin::StringPrototypeIterator)) {
            if !({ let _a63 = m.holder; let _a64 = crate::value::symbol_value(0i64); let _a65 = crate::value::object((fixed_rows()).wrapping_add(j)); let _a66 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, _a63, _a64, _a65, _a66) }) {
                return false;
            }
            continue;
        }
        if (m.which == Builtin::FunctionPrototypeHasInstance) {
            if !({ let _a67 = m.holder; let _a68 = crate::value::symbol_value(3i64); let _a69 = crate::value::object((fixed_rows()).wrapping_add(j)); crate::source_vm::add_own(heap, _a67, _a68, _a69, 0u8) }) {
                return false;
            }
            continue;
        }
        if (m.which == Builtin::ThrowTypeError) {
            let mut thrower: crate::value::Value = crate::value::object((fixed_rows()).wrapping_add(j));
            let mut a: i64 = { let _a70 = crate::source_vm::Pair { get: thrower, set: thrower, }; crate::source_vm::add_accessor(heap, _a70) };
            if (a < 0i64) {
                if (heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::memory(heap);
                }
                return false;
            }
            thrower_pair = crate::value::accessor_value(((((a) as u32)) as i64));
            let mut names: [Name; 2] = [Name { text: bbp_rt::InlineVec::from_slice(b"caller"), }, Name { text: bbp_rt::InlineVec::from_slice(b"arguments"), }];
            for &n in (names)[..].iter() {
                let mut k: crate::value::Value = crate::source_vm::key_named(heap, &(n.text)[..]);
                if ((heap.fault != crate::source_vm::Fault::None) || !({ let _a71 = m.holder; let _a72 = crate::value::accessor_value(((((a) as u32)) as i64)); let _a73 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a71, k, _a72, _a73) })) {
                    return false;
                }
            }
            continue;
        }
        if (m.which == Builtin::ErrorStackSet) {
            continue;
        }
        if (m.which == Builtin::ErrorStackGet) {
            let mut a: i64 = { let _a107 = crate::source_vm::Pair { get: crate::value::object((fixed_rows()).wrapping_add(j)), set: crate::value::object(((fixed_rows()).wrapping_add(j)).wrapping_add(1i64)), }; crate::source_vm::add_accessor(heap, _a107) };
            if (a < 0i64) {
                if (heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::memory(heap);
                }
                return false;
            }
            if (a != error_stack_pair()) {
                heap.fault = crate::source_vm::Fault::InvalidState;
                return false;
            }
            continue;
        }
        if (m.which == Builtin::ObjectPrototypeProtoSetter) {
            continue;
        }
        if ((m.which == Builtin::SymbolPrototypeToPrimitive) || (m.which == Builtin::DatePrototypeToPrimitive)) {
            if !({ let _a74 = m.holder; let _a75 = crate::value::symbol_value(2i64); let _a76 = crate::value::object((fixed_rows()).wrapping_add(j)); let _a77 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a74, _a75, _a76, _a77) }) {
                return false;
            }
            continue;
        }
        if (m.which == Builtin::RegExpPrototypeMatch) {
            if !({ let _a78 = m.holder; let _a79 = crate::value::symbol_value(10i64); let _a80 = crate::value::object((fixed_rows()).wrapping_add(j)); let _a81 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, _a78, _a79, _a80, _a81) }) {
                return false;
            }
            continue;
        }
        if (m.which == Builtin::RegExpPrototypeReplace) {
            if !({ let _a82 = m.holder; let _a83 = crate::value::symbol_value(13i64); let _a84 = crate::value::object((fixed_rows()).wrapping_add(j)); let _a85 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, _a82, _a83, _a84, _a85) }) {
                return false;
            }
            continue;
        }
        if (((m.which == Builtin::RegExpPrototypeMatchAll) || (m.which == Builtin::RegExpPrototypeSearch)) || (m.which == Builtin::RegExpPrototypeSplit)) {
            let mut s: i64 = if (m.which == Builtin::RegExpPrototypeMatchAll) {
                11i64
            } else if (m.which == Builtin::RegExpPrototypeSearch) {
                12i64
            } else { 14i64 };
            if !({ let _a86 = m.holder; let _a87 = crate::value::symbol_value(((((s) as u32)) as i64)); let _a88 = crate::value::object((fixed_rows()).wrapping_add(j)); let _a89 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, _a86, _a87, _a88, _a89) }) {
                return false;
            }
            continue;
        }
        if (m.which == Builtin::SymbolPrototypeDescription) {
            let mut a: i64 = { let _a90 = crate::source_vm::Pair { get: crate::value::object((fixed_rows()).wrapping_add(j)), set: crate::value::js_undefined(), }; crate::source_vm::add_accessor(heap, _a90) };
            if (a < 0i64) {
                if (heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::memory(heap);
                }
                return false;
            }
            let mut k: crate::value::Value = crate::source_vm::key_named(heap, b"description" as &[u8]);
            if ((heap.fault != crate::source_vm::Fault::None) || !({ let _a91 = m.holder; let _a92 = crate::value::accessor_value(((((a) as u32)) as i64)); let _a93 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a91, k, _a92, _a93) })) {
                return false;
            }
            continue;
        }
        if (crate::regexp_object::regexp_accessor(m.which) || crate::buffers::binary_accessor(m.which)) {
            let mut a: i64 = { let _a94 = crate::source_vm::Pair { get: crate::value::object((fixed_rows()).wrapping_add(j)), set: crate::value::js_undefined(), }; crate::source_vm::add_accessor(heap, _a94) };
            if (a < 0i64) {
                if (heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::memory(heap);
                }
                return false;
            }
            let mut k: crate::value::Value = if (m.which == Builtin::RegExpSpecies) {
                crate::value::symbol_value(8i64)
            } else { crate::source_vm::key_named(heap, &(BUILTINS[(code(m.which)) as usize].name)[(4i64) as usize..]) };
            if ((heap.fault != crate::source_vm::Fault::None) || !({ let _a95 = m.holder; let _a96 = crate::value::accessor_value(((((a) as u32)) as i64)); let _a97 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a95, k, _a96, _a97) })) {
                return false;
            }
            continue;
        }
        if ((m.which == Builtin::ArraySpecies) || (m.which == Builtin::PromiseSpecies)) {
            let mut a: i64 = { let _a98 = crate::source_vm::Pair { get: crate::value::object((fixed_rows()).wrapping_add(j)), set: crate::value::js_undefined(), }; crate::source_vm::add_accessor(heap, _a98) };
            if (a < 0i64) {
                if (heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::memory(heap);
                }
                return false;
            }
            if !({ let _a99 = m.holder; let _a100 = crate::value::symbol_value(8i64); let _a101 = crate::value::accessor_value(((((a) as u32)) as i64)); let _a102 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a99, _a100, _a101, _a102) }) {
                return false;
            }
            continue;
        }
        if crate::collections::collection_accessor(m.which) {
            let mut a: i64 = { let _a103 = crate::source_vm::Pair { get: crate::value::object((fixed_rows()).wrapping_add(j)), set: crate::value::js_undefined(), }; crate::source_vm::add_accessor(heap, _a103) };
            if (a < 0i64) {
                if (heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::memory(heap);
                }
                return false;
            }
            let mut k: crate::value::Value = if ((m.which == Builtin::MapSpecies) || (m.which == Builtin::SetSpecies)) {
                crate::value::symbol_value(8i64)
            } else { crate::source_vm::key_named(heap, b"size" as &[u8]) };
            if ((heap.fault != crate::source_vm::Fault::None) || !({ let _a104 = m.holder; let _a105 = crate::value::accessor_value(((((a) as u32)) as i64)); let _a106 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a104, k, _a105, _a106) })) {
                return false;
            }
            continue;
        }
        if (m.which == Builtin::ObjectPrototypeProtoGetter) {
            let mut a: i64 = { let _a107 = crate::source_vm::Pair { get: crate::value::object((fixed_rows()).wrapping_add(j)), set: crate::value::object(((fixed_rows()).wrapping_add(j)).wrapping_add(1i64)), }; crate::source_vm::add_accessor(heap, _a107) };
            if (a < 0i64) {
                if (heap.fault == crate::source_vm::Fault::None) {
                    crate::source_vm::memory(heap);
                }
                return false;
            }
            if (a != proto_pair()) {
                heap.fault = crate::source_vm::Fault::InvalidState;
                return false;
            }
            let mut k: crate::value::Value = crate::source_vm::key_named(heap, b"__proto__" as &[u8]);
            if ((heap.fault != crate::source_vm::Fault::None) || !({ let _a108 = m.holder; let _a109 = crate::value::accessor_value(((((a) as u32)) as i64)); let _a110 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a108, k, _a109, _a110) })) {
                return false;
            }
            continue;
        }
        if !({ let _a111 = m.holder; let _a112 = crate::value::object((fixed_rows()).wrapping_add(j)); let _a113 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a111, &(BUILTINS[(code(m.which)) as usize].name)[..], _a112, _a113) }) {
            return false;
        }
        if (m.which == Builtin::FunctionPrototypeCall) {
            heap.call_method = crate::value::object((fixed_rows()).wrapping_add(j));
        }
        if ((m.which == Builtin::ArrayPrototypeValues) && !({ let _a114 = m.holder; let _a115 = crate::value::symbol_value(0i64); let _a116 = crate::value::object((fixed_rows()).wrapping_add(j)); let _a117 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, _a114, _a115, _a116, _a117) })) {
            return false;
        }
        if (((m.which == Builtin::ParseInt) || (m.which == Builtin::ParseFloat)) && !({ let _a118 = wrapper_constructor_row(0i64); let _a119 = crate::value::object((fixed_rows()).wrapping_add(j)); let _a120 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a118, &(BUILTINS[(code(m.which)) as usize].name)[..], _a119, _a120) })) {
            return false;
        }
    }
    for &c in (NUMBER_CONSTANTS)[..].iter() {
        if !({ let _a121 = wrapper_constructor_row(0i64); let _a122 = crate::value::number(c.value); realm_value(heap, _a121, &(c.name.text)[..], _a122, 0u8) }) {
            return false;
        }
    }
    let mut callee: crate::value::Value = crate::source_vm::key_named(heap, b"callee" as &[u8]);
    let mut length: crate::value::Value = crate::source_vm::key_named(heap, b"length" as &[u8]);
    if ((heap.fault != crate::source_vm::Fault::None) || !(crate::value::is_accessor(thrower_pair))) {
        if (heap.fault == crate::source_vm::Fault::None) {
            heap.fault = crate::source_vm::Fault::InvalidState;
        }
        return false;
    }
    for &mapped in ([false, true])[..].iter() {
        let mut t: i64 = arguments_template_row(mapped);
        if (!({ let _a123 = crate::value::number(0.0f64); let _a124 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, t, length, _a123, _a124) }) || !({ let _a125 = crate::value::symbol_value(0i64); let _a126 = crate::value::object(realm_function_row(Builtin::ArrayPrototypeValues)); let _a127 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, t, _a125, _a126, _a127) })) {
            return false;
        }
        if !({ let _a128 = if mapped {
            crate::value::js_undefined()
        } else { thrower_pair }; let _a129 = if mapped {
            (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable())
        } else { 0u8 }; crate::source_vm::add_own(heap, t, callee, _a128, _a129) }) {
            return false;
        }
    }
    for &n in (UNSCOPABLE_NAMES)[..].iter() {
        if !({ let _a130 = array_unscopables_row(); let _a131 = crate::value::boolean(true); let _a132 = ((crate::source_vm::attr_writable() | crate::source_vm::attr_enumerable()) | crate::source_vm::attr_configurable()); realm_value(heap, _a130, &(n.text)[..], _a131, _a132) }) {
            return false;
        }
    }
    if !({ let _a133 = array_prototype_row(); let _a134 = crate::value::symbol_value(7i64); let _a135 = crate::value::object(array_unscopables_row()); let _a136 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a133, _a134, _a135, _a136) }) {
        return false;
    }
    if !({ let _a137 = date_prototype_row(); let _a138 = crate::value::object(realm_function_row(Builtin::DatePrototypeToUTCString)); let _a139 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a137, b"toGMTString" as &[u8], _a138, _a139) }) {
        return false;
    }
    if (!({ let _a140 = wrapper_prototype_row(1i64); let _a141 = crate::value::object(realm_function_row(Builtin::StringPrototypeTrimStart)); let _a142 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a140, b"trimLeft" as &[u8], _a141, _a142) }) || !({ let _a143 = wrapper_prototype_row(1i64); let _a144 = crate::value::object(realm_function_row(Builtin::StringPrototypeTrimEnd)); let _a145 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a143, b"trimRight" as &[u8], _a144, _a145) })) {
        return false;
    }
    if ((((!({ let _a146 = map_prototype_row(); let _a147 = crate::value::symbol_value(0i64); let _a148 = crate::value::object(realm_function_row(Builtin::MapPrototypeEntries)); let _a149 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, _a146, _a147, _a148, _a149) }) || !({ let _a150 = set_prototype_row(); let _a151 = crate::value::symbol_value(0i64); let _a152 = crate::value::object(realm_function_row(Builtin::SetPrototypeValues)); let _a153 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, _a150, _a151, _a152, _a153) })) || !({ let _a154 = set_prototype_row(); let _a155 = crate::source_vm::key_named(heap, b"keys" as &[u8]); let _a156 = crate::value::object(realm_function_row(Builtin::SetPrototypeValues)); let _a157 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, _a154, _a155, _a156, _a157) })) || !({ let _a158 = map_iterator_prototype_row(); let _a159 = crate::value::symbol_value(4i64); let _a160 = crate::source_vm::key_named(heap, b"Map Iterator" as &[u8]); let _a161 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a158, _a159, _a160, _a161) })) || !({ let _a162 = set_iterator_prototype_row(); let _a163 = crate::value::symbol_value(4i64); let _a164 = crate::source_vm::key_named(heap, b"Set Iterator" as &[u8]); let _a165 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a162, _a163, _a164, _a165) })) {
        return false;
    }
    if !({ let _a166 = regexp_string_iterator_prototype_row(); let _a167 = crate::value::symbol_value(4i64); let _a168 = crate::source_vm::key_named(heap, b"RegExp String Iterator" as &[u8]); let _a169 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a166, _a167, _a168, _a169) }) {
        return false;
    }
    if (!({ let _a170 = array_iterator_prototype_row(); let _a171 = crate::value::symbol_value(4i64); let _a172 = crate::source_vm::key_named(heap, b"Array Iterator" as &[u8]); let _a173 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a170, _a171, _a172, _a173) }) || !({ let _a174 = string_iterator_prototype_row(); let _a175 = crate::value::symbol_value(4i64); let _a176 = crate::source_vm::key_named(heap, b"String Iterator" as &[u8]); let _a177 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a174, _a175, _a176, _a177) })) {
        return false;
    }
    if (!({ let _a178 = generator_prototype_row(); let _a179 = crate::value::symbol_value(4i64); let _a180 = crate::source_vm::key_named(heap, b"Generator" as &[u8]); let _a181 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a178, _a179, _a180, _a181) }) || !({ let _a182 = promise_prototype_row(); let _a183 = crate::value::symbol_value(4i64); let _a184 = crate::source_vm::key_named(heap, b"Promise" as &[u8]); let _a185 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a182, _a183, _a184, _a185) })) {
        return false;
    }
    for (_i186, &t) in (FUNCTION_KIND_TAGS)[..].iter().enumerate() {
        let k: i64 = _i186 as i64;
        if !({ let _a187 = function_kind_prototype_row(k); let _a188 = crate::value::symbol_value(4i64); let _a189 = crate::source_vm::key_named(heap, &(t.text)[..]); let _a190 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a187, _a188, _a189, _a190) }) {
            return false;
        }
    }
    if !({ let _a191 = function_kind_prototype_row(0i64); let _a192 = crate::value::object(generator_prototype_row()); let _a193 = crate::source_vm::attr_configurable(); realm_value(heap, _a191, b"prototype" as &[u8], _a192, _a193) }) {
        return false;
    }
    let mut async_fn: i64 = function_kind_prototype_row(2i64);
    if ((!({ let _a194 = crate::value::object(async_generator_row()); let _a195 = crate::source_vm::attr_configurable(); realm_value(heap, async_fn, b"prototype" as &[u8], _a194, _a195) }) || !({ let _a196 = async_generator_row(); let _a197 = crate::value::object(async_fn); let _a198 = crate::source_vm::attr_configurable(); realm_value(heap, _a196, b"constructor" as &[u8], _a197, _a198) })) || !({ let _a199 = async_generator_row(); let _a200 = crate::value::symbol_value(4i64); let _a201 = crate::source_vm::key_named(heap, b"AsyncGenerator" as &[u8]); let _a202 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a199, _a200, _a201, _a202) })) {
        return false;
    }
    if !({ let _a203 = reflect_row(); let _a204 = crate::value::symbol_value(4i64); let _a205 = crate::source_vm::key_named(heap, b"Reflect" as &[u8]); let _a206 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a203, _a204, _a205, _a206) }) {
        return false;
    }
    if !({ let _a207 = math_row(); let _a208 = crate::value::symbol_value(4i64); let _a209 = crate::source_vm::key_named(heap, b"Math" as &[u8]); let _a210 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a207, _a208, _a209, _a210) }) {
        return false;
    }
    if !({ let _a211 = json_row(); let _a212 = crate::value::symbol_value(4i64); let _a213 = crate::source_vm::key_named(heap, b"JSON" as &[u8]); let _a214 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a211, _a212, _a213, _a214) }) {
        return false;
    }
    for &c in (MATH_CONSTANTS)[..].iter() {
        if !({ let _a215 = math_row(); let _a216 = crate::value::number(c.value); realm_value(heap, _a215, &(c.name.text)[..], _a216, 0u8) }) {
            return false;
        }
    }
    if !(crate::buffers::link_buffers(heap)) {
        return false;
    }
    bbp_rt::goose_assert((REALM_FUNCTIONS[((bigint_row()).wrapping_sub(fixed_rows())) as usize].which == Builtin::BigIntFunction), 1586);
    if (!({ let _a217 = bigint_row(); let _a218 = bigint_prototype_row(); link_constructor(heap, _a217, _a218) }) || !({ let _a219 = bigint_prototype_row(); let _a220 = crate::value::symbol_value(4i64); let _a221 = crate::source_vm::key_named(heap, b"BigInt" as &[u8]); let _a222 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a219, _a220, _a221, _a222) })) {
        return false;
    }
    if (!({ let _a223 = symbol_row(); let _a224 = symbol_prototype_row(); link_constructor(heap, _a223, _a224) }) || !({ let _a225 = symbol_prototype_row(); let _a226 = crate::value::symbol_value(4i64); let _a227 = crate::source_vm::key_named(heap, b"Symbol" as &[u8]); let _a228 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a225, _a226, _a227, _a228) })) {
        return false;
    }
    bbp_rt::goose_assert(((REALM_FUNCTIONS[((symbol_row()).wrapping_sub(fixed_rows())) as usize].which == Builtin::SymbolFunction) && (REALM_FUNCTIONS[((realm_function_row(Builtin::SymbolFor)).wrapping_sub(fixed_rows())) as usize].holder == symbol_row())), 1592);
    bbp_rt::goose_assert(((REALM_FUNCTIONS[((proxy_row()).wrapping_sub(fixed_rows())) as usize].which == Builtin::Proxy) && (REALM_FUNCTIONS[((realm_function_row(Builtin::ProxyRevocable)).wrapping_sub(fixed_rows())) as usize].holder == proxy_row())), 1593);
    bbp_rt::goose_assert((REALM_FUNCTIONS[((regexp_row()).wrapping_sub(fixed_rows())) as usize].which == Builtin::RegExp), 1596);
    if (!({ let _a229 = regexp_row(); let _a230 = regexp_prototype_row(); link_constructor(heap, _a229, _a230) }) || !({ let _a231 = regexp_template_row(); let _a232 = crate::value::number(0.0f64); let _a233 = crate::source_vm::attr_writable(); realm_value(heap, _a231, b"lastIndex" as &[u8], _a232, _a233) })) {
        return false;
    }
    bbp_rt::goose_assert(((REALM_FUNCTIONS[((map_row()).wrapping_sub(fixed_rows())) as usize].which == Builtin::Map) && (REALM_FUNCTIONS[((set_row()).wrapping_sub(fixed_rows())) as usize].which == Builtin::Set)), 1601);
    if (!({ let _a234 = map_row(); let _a235 = map_prototype_row(); link_constructor(heap, _a234, _a235) }) || !({ let _a236 = set_row(); let _a237 = set_prototype_row(); link_constructor(heap, _a236, _a237) })) {
        return false;
    }
    if (!({ let _a238 = map_prototype_row(); let _a239 = crate::value::symbol_value(4i64); let _a240 = crate::source_vm::key_named(heap, b"Map" as &[u8]); let _a241 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a238, _a239, _a240, _a241) }) || !({ let _a242 = set_prototype_row(); let _a243 = crate::value::symbol_value(4i64); let _a244 = crate::source_vm::key_named(heap, b"Set" as &[u8]); let _a245 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a242, _a243, _a244, _a245) })) {
        return false;
    }
    bbp_rt::goose_assert(((REALM_FUNCTIONS[((weak_map_row()).wrapping_sub(fixed_rows())) as usize].which == Builtin::WeakMap) && (REALM_FUNCTIONS[((weak_set_row()).wrapping_sub(fixed_rows())) as usize].which == Builtin::WeakSet)), 1607);
    if (!({ let _a246 = weak_map_row(); let _a247 = weak_map_prototype_row(); link_constructor(heap, _a246, _a247) }) || !({ let _a248 = weak_set_row(); let _a249 = weak_set_prototype_row(); link_constructor(heap, _a248, _a249) })) {
        return false;
    }
    if (!({ let _a250 = weak_map_prototype_row(); let _a251 = crate::value::symbol_value(4i64); let _a252 = crate::source_vm::key_named(heap, b"WeakMap" as &[u8]); let _a253 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a250, _a251, _a252, _a253) }) || !({ let _a254 = weak_set_prototype_row(); let _a255 = crate::value::symbol_value(4i64); let _a256 = crate::source_vm::key_named(heap, b"WeakSet" as &[u8]); let _a257 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a254, _a255, _a256, _a257) })) {
        return false;
    }
    bbp_rt::goose_assert((REALM_FUNCTIONS[((promise_row()).wrapping_sub(fixed_rows())) as usize].which == Builtin::Promise), 1611);
    if !({ let _a258 = promise_row(); let _a259 = promise_prototype_row(); link_constructor(heap, _a258, _a259) }) {
        return false;
    }
    bbp_rt::goose_assert((REALM_FUNCTIONS[((date_row()).wrapping_sub(fixed_rows())) as usize].which == Builtin::Date), 1613);
    if !({ let _a260 = date_row(); let _a261 = date_prototype_row(); link_constructor(heap, _a260, _a261) }) {
        return false;
    }
    let mut s: i64 = 0i64;
    while (((crate::export_schema::export_well_known_symbol(s)).len() as i64) > 0i64) {
        if !({ let _a262 = symbol_row(); let _a263 = crate::value::symbol_value(((((s) as u32)) as i64)); realm_value(heap, _a262, crate::export_schema::export_well_known_symbol(s), _a263, 0u8) }) {
            return false;
        }
        s = (s).wrapping_add(1i64);
    }
    if !({ let _a264 = global_row(); let _a265 = heap.global; let _a266 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a264, b"globalThis" as &[u8], _a265, _a266) }) {
        return false;
    }
    let mut globals: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::from_slice(&[object_constructor_row(), function_constructor_row(), array_constructor_row(), wrapper_constructor_row(0i64), wrapper_constructor_row(1i64), wrapper_constructor_row(2i64)]);
    for &o in (globals)[..].iter() {
        if !({ let _a267 = global_row(); let _a268 = crate::value::object(o); let _a269 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a267, &(BUILTINS[(crate::source_vm::node(&*(heap), o).function) as usize].name)[..], _a268, _a269) }) {
            return false;
        }
    }
    if !({ let _a270 = global_row(); let _a271 = crate::value::object(json_row()); let _a272 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a270, b"JSON" as &[u8], _a271, _a272) }) {
        return false;
    }
    if (!({ let _a273 = global_row(); let _a274 = crate::value::object(reflect_row()); let _a275 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a273, b"Reflect" as &[u8], _a274, _a275) }) || !({ let _a276 = global_row(); let _a277 = crate::value::object(math_row()); let _a278 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a276, b"Math" as &[u8], _a277, _a278) })) {
        return false;
    }
    for t in 0i64..(8i64) {
        if !({ let _a279 = global_row(); let _a280 = crate::value::object(error_constructor_row(t)); let _a281 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, _a279, &(ERROR_NAMES[(t) as usize].text)[..], _a280, _a281) }) {
            return false;
        }
    }
    if ((!({ let _a282 = global_row(); let _a283 = crate::value::number(f64::NAN); realm_value(heap, _a282, b"NaN" as &[u8], _a283, 0u8) }) || !({ let _a284 = global_row(); let _a285 = crate::value::number(f64::INFINITY); realm_value(heap, _a284, b"Infinity" as &[u8], _a285, 0u8) })) || !({ let _a286 = global_row(); let _a287 = crate::value::js_undefined(); realm_value(heap, _a286, b"undefined" as &[u8], _a287, 0u8) })) {
        return false;
    }
    for &p in (PENDING)[..].iter() {
        let mut k: crate::value::Value = if (p.symbol >= 0i64) {
            crate::value::symbol_value(((((p.symbol) as u32)) as i64))
        } else { crate::source_vm::key_named(heap, &(p.key)[..]) };
        if ((heap.fault != crate::source_vm::Fault::None) || !({ let _a288 = p.holder; let _a289 = pending(); let _a290 = crate::source_vm::attr_configurable(); crate::source_vm::add_own(heap, _a288, k, _a289, _a290) })) {
            return false;
        }
    }
    let mut ei: i64 = exception_info_constructor_row();
    let mut eip: i64 = exception_info_prototype_row();
    if (!({ let _a291 = crate::value::object(eip); let _a292 = crate::source_vm::attr_writable(); realm_value(heap, ei, b"prototype" as &[u8], _a291, _a292) }) || !({ let _a293 = crate::value::object(ei); let _a294 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, eip, b"constructor" as &[u8], _a293, _a294) })) {
        return false;
    }
    if !({ let _a295 = crate::value::object(exception_info_to_string_row()); let _a296 = ((crate::source_vm::attr_writable() | crate::source_vm::attr_enumerable()) | crate::source_vm::attr_configurable()); realm_value(heap, eip, b"toString" as &[u8], _a295, _a296) }) {
        return false;
    }
    for &n in (TYPE_NAMES)[..].iter() {
        crate::source_vm::key_named(heap, &(n.text)[..]);
    }
    if (heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    bbp_rt::goose_assert((((heap.nodes).len() as i64) == realm_nodes()), 1637);
    return compact_realm_slots(heap);
}

pub fn code(mut b: Builtin) -> u32 {
    for (_i0, &e) in (BUILTINS)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if (e.which == b) {
            return ((i) as u32);
        }
    }
    bbp_rt::goose_abort(&(b"builtin is not in BUILTINS" as &[u8])[..]);
}

#[inline(always)]
pub const fn object_prototype_row() -> i64 {
    return 1i64;
}

#[inline(always)]
pub const fn error_prototype_row(t: i64) -> i64 {
    return (4i64).wrapping_add(t);
}

#[inline(always)]
pub const fn error_constructor_row(t: i64) -> i64 {
    return (15i64).wrapping_add(t);
}

#[inline(always)]
pub const fn iterator_prototype_row() -> i64 {
    return 23i64;
}

#[inline(always)]
pub const fn function_prototype_row() -> i64 {
    return 2i64;
}

pub fn builtin_metadata(heap: &mut crate::source_vm::Heap, o: i64) -> bool {
    let mut info: BuiltinInfo = BUILTINS[(crate::source_vm::node(&*(heap), o).function) as usize];
    let mut attrs: u8 = if (info.which == Builtin::ThrowTypeError) {
        0u8
    } else { crate::source_vm::attr_configurable() };
    if (!({ let _a0 = crate::value::number(((info.length) as f64)); realm_value(heap, o, b"length" as &[u8], _a0, attrs) }) || !({ let _a1 = crate::source_vm::key_named(heap, &(info.name)[..]); realm_value(heap, o, b"name" as &[u8], _a1, attrs) })) {
        return false;
    }
    if (info.which == Builtin::ThrowTypeError) {
        crate::source_vm::set_flag(crate::source_vm::node_mut(heap, o), 4u8, true);
    }
    return true;
}

pub fn realm_value(heap: &mut crate::source_vm::Heap, o: i64, name: &[u8], mut v: crate::value::Value, attrs: u8) -> bool {
    let mut k: crate::value::Value = crate::source_vm::key_named(heap, name);
    return (((heap.fault == crate::source_vm::Fault::None) && (crate::value::tag(v) >= 0i64)) && crate::source_vm::add_own(heap, o, k, v, attrs));
}

#[inline(always)]
pub const fn object_constructor_row() -> i64 {
    return 12i64;
}

#[inline(always)]
pub const fn function_constructor_row() -> i64 {
    return 13i64;
}

#[inline(always)]
pub const fn array_constructor_row() -> i64 {
    return 14i64;
}

#[inline(always)]
pub const fn array_prototype_row() -> i64 {
    return 3i64;
}

pub fn link_constructor(heap: &mut crate::source_vm::Heap, c: i64, p: i64) -> bool {
    return ({ let _a0 = crate::value::object(p); realm_value(heap, c, b"prototype" as &[u8], _a0, 0u8) } && { let _a1 = crate::value::object(c); let _a2 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); realm_value(heap, p, b"constructor" as &[u8], _a1, _a2) });
}

#[inline(always)]
pub const fn wrapper_constructor_row(t: i64) -> i64 {
    return (29i64).wrapping_add(t);
}

#[inline(always)]
pub const fn proto_pair() -> i64 {
    return 2i64;
}

#[inline(always)]
pub const fn error_stack_pair() -> i64 {
    return 29i64;
}

#[inline(always)]
pub const fn arguments_template_row(mapped: bool) -> i64 {
    return if mapped {
        36i64
    } else { 35i64 };
}

pub fn realm_function_row(mut b: Builtin) -> i64 {
    for (_i0, &m) in (REALM_FUNCTIONS)[..].iter().enumerate() {
        let j: i64 = _i0 as i64;
        if (m.which == b) {
            return (fixed_rows()).wrapping_add(j);
        }
    }
    bbp_rt::goose_abort(&(b"builtin is not in REALM_FUNCTIONS" as &[u8])[..]);
}

#[inline(always)]
pub const fn array_unscopables_row() -> i64 {
    return 37i64;
}

#[inline(always)]
pub const fn array_iterator_prototype_row() -> i64 {
    return 32i64;
}

#[inline(always)]
pub const fn string_iterator_prototype_row() -> i64 {
    return 33i64;
}

#[inline(always)]
pub const fn generator_prototype_row() -> i64 {
    return 24i64;
}

#[inline(always)]
pub const fn function_kind_prototype_row(k: i64) -> i64 {
    return (38i64).wrapping_add(k);
}

#[inline(always)]
pub const fn reflect_row() -> i64 {
    return 34i64;
}

#[inline(always)]
pub const fn symbol_prototype_row() -> i64 {
    return 41i64;
}

#[inline(always)]
pub const fn regexp_template_row() -> i64 {
    return 44i64;
}

#[inline(always)]
pub const fn weak_map_row() -> i64 {
    return (fixed_rows()).wrapping_add(253i64);
}

#[inline(always)]
pub const fn weak_set_row() -> i64 {
    return (fixed_rows()).wrapping_add(258i64);
}

#[inline(always)]
pub const fn pending() -> crate::value::Value {
    return crate::value::accessor_value(0i64);
}

#[inline(always)]
pub const fn exception_info_constructor_row() -> i64 {
    return (exception_info_prototype_row()).wrapping_add(1i64);
}

#[inline(always)]
pub const fn exception_info_prototype_row() -> i64 {
    return (fixed_rows()).wrapping_add(397i64);
}

#[inline(always)]
pub const fn exception_info_to_string_row() -> i64 {
    return (exception_info_constructor_row()).wrapping_add(1i64);
}

#[inline(always)]
pub const fn realm_nodes() -> i64 {
    return (empty_form_row(8i64)).wrapping_add(1i64);
}

#[inline(always)]
pub const fn empty_form_row(kind: i64) -> i64 {
    return (((exception_info_to_string_row()).wrapping_add(1i64)).wrapping_add(kind)).wrapping_sub(5i64);
}

pub fn compact_realm_slots(heap: &mut crate::source_vm::Heap) -> bool {
    if !({ let _a0 = ((((heap.nodes).len() as i64)).wrapping_add(((heap.values).len() as i64))).wrapping_add(heap.omitted); crate::source_vm::charge(heap, _a0) }) {
        return false;
    }
    let mut live: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    {
        let mut _fi1: usize = 0;
        while _fi1 < (heap.nodes).len() {
            let _cur2 = _fi1; _fi1 += 1;
            let n: crate::source_vm::Node = (heap.nodes)[_cur2];
            let row: i64 = _cur2 as i64;
            bbp_rt::goose_assert((crate::source_vm::run_count(&n) == 0u32), 1654);
            if (crate::source_vm::initialized(&n) || ({ let _a3: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a3, &(heap.extras)[..]) } == 0u32)) {
                continue;
            }
            let mut start: i64 = ((live).len() as i64);
            let mut kept: i64 = if (row == global_row()) {
                (({ let _a4: crate::source_vm::Node = *(&n); crate::source_vm::key_capacity(&_a4, &(heap.extras)[..]) }) as i64)
            } else { crate::source_vm::overflow(&n) };
            (live).append_slice(&(&(heap.values)[(n.keys) as usize..((((n.keys) as i64)).wrapping_add(kept)) as usize])[..]);
            crate::source_vm::node_mut(heap, row).keys = ((start) as u32);
            crate::source_vm::set_capacity(heap, row, kept);
        }
    }
    (heap.values).clear();
    (heap.values).append_slice(&(&(live)[..])[..]);
    return true;
}

pub fn builtin_of(heap: &crate::source_vm::Heap, o: i64) -> Builtin {
    let mut c: i64 = ((crate::source_vm::node(heap, o).function) as i64);
    if ((c < 0i64) || (c >= 470i64)) {
        bbp_rt::goose_abort(&(b"row is not a built-in function" as &[u8])[..]);
    }
    return BUILTINS[(c) as usize].which;
}

pub fn type_error(owner: &mut crate::source_vm::Job<'_>, message: &[u8]) -> crate::value::Value {
    
    (owner.detail).clear();
    for &c in (message)[..].iter() {
        (owner.detail).push(((c) as u16));
    }
    if (owner.heap.fault == crate::source_vm::Fault::None) {
        owner.heap.fault = crate::source_vm::Fault::TypeError;
    }
    return crate::value::js_undefined();
}

pub fn pending_detail(job: &mut crate::source_vm::Job<'_>) {
    let mut k: crate::value::Value = job.heap.pending;
    (job.detail).clear();
    for &c in (b"pending " as &[u8])[..].iter() {
        (job.detail).push(((c) as u16));
    }
    if crate::value::is_string(k) {
        crate::source_vm::append_utf16(&*(job.heap), k, &mut job.detail);
    } else {
        for &c in (b"@@" as &[u8])[..].iter() {
            (job.detail).push(((c) as u16));
        }
        for &c in (crate::export_schema::export_well_known_symbol(crate::value::symbol_index(k)))[..].iter() {
            (job.detail).push(((c) as u16));
        }
    }
}

pub fn fault_message(job: &mut crate::source_vm::Job<'_>, mut fault: crate::source_vm::Fault, mut frame: crate::source_vm::Frame) -> crate::value::Value {
    
    if (((job.detail).len() as i64) > 0i64) {
        return crate::source_vm::string(job.heap, &(job.detail)[..]);
    }
    
    let mut op: i64 = if (frame.function >= 0i64) {
        { let _a0 = frame.pc; crate::source_vm::op_code(&job.heap.code, _a0) }
    } else { -1i64 };
    return crate::source_vm::text(job.heap, fault_words(fault, op));
}

pub fn fault_words<'a>(mut fault: crate::source_vm::Fault, op: i64) -> &'a [u8] {
    return match fault {
        crate::source_vm::Fault::StackLimit => b"stack overflow" as &[u8],
        crate::source_vm::Fault::RangeError => b"invalid array length" as &[u8],
        crate::source_vm::Fault::ReferenceError => if (((op == 48i64) || (op == 49i64)) || (op == 50i64)) {
            b"lexical variable is not initialized" as &[u8]
        } else { b"variable is not defined" as &[u8] },
        crate::source_vm::Fault::TypeError => match op {
            44i64 | 83i64 | 119i64 | 120i64 => b"not a function" as &[u8],
            94i64 | 121i64 => b"not a constructor" as &[u8],
            80i64 | 91i64 | 151i64 | 152i64 => b"cannot set property" as &[u8],
            98i64 => b"invalid 'in' operand" as &[u8],
            73i64 | 85i64 => b"Cannot convert a Symbol value to a string" as &[u8],
            35i64 | 36i64 | 112i64 | 113i64 | 114i64 | 37i64 | 8i64 | 9i64 | 33i64 | 34i64 | 10i64 | 38i64 | 39i64 | 40i64 | 74i64 | 75i64 | 76i64 | 77i64 => b"Cannot convert a Symbol value to a number" as &[u8],
            _ => b"invalid operand" as &[u8],
        },
        crate::source_vm::Fault::SyntaxError => b"invalid global declaration" as &[u8],
        crate::source_vm::Fault::URIError => b"URI malformed" as &[u8],
        _ => b"host effect failed" as &[u8],
    };
}

pub fn fault_type(mut fault: crate::source_vm::Fault) -> i64 {
    return match fault {
        crate::source_vm::Fault::TypeError => 5i64,
        crate::source_vm::Fault::ReferenceError => 3i64,
        crate::source_vm::Fault::RangeError => 2i64,
        crate::source_vm::Fault::SyntaxError => 4i64,
        crate::source_vm::Fault::URIError => 6i64,
        crate::source_vm::Fault::StackLimit => 7i64,
        _ => 0i64,
    };
}

pub fn error_object(heap: &mut crate::source_vm::Heap, t: i64, code: u32, mut message: crate::value::Value) -> crate::value::Value {
    let mut e: crate::value::Value = { let _a0 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 13i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: code, length: 0u32, start: 0u32, count: 0u32, value: if ((code != 0u32) && crate::value::is_string(message)) {
        message
    } else { crate::value::js_undefined() }, namespace_value: crate::value::js_null(), }, crate::source_vm::object_link(error_prototype_row(t))); crate::source_vm::allocate(heap, _a0) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (crate::value::is_string(message) && !({ let _a1 = ((crate::value::id(e)) as i64); let _a2 = crate::source_vm::key_named(heap, b"message" as &[u8]); let _a3 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(heap, _a1, _a2, message, _a3) })) {
        return crate::value::js_undefined();
    }
    if ((heap.accessors.len() as i64) > error_stack_pair()) {
        let mut sk: crate::value::Value = crate::source_vm::key_named(heap, b"stack" as &[u8]);
        if (heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if !crate::source_vm::add_own(heap, (crate::value::id(e)) as i64, sk, crate::value::accessor_value(error_stack_pair()), crate::source_vm::attr_configurable()) {
            return crate::value::js_undefined();
        }
    }
    return e;
}

#[inline(always)]
pub fn is_pending(mut v: crate::value::Value) -> bool {
    return (crate::value::is_accessor(v) && (crate::value::payload(v) == 0u32));
}

pub fn pending_fault(heap: &mut crate::source_vm::Heap, mut k: crate::value::Value) {
    if (heap.fault == crate::source_vm::Fault::None) {
        heap.fault = crate::source_vm::Fault::UnsupportedOperand;
        heap.pending = k;
    }
}

pub fn prototype(heap: &crate::source_vm::Heap, o: i64) -> crate::value::Value {
    let mut p: crate::value::Value = { let _a0: crate::source_vm::Node = *(crate::source_vm::node(heap, o)); crate::source_vm::proto(&_a0, &(heap.extras)[..]) };
    if !(crate::value::is_hole(p)) {
        return p;
    }
    return kind_prototype(heap, o);
}

pub fn kind_prototype(heap: &crate::source_vm::Heap, o: i64) -> crate::value::Value {
    if !(crate::value::is_object(heap.global)) {
        return crate::value::js_null();
    }
    return match crate::source_vm::node(heap, o).kind {
        0i8 | 14i8 | 32i8 => crate::value::object(object_prototype_row()),
        1i8 => crate::value::object(array_prototype_row()),
        4i8 | 25i8 => crate::value::object(function_prototype_row()),
        13i8 => crate::value::object(error_prototype_row(0i64)),
        2i8 => {
            let mut k: i64 = function_kind_of(heap, o);
            crate::value::object(if (k < 0i64) {
                function_prototype_row()
            } else { function_kind_prototype_row(k) })
        },
        22i8 => primitive_prototype(crate::source_vm::node(heap, o).value),
        _ => crate::value::js_null(),
    };
}

pub fn function_kind_of(heap: &crate::source_vm::Heap, o: i64) -> i64 {
    let mut c: i64 = ((crate::source_vm::node(heap, o).function) as i64);
    if ((c < 0i64) || (c >= ((heap.code.functions).len() as i64))) {
        return -1i64;
    }
    let f: crate::source_vm::Function = *(&heap.code.functions[(c) as usize]);
    return if f.generator {
        if f.asynchronous {
            2i64
        } else { 0i64 }
    } else if f.asynchronous {
        1i64
    } else { -1i64 };
}

pub fn primitive_prototype(mut v: crate::value::Value) -> crate::value::Value {
    if crate::value::is_symbol(v) {
        return crate::value::object(symbol_prototype_row());
    }
    if crate::value::is_bigint(v) {
        return crate::value::object(bigint_prototype_row());
    }
    let mut t: i64 = wrapper_type(v);
    return if (t < 0i64) {
        crate::value::js_null()
    } else { crate::value::object(wrapper_prototype_row(t)) };
}

pub fn wrapper_type(mut v: crate::value::Value) -> i64 {
    return if crate::value::is_number(v) {
        0i64
    } else if crate::value::is_string(v) {
        1i64
    } else if crate::value::is_bool(v) {
        2i64
    } else { -1i64 };
}

#[inline(always)]
pub fn builtin_code_is(c: u32, mut b: Builtin) -> bool {
    return ((((c) as i64) < 470i64) && (BUILTINS[(c) as usize].which == b));
}

pub fn is_builtin(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value, mut b: Builtin) -> bool {
    return (((crate::source_vm::valid(heap, v) && crate::value::is_object(v)) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(heap), _a0) }.kind == 4i8)) && ({ let _a1 = ((crate::value::id(v)) as i64); builtin_of(&*(heap), _a1) } == b));
}

pub fn effect_builtin(mut b: Builtin) -> bool {
    return ((((b == Builtin::Gensym) || (b == Builtin::SharedIncrement)) || (b == Builtin::SharedRead)) || (b == Builtin::External));
}

#[inline(always)]
pub fn arg(args: &[crate::value::Value], i: i64) -> crate::value::Value {
    return if (i < ((args).len() as i64)) {
        args[(i) as usize]
    } else { crate::value::js_undefined() };
}

pub fn primitive_number(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut v: crate::value::Value) -> f64 {
    
    let mut x: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    if crate::value::is_symbol(x) {
        type_error(job, b"Cannot convert a Symbol value to a number" as &[u8]);
        return 0.0f64;
    }
    if crate::value::is_bigint(x) {
        type_error(job, b"Cannot convert a BigInt value to a number" as &[u8]);
        return 0.0f64;
    }
    if crate::value::is_object(x) {
        { let _a0 = if crate::source_vm::convertible(&*(job.heap), x) {
            b"ToNumber of an object outside a call instruction" as &[u8]
        } else { b"ToNumber of a light-cljs runtime value" as &[u8] }; unsupported_step(job, b, _a0) };
        return 0.0f64;
    }
    return crate::source_vm::numeric(job.heap, x);
}

pub fn unsupported_step(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, what: &[u8]) -> crate::value::Value {
    (job.detail).clear();
    {
        let mut _fi0: usize = 0;
        while _fi0 < (BUILTINS[(code(b)) as usize].name).len() {
            let _cur1 = _fi0; _fi0 += 1;
            let c: u8 = (BUILTINS[(code(b)) as usize].name)[_cur1];
            (job.detail).push(((c) as u16));
        }
    }
    if (((what).len() as i64) > 0i64) {
        (job.detail).push(58u16);
        (job.detail).push(32u16);
        for &c in (what)[..].iter() {
            (job.detail).push(((c) as u16));
        }
    }
    if (job.heap.fault == crate::source_vm::Fault::None) {
        job.heap.fault = crate::source_vm::Fault::UnsupportedOperand;
    }
    return crate::value::js_undefined();
}

pub fn to_object(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value) -> crate::value::Value {
    if crate::value::is_object(v) {
        return v;
    }
    if (crate::value::tag(v) <= 1i64) {
        return type_error(job, b"cannot convert to object" as &[u8]);
    }
    return { let _a0 = primitive_prototype(v); wrap(job, v, _a0) };
}

pub fn wrap(job: &mut crate::source_vm::Job<'_>, mut v: crate::value::Value, mut proto: crate::value::Value) -> crate::value::Value {
    if (((wrapper_type(v) < 0i64) && !(crate::value::is_symbol(v))) && !(crate::value::is_bigint(v))) {
        return type_error(job, b"cannot convert to object" as &[u8]);
    }
    return { let _a0 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 22i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: v, namespace_value: crate::value::js_null(), }, crate::source_vm::compact_link(proto)); crate::source_vm::allocate(job.heap, _a0) };
}

pub fn primitive_string(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut v: crate::value::Value) -> crate::value::Value {
    if crate::value::is_object(v) {
        return unsupported_step(job, b, b"ToString of an object" as &[u8]);
    }
    if crate::value::is_symbol(v) {
        return type_error(job, b"Cannot convert a Symbol value to a string" as &[u8]);
    }
    return crate::source_vm::to_string(job.heap, v);
}

#[inline(always)]
pub const fn realm_intrinsic(o: i64) -> bool {
    return ((o > global_row()) && (o < realm_nodes()));
}

pub fn runtime_error(job: &mut crate::source_vm::Job<'_>, before: &[u8], after: &[u16]) -> crate::value::Value {
    (job.detail).clear();
    for &c in (before)[..].iter() {
        (job.detail).push(((c) as u16));
    }
    (job.detail).append_slice(&(after)[..]);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        job.heap.fault = crate::source_vm::Fault::HostEffect;
    }
    return crate::value::js_undefined();
}

pub fn error_prototype(heap: &crate::source_vm::Heap, o: i64) -> bool {
    return (crate::value::is_object(heap.global) && (((o >= error_prototype_row(0i64)) && (o < error_prototype_row(8i64))) || (o == exception_info_prototype_row())));
}

pub fn call_builtin(job: &mut crate::source_vm::Job<'_>, id: i64, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    let mut value: crate::value::Value = builtin_value(job, id, receiver, args);
    if ((job.heap.fault == crate::source_vm::Fault::NativeBoundary) && (((job.detail).len() as i64) == 0i64)) {
        unnamed_boundary(job, id, args);
    }
    return value;
}

pub fn builtin_value(job: &mut crate::source_vm::Job<'_>, id: i64, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    if ((id < 0i64) || (id >= 470i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    let mut b: Builtin = BUILTINS[(id) as usize].which;
    match b {
        Builtin::FunctionPrototype => {
            return crate::value::js_undefined();
        },
        Builtin::Object => {
            let mut v: crate::value::Value = arg(args, 0i64);
            if (crate::value::tag(v) <= 1i64) {
                return { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) };
            }
            return to_object(job, v);
        },
        Builtin::Function => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::Array => {
            return construct_array(job, args);
        },
        Builtin::Error | Builtin::EvalError | Builtin::RangeError | Builtin::ReferenceError | Builtin::SyntaxError | Builtin::TypeError | Builtin::URIError | Builtin::InternalError => {
            return { let _a1 = error_type(b); construct_error(job, b, _a1, args) };
        },
        Builtin::ObjectGetPrototypeOf | Builtin::ObjectSetPrototypeOf | Builtin::ObjectPrototypeIsPrototypeOf | Builtin::ObjectPrototypeProtoGetter | Builtin::ObjectPrototypeProtoSetter | Builtin::ReflectGetPrototypeOf | Builtin::ReflectSetPrototypeOf => {
            return crate::prototypes::prototype_builtin(job, b, receiver, args);
        },
        Builtin::ObjectCreate => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::ObjectIs => {
            return crate::value::boolean({ let _a2 = arg(args, 0i64); let _a3 = arg(args, 1i64); crate::source_vm::same_value(job.heap, _a2, _a3) });
        },
        Builtin::ObjectHasOwn | Builtin::ObjectPrototypeHasOwnProperty => {
            let mut own: bool = (b == Builtin::ObjectHasOwn);
            let mut o: crate::value::Value = if own {
                arg(args, 0i64)
            } else { receiver };
            if (own && (crate::value::tag(o) <= 1i64)) {
                return type_error(job, b"cannot convert to object" as &[u8]);
            }
            let mut k: crate::value::Value = { let _a4 = { let _a5 = if own {
                1i64
            } else { 0i64 }; arg(args, _a5) }; property_key(job, b, _a4) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            if (crate::value::tag(o) <= 1i64) {
                return type_error(job, b"cannot convert to object" as &[u8]);
            }
            let mut found: bool = has_own(job, b, o, k);
            return if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::value::boolean(found)
            } else { crate::value::js_undefined() };
        },
        Builtin::ObjectPrototypeValueOf => {
            return to_object(job, receiver);
        },
        Builtin::ObjectPrototypeToString => {
            return object_tag(job, receiver);
        },
        Builtin::ObjectGetOwnPropertyDescriptor => {
            return { let _a6 = arg(args, 0i64); let _a7 = arg(args, 1i64); own_descriptor(job, b, _a6, _a7) };
        },
        Builtin::ArrayIsArray => {
            let mut r: bool = { let _a8 = arg(args, 0i64); crate::proxy::is_array_value(job, _a8) };
            return if (job.heap.fault == crate::source_vm::Fault::None) {
                crate::value::boolean(r)
            } else { crate::value::js_undefined() };
        },
        Builtin::ErrorIsError => {
            let v: crate::value::Value = arg(args, 0i64);
            let is_err: bool = crate::value::is_object(v)
                && ((crate::value::id(v)) as i64) < ((job.heap.nodes).len() as i64)
                && crate::source_vm::node(&*(job.heap), (crate::value::id(v)) as i64).kind == 13i8;
            return crate::value::boolean(is_err);
        },
        Builtin::Proxy => {
            return type_error(job, b"Proxy: constructor requires 'new'" as &[u8]);
        },
        Builtin::ProxyRevocable => {
            return crate::proxy::proxy_revocable(job, args);
        },
        Builtin::ProxyRevoke => {
            return unsupported_step(job, b, b"a revoke function called where its row is not known" as &[u8]);
        },
        Builtin::ErrorPrototypeToString => {
            return error_to_string(job, receiver);
        },
        Builtin::ErrorStackGet => {
            return error_to_string(job, receiver);
        },
        Builtin::ErrorStackSet => {
            if (crate::value::is_object(receiver) && crate::source_vm::writable(&*(job), (crate::value::id(receiver)) as i64)) {
                let mut sk: crate::value::Value = crate::source_vm::key_named(job.heap, b"stack" as &[u8]);
                if (job.heap.fault == crate::source_vm::Fault::None) {
                    let mut v: crate::value::Value = arg(args, 0i64);
                    let mut attrs: u8 = crate::source_vm::attr_writable() | crate::source_vm::attr_configurable();
                    let _ = crate::source_vm::define_property(job.heap, receiver, sk, v, attrs, 0i64);
                }
            }
            return crate::value::js_undefined();
        },
        Builtin::FunctionPrototypeToString => {
            return crate::function_calls::function_text(job, receiver);
        },
        Builtin::ThrowTypeError => {
            return { let _a9 = ((args).len() as i64); crate::function_calls::throw_type_error(job, receiver, _a9) };
        },
        Builtin::FunctionPrototypeCall | Builtin::FunctionPrototypeApply | Builtin::ReflectApply | Builtin::ReflectConstruct | Builtin::FunctionPrototypeBind => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::ArrayPrototypeMap | Builtin::ArrayPrototypeForEach | Builtin::ArrayPrototypePush | Builtin::ArrayPrototypeJoin | Builtin::ArrayPrototypeToString | Builtin::ArrayIteratorPrototypeNext | Builtin::StringPrototypeIterator | Builtin::ArrayPrototypeFilter | Builtin::ArrayPrototypeReduce | Builtin::ArrayPrototypeReduceRight | Builtin::ArrayPrototypeSome | Builtin::ArrayPrototypeEvery | Builtin::ArrayPrototypeFlatMap | Builtin::ArrayPrototypeFind | Builtin::ArrayPrototypeFindIndex | Builtin::ArrayPrototypeFindLast | Builtin::ArrayPrototypeFindLastIndex | Builtin::ArrayPrototypeIndexOf | Builtin::ArrayPrototypeLastIndexOf | Builtin::ArrayPrototypeIncludes | Builtin::ArrayPrototypeAt | Builtin::ArrayPrototypePop | Builtin::ArrayPrototypeShift | Builtin::ArrayPrototypeUnshift | Builtin::ArrayPrototypeSplice | Builtin::ArrayPrototypeReverse | Builtin::ArrayPrototypeFill | Builtin::ArrayPrototypeCopyWithin | Builtin::ArrayPrototypeToSpliced | Builtin::ArrayPrototypeSort | Builtin::ArrayPrototypeToSorted | Builtin::ArrayPrototypeSlice | Builtin::ArrayPrototypeConcat | Builtin::ArrayPrototypeFlat | Builtin::ArrayPrototypeToReversed | Builtin::ArrayPrototypeWith | Builtin::ArrayOf | Builtin::ArrayFrom => {
            return unsupported_step(job, b, b"called from a native frame" as &[u8]);
        },
        Builtin::ArraySpecies | Builtin::PromiseSpecies => {
            return receiver;
        },
        Builtin::ArrayPrototypeValues | Builtin::ArrayPrototypeKeys | Builtin::ArrayPrototypeEntries => {
            return crate::iterators::array_iterator(job, b, receiver);
        },
        Builtin::StringIteratorPrototypeNext => {
            return crate::iterators::string_iterator_next(job, receiver);
        },
        Builtin::MapPrototypeKeys | Builtin::MapPrototypeValues | Builtin::MapPrototypeEntries | Builtin::SetPrototypeValues | Builtin::SetPrototypeEntries => {
            return crate::collections::collection_iterator(job, b, receiver);
        },
        Builtin::MapIteratorPrototypeNext | Builtin::SetIteratorPrototypeNext => {
            return crate::collections::collection_next(job, b, receiver);
        },
        Builtin::MapPrototypeForEach | Builtin::SetPrototypeForEach => {
            return unsupported_step(job, b, b"a callback needs a native frame" as &[u8]);
        },
        Builtin::ArrayBuffer | Builtin::DataView | Builtin::Int8Array | Builtin::Uint8Array | Builtin::Uint8ClampedArray | Builtin::Int16Array | Builtin::Uint16Array | Builtin::Int32Array | Builtin::Uint32Array | Builtin::Float32Array | Builtin::Float64Array | Builtin::BigInt64Array | Builtin::BigUint64Array | Builtin::BufferIsView | Builtin::BufferSlice | Builtin::BufferByteLength | Builtin::DataBuffer | Builtin::DataByteLength | Builtin::DataByteOffset | Builtin::TypedBuffer | Builtin::TypedByteLength | Builtin::TypedByteOffset | Builtin::TypedLength | Builtin::TypedSet | Builtin::TypedSlice | Builtin::TypedSubarray | Builtin::DataGetInt8 | Builtin::DataSetInt8 | Builtin::DataGetUint8 | Builtin::DataSetUint8 | Builtin::DataGetInt16 | Builtin::DataSetInt16 | Builtin::DataGetUint16 | Builtin::DataSetUint16 | Builtin::DataGetInt32 | Builtin::DataSetInt32 | Builtin::DataGetUint32 | Builtin::DataSetUint32 | Builtin::DataGetFloat32 | Builtin::DataSetFloat32 | Builtin::DataGetFloat64 | Builtin::DataSetFloat64 | Builtin::DataGetBigInt64 | Builtin::DataSetBigInt64 | Builtin::DataGetBigUint64 | Builtin::DataSetBigUint64 => {
            return crate::buffers::binary_builtin(job, b, receiver, args);
        },
        Builtin::EncodeURI | Builtin::EncodeURIComponent | Builtin::DecodeURI | Builtin::DecodeURIComponent | Builtin::Escape | Builtin::Unescape => {
            return crate::uri::uri_builtin(job, b, args);
        },
        Builtin::RegExpEscape => {
            return { let _a10 = arg(args, 0i64); crate::uri::regexp_escape(job, _a10) };
        },
        Builtin::DateParse | Builtin::DatePrototypeToString | Builtin::DatePrototypeToDateString | Builtin::DatePrototypeToTimeString | Builtin::DatePrototypeToUTCString => {
            return crate::date::date_builtin(job, b, receiver, args);
        },
        Builtin::AsyncIteratorIdentity => {
            return receiver;
        },
        Builtin::AsyncGeneratorNext | Builtin::AsyncGeneratorReturn | Builtin::AsyncGeneratorThrow => {
            return unsupported_step(job, b, b"without a resume frame" as &[u8]);
        },
        Builtin::BigIntFunction | Builtin::BigIntAsIntN | Builtin::BigIntAsUintN | Builtin::BigIntValueOf | Builtin::BigIntToString | Builtin::BigIntToLocaleString => {
            return crate::bigint::big_builtin(job, b, receiver, args);
        },
        Builtin::SymbolFunction | Builtin::SymbolFor | Builtin::SymbolKeyFor | Builtin::SymbolPrototypeToString | Builtin::SymbolPrototypeValueOf | Builtin::SymbolPrototypeDescription | Builtin::SymbolPrototypeToPrimitive => {
            return crate::symbols::symbol_builtin(job, b, receiver, args);
        },
        Builtin::NativeCoreBinding => {
            return { let _a11 = arg(args, 0i64); core_binding(job, b, _a11) };
        },
        Builtin::Atom | Builtin::Deref | Builtin::Reset | Builtin::CompareAndSet | Builtin::ResetVals | Builtin::Volatile | Builtin::Vreset | Builtin::AddWatch | Builtin::RemoveWatch | Builtin::SetValidator => {
            return crate::cells::cell_builtin(job, b, args);
        },
        Builtin::Swap | Builtin::SwapVals | Builtin::GeneratorPrototypeNext | Builtin::GeneratorPrototypeReturn | Builtin::GeneratorPrototypeThrow | Builtin::FunctionPrototypeHasInstance | Builtin::IsInstance => {
            return unsupported_step(job, b, b"called from a native frame" as &[u8]);
        },
        Builtin::IteratorPrototypeIterator => {
            return receiver;
        },
        Builtin::Eval => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::Delay | Builtin::Force | Builtin::Realized | Builtin::IsDelay => {
            return crate::cells::delay_builtin(job, b, args);
        },
        Builtin::NativeConstruct => {
            if { let _a12 = arg(args, 0i64); let _a13 = Builtin::ExceptionInfo; is_builtin(job.heap, _a12, _a13) } {
                return { let _a14 = args[(0i64) as usize]; let _a15 = crate::value::js_hole(); construct_exception_info(job, _a14, &(args)[(1i64) as usize..], false, _a15) };
            }
            if !({ let _a16 = arg(args, 0i64); crate::cells::constructible(job.heap, _a16) }) {
                return unsupported_step(job, b, b"constructing a value other than a Delay" as &[u8]);
            }
            let mut rest: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
            if (((args).len() as i64) > 1i64) {
                (rest).append_slice(&(&(args)[(1i64) as usize..])[..]);
            }
            return { let _a17 = Builtin::Delay; crate::cells::delay_builtin(job, _a17, &(rest)[..]) };
        },
        Builtin::Number => {
            return wrapper_value(job, b, 0i64, args, false);
        },
        Builtin::String => {
            return wrapper_value(job, b, 1i64, args, false);
        },
        Builtin::Boolean => {
            return wrapper_value(job, b, 2i64, args, false);
        },
        Builtin::NumberPrototypeValueOf => {
            return this_primitive(job, b, 0i64, receiver);
        },
        Builtin::StringPrototypeSubstring | Builtin::StringPrototypeSubstr | Builtin::StringPrototypeSlice | Builtin::StringPrototypeConcat | Builtin::StringPrototypeRepeat | Builtin::StringPrototypeTrim | Builtin::StringPrototypeTrimStart | Builtin::StringPrototypeTrimEnd | Builtin::StringPrototypeAnchor | Builtin::StringPrototypeBig | Builtin::StringPrototypeBlink | Builtin::StringPrototypeBold | Builtin::StringPrototypeFixed | Builtin::StringPrototypeFontcolor | Builtin::StringPrototypeFontsize | Builtin::StringPrototypeItalics | Builtin::StringPrototypeLink | Builtin::StringPrototypeSmall | Builtin::StringPrototypeStrike | Builtin::StringPrototypeSub | Builtin::StringPrototypeSup => {
            return crate::string_methods::string_transform_builtin(job, b, receiver, args);
        },
        Builtin::StringPrototypeCharAt | Builtin::StringPrototypeCharCodeAt | Builtin::StringPrototypeCodePointAt | Builtin::StringPrototypeAt => {
            return crate::string_methods::string_access_builtin(job, b, receiver, args);
        },
        Builtin::StringPrototypeToUpperCase | Builtin::StringPrototypeToLowerCase | Builtin::StringPrototypeNormalize => {
            return crate::string_case::string_case_builtin(job, b, receiver, args);
        },
        Builtin::NumberPrototypeToString | Builtin::NumberPrototypeToFixed | Builtin::NumberPrototypeToExponential | Builtin::NumberPrototypeToPrecision => {
            return number_to_string(job, b, receiver, args);
        },
        Builtin::StringPrototypeValueOf | Builtin::StringPrototypeToString => {
            return this_primitive(job, b, 1i64, receiver);
        },
        Builtin::BooleanPrototypeValueOf => {
            return this_primitive(job, b, 2i64, receiver);
        },
        Builtin::BooleanPrototypeToString => {
            let mut x: crate::value::Value = this_primitive(job, b, 2i64, receiver);
            return if (job.heap.fault == crate::source_vm::Fault::None) {
                { let _a18 = if crate::value::flag(x) {
                    b"true" as &[u8]
                } else { b"false" as &[u8] }; crate::source_vm::key_named(job.heap, _a18) }
            } else { crate::value::js_undefined() };
        },
        Builtin::NativeInterop => {
            return { let _a19 = arg(args, 0i64); crate::source_vm::form_value(job.heap, _a19) };
        },
        Builtin::DeclarationReceiver => {
            return arg(args, 0i64);
        },
        Builtin::NativeType => {
            return crate::form_ops::native_type(job, b, args);
        },
        Builtin::ProductTarget => {
            return crate::form_ops::product_target(job, b);
        },
        Builtin::ExInfo => {
            return ex_info(job, b, args);
        },
        Builtin::ExceptionInfo => {
            let mut fields: [crate::value::Value; 3] = [arg(args, 0i64), arg(args, 1i64), arg(args, 2i64)];
            return { let _a20 = if crate::value::is_hole(receiver) {
                crate::value::js_undefined()
            } else { receiver }; exception_info(job, b, &(fields)[..], _a20) };
        },
        Builtin::ExData | Builtin::ExMessage | Builtin::ExCause => {
            return { let _a21 = arg(args, 0i64); ex_field(job, b, _a21) };
        },
        Builtin::GetIn => {
            return get_in(job, b, args);
        },
        Builtin::Str => {
            return crate::printer::core_str(job, b, args);
        },
        Builtin::PrStr => {
            return crate::printer::pr_str(job, b, args);
        },
        Builtin::Identical => {
            return crate::printer::core_identical(job, args);
        },
        Builtin::ExceptionInfoPrototypeToString => {
            return crate::printer::exception_info_to_string(job, b, receiver);
        },
        Builtin::Vec | Builtin::Sequence => {
            if ((((args).len() as i64) == 1i64) && !({ let _a22 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); crate::source_vm::seq_source(job, _a22) })) {
                return crate::value::js_undefined();
            }
            return crate::source_vm::native_value(job.heap, id, args);
        },
        Builtin::Into => {
            return into(job, b, args);
        },
        Builtin::Range => {
            return core_range(job, b, args);
        },
        Builtin::ObjectDefineProperty | Builtin::ObjectDefineProperties | Builtin::ReflectDefineProperty => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::ReflectGetOwnPropertyDescriptor => {
            return { let _a23 = arg(args, 0i64); let _a24 = arg(args, 1i64); crate::descriptors::reflect_own_descriptor(job, b, _a23, _a24) };
        },
        Builtin::ReflectDeleteProperty => {
            return { let _a25 = arg(args, 0i64); let _a26 = arg(args, 1i64); crate::descriptors::reflect_delete(job, b, _a25, _a26) };
        },
        Builtin::ObjectPrototypeDefineGetter | Builtin::ObjectPrototypeDefineSetter => {
            return { let _a27 = arg(args, 0i64); let _a28 = arg(args, 1i64); crate::descriptors::define_accessor_half(job, b, receiver, _a27, _a28) };
        },
        Builtin::ObjectPrototypeLookupGetter | Builtin::ObjectPrototypeLookupSetter => {
            return { let _a29 = arg(args, 0i64); crate::descriptors::lookup_accessor_half(job, b, receiver, _a29) };
        },
        Builtin::ObjectPreventExtensions | Builtin::ObjectIsExtensible | Builtin::ObjectSeal | Builtin::ObjectIsSealed | Builtin::ObjectFreeze | Builtin::ObjectIsFrozen | Builtin::ReflectIsExtensible | Builtin::ReflectPreventExtensions => {
            return { let _a30 = arg(args, 0i64); crate::integrity::integrity_builtin(job, b, _a30) };
        },
        Builtin::ObjectKeys | Builtin::ObjectValues | Builtin::ObjectEntries | Builtin::ObjectGetOwnPropertyNames | Builtin::ObjectGetOwnPropertySymbols | Builtin::ObjectGetOwnPropertyDescriptors | Builtin::ObjectAssign | Builtin::ObjectFromEntries | Builtin::ObjectGroupBy | Builtin::ObjectPrototypePropertyIsEnumerable | Builtin::ObjectPrototypeToLocaleString | Builtin::ReflectOwnKeys | Builtin::ReflectHas | Builtin::ReflectGet | Builtin::ReflectSet => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::IsNaN | Builtin::IsFinite | Builtin::ParseInt | Builtin::ParseFloat | Builtin::NumberIsNaN | Builtin::NumberIsFinite | Builtin::NumberIsInteger | Builtin::NumberIsSafeInteger => {
            return number_builtin(job, b, args);
        },
        Builtin::MathMin | Builtin::MathMax | Builtin::MathAbs | Builtin::MathFloor | Builtin::MathCeil | Builtin::MathRound | Builtin::MathSqrt | Builtin::MathAcos | Builtin::MathAsin | Builtin::MathAtan | Builtin::MathAtan2 | Builtin::MathCos | Builtin::MathExp | Builtin::MathLog | Builtin::MathPow | Builtin::MathSin | Builtin::MathTan | Builtin::MathTrunc | Builtin::MathSign | Builtin::MathCosh | Builtin::MathSinh | Builtin::MathTanh | Builtin::MathAcosh | Builtin::MathAsinh | Builtin::MathAtanh | Builtin::MathExpm1 | Builtin::MathLog1p | Builtin::MathLog2 | Builtin::MathLog10 | Builtin::MathCbrt | Builtin::MathHypot | Builtin::MathRandom | Builtin::MathF16round | Builtin::MathFround | Builtin::MathImul | Builtin::MathClz32 => {
            return crate::math_object::math_builtin(job, b, args);
        },
        Builtin::MathSumPrecise => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::RegExpPrototypeSource | Builtin::RegExpPrototypeGlobal | Builtin::RegExpPrototypeIgnoreCase | Builtin::RegExpPrototypeMultiline | Builtin::RegExpPrototypeDotAll | Builtin::RegExpPrototypeUnicode | Builtin::RegExpPrototypeUnicodeSets | Builtin::RegExpPrototypeSticky | Builtin::RegExpPrototypeHasIndices | Builtin::RegExpSpecies => {
            return crate::regexp_object::regexp_builtin(job, b, receiver);
        },
        Builtin::StringPrototypePadStart | Builtin::StringPrototypePadEnd | Builtin::StringPrototypeSplit | Builtin::StringFromCharCode | Builtin::StringFromCodePoint | Builtin::StringRaw | Builtin::StringPrototypeIndexOf | Builtin::StringPrototypeLastIndexOf | Builtin::StringPrototypeIncludes | Builtin::StringPrototypeStartsWith | Builtin::StringPrototypeEndsWith | Builtin::StringPrototypeIsWellFormed | Builtin::StringPrototypeToWellFormed | Builtin::StringPrototypeToLocaleUpperCase | Builtin::StringPrototypeToLocaleLowerCase => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::RegExp | Builtin::RegExpPrototypeFlags | Builtin::RegExpPrototypeToString | Builtin::RegExpPrototypeExec | Builtin::RegExpPrototypeTest => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::StringPrototypeReplace | Builtin::StringPrototypeReplaceAll | Builtin::RegExpPrototypeReplace => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::RegExpPrototypeMatch | Builtin::StringPrototypeMatch | Builtin::StringPrototypeMatchAll | Builtin::StringPrototypeSearch | Builtin::RegExpPrototypeMatchAll | Builtin::RegExpPrototypeSearch | Builtin::RegExpPrototypeSplit | Builtin::RegExpStringIteratorPrototypeNext => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::Map | Builtin::Set => {
            return { let _a31 = if (b == Builtin::Map) {
                b"Constructor Map requires 'new'" as &[u8]
            } else { b"Constructor Set requires 'new'" as &[u8] }; type_error(job, _a31) };
        },
        Builtin::MapPrototypeGet | Builtin::MapPrototypeSet | Builtin::MapPrototypeHas | Builtin::MapPrototypeDelete | Builtin::MapPrototypeClear | Builtin::MapPrototypeSize | Builtin::MapSpecies | Builtin::SetPrototypeAdd | Builtin::SetPrototypeHas | Builtin::SetPrototypeDelete | Builtin::SetPrototypeClear | Builtin::SetPrototypeSize | Builtin::SetSpecies => {
            return crate::collections::collection_builtin(job, b, receiver, args);
        },
        Builtin::WeakMap | Builtin::WeakSet => {
            return { let _a32 = if (b == Builtin::WeakMap) {
                b"Constructor WeakMap requires 'new'" as &[u8]
            } else { b"Constructor WeakSet requires 'new'" as &[u8] }; type_error(job, _a32) };
        },
        Builtin::WeakMapPrototypeGet | Builtin::WeakMapPrototypeSet | Builtin::WeakMapPrototypeHas | Builtin::WeakMapPrototypeDelete | Builtin::WeakSetPrototypeAdd | Builtin::WeakSetPrototypeHas | Builtin::WeakSetPrototypeDelete => {
            return crate::collections::collection_builtin(job, b, receiver, args);
        },
        Builtin::Promise | Builtin::PromiseResolve | Builtin::PromiseReject | Builtin::PromiseThen | Builtin::PromiseCatch | Builtin::PromiseFinally | Builtin::ResolveCapability | Builtin::RejectCapability | Builtin::CaptureCapability | Builtin::PromiseAll | Builtin::PromiseAllSettled | Builtin::PromiseRace | Builtin::PromiseAny | Builtin::PromiseWithResolvers | Builtin::PromiseTry | Builtin::JsonParse | Builtin::JsonStringify | Builtin::DateUTC | Builtin::DatePrototypeToPrimitive | Builtin::DatePrototypeToJSON | Builtin::DatePrototypeSetTime | Builtin::DatePrototypeSetMilliseconds | Builtin::DatePrototypeSetUTCMilliseconds | Builtin::DatePrototypeSetSeconds | Builtin::DatePrototypeSetUTCSeconds | Builtin::DatePrototypeSetMinutes | Builtin::DatePrototypeSetUTCMinutes | Builtin::DatePrototypeSetHours | Builtin::DatePrototypeSetUTCHours | Builtin::DatePrototypeSetDate | Builtin::DatePrototypeSetUTCDate | Builtin::DatePrototypeSetMonth | Builtin::DatePrototypeSetUTCMonth | Builtin::DatePrototypeSetYear | Builtin::DatePrototypeSetFullYear | Builtin::DatePrototypeSetUTCFullYear => {
            return unsupported_step(job, b, b"called outside a native frame" as &[u8]);
        },
        Builtin::Date | Builtin::DateNow | Builtin::DatePrototypeValueOf | Builtin::DatePrototypeToISOString | Builtin::DatePrototypeGetTimezoneOffset | Builtin::DatePrototypeGetTime | Builtin::DatePrototypeGetYear | Builtin::DatePrototypeGetFullYear | Builtin::DatePrototypeGetUTCFullYear | Builtin::DatePrototypeGetMonth | Builtin::DatePrototypeGetUTCMonth | Builtin::DatePrototypeGetDate | Builtin::DatePrototypeGetUTCDate | Builtin::DatePrototypeGetHours | Builtin::DatePrototypeGetUTCHours | Builtin::DatePrototypeGetMinutes | Builtin::DatePrototypeGetUTCMinutes | Builtin::DatePrototypeGetSeconds | Builtin::DatePrototypeGetUTCSeconds | Builtin::DatePrototypeGetMilliseconds | Builtin::DatePrototypeGetUTCMilliseconds | Builtin::DatePrototypeGetDay | Builtin::DatePrototypeGetUTCDay => {
            return crate::date::date_builtin(job, b, receiver, args);
        },
        _ => {
            return crate::source_vm::native_value(job.heap, id, args);
        },
    }
}

pub fn construct_array(job: &mut crate::source_vm::Job<'_>, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut a: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 1i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if ((((args).len() as i64) == 1i64) && crate::value::is_number(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize))) {
        let mut n: f64 = crate::value::num(bbp_rt::idx_nobc(&(args)[..], (0i64) as usize));
        if (!(((n >= 0.0f64) && (n <= 4294967295.0f64))) || (n != crate::gs_std_math::trunc__f64(n))) {
            (job.detail).clear();
            for &c in (b"invalid array length" as &[u8])[..].iter() {
                (job.detail).push(((c) as u16));
            }
            job.heap.fault = crate::source_vm::Fault::RangeError;
            return crate::value::js_undefined();
        }
        { let _a1 = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize); crate::source_vm::array_length(job.heap, a, _a1) };
    } else { { for (_i2, &v) in (args)[..].iter().enumerate() {
            let i: i64 = _i2 as i64;
            if !(crate::source_vm::set_element(job.heap, a, i, v)) {
                break;
            }
        } } }
    return if (job.heap.fault == crate::source_vm::Fault::None) {
        a
    } else { crate::value::js_undefined() };
}

pub fn error_type(mut b: Builtin) -> i64 {
    for (_i0, &e) in (ERROR_BUILTINS)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if (e == b) {
            return i;
        }
    }
    return -1i64;
}

pub fn construct_error(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, t: i64, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut m: crate::value::Value = arg(args, 0i64);
    let mut message: crate::value::Value = if crate::value::is_undefined(m) {
        crate::value::js_undefined()
    } else { primitive_string(job, b, m) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut e: crate::value::Value = error_object(job.heap, t, 0u32, message);
    let mut options: crate::value::Value = arg(args, 1i64);
    if ((job.heap.fault == crate::source_vm::Fault::None) && crate::value::is_object(options)) {
        let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"cause" as &[u8]);
        if ((job.heap.fault == crate::source_vm::Fault::None) && crate::source_vm::has_property(job.heap, options, k)) {
            let mut cause: crate::value::Value = data_get(job, b, options, b"cause" as &[u8]);
            if (job.heap.fault == crate::source_vm::Fault::None) {
                { let _a0 = ((crate::value::id(e)) as i64); let _a1 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(job.heap, _a0, k, cause, _a1) };
            }
        }
    }
    return if (job.heap.fault == crate::source_vm::Fault::None) {
        e
    } else { crate::value::js_undefined() };
}

pub fn data_get(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut o: crate::value::Value, name: &[u8]) -> crate::value::Value {
    
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, name);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let (mut v, mut getter) = crate::source_vm::lookup(job.heap, o, k);
    if (crate::value::is_object(getter) && (job.heap.fault == crate::source_vm::Fault::None)) {
        return unsupported_step(job, b, b"a getter" as &[u8]);
    }
    return v;
}

#[inline(always)]
pub const fn realm_row(o: i64) -> bool {
    return ((o >= 0i64) && (o < realm_nodes()));
}

pub fn property_key(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut v: crate::value::Value) -> crate::value::Value {
    let mut k: crate::value::Value = if crate::value::is_object(v) {
        primitive_string(job, b, v)
    } else { crate::source_vm::key(job.heap, v) };
    return if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::intern(job.heap, k)
    } else { crate::value::js_undefined() };
}

pub fn has_own(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut o: crate::value::Value, mut k: crate::value::Value) -> bool {
    
    if crate::value::is_string(o) {
        if crate::source_vm::key_is(job.heap, k, b"length" as &[u8]) {
            return true;
        }
        let mut i: i64 = crate::source_vm::index(job.heap, k);
        return ((i >= 0i64) && (i < crate::source_vm::str_len(&*(job.heap), o)));
    }
    if !(crate::value::is_object(o)) {
        return false;
    }
    if ({ let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::lazy_prototype(&*(job.heap), _a0) } && crate::source_vm::key_is(job.heap, k, b"prototype" as &[u8])) {
        return true;
    }
    return crate::source_vm::own_entry(job.heap, o, k).found;
}

pub fn object_tag(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value) -> crate::value::Value {
    
    if crate::value::is_undefined(receiver) {
        return crate::source_vm::text(job.heap, b"[object Undefined]" as &[u8]);
    }
    if crate::value::is_null(receiver) {
        return crate::source_vm::text(job.heap, b"[object Null]" as &[u8]);
    }
    let (mut tag, mut getter) = tag_lookup(job, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if crate::value::is_object(getter) {
        return { let _a0 = Builtin::ObjectPrototypeToString; unsupported_step(job, _a0, b"a @@toStringTag getter" as &[u8]) };
    }
    return object_tag_text(job, receiver, tag);
}

pub fn tag_lookup(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value) -> (crate::value::Value, crate::value::Value) {
    
    if (crate::value::tag(receiver) <= 1i64) {
        return (crate::value::js_undefined(), crate::value::js_undefined());
    }
    if crate::proxy::is_proxy(&*(job.heap), receiver) {
        crate::proxy::is_array_value(job, receiver);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return (crate::value::js_undefined(), crate::value::js_undefined());
        }
    }
    let mut holder: crate::value::Value = if crate::value::is_object(receiver) {
        receiver
    } else { primitive_prototype(receiver) };
    if !(crate::value::is_object(holder)) {
        { let _a0 = Builtin::ObjectPrototypeToString; unsupported_step(job, _a0, b"a Symbol or BigInt receiver" as &[u8]) };
        return (crate::value::js_undefined(), crate::value::js_undefined());
    }
    return { let _a1 = crate::value::symbol_value(4i64); crate::source_vm::lookup(job.heap, holder, _a1) };
}

pub fn object_tag_text(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value, mut tag: crate::value::Value) -> crate::value::Value {
    
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    for &c in (b"[object " as &[u8])[..].iter() {
        (units).push(((c) as u16));
    }
    if crate::value::is_string(tag) {
        crate::source_vm::append_utf16(&*(job.heap), tag, &mut units);
    } else {
        let mut wrapped: crate::value::Value = if crate::value::is_object(receiver) {
            if ({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 22i8) {
                { let _a1 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value
            } else { crate::value::js_undefined() }
        } else { receiver };
        let mut proxy: bool = crate::proxy::is_proxy(&*(job.heap), receiver);
        let mut array: bool = (proxy && crate::array_callbacks::is_array(&*(job.heap), receiver));
        let name: &[u8] = if (wrapper_type(wrapped) >= 0i64) {
            &(WRAPPER_NAMES[(wrapper_type(wrapped)) as usize].text)[..]
        } else if !(crate::value::is_object(receiver)) {
            b"Object" as &[u8]
        } else if proxy {
            if array {
                b"Array" as &[u8]
            } else if crate::proxy::proxy_callable(&*(job.heap), receiver) {
                b"Function" as &[u8]
            } else { b"Object" as &[u8] }
        } else { match { let _a2 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.kind {
                1i8 => b"Array" as &[u8],
                2i8 | 4i8 | 25i8 => b"Function" as &[u8],
                13i8 => b"Error" as &[u8],
                14i8 => b"Arguments" as &[u8],
                34i8 => b"RegExp" as &[u8],
                36i8 => b"Date" as &[u8],
                _ => b"Object" as &[u8],
            } };
        for &c in (name)[..].iter() {
            (units).push(((c) as u16));
        }
    }
    (units).push(93u16);
    if !({ let _a3 = ((units).len() as i64); crate::source_vm::charge(job.heap, _a3) }) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::string(job.heap, &(units)[..]);
}

pub fn own_descriptor(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut value: crate::value::Value, mut kv: crate::value::Value) -> crate::value::Value {
    
    if (crate::value::tag(value) <= 1i64) {
        return type_error(job, b"cannot convert to object" as &[u8]);
    }
    let mut k: crate::value::Value = property_key(job, b, kv);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut o: crate::value::Value = to_object(job, value);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if ({ let _a0 = ((crate::value::id(o)) as i64); crate::source_vm::lazy_prototype(&*(job.heap), _a0) } && crate::source_vm::key_is(job.heap, k, b"prototype" as &[u8])) {
        crate::source_vm::prepare_function(job, o, k, false);
    }
    let mut p: crate::source_vm::Own = crate::source_vm::own_entry(job.heap, o, k);
    if ((job.heap.fault != crate::source_vm::Fault::None) || !(p.found)) {
        return crate::value::js_undefined();
    }
    if is_pending(p.value) {
        pending_fault(job.heap, k);
        return crate::value::js_undefined();
    }
    return descriptor_object(job.heap, p);
}

pub fn descriptor_object(heap: &mut crate::source_vm::Heap, mut p: crate::source_vm::Own) -> crate::value::Value {
    let mut d: crate::value::Value = { let _a0 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(heap, _a0) };
    if (heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if crate::value::is_accessor(p.value) {
        let mut fns: crate::source_vm::Pair = { let _a1 = p.value; crate::source_vm::pair(&*(heap), _a1) };
        if (!({ let _a2 = ((crate::value::id(d)) as i64); let _a3 = fns.get; let _a4 = crate::source_vm::attrs_data(); realm_value(heap, _a2, b"get" as &[u8], _a3, _a4) }) || !({ let _a5 = ((crate::value::id(d)) as i64); let _a6 = fns.set; let _a7 = crate::source_vm::attrs_data(); realm_value(heap, _a5, b"set" as &[u8], _a6, _a7) })) {
            return crate::value::js_undefined();
        }
    } else if (!({ let _a8 = ((crate::value::id(d)) as i64); let _a9 = p.value; let _a10 = crate::source_vm::attrs_data(); realm_value(heap, _a8, b"value" as &[u8], _a9, _a10) }) || !({ let _a11 = ((crate::value::id(d)) as i64); let _a12 = crate::value::boolean(((p.attrs & crate::source_vm::attr_writable()) != 0u8)); let _a13 = crate::source_vm::attrs_data(); realm_value(heap, _a11, b"writable" as &[u8], _a12, _a13) })) {
        return crate::value::js_undefined();
    }
    if (!({ let _a14 = ((crate::value::id(d)) as i64); let _a15 = crate::value::boolean(((p.attrs & crate::source_vm::attr_enumerable()) != 0u8)); let _a16 = crate::source_vm::attrs_data(); realm_value(heap, _a14, b"enumerable" as &[u8], _a15, _a16) }) || !({ let _a17 = ((crate::value::id(d)) as i64); let _a18 = crate::value::boolean(((p.attrs & crate::source_vm::attr_configurable()) != 0u8)); let _a19 = crate::source_vm::attrs_data(); realm_value(heap, _a17, b"configurable" as &[u8], _a18, _a19) })) {
        return crate::value::js_undefined();
    }
    return d;
}

pub fn error_to_string(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value) -> crate::value::Value {
    
    let mut b: Builtin = Builtin::ErrorPrototypeToString;
    if !(crate::value::is_object(receiver)) {
        return type_error(job, b"not an object" as &[u8]);
    }
    let mut n: crate::value::Value = data_get(job, b, receiver, b"name" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut name: crate::value::Value = if crate::value::is_undefined(n) {
        crate::source_vm::key_named(job.heap, b"Error" as &[u8])
    } else { primitive_string(job, b, n) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut m: crate::value::Value = data_get(job, b, receiver, b"message" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut message: crate::value::Value = if crate::value::is_undefined(m) {
        crate::source_vm::key_named(job.heap, b"" as &[u8])
    } else { primitive_string(job, b, m) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    return error_text(job, name, message);
}

pub fn error_text(job: &mut crate::source_vm::Job<'_>, mut name: crate::value::Value, mut message: crate::value::Value) -> crate::value::Value {
    
    if (crate::source_vm::str_len(&*(job.heap), message) == 0i64) {
        return name;
    }
    if (crate::source_vm::str_len(&*(job.heap), name) == 0i64) {
        return message;
    }
    let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    crate::source_vm::append_utf16(&*(job.heap), name, &mut units);
    (units).push(58u16);
    (units).push(32u16);
    crate::source_vm::append_utf16(&*(job.heap), message, &mut units);
    if !({ let _a0 = ((units).len() as i64); crate::source_vm::charge(job.heap, _a0) }) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::string(job.heap, &(units)[..]);
}

pub fn core_binding(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut name: crate::value::Value) -> crate::value::Value {
    
    let mut rt: crate::value::Value = { let _a0 = job.heap.global; data_get(job, b, _a0, b"__lightNativeRuntime" as &[u8]) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut core: crate::value::Value = if crate::value::is_object(rt) {
        data_get(job, b, rt, b"core" as &[u8])
    } else { crate::value::js_undefined() };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if !(crate::value::is_object(core)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return crate::value::js_undefined();
    }
    let mut d: crate::value::Value = if crate::value::is_string(name) {
        own_descriptor(job, b, core, name)
    } else { crate::value::js_undefined() };
    if ((job.heap.fault != crate::source_vm::Fault::None) || crate::value::is_object(d)) {
        return d;
    }
    (job.detail).clear();
    {
        let mut _fi1: usize = 0;
        while _fi1 < (BUILTINS[(code(b)) as usize].name).len() {
            let _cur2 = _fi1; _fi1 += 1;
            let c: u8 = (BUILTINS[(code(b)) as usize].name)[_cur2];
            (job.detail).push(((c) as u16));
        }
    }
    for &c in (b": no core leaf " as &[u8])[..].iter() {
        (job.detail).push(((c) as u16));
    }
    if crate::value::is_string(name) {
        crate::source_vm::append_utf16(&*(job.heap), name, &mut job.detail);
    }
    job.heap.fault = crate::source_vm::Fault::NativeBoundary;
    return crate::value::js_undefined();
}

#[inline(always)]
pub const fn empty_form(o: i64) -> bool {
    return ((o >= empty_form_row(5i64)) && (o <= empty_form_row(8i64)));
}

pub fn realm_valid(nodes: &[crate::source_vm::Node], extras: &[crate::source_vm::NodeExtra], values: &[crate::value::Value], accessors: &[crate::source_vm::Pair], mut global: crate::value::Value, mut call: crate::value::Value) -> bool {
    if ((((((((nodes).len() as i64) < realm_nodes()) || (((accessors).len() as i64) <= proto_pair())) || !(crate::value::is_undefined(accessors[(0i64) as usize].get))) || !(crate::value::is_undefined(accessors[(0i64) as usize].set))) || !(crate::value::is_object(global))) || (((crate::value::id(global)) as i64) != global_row())) {
        return false;
    }
    for i in 0i64..(realm_nodes()) {
        if !({ let _a0: crate::source_vm::Node = *(&nodes[(i) as usize]); crate::source_vm::valid_storage(&_a0, extras, i) }) {
            return false;
        }
    }
    let mut kinds: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::from_slice(&[0i64, 0i64, 4i64, 1i64]);
    for (_i1, &k) in (kinds)[..].iter().enumerate() {
        let o: i64 = _i1 as i64;
        if (((nodes[(o) as usize].kind) as i64) != k) {
            return false;
        }
    }
    if (!(crate::value::is_null({ let _a2: crate::source_vm::Node = *(&nodes[(object_prototype_row()) as usize]); crate::source_vm::proto(&_a2, extras) })) || (nodes[(function_prototype_row()) as usize].function != code(Builtin::FunctionPrototype))) {
        return false;
    }
    for t in 0i64..(8i64) {
        if (((nodes[(error_prototype_row(t)) as usize].kind != 0i8) || (nodes[(error_constructor_row(t)) as usize].kind != 4i8)) || (nodes[(error_constructor_row(t)) as usize].function != code(bbp_rt::idx_nobc(&(ERROR_BUILTINS)[..], (t) as usize)))) {
            return false;
        }
    }
    let mut constructors: bbp_rt::ArenaVec<Builtin> = bbp_rt::ArenaVec::from_slice(&[Builtin::Object, Builtin::Function, Builtin::Array]);
    for (_i3, &b) in (constructors)[..].iter().enumerate() {
        let i: i64 = _i3 as i64;
        let mut o: i64 = (object_constructor_row()).wrapping_add(i);
        if ((nodes[(o) as usize].kind != 4i8) || (nodes[(o) as usize].function != code(b))) {
            return false;
        }
    }
    for (_i4, &b) in (WRAPPER_BUILTINS)[..].iter().enumerate() {
        let t: i64 = _i4 as i64;
        let p: crate::source_vm::Node = *(&nodes[(wrapper_prototype_row(t)) as usize]);
        let c: crate::source_vm::Node = *(&nodes[(wrapper_constructor_row(t)) as usize]);
        if ((((((p.kind != 22i8) || (wrapper_type(p.value) != t)) || !(crate::value::is_object(crate::source_vm::proto(&p, extras)))) || (((crate::value::id(crate::source_vm::proto(&p, extras))) as i64) != object_prototype_row())) || (c.kind != 4i8)) || (c.function != code(b))) {
            return false;
        }
    }
    let mut iterator_prototypes: bbp_rt::ArenaVec<i64> = bbp_rt::ArenaVec::from_slice(&[array_iterator_prototype_row(), string_iterator_prototype_row(), map_iterator_prototype_row(), set_iterator_prototype_row(), regexp_string_iterator_prototype_row()]);
    for &o in (iterator_prototypes)[..].iter() {
        if (((nodes[(o) as usize].kind != 0i8) || !(crate::value::is_object({ let _a5: crate::source_vm::Node = *(&nodes[(o) as usize]); crate::source_vm::proto(&_a5, extras) }))) || (((crate::value::id({ let _a6: crate::source_vm::Node = *(&nodes[(o) as usize]); crate::source_vm::proto(&_a6, extras) })) as i64) != iterator_prototype_row())) {
            return false;
        }
    }
    if ((nodes[(bigint_prototype_row()) as usize].kind != 0i8) || ({ let _a7: crate::source_vm::Node = *(&nodes[(bigint_prototype_row()) as usize]); crate::source_vm::proto(&_a7, extras) } != crate::value::object(object_prototype_row()))) {
        return false;
    }
    if (((nodes[(symbol_prototype_row()) as usize].kind != 0i8) || !(crate::value::is_object({ let _a8: crate::source_vm::Node = *(&nodes[(symbol_prototype_row()) as usize]); crate::source_vm::proto(&_a8, extras) }))) || (((crate::value::id({ let _a9: crate::source_vm::Node = *(&nodes[(symbol_prototype_row()) as usize]); crate::source_vm::proto(&_a9, extras) })) as i64) != object_prototype_row())) {
        return false;
    }
    for &o in ([reflect_row(), math_row(), json_row()])[..].iter() {
        if (((nodes[(o) as usize].kind != 0i8) || !(crate::value::is_object({ let _a10: crate::source_vm::Node = *(&nodes[(o) as usize]); crate::source_vm::proto(&_a10, extras) }))) || (((crate::value::id({ let _a11: crate::source_vm::Node = *(&nodes[(o) as usize]); crate::source_vm::proto(&_a11, extras) })) as i64) != object_prototype_row())) {
            return false;
        }
    }
    let rp: crate::source_vm::Node = *(&nodes[(regexp_prototype_row()) as usize]);
    let rt: crate::source_vm::Node = *(&nodes[(regexp_template_row()) as usize]);
    if ((((((((((rp.kind != 0i8) || !(crate::value::is_object(crate::source_vm::proto(&rp, extras)))) || (((crate::value::id(crate::source_vm::proto(&rp, extras))) as i64) != object_prototype_row())) || (rt.kind != 0i8)) || crate::source_vm::initialized(&rt)) || (crate::source_vm::shape_id(&rt) == 0u32)) || (crate::source_vm::key_count(&rt) != 1u32)) || (rt.count != 0u32)) || !(crate::value::is_null(crate::source_vm::proto(&rt, extras)))) || !(crate::source_vm::same_bits(rt.value, crate::value::number(0.0f64)))) {
        return false;
    }
    for &o in ([map_prototype_row(), set_prototype_row(), weak_map_prototype_row(), weak_set_prototype_row(), date_prototype_row()])[..].iter() {
        if (((nodes[(o) as usize].kind != 0i8) || !(crate::value::is_object({ let _a12: crate::source_vm::Node = *(&nodes[(o) as usize]); crate::source_vm::proto(&_a12, extras) }))) || (((crate::value::id({ let _a13: crate::source_vm::Node = *(&nodes[(o) as usize]); crate::source_vm::proto(&_a13, extras) })) as i64) != object_prototype_row())) {
            return false;
        }
    }
    for i in 0i64..((view_prototype_row(12i64)).wrapping_sub(buffer_prototype_row())) {
        let mut o: i64 = (buffer_prototype_row()).wrapping_add(i);
        let mut p: i64 = if (o <= view_prototype_row(0i64)) {
            object_prototype_row()
        } else { typed_prototype_row() };
        if (((nodes[(o) as usize].kind != 0i8) || !(crate::value::is_object({ let _a14: crate::source_vm::Node = *(&nodes[(o) as usize]); crate::source_vm::proto(&_a14, extras) }))) || (((crate::value::id({ let _a15: crate::source_vm::Node = *(&nodes[(o) as usize]); crate::source_vm::proto(&_a15, extras) })) as i64) != p)) {
            return false;
        }
    }
    for &mapped in ([false, true])[..].iter() {
        let t: crate::source_vm::Node = *(&nodes[(arguments_template_row(mapped)) as usize]);
        if (((((((((((t.kind != 14i8) || crate::source_vm::initialized(&t)) || (crate::source_vm::shape_id(&t) == 0u32)) || (crate::source_vm::key_count(&t) != 3u32)) || (t.count != 0u32)) || !(crate::source_vm::implicit_parent(&t))) || !(crate::source_vm::same_bits(t.value, crate::value::number(0.0f64)))) || (crate::source_vm::key_capacity(&t, extras) < 2u32)) || ((((t.keys).wrapping_add(2u32)) as i64) > ((values).len() as i64))) || !(crate::value::is_object(values[(t.keys) as usize]))) || (((crate::value::id(values[(t.keys) as usize])) as i64) != realm_function_row(Builtin::ArrayPrototypeValues))) {
            return false;
        }
    }
    if (nodes[(array_unscopables_row()) as usize].kind != 0i8) {
        return false;
    }
    if ((((nodes[(async_iterator_row()) as usize].kind != 0i8) || ({ let _a16: crate::source_vm::Node = *(&nodes[(async_iterator_row()) as usize]); crate::source_vm::proto(&_a16, extras) } != crate::value::object(object_prototype_row()))) || (nodes[(async_generator_row()) as usize].kind != 0i8)) || ({ let _a17: crate::source_vm::Node = *(&nodes[(async_generator_row()) as usize]); crate::source_vm::proto(&_a17, extras) } != crate::value::object(async_iterator_row()))) {
        return false;
    }
    for k in 0i64..(3i64) {
        let n: crate::source_vm::Node = *(&nodes[(function_kind_prototype_row(k)) as usize]);
        if (((n.kind != 0i8) || !(crate::value::is_object(crate::source_vm::proto(&n, extras)))) || (((crate::value::id(crate::source_vm::proto(&n, extras))) as i64) != function_prototype_row())) {
            return false;
        }
    }
    for (_i18, &m) in (REALM_FUNCTIONS)[..].iter().enumerate() {
        let j: i64 = _i18 as i64;
        let mut o: i64 = (fixed_rows()).wrapping_add(j);
        if (((nodes[(o) as usize].kind != 4i8) || !(builtin_code_is(nodes[(o) as usize].function, m.which))) || ((m.which == Builtin::FunctionPrototypeCall) && (!(crate::value::is_object(call)) || (((crate::value::id(call)) as i64) != o)))) {
            return false;
        }
    }
    let pp: crate::source_vm::Pair = *(&accessors[(proto_pair()) as usize]);
    let mut getter: i64 = realm_function_row(Builtin::ObjectPrototypeProtoGetter);
    let mut setter: i64 = realm_function_row(Builtin::ObjectPrototypeProtoSetter);
    if (((!(crate::value::is_object(pp.get)) || (((crate::value::id(pp.get)) as i64) != getter)) || !(crate::value::is_object(pp.set))) || (((crate::value::id(pp.set)) as i64) != setter)) {
        return false;
    }
    let e: crate::source_vm::Node = *(&nodes[(exception_info_prototype_row()) as usize]);
    if (((e.kind != 0i8) || !(crate::value::is_object(crate::source_vm::proto(&e, extras)))) || (((crate::value::id(crate::source_vm::proto(&e, extras))) as i64) != error_prototype_row(0i64))) {
        return false;
    }
    let f: crate::source_vm::Node = *(&nodes[(exception_info_constructor_row()) as usize]);
    if (((f.kind != 4i8) || (f.function != code(Builtin::ExceptionInfo))) || !(crate::source_vm::implicit_parent(&f))) {
        return false;
    }
    let t: crate::source_vm::Node = *(&nodes[(exception_info_to_string_row()) as usize]);
    if (((t.kind != 4i8) || (t.function != code(Builtin::ExceptionInfoPrototypeToString))) || !(crate::source_vm::implicit_parent(&t))) {
        return false;
    }
    for k in (5i64)..(9i64) {
        let n: crate::source_vm::Node = *(&nodes[(empty_form_row(k)) as usize]);
        if ((((((((((((n.kind) as i64) != k) || (n.count != 0u32)) || (n.length != 0u32)) || !(crate::value::is_undefined(crate::source_vm::metadata(&n, extras)))) || (crate::source_vm::key_count(&n) != 0u32)) || (crate::source_vm::key_capacity(&n, extras) != 0u32)) || (crate::source_vm::shape_id(&n) != 0u32)) || crate::source_vm::initialized(&n)) || (crate::source_vm::form_origin(&n) != -1i64)) || (crate::source_vm::site_row(&n) != crate::value::no_row())) {
            return false;
        }
    }
    return true;
}

#[inline(always)]
pub const fn builtin_count() -> i64 {
    return 470i64;
}

pub fn construct_exception_info(job: &mut crate::source_vm::Job<'_>, mut nt: crate::value::Value, args: &[crate::value::Value], resolved: bool, mut prototype: crate::value::Value) -> crate::value::Value {
    let mut proto: crate::value::Value = if resolved {
        prototype
    } else { crate::source_vm::construct_prototype(job, nt) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut o: crate::value::Value = { let _a0 = crate::source_vm::with_parent(crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }, crate::source_vm::compact_link(if crate::value::is_object(proto) {
        proto
    } else { crate::value::object(object_prototype_row()) })); crate::source_vm::allocate(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut fields: [crate::value::Value; 3] = [arg(args, 0i64), arg(args, 1i64), arg(args, 2i64)];
    return { let _a1 = Builtin::ExceptionInfo; exception_info(job, _a1, &(fields)[..], o) };
}

pub fn exception_info(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, fields: &[crate::value::Value], mut receiver: crate::value::Value) -> crate::value::Value {
    
    let mut m: crate::value::Value = { let _a0 = fields[(0i64) as usize]; crate::source_vm::form_value(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if !(crate::value::is_undefined(m)) {
        primitive_string(job, b, m);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    let mut e: crate::value::Value = if (crate::value::tag(receiver) <= 1i64) {
        job.heap.global
    } else { to_object(job, receiver) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if !({ let _a1 = ((crate::value::id(e)) as i64); crate::source_vm::writable(&*(job), _a1) }) {
        { let _a2 = crate::value::js_undefined(); crate::source_vm::image_write(job, _a2, b"an ExceptionInfo's fields" as &[u8]) };
        return crate::value::js_undefined();
    }
    let mut names: [Name; 3] = [Name { text: bbp_rt::InlineVec::from_slice(b"message"), }, Name { text: bbp_rt::InlineVec::from_slice(b"data"), }, Name { text: bbp_rt::InlineVec::from_slice(b"cause"), }];
    for (_i3, &v) in (fields)[..].iter().enumerate() {
        let i: i64 = _i3 as i64;
        if !(exception_info_field(job, b, e, &(names[(i) as usize].text)[..], v)) {
            return crate::value::js_undefined();
        }
    }
    for &f in (COPIED_ERROR_FIELDS)[..].iter() {
        let mut v: crate::value::Value = { let _a4 = crate::value::object(error_prototype_row(0i64)); data_get(job, b, _a4, &(f.text)[..]) };
        if ((job.heap.fault != crate::source_vm::Fault::None) || !(exception_info_field(job, b, e, &(f.text)[..], v))) {
            return crate::value::js_undefined();
        }
    }
    return e;
}

pub fn exception_info_field(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut e: crate::value::Value, name: &[u8], mut v: crate::value::Value) -> bool {
    
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, name);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    crate::source_vm::prepare_function(job, e, k, true);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let (mut setter, mut ok) = crate::source_vm::write(job.heap, e, k, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    if crate::value::is_object(setter) {
        unsupported_step(job, b, b"a setter on its receiver" as &[u8]);
        return false;
    }
    if !(ok) {
        crate::source_vm::refused_write(job, e, k);
        return false;
    }
    crate::source_vm::record(job, e, k, v);
    return (job.heap.fault == crate::source_vm::Fault::None);
}

pub fn wrapper_value(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, t: i64, args: &[crate::value::Value], construct: bool) -> crate::value::Value {
    
    let mut v: crate::value::Value = { let _a0 = arg(args, 0i64); crate::source_vm::form_value(job.heap, _a0) };
    if (t == 2i64) {
        return crate::value::boolean(crate::source_vm::truthy(&*(job.heap), v));
    }
    if (t == 0i64) {
        if (((args).len() as i64) == 0i64) {
            return crate::value::number(0.0f64);
        }
        if crate::value::is_bigint(v) {
            return crate::value::number(crate::bigint::big_number(&*(job.heap), v));
        }
        let mut n: f64 = primitive_number(job, b, v);
        return if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::value::number(n)
        } else { crate::value::js_undefined() };
    }
    if (((args).len() as i64) == 0i64) {
        return crate::source_vm::key_named(job.heap, b"" as &[u8]);
    }
    if (crate::value::is_symbol(v) && !(construct)) {
        let mut units: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
        crate::source_vm::append_descriptive(&*(job.heap), v, &mut units);
        if !({ let _a1 = ((units).len() as i64); crate::source_vm::units_fit(&*(job.heap), _a1) }) {
            crate::source_vm::memory(job.heap);
            return crate::value::js_undefined();
        }
        return crate::source_vm::string(job.heap, &(units)[..]);
    }
    if crate::value::is_object(v) {
        return { let _a2 = if crate::source_vm::convertible(&*(job.heap), v) {
            b"ToString of an object outside a call instruction" as &[u8]
        } else { b"ToString of a light-cljs runtime value" as &[u8] }; unsupported_step(job, b, _a2) };
    }
    if crate::value::is_symbol(v) {
        return type_error(job, b"Cannot convert a Symbol value to a string" as &[u8]);
    }
    return crate::source_vm::to_string(job.heap, v);
}

pub fn this_primitive(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, t: i64, mut receiver: crate::value::Value) -> crate::value::Value {
    
    let mut p: crate::value::Value = if (crate::value::is_object(receiver) && ({ let _a0 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 22i8)) {
        { let _a1 = ((crate::value::id(receiver)) as i64); crate::source_vm::node(&*(job.heap), _a1) }.value
    } else { receiver };
    if (wrapper_type(p) == t) {
        return p;
    }
    return type_error(job, match t {
        0i64 => b"not a number" as &[u8],
        1i64 => b"not a string" as &[u8],
        _ => b"not a boolean" as &[u8],
    });
}

pub fn number_to_string(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut x: crate::value::Value = this_primitive(job, b, 0i64, receiver);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut r: crate::value::Value = { let _a0 = arg(args, 0i64); crate::source_vm::form_value(job.heap, _a0) };
    if (crate::value::is_undefined(r) && ((b == Builtin::NumberPrototypeToString) || (b == Builtin::NumberPrototypeToPrecision))) {
        return crate::source_vm::to_string(job.heap, x);
    }
    if !(number_digit_conversion_allowed(job, b, r)) {
        return crate::value::js_undefined();
    }
    let mut n: f64 = primitive_number(job, b, r);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut count: f64 = crate::coerce::to_integer_or_infinity(n);
    let mut value: f64 = crate::value::num(x);
    let mut finite: bool = (((value == value) && (value <= 1.7976931348623157e+308f64)) && (value >= -1.7976931348623157e+308f64));
    if (!(finite) && ((b == Builtin::NumberPrototypeToExponential) || (b == Builtin::NumberPrototypeToPrecision))) {
        return crate::source_vm::to_string(job.heap, x);
    }
    let mut minimum: i64 = if (b == Builtin::NumberPrototypeToString) {
        2i64
    } else if (b == Builtin::NumberPrototypeToPrecision) {
        1i64
    } else { 0i64 };
    let mut maximum: i64 = if (b == Builtin::NumberPrototypeToString) {
        36i64
    } else { 100i64 };
    if ((count < ((minimum) as f64)) || (count > ((maximum) as f64))) {
        (job.detail).clear();
        let message: &[u8] = if (b == Builtin::NumberPrototypeToString) {
            b"radix must be between 2 and 36" as &[u8]
        } else { b"number of digits out of range" as &[u8] };
        for &c in (message)[..].iter() {
            (job.detail).push(((c) as u16));
        }
        job.heap.fault = crate::source_vm::Fault::RangeError;
        return crate::value::js_undefined();
    }
    let mut text: bbp_rt::ArenaVec<u8> = bbp_rt::ArenaVec::new();
    let mut work: i64 = 0i64;
    match b {
        Builtin::NumberPrototypeToString => {
            work = { let _a1 = ((count) as i64); crate::number_text::append_radix(&mut text, value, _a1) };
        },
        Builtin::NumberPrototypeToFixed => {
            work = { let _a2 = ((count) as i64); crate::number_text::append_fixed(&mut text, value, _a2) };
        },
        Builtin::NumberPrototypeToExponential => {
            work = { let _a3 = if crate::value::is_undefined(r) {
                0i64
            } else { (((count) as i64)).wrapping_add(1i64) }; crate::number_text::append_significant(&mut text, value, _a3, true) };
        },
        Builtin::NumberPrototypeToPrecision => {
            work = { let _a4 = ((count) as i64); crate::number_text::append_significant(&mut text, value, _a4, false) };
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return crate::value::js_undefined();
        },
    }
    if !(crate::source_vm::charge(job.heap, work)) {
        return crate::value::js_undefined();
    }
    return crate::source_vm::text(job.heap, &(text)[..]);
}

pub fn number_digit_conversion_allowed(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut v: crate::value::Value) -> bool {
    let method: &[u8] = match b {
        Builtin::NumberPrototypeToFixed => b"toFixed" as &[u8],
        Builtin::NumberPrototypeToExponential => b"toExponential" as &[u8],
        Builtin::NumberPrototypeToPrecision => b"toPrecision" as &[u8],
        _ => {
            return true;
        },
    };
    if (!(crate::value::is_string(v)) || (crate::source_vm::str_len(&*(job.heap), v) <= 4096i64)) {
        return true;
    }
    (job.detail).clear();
    for &c in (method)[..].iter() {
        (job.detail).push(((c) as u16));
    }
    for &c in (b" digit conversion limit of 4096 UTF-16 units exceeded" as &[u8])[..].iter() {
        (job.detail).push(((c) as u16));
    }
    job.heap.fault = crate::source_vm::Fault::RangeError;
    return false;
}

pub fn ex_info(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    if ((((args).len() as i64) != 2i64) && (((args).len() as i64) != 3i64)) {
        return { let _a0 = ((args).len() as i64); arity_error(job, _a0) };
    }
    let mut fields: [crate::value::Value; 3] = [args[(0i64) as usize], args[(1i64) as usize], if (((args).len() as i64) == 3i64) {
            bbp_rt::idx_nobc(&(args)[..], (2i64) as usize)
        } else { crate::source_vm::nil() }];
    return { let _a1 = crate::value::object(exception_info_constructor_row()); let _a2 = crate::value::js_hole(); construct_exception_info(job, _a1, &(fields)[..], false, _a2) };
}

pub fn arity_error(job: &mut crate::source_vm::Job<'_>, n: i64) -> crate::value::Value {
    let mut digits: bbp_rt::ArenaVec<u16> = bbp_rt::ArenaVec::new();
    let mut m: i64 = n;
    loop {
        { let _pv0 = (((48i64).wrapping_add(bbp_rt::euclid_mod(m, 10i64))) as u16); (digits).push(_pv0) };
        m = (m / 10i64);
        if (m == 0i64) {
            break;
        }
    }
    crate::gs_std_std::reverse__u16(&mut (digits)[..]);
    return runtime_error(job, b"Invalid arity: " as &[u8], &(digits)[..]);
}

pub fn ex_field(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut v: crate::value::Value) -> crate::value::Value {
    
    let mut x: crate::value::Value = crate::source_vm::form_value(job.heap, v);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut p: crate::value::Value = crate::value::object(if (b == Builtin::ExMessage) {
        error_prototype_row(0i64)
    } else { exception_info_prototype_row() });
    if !(inherits(job, x, p)) {
        return if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::nil()
        } else { crate::value::js_undefined() };
    }
    return { let _a0 = if (b == Builtin::ExData) {
        b"data" as &[u8]
    } else if (b == Builtin::ExCause) {
        b"cause" as &[u8]
    } else { b"message" as &[u8] }; data_get(job, b, x, _a0) };
}

pub fn inherits(job: &mut crate::source_vm::Job<'_>, mut x: crate::value::Value, mut p: crate::value::Value) -> bool {
    
    if (!(crate::value::is_object(p)) || !(crate::source_vm::instance_kind(&*(job.heap), x))) {
        return false;
    }
    let mut at: crate::value::Value = x;
    loop {
        if ({ let _a0 = ((crate::value::id(at)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind == 24i8) {
            crate::proxy::proxy_fault(job.heap, 0i64);
            return false;
        }
        let mut q: crate::value::Value = { let _a1 = ((crate::value::id(at)) as i64); prototype(&*(job.heap), _a1) };
        if !(crate::value::is_object(q)) {
            return false;
        }
        if (crate::value::id(q) == crate::value::id(p)) {
            return true;
        }
        if (!(crate::source_vm::charge(job.heap, 1i64)) || !(crate::source_vm::instance_kind(&*(job.heap), q))) {
            return false;
        }
        at = q;
    }
}

pub fn get_in(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    
    if ((((args).len() as i64) != 2i64) && (((args).len() as i64) != 3i64)) {
        return { let _a0 = ((args).len() as i64); arity_error(job, _a0) };
    }
    let mut path: crate::value::Value = { let _a1 = args[(1i64) as usize]; crate::source_vm::form_value(job.heap, _a1) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    if (crate::value::tag(path) <= 1i64) {
        return bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    }
    let mut kind: i64 = crate::source_vm::form_kind(job.heap, path);
    if (((kind != 5i64) && (kind != 6i64)) && (kind != 12i64)) {
        if (crate::source_vm::seq_error(job.heap, path) == crate::source_vm::CoreError::NotSeqable) {
            crate::source_vm::not_seqable(job, path);
            return crate::value::js_undefined();
        }
        return unsupported_step(job, b, b"a path that is not a list or vector" as &[u8]);
    }
    let mut start: i64 = (({ let _a2 = ((crate::value::id(path)) as i64); crate::source_vm::node(&*(job.heap), _a2) }.start) as i64);
    let mut count: i64 = (({ let _a3 = ((crate::value::id(path)) as i64); crate::source_vm::node(&*(job.heap), _a3) }.count) as i64);
    let mut value: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    for i in 0i64..(count) {
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return crate::value::js_undefined();
        }
        value = { let _a4 = { let _a5 = (start).wrapping_add(i); crate::source_vm::slot(&*(job.heap), _a5) }; let _a6 = if (((args).len() as i64) == 3i64) {
            crate::value::js_hole()
        } else { crate::source_vm::nil() }; crate::source_vm::form_get(job.heap, value, _a4, _a6) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if crate::value::is_hole(value) {
            return args[(2i64) as usize];
        }
    }
    return value;
}

pub fn into(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    
    if (((args).len() as i64) != 2i64) {
        return { let _a0 = ((code(b)) as i64); crate::source_vm::native_value(job.heap, _a0, args) };
    }
    let mut to: crate::value::Value = bbp_rt::idx_nobc(&(args)[..], (0i64) as usize);
    let mut given: crate::value::Value = { let _a1 = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize); crate::source_vm::form_value(job.heap, _a1) };
    if !(crate::source_vm::seq_source(job, given)) {
        return crate::value::js_undefined();
    }
    let mut count: i64 = crate::source_vm::form_count(job.heap, given);
    let mut source: i64 = crate::source_vm::form_kind(job.heap, given);
    if (count == 0i64) {
        return to;
    }
    let mut from: crate::value::Value = if (((source == 7i64) || (source == 8i64)) || crate::form_ops::record_value(job.heap, given)) {
        crate::source_vm::form_sequence(job.heap, given, 0i64, true)
    } else { given };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    let mut target: i64 = crate::source_vm::form_kind(job.heap, to);
    if ((crate::value::tag(crate::source_vm::form_value(job.heap, to)) > 1i64) && !(((((target >= 5i64) && (target <= 8i64)) || (target == 12i64)) || crate::form_ops::record_value(job.heap, to)))) {
        let mut none: [u16; 0] = [];
        return runtime_error(job, b"No protocol method ICollection/-conj defined for this value" as &[u8], &(none)[..]);
    }
    let mut out: crate::value::Value = to;
    for i in 0i64..(count) {
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return crate::value::js_undefined();
        }
        let mut item: crate::value::Value = { let _a2 = crate::value::js_null(); crate::source_vm::form_nth(job.heap, from, i, _a2) };
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if (crate::source_vm::form_kind(job.heap, out) == 7i64) {
            let (mut e, mut culprit) = crate::source_vm::conj_error(job.heap, out, item);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            if (e == crate::source_vm::CoreError::NotSeqable) {
                crate::source_vm::not_seqable(job, culprit);
                return crate::value::js_undefined();
            }
            if (e == crate::source_vm::CoreError::Boundary) {
                job.heap.fault = crate::source_vm::Fault::NativeBoundary;
                return crate::value::js_undefined();
            }
            if (e != crate::source_vm::CoreError::None) {
                return crate::source_vm::core_raise(job, e);
            }
            out = crate::source_vm::map_conj(job.heap, out, item);
        } else if crate::form_ops::record_value(job.heap, out) {
            let mut e: crate::source_vm::CoreError = crate::form_ops::record_conj_error(job.heap, item);
            if (e == crate::source_vm::CoreError::Boundary) {
                job.heap.fault = crate::source_vm::Fault::NativeBoundary;
                return crate::value::js_undefined();
            }
            if (e != crate::source_vm::CoreError::None) {
                return crate::source_vm::core_raise(job, e);
            }
            out = { let _a3 = crate::source_vm::form_value(job.heap, out); crate::form_ops::record_conj(job.heap, _a3, item) };
        } else {
            out = crate::source_vm::form_conj(job.heap, out, item);
        }
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
    }
    return out;
}

pub fn core_range(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    
    if (((args).len() as i64) > 3i64) {
        return { let _a0 = ((args).len() as i64); arity_error(job, _a0) };
    }
    if (((args).len() as i64) == 0i64) {
        return unsupported_step(job, b, b"an endless range" as &[u8]);
    }
    let mut bounds: [f64; 3] = [0.0f64, 0.0f64, 1.0f64];
    for (_i1, &v) in (args)[..].iter().enumerate() {
        let i: i64 = _i1 as i64;
        let mut x: crate::value::Value = crate::source_vm::form_value(job.heap, v);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return crate::value::js_undefined();
        }
        if !(crate::value::is_number(x)) {
            return unsupported_step(job, b, b"a range of a value that is no number" as &[u8]);
        }
        { let _ix2 = (if (((args).len() as i64) == 1i64) {
            1i64
        } else { i }) as usize; let _rhs3 = crate::value::num(x); bounds[_ix2] = _rhs3; }
    }
    let mut first: f64 = bbp_rt::idx_nobc(&(bounds)[..], (0i64) as usize);
    let mut end: f64 = bbp_rt::idx_nobc(&(bounds)[..], (1i64) as usize);
    let mut step: f64 = bbp_rt::idx_nobc(&(bounds)[..], (2i64) as usize);
    if if (step > 0.0f64) {
        (end <= first)
    } else if (step < 0.0f64) {
        (end >= first)
    } else { (end == first) } {
        return { let _a4 = crate::source_vm::Node { kind: 0i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: 0u32, start: 0u32, count: 0u32, value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::form_collection(job.heap, 5i64, &[], _a4) };
    }
    if (!((step > 0.0f64)) && !((step < 0.0f64))) {
        return unsupported_step(job, b, b"an endless range" as &[u8]);
    }
    let mut values: bbp_rt::ArenaVec<crate::value::Value> = bbp_rt::ArenaVec::new();
    let mut x: f64 = first;
    loop {
        if !({ let _a5 = (((values).len() as i64)).wrapping_add(1i64); crate::source_vm::values_fit(&*(job.heap), _a5) }) {
            crate::source_vm::memory(job.heap);
            return crate::value::js_undefined();
        }
        if !(crate::source_vm::charge(job.heap, 1i64)) {
            return crate::value::js_undefined();
        }
        { let _pv6 = crate::value::number(x); (values).push(_pv6) };
        let mut next: f64 = (x + step);
        if !(if (step > 0.0f64) {
            (next < end)
        } else { (next > end) }) {
            break;
        }
        x = next;
    }
    if !(crate::source_vm::nodes_fit(&*(job.heap), 1i64)) {
        crate::source_vm::memory(job.heap);
        return crate::value::js_undefined();
    }
    let mut start: i64 = { let _a7 = crate::value::js_undefined(); crate::source_vm::add_values(job.heap, &(values)[..], 0i64, _a7) };
    let mut flavor: i64 = if ((range_integer(first) && range_integer(end)) && range_integer(step)) {
        1i64
    } else { 0i64 };
    return { let _a8 = crate::source_vm::Node { kind: 12i8, flags: 0u8, small: 0u8, tail: 0u8, link: 0u32, shape_or_count: 0u32, keys: 0u32, function: 0u32, length: ((flavor) as u32), start: ((start) as u32), count: ((((values).len() as i64)) as u32), value: crate::value::js_undefined(), namespace_value: crate::value::js_null(), }; crate::source_vm::allocate(job.heap, _a8) };
}

pub fn range_integer(x: f64) -> bool {
    return (((x == crate::gs_std_math::trunc__f64(x)) && (x < 1e+21f64)) && (x > -1e+21f64));
}

pub fn number_builtin(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    
    let mut v: crate::value::Value = { let _a0 = arg(args, 0i64); crate::source_vm::form_value(job.heap, _a0) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    match b {
        Builtin::IsNaN | Builtin::IsFinite => {
            let mut n: f64 = primitive_number(job, b, v);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            return crate::value::boolean(if (b == Builtin::IsNaN) {
                (n != n)
            } else { ((n - n) == 0.0f64) });
        },
        Builtin::NumberIsNaN => {
            return crate::value::boolean((crate::value::is_number(v) && (crate::value::num(v) != crate::value::num(v))));
        },
        Builtin::NumberIsFinite => {
            return crate::value::boolean((crate::value::is_number(v) && ((crate::value::num(v) - crate::value::num(v)) == 0.0f64)));
        },
        Builtin::NumberIsInteger | Builtin::NumberIsSafeInteger => {
            if !(crate::value::is_number(v)) {
                return crate::value::boolean(false);
            }
            let mut n: f64 = crate::value::num(v);
            if (!(((n - n) == 0.0f64)) || (crate::gs_std_math::trunc__f64(n) != n)) {
                return crate::value::boolean(false);
            }
            return crate::value::boolean(((b == Builtin::NumberIsInteger) || ((n <= 9007199254740991.0f64) && (n >= -9007199254740991.0f64))));
        },
        Builtin::ParseInt | Builtin::ParseFloat => {
            let mut s: crate::value::Value = primitive_string(job, b, v);
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return crate::value::js_undefined();
            }
            let mut radix: i64 = 0i64;
            if (b == Builtin::ParseInt) {
                let mut r: f64 = { let _a1 = { let _a2 = arg(args, 1i64); crate::source_vm::form_value(job.heap, _a2) }; primitive_number(job, b, _a1) };
                if (job.heap.fault != crate::source_vm::Fault::None) {
                    return crate::value::js_undefined();
                }
                radix = crate::source_vm::to_int32(r);
            }
            let mut n: i64 = crate::source_vm::str_len(&*(job.heap), s);
            let mut start: i64 = 0i64;
            while ((start < n) && crate::source_vm::str_white_space(crate::source_vm::unit(&*(job.heap), s, start))) {
                start = (start).wrapping_add(1i64);
            }
            let mut h: crate::source_vm::Str = { let _a3 = ((crate::value::sid(s)) as i64); crate::source_vm::header(&*(job.heap), _a3) };
            let mut value: f64 = 0.0f64;
            let mut read: i64 = 0i64;
            if h.wide {
                let t: &[u16] = &(crate::source_vm::wide_run(&*(job.heap), h))[(start) as usize..];
                if (b == Builtin::ParseInt) {
                    { let (_ma4_0, _ma4_1) = crate::number_text::parse_int__u16(t, radix); value = _ma4_0; read = _ma4_1; }
                } else {
                    { let (_ma5_0, _ma5_1) = crate::number_text::parse_float__u16(t); value = _ma5_0; read = _ma5_1; }
                }
            } else {
                let t: &[u8] = &(crate::source_vm::narrow_run(&*(job.heap), h))[(start) as usize..];
                if (b == Builtin::ParseInt) {
                    { let (_ma6_0, _ma6_1) = crate::number_text::parse_int__u8(t, radix); value = _ma6_0; read = _ma6_1; }
                } else {
                    { let (_ma7_0, _ma7_1) = crate::number_text::parse_float__u8(t); value = _ma7_0; read = _ma7_1; }
                }
            }
            if !({ let _a8 = (start).wrapping_add(read); crate::source_vm::charge(job.heap, _a8) }) {
                return crate::value::js_undefined();
            }
            return crate::value::number(value);
        },
        _ => {
            job.heap.fault = crate::source_vm::Fault::InvalidState;
            return crate::value::js_undefined();
        },
    }
}

pub fn unnamed_boundary(job: &mut crate::source_vm::Job<'_>, id: i64, args: &[crate::value::Value]) {
    if (((id < 0i64) || (id >= 470i64)) || (BUILTINS[(id) as usize].which != Builtin::MapSeq)) {
        crate::source_vm::builtin_boundary(job, id, b"unsupported arguments" as &[u8]);
        return;
    }
    job.heap.fault = crate::source_vm::Fault::None;
    let mut kind: i64 = if (((args).len() as i64) == 2i64) {
        { let _a0 = bbp_rt::idx_nobc(&(args)[..], (1i64) as usize); crate::source_vm::form_kind(job.heap, _a0) }
    } else { -1i64 };
    crate::source_vm::builtin_boundary(job, id, if (((args).len() as i64) != 2i64) {
        b"no core leaf map over other than one source" as &[u8]
    } else { match kind {
            6i64 => b"no core leaf map over a vector" as &[u8],
            7i64 => b"no core leaf map over a map" as &[u8],
            8i64 => b"no core leaf map over a set" as &[u8],
            15i64 => b"no core leaf map over a lazy sequence" as &[u8],
            _ => b"no core leaf map over this source" as &[u8],
        } });
}

pub fn not_constructor(job: &mut crate::source_vm::Job<'_>, mut callee: crate::value::Value) {
    
    if !(crate::value::is_object(callee)) {
        type_error(job, b"not a function" as &[u8]);
        return;
    }
    let mut name: crate::value::Value = crate::value::js_undefined();
    if crate::array_callbacks::callable(&*(job.heap), callee) {
        let mut at: crate::value::Value = callee;
        for level in 0i64..(2i64) {
            if { let _a0 = ((crate::value::id(at)) as i64); crate::source_vm::lazy_function(&*(job.heap), _a0) } {
                name = { let _a1 = ((crate::value::id(at)) as i64); crate::source_vm::function_name(job.heap, _a1) };
                break;
            }
            let mut key: crate::value::Value = crate::source_vm::find_key(&*(job.heap), b"name" as &[u8]);
            if crate::value::is_undefined(key) {
                break;
            }
            let mut p: crate::source_vm::Own = { let _a2 = ((crate::value::id(at)) as i64); crate::source_vm::find_own(job.heap, _a2, key) };
            if (job.heap.fault != crate::source_vm::Fault::None) {
                return;
            }
            if p.found {
                name = p.value;
                break;
            }
            at = { let _a3 = ((crate::value::id(at)) as i64); prototype(&*(job.heap), _a3) };
            if !(crate::value::is_object(at)) {
                break;
            }
        }
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(crate::value::is_string(name)) {
        type_error(job, b"not a constructor" as &[u8]);
        return;
    }
    (job.detail).clear();
    let mut bytes: i64 = 0i64;
    let mut i: i64 = 0i64;
    while ((i < crate::source_vm::str_len(&*(job.heap), name)) && (bytes < 255i64)) {
        let mut u: u16 = crate::source_vm::unit(&*(job.heap), name, i);
        if (u == 0u16) {
            break;
        }
        let mut pair: bool = (((((u >= 55296u16) && (u <= 56319u16)) && ((i).wrapping_add(1i64) < crate::source_vm::str_len(&*(job.heap), name))) && ({ let _a4 = (i).wrapping_add(1i64); crate::source_vm::unit(&*(job.heap), name, _a4) } >= 56320u16)) && ({ let _a5 = (i).wrapping_add(1i64); crate::source_vm::unit(&*(job.heap), name, _a5) } <= 57343u16));
        let mut width: i64 = if pair {
            4i64
        } else if (u < 128u16) {
            1i64
        } else if (u < 2048u16) {
            2i64
        } else { 3i64 };
        if ((bytes).wrapping_add(width) > 255i64) {
            (job.detail).push(65533u16);
            bytes = 255i64;
            break;
        }
        (job.detail).push(u);
        if pair {
            i = (i).wrapping_add(1i64);
            { let _pv6 = crate::source_vm::unit(&*(job.heap), name, i); (job.detail).push(_pv6) };
        }
        bytes = (bytes).wrapping_add(width);
        i = (i).wrapping_add(1i64);
    }
    for &c in (b" is not a constructor" as &[u8])[..].iter() {
        if (bytes == 255i64) {
            break;
        }
        (job.detail).push(((c) as u16));
        bytes = (bytes).wrapping_add(1i64);
    }
    job.heap.fault = crate::source_vm::Fault::TypeError;
}

pub fn wrapper_primitive(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    return { let _a0 = wrapper_index(b); wrapper_value(job, b, _a0, args, true) };
}

pub fn wrapper_index(mut b: Builtin) -> i64 {
    let mut t: i64 = 0i64;
    for (_i0, &w) in (WRAPPER_BUILTINS)[..].iter().enumerate() {
        let i: i64 = _i0 as i64;
        if (w == b) {
            t = i;
        }
    }
    return t;
}

pub fn start_error(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, args: &[crate::value::Value], base: i64, mut proto: crate::value::Value) {
    
    let mut t: i64 = error_type(b);
    if (t < 0i64) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut m: crate::value::Value = arg(args, 0i64);
    let mut options: crate::value::Value = arg(args, 1i64);
    if crate::value::is_symbol(m) {
        type_error(job, b"Cannot convert a Symbol value to a string" as &[u8]);
        return;
    }
    let mut runs: bool = (crate::value::is_object(m) || cause_runs_code(job.heap, options));
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(runs) {
        let mut e: crate::value::Value = construct_error(job, b, t, args);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if crate::value::is_object(proto) {
            { let _a0 = ((crate::value::id(e)) as i64); let _a1 = crate::source_vm::compact_link(proto); crate::source_vm::set_parent(job.heap, _a0, _a1) };
        }
        (job.operands).truncate_checked((base) as usize);
        crate::source_vm::deliver(job, e);
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    let mut e: crate::value::Value = { let _a2 = crate::value::js_undefined(); error_object(job.heap, t, 0u32, _a2) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(proto) {
        { let _a3 = ((crate::value::id(e)) as i64); let _a4 = crate::source_vm::compact_link(proto); crate::source_vm::set_parent(job.heap, _a3, _a4) };
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv5 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: options, argument_count: 0i64, input: crate::value::js_undefined(), output: e, index: 0i64, native: crate::source_vm::Native::ErrorConstruct { which: b, }, }; (job.frames).push(_pv5) };
    if crate::array_methods::push_operand(job, m) {
        { let _a6 = job.frames[((((job.frames).len() as i64)).wrapping_sub(1i64)) as usize]; error_construct_step(job, _a6, b) };
    }
}

pub fn cause_runs_code(heap: &mut crate::source_vm::Heap, mut options: crate::value::Value) -> bool {
    if !(crate::value::is_object(options)) {
        return false;
    }
    let mut k: crate::value::Value = crate::source_vm::key_named(heap, b"cause" as &[u8]);
    if (heap.fault != crate::source_vm::Fault::None) {
        return false;
    }
    let mut has: bool = crate::source_vm::has_property(heap, options, k);
    if crate::proxy::proxy_pending(&*(heap), 5i64) {
        crate::proxy::take_proxy(heap);
        return true;
    }
    if ((heap.fault != crate::source_vm::Fault::None) || !(has)) {
        return false;
    }
    let (_, mut getter) = crate::source_vm::lookup(heap, options, k);
    if crate::proxy::is_hit(&*(heap), getter) {
        crate::proxy::take_proxy(heap);
    }
    return ((heap.fault == crate::source_vm::Fault::None) && crate::value::is_object(getter));
}

pub fn error_construct_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame, mut b: Builtin) {
    
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    let mut e: crate::value::Value = frame.output;
    if (!(crate::value::is_object(e)) || ({ let _a0 = ((crate::value::id(e)) as i64); crate::source_vm::node(&*(job.heap), _a0) }.kind != 13i8)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    if (frame.pc == 2i64) {
        { let _a1 = (job.operands).pop_checked(); install_error_field(job, e, b"cause" as &[u8], _a1) };
        if (job.heap.fault == crate::source_vm::Fault::None) {
            crate::source_vm::finish_native(job, frame, e);
        }
        return;
    }
    if (frame.pc == 3i64) {
        if { let _a2 = (job.operands).pop_checked(); crate::source_vm::truthy(&*(job.heap), _a2) } {
            { let _a3 = frame.receiver; error_cause(job, at, b, e, _a3) };
        } else {
            crate::source_vm::finish_native(job, frame, e);
        }
        return;
    }
    if (frame.pc != 0i64) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let (mut ready, mut m) = error_operand(job, b);
    if !(ready) {
        return;
    }
    if !(crate::value::is_undefined(m)) {
        let mut s: crate::value::Value = primitive_string(job, b, m);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        install_error_field(job, e, b"message" as &[u8], s);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
    }
    let mut options: crate::value::Value = frame.receiver;
    if crate::value::is_object(options) {
        let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"cause" as &[u8]);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut has: bool = crate::source_vm::has_property(job.heap, options, k);
        if crate::proxy::proxy_pending(&*(job.heap), 5i64) {
            job.frames[(at) as usize].pc = 3i64;
            { let _a4 = crate::value::js_undefined(); let _a5 = crate::value::js_undefined(); crate::proxy::proxy_take(job, 5i64, _a4, _a5, false) };
            return;
        }
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        if has {
            error_cause(job, at, b, e, options);
            return;
        }
    }
    crate::source_vm::finish_native(job, frame, e);
}

pub fn install_error_field(job: &mut crate::source_vm::Job<'_>, mut e: crate::value::Value, name: &[u8], mut v: crate::value::Value) {
    
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, name);
    if (((job.heap.fault == crate::source_vm::Fault::None) && !({ let _a0 = ((crate::value::id(e)) as i64); let _a1 = (crate::source_vm::attr_writable() | crate::source_vm::attr_configurable()); crate::source_vm::add_own(job.heap, _a0, k, v, _a1) })) && (job.heap.fault == crate::source_vm::Fault::None)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
    }
}

pub fn error_cause(job: &mut crate::source_vm::Job<'_>, at: i64, mut b: Builtin, mut e: crate::value::Value, mut options: crate::value::Value) {
    
    let mut k: crate::value::Value = crate::source_vm::key_named(job.heap, b"cause" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut cause, mut getter) = crate::source_vm::lookup(job.heap, options, k);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if crate::value::is_object(getter) {
        job.frames[(at) as usize].pc = 2i64;
        crate::array_callbacks::run_getter(job, b, getter, options);
        return;
    }
    install_error_field(job, e, b"cause" as &[u8], cause);
    if (job.heap.fault == crate::source_vm::Fault::None) {
        { let _a0 = job.frames[(at) as usize]; crate::source_vm::finish_native(job, _a0, e) };
    }
}

pub fn error_operand(job: &mut crate::source_vm::Job<'_>, mut b: Builtin) -> (bool, crate::value::Value) {
    
    let mut v: crate::value::Value = { let _a0 = (job.operands).pop_checked(); crate::source_vm::form_value(job.heap, _a0) };
    if !(crate::value::is_object(v)) {
        return (true, v);
    }
    if !(crate::source_vm::convertible(&*(job.heap), v)) {
        unsupported_step(job, b, b"ToString of a light-cljs runtime value" as &[u8]);
        return (false, crate::value::js_undefined());
    }
    (job.operands).push(v);
    { let _a1 = crate::source_vm::Hint::String; crate::source_vm::start_convert(job, _a1, true, 1i64, 1i64) };
    return (false, crate::value::js_undefined());
}

pub fn construct_wrapper(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, args: &[crate::value::Value]) -> crate::value::Value {
    let mut t: i64 = wrapper_index(b);
    let mut v: crate::value::Value = wrapper_value(job, b, t, args, true);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return crate::value::js_undefined();
    }
    return { let _a0 = crate::value::object(wrapper_prototype_row(t)); wrap(job, v, _a0) };
}

pub fn conditional_native(mut b: Builtin) -> bool {
    return match b {
        Builtin::Error | Builtin::EvalError | Builtin::RangeError | Builtin::ReferenceError | Builtin::SyntaxError | Builtin::TypeError | Builtin::URIError | Builtin::InternalError | Builtin::ErrorPrototypeToString | Builtin::ErrorStackGet | Builtin::ReflectDeleteProperty | Builtin::ObjectGetOwnPropertyDescriptor | Builtin::ReflectGetOwnPropertyDescriptor => true,
        _ => ((crate::object_statics::statics_conditional(b) || crate::proxy::proxy_conditional(b)) || crate::integrity::integrity_walks(b)),
    };
}

pub fn start_error_stack_get(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value, base: i64) {
    let mut ctor: crate::value::Value = crate::value::object(error_constructor_row(0i64));
    let mut key: crate::value::Value = crate::source_vm::key_named(job.heap, b"prepareStackTrace" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let (mut prep, mut getter) = crate::source_vm::lookup(job.heap, ctor, key);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (crate::value::is_undefined(getter) && crate::function_calls::is_callable(&*(job.heap), prep)) {
        let mut sites: crate::value::Value = crate::regexp_object::new_array(job.heap, &[]);
        if (job.heap.fault != crate::source_vm::Fault::None) {
            return;
        }
        let mut call_args: [crate::value::Value; 2] = [receiver, sites];
        crate::function_calls::start_bound(job, prep, ctor, &call_args[..], base, false);
        return;
    }
    start_error_text(job, receiver, base);
}

pub fn start_conditional_native(job: &mut crate::source_vm::Job<'_>, mut b: Builtin, mut receiver: crate::value::Value, args: &[crate::value::Value], base: i64) {
    if crate::proxy::proxy_conditional(b) {
        crate::proxy::start_proxy_conditional(job, b, receiver, args, base);
        return;
    }
    if crate::integrity::integrity_walks(b) {
        crate::integrity::start_integrity(job, b, args, base);
        return;
    }
    if crate::object_statics::statics_conditional(b) {
        crate::object_statics::start_statics(job, b, receiver, args, base);
        return;
    }
    if (b == Builtin::ErrorStackGet) {
        start_error_stack_get(job, receiver, base);
        return;
    }
    if (b == Builtin::ErrorPrototypeToString) {
        start_error_text(job, receiver, base);
        return;
    }
    if (b == Builtin::ReflectDeleteProperty) {
        crate::descriptors::start_reflect_delete(job, b, args, base);
        return;
    }
    if crate::descriptors::own_descriptor_reads(b) {
        crate::descriptors::start_own_descriptor(job, b, args, base);
        return;
    }
    { let _a0 = crate::value::js_hole(); start_error(job, b, args, base, _a0) };
}

pub fn start_error_text(job: &mut crate::source_vm::Job<'_>, mut receiver: crate::value::Value, base: i64) {
    
    let mut b: Builtin = Builtin::ErrorPrototypeToString;
    if !(crate::value::is_object(receiver)) {
        type_error(job, b"not an object" as &[u8]);
        return;
    }
    let (mut name_runs, mut n) = read_runs_code(job.heap, receiver, b"name" as &[u8]);
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    let mut runs: bool = name_runs;
    if (!(runs) && !(crate::value::is_symbol(n))) {
        let (mut message_runs, _) = read_runs_code(job.heap, receiver, b"message" as &[u8]);
        runs = message_runs;
    }
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if !(runs) {
        let mut v: crate::value::Value = error_to_string(job, receiver);
        if (job.heap.fault == crate::source_vm::Fault::None) {
            (job.operands).truncate_checked((base) as usize);
            crate::source_vm::deliver(job, v);
        }
        return;
    }
    if (((job.frames).len() as i64) >= job.heap.limits.frames) {
        job.heap.fault = crate::source_vm::Fault::StackLimit;
        return;
    }
    (job.operands).truncate_checked((base) as usize);
    { let _pv0 = crate::source_vm::Frame { function: -1i64, pc: 0i64, local_base: ((job.locals).len() as i64), operand_base: base, callee: crate::value::js_undefined(), receiver: receiver, argument_count: 0i64, input: crate::value::js_undefined(), output: crate::value::js_undefined(), index: 0i64, native: crate::source_vm::Native::ErrorText, }; (job.frames).push(_pv0) };
    crate::array_methods::get_named(job, b, receiver, b"name" as &[u8]);
}

pub fn read_runs_code(heap: &mut crate::source_vm::Heap, mut o: crate::value::Value, name: &[u8]) -> (bool, crate::value::Value) {
    let mut k: crate::value::Value = crate::source_vm::key_named(heap, name);
    if (heap.fault != crate::source_vm::Fault::None) {
        return (false, crate::value::js_undefined());
    }
    let (mut v, mut getter) = crate::source_vm::lookup(heap, o, k);
    return (((heap.fault == crate::source_vm::Fault::None) && (crate::value::is_object(getter) || crate::value::is_object(v))), v);
}

pub fn error_text_step(job: &mut crate::source_vm::Job<'_>, mut frame: crate::source_vm::Frame) {
    
    let mut b: Builtin = Builtin::ErrorPrototypeToString;
    let mut at: i64 = (((job.frames).len() as i64)).wrapping_sub(1i64);
    if ((frame.pc < 0i64) || (frame.pc > 1i64)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let (mut ready, mut v) = error_operand(job, b);
    if !(ready) {
        return;
    }
    let mut s: crate::value::Value = if crate::value::is_undefined(v) {
        { let _a0 = if (frame.pc == 0i64) {
            b"Error" as &[u8]
        } else { b"" as &[u8] }; crate::source_vm::key_named(job.heap, _a0) }
    } else { primitive_string(job, b, v) };
    if (job.heap.fault != crate::source_vm::Fault::None) {
        return;
    }
    if (frame.pc == 0i64) {
        job.frames[(at) as usize].input = s;
        job.frames[(at) as usize].pc = 1i64;
        { let _a1 = frame.receiver; crate::array_methods::get_named(job, b, _a1, b"message" as &[u8]) };
        return;
    }
    if !(crate::value::is_string(frame.input)) {
        job.heap.fault = crate::source_vm::Fault::InvalidState;
        return;
    }
    let mut r: crate::value::Value = { let _a2 = frame.input; error_text(job, _a2, s) };
    if (job.heap.fault == crate::source_vm::Fault::None) {
        crate::source_vm::finish_native(job, frame, r);
    }
}

pub fn type_name(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> crate::value::Value {
    let sp: &'static [u8] = type_spelling(&*(heap), v);
    return crate::source_vm::key_named(heap, sp);
}

pub fn type_spelling(heap: &crate::source_vm::Heap, mut v: crate::value::Value) -> &'static [u8] {
    let mut t: i64 = match crate::value::parts(v) {
        crate::value::ValueParts::Undefined => 0i64,
        crate::value::ValueParts::Null => 1i64,
        crate::value::ValueParts::Bool { .. } => 2i64,
        crate::value::ValueParts::Number { .. } => 3i64,
        crate::value::ValueParts::String { .. } => 4i64,
        crate::value::ValueParts::Symbol { .. } => 5i64,
        crate::value::ValueParts::BigInt { .. } => 6i64,
        crate::value::ValueParts::Object { o: x__o, } => {
            struct _Payload { o: u32, }
            let x = _Payload { o: x__o, };
            if (((({ let _a0 = ((x.o) as i64); crate::source_vm::node(heap, _a0) }.kind == 2i8) || ({ let _a1 = ((x.o) as i64); crate::source_vm::node(heap, _a1) }.kind == 4i8)) || ({ let _a2 = ((x.o) as i64); crate::source_vm::node(heap, _a2) }.kind == 25i8)) || (({ let _a3 = ((x.o) as i64); crate::source_vm::node(heap, _a3) }.kind == 24i8) && crate::proxy::proxy_callable(heap, v))) {
                7i64
            } else { 1i64 }
        },
        _ => 1i64,
    };
    return &(TYPE_NAMES[(t) as usize].text)[..];
}

pub fn realm_eval(heap: &mut crate::source_vm::Heap, mut v: crate::value::Value) -> bool {
    return (((crate::source_vm::valid(heap, v) && crate::value::is_object(v)) && ({ let _a0 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(heap), _a0) }.kind == 4i8)) && ({ let _a1 = ((crate::value::id(v)) as i64); crate::source_vm::node(&*(heap), _a1) }.function == code(Builtin::Eval)));
}

