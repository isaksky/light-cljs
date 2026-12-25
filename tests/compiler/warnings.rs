//! Public compiler diagnostics are collected separately from runtime outcomes.
use crate::temp_dir::TempDir;
use light_cljs::analyzer::{AnalysisOptions, AnalysisWarning, analyze_with_warnings};
use light_cljs::{analyze, parse};

fn warnings(source: &str, arrays: bool) -> Vec<AnalysisWarning> {
    let mut warnings = Vec::new();
    let program = analyze_with_warnings(
        source,
        &parse(source).unwrap(),
        AnalysisOptions {
            warning_mode: true,
            checked_arrays: arrays,
            ..AnalysisOptions::default()
        },
        &mut warnings,
    )
    .unwrap();
    assert!(!program.exprs.is_empty());
    for warning in &warnings {
        assert!(warning.span.start <= warning.span.end && warning.span.end <= source.len());
        assert_eq!(warning.source_index, 0);
    }
    warnings
}
fn messages(source: &str) -> Vec<String> {
    warnings(source, false)
        .into_iter()
        .map(|warning| warning.message)
        .collect()
}

#[test]
fn warning_mode_retains_strict_default_and_reports_before_later_failure() {
    let source = "(do (defn f [] missing) (quote))";
    assert!(analyze(source, &parse(source).unwrap()).is_err());
    let mut diagnostics = Vec::new();
    let error = analyze_with_warnings(
        source,
        &parse(source).unwrap(),
        AnalysisOptions {
            warning_mode: true,
            checked_arrays: false,
            ..AnalysisOptions::default()
        },
        &mut diagnostics,
    )
    .unwrap_err();
    assert!(format!("{error:?}").contains("quote"));
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].kind, "undeclared-var");
    assert_eq!(
        diagnostics[0].message,
        "Use of undeclared Var cljs.user/missing"
    );
    let source = "(fn ([x] x) ([x] x))";
    assert!(analyze(source, &parse(source).unwrap()).is_err());
    assert_eq!(warnings(source, false)[0].kind, "overload-arity");
}

#[test]
fn warnings_flag_emits_named_type_methods_with_forward_vars() {
    let source = "(deftype T [x] ICounted (-count [_] (later x)))\n\
                  (defprotocol P (f [this]))\n\
                  (defrecord R [x] P (f [_] ((fn [] (later x)))))\n\
                  (defn later [x] (inc x))\n\
                  (js/console.log (count (->T 1)) (f (->R 2)))";
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "compile", "--warnings", "-e", source])
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    let starts = source.match_indices("(later ").map(|(start, _)| start + 1);
    let expected: String = starts
        .zip([(1, 38), (3, 36)])
        .map(|(start, (line, column))| {
            format!(
                "WARNING: <text>.cljc:{line}:{column}: Use of undeclared Var cljs.user/later \
                 [undeclared-var] (bytes {start}..{})\n",
                start + "later".len()
            )
        })
        .collect();
    assert_eq!(stderr, expected);
    let js = String::from_utf8(output.stdout).unwrap();
    assert_eq!(crate::canonical_json::node_stdout(&js), "2 3\n");
}

#[test]
fn arithmetic_types_join_loop_recur_and_exclude_nonreturning_throw_paths() {
    assert_eq!(
        messages("(loop [x \"a\"] (if (identical? \"a\" x) (recur true) (+ 3 x)))"),
        ["cljs.core/+, all arguments must be numbers, got [number #{boolean string}] instead"]
    );
    assert!(messages("(loop [x \"a\"] (if (identical? \"a\" x) (recur 1) (+ 3 x)))").is_empty());
    assert!(messages("(+ 1 2 (try (throw (throw 2)) (catch :default _ 1)))").is_empty());
    assert_eq!(
        messages("(+ 1 2 (try (throw (throw 2)) (catch :default _ \"1\")))"),
        ["cljs.core/+, all arguments must be numbers, got [number string] instead"]
    );
    assert!(messages("(fn [x] (+ x 1))").is_empty());
}

#[test]
fn numeric_warning_order_and_unary_division_preserve_source_operations() {
    assert_eq!(
        messages("(do (+ \"a\") (- \"a\") (/ \"a\") (* \"a\"))"),
        [
            "cljs.core/+, all arguments must be numbers, got [string] instead",
            "cljs.core/-, all arguments must be numbers, got [string] instead",
            "cljs.core//, all arguments must be numbers, got [number string] instead",
            "cljs.core/*, all arguments must be numbers, got [string] instead",
        ]
    );
}

#[test]
fn checked_array_warnings_use_inferred_receivers_and_are_opt_in() {
    let source = "(and true (or (aget (js-obj \"foo\" 1) \"foo\") 2))";
    assert!(warnings(source, false).is_empty());
    let found = warnings(source, true);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, "invalid-array-access");
    assert_eq!(
        found[0].message,
        "cljs.core/aget, arguments must be an array followed by numeric indices, got [object string] instead (consider goog.object/get for object access)"
    );
    assert!(
        warnings(
            "(let [^objects arr (into-array [1 2 3])] (aget arr 0))",
            true
        )
        .is_empty()
    );
    assert!(warnings("(fn [arr i] (aget arr i))", true).is_empty());
    assert_eq!(warnings("(aset (js-obj) \"a\" 2)", true).len(), 1);
}

#[test]
fn declared_arglists_and_overload_warnings_keep_definition_names() {
    assert_eq!(
        messages("(do (declare ^{:arglists '([x y])} foo) (defn foo [x]))"),
        ["cljs.user/foo declared arglists ([x y]) mismatch defined arglists ([x])"]
    );
    assert_eq!(
        messages("(defn myfun ([& x] x) ([& xs] xs))"),
        [
            "myfun: Can't have more than 1 variadic overload",
            "myfun: Can't have 2 overloads with same arity"
        ]
    );
    assert_eq!(
        warnings("(defn myfun ([x] x) ([& xs] xs))", false)[0].kind,
        "variadic-max-arity"
    );
}

#[test]
fn record_factory_and_constructor_arities_have_different_valid_signatures() {
    assert_eq!(
        messages("(do (defrecord Foo [a]) (:a (->Foo)))"),
        ["Wrong number of args (0) passed to cljs.user/->Foo"]
    );
    assert!(messages("(do (defrecord Foo [a]) (Foo. nil) (Foo. nil nil nil))").is_empty());
    assert_eq!(
        messages("(do (defrecord Foo [a]) (Foo. nil nil))"),
        ["Wrong number of args (2) passed to Foo"]
    );
    // A namespace that defines a macro drains its units at its end; the
    // record's fields are known before.
    assert_eq!(
        messages("(do (defmacro unused [] nil) (defrecord Foo [a]) (Foo. nil nil))"),
        ["Wrong number of args (2) passed to Foo"]
    );
}

#[test]
fn arity_index_keeps_metadata_overloads_variadics_and_redefinition_union() {
    let source = "(let [] (def f ^{:doc \"f\"} (fn ([x] x) ([x y & more] more))) (f) (f 1) (f 1 2) (f 1 2 3) (def f (fn [] nil)) (f))";
    assert!(
        messages(source).is_empty(),
        "all declaration arities remain visible"
    );
    assert_eq!(
        messages("(let [] (def f ^{:doc \"f\"} (fn [x y] x)) (f 1))"),
        ["Wrong number of args (1) passed to cljs.user/f"]
    );
}

#[test]
fn local_shadowing_earmuffs_and_unbound_destructuring_are_public_diagnostics() {
    assert_eq!(
        warnings("(fn [foo] (let [x js/foo] (println x)))", false)[0].kind,
        "js-shadowed-by-local"
    );
    assert!(warnings("(fn [foo] foo)", false).is_empty());
    assert_eq!(
        warnings("(def *foo* 1)", false)[0].kind,
        "non-dynamic-earmuffed-var"
    );
    assert!(warnings("(def ^:dynamic *foo* 1)", false).is_empty());
    for source in [
        "(let [{:keys! [a & :b]} {:a 1 :b 2}] b)",
        "(let [{:syms! [a & 'b]} '{a 1 b 2}] b)",
        "(let [{:strs! [a & \"b\"]} {\"a\" 1 \"b\" 2}] b)",
        "(let [{:keys [a] :or {b 2}} {:a 1}] [a b])",
    ] {
        assert_eq!(messages(source), ["Use of undeclared Var cljs.user/b"]);
    }
}

