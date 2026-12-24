//! Conservative, optional application preparation over Rust semantic IR.
//! Compile-time unit emission never enters this boundary.
use crate::analyzer::{
    CoreFnId, Expr, ExprContext, ExprId, ExprKind, GlobalId, JsGlobalId, LocalBinding, LocalId,
    NamedLiteralId, Program,
};
use crate::call_shapes::{CallShapes, FunctionShape};
use crate::compiler_data::CompilerLiteralKind;
use crate::core_operations::{Calls, Purity, Type};
use crate::inference::{Definition, Inference, ProgramFacts, TypeRole};
use crate::program_fragment::visit_children;
use std::collections::{HashMap, HashSet};

#[cfg(test)]
thread_local! {
    static PREPARATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static RETAINS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static SIMPLIFY_CALL_SHAPES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How much whole-program work application preparation does before emission.
/// Levels are ordered: each one includes everything the previous one does.
/// See docs/advanced-optimization.md for the roadmap behind `Advanced`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OptimizationLevel {
    /// Emit every definition and call as analyzed. This output is the
    /// differential oracle that every other level must agree with.
    None,
    /// Conservative preparation: remove discarded definitions with inert
    /// initializers and specialize eager top-level calls. The default.
    #[default]
    Prepare,
    /// Release mode. It accepts the deliberate semantic differences listed
    /// under "Advanced-mode contract" in docs/advanced-optimization.md. So far
    /// it prepares like `Prepare` except that it also removes definitions whose
    /// initializers only call pure core operations, branch, bind locals or
    /// construct program types, and does not treat retained `js*` as an
    /// escape. Emission reads runtime bindings directly and embeds just the
    /// runtime units the program reaches (`crate::runtime_slice`); core
    /// operations the program may replace read through a cell. Types inferred
    /// over the prepared program ([`crate::inference`]) let emission drop
    /// `truth()` and write core operators, typed `=`, `count`, `nth` and record
    /// lookups directly. Calls of the program's own functions name the method
    /// they run ([`crate::call_shapes`]). Constants and dead branches fold
    /// ([`crate::folding`]) and single-use and small pure functions are
    /// inlined ([`crate::inlining`]) before those analyses. Later passes of
    /// that design hook in through [`OptimizationLevel::advanced`].
    Advanced,
}
impl OptimizationLevel {
    /// Every level from weakest to strongest, for differential tests.
    pub const ALL: [Self; 3] = [Self::None, Self::Prepare, Self::Advanced];

    /// The CLI spelling accepted by `--optimize` and [`str::parse`].
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Prepare => "prepare",
            Self::Advanced => "advanced",
        }
    }
    /// Whether the conservative removal and specialization passes run.
    pub fn prepares(self) -> bool {
        self >= Self::Prepare
    }
    /// Whether release-only passes may run. They must preserve results
    /// relative to `None` except under the advanced-mode contract.
    pub fn advanced(self) -> bool {
        self >= Self::Advanced
    }
}
/// `false` is [`OptimizationLevel::None`] and `true` is
/// [`OptimizationLevel::Prepare`], the meaning of the former boolean option.
impl From<bool> for OptimizationLevel {
    fn from(optimize: bool) -> Self {
        if optimize { Self::Prepare } else { Self::None }
    }
}
impl std::fmt::Display for OptimizationLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}
/// An optimization level name other than `none`, `prepare` or `advanced`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownOptimizationLevel(pub String);
impl std::fmt::Display for UnknownOptimizationLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "unknown optimization level {:?}: expected none, prepare or advanced",
            self.0
        )
    }
}
impl std::error::Error for UnknownOptimizationLevel {}
impl std::str::FromStr for OptimizationLevel {
    type Err = UnknownOptimizationLevel;
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|level| level.name() == name)
            .ok_or_else(|| UnknownOptimizationLevel(name.to_owned()))
    }
}

