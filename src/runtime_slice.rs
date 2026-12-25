//! Advanced-mode runtime slicing (docs/advanced-optimization.md, Phase 1
//! steps 2 and 3) and the retention report.
//!
//! The emitter writes every runtime read through one helper that records a
//! [`RuntimeName`] together with the expression being emitted, so emission
//! itself reports the roots of the slice rather than a scan of the output
//! (debug builds only check the record against the output). Below
//! [`OptimizationLevel::Advanced`], and for the shared runtime of the REPL,
//! macro host and deferred units, the output embeds the whole runtime and
//! reads it through its exports (`rt.keyword`, `rt.core.add`).
//!
//! At `Advanced`, application output reads runtime bindings directly. A core
//! operation `rt.core.<name>` resolves through the core table
//! ([`RuntimeManifest::core_reference`]) to the binding holding it (`add`), a
//! member of one (`reader.readString`) or a cell (`coreCells.printFn`). The
//! output embeds only the units reachable from the roots over the unit
//! manifest ([`RuntimeManifest::reached_by_uses`]), in runtime order; the slice
//! returns the bindings the program reads as an array, which the output
//! destructures into `rt$<binding>` constants. A root keeps the unit declaring
//! its binding, so the `core` hub stays out of application slices. Each root
//! records how the output uses it ([`NameUse`]): a core operation that is only
//! the callee of plain calls (`rt$add(1, 2)`) does not escape, so the slice
//! leaves out its `install:` units (the variadic arity ABI), and an
//! `extend-type` of a core protocol method keeps the method's dispatcher,
//! which the runtime looks up by key. The output registers its namespaces
//! with the runtime only when the program reaches reflection
//! ([`RuntimeRoots::reach_reflection`]), so a slice keeps the `compile-time`
//! units of the manifest only for programs that use them.
//!
//! A chunked build at `Advanced` slices per chunk (docs/code-splitting.md,
//! "Phase 3", runtime units): each unit goes to the chunk of the roots that
//! need it ([`unit_signatures`]). Terse output writes each chunk's units at
//! module level, their bindings named by the chunks' one table and imported
//! from the chunks declaring them ([`crate::terse::terse_module_units`],
//! light-cljs-303); readable output, and terse output whose text names a
//! binding that keeps its spelling, makes each chunk's slice a function of
//! the bindings its units take from earlier chunks ([`chunk_factories`]).
//! `--size-report` lists every chunk's units ([`ChunkedRetention`]).

use std::collections::HashMap;
use std::fmt;

use crate::analyzer::{ExprId, Program, Span};
use crate::application::OptimizationLevel;
use crate::runtime_manifest::{CORE_CELLS, RootUse, RuntimeManifest, UnitId};

/// The cells of [`CORE_CELLS`] that hold a namespace of the registry, which
/// only the namespace registration fills: `*ns*`, set when the runtime loads
/// and at each namespace entry. An `Advanced` program that reads, sets or
/// binds one reaches reflection.
pub const REGISTRY_CELLS: &[&str] = &["currentNs"];

/// The effects installing a record's shared `-equiv`, `-hash`, `-lookup` and
/// `-assoc`, which a record type defined at `Advanced` replaces with its own
/// ([`RuntimeRoots::record_kits`], light-cljs-267, light-cljs-1082).
pub const RECORD_KIT_UNITS: [&str; 4] = [
    "recordMethods.equiv",
    "recordMethods.hash",
    "recordMethods.lookup",
    "recordMethods.assoc",
];

/// Which per-type record methods are spliced into `defineType` at `Advanced`
/// ([`RuntimeRoots::record_kits`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(hidden)]
pub struct RecordKits {
    #[doc(hidden)]
    pub equiv: bool,
    #[doc(hidden)]
    pub hash: bool,
    #[doc(hidden)]
    pub lookup: bool,
    #[doc(hidden)]
    pub assoc: bool,
}

impl RecordKits {
    pub(crate) fn any(self) -> bool {
        self.equiv || self.hash || self.lookup || self.assoc
    }
}

/// The operations through which a program compares values it did not
/// build as constants: `=` and `not=`, a key's lookup in an array map or set
/// and in a hash trie, and `-equiv` called as a protocol method. Every
/// vector keeps `equalPair` for its host `equiv` and `indexOf`, so its
/// presence alone says nothing.
pub const RECORD_EQUIV_USES: &[&str] = &["equal", "entryIndex", "hashNodeFind", "equivProtocol"];

/// The operations through which a program looks up keys in values
/// ([`RuntimeRoots::record_kits`], light-cljs-1082). Every record program
/// with `seq` or `reduce` keeps `recordEntries` -> `keyword` ->
/// `keywordPrototype` -> `get`, so `recordMethods.lookup`'s presence alone
/// says nothing.
pub const RECORD_LOOKUP_USES: &[&str] = &[
    "getSite",
    "getSite3",
    "lookupProtocol",
    "getIn",
    "assocIn",
    "updatePath",
    "update",
    "find",
    "selectKeys",
    "mergeMaps",
    "requiredGet",
    "groupBy",
    "frequencies",
    "recordFromMap",
    "haltWhen",
    "isaIn",
    "keywordCore",
    "symbolCore",
];

/// The upstream fields and methods of the runtime's types, munged: `first` of
/// a `Cons`, `cnt` of a vector, `sval` of a `LazySeq`, ..., which the types'
/// `.fields` effects add. Upstream they are compiler-owned names, which
/// Closure renames and removes where nothing names them. An `Advanced` program
/// keeps them likewise only where reachable code names one of them as a
/// property, method, component of a `js/` path or string or in `js*` text
/// ([`crate::rta`]): its slice
/// then roots the flag of each one it names ([`member_unit`]), which the
/// effects defining that member wait for: a
/// program that names `meta` keeps the `meta` field of each type it keeps,
/// not their other fields (light-cljs-1077).
/// The `builtin_types` suite checks the list against the runtime's prototypes.
pub const UPSTREAM_MEMBERS: &[&str] = &[
    "__hash",
    "_hash",
    "_meta",
    "_next",
    "add",
    "all",
    "arr",
    "ascending_QMARK_",
    "buf",
    "chunk",
    "chunk_next",
    "cnt",
    "coll",
    "comp",
    "count",
    "current",
    "currentval",
    "end",
    "f",
    "first",
    "fn",
    "forceChunk",
    "fqn",
    "front",
    "has_nil_QMARK_",
    "hash_map",
    "i",
    "key",
    "left",
    "meta",
    "more",
    "name",
    "next",
    "nil_val",
    "node",
    "ns",
    "off",
    "prev",
    "prev_seed",
    "rear",
    "rest",
    "right",
    "root",
    "s",
    "seed",
    "shift",
    "stack",
    "start",
    "step",
    "str",
    "sval",
    "tail",
    "tree",
    "tree_map",
    "v",
    "val",
    "value",
    "vec",
    "xform",
];