/// A macro may call a helper its namespace declares first and defines after
/// the macro's uses, as cuerdas.core's `unsafe-concat` calls its `repeat`:
/// upstream loads the `.cljc` file as Clojure before its macros expand. With
/// warnings on as off, the namespace's deferred units are analyzed once its
/// top-level forms are, and a later source failure is still reported after
/// the warnings of the forms before it.
#[test]
fn warning_mode_macros_call_later_definitions_of_their_namespace() {
    use std::fs;
    let root = TempDir::new("forward-helper");
    fs::create_dir_all(root.join("app")).unwrap();
    let header = "(ns app.text (:refer-clojure :exclude [repeat]))\n\
                  (declare repeat)\n\
                  (defmacro stars [& xs] (repeat \"*\" (count xs)))\n";
    let helper = "(defn repeat [s n] (apply str (clojure.core/repeat n s)))\n";
    let compile = |warning_mode| {
        let mut diagnostics = Vec::new();
        let js = light_cljs::compiler::compile_namespace_with_warnings(
            "app.text",
            std::slice::from_ref(root.path()),
            AnalysisOptions {
                warning_mode,
                ..AnalysisOptions::default()
            },
            &mut diagnostics,
        );
        (js, diagnostics)
    };
    fs::write(
        root.join("app/text.cljc"),
        format!(
            "{header}(defn three [] (stars 1 2 3))\n(def two (stars 1 2))\n{helper}\
             (js/console.log (three) two (repeat \"ab\" 2))"
        ),
    )
    .unwrap();
    for warning_mode in [false, true] {
        let (js, diagnostics) = compile(warning_mode);
        let js = js.unwrap_or_else(|error| panic!("warning mode {warning_mode}: {error}"));
        assert!(diagnostics.is_empty(), "{diagnostics:#?}");
        let output = crate::node::eval(&js).unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8(output.stdout).unwrap(), "*** ** abab\n");
    }

    // `three`'s macro cannot call `repeat` before the failure defines it, so
    // the failure is the error, after the warnings of the forms before it in
    // source order: a deferred unit's, then a top-level form's.
    fs::write(
        root.join("app/text.cljc"),
        format!(
            "{header}(defn warned [] missing)\n(js/console.log top-missing)\n\
             (defn three [] (stars 1 2 3))\n(quote)\n{helper}"
        ),
    )
    .unwrap();
    let (error, diagnostics) = compile(true);
    let error = error.unwrap_err().to_string();
    assert!(error.contains("quote"), "{error}");
    assert!(!error.contains("unavailable definition"), "{error}");
    assert_eq!(
        diagnostics
            .iter()
            .map(|w| (w.kind, w.message.as_str()))
            .collect::<Vec<_>>(),
        [
            ("undeclared-var", "Use of undeclared Var app.text/missing"),
            (
                "undeclared-var",
                "Use of undeclared Var app.text/top-missing"
            )
        ]
    );
}

/// In warning mode a namespace that defines macros drains its units at its
/// end. Its reader context still names its macros afterwards, although each
/// appended unit restores the context of its snapshot. A unit that fails
/// there ends the warnings at its own form's, as a drain after every form
/// did: a later form's warning is not reported.
#[test]
fn warning_mode_units_drained_at_the_end_keep_macros_and_stop_warnings_at_a_failure() {
    use std::fs;
    let root = TempDir::new("end-drain");
    fs::create_dir_all(root.join("app")).unwrap();
    let options = AnalysisOptions {
        warning_mode: true,
        ..AnalysisOptions::default()
    };
    fs::write(
        root.join("app/m.cljs"),
        "(ns app.m) (defmacro one [] 1) (def value (one)) (defmacro two [] 2)",
    )
    .unwrap();
    let mut diagnostics = Vec::new();
    let program = light_cljs::compiler::analyze_namespace_entry(
        "app.m",
        std::slice::from_ref(root.path()),
        &mut light_cljs::MacroHost::new(),
        options,
        &mut diagnostics,
    )
    .unwrap();
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    assert_eq!(program.reader_contexts["app.m"].macros, ["one", "two"]);

    fs::write(
        root.join("app/m.cljs"),
        "(ns app.m) (defmacro one [] 1)\n(defn warned [] missing)\n\
         (defn bad [] (quote))\n(js/console.log later-missing)",
    )
    .unwrap();
    let mut diagnostics = Vec::new();
    let error = light_cljs::compiler::analyze_namespace_entry(
        "app.m",
        std::slice::from_ref(root.path()),
        &mut light_cljs::MacroHost::new(),
        options,
        &mut diagnostics,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("quote"), "{error}");
    assert_eq!(
        diagnostics
            .iter()
            .map(|w| (w.kind, w.message.as_str()))
            .collect::<Vec<_>>(),
        [("undeclared-var", "Use of undeclared Var app.m/missing")]
    );
}

#[test]
fn units_drained_at_the_end_keep_later_macros_in_the_reader_context_in_every_mode() {
    use std::fs;
    let root = TempDir::new("end-drain-macros");
    fs::create_dir_all(root.join("app")).unwrap();
    fs::write(
        root.join("app/m.cljs"),
        "(ns app.m) (defmacro one [] 1) (def value (one)) (defmacro two [] 2)",
    )
    .unwrap();
    for warning_mode in [false, true] {
        let mut diagnostics = Vec::new();
        let program = light_cljs::compiler::analyze_namespace_entry(
            "app.m",
            std::slice::from_ref(root.path()),
            &mut light_cljs::MacroHost::new(),
            AnalysisOptions {
                warning_mode,
                ..AnalysisOptions::default()
            },
            &mut diagnostics,
        )
        .unwrap();
        assert!(diagnostics.is_empty(), "{diagnostics:#?}");
        assert_eq!(
            program.reader_contexts["app.m"].macros,
            ["one", "two"],
            "warning mode {warning_mode}"
        );
    }
}

#[test]
fn namespace_private_access_and_reserved_alias_have_structured_locations() {
    use std::fs;
    let root = TempDir::new("warnings");
    fs::create_dir_all(root.join("cljs")).unwrap();
    fs::write(
        root.join("a.cljs"),
        "(ns a) (def ^:private value 3) (defn- f [x] x)",
    )
    .unwrap();
    fs::write(
        root.join("b.cljs"),
        "(ns b (:require [a])) (a/f 1) (#'a/f 1) a/value @#'a/value",
    )
    .unwrap();
    let options = AnalysisOptions {
        warning_mode: true,
        checked_arrays: false,
        ..AnalysisOptions::default()
    };
    let mut diagnostics = Vec::new();
    light_cljs::compiler::compile_namespace_with_warnings(
        "b",
        std::slice::from_ref(root.path()),
        options,
        &mut diagnostics,
    )
    .unwrap();
    assert_eq!(
        diagnostics
            .iter()
            .map(|w| w.message.as_str())
            .collect::<Vec<_>>(),
        [
            "a is a single segment namespace",
            "b is a single segment namespace",
            "var: a/f is not public",
            "var: a/value is not public"
        ]
    );
    assert_eq!(diagnostics[0].kind, "single-segment-namespace");
    assert_eq!(diagnostics[0].source_index, 0);
    assert_eq!(diagnostics[0].span, 4..5);
    assert_eq!(diagnostics[1].kind, "single-segment-namespace");
    assert_eq!(diagnostics[1].source_index, 1);
    assert!(
        diagnostics
            .iter()
            .skip(2)
            .all(|w| w.source_index == 1 && w.kind == "private-var-access")
    );
    fs::write(root.join("cljs/js.cljs"), "(ns cljs.js)").unwrap();
    fs::write(root.join("b.cljs"), "(ns b (:require [cljs.js :as js]))").unwrap();
    assert!(light_cljs::compile_namespace("b", std::slice::from_ref(root.path())).is_err());
    diagnostics.clear();
    light_cljs::compiler::compile_namespace_with_warnings(
        "b",
        std::slice::from_ref(root.path()),
        options,
        &mut diagnostics,
    )
    .unwrap();
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(diagnostics[0].kind, "single-segment-namespace");
    assert_eq!(diagnostics[0].message, "b is a single segment namespace");
    assert_eq!(diagnostics[1].kind, "js-used-as-alias");
    assert_eq!(
        diagnostics[1].message,
        "In [cljs.js :as js], the alias name js is reserved for JavaScript interop"
    );
}

