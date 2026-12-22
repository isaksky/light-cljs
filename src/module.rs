//! A module's static roots and the code run once after its eager sources.
use crate::{Expr, ExprContext, ExprId, ExprKind, GlobalId, Program};
use std::collections::HashSet;
use std::fmt::Write;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Module {
    pub entries: Vec<String>,
    pub init_fn: Option<String>,
    pub exports: Vec<(String, String)>,
}

pub fn qualified(name: &str) -> bool {
    name.split_once('/').is_some_and(|(ns, var)| {
        crate::compiler::valid_namespace(ns)
            && !var.is_empty()
            && !var.contains('/')
            && !var.contains(char::is_whitespace)
    })
}

pub fn export_name(name: &str) -> bool {
    !name.is_empty()
        && name.bytes().enumerate().all(|(i, b)| {
            b.is_ascii_alphabetic() || matches!(b, b'_' | b'$') || (i > 0 && b.is_ascii_digit())
        })
}

impl Module {
    pub fn roots(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(String::as_str).chain(
            self.init_fn
                .iter()
                .chain(self.exports.iter().map(|(_, v)| v))
                .filter_map(|v| v.split_once('/').map(|(ns, _)| ns)),
        )
    }

    pub fn entry(&self) -> Result<&str, String> {
        if let Some(init) = &self.init_fn
            && !qualified(init)
        {
            return Err(format!(":init-fn requires a qualified symbol, got {init}"));
        }
        let mut seen = HashSet::new();
        for (name, var) in &self.exports {
            if !export_name(name) || !qualified(var) {
                return Err(format!("invalid export {name}={var}: expected NAME=NS/VAR"));
            }
            if !seen.insert(name) {
                return Err(format!("duplicate export {name}"));
            }
        }
        for ns in &self.entries {
            if !crate::compiler::valid_namespace(ns) {
                return Err(
                    "invalid entry namespace: use dot-separated ASCII names; js is reserved".into(),
                );
            }
        }
        self.roots()
            .next()
            .ok_or_else(|| "give :entries, :init-fn or :exports".into())
    }

    pub fn fingerprint(&self) -> crate::cache_key::Digest {
        let mut hash = crate::sha256::Fingerprint::new("module");
        hash.count(self.entries.len());
        for ns in &self.entries {
            hash.text(ns);
        }
        hash.text(self.init_fn.as_deref().unwrap_or(""));
        for (name, var) in &self.exports {
            hash.text(name).text(var);
        }
        hash.finish()
    }

    /// Link after artifact installation. The user sources never contain this
    /// call, so a reload of any one of them cannot replay initialization.
    pub(crate) fn link(&self, program: &mut Program) -> Result<(), String> {
        let entry = self.entry()?;
        let source_index = program
            .namespaces
            .iter()
            .position(|n| n == entry)
            .ok_or_else(|| format!("no source for module entry {entry}"))?;
        let resolve = |sym: &str| {
            let (ns, name) = sym.split_once('/').unwrap();
            program
                .globals
                .iter()
                .position(|g| g.namespace == ns && g.name == name && g.declared && !g.unbound)
                .map(GlobalId)
                .ok_or_else(|| format!("module binding {sym} is not defined"))
        };
        let init = self.init_fn.as_deref().map(resolve).transpose()?;
        if let Some(id) = init {
            // Check known definitions. Values produced by arbitrary expressions
            // have the usual runtime call semantics.
            let mut value = program.exprs.iter().rev().find_map(|expr| match expr.kind {
                ExprKind::Def { global, init, .. } if global == id => init,
                _ => None,
            });
            while let Some(expr) = value {
                value = match &program.exprs[expr.0].kind {
                    ExprKind::WithMeta { value, .. } => Some(*value),
                    ExprKind::Do(items) => items.last().copied(),
                    ExprKind::Fn { methods, .. } if methods.iter().any(|m| m.params.is_empty()) => {
                        break;
                    }
                    ExprKind::Fn { .. }
                    | ExprKind::Number(_)
                    | ExprKind::String(_)
                    | ExprKind::Bool(_)
                    | ExprKind::Nil => {
                        return Err(format!(
                            ":init-fn {} must be callable with zero arguments",
                            self.init_fn.as_deref().unwrap()
                        ));
                    }
                    _ => break,
                };
            }
        }
        let exports = self
            .exports
            .iter()
            .map(|(_, v)| resolve(v))
            .collect::<Result<Vec<_>, _>>()?;
        let mut push = |kind, context| {
            let id = ExprId(program.exprs.len());
            program.exprs.push(Expr {
                kind,
                context,
                source_index,
                span: 0..0,
                compile_half: false,
            });
            id
        };
        let mut end = Vec::new();
        if let Some(id) = init {
            let callee = push(ExprKind::Global(id), ExprContext::Value);
            end.push(push(
                ExprKind::Call {
                    callee,
                    args: vec![],
                },
                ExprContext::Discard,
            ));
        }
        let result = match exports.as_slice() {
            [] => ExprKind::Nil,
            [id] => ExprKind::Global(*id),
            _ => ExprKind::ReaderLiteral {
                kind: crate::compiler_data::CompilerLiteralKind::JsArray,
                items: exports
                    .iter()
                    .map(|&id| push(ExprKind::Global(id), ExprContext::Value))
                    .collect(),
                quoted: false,
            },
        };
        end.push(push(result, ExprContext::Return));
        let ExprKind::Do(body) = &mut program.exprs[program.root.0].kind else {
            unreachable!()
        };
        body.extend(end);
        program.module = Some(Box::new(LinkedModule {
            plan: self.clone(),
            source_index,
            exports,
        }));
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LinkedModule {
    pub plan: Module,
    pub source_index: usize,
    pub exports: Vec<GlobalId>,
}

/// Prefix the program expression, keeping all source-map offsets relative
/// to the same beginning in serial, sliced, and chunked output.
pub(crate) fn export_prefix(program: &Program, out: &mut String) {
    let Some(module) = &program.module else {
        return;
    };
    let exports = &module.plan.exports;
    if exports.is_empty() {
        // Node otherwise treats .js files without imports as CommonJS,
        // sharing one execution across distinct module URLs.
        out.push_str("export {};");
        return;
    }
    if exports.len() == 1 && exports[0].0 == "default" {
        out.push_str("export default ");
        return;
    }
    out.push_str("export {");
    for (i, (name, _)) in exports.iter().enumerate() {
        if i != 0 {
            out.push(',');
        }
        write!(out, "$export{i} as {name}").unwrap();
    }
    out.push_str("};const ");
    if exports.len() > 1 {
        out.push('[');
    }
    for i in 0..exports.len() {
        if i != 0 {
            out.push(',');
        }
        write!(out, "$export{i}").unwrap();
    }
    if exports.len() > 1 {
        out.push(']');
    }
    out.push('=');
}
