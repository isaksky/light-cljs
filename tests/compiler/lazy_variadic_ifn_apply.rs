//! Lazy sequence tails in `apply` on variadic `IFn` implementations (`reify`,
//! `deftype`, `defrecord`, `extend-type` host class, `specify!`) and `MultiFn`s
//! at every optimization level (`None`, `Prepare`, `Advanced`) (light-cljs-1236).

fn run(source: &str) -> String {
    super::optimization::json_at_every_level(source)
}

#[test]
fn variadic_ifn_types_realize_same_lazy_prefix_as_plain_fn_across_wrappers_and_tails() {
    assert_eq!(
        run(r##"
        (defn plain-v0 [& xs] [:v0 (first xs)])
        (defn plain-v1 [a & xs] [:v1 a (first xs)])
        (defn plain-v2 [a b & xs] [:v2 a b (first xs)])
        (defn plain-deep [a b & xs] [:deep a b (nth xs 3)])
        (defn plain-ignore [a & _] [:ign a])

        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        (defn throwing-after [k]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c k)
                             (throw (js/Error. (str "boom:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        (defn bounded-chunked [limit]
          (let [n (atom 0)]
            [n (map (fn [x]
                      (let [c (swap! n inc)]
                        (when (> c limit)
                          (throw (js/Error. (str "over-realized:" c))))
                        x))
                    (range))]))

        (defn finite-lazy [xs]
          (let [n (atom 0)
                step (fn step [s]
                       (lazy-seq
                         (when (seq s)
                           (swap! n inc)
                           (cons (first s) (step (rest s))))))]
            [n (step xs)]))

        ;; 1. reify (with captured local and IMeta receiver check)
        (def reify-v2
          (let [tag :reify]
            (reify IFn
              (-invoke [this a b & xs] [tag (meta this) a b (first xs)]))))
        (def reify-v2-meta (with-meta reify-v2 {:m :re}))
        (def reify-v0 (reify IFn (-invoke [this & xs] [:re0 (meta this) (first xs)])))
        (def reify-deep (reify IFn (-invoke [_ a b & xs] [:deep a b (nth xs 3)])))
        (def reify-ign (reify IFn (-invoke [_ a & _] [:ign a])))

        ;; 2. deftype
        (deftype DtVar [tag]
          IFn
          (-invoke [this a b & xs] [tag (identical? this this) (.-tag this) a b (first xs)]))
        (deftype DtDeep [tag]
          IFn
          (-invoke [_ a b & xs] [:deep a b (nth xs 3)]))
        (def dt-v2 (DtVar. :dt))
        (def dt-deep (DtDeep. :dtd))

        ;; 3. defrecord (with extra key + with-meta)
        (defrecord RecVar [tag]
          IFn
          (-invoke [this a b & xs] [tag (:tag this) (:ex this) (meta this) a b (first xs)]))
        (def rec-v2 (assoc (->RecVar :rec) :ex :ok))
        (def rec-v2-meta (with-meta rec-v2 {:m :rc}))

        ;; 4. extend-type on a host JS class
        (def HostBox (js/eval "(class HostBox { constructor(tag) { this.tag = tag; } })"))
        (extend-type HostBox
          IFn
          (-invoke ([this a b & xs] [(.-tag this) a b (first xs)])))
        (def host-v2 (HostBox. :host))

        ;; 5. specify! on plain JS object, reify, Var, and MetaFn
        (def sp-obj
          (specify! #js {:tag :sp}
            IFn
            (-invoke ([this a b & xs] [(.-tag this) a b (first xs)]))))
        (def sp-var
          (specify! (with-meta #'plain-v2 {:tag :sp-v})
            IFn
            (-invoke ([this a b & xs] [(:tag (meta this)) a b (first xs)]))))
        (def sp-mf
          (specify! (with-meta plain-v2 {:tag :sp-mf})
            IFn
            (-invoke ([this a b & xs] [(:tag (meta this)) a b (first xs)]))))

        ;; Held Vars and metadata wrappers
        (def v-reify #'reify-v2)
        (def v-dt #'dt-v2)
        (def v-rec #'rec-v2)
        (def v-host #'host-v2)
        (def v-sp #'sp-obj)
        (def mv-reify (with-meta #'reify-v2 {:w 1}))
        (def mv-dt (with-meta #'dt-v2 {:w 2}))
        (def mv-host (with-meta #'host-v2 {:w 3}))
        (def mv-sp (with-meta #'sp-obj {:w 4}))
        (def mf-wrap-reify (with-meta (partial reify-v2 1) {:p 1}))
        (def mf-wrap-dt (with-meta (fn [& xs] (apply dt-v2 xs)) {:p 2}))

        (let [;; Reference realization counts on plain variadic functions
              [ref-n0 _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v0 s)])
              [ref-n2-0 _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v2 s)])
              [ref-n2-1 _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v2 1 s)])
              [ref-n2-2 _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v2 1 2 s)])
              [ref-n2-4 _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v2 1 2 3 4 s)])
              [ref-n2-5 _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v2 1 2 3 4 5 s)])
              [ref-n2-20 _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v2 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 s)])
              [ref-n2-21 _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v2 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 s)])
              [ref-n2-25 _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v2 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 s)])
              [ref-deep _] (let [[n s] (bounded-lazy 12)] [n (apply plain-deep 1 2 s)])
              [ref-ign _] (let [[n s] (bounded-lazy 12)] [n (apply plain-ignore 1 s)])
              [ref-ch _] (let [[n s] (bounded-chunked 40)] [n (apply plain-v2 1 2 s)])

              check-all-leadings
              (fn [target prefix-of]
                (and
                  ;; 0 leading args + infinite lazy
                  (let [[n s] (bounded-lazy 12) r (apply target s)]
                    (and (= r (conj prefix-of 0 1 2)) (= @n @ref-n2-0)))
                  ;; 1 leading arg + infinite lazy
                  (let [[n s] (bounded-lazy 12) r (apply target 10 s)]
                    (and (= r (conj prefix-of 10 0 1)) (= @n @ref-n2-1)))
                  ;; 2 leading args + infinite lazy
                  (let [[n s] (bounded-lazy 12) r (apply target 10 20 s)]
                    (and (= r (conj prefix-of 10 20 0)) (= @n @ref-n2-2)))
                  ;; 4 leading args + infinite lazy
                  (let [[n s] (bounded-lazy 12) r (apply target 10 20 30 40 s)]
                    (and (= r (conj prefix-of 10 20 30)) (= @n @ref-n2-4)))
                  ;; 5 leading args + infinite lazy
                  (let [[n s] (bounded-lazy 12) r (apply target 10 20 30 40 50 s)]
                    (and (= r (conj prefix-of 10 20 30)) (= @n @ref-n2-5)))
                  ;; 20 leading args + infinite lazy
                  (let [[n s] (bounded-lazy 12)
                        r (apply target 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 s)]
                    (and (= r (conj prefix-of 0 1 2)) (= @n @ref-n2-20)))
                  ;; 21 leading args + infinite lazy
                  (let [[n s] (bounded-lazy 12)
                        r (apply target 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 s)]
                    (and (= r (conj prefix-of 0 1 2)) (= @n @ref-n2-21)))
                  ;; 25 leading args + infinite lazy
                  (let [[n s] (bounded-lazy 12)
                        r (apply target 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 s)]
                    (and (= r (conj prefix-of 0 1 2)) (= @n @ref-n2-25)))
                  ;; chunked infinite lazy (map identity (range))
                  (let [[n s] (bounded-chunked 40) r (apply target 10 20 s)]
                    (and (= r (conj prefix-of 10 20 0)) (= @n @ref-ch)))
                  ;; finite tails: vector, list, nil, JS array, finite lazy
                  (= (apply target 10 20 [30 40]) (conj prefix-of 10 20 30))
                  (= (apply target 10 20 '(30 40)) (conj prefix-of 10 20 30))
                  (= (apply target 10 20 '(30 40 50 60)) (conj prefix-of 10 20 30))
                  (= (apply target 10 20 nil) (conj prefix-of 10 20 nil))
                  (= (apply target 10 20 #js [30 40]) (conj prefix-of 10 20 30))
                  (= (apply target 10 20 30 40 nil) (conj prefix-of 10 20 30))
                  (= (apply target 10 20 30 40 [50]) (conj prefix-of 10 20 30))
                  (= (apply target 10 20 30 40 #js [50]) (conj prefix-of 10 20 30))
                  (= (apply target 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 nil)
                     (conj prefix-of 0 1 2))
                  (= (apply target 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 [21 22])
                     (conj prefix-of 0 1 2))
                  (let [[n s] (finite-lazy [30 40 50]) r (apply target 10 20 s)]
                    (and (= r (conj prefix-of 10 20 30)) (= @n @ref-n2-2)))
                  ;; throwing lazy seq past consumed prefix never throws
                  (let [[n s] (throwing-after @ref-n2-2) r (apply target 10 20 s)]
                    (and (= r (conj prefix-of 10 20 0)) (= @n @ref-n2-2)))))

              re0-ok (let [[n s] (bounded-lazy 12) r (apply reify-v0 s)]
                       (and (= r [:re0 nil 0]) (= @n @ref-n0)))
              deep-ok (and
                        (let [[n s] (bounded-lazy 12) r (apply reify-deep 1 2 s)]
                          (and (= r [:deep 1 2 3]) (= @n @ref-deep)))
                        (let [[n s] (bounded-lazy 12) r (apply dt-deep 1 2 s)]
                          (and (= r [:deep 1 2 3]) (= @n @ref-deep)))
                        (let [[n s] (throwing-after @ref-deep) r (apply reify-deep 1 2 s)]
                          (and (= r [:deep 1 2 3]) (= @n @ref-deep))))
              ign-ok (let [[n s] (bounded-lazy 12) r (apply reify-ign 9 s)]
                       (and (= r [:ign 9]) (= @n @ref-ign)))
              [ref-pm-v2 _] (let [[n s] (bounded-lazy 12)] [n (apply (with-meta (partial plain-v2 1) {:p 1}) 2 s)])
              [ref-mf-dt _] (let [[n s] (bounded-lazy 12)] [n (apply (with-meta (fn [& xs] (apply plain-v2 xs)) {:p 2}) 1 2 s)])
              mf-ok (and
                      (let [[n s] (bounded-lazy 12) r (apply mf-wrap-reify 2 s)]
                        (and (= r [:reify nil 1 2 0]) (= @n @ref-pm-v2)))
                      (let [[n s] (bounded-lazy 12) r (apply mf-wrap-dt 1 2 s)]
                        (and (= r [:dt true :dt 1 2 0]) (= @n @ref-mf-dt))))]
          (pr-str
            [(check-all-leadings reify-v2 [:reify nil])
             (check-all-leadings reify-v2-meta [:reify {:m :re}])
             (check-all-leadings v-reify [:reify nil])
             (check-all-leadings mv-reify [:reify nil])
             (check-all-leadings dt-v2 [:dt true :dt])
             (check-all-leadings v-dt [:dt true :dt])
             (check-all-leadings mv-dt [:dt true :dt])
             (check-all-leadings rec-v2 [:rec :rec :ok nil])
             (check-all-leadings rec-v2-meta [:rec :rec :ok {:m :rc}])
             (check-all-leadings v-rec [:rec :rec :ok nil])
             (check-all-leadings host-v2 [:host])
             (check-all-leadings v-host [:host])
             (check-all-leadings mv-host [:host])
             (check-all-leadings sp-obj [:sp])
             (check-all-leadings v-sp [:sp])
             (check-all-leadings mv-sp [:sp])
             (check-all-leadings sp-var [:sp-v])
             (check-all-leadings sp-mf [:sp-mf])
             re0-ok
             deep-ok
             ign-ok
             mf-ok]))"##),
        "\"[true true true true true true true true true true true true true true true true true true true true true true]\"\n"
    );
}

#[test]
fn overloaded_variadic_ifn_fixed_arities_arity_errors_and_lazy_tails_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try [:ok (f)] (catch :default e [:err (.-message e)])))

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

        ;; Fixed arity below AND above variadic minArity, plus gap below prefix
        (deftype DtOver [tag]
          IFn
          (-invoke [this a] [:one tag (.-tag this) a])
          (-invoke [this a b c] [:three tag (.-tag this) a b c])
          (-invoke [this a b & xs] [:var tag (.-tag this) a b (first xs)]))

        (defrecord RecOver [tag]
          IFn
          (-invoke [this a] [:one tag (:tag this) a])
          (-invoke [this a b c] [:three tag (:tag this) a b c])
          (-invoke [this a b & xs] [:var tag (:tag this) a b (first xs)]))

        (def reify-over
          (let [tag :re]
            (reify IFn
              (-invoke [this a] [:one tag (meta this) a])
              (-invoke [this a b c] [:three tag (meta this) a b c])
              (-invoke [this a b & xs] [:var tag (meta this) a b (first xs)]))))

        (def HostOver (js/eval "(class HostOver { constructor(tag) { this.tag = tag; } })"))
        (extend-type HostOver
          IFn
          (-invoke
            ([this a] [:one (.-tag this) a])
            ([this a b c] [:three (.-tag this) a b c])
            ([this a b & xs] [:var (.-tag this) a b (first xs)])))

        (def sp-over
          (specify! #js {:tag :sp}
            IFn
            (-invoke
              ([this a] [:one (.-tag this) a])
              ([this a b c] [:three (.-tag this) a b c])
              ([this a b & xs] [:var (.-tag this) a b (first xs)]))))

        ;; Gap at arity 1: fixed 0, variadic prefix 2
        (deftype DtGap [tag]
          IFn
          (-invoke [this] [:zero tag])
          (-invoke [this a b & xs] [:gap tag a b (first xs)]))

        ;; Fixed arity 1 above 0-prefix variadic
        (def reify-zv
          (reify IFn
            (-invoke [this a] [:one (meta this) a])
            (-invoke [this & xs] [:zv (meta this) (first xs)])))

        ;; Fixed arity 1 + variadic prefix 1 (same count as fixed!)
        (deftype DtSame [tag]
          IFn
          (-invoke [this a] [:fixed1 tag a])
          (-invoke [this a & xs] [:var1 tag a (first xs)]))

        ;; specify! fixed-only shadowing a variadic deftype prototype
        (def sp-shadow-fixed
          (specify! (DtOver. :proto)
            IFn
            (-invoke ([this a] [:shadow-1 (.-tag this) a]))))

        ;; specify! variadic shadowing a fixed-only deftype prototype
        (deftype DtFixedOnly [tag]
          IFn
          (-invoke [this a] [:fixed-only tag a]))
        (def sp-shadow-var
          (specify! (DtFixedOnly. :proto)
            IFn
            (-invoke ([this a & xs] [:shadow-var (.-tag this) a (first xs)]))))

        (def dt-over (DtOver. :dt))
        (let [rc (->RecOver :rc)
              ho (HostOver. :ho)
              gap (DtGap. :gp)
              same (DtSame. :sm)
              probe-over
              (fn [f tag-part]
                (let [fl (fn [xs] (second (finite-lazy xs)))]
                  (and
                    ;; 0 args -> Invalid arity: 0 (vector, nil, empty lazy)
                    (= (safe #(apply f [])) [:err "Invalid arity: 0"])
                    (= (safe #(apply f nil)) [:err "Invalid arity: 0"])
                    (= (safe #(apply f (fl []))) [:err "Invalid arity: 0"])
                    ;; 1 arg -> fixed 1 wins (vector, list, finite lazy)
                    (= (apply f [7]) (into [:one] (conj tag-part 7)))
                    (= (apply f '(7)) (into [:one] (conj tag-part 7)))
                    (= (apply f (fl [7])) (into [:one] (conj tag-part 7)))
                    ;; 2 args -> variadic with xs=nil (vector, finite lazy)
                    (= (apply f [7 8]) (into [:var] (conj tag-part 7 8 nil)))
                    (= (apply f (fl [7 8])) (into [:var] (conj tag-part 7 8 nil)))
                    ;; 3 args -> fixed 3 wins over variadic! (vector, list, finite lazy)
                    (= (apply f [7 8 9]) (into [:three] (conj tag-part 7 8 9)))
                    (= (apply f 7 (fl [8 9])) (into [:three] (conj tag-part 7 8 9)))
                    (= (apply f 7 8 (fl [9])) (into [:three] (conj tag-part 7 8 9)))
                    ;; 4+ args -> variadic with bounded lazy tail (infinite)
                    (let [[n s] (bounded-lazy 10) r (apply f 7 8 s)]
                      (and (= r (into [:var] (conj tag-part 7 8 0))) (< @n 6)))
                    (let [[n s] (bounded-lazy 10) r (apply f 7 8 9 10 s)]
                      (and (= r (into [:var] (conj tag-part 7 8 9))) (< @n 4)))
                    (let [[n s] (bounded-lazy 10) r (apply f s)]
                      (and (= r (into [:var] (conj tag-part 0 1 2))) (< @n 8))))))
              gap-ok (and
                       (= (apply gap (second (finite-lazy []))) [:zero :gp])
                       (= (safe #(apply gap (second (finite-lazy [1])))) [:err "Invalid arity: 1"])
                       (= (apply gap (second (finite-lazy [1 2]))) [:gap :gp 1 2 nil])
                       (let [[n s] (bounded-lazy 10) r (apply gap 1 2 s)]
                         (and (= r [:gap :gp 1 2 0]) (< @n 5))))
              zv-ok (and
                      (= (apply reify-zv (second (finite-lazy []))) [:zv nil nil])
                      (= (apply reify-zv (second (finite-lazy [5]))) [:one nil 5])
                      (let [[n s] (bounded-lazy 10) r (apply reify-zv s)]
                        (and (= r [:zv nil 0]) (< @n 5)))
                      (let [[n s] (bounded-lazy 10) r (apply (with-meta reify-zv {:z 1}) s)]
                        (and (= r [:zv {:z 1} 0]) (< @n 5))))
              same-ok (and
                        (= (safe #(apply same (second (finite-lazy [])))) [:err "Invalid arity: 0"])
                        (= (apply same (second (finite-lazy [9]))) [:fixed1 :sm 9])
                        (let [[n s] (bounded-lazy 10) r (apply same 9 s)]
                          (and (= r [:var1 :sm 9 0]) (< @n 5))))
              shadow-ok (and
                          (= (apply sp-shadow-fixed (second (finite-lazy [42]))) [:shadow-1 :proto 42])
                          (let [[n s] (bounded-lazy 10) r (apply sp-shadow-var 42 s)]
                            (and (= r [:shadow-var :proto 42 0]) (< @n 5))))]
          (pr-str
            [(probe-over dt-over [:dt :dt])
             (probe-over #'dt-over [:dt :dt])
             (probe-over rc [:rc :rc])
             (probe-over (with-meta rc {:m 1}) [:rc :rc])
             (probe-over reify-over [:re nil])
             (probe-over (with-meta reify-over {:m :re}) [:re {:m :re}])
             (probe-over ho [:ho])
             (probe-over sp-over [:sp])
             gap-ok
             zv-ok
             same-ok
             shadow-ok]))"##),
        "\"[true true true true true true true true true true true true]\"\n"
    );
}

#[test]
fn multifn_lazy_tails_dispatch_method_default_prefer_wrappers_and_override_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try [:ok (f)] (catch :default e [:err (.-message e)])))

        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        (defn throwing-after [k]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c k)
                             (throw (js/Error. (str "boom:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        (defn bounded-chunked [limit]
          (let [n (atom 0)]
            [n (map (fn [x]
                      (let [c (swap! n inc)]
                        (when (> c limit)
                          (throw (js/Error. (str "over-realized:" c))))
                        x))
                    (range))]))

        (defn finite-lazy [xs]
          (let [n (atom 0)
                step (fn step [s]
                       (lazy-seq
                         (when (seq s)
                           (swap! n inc)
                           (cons (first s) (step (rest s))))))]
            [n (step xs)]))

        (defn plain-v1 [a & xs] [a (first xs)])
        (defn plain-v2 [a b & xs] [a b (nth xs 2)])

        ;; 1. Basic variadic dispatch + variadic method + default method + fixed method
        (defmulti mm (fn [a & _] a))
        (defmethod mm :k [a & xs] [:k a (first xs)])
        (defmethod mm :deep [a b & xs] [:deep a b (nth xs 2)])
        (defmethod mm :fixed [a b] [:fixed a b])
        (defmethod mm :default [a & xs] [:default a (first xs)])

        ;; 2. Dispatch consumes 2nd element; method consumes 1st -> no double realization
        (defmulti mm-d2 (fn [a & xs] [a (second xs)]))
        (defmethod mm-d2 [:k 1] [a & xs] [:d2 a (first xs)])

        ;; 3. Hierarchy + prefer-method unaffected with lazy tails
        (def h (atom (-> (make-hierarchy) (derive :dog :pet) (derive :dog :mammal))))
        (defmulti mm-pref (fn [a & _] a) :hierarchy h)
        (defmethod mm-pref :pet [a & xs] [:pet a (first xs)])
        (defmethod mm-pref :mammal [a & xs] [:mammal a (first xs)])
        (prefer-method mm-pref :pet :mammal)

        ;; 4. Missing method fails without realizing infinite tail
        (defmulti mm-no-def (fn [a & _] a))
        (defmethod mm-no-def :ok [a & xs] [:ok a (first xs)])

        ;; 5. Custom variadic IFn as dispatch-fn and as method implementation
        (def reify-disp (reify IFn (-invoke [_ a & _] a)))
        (def reify-meth (reify IFn (-invoke [_ a & xs] [:re-meth a (first xs)])))
        (defmulti mm-reify reify-disp)
        (defmethod mm-reify :r [a & xs] (apply reify-meth a xs))
        (-add-method mm-reify :direct reify-meth)

        ;; 6. specify! on a MultiFn overrides MultiFn dispatch (both fixed and variadic)
        (defmulti mm-sp-base (fn [a & _] a))
        (defmethod mm-sp-base :k [a & xs] [:base a (first xs)])
        (def mm-sp-var
          (specify! (MultiFn. 'spv (fn [a & _] a) :default (atom (make-hierarchy)) (atom {}) (atom {}) (atom {}) (atom nil))
            IFn
            (-invoke ([this a & xs] [:sp-mm-var (.-name this) a (first xs)]))))
        (def mm-sp-fix
          (specify! (MultiFn. 'spf (fn [a & _] a) :default (atom (make-hierarchy)) (atom {}) (atom {}) (atom {}) (atom nil))
            IFn
            (-invoke ([this a] [:sp-mm-fix (.-name this) a]))))

        ;; 7. Wrappers: Var, MetaVar, partial+with-meta
        (def v-mm #'mm)
        (def mv-mm (with-meta #'mm {:m 1}))
        (def pm-mm (with-meta (partial mm :k) {:p 1}))

        (let [[ref1 _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v1 :k s)])
              [ref-deep _] (let [[n s] (bounded-lazy 12)] [n (apply plain-v2 :deep 1 s)])
              [ref-ch _] (let [[n s] (bounded-chunked 40)] [n (apply plain-v1 :k s)])

              ;; Leadings 0, 1, 2, 4, 5, 20, 21, 25 + tails vector/list/nil/array/finite/infinite
              leadings-ok
              (fn [target]
                (and
                  ;; 0 leading args (head is :k)
                  (let [[n s] (bounded-lazy 12)
                        s2 (cons :k s)
                        r (apply target s2)]
                    (and (= r [:k :k 0]) (< @n 5)))
                  ;; 1 leading arg
                  (let [[n s] (bounded-lazy 12) r (apply target :k s)]
                    (and (= r [:k :k 0]) (= @n @ref1)))
                  ;; 2 leading args
                  (let [[n s] (bounded-lazy 12) r (apply target :k 99 s)]
                    (and (= r [:k :k 99]) (< @n 4)))
                  ;; 4 leading args
                  (let [[n s] (bounded-lazy 12) r (apply target :k 1 2 3 s)]
                    (and (= r [:k :k 1]) (< @n 4)))
                  ;; 5 leading args
                  (let [[n s] (bounded-lazy 12) r (apply target :k 1 2 3 4 s)]
                    (and (= r [:k :k 1]) (< @n 4)))
                  ;; 20 leading args
                  (let [[n s] (bounded-lazy 12)
                        r (apply target :k 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 s)]
                    (and (= r [:k :k 1]) (< @n 4)))
                  ;; 21 leading args
                  (let [[n s] (bounded-lazy 12)
                        r (apply target :k 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 s)]
                    (and (= r [:k :k 1]) (< @n 4)))
                  ;; 25 leading args
                  (let [[n s] (bounded-lazy 12)
                        r (apply target :k 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 s)]
                    (and (= r [:k :k 1]) (< @n 4)))
                  ;; chunked infinite lazy
                  (let [[n s] (bounded-chunked 40) r (apply target :k s)]
                    (and (= r [:k :k 0]) (= @n @ref-ch)))
                  ;; finite tails
                  (= (apply target :k [10 20]) [:k :k 10])
                  (= (apply target :k '(10 20)) [:k :k 10])
                  (= (apply target :k '(10 20 30 40)) [:k :k 10])
                  (= (apply target :k nil) [:k :k nil])
                  (= (apply target :k #js [10 20]) [:k :k 10])
                  (= (apply target :k 10 20 30 40 nil) [:k :k 10])
                  (= (apply target :k 10 20 30 40 [50]) [:k :k 10])
                  (= (apply target :fixed (second (finite-lazy [77]))) [:fixed :fixed 77])
                  (= (apply target :default-key [10 20]) [:default :default-key 10])
                  (let [[n s] (bounded-lazy 12) r (apply target :other s)]
                    (and (= r [:default :other 0]) (= @n @ref1)))
                  ;; deep consumption matches plain fn
                  (let [[n s] (bounded-lazy 12) r (apply target :deep 1 s)]
                    (and (= r [:deep :deep 1 2]) (= @n @ref-deep)))
                  ;; throwing past consumed prefix
                  (let [[n s] (throwing-after @ref1) r (apply target :k s)]
                    (and (= r [:k :k 0]) (= @n @ref1)))))

              d2-ok (let [[n s] (bounded-lazy 12) r (apply mm-d2 :k s)]
                      (and (= r [:d2 :k 0]) (= @n 2)))
              pref-ok (let [[n s] (bounded-lazy 12) r (apply mm-pref :dog s)]
                        (and (= r [:pet :dog 0]) (= @n @ref1)))
              nodef-ok (let [[n s] (bounded-lazy 12)
                             res (safe #(apply mm-no-def :missing s))]
                         (and (= (first res) :err)
                              (.includes (second res) "No method in multimethod")
                              (= @n @ref1)))
              reify-mm-ok (and
                            (let [[n s] (bounded-lazy 12) r (apply mm-reify :r s)]
                              (and (= r [:re-meth :r 0]) (= @n @ref1)))
                            (let [[n s] (bounded-lazy 12) r (apply mm-reify :direct s)]
                              (and (= r [:re-meth :direct 0]) (= @n @ref1))))
              sp-mm-ok (and
                         (let [[n s] (bounded-lazy 12) r (apply mm-sp-var :k s)]
                           (and (= r [:sp-mm-var 'spv :k 0]) (= @n @ref1)))
                         (= (apply mm-sp-fix (second (finite-lazy [:x]))) [:sp-mm-fix 'spf :x]))
              [ref-pm _] (let [[n s] (bounded-lazy 12)] [n (apply (with-meta (partial plain-v1 :k) {:p 1}) s)])
              pm-ok (let [[n s] (bounded-lazy 12) r (apply pm-mm s)]
                      (and (= r [:k :k 0]) (= @n @ref-pm)))
              ;; Custom ISeqable -seq called once per apply on MultiFn
              once-ok (let [seq-calls (atom 0)
                            s (reify ISeqable (-seq [_] (swap! seq-calls inc) (list 10 20)))]
                        (and (= (apply mm :k s) [:k :k 10])
                             (= @seq-calls 1)))]
          (pr-str
            [(leadings-ok mm)
             (leadings-ok v-mm)
             (leadings-ok mv-mm)
             d2-ok
             pref-ok
             nodef-ok
             reify-mm-ok
             sp-mm-ok
             pm-ok
             once-ok]))"##),
        "\"[true true true true true true true true true true]\"\n"
    );
}

#[test]
fn falsy_returns_recur_nonseqable_and_extend_type_var_multifn_lazy_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try [:ok (f)] (catch :default e [:err (.-message e)])))

        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        ;; Falsy and nullish return values must not fall through to eager toArray
        (def reify-falsy
          (reify IFn
            (-invoke [_ k & _]
              (case k
                :false false
                :nil nil
                :zero 0
                :empty ""
                :undef js/undefined))))
        (defmulti mm-falsy (fn [k & _] k))
        (defmethod mm-falsy :false [_ & _] false)
        (defmethod mm-falsy :nil [_ & _] nil)
        (defmethod mm-falsy :zero [_ & _] 0)
        (defmethod mm-falsy :empty [_ & _] "")
        (defmethod mm-falsy :undef [_ & _] js/undefined)

        ;; loop/recur inside variadic deftype / defrecord / reify with lazy tail
        (deftype DtRecur [bias]
          IFn
          (-invoke [this steps & xs]
            (loop [s steps cur xs]
              (if (pos? s)
                (recur (dec s) (rest cur))
                [bias (.-bias this) (first cur)]))))
        (defrecord RecRecur [bias]
          IFn
          (-invoke [this steps & xs]
            (loop [s steps cur xs]
              (if (pos? s)
                (recur (dec s) (rest cur))
                [bias (:bias this) (first cur)]))))
        (def reify-recur
          (let [bias :rr]
            (reify IFn
              (-invoke [this steps & xs]
                (loop [s steps cur xs]
                  (if (pos? s)
                    (recur (dec s) (rest cur))
                    [bias (meta this) (first cur)]))))))

        ;; MultiFn with multi-arity dispatch fn + multi-arity method (fixed + variadic)
        (defmulti mm-multi
          (fn
            ([a] [:one a])
            ([a b & _] [:many a b])))
        (defmethod mm-multi [:one :x] [a] [:m1 a])
        (defmethod mm-multi [:many :x 1]
          ([a b] [:m2 a b])
          ([a b & xs] [:mv a b (first xs)]))

        ;; Non-seqable tail fails before dispatch-fn runs on MultiFn
        (def disp-calls (atom 0))
        (defmulti mm-nonseq (fn [& _] (swap! disp-calls inc) :k))
        (defmethod mm-nonseq :k [& _] :ok)

        ;; Variadic-only IFn with under-prefix finite lazy tail binds nil (not Invalid arity)
        (deftype DtVarOnly [tag]
          IFn
          (-invoke [this a b & xs] [tag (.-tag this) a b (nil? xs) (first xs)]))

        (let [dt-r (DtRecur. 10)
              rc-r (->RecRecur 20)
              re-r (with-meta reify-recur {:k 1})
              dt-vo (DtVarOnly. :vo)
              falsy-ok (every? true?
                         (for [target [reify-falsy mm-falsy]
                               [k exp] [[:false false] [:nil nil] [:zero 0] [:empty ""]]]
                           (let [[n s] (bounded-lazy 10)
                                 res (apply target k s)]
                             (and (= res exp) (< @n 5)))))
              undef-ok (and
                         (let [[n s] (bounded-lazy 10)
                               res (apply reify-falsy :undef s)]
                           (and (undefined? res) (< @n 5)))
                         (let [[n s] (bounded-lazy 10)
                               res (apply mm-falsy :undef s)]
                           (and (undefined? res) (< @n 5))))
              recur-ok (and
                         (let [[n s] (bounded-lazy 10) r (apply dt-r 3 s)]
                           (and (= r [10 10 3]) (< @n 6)))
                         (let [[n s] (bounded-lazy 10) r (apply rc-r 3 s)]
                           (and (= r [20 20 3]) (< @n 6)))
                         (let [[n s] (bounded-lazy 10) r (apply re-r 3 s)]
                           (and (= r [:rr {:k 1} 3]) (< @n 6))))
              mm-multi-ok (and
                            (= (apply mm-multi (lazy-seq [:x])) [:m1 :x])
                            (= (apply mm-multi :x (lazy-seq [1])) [:m2 :x 1])
                            (let [[n s] (bounded-lazy 10) r (apply mm-multi :x 1 s)]
                              (and (= r [:mv :x 1 0]) (< @n 5))))
              nonseq-ok (let [r (safe #(apply mm-nonseq 42))]
                          (and (= r [:err "42 is not ISeqable"])
                               (= @disp-calls 0)))
              varonly-ok (and
                           (= (apply dt-vo (lazy-seq nil)) [:vo :vo nil nil true nil])
                           (= (apply dt-vo (lazy-seq [7])) [:vo :vo 7 nil true nil])
                           (= (apply dt-vo (lazy-seq [7 8])) [:vo :vo 7 8 true nil])
                           (let [[n s] (bounded-lazy 10) r (apply dt-vo 7 8 s)]
                             (and (= r [:vo :vo 7 8 false 0]) (< @n 5))))]
          (pr-str [falsy-ok undef-ok recur-ok mm-multi-ok nonseq-ok varonly-ok]))"##),
        "\"[true true true true true true]\"\n"
    );
}

#[test]
fn extend_type_var_and_multifn_variadic_ifn_lazy_at_every_level() {
    assert_eq!(
        run(r##"
        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        (defn base [a & xs] [:base a (first xs)])
        (extend-type Var
          IFn
          (-invoke
            ([this a] [:ext-var-1 a])
            ([this a & xs] [:ext-var-v a (first xs)])))

        (defmulti mm (fn [a & _] a))
        (defmethod mm :k [a & xs] [:mm a (first xs)])
        (extend-type MultiFn
          IFn
          (-invoke
            ([this a] [:ext-mm-1 (.-name this) a])
            ([this a & xs] [:ext-mm-v (.-name this) a (first xs)])))

        (let [hv #'base
              [n1 s1] (bounded-lazy 10)
              r1 (apply hv 1 s1)
              [n2 s2] (bounded-lazy 10)
              r2 (apply mm :k s2)]
          (pr-str
            [(= (apply hv (lazy-seq [9])) [:ext-var-1 9])
             (= r1 [:ext-var-v 1 0])
             (< @n1 5)
             (= (apply mm (lazy-seq [:k])) [:ext-mm-1 'cljs.user/mm :k])
             (= r2 [:ext-mm-v 'cljs.user/mm :k 0])
             (< @n2 5)]))
        "##),
        "\"[true true true true true true]\"\n"
    );
}

#[test]
fn own_keys_receiver_infinite_seqs_and_multifn_cache_invalidation_at_every_level() {
    assert_eq!(
        run(r##"
        ;; 1. Own keys of variadic reify, defrecord, and specify! must not gain lazy$ / applyLazy
        (defrecord OwnRec [x]
          IFn
          (-invoke [this a & xs] [x a (first xs)]))
        (def own-rec (->OwnRec 1))
        (def own-rei (reify IFn (-invoke [this a & xs] [a (first xs)])))
        (def own-sp (specify! #js {:v 1} IFn (-invoke ([this a & xs] [(.-v this) a (first xs)]))))
        (defn no-apply-lazy-own? [obj]
          (not (some #(or (.includes % "applyLazy") (.startsWith % "lazy$"))
                     (array-seq (js/Object.getOwnPropertyNames obj)))))

        (def own-keys-ok
          (and
            (no-apply-lazy-own? own-rec)
            (no-apply-lazy-own? (js/Object.getPrototypeOf own-rec))
            (no-apply-lazy-own? own-rei)
            (no-apply-lazy-own? (js/Object.getPrototypeOf own-rei))
            (no-apply-lazy-own? own-sp)
            (= (set (array-seq (js/Object.keys own-sp))) #{"v" "cljs$core$IFn$_invoke$arity$3"})
            (= (set (filter #(not (.startsWith % "cljs$core$IFn$$"))
                            (array-seq (js/Object.getOwnPropertyNames own-sp))))
               #{"v" "call" "apply" "cljs$core$IFn$_invoke$arity$3"})))

        ;; 2. Receiver (this-as / this) matches target identically on every lazy path
        (def recv-log (atom nil))
        (def r-recv
          (reify IFn
            (-invoke [this a & xs]
              (this-as me
                (reset! recv-log [me this])
                [a (first xs)]))))
        (deftype DtRecv [tag]
          IFn
          (-invoke [this a & xs]
            (this-as me
              (reset! recv-log [me this])
              [tag a (first xs)])))
        (def dt-recv (DtRecv. :d))
        (defrecord RecRecv [tag]
          IFn
          (-invoke [this a & xs]
            (this-as me
              (reset! recv-log [me this])
              [tag a (first xs)])))
        (def rec-recv (->RecRecv :r))
        (def HostRecv (js/eval "(class HostRecv { constructor(tag) { this.tag = tag; } })"))
        (extend-type HostRecv
          IFn
          (-invoke ([this a & xs]
                    (this-as me
                      (reset! recv-log [me this])
                      [(.-tag this) a (first xs)]))))
        (def host-recv (HostRecv. :h))
        (def sp-recv
          (specify! #js {:tag :s}
            IFn
            (-invoke ([this a & xs]
                      (this-as me
                        (reset! recv-log [me this])
                        [(.-tag this) a (first xs)])))))
        (defn boom-tail []
          (lazy-seq (throw (js/Error. "over-realized"))))
        (defn bounded-range []
          (concat (range 0 5) (boom-tail)))
        (defn bounded-chunked-range []
          (map (fn [x] (when (>= x 40) (throw (js/Error. "over-realized"))) x) (range)))
        (defn bounded-repeat [v]
          (concat (repeat 5 v) (boom-tail)))
        (defn bounded-cycle [a b]
          (cycle (cons a (cons b (cons a (cons b (boom-tail)))))))
        (defn bounded-iterate [f start limit]
          (iterate (fn [x] (when (>= x limit) (throw (js/Error. "over-realized"))) (f x)) start))

        (defn check-recv [target expected]
          (reset! recv-log nil)
          (let [res (apply target :k (bounded-range))
                [me th] @recv-log]
            (and (= res expected)
                 (identical? me target)
                 (identical? th target))))
        (def recv-ok
          (and
            (check-recv r-recv [:k 0])
            (check-recv dt-recv [:d :k 0])
            (check-recv rec-recv [:r :k 0])
            (check-recv host-recv [:h :k 0])
            (check-recv sp-recv [:s :k 0])
            ;; Through held Var and MetaFn wrappers
            (do (reset! recv-log nil)
                (and (= (apply #'dt-recv :k (bounded-range)) [:d :k 0])
                     (identical? (first @recv-log) dt-recv)
                     (identical? (second @recv-log) dt-recv)))
            (do (reset! recv-log nil)
                (and (= (apply (with-meta #'rec-recv {:m 1}) :k (bounded-range)) [:r :k 0])
                     (identical? (first @recv-log) rec-recv)
                     (identical? (second @recv-log) rec-recv)))))

        ;; 3. MultiFn with variadic dispatch fn and variadic method on bounded
        ;; Range, Repeat, Cycle, and Iterate tails that throw if over-realized
        (defmulti mm-inf (fn [k & _] k))
        (defmethod mm-inf :k [k & xs] [k (vec (take 3 xs))])
        (def inf-ok
          (and
            (= (apply mm-inf :k (bounded-range)) [:k [0 1 2]])
            (= (apply mm-inf :k (bounded-chunked-range)) [:k [0 1 2]])
            (= (apply mm-inf :k (bounded-repeat :x)) [:k [:x :x :x]])
            (= (apply mm-inf :k (bounded-cycle 10 20)) [:k [10 20 10]])
            (= (apply mm-inf :k (bounded-iterate inc 100 105)) [:k [100 101 102]])
            ;; Also with 0 leading args where dispatch key is the head of the bounded tail
            (= (apply mm-inf (cons :k (bounded-range))) [:k [0 1 2]])
            (= (apply mm-inf (cons :k (bounded-chunked-range))) [:k [0 1 2]])
            (= (apply mm-inf (cons :k (bounded-repeat :y))) [:k [:y :y :y]])
            (= (apply mm-inf (cons :k (bounded-cycle 7 8))) [:k [7 8 7]])
            (= (apply mm-inf (cons :k (bounded-iterate #(+ % 5) 10 35))) [:k [10 15 20]])))

        ;; Fixed-dispatch MultiFn with finite lazy tail works cleanly
        (defmulti mm-fix (fn [k a b] k))
        (defmethod mm-fix :k [_ a b] (+ a b))
        (def mm-fix-ok (= (apply mm-fix (map identity [:k 3 4])) 7))

        ;; 4. Multimethod cache invalidation after defmethod / derive / remove-method / prefer-method
        ;; following an apply dispatch with a bounded lazy tail
        (def inv-h (atom (make-hierarchy)))
        (defmulti mm-inv (fn [k & _] k) :hierarchy inv-h)
        (defmethod mm-inv :default [k & xs] [:default k (first xs)])
        (defmethod mm-inv :parent-a [k & xs] [:a1 k (first xs)])

        (let [r0 (apply mm-inv :parent-a (bounded-range))
              r1 (apply mm-inv :child (bounded-repeat :z))
              ;; defmethod replacement after apply
              _ (defmethod mm-inv :parent-a [k & xs] [:a2 k (first xs)])
              r2 (apply mm-inv :parent-a (bounded-range))
              ;; derive after apply
              _ (swap! inv-h derive :child :parent-a)
              r3 (apply mm-inv :child (bounded-repeat :z))
              ;; prefer-method after apply + ambiguous derive
              _ (defmethod mm-inv :parent-b [k & xs] [:b1 k (first xs)])
              _ (swap! inv-h derive :child :parent-b)
              _ (prefer-method mm-inv :parent-b :parent-a)
              r4 (apply mm-inv :child (bounded-cycle 42 99))
              ;; remove-method after apply
              _ (remove-method mm-inv :parent-b)
              r5 (apply mm-inv :child (bounded-iterate inc 5 10))
              _ (remove-method mm-inv :parent-a)
              r6 (apply mm-inv :child (bounded-range))]
          (pr-str
            [own-keys-ok
             recv-ok
             inf-ok
             mm-fix-ok
             (= r0 [:a1 :parent-a 0])
             (= r1 [:default :child :z])
             (= r2 [:a2 :parent-a 0])
             (= r3 [:a2 :child :z])
             (= r4 [:b1 :child 42])
             (= r5 [:a2 :child 5])
             (= r6 [:default :child 0])]))
        "##),
        "\"[true true true true true true true true true true true]\"\n"
    );
}
