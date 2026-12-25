//! Compile-time facts for collection edits. Build on demand for one immutable
//! program and its inference, and discard after rewriting. No runtime tag or
//! ownership of a collection's backing nodes follows from these facts.
//!
//! Index reachable edges once. Fold uses backwards through let aliases, then
//! propagate origins and effects forwards in evaluation order. Both sweeps
//! use the same order for every representation. No suffix or alias walks.

use crate::analyzer::{CoreFnId, ExprId, ExprKind, LocalId, Program};
use crate::compiler_data::CompilerLiteralKind;
use crate::core_operations::Type;
use crate::edit_analysis_work::{
    record_edit_copied_or_traversed as traversed, record_edit_use_lookup as lookup,
    record_edit_visit as visit,
};
use crate::inference::{Inference, ProgramFacts};
use crate::mixed_edit_fusion::{PathKey, extract_path_key};
use crate::program_fragment::visit_children;
use std::collections::{HashMap, HashSet};

/// Provenance of ordinary runtime values. Pooled constants, public class
/// constructors, and values that may have escaped lose this proof.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Origin {
    #[default]
    Unknown,
    Nil,
    ArrayMap,
    HashMap,
    /// An array map after a possible promotion.
    Map,
    Vector,
    Set,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dispatch {
    /// Receiver dispatch only. Hashing, equality and callbacks can still run.
    Native,
    /// A candidate requiring a safe runtime check at the original call.
    /// No guarantee that such a check exists or remains valid across effects.
    NeedsGuard,
    Unknown,
}

#[derive(Clone, Copy, Debug)]
pub struct Edit {
    pub core: CoreFnId,
    pub dispatch: Dispatch,
    pub may_alias_input: bool,
    /// Only consumed as the next native edit's receiver. Says nothing about
    /// input aliases, storage sharing, or the timing of the edit itself.
    pub unobserved: bool,
    /// Safe to defer dispatch until just before that consumer's dispatch,
    /// keeping evaluation of the original operands in place.
    pub can_delay: bool,
}

/// Uses through immutable aliases. A local read that only forwards into a
/// let counts in LocalFacts, with its eventual uses counted here instead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Uses {
    pub count: usize,
    pub captured: bool,
    /// A known store may retain the value. An opaque observer can still
    /// escape it even when no direct store is visible.
    pub stored: bool,
    /// Some binding on this alias path has multiple direct uses.
    pub multiple_reads: bool,
    pub crosses_boundary: bool,
    receiver: Option<ExprId>,
}

impl Uses {
    /// Syntactic single use. A custom receiver method may itself observe it.
    pub fn sole_receiver(&self) -> Option<ExprId> {
        self.receiver
            .filter(|_| self.count == 1 && !self.multiple_reads && !self.crosses_boundary)
    }

