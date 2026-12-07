//! Receiver (`self` first argument and JS `this`) preservation for `apply` on
//! variadic-only and overloaded `IFn` implementations (`reify`, `deftype`,
//! `defrecord`, host class with `extend-type`, `specify!`), directly and
//! through `Var` and `with-meta` wrappers, across leading-argument counts
//! 0..25+ and every tail kind at `none`, `prepare`, and `advanced`
//! (light-cljs-1240).

fn run(source: &str) -> String {
    super::optimization::json_at_every_level(source)
}

#[test]
fn variadic_ifn_apply_preserves_receiver_and_raw_self_over_20_args_at_every_level() {
    assert_eq!(
        run(r##"
        (defn bounded-finite-lazy [xs]
          (let [n (atom 0)
                lim (inc (count xs))
                step (fn step [s]
                       (lazy-seq
                         (when (seq s)
                           (let [c (swap! n inc)]
                             (when (> c lim)
                               (throw (js/Error. (str "over-realized:" c))))
                             (cons (first s) (step (rest s)))))))]
            (step xs)))

        ;; Wrap `.call` on a variadic-only IFn target (or its prototype) so we
        ;; observe the exact raw `self` (arguments[0]) AND JS `this` delivered
        ;; to `.call`, before compiled `receiver_from_this` rebinds `self = this`.
        (def wrap-call
          (js/eval
            "(function(holder, record) {
               var orig = holder.call;
               var spy = function(self) {
                 record(this, self);
                 return orig.apply(this, arguments);
               };
               if (orig.cljs$lang$maxFixedArity !== undefined) spy.cljs$lang$maxFixedArity = orig.cljs$lang$maxFixedArity;
               if (orig.cljs$lang$applyTo !== undefined) spy.cljs$lang$applyTo = orig.cljs$lang$applyTo;
               if (orig.cljs$core$IFn$_invoke$arity$variadic !== undefined) spy.cljs$core$IFn$_invoke$arity$variadic = orig.cljs$core$IFn$_invoke$arity$variadic;
               Object.defineProperty(holder, 'call', {value: spy, writable: true, configurable: true});
             })"))

        ;; 1. Variadic-only reify (+ with-meta)
        (def reify-var
          (let [tag :reify]
            (reify IFn
              (-invoke [this a b & xs]
                [tag (identical? this (js* "this")) (meta this) a b (count xs)]))))
        (def reify-var-meta (with-meta reify-var {:m :re}))

        ;; 2. Variadic-only deftype
        (deftype DtVar [tag]
          IFn
          (-invoke [this a b & xs]
            [tag (identical? this (js* "this")) (.-tag this) a b (count xs)]))
        (def dt-var (DtVar. :dt))

        ;; 3. Variadic-only defrecord (+ extra key + with-meta)
        (defrecord RecVar [tag]
          IFn
          (-invoke [this a b & xs]
            [tag (identical? this (js* "this")) (:tag this) (:ex this) (meta this) a b (count xs)]))
        (def rec-var (assoc (->RecVar :rec) :ex :ok))
        (def rec-var-meta (with-meta rec-var {:m :rc}))

        ;; 4. Host JS class with extend-type IFn (variadic-only)
        (def HostVar (js/eval "(class HostVar { constructor(tag) { this.tag = tag; } })"))
        (extend-type HostVar
          IFn
          (-invoke ([this a b & xs]
                    [(.-tag this) (identical? this (js* "this")) a b (count xs)])))
        (def host-var (HostVar. :host))

        ;; 5. specify! on plain JS object, Var, and MetaFn (variadic-only)
        (def sp-obj
          (specify! #js {:tag :sp}
            IFn
            (-invoke ([this a b & xs]
                      [(.-tag this) (identical? this (js* "this")) a b (count xs)]))))
        (def sp-var
          (specify! (with-meta #'dt-var {:tag :sp-v})
            IFn
            (-invoke ([this a b & xs]
                      [(:tag (meta this)) (identical? this (js* "this")) a b (count xs)]))))
        (def sp-mf
          (specify! (with-meta (fn [& _] :orig) {:tag :sp-mf})
            IFn
            (-invoke ([this a b & xs]
                      [(:tag (meta this)) (identical? this (js* "this")) a b (count xs)]))))
        ;; Direct calls (1 and 21 args) on specify!-ed Var and MetaFn held in locals
        (defn plain-base [& _] :orig)
        (def sp-var-direct
          (specify! #'plain-base
            IFn
            (-invoke ([this & xs] [this (identical? this (js* "this")) (count xs) (first xs) (last xs)]))))
        (def sp-meta-var-direct
          (specify! (with-meta #'plain-base {:tag :sp-mv})
            IFn
            (-invoke ([this & xs] [(:tag (meta this)) (identical? this (js* "this")) (count xs) (first xs) (last xs)]))))
        (def sp-mf-direct
          (specify! (with-meta (fn [& _] :orig) {:tag :sp-md})
            IFn
            (-invoke ([this & xs] [(:tag (meta this)) (identical? this (js* "this")) (count xs) (first xs) (last xs)]))))

        ;; 6. Overloaded IFn (fixed arities + variadic)
        (deftype DtOver [tag]
          IFn
          (-invoke [this a] [:f1 tag (identical? this (js* "this")) (.-tag this) a])
          (-invoke [this a b c] [:f3 tag (identical? this (js* "this")) (.-tag this) a b c])
          (-invoke [this a b & xs] [:var tag (identical? this (js* "this")) (.-tag this) a b (count xs)]))
        (def dt-over (DtOver. :over))

        ;; 7. Held Var and with-meta wrappers
        (def v-reify #'reify-var)
        (def v-dt #'dt-var)
        (def v-rec #'rec-var)
        (def v-host #'host-var)
        (def v-sp #'sp-obj)
        (def v-over #'dt-over)
        (def mv-dt (with-meta #'dt-var {:w 1}))
        (def mf-wrap-reify (with-meta (fn [& xs] (apply reify-var xs)) {:w 2}))
        (def mf-wrap-dt (with-meta (fn [& xs] (apply dt-var xs)) {:w 3}))

        ;; 8. Spied variadic-only targets to verify raw `self` passed to `.call`
        (def last-seen (atom nil))
        (def spy-reify (reify IFn (-invoke [this a b & xs] [:sr a b (count xs)])))
        (deftype SpyDt [tag] IFn (-invoke [this a b & xs] [:sd tag a b (count xs)]))
        (def spy-dt (SpyDt. :sd))
        (defrecord SpyRec [tag] IFn (-invoke [this a b & xs] [:src tag a b (count xs)]))
        (def spy-rec (->SpyRec :src))
        (def SpyHost (js/eval "(class SpyHost { constructor(tag) { this.tag = tag; } })"))
        (extend-type SpyHost
          IFn
          (-invoke ([this a b & xs] [:sh (.-tag this) a b (count xs)])))
        (def spy-host (SpyHost. :sh))
        (def spy-sp
          (specify! #js {:tag :ssp}
            IFn
            (-invoke ([this a b & xs] [:ssp (.-tag this) a b (count xs)]))))
        (def spy-sp-var
          (specify! (with-meta #'spy-dt {:tag :ssv})
            IFn
            (-invoke ([this a b & xs] [:ssv (:tag (meta this)) a b (count xs)]))))
        (def spy-sp-mf
          (specify! (with-meta (fn [& _] :orig) {:tag :ssm})
            IFn
            (-invoke ([this a b & xs] [:ssm (:tag (meta this)) a b (count xs)]))))
        (def v-spy-dt #'spy-dt)
        (def mv-spy-dt (with-meta #'spy-dt {:m 1}))
        (def mf-spy-dt (with-meta (fn [& xs] (apply spy-dt xs)) {:m 2}))

        (let [rec-fn (fn [t s] (reset! last-seen [t s]))]
          (wrap-call spy-reify rec-fn)
          (wrap-call (.-prototype SpyDt) rec-fn)
          (wrap-call (.-prototype SpyRec) rec-fn)
          (wrap-call (.-prototype SpyHost) rec-fn)
          (wrap-call spy-sp rec-fn)
          (wrap-call spy-sp-var rec-fn)
          (wrap-call spy-sp-mf rec-fn))

        (let [vec30 (vec (range 30))
              vec35 (vec (range 35))
              subvec30 (subvec vec35 2 32)
              list30 (apply list (range 30))
              arr30 (to-array (range 30))
              ix30 (seq arr30)
              mk-tails
              (fn []
                [[:vec30 vec30 30 0 1]
                 [:vec35 vec35 35 0 1]
                 [:subvec30 subvec30 30 2 3]
                 [:list30 list30 30 0 1]
                 [:arr30 arr30 30 0 1]
                 [:ix30 ix30 30 0 1]
                 [:lazy30 (bounded-finite-lazy vec30) 30 0 1]
                 [:nil nil 0 0 1]
                 [:empty '() 0 0 1]])
              call-with-lead
              (fn [f lc tail]
                (case lc
                  0 (apply f tail)
                  1 (apply f 0 tail)
                  2 (apply f 0 1 tail)
                  3 (apply f 0 1 2 tail)
                  4 (apply f 0 1 2 3 tail)
                  5 (apply f 0 1 2 3 4 tail)
                  20 (apply f 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 tail)
                  21 (apply f 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 tail)
                  25 (apply f 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 tail)))
              lead-counts [0 1 2 3 4 5 20 21 25]
              check-target
              (fn [f prefix]
                (every?
                  (fn [[_ tail tlen t0 t1]]
                    (every?
                      (fn [lc]
                        (let [total (+ lc tlen)]
                          (if (< total 2)
                            true
                            (let [ea (if (>= lc 1) 0 t0)
                                  eb (if (>= lc 2) 1 (if (= lc 1) t0 t1))
                                  res (call-with-lead f lc tail)]
                              (= res (conj prefix ea eb (- total 2)))))))
                      lead-counts))
                  (mk-tails)))
              ;; For spied targets, check raw (this, self) on every path that
              ;; enters `.call`. When `all-arities?` is true (direct variadic
              ;; IFn targets including specify! on Var/MetaFn), check both
              ;; <=20 and >20; for Var-wrapped targets, check >20 (compiled
              ;; methods rebind `self = this` on Var direct-call <=20).
              check-spied
              (fn [f expected-receiver all-arities?]
                (every?
                  (fn [[_ tail tlen t0 t1]]
                    (every?
                      (fn [lc]
                        (let [total (+ lc tlen)]
                          (if (if all-arities? (< total 2) (<= total 20))
                            true
                            (do
                              (reset! last-seen :none)
                              (let [ea (if (>= lc 1) 0 t0)
                                    eb (if (>= lc 2) 1 (if (= lc 1) t0 t1))
                                    res (call-with-lead f lc tail)
                                    seen @last-seen
                                    seen-ok (or (= seen :none)
                                                (and (identical? (first seen) expected-receiver)
                                                     (identical? (second seen) expected-receiver)))]
                                (and seen-ok
                                     (= (nth res (- (count res) 3)) ea)
                                     (= (nth res (- (count res) 2)) eb)
                                     (= (peek res) (- total 2))))))))
                      lead-counts))
                  (mk-tails)))
              ;; Pin the exact pellet-1240 cases directly so any regression in
              ;; `ifnApply` fails even if `.call` wasn't invoked elsewhere.
              pellet-cases-ok
              (every?
                (fn [[f expected]]
                  (every?
                    (fn [thunk]
                      (reset! last-seen :none)
                      (thunk)
                      (let [seen @last-seen]
                        (and (vector? seen)
                             (identical? (first seen) expected)
                             (identical? (second seen) expected))))
                    [#(apply f 0 1 2 vec30)
                     #(apply f vec30)
                     #(apply f 0 1 2 list30)
                     #(apply f list30)
                     #(apply f 0 1 2 3 list30)
                     #(apply f 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 '(20 21))
                     #(apply f 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 nil)
                     #(apply f 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 '())]))
                [[spy-reify spy-reify]
                 [spy-dt spy-dt]
                 [spy-rec spy-rec]
                 [spy-host spy-host]
                 [spy-sp spy-sp]
                 [spy-sp-var spy-sp-var]
                 [spy-sp-mf spy-sp-mf]])
              ;; Overloaded IFn: fixed arities 1 and 3 win, 2 and 4..55 use variadic
              over-ok
              (and
                (= (apply dt-over [9]) [:f1 :over true :over 9])
                (= (apply dt-over 1 [2 3]) [:f3 :over true :over 1 2 3])
                (= (apply dt-over 1 '(2 3)) [:f3 :over true :over 1 2 3])
                (every?
                  (fn [[_ tail tlen t0 t1]]
                    (every?
                      (fn [lc]
                        (let [total (+ lc tlen)]
                          (if (or (< total 2) (= total 3))
                            true
                            (let [ea (if (>= lc 1) 0 t0)
                                  eb (if (>= lc 2) 1 (if (= lc 1) t0 t1))]
                              (and (= (call-with-lead dt-over lc tail)
                                      [:var :over true :over ea eb (- total 2)])
                                   (= (call-with-lead v-over lc tail)
                                      [:var :over true :over ea eb (- total 2)]))))))
                      lead-counts))
                  (mk-tails)))
              ;; Direct 1-arg and 21-arg calls on specify!-ed Var and MetaFn held in locals
              direct-specify-ok
              (let [v1 sp-var-direct
                    v2 sp-meta-var-direct
                    m  sp-mf-direct
                    r1 (v1 1)
                    r2 (v1 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)]
                (and (identical? (first r1) v1)
                     (= (subvec r1 1) [true 1 1 1])
                     (identical? (first r2) v1)
                     (= (subvec r2 1) [true 21 1 21])
                     (= (v2 1) [:sp-mv true 1 1 1])
                     (= (v2 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21) [:sp-mv true 21 1 21])
                     (= (m 1) [:sp-md true 1 1 1])
                     (= (m 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21) [:sp-md true 21 1 21])))]
          (pr-str
            [(check-target reify-var [:reify true nil])
             (check-target reify-var-meta [:reify true {:m :re}])
             (check-target v-reify [:reify true nil])
             (check-target mf-wrap-reify [:reify true nil])
             (check-target dt-var [:dt true :dt])
             (check-target v-dt [:dt true :dt])
             (check-target mv-dt [:dt true :dt])
             (check-target mf-wrap-dt [:dt true :dt])
             (check-target rec-var [:rec true :rec :ok nil])
             (check-target rec-var-meta [:rec true :rec :ok {:m :rc}])
             (check-target v-rec [:rec true :rec :ok nil])
             (check-target host-var [:host true])
             (check-target v-host [:host true])
             (check-target sp-obj [:sp true])
             (check-target v-sp [:sp true])
             (check-target sp-var [:sp-v true])
             (check-target sp-mf [:sp-mf true])
             (check-spied spy-reify spy-reify true)
             (check-spied spy-dt spy-dt true)
             (check-spied spy-rec spy-rec true)
             (check-spied spy-host spy-host true)
             (check-spied spy-sp spy-sp true)
             (check-spied spy-sp-var spy-sp-var true)
             (check-spied spy-sp-mf spy-sp-mf true)
             (check-spied v-spy-dt spy-dt false)
             (check-spied mv-spy-dt spy-dt false)
             (check-spied mf-spy-dt spy-dt false)
             pellet-cases-ok
             over-ok
             direct-specify-ok]))"##),
        "\"[true true true true true true true true true true true true true true true true true true true true true true true true true true true true true true]\"\n"
    );
}

#[test]
fn unchanged_plain_fixed_arity_errors_and_lazy_counts_at_every_level() {
    assert_eq!(
        run(r##"
        (defn safe [f] (try [:ok (f)] (catch :default e [:err (.-message e)])))

        ;; Bounded infinite lazy seq that throws if over-realized
        (defn bounded-lazy [limit]
          (let [n (atom 0)
                step (fn step [i]
                       (lazy-seq
                         (let [c (swap! n inc)]
                           (when (> c limit)
                             (throw (js/Error. (str "over-realized:" c))))
                           (cons i (step (inc i))))))]
            [n (step 0)]))

        ;; 1. Invalid arity: N unchanged (1229, 1231, 1234)
        (deftype OverGap [tag]
          IFn
          (-invoke [_] [:zero tag])
          (-invoke [_ a b & xs] [:var tag a b (count xs)]))
        (defn multi-var
          ([a] [:one a])
          ([a b c & xs] [:var a b c (count xs)]))
        (def HostSingle (js/eval "(class HostSingle { constructor(t) { this.t = t; } })"))
        (extend-type HostSingle
          IFn
          (-invoke ([this x] [(.-t this) x])))
        (deftype FixedOnly [tag]
          IFn
          (-invoke [this a] [:f1 tag (.-tag this) a])
          (-invoke [this a b] [:f2 tag (.-tag this) a b]))

        ;; 2. Plain strict functions, Var roots, MetaFn roots, .bind, Math.max, detached methods
        (def strict-plain
          (js/eval "(function() { 'use strict'; return function f() { return [this === null, this === f, arguments.length, arguments[0], arguments[arguments.length - 1]]; }; })()"))
        (def v-plain #'strict-plain)
        (def mf-plain (with-meta strict-plain {:m 1}))
        (def bound-fn
          (js/eval "(function() { 'use strict'; var o = {id: 77}; return (function() { return [this.id, arguments.length]; }).bind(o); })()"))
        (def detached-method
          (js/eval "(function() { 'use strict'; var o = {m: function() { return [this === o, arguments.length]; }}; return o.m; })()"))

        ;; 3. Lazy realization counts unchanged (1230/1236)
        (defn plain-v2 [a b & xs] [a b (first xs)])
        (def reify-v2 (reify IFn (-invoke [_ a b & xs] [a b (first xs)])))
        (def v-plain-v2 #'plain-v2)
        (def mf-plain-v2 (with-meta plain-v2 {:m 1}))

        (let [og (OverGap. :og)
              hs (HostSingle. :hs)
              fo (FixedOnly. :fo)
              vec30 (vec (range 30))
              list30 (apply list (range 30))
              [ref-n _] (let [[n s] (bounded-lazy 10)] [n (apply plain-v2 1 2 s)])
              [rn1 r1] (let [[n s] (bounded-lazy 10)] [n (apply reify-v2 1 2 s)])
              [rn2 r2] (let [[n s] (bounded-lazy 10)] [n (apply v-plain-v2 1 2 s)])
              [rn3 r3] (let [[n s] (bounded-lazy 10)] [n (apply mf-plain-v2 1 2 s)])]
          (pr-str
            [;; Arity errors
             (= (safe #(apply og [1])) [:err "Invalid arity: 1"])
             (= (safe #(apply multi-var [])) [:err "Invalid arity: 0"])
             (= (safe #(apply multi-var [1 2])) [:err "Invalid arity: 2"])
             (= (safe #(apply hs [])) [:err "Invalid arity: 0"])
             (= (safe #(apply hs [1 2])) [:err "Invalid arity: 2"])
             (= (safe #(apply hs vec30)) [:err "Invalid arity: 30"])
             (= (apply hs [9]) [:hs 9])
             (= (apply fo [5]) [:f1 :fo :fo 5])
             (= (apply fo [5 6]) [:f2 :fo :fo 5 6])
             (= (safe #(apply fo vec30)) [:err "Invalid arity: 30"])
             ;; Plain / Var / MetaFn strict `this` handling (matches master)
             (= (vec (strict-plain 1 2 3)) [true false 3 1 3])
             (= (vec (v-plain 1 2 3)) [true false 3 1 3])
             (= (vec (mf-plain 1 2 3)) [true false 3 1 3])
             (= (vec (apply v-plain [1 2 3])) [true false 3 1 3])
             (= (vec (apply mf-plain [1 2 3])) [true false 3 1 3])
             (= (vec (apply strict-plain vec30)) [false true 30 0 29])
             (= (vec (apply strict-plain list30)) [false true 30 0 29])
             (= (vec (apply v-plain vec30)) [false true 30 0 29])
             (= (vec (apply v-plain list30)) [false true 30 0 29])
             (= (vec (apply mf-plain vec30)) [false true 30 0 29])
             (= (vec (apply mf-plain list30)) [false true 30 0 29])
             ;; Bound function, Math.max, detached object method
             (= (vec (apply bound-fn vec30)) [77 30])
             (= (vec (apply bound-fn list30)) [77 30])
             (= (apply js/Math.max vec30) 29)
             (= (apply js/Math.max list30) 29)
             (= (vec (apply detached-method vec30)) [false 30])
             (= (vec (apply detached-method list30)) [false 30])
             ;; Lazy counts unchanged
             (= [r1 @rn1] [[1 2 0] @ref-n])
             (= [r2 @rn2] [[1 2 0] @ref-n])
             (= [r3 @rn3] [[1 2 0] @ref-n])]))"##),
        "\"[true true true true true true true true true true true true true true true true true true true true true true true true true true true true true true]\"\n"
    );
}
