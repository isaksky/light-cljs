//! Share ancestor reads and rebuilds across sibling `assoc-in` paths
//! (`light-cljs-1273`, `collection-edit-fusion`).
//!
//! Recognizes maximal nested `assoc-in` call chains (including those produced
//! by `->`) and adjacent single-use `let` chains of `assoc-in`. Groups
//! compatible non-empty literal scalar key paths into a compile-time prefix
//! trie in `O(total path components)` time, sharing reads and bottom-up
//! rebuilds of common ancestors when safe and profitable.
//!
//! Two lowering modes preserve exact evaluation order, exception timing,
//! protocol dispatch, metadata, key retention, traversal order, storage
//! stability across intervening effects, and promotion:
//! 1. **Guardless**: all shared ancestors are statically proven to be `nil` or
//!    fresh, unescaped ordinary literal array maps (inline or same-frame
//!    single-use `let`) that will not promote or collide; no effectful leaf
//!    value can observe or mutate their storage.
//! 2. **Single-`if` guarded**: at least one shared ancestor requires a runtime
//!    eligibility check (`assocAncestorEligible1` / `assocAncestorEligibleN`,
//!    using an unobservable private-field provenance brand), and every value
//!    after step 0 is statically pure. Step 0's value (which may be effectful)
//!    evaluates before any guard or ancestor lookup, followed by the pure tail
//!    values and a single guarded branch. Chains with unknown/escaped ancestors
//!    and effectful tail values are left unchanged so cached ancestors can
//!    never go stale across intervening effects.

use crate::analyzer::{
    CoreFnId, Expr, ExprContext, ExprId, ExprKind, LocalBinding, LocalId, Program, RecurTargetId,
    Span,
};
use crate::edit_analysis_work::{
    record_edit_copied_or_traversed, record_edit_use_lookup, record_edit_visit,
};
use crate::inference::ProgramFacts;
use crate::program_fragment::visit_children;
use std::collections::{HashMap, HashSet, VecDeque};

/// Runtime eligibility guard emitted for a guarded `assoc-in` shared ancestor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AssocAncestorGuard {
    /// `assocAncestorEligible1(v, key)` (`args = [v, key]`).
    SingleKey,
    /// `assocAncestorEligibleN(v, [k1, k2, ...])` (`args = [v, k1, k2, ...]`).
    MultiKey,
}

/// Output of [`share_assoc_in_ancestors`].
#[derive(Default)]
pub(crate) struct AssocInFusionResult {
    /// Guard call expressions to emit via `assocAncestorEligible1` / `N`.
    pub guards: HashMap<ExprId, AssocAncestorGuard>,
    /// Number of compatible `assoc-in` path groups rewritten.
    pub rewritten_groups: usize,
}

/// Borrowed, `Copy`, zero-allocation canonical scalar literal key for prefix-trie indexing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum PathKey<'a> {
    Nil,
    Bool(bool),
    /// IEEE-754 bits of a non-NaN, non-`-0.0` number.
    Number(u64),
    String(&'a [u16]),
    /// Unambiguous `(namespace, name)` keyword parts (no embedded `/` splits).
    Keyword(Option<&'a [u16]>, &'a [u16]),
}

/// Single-pass linear index over reachable expressions and locals.
struct ProgramIndex {
    local_uses: Vec<u32>,
    local_mutated: Vec<bool>,
    local_same_frame_use: Vec<bool>,
    local_inits: Vec<Option<ExprId>>,
    numeric_locals: Vec<bool>,
}

impl ProgramIndex {
    fn build(program: &Program, facts: &ProgramFacts) -> Self {
        let expr_len = program.exprs.len();
        let local_len = program.locals.len();
        let mut local_uses = vec![0u32; local_len];
        let mut local_mutated = vec![false; local_len];
        let mut local_js_mutated = vec![false; local_len];
        for &local in program.field_bindings.keys() {
            if let Some(slot) = local_mutated.get_mut(local.0) {
                *slot = true;
            }
            if let Some(slot) = local_js_mutated.get_mut(local.0) {
                *slot = true;
            }
        }
        let mut local_def_frame = vec![u32::MAX; local_len];
        let mut local_same_frame_use = vec![true; local_len];
        let mut local_inits = vec![None; local_len];
        let mut loop_bindings: Vec<(RecurTargetId, ExprId)> = Vec::new();
        let mut recur_exprs: HashMap<RecurTargetId, Vec<ExprId>> = HashMap::new();

        let mut visited = vec![false; expr_len];
        let mut next_frame = 1u32;
        let mut stack = vec![(program.root, 0u32)];
        while let Some((id, frame)) = stack.pop() {
            if std::mem::replace(&mut visited[id.0], true) {
                continue;
            }
            record_edit_visit(1);
            match &program.exprs[id.0].kind {
                ExprKind::Local(local) => {
                    record_edit_use_lookup(1);
                    if let Some(count) = local_uses.get_mut(local.0) {
                        *count = count.saturating_add(1);
                    }
                    if let Some(&def_frame) = local_def_frame.get(local.0)
                        && def_frame != frame
                        && let Some(same) = local_same_frame_use.get_mut(local.0)
                    {
                        *same = false;
                    }
                }
                ExprKind::Let { bindings, body } => {
                    for &(local, init) in bindings {
                        if let Some(slot) = local_inits.get_mut(local.0) {
                            *slot = Some(init);
                        }
                        if let Some(slot) = local_def_frame.get_mut(local.0) {
                            *slot = frame;
                        }
                        if !visited[init.0] {
                            stack.push((init, frame));
                        }
                    }
                    if !visited[body.0] {
                        stack.push((*body, frame));
                    }
                }
                ExprKind::Loop {
                    target,
                    bindings,
                    body,
                } => {
                    loop_bindings.push((*target, id));
                    for &(local, init) in bindings {
                        if let Some(m) = local_mutated.get_mut(local.0) {
                            *m = true;
                        }
                        if !visited[init.0] {
                            stack.push((init, frame));
                        }
                    }
                    let body_frame = next_frame;
                    next_frame = next_frame.saturating_add(1);
                    if !visited[body.0] {
                        stack.push((*body, body_frame));
                    }
                }
                ExprKind::Fn { .. } => {
                    let fn_frame = next_frame;
                    next_frame = next_frame.saturating_add(1);
                    visit_children(&program.exprs[id.0].kind, |child| {
                        if !visited[child.0] {
                            stack.push((child, fn_frame));
                        }
                    });
                }
                ExprKind::ExtendType {
                    target, methods, ..
                } => {
                    if !visited[target.0] {
                        stack.push((*target, frame));
                    }
                    for (_, method) in methods {
                        let m_frame = next_frame;
                        next_frame = next_frame.saturating_add(1);
                        if !visited[method.body.0] {
                            stack.push((method.body, m_frame));
                        }
                    }
                }
                ExprKind::Reify {
                    metadata, methods, ..
                } => {
                    if let Some(&meta) = metadata.as_ref()
                        && !visited[meta.0]
                    {
                        stack.push((meta, frame));
                    }
                    for (_, method) in methods {
                        let m_frame = next_frame;
                        next_frame = next_frame.saturating_add(1);
                        if !visited[method.body.0] {
                            stack.push((method.body, m_frame));
                        }
                    }
                }
                ExprKind::DefType {
                    layout, methods, ..
                } => {
                    for &child in layout.body.iter().chain(&layout.masks) {
                        if !visited[child.0] {
                            stack.push((child, frame));
                        }
                    }
                    for (_, method) in methods {
                        let m_frame = next_frame;
                        next_frame = next_frame.saturating_add(1);
                        if !visited[method.body.0] {
                            stack.push((method.body, m_frame));
                        }
                    }
                }
                ExprKind::Recur { target, args } => {
                    recur_exprs.entry(*target).or_default().push(id);
                    for &arg in args {
                        if !visited[arg.0] {
                            stack.push((arg, frame));
                        }
                    }
                }
                ExprKind::SetGlobal { target, value } => {
                    mark_target_local(program, *target, &mut local_mutated);
                    mark_target_local(program, *target, &mut local_js_mutated);
                    if !visited[target.0] {
                        stack.push((*target, frame));
                    }
                    if !visited[value.0] {
                        stack.push((*value, frame));
                    }
                }
                ExprKind::Binding { bindings, body } => {
                    for &(target, value) in bindings {
                        mark_target_local(program, target, &mut local_mutated);
                        mark_target_local(program, target, &mut local_js_mutated);
                        if !visited[target.0] {
                            stack.push((target, frame));
                        }
                        if !visited[value.0] {
                            stack.push((value, frame));
                        }
                    }
                    if !visited[body.0] {
                        stack.push((*body, frame));
                    }
                }
                ExprKind::JsTemplate { args, .. } => {
                    for &arg in args {
                        mark_target_local(program, arg, &mut local_mutated);
                        mark_target_local(program, arg, &mut local_js_mutated);
                        if !visited[arg.0] {
                            stack.push((arg, frame));
                        }
                    }
                }
                kind => {
                    visit_children(kind, |child| {
                        if !visited[child.0] {
                            stack.push((child, frame));
                        }
                    });
                }
            }
        }

        // Identify simple numeric loop counters so pure arithmetic on loop
        // counters can use the single-`if` fast path.
        let mut numeric_locals = vec![false; local_len];
        for (target, loop_id) in loop_bindings {
            let ExprKind::Loop { bindings, .. } = &program.exprs[loop_id.0].kind else {
                continue;
            };
            let recurs = recur_exprs.get(&target);
            for (pos, &(local, init)) in bindings.iter().enumerate() {
                if local_js_mutated.get(local.0).copied().unwrap_or(true) {
                    continue;
                }
                if !matches!(program.exprs[init.0].kind, ExprKind::Number(_)) {
                    continue;
                }
                let all_numeric = recurs.is_none_or(|calls| {
                    calls.iter().all(|&recur_id| {
                        let ExprKind::Recur { args, .. } = &program.exprs[recur_id.0].kind else {
                            return false;
                        };
                        args.get(pos).is_some_and(|&arg| {
                            is_simple_numeric_update(program, facts, local, arg, 4)
                        })
                    })
                });
                if all_numeric {
                    numeric_locals[local.0] = true;
                }
            }
        }

        Self {
            local_uses,
            local_mutated,
            local_same_frame_use,
            local_inits,
            numeric_locals,
        }
    }

