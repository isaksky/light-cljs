//! Decide which representation the compiler can use before running any macros.
//!
//! A closed set of source macros over immutable forms can use BBP's form
//! graph directly. All other compilations use BBP with the canonical runtime,
//! including namespace objects, user protocols and arbitrary JS. Select once
//! for the whole catalog. A helper, a worker and its caller must see the same
//! representation, and running a macro twice to discover this is unsound.
use super::{
    CollectionKind as C, NamespaceSource, NodeId, NodeKind as N, PrefixKind as P, SourceHalf,
};
use std::collections::{HashMap, HashSet};

pub(super) fn eligible(files: &[NamespaceSource]) -> bool {
    let mut macros = 0;
    for file in files {
        for half in [SourceHalf::Runtime, SourceHalf::CompileTime] {
            if half == SourceHalf::CompileTime && file.compile_half.is_none() {
                continue;
            }
            let (_, source) = file.half_path_source(half);
            // Lazy dependencies haven't been read and may define any macro.
            if source.contains("light.lazy/loadable") && file.spells_loadable_in(half).is_some() {
                return false;
            }
            if !source.contains("defmacro") {
                continue;
            }
            let unit = Unit { file, half };
            let Some(count) = unit.check() else {
                return false;
            };
            macros += count;
        }
    }
    macros != 0
}

#[derive(Clone, Copy)]
struct Local<'a> {
    name: &'a str,
    /// A function's variadic tail is a finite nonchunked list. Destructuring
    /// a collection with `&` does not give the same guarantee.
    rest: bool,
}

struct Unit<'a> {
    file: &'a NamespaceSource,
    half: SourceHalf,
}

impl<'a> Unit<'a> {
    fn kind(&self, node: NodeId) -> &'a N {
        &self.file.half_syntax(self.half).nodes[node.0].kind
    }
    fn symbol(&self, node: NodeId) -> Option<&'a str> {
        self.file.symbol_in(self.half, node)
    }
    fn check(&self) -> Option<usize> {
        let tree = self.file.half_syntax(self.half);
        let mut definitions = HashMap::new();
        let mut pending = Vec::new();
        for &root in &tree.roots {
            let Some([head, name, rest @ ..]) = self.file.collection_in(self.half, root, C::List)
            else {
                continue;
            };
            match self.symbol(*head) {
                Some("ns") if !rest.is_empty() => return None,
                Some("defmacro" | "cljs.core/defmacro" | "clojure.core/defmacro") => {
                    pending.push((true, rest));
                }
                Some(op @ ("def" | "defn" | "defn-")) => {
                    let name = self.symbol(*name)?;
                    if core_call(name, 0).is_some()
                        || matches!(name, "fn" | "let" | "loop" | "quote")
                    {
                        return None;
                    }
                    if definitions.insert(name, (op != "def", rest)).is_some() {
                        return None;
                    }
                }
                _ => {}
            }
        }
        // A macro behind another macro, a do or a reader conditional
        // needs ordinary analysis. Don't guess at the hidden declaration.
        let count = pending.len();
        if count == 0
            || tree
                .nodes
                .iter()
                .filter(|n| {
                    matches!(n.kind, N::Symbol)
                        && matches!(
                            &self.file.half_path_source(self.half).1[n.span.clone()],
                            "defmacro" | "cljs.core/defmacro" | "clojure.core/defmacro"
                        )
                })
                .count()
                != count
        {
            return None;
        }
        let mut seen = HashSet::new();
        while let Some((function, body)) = pending.pop() {
            let mut locals = vec![
                Local {
                    name: "&env",
                    rest: false,
                },
                Local {
                    name: "&form",
                    rest: false,
                },
            ];
            let mut reads = Vec::new();
            let body = if function {
                let (params, rest) = body.split_first()?;
                self.params(*params, &mut locals, true)?;
                rest
            } else {
                body
            };
            for &item in body {
                self.walk(item, 0, &mut locals, &mut reads)?;
            }
            for name in reads {
                if let Some(&helper) = definitions.get(name) {
                    if seen.insert(name) {
                        pending.push(helper);
                    }
                } else if name != "inc" {
                    return None;
                }
            }
        }
        Some(count)
    }
    fn params(&self, node: NodeId, locals: &mut Vec<Local<'a>>, function: bool) -> Option<()> {
        let params = self.file.collection_in(self.half, node, C::Vector)?;
        let mut rest = false;
        for &item in params {
            if self.symbol(item) == Some("&") {
                rest = true;
                continue;
            }
            if rest && function {
                locals.push(Local {
                    name: self.symbol(item)?,
                    rest: true,
                });
            } else {
                self.bind(item, locals)?;
            }
            rest = false;
        }
        Some(())
    }
    fn bind(&self, node: NodeId, locals: &mut Vec<Local<'a>>) -> Option<()> {
        if let Some(name) = self.symbol(node) {
            locals.push(Local { name, rest: false });
            Some(())
        } else {
            self.params(node, locals, false)
        }
    }
    fn list_source(&self, node: NodeId, locals: &[Local<'a>]) -> bool {
        if let Some(name) = self.symbol(node) {
            return locals
                .iter()
                .rev()
                .find(|v| v.name == name)
                .is_some_and(|v| v.rest);
        }
        match self.kind(node) {
            N::Nil => true,
            N::Prefix {
                kind: P::Quote,
                form,
            } => self.file.collection_in(self.half, *form, C::List).is_some(),
            _ => false,
        }
    }
    fn walk(
        &self,
        node: NodeId,
        depth: usize,
        locals: &mut Vec<Local<'a>>,
        reads: &mut Vec<&'a str>,
    ) -> Option<()> {
        match self.kind(node) {
            N::Prefix {
                kind: P::SyntaxQuote,
                form,
            } => self.walk(*form, depth + 1, locals, reads)?,
            N::Prefix {
                kind: P::Unquote | P::UnquoteSplicing,
                form,
            } => self.walk(*form, depth.checked_sub(1)?, locals, reads)?,
            N::Prefix { kind: P::Quote, .. } if depth == 0 => {}
            N::Prefix { form, .. } if depth != 0 => self.walk(*form, depth, locals, reads)?,
            N::Symbol if depth == 0 => {
                let name = self.symbol(node)?;
                if !locals.iter().any(|v| v.name == name) {
                    reads.push(name);
                }
            }
            N::Collection { kind, children } => {
                let prior = locals.len();
                let mut body = children.as_slice();
                if depth == 0
                    && *kind == C::List
                    && let [head, args @ ..] = body
                {
                    match self.symbol(*head) {
                        Some("quote") => return Some(()),
                        Some("fn") => {
                            let (params, rest) = args.split_first()?;
                            self.params(*params, locals, true)?;
                            body = rest;
                        }
                        Some("loop" | "let") => {
                            let (bindings, rest) = args.split_first()?;
                            let pairs = self.file.collection_in(self.half, *bindings, C::Vector)?;
                            for pair in pairs.chunks(2) {
                                let [target, value] = pair else { return None };
                                self.walk(*value, depth, locals, reads)?;
                                self.bind(*target, locals)?;
                            }
                            body = rest;
                        }
                        Some(name) if locals.iter().any(|v| v.name == name) => return None,
                        Some(name) if core_call(name, args.len()) == Some(false) => return None,
                        Some(name) if core_call(name, args.len()) == Some(true) => {
                            if matches!(name, "map" | "mapv") {
                                let [callback, input] = args else { return None };
                                // A dynamic callback may be an arbitrary IFn. The
                                // graph runner calls an actual JS function here.
                                if self.symbol(*callback) != Some("inc")
                                    && !self
                                        .file
                                        .collection_in(self.half, *callback, C::List)
                                        .is_some_and(|xs| {
                                            xs.first().and_then(|x| self.symbol(*x)) == Some("fn")
                                        })
                                {
                                    return None;
                                }
                                if !self.list_source(*input, locals)
                                    && !(name == "mapv"
                                        && matches!(
                                            self.kind(*input),
                                            N::Collection {
                                                kind: C::Vector,
                                                ..
                                            }
                                        ))
                                {
                                    return None;
                                }
                            }
                            // A bare core var as a value is not necessarily
                            // callable through the same primitive as this call.
                            body = args;
                        }
                        None if !matches!(self.kind(*head), N::Keyword { .. })
                            || !matches!(args.len(), 1 | 2) =>
                        {
                            return None;
                        }
                        _ => {}
                    }
                }
                for &item in body {
                    self.walk(item, depth, locals, reads)?;
                }
                locals.truncate(prior);
            }
            N::Symbol
            | N::Nil
            | N::Number(_)
            | N::String(_)
            | N::Keyword { .. }
            | N::Boolean(_)
            | N::Character(_) => {}
            _ => return None,
        }
        Some(())
    }
}