#[test]
fn nested_namespace_operations_report_context_and_require_can_be_shadowed() {
    for (source, expected) in [
        (
            "(def foo (ns foo.core (:require [clojure.set :as set])))",
            "Namespace declarations must appear at the top-level.",
        ),
        (
            "(fn [] (ns nested))",
            "Namespace declarations must appear at the top-level.",
        ),
        (
            "(let [x 1] (ns* (:require 'library)))",
            "Namespace declarations must appear at the top-level.",
        ),
        (
            "(fn [] (require 'library))",
            "Calls to `require` must appear at the top-level.",
        ),
    ] {
        let error = analyze(source, &parse(source).unwrap()).unwrap_err();
        assert!(format!("{error}").contains(expected), "{source}: {error}");
    }
    assert!(messages("(let [require (fn [x] x)] (require 1))").is_empty());
}

#[test]
fn pure_function_expansion_locates_forward_reference_at_original_symbol() {
    let source = "(def f (fn [] future)) (def future 1) (f)";
    let error = analyze(source, &parse(source).unwrap()).unwrap_err();
    assert_eq!(&source[error.span], "future");
    let reports = warnings(source, false);
    let forward = reports.iter().find(|w| w.kind == "undeclared-var").unwrap();
    assert_eq!(&source[forward.span.clone()], "future");
}

#[test]
fn deferred_warning_placeholders_reuse_later_definition_identity() {
    let source = "(defn f [] future) (def future 42) (f)";
    let mut warnings = vec![];
    let program = analyze_with_warnings(
        source,
        &parse(source).unwrap(),
        AnalysisOptions {
            warning_mode: true,
            checked_arrays: false,
            ..AnalysisOptions::default()
        },
        &mut warnings,
    )
    .unwrap();
    assert_eq!(
        program
            .globals
            .iter()
            .filter(|g| g.name == "future")
            .count(),
        1
    );
    assert_eq!(
        warnings
            .iter()
            .filter(|w| w.kind == "undeclared-var")
            .count(),
        1
    );
    #[cfg(light_native)]
    {
        let evaluator = light_cljs::evaluator::Evaluator::new(Default::default()).unwrap();
        assert_eq!(
            evaluator
                .number(evaluator.evaluate(&program).unwrap())
                .unwrap(),
            42.0
        );
    }
}

#[test]
fn namespace_arity_index_retains_overloads_redefinitions_and_namespace_identity() {
    use std::fs;
    let root = TempDir::new("namespace-arity-index");
    fs::create_dir_all(root.join("arity")).unwrap();
    fs::write(
        root.join("arity/a.cljs"),
        "(ns arity.a)
         (let [] (def f (fn [x] x)) (def f (fn [] nil)) (defrecord Pair [x y]))",
    )
    .unwrap();
    fs::write(
        root.join("arity/b.cljs"),
        "(ns arity.b (:require [arity.a :as a]))
         (let [] (defn f [x y] x)) (a/f) (a/f 1) (a/f 1 2)",
    )
    .unwrap();
    fs::write(
        root.join("arity/c.cljs"),
        "(ns arity.c (:require [arity.b :as b] [arity.a :as a]))
         (a/f) (a/f 1) (a/f 1 2) (a/->Pair 1) (b/f 1) (b/f 1 2)",
    )
    .unwrap();
    let mut diagnostics = Vec::new();
    light_cljs::compiler::compile_namespace_with_warnings(
        "arity.c",
        std::slice::from_ref(root.path()),
        AnalysisOptions {
            warning_mode: true,
            ..AnalysisOptions::default()
        },
        &mut diagnostics,
    )
    .unwrap();
    assert_eq!(
        diagnostics
            .iter()
            .map(|warning| (warning.source_index, warning.kind, warning.message.as_str()))
            .collect::<Vec<_>>(),
        [
            (
                1,
                "fn-arity",
                "Wrong number of args (2) passed to arity.a/f"
            ),
            (
                2,
                "fn-arity",
                "Wrong number of args (2) passed to arity.a/f"
            ),
            (
                2,
                "fn-arity",
                "Wrong number of args (1) passed to arity.a/->Pair"
            ),
            (
                2,
                "fn-arity",
                "Wrong number of args (1) passed to arity.b/f"
            ),
        ]
    );
}

/// A record constructor call finds the fields of a record declared before
/// it or after the last call that looked, in any form (light-cljs-415).
#[test]
fn record_constructor_arities_find_each_record_declared_so_far() {
    assert_eq!(
        messages(
            "(do (defrecord Foo [a]) (Foo. 1 2) (defrecord Bar [a b]) (Bar. 1)
                 (Foo. 1) (fn [] (Bar. 1 2 3)) (defrecord Baz []) (Baz. 1) (Bar. 1 2))"
        ),
        [
            "Wrong number of args (2) passed to Foo",
            "Wrong number of args (1) passed to Bar",
            "Wrong number of args (3) passed to Bar",
            "Wrong number of args (1) passed to Baz"
        ]
    );
}

/// Upstream's `extend-type-invalid-method-shape` (light-cljs-1063):
/// `extend-type`, `extend-protocol` and `specify!` take a method's arities in
/// one form, so a method named again under its protocol warns, each time, of
/// a host type and of a prototype alike. A type's and a `reify`'s methods take
/// a form per arity, and a name may come again under another protocol.
#[test]
fn extend_type_warns_of_ungrouped_method_arities() {
    let shape = |protocol: &str, method: &str| {
        format!(
            "Bad extend-type method shape for protocol {protocol} method {method}, method arities must be grouped together"
        )
    };
    let declared =
        "(defprotocol P (m [x] [x y] [x y z]) (n [x])) (defprotocol Q (m2 [x])) (deftype T [])";
    for extension in [
        "(extend-type number P (m [x] 1) (n [x] 3) (m [x y] 2))",
        "(extend-type js/Date P (m [x] 1) (m [x y] 2))",
        "(extend-type T P (m [x] 1) (m [x y] 2))",
        "(extend-protocol P string (m [x] 1) (m [x y] 2))",
        "(specify! #js {} P (m [x] 1) (m [x y] 2))",
    ] {
        let source = format!("(do {declared} {extension})");
        assert_eq!(messages(&source), [shape("P", "m")], "{extension}");
        assert_eq!(
            warnings(&source, false)[0].kind,
            "extend-type-invalid-method-shape"
        );
    }
    assert_eq!(
        messages(&format!(
            "(do {declared} (extend-type number P (m [x] 1) (m [x y] 2) (m [x y z] 3)) \
             (extend-type string cljs.core/ILookup (-lookup [x k] 1) (-lookup [x k nf] 2)))"
        )),
        [
            shape("P", "m"),
            shape("P", "m"),
            shape("cljs.core/ILookup", "-lookup")
        ]
    );
    for valid in [
        "(extend-type number P (m ([x] 1) ([x y] 2)) (n [x] 3))",
        "(extend-type number P (m [x] 1) Q (m2 [x] 2) P (m [x y] 2))",
        "(deftype U [] P (m [x] 1) (m [x y] 2))",
        "(reify P (m [x] 1) (m [x y] 2))",
    ] {
        assert!(
            messages(&format!("(do {declared} {valid})")).is_empty(),
            "{valid}"
        );
    }
}