    fn is_single_use_immutable_let(&self, local: LocalId) -> bool {
        record_edit_use_lookup(1);
        self.local_uses.get(local.0).copied().unwrap_or(0) == 1
            && !self.local_mutated.get(local.0).copied().unwrap_or(true)
            && self.local_inits.get(local.0).copied().flatten().is_some()
    }

    /// True iff `local` is an immutable `let` binding whose single use occurs
    /// in the same `Fn`/`Loop`/method frame as its definition, proving the
    /// bound value cannot have escaped elsewhere or across repeated invocations.
    fn is_fresh_single_use_let(&self, local: LocalId) -> bool {
        record_edit_use_lookup(1);
        self.local_uses.get(local.0).copied().unwrap_or(0) == 1
            && !self.local_mutated.get(local.0).copied().unwrap_or(true)
            && self
                .local_same_frame_use
                .get(local.0)
                .copied()
                .unwrap_or(false)
            && self.local_inits.get(local.0).copied().flatten().is_some()
    }
}

fn mark_target_local(program: &Program, mut id: ExprId, mutated: &mut [bool]) {
    for _ in 0..8 {
        match program.exprs[id.0].kind {
            ExprKind::Local(local) => {
                if let Some(slot) = mutated.get_mut(local.0) {
                    *slot = true;
                }
                return;
            }
            ExprKind::Property { receiver, .. } | ExprKind::JsIndex { receiver, .. } => {
                id = receiver;
            }
            _ => return,
        }
    }
}

fn is_simple_numeric_update(
    program: &Program,
    facts: &ProgramFacts,
    self_local: LocalId,
    id: ExprId,
    depth: u8,
) -> bool {
    match &program.exprs[id.0].kind {
        ExprKind::Number(_) => true,
        ExprKind::Local(local) => *local == self_local,
        ExprKind::Call { callee, args } if depth > 0 => {
            let ExprKind::CoreFn(core) = program.exprs[callee.0].kind else {
                return false;
            };
            if facts.replaced(core) {
                return false;
            }
            match core {
                CoreFnId::Inc | CoreFnId::Dec => {
                    args.len() == 1
                        && is_simple_numeric_update(program, facts, self_local, args[0], depth - 1)
                }
                CoreFnId::Add | CoreFnId::Subtract | CoreFnId::Multiply | CoreFnId::Divide => {
                    !args.is_empty()
                        && args.iter().all(|&arg| {
                            is_simple_numeric_update(program, facts, self_local, arg, depth - 1)
                        })
                }
                _ => false,
            }
        }
        _ => false,
    }
}

/// Extract a zero-allocation borrowed scalar literal key, rejecting `NaN`,
/// `-0.0`, dynamic expressions, collections, symbols, and keywords with
/// embedded `/` splits.
fn extract_path_key<'a>(program: &'a Program, id: ExprId) -> Option<PathKey<'a>> {
    match program.exprs[id.0].kind {
        ExprKind::Nil => Some(PathKey::Nil),
        ExprKind::Bool(b) => Some(PathKey::Bool(b)),
        ExprKind::Number(n) => {
            if n.is_nan() || (n == 0.0 && n.is_sign_negative()) {
                None
            } else {
                Some(PathKey::Number(n.to_bits()))
            }
        }
        ExprKind::String(sid) => Some(PathKey::String(program.strings[sid.0].as_slice())),
        ExprKind::Keyword(nid) => {
            let named = &program.named_literals[nid.0];
            let slash = '/' as u16;
            let name = program.strings[named.name.0].as_slice();
            if let Some(ns_id) = named.namespace {
                let ns = program.strings[ns_id.0].as_slice();
                if ns.contains(&slash) || name.contains(&slash) {
                    return None;
                }
                Some(PathKey::Keyword(Some(ns), name))
            } else {
                if name.contains(&slash) && name != [slash] {
                    return None;
                }
                Some(PathKey::Keyword(None, name))
            }
        }
        _ => None,
    }
}

/// Extract a non-empty literal key path from a vector or quoted list literal.
fn extract_literal_path<'a>(
    program: &'a Program,
    path_expr: ExprId,
) -> Option<Vec<(PathKey<'a>, ExprId)>> {
    let items = match &program.exprs[path_expr.0].kind {
        ExprKind::Vector(items) | ExprKind::List(items) if !items.is_empty() => items,
        _ => return None,
    };
    record_edit_copied_or_traversed(items.len());
    let mut keys = Vec::with_capacity(items.len());
    for &item in items {
        keys.push((extract_path_key(program, item)?, item));
    }
    Some(keys)
}

#[inline]
fn is_assoc_in_call(program: &Program, id: ExprId) -> bool {
    matches!(
        &program.exprs[id.0].kind,
        ExprKind::Call { callee, args }
            if args.len() == 3
                && matches!(
                    program.exprs[callee.0].kind,
                    ExprKind::CoreFn(CoreFnId::AssocIn)
                )
    )
}

/// One `assoc-in` call in a chain.
struct AssocInStep {
    call_id: ExprId,
    path_expr: ExprId,
    val_expr: ExprId,
}

/// Unwind nested 3-arg `(assoc-in ...)` calls into `(base_expr, steps)` in
/// inner-to-outer (source) evaluation order.
fn unwind_nested_assoc_in(program: &Program, id: ExprId) -> Option<(ExprId, Vec<AssocInStep>)> {
    if !is_assoc_in_call(program, id) {
        return None;
    }
    let mut steps = Vec::new();
    let mut cur = id;
    while let ExprKind::Call { callee, args } = &program.exprs[cur.0].kind {
        if args.len() != 3
            || !matches!(
                program.exprs[callee.0].kind,
                ExprKind::CoreFn(CoreFnId::AssocIn)
            )
        {
            break;
        }
        steps.push(AssocInStep {
            call_id: cur,
            path_expr: args[1],
            val_expr: args[2],
        });
        cur = args[0];
    }
    steps.reverse();
    record_edit_copied_or_traversed(steps.len());
    Some((cur, steps))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NodeRole {
    Leaf(usize),
    SharedAncestor,
    SharedLeafParent,
    UnsharedSubtree,
}

/// Threshold above which a trie node spills its child lookup from a compact
/// inline slice scan (`<= 8` children, zero `HashMap` allocation) to a `HashMap`
/// (`O(1)` amortized lookup for wide nodes).
const TRIE_HASH_THRESHOLD: usize = 8;

struct TrieNode<'a> {
    /// Populated only when `children_order.len() > TRIE_HASH_THRESHOLD`.
    children_map: Option<HashMap<PathKey<'a>, usize>>,
    /// Children in first-appearance source order: `(key, key_expr, child_idx)`.
    children_order: Vec<(PathKey<'a>, ExprId, usize)>,
    path_count: usize,
    leaf_step: Option<usize>,
    parent: Option<usize>,
    edge_key: Option<PathKey<'a>>,
    edge_key_expr: Option<ExprId>,
    role: NodeRole,
}

impl<'a> TrieNode<'a> {
    fn new(
        parent: Option<usize>,
        edge_key: Option<PathKey<'a>>,
        edge_key_expr: Option<ExprId>,
    ) -> Self {
        Self {
            children_map: None,
            children_order: Vec::new(),
            path_count: 0,
            leaf_step: None,
            parent,
            edge_key,
            edge_key_expr,
            role: NodeRole::SharedAncestor,
        }
    }

    #[inline]
    fn find_child(&self, key: PathKey<'a>) -> Option<usize> {
        if let Some(map) = &self.children_map {
            map.get(&key).copied()
        } else {
            self.children_order
                .iter()
                .find(|&&(k, _, _)| k == key)
                .map(|&(_, _, idx)| idx)
        }
    }

    fn insert_child(&mut self, key: PathKey<'a>, key_expr: ExprId, child_id: usize) {
        self.children_order.push((key, key_expr, child_id));
        if let Some(map) = &mut self.children_map {
            map.insert(key, child_id);
        } else if self.children_order.len() > TRIE_HASH_THRESHOLD {
            let mut map = HashMap::with_capacity(self.children_order.len() * 2);
            for &(k, _, idx) in &self.children_order {
                map.insert(k, idx);
            }
            self.children_map = Some(map);
        }
    }
}

struct PrefixTrie<'a> {
    nodes: Vec<TrieNode<'a>>,
    /// Index of each step's leaf node (`step_idx -> node_idx`).
    step_leaves: Vec<usize>,
}

impl<'a> PrefixTrie<'a> {
    fn new() -> Self {
        Self {
            nodes: vec![TrieNode::new(None, None, None)],
            step_leaves: Vec::new(),
        }
    }