#[derive(Clone, Debug, Default)]
pub struct ApplicationOptions {
    pub optimize: OptimizationLevel,
    /// Keep these runtime binding identities and all their source generations.
    pub exports: Vec<GlobalId>,
    /// Build-time values for the program's `goog-define` Vars, at every level
    /// ([`crate::defines`]). A define that names none of them, or whose value
    /// has another kind than the default, is ignored and listed by
    /// [`PreparedApplication::rejected_defines`].
    pub defines: Vec<crate::defines::Define>,
    /// At `Advanced`, leave every call of a program function a call
    /// ([`crate::inlining`] off; folding still runs), as Closure's
    /// `inlineFunctions` option does: for debugging and profiling with every
    /// stack frame, and for tests of what the passes after it do with
    /// functions.
    pub no_inlining: bool,
    /// At `Advanced`, leave every expression as analysis and inlining make it
    /// ([`crate::folding`] off; inlining and definition removal still run),
    /// as Closure's `foldConstants` option off does: for debugging, and for
    /// tests that compare what the constant pool holds before folding reads
    /// constants away.
    pub no_folding: bool,
    /// At `Advanced`, keep the output readable: the compiler's names
    /// (`g3_1`, `l7`, `k0`, `rt$add`), the runtime as written, with its
    /// comments, and the emitter's layout, as Closure's `--debug` and pretty
    /// printing do; for debugging, and for tests that read the output. Off,
    /// `Advanced` output is terse ([`crate::terse`]; docs/advanced-optimization.md,
    /// Phase 3). CLI: `--pseudo-names`.
    pub pseudo_names: bool,
    /// Any string that changes the build's runtime key and nothing else
    /// (docs/value-layout.md, section 1, "Derivation";
    /// [`crate::runtime_key::RuntimeKey::release`]): two builds of the same
    /// program given different strings keep their values apart on one page,
    /// and two different outputs whose keys collide take one to load side
    /// by side. CLI: `--runtime-key KEY`; light-cljs.edn: `:compiler-options
    /// {:runtime-key "KEY"}`.
    pub runtime_key: Option<String>,
}
impl ApplicationOptions {
    /// Options at `optimize` without explicit exports or defines. Accepts a
    /// level or the former boolean (`false` is `None`, `true` is `Prepare`).
    pub fn new(optimize: impl Into<OptimizationLevel>) -> Self {
        Self {
            optimize: optimize.into(),
            exports: Vec::new(),
            defines: Vec::new(),
            no_inlining: false,
            no_folding: false,
            pseudo_names: false,
            runtime_key: None,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApplicationStats {
    /// Top-level definitions removed, with the `defmethod`s removed with
    /// their multimethod at `Advanced` (light-cljs-1165).
    pub removed_definitions: usize,
    pub specialized_calls: usize,
    pub retained_globals: usize,
    /// `Advanced`: `deftype` and `defrecord` forms whose type nothing
    /// instantiates, emitted as a bare constructor or not at all.
    pub uninstantiated_types: usize,
    /// `Advanced`: method entries of types, `reify` and `extend-type` that no
    /// instance can run.
    pub dropped_methods: usize,
    /// `Advanced`: protocol method calls that read their implementation from
    /// the receiver instead of calling the dispatcher.
    pub devirtualized_calls: usize,
    /// `Advanced`: calls of program functions that name the method they run
    /// and call it directly (`crate::call_shapes`).
    pub direct_calls: usize,
    /// `Advanced`: functions with several methods or rest arguments whose
    /// value never escapes, defined without an `arguments.length` dispatcher:
    /// retained globals and, since light-cljs-228, `let` and `letfn` locals.
    pub dispatchers_removed: usize,
    /// `Advanced`: methods of local functions without a dispatcher that
    /// capture nothing, bound once to a constant table entry instead of at
    /// each evaluation of their scope (light-cljs-228).
    pub hoisted_methods: usize,
    /// `Advanced`: parameters of closed functions whose type, joined over the
    /// arguments of every call (`crate::inference`), is narrower than `any`.
    pub typed_parameters: usize,
    /// `Advanced`: calls replaced with the body of the method they run
    /// (`crate::inlining`).
    pub inlined_calls: usize,
    /// `Advanced`: expressions rewritten by constant folding, including
    /// substituted constants, removed bindings and dead branches
    /// (`crate::folding`).
    pub folded_expressions: usize,
}
/// An owned semantic program plus emission decisions computed entirely in Rust.
/// Repeated emission does not rerun preparation or execute compiler callbacks.
pub struct PreparedApplication {
    level: OptimizationLevel,
    /// `Advanced` without [`ApplicationOptions::pseudo_names`]: terse output.
    terse: bool,
    /// Terse output whose program spells no keyed name in raw JavaScript
    /// but as a member, `x.name$LKEY`: every keyed name is written short
    /// ([`crate::runtime_key::RuntimeKey::shortened`]). Raw text that spells
    /// one in a string or builds one may reach it by its whole name.
    short_names: bool,
    program: Program,
    globals: Vec<bool>,
    calls: HashMap<ExprId, usize>,
    /// `Advanced`: runtime names of the core operations the program assigns.
    replaced_core: Vec<&'static str>,
    /// `Advanced`: the types of the prepared program.
    inference: Option<Inference>,
    /// `Advanced`: protocol method calls that read their implementation from
    /// the receiver's slot, with the slot (`crate::rta`).
    direct_methods: HashMap<ExprId, String>,
    /// `Advanced`: whether the program names `getBasis` (`crate::rta`).
    type_basis: bool,
    /// `Advanced`: the first expression that names `EMPTY`, a static of the
    /// runtime's types (`crate::rta`).
    type_static: Option<ExprId>,
    /// `Advanced`: the flag units of the upstream members and other statics
    /// of the runtime's types that the program names, each with the first
    /// expression naming it (`crate::rta`).
    member_units: Vec<(&'static str, ExprId)>,
    /// `Advanced`: the units that install the record methods whose slots
    /// the program names, each with the first expression naming one
    /// (`crate::rta`).
    record_methods: Vec<(&'static str, ExprId)>,
    /// `Advanced`: the units the core protocol declarations the program names
    /// need, each with the first expression naming one (`crate::rta`).
    protocol_declarations: Vec<(&'static str, ExprId)>,
    /// `Advanced`: the units the members of light.lazy's `Loadable` the
    /// program names need, each with the first expression naming one
    /// (`crate::rta`).
    loadable_members: Vec<(&'static str, ExprId)>,
    /// `Advanced`: the first expression that needs multimethods to keep their
    /// tables in their atoms (`crate::rta`).
    multi_tables: Option<ExprId>,
    /// `Advanced`: whether multimethods keep their tables as arrays, where
    /// only they implement `IMultiFn` (`crate::rta`).
    lean_multi: bool,
    /// `Advanced`: when [`lower_vary_meta`] lowered fixed-arity `vary-meta`
    /// sites (only when `withMeta` is not kept elsewhere), the immutable-local
    /// table (`scan_mutable_locals`) shared with [`crate::emitter`] so gate
    /// and emitter evaluate the exact same non-function target predicate.
    vary_meta_mutable_locals: Option<Vec<bool>>,
    /// `Advanced`: whether reachable code keeps full `filter` or `remove`.
    keeps_full_filter: bool,
    keeps_full_remove: bool,
    /// `Advanced`: `ExprKind::Var` symbol literals whose symbol should be
    /// hoisted into the constant table (repeated scope or shared spelling).
    pooled_var_symbols: HashSet<NamedLiteralId>,
    /// `Advanced`: `ExprKind::Var` expressions targeting an immutable,
    /// already-initialized top-level global or unreplaced core operation,
    /// emitted via `constVar` so invocation and `deref` skip the getter call.
    const_vars: HashSet<ExprId>,
    /// `Advanced`: lookups of constant keys in map literals with constant keys
    /// (or locals bound to them), with the index of the entry each reads
    /// (`crate::folding::entry_lookups`).
    entry_lookups: HashMap<ExprId, usize>,
    repeated_updates: crate::mixed_edit_fusion::RepeatedUpdates,
    /// Argument lists of maximal, straight-line keyword assoc chains.
    keyword_assocs: crate::edit_analysis::KeywordAssocs,
    /// Private conditional map edits, indexed by call site.
    cond_edits: crate::cond_edit_fusion::EditCalls,
    /// `Advanced`: direct calls and dispatcher-free definitions
    /// (`crate::call_shapes`).
    shapes: Option<CallShapes>,
    /// `Advanced`: by expression, the discarded top-level definitions with
    /// inert initializers (`Retained::candidates`), which removal could drop
    /// when unread and a chunked build may therefore move toward their
    /// readers (docs/code-splitting.md, "Items and signatures"), except
    /// those that read a core value that may change (`Retained::pinned`).
    /// Empty below `Advanced`, where every form stays in its namespace.
    movable: Vec<bool>,
    /// Defines of the options that did not apply.
    rejected_defines: Vec<crate::defines::DefineError>,
    /// [`ApplicationOptions::runtime_key`], which the output writer reads.
    runtime_key: Option<String>,
    stats: ApplicationStats,
}
impl PreparedApplication {
    fn emit(
        &self,
        module: bool,
        mapped: bool,
    ) -> (
        String,
        crate::runtime_slice::EmittedRuntime,
        Option<crate::source_map::SourceMapping>,
    ) {
        self.emit_with_slots(module, mapped, crate::scheduler::Slots::ONE)
    }

    fn emit_with_slots(
        &self,
        module: bool,
        mapped: bool,
        slots: crate::scheduler::Slots,
    ) -> (
        String,
        crate::runtime_slice::EmittedRuntime,
        Option<crate::source_map::SourceMapping>,
    ) {
        let (emitted, key, mut runtime, mut mapping) = self.keyed_emission(module, mapped, slots);
        let code = match emitted {
            crate::emitter::EmittedCode::Single(code) => match &mut mapping {
                Some(mapping) => key.apply_mapped(&code, mapping),
                None => key.apply(&code),
            },
            crate::emitter::EmittedCode::Pieces { pieces, .. } => key.apply_pieces(pieces, slots),
        };
        if self.short_names {
            crate::runtime_slice::shortened_bytes(
                &mut runtime.bytes,
                &mut runtime.unit_bytes,
                &key,
            );
        }
        (code, runtime, mapping)
    }

    /// Share the output layout, hash and stem ranking with the property
    /// report, which can skip final substitution and runtime byte accounting.
    fn keyed_emission(
        &self,
        module: bool,
        mapped: bool,
        slots: crate::scheduler::Slots,
    ) -> (
        crate::emitter::EmittedCode,
        crate::runtime_key::RuntimeKey,
        crate::runtime_slice::EmittedRuntime,
        Option<crate::source_map::SourceMapping>,
    ) {
        let (mut emitted, runtime, mapping) = crate::emitter::emit_application_with_slots(
            &self.program,
            self.application(),
            module,
            mapped,
            self.short_names && !mapped,
            slots,
        );
        // The output writer: the build's key for its placeholder
        // (docs/value-layout.md, section 1).
        let key = match &mut emitted {
            crate::emitter::EmittedCode::Single(code) => {
                let key = crate::runtime_key::RuntimeKey::release(
                    [code.as_str()],
                    self.level,
                    self.runtime_key.as_deref(),
                );
                // At `Advanced` without pseudo-names every keyed name is short
                // (docs/value-layout.md, section 1, "Short names at `:advanced`").
                if self.short_names {
                    key.shortened([code.as_str()])
                } else {
                    key
                }
            }
            crate::emitter::EmittedCode::Pieces {
                pieces,
                total_len,
                lkey_counts,
            } => {
                debug_assert!(mapping.is_none());
                let key = crate::runtime_key::RuntimeKey::release_pieces(
                    pieces.iter().map(String::as_str),
                    *total_len,
                    self.level,
                    self.runtime_key.as_deref(),
                );
                if self.short_names {
                    let counts = lkey_counts.take().unwrap_or_else(|| {
                        let jobs: Vec<(u64, &str)> = pieces
                            .iter()
                            .map(|p| (p.len() as u64, p.as_str()))
                            .collect();
                        let per_piece =
                            crate::scheduler::map(slots, jobs, crate::runtime_key::StemCounts::of);
                        let mut merged = crate::runtime_key::StemCounts::default();
                        for c in per_piece {
                            merged.merge(c);
                        }
                        merged
                    });
                    key.shortened_from_counts(counts)
                } else {
                    key
                }
            }
        };
        (emitted, key, runtime, mapping)
    }

    #[cfg(test)]
    pub(crate) fn application_for_test(&self) -> crate::emitter::Application<'_> {
        self.application()
    }
    /// The short names [`PreparedApplication::emit_js`]'s output writes for its
    /// keyed names, each with the whole keyed name it stands for, both with
    /// the output's key ([`crate::runtime_key::RuntimeKey::short_names`]):
    /// what reads a name the program prints as the other levels print it.
    /// Empty where the output writes whole names: below `Advanced` and with
    /// pseudo-names.
    pub fn short_names(&self) -> Vec<(String, String)> {
        if !self.short_names {
            return Vec::new();
        }
        let (_, key, _, _) = self.keyed_emission(false, false, crate::scheduler::Slots::ONE);
        key.short_names()
    }
    /// What preparation decided for emission.
    fn application(&self) -> crate::emitter::Application<'_> {
        let advanced = self.level.advanced();
        crate::emitter::Application {
            globals: &self.globals,
            calls: &self.calls,
            direct: advanced.then_some(self.replaced_core.as_slice()),
            inference: self.inference.as_ref().filter(|_| advanced),
            methods: advanced.then_some(&self.direct_methods),
            entries: advanced.then_some(&self.entry_lookups),
            repeated_updates: advanced.then_some(&self.repeated_updates),
            keyword_assocs: advanced.then_some(&self.keyword_assocs),
            cond_edits: advanced.then_some(&self.cond_edits),
            basis: !advanced || self.type_basis,
            type_static: self.type_static.filter(|_| advanced),
            member_units: if advanced { &self.member_units } else { &[] },
            record_methods: if advanced { &self.record_methods } else { &[] },
            protocol_declarations: if advanced {
                &self.protocol_declarations
            } else {
                &[]
            },
            loadable_members: if advanced {
                &self.loadable_members
            } else {
                &[]
            },
            multi_tables: self.multi_tables.filter(|_| advanced),
            lean_multi: advanced && self.lean_multi,
            vary_meta_mutable_locals: self
                .vary_meta_mutable_locals
                .as_deref()
                .filter(|_| advanced),
            keeps_full_filter: !advanced || self.keeps_full_filter,
            keeps_full_remove: !advanced || self.keeps_full_remove,
            pooled_var_symbols: advanced.then_some(&self.pooled_var_symbols),
            const_vars: advanced.then_some(&self.const_vars),
            shapes: self.shapes.as_ref().filter(|_| advanced),
            terse: self.terse,
        }
    }
    /// One JavaScript expression. At `Advanced` it embeds only the runtime
    /// units the program reaches; see [`PreparedApplication::retention`].
    pub fn emit_js(&self) -> String {
        self.emit(false, false).0
    }
    /// [`PreparedApplication::emit_js`] running on `slots` CPU work slots
    /// (`--jobs N`).
    pub fn emit_js_with_slots(&self, slots: crate::scheduler::Slots) -> String {
        self.emit_with_slots(false, false, slots).0
    }
    /// One ES module for a bundler; see [`crate::emitter::emit_esm`]. Its
    /// runtime is the one [`PreparedApplication::emit_js`] embeds.
    pub fn emit_esm(&self) -> String {
        self.emit(true, false).0
    }
    /// [`PreparedApplication::emit_esm`] running on `slots` CPU work slots
    /// (`--jobs N`).
    pub fn emit_esm_with_slots(&self, slots: crate::scheduler::Slots) -> String {
        self.emit_with_slots(true, false, slots).0
    }
    /// One ES module per chunk of the program's [`crate::chunks::plan`]
    /// (docs/code-splitting.md, "Phase 2"), in plan order: startup first,
    /// with the same explicit exports as [`PreparedApplication::emit_esm`]. A loadable whose target
    /// another chunk holds imports that chunk, `import("./app.editor.js")`,
    /// unless the target has evaluated before the loadable's chunk runs.
    /// A program of one chunk, one without a loadable whose target another
    /// chunk holds, is one file: [`PreparedApplication::emit_esm`]'s.
    /// At `Advanced` definitions move toward their readers and chunks that
    /// would write no code are dropped ([`crate::chunks::plan`]), unless the
    /// program's forms reach reflection: then every form stays in its
    /// namespace's chunk ([`crate::chunks::namespace_plan`]), so a namespace
    /// the program can look up is never split across chunks.
    /// At `Advanced` each chunk embeds the runtime units of its signature
    /// (docs/code-splitting.md, "Phase 3", runtime units).
    pub fn emit_chunks(&self) -> crate::chunks::ChunkedOutput {
        self.emit_chunks_reported().0
    }
    /// [`PreparedApplication::emit_chunks`] running on `slots` CPU work slots
    /// (`--jobs N`).
    pub fn emit_chunks_with_slots(
        &self,
        slots: crate::scheduler::Slots,
    ) -> crate::chunks::ChunkedOutput {
        self.emit_chunks_reported_with_slots(slots).0
    }
    /// [`PreparedApplication::emit_chunks`] and, for an `Advanced` build of
    /// more than one chunk, which runtime units each chunk embeds and why
    /// (`--size-report` with `--out-dir`). Every other build embeds the
    /// runtime [`PreparedApplication::retention`] reports, in startup.
    pub fn emit_chunks_reported(
        &self,
    ) -> (
        crate::chunks::ChunkedOutput,
        Option<crate::ChunkedRetention>,
    ) {
        self.emit_chunks_reported_with_slots(crate::scheduler::Slots::ONE)
    }
    /// [`PreparedApplication::emit_chunks_reported`] running on `slots` CPU
    /// work slots (`--jobs N`).
    pub fn emit_chunks_reported_with_slots(
        &self,
        slots: crate::scheduler::Slots,
    ) -> (
        crate::chunks::ChunkedOutput,
        Option<crate::ChunkedRetention>,
    ) {
        let plan = crate::chunks::plan(&self.program, self);
        if let Some(output) = self.write_chunks_with_slots(&plan, false, slots) {
            return output;
        }
        let plan = crate::chunks::namespace_plan(&self.program, self);
        self.write_chunks_with_slots(&plan, true, slots)
            .expect("a plan that moves no definition is written")
    }
    /// The files of `plan` and their runtimes' report, or `None` when its
    /// forms reach reflection and it moves a definition out of its
    /// namespace's chunk or drops a chunk. `reflective`: the forms are known
    /// to reach reflection.
    fn write_chunks_with_slots(
        &self,
        plan: &crate::chunks::ChunkPlan,
        reflective: bool,
        slots: crate::scheduler::Slots,
    ) -> Option<(
        crate::chunks::ChunkedOutput,
        Option<crate::ChunkedRetention>,
    )> {
        if plan.chunks.len() == 1 {
            let emitted = vec![crate::emitter::EmittedChunk {
                source: self.emit_esm_with_slots(slots),
                imports: Vec::new(),
                runtime: Default::default(),
                constants: Vec::new(),
            }];
            let output = crate::chunks::ChunkedOutput::new(&self.program, plan, emitted);
            return Some((output, None));
        }
        // The constant table and the runtime may add chunks to the plan.
        let (plan, mut emitted) = crate::emitter::emit_chunked_with_slots(
            &self.program,
            self.application(),
            plan,
            reflective,
            slots,
        )?;
        // The chunks of one build share its key, derived from all of them.
        let key = crate::runtime_key::RuntimeKey::release(
            emitted.iter().map(|chunk| chunk.source.as_str()),
            self.level,
            self.runtime_key.as_deref(),
        );
        // And one table of short names, from all of them.
        let key = if self.short_names {
            if slots == crate::scheduler::Slots::ONE {
                key.shortened(emitted.iter().map(|chunk| chunk.source.as_str()))
            } else {
                let jobs: Vec<(u64, &str)> = emitted
                    .iter()
                    .map(|chunk| (chunk.source.len() as u64, chunk.source.as_str()))
                    .collect();
                let counts = crate::scheduler::map(slots, jobs, crate::runtime_key::StemCounts::of);
                let mut merged = crate::runtime_key::StemCounts::default();
                for c in counts {
                    merged.merge(c);
                }
                key.shortened_from_counts(merged)
            }
        } else {
            key
        };
        if slots == crate::scheduler::Slots::ONE {
            for chunk in &mut emitted {
                chunk.source = key.apply(&chunk.source);
                if self.short_names {
                    let runtime = &mut chunk.runtime;
                    crate::runtime_slice::shortened_bytes(
                        &mut runtime.bytes,
                        &mut runtime.unit_bytes,
                        &key,
                    );
                }
            }
        } else {
            let apply_jobs: Vec<(u64, crate::emitter::EmittedChunk)> = emitted
                .into_iter()
                .map(|chunk| (chunk.source.len() as u64, chunk))
                .collect();
            let short_names = self.short_names;
            emitted = crate::scheduler::map(slots, apply_jobs, |mut chunk| {
                chunk.source = key.apply(&chunk.source);
                if short_names {
                    let runtime = &mut chunk.runtime;
                    crate::runtime_slice::shortened_bytes(
                        &mut runtime.bytes,
                        &mut runtime.unit_bytes,
                        &key,
                    );
                }
                chunk
            });
        }
        let report = self.level.advanced().then(|| {
            let chunks = plan
                .chunks
                .iter()
                .zip(&emitted)
                .map(|(chunk, emitted)| crate::runtime_slice::ChunkInput {
                    file: &chunk.name,
                    bytes: emitted.source.len(),
                    runtime: &emitted.runtime,
                    constants: &emitted.constants,
                })
                .collect::<Vec<_>>();
            crate::ChunkedRetention::new(&self.program, self.level, &plan, &chunks)
        });
        let output = crate::chunks::ChunkedOutput::new(&self.program, &plan, emitted);
        Some((output, report))
    }
    /// [`PreparedApplication::emit_js`] (the same text) and its source map,
    /// which [`crate::source_map::SourceMapping::to_json`] writes against
    /// the program's sources.
    pub fn emit_js_mapped(&self) -> (String, crate::source_map::SourceMapping) {
        let (code, _, mapping) = self.emit(false, true);
        (code, mapping.expect("a mapped emission"))
    }
    /// [`PreparedApplication::emit_js_mapped`] running on `slots` CPU work
    /// slots (`--jobs N`).
    pub fn emit_js_mapped_with_slots(
        &self,
        slots: crate::scheduler::Slots,
    ) -> (String, crate::source_map::SourceMapping) {
        let (code, _, mapping) = self.emit_with_slots(false, true, slots);
        (code, mapping.expect("a mapped emission"))
    }
    /// [`PreparedApplication::emit_esm`] (the same text) and its source map.
    pub fn emit_esm_mapped(&self) -> (String, crate::source_map::SourceMapping) {
        let (code, _, mapping) = self.emit(true, true);
        (code, mapping.expect("a mapped emission"))
    }
    /// [`PreparedApplication::emit_esm_mapped`] running on `slots` CPU work
    /// slots (`--jobs N`).
    pub fn emit_esm_mapped_with_slots(
        &self,
        slots: crate::scheduler::Slots,
    ) -> (String, crate::source_map::SourceMapping) {
        let (code, _, mapping) = self.emit_with_slots(true, true, slots);
        (code, mapping.expect("a mapped emission"))
    }
    /// Which runtime units the emitted output embeds, each with its size and
    /// the runtime name and source expression that first demanded it. Below
    /// `Advanced` the output embeds the whole runtime and the report
    /// attributes what it can. `--size-report` prints this table.
    pub fn retention(&self) -> crate::RetentionReport {
        let (_, runtime, _) = self.emit(false, false);
        crate::RetentionReport::new(&self.program, self.level, &runtime)
    }
    pub fn stats(&self) -> &ApplicationStats {
        &self.stats
    }
    /// At `Advanced`, the runtime names of the core operations the program may
    /// replace, sorted: assigned with `set!`, `binding` or `with-redefs`
    /// (directly or through a property) or passed to a `js*` hole, which raw
    /// text could assign. Their reads go through an output-level cell; every
    /// other core operation is read from its unit binding. Empty below
    /// `Advanced`.
    pub fn replaced_core(&self) -> &[&'static str] {
        &self.replaced_core
    }
    /// At `Advanced`, the inferred types of the prepared program (see
    /// [`crate::inference`]), which emission uses to lower truth tests and core
    /// calls. `None` below `Advanced`.
    pub fn inference(&self) -> Option<&Inference> {
        self.inference.as_ref()
    }
    /// At `Advanced`, which calls name their method and which definitions
    /// leave out their dispatcher ([`crate::call_shapes`]). `None` below
    /// `Advanced`.
    pub fn call_shapes(&self) -> Option<&CallShapes> {
        self.shapes.as_ref()
    }
    /// The program this application emits: the analyzed program after
    /// build-time defines, definition removal and call specialization, and at
    /// `Advanced` folding, inlining and rapid type analysis.
    pub fn program(&self) -> &Program {
        &self.program
    }
    /// At `Advanced`, whether `id` is a discarded top-level definition with
    /// an inert initializer, one that removal drops when nothing reads it
    /// (`Retained::candidates`), and that evaluates to the same value
    /// whenever it runs: it reads no dynamic var, settable value or replaced
    /// core value (`Retained::pinned`, light-cljs-363). A chunked build moves
    /// such a definition toward its readers ([`crate::chunks::plan`]). False
    /// below `Advanced`.
    pub fn movable(&self, id: ExprId) -> bool {
        self.movable.get(id.0).copied().unwrap_or(false)
    }
    /// The level this application was prepared at. Level-specific emission
    /// (for example runtime slicing under `Advanced`) reads it here.
    pub fn level(&self) -> OptimizationLevel {
        self.level
    }
    /// The defines of [`ApplicationOptions::defines`] that did not apply: they
    /// name no `goog-define` of the program or give a value of another kind.
    pub fn rejected_defines(&self) -> &[crate::defines::DefineError] {
        &self.rejected_defines
    }
}

/// Preserve the entry result, explicit exports, and ordered observable effects.
/// Only discarded top-level definitions with provably inert initializers are
/// candidates for removal. Unknown calls, throws, metadata tests, declaration
/// bundles and standalone expressions stay in their original execution order.
pub fn prepare_application(program: &Program, options: ApplicationOptions) -> PreparedApplication {
    prepare_owned_application(program.clone(), options)
}

/// [`prepare_application`] of a program the caller no longer needs. At
/// `Advanced` the passes and emission read and rewrite its tables by ID many
/// times over, so the shared chunk trees analysis left are first flattened into
/// one contiguous run of entries each ([`Program::unfreeze`], light-cljs-417).
/// Below `Advanced` the trees' freed leaves from `unfreeze` stay resident and
/// raise peak RSS by ~125–150 MB on 200k builds, so [`Program::flatten_leaves`]
/// replaces the binary trees with a zero-copy flat leaf directory instead
/// (light-cljs-1095).
pub fn prepare_owned_application(
    program: Program,
    options: ApplicationOptions,
) -> PreparedApplication {
    prepare_owned_application_with_slots(program, options, crate::scheduler::Slots::ONE)
}

/// [`prepare_owned_application`] with a work-slot budget for parallel
/// whole-program passes (light-cljs-1098).
pub fn prepare_owned_application_with_slots(
    mut program: Program,
    mut options: ApplicationOptions,
    slots: crate::scheduler::Slots,
) -> PreparedApplication {
    #[cfg(test)]
    PREPARATIONS.with(|count| count.set(count.get() + 1));
    let level = options.optimize;
    if level.advanced() {
        program.unfreeze_with_slots(slots);
    } else {
        program.flatten_leaves();
    }
    let globals = program.globals.len();
    let mut prepared = PreparedApplication {
        level,
        terse: level.advanced() && !options.pseudo_names,
        short_names: level.advanced()
            && !options.pseudo_names
            && program.exprs.iter().all(|expr| match &expr.kind {
                crate::analyzer::ExprKind::JsTemplate { segments, .. } => segments
                    .iter()
                    .all(|segment| crate::runtime_key::keyed_by_member(segment)),
                _ => true,
            }),
        program,
        globals: vec![false; globals],
        calls: HashMap::new(),
        replaced_core: Vec::new(),
        inference: None,
        direct_methods: HashMap::new(),
        entry_lookups: HashMap::new(),
        repeated_updates: HashMap::new(),
        keyword_assocs: HashMap::new(),
        cond_edits: HashMap::new(),
        type_basis: true,
        type_static: None,
        member_units: Vec::new(),
        record_methods: Vec::new(),
        protocol_declarations: Vec::new(),
        loadable_members: Vec::new(),
        multi_tables: None,
        lean_multi: false,
        vary_meta_mutable_locals: None,
        keeps_full_filter: false,
        keeps_full_remove: false,
        pooled_var_symbols: HashSet::new(),
        const_vars: HashSet::new(),
        shapes: None,
        movable: Vec::new(),
        rejected_defines: Vec::new(),
        runtime_key: options.runtime_key.clone(),
        stats: ApplicationStats::default(),
    };
    // Build-time defines replace `goog-define` defaults at every level, as
    // upstream's `:closure-defines` do.
    prepared.rejected_defines = crate::defines::apply(&mut prepared.program, &options.defines);
    // A loadable reads its target only once loaded, so a lazy Var target is a
    // root like an export: kept, with a dispatcher, its arguments unknown.
    options.exports.extend(
        prepared
            .program
            .lazy_targets
            .iter()
            .filter_map(|target| target.global),
    );
    if let Some(module) = &prepared.program.module {
        options.exports.extend_from_slice(&module.exports);
    }
    let mut retained = retain(&mut prepared, &options.exports);
    // Folding and inlining (Phase 2 step 8) alternate with definition removal:
    // folding removes dead branches and the reads in them, inlining the calls
    // of single-use and small pure functions, and removal then drops the
    // definitions nothing reads any more.
    if level.advanced() {
        let mut facts = retained.facts.take().expect("advanced retain builds facts");
        let mut growth = crate::inlining::growth_budget(prepared.program.exprs.len());
        // Discarded definitions leave their bodies in the arena. Remove those
        // before repeated whole-arena scans, keeping the original growth budget.
        if let Some(origins) =
            crate::program_fragment::compact_expressions_with_slots(&mut prepared.program, slots)
        {
            let mut ids = vec![ExprId(usize::MAX); retained.candidates.len()];
            for (new, &old) in origins.iter().enumerate() {
                ids[old] = ExprId(new);
            }
            for (id, _) in &mut retained.top {
                *id = ids[id.0];
            }
            retained.candidates = origins.iter().map(|&id| retained.candidates[id]).collect();
            retained.pinned = origins.iter().map(|&id| retained.pinned[id]).collect();
            // Compaction removes unreachable bodies that `facts` scanned across
            // the whole arena; refresh only if an expression that set a
            // pessimistic flag was actually dropped.
            if facts.any_pessimistic_dropped(&ids) {
                let top_ids: Vec<ExprId> = retained.top.iter().map(|(id, _)| *id).collect();
                facts = ProgramFacts::new_light(&prepared.program, &top_ids);
                facts.discard_tables();
            }
        }
        facts.clear_pessimistic();
        // Literals the program builds at each evaluation stay built, however
        // constant their items become.
        let mut built = crate::folding::built_literals(&prepared.program);
        let mut prev_inlined = 0;
        let mut prev_removed = 0;
        for round in 0..SIMPLIFY_ROUNDS {
            let folded = if options.no_folding {
                0
            } else {
                crate::folding::fold_with_facts_with_slots(
                    &mut prepared.program,
                    &mut built,
                    &facts,
                    slots,
                )
            };
            prepared.stats.folded_expressions += folded;
            if round > 0 && folded == 0 && prev_inlined == 0 && prev_removed == 0 {
                break;
            }
            if folded > 0 || prev_inlined > 0 || prev_removed > 0 {
                // Release prior buffers before building the next retain pass.
                retained.top = Vec::new();
                retained.candidates = Vec::new();
                retained.pinned = Vec::new();
                retained = retain(&mut prepared, &options.exports);
                facts = retained.facts.take().expect("advanced retain builds facts");
                facts.clear_pessimistic();
                prev_removed = retained.removed;
                if round > 0 && folded == 0 && prev_inlined == 0 && prev_removed == 0 {
                    break;
                }
            } else {
                prev_removed = 0;
            }
            if round + 1 == SIMPLIFY_ROUNDS {
                break;
            }
            let (inlined, invalidated_facts) = if options.no_inlining {
                (0, false)
            } else {
                #[cfg(test)]
                SIMPLIFY_CALL_SHAPES.with(|count| count.set(count.get() + 1));
                let shapes = crate::call_shapes::analyze_for_inlining_with_slots(
                    &prepared.program,
                    &options.exports,
                    slots,
                );
                crate::inlining::inline_with_facts_checked_with_slots(
                    &mut prepared.program,
                    &shapes,
                    &mut growth,
                    &mut built,
                    &facts,
                    slots,
                )
            };
            prepared.stats.inlined_calls += inlined;
            prev_inlined = inlined;
            if invalidated_facts {
                let mut top = Vec::new();
                flatten(&prepared.program, prepared.program.root, true, &mut top);
                let top_ids: Vec<ExprId> = top.into_iter().map(|(id, _)| id).collect();
                facts = ProgramFacts::new_light(&prepared.program, &top_ids);
                facts.discard_tables();
                facts.clear_pessimistic();
            }
            if inlined == 0 && folded == 0 {
                break;
            }
        }
        crate::folding::keep_built(&mut prepared.program, &built);
        retained
            .candidates
            .resize(prepared.program.exprs.len(), false);
    }
    let Retained {
        top,
        mut candidates,
        pinned,
        raw,
        removed: _,
        facts: _,
    } = retained;
    if level.prepares() && !raw {
        specialize(&mut prepared, &top);
    }
    if !level.prepares() {
        prepared.globals.fill(true);
    }
    // Release-only passes (docs/advanced-optimization.md, Phases 1-3) run here,
    // after conservative preparation, under `level.advanced()`. So far `Advanced`
    // prepares like `Prepare` except that more initializers are inert (`Inert`)
    // and retained `js*` is not an escape; emission also slices the runtime.
    // Emission reads the runtime directly and keeps a mutable cell for each core
    // operation the program may replace (the scan `Inert` trusts).
    // Type inference (Phase 2 step 3) runs over the prepared program, whose
    // emission lowers truth tests and core calls with it.
    if level.advanced() {
        let top: Vec<ExprId> = top.into_iter().map(|(id, _)| id).collect();
        #[cfg(debug_assertions)]
        {
            let mut check = Vec::new();
            flatten(&prepared.program, prepared.program.root, true, &mut check);
            let check: Vec<ExprId> = check.into_iter().map(|(id, _)| id).collect();
            debug_assert_eq!(top, check);
        }
        let mut facts = ProgramFacts::new(&prepared.program, &top);
        if facts.has_var()
            && (!facts.var_ifn_extended() || !facts.var_deref_extended())
            && lower_literal_var_invocations(&mut prepared.program, &facts, &top)
        {
            candidates.resize(prepared.program.exprs.len(), false);
            facts.extend_exprs_keeping_vary_meta(prepared.program.exprs.len());
        }
        if facts.has_vary_meta()
            && !facts.replaced(CoreFnId::VaryMeta)
            && !facts.replaced(CoreFnId::WithMeta)
            && !facts.replaced(CoreFnId::Meta)
            && let Some(mutable_locals) = lower_vary_meta(&mut prepared.program, &facts)
        {
            prepared.vary_meta_mutable_locals = Some(mutable_locals);
            candidates.resize(prepared.program.exprs.len(), false);
            facts.extend_exprs(prepared.program.exprs.len());
        }
        let assoc_in_rewrote = facts.has_assoc_in()
            && crate::assoc_in_fusion::share_assoc_in_ancestors(&mut prepared.program, &facts) > 0;
        if assoc_in_rewrote {
            candidates.resize(prepared.program.exprs.len(), false);
            facts.extend_exprs_keeping_vary_meta(prepared.program.exprs.len());
        }
        if crate::mixed_edit_fusion::fuse_mixed_map_edits(
            &mut prepared.program,
            &facts,
            &mut prepared.repeated_updates,
        ) > 0
        {
            candidates.resize(prepared.program.exprs.len(), false);
            facts.extend_exprs_keeping_vary_meta(prepared.program.exprs.len());
        }
        prepared.replaced_core = facts.replaced_names();
        // Parameters of closed functions join the arguments of their calls
        // (light-cljs-229). Which functions are closed needs no types, so it is
        // decided here, before inference and over the program that rapid type
        // analysis then rewrites: its removals only drop calls, so the calls
        // found here include every call emission keeps.
        let closed = crate::call_shapes::closed_functions_with_slots(
            &prepared.program,
            &options.exports,
            slots,
        );
        let inference = Inference::new_with_slots(&prepared.program, facts, &closed, slots);
        // The following passes allocate their own per-expression tables.
        drop(closed);
        prepared.stats.typed_parameters = inference.typed_parameters();
        // Rapid type analysis (Phase 2 step 4) drops the methods no instance
        // can run, the types nothing instantiates and the definitions only those
        // read, and devirtualizes calls on receivers of one program type.
        let analysis = crate::rta::analyze_with_slots(
            &prepared.program,
            &inference,
            &candidates,
            &options.exports,
            slots,
        );
        let rewrite = analysis.apply(&mut prepared.program, &mut prepared.globals, &candidates);
        prepared.direct_methods = analysis.direct_calls().clone();
        prepared.type_basis = analysis.names_basis();
        prepared.type_static = analysis.names_type_static();
        prepared.member_units = analysis.named_member_units().to_vec();
        prepared.record_methods = analysis.named_record_methods().to_vec();
        prepared.protocol_declarations = analysis.named_protocol_declarations().to_vec();
        prepared.loadable_members = analysis.named_loadable_members().to_vec();
        prepared.multi_tables = analysis.needs_multi_tables();
        prepared.lean_multi = analysis.lean_multimethods();
        prepared.keeps_full_filter = analysis.keeps_full_filter();
        prepared.keeps_full_remove = analysis.keeps_full_remove();
        drop(analysis);
        prepared.stats.removed_definitions += rewrite.removed_definitions;
        prepared.stats.uninstantiated_types = rewrite.uninstantiated_types;
        prepared.stats.dropped_methods = rewrite.dropped_methods;
        prepared.stats.devirtualized_calls = rewrite.devirtualized_calls;
        // Call shapes (Phase 2 step 5) over the rewritten program: calls of
        // known functions name their method, and functions whose value never
        // escapes are defined without a dispatcher.
        let shapes = crate::call_shapes::analyze_with_slots(
            &prepared.program,
            Some(&inference),
            &options.exports,
            slots,
        );
        prepared.stats.direct_calls = shapes.direct_calls();
        prepared.stats.dispatchers_removed = (0..prepared.program.globals.len())
            .filter(|global| {
                prepared.globals[*global]
                    && matches!(
                        shapes.function(GlobalId(*global)),
                        FunctionShape::Entries {
                            dispatcher: false,
                            ..
                        }
                    )
            })
            .count()
            + shapes.local_functions().len();
        prepared.stats.hoisted_methods = shapes.hoisted_methods();
        prepared.shapes = Some(shapes);
        // Lookups of constant keys in maps with constant keys read their entry
        // (light-cljs-221).
        prepared.entry_lookups =
            crate::folding::entry_lookups_with_slots(&prepared.program, inference.facts(), slots);
        prepared.keyword_assocs =
            crate::edit_analysis::keyword_assocs(&prepared.program, &inference);
        if inference.facts().has_cond_map_edit() || assoc_in_rewrote {
            prepared.cond_edits =
                crate::cond_edit_fusion::analyze(&prepared.program, inference.facts());
        }
        if inference.facts().has_var() {
            prepared.pooled_var_symbols =
                collect_pooled_var_symbols(&prepared.program, &prepared.entry_lookups);
            prepared.const_vars = collect_const_vars(&prepared.program, inference.facts());
        }
        prepared.inference = Some(inference);
        prepared.movable = candidates
            .iter()
            .enumerate()
            .map(|(index, candidate)| *candidate && !pinned.get(index).copied().unwrap_or(false))
            .collect();
    }
    prepared.stats.retained_globals = prepared.globals.iter().filter(|b| **b).count();
    prepared.stats.specialized_calls += prepared.calls.len();
    prepared
}

/// Manifest facts for [`lower_vary_meta`], computed once from the embedded
/// runtime manifest so `apply`-reachability tracks runtime changes directly.
struct VaryMetaManifestInfo {
    /// Indexed by [`CoreFnId::table_row`]: whether calling this core operation
    /// transitively requires `apply`.
    core_reaches_apply: Vec<bool>,
    /// Whether `extend-type Var` (`RootUse::Extend`) reaches `apply`.
    var_extend_reaches_apply: bool,
}

fn vary_meta_manifest_info() -> &'static VaryMetaManifestInfo {
    use std::sync::OnceLock;
    static INFO: OnceLock<VaryMetaManifestInfo> = OnceLock::new();
    INFO.get_or_init(|| {
        use crate::runtime_manifest::{CoreReference, RootUse, RuntimeManifest, UnitId};
        let manifest = RuntimeManifest::embedded();
        let count = manifest.unit_count();
        let apply_unit = manifest.unit_of("apply");

        let mut reaches_apply = vec![false; count];
        if let Some(apply_id) = apply_unit {
            let mut reverse: Vec<Vec<UnitId>> = vec![Vec::new(); count];
            for raw in 0..count {
                let unit = UnitId(raw);
                for &dep in manifest.dependencies(unit) {
                    reverse[dep.0].push(unit);
                }
                for &effect in manifest.attached_effects(unit) {
                    if manifest.conditions(effect).is_empty()
                        && manifest.blockers(effect).is_empty()
                    {
                        reverse[effect.0].push(unit);
                    }
                }
            }
            let mut stack = vec![apply_id];
            reaches_apply[apply_id.0] = true;
            while let Some(id) = stack.pop() {
                for &pred in &reverse[id.0] {
                    if !reaches_apply[pred.0] {
                        reaches_apply[pred.0] = true;
                        stack.push(pred);
                    }
                }
            }
        }

        let mut core_reaches_apply = vec![false; CoreFnId::ALL.len()];
        for core in CoreFnId::ALL {
            let unit = match manifest.core_reference(core.runtime_name()) {
                Some(CoreReference::Binding(b) | CoreReference::Member(b, _)) => {
                    manifest.unit_of(b)
                }
                _ => None,
            };
            if let Some(unit) = unit {
                core_reaches_apply[core.table_row()] = reaches_apply[unit.0];
            }
        }

        let var_extend_reaches_apply =
            manifest
                .unit_of("Var")
                .zip(apply_unit)
                .is_some_and(|(var_unit, apply_id)| {
                    manifest.reached_by_uses(&[(var_unit, RootUse::Extend)])[apply_id.0].is_some()
                });

        VaryMetaManifestInfo {
            core_reaches_apply,
            var_extend_reaches_apply,
        }
    })
}

fn is_bare_collection_expr(program: &Program, id: ExprId) -> bool {
    matches!(
        program.exprs[id.0].kind,
        ExprKind::Vector(_)
            | ExprKind::Map(_)
            | ExprKind::Set(_)
            | ExprKind::List(_)
            | ExprKind::LiteralMap(_)
            | ExprKind::LiteralSet(_)
    )
}

#[inline]
fn local_is_immutable(mutable_locals: &[bool], local: LocalId) -> bool {
    !mutable_locals.get(local.0).copied().unwrap_or(false)
}

/// When `test` is `(implements? IWithMeta local)` (or its negation via `not`),
/// and core protocol slots are runtime-only with neither `implements?` nor
/// `IWithMeta` replaced, no plain JavaScript function (`typeof === "function"`)
/// satisfies `IWithMeta` (a `MetaFnCell` has `typeof === "object"` and
/// `collectionWithMeta` already dispatches it through `kindHooks.withMetaFn`).
/// Returns `(local, negated)` when `local` is immutable in `mutable_locals`.
/// Shared by [`lower_vary_meta`] and [`crate::emitter`] so gate and emitter
/// never drift.
pub(crate) fn implements_with_meta_local(
    program: &Program,
    facts: &ProgramFacts,
    mutable_locals: &[bool],
    mut test: ExprId,
) -> Option<(LocalId, bool)> {
    if !facts.core_slots_runtime_only()
        || facts.replaced(CoreFnId::Implements)
        || facts.replaced(CoreFnId::IWithMeta)
    {
        return None;
    }
    let not_replaced = facts.replaced(CoreFnId::Not);
    let mut negated = false;
    for _ in 0..8 {
        match &program.exprs[test.0].kind {
            ExprKind::BooleanHint(inner)
            | ExprKind::DefinitionTest { value: inner, .. }
            | ExprKind::NamespaceView { value: inner, .. } => test = *inner,
            ExprKind::Do(items) if items.len() == 1 => test = items[0],
            ExprKind::Call { callee, args }
                if args.len() == 1
                    && matches!(
                        program.exprs[callee.0].kind,
                        ExprKind::CoreFn(CoreFnId::Not)
                    )
                    && !not_replaced =>
            {
                negated = !negated;
                test = args[0];
            }
            ExprKind::Call { callee, args }
                if args.len() == 2
                    && matches!(
                        program.exprs[callee.0].kind,
                        ExprKind::CoreFn(CoreFnId::Implements)
                    )
                    && matches!(
                        program.exprs[args[0].0].kind,
                        ExprKind::CoreFn(CoreFnId::IWithMeta)
                    ) =>
            {
                let ExprKind::Local(local) = program.exprs[args[1].0].kind else {
                    return None;
                };
                return local_is_immutable(mutable_locals, local).then_some((local, negated));
            }
            _ => return None,
        }
    }
    None
}

/// Whether `id` is provably not a plain JavaScript function (`typeof !==
/// "function"`), under the immutable-local table `mutable_locals` and the
/// in-scope non-function locals `non_fn_locals`. Shared by [`lower_vary_meta`]
/// and [`crate::emitter`] so every `with-meta` site the gate treats as
/// non-function is guaranteed to emit `collectionWithMeta`.
pub(crate) fn is_non_fn_with_meta_target(
    program: &Program,
    facts: &ProgramFacts,
    mutable_locals: &[bool],
    non_fn_locals: &[LocalId],
    id: ExprId,
    depth: u8,
) -> bool {
    if depth == 0 {
        return false;
    }
    match &program.exprs[id.0].kind {
        ExprKind::Nil
        | ExprKind::Bool(_)
        | ExprKind::Number(_)
        | ExprKind::String(_)
        | ExprKind::Keyword(_)
        | ExprKind::Symbol(_)
        | ExprKind::Vector(_)
        | ExprKind::Map(_)
        | ExprKind::Set(_)
        | ExprKind::List(_)
        | ExprKind::LiteralMap(_)
        | ExprKind::LiteralSet(_)
        | ExprKind::ReaderLiteral { .. }
        | ExprKind::Reify { .. } => true,
        ExprKind::Construct { callee, .. } => matches!(
            program.exprs[callee.0].kind,
            ExprKind::Global(global) if matches!(facts.definition(global), Definition::Type { .. })
        ),
        ExprKind::WithMeta { value, .. } => {
            facts.core_slots_runtime_only()
                && (is_bare_collection_expr(program, *value)
                    || matches!(program.exprs[value.0].kind, ExprKind::Symbol(_))
                    || (!facts.implements_with_meta()
                        && is_non_fn_with_meta_target(
                            program,
                            facts,
                            mutable_locals,
                            non_fn_locals,
                            *value,
                            depth - 1,
                        )))
        }
        ExprKind::Local(local) => {
            local_is_immutable(mutable_locals, *local) && non_fn_locals.contains(local)
        }
        ExprKind::Global(global) => {
            !program.globals[global.0].name.contains('.')
                && match facts.definition(*global) {
                    Definition::Def(def_id) if facts.top_position(def_id).is_some() => {
                        matches!(
                            program.exprs[def_id.0].kind,
                            ExprKind::Def {
                                init: Some(init),
                                ..
                            } if is_non_fn_with_meta_target(
                                program,
                                facts,
                                mutable_locals,
                                &[],
                                init,
                                depth - 1,
                            )
                        )
                    }
                    _ => false,
                }
        }
        ExprKind::Call { callee, args } => match program.exprs[callee.0].kind {
            ExprKind::CoreFn(CoreFnId::VaryMeta) if !args.is_empty() => {
                facts.core_slots_runtime_only()
                    && (is_bare_collection_expr(program, args[0])
                        || (!facts.implements_with_meta()
                            && is_non_fn_with_meta_target(
                                program,
                                facts,
                                mutable_locals,
                                non_fn_locals,
                                args[0],
                                depth - 1,
                            )))
            }
            ExprKind::CoreFn(CoreFnId::WithMeta) if args.len() == 2 => {
                facts.core_slots_runtime_only()
                    && (is_bare_collection_expr(program, args[0])
                        || (!facts.implements_with_meta()
                            && is_non_fn_with_meta_target(
                                program,
                                facts,
                                mutable_locals,
                                non_fn_locals,
                                args[0],
                                depth - 1,
                            )))
            }
            ExprKind::Global(global) => {
                matches!(facts.definition(global), Definition::Type { .. })
            }
            ExprKind::CoreFn(core) if !facts.replaced(core) && facts.core_slots_runtime_only() => {
                match core {
                    CoreFnId::Vector
                    | CoreFnId::List
                    | CoreFnId::HashMap
                    | CoreFnId::ArrayMap
                    | CoreFnId::HashSet
                    | CoreFnId::SortedMap
                    | CoreFnId::SortedSet
                    | CoreFnId::Atom
                    | CoreFnId::Volatile
                    | CoreFnId::Keyword
                    | CoreFnId::Symbol
                    | CoreFnId::Subvec
                    | CoreFnId::Range
                    | CoreFnId::Cons
                    | CoreFnId::ListStar => true,
                    CoreFnId::Vec => !facts.implements_vector() && !facts.implements_transient(),
                    CoreFnId::Set => !facts.implements_set(),
                    _ => false,
                }
            }
            _ => false,
        },
        ExprKind::Do(items) => items.last().is_none_or(|&last| {
            is_non_fn_with_meta_target(
                program,
                facts,
                mutable_locals,
                non_fn_locals,
                last,
                depth - 1,
            )
        }),
        ExprKind::If { yes, no, .. } => {
            is_non_fn_with_meta_target(
                program,
                facts,
                mutable_locals,
                non_fn_locals,
                *yes,
                depth - 1,
            ) && is_non_fn_with_meta_target(
                program,
                facts,
                mutable_locals,
                non_fn_locals,
                *no,
                depth - 1,
            )
        }
        ExprKind::Let { bindings, body } => {
            let mut scoped = non_fn_locals.to_vec();
            for &(local, init) in bindings {
                if local_is_immutable(mutable_locals, local)
                    && is_non_fn_with_meta_target(
                        program,
                        facts,
                        mutable_locals,
                        &scoped,
                        init,
                        depth - 1,
                    )
                {
                    scoped.push(local);
                }
            }
            is_non_fn_with_meta_target(program, facts, mutable_locals, &scoped, *body, depth - 1)
        }
        ExprKind::BooleanHint(value)
        | ExprKind::DefinitionTest { value, .. }
        | ExprKind::NamespaceView { value, .. } => is_non_fn_with_meta_target(
            program,
            facts,
            mutable_locals,
            non_fn_locals,
            *value,
            depth - 1,
        ),
        _ => false,
    }
}

/// Lower fixed-arity `(vary-meta x f a1 ... an)` calls (`args.len()` in `2..=21`)
/// at `Advanced` into single-evaluation `(with-meta x' (f' (meta x') a1' ... an'))`
/// when `vary-meta`, `with-meta`, and `meta` are not replaced, `vary-meta` does
/// not escape as a value (or appear at an unlowered arity), lowering eliminates
/// `withMeta`/`fnWithMeta`/`MetaFnCell` (every `vary-meta` target is statically
/// non-function and no other expression keeps `rt$withMeta`, also eliminating
/// `apply` whenever nothing else reaches `apply`), and per-site expansion stays
/// strictly below the estimated dropped runtime size (`6,000 B` pessimistic
/// budget when `apply` drops, `350 B` when only `withMeta` drops). Returns the
/// shared `mutable_locals` table when at least one site was lowered.
fn lower_vary_meta(program: &mut Program, facts: &ProgramFacts) -> Option<Vec<bool>> {
    const APPLY_DROP_BUDGET: usize = 6_000;
    const WITH_META_DROP_BUDGET: usize = 350;
    const PER_SITE_DIRECT: usize = 12;
    const PER_SITE_KEYWORD: usize = 50;
    const PER_SITE_DYNAMIC: usize = 110;
    const PER_BINDING: usize = 18;

    let manifest_info = vary_meta_manifest_info();
    let fold_bare_meta = facts.core_protocols_intact() && facts.core_slots_runtime_only();
    let mutable_locals = scan_mutable_locals(program);

    struct VaryMetaSite {
        call_id: ExprId,
        x_nil_meta: bool,
        f_is_core: bool,
    }

    enum Step {
        Visit(ExprId),
        PushNonFn(LocalId),
        PopNonFn,
    }

    let mut visited = vec![false; program.exprs.len()];
    let mut stack = vec![Step::Visit(program.root)];
    let mut non_fn_locals: Vec<LocalId> = Vec::new();
    let mut calls: Vec<VaryMetaSite> = Vec::new();
    let mut apply_kept_elsewhere = false;

    while let Some(step) = stack.pop() {
        match step {
            Step::PushNonFn(local) => non_fn_locals.push(local),
            Step::PopNonFn => {
                non_fn_locals.pop();
            }
            Step::Visit(id) => {
                if std::mem::replace(&mut visited[id.0], true) {
                    continue;
                }
                match &program.exprs[id.0].kind {
                    ExprKind::Call { callee, args } => match program.exprs[callee.0].kind {
                        ExprKind::CoreFn(CoreFnId::VaryMeta) => {
                            if !(2..=21).contains(&args.len()) {
                                return None;
                            }
                            let x = args[0];
                            let f = args[1];
                            if !is_non_fn_with_meta_target(
                                program,
                                facts,
                                &mutable_locals,
                                &non_fn_locals,
                                x,
                                4,
                            ) {
                                return None;
                            }
                            let x_nil_meta = fold_bare_meta && is_bare_collection_expr(program, x);
                            let f_is_core = match program.exprs[f.0].kind {
                                ExprKind::CoreFn(core) if !facts.replaced(core) => {
                                    if manifest_info.core_reaches_apply[core.table_row()] {
                                        apply_kept_elsewhere = true;
                                    }
                                    true
                                }
                                _ => false,
                            };
                            calls.push(VaryMetaSite {
                                call_id: id,
                                x_nil_meta,
                                f_is_core,
                            });
                            for &arg in args[2..].iter().rev() {
                                if !visited[arg.0] {
                                    stack.push(Step::Visit(arg));
                                }
                            }
                            if !f_is_core && !visited[f.0] {
                                stack.push(Step::Visit(f));
                            }
                            if !visited[x.0] {
                                stack.push(Step::Visit(x));
                            }
                        }
                        ExprKind::CoreFn(CoreFnId::WithMeta) => {
                            if args.len() != 2
                                || !is_non_fn_with_meta_target(
                                    program,
                                    facts,
                                    &mutable_locals,
                                    &non_fn_locals,
                                    args[0],
                                    4,
                                )
                            {
                                return None;
                            }
                            for &arg in args.iter().rev() {
                                if !visited[arg.0] {
                                    stack.push(Step::Visit(arg));
                                }
                            }
                        }
                        ExprKind::CoreFn(core) => {
                            if manifest_info.core_reaches_apply[core.table_row()] {
                                apply_kept_elsewhere = true;
                            }
                            for &arg in args.iter().rev() {
                                if !visited[arg.0] {
                                    stack.push(Step::Visit(arg));
                                }
                            }
                        }
                        _ => {
                            for &arg in args.iter().rev() {
                                if !visited[arg.0] {
                                    stack.push(Step::Visit(arg));
                                }
                            }
                            if !visited[callee.0] {
                                stack.push(Step::Visit(*callee));
                            }
                        }
                    },
                    ExprKind::CoreFn(core) => {
                        if matches!(*core, CoreFnId::VaryMeta | CoreFnId::WithMeta) {
                            return None;
                        }
                        if manifest_info.core_reaches_apply[core.table_row()] {
                            apply_kept_elsewhere = true;
                        }
                    }
                    ExprKind::If { test, yes, no } => {
                        if let Some((local, negated)) =
                            implements_with_meta_local(program, facts, &mutable_locals, *test)
                        {
                            if negated {
                                stack.push(Step::PopNonFn);
                                stack.push(Step::Visit(*no));
                                stack.push(Step::PushNonFn(local));
                                stack.push(Step::Visit(*yes));
                            } else {
                                stack.push(Step::Visit(*no));
                                stack.push(Step::PopNonFn);
                                stack.push(Step::Visit(*yes));
                                stack.push(Step::PushNonFn(local));
                            }
                        } else {
                            stack.push(Step::Visit(*no));
                            stack.push(Step::Visit(*yes));
                        }
                        stack.push(Step::Visit(*test));
                    }
                    ExprKind::Let { bindings, body } => {
                        let mut pushed = 0usize;
                        let mut non_fn_flags = Vec::with_capacity(bindings.len());
                        for &(local, init) in bindings {
                            let is_nf = local_is_immutable(&mutable_locals, local)
                                && is_non_fn_with_meta_target(
                                    program,
                                    facts,
                                    &mutable_locals,
                                    &non_fn_locals,
                                    init,
                                    4,
                                );
                            non_fn_flags.push(is_nf);
                            if is_nf {
                                non_fn_locals.push(local);
                                pushed += 1;
                            }
                        }
                        non_fn_locals.truncate(non_fn_locals.len() - pushed);
                        for _ in 0..pushed {
                            stack.push(Step::PopNonFn);
                        }
                        stack.push(Step::Visit(*body));
                        for (&(local, init), &is_nf) in
                            bindings.iter().rev().zip(non_fn_flags.iter().rev())
                        {
                            if is_nf {
                                stack.push(Step::PushNonFn(local));
                            }
                            stack.push(Step::Visit(init));
                        }
                    }
                    ExprKind::Var { .. } => {
                        apply_kept_elsewhere = true;
                        visit_children(&program.exprs[id.0].kind, |child| {
                            if !visited[child.0] {
                                stack.push(Step::Visit(child));
                            }
                        });
                    }
                    ExprKind::Def { test, .. } => {
                        if test.is_some() {
                            apply_kept_elsewhere = true;
                        }
                        visit_children(&program.exprs[id.0].kind, |child| {
                            if !visited[child.0] {
                                stack.push(Step::Visit(child));
                            }
                        });
                    }
                    ExprKind::ExtendType {
                        target, methods, ..
                    } => {
                        if let ExprKind::CoreFn(core) = program.exprs[target.0].kind {
                            if core == CoreFnId::VarClass && manifest_info.var_extend_reaches_apply
                            {
                                apply_kept_elsewhere = true;
                            }
                        } else if !visited[target.0] {
                            stack.push(Step::Visit(*target));
                        }
                        for (_, method) in methods.iter().rev() {
                            if !visited[method.body.0] {
                                stack.push(Step::Visit(method.body));
                            }
                        }
                    }
                    ExprKind::WithMeta { value, metadata } => {
                        if matches!(
                            program.exprs[value.0].kind,
                            ExprKind::ReaderLiteral {
                                kind: CompilerLiteralKind::JsArray | CompilerLiteralKind::JsObject,
                                ..
                            }
                        ) || !is_non_fn_with_meta_target(
                            program,
                            facts,
                            &mutable_locals,
                            &non_fn_locals,
                            *value,
                            4,
                        ) {
                            return None;
                        }
                        if !visited[metadata.0] {
                            stack.push(Step::Visit(*metadata));
                        }
                        if !visited[value.0] {
                            stack.push(Step::Visit(*value));
                        }
                    }
                    kind => {
                        visit_children(kind, |child| {
                            if !visited[child.0] {
                                stack.push(Step::Visit(child));
                            }
                        });
                    }
                }
            }
        }
    }
    if calls.is_empty() {
        return None;
    }

    let budget = if apply_kept_elsewhere {
        WITH_META_DROP_BUDGET
    } else {
        APPLY_DROP_BUDGET
    };
    if calls.len().saturating_mul(PER_SITE_DIRECT) >= budget {
        return None;
    }

    let top_defined_once = |global: GlobalId| match facts.definition(global) {
        Definition::Def(def_id) => facts.top_position(def_id).is_some(),
        Definition::Type { definition, .. } | Definition::Protocol(definition) => {
            facts.top_position(definition).is_some()
        }
        Definition::Unknown => false,
    };
    let is_top_defn_fn = |program: &Program, global: GlobalId| match facts.definition(global) {
        Definition::Def(def_id) if facts.top_position(def_id).is_some() => matches!(
            program.exprs[def_id.0].kind,
            ExprKind::Def {
                init: Some(init),
                ..
            } if matches!(program.exprs[init.0].kind, ExprKind::Fn { .. })
        ),
        _ => false,
    };
    let is_immutable_operand = |program: &Program, id: ExprId| match program.exprs[id.0].kind {
        ExprKind::Nil
        | ExprKind::Bool(_)
        | ExprKind::Number(_)
        | ExprKind::String(_)
        | ExprKind::Keyword(_)
        | ExprKind::Symbol(_) => true,
        ExprKind::Local(local) => !mutable_locals.get(local.0).copied().unwrap_or(false),
        ExprKind::CoreFn(core) => !facts.replaced(core),
        ExprKind::Global(global) => top_defined_once(global),
        _ => false,
    };
    fn is_pure_extra(
        program: &Program,
        facts: &ProgramFacts,
        mutable_locals: &[bool],
        top_defined_once: &impl Fn(GlobalId) -> bool,
        id: ExprId,
        depth: u8,
    ) -> bool {
        match &program.exprs[id.0].kind {
            ExprKind::Nil
            | ExprKind::Bool(_)
            | ExprKind::Number(_)
            | ExprKind::String(_)
            | ExprKind::Keyword(_)
            | ExprKind::Symbol(_)
            | ExprKind::Fn { .. } => true,
            ExprKind::Local(local) => !mutable_locals.get(local.0).copied().unwrap_or(false),
            ExprKind::CoreFn(core) => !facts.replaced(*core),
            ExprKind::Global(global) => top_defined_once(*global),
            ExprKind::Vector(items)
            | ExprKind::Map(items)
            | ExprKind::Set(items)
            | ExprKind::List(items)
            | ExprKind::LiteralMap(items)
            | ExprKind::LiteralSet(items)
                if depth > 0 =>
            {
                items.iter().all(|&item| {
                    is_pure_extra(
                        program,
                        facts,
                        mutable_locals,
                        top_defined_once,
                        item,
                        depth - 1,
                    )
                })
            }
            _ => false,
        }
    }
    let is_inline_callee = |program: &Program, id: ExprId| match program.exprs[id.0].kind {
        ExprKind::CoreFn(core) => !facts.replaced(core),
        ExprKind::Keyword(_) | ExprKind::Fn { .. } => true,
        ExprKind::Local(local) => !mutable_locals.get(local.0).copied().unwrap_or(false),
        ExprKind::Global(global) => top_defined_once(global),
        _ => false,
    };
    let callee_known_non_null = |program: &Program, id: ExprId| match program.exprs[id.0].kind {
        ExprKind::CoreFn(core) => !facts.replaced(core),
        ExprKind::Keyword(_) | ExprKind::Fn { .. } => true,
        _ => false,
    };

    let mut site_cost = 0usize;
    for site in &calls {
        let ExprKind::Call { args, .. } = &program.exprs[site.call_id.0].kind else {
            unreachable!("collected vary-meta call must remain a Call");
        };
        let x = args[0];
        let f = args[1];
        let extra = &args[2..];

        let f_inline = is_inline_callee(program, f);
        let f_non_null = f_inline && callee_known_non_null(program, f);
        let hoist_extra = |arg: ExprId| {
            !(site.x_nil_meta && f_non_null)
                && !is_pure_extra(program, facts, &mutable_locals, &top_defined_once, arg, 3)
        };
        let extra_bindings = extra.iter().filter(|&&arg| hoist_extra(arg)).count();
        let meta_binding = usize::from(!site.x_nil_meta && !f_non_null);
        let f_binding = usize::from(!f_inline);
        let x_binding = if site.x_nil_meta {
            usize::from((f_binding > 0 || extra_bindings > 0) && !is_immutable_operand(program, x))
        } else {
            usize::from(!is_immutable_operand(program, x))
        };
        let total_bindings = x_binding + f_binding + extra_bindings + meta_binding;
        let base_cost = if site.f_is_core
            || matches!(program.exprs[f.0].kind, ExprKind::Fn { .. })
            || matches!(program.exprs[f.0].kind, ExprKind::Global(g) if is_top_defn_fn(program, g))
        {
            PER_SITE_DIRECT
        } else if matches!(program.exprs[f.0].kind, ExprKind::Keyword(_)) {
            PER_SITE_KEYWORD
        } else {
            PER_SITE_DYNAMIC
        };
        site_cost += base_cost + total_bindings * PER_BINDING;
        if site_cost >= budget {
            return None;
        }
    }

    for site in &calls {
        let (args, span, context, source_index, compile_half) = {
            let expr = &program.exprs[site.call_id.0];
            let ExprKind::Call { args, .. } = &expr.kind else {
                unreachable!("collected vary-meta call must remain a Call");
            };
            (
                args.clone(),
                expr.span.clone(),
                expr.context,
                expr.source_index,
                expr.compile_half,
            )
        };
        let x = args[0];
        let f = args[1];
        let extra = &args[2..];

        let f_inline = is_inline_callee(program, f);
        let f_non_null = f_inline && callee_known_non_null(program, f);
        let hoist_extra = |program: &Program, arg: ExprId| {
            !(site.x_nil_meta && f_non_null)
                && !is_pure_extra(program, facts, &mutable_locals, &top_defined_once, arg, 3)
        };
        let any_later_binding = !f_inline || extra.iter().any(|&arg| hoist_extra(program, arg));

        let mut bindings: Vec<(LocalId, ExprId)> = Vec::new();
        let (x_for_meta, x_for_with_meta) = if site.x_nil_meta && !any_later_binding {
            (None, x)
        } else if is_immutable_operand(program, x) {
            let x_meta = (!site.x_nil_meta).then(|| {
                push_expr(
                    program,
                    program.exprs[x.0].kind.clone(),
                    program.exprs[x.0].span.clone(),
                    ExprContext::Value,
                    program.exprs[x.0].source_index,
                    program.exprs[x.0].compile_half,
                )
            });
            (x_meta, x)
        } else {
            let x_local = push_local(program, "vary_meta_x", span.clone(), source_index);
            bindings.push((x_local, x));
            let x_meta = (!site.x_nil_meta).then(|| {
                push_expr(
                    program,
                    ExprKind::Local(x_local),
                    span.clone(),
                    ExprContext::Value,
                    source_index,
                    compile_half,
                )
            });
            let x_with = push_expr(
                program,
                ExprKind::Local(x_local),
                span.clone(),
                ExprContext::Value,
                source_index,
                compile_half,
            );
            (x_meta, x_with)
        };

        let f_ref = if f_inline {
            f
        } else {
            let f_local = push_local(program, "vary_meta_f", span.clone(), source_index);
            bindings.push((f_local, f));
            push_expr(
                program,
                ExprKind::Local(f_local),
                span.clone(),
                ExprContext::Value,
                source_index,
                compile_half,
            )
        };

        let mut extra_refs = Vec::with_capacity(extra.len());
        for &arg in extra {
            if !hoist_extra(program, arg) {
                extra_refs.push(arg);
            } else {
                let a_local = push_local(program, "vary_meta_a", span.clone(), source_index);
                bindings.push((a_local, arg));
                extra_refs.push(push_expr(
                    program,
                    ExprKind::Local(a_local),
                    span.clone(),
                    ExprContext::Value,
                    source_index,
                    compile_half,
                ));
            }
        }

        let meta_arg = if let Some(x_meta) = x_for_meta {
            let meta_callee = push_expr(
                program,
                ExprKind::CoreFn(CoreFnId::Meta),
                span.clone(),
                ExprContext::Value,
                source_index,
                compile_half,
            );
            let meta_call = push_expr(
                program,
                ExprKind::Call {
                    callee: meta_callee,
                    args: vec![x_meta],
                },
                span.clone(),
                ExprContext::Value,
                source_index,
                compile_half,
            );
            if f_non_null {
                meta_call
            } else {
                // Evaluate `(meta x)` before dereferencing an arbitrary `f` so
                // custom `IMeta` side effects run even if `f` is `nil`/non-callable.
                let m_local = push_local(program, "vary_meta_m", span.clone(), source_index);
                bindings.push((m_local, meta_call));
                push_expr(
                    program,
                    ExprKind::Local(m_local),
                    span.clone(),
                    ExprContext::Value,
                    source_index,
                    compile_half,
                )
            }
        } else {
            push_expr(
                program,
                ExprKind::Nil,
                span.clone(),
                ExprContext::Value,
                source_index,
                compile_half,
            )
        };

        let mut call_args = Vec::with_capacity(1 + extra_refs.len());
        call_args.push(meta_arg);
        call_args.extend(extra_refs);
        let f_call = push_expr(
            program,
            ExprKind::Call {
                callee: f_ref,
                args: call_args,
            },
            span.clone(),
            ExprContext::Value,
            source_index,
            compile_half,
        );

        let with_meta_callee = push_expr(
            program,
            ExprKind::CoreFn(CoreFnId::WithMeta),
            span.clone(),
            ExprContext::Value,
            source_index,
            compile_half,
        );
        let with_meta_kind = ExprKind::Call {
            callee: with_meta_callee,
            args: vec![x_for_with_meta, f_call],
        };
        if bindings.is_empty() {
            program.exprs[site.call_id.0].kind = with_meta_kind;
        } else {
            let body = push_expr(
                program,
                with_meta_kind,
                span,
                context,
                source_index,
                compile_half,
            );
            program.exprs[site.call_id.0].kind = ExprKind::Let { bindings, body };
        }
    }
    Some(mutable_locals)
}

/// Lower non-escaping literal Var invocations (`(#'f ...)`, `(@#'f ...)` /
/// `(deref #'f)`, and `(apply #'f ...)`) at `Advanced` into direct live-binding
/// reads and calls (light-cljs-1228).
///
/// Only runs when [`ProgramFacts`] proves that nothing in the whole program
/// (including code-split / `light.lazy` chunks) extends or patches `Var`,
/// `Object`, `object`, or `default` on `IFn` (or `IDeref` for `deref`), and
/// preserves live-binding reads (`set!`, `with-redefs`, `binding`), argument
/// evaluation order, 21+ argument counts, callable non-function roots
/// (keywords, maps, sets), and unbound/nullish error text.
fn lower_literal_var_invocations(
    program: &mut Program,
    facts: &ProgramFacts,
    top: &[ExprId],
) -> bool {
    let can_lower_ifn = !facts.var_ifn_extended();
    let can_lower_deref = !facts.var_deref_extended() && !facts.replaced(CoreFnId::Deref);
    let can_lower_apply = can_lower_ifn && !facts.replaced(CoreFnId::Apply);
    if !can_lower_ifn && !can_lower_deref {
        return false;
    }

    enum Step {
        Enter(ExprId, usize, bool),
        Exit(ExprId, usize, bool),
    }

    let mut visited = vec![false; program.exprs.len()];
    let mut order: Vec<(ExprId, usize, bool)> = Vec::new();
    let mut stack: Vec<Step> = Vec::new();
    for (top_pos, &root_id) in top.iter().enumerate().rev() {
        stack.push(Step::Enter(root_id, top_pos, false));
    }
    while let Some(step) = stack.pop() {
        match step {
            Step::Enter(id, top_pos, inside_fn) => {
                if visited[id.0] {
                    continue;
                }
                visited[id.0] = true;
                stack.push(Step::Exit(id, top_pos, inside_fn));
                let child_in_fn = inside_fn
                    || matches!(
                        program.exprs[id.0].kind,
                        ExprKind::Fn { .. }
                            | ExprKind::Reify { .. }
                            | ExprKind::DefType { .. }
                            | ExprKind::ExtendType { .. }
                    );
                // Keep non-method children of DefType/ExtendType/Reify at the
                // current `inside_fn` (targets and metadata evaluate eagerly),
                // while method bodies run inside a function.
                match &program.exprs[id.0].kind {
                    ExprKind::ExtendType {
                        target, methods, ..
                    } => {
                        for (_, method) in methods.iter().rev() {
                            stack.push(Step::Enter(method.body, top_pos, true));
                        }
                        stack.push(Step::Enter(*target, top_pos, inside_fn));
                    }
                    ExprKind::Reify {
                        metadata, methods, ..
                    } => {
                        for (_, method) in methods.iter().rev() {
                            stack.push(Step::Enter(method.body, top_pos, true));
                        }
                        if let Some(meta) = metadata {
                            stack.push(Step::Enter(*meta, top_pos, inside_fn));
                        }
                    }
                    kind => {
                        let mut children = Vec::new();
                        visit_children(kind, |child| children.push(child));
                        for child in children.into_iter().rev() {
                            stack.push(Step::Enter(child, top_pos, child_in_fn));
                        }
                    }
                }
            }
            Step::Exit(id, top_pos, inside_fn) => {
                if matches!(program.exprs[id.0].kind, ExprKind::Call { .. }) {
                    order.push((id, top_pos, inside_fn));
                }
            }
        }
    }

    let eligible_var_value = |program: &Program, id: ExprId| -> Option<ExprId> {
        let ExprKind::Var { value, .. } = program.exprs[id.0].kind else {
            return None;
        };
        match program.exprs[value.0].kind {
            ExprKind::Global(g) if !program.globals[g.0].name.contains('.') => Some(value),
            ExprKind::CoreFn(_) | ExprKind::Local(_) => Some(value),
            _ => None,
        }
    };

    let is_fn_init = |program: &Program, mut id: ExprId| -> bool {
        loop {
            match &program.exprs[id.0].kind {
                ExprKind::Fn { .. } => return true,
                ExprKind::Do(items) if items.len() == 1 => id = items[0],
                _ => return false,
            }
        }
    };

    let is_non_nullish_init = |program: &Program, mut id: ExprId| -> bool {
        loop {
            match &program.exprs[id.0].kind {
                ExprKind::Fn { .. }
                | ExprKind::Bool(_)
                | ExprKind::Number(_)
                | ExprKind::String(_)
                | ExprKind::Keyword(_)
                | ExprKind::Symbol(_)
                | ExprKind::List(_)
                | ExprKind::Vector(_)
                | ExprKind::Map(_)
                | ExprKind::LiteralMap(_)
                | ExprKind::Set(_)
                | ExprKind::LiteralSet(_)
                | ExprKind::Reify { .. } => return true,
                ExprKind::Do(items) if items.len() == 1 => id = items[0],
                _ => return false,
            }
        }
    };

    let is_fixed_initialized_fn =
        |program: &Program, value: ExprId, top_pos: usize, inside_fn: bool| -> bool {
            match program.exprs[value.0].kind {
                ExprKind::Global(g) => {
                    if dynamic(program, g) {
                        return false;
                    }
                    let Definition::Def(def_id) = facts.definition(g) else {
                        return false;
                    };
                    let ExprKind::Def {
                        init: Some(init_id),
                        once: false,
                        ..
                    } = program.exprs[def_id.0].kind
                    else {
                        return false;
                    };
                    if !is_fn_init(program, init_id) {
                        return false;
                    }
                    facts.top_position(def_id).is_some_and(|def_pos| {
                        def_pos < top_pos || (def_pos == top_pos && inside_fn)
                    })
                }
                ExprKind::CoreFn(core) => {
                    !facts.replaced(core) && core.operation().value == Type::FN
                }
                _ => false,
            }
        };

    let is_fixed_initialized_non_nullish =
        |program: &Program, value: ExprId, top_pos: usize, inside_fn: bool| -> bool {
            if is_fixed_initialized_fn(program, value, top_pos, inside_fn) {
                return true;
            }
            match program.exprs[value.0].kind {
                ExprKind::Global(g) => {
                    if dynamic(program, g) {
                        return false;
                    }
                    match facts.definition(g) {
                        Definition::Def(def_id) => {
                            let ExprKind::Def {
                                init: Some(init_id),
                                once: false,
                                ..
                            } = program.exprs[def_id.0].kind
                            else {
                                return false;
                            };
                            is_non_nullish_init(program, init_id)
                                && facts
                                    .top_position(def_id)
                                    .is_some_and(|def_pos| def_pos < top_pos)
                        }
                        Definition::Type { definition, .. } | Definition::Protocol(definition) => {
                            facts
                                .top_position(definition)
                                .is_some_and(|def_pos| def_pos < top_pos)
                        }
                        Definition::Unknown => false,
                    }
                }
                ExprKind::CoreFn(core) => {
                    !facts.replaced(core) && !core.operation().value.contains(Type::NIL)
                }
                _ => false,
            }
        };

    // Whether `value` is a sole `Def` of an `ExprKind::Fn` that might not have
    // executed yet at `(top_pos, inside_fn)`. `call_shapes` devirtualizes direct
    // calls to bare `Global(g)` even before `def_id` runs (which would throw
    // `"g is not a function"` instead of `"Cannot read properties of undefined
    // (reading 'call')"`). Binding `fv = value` in a `Let` keeps the call direct
    // via `fv.call(null, ...)` (zero Var allocation, drops `Var` units) while
    // preserving the exact unbound-Var error text when `f` is `undefined`.
    let may_be_uninitialized_fn_def =
        |program: &Program, value: ExprId, top_pos: usize, inside_fn: bool| -> bool {
            let ExprKind::Global(g) = program.exprs[value.0].kind else {
                return false;
            };
            let Definition::Def(def_id) = facts.definition(g) else {
                return false;
            };
            let ExprKind::Def {
                init: Some(init_id),
                ..
            } = program.exprs[def_id.0].kind
            else {
                return false;
            };
            is_fn_init(program, init_id)
                && facts
                    .top_position(def_id)
                    .is_none_or(|def_pos| !(def_pos < top_pos || (def_pos == top_pos && inside_fn)))
        };

    let mut mutable_locals: Option<Vec<bool>> = None;
    let mut is_immutable_arg = |program: &Program, id: ExprId| -> bool {
        match program.exprs[id.0].kind {
            ExprKind::Nil
            | ExprKind::Bool(_)
            | ExprKind::Number(_)
            | ExprKind::String(_)
            | ExprKind::Keyword(_)
            | ExprKind::Symbol(_) => true,
            ExprKind::Local(local) => {
                let table = mutable_locals.get_or_insert_with(|| scan_mutable_locals(program));
                !table.get(local.0).copied().unwrap_or(false)
            }
            _ => false,
        }
    };

    let mut lowered_any = false;
    for (call_id, top_pos, inside_fn) in order {
        let (callee, args, span, context, source_index, compile_half) = {
            let expr = &program.exprs[call_id.0];
            let ExprKind::Call { callee, args } = &expr.kind else {
                continue;
            };
            (
                *callee,
                args.clone(),
                expr.span.clone(),
                expr.context,
                expr.source_index,
                expr.compile_half,
            )
        };

        // 1. `(deref #'f)` / `@#'f` -> `f` (or `(let [fv f] fv)` before `f`'s
        //    top-level `defn` so a parent call `(@#'f ...)` keeps `.call(null, ...)`
        //    and unbound-Var error text instead of devirtualizing to `f(...)`).
        if can_lower_deref
            && args.len() == 1
            && matches!(
                program.exprs[callee.0].kind,
                ExprKind::CoreFn(CoreFnId::Deref)
            )
            && let Some(value) = eligible_var_value(program, args[0])
        {
            if may_be_uninitialized_fn_def(program, value, top_pos, inside_fn) {
                let fv_local = push_local(program, "var_fn", span.clone(), source_index);
                let fv_body = push_expr(
                    program,
                    ExprKind::Local(fv_local),
                    span,
                    context,
                    source_index,
                    compile_half,
                );
                program.exprs[call_id.0].kind = ExprKind::Let {
                    bindings: vec![(fv_local, value)],
                    body: fv_body,
                };
            } else {
                program.exprs[call_id.0].kind = program.exprs[value.0].kind.clone();
            }
            lowered_any = true;
            continue;
        }

        // 2. `(#'f arg0 ... argN)` -> `(f arg0 ... argN)` (evaluating
        //    non-immutable args before reading `f` when `f` may mutate or be
        //    unbound/non-callable, and binding `fv = f` when `f`'s `defn` may
        //    not have run yet).
        if can_lower_ifn && let Some(value) = eligible_var_value(program, callee) {
            let need_local_fn = may_be_uninitialized_fn_def(program, value, top_pos, inside_fn);
            if !need_local_fn
                && (args.is_empty()
                    || is_fixed_initialized_fn(program, value, top_pos, inside_fn)
                    || args.iter().all(|&arg| is_immutable_arg(program, arg)))
            {
                program.exprs[call_id.0].kind = ExprKind::Call {
                    callee: value,
                    args,
                };
            } else {
                let last_non_imm = args
                    .iter()
                    .rposition(|&arg| !is_immutable_arg(program, arg));
                let mut bindings = Vec::new();
                let mut new_args = Vec::with_capacity(args.len());
                for (i, &arg) in args.iter().enumerate() {
                    if last_non_imm.is_some_and(|last| i <= last) && !is_immutable_arg(program, arg)
                    {
                        let tmp = push_local(program, "var_arg", span.clone(), source_index);
                        bindings.push((tmp, arg));
                        new_args.push(push_expr(
                            program,
                            ExprKind::Local(tmp),
                            span.clone(),
                            ExprContext::Value,
                            source_index,
                            compile_half,
                        ));
                    } else {
                        new_args.push(arg);
                    }
                }
                let call_callee = if need_local_fn {
                    let fv_local = push_local(program, "var_fn", span.clone(), source_index);
                    bindings.push((fv_local, value));
                    push_expr(
                        program,
                        ExprKind::Local(fv_local),
                        span.clone(),
                        ExprContext::Value,
                        source_index,
                        compile_half,
                    )
                } else {
                    value
                };
                let call_expr = push_expr(
                    program,
                    ExprKind::Call {
                        callee: call_callee,
                        args: new_args,
                    },
                    span,
                    context,
                    source_index,
                    compile_half,
                );
                program.exprs[call_id.0].kind = ExprKind::Let {
                    bindings,
                    body: call_expr,
                };
            }
            lowered_any = true;
            continue;
        }

        // 3. `(apply #'f a0 ... tail)` -> `(apply f a0 ... tail)` (when `f` is
        //    a fixed initialized non-nullish binding), else evaluate args first,
        //    read live `f`, and preserve unbound/nil `reading 'call'` error text.
        if can_lower_apply
            && args.len() >= 2
            && matches!(
                program.exprs[callee.0].kind,
                ExprKind::CoreFn(CoreFnId::Apply)
            )
            && let Some(value) = eligible_var_value(program, args[0])
        {
            if is_fixed_initialized_non_nullish(program, value, top_pos, inside_fn) {
                let mut new_args = args;
                new_args[0] = value;
                program.exprs[call_id.0].kind = ExprKind::Call {
                    callee,
                    args: new_args,
                };
                lowered_any = true;
            } else if !facts.replaced(CoreFnId::IsSome) && !facts.replaced(CoreFnId::ToArray) {
                let call_args = &args[1..];
                let last_idx = call_args.len() - 1;
                let last_non_imm = call_args
                    .iter()
                    .rposition(|&arg| !is_immutable_arg(program, arg));
                let mut bindings = Vec::new();
                let mut apply_args = Vec::with_capacity(args.len());
                let fv_local = push_local(program, "var_fn", span.clone(), source_index);
                let fv_yes = push_expr(
                    program,
                    ExprKind::Local(fv_local),
                    span.clone(),
                    ExprContext::Value,
                    source_index,
                    compile_half,
                );
                apply_args.push(fv_yes);
                let mut tail_no = None;
                for (i, &arg) in call_args.iter().enumerate() {
                    let bind = last_non_imm.is_some_and(|last| i <= last)
                        && !is_immutable_arg(program, arg);
                    if bind {
                        let tmp = push_local(program, "var_arg", span.clone(), source_index);
                        bindings.push((tmp, arg));
                        apply_args.push(push_expr(
                            program,
                            ExprKind::Local(tmp),
                            span.clone(),
                            ExprContext::Value,
                            source_index,
                            compile_half,
                        ));
                        if i == last_idx {
                            tail_no = Some(push_expr(
                                program,
                                ExprKind::Local(tmp),
                                span.clone(),
                                ExprContext::Value,
                                source_index,
                                compile_half,
                            ));
                        }
                    } else {
                        apply_args.push(arg);
                        if i == last_idx {
                            let arg_kind = program.exprs[arg.0].kind.clone();
                            tail_no = Some(push_expr(
                                program,
                                arg_kind,
                                span.clone(),
                                ExprContext::Value,
                                source_index,
                                compile_half,
                            ));
                        }
                    }
                }
                // Read `value` AFTER all argument bindings have evaluated so
                // argument side effects (`set!`) are visible to the call.
                bindings.push((fv_local, value));

                let is_some_callee = push_expr(
                    program,
                    ExprKind::CoreFn(CoreFnId::IsSome),
                    span.clone(),
                    ExprContext::Value,
                    source_index,
                    compile_half,
                );
                let fv_test = push_expr(
                    program,
                    ExprKind::Local(fv_local),
                    span.clone(),
                    ExprContext::Value,
                    source_index,
                    compile_half,
                );
                let test = push_expr(
                    program,
                    ExprKind::Call {
                        callee: is_some_callee,
                        args: vec![fv_test],
                    },
                    span.clone(),
                    ExprContext::Value,
                    source_index,
                    compile_half,
                );
                let yes = push_expr(
                    program,
                    ExprKind::Call {
                        callee,
                        args: apply_args,
                    },
                    span.clone(),
                    context,
                    source_index,
                    compile_half,
                );
                let to_array_callee = push_expr(
                    program,
                    ExprKind::CoreFn(CoreFnId::ToArray),
                    span.clone(),
                    ExprContext::Value,
                    source_index,
                    compile_half,
                );
                let realize_tail = push_expr(
                    program,
                    ExprKind::Call {
                        callee: to_array_callee,
                        args: vec![tail_no.expect("tail_no set for last arg")],
                    },
                    span.clone(),
                    ExprContext::Discard,
                    source_index,
                    compile_half,
                );
                let fv_no = push_expr(
                    program,
                    ExprKind::Local(fv_local),
                    span.clone(),
                    ExprContext::Value,
                    source_index,
                    compile_half,
                );
                let nil_arg = push_expr(
                    program,
                    ExprKind::Nil,
                    span.clone(),
                    ExprContext::Value,
                    source_index,
                    compile_half,
                );
                let call_nullish = push_expr(
                    program,
                    ExprKind::MethodCall {
                        receiver: fv_no,
                        method: "call".to_owned(),
                        args: vec![nil_arg],
                    },
                    span.clone(),
                    context,
                    source_index,
                    compile_half,
                );
                let no = push_expr(
                    program,
                    ExprKind::Do(vec![realize_tail, call_nullish]),
                    span.clone(),
                    context,
                    source_index,
                    compile_half,
                );
                let if_expr = push_expr(
                    program,
                    ExprKind::If { test, yes, no },
                    span,
                    context,
                    source_index,
                    compile_half,
                );
                program.exprs[call_id.0].kind = ExprKind::Let {
                    bindings,
                    body: if_expr,
                };
                lowered_any = true;
            }
        }
    }

    lowered_any
}

/// Returns the `ExprId`s of `ExprKind::Var` (`definition: true`) sites at
/// `Advanced` whose target is guaranteed immutable and already initialized
/// before the Var expression can execute (no `set!`, `binding`, `with-redefs`,
/// `js*` hole, `^:dynamic`, dynamic/mutable core cell, or dynamic
/// `eval`/`Function`/`load-file`, and for program globals a sole top-level
/// `def`/`deftype`/`defrecord`/`defprotocol` strictly before the Var's
/// enclosing top-level form, or inside a non-calling `def` body's nested `fn`).
/// Such Vars may be built with `constVar(target, sym, meta)` so invocation,
/// `deref`, and `apply` read the root directly without invoking the getter
/// closure.
fn collect_const_vars(program: &Program, facts: &ProgramFacts) -> HashSet<ExprId> {
    let mut const_vars = HashSet::new();
    if facts.has_dynamic_eval() {
        return const_vars;
    }
    // Whether evaluating `id` synchronously (without entering any nested `fn`
    // body) cannot invoke any function or escape a newly constructed `fn`
    // before the enclosing `def` assigns its global.
    let init_cannot_call = |root: ExprId| -> bool {
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            match &program.exprs[id.0].kind {
                ExprKind::Fn { .. }
                | ExprKind::Nil
                | ExprKind::Bool(_)
                | ExprKind::Number(_)
                | ExprKind::String(_)
                | ExprKind::Keyword(_)
                | ExprKind::Symbol(_)
                | ExprKind::Local(_)
                | ExprKind::CoreFn(_) => (),
                ExprKind::DefinitionTest { value, .. } | ExprKind::NamespaceView { value, .. } => {
                    stack.push(*value);
                }
                ExprKind::Do(items) => stack.extend(items.iter().copied()),
                ExprKind::Let { bindings, body } => {
                    for &(_, init) in bindings {
                        stack.push(init);
                    }
                    stack.push(*body);
                }
                ExprKind::SetGlobal { target, value }
                    if matches!(
                        &program.exprs[target.0].kind,
                        ExprKind::Property { receiver, property }
                            if matches!(program.exprs[receiver.0].kind, ExprKind::Local(_))
                                && property == "cljs$lang$test"
                    ) =>
                {
                    stack.push(*value);
                }
                _ => return false,
            }
        }
        true
    };
    let mut top = Vec::new();
    let mut pending = vec![program.root];
    while let Some(id) = pending.pop() {
        match &program.exprs[id.0].kind {
            ExprKind::Do(items) => pending.extend(items.iter().rev().copied()),
            _ => top.push(id),
        }
    }
    let mut visited = vec![false; program.exprs.len()];
    for root_id in top {
        let Some(top_pos) = facts.top_position(root_id) else {
            continue;
        };
        let mut stack = vec![(root_id, false)];
        while let Some((id, inside_fn)) = stack.pop() {
            if std::mem::replace(&mut visited[id.0], true) {
                continue;
            }
            if let ExprKind::Var {
                definition: true,
                value,
                ..
            } = program.exprs[id.0].kind
            {
                let eligible = match program.exprs[value.0].kind {
                    ExprKind::Global(g) => {
                        !program.globals[g.0].name.contains('.')
                            && !dynamic(program, g)
                            && match facts.definition(g) {
                                Definition::Def(def_id) => {
                                    if let ExprKind::Def {
                                        init: Some(init_id),
                                        test,
                                        once: false,
                                        ..
                                    } = program.exprs[def_id.0].kind
                                    {
                                        facts.top_position(def_id).is_some_and(|def_pos| {
                                            def_pos < top_pos
                                                || (def_pos == top_pos
                                                    && inside_fn
                                                    && init_cannot_call(init_id)
                                                    && test.is_none_or(init_cannot_call))
                                        })
                                    } else {
                                        false
                                    }
                                }
                                Definition::Type { definition, .. }
                                | Definition::Protocol(definition) => {
                                    matches!(
                                        program.exprs[definition.0].kind,
                                        ExprKind::DefType { .. } | ExprKind::DefProtocol { .. }
                                    ) && facts
                                        .top_position(definition)
                                        .is_some_and(|def_pos| def_pos < top_pos)
                                }
                                Definition::Unknown => false,
                            }
                    }
                    ExprKind::CoreFn(core) => {
                        let op = core.operation();
                        !facts.replaced(core)
                            && op.value != crate::core_operations::Type::ANY
                            && !op.units.contains(&crate::runtime_manifest::CORE_CELLS)
                    }
                    _ => false,
                };
                if eligible {
                    const_vars.insert(id);
                }
            }
            let child_in_fn = inside_fn
                || matches!(
                    program.exprs[id.0].kind,
                    ExprKind::Fn { .. } | ExprKind::DefType { .. }
                );
            match &program.exprs[id.0].kind {
                ExprKind::ExtendType {
                    target, methods, ..
                } => {
                    for (_, method) in methods {
                        if !visited[method.body.0] {
                            stack.push((method.body, true));
                        }
                    }
                    if !visited[target.0] {
                        stack.push((*target, inside_fn));
                    }
                }
                ExprKind::Reify {
                    metadata, methods, ..
                } => {
                    for (_, method) in methods {
                        if !visited[method.body.0] {
                            stack.push((method.body, true));
                        }
                    }
                    if let Some(meta) = metadata
                        && !visited[meta.0]
                    {
                        stack.push((*meta, inside_fn));
                    }
                }
                kind => {
                    visit_children(kind, |child| {
                        if !visited[child.0] {
                            stack.push((child, child_in_fn));
                        }
                    });
                }
            }
        }
    }
    const_vars
}

/// Returns the `NamedLiteralId`s of `ExprKind::Var` sites whose symbol should
/// be pooled into the `Advanced` constant table:
/// - any `Var` inside a repeatable scope (`fn`, type/protocol method or
///   constructor body, `loop` body, `Var` getter thunk, `def` test, or `js*`
///   template argument), so repeated evaluations reuse one pooled `SymbolCell`;
/// - any `Var` whose `(namespace, name)` spelling appears more than once across
///   emitted `ExprKind::Var` and `ExprKind::Symbol` expressions, so duplicate
///   sites share one entry (shrinking output size and preserving `identical?`
///   with other `#'f` sites and quoted `'ns/f`).
///
/// A single once-evaluated top-level `#'f` whose symbol appears nowhere else
/// stays inline, avoiding constant-table overhead with zero runtime allocation
/// savings or observable difference.
fn collect_pooled_var_symbols(
    program: &Program,
    entry_lookups: &HashMap<ExprId, usize>,
) -> HashSet<NamedLiteralId> {
    type SymbolKey<'a> = (Option<&'a [u16]>, &'a [u16]);
    let mut counts: HashMap<SymbolKey<'_>, (usize, bool)> = HashMap::new();
    let mut var_symbols: Vec<(NamedLiteralId, SymbolKey<'_>)> = Vec::new();
    let mut stack: Vec<(ExprId, bool)> = vec![(program.root, false)];

    let key_of = |lit: NamedLiteralId| -> SymbolKey<'_> {
        let named = &program.named_literals[lit.0];
        (
            named.namespace.map(|s| program.strings[s.0].as_slice()),
            program.strings[named.name.0].as_slice(),
        )
    };

    while let Some((id, repeatable)) = stack.pop() {
        match &program.exprs[id.0].kind {
            ExprKind::Var {
                value,
                symbol,
                metadata,
                ..
            } => {
                let key = key_of(*symbol);
                let entry = counts.entry(key).or_insert((0, false));
                entry.0 += 1;
                entry.1 |= repeatable;
                var_symbols.push((*symbol, key));
                stack.push((*value, true));
                if let Some(meta) = metadata {
                    stack.push((*meta, repeatable));
                }
            }
            ExprKind::Symbol(symbol) => {
                let key = key_of(*symbol);
                counts.entry(key).or_insert((0, false)).0 += 1;
            }
            ExprKind::Fn { methods, .. } => {
                for method in methods {
                    stack.push((method.body, true));
                }
            }
            ExprKind::Loop { bindings, body, .. } => {
                for &(_, init) in bindings {
                    stack.push((init, repeatable));
                }
                stack.push((*body, true));
            }
            ExprKind::DefType {
                methods, layout, ..
            } => {
                for (_, method) in methods {
                    stack.push((method.body, true));
                }
                if let Some(body) = layout.body {
                    stack.push((body, true));
                }
                if let Some(masks) = layout.masks {
                    stack.push((masks, repeatable));
                }
            }
            ExprKind::ExtendType {
                target, methods, ..
            } => {
                stack.push((*target, repeatable));
                for (_, method) in methods {
                    stack.push((method.body, true));
                }
            }
            ExprKind::Reify {
                metadata, methods, ..
            } => {
                if let Some(meta) = metadata {
                    stack.push((*meta, repeatable));
                }
                for (_, method) in methods {
                    stack.push((method.body, true));
                }
            }
            ExprKind::JsTemplate { args, .. } => {
                for &arg in args {
                    stack.push((arg, true));
                }
            }
            ExprKind::Def { init, test, .. } => {
                if let Some(init) = init {
                    stack.push((*init, repeatable));
                }
                if let Some(test) = test {
                    stack.push((*test, true));
                }
            }
            ExprKind::DefinitionTest { value, .. } => {
                stack.push((*value, true));
            }
            ExprKind::Call { callee, args } if entry_lookups.contains_key(&id) => {
                if matches!(program.exprs[callee.0].kind, ExprKind::Local(_)) {
                    stack.push((*callee, repeatable));
                } else if let Some(&map) = args.first() {
                    stack.push((map, repeatable));
                }
            }
            kind => {
                visit_children(kind, |child| stack.push((child, repeatable)));
            }
        }
    }

    var_symbols
        .into_iter()
        .filter(|(_, key)| counts.get(key).is_some_and(|&(n, rep)| n > 1 || rep))
        .map(|(lit, _)| lit)
        .collect()
}

fn push_expr(
    program: &mut Program,
    kind: ExprKind,
    span: crate::Span,
    context: ExprContext,
    source_index: usize,
    compile_half: bool,
) -> ExprId {
    let id = ExprId(program.exprs.len());
    program.exprs.push(Expr {
        kind,
        span,
        context,
        source_index,
        compile_half,
    });
    id
}

fn push_local(
    program: &mut Program,
    name: &str,
    span: crate::Span,
    source_index: usize,
) -> LocalId {
    let id = LocalId(program.locals.len());
    program.locals.push(LocalBinding {
        name: name.to_owned(),
        span,
        source_index,
    });
    id
}

/// Locals whose binding value may be mutated after binding: mutable type
/// fields, `set!`/`binding`/`js*` targets, `reify`/`deftype` captures (which
/// `recur` can reset), and parameters of methods that read `arguments` or `js*`.
fn scan_mutable_locals(program: &Program) -> Vec<bool> {
    let mut mutable = vec![false; program.locals.len()];
    for &local in program.field_bindings.keys() {
        if let Some(slot) = mutable.get_mut(local.0) {
            *slot = true;
        }
    }
    let body_reads_scope = |root: ExprId| -> bool {
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            match &program.exprs[id.0].kind {
                ExprKind::JsArguments
                | ExprKind::CopyArguments(_)
                | ExprKind::JsTemplate { .. } => {
                    return true;
                }
                ExprKind::Fn { .. }
                | ExprKind::Reify { .. }
                | ExprKind::DefType { .. }
                | ExprKind::ExtendType { .. } => (),
                kind => visit_children(kind, |child| stack.push(child)),
            }
        }
        false
    };
    for expr in program.exprs.iter() {
        match &expr.kind {
            ExprKind::SetGlobal { target, .. } => {
                if let ExprKind::Local(local) = program.exprs[target.0].kind {
                    mutable[local.0] = true;
                }
            }
            ExprKind::Binding { bindings, .. } => {
                for (target, _) in bindings {
                    if let ExprKind::Local(local) = program.exprs[target.0].kind {
                        mutable[local.0] = true;
                    }
                }
            }
            ExprKind::JsTemplate { args, .. } => {
                for &arg in args {
                    if let ExprKind::Local(local) = program.exprs[arg.0].kind {
                        mutable[local.0] = true;
                    }
                }
            }
            ExprKind::Fn { methods, .. } => {
                for method in methods {
                    if body_reads_scope(method.body) {
                        for &param in method.params.iter().chain(&method.rest) {
                            mutable[param.0] = true;
                        }
                    }
                }
            }
            ExprKind::Reify {
                captures, methods, ..
            } => {
                for &cap in captures {
                    mutable[cap.0] = true;
                }
                for (_, method) in methods {
                    for &cap in &method.captures {
                        mutable[cap.0] = true;
                    }
                    if body_reads_scope(method.body) {
                        for &param in method.params.iter().chain(&method.rest) {
                            mutable[param.0] = true;
                        }
                    }
                }
            }
            ExprKind::DefType { methods, .. } | ExprKind::ExtendType { methods, .. } => {
                for (_, method) in methods {
                    for &cap in &method.captures {
                        mutable[cap.0] = true;
                    }
                    if body_reads_scope(method.body) {
                        for &param in method.params.iter().chain(&method.rest) {
                            mutable[param.0] = true;
                        }
                    }
                }
            }
            _ => (),
        }
    }
    mutable
}

/// The most rounds of folding, inlining and removal at `Advanced`. A round
/// that inlines nothing ends them; each inlining round is followed by folding
/// and removal.
pub const SIMPLIFY_ROUNDS: usize = 4;

/// What [`retain`] leaves for the passes after it.
struct Retained {
    /// The flattened top-level forms, each with whether it is the result.
    top: Vec<(ExprId, bool)>,
    /// By expression: the discarded top-level definitions with inert
    /// initializers, which may be removed when nothing reads their globals.
    candidates: Vec<bool>,
    /// By expression: the candidates whose initializer reads a core value
    /// that may change while the program runs (`Inert`), which a chunked
    /// build must not evaluate later and so does not move.
    pinned: Vec<bool>,
    /// Below `Advanced`: a retained `js*` made every top-level form a root.
    raw: bool,
    /// Definitions removed by this retain pass.
    removed: usize,
    /// Lightweight post-retain facts at `Advanced`, reused by `folding` and
    /// `inlining` (light-cljs-1098).
    facts: Option<ProgramFacts>,
}

/// Mark the globals the program reads from its roots (every top-level form
/// but discarded definitions with inert initializers, and the definitions of
/// `exports`), and remove the candidate definitions of unread globals.
/// `Advanced` runs it again after folding and inlining.
fn retain(prepared: &mut PreparedApplication, exports: &[GlobalId]) -> Retained {
    #[cfg(test)]
    RETAINS.with(|count| count.set(count.get() + 1));
    let level = prepared.level;
    let program = &prepared.program;
    let mut top = Vec::new();
    flatten(program, program.root, true, &mut top);
    let mut candidates = vec![false; program.exprs.len()];
    let mut definitions = vec![Vec::new(); program.globals.len()];
    let mut pending = Vec::new();
    let mut pinned = vec![false; program.exprs.len()];
    // By global: the top-level `defmethod`s on the multimethod it names that
    // run only once something else reads it (`Inert::method`).
    let mut methods = vec![Vec::new(); program.globals.len()];
    let mut facts = level.advanced().then(|| {
        let top_ids: Vec<ExprId> = top.iter().map(|(id, _)| *id).collect();
        ProgramFacts::new_light(program, &top_ids)
    });
    let mut inert = Inert::new(program, facts.as_ref());
    if let Some(facts) = &mut facts {
        facts.discard_tables();
    }
    for (position, &(id, result)) in top.iter().enumerate() {
        if let ExprKind::Def {
            global, init, test, ..
        } = program.exprs[id.0].kind
        {
            definitions[global.0].push(id);
            let inert_init = match init {
                _ if !level.prepares() || result || test.is_some() => None,
                None => Some((Shape::of_const(Type::NIL, KnownConst::Nil), false)),
                Some(init) => inert.initializer(init, position),
            };
            if let Some((shape, changeable)) = inert_init {
                if init.is_some() {
                    inert.record_scalar_def(id, global, position, shape, changeable);
                }
                candidates[id.0] = true;
                pinned[id.0] = changeable;
                continue;
            }
        }
        if !result
            && let Some(global) = inert.method(id, position)
            && let [definition] = definitions[global.0][..]
            && candidates[definition.0]
            && builds_multimethod(program, definition)
        {
            methods[global.0].push(id);
            continue;
        }
        pending.push(id);
    }
    // A later definition of the multimethod's global would let the methods
    // reach another value; they stay roots then.
    for (global, ids) in methods.iter_mut().enumerate() {
        if definitions[global].len() > 1 {
            pending.append(ids);
        }
    }
    for g in exports {
        if let Some(defs) = definitions.get(g.0) {
            pending.extend(defs);
        }
    }
    let mut visited = vec![false; program.exprs.len()];
    let mut retained = vec![false; program.globals.len()];
    let mut raw = false;
    while let Some(id) = pending.pop() {
        if std::mem::replace(&mut visited[id.0], true) {
            continue;
        }
        crate::edit_analysis_work::record_prep_visit(1);
        // Below `Advanced`, retained raw JS is an application escape: every
        // top-level form becomes a root and nothing is specialized. A discarded
        // function containing JS is inert and must not turn its compile-time
        // uses into roots. `Advanced` treats `js*` as an opaque leaf whose holes
        // are ordinary children: hygiene renames every compiler-bound name away
        // from raw text, which can therefore name only its holes and host
        // globals (Phase 2 step 7 of docs/advanced-optimization.md).
        if !raw
            && !level.advanced()
            && matches!(program.exprs[id.0].kind, ExprKind::JsTemplate { .. })
        {
            raw = true;
            pending.extend(top.iter().map(|(id, _)| *id));
        }
        visit_globals(&program.exprs[id.0].kind, |global| {
            crate::edit_analysis_work::record_prep_use_lookup(1);
            if !std::mem::replace(&mut retained[global.0], true) {
                pending.extend(&definitions[global.0]);
                pending.extend(&methods[global.0]);
            }
        });
        visit_children(&program.exprs[id.0].kind, |child| pending.push(child));
    }
    prepared.globals = retained;
    let mut removed = 0;
    for (index, candidate) in candidates.iter().enumerate() {
        if *candidate && !visited[index] {
            prepared.program.exprs[index].kind = ExprKind::Nil;
            prepared.stats.removed_definitions += 1;
            removed += 1;
        }
    }
    for id in methods.into_iter().flatten() {
        if !visited[id.0] {
            prepared.program.exprs[id.0].kind = ExprKind::Nil;
            prepared.stats.removed_definitions += 1;
            removed += 1;
        }
    }
    // Without compaction, unreachable bodies stay in the arena so `replaced`,
    // `equiv` and `equiv_by_name` cannot change; only `core_protocols` could
    // relax if a removed `def` shared a global with an extended `deftype`.
    if removed > 0
        && let Some(ref existing) = facts
        && !existing.core_protocols_intact()
    {
        let top_ids: Vec<ExprId> = top.iter().map(|(id, _)| *id).collect();
        let mut refreshed = ProgramFacts::new_light(&prepared.program, &top_ids);
        refreshed.discard_tables();
        facts = Some(refreshed);
    }
    Retained {
        top,
        candidates,
        pinned,
        raw,
        removed,
        facts,
    }
}

/// Whether `definition` is a `def` whose initializer is the `new MultiFn`
/// that `defmulti` builds. A candidate's is one `Inert::multimethod` accepted:
/// the multimethod and its fresh tables, which nothing else holds. Any other
/// value, a program type implementing `IMultiFn` among them, may run code or
/// throw when a method is added to it.
fn builds_multimethod(program: &Program, definition: ExprId) -> bool {
    let ExprKind::Def {
        init: Some(init), ..
    } = program.exprs[definition.0].kind
    else {
        return false;
    };
    matches!(&program.exprs[unwrap_do(program, init).0].kind,
        ExprKind::Construct { callee, .. }
            if matches!(program.exprs[callee.0].kind, ExprKind::CoreFn(CoreFnId::MultiFn)))
}

fn flatten(program: &Program, id: ExprId, result: bool, out: &mut Vec<(ExprId, bool)>) {
    if let ExprKind::Do(items) = &program.exprs[id.0].kind {
        for (index, child) in items.iter().enumerate() {
            flatten(program, *child, result && index + 1 == items.len(), out);
        }
    } else {
        out.push((id, result));
    }
}
/// Largest `ArrayBuffer` or typed-array byte size treated as guaranteed
/// allocation-safe in inert initializers (never throws `RangeError` or OOM).
const MAX_INERT_ARRAY_BUFFER_BYTES: usize = 65_536;

/// Maximum nested pure helper call depth during inertness checking.
const MAX_INERT_CALL_DEPTH: usize = 8;

/// Maximum expression evaluations spent inside pure helper calls per top-level
/// initializer, keeping compile time bounded on deep or branching call graphs.
const MAX_INERT_CALL_STEPS: usize = 512;

/// Compile-time scalar constant tracked by [`Inert`] so provably-true `assert`
/// guards, constant `if` tests, and constant typed-array sizes/indices can be
/// decided soundly.
#[derive(Clone, Copy)]
enum KnownConst {
    Nil,
    Bool(bool),
    Number(f64),
}

impl KnownConst {
    fn truthy(self) -> bool {
        match self {
            Self::Nil => false,
            Self::Bool(b) => b,
            Self::Number(_) => true,
        }
    }

    fn to_folding(self) -> crate::folding::Constant {
        match self {
            Self::Nil => crate::folding::Constant::Nil,
            Self::Bool(b) => crate::folding::Constant::Bool(b),
            Self::Number(n) => crate::folding::Constant::Number(n),
        }
    }

    fn from_folding(constant: crate::folding::Constant) -> Option<Self> {
        match constant {
            crate::folding::Constant::Nil => Some(Self::Nil),
            crate::folding::Constant::Bool(b) => Some(Self::Bool(b)),
            crate::folding::Constant::Number(n) => Some(Self::Number(n)),
            _ => None,
        }
    }
}

/// Ownership of a value freshly allocated inside the initializer currently
/// being examined, which has not escaped to external state.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FreshObject {
    None,
    /// A freshly created `fn` literal (writing its `cljs$lang$test` slot
    /// mutates nothing outside this initializer).
    Fn,
    /// A freshly allocated `ArrayBuffer` of exact byte length.
    ArrayBuffer(usize),
    /// A freshly allocated numeric TypedArray of exact element length backed by
    /// a fresh buffer.
    TypedArray(usize),
}

/// What an inert expression evaluates to, as far as the calls that consume it
/// need to know: its type in the core operation lattice, whether it is *plain
/// data* (see `crate::core_operations`), which `dispatch` operations hash,
/// compare and traverse without running program code, for a literal collection
/// the type of its elements, and when known its compile-time scalar constant or
/// local freshness.
#[derive(Clone, Copy)]
struct Shape {
    ty: Type,
    plain: bool,
    elements: Type,
    constant: Option<KnownConst>,
    fresh: FreshObject,
}
impl Shape {
    /// A value of type `ty`, plain when every value of that type is a scalar.
    fn of(ty: Type) -> Self {
        Self {
            ty,
            plain: SCALAR.contains(ty),
            elements: Type::ANY,
            constant: None,
            fresh: FreshObject::None,
        }
    }
    fn of_const(ty: Type, constant: KnownConst) -> Self {
        Self {
            ty,
            plain: SCALAR.contains(ty),
            elements: Type::ANY,
            constant: Some(constant),
            fresh: FreshObject::None,
        }
    }
    fn opaque(ty: Type) -> Self {
        Self {
            ty,
            plain: false,
            elements: Type::ANY,
            constant: None,
            fresh: FreshObject::None,
        }
    }
    fn fresh_fn() -> Self {
        Self {
            ty: Type::FN,
            plain: false,
            elements: Type::ANY,
            constant: None,
            fresh: FreshObject::Fn,
        }
    }
    fn fresh_array_buffer(bytes: usize) -> Self {
        Self {
            ty: Type::HOST,
            plain: false,
            elements: Type::ANY,
            constant: None,
            fresh: FreshObject::ArrayBuffer(bytes),
        }
    }
    fn fresh_typed_array(len: usize) -> Self {
        Self {
            ty: Type::HOST,
            plain: false,
            elements: Type::ANY,
            constant: None,
            fresh: FreshObject::TypedArray(len),
        }
    }
    /// A collection of type `ty` with elements of type `elements`.
    fn collection(ty: Type, plain: bool, elements: Type) -> Self {
        Self {
            ty,
            plain,
            elements,
            constant: None,
            fresh: FreshObject::None,
        }
    }
    fn without_fresh(self) -> Self {
        Self {
            fresh: FreshObject::None,
            ..self
        }
    }
    fn known_truth(self) -> Option<bool> {
        self.constant.map(KnownConst::truthy)
    }
}
const SCALAR: Type = Type::NIL
    .union(Type::BOOLEAN)
    .union(Type::NUMBER)
    .union(Type::STRING)
    .union(Type::KEYWORD)
    .union(Type::SYMBOL);

/// A constructor whose call only stores its arguments: a program type defined
/// once, by a top-level `deftype` or `defrecord` that never gets reassigned,
/// or that type's positional factory (`->T`).
#[derive(Clone, Copy)]
struct Constructor {
    /// Index in the flattened top level of the defining form.
    position: usize,
    factory: bool,
    instance: Type,
}

/// Decides which discarded top-level initializers are inert: evaluating them
/// has no observable effect, cannot throw and runs no program code (outside
/// provably pure, bounded local helpers), so removing an unread definition is
/// unobservable.
///
/// `Prepare` accepts primitive literals, functions, core values, lists and
/// vectors of inert values, and maps and sets with scalar keys. `Advanced`
/// (Phase 2 step 6 of docs/advanced-optimization.md) also accepts local reads,
/// reads of a global that an earlier top-level `def` of a `fn` literal or of
/// an inert immutable scalar defines once and nothing assigns, whose name is
/// no host path (light-cljs-421, light-cljs-1200), standard immutable
/// ECMAScript `Math` and `Number` constant property reads, freshly allocated
/// `ArrayBuffer` and numeric TypedArray construction with provably valid
/// sizes/offsets plus local numeric element reads and writes that do not
/// escape (assuming the host's built-in `Math`, `Number`, `ArrayBuffer`, and
/// TypedArray globals are unmodified), `let`, `if`, `do`, `BooleanHint`, and
/// `assert` with a
/// provably truthy constant condition over inert parts, metadata on inert
/// values through the `with-meta` row, calls of core operations whose row in
/// `src/core_operations.tsv` is `pure` or `allocates` for the argument types
/// and whose arguments run no code (`-` calls, or `dispatch` over plain data),
/// bounded non-recursive calls to earlier top-level single-definition `fn`
/// helpers (and direct `fn` literals) whose body is inert for the argument
/// shapes/constants, element-wise `invoke` calls (`mapv`, `filterv`,
/// `every?`, ...) of a `fn` literal or core operation that is inert on the
/// elements of plain collections, regex literals and `re-pattern` calls on a
/// constant string literal whose JavaScript pattern and inline flags are
/// syntactically proven valid (when `re-pattern` is not replaced,
/// light-cljs-1176), and `new` or `->T` of a [`Constructor`] after its
/// definition. `throws` and `effect` rows stay effectful.
///
/// The core rows hold under the program-wide conditions of the
/// `crate::core_operations` module docs, checked here: a core operation that
/// the program may replace (`set!`, `with-redefs`, or a `js*` hole, which raw
/// text could assign) is not trusted, and when the program extends a core
/// protocol to anything but its own types (`extend-type number`, `default`, a
/// runtime collection, `specify!`), no core call is inert.
///
/// Reading any core value is inert, but at `Advanced` the scan also notes
/// whether an initializer reads one whose value may change while the program
/// runs (light-cljs-363): a dynamic var or settable value (row value `any`,
/// such as `*print-fn*`, which `set-print-fn!` changes without replacing it)
/// or a core value the program replaces. Removing such an unread definition is
/// unobservable, but evaluating it later, in a feature chunk, would read a
/// later value, so it is not movable ([`Retained::pinned`]).
struct Inert<'p> {
    program: &'p Program,
    advanced: bool,
    core_calls: bool,
    equiv_by_name: bool,
    /// Core operations the program may replace, by table row.
    replaced: Vec<bool>,
    constructors: Vec<Option<Constructor>>,
    /// By global: the sole initialized `Def` expression when nothing assigns
    /// the global, it is not `^:dynamic`, and its name is no host path.
    sole_defs: Vec<Option<ExprId>>,
    /// By global: the index in the flattened top level of its sole initialized
    /// definition and its unwrapped `fn` literal expression, when that is a
    /// `def` of a `fn` literal (ignoring bare uninitialized `declare` forms),
    /// nothing assigns it, it is not `^:dynamic`, and its name is no host path.
    functions: Vec<Option<(usize, ExprId)>>,
    /// By global: `(position, shape, changeable)` for earlier top-level
    /// single-definition `def`/`defonce` bindings whose inert initializer
    /// produced an immutable scalar value.
    scalar_globals: Vec<Option<(usize, Shape, bool)>>,
    /// The shape of each active `let` or parameter binding; saved and restored
    /// around every `let` and helper call.
    locals: Vec<Option<Shape>>,
    /// Active `fn` expressions on the current helper call stack (prevents
    /// recursion and caps depth at [`MAX_INERT_CALL_DEPTH`]).
    active_fns: Vec<ExprId>,
    /// Remaining expression steps allowed inside helper calls for the current
    /// top-level form.
    call_steps_left: usize,
    /// Index in the flattened top level of the definition being examined.
    position: usize,
    /// Whether the initializer examined so far read a core value that may
    /// change while the program runs.
    changeable: bool,
}
impl<'p> Inert<'p> {
    fn new(program: &'p Program, facts: Option<&ProgramFacts>) -> Self {
        let mut inert = Self {
            program,
            advanced: facts.is_some(),
            core_calls: false,
            equiv_by_name: false,
            replaced: Vec::new(),
            constructors: Vec::new(),
            sole_defs: Vec::new(),
            functions: Vec::new(),
            scalar_globals: Vec::new(),
            locals: Vec::new(),
            active_fns: Vec::new(),
            call_steps_left: MAX_INERT_CALL_STEPS,
            position: 0,
            changeable: false,
        };
        let Some(facts) = facts else {
            return inert;
        };
        inert.replaced = CoreFnId::ALL
            .into_iter()
            .map(|core| facts.replaced(core))
            .collect();
        inert.equiv_by_name = facts.equiv_by_name();
        inert.locals = vec![None; program.locals.len()];
        inert.constructors = vec![None; program.globals.len()];
        inert.sole_defs = vec![None; program.globals.len()];
        inert.functions = vec![None; program.globals.len()];
        inert.scalar_globals = vec![None; program.globals.len()];
        for global in 0..program.globals.len() {
            let gid = GlobalId(global);
            if let Definition::Def(definition) = facts.definition(gid)
                && !program.globals[global].name.contains('.')
                && !dynamic(program, gid)
            {
                inert.sole_defs[global] = Some(definition);
                if let ExprKind::Def {
                    init: Some(init), ..
                } = program.exprs[definition.0].kind
                {
                    let unwrapped = unwrap_do(program, init);
                    if matches!(program.exprs[unwrapped.0].kind, ExprKind::Fn { .. })
                        && let Some(position) = facts.top_position(definition)
                    {
                        inert.functions[global] = Some((position, unwrapped));
                    }
                }
            }
            if let Definition::Type {
                definition,
                role: role @ (TypeRole::Constructor | TypeRole::Factory),
                record,
                ..
            } = facts.definition(gid)
                && let Some(position) = facts.top_position(definition)
            {
                inert.constructors[global] = Some(Constructor {
                    position,
                    factory: role == TypeRole::Factory,
                    instance: if record { Type::RECORD } else { Type::OBJECT },
                });
            }
        }
        inert.core_calls = facts.core_protocols_intact();
        inert
    }

