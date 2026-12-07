//! Direct live-binding calls and reads for non-escaping literal Var invocations
//! (`(#'f ...)`, `(@#'f ...)` / `(deref #'f)`, and `(apply #'f ...)`) at
//! `Advanced` (light-cljs-1228).

use crate::chunked_execution::run_modules;
use light_cljs::analyzer::AnalysisOptions;
use light_cljs::compiler::analyze_namespace_entry_with_provider;
use light_cljs::dev_build::emit_dev_build;
use light_cljs::source_provider::{LoadError, LoadRequest, SourceInput};
use light_cljs::{
    ApplicationOptions, MacroHost, OptimizationLevel, Program, analyze, parse, prepare_application,
};

fn run(source: &str) -> String {
    super::optimization::json_at_every_level(source)
}

fn emit_readable(source: &str, level: OptimizationLevel) -> String {
    let program = analyze(source, &parse(source).unwrap()).unwrap();
    let mut opts = ApplicationOptions::new(level);
    if level.advanced() {
        opts.pseudo_names = true;
    }
    prepare_application(&program, opts).emit_js()
}

fn analyze_files(entry: &str, files: &[(&str, &str)]) -> Program {
    let provider = |request: &LoadRequest| -> Result<Option<SourceInput>, LoadError> {
        let namespace = String::from_utf16_lossy(request.namespace.name());
        let path = format!("{}.cljs", namespace.replace('.', "/").replace('-', "_"));
        Ok(files
            .iter()
            .find(|(file, _)| *file == path)
            .map(|(file, source)| SourceInput::new(*file, *source)))
    };
    analyze_namespace_entry_with_provider(
        entry,
        &provider,
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap_or_else(|error| panic!("{error}"))
}

/// Runs a multi-namespace program as chunks vs single-file ESM at `None`,
/// `Prepare`, and `Advanced` (both terse and `pseudo_names`), returning the
/// readable `Advanced` chunk files `(name, source)`.
fn run_chunked_all_levels(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let program = analyze_files("app.main", files);
    let mut records = Vec::new();
    let mut readable_adv = Vec::new();
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&program, ApplicationOptions::new(level));
        let output = prepared.emit_chunks();
        let startup = output.files[0].name.as_str();
        let single = prepared.emit_esm();
        let oracle = run_modules(&[(startup, single.as_str())], startup)
            .unwrap_or_else(|error| panic!("{level}: {error}"));
        let chunk_files = output
            .files
            .iter()
            .map(|file| (file.name.as_str(), file.source.as_str()))
            .collect::<Vec<_>>();
        let record =
            run_modules(&chunk_files, startup).unwrap_or_else(|error| panic!("{level}: {error}"));
        assert_eq!(record, oracle, "{level} chunked vs single-file mismatch");
        records.push(record);
        if level.advanced() {
            let mut opts = ApplicationOptions::new(level);
            opts.pseudo_names = true;
            let readable = prepare_application(&program, opts).emit_chunks();
            readable_adv = readable
                .files
                .into_iter()
                .map(|f| (f.name, f.source))
                .collect();
        }
    }
    assert_eq!(records[1], records[0], "Prepare vs None mismatch");
    assert_eq!(records[2], records[0], "Advanced vs None mismatch");
    readable_adv
}