    /// Check in `O(path.len())` whether inserting `path` conflicts with any
    /// existing leaf or ancestor in this trie (duplicate leaf, prefix of
    /// existing path, or descendant of existing leaf).
    fn has_conflict(&self, path: &[(PathKey<'a>, ExprId)]) -> bool {
        let mut cur = 0usize;
        for (idx, &(key, _)) in path.iter().enumerate() {
            record_edit_copied_or_traversed(1);
            if self.nodes[cur].leaf_step.is_some() {
                return true;
            }
            match self.nodes[cur].find_child(key) {
                Some(next) => {
                    cur = next;
                    if idx + 1 == path.len() || self.nodes[cur].leaf_step.is_some() {
                        return true;
                    }
                }
                None => return false,
            }
        }
        false
    }

    /// Insert a conflict-free `path` for `step_idx` in `O(path.len())`.
    fn insert(&mut self, step_idx: usize, path: &[(PathKey<'a>, ExprId)]) {
        let mut cur = 0usize;
        self.nodes[0].path_count += 1;
        for (idx, &(key, key_expr)) in path.iter().enumerate() {
            record_edit_copied_or_traversed(1);
            let next = if let Some(existing) = self.nodes[cur].find_child(key) {
                existing
            } else {
                let child_id = self.nodes.len();
                self.nodes
                    .push(TrieNode::new(Some(cur), Some(key), Some(key_expr)));
                self.nodes[cur].insert_child(key, key_expr, child_id);
                child_id
            };
            cur = next;
            self.nodes[cur].path_count += 1;
            if idx + 1 == path.len() {
                self.nodes[cur].leaf_step = Some(step_idx);
            }
        }
        self.step_leaves.push(cur);
    }

    /// Number of ancestor `get` lookups and `assoc` copies saved by sharing.
    fn saved_ancestors(&self) -> usize {
        self.nodes
            .iter()
            .skip(1)
            .filter(|n| n.leaf_step.is_none() && n.path_count >= 2)
            .map(|n| n.path_count - 1)
            .sum()
    }

    /// Classify every node into `Leaf`, `SharedAncestor`, `SharedLeafParent`,
    /// or `UnsharedSubtree`.
    fn classify_roles(&mut self) {
        for idx in 0..self.nodes.len() {
            if let Some(step) = self.nodes[idx].leaf_step {
                self.nodes[idx].role = NodeRole::Leaf(step);
            } else if idx == 0 {
                self.nodes[idx].role = NodeRole::SharedAncestor;
            } else if self.nodes[idx].path_count == 1 {
                self.nodes[idx].role = NodeRole::UnsharedSubtree;
            } else {
                let all_children_leaves = self.nodes[idx]
                    .children_order
                    .iter()
                    .all(|&(_, _, child)| self.nodes[child].leaf_step.is_some());
                self.nodes[idx].role = if all_children_leaves {
                    NodeRole::SharedLeafParent
                } else {
                    NodeRole::SharedAncestor
                };
            }
        }
    }
}

/// Static provenance of an ancestor value in the trie.
#[derive(Clone)]
enum StaticProvenance<'a> {
    Nil,
    OrdinaryArrayMap { entries: Vec<(PathKey<'a>, ExprId)> },
    Unknown,
}

impl<'a> StaticProvenance<'a> {
    fn is_statically_eligible(&self, child_count: usize) -> bool {
        match self {
            StaticProvenance::Nil => child_count <= 8,
            StaticProvenance::OrdinaryArrayMap { entries } => {
                entries.len().saturating_add(child_count) <= 8
            }
            StaticProvenance::Unknown => false,
        }
    }
}

fn static_provenance<'a>(
    program: &'a Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    mut id: ExprId,
    depth: u8,
) -> StaticProvenance<'a> {
    for _ in 0..8 {
        match &program.exprs[id.0].kind {
            ExprKind::Nil => return StaticProvenance::Nil,
            ExprKind::Map(items) => {
                // Only ordinary fresh array maps (`<= 8` entries, i.e. `<= 16` items)
                // with distinct safe literal scalar keys are guardless; `LiteralMap`
                // (positional reader literals) and maps with duplicate/non-literal
                // keys fall through to `Unknown` (guarded).
                if items.len() % 2 != 0 || items.len() > 16 {
                    return StaticProvenance::Unknown;
                }
                let entry_count = items.len() / 2;
                record_edit_copied_or_traversed(entry_count);
                let mut entries: Vec<(PathKey<'a>, ExprId)> = Vec::with_capacity(entry_count);
                for &[key_expr, val_expr] in items.as_chunks::<2>().0 {
                    let Some(key) = extract_path_key(program, key_expr) else {
                        return StaticProvenance::Unknown;
                    };
                    if entries.iter().any(|&(k, _)| k == key) {
                        return StaticProvenance::Unknown;
                    }
                    entries.push((key, val_expr));
                }
                return StaticProvenance::OrdinaryArrayMap { entries };
            }
            ExprKind::WithMeta { value, .. } => {
                id = *value;
            }
            ExprKind::Call { callee, args } => match program.exprs[callee.0].kind {
                ExprKind::CoreFn(CoreFnId::WithMeta)
                    if args.len() == 2 && !facts.replaced(CoreFnId::WithMeta) =>
                {
                    id = args[0];
                }
                ExprKind::CoreFn(CoreFnId::ArrayMap)
                    if !facts.replaced(CoreFnId::ArrayMap)
                        && args.len() % 2 == 0
                        && args.len() <= 16 =>
                {
                    let entry_count = args.len() / 2;
                    record_edit_copied_or_traversed(entry_count);
                    let mut entries: Vec<(PathKey<'a>, ExprId)> = Vec::with_capacity(entry_count);
                    for &[key_expr, val_expr] in args.as_chunks::<2>().0 {
                        let Some(key) = extract_path_key(program, key_expr) else {
                            return StaticProvenance::Unknown;
                        };
                        if entries.iter().any(|&(k, _)| k == key) {
                            return StaticProvenance::Unknown;
                        }
                        entries.push((key, val_expr));
                    }
                    return StaticProvenance::OrdinaryArrayMap { entries };
                }
                _ => return StaticProvenance::Unknown,
            },
            ExprKind::Local(local) if depth > 0 => {
                if !index.is_fresh_single_use_let(*local) {
                    return StaticProvenance::Unknown;
                }
                let Some(init) = index.local_inits.get(local.0).copied().flatten() else {
                    return StaticProvenance::Unknown;
                };
                id = init;
            }
            ExprKind::Do(items) if items.len() == 1 => {
                id = items[0];
            }
            _ => return StaticProvenance::Unknown,
        }
    }
    StaticProvenance::Unknown
}

fn child_provenance<'a>(
    program: &'a Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    parent: &StaticProvenance<'a>,
    key: PathKey<'a>,
) -> StaticProvenance<'a> {
    match parent {
        StaticProvenance::Nil => StaticProvenance::Nil,
        StaticProvenance::OrdinaryArrayMap { entries } => {
            match entries.iter().find(|&&(k, _)| k == key) {
                None => StaticProvenance::Nil,
                Some(&(_, val_expr)) => static_provenance(program, facts, index, val_expr, 4),
            }
        }
        StaticProvenance::Unknown => StaticProvenance::Unknown,
    }
}

fn is_trivial_operand(program: &Program, index: &ProgramIndex, id: ExprId) -> bool {
    match program.exprs[id.0].kind {
        ExprKind::Nil
        | ExprKind::Bool(_)
        | ExprKind::Number(_)
        | ExprKind::String(_)
        | ExprKind::Keyword(_)
        | ExprKind::Symbol(_) => true,
        ExprKind::Local(local) => {
            !index.local_mutated.get(local.0).copied().unwrap_or(true)
                || index.numeric_locals.get(local.0).copied().unwrap_or(false)
        }
        _ => false,
    }
}

fn is_known_numeric_pure(
    program: &Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    id: ExprId,
    depth: u8,
) -> bool {
    match &program.exprs[id.0].kind {
        ExprKind::Number(_) => true,
        ExprKind::Local(local) => index.numeric_locals.get(local.0).copied().unwrap_or(false),
        ExprKind::Call { callee, args } if depth > 0 => {
            let ExprKind::CoreFn(core) = program.exprs[callee.0].kind else {
                return false;
            };
            if facts.replaced(core) {
                return false;
            }
            match core {
                CoreFnId::Inc | CoreFnId::Dec => {
                    args.len() == 1
                        && is_known_numeric_pure(program, facts, index, args[0], depth - 1)
                }
                CoreFnId::Add | CoreFnId::Subtract | CoreFnId::Multiply | CoreFnId::Divide => {
                    !args.is_empty()
                        && args.iter().all(|&arg| {
                            is_known_numeric_pure(program, facts, index, arg, depth - 1)
                        })
                }
                CoreFnId::BitAnd
                | CoreFnId::BitOr
                | CoreFnId::BitXor
                | CoreFnId::BitShiftLeft
                | CoreFnId::BitShiftRight
                | CoreFnId::UnsignedBitShiftRight => {
                    args.len() >= 2
                        && args.iter().all(|&arg| {
                            is_known_numeric_pure(program, facts, index, arg, depth - 1)
                        })
                }
                _ => false,
            }
        }
        _ => false,
    }
}

/// Conservatively check whether `id` is pure (no observable side effects,
/// cannot throw, cannot observe intervening mutation).
fn is_pure_value_expr(
    program: &Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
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
        ExprKind::Local(local) => {
            !index.local_mutated.get(local.0).copied().unwrap_or(true)
                || index.numeric_locals.get(local.0).copied().unwrap_or(false)
        }
        ExprKind::CoreFn(core) => !facts.replaced(*core),
        ExprKind::Vector(items) | ExprKind::List(items) if depth > 0 => items
            .iter()
            .all(|&item| is_pure_value_expr(program, facts, index, item, depth - 1)),
        ExprKind::Map(items) if depth > 0 && items.len() % 2 == 0 && items.len() <= 16 => {
            let mut seen = HashSet::with_capacity(items.len() / 2);
            items
                .as_chunks::<2>()
                .0
                .iter()
                .all(|&[key_expr, val_expr]| {
                    extract_path_key(program, key_expr).is_some_and(|k| seen.insert(k))
                        && is_pure_value_expr(program, facts, index, val_expr, depth - 1)
                })
        }
        ExprKind::Call { .. } if depth > 0 => {
            is_known_numeric_pure(program, facts, index, id, depth)
        }
        _ => false,
    }
}

enum StepTarget {
    SharedLeafParent {
        lp: usize,
        leaf_key_expr: ExprId,
    },
    DirectLeaf {
        leaf_u: usize,
    },
    Unshared {
        parent_sa: usize,
        top_u: usize,
        top_key_expr: ExprId,
        suffix_keys: Vec<ExprId>,
    },
}

/// Owned, lifetime-free lowering plan extracted from a borrowed `PrefixTrie<'a>`.
struct GroupPlan {
    range: std::ops::Range<usize>,
    node_count: usize,
    node_roles: Vec<NodeRole>,
    node_parents: Vec<Option<usize>>,
    node_edge_key_exprs: Vec<Option<ExprId>>,
    children_order: Vec<Vec<(ExprId, usize)>>,
    shared_ancestors: Vec<usize>,
    shared_leaf_parents: Vec<usize>,
    prov_is_nil: Vec<bool>,
    statically_eligible: Vec<bool>,
    all_ancestors_proven: bool,
    single_leaf_parent_only: bool,
    step_targets: Vec<StepTarget>,
}

/// Build an owned [`GroupPlan`] from `trie` while borrowing `&Program`.
/// Returns `None` if guarded ancestors cannot be proven stable across
/// intervening effects in `steps[1..]`.
fn build_group_plan<'a>(
    program: &'a Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    base_expr: Option<ExprId>,
    range: std::ops::Range<usize>,
    steps: &[AssocInStep],
    trie: &mut PrefixTrie<'a>,
) -> Option<GroupPlan> {
    trie.classify_roles();

    let mut shared_ancestors: Vec<usize> = Vec::new();
    let mut shared_leaf_parents: Vec<usize> = Vec::new();
    let mut queue = VecDeque::new();
    queue.push_back(0usize);
    while let Some(u) = queue.pop_front() {
        match trie.nodes[u].role {
            NodeRole::SharedAncestor => {
                shared_ancestors.push(u);
                for &(_, _, child_u) in &trie.nodes[u].children_order {
                    queue.push_back(child_u);
                }
            }
            NodeRole::SharedLeafParent => {
                shared_leaf_parents.push(u);
            }
            NodeRole::Leaf(_) | NodeRole::UnsharedSubtree => {}
        }
    }

    let node_count = trie.nodes.len();
    let mut prov: Vec<StaticProvenance<'a>> = vec![StaticProvenance::Unknown; node_count];
    let mut statically_eligible: Vec<bool> = vec![false; node_count];
    prov[0] = match base_expr {
        Some(expr) => static_provenance(program, facts, index, expr, 4),
        None => StaticProvenance::Unknown,
    };
    for &u in &shared_ancestors {
        if u > 0 {
            let p = trie.nodes[u].parent.unwrap();
            let key = trie.nodes[u].edge_key.unwrap();
            prov[u] = child_provenance(program, facts, index, &prov[p], key);
        }
        let child_count = trie.nodes[u].children_order.len();
        statically_eligible[u] = prov[u].is_statically_eligible(child_count);
    }
    for &lp in &shared_leaf_parents {
        let p = trie.nodes[lp].parent.unwrap();
        let key = trie.nodes[lp].edge_key.unwrap();
        prov[lp] = child_provenance(program, facts, index, &prov[p], key);
    }

    let all_ancestors_proven = shared_ancestors.iter().all(|&u| statically_eligible[u]);
    // In guarded mode, step 0's value executes before any guard or ancestor
    // read, so only subsequent values `steps[1..]` could intervene while
    // ancestors are cached or their rebuild is delayed. Without static escape
    // stability, require `steps[1..]` to be pure; otherwise leave original
    // `assoc-in` operations intact.
    let tail_values_pure = all_ancestors_proven
        || steps[1..]
            .iter()
            .all(|s| is_pure_value_expr(program, facts, index, s.val_expr, 4));
    if !tail_values_pure {
        return None;
    }

    let single_leaf_parent_only = shared_leaf_parents.len() == 1
        && trie.step_leaves.iter().all(|&leaf_u| {
            let p = trie.nodes[leaf_u].parent.unwrap();
            trie.nodes[p].role == NodeRole::SharedLeafParent
        });

    let mut step_targets: Vec<StepTarget> = Vec::with_capacity(steps.len());
    for &leaf_u in &trie.step_leaves {
        let parent_u = trie.nodes[leaf_u].parent.unwrap();
        match trie.nodes[parent_u].role {
            NodeRole::SharedLeafParent => {
                step_targets.push(StepTarget::SharedLeafParent {
                    lp: parent_u,
                    leaf_key_expr: trie.nodes[leaf_u].edge_key_expr.unwrap(),
                });
            }
            NodeRole::SharedAncestor => {
                step_targets.push(StepTarget::DirectLeaf { leaf_u });
            }
            NodeRole::UnsharedSubtree => {
                let mut suffix_rev = vec![trie.nodes[leaf_u].edge_key_expr.unwrap()];
                let mut cur = parent_u;
                loop {
                    let p = trie.nodes[cur].parent.unwrap();
                    if trie.nodes[p].role == NodeRole::SharedAncestor {
                        suffix_rev.reverse();
                        step_targets.push(StepTarget::Unshared {
                            parent_sa: p,
                            top_u: cur,
                            top_key_expr: trie.nodes[cur].edge_key_expr.unwrap(),
                            suffix_keys: suffix_rev,
                        });
                        break;
                    }
                    suffix_rev.push(trie.nodes[cur].edge_key_expr.unwrap());
                    cur = p;
                }
            }
            NodeRole::Leaf(_) => unreachable!("leaf cannot be parent"),
        }
    }

    let prov_is_nil = prov
        .iter()
        .map(|p| matches!(p, StaticProvenance::Nil))
        .collect();
    let node_roles = trie.nodes.iter().map(|n| n.role).collect();
    let node_parents = trie.nodes.iter().map(|n| n.parent).collect();
    let node_edge_key_exprs = trie.nodes.iter().map(|n| n.edge_key_expr).collect();
    let children_order = trie
        .nodes
        .iter()
        .map(|n| {
            n.children_order
                .iter()
                .map(|&(_, k_expr, child_u)| (k_expr, child_u))
                .collect()
        })
        .collect();

    Some(GroupPlan {
        range,
        node_count,
        node_roles,
        node_parents,
        node_edge_key_exprs,
        children_order,
        shared_ancestors,
        shared_leaf_parents,
        prov_is_nil,
        statically_eligible,
        all_ancestors_proven,
        single_leaf_parent_only,
        step_targets,
    })
}

struct Builder<'a> {
    program: &'a mut Program,
    index: &'a ProgramIndex,
    guards: &'a mut HashMap<ExprId, AssocAncestorGuard>,
    span: Span,
    source_index: usize,
    compile_half: bool,
}