    fn merge(&mut self, other: Self) {
        self.count = self.count.saturating_add(other.count);
        self.captured |= other.captured;
        self.stored |= other.stored;
        self.multiple_reads |= other.multiple_reads;
        self.crosses_boundary |= other.crosses_boundary;
        self.receiver = self.receiver.or(other.receiver);
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LocalFacts {
    /// Only ordinary let bindings have an immutable initializer.
    pub init: Option<ExprId>,
    pub reads: usize,
    pub captured: bool,
    pub stored: bool,
    pub loop_binding: bool,
    scope: Scope,
}

#[derive(Clone, Copy, Debug)]
pub struct ExprFacts {
    pub uses: Uses,
    pub origin: Origin,
    pub edit: Option<Edit>,
    /// Includes possible exceptions, coercions and user dispatch in operands.
    pub may_have_effects: bool,
    /// The original producer through direct, same-region let aliases.
    pub alias_of: Option<ExprId>,
    // A collision in a HAMT may compare *values* with public equality.
    scalar_keys: bool,
    scalar_values: bool,
    effect_epoch: usize,
}

impl Default for ExprFacts {
    fn default() -> Self {
        Self {
            uses: Uses::default(),
            origin: Origin::Unknown,
            edit: None,
            may_have_effects: true,
            alias_of: None,
            scalar_keys: false,
            scalar_values: false,
            effect_epoch: 0,
        }
    }
}

pub struct EditAnalysis {
    exprs: Vec<ExprFacts>,
    locals: Vec<LocalFacts>,
    standard_runtime: bool,
    #[cfg(test)]
    scratch_bytes: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct Scope {
    frame: usize,
    region: usize,
}

#[derive(Clone, Copy)]
enum Role {
    Bind,
    Receiver(ExprId),
    Store,
    /// Includes opaque calls that may return or retain an argument, such
    /// as a lookup's default or a sequence's receiver.
    Observe,
}

impl EditAnalysis {
    /// Use inference for this exact program, after the last IR rewrite.
    pub fn new(program: &Program, inference: &Inference) -> Self {
        let facts = inference.facts();
        let mut index = Self {
            exprs: vec![ExprFacts::default(); program.exprs.len()],
            locals: vec![LocalFacts::default(); program.locals.len()],
            // A core class's public properties (including EMPTY and
            // fromArrays) may be replaced independently of the operation.
            standard_runtime: facts.core_slots_runtime_only()
                && !facts.equiv_by_name()
                && !facts.has_dynamic_eval()
                && ![
                    CoreFnId::PersistentArrayMap,
                    CoreFnId::PersistentHashMap,
                    CoreFnId::PersistentVector,
                    CoreFnId::PersistentHashSet,
                    CoreFnId::Hash,
                    CoreFnId::Equal,
                ]
                .into_iter()
                .any(|op| facts.replaced(op)),
            #[cfg(test)]
            scratch_bytes: 0,
        };
        let order = index.index_uses(program, facts);
        let mut epoch = 0;
        for step in order {
            visit(1);
            match step {
                Some(id) => index.evaluate(program, inference, id, &mut epoch),
                None => epoch += 1,
            }
        }
        index
    }

    pub fn get(&self, id: ExprId) -> &ExprFacts {
        lookup(1);
        &self.exprs[id.0]
    }

    pub fn local(&self, local: LocalId) -> &LocalFacts {
        lookup(1);
        &self.locals[local.0]
    }

    #[cfg(test)]
    fn storage_bytes(&self) -> usize {
        self.scratch_bytes
            + self.exprs.capacity() * size_of::<ExprFacts>()
            + self.locals.capacity() * size_of::<LocalFacts>()
    }

    fn capture(&mut self, captures: &[LocalId]) {
        // The emitter reads capture tables even without a Local in the body.
        lookup(captures.len());
        traversed(captures.len());
        for &local in captures {
            let binding = &mut self.locals[local.0];
            binding.captured = true;
            binding.reads += 1;
            if let Some(init) = binding.init {
                let uses = &mut self.exprs[init.0].uses;
                uses.captured = true;
                uses.count += 1;
            }
        }
    }

    fn index_uses(&mut self, program: &Program, facts: &ProgramFacts) -> Vec<Option<ExprId>> {
        enum Step<'p> {
            Enter(ExprId, Scope, Role),
            Exit(ExprId),
            EnterFields(&'p [LocalId]),
            LeaveFields(&'p [LocalId]),
        }
        use Step::*;
        let mut stack = vec![Enter(program.root, Scope::default(), Role::Observe)];
        let mut order = Vec::new();
        let mut seen = vec![0u8; program.exprs.len()];
        // Like Emitter::local_value, treat a reify capture as a member
        // throughout its methods, including nested functions. Count active
        // receivers because nested reifies can capture the same local.
        let mut fields = vec![0usize; program.locals.len()];
        while let Some(step) = stack.pop() {
            let (id, scope, role) = match step {
                EnterFields(captures) | LeaveFields(captures) => {
                    traversed(captures.len());
                    lookup(captures.len());
                    for local in captures {
                        if matches!(step, EnterFields(_)) {
                            fields[local.0] += 1;
                        } else {
                            fields[local.0] -= 1;
                        }
                    }
                    continue;
                }
                Exit(id) => {
                    order.push(Some(id));
                    continue;
                }
                Enter(id, scope, role) => (id, scope, role),
            };
            visit(1);
            let expr = &mut self.exprs[id.0];
            let kind = &program.exprs[id.0].kind;
            let uses = &mut expr.uses;
            if !matches!(role, Role::Bind) {
                uses.count += 1;
            }
            match role {
                Role::Receiver(call) => uses.receiver = Some(call),
                Role::Store => uses.stored = true,
                _ => {}
            }
            if let ExprKind::Local(local) = kind {
                lookup(2);
                expr.may_have_effects =
                    fields[local.0] != 0 || program.field_bindings.contains_key(local);
                let binding = &mut self.locals[local.0];
                binding.reads += 1;
                binding.stored |= uses.stored;
                uses.crosses_boundary |= binding.loop_binding;
                if binding.init.is_some() {
                    uses.crosses_boundary |= binding.scope.region != scope.region;
                    uses.captured |= binding.scope.frame != scope.frame;
                    binding.captured |= uses.captured;
                }
            }
            if seen[id.0] != 0 {
                // A shared subtree can execute under different parents.
                // Mark descendants below in reverse topological order. Keep
                // a timing barrier here even though we skip the second walk.
                seen[id.0] = 2;
                order.push(None);
                continue;
            }
            seen[id.0] = 1;
            // Finish screening the whole program before proving any edit.
            // A later form can install a setter before an earlier fn runs.
            if self.standard_runtime && may_change_collection_runtime(program, kind) {
                self.standard_runtime = false;
            }
            stack.push(Exit(id));
            let start = stack.len();
            let boundary = Scope {
                region: id.0 + 1,
                ..scope
            };
            match kind {
                ExprKind::Loop { bindings, .. } => {
                    for &(local, _) in bindings {
                        self.locals[local.0].loop_binding = true;
                    }
                    visit_children(kind, |child| {
                        stack.push(Enter(child, boundary, Role::Observe))
                    });
                }
                ExprKind::Let { bindings, body } => {
                    for &(local, init) in bindings {
                        self.locals[local.0].init = Some(init);
                        self.locals[local.0].scope = scope;
                        stack.push(Enter(init, scope, Role::Bind));
                    }
                    stack.push(Enter(*body, scope, Role::Observe));
                }
                ExprKind::Call { callee, args } | ExprKind::Construct { callee, args } => {
                    let core = resolved_core(program, facts, *callee);
                    let call = matches!(kind, ExprKind::Call { .. });
                    let scope = if call { scope } else { boundary };
                    let edit = call && core.is_some_and(|op| valid_edit(op, args.len()));
                    stack.push(Enter(*callee, scope, Role::Observe));
                    for (i, &arg) in args.iter().enumerate() {
                        let role = if i == 0 && edit {
                            Role::Receiver(id)
                        } else if core.is_some_and(|op| stores_argument(op, i, args.len())) {
                            Role::Store
                        } else {
                            Role::Observe
                        };
                        stack.push(Enter(arg, scope, role));
                    }
                }
                ExprKind::Fn { methods, .. } => {
                    for method in methods {
                        self.capture(&method.captures);
                        let frame = method.body.0 + 1;
                        stack.push(Enter(
                            method.body,
                            Scope {
                                frame,
                                region: frame,
                            },
                            Role::Observe,
                        ));
                    }
                }
                ExprKind::Reify {
                    metadata,
                    captures,
                    methods,
                } => {
                    self.capture(captures);
                    if let Some(meta) = metadata {
                        stack.push(Enter(*meta, boundary, Role::Store));
                    }
                    stack.push(EnterFields(captures));
                    for (_, method) in methods {
                        self.capture(&method.captures);
                        let frame = method.body.0 + 1;
                        stack.push(Enter(
                            method.body,
                            Scope { frame, ..boundary },
                            Role::Observe,
                        ));
                    }
                    stack.push(LeaveFields(captures));
                }
                ExprKind::ExtendType { methods, .. } | ExprKind::DefType { methods, .. } => {
                    for (_, method) in methods {
                        self.capture(&method.captures);
                    }
                    visit_children(kind, |child| {
                        stack.push(Enter(
                            child,
                            Scope {
                                frame: child.0 + 1,
                                ..boundary
                            },
                            Role::Observe,
                        ));
                    });
                }
                _ => {
                    let role = match kind {
                        // The js-obj macro emits an object template for
                        // literal keys and unchecked-set for dynamic keys.
                        ExprKind::JsTemplate { segments, .. }
                            if segments.first().is_some_and(|s| s == "({")
                                && segments.last().is_some_and(|s| s == "})") =>
                        {
                            Role::Store
                        }
                        ExprKind::Map(_)
                        | ExprKind::Set(_)
                        | ExprKind::Vector(_)
                        | ExprKind::List(_)
                        | ExprKind::ReaderLiteral {
                            kind:
                                CompilerLiteralKind::JsArray
                                | CompilerLiteralKind::JsObject
                                | CompilerLiteralKind::Queue,
                            ..
                        }
                        | ExprKind::LiteralMap(_)
                        | ExprKind::LiteralSet(_)
                        | ExprKind::Def { .. }
                        | ExprKind::SetGlobal { .. }
                        | ExprKind::WithMeta { .. } => Role::Store,
                        _ => Role::Observe,
                    };
                    // Never link uses through joins, loop/recur, exception
                    // handlers, raw JS or other unsupported evaluation orders.
                    let child_scope = if matches!(kind, ExprKind::Vector(_) | ExprKind::Do(_)) {
                        scope
                    } else {
                        boundary
                    };
                    visit_children(kind, |child| stack.push(Enter(child, child_scope, role)));
                }
            }
            traversed(stack.len() - start);
            stack[start..].reverse();
        }

        #[cfg(test)]
        {
            self.scratch_bytes = stack.capacity() * size_of::<Step>()
                + order.capacity() * size_of::<Option<ExprId>>()
                + fields.capacity() * size_of::<usize>()
                + seen.capacity() * size_of::<u8>();
        }
        for &id in order.iter().rev().flatten() {
            visit(1);
            let kind = &program.exprs[id.0].kind;
            if seen[id.0] == 2 {
                self.exprs[id.0].uses.crosses_boundary = true;
                // A shared local can be read with a different receiver.
                self.exprs[id.0].may_have_effects = true;
                visit_children(kind, |child| {
                    traversed(1);
                    seen[child.0] = 2;
                });
            }
            let uses = self.exprs[id.0].uses;
            if let ExprKind::Local(local) = kind
                && let Some(init) = self.local(*local).init
            {
                // A second direct read, even a dead alias, prevents removing
                // the binding. Never scan the rest of a let for later reads.
                let binding = &mut self.locals[local.0];
                binding.stored |= uses.stored;
                binding.captured |= uses.captured;
                let source = &mut self.exprs[init.0].uses;
                source.merge(uses);
                source.multiple_reads |= binding.reads != 1;
            }
        }
        order
    }

    fn evaluate(
        &mut self,
        program: &Program,
        inference: &Inference,
        id: ExprId,
        epoch: &mut usize,
    ) {
        let facts = inference.facts();
        let mut value = self.exprs[id.0];
        match &program.exprs[id.0].kind {
            ExprKind::Nil => {
                value.origin = Origin::Nil;
                value.scalar_keys = true;
                value.scalar_values = true;
                value.may_have_effects = false;
            }
            ExprKind::Bool(_)
            | ExprKind::Number(_)
            | ExprKind::String(_)
            | ExprKind::Keyword(_) => {
                value.may_have_effects = false;
            }
            ExprKind::CoreFn(core) => value.may_have_effects = facts.replaced(*core),
            ExprKind::Local(local) => {
                if !value.may_have_effects
                    && let Some(init) = self.local(*local).init
                {
                    let bound = self.get(init);
                    if !value.uses.crosses_boundary && !bound.uses.crosses_boundary {
                        value.alias_of = Some(bound.alias_of.unwrap_or(init));
                        if bound.uses.sole_receiver().is_some() {
                            value.origin = bound.origin;
                            value.scalar_keys = bound.scalar_keys;
                            value.scalar_values = bound.scalar_values;
                        }
                    }
                }
            }
            ExprKind::Map(items) | ExprKind::Vector(items) | ExprKind::Set(items) => {
                // A constant literal (even a unique site inside a function)
                // may be pooled and have escaped on a previous invocation.
                traversed(items.len());
                if items.iter().any(|i| {
                    matches!(
                        program.exprs[i.0].kind,
                        ExprKind::Local(_) | ExprKind::Call { .. } | ExprKind::Global(_)
                    )
                }) {
                    let origin = match program.exprs[id.0].kind {
                        ExprKind::Map(_) if items.len() <= 16 => Origin::ArrayMap,
                        ExprKind::Map(_) => Origin::HashMap,
                        ExprKind::Vector(_) => Origin::Vector,
                        _ => Origin::Set,
                    };
                    self.constructor(program, &mut value, origin, items);
                }
            }
            ExprKind::Call { callee, args } => {
                if let Some(core) = resolved_core(program, facts, *callee) {
                    match core {
                        CoreFnId::ArrayMap | CoreFnId::HashMap if args.len().is_multiple_of(2) => {
                            let origin = if core == CoreFnId::ArrayMap {
                                Origin::ArrayMap
                            } else {
                                Origin::HashMap
                            };
                            self.constructor(program, &mut value, origin, args);
                        }
                        CoreFnId::Vector => {
                            self.constructor(program, &mut value, Origin::Vector, args)
                        }
                        CoreFnId::HashSet => {
                            self.constructor(program, &mut value, Origin::Set, args)
                        }
                        _ if valid_edit(core, args.len()) => {
                            self.edit(program, inference, id, core, args, *epoch);
                            value = self.exprs[id.0];
                        }
                        _ => {}
                    }
                }
            }
            // A control-flow boundary is a barrier even if inference knows
            // the result type. In particular do not follow loop initializers.
            _ => {}
        }
        if value.may_have_effects {
            *epoch += 1;
        }
        value.effect_epoch = *epoch;
        self.exprs[id.0] = value;
    }

    fn constructor(
        &self,
        program: &Program,
        value: &mut ExprFacts,
        origin: Origin,
        items: &[ExprId],
    ) {
        if !self.standard_runtime {
            return;
        }
        traversed(items.len());
        value.origin = origin;
        value.scalar_keys = match origin {
            Origin::Vector => true,
            Origin::Set => items.iter().all(|&i| scalar(program, i)),
            _ => items.iter().step_by(2).all(|&i| scalar(program, i)),
        };
        value.scalar_values = items.iter().skip(1).step_by(2).all(|&i| scalar(program, i));
        value.may_have_effects =
            !value.scalar_keys || items.iter().any(|&i| self.get(i).may_have_effects);
    }

    fn edit(
        &mut self,
        program: &Program,
        inference: &Inference,
        id: ExprId,
        core: CoreFnId,
        args: &[ExprId],
        epoch: usize,
    ) {
        let input = *self.get(args[0]);
        let source = input.alias_of.unwrap_or(args[0]);
        let producer = *self.get(source);
        let dispatch = if !self.standard_runtime
            || input.uses.crosses_boundary
            || producer.uses.crosses_boundary
        {
            Dispatch::Unknown
        } else {
            dispatch(program, inference, core, source, args[0], input.origin)
        };
        let mut edit = Edit {
            core,
            dispatch,
            may_alias_input: true,
            unobserved: false,
            can_delay: false,
        };
        let native = dispatch == Dispatch::Native;
        traversed(args.len());
        let operands_safe = args.iter().all(|&i| !self.get(i).may_have_effects);
        let result = &mut self.exprs[id.0];
        if native {
            // Keep no-op results conservative. Even a known fresh wrapper may
            // share the entire underlying trie with a retained input.
            result.origin = input.origin;
            result.scalar_keys = input.scalar_keys;
            result.scalar_values = input.scalar_values;
            match core {
                _ if args.len() == 1 => result.may_have_effects = !operands_safe,
                CoreFnId::Assoc | CoreFnId::Update if input.origin != Origin::Vector => {
                    result.origin = match input.origin {
                        Origin::Nil if args.len() == 3 => Origin::ArrayMap,
                        Origin::HashMap => Origin::HashMap,
                        _ => Origin::Map,
                    };
                    result.scalar_keys &= args[1..].iter().step_by(2).all(|&k| scalar(program, k));
                    result.scalar_values &= core == CoreFnId::Assoc
                        && args[2..].iter().step_by(2).all(|&v| scalar(program, v));
                    edit.may_alias_input = core != CoreFnId::Assoc;
                    // Promotion can hash every existing key. A collision in
                    // a HAMT can additionally invoke equality on an old value.
                    // The first pair on nil only stores its value.
                    let first_pair = input.origin == Origin::Nil && args.len() == 3;
                    result.may_have_effects = core != CoreFnId::Assoc
                        || !operands_safe
                        || !result.scalar_keys
                        || (!first_pair && !result.scalar_values);
                }
                CoreFnId::Dissoc | CoreFnId::Disj => {
                    result.may_have_effects = !operands_safe
                        || !input.scalar_keys
                        || !args[1..].iter().all(|&k| scalar(program, k));
                }
                CoreFnId::Conj if input.origin == Origin::Vector => {
                    edit.may_alias_input = false;
                    result.may_have_effects = !operands_safe;
                }
                CoreFnId::Conj if input.origin == Origin::Set => {
                    result.scalar_keys &= args[1..].iter().all(|&k| scalar(program, k));
                    result.may_have_effects = !operands_safe || !result.scalar_keys;
                }
                _ => result.origin = Origin::Unknown,
            }
        }
        result.edit = Some(edit);
        if producer.uses.sole_receiver() == Some(id)
            && let Some(previous) = &mut self.exprs[source.0].edit
        {
            // Returning the receiver unchanged could expose it via the result.
            previous.unobserved =
                native && !edit.may_alias_input && previous.dispatch == Dispatch::Native;
            previous.can_delay =
                previous.unobserved && !producer.may_have_effects && producer.effect_epoch == epoch;
        }
    }
}

#[doc(hidden)]
pub type KeywordAssocs = HashMap<ExprId, Vec<ExprId>>;

fn assoc_args(program: &Program, id: ExprId) -> Option<&[ExprId]> {
    let ExprKind::Call { callee, args } = &program.exprs[id.0].kind else {
        return None;
    };
    (matches!(
        program.exprs[callee.0].kind,
        ExprKind::CoreFn(CoreFnId::Assoc)
    ) && valid_edit(CoreFnId::Assoc, args.len()))
    .then_some(args)
}

fn simple_item(program: &Program, item: ExprId) -> bool {
    scalar(program, item) || matches!(program.exprs[item.0].kind, ExprKind::Local(_))
}

/// Start at the innermost call and follow the sole receiver edges outwards.
/// Only a literal or a direct constructor can start a batch. In particular,
/// never try the remaining suffix after a late rejection. Leave the IR intact
/// for other analyses, and build the use index only on a plausible match.
#[doc(hidden)]
pub fn keyword_assocs(program: &Program, inference: &Inference) -> KeywordAssocs {
    let facts = inference.facts();
    let mut batches = HashMap::new();
    if !facts.core_slots_runtime_only() || facts.replaced(CoreFnId::Assoc) {
        return batches;
    }
    let mut analysis = None;
    for &id in facts.nested_assocs() {
        visit(1);
        // Recheck the IDs after the earlier rewrites. Cheap exclusions here
        // avoid indexing a large program for e.g. (assoc (assoc ...) :k (f)).
        let Some(outer) = assoc_args(program, id) else {
            continue;
        };
        let Some(inner) = assoc_args(program, outer[0]) else {
            continue;
        };
        if [inner, outer].iter().any(|args| {
            !matches!(program.exprs[args[1].0].kind, ExprKind::Keyword(_))
                || !simple_item(program, args[2])
        }) {
            continue;
        }
        let base = inner[0];
        let items = match &program.exprs[base.0].kind {
            ExprKind::Nil => &[][..],
            ExprKind::Map(items) => items.as_slice(),
            ExprKind::Call { callee, args }
                if matches!(
                    program.exprs[callee.0].kind,
                    ExprKind::CoreFn(CoreFnId::ArrayMap | CoreFnId::HashMap)
                ) =>
            {
                args.as_slice()
            }
            _ => continue,
        };
        let index = analysis.get_or_insert_with(|| EditAnalysis::new(program, inference));
        if !index.standard_runtime {
            break;
        }
        if let Some((last, args)) = index.keyword_batch(program, inference, outer[0], base, items) {
            batches.insert(last, args);
        }
    }
    batches
}

impl EditAnalysis {
    fn keyword_batch(
        &self,
        program: &Program,
        inference: &Inference,
        mut call: ExprId,
        base: ExprId,
        items: &[ExprId],
    ) -> Option<(ExprId, Vec<ExprId>)> {
        let input = self.get(base);
        if !matches!(
            input.origin,
            Origin::Nil | Origin::ArrayMap | Origin::HashMap
        ) || input.may_have_effects
            || input.uses.sole_receiver() != Some(call)
        {
            return None;
        }
        let mut args = vec![base];
        let mut keys = HashSet::new();
        let first = call;
        loop {
            let value = self.get(call);
            let edit = value.edit?;
            if edit.dispatch != Dispatch::Native {
                return None;
            }
            let pairs = &assoc_args(program, call)?[1..];
            // Flattening existing variadics must not approach the engine's
            // argument limit. Bound both the proof and the emitted call.
            if args.len() + pairs.len() > 1 + 2 * 128 {
                return None;
            }
            traversed(pairs.len());
            for &[key, item] in pairs.as_chunks::<2>().0 {
                let key @ PathKey::Keyword(..) = extract_path_key(program, key)? else {
                    return None;
                };
                if !keys.insert(key)
                    || !simple_item(program, item)
                    || self.get(item).may_have_effects
                {
                    return None;
                }
                // Only later calls move reads across a dispatch. Even a
                // keyword's cached hash can run a coercion that writes a
                // parameter through the function's arguments object.
                if call != first
                    && let ExprKind::Local(local) = program.exprs[item.0].kind
                    && inference.pinned(local)
                {
                    return None;
                }
            }
            args.extend_from_slice(pairs);
            let Some(next) = value
                .uses
                .sole_receiver()
                .filter(|&id| assoc_args(program, id).is_some_and(|a| a[0] == call))
            else {
                break;
            };
            if !edit.unobserved {
                return None;
            }
            call = next;
        }
        if call == first {
            return None;
        }
        // can_delay conservatively includes value equality on a HAMT
        // collision. A local value need not itself be scalar when no edit
        // can compare it: either the map stays small or every key is new.
        // The constructor proof already excluded non-scalar keys and effects.
        if !self.get(call).scalar_values
            && (input.origin == Origin::HashMap || items.len() / 2 + keys.len() > 8)
        {
            traversed(items.len());
            for &id in items.iter().step_by(2) {
                if matches!(program.exprs[id.0].kind, ExprKind::Keyword(_))
                    && keys.contains(&extract_path_key(program, id)?)
                {
                    return None;
                }
            }
        }
        Some((call, args))
    }
}

/// ProgramFacts checks named protocol writes and replacement of core vars.
/// Interop can also install a setter on a collection prototype under a key
/// discovered at runtime. Even construction from nil can then expose `this`.
/// Reject opaque JS, computed member access, member writes through aliases
/// and references to reflection APIs (which can themselves be aliased).
fn may_change_collection_runtime(program: &Program, kind: &ExprKind) -> bool {
    use CoreFnId::{
        AGet, ASet, CheckedAGet, CheckedAGetStrict, CheckedASet, CheckedASetStrict, JsDelete,
        JsInvoke, UncheckedGet, UncheckedSet,
    };
    let reflective = |name: &str| {
        matches!(
            name,
            "prototype"
                | "__proto__"
                | "__defineGetter__"
                | "__defineSetter__"
                | "getPrototypeOf"
                | "setPrototypeOf"
                | "defineProperty"
                | "defineProperties"
                | "getOwnPropertyDescriptor"
                | "getOwnPropertyDescriptors"
                | "assign"
                | "Reflect"
        )
    };
    let member = |target: ExprId| {
        matches!(
            program.exprs[target.0].kind,
            ExprKind::Property { .. } | ExprKind::JsIndex { .. } | ExprKind::JsGlobal(_)
        )
    };
    match kind {
        ExprKind::JsTemplate { .. }
        | ExprKind::JsDelete { .. }
        | ExprKind::CoreFn(
            AGet | CheckedAGet | CheckedAGetStrict | UncheckedGet | ASet | CheckedASet
            | CheckedASetStrict | UncheckedSet | JsInvoke | JsDelete,
        ) => true,
        ExprKind::SetGlobal { target, .. } => member(*target),
        ExprKind::Binding { bindings, .. } => {
            traversed(bindings.len());
            bindings.iter().any(|&(target, _)| member(target))
        }
        ExprKind::JsIndex { indices, .. } => {
            traversed(indices.len());
            indices
                .iter()
                .any(|i| !matches!(program.exprs[i.0].kind, ExprKind::Number(_)))
        }
        ExprKind::JsGlobal(global) => {
            let path = &program.js_globals[global.0].path;
            traversed(path.len());
            path.iter().any(|name| reflective(name))
        }
        ExprKind::Property { property: name, .. }
        | ExprKind::MethodCall { method: name, .. }
        | ExprKind::QualifiedMethod {
            method: Some(name), ..
        } => reflective(name),
        _ => false,
    }
}

fn scalar(program: &Program, id: ExprId) -> bool {
    matches!(
        program.exprs[id.0].kind,
        ExprKind::Nil
            | ExprKind::Bool(_)
            | ExprKind::Number(_)
            | ExprKind::String(_)
            | ExprKind::Keyword(_)
    )
}

fn resolved_core(program: &Program, facts: &ProgramFacts, callee: ExprId) -> Option<CoreFnId> {
    let ExprKind::CoreFn(core) = program.exprs[callee.0].kind else {
        return None;
    };
    (!facts.replaced(core)).then_some(core)
}

fn stores_argument(core: CoreFnId, index: usize, arity: usize) -> bool {
    use CoreFnId::*;
    match core {
        Assoc | AssocIn | Conj => index != 0,
        List | ListStar | Cons | Vector | HashSet | ArrayMap | HashMap | SortedMap
        | SortedMapBy | SortedSet | SortedSetBy | Array | Iterate | ChunkCons => true,
        // Public collection constructors can retain fields without giving
        // the resulting instance a native dispatch proof.
        ListType | ConsType | IndexedSeq | MapEntry | PersistentQueue | PersistentVector
        | PersistentArrayMap | PersistentHashMap | PersistentHashSet | PersistentTreeMap
        | PersistentTreeSet | PersistentTreeMapSeq | SubvecType | RepeatType | IterateType
        | CycleType | LazySeq => true,
        JsObj => index % 2 == 1,
        Repeat => index + 1 == arity,
        _ => false,
    }
}

fn valid_edit(core: CoreFnId, arity: usize) -> bool {
    match core {
        CoreFnId::Assoc => arity >= 3 && arity % 2 == 1,
        CoreFnId::Dissoc | CoreFnId::Conj | CoreFnId::Disj => arity >= 1,
        CoreFnId::Update | CoreFnId::UpdateIn => arity >= 3,
        CoreFnId::AssocIn => arity == 3,
        _ => false,
    }
}

fn dispatch(
    program: &Program,
    inference: &Inference,
    core: CoreFnId,
    source: ExprId,
    receiver: ExprId,
    origin: Origin,
) -> Dispatch {
    use CoreFnId::{
        Assoc, AssocIn, Conj, Disj, Dissoc, Get, SortedMap, SortedMapBy, SortedSet, SortedSetBy,
        Update, UpdateIn,
    };
    use Origin as O;
    let facts = inference.facts();
    if matches!(core, AssocIn | UpdateIn)
        || (core == Update && (facts.replaced(Get) || facts.replaced(Assoc)))
    {
        return Dispatch::Unknown;
    }
    let native = match core {
        Assoc | Update => matches!(
            origin,
            O::Nil | O::Map | O::ArrayMap | O::HashMap | O::Vector
        ),
        Dissoc => matches!(origin, O::Nil | O::Map | O::ArrayMap | O::HashMap),
        Conj => matches!(origin, O::Vector | O::Set),
        Disj => matches!(origin, O::Set),
        _ => false,
    };
    if native {
        return Dispatch::Native;
    }
    // The inferred class can rule out a guard but cannot prove ordinary
    // dispatch. Explicit public constructors and sorted collections fail shut.
    match program.exprs[source.0].kind {
        ExprKind::Construct { .. }
        | ExprKind::Reify { .. }
        | ExprKind::Loop { .. }
        | ExprKind::If { .. }
        | ExprKind::Try { .. }
        | ExprKind::Case { .. } => return Dispatch::Unknown,
        ExprKind::Call { callee, .. }
            if matches!(
                program.exprs[callee.0].kind,
                ExprKind::CoreFn(SortedMap | SortedMapBy | SortedSet | SortedSetBy)
            ) =>
        {
            return Dispatch::Unknown;
        }
        _ => {}
    }
    let supported = match core {
        Assoc | Update => Type::MAP.union(Type::VECTOR),
        Dissoc => Type::MAP,
        Conj => Type::VECTOR.union(Type::SET),
        Disj => Type::SET,
        _ => Type::NEVER,
    };
    let ty = inference.ty(receiver);
    if !ty.is_never() && supported.contains(ty) {
        Dispatch::NeedsGuard
    } else {
        Dispatch::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit_analysis_work::{
        NearLinearBound, assert_near_linear_counts, check_near_linear, measure,
    };
    use crate::{analyze, call_shapes::closed_functions, parse};
    use std::fmt::Write;

    fn analyze_source(source: &str) -> (Program, Inference) {
        let program = analyze(source, &parse(source).unwrap()).unwrap();
        let inference = infer(&program);
        (program, inference)
    }

    fn infer(program: &Program) -> Inference {
        let top = match &program.exprs[program.root.0].kind {
            ExprKind::Do(items) => items.as_slice(),
            _ => std::slice::from_ref(&program.root),
        };
        let facts = ProgramFacts::new(program, top);
        Inference::new(program, facts, &closed_functions(program, &[]))
    }

    fn chain(n: usize, operand: &str, escape: bool) -> String {
        let mut source = String::from("(let [m0 (array-map)\n");
        for i in 0..n {
            writeln!(source, "a{i} m{i} m{} (assoc a{i} :k {i})", i + 1).unwrap();
        }
        let stored = if escape { "m1" } else { "nil" };
        write!(source, "] [(assoc m{n} :end {operand}) {stored}])").unwrap();
        source
    }

    #[test]
    fn effectful_outer_operand_and_raw_js_do_not_require_a_use_index() {
        for (source, candidates) in [
            ("(fn [x] (assoc (assoc {:a x} :b 2) :c (js/f)))", 1),
            (
                r#"(fn [x] (assoc (assoc {:a x} :b 2) :c 3)) (js* "work()")"#,
                0,
            ),
        ] {
            let (program, inference) = analyze_source(source);
            let (batches, report) = measure(|| keyword_assocs(&program, &inference));
            assert!(batches.is_empty());
            assert_eq!(report.edit_analysis.visits, candidates);
            assert_eq!(report.edit_analysis.use_lookups, 0);
        }
    }

    #[test]
    fn keyword_batches_only_move_stable_local_reads() {
        let (program, inference) = analyze_source(
            "(fn [x]
               [(js-arguments)
                (assoc (assoc nil :a x) :b 2)
                (assoc (assoc (assoc nil :a 1) :b 2) :c 3 :d x)
                (fn [y] (assoc (assoc nil :a 1) :b y))
                (fn [] (assoc (assoc nil :a 1) :b x))])",
        );
        let batches = keyword_assocs(&program, &inference);
        // x is safe in the first call, and y belongs to another function.
        // Neither a later variadic pair nor a closure can read x early.
        assert_eq!(batches.len(), 2);
        for args in batches.values() {
            assert_eq!(args.len(), 5);
            if let ExprKind::Local(local) = program.exprs[args[4].0].kind {
                assert_eq!(program.locals[local.0].name, "y");
            }
        }
    }

    #[test]
    fn keyword_batches_visit_each_chain_once_including_late_rejections() {
        for reject in [false, true] {
            let mut work = Vec::new();
            for n in [8, 16, 32, 64] {
                let mut source = format!("(fn [x] {}{{:seed x}}", "(assoc ".repeat(n));
                for i in 0..n {
                    let key = if reject && i + 1 == n { 0 } else { i };
                    write!(source, " :k{key} x)").unwrap();
                }
                source.push(')');
                let (program, inference) = analyze_source(&source);
                let (batches, report) = measure(|| keyword_assocs(&program, &inference));
                if reject {
                    assert!(batches.is_empty());
                } else {
                    assert_eq!(batches.len(), 1);
                    assert_eq!(batches.values().next().unwrap().len(), 1 + 2 * n);
                }
                work.push((n, report.edit_analysis));
            }
            assert_near_linear_counts("keyword assoc", &work, NearLinearBound::default());
        }
    }

    #[test]
    fn late_rejection_has_linear_work_and_storage() {
        for (label, operand, escape) in [
            ("late escape", "(js/f)", true),
            ("late effect only", "(js/f)", false),
            ("uninterrupted", "1", false),
        ] {
            let mut work = Vec::new();
            let mut storage = Vec::new();
            for n in [128, 256, 512, 1024, 2048] {
                let (program, inference) = analyze_source(&chain(n, operand, escape));
                let (facts, report) = measure(|| EditAnalysis::new(&program, &inference));
                let first = facts.get(init(&program, "m1"));
                if escape {
                    assert!(first.uses.stored);
                    assert_eq!(first.uses.count, 2);
                    assert_eq!(first.uses.sole_receiver(), None);
                } else {
                    assert!(first.edit.unwrap().can_delay);
                }
                let last = facts.get(init(&program, &format!("m{n}")));
                assert!(last.uses.sole_receiver().is_some(), "{last:?}");
                assert_eq!(last.edit.unwrap().unobserved, !escape);
                assert_eq!(last.edit.unwrap().can_delay, operand == "1");
                work.push((n, report.edit_analysis));
                storage.push((n, facts.storage_bytes() as u64));
            }
            assert_near_linear_counts(label, &work, NearLinearBound::default());
            check_near_linear(label, &storage, NearLinearBound::default()).unwrap();
        }
    }

    fn init(program: &Program, name: &str) -> ExprId {
        program
            .exprs
            .iter()
            .find_map(|expr| {
                let ExprKind::Let { bindings, .. } = &expr.kind else {
                    return None;
                };
                bindings
                    .iter()
                    .find_map(|&(l, id)| (program.locals[l.0].name == name).then_some(id))
            })
            .unwrap_or_else(|| panic!("no binding for {name}"))
    }

    fn binding(source: &str, name: &str) -> ExprFacts {
        let (program, inference) = analyze_source(source);
        let analysis = EditAnalysis::new(&program, &inference);
        *analysis.get(init(&program, name))
    }

    #[test]
    fn repeated_edges_count_again_and_cannot_hide_intervening_effects() {
        // Models sharing after an IR rewrite. Index the shared subtree only
        // once but account for evaluation at both sites.
        let source = "(let [before (js/f) m (assoc nil :a 1) between (js/f)
                            r (assoc m :b 2) v [r r]] v)";
        let mut program = analyze(source, &parse(source).unwrap()).unwrap();
        let before = init(&program, "before");
        let vector = init(&program, "v");
        for expr in program.exprs.iter_mut() {
            if let ExprKind::Let { bindings, .. } = &mut expr.kind {
                bindings[2].1 = before;
            }
        }
        let ExprKind::Vector(items) = &mut program.exprs[vector.0].kind else {
            unreachable!()
        };
        items[1] = items[0];
        let analysis = EditAnalysis::new(&program, &infer(&program));
        assert_eq!(analysis.get(init(&program, "r")).uses.count, 2);
        assert!(!analysis.get(init(&program, "m")).edit.unwrap().can_delay);
    }

    #[test]
    fn prepared_program_and_emission_are_unchanged() {
        use crate::{ApplicationOptions, OptimizationLevel, prepare_application};
        let source = "(defn run [x] (assoc (assoc (array-map) :x x) :b 2))
                      [(run (js/f)) (run (js/g))]";
        let (program, _) = analyze_source(source);
        let application = prepare_application(
            &program,
            ApplicationOptions::new(OptimizationLevel::Advanced),
        );
        let before = application.emit_js();
        let analysis = EditAnalysis::new(application.program(), application.inference().unwrap());
        assert!(analysis.exprs.iter().any(|v| v.edit.is_some()));
        assert_eq!(before, application.emit_js());
    }

    #[test]
    fn links_nested_edits_and_immutable_aliases_by_identity() {
        let (program, inference) = analyze_source(
            "(let [m (assoc nil :a 1) a m m 42 b a
                   end (assoc (assoc b :b 2) :c 3)] [end m])",
        );
        let analysis = EditAnalysis::new(&program, &inference);
        let first = init(&program, "m");
        let alias = init(&program, "b");
        assert_eq!(analysis.get(alias).alias_of, Some(first));
        assert_eq!(analysis.get(alias).origin, Origin::ArrayMap);
        let facts = analysis.get(first);
        assert_eq!(facts.uses.count, 1);
        assert!(facts.edit.unwrap().can_delay);
        let nested = analysis.get(facts.uses.sole_receiver().unwrap());
        assert_eq!(nested.uses.sole_receiver(), Some(init(&program, "end")));
        assert!(nested.edit.unwrap().unobserved);
        assert!(nested.edit.unwrap().can_delay);
        let end = analysis.get(init(&program, "end"));
        assert!(end.uses.stored);
        assert!(!end.edit.unwrap().unobserved);
    }

