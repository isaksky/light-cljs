//! Conditional map edits (light-cljs-1275). Recognize the analyzed let/if
//! links of cond->, leaving the control flow and operands in place. Only
//! change the entry points of calls on a private map. No receiver probes,
//! delayed dispatch, or branch-specific copies of the remaining chain.
//!
//! Each link consumes either one local reference or both references of
//! (if test (edit m ...) m). The use index includes captures. Starting at
//! an unpooled allocation means even the first taken edit can use the
//! existing storage. A skipped link passes the exact same value through.

use crate::analyzer::{CoreFnId, ExprId, ExprKind, LocalId, Program};
use crate::edit_analysis_work::{
    record_edit_copied_or_traversed, record_edit_use_lookup, record_edit_visit,
};
use crate::inference::ProgramFacts;
use crate::program_fragment::visit_children;
use std::collections::HashMap;

#[doc(hidden)]
pub type EditCalls = HashMap<ExprId, &'static str>;

fn edit(program: &Program, id: ExprId, facts: &ProgramFacts) -> Option<(ExprId, &'static str)> {
    let ExprKind::Call { callee, args } = &program.exprs[id.0].kind else {
        return None;
    };
    let ExprKind::CoreFn(core) = program.exprs[callee.0].kind else {
        return None;
    };
    let name = match (core, args.len()) {
        (CoreFnId::Assoc, 3) => "condAssocOwn",
        (CoreFnId::Dissoc, 2) => "condDissocOwn",
        (CoreFnId::Update, 3..=6)
            if !facts.replaced(CoreFnId::Assoc) && !facts.replaced(CoreFnId::Get) =>
        {
            "condUpdateOwn"
        }
        _ => return None,
    };
    (!facts.replaced(core) && scalar_key(program, args[1])).then_some((args[0], name))
}

fn scalar_key(program: &Program, key: ExprId) -> bool {
    matches!(
        program.exprs[key.0].kind,
        ExprKind::Nil
            | ExprKind::Bool(_)
            | ExprKind::Number(_)
            | ExprKind::String(_)
            | ExprKind::Keyword(_)
    )
}

pub(crate) fn conditional_edit(program: &Program, yes: ExprId, no: ExprId) -> bool {
    let active = |id: ExprId| {
        matches!(&program.exprs[id.0].kind, ExprKind::Call {callee, ..}
        if matches!(program.exprs[callee.0].kind, ExprKind::CoreFn(CoreFnId::Assoc | CoreFnId::Dissoc | CoreFnId::Update)))
    };
    (matches!(program.exprs[no.0].kind, ExprKind::Local(_)) && active(yes))
        || (matches!(program.exprs[yes.0].kind, ExprKind::Local(_)) && active(no))
}

fn candidate(program: &Program, id: ExprId) -> bool {
    matches!(program.exprs[id.0].kind, ExprKind::If {yes, no, ..} if conditional_edit(program, yes, no))
}

struct UseIndex {
    local_uses: Vec<u32>,
    local_mutated: Vec<bool>,
    local_same_frame_use: Vec<bool>,
    local_inits: Vec<Option<ExprId>>,
    candidate_lets: Vec<ExprId>,
}

