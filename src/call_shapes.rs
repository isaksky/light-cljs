//! Call shapes: Phase 2 step 5 of docs/advanced-optimization.md
//! (light-cljs-212, and light-cljs-228 for local and named functions), at
//! `Advanced` only.
//!
//! Below `Advanced` every call of a program function is `(f).call(null, a)`,
//! and a function with several methods or rest arguments is an arrow IIFE that
//! builds an `arguments.length` dispatcher and its arity properties. [`analyze`]
//! finds the calls whose target is known at compile time, so emission can call
//! the method itself, and the functions whose value nothing else can see, so
//! emission can leave their dispatcher out.
//!
//! # Known functions
//!
//! A global's function is *known* when the program defines the global once,
//! with a `def` whose initializer is a `fn` (possibly in a one-form `do`),
//! and never assigns it otherwise: no second `def` (a `def` without a value,
//! such as `declare`, assigns nothing and does not count), `defonce`, `set!`,
//! `binding`, `with-redefs` or `js*` hole, no `:dynamic` metadata, no `:test`
//! metadata, and no name with a dot (a host path). Macro functions are left
//! alone. A named function with a dispatcher is known only when its `def` is a
//! top-level form and its name is read only as the callee of calls whose
//! argument count selects a method (light-cljs-228): the name is the function
//! of one evaluation, which the shared entries below are only when the `def`
//! runs once, and a method that reads the name as a value needs the
//! dispatcher.
//!
//! A known function *escapes* when its value can reach code the analysis does
//! not see: a read of the global anywhere but as the callee of a call (`apply`,
//! `var`, `exists?`, a higher-order argument), the value of its `def` being
//! used, an explicit export, or a call whose argument count selects no method
//! at compile time (a count with no fixed method below the variadic method's
//! fixed parameters, or no method at all), which must go through the
//! dispatcher to throw or fill in its arguments.
//!
//! # Shapes
//!
//! - A function with one fixed method is the method itself ([`FunctionShape::
//!   Single`]); every call of the global is the plain call `g3(a, b)`.
//! - Any other known function binds each method to its own top-level entry,
//!   `g3_0`, `g3_1`, ... (by method index), at its `def`
//!   ([`FunctionShape::Entries`]). Calls choose the method at compile time:
//!   `g3_1(a)`, or for a variadic method `g3_2(a, b, rt$fnRest([c, d], 0))`
//!   (`null` without rest arguments), exactly the values its dispatcher would
//!   pass; the array literal is the call's own, so `fnRest` makes it the rest
//!   seq's storage without a copy (light-cljs-1010), where a dispatcher's
//!   `arguments` are copied. Calls through the name of a named function are
//!   calls of the same entries. The global itself, its dispatcher and its
//!   arity properties exist
//!   only when the function escapes; without them a method that no call
//!   selects has no entry ([`CallShapes::entry_used`], light-cljs-421), as
//!   Closure drops an arity property nothing reads. The dispatcher of a top-level `def`, which
//!   runs once, calls the shared entries; one of a `def` that may run again
//!   holds the entries of its own evaluation (`rerun`), since the next
//!   evaluation rebinds them along with the global, and direct calls read the
//!   current ones as calls of the global did.
//! - Calls of a local bound to a `fn` with one fixed method, or of such a `fn`
//!   literal, which inference knows
//!   ([`crate::inference::Inference::callee`]), are plain calls too, when the
//!   callee cannot be nil: calling nil keeps `.call(null, ...)` and its
//!   `TypeError`.
//!
//! # Local functions
//!
//! A `fn` with several methods or rest arguments bound by `let` or `letfn`
//! ([`LocalFunction`], light-cljs-228) has no dispatcher when its value goes
//! only to that binding (through one-form `do`s, each with one parent), and
//! its local and its name are read only as the callee of calls whose argument
//! count selects a method (as for a global): not captured by a `reify`, whose
//! fields expose every visible local, nor by a method of a type, `reify` or
//! `extend-type`, whose `IFn` adapter may copy its captures into an object.
//! The calls name the entry of the method they select. Each method is bound
//! where its captures permit ([`Placement`]):
//!
//! - a method that reads no local from outside itself, except as the callee
//!   of a call of another hoisted method (including its own), and holds no
//!   `js*` and no expression with two parents, is hoisted to a function entry
//!   of the `Advanced` constant table, created once when the output loads
//!   ([`Entry::Hoisted`]). Its function value never escapes, so nothing can
//!   tell one closure from many;
//! - any other method is a `const` of its own next to the binding,
//!   `const l5_0 = function (l6) {...};` ([`Entry::Scoped`]), created once per
//!   evaluation of the scope, as the dispatcher was;
//! - a method that no call selects is not emitted.
//!
//! Locals bound by `loop` (which `recur` rebinds), functions whose local or
//! name escapes and functions called with a count that selects no method keep
//! the dispatcher. So do `fn` literals called in place.
//!
//! # Soundness
//!
//! A direct call passes the arguments the dispatcher would pass to the same
//! method, so the method's `arguments`, parameters and `recur` behave alike.
//! Calls read the bindings at call time, as before, so a call that runs before
//! the `def` still throws a `TypeError`, whose engine message now names the
//! output binding instead of `call` (see "Advanced-mode contract"). A plain
//! call passes `undefined` as `this` where `.call(null, ...)` passed `null`,
//! which only strict-mode raw JavaScript can tell apart (`this-as` maps both to
//! the global object), so a call of a method whose body holds `js*` outside a
//! nested `fn` keeps `.call(null, ...)` on its entry.
//!
//! A local function's calls are in the scope of its binding, which `let` and
//! `letfn` evaluate before their bodies (`letfn` initializers are `fn`
//! expressions, which call nothing), so no call of a local entry runs before
//! the entry is bound.
//!
//! # For parameter types
//!
//! [`CallShapes::closed`] says when the direct calls are every call of a
//! function: then each value its parameters receive is an argument of one of
//! [`CallShapes::calls_of`].
//!
//! Inference joins those arguments into the parameters (light-cljs-229), so it
//! needs the calls before it runs, while [`analyze`] reads inference for the
//! calls of locals. [`closed_functions`] is the part that needs no inference:
//! the same escape analysis, run before inference over the program that rapid
//! type analysis then rewrites, extended to `fn` expressions whose value only
//! a local holds or a call receives. A `fn` is *closed* when every place its
//! value goes calls it:
//!
//! - it is the function of a known global that does not escape;
//! - it is bound by `let` or `letfn` to a local that is read only as the
//!   callee of calls (a `reify` in its scope reads it, since its object holds
//!   every visible local);
//! - it is the callee of a call (`((fn [x] ...) 1)`);
//!
//! where, since light-cljs-243, a read of the global or local, or the `fn`
//! itself, may also be a function argument with a callback shape of a core
//! operation call (`(map f xs)`, `crate::core_operations::Callback`): such a
//! global still escapes for emission, which keeps its value, but the
//! operation's calls of it are known ([`ClosedFunctions::callbacks`]), as
//! long as the table describes the call, which inference checks;
//!
//! and, for a named `fn`, its name is read only as the callee of calls. The
//! `fn` expression and the one-form `do`s around it must have one parent each,
//! since an expression reached twice is evaluated twice. Every call of a
//! closed `fn` is then one of [`ClosedFunctions::call`], each running the
//! method its argument count selects, as the dispatcher would (a count that
//! selects none throws before any method runs). Rapid type analysis only
//! removes code, so the calls of a function closed before it are a superset
//! of its calls after it: joining over them stays sound, and a function that
//! only those removals close keeps `any` parameters.
//!
//! # Protocol methods
//!
//! The methods that implement a program protocol's method run only through
//! the method's dispatcher (`protocolMethod` in `src/js_runtime.js`), the
//! calls rapid type analysis devirtualizes from its calls (which read the
//! slot the dispatcher reads), and code that names one of their slots
//! (light-cljs-253). The protocol method is *closed* when every run of its
//! dispatcher is a call that [`ClosedFunctions::dispatch`] lists:
//!
//! - its global is declared once and read only as the callee of calls, and
//!   not exported (inference also requires that the program defines it once
//!   and never assigns it, `crate::inference::Definition::Protocol`);
//! - its signature is not variadic, whose dispatcher repacks the arguments;
//! - no other method's slots have the same names (`m-foo` and `m_foo` munge
//!   alike), so a call of one cannot run the other's implementation;
//! - no property, method, JavaScript global path, string or `js*` text holds
//!   one of its slots, `ns$P$m$arity$N`, anywhere in it: the slot may be
//!   read and called on any instance.
//!
//! A program with protocols that names a prototype in such a text
//! (`prototype`, `__proto__`, `setPrototypeOf`) may give a value the slots of
//! a type it is not an instance of ([`ClosedFunctions::inherits`]), which
//! inference then does not exclude by the receiver's type.
//!
//! Its *implementations* ([`ClosedFunctions::implementations`]) are the
//! methods without rest parameters of `deftype`, `defrecord`, `reify` and
//! `extend-type` (or `specify!`) that implement it, except those of an
//! `extend-type` whose value is used, which returns its last method (a
//! `specify!` that returns its target is fine). A call selects the arity the
//! dispatcher does: the method's one arity, to which it pads the arguments
//! with `undefined` or truncates them, else the call's argument count, which
//! must be one of its arities or the call throws. It may run each
//! implementation with that many parameters, the receiver included; which
//! one depends on the receiver, which inference decides. Host code that
//! calls a slot the program does not name is outside the contract, as for
//! rapid type analysis (`crate::rta`).
//!
//! # Atoms
//!
//! An atom is *closed* when the program makes every use of it itself
//! (light-cljs-252), so that inference sees every value stored in it
//! ([`ClosedFunctions::atom`]). It is made by an `(atom x)` call without
//! options, whose value (through one-form `do`s, each with one parent) goes
//! only to
//!
//! - the `let` binding of a local that no `reify` captures, or
//! - the `def` of a global that the program defines once and never assigns,
//!   without `:dynamic` metadata or a dot in its name, which is not exported
//!   and whose `def` value is discarded,
//!
//! and every read of that local or global is the first argument of a call of
//! `deref` without other arguments, of `reset!`, `reset-vals!` or
//! `compare-and-set!` with all of theirs, or of `swap!` or `swap-vals!` with
//! a function. No other code gets the atom, so none can store into it,
//! watch it or validate it, and the atom is never stored or returned; a
//! `loop` local is left out, since `recur` binds it to another value. The
//! `(atom x)` call may run more than once, and each read may see the atom of
//! any of its runs: every value one of them holds is `x` or a value that one
//! of these calls stored through such a read. A program in which a
//! property, method, JavaScript global path, string or `js*` text names a
//! prototype (`prototype`, `__proto__`, `getPrototypeOf`, `setPrototypeOf`)
//! has no closed atom: it may give the runtime's atoms, or every object, an
//! accessor for a slot the atom operations read or write (`state`,
//! `watches`, `validator`), or replace a function they call. Inference
//! checks the rest: that the program replaces none of these operations and
//! that core protocols are intact.
use std::collections::HashMap;

use crate::analyzer::{
    CoreFnId, ExprId, ExprKind, FnMethod, GlobalId, LocalId, MethodDispatch, Program,
    ProtocolMethod,
};
use crate::core_operations::Type;
use crate::inference::Inference;
use crate::program_fragment::visit_children;
use crate::scheduler::Slots;

/// Compact bitset for per-slice reachability and escape tracking without
/// per-worker `O(exprs)` byte vectors.
struct BitSet {
    words: Vec<u64>,
}

impl BitSet {
    fn new(len: usize) -> Self {
        Self {
            words: vec![0; len.div_ceil(64)],
        }
    }

    #[inline]
    fn get(&self, index: usize) -> bool {
        (self.words[index >> 6] & (1u64 << (index & 63))) != 0
    }

    /// Sets `index` and returns its previous value.
    #[inline]
    fn set(&mut self, index: usize) -> bool {
        let word = &mut self.words[index >> 6];
        let mask = 1u64 << (index & 63);
        let prev = (*word & mask) != 0;
        *word |= mask;
        prev
    }

    #[inline]
    fn union_with(&mut self, other: &Self) {
        for (dst, &src) in self.words.iter_mut().zip(&other.words) {
            *dst |= src;
        }
    }
}

/// Dense per-worker scratch cap for [`Scan::new_with_slots`] (`visited` +
/// `multi_parent` bitsets = `2 * ceil(expr_count / 64) * 8` bytes per active
/// worker). Keeps large `--jobs` values bounded on large arenas while leaving
/// typical job counts (e.g. `--jobs 8` on 200k-line programs) at full width.
const SCAN_MAX_WORKER_SCRATCH_BYTES: usize = 8 * 1024 * 1024;

