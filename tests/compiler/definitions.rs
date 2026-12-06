//! Var predicates, resolution, defonce, declarations and exists? checks.

/// Complete sources in both compiler phases and both host lifecycles, each run in
/// the embedded engine and Node (see `tests/support/phase_oracle.rs`).
mod phase_oracles {
    use crate::phase_oracle::{Case, run};

    #[test]
    fn definition_test_bodies() {
        run(&[
            Case::expression(
                "var-predicate",
                include_str!("../fixtures/phase-oracles/definitions/var-predicate.cljs"),
            ),
            Case::expression(
                "resolve",
                include_str!("../fixtures/phase-oracles/definitions/resolve.cljs"),
            ),
            Case::expression(
                "defonce-cljs-3333",
                include_str!("../fixtures/phase-oracles/definitions/defonce-cljs-3333.cljs"),
            ),
        ]);
    }

    #[test]
    fn declarations() {
        run(&[
            Case::observed_during_expansion(
                "declare-forward",
                include_str!("../fixtures/phase-oracles/definitions/declare-forward.cljs"),
                r#"{"id":"declare-forward","outcome":{"status":"returned","value":true},"trace":[],"stdout":""}"#,
            ),
            Case::observed_during_expansion(
                "declare-after",
                include_str!("../fixtures/phase-oracles/definitions/declare-after.cljs"),
                r#"{"id":"declare-after","outcome":{"status":"returned","value":true},"trace":[],"stdout":""}"#,
            ),
            Case::observed_during_expansion(
                "exists",
                include_str!("../fixtures/phase-oracles/definitions/exists.cljs"),
                r#"{"id":"exists","outcome":{"status":"returned","value":true},"trace":[],"stdout":""}"#,
            ),
            Case::observed_during_expansion(
                "declare-result",
                include_str!("../fixtures/phase-oracles/definitions/declare-result.cljs"),
                r#"{"id":"declare-result","outcome":{"status":"returned","value":true},"trace":[],"stdout":""}"#,
            ),
        ]);
    }
}