    #[test]
    fn distinguishes_native_dispatch_from_type_hints_and_unknown_receivers() {
        use Dispatch::*;
        for (receiver, expected) in [
            ("nil", Native),
            ("(array-map :seed 1)", Native),
            ("{:a x :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8 :i 9}", Native),
            // The macro uses public .fromArrays or shared .-EMPTY.
            ("(hash-map :seed 1)", Unknown),
            ("(hash-map)", Unknown),
            ("{:seed x}", Native),
            ("{}", NeedsGuard),
            ("{:pooled 1}", NeedsGuard),
            ("(sorted-map)", Unknown),
            ("(js/f)", Unknown),
            ("(if x (array-map) (hash-map))", Unknown),
            ("(new PersistentArrayMap nil 0 #js [] nil)", Unknown),
        ] {
            let source = format!("(fn [x] (let [r (assoc {receiver} :k 1)] r))");
            let result = binding(&source, "r");
            assert_eq!(result.edit.unwrap().dispatch, expected, "{receiver}");
            if expected != Native {
                assert_eq!(result.origin, Origin::Unknown);
                assert!(result.may_have_effects);
                assert!(result.edit.unwrap().may_alias_input);
            }
        }
    }

    #[test]
    fn origins_and_aliasing_cover_more_than_one_representation() {
        for (op, origin, aliases) in [
            ("(assoc nil :a 1)", Origin::ArrayMap, false),
            (
                "(assoc {:a x :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8 :i 9} :a 1)",
                Origin::HashMap,
                false,
            ),
            (
                "(assoc (array-map :a 1 :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8) :i 9)",
                Origin::Map,
                false,
            ),
            ("(conj (vector 1) 2)", Origin::Vector, false),
            ("(conj (vector 1))", Origin::Vector, true),
            ("(disj (hash-set 1) 2)", Origin::Set, true),
            ("(dissoc (array-map) :absent)", Origin::ArrayMap, true),
        ] {
            let facts = binding(&format!("(fn [x] (let [r {op}] r))"), "r");
            let edit = facts.edit.unwrap();
            assert_eq!(edit.dispatch, Dispatch::Native, "{op}");
            assert_eq!(facts.origin, origin, "{op}");
            assert_eq!(edit.may_alias_input, aliases, "{op}");
        }
        let result = binding("(let [m (assoc nil :x 1) same (dissoc m)] [same])", "m");
        assert!(result.uses.sole_receiver().is_some());
        assert!(!result.edit.unwrap().unobserved);
    }