impl<'a> Builder<'a> {
    fn push_expr(&mut self, kind: ExprKind, context: ExprContext) -> ExprId {
        let id = ExprId(self.program.exprs.len());
        self.program.exprs.push(Expr {
            kind,
            span: self.span.clone(),
            context,
            source_index: self.source_index,
            compile_half: self.compile_half,
        });
        id
    }

    fn push_val(&mut self, kind: ExprKind) -> ExprId {
        self.push_expr(kind, ExprContext::Value)
    }

    fn push_local(&mut self, name: &str) -> LocalId {
        let id = LocalId(self.program.locals.len());
        self.program.locals.push(LocalBinding {
            name: name.to_owned(),
            span: self.span.clone(),
            source_index: self.source_index,
        });
        id
    }

    fn local_ref(&mut self, local: LocalId) -> ExprId {
        self.push_val(ExprKind::Local(local))
    }

    fn clone_simple(&mut self, id: ExprId) -> ExprId {
        let kind = self.program.exprs[id.0].kind.clone();
        self.push_val(kind)
    }

    fn call_get(&mut self, target: ExprId, key_expr: ExprId) -> ExprId {
        let callee = self.push_val(ExprKind::CoreFn(CoreFnId::Get));
        let key = self.clone_simple(key_expr);
        self.push_val(ExprKind::Call {
            callee,
            args: vec![target, key],
        })
    }

    fn call_assoc(&mut self, target: ExprId, key_expr: ExprId, val: ExprId) -> ExprId {
        let callee = self.push_val(ExprKind::CoreFn(CoreFnId::Assoc));
        let key = self.clone_simple(key_expr);
        self.push_val(ExprKind::Call {
            callee,
            args: vec![target, key, val],
        })
    }

