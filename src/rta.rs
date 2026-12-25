//! Rapid type analysis over the program's types and protocols: Phase 2 step 4
//! of docs/advanced-optimization.md (light-cljs-211), at `Advanced` only.
//!
//! [`analyze`] walks the prepared program from its root, as emission will, but
//! enters a method body of a `deftype`, `defrecord`, `reify` or `extend-type`
//! only once the method can run: once its type has an instance and the program
//! calls the method. What it finds reachable can make more types instantiated
//! and more methods called, so the walk runs to the least fixed point, the
//! optimistic analysis that keeps neither of two types whose methods only
//! construct each other. Closure keeps every implementation of a slot once
//! its dispatcher is reachable (`RemoveUnusedCode.java:527-559`).
//!
//! # Instances and calls
//!
//! - A program type is *instantiated* when reachable code constructs it
//!   (`new T`, `->T`, `map->T`), or reads its constructor in any other way than
//!   as the class of `instance?` or the target of `extend-type`: a value read
//!   escapes, so code the analysis cannot see may construct it, and so does an
//!   assignment. A `deftype`/`defrecord` whose value is used, and a raw
//!   `deftype*`, count as reads. A `reify` has an instance whenever it is
//!   reached.
//! - A program protocol method is *dispatched* when reachable code reads its
//!   global (calls it or uses it as a value), so the output defines its
//!   dispatcher; it is *called* when it is dispatched or a call of it is
//!   devirtualized (below). Methods are tracked by name, so a called method
//!   keeps all its arities.
//! - A program protocol is *observed* when reachable code reads its global or
//!   tests it with `satisfies?` or `implements?`, which read the marker slots
//!   of its implementations.
//! - Code that names a protocol slot (`cljs$user$P$m$arity$1`, or the marker
//!   `cljs$user$P$`) anywhere in a property, method, component of a `js/`
//!   path, string or `js*` text may read it on any instance: the method
//!   counts as called, the protocol as observed. A text names a method where
//!   it holds `cljs$user$P$m$arity$`, whatever follows, so no character
//!   around a slot hides it.
//!
//! # What stays installed
//!
//! A method entry stays when it can run:
//!
//! - on a program type (`deftype`, `defrecord`, or `extend-type` of a type
//!   only that form defines and nothing assigns), when the type is
//!   instantiated, and for a program protocol's method when it is called, for
//!   its marker when the protocol is observed;
//! - on a `reify` or with `specify!`, when the method is called or the marker
//!   observed;
//! - on anything else (`extend-type` of `string`, `default`, a runtime type),
//!   when the method is dispatched or the marker observed: devirtualized calls
//!   only reach program types.
//!
//! Core protocol methods (`IEquiv`, `ILookup`, `IFn`, `Object`, ...) stay
//! whenever their type is instantiated, since the runtime dispatches them. An
//! `extend-type` whose value is used keeps every method, because it returns
//! the last one.
//!
//! [`TypeAnalysis::apply`] then rewrites the program: dropped entries leave
//! their method lists; a type without instances that nothing reads loses its
//! `deftype` entirely, and one only tested with `instance?` or extended keeps
//! a bare constructor; an `extend-type` that has no method left disappears
//! when it extends a host type name or a type defined earlier at top level,
//! so that the error of extending a type not yet defined stays; a positional
//! or map factory nothing reads is not defined (the positional one since
//! light-cljs-264); a `defprotocol` defines only the protocol and
//! dispatchers something reads; and a top-level definition that preparation
//! would remove once unread goes when only dropped methods read it. Emission
//! gives a type its static `getBasis` only when reachable code names it, and
//! the runtime's types their upstream fields and methods
//! ([`crate::runtime_slice::UPSTREAM_MEMBERS`]) only when it names one, and
//! their statics ([`crate::runtime_slice::TYPE_STATICS`]) only when it names
//! one or reads an empty literal.
//! The runtime installs each core protocol method of records where an
//! operation dispatching it is kept; where reachable code names the slot of
//! one ([`crate::runtime_slice::RECORD_METHODS`]) in the ways it can name a
//! program protocol's slot, emission of a record also keeps a unit that the
//! method waits for. Where it names a protocol mask, with which a host value
//! can declare core protocols, or the marker or a method slot of a protocol
//! of [`crate::runtime_slice::PROTOCOL_ROOTS`], emission keeps the units such
//! a value needs ([`TypeAnalysis::named_protocol_declarations`]). Where a
//! program that keeps light.lazy's `Loadable` names what the runtime gives
//! that type or its instances as a deftype's
//! ([`crate::runtime_slice::LOADABLE_MEMBERS`]), emission keeps a unit that
//! the effect adding it waits for ([`TypeAnalysis::named_loadable_members`]).
//! Multimethods keep their tables in the atoms they were built with only
//! where the program could see them otherwise than through an operation that
//! keeps them itself, fill one past eight methods or give a hierarchy
//! ancestors (see [`post_walk_scan`]); elsewhere `defmulti` gives them nil
//! tables and hierarchy, `-add-method` calls `addMethodDirect`, and they are
//! named by the text of their symbols where nothing but messages can read the
//! names.
//!
//! # Devirtualization
//!
//! A call of a program protocol method whose receiver inference types as an
//! instance of one program type ([`Known::Instance`]) that implements the
//! method at the call's arity reads the implementation from the receiver's
//! slot, `r["ns$P$m$arity$2"](r, x)`, exactly as the dispatcher does
//! (`protocolMethod` in `src/js_runtime.js`), instead of calling the
//! dispatcher. It applies when the method is defined once, never assigned,
//! takes no rest arguments and is not extendable through metadata, and both
//! the protocol and the type are defined at top level, the protocol first, so
//! that the dispatcher is defined wherever an instance exists. A later
//! `extend-type` or `specify!` replaces the slot, which the call then reads.
//!
//! # Soundness
//!
//! Every method entry that can run stays: a program protocol method runs only
//! through its dispatcher or a slot read on an instance (devirtualized, or by a
//! name in the program text), and an instance exists only where reachable code
//! made it or a constructor escaped. Protocol slots are compiler-owned names,
//! not host-facing ones, so host code that calls a slot the program does not
//! name is outside the contract, as is raw JavaScript that builds instances
//! from a prototype it was not given.
use std::collections::{HashMap, HashSet};
use std::sync::{
    LazyLock,
    atomic::{AtomicBool, Ordering},
};

use crate::analyzer::{CoreFnId, ExprId, ExprKind, GlobalId, MethodDispatch, Program, StringId};
use crate::core_operations::Type;
use crate::inference::{Definition, Inference, Known, ProgramFacts};
use crate::scheduler::Slots;