/// `exists?` is a quiet binding probe that suppresses `undeclared-ns`,
/// `undeclared-var`, and `private-var-access` warnings for the symbol it
/// probes (whether defined later, never defined, private, or in an unloaded
/// namespace), while preserving its warning-mode host-global fallback
/// (`(exists? ext.lib/f)` checks `globalThis.ext.lib.f`), non-probe warnings
/// such as `js-shadowed-by-local`, and warnings from any other use of the same
/// symbol outside the probe.
#[test]
fn exists_probes_quietly_while_preserving_host_fallback_and_non_probe_warnings() {
    use std::{fs, process::Command};

    let host_probe = "(enable-console-print!) \
                      (set! js/globalThis.ext #js {:lib #js {:f 1}}) \
                      (prn (exists? ext.lib/f))";
    let dir = TempDir::new("warnings-exists-host");
    let warn_compile = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(dir.path())
        .args(["debug", "compile", "--warnings", "-e", host_probe])
        .output()
        .unwrap();
    assert!(
        warn_compile.status.success(),
        "{}",
        String::from_utf8_lossy(&warn_compile.stderr)
    );
    let warn_stderr = String::from_utf8_lossy(&warn_compile.stderr);
    assert!(
        warn_stderr.is_empty(),
        "expected no warnings on exists? host probe: {warn_stderr}"
    );
    let js = String::from_utf8(warn_compile.stdout).unwrap();
    assert_eq!(crate::canonical_json::node_stdout(&js), "true\n");

    // Reloadable dev build (which uses warning mode) must also return true
    // without emitting undeclared-ns/undeclared-var warnings.
    let src = dir.join("src");
    let out = dir.join("out");
    fs::create_dir_all(src.join("app")).unwrap();
    fs::write(
        src.join("app/main.cljs"),
        format!("(ns app.main)\n{host_probe}\n"),
    )
    .unwrap();
    let reloadable = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(dir.path())
        .args([
            "compile",
            "--entry",
            "app.main",
            "--source-paths",
            src.to_str().unwrap(),
            "--no-cache",
            "--out-dir",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        reloadable.status.success(),
        "{}",
        String::from_utf8_lossy(&reloadable.stderr)
    );
    let reloadable_stderr = String::from_utf8_lossy(&reloadable.stderr);
    assert_eq!(
        reloadable_stderr, "",
        "expected no warnings in reloadable dev build: {reloadable_stderr}"
    );
    let dev_run = Command::new("node")
        .current_dir(&out)
        .args([
            "-e",
            "require('./index.js'); globalThis.__lightDevLoaded.catch(e => { console.error(e); process.exit(1); });",
        ])
        .output()
        .unwrap();
    assert!(
        dev_run.status.success(),
        "{}",
        String::from_utf8_lossy(&dev_run.stderr)
    );
    assert_eq!(String::from_utf8(dev_run.stdout).unwrap(), "true\n");

    let kinds = |source: &str| -> Vec<&'static str> {
        warnings(source, false)
            .into_iter()
            .map(|w| w.kind)
            .collect()
    };
    assert!(kinds("(exists? app.utlis/x)").is_empty());
    assert!(kinds("(exists? typo)").is_empty());
    assert!(kinds("(exists? cljs.user/typo)").is_empty());
    assert_eq!(
        kinds("(let [x 1] (exists? js/x))"),
        ["js-shadowed-by-local"]
    );

    // Probing a symbol defined later in the file emits no warnings and observes
    // false before definition and true afterwards.
    let forward_root = TempDir::new("warnings-exists-forward");
    fs::create_dir_all(forward_root.join("demo")).unwrap();
    fs::write(
        forward_root.join("demo/core.cljs"),
        "(ns demo.core)\n\
         (def before [(exists? demo.core/->Foo) (exists? demo.core/x) (exists? y)])\n\
         (defrecord Foo [v])\n\
         (def x 10)\n\
         (def y 20)\n\
         (pr-str [before (exists? demo.core/->Foo) (exists? demo.core/x) (exists? y) (:v (->Foo 1)) (+ x y)])\n",
    )
    .unwrap();
    let mut forward_diags = Vec::new();
    let forward_js = light_cljs::compiler::compile_namespace_with_warnings(
        "demo.core",
        std::slice::from_ref(forward_root.path()),
        AnalysisOptions {
            warning_mode: true,
            checked_arrays: false,
            ..AnalysisOptions::default()
        },
        &mut forward_diags,
    )
    .unwrap();
    assert!(forward_diags.is_empty(), "{forward_diags:#?}");
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({forward_js}));")),
        "[[false false false] true true true 1 30]\n"
    );

    // Other uses of the same symbol outside the probe still warn, as do
    // non-symbolic expressions passed to `exists?`.
    assert_eq!(kinds("(do (exists? typo) typo)"), ["undeclared-var"]);
    assert_eq!(
        kinds("(do (exists? app.utlis/x) app.utlis/x)"),
        ["undeclared-ns", "undeclared-var"]
    );
    assert_eq!(
        kinds("(do (exists? later) later (def later 1) later)"),
        ["undeclared-var"]
    );
    assert_eq!(kinds("(exists? (missing-fn))"), ["undeclared-var"]);

    // Private Var access via `exists?` suppresses `private-var-access`,
    // matching `resolve` and `#'ns/private`, while direct use still warns.
    let priv_root = TempDir::new("warnings-exists-private");
    fs::create_dir_all(priv_root.join("priv")).unwrap();
    fs::write(
        priv_root.join("priv/a.cljs"),
        "(ns priv.a)\n(defn- secret [] 42)\n",
    )
    .unwrap();
    fs::write(
        priv_root.join("priv/b.cljs"),
        "(ns priv.b (:require [priv.a :as pa]))\n(defn has-secret? [] [(exists? priv.a/secret) (exists? priv.a.secret) (exists? pa/missing)])\n(pr-str (has-secret?))\n",
    )
    .unwrap();
    let mut priv_diags = Vec::new();
    let priv_js = light_cljs::compiler::compile_namespace_with_warnings(
        "priv.b",
        std::slice::from_ref(priv_root.path()),
        AnalysisOptions {
            warning_mode: true,
            ..AnalysisOptions::default()
        },
        &mut priv_diags,
    )
    .unwrap();
    assert!(priv_diags.is_empty(), "{priv_diags:#?}");
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({priv_js}));")),
        "[true true false]\n"
    );

    fs::write(
        priv_root.join("priv/c.cljs"),
        "(ns priv.c (:require [priv.a]))\n(defn use-secret [] [(exists? priv.a/secret) (priv.a/secret)])\n",
    )
    .unwrap();
    let mut priv_use_diags = Vec::new();
    light_cljs::compiler::compile_namespace_with_warnings(
        "priv.c",
        std::slice::from_ref(priv_root.path()),
        AnalysisOptions {
            warning_mode: true,
            ..AnalysisOptions::default()
        },
        &mut priv_use_diags,
    )
    .unwrap();
    assert_eq!(
        priv_use_diags.iter().map(|w| w.kind).collect::<Vec<_>>(),
        ["private-var-access"]
    );
}

/// `(resolve 'sym)` is a quiet ClojureScript binding probe: under warning mode
/// it never falls back to a host `JsGlobal` for unloaded namespaces and
/// suppresses `undeclared-ns`, `undeclared-var`, and `private-var-access`
/// warnings (matching upstream `resolve` and Var literals `#'ns/private`),
/// while retaining non-probe warnings such as `js-shadowed-by-local`.
#[test]
fn resolve_probes_quietly_without_host_fallback_and_keeps_shadow_warnings() {
    use std::fs;

    let source = "(do (set! js/globalThis.ext #js {:lib #js {:f 1}}) \
                  (pr-str [(resolve 'ext.lib/f) (resolve 'missing.ns/value) (resolve 'missing-local)]))";
    let mut diagnostics = Vec::new();
    let program = analyze_with_warnings(
        source,
        &parse(source).unwrap(),
        AnalysisOptions {
            warning_mode: true,
            checked_arrays: false,
            ..AnalysisOptions::default()
        },
        &mut diagnostics,
    )
    .unwrap();
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    #[cfg(light_native)]
    {
        let evaluator = light_cljs::evaluator::Evaluator::new(Default::default()).unwrap();
        assert_eq!(
            evaluator
                .string(evaluator.evaluate(&program).unwrap())
                .unwrap(),
            "[nil nil nil]"
        );
    }
    let js = light_cljs::prepare_application(
        &program,
        light_cljs::ApplicationOptions::new(light_cljs::OptimizationLevel::Prepare),
    )
    .emit_js();
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        "[nil nil nil]\n"
    );

    // Private Var access via resolve suppresses private-var-access, matching #'ns/private.
    let root = TempDir::new("warnings-resolve-private");
    fs::create_dir_all(root.join("priv")).unwrap();
    fs::write(
        root.join("priv/a.cljs"),
        "(ns priv.a)\n(defn- secret [] 42)\n",
    )
    .unwrap();
    fs::write(
        root.join("priv/b.cljs"),
        "(ns priv.b (:require [priv.a]))\n(defn read-secret [] ((deref (resolve 'priv.a/secret))))\n",
    )
    .unwrap();
    let mut priv_diags = Vec::new();
    light_cljs::compiler::compile_namespace_with_warnings(
        "priv.b",
        std::slice::from_ref(root.path()),
        AnalysisOptions {
            warning_mode: true,
            ..AnalysisOptions::default()
        },
        &mut priv_diags,
    )
    .unwrap();
    assert!(priv_diags.is_empty(), "{priv_diags:?}");

    // Non-probe warnings like js-shadowed-by-local are still emitted by resolve.
    assert_eq!(
        warnings("(let [x 1] (resolve 'js/x))", false)
            .into_iter()
            .map(|w| w.kind)
            .collect::<Vec<_>>(),
        ["js-shadowed-by-local"]
    );
}

