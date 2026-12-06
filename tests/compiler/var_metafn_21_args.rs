//! Calling Vars, MetaFns, plain functions, IFn types, and multimethods with
//! 20, 21, 22, and 25 literal arguments and `apply` (light-cljs-1225).

fn run(source: &str) -> String {
    super::optimization::json_at_every_level(source)
}

#[test]
fn var_and_metafn_match_plain_functions_for_20_to_25_literal_and_applied_args() {
    // Plain variadic functions, Vars (literal, held, with-meta, nested), and
    // MetaFns (with-meta, re-wrapped, vary-meta) agree across 20, 21, 22, and
    // 25 literal arguments and across `apply` with 20, 21, and 25 arguments
    // (finite seqs and lazy seq tails, with and without leading prefix args).
    assert_eq!(
        run(r##"
        (defn many [& xs] [(count xs) (first xs) (last xs)])
        (defn many-prefix [a b & xs] [a b (count xs) (last xs)])
        (def held #'many)
        (def nested #'held)
        (def meta-var (with-meta #'many {:tag :var}))
        (def mf (with-meta many {:a 1}))
        (def mf2 (vary-meta mf assoc :b 2))
        (def mf-prefix (with-meta many-prefix {:p 1}))
        (defn lazy-range [start end]
          (map identity (range start end)))
        (defn call-lit-20 [f] (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20))
        (defn call-lit-21 [f] (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
        (defn call-lit-22 [f] (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22))
        (defn call-lit-25 [f] (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
        (defn probe [f]
          [(call-lit-20 f)
           (call-lit-21 f)
           (call-lit-22 f)
           (call-lit-25 f)
           (apply f (range 1 21))
           (apply f (range 1 22))
           (apply f (range 1 26))
           (apply f (lazy-range 1 21))
           (apply f (lazy-range 1 22))
           (apply f (lazy-range 1 26))
           (apply f 1 2 (lazy-range 3 21))
           (apply f 1 2 (lazy-range 3 22))
           (apply f 1 2 (lazy-range 3 26))])
        (let [expected (probe many)
              direct-var
              [(#'many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
               (#'many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
               (#'many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22)
               (#'many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25)]
              direct-mf
              [((with-meta many {:a 1}) 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
               ((with-meta many {:a 1}) 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
               ((with-meta many {:a 1}) 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22)
               ((with-meta many {:a 1}) 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25)]
              prefix-expected (probe many-prefix)
              args-fwd (fn [target]
                         (let [ctor #(.apply target nil (js-arguments))]
                           [(.apply ctor nil (to-array (range 1 22)))
                            (.apply ctor nil (to-array (range 1 26)))]))]
          (pr-str
            [(= expected (probe #'many))
             (= expected (probe held))
             (= expected (probe nested))
             (= expected (probe meta-var))
             (= expected (probe mf))
             (= expected (probe mf2))
             (= (subvec expected 0 4) direct-var direct-mf)
             (= prefix-expected (probe #'many-prefix) (probe mf-prefix))
             (args-fwd #'many)
             (args-fwd mf)
             [(.cljs$core$IFn$_invoke$arity$21 #'many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 (list 21 22))
              (.cljs$core$IFn$_invoke$arity$21 mf 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 (list 21 22))]
             [(satisfies? IFn #'many) (satisfies? IFn mf) (ifn? mf) (fn? mf) (meta mf2)
              (-invoke mf 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)]]))"##),
        "\"[true true true true true true true true [[21 1 21] [25 1 25]] [[21 1 21] [25 1 25]] [[22 1 22] [22 1 22]] [true true true true {:a 1, :b 2} [21 1 21]]]\"\n"
    );
}

#[test]
fn fixed_21_param_functions_match_plain_var_and_metafn() {
    // Both single-arity and multi-arity fixed 21-parameter functions behave
    // identically when called directly, through a Var, or with metadata across
    // 20, 21, 22, and 25 literal arguments and `apply` (finite and lazy seqs).
    assert_eq!(
        run(r##"
        (defn fixed21
          [a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 a21]
          [a1 a20 a21])
        (defn mfixed21
          ([a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20]
           [:fixed20 a1 a20])
          ([a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 a21]
           [:fixed21 a1 a20 a21]))
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))
        (defn lazy-range [start end] (map identity (range start end)))
        (defn probe [f]
          [(safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
           (safe #(apply f (range 1 21)))
           (safe #(apply f (range 1 22)))
           (safe #(apply f (range 1 26)))
           (safe #(apply f (lazy-range 1 21)))
           (safe #(apply f (lazy-range 1 22)))
           (safe #(apply f (lazy-range 1 26)))])
        (let [p-f21 (probe fixed21)
              p-mf21 (probe mfixed21)]
          (pr-str
            [p-f21
             (= p-f21 (probe #'fixed21) (probe (with-meta fixed21 {:a 1})))
             p-mf21
             (= p-mf21 (probe #'mfixed21) (probe (with-meta mfixed21 {:a 1})))]))"##),
        "\"[[[1 20 nil] [1 20 21] [1 20 21] [1 20 21] [1 20 nil] [1 20 21] [1 20 21] [1 20 nil] [1 20 21] [1 20 21]] true [[:fixed20 1 20] [:fixed21 1 20 21] [:err \\\"Invalid arity: 22\\\"] [:err \\\"Invalid arity: 25\\\"] [:fixed20 1 20] [:fixed21 1 20 21] [:err \\\"Invalid arity: 25\\\"] [:fixed20 1 20] [:fixed21 1 20 21] [:err \\\"Invalid arity: 25\\\"]] true]\"\n"
    );
}

#[test]
fn keyword_map_set_through_var_keep_master_arity_errors() {
    // Calling a keyword, map, or set through a Var with 20, 21, 22, or 25
    // literal arguments or via `apply` (finite and lazy) throws the exact same
    // "Invalid arity: N" errors as calling the value directly.
    assert_eq!(
        run(r##"
        (def kw :a)
        (def mp {:a 1})
        (def st #{:a})
        (defn safe [f] (try (f) (catch :default e (.-message e))))
        (defn lazy-range [start end] (map identity (range start end)))
        (defn probe [f]
          [(safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
           (safe #(apply f (range 1 21)))
           (safe #(apply f (range 1 22)))
           (safe #(apply f (range 1 26)))
           (safe #(apply f (lazy-range 1 21)))
           (safe #(apply f (lazy-range 1 22)))
           (safe #(apply f (lazy-range 1 26)))])
        (let [expected ["Invalid arity: 20" "Invalid arity: 21" "Invalid arity: 22" "Invalid arity: 25"
                        "Invalid arity: 20" "Invalid arity: 21" "Invalid arity: 25"
                        "Invalid arity: 20" "Invalid arity: 21" "Invalid arity: 25"]]
          (pr-str
            [(= expected (probe kw) (probe #'kw))
             (= expected (probe mp) (probe #'mp))
             (= expected (probe st) (probe #'st))
             [(safe #(#'kw 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
              (safe #(#'mp 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
              (safe #(#'st 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))]]))"##),
        "\"[true true true [\\\"Invalid arity: 21\\\" \\\"Invalid arity: 21\\\" \\\"Invalid arity: 21\\\"]]\"\n"
    );
}

#[test]
fn ifn_types_and_multimethods_handle_20_to_25_literal_and_applied_args() {
    // Variadic and fixed-21 `reify`/`deftype`/`defrecord` IFn implementations
    // and multimethods work directly, with metadata, and through Vars across
    // 20, 21, 22, and 25 literal arguments and `apply` (finite and lazy seqs).
    assert_eq!(
        run(r##"
        (def r-var (reify IFn (-invoke [_ & xs] [(count xs) (first xs) (last xs)])))
        (def r-fix
          (reify IFn
            (-invoke [_ a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20]
              [:20 a1 a20])
            (-invoke [_ a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 more]
              [:21+ a1 a20 (vec more)])))
        (deftype DVar [tag]
          IFn
          (-invoke [_ & xs] [tag (count xs) (first xs) (last xs)]))
        (deftype DOver [tag]
          IFn
          (-invoke [_ x] [:one tag x])
          (-invoke [_ x & xs] [:over tag x (count xs) (last xs)]))
        (defrecord RVar [tag]
          IFn
          (-invoke [_ & xs] [tag (count xs) (first xs) (last xs)]))
        (defrecord RFix [tag]
          IFn
          (-invoke [_ a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20]
            [:rec20 tag a20])
          (-invoke [_ a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 more]
            [:rec21+ tag a20 (vec more)]))
        (def dt-var (DVar. :dt))
        (def dt-over (DOver. :do))
        (def rec-var (->RVar :rec))
        (def rec-fix (->RFix :rf))
        (defmulti mm (fn [k & _] k))
        (defmethod mm :v [_ & xs] [(count xs) (first xs) (last xs)])
        (defmethod mm :f21
          [_ a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20]
          [:f21 a1 a20])
        (defn lazy-range [start end] (map identity (range start end)))
        (defn probe-var [f]
          [(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
           (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
           (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22)
           (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25)
           (apply f (range 1 21))
           (apply f (range 1 22))
           (apply f (range 1 26))
           (apply f (lazy-range 1 21))
           (apply f (lazy-range 1 22))
           (apply f (lazy-range 1 26))])
        (defn probe-fix [f]
          [(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
           (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 [21 22])
           (apply f (range 1 21))
           (apply f (range 1 22))
           (apply f (range 1 26))
           (apply f (lazy-range 1 21))
           (apply f (lazy-range 1 22))
           (apply f (lazy-range 1 26))])
        (defn probe-mm [f]
          [(f :v 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19)
           (f :v 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
           (f :v 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
           (f :v 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24)
           (apply f :v (range 1 20))
           (apply f :v (range 1 21))
           (apply f :v (range 1 25))
           (apply f :v (lazy-range 1 20))
           (apply f :v (lazy-range 1 21))
           (apply f :v (lazy-range 1 25))
           (f :f21 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
           (apply f :f21 (range 1 21))
           (apply f :f21 (lazy-range 1 21))])
        (let [exp-rvar [[20 1 20] [21 1 21] [22 1 22] [25 1 25]
                        [20 1 20] [21 1 21] [25 1 25] [20 1 20] [21 1 21] [25 1 25]]
              exp-dt [[:dt 20 1 20] [:dt 21 1 21] [:dt 22 1 22] [:dt 25 1 25]
                      [:dt 20 1 20] [:dt 21 1 21] [:dt 25 1 25] [:dt 20 1 20] [:dt 21 1 21] [:dt 25 1 25]]
              ;; Pre-existing on master (light-cljs-1229): overloaded variadic IFn deftypes
              ;; lose `this`/`tag` in the variadic arm and do not reject under-arity calls.
              ;; Assert only rest count and last element here rather than pinning `tag = nil`.
              exp-over [[19 20] [20 21] [21 22] [24 25]
                        [19 20] [20 21] [24 25]
                        [19 20] [20 21] [24 25]]
              over-tail #(mapv (fn [r] (subvec r 3)) (probe-var %))
              exp-rec [[:rec 20 1 20] [:rec 21 1 21] [:rec 22 1 22] [:rec 25 1 25]
                       [:rec 20 1 20] [:rec 21 1 21] [:rec 25 1 25] [:rec 20 1 20] [:rec 21 1 21] [:rec 25 1 25]]
              exp-rfix [[:20 1 20] [:21+ 1 20 [21 22]] [:20 1 20] [:21+ 1 20 [21]] [:21+ 1 20 [21 22 23 24 25]]
                        [:20 1 20] [:21+ 1 20 [21]] [:21+ 1 20 [21 22 23 24 25]]]
              exp-recfix [[:rec20 :rf 20] [:rec21+ :rf 20 [21 22]] [:rec20 :rf 20] [:rec21+ :rf 20 [21]] [:rec21+ :rf 20 [21 22 23 24 25]]
                          [:rec20 :rf 20] [:rec21+ :rf 20 [21]] [:rec21+ :rf 20 [21 22 23 24 25]]]
              exp-mm [[19 1 19] [20 1 20] [21 1 21] [24 1 24]
                      [19 1 19] [20 1 20] [24 1 24] [19 1 19] [20 1 20] [24 1 24]
                      [:f21 1 20] [:f21 1 20] [:f21 1 20]]]
          (pr-str
            [(= exp-rvar (probe-var r-var) (probe-var (with-meta r-var {:m 1})) (probe-var #'r-var))
             (= exp-dt (probe-var dt-var) (probe-var #'dt-var))
             (= exp-over (over-tail dt-over) (over-tail #'dt-over))
             (= exp-rec (probe-var rec-var) (probe-var (with-meta rec-var {:m 1})) (probe-var #'rec-var))
             (= exp-rfix (probe-fix r-fix) (probe-fix (with-meta r-fix {:m 1})) (probe-fix #'r-fix))
             (= exp-recfix (probe-fix rec-fix) (probe-fix (with-meta rec-fix {:m 1})) (probe-fix #'rec-fix))
             (= exp-mm (probe-mm mm) (probe-mm #'mm))]))"##),
        "\"[true true true true true true true]\"\n"
    );
}

#[test]
fn specify_ifn_on_var_and_metafn_with_21_plus_apply_at_every_level() {
    assert_eq!(
        run(r##"
        (defn vf [& xs] [(count xs) (first xs) (last xs)])
        (defn lazy-range [start end] (map identity (range start end)))
        (let [sp-mf (specify! (with-meta vf {}) IFn (-invoke ([_ a] [:sp a])))
              sp-v (specify! (with-meta #'vf {:k 1}) IFn (-invoke ([_ a] [:spv a])))
              sp-mf-var (specify! (with-meta vf {}) IFn (-invoke ([_ & xs] [:sp-var (count xs) (last xs)])))
              sp-v-var (specify! (with-meta #'vf {:k 2}) IFn (-invoke ([_ & xs] [:spv-var (count xs) (last xs)])))
              sp-mf-21 (specify! (with-meta vf {}) IFn
                         (-invoke ([_ a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 more]
                                   [:sp21 a20 (vec more)])))
              sp-v-21 (specify! (with-meta #'vf {:k 3}) IFn
                        (-invoke ([_ a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 more]
                                  [:spv21 a20 (vec more)])))
              probe-1 (fn [f]
                        [(f 1)
                         (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
                         (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
                         (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22)
                         (apply f (range 1 21))
                         (apply f (range 1 22))
                         (apply f (range 1 26))
                         (apply f (lazy-range 1 22))
                         (apply f (lazy-range 1 26))])
              probe-var (fn [f]
                          [(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
                           (apply f (range 1 22))
                           (apply f (range 1 26))
                           (apply f (lazy-range 1 26))])
              probe-21 (fn [f]
                         [(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 [21 22])
                          (apply f (range 1 22))
                          (apply f (range 1 26))
                          (apply f (lazy-range 1 26))])]
          (pr-str
            [(= (vec (repeat 9 [:sp 1])) (probe-1 sp-mf))
             (= (vec (repeat 9 [:spv 1])) (probe-1 sp-v))
             (= [[:sp-var 21 21] [:sp-var 21 21] [:sp-var 25 25] [:sp-var 25 25]] (probe-var sp-mf-var))
             (= [[:spv-var 21 21] [:spv-var 21 21] [:spv-var 25 25] [:spv-var 25 25]] (probe-var sp-v-var))
             (= [[:sp21 20 [21 22]] [:sp21 20 [21]] [:sp21 20 [21 22 23 24 25]] [:sp21 20 [21 22 23 24 25]]] (probe-21 sp-mf-21))
             (= [[:spv21 20 [21 22]] [:spv21 20 [21]] [:spv21 20 [21 22 23 24 25]] [:spv21 20 [21 22 23 24 25]]] (probe-21 sp-v-21))]))"##),
        "\"[true true true true true true]\"\n"
    );
}
