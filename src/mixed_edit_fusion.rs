//! Fuse profitable mixed `assoc`, `dissoc`, and `update` chains on statically
//! proven fresh private literal maps and `nil` (`light-cljs-1271`,
//! `collection-edit-fusion`).
//!
//! Recognizes maximal nested call chains (including those produced by `->`)
//! and adjacent single-use `let` binding chains of `assoc`, `dissoc`, and
//! `update`. Tracks the latest value of each literal scalar key in one ordered edit
//! representation in `O(total steps)` time, checking every intermediate
//! operation for array-map promotion (`> 8` entries), running updaters at
//! their exact original points with exact old values, arities, argument
//! evaluation order, and receiver semantics (`fn.call(null, ...)` for `0..=3`
//! extra args, runtime `apply` for `4+` extra args), and constructing the final
//! array map once via `ExprKind::Map` (`rt$arrayMapOfLiteral`) with zero new
//! runtime helpers.
//!
//! Safety & profitability:
//! - Guardless only: never emits speculative runtime probes on unknown or
//!   escaped receivers.
//! - Uses the same constant-pool alias checks as `assoc_in_fusion`: empty `{}`
//!   reads shared `PersistentArrayMap.EMPTY` and is never eligible; non-empty
//!   `ExprKind::Map` literals must have a unique fingerprint across the whole
//!   program.
//! - Never allows constant pooling of the constructed result map so `identical?`
//!   freshness matches unfused `assoc`/`dissoc`/`update`.
//! - Skips distinct-key assoc-only chains and combinations that save zero copies.

use crate::analyzer::{
    CoreFnId, Expr, ExprContext, ExprId, ExprKind, LocalBinding, LocalId, Program, RecurTargetId,
    Span,
};
use crate::compiler_data::CompilerLiteralKind;
use crate::core_operations::Type as CoreOpType;
use crate::edit_analysis_work::{
    record_edit_copied_or_traversed, record_edit_use_lookup, record_edit_visit,
};
use crate::inference::ProgramFacts;
use crate::program_fragment::visit_children;
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

/// Borrowed, `Copy`, zero-allocation canonical scalar literal key.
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

/// Fingerprint non-empty array-map-sized `ExprKind::Map` literals that could
/// be hoisted into `ConstantPool` (all values satisfy `may_be_constant_pooled`).
/// Empty `{}` returns `None` (handled separately as never private), and maps
/// with any non-constant value return `None` because `emitter.rs` always builds
/// them fresh with `arrayMapOfLiteral` rather than pooling them.
fn map_literal_fingerprint(program: &Program, kind: &ExprKind) -> Option<u64> {
    let ExprKind::Map(items) = kind else {
        return None;
    };
    if items.is_empty() || items.len() > 16 || items.len() % 2 != 0 {
        return None;
    }
    if !items
        .as_chunks::<2>()
        .0
        .iter()
        .all(|&[_, val]| may_be_constant_pooled(program, val, 4))
    {
        return None;
    }
    let mut hash = DefaultHasher::new();
    record_edit_copied_or_traversed(items.len());
    for &item in items {
        extract_path_key(program, item).hash(&mut hash);
    }
    Some(hash.finish())
}

#[inline]
fn is_map_edit_call(program: &Program, id: ExprId) -> bool {
    let ExprKind::Call { callee, args } = &program.exprs[id.0].kind else {
        return false;
    };
    match program.exprs[callee.0].kind {
        ExprKind::CoreFn(CoreFnId::Assoc) => args.len() >= 3 && args.len() % 2 == 1,
        ExprKind::CoreFn(CoreFnId::Dissoc) => args.len() >= 2,
        ExprKind::CoreFn(CoreFnId::Update) => args.len() >= 3,
        _ => false,
    }
}

/// Single-pass linear index over reachable expressions and locals.
struct ProgramIndex {
    exposed_maps: HashSet<u64>,
    local_uses: Vec<u32>,
    local_mutated: Vec<bool>,
    local_same_frame_use: Vec<bool>,
    local_inits: Vec<Option<ExprId>>,
    numeric_locals: Vec<bool>,
    shared: Vec<bool>,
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
            shared: Vec<bool>,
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
            // emitted directly by `emitter.rs` even without an `ExprKind::Local`
            // in any method body. Count every capture as a cross-frame use so
            // captured chain intermediates and bases are never eliminated.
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
                } else {
                    self.shared[child.0] = true;
                    if let ExprKind::Local(local) = self.program.exprs[child.0].kind {
                        self.record_use(local, child_frame);
                    }
                }
            }
        }

        let mut walk = UseWalk {
            program,
            visited: vec![false; expr_len],
            shared: vec![false; expr_len],
            stack: vec![(program.root, 0u32)],
            local_uses: vec![0u32; local_len],
            local_def_frame: vec![u32::MAX; local_len],
            local_same_frame_use: vec![true; local_len],
        };
        let mut local_inits = vec![None; local_len];
        let mut loop_bindings: Vec<(RecurTargetId, ExprId)> = Vec::new();
        let mut recur_exprs: HashMap<RecurTargetId, Vec<ExprId>> = HashMap::new();

        let mut seen_maps = HashSet::new();
        let mut exposed_maps = HashSet::new();
        let mut candidate_bases = Vec::new();
        let mut next_frame = 1u32;

        while let Some((id, frame)) = walk.stack.pop() {
            if std::mem::replace(&mut walk.visited[id.0], true) {
                walk.shared[id.0] = true;
                if let ExprKind::Local(local) = program.exprs[id.0].kind {
                    walk.record_use(local, frame);
                }
                continue;
            }
            record_edit_visit(1);
            let kind = &program.exprs[id.0].kind;
            if let ExprKind::Call { args, .. } = kind
                && is_map_edit_call(program, id)
                && !is_map_edit_call(program, args[0])
            {
                candidate_bases.push(args[0]);
            }
            if let Some(key) = map_literal_fingerprint(program, kind)
                && !seen_maps.insert(key)
            {
                exposed_maps.insert(key);
            }
            match kind {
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
                other => {
                    visit_children(other, |child| {
                        walk.push_child(child, frame);
                    });
                }
            }
        }

        let local_uses = walk.local_uses;
        let local_same_frame_use = walk.local_same_frame_use;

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
            shared: walk.shared,
            exposed_maps,
            local_uses,
            local_mutated,
            local_same_frame_use,
            local_inits,
            numeric_locals,
        };

        // Fast exit: skip the rewrite walk when every edit chain starts at an
        // unknown/external receiver.
        let any_eligible_base = candidate_bases.into_iter().any(|base| {
            !matches!(
                inspect_base(program, facts, &index, base, true),
                BaseProvenance::Unknown
            )
        });
        any_eligible_base.then_some(index)
    }

    fn is_private_map_literal(&self, program: &Program, id: ExprId) -> bool {
        let ExprKind::Map(items) = &program.exprs[id.0].kind else {
            return false;
        };
        if items.is_empty() || items.len() > 16 || items.len() % 2 != 0 {
            return false;
        }
        match map_literal_fingerprint(program, &program.exprs[id.0].kind) {
            None => true,
            Some(key) => !self.exposed_maps.contains(&key),
        }
    }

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

