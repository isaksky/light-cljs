//! Arity error checks for multi-arity variadic functions across `none`,
//! `prepare`, and `advanced` (light-cljs-1231).

use light_cljs::analyzer::{AnalysisOptions, analyze_with_warnings};
use light_cljs::{ApplicationOptions, OptimizationLevel, analyze, parse, prepare_application};

fn run(source: &str) -> String {
    super::optimization::json_at_every_level(source)
}

#[test]
fn multi_arity_variadic_throws_below_prefix_across_call_paths() {
    assert_eq!(
        run(r##"
        (defn safe [thunk]
          (try
            (thunk)
            (catch :default e
              [:err (instance? js/Error e) (.-message e)])))
        (defn lazy-vec [xs] (map identity xs))
        (defn fixed-only ([a] a) ([a b] [a b]))

        (def f
          (fn
            ([a b] [:two a b])
            ([a b c & xs] [:var a b c (vec xs)])))

        (defn df
          ([a b] [:two a b])
          ([a b c & xs] [:var a b c (vec xs)]))

        (def f-self
          (fn self
            ([a b] (if (= a :bad) (self 1) [:two a b]))
            ([a b c & xs] [:var a b c (vec xs)])))

        (def f-meta (with-meta f {:tag :meta}))

        (defn probe [g]
          (let [v25 (vec (range 1 26))]
            [(safe #(g))
             (safe #(g 1))
             (g 1 2)
             (g 1 2 3)
             (g 1 2 3 4)
             (g 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
             (g 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22)
             (g 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25)
             ;; partial
             (safe #((partial g)))
             (safe #((partial g) 1))
             (safe #((partial g 1)))
             ((partial g 1) 2)
             ((partial g 1) 2 3)
             ((partial g 1) 2 3 4)
             ((partial g 1 2))
             ((partial g 1 2) 3 4)
             (apply (partial g 1 2) (vec (range 3 26)))
             ;; map / mapv
             (safe #(doall (map g [1])))
             (safe #(mapv g [1]))
             (mapv g [1 10] [2 20])
             (mapv g [1] [2] [3])
             (mapv g [1] [2] [3] [4])
             ;; apply with vector tail
             (safe #(apply g []))
             (safe #(apply g [1]))
             (safe #(apply g 1 []))
             (apply g [1 2])
             (apply g 1 [2])
             (apply g [1 2 3])
             (apply g [1 2 3 4])
             (apply g 1 [2 3 4])
             (apply g (vec (range 1 22)))
             (apply g v25)
             ;; apply with lazy tail
             (safe #(apply g (lazy-vec [])))
             (safe #(apply g (lazy-vec [1])))
             (safe #(apply g 1 (lazy-vec [])))
             (apply g (lazy-vec [1 2]))
             (apply g 1 (lazy-vec [2]))
             (apply g (lazy-vec [1 2 3]))
             (apply g (lazy-vec [1 2 3 4]))
             (apply g (lazy-vec v25))
             ;; comp
             (safe #((comp g) 1))
             (safe #((comp g identity) 1))
             (safe #((comp identity g)))
             (safe #((comp identity g) 1))
             ((comp identity g) 1 2)
             ((comp identity g) 1 2 3 4)
             (safe #((comp identity identity g) 1))
             ((comp identity identity g) 1 2)
             (safe #((comp identity identity identity g) 1))
             ((comp identity identity identity g) 1 2 3 4)
             (apply (comp identity g) v25)]))

        (let [err0 (safe #(fixed-only))
              err1 (safe #(fixed-only 1 2 3))
              v21 (vec (range 4 22))
              v22 (vec (range 4 23))
              v25 (vec (range 4 26))
              expected [[:err true "Invalid arity: 0"]
                        [:err true "Invalid arity: 1"]
                        [:two 1 2]
                        [:var 1 2 3 []]
                        [:var 1 2 3 [4]]
                        [:var 1 2 3 v21]
                        [:var 1 2 3 v22]
                        [:var 1 2 3 v25]
                        [:err true "Invalid arity: 0"]
                        [:err true "Invalid arity: 1"]
                        [:err true "Invalid arity: 1"]
                        [:two 1 2]
                        [:var 1 2 3 []]
                        [:var 1 2 3 [4]]
                        [:two 1 2]
                        [:var 1 2 3 [4]]
                        [:var 1 2 3 v25]
                        [:err true "Invalid arity: 1"]
                        [:err true "Invalid arity: 1"]
                        [[:two 1 2] [:two 10 20]]
                        [[:var 1 2 3 []]]
                        [[:var 1 2 3 [4]]]
                        [:err true "Invalid arity: 0"]
                        [:err true "Invalid arity: 1"]
                        [:err true "Invalid arity: 1"]
                        [:two 1 2]
                        [:two 1 2]
                        [:var 1 2 3 []]
                        [:var 1 2 3 [4]]
                        [:var 1 2 3 [4]]
                        [:var 1 2 3 v21]
                        [:var 1 2 3 v25]
                        [:err true "Invalid arity: 0"]
                        [:err true "Invalid arity: 1"]
                        [:err true "Invalid arity: 1"]
                        [:two 1 2]
                        [:two 1 2]
                        [:var 1 2 3 []]
                        [:var 1 2 3 [4]]
                        [:var 1 2 3 v25]
                        [:err true "Invalid arity: 1"]
                        [:err true "Invalid arity: 1"]
                        [:err true "Invalid arity: 0"]
                        [:err true "Invalid arity: 1"]
                        [:two 1 2]
                        [:var 1 2 3 [4]]
                        [:err true "Invalid arity: 1"]
                        [:two 1 2]
                        [:err true "Invalid arity: 1"]
                        [:var 1 2 3 [4]]
                        [:var 1 2 3 v25]]
              local-fn (fn ([a b] [:two a b]) ([a b c & xs] [:var a b c (vec xs)]))
              letfn-res (letfn [(lf
                                  ([a b] [:two a b])
                                  ([a b c & xs] [:var a b c (vec xs)]))]
                          [(safe #(lf 1))
                           (lf 1 2)
                           (lf 1 2 3 4)
                           (safe #(apply lf [1]))])
              direct-checks [(safe #(df))
                             (safe #(df 1))
                             (df 1 2)
                             (df 1 2 3 4)
                             (safe #(#'df 1))
                             (#'df 1 2)
                             (#'df 1 2 3 4)
                             (safe #(apply #'df [1]))
                             (safe #(apply #'df (lazy-vec [1])))
                             (apply #'df [1 2 3 4])
                             (safe #(f-self :bad))
                             (f-self 1 2)]]
          (pr-str
            [(= err0 [:err true "Invalid arity: 0"])
             (= err1 [:err true "Invalid arity: 3"])
             (= expected (probe f))
             (= expected (probe df))
             (= expected (probe #'f))
             (= expected (probe #'df))
             (= expected (probe f-meta))
             (= expected (probe local-fn))
             (= {:tag :meta} (meta f-meta))
             (= [[:err true "Invalid arity: 1"]
                 [:two 1 2]
                 [:var 1 2 3 [4]]
                 [:err true "Invalid arity: 1"]]
                letfn-res)
             (= [[:err true "Invalid arity: 0"]
                 [:err true "Invalid arity: 1"]
                 [:two 1 2]
                 [:var 1 2 3 [4]]
                 [:err true "Invalid arity: 1"]
                 [:two 1 2]
                 [:var 1 2 3 [4]]
                 [:err true "Invalid arity: 1"]
                 [:err true "Invalid arity: 1"]
                 [:var 1 2 3 [4]]
                 [:err true "Invalid arity: 1"]
                 [:two 1 2]]
                direct-checks)]))"##),
        "\"[true true true true true true true true true true true]\"\n"
    );
}

#[test]
fn multi_arity_variadic_gaps_large_prefix_and_boundaries() {
    assert_eq!(
        run(r##"
        (defn safe [thunk]
          (try (thunk) (catch :default e [:err (.-message e)])))
        (defn lazy-vec [xs] (map identity xs))

        ;; Several fixed arities with gaps (0, 2, 4 uncovered below prefix 5)
        (defn gapped
          ([a] [:one a])
          ([a b c] [:three a b c])
          ([a b c d e & xs] [:var a b c d e (vec xs)]))

        ;; Fixed arity equal to variadic prefix (0, 1 uncovered below prefix 2)
        (defn eq-prefix
          ([a b] [:two a b])
          ([a b & xs] [:var a b (vec xs)]))

        ;; No gaps below variadic prefix (0, 1 covered; prefix 2) and prefix 0
        (defn no-gap
          ([] :zero)
          ([a] [:one a])
          ([a b & xs] [:var a b (vec xs)]))
        (defn zero-prefix
          ([] :zero)
          ([& xs] [:var (vec xs)]))

        ;; Large variadic prefix (22 fixed params) with fixed arity 1
        (defn big-prefix
          ([a] [:one a])
          ([a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 a21 & xs]
           [:var22 a0 a21 (count xs) (last xs)]))

        ;; Single-arity variadic boundary: underfilled calls bind nil, no throw
        (defn single-var [a b c & xs] [a b c xs])

        (defn probe-gapped [g]
          [(safe #(g))
           (g 1)
           (safe #(g 1 2))
           (g 1 2 3)
           (safe #(g 1 2 3 4))
           (g 1 2 3 4 5)
           (g 1 2 3 4 5 6)
           (safe #((partial g) 1 2))
           (safe #((partial g 1) 2))
           (safe #((partial g 1 2 3) 4))
           ((partial g 1 2 3) 4 5 6)
           (safe #(mapv g [1] [2]))
           (safe #(mapv g [1] [2] [3] [4]))
           (mapv g [1] [2] [3])
           (safe #(apply g []))
           (safe #(apply g [1 2]))
           (safe #(apply g [1 2 3 4]))
           (safe #(apply g (lazy-vec [1 2])))
           (safe #(apply g (lazy-vec [1 2 3 4])))
           (apply g [1 2 3 4 5 6])
           (apply g (lazy-vec [1 2 3 4 5 6]))
           (safe #((comp identity g) 1 2))
           (safe #((comp identity g) 1 2 3 4))
           ((comp identity g) 1 2 3 4 5 6)])

        (defn probe-big [g]
          [(safe #(g))
           (g 1)
           (safe #(g 1 2))
           (safe #(g 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20))
           (safe #(g 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
           (g 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22)
           (g 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23)
           (g 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25)])

        (let [exp-gapped [[:err "Invalid arity: 0"]
                          [:one 1]
                          [:err "Invalid arity: 2"]
                          [:three 1 2 3]
                          [:err "Invalid arity: 4"]
                          [:var 1 2 3 4 5 []]
                          [:var 1 2 3 4 5 [6]]
                          [:err "Invalid arity: 2"]
                          [:err "Invalid arity: 2"]
                          [:err "Invalid arity: 4"]
                          [:var 1 2 3 4 5 [6]]
                          [:err "Invalid arity: 2"]
                          [:err "Invalid arity: 4"]
                          [[:three 1 2 3]]
                          [:err "Invalid arity: 0"]
                          [:err "Invalid arity: 2"]
                          [:err "Invalid arity: 4"]
                          [:err "Invalid arity: 2"]
                          [:err "Invalid arity: 4"]
                          [:var 1 2 3 4 5 [6]]
                          [:var 1 2 3 4 5 [6]]
                          [:err "Invalid arity: 2"]
                          [:err "Invalid arity: 4"]
                          [:var 1 2 3 4 5 [6]]]
              exp-big [[:err "Invalid arity: 0"]
                       [:one 1]
                       [:err "Invalid arity: 2"]
                       [:err "Invalid arity: 20"]
                       [:err "Invalid arity: 21"]
                       [:var22 1 22 0 nil]
                       [:var22 1 22 1 23]
                       [:var22 1 22 3 25]]
              gapped-meta (with-meta gapped {:m 1})
              big-meta (with-meta big-prefix {:m 2})
              eq-res [(safe #(eq-prefix))
                      (safe #(eq-prefix 1))
                      (eq-prefix 1 2)
                      (eq-prefix 1 2 3)
                      (safe #(apply eq-prefix [1]))
                      (apply eq-prefix [1 2])
                      (apply eq-prefix [1 2 3])]
              nogap-res [(no-gap) (no-gap 1) (no-gap 1 2) (no-gap 1 2 3)
                         (apply no-gap []) (apply no-gap [1]) (apply no-gap [1 2 3])
                         (zero-prefix) (zero-prefix 1) (zero-prefix 1 2)]
              sv-res [(single-var)
                      (single-var 1)
                      (single-var 1 2)
                      (single-var 1 2 3)
                      (single-var 1 2 3 4)
                      ((partial single-var) 1)
                      (mapv single-var [1])
                      (apply single-var [1])
                      (apply single-var (lazy-vec [1]))
                      (#'single-var 1)
                      ((with-meta single-var {:m 3}) 1)
                      ((comp identity single-var) 1)]]
          (pr-str
            [(= exp-gapped (probe-gapped gapped) (probe-gapped #'gapped) (probe-gapped gapped-meta))
             (= exp-big (probe-big big-prefix) (probe-big #'big-prefix) (probe-big big-meta))
             (= [[:err "Invalid arity: 0"]
                 [:err "Invalid arity: 1"]
                 [:two 1 2]
                 [:var 1 2 [3]]
                 [:err "Invalid arity: 1"]
                 [:two 1 2]
                 [:var 1 2 [3]]]
                eq-res)
             (= [:zero [:one 1] [:var 1 2 []] [:var 1 2 [3]]
                 :zero [:one 1] [:var 1 2 [3]]
                 :zero [:var [1]] [:var [1 2]]]
                nogap-res)
             (= [[nil nil nil nil]
                 [1 nil nil nil]
                 [1 2 nil nil]
                 [1 2 3 nil]
                 [1 2 3 '(4)]
                 [1 nil nil nil]
                 [[1 nil nil nil]]
                 [1 nil nil nil]
                 [1 nil nil nil]
                 [1 nil nil nil]
                 [1 nil nil nil]
                 [1 nil nil nil]]
                sv-res)]))"##),
        "\"[true true true true true]\"\n"
    );
}

#[test]
fn async_multi_arity_variadic_rejects_under_prefix() {
    let source = r#"
        (defn ^:async af
          ([a b] (+ a b))
          ([a b c & xs] (+ a b c (count xs))))
        (defn ^:async run []
          (let [e0 (try (await (af)) (catch :default e (.-message e)))
                e1 (try (await (af 1)) (catch :default e (.-message e)))
                ok2 (await (af 1 2))
                ok3 (await (af 1 2 3))
                ok4 (await (af 1 2 3 4 5))]
            (pr-str [e0 e1 ok2 ok3 ok4])))
        (run)
    "#;
    let program = analyze(source, &parse(source).unwrap()).unwrap();
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        let output = super::optimization::execute(&format!(
            "Promise.resolve({js}).then(v => console.log(v));"
        ));
        assert_eq!(
            output, "[\"Invalid arity: 0\" \"Invalid arity: 1\" 3 6 8]\n",
            "at {level:?}"
        );
    }
}

#[test]
fn gapless_and_single_arity_variadic_omit_redundant_prefix_check() {
    let source = r#"
        (def nogap (fn ([] :z) ([a] a) ([a b & xs] [a b xs])))
        (def zerop (fn ([] :z) ([& xs] xs)))
        (def single (fn [a b c & xs] [a b c xs]))
        (def gapped-small (fn ([a b] [a b]) ([a b c & xs] [a b c xs])))
        (def gapped-wide (fn ([a] a) ([a b c d e f g & xs] [a g xs])))
        [nogap zerop single gapped-small gapped-wide]
    "#;
    let program = analyze(source, &parse(source).unwrap()).unwrap();
    let js =
        prepare_application(&program, ApplicationOptions::new(OptimizationLevel::None)).emit_js();
    // Only `gapped-small` and `gapped-wide` emit arity throws (both via switch
    // `case` labels, with no `default: if (arguments.length < ...)` guard);
    // `nogap`, `zerop`, and `single` omit it completely.
    assert_eq!(
        js.matches("throw new Error(\"Invalid arity: \" + arguments.length);")
            .count(),
        2,
        "{js}"
    );
    assert!(
        !js.contains("default: if (arguments.length <"),
        "expected switch cases, not default guard: {js}"
    );
    for arity in [0, 2, 3, 4, 5, 6] {
        assert!(
            js.contains(&format!("case {arity}:\n")),
            "missing case {arity} for wide-gap function"
        );
    }
}

#[test]
fn wide_gap_zero_gap_and_underfilled_undefined_boundary() {
    assert_eq!(
        run(r##"
        (defn safe [thunk]
          (try (thunk) (catch :default e [:err (.-message e)])))
        (defn lazy-vec [xs] (map identity xs))

        ;; Wide gap (> 4 uncovered counts: 0, 2, 3, 4, 5, 6)
        (defn wide-gap
          ([a] [:one a])
          ([a b c d e f g & xs] [:var7 a g (vec xs)]))

        ;; Gap at 0 only: ([a] ...) ([a & xs] ...)
        (defn gap-at-zero
          ([a] [:one a])
          ([a & xs] [:var a (vec xs)]))

        ;; Single-arity variadic fn and variadic-only IFn boundary:
        ;; missing fixed params receive js/undefined, absent rest receives nil
        (defn inspect-val [v]
          [(nil? v) (undefined? v) (identical? v nil) (identical? v js/undefined)])
        (defn sv [a b c & xs]
          [a (inspect-val b) (inspect-val c) (inspect-val xs)])
        (def r-ifn
          (reify IFn
            (-invoke [_ a b c & xs]
              [a (inspect-val b) (inspect-val c) (inspect-val xs)])))
        (deftype DVar []
          IFn
          (-invoke [_ a b c & xs]
            [a (inspect-val b) (inspect-val c) (inspect-val xs)]))
        (deftype EVar [])
        (extend-type EVar
          IFn
          (-invoke
            ([_ a b c & xs]
             [a (inspect-val b) (inspect-val c) (inspect-val xs)])))
        (deftype SVar [])
        (def s-ifn
          (specify! (SVar.)
            IFn
            (-invoke
              ([_ a b c & xs]
               [a (inspect-val b) (inspect-val c) (inspect-val xs)]))))

        (defn probe-wide [g]
          [(safe #(g))
           (g 1)
           (safe #(g 1 2))
           (safe #(g 1 2 3))
           (safe #(g 1 2 3 4))
           (safe #(g 1 2 3 4 5))
           (safe #(g 1 2 3 4 5 6))
           (g 1 2 3 4 5 6 7)
           (g 1 2 3 4 5 6 7 8 9)
           (safe #((partial g) 1 2 3 4 5))
           (safe #((partial g 1 2) 3 4 5 6))
           ((partial g 1 2) 3 4 5 6 7 8)
           (safe #(mapv g [1] [2] [3]))
           (safe #(apply g []))
           (safe #(apply g [1 2 3 4 5 6]))
           (safe #(apply g (lazy-vec [1 2 3 4 5 6])))
           (apply g [1 2 3 4 5 6 7 8])
           (apply g (lazy-vec [1 2 3 4 5 6 7 8]))
           (safe #((comp identity g) 1 2 3 4 5 6))
           ((comp identity g) 1 2 3 4 5 6 7 8)])

        (defn probe-zero [g]
          [(safe #(g))
           (g 1)
           (g 1 2)
           (g 1 2 3)
           (safe #((partial g)))
           ((partial g) 1)
           ((partial g 1) 2 3)
           (safe #(apply g []))
           (safe #(apply g (lazy-vec [])))
           (apply g [1])
           (apply g [1 2 3])
           (apply g (lazy-vec [1 2 3]))
           (safe #((comp identity g)))
           ((comp identity g) 1)
           ((comp identity g) 1 2 3)])

        (let [exp-wide [[:err "Invalid arity: 0"]
                        [:one 1]
                        [:err "Invalid arity: 2"]
                        [:err "Invalid arity: 3"]
                        [:err "Invalid arity: 4"]
                        [:err "Invalid arity: 5"]
                        [:err "Invalid arity: 6"]
                        [:var7 1 7 []]
                        [:var7 1 7 [8 9]]
                        [:err "Invalid arity: 5"]
                        [:err "Invalid arity: 6"]
                        [:var7 1 7 [8]]
                        [:err "Invalid arity: 3"]
                        [:err "Invalid arity: 0"]
                        [:err "Invalid arity: 6"]
                        [:err "Invalid arity: 6"]
                        [:var7 1 7 [8]]
                        [:var7 1 7 [8]]
                        [:err "Invalid arity: 6"]
                        [:var7 1 7 [8]]]
              exp-zero [[:err "Invalid arity: 0"]
                        [:one 1]
                        [:var 1 [2]]
                        [:var 1 [2 3]]
                        [:err "Invalid arity: 0"]
                        [:one 1]
                        [:var 1 [2 3]]
                        [:err "Invalid arity: 0"]
                        [:err "Invalid arity: 0"]
                        [:one 1]
                        [:var 1 [2 3]]
                        [:var 1 [2 3]]
                        [:err "Invalid arity: 0"]
                        [:one 1]
                        [:var 1 [2 3]]]
              exp-undef [1 [true true false true] [true true false true] [true false true false]]]
          (pr-str
            [(= exp-wide (probe-wide wide-gap) (probe-wide #'wide-gap) (probe-wide (with-meta wide-gap {:m 1})))
             (= exp-zero (probe-zero gap-at-zero) (probe-zero #'gap-at-zero) (probe-zero (with-meta gap-at-zero {:m 2})))
             (= exp-undef (sv 1) (r-ifn 1) ((DVar.) 1) ((EVar.) 1) (s-ifn 1))]))"##),
        "\"[true true true]\"\n"
    );
}

#[test]
fn known_defn_under_prefix_keeps_compile_time_behavior_and_dispatcher_call() {
    // Non-deferred `defn` (inside `let`): warning mode emits the existing `fn-arity` warning.
    let in_let = r#"
        (let []
          (defn f
            ([a b] [:two a b])
            ([a b c & xs] [:var a b c (vec xs)]))
          (try (f 1) (catch :default e (.-message e))))
    "#;
    let mut warnings = Vec::new();
    let program_let = analyze_with_warnings(
        in_let,
        &parse(in_let).unwrap(),
        AnalysisOptions {
            warning_mode: true,
            ..AnalysisOptions::default()
        },
        &mut warnings,
    )
    .unwrap();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].kind, "fn-arity");
    assert_eq!(
        warnings[0].message,
        "Wrong number of args (1) passed to cljs.user/f"
    );
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program_let, ApplicationOptions::new(level)).emit_js();
        let output = super::optimization::execute(&format!("console.log(JSON.stringify({js}));"));
        assert_eq!(output, "\"Invalid arity: 1\"\n", "in_let at {level:?}");
    }

    // Top-level `defn`: strict default compiles without error and routes `(f 1)` through
    // the dispatcher at every level (never lowering it to a direct entry call).
    let top_level = r#"
        (defn f
          ([a b] [:two a b])
          ([a b c & xs] [:var a b c (vec xs)]))
        (pr-str [(f 1 2) (f 1 2 3 4) (try (f 1) (catch :default e (.-message e)))])
    "#;
    let program_top = analyze(top_level, &parse(top_level).unwrap()).unwrap();
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program_top, ApplicationOptions::new(level)).emit_js();
        let output = super::optimization::execute(&format!("console.log({js});"));
        assert_eq!(
            output, "[[:two 1 2] [:var 1 2 3 [4]] \"Invalid arity: 1\"]\n",
            "top_level at {level:?}"
        );
    }
}

#[test]
fn multi_arity_variadic_macro_matches_fixed_macro_arity_error() {
    let fixed_source = r#"
        (defmacro mf
          ([a b] `[~a ~b])
          ([a b c] `[~a ~b ~c]))
        (mf 1)
    "#;
    let variadic_source = r#"
        (defmacro mv
          ([a b] `[~a ~b])
          ([a b c & xs] `[~a ~b ~c ~@xs]))
        (mv 1)
    "#;
    let fixed_err = analyze(fixed_source, &parse(fixed_source).unwrap())
        .unwrap_err()
        .to_string();
    let variadic_err = analyze(variadic_source, &parse(variadic_source).unwrap())
        .unwrap_err()
        .to_string();
    assert!(fixed_err.contains("Invalid arity: 3"), "{fixed_err}");
    assert!(variadic_err.contains("Invalid arity: 3"), "{variadic_err}");

    let valid = r#"
        (defmacro mv
          ([a b] `[~a ~b])
          ([a b c & xs] `[~a ~b ~c ~@xs]))
        (pr-str [(mv 1 2) (mv 1 2 3) (mv 1 2 3 4)])
    "#;
    assert_eq!(run(valid), "\"[[1 2] [1 2 3] [1 2 3 4]]\"\n");
}