/// An `:lcljs` branch written after an earlier selected branch (`:lcljs`,
/// `:cljs`, or `:default`) in the same `.cljc` reader conditional is never
/// read. Under `--warnings` and in dev builds it emits
/// `unreachable-reader-branch` (once, even when `#_` reparses the file or a
/// cached artifact is installed), while `:lcljs` before `:cljs`/`:default`,
/// unselected branches, and discarded conditionals stay quiet.
#[test]
fn unreachable_lcljs_reader_branch_warns_under_warning_mode_and_dev_builds() {
    use std::{fs, process::Command};

    let root = TempDir::new("unreachable-reader-branch");
    fs::create_dir_all(root.join("app")).unwrap();
    let compile = |source: &str, warning_mode: bool| {
        fs::write(root.join("app/cond.cljc"), source).unwrap();
        let mut diagnostics = Vec::new();
        let js = light_cljs::compiler::compile_namespace_with_warnings(
            "app.cond",
            std::slice::from_ref(root.path()),
            AnalysisOptions {
                warning_mode,
                ..AnalysisOptions::default()
            },
            &mut diagnostics,
        )
        .unwrap();
        (js, diagnostics)
    };

    // Valid orderings, unselected branches, and discarded conditionals do not warn.
    let quiet = "(ns app.cond)\n\
                 (defmacro m [] #?(:clj 0 :lcljs 1 :cljs 2))\n\
                 (pr-str [(m) #?(:lcljs 1) #?(:lcljs 1 :default 3) \
                          #?(:clj 0 :cljs 2 :default 3) \
                          #?(:clj #?(:cljs 2 :lcljs 1) :lcljs 4) \
                          #_ #?(:cljs 2 :lcljs 1) 5])\n";
    let (js, diags) = compile(quiet, true);
    assert!(diags.is_empty(), "{diags:#?}");
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        "[1 1 1 2 4 5]\n"
    );

    // `:lcljs` after an earlier selected branch (`:lcljs`, `:cljs`, or
    // `:default`, scalar, splicing, macro, nested, and in a file containing
    // `#_` so `compiler_syntax` reparses it) reads the earlier branch and emits
    // one `unreachable-reader-branch` per unreachable `:lcljs` branch in source
    // order under warning mode, and none without it.
    let warned_source = "(ns app.cond)\n\
                         (defmacro from-macro [] #?(:cljs 20 :lcljs 10))\n\
                         (def a #?(:cljs 2 :lcljs 1))\n\
                         (def b #?(:default 3 :lcljs 4))\n\
                         (def c [#?@(:cljs [5 6] :lcljs [7])])\n\
                         (def d #?(:cljs #?(:default 8 :lcljs 9) :lcljs 11))\n\
                         (def e #?(:lcljs 1 :lcljs 2))\n\
                         #_ :discarded-so-compiler-syntax-reparses\n\
                         (pr-str [(from-macro) a b c d e])\n";
    let (strict_js, strict_diags) = compile(warned_source, false);
    assert!(strict_diags.is_empty(), "{strict_diags:#?}");
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({strict_js}));")),
        "[20 2 3 [5 6] 8 1]\n"
    );

    let (warn_js, warn_diags) = compile(warned_source, true);
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({warn_js}));")),
        "[20 2 3 [5 6] 8 1]\n"
    );
    assert_eq!(warn_diags.len(), 7, "{warn_diags:#?}");
    let expected = [
        (
            ":lcljs",
            ":lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs",
        ),
        (
            ":lcljs",
            ":lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs",
        ),
        (
            ":lcljs",
            ":lcljs reader conditional branch after :default is never read; place :lcljs before :default",
        ),
        (
            ":lcljs",
            ":lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs",
        ),
        (
            ":lcljs",
            ":lcljs reader conditional branch after :default is never read; place :lcljs before :default",
        ),
        (
            ":lcljs",
            ":lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs",
        ),
        (
            ":lcljs",
            ":lcljs reader conditional branch after :lcljs is never read",
        ),
    ];
    for (i, (diag, (token, message))) in warn_diags.iter().zip(expected).enumerate() {
        assert_eq!(diag.kind, "unreachable-reader-branch", "index {i}");
        assert_eq!(diag.source_index, 0, "index {i}");
        assert_eq!(&warned_source[diag.span.clone()], token, "index {i}");
        assert_eq!(diag.message, message, "index {i}");
        if i > 0 {
            assert!(
                warn_diags[i - 1].span.start < diag.span.start,
                "warnings not in source order: {warn_diags:#?}"
            );
        }
    }
    // For `#?(:lcljs 1 :lcljs 2)`, the warning points to the second `:lcljs`.
    let dup_at = warned_source.find(":lcljs 2").unwrap();
    assert_eq!(warn_diags[6].span, dup_at..dup_at + ":lcljs".len());

    // CLI `--warnings` (both cold and cached) and reloadable dev builds emit it.
    let cli_root = TempDir::new("unreachable-reader-cli");
    let src = cli_root.join("src");
    let cache = cli_root.join("cache");
    let out = cli_root.join("out");
    fs::create_dir_all(src.join("app")).unwrap();
    fs::write(
        src.join("app/main.cljc"),
        "(ns app.main)\n(enable-console-print!)\n(prn #?(:cljs 2 :lcljs 1))\n",
    )
    .unwrap();
    for pass in ["cold", "warm"] {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .current_dir(cli_root.path())
            .args([
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                src.to_str().unwrap(),
                "--cache-dir",
                cache.to_str().unwrap(),
                "--warnings",
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{pass}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            stderr.matches("[unreachable-reader-branch]").count(),
            1,
            "{pass}: {stderr}"
        );
        let js = String::from_utf8(output.stdout).unwrap();
        assert_eq!(crate::canonical_json::node_stdout(&js), "2\n", "{pass}");
    }

    let dev = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(cli_root.path())
        .args([
            "compile",
            "--entry",
            "app.main",
            "--source-paths",
            src.to_str().unwrap(),
            "--no-cache",
            "--out-dir",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        dev.status.success(),
        "{}",
        String::from_utf8_lossy(&dev.stderr)
    );
    let dev_stderr = String::from_utf8_lossy(&dev.stderr);
    assert_eq!(
        dev_stderr.matches("[unreachable-reader-branch]").count(),
        1,
        "{dev_stderr}"
    );
    let dev_run = Command::new("node")
        .current_dir(&out)
        .args([
            "-e",
            "require('./index.js'); globalThis.__lightDevLoaded.catch(e => { console.error(e); process.exit(1); });",
        ])
        .output()
        .unwrap();
    assert!(
        dev_run.status.success(),
        "{}",
        String::from_utf8_lossy(&dev_run.stderr)
    );
    assert_eq!(String::from_utf8(dev_run.stdout).unwrap(), "2\n");

    // Interactive scripts (`-e` / `.cljc`) also warn under `--warnings` and stay
    // quiet without it.
    #[cfg(light_native)]
    {
        let script_warn = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .current_dir(cli_root.path())
            .args(["--warnings", "-e", "#?(:cljs 2 :lcljs 1)"])
            .output()
            .unwrap();
        assert!(
            script_warn.status.success(),
            "{}",
            String::from_utf8_lossy(&script_warn.stderr)
        );
        assert_eq!(String::from_utf8(script_warn.stdout).unwrap(), "2\n");
        let stderr = String::from_utf8_lossy(&script_warn.stderr);
        assert_eq!(
            stderr.matches("[unreachable-reader-branch]").count(),
            1,
            "{stderr}"
        );

        let script_quiet = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .current_dir(cli_root.path())
            .args(["-e", "#?(:cljs 2 :lcljs 1)"])
            .output()
            .unwrap();
        assert!(script_quiet.status.success());
        assert_eq!(String::from_utf8(script_quiet.stdout).unwrap(), "2\n");
        assert!(
            script_quiet.stderr.is_empty(),
            "{}",
            String::from_utf8_lossy(&script_quiet.stderr)
        );

        // Loading a `.cljc` namespace in an interactive session whose macro
        // triggers `forms_ahead` still reports later unreachable `:lcljs`
        // branches once in order.
        fs::write(
            src.join("app/ahead.cljc"),
            "(ns app.ahead)\n\
             (declare helper)\n\
             (defmacro m [] (helper))\n\
             (def x (m))\n\
             (defn helper [] #?(:cljs 42 :lcljs 99))\n",
        )
        .unwrap();
        let ahead = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .current_dir(cli_root.path())
            .args([
                "--warnings",
                "--source-paths",
                src.to_str().unwrap(),
                "-e",
                "(require '[app.ahead :as a]) a/x",
            ])
            .output()
            .unwrap();
        assert!(
            ahead.status.success(),
            "{}",
            String::from_utf8_lossy(&ahead.stderr)
        );
        assert_eq!(String::from_utf8(ahead.stdout).unwrap(), "42\n");
        let ahead_stderr = String::from_utf8_lossy(&ahead.stderr);
        assert_eq!(
            ahead_stderr.matches("[unreachable-reader-branch]").count(),
            1,
            "{ahead_stderr}"
        );
    }

    // `.cljs` sources still reject reader conditionals, including `:lcljs`.
    fs::write(
        root.join("app/plain.cljs"),
        "(ns app.plain)\n#?(:lcljs 1)\n",
    )
    .unwrap();
    let mut cljs_diags = Vec::new();
    let err = light_cljs::compiler::compile_namespace_with_warnings(
        "app.plain",
        std::slice::from_ref(root.path()),
        AnalysisOptions {
            warning_mode: true,
            ..AnalysisOptions::default()
        },
        &mut cljs_diags,
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("reader conditionals"), "{err}");
    assert!(cljs_diags.is_empty(), "{cljs_diags:#?}");
}

#[test]
fn warnings_name_source_path_and_line_column_for_every_source_kind() {
    use std::{
        fs,
        io::Write,
        process::{Command, Stdio},
    };

    let dir = TempDir::new("warnings-every-source-kind");
    let src = dir.join("src");
    fs::create_dir_all(src.join("app")).unwrap();

    fs::write(src.join("solo.cljs"), "(ns solo)\n(def ok 1)\n").unwrap();
    fs::write(
        src.join("app/one.cljs"),
        "(ns app.one)\n(defn f [] missing-one-cljs)\n",
    )
    .unwrap();
    fs::write(
        src.join("app/lone.cljc"),
        "(ns app.lone)\n(defn f [] #?(:cljs 1 :lcljs 2))\n(defn g [] missing-lone-cljc)\n",
    )
    .unwrap();
    fs::write(
        src.join("app/lonel.lcljs"),
        "(ns app.lonel)\n(defn h [] #?(:cljs 1 :lcljs 2))\n(defn k [] missing-lonel-lcljs)\n",
    )
    .unwrap();
    fs::write(
        src.join("app/pair_cljs.cljc"),
        "(ns app.pair-cljs)\n(defn pc [] #?(:cljs 1 :lcljs 2))\n(defn pb [] missing-pair-cljc)\n",
    )
    .unwrap();
    fs::write(
        src.join("app/pair_cljs.cljs"),
        "(ns app.pair-cljs)\n(defn pr [] (pc))\n(defn prb [] missing-pair-cljs)\n",
    )
    .unwrap();
    fs::write(
        src.join("app/pair_lcljs.cljc"),
        "(ns app.pair-lcljs)\n(defn qc [] #?(:cljs 1 :lcljs 2))\n(defn qb [] missing-ql-cljc)\n",
    )
    .unwrap();
    fs::write(
        src.join("app/pair_lcljs.lcljs"),
        "(ns app.pair-lcljs)\n(defn qr [] #?(:cljs (qc) :lcljs 0))\n(defn qrb [] missing-ql-lcljs)\n",
    )
    .unwrap();
    fs::write(
        src.join("app/lazy_mod.lcljs"),
        "(ns app.lazy-mod)\n(defn lz [] #?(:cljs 1 :lcljs 2))\n(defn lzb [] missing-lazy-lcljs)\n",
    )
    .unwrap();
    fs::write(
        src.join("app/main.lcljs"),
        "(ns app.main\n\
           (:require [solo :as s]\n\
                     [app.one :as o]\n\
                     [app.lone :as l]\n\
                     [app.lonel :as ll]\n\
                     [app.pair-cljs :as pc]\n\
                     [app.pair-lcljs :as pl]\n\
                     [light.lazy :as lazy]))\n\
         (def loader (lazy/loadable app.lazy-mod/lz))\n\
         (defn start [] [s/ok (o/f) (l/f) (ll/h) (pc/pr) (pl/qr) loader])\n\
         start\n",
    )
    .unwrap();

    let canon = |rel: &str| {
        light_cljs::canonical_path::canonicalize(src.join(rel))
            .unwrap()
            .display()
            .to_string()
    };
    let solo = canon("solo.cljs");
    let one = canon("app/one.cljs");
    let lone = canon("app/lone.cljc");
    let lonel = canon("app/lonel.lcljs");
    let pair_cljc = canon("app/pair_cljs.cljc");
    let pair_cljs = canon("app/pair_cljs.cljs");
    let pair_l_cljc = canon("app/pair_lcljs.cljc");
    let pair_l_lcljs = canon("app/pair_lcljs.lcljs");
    let lazy_mod = canon("app/lazy_mod.lcljs");

    let expected_lines = vec![
        format!(
            "WARNING: {solo}:1:5: solo is a single segment namespace [single-segment-namespace] (bytes 4..8)"
        ),
        format!(
            "WARNING: {one}:2:12: Use of undeclared Var app.one/missing-one-cljs [undeclared-var] (bytes 24..40)"
        ),
        format!(
            "WARNING: {lone}:2:23: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 36..42)"
        ),
        format!(
            "WARNING: {lone}:3:12: Use of undeclared Var app.lone/missing-lone-cljc [undeclared-var] (bytes 58..75)"
        ),
        format!(
            "WARNING: {lonel}:2:23: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 37..43)"
        ),
        format!(
            "WARNING: {lonel}:3:12: Use of undeclared Var app.lonel/missing-lonel-lcljs [undeclared-var] (bytes 59..78)"
        ),
        format!(
            "WARNING: {pair_cljc}:2:24: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 42..48)"
        ),
        format!(
            "WARNING: {pair_cljc}:3:13: Use of undeclared Var app.pair-cljs/missing-pair-cljc [undeclared-var] (bytes 65..82)"
        ),
        format!(
            "WARNING: {pair_cljs}:3:14: Use of undeclared Var app.pair-cljs/missing-pair-cljs [undeclared-var] (bytes 50..67)"
        ),
        format!(
            "WARNING: {pair_l_cljc}:2:24: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 43..49)"
        ),
        format!(
            "WARNING: {pair_l_cljc}:3:13: Use of undeclared Var app.pair-lcljs/missing-ql-cljc [undeclared-var] (bytes 66..81)"
        ),
        format!(
            "WARNING: {pair_l_lcljs}:2:27: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 46..52)"
        ),
        format!(
            "WARNING: {pair_l_lcljs}:3:14: Use of undeclared Var app.pair-lcljs/missing-ql-lcljs [undeclared-var] (bytes 70..86)"
        ),
        format!(
            "WARNING: {lazy_mod}:2:24: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 41..47)"
        ),
        format!(
            "WARNING: {lazy_mod}:3:14: Use of undeclared Var app.lazy-mod/missing-lazy-lcljs [undeclared-var] (bytes 65..83)"
        ),
    ];
    let expected = format!("{}\n", expected_lines.join("\n"));

    let src_arg = src.to_str().unwrap();
    let cache_dir = dir.join("cache");
    let cache_arg = cache_dir.to_str().unwrap();
    let dev_out = dir.join("dev-out");
    let dev_out_arg = dev_out.to_str().unwrap();

    let runs: &[(&str, &[&str])] = &[
        (
            "compile --no-cache --jobs 1",
            &[
                "compile",
                "--no-cache",
                "--warnings",
                "--jobs",
                "1",
                "--entry",
                "app.main",
                "--source-paths",
                src_arg,
            ],
        ),
        (
            "compile --no-cache --jobs 4",
            &[
                "compile",
                "--no-cache",
                "--warnings",
                "--jobs",
                "4",
                "--entry",
                "app.main",
                "--source-paths",
                src_arg,
            ],
        ),
        (
            "compile cached (cold)",
            &[
                "compile",
                "--cache-dir",
                cache_arg,
                "--warnings",
                "--entry",
                "app.main",
                "--source-paths",
                src_arg,
            ],
        ),
        (
            "compile cached (warm)",
            &[
                "compile",
                "--cache-dir",
                cache_arg,
                "--warnings",
                "--entry",
                "app.main",
                "--source-paths",
                src_arg,
            ],
        ),
        (
            "release --no-cache",
            &[
                "release",
                "--no-cache",
                "--warnings",
                "--entry",
                "app.main",
                "--source-paths",
                src_arg,
            ],
        ),
        (
            "compile dev --out-dir",
            &[
                "compile",
                "--no-cache",
                "--out-dir",
                dev_out_arg,
                "--entry",
                "app.main",
                "--source-paths",
                src_arg,
            ],
        ),
    ];

    for (label, args) in runs {
        let out = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(*args)
            .output()
            .unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(out.status.success(), "{label}: {stderr}");
        assert!(!stderr.contains("(source "), "{label}: {stderr}");
        assert_eq!(stderr, expected, "{label}");
    }

    // `debug analyze` and `debug compile` name `-e`, stdin, and file paths with line:column.
    let debug_text = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "analyze", "--warnings", "-e", "missing-text"])
        .output()
        .unwrap();
    assert!(debug_text.status.success());
    assert_eq!(
        String::from_utf8(debug_text.stderr).unwrap(),
        "WARNING: <text>.cljc:1:1: Use of undeclared Var cljs.user/missing-text [undeclared-var] (bytes 0..12)\n"
    );

    let mut child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "compile", "--warnings", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"(+ 1 2)\nmissing-stdin\n")
        .unwrap();
    let debug_stdin = child.wait_with_output().unwrap();
    assert!(debug_stdin.status.success());
    assert_eq!(
        String::from_utf8(debug_stdin.stderr).unwrap(),
        "WARNING: <stdin>.cljc:2:1: Use of undeclared Var cljs.user/missing-stdin [undeclared-var] (bytes 8..21)\n"
    );

    let debug_file_path = dir.join("snippet.cljs");
    fs::write(&debug_file_path, "(+ 1 2)\nmissing-file\n").unwrap();
    let debug_file = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "compile", "--warnings"])
        .arg(&debug_file_path)
        .output()
        .unwrap();
    assert!(debug_file.status.success());
    assert_eq!(
        String::from_utf8(debug_file.stderr).unwrap(),
        format!(
            "WARNING: {}:2:1: Use of undeclared Var cljs.user/missing-file [undeclared-var] (bytes 8..20)\n",
            debug_file_path.display()
        )
    );

    // Warnings collected before a later compilation error still name their file and line:column.
    fs::write(
        src.join("app/broken_main.cljs"),
        "(ns app.broken-main (:require [app.one :as o] [app.lone :as l]))\n(recur 1)\n",
    )
    .unwrap();
    let failing = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "compile",
            "--no-cache",
            "--warnings",
            "--entry",
            "app.broken-main",
            "--source-paths",
            src_arg,
        ])
        .output()
        .unwrap();
    assert!(!failing.status.success());
    let failing_stderr = String::from_utf8(failing.stderr).unwrap();
    assert!(
        failing_stderr.contains(&expected_lines[1])
            && failing_stderr.contains(&expected_lines[2])
            && failing_stderr.contains(&expected_lines[3])
            && !failing_stderr.contains("(source "),
        "{failing_stderr}"
    );

    // Bundled / custom SourceProvider sources carry their path and line:column on AnalysisWarning.
    let provider = |request: &light_cljs::source_provider::LoadRequest| {
        let ns = String::from_utf16_lossy(request.namespace.name());
        Ok(match ns.as_str() {
            "demo.bundled" => Some(light_cljs::source_provider::SourceInput::new(
                "<first-party>/demo/bundled.cljs",
                "(ns demo.bundled)\n(defn f [] missing-bundled)\n",
            )),
            _ => None,
        })
    };
    let mut provider_warnings = Vec::new();
    let mut host = light_cljs::MacroHost::new();
    light_cljs::compiler::analyze_namespace_entry_with_provider(
        "demo.bundled",
        &provider,
        &mut host,
        AnalysisOptions {
            warning_mode: true,
            ..AnalysisOptions::default()
        },
        &mut provider_warnings,
    )
    .unwrap();
    assert_eq!(provider_warnings.len(), 1, "{provider_warnings:#?}");
    assert_eq!(
        provider_warnings[0].file.as_deref(),
        Some("<first-party>/demo/bundled.cljs")
    );
    assert_eq!(provider_warnings[0].line_column, Some((2, 12)));

    // REPL :reload reports each source's warnings once with the exact same path/line/col format.
    #[cfg(light_native)]
    {
        let repl_in = "(require 'app.one)\n\
                       (require 'app.one :reload)\n\
                       (require 'app.lone)\n\
                       (require 'app.lone :reload)\n\
                       (require 'app.lonel)\n\
                       (require 'app.lonel :reload)\n\
                       (require 'app.pair-lcljs)\n\
                       (require 'app.pair-lcljs :reload)\n";
        let mut repl_child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(["repl", "--warnings", "--source-paths", src_arg])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        repl_child
            .stdin
            .take()
            .unwrap()
            .write_all(repl_in.as_bytes())
            .unwrap();
        let repl_out = repl_child.wait_with_output().unwrap();
        let repl_stderr = String::from_utf8(repl_out.stderr).unwrap();
        assert!(repl_out.status.success(), "{repl_stderr}");
        // Each namespace is loaded twice (initial + :reload), so each of its warnings prints twice.
        for line in [
            &expected_lines[1],
            &expected_lines[2],
            &expected_lines[3],
            &expected_lines[4],
            &expected_lines[5],
            &expected_lines[9],
            &expected_lines[10],
            &expected_lines[11],
            &expected_lines[12],
        ] {
            let count = repl_stderr.lines().filter(|l| l == line).count();
            assert_eq!(
                count, 2,
                "expected 2 occurrences of {line:?} in:\n{repl_stderr}"
            );
        }
    }
}