/// The flag unit an `Advanced` slice roots where reachable code names the
/// upstream member or static `name` ([`UPSTREAM_MEMBERS`], [`TYPE_STATICS`]):
/// `member_<name>`, which the effects defining that member or static wait for
/// (`when:`), or [`TYPE_STATICS_UNIT`] for `EMPTY`, which an empty literal
/// reads too. `None` for any other name.
pub fn member_unit(name: &str) -> Option<&'static str> {
    struct MemberUnits {
        max_len: usize,
        first_bytes: [u64; 4],
        map: HashMap<&'static str, String>,
    }
    static UNITS: std::sync::LazyLock<MemberUnits> = std::sync::LazyLock::new(|| {
        let mut map = HashMap::with_capacity(UPSTREAM_MEMBERS.len() + TYPE_STATICS.len());
        let mut max_len = 0usize;
        let mut first_bytes = [0u64; 4];
        for &member in UPSTREAM_MEMBERS.iter().chain(TYPE_STATICS) {
            if member == "EMPTY" {
                continue;
            }
            max_len = max_len.max(member.len());
            if let Some(&first) = member.as_bytes().first() {
                first_bytes[(first >> 6) as usize] |= 1u64 << (first & 63);
            }
            map.insert(member, format!("member_{member}"));
        }
        MemberUnits {
            max_len,
            first_bytes,
            map,
        }
    });
    if name == "EMPTY" {
        return Some(TYPE_STATICS_UNIT);
    }
    let first = *name.as_bytes().first()?;
    let units = &*UNITS;
    if name.len() > units.max_len
        || (units.first_bytes[(first >> 6) as usize] & (1u64 << (first & 63))) == 0
    {
        return None;
    }
    units.map.get(name).map(String::as_str)
}

/// The statics of the runtime's types (`EMPTY` of the collection types,
/// `HASHMAP_THRESHOLD` of `PersistentArrayMap`, `fromArray` and `fromArrays`
/// of `PersistentHashMap`), which the types' `.statics` effects add.
/// Upstream they are compiler-owned names, which Closure removes where
/// nothing reads them. An `Advanced` program keeps them likewise only where
/// reachable code names one of them as [`UPSTREAM_MEMBERS`] are named
/// ([`crate::rta`]) or reads an empty literal, which reads its type's
/// `EMPTY`: its slice then roots [`TYPE_STATICS_UNIT`], whose `when:` the
/// `EMPTY` effects wait for (light-cljs-247), and the flag of each other
/// static it names ([`member_unit`], light-cljs-1077).
pub const TYPE_STATICS: &[&str] = &["EMPTY", "HASHMAP_THRESHOLD", "fromArray", "fromArrays"];

/// The runtime unit that the `.statics` effects of the runtime's types wait
/// for, which an `Advanced` slice keeps only where the program names `EMPTY`
/// or reads an empty literal.
pub const TYPE_STATICS_UNIT: &str = "typeStatics";

/// Core protocols whose implementations reach branches of the runtime's own
/// operations: a value of a type implementing one is handled like the values
/// of the runtime's kinds that implement it natively, so the conditional
/// effects installing those branches name the protocol's unit as a target
/// (`count.seqs`, the seq walk of `count`, for `ISeqable`; `cons.equiv`,
/// structural equality of sequential values, for `ISequential`), besides
/// `extendType` and `extendInstance`. An `Advanced` slice keeps the unit
/// where emitted code implements the protocol in a `deftype`, `defrecord`,
/// `reify` or extension, and the runtime's own types built with
/// `installMethods` are targets themselves. Records, which implement
/// `ISeqable`, count through their own `ICounted` method first. The
/// `runtime_manifest` suite checks the list against those targets.
pub const PROTOCOL_ROOTS: &[&str] = &["IChunkedSeq", "ISeqable", "ISequential"];

/// The core protocol methods the runtime gives every record, each with the
/// arities of its slots (receiver included) and a unit of the `when:` list
/// of the effect installing it: `recordMethods.lookup`, kept where `get` is.
/// The effect waits for an operation that dispatches the method, but a
/// program can also call the method through its slot,
/// `cljs$core$ILookup$_lookup$arity$3`, by naming it anywhere in a property,
/// method, `js/` path, string or `js*` text ([`crate::rta`]). An `Advanced`
/// slice of a program with records then roots the unit, the one of the list
/// that adds least: mostly one the effect requires anyway. The `runtime_manifest`
/// suite checks the table against those effects.
pub const RECORD_METHODS: &[(&str, &[usize], &str)] = &[
    ("ICloneable/-clone", &[1], "clone"),
    ("IHash/-hash", &[1], "hashOf"),
    ("IEquiv/-equiv", &[2], "equalPairOf"),
    ("IMeta/-meta", &[1], "metaSupported"),
    ("IWithMeta/-with-meta", &[2], "withMetaSupported"),
    ("ILookup/-lookup", &[2, 3], "getOf"),
    ("ICounted/-count", &[1], "countOf"),
    ("ICollection/-conj", &[2], "conjOf"),
    ("IAssociative/-contains-key?", &[2], "containsOf"),
    ("IAssociative/-assoc", &[3], "assocOf"),
    ("IMap/-dissoc", &[2], "dissocOf"),
    ("ISeqable/-seq", &[1], "seqOf"),
    ("IIterable/-iterator", &[1], "iterator"),
    ("IPrintWithWriter/-pr-writer", &[3], "printWriterImpl"),
    ("IKVReduce/-kv-reduce", &[3], "reduceKvOf"),
];

/// What a program can read by name on light.lazy's `Loadable`, the type the
/// runtime owns (unit `Loadable`), and on its instances, each with a unit of
/// the `when:` list of the effect adding it: the IDeref marker, with which
/// every slot of the protocol starts, and the protocol masks, which
/// `Loadable.type` gives the prototype, and the constructor's
/// `cljs$lang$type` and `cljs$lang$ctorStr`, which `Loadable.name` sets.
/// The effects wait for the operations that observe these, but a program can
/// also read one by naming it anywhere in a property, method, `js/` path,
/// string or `js*` text ([`crate::rta`]): an `Advanced` slice that keeps
/// `Loadable` then roots the unit, which the effect requires anyway
/// (light-cljs-296). The `runtime_manifest` suite checks the units against
/// those effects.
pub const LOADABLE_MEMBERS: &[(&[&str], &str)] = &[
    (&["cljs$core$IDeref$"], "protocolSlot"),
    (&["cljs$lang$protocol_mask$partition"], "protocolMaskNames"),
    (&["cljs$lang$ctorStr", "cljs$lang$type"], "typeNames"),
];

/// The fields of a `MultiFn` holding its tables, munged, and its `hierarchy`,
/// which a program could give ancestors that the arrays' steps would not
/// walk, and which they leave nil (`crate::rta`), and its default dispatch
/// value, whose cached answers the persistent cache keeps when it changes.
/// An `Advanced` program that names one as a property, method or string or in `js*` text, or that
/// otherwise could see the tables or tell how they are kept ([`crate::rta`]),
/// roots [`MULTI_TABLES_UNIT`]: then multimethods keep their tables in their
/// atoms, as at every other level.
pub const MULTI_TABLES: &[&str] = &[
    "cached_hierarchy",
    "default_dispatch_val",
    "hierarchy",
    "method_cache",
    "method_table",
    "prefer_table",
];

/// The runtime unit that `MultiFn.tables` waits for, which an `Advanced`
/// slice keeps only where the program needs multimethods to keep their
/// tables (see [`MULTI_TABLES`]).
pub const MULTI_TABLES_UNIT: &str = "multiTables";

/// A runtime name emitted code reads: a top-level runtime binding, optionally
/// a property (`member`) read from it, such as the runtime name of a
/// [`CoreFnId`](crate::CoreFnId). Below `Advanced` the binding is an export
/// read through the runtime object, `rt.<binding>[.<member>]`. At `Advanced`
/// the output declares each binding it reads as `rt$<binding>`
/// ([`RuntimeName::direct`]) and reads `rt$<binding>[.<member>]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RuntimeName {
    pub binding: &'static str,
    pub member: Option<&'static str>,
    /// Whether the output reads the binding directly, as `rt$<binding>`.
    pub direct: bool,
}

impl RuntimeName {
    /// `rt.<name>`.
    pub const fn export(name: &'static str) -> Self {
        Self {
            binding: name,
            member: None,
            direct: false,
        }
    }

    /// `rt.core.<member>`.
    pub const fn core(member: &'static str) -> Self {
        Self {
            binding: "core",
            member: Some(member),
            direct: false,
        }
    }