fn scan_worker_slots(slots: Slots, expr_count: usize) -> Slots {
    let per_worker_bytes = 2 * expr_count.div_ceil(64) * std::mem::size_of::<u64>();
    if per_worker_bytes == 0 {
        return slots;
    }
    let max_workers = (SCAN_MAX_WORKER_SCRATCH_BYTES / per_worker_bytes).max(1);
    Slots::new(slots.get().min(max_workers)).unwrap_or(Slots::ONE)
}

/// Whether the UTF-16 slice `units` contains the pure-ASCII byte sequence
/// `needle`. Equivalent to `String::from_utf16_lossy(units).contains(needle)`
/// without allocating.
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

/// How the definition and the calls of one global are emitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunctionShape {
    /// As below `Advanced`.
    Generic,
    /// The global's sole definition binds the `fn` expression `function`,
    /// which has one fixed method; its calls are plain calls of the global.
    /// `closed` when the function does not escape.
    Single { function: ExprId, closed: bool },
    /// The global's sole definition binds each method of the `fn` expression
    /// `function` to its own entry, and the global to the dispatcher only
    /// when `dispatcher` (the function escapes). With `rerun` the definition
    /// may run more than once, so its dispatcher holds the entries of its own
    /// evaluation instead of reading their shared bindings.
    Entries {
        function: ExprId,
        dispatcher: bool,
        rerun: bool,
    },
}

impl FunctionShape {
    /// The `fn` expression of a known function.
    pub fn function(self) -> Option<ExprId> {
        match self {
            Self::Generic => None,
            Self::Single { function, .. } | Self::Entries { function, .. } => Some(function),
        }
    }
}

/// The binding of the method entry that a direct call names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// `g<global>_<method>`, bound at the definition of a global of
    /// [`FunctionShape::Entries`].
    Global { global: GlobalId, method: usize },
    /// `l<local>_<method>`, a `const` next to the `let` or `letfn` binding of
    /// the [`LocalFunction`] `local` ([`Placement::Scoped`]).
    Scoped { local: LocalId, method: usize },
    /// A function entry of the `Advanced` constant table, `k<n>`, which holds
    /// method `method` of the `fn` expression `function`
    /// ([`Placement::Hoisted`]).
    Hoisted { function: ExprId, method: usize },
}

/// Where a method of a [`LocalFunction`] is bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// To a function entry of the constant table, created once: the method
    /// captures nothing but other hoisted methods.
    Hoisted,
    /// To a `const` next to the binding, created at each evaluation of the
    /// binding's scope.
    Scoped,
    /// Nowhere: no call selects the method.
    Unused,
}

/// A function bound by `let` or `letfn` whose methods are bound to entries of
/// their own, with no dispatcher (see "Local functions" in the module
/// documentation).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalFunction {
    /// The local that the `let` or `letfn` binds.
    pub local: LocalId,
    /// The `fn` expression that it binds, possibly through one-form `do`s.
    pub function: ExprId,
    /// Where each method is bound, by method index.
    pub placements: Box<[Placement]>,
}

/// A call whose method is chosen at compile time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectCall {
    /// The `fn` expression whose method the call runs.
    pub function: ExprId,
    /// The index of that method.
    pub method: usize,
    /// The entry the call names, for a function of [`FunctionShape::Entries`]
    /// or a [`LocalFunction`]; `None` when the call names its callee as
    /// written (a global of [`FunctionShape::Single`], a local or a `fn`
    /// literal).
    pub entry: Option<Entry>,
    /// For a variadic method, its number of fixed parameters: the arguments
    /// after them become the rest sequence.
    pub rest: Option<usize>,
    /// Whether the method may read `this` in raw JavaScript, so that the call
    /// passes `null` with `.call(null, ...)` as before.
    pub receiver: bool,
}

/// The result of [`analyze`].
#[derive(Clone, Debug, Default)]
pub struct CallShapes {
    functions: Vec<FunctionShape>,
    /// By global: the function is known and its value never escapes.
    closed: Vec<bool>,
    /// By `ExprId`: the index in `direct` of the call's shape, or `u32::MAX`.
    slots: Vec<u32>,
    direct: Vec<(ExprId, DirectCall)>,
    /// By `LocalId`: the index in `local_functions` of the function the local
    /// binds, or `u32::MAX`.
    locals: Vec<u32>,
    local_functions: Vec<LocalFunction>,
    /// By global: for a function of [`FunctionShape::Entries`] without a
    /// dispatcher, the index in `selected` of its first method, else
    /// `u32::MAX`.
    entry_offsets: Vec<u32>,
    /// By method of such a function: whether a direct call selects it.
    selected: Vec<bool>,
    /// By global: the program defines it once, with a top-level `def`, and
    /// never assigns it otherwise ([`Scan::sole_definitions`]).
    once: Vec<bool>,
}

impl CallShapes {
    /// How `global` is defined and called.
    pub fn function(&self, global: GlobalId) -> FunctionShape {
        self.functions
            .get(global.0)
            .copied()
            .unwrap_or(FunctionShape::Generic)
    }

    /// Whether the program defines `global` once, with a top-level `def` of
    /// a value, which runs once, and never assigns it otherwise: no second
    /// `def`, `defonce`, `set!`, `binding`, `with-redefs` or `js*` hole, nor
    /// `:dynamic` or `:test` metadata. Code in functions reads one value of
    /// it throughout an evaluation, as no top-level form runs inside one.
    pub fn defined_once(&self, global: GlobalId) -> bool {
        self.once.get(global.0).copied().unwrap_or(false)
    }

    /// The direct shape of the call `call`, if it has one.
    pub fn call(&self, call: ExprId) -> Option<DirectCall> {
        let slot = *self.slots.get(call.0)?;
        self.direct.get(slot as usize).map(|(_, direct)| *direct)
    }

    /// How many calls are direct.
    pub fn direct_calls(&self) -> usize {
        self.direct.len()
    }

    fn insert(&mut self, call: ExprId, direct: DirectCall) {
        self.slots[call.0] = u32::try_from(self.direct.len()).expect("fewer than 2^32 calls");
        self.direct.push((call, direct));
    }

    /// Whether `global`'s function is known and does not escape, so that its
    /// direct calls ([`CallShapes::calls_of`]) are all its calls: nothing reads
    /// the global or the `fn`'s name other than as a callee, and the `fn`
    /// expression is evaluated only by the `def`.
    pub fn closed(&self, global: GlobalId) -> bool {
        self.closed.get(global.0).copied().unwrap_or(false)
    }

    /// The direct calls of the `fn` expression `function`, with the method
    /// each runs.
    pub fn calls_of(&self, function: ExprId) -> impl Iterator<Item = (ExprId, usize)> + '_ {
        self.direct
            .iter()
            .filter(move |(_, direct)| direct.function == function)
            .map(|(call, direct)| (*call, direct.method))
    }

    /// Whether the definition of `global`, of [`FunctionShape::Entries`],
    /// binds the entry of method `method`: always with a dispatcher, which
    /// reads every entry, and otherwise when a direct call selects the
    /// method (light-cljs-421). The direct calls of a function without a
    /// dispatcher are all its calls, so no code runs a method none selects.
    pub fn entry_used(&self, global: GlobalId, method: usize) -> bool {
        match self.entry_offsets.get(global.0) {
            Some(&offset) if offset != u32::MAX => self.selected[offset as usize + method],
            _ => true,
        }
    }

    /// The function that the `let` or `letfn` local `local` binds, when its
    /// methods are bound to entries without a dispatcher.
    pub fn local_function(&self, local: LocalId) -> Option<&LocalFunction> {
        let index = *self.locals.get(local.0)?;
        self.local_functions.get(index as usize)
    }

    /// The local functions whose methods are bound to entries.
    pub fn local_functions(&self) -> &[LocalFunction] {
        &self.local_functions
    }

    /// How many methods of local functions are hoisted to the constant table.
    pub fn hoisted_methods(&self) -> usize {
        self.local_functions
            .iter()
            .flat_map(|function| &function.placements)
            .filter(|placement| **placement == Placement::Hoisted)
            .count()
    }
}

/// Decide the call shapes of `program`, the prepared program emission reads,
/// whose types are `inference`. `exports` escape. Without `inference` (as
/// [`crate::inlining`] asks, before types are inferred) calls of locals and
/// `fn` literals are not direct, and no local function has entries.
pub fn analyze(
    program: &Program,
    inference: Option<&Inference>,
    exports: &[GlobalId],
) -> CallShapes {
    analyze_with_slots(program, inference, exports, Slots::ONE)
}

/// [`analyze`] on `slots` CPU work slots (`--jobs N`), parallelizing
/// [`Scan::new_with_slots`] across balanced top-level form slices via
/// [`crate::scheduler::map`].
pub fn analyze_with_slots(
    program: &Program,
    inference: Option<&Inference>,
    exports: &[GlobalId],
    slots: Slots,
) -> CallShapes {
    let scan = Scan::new_with_slots(program, exports, ScanMode::Full, slots);
    let local = match inference {
        Some(_) => LocalFunctions::new(program, &scan),
        None => LocalFunctions::default(),
    };
    // Local placement was the last reader of these scan tables. Free them
    // before allocating the per-expression call slots and receiver cache.
    drop((scan.parent, scan.order, scan.local_calls));
    let Scan {
        functions,
        closed,
        resolved,
        name_resolved,
        inferred_sites,
        top_definitions,
        ..
    } = scan;
    let count = program.exprs.len();
    let mut entry_offsets = vec![u32::MAX; functions.len()];
    let mut selected = Vec::new();
    for (global, shape) in functions.iter().enumerate() {
        if let FunctionShape::Entries {
            function,
            dispatcher: false,
            ..
        } = *shape
        {
            entry_offsets[global] = u32::try_from(selected.len()).expect("fewer than 2^32 methods");
            selected.resize(selected.len() + methods_of(program, function).len(), false);
        }
    }
    let mut shapes = CallShapes {
        functions,
        closed,
        slots: vec![u32::MAX; count],
        direct: Vec::new(),
        locals: local.locals,
        local_functions: local.functions,
        entry_offsets,
        selected,
        once: top_definitions,
    };
    let mut this = ReceiverCache {
        by_body: vec![None; count],
    };
    for (call, global, method) in resolved.into_iter().chain(name_resolved) {
        let (function, entry) = match shapes.functions[global.0] {
            FunctionShape::Generic => continue,
            FunctionShape::Single { function, .. } => (function, None),
            FunctionShape::Entries { function, .. } => {
                let offset = shapes.entry_offsets[global.0];
                if offset != u32::MAX {
                    shapes.selected[offset as usize + method] = true;
                }
                (function, Some(Entry::Global { global, method }))
            }
        };
        let direct = this.direct(program, function, method, entry);
        shapes.insert(call, direct);
    }
    for (call, index, method) in local.calls {
        let LocalFunction {
            local,
            function,
            ref placements,
        } = shapes.local_functions[index as usize];
        let entry = match placements[method] {
            Placement::Hoisted => Entry::Hoisted { function, method },
            Placement::Scoped | Placement::Unused => Entry::Scoped { local, method },
        };
        let direct = this.direct(program, function, method, Some(entry));
        shapes.insert(call, direct);
    }
    let Some(inference) = inference else {
        return shapes;
    };
    for call in inferred_sites {
        if shapes.slots[call.0] != u32::MAX {
            continue;
        }
        let Some(function) = inference.callee(program, call) else {
            continue;
        };
        // A callee that may be nil keeps `.call(null, ...)`, so that calling
        // nil throws the `TypeError` it throws below `Advanced`.
        let ExprKind::Call { callee, .. } = program.exprs[call.0].kind else {
            continue;
        };
        if inference.ty(callee) == Type::FN
            && single(methods_of(program, function))
            && !program.macro_functions.contains(&function)
        {
            let direct = this.direct(program, function, 0, None);
            shapes.insert(call, direct);
        }
    }
    shapes
}

/// Lightweight [`analyze_with_slots`] for simplify-round inlining
/// (`crate::inlining`), which only reads [`CallShapes::call`] (`function` and
/// `method`) and [`CallShapes::closed`]. Bypasses `ReceiverCache` /
/// `raw_javascript` body walks, `LocalFunctions`, `inferred_sites`, callbacks,
/// and emission-only metadata.
#[doc(hidden)]
pub fn analyze_for_inlining_with_slots(
    program: &Program,
    exports: &[GlobalId],
    slots: Slots,
) -> CallShapes {
    let scan = Scan::new_with_slots(program, exports, ScanMode::Inlining, slots);
    let Scan {
        functions,
        closed,
        resolved,
        name_resolved,
        ..
    } = scan;
    let count = program.exprs.len();
    let mut shapes = CallShapes {
        functions,
        closed,
        slots: vec![u32::MAX; count],
        direct: Vec::with_capacity(resolved.len() + name_resolved.len()),
        locals: Vec::new(),
        local_functions: Vec::new(),
        entry_offsets: Vec::new(),
        selected: Vec::new(),
        once: Vec::new(),
    };
    for (call, global, method) in resolved.into_iter().chain(name_resolved) {
        let function = match shapes.functions[global.0] {
            FunctionShape::Generic => continue,
            FunctionShape::Single { function, .. } | FunctionShape::Entries { function, .. } => {
                function
            }
        };
        shapes.insert(
            call,
            DirectCall {
                function,
                method,
                entry: None,
                rest: None,
                receiver: false,
            },
        );
    }
    shapes
}