#[test]
fn exists_before_defrecord_resolves_factories_at_every_level() {
    assert_eq!(
        super::optimization::json_at_every_level(
            "(def log (array))
             (.push log (exists? cljs.user/->Foo))
             (.push log (exists? cljs.user/map->Foo))
             (.push log (exists? cljs.user/Foo))
             (.push log (exists? ->Bar))
             (.push log (exists? map->Bar))
             (.push log (exists? Bar))
             (.push log (nil? (resolve 'cljs.user/->Baz)))
             (defrecord Foo [x])
             (defrecord Bar [y])
             (defrecord Baz [z])
             (def made-pos (->Foo 1))
             (def made-map (map->Foo {:x 2}))
             (def made-bar-pos (->Bar 3))
             (def made-bar-map (map->Bar {:y 4}))
             (def made-baz (->Baz 5))
             (array (aget log 0) (aget log 1) (aget log 2)
                    (aget log 3) (aget log 4) (aget log 5)
                    (aget log 6)
                    (exists? cljs.user/->Foo) (exists? cljs.user/map->Foo) (exists? cljs.user/Foo)
                    (exists? ->Bar) (exists? map->Bar) (exists? Bar)
                    (instance? Foo made-pos) (instance? Foo made-map)
                    (instance? Bar made-bar-pos) (instance? Bar made-bar-map)
                    (instance? Baz made-baz)
                    (:x made-pos) (:x made-map) (:y made-bar-pos) (:y made-bar-map) (:z made-baz)
                    (identical? (deref (var ->Foo)) ->Foo)
                    (identical? (deref (var map->Foo)) map->Foo)
                    (identical? (deref (resolve '->Foo)) ->Foo))"
        ),
        "[false,false,false,false,false,false,true,true,true,true,true,true,true,true,true,true,true,true,1,2,3,4,5,true,true,true]\n"
    );
}

#[test]
fn exists_before_deftype_resolves_factory_at_every_level() {
    assert_eq!(
        super::optimization::json_at_every_level(
            "(def log (array))
             (.push log (exists? cljs.user/->T))
             (.push log (exists? cljs.user/T))
             (.push log (exists? ->U))
             (.push log (exists? U))
             (deftype T [x])
             (deftype U [y])
             (def made-t (->T 7))
             (def made-u (->U 8))
             (array (aget log 0) (aget log 1) (aget log 2) (aget log 3)
                    (exists? cljs.user/->T) (exists? cljs.user/T)
                    (exists? ->U) (exists? U)
                    (instance? T made-t) (instance? U made-u)
                    (.-x made-t) (.-y made-u))"
        ),
        "[false,false,false,false,true,true,true,true,true,true,7,8]\n"
    );
}

#[test]
fn exists_before_def_defn_declare_defprotocol_at_every_level() {
    assert_eq!(
        super::optimization::json_at_every_level(
            "(def log (array))
             (.push log (exists? cljs.user/v))
             (.push log (exists? v2))
             (def v 10)
             (def v2 11)
             (.push log (exists? cljs.user/f))
             (.push log (exists? f2))
             (defn f [n] (+ n 1))
             (defn f2 [n] (+ n 2))
             (.push log (exists? cljs.user/d))
             (.push log (exists? d2))
             (declare d d2)
             (.push log (exists? cljs.user/d))
             (.push log (exists? d2))
             (defn read-d [] (+ d d2))
             (def d 20)
             (def d2 21)
             (.push log (exists? cljs.user/P))
             (.push log (exists? cljs.user/pm))
             (.push log (exists? Q))
             (.push log (exists? qm))
             (defprotocol P (pm [this]))
             (defprotocol Q (qm [this]))
             (extend-type number
               P (pm [n] (+ n 100))
               Q (qm [n] (+ n 200)))
             (array (aget log 0) (aget log 1) (exists? cljs.user/v) (exists? v2) v v2
                    (aget log 2) (aget log 3) (exists? cljs.user/f) (exists? f2) (f 4) (f2 4)
                    (aget log 4) (aget log 5) (aget log 6) (aget log 7)
                    (exists? cljs.user/d) (exists? d2) (read-d)
                    (aget log 8) (aget log 9) (aget log 10) (aget log 11)
                    (exists? cljs.user/P) (exists? cljs.user/pm) (exists? Q) (exists? qm)
                    (satisfies? P 5) (satisfies? Q 5) (pm 5) (qm 5))"
        ),
        "[false,false,true,true,10,11,false,false,true,true,5,6,false,false,false,false,true,true,41,false,false,false,false,true,true,true,true,true,true,105,205]\n"
    );
}

#[test]
fn exists_and_loadable_across_namespaces_before_defrecord_and_deftype() {
    use light_cljs::analyzer::AnalysisOptions;
    use light_cljs::compiler::analyze_namespace_entry_with_sources;
    use light_cljs::{ApplicationOptions, MacroHost, OptimizationLevel, prepare_application};
    use std::fs;

    let dir = crate::temp_dir::TempDir::new("exists-cross-ns-defrecord");
    let root = dir.join("src");
    fs::create_dir_all(root.join("demo")).unwrap();
    fs::write(
        root.join("demo/probe.cljs"),
        "(ns demo.probe)\n\
         (def log (array))\n\
         (.push log (exists? demo.types/->Foo))\n\
         (.push log (exists? demo.types/map->Foo))\n\
         (.push log (exists? demo.types/->Bar))\n",
    )
    .unwrap();
    fs::write(
        root.join("demo/types.cljs"),
        "(ns demo.types)\n\
         (defrecord Foo [x])\n\
         (deftype Bar [y])\n\
         (def made-pos (->Foo 1))\n\
         (def made-map (map->Foo {:x 2}))\n\
         (def made-bar (->Bar 3))\n",
    )
    .unwrap();
    fs::write(
        root.join("demo/core.cljs"),
        "(ns demo.core (:require [demo.probe :as probe] [demo.types :as types]))\n\
         (array (aget probe/log 0) (aget probe/log 1) (aget probe/log 2)\n\
                (exists? demo.types/->Foo) (exists? demo.types/map->Foo) (exists? demo.types/->Bar)\n\
                (instance? types/Foo types/made-pos) (instance? types/Foo types/made-map)\n\
                (instance? types/Bar types/made-bar)\n\
                (:x types/made-pos) (:x types/made-map) (.-y types/made-bar)\n\
                (:x (types/->Foo 10)) (:x (types/map->Foo {:x 20})) (.-y (types/->Bar 30)))\n",
    )
    .unwrap();

    let (program, _) = analyze_namespace_entry_with_sources(
        "demo.core",
        std::slice::from_ref(&root),
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap();
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        let out = super::optimization::execute(&format!("console.log(JSON.stringify({js}));"));
        assert_eq!(
            out, "[false,false,false,true,true,true,true,true,true,1,2,3,10,20,30]\n",
            "at {level}"
        );
    }

    // `light.lazy/loadable` also reserves globals before the target namespace
    // is analyzed; record and type factories must resolve as defined targets.
    fs::write(
        root.join("demo/lazy_entry.cljs"),
        "(ns demo.lazy-entry (:require [light.lazy :as lazy]))\n\
         (def pos-target (lazy/loadable demo.types/->Foo))\n\
         (def map-target (lazy/loadable demo.types/map->Foo))\n\
         (def type-target (lazy/loadable demo.types/->Bar))\n",
    )
    .unwrap();
    analyze_namespace_entry_with_sources(
        "demo.lazy-entry",
        std::slice::from_ref(&root),
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap();
}

#[test]
fn exists_in_compile_half_before_defrecord_in_runtime_half_at_every_level() {
    use light_cljs::analyzer::AnalysisOptions;
    use light_cljs::compiler::analyze_namespace_entry_with_sources;
    use light_cljs::{ApplicationOptions, MacroHost, OptimizationLevel, prepare_application};
    use std::fs;

    let dir = crate::temp_dir::TempDir::new("exists-two-file-defrecord");
    let root = dir.join("src");
    fs::create_dir_all(root.join("demo")).unwrap();
    fs::write(
        root.join("demo/split.cljc"),
        "(ns demo.split)\n\
         (def log (array))\n\
         (.push log (exists? demo.split/->Foo))\n\
         (.push log (exists? demo.split/map->Foo))\n\
         (.push log (exists? demo.split/->Bar))\n",
    )
    .unwrap();
    fs::write(
        root.join("demo/split.cljs"),
        "(ns demo.split)\n\
         (defrecord Foo [x])\n\
         (deftype Bar [y])\n\
         (def made-pos (->Foo 1))\n\
         (def made-map (map->Foo {:x 2}))\n\
         (def made-bar (->Bar 3))\n\
         (array (aget log 0) (aget log 1) (aget log 2)\n\
                (exists? demo.split/->Foo) (exists? demo.split/map->Foo) (exists? demo.split/->Bar)\n\
                (instance? Foo made-pos) (instance? Foo made-map) (instance? Bar made-bar)\n\
                (:x made-pos) (:x made-map) (.-y made-bar))\n",
    )
    .unwrap();

    let (program, _) = analyze_namespace_entry_with_sources(
        "demo.split",
        std::slice::from_ref(&root),
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap();
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        let out = super::optimization::execute(&format!("console.log(JSON.stringify({js}));"));
        assert_eq!(
            out, "[false,false,false,true,true,true,true,true,true,1,2,3]\n",
            "at {level}"
        );
    }
}