    /// `rt.compilerForms.<member>`.
    pub const fn compiler_forms(member: &'static str) -> Self {
        Self {
            binding: "compilerForms",
            member: Some(member),
            direct: false,
        }
    }

    /// `rt$<binding>[.<member>]`: the `Advanced` spelling, where `binding` is
    /// any runtime binding the slice keeps, exported or not.
    pub const fn direct(binding: &'static str, member: Option<&'static str>) -> Self {
        Self {
            binding,
            member,
            direct: true,
        }
    }
}

/// The emitted spelling, `rt.core.add` or `rt$add`.
impl fmt::Display for RuntimeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let separator = if self.direct { '$' } else { '.' };
        write!(f, "rt{separator}{}", self.binding)?;
        if let Some(member) = self.member {
            write!(f, ".{member}")?;
        }
        Ok(())
    }
}

/// How emitted code uses a runtime name it records.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NameUse {
    /// Read as a value, which may escape to code that reads its installed
    /// properties, so its `install:` units are kept.
    Value,
    /// Read only as the callee of plain calls, `rt$add(1, 2)` (Advanced), so
    /// its `install:` units (the variadic arity ABI) are not needed.
    Call,
    /// Not read: kept because the runtime finds it by key. An `extend-type` of
    /// a core protocol method keeps its dispatcher, which `extendType` looks up
    /// in `coreDispatchers` and patches (Advanced).
    Keep,
    /// Read only as the type an `extend-type` extends, a runtime class
    /// (`PersistentTreeSet`), which makes no value of it (Advanced): where
    /// nothing else keeps the class whole, the slice keeps only its prototype
    /// ([`RootUse::Extend`]).
    Extend,
}

impl NameUse {
    /// The use of a name recorded twice: a name both called and kept is read
    /// and escapes, as a value is.
    fn join(self, other: Self) -> Self {
        if self == other { self } else { Self::Value }
    }
}

/// How the slice treats a root's unit: only a binding the output calls and
/// never reads otherwise is a call, and only one it extends and never reads
/// otherwise an extension; a member read uses its binding as a value.
fn root_use(name: &RuntimeName, used: NameUse) -> RootUse {
    match used {
        _ if name.member.is_some() => RootUse::Value,
        NameUse::Call => RootUse::Call,
        NameUse::Extend => RootUse::Extend,
        NameUse::Value | NameUse::Keep => RootUse::Value,
    }
}

/// The runtime names one emission reads, each with the site that first
/// demanded it, in first-demand order, and how the output uses it. A site is
/// the innermost expression being emitted, or `None` for the namespace
/// registration emitted with the runtime.
#[derive(Clone, Debug, Default)]
#[doc(hidden)]
pub struct RuntimeRoots {
    names: Vec<(RuntimeName, Option<ExprId>, NameUse)>,
    seen: HashMap<RuntimeName, usize>,
}

impl RuntimeRoots {
    /// Records a read of `name` as a value.
    #[cfg(test)]
    pub(crate) fn demand(&mut self, name: RuntimeName, site: Option<ExprId>) {
        self.record(name, site, NameUse::Value);
    }

    #[doc(hidden)]
    pub fn record(&mut self, name: RuntimeName, site: Option<ExprId>, used: NameUse) {
        match self.seen.get(&name) {
            Some(&index) => self.names[index].2 = self.names[index].2.join(used),
            None => {
                self.seen.insert(name, self.names.len());
                self.names.push((name, site, used));
            }
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Record every name of `other`, as it recorded them, after these.
    pub(crate) fn extend(&mut self, other: &Self) {
        for &(name, site, used) in &other.names {
            self.record(name, site, used);
        }
    }

    /// Whether `rt.<binding>[.<member>]` was demanded.
    #[cfg(any(debug_assertions, test))]
    pub(crate) fn contains(&self, binding: &str, member: Option<&str>) -> bool {
        self.names
            .iter()
            .any(|(name, ..)| !name.direct && name.binding == binding && name.member == member)
    }

    /// Whether the output reads some `rt$<binding>[.<member>]`.
    #[cfg(any(debug_assertions, test))]
    pub(crate) fn contains_direct(&self, binding: &str) -> bool {
        self.names
            .iter()
            .any(|(name, _, used)| name.direct && name.binding == binding && *used != NameUse::Keep)
    }

    /// The bindings of the direct roots the output reads, each once, in
    /// first-demand order: what an `Advanced` runtime slice returns.
    #[doc(hidden)]
    pub fn direct_bindings(&self) -> Vec<&'static str> {
        let mut bindings: Vec<&'static str> = Vec::new();
        for (name, _, used) in &self.names {
            if name.direct && *used != NameUse::Keep && !bindings.contains(&name.binding) {
                bindings.push(name.binding);
            }
        }
        bindings
    }

    /// Whether an `Advanced` program whose output reads these roots reaches
    /// reflection, so that the output registers its namespaces: its slice keeps
    /// a compile-time unit (the namespace registry, the reader, the macro reader
    /// context, the compiler form bridge, `eval`), or it reads, sets or binds a
    /// [`REGISTRY_CELLS`] cell (`*ns*`). Otherwise nothing in the output can
    /// observe the registration.
    #[doc(hidden)]
    pub fn reach_reflection(&self) -> bool {
        let manifest = RuntimeManifest::embedded();
        self.names.iter().any(|(name, ..)| {
            name.binding == CORE_CELLS
                && name
                    .member
                    .is_some_and(|member| REGISTRY_CELLS.contains(&member))
        }) || manifest
            .reached_by_uses(&self.units(manifest))
            .iter()
            .zip(&manifest.units)
            .any(|(first, unit)| first.is_some() && unit.compile_time)
    }

    /// Whether a record type defined at `Advanced` writes its own `-equiv`,
    /// `-hash`, `-lookup` and `-assoc` (`Emitter::splice_record_kits` in
    /// `src/emitter.rs`, light-cljs-267, light-cljs-1082): where an `Advanced`
    /// slice of these roots installs the shared one ([`RECORD_KIT_UNITS`]), and
    /// for `-equiv` also keeps one of [`RECORD_EQUIV_USES`], so that a program
    /// that never compares values keeps its size. These are only faster: the
    /// shared methods give the same answers wherever these are not written.
    #[doc(hidden)]
    pub fn record_kits(&self) -> RecordKits {
        let manifest = RuntimeManifest::embedded();
        let first = manifest.reached_by_uses(&self.units(manifest));
        let kept = |name: &str| {
            manifest
                .unit_named(name)
                .is_some_and(|unit| first[unit.0].is_some())
        };
        let [equiv, hash, lookup, assoc] = RECORD_KIT_UNITS.map(kept);
        let lookup_used = RECORD_LOOKUP_USES.iter().any(|name| kept(name))
            || self
                .names
                .iter()
                .any(|(name, ..)| matches!(name.binding, "get" | "getOf"));
        RecordKits {
            equiv: equiv && RECORD_EQUIV_USES.iter().any(|name| kept(name)),
            hash,
            lookup: lookup && lookup_used,
            assoc,
        }
    }

    /// The unit declaring each root's binding with its use, in root order. A
    /// member read uses the binding as a value. A core cell whose initial
    /// value is a unit of its own, `coreCells.<cell>` (an effect that only the
    /// runtime's readers of the cell otherwise keep), roots that unit, which
    /// requires the cells.
    fn units(&self, manifest: &RuntimeManifest) -> Vec<(UnitId, RootUse)> {
        self.names
            .iter()
            .map(|(name, _, used)| {
                let cell = match name.member {
                    Some(member) if name.binding == CORE_CELLS => {
                        manifest.unit_named(&format!("{CORE_CELLS}.{member}"))
                    }
                    _ => None,
                };
                let unit = cell
                    .or_else(|| manifest.unit_of(name.binding))
                    .unwrap_or_else(|| panic!("{name} is not a runtime binding"));
                (unit, root_use(name, *used))
            })
            .collect()
    }
}

/// `bytes`, a terse slice's bytes by unit ([`crate::terse::terse_slice`]),
/// as the output writer writes them ([`crate::runtime_key::written_len`]).
#[doc(hidden)]
pub fn written_unit_bytes(mut bytes: Vec<usize>) -> Vec<usize> {
    for (unit, bytes) in crate::terse::TERSE_UNITS.iter().zip(&mut bytes) {
        if *bytes > 0 {
            *bytes += crate::runtime_key::growth(unit.text);
        }
    }
    bytes
}

/// `runtime`'s bytes, counted with keyed names whole ([`written_unit_bytes`]),
/// recounted as `key` writes them, which gives them short names
/// ([`crate::runtime_key::RuntimeKey::shortened`]): what each kept terse unit
/// and the whole factory take in the output.
#[doc(hidden)]
pub fn shortened_bytes(
    whole: &mut usize,
    unit_bytes: &mut Option<Vec<usize>>,
    key: &crate::runtime_key::RuntimeKey,
) {
    let Some(bytes) = unit_bytes else {
        return;
    };
    let mut total = 0isize;
    for (unit, bytes) in crate::terse::TERSE_UNITS.iter().zip(bytes.iter_mut()) {
        if *bytes > 0 && unit.text.contains("$L") {
            let change =
                key.written_growth(unit.text) - crate::runtime_key::growth(unit.text) as isize;
            *bytes = bytes.saturating_add_signed(change);
            total += change;
        }
    }
    *whole = whole.saturating_add_signed(total);
}

/// The bytes of a readable unit's body as the output writer writes them.
fn written_body(body: &std::ops::Range<usize>) -> usize {
    crate::runtime_key::written_len(&crate::runtime_manifest::ANNOTATED_RUNTIME[body.clone()])
}

/// How an application's output embeds the runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeEmbedding {
    /// No emitted code reads the runtime, so the output has none.
    None,
    /// The whole runtime, as every level below `Advanced` embeds it.
    Whole,
    /// Only the units reachable from the roots (`Advanced`).
    Slice,
}