#[test]
fn invalid_array_access_deduplication_preserves_exact_semantics() {
    // 1. A single `aget` lowers to two `JsIndex` expressions sharing the exact same span;
    //    deduplication keeps only one warning.
    let single = warnings("(aget (js-obj \"a\" 1) \"a\")", true);
    assert_eq!(single.len(), 1);
    assert_eq!(single[0].kind, "invalid-array-access");

    // 2. Two separate `aget` calls at distinct spans both emit warnings.
    let two_spans = warnings(
        "(do (aget (js-obj \"a\" 1) \"a\") (aget (js-obj \"a\" 1) \"a\"))",
        true,
    );
    assert_eq!(two_spans.len(), 2);
    assert_ne!(two_spans[0].span, two_spans[1].span);

    // 3. `aset` suppresses its `JsIndex` child via `assignment_targets` and emits one warning.
    let aset = warnings("(aset (js-obj \"a\" 1) \"a\" 2)", true);
    assert_eq!(aset.len(), 1);
    assert!(aset[0].message.contains("cljs.core/aset"));

    // 4. Pre-existing `invalid-array-access` warning in caller's `warnings` vec deduplicates
    //    only when (source_index, compile_half, span, kind, message) all match.
    let source = "(aget (js-obj \"a\" 1) \"a\")";
    let expected = warnings(source, true);
    let mut pre_matching = expected.clone();
    pre_matching[0].file = None;
    pre_matching[0].line_column = None;
    analyze_with_warnings(
        source,
        &parse(source).unwrap(),
        AnalysisOptions {
            warning_mode: true,
            checked_arrays: true,
            ..AnalysisOptions::default()
        },
        &mut pre_matching,
    )
    .unwrap();
    assert_eq!(
        pre_matching.len(),
        1,
        "identical pre-existing invalid-array-access warning must deduplicate"
    );

    let mut pre_different_msg = expected.clone();
    pre_different_msg[0].message = "different message".to_owned();
    analyze_with_warnings(
        source,
        &parse(source).unwrap(),
        AnalysisOptions {
            warning_mode: true,
            checked_arrays: true,
            ..AnalysisOptions::default()
        },
        &mut pre_different_msg,
    )
    .unwrap();
    assert_eq!(
        pre_different_msg.len(),
        2,
        "different message at same span must NOT deduplicate"
    );

    let mut pre_different_kind = expected.clone();
    pre_different_kind[0].kind = "other-warning";
    analyze_with_warnings(
        source,
        &parse(source).unwrap(),
        AnalysisOptions {
            warning_mode: true,
            checked_arrays: true,
            ..AnalysisOptions::default()
        },
        &mut pre_different_kind,
    )
    .unwrap();
    assert_eq!(
        pre_different_kind.len(),
        2,
        "different kind at same span must NOT deduplicate"
    );

    // 5. Two-file namespace with identical `aget` text at the exact same byte span in both halves
    //    emits two warnings because `compile_half` differs (.cljc vs .cljs).
    let root = TempDir::new("dedup-two-file");
    let src = root.join("src");
    std::fs::create_dir_all(src.join("app")).unwrap();
    let body = "(ns app.dup)\n(aget (js-obj \"a\" 1) \"a\")\n";
    std::fs::write(src.join("app/dup.cljc"), body).unwrap();
    std::fs::write(src.join("app/dup.cljs"), body).unwrap();
    let mut two_file_warnings = Vec::new();
    let mut host = light_cljs::MacroHost::new();
    light_cljs::compiler::analyze_namespace_entry(
        "app.dup",
        &[src],
        &mut host,
        AnalysisOptions {
            warning_mode: true,
            checked_arrays: true,
            ..AnalysisOptions::default()
        },
        &mut two_file_warnings,
    )
    .unwrap();
    assert_eq!(two_file_warnings.len(), 2, "{two_file_warnings:#?}");
    assert!(
        two_file_warnings[0]
            .file
            .as_deref()
            .is_some_and(|f| f.ends_with("dup.cljc")),
        "{two_file_warnings:#?}"
    );
    assert!(
        two_file_warnings[1]
            .file
            .as_deref()
            .is_some_and(|f| f.ends_with("dup.cljs")),
        "{two_file_warnings:#?}"
    );
    assert_eq!(two_file_warnings[0].span, two_file_warnings[1].span);
    assert_eq!(two_file_warnings[0].message, two_file_warnings[1].message);
}