/// Conservative check for whether `emitter.rs` (`ConstantPool`) could hoist
/// `id` into the constant pool. `Local` and `Call` always return `false`.
fn may_be_constant_pooled(program: &Program, id: ExprId, depth: u8) -> bool {
    match &program.exprs[id.0].kind {
        ExprKind::Nil
        | ExprKind::Bool(_)
        | ExprKind::Number(_)
        | ExprKind::String(_)
        | ExprKind::Keyword(_)
        | ExprKind::Symbol(_) => true,
        ExprKind::Vector(items)
        | ExprKind::List(items)
        | ExprKind::Map(items)
        | ExprKind::Set(items)
        | ExprKind::LiteralMap(items)
        | ExprKind::LiteralSet(items) => {
            depth == 0
                || items
                    .iter()
                    .all(|&item| may_be_constant_pooled(program, item, depth - 1))
        }
        ExprKind::WithMeta { value, metadata } => {
            depth == 0
                || (may_be_constant_pooled(program, *value, depth - 1)
                    && may_be_constant_pooled(program, *metadata, depth - 1))
        }
        ExprKind::ReaderLiteral { items, .. } => {
            depth == 0
                || items
                    .iter()
                    .all(|&item| may_be_constant_pooled(program, item, depth - 1))
        }
        _ => false,
    }
}

/// Provenance of a fresh private base expression for mixed map edit fusion.
enum BaseProvenance<'a> {
    Nil,
    ArrayMap {
        entries: Vec<(PathKey<'a>, ExprId, ExprId)>,
        may_be_pooled: bool,
        /// Optional `(meta_expr, is_reader_with_meta)` from at most one
        /// unreplaced `with-meta` wrapper around the base map.
        meta: Option<(ExprId, bool)>,
    },
    Unknown,
}

impl<'a> BaseProvenance<'a> {
    fn is_all_pure(&self, program: &Program, facts: &ProgramFacts, index: &ProgramIndex) -> bool {
        match self {
            BaseProvenance::Nil => true,
            BaseProvenance::ArrayMap { entries, meta, .. } => {
                entries
                    .iter()
                    .all(|&(_, _, val_expr)| is_pure_value_expr(program, facts, index, val_expr, 4))
                    && meta.is_none_or(|(m, _)| is_pure_value_expr(program, facts, index, m, 4))
            }
            BaseProvenance::Unknown => false,
        }
    }

    /// Estimated runtime map/copy allocations for evaluating the base itself.
    fn base_allocs(&self, program: &Program) -> usize {
        match self {
            BaseProvenance::Nil => 0,
            BaseProvenance::ArrayMap {
                entries,
                may_be_pooled,
                meta,
            } => {
                let map_pooled = *may_be_pooled
                    && entries
                        .iter()
                        .all(|&(_, _, v)| may_be_constant_pooled(program, v, 4));
                match meta {
                    None => usize::from(!map_pooled),
                    Some((m, is_reader)) => {
                        if matches!(program.exprs[m.0].kind, ExprKind::Nil) {
                            usize::from(!map_pooled)
                        } else if *is_reader && map_pooled && may_be_constant_pooled(program, *m, 4)
                        {
                            0
                        } else {
                            usize::from(!map_pooled) + 1
                        }
                    }
                }
            }
            BaseProvenance::Unknown => 0,
        }
    }
}

