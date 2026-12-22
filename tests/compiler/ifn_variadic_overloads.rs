//! Receiver preservation and arity error checks for IFn implementations with
//! fixed and variadic `-invoke` arities across `none`, `prepare`, and
//! `advanced` (light-cljs-1229).

fn run(source: &str) -> String {
    super::optimization::json_at_every_level(source)
}

#[test]
fn overloaded_variadic_ifn_preserves_receiver_and_arity_errors_at_every_level() {
    assert_eq!(
        run(r##"
        (defn plain-multi ([x] [:one x]) ([x y] [:two x y]))
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))
        (defn lazy-range [start end] (map identity (range start end)))
        (deftype DOver [tag]
          IFn
          (-invoke [this x] [:one tag (identical? this this) x])
          (-invoke [this x & xs] [:over tag (identical? this this) x (count xs) (last xs)]))
        (deftype DGap [tag]
          IFn
          (-invoke [_] [:zero tag])
          (-invoke [_ x y & xs] [:gap tag x y (vec xs)]))
        (deftype DZeroVar [tag]
          IFn
          (-invoke [_ x] [:one tag x])
          (-invoke [_ & xs] [:zv tag (vec xs)]))
        (deftype DMut [^:mutable n]
          IFn
          (-invoke [_] n)
          (-invoke [_ x & xs] (set! n (+ n x (count xs))) n))
        (defrecord ROver [tag]
          IFn
          (-invoke [this x] [:one tag (:tag this) (:extra this) x])
          (-invoke [this x & xs] [:over tag (:tag this) (:extra this) x (count xs) (last xs)]))
        (def dt-over (DOver. :do))
        (def dt-gap (DGap. :dg))
        (def dt-zv (DZeroVar. :dz))
        (def dt-mut (DMut. 10))
        (def rec-over (assoc (->ROver :ro) :extra :ex))
        (def rec-meta (with-meta rec-over {:m :rec}))
        (def reify-over
          (let [tag :re]
            (reify IFn
              (-invoke [this x] [:one tag (meta this) x])
              (-invoke [this x & xs] [:over tag (meta this) x (count xs) (last xs)]))))
        (def reify-meta (with-meta reify-over {:m :reify}))
        (let [plain-err-0 (safe #(plain-multi))
              plain-err-3 (safe #(plain-multi 1 2 3))
              probe-over (fn [f]
                           [(safe #(f))
                            (f 1)
                            (f 1 2)
                            (f 1 2 3)
                            (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
                            (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
                            (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22)
                            (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25)
                            (safe #(apply f []))
                            (apply f [1])
                            (apply f [1 2])
                            (apply f [1 2 3])
                            (apply f (range 1 21))
                            (apply f (range 1 22))
                            (apply f (range 1 26))
                            (apply f (lazy-range 1 26))])
              exp-dt [plain-err-0
                      [:one :do true 1]
                      [:over :do true 1 1 2]
                      [:over :do true 1 2 3]
                      [:over :do true 1 19 20]
                      [:over :do true 1 20 21]
                      [:over :do true 1 21 22]
                      [:over :do true 1 24 25]
                      plain-err-0
                      [:one :do true 1]
                      [:over :do true 1 1 2]
                      [:over :do true 1 2 3]
                      [:over :do true 1 19 20]
                      [:over :do true 1 20 21]
                      [:over :do true 1 24 25]
                      [:over :do true 1 24 25]]
              exp-rec [plain-err-0
                       [:one :ro :ro :ex 1]
                       [:over :ro :ro :ex 1 1 2]
                       [:over :ro :ro :ex 1 2 3]
                       [:over :ro :ro :ex 1 19 20]
                       [:over :ro :ro :ex 1 20 21]
                       [:over :ro :ro :ex 1 21 22]
                       [:over :ro :ro :ex 1 24 25]
                       plain-err-0
                       [:one :ro :ro :ex 1]
                       [:over :ro :ro :ex 1 1 2]
                       [:over :ro :ro :ex 1 2 3]
                       [:over :ro :ro :ex 1 19 20]
                       [:over :ro :ro :ex 1 20 21]
                       [:over :ro :ro :ex 1 24 25]
                       [:over :ro :ro :ex 1 24 25]]
              exp-reify (fn [m]
                          [plain-err-0
                           [:one :re m 1]
                           [:over :re m 1 1 2]
                           [:over :re m 1 2 3]
                           [:over :re m 1 19 20]
                           [:over :re m 1 20 21]
                           [:over :re m 1 21 22]
                           [:over :re m 1 24 25]
                           plain-err-0
                           [:one :re m 1]
                           [:over :re m 1 1 2]
                           [:over :re m 1 2 3]
                           [:over :re m 1 19 20]
                           [:over :re m 1 20 21]
                           [:over :re m 1 24 25]
                           [:over :re m 1 24 25]])
              probe-gap (fn [f]
                          [(f)
                           (safe #(f 1))
                           (f 1 2)
                           (f 1 2 3)
                           (apply f [])
                           (safe #(apply f [1]))
                           (apply f [1 2])
                           (apply f [1 2 3])
                           (apply f [1 2 3 4])])
              exp-gap [[:zero :dg] [:err "Invalid arity: 1"] [:gap :dg 1 2 []] [:gap :dg 1 2 [3]]
                       [:zero :dg] [:err "Invalid arity: 1"] [:gap :dg 1 2 []] [:gap :dg 1 2 [3]] [:gap :dg 1 2 [3 4]]]
              probe-zv (fn [f]
                         [(f) (f 1) (f 1 2) (apply f []) (apply f [1]) (apply f [1 2])])
              exp-zv [[:zv :dz []] [:one :dz 1] [:zv :dz [1 2]]
                      [:zv :dz []] [:one :dz 1] [:zv :dz [1 2]]]]
          (pr-str
            [plain-err-0
             plain-err-3
             (= exp-dt (probe-over dt-over) (probe-over #'dt-over))
             (= exp-rec (probe-over rec-over) (probe-over rec-meta) (probe-over #'rec-over))
             (= (exp-reify nil) (probe-over reify-over) (probe-over #'reify-over))
             (= (exp-reify {:m :reify}) (probe-over reify-meta) (probe-over #'reify-meta))
             (= exp-gap (probe-gap dt-gap) (probe-gap #'dt-gap))
             (= exp-zv (probe-zv dt-zv) (probe-zv #'dt-zv))
             [(dt-mut) (dt-mut 5 1 2) (dt-mut)]]))"##),
        "\"[[:err \\\"Invalid arity: 0\\\"] [:err \\\"Invalid arity: 3\\\"] true true true true true true [10 17 17]]\"\n"
    );
}

#[test]
fn specify_extend_type_and_variadic_only_ifn_preserve_receiver_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))
        (defn lazy-range [start end] (map identity (range start end)))
        (deftype ExtOver [tag])
        (extend-type ExtOver
          IFn
          (-invoke
            ([this x] [:one (.-tag this) x])
            ([this x & xs] [:over (.-tag this) x (count xs) (last xs)])))
        (deftype ExtVarOnly [tag])
        (extend-type ExtVarOnly
          IFn
          (-invoke
            ([this x & xs] [:var (.-tag this) x (count xs) (last xs)])))
        (deftype DVarOnly [tag]
          IFn
          (-invoke [this x & xs] [tag (identical? this this) x (nil? xs) (count xs) (last xs)]))
        (defrecord RVarOnly [tag]
          IFn
          (-invoke [this x & xs] [tag (:tag this) x (nil? xs) (count xs) (last xs)]))
        (deftype DFixedSingle [tag]
          IFn
          (-invoke [_ x] [tag x]))
        (deftype DFixedMulti [tag]
          IFn
          (-invoke [_ x] [:one tag x])
          (-invoke [_ x y] [:two tag x y]))
        (def sp-over
          (specify! #js {:tag :sp-over}
            IFn
            (-invoke
              ([this x] [:one (.-tag this) x])
              ([this x & xs] [:over (.-tag this) x (count xs) (last xs)]))))
        (def sp-var-only
          (specify! #js {:tag :sp-var}
            IFn
            (-invoke
              ([this x & xs] [:var (.-tag this) x (count xs) (last xs)]))))
        (defn base-fn [& xs] [:base (count xs)])
        (def sp-meta-reify
          (specify! (with-meta (reify IFn (-invoke [_ x] [:orig x])) {:tag :sp-reify})
            IFn
            (-invoke
              ([this x] [:one (:tag (meta this)) x])
              ([this x & xs] [:over (:tag (meta this)) x (count xs) (last xs)]))))
        (def sp-meta-fn
          (specify! (with-meta base-fn {:tag :sp-mf})
            IFn
            (-invoke
              ([this x] [:one (:tag (meta this)) x])
              ([this x & xs] [:over (:tag (meta this)) x (count xs) (last xs)]))))
        (def sp-meta-var
          (specify! (with-meta #'base-fn {:tag :sp-v})
            IFn
            (-invoke
              ([this x] [:one (:tag (meta this)) x])
              ([this x & xs] [:over (:tag (meta this)) x (count xs) (last xs)]))))
        (def ext-over (ExtOver. :eo))
        (def ext-var (ExtVarOnly. :ev))
        (def dt-var-only (DVarOnly. :dv))
        (def rec-var-only (->RVarOnly :rv))
        (def reify-var-only
          (let [tag :re-v]
            (reify IFn
              (-invoke [this x & xs] [tag (meta this) x (nil? xs) (count xs) (last xs)]))))
        (def dt-single (DFixedSingle. :fs))
        (def dt-multi (DFixedMulti. :fm))
        (let [probe-over (fn [f]
                           [(safe #(f))
                            (f 1)
                            (f 1 2)
                            (f 1 2 3)
                            (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
                            (safe #(apply f []))
                            (apply f [1])
                            (apply f [1 2])
                            (apply f [1 2 3])
                            (apply f (range 1 26))
                            (apply f (lazy-range 1 26))])
              exp-over (fn [tag]
                         [[:err "Invalid arity: 0"]
                          [:one tag 1]
                          [:over tag 1 1 2]
                          [:over tag 1 2 3]
                          [:over tag 1 20 21]
                          [:err "Invalid arity: 0"]
                          [:one tag 1]
                          [:over tag 1 1 2]
                          [:over tag 1 2 3]
                          [:over tag 1 24 25]
                          [:over tag 1 24 25]])
              probe-sp-var (fn [f]
                             [(f)
                              (f 1)
                              (f 1 2)
                              (f 1 2 3)
                              (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)
                              (apply f [1 2])
                              (apply f [1 2 3])
                              (apply f (range 1 26))
                              (apply f (lazy-range 1 26))])
              exp-sp-var (fn [tag]
                           [[:var tag nil 0 nil]
                            [:var tag 1 0 nil]
                            [:var tag 1 1 2]
                            [:var tag 1 2 3]
                            [:var tag 1 20 21]
                            [:var tag 1 1 2]
                            [:var tag 1 2 3]
                            [:var tag 1 24 25]
                            [:var tag 1 24 25]])]
          (pr-str
            [(= (exp-over :sp-over) (probe-over sp-over) (probe-over #'sp-over))
             (= (exp-over :sp-reify) (probe-over sp-meta-reify) (probe-over #'sp-meta-reify))
             (= (exp-over :sp-mf) (probe-over sp-meta-fn) (probe-over #'sp-meta-fn))
             (= (exp-over :sp-v) (probe-over sp-meta-var) (probe-over #'sp-meta-var))
             (= (exp-over :eo) (probe-over ext-over) (probe-over #'ext-over))
             (= (exp-sp-var :sp-var) (probe-sp-var sp-var-only) (probe-sp-var #'sp-var-only))
             (= (exp-sp-var :ev) (probe-sp-var ext-var) (probe-sp-var #'ext-var))
             [(dt-var-only) (dt-var-only 1) (dt-var-only 1 2 3) (apply dt-var-only (range 1 26))]
             [(rec-var-only) (rec-var-only 1) (apply rec-var-only (lazy-range 1 26))]
             [(reify-var-only) ((with-meta reify-var-only {:k 1}) 1 2)]
             [(dt-single) (dt-single 7) (safe #(dt-multi)) (dt-multi 1) (dt-multi 1 2) (safe #(dt-multi 1 2 3))]]))"##),
        "\"[true true true true true true true [[:dv true nil true 0 nil] [:dv true 1 true 0 nil] [:dv true 1 false 2 3] [:dv true 1 false 24 25]] [[:rv :rv nil true 0 nil] [:rv :rv 1 true 0 nil] [:rv :rv 1 false 24 25]] [[:re-v nil nil true 0 nil] [:re-v {:k 1} 1 false 1 2]] [[:fs nil] [:fs 7] [:err \\\"Invalid arity: 0\\\"] [:one :fm 1] [:two :fm 1 2] [:err \\\"Invalid arity: 3\\\"]]]\"\n"
    );
}