impl UseIndex {
    fn build(program: &Program) -> Option<Self> {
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
                    let mut has_cond_edit = candidate(program, *body);
                    for &(local, init) in bindings {
                        if let Some(slot) = local_inits.get_mut(local.0) {
                            *slot = Some(init);
                        }
                        if let Some(slot) = walk.local_def_frame.get_mut(local.0) {
                            *slot = frame;
                        }
                        if !has_cond_edit && candidate(program, init) {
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

/// Map literals of constants (including {}) can escape even from a single
/// source site, e.g. via the skipped result of an earlier invocation.
/// Require a variable item after folding or an explicit fresh constructor.
/// A bounded alias walk also accepts a constructor outside the macro's let.
fn private_base(program: &Program, index: &UseIndex, facts: &ProgramFacts, mut id: ExprId) -> bool {
    for _ in 0..8 {
        record_edit_visit(1);
        let items = match &program.exprs[id.0].kind {
            ExprKind::Nil => return true,
            ExprKind::Local(local) if index.is_fresh_let_with_uses(*local, 1) => {
                id = index.local_inits[local.0].unwrap();
                continue;
            }
            ExprKind::Call { callee, args }
                if matches!(
                    program.exprs[callee.0].kind,
                    ExprKind::CoreFn(CoreFnId::ArrayMap)
                ) && !facts.replaced(CoreFnId::ArrayMap) =>
            {
                args
            }
            ExprKind::Map(items)
                if items.len() <= 16
                    && items.iter().any(|item| {
                        matches!(
                            program.exprs[item.0].kind,
                            ExprKind::Local(_) | ExprKind::Call { .. } | ExprKind::Global(_)
                        )
                    }) =>
            {
                items
            }
            _ => return false,
        };
        record_edit_copied_or_traversed(items.len().min(16));
        return items.len() <= 16
            && items.len() % 2 == 0
            && items.iter().step_by(2).all(|&k| scalar_key(program, k));
    }
    false
}

#[derive(Default)]
struct Chain {
    calls: Vec<(ExprId, &'static str)>,
    conditional: bool,
}

fn plan_let(
    program: &Program,
    index: &UseIndex,
    facts: &ProgramFacts,
    id: ExprId,
    result: &mut EditCalls,
) {
    let ExprKind::Let { bindings, body } = &program.exprs[id.0].kind else {
        unreachable!()
    };
    let mut chains: Vec<Chain> = Vec::new();
    let mut tails = HashMap::<LocalId, usize>::new();
    record_edit_copied_or_traversed(bindings.len());
    for (bound, init) in bindings
        .iter()
        .map(|&(l, e)| (Some(l), e))
        .chain([(None, *body)])
    {
        let (mut base, pass) = match program.exprs[init.0].kind {
            ExprKind::If { yes, no, .. } => {
                match (&program.exprs[yes.0].kind, &program.exprs[no.0].kind) {
                    (_, ExprKind::Local(l)) => (yes, Some(*l)),
                    (ExprKind::Local(l), _) => (no, Some(*l)),
                    _ => continue,
                }
            }
            _ => (init, None),
        };
        // Nested edits within a branch execute in the original call order.
        // We only collect their ids, so no reversal or copying of prefixes.
        let mut calls = Vec::new();
        while let Some((receiver, name)) = edit(program, base, facts) {
            calls.push((base, name));
            base = receiver;
        }
        record_edit_copied_or_traversed(calls.len());
        if let Some(pass) = pass
            && (calls.is_empty()
                || !matches!(program.exprs[base.0].kind, ExprKind::Local(l) if l == pass))
        {
            continue;
        }
        let linked = if let ExprKind::Local(l) = program.exprs[base.0].kind {
            if !index.is_fresh_let_with_uses(l, if pass.is_some() { 2 } else { 1 }) {
                continue;
            }
            base = index.local_inits[l.0].unwrap();
            tails.remove(&l)
        } else {
            None
        };
        let cid = if let Some(cid) = linked {
            cid
        } else {
            if calls.is_empty() || !private_base(program, index, facts, base) {
                continue;
            }
            chains.push(Chain::default());
            chains.len() - 1
        };
        chains[cid].calls.extend(calls);
        chains[cid].conditional |= pass.is_some();
        if let Some(l) = bound {
            tails.insert(l, cid);
        }
    }
    for chain in chains {
        if chain.conditional && chain.calls.len() >= 2 {
            result.extend(chain.calls);
        }
    }
}

#[doc(hidden)]
pub fn analyze(program: &Program, facts: &ProgramFacts) -> EditCalls {
    let mut result = EditCalls::new();
    if facts.core_protocols_intact()
        && facts.core_slots_runtime_only()
        && !facts.equiv_by_name()
        && !facts.has_dynamic_eval()
        && let Some(index) = UseIndex::build(program)
    {
        for &id in &index.candidate_lets {
            plan_let(program, &index, facts, id, &mut result);
        }
    }
    result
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
                 (cond-> {:a m :b x}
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
            js.contains("rt$condUpdateOwn("),
            "expected a private update:\n{js}"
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
        assert!(
            !js.contains("condMapElig") && !js.contains("condUpdateOwn"),
            "unexpected a private update:\n{js}"
        );
    }

    #[test]
    fn cond_thread_never_probes_unknown_shared_or_pooled_inputs() {
        let js = emit_advanced_readable(
            r#"(defn edit [m p q]
                 (let [saved (array-map :a 1)]
                   [saved
                    (cond-> m p (dissoc :a) q (assoc :c 1))
                    (cond-> saved p (update :a inc) q (assoc :c 1))
                    (cond-> {} p (assoc :b 1) q (assoc :c 1))
                    (cond-> {:a 1} p (assoc :b 1) q (assoc :c 1))
                    (cond-> (PersistentArrayMap. nil 1 #js [:a 1] nil)
                      p (assoc :b 1) q (assoc :c 1))]))
               [(edit {} true true) (edit nil false false)]"#,
        );
        for helper in [
            "condMapElig",
            "condAssocOwn",
            "condDissocOwn",
            "condUpdateOwn",
        ] {
            assert!(!js.contains(helper), "unexpected {helper}");
        }
    }

    #[test]
    fn assoc_only_cond_thread_slices_out_dissoc_helper() {
        let js = emit_advanced_readable(
            r#"(defn f [m p1 p2 x]
                 (cond-> (array-map :seed m)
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
                 (let [m (array-map :seed m) m1 (if p1 (assoc m :a 1) m)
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
                 (cond-> (array-map :seed m)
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
            let mut body = String::from("(defn run [m flags]\n  (cond-> (array-map :seed m)\n");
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