    fn call_assoc_in(&mut self, target: ExprId, path_expr: ExprId, val: ExprId) -> ExprId {
        let callee = self.push_val(ExprKind::CoreFn(CoreFnId::AssocIn));
        self.push_val(ExprKind::Call {
            callee,
            args: vec![target, path_expr, val],
        })
    }

    fn call_guard(&mut self, target: ExprId, key_exprs: &[ExprId]) -> ExprId {
        let callee = self.push_val(ExprKind::CoreFn(CoreFnId::Boolean));
        let mut args = Vec::with_capacity(1 + key_exprs.len());
        args.push(target);
        for &k in key_exprs {
            args.push(self.clone_simple(k));
        }
        let guard = if key_exprs.len() == 1 {
            AssocAncestorGuard::SingleKey
        } else {
            AssocAncestorGuard::MultiKey
        };
        let call_id = self.push_val(ExprKind::Call { callee, args });
        self.guards.insert(call_id, guard);
        self.push_val(ExprKind::BooleanHint(call_id))
    }

    fn if_expr(&mut self, test: ExprId, yes: ExprId, no: ExprId) -> ExprId {
        self.push_val(ExprKind::If { test, yes, no })
    }

    /// Lower an unshared suffix `[k_0, ..., k_{r-1}]` (`r >= 1`) onto `target`
    /// with already-evaluated `val`, preserving exact `assocInSeq` lookup and
    /// assoc order without `seq`/`first`/`next` overhead.
    fn lower_unshared_suffix(&mut self, target: ExprId, keys: &[ExprId], val: ExprId) -> ExprId {
        debug_assert!(!keys.is_empty());
        if keys.len() == 1 {
            return self.call_assoc(target, keys[0], val);
        }
        let u = self.push_local("ai_u");
        let u_get = self.local_ref(u);
        let child = self.call_get(u_get, keys[0]);
        let inner = self.lower_unshared_suffix(child, &keys[1..], val);
        let u_assoc = self.local_ref(u);
        let assoc_call = self.call_assoc(u_assoc, keys[0], inner);
        self.push_val(ExprKind::Let {
            bindings: vec![(u, target)],
            body: assoc_call,
        })
    }
}

/// Represent a node's evaluated handle during lowering.
#[derive(Clone, Copy)]
enum ValHandle {
    Nil,
    Local(LocalId),
    Trivial(ExprId),
}

impl ValHandle {
    fn to_expr(self, b: &mut Builder<'_>) -> ExprId {
        match self {
            ValHandle::Nil => b.push_val(ExprKind::Nil),
            ValHandle::Local(l) => b.local_ref(l),
            ValHandle::Trivial(id) => b.clone_simple(id),
        }
    }
}

/// Emit bottom-up rebuild of shared ancestors (`shared_ancestors` in top-down order).
fn build_bottom_up_rebuild(
    b: &mut Builder<'_>,
    plan: &GroupPlan,
    node_handles: &[Option<ValHandle>],
    leaf_parent_cur: &[Option<ValHandle>],
    child_results: &[Option<ValHandle>],
) -> ExprId {
    let mut rebuilt: Vec<Option<ExprId>> = vec![None; plan.node_count];
    for &u in plan.shared_ancestors.iter().rev() {
        let mut acc = node_handles[u].expect("shared ancestor handle").to_expr(b);
        for &(key_expr, child_u) in &plan.children_order[u] {
            let child_val = match plan.node_roles[child_u] {
                NodeRole::SharedAncestor => rebuilt[child_u].expect("rebuilt child"),
                NodeRole::SharedLeafParent => leaf_parent_cur[child_u]
                    .expect("leaf parent final value")
                    .to_expr(b),
                NodeRole::Leaf(_) | NodeRole::UnsharedSubtree => child_results[child_u]
                    .expect("leaf/unshared child result")
                    .to_expr(b),
            };
            acc = b.call_assoc(acc, key_expr, child_val);
        }
        rebuilt[u] = Some(acc);
    }
    rebuilt[0].expect("rebuilt root")
}