/// The result of [`analyze`]: what [`TypeAnalysis::apply`] rewrites and
/// emission reads.
#[doc(hidden)]
pub struct TypeAnalysis {
    /// Expressions the walk reached, by `ExprId`.
    live: Vec<bool>,
    /// Program types with instances, by `GlobalId` of the constructor.
    instantiated: Vec<bool>,
    /// Globals reachable code reads, by `GlobalId`.
    read: Vec<bool>,
    /// Protocol method globals whose dispatcher reachable code reads.
    dispatched: Vec<bool>,
    /// Method entries that stay, by owner expression (a `DefType`, `Reify` or
    /// `ExtendType`), in method order.
    kept: HashMap<ExprId, Vec<bool>>,
    /// Devirtualized calls and the slot each reads.
    direct: HashMap<ExprId, String>,
    /// `extend-type` forms that do nothing once their methods are gone, by
    /// `ExprId` (see `Walker::quiet_extension`).
    quiet: Vec<bool>,
    /// Expressions whose value emission discards, by `ExprId`.
    discarded: Vec<bool>,
    /// Whether reachable code names `getBasis` (see [`post_walk_scan`]).
    basis: bool,
    /// The first reachable expression that names `EMPTY`, a static of the
    /// runtime's types.
    statics: Option<ExprId>,
    /// The flag units of the upstream members and the other statics that
    /// reachable code names, each with the first expression naming it.
    member_units: Vec<(&'static str, ExprId)>,
    /// The units to root for the record methods whose slots reachable code
    /// names, each with the first expression naming one.
    record_methods: Vec<(&'static str, ExprId)>,
    /// The units to root for the core protocol declarations reachable code
    /// names, each with the first expression naming one.
    declarations: Vec<(&'static str, ExprId)>,
    /// The units to root for the members of `Loadable` reachable code names,
    /// each with the first expression naming one.
    loadable_members: Vec<(&'static str, ExprId)>,
    /// The first reachable expression that needs the tables of multimethods
    /// (see [`post_walk_scan`]).
    tables: Option<ExprId>,
    /// Whether reachable code builds multimethods whose tables are arrays,
    /// where only they implement `IMultiFn` (see [`post_walk_scan`]).
    lean_multi: bool,
    /// Whether multimethods are named by the text of their symbols (see
    /// [`post_walk_scan`]).
    names: bool,
    /// Whether reachable code keeps full `filter` (1-arity, wrong-arity, value,
    /// replacement, `flatten`, `random-sample`, or full `remove`).
    keeps_full_filter: bool,
    /// Whether reachable code keeps full `remove` (1-arity, wrong-arity, value,
    /// or replacement).
    keeps_full_remove: bool,
}

/// What a rewrite removed, for [`crate::ApplicationStats`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(hidden)]
pub struct Rewrite {
    pub removed_definitions: usize,
    pub uninstantiated_types: usize,
    pub dropped_methods: usize,
    pub devirtualized_calls: usize,
}

/// What must hold for a method entry to stay, besides its owner being reached.
#[derive(Clone, Copy, Debug)]
enum Then {
    Nothing,
    /// The program protocol method with this dense id is called.
    Called(usize),
    /// ... dispatched.
    Dispatched(usize),
    /// The program protocol with this dense id is observed.
    Observed(usize),
}

#[derive(Clone, Copy, Debug)]
struct Entry {
    owner: ExprId,
    index: usize,
    /// The program type that must be instantiated first.
    instance: Option<GlobalId>,
    then: Then,
}

struct Walker<'p> {
    program: &'p Program,
    inference: &'p Inference,
    /// Top-level definitions preparation may still remove: visited only once
    /// their global is read.
    candidates: &'p [bool],
    /// Dense ids of program protocol method keys and of protocol marker keys.
    method_ids: HashMap<&'p str, usize>,
    protocol_ids: HashMap<String, usize>,
    /// By `GlobalId`: the method id of a protocol method global, the protocol
    /// id of a protocol global, and the program type a constructor or factory
    /// global builds.
    method_of: Vec<Option<usize>>,
    protocol_of: Vec<Option<usize>>,
    type_of: Vec<Option<GlobalId>>,
    /// What every slot of a program protocol method starts with
    /// (`cljs$user$P$m$arity$`), and the marker slots (`cljs$user$P$`), each
    /// with the method (none for a marker) and protocol ids, more than one
    /// pair where names munge alike.
    slots: HashMap<String, Vec<(Option<usize>, usize)>>,
    /// The distinct lengths of the keys of `slots`, ascending.
    slot_lengths: Vec<usize>,
    /// Runtime names of core operations the program may replace (sorted,
    /// deduplicated, from [`crate::inference::ProgramFacts::replaced_names`]).
    replaced_core_names: Vec<&'static str>,

    live: Vec<bool>,
    instantiated: Vec<bool>,
    read: Vec<bool>,
    called: Vec<bool>,
    dispatched: Vec<bool>,
    observed: Vec<bool>,
    kept: HashMap<ExprId, Vec<bool>>,
    direct: HashMap<ExprId, String>,
    quiet: Vec<bool>,
    discarded: Vec<bool>,

    pending: Vec<ExprId>,
    on_instance: Vec<Vec<Entry>>,
    on_called: Vec<Vec<Entry>>,
    on_dispatched: Vec<Vec<Entry>>,
    on_observed: Vec<Vec<Entry>>,
    on_read: Vec<Vec<ExprId>>,

    has_records: bool,
    has_loadable: bool,
    has_multifn: bool,
}

/// Run the analysis over `program` as prepared, with its inferred types.
/// `candidates` marks the top-level definitions preparation would remove when
/// nothing reads them (by `ExprId`); `exports` are read from outside.
#[cfg(test)]
pub(crate) fn analyze(
    program: &Program,
    inference: &Inference,
    candidates: &[bool],
    exports: &[GlobalId],
) -> TypeAnalysis {
    analyze_with_slots(program, inference, candidates, exports, Slots::ONE)
}

/// [`analyze`] on `slots` CPU work slots (`--jobs N`), fusing the post-walk
/// arena scans into a single parallel chunked pass via [`crate::scheduler::map`]
/// and overlapping one-time `RuntimeManifest::embedded()` initialization with
/// the reachability walk when parallel.
#[doc(hidden)]
pub fn analyze_with_slots(
    program: &Program,
    inference: &Inference,
    candidates: &[bool],
    exports: &[GlobalId],
    slots: Slots,
) -> TypeAnalysis {
    const PARALLEL_RTA_THRESHOLD: usize = 4_096;
    static MANIFEST_WARMED: AtomicBool = AtomicBool::new(false);

    let globals = program.globals.len();
    let mut method_ids: HashMap<&str, usize> = HashMap::new();
    let mut protocol_ids: HashMap<String, usize> = HashMap::new();
    let mut method_of = vec![None; globals];
    let mut protocol_of = vec![None; globals];
    let mut type_of = vec![None; globals];
    let mut slots_map: HashMap<String, Vec<(Option<usize>, usize)>> = HashMap::new();
    let mut raw_types = Vec::new();
    for expr in &program.exprs {
        match &expr.kind {
            ExprKind::DefProtocol {
                global, methods, ..
            } => {
                let binding = &program.globals[global.0];
                let marker = format!("{}/{}", binding.namespace, binding.name);
                let next = protocol_ids.len();
                let protocol = *protocol_ids.entry(marker.clone()).or_insert(next);
                protocol_of[global.0] = Some(protocol);
                slots_map
                    .entry(protocol_slot_stem(&marker, 0))
                    .or_default()
                    .push((None, protocol));
                for method in methods {
                    let next = method_ids.len();
                    let id = *method_ids.entry(method.key.as_str()).or_insert(next);
                    method_of[method.global.0] = Some(id);
                    let mut prefix = protocol_slot_stem(&method.key, 1);
                    prefix.pop();
                    slots_map
                        .entry(prefix)
                        .or_default()
                        .push((Some(id), protocol));
                }
            }
            ExprKind::DefType { global, layout, .. } => {
                for g in std::iter::once(global)
                    .chain(&layout.constructor)
                    .chain(&layout.map_constructor)
                {
                    type_of[g.0] = Some(*global);
                }
                if layout.constructor.is_none() {
                    raw_types.push(*global);
                }
            }
            _ => (),
        }
    }
    let methods = method_ids.len();
    let protocols = protocol_ids.len();
    let mut slot_lengths: Vec<usize> = slots_map.keys().map(String::len).collect();
    slot_lengths.sort_unstable();
    slot_lengths.dedup();
    // Emission discards the value of every form of a `do` but the last
    // (the expression's own `context` is how analysis saw it, which for a
    // top-level form is `Return`).
    let mut discarded = vec![false; program.exprs.len()];
    let mut discarded_dos = Vec::new();
    for expr in &program.exprs {
        if let ExprKind::Do(items) = &expr.kind
            && let Some((_, init)) = items.split_last()
        {
            for item in init {
                discarded[item.0] = true;
                discarded_dos.push(*item);
            }
        }
    }
    // ... and of the last form of a `do` whose value it discards.
    while let Some(id) = discarded_dos.pop() {
        if let ExprKind::Do(items) = &program.exprs[id.0].kind
            && let Some(last) = items.last()
            && !std::mem::replace(&mut discarded[last.0], true)
        {
            discarded_dos.push(*last);
        }
    }
    let mut walker = Walker {
        program,
        inference,
        candidates,
        method_ids,
        protocol_ids,
        method_of,
        protocol_of,
        type_of,
        slots: slots_map,
        slot_lengths,
        replaced_core_names: inference.facts().replaced_names(),
        live: vec![false; program.exprs.len()],
        instantiated: vec![false; globals],
        read: vec![false; globals],
        called: vec![false; methods],
        dispatched: vec![false; methods],
        observed: vec![false; protocols],
        kept: HashMap::new(),
        direct: HashMap::new(),
        quiet: vec![false; program.exprs.len()],
        discarded,
        pending: vec![program.root],
        on_instance: vec![Vec::new(); globals],
        on_called: vec![Vec::new(); methods],
        on_dispatched: vec![Vec::new(); methods],
        on_observed: vec![Vec::new(); protocols],
        on_read: vec![Vec::new(); globals],
        has_records: false,
        has_loadable: false,
        has_multifn: false,
    };
    // A raw `deftype*` builds its type with code the analysis does not follow.
    for global in raw_types {
        walker.instantiate(global);
    }
    for global in exports {
        walker.read_global(*global, false);
    }
    if slots != Slots::ONE
        && program.exprs.len() >= PARALLEL_RTA_THRESHOLD
        && !MANIFEST_WARMED.load(Ordering::Relaxed)
    {
        enum WalkOrInit<'p> {
            Walk(Box<Walker<'p>>),
            InitManifest,
        }
        let mut results = crate::scheduler::map(
            slots,
            vec![
                (100, WalkOrInit::Walk(Box::new(walker))),
                (50, WalkOrInit::InitManifest),
            ],
            |job| match job {
                WalkOrInit::Walk(mut walker) => {
                    walker.run();
                    Some(walker)
                }
                WalkOrInit::InitManifest => {
                    let _ = crate::runtime_manifest::RuntimeManifest::embedded();
                    MANIFEST_WARMED.store(true, Ordering::Relaxed);
                    None
                }
            },
        );
        walker = *results.remove(0).expect("walk job returns its walker");
    } else {
        walker.run();
    }
    let Walker {
        live,
        instantiated,
        read,
        dispatched,
        method_of,
        kept,
        direct,
        quiet,
        discarded,
        has_records,
        has_loadable,
        has_multifn,
        ..
    } = walker;
    let dispatched = method_of
        .iter()
        .map(|method| method.is_some_and(|id| dispatched[id]))
        .collect();
    let PostWalkResult {
        basis,
        statics,
        member_units,
        record_methods,
        declarations,
        loadable_members,
        tables,
        lean_multi,
        names,
        keeps_full_filter,
        keeps_full_remove,
    } = post_walk_scan(
        program,
        &live,
        inference.facts(),
        has_records,
        has_loadable,
        has_multifn,
        slots,
    );
    TypeAnalysis {
        live,
        instantiated,
        read,
        dispatched,
        kept,
        direct,
        quiet,
        discarded,
        basis,
        statics,
        member_units,
        record_methods,
        declarations,
        loadable_members,
        tables,
        lean_multi,
        names,
        keeps_full_filter,
        keeps_full_remove,
    }
}

impl Walker<'_> {
    fn run(&mut self) {
        while let Some(id) = self.pending.pop() {
            self.visit(id);
        }
    }

    fn visit(&mut self, id: ExprId) {
        let program = self.program;
        let expr = &program.exprs[id.0];
        // Global reads are leaves; each read counts, wherever it occurs.
        if let ExprKind::Global(global) = expr.kind {
            self.live[id.0] = true;
            self.read_global(global, false);
            return;
        }
        if let ExprKind::Def { global, .. } = expr.kind
            && self.candidates.get(id.0).copied().unwrap_or(false)
            && !self.read[global.0]
        {
            self.on_read[global.0].push(id);
            return;
        }
        if std::mem::replace(&mut self.live[id.0], true) {
            return;
        }
        match &expr.kind {
            ExprKind::DefType {
                record: true,
                layout,
                ..
            } if layout.constructor.is_some() => self.has_records = true,
            ExprKind::LoadableType => self.has_loadable = true,
            ExprKind::CoreFn(CoreFnId::MultiFn) => self.has_multifn = true,
            _ => (),
        }
        self.named_slots(&expr.kind);
        match &expr.kind {
            ExprKind::DefType {
                global,
                layout,
                methods,
                ..
            } => {
                self.pending.extend(layout.body.iter().chain(&layout.masks));
                // The value of the form is the type, which then escapes.
                if !self.discarded[id.0] {
                    self.read_global(*global, false);
                }
                self.entries(id, methods, Some(*global), true);
            }
            ExprKind::Reify {
                metadata, methods, ..
            } => {
                self.pending.extend(metadata);
                self.entries(id, methods, None, true);
            }
            ExprKind::ExtendType {
                instance,
                return_target,
                target,
                methods,
            } => {
                // An `extend-type` whose value is used returns its last method.
                let all = !self.discarded[id.0] && !*return_target;
                // The type of a program `deftype` or `defrecord` that nothing
                // else defines or assigns: then the methods are its methods.
                let program_type = match program.exprs[target.0].kind {
                    ExprKind::Global(global) if !*instance => self.type_of[global.0].filter(|t| {
                        *t == global && self.inference.facts().program_type(global).is_some()
                    }),
                    _ => None,
                };
                match program_type {
                    // `apply` leaves out the extension of a type defined
                    // earlier once its methods are gone, and with it the read.
                    Some(global) if !all && self.quiet_extension(id, global) => {
                        self.live[target.0] = true;
                        self.quiet[id.0] = true;
                    }
                    Some(global) => {
                        self.live[target.0] = true;
                        self.read_global(global, true);
                    }
                    None => {
                        // A host type name, unreplaced runtime constructor, or
                        // standard ECMAScript built-in constructor: without
                        // methods, nothing to do. Defer visiting `target` until
                        // a method is actually kept so dropped extensions do
                        // not mark their targets live.
                        let quiet = !all && !*instance && self.quiet_target(*target);
                        self.quiet[id.0] = quiet;
                        if !quiet {
                            self.pending.push(*target);
                        }
                    }
                }
                if all {
                    // Also when there are none to keep.
                    self.kept
                        .entry(id)
                        .or_insert_with(|| vec![false; methods.len()]);
                    for (index, _) in methods.iter().enumerate() {
                        self.activate(Entry {
                            owner: id,
                            index,
                            instance: None,
                            then: Then::Nothing,
                        });
                    }
                } else {
                    self.entries(
                        id,
                        methods,
                        program_type,
                        program_type.is_some() || *instance,
                    );
                }
            }
            ExprKind::InstanceOf { class, value } => {
                match program.exprs[class.0].kind {
                    ExprKind::Global(global)
                        if self.type_of[global.0].is_some_and(|t| t == global) =>
                    {
                        self.live[class.0] = true;
                        self.read_global(global, true);
                    }
                    _ => self.pending.push(*class),
                }
                self.pending.push(*value);
            }
            ExprKind::ProtocolPredicate {
                protocol,
                value,
                key,
                direct,
            } => {
                if let Some(&protocol) = self.protocol_ids.get(key.as_str()) {
                    self.observe(protocol);
                }
                if !*direct {
                    self.pending.push(*protocol);
                }
                self.pending.push(*value);
            }
            ExprKind::Call { callee, args } => {
                if let Some((method, slot)) = self.devirtualize(id) {
                    self.call(method);
                    self.direct.insert(id, slot);
                } else {
                    self.pending.push(*callee);
                }
                self.pending.extend(args);
            }
            _ => crate::program_fragment::visit_children(&program.exprs[id.0].kind, |child| {
                self.pending.push(child);
            }),
        }
    }

    /// Register the method entries of `owner`. `instance` is the program type
    /// whose instances the methods belong to, if any; `called` says whether a
    /// program protocol method needs to be called (a slot an instance of a
    /// program type may be devirtualized to) or dispatched.
    fn entries(
        &mut self,
        owner: ExprId,
        methods: &[(MethodDispatch, crate::analyzer::FnMethod)],
        instance: Option<GlobalId>,
        called: bool,
    ) {
        self.kept
            .entry(owner)
            .or_insert_with(|| vec![false; methods.len()]);
        for (index, (dispatch, method)) in methods.iter().enumerate() {
            let then = match dispatch {
                MethodDispatch::Protocol(key) => match self.method_ids.get(key.as_str()) {
                    Some(&id) if called => Then::Called(id),
                    Some(&id) => Then::Dispatched(id),
                    None => Then::Nothing,
                },
                MethodDispatch::Builtin(key)
                    if method.params.is_empty() && method.rest.is_none() =>
                {
                    match self.protocol_ids.get(key.as_str()) {
                        Some(&id) => Then::Observed(id),
                        None => Then::Nothing,
                    }
                }
                MethodDispatch::Builtin(_) => Then::Nothing,
            };
            self.require(Entry {
                owner,
                index,
                instance,
                then,
            });
        }
    }

    fn require(&mut self, entry: Entry) {
        if let Some(global) = entry.instance
            && !self.instantiated[global.0]
        {
            self.on_instance[global.0].push(entry);
            return;
        }
        match entry.then {
            Then::Called(id) if !self.called[id] => self.on_called[id].push(entry),
            Then::Dispatched(id) if !self.dispatched[id] => self.on_dispatched[id].push(entry),
            Then::Observed(id) if !self.observed[id] => self.on_observed[id].push(entry),
            _ => self.activate(entry),
        }
    }

    fn activate(&mut self, entry: Entry) {
        let program = self.program;
        let (methods, quiet_target) = match &program.exprs[entry.owner.0].kind {
            ExprKind::DefType { methods, .. } | ExprKind::Reify { methods, .. } => (methods, None),
            ExprKind::ExtendType {
                target, methods, ..
            } => (methods, self.quiet[entry.owner.0].then_some(*target)),
            _ => unreachable!("method entries belong to types, reify and extensions"),
        };
        let kept = self
            .kept
            .entry(entry.owner)
            .or_insert_with(|| vec![false; methods.len()]);
        if !std::mem::replace(&mut kept[entry.index], true) {
            if let Some(target) = quiet_target
                && !self.live[target.0]
            {
                self.pending.push(target);
            }
            self.pending.push(methods[entry.index].1.body);
        }
    }

    /// A read of `global`; `benign` for the class of `instance?` and the
    /// target of `extend-type`, which use a program type without making one.
    fn read_global(&mut self, global: GlobalId, benign: bool) {
        if !std::mem::replace(&mut self.read[global.0], true) {
            let deferred = std::mem::take(&mut self.on_read[global.0]);
            self.pending.extend(deferred);
        }
        if let Some(program_type) = self.type_of[global.0]
            && (program_type != global || !benign)
        {
            self.instantiate(program_type);
        }
        if let Some(method) = self.method_of[global.0] {
            self.call(method);
            if !std::mem::replace(&mut self.dispatched[method], true) {
                for entry in std::mem::take(&mut self.on_dispatched[method]) {
                    self.require(entry);
                }
            }
        }
        if let Some(protocol) = self.protocol_of[global.0] {
            self.observe(protocol);
        }
    }

    /// A protocol slot the program names anywhere in one of the texts of
    /// an expression may be read on any instance: its method counts as
    /// called, and a marker's protocol as observed. Every key of `slots` ends
    /// in `$`, so each `$` of a text ends the keys the text holds there.
    fn named_slots(&mut self, kind: &ExprKind) {
        if self.slots.is_empty() {
            return;
        }
        let (slots, lengths) = (&self.slots, &self.slot_lengths);
        let mut named = Vec::new();
        texts_with_dollar(self.program, kind, |text| {
            for (position, _) in text.match_indices('$') {
                let end = position + 1;
                for &length in lengths.iter().take_while(|&&length| length <= end) {
                    let key = text.get(end - length..end);
                    if let Some(found) = key.and_then(|key| slots.get(key)) {
                        named.extend_from_slice(found);
                    }
                }
            }
        });
        for (method, protocol) in named {
            self.observe(protocol);
            if let Some(method) = method {
                self.call(method);
            }
        }
    }

    fn instantiate(&mut self, global: GlobalId) {
        if !std::mem::replace(&mut self.instantiated[global.0], true) {
            for entry in std::mem::take(&mut self.on_instance[global.0]) {
                self.require(entry);
            }
        }
    }

    fn call(&mut self, method: usize) {
        if !std::mem::replace(&mut self.called[method], true) {
            for entry in std::mem::take(&mut self.on_called[method]) {
                self.require(entry);
            }
        }
    }

    fn observe(&mut self, protocol: usize) {
        if !std::mem::replace(&mut self.observed[protocol], true) {
            for entry in std::mem::take(&mut self.on_observed[protocol]) {
                self.require(entry);
            }
        }
    }

    /// Whether the `extend-type` `extension` of the program type `global` runs
    /// after the type's only definition: both are top-level forms, the
    /// type's first. Without methods it then does nothing, so leaving it out
    /// cannot hide the error of extending a type not yet defined.
    fn quiet_extension(&self, extension: ExprId, global: GlobalId) -> bool {
        let facts = self.inference.facts();
        let Some((definition, _)) = facts.program_type(global) else {
            return false;
        };
        matches!(
            &self.program.exprs[definition.0].kind,
            ExprKind::DefType { layout, .. } if layout.constructor.is_some()
        ) && matches!(
            (facts.top_position(definition), facts.top_position(extension)),
            (Some(definition), Some(extension)) if definition < extension
        )
    }

    /// Whether `target` is a non-program-type `extend-type` / `extend-protocol`
    /// target for which an empty `extendType(target, [])` has no observable
    /// effect: a host type name string (`"nil"`, `"default"`, `"number"`, ...),
    /// an unreplaced runtime constructor (`CoreFn` with an uppercase runtime
    /// name, every one of which is a function with a non-null `.prototype`), or
    /// a standard ECMAScript built-in constructor (`js/Error`, `js/Array`, etc.,
    /// under the same unmodified host-global assumption documented for `RegExp`,
    /// `Math`, `Number`, `ArrayBuffer`, and TypedArrays at `Advanced`).
    fn quiet_target(&self, target: ExprId) -> bool {
        match &self.program.exprs[target.0].kind {
            ExprKind::String(_) => true,
            ExprKind::CoreFn(core) => {
                let name = core.runtime_name();
                name.starts_with(|c: char| c.is_ascii_uppercase())
                    && self.replaced_core_names.binary_search(&name).is_err()
            }
            ExprKind::JsGlobal(js_global) => matches!(
                self.program.js_globals[js_global.0].path.as_slice(),
                [name] if matches!(
                    name.as_str(),
                    "Object"
                        | "Function"
                        | "Boolean"
                        | "Symbol"
                        | "BigInt"
                        | "Number"
                        | "String"
                        | "Array"
                        | "Date"
                        | "RegExp"
                        | "Map"
                        | "Set"
                        | "WeakMap"
                        | "WeakSet"
                        | "Promise"
                        | "ArrayBuffer"
                        | "DataView"
                        | "Int8Array"
                        | "Uint8Array"
                        | "Uint8ClampedArray"
                        | "Int16Array"
                        | "Uint16Array"
                        | "Int32Array"
                        | "Uint32Array"
                        | "Float32Array"
                        | "Float64Array"
                        | "Error"
                        | "EvalError"
                        | "RangeError"
                        | "ReferenceError"
                        | "SyntaxError"
                        | "TypeError"
                        | "URIError"
                        | "AggregateError"
                )
            ),
            _ => false,
        }
    }

    /// The method id and receiver slot of a call that can read the
    /// implementation from its receiver (see the module docs).
    fn devirtualize(&self, call: ExprId) -> Option<(usize, String)> {
        let program = self.program;
        let ExprKind::Call { callee, args } = &program.exprs[call.0].kind else {
            return None;
        };
        let ExprKind::Global(global) = program.exprs[callee.0].kind else {
            return None;
        };
        let method_id = self.method_of[global.0]?;
        let facts = self.inference.facts();
        let Definition::Protocol(protocol) = facts.definition(global) else {
            return None;
        };
        let ExprKind::DefProtocol {
            global: protocol_global,
            methods,
            via_metadata: false,
        } = &program.exprs[protocol.0].kind
        else {
            return None;
        };
        let method = methods.iter().find(|method| method.global == global)?;
        if *protocol_global == global
            || method.variadic.is_some()
            || !method.arities.contains(&args.len())
        {
            return None;
        }
        let receiver = self.inference.value(*args.first()?);
        let Known::Instance(program_type) = receiver.known else {
            return None;
        };
        if receiver.ty.is_never() || !Type::RECORD.union(Type::OBJECT).contains(receiver.ty) {
            return None;
        }
        let (definition, _) = facts.program_type(program_type)?;
        let ExprKind::DefType {
            methods: implementations,
            ..
        } = &program.exprs[definition.0].kind
        else {
            return None;
        };
        let implemented = implementations.iter().any(|(dispatch, implementation)| {
            matches!(dispatch, MethodDispatch::Protocol(key) if *key == method.key)
                && implementation.rest.is_none()
                && implementation.params.len() == args.len()
        });
        let ordered = matches!(
            (facts.top_position(protocol), facts.top_position(definition)),
            (Some(protocol), Some(definition)) if protocol < definition
        );
        (implemented && ordered).then(|| (method_id, protocol_slot(&method.key, args.len())))
    }
}

impl TypeAnalysis {
    /// The slot a devirtualized call reads from its receiver.
    #[doc(hidden)]
    pub fn direct_calls(&self) -> &HashMap<ExprId, String> {
        &self.direct
    }

    /// Whether reachable code names `getBasis`, the static method of
    /// `deftype` and `defrecord` types. Only then can it be called, as Closure
    /// assumes when it removes properties nothing reads.
    #[doc(hidden)]
    pub fn names_basis(&self) -> bool {
        self.basis
    }

    /// The first reachable expression that names `EMPTY`, a static of the
    /// runtime's types ([`crate::runtime_slice::TYPE_STATICS`]), which only
    /// then can read one.
    #[doc(hidden)]
    pub fn names_type_static(&self) -> Option<ExprId> {
        self.statics
    }

    /// The flag units ([`crate::runtime_slice::member_unit`]) of the upstream
    /// members and the statics other than `EMPTY` that reachable code names,
    /// each with the first expression naming it: the effects defining a
    /// member wait for its flag (light-cljs-1077).
    #[doc(hidden)]
    pub fn named_member_units(&self) -> &[(&'static str, ExprId)] {
        &self.member_units
    }

    /// The units an `Advanced` slice of a program with records roots so that
    /// the runtime installs the record methods whose slots reachable code
    /// names ([`crate::runtime_slice::RECORD_METHODS`]), each with the first
    /// expression naming one of its slots.
    #[doc(hidden)]
    pub fn named_record_methods(&self) -> &[(&'static str, ExprId)] {
        &self.record_methods
    }

    /// The units an `Advanced` slice roots because reachable code names a core
    /// protocol declaration, each with the first expression naming it. A host
    /// value the program builds can declare core protocols by a protocol mask
    /// (`cljs$lang$protocol_mask$partition0$`), which then needs the protocol
    /// hooks that `installMethods`' effects install and every unit of
    /// [`crate::runtime_slice::PROTOCOL_ROOTS`], and by the marker of one of
    /// those protocols, which naming it or one of its method slots
    /// (`cljs$core$ISeqable$`) roots. A name computed at run time does not
    /// count, as for protocol slots.
    #[doc(hidden)]
    pub fn named_protocol_declarations(&self) -> &[(&'static str, ExprId)] {
        &self.declarations
    }

    /// The units an `Advanced` slice of a program that keeps light.lazy's
    /// `Loadable` roots because reachable code names what the runtime gives
    /// the type or its instances as a deftype's
    /// ([`crate::runtime_slice::LOADABLE_MEMBERS`]): its IDeref marker or a
    /// slot, a protocol mask, `cljs$lang$type` or `cljs$lang$ctorStr`. Each
    /// comes with the first expression naming it. The effects adding these
    /// otherwise wait for operations observing them, which a direct read such
    /// as `(.cljs$core$IDeref$_deref$arity$1 l l)` does not keep.
    #[doc(hidden)]
    pub fn named_loadable_members(&self) -> &[(&'static str, ExprId)] {
        &self.loadable_members
    }

    /// The first reachable expression that needs multimethods to keep their
    /// tables in their atoms (see [`post_walk_scan`]).
    #[doc(hidden)]
    pub fn needs_multi_tables(&self) -> Option<ExprId> {
        self.tables
    }

    /// Whether reachable code builds multimethods whose tables are arrays
    /// (see [`post_walk_scan`]): then only multimethods implement `IMultiFn`,
    /// so that `-add-method` calls `addMethodDirect`.
    #[doc(hidden)]
    pub fn lean_multimethods(&self) -> bool {
        self.lean_multi
    }

    /// Whether reachable code keeps full `filter` (so 2-arity `(filter p c)`
    /// should call `filter` directly rather than emitting a separate `filterSeq`).
    #[doc(hidden)]
    pub fn keeps_full_filter(&self) -> bool {
        self.keeps_full_filter
    }

    /// Whether reachable code keeps full `remove` (so 2-arity `(remove p c)`
    /// should call `remove` directly rather than emitting a separate `removeSeq`).
    #[doc(hidden)]
    pub fn keeps_full_remove(&self) -> bool {
        self.keeps_full_remove
    }

    /// Rewrite `program` as the analysis decided (see the module docs) and
    /// update `retained`, the globals emission declares.
    #[doc(hidden)]
    pub fn apply(
        &self,
        program: &mut Program,
        retained: &mut [bool],
        candidates: &[bool],
    ) -> Rewrite {
        let mut rewrite = Rewrite {
            devirtualized_calls: self.direct.len(),
            ..Rewrite::default()
        };
        // Preparation retains every global its walk saw, including those that
        // only dropped method bodies read; start over from what is reachable.
        let mut keep = vec![false; program.globals.len()];
        for (global, read) in self.read.iter().enumerate() {
            keep[global] |= *read;
        }
        for index in 0..program.exprs.len() {
            let id = ExprId(index);
            if candidates.get(index).copied().unwrap_or(false) && !self.live[index] {
                // A definition only dropped methods read.
                if !matches!(program.exprs[index].kind, ExprKind::Nil) {
                    program.exprs[index].kind = ExprKind::Nil;
                    rewrite.removed_definitions += 1;
                }
                continue;
            }
            if !self.live[index] {
                continue;
            }
            let discard = self.discarded[index];
            match &mut program.exprs[index].kind {
                ExprKind::Def { global, .. } => keep[global.0] = true,
                ExprKind::DefType {
                    record,
                    global,
                    layout,
                    methods,
                } => {
                    let crate::analyzer::TypeLayout {
                        constructor,
                        body,
                        masks,
                        map_constructor,
                        ..
                    } = layout.as_mut();
                    if constructor.is_some() && !self.instantiated[global.0] {
                        rewrite.uninstantiated_types += 1;
                        rewrite.dropped_methods += methods.len();
                        if !self.read[global.0] && discard && body.is_none() && masks.is_none() {
                            program.exprs[index].kind = ExprKind::Nil;
                            continue;
                        }
                        // Only `instance?` and `extend-type` read it: a bare
                        // constructor without methods or factories.
                        *record = false;
                        *constructor = None;
                        *map_constructor = None;
                        methods.clear();
                    } else {
                        rewrite.dropped_methods += retain(methods, &self.kept[&id]);
                        // `map->T` builds through `recordFromMap`, which keeps
                        // the generic core: define it only when something reads it.
                        if map_constructor.is_some_and(|factory| !self.read[factory.0]) {
                            *map_constructor = None;
                        }
                    }
                    // A factory stays where something reads it, as `read`
                    // keeps it, and emission defines only the kept ones
                    // (light-cljs-264).
                    keep[global.0] = true;
                }
                ExprKind::Reify { methods, .. } => {
                    rewrite.dropped_methods += retain(methods, &self.kept[&id]);
                }
                ExprKind::ExtendType { methods, .. } => {
                    rewrite.dropped_methods += retain(methods, &self.kept[&id]);
                    if methods.is_empty() && discard && self.quiet[index] {
                        program.exprs[index].kind = ExprKind::Nil;
                    }
                }
                ExprKind::DefProtocol {
                    global, methods, ..
                } => {
                    let protocol = *global;
                    methods.retain(|method| self.dispatched[method.global.0]);
                    for method in methods.iter() {
                        keep[method.global.0] = true;
                    }
                    let unread = !self.read[protocol.0];
                    if unread && methods.is_empty() && discard {
                        program.exprs[index].kind = ExprKind::Nil;
                    }
                }
                _ => (),
            }
        }
        for (global, keep) in keep.iter().enumerate() {
            retained[global] = *keep;
        }
        if self.names {
            name_multimethods(program, &self.live);
        }
        if self.tables.is_none() {
            unbind_multimethod_tables(program, &self.live);
        }
        rewrite
    }
}

/// Whether the UTF-16 slice `units` contains the pure-ASCII byte sequence
/// `needle`. Because `String::from_utf16_lossy` maps `0x00..0x7F` 1-to-1 to
/// ASCII bytes and maps surrogates / non-ASCII code points to multi-byte UTF-8
/// sequences with all bytes >= 0x80, this matches `String::from_utf16_lossy(units)`
/// containing `needle` exactly without allocating.
#[inline]
fn contains_utf16_ascii(units: &[u16], needle: &[u8]) -> bool {
    let n = needle.len();
    if n == 0 {
        return true;
    }
    if units.len() < n {
        return false;
    }
    let first = u16::from(needle[0]);
    let rest = &needle[1..];
    let limit = units.len() - n;
    let mut i = 0;
    while i <= limit {
        if units[i] == first
            && units[i + 1..i + n]
                .iter()
                .zip(rest)
                .all(|(&u, &b)| u == u16::from(b))
        {
            return true;
        }
        i += 1;
    }
    false
}

/// Visits each text in which an expression may name a host property or slot,
/// skipping string literals whose UTF-16 units contain no ASCII `$`, avoiding
/// `String::from_utf16_lossy` allocations for unrelated literals when callers
/// only match `$`-delimited slots.
fn texts_with_dollar(program: &Program, kind: &ExprKind, mut text: impl FnMut(&str)) {
    match kind {
        ExprKind::Property { property: name, .. }
        | ExprKind::MethodCall { method: name, .. }
        | ExprKind::QualifiedMethod {
            method: Some(name), ..
        } => {
            if name.as_bytes().contains(&b'$') {
                text(name);
            }
        }
        ExprKind::JsGlobal(global) => {
            for name in &program.js_globals[global.0].path {
                if name.as_bytes().contains(&b'$') {
                    text(name);
                }
            }
        }
        ExprKind::JsTemplate { segments, .. } => {
            for segment in segments {
                if segment.as_bytes().contains(&b'$') {
                    text(segment);
                }
            }
        }
        ExprKind::String(string) => {
            let units = &program.strings[string.0];
            if units.contains(&u16::from(b'$')) {
                text(&String::from_utf16_lossy(units));
            }
        }
        _ => (),
    }
}

/// Raw JavaScript with the escapes of its strings and identifiers decoded
/// (`'\x45MPTY'` and `EMPTY` name `EMPTY`; light-cljs-247), so that a
/// name written with them is seen. A control escape (`\n`) separates names;
/// a line continuation (a backslash and LF, CR, CRLF, U+2028 or U+2029)
/// contributes nothing (light-cljs-390); any other escaped character stands
/// for itself. Text outside a string, such as a comment, is decoded too, so
/// [`post_walk_scan`] scans the text as written as well, and decoding can
/// only find more names, which keeps more.
fn unescaped(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains('\\') {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let hex = |chars: &mut std::iter::Peekable<std::str::Chars<'_>>, digits: usize| {
            let mut value = 0u32;
            for _ in 0..digits {
                value = value * 16 + chars.peek()?.to_digit(16)?;
                chars.next();
            }
            char::from_u32(value)
        };
        let decoded = match chars.next() {
            Some('\r') => {
                chars.next_if_eq(&'\n');
                continue;
            }
            Some('\n' | '\u{2028}' | '\u{2029}') => continue,
            Some('x') => hex(&mut chars, 2),
            Some('u') if chars.peek() == Some(&'{') => {
                chars.next();
                let mut value = 0u32;
                while let Some(digit) = chars.peek().and_then(|c| c.to_digit(16)) {
                    value = value.saturating_mul(16).saturating_add(digit);
                    chars.next();
                }
                if chars.peek() == Some(&'}') {
                    chars.next();
                }
                char::from_u32(value)
            }
            Some('u') => hex(&mut chars, 4),
            Some('n' | 'r' | 't' | 'b' | 'f' | 'v' | '0') | None => None,
            Some(other) => Some(other),
        };
        out.push(decoded.unwrap_or(' '));
    }
    std::borrow::Cow::Owned(out)
}

struct PostWalkResult {
    basis: bool,
    statics: Option<ExprId>,
    member_units: Vec<(&'static str, ExprId)>,
    record_methods: Vec<(&'static str, ExprId)>,
    declarations: Vec<(&'static str, ExprId)>,
    loadable_members: Vec<(&'static str, ExprId)>,
    tables: Option<ExprId>,
    lean_multi: bool,
    names: bool,
    keeps_full_filter: bool,
    keeps_full_remove: bool,
}

struct PostWalkChunk {
    basis: bool,
    statics: Option<ExprId>,
    member_units: Vec<(&'static str, ExprId)>,
    record_methods: Vec<Option<ExprId>>,
    declarations: Vec<Option<ExprId>>,
    loadable_members: Vec<Option<ExprId>>,
    blocks_multi_names: bool,
    multi_direct_site: Option<ExprId>,
    multi_core_candidates: Vec<(ExprId, CoreFnId)>,
    allowed_exprs: Vec<ExprId>,
    total_filter: usize,
    direct2_filter: usize,
    total_remove: usize,
    direct2_remove: usize,
    has_filter_caller: bool,
}

fn record_method_slots() -> &'static [(String, usize)] {
    static SLOTS: LazyLock<Vec<(String, usize)>> = LazyLock::new(|| {
        crate::runtime_slice::RECORD_METHODS
            .iter()
            .enumerate()
            .flat_map(|(method, (key, arities, _))| {
                arities
                    .iter()
                    .map(move |&arity| (protocol_slot_stem(key, arity), method))
            })
            .collect()
    });
    &SLOTS
}

fn protocol_root_markers() -> &'static [String] {
    static MARKERS: LazyLock<Vec<String>> = LazyLock::new(|| {
        crate::runtime_slice::PROTOCOL_ROOTS
            .iter()
            .map(|root| protocol_slot_stem(root, 0))
            .collect()
    });
    &MARKERS
}

fn max_exact_property_len() -> usize {
    static MAX_LEN: LazyLock<usize> = LazyLock::new(|| {
        ["getBasis", "EMPTY", "__hash", "_hash", "name"]
            .into_iter()
            .chain(crate::runtime_slice::UPSTREAM_MEMBERS.iter().copied())
            .chain(crate::runtime_slice::TYPE_STATICS.iter().copied())
            .chain(crate::runtime_slice::MULTI_TABLES.iter().copied())
            .map(str::len)
            .max()
            .unwrap_or(0)
    });
    *MAX_LEN
}

/// By `CoreFnId::table_row()`, whether the operation either takes a chosen
/// cached hash (`chosen_hash`) or requires a unit that `MultiFn.tables` waits
/// for (`keeps_tables`). Depends only on the static runtime manifest.
#[doc(hidden)]
pub fn multi_table_core_ops() -> &'static [bool] {
    static OPS: LazyLock<Vec<bool>> = LazyLock::new(|| {
        let manifest = crate::runtime_manifest::RuntimeManifest::embedded();
        let conditions = manifest
            .unit_named("MultiFn.tables")
            .map_or(&[][..], |unit| manifest.conditions(unit));
        let mut table = vec![false; CoreFnId::ALL.len()];
        for op in CoreFnId::ALL {
            let chosen_hash = matches!(op, CoreFnId::PersistentVector | CoreFnId::SubvecType)
                || op.operation().runtime_units(manifest).iter().any(|&unit| {
                    let requires = &manifest.unit(unit).requires;
                    requires.contains(&"constructorSlots") || requires.contains(&"metaFields")
                });
            let keeps_tables = op.operation().runtime_units(manifest).iter().any(|&unit| {
                conditions.contains(&unit)
                    || manifest.unit(unit).requires.iter().any(|binding| {
                        manifest
                            .unit_of(binding)
                            .is_some_and(|required| conditions.contains(&required))
                    })
            });
            table[op.table_row()] = chosen_hash || keeps_tables;
        }
        table
    });
    &OPS
}

/// Fused post-walk scan replacing the seven separate full-arena passes
/// (`basis`, `named_members`, `named_record_methods`,
/// `named_protocol_declarations`, `named_loadable_members`, `multi_tables`,
/// `lean_multi`, and `multi_names`). Chunks are merged in ascending chunk order
/// so every earliest `ExprId` and first-appearance order matches serial `j=1`
/// identically.
fn post_walk_scan(
    program: &Program,
    live: &[bool],
    facts: &ProgramFacts,
    has_records: bool,
    has_loadable: bool,
    has_multifn: bool,
    slots: Slots,
) -> PostWalkResult {
    const PARALLEL_POST_WALK_THRESHOLD: usize = 4_096;
    const MASK: &str = "cljs$lang$protocol_mask$partition";

    let exprs = &program.exprs;
    let record_methods_table = crate::runtime_slice::RECORD_METHODS;
    let protocol_roots_table = crate::runtime_slice::PROTOCOL_ROOTS;
    let loadable_members_table = crate::runtime_slice::LOADABLE_MEMBERS;
    let record_slots = if has_records {
        record_method_slots()
    } else {
        &[]
    };
    let markers = protocol_root_markers();
    let max_prop_len = max_exact_property_len();
    let multi_core_ops = if has_multifn {
        multi_table_core_ops()
    } else {
        &[]
    };

    let scan_range = |range: std::ops::Range<usize>| -> PostWalkChunk {
        let mut chunk = PostWalkChunk {
            basis: false,
            statics: None,
            member_units: Vec::new(),
            record_methods: if has_records {
                vec![None; record_methods_table.len()]
            } else {
                Vec::new()
            },
            declarations: vec![None; protocol_roots_table.len() + 1],
            loadable_members: if has_loadable {
                vec![None; loadable_members_table.len()]
            } else {
                Vec::new()
            },
            blocks_multi_names: false,
            multi_direct_site: None,
            multi_core_candidates: Vec::new(),
            allowed_exprs: Vec::new(),
            total_filter: 0,
            direct2_filter: 0,
            total_remove: 0,
            direct2_remove: 0,
            has_filter_caller: false,
        };

        let core = |id: ExprId, op: CoreFnId| {
            matches!(exprs[id.0].kind, ExprKind::CoreFn(found) if found == op)
                && !facts.replaced(op)
        };
        let fresh_atom = |id: ExprId, empty_map: bool| match &exprs[id.0].kind {
            ExprKind::Call { callee, args } if core(*callee, CoreFnId::Atom) && args.len() == 1 => {
                match &exprs[args[0].0].kind {
                    ExprKind::Map(items) | ExprKind::LiteralMap(items) => {
                        empty_map && items.is_empty()
                    }
                    ExprKind::Nil => !empty_map,
                    _ => false,
                }
            }
            _ => false,
        };
        let hierarchy = |id: ExprId| match &exprs[id.0].kind {
            ExprKind::Call { callee, args }
                if args.is_empty() && core(*callee, CoreFnId::GetGlobalHierarchy) =>
            {
                Some(*callee)
            }
            _ => None,
        };
        let own_methods = |methods: &[(MethodDispatch, crate::analyzer::FnMethod)]| {
            methods.iter().any(|(dispatch, _)| {
                matches!(dispatch, MethodDispatch::Builtin(key)
                    if ["IEquiv/", "IHash/", "IMultiFn/"]
                        .iter()
                        .any(|protocol| key.starts_with(protocol)))
            })
        };

        let check_prop = |chunk: &mut PostWalkChunk, name: &str, site: ExprId| {
            if name == "getBasis" {
                chunk.basis = true;
            }
            if name == "EMPTY" {
                chunk.statics.get_or_insert(site);
            } else if let Some(unit) = crate::runtime_slice::member_unit(name)
                && !chunk.member_units.iter().any(|(named, _)| *named == unit)
            {
                chunk.member_units.push((unit, site));
            }
            if name == "name" {
                chunk.blocks_multi_names = true;
            }
            if has_multifn
                && chunk.multi_direct_site.is_none()
                && (name == "__hash"
                    || name == "_hash"
                    || crate::runtime_slice::MULTI_TABLES.contains(&name))
            {
                chunk.multi_direct_site = Some(site);
            }
        };

        let check_cljs_text = |chunk: &mut PostWalkChunk, text: &str, site: ExprId| {
            if !text.contains("cljs$") {
                return;
            }
            let is_mask = text.contains(MASK);
            if has_records && text.contains("$arity$") {
                for (slot, method) in record_slots {
                    if chunk.record_methods[*method].is_none() && text.contains(slot.as_str()) {
                        chunk.record_methods[*method] = Some(site);
                    }
                }
            }
            for (unit, first) in chunk.declarations.iter_mut().enumerate() {
                if first.is_none()
                    && (is_mask
                        || markers
                            .get(unit)
                            .is_some_and(|marker| text.contains(marker.as_str())))
                {
                    *first = Some(site);
                }
            }
            if has_loadable {
                for ((names, _), first) in loadable_members_table
                    .iter()
                    .zip(&mut chunk.loadable_members)
                {
                    if first.is_none() && names.iter().any(|name| text.contains(name)) {
                        *first = Some(site);
                    }
                }
            }
            if has_multifn
                && chunk.multi_direct_site.is_none()
                && (is_mask
                    || text.contains("cljs$core$IMultiFn$")
                    || text.contains("cljs$core$IEquiv$")
                    || text.contains("cljs$core$IHash$"))
            {
                chunk.multi_direct_site = Some(site);
            }
        };

        let is_word_sep = |c: char| !(c.is_alphanumeric() || c == '_' || c == '$');

        for index in range {
            // `InstanceOf` marks its `CoreFn` class allowed even if the
            // `InstanceOf` expression itself was not visited as live.
            if has_multifn
                && let ExprKind::InstanceOf { class, .. } = exprs[index].kind
                && matches!(exprs[class.0].kind, ExprKind::CoreFn(_))
            {
                chunk.allowed_exprs.push(class);
            }
            if !live[index] {
                continue;
            }
            let site = ExprId(index);
            match &exprs[index].kind {
                ExprKind::CoreFn(op) => {
                    match op {
                        CoreFnId::Filter => chunk.total_filter += 1,
                        CoreFnId::Remove => chunk.total_remove += 1,
                        CoreFnId::Flatten | CoreFnId::RandomSample => {
                            chunk.has_filter_caller = true;
                        }
                        _ => (),
                    }
                    if matches!(
                        op,
                        CoreFnId::Name
                            | CoreFnId::Namespace
                            | CoreFnId::NameProtocol
                            | CoreFnId::NamespaceProtocol
                    ) {
                        chunk.blocks_multi_names = true;
                    }
                    if has_multifn {
                        match op {
                            CoreFnId::Derive | CoreFnId::Underive => {
                                chunk.multi_direct_site.get_or_insert(site);
                            }
                            CoreFnId::MultiFn
                            | CoreFnId::AddMethod
                            | CoreFnId::GetGlobalHierarchy => {
                                chunk.multi_core_candidates.push((site, *op));
                            }
                            other if multi_core_ops[other.table_row()] => {
                                chunk.multi_core_candidates.push((site, *other));
                            }
                            _ => (),
                        }
                    }
                }
                ExprKind::Call { callee, args } if args.len() == 2 => match exprs[callee.0].kind {
                    ExprKind::CoreFn(CoreFnId::Filter) if live[callee.0] => {
                        chunk.direct2_filter += 1;
                    }
                    ExprKind::CoreFn(CoreFnId::Remove) if live[callee.0] => {
                        chunk.direct2_remove += 1;
                    }
                    _ => (),
                },
                ExprKind::Construct { callee, args } => {
                    if has_multifn
                        && core(*callee, CoreFnId::MultiFn)
                        && args.len() == 8
                        && let Some(h) = hierarchy(args[3])
                        && args[4..7].iter().all(|arg| fresh_atom(*arg, true))
                        && fresh_atom(args[7], false)
                    {
                        chunk.allowed_exprs.push(*callee);
                        chunk.allowed_exprs.push(h);
                    }
                }
                ExprKind::ExtendType {
                    target, methods, ..
                } => {
                    if has_multifn
                        && chunk.multi_direct_site.is_none()
                        && ((matches!(exprs[target.0].kind, ExprKind::CoreFn(_)) && live[target.0])
                            || own_methods(methods))
                    {
                        chunk.multi_direct_site = Some(site);
                    }
                }
                ExprKind::DefType { methods, .. } | ExprKind::Reify { methods, .. } => {
                    if has_multifn && chunk.multi_direct_site.is_none() && own_methods(methods) {
                        chunk.multi_direct_site = Some(site);
                    }
                }
                ExprKind::Property { property: name, .. }
                | ExprKind::MethodCall { method: name, .. }
                | ExprKind::QualifiedMethod {
                    method: Some(name), ..
                } => {
                    check_prop(&mut chunk, name, site);
                    check_cljs_text(&mut chunk, name, site);
                }
                ExprKind::JsGlobal(global) => {
                    for name in &program.js_globals[global.0].path {
                        check_prop(&mut chunk, name, site);
                        check_cljs_text(&mut chunk, name, site);
                    }
                }
                ExprKind::JsTemplate { segments, .. } => {
                    for segment in segments {
                        check_cljs_text(&mut chunk, segment, site);
                        for word in segment.split(is_word_sep) {
                            check_prop(&mut chunk, word, site);
                        }
                        if let std::borrow::Cow::Owned(decoded) = unescaped(segment) {
                            for word in decoded.split(is_word_sep) {
                                check_prop(&mut chunk, word, site);
                            }
                        }
                    }
                }
                ExprKind::String(string) => {
                    let units = &program.strings[string.0];
                    if !units.is_empty() && units.len() <= max_prop_len {
                        if units.len() <= 32 {
                            let mut buf = [0u8; 32];
                            let mut all_ascii = true;
                            for (i, &u) in units.iter().enumerate() {
                                if u >= 128 {
                                    all_ascii = false;
                                    break;
                                }
                                buf[i] = u as u8;
                            }
                            if all_ascii && let Ok(name) = std::str::from_utf8(&buf[..units.len()])
                            {
                                check_prop(&mut chunk, name, site);
                            }
                        } else if units.iter().all(|&u| u < 128) {
                            let owned = String::from_utf16_lossy(units);
                            check_prop(&mut chunk, &owned, site);
                        }
                    }
                    if contains_utf16_ascii(units, b"cljs$") {
                        let owned = String::from_utf16_lossy(units);
                        check_cljs_text(&mut chunk, &owned, site);
                    }
                }
                _ => (),
            }
        }
        chunk
    };

    let chunks = if slots == Slots::ONE || exprs.len() < PARALLEL_POST_WALK_THRESHOLD {
        vec![scan_range(0..exprs.len())]
    } else {
        let num_chunks = slots.get().saturating_mul(4).min(exprs.len()).max(1);
        let chunk_size = exprs.len().div_ceil(num_chunks);
        let jobs: Vec<(u64, std::ops::Range<usize>)> = (0..exprs.len())
            .step_by(chunk_size)
            .map(|start| {
                let end = (start + chunk_size).min(exprs.len());
                ((end - start) as u64, start..end)
            })
            .collect();
        crate::scheduler::map(slots, jobs, scan_range)
    };

    let mut basis = false;
    let mut statics: Option<ExprId> = None;
    let mut member_units: Vec<(&'static str, ExprId)> = Vec::new();
    let mut record_first = if has_records {
        vec![None; record_methods_table.len()]
    } else {
        Vec::new()
    };
    let mut decl_first = vec![None; protocol_roots_table.len() + 1];
    let mut loadable_first = if has_loadable {
        vec![None; loadable_members_table.len()]
    } else {
        Vec::new()
    };
    let mut blocks_multi_names = false;
    let mut multi_direct_site: Option<ExprId> = None;
    let mut allowed: HashSet<ExprId> = HashSet::new();
    let mut multi_core_candidates: Vec<(ExprId, CoreFnId)> = Vec::new();
    let mut total_filter = 0usize;
    let mut direct2_filter = 0usize;
    let mut total_remove = 0usize;
    let mut direct2_remove = 0usize;
    let mut has_filter_caller = false;

    for chunk in chunks {
        basis |= chunk.basis;
        total_filter += chunk.total_filter;
        direct2_filter += chunk.direct2_filter;
        total_remove += chunk.total_remove;
        direct2_remove += chunk.direct2_remove;
        has_filter_caller |= chunk.has_filter_caller;
        if statics.is_none() {
            statics = chunk.statics;
        }
        for (unit, site) in chunk.member_units {
            if !member_units.iter().any(|(named, _)| *named == unit) {
                member_units.push((unit, site));
            }
        }
        for (dst, src) in record_first.iter_mut().zip(chunk.record_methods) {
            if dst.is_none() {
                *dst = src;
            }
        }
        for (dst, src) in decl_first.iter_mut().zip(chunk.declarations) {
            if dst.is_none() {
                *dst = src;
            }
        }
        for (dst, src) in loadable_first.iter_mut().zip(chunk.loadable_members) {
            if dst.is_none() {
                *dst = src;
            }
        }
        blocks_multi_names |= chunk.blocks_multi_names;
        if multi_direct_site.is_none() {
            multi_direct_site = chunk.multi_direct_site;
        }
        if has_multifn {
            allowed.extend(chunk.allowed_exprs);
            multi_core_candidates.extend(chunk.multi_core_candidates);
        }
    }

    let record_methods = if has_records {
        record_methods_table
            .iter()
            .zip(record_first)
            .filter_map(|((_, _, unit), site)| Some((*unit, site?)))
            .collect()
    } else {
        Vec::new()
    };
    let declarations = protocol_roots_table
        .iter()
        .copied()
        .chain(["installMethods"])
        .zip(decl_first)
        .filter_map(|(unit, site)| Some((unit, site?)))
        .collect();
    let loadable_members = if has_loadable {
        loadable_members_table
            .iter()
            .zip(loadable_first)
            .filter_map(|((_, unit), site)| Some((*unit, site?)))
            .collect()
    } else {
        Vec::new()
    };

    let tables = if !has_multifn {
        None
    } else {
        let mut added = 0usize;
        let mut top_level = vec![program.root];
        while let Some(id) = top_level.pop() {
            match &exprs[id.0].kind {
                ExprKind::Do(items) => top_level.extend(items),
                ExprKind::Call { callee, .. }
                    if live[id.0]
                        && matches!(
                            exprs[callee.0].kind,
                            ExprKind::CoreFn(CoreFnId::AddMethod)
                        )
                        && !facts.replaced(CoreFnId::AddMethod) =>
                {
                    allowed.insert(*callee);
                    added += 1;
                }
                _ => {}
            }
        }
        let mut site = multi_direct_site;
        let limit = site.map_or(usize::MAX, |s| s.0);
        for (candidate, op) in multi_core_candidates {
            if candidate.0 >= limit {
                break;
            }
            let triggers = match op {
                CoreFnId::AddMethod => !allowed.contains(&candidate) || added > 8,
                _ => !allowed.contains(&candidate),
            };
            if triggers {
                site = Some(candidate);
                break;
            }
        }
        site.or_else(|| (!facts.core_protocols_intact()).then_some(program.root))
    };

    let lean_multi = has_multifn && tables.is_none();
    let names = tables.is_none() && !blocks_multi_names;
    let keeps_full_remove = facts.replaced(CoreFnId::Remove) || total_remove > direct2_remove;
    let keeps_full_filter = facts.replaced(CoreFnId::Filter)
        || keeps_full_remove
        || has_filter_caller
        || total_filter > direct2_filter;
    PostWalkResult {
        basis,
        statics,
        member_units,
        record_methods,
        declarations,
        loadable_members,
        tables,
        lean_multi,
        names,
        keeps_full_filter,
        keeps_full_remove,
    }
}

/// Give each multimethod that `live` code builds the text of its symbol as
/// its name (see [`post_walk_scan`]).
fn name_multimethods(program: &mut Program, live: &[bool]) {
    let names: Vec<ExprId> = program
        .exprs
        .iter()
        .zip(live)
        .filter_map(|(expr, live)| match &expr.kind {
            ExprKind::Construct { callee, args }
                if *live
                    && matches!(
                        program.exprs[callee.0].kind,
                        ExprKind::CoreFn(CoreFnId::MultiFn)
                    ) =>
            {
                args.first().copied()
            }
            _ => None,
        })
        .collect();
    for name in names {
        let ExprKind::Symbol(symbol) = program.exprs[name.0].kind else {
            continue;
        };
        let symbol = program.named_literals[symbol.0].clone();
        let mut text = Vec::new();
        if let Some(namespace) = symbol.namespace {
            text.extend_from_slice(&program.strings[namespace.0]);
            text.push(u16::from(b'/'));
        }
        text.extend_from_slice(&program.strings[symbol.name.0]);
        program.exprs[name.0].kind = ExprKind::String(StringId(program.strings.len()));
        program.strings.push(text);
    }
}

/// Give each multimethod that `live` code builds `nil` as its hierarchy and
/// its tables where they are arrays (see [`post_walk_scan`]), which no code
/// then reads: `defmulti` builds it with fresh atoms and the global
/// hierarchy, which no code can give ancestors, so that the runtime's steps
/// on the arrays (`isaPlain`) read none.
fn unbind_multimethod_tables(program: &mut Program, live: &[bool]) {
    let unread: Vec<ExprId> = program
        .exprs
        .iter()
        .zip(live)
        .filter_map(|(expr, live)| match &expr.kind {
            ExprKind::Construct { callee, args }
                if *live
                    && args.len() == 8
                    && matches!(
                        program.exprs[callee.0].kind,
                        ExprKind::CoreFn(CoreFnId::MultiFn)
                    ) =>
            {
                Some(args[3..].to_vec())
            }
            _ => None,
        })
        .flatten()
        .collect();
    for arg in unread {
        program.exprs[arg.0].kind = ExprKind::Nil;
    }
}

/// Keep the method entries `kept` marks; how many were dropped.
fn retain<T>(methods: &mut Vec<T>, kept: &[bool]) -> usize {
    let before = methods.len();
    let mut index = 0;
    methods.retain(|_| {
        index += 1;
        kept[index - 1]
    });
    before - methods.len()
}

/// The suffix of every protocol slot, marker and mask name, `$` and the
/// build's key (docs/value-layout.md, section 1). Emission and the runtime
/// text write this placeholder, which the output writer replaces
/// ([`crate::runtime_key`]); the compile-time runtime keeps it as its key.
pub(crate) const RUNTIME_KEY: &str = crate::runtime_key::KEY_PLACEHOLDER;

/// The property holding a protocol method's implementation of `arity`
/// (receiver included) on an instance: `protocolSlot` in `src/js_runtime.js`,
/// whose munging is [`crate::analyzer::munge_js_member`]. It ends in
/// [`RUNTIME_KEY`], except the functions' invoke convention
/// (`cljs$core$IFn$_invoke$arity$N`), which is not keyed.
pub(crate) fn protocol_slot(key: &str, arity: usize) -> String {
    let stem = protocol_slot_stem(key, arity);
    if arity != 0 && stem.starts_with("cljs$core$IFn$_invoke$arity$") {
        stem
    } else {
        stem + RUNTIME_KEY
    }
}

/// [`protocol_slot`] without the key: what a text that names the slot holds
/// whether it spells the key or not, as the analyses scan for it.
pub(crate) fn protocol_slot_stem(key: &str, arity: usize) -> String {
    let munge = crate::analyzer::munge_js_member;
    let slash = key.find('/');
    let qualified = match slash {
        Some(slash) if arity > 0 => key[slash + 1..].contains('/'),
        Some(_) => true,
        None => false,
    };
    let (namespace, remainder) = match slash {
        Some(slash) if qualified => (&key[..slash], &key[slash + 1..]),
        _ => ("cljs.core", key),
    };
    let separator = if remainder.starts_with("//") {
        Some(1)
    } else {
        remainder.find('/')
    };
    let prefix = format!(
        "{}${}$",
        munge(namespace).replace('.', "$"),
        munge(if arity == 0 {
            remainder
        } else {
            separator.map_or(remainder, |separator| &remainder[..separator])
        })
    );
    if arity == 0 {
        return prefix;
    }
    let method = separator.map_or(remainder, |separator| &remainder[separator + 1..]);
    let method = if method == "/" {
        "_SLASH_".to_owned()
    } else {
        munge(method)
    };
    format!("{prefix}{method}$arity${arity}")
}

#[cfg(test)]
mod tests {
    use super::protocol_slot;

    #[test]
    fn protocol_slots_follow_the_runtime() {
        // Expected values are what `protocolSlot` in src/js_runtime.js returns;
        // `rta::devirtualized_calls_read_the_runtime_slot` in tests/compiler
        // checks the runtime itself.
        assert_eq!(
            protocol_slot("cljs.user/Shape/area", 1),
            "cljs$user$Shape$area$arity$1$LKEY"
        );
        assert_eq!(
            protocol_slot("my.ns/P/-m?", 3),
            "my$ns$P$_m_QMARK_$arity$3$LKEY"
        );
        assert_eq!(
            protocol_slot("my.ns/P//", 2),
            "my$ns$P$_SLASH_$arity$2$LKEY"
        );
        assert_eq!(
            protocol_slot("ISeq/-first", 1),
            "cljs$core$ISeq$_first$arity$1$LKEY"
        );
        assert_eq!(protocol_slot("my.ns/P", 0), "my$ns$P$$LKEY");
        assert_eq!(protocol_slot("ISeq", 0), "cljs$core$ISeq$$LKEY");
        // The functions' invoke convention is not keyed; the IFn marker is.
        assert_eq!(
            protocol_slot("IFn/-invoke", 2),
            "cljs$core$IFn$_invoke$arity$2"
        );
        assert_eq!(protocol_slot("IFn", 0), "cljs$core$IFn$$LKEY");
        assert_eq!(
            super::protocol_slot_stem("ISeq/-first", 1),
            "cljs$core$ISeq$_first$arity$1"
        );
    }

    #[test]
    fn contains_utf16_ascii_handles_ascii_non_ascii_and_surrogates() {
        use super::contains_utf16_ascii;
        let encode = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        assert!(contains_utf16_ascii(
            &encode("cljs$core$ISeqable$"),
            b"cljs$"
        ));
        assert!(contains_utf16_ascii(
            &encode("prefix cljs$lang$type"),
            b"cljs$"
        ));
        assert!(!contains_utf16_ascii(&encode("cljs"), b"cljs$"));
        assert!(!contains_utf16_ascii(&encode("ordinary string"), b"cljs$"));
        assert!(contains_utf16_ascii(&encode("abc"), b""));
        // Lone surrogate immediately before ASCII needle still matches exact UTF-16.
        let mut with_surrogate = vec![0xD800u16];
        with_surrogate.extend(encode("cljs$core$"));
        assert!(contains_utf16_ascii(&with_surrogate, b"cljs$"));
        assert!(!contains_utf16_ascii(&[0xD800, 0xDC00, 0x00E9], b"cljs$"));
    }

    #[test]
    fn fused_parallel_post_walk_matches_serial_rta_above_threshold() {
        use crate::inference::{Inference, ProgramFacts};
        use crate::scheduler::Slots;

        let mut source = String::from(
            "(defprotocol Shape (area [s]) (perimeter [s]))
             (defrecord Box [w h] Shape (area [_] (* w h)) (perimeter [_] (+ w h)))
             (defmulti dispatch-kind :kind)
             (defmethod dispatch-kind :a [_] 1)
             (defmethod dispatch-kind :b [_] 2)
             (def loadable-ref (light.lazy/loadable-type))
             (def early-ctor (.-cljs$lang$ctorStr loadable-ref))\n",
        );
        for i in 0..400 {
            source.push_str(&format!(
                "(defn helper-{i} [x] (+ x {i} (if (pos? x) {i} 0)))\n"
            ));
        }
        // Exercise getBasis, EMPTY, ordered UPSTREAM_MEMBERS (both via strings,
        // properties, and escaped js*), record method slot, protocol mask,
        // cross-chunk LoadableType decoration attribution, and non-ASCII literals.
        source.push_str(
            r#"
            (def late-ctor (.-cljs$lang$ctorStr loadable-ref))
            (def s1 "first")
            (def s2 "cnt")
            (def s3 "EMPTY")
            (def s4 "getBasis")
            (def s5 "cljs$core$ILookup$_lookup$arity$2")
            (def s6 "cljs$lang$protocol_mask$partition0$")
            (def s7 "café—unrelated—λ")
            (def s8 (js* "'\\x6deta'"))
            [(area (->Box 3 4)) (dispatch-kind {:kind :a}) (helper-0 1) (helper-399 2)
             loadable-ref early-ctor late-ctor s1 s2 s3 s4 s5 s6 s7 s8]
            "#,
        );
        let program = crate::analyze(&source, &crate::parse(&source).unwrap()).unwrap();
        assert!(
            program.exprs.len() >= 4_096,
            "need >= 4096 exprs to exercise parallel RTA post-walk, got {}",
            program.exprs.len()
        );
        let ctor_reads: Vec<crate::ExprId> = program
            .exprs
            .iter()
            .enumerate()
            .filter_map(|(i, expr)| match &expr.kind {
                crate::analyzer::ExprKind::Property { property: name, .. }
                    if name == "cljs$lang$ctorStr" =>
                {
                    Some(crate::ExprId(i))
                }
                _ => None,
            })
            .collect();
        assert_eq!(ctor_reads.len(), 2);
        assert!(
            ctor_reads[1].0 - ctor_reads[0].0 >= 2_000,
            "expected cljs$lang$ctorStr reads in different parallel scan chunks, got {ctor_reads:?}"
        );
        let mut top = Vec::new();
        fn flatten_ids(program: &crate::Program, id: crate::ExprId, out: &mut Vec<crate::ExprId>) {
            if let crate::analyzer::ExprKind::Do(items) = &program.exprs[id.0].kind {
                for &child in items {
                    flatten_ids(program, child, out);
                }
            } else {
                out.push(id);
            }
        }
        flatten_ids(&program, program.root, &mut top);
        let facts = ProgramFacts::new(&program, &top);
        let closed = crate::call_shapes::closed_functions(&program, &[]);
        let inference = Inference::new(&program, facts, &closed);
        let candidates = vec![false; program.exprs.len()];

        let serial = super::analyze(&program, &inference, &candidates, &[]);
        let parallel = super::analyze_with_slots(
            &program,
            &inference,
            &candidates,
            &[],
            Slots::new(8).unwrap(),
        );
        assert_eq!(parallel.names_basis(), serial.names_basis());
        assert!(parallel.names_basis());
        assert_eq!(parallel.names_type_static(), serial.names_type_static());
        assert!(parallel.names_type_static().is_some());
        assert_eq!(parallel.named_member_units(), serial.named_member_units());
        assert!(
            parallel
                .named_member_units()
                .iter()
                .any(|(u, _)| *u == "member_meta")
        );
        assert_eq!(
            parallel.named_record_methods(),
            serial.named_record_methods()
        );
        assert!(!parallel.named_record_methods().is_empty());
        assert_eq!(
            parallel.named_protocol_declarations(),
            serial.named_protocol_declarations()
        );
        assert!(!parallel.named_protocol_declarations().is_empty());
        assert_eq!(
            parallel.named_loadable_members(),
            serial.named_loadable_members()
        );
        assert!(
            parallel
                .named_loadable_members()
                .contains(&("typeNames", ctor_reads[0])),
            "expected typeNames attributed to earlier cljs$lang$ctorStr read {:?}, got {:?}",
            ctor_reads[0],
            parallel.named_loadable_members()
        );
        assert_eq!(parallel.needs_multi_tables(), serial.needs_multi_tables());
        assert_eq!(parallel.lean_multimethods(), serial.lean_multimethods());
        assert_eq!(parallel.direct_calls(), serial.direct_calls());
        assert!(!parallel.direct_calls().is_empty());
    }

    /// Every `CoreFnId` whose runtime name starts with an ASCII uppercase
    /// letter — the condition `Walker::quiet_target` uses to drop an empty
    /// `extend-type` on an unreplaced core binding — must evaluate to a
    /// function with a non-null `.prototype` in `src/js_runtime.js`.
    #[test]
    fn every_quiet_core_extend_target_is_a_runtime_constructor() {
        let mut names: Vec<&str> = crate::analyzer::CoreFnId::ALL
            .iter()
            .map(|core| core.runtime_name())
            .filter(|name| name.starts_with(|c: char| c.is_ascii_uppercase()))
            .collect();
        names.sort_unstable();
        names.dedup();
        assert!(
            names.len() > 100,
            "expected >100 uppercase core runtime names"
        );
        let list = names
            .iter()
            .map(|n| format!("{n:?}"))
            .collect::<Vec<_>>()
            .join(",");
        let js = format!(
            "const rt = (0, eval)(require('node:fs').readFileSync({:?}, 'utf8'));\n\
             const bad = [{list}].filter(k => typeof rt.core[k] !== 'function' || rt.core[k].prototype == null);\n\
             console.log(JSON.stringify(bad));",
            concat!(env!("CARGO_MANIFEST_DIR"), "/src/js_runtime.js")
        );
        let output = std::process::Command::new("node")
            .args(["-e", &js])
            .output()
            .expect("node must run");
        assert!(
            output.status.success(),
            "node failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), "[]\n");
    }
}