/// The `fn` expressions whose every call the program makes itself, and those
/// calls; see "For parameter types" in the module documentation. Also the
/// closed protocol methods ("Protocol methods") and atoms ("Atoms"). The
/// result of [`closed_functions`].
#[derive(Clone, Debug, Default)]
pub struct ClosedFunctions {
    /// By `ExprId`: whether this `fn` expression is closed.
    functions: Vec<bool>,
    /// By `ExprId`: the index in `calls` of the call, or `u32::MAX`.
    slots: Vec<u32>,
    /// Each call of a closed `fn`, with the `fn` and the method it runs.
    calls: Vec<(ExprId, ExprId, usize)>,
    /// By `ExprId`: the index in `callbacks` of the call's first callback, or
    /// `u32::MAX`.
    callback_slots: Vec<u32>,
    /// Each core operation call that receives a closed `fn` as a function
    /// argument with a callback shape, with the argument's index and the
    /// `fn`, ordered by call (light-cljs-243).
    callbacks: Vec<(ExprId, usize, ExprId)>,
    /// The implementations of closed protocol methods, ordered by protocol
    /// method and parameter count (light-cljs-253).
    implementations: Vec<Implementation>,
    /// By `ExprId`: for a call of a closed protocol method, the range in
    /// `implementations` of those the dispatcher may run for its argument
    /// count, else `(0, 0)`.
    dispatches: Vec<(u32, u32)>,
    /// Whether the program names a prototype, see
    /// [`ClosedFunctions::inherits`].
    inherits: bool,
    /// By `ExprId`: for the `(atom x)` call of a closed atom and for every
    /// read of the local or global that holds it, the atom's index, else
    /// `u32::MAX` (light-cljs-252).
    atom_slots: Vec<u32>,
    /// How many atoms are closed.
    atoms: usize,
}

/// A method of a `deftype`, `defrecord`, `reify` or `extend-type` (or
/// `specify!`) that implements a closed protocol method: see "Protocol
/// methods" in the module documentation (light-cljs-253).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Implementation {
    /// The protocol method's global.
    pub global: GlobalId,
    /// The `DefType`, `Reify` or `ExtendType` expression.
    pub owner: ExprId,
    /// The method's index among the owner's methods.
    pub method: usize,
}

impl ClosedFunctions {
    /// Whether every call of the `fn` expression `function` is one of
    /// [`ClosedFunctions::call`].
    pub fn closed(&self, function: ExprId) -> bool {
        self.functions.get(function.0).copied().unwrap_or(false)
    }

    /// The closed `fn` that `call` calls and the index of the method it runs.
    pub fn call(&self, call: ExprId) -> Option<(ExprId, usize)> {
        let slot = *self.slots.get(call.0)?;
        self.calls
            .get(slot as usize)
            .map(|&(_, function, method)| (function, method))
    }

    /// The closed `fn`s that the core operation call `call` receives as
    /// function arguments with a callback shape, with their argument indices.
    pub fn callbacks(&self, call: ExprId) -> impl Iterator<Item = (usize, ExprId)> + '_ {
        let start = self
            .callback_slots
            .get(call.0)
            .map_or(self.callbacks.len(), |&slot| slot as usize);
        self.callbacks
            .get(start..)
            .unwrap_or(&[])
            .iter()
            .take_while(move |(site, ..)| *site == call)
            .map(|&(_, index, function)| (index, function))
    }

    /// The implementations of closed protocol methods, whose every call is
    /// one that [`ClosedFunctions::dispatch`] lists (light-cljs-253).
    pub fn implementations(&self) -> &[Implementation] {
        &self.implementations
    }

    /// The implementations, with their indices in
    /// [`ClosedFunctions::implementations`], that the dispatcher of the closed
    /// protocol method `call` calls may run: those of the arity it selects
    /// for the call's argument count. Which of them runs depends on the
    /// receiver.
    pub fn dispatch(&self, call: ExprId) -> impl Iterator<Item = (usize, Implementation)> + '_ {
        let (start, end) = self.dispatches.get(call.0).copied().unwrap_or((0, 0));
        (start as usize..end as usize).map(|index| (index, self.implementations[index]))
    }

    /// Whether a program with protocols names a prototype in a property,
    /// method, JavaScript global, string or `js*` text (`prototype`,
    /// `__proto__`, `setPrototypeOf`): then a value may hold the slots of a
    /// program type, or of a `reify`, that it is not an instance of.
    pub fn inherits(&self) -> bool {
        self.inherits
    }

    /// The closed atom that `id` makes or reads: the index, below
    /// [`ClosedFunctions::atoms`], of the atom an `(atom x)` call makes or a
    /// local or global read holds, when the program makes every use of it
    /// (see "Atoms" in the module documentation, light-cljs-252).
    pub fn atom(&self, id: ExprId) -> Option<usize> {
        self.atom_slots
            .get(id.0)
            .filter(|slot| **slot != u32::MAX)
            .map(|slot| *slot as usize)
    }

    /// How many atoms are closed.
    pub fn atoms(&self) -> usize {
        self.atoms
    }

    /// How many `fn` expressions are closed.
    pub fn len(&self) -> usize {
        self.functions.iter().filter(|closed| **closed).count()
    }

    /// Whether nothing is closed: no `fn` expression, implementation of a
    /// protocol method or atom.
    pub fn is_empty(&self) -> bool {
        self.len() == 0 && self.implementations.is_empty() && self.atoms == 0
    }
}

/// Find the closed `fn` expressions of `program` and their calls, the closed
/// protocol methods and the closed atoms, without inference. `exports`
/// escape.
pub fn closed_functions(program: &Program, exports: &[GlobalId]) -> ClosedFunctions {
    closed_functions_with_slots(program, exports, Slots::ONE)
}

/// [`closed_functions`] on `slots` CPU work slots (`--jobs N`), fusing and
/// parallelizing the protocol-method, closed-atom, and closed-function scans
/// over [`Scan::order`] via [`crate::scheduler::map`], with UTF-16 ASCII
/// pre-filtering so unrelated string literals skip heap allocation.
pub fn closed_functions_with_slots(
    program: &Program,
    exports: &[GlobalId],
    slots: Slots,
) -> ClosedFunctions {
    const PARALLEL_CLOSED_THRESHOLD: usize = 4_096;

    let scan = Scan::new_with_slots(program, exports, ScanMode::Closed, slots);
    let count = program.exprs.len();
    let mut closed = ClosedFunctions {
        functions: vec![false; count],
        slots: vec![u32::MAX; count],
        calls: Vec::new(),
        callback_slots: Vec::new(),
        callbacks: Vec::new(),
        implementations: Vec::new(),
        dispatches: Vec::new(),
        inherits: false,
        atom_slots: Vec::new(),
        atoms: 0,
    };

    let mut global_calls: Vec<Vec<ExprId>> = vec![Vec::new(); program.globals.len()];
    for &(call, global, _) in &scan.resolved {
        global_calls[global.0].push(call);
    }

    struct ClosedChunk {
        def_protocols: Vec<ExprId>,
        has_atom_prototypes: bool,
        has_proto_inherits: bool,
        proto_arity_candidates: Vec<ExprId>,
        proto_owners: Vec<ExprId>,
        atom_local_escapes: BitSet,
        atom_global_escapes: BitSet,
        atom_calls: Vec<ExprId>,
        closed_fns: Vec<ExprId>,
        closed_calls: Vec<(ExprId, ExprId, usize)>,
        closed_callbacks: Vec<(ExprId, usize, ExprId)>,
    }

    let order = scan.order.as_slice();
    let scan_ref = &scan;
    let global_calls_ref = &global_calls;
    let scan_chunk = |range: std::ops::Range<usize>| -> ClosedChunk {
        let mut chunk = ClosedChunk {
            def_protocols: Vec::new(),
            has_atom_prototypes: false,
            has_proto_inherits: false,
            proto_arity_candidates: Vec::new(),
            proto_owners: Vec::new(),
            atom_local_escapes: BitSet::new(program.locals.len()),
            atom_global_escapes: BitSet::new(program.globals.len()),
            atom_calls: Vec::new(),
            closed_fns: Vec::new(),
            closed_calls: Vec::new(),
            closed_callbacks: Vec::new(),
        };
        let used_as_atom = |read: ExprId| {
            scan_ref
                .parent_of(read)
                .is_some_and(|call| atom_use(program, call, read))
        };
        for &id_raw in &order[range] {
            let id = ExprId(id_raw as usize);
            crate::edit_analysis_work::record_prep_visit(1);
            let kind = &program.exprs[id.0].kind;
            let (atom_proto, proto_inherits, has_arity) = scan_closed_texts(program, kind);
            chunk.has_atom_prototypes |= atom_proto;
            chunk.has_proto_inherits |= proto_inherits;
            if has_arity {
                chunk.proto_arity_candidates.push(id);
            }
            match kind {
                ExprKind::DefProtocol { .. } => chunk.def_protocols.push(id),
                ExprKind::DefType { .. } => chunk.proto_owners.push(id),
                ExprKind::Reify { captures, .. } => {
                    chunk.proto_owners.push(id);
                    for local in captures {
                        chunk.atom_local_escapes.set(local.0);
                    }
                }
                ExprKind::ExtendType {
                    instance,
                    return_target,
                    ..
                } => {
                    if (*instance && *return_target)
                        || discarded(program, id, &|id| scan_ref.parent_of(id))
                    {
                        chunk.proto_owners.push(id);
                    }
                }
                ExprKind::Local(local) => {
                    crate::edit_analysis_work::record_prep_use_lookup(1);
                    if !used_as_atom(id) {
                        chunk.atom_local_escapes.set(local.0);
                    }
                }
                ExprKind::Global(global) => {
                    crate::edit_analysis_work::record_prep_use_lookup(1);
                    if !used_as_atom(id) {
                        chunk.atom_global_escapes.set(global.0);
                    }
                }
                ExprKind::Call { callee, args } => {
                    if args.len() == 1
                        && matches!(
                            program.exprs[callee.0].kind,
                            ExprKind::CoreFn(CoreFnId::Atom)
                        )
                    {
                        chunk.atom_calls.push(id);
                    }
                }
                ExprKind::Fn { name, methods } => {
                    if program.macro_functions.contains(&id) || !scan_ref.name_closed(*name) {
                        continue;
                    }
                    let Some((user, value)) = scan_ref.sole_use(program, id) else {
                        continue;
                    };
                    let (mut calls, callbacks) = match &program.exprs[user.0].kind {
                        ExprKind::Call { callee, .. } if *callee == value => {
                            (vec![user], Vec::new())
                        }
                        ExprKind::Call { .. } => match scan_ref.callback_site(program, value) {
                            Some(site) => (Vec::new(), vec![site]),
                            None => continue,
                        },
                        ExprKind::Let { bindings, .. } | ExprKind::LetFn { bindings, .. } => {
                            match bindings.iter().find(|(_, init)| *init == value) {
                                Some((local, _)) if !scan_ref.local_values_escape[local.0] => (
                                    scan_ref.local_calls[local.0].clone(),
                                    scan_ref.local_callbacks[local.0].clone(),
                                ),
                                _ => continue,
                            }
                        }
                        ExprKind::Def {
                            global,
                            init: Some(init),
                            ..
                        } if *init == value
                            && scan_ref.typed[global.0]
                            && scan_ref.functions[global.0].function() == Some(id) =>
                        {
                            (
                                global_calls_ref[global.0].clone(),
                                scan_ref.global_callbacks[global.0].clone(),
                            )
                        }
                        _ => continue,
                    };
                    for (call, index) in callbacks {
                        chunk.closed_callbacks.push((call, index, id));
                    }
                    if let Some(name) = name {
                        calls.extend(&scan_ref.local_calls[name.0]);
                    }
                    chunk.closed_fns.push(id);
                    for call in calls {
                        let ExprKind::Call { args, .. } = &program.exprs[call.0].kind else {
                            continue;
                        };
                        if let Some(method) = dispatched_method(methods, args.len()) {
                            chunk.closed_calls.push((call, id, method));
                        }
                    }
                }
                _ => (),
            }
        }
        chunk
    };

    let chunks = if slots == Slots::ONE || order.len() < PARALLEL_CLOSED_THRESHOLD {
        vec![scan_chunk(0..order.len())]
    } else {
        let num_chunks = slots.get().saturating_mul(2).min(order.len()).max(1);
        let chunk_size = order.len().div_ceil(num_chunks);
        let jobs: Vec<(u64, std::ops::Range<usize>)> = (0..order.len())
            .step_by(chunk_size)
            .map(|start| {
                let end = (start + chunk_size).min(order.len());
                ((end - start) as u64, start..end)
            })
            .collect();
        crate::scheduler::map(slots, jobs, scan_chunk)
    };

    let mut def_protocols = Vec::new();
    let mut has_atom_prototypes = false;
    let mut has_proto_inherits = false;
    let mut proto_arity_candidates = Vec::new();
    let mut proto_owners = Vec::new();
    let mut atom_local_escapes = BitSet::new(program.locals.len());
    let mut atom_global_escapes = BitSet::new(program.globals.len());
    let mut atom_calls = Vec::new();

    for chunk in chunks {
        def_protocols.extend(chunk.def_protocols);
        has_atom_prototypes |= chunk.has_atom_prototypes;
        has_proto_inherits |= chunk.has_proto_inherits;
        proto_arity_candidates.extend(chunk.proto_arity_candidates);
        proto_owners.extend(chunk.proto_owners);
        atom_local_escapes.union_with(&chunk.atom_local_escapes);
        atom_global_escapes.union_with(&chunk.atom_global_escapes);
        atom_calls.extend(chunk.atom_calls);
        for function in chunk.closed_fns {
            closed.functions[function.0] = true;
        }
        for (call, function, method) in chunk.closed_calls {
            closed.slots[call.0] =
                u32::try_from(closed.calls.len()).expect("fewer than 2^32 calls");
            closed.calls.push((call, function, method));
        }
        closed.callbacks.extend(chunk.closed_callbacks);
    }

    finish_protocol_methods(
        program,
        &scan,
        exports,
        &def_protocols,
        has_proto_inherits,
        &proto_arity_candidates,
        &proto_owners,
        &mut closed,
    );
    finish_closed_atoms(
        program,
        &scan,
        exports,
        has_atom_prototypes,
        &atom_local_escapes,
        &mut atom_global_escapes,
        &atom_calls,
        slots,
        &mut closed,
    );

    closed
        .callbacks
        .sort_unstable_by_key(|&(call, index, _)| (call.0, index));
    if let Some(&(last, ..)) = closed.callbacks.last() {
        closed.callback_slots.resize(last.0 + 1, u32::MAX);
    }
    for (slot, &(call, ..)) in closed.callbacks.iter().enumerate().rev() {
        closed.callback_slots[call.0] = u32::try_from(slot).expect("fewer than 2^32 calls");
    }
    closed
}