/// Lower one validated [`GroupPlan`] onto `base_expr`.
fn lower_plan(
    b: &mut Builder<'_>,
    base_expr: ExprId,
    steps: &[AssocInStep],
    plan: &GroupPlan,
) -> ExprId {
    let mut outer_bindings: Vec<(LocalId, ExprId)> = Vec::new();
    let mut node_handles: Vec<Option<ValHandle>> = vec![None; plan.node_count];

    let root_handle = if matches!(b.program.exprs[base_expr.0].kind, ExprKind::Nil) {
        ValHandle::Nil
    } else if is_trivial_operand(b.program, b.index, base_expr) {
        ValHandle::Trivial(base_expr)
    } else {
        let m0 = b.push_local("ai_root");
        outer_bindings.push((m0, base_expr));
        ValHandle::Local(m0)
    };
    node_handles[0] = Some(root_handle);

    // ------------------------------------------------------------------ Mode 1: Guardless
    if plan.all_ancestors_proven {
        for &u in plan.shared_ancestors.iter().skip(1) {
            if plan.prov_is_nil[u] {
                node_handles[u] = Some(ValHandle::Nil);
            } else {
                let p = plan.node_parents[u].unwrap();
                let parent_expr = node_handles[p].unwrap().to_expr(b);
                let get_call = b.call_get(parent_expr, plan.node_edge_key_exprs[u].unwrap());
                let loc = b.push_local("ai_anc");
                outer_bindings.push((loc, get_call));
                node_handles[u] = Some(ValHandle::Local(loc));
            }
        }

        let body = if plan.single_leaf_parent_only {
            let lp = plan.shared_leaf_parents[0];
            let mut acc = if plan.prov_is_nil[lp] {
                b.push_val(ExprKind::Nil)
            } else {
                let p = plan.node_parents[lp].unwrap();
                let parent_expr = node_handles[p].unwrap().to_expr(b);
                b.call_get(parent_expr, plan.node_edge_key_exprs[lp].unwrap())
            };
            for (i, step) in steps.iter().enumerate() {
                let StepTarget::SharedLeafParent { leaf_key_expr, .. } = plan.step_targets[i]
                else {
                    unreachable!();
                };
                acc = b.call_assoc(acc, leaf_key_expr, step.val_expr);
            }
            let mut cur_child = acc;
            for &u in plan.shared_ancestors.iter().rev() {
                let (key_expr, _) = plan.children_order[u][0];
                let anc = node_handles[u].unwrap().to_expr(b);
                cur_child = b.call_assoc(anc, key_expr, cur_child);
            }
            cur_child
        } else {
            let mut leaf_parent_cur: Vec<Option<ValHandle>> = vec![None; plan.node_count];
            for &lp in &plan.shared_leaf_parents {
                if plan.prov_is_nil[lp] {
                    leaf_parent_cur[lp] = Some(ValHandle::Nil);
                } else {
                    let p = plan.node_parents[lp].unwrap();
                    let parent_expr = node_handles[p].unwrap().to_expr(b);
                    let get_call = b.call_get(parent_expr, plan.node_edge_key_exprs[lp].unwrap());
                    let loc = b.push_local("ai_lp");
                    outer_bindings.push((loc, get_call));
                    leaf_parent_cur[lp] = Some(ValHandle::Local(loc));
                }
            }

            let mut child_results: Vec<Option<ValHandle>> = vec![None; plan.node_count];
            for (i, step) in steps.iter().enumerate() {
                match &plan.step_targets[i] {
                    StepTarget::SharedLeafParent { lp, leaf_key_expr } => {
                        let cur_expr = leaf_parent_cur[*lp].unwrap().to_expr(b);
                        let assoc_call = b.call_assoc(cur_expr, *leaf_key_expr, step.val_expr);
                        let loc = b.push_local("ai_lp");
                        outer_bindings.push((loc, assoc_call));
                        leaf_parent_cur[*lp] = Some(ValHandle::Local(loc));
                    }
                    StepTarget::DirectLeaf { leaf_u } => {
                        let h = if is_trivial_operand(b.program, b.index, step.val_expr) {
                            ValHandle::Trivial(step.val_expr)
                        } else {
                            let v_loc = b.push_local("ai_v");
                            outer_bindings.push((v_loc, step.val_expr));
                            ValHandle::Local(v_loc)
                        };
                        child_results[*leaf_u] = Some(h);
                    }
                    StepTarget::Unshared {
                        parent_sa,
                        top_u,
                        top_key_expr,
                        suffix_keys,
                    } => {
                        let v_expr = if is_trivial_operand(b.program, b.index, step.val_expr) {
                            b.clone_simple(step.val_expr)
                        } else {
                            let v_loc = b.push_local("ai_v");
                            outer_bindings.push((v_loc, step.val_expr));
                            b.local_ref(v_loc)
                        };
                        let top_val = if plan.prov_is_nil[*parent_sa] {
                            b.push_val(ExprKind::Nil)
                        } else {
                            let parent_expr = node_handles[*parent_sa].unwrap().to_expr(b);
                            b.call_get(parent_expr, *top_key_expr)
                        };
                        let res = b.lower_unshared_suffix(top_val, suffix_keys, v_expr);
                        let r_loc = b.push_local("ai_sub");
                        outer_bindings.push((r_loc, res));
                        child_results[*top_u] = Some(ValHandle::Local(r_loc));
                    }
                }
            }

            build_bottom_up_rebuild(b, plan, &node_handles, &leaf_parent_cur, &child_results)
        };
        return if outer_bindings.is_empty() {
            body
        } else {
            b.push_val(ExprKind::Let {
                bindings: outer_bindings,
                body,
            })
        };
    }

    // --------------------------------------------------------- Mode 2: Single-`if` guarded
    // Evaluate step 0's value (which may be effectful or mutate escaped
    // storage) and the pure tail values BEFORE running guards or reading any
    // shared ancestor.
    let mut prebound_vals: Vec<Option<ValHandle>> = vec![None; steps.len()];
    for (i, step) in steps.iter().enumerate() {
        let h = if is_trivial_operand(b.program, b.index, step.val_expr) {
            ValHandle::Trivial(step.val_expr)
        } else {
            let v_loc = b.push_local("ai_v");
            outer_bindings.push((v_loc, step.val_expr));
            ValHandle::Local(v_loc)
        };
        prebound_vals[i] = Some(h);
    }

    let mut cur_ok: Option<LocalId> = None;
    for &u in &plan.shared_ancestors {
        if u > 0 {
            if plan.prov_is_nil[u] {
                node_handles[u] = Some(ValHandle::Nil);
            } else {
                let p = plan.node_parents[u].unwrap();
                let parent_expr = node_handles[p].unwrap().to_expr(b);
                let get_call = b.call_get(parent_expr, plan.node_edge_key_exprs[u].unwrap());
                let read_expr = if let Some(ok) = cur_ok {
                    let ok_ref = b.local_ref(ok);
                    let nil_expr = b.push_val(ExprKind::Nil);
                    b.if_expr(ok_ref, get_call, nil_expr)
                } else {
                    get_call
                };
                let loc = b.push_local("ai_anc");
                outer_bindings.push((loc, read_expr));
                node_handles[u] = Some(ValHandle::Local(loc));
            }
        }

        if !plan.statically_eligible[u] {
            let target_expr = node_handles[u].unwrap().to_expr(b);
            let child_keys: Vec<ExprId> = plan.children_order[u].iter().map(|&(k, _)| k).collect();
            let guard_call = b.call_guard(target_expr, &child_keys);
            let ok_expr = if let Some(prev_ok) = cur_ok {
                let prev_ref = b.local_ref(prev_ok);
                let false_expr = b.push_val(ExprKind::Bool(false));
                b.if_expr(prev_ref, guard_call, false_expr)
            } else {
                guard_call
            };
            let ok_loc = b.push_local("ai_ok");
            outer_bindings.push((ok_loc, ok_expr));
            cur_ok = Some(ok_loc);
        }
    }
    let final_ok = cur_ok.expect("guarded mode must have at least one guard");

    let fast_branch = if plan.single_leaf_parent_only {
        let lp = plan.shared_leaf_parents[0];
        let mut acc = if plan.prov_is_nil[lp] {
            b.push_val(ExprKind::Nil)
        } else {
            let p = plan.node_parents[lp].unwrap();
            let parent_expr = node_handles[p].unwrap().to_expr(b);
            b.call_get(parent_expr, plan.node_edge_key_exprs[lp].unwrap())
        };
        for (i, _) in steps.iter().enumerate() {
            let StepTarget::SharedLeafParent { leaf_key_expr, .. } = plan.step_targets[i] else {
                unreachable!();
            };
            let val_expr = prebound_vals[i].unwrap().to_expr(b);
            acc = b.call_assoc(acc, leaf_key_expr, val_expr);
        }
        let mut cur_child = acc;
        for &u in plan.shared_ancestors.iter().rev() {
            let (key_expr, _) = plan.children_order[u][0];
            let anc = node_handles[u].unwrap().to_expr(b);
            cur_child = b.call_assoc(anc, key_expr, cur_child);
        }
        cur_child
    } else {
        let mut fast_bindings: Vec<(LocalId, ExprId)> = Vec::new();
        let mut leaf_parent_cur: Vec<Option<ValHandle>> = vec![None; plan.node_count];
        for &lp in &plan.shared_leaf_parents {
            if plan.prov_is_nil[lp] {
                leaf_parent_cur[lp] = Some(ValHandle::Nil);
            } else {
                let p = plan.node_parents[lp].unwrap();
                let parent_expr = node_handles[p].unwrap().to_expr(b);
                let get_call = b.call_get(parent_expr, plan.node_edge_key_exprs[lp].unwrap());
                let loc = b.push_local("ai_lp");
                fast_bindings.push((loc, get_call));
                leaf_parent_cur[lp] = Some(ValHandle::Local(loc));
            }
        }

        let mut child_results: Vec<Option<ValHandle>> = vec![None; plan.node_count];
        for (i, _) in steps.iter().enumerate() {
            let val_h = prebound_vals[i].unwrap();
            match &plan.step_targets[i] {
                StepTarget::SharedLeafParent { lp, leaf_key_expr } => {
                    let cur_expr = leaf_parent_cur[*lp].unwrap().to_expr(b);
                    let val_expr = val_h.to_expr(b);
                    let assoc_call = b.call_assoc(cur_expr, *leaf_key_expr, val_expr);
                    let loc = b.push_local("ai_lp");
                    fast_bindings.push((loc, assoc_call));
                    leaf_parent_cur[*lp] = Some(ValHandle::Local(loc));
                }
                StepTarget::DirectLeaf { leaf_u } => {
                    child_results[*leaf_u] = Some(val_h);
                }
                StepTarget::Unshared {
                    parent_sa,
                    top_u,
                    top_key_expr,
                    suffix_keys,
                } => {
                    let top_val = if plan.prov_is_nil[*parent_sa] {
                        b.push_val(ExprKind::Nil)
                    } else {
                        let parent_expr = node_handles[*parent_sa].unwrap().to_expr(b);
                        b.call_get(parent_expr, *top_key_expr)
                    };
                    let val_expr = val_h.to_expr(b);
                    let res = b.lower_unshared_suffix(top_val, suffix_keys, val_expr);
                    let r_loc = b.push_local("ai_sub");
                    fast_bindings.push((r_loc, res));
                    child_results[*top_u] = Some(ValHandle::Local(r_loc));
                }
            }
        }

        let fast_body =
            build_bottom_up_rebuild(b, plan, &node_handles, &leaf_parent_cur, &child_results);
        if fast_bindings.is_empty() {
            fast_body
        } else {
            b.push_val(ExprKind::Let {
                bindings: fast_bindings,
                body: fast_body,
            })
        }
    };

    let mut slow_acc = root_handle.to_expr(b);
    for (i, step) in steps.iter().enumerate() {
        let val_expr = prebound_vals[i].unwrap().to_expr(b);
        slow_acc = b.call_assoc_in(slow_acc, step.path_expr, val_expr);
    }

    let ok_ref = b.local_ref(final_ok);
    let body = b.if_expr(ok_ref, fast_branch, slow_acc);
    b.push_val(ExprKind::Let {
        bindings: outer_bindings,
        body,
    })
}

/// Owned segment of a maximal `assoc-in` chain after greedy prefix-trie planning.
enum PlannedSegment {
    Unchanged(std::ops::Range<usize>),
    SharedGroup(Box<GroupPlan>),
}