    /// Record an earlier sole top-level `def`/`defonce` whose inert
    /// initializer produced an immutable scalar, so later top-level
    /// initializers (and pure helpers they call) may read its shape/constant.
    fn record_scalar_def(
        &mut self,
        definition: ExprId,
        global: GlobalId,
        position: usize,
        shape: Shape,
        changeable: bool,
    ) {
        if self.advanced
            && self.sole_defs.get(global.0).copied().flatten() == Some(definition)
            && SCALAR.contains(shape.ty)
        {
            self.scalar_globals[global.0] = Some((position, shape.without_fresh(), changeable));
        }
    }

    /// When the initializer of the definition at `position` in the flattened
    /// top level is inert, returns its [`Shape`] and whether it read a core
    /// value that may change while the program runs (always false below
    /// `Advanced`).
    fn initializer(&mut self, init: ExprId, position: usize) -> Option<(Shape, bool)> {
        self.position = position;
        self.changeable = false;
        self.call_steps_left = MAX_INERT_CALL_STEPS;
        debug_assert!(self.active_fns.is_empty());
        let shape = self.shape(init)?;
        Some((shape, self.changeable))
    }

    /// When the top-level form `id` at `position` in the flattened top level
    /// is a `defmethod` whose evaluation only changes the method table of the
    /// multimethod it adds to (light-cljs-1165), that multimethod's global, so
    /// the form can run only once something else reads the global and be
    /// removed with an unread `defmulti`. That holds at `Advanced` for
    /// `(-add-method g dispatch (fn ...))` of a `-add-method` the program does
    /// not replace, an inert dispatch value that is plain data (adding it
    /// hashes and compares it without running program code) and a `fn`
    /// literal, when `g` is a global whose only definition the caller checks
    /// is an earlier inert `defmulti` ([`builds_multimethod`]).
    fn method(&mut self, id: ExprId, position: usize) -> Option<GlobalId> {
        let program = self.program;
        let ExprKind::Call { callee, args } = &program.exprs[id.0].kind else {
            return None;
        };
        let (ExprKind::CoreFn(CoreFnId::AddMethod), [target, dispatch, method]) =
            (&program.exprs[callee.0].kind, &args[..])
        else {
            return None;
        };
        let ExprKind::Global(global) = program.exprs[target.0].kind else {
            return None;
        };
        if !self.advanced
            || !self.core_calls
            || self.replaced[CoreFnId::AddMethod.table_row()]
            || !matches!(program.exprs[method.0].kind, ExprKind::Fn { .. })
        {
            return None;
        }
        self.position = position;
        self.call_steps_left = MAX_INERT_CALL_STEPS;
        debug_assert!(self.active_fns.is_empty());
        self.shape(*dispatch)?.plain.then_some(global)
    }

