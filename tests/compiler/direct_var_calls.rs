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
            && !adv_js.contains("constVar")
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
        !adv_js.contains("definitionVar")
            && !adv_js.contains("constVar")
            && !adv_js.contains("VarCell"),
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
    let s1_adv = emit_readable(s1, OptimizationLevel::Advanced);
    assert!(
        s1_adv.contains("rt$constVar(") && !s1_adv.contains("definitionVar"),
        "extend-type Var IFn must fall back to constVar (not lower, not definitionVar):\n{s1_adv}"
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
    let s3_adv = emit_readable(s3, OptimizationLevel::Advanced);
    assert!(
        s3_adv.contains("rt$constVar(") && !s3_adv.contains("definitionVar"),
        "extend-type Var IDeref must fall back to constVar (not lower, not definitionVar):\n{s3_adv}"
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
    let s6_adv = emit_readable(s6, OptimizationLevel::Advanced);
    assert!(
        s6_adv.contains("rt$constVar(") && !s6_adv.contains("definitionVar"),
        "extend-type js/Object IDeref must fall back to constVar:\n{s6_adv}"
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
        let adv = emit_readable(&src, OptimizationLevel::Advanced);
        assert!(
            adv.contains("rt$constVar(") && !adv.contains("definitionVar"),
            "extend-type {target} {proto} must prevent lowering and emit constVar:\n{adv}"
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
    let s10_adv = emit_readable(s10, OptimizationLevel::Advanced);
    assert!(
        s10_adv.contains("rt$constVar(") && !s10_adv.contains("definitionVar"),
        "Object.defineProperty on Var.prototype must prevent lowering and emit constVar:\n{s10_adv}"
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
    let s13_adv = emit_readable(s13, OptimizationLevel::Advanced);
    assert!(
        s13_adv.contains("definitionVar") && !s13_adv.contains("constVar"),
        "js/eval must prevent lowering and disable constVar:\n{s13_adv}"
    );

    let s14 = r##"
        (defn f [x] (+ x 1))
        (when (< (js/Math.random) 0) (aget js/Object "prototype"))
        (pr-str [(#'f 5) (@#'f 5)])
    "##;
    assert_eq!(run(s14), "\"[6 6]\"\n");
    let s14_adv = emit_readable(s14, OptimizationLevel::Advanced);
    assert!(
        s14_adv.contains("rt$constVar(") && !s14_adv.contains("definitionVar"),
        "aget js/Object \"prototype\" must prevent lowering and emit constVar:\n{s14_adv}"
    );

    let s15 = r##"
        (defn f [x] (+ x 1))
        (when (< (js/Math.random) 0) (.-__proto__ #js {}))
        (pr-str [(#'f 5) (@#'f 5)])
    "##;
    assert_eq!(run(s15), "\"[6 6]\"\n");
    let s15_adv = emit_readable(s15, OptimizationLevel::Advanced);
    assert!(
        s15_adv.contains("rt$constVar(") && !s15_adv.contains("definitionVar"),
        ".-__proto__ must prevent lowering and emit constVar:\n{s15_adv}"
    );
}

#[test]
fn prototype_mutation_via_reflect_and_type_constructor_prototype_prevents_lowering() {
    // Every case below mutates Var's prototype so `@#'f` throws at runtime;
    // asserting `run(...)` matches across None/Prepare/Advanced proves the gate
    // kept `@#'f` un-lowered (lowering would return `f` and fail with `:no-err`).

    // 1. `(def V (type #'f))` + `js/Reflect.set` over `(.-prototype V)`.
    let s_reflect = r##"
        (defn f [x] (+ x 1))
        (def V (type #'f))
        (doseq [k (js/Object.getOwnPropertyNames (.-prototype V))]
          (js/Reflect.set (.-prototype V) k nil))
        (pr-str (try (@#'f 5) :no-err (catch :default _ :threw)))
    "##;
    assert_eq!(run(s_reflect), "\":threw\"\n");

    // 2. Spelled `js/Reflect.set` without spelling `.prototype`.
    let s_reflect_set = r##"
        (defn f [x] (+ x 1))
        (def p (aget (type #'f) (str "proto" "type")))
        (doseq [k (js/Object.getOwnPropertyNames p)]
          (js/Reflect.set p k nil))
        (pr-str (try (@#'f 5) :no-err (catch :default _ :threw)))
    "##;
    assert_eq!(run(s_reflect_set), "\":threw\"\n");

    // 3. Spelled `js/Reflect.deleteProperty` without spelling `.prototype`.
    let s_reflect_delete = r##"
        (defn f [x] (+ x 1))
        (def p (aget (type #'f) (str "proto" "type")))
        (doseq [k (js/Object.getOwnPropertyNames p)]
          (js/Reflect.deleteProperty p k))
        (pr-str (try (@#'f 5) :no-err (catch :default _ :threw)))
    "##;
    assert_eq!(run(s_reflect_delete), "\":threw\"\n");

    // 4. `.prototype` from `(type #'f)` mutated via `aset` (no `Reflect`).
    let s_type_proto = r##"
        (defn f [x] (+ x 1))
        (def V (type #'f))
        (let [p (.-prototype V)]
          (doseq [k (js/Object.getOwnPropertyNames p)]
            (aset p k nil)))
        (pr-str (try (@#'f 5) :no-err (catch :default _ :threw)))
    "##;
    assert_eq!(run(s_type_proto), "\":threw\"\n");

    // 5. `.prototype` from `(.-constructor #'f)` mutated via `js-delete` (no `Reflect`).
    let s_ctor_proto = r##"
        (defn f [x] (+ x 1))
        (def C (.-constructor #'f))
        (let [p (.-prototype C)]
          (doseq [k (js/Object.getOwnPropertyNames p)]
            (js-delete p k)))
        (pr-str (try (@#'f 5) :no-err (catch :default _ :threw)))
    "##;
    assert_eq!(run(s_ctor_proto), "\":threw\"\n");
}

#[test]
fn ordinary_js_interop_cljs_test_and_stdlibs_still_lower_literal_var_calls() {
    // 1. A `cljs.test` `test-vars` program with a helper doing `(aset arr i v)`
    //    on an array parameter still lowers non-escaping `(#'my-add-one 41)`
    //    and `(@#'my-add-one 42)`.
    let test_prog = analyze_files(
        "app.main",
        &[(
            "app/main.cljs",
            r##"
            (ns app.main (:require [cljs.test :refer [deftest is test-vars]]))
            (defn set-at [arr i v] (aset arr i v) arr)
            (defn my-add-one [x] (+ x 1))
            (deftest sample
              (let [a (set-at (array 1 2) 1 99)]
                (is (= 99 (aget a 1)))
                (is (= 42 (#'my-add-one 41)))
                (is (= 43 (@#'my-add-one 42)))))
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
        "cljs.test test-vars + array-param aset should still lower non-escaping literal Var calls:\n{test_adv}"
    );

    // 2. `(.-prototype js/Array)` still lowers and drops Var runtime units.
    let s_array_proto = r##"
        (defn f [x] (+ x 1))
        (def proto-ok (some? (.-prototype js/Array)))
        (pr-str [proto-ok (#'f 41) (@#'f 41) (apply #'f [41])])
    "##;
    assert_eq!(run(s_array_proto), "\"[true 42 42 42]\"\n");
    let adv_array_proto = emit_readable(s_array_proto, OptimizationLevel::Advanced);
    assert!(
        !adv_array_proto.contains("definitionVar")
            && !adv_array_proto.contains("constVar")
            && !adv_array_proto.contains("makeVar"),
        "(.-prototype js/Array) should still lower literal Var calls:\n{adv_array_proto}"
    );

    // 3. Computed-key `aset`/`unchecked-set`/`js-delete` and `js/Object.assign`
    //    on an object from `js/JSON.parse` still lower and drop Var runtime units.
    let s_json_parse = r##"
        (defn f [x] (+ x 1))
        (defn mutate-parsed [s k v del-k]
          (let [o (js/JSON.parse s)]
            (aset o k v)
            (unchecked-set o (str k "2") (+ v 1))
            (js-delete o del-k)
            (js/Object.assign o #js {:extra 7})
            [(aget o k) (aget o (str k "2")) (aget o del-k) (.-extra o)]))
        (pr-str [(mutate-parsed "{\"drop\":1}" "keep" 10 "drop") (#'f 41) (@#'f 41) (apply #'f [41])])
    "##;
    assert_eq!(run(s_json_parse), "\"[[10 11 nil 7] 42 42 42]\"\n");
    let adv_json_parse = emit_readable(s_json_parse, OptimizationLevel::Advanced);
    assert!(
        !adv_json_parse.contains("definitionVar")
            && !adv_json_parse.contains("constVar")
            && !adv_json_parse.contains("makeVar"),
        "Computed-key set/delete and Object.assign on JSON.parse object should still lower:\n{adv_json_parse}"
    );

    // 4. Standard libraries (cljs.math, clojure.data, zip, datafy, string, walk)
    //    still lower non-escaping literal Var calls and drop Var units.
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
            (js/console.log
              (pr-str
                [(#'my-inc 41)
                 (@#'my-inc 41)
                 (apply #'my-inc [41])
                 (math/copy-sign 1.0 -2.0)
                 (first (data/diff {:a 1} {:a 2}))
                 (datafy/datafy [1])
                 (str/upper-case "hi")
                 (zip/node (zip/vector-zip [1]))]))
            "##,
        )],
    );
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let std_adv = prepare_application(&std_prog, opts).emit_js();
    assert!(
        !std_adv.contains("definitionVar")
            && !std_adv.contains("constVar")
            && !std_adv.contains("makeVar"),
        "Standard libraries should still lower literal Var calls:\n{std_adv}"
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
        !adv.contains("definitionVar") && !adv.contains("constVar") && !adv.contains("VarCell"),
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
        !adv.contains("definitionVar")
            && !adv.contains("constVar")
            && adv.contains("g4(5), g4(5), rt$apply(g4,"),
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
        adv_ifn[0].1.contains("rt$constVar(") && !adv_ifn[0].1.contains("definitionVar"),
        "Lazy chunk extending Var on IFn must disable startup lowering and emit constVar"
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
        adv_deref[0].1.contains("rt$constVar(") && !adv_deref[0].1.contains("definitionVar"),
        "Lazy chunk extending Var on IDeref must disable startup deref lowering and emit constVar"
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
        adv_obj[0].1.contains("rt$constVar(") && !adv_obj[0].1.contains("definitionVar"),
        "Lazy chunk extending js/Object on IDeref must disable startup deref lowering and emit constVar"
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
        !adv_all.contains("definitionVar")
            && !adv_all.contains("constVar")
            && !adv_all.contains("makeVar"),
        "Clean lazy chunk should allow lowering literal Var calls across chunks"
    );
}

#[test]
fn escaping_var_pools_symbol_while_preserving_var_identity_and_hashes() {
    // Pooling the constant symbol passed to `definitionVar` / `makeVar` at
    // `Advanced` (light-cljs-1232):
    // - `(identical? #'f #'f)` stays `false` at every level (Var identity unchanged).
    // - `(identical? (.-sym #'f) (.-sym #'f))` and `(identical? (.-sym #'f) 'ns/f)`
    //   are `true` at `Advanced` (and stay `false` at `None` and `Prepare`).
    // - `(hash (.-sym #'f))`, `(hash #'f)`, `with-meta`, `meta`, and `(symbol #'f)`
    //   agree across all levels without mutating the pooled symbol.
    let files = [(
        "app/main.cljs",
        r##"
        (ns app.main)
        (defn f [x] (+ x 1))
        (defn get-var [] #'f)
        (defn local-var [a] (resolve 'a))
        (defn loop-syms []
          (loop [i 0 prev nil same true]
            (if (< i 4)
              (let [s (.-sym #'f)]
                (recur (inc i) s (and same (or (nil? prev) (identical? prev s)))))
              same)))
        (let [v1 (get-var)
              v2 (get-var)
              lv1 (local-var 1)
              lv2 (local-var 2)
              s1 (.-sym v1)
              s2 (.-sym v2)
              ms (with-meta s1 {:m 1})]
          (js/console.log
            (pr-str
              [(identical? v1 v2)
               (identical? #'f #'f)
               (identical? lv1 lv2)
               (identical? s1 s2)
               (identical? s1 'app.main/f)
               (identical? (.-sym lv1) (.-sym lv2))
               (identical? (.-sym lv1) 'a)
               (loop-syms)
               (identical? (symbol v1) s1)
               (= (hash s1) (hash 'app.main/f) (hash (symbol "app.main" "f")) (hash v1) (hash v2))
               (= (hash (.-sym lv1)) (hash 'a) (hash (symbol "a")) (hash lv1))
               [(meta ms) (meta s1) (meta s2) (meta 'app.main/f)]
               [(= (:ns (meta v1)) 'app.main) (= (:name (meta v1)) 'f)]
               (str v1)
               (v1 41)])))
        "##,
    )];
    let program = analyze_files("app.main", &files);
    for (level, expected_sym_ident) in [
        (OptimizationLevel::None, false),
        (OptimizationLevel::Prepare, false),
        (OptimizationLevel::Advanced, true),
    ] {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        let out = super::optimization::execute(&format!("{js};"));
        let expected = format!(
            "[false false false {expected_sym_ident} {expected_sym_ident} \
             {expected_sym_ident} {expected_sym_ident} {expected_sym_ident} \
             true true true [{{:m 1}} nil nil nil] [true true] \"#'app.main/f\" 42]\n"
        );
        assert_eq!(out, expected, "mismatch at {level}");
    }

    // Readable Advanced JS hoists `rt$symbol("app.main", "f")` and
    // `rt$symbol(null, "a")` once each in the constant table.
    let mut adv_opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    adv_opts.pseudo_names = true;
    let adv_js = prepare_application(&program, adv_opts).emit_js();
    assert_eq!(
        adv_js.matches("rt$symbol(\"app.main\", \"f\")").count(),
        1,
        "app.main/f symbol should be constructed once in constant table:\n{adv_js}"
    );
    assert_eq!(
        adv_js.matches("rt$symbol(null, \"a\")").count(),
        1,
        "local var symbol 'a should be constructed once in constant table:\n{adv_js}"
    );

    // Parallel emission matches serial emission byte-for-byte.
    let serial = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js_with_slots(light_cljs::scheduler::Slots::ONE);
    let parallel = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js_with_slots(light_cljs::scheduler::Slots::new(4).unwrap());
    assert_eq!(
        serial, parallel,
        "parallel emission must match serial emission for pooled Var symbols"
    );

    // Dev builds stay unpooled.
    let dev_out = emit_dev_build(&program, &[]);
    let main_unit = dev_out
        .iter()
        .find(|f| f.name == "app.main.js")
        .expect("app.main.js");
    assert!(
        main_unit
            .text
            .matches("rt.symbol(\"app.main\", \"f\")")
            .count()
            >= 3,
        "dev build should keep Var symbols inline"
    );
}

#[test]
fn single_top_level_var_symbol_stays_inline_and_loop_var_allocates_symbol_once() {
    // A single once-evaluated top-level `#'f` whose symbol appears nowhere else
    // stays inline at `Advanced` (no constant-table overhead).
    let single = analyze_files(
        "app.main",
        &[(
            "app/main.cljs",
            "(ns app.main) (defn f [x] x) (js/console.log (str #'f))",
        )],
    );
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let single_js = prepare_application(&single, opts).emit_js();
    assert!(
        !single_js.contains("= rt$symbol(\"app.main\", \"f\");"),
        "single top-level Var symbol should stay inline:\n{single_js}"
    );
    assert!(
        single_js.contains("rt$constVar(")
            && single_js.contains(", rt$symbol(\"app.main\", \"f\")"),
        "single top-level Var must keep rt$symbol inline inside constVar:\n{single_js}"
    );

    // When the same symbol also appears as a quoted literal at top level, both
    // share one constant table entry.
    let shared = analyze_files(
        "app.main",
        &[(
            "app/main.cljs",
            "(ns app.main) (defn f [x] x) (js/console.log (identical? (.-sym #'f) 'app.main/f))",
        )],
    );
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let shared_js = prepare_application(&shared, opts).emit_js();
    assert_eq!(
        shared_js.matches("rt$symbol(\"app.main\", \"f\")").count(),
        1,
        "Var symbol shared with quoted symbol should pool into one entry:\n{shared_js}"
    );
    let shared_terse = prepare_application(
        &shared,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    assert_eq!(
        super::optimization::execute(&format!("{shared_terse};")),
        "true\n"
    );

    // An escaping `#'f` in a loop builds `SymbolCell` once at load time (not per
    // iteration), while `definitionVar` still runs on every iteration, and a
    // non-escaping `(#'g 41)` in the same program still lowers via 1228.
    let looped = analyze_files(
        "app.main",
        &[(
            "app/main.cljs",
            r##"
            (ns app.main)
            (defn f [x] (+ x 1))
            (defn g [x] (+ x 2))
            (def sink (fn [v] (if (var? v) 1 0)))
            (when (= (.-length js/process.argv) 999) (set! sink (fn [v] (if v 2 0))))
            (let [acc (loop [i 0 a 0]
                        (if (< i 50)
                          (recur (inc i) (+ a (sink #'f)))
                          a))]
              (pr-str [acc (#'g 40)]))
            "##,
        )],
    );
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let looped_js = prepare_application(&looped, opts).emit_js();
    assert!(
        !looped_js.contains("rt$symbol(\"app.main\", \"g\")"),
        "non-escaping (#'g 40) must still lower without constructing a Var or symbol:\n{looped_js}"
    );
    let (value, counts) = super::constant_pool::calls(&looped_js, &["symbol", "VarCell"]);
    assert_eq!(value, "[50 42]");
    // Exactly two constant-table `symbol` calls at load time (`app.main/f` and
    // `:arglists` parameter symbol `x`), zero per-iteration calls across 50
    // `constVar` (`VarCell`) evaluations.
    assert_eq!(
        counts, r#"{"symbol":2,"VarCell":50}"#,
        "looped escaping #'f must allocate its SymbolCell once at load time, not 50 times"
    );
}

#[test]
fn chunked_escaping_var_shares_pooled_symbol_across_chunks() {
    let files = [
        (
            "app/shared.cljs",
            r##"
            (ns app.shared)
            (defn f [x] (+ x 1))
            "##,
        ),
        (
            "app/lazy_part.cljs",
            r##"
            (ns app.lazy-part (:require [app.shared :as s]))
            (defn read-var [] #'s/f)
            (def lazy-sym 'app.shared/f)
            "##,
        ),
        (
            "app/main.cljs",
            r##"
            (ns app.main (:require [app.shared :as s] [light.lazy :as lazy]))
            (def chunk (lazy/loadable app.lazy-part/read-var))
            (def startup-var #'s/f)
            (.then (lazy/load chunk)
                   (fn [read-var]
                     (let [lazy-var (read-var)]
                       (js/console.log
                         (pr-str
                           [(identical? startup-var lazy-var)
                            (= (.-sym startup-var) (.-sym lazy-var))
                            (= (hash (.-sym startup-var)) (hash (.-sym lazy-var)))
                            (startup-var 41)
                            (lazy-var 41)])))))
            "##,
        ),
    ];
    let adv_chunks = run_chunked_all_levels(&files);
    let all_adv: String = adv_chunks
        .iter()
        .map(|(_, s)| s.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        all_adv.matches("rt$symbol(\"app.shared\", \"f\")").count(),
        1,
        "chunked Advanced output should construct app.shared/f once across chunks:\n{all_adv}"
    );

    // Cross-chunk symbol identity: startup `#'s/f` and lazy-chunk `#'s/f` share
    // one pooled `SymbolCell` at `Advanced` (and stay distinct at `None`/`Prepare`).
    let ident_files = [
        files[0],
        files[1],
        (
            "app/main.cljs",
            r##"
            (ns app.main (:require [app.shared :as s] [light.lazy :as lazy]))
            (def chunk (lazy/loadable app.lazy-part/read-var))
            (def startup-var #'s/f)
            (.then (lazy/load chunk)
                   (fn [read-var]
                     (let [lazy-var (read-var)]
                       (js/console.log
                         (pr-str
                           [(identical? startup-var lazy-var)
                            (identical? (.-sym startup-var) (.-sym lazy-var))])))))
            "##,
        ),
    ];
    let ident_program = analyze_files("app.main", &ident_files);
    for (level, expected_sym_ident) in [
        (OptimizationLevel::None, false),
        (OptimizationLevel::Prepare, false),
        (OptimizationLevel::Advanced, true),
    ] {
        let prepared = prepare_application(&ident_program, ApplicationOptions::new(level));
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
        assert!(
            record.contains(&format!("\"stdout\":\"[false {expected_sym_ident}]\\n\"")),
            "cross-chunk symbol identity mismatch at {level}: {record}"
        );
    }
}

#[test]
fn const_var_emitted_at_advanced_only_for_immutable_initialized_defs() {
    let source = r##"
        (defrecord Pair [a b])
        (defprotocol Greet (greet [this]))
        (extend-type Pair Greet (greet [this] (+ (.-a this) (.-b this))))
        (defn f [x] (+ x 1))
        (defn self-ref [n]
          (if (zero? n) #'self-ref (self-ref (dec n))))
        (def n 41)
        (def held {:f #'f :n #'n :inc #'inc :ctor #'->Pair :map #'map->Pair :proto #'greet})
        (let [p ((:ctor held) 10 20)
              p2 ((:map held) {:a 3 :b 4})
              sv (self-ref 2)]
          (pr-str
            [((:f held) @(:n held))
             ((:inc held) @(:n held))
             ((:proto held) p)
             ((:proto held) p2)
             (var? sv)
             (= sv #'self-ref)
             (#'f 99)]))
    "##;
    assert_eq!(run(source), "\"[42 42 30 7 true true 100]\"\n");

    let none_js = emit_readable(source, OptimizationLevel::None);
    let prep_js = emit_readable(source, OptimizationLevel::Prepare);
    let adv_js = emit_readable(source, OptimizationLevel::Advanced);
    assert!(
        !none_js.contains("constVar(") && none_js.contains("rt.definitionVar("),
        "None must not emit constVar calls"
    );
    assert!(
        !prep_js.contains("constVar(") && prep_js.contains("rt.definitionVar("),
        "Prepare must not emit constVar calls"
    );
    assert!(
        adv_js.contains("rt$constVar(") && !adv_js.contains("definitionVar"),
        "Advanced should emit constVar for all immutable initialized defs here:\n{adv_js}"
    );
    // 1228 lowering still fires for the non-escaping (#'f 99) call alongside escaping #'f.
    assert!(
        adv_js.matches("rt$constVar(").count() == 8,
        "Expected 8 constVar sites (6 in held + 2 for self-ref) and lowered (#'f 99):\n{adv_js}"
    );

    // Dev builds never emit constVar.
    let dev_prog = analyze_files(
        "app.main",
        &[(
            "app/main.cljs",
            "(ns app.main) (defn f [x] (+ x 1)) (def v #'f)",
        )],
    );
    let dev_out = emit_dev_build(&dev_prog, &[]);
    let main_unit = dev_out
        .iter()
        .find(|f| f.name == "app.main.js")
        .expect("app.main.js unit");
    assert!(
        !main_unit.text.contains("constVar") && main_unit.text.contains("definitionVar"),
        "Dev build must not emit constVar"
    );
}

#[test]
fn const_var_soundness_mutable_rebound_forward_unbound_and_dynamic_core() {
    // 1. set! on user def, property write on user def, set! on core fn.
    let s_set = r##"
        (def f (fn [x] (+ x 1)))
        (def vf #'f)
        (def before [(vf 5) (@vf 5)])
        (set! f (fn [x] (+ x 100)))
        (def after [(vf 5) (@vf 5)])
        (def tfn (fn [] :ok))
        (def vt #'tfn)
        (set! (.-cljs$lang$test tfn) (fn [] :tested))
        (def vinc #'inc)
        (def inc-before (vinc 5))
        (set! inc (fn [x] (+ x 50)))
        (def inc-after [(vinc 5) (@vinc 5)])
        (pr-str [before after (fn? (:test (meta #'tfn))) inc-before inc-after])
    "##;
    assert_eq!(run(s_set), "\"[[6 6] [105 105] true 6 [55 55]]\"\n");
    let s_set_adv = emit_readable(s_set, OptimizationLevel::Advanced);
    assert!(
        !s_set_adv.contains("constVar"),
        "set! on user def, def property, or core fn must not emit constVar:\n{s_set_adv}"
    );

    // 2. Mutable coreCells / dynamic core vars mutated via runtime helpers (no set!/binding).
    let s_core_cells = r##"
        (def v-pf #'*print-fn*)
        (def v-pr #'*print-readably*)
        (def v-in #'*in*)
        (def v-out #'*out*)
        (def v-rand #'rand)
        (def v-flush #'flush)
        (def pf-before @v-pf)
        (def logged (atom []))
        (set-print-fn! (fn [s] (swap! logged conj s)))
        (def pf-after (fn? @v-pf))
        ((deref v-pf) "hi")
        (def pr-seen (atom nil))
        (deftype Probe []
          IPrintWithWriter
          (-pr-writer [_ writer _]
            (reset! pr-seen @v-pr)
            (-write writer "P")))
        (def printed (print-str (Probe.)))
        (def in-seen (with-in-str "abc" (some? @v-in)))
        (pr-str [(nil? pf-before) pf-after @logged printed @pr-seen in-seen (nil? @v-out) (fn? @v-rand) (fn? @v-flush)])
    "##;
    assert_eq!(
        run(s_core_cells),
        "\"[true true [\\\"hi\\\"] \\\"P\\\" false true true true true]\"\n"
    );
    let s_core_cells_adv = emit_readable(s_core_cells, OptimizationLevel::Advanced);
    assert!(
        !s_core_cells_adv.contains("constVar"),
        "Dynamic/coreCells core vars must never emit constVar:\n{s_core_cells_adv}"
    );

    // 3. Redefinition (`def` again), `with-redefs`, `defonce`, `^:dynamic` + `binding`.
    let s_redef = r##"
        (defn r [x] (+ x 1))
        (def vr #'r)
        (def r1 (vr 5))
        (defn r [x] (+ x 10))
        (def r2 [(vr 5) (@vr 5)])

        (defn w [x] (+ x 2))
        (def vw #'w)
        (def w-res [(vw 5) (with-redefs [w (fn [x] (+ x 200))] [(vw 5) (@vw 5) (apply vw [5])]) (vw 5)])

        (def vdec #'dec)
        (def dec-res [(vdec 5) (with-redefs [dec (fn [x] (- x 10))] [(vdec 5) (@vdec 5)]) (vdec 5)])

        (defonce once-fn (fn [x] (* x 2)))
        (def vo #'once-fn)

        (def ^:dynamic *dyn* (fn [x] (+ x 3)))
        (def vd #'*dyn*)
        (def dyn-res [(vd 5) (binding [*dyn* (fn [x] (+ x 300))] [(vd 5) (@vd 5)]) (vd 5)])

        (def ^:dynamic *dyn-unbound-use* 7)
        (def vdu #'*dyn-unbound-use*)

        (pr-str [r1 r2 w-res dec-res (vo 6) dyn-res @vdu])
    "##;
    assert_eq!(
        run(s_redef),
        "\"[6 [15 15] [7 [205 205 205] 7] [4 [-5 -5] 4] 12 [8 [305 305] 8] 7]\"\n"
    );
    let s_redef_adv = emit_readable(s_redef, OptimizationLevel::Advanced);
    assert!(
        !s_redef_adv.contains("constVar"),
        "Redefined, with-redefs, defonce, and ^:dynamic vars must not emit constVar:\n{s_redef_adv}"
    );

    // 4. `declare` then `def`: Var captured BEFORE `def` runs (direct + via helper) vs AFTER.
    let s_forward = r##"
        (declare fwd)
        (def v-before #'fwd)
        (defn get-v [] #'fwd)
        (def v-helper (get-v))
        (def before-undef [(undefined? @v-before) (undefined? @v-helper)])
        (defn fwd [x] (+ x 40))
        (def v-after #'fwd)
        (pr-str [before-undef (v-before 2) (@v-before 2) (v-helper 2) (v-after 2) (= v-before v-after)])
    "##;
    assert_eq!(run(s_forward), "\"[[true true] 42 42 42 42 true]\"\n");
    let s_forward_adv = emit_readable(s_forward, OptimizationLevel::Advanced);
    assert!(
        s_forward_adv.contains("definitionVar") && s_forward_adv.contains("rt$constVar("),
        "Pre-def captures must use definitionVar while post-def capture may use constVar:\n{s_forward_adv}"
    );

    // 5. Non-top-level `def`, `def` whose initializer calls out before assignment, and unbound Vars.
    let s_late = r##"
        (declare local-def)
        (def v-local #'local-def)
        (defn init-local! [] (def local-def (fn [x] (* x 3))))
        (def local-before (undefined? @v-local))
        (init-local!)
        (def local-after (v-local 7))

        (def leaked (atom nil))
        (defn capture! [f] (reset! leaked f) nil)
        (def escaping-init
          (let [getter (fn [] #'escaping-init)
                _ (capture! (getter))]
            (fn [x] (+ x 9))))
        (def leaked-res (@leaked 1))

        (declare unbound-decl)
        (def unbound-bare)
        (def vu1 #'unbound-decl)
        (def vu2 #'unbound-bare)

        (pr-str [local-before local-after leaked-res (var? vu1) (undefined? @vu1) (var? vu2) (undefined? @vu2)])
    "##;
    assert_eq!(run(s_late), "\"[true 21 10 true true true true]\"\n");
    let s_late_adv = emit_readable(s_late, OptimizationLevel::Advanced);
    assert!(
        !s_late_adv.contains("constVar"),
        "Non-top-level def, calling initializer self-capture, and unbound vars must not emit constVar:\n{s_late_adv}"
    );

    // 6. Nullish and falsy immutable roots (`nil`, `false`, `0`, `""`, `js/undefined`).
    let s_falsy = r##"
        (def r-nil nil)
        (def r-false false)
        (def r-zero 0)
        (def r-empty "")
        (def r-undef js/undefined)
        (def vs [#'r-nil #'r-false #'r-zero #'r-empty #'r-undef])
        (pr-str [(nil? @(nth vs 0))
                 (false? @(nth vs 1))
                 (= 0 @(nth vs 2))
                 (= "" @(nth vs 3))
                 (undefined? @(nth vs 4))])
    "##;
    assert_eq!(run(s_falsy), "\"[true true true true true]\"\n");
    let s_falsy_adv = emit_readable(s_falsy, OptimizationLevel::Advanced);
    assert!(
        s_falsy_adv.contains("rt$constVar("),
        "Immutable falsy/nil defs should still work via constVar:\n{s_falsy_adv}"
    );
}

#[test]
fn const_var_strict_this_null_custom_getters_21_args_lazy_apply_and_meta() {
    let source = r##"
        (def strict-fn (js* "(function () { 'use strict'; return [this === null, arguments.length, arguments[0], arguments[arguments.length - 1]]; })"))
        (def v-strict #'strict-fn)

        (def custom-getter-calls (atom []))
        (def custom-fn-var
          (cljs.core/Var.
            ((js* "(function (log, f) { return function () { 'use strict'; log(this === null); return f; }; })")
              (fn [ok] (swap! custom-getter-calls conj ok))
              strict-fn)
            'cljs.user/strict-fn
            {:from :ctor}))

        (defn ^{:doc "sum variadic" :test (fn [] (+ 1 1))} sum-var
          ([a] a)
          ([a b & more] (+ a b (reduce + 0 more))))
        (def v-sum #'sum-var)

        (def realized (atom 0))
        (defn make-lazy [n]
          (letfn [(step [i]
                    (lazy-seq
                      (when (< i n)
                        (swap! realized inc)
                        (cons i (step (inc i))))))]
            (step 0)))
        (defn take-first-two [a b & more]
          [a b (first more)])
        (def v-take #'take-first-two)
        (def lz-res (apply v-take 10 20 (make-lazy 20)))
        (def lz-count @realized)

        (def fixed-21
          (fn [a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 a21]
            (+ a1 a10 a21)))
        (def v-fixed-21 #'fixed-21)

        (def vm (with-meta v-sum {:tag :custom}))
        (def vm2 (vary-meta vm assoc :extra 2))

        (pr-str
          [(js->clj (v-strict 1 2))
           (js->clj (@v-strict 3 4))
           (js->clj (apply v-strict [5 6]))
           (js->clj (-invoke v-strict 7 8))
           (js->clj (custom-fn-var 9 10))
           (fn? @custom-fn-var)
           (js->clj (apply custom-fn-var [11 12]))
           (every? true? @custom-getter-calls)
           (>= (count @custom-getter-calls) 3)
           (v-sum 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
           (v-sum 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25)
           (-invoke v-sum 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
           (v-fixed-21 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
           (apply v-fixed-21 (range 1 22))
           lz-res
           (< lz-count 5)
           (:doc (meta v-sum))
           (:ns (meta v-sum))
           (:name (meta v-sum))
           (cljs.core/test v-sum)
           (meta vm)
           (meta vm2)
           (vm 3 4 5)
           (pr-str v-sum)
           (str v-sum)
           (= v-strict custom-fn-var)
           (= (hash v-strict) (hash custom-fn-var))
           (identical? v-strict custom-fn-var)
           (= v-sum vm)
           (fn? (.-val v-sum))
           (= ((.-val v-sum)) sum-var)])
    "##;
    assert_eq!(
        run(source),
        "\"[[true 2 1 2] [true 2 3 4] [true 2 5 6] [true 2 7 8] [true 2 9 10] true [true 2 11 12] true true 231 325 231 32 32 [10 20 0] true \\\"sum variadic\\\" cljs.user sum-var :ok {:tag :custom} {:tag :custom, :extra 2} 12 \\\"#'cljs.user/sum-var\\\" \\\"#'cljs.user/sum-var\\\" true true false true true true]\"\n"
    );
    let adv_js = emit_readable(source, OptimizationLevel::Advanced);
    assert!(
        adv_js.contains("rt$constVar("),
        "Immutable held Vars in strict/21+/lazy/meta test should use constVar:\n{adv_js}"
    );
}

#[test]
fn const_var_late_extend_type_and_specify_after_warm_sites() {
    // 1. extend-type Var IDeref applied AFTER Vars exist and deref call site is warm.
    let s_ext_deref = r##"
        (defn f [x] (+ x 1))
        (def v #'f)
        (defn read-v [x] @x)
        (def warm (loop [i 0 acc 0]
                    (if (< i 500)
                      (recur (inc i) (+ acc ((read-v v) 1)))
                      acc)))
        (extend-type cljs.core/Var
          IDeref
          (-deref [_] :extended-deref))
        (pr-str [warm (read-v v) @v (deref v) (v 5)])
    "##;
    assert_eq!(
        run(s_ext_deref),
        "\"[1000 :extended-deref :extended-deref :extended-deref 6]\"\n"
    );
    let s_ext_deref_adv = emit_readable(s_ext_deref, OptimizationLevel::Advanced);
    assert!(
        s_ext_deref_adv.contains("rt$constVar(") && !s_ext_deref_adv.contains("definitionVar"),
        "Late extend-type Var IDeref should still construct immutable #'f via constVar:\n{s_ext_deref_adv}"
    );

    // 2. extend-type Var IFn applied AFTER Vars exist and call/apply sites are warm.
    let s_ext_ifn = r##"
        (defn f [x] (+ x 1))
        (def v #'f)
        (defn call-v [vf x] (vf x))
        (defn apply-v [vf x] (apply vf [x]))
        (def warm (loop [i 0 acc 0]
                    (if (< i 500)
                      (recur (inc i) (+ acc (call-v v 1) (apply-v v 1)))
                      acc)))
        (extend-type cljs.core/Var
          IFn
          (-invoke ([_ x] (+ x 100))))
        (pr-str [warm (call-v v 5) (apply-v v 5) (v 5) (@v 5)])
    "##;
    assert_eq!(run(s_ext_ifn), "\"[2000 105 105 105 6]\"\n");
    let s_ext_ifn_adv = emit_readable(s_ext_ifn, OptimizationLevel::Advanced);
    assert!(
        s_ext_ifn_adv.contains("rt$constVar(") && !s_ext_ifn_adv.contains("definitionVar"),
        "Late extend-type Var IFn should still construct immutable #'f via constVar:\n{s_ext_ifn_adv}"
    );

    // 3. specify! IDeref and IFn on a constVar AFTER warm sites, plus with-meta preservation.
    let s_specify = r##"
        (defn f [x] (+ x 1))
        (def v1 #'f)
        (def v2 #'f)
        (defn call-v [vf x] (vf x))
        (defn deref-v [vf] @vf)
        (def warm (loop [i 0 acc 0]
                    (if (< i 500)
                      (recur (inc i) (+ acc (call-v v1 1) ((deref-v v2) 1)))
                      acc)))
        (specify! v1
          IFn
          (-invoke ([_ x] (+ x 200))))
        (specify! v2
          IDeref
          (-deref [_] :specified-deref))
        (def v1-copy (with-meta v1 {:k 1}))
        (pr-str [warm (call-v v1 5) (apply v1 [5]) (v1-copy 5) (apply v1-copy [5]) (meta v1-copy) (deref-v v2) (call-v v2 5)])
    "##;
    assert_eq!(
        run(s_specify),
        "\"[2000 205 205 205 205 {:k 1} :specified-deref 6]\"\n"
    );
    let s_specify_adv = emit_readable(s_specify, OptimizationLevel::Advanced);
    assert!(
        s_specify_adv.contains("rt$constVar("),
        "Escaping #'f with specify! should still construct constVar and honour specify!:\n{s_specify_adv}"
    );
}

#[test]
fn const_var_across_code_split_chunks() {
    // 1. Immutable Var defined in startup/shared chunk, used via constVar in lazy chunk.
    let imm_files = [
        (
            "app/shared.cljs",
            r##"
            (ns app.shared)
            (defn f [x] (+ x 1))
            (def n 41)
            "##,
        ),
        (
            "app/lazy_part.cljs",
            r##"
            (ns app.lazy-part (:require [app.shared :as s]))
            (defn use-vars []
              (let [vf #'s/f
                    vn #'s/n]
                [(vf @vn) (@vf @vn) (apply vf [@vn]) (pr-str vf) (= vf #'s/f)]))
            "##,
        ),
        (
            "app/main.cljs",
            r##"
            (ns app.main (:require [app.shared :as s] [light.lazy :as lazy]))
            (def chunk (lazy/loadable app.lazy-part/use-vars))
            (def startup-vf #'s/f)
            (.then (lazy/load chunk)
                   (fn [use-vars]
                     (js/console.log (pr-str [(startup-vf 9) (use-vars)]))))
            "##,
        ),
    ];
    let adv_imm = run_chunked_all_levels(&imm_files);
    let adv_imm_all: String = adv_imm
        .iter()
        .map(|(_, s)| s.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        adv_imm_all.contains("rt$constVar(") && !adv_imm_all.contains("definitionVar"),
        "Immutable cross-chunk Vars should use constVar:\n{adv_imm_all}"
    );

    // 2. Mutable Var (`set!` + `with-redefs`) across chunks must NOT use constVar.
    let mut_files = [
        (
            "app/shared.cljs",
            r##"
            (ns app.shared)
            (def f (fn [x] (+ x 1)))
            (defn swap-f! [] (set! f (fn [x] (+ x 100))))
            "##,
        ),
        (
            "app/lazy_part.cljs",
            r##"
            (ns app.lazy-part (:require [app.shared :as s]))
            (def lazy-vf #'s/f)
            (defn run-lazy []
              (let [a (lazy-vf 5)
                    b (with-redefs [s/f (fn [x] (+ x 500))] [(lazy-vf 5) (@lazy-vf 5)])]
                (s/swap-f!)
                [a b (lazy-vf 5) (@lazy-vf 5)]))
            "##,
        ),
        (
            "app/main.cljs",
            r##"
            (ns app.main (:require [app.shared :as s] [light.lazy :as lazy]))
            (def chunk (lazy/loadable app.lazy-part/run-lazy))
            (def startup-vf #'s/f)
            (.then (lazy/load chunk)
                   (fn [run-lazy]
                     (let [before (startup-vf 5)
                           res (run-lazy)
                           after [(startup-vf 5) (@startup-vf 5)]]
                       (js/console.log (pr-str [before res after])))))
            "##,
        ),
    ];
    let adv_mut = run_chunked_all_levels(&mut_files);
    let adv_mut_all: String = adv_mut
        .iter()
        .map(|(_, s)| s.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !adv_mut_all.contains("constVar") && adv_mut_all.contains("definitionVar"),
        "Mutable cross-chunk Vars must use definitionVar, not constVar:\n{adv_mut_all}"
    );
}
