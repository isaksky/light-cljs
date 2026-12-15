//! Fuse eligible conditional map edit sequences produced by `cond->`
//! (`light-cljs-1275`, `collection-edit-fusion`).
//!
//! Recognizes analyzed `let` control-flow chains of conditional (`(if test (op m ...) m)`)
//! and mixed unconditional/conditional flat map edits (`assoc`, `dissoc`, `update`,
//! including folded `true`/`false` branches and single-use aliases) in a single linear
//! pass over reachable expressions using indexed [`LocalId`] use counts and capture-table
//! checks.
//!
//! Lowering preserves exact test order and count, evaluates only selected operands,
//! retains original receiver identity when no edit runs, avoids enumerating branch
//! combinations or duplicating fallback bodies, and scales linearly in analysis work
//! and generated code size:
//! - When no edit runs, zero copies and zero allocations occur and the original value
//!   is returned untouched (`identical?`).
//! - On the first taken edit of an ordinary `PersistentArrayMap` (or `nil`), the runtime's
//!   ordinary `assocSite` / `dissocSite` runs at the exact original point, allocating one
//!   fresh backing copy and `ArrayMapCell`. Subsequent taken edits in the same chain
//!   update that private copy in place via `condAssocOwn` / `condDissocOwn`, promoting
//!   cleanly via `arrayMapPromote` if an edit crosses eight entries and staying a HAMT
//!   afterward (including subsequent `dissoc`).
//! - On ineligible receivers (`PersistentHashMap`, `CustomMap`, records, sorted maps,
//!   vectors, public-constructor maps with `slots`, non-associative values), the first
//!   taken edit immediately dispatches through the original operation at its original
//!   point and marks the chain unowned so all later edits dispatch normally with zero
//!   duplicated fallback bodies.

use crate::analyzer::{CoreFnId, ExprId, ExprKind, LocalId, Program};
use crate::edit_analysis_work::{
    record_edit_copied_or_traversed, record_edit_use_lookup, record_edit_visit,
};
use crate::inference::ProgramFacts;
use crate::program_fragment::visit_children;
use std::collections::HashMap;

/// One flat persistent map edit operation inside a `cond->` site.
#[derive(Clone, Debug)]
pub(crate) enum CondEditOp {
    /// 3-argument `(assoc prev key val)`.
    Assoc {
        call_id: ExprId,
        key: ExprId,
        val: ExprId,
    },
    /// 2-argument `(dissoc prev key)`.
    Dissoc { call_id: ExprId, key: ExprId },
    /// 3..=6-argument `(update prev key func extra_args...)`.
    Update {
        call_id: ExprId,
        key: ExprId,
        func: ExprId,
        extra_args: Vec<ExprId>,
    },
}

/// Conditional branch guard `(if test active pass)` (or swapped if `negated`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CondEditGuard {
    pub(crate) test: ExprId,
    pub(crate) negated: bool,
}

/// One site (binding or `let` body) participating in a conditional edit chain.
#[derive(Clone, Debug)]
pub(crate) struct CondEditSite {
    /// Binding index in `bindings`, or `bindings.len()` for `body`.
    pub(crate) pos: usize,
    /// Bound `LocalId` if this site is a binding, or `None` if it is `body`.
    pub(crate) bound_local: Option<LocalId>,
    /// `Some` for a conditional `if` step; `None` for an unconditional step.
    pub(crate) guard: Option<CondEditGuard>,
    /// Ordered flat map edits executed when this site runs (inner-to-outer).
    pub(crate) ops: Vec<CondEditOp>,
    /// Single-use alias binding indices absorbed immediately before this site.
    pub(crate) incoming_aliases: Vec<usize>,
}

/// One fused conditional edit chain inside an `ExprKind::Let`.
#[derive(Clone, Debug)]
pub(crate) struct CondEditChain {
    /// Expression providing the initial receiver before the first site.
    pub(crate) base_expr: ExprId,
    /// Optional `let` binding index absorbed into the chain initialization so
    /// `base_expr` is evaluated at its exact original position without an extra local.
    pub(crate) absorbed_base_binding: Option<usize>,
    /// Ordered edit sites in this chain (at least 2 total ops and >= 1 conditional site).
    pub(crate) sites: Vec<CondEditSite>,
}