#[test]
fn warning_order_and_failure_truncation_match_across_modes_and_caches() {
    use std::fs;
    use std::process::Command;

    let root = TempDir::new("warning-modes-parity");
    let src = root.join("src");
    let cache = root.join("cache");
    fs::create_dir_all(src.join("app")).unwrap();

    // Multi-namespace project combining header, reader, two-file, undeclared-var,
    // invalid-arithmetic, invalid-array-access, and fn-arity warnings.
    fs::write(
        src.join("single.cljs"),
        "(ns single)\n(defn s0 [] missing-s)\n",
    )
    .unwrap();
    fs::write(
        src.join("app/two.cljc"),
        "(ns app.two)\n\
         (def c-rc #?(:cljs 1 :lcljs 2))\n\
         (defn c-fn [] (aget (js-obj \"c\" 1) \"c\"))\n",
    )
    .unwrap();
    fs::write(
        src.join("app/two.cljs"),
        "(ns app.two (:require [single :as js]))\n\
         (defn r-fn [x] x)\n\
         (defn r-bad [] (r-fn 1 2) (+ \"a\" 1) (aget (js-obj \"r\" 1) \"r\") missing-r)\n",
    )
    .unwrap();
    let mut main_src = String::from("(ns app.main (:require [app.two :as two]))\n");
    for i in 0..40 {
        main_src.push_str(&format!(
            "(defn m{i} [] (aget (js-obj \"k{i}\" 1) \"k{i}\") missing-m{i})\n"
        ));
    }
    main_src.push_str("(two/r-bad)\n");
    fs::write(src.join("app/main.cljs"), &main_src).unwrap();

    let src_arg = src.to_str().unwrap();
    let cache_arg = cache.to_str().unwrap();
    let run = |extra: &[&str]| -> String {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
        cmd.args([
            "compile",
            "--entry",
            "app.main",
            "--source-paths",
            src_arg,
            "--warnings",
            "--checked-arrays-warn",
        ]);
        cmd.args(extra);
        let out = cmd.output().unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(out.status.success(), "{stderr}");
        stderr
    };

    let no_cache_j1 = run(&["--no-cache", "--jobs", "1"]);
    let no_cache_j4 = run(&["--no-cache", "--jobs", "4"]);
    let cache_cold = run(&["--cache-dir", cache_arg, "--jobs", "1"]);
    let cache_warm_1 = run(&["--cache-dir", cache_arg, "--jobs", "1"]);
    let cache_warm_2 = run(&["--cache-dir", cache_arg, "--jobs", "4"]);

    assert_eq!(no_cache_j1, no_cache_j4, "--jobs 1 vs 4 mismatch");
    assert_eq!(no_cache_j1, cache_cold, "no-cache vs cache-cold mismatch");
    assert_eq!(
        no_cache_j1, cache_warm_1,
        "no-cache vs cache-warm-1 mismatch"
    );
    assert_eq!(
        no_cache_j1, cache_warm_2,
        "no-cache vs cache-warm-2 mismatch"
    );
    assert!(no_cache_j1.contains("[single-segment-namespace]"));
    assert!(no_cache_j1.contains("[unreachable-reader-branch]"));
    assert!(no_cache_j1.contains("[js-used-as-alias]"));
    assert!(no_cache_j1.contains("[invalid-array-access]"));
    assert!(no_cache_j1.contains("[invalid-arithmetic]"));
    assert!(no_cache_j1.contains("[undeclared-var]"));

    // Mid-build failure in a later namespace: earlier namespaces' warnings stay sorted
    // and the failing namespace's warnings before the error remain reported.
    fs::write(
        src.join("app/broken.cljs"),
        "(ns app.broken (:require [app.two]))\n\
         (defn ok-before [] missing-before)\n\
         (defn bad-unit [] (recur 1))\n\
         (defn ok-after [] missing-after)\n",
    )
    .unwrap();
    let failing = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "compile",
            "--no-cache",
            "--warnings",
            "--checked-arrays-warn",
            "--entry",
            "app.broken",
            "--source-paths",
            src_arg,
        ])
        .output()
        .unwrap();
    assert!(!failing.status.success());
    let failing_stderr = String::from_utf8(failing.stderr).unwrap();
    assert!(failing_stderr.contains("missing-s"), "{failing_stderr}");
    assert!(failing_stderr.contains("missing-r"), "{failing_stderr}");
    assert!(
        failing_stderr.contains("missing-before"),
        "{failing_stderr}"
    );
    assert!(
        !failing_stderr.contains("missing-after"),
        "{failing_stderr}"
    );
}