/// Inspect `id` for fresh private map/nil provenance. When `follow_local` is
/// true, follows a single fresh same-frame single-use `let` local (used for
/// the quick eligibility scan in `ProgramIndex::build`).
fn inspect_base<'a>(
    program: &'a Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    mut id: ExprId,
    follow_local: bool,
) -> BaseProvenance<'a> {
    let mut meta: Option<(ExprId, bool)> = None;
    let mut followed_local = false;

    for _ in 0..4 {
        match &program.exprs[id.0].kind {
            ExprKind::Nil => {
                return if meta.is_some() {
                    BaseProvenance::Unknown
                } else {
                    BaseProvenance::Nil
                };
            }
            ExprKind::Map(items) if index.is_private_map_literal(program, id) => {
                if items.len() % 2 != 0 || items.len() > 16 {
                    return BaseProvenance::Unknown;
                }
                let entry_count = items.len() / 2;
                record_edit_copied_or_traversed(entry_count);
                let mut entries: Vec<(PathKey<'a>, ExprId, ExprId)> =
                    Vec::with_capacity(entry_count);
                for &[key_expr, val_expr] in items.as_chunks::<2>().0 {
                    let Some(key) = extract_path_key(program, key_expr) else {
                        return BaseProvenance::Unknown;
                    };
                    if entries.iter().any(|&(k, _, _)| k == key) {
                        return BaseProvenance::Unknown;
                    }
                    entries.push((key, key_expr, val_expr));
                }
                return BaseProvenance::ArrayMap {
                    entries,
                    may_be_pooled: true,
                    meta,
                };
            }
            ExprKind::WithMeta { value, metadata }
                if meta.is_none() && !facts.replaced(CoreFnId::WithMeta) =>
            {
                meta = Some((*metadata, true));
                id = *value;
            }
            ExprKind::Call { callee, args } => match program.exprs[callee.0].kind {
                ExprKind::CoreFn(CoreFnId::WithMeta)
                    if meta.is_none() && args.len() == 2 && !facts.replaced(CoreFnId::WithMeta) =>
                {
                    meta = Some((args[1], false));
                    id = args[0];
                }
                ExprKind::CoreFn(CoreFnId::ArrayMap)
                    if !facts.replaced(CoreFnId::ArrayMap)
                        && args.len() % 2 == 0
                        && args.len() <= 16 =>
                {
                    let entry_count = args.len() / 2;
                    record_edit_copied_or_traversed(entry_count);
                    let mut entries: Vec<(PathKey<'a>, ExprId, ExprId)> =
                        Vec::with_capacity(entry_count);
                    for &[key_expr, val_expr] in args.as_chunks::<2>().0 {
                        let Some(key) = extract_path_key(program, key_expr) else {
                            return BaseProvenance::Unknown;
                        };
                        if entries.iter().any(|&(k, _, _)| k == key) {
                            return BaseProvenance::Unknown;
                        }
                        entries.push((key, key_expr, val_expr));
                    }
                    return BaseProvenance::ArrayMap {
                        entries,
                        may_be_pooled: false,
                        meta,
                    };
                }
                _ => return BaseProvenance::Unknown,
            },
            ExprKind::Local(local) if follow_local && !followed_local && meta.is_none() => {
                if !index.is_fresh_single_use_let(*local) {
                    return BaseProvenance::Unknown;
                }
                let Some(init) = index.local_inits.get(local.0).copied().flatten() else {
                    return BaseProvenance::Unknown;
                };
                followed_local = true;
                id = init;
            }
            ExprKind::Do(items) if items.len() == 1 => {
                id = items[0];
            }
            _ => return BaseProvenance::Unknown,
        }
    }
    BaseProvenance::Unknown
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepKind {
    Assoc,
    Dissoc,
    Update,
}

struct EditStep {
    call_id: ExprId,
    kind: StepKind,
    /// Original arguments after `args[0]` (the target map).
    rest_args: Vec<ExprId>,
}

/// Unwind maximal nested `assoc` / `dissoc` / `update` calls into
/// `(base_expr, steps)` in inner-to-outer (source) evaluation order.
fn unwind_nested_edits(program: &Program, id: ExprId) -> Option<(ExprId, Vec<EditStep>)> {
    if !is_map_edit_call(program, id) {
        return None;
    }
    let mut steps = Vec::new();
    let mut cur = id;
    while let ExprKind::Call { callee, args } = &program.exprs[cur.0].kind {
        let kind = match program.exprs[callee.0].kind {
            ExprKind::CoreFn(CoreFnId::Assoc) if args.len() >= 3 && args.len() % 2 == 1 => {
                StepKind::Assoc
            }
            ExprKind::CoreFn(CoreFnId::Dissoc) if args.len() >= 2 => StepKind::Dissoc,
            ExprKind::CoreFn(CoreFnId::Update) if args.len() >= 3 => StepKind::Update,
            _ => break,
        };
        steps.push(EditStep {
            call_id: cur,
            kind,
            rest_args: args[1..].to_vec(),
        });
        cur = args[0];
    }
    steps.reverse();
    record_edit_copied_or_traversed(steps.len());
    Some((cur, steps))
}

#[derive(Clone, Copy)]
enum SimVal {
    Base(usize),
    StepAssoc { step_idx: usize, pair_idx: usize },
    StepUpdate { step_idx: usize },
}

#[derive(Clone, Copy)]
struct SimEntry<'a> {
    key: PathKey<'a>,
    key_expr: ExprId,
    val: SimVal,
}

#[derive(Clone)]
enum SimMapState<'a> {
    Nil,
    ArrayMap(Vec<SimEntry<'a>>),
}

/// Lifetime-free lowering plan extracted while borrowing `&Program`.
struct ChainPlan {
    base_is_nil: bool,
    base_entries: Vec<(ExprId, ExprId)>,
    /// Whether each base entry is read by an `update` or retained in the final map.
    base_entry_used: Vec<bool>,
    base_meta: Option<ExprId>,
    prefix_len: usize,
    /// For each `Update` step in `0..prefix_len`, where its `old` value comes from.
    update_old_source: Vec<Option<SimVal>>,
    final_is_nil: bool,
    /// Final ordered `(key_expr, value_source)` pairs when `!final_is_nil`.
    final_entries: Vec<(ExprId, SimVal)>,
}

/// Plan the maximal safe, profitable prefix of `steps` on
/// `base_expr` (inline or absorbed local init).
fn plan_chain(
    program: &Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    base_expr: ExprId,
    steps: &[EditStep],
) -> Option<ChainPlan> {
    if steps.len() < 2 {
        return None;
    }

    let base_prov = inspect_base(program, facts, index, base_expr, false);
    let base_allocs = base_prov.base_allocs(program);
    let (base_is_nil, base_entries_with_key, base_meta) = match base_prov {
        BaseProvenance::Nil => (true, Vec::new(), None),
        BaseProvenance::ArrayMap { entries, meta, .. } => {
            let meta_expr = meta.map(|(m, _)| m);
            (false, entries, meta_expr)
        }
        BaseProvenance::Unknown => return None,
    };

    let mut state = if base_is_nil {
        SimMapState::Nil
    } else {
        let entries = base_entries_with_key
            .iter()
            .enumerate()
            .map(|(idx, &(key, key_expr, _))| SimEntry {
                key,
                key_expr,
                val: SimVal::Base(idx),
            })
            .collect();
        SimMapState::ArrayMap(entries)
    };

    let mut update_old_source: Vec<Option<SimVal>> = Vec::new();
    let mut prefix_len = 0usize;
    let mut distinct_assocs_only = true;
    let mut unfused_edit_allocs = 0usize;

    for (step_idx, step) in steps.iter().enumerate() {
        // Commit only complete calls. A late dynamic key or promotion in a
        // variadic call must leave all its operands and dispatch intact.
        // The snapshot holds at most eight entries, regardless of chain length.
        let mut next_state = state.clone();
        let mut step_allocs = 0usize;
        let mut step_update_old = None;
        let mut repeated_assoc = false;
        let mut step_ok = true;

        match step.kind {
            StepKind::Assoc => {
                let pair_count = step.rest_args.len() / 2;
                record_edit_copied_or_traversed(pair_count);
                for (pair_idx, &[key_expr, _]) in
                    step.rest_args.as_chunks::<2>().0.iter().enumerate()
                {
                    let Some(key) = extract_path_key(program, key_expr) else {
                        step_ok = false;
                        break;
                    };
                    step_allocs += 1;
                    let sim_val = SimVal::StepAssoc { step_idx, pair_idx };
                    match &mut next_state {
                        SimMapState::Nil => {
                            next_state = SimMapState::ArrayMap(vec![SimEntry {
                                key,
                                key_expr,
                                val: sim_val,
                            }]);
                        }
                        SimMapState::ArrayMap(entries) => {
                            if let Some(pos) = entries.iter().position(|e| e.key == key) {
                                repeated_assoc |=
                                    matches!(entries[pos].val, SimVal::StepAssoc { .. });
                                entries[pos].val = sim_val;
                            } else if entries.len() >= 8 {
                                // Crossing 8 entries promotes to PersistentHashMap.
                                step_ok = false;
                                break;
                            } else {
                                entries.push(SimEntry {
                                    key,
                                    key_expr,
                                    val: sim_val,
                                });
                            }
                        }
                    }
                }
            }
            StepKind::Dissoc => {
                record_edit_copied_or_traversed(step.rest_args.len());
                for &key_expr in &step.rest_args {
                    let Some(key) = extract_path_key(program, key_expr) else {
                        step_ok = false;
                        break;
                    };
                    match &mut next_state {
                        SimMapState::Nil => {
                            // `dissoc` on `nil` stays `nil` with zero copies.
                        }
                        SimMapState::ArrayMap(entries) => {
                            step_allocs += 1;
                            if let Some(pos) = entries.iter().position(|e| e.key == key) {
                                entries.remove(pos);
                            }
                        }
                    }
                }
            }
            StepKind::Update => {
                record_edit_copied_or_traversed(1);
                let key_expr = step.rest_args[0];
                let extra_count = step.rest_args.len() - 2;
                if extra_count >= 4
                    && (facts.replaced(CoreFnId::Apply) || facts.replaced(CoreFnId::ArraySeq))
                {
                    step_ok = false;
                } else if let Some(key) = extract_path_key(program, key_expr) {
                    step_allocs += 1;
                    let sim_val = SimVal::StepUpdate { step_idx };
                    match &mut next_state {
                        SimMapState::Nil => {
                            next_state = SimMapState::ArrayMap(vec![SimEntry {
                                key,
                                key_expr,
                                val: sim_val,
                            }]);
                        }
                        SimMapState::ArrayMap(entries) => {
                            if let Some(pos) = entries.iter().position(|e| e.key == key) {
                                // Save the producer, never its expression. Lowering runs every
                                // updater once, even if a later edit discards its result.
                                step_update_old = Some(entries[pos].val);
                                entries[pos].val = sim_val;
                            } else if entries.len() >= 8 {
                                // Absent-key `update` on an 8-entry array map promotes.
                                step_ok = false;
                            } else {
                                entries.push(SimEntry {
                                    key,
                                    key_expr,
                                    val: sim_val,
                                });
                            }
                        }
                    }
                } else {
                    step_ok = false;
                }
            }
        }

        if !step_ok {
            break;
        }

        state = next_state;
        unfused_edit_allocs += step_allocs;
        prefix_len = step_idx + 1;
        distinct_assocs_only &= step.kind == StepKind::Assoc && !repeated_assoc;
        update_old_source.push(step_update_old);
    }

    if prefix_len < 2 || distinct_assocs_only {
        return None;
    }

    let final_is_nil = matches!(state, SimMapState::Nil);
    let final_empty_map = matches!(&state, SimMapState::ArrayMap(entries) if entries.is_empty());
    if final_empty_map && facts.replaced(CoreFnId::ArrayMap) {
        return None;
    }

    let effective_meta = base_meta.filter(|&m| !matches!(program.exprs[m.0].kind, ExprKind::Nil));
    let fused_allocs = if final_is_nil {
        0
    } else if effective_meta.is_some() {
        2
    } else {
        1
    };
    let unfused_allocs = base_allocs + unfused_edit_allocs;
    if unfused_allocs <= fused_allocs {
        return None;
    }

    let mut base_entry_used = vec![false; base_entries_with_key.len()];
    for src in update_old_source.iter().flatten() {
        if let SimVal::Base(idx) = *src {
            base_entry_used[idx] = true;
        }
    }

    let final_entries = match state {
        SimMapState::Nil => Vec::new(),
        SimMapState::ArrayMap(entries) => entries
            .into_iter()
            .map(|e| {
                if let SimVal::Base(i) = e.val {
                    base_entry_used[i] = true;
                }
                (e.key_expr, e.val)
            })
            .collect(),
    };

    let base_entries = base_entries_with_key
        .into_iter()
        .map(|(_, k, v)| (k, v))
        .collect();

    Some(ChainPlan {
        base_is_nil,
        base_entries,
        base_entry_used,
        base_meta,
        prefix_len,
        update_old_source,
        final_is_nil,
        final_entries,
    })
}

#[derive(Clone, Copy)]
enum ValHandle {
    Nil,
    Local(LocalId),
    Trivial(ExprId),
}

struct Builder<'a> {
    program: &'a mut Program,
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

    fn handle_to_expr(&mut self, handle: ValHandle) -> ExprId {
        match handle {
            ValHandle::Nil => self.push_val(ExprKind::Nil),
            ValHandle::Local(l) => self.local_ref(l),
            ValHandle::Trivial(id) => self.clone_simple(id),
        }
    }
}