    /// The shape of `id` when it is inert.
    fn shape(&mut self, id: ExprId) -> Option<Shape> {
        use ExprKind::*;
        if !self.active_fns.is_empty() {
            if self.call_steps_left == 0 {
                return None;
            }
            self.call_steps_left -= 1;
        }
        let program = self.program;
        Some(match &program.exprs[id.0].kind {
            Nil => Shape::of_const(Type::NIL, KnownConst::Nil),
            Bool(value) => Shape::of_const(Type::BOOLEAN, KnownConst::Bool(*value)),
            Number(value) => Shape::of_const(Type::NUMBER, KnownConst::Number(*value)),
            String(_) => Shape::of(Type::STRING),
            Keyword(_) => Shape::of(Type::KEYWORD),
            Symbol(_) => Shape::of(Type::SYMBOL),
            CoreFn(core) => {
                self.changeable |= self.changes(*core);
                Shape::opaque(core.operation().value)
            }
            LoadableType => Shape::opaque(Type::FN),
            Fn { .. } => Shape::fresh_fn(),
            Do(items) => {
                let mut last = Shape::of_const(Type::NIL, KnownConst::Nil);
                for item in items {
                    last = self.shape(*item)?;
                }
                last
            }
            List(items) | Vector(items) => {
                let (mut plain, mut elements) = (true, Type::NEVER);
                for item in items {
                    let item = self.shape(*item)?;
                    plain &= item.plain;
                    elements = elements.union(item.ty);
                }
                let ty = if matches!(program.exprs[id.0].kind, List(_)) {
                    Type::LIST
                } else {
                    Type::VECTOR
                };
                Shape::collection(ty, plain, elements)
            }
            Map(items) | LiteralMap(items) => {
                let mut plain = true;
                for pair in items.as_chunks::<2>().0 {
                    if !scalar(program, pair[0]) {
                        return None;
                    }
                    plain &= self.shape(pair[1])?.plain;
                }
                // Its elements are map entries.
                Shape::collection(Type::MAP, plain, Type::VECTOR)
            }
            Set(items) | LiteralSet(items) => {
                if !items.iter().all(|id| scalar(program, *id)) {
                    return None;
                }
                let mut elements = Type::NEVER;
                for item in items {
                    elements = elements.union(self.shape(*item)?.ty);
                }
                Shape::collection(Type::SET, true, elements)
            }
            // Non-scalar hashing, reader literals, metadata and unknown operations
            // may throw or dispatch user code and are deliberately not pure here.
            _ if !self.advanced => return None,
            BooleanHint(inner) => {
                let mut shape = self.shape(*inner)?;
                if matches!(shape.constant, Some(KnownConst::Number(n)) if n == 0.0 || n.is_nan()) {
                    shape.constant = None;
                }
                shape
            }
            JsGlobal(js_global) => self.builtin_constant_global(*js_global)?,
            Property { receiver, property } => {
                let JsGlobal(js_global) = program.exprs[receiver.0].kind else {
                    return None;
                };
                let [root] = program.js_globals[js_global.0].path.as_slice() else {
                    return None;
                };
                self.builtin_constant(root, property)?
            }
            // An alias of a function defined once by an earlier top-level `def`
            // of a `fn` literal (light-cljs-421), or an earlier single-def
            // top-level `def`/`defonce` holding an immutable scalar
            // (light-cljs-1200): the read sees that value wherever it runs. A
            // name with a dot is a host path that may have changed.
            Global(global) => {
                if self.functions[global.0].is_some_and(|(at, _)| at < self.position)
                    && !program.globals[global.0].name.contains('.')
                {
                    Shape::opaque(Type::FN)
                } else if let Some((at, shape, changeable)) = self.scalar_globals[global.0]
                    && at < self.position
                {
                    self.changeable |= changeable;
                    shape
                } else {
                    return None;
                }
            }
            Local(local) => self.locals[local.0].unwrap_or(Shape::opaque(Type::ANY)),
            Let { bindings, body } => {
                let mut saved = Vec::with_capacity(bindings.len());
                let mut result = None;
                let mut ok = true;
                for &(local, init) in bindings {
                    match self.shape(init) {
                        Some(shape) => {
                            saved.push((local, self.locals[local.0]));
                            self.locals[local.0] = Some(shape);
                        }
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    result = self.shape(*body);
                }
                for (local, prev) in saved.into_iter().rev() {
                    self.locals[local.0] = prev;
                }
                return result;
            }
            // A definition's `:test` metadata on a fresh `fn` (light-cljs-1161),
            // or a single-index numeric write to a freshly allocated numeric
            // TypedArray (light-cljs-1200): neither escapes or throws.
            SetGlobal { target, value } => match &program.exprs[target.0].kind {
                Property { receiver, property }
                    if &**property == "cljs$lang$test"
                        && matches!(
                            program.exprs[receiver.0].kind,
                            Local(local)
                                if self.locals[local.0]
                                    .is_some_and(|shape| shape.fresh == FreshObject::Fn)
                        ) =>
                {
                    self.shape(*value)?
                }
                JsIndex { receiver, indices } if indices.len() == 1 => {
                    let recv = self.shape(*receiver)?;
                    if !matches!(recv.fresh, FreshObject::TypedArray(_)) {
                        return None;
                    }
                    let index = self.shape(indices[0])?;
                    if index.ty != Type::NUMBER {
                        return None;
                    }
                    let val = self.shape(*value)?;
                    if val.ty != Type::NUMBER {
                        return None;
                    }
                    val.without_fresh()
                }
                _ => return None,
            },
            // Single-index numeric read of a freshly allocated numeric
            // TypedArray: cannot throw or invoke getters; in-bounds integer
            // indices always yield a number, others yield number or undefined.
            JsIndex { receiver, indices } => {
                let [index] = indices.as_slice() else {
                    return None;
                };
                let recv = self.shape(*receiver)?;
                let FreshObject::TypedArray(len) = recv.fresh else {
                    return None;
                };
                let index = self.shape(*index)?;
                if index.ty != Type::NUMBER {
                    return None;
                }
                if matches!(
                    index.constant,
                    Some(KnownConst::Number(k))
                        if k.is_finite() && k >= 0.0 && k.fract() == 0.0 && k < len as f64
                ) {
                    Shape::of(Type::NUMBER)
                } else {
                    Shape::of(Type::NUMBER.union(Type::NIL))
                }
            }
            DefinitionTest { value, .. } => self.shape(*value)?,
            If { test, yes, no } => {
                let test_shape = self.shape(*test)?;
                if let Some(truth) = test_shape.known_truth() {
                    return self.shape(if truth { *yes } else { *no });
                }
                let (yes, no) = (self.shape(*yes)?, self.shape(*no)?);
                Shape::collection(
                    yes.ty.union(no.ty),
                    yes.plain && no.plain,
                    yes.elements.union(no.elements),
                )
            }
            // An `assert` whose condition is provably truthy never evaluates
            // its message, never throws, and yields `nil`.
            Assert { test, .. } => {
                let test_shape = self.shape(*test)?;
                if test_shape.known_truth() == Some(true) {
                    Shape::of_const(Type::NIL, KnownConst::Nil)
                } else {
                    return None;
                }
            }
            WithMeta { value, metadata } => {
                let arguments = [self.shape(*value)?, self.shape(*metadata)?];
                Shape::opaque(self.core_call(CoreFnId::WithMeta, &arguments)?)
            }
            ReaderLiteral {
                kind: CompilerLiteralKind::Regex,
                items,
                ..
            } => self.valid_re_pattern(items)?,
            Call { callee, args } => {
                if let Some((keys, values)) = hash_map_expansion(program, *callee, args) {
                    return self.hash_map(keys, values);
                }
                let arguments = args
                    .iter()
                    .map(|arg| self.shape(*arg))
                    .collect::<Option<Vec<_>>>()?;
                match program.exprs[callee.0].kind {
                    CoreFn(core) => self.core_call_shape(core, args, &arguments)?,
                    Global(global) => {
                        if let Some(instance) = self.construct(global, true) {
                            Shape::opaque(instance)
                        } else if let Some((at, fn_expr)) = self.functions[global.0]
                            && at < self.position
                        {
                            self.invoke_fn(fn_expr, &arguments)?
                        } else {
                            return None;
                        }
                    }
                    Fn { .. } => self.invoke_fn(*callee, &arguments)?,
                    _ => return None,
                }
            }
            Construct { callee, args }
                if matches!(program.exprs[callee.0].kind, CoreFn(CoreFnId::MultiFn)) =>
            {
                self.multimethod(args)?
            }
            Construct { callee, args } => match program.exprs[callee.0].kind {
                Global(global) => {
                    let instance = self.construct(global, false)?;
                    for arg in args {
                        self.shape(*arg)?;
                    }
                    Shape::opaque(instance)
                }
                JsGlobal(js_global) => self.construct_typed_array(js_global, args)?,
                _ => return None,
            },
            _ => return None,
        })
    }

    /// Standard immutable (`writable: false, configurable: false`) ECMAScript
    /// numeric constant property on `Math` or `Number`. Assumes the host's
    /// built-in `Math` and `Number` globals are unmodified at `Advanced`.
    fn builtin_constant(&self, root: &str, property: &str) -> Option<Shape> {
        let known = match root {
            "Math" => matches!(
                property,
                "E" | "LN10" | "LN2" | "LOG2E" | "LOG10E" | "PI" | "SQRT1_2" | "SQRT2"
            ),
            "Number" => matches!(
                property,
                "EPSILON"
                    | "MAX_SAFE_INTEGER"
                    | "MAX_VALUE"
                    | "MIN_SAFE_INTEGER"
                    | "MIN_VALUE"
                    | "NEGATIVE_INFINITY"
                    | "POSITIVE_INFINITY"
                    | "NaN"
            ),
            _ => false,
        };
        known.then_some(Shape::of(Type::NUMBER))
    }

    fn builtin_constant_global(&self, js_global: JsGlobalId) -> Option<Shape> {
        let [root, property] = self.program.js_globals[js_global.0].path.as_slice() else {
            return None;
        };
        self.builtin_constant(root, property)
    }

    /// Fresh `ArrayBuffer` or numeric TypedArray construction with provably
    /// valid constant sizes/offsets. Assumes the host's built-in `ArrayBuffer`
    /// and TypedArray constructors are unmodified at `Advanced`.
    fn construct_typed_array(&mut self, js_global: JsGlobalId, args: &[ExprId]) -> Option<Shape> {
        let [name] = self.program.js_globals[js_global.0].path.as_slice() else {
            return None;
        };
        let non_neg_int = |shape: Shape, max: usize| -> Option<usize> {
            let Some(KnownConst::Number(n)) = shape.constant else {
                return None;
            };
            (n.is_finite() && n >= 0.0 && n.fract() == 0.0 && n <= max as f64).then_some(n as usize)
        };
        if name == "ArrayBuffer" {
            return match args {
                [] => Some(Shape::fresh_array_buffer(0)),
                [len] => {
                    let bytes = non_neg_int(self.shape(*len)?, MAX_INERT_ARRAY_BUFFER_BYTES)?;
                    Some(Shape::fresh_array_buffer(bytes))
                }
                _ => None,
            };
        }
        let elem_size: usize = match name.as_str() {
            "Int8Array" | "Uint8Array" | "Uint8ClampedArray" => 1,
            "Int16Array" | "Uint16Array" => 2,
            "Int32Array" | "Uint32Array" | "Float32Array" => 4,
            "Float64Array" => 8,
            _ => return None,
        };
        match args {
            [] => Some(Shape::fresh_typed_array(0)),
            [arg0] => {
                let s0 = self.shape(*arg0)?;
                if let FreshObject::ArrayBuffer(bytes) = s0.fresh {
                    (bytes.is_multiple_of(elem_size))
                        .then_some(Shape::fresh_typed_array(bytes / elem_size))
                } else {
                    let count = non_neg_int(s0, MAX_INERT_ARRAY_BUFFER_BYTES / elem_size)?;
                    Some(Shape::fresh_typed_array(count))
                }
            }
            [arg0, arg1] => {
                let s0 = self.shape(*arg0)?;
                let FreshObject::ArrayBuffer(bytes) = s0.fresh else {
                    return None;
                };
                let offset = non_neg_int(self.shape(*arg1)?, bytes)?;
                let remaining = bytes - offset;
                (offset.is_multiple_of(elem_size) && remaining.is_multiple_of(elem_size))
                    .then_some(Shape::fresh_typed_array(remaining / elem_size))
            }
            [arg0, arg1, arg2] => {
                let s0 = self.shape(*arg0)?;
                let FreshObject::ArrayBuffer(bytes) = s0.fresh else {
                    return None;
                };
                let offset = non_neg_int(self.shape(*arg1)?, bytes)?;
                let length = non_neg_int(self.shape(*arg2)?, bytes / elem_size)?;
                let end = length
                    .checked_mul(elem_size)
                    .and_then(|span| offset.checked_add(span))?;
                (offset.is_multiple_of(elem_size) && end <= bytes)
                    .then_some(Shape::fresh_typed_array(length))
            }
            _ => None,
        }
    }

    /// Whether the value of the core value `core` may change while the
    /// program runs, as far as `Advanced` needs to know: it is a dynamic var or
    /// settable value (row value `any`) or one the program replaces.
    fn changes(&self, core: CoreFnId) -> bool {
        self.advanced && (core.operation().value == Type::ANY || self.replaced[core.table_row()])
    }

    /// The result type of an inert call of `core` on arguments of these shapes.
    fn core_call(&self, core: CoreFnId, arguments: &[Shape]) -> Option<Type> {
        if !self.core_calls || self.replaced[core.table_row()] {
            return None;
        }
        let types: Vec<_> = arguments.iter().map(|shape| shape.ty).collect();
        let call = core.operation().call(&types);
        let runs_no_code = match call.calls {
            Calls::None => true,
            Calls::Dispatch => arguments.iter().all(|shape| shape.plain),
            Calls::Invoke => false,
        };
        (call.purity <= Purity::Allocates && runs_no_code).then_some(call.returns)
    }

    /// The shape of an inert call of `core` on `args`, whose shapes are
    /// `arguments`. An `invoke` row is inert when the operation calls its first
    /// argument on one element of each further argument, those are plain
    /// collections, and the function argument, a `fn` literal or a core
    /// operation, is inert on their elements (light-cljs-210).
    fn core_call_shape(
        &mut self,
        core: CoreFnId,
        args: &[ExprId],
        arguments: &[Shape],
    ) -> Option<Shape> {
        if core == CoreFnId::RePattern {
            return self.valid_re_pattern(args);
        }
        let types: Vec<_> = arguments.iter().map(|shape| shape.ty).collect();
        let call = core.operation().call(&types);
        if call.calls != Calls::Invoke {
            let returns = self.core_call(core, arguments)?;
            let constant = if call.purity == Purity::Pure
                && !(matches!(core, CoreFnId::Equal | CoreFnId::NotEqual) && self.equiv_by_name)
            {
                arguments
                    .iter()
                    .map(|shape| shape.constant.map(KnownConst::to_folding))
                    .collect::<Option<Vec<_>>>()
                    .and_then(|consts| crate::folding::evaluate(self.program, core, &consts))
                    .and_then(KnownConst::from_folding)
            } else {
                None
            };
            return Some(match constant {
                Some(constant) => Shape::of_const(returns, constant),
                None => Shape::of(returns),
            });
        }
        let element_wise = matches!(
            core,
            CoreFnId::Mapv
                | CoreFnId::Filterv
                | CoreFnId::Every
                | CoreFnId::NotEvery
                | CoreFnId::NotAny
                | CoreFnId::Some
                | CoreFnId::GroupBy
                | CoreFnId::Run
        );
        if !element_wise
            || !self.core_calls
            || self.replaced[core.table_row()]
            || call.purity > Purity::Allocates
        {
            return None;
        }
        let collections = arguments.get(1..)?;
        if collections.is_empty() || !collections.iter().all(|shape| shape.plain) {
            return None;
        }
        let elements: Vec<_> = collections
            .iter()
            .map(|collection| Shape::collection(collection.elements, true, Type::ANY))
            .collect();
        let result = self.invoke(args[0], &elements)?;
        Some(match core {
            CoreFnId::Mapv => Shape::collection(Type::VECTOR, result.plain, result.ty),
            CoreFnId::Filterv => Shape::collection(Type::VECTOR, true, elements[0].ty),
            CoreFnId::Some => {
                Shape::collection(result.ty.union(Type::NIL), result.plain, result.elements)
            }
            // The results are the keys of the map it builds.
            CoreFnId::GroupBy if result.plain => Shape::collection(Type::MAP, true, Type::VECTOR),
            CoreFnId::GroupBy => return None,
            _ => Shape::of(call.returns),
        })
    }

    /// The shape of what calling `function`, a `fn` literal or a core
    /// operation, on arguments of these shapes returns, when the call is
    /// inert.
    fn invoke(&mut self, function: ExprId, arguments: &[Shape]) -> Option<Shape> {
        let program = self.program;
        match &program.exprs[function.0].kind {
            ExprKind::CoreFn(core) => {
                let types: Vec<_> = arguments.iter().map(|shape| shape.ty).collect();
                if core.operation().call(&types).calls == Calls::Invoke {
                    return None;
                }
                Some(Shape::of(self.core_call(*core, arguments)?))
            }
            ExprKind::Fn { .. } => self.invoke_fn(function, arguments),
            _ => None,
        }
    }

    /// Evaluate a non-recursive, depth- and step-bounded call to a `fn`
    /// literal `function` on `arguments`. A `fn` with one fixed method takes
    /// any number of arguments (missing ones are nil); one with several needs
    /// a fixed method of that many, since a mismatch throws (variadic methods
    /// are not followed).
    fn invoke_fn(&mut self, function: ExprId, arguments: &[Shape]) -> Option<Shape> {
        let program = self.program;
        let ExprKind::Fn { methods, .. } = &program.exprs[function.0].kind else {
            return None;
        };
        if program.macro_functions.contains(&function)
            || self.active_fns.len() >= MAX_INERT_CALL_DEPTH
            || self.active_fns.contains(&function)
        {
            return None;
        }
        let method = match methods.as_slice() {
            [method] if method.rest.is_none() => method,
            _ => methods
                .iter()
                .find(|method| method.rest.is_none() && method.params.len() == arguments.len())?,
        };
        // A call of an `^:async` method returns a Promise.
        if method.asynchronous {
            return None;
        }
        let mut saved = Vec::with_capacity(method.params.len());
        for (index, &param) in method.params.iter().enumerate() {
            saved.push((param, self.locals[param.0]));
            let arg = arguments
                .get(index)
                .copied()
                .unwrap_or(Shape::of_const(Type::NIL, KnownConst::Nil))
                .without_fresh();
            self.locals[param.0] = Some(arg);
        }
        self.active_fns.push(function);
        let result = self.shape(method.body);
        self.active_fns.pop();
        for (param, prev) in saved.into_iter().rev() {
            self.locals[param.0] = prev;
        }
        result
    }

    /// A `hash-map` call that its compiler macro expanded: the `array` calls
    /// and the `hash-map` row on the interleaved operands, in source order.
    fn hash_map(&mut self, keys: &[ExprId], values: &[ExprId]) -> Option<Shape> {
        if self.replaced[CoreFnId::PersistentHashMap.table_row()] {
            return None;
        }
        let mut operands = [Vec::new(), Vec::new()];
        for (array, operands) in [keys, values].into_iter().zip(&mut operands) {
            for operand in array {
                operands.push(self.shape(*operand)?);
            }
            self.core_call(CoreFnId::Array, operands)?;
        }
        let [keys, values] = operands;
        let pairs: Vec<_> = keys
            .into_iter()
            .zip(values)
            .flat_map(|(k, v)| [k, v])
            .collect();
        Some(Shape::opaque(self.core_call(CoreFnId::HashMap, &pairs)?))
    }

    /// A multimethod as `defmulti` builds it (light-cljs-300): `new MultiFn`
    /// of its quoted name, a dispatch that is a keyword, a `fn` literal, a
    /// core function or a function Var defined before it, a literal default,
    /// the global hierarchy and fresh atoms of `{}` and `nil` as its tables.
    /// The constructor only stores its arguments (and adds the instance to a
    /// `WeakSet`, which nothing can enumerate). `get-global-hierarchy` builds
    /// its atom the first time it runs, of the same empty hierarchy whenever
    /// that is, and returns that atom from then on; `derive`, `underive` and
    /// `isa?` reach the hierarchy only through it, and a multimethod reads its
    /// hierarchy's state when it dispatches, not when it is built. So whether
    /// and when a `defmulti` builds its multimethod is unobservable. A
    /// `:hierarchy` option or a computed dispatch may run code or read a
    /// value that changes, and is not inert.
    fn multimethod(&mut self, args: &[ExprId]) -> Option<Shape> {
        use ExprKind::*;
        let program = self.program;
        let kind = |id: &ExprId| &program.exprs[id.0].kind;
        let core = |id: &ExprId, op: CoreFnId| {
            matches!(kind(id), CoreFn(found) if *found == op) && !self.replaced[op.table_row()]
        };
        let [name, dispatch, default, hierarchy, tables @ ..] = args else {
            return None;
        };
        let dispatch = match *kind(dispatch) {
            Keyword(_) | Fn { .. } => true,
            // A core value. One that may change while the program runs, such
            // as `*print-fn*`, which `set-print-fn!` changes without replacing
            // it, pins the definition (light-cljs-363).
            CoreFn(op) => {
                self.changeable |= self.changes(op);
                true
            }
            Global(global) => self.functions[global.0].is_some_and(|(at, _)| at < self.position),
            _ => false,
        };
        let global_hierarchy = matches!(kind(hierarchy),
            Call { callee, args } if args.is_empty() && core(callee, CoreFnId::GetGlobalHierarchy));
        let fresh_atom = |id: &ExprId, empty_map: bool| match kind(id) {
            Call { callee, args } if core(callee, CoreFnId::Atom) && args.len() == 1 => {
                match kind(&args[0]) {
                    Map(items) | LiteralMap(items) => empty_map && items.is_empty(),
                    Nil => !empty_map,
                    _ => false,
                }
            }
            _ => false,
        };
        let fresh_tables = tables.len() == 4
            && tables[..3].iter().all(|table| fresh_atom(table, true))
            && fresh_atom(&tables[3], false);
        (self.core_calls
            && !self.replaced[CoreFnId::MultiFn.table_row()]
            && matches!(kind(name), Symbol(_))
            && dispatch
            && scalar(program, *default)
            && global_hierarchy
            && fresh_tables)
            .then_some(Shape::opaque(Type::ANY))
    }

    /// The instance type of `new global` (or of calling it, for a `factory`)
    /// when it only stores its arguments and its definition has run.
    fn construct(&self, global: GlobalId, factory: bool) -> Option<Type> {
        let constructor = self.constructors.get(global.0).copied().flatten()?;
        (constructor.factory == factory && constructor.position < self.position)
            .then_some(constructor.instance)
    }

    /// A `#"..."` regex literal or `(re-pattern "...")` call on a single
    /// constant string literal whose JavaScript regular expression pattern and
    /// inline flags are syntactically proven valid, when `re-pattern` is not
    /// replaced and core protocols are intact (light-cljs-1176). Because a
    /// `RegExp` has mutable `lastIndex` and is a host value, its shape is
    /// opaque `Type::HOST` (`Purity::Allocates`: removable when unread, never
    /// pooled or treated as plain data).
    fn valid_re_pattern(&self, args: &[ExprId]) -> Option<Shape> {
        if !self.core_calls || self.replaced[CoreFnId::RePattern.table_row()] {
            return None;
        }
        let [arg] = args else {
            return None;
        };
        let ExprKind::String(pattern) = self.program.exprs[arg.0].kind else {
            return None;
        };
        is_known_valid_js_regex(&self.program.strings[pattern.0])
            .then_some(Shape::opaque(Type::HOST))
    }
}

/// Conservative syntactic proof that `rePattern(pattern)` in `src/js_runtime.js`
/// constructs a `RegExp` without throwing `SyntaxError` on every ECMAScript
/// edition the runtime supports (ES2021+), assuming the host's global `RegExp`
/// is unmodified.
///
/// Mirrors `rePattern`'s leading `/^\(\?([dgimsuxy]*)\)/` prefix and accepts
/// only unique `g i m s y` flags, non-syntax non-surrogate characters, `.`,
/// `^`, `$`, `|`, escapes `\d \D \s \S \w \W \b \B \f \n \r \t \v \xHH` and
/// escaped syntax characters, `* + ?` quantifiers (optionally lazy) on
/// quantifiable atoms, balanced `(...)`, `(?:...)`, `(?=...)`, `(?!...)` up to
/// depth 64, and `[...]` / `[^...]` classes with ascending plain or `\xHH`
/// ranges, up to 4,096 UTF-16 code units. Everything else stays a root.
fn is_known_valid_js_regex(pattern: &[u16]) -> bool {
    if pattern.len() > 4096 {
        return false;
    }
    let ascii = |cu: u16| (cu < 0x80).then_some(cu as u8);
    let (flags, body) = if pattern.starts_with(&[u16::from(b'('), u16::from(b'?')]) {
        let mut i = 2;
        while pattern
            .get(i)
            .and_then(|&c| ascii(c))
            .is_some_and(|b| b"dgimsuxy".contains(&b))
        {
            i += 1;
        }
        if pattern.get(i) == Some(&u16::from(b')')) {
            (&pattern[2..i], &pattern[i + 1..])
        } else {
            (&[][..], pattern)
        }
    } else {
        (&[][..], pattern)
    };
    let mut seen = 0u8;
    for &flag in flags {
        let Some(idx) = ascii(flag).and_then(|b| b"gimsy".iter().position(|&f| f == b)) else {
            return false;
        };
        if (seen & (1 << idx)) != 0 {
            return false;
        }
        seen |= 1 << idx;
    }
    let mut v = JsRegexValidator {
        body,
        pos: 0,
        depth: 0,
    };
    v.disjunction() && v.pos == body.len()
}

struct JsRegexValidator<'a> {
    body: &'a [u16],
    pos: usize,
    depth: usize,
}