// Each operation here has an emitter lowering or a BBP runtime leaf.
// A literal inside syntax-quote isn't a read. Unquoted expressions are.
fn core_call(name: &str, n: usize) -> Option<bool> {
    Some(match name {
        "if" | "nth" | "get" | "get-in" => matches!(n, 2 | 3),
        "inc" | "vec" | "first" | "rest" | "next" | "seq" | "count" => n == 1,
        "map" | "mapv" | "into" | "contains?" | "identical?" | "=" => n == 2,
        "assoc" => n >= 3 && n % 2 == 1,
        "conj" => n >= 2,
        "gensym" => n <= 1,
        "-" | "/" | "<" | ">" | "<=" | ">=" => n >= 1,
        "list" | "vector" => n <= crate::emitter::NATIVE_CONSTRUCTOR_LIMIT,
        "do" | "recur" | "+" | "*" | "str" | "pr-str" => true,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    fn accepts(source: &str) -> bool {
        let file = super::super::parse_source("sample", false, &mut |_| {
            Ok(Some((
                "sample.cljs".into(),
                format!("(ns sample) {source}"),
                None,
            )))
        })
        .unwrap()
        .file;
        super::eligible(&[file])
    }
    #[test]
    fn requires_closed_code_and_matching_call_shapes() {
        for source in [
            "(defmacro m [& xs] `(list ~@(map (fn [x] `(* 2 ~x)) xs)))",
            "(defmacro m [] (list 'quote (mapv inc [1 2])))",
            "(defn pair [x] (vector x x)) (defmacro m [x] (list 'quote (pair x)))",
            "(defmacro m [x] `(js/alert ~x))",
        ] {
            assert!(accepts(source), "{source}");
        }
        for source in [
            "(defmacro m [v] (list 'quote (map inc v)))",
            "(defmacro m [& xs] (map inc xs xs))",
            "(defmacro m [& xs] (let [xs [1 2]] (map inc xs)))",
            "(defmacro m [f] (mapv f [1 2]))",
            "(defmacro m [f] (into [] f []))",
            "(defmacro m [x] `(list ~(js/alert x)))",
            "(defn pair [x] (js/Array. x)) (defmacro m [x] (pair x))",
            "(defn inc [x] (js/alert x)) (defmacro m [x] (inc x))",
            "(defmacro m [x] (do (defmacro other [] 2) x))",
        ] {
            assert!(!accepts(source), "{source}");
        }
    }
}