/// Emission plan for an `ExprKind::Let` containing one or more conditional edit chains.
#[derive(Clone, Debug)]
pub(crate) struct CondEditPlan {
    pub(crate) chains: Vec<CondEditChain>,
}

#[derive(Clone, Copy)]
struct AllowedOps {
    assoc: bool,
    dissoc: bool,
    update: bool,
}

impl AllowedOps {
    fn from_facts(facts: &ProgramFacts) -> Self {
        let assoc = !facts.replaced(CoreFnId::Assoc);
        let dissoc = !facts.replaced(CoreFnId::Dissoc);
        let update = assoc && !facts.replaced(CoreFnId::Update) && !facts.replaced(CoreFnId::Get);
        Self {
            assoc,
            dissoc,
            update,
        }
    }

    #[inline]
    fn any(self) -> bool {
        self.assoc || self.dissoc || self.update
    }
}

#[inline]
fn is_flat_edit_call(program: &Program, id: ExprId, allowed: AllowedOps) -> bool {
    let ExprKind::Call { callee, args } = &program.exprs[id.0].kind else {
        return false;
    };
    match program.exprs[callee.0].kind {
        ExprKind::CoreFn(CoreFnId::Assoc) => allowed.assoc && args.len() == 3,
        ExprKind::CoreFn(CoreFnId::Dissoc) => allowed.dissoc && args.len() == 2,
        ExprKind::CoreFn(CoreFnId::Update) => allowed.update && (3..=6).contains(&args.len()),
        _ => false,
    }
}

/// Unwind nested flat map edit calls into `(base_expr, ops)` in inner-to-outer
/// (source) evaluation order.
fn unwind_nested_flat_edits(
    program: &Program,
    id: ExprId,
    allowed: AllowedOps,
) -> Option<(ExprId, Vec<CondEditOp>)> {
    if !is_flat_edit_call(program, id, allowed) {
        return None;
    }
    let mut ops = Vec::new();
    let mut cur = id;
    while let ExprKind::Call { callee, args } = &program.exprs[cur.0].kind {
        let op = match program.exprs[callee.0].kind {
            ExprKind::CoreFn(CoreFnId::Assoc) if allowed.assoc && args.len() == 3 => {
                CondEditOp::Assoc {
                    call_id: cur,
                    key: args[1],
                    val: args[2],
                }
            }
            ExprKind::CoreFn(CoreFnId::Dissoc) if allowed.dissoc && args.len() == 2 => {
                CondEditOp::Dissoc {
                    call_id: cur,
                    key: args[1],
                }
            }
            ExprKind::CoreFn(CoreFnId::Update)
                if allowed.update && (3..=6).contains(&args.len()) =>
            {
                CondEditOp::Update {
                    call_id: cur,
                    key: args[1],
                    func: args[2],
                    extra_args: args[3..].to_vec(),
                }
            }
            _ => break,
        };
        ops.push(op);
        cur = args[0];
    }
    ops.reverse();
    record_edit_copied_or_traversed(ops.len());
    Some((cur, ops))
}

#[inline]
fn is_cond_flat_edit_expr(program: &Program, id: ExprId, allowed: AllowedOps) -> bool {
    let ExprKind::If { yes, no, .. } = program.exprs[id.0].kind else {
        return false;
    };
    (matches!(program.exprs[no.0].kind, ExprKind::Local(_))
        && is_flat_edit_call(program, yes, allowed))
        || (matches!(program.exprs[yes.0].kind, ExprKind::Local(_))
            && is_flat_edit_call(program, no, allowed))
}

