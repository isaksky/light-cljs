//! Direct `(-invoke x ...)` protocol calls match ordinary `(x ...)` calls
//! across `none`, `prepare`, and `advanced` for every callable representation
//! and arity 0..25 (light-cljs-1233).

fn run(source: &str) -> String {
    super::optimization::json_at_every_level(source)
}

#[test]
fn protocol_invoke_matches_call_for_deftype_defrecord_reify_and_specify_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))
        (defn invoke-probe [f]
          [(safe #(-invoke f))
           (safe #(-invoke f 1))
           (safe #(-invoke f 1 2))
           (safe #(-invoke f 1 2 3))
           (safe #(-invoke f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20))
           (safe #(-invoke f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
           (safe #(-invoke f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22))
           (safe #(-invoke f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
           (safe #(apply -invoke f []))
           (safe #(apply -invoke f [1]))
           (safe #(apply -invoke f [1 2]))
           (safe #(apply -invoke f [1 2 3]))
           (safe #(apply -invoke f (range 1 21)))
           (safe #(apply -invoke f (range 1 22)))
           (safe #(apply -invoke f (range 1 23)))
           (safe #(apply -invoke f (range 1 26)))])
        (defn call-probe [f]
          [(safe #(f))
           (safe #(f 1))
           (safe #(f 1 2))
           (safe #(f 1 2 3))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
           (safe #(f))
           (safe #(f 1))
           (safe #(f 1 2))
           (safe #(f 1 2 3))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))])
        (defn matches? [f] (= (call-probe f) (invoke-probe f)))

        ;; deftype: fixed single, fixed multi, variadic-only, overloaded, gap, 0-prefix, mutable
        (deftype D1 [x]
          IFn
          (-invoke [this a] [(identical? this this) x a]))
        (deftype D2 [x]
          IFn
          (-invoke [_ a] [:one x a])
          (-invoke [_ a b] [:two x a b]))
        (deftype DVar [tag]
          IFn
          (-invoke [this x & xs] [:dv tag (identical? this this) x (count xs) (last xs)]))
        (deftype DOver [tag]
          IFn
          (-invoke [_ x] [:one tag x])
          (-invoke [_ x & xs] [:over tag x (count xs) (last xs)]))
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

        ;; defrecord: fixed multi, variadic-only, overloaded, with-meta
        (defrecord RFixed [tag]
          IFn
          (-invoke [this a] [:r1 tag (:extra this) a])
          (-invoke [this a b] [:r2 tag (:extra this) a b]))
        (defrecord RVar [tag]
          IFn
          (-invoke [this x & xs] [:rv tag (:tag this) x (count xs) (last xs)]))
        (defrecord ROver [tag]
          IFn
          (-invoke [this x] [:ro1 tag (meta this) x])
          (-invoke [this x & xs] [:roV tag (meta this) x (count xs) (last xs)]))

        ;; reify: fixed multi, variadic-only, overloaded, with-meta
        (def reify-fixed
          (reify IFn
            (-invoke [this a] [:rf1 (meta this) a])
            (-invoke [this a b] [:rf2 (meta this) a b])))
        (def reify-var
          (reify IFn
            (-invoke [this x & xs] [:rv (meta this) x (count xs) (last xs)])))
        (def reify-over
          (with-meta
            (reify IFn
              (-invoke [this x] [:ro1 (meta this) x])
              (-invoke [this x & xs] [:roV (meta this) x (count xs) (last xs)]))
            {:m :reify}))

        ;; specify! on plain JS object: fixed, variadic-only, overloaded
        (def sp-obj-fixed
          (specify! #js {:k :sof}
            IFn
            (-invoke
              ([this a] [:sof1 (.-k this) a])
              ([this a b] [:sof2 (.-k this) a b]))))
        (def sp-obj-var
          (specify! #js {:k :sov}
            IFn
            (-invoke
              ([this x & xs] [:sov (.-k this) x (count xs) (last xs)]))))
        (def sp-obj-over
          (specify! #js {:k :soo}
            IFn
            (-invoke
              ([this x] [:soo1 (.-k this) x])
              ([this x & xs] [:sooV (.-k this) x (count xs) (last xs)]))))

        ;; specify! on plain function and on function with metadata (MetaFn)
        (def sp-fn-var
          (specify! (fn [& xs] xs)
            IFn
            (-invoke
              ([this x & xs] [:sp-fn (identical? this sp-fn-var) x (vec xs)]))))
        (def sp-fn-over
          (specify! (fn [& xs] xs)
            IFn
            (-invoke
              ([this x] [:sp-fn1 (identical? this sp-fn-over) x])
              ([this x & xs] [:sp-fnV (identical? this sp-fn-over) x (count xs) (last xs)]))))
        (def sp-mf-fixed
          (specify! (with-meta (fn [& xs] xs) {:m :smff})
            IFn
            (-invoke
              ([this a] [:smff1 (:m (meta this)) a])
              ([this a b] [:smff2 (:m (meta this)) a b]))))
        (def sp-mf-var
          (specify! (with-meta (fn [& xs] xs) {:m :smfv})
            IFn
            (-invoke
              ([this x & xs] [:smfv (identical? this sp-mf-var) (:m (meta this)) x (count xs) (last xs)]))))
        (def sp-mf-over
          (specify! (with-meta (fn [& xs] xs) {:m :smfo})
            IFn
            (-invoke
              ([this x] [:smfo1 (:m (meta this)) x])
              ([this x & xs] [:smfoV (:m (meta this)) x (count xs) (last xs)]))))

        ;; specify! on Var
        (defn base-fn [& xs] [:base (vec xs)])
        (def sp-var-over
          (specify! (with-meta #'base-fn {:m :svo})
            IFn
            (-invoke
              ([this x] [:svo1 (:m (meta this)) x])
              ([this x & xs] [:svoV (:m (meta this)) x (count xs) (last xs)]))))

        (let [d1 (D1. 1)
              d2 (D2. 1)
              dv (DVar. :dv)
              do-inst (DOver. :do)
              dg (DGap. :dg)
              dz (DZeroVar. :dz)
              dm (DMut. 10)
              rf (assoc (->RFixed :rf) :extra :ex)
              rv (->RVar :rv)
              ro (with-meta (->ROver :ro) {:m :rec})]
          (pr-str
            [(-invoke d1 5)
             (-invoke d2 5)
             (-invoke do-inst 1 2)
             (-invoke do-inst 1 2 3)
             (-invoke sp-fn-var 1 2)
             (-invoke sp-fn-var 1 2 3)
             (matches? d1)
             (matches? d2)
             (matches? dv)
             (matches? do-inst)
             (matches? dg)
             (matches? dz)
             [(-invoke dm) (-invoke dm 5 1 2) (-invoke dm)]
             (matches? rf)
             (matches? rv)
             (matches? ro)
             (matches? reify-fixed)
             (matches? (with-meta reify-fixed {:m :rf}))
             (matches? reify-var)
             (matches? reify-over)
             (matches? sp-obj-fixed)
             (matches? sp-obj-var)
             (matches? sp-obj-over)
             (matches? sp-fn-var)
             (matches? sp-fn-over)
             (matches? sp-mf-fixed)
             (matches? sp-mf-var)
             (matches? sp-mf-over)
             (matches? sp-var-over)]))"##),
        "\"[[true 1 5] [:one 1 5] [:over :do 1 1 2] [:over :do 1 2 3] [:sp-fn true 1 [2]] [:sp-fn true 1 [2 3]] true true true true true true [10 17 17] true true true true true true true true true true true true true true true true]\"\n"
    );
}

#[test]
fn protocol_invoke_matches_call_for_builtins_var_metafn_and_extend_type_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))
        (defn invoke-probe [f]
          [(safe #(-invoke f))
           (safe #(-invoke f {:a 1 :b 2}))
           (safe #(-invoke f {:b 2} :nf))
           (safe #(-invoke f 1 2 3))
           (safe #(-invoke f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20))
           (safe #(-invoke f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
           (safe #(-invoke f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22))
           (safe #(-invoke f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
           (safe #(apply -invoke f (range 1 26)))])
        (defn call-probe [f]
          [(safe #(f))
           (safe #(f {:a 1 :b 2}))
           (safe #(f {:b 2} :nf))
           (safe #(f 1 2 3))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))
           (safe #(f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))])
        (defn matches? [f] (= (call-probe f) (invoke-probe f)))

        (defn many [& xs] [(count xs) (first xs) (last xs)])
        (defn mfixed ([a] [:f1 a]) ([a b] [:f2 a b]))
        (def mf-var (with-meta many {:m :v}))
        (def mf-fixed (with-meta mfixed {:m :f}))
        (def hm (into (hash-map) (for [i (range 20)] [i (* i 10)])))
        (def sm (sorted-map :a 1 :b 2))
        (def hs #{:a :b})
        (def ss (sorted-set :a :b))
        (def v [10 20 30])
        (def sv (subvec [0 10 20 30] 1))
        (def me (first {:a 1}))
        (defmulti mm (fn [k & _] k))
        (defmethod mm :k [_ & xs] [:mm (count xs) (first xs) (last xs)])

        ;; extend-type on built-in classes: Atom (overloaded), js/Date (fixed multi)
        (extend-type Atom
          IFn
          (-invoke
            ([a x] [:atom1 @a x])
            ([a x & xs] [:atomV @a x (count xs) (last xs)])))
        (extend-type js/Date
          IFn
          (-invoke
            ([d] [:date0 (.getTime d)])
            ([d x] [:date1 (.getTime d) x])))

        ;; extend-type on host built-in types: number (overloaded), string (variadic-only), array (fixed multi)
        (extend-type number
          IFn
          (-invoke
            ([n x] [:num1 n x])
            ([n x & xs] [:numV n x (count xs) (last xs)])))
        (extend-type string
          IFn
          (-invoke
            ([s & xs] [:str s (count xs) (last xs)])))
        (extend-type array
          IFn
          (-invoke
            ([a x] [:arr1 (alength a) x])
            ([a x y] [:arr2 (alength a) x y])))

        (let [at (atom :val)
              dt (js/Date. 1000)
              tv (transient [10 20])
              tm (transient {:a 1})]
          (pr-str
            [(matches? :a)
             (= [1 :nf [:err "Invalid arity: 0"] [:err "Invalid arity: 3"]]
                [(-invoke :a {:a 1}) (-invoke :a {:b 1} :nf) (safe #(-invoke :a)) (safe #(-invoke :a 1 2 3))])
             (matches? 'a)
             (= 9 (-invoke 'a {'a 9}))
             (matches? {:a 1})
             (= [1 :nf] [(-invoke {:a 1} :a) (-invoke {:a 1} :b :nf)])
             (= [30 :nf] [(-invoke hm 3) (-invoke hm 99 :nf)])
             (= [1 :nf] [(-invoke sm :a) (-invoke sm :z :nf)])
             (matches? hs)
             (= [:a nil :nf] [(-invoke hs :a) (-invoke hs :z) (-invoke hs :z :nf)])
             (= [:a nil] [(-invoke ss :a) (-invoke ss :z)])
             (= [(v 1) (sv 1) (me 0) (me 1) (tv 1) (tm :a)]
                [(-invoke v 1) (-invoke sv 1) (-invoke me 0) (-invoke me 1) (-invoke tv 1) (-invoke tm :a)])
             (= [(safe #(v 1 2)) (safe #(me)) (safe #(me 0 1 2)) (safe #(tv)) (safe #(tv 0 1 2))]
                [(safe #(-invoke v 1 2)) (safe #(-invoke me)) (safe #(-invoke me 0 1 2))
                 (safe #(-invoke tv)) (safe #(-invoke tv 0 1 2))])
             (= [(mm :k) (mm :k 1) (mm :k 1 2)
                 (mm :k 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
                 (mm :k 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24)]
                [(-invoke mm :k) (-invoke mm :k 1) (-invoke mm :k 1 2)
                 (-invoke mm :k 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
                 (-invoke mm :k 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24)])
             (matches? #'many)
             (matches? #'mfixed)
             (matches? mf-var)
             (matches? mf-fixed)
             ;; Pellet 1225 contract: 21st arg passed literally on Var and MetaFn
             (= [21 1 [21 22]]
                (-invoke #'many 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 [21 22])
                (-invoke mf-var 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 [21 22]))
             (matches? at)
             (matches? dt)
             ;; Host extend-type IFn: overloaded number, variadic-only string, multi-arity array
             [(safe #(-invoke 5))
              (-invoke 5 1)
              (-invoke 5 1 2)
              (-invoke 5 1 2 3)
              (apply -invoke 5 (range 1 26))
              (-invoke "s")
              (-invoke "s" 1 2 3)
              (apply -invoke "s" (range 1 26))
              (safe #(-invoke #js [1 2]))
              (-invoke #js [1 2] :x)
              (-invoke #js [1 2] :x :y)
              (safe #(-invoke #js [1 2] :x :y :z))]]))"##),
        "\"[true true true true true true true true true true true true true true true true true true true true true [[:err \\\"Invalid arity: 0\\\"] [:num1 5 1] [:numV 5 1 1 2] [:numV 5 1 2 3] [:numV 5 1 24 25] [:str \\\"s\\\" 0 nil] [:str \\\"s\\\" 3 3] [:str \\\"s\\\" 25 25] [:err \\\"Invalid arity: 0\\\"] [:arr1 2 :x] [:arr2 2 :x :y] [:err \\\"Invalid arity: 3\\\"]]]\"\n"
    );
}

#[test]
fn protocol_invoke_non_callable_plain_fn_and_default_extension_at_every_level() {
    // Without extend-type, non-callable values and plain functions (including
    // multi-arity and variadic functions) throw "No protocol method IFn/-invoke
    // defined for this value" for 0..25 user arguments, and (-invoke) with no
    // receiver throws "Invalid arity: 0".
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e (.-message e))))
        (deftype PlainD [x])
        (defrecord PlainR [x])
        (defn f-single [a] a)
        (defn f-multi ([a] [:a a]) ([a b] [:ab a b]))
        (defn f-var [a & xs] [a (vec xs)])
        (let [no-method "No protocol method IFn/-invoke defined for this value"
              targets [5 "hi" nil true #js {} (PlainD. 1) (->PlainR 1)
                       inc f-single f-multi f-var]
              all-no-method?
              (every?
                (fn [t]
                  (every?
                    #(= no-method %)
                    [(safe #(-invoke t))
                     (safe #(-invoke t 1))
                     (safe #(-invoke t 1 2))
                     (safe #(-invoke t 1 2 3))
                     (safe #(apply -invoke t (range 1 21)))
                     (safe #(apply -invoke t (range 1 22)))
                     (safe #(apply -invoke t (range 1 26)))]))
                targets)]
          (pr-str [all-no-method? (safe #(apply -invoke []))]))"##),
        "\"[true \\\"Invalid arity: 0\\\"]\"\n"
    );

    // extend-type default IFn answers non-callable values and plain functions
    // without overriding native IFn implementations.
    assert_eq!(
        run(r##"
        (deftype NativeIFn [x] IFn (-invoke [_ a] [:native x a]))
        (defn plain [a] a)
        (extend-type default
          IFn
          (-invoke ([v a] [:default v a])))
        (pr-str
          [(-invoke 5 :a)
           (-invoke (fn [x] x) :b)
           (= [:default plain :c] (-invoke plain :c))
           (-invoke :k {:k 9})
           (-invoke (NativeIFn. 7) 3)
           (-invoke (with-meta plain {:m 1}) 4)
           (-invoke #'plain 5)])"##),
        "\"[[:default 5 :a] [:default #object[Function] :b] true 9 [:native 7 3] 4 5]\"\n"
    );

    // extend-type overriding built-in IFn types (PersistentVector, Var) and nil.
    assert_eq!(
        run(r##"
        (defn safe [f] (try (f) (catch :default e [:err (.-message e)])))
        (defn orig [x] (+ x 1))
        (extend-type PersistentVector
          IFn
          (-invoke
            ([v x] [:pv1 (count v) x])
            ([v x & xs] [:pvV (count v) x (count xs) (last xs)])))
        (extend-type Var
          IFn
          (-invoke
            ([v x] [:var1 (@v x)])
            ([v x & xs] [:varV (@v x) (count xs) (last xs)])))
        (extend-type nil
          IFn
          (-invoke ([_ x] [:nil1 x])))
        (let [v [10 20]]
          (pr-str
            [(= [(safe #(v)) (v 1) (v 1 2) (apply v (range 1 26))]
                [(safe #(-invoke v)) (-invoke v 1) (-invoke v 1 2) (apply -invoke v (range 1 26))])
             (= [(safe #(#'orig)) (#'orig 5) (#'orig 5 6) (apply #'orig (range 1 26))]
                [(safe #(-invoke #'orig)) (-invoke #'orig 5) (-invoke #'orig 5 6) (apply -invoke #'orig (range 1 26))])
             (-invoke nil :ok)]))"##),
        "\"[true true [:nil1 :ok]]\"\n"
    );
}