    #[test]
    fn sole_receiver_does_not_prove_safe_timing() {
        // Storing a parameter in the first array-map entry doesn't inspect it.
        let first = binding("(fn [x] (let [m (assoc nil :a x)] (assoc m :b 2)))", "m");
        assert!(first.edit.unwrap().can_delay);
        for body in [
            "(assoc m :b (js/f))",
            "(assoc m (.-key js/obj) 2)",
            "(do (js/f) (assoc m :b 2))",
            "(let [x (throw (js/Error.))] (assoc m :b x))",
        ] {
            let source = format!("(let [m (assoc nil :a 1)] {body})");
            let edit = binding(&source, "m").edit.unwrap();
            assert!(edit.unobserved, "{body}");
            assert!(!edit.can_delay, "{body}");
        }
        for op in [
            "(assoc (array-map) k 1)",
            "(assoc {:a k :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8 :i 9} :a 2)",
            "(update (array-map) :a k)",
            "(assoc (array-map k 1) :a 2)",
        ] {
            let source = format!("(fn [k] (let [m {op}] (assoc m :b 2)))");
            let result = binding(&source, "m");
            let edit = result.edit.unwrap();
            assert_eq!(edit.dispatch, Dispatch::Native, "{op}");
            assert!(result.may_have_effects, "{op}");
            assert!(!edit.can_delay, "{op}");
        }
    }

