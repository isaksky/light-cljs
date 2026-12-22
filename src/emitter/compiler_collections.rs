//! Collection operations whose intermediates cannot escape evaluated units.
//! These use private helpers of the full compiler runtime. Dev builds,
//! emitted JavaScript and public interactive actions retain the ordinary ABI.

use super::*;
use crate::CoreFnId;

impl Emitter<'_, '_> {
    /// A registered function must produce a number given numbers, with no
    /// effect other than calls to the listed core cells. The runtime checks
    /// the current contents of all those cells at the point of use.
    fn numeric_callback(&self, mut id: ExprId) -> Option<(usize, Vec<&'static str>)> {
        if !self.compiler_collections {
            return None;
        }
        // A definition can evaluate a lexical block whose result is a
        // function. Only descend through forms returning that exact object.
        let methods = loop {
            match &self.program.exprs[id.0].kind {
                ExprKind::Do(items) => id = *items.last()?,
                ExprKind::Let { body, .. } | ExprKind::LetFn { body, .. } => id = *body,
                ExprKind::Fn { methods, .. } if !self.program.macro_functions.contains(&id) => {
                    break methods;
                }
                _ => return None,
            }
        };
        let [method] = methods.as_slice() else {
            return None;
        };
        if !(1..=2).contains(&method.params.len())
            || method.rest.is_some()
            || method.asynchronous
            || !method.captures.is_empty()
        {
            return None;
        }
        let deps = self.numeric_values(&method.params, vec![method.body])?;
        Some((method.params.len(), deps))
    }

    // Wrapping an anonymous function in a call suppresses JS name inference
    // in a variable declaration. Record a local only after its assignment.
    pub(super) fn local_callback(&mut self, local: LocalId, init: ExprId) {
        if let Some((arity, deps)) = self.numeric_callback(init) {
            self.indentation();
            self.rt(RuntimeName::export("compiledNumeric"));
            self.output.push('(');
            self.local(local);
            writeln!(self.output, ", {arity}, {deps:?});").unwrap();
        }
    }

    pub(super) fn callback_value(&mut self, id: ExprId) {
        if let Some((arity, deps)) = self.numeric_callback(id) {
            self.rt(RuntimeName::export("compiledNumeric"));
            self.output.push('(');
            self.value(id);
            write!(self.output, ", {arity}, {deps:?})").unwrap();
        } else {
            self.value(id);
        }
    }

    fn numeric_values(
        &self,
        params: &[LocalId],
        mut todo: Vec<ExprId>,
    ) -> Option<Vec<&'static str>> {
        let mut dependencies = Vec::new();
        // A small proof budget also bounds work on deeply nested forms.
        for _ in 0..64 {
            let Some(id) = todo.pop() else {
                return Some(dependencies);
            };
            match &self.program.exprs[id.0].kind {
                ExprKind::Number(_) => {}
                ExprKind::Local(id)
                    if params.contains(id) && !self.program.field_bindings.contains_key(id) => {}
                ExprKind::Do(items) if items.len() == 1 => todo.push(items[0]),
                ExprKind::Call { callee, args } => {
                    let ExprKind::CoreFn(op) = self.program.exprs[callee.0].kind else {
                        return None;
                    };
                    match op {
                        CoreFnId::Inc | CoreFnId::Dec | CoreFnId::Identity if args.len() == 1 => {}
                        CoreFnId::Add
                        | CoreFnId::Multiply
                        | CoreFnId::Subtract
                        | CoreFnId::Divide
                            if (1..=2).contains(&args.len()) => {}
                        CoreFnId::Mod if args.len() == 2 => {}
                        _ => return None,
                    }
                    let name = op.runtime_name();
                    if self.replaced(name) {
                        return None;
                    }
                    if !dependencies.contains(&name) {
                        dependencies.push(name);
                    }
                    todo.extend(args);
                }
                _ => return None,
            }
        }
        None
    }

    fn compiler_callee(&self, id: ExprId) -> Option<CoreFnId> {
        match self.program.exprs[id.0].kind {
            ExprKind::CoreFn(op) if !self.replaced(op.runtime_name()) => Some(op),
            _ => None,
        }
    }

    fn fold_call(&mut self, callee: ExprId, args: &[ExprId]) {
        self.output.push('[');
        self.rt(RuntimeName::export("compiledCall"));
        self.output.push('(');
        self.value(callee);
        self.output.push(')');
        for &arg in args {
            self.output.push_str(", ");
            self.callback_value(arg);
        }
        self.output.push(']');
    }

    /// Recognize a directly consumed chain of unary maps and filters.
    /// Evaluate every callee and argument in source order, even on a miss
    /// of any runtime guard. No intermediate lazy collection has a binding.
    fn compiled_fold(&mut self, callee: ExprId, args: &[ExprId]) -> bool {
        if !(2..=3).contains(&args.len()) {
            return false;
        }
        let mut source = *args.last().unwrap();
        let mut stages = Vec::new();
        let (range, span) = loop {
            let ExprKind::Call { callee, args } = &self.program.exprs[source.0].kind else {
                return false;
            };
            match self.compiler_callee(*callee) {
                Some(CoreFnId::MapSeq | CoreFnId::Filter)
                    if args.len() == 2 && stages.len() < 32 =>
                {
                    stages.push((*callee, args[0]));
                    source = args[1];
                }
                Some(CoreFnId::Range) if (1..=3).contains(&args.len()) && !stages.is_empty() => {
                    break (*callee, args);
                }
                _ => return false,
            }
        };
        self.rt(RuntimeName::export("compiledFold"));
        self.output.push('(');
        self.fold_call(callee, &args[..args.len() - 1]);
        self.output.push_str(", [");
        for (i, (op, f)) in stages.into_iter().enumerate() {
            if i > 0 {
                self.output.push_str(", ");
            }
            self.fold_call(op, &[f]);
        }
        self.output.push_str("], ");
        self.fold_call(range, span);
        self.output.push(')');
        true
    }
}