impl Implementation {
    /// The implementing method.
    pub fn method<'p>(&self, program: &'p Program) -> Option<&'p FnMethod> {
        match &program.exprs[self.owner.0].kind {
            ExprKind::DefType { methods, .. }
            | ExprKind::Reify { methods, .. }
            | ExprKind::ExtendType { methods, .. } => {
                methods.get(self.method).map(|(_, method)| method)
            }
            _ => None,
        }
    }
}

/// Inspect an expression's texts for prototype names (`PROTOTYPE_NAMES`,
/// protocol inheritance names) and `"$arity$"`, pre-filtering UTF-16 string
/// literals without allocating a `String`.
#[inline]
fn scan_closed_texts(program: &Program, kind: &ExprKind) -> (bool, bool, bool) {
    let mut atom_proto = false;
    let mut proto_inherits = false;
    let mut has_arity = false;
    let mut check_str = |s: &str| {
        if s.contains("roto") {
            let inh =
                s.contains("prototype") || s.contains("__proto__") || s.contains("setPrototypeOf");
            proto_inherits |= inh;
            atom_proto |= inh || s.contains("getPrototypeOf");
        }
        if !has_arity && s.contains("$arity$") {
            has_arity = true;
        }
    };
    match kind {
        ExprKind::Property { property: name, .. }
        | ExprKind::MethodCall { method: name, .. }
        | ExprKind::QualifiedMethod {
            method: Some(name), ..
        } => check_str(name),
        ExprKind::JsGlobal(global) => {
            for name in &program.js_globals[global.0].path {
                check_str(name);
            }
        }
        ExprKind::JsTemplate { segments, .. } => {
            for segment in segments {
                check_str(segment);
            }
        }
        ExprKind::String(string) => {
            let units = &program.strings[string.0];
            if contains_utf16_ascii(units, b"roto") {
                let inh = contains_utf16_ascii(units, b"prototype")
                    || contains_utf16_ascii(units, b"__proto__")
                    || contains_utf16_ascii(units, b"setPrototypeOf");
                proto_inherits |= inh;
                atom_proto |= inh || contains_utf16_ascii(units, b"getPrototypeOf");
            }
            if contains_utf16_ascii(units, b"$arity$") {
                has_arity = true;
            }
        }
        _ => (),
    }
    (atom_proto, proto_inherits, has_arity)
}

/// Complete closed-atom discovery from the fused scan's results; see "Atoms"
/// in the module documentation (light-cljs-252).
#[allow(clippy::too_many_arguments)]
fn finish_closed_atoms(
    program: &Program,
    scan: &Scan,
    exports: &[GlobalId],
    prototypes: bool,
    local_escapes: &BitSet,
    global_escapes: &mut BitSet,
    atom_calls: &[ExprId],
    slots: Slots,
    closed: &mut ClosedFunctions,
) {
    const PARALLEL_ATOM_SLOTS_THRESHOLD: usize = 8_192;

    // A program that names a prototype may change what the runtime's atom
    // operations do.
    if prototypes || atom_calls.is_empty() {
        return;
    }
    for global in exports {
        if global.0 < program.globals.len() {
            global_escapes.set(global.0);
        }
    }
    let mut local_atoms = vec![u32::MAX; program.locals.len()];
    let mut global_atoms = vec![u32::MAX; program.globals.len()];
    for &id in atom_calls {
        let Some((user, value)) = scan.sole_use(program, id) else {
            continue;
        };
        let holder = match &program.exprs[user.0].kind {
            ExprKind::Let { bindings, .. } => {
                match bindings.iter().find(|(_, init)| *init == value) {
                    Some((local, _)) if !local_escapes.get(local.0) => &mut local_atoms[local.0],
                    _ => continue,
                }
            }
            ExprKind::Def {
                global,
                init: Some(init),
                ..
            } if *init == value
                && scan.sole_definitions[global.0] == Some(user)
                && !global_escapes.get(global.0)
                && discarded(program, user, &|id| scan.parent_of(id)) =>
            {
                &mut global_atoms[global.0]
            }
            _ => continue,
        };
        let atom = u32::try_from(closed.atoms).expect("fewer than 2^32 atoms");
        *holder = atom;
        if closed.atoms == 0 {
            closed.atom_slots.resize(program.exprs.len(), u32::MAX);
        }
        closed.atom_slots[id.0] = atom;
        closed.atoms += 1;
    }
    if closed.atoms == 0 {
        return;
    }
    if slots == Slots::ONE || scan.order.len() < PARALLEL_ATOM_SLOTS_THRESHOLD {
        for &id_raw in &scan.order {
            let id = ExprId(id_raw as usize);
            let atom = match program.exprs[id.0].kind {
                ExprKind::Local(local) => local_atoms[local.0],
                ExprKind::Global(global) => global_atoms[global.0],
                _ => continue,
            };
            if atom != u32::MAX {
                closed.atom_slots[id.0] = atom;
            }
        }
    } else {
        let order = scan.order.as_slice();
        let num_chunks = slots.get().saturating_mul(2).min(order.len()).max(1);
        let chunk_size = order.len().div_ceil(num_chunks);
        let jobs: Vec<(u64, std::ops::Range<usize>)> = (0..order.len())
            .step_by(chunk_size)
            .map(|start| {
                let end = (start + chunk_size).min(order.len());
                ((end - start) as u64, start..end)
            })
            .collect();
        let local_atoms_ref = local_atoms.as_slice();
        let global_atoms_ref = global_atoms.as_slice();
        let updates = crate::scheduler::map(slots, jobs, |range| {
            let mut found = Vec::new();
            for &id_raw in &order[range] {
                let id = ExprId(id_raw as usize);
                let atom = match program.exprs[id.0].kind {
                    ExprKind::Local(local) => local_atoms_ref[local.0],
                    ExprKind::Global(global) => global_atoms_ref[global.0],
                    _ => continue,
                };
                if atom != u32::MAX {
                    found.push((id, atom));
                }
            }
            found
        });
        for chunk in updates {
            for (id, atom) in chunk {
                closed.atom_slots[id.0] = atom;
            }
        }
    }
}

/// Whether the read `read` of a local or global is the atom of `call`, a call
/// that gives the atom to nothing but the runtime's own operation on atoms
/// (light-cljs-252): `deref`, `reset!`, `reset-vals!` and `compare-and-set!`
/// with all their arguments, and `swap!` and `swap-vals!` with a function.
fn atom_use(program: &Program, call: ExprId, read: ExprId) -> bool {
    let ExprKind::Call { callee, args } = &program.exprs[call.0].kind else {
        return false;
    };
    let ExprKind::CoreFn(core) = program.exprs[callee.0].kind else {
        return false;
    };
    args.first() == Some(&read)
        && match core {
            CoreFnId::Deref => args.len() == 1,
            CoreFnId::Reset | CoreFnId::ResetVals => args.len() == 2,
            CoreFnId::CompareAndSet => args.len() == 3,
            CoreFnId::Swap | CoreFnId::SwapVals => args.len() >= 2,
            _ => false,
        }
}

/// Complete closed protocol-method discovery from the fused scan's results; see
/// "Protocol methods" in the module documentation (light-cljs-253).
#[allow(clippy::too_many_arguments)]
fn finish_protocol_methods(
    program: &Program,
    scan: &Scan,
    exports: &[GlobalId],
    def_protocols: &[ExprId],
    has_proto_inherits: bool,
    proto_arity_candidates: &[ExprId],
    proto_owners: &[ExprId],
    closed: &mut ClosedFunctions,
) {
    if def_protocols.is_empty() {
        return;
    }
    let globals = program.globals.len();
    // The methods the program's protocols declare, by global and by key. A
    // global or key declared twice is not closed.
    let mut declared: Vec<Option<&ProtocolMethod>> = vec![None; globals];
    let mut declarations = vec![0u32; globals];
    let mut keys: HashMap<&str, Option<GlobalId>> = HashMap::new();
    let mut any_declared = false;
    for &id in def_protocols {
        let ExprKind::DefProtocol { methods, .. } = &program.exprs[id.0].kind else {
            continue;
        };
        for method in methods {
            any_declared = true;
            declared[method.global.0] = Some(method);
            declarations[method.global.0] += 1;
            keys.entry(method.key.as_str())
                .and_modify(|global| *global = None)
                .or_insert(Some(method.global));
        }
    }
    if !any_declared {
        return;
    }
    closed.inherits = has_proto_inherits;
    // A method is open when its global is read other than as a callee or
    // exported, when it has a variadic signature, whose dispatcher repacks
    // the arguments, or when the program names one of its slots.
    let mut open: Vec<bool> = (0..globals)
        .map(|global| match declared[global] {
            Some(method) => {
                declarations[global] != 1
                    || method.variadic.is_some()
                    || scan.global_reads[global]
                    || exports.contains(&GlobalId(global))
            }
            None => true,
        })
        .collect();
    // Every slot of a method starts with the same prefix, `ns$P$m$arity$`.
    // Names that munge alike (`m-foo`, `m_foo`) share their slots, so a call
    // of one may run the other's implementation: neither is closed.
    let mut prefixes: HashMap<String, Vec<GlobalId>> = HashMap::new();
    for method in declared.iter().flatten() {
        let mut slot = crate::rta::protocol_slot_stem(&method.key, 1);
        slot.pop();
        prefixes.entry(slot).or_default().push(method.global);
    }
    for methods in prefixes.values().filter(|methods| methods.len() > 1) {
        for global in methods {
            open[global.0] = true;
        }
    }
    // Any text that names a slot opens its method, wherever the slot appears
    // in it.
    if !proto_arity_candidates.is_empty() {
        let mut lengths: Vec<usize> = prefixes.keys().map(String::len).collect();
        lengths.sort_unstable();
        lengths.dedup();
        const ARITY: &str = "$arity$";
        for &id in proto_arity_candidates {
            texts_with_arity(program, &program.exprs[id.0].kind, |text| {
                for (position, _) in text.match_indices(ARITY) {
                    let end = position + ARITY.len();
                    for &length in &lengths {
                        let named = end
                            .checked_sub(length)
                            .and_then(|start| text.get(start..end))
                            .and_then(|slot| prefixes.get(slot));
                        for global in named.into_iter().flatten() {
                            open[global.0] = true;
                        }
                    }
                }
            });
        }
    }
    // The implementations of closed methods.
    let mut implementations = Vec::new();
    for &id in proto_owners {
        let methods = match &program.exprs[id.0].kind {
            ExprKind::DefType { methods, .. }
            | ExprKind::Reify { methods, .. }
            | ExprKind::ExtendType { methods, .. } => methods,
            _ => continue,
        };
        for (index, (dispatch, method)) in methods.iter().enumerate() {
            let MethodDispatch::Protocol(key) = dispatch else {
                continue;
            };
            if let Some(&Some(global)) = keys.get(key.as_str())
                && !open[global.0]
                && method.rest.is_none()
            {
                implementations.push(Implementation {
                    global,
                    owner: id,
                    method: index,
                });
            }
        }
    }
    if implementations.is_empty() {
        return;
    }
    let parameters = |implementation: &Implementation| {
        implementation
            .method(program)
            .map_or(0, |method| method.params.len())
    };
    implementations.sort_by_key(|implementation| {
        (
            implementation.global.0,
            parameters(implementation),
            implementation.owner.0,
            implementation.method,
        )
    });
    // Each call runs an implementation of the arity its dispatcher selects.
    let mut dispatches = vec![(0u32, 0u32); program.exprs.len()];
    for &(id, global, arguments) in &scan.call_sites {
        let Some(method) = declared[global.0].filter(|_| !open[global.0]) else {
            continue;
        };
        let Some(arity) = dispatched_arity(&method.arities, arguments) else {
            continue;
        };
        let key =
            |implementation: &Implementation| (implementation.global.0, parameters(implementation));
        let start = implementations.partition_point(|i| key(i) < (global.0, arity));
        let end = implementations.partition_point(|i| key(i) <= (global.0, arity));
        let slot = |index: usize| u32::try_from(index).expect("fewer than 2^32 implementations");
        dispatches[id.0] = (slot(start), slot(end));
    }
    closed.implementations = implementations;
    closed.dispatches = dispatches;
}