/// What [`crate::emitter`] reports about the runtime of one emission.
pub(crate) struct EmittedRuntime {
    pub(crate) roots: RuntimeRoots,
    pub(crate) embedding: RuntimeEmbedding,
    /// Bytes of the embedded runtime factory expression.
    pub(crate) bytes: usize,
    /// Per unit, by `UnitId`, its bytes in a terse slice
    /// ([`crate::terse::terse_slice`]); `None` for readable text.
    pub(crate) unit_bytes: Option<Vec<usize>>,
    pub(crate) constants: ConstantPool,
}

/// The constant table of `Advanced` output (docs/advanced-optimization.md,
/// "Constant collection literals"): the keywords, quoted symbols and constant
/// collections the emitted code reads, each declared once after the runtime.
/// Empty below `Advanced`, which has no table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConstantPool {
    /// Declared entries, `k<n>`.
    pub entries: usize,
    /// Entries that are collection literals, reader metadata on them or
    /// `#uuid` literals.
    pub composites: usize,
    /// Entries that are methods of local functions hoisted out of their scope
    /// (light-cljs-228). The rest are keywords and quoted symbols.
    pub functions: usize,
    /// Entries built on first read rather than while the output loads.
    pub lazy: usize,
    /// Bytes of the declarations.
    pub bytes: usize,
}

/// The `Advanced` runtime factory for `roots`, which are all direct: the units
/// they reach, returning the bindings they read as an array in
/// [`RuntimeRoots::direct_bindings`] order, which the output destructures.
/// `terse` writes the units as `build.rs` strips and renames them
/// ([`crate::terse::terse_slice`]) rather than as written, and also returns
/// each unit's bytes.
#[doc(hidden)]
pub fn sliced_runtime(
    roots: &RuntimeRoots,
    terse: bool,
) -> (String, Vec<&'static str>, Option<Vec<usize>>) {
    debug_assert!(
        roots.names.iter().all(|(name, ..)| name.direct),
        "Advanced output reads every runtime name directly"
    );
    let manifest = RuntimeManifest::embedded();
    let kept = sliced_units(roots);
    let bindings = roots.direct_bindings();
    if terse {
        let (text, bytes) = crate::terse::terse_slice(&kept, &bindings);
        (text, bindings, Some(bytes))
    } else {
        (
            manifest.sliced_bindings_text(&kept, &bindings),
            bindings,
            None,
        )
    }
}

/// The units of `roots`' `Advanced` slice, by [`UnitId`]: those
/// [`sliced_runtime`] writes.
#[doc(hidden)]
pub fn sliced_units(roots: &RuntimeRoots) -> Vec<bool> {
    let manifest = RuntimeManifest::embedded();
    manifest
        .reached_by_uses(&roots.units(manifest))
        .iter()
        .map(Option::is_some)
        .collect()
}

/// The roots of a chunked build that need each runtime unit
/// (docs/code-splitting.md, "Phase 3", runtime units), by [`UnitId`]:
/// `demands` are the runtime names each part of the program reads, a
/// chunk's code or a constant, with the roots whose code that part is, a
/// bitset of `words` words. See [`RuntimeManifest::signatures`].
#[doc(hidden)]
pub fn unit_signatures(demands: &[(&RuntimeRoots, &[u64])], words: usize) -> Vec<Vec<u64>> {
    let manifest = RuntimeManifest::embedded();
    let units = demands
        .iter()
        .map(|(roots, signature)| (roots.units(manifest), *signature))
        .collect::<Vec<_>>();
    let demands = units
        .iter()
        .flat_map(|(units, signature)| {
            units
                .iter()
                .map(move |&(unit, root_use)| (unit, root_use, *signature))
        })
        .collect::<Vec<_>>();
    manifest.signatures(&demands, words)
}

/// The bindings that the `kept` units (by [`UnitId`]) require and other
/// units declare, ordered by declaring unit and then by name: the
/// parameters of a chunk's runtime factory.
#[doc(hidden)]
pub fn factory_parameters(kept: &[bool]) -> Vec<&'static str> {
    let manifest = RuntimeManifest::embedded();
    let mut parameters = manifest
        .units
        .iter()
        .zip(kept)
        .filter(|(_, kept)| **kept)
        .flat_map(|(unit, _)| unit.requires.iter().copied())
        .filter_map(|binding| {
            let owner = manifest.unit_of(binding)?;
            (!kept[owner.0]).then_some((owner, binding))
        })
        .collect::<Vec<_>>();
    parameters.sort_unstable();
    parameters.dedup();
    parameters.into_iter().map(|(_, binding)| binding).collect()
}

/// One chunk's runtime in a chunked build at `Advanced`: its units, the
/// bindings other chunks declare that they require, and the bindings it
/// returns for its own code and for other chunks.
#[doc(hidden)]
pub struct ChunkSlice {
    /// By [`UnitId`].
    #[doc(hidden)]
    pub kept: Vec<bool>,
    #[doc(hidden)]
    pub parameters: Vec<&'static str>,
    #[doc(hidden)]
    pub returned: Vec<&'static str>,
}

