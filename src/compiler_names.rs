//! Static compiler macro/name classification, independent of evaluator state.
pub fn core_macro(name: &str) -> bool {
    matches!(
        name,
        "defmulti"
            | "defmethod"
            | "let"
            | "doto"
            | "js-obj"
            | "hash-map"
            | "js-fn?"
            | "memfn"
            | "amap"
            | "areduce"
            | ".."
            | "fn"
            | "defn"
            | "defn-"
            | "defmacro"
            | "if-not"
            | "when"
            | "when-not"
            | "comment"
            | "cond"
            | "assert"
            | "condp"
            | "while"
            | "dotimes"
            | "for"
            | "lazy-cat"
            | "selector"
            | "ns-publics"
            | "ns-interns"
            | "ns-imports"
            | "ns-refers"
            | "doseq"
            | "when-first"
            | "and"
            | "or"
            | "->"
            | "->>"
            | "as->"
            | "some->"
            | "some->>"
            | "cond->"
            | "cond->>"
            | "if-let"
            | "when-let"
            | "if-some"
            | "when-some"
            | "loop"
            | "case"
            | "letfn"
            | "vswap!"
            | "caching-hash"
            | "with-in-str"
            | "js-debugger"
            | "js-comment"
            | "locking"
            | "time"
            | "simple-benchmark"
            | "unchecked-max"
            | "unchecked-min"
    )
}

// These forms are lowered directly by the compiler analyzer.
/// The declaration bundles the analyzer owns, which syntax quote qualifies as
/// `cljs.core` names like upstream's macros of the same names.
pub fn is_declaration_macro(name: &str) -> bool {
    matches!(
        name,
        "deftype"
            | "defrecord"
            | "defprotocol"
            | "extend-type"
            | "extend-protocol"
            | "reify"
            | "specify!"
            | "specify"
            | "defmacro"
    )
}

pub fn is_definition_macro(namespace: &str, name: &str) -> bool {
    matches!(namespace, "cljs.core" | "clojure.core")
        && matches!(
            name,
            "defmulti"
                | "defmethod"
                | "delay"
                | "lazy-seq"
                | "defonce"
                | "declare"
                | "goog-define"
                | "binding"
                | "with-redefs"
                | "resolve"
                | "exists?"
                | "with-out-str"
                | "this-as"
                | "js-arguments"
                | "copy-arguments"
                | "await"
        )
}