/// The arity, receiver included, whose slot the dispatcher of a protocol
/// method with these arities and no variadic signature reads for a call with
/// `arguments` arguments (`protocolMethod` in `src/js_runtime.js`): its one
/// arity, to which it pads or truncates the arguments, else the argument
/// count when it is one of them. `None` when the call throws instead.
fn dispatched_arity(arities: &[usize], arguments: usize) -> Option<usize> {
    match arities {
        [arity] => Some(*arity),
        [] => Some(arguments),
        _ => arities.contains(&arguments).then_some(arguments),
    }
}

/// Call `text` with each text in which an expression of this kind may name a
/// protocol slot containing `"$arity$"`, pre-filtering UTF-16 string literals
/// before calling `String::from_utf16_lossy`.
fn texts_with_arity(program: &Program, kind: &ExprKind, mut text: impl FnMut(&str)) {
    match kind {
        ExprKind::Property { property: name, .. }
        | ExprKind::MethodCall { method: name, .. }
        | ExprKind::QualifiedMethod {
            method: Some(name), ..
        } => {
            if name.contains("$arity$") {
                text(name);
            }
        }
        ExprKind::JsGlobal(global) => {
            for name in &program.js_globals[global.0].path {
                if name.contains("$arity$") {
                    text(name);
                }
            }
        }
        ExprKind::JsTemplate { segments, .. } => {
            for segment in segments {
                if segment.contains("$arity$") {
                    text(segment);
                }
            }
        }
        ExprKind::String(string) => {
            let units = &program.strings[string.0];
            if contains_utf16_ascii(units, b"$arity$") {
                text(&String::from_utf16_lossy(units));
            }
        }
        _ => (),
    }
}

/// Which tables [`Scan::new_with_slots`] populates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScanMode {
    Full,
    Inlining,
    Closed,
}

/// Sentinel parent values in [`Scan::parent`]: expression unreached / root
/// (`NO_PARENT`) or reached from two or more parents (`MULTI_PARENT`).
const NO_PARENT: u32 = u32::MAX;
const MULTI_PARENT: u32 = u32::MAX - 1;

/// What [`analyze`] and [`closed_functions`] decide without inference: the
/// known functions and their shapes, which values escape, and the calls of
/// known globals and of locals.
struct Scan {
    /// By `ExprId`: the unique parent `ExprId` as `u32`, [`NO_PARENT`] if none,
    /// or [`MULTI_PARENT`] if reached from more than one parent.
    parent: Vec<u32>,
    /// Every expression emission can reach, each after its parent, stored as
    /// compact `u32` `ExprId`s.
    order: Vec<u32>,
    functions: Vec<FunctionShape>,
    /// By global: the function is known and does not escape.
    closed: Vec<bool>,
    /// By global: the function is known and escapes only as a function
    /// argument with a callback shape of core operation calls, which
    /// `global_callbacks` lists (light-cljs-243).
    typed: Vec<bool>,
    /// By global: the core operation calls that receive it as a function
    /// argument with a callback shape, with the argument's index.
    global_callbacks: Vec<Vec<(ExprId, usize)>>,
    /// The calls of known globals whose argument count selects a method, with
    /// the global and the method.
    resolved: Vec<(ExprId, GlobalId, usize)>,
    /// The calls through the name of a known function of
    /// [`FunctionShape::Entries`], with its global and the method.
    name_resolved: Vec<(ExprId, GlobalId, usize)>,
    /// All calls whose callee is a global (populated in [`ScanMode::Closed`]
    /// so protocol dispatch avoids re-scanning `order`).
    call_sites: Vec<(ExprId, GlobalId, usize)>,
    /// The calls whose callee is a local or a `fn` literal.
    inferred_sites: Vec<ExprId>,
    /// By `LocalId`: an expression reads the local other than as the callee
    /// of a call, or a `reify` captures it (as a field of its object).
    local_escapes: Vec<bool>,
    /// By `LocalId`: a method of a type, `reify` or `extend-type` captures the
    /// local, so its emission may copy the local's value into an object.
    object_captures: Vec<bool>,
    /// By `LocalId`: the calls whose callee is the local.
    local_calls: Vec<Vec<ExprId>>,
    /// By `LocalId`: as `local_escapes`, except reads that are function
    /// arguments with a callback shape, which `local_callbacks` lists.
    local_values_escape: Vec<bool>,
    local_callbacks: Vec<Vec<(ExprId, usize)>>,
    /// By global: an expression reads it other than as the callee of a call.
    global_reads: Vec<bool>,
    /// By global: the `def` of a global that the program defines once and
    /// never assigns otherwise (no second `def`, `defonce`, `:test`
    /// metadata, `set!`, `binding`, `with-redefs` or `js*` hole), without
    /// `:dynamic` metadata or a dot in its name (a host path).
    sole_definitions: Vec<Option<ExprId>>,
    /// By global: its sole definition is a top-level form, which runs once.
    top_definitions: Vec<bool>,
}

impl Scan {
    fn new_with_slots(
        program: &Program,
        exports: &[GlobalId],
        mode: ScanMode,
        slots: Slots,
    ) -> Self {
        const PARALLEL_SCAN_THRESHOLD: usize = 4_096;

        let count = program.exprs.len();
        assert!(count < MULTI_PARENT as usize, "fewer than 2^32 - 1 exprs");
        let worker_slots = scan_worker_slots(slots, count);
        if worker_slots == Slots::ONE || count < PARALLEL_SCAN_THRESHOLD {
            return Self::new_serial(program, exports, mode);
        }

        // Collect the top-level `Do` spine in exact DFS pop order, recording
        // `(top_forms.len(), do_id)` so each spine `Do` (including empty `Do`s)
        // is interleaved back into `order` at its exact serial DFS position.
        // If the spine shares any node or has fewer than 2 top-level forms,
        // fall back to the serial DFS.
        let mut spine_dos: Vec<(usize, u32)> = Vec::new();
        let mut top_forms: Vec<ExprId> = Vec::new();
        let mut spine_parent: HashMap<ExprId, ExprId> = HashMap::new();
        let mut spine_seen = BitSet::new(count);
        let mut top = vec![false; count];
        spine_seen.set(program.root.0);
        let mut stack = vec![program.root];
        while let Some(id) = stack.pop() {
            if let ExprKind::Do(items) = &program.exprs[id.0].kind {
                spine_dos.push((top_forms.len(), id.0 as u32));
                for &child in items {
                    spine_parent.insert(child, id);
                    if spine_seen.set(child.0) {
                        return Self::new_serial(program, exports, mode);
                    }
                    stack.push(child);
                }
            } else {
                top[id.0] = true;
                top_forms.push(id);
            }
        }
        if top_forms.len() < 2 {
            return Self::new_serial(program, exports, mode);
        }

        let track_callbacks = mode == ScanMode::Closed;
        let track_inferred = mode == ScanMode::Full;
        let keep_order = mode != ScanMode::Inlining;

        struct ScanSlice {
            touched_spine: bool,
            /// `(expr_id, parent_id_or_MULTI_PARENT)` in exact DFS order.
            nodes: Vec<(u32, u32)>,
            defs: Vec<(GlobalId, ExprId)>,
            unfixed: Vec<GlobalId>,
            global_escaped: Vec<GlobalId>,
            global_callbacks: Vec<(GlobalId, ExprId, usize)>,
            global_values_escape: Vec<GlobalId>,
            local_calls: Vec<(LocalId, ExprId)>,
            local_escapes: Vec<LocalId>,
            object_captures: Vec<LocalId>,
            local_callbacks: Vec<(LocalId, ExprId, usize)>,
            local_values_escape: Vec<LocalId>,
            sites: Vec<(ExprId, GlobalId, usize)>,
            inferred_sites: Vec<ExprId>,
        }

        let num_slices = worker_slots
            .get()
            .saturating_mul(2)
            .min(top_forms.len())
            .max(1);
        let slice_len = top_forms.len().div_ceil(num_slices);
        let jobs: Vec<(u64, std::ops::Range<usize>)> = (0..top_forms.len())
            .step_by(slice_len)
            .map(|start| {
                let end = (start + slice_len).min(top_forms.len());
                ((end - start) as u64, start..end)
            })
            .collect();

        let top_forms_ref = top_forms.as_slice();
        let spine_parent_ref = &spine_parent;
        let spine_seen_ref = &spine_seen;

        let slices = crate::scheduler::map(worker_slots, jobs, |range| {
            let mut visited = BitSet::new(count);
            let mut multi_parent = BitSet::new(count);
            let mut nodes: Vec<(u32, u32)> = Vec::new();
            let mut pending: Vec<(ExprId, ExprId)> = Vec::new();
            let mut touched_spine = false;

            for &form in &top_forms_ref[range] {
                let par = spine_parent_ref[&form];
                visited.set(form.0);
                pending.push((form, par));
                while let Some((id, id_par)) = pending.pop() {
                    nodes.push((id.0 as u32, id_par.0 as u32));
                    visit_children(&program.exprs[id.0].kind, |child| {
                        if spine_seen_ref.get(child.0) {
                            touched_spine = true;
                            return;
                        }
                        if visited.set(child.0) {
                            multi_parent.set(child.0);
                        } else {
                            pending.push((child, id));
                        }
                    });
                    if touched_spine {
                        break;
                    }
                }
                if touched_spine {
                    break;
                }
            }
            drop(visited);

            let mut slice = ScanSlice {
                touched_spine,
                nodes,
                defs: Vec::new(),
                unfixed: Vec::new(),
                global_escaped: Vec::new(),
                global_callbacks: Vec::new(),
                global_values_escape: Vec::new(),
                local_calls: Vec::new(),
                local_escapes: Vec::new(),
                object_captures: Vec::new(),
                local_callbacks: Vec::new(),
                local_values_escape: Vec::new(),
                sites: Vec::new(),
                inferred_sites: Vec::new(),
            };
            if touched_spine {
                drop(multi_parent);
                return slice;
            }
            for node in &mut slice.nodes {
                if multi_parent.get(node.0 as usize) {
                    node.1 = MULTI_PARENT;
                }
            }
            drop(multi_parent);

            for &(id_raw, par_raw) in &slice.nodes {
                let id = ExprId(id_raw as usize);
                let parent_of = (par_raw < MULTI_PARENT).then_some(ExprId(par_raw as usize));
                let callee_of = parent_of.filter(|call| {
                    matches!(
                        program.exprs[call.0].kind,
                        ExprKind::Call { callee, .. } if callee == id
                    )
                });
                let object_methods = match &program.exprs[id.0].kind {
                    ExprKind::Reify {
                        captures, methods, ..
                    } => {
                        for &local in captures {
                            slice.local_escapes.push(local);
                            if track_callbacks {
                                slice.local_values_escape.push(local);
                            }
                        }
                        methods.as_slice()
                    }
                    ExprKind::DefType { methods, .. } | ExprKind::ExtendType { methods, .. } => {
                        methods.as_slice()
                    }
                    _ => &[],
                };
                for (_, method) in object_methods {
                    slice.object_captures.extend_from_slice(&method.captures);
                }
                match &program.exprs[id.0].kind {
                    ExprKind::Def {
                        global,
                        init,
                        test,
                        once,
                    } => {
                        if init.is_some() || *once {
                            slice.defs.push((*global, id));
                        }
                        if *once || test.is_some() {
                            slice.unfixed.push(*global);
                        }
                    }
                    ExprKind::SetGlobal { target, .. } => {
                        if let ExprKind::Global(global) = program.exprs[target.0].kind {
                            slice.unfixed.push(global);
                        }
                    }
                    ExprKind::Binding { bindings, .. } => {
                        for (target, _) in bindings {
                            if let ExprKind::Global(global) = program.exprs[target.0].kind {
                                slice.unfixed.push(global);
                            }
                        }
                    }
                    ExprKind::JsTemplate { args, .. } => {
                        for target in args {
                            if let ExprKind::Global(global) = program.exprs[target.0].kind {
                                slice.unfixed.push(global);
                            }
                        }
                    }
                    ExprKind::Global(global) => {
                        if callee_of.is_none() {
                            slice.global_escaped.push(*global);
                            if track_callbacks {
                                match parent_of.and_then(|call| {
                                    callback_index(program, call, id).map(|index| (call, index))
                                }) {
                                    Some((call, index)) => {
                                        slice.global_callbacks.push((*global, call, index));
                                    }
                                    None => slice.global_values_escape.push(*global),
                                }
                            }
                        }
                    }
                    ExprKind::Local(local) => match callee_of {
                        Some(call) => slice.local_calls.push((*local, call)),
                        None => {
                            slice.local_escapes.push(*local);
                            if track_callbacks {
                                match parent_of.and_then(|call| {
                                    callback_index(program, call, id).map(|index| (call, index))
                                }) {
                                    Some((call, index)) => {
                                        slice.local_callbacks.push((*local, call, index));
                                    }
                                    None => slice.local_values_escape.push(*local),
                                }
                            }
                        }
                    },
                    ExprKind::Call { callee, args } => match program.exprs[callee.0].kind {
                        ExprKind::Global(global) => slice.sites.push((id, global, args.len())),
                        ExprKind::Local(_) | ExprKind::Fn { .. } if track_inferred => {
                            slice.inferred_sites.push(id);
                        }
                        _ => (),
                    },
                    kind => {
                        crate::application::visit_globals(kind, |global| {
                            slice.unfixed.push(global);
                        });
                    }
                }
            }
            slice
        });

        // Verify slices are completely disjoint from each other and from the spine
        // using a single coordinator bitset over each slice's visited node IDs.
        let mut global_visited = BitSet::new(count);
        for &(_, id) in &spine_dos {
            global_visited.set(id as usize);
        }
        let mut overlap = false;
        'check: for slice in &slices {
            if slice.touched_spine {
                overlap = true;
                break;
            }
            for &(id_raw, _) in &slice.nodes {
                if global_visited.set(id_raw as usize) {
                    overlap = true;
                    break 'check;
                }
            }
        }
        drop(global_visited);
        drop(spine_seen);
        if overlap {
            drop(slices);
            drop(spine_parent);
            drop(spine_dos);
            drop(top_forms);
            drop(top);
            return Self::new_serial(program, exports, mode);
        }