/// The runtime factories of a chunked build's slices, startup's first
/// (docs/code-splitting.md, "What a chunk file contains"), each with its
/// units' bytes when `terse`. Startup's is written as a single file's
/// ([`sliced_runtime`]), `(() => { ... return [add]; })()`; another chunk's
/// is a function of its parameters, `((keywords, hash) => { ... return
/// [compare]; })`, which the chunk calls with its imports of them. Terse
/// slices are named by one table ([`crate::terse::slice_names`]), so a
/// parameter has the name of the binding in the chunk declaring it. Terse
/// output takes these only where units at module level would capture a
/// name its text reads (`emitter::chunked`, `names_kept_spelling`).
#[doc(hidden)]
pub fn chunk_factories(
    slices: &[ChunkSlice],
    terse: bool,
) -> Vec<(String, Option<Vec<usize>>)> {
    let manifest = RuntimeManifest::embedded();
    if !terse {
        return slices
            .iter()
            .enumerate()
            .map(|(chunk, slice)| {
                let text = if chunk == 0 {
                    manifest.sliced_bindings_text(&slice.kept, &slice.returned)
                } else {
                    manifest.chunk_factory_text(&slice.kept, &slice.parameters, &slice.returned)
                };
                (text, None)
            })
            .collect();
    }
    let mut kept = vec![false; manifest.units.len()];
    let mut mentioned = Vec::new();
    for slice in slices {
        for (all, kept) in kept.iter_mut().zip(&slice.kept) {
            *all |= kept;
        }
        mentioned.extend(&slice.returned);
        mentioned.extend(&slice.parameters);
    }
    let names = crate::terse::slice_names(&kept, &mentioned);
    slices
        .iter()
        .enumerate()
        .map(|(chunk, slice)| {
            let (text, bytes) = if chunk == 0 {
                crate::terse::terse_startup_factory(&names, &slice.kept, &slice.returned)
            } else {
                crate::terse::terse_chunk_factory(
                    &names,
                    &slice.kept,
                    &slice.parameters,
                    &slice.returned,
                )
            };
            (text, Some(bytes))
        })
        .collect()
}

/// What first demanded a runtime name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Demand {
    /// The innermost expression being emitted when the name was first read.
    Expression {
        expr: ExprId,
        /// The analyzed source the expression came from, in load order.
        source_index: usize,
        /// Byte span of the expression in that source.
        span: Span,
    },
    /// The namespace registration (`registerReaderNamespace`, `currentNs`)
    /// that accompanies an embedded runtime: always below `Advanced`, and at
    /// `Advanced` when the program reaches reflection.
    NamespaceRegistration,
}

impl fmt::Display for Demand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Expression {
                source_index, span, ..
            } => write!(
                f,
                "source {source_index}, bytes {}..{}",
                span.start, span.end
            ),
            Self::NamespaceRegistration => f.write_str("namespace registration"),
        }
    }
}

/// A runtime name the emitted program reads and where it was first demanded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeRoot {
    pub name: RuntimeName,
    /// The unit declaring the name's binding, or for a core cell with an
    /// initial value of its own, that unit (`coreCells.rand`).
    pub unit: UnitId,
    pub demand: Demand,
    /// How the output uses the name, over all its reads.
    pub used: NameUse,
}

impl RuntimeRoot {
    /// The use of the root's unit for [`RuntimeManifest::reached_by_uses`]: a
    /// call for a binding only called, an extension for a class only extended,
    /// else a value (a member read uses its binding as a value).
    pub fn root_use(&self) -> RootUse {
        root_use(&self.name, self.used)
    }

    /// Whether the output reads the name: every root but a dispatcher kept for
    /// an `extend-type`.
    pub fn read(&self) -> bool {
        self.used != NameUse::Keep
    }

    /// The root column of the report: the emitted spelling, with `(...)` for a
    /// name only called, in parentheses for a name kept but not read and with
    /// `(extended)` for a class only extended.
    fn label(&self) -> String {
        match self.used {
            NameUse::Value => self.name.to_string(),
            NameUse::Call => format!("{}(...)", self.name),
            NameUse::Keep => format!("({})", self.name),
            NameUse::Extend => format!("{} (extended)", self.name),
        }
    }
}

/// One embedded runtime unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedUnit {
    pub unit: UnitId,
    pub name: &'static str,
    /// Bytes of the unit as the output embeds it: its body, including its
    /// comments and blank lines, or at `Advanced` its terse text (with the
    /// names of the slice) unless the output is readable (`pseudo_names`).
    pub bytes: usize,
    /// Index in [`RetentionReport::roots`] of the first root whose closure
    /// reaches this unit. `None` for a unit embedded only because the whole
    /// runtime is.
    pub root: Option<usize>,
}

/// Which runtime units an application's output embeds and why
/// (`PreparedApplication::retention`, `--size-report`). Roots are listed in
/// first-demand order: the program body in emission order, then the
/// namespace registration. Each unit is attributed to the first root whose
/// closure reaches it, so a later root lists only the units it adds.
#[derive(Clone, Debug)]
pub struct RetentionReport {
    pub level: OptimizationLevel,
    pub embedding: RuntimeEmbedding,
    pub roots: Vec<RuntimeRoot>,
    /// Embedded units in runtime order.
    pub units: Vec<RetainedUnit>,
    /// Units in the whole runtime.
    pub total_units: usize,
    /// Bytes of the embedded runtime factory expression: the prologue, the
    /// unit bodies and the export section. Zero without a runtime.
    pub runtime_bytes: usize,
    /// The constant table (`Advanced`).
    pub constants: ConstantPool,
}

impl RetentionReport {
    pub(crate) fn new(
        program: &Program,
        level: OptimizationLevel,
        emitted: &EmittedRuntime,
    ) -> Self {
        let manifest = RuntimeManifest::embedded();
        let embedded = emitted.embedding != RuntimeEmbedding::None;
        let root_units = if embedded {
            emitted.roots.units(manifest)
        } else {
            Vec::new()
        };
        let first = manifest.reached_by_uses(&root_units);
        let roots = report_roots(program, &emitted.roots, &root_units);
        let units = manifest
            .units
            .iter()
            .enumerate()
            .filter(|(index, _)| match emitted.embedding {
                RuntimeEmbedding::None => false,
                RuntimeEmbedding::Whole => true,
                RuntimeEmbedding::Slice => first[*index].is_some(),
            })
            .map(|(index, unit)| RetainedUnit {
                unit: UnitId(index),
                name: unit.name,
                bytes: emitted
                    .unit_bytes
                    .as_ref()
                    .map_or_else(|| written_body(&unit.body_range), |bytes| bytes[index]),
                root: first[index],
            })
            .collect();
        Self {
            level,
            embedding: emitted.embedding,
            roots,
            units,
            total_units: manifest.units.len(),
            runtime_bytes: emitted.bytes,
            constants: emitted.constants,
        }
    }

    /// Bytes of the embedded unit bodies.
    pub fn unit_bytes(&self) -> usize {
        self.units.iter().map(|unit| unit.bytes).sum()
    }
}

/// The roots of a report: each name of `roots` with its unit (`units`, as
/// [`RuntimeRoots::units`] gives them) and where it was first demanded.
fn report_roots(
    program: &Program,
    roots: &RuntimeRoots,
    units: &[(UnitId, RootUse)],
) -> Vec<RuntimeRoot> {
    roots
        .names
        .iter()
        .zip(units)
        .map(|(&(name, site, used), &(unit, _))| RuntimeRoot {
            name,
            unit,
            used,
            demand: site.map_or(Demand::NamespaceRegistration, |expr| {
                let expr_data = &program.exprs[expr.0];
                Demand::Expression {
                    expr,
                    source_index: program.expr_source_index(expr_data),
                    span: expr_data.span.clone(),
                }
            }),
        })
        .collect()
}

