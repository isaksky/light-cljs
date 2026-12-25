//! Share ancestor reads and rebuilds across sibling `assoc-in` paths
//! (`light-cljs-1273`, `light-cljs-1272`, `collection-edit-fusion`).
//!
//! Recognizes maximal nested `assoc-in` call chains (including those produced
//! by `->`) and single-use `let` chains of `assoc-in` linked by indexed
//! [`LocalId`] identities across multiple chains, single-use immutable aliases,
//! and safe intervening bindings, optionally flowing into the `let` body.
//! Groups compatible non-empty literal scalar key paths into a compile-time
//! prefix trie in `O(total path components)` time, reading and rebuilding
//! shared ancestors once when statically proven safe and profitable.
//!
//! Every rewrite is guardless (zero runtime guard helpers, zero backing-storage
//! probes) and preserves exact evaluation order, exception timing, protocol
//! dispatch, metadata, key retention, traversal order, storage stability across
//! intervening effects, and promotion:
//! - Every shared ancestor, shared leaf parent, and unshared-suffix intermediate
//!   node in the rewritten group must be statically proven to be `nil` or a
//!   fresh, unescaped ordinary array map literal (inline or same-frame
//!   single-use `let`, with distinct safe scalar keys and no unsafe promotion
//!   or value-equality collision).
//! - Empty map literals read a shared static and are never eligible. Other
//!   map and path literals must have no potential aliases in the constant
//!   pool. For potentially pooled maps we also require pure operands.
//!   Guaranteed unpooled sources (`nil`, `CoreFnId::ArrayMap`) allow
//!   effectful and throwing operands in exact source order.
//! - Whenever any proof fails (dynamic/escaped receiver, custom or nonstandard
//!   child, unsafe promotion, overlapping/dynamic paths, effectful operand on
//!   possibly-pooled storage, protocol override or redefinition), the original
//!   `assoc-in` calls are retained untouched.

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
use std::hash::{DefaultHasher, Hash, Hasher};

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

/// Advanced pools equal literal subterms across sites, including inside
/// metadata wrappers. A separate site could have exposed the backing array
/// to JS before this chain began. Fingerprint scalar items without descending
/// into map values. Equal pool entries must match, and collisions (including
/// maps with different nested values) just prevent fusion.
fn literal_fingerprint(program: &Program, kind: &ExprKind) -> Option<u64> {
    let items = match kind {
        ExprKind::Map(items) if items.len() <= 16 => items,
        ExprKind::Vector(items) | ExprKind::List(items) => items,
        _ => return None,
    };
    // In particular, {} reads PersistentArrayMap.EMPTY even at a unique
    // site. Either the binding or its shared storage can have changed.
    if items.is_empty() {
        return None;
    }
    let mut hash = DefaultHasher::new();
    std::mem::discriminant(kind).hash(&mut hash);
    record_edit_copied_or_traversed(items.len());
    for &item in items {
        extract_path_key(program, item).hash(&mut hash);
    }
    Some(hash.finish())
}

/// Single-pass linear index over reachable expressions and locals.
struct ProgramIndex {
    exposed_literals: HashSet<u64>,
    local_uses: Vec<u32>,
    local_mutated: Vec<bool>,
    local_same_frame_use: Vec<bool>,
    local_inits: Vec<Option<ExprId>>,
    numeric_locals: Vec<bool>,
}

impl ProgramIndex {
    fn build(program: &Program, facts: &ProgramFacts) -> Option<Self> {
        let expr_len = program.exprs.len();
        let local_len = program.locals.len();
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
        struct UseWalk<'a> {
            program: &'a Program,
            visited: Vec<bool>,
            stack: Vec<(ExprId, u32)>,
            local_uses: Vec<u32>,
            local_def_frame: Vec<u32>,
            local_same_frame_use: Vec<bool>,
        }

        impl<'a> UseWalk<'a> {
            fn record_use(&mut self, local: LocalId, frame: u32) {
                record_edit_use_lookup(1);
                if let Some(count) = self.local_uses.get_mut(local.0) {
                    *count = count.saturating_add(1);
                }
                if let Some(&def_frame) = self.local_def_frame.get(local.0)
                    && def_frame != frame
                    && let Some(same) = self.local_same_frame_use.get_mut(local.0)
                {
                    *same = false;
                }
            }

            // Capture tables in `Reify.captures` and `FnMethod.captures` are
            // read directly by `emitter.rs` even when no `ExprKind::Local`
            // remains in any method body (implicit `reify` lexical captures, or
            // folded dead branches inside `IFn` methods with `recur`). Count
            // each entry as a cross-frame use so captured chain tails, bases,
            // and aliases are never eliminated or treated as private.
            fn mark_captures(&mut self, caps: &[LocalId]) {
                record_edit_use_lookup(caps.len());
                for &cap in caps {
                    if let Some(count) = self.local_uses.get_mut(cap.0) {
                        *count = count.saturating_add(1);
                    }
                    if let Some(same) = self.local_same_frame_use.get_mut(cap.0) {
                        *same = false;
                    }
                }
            }

            fn push_child(&mut self, child: ExprId, child_frame: u32) {
                if !self.visited[child.0] {
                    self.stack.push((child, child_frame));
                } else if let ExprKind::Local(local) = self.program.exprs[child.0].kind {
                    self.record_use(local, child_frame);
                }
            }
        }

        let mut walk = UseWalk {
            program,
            visited: vec![false; expr_len],
            stack: vec![(program.root, 0u32)],
            local_uses: vec![0u32; local_len],
            local_def_frame: vec![u32::MAX; local_len],
            local_same_frame_use: vec![true; local_len],
        };
        let mut local_inits = vec![None; local_len];
        let mut loop_bindings: Vec<(RecurTargetId, ExprId)> = Vec::new();
        let mut recur_exprs: HashMap<RecurTargetId, Vec<ExprId>> = HashMap::new();

        let mut read_only_path = vec![false; expr_len];
        let mut seen_maps = HashSet::new();
        let mut exposed_literals = HashSet::new();
        let mut bases = Vec::new();
        let mut next_frame = 1u32;

        while let Some((id, frame)) = walk.stack.pop() {
            if std::mem::replace(&mut walk.visited[id.0], true) {
                if let ExprKind::Local(local) = program.exprs[id.0].kind {
                    walk.record_use(local, frame);
                }
                continue;
            }
            record_edit_visit(1);
            let kind = &program.exprs[id.0].kind;
            if let ExprKind::Call { args, .. } = kind
                && is_assoc_in_call(program, id)
            {
                bases.push(args[0]);
            }
            // The intact path operations consume the sequence internally.
            // Reusing a literal for a get-in of the result is safe, but an
            // equal vector/list elsewhere could already have escaped to JS.
            if let ExprKind::Call { callee, args } = kind
                && let Some(&path) = args.get(1)
                && let ExprKind::CoreFn(core @ (CoreFnId::AssocIn | CoreFnId::GetIn)) =
                    program.exprs[callee.0].kind
                && !facts.replaced(core)
                && matches!(
                    program.exprs[path.0].kind,
                    ExprKind::Vector(_) | ExprKind::List(_)
                )
            {
                read_only_path[path.0] = true;
            }
            if !read_only_path[id.0]
                && let Some(key) = literal_fingerprint(program, kind)
                && (!matches!(kind, ExprKind::Map(_)) || !seen_maps.insert(key))
            {
                exposed_literals.insert(key);
            }
            match &program.exprs[id.0].kind {
                ExprKind::Local(local) => {
                    walk.record_use(*local, frame);
                }
                ExprKind::Let { bindings, body } => {
                    for &(local, init) in bindings {
                        if let Some(slot) = local_inits.get_mut(local.0) {
                            *slot = Some(init);
                        }
                        if let Some(slot) = walk.local_def_frame.get_mut(local.0) {
                            *slot = frame;
                        }
                        walk.push_child(init, frame);
                    }
                    walk.push_child(*body, frame);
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
                        walk.push_child(init, frame);
                    }
                    let body_frame = next_frame;
                    next_frame = next_frame.saturating_add(1);
                    walk.push_child(*body, body_frame);
                }
                ExprKind::Fn { methods, .. } => {
                    for method in methods {
                        walk.mark_captures(&method.captures);
                        let fn_frame = next_frame;
                        next_frame = next_frame.saturating_add(1);
                        walk.push_child(method.body, fn_frame);
                    }
                }
                ExprKind::ExtendType {
                    target, methods, ..
                } => {
                    walk.push_child(*target, frame);
                    for (_, method) in methods {
                        walk.mark_captures(&method.captures);
                        let m_frame = next_frame;
                        next_frame = next_frame.saturating_add(1);
                        walk.push_child(method.body, m_frame);
                    }
                }
                ExprKind::Reify {
                    metadata,
                    captures,
                    methods,
                    ..
                } => {
                    walk.mark_captures(captures);
                    if let Some(&meta) = metadata.as_ref() {
                        walk.push_child(meta, frame);
                    }
                    for (_, method) in methods {
                        walk.mark_captures(&method.captures);
                        let m_frame = next_frame;
                        next_frame = next_frame.saturating_add(1);
                        walk.push_child(method.body, m_frame);
                    }
                }
                ExprKind::DefType {
                    layout, methods, ..
                } => {
                    for &child in layout.body.iter().chain(&layout.masks) {
                        walk.push_child(child, frame);
                    }
                    for (_, method) in methods {
                        walk.mark_captures(&method.captures);
                        let m_frame = next_frame;
                        next_frame = next_frame.saturating_add(1);
                        walk.push_child(method.body, m_frame);
                    }
                }
                ExprKind::Recur { target, args } => {
                    recur_exprs.entry(*target).or_default().push(id);
                    for &arg in args {
                        walk.push_child(arg, frame);
                    }
                }
                ExprKind::SetGlobal { target, value } => {
                    mark_target_local(program, *target, &mut local_mutated);
                    mark_target_local(program, *target, &mut local_js_mutated);
                    walk.push_child(*target, frame);
                    walk.push_child(*value, frame);
                }
                ExprKind::JsDelete { receiver, key } => {
                    mark_target_local(program, *receiver, &mut local_mutated);
                    mark_target_local(program, *receiver, &mut local_js_mutated);
                    walk.push_child(*receiver, frame);
                    walk.push_child(*key, frame);
                }
                ExprKind::Binding { bindings, body } => {
                    for &(target, value) in bindings {
                        mark_target_local(program, target, &mut local_mutated);
                        mark_target_local(program, target, &mut local_js_mutated);
                        walk.push_child(target, frame);
                        walk.push_child(value, frame);
                    }
                    walk.push_child(*body, frame);
                }
                ExprKind::JsTemplate { args, .. } => {
                    for &arg in args {
                        mark_target_local(program, arg, &mut local_mutated);
                        mark_target_local(program, arg, &mut local_js_mutated);
                        walk.push_child(arg, frame);
                    }
                }
                kind => {
                    visit_children(kind, |child| {
                        walk.push_child(child, frame);
                    });
                }
            }
        }
        let local_uses = walk.local_uses;
        let local_same_frame_use = walk.local_same_frame_use;

        // Identify simple numeric loop counters so pure arithmetic on loop
        // counters is recognized as pure.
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

        let index = Self {
            exposed_literals,
            local_uses,
            local_mutated,
            local_same_frame_use,
            local_inits,
            numeric_locals,
        };
        // Skip the rewrite walk and its binding/step allocations when all
        // chains start at unknown inputs. The provenance walk is bounded.
        let eligible = bases.into_iter().any(|base| {
            let allow_cond_base = matches!(
                program.exprs[base.0].kind,
                ExprKind::Local(local) if index.is_fresh_cond_link_let(local)
            );
            !matches!(
                static_provenance_inner(program, facts, &index, base, 4, allow_cond_base),
                StaticProvenance::Unknown
            )
        });
        eligible.then_some(index)
    }

    fn is_private_literal(&self, program: &Program, id: ExprId) -> bool {
        literal_fingerprint(program, &program.exprs[id.0].kind)
            .is_some_and(|key| !self.exposed_literals.contains(&key))
    }

    /// True iff `local` is an immutable `let` binding whose single reference
    /// (including capture tables in `Fn`/`Reify`/`ExtendType`/`DefType`) occurs
    /// in the same `Fn`/`Loop`/method frame as its definition, proving the
    /// bound value cannot be captured, observed elsewhere, or re-entered.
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

    /// True iff `local` is an immutable same-frame `let` binding with exactly
    /// two references — matching the two references of a `cond->` step
    /// `(if test (assoc-in local ...) local)` (receiver + pass-through), so
    /// `local` cannot appear in `test`, operands, other bindings, or captures.
    fn is_fresh_cond_link_let(&self, local: LocalId) -> bool {
        record_edit_use_lookup(1);
        self.local_uses.get(local.0).copied().unwrap_or(0) == 2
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
            ExprKind::BooleanHint(inner) => {
                id = inner;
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
    index: &ProgramIndex,
    path_expr: ExprId,
) -> Option<Vec<(PathKey<'a>, ExprId)>> {
    if !index.is_private_literal(program, path_expr) {
        return None;
    }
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

/// Conditional guard for a `cond->` site `(if test active pass)`.
#[derive(Clone, Copy, Debug)]
struct CondGuard {
    test_expr: ExprId,
    negated: bool,
}

/// One `assoc-in` call in a chain.
struct AssocInStep {
    call_id: ExprId,
    path_expr: ExprId,
    val_expr: ExprId,
    /// Conditional guard if this step belongs to a conditional `cond->` site.
    guard: Option<CondGuard>,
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
            guard: None,
        });
        cur = args[0];
    }
    steps.reverse();
    record_edit_copied_or_traversed(steps.len());
    Some((cur, steps))
}