    #[test]
    fn scalar_set_literals_block_edit_delay_with_custom_equality() {
        // At 1024 nodes including the set, construction can run on first read.
        let mut members = String::new();
        for i in 0..1023 {
            write!(members, ":k{i} ").unwrap();
        }
        let extend = "(extend-type Keyword IEquiv (-equiv [_ _] false))";
        let by_name = "(set! (.-cljs$core$IEquiv$_equiv$arity$2 :k0) (fn [_ _] false))";
        for setup in [extend, by_name] {
            let source = format!("{setup} (let [v (conj (vector) 1) s #{{{members}}}] (conj v s))");
            let (program, inference) = analyze_source(&source);
            if setup == extend {
                assert!(!inference.facts().core_protocols_intact());
            } else {
                assert!(inference.facts().equiv_by_name());
            }
            let analysis = EditAnalysis::new(&program, &inference);
            let first = analysis.get(init(&program, "v"));
            let id = init(&program, "s");
            let ExprKind::Set(items) = &program.exprs[id.0].kind else {
                panic!("expected a set literal");
            };
            assert!(items.iter().all(|&i| !analysis.get(i).may_have_effects));
            // Custom equality also disables native edits globally. Check
            // the set's own effect independently of the dispatch decision.
            let set = analysis.get(id);
            assert!(set.may_have_effects, "{setup}");
            assert!(set.effect_epoch > first.effect_epoch, "{setup}");
            assert!(!first.edit.unwrap().can_delay, "{setup}");
        }
    }