/// One chunk's runtime as a chunked build writes it at `Advanced`: the names
/// its code and constants read, startup's also those it declares for every
/// chunk, its units by [`UnitId`], and the bytes of its factory expression,
/// or of its units' statements where terse output writes them at module
/// level, and of each unit in it (terse output).
#[derive(Clone, Debug, Default)]
pub(crate) struct ChunkRuntime {
    pub(crate) roots: RuntimeRoots,
    pub(crate) kept: Vec<bool>,
    pub(crate) bytes: usize,
    pub(crate) unit_bytes: Option<Vec<usize>>,
}

/// What each chunk of an `Advanced` chunked build holds and why
/// (`--size-report` with `--out-dir`; docs/code-splitting.md, "Phase 3"):
/// its bytes, its definitions, its constant table entries and its runtime
/// units, each with what first demanded it. Every unit of the build's
/// runtime is in exactly one chunk, the one whose signature is the roots
/// that need it.
#[derive(Clone, Debug)]
pub struct ChunkedRetention {
    pub level: OptimizationLevel,
    /// In plan order, startup first.
    pub chunks: Vec<ChunkRetention>,
    /// Units in the whole runtime.
    pub total_units: usize,
}

/// One chunk of a [`ChunkedRetention`].
#[derive(Clone, Debug)]
pub struct ChunkRetention {
    /// The chunk's file name.
    pub file: String,
    /// Bytes of the chunk's file.
    pub bytes: usize,
    /// The definitions it holds, in program order.
    pub definitions: Vec<ChunkDefinition>,
    /// The constant table entries it declares, in declaration order.
    pub constants: Vec<ChunkConstantReport>,
    /// The runtime names its code and constants read, in first-demand order.
    pub roots: Vec<RuntimeRoot>,
    /// The units its runtime holds, in runtime order.
    pub units: Vec<ChunkUnit>,
    /// Bytes of its runtime factory expression, or of its units' statements
    /// at module level (terse output); zero without units.
    pub runtime_bytes: usize,
}

/// A unit of a [`ChunkRetention`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkUnit {
    pub unit: UnitId,
    pub name: &'static str,
    /// Bytes as the chunk embeds it, as [`RetainedUnit::bytes`] counts them.
    pub bytes: usize,
    /// The chunk, by index in [`ChunkedRetention::chunks`], and the index
    /// among its roots of the first root whose closure reaches the unit,
    /// taking the chunks' roots in plan order: a unit startup holds for a
    /// feature is the feature's, and one a feature's chunk holds may be
    /// another chunk's, when both need it.
    pub root: Option<(usize, usize)>,
}

/// A definition of a [`ChunkRetention`]: a top-level `def`, `defprotocol`
/// or `deftype` the chunk holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkDefinition {
    /// The first global it defines, `app.shared/fmt`.
    pub name: String,
    /// The namespace of the first root, in plan order, whose code reaches it
    /// (the entry for startup's root).
    pub root: String,
    /// The chunk, by index in [`ChunkedRetention::chunks`], of the form that
    /// first demanded it, and that demand. For a definition moved toward its
    /// readers (docs/code-splitting.md, "Items and signatures") it is the
    /// first reference among that root's reading forms; for one its
    /// namespace's chunk holds since it does not move, the definition
    /// itself, which runs as its namespace loads.
    pub demand: (usize, Demand),
    /// Whether its readers placed it rather than its namespace.
    pub moved: bool,
}

/// A constant table entry of a [`ChunkRetention`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkConstantReport {
    /// What it holds: `:app.main/editor`, `vector of 3`, `map shape of 2
    /// keys`.
    pub label: String,
    /// The first demand by code: the namespace of the first root, in plan
    /// order, of the chunk whose code read it, that chunk, by index in
    /// [`ChunkedRetention::chunks`], and the expression being written, if
    /// any. An entry other entries' initializers read has the earliest read
    /// of it or of an entry holding it.
    pub first: Option<(String, usize, Option<Demand>)>,
}

/// One chunk as [`ChunkedRetention::new`] reports it.
pub(crate) struct ChunkInput<'a> {
    pub(crate) file: &'a str,
    pub(crate) bytes: usize,
    pub(crate) runtime: &'a ChunkRuntime,
    pub(crate) constants: &'a [crate::emitter::ChunkConstant],
}

/// The demand of expression `expr` of `program`.
fn expression_demand(program: &Program, expr: ExprId) -> Demand {
    let data = &program.exprs[expr.0];
    Demand::Expression {
        expr,
        source_index: program.expr_source_index(data),
        span: data.span.clone(),
    }
}

/// The first reference to each global the top-level form `form` reads, by
/// source and then position, in one walk of the form.
fn first_references(program: &Program, form: ExprId) -> HashMap<crate::analyzer::GlobalId, ExprId> {
    let mut pending = vec![form];
    let mut visited = std::collections::HashSet::new();
    let mut first = HashMap::new();
    let position = |id: ExprId| {
        let data = &program.exprs[id.0];
        (data.source_index, data.span.start)
    };
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        if let crate::analyzer::ExprKind::Global(read) = program.exprs[id.0].kind {
            let at = first.entry(read).or_insert(id);
            if position(id) < position(*at) {
                *at = id;
            }
        }
        crate::program_fragment::visit_children(&program.exprs[id.0].kind, |child| {
            pending.push(child);
        });
    }
    first
}

impl ChunkedRetention {
    /// The report of `chunks`, those of `plan` in order, of the prepared
    /// `program`.
    pub(crate) fn new(
        program: &Program,
        level: OptimizationLevel,
        plan: &crate::chunks::ChunkPlan,
        chunks: &[ChunkInput<'_>],
    ) -> Self {
        let manifest = RuntimeManifest::embedded();
        let units = chunks
            .iter()
            .map(|chunk| chunk.runtime.roots.units(manifest))
            .collect::<Vec<_>>();
        let root_name = |root: usize| program.namespaces[plan.roots[root].namespace].clone();
        // The first root of a chunk's signature; startup's is the entry.
        let chunk_root = |chunk: usize| {
            root_name(
                plan.chunks[chunk]
                    .signature
                    .roots()
                    .next()
                    .unwrap_or(crate::chunks::STARTUP_ROOT),
            )
        };
        // Each reading form is walked once, however many definitions it
        // reaches.
        let mut references = HashMap::new();
        let mut definition = |item: &crate::chunks::Item| {
            let kind = &program.exprs[item.expr.0].kind;
            if !matches!(
                kind,
                crate::analyzer::ExprKind::Def { init: Some(_), .. }
                    | crate::analyzer::ExprKind::DefProtocol { .. }
                    | crate::analyzer::ExprKind::DefType { .. }
            ) {
                return None;
            }
            let mut primary = None;
            crate::application::visit_globals(kind, |global| {
                if primary.is_none() {
                    primary = Some(global);
                }
            });
            let global = &program.globals[primary.expect("a definition defines a global").0];
            let (root, demand) = match item.reached {
                Some((root, reader, _)) => {
                    let reader = &plan.items[reader];
                    let first = references
                        .entry(reader.expr)
                        .or_insert_with(|| first_references(program, reader.expr));
                    // The earliest reference to any global the definition
                    // defines (a protocol and its dispatchers). A method key
                    // naming a protocol's dispatcher reads it without a
                    // reference: the form demands it.
                    let mut at: Option<ExprId> = None;
                    crate::application::visit_globals(kind, |defined| {
                        if let Some(&id) = first.get(&defined) {
                            let data = &program.exprs[id.0];
                            let key = (data.source_index, data.span.start);
                            let replace = at.is_none_or(|best| {
                                let best = &program.exprs[best.0];
                                key < (best.source_index, best.span.start)
                            });
                            if replace {
                                at = Some(id);
                            }
                        }
                    });
                    let at = at.unwrap_or(reader.expr);
                    (root, (reader.chunk.0, expression_demand(program, at)))
                }
                None => {
                    let root = plan.namespace_signatures[item.namespace]
                        .roots()
                        .next()
                        .unwrap_or(crate::chunks::STARTUP_ROOT);
                    (root, (item.chunk.0, expression_demand(program, item.expr)))
                }
            };
            Some(ChunkDefinition {
                name: format!("{}/{}", global.namespace, global.name),
                root: root_name(root),
                demand,
                moved: item.reached.is_some(),
            })
        };
        // The roots of every chunk in plan order, each with its chunk and
        // its index there.
        let positions = units
            .iter()
            .enumerate()
            .flat_map(|(chunk, units)| (0..units.len()).map(move |index| (chunk, index)))
            .collect::<Vec<_>>();
        let first = manifest.reached_by_uses(&units.concat());
        let reports = chunks
            .iter()
            .zip(&plan.chunks)
            .zip(&units)
            .map(|((input, chunk), units)| (input, chunk, input.runtime, units))
            .map(|(input, chunk, runtime, units)| ChunkRetention {
                file: input.file.to_owned(),
                bytes: input.bytes,
                definitions: chunk
                    .items
                    .iter()
                    .filter_map(|&item| definition(&plan.items[item]))
                    .collect(),
                constants: input
                    .constants
                    .iter()
                    .map(|constant| ChunkConstantReport {
                        label: constant.label.clone(),
                        first: constant.first.map(|(chunk, site)| {
                            (
                                chunk_root(chunk.0),
                                chunk.0,
                                site.map(|site| expression_demand(program, site)),
                            )
                        }),
                    })
                    .collect(),
                roots: report_roots(program, &runtime.roots, units),
                units: manifest
                    .units
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| runtime.kept.get(*index).copied().unwrap_or(false))
                    .map(|(index, unit)| ChunkUnit {
                        unit: UnitId(index),
                        name: unit.name,
                        bytes: runtime
                            .unit_bytes
                            .as_ref()
                            .map_or_else(|| written_body(&unit.body_range), |bytes| bytes[index]),
                        root: first[index].map(|root| positions[root]),
                    })
                    .collect(),
                runtime_bytes: runtime.bytes,
            })
            .collect();
        Self {
            level,
            chunks: reports,
            total_units: manifest.units.len(),
        }
    }
}