impl JsRegexValidator<'_> {
    fn ascii(cu: u16) -> Option<u8> {
        (cu < 0x80).then_some(cu as u8)
    }
    fn peek(&self) -> Option<u16> {
        self.body.get(self.pos).copied()
    }
    fn hex_byte(&mut self) -> Option<u16> {
        let hi = char::from(Self::ascii(self.peek()?)?).to_digit(16)?;
        let lo = char::from(Self::ascii(*self.body.get(self.pos + 1)?)?).to_digit(16)?;
        self.pos += 2;
        Some(((hi << 4) | lo) as u16)
    }

    fn disjunction(&mut self) -> bool {
        if !self.alternative() {
            return false;
        }
        while self.peek() == Some(u16::from(b'|')) {
            self.pos += 1;
            if !self.alternative() {
                return false;
            }
        }
        true
    }

    fn alternative(&mut self) -> bool {
        while let Some(cu) = self.peek() {
            if (0xD800..=0xDFFF).contains(&cu) {
                return false;
            }
            let quantifiable = match Self::ascii(cu) {
                Some(b'|' | b')') => break,
                Some(b'*' | b'+' | b'?' | b'{' | b'}' | b']') => return false,
                Some(b'^' | b'$') => {
                    self.pos += 1;
                    false
                }
                Some(b'(') => match self.group() {
                    Some(q) => q,
                    None => return false,
                },
                Some(b'[') => {
                    if !self.char_class() {
                        return false;
                    }
                    true
                }
                Some(b'\\') => match self.atom_escape() {
                    Some(q) => q,
                    None => return false,
                },
                _ => {
                    self.pos += 1;
                    true
                }
            };
            if quantifiable
                && self
                    .peek()
                    .and_then(Self::ascii)
                    .is_some_and(|b| b"*+?".contains(&b))
            {
                self.pos += 1;
                if self.peek() == Some(u16::from(b'?')) {
                    self.pos += 1;
                }
            }
        }
        true
    }

    fn group(&mut self) -> Option<bool> {
        self.pos += 1;
        if self.depth >= 64 {
            return None;
        }
        self.depth += 1;
        let quantifiable = if self.peek() == Some(u16::from(b'?')) {
            self.pos += 1;
            match self.peek().and_then(Self::ascii)? {
                b':' => {
                    self.pos += 1;
                    true
                }
                b'=' | b'!' => {
                    self.pos += 1;
                    false
                }
                _ => return None,
            }
        } else {
            true
        };
        if !self.disjunction() || self.peek() != Some(u16::from(b')')) {
            return None;
        }
        self.pos += 1;
        self.depth -= 1;
        Some(quantifiable)
    }

    fn atom_escape(&mut self) -> Option<bool> {
        self.pos += 1;
        let esc = self.peek().and_then(Self::ascii)?;
        self.pos += 1;
        match esc {
            b'b' | b'B' => Some(false),
            b'x' => self.hex_byte().map(|_| true),
            b if b"dDsSwWfnrtv^$\\.*+?()[]{}|/".contains(&b) => Some(true),
            _ => None,
        }
    }

    fn char_class(&mut self) -> bool {
        self.pos += 1;
        if self.peek() == Some(u16::from(b'^')) {
            self.pos += 1;
        }
        while let Some(cu) = self.peek() {
            if cu == u16::from(b']') {
                self.pos += 1;
                return true;
            }
            let Some(first) = self.class_atom() else {
                return false;
            };
            if self.peek() == Some(u16::from(b'-'))
                && self.body.get(self.pos + 1) != Some(&u16::from(b']'))
            {
                let Some(start) = first else {
                    return false;
                };
                self.pos += 1;
                let Some(Some(end)) = self.class_atom() else {
                    return false;
                };
                if start > end {
                    return false;
                }
            }
        }
        false
    }

    /// `Some(Some(ch))` for a plain char or `\xHH` (valid range endpoint);
    /// `Some(None)` for any other allowed class escape.
    fn class_atom(&mut self) -> Option<Option<u16>> {
        let cu = self.peek()?;
        self.pos += 1;
        if cu == u16::from(b'\\') {
            let esc = self.peek().and_then(Self::ascii)?;
            self.pos += 1;
            match esc {
                b'x' => Some(Some(self.hex_byte()?)),
                b if b"dDsSwWbfnrtv-^$\\.*+?()[]{}|/".contains(&b) => Some(None),
                _ => None,
            }
        } else if (0xD800..=0xDFFF).contains(&cu) {
            None
        } else {
            Some(Some(cu))
        }
    }
}