#[test]
fn no_resolve_allows_forward_def_inline_and_from_macro_without_warning() {
    use light_cljs::compiler::analyze_namespace_entry;
    use light_cljs::{ApplicationOptions, OptimizationLevel, prepare_application};

    let inline = "(let [v ^:cljs.analyzer/no-resolve cache-x] (def cache-x 42) (js/console.log v))";
    assert!(warnings(inline, false).is_empty());

    let dir = TempDir::new("cljs-no-resolve");
    std::fs::write(
        dir.join("m.cljc"),
        "(ns m)\n\
         (defmacro later [] `(let [v# ~(vary-meta 'cache-x assoc :cljs.analyzer/no-resolve true)] (def ~'cache-x 42) v#))\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("app.cljs"),
        "(ns app (:require [m :refer [later]]))\n\
         (def inline-v (let [v ^:cljs.analyzer/no-resolve inline-x] (def inline-x 7) v))\n\
         (js/console.log inline-v (later))\n",
    )
    .unwrap();
    let mut macro_warnings = Vec::new();
    let program = analyze_namespace_entry(
        "app",
        &[dir.path().to_path_buf()],
        &mut light_cljs::MacroHost::new(),
        AnalysisOptions::default(),
        &mut macro_warnings,
    )
    .unwrap();
    assert!(macro_warnings.is_empty(), "{macro_warnings:?}");
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            crate::canonical_json::node_stdout(&js),
            "undefined undefined\n",
            "level={level:?}"
        );
    }
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "compile",
            "--no-cache",
            "--warnings",
            "--entry",
            "app",
            "--source-paths",
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{stderr}");
    assert!(
        !stderr.contains("undeclared-var"),
        "unexpected warning: {stderr}"
    );
}