/// A summary line of the build, then per chunk a summary line (its bytes,
/// units, constants and definitions), a table of its definitions with the
/// root and read that first reached each one moved toward its readers, a
/// table of its constant table entries with the read that first demanded
/// each, a table of the roots that add units to it (its own and, marked
/// with their chunk, other chunks') and a table of its units with the root
/// and source span that first reached each. A demand in another chunk
/// names that chunk's file.
impl fmt::Display for ChunkedRetention {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sum = |count: fn(&ChunkRetention) -> usize| self.chunks.iter().map(count).sum();
        let bytes = |chunk: &ChunkRetention| chunk.units.iter().map(|unit| unit.bytes).sum();
        writeln!(
            f,
            "{}: {} chunks, {} bytes, {} of {} units, {} unit bytes, {} runtime bytes, \
             {} constants, {} definitions",
            self.level,
            self.chunks.len(),
            thousands(sum(|chunk| chunk.bytes)),
            sum(|chunk| chunk.units.len()),
            self.total_units,
            thousands(self.chunks.iter().map(bytes).sum()),
            thousands(sum(|chunk| chunk.runtime_bytes)),
            thousands(sum(|chunk| chunk.constants.len())),
            thousands(sum(|chunk| chunk.definitions.len())),
        )?;
        let label = |chunk: usize, root: usize| self.chunks[chunk].roots[root].label();
        for (index, chunk) in self.chunks.iter().enumerate() {
            writeln!(f)?;
            writeln!(
                f,
                "{}: {} bytes, {} units, {} unit bytes, {} runtime bytes, {} constants, \
                 {} definitions",
                chunk.file,
                thousands(chunk.bytes),
                chunk.units.len(),
                thousands(bytes(chunk)),
                thousands(chunk.runtime_bytes),
                thousands(chunk.constants.len()),
                thousands(chunk.definitions.len()),
            )?;
            let located = |owner: usize, demand: &Demand| {
                if owner == index {
                    demand.to_string()
                } else {
                    format!("{}, {demand}", self.chunks[owner].file)
                }
            };
            // Name, root and demand columns, the name column at least
            // `header` wide.
            let table = |f: &mut fmt::Formatter<'_>,
                         header: &str,
                         rows: Vec<(&str, &str, String)>|
             -> fmt::Result {
                let name_width = rows.iter().map(|row| row.0.len()).max().unwrap_or(0);
                let root_width = rows.iter().map(|row| row.1.len()).max().unwrap_or(0);
                let (name_width, root_width) = (name_width.max(header.len()), root_width.max(4));
                writeln!(f)?;
                writeln!(
                    f,
                    "{header:<name_width$}  {:<root_width$}  first demanded by",
                    "root"
                )?;
                for (name, root, demand) in rows {
                    writeln!(f, "{name:<name_width$}  {root:<root_width$}  {demand}")?;
                }
                Ok(())
            };
            if !chunk.definitions.is_empty() {
                let rows = chunk
                    .definitions
                    .iter()
                    .map(|definition| {
                        let (owner, demand) = &definition.demand;
                        let demand = located(*owner, demand);
                        let demand = if definition.moved {
                            demand
                        } else {
                            format!("its namespace, {demand}")
                        };
                        (definition.name.as_str(), definition.root.as_str(), demand)
                    })
                    .collect();
                table(f, "definition", rows)?;
            }
            if !chunk.constants.is_empty() {
                let rows = chunk
                    .constants
                    .iter()
                    .map(|constant| match &constant.first {
                        Some((root, owner, Some(demand))) => (
                            constant.label.as_str(),
                            root.as_str(),
                            located(*owner, demand),
                        ),
                        Some((root, owner, None)) => (
                            constant.label.as_str(),
                            root.as_str(),
                            self.chunks[*owner].file.clone(),
                        ),
                        None => (constant.label.as_str(), "-", "-".to_owned()),
                    })
                    .collect();
                table(f, "constant", rows)?;
            }
            // Its own roots, then other chunks' that add units here.
            let mut listed = (0..chunk.roots.len())
                .map(|root| (index, root))
                .collect::<Vec<_>>();
            for unit in &chunk.units {
                if let Some(root) = unit.root.filter(|root| !listed.contains(root)) {
                    listed.push(root);
                }
            }
            let mut added = vec![(0, 0); listed.len()];
            for unit in &chunk.units {
                if let Some(at) = unit
                    .root
                    .and_then(|root| listed.iter().position(|r| *r == root))
                {
                    added[at].0 += 1;
                    added[at].1 += unit.bytes;
                }
            }
            let names = listed
                .iter()
                .map(|&(chunk, root)| label(chunk, root))
                .collect::<Vec<_>>();
            let demand = |(owner, root): (usize, usize)| {
                let demand = self.chunks[owner].roots[root].demand.to_string();
                if owner == index {
                    demand
                } else {
                    format!("{}, {demand}", self.chunks[owner].file)
                }
            };
            let name_width = names.iter().map(String::len).max().unwrap_or(0).max(4);
            if !listed.is_empty() {
                writeln!(f)?;
                writeln!(
                    f,
                    "{:<name_width$}  {:>5}  {:>9}  first demanded by",
                    "root", "units", "bytes"
                )?;
                for ((name, &root), (units, bytes)) in names.iter().zip(&listed).zip(&added) {
                    writeln!(
                        f,
                        "{name:<name_width$}  {units:>5}  {:>9}  {}",
                        thousands(*bytes),
                        demand(root)
                    )?;
                }
            }
            if !chunk.units.is_empty() {
                let unit_width = chunk
                    .units
                    .iter()
                    .map(|unit| unit.name.len())
                    .max()
                    .unwrap_or(0)
                    .max(4);
                writeln!(f)?;
                writeln!(
                    f,
                    "{:<unit_width$}  {:>7}  {:<name_width$}  first demanded by",
                    "unit", "bytes", "root"
                )?;
                for unit in &chunk.units {
                    let (root, demand) = match unit.root {
                        Some(root) => {
                            let at = listed.iter().position(|r| *r == root).unwrap();
                            (names[at].as_str(), demand(root))
                        }
                        None => ("-", "-".to_owned()),
                    };
                    writeln!(
                        f,
                        "{:<unit_width$}  {:>7}  {root:<name_width$}  {demand}",
                        unit.name,
                        thousands(unit.bytes)
                    )?;
                }
            }
        }
        Ok(())
    }
}

fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// A summary line, a table of roots with the units and bytes each adds, and a
/// table of every embedded unit with its bytes and the root and source span
/// that first reached it.
impl fmt::Display for RetentionReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let embedding = match self.embedding {
            RuntimeEmbedding::None => {
                return writeln!(f, "{}: no runtime embedded", self.level);
            }
            RuntimeEmbedding::Whole => "whole runtime",
            RuntimeEmbedding::Slice => "runtime slice",
        };
        writeln!(
            f,
            "{}: {embedding}, {} of {} units, {} unit bytes, {} runtime bytes",
            self.level,
            self.units.len(),
            self.total_units,
            thousands(self.unit_bytes()),
            thousands(self.runtime_bytes)
        )?;
        let pool = &self.constants;
        if pool.entries > 0 {
            let functions = if pool.functions > 0 {
                format!(", {} functions", thousands(pool.functions))
            } else {
                String::new()
            };
            writeln!(
                f,
                "constant pool: {} entries ({} composite, {} lazy{functions}), {} bytes",
                thousands(pool.entries),
                thousands(pool.composites),
                thousands(pool.lazy),
                thousands(pool.bytes)
            )?;
        }
        let mut added = vec![(0, 0); self.roots.len()];
        for unit in &self.units {
            if let Some(root) = unit.root {
                added[root].0 += 1;
                added[root].1 += unit.bytes;
            }
        }
        let names = self
            .roots
            .iter()
            .map(RuntimeRoot::label)
            .collect::<Vec<_>>();
        let name_width = names.iter().map(String::len).max().unwrap_or(0).max(4);
        writeln!(f)?;
        writeln!(
            f,
            "{:<name_width$}  {:>5}  {:>9}  first demanded by",
            "root", "units", "bytes"
        )?;
        for ((root, name), (units, bytes)) in self.roots.iter().zip(&names).zip(&added) {
            writeln!(
                f,
                "{name:<name_width$}  {units:>5}  {:>9}  {}",
                thousands(*bytes),
                root.demand
            )?;
        }
        let unit_width = self
            .units
            .iter()
            .map(|unit| unit.name.len())
            .max()
            .unwrap_or(0)
            .max(4);
        writeln!(f)?;
        writeln!(
            f,
            "{:<unit_width$}  {:>7}  {:<name_width$}  first demanded by",
            "unit", "bytes", "root"
        )?;
        for unit in &self.units {
            let (root, demand) = match unit.root {
                Some(root) => (names[root].as_str(), self.roots[root].demand.to_string()),
                None => ("-", "whole runtime".to_owned()),
            };
            writeln!(
                f,
                "{:<unit_width$}  {:>7}  {root:<name_width$}  {demand}",
                unit.name,
                thousands(unit.bytes)
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_names_print_as_emitted_and_roots_keep_their_first_site() {
        assert_eq!(RuntimeName::export("keyword").to_string(), "rt.keyword");
        assert_eq!(RuntimeName::core("add").to_string(), "rt.core.add");
        assert_eq!(
            RuntimeName::compiler_forms("jsArray").to_string(),
            "rt.compilerForms.jsArray"
        );
        let mut roots = RuntimeRoots::default();
        roots.demand(RuntimeName::core("add"), Some(ExprId(3)));
        roots.demand(RuntimeName::export("keyword"), Some(ExprId(5)));
        roots.demand(RuntimeName::core("add"), Some(ExprId(7)));
        roots.demand(RuntimeName::export("symbol"), None);
        assert_eq!(
            roots.names,
            [
                (RuntimeName::core("add"), Some(ExprId(3)), NameUse::Value),
                (
                    RuntimeName::export("keyword"),
                    Some(ExprId(5)),
                    NameUse::Value
                ),
                (RuntimeName::export("symbol"), None, NameUse::Value),
            ]
        );
        assert!(roots.contains("core", Some("add")));
        assert!(!roots.contains("core", None));
        assert!(roots.direct_bindings().is_empty());

        let direct = RuntimeName::direct("coreCells", Some("printFn"));
        assert_eq!(direct.to_string(), "rt$coreCells.printFn");
        assert_eq!(RuntimeName::direct("add", None).to_string(), "rt$add");
        let mut roots = RuntimeRoots::default();
        roots.demand(direct, Some(ExprId(1)));
        roots.demand(RuntimeName::direct("add", None), None);
        roots.demand(RuntimeName::direct("coreCells", Some("printLength")), None);
        assert!(
            roots.contains_direct("coreCells") && !roots.contains("coreCells", Some("printFn"))
        );
        assert_eq!(roots.direct_bindings(), ["coreCells", "add"]);

        // A name only called stays a call; read as a value or both called and
        // kept, it escapes. A name only kept is not returned by the slice.
        let mut roots = RuntimeRoots::default();
        let name = |binding| RuntimeName::direct(binding, None);
        roots.record(name("add"), Some(ExprId(1)), NameUse::Call);
        roots.record(name("add"), Some(ExprId(2)), NameUse::Call);
        roots.record(name("inc"), Some(ExprId(3)), NameUse::Call);
        roots.demand(name("inc"), Some(ExprId(4)));
        roots.record(name("countProtocol"), Some(ExprId(5)), NameUse::Keep);
        roots.record(name("seqProtocol"), Some(ExprId(6)), NameUse::Keep);
        roots.record(name("seqProtocol"), Some(ExprId(7)), NameUse::Call);
        assert_eq!(
            roots
                .names
                .iter()
                .map(|(name, site, used)| (name.binding, *site, *used))
                .collect::<Vec<_>>(),
            [
                ("add", Some(ExprId(1)), NameUse::Call),
                ("inc", Some(ExprId(3)), NameUse::Value),
                ("countProtocol", Some(ExprId(5)), NameUse::Keep),
                ("seqProtocol", Some(ExprId(6)), NameUse::Value),
            ]
        );
        assert_eq!(roots.direct_bindings(), ["add", "inc", "seqProtocol"]);
        assert!(!roots.contains_direct("countProtocol"));
        assert_eq!(thousands(334_504), "334,504");
        assert_eq!(thousands(999), "999");
    }

    #[test]
    fn member_unit_matches_every_upstream_member_and_type_static() {
        assert_eq!(member_unit("EMPTY"), Some(TYPE_STATICS_UNIT));
        for &name in UPSTREAM_MEMBERS {
            assert_eq!(member_unit(name), Some(format!("member_{name}").as_str()));
        }
        for &name in TYPE_STATICS {
            let expected = if name == "EMPTY" {
                TYPE_STATICS_UNIT.to_owned()
            } else {
                format!("member_{name}")
            };
            assert_eq!(member_unit(name), Some(expected.as_str()));
        }
        for absent in [
            "",
            "empty",
            "member_first",
            "not_a_member_at_all_way_too_long",
            "__proto__",
            "αβγ",
        ] {
            assert_eq!(member_unit(absent), None, "unexpected match for {absent:?}");
        }
    }
}