/// Partition `steps` greedily in `O(total path components)` into owned
/// [`PlannedSegment`]s while borrowing `&Program`.
fn plan_chain(
    program: &Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    base_expr: ExprId,
    steps: &[AssocInStep],
) -> (Vec<PlannedSegment>, usize) {
    let mut segments: Vec<PlannedSegment> = Vec::new();
    let mut planned_groups = 0usize;

    let mut group_start = 0usize;
    let mut group_paths: Vec<Vec<(PathKey<'_>, ExprId)>> = Vec::new();
    let mut trie = PrefixTrie::new();

    let flush = |segments: &mut Vec<PlannedSegment>,
                 planned_groups: &mut usize,
                 start: usize,
                 end: usize,
                 paths: &mut Vec<Vec<(PathKey<'_>, ExprId)>>,
                 trie: &mut PrefixTrie<'_>| {
        if start >= end {
            paths.clear();
            *trie = PrefixTrie::new();
            return;
        }
        if trie.saved_ancestors() == 0 {
            segments.push(PlannedSegment::Unchanged(start..end));
            paths.clear();
            *trie = PrefixTrie::new();
            return;
        }

        // Trim leading and trailing steps whose first key has `path_count == 1`.
        let mut lo = 0usize;
        let mut hi = paths.len();
        while lo < hi {
            let root_child = trie.nodes[0].find_child(paths[lo][0].0).unwrap();
            if trie.nodes[root_child].path_count == 1 {
                lo += 1;
            } else {
                break;
            }
        }
        while hi > lo {
            let root_child = trie.nodes[0].find_child(paths[hi - 1][0].0).unwrap();
            if trie.nodes[root_child].path_count == 1 {
                hi -= 1;
            } else {
                break;
            }
        }

        if lo > 0 {
            segments.push(PlannedSegment::Unchanged(start..(start + lo)));
        }

        let group_range = (start + lo)..(start + hi);
        let group_base = (group_range.start == 0).then_some(base_expr);

        let maybe_plan = if lo == 0 && hi == paths.len() {
            let mut taken = std::mem::replace(trie, PrefixTrie::new());
            build_group_plan(
                program,
                facts,
                index,
                group_base,
                group_range.clone(),
                &steps[group_range.clone()],
                &mut taken,
            )
        } else {
            let mut trimmed = PrefixTrie::new();
            for (idx, p) in paths[lo..hi].iter().enumerate() {
                trimmed.insert(idx, p);
            }
            *trie = PrefixTrie::new();
            if trimmed.saved_ancestors() > 0 {
                build_group_plan(
                    program,
                    facts,
                    index,
                    group_base,
                    group_range.clone(),
                    &steps[group_range.clone()],
                    &mut trimmed,
                )
            } else {
                None
            }
        };

        if let Some(plan) = maybe_plan {
            segments.push(PlannedSegment::SharedGroup(Box::new(plan)));
            *planned_groups += 1;
        } else {
            segments.push(PlannedSegment::Unchanged(group_range));
        }

        if hi < paths.len() {
            segments.push(PlannedSegment::Unchanged((start + hi)..end));
        }
        paths.clear();
    };

    let base_is_fresh = !matches!(
        static_provenance(program, facts, index, base_expr, 4),
        StaticProvenance::Unknown
    );

    for (i, step) in steps.iter().enumerate() {
        let Some(path) = extract_literal_path(program, step.path_expr) else {
            flush(
                &mut segments,
                &mut planned_groups,
                group_start,
                i,
                &mut group_paths,
                &mut trie,
            );
            segments.push(PlannedSegment::Unchanged(i..(i + 1)));
            group_start = i + 1;
            continue;
        };

        let guarded_effect_barrier = i > group_start
            && (group_start > 0 || !base_is_fresh)
            && !is_pure_value_expr(program, facts, index, step.val_expr, 4);

        if guarded_effect_barrier || trie.has_conflict(&path) {
            flush(
                &mut segments,
                &mut planned_groups,
                group_start,
                i,
                &mut group_paths,
                &mut trie,
            );
            group_start = i;
        }

        let rel_idx = i - group_start;
        trie.insert(rel_idx, &path);
        group_paths.push(path);
    }

    flush(
        &mut segments,
        &mut planned_groups,
        group_start,
        steps.len(),
        &mut group_paths,
        &mut trie,
    );

    (segments, planned_groups)
}

/// Rewrite a chain `(base_expr, steps)` if at least one group saves ancestor
/// lookups and copies compactly. Returns `Some((new_root_expr, groups))`.
fn rewrite_chain(
    program: &mut Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    guards: &mut HashMap<ExprId, AssocAncestorGuard>,
    base_expr: ExprId,
    steps: &[AssocInStep],
    anchor_expr: ExprId,
) -> Option<(ExprId, usize)> {
    if steps.len() < 2 {
        return None;
    }
    let (segments, planned_groups) = plan_chain(program, facts, index, base_expr, steps);
    if planned_groups == 0 {
        return None;
    }

    let (span, source_index, compile_half) = {
        let expr = &program.exprs[anchor_expr.0];
        (expr.span.clone(), expr.source_index, expr.compile_half)
    };
    let mut b = Builder {
        program,
        index,
        guards,
        span,
        source_index,
        compile_half,
    };

    let mut acc = base_expr;
    for seg in &segments {
        match seg {
            PlannedSegment::Unchanged(range) => {
                for step in &steps[range.clone()] {
                    acc = b.call_assoc_in(acc, step.path_expr, step.val_expr);
                }
            }
            PlannedSegment::SharedGroup(plan) => {
                acc = lower_plan(&mut b, acc, &steps[plan.range.clone()], plan);
            }
        }
    }
    Some((acc, planned_groups))
}

struct Rewriter<'a> {
    program: &'a mut Program,
    facts: &'a ProgramFacts,
    index: &'a ProgramIndex,
    orig_expr_len: usize,
    visited: Vec<bool>,
    guards: HashMap<ExprId, AssocAncestorGuard>,
    rewritten_groups: usize,
}

impl<'a> Rewriter<'a> {
    fn visit(&mut self, id: ExprId) {
        if id.0 >= self.orig_expr_len || std::mem::replace(&mut self.visited[id.0], true) {
            return;
        }
        record_edit_visit(1);

        // 1. `let` binding chains (including optional flow into `body`).
        if matches!(self.program.exprs[id.0].kind, ExprKind::Let { .. }) {
            self.visit_let(id);
            return;
        }

        // 2. Standalone nested `assoc-in` call chains.
        if let Some((base_expr, steps)) = unwind_nested_assoc_in(self.program, id) {
            for step in &steps {
                if step.call_id.0 < self.orig_expr_len {
                    self.visited[step.call_id.0] = true;
                }
            }
            self.visit(base_expr);
            for step in &steps {
                self.visit(step.path_expr);
                self.visit(step.val_expr);
            }
            if let Some((new_expr, groups)) = rewrite_chain(
                self.program,
                self.facts,
                self.index,
                &mut self.guards,
                base_expr,
                &steps,
                id,
            ) {
                let new_kind = self.program.exprs[new_expr.0].kind.clone();
                self.program.exprs[id.0].kind = new_kind;
                self.rewritten_groups += groups;
            }
            return;
        }

        // 3. All other expressions: visit children.
        let mut children = Vec::new();
        visit_children(&self.program.exprs[id.0].kind, |child| {
            if child.0 < self.orig_expr_len && !self.visited[child.0] {
                children.push(child);
            }
        });
        for child in children {
            self.visit(child);
        }
    }

    fn visit_let(&mut self, id: ExprId) {
        // Fast path: if no binding is an `assoc-in` call, visit children without
        // cloning the binding vector.
        let has_assoc_in_binding = match &self.program.exprs[id.0].kind {
            ExprKind::Let { bindings, .. } => bindings
                .iter()
                .any(|&(_, init)| is_assoc_in_call(self.program, init)),
            _ => unreachable!(),
        };
        if !has_assoc_in_binding {
            let mut children = Vec::new();
            visit_children(&self.program.exprs[id.0].kind, |child| {
                if child.0 < self.orig_expr_len && !self.visited[child.0] {
                    children.push(child);
                }
            });
            for child in children {
                self.visit(child);
            }
            return;
        }

        let (bindings, mut body) = match &self.program.exprs[id.0].kind {
            ExprKind::Let { bindings, body } => (bindings.clone(), *body),
            _ => unreachable!(),
        };

        let mut new_bindings: Vec<(LocalId, ExprId)> = Vec::with_capacity(bindings.len());
        let mut changed = false;
        let mut absorbed_body = false;
        let mut i = 0usize;

        while i < bindings.len() {
            let (first_local, first_init) = bindings[i];
            let Some((base_expr, mut steps)) = unwind_nested_assoc_in(self.program, first_init)
            else {
                self.visit(first_init);
                new_bindings.push((first_local, first_init));
                i += 1;
                continue;
            };

            for step in &steps {
                if step.call_id.0 < self.orig_expr_len {
                    self.visited[step.call_id.0] = true;
                }
            }

            // Extend across adjacent single-use `let` bindings.
            let mut end = i + 1;
            let mut prev_local = first_local;
            while end < bindings.len() && self.index.is_single_use_immutable_let(prev_local) {
                let (next_local, next_init) = bindings[end];
                let Some((next_base, next_steps)) = unwind_nested_assoc_in(self.program, next_init)
                else {
                    break;
                };
                if !matches!(
                    self.program.exprs[next_base.0].kind,
                    ExprKind::Local(l) if l == prev_local
                ) {
                    break;
                }
                for step in &next_steps {
                    if step.call_id.0 < self.orig_expr_len {
                        self.visited[step.call_id.0] = true;
                    }
                }
                steps.extend(next_steps);
                prev_local = next_local;
                end += 1;
            }

            // Also check if the last binding flows directly into `body`.
            let mut absorbs_body_here = false;
            if end == bindings.len()
                && self.index.is_single_use_immutable_let(prev_local)
                && let Some((body_base, body_steps)) = unwind_nested_assoc_in(self.program, body)
                && matches!(
                    self.program.exprs[body_base.0].kind,
                    ExprKind::Local(l) if l == prev_local
                )
            {
                for step in &body_steps {
                    if step.call_id.0 < self.orig_expr_len {
                        self.visited[step.call_id.0] = true;
                    }
                }
                steps.extend(body_steps);
                absorbs_body_here = true;
            }

            self.visit(base_expr);
            for step in &steps {
                self.visit(step.path_expr);
                self.visit(step.val_expr);
            }

            let anchor = if absorbs_body_here {
                body
            } else {
                bindings[end - 1].1
            };

            if let Some((rewritten, groups)) = rewrite_chain(
                self.program,
                self.facts,
                self.index,
                &mut self.guards,
                base_expr,
                &steps,
                anchor,
            ) {
                self.rewritten_groups += groups;
                changed = true;
                if absorbs_body_here {
                    body = rewritten;
                    absorbed_body = true;
                } else {
                    new_bindings.push((prev_local, rewritten));
                }
            } else {
                for &(l, init) in &bindings[i..end] {
                    new_bindings.push((l, init));
                }
                if absorbs_body_here {
                    absorbed_body = true;
                }
            }

            i = end;
        }

        if !absorbed_body {
            self.visit(body);
        }

        if changed {
            if new_bindings.is_empty() {
                let body_kind = self.program.exprs[body.0].kind.clone();
                self.program.exprs[id.0].kind = body_kind;
            } else {
                self.program.exprs[id.0].kind = ExprKind::Let {
                    bindings: new_bindings,
                    body,
                };
            }
        }
    }
}