impl Emitter<'_, '_> {
    fn single_expr(&self, mut id: ExprId) -> ExprId {
        while let ExprKind::Do(items) = &self.program.exprs[id.0].kind
            && items.len() == 1
        {
            id = items[0];
        }
        id
    }

    /// A map updated by an otherwise numeric loop. Only the final arm is
    /// free to use the map. The test and all inputs to recur must be pure
    /// expressions of the *other* loop variables (checked to be numbers at
    /// entry). No values from a prior iteration can be captured or retained.
    pub(super) fn map_edit(
        &mut self,
        target: RecurTargetId,
        bindings: &[(LocalId, ExprId)],
        body: ExprId,
    ) -> Option<(ExprId, RecurTargetId)> {
        let ExprKind::If { test, yes, no } = self.program.exprs[self.single_expr(body).0].kind
        else {
            return None;
        };
        let mut arms = [yes, no].into_iter();
        let (args, exit) = loop {
            let arm = arms.next()?;
            if let ExprKind::Recur { target: id, args } =
                &self.program.exprs[self.single_expr(arm).0].kind
                && *id == target
            {
                break (args, if arm == yes { no } else { yes });
            }
        };
        let index = args.iter().position(|arg| {
            matches!(&self.program.exprs[self.single_expr(*arg).0].kind, ExprKind::Call {callee, ..}
                if self.compiler_callee(*callee) == Some(CoreFnId::Assoc))
        })?;
        let (map, initial) = bindings[index];
        if !matches!(&self.program.exprs[initial.0].kind, ExprKind::Map(items) if items.is_empty())
            || recurs_outward(self.program, exit)
        {
            return None;
        }
        let site = self.single_expr(args[index]);
        let ExprKind::Call { args: update, .. } = &self.program.exprs[site.0].kind else {
            return None;
        };
        if update.len() != 3
            || !matches!(self.program.exprs[update[0].0].kind, ExprKind::Local(id) if id == map)
        {
            return None;
        }
        let ExprKind::Call {
            callee,
            args: operands,
        } = &self.program.exprs[self.single_expr(test).0].kind
        else {
            return None;
        };
        let comparison = self.compiler_callee(*callee)?;
        if !matches!(
            comparison,
            CoreFnId::Less | CoreFnId::LessEqual | CoreFnId::Greater | CoreFnId::GreaterEqual
        ) || operands.len() != 2
        {
            return None;
        }
        let inputs: Vec<_> = bindings
            .iter()
            .map(|&(id, _)| id)
            .filter(|&id| id != map)
            .collect();
        let mut values = args.clone();
        values.swap_remove(index);
        values.extend(&update[1..]);
        values.extend(operands);
        let mut deps = self.numeric_values(&inputs, values)?;
        deps.push(comparison.runtime_name());
        deps.push(CoreFnId::Assoc.runtime_name());
        self.indentation();
        write!(self.output, "const edit{} = ", target.0).unwrap();
        self.rt(RuntimeName::export("compiledMapStep"));
        self.output.push('(');
        self.local(map);
        self.output.push_str(", [");
        for (i, local) in inputs.into_iter().enumerate() {
            if i != 0 {
                self.output.push_str(", ");
            }
            self.local(local);
        }
        writeln!(self.output, "], {deps:?});").unwrap();
        Some((site, target))
    }

    fn compiled_zipmap(&mut self, callee: ExprId, args: &[ExprId]) -> bool {
        if args.len() != 2 || !args.iter().all(|id|
            matches!(&self.program.exprs[id.0].kind, ExprKind::Call { callee, args }
                if self.compiler_callee(*callee) == Some(CoreFnId::Range) && (1..=3).contains(&args.len())))
        {
            return false;
        }
        self.rt(RuntimeName::export("compiledZipmap"));
        self.output.push('(');
        self.rt(RuntimeName::export("compiledCall"));
        self.output.push('(');
        self.value(callee);
        self.output.push(')');
        for id in args {
            let ExprKind::Call { callee, args } = &self.program.exprs[id.0].kind else {
                unreachable!()
            };
            self.output.push_str(", ");
            self.rt(RuntimeName::export("compiledRange"));
            self.output.push('(');
            self.fold_call(*callee, args);
            self.output.push(')');
        }
        self.output.push(')');
        true
    }

    pub(super) fn compiler_collection(
        &mut self,
        id: ExprId,
        callee: ExprId,
        args: &[ExprId],
    ) -> bool {
        match self.compiler_callee(callee) {
            Some(CoreFnId::Reduce) => self.compiled_fold(callee, args),
            Some(CoreFnId::Zipmap) => self.compiled_zipmap(callee, args),
            Some(CoreFnId::Assoc) => {
                let Some((site, target)) = self.compiler_edit else {
                    return false;
                };
                if site != id {
                    return false;
                }
                write!(self.output, "(edit{} || ", target.0).unwrap();
                self.value(callee);
                self.output.push_str(").call(null, ");
                self.arguments(args);
                self.output.push(')');
                true
            }
            _ => false,
        }
    }
}