#[test]
fn non_escaping_literal_var_invocations_lower_at_advanced_only() {
    let source = r##"
        (defn f0 [] 7)
        (defn f1 [a] (+ a 1))
        (defn f3 [a b c] (+ a b c))
        (defn fv [a b & more] (+ a b (if more (first more) 0)))
        (def x 10)
        (pr-str
          [(#'f0)
           (#'f1 41)
           (#'f3 1 2 3)
           (#'fv 1 2 3 4)
           @#'x
           (deref #'x)
           (@#'f1 9)
           (apply #'f3 1 [2 3])
           (apply #'fv 1 [2 3 4])
           (#'inc 41)
           (@#'inc 41)
           (apply #'inc [41])])
    "##;
    assert_eq!(run(source), "\"[7 42 6 6 10 10 10 6 6 42 42 42]\"\n");

    // None and Prepare keep Var construction un-lowered.
    let none_js = emit_readable(source, OptimizationLevel::None);
    let prep_js = emit_readable(source, OptimizationLevel::Prepare);
    assert!(
        none_js.contains("definitionVar"),
        "None must not lower literal Var calls"
    );
    assert!(
        prep_js.contains("definitionVar"),
        "Prepare must not lower literal Var calls"
    );

    // Dev build keeps Var construction un-lowered (for dev reload Var unbinding).
    let dev_prog = analyze_files(
        "app.main",
        &[(
            "app/main.cljs",
            "(ns app.main) (defn f [x] (+ x 1)) (defn main [] [(#'f 1) (@#'f 2) (apply #'f [3])])",
        )],
    );
    let dev_out = emit_dev_build(&dev_prog, &[]);
    let main_unit = dev_out
        .iter()
        .find(|f| f.name == "app.main.js")
        .expect("app.main.js unit");
    assert!(
        main_unit.text.contains("definitionVar"),
        "Dev build must not lower literal Var calls"
    );

    // Advanced lowers every non-escaping site and slices away all Var runtime units.
    let adv_js = emit_readable(source, OptimizationLevel::Advanced);
    assert!(
        !adv_js.contains("definitionVar")
            && !adv_js.contains("makeVar")
            && !adv_js.contains("VarCell")
            && !adv_js.contains("varPrototype"),
        "Advanced should drop Var runtime units when no Var escapes:\n{adv_js}"
    );
}

#[test]
fn escaping_var_keeps_identity_and_metadata_while_non_escaping_lowers() {
    let source = r##"
        (defn ^{:doc "adds one"} f [x] (+ x 1))
        (def held #'f)
        (pr-str
          [(#'f 10)
           (@#'f 20)
           (apply #'f [30])
           (identical? #'f #'f)
           (var? held)
           (:doc (meta held))
           (= 'f (:name (meta held)))])
    "##;
    assert_eq!(
        run(source),
        "\"[11 21 31 false true \\\"adds one\\\" true]\"\n"
    );
}

#[test]
fn live_binding_reads_redefinition_with_redefs_and_binding() {
    let source = r##"
        (defn f [x] (+ x 1))
        (defn g [x] (+ x 100))
        (defn ^:dynamic *df* [x] (* x 2))
        (def ^:dynamic *dv* 10)
        (def r1 [(#'f 5) (@#'f 5) (apply #'f [5])])
        (set! f g)
        (def r2 [(#'f 5) (@#'f 5) (apply #'f [5])])
        (def r3
          (with-redefs [f (fn [x] (+ x 1000))
                        inc (fn [x] (+ x 50))]
            [(#'f 5) (@#'f 5) (apply #'f [5]) (#'inc 1) (@#'inc 1) (apply #'inc [1])]))
        (def r4 [(#'f 5) (@#'f 5) (apply #'f [5]) (#'inc 1)])
        (def r5
          (binding [*df* (fn [x] (* x 10))
                    *dv* 99]
            [(#'*df* 3) (@#'*df* 3) (apply #'*df* [3]) @#'*dv*]))
        (def r6 [(#'*df* 3) (@#'*df* 3) (apply #'*df* [3]) @#'*dv*])
        (pr-str [r1 r2 r3 r4 r5 r6])
    "##;
    assert_eq!(
        run(source),
        "\"[[6 6 6] [105 105 105] [1005 1005 1005 51 51 51] [105 105 105 2] [30 30 30 99] [6 6 6 10]]\"\n"
    );
    let adv_js = emit_readable(source, OptimizationLevel::Advanced);
    assert!(
        !adv_js.contains("definitionVar") && !adv_js.contains("VarCell"),
        "Mutable/rebound non-escaping literal Var sites should still lower without VarCell"
    );
}

#[test]
fn unbound_nil_non_fn_and_callable_non_fn_roots_match_unlowered() {
    let source = r##"
        (declare u)
        (def n nil)
        (def bad 42)
        (def kw :a)
        (def mp {:a 77})
        (def st #{:a})
        (def rf (reify IFn (-invoke [_ x] (+ x 5))))
        (deftype Box [k] IFn (-invoke [_ x] (+ k x)))
        (def bx (Box. 8))
        (defmulti mm identity)
        (defmethod mm :k [_] :matched)
        (defn base-fn [x] (+ x 1))
        (def nested #'base-fn)
        (defn err-msg [thunk]
          (try (thunk) :no-err (catch :default e (.-message e))))
        (defn call-err-kind [thunk]
          (try
            (thunk) :no-err
            (catch :default e
              [(instance? js/TypeError e)
               (boolean (re-find #"call is not a function" (.-message e)))])))
        (let [a (atom 0)
              unbound-call-0 (err-msg #(#'u))
              unbound-call-1 (err-msg #(#'u 1))
              unbound-call-eff (err-msg #(#'u (do (swap! a inc) 1)))
              eff-after-call @a
              unbound-arg-throws (err-msg #(#'u (throw (js/Error. "arg-boom"))))
              unbound-apply (err-msg #(apply #'u [1 2]))
              unbound-apply-lazy (err-msg #(apply #'u (map (fn [_] (throw (js/Error. "lazy-boom"))) [1])))
              unbound-apply-nonseq (err-msg #(apply #'u 42))
              nil-call (err-msg #(#'n 1))
              nil-apply (err-msg #(apply #'n [1 2]))
              bad-call (call-err-kind #(#'bad 1))
              bad-deref-call (call-err-kind #(@#'bad 1))
              bad-apply (call-err-kind #(apply #'bad [1 2]))
              bad-arg-throws (err-msg #(#'bad (throw (js/Error. "bad-arg-boom"))))]
          (pr-str
            [(= nil @#'u)
             unbound-call-0
             unbound-call-1
             unbound-call-eff
             eff-after-call
             unbound-arg-throws
             unbound-apply
             unbound-apply-lazy
             unbound-apply-nonseq
             nil-call
             nil-apply
             bad-call
             bad-deref-call
             bad-apply
             bad-arg-throws
             [(#'kw {:a 1}) (@#'kw {:a 1}) (apply #'kw [{:a 1}]) (#'kw {:b 2} :nf)]
             [(#'mp :a) (@#'mp :a) (apply #'mp [:a])]
             [(#'st :a) (@#'st :a) (apply #'st [:a])]
             [(#'rf 3) (@#'rf 3) (apply #'rf [3])]
             [(#'bx 3) (@#'bx 3) (apply #'bx [3])]
             [(#'mm :k) (@#'mm :k) (apply #'mm [:k])]
             [(#'nested 4) (@#'nested 4) (apply #'nested [4])]]))
    "##;
    assert_eq!(
        run(source),
        "\"[true \\\"Cannot read properties of undefined (reading 'call')\\\" \\\"Cannot read properties of undefined (reading 'call')\\\" \\\"Cannot read properties of undefined (reading 'call')\\\" 1 \\\"arg-boom\\\" \\\"Cannot read properties of undefined (reading 'call')\\\" \\\"lazy-boom\\\" \\\"42 is not ISeqable\\\" \\\"Cannot read properties of null (reading 'call')\\\" \\\"Cannot read properties of null (reading 'call')\\\" [true true] [true true] [true true] \\\"bad-arg-boom\\\" [1 1 1 :nf] [77 77 77] [:a :a :a] [8 8 8] [11 11 11] [:matched :matched :matched] [5 5 5]]\"\n"
    );
}

#[test]
fn argument_evaluation_order_and_25_args_preserved() {
    // 1. `(#'f arg)` reads live `f` AFTER evaluating `arg` (so `set! f g` in arg
    //    selects `g`), whereas `(@#'f arg)` derefs `f` BEFORE evaluating `arg`
    //    (so it calls the old `f`).
    // 2. `(apply #'f a0 ... tail)` evaluates args left-to-right BEFORE reading `f`.
    // 3. 0, 1, 2, 3, 20, 21, 22, 25 literal args and apply match across all levels.
    let source = r##"
        (def log (atom []))
        (defn record [tag val] (swap! log conj tag) val)
        (def f (fn [a b] [:old a b]))
        (def g (fn [a b] [:new a b]))
        (def r-var-mut (#'f (record :a1 1) (do (record :a2 2) (set! f g) 2)))
        (set! f (fn [a b] [:old a b]))
        (def r-deref-mut (@#'f (record :b1 1) (do (record :b2 2) (set! f g) 2)))
        (set! f (fn [a b] [:old a b]))
        (def r-apply-mut (apply #'f (record :c1 1) (do (record :c2 2) (set! f g) [2])))
        (def z 10)
        (set! f (fn [a b] [a b]))
        (def r-global-order (#'f z (do (set! z 99) (set! f (fn [a b] [:after a b])) 20)))

        (defn many [& xs] [(count xs) (first xs) (last xs)])
        (defn fixed0 [] :zero)
        (def mut-many (fn [& xs] [:m (count xs) (last xs)]))
        (when (= 0 1) (set! mut-many many))
        (def r-arities
          [(#'fixed0)
           (#'many)
           (#'many 1)
           (#'many 1 2)
           (#'many 1 2 3)
           (#'many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
           (#'many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
           (#'many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22)
           (#'many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25)
           (#'mut-many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25)
           (apply #'many (range 1 26))
           (apply #'mut-many 1 2 (range 3 26))])
        (pr-str [@log r-var-mut r-deref-mut r-apply-mut r-global-order r-arities])
    "##;
    assert_eq!(
        run(source),
        "\"[[:a1 :a2 :b1 :b2 :c1 :c2] [:new 1 2] [:old 1 2] [:new 1 2] [:after 10 20] [:zero [0 nil nil] [1 1 1] [2 1 2] [3 1 3] [20 1 20] [21 1 21] [22 1 22] [25 1 25] [:m 25 25] [25 1 25] [:m 25 25]]]\"\n"
    );
}

#[test]
fn fallbacks_when_var_object_or_default_extended_on_ifn_or_ideref() {
    // 1. extend-type Var IFn: blocks (#'f ...) and (apply #'f ...), keeps @#'f lowered.
    let s1 = r##"
        (defn f [x] (+ x 1))
        (extend-type Var
          IFn
          (-invoke ([_ x] (+ x 100))))
        (pr-str [(#'f 5) (apply #'f [5]) (@#'f 5)])
    "##;
    assert_eq!(run(s1), "\"[105 105 6]\"\n");
    assert!(
        emit_readable(s1, OptimizationLevel::Advanced).contains("definitionVar"),
        "extend-type Var IFn must fall back"
    );

    // 2. extend-protocol IFn Var
    let s2 = r##"
        (defn f [x] (+ x 1))
        (extend-protocol IFn
          Var
          (-invoke ([_ x] (+ x 200))))
        (pr-str [(#'f 5) (apply #'f [5])])
    "##;
    assert_eq!(run(s2), "\"[205 205]\"\n");

    // 3. extend-type Var IDeref: blocks @#'f, keeps (#'f ...) working.
    let s3 = r##"
        (defn f [x] (+ x 1))
        (extend-type Var
          IDeref
          (-deref [_] :custom-deref))
        (pr-str [@#'f (deref #'f) (#'f 5)])
    "##;
    assert_eq!(run(s3), "\"[:custom-deref :custom-deref 6]\"\n");
    assert!(
        emit_readable(s3, OptimizationLevel::Advanced).contains("definitionVar"),
        "extend-type Var IDeref must fall back"
    );

    // 4. extend-protocol IDeref Var
    let s4 = r##"
        (def x 10)
        (extend-protocol IDeref
          Var
          (-deref [_] :proto-deref))
        (pr-str [@#'x (deref #'x)])
    "##;
    assert_eq!(run(s4), "\"[:proto-deref :proto-deref]\"\n");

    // 5. extend-type Var Object (call ...)
    let s5 = r##"
        (defn f [x] (+ x 1))
        (extend-type Var
          Object
          (call [_ _ x] (+ x 300)))
        (pr-str (#'f 5))
    "##;
    assert_eq!(run(s5), "\"305\"\n");

    // 6. extend-type js/Object IDeref (inherited by VarCell via Object.prototype)
    let s6 = r##"
        (def x 10)
        (extend-type js/Object
          IDeref
          (-deref [_] :jsobj-deref))
        (pr-str [@#'x (deref #'x)])
    "##;
    assert_eq!(run(s6), "\"[:jsobj-deref :jsobj-deref]\"\n");
    assert!(
        emit_readable(s6, OptimizationLevel::Advanced).contains("definitionVar"),
        "extend-type js/Object IDeref must fall back"
    );

    // 7. extend-type default / object / js/Object on IFn and IDeref must fall back.
    for (target, proto, method) in [
        ("default", "IFn", "(-invoke ([_ x] (+ x 400)))"),
        ("object", "IFn", "(-invoke ([_ x] (+ x 400)))"),
        ("js/Object", "IFn", "(-invoke ([_ x] (+ x 400)))"),
        ("default", "IDeref", "(-deref [_] :def-deref)"),
        ("object", "IDeref", "(-deref [_] :obj-deref)"),
    ] {
        let src = format!(
            "(defn f [x] (+ x 1)) (extend-type {target} {proto} {method}) (pr-str [(#'f 5) (@#'f 5) (apply #'f [5])])"
        );
        let _ = run(&src);
        assert!(
            emit_readable(&src, OptimizationLevel::Advanced).contains("definitionVar"),
            "extend-type {target} {proto} must prevent lowering"
        );
    }

    // 8. Indirect target `(let [T Var] (extend-type T IFn ...))` and `(def T Var)`
    let s8 = r##"
        (defn f [x] (+ x 1))
        (let [T Var]
          (extend-type T
            IFn
            (-invoke ([_ x] (+ x 500)))))
        (pr-str (#'f 5))
    "##;
    assert_eq!(run(s8), "\"505\"\n");

    let s9 = r##"
        (def x 10)
        (def T Var)
        (extend-type T
          IDeref
          (-deref [_] :indirect-deref))
        (pr-str @#'x)
    "##;
    assert_eq!(run(s9), "\":indirect-deref\"\n");

    // 9. Direct prototype patch via Object.defineProperty and specify! on Var.prototype
    let s10 = r##"
        (defn f [x] (+ x 1))
        (js/Object.defineProperty (.-prototype Var) "call"
          #js {:value (fn [_ x] (+ x 600)) :writable true :configurable true})
        (pr-str (#'f 5))
    "##;
    assert_eq!(run(s10), "\"605\"\n");
    assert!(
        emit_readable(s10, OptimizationLevel::Advanced).contains("definitionVar"),
        "Object.defineProperty on Var.prototype must prevent lowering"
    );

    let s11 = r##"
        (defn f [x] (+ x 1))
        (specify! (.-prototype Var)
          IFn
          (-invoke ([_ x] (+ x 700))))
        (pr-str (#'f 5))
    "##;
    assert_eq!(run(s11), "\"705\"\n");

    // 10. Replaced `deref` and `apply` keep Var un-lowered so replacements observe it.
    let s12 = r##"
        (defn f [x] (+ x 1))
        (pr-str
          [(with-redefs [deref (fn [v] [:deref (var? v)])]
             @#'f)
           (with-redefs [apply (fn [v xs] [:apply (var? v) xs])]
             (apply #'f [5]))])
    "##;
    assert_eq!(run(s12), "\"[[:deref true] [:apply true [5]]]\"\n");

    // 11. Dynamic code loading (`js/eval`, `.-__proto__`, `(aget js/Object "prototype")`)
    //     cannot be proven free of Var extensions: fall back.
    let s13 = r##"
        (defn f [x] (+ x 1))
        (when (< (js/Math.random) 0) (js/eval "1"))
        (pr-str [(#'f 5) (@#'f 5) (apply #'f [5])])
    "##;
    assert_eq!(run(s13), "\"[6 6 6]\"\n");
    assert!(
        emit_readable(s13, OptimizationLevel::Advanced).contains("definitionVar"),
        "js/eval must prevent lowering"
    );

    let s14 = r##"
        (defn f [x] (+ x 1))
        (when (< (js/Math.random) 0) (aget js/Object "prototype"))
        (pr-str [(#'f 5) (@#'f 5)])
    "##;
    assert_eq!(run(s14), "\"[6 6]\"\n");
    assert!(
        emit_readable(s14, OptimizationLevel::Advanced).contains("definitionVar"),
        "aget js/Object \"prototype\" must prevent lowering"
    );

    let s15 = r##"
        (defn f [x] (+ x 1))
        (when (< (js/Math.random) 0) (.-__proto__ #js {}))
        (pr-str [(#'f 5) (@#'f 5)])
    "##;
    assert_eq!(run(s15), "\"[6 6]\"\n");
    assert!(
        emit_readable(s15, OptimizationLevel::Advanced).contains("definitionVar"),
        ".-__proto__ must prevent lowering"
    );
}

#[test]
fn prototype_mutation_via_reflect_assign_and_computed_keys_prevents_lowering() {
    // 1. `(def V (type #'f))` followed by `js/Reflect.set` over the own
    //    property names of `(.-prototype V)` breaks `@#'f` at runtime; must
    //    NOT lower so `@#'f` throws identically across None/Prepare/Advanced.
    let s_reflect = r##"
        (defn f [x] (+ x 1))
        (def V (type #'f))
        (doseq [k (js/Object.getOwnPropertyNames (.-prototype V))]
          (js/Reflect.set (.-prototype V) k nil))
        (pr-str (try (@#'f 5) :no-err (catch :default _ :threw)))
    "##;
    assert_eq!(run(s_reflect), "\":threw\"\n");
    assert!(
        emit_readable(s_reflect, OptimizationLevel::Advanced).contains("definitionVar"),
        "Reflect.set over (.-prototype (type #'f)) must prevent lowering"
    );

    // 2. Computed-key `Reflect.set` without even spelling `.prototype`.
    let s_reflect_hidden = r##"
        (defn f [x] (+ x 1))
        (def p (aget (type #'f) (str "proto" "type")))
        (doseq [k (js/Object.getOwnPropertyNames p)]
          (js/Reflect.set p k nil))
        (pr-str (try (@#'f 5) :no-err (catch :default _ :threw)))
    "##;
    assert_eq!(run(s_reflect_hidden), "\":threw\"\n");
    assert!(
        emit_readable(s_reflect_hidden, OptimizationLevel::Advanced).contains("definitionVar"),
        "Reflect.set on computed prototype lookup must prevent lowering"
    );

    // 3. Computed-key `aset` without spelling `.prototype`.
    let s_aset_computed = r##"
        (defn f [x] (+ x 1))
        (def p (aget (type #'f) (str "proto" "type")))
        (doseq [k (js/Object.getOwnPropertyNames p)]
          (aset p k nil))
        (pr-str (try (@#'f 5) :no-err (catch :default _ :threw)))
    "##;
    assert_eq!(run(s_aset_computed), "\":threw\"\n");
    assert!(
        emit_readable(s_aset_computed, OptimizationLevel::Advanced).contains("definitionVar"),
        "Computed-key aset on non-fresh target must prevent lowering"
    );

    // 4. Computed-key `js-delete` without spelling `.prototype`.
    let s_delete_computed = r##"
        (defn f [x] (+ x 1))
        (def p (aget (type #'f) (str "proto" "type")))
        (doseq [k (js/Object.getOwnPropertyNames p)]
          (js-delete p k))
        (pr-str (try (@#'f 5) :no-err (catch :default _ :threw)))
    "##;
    assert_eq!(run(s_delete_computed), "\":threw\"\n");
    assert!(
        emit_readable(s_delete_computed, OptimizationLevel::Advanced).contains("definitionVar"),
        "Computed-key js-delete on non-fresh target must prevent lowering"
    );

    // 5. `js/Object.assign` on a non-fresh target without spelling `.prototype`
    //    (keeping `patch` a fresh `let`-bound `#js {}` so only `Object.assign` triggers the gate).
    let s_assign = r##"
        (defn f [x] (+ x 1))
        (def p (aget (type #'f) (str "proto" "type")))
        (let [patch #js {}]
          (doseq [k (js/Object.getOwnPropertyNames p)]
            (aset patch k nil))
          (js/Object.assign p patch))
        (pr-str (try (@#'f 5) :no-err (catch :default _ :threw)))
    "##;
    assert_eq!(run(s_assign), "\":threw\"\n");
    assert!(
        emit_readable(s_assign, OptimizationLevel::Advanced).contains("definitionVar"),
        "Object.assign on non-fresh target must prevent lowering"
    );
}

#[test]
fn cljs_test_and_standard_libraries_still_lower_literal_var_calls() {
    // 1. A cljs.test program still lowers non-escaping literal Var calls even
    //    while escaping test Vars keep definitionVar for test metadata.
    let test_prog = analyze_files(
        "app.main",
        &[(
            "app/main.cljs",
            r##"
            (ns app.main (:require [cljs.test :refer [deftest is test-vars]]))
            (defn my-add-one [x] (+ x 1))
            (deftest sample
              (is (= 42 (#'my-add-one 41)))
              (is (= 43 (@#'my-add-one 42))))
            (test-vars [#'sample])
            "##,
        )],
    );
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let test_adv = prepare_application(&test_prog, opts).emit_js();
    assert!(
        test_adv.contains("\"app.main\", \"sample\"")
            && !test_adv.contains("\"app.main\", \"my-add-one\""),
        "cljs.test program should lower non-escaping (#'my-add-one 41) and (@#'my-add-one 42):\n{test_adv}"
    );

    // 2. Standard libraries (including cljs.math with typed-array computed aset,
    //    clojure.data, zip, datafy, core.protocols, string) plus safe
    //    Object.assign on fresh #js {} and literal-index aset still lower all
    //    three forms and drop Var units.
    let std_prog = analyze_files(
        "app.main",
        &[(
            "app/main.cljs",
            r##"
            (ns app.main
              (:require [cljs.math :as math]
                        [clojure.data :as data]
                        [clojure.datafy :as datafy]
                        [clojure.string :as str]
                        [clojure.zip :as zip]))
            (defn my-inc [x] (+ x 1))
            (def arr (array 1 2))
            (aset arr 0 9)
            (def merged (js/Object.assign #js {} #js {:a 1}))
            (js/console.log
              (pr-str
                [(#'my-inc 41)
                 (@#'my-inc 41)
                 (apply #'my-inc [41])
                 (math/copy-sign 1.0 -2.0)
                 (first (data/diff {:a 1} {:a 2}))
                 (datafy/datafy [1])
                 (str/upper-case "hi")
                 (zip/node (zip/vector-zip [1]))
                 (aget arr 0)
                 (.-a merged)]))
            "##,
        )],
    );
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let std_adv = prepare_application(&std_prog, opts).emit_js();
    assert!(
        !std_adv.contains("definitionVar") && !std_adv.contains("makeVar"),
        "Standard libraries + fresh Object.assign + literal-index aset should still lower literal Var calls:\n{std_adv}"
    );

    // 3. clojure.walk (which uses a fixed-index js* cell) still lowers `(#'f ...)`
    //    and `(@#'f ...)` and drops Var units.
    let walk_prog = analyze_files(
        "app.main",
        &[(
            "app/main.cljs",
            r##"
            (ns app.main (:require [clojure.walk :as walk]))
            (defn my-inc [x] (+ x 1))
            (js/console.log (pr-str [(#'my-inc 41) (@#'my-inc 41) (walk/postwalk identity [1])]))
            "##,
        )],
    );
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let walk_adv = prepare_application(&walk_prog, opts).emit_js();
    assert!(
        !walk_adv.contains("definitionVar") && !walk_adv.contains("makeVar"),
        "clojure.walk should still lower (#'my-inc 41) and (@#'my-inc 41):\n{walk_adv}"
    );
}

#[test]
fn forward_declared_defn_preserves_unbound_error_text_and_drops_var_units() {
    let source = r##"
        (declare f g h k)
        (def e1 (try (#'f 1) (catch :default e (.-message e))))
        (def e2 (try (@#'f 1) (catch :default e (.-message e))))
        (def e3 (try (apply #'f [1]) (catch :default e (.-message e))))
        (defn caller-call [] (#'g 1))
        (defn caller-deref [] (@#'h 1))
        (defn caller-apply [] (apply #'k [1]))
        (def e4 (try (caller-call) (catch :default e (.-message e))))
        (def e5 (try (caller-deref) (catch :default e (.-message e))))
        (def e6 (try (caller-apply) (catch :default e (.-message e))))
        (defn f [x] (+ x 1))
        (defn g [x] (+ x 2))
        (defn h [x] (+ x 3))
        (defn k [x] (+ x 4))
        (pr-str [e1 e2 e3 e4 e5 e6 (#'f 1) (@#'f 1) (apply #'f [1]) (caller-call) (caller-deref) (caller-apply)])
    "##;
    assert_eq!(
        run(source),
        "\"[\\\"Cannot read properties of undefined (reading 'call')\\\" \\\"Cannot read properties of undefined (reading 'call')\\\" \\\"Cannot read properties of undefined (reading 'call')\\\" \\\"Cannot read properties of undefined (reading 'call')\\\" \\\"Cannot read properties of undefined (reading 'call')\\\" \\\"Cannot read properties of undefined (reading 'call')\\\" 2 2 2 3 4 5]\"\n"
    );
    let adv = emit_readable(source, OptimizationLevel::Advanced);
    assert!(
        !adv.contains("definitionVar") && !adv.contains("VarCell"),
        "Forward-declared non-escaping Var calls should still drop Var units:\n{adv}"
    );
}

#[test]
fn disjoint_extensions_still_lower_literal_var_calls() {
    let source = r##"
        (defprotocol Tag (-tag [x]))
        (deftype Box [v]
          IFn
          (-invoke [_ x] (+ v x))
          IDeref
          (-deref [_] v))
        (extend-type Var
          Tag
          (-tag [_] :var-tag))
        (defn f [x] (+ x 1))
        (def b (Box. 10))
        (pr-str [(#'f 5) (@#'f 5) (apply #'f [5]) (b 3) @b (instance? Var b)])
    "##;
    assert_eq!(run(source), "\"[6 6 6 13 10 false]\"\n");
    let adv = emit_readable(source, OptimizationLevel::Advanced);
    assert!(
        !adv.contains("definitionVar") && adv.contains("g4(5), g4(5), rt$apply(g4,"),
        "Disjoint extensions (Box IFn/IDeref, Var Tag, instance? Var) should still lower literal Var calls:\n{adv}"
    );
}

#[test]
fn lazy_chunk_var_extensions_prevent_lowering_in_startup() {
    // Case A: lazy chunk extends Var on IFn -> startup must NOT lower (#'f ...) / (apply #'f ...).
    let adv_ifn = run_chunked_all_levels(&[
        (
            "app/lazy_ifn.cljs",
            r##"
            (ns app.lazy-ifn)
            (extend-type Var
              IFn
              (-invoke ([_ x] (+ x 900))))
            (def loaded true)
            "##,
        ),
        (
            "app/main.cljs",
            r##"
            (ns app.main (:require [light.lazy :as lazy]))
            (defn f [x] (+ x 1))
            (def chunk (lazy/loadable app.lazy-ifn/loaded))
            (def before [(#'f 5) (apply #'f [5])])
            (.then (lazy/load chunk)
                   (fn [_]
                     (js/console.log (pr-str [before [(#'f 5) (apply #'f [5])]]))))
            "##,
        ),
    ]);
    assert!(
        adv_ifn[0].1.contains("definitionVar"),
        "Lazy chunk extending Var on IFn must disable startup lowering"
    );

    // Case B: lazy chunk extends Var on IDeref -> startup must NOT lower @#'f.
    let adv_deref = run_chunked_all_levels(&[
        (
            "app/lazy_deref.cljs",
            r##"
            (ns app.lazy-deref)
            (extend-type Var
              IDeref
              (-deref [_] :lazy-deref))
            (def loaded true)
            "##,
        ),
        (
            "app/main.cljs",
            r##"
            (ns app.main (:require [light.lazy :as lazy]))
            (def x 42)
            (def chunk (lazy/loadable app.lazy-deref/loaded))
            (def before @#'x)
            (.then (lazy/load chunk)
                   (fn [_]
                     (js/console.log (pr-str [before @#'x]))))
            "##,
        ),
    ]);
    assert!(
        adv_deref[0].1.contains("definitionVar"),
        "Lazy chunk extending Var on IDeref must disable startup deref lowering"
    );

    // Case C: lazy chunk extends js/Object on IDeref -> startup must NOT lower @#'x.
    let adv_obj = run_chunked_all_levels(&[
        (
            "app/lazy_obj.cljs",
            r##"
            (ns app.lazy-obj)
            (extend-type js/Object
              IDeref
              (-deref [_] :lazy-obj-deref))
            (def loaded true)
            "##,
        ),
        (
            "app/main.cljs",
            r##"
            (ns app.main (:require [light.lazy :as lazy]))
            (def x 42)
            (def chunk (lazy/loadable app.lazy-obj/loaded))
            (def before @#'x)
            (.then (lazy/load chunk)
                   (fn [_]
                     (js/console.log (pr-str [before @#'x]))))
            "##,
        ),
    ]);
    assert!(
        adv_obj[0].1.contains("definitionVar"),
        "Lazy chunk extending js/Object on IDeref must disable startup deref lowering"
    );

    // Case D: lazy chunk does NOT extend Var/Object/default -> startup DOES lower and drops Var units.
    let adv_clean = run_chunked_all_levels(&[
        (
            "app/lazy_clean.cljs",
            r##"
            (ns app.lazy-clean)
            (deftype LocalFn [] IFn (-invoke [_ x] (+ x 2)))
            (def helper (LocalFn.))
            "##,
        ),
        (
            "app/main.cljs",
            r##"
            (ns app.main (:require [light.lazy :as lazy]))
            (defn f [x] (+ x 1))
            (def chunk (lazy/loadable app.lazy-clean/helper))
            (def before (#'f 5))
            (.then (lazy/load chunk)
                   (fn [h]
                     (js/console.log (pr-str [before (#'f 6) (h 10)]))))
            "##,
        ),
    ]);
    let adv_all: String = adv_clean
        .iter()
        .map(|(_, s)| s.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !adv_all.contains("definitionVar") && !adv_all.contains("makeVar"),
        "Clean lazy chunk should allow lowering literal Var calls across chunks"
    );
}