/// Share ancestor edits across compatible sibling `assoc-in` paths in `program`.
pub(crate) fn share_assoc_in_ancestors(
    program: &mut Program,
    facts: &ProgramFacts,
) -> AssocInFusionResult {
    if !facts.has_assoc_in()
        || !facts.core_protocols_intact()
        || !facts.core_slots_runtime_only()
        || facts.has_dynamic_eval()
        || facts.replaced(CoreFnId::AssocIn)
        || facts.replaced(CoreFnId::Assoc)
        || facts.replaced(CoreFnId::Get)
        || facts.replaced(CoreFnId::Seq)
        || facts.replaced(CoreFnId::First)
        || facts.replaced(CoreFnId::Next)
    {
        return AssocInFusionResult::default();
    }

    let index = ProgramIndex::build(program, facts);
    let orig_expr_len = program.exprs.len();
    let root = program.root;

    let mut rewriter = Rewriter {
        program,
        facts,
        index: &index,
        orig_expr_len,
        visited: vec![false; orig_expr_len],
        guards: HashMap::new(),
        rewritten_groups: 0,
    };
    rewriter.visit(root);

    AssocInFusionResult {
        guards: rewriter.guards,
        rewritten_groups: rewriter.rewritten_groups,
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        ApplicationOptions, MacroHost, OptimizationLevel, analyze_with_macros, parse,
        prepare_application,
    };

    fn emit_advanced_readable(source: &str) -> String {
        let mut host = MacroHost::new();
        let forms = parse(source).unwrap_or_else(|e| panic!("parse failed: {e:?}"));
        let program = analyze_with_macros(source, &forms, &mut host)
            .unwrap_or_else(|e| panic!("analyze failed: {e:?}"));
        let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
        opts.pseudo_names = true;
        prepare_application(&program, opts).emit_js()
    }

    fn count_substr(haystack: &str, needle: &str) -> usize {
        haystack.matches(needle).count()
    }

    #[test]
    fn guardless_literal_map_eliminates_assoc_in_and_saves_lookups_and_copies() {
        let js = emit_advanced_readable(
            r#"(defn update-lit [x]
                 (-> {:a {:b {:w 0}}}
                     (assoc-in [:a :b :x] x)
                     (assoc-in [:a :b :y] (+ x 1))
                     (assoc-in [:a :b :z] (+ x 2))))
               [(update-lit 1) (update-lit 2)]"#,
        );
        // Guardless Mode 1: no runtime eligibility guard, no assocIn retained.
        assert!(
            !js.contains("assocAncestorEligible"),
            "expected guardless lowering for fresh literal map:\n{js}"
        );
        assert!(
            !js.contains("rt$assocIn("),
            "expected assoc-in calls to be eliminated:\n{js}"
        );
        // 3 sibling paths at depth 3 -> 2 ancestor lookups (down from 6; the root
        // literal lookup even specializes to `rt$mapValueAt`) and 5 assocSite copies (down from 9).
        assert_eq!(
            count_substr(&js, "rt$getSite(") + count_substr(&js, "rt$mapValueAt("),
            2
        );
        assert_eq!(count_substr(&js, "rt$assocSite("), 5);
    }

    #[test]
    fn guardless_nil_root_eliminates_all_ancestor_lookups() {
        let js = emit_advanced_readable(
            r#"(defn from-nil [x]
                 (-> nil
                     (assoc-in [:a :b :x] x)
                     (assoc-in [:a :b :y] (+ x 1))))
               [(from-nil 1) (from-nil 2)]"#,
        );
        assert!(!js.contains("assocAncestorEligible"));
        assert!(!js.contains("rt$assocIn("));
        assert_eq!(count_substr(&js, "rt$getSite("), 0);
        // 2 leaf assocs + 2 ancestor assocs (:b into nil, :a into nil) = 4 (down from 6).
        assert_eq!(count_substr(&js, "rt$assocSite("), 4);
    }

    #[test]
    fn guarded_effectful_first_value_runs_before_guard_and_multi_effect_guarded_stays_unchanged() {
        // Effectful first value + pure tail values: fuses safely by evaluating
        // step 0's value BEFORE the guard and ancestor reads.
        let js_first_eff = emit_advanced_readable(
            r#"(def log (atom []))
               (defn eff [tag v] (swap! log conj tag) v)
               (defn update-first-eff [m]
                 (-> m
                     (assoc-in [:a :b :x] (eff :e1 1))
                     (assoc-in [:a :b :y] 2)
                     (assoc-in [:a :b :z] 3)))
               [(update-first-eff {:a {:b {}}}) (update-first-eff nil)]"#,
        );
        assert!(js_first_eff.contains("rt$assocAncestorEligible1("));
        assert!(!js_first_eff.contains("rt$assocAncestorEligibleN("));
        assert_eq!(count_substr(&js_first_eff, "\"e1\""), 1);
        let eff_pos = js_first_eff
            .find("eff(")
            .or_else(|| js_first_eff.find("\"e1\""))
            .unwrap();
        let guard_pos = js_first_eff.find("rt$assocAncestorEligible1(").unwrap();
        assert!(
            eff_pos < guard_pos,
            "step 0 effectful value must evaluate before guard:\n{js_first_eff}"
        );

        // Unknown receiver with effectful tail values cannot prove ancestor
        // storage stability across intervening effects: preserve original assoc-in.
        let js_multi_eff = emit_advanced_readable(
            r#"(def log (atom []))
               (defn eff [tag v] (swap! log conj tag) v)
               (defn update-dyn [m]
                 (-> m
                     (assoc-in [:a :b :x] (eff :e1 1))
                     (assoc-in [:a :b :y] (eff :e2 2))
                     (assoc-in [:a :b :z] (eff :e3 3))))
               [(update-dyn {:a {:b {}}}) (update-dyn nil)]"#,
        );
        assert!(
            !js_multi_eff.contains("assocAncestorEligible"),
            "guarded chain with effectful tail values must not emit guard:\n{js_multi_eff}"
        );
        assert!(
            js_multi_eff.contains("rt$assocIn("),
            "guarded chain with effectful tail values must keep original assoc-in:\n{js_multi_eff}"
        );

        // Fresh unescaped literal map with multiple effectful values still
        // fuses guardlessly because no effect can reach its storage.
        let js_fresh_eff = emit_advanced_readable(
            r#"(def log (atom []))
               (defn eff [tag v] (swap! log conj tag) v)
               (defn update-fresh []
                 (-> {:a {:b {:w 0}}}
                     (assoc-in [:a :b :x] (eff :e1 1))
                     (assoc-in [:a :b :y] (eff :e2 2))
                     (assoc-in [:a :b :z] (eff :e3 3))))
               [(update-fresh) (update-fresh)]"#,
        );
        assert!(!js_fresh_eff.contains("assocAncestorEligible"));
        assert!(!js_fresh_eff.contains("rt$assocIn("));
        assert_eq!(count_substr(&js_fresh_eff, "rt$assocSite("), 5);
    }

    #[test]
    fn guarded_nested_fork_uses_multi_key_guard_on_fork_ancestor() {
        let js = emit_advanced_readable(
            r#"(defn fork-dyn [m x]
                 (-> m
                     (assoc-in [:a :b :x] x)
                     (assoc-in [:a :b :y] 2)
                     (assoc-in [:a :c :p] 3)
                     (assoc-in [:a :c :q] 4)))
               [(fork-dyn {:a {:b {} :c {}}} 1) (fork-dyn nil 2)]"#,
        );
        assert!(js.contains("rt$assocAncestorEligible1("));
        assert!(js.contains("rt$assocAncestorEligibleN("));
    }

    #[test]
    fn unsupported_cases_leave_assoc_in_unchanged_without_guard_runtime() {
        let unsupported_programs = [
            // Dynamic path key
            r#"(defn f [m k] (-> m (assoc-in [:a :b :x] 1) (assoc-in [:a k :y] 2))) [(f {} :b) (f {} :c)]"#,
            // Prefix-then-descendant overlap
            r#"(defn f [m] (-> m (assoc-in [:a :b] {:x 1}) (assoc-in [:a :b :y] 2))) [(f {}) (f nil)]"#,
            // Descendant-then-prefix overlap
            r#"(defn f [m] (-> m (assoc-in [:a :b :x] 1) (assoc-in [:a :b] {:y 2}))) [(f {}) (f nil)]"#,
            // Duplicate leaf path
            r#"(defn f [m] (-> m (assoc-in [:a :b :x] 1) (assoc-in [:a :b :x] 2))) [(f {}) (f nil)]"#,
            // Disjoint prefixes (zero savings)
            r#"(defn f [m] (-> m (assoc-in [:a :x] 1) (assoc-in [:b :y] 2))) [(f {}) (f nil)]"#,
            // Multi-use intermediate in let
            r#"(defn f [m] (let [m1 (assoc-in m [:a :b :x] 1) m2 (assoc-in m1 [:a :b :y] 2)] [m1 m2])) [(f {}) (f nil)]"#,
            // Replaced assoc-in
            r#"(defn f [m] (with-redefs [assoc-in (fn [x _ v] (assoc x :k v))] (-> m (assoc-in [:a :b :x] 1) (assoc-in [:a :b :y] 2)))) [(f {}) (f {:z 1})]"#,
            // Protocol extension on builtin map
            r#"(extend-type PersistentArrayMap IAssociative (-assoc [this k v] this))
               (defn f [m] (-> m (assoc-in [:a :b :x] 1) (assoc-in [:a :b :y] 2)))
               [(f {}) (f nil)]"#,
        ];

        for source in unsupported_programs {
            let js = emit_advanced_readable(source);
            assert!(
                !js.contains("assocAncestorEligible"),
                "unsupported case should not emit ancestor guard:\n{source}\n{js}"
            );
            assert!(
                js.contains("rt$assocIn(") || js.contains("core$assocIn"),
                "unsupported case should keep original assoc-in:\n{source}\n{js}"
            );
        }
    }
}
