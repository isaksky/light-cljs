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

        (let [ref2 (measure-2 f)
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
            [;; Exact reproduction with infinite chunked lazy seq (map identity (range))
             (= [1 2 0]
                (apply f 1 2 (map identity (range)))
                (apply #'f 1 2 (map identity (range)))
                (apply held 1 2 (map identity (range)))
                (apply (:v in-map) 1 2 (map identity (range)))
                (apply (first in-vec) 1 2 (map identity (range)))
                (apply meta-var 1 2 (map identity (range)))
                (apply v2 1 2 (map identity (range)))
                (apply mf 1 2 (map identity (range)))
                (apply mf2 1 2 (map identity (range)))
                (apply #'fm 1 2 (map identity (range)))
                (apply held-fm 1 2 (map identity (range)))
                (apply meta-fm-var 1 2 (map identity (range))))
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
              sp-mf (specify! (with-meta f {:s 2}) IFn (-invoke ([_ a] [:sp-mf a])))]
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
             ;; specify! IFn on Var / MetaFn is not bypassed by unwrap
             (= [[:sp-v 9] [:sp-mf 10]]
                [(apply sp-v [9]) (apply sp-mf [10])])]))"##),
        "\"[true true true true]\"\n"
    );
}