fn is_guaranteed_non_null_pure_callee(program: &Program, facts: &ProgramFacts, id: ExprId) -> bool {
    match program.exprs[id.0].kind {
        ExprKind::CoreFn(core) => core.operation().value == CoreOpType::FN && !facts.replaced(core),
        ExprKind::Keyword(_) | ExprKind::Fn { .. } => true,
        _ => false,
    }
}

fn lower_plan(
    program: &mut Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    steps: &[EditStep],
    plan: &ChainPlan,
    anchor_expr: ExprId,
) -> ExprId {
    let (span, source_index, compile_half) = {
        let expr = &program.exprs[anchor_expr.0];
        (expr.span.clone(), expr.source_index, expr.compile_half)
    };

    // A run of unary updates on one key needs only a sequence of calls
    // and the final map. Even an unescaped inc inherits Function.prototype.call,
    // which coercing the previous value can replace. Bind each result before
    // looking up the next .call (nesting the calls would reverse the lookups).
    //
    // Reuse the discarded update calls, callees and redundant keys so dense
    // inputs don't grow the expression arena and all its side tables. Leave
    // shared nodes alone, including any shared by earlier optimizations.
    if plan.prefix_len == steps.len()
        && plan.base_meta.is_none()
        && plan.base_entries.iter().all(|&(_, v)| is_trivial_operand(program, index, v))
        && steps.iter().enumerate().all(|(i, step)| {
            step.kind == StepKind::Update
                && step.rest_args.len() == 2
                && !index.shared[step.call_id.0]
                && matches!(program.exprs[step.call_id.0].kind, ExprKind::Call { callee, .. } if !index.shared[callee.0])
                && (i == 0 || (!index.shared[step.rest_args[0].0] &&
                    matches!(plan.update_old_source[i],
                    Some(SimVal::StepUpdate { step_idx }) if step_idx + 1 == i)))
        })
    {
        let mut b = Builder { program, span, source_index, compile_half };
        let nil = steps[1].rest_args[0];
        b.program.exprs[nil.0].kind = ExprKind::Nil;
        let mut value = match plan.update_old_source[0] {
            Some(SimVal::Base(i)) => plan.base_entries[i].1,
            None => nil,
            _ => unreachable!(),
        };
        let mut bindings = Vec::with_capacity(steps.len() - 1);
        for (i, step) in steps.iter().enumerate() {
            let ExprKind::Call { callee, .. } = b.program.exprs[step.call_id.0].kind else { unreachable!() };
            let call = ExprKind::MethodCall {
                receiver: step.rest_args[1],
                method: "call".to_owned(),
                args: vec![nil, value],
            };
            if i + 1 == steps.len() {
                b.program.exprs[callee.0].kind = call;
                value = callee;
            } else {
                b.program.exprs[step.call_id.0].kind = call;
                let local = b.push_local("me_u");
                bindings.push((local, step.call_id));
                b.program.exprs[callee.0].kind = ExprKind::Local(local);
                value = callee;
            }
        }
        let mut items = Vec::with_capacity(2 * plan.final_entries.len());
        for &(key, source) in &plan.final_entries {
            items.push(key);
            items.push(match source {
                SimVal::Base(i) => plan.base_entries[i].1,
                SimVal::StepUpdate { .. } => value,
                SimVal::StepAssoc { .. } => unreachable!(),
            });
        }
        let body = if steps.len() > 2 {
            let id = steps[2].rest_args[0];
            b.program.exprs[id.0].kind = ExprKind::Map(items);
            id
        } else {
            b.push_val(ExprKind::Map(items))
        };
        b.program.exprs[anchor_expr.0].kind = ExprKind::Let { bindings, body };
        return anchor_expr;
    }

    // Precompute purity/triviality flags while borrowing `&Program`.
    let base_val_trivial: Vec<bool> = plan
        .base_entries
        .iter()
        .map(|&(_, v)| is_trivial_operand(program, index, v))
        .collect();
    let base_val_pure: Vec<bool> = plan
        .base_entries
        .iter()
        .map(|&(_, v)| is_pure_value_expr(program, facts, index, v, 4))
        .collect();
    let meta_info = plan.base_meta.map(|m| {
        (
            m,
            matches!(program.exprs[m.0].kind, ExprKind::Nil),
            is_trivial_operand(program, index, m),
            is_pure_value_expr(program, facts, index, m, 4),
        )
    });

    enum StepLoweringInfo {
        Assoc(Vec<(ExprId, bool)>),
        Dissoc,
        UpdateDirect {
            fn_expr: ExprId,
            bind_fn: bool,
            extra: Vec<(ExprId, bool)>,
        },
        UpdateApply {
            fn_expr: ExprId,
            extra: Vec<ExprId>,
        },
    }

    let mut step_infos = Vec::with_capacity(plan.prefix_len);
    for step in &steps[..plan.prefix_len] {
        match step.kind {
            StepKind::Assoc => {
                let vals = step
                    .rest_args
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|&[_, val_expr]| (val_expr, is_trivial_operand(program, index, val_expr)))
                    .collect();
                step_infos.push(StepLoweringInfo::Assoc(vals));
            }
            StepKind::Dissoc => step_infos.push(StepLoweringInfo::Dissoc),
            StepKind::Update => {
                let fn_expr = step.rest_args[1];
                let extra_args = &step.rest_args[2..];
                if extra_args.len() >= 4 {
                    step_infos.push(StepLoweringInfo::UpdateApply {
                        fn_expr,
                        extra: extra_args.to_vec(),
                    });
                } else {
                    let any_extra_impure = extra_args
                        .iter()
                        .any(|&arg| !is_pure_value_expr(program, facts, index, arg, 4));
                    let fn_safe_inline =
                        is_guaranteed_non_null_pure_callee(program, facts, fn_expr);
                    let bind_fn = any_extra_impure && !fn_safe_inline;
                    let extra = extra_args
                        .iter()
                        .map(|&arg| {
                            let bind_arg =
                                any_extra_impure && !is_trivial_operand(program, index, arg);
                            (arg, bind_arg)
                        })
                        .collect();
                    step_infos.push(StepLoweringInfo::UpdateDirect {
                        fn_expr,
                        bind_fn,
                        extra,
                    });
                }
            }
        }
    }

    let mut b = Builder {
        program,
        span,
        source_index,
        compile_half,
    };

    let mut outer_bindings: Vec<(LocalId, ExprId)> = Vec::new();

    // 1. Evaluate base map entry values in exact source order.
    let mut base_handles: Vec<ValHandle> = Vec::with_capacity(plan.base_entries.len());
    if !plan.base_is_nil {
        for (i, &(_, val_expr)) in plan.base_entries.iter().enumerate() {
            if !plan.base_entry_used[i] && base_val_pure[i] {
                base_handles.push(ValHandle::Nil);
            } else if base_val_trivial[i] {
                base_handles.push(ValHandle::Trivial(val_expr));
            } else {
                let loc = b.push_local("me_b");
                outer_bindings.push((loc, val_expr));
                base_handles.push(ValHandle::Local(loc));
            }
        }
    }

    // 2. Evaluate base metadata expression right after base values, before edits.
    let meta_handle = match meta_info {
        None => None,
        Some((_, true, _, _)) => None,
        Some((m_expr, false, is_triv, _is_pure)) => {
            if is_triv {
                Some(ValHandle::Trivial(m_expr))
            } else {
                let loc = b.push_local("me_meta");
                outer_bindings.push((loc, m_expr));
                Some(ValHandle::Local(loc))
            }
        }
    };

    // 3. Evaluate each fused edit step in exact source order.
    let mut assoc_handles: Vec<Vec<ValHandle>> = vec![Vec::new(); plan.prefix_len];
    let mut update_handles: Vec<Option<ValHandle>> = vec![None; plan.prefix_len];

    let resolve_source = |src: &SimVal,
                          base_handles: &[ValHandle],
                          assoc_handles: &[Vec<ValHandle>],
                          update_handles: &[Option<ValHandle>]|
     -> ValHandle {
        match *src {
            SimVal::Base(idx) => base_handles[idx],
            SimVal::StepAssoc { step_idx, pair_idx } => assoc_handles[step_idx][pair_idx],
            SimVal::StepUpdate { step_idx } => {
                update_handles[step_idx].expect("prior update handle")
            }
        }
    };

    for (step_idx, info) in step_infos.into_iter().enumerate() {
        match info {
            StepLoweringInfo::Assoc(vals) => {
                let mut handles = Vec::with_capacity(vals.len());
                for (val_expr, is_triv) in vals {
                    if is_triv {
                        handles.push(ValHandle::Trivial(val_expr));
                    } else {
                        let loc = b.push_local("me_v");
                        outer_bindings.push((loc, val_expr));
                        handles.push(ValHandle::Local(loc));
                    }
                }
                assoc_handles[step_idx] = handles;
            }
            StepLoweringInfo::Dissoc => {}
            StepLoweringInfo::UpdateDirect {
                fn_expr,
                bind_fn,
                extra,
            } => {
                let callee = if bind_fn {
                    let f_loc = b.push_local("me_fn");
                    outer_bindings.push((f_loc, fn_expr));
                    b.local_ref(f_loc)
                } else {
                    fn_expr
                };
                let old_handle = plan.update_old_source[step_idx]
                    .as_ref()
                    .map_or(ValHandle::Nil, |src| {
                        resolve_source(src, &base_handles, &assoc_handles, &update_handles)
                    });
                let old_expr = b.handle_to_expr(old_handle);

                let mut call_args = Vec::with_capacity(2 + extra.len());
                call_args.push(b.push_val(ExprKind::Nil));
                call_args.push(old_expr);
                for (arg_expr, bind_arg) in extra {
                    if bind_arg {
                        let a_loc = b.push_local("me_a");
                        outer_bindings.push((a_loc, arg_expr));
                        call_args.push(b.local_ref(a_loc));
                    } else {
                        call_args.push(arg_expr);
                    }
                }
                let call = b.push_val(ExprKind::MethodCall {
                    receiver: callee,
                    method: "call".to_owned(),
                    args: call_args,
                });
                let u_loc = b.push_local("me_u");
                outer_bindings.push((u_loc, call));
                update_handles[step_idx] = Some(ValHandle::Local(u_loc));
            }
            StepLoweringInfo::UpdateApply { fn_expr, extra } => {
                let old_handle = plan.update_old_source[step_idx]
                    .as_ref()
                    .map_or(ValHandle::Nil, |src| {
                        resolve_source(src, &base_handles, &assoc_handles, &update_handles)
                    });
                let old_expr = b.handle_to_expr(old_handle);
                let tail_arr = b.push_val(ExprKind::ReaderLiteral {
                    kind: CompilerLiteralKind::JsArray,
                    items: extra[3..].to_vec(),
                    quoted: false,
                });
                let array_seq_callee = b.push_val(ExprKind::CoreFn(CoreFnId::ArraySeq));
                let tail_seq = b.push_val(ExprKind::Call {
                    callee: array_seq_callee,
                    args: vec![tail_arr],
                });
                let apply_callee = b.push_val(ExprKind::CoreFn(CoreFnId::Apply));
                let call = b.push_val(ExprKind::Call {
                    callee: apply_callee,
                    args: vec![fn_expr, old_expr, extra[0], extra[1], extra[2], tail_seq],
                });
                let u_loc = b.push_local("me_u");
                outer_bindings.push((u_loc, call));
                update_handles[step_idx] = Some(ValHandle::Local(u_loc));
            }
        }
    }

    // 4. Construct the final map once.
    let mut map_expr = if plan.final_is_nil {
        b.push_val(ExprKind::Nil)
    } else if plan.final_entries.is_empty() {
        let callee = b.push_val(ExprKind::CoreFn(CoreFnId::ArrayMap));
        b.push_val(ExprKind::Call {
            callee,
            args: Vec::new(),
        })
    } else {
        let mut items = Vec::with_capacity(plan.final_entries.len() * 2);
        let mut all_const_poolable = true;
        for &(key_expr, ref src) in &plan.final_entries {
            let key = b.clone_simple(key_expr);
            let handle = resolve_source(src, &base_handles, &assoc_handles, &update_handles);
            let val = b.handle_to_expr(handle);
            if !may_be_constant_pooled(b.program, val, 4) {
                all_const_poolable = false;
            }
            items.push(key);
            items.push(val);
        }
        // Prevent `ConstantPool` from hoisting the constructed result map so
        // `identical?` freshness always matches unfused `assoc`/`dissoc`/`update`.
        if all_const_poolable {
            let fresh_loc = b.push_local("me_fresh");
            outer_bindings.push((fresh_loc, items[1]));
            items[1] = b.local_ref(fresh_loc);
        }
        b.push_val(ExprKind::Map(items))
    };

    if let Some(mh) = meta_handle {
        let meta_val = b.handle_to_expr(mh);
        map_expr = b.push_val(ExprKind::WithMeta {
            value: map_expr,
            metadata: meta_val,
        });
    }

    // 5. Keep rejected edits in order and flat. An early dynamic key can
    // leave thousands of let bindings, far deeper than a nested call tree.
    for step in &steps[plan.prefix_len..] {
        let prior = b.push_local("me_map");
        outer_bindings.push((prior, map_expr));
        let core = match step.kind {
            StepKind::Assoc => CoreFnId::Assoc,
            StepKind::Dissoc => CoreFnId::Dissoc,
            StepKind::Update => CoreFnId::Update,
        };
        let callee = b.push_val(ExprKind::CoreFn(core));
        let mut args = Vec::with_capacity(1 + step.rest_args.len());
        args.push(b.local_ref(prior));
        args.extend_from_slice(&step.rest_args);
        map_expr = b.push_val(ExprKind::Call { callee, args });
    }

    if outer_bindings.is_empty() {
        map_expr
    } else {
        b.push_val(ExprKind::Let {
            bindings: outer_bindings,
            body: map_expr,
        })
    }
}