        let globals = program.globals.len();
        let locals = program.locals.len();
        let mut parent = vec![NO_PARENT; count];
        for (&child, &par) in &spine_parent {
            parent[child.0] = par.0 as u32;
        }
        let total_nodes: usize = slices.iter().map(|s| s.nodes.len()).sum();
        let mut order = if keep_order {
            Vec::with_capacity(spine_dos.len() + total_nodes)
        } else {
            Vec::new()
        };

        let mut definitions = vec![0u32; globals];
        let mut definition = vec![None; globals];
        let mut fixed = vec![true; globals];
        let mut escaped = vec![false; globals];
        let mut sites = Vec::with_capacity(slices.iter().map(|s| s.sites.len()).sum());
        let mut inferred_sites = if track_inferred {
            Vec::with_capacity(slices.iter().map(|s| s.inferred_sites.len()).sum())
        } else {
            Vec::new()
        };
        let mut local_escapes = vec![false; locals];
        let mut object_captures = vec![false; locals];
        let mut local_calls = vec![Vec::new(); locals];
        let mut values_escape = if track_callbacks {
            vec![false; globals]
        } else {
            Vec::new()
        };
        let mut global_callbacks = if track_callbacks {
            vec![Vec::new(); globals]
        } else {
            Vec::new()
        };
        let mut local_values_escape = if track_callbacks {
            vec![false; locals]
        } else {
            Vec::new()
        };
        let mut local_callbacks = if track_callbacks {
            vec![Vec::new(); locals]
        } else {
            Vec::new()
        };

        let mut spine_cursor = 0usize;
        let mut form_idx = 0usize;
        for slice in slices {
            for (id_raw, par_raw) in slice.nodes {
                parent[id_raw as usize] = par_raw;
                if keep_order {
                    if form_idx < top_forms.len() && id_raw == top_forms[form_idx].0 as u32 {
                        while spine_cursor < spine_dos.len()
                            && spine_dos[spine_cursor].0 <= form_idx
                        {
                            order.push(spine_dos[spine_cursor].1);
                            spine_cursor += 1;
                        }
                        form_idx += 1;
                    }
                    order.push(id_raw);
                }
            }
            for (global, def_id) in slice.defs {
                definitions[global.0] += 1;
                definition[global.0] = Some(def_id);
            }
            for global in slice.unfixed {
                fixed[global.0] = false;
            }
            for global in slice.global_escaped {
                escaped[global.0] = true;
            }
            if track_callbacks {
                for (global, call, index) in slice.global_callbacks {
                    global_callbacks[global.0].push((call, index));
                }
                for global in slice.global_values_escape {
                    values_escape[global.0] = true;
                }
                for (local, call, index) in slice.local_callbacks {
                    local_callbacks[local.0].push((call, index));
                }
                for local in slice.local_values_escape {
                    local_values_escape[local.0] = true;
                }
            }
            for (local, call) in slice.local_calls {
                local_calls[local.0].push(call);
            }
            for local in slice.local_escapes {
                local_escapes[local.0] = true;
            }
            for local in slice.object_captures {
                object_captures[local.0] = true;
            }
            sites.extend(slice.sites);
            if track_inferred {
                inferred_sites.extend(slice.inferred_sites);
            }
        }
        if keep_order {
            while spine_cursor < spine_dos.len() {
                order.push(spine_dos[spine_cursor].1);
                spine_cursor += 1;
            }
            debug_assert_eq!(form_idx, top_forms.len());
        }