/// The key and value operands of `(PersistentHashMap.fromArrays (array k ...)
/// (array v ...))`, the expansion of a `hash-map` call with arguments
/// (src/compiler_core_macros.cljs), when every key has a value.
fn hash_map_expansion<'p>(
    program: &'p Program,
    callee: ExprId,
    args: &'p [ExprId],
) -> Option<(&'p [ExprId], &'p [ExprId])> {
    let ExprKind::Property { receiver, property } = &program.exprs[callee.0].kind else {
        return None;
    };
    let receiver = &program.exprs[receiver.0].kind;
    if property != "fromArrays"
        || !matches!(receiver, ExprKind::CoreFn(CoreFnId::PersistentHashMap))
    {
        return None;
    }
    let array = |id: &ExprId| match &program.exprs[id.0].kind {
        ExprKind::Call { callee, args }
            if matches!(
                program.exprs[callee.0].kind,
                ExprKind::CoreFn(CoreFnId::Array)
            ) =>
        {
            Some(args.as_slice())
        }
        _ => None,
    };
    let [keys, values] = args else {
        return None;
    };
    let (keys, values) = (array(keys)?, array(values)?);
    (keys.len() == values.len()).then_some((keys, values))
}
fn scalar(program: &Program, id: ExprId) -> bool {
    matches!(
        program.exprs[id.0].kind,
        ExprKind::Nil
            | ExprKind::Bool(_)
            | ExprKind::Number(_)
            | ExprKind::String(_)
            | ExprKind::Keyword(_)
            | ExprKind::Symbol(_)
    )
}
/// Visit every global an expression of this kind reads or defines.
pub(crate) fn visit_globals(kind: &ExprKind, mut f: impl FnMut(GlobalId)) {
    match kind {
        ExprKind::Global(g) | ExprKind::Def { global: g, .. } => f(*g),
        ExprKind::DefProtocol {
            global, methods, ..
        } => {
            f(*global);
            for method in methods {
                f(method.global);
            }
        }
        ExprKind::DefType { global, layout, .. } => {
            f(*global);
            if let Some(constructor) = layout.constructor {
                f(constructor);
            }
            if let Some(map_constructor) = layout.map_constructor {
                f(map_constructor);
            }
        }
        _ => (),
    }
}
fn reachable(program: &Program, root: ExprId) -> Vec<ExprId> {
    let mut pending = vec![root];
    let mut visited = vec![false; program.exprs.len()];
    let mut result = Vec::new();
    while let Some(id) = pending.pop() {
        if std::mem::replace(&mut visited[id.0], true) {
            continue;
        }
        result.push(id);
        visit_children(&program.exprs[id.0].kind, |child| pending.push(child));
    }
    result
}
pub(crate) fn unwrap_do(program: &Program, mut id: ExprId) -> ExprId {
    while let ExprKind::Do(items) = &program.exprs[id.0].kind {
        if items.len() != 1 {
            break;
        }
        id = items[0];
    }
    id
}
const DYNAMIC_UTF16: [u16; 7] = [
    b'd' as u16,
    b'y' as u16,
    b'n' as u16,
    b'a' as u16,
    b'm' as u16,
    b'i' as u16,
    b'c' as u16,
];