fn rewrite_chain(
    program: &mut Program,
    facts: &ProgramFacts,
    index: &ProgramIndex,
    base_expr: ExprId,
    steps: &[EditStep],
    anchor_expr: ExprId,
) -> Option<ExprId> {
    let plan = plan_chain(program, facts, index, base_expr, steps)?;
    Some(lower_plan(program, facts, index, steps, &plan, anchor_expr))
}

struct Rewriter<'a> {
    program: &'a mut Program,
    facts: &'a ProgramFacts,
    index: &'a ProgramIndex,
    orig_expr_len: usize,
    visited: Vec<bool>,
    rewritten_chains: usize,
}

impl<'a> Rewriter<'a> {
    fn visit(&mut self, id: ExprId) {
        if id.0 >= self.orig_expr_len || std::mem::replace(&mut self.visited[id.0], true) {
            return;
        }
        record_edit_visit(1);

        if matches!(self.program.exprs[id.0].kind, ExprKind::Let { .. }) {
            self.visit_let(id);
            return;
        }

        if let Some((base_expr, steps)) = unwind_nested_edits(self.program, id) {
            for step in &steps {
                if step.call_id.0 < self.orig_expr_len {
                    self.visited[step.call_id.0] = true;
                }
            }
            self.visit(base_expr);
            for step in &steps {
                for &arg in &step.rest_args {
                    self.visit(arg);
                }
            }
            if let Some(new_expr) =
                rewrite_chain(self.program, self.facts, self.index, base_expr, &steps, id)
            {
                let new_kind = self.program.exprs[new_expr.0].kind.clone();
                self.program.exprs[id.0].kind = new_kind;
                self.rewritten_chains += 1;
            }
            return;
        }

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

    fn resolve_absorbed_base(
        &self,
        base_expr: ExprId,
        let_pos: &HashMap<LocalId, usize>,
        new_bindings: &[(LocalId, ExprId)],
        removed: &[bool],
    ) -> (ExprId, Option<usize>) {
        let ExprKind::Local(base_local) = self.program.exprs[base_expr.0].kind else {
            return (base_expr, None);
        };
        let Some(&pos) = let_pos.get(&base_local) else {
            return (base_expr, None);
        };
        if removed[pos] || !self.index.is_fresh_single_use_let(base_local) {
            return (base_expr, None);
        }
        let init_expr = new_bindings[pos].1;
        let is_adjacent = pos + 1 == new_bindings.len();
        if is_adjacent {
            return (init_expr, Some(pos));
        }
        let prov = inspect_base(self.program, self.facts, self.index, init_expr, false);
        if prov.is_all_pure(self.program, self.facts, self.index) {
            (init_expr, Some(pos))
        } else {
            (base_expr, None)
        }
    }

    fn visit_let(&mut self, id: ExprId) {
        let has_edit = match &self.program.exprs[id.0].kind {
            ExprKind::Let { bindings, body } => {
                bindings
                    .iter()
                    .any(|&(_, init)| is_map_edit_call(self.program, init))
                    || is_map_edit_call(self.program, *body)
            }
            _ => unreachable!(),
        };
        if !has_edit {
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
        let mut removed: Vec<bool> = Vec::with_capacity(bindings.len());
        let mut let_pos: HashMap<LocalId, usize> = HashMap::with_capacity(bindings.len());
        let mut changed = false;
        let mut absorbed_body = false;
        let mut i = 0usize;

        while i < bindings.len() {
            let (first_local, first_init) = bindings[i];
            let Some((base_expr, mut steps)) = unwind_nested_edits(self.program, first_init) else {
                self.visit(first_init);
                let pos = new_bindings.len();
                new_bindings.push((first_local, first_init));
                removed.push(false);
                let_pos.insert(first_local, pos);
                i += 1;
                continue;
            };

            for step in &steps {
                if step.call_id.0 < self.orig_expr_len {
                    self.visited[step.call_id.0] = true;
                }
            }

            let mut end = i + 1;
            let mut prev_local = first_local;
            while end < bindings.len() && self.index.is_fresh_single_use_let(prev_local) {
                let (next_local, next_init) = bindings[end];
                let Some((next_base, next_steps)) = unwind_nested_edits(self.program, next_init)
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

            let mut absorbs_body_here = false;
            if end == bindings.len()
                && self.index.is_fresh_single_use_let(prev_local)
                && let Some((body_base, body_steps)) = unwind_nested_edits(self.program, body)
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
                for &arg in &step.rest_args {
                    self.visit(arg);
                }
            }

            let (actual_base, absorbed_pos) =
                self.resolve_absorbed_base(base_expr, &let_pos, &new_bindings, &removed);
            let anchor = if absorbs_body_here {
                body
            } else {
                bindings[end - 1].1
            };

            if let Some(rewritten) = rewrite_chain(
                self.program,
                self.facts,
                self.index,
                actual_base,
                &steps,
                anchor,
            ) {
                self.rewritten_chains += 1;
                changed = true;
                if let Some(pos) = absorbed_pos {
                    removed[pos] = true;
                }
                if absorbs_body_here {
                    body = rewritten;
                    absorbed_body = true;
                } else {
                    let pos = new_bindings.len();
                    new_bindings.push((prev_local, rewritten));
                    removed.push(false);
                    let_pos.insert(prev_local, pos);
                }
            } else {
                for &(l, init) in &bindings[i..end] {
                    let pos = new_bindings.len();
                    new_bindings.push((l, init));
                    removed.push(false);
                    let_pos.insert(l, pos);
                }
                if absorbs_body_here {
                    absorbed_body = true;
                }
            }

            i = end;
        }

        if !absorbed_body {
            if let Some((body_base, body_steps)) = unwind_nested_edits(self.program, body) {
                for step in &body_steps {
                    if step.call_id.0 < self.orig_expr_len {
                        self.visited[step.call_id.0] = true;
                    }
                }
                self.visit(body_base);
                for step in &body_steps {
                    for &arg in &step.rest_args {
                        self.visit(arg);
                    }
                }
                let (actual_base, absorbed_pos) =
                    self.resolve_absorbed_base(body_base, &let_pos, &new_bindings, &removed);
                if let Some(rewritten) = rewrite_chain(
                    self.program,
                    self.facts,
                    self.index,
                    actual_base,
                    &body_steps,
                    body,
                ) {
                    self.rewritten_chains += 1;
                    changed = true;
                    if let Some(pos) = absorbed_pos {
                        removed[pos] = true;
                    }
                    body = rewritten;
                }
            } else {
                self.visit(body);
            }
        }

        if changed {
            let kept_bindings: Vec<(LocalId, ExprId)> = new_bindings
                .into_iter()
                .zip(removed)
                .filter_map(|(b, rem)| (!rem).then_some(b))
                .collect();
            if kept_bindings.is_empty() {
                let body_kind = self.program.exprs[body.0].kind.clone();
                self.program.exprs[id.0].kind = body_kind;
            } else {
                self.program.exprs[id.0].kind = ExprKind::Let {
                    bindings: kept_bindings,
                    body,
                };
            }
        }
    }
}

/// Fuse profitable mixed `assoc`, `dissoc`, and `update` chains on proven fresh
/// private literals and `nil`. Returns the number of rewritten chains.
pub(crate) fn fuse_mixed_map_edits(program: &mut Program, facts: &ProgramFacts) -> usize {
    if !facts.has_map_edit_chain_candidate()
        || !facts.core_protocols_intact()
        || !facts.core_slots_runtime_only()
        || facts.equiv_by_name()
        || facts.has_dynamic_eval()
        || facts.replaced(CoreFnId::Assoc)
        || facts.replaced(CoreFnId::Dissoc)
        || facts.replaced(CoreFnId::Update)
        || facts.replaced(CoreFnId::Get)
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
        rewritten_chains: 0,
    };
    rewriter.visit(root);
    rewriter.rewritten_chains
}

#[cfg(test)]
mod tests {
    use crate::analyze;
    use crate::edit_analysis_work::{NearLinearBound, assert_near_linear_counts, measure};
    use crate::{
        ApplicationOptions, MacroHost, OptimizationLevel, analyze_with_macros, parse,
        prepare_application,
    };
    use std::fmt::Write as _;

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
    fn single_key_long_run_scales_near_linearly_and_fuses() {
        let gen_single_key = |n: usize| -> String {
            let mut s = String::from("(defn run [x]\n  (let [m0 {:a x}\n");
            for i in 0..n {
                if i % 5 == 4 {
                    let _ = writeln!(s, "        m{} (assoc m{} :a (+ x {}))", i + 1, i, i);
                } else {
                    let _ = writeln!(s, "        m{} (update m{} :a inc)", i + 1, i);
                }
            }
            let _ = writeln!(s, "        ] m{n}))\n[(run 1) (run 2)]");
            s
        };

        let mut samples = Vec::new();
        for n in [32usize, 64, 128, 256] {
            let src = gen_single_key(n);
            let tree = parse(&src).unwrap();
            let program = analyze(&src, &tree).unwrap();
            let mut options = ApplicationOptions::new(OptimizationLevel::Advanced);
            options.pseudo_names = true;
            let (prepared, report) = measure(|| prepare_application(&program, options));
            let js = prepared.emit_js();
            assert!(
                !js.contains("rt$assoc(") && !js.contains("rt$update("),
                "N={n}: expected all single-key assoc/update writes to fuse away;\ntail:\n{}",
                &js[js.len().saturating_sub(1500)..]
            );
            assert!(
                !report.edit_analysis.is_zero(),
                "N={n}: expected non-zero edit_analysis work"
            );
            samples.push((n, report.edit_analysis));
        }
        assert_near_linear_counts(
            "single_key_long_run[edit_analysis]",
            &samples,
            NearLinearBound::default(),
        );
    }

