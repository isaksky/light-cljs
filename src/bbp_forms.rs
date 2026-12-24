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
            let unit = Unit { file, half };
            // Lazy dependencies haven't been read and may define any macro.
            if source.contains("light.lazy/loadable") && file.spells_loadable_in(half).is_some() {
                return false;
            }
            // Environment conversion can demand a core extension even for
            // a macro with no &env reads. Check files without macros too.
            if (source.contains("extend-") || source.contains("specify")) && unit.may_extend_core()
            {
                return false;
            }
            if !source.contains("defmacro") {
                continue;
            }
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

fn member(name: &str) -> &str {
    name.rsplit('/').next().unwrap()
}

impl<'a> Unit<'a> {
    fn kind(&self, node: NodeId) -> &'a N {
        &self.file.half_syntax(self.half).nodes[node.0].kind
    }
    fn symbol(&self, node: NodeId) -> Option<&'a str> {
        self.file.symbol_in(self.half, node)
    }
    // A quoted name can acquire its qualifier's meaning in the caller.
    fn symbol_members(&self) -> impl Iterator<Item = &'a str> {
        let source = self.file.half_path_source(self.half).1;
        self.file
            .half_syntax(self.half)
            .nodes
            .iter()
            .filter(|node| matches!(node.kind, N::Symbol))
            .map(move |node| member(&source[node.span.clone()]))
    }
    fn may_be_core_protocol(&self, name: &str) -> bool {
        // Both halves share the namespace's renames. Leave renamed
        // protocol bindings to ordinary resolution.
        member(name) == "Object"
            || crate::runtime_manifest::RuntimeManifest::embedded().is_core_protocol(member(name))
            || self
                .file
                .resolution
                .refers
                .iter()
                .any(|(local, _, _)| local == name)
            || self
                .file
                .runtime_specs
                .iter()
                .any(|spec| spec.renames.iter().any(|(_, local)| local == name))
    }
    // Account for each operator with a direct top-level declaration. Even
    // a complete list inside a macro may be taken apart and reused as data.
    fn may_extend_core(&self) -> bool {
        let mut direct = 0usize;
        for &root in &self.file.half_syntax(self.half).roots {
            let Some([head, first, rest @ ..]) = self.file.collection_in(self.half, root, C::List)
            else {
                continue;
            };
            let protocols = match self.symbol(*head).map(member) {
                Some("extend-type") => rest,
                Some("extend-protocol") => std::slice::from_ref(first),
                _ => continue,
            };
            if protocols.first().and_then(|id| self.symbol(*id)).is_none() {
                return true;
            }
            direct += 1;
            for &id in protocols {
                if let Some(name) = self.symbol(id) {
                    if self.may_be_core_protocol(name) {
                        return true;
                    }
                } else if !matches!(self.kind(id), N::Collection { kind: C::List, .. }) {
                    return true;
                }
            }
        }
        let mut operators = 0;
        for name in self.symbol_members() {
            match name {
                "specify" | "specify!" => return true,
                "extend-type" | "extend-protocol" => operators += 1,
                _ => {}
            }
        }
        operators != direct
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
        // Only the direct declarations above have checked bodies. Include
        // aliases in the count to catch macros generated in another namespace.
        let count = pending.len();
        if count == 0
            || self
                .symbol_members()
                .filter(|&name| name == "defmacro")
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
                self.walk(item, 0, &mut locals, &mut reads, false)?;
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
    // Syntax-quote splices through concat. In the graph representation
    // this accepts only sequences of forms, vectors and nil. A macro
    // parameter can also be a string, a set or an arbitrary map.
    fn splice_source(&self, node: NodeId, locals: &[Local<'a>]) -> bool {
        if self.list_source(node, locals)
            || matches!(
                self.kind(node),
                N::Collection {
                    kind: C::Vector,
                    ..
                }
            )
        {
            return true;
        }
        match self.file.collection_in(self.half, node, C::List) {
            Some([head, args @ ..]) => match self.symbol(*head) {
                Some("map" | "mapv" | "vector" | "list" | "vec") => true,
                Some("rest" | "next" | "seq") => {
                    args.len() == 1 && self.list_source(args[0], locals)
                }
                _ => false,
            },
            _ => false,
        }
    }
    fn walk(
        &self,
        node: NodeId,
        depth: usize,
        locals: &mut Vec<Local<'a>>,
        reads: &mut Vec<&'a str>,
        fully_consumed: bool,
    ) -> Option<()> {
        match self.kind(node) {
            N::Prefix {
                kind: P::SyntaxQuote,
                form,
            } => self.walk(*form, depth + 1, locals, reads, false)?,
            N::Prefix {
                kind: kind @ (P::Unquote | P::UnquoteSplicing),
                form,
            } => {
                let splice = *kind == P::UnquoteSplicing && depth == 1;
                if splice && !self.splice_source(*form, locals) {
                    return None;
                }
                self.walk(*form, depth.checked_sub(1)?, locals, reads, splice)?;
            }
            N::Prefix { kind: P::Quote, .. } if depth == 0 => {}
            N::Prefix { form, .. } if depth != 0 => {
                self.walk(*form, depth, locals, reads, false)?
            }
            N::Symbol if depth == 0 => {
                let name = self.symbol(node)?;
                if !locals.iter().any(|v| v.name == name) {
                    reads.push(name);
                }
            }
            N::Collection { kind, children } => {
                // The reader also accepts longhand unquotes. Without a
                // prefix node we cannot treat their contents as literals.
                if depth != 0
                    && *kind == C::List
                    && matches!(
                        children.first().and_then(|n| self.symbol(*n)),
                        Some("clojure.core/unquote" | "clojure.core/unquote-splicing")
                    )
                {
                    return None;
                }
                let prior = locals.len();
                let mut body = children.as_slice();
                let mut consumer = None;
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
                                self.walk(*value, depth, locals, reads, false)?;
                                self.bind(*target, locals)?;
                            }
                            body = rest;
                        }
                        Some(name) if locals.iter().any(|v| v.name == name) => return None,
                        Some(name) if core_call(name, args.len()) == Some(false) => return None,
                        Some(name) if core_call(name, args.len()) == Some(true) => {
                            // Lazy map callbacks cannot be run eagerly for a
                            // partial or unknown consumer. The graph runner only
                            // forces maps for these operations and splices.
                            consumer = match name {
                                "count" | "vec" => Some(0),
                                "into" => Some(1),
                                "map" if !fully_consumed => return None,
                                // A function-level recur can replace the rest
                                // binding with something other than a list.
                                "recur" if locals.iter().any(|l| l.rest) => return None,
                                "gensym" if !args.is_empty() => {
                                    let N::String(prefix) = self.kind(args[0]) else {
                                        return None;
                                    };
                                    if prefix
                                        .to_utf16(self.file.half_path_source(self.half).1)
                                        .contains(&u16::from(b'/'))
                                    {
                                        return None;
                                    }
                                    None
                                }
                                _ => None,
                            };
                            // Other seqables (including strings) and computed
                            // paths require the runtime's seq protocol.
                            if name == "get-in"
                                && !self.list_source(args[1], locals)
                                && !matches!(
                                    self.kind(args[1]),
                                    N::Nil
                                        | N::Collection {
                                            kind: C::Vector,
                                            ..
                                        }
                                )
                            {
                                return None;
                            }
                            if matches!(name, "map" | "mapv") {
                                let [callback, input] = args else { return None };
                                // A dynamic callback may be an arbitrary IFn. The
                                // graph runner calls an actual JS function here.
                                let core_inc = self.symbol(*callback) == Some("inc")
                                    && !locals.iter().any(|local| local.name == "inc");
                                if !core_inc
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
                for (index, &item) in body.iter().enumerate() {
                    self.walk(item, depth, locals, reads, consumer == Some(index))?;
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
        // The graph represents equivalent forms but need not preserve
        // allocation identity (e.g. into an editable target with no inputs).
        "identical?" => false,
        "map" | "mapv" | "into" | "contains?" | "=" => n == 2,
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
    fn file(name: &str, source: &str) -> super::NamespaceSource {
        super::super::parse_source(name, false, &mut |_| {
            Ok(Some((format!("{name}.cljc").into(), source.into(), None)))
        })
        .unwrap()
        .file
    }
    fn accepts(source: &str) -> bool {
        super::eligible(&[file("sample", &format!("(ns sample) {source}"))])
    }
    #[test]
    fn environment_conversion_can_demand_core_extensions_for_a_blind_macro() {
        for extension in [
            r#"(extend-type Symbol IEquiv (-equiv [a b] (throw (js/Error. "local conversion observed"))))"#,
            "(extend-protocol cljs.core/IHash Symbol (-hash [s] 1))",
            "(extend-type X p/P (f [s] s) IEquiv (-equiv [a b] true))",
            "(extend-type X ^:private IEquiv (-equiv [a b] true))",
            "(specify! obj ICounted (-count [s] 1))",
            "(list 'extend-type 'Symbol 'IEquiv)",
            "(defmacro install []
               (list (first '(extend-type X P)) 'Symbol 'IEquiv '(-equiv [a b] true)))
             (install)",
        ] {
            assert!(
                !accepts(&format!(
                    "(defmacro blind [] 1) {extension} (defn f [a b c] (blind))"
                )),
                "{extension}"
            );
        }
        assert!(accepts(
            "(defmacro blind [] 1) (defprotocol P (f [s])) (extend-type string P (f [s] s)) (extend-protocol P number (f [s] s))"
        ));
    }
    #[test]
    fn declarations_can_take_effect_in_a_different_namespace() {
        let macros = file("macros", "(ns macros) (defmacro blind [] 1)");
        for source in [
            "(ns app (:require [cljs.core :as c] [macros :refer [blind]]))
             (c/extend-type Symbol #?@(:cljs [c/IEquiv (-equiv [a b] true)]))
             (defn f [a b c] (blind))",
            "(ns app (:refer-clojure :rename {IEquiv Eq}))
             (extend-type Symbol Eq (-equiv [a b] true))",
        ] {
            assert!(
                !super::eligible(&[macros.clone(), file("app", source)]),
                "{source}"
            );
        }
        let maker = file(
            "maker",
            "(ns maker) (defmacro install [] '(c/defmacro m [] (js/alert 1)))",
        );
        let caller = file(
            "app",
            "(ns app (:require [cljs.core :as c] [maker :as mk])) (mk/install) (m)",
        );
        assert!(!super::eligible(&[maker, caller]));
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
            "(defmacro m [inc] (list 'quote (mapv inc [{:x 7}])))",
            "(defmacro m [& xs] (let [inc :x] (map inc xs)))",
            "(defmacro m [f] (into [] f []))",
            r#"(defmacro m [] (get-in {"x" 42} "x"))"#,
            "(defmacro m [] (let [v [1]] (identical? v (into v []))))",
            "(defmacro m [& xs] (first (map inc xs)))",
            "(defmacro m [& xs] (if (seq xs) (recur []) (vec (map inc xs))))",
            "(defmacro m [s] `(vector ~@s))",
            "(defmacro m [] `(list (clojure.core/unquote (js/Math.abs -3))))",
            "(defmacro m [] (gensym 42))",
            r#"(defmacro m [] (gensym "ns/x"))"#,
            "(defmacro m [x] `(list ~(js/alert x)))",
            "(defn pair [x] (js/Array. x)) (defmacro m [x] (pair x))",
            "(defn inc [x] (js/alert x)) (defmacro m [x] (inc x))",
            "(defmacro m [x] (do (defmacro other [] 2) x))",
        ] {
            assert!(!accepts(source), "{source}");
        }
    }
}
