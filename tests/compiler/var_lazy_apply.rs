//! Lazy sequence tails in `apply` through Vars, MetaFns, `partial`, and `comp`
//! at every optimization level (`None`, `Prepare`, `Advanced`) (light-cljs-1230).

fn run(source: &str) -> String {
    super::optimization::json_at_every_level(source)
}

#[test]
fn var_and_metafn_apply_realize_same_lazy_tail_prefix_as_root() {
    assert_eq!(
        run(r##"
        (defn f [a b & xs] [a b (first xs)])
        (defn f0 [& xs] (first xs))
        (defn f-multi
          ([a] [:one a])
          ([a b] [:two a b])
          ([a b & xs] [:var a b (first xs)]))
        (def fm (with-meta f {:m 1}))
        (def v1 #'f)
        (def v2 #'v1)

        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        (defn finite-lazy [xs]
          (let [n (atom 0)
                step (fn step [s]
                       (lazy-seq
                         (when (seq s)
                           (swap! n inc)
                           (cons (first s) (step (rest s))))))]
            [n (step xs)]))

        (defn measure-2 [target]
          (let [[n s] (bounded-lazy 12)
                res (apply target 1 2 s)]
            [res @n]))

        (defn measure-6 [target]
          (let [[n s] (bounded-lazy 12)
                res (apply target 1 2 3 4 5 s)]
            [res @n]))

        (defn measure-0 [target]
          (let [[n s] (bounded-lazy 12)
                res (apply target s)]
            [res @n]))

        (defn measure-fin [target xs]
          (let [[n s] (finite-lazy xs)
                res (apply target s)]
            [res @n]))

        (defn bounded-chunked [limit]
          (let [n (atom 0)]
            [n (map (fn [x]
                      (let [c (swap! n inc)]
                        (when (> c limit)
                          (throw (js/Error. (str "over-realized:" c))))
                        x))
                    (range))]))

        (defn measure-chunked [target]
          (let [[n s] (bounded-chunked 40)
                res (apply target 1 2 s)]
            [res @n]))

        (let [ref-ch (measure-chunked f)
              ref2 (measure-2 f)
              ref6 (measure-6 f)
              ref0 (measure-0 f0)
              ref-mvar (measure-2 f-multi)
              ref-m1 (measure-fin f-multi [10])
              ref-m2 (measure-fin f-multi [10 20])
              held #'f
              in-map {:v #'f}
              in-vec [#'f]
              meta-var (with-meta #'f {:tag :v})
              mf (with-meta f {:a 1})
              mf2 (vary-meta mf assoc :b 2)
              held-fm #'fm
              meta-fm-var (with-meta #'fm {:tag :fm})
              held-f0 #'f0
              held-multi #'f-multi]
          (pr-str
            [;; Bounded chunked (map ... (range)) reproduction: fails fast on master,
             ;; realizes the exact same prefix as the root function on the branch
             (= ref-ch
                (let [[n s] (bounded-chunked 40)] [(apply #'f 1 2 s) @n])
                (measure-chunked held)
                (measure-chunked (:v in-map))
                (measure-chunked (first in-vec))
                (measure-chunked meta-var)
                (measure-chunked v2)
                (measure-chunked mf)
                (measure-chunked mf2)
                (measure-chunked #'fm)
                (measure-chunked held-fm)
                (measure-chunked meta-fm-var))
             ;; Exact unchunked realization counts match root for argc=4 and argc=7
             (= ref2
                (let [[n s] (bounded-lazy 12)] [(apply #'f 1 2 s) @n])
                (measure-2 held)
                (measure-2 (:v in-map))
                (measure-2 (first in-vec))
                (measure-2 meta-var)
                (measure-2 v2)
                (measure-2 mf)
                (measure-2 mf2)
                (measure-2 #'fm)
                (measure-2 held-fm)
                (measure-2 meta-fm-var))
             (= ref6
                (let [[n s] (bounded-lazy 12)] [(apply #'f 1 2 3 4 5 s) @n])
                (measure-6 held)
                (measure-6 (:v in-map))
                (measure-6 meta-var)
                (measure-6 mf)
                (measure-6 held-fm))
             ;; 0-fixed-arity variadic root
             (= ref0
                (let [[n s] (bounded-lazy 12)] [(apply #'f0 s) @n])
                (measure-0 held-f0)
                (measure-0 (with-meta #'f0 {:k 1}))
                (measure-0 (with-meta f0 {:k 2})))
             ;; Multi-arity root with variadic arm
             (= ref-mvar
                (let [[n s] (bounded-lazy 12)] [(apply #'f-multi 1 2 s) @n])
                (measure-2 held-multi)
                (measure-2 (with-meta #'f-multi {:k 1}))
                (measure-2 (with-meta f-multi {:k 2})))
             (= ref-m1 (measure-fin held-multi [10]) (measure-fin (with-meta f-multi {}) [10]))
             (= ref-m2 (measure-fin held-multi [10 20]) (measure-fin (with-meta f-multi {}) [10 20]))
             ;; 25+ args with lazy tail
             (let [[n1 s1] (bounded-lazy 30)
                   [n2 s2] (bounded-lazy 30)
                   [n3 s3] (bounded-lazy 30)
                   f25 (fn [a b & xs] [a b (nth xs 22)])
                   r-root (apply f25 1 2 s1)
                   r-var (apply (let [v #'f] v) 1 2 (concat (range 22) s2))
                   r-mf (apply (with-meta f25 {}) 1 2 s3)]
               [(= r-root r-mf [1 2 22]) (= @n1 @n3) (= r-var [1 2 0]) (< @n2 10)])]))"##),
        "\"[true true true true true true true [true true true true]]\"\n"
    );
}

#[test]
fn fixed_arity_keyword_map_set_redefined_and_unbound_vars_match_root_and_master() {
    assert_eq!(
        run(r##"
        (defn fix-single [a b] [a b])
        (defn fix-multi
          ([a] [:one a])
          ([a b] [:two a b]))
        (def kw :a)
        (def mp {:a 10})
        (def st #{:a})
        (defn v-one [a b & xs] [:v1 a b (first xs)])
        (defn v-two [a b & xs] [:v2 a b (second xs)])
        (def dyn v-one)
        (declare unb)
        (def nil-root nil)

        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        (defn finite-lazy [xs]
          (let [n (atom 0)
                step (fn step [s]
                       (lazy-seq
                         (when (seq s)
                           (swap! n inc)
                           (cons (first s) (step (rest s))))))]
            [n (step xs)]))

        (defn safe [thunk]
          (try [:ok (thunk)] (catch :default e [:err (.-message e)])))

        (defn measure-safe [target xs]
          (let [[n s] (finite-lazy xs)
                r (safe #(apply target s))]
            [r @n]))

        (let [h-fs #'fix-single
              h-fm #'fix-multi
              h-kw #'kw
              h-mp #'mp
              h-st #'st
              h-dyn #'dyn
              h-unb #'unb
              h-nil #'nil-root
              ;; Fixed-arity single and multi
              fs-2 (= (measure-safe fix-single [1 2])
                      (measure-safe h-fs [1 2])
                      (measure-safe (with-meta #'fix-single {:m 1}) [1 2])
                      (measure-safe (with-meta fix-single {:m 1}) [1 2]))
              fm-ok (= (measure-safe fix-multi [1 2])
                       (measure-safe h-fm [1 2])
                       (measure-safe (with-meta #'fix-multi {:m 1}) [1 2])
                       (measure-safe (with-meta fix-multi {:m 1}) [1 2]))
              fm-err (= (measure-safe fix-multi [1 2 3])
                        (measure-safe h-fm [1 2 3])
                        (measure-safe (with-meta #'fix-multi {:m 1}) [1 2 3])
                        (measure-safe (with-meta fix-multi {:m 1}) [1 2 3])
                        [[:err "Invalid arity: 3"] 3])
              ;; Keyword / map / set roots
              kw-ok (= (measure-safe kw [{:a 7}]) (measure-safe h-kw [{:a 7}]) [[:ok 7] 1])
              kw-err (= (measure-safe kw [1 2 3]) (measure-safe h-kw [1 2 3]) [[:err "Invalid arity: 3"] 3])
              mp-ok (= (measure-safe mp [:a]) (measure-safe h-mp [:a]) [[:ok 10] 1])
              mp-err (= (measure-safe mp [1 2 3]) (measure-safe h-mp [1 2 3]) [[:err "Invalid arity: 3"] 3])
              st-ok (= (measure-safe st [:a]) (measure-safe h-st [:a]) [[:ok :a] 1])
              st-err (= (measure-safe st [1 2 3]) (measure-safe h-st [1 2 3]) [[:err "Invalid arity: 3"] 3])
              ;; Redefinition with set! between calls
              d1 (let [[n s] (bounded-lazy 12)] [(apply h-dyn 1 2 s) (< @n 12)])
              _ (set! dyn v-two)
              d2 (let [[n s] (bounded-lazy 12)] [(apply h-dyn 1 2 s) (< @n 12)])
              _ (set! dyn :a)
              d3 (apply h-dyn [{:a 42}])
              _ (set! dyn fix-multi)
              d4 (safe #(apply h-dyn [1 2 3]))
              ;; Unbound and nil-rooted Vars preserve master's errors (matching literal Var lowering)
              u-res (let [r (safe #(apply h-unb 1 2 [3]))
                          r-lit (safe #(apply #'unb 1 2 [3]))
                          r-lazy (safe #(apply h-unb (map (fn [_] (throw (js/Error. "lazy-boom"))) [1])))
                          r-nonseq (safe #(apply h-unb 42))]
                      [(= r r-lit [:err "Cannot read properties of undefined (reading 'call')"])
                       (= r-lazy [:err "lazy-boom"])
                       (= r-nonseq [:err "42 is not ISeqable"])])
              n-res (let [r (safe #(apply h-nil 1 2 [3]))
                          r-lit (safe #(apply #'nil-root 1 2 [3]))]
                      (= r r-lit [:err "Cannot read properties of null (reading 'call')"]))]
          (pr-str [fs-2 fm-ok fm-err kw-ok kw-err mp-ok mp-err st-ok st-err
                   d1 d2 d3 d4 u-res n-res]))"##),
        "\"[true true true true true true true true true [[:v1 1 2 0] true] [[:v2 1 2 1] true] 42 [:err \\\"Invalid arity: 3\\\"] [true true true] true]\"\n"
    );
}

#[test]
fn partial_comp_and_specify_ifn_with_lazy_tails_at_every_level() {
    assert_eq!(
        run(r##"
        (defn f [a b & xs] [a b (first xs)])
        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        (let [held #'f
              mf (with-meta f {:a 1})
              p1 (partial f 1)
              p2 (partial held 1)
              p3 (partial mf 1)
              p4 (partial held 1 2 3 4)
              pm (with-meta p1 {:p 1})
              c1 (comp (fn [x] [:c x]) f)
              c2 (comp (fn [x] [:c x]) held)
              c3 (comp (fn [x] [:c x]) mf)
              c4 (comp (fn [x] [:c x]) identity identity held)
              cm (with-meta c1 {:c 1})
              c-one (comp held)
              sp-v (specify! (with-meta #'f {:s 1}) IFn (-invoke ([_ a] [:sp-v a])))
              sp-mf (specify! (with-meta f {:s 2}) IFn (-invoke ([_ a] [:sp-mf a])))
              sp-v-wide (specify! (with-meta #'f {:sw 1})
                          IFn
                          (-invoke ([_ a] [:sp-few a])
                                   ([_ a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 tail]
                                    [:sp-wide a0 a19 (count tail) (first tail)])))]
          (pr-str
            [(= [1 2 0]
                (let [[_ s] (bounded-lazy 12)] (apply p1 2 s))
                (let [[_ s] (bounded-lazy 12)] (apply p2 2 s))
                (let [[_ s] (bounded-lazy 12)] (apply p3 2 s))
                (let [[_ s] (bounded-lazy 12)] (apply pm 2 s))
                (let [[_ s] (bounded-lazy 12)] (apply c-one 1 2 s)))
             (= [1 2 3] (let [[_ s] (bounded-lazy 12)] (apply p4 s)))
             (= [:c [1 2 0]]
                (let [[_ s] (bounded-lazy 12)] (apply c1 1 2 s))
                (let [[_ s] (bounded-lazy 12)] (apply c2 1 2 s))
                (let [[_ s] (bounded-lazy 12)] (apply c3 1 2 s))
                (let [[_ s] (bounded-lazy 12)] (apply c4 1 2 s))
                (let [[_ s] (bounded-lazy 12)] (apply cm 1 2 s)))
             ;; specify! IFn on Var / MetaFn is not bypassed by unwrap (few and 21+ args)
             (= [[:sp-v 9] [:sp-mf 10] [:sp-few 7] [:sp-wide 0 19 5 20]]
                [(apply sp-v [9])
                 (apply sp-mf [10])
                 (apply sp-v-wide [7])
                 (apply sp-v-wide (range 25))])]))"##),
        "\"[true true true true]\"\n"
    );
}

#[test]
fn var_roots_record_deftype_multimethod_arity_gaps_host_ifn_and_tail_redef() {
    assert_eq!(
        run(r##"
        (defrecord Rec [k]
          IFn
          (-invoke [this x] [:rec k x])
          (-invoke [this x y] [:rec k x y]))
        (deftype DtFixed [k]
          IFn
          (-invoke [this x] [:dtf k x]))
        (deftype DtVar [k]
          IFn
          (-invoke [this a & xs] [:dtv k a (vec xs)]))
        (deftype DtOver [k]
          IFn
          (-invoke [this a] [:dto1 k a])
          (-invoke [this a b c & xs] [:dtov k a b c (vec xs)]))
        (defmulti mm (fn [tag & _] tag))
        (defmethod mm :a [_ x] [:mm-a x])
        (defmethod mm :b [_ x y] [:mm-b x y])
        (defn gap-fn
          ([a] [:gap1 a])
          ([a b c & xs] [:gapv a b c (first xs)]))
        (extend-type js/Date
          IFn
          (-invoke
            ([this x] [:date1 (.getTime this) x])
            ([this x y & xs] [:datev (.getTime this) x y (vec xs)])))

        (def r-rec (->Rec 10))
        (def r-dtf (DtFixed. 20))
        (def r-dtv (DtVar. 30))
        (def r-dto (DtOver. 40))
        (def r-mm mm)
        (def r-gap gap-fn)
        (def r-host (js/Date. 5000))
        (def non-callable #js {:plain true})

        ;; Dialect rule: set! during tail realization does not redirect in-flight apply
        (defn old-root [a & xs] [:old a (first xs)])
        (defn new-root [a & xs] [:new a (first xs)])
        (def redef-during-tail old-root)

        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        (defn safe-msg [thunk]
          (try [:ok (thunk)] (catch :default e [:err (.-message e)])))

        (let [h-rec #'r-rec
              h-dtf #'r-dtf
              h-dtv #'r-dtv
              h-dto #'r-dto
              h-mm #'r-mm
              h-gap #'r-gap
              h-host #'r-host
              h-nc #'non-callable
              h-redef #'redef-during-tail
              ;; Record IFn
              rec-ok (= [[:rec 10 1] [:rec 10 1 2]]
                        [(apply h-rec [1]) (apply h-rec 1 [2])]
                        [(apply #'r-rec [1]) (apply #'r-rec 1 [2])])
              ;; deftype IFn (fixed, variadic, overloaded + gap arity error)
              dtf-ok (= [:dtf 20 7] (apply h-dtf [7]) (apply #'r-dtf [7]))
              dtv-ok (= [:dtv 30 1 [2 3]] (apply h-dtv 1 [2 3]) (apply #'r-dtv 1 [2 3]))
              dto-ok (and (= [:dto1 40 9] (apply h-dto [9]) (apply #'r-dto [9]))
                          (= [:dtov 40 1 2 3 [4 5]] (apply h-dto 1 2 [3 4 5]) (apply #'r-dto 1 2 [3 4 5]))
                          (= (safe-msg #(apply r-dto [1 2]))
                             (safe-msg #(apply h-dto [1 2]))
                             [:err "Invalid arity: 2"]))
              ;; Multimethod
              mm-ok (= [[:mm-a 3] [:mm-b 3 4]]
                       [(apply h-mm [:a 3]) (apply h-mm :b [3 4])]
                       [(apply #'r-mm [:a 3]) (apply #'r-mm :b [3 4])])
              ;; Function with arity gaps (pellet 1231) + lazy variadic arm
              gap-ok (and (= [:gap1 7] (apply h-gap [7]) (apply #'r-gap [7]))
                          (= (safe-msg #(apply gap-fn []))
                             (safe-msg #(apply h-gap []))
                             (safe-msg #(apply #'r-gap []))
                             [:err "Invalid arity: 0"])
                          (= (safe-msg #(apply gap-fn [1 2]))
                             (safe-msg #(apply h-gap [1 2]))
                             (safe-msg #(apply #'r-gap [1 2]))
                             [:err "Invalid arity: 2"])
                          (let [[n1 s1] (bounded-lazy 12)
                                [n2 s2] (bounded-lazy 12)
                                [n3 s3] (bounded-lazy 12)
                                r1 (apply gap-fn 1 2 3 s1)
                                r2 (apply h-gap 1 2 3 s2)
                                r3 (apply #'r-gap 1 2 3 s3)]
                            (and (= r1 r2 r3 [:gapv 1 2 3 0])
                                 (= @n1 @n2 @n3))))
              ;; Host type extended with IFn
              host-ok (= [[:date1 5000 9] [:datev 5000 9 8 [7 6]]]
                         [(apply h-host [9]) (apply h-host 9 [8 7 6])]
                         [(apply #'r-host [9]) (apply #'r-host 9 [8 7 6])])
              ;; Non-callable non-nil Var throws TypeError (pin error type only, not message)
              nc-ok (let [is-te (fn [thunk]
                                  (try (thunk) false
                                       (catch :default e (instance? js/TypeError e))))]
                      (and (is-te #(apply h-nc [1]))
                           (is-te #(apply #'non-callable [1]))))
              ;; Redefinition during lazy tail realization calls root read before realization;
              ;; subsequent call sees the new root
              redef-ok (let [tail (lazy-seq (set! redef-during-tail new-root) (list 99))
                             first-res (apply h-redef 1 tail)
                             second-res (apply h-redef 1 [88])]
                         (= [first-res second-res] [[:old 1 99] [:new 1 88]]))]
          (pr-str [rec-ok dtf-ok dtv-ok dto-ok mm-ok gap-ok host-ok nc-ok redef-ok]))"##),
        "\"[true true true true true true true true true]\"\n"
    );
}

#[test]
fn non_callable_number_var_throws_type_error() {
    assert_eq!(
        run(r##"
        (def x 5)
        (let [v #'x
              is-te (fn [thunk]
                      (try (thunk) false
                           (catch :default e (instance? js/TypeError e))))]
          (pr-str [(is-te #(apply #'x [1]))
                   (is-te #(apply v [1]))
                   (is-te #(apply v (lazy-seq (list 1))))]))
        "##),
        "\"[true true true]\"\n"
    );
}

#[test]
fn extend_type_var_ifn_override_is_honored_for_few_and_21_plus_args() {
    assert_eq!(
        run(r##"
        (defn base [a & xs] [:base a (first xs)])
        (extend-type Var
          IFn
          (-invoke
            ([this a] [:ext-1 a])
            ([this a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 tail]
             [:ext-wide a0 a19 (count tail) (first tail)])))
        (let [held #'base
              copy (with-meta #'base {:m 1})]
          (pr-str
            [(= [:ext-1 42] (apply #'base [42]) (apply held [42]) (apply copy [42]))
             (= [:ext-wide 0 19 5 20]
                (apply #'base (range 25))
                (apply held (range 25))
                (apply copy (range 25)))]))
        "##),
        "\"[true true]\"\n"
    );
}

#[test]
fn literal_apply_var_lowered_at_advanced_matches_held_var() {
    let source = r##"
        (defn f [a b & xs] [a b (first xs)])
        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))
        (let [held (first [#'f])
              [n1 s1] (bounded-lazy 12)
              [n2 s2] (bounded-lazy 12)
              r-lit (apply #'f 1 2 s1)
              r-held (apply held 1 2 s2)]
          (pr-str [(= r-lit r-held [1 2 0]) (= @n1 @n2)]))
    "##;
    assert_eq!(run(source), "\"[true true]\"\n");
    let literal_only = r##"
        (defn f [a b & xs] [a b (first xs)])
        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))
        (let [[n1 s1] (bounded-lazy 12)
              [n2 s2] (bounded-lazy 12)
              r-lit (apply #'f 1 2 s1)
              r-root (apply f 1 2 s2)]
          (pr-str [(= r-lit r-root [1 2 0]) (= @n1 @n2)]))
    "##;
    assert_eq!(run(literal_only), "\"[true true]\"\n");
    let program =
        light_cljs::analyze(literal_only, &light_cljs::parse(literal_only).unwrap()).unwrap();
    let adv_js = light_cljs::prepare_application(
        &program,
        light_cljs::ApplicationOptions::new(light_cljs::OptimizationLevel::Advanced),
    )
    .emit_js();
    assert!(
        !adv_js.contains("definitionVar") && !adv_js.contains("VarCell"),
        "non-escaping literal (apply #'f ...) should stay lowered at Advanced"
    );
}

#[test]
fn unbound_and_nil_var_20_plus_arg_apply_throws_type_error() {
    assert_eq!(
        run(r##"
        (declare unb)
        (def nil-root nil)
        (let [h-unb #'unb
              h-nil #'nil-root
              v25 (vec (range 25))
              l25 (apply list (range 25))
              is-te (fn [thunk]
                      (try (thunk) false
                           (catch :default e (instance? js/TypeError e))))]
          (pr-str [(is-te #(apply h-unb v25))
                   (is-te #(apply h-unb l25))
                   (is-te #(apply h-unb (map identity v25)))
                   (is-te #(apply h-nil v25))
                   (is-te #(apply h-nil l25))
                   (is-te #(apply h-nil (map identity v25)))]))
        "##),
        "\"[true true true true true true]\"\n"
    );
}

#[test]
fn lazy_apply_unwrap_hooks_are_manifest_gated_by_var_metafn_and_apply() {
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    let var_apply = manifest.unit_named("VarCell.apply").unwrap();
    let meta_apply = manifest.unit_named("MetaFnCell.apply").unwrap();
    let apply_unit = manifest.unit_named("apply").unwrap();
    assert!(
        manifest.conditions(var_apply).contains(&apply_unit),
        "VarCell.apply must be gated on `when: apply`"
    );
    assert!(
        manifest.conditions(meta_apply).contains(&apply_unit),
        "MetaFnCell.apply must be gated on `when: apply`"
    );
    // `apply` alone keeps neither unwrap hook.
    let apply_only_kept = manifest.reachable([apply_unit]);
    assert!(!apply_only_kept[var_apply.0]);
    assert!(!apply_only_kept[meta_apply.0]);

    let embedded_units = |source: &str| -> Vec<&'static str> {
        let program = light_cljs::analyze(source, &light_cljs::parse(source).unwrap()).unwrap();
        let app = light_cljs::prepare_application(
            &program,
            light_cljs::ApplicationOptions::new(light_cljs::OptimizationLevel::Advanced),
        );
        app.retention().units.iter().map(|u| u.name).collect()
    };

    // (i) `Var` kept without `apply` (`extend-type Var`) omits both hooks and `apply`.
    let var_no_apply = embedded_units(
        "(defprotocol P (m [x])) (extend-type Var P (m [_] 1)) (js/console.log (m (js/Object.)))",
    );
    assert!(var_no_apply.contains(&"Var"));
    assert!(!var_no_apply.contains(&"apply"));
    assert!(!var_no_apply.contains(&"VarCell.apply"));
    assert!(!var_no_apply.contains(&"MetaFnCell.apply"));

    // (ii) `apply` without `Var` or `MetaFnCell` omits both unwrap hooks.
    let apply_no_var_or_meta = embedded_units(
        "(defn f [a b & xs] (+ a b (first xs))) (js/console.log (apply f 1 2 [3 4]))",
    );
    assert!(apply_no_var_or_meta.contains(&"apply"));
    assert!(!apply_no_var_or_meta.contains(&"VarCell.apply"));
    assert!(!apply_no_var_or_meta.contains(&"MetaFnCell.apply"));

    // (iii-a) `apply` + `Var` (no `MetaFnCell`) keeps only `VarCell.apply`.
    let apply_with_var = embedded_units(
        "(defn f [a & xs] (+ a (first xs))) (let [v (first [#'f])] (js/console.log (apply v 1 (range))))",
    );
    assert!(apply_with_var.contains(&"apply"));
    assert!(apply_with_var.contains(&"VarCell.apply"));
    assert!(!apply_with_var.contains(&"MetaFnCell.apply"));

    // (iii-b) `apply` + `MetaFnCell` (no `Var`) keeps only `MetaFnCell.apply`.
    let apply_with_meta = embedded_units(
        "(defn f [a & xs] (+ a (first xs))) (let [mf (with-meta f {:k 1})] (js/console.log (apply mf 1 (range))))",
    );
    assert!(apply_with_meta.contains(&"apply"));
    assert!(!apply_with_meta.contains(&"VarCell.apply"));
    assert!(apply_with_meta.contains(&"MetaFnCell.apply"));

    // (iii-c) `apply` + both `Var` and `MetaFnCell` keeps both hooks.
    let apply_with_both = embedded_units(
        "(defn f [a & xs] (+ a (first xs))) (let [v (first [#'f]) mf (with-meta f {:k 1})] (js/console.log [(apply v 1 (range)) (apply mf 1 (range))]))",
    );
    assert!(apply_with_both.contains(&"apply"));
    assert!(apply_with_both.contains(&"VarCell.apply"));
    assert!(apply_with_both.contains(&"MetaFnCell.apply"));
}