    #[test]
    fn mixed_literal_chain_constructs_final_map_directly() {
        let js = emit_advanced_readable(
            r#"(defn edit-lit [s i]
                 (-> {:a s :b (+ s 1) :c (+ s 2) :d (+ s 3)}
                     (assoc :e i)
                     (dissoc :b)
                     (update :a + i)
                     (assoc :f (+ i 1))))
               [(edit-lit 1 2) (edit-lit 3 4)]"#,
        );
        assert!(
            !js.contains("rt$assocSite(")
                && !js.contains("rt$dissocSite(")
                && !js.contains("rt$update("),
            "expected assoc/dissoc/update calls to be eliminated:\n{js}"
        );
        assert_eq!(
            count_substr(&js, "rt$arrayMapOfLiteral("),
            1,
            "expected a single direct final-map construction:\n{js}"
        );
    }

    #[test]
    fn let_chain_absorbing_private_base_eliminates_intermediate_copies() {
        let js = emit_advanced_readable(
            r#"(defn edit-let [x y]
                 (let [m0 {:a x :b y :c 3}
                       m1 (assoc m0 :d (+ x y))
                       m2 (dissoc m1 :b)
                       m3 (update m2 :a inc)]
                   m3))
               [(edit-let 1 2) (edit-let 3 4)]"#,
        );
        assert!(
            !js.contains("rt$assocSite(")
                && !js.contains("rt$dissocSite(")
                && !js.contains("rt$update("),
            "expected let chain edits to be eliminated:\n{js}"
        );
        assert_eq!(count_substr(&js, "rt$arrayMapOfLiteral("), 1);
    }

    #[test]
    fn update_with_four_extra_args_uses_runtime_apply() {
        let js = emit_advanced_readable(
            r#"(defn edit-4 [f a b c d]
                 (-> {:x 1 :y 2}
                     (dissoc :y)
                     (update :x f a b c d)))
               [(edit-4 + 1 2 3 4) (edit-4 + 5 6 7 8)]"#,
        );
        assert!(
            !js.contains("rt$update(") && !js.contains("rt$dissocSite("),
            "expected update/dissoc calls to be eliminated:\n{js}"
        );
        assert!(
            js.contains("rt$apply(") && js.contains("rt$arraySeq(["),
            "expected 4+ extra args update to invoke rt$apply with fresh arraySeq rest storage:\n{js}"
        );
        assert_eq!(count_substr(&js, "rt$arrayMapOfLiteral("), 1);
    }

    #[test]
    fn update_keyword_callee_preserves_explicit_call_dispatch() {
        let js = emit_advanced_readable(
            r#"(defn edit-kw [m]
                 (-> {:a m :drop 0}
                     (dissoc :drop)
                     (update :a :x)))
               [(edit-kw {:x 1}) (edit-kw {:x 2})]"#,
        );
        assert!(
            !js.contains("rt$update(") && !js.contains("rt$dissocSite("),
            "expected update/dissoc calls to be eliminated:\n{js}"
        );
        assert!(
            js.contains(".call(null,"),
            "expected keyword updater to preserve explicit .call(null, ...) dispatch:\n{js}"
        );
        assert_eq!(count_substr(&js, "rt$arrayMapOfLiteral("), 1);
    }

    #[test]
    fn update_js_global_callee_detaches_receiver() {
        let js = emit_advanced_readable(
            r#"(defn edit-js [x]
                 (-> {:a x :b 2}
                     (dissoc :b)
                     (update :a js/Math.abs)))
               [(edit-js -3) (edit-js -5)]"#,
        );
        assert!(
            !js.contains("rt$update(") && !js.contains("rt$dissocSite("),
            "expected update/dissoc calls to be eliminated:\n{js}"
        );
        assert!(
            js.contains(".call(null"),
            "expected js/Math.abs callee to be detached and called with null receiver:\n{js}"
        );
    }

    #[test]
    fn eight_entry_add_then_remove_does_not_fuse_past_promotion() {
        let js = emit_advanced_readable(
            r#"(defn promote-then-remove []
                 (-> {:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8}
                     (assoc :k9 9)
                     (dissoc :k1)))
               [(promote-then-remove) (promote-then-remove)]"#,
        );
        assert!(
            js.contains("rt$assocSite(") && js.contains("rt$dissocSite("),
            "8-entry add-then-remove must preserve intermediate promotion:\n{js}"
        );
    }

    #[test]
    fn eight_entry_remove_then_add_fuses_safely() {
        let js = emit_advanced_readable(
            r#"(defn remove-then-add [v]
                 (-> {:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8}
                     (dissoc :k1)
                     (assoc :k9 v)))
               [(remove-then-add 9) (remove-then-add 10)]"#,
        );
        assert!(
            !js.contains("rt$assocSite(") && !js.contains("rt$dissocSite("),
            "8-entry remove-then-add never crosses 8 and should fuse:\n{js}"
        );
        assert_eq!(count_substr(&js, "rt$arrayMapOfLiteral("), 1);
    }

    #[test]
    fn repeated_key_reads_the_prior_assoc() {
        let js = emit_advanced_readable(
            r#"(defn f [x] (-> {:a 1 :b 2} (assoc :a x) (update :a inc))) [(f 2) (f 3)]"#,
        );
        assert!(!js.contains("rt$update(") && !js.contains("rt$assocSite("));
        assert_eq!(count_substr(&js, "rt$arrayMapOfLiteral("), 1);
    }

    #[test]
    fn skips_unprofitable_pure_assoc_unknown_and_replaced_cases() {
        let skipped_cases: &[(&str, &str)] = &[
            // Dynamic/external receiver
            (
                r#"(defn f [m] (-> m (assoc :c 3) (dissoc :b) (update :a inc))) [(f {:a 1 :b 2}) (f {:a 3 :b 4})]"#,
                "rt$update(",
            ),
            // Pure assoc-only chain belongs to light-cljs-1270
            (
                r#"(defn f [x] (-> {:a 1} (assoc :b x) (assoc :c 3))) [(f 2) (f 4)]"#,
                "rt$assocSite(",
            ),
            // Nil with only dissocs saves zero copies
            (
                r#"(defn f [] (-> nil (dissoc :a) (dissoc :b))) [(f) (f)]"#,
                "rt$dissocSite(",
            ),
            // Nil with dissoc then single assoc saves zero copies
            (
                r#"(defn f [x] (-> nil (dissoc :a) (assoc :b x))) [(f 1) (f 2)]"#,
                "rt$assocSite(",
            ),
            // Pooled reader with-meta with only 2 edits saves zero copies (2 vs 2)
            (
                r#"(defn f [] (-> ^{:m 1} {:a 1 :b 2} (assoc :c 3) (dissoc :b))) [(f) (f)]"#,
                "rt$dissocSite(",
            ),
            // Empty {} reads shared PersistentArrayMap.EMPTY
            (
                r#"(defn f [x] (-> {} (assoc :a x) (update :b (fnil inc 0)))) [(f 1) (f 2)]"#,
                "rt$update(",
            ),
            // Pooled duplicate literal across two sites
            (
                r#"(def dup {:a 1 :b 2})
                   (defn f [x] (-> {:a 1 :b 2} (assoc :c x) (dissoc :b)))
                   [dup (f 3)]"#,
                "rt$dissocSite(",
            ),
            // Redefined update
            (
                r#"(defn f [] (with-redefs [update (fn [m k _] (assoc m k 99))] (-> {:a 1 :b 2} (dissoc :b) (update :a inc)))) [(f) (f)]"#,
                "core$update",
            ),
            // Custom lookup via extend-type
            (
                r#"(extend-type PersistentArrayMap ILookup (-lookup ([m k] 42) ([m k _] 42)))
                   (defn f [] (-> {:a 1 :b 2} (dissoc :b) (update :a inc)))
                   [(f) (f)]"#,
                "rt$update(",
            ),
        ];

        for &(source, expected_substr) in skipped_cases {
            let js = emit_advanced_readable(source);
            assert!(
                js.contains(expected_substr),
                "expected `{expected_substr}` to remain unfused for:\n{source}\n{js}"
            );
        }
    }
}