#[inline]
fn is_cond_assoc_in_expr(program: &Program, id: ExprId) -> bool {
    let ExprKind::If { yes, no, .. } = program.exprs[id.0].kind else {
        return false;
    };
    (matches!(program.exprs[no.0].kind, ExprKind::Local(_)) && is_assoc_in_call(program, yes))
        || (matches!(program.exprs[yes.0].kind, ExprKind::Local(_))
            && is_assoc_in_call(program, no))
}

/// Unwind a conditional `assoc-in` site produced by `cond->`:
/// `(if test (assoc-in ... prev ...) prev)` (or swapped branches).
/// Returns `(guard, prev_local, prev_expr_id, steps)`.
fn unwind_cond_assoc_in(
    program: &Program,
    id: ExprId,
) -> Option<(CondGuard, LocalId, ExprId, Vec<AssocInStep>)> {
    let ExprKind::If { test, yes, no } = program.exprs[id.0].kind else {
        return None;
    };
    let (active_branch, pass_branch, negated) =
        if matches!(program.exprs[no.0].kind, ExprKind::Local(_)) && is_assoc_in_call(program, yes)
        {
            (yes, no, false)
        } else if matches!(program.exprs[yes.0].kind, ExprKind::Local(_))
            && is_assoc_in_call(program, no)
        {
            (no, yes, true)
        } else {
            return None;
        };
    let ExprKind::Local(pass_local) = program.exprs[pass_branch.0].kind else {
        return None;
    };
    let (site_base, mut steps) = unwind_nested_assoc_in(program, active_branch)?;
    let ExprKind::Local(src_local) = program.exprs[site_base.0].kind else {
        return None;
    };
    if src_local != pass_local {
        return None;
    }
    let guard = CondGuard {
        test_expr: test,
        negated,
    };
    for step in &mut steps {
        step.guard = Some(guard);
    }
    Some((guard, src_local, pass_branch, steps))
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
    has_repeated_leaf: bool,
    has_non_leaf_child: bool,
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
            has_repeated_leaf: false,
            has_non_leaf_child: false,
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
    /// existing leaf or ancestor in this trie (prefix of existing path,
    /// descendant of existing leaf, or repeated leaf under a mixed ancestor).
    /// Repeated leaf paths of length >= 2 targeting an all-leaf parent
    /// (`SharedLeafParent`) are allowed because all leaf writes execute in
    /// exact source order on the same leaf parent.
    fn has_conflict(&self, path: &[(PathKey<'a>, ExprId)]) -> bool {
        let mut cur = 0usize;
        for (idx, &(key, _)) in path.iter().enumerate() {
            record_edit_copied_or_traversed(1);
            if self.nodes[cur].leaf_step.is_some() {
                return true;
            }
            let is_last = idx + 1 == path.len();
            if !is_last && self.nodes[cur].has_repeated_leaf {
                return true;
            }
            match self.nodes[cur].find_child(key) {
                Some(next) => {
                    if is_last {
                        // Allow repeated leaf only at depth >= 2 under an
                        // all-leaf parent (`SharedLeafParent`).
                        if path.len() >= 2
                            && self.nodes[next].leaf_step.is_some()
                            && self.nodes[next].children_order.is_empty()
                            && !self.nodes[cur].has_non_leaf_child
                        {
                            return false;
                        }
                        return true;
                    }
                    cur = next;
                    if self.nodes[cur].leaf_step.is_some() {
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
            let is_last = idx + 1 == path.len();
            if !is_last {
                self.nodes[cur].has_non_leaf_child = true;
            }
            let next = if let Some(existing) = self.nodes[cur].find_child(key) {
                if is_last {
                    self.nodes[cur].has_repeated_leaf = true;
                }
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
            if is_last && self.nodes[cur].leaf_step.is_none() {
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

/// Static provenance of a map/nil node in the prefix trie.
#[derive(Clone)]
enum StaticProvenance<'a> {
    /// Statically proven `nil` (immutable primitive, zero backing storage).
    Nil,
    /// Statically proven fresh ordinary `PersistentArrayMap` (`<= 8` entries)
    /// with distinct safe literal scalar keys. `may_be_pooled` is `true` when
    /// `emitter.rs` (`ConstantPool` / `EmptyCollection`) can hoist or share the
    /// backing map literal.
    OrdinaryArrayMap {
        entries: Vec<(PathKey<'a>, ExprId)>,
        may_be_pooled: bool,
    },
    Unknown,
}

impl<'a> StaticProvenance<'a> {
    fn may_be_pooled(&self) -> bool {
        matches!(
            self,
            StaticProvenance::OrdinaryArrayMap {
                may_be_pooled: true,
                ..
            }
        )
    }

    fn count_new_keys(&self, children: &[(PathKey<'a>, ExprId, usize)]) -> usize {
        match self {
            StaticProvenance::Nil => children.len(),
            StaticProvenance::OrdinaryArrayMap { entries, .. } => children
                .iter()
                .filter(|&&(k, _, _)| !entries.iter().any(|&(ek, _)| ek == k))
                .count(),
            StaticProvenance::Unknown => usize::MAX,
        }
    }

    /// Eligibility for a `SharedAncestor` (which may be overwritten multiple
    /// times in unfused code if a child has `path_count >= 2`).
    fn is_safe_shared_ancestor(&self, trie: &PrefixTrie<'a>, node_idx: usize) -> bool {
        let children = &trie.nodes[node_idx].children_order;
        match self {
            StaticProvenance::Nil => {
                // Staying `<= 8` never promotes. Above 8, safe when every child
                // has `path_count == 1` (each distinct key written once in both
                // unfused and fused code, so collision-node value equality never runs).
                children.len() <= 8
                    || children
                        .iter()
                        .all(|&(_, _, child_u)| trie.nodes[child_u].path_count == 1)
            }
            StaticProvenance::OrdinaryArrayMap { entries, .. } => {
                let new_keys = self.count_new_keys(children);
                entries.len().saturating_add(new_keys) <= 8
            }
            StaticProvenance::Unknown => false,
        }
    }

    /// Eligibility for a `SharedLeafParent` (every leaf `assoc` executes in
    /// exact source order on the same leaf parent map, preserving conditional
    /// promotion and repeated-key semantics).
    fn is_safe_leaf_parent(&self, _children: &[(PathKey<'a>, ExprId, usize)]) -> bool {
        matches!(
            self,
            StaticProvenance::Nil | StaticProvenance::OrdinaryArrayMap { .. }
        )
    }

    /// Eligibility for an intermediate node of an `UnsharedSubtree` (single
    /// literal scalar child key written once).
    fn is_safe_unshared_node(&self, key: PathKey<'a>) -> bool {
        match self {
            StaticProvenance::Nil => true,
            StaticProvenance::OrdinaryArrayMap { entries, .. } => {
                let is_new = !entries.iter().any(|&(ek, _)| ek == key);
                entries.len() + usize::from(is_new) <= 8 || is_new
            }
            StaticProvenance::Unknown => false,
        }
    }
}

fn static_provenance<'a>(
    program: &'a Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    id: ExprId,
    depth: u8,
) -> StaticProvenance<'a> {
    static_provenance_inner(program, facts, index, id, depth, false)
}

fn static_provenance_inner<'a>(
    program: &'a Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    mut id: ExprId,
    depth: u8,
    mut allow_cond_base: bool,
) -> StaticProvenance<'a> {
    let mut unwrapped_with_meta = false;
    for _ in 0..8 {
        match &program.exprs[id.0].kind {
            ExprKind::Nil => {
                return if unwrapped_with_meta {
                    StaticProvenance::Unknown
                } else {
                    StaticProvenance::Nil
                };
            }
            ExprKind::Map(items) if index.is_private_literal(program, id) => {
                // Only ordinary fresh array maps (`<= 8` entries, i.e. `<= 16` items)
                // with distinct safe literal scalar keys are eligible; `LiteralMap`
                // (positional reader literals) and maps with duplicate/non-literal
                // keys return `Unknown`. `ExprKind::Map` may be constant-pooled
                // directly or after phase-2 folding (`may_be_pooled: true`).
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
                return StaticProvenance::OrdinaryArrayMap {
                    entries,
                    may_be_pooled: true,
                };
            }
            ExprKind::WithMeta { value, .. } if !facts.replaced(CoreFnId::WithMeta) => {
                unwrapped_with_meta = true;
                allow_cond_base = false;
                id = *value;
            }
            ExprKind::Call { callee, args } => match program.exprs[callee.0].kind {
                ExprKind::CoreFn(CoreFnId::WithMeta)
                    if args.len() == 2 && !facts.replaced(CoreFnId::WithMeta) =>
                {
                    unwrapped_with_meta = true;
                    allow_cond_base = false;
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
                    // `(array-map ...)` always allocates a fresh unpooled `ArrayMapCell`.
                    return StaticProvenance::OrdinaryArrayMap {
                        entries,
                        may_be_pooled: false,
                    };
                }
                _ => return StaticProvenance::Unknown,
            },
            ExprKind::Local(local) if depth > 0 => {
                let owned = if allow_cond_base {
                    index.is_fresh_cond_link_let(*local)
                } else {
                    index.is_fresh_single_use_let(*local)
                };
                if !owned {
                    return StaticProvenance::Unknown;
                }
                let Some(init) = index.local_inits.get(local.0).copied().flatten() else {
                    return StaticProvenance::Unknown;
                };
                allow_cond_base = false;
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
        StaticProvenance::OrdinaryArrayMap { entries, .. } => {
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
                CoreFnId::BitAnd | CoreFnId::BitOr | CoreFnId::BitXor => {
                    args.len() >= 2
                        && args.iter().all(|&arg| {
                            is_known_numeric_pure(program, facts, index, arg, depth - 1)
                        })
                }
                CoreFnId::BitShiftLeft
                | CoreFnId::BitShiftRight
                | CoreFnId::UnsignedBitShiftRight => {
                    args.len() == 2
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
/// cannot throw, cannot observe or mutate any storage).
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
        ExprKind::BooleanHint(inner) if depth > 0 => {
            is_pure_value_expr(program, facts, index, *inner, depth - 1)
        }
        ExprKind::Call { callee, args } if depth > 0 => match program.exprs[callee.0].kind {
            ExprKind::CoreFn(CoreFnId::ArrayMap)
                if !facts.replaced(CoreFnId::ArrayMap)
                    && args.len() % 2 == 0
                    && args.len() <= 16 =>
            {
                let mut seen = HashSet::with_capacity(args.len() / 2);
                args.as_chunks::<2>().0.iter().all(|&[key_expr, val_expr]| {
                    extract_path_key(program, key_expr).is_some_and(|k| seen.insert(k))
                        && is_pure_value_expr(program, facts, index, val_expr, depth - 1)
                })
            }
            ExprKind::CoreFn(CoreFnId::Not)
                if !facts.replaced(CoreFnId::Not) && args.len() == 1 =>
            {
                is_pure_value_expr(program, facts, index, args[0], depth - 1)
            }
            ExprKind::CoreFn(
                core @ (CoreFnId::IsZero | CoreFnId::IsPositive | CoreFnId::IsNegative),
            ) if !facts.replaced(core) && args.len() == 1 => {
                is_known_numeric_pure(program, facts, index, args[0], depth - 1)
            }
            ExprKind::CoreFn(
                core @ (CoreFnId::Less
                | CoreFnId::LessEqual
                | CoreFnId::Greater
                | CoreFnId::GreaterEqual
                | CoreFnId::NumericEqual
                | CoreFnId::Equal),
            ) if !facts.replaced(core) && args.len() >= 2 => args
                .iter()
                .all(|&arg| is_known_numeric_pure(program, facts, index, arg, depth - 1)),
            _ => is_known_numeric_pure(program, facts, index, id, depth),
        },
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
        /// Top-down `(node_idx, edge_key_expr_to_child)` pairs from `top_u`
        /// down to the parent of the leaf.
        suffix_nodes: Vec<(usize, ExprId)>,
    },
}

/// Owned, lifetime-free guardless lowering plan extracted from `PrefixTrie<'a>`.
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
    node_has_uncond: Vec<bool>,
    has_conditional: bool,
    any_may_be_pooled: bool,
    single_leaf_parent_only: bool,
    step_targets: Vec<StepTarget>,
}

/// Build an owned guardless [`GroupPlan`] from `trie` while borrowing
/// `&Program`. Returns `None` if any ancestor, leaf parent, unshared suffix
/// node, or operand cannot be statically proven safe.
#[allow(clippy::too_many_arguments)]
fn build_group_plan<'a>(
    program: &'a Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    base_expr: Option<ExprId>,
    base_is_cond_owned: bool,
    range: std::ops::Range<usize>,
    steps: &[AssocInStep],
    trie: &mut PrefixTrie<'a>,
) -> Option<GroupPlan> {
    let has_conditional = steps.iter().any(|s| s.guard.is_some());
    if has_conditional && facts.replaced(CoreFnId::Identical) {
        return None;
    }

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
    prov[0] = match base_expr {
        Some(expr) => static_provenance_inner(program, facts, index, expr, 4, base_is_cond_owned),
        None => StaticProvenance::Unknown,
    };

    let mut any_may_be_pooled = false;

    // 1. Prove every shared ancestor (root + intermediate shared maps).
    for &u in &shared_ancestors {
        if u > 0 {
            let p = trie.nodes[u].parent.unwrap();
            let key = trie.nodes[u].edge_key.unwrap();
            prov[u] = child_provenance(program, facts, index, &prov[p], key);
        }
        if !prov[u].is_safe_shared_ancestor(trie, u) {
            return None;
        }
        // Conditional edits on >= 2 newly inserted keys under the same shared
        // ancestor can change key insertion order depending on which branch
        // runs first. Require at most 1 newly inserted child key per shared
        // ancestor when any step is conditional.
        if has_conditional
            && trie.nodes[u].children_order.len() >= 2
            && prov[u].count_new_keys(&trie.nodes[u].children_order) >= 2
        {
            return None;
        }
        any_may_be_pooled |= prov[u].may_be_pooled();
    }

    // 2. Prove every shared leaf parent cannot dispatch custom `-assoc` /
    //    custom key hooks or invalidate any ancestor.
    for &lp in &shared_leaf_parents {
        let p = trie.nodes[lp].parent.unwrap();
        let key = trie.nodes[lp].edge_key.unwrap();
        prov[lp] = child_provenance(program, facts, index, &prov[p], key);
        if !prov[lp].is_safe_leaf_parent(&trie.nodes[lp].children_order) {
            return None;
        }
        any_may_be_pooled |= prov[lp].may_be_pooled();
    }

    // 3. Collect step targets and prove every unshared-suffix intermediate node
    //    cannot dispatch custom `-lookup`/`-assoc` or invalidate ancestors.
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
                let mut suffix_rev = vec![(parent_u, trie.nodes[leaf_u].edge_key_expr.unwrap())];
                let mut cur = parent_u;
                loop {
                    let p = trie.nodes[cur].parent.unwrap();
                    if trie.nodes[p].role == NodeRole::SharedAncestor {
                        suffix_rev.reverse();
                        for &(node_u, _) in &suffix_rev {
                            let np = trie.nodes[node_u].parent.unwrap();
                            let nk = trie.nodes[node_u].edge_key.unwrap();
                            prov[node_u] = child_provenance(program, facts, index, &prov[np], nk);
                            let child_key = trie.nodes[node_u].children_order[0].0;
                            if !prov[node_u].is_safe_unshared_node(child_key) {
                                return None;
                            }
                            any_may_be_pooled |= prov[node_u].may_be_pooled();
                        }
                        step_targets.push(StepTarget::Unshared {
                            parent_sa: p,
                            top_u: cur,
                            top_key_expr: trie.nodes[cur].edge_key_expr.unwrap(),
                            suffix_nodes: suffix_rev,
                        });
                        break;
                    }
                    suffix_rev.push((p, trie.nodes[cur].edge_key_expr.unwrap()));
                    cur = p;
                }
            }
            NodeRole::Leaf(_) => unreachable!("leaf cannot be parent"),
        }
    }

    // A previous invocation can return a pooled base or child unchanged on
    // the skipped path. It may now have observable getters, even at a unique
    // literal site. Never hoist reads above a condition on such storage.
    if has_conditional && any_may_be_pooled {
        return None;
    }

    // 4. Prove operands and conditional tests cannot alias or mutate any
    //    possibly-pooled literal. Guaranteed unpooled sources (`nil`,
    //    `(array-map ...)`) safely preserve effectful and throwing tests and
    //    operands in exact source order.
    if any_may_be_pooled
        && !steps.iter().all(|s| {
            is_pure_value_expr(program, facts, index, s.val_expr, 4)
                && s.guard
                    .is_none_or(|g| is_pure_value_expr(program, facts, index, g.test_expr, 4))
        })
    {
        return None;
    }

    // 5. Propagate whether each node is guaranteed to receive at least one
    //    unconditional edit (allowing identity checks to be omitted there).
    let mut node_has_uncond = vec![false; node_count];
    for (step_idx, &leaf_u) in trie.step_leaves.iter().enumerate() {
        if steps[step_idx].guard.is_none() {
            let mut cur = Some(leaf_u);
            while let Some(u) = cur {
                if node_has_uncond[u] {
                    break;
                }
                node_has_uncond[u] = true;
                cur = trie.nodes[u].parent;
            }
        }
    }

    let single_leaf_parent_only = shared_leaf_parents.len() == 1
        && trie.step_leaves.iter().all(|&leaf_u| {
            let p = trie.nodes[leaf_u].parent.unwrap();
            trie.nodes[p].role == NodeRole::SharedLeafParent
        });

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
        node_has_uncond,
        has_conditional,
        any_may_be_pooled,
        single_leaf_parent_only,
        step_targets,
    })
}

struct Builder<'a> {
    program: &'a mut Program,
    index: &'a ProgramIndex,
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

    fn call_identical(&mut self, a: ExprId, b: ExprId) -> ExprId {
        let callee = self.push_val(ExprKind::CoreFn(CoreFnId::Identical));
        self.push_val(ExprKind::Call {
            callee,
            args: vec![a, b],
        })
    }

    fn make_if(&mut self, test: ExprId, active: ExprId, inactive: ExprId, negated: bool) -> ExprId {
        let (yes, no) = if negated {
            (inactive, active)
        } else {
            (active, inactive)
        };
        self.push_val(ExprKind::If { test, yes, no })
    }

    /// Lower a statically proven safe unshared suffix `[(node_0, k_0), ...]`
    /// onto `target` with already-evaluated `val`, skipping `get` on proven-nil
    /// nodes and preserving exact `assocInSeq` behavior without `seq`/`first`/`next`.
    fn lower_unshared_suffix(
        &mut self,
        plan: &GroupPlan,
        target: ExprId,
        suffix_nodes: &[(usize, ExprId)],
        val: ExprId,
    ) -> ExprId {
        debug_assert!(!suffix_nodes.is_empty());
        let (cur_node, key_expr) = suffix_nodes[0];
        if suffix_nodes.len() == 1 {
            return self.call_assoc(target, key_expr, val);
        }
        let next_node = suffix_nodes[1].0;
        if plan.prov_is_nil[cur_node] {
            let nil_child = self.push_val(ExprKind::Nil);
            let inner = self.lower_unshared_suffix(plan, nil_child, &suffix_nodes[1..], val);
            let nil_target = self.push_val(ExprKind::Nil);
            return self.call_assoc(nil_target, key_expr, inner);
        }
        let u = self.push_local("ai_u");
        let child = if plan.prov_is_nil[next_node] {
            self.push_val(ExprKind::Nil)
        } else {
            let u_get = self.local_ref(u);
            self.call_get(u_get, key_expr)
        };
        let inner = self.lower_unshared_suffix(plan, child, &suffix_nodes[1..], val);
        let u_assoc = self.local_ref(u);
        let assoc_call = self.call_assoc(u_assoc, key_expr, inner);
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
#[allow(clippy::too_many_arguments)]
fn build_bottom_up_rebuild(
    b: &mut Builder<'_>,
    outer_bindings: &mut Vec<(LocalId, ExprId)>,
    plan: &GroupPlan,
    node_handles: &[Option<ValHandle>],
    leaf_parent_orig: &[Option<ValHandle>],
    leaf_parent_cur: &[Option<ValHandle>],
    child_orig: &[Option<ValHandle>],
    child_results: &[Option<ValHandle>],
    direct_cond: &[Option<(LocalId, bool)>],
) -> ExprId {
    if !plan.has_conditional {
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
        return rebuilt[0].expect("rebuilt root");
    }

    let mut rebuilt_handles: Vec<Option<ValHandle>> = vec![None; plan.node_count];
    for &u in plan.shared_ancestors.iter().rev() {
        let mut acc_handle = node_handles[u].expect("shared ancestor handle");
        let mut acc_expr: Option<ExprId> = None;
        for &(key_expr, child_u) in &plan.children_order[u] {
            if plan.node_has_uncond[child_u] {
                let cur_acc = acc_expr.take().unwrap_or_else(|| acc_handle.to_expr(b));
                let child_val = match plan.node_roles[child_u] {
                    NodeRole::SharedAncestor => {
                        rebuilt_handles[child_u].expect("rebuilt child").to_expr(b)
                    }
                    NodeRole::SharedLeafParent => leaf_parent_cur[child_u]
                        .expect("leaf parent final value")
                        .to_expr(b),
                    NodeRole::Leaf(_) | NodeRole::UnsharedSubtree => child_results[child_u]
                        .expect("leaf/unshared child result")
                        .to_expr(b),
                };
                acc_expr = Some(b.call_assoc(cur_acc, key_expr, child_val));
            } else {
                // Materialize `acc` to a handle so it is not evaluated twice
                // across the conditional `if` branches.
                if let Some(expr) = acc_expr.take() {
                    let loc = b.push_local("ai_acc");
                    outer_bindings.push((loc, expr));
                    acc_handle = ValHandle::Local(loc);
                }
                match plan.node_roles[child_u] {
                    NodeRole::Leaf(_) => {
                        let (cond_loc, negated) =
                            direct_cond[child_u].expect("conditional direct leaf guard");
                        let child_val = child_results[child_u]
                            .expect("direct leaf value")
                            .to_expr(b);
                        let acc_active = acc_handle.to_expr(b);
                        let assoc_call = b.call_assoc(acc_active, key_expr, child_val);
                        let acc_inactive = acc_handle.to_expr(b);
                        let test = b.local_ref(cond_loc);
                        acc_expr = Some(b.make_if(test, assoc_call, acc_inactive, negated));
                    }
                    NodeRole::SharedAncestor
                    | NodeRole::SharedLeafParent
                    | NodeRole::UnsharedSubtree => {
                        let (c_orig, c_cur) = match plan.node_roles[child_u] {
                            NodeRole::SharedAncestor => (
                                node_handles[child_u].expect("orig ancestor"),
                                rebuilt_handles[child_u].expect("rebuilt ancestor"),
                            ),
                            NodeRole::SharedLeafParent => (
                                leaf_parent_orig[child_u].expect("orig leaf parent"),
                                leaf_parent_cur[child_u].expect("cur leaf parent"),
                            ),
                            NodeRole::UnsharedSubtree => (
                                child_orig[child_u].expect("orig unshared"),
                                child_results[child_u].expect("cur unshared"),
                            ),
                            NodeRole::Leaf(_) => unreachable!(),
                        };
                        let cmp_cur = c_cur.to_expr(b);
                        let cmp_orig = c_orig.to_expr(b);
                        let same = b.call_identical(cmp_cur, cmp_orig);
                        let acc_same = acc_handle.to_expr(b);
                        let acc_edit = acc_handle.to_expr(b);
                        let val_edit = c_cur.to_expr(b);
                        let assoc_call = b.call_assoc(acc_edit, key_expr, val_edit);
                        acc_expr = Some(b.push_val(ExprKind::If {
                            test: same,
                            yes: acc_same,
                            no: assoc_call,
                        }));
                    }
                }
            }
        }
        if u == 0 {
            return acc_expr.unwrap_or_else(|| acc_handle.to_expr(b));
        }
        if let Some(expr) = acc_expr {
            let loc = b.push_local("ai_reb");
            outer_bindings.push((loc, expr));
            rebuilt_handles[u] = Some(ValHandle::Local(loc));
        } else {
            rebuilt_handles[u] = Some(acc_handle);
        }
    }
    unreachable!("shared_ancestors always contains root 0")
}

/// Lower one statically proven guardless [`GroupPlan`] onto `base_expr`,
/// appending any helper bindings directly into `outer_bindings`.
fn lower_plan_into(
    b: &mut Builder<'_>,
    outer_bindings: &mut Vec<(LocalId, ExprId)>,
    base_expr: ExprId,
    steps: &[AssocInStep],
    plan: &GroupPlan,
) -> ExprId {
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

    if plan.single_leaf_parent_only {
        let lp = plan.shared_leaf_parents[0];
        let mut acc = if plan.prov_is_nil[lp] {
            b.push_val(ExprKind::Nil)
        } else {
            let p = plan.node_parents[lp].unwrap();
            let parent_expr = node_handles[p].unwrap().to_expr(b);
            b.call_get(parent_expr, plan.node_edge_key_exprs[lp].unwrap())
        };
        for (i, step) in steps.iter().enumerate() {
            let StepTarget::SharedLeafParent { leaf_key_expr, .. } = plan.step_targets[i] else {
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

        let mut child_orig: Vec<Option<ValHandle>> = vec![None; plan.node_count];
        let mut child_results: Vec<Option<ValHandle>> = vec![None; plan.node_count];
        let mut direct_cond: Vec<Option<(LocalId, bool)>> = vec![None; plan.node_count];
        for (i, step) in steps.iter().enumerate() {
            emit_general_step(
                b,
                outer_bindings,
                plan,
                &node_handles,
                &mut leaf_parent_cur,
                &mut child_orig,
                &mut child_results,
                &mut direct_cond,
                i,
                step,
                None,
            );
        }

        let empty_orig: Vec<Option<ValHandle>> = Vec::new();
        let empty_cond: Vec<Option<(LocalId, bool)>> = Vec::new();
        build_bottom_up_rebuild(
            b,
            outer_bindings,
            plan,
            &node_handles,
            &empty_orig,
            &leaf_parent_cur,
            &child_orig,
            &child_results,
            &empty_cond,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_general_step(
    b: &mut Builder<'_>,
    outer_bindings: &mut Vec<(LocalId, ExprId)>,
    plan: &GroupPlan,
    node_handles: &[Option<ValHandle>],
    leaf_parent_cur: &mut [Option<ValHandle>],
    child_orig: &mut [Option<ValHandle>],
    child_results: &mut [Option<ValHandle>],
    direct_cond: &mut [Option<(LocalId, bool)>],
    plan_step_idx: usize,
    step: &AssocInStep,
    site_cond_override: Option<(LocalId, bool)>,
) {
    let eff_guard = match site_cond_override {
        Some((cond_loc, negated)) => Some((b.local_ref(cond_loc), negated, Some(cond_loc))),
        None => step.guard.map(|g| (g.test_expr, g.negated, None)),
    };
    match &plan.step_targets[plan_step_idx] {
        StepTarget::SharedLeafParent { lp, leaf_key_expr } => {
            let cur_handle = leaf_parent_cur[*lp].unwrap();
            let cur_expr = cur_handle.to_expr(b);
            let assoc_call = b.call_assoc(cur_expr, *leaf_key_expr, step.val_expr);
            let next_expr = if let Some((test, negated, _)) = eff_guard {
                let inactive = cur_handle.to_expr(b);
                b.make_if(test, assoc_call, inactive, negated)
            } else {
                assoc_call
            };
            let loc = b.push_local("ai_lp");
            outer_bindings.push((loc, next_expr));
            leaf_parent_cur[*lp] = Some(ValHandle::Local(loc));
        }
        StepTarget::DirectLeaf { leaf_u } => {
            if let Some((test, negated, existing_loc)) = eff_guard {
                let cond_loc = match existing_loc {
                    Some(l) => l,
                    None => {
                        let l = b.push_local("ai_c");
                        outer_bindings.push((l, test));
                        l
                    }
                };
                let cond_ref = b.local_ref(cond_loc);
                let nil_expr = b.push_val(ExprKind::Nil);
                let guarded_val = b.make_if(cond_ref, step.val_expr, nil_expr, negated);
                let v_loc = b.push_local("ai_v");
                outer_bindings.push((v_loc, guarded_val));
                child_results[*leaf_u] = Some(ValHandle::Local(v_loc));
                direct_cond[*leaf_u] = Some((cond_loc, negated));
            } else {
                let h = if is_trivial_operand(b.program, b.index, step.val_expr) {
                    ValHandle::Trivial(step.val_expr)
                } else {
                    let v_loc = b.push_local("ai_v");
                    outer_bindings.push((v_loc, step.val_expr));
                    ValHandle::Local(v_loc)
                };
                child_results[*leaf_u] = Some(h);
            }
        }
        StepTarget::Unshared {
            parent_sa,
            top_u,
            top_key_expr,
            suffix_nodes,
        } => {
            if let Some((test, negated, _)) = eff_guard {
                let orig_handle = if plan.prov_is_nil[*top_u] {
                    ValHandle::Nil
                } else {
                    let parent_expr = node_handles[*parent_sa].unwrap().to_expr(b);
                    let get_call = b.call_get(parent_expr, *top_key_expr);
                    let o_loc = b.push_local("ai_uo");
                    outer_bindings.push((o_loc, get_call));
                    ValHandle::Local(o_loc)
                };
                child_orig[*top_u] = Some(orig_handle);
                // Evaluate `step.val_expr` strictly inside the active branch.
                let active_body = if is_trivial_operand(b.program, b.index, step.val_expr) {
                    let v_expr = b.clone_simple(step.val_expr);
                    let top_val = orig_handle.to_expr(b);
                    b.lower_unshared_suffix(plan, top_val, suffix_nodes, v_expr)
                } else {
                    let v_loc = b.push_local("ai_v");
                    let v_expr = b.local_ref(v_loc);
                    let top_val = orig_handle.to_expr(b);
                    let res = b.lower_unshared_suffix(plan, top_val, suffix_nodes, v_expr);
                    b.push_val(ExprKind::Let {
                        bindings: vec![(v_loc, step.val_expr)],
                        body: res,
                    })
                };
                let inactive = orig_handle.to_expr(b);
                let guarded = b.make_if(test, active_body, inactive, negated);
                let r_loc = b.push_local("ai_sub");
                outer_bindings.push((r_loc, guarded));
                child_results[*top_u] = Some(ValHandle::Local(r_loc));
            } else {
                let v_expr = if is_trivial_operand(b.program, b.index, step.val_expr) {
                    b.clone_simple(step.val_expr)
                } else {
                    let v_loc = b.push_local("ai_v");
                    outer_bindings.push((v_loc, step.val_expr));
                    b.local_ref(v_loc)
                };
                let top_val = if plan.prov_is_nil[*top_u] {
                    b.push_val(ExprKind::Nil)
                } else {
                    let parent_expr = node_handles[*parent_sa].unwrap().to_expr(b);
                    b.call_get(parent_expr, *top_key_expr)
                };
                let res = b.lower_unshared_suffix(plan, top_val, suffix_nodes, v_expr);
                let r_loc = b.push_local("ai_sub");
                outer_bindings.push((r_loc, res));
                child_results[*top_u] = Some(ValHandle::Local(r_loc));
            }
        }
    }
}

/// Lower one statically proven guardless [`GroupPlan`] onto `base_expr`.
fn lower_plan(
    b: &mut Builder<'_>,
    base_expr: ExprId,
    steps: &[AssocInStep],
    plan: &GroupPlan,
) -> ExprId {
    let mut outer_bindings: Vec<(LocalId, ExprId)> = Vec::new();
    let body = lower_plan_into(b, &mut outer_bindings, base_expr, steps, plan);
    if outer_bindings.is_empty() {
        body
    } else {
        b.push_val(ExprKind::Let {
            bindings: outer_bindings,
            body,
        })
    }
}

/// Progressive lowering state for a guardless [`GroupPlan`] split across
/// intervening `let` bindings or conditional `cond->` sites so original
/// evaluation order and skipped-branch identity are preserved.
struct ActiveGroupState {
    node_handles: Vec<Option<ValHandle>>,
    leaf_parent_orig: Vec<Option<ValHandle>>,
    leaf_parent_cur: Vec<Option<ValHandle>>,
    child_orig: Vec<Option<ValHandle>>,
    child_results: Vec<Option<ValHandle>>,
    direct_cond: Vec<Option<(LocalId, bool)>>,
}

impl ActiveGroupState {
    fn init(
        b: &mut Builder<'_>,
        outer_bindings: &mut Vec<(LocalId, ExprId)>,
        base_expr: ExprId,
        plan: &GroupPlan,
    ) -> Self {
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

        let mut leaf_parent_orig: Vec<Option<ValHandle>> = vec![None; plan.node_count];
        let mut leaf_parent_cur: Vec<Option<ValHandle>> = vec![None; plan.node_count];
        if !plan.single_leaf_parent_only || plan.has_conditional {
            for &lp in &plan.shared_leaf_parents {
                let handle = if plan.prov_is_nil[lp] {
                    ValHandle::Nil
                } else {
                    let p = plan.node_parents[lp].unwrap();
                    let parent_expr = node_handles[p].unwrap().to_expr(b);
                    let get_call = b.call_get(parent_expr, plan.node_edge_key_exprs[lp].unwrap());
                    let loc = b.push_local("ai_lp");
                    outer_bindings.push((loc, get_call));
                    ValHandle::Local(loc)
                };
                leaf_parent_orig[lp] = Some(handle);
                leaf_parent_cur[lp] = Some(handle);
            }
        }

        Self {
            node_handles,
            leaf_parent_orig,
            leaf_parent_cur,
            child_orig: vec![None; plan.node_count],
            child_results: vec![None; plan.node_count],
            direct_cond: vec![None; plan.node_count],
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_site(
        &mut self,
        b: &mut Builder<'_>,
        outer_bindings: &mut Vec<(LocalId, ExprId)>,
        plan: &GroupPlan,
        steps: &[AssocInStep],
        site_plan_range: std::ops::Range<usize>,
        site_guard: Option<CondGuard>,
        is_first_site: bool,
        is_final_site: bool,
    ) -> Option<ExprId> {
        if plan.single_leaf_parent_only {
            let lp = plan.shared_leaf_parents[0];
            if plan.has_conditional {
                let cur_handle = self.leaf_parent_cur[lp].unwrap();
                let mut acc = cur_handle.to_expr(b);
                for step_idx in site_plan_range {
                    let plan_step_idx = step_idx - plan.range.start;
                    let StepTarget::SharedLeafParent { leaf_key_expr, .. } =
                        plan.step_targets[plan_step_idx]
                    else {
                        unreachable!();
                    };
                    acc = b.call_assoc(acc, leaf_key_expr, steps[step_idx].val_expr);
                }
                let next_expr = if let Some(guard) = site_guard {
                    let inactive = cur_handle.to_expr(b);
                    b.make_if(guard.test_expr, acc, inactive, guard.negated)
                } else {
                    acc
                };
                if is_final_site {
                    if plan.node_has_uncond[0] {
                        let mut cur_child = next_expr;
                        for &u in plan.shared_ancestors.iter().rev() {
                            let (key_expr, _) = plan.children_order[u][0];
                            let anc = self.node_handles[u].unwrap().to_expr(b);
                            cur_child = b.call_assoc(anc, key_expr, cur_child);
                        }
                        Some(cur_child)
                    } else {
                        let final_lp = b.push_local("ai_lp");
                        outer_bindings.push((final_lp, next_expr));
                        let mut cur_child = b.local_ref(final_lp);
                        for &u in plan.shared_ancestors.iter().rev() {
                            let (key_expr, _) = plan.children_order[u][0];
                            let anc = self.node_handles[u].unwrap().to_expr(b);
                            cur_child = b.call_assoc(anc, key_expr, cur_child);
                        }
                        let cmp_cur = b.local_ref(final_lp);
                        let cmp_orig = self.leaf_parent_orig[lp].unwrap().to_expr(b);
                        let same = b.call_identical(cmp_cur, cmp_orig);
                        let orig_root = self.node_handles[0].unwrap().to_expr(b);
                        Some(b.push_val(ExprKind::If {
                            test: same,
                            yes: orig_root,
                            no: cur_child,
                        }))
                    }
                } else {
                    let loc = b.push_local("ai_lp");
                    outer_bindings.push((loc, next_expr));
                    self.leaf_parent_cur[lp] = Some(ValHandle::Local(loc));
                    None
                }
            } else {
                let mut acc = if is_first_site {
                    if plan.prov_is_nil[lp] {
                        b.push_val(ExprKind::Nil)
                    } else {
                        let p = plan.node_parents[lp].unwrap();
                        let parent_expr = self.node_handles[p].unwrap().to_expr(b);
                        b.call_get(parent_expr, plan.node_edge_key_exprs[lp].unwrap())
                    }
                } else {
                    self.leaf_parent_cur[lp].unwrap().to_expr(b)
                };
                for step_idx in site_plan_range {
                    let plan_step_idx = step_idx - plan.range.start;
                    let StepTarget::SharedLeafParent { leaf_key_expr, .. } =
                        plan.step_targets[plan_step_idx]
                    else {
                        unreachable!();
                    };
                    acc = b.call_assoc(acc, leaf_key_expr, steps[step_idx].val_expr);
                }
                if is_final_site {
                    let mut cur_child = acc;
                    for &u in plan.shared_ancestors.iter().rev() {
                        let (key_expr, _) = plan.children_order[u][0];
                        let anc = self.node_handles[u].unwrap().to_expr(b);
                        cur_child = b.call_assoc(anc, key_expr, cur_child);
                    }
                    Some(cur_child)
                } else {
                    let loc = b.push_local("ai_lp");
                    outer_bindings.push((loc, acc));
                    self.leaf_parent_cur[lp] = Some(ValHandle::Local(loc));
                    None
                }
            }
        } else {
            // If a single conditional site contains multiple steps, evaluate
            // its test once into a shared local so test count is preserved.
            let site_cond_override = if let Some(guard) = site_guard
                && site_plan_range.len() > 1
            {
                let c_loc = b.push_local("ai_c");
                outer_bindings.push((c_loc, guard.test_expr));
                Some((c_loc, guard.negated))
            } else {
                None
            };
            for step_idx in site_plan_range {
                let plan_step_idx = step_idx - plan.range.start;
                emit_general_step(
                    b,
                    outer_bindings,
                    plan,
                    &self.node_handles,
                    &mut self.leaf_parent_cur,
                    &mut self.child_orig,
                    &mut self.child_results,
                    &mut self.direct_cond,
                    plan_step_idx,
                    &steps[step_idx],
                    site_cond_override,
                );
            }
            if is_final_site {
                Some(build_bottom_up_rebuild(
                    b,
                    outer_bindings,
                    plan,
                    &self.node_handles,
                    &self.leaf_parent_orig,
                    &self.leaf_parent_cur,
                    &self.child_orig,
                    &self.child_results,
                    &self.direct_cond,
                ))
            } else {
                None
            }
        }
    }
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
    base_is_cond_owned: bool,
    steps: &[AssocInStep],
) -> (Vec<PlannedSegment>, usize) {
    // Fast exit: guardless rewriting requires a statically proven base.
    if matches!(
        static_provenance_inner(program, facts, index, base_expr, 4, base_is_cond_owned),
        StaticProvenance::Unknown
    ) {
        return (Vec::new(), 0);
    }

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
                base_is_cond_owned && group_range.start == 0,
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
                    base_is_cond_owned && group_range.start == 0,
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

    for (i, step) in steps.iter().enumerate() {
        let Some(path) = extract_literal_path(program, index, step.path_expr) else {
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

        if trie.has_conflict(&path) {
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
/// lookups and copies safely. Returns `Some((new_root_expr, groups))`.
fn rewrite_chain(
    program: &mut Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    base_expr: ExprId,
    steps: &[AssocInStep],
    anchor_expr: ExprId,
) -> Option<(ExprId, usize)> {
    if steps.len() < 2 {
        return None;
    }
    let (segments, planned_groups) = plan_chain(program, facts, index, base_expr, false, steps);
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
            if let Some((new_expr, groups)) =
                rewrite_chain(self.program, self.facts, self.index, base_expr, &steps, id)
            {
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
        // Fast path: if no binding or body is an `assoc-in` or conditional
        // `assoc-in` expression, visit children without cloning the binding vector.
        let has_assoc_in_site = match &self.program.exprs[id.0].kind {
            ExprKind::Let { bindings, body } => {
                bindings.iter().any(|&(_, init)| {
                    is_assoc_in_call(self.program, init)
                        || is_cond_assoc_in_expr(self.program, init)
                }) || is_cond_assoc_in_expr(self.program, *body)
            }
            _ => unreachable!(),
        };
        if !has_assoc_in_site {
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
        let binding_count = bindings.len();
        record_edit_copied_or_traversed(binding_count);

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum SitePos {
            Binding(usize),
            Body,
        }
        impl SitePos {
            #[inline]
            fn index(self, binding_count: usize) -> usize {
                match self {
                    SitePos::Binding(idx) => idx,
                    SitePos::Body => binding_count,
                }
            }
        }

        struct ChainSite {
            pos: SitePos,
            bound_local: Option<LocalId>,
            step_range: std::ops::Range<usize>,
            orig_expr: ExprId,
            guard: Option<CondGuard>,
            incoming_aliases: Vec<usize>,
        }

        struct LetChain {
            base_expr: ExprId,
            base_is_cond_owned: bool,
            steps: Vec<AssocInStep>,
            sites: Vec<ChainSite>,
            pending_aliases: Vec<usize>,
        }

        // Phase 1: Single linear pass over `bindings` + `body` using indexed
        // `LocalId` identities to link multiple chains across single-use
        // immutable bindings, conditional `cond->` bindings (`uses == 2`),
        // single-use aliases, and arbitrary intervening bindings without
        // scanning remaining expressions.
        let mut chains: Vec<LetChain> = Vec::new();
        // Maps tail `LocalId` -> `(chain_id, expected_uses)` where `expected_uses`
        // is `1` for unconditional/alias consumption and `2` for conditional `if`
        // consumption `(if test (edit tail ...) tail)`.
        let mut tail_to_chain: HashMap<LocalId, (usize, u32)> = HashMap::new();
        let mut non_chain_inits: Vec<ExprId> = Vec::new();

        let register_tail = |index: &ProgramIndex,
                             tail_to_chain: &mut HashMap<LocalId, (usize, u32)>,
                             local: LocalId,
                             cid: usize| {
            if index.is_fresh_single_use_let(local) {
                tail_to_chain.insert(local, (cid, 1));
            } else if index.is_fresh_cond_link_let(local) {
                tail_to_chain.insert(local, (cid, 2));
            }
        };

        for (idx, &(local, init)) in bindings.iter().enumerate() {
            if let Some((site_base, site_steps)) = unwind_nested_assoc_in(self.program, init) {
                for step in &site_steps {
                    if step.call_id.0 < self.orig_expr_len {
                        self.visited[step.call_id.0] = true;
                    }
                }
                let linked_chain =
                    if let ExprKind::Local(src_local) = self.program.exprs[site_base.0].kind {
                        record_edit_use_lookup(1);
                        if tail_to_chain.get(&src_local).is_some_and(|&(_, u)| u == 1) {
                            tail_to_chain.remove(&src_local).map(|(cid, _)| cid)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                let chain_id = if let Some(cid) = linked_chain {
                    let chain = &mut chains[cid];
                    let start = chain.steps.len();
                    chain.steps.extend(site_steps);
                    let end = chain.steps.len();
                    let incoming_aliases = std::mem::take(&mut chain.pending_aliases);
                    chain.sites.push(ChainSite {
                        pos: SitePos::Binding(idx),
                        bound_local: Some(local),
                        step_range: start..end,
                        orig_expr: init,
                        guard: None,
                        incoming_aliases,
                    });
                    cid
                } else {
                    let len = site_steps.len();
                    let cid = chains.len();
                    chains.push(LetChain {
                        base_expr: site_base,
                        base_is_cond_owned: false,
                        steps: site_steps,
                        sites: vec![ChainSite {
                            pos: SitePos::Binding(idx),
                            bound_local: Some(local),
                            step_range: 0..len,
                            orig_expr: init,
                            guard: None,
                            incoming_aliases: Vec::new(),
                        }],
                        pending_aliases: Vec::new(),
                    });
                    cid
                };
                register_tail(self.index, &mut tail_to_chain, local, chain_id);
            } else if let Some((guard, src_local, pass_expr, site_steps)) =
                unwind_cond_assoc_in(self.program, init)
                && self.index.is_fresh_cond_link_let(src_local)
            {
                if init.0 < self.orig_expr_len {
                    self.visited[init.0] = true;
                }
                for step in &site_steps {
                    if step.call_id.0 < self.orig_expr_len {
                        self.visited[step.call_id.0] = true;
                    }
                }
                record_edit_use_lookup(1);
                let linked_chain = if tail_to_chain.get(&src_local).is_some_and(|&(_, u)| u == 2) {
                    tail_to_chain.remove(&src_local).map(|(cid, _)| cid)
                } else {
                    None
                };
                let chain_id = if let Some(cid) = linked_chain {
                    let chain = &mut chains[cid];
                    let start = chain.steps.len();
                    chain.steps.extend(site_steps);
                    let end = chain.steps.len();
                    let incoming_aliases = std::mem::take(&mut chain.pending_aliases);
                    chain.sites.push(ChainSite {
                        pos: SitePos::Binding(idx),
                        bound_local: Some(local),
                        step_range: start..end,
                        orig_expr: init,
                        guard: Some(guard),
                        incoming_aliases,
                    });
                    cid
                } else {
                    let len = site_steps.len();
                    let cid = chains.len();
                    chains.push(LetChain {
                        base_expr: pass_expr,
                        base_is_cond_owned: true,
                        steps: site_steps,
                        sites: vec![ChainSite {
                            pos: SitePos::Binding(idx),
                            bound_local: Some(local),
                            step_range: 0..len,
                            orig_expr: init,
                            guard: Some(guard),
                            incoming_aliases: Vec::new(),
                        }],
                        pending_aliases: Vec::new(),
                    });
                    cid
                };
                register_tail(self.index, &mut tail_to_chain, local, chain_id);
            } else if let ExprKind::Local(src_local) = self.program.exprs[init.0].kind
                && !tail_to_chain.is_empty()
                && tail_to_chain.get(&src_local).is_some_and(|&(_, u)| u == 1)
                && let Some((cid, _)) = {
                    record_edit_use_lookup(1);
                    tail_to_chain.remove(&src_local)
                }
            {
                if self.index.is_fresh_single_use_let(local) {
                    chains[cid].pending_aliases.push(idx);
                    tail_to_chain.insert(local, (cid, 1));
                } else if self.index.is_fresh_cond_link_let(local) {
                    chains[cid].pending_aliases.push(idx);
                    tail_to_chain.insert(local, (cid, 2));
                }
                non_chain_inits.push(init);
            } else {
                non_chain_inits.push(init);
            }
        }

        let mut body_in_chain = false;
        if !tail_to_chain.is_empty()
            && let Some((body_base, body_steps)) = unwind_nested_assoc_in(self.program, body)
            && let ExprKind::Local(src_local) = self.program.exprs[body_base.0].kind
            && tail_to_chain.get(&src_local).is_some_and(|&(_, u)| u == 1)
            && let Some((cid, _)) = {
                record_edit_use_lookup(1);
                tail_to_chain.remove(&src_local)
            }
        {
            for step in &body_steps {
                if step.call_id.0 < self.orig_expr_len {
                    self.visited[step.call_id.0] = true;
                }
            }
            let chain = &mut chains[cid];
            let start = chain.steps.len();
            chain.steps.extend(body_steps);
            let end = chain.steps.len();
            let incoming_aliases = std::mem::take(&mut chain.pending_aliases);
            chain.sites.push(ChainSite {
                pos: SitePos::Body,
                bound_local: None,
                step_range: start..end,
                orig_expr: body,
                guard: None,
                incoming_aliases,
            });
            body_in_chain = true;
        } else if let Some((guard, src_local, pass_expr, body_steps)) =
            unwind_cond_assoc_in(self.program, body)
            && self.index.is_fresh_cond_link_let(src_local)
        {
            if body.0 < self.orig_expr_len {
                self.visited[body.0] = true;
            }
            for step in &body_steps {
                if step.call_id.0 < self.orig_expr_len {
                    self.visited[step.call_id.0] = true;
                }
            }
            record_edit_use_lookup(1);
            let linked_chain = if tail_to_chain.get(&src_local).is_some_and(|&(_, u)| u == 2) {
                tail_to_chain.remove(&src_local).map(|(cid, _)| cid)
            } else {
                None
            };
            if let Some(cid) = linked_chain {
                let chain = &mut chains[cid];
                let start = chain.steps.len();
                chain.steps.extend(body_steps);
                let end = chain.steps.len();
                let incoming_aliases = std::mem::take(&mut chain.pending_aliases);
                chain.sites.push(ChainSite {
                    pos: SitePos::Body,
                    bound_local: None,
                    step_range: start..end,
                    orig_expr: body,
                    guard: Some(guard),
                    incoming_aliases,
                });
            } else {
                let len = body_steps.len();
                chains.push(LetChain {
                    base_expr: pass_expr,
                    base_is_cond_owned: true,
                    steps: body_steps,
                    sites: vec![ChainSite {
                        pos: SitePos::Body,
                        bound_local: None,
                        step_range: 0..len,
                        orig_expr: body,
                        guard: Some(guard),
                        incoming_aliases: Vec::new(),
                    }],
                    pending_aliases: Vec::new(),
                });
            }
            body_in_chain = true;
        }

        // Visit all sub-expressions in source/chain structure so inner rewrites
        // complete before outer planning and lowering.
        for init in non_chain_inits {
            self.visit(init);
        }
        for chain in &chains {
            self.visit(chain.base_expr);
            for site in &chain.sites {
                if let Some(guard) = site.guard {
                    self.visit(guard.test_expr);
                }
            }
            for step in &chain.steps {
                self.visit(step.path_expr);
                self.visit(step.val_expr);
            }
        }
        if !body_in_chain {
            self.visit(body);
        }

        // Phase 2: Plan each candidate chain with >= 2 steps.
        struct PlannedLetGroup {
            chain_id: usize,
            plan: Box<GroupPlan>,
            s_start: usize,
            s_end: usize,
            first_pos: usize,
            last_pos: usize,
            is_contiguous: bool,
            accepted: bool,
        }

        let mut planned_groups: Vec<PlannedLetGroup> = Vec::new();
        for (chain_id, chain) in chains.iter().enumerate() {
            if chain.steps.len() < 2 {
                continue;
            }
            let (segments, count) = plan_chain(
                self.program,
                self.facts,
                self.index,
                chain.base_expr,
                chain.base_is_cond_owned,
                &chain.steps,
            );
            if count == 0 {
                continue;
            }
            let mut site_cursor = 0usize;
            for seg in segments {
                let PlannedSegment::SharedGroup(plan) = seg else {
                    continue;
                };
                // Currently `plan_chain` only proves groups starting at step 0.
                if plan.range.start != 0 {
                    continue;
                }
                while site_cursor < chain.sites.len()
                    && chain.sites[site_cursor].step_range.end <= plan.range.start
                {
                    site_cursor += 1;
                }
                let s_start = site_cursor;
                let mut s_end = s_start;
                while s_end + 1 < chain.sites.len()
                    && chain.sites[s_end].step_range.end < plan.range.end
                {
                    s_end += 1;
                }
                // Never split a multi-step conditional `if` site across group
                // boundaries (which would duplicate its test).
                if (chain.sites[s_start].guard.is_some()
                    && chain.sites[s_start].step_range.start < plan.range.start)
                    || (chain.sites[s_end].guard.is_some()
                        && chain.sites[s_end].step_range.end > plan.range.end)
                {
                    continue;
                }
                let first_pos = chain.sites[s_start].pos.index(binding_count);
                let last_pos = chain.sites[s_end].pos.index(binding_count);
                let absorbed_aliases: usize = chain.sites[(s_start + 1)..=s_end]
                    .iter()
                    .map(|s| s.incoming_aliases.len())
                    .sum();
                let between = last_pos.saturating_sub(first_pos + 1);
                let internal_sites = s_end.saturating_sub(s_start + 1);
                let is_contiguous = between == internal_sites + absorbed_aliases;
                planned_groups.push(PlannedLetGroup {
                    chain_id,
                    plan,
                    s_start,
                    s_end,
                    first_pos,
                    last_pos,
                    is_contiguous,
                    accepted: true,
                });
            }
        }

        if planned_groups.is_empty() {
            return;
        }

        // Phase 3: For any non-contiguous group whose provenance may be
        // constant-pooled, verify in O(bindings.len()) prefix-sum passes
        // (bounded at 3 passes) that every intervening binding strictly
        // between `first_pos` and `last_pos` is pure (either intrinsically
        // pure or a pure-operand full site of another surviving group).
        let needs_intervening_purity = planned_groups
            .iter()
            .any(|g| !g.is_contiguous && g.plan.any_may_be_pooled);
        if needs_intervening_purity {
            record_edit_copied_or_traversed(binding_count);
            let intrinsically_pure: Vec<bool> = bindings
                .iter()
                .map(|&(_, init)| is_pure_value_expr(self.program, self.facts, self.index, init, 4))
                .collect();

            let mut site_in_pure_group = vec![false; binding_count];
            let mut prefix = vec![0usize; binding_count + 1];

            for pass in 0..3 {
                record_edit_copied_or_traversed(binding_count);
                if pass < 2 {
                    site_in_pure_group.fill(false);
                    for g in &planned_groups {
                        if !g.accepted {
                            continue;
                        }
                        let chain = &chains[g.chain_id];
                        for site in &chain.sites[g.s_start..=g.s_end] {
                            let SitePos::Binding(bidx) = site.pos else {
                                continue;
                            };
                            if site.step_range.start >= g.plan.range.start
                                && site.step_range.end <= g.plan.range.end
                                && site.guard.is_none_or(|gd| {
                                    is_pure_value_expr(
                                        self.program,
                                        self.facts,
                                        self.index,
                                        gd.test_expr,
                                        4,
                                    )
                                })
                                && chain.steps[site.step_range.clone()].iter().all(|s| {
                                    is_pure_value_expr(
                                        self.program,
                                        self.facts,
                                        self.index,
                                        s.val_expr,
                                        4,
                                    )
                                })
                            {
                                site_in_pure_group[bidx] = true;
                            }
                        }
                    }
                    prefix[0] = 0;
                    for k in 0..binding_count {
                        let impure = usize::from(!intrinsically_pure[k] && !site_in_pure_group[k]);
                        prefix[k + 1] = prefix[k] + impure;
                    }
                } else {
                    // Pass 3 fallback: require all external intervening bindings
                    // to be intrinsically pure, excluding the group's own
                    // intermediate sites in O(1).
                    prefix[0] = 0;
                    for k in 0..binding_count {
                        prefix[k + 1] = prefix[k] + usize::from(!intrinsically_pure[k]);
                    }
                }

                let mut rejected_any = false;
                for g in &mut planned_groups {
                    if !g.accepted || g.is_contiguous || !g.plan.any_may_be_pooled {
                        continue;
                    }
                    let span_start = (g.first_pos + 1).min(binding_count);
                    let span_end = g.last_pos.min(binding_count);
                    let raw_impure = prefix[span_end] - prefix[span_start];
                    let external_impure = if pass < 2 {
                        raw_impure
                    } else {
                        let own_internal_sites = g.s_end.saturating_sub(g.s_start + 1);
                        raw_impure.saturating_sub(own_internal_sites)
                    };
                    if external_impure > 0 {
                        g.accepted = false;
                        rejected_any = true;
                    }
                }
                if !rejected_any {
                    break;
                }
            }
        }

        let accepted_count = planned_groups.iter().filter(|g| g.accepted).count();
        if accepted_count == 0 {
            return;
        }

        // Phase 4: Emit the rewritten `let` in one linear pass over `0..=B`,
        // preserving exact source evaluation order for all intervening bindings
        // and all surviving groups.
        #[derive(Clone, Copy)]
        enum PosAction {
            Keep,
            Skip,
            ContiguousGroup(usize),
            SplitGroupSite { group_id: usize, site_idx: usize },
        }

        let mut pos_actions = vec![PosAction::Keep; binding_count + 1];
        for (group_id, g) in planned_groups.iter().enumerate() {
            if !g.accepted {
                continue;
            }
            let chain = &chains[g.chain_id];
            for site in &chain.sites[(g.s_start + 1)..=g.s_end] {
                for &alias_idx in &site.incoming_aliases {
                    pos_actions[alias_idx] = PosAction::Skip;
                }
            }
            if g.is_contiguous && !g.plan.has_conditional {
                for site in &chain.sites[g.s_start..g.s_end] {
                    pos_actions[site.pos.index(binding_count)] = PosAction::Skip;
                }
                pos_actions[chain.sites[g.s_end].pos.index(binding_count)] =
                    PosAction::ContiguousGroup(group_id);
            } else {
                for s in g.s_start..=g.s_end {
                    pos_actions[chain.sites[s].pos.index(binding_count)] =
                        PosAction::SplitGroupSite {
                            group_id,
                            site_idx: s,
                        };
                }
            }
        }

        let mut active_states: Vec<Option<ActiveGroupState>> =
            (0..planned_groups.len()).map(|_| None).collect();
        let mut new_bindings: Vec<(LocalId, ExprId)> = Vec::with_capacity(binding_count);

        for (pos, action) in pos_actions.into_iter().enumerate() {
            match action {
                PosAction::Keep => {
                    if pos < binding_count {
                        new_bindings.push(bindings[pos]);
                    }
                }
                PosAction::Skip => {}
                PosAction::ContiguousGroup(group_id) => {
                    let g = &planned_groups[group_id];
                    let chain = &chains[g.chain_id];
                    let end_site = &chain.sites[g.s_end];
                    let (span, source_index, compile_half) = {
                        let expr = &self.program.exprs[end_site.orig_expr.0];
                        (expr.span.clone(), expr.source_index, expr.compile_half)
                    };
                    let mut b = Builder {
                        program: self.program,
                        index: self.index,
                        span,
                        source_index,
                        compile_half,
                    };
                    let mut acc = lower_plan_into(
                        &mut b,
                        &mut new_bindings,
                        chain.base_expr,
                        &chain.steps[g.plan.range.clone()],
                        &g.plan,
                    );
                    if end_site.step_range.end > g.plan.range.end {
                        for step in &chain.steps[g.plan.range.end..end_site.step_range.end] {
                            acc = b.call_assoc_in(acc, step.path_expr, step.val_expr);
                        }
                    }
                    if let Some(bound_local) = end_site.bound_local {
                        new_bindings.push((bound_local, acc));
                    } else {
                        body = acc;
                    }
                }
                PosAction::SplitGroupSite { group_id, site_idx } => {
                    let g = &planned_groups[group_id];
                    let chain = &chains[g.chain_id];
                    let site = &chain.sites[site_idx];
                    let (span, source_index, compile_half) = {
                        let expr = &self.program.exprs[site.orig_expr.0];
                        (expr.span.clone(), expr.source_index, expr.compile_half)
                    };
                    let mut b = Builder {
                        program: self.program,
                        index: self.index,
                        span,
                        source_index,
                        compile_half,
                    };
                    let is_first = site_idx == g.s_start;
                    let is_final = site_idx == g.s_end;
                    if is_first {
                        active_states[group_id] = Some(ActiveGroupState::init(
                            &mut b,
                            &mut new_bindings,
                            chain.base_expr,
                            &g.plan,
                        ));
                    }
                    let step_lo = site.step_range.start.max(g.plan.range.start);
                    let step_hi = site.step_range.end.min(g.plan.range.end);
                    let state = active_states[group_id]
                        .as_mut()
                        .expect("split group state initialized at first site");
                    if let Some(mut acc) = state.emit_site(
                        &mut b,
                        &mut new_bindings,
                        &g.plan,
                        &chain.steps,
                        step_lo..step_hi,
                        site.guard,
                        is_first,
                        is_final,
                    ) {
                        if site.step_range.end > g.plan.range.end {
                            for step in &chain.steps[g.plan.range.end..site.step_range.end] {
                                acc = b.call_assoc_in(acc, step.path_expr, step.val_expr);
                            }
                        }
                        if let Some(bound_local) = site.bound_local {
                            new_bindings.push((bound_local, acc));
                        } else {
                            body = acc;
                        }
                    }
                }
            }
        }

        // Fold trivial trailing `(let [... r expr] r)` when `r` is a single-use
        // immutable binding so adjacent `let` chains emit the same compact form
        // as nested `->` calls.
        if let ExprKind::Local(body_local) = self.program.exprs[body.0].kind
            && let Some(&(last_local, last_init)) = new_bindings.last()
            && last_local == body_local
            && self.index.is_fresh_single_use_let(last_local)
        {
            new_bindings.pop();
            body = last_init;
        }

        self.rewritten_groups += accepted_count;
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

/// Share ancestor edits across compatible sibling `assoc-in` paths in `program`.
/// Returns the number of rewritten path groups.
#[doc(hidden)]
pub fn share_assoc_in_ancestors(program: &mut Program, facts: &ProgramFacts) -> usize {
    if !facts.has_assoc_in()
        || !facts.core_protocols_intact()
        || !facts.core_slots_runtime_only()
        || facts.equiv_by_name()
        || facts.has_dynamic_eval()
        || facts.replaced(CoreFnId::AssocIn)
        || facts.replaced(CoreFnId::Assoc)
        || facts.replaced(CoreFnId::Get)
        || facts.replaced(CoreFnId::Seq)
        || facts.replaced(CoreFnId::First)
        || facts.replaced(CoreFnId::Next)
    {
        return 0;
    }

    let Some(index) = ProgramIndex::build(program, facts) else {
        return 0;
    };
    let orig_expr_len = program.exprs.len();
    let root = program.root;

    let mut rewriter = Rewriter {
        program,
        facts,
        index: &index,
        orig_expr_len,
        visited: vec![false; orig_expr_len],
        rewritten_groups: 0,
    };
    rewriter.visit(root);
    rewriter.rewritten_groups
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
            r#"(defn update-lit [x y z]
                 (-> {:a {:b {:w 0}}}
                     (assoc-in [:a :b :x] x)
                     (assoc-in [:a :b :y] y)
                     (assoc-in [:a :b :z] z)))
               [(update-lit 1 2 3) (update-lit 4 5 6)]"#,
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
    fn guardless_loop_numeric_operands_on_literal_map_fuses() {
        // The other map has the same keys as the edited leaf but different
        // scalar values, so the emitter cannot pool them together.
        let js = emit_advanced_readable(
            r#"(defn run-loop [n]
                 (loop [i 0 acc 0]
                   (if (< i n)
                     (let [r (-> {:a {:b {:x 0 :y 0 :z 0 :w 7}}}
                                 (assoc-in [:a :b :x] i)
                                 (assoc-in [:a :b :y] (+ i 1))
                                 (assoc-in [:a :b :z] (+ i 2)))]
                       (recur (inc i) (+ acc (get-in r [:a :b :x]))))
                     acc)))
               [(run-loop 2) (run-loop 3) {:x 1 :y 2 :z 3 :w 7}]"#,
        );
        assert!(
            !js.contains("rt$assocIn("),
            "expected numeric loop operands on fresh literal to fuse:\n{js}"
        );
        assert_eq!(count_substr(&js, "rt$assocSite("), 5);
    }

    #[test]
    fn guardless_nil_root_and_array_map_allow_effectful_operands() {
        let js_nil = emit_advanced_readable(
            r#"(def log (atom []))
               (defn eff [tag v] (swap! log conj tag) v)
               (defn from-nil [x]
                 (-> nil
                     (assoc-in [:a :b :x] (eff :e1 x))
                     (assoc-in [:a :b :y] (eff :e2 (+ x 1)))))
               [(from-nil 1) (from-nil 2)]"#,
        );
        assert!(!js_nil.contains("rt$assocIn("));
        assert_eq!(count_substr(&js_nil, "rt$getSite("), 0);
        // 2 leaf assocs + 2 ancestor assocs (:b into nil, :a into nil) = 4 (down from 6).
        assert_eq!(count_substr(&js_nil, "rt$assocSite("), 4);

        let js_amap = emit_advanced_readable(
            r#"(def log (atom []))
               (defn eff [tag v] (swap! log conj tag) v)
               (defn from-amap []
                 (-> (array-map :a (array-map :b (array-map :w 0)))
                     (assoc-in [:a :b :x] (eff :e1 1))
                     (assoc-in [:a :b :y] (eff :e2 2))
                     (assoc-in [:a :b :z] (eff :e3 3))))
               [(from-amap) (from-amap)]"#,
        );
        assert!(!js_amap.contains("rt$assocIn("));
        assert_eq!(count_substr(&js_amap, "rt$assocSite("), 5);
    }

    #[test]
    fn guardless_nested_fork_on_fresh_literal_saves_shared_ancestors() {
        let js = emit_advanced_readable(
            r#"(defn fork-lit [x y p q]
                 (-> {:a {:b {:w 0} :c {:r 0}}}
                     (assoc-in [:a :b :x] x)
                     (assoc-in [:a :b :y] y)
                     (assoc-in [:a :c :p] p)
                     (assoc-in [:a :c :q] q)))
               [(fork-lit 1 2 3 4) (fork-lit 5 6 7 8)]"#,
        );
        assert!(
            !js.contains("rt$assocIn("),
            "expected nested fork on fresh literal to fuse:\n{js}"
        );
        // 4 leaf assocs + 2 (:b, :c into :a) + 1 (:a into root) = 7 (down from 12).
        assert_eq!(count_substr(&js, "rt$assocSite("), 7);
    }

    #[test]
    fn unsupported_and_unproven_cases_retain_original_assoc_in() {
        let unsupported_programs = [
            // Dynamic/escaped receiver (no runtime probes)
            r#"(defn f [m] (-> m (assoc-in [:a :b :x] 1) (assoc-in [:a :b :y] 2))) [(f {:a {:b {}}}) (f nil)]"#,
            // Unproven child at leaf parent inside fresh literal (Blocker 1 class)
            r#"(defn f [custom] (-> {:a custom :other 1} (assoc-in [:a :x] 1) (assoc-in [:a :y] 2))) [(f {}) (f {:w 0})]"#,
            // Unproven child at unshared suffix inside fresh literal
            r#"(defn f [custom] (-> {:a {:b {:x 0} :c custom} :other 1} (assoc-in [:a :b :y] 1) (assoc-in [:a :c :p :q] 2) (assoc-in [:a :b :z] 3))) [(f {}) (f nil)]"#,
            // Possibly constant-pooled map literal with effectful operand
            r#"(def log (atom [])) (defn eff [t v] (swap! log conj t) v)
               (defn f [] (-> {:a {:b {:w 0}}} (assoc-in [:a :b :x] (eff :e1 1)) (assoc-in [:a :b :y] (eff :e2 2))))
               [(f) (f)]"#,
            // Dynamic path key
            r#"(defn f [k] (-> {:a {:b {}}} (assoc-in [:a :b :x] 1) (assoc-in [:a k :y] 2))) [(f :b) (f :c)]"#,
            // Prefix-then-descendant overlap
            r#"(defn f [] (-> {:a {:b {}}} (assoc-in [:a :b] {:x 1}) (assoc-in [:a :b :y] 2))) [(f) (f)]"#,
            // Descendant-then-prefix overlap
            r#"(defn f [] (-> {:a {:b {}}} (assoc-in [:a :b :x] 1) (assoc-in [:a :b] {:y 2}))) [(f) (f)]"#,
            // Duplicate leaf path
            r#"(defn f [] (-> {:a {:b {}}} (assoc-in [:a :b :x] 1) (assoc-in [:a :b :x] 2))) [(f) (f)]"#,
            // Disjoint prefixes (zero savings)
            r#"(defn f [] (-> {:a {} :b {}} (assoc-in [:a :x] 1) (assoc-in [:b :y] 2))) [(f) (f)]"#,
            // Multi-use intermediate in let
            r#"(defn f [] (let [m0 {:a {:b {}}} m1 (assoc-in m0 [:a :b :x] 1) m2 (assoc-in m1 [:a :b :y] 2)] [m1 m2])) [(f) (f)]"#,
            // Replaced assoc-in
            r#"(defn f [] (with-redefs [assoc-in (fn [x _ v] (assoc x :k v))] (-> {:a {:b {}}} (assoc-in [:a :b :x] 1) (assoc-in [:a :b :y] 2)))) [(f) (f)]"#,
            // Protocol extension on builtin map
            r#"(extend-type PersistentArrayMap IAssociative (-assoc [this k v] this))
               (defn f [] (-> {:a {:b {}}} (assoc-in [:a :b :x] 1) (assoc-in [:a :b :y] 2)))
               [(f) (f)]"#,
        ];

        for source in unsupported_programs {
            let js = emit_advanced_readable(source);
            assert!(
                js.contains("rt$assocIn(") || js.contains("core$assocIn"),
                "unsupported/unproven case should retain original assoc-in:\n{source}\n{js}"
            );
        }
    }

    fn emit_advanced_minified(source: &str) -> String {
        let mut host = MacroHost::new();
        let forms = parse(source).unwrap_or_else(|e| panic!("parse failed: {e:?}"));
        let program = analyze_with_macros(source, &forms, &mut host)
            .unwrap_or_else(|e| panic!("analyze failed: {e:?}"));
        let opts = ApplicationOptions::new(OptimizationLevel::Advanced);
        prepare_application(&program, opts).emit_js()
    }

    #[test]
    fn single_use_let_chain_with_intervening_bindings_fuses_and_saves_copies() {
        // Pure intervening bindings on a fresh map literal, ending in a binding.
        let js_lit_binding = emit_advanced_readable(
            r#"(defn update-let [x y z]
                 (let [m0 {:a {:b {:w 0}}}
                       m1 (assoc-in m0 [:a :b :x] x)
                       u1 [x y]
                       m2 (assoc-in m1 [:a :b :y] y)
                       u2 {:tag z}
                       m3 (assoc-in m2 [:a :b :z] z)
                       u3 [u1 u2]]
                   [m3 u3]))
               [(update-let 1 2 3) (update-let 4 5 6)]"#,
        );
        assert!(
            !js_lit_binding.contains("rt$assocIn("),
            "expected let chain ending in binding to fuse:\n{js_lit_binding}"
        );
        assert_eq!(count_substr(&js_lit_binding, "rt$assocSite("), 5);

        // Pure intervening bindings on a fresh map literal, ending in `body`.
        let js_lit_body = emit_advanced_readable(
            r#"(defn update-let-body [x y z]
                 (let [m0 {:a {:b {:w 0}}}
                       m1 (assoc-in m0 [:a :b :x] x)
                       u1 y
                       m2 (assoc-in m1 [:a :b :y] u1)
                       u2 z]
                   (assoc-in m2 [:a :b :z] u2)))
               [(update-let-body 1 2 3) (update-let-body 4 5 6)]"#,
        );
        assert!(
            !js_lit_body.contains("rt$assocIn("),
            "expected let chain ending in body to fuse:\n{js_lit_body}"
        );
        assert_eq!(count_substr(&js_lit_body, "rt$assocSite("), 5);

        // Effectful & throwing intervening bindings on unpooled `(array-map ...)` and `nil`.
        let js_unpooled = emit_advanced_readable(
            r#"(def log (atom []))
               (defn eff [tag v] (swap! log conj tag) v)
               (defn run-amap [boom?]
                 (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                       m1 (assoc-in m0 [:a :b :x] (eff :e1 1))
                       u1 (if boom? (throw (ex-info "inter-boom" {})) (eff :inter1 10))
                       m2 (assoc-in m1 [:a :b :y] (eff :e2 u1))
                       u2 (eff :inter2 20)]
                   (assoc-in m2 [:a :b :z] (eff :e3 u2))))
               [(run-amap false) (run-amap true)]"#,
        );
        assert!(
            !js_unpooled.contains("rt$assocIn("),
            "expected unpooled let chain with throwing intervening binding to fuse:\n{js_unpooled}"
        );
        assert_eq!(count_substr(&js_unpooled, "rt$assocSite("), 5);
    }

    #[test]
    fn multiple_interleaved_chains_in_one_let_fuse_independently() {
        let js_lit = emit_advanced_readable(
            r#"(defn two-lit-chains [x y p q]
                 (let [a0 {:a {:b {:w 0}}}
                       b0 {:p {:q {:r 1}}}
                       a1 (assoc-in a0 [:a :b :x] x)
                       b1 (assoc-in b0 [:p :q :u] p)
                       a2 (assoc-in a1 [:a :b :y] y)
                       b2 (assoc-in b1 [:p :q :v] q)]
                   [a2 b2]))
               [(two-lit-chains 1 2 3 4) (two-lit-chains 5 6 7 8)]"#,
        );
        assert!(
            !js_lit.contains("rt$assocIn("),
            "expected both interleaved literal chains to fuse:\n{js_lit}"
        );
        // 2 leaf assocs + 2 ancestor assocs per chain = 4 * 2 = 8 (down from 12).
        assert_eq!(count_substr(&js_lit, "rt$assocSite("), 8);

        let js_eff = emit_advanced_readable(
            r#"(def log (atom []))
               (defn eff [tag v] (swap! log conj tag) v)
               (defn two-eff-chains [x]
                 (let [a0 (array-map :a (array-map :b (array-map :w 0)))
                       b0 nil
                       a1 (assoc-in a0 [:a :b :x] (eff :a1 x))
                       b1 (assoc-in b0 [:p :q :u] (eff :b1 10))
                       mid (eff :mid 99)
                       a2 (assoc-in a1 [:a :b :y] (eff :a2 mid))
                       b2 (assoc-in b1 [:p :q :v] (eff :b2 mid))]
                   [a2 b2]))
               [(two-eff-chains 1) (two-eff-chains 2)]"#,
        );
        assert!(
            !js_eff.contains("rt$assocIn("),
            "expected both interleaved effectful unpooled chains to fuse:\n{js_eff}"
        );
        assert_eq!(count_substr(&js_eff, "rt$assocSite("), 8);
    }

    #[test]
    fn shadowing_and_single_use_aliases_link_by_indexed_local_id() {
        // Repeated same-name `m` shadowing across intervening bindings and inner `let` shadow.
        let js_shadow = emit_advanced_readable(
            r#"(defn shadow-chain [x y z]
                 (let [m {:a {:b {:w 0}}}
                       m (assoc-in m [:a :b :x] x)
                       u (let [m 999] [m y])
                       m (assoc-in m [:a :b :y] y)
                       m (assoc-in m [:a :b :z] z)]
                   [m u]))
               [(shadow-chain 1 2 3) (shadow-chain 4 5 6)]"#,
        );
        assert!(
            !js_shadow.contains("rt$assocIn("),
            "expected same-name shadowed let chain to fuse:\n{js_shadow}"
        );
        assert_eq!(count_substr(&js_shadow, "rt$assocSite("), 5);

        // Single-use immutable alias forwarding `m1 -> alias -> m2`.
        let js_alias = emit_advanced_readable(
            r#"(defn alias-chain [x y z]
                 (let [m0 {:a {:b {:w 0}}}
                       m1 (assoc-in m0 [:a :b :x] x)
                       a1 m1
                       m2 (assoc-in a1 [:a :b :y] y)
                       a2 m2]
                   (assoc-in a2 [:a :b :z] z)))
               [(alias-chain 1 2 3) (alias-chain 4 5 6)]"#,
        );
        assert!(
            !js_alias.contains("rt$assocIn("),
            "expected single-use alias let chain to fuse:\n{js_alias}"
        );
        assert_eq!(count_substr(&js_alias, "rt$assocSite("), 5);

        // Unrelated rebinding shadowing `m` must NOT link across the fresh binding.
        let js_rebind = emit_advanced_readable(
            r#"(defn rebind-shadow []
                 (let [m (array-map :a (array-map :b (array-map :w 0)))
                       m (assoc-in m [:a :b :x] 1)
                       m (array-map :a (array-map :b (array-map :w 9)))
                       m (assoc-in m [:a :b :y] 2)]
                   m))
               [(rebind-shadow) (rebind-shadow)]"#,
        );
        assert!(
            js_rebind.contains("rt$assocIn("),
            "unrelated shadowing rebinding must not link separate chains:\n{js_rebind}"
        );

        // Mid-let shadowing of `assoc-in` must NOT link to the shadowed call.
        let js_shadow_fn = emit_advanced_readable(
            r#"(defn shadow-assoc-in []
                 (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                       m1 (assoc-in m0 [:a :b :x] 1)
                       assoc-in (fn [m ks v] {:shadowed [m ks v]})
                       m2 (assoc-in m1 [:a :b :y] 2)]
                   m2))
               [(shadow-assoc-in) (shadow-assoc-in)]"#,
        );
        assert!(
            js_shadow_fn.contains("rt$assocIn("),
            "mid-let shadowed assoc-in must not fuse:\n{js_shadow_fn}"
        );
    }

    #[test]
    fn let_chain_rejects_captures_escaping_aliases_later_reads_and_impure_pooled_intervening() {
        let rejected = [
            // Closure capture of intermediate `m1`
            r#"(defn f []
                 (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                       m1 (assoc-in m0 [:a :b :x] 1)
                       cap (fn [] m1)
                       m2 (assoc-in m1 [:a :b :y] 2)]
                   [(cap) m2]))
               [(f) (f)]"#,
            // Reify capture of intermediate `m1`
            r#"(defn f []
                 (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                       m1 (assoc-in m0 [:a :b :x] 1)
                       r (reify IDeref (-deref [_] m1))
                       m2 (assoc-in m1 [:a :b :y] 2)]
                   [@r m2]))
               [(f) (f)]"#,
            // Implicit reify capture of `m1` without any method body read (capture-table only)
            r#"(defn f []
                 (let [m1 (assoc-in nil [:a :x] 1)
                       r (reify IDeref (-deref [_] 0))
                       m2 (assoc-in m1 [:a :y] 2)]
                   [r m2]))
               [(f) (f)]"#,
            // Implicit reify capture of single-use alias `a1` (with `m1` shadowed) without body read
            r#"(defn f []
                 (let [m1 (assoc-in nil [:a :x] 1)
                       a1 m1
                       m1 0
                       r (reify IDeref (-deref [_] 0))
                       m2 (assoc-in a1 [:a :y] 2)]
                   [r m1 m2]))
               [(f) (f)]"#,
            // Implicit reify capture nested inside an intervening fn
            r#"(defn f []
                 (let [m1 (assoc-in nil [:a :x] 1)
                       g (fn [] (reify IDeref (-deref [_] 0)))
                       m2 (assoc-in m1 [:a :y] 2)]
                   [(g) m2]))
               [(f) (f)]"#,
            // Implicit reify capture inside the next step's value operand
            r#"(defn f []
                 (let [m1 (assoc-in nil [:a :x] 1)
                       m2 (assoc-in m1 [:a :y] (reify IDeref (-deref [_] 0)))]
                   m2))
               [(f) (f)]"#,
            // Implicit reify capture AFTER `m2` while `m1` is still in lexical scope
            r#"(defn f []
                 (let [m1 (assoc-in nil [:a :x] 1)
                       m2 (assoc-in m1 [:a :y] 2)
                       r (reify IDeref (-deref [_] 0))]
                   [r m2]))
               [(f) (f)]"#,
            // Capture-table-only `method.captures` in `fn` after Phase-2 dead-branch folding
            r#"(defn f []
                 (let [m1 (assoc-in nil [:a :x] 1)
                       a1 m1
                       m1 0
                       g (fn [n]
                           (if (let [dead false] dead)
                             a1
                             (+ n 40)))
                       m2 (assoc-in a1 [:a :y] 2)]
                   [(g 2) m1 m2]))
               [(f) (f)]"#,
            // Capture-table-only `method.captures` in `specify!` after Phase-2 dead-branch folding
            r#"(defn f []
                 (let [m1 (assoc-in nil [:a :x] 1)
                       a1 m1
                       m1 0
                       g (specify! {}
                           IFn
                           (-invoke ([_ n]
                             (if (let [dead false] dead)
                               a1
                               (+ n 40)))))
                       m2 (assoc-in a1 [:a :y] 2)]
                   [(g 2) m1 m2]))
               [(f) (f)]"#,
            // Escaping alias reading `m1`
            r#"(defn f []
                 (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                       m1 (assoc-in m0 [:a :b :x] 1)
                       alias m1
                       m2 (assoc-in alias [:a :b :y] 2)]
                   [alias m2]))
               [(f) (f)]"#,
            // Later read of `m1` inside intervening binding
            r#"(defn f []
                 (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                       m1 (assoc-in m0 [:a :b :x] 1)
                       seen (get-in m1 [:a :b :x])
                       m2 (assoc-in m1 [:a :b :y] seen)]
                   m2))
               [(f) (f)]"#,
            // Later read of `m0` after chain
            r#"(defn f []
                 (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                       m1 (assoc-in m0 [:a :b :x] 1)
                       m2 (assoc-in m1 [:a :b :y] 2)]
                   [m0 m2]))
               [(f) (f)]"#,
            // Impure intervening binding on potentially constant-pooled map literal
            r#"(def log (atom []))
               (defn eff [t v] (swap! log conj t) v)
               (defn f []
                 (let [m0 {:a {:b {:w 0}}}
                       m1 (assoc-in m0 [:a :b :x] 1)
                       _ (eff :inter 0)
                       m2 (assoc-in m1 [:a :b :y] 2)]
                   m2))
               [(f) (f)]"#,
            // Throwing intervening binding on potentially constant-pooled map literal
            r#"(defn f [boom?]
                 (let [m0 {:a {:b {:w 0}}}
                       m1 (assoc-in m0 [:a :b :x] 1)
                       _ (when boom? (throw (ex-info "boom" {})))
                       m2 (assoc-in m1 [:a :b :y] 2)]
                   m2))
               [(f false) (f true)]"#,
        ];
        for source in rejected {
            let js = emit_advanced_readable(source);
            assert!(
                js.contains("rt$assocIn("),
                "rejected let chain should retain original assoc-in:\n{source}\n{js}"
            );
        }

        // Positive control: a `reify` defined BEFORE `m1` does not capture `m1`,
        // so the chain after `r` still fuses.
        let js_reify_before = emit_advanced_readable(
            r#"(defn f []
                 (let [r (reify IDeref (-deref [_] 0))
                       m1 (assoc-in nil [:a :x] 1)
                       m2 (assoc-in m1 [:a :y] 2)]
                   [@r m2]))
               [(f) (f)]"#,
        );
        assert!(
            !js_reify_before.contains("rt$assocIn("),
            "reify before chain does not capture m1 and should still fuse:\n{js_reify_before}"
        );
    }

    #[test]
    fn emitted_size_of_let_chain_matches_nested_calls() {
        let nested = emit_advanced_minified(
            r#"(defn run [x y z]
                 (-> {:a {:b {:w 0}}}
                     (assoc-in [:a :b :x] x)
                     (assoc-in [:a :b :y] y)
                     (assoc-in [:a :b :z] z)))
               [(run 1 2 3) (run 4 5 6)]"#,
        );
        let let_ending_in_binding = emit_advanced_minified(
            r#"(defn run [x y z]
                 (let [m0 {:a {:b {:w 0}}}
                       m1 (assoc-in m0 [:a :b :x] x)
                       m2 (assoc-in m1 [:a :b :y] y)
                       m3 (assoc-in m2 [:a :b :z] z)]
                   m3))
               [(run 1 2 3) (run 4 5 6)]"#,
        );
        let let_ending_in_body = emit_advanced_minified(
            r#"(defn run [x y z]
                 (let [m0 {:a {:b {:w 0}}}
                       m1 (assoc-in m0 [:a :b :x] x)
                       m2 (assoc-in m1 [:a :b :y] y)]
                   (assoc-in m2 [:a :b :z] z)))
               [(run 1 2 3) (run 4 5 6)]"#,
        );
        let let_with_intervening = emit_advanced_minified(
            r#"(defn run [x y z]
                 (let [m0 {:a {:b {:w 0}}}
                       m1 (assoc-in m0 [:a :b :x] x)
                       u1 y
                       m2 (assoc-in m1 [:a :b :y] u1)
                       u2 z
                       m3 (assoc-in m2 [:a :b :z] u2)]
                   m3))
               [(run 1 2 3) (run 4 5 6)]"#,
        );
        assert_eq!(
            let_ending_in_binding.len(),
            nested.len(),
            "adjacent let chain ending in binding should match nested call size ({} vs {}):\nlet:\n{}\nnested:\n{}",
            let_ending_in_binding.len(),
            nested.len(),
            let_ending_in_binding,
            nested
        );
        assert_eq!(
            let_ending_in_body.len(),
            nested.len(),
            "adjacent let chain ending in body should match nested call size ({} vs {})",
            let_ending_in_body.len(),
            nested.len()
        );
        // Intervening-binding let chain stays compact (only the intervening locals + leaf handle, no assoc-in runtime).
        assert!(
            let_with_intervening.len() <= nested.len() + 80,
            "intervening let chain unexpectedly large ({} vs nested {})",
            let_with_intervening.len(),
            nested.len()
        );
    }

    #[test]
    fn cond_thread_assoc_in_shares_ancestors_preserves_identity() {
        let js = emit_advanced_readable(
            r#"(defn edit [p1 p2 p3 x y z]
                 (cond-> (array-map :root (array-map :row (array-map :x 0 :y 0 :z 0 :w 7)))
                   p1 (assoc-in [:root :row :x] x)
                   p2 (assoc-in [:root :row :y] y)
                   p3 (assoc-in [:root :row :z] z)))
               [(edit true true true 1 2 3) (edit false false false 4 5 6)]"#,
        );
        assert!(
            !js.contains("rt$assocIn("),
            "expected conditional assoc-in to fuse:\n{js}"
        );
        assert!(
            js.contains("==="),
            "expected skipped-identity === guard:\n{js}"
        );
        assert!(
            !js.contains("rt$condAssocOwn("),
            "the leaf is also used to test skipped identity and must stay persistent:\n{js}"
        );
    }

    #[test]
    fn cond_thread_assoc_in_retains_reads_on_possibly_pooled_maps() {
        let js = emit_advanced_readable(
            r#"(defn edit [p q]
                 (cond-> {:root {:row {:x 0 :y 0 :z 0 :w 7}}}
                   p (assoc-in [:root :row :x] 1)
                   q (assoc-in [:root :row :y] 2)))
               [(edit false false) (edit true true)]"#,
        );
        assert!(js.contains("rt$assocIn("), "{js}");
    }

    #[test]
    fn cond_thread_assoc_in_repeated_leaf_keys_share_ancestors() {
        let js = emit_advanced_readable(
            r#"(defn edit [p1 p2 p3 x]
                 (cond-> (array-map :a (array-map :b (array-map :x 0 :w 7)))
                   p1 (assoc-in [:a :b :x] x)
                   p2 (assoc-in [:a :b :x] (+ x 1))
                   p3 (assoc-in [:a :b :y] (+ x 2))))
               [(edit true true true 1) (edit false false false 2)]"#,
        );
        assert!(
            !js.contains("rt$assocIn("),
            "expected repeated-leaf conditional assoc-in to fuse:\n{js}"
        );
    }

    #[test]
    fn cond_thread_assoc_in_rejects_ambiguous_new_key_order_on_nil_fork() {
        let js = emit_advanced_readable(
            r#"(defn edit [p1 p2 p3]
                 (cond-> nil
                   p1 (assoc-in [:a :x] 1)
                   p2 (assoc-in [:b] 2)
                   p3 (assoc-in [:a :y] 3)))
               [(edit false true true) (edit true false true)]"#,
        );
        assert!(
            js.contains("rt$assocIn("),
            "conditional multi-new-key fork on nil must stay unfused to preserve insertion order:\n{js}"
        );
    }
}