/// Unwind a conditional flat map edit `(if test (op ... prev ...) prev)` (or
/// swapped branches). Returns `(guard, prev_local, prev_expr_id, ops)`.
fn unwind_cond_flat_edits(
    program: &Program,
    id: ExprId,
    allowed: AllowedOps,
) -> Option<(CondEditGuard, LocalId, ExprId, Vec<CondEditOp>)> {
    let ExprKind::If { test, yes, no } = program.exprs[id.0].kind else {
        return None;
    };
    let (active_branch, pass_branch, negated) =
        if matches!(program.exprs[no.0].kind, ExprKind::Local(_))
            && is_flat_edit_call(program, yes, allowed)
        {
            (yes, no, false)
        } else if matches!(program.exprs[yes.0].kind, ExprKind::Local(_))
            && is_flat_edit_call(program, no, allowed)
        {
            (no, yes, true)
        } else {
            return None;
        };
    let ExprKind::Local(pass_local) = program.exprs[pass_branch.0].kind else {
        return None;
    };
    let (site_base, ops) = unwind_nested_flat_edits(program, active_branch, allowed)?;
    let ExprKind::Local(src_local) = program.exprs[site_base.0].kind else {
        return None;
    };
    if src_local != pass_local {
        return None;
    }
    Some((CondEditGuard { test, negated }, src_local, pass_branch, ops))
}

struct UseIndex {
    local_uses: Vec<u32>,
    local_mutated: Vec<bool>,
    local_same_frame_use: Vec<bool>,
    local_inits: Vec<Option<ExprId>>,
    candidate_lets: Vec<ExprId>,
}

impl UseIndex {
    fn build(program: &Program, allowed: AllowedOps) -> Option<Self> {
        let expr_len = program.exprs.len();
        let local_len = program.locals.len();
        let mut local_mutated = vec![false; local_len];
        for &local in program.field_bindings.keys() {
            if let Some(slot) = local_mutated.get_mut(local.0) {
                *slot = true;
            }
        }

        struct Walk<'a> {
            program: &'a Program,
            visited: Vec<bool>,
            stack: Vec<(ExprId, u32)>,
            local_uses: Vec<u32>,
            local_def_frame: Vec<u32>,
            local_same_frame_use: Vec<bool>,
        }

        impl<'a> Walk<'a> {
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

        let mut walk = Walk {
            program,
            visited: vec![false; expr_len],
            stack: vec![(program.root, 0u32)],
            local_uses: vec![0u32; local_len],
            local_def_frame: vec![u32::MAX; local_len],
            local_same_frame_use: vec![true; local_len],
        };
        let mut local_inits = vec![None; local_len];
        let mut candidate_lets = Vec::new();
        let mut next_frame = 1u32;