    #[test]
    fn replaced_reader_constructors_block_edit_delay() {
        for (name, core, literal) in [
            (
                "uuid",
                CoreFnId::Uuid,
                r#"#uuid "550e8400-e29b-41d4-a716-446655440000""#,
            ),
            ("re-pattern", CoreFnId::RePattern, r##"#"a+""##),
        ] {
            let replace = format!("(set! cljs.core/{name} (fn [s] (js/observe s)))");
            for setup in [replace.as_str(), "(js/eval js/code)"] {
                let source = format!("{setup} (let [v (conj (vector) 1) x {literal}] (conj v x))");
                let (program, inference) = analyze_source(&source);
                let analysis = EditAnalysis::new(&program, &inference);
                let first = analysis.get(init(&program, "v"));
                let reader = analysis.get(init(&program, "x"));
                let edit = first.edit.unwrap();
                if setup == replace {
                    assert!(inference.facts().replaced(core), "{source}");
                    assert!(edit.unobserved && !first.may_have_effects, "{source}");
                } else {
                    // Dynamic evaluation also disables native dispatch globally.
                    assert!(inference.facts().has_dynamic_eval(), "{source}");
                }
                assert!(reader.may_have_effects, "{source}");
                assert!(reader.effect_epoch > first.effect_epoch, "{source}");
                assert!(!edit.can_delay, "{source}");
            }
        }
    }

    #[test]
    fn escaping_lookup_arguments_and_views_are_opaque_call_uses() {
        let opaque = binding("(let [m (assoc nil :a 1)] (js/observe m))", "m").uses;
        assert_eq!(opaque.count, 1);
        assert_eq!(opaque.sole_receiver(), None);

        let replace = "(set! cljs.core/get (fn [m k] (js/observe m k)))";
        let eval = "(js/eval js/code)";
        for (setup, call, index) in [
            ("", "(get nil :missing a)", 2),
            ("", "(get-in nil [:missing] a)", 2),
            ("", "(nth [] 0 a)", 2),
            ("", "(seq a)", 0),
            ("", "(keys a)", 0),
            ("", "(vals a)", 0),
            ("", "(rest a)", 0),
            ("", "(next a)", 0),
            ("", "(find a :a)", 0),
            (replace, "(get a :a)", 0),
            (replace, "(get nil a)", 1),
            (eval, "(get a :a)", 0),
            (eval, "(get nil a)", 1),
        ] {
            let source = format!("{setup} (let [m (assoc nil :a 1) a m r {call}] r)");
            let (program, inference) = analyze_source(&source);
            if setup == replace {
                assert!(inference.facts().replaced(CoreFnId::Get), "{source}");
            } else if setup == eval {
                assert!(inference.facts().has_dynamic_eval(), "{source}");
            }
            let analysis = EditAnalysis::new(&program, &inference);
            let ExprKind::Call { args, .. } = &program.exprs[init(&program, "r").0].kind else {
                panic!("expected a call in {source}");
            };
            for id in [args[index], init(&program, "a"), init(&program, "m")] {
                assert_eq!(analysis.get(id).uses, opaque, "{source}");
            }
            let edit = analysis.get(init(&program, "m")).edit.unwrap();
            assert!(!edit.unobserved && !edit.can_delay, "{source}");
        }
    }

    #[test]
    fn stores_captures_and_observers_through_aliases_block_private_use() {
        for (observer, stored, captured) in [
            ("[a]", true, false),
            ("(list a)", true, false),
            ("(let [list (fn [x] x)] (list a))", false, false),
            ("(assoc nil :old a)", true, false),
            ("(js/f a)", false, false),
            ("(identical? a a)", false, false),
            ("(fn [] a)", false, true),
            // Capture-table only. The method has no reference to the local.
            ("(reify IDeref (-deref [_] 0))", false, true),
            (r#"(js* "~{} = null" a)"#, false, false),
        ] {
            let source = format!(
                "(let [m (assoc nil :a 1) a m m 0 r (assoc a :b 2) seen {observer}] [m r seen])"
            );
            let result = binding(&source, "m");
            assert_eq!(result.uses.stored, stored, "{observer}");
            assert_eq!(result.uses.captured, captured, "{observer}");
            assert!(result.uses.count >= 2, "{observer}");
            assert_eq!(result.uses.sole_receiver(), None, "{observer}");
            assert!(!result.edit.unwrap().unobserved, "{observer}");
        }
    }

    #[test]
    fn reify_capture_reads_block_delay_in_methods_and_nested_closures() {
        let chain = "(let [m (assoc nil :a 1)] (assoc m :b x))";
        for body in [
            chain.to_owned(),
            format!("(fn [] {chain})"),
            format!("(do (reify IDeref (-deref [_] x)) {chain})"),
        ] {
            let source = format!("(let [x 1] (reify IDeref (-deref [_] {body})))");
            let edit = binding(&source, "m").edit.unwrap();
            assert!(edit.unobserved);
            assert!(!edit.can_delay, "{body}: {edit:?}");
        }
        let source = "(fn [x] (reify IDeref (-deref [_] (fn [] (let [read x] read)))))";
        assert!(binding(source, "read").may_have_effects);
        for source in [
            format!("(let [x 1 r (reify IDeref (-deref [_] x))] {chain})"),
            format!("(let [x 1] (reify IDeref (-deref [_] (let [x 2] {chain}))))"),
            format!("(let [x 1] (fn [] {chain}))"),
        ] {
            assert!(binding(&source, "m").edit.unwrap().can_delay, "{source}");
        }
    }

    #[test]
    fn reflective_writes_invalidate_native_edits() {
        for setup in [
            // ArrayMapCell assigns the count before its backing array. A
            // setter can retain the intermediate even when no IR use does.
            r#"(let [sample (array-map)
                     k (aget (js/Object.keys sample) 0)]
                 (js/Object.defineProperty (js/Object.getPrototypeOf sample) k
                   #js {:set (fn [_] (this-as self (set! js/saved self)))}))"#,
            "(js/Reflect.defineProperty (.-prototype PersistentArrayMap) js/key js/descriptor)",
            "(.defineProperty js/Object (.-__proto__ (array-map)) js/key js/descriptor)",
            "(let [install js/Object.defineProperties] (install js/proto js/descriptors))",
            "(let [install (aget js/Object js/method)] (install js/proto js/key js/desc))",
            "(let [cls PersistentArrayMap] (set! (.-fromArray cls) js/f))",
            "(aset js/proto js/key js/method)",
            r#"(js* "Object.defineProperty(Object.getPrototypeOf(~{}), k, d)" (array-map))"#,
        ] {
            let source = format!("{setup} (let [m (assoc nil :a 1)] (assoc m :b 2))");
            let first = binding(&source, "m");
            assert!(first.uses.sole_receiver().is_some());
            let edit = first.edit.unwrap();
            assert!(!edit.unobserved && !edit.can_delay, "{setup}: {edit:?}");
            assert_eq!(edit.dispatch, Dispatch::Unknown);
            assert_eq!(first.origin, Origin::Unknown);
            assert!(first.may_have_effects);
        }
        // The mutating code can run before an earlier function definition.
        let source = "(defn f [] (let [m (conj (vector) 1)] (conj m 2)))
                      (js/patch (js/Object.getPrototypeOf (vector))) (f)";
        assert_eq!(
            binding(source, "m").edit.unwrap().dispatch,
            Dispatch::Unknown
        );
    }

    #[test]
    fn collection_stores_reach_expression_and_local_facts() {
        for store in [
            "#js [m]",
            "#js {:x m}",
            "#queue [m]",
            "(list m)",
            "(cons m nil)",
            "(list* m nil)",
            "(array m)",
            "(js-obj \"x\" m)",
            "(sorted-map :x m)",
            "(sorted-map-by compare :x m)",
            "(sorted-set m)",
            "(sorted-set-by compare m)",
            "(repeat 2 m)",
            "(new MapEntry :x m nil)",
        ] {
            let source = format!("(let [m (assoc nil :a 1)] {store})");
            let (program, inference) = analyze_source(&source);
            let facts = EditAnalysis::new(&program, &inference);
            let init = init(&program, "m");
            let (read, local) = program
                .exprs
                .iter()
                .enumerate()
                .find_map(|(id, expr)| {
                    let ExprKind::Local(local) = expr.kind else {
                        return None;
                    };
                    (facts.local(local).init == Some(init)).then_some((ExprId(id), local))
                })
                .unwrap();
            assert!(facts.get(read).uses.stored, "{store}");
            assert!(facts.local(local).stored, "{store}");
            assert!(facts.get(init).uses.stored, "{store}");
        }
    }

    #[test]
    fn control_flow_and_repeated_loop_execution_break_links() {
        for body in [
            "(if js/test (assoc m :b 2) nil)",
            "(try (assoc m :b 2) (catch :default e nil))",
            "(loop [i 3] (if (pos? i) (do (assoc m :b i) (recur (dec i))) nil))",
        ] {
            let facts = binding(&format!("(let [m (assoc nil :a 1)] {body})"), "m");
            assert!(facts.uses.crosses_boundary, "{body}");
            assert!(!facts.edit.unwrap().unobserved);
        }
        let facts = binding(
            "(loop [m (array-map)] (let [r (assoc m :k 1)] (if js/test (recur r) r)))",
            "r",
        );
        assert_eq!(facts.edit.unwrap().dispatch, Dispatch::Unknown);
    }

    #[test]
    fn shadowed_replaced_or_extended_operations_are_not_proven_native() {
        for source in [
            "(let [assoc (fn [m k v] m) r (assoc nil :a 1)] r)",
            "(set! cljs.core/assoc (fn [m k v] m)) (let [r (assoc nil :a 1)] r)",
            "(with-redefs [assoc (fn [m k v] m)] (let [r (assoc nil :a 1)] r))",
        ] {
            assert!(binding(source, "r").edit.is_none(), "{source}");
        }
        for source in [
            "(set! cljs.core/get (fn [m k] nil)) (let [r (update (array-map) :a inc)] r)",
            "(set! cljs.core/PersistentArrayMap #js {:EMPTY 42}) (let [r (assoc {} :a 1)] r)",
            "(extend-type js/Object IMeta (-meta [x] nil)) (let [r (assoc (array-map) :a 1)] r)",
            "(let [r (assoc-in nil [:a :b] 2)] r)",
        ] {
            let edit = binding(source, "r").edit.unwrap();
            assert_eq!(edit.dispatch, Dispatch::Unknown, "{source}");
        }
    }
}