        Self::finish(
            program,
            exports,
            mode,
            parent,
            order,
            top,
            definitions,
            definition,
            fixed,
            escaped,
            sites,
            inferred_sites,
            local_escapes,
            object_captures,
            local_calls,
            values_escape,
            global_callbacks,
            local_values_escape,
            local_callbacks,
        )
    }

    fn new_serial(program: &Program, exports: &[GlobalId], mode: ScanMode) -> Self {
        let count = program.exprs.len();
        assert!(count < MULTI_PARENT as usize, "fewer than 2^32 - 1 exprs");
        let track_callbacks = mode == ScanMode::Closed;
        let track_inferred = mode == ScanMode::Full;
        // Every expression emission can reach, each with its parent; an
        // expression reached from two places has no single parent and counts as
        // read.
        let mut parent = vec![NO_PARENT; count];
        let mut order: Vec<u32> = Vec::new();
        let mut visited = BitSet::new(count);
        visited.set(program.root.0);
        let mut pending = vec![program.root];
        while let Some(id) = pending.pop() {
            order.push(id.0 as u32);
            visit_children(&program.exprs[id.0].kind, |child| {
                let slot = &mut parent[child.0];
                *slot = if *slot == NO_PARENT {
                    id.0 as u32
                } else {
                    MULTI_PARENT
                };
                if !visited.set(child.0) {
                    pending.push(child);
                }
            });
        }
        drop(visited);
        let parent_of = |id: ExprId| {
            let p = parent[id.0];
            (p < MULTI_PARENT).then_some(ExprId(p as usize))
        };
        let callee_of = |id: ExprId| {
            parent_of(id).filter(|call| {
                matches!(program.exprs[call.0].kind, ExprKind::Call { callee, .. } if callee == id)
            })
        };
        // The direct top-level forms, which run once.
        let mut top = vec![false; count];
        let mut forms = vec![program.root];
        while let Some(id) = forms.pop() {
            match &program.exprs[id.0].kind {
                ExprKind::Do(items) => forms.extend(items),
                _ => top[id.0] = true,
            }
        }

        let globals = program.globals.len();
        let locals = program.locals.len();
        let mut definitions = vec![0u32; globals];
        let mut definition = vec![None; globals];
        let mut fixed = vec![true; globals];
        let mut escaped = vec![false; globals];
        let mut sites = Vec::new();
        let mut inferred_sites = Vec::new();
        let mut local_escapes = vec![false; locals];
        let mut object_captures = vec![false; locals];
        let mut local_calls = vec![Vec::new(); locals];
        let mut values_escape = if track_callbacks {
            vec![false; globals]
        } else {
            Vec::new()
        };
        let mut global_callbacks = if track_callbacks {
            vec![Vec::new(); globals]
        } else {
            Vec::new()
        };
        let mut local_values_escape = if track_callbacks {
            vec![false; locals]
        } else {
            Vec::new()
        };
        let mut local_callbacks = if track_callbacks {
            vec![Vec::new(); locals]
        } else {
            Vec::new()
        };
        // A read that is a function argument with a callback shape of a core
        // operation call: the call and the argument's index.
        let callback_of = |id: ExprId| {
            let call = parent_of(id)?;
            callback_index(program, call, id).map(|index| (call, index))
        };
        for &id_raw in &order {
            let id = ExprId(id_raw as usize);
            let mut assign = |target: &ExprId| {
                if let ExprKind::Global(global) = program.exprs[target.0].kind {
                    fixed[global.0] = false;
                }
            };
            // Reads of locals that are not `Local` expressions: a `reify`
            // object holds every visible local as a field, and an `IFn`
            // adapter of an object method may copy its captures into an
            // object (`captures3.l5`).
            let object_methods = match &program.exprs[id.0].kind {
                ExprKind::Reify {
                    captures, methods, ..
                } => {
                    for local in captures {
                        local_escapes[local.0] = true;
                        if track_callbacks {
                            local_values_escape[local.0] = true;
                        }
                    }
                    methods.as_slice()
                }
                ExprKind::DefType { methods, .. } | ExprKind::ExtendType { methods, .. } => {
                    methods.as_slice()
                }
                _ => &[],
            };
            for (_, method) in object_methods {
                for local in &method.captures {
                    object_captures[local.0] = true;
                }
            }
            match &program.exprs[id.0].kind {
                ExprKind::Def {
                    global,
                    init,
                    test,
                    once,
                } => {
                    if init.is_some() || *once {
                        definitions[global.0] += 1;
                        definition[global.0] = Some(id);
                    }
                    if *once || test.is_some() {
                        fixed[global.0] = false;
                    }
                }
                ExprKind::SetGlobal { target, .. } => assign(target),
                ExprKind::Binding { bindings, .. } => {
                    bindings.iter().for_each(|(target, _)| assign(target))
                }
                // Raw text may assign its holes.
                ExprKind::JsTemplate { args, .. } => args.iter().for_each(assign),
                ExprKind::Global(global) => {
                    if callee_of(id).is_none() {
                        escaped[global.0] = true;
                        if track_callbacks {
                            match callback_of(id) {
                                Some(site) => global_callbacks[global.0].push(site),
                                None => values_escape[global.0] = true,
                            }
                        }
                    }
                }
                // A local that is assigned (`set!`, a `js*` hole) is read there.
                ExprKind::Local(local) => match callee_of(id) {
                    Some(call) => local_calls[local.0].push(call),
                    None => {
                        local_escapes[local.0] = true;
                        if track_callbacks {
                            match callback_of(id) {
                                Some(site) => local_callbacks[local.0].push(site),
                                None => local_values_escape[local.0] = true,
                            }
                        }
                    }
                },
                ExprKind::Call { callee, args } => match program.exprs[callee.0].kind {
                    ExprKind::Global(global) => sites.push((id, global, args.len())),
                    ExprKind::Local(_) | ExprKind::Fn { .. } if track_inferred => {
                        inferred_sites.push(id);
                    }
                    _ => (),
                },
                // Types and protocols define their globals some other way.
                kind => {
                    crate::application::visit_globals(kind, |global| {
                        fixed[global.0] = false;
                    });
                }
            }
        }
        if mode == ScanMode::Inlining {
            order = Vec::new();
        }
        Self::finish(
            program,
            exports,
            mode,
            parent,
            order,
            top,
            definitions,
            definition,
            fixed,
            escaped,
            sites,
            inferred_sites,
            local_escapes,
            object_captures,
            local_calls,
            values_escape,
            global_callbacks,
            local_values_escape,
            local_callbacks,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn finish(
        program: &Program,
        exports: &[GlobalId],
        mode: ScanMode,
        parent: Vec<u32>,
        order: Vec<u32>,
        top: Vec<bool>,
        definitions: Vec<u32>,
        definition: Vec<Option<ExprId>>,
        fixed: Vec<bool>,
        mut escaped: Vec<bool>,
        sites: Vec<(ExprId, GlobalId, usize)>,
        inferred_sites: Vec<ExprId>,
        local_escapes: Vec<bool>,
        object_captures: Vec<bool>,
        local_calls: Vec<Vec<ExprId>>,
        mut values_escape: Vec<bool>,
        global_callbacks: Vec<Vec<(ExprId, usize)>>,
        local_values_escape: Vec<bool>,
        local_callbacks: Vec<Vec<(ExprId, usize)>>,
    ) -> Self {
        let globals = program.globals.len();
        let track_callbacks = mode == ScanMode::Closed;
        let global_reads = if mode == ScanMode::Closed {
            escaped.clone()
        } else {
            Vec::new()
        };
        let mut scan = Self {
            global_reads,
            parent,
            order,
            functions: vec![FunctionShape::Generic; globals],
            closed: vec![false; globals],
            typed: if track_callbacks {
                vec![false; globals]
            } else {
                Vec::new()
            },
            global_callbacks,
            resolved: Vec::new(),
            name_resolved: Vec::new(),
            call_sites: Vec::new(),
            inferred_sites,
            local_escapes,
            object_captures,
            local_calls,
            local_values_escape,
            local_callbacks,
            sole_definitions: (0..globals)
                .map(|global| {
                    let sole = definitions[global] == 1
                        && fixed[global]
                        && !program.globals[global].name.contains('.')
                        && !crate::application::dynamic(program, GlobalId(global));
                    definition[global].filter(|_| sole)
                })
                .collect(),
            top_definitions: Vec::new(),
        };
        if mode == ScanMode::Full {
            scan.top_definitions = scan
                .sole_definitions
                .iter()
                .map(|def| def.is_some_and(|def| top[def.0]))
                .collect();
        }
        let mut known = vec![None; globals];
        for global in 0..globals {
            let Some(def) = scan.sole_definitions[global] else {
                continue;
            };
            let ExprKind::Def {
                init: Some(init), ..
            } = program.exprs[def.0].kind
            else {
                continue;
            };
            let function = crate::application::unwrap_do(program, init);
            let ExprKind::Fn { name, methods } = &program.exprs[function.0].kind else {
                continue;
            };
            if program.macro_functions.contains(&function) {
                continue;
            }
            // The name is the function of one evaluation of the `def`: its
            // calls may name the shared entries when the `def` runs once and
            // evaluates the `fn` once, and every read of the name is such a
            // call.
            if !single(methods)
                && let Some(name) = *name
            {
                let resolved: Option<Vec<_>> = scan.local_calls[name.0]
                    .iter()
                    .map(|&call| {
                        let ExprKind::Call { args, .. } = &program.exprs[call.0].kind else {
                            return None;
                        };
                        method_for(methods, args.len())
                            .map(|method| (call, GlobalId(global), method))
                    })
                    .collect();
                match resolved {
                    Some(calls)
                        if top[def.0]
                            && !scan.local_escapes[name.0]
                            && !scan.object_captures[name.0]
                            && scan
                                .sole_use(program, function)
                                .is_some_and(|(user, _)| user == def) =>
                    {
                        scan.name_resolved.extend(calls);
                    }
                    _ => continue,
                }
            }
            known[global] = Some(function);
            if !discarded(program, def, &|id| scan.parent_of(id)) {
                escaped[global] = true;
                if track_callbacks {
                    values_escape[global] = true;
                }
            }
        }
        for global in exports {
            if let Some(escaped) = escaped.get_mut(global.0) {
                *escaped = true;
                if track_callbacks {
                    values_escape[global.0] = true;
                }
            }
        }
        // Calls whose count selects no method go through the dispatcher.
        for &(call, global, arguments) in &sites {
            let Some(function) = known[global.0] else {
                continue;
            };
            match method_for(methods_of(program, function), arguments) {
                Some(method) => scan.resolved.push((call, global, method)),
                None => {
                    escaped[global.0] = true;
                    if track_callbacks {
                        values_escape[global.0] = true;
                    }
                }
            }
        }
        if mode == ScanMode::Closed {
            scan.call_sites = sites;
        }
        for global in 0..globals {
            let Some(function) = known[global] else {
                continue;
            };
            // The value escapes through the `fn`'s name, or through a second
            // evaluation of the `fn` expression, as well as through the global.
            let ExprKind::Fn { name, .. } = program.exprs[function.0].kind else {
                continue;
            };
            let defined = scan.name_closed(name)
                && scan
                    .sole_use(program, function)
                    .is_some_and(|(user, _)| Some(user) == definition[global]);
            let closed = !escaped[global] && defined;
            scan.closed[global] = closed;
            if track_callbacks {
                scan.typed[global] = !values_escape[global] && defined;
            }
            scan.functions[global] = if single(methods_of(program, function)) {
                FunctionShape::Single { function, closed }
            } else {
                FunctionShape::Entries {
                    function,
                    dispatcher: escaped[global],
                    rerun: escaped[global] && !definition[global].is_some_and(|def| top[def.0]),
                }
            };
        }
        scan
    }

    fn parent_of(&self, id: ExprId) -> Option<ExprId> {
        let p = self.parent[id.0];
        (p < MULTI_PARENT).then_some(ExprId(p as usize))
    }

    fn has_multiple_parents(&self, id: ExprId) -> bool {
        self.parent[id.0] == MULTI_PARENT
    }

    /// Where the value of `id` goes: the expression that receives it and its
    /// child that holds it, through one-form `do`s, when each has one parent.
    fn sole_use(&self, program: &Program, id: ExprId) -> Option<(ExprId, ExprId)> {
        let mut child = id;
        loop {
            let parent = self.parent_of(child)?;
            match &program.exprs[parent.0].kind {
                ExprKind::Do(items) if items.len() == 1 => child = parent,
                _ => return Some((parent, child)),
            }
        }
    }

    /// Where the value of `id` goes when it is a function argument with a
    /// callback shape of a core operation call: the call and the argument's
    /// index.
    fn callback_site(&self, program: &Program, id: ExprId) -> Option<(ExprId, usize)> {
        let call = self.parent_of(id)?;
        callback_index(program, call, id).map(|index| (call, index))
    }

    /// Whether a `fn` with this name, if any, has its name read only as the
    /// callee of calls.
    fn name_closed(&self, name: Option<LocalId>) -> bool {
        name.is_none_or(|name| !self.local_escapes[name.0])
    }
}

/// The local functions of a program and the calls of their entries; see
/// "Local functions" in the module documentation.
#[derive(Default)]
struct LocalFunctions {
    /// By `LocalId`: the index in `functions` of the function the local binds,
    /// or `u32::MAX`.
    locals: Vec<u32>,
    functions: Vec<LocalFunction>,
    /// The calls through each function's local or name, with the function's
    /// index and the method the call selects.
    calls: Vec<(ExprId, u32, usize)>,
}

impl LocalFunctions {
    fn new(program: &Program, scan: &Scan) -> Self {
        let mut local = Self {
            locals: Vec::new(),
            functions: Vec::new(),
            calls: Vec::new(),
        };
        for &id_raw in &scan.order {
            let id = ExprId(id_raw as usize);
            let (ExprKind::Let { bindings, .. } | ExprKind::LetFn { bindings, .. }) =
                &program.exprs[id.0].kind
            else {
                continue;
            };
            'binding: for &(binding, init) in bindings {
                let function = crate::application::unwrap_do(program, init);
                let ExprKind::Fn { name, methods } = &program.exprs[function.0].kind else {
                    continue;
                };
                if single(methods)
                    || program.macro_functions.contains(&function)
                    || scan.sole_use(program, function) != Some((id, init))
                {
                    continue;
                }
                let index = u32::try_from(local.functions.len()).expect("fewer than 2^32 locals");
                let start = local.calls.len();
                let mut placements = vec![Placement::Unused; methods.len()];
                for reader in std::iter::once(binding).chain(*name) {
                    if scan.local_escapes[reader.0] || scan.object_captures[reader.0] {
                        local.calls.truncate(start);
                        continue 'binding;
                    }
                    for &call in &scan.local_calls[reader.0] {
                        let ExprKind::Call { args, .. } = &program.exprs[call.0].kind else {
                            unreachable!("a local call")
                        };
                        let Some(method) = method_for(methods, args.len()) else {
                            local.calls.truncate(start);
                            continue 'binding;
                        };
                        placements[method] = Placement::Hoisted;
                        local.calls.push((call, index, method));
                    }
                }
                local.functions.push(LocalFunction {
                    local: binding,
                    function,
                    placements: placements.into(),
                });
            }
        }
        if local.functions.is_empty() {
            return local;
        }
        local.locals = vec![u32::MAX; program.locals.len()];
        for (index, function) in local.functions.iter().enumerate() {
            local.locals[function.local.0] = index as u32;
        }
        local.place(program, scan);
        local
    }

    /// Bind to a `const` next to its function's binding ([`Placement::
    /// Scoped`]) each called method that may read that scope: it holds `js*`
    /// (raw text cannot move to the constant table) or an expression with two
    /// parents (which could see another scope), or reads a local bound outside
    /// it, other than as the callee of a call of a hoisted method.
    fn place(&mut self, program: &Program, scan: &Scan) {
        // The methods of the local functions, numbered in order.
        let mut first = Vec::with_capacity(self.functions.len());
        let mut methods = 0;
        for function in &self.functions {
            first.push(methods);
            methods += function.placements.len();
        }
        let count = program.exprs.len();
        let mut function_of = vec![u32::MAX; count];
        for (index, function) in self.functions.iter().enumerate() {
            function_of[function.function.0] = index as u32;
        }
        let mut walk = Walk {
            target: vec![u32::MAX; count],
            scoped: vec![false; methods],
            callers: vec![Vec::new(); methods],
            depth: vec![0; program.locals.len()],
            frames: Vec::new(),
        };
        for &(call, index, method) in &self.calls {
            walk.target[call.0] = (first[index as usize] + method) as u32;
        }
        enum Task<'p> {
            Visit(ExprId),
            Enter(usize, &'p FnMethod),
            Exit,
        }
        let mut visited = vec![false; count];
        // The functions in preorder, so each walk starts at an outermost one.
        for root in self.functions.iter().map(|function| function.function) {
            if std::mem::replace(&mut visited[root.0], true) {
                continue;
            }
            let mut tasks = vec![Task::Visit(root)];
            while let Some(task) = tasks.pop() {
                let id = match task {
                    Task::Visit(id) => id,
                    Task::Enter(number, method) => {
                        walk.frames.push(number);
                        walk.bind(method.params.iter().chain(&method.rest).copied());
                        continue;
                    }
                    Task::Exit => {
                        walk.frames.pop();
                        continue;
                    }
                };
                let object_methods = match &program.exprs[id.0].kind {
                    ExprKind::Local(local) => {
                        let call = scan.parent_of(id).filter(|call| {
                            matches!(program.exprs[call.0].kind,
                                ExprKind::Call { callee, .. } if callee == id)
                        });
                        walk.read(*local, call);
                        &[][..]
                    }
                    ExprKind::JsTemplate { .. } => {
                        walk.scope_frames();
                        &[]
                    }
                    ExprKind::Let { bindings, .. }
                    | ExprKind::LetFn { bindings, .. }
                    | ExprKind::Loop { bindings, .. } => {
                        walk.bind(bindings.iter().map(|(local, _)| *local));
                        &[]
                    }
                    ExprKind::ThisAs { binding, .. } => {
                        walk.bind([*binding]);
                        &[]
                    }
                    ExprKind::Try { catches, .. } => {
                        walk.bind(catches.iter().map(|catch| catch.binding));
                        &[]
                    }
                    ExprKind::Fn { name, methods } => {
                        walk.bind(*name);
                        let index = function_of[id.0];
                        if index != u32::MAX {
                            // A local function's methods are frames of their own.
                            for (offset, method) in methods.iter().enumerate().rev() {
                                let number = first[index as usize] + offset;
                                if std::mem::replace(&mut visited[method.body.0], true)
                                    || scan.has_multiple_parents(method.body)
                                {
                                    walk.scoped[number] = true;
                                }
                                tasks.extend([
                                    Task::Exit,
                                    Task::Visit(method.body),
                                    Task::Enter(number, method),
                                ]);
                            }
                            continue;
                        }
                        for method in methods {
                            walk.bind(method.params.iter().chain(&method.rest).copied());
                        }
                        &[]
                    }
                    // A `reify` object holds every visible local.
                    ExprKind::Reify {
                        captures, methods, ..
                    } => {
                        for &local in captures {
                            walk.read(local, None);
                        }
                        methods.as_slice()
                    }
                    ExprKind::DefType { methods, .. } | ExprKind::ExtendType { methods, .. } => {
                        methods.as_slice()
                    }
                    _ => &[],
                };
                for (_, method) in object_methods {
                    walk.bind(method.params.iter().chain(&method.rest).copied());
                }
                visit_children(&program.exprs[id.0].kind, |child| {
                    // An expression with two parents is emitted in both places.
                    if scan.has_multiple_parents(child) {
                        walk.scope_frames();
                    }
                    if !std::mem::replace(&mut visited[child.0], true) {
                        tasks.push(Task::Visit(child));
                    }
                });
            }
        }
        // A method that calls a scoped method reads the binding of its entry.
        let Walk {
            mut scoped,
            callers,
            ..
        } = walk;
        let mut pending: Vec<usize> = (0..methods).filter(|&method| scoped[method]).collect();
        while let Some(method) = pending.pop() {
            for &caller in &callers[method] {
                if !std::mem::replace(&mut scoped[caller], true) {
                    pending.push(caller);
                }
            }
        }
        for (function, first) in self.functions.iter_mut().zip(first) {
            for (offset, placement) in function.placements.iter_mut().enumerate() {
                if *placement == Placement::Hoisted && scoped[first + offset] {
                    *placement = Placement::Scoped;
                }
            }
        }
    }
}

