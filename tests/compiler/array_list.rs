//! Conformance and slicing tests for `cljs.core/array-list` and
//! `cljs.core/ArrayList` (light-cljs-1243).

use super::optimization::execute;
use light_cljs::analyzer::AnalysisOptions;
use light_cljs::compiler::analyze_namespace_entry_with_provider;
use light_cljs::runtime_manifest::RuntimeManifest;
use light_cljs::source_provider::{LoadError, LoadRequest, SourceInput};
use light_cljs::{
    ApplicationOptions, MacroHost, OptimizationLevel, Program, analyze, parse, prepare_application,
};

fn program(source: &str) -> Program {
    analyze(source, &parse(source).unwrap()).unwrap_or_else(|error| panic!("{source}\n{error}"))
}

fn every_level(source: &str, expected: &str) {
    let program = program(source);
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            execute(&format!("console.log({js});")),
            format!("{expected}\n"),
            "at {level}: {source}"
        );
    }
}

fn kept_units(source: &str) -> Vec<&'static str> {
    let manifest = RuntimeManifest::embedded();
    let prepared = prepare_application(
        &program(source),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.retention();
    report
        .units
        .iter()
        .map(|unit| manifest.unit(unit.unit).name)
        .collect()
}

#[test]
fn array_list_acceptance_expression_at_every_level() {
    let source = "(pr-str (let [l (array-list)] \
                    (.add l 1) \
                    (.add l 2) \
                    [(.size l) (.isEmpty l) (vec (.toArray l)) (do (.clear l) (.size l))]))";
    every_level(source, "[2 false [1 2] 0]");
}

#[test]
fn array_list_methods_constructors_instance_and_protocols() {
    let body = r#"(let [l (array-list)
                        empty-before [(.size l) (.isEmpty l) (array? (.toArray l)) (vec (.toArray l))]
                        r1 (.add l :a)
                        r2 (.add l nil)
                        r3 (.add l 42)
                        snap (.toArray l)
                        filled [r1 r2 r3 (.size l) (.isEmpty l) (vec snap)]
                        _ (.clear l)
                        after-clear [(.size l) (.isEmpty l) (vec (.toArray l)) (vec snap)]
                        _ (.add l :after)
                        reused [(.size l) (.isEmpty l) (vec (.toArray l))]
                        from-ctor (ArrayList. #js [10 20])
                        _ (.add from-ctor 30)
                        from-new (new cljs.core/ArrayList #js [:x])
                        a (cljs.core/array-list)
                        b (clojure.core/array-list)
                        _ (.add a 1)
                        via-fn (apply array-list [])]
                    [empty-before
                     filled
                     after-clear
                     reused
                     [(vec (.toArray from-ctor)) (.size from-ctor) (vec (.-arr from-new))]
                     [(instance? ArrayList l)
                      (instance? cljs.core/ArrayList from-ctor)
                      (instance? cljs.core.ArrayList from-new)
                      (instance? ArrayList via-fn)
                      (instance? ArrayList [])
                      (= (type l) ArrayList)]
                     [(.size a) (.size b) (identical? a b)]])"#;
    let expected = "[[0 true true []] \
                    [1 2 3 3 false [:a nil 42]] \
                    [0 true [] [:a nil 42]] \
                    [1 false [:after]] \
                    [[10 20 30] 3 [:x]] \
                    [true true true true false true] \
                    [1 0 false]]";
    every_level(&format!("(pr-str {body})"), expected);
    // Protocol extension and macro execution see the same ArrayList type.
    let proto = r#"(defprotocol BufferKind (buffer-kind [x]))
                   (extend-type ArrayList BufferKind (buffer-kind [this] [:al (.size this)]))
                   (defmulti kind-of type)
                   (defmethod kind-of ArrayList [x] (.isEmpty x))
                   (defmacro macro-al []
                     (let [m (array-list)]
                       (.add m 7)
                       (.add m 8)
                       (list 'quote [(.size m) (vec (.toArray m)) (instance? ArrayList m)])))
                   (pr-str (let [l (array-list)]
                             (.add l :k)
                             [(buffer-kind l) (kind-of l) (kind-of (array-list)) (macro-al)]))"#;
    every_level(proto, "[[:al 1] false true [2 [7 8] true]]");
}

#[test]
fn array_list_works_inside_let_loop_in_compiled_namespace() {
    let source = r#"(ns demo.buffer)

(defn chunk-by-size [n xs]
  (let [buf (array-list)]
    (loop [s (seq xs) out []]
      (if-not s
        (if (.isEmpty buf)
          out
          (let [tail (vec (.toArray buf))]
            (.clear buf)
            (conj out tail)))
        (do
          (.add buf (first s))
          (if (== (.size buf) n)
            (let [batch (vec (.toArray buf))]
              (.clear buf)
              (recur (next s) (conj out batch)))
            (recur (next s) out)))))))

(defn main []
  (let [al (array-list)]
    (.add al 1)
    (.add al 2)
    [(chunk-by-size 2 [1 2 3 4 5])
     (instance? ArrayList al)
     (.size al)
     (do (.clear al) (.isEmpty al))]))

(pr-str (main))
"#;
    let provider = |request: &LoadRequest| -> Result<Option<SourceInput>, LoadError> {
        let namespace = String::from_utf16_lossy(request.namespace.name());
        if namespace == "demo.buffer" {
            Ok(Some(SourceInput::new("demo/buffer.cljs", source)))
        } else {
            Ok(None)
        }
    };
    let program = analyze_namespace_entry_with_provider(
        "demo.buffer",
        &provider,
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            execute(&format!("console.log({js});")),
            "[[[1 2] [3 4] [5]] true 2 true]\n",
            "at {level}"
        );
    }
}

#[test]
fn array_list_units_are_omitted_at_advanced_when_unused() {
    let unused = kept_units("(js/console.log (+ 1 2))");
    assert!(
        !unused.contains(&"ArrayList") && !unused.contains(&"arrayList"),
        "unused program should not keep ArrayList units: {unused:?}"
    );
    let used = kept_units("(let [l (array-list)] (.add l 1) (js/console.log (.size l)))");
    assert!(
        used.contains(&"ArrayList") && used.contains(&"arrayList"),
        "program using array-list should keep ArrayList and arrayList: {used:?}"
    );
}