        while let Some((id, frame)) = walk.stack.pop() {
            if std::mem::replace(&mut walk.visited[id.0], true) {
                if let ExprKind::Local(local) = program.exprs[id.0].kind {
                    walk.record_use(local, frame);
                }
                continue;
            }
            record_edit_visit(1);
            match &program.exprs[id.0].kind {
                ExprKind::Local(local) => {
                    walk.record_use(*local, frame);
                }
                ExprKind::Let { bindings, body } => {
                    let mut has_cond_edit = is_cond_flat_edit_expr(program, *body, allowed);
                    for &(local, init) in bindings {
                        if let Some(slot) = local_inits.get_mut(local.0) {
                            *slot = Some(init);
                        }
                        if let Some(slot) = walk.local_def_frame.get_mut(local.0) {
                            *slot = frame;
                        }
                        if !has_cond_edit && is_cond_flat_edit_expr(program, init, allowed) {
                            has_cond_edit = true;
                        }
                        walk.push_child(init, frame);
                    }
                    if has_cond_edit {
                        candidate_lets.push(id);
                    }
                    walk.push_child(*body, frame);
                }
                ExprKind::Loop { bindings, body, .. } => {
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
                ExprKind::SetGlobal { target, value } => {
                    mark_target_local(program, *target, &mut local_mutated);
                    walk.push_child(*target, frame);
                    walk.push_child(*value, frame);
                }
                ExprKind::JsDelete { receiver, key } => {
                    mark_target_local(program, *receiver, &mut local_mutated);
                    walk.push_child(*receiver, frame);
                    walk.push_child(*key, frame);
                }
                ExprKind::Binding { bindings, body } => {
                    for &(target, value) in bindings {
                        mark_target_local(program, target, &mut local_mutated);
                        walk.push_child(target, frame);
                        walk.push_child(value, frame);
                    }
                    walk.push_child(*body, frame);
                }
                ExprKind::JsTemplate { args, .. } => {
                    for &arg in args {
                        mark_target_local(program, arg, &mut local_mutated);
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

        if candidate_lets.is_empty() {
            return None;
        }
        Some(Self {
            local_uses: walk.local_uses,
            local_mutated,
            local_same_frame_use: walk.local_same_frame_use,
            local_inits,
            candidate_lets,
        })
    }

    #[inline]
    fn is_immutable_local(&self, local: LocalId) -> bool {
        record_edit_use_lookup(1);
        !self.local_mutated.get(local.0).copied().unwrap_or(true)
    }

    #[inline]
    fn is_fresh_let_with_uses(&self, local: LocalId, expected_uses: u32) -> bool {
        record_edit_use_lookup(1);
        self.local_uses.get(local.0).copied().unwrap_or(0) == expected_uses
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

fn plan_let(
    program: &Program,
    index: &UseIndex,
    let_id: ExprId,
    allowed: AllowedOps,
) -> Option<CondEditPlan> {
    let ExprKind::Let { bindings, body } = &program.exprs[let_id.0].kind else {
        return None;
    };
    let binding_count = bindings.len();
    record_edit_copied_or_traversed(binding_count);

    struct DraftChain {
        base_expr: ExprId,
        base_is_cond_start: bool,
        sites: Vec<CondEditSite>,
        pending_aliases: Vec<usize>,
        total_ops: usize,
        has_conditional: bool,
    }

    let mut local_to_binding: HashMap<LocalId, usize> = HashMap::with_capacity(binding_count);
    let mut chains: Vec<DraftChain> = Vec::new();
    let mut tail_to_chain: HashMap<LocalId, (usize, u32)> = HashMap::new();
    let mut claimed_binding = vec![false; binding_count];

    let register_tail =
        |tail_to_chain: &mut HashMap<LocalId, (usize, u32)>, local: LocalId, cid: usize| {
            if index.is_fresh_let_with_uses(local, 1) {
                tail_to_chain.insert(local, (cid, 1));
            } else if index.is_fresh_let_with_uses(local, 2) {
                tail_to_chain.insert(local, (cid, 2));
            }
        };

    for (idx, &(local, init)) in bindings.iter().enumerate() {
        local_to_binding.insert(local, idx);
        if let Some((site_base, site_ops)) = unwind_nested_flat_edits(program, init, allowed) {
            let linked_chain = if let ExprKind::Local(src_local) = program.exprs[site_base.0].kind {
                record_edit_use_lookup(1);
                if tail_to_chain.get(&src_local).is_some_and(|&(_, u)| u == 1) {
                    tail_to_chain.remove(&src_local).map(|(cid, _)| cid)
                } else {
                    None
                }
            } else {
                None
            };
            let op_count = site_ops.len();
            let chain_id = if let Some(cid) = linked_chain {
                let chain = &mut chains[cid];
                chain.total_ops += op_count;
                let incoming_aliases = std::mem::take(&mut chain.pending_aliases);
                chain.sites.push(CondEditSite {
                    pos: idx,
                    bound_local: Some(local),
                    guard: None,
                    ops: site_ops,
                    incoming_aliases,
                });
                cid
            } else {
                let cid = chains.len();
                chains.push(DraftChain {
                    base_expr: site_base,
                    base_is_cond_start: false,
                    sites: vec![CondEditSite {
                        pos: idx,
                        bound_local: Some(local),
                        guard: None,
                        ops: site_ops,
                        incoming_aliases: Vec::new(),
                    }],
                    pending_aliases: Vec::new(),
                    total_ops: op_count,
                    has_conditional: false,
                });
                cid
            };
            claimed_binding[idx] = true;
            register_tail(&mut tail_to_chain, local, chain_id);
        } else if let Some((guard, src_local, pass_expr, site_ops)) =
            unwind_cond_flat_edits(program, init, allowed)
            && index.is_immutable_local(src_local)
        {
            record_edit_use_lookup(1);
            let linked_chain = if index.is_fresh_let_with_uses(src_local, 2)
                && tail_to_chain.get(&src_local).is_some_and(|&(_, u)| u == 2)
            {
                tail_to_chain.remove(&src_local).map(|(cid, _)| cid)
            } else {
                None
            };
            let op_count = site_ops.len();
            let chain_id = if let Some(cid) = linked_chain {
                let chain = &mut chains[cid];
                chain.total_ops += op_count;
                chain.has_conditional = true;
                let incoming_aliases = std::mem::take(&mut chain.pending_aliases);
                chain.sites.push(CondEditSite {
                    pos: idx,
                    bound_local: Some(local),
                    guard: Some(guard),
                    ops: site_ops,
                    incoming_aliases,
                });
                cid
            } else {
                let cid = chains.len();
                chains.push(DraftChain {
                    base_expr: pass_expr,
                    base_is_cond_start: true,
                    sites: vec![CondEditSite {
                        pos: idx,
                        bound_local: Some(local),
                        guard: Some(guard),
                        ops: site_ops,
                        incoming_aliases: Vec::new(),
                    }],
                    pending_aliases: Vec::new(),
                    total_ops: op_count,
                    has_conditional: true,
                });
                cid
            };
            claimed_binding[idx] = true;
            register_tail(&mut tail_to_chain, local, chain_id);
        } else if let ExprKind::Local(src_local) = program.exprs[init.0].kind
            && !tail_to_chain.is_empty()
            && tail_to_chain.get(&src_local).is_some_and(|&(_, u)| u == 1)
            && let Some((cid, _)) = {
                record_edit_use_lookup(1);
                tail_to_chain.remove(&src_local)
            }
        {
            if index.is_fresh_let_with_uses(local, 1) {
                chains[cid].pending_aliases.push(idx);
                tail_to_chain.insert(local, (cid, 1));
            } else if index.is_fresh_let_with_uses(local, 2) {
                chains[cid].pending_aliases.push(idx);
                tail_to_chain.insert(local, (cid, 2));
            }
        }
    }

    // Check `body` for a trailing unconditional or conditional edit site.
    if !tail_to_chain.is_empty()
        && let Some((body_base, body_ops)) = unwind_nested_flat_edits(program, *body, allowed)
        && let ExprKind::Local(src_local) = program.exprs[body_base.0].kind
        && tail_to_chain.get(&src_local).is_some_and(|&(_, u)| u == 1)
        && let Some((cid, _)) = {
            record_edit_use_lookup(1);
            tail_to_chain.remove(&src_local)
        }
    {
        let chain = &mut chains[cid];
        chain.total_ops += body_ops.len();
        let incoming_aliases = std::mem::take(&mut chain.pending_aliases);
        chain.sites.push(CondEditSite {
            pos: binding_count,
            bound_local: None,
            guard: None,
            ops: body_ops,
            incoming_aliases,
        });
    } else if let Some((guard, src_local, pass_expr, body_ops)) =
        unwind_cond_flat_edits(program, *body, allowed)
        && index.is_immutable_local(src_local)
    {
        record_edit_use_lookup(1);
        let linked_chain = if index.is_fresh_let_with_uses(src_local, 2)
            && tail_to_chain.get(&src_local).is_some_and(|&(_, u)| u == 2)
        {
            tail_to_chain.remove(&src_local).map(|(cid, _)| cid)
        } else {
            None
        };
        let op_count = body_ops.len();
        if let Some(cid) = linked_chain {
            let chain = &mut chains[cid];
            chain.total_ops += op_count;
            chain.has_conditional = true;
            let incoming_aliases = std::mem::take(&mut chain.pending_aliases);
            chain.sites.push(CondEditSite {
                pos: binding_count,
                bound_local: None,
                guard: Some(guard),
                ops: body_ops,
                incoming_aliases,
            });
        } else {
            chains.push(DraftChain {
                base_expr: pass_expr,
                base_is_cond_start: true,
                sites: vec![CondEditSite {
                    pos: binding_count,
                    bound_local: None,
                    guard: Some(guard),
                    ops: body_ops,
                    incoming_aliases: Vec::new(),
                }],
                pending_aliases: Vec::new(),
                total_ops: op_count,
                has_conditional: true,
            });
        }
    }

    // Keep only chains with at least 2 total ops and at least 1 conditional site.
    let mut accepted: Vec<CondEditChain> = Vec::new();
    let mut absorbed_bindings = vec![false; binding_count];
    for chain in chains {
        if chain.total_ops < 2 || !chain.has_conditional {
            continue;
        }
        // Absorb the initial `t0 = init` binding of `cond->` into the chain's
        // state variable when `t0` is bound in this `let` and exclusively used
        // by `sites[0]`.
        let mut base_expr = chain.base_expr;
        let mut absorbed_base_binding = None;
        if let ExprKind::Local(base_local) = program.exprs[chain.base_expr.0].kind
            && let Some(&b_idx) = local_to_binding.get(&base_local)
            && !claimed_binding[b_idx]
            && !absorbed_bindings[b_idx]
        {
            let expected_uses = if chain.base_is_cond_start { 2 } else { 1 };
            let init_expr = bindings[b_idx].1;
            if index.is_fresh_let_with_uses(base_local, expected_uses)
                && !matches!(
                    program.exprs[init_expr.0].kind,
                    ExprKind::Fn { .. }
                        | ExprKind::Let { .. }
                        | ExprKind::LetFn { .. }
                        | ExprKind::Loop { .. }
                        | ExprKind::Try { .. }
                        | ExprKind::Throw(_)
                        | ExprKind::Case { .. }
                        | ExprKind::Binding { .. }
                        | ExprKind::WithOutStr(_)
                )
            {
                absorbed_bindings[b_idx] = true;
                absorbed_base_binding = Some(b_idx);
                base_expr = init_expr;
            }
        }
        accepted.push(CondEditChain {
            base_expr,
            absorbed_base_binding,
            sites: chain.sites,
        });
    }

    if accepted.is_empty() {
        None
    } else {
        Some(CondEditPlan { chains: accepted })
    }
}

/// Analyze `program` for eligible conditional flat map edit chains (`cond->`).
pub(crate) fn analyze(program: &Program, facts: &ProgramFacts) -> HashMap<ExprId, CondEditPlan> {
    let mut plans = HashMap::new();
    if !facts.core_protocols_intact()
        || !facts.core_slots_runtime_only()
        || facts.equiv_by_name()
        || facts.has_dynamic_eval()
    {
        return plans;
    }
    let allowed = AllowedOps::from_facts(facts);
    if !allowed.any() {
        return plans;
    }
    let Some(index) = UseIndex::build(program, allowed) else {
        return plans;
    };
    for &let_id in &index.candidate_lets {
        if let Some(plan) = plan_let(program, &index, let_id, allowed) {
            plans.insert(let_id, plan);
        }
    }
    plans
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

    fn emit_advanced_terse(source: &str) -> String {
        let mut host = MacroHost::new();
        let forms = parse(source).unwrap_or_else(|e| panic!("parse failed: {e:?}"));
        let program = analyze_with_macros(source, &forms, &mut host)
            .unwrap_or_else(|e| panic!("analyze failed: {e:?}"));
        prepare_application(
            &program,
            ApplicationOptions::new(OptimizationLevel::Advanced),
        )
        .emit_js()
    }

    #[test]
    fn cond_thread_mixed_fuses_without_duplicating_operands() {
        let js = emit_advanced_readable(
            r#"(defn edit [m p1 p2 p3 x]
                 (cond-> m
                   true (assoc :c x)
                   p1 (assoc :d (+ x 1))
                   p2 (update :c + 2)
                   p3 (dissoc :a)))
               [(edit {:a 1} true true true 5) (edit {:a 2} false false false 9)]"#,
        );
        assert!(
            js.contains("rt$condAssocOwn("),
            "expected condAssocOwn:\n{js}"
        );
        assert!(
            js.contains("rt$condDissocOwn("),
            "expected condDissocOwn:\n{js}"
        );
        assert!(
            js.contains("rt$condMapElig("),
            "expected condMapElig:\n{js}"
        );
        assert!(
            !js.contains("function update("),
            "fused update should not pull full runtime update:\n{js}"
        );
    }

    #[test]
    fn program_without_cond_edits_slices_out_cond_helpers() {
        let js = emit_advanced_readable(
            r#"(defn f [m x]
                 (-> m (assoc :a x) (assoc :b (+ x 1)) (dissoc :c)))
               [(f {:c 1} 2) (f {:c 3} 4)]"#,
        );
        assert!(
            !js.contains("condAssocOwn"),
            "unexpected condAssocOwn:\n{js}"
        );
        assert!(
            !js.contains("condDissocOwn"),
            "unexpected condDissocOwn:\n{js}"
        );
        assert!(!js.contains("condMapElig"), "unexpected condMapElig:\n{js}");
    }

    #[test]
    fn assoc_only_cond_thread_slices_out_dissoc_helper() {
        let js = emit_advanced_readable(
            r#"(defn f [m p1 p2 x]
                 (cond-> m
                   p1 (assoc :a x)
                   p2 (assoc :b (+ x 1))))
               [(f {} true true 1) (f {} false true 2)]"#,
        );
        assert!(
            js.contains("rt$condAssocOwn("),
            "expected condAssocOwn:\n{js}"
        );
        assert!(
            !js.contains("condDissocOwn"),
            "unexpected condDissocOwn:\n{js}"
        );
    }

    #[test]
    fn captured_or_escaped_intermediate_does_not_fuse_across_escape() {
        let js = emit_advanced_readable(
            r#"(defn f [m p1 p2]
                 (let [m1 (if p1 (assoc m :a 1) m)
                       snap (fn [] m1)
                       m2 (if p2 (assoc m1 :b 2) m1)]
                   [(snap) m2]))
               [(f {} true true) (f {} false false)]"#,
        );
        assert!(
            !js.contains("condAssocOwn"),
            "captured intermediate must not fuse:\n{js}"
        );
    }

    #[test]
    fn replaced_core_op_blocks_fusion_for_that_op() {
        let js = emit_advanced_readable(
            r#"(set! cljs.core/assoc (fn [m k v] m))
               (defn f [m p1 p2]
                 (cond-> m
                   p1 (assoc :a 1)
                   p2 (assoc :b 2)))
               [(f {} true true) (f {} false false)]"#,
        );
        assert!(
            !js.contains("condAssocOwn"),
            "replaced assoc must prevent fusion:\n{js}"
        );
    }

    #[test]
    fn generated_code_size_grows_linearly_with_cond_clauses() {
        let build_src = |n: usize| {
            let mut body = String::from("(defn run [m flags]\n  (cond-> m\n");
            for i in 0..n {
                body.push_str(&format!("    (aget flags {i}) (assoc :k{i} (+ {i} 1))\n"));
            }
            body.push_str("  ))\n(run {} #js [true false true false])\n");
            body
        };
        let s16 = emit_advanced_terse(&build_src(16)).len();
        let s32 = emit_advanced_terse(&build_src(32)).len();
        let s64 = emit_advanced_terse(&build_src(64)).len();
        let d1 = s32.saturating_sub(s16) as f64;
        let d2 = s64.saturating_sub(s32) as f64;
        let ratio = d2 / d1.max(1.0);
        assert!(
            ratio < 2.25,
            "generated code growth must be linear: s16={s16}, s32={s32}, s64={s64}, ratio={ratio:.2}"
        );
    }
}