pub(crate) fn dynamic(program: &Program, g: GlobalId) -> bool {
    let Some(id) = program.globals[g.0].metadata else {
        return false;
    };
    let ExprKind::Map(items) = &program.exprs[id.0].kind else {
        return true;
    };
    items.as_chunks::<2>().0.iter().any(|pair| {
        let ExprKind::Keyword(name) = program.exprs[pair[0].0].kind else {
            return false;
        };
        let name = &program.named_literals[name.0];
        name.namespace.is_none()
            && program.strings[name.name.0].as_slice() == DYNAMIC_UTF16
            && !matches!(
                program.exprs[pair[1].0].kind,
                ExprKind::Nil | ExprKind::Bool(false)
            )
    })
}
fn specialize(prepared: &mut PreparedApplication, top: &[(ExprId, bool)]) {
    let p = &prepared.program;
    let nodes = reachable(p, p.root);
    let mut defs = vec![Vec::new(); p.globals.len()];
    let mut escaped = vec![false; p.globals.len()];
    let mut callees = vec![false; p.exprs.len()];
    for &id in &nodes {
        if let ExprKind::Call { callee, .. } = p.exprs[id.0].kind {
            callees[callee.0] = true;
        }
    }
    for &id in &nodes {
        match &p.exprs[id.0].kind {
            ExprKind::Def {
                global,
                init,
                once: false,
                test: None,
            } => defs[global.0].push(*init),
            ExprKind::Def { global, .. } => escaped[global.0] = true,
            ExprKind::Global(g) if !callees[id.0] => escaped[g.0] = true,
            _ => (),
        }
    }
    // Specialize only eager top-level calls after the sole initialization. Calls
    // inside functions/branches retain late lookup: no initialization dominance
    // or interprocedural effect assumptions are smuggled into emission.
    let mut initialized = vec![false; p.globals.len()];
    let mut core_calls = Vec::new();
    for &(id, _) in top {
        if let ExprKind::Def { global, .. } = p.exprs[id.0].kind {
            initialized[global.0] = true;
        }
        let ExprKind::Call { callee, ref args } = p.exprs[id.0].kind else {
            continue;
        };
        let ExprKind::Global(g) = p.exprs[callee.0].kind else {
            continue;
        };
        if escaped[g.0] || !initialized[g.0] || dynamic(p, g) || defs[g.0].len() != 1 {
            continue;
        }
        let Some(init) = defs[g.0][0] else {
            continue;
        };
        let init = unwrap_do(p, init);
        if let ExprKind::Fn { methods, .. } = &p.exprs[init.0].kind {
            // Multi-arity wrappers publish these canonical fixed arity entries.
            // Keep .call(null) so this/arguments/recur and argument effects match.
            if methods.len() > 1
                && methods
                    .iter()
                    .filter(|m| m.rest.is_none() && m.params.len() == args.len())
                    .count()
                    == 1
            {
                prepared.calls.insert(id, args.len());
            }
        } else if let ExprKind::CoreFn(core) = p.exprs[init.0].kind {
            core_calls.push((id, callee, core));
        }
    }
    for (id, callee, core) in core_calls {
        let mut expr = prepared.program.exprs[callee.0].clone();
        expr.kind = ExprKind::CoreFn(core);
        let callee = ExprId(prepared.program.exprs.len());
        prepared.program.exprs.push(expr);
        if let ExprKind::Call { callee: target, .. } = &mut prepared.program.exprs[id.0].kind {
            *target = callee;
        }
        prepared.stats.specialized_calls += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optimization_levels_parse_print_order_and_convert_from_the_former_boolean() {
        for level in OptimizationLevel::ALL {
            assert_eq!(level.name().parse(), Ok(level));
            assert_eq!(level.to_string(), level.name());
        }
        assert_eq!(
            "Advanced".parse::<OptimizationLevel>(),
            Err(UnknownOptimizationLevel("Advanced".into()))
        );
        assert!(OptimizationLevel::None < OptimizationLevel::Prepare);
        assert!(OptimizationLevel::Prepare < OptimizationLevel::Advanced);
        assert_eq!(
            OptimizationLevel::ALL.map(|l| (l.prepares(), l.advanced())),
            [(false, false), (true, false), (true, true)]
        );
        assert_eq!(OptimizationLevel::from(false), OptimizationLevel::None);
        assert_eq!(OptimizationLevel::from(true), OptimizationLevel::Prepare);
        assert_eq!(
            ApplicationOptions::default().optimize,
            OptimizationLevel::Prepare
        );
        let p = crate::analyze(
            "(def unused 1) 2",
            &crate::parse("(def unused 1) 2").unwrap(),
        )
        .unwrap();
        for level in OptimizationLevel::ALL {
            let prepared = prepare_application(&p, ApplicationOptions::new(level));
            assert_eq!(prepared.level(), level);
            assert_eq!(
                prepared.stats().removed_definitions,
                usize::from(level.prepares())
            );
        }
    }
    #[test]
    fn advanced_preparation_flattens_shared_tables_and_emits_the_same() {
        let source = "(defprotocol P (m [x])) (deftype T [] P (m [_] 1)) (defn f [x] (inc x)) (def unused (vector 1)) [(f 41) (m (T.))]";
        let mut p = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        p.freeze();
        let mut flat = p.clone();
        flat.unfreeze();
        assert_eq!((flat.exprs.frozen(), flat.exprs.len()), (0, p.exprs.len()));
        for level in OptimizationLevel::ALL {
            let expected = prepare_application(&flat, ApplicationOptions::new(level)).emit_js();
            // A clone shares the frozen chunks, as an analyzed program does.
            let prepared = prepare_owned_application(p.clone(), ApplicationOptions::new(level));
            assert_eq!(
                prepared.program().exprs.frozen() == 0,
                level.advanced(),
                "{level}"
            );
            assert!(prepared.program().exprs.is_flat(), "{level}");
            assert_eq!(prepared.emit_js(), expected, "{level}");
        }
        // Preparing a clone leaves the shared tables of the original alone.
        assert!(p.exprs.frozen() > 0);
    }
    #[test]
    fn macro_calls_do_not_prepare_applications_or_recompile_unchanged_units() {
        let source = "(def factor 2) (defn helper [x] (* factor x)) (defmacro twice [x] (helper x)) (twice 21) (twice 21) (twice 21)";
        PREPARATIONS.with(|count| count.set(0));
        let p = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        PREPARATIONS.with(|count| assert_eq!(count.get(), 0));
        for name in ["cljs.user/factor", "cljs.user/helper"] {
            let uses: Vec<_> = p
                .compilation_uses
                .iter()
                .filter(|u| u.name == name)
                .collect();
            assert_eq!(uses.len(), 1, "{name}: {:?}", p.compilation_uses);
            assert_eq!(uses[0].analyses, 1);
            assert_eq!(uses[0].emissions, 1);
        }
        let prepared = prepare_application(&p, Default::default());
        assert_eq!(prepared.stats().removed_definitions, 2);
        let js = prepared.emit_js();
        assert_eq!(prepared.emit_js(), js);
        PREPARATIONS.with(|count| assert_eq!(count.get(), 1));
        assert!(!js.contains("__lightCompileUnit"));
        assert!(!js.contains("__lightCompilerRoots"));
    }
    #[test]
    fn generation_counters_distinguish_compile_demand_from_application_analysis() {
        let source = "(def x 1) (defmacro read-x [] x) (read-x) (read-x) (def x 2) (read-x) (read-x) (def unused 3) 42";
        let p = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        let uses: Vec<_> = p
            .compilation_uses
            .iter()
            .filter(|u| u.name == "cljs.user/x")
            .collect();
        assert_eq!(uses.len(), 2);
        assert_eq!(uses[0].generation, 1);
        assert_eq!(uses[1].generation, 2);
        for u in uses {
            assert_eq!((u.analyses, u.emissions), (1, 1));
        }
        let unused = p
            .compilation_uses
            .iter()
            .find(|u| u.name == "cljs.user/unused")
            .unwrap();
        assert_eq!((unused.analyses, unused.emissions), (1, 0));
    }
    /// Removed definitions at `Prepare` and `Advanced`.
    fn removed(source: &str) -> [usize; 2] {
        let p = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        [OptimizationLevel::Prepare, OptimizationLevel::Advanced]
            .map(|level| prepare_application(&p, ApplicationOptions::new(level)))
            .map(|prepared| prepared.stats().removed_definitions)
    }
    #[test]
    fn advanced_inertness_checks_replaced_operations_extensions_and_constructors() {
        assert_eq!(removed("(def a (vector 1)) (def b [1]) 42"), [1, 2]);
        // Replaced core operations, including through a property or a raw hole
        // that raw text could assign, are not trusted; other operations are.
        assert_eq!(
            removed("(set! cljs.core/vector list) (def a (vector 1)) 42"),
            [0, 0]
        );
        assert_eq!(
            removed("(with-redefs [vector list] 1) (def a (vector 1)) 42"),
            [0, 0]
        );
        assert_eq!(
            removed("(js* \"~{}\" vector) (def a (vector 1)) 42"),
            [0, 0]
        );
        assert_eq!(removed("(js* \"~{}\" list) (def a (vector 1)) 42"), [0, 1]);
        assert_eq!(
            removed("(def a (hash-map 1 2)) (def b (hash-map 1)) 42"),
            [0, 1]
        );
        assert_eq!(
            removed("(set! (.-fromArrays PersistentHashMap) nil) (def a (hash-map 1 2)) 42"),
            [0, 0]
        );
        // Core protocols extended beyond the program's own types make every
        // core call suspect; the program's own protocols and types do not.
        assert_eq!(
            removed("(extend-type number IHash (-hash [_] 0)) (def a (vector 1)) (def b [1]) 42"),
            [1, 1]
        );
        assert_eq!(
            removed(
                "(defprotocol P (m [x])) (extend-type number P (m [x] x)) (def a (vector 1)) 42"
            ),
            [0, 1]
        );
        assert_eq!(
            removed("(deftype T [x]) (extend-type T IHash (-hash [_] 0)) (def a (vector 1)) 42"),
            [0, 1]
        );
        // Construction after a sole top-level definition only stores fields.
        assert_eq!(
            removed(
                "(defrecord R [x]) (deftype T [x]) (def a (->R 1)) (def b (R. 1)) (def c (T. 1)) 42"
            ),
            [0, 3]
        );
        assert_eq!(
            removed("(defrecord R [x]) (def a (map->R {:x 1})) 42"),
            [0, 0]
        );
        assert_eq!(
            removed("(declare T) (def a (T. 1)) (deftype T [x]) 42"),
            [0, 0]
        );
        assert_eq!(
            removed("(deftype T [x]) (set! T nil) (def a (T. 1)) 42"),
            [0, 0]
        );
        assert_eq!(
            removed("(defrecord R [x]) (set! ->R vector) (def a (->R 1)) (def b (R. 1)) 42"),
            [0, 1]
        );
        // Local reads, `let`, `if`, `do` and metadata over inert parts.
        assert_eq!(
            removed("(def a (let [x (inc 1)] (if (pos? x) (do x [x]) ^:m {:x x}))) 42"),
            [0, 1]
        );
        // `throws` and `effect` rows, calls outside a row's domain and
        // `dispatch` rows over data that is not plain stay.
        assert_eq!(
            removed(
                "(def a (into [] [1])) (def c (inc \"x\")) \
                 (def d (count (vector 1))) (def e (count [(fn [] 1)])) 42"
            ),
            [0, 0]
        );
        // Element-wise `invoke` rows are inert when their function, a `fn`
        // literal or a core operation, is inert on the elements of plain
        // collections (light-cljs-210).
        assert_eq!(
            removed(
                "(def a (mapv inc [1 2])) (def b (filterv (fn [x] (pos? x)) [1 -1])) \
                 (def c (mapv (fn [x y] [x y]) [1] '(:a))) (def d (every? keyword? #{:a})) \
                 (def e (group-by count [[1] [2 3]])) (def f (some #(when (pos? %) [%]) [0 1])) 42"
            ),
            [0, 6]
        );
        // Not when the function may throw on an element, has no method for the
        // arity, is not a literal, or the collection is not plain data.
        assert_eq!(
            removed(
                "(def a (mapv inc [\"x\"])) (def b (mapv (fn ([] 1) ([x y] 2)) [1])) \
                 (def c (mapv identity (range 3))) (defn g [x] x) (def d (mapv g [1])) \
                 (def e (mapv (fn [x] (inc x)) [[1]])) (def f (group-by identity [(fn [])])) \
                 (def h (reduce + [1 2])) 42"
            ),
            [0, 0]
        );
    }
    /// Forward-declared globals that are NOT single earlier top-level `fn`
    /// definitions must never be treated as inert targets (light-cljs-1175).
    #[test]
    fn advanced_keeps_unsafe_forward_declared_function_uses() {
        // Declared and then defined twice with initializers.
        assert_eq!(
            removed(
                "(declare f) (defn f [x] [\"KEPT\" x]) (defn f [x] [\"KEPT2\" x]) \
                 (def m (memoize f)) (js/console.log 1)"
            ),
            [0, 0]
        );
        // Declared, defined once, then reassigned with `set!`.
        assert_eq!(
            removed(
                "(declare f) (defn f [x] [\"KEPT\" x]) (def m (memoize f)) \
                 (set! f (fn [x] x)) (js/console.log 1)"
            ),
            [0, 0]
        );
        // Declared, defined once, then rebound with `with-redefs`.
        assert_eq!(
            removed(
                "(declare f) (defn f [x] [\"KEPT\" x]) (def m (memoize f)) \
                 (with-redefs [f identity] 1) (js/console.log 1)"
            ),
            [0, 0]
        );
        // Read at load time before the defining `defn` runs.
        assert_eq!(
            removed("(declare f) (def m (memoize f)) (defn f [x] [\"KEPT\" x]) (js/console.log 1)"),
            [0, 0]
        );
        // Declared and never defined.
        assert_eq!(
            removed("(declare f) (def m (memoize f)) (js/console.log 1)"),
            [0, 0]
        );
        assert_eq!(
            removed("(declare f) (def alias f) (js/console.log 1)"),
            [0, 0]
        );
        // Defining `defn` is not a direct top-level form.
        assert_eq!(
            removed(
                "(declare f) (when (some? js/Object) (defn f [x] [\"KEPT\" x])) \
                 (def m (memoize f)) (js/console.log 1)"
            ),
            [0, 0]
        );
        // Initializer is not a `fn` literal.
        assert_eq!(
            removed(
                "(declare f) (def f (do (js/console.log \"init\") (fn [x] x))) \
                 (def m (memoize f)) (js/console.log 1)"
            ),
            [0, 0]
        );
        // Uninitialized `def` carrying an executable `:test` (`test: Some(_)`,
        // produced for non-top-level `def`) is not a bare declaration, so the
        // global stays `Definition::Unknown` and `m` is not removed.
        assert_eq!(
            removed(
                "(let [] (def ^{:test (fn [] 1)} f)) (defn f [x] [\"KEPT\" x]) \
                 (def m (memoize f)) (js/console.log 1)"
            ),
            [0, 0]
        );
        // `defn` with `:test` metadata wraps its initializer in a `let` that
        // sets `cljs$lang$test`, not a bare `fn` literal, so `m` stays.
        assert_eq!(
            removed(
                "(declare f) (defn ^{:test (fn [] 1)} f [x] [\"KEPT\" x]) \
                 (def m (memoize f)) (js/console.log 1)"
            ),
            [0, 0]
        );
    }
    /// Forward-declared globals with a single top-level `fn` definition before
    /// their reader are inert targets for `memoize`, aliases, and `defmulti`
    /// dispatch functions at `Advanced` (light-cljs-1175).
    #[test]
    fn advanced_treats_forward_declared_single_fn_as_inert_target() {
        assert_eq!(
            removed(
                "(declare f) (defn f [x] [\"big-dead-payload\" x]) \
                 (def m (memoize f)) (js/console.log 1)"
            ),
            [0, 3]
        );
        // Forward `declare` before `defonce`, uninitialized `(def f)`, and
        // multi-name `(declare ...)` all allow removing unused `f` and `m`.
        assert_eq!(
            removed(
                "(declare f) (defonce f (fn [x] [\"P\" x])) \
                 (def m (memoize f)) (js/console.log 1)"
            ),
            [0, 3]
        );
        assert_eq!(
            removed("(defonce f (fn [x] [\"P\" x])) (def m (memoize f)) (js/console.log 1)"),
            [0, 2]
        );
        assert_eq!(
            removed("(def f) (defn f [x] x) (def m (memoize f)) (js/console.log 1)"),
            [0, 3]
        );
        // In `(declare a f b)`, the emitted `Def` names `b` (unused even at
        // `Prepare`); in `(declare a b f)`, it names `f`.
        assert_eq!(
            removed("(declare a f b) (defn f [x] x) (def m (memoize f)) (js/console.log 1)"),
            [1, 3]
        );
        assert_eq!(
            removed("(declare a b f) (defn f [x] x) (def m (memoize f)) (js/console.log 1)"),
            [0, 3]
        );
        // Repeated `declare` forms before or after the read stay inert.
        assert_eq!(
            removed(
                "(declare f) (declare f) (defn f [x] x) \
                 (def m (memoize f)) (js/console.log 1)"
            ),
            [0, 4]
        );
        assert_eq!(
            removed("(defn f [x] x) (def m (memoize f)) (declare f) (js/console.log 1)"),
            [0, 3]
        );
        assert_eq!(
            removed("(declare f) (defn f [x] x) (def alias f) (js/console.log 1)"),
            [0, 3]
        );
        assert_eq!(
            removed(
                "(declare dispatch) (defn dispatch [x] (:k x)) \
                 (defmulti m dispatch) (defmethod m :a [_] \"dead\") (js/console.log 1)"
            ),
            [0, 4]
        );
        // Live reads of `m` keep `f` and `m`.
        assert_eq!(
            removed("(declare f) (defn f [x] x) (def m (memoize f)) (js/console.log (m 1))"),
            [0, 0]
        );
        // Reading `f` directly still removes unused `m` (and then inlines `(f 1)`).
        assert_eq!(
            removed("(declare f) (defn f [x] x) (def m (memoize f)) (js/console.log (f 1))"),
            [0, 3]
        );
        // Escaping `f` keeps `f` and its `declare`, while still removing unused `m`.
        assert_eq!(
            removed("(declare f) (defn f [x] x) (def m (memoize f)) (js/console.log f)"),
            [0, 1]
        );
    }
    /// Top-level `defmethod`s on a multimethod nothing else reads are removed
    /// with its `defmulti` at `Advanced` (light-cljs-1165).
    #[test]
    fn advanced_removes_methods_of_unread_multimethods() {
        let multi = "(defmulti m (fn [x] x)) (defmethod m :a [x] 1) (defmethod m [:b 'c] [x] 2)";
        assert_eq!(removed(&format!("{multi} 42")), [0, 3]);
        // A read of the multimethod keeps every method.
        assert_eq!(removed(&format!("{multi} (m :a)")), [0, 0]);
        assert_eq!(removed(&format!("{multi} (def f m) 42")), [0, 0]);
        // A dispatch value that runs code, or is not plain data, keeps its
        // method and so the multimethod.
        assert_eq!(
            removed("(defmulti m (fn [x] x)) (defmethod m (js/console.log 1) [x] 1) 42"),
            [0, 0]
        );
        assert_eq!(
            removed("(defmulti m (fn [x] x)) (defmethod m [(fn [] 1)] [x] 1) 42"),
            [0, 0]
        );
        // Only the sole, earlier, inert `defmulti` of the global qualifies:
        // adding to any other value may run code or throw.
        assert_eq!(
            removed(
                "(deftype T [] IMultiFn (-add-method [this k f] (js/console.log 1) this)) \
                 (def g (T.)) (-add-method g :a (fn [] 1)) 42"
            ),
            [0, 0]
        );
        for target in ["(def g (atom nil))", "(def g (fn [] 1))", "(declare g)"] {
            assert_eq!(
                removed(&format!("{target} (defmethod g :a [x] 1) 42")),
                [0, 0],
                "{target}"
            );
        }
        // Exports, `var` and reads inside kept functions keep the methods.
        assert_eq!(removed(&format!("{multi} (var m)")), [0, 0]);
        assert_eq!(
            removed(&format!("{multi} (defn f [] (m :a)) (js/console.log (f))")),
            // Only `f`, inlined into its one call, is removed.
            [0, 1]
        );
        assert_eq!(
            removed("(declare m) (defmethod m :a [x] 1) (defmulti m (fn [x] x)) 42"),
            [0, 0]
        );
        assert_eq!(
            removed(&format!("{multi} (defmulti m (fn [x] (inc x))) 42")),
            [0, 0]
        );
        assert_eq!(
            removed(
                "(defmulti m (fn [x] x) :hierarchy (atom (make-hierarchy))) \
                 (defmethod m :a [x] 1) 42"
            ),
            [0, 0]
        );
        assert_eq!(
            removed(&format!("(set! cljs.core/-add-method nil) {multi} 42")),
            [0, 0]
        );
    }
    #[test]
    fn prepare_owned_application_with_slots_matches_serial() {
        let source = "(defn helper [x] (+ x 1)) (def unused (vector 1 2)) (helper 41)";
        let p = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        let slots = crate::scheduler::Slots::new(4).unwrap();
        for level in OptimizationLevel::ALL {
            let serial = prepare_owned_application(p.clone(), ApplicationOptions::new(level));
            let parallel = prepare_owned_application_with_slots(
                p.clone(),
                ApplicationOptions::new(level),
                slots,
            );
            assert_eq!(parallel.emit_js(), serial.emit_js(), "{level}");
            assert_eq!(parallel.stats(), serial.stats(), "{level}");
        }
    }
    #[test]
    fn program_facts_new_light_matches_new_on_shared_fields() {
        let sources = [
            "(defprotocol P (m [x])) (deftype T [a] P (m [_] a)) (defrecord R [b]) (extend-type T IHash (-hash [_] 0)) (defn f [x] (+ x 1)) (f 2)",
            "(declare f) (defn f [x] (+ x 1)) (declare g) (f 2)",
            "(set! cljs.core/inc (fn [x] x)) (extend-type number IEquiv (-equiv [_ _] true)) (reify IEquiv (-equiv [_ _] false)) (+ 1 2)",
            "(def k :a) (set! (.-cljs$core$IEquiv$_equiv$arity$2 k) (fn [_ _] true)) (= k :b)",
        ];
        for source in sources {
            let p = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
            let mut top = Vec::new();
            flatten(&p, p.root, true, &mut top);
            let top_ids: Vec<ExprId> = top.into_iter().map(|(id, _)| id).collect();
            let full = ProgramFacts::new(&p, &top_ids);
            let light = ProgramFacts::new_light(&p, &top_ids);
            assert_eq!(light.replaced_names(), full.replaced_names(), "{source}");
            assert_eq!(
                light.core_protocols_intact(),
                full.core_protocols_intact(),
                "{source}"
            );
            assert_eq!(light.equiv_by_name(), full.equiv_by_name(), "{source}");
            assert_eq!(
                light.implements_equiv(),
                full.implements_equiv(),
                "{source}"
            );
            for g in 0..p.globals.len() {
                assert_eq!(
                    light.definition(GlobalId(g)),
                    full.definition(GlobalId(g)),
                    "{source} global {g}"
                );
            }
            for e in 0..p.exprs.len() {
                assert_eq!(
                    light.top_position(ExprId(e)),
                    full.top_position(ExprId(e)),
                    "{source} expr {e}"
                );
            }
        }
    }
    #[test]
    fn visit_globals_and_dynamic_match_expected() {
        let source = "(def ^:dynamic *a* 1) (def ^{:dynamic false} *b* 2) \
                      (def ^{:dynamic nil} *c* 3) (def ^{:other/dynamic true} *d* 4) \
                      (def e 5) (defprotocol P (m1 [x]) (m2 [x])) (defrecord R [f]) [*a* *b* *c* *d* e]";
        let p = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        let find_global = |name: &str| {
            GlobalId(
                p.globals
                    .iter()
                    .position(|g| g.name == name)
                    .unwrap_or_else(|| panic!("missing global {name}")),
            )
        };
        assert!(dynamic(&p, find_global("*a*")));
        assert!(!dynamic(&p, find_global("*b*")));
        assert!(!dynamic(&p, find_global("*c*")));
        assert!(!dynamic(&p, find_global("*d*")));
        assert!(!dynamic(&p, find_global("e")));

        let mut saw_protocol = false;
        let mut saw_record = false;
        for expr in &p.exprs {
            let mut visited = Vec::new();
            visit_globals(&expr.kind, |g| visited.push(g));
            match &expr.kind {
                ExprKind::DefProtocol {
                    global, methods, ..
                } => {
                    saw_protocol = true;
                    assert_eq!(visited.len(), 1 + methods.len());
                    assert_eq!(visited[0], *global);
                }
                ExprKind::DefType { global, layout, .. } => {
                    saw_record = true;
                    assert_eq!(visited[0], *global);
                    assert!(visited.contains(&layout.constructor.unwrap()));
                    assert!(visited.contains(&layout.map_constructor.unwrap()));
                }
                _ => (),
            }
        }
        assert!(saw_protocol && saw_record);
    }
    #[test]
    fn retain_rechecks_alias_after_removing_nested_redefinition() {
        let source = "(defn f [x] x) (defn dead [] (def f (fn [x] x))) (def alias f) (if false (dead) nil) 42";
        let p = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        let prepared = prepare_owned_application_with_slots(
            p,
            ApplicationOptions::new(OptimizationLevel::Advanced),
            crate::scheduler::Slots::ONE,
        );
        assert_eq!(prepared.stats().removed_definitions, 3);
    }
    #[test]
    fn simplify_skips_stable_round_tail() {
        let source = "(js/console.log (+ 1 2)) 42";
        let p = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        RETAINS.with(|count| count.set(0));
        SIMPLIFY_CALL_SHAPES.with(|count| count.set(0));
        let prepared = prepare_owned_application_with_slots(
            p,
            ApplicationOptions::new(OptimizationLevel::Advanced),
            crate::scheduler::Slots::ONE,
        );
        assert_eq!(prepared.stats().folded_expressions, 1);
        assert_eq!(prepared.stats().inlined_calls, 0);
        // Initial retain + round 0 post-fold retain; round 1 skips retain and call_shapes.
        RETAINS.with(|count| assert_eq!(count.get(), 2));
        SIMPLIFY_CALL_SHAPES.with(|count| assert_eq!(count.get(), 1));
    }

    #[test]
    fn js_regex_validator_accepts_safe_subset_and_rejects_outside() {
        let valid = |s: &str| is_known_valid_js_regex(&s.encode_utf16().collect::<Vec<_>>());
        for (pattern, expected) in [
            ("", true),
            ("^$", true),
            (r"^[\s\xa0]*$", true),
            (r"^([vV]|#|('.)|([+-]?\d+)|(?=,))", true),
            ("(?i)foo", true),
            ("(?gimsy)bar", true),
            ("(?)baz", true),
            ("[]", true),
            ("[^]", true),
            ("[a-z-]", true),
            ("[-a]", true),
            ("[--0]", true),
            (r"[\d-]", true),
            (r"[\-]", true),
            (r"[\x00-\x1f]", true),
            (r"(?:a|b)+?", true),
            (r"(?=a)(?!b)\b\B\f\n\r\t\v", true),
            (r"\^\$\\\.\*\+\?\(\)\[\]\{\}\|\/", true),
            // Syntax errors
            ("(", false),
            ("a)", false),
            ("[a", false),
            ("*", false),
            ("a*+", false),
            ("a???", false),
            ("^+", false),
            (r"\b+", false),
            ("(?=a)+", false),
            ("[z-a]", false),
            ("[a--b]", false),
            ("[--!]", false),
            (r"[\d-a]", false),
            (r"[a-\d]", false),
            (r"[a-\]]", false),
            (r"\", false),
            (r"\x1", false),
            ("(?x)abc", false),
            ("(?ii)abc", false),
            ("(?a)x", false),
            // Outside the conservative ES2021-safe subset
            ("(?d)a", false),
            ("(?u)a", false),
            ("(?<=a)b", false),
            ("(?<!a)b", false),
            ("(?<a>x)", false),
            (r"\k<a>", false),
            (r"(a)\1", false),
            ("a{1,2}", false),
            ("{", false),
            ("}", false),
            ("]", false),
            (r"\u0041", false),
            (r"\cA", false),
            (r"\p{L}", false),
            (r"\0", false),
            (r#"a\"b"#, false),
            ("😀", false),
        ] {
            assert_eq!(valid(pattern), expected, "pattern: {pattern:?}");
        }
        let nested = |n| format!("{}a{}", "(".repeat(n), ")".repeat(n));
        assert!(valid(&nested(64)));
        assert!(!valid(&nested(65)));
        assert!(valid(&"a".repeat(4096)));
        assert!(!valid(&"a".repeat(4097)));
        assert!(!is_known_valid_js_regex(&[0xD800]));
        assert!(!is_known_valid_js_regex(&[
            u16::from(b'['),
            0xD800,
            u16::from(b']')
        ]));
    }

    /// Standard immutable ECMAScript `Math` and `Number` constant property
    /// reads are inert at `Advanced` (assuming unmodified host built-ins);
    /// unknown or writable properties and unknown globals stay effectful
    /// (light-cljs-1200).
    #[test]
    fn advanced_inertness_handles_builtin_math_and_number_constants() {
        // Documented behavior: an unused def reading Math/E is dropped at Advanced.
        assert_eq!(removed("(def a Math/E) 42"), [0, 1]);
        // Pure immutable constants are dropped at Advanced, kept at Prepare.
        assert_eq!(
            removed(
                "(def a Math/E) (def b Math/PI) (def c Math/LN2) (def d Math/SQRT2) \
                 (def e (.-PI js/Math)) (def f Number/MAX_VALUE) (def g Number/EPSILON) \
                 (def h (.-MIN_SAFE_INTEGER js/Number)) 42"
            ),
            [0, 8]
        );
        // Non-constant, writable, or unknown host properties stay roots.
        for source in [
            "(def a Math/sin) 42",
            "(def a Math/customProp) 42",
            "(def a Number/prototype) 42",
            "(def a Number/isNaN) 42",
            "(def a js/UnknownGlobal) 42",
            "(def a js/UnknownGlobal.prop) 42",
            "(def a (.-foo js/Object)) 42",
        ] {
            assert_eq!(removed(source), [0, 0], "{source}");
        }
    }

    /// Freshly allocated `ArrayBuffer` and numeric TypedArray construction,
    /// non-escaping local numeric writes (`aset`), and local numeric reads
    /// (`aget`) are inert at `Advanced` (assuming unmodified host
    /// constructors); invalid sizes/offsets, non-fresh buffers, BigInt typed
    /// arrays, and non-numeric keys/values stay roots (light-cljs-1200).
    #[test]
    fn advanced_inertness_handles_fresh_typed_arrays_and_rejects_impure_or_throwing() {
        // Pure constructions, aligned views, local writes and reads.
        assert_eq!(
            removed(
                "(def a (js/ArrayBuffer.)) \
                 (def b (js/ArrayBuffer. 16)) \
                 (def c (js/Int8Array. 4)) \
                 (def d (js/Uint8Array.)) \
                 (def e (js/Uint8ClampedArray. 4)) \
                 (def f (js/Int16Array. 4)) \
                 (def g (js/Uint16Array. 4)) \
                 (def h (js/Int32Array. 4)) \
                 (def i (js/Uint32Array. 4)) \
                 (def j (js/Float32Array. 4)) \
                 (def k (js/Float64Array. 4)) 42"
            ),
            [0, 11]
        );
        assert_eq!(
            removed(
                "(def v1 (let [a (js/ArrayBuffer. 8)] (js/Uint32Array. a))) \
                 (def v2 (let [a (js/ArrayBuffer. 8)] (js/Uint32Array. a 4))) \
                 (def v3 (let [a (js/ArrayBuffer. 12)] (js/Uint32Array. a 4 2))) \
                 (def v4 (let [a (js/ArrayBuffer. 8) \
                               f (js/Float64Array. a) \
                               i (js/Uint32Array. a)] \
                           (aset i 0 1) \
                           (aset i 1 2) \
                           (+ 1 (aget f 0)))) \
                 (def v5 (let [u (js/Uint8Array. 4)] (zero? (aget u 99)))) \
                 42"
            ),
            [0, 5]
        );
        // Possibly-throwing or impure cases MUST stay roots.
        for source in [
            // Invalid / unbounded / dynamic ArrayBuffer lengths or options.
            "(def a (js/ArrayBuffer. -1)) 42",
            "(def a (js/ArrayBuffer. 1.5)) 42",
            "(def a (js/ArrayBuffer. ##NaN)) 42",
            "(def a (js/ArrayBuffer. ##Inf)) 42",
            "(def a (js/ArrayBuffer. 100000)) 42",
            "(def a (js/ArrayBuffer. 4 #js {:maxByteLength 8})) 42",
            "(def a (js/ArrayBuffer. \"4\")) 42",
            // Misaligned or out-of-range TypedArray views.
            "(def a (let [b (js/ArrayBuffer. 3)] (js/Uint32Array. b))) 42",
            "(def a (let [b (js/ArrayBuffer. 8)] (js/Uint32Array. b 2))) 42",
            "(def a (let [b (js/ArrayBuffer. 8)] (js/Uint32Array. b 12))) 42",
            "(def a (let [b (js/ArrayBuffer. 8)] (js/Uint32Array. b 4 2))) 42",
            "(def a (let [b (js/ArrayBuffer. 8)] (js/Uint32Array. b -4))) 42",
            // Excessive TypedArray length.
            "(def a (js/Float64Array. 20000)) 42",
            // BigInt typed arrays reject number writes and return BigInt.
            "(def a (js/BigInt64Array. 4)) 42",
            "(def a (js/BigUint64Array. 4)) 42",
            // Non-fresh external buffer or typed array (mutation/read observes/affects shared state).
            "(def g (js/ArrayBuffer. 8)) (def a (js/Uint32Array. g)) 42",
            "(def g (js/Uint32Array. 2)) (def a (aset g 0 1)) 42",
            "(def g (js/Uint32Array. 2)) (def a (aget g 0)) 42",
            "(defn mutate [t] (aset t 0 1)) (def g (js/Uint32Array. 2)) (def a (mutate g)) 42",
            // Non-numeric index or value in aset (can throw or call valueOf).
            "(def a (let [t (js/Uint32Array. 2)] (aset t \"length\" 99) t)) 42",
            "(def a (let [t (js/Uint32Array. 2)] (aset t 0 #js {:valueOf (fn [] 1)}) t)) 42",
            "(def a (let [t (js/Uint32Array. 2)] (aset t 0 (js/Symbol. \"x\")) t)) 42",
            // Multi-index aset/aget throws TypeError.
            "(def a (let [t (js/Uint32Array. 2)] (aset t 0 0 1) t)) 42",
            "(def a (let [t (js/Uint32Array. 2)] (aget t 0 0))) 42",
            // Out-of-bounds aget yields number|nil, not number, so `+` is rejected.
            "(def a (let [t (js/Float64Array. 1)] (+ 1 (aget t 5)))) 42",
        ] {
            assert_eq!(removed(source), [0, 0], "{source}");
        }
    }

    /// Earlier single-definition scalar globals, pure local helper calls,
    /// provably-true `assert`s, and constant `if` branches are inert at
    /// `Advanced`; failing/unknown asserts, recursion, loops, side effects,
    /// mutable/dynamic globals, and budget overflows stay roots (light-cljs-1200).
    #[test]
    fn advanced_inertness_handles_scalar_defs_pure_helpers_and_asserts() {
        // Pure scalar defs + chained pure helper calls + passing assert + fresh buffers.
        assert_eq!(
            removed(
                "(def lo-bound -1022) \
                 (def hi-bound 1023) \
                 (defn probe [] \
                   (let [a (js/ArrayBuffer. 4) \
                         i (js/Uint32Array. a) \
                         b (js/Uint8Array. a)] \
                     (aset i 0 0x33221100) \
                     (zero? (aget b 0)))) \
                 (defonce little-endian? (probe)) \
                 (def hi (if little-endian? 1 0)) \
                 (def lo (- 1 hi)) \
                 (defn pack [h l] \
                   (let [a (js/ArrayBuffer. 8) \
                         f (js/Float64Array. a) \
                         i (js/Uint32Array. a)] \
                     (aset i lo l) \
                     (aset i hi h) \
                     (aget f 0))) \
                 (defn checked-pow [n] \
                   (assert (and (>= n lo-bound) (<= n hi-bound))) \
                   (pack (bit-and (bit-shift-left (+ n 1023) 20) 0x7FF00000) 0)) \
                 (def up (checked-pow 512)) \
                 (def down (checked-pow -512)) \
                 42"
            ),
            [0, 10]
        );
        // Direct fn literal IIFE, constant-branch if skipping a throw,
        // repeated calls with distinct arguments (no stale parameter state),
        // and `BooleanHint` on a truthy boolean return.
        assert_eq!(
            removed(
                "(def a ((fn [x] (+ x 1)) 5)) \
                 (defn safe-div [x] (if (> x 0) x (throw (js/Error. \"neg\")))) \
                 (def b (safe-div 5)) \
                 (defn pos-only [x] (assert (pos? x)) x) \
                 (def c [(pos-only 1) (pos-only 2)]) \
                 (defn ^boolean always-true [] true) \
                 (def d (if (always-true) 1 (throw (js/Error. \"dead\")))) \
                 42"
            ),
            [0, 7]
        );
        // Failing assert, unknown assert, second call failing, BooleanHint on 0,
        // recursion, loops, side effects, dynamic/reassigned/forward globals,
        // arity mismatch, async, and depth cap MUST stay roots in `Inert`
        // (tested with `no_inlining` and `no_folding` so single-use wrappers or
        // constant globals are not simplified before `Inert` rejects them).
        let removed_inert_only = |source: &str| {
            let p = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
            let mut options = ApplicationOptions::new(OptimizationLevel::Advanced);
            options.no_inlining = true;
            options.no_folding = true;
            prepare_application(&p, options).stats().removed_definitions
        };
        for source in [
            "(defn f [n] (assert (and (>= n -10) (<= n 10))) n) (def a (f 20)) 42",
            "(defn f [x] (assert (pos? x)) x) (def a [(f 1) (f -1)]) 42",
            "(defn f [x] (assert (pos? x)) x) \
             (def a (f (if (zero? (aget (js/Uint8Array. 1) 0)) 1 -1))) 42",
            "(defn ^boolean zero-val [] 0) (def a (assert (zero-val))) 42",
            "(defn inf [x] (inf x)) (def a (inf 1)) 42",
            "(declare g) (defn f [x] (g x)) (defn g [x] (f x)) (def a (f 1)) 42",
            "(defn loopy [n] (loop [i n] (if (pos? i) (recur (dec i)) 0))) (def a (loopy 5)) 42",
            "(defn noisy [x] (js/console.log x) x) (def a (noisy 1)) 42",
            "(declare f) (def a (f 1)) (defn f [x] x) 42",
            "(defn f ([x] x) ([x y] (+ x y))) (def a (f 1 2 3)) 42",
            "(defn f [& xs] (count xs)) (def a (f 1 2)) 42",
            "(defn f [x] x) (set! f (fn [x] (+ x 1))) (def a (f 1)) 42",
            "(defn f [x] x) (defn f [x] (+ x 1)) (def a (f 1)) 42",
            "(defn ^:dynamic f [x] x) (binding [f (fn [x] (+ x 1))] (f 2)) (def a (f 1)) 42",
            "(defn f [x] x) (with-redefs [f (fn [x] (+ x 1))] (f 2)) (def a (f 1)) 42",
            "(defn ^:async f [x] x) (def a (f 1)) 42",
            "(declare x) (def a (+ x 1)) (def x 10) 42",
            "(def x 10) (set! x \"s\") (def a (+ x 1)) 42",
            "(def ^:dynamic *x* 10) (def a (+ *x* 1)) 42",
            "(def x 10) (def x 20) (def a (+ x 1)) 42",
            // Exceeding MAX_INERT_CALL_DEPTH (8) stays conservative.
            "(defn f0 [x] x) (defn f1 [x] (f0 x)) (defn f2 [x] (f1 x)) \
             (defn f3 [x] (f2 x)) (defn f4 [x] (f3 x)) (defn f5 [x] (f4 x)) \
             (defn f6 [x] (f5 x)) (defn f7 [x] (f6 x)) (defn f8 [x] (f7 x)) \
             (def a (f8 1)) 42",
            // Exceeding MAX_INERT_CALL_STEPS (512) inside branching pure calls stays conservative.
            "(defn b0 [x] (+ x 1)) \
             (defn b1 [x] (+ (b0 x) (b0 x) (b0 x))) \
             (defn b2 [x] (+ (b1 x) (b1 x) (b1 x))) \
             (defn b3 [x] (+ (b2 x) (b2 x) (b2 x))) \
             (defn b4 [x] (+ (b3 x) (b3 x) (b3 x))) \
             (def a (b4 1)) 42",
        ] {
            assert_eq!(removed_inert_only(source), 0, "{source}");
        }
        // Within MAX_INERT_CALL_DEPTH (8), a pure call chain is dropped by `Inert` alone.
        assert_eq!(
            removed_inert_only(
                "(defn f0 [x] x) (defn f1 [x] (f0 x)) (defn f2 [x] (f1 x)) \
                 (defn f3 [x] (f2 x)) (defn f4 [x] (f3 x)) (defn f5 [x] (f4 x)) \
                 (defn f6 [x] (f5 x)) (defn f7 [x] (f6 x)) \
                 (def a (f7 1)) 42"
            ),
            9
        );
        // Reading an earlier scalar def that itself read a changeable core var
        // (`*print-fn*`) is removable when unread, and stays pinned (not movable)
        // when retained for chunked builds.
        let p = crate::analyze(
            "(def a (boolean *print-fn*)) (def b (not a)) b",
            &crate::parse("(def a (boolean *print-fn*)) (def b (not a)) b").unwrap(),
        )
        .unwrap();
        let prepared =
            prepare_application(&p, ApplicationOptions::new(OptimizationLevel::Advanced));
        let mut top = Vec::new();
        flatten(prepared.program(), prepared.program().root, true, &mut top);
        let def_b = top
            .iter()
            .map(|(id, _)| *id)
            .find(|id| {
                matches!(
                    prepared.program().exprs[id.0].kind,
                    ExprKind::Def { global, .. } if prepared.program().globals[global.0].name == "b"
                )
            })
            .expect("retained def b");
        assert!(
            !prepared.movable(def_b),
            "def b read changeable scalar def a and must stay pinned"
        );
        assert_eq!(
            removed("(def a (boolean *print-fn*)) (def b (not a)) 42"),
            [0, 2]
        );
    }
}