/// The state of [`LocalFunctions::place`]'s walk.
struct Walk {
    /// By call: the number of the method it runs, when it names the entry of
    /// a local function's method, or `u32::MAX`.
    target: Vec<u32>,
    /// By method number: the method reads its scope.
    scoped: Vec<bool>,
    /// By method number: the methods that call it from outside its function's
    /// binding, which read that binding if it is scoped.
    callers: Vec<Vec<usize>>,
    /// By `LocalId`: how many frames enclose the local's binding. Locals whose
    /// binding the walk does not see are bound outside every frame.
    depth: Vec<usize>,
    /// The methods of local functions that enclose the expression visited,
    /// innermost last.
    frames: Vec<usize>,
}

impl Walk {
    fn bind(&mut self, locals: impl IntoIterator<Item = LocalId>) {
        for local in locals {
            self.depth[local.0] = self.frames.len();
        }
    }

    /// A read of `local`, as the callee of `call` if any: each frame inside
    /// the local's binding reads it from outside, which only a call of a
    /// hoisted method's entry does without reading the scope.
    fn read(&mut self, local: LocalId, call: Option<ExprId>) {
        let outside = &self.frames[self.depth[local.0].min(self.frames.len())..];
        match call.map(|call| self.target[call.0]) {
            Some(method) if method != u32::MAX => {
                self.callers[method as usize].extend(outside);
            }
            _ => outside.iter().for_each(|&frame| self.scoped[frame] = true),
        }
    }

    /// Every enclosing frame reads its scope.
    fn scope_frames(&mut self) {
        for &frame in &self.frames {
            self.scoped[frame] = true;
        }
    }
}

/// Whether a function with these methods is its one fixed method, with no
/// dispatcher.
fn single(methods: &[FnMethod]) -> bool {
    matches!(methods, [method] if method.rest.is_none())
}

fn methods_of(program: &Program, function: ExprId) -> &[FnMethod] {
    match &program.exprs[function.0].kind {
        ExprKind::Fn { methods, .. } => methods,
        _ => &[],
    }
}

/// The index of `argument` among the arguments of `call` when `call` is a
/// call of a core operation that describes how it calls that argument (a
/// callback shape, `crate::core_operations::Callback`) for its argument
/// count. Inference checks whether the table describes the call: its
/// argument types, and the operation not being replaced.
fn callback_index(program: &Program, call: ExprId, argument: ExprId) -> Option<usize> {
    let ExprKind::Call { callee, args } = &program.exprs[call.0].kind else {
        return None;
    };
    let ExprKind::CoreFn(core) = program.exprs[callee.0].kind else {
        return None;
    };
    let index = args.iter().position(|arg| *arg == argument)?;
    let arity = core.operation().arity(args.len())?;
    arity.callback(index).map(|_| index)
}

/// The method the dispatcher runs for `arguments` arguments, when it calls one
/// with exactly those: the fixed method of that count, else the variadic
/// method when there are at least its fixed parameters. A function with one
/// fixed method has no dispatcher and runs it for every count.
fn method_for(methods: &[FnMethod], arguments: usize) -> Option<usize> {
    if single(methods) {
        return Some(0);
    }
    methods
        .iter()
        .position(|method| method.rest.is_none() && method.params.len() == arguments)
        .or_else(|| {
            methods
                .iter()
                .position(|method| method.rest.is_some() && method.params.len() <= arguments)
        })
}

/// The method a call with `arguments` arguments runs, through the dispatcher
/// or directly: the fixed method of that count, else the variadic method when
/// it is the sole method (fewer arguments than its fixed parameters are
/// `undefined`) or when `arguments` is at least its fixed parameters. `None`
/// when the call throws. A call that [`method_for`] resolves runs the same
/// method.
pub(crate) fn dispatched_method(methods: &[FnMethod], arguments: usize) -> Option<usize> {
    if single(methods) {
        return Some(0);
    }
    methods
        .iter()
        .position(|method| method.rest.is_none() && method.params.len() == arguments)
        .or_else(|| {
            methods.iter().position(|method| {
                method.rest.is_some() && (methods.len() == 1 || method.params.len() <= arguments)
            })
        })
}

/// Whether the value of `id` is discarded: it is a `do` form other than the
/// last, a `finally` or `with-out-str` body, or the value of a form whose
/// value is discarded (the last `do` form, an `if` branch, a `let`, `loop`,
/// `binding`, `this-as` or `try` body, a `catch` or `case` branch).
fn discarded(
    program: &Program,
    mut id: ExprId,
    parent_of: &impl Fn(ExprId) -> Option<ExprId>,
) -> bool {
    while let Some(parent) = parent_of(id) {
        let passes = match &program.exprs[parent.0].kind {
            ExprKind::Do(items) if items.last() != Some(&id) => return true,
            ExprKind::Do(_) => true,
            ExprKind::WithOutStr(_) => return true,
            ExprKind::Try { finally, .. } if *finally == Some(id) => return true,
            ExprKind::Try { body, catches, .. } => {
                *body == id || catches.iter().any(|catch| catch.body == id)
            }
            ExprKind::Let { body, .. }
            | ExprKind::LetFn { body, .. }
            | ExprKind::Loop { body, .. }
            | ExprKind::Binding { body, .. }
            | ExprKind::ThisAs { body, .. } => *body == id,
            ExprKind::If { yes, no, .. } => *yes == id || *no == id,
            ExprKind::Case {
                branches, default, ..
            } => *default == Some(id) || branches.iter().any(|(_, branch)| *branch == id),
            _ => false,
        };
        if !passes {
            return false;
        }
        id = parent;
    }
    false
}

/// Whether a method may read `this` in raw JavaScript. Only its body
/// matters, so cache one flag per body ID and scan only selected methods.
struct ReceiverCache {
    by_body: Vec<Option<bool>>,
}

impl ReceiverCache {
    fn direct(
        &mut self,
        program: &Program,
        function: ExprId,
        method: usize,
        entry: Option<Entry>,
    ) -> DirectCall {
        let selected = &methods_of(program, function)[method];
        let receiver = *self.by_body[selected.body.0]
            .get_or_insert_with(|| raw_javascript(program, selected.body));
        DirectCall {
            function,
            method,
            entry,
            rest: selected.rest.map(|_| selected.params.len()),
            receiver,
        }
    }
}

/// Whether `body` holds raw JavaScript outside nested functions, which may
/// read the method's `this`.
fn raw_javascript(program: &Program, body: ExprId) -> bool {
    let mut pending = vec![body];
    while let Some(id) = pending.pop() {
        match program.exprs[id.0].kind {
            ExprKind::JsTemplate { .. } => return true,
            ExprKind::Fn { .. } => (),
            _ => visit_children(&program.exprs[id.0].kind, |child| pending.push(child)),
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyzer::{Expr, ExprContext};

    #[test]
    fn receiver_cache_distinguishes_method_bodies_and_stops_at_nested_functions() {
        let source = r#"(fn* ([] (js* "this")) ([x] x) ([x y & more] (fn* [] (js* "this"))))"#;
        let program = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        let function = (0..program.exprs.len())
            .map(ExprId)
            .find(|&id| methods_of(&program, id).len() == 3)
            .unwrap();
        let methods = methods_of(&program, function);
        let mut cache = ReceiverCache {
            by_body: vec![None; program.exprs.len()],
        };

        let nested = cache.direct(&program, function, 2, None);
        assert_eq!(nested.rest, Some(2));
        assert!(!nested.receiver);
        assert_eq!(cache.by_body[methods[0].body.0], None);
        assert!(cache.direct(&program, function, 0, None).receiver);
        assert!(!cache.direct(&program, function, 1, None).receiver);
        assert_eq!(cache.direct(&program, function, 2, None), nested);
    }

    #[test]
    fn parallel_scan_preserves_nested_do_dfs_order() {
        let mut source = String::new();
        for i in 0..450 {
            source.push_str(&format!("(defn f-{i} [x] (+ x {i}))\n"));
        }
        source.push_str("(+ (f-0 1) (f-449 2))\n");
        let mut program = crate::analyze(&source, &crate::parse(&source).unwrap()).unwrap();
        assert!(
            program.exprs.len() >= 4_096,
            "need >= 4096 exprs to exercise parallel scan, got {}",
            program.exprs.len()
        );

        let top_items = match &program.exprs[program.root.0].kind {
            ExprKind::Do(items) => items.clone(),
            _ => panic!("expected top-level Do"),
        };
        let split = top_items.len() / 3;
        let push_do = |program: &mut Program, items: Vec<ExprId>| -> ExprId {
            let id = ExprId(program.exprs.len());
            program.exprs.push(Expr {
                kind: ExprKind::Do(items),
                span: 0..0,
                context: ExprContext::Return,
                source_index: 0,
                compile_half: false,
            });
            id
        };
        // Build nested Do spine with empty Dos at the start, middle, and end.
        let empty_start = push_do(&mut program, Vec::new());
        let left_inner = push_do(&mut program, top_items[..split].to_vec());
        let left_outer = push_do(&mut program, vec![left_inner]);
        let empty_mid = push_do(&mut program, Vec::new());
        let mid_do = push_do(&mut program, top_items[split..2 * split].to_vec());
        let right_do = push_do(&mut program, top_items[2 * split..].to_vec());
        let empty_end = push_do(&mut program, Vec::new());
        program.root = push_do(
            &mut program,
            vec![
                empty_start,
                left_outer,
                empty_mid,
                mid_do,
                right_do,
                empty_end,
            ],
        );

        for mode in [ScanMode::Full, ScanMode::Closed] {
            let serial = Scan::new_serial(&program, &[], mode);
            for slots in [Slots::new(4).unwrap(), Slots::new(8).unwrap()] {
                let parallel = Scan::new_with_slots(&program, &[], mode, slots);
                assert_eq!(
                    parallel.order,
                    serial.order,
                    "DFS order mismatch for mode {mode:?} at slots={}",
                    slots.get()
                );
                assert_eq!(
                    parallel.parent,
                    serial.parent,
                    "parent table mismatch for mode {mode:?} at slots={}",
                    slots.get()
                );
            }
        }
    }

    #[test]
    fn parallel_scan_bounds_scratch_at_large_slot_counts() {
        let large = scan_worker_slots(Slots::new(1024).unwrap(), 1_000_000);
        let per_worker = 2 * 1_000_000usize.div_ceil(64) * std::mem::size_of::<u64>();
        assert!(large.get() < 1024);
        assert!(large.get() >= 8);
        assert!(large.get() * per_worker <= SCAN_MAX_WORKER_SCRATCH_BYTES);

        // Typical 200k-line builds at --jobs 8 keep full worker width.
        assert_eq!(
            scan_worker_slots(Slots::new(8).unwrap(), 1_510_000).get(),
            8
        );
        // Serial stays serial.
        assert_eq!(scan_worker_slots(Slots::ONE, 1_000_000), Slots::ONE);
        // Huge arenas cap down cleanly to at least 1 worker.
        assert_eq!(
            scan_worker_slots(Slots::new(64).unwrap(), 100_000_000),
            Slots::ONE
        );
    }
}
