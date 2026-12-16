//! Differential, codegen, and scaling tests for repeated-key persistent map
//! edit fusion (`light-cljs-1274`).

use super::optimization::execute;
use super::persistent_collection_edits::unfused_updates;
use light_cljs::{
    ApplicationOptions, MacroHost, OptimizationLevel, analyze_with_macros, parse,
    prepare_application,
};
use std::fmt::Write as _;

fn compile_advanced(source: &str) -> String {
    let mut host = MacroHost::new();
    let forms = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\n{source}"));
    let program = analyze_with_macros(source, &forms, &mut host)
        .unwrap_or_else(|e| panic!("analyze failed: {e}\n{source}"));
    let mut options = ApplicationOptions::new(OptimizationLevel::Advanced);
    options.pseudo_names = true;
    let prepared = prepare_application(&program, options);
    prepared.emit_js()
}

fn run_level(source: &str, level: OptimizationLevel) -> String {
    let mut host = MacroHost::new();
    let forms = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\n{source}"));
    let program = analyze_with_macros(source, &forms, &mut host)
        .unwrap_or_else(|e| panic!("analyze failed: {e}\n{source}"));
    let prepared = prepare_application(&program, ApplicationOptions::new(level));
    let js = prepared.emit_js();
    execute(&format!("{js};"))
}

fn assert_same_across_levels(label: &str, source: &str) {
    let none = run_level(source, OptimizationLevel::None);
    let prepare = run_level(source, OptimizationLevel::Prepare);
    let advanced = run_level(source, OptimizationLevel::Advanced);
    assert_eq!(
        none, prepare,
        "{label}: Prepare diverged from None\n--- None ---\n{none}\n--- Prepare ---\n{prepare}"
    );
    assert_eq!(
        none, advanced,
        "{label}: Advanced diverged from None\n--- None ---\n{none}\n--- Advanced ---\n{advanced}"
    );
}

const PREAMBLE: &str = r#"
(def *log* (js/Array.))
(defn reset-log! [] (set! (.-length *log*) 0) nil)
(defn log! [x] (.push *log* x) x)
(defn eff [tag v] (log! tag) v)
(defn kind-of [x]
  (cond
    (nil? x) "nil"
    (instance? PersistentArrayMap x) "amap"
    (instance? PersistentHashMap x) "hmap"
    (instance? PersistentTreeMap x) "tmap"
    (record? x) "record"
    (map? x) "map"
    :else "other"))
(defn obs-map [m]
  (if (nil? m)
    #js ["nil"]
    #js [(kind-of m)
         (count m)
         (pr-str (meta m))
         (pr-str (vec (keys m)))
         (pr-str (vec (vals m)))
         (pr-str m)]))
(defn report [tag f]
  (reset-log!)
  (let [out (try
              #js ["ok" (f)]
              (catch :default e
                #js ["err" (cond
                             (instance? ExceptionInfo e) (str "ex-info:" (ex-message e) ":" (pr-str (ex-data e)))
                             (instance? js/TypeError e) (str "type-error:" (.-message e))
                             (instance? js/Error e) (str "error:" (.-message e))
                             :else (pr-str e))]))]
    (js/console.log tag (js/JSON.stringify #js [out (pr-str (vec *log*))]))))
"#;

#[test]
fn repeated_increments_interleaved_nil_exceptions_and_order_differential() {
    let source = format!(
        r#"{PREAMBLE}
;; 1. Repeated increments: constant, dynamic numeric, IEEE-754 2^53, nil, string, valueOf, BigInt
(report "inc-const" (fn []
  (let [f (fn [] (-> {{:a 0 :b 5}} (update :a inc) (update :a inc) (update :a inc) (update :b dec)))
        m1 (f)
        m2 (f)]
    (assert (not (identical? m1 m2)))
    (obs-map m1))))

(report "inc-dynamic-num" (fn []
  (let [step (fn [n]
               (loop [i 0 acc 0]
                 (if (< i n)
                   (let [m (-> {{:a i :b (+ i 1)}}
                               (update :a inc)
                               (update :a inc)
                               (update :a + 10)
                               (update :b * 2))]
                     (recur (inc i) (+ acc (:a m) (:b m))))
                   acc)))]
    (step 10))))

(report "inc-ieee754-2pow53" (fn []
  ;; (2^53 + 1) + 1 === 2^53 in IEEE-754, NOT 2^53 + 2!
  (let [m (-> {{:a 9007199254740992}} (update :a inc) (update :a inc))]
    (obs-map m))))

(report "inc-nil-and-string" (fn []
  (let [m1 (-> {{:a nil :b "x"}} (update :a inc) (update :a inc) (update :b inc) (update :b inc))
        m2 (-> nil (update :a inc) (update :a inc))]
    #js [(obs-map m1) (obs-map m2)])))

(report "inc-valueof-and-overwritten" (fn []
  (let [o #js {{:valueOf (fn [] (log! :valueOf) 10)}}
        m (-> {{:a o}} (update :a inc) (assoc :a 99))]
    (obs-map m))))

(report "inc-bigint-overwritten-throws" (fn []
  (let [bi (js/BigInt 1)]
    (-> {{:a bi}} (update :a inc) (assoc :a 99)))))

;; 2. Interleaved keys & interleaved effectful let bindings
(report "interleaved-keys" (fn []
  (let [m (-> {{:a 1 :b 2}}
              (assoc :a (eff :a1 10))
              (assoc :c (eff :c1 30))
              (update :b (fn [v] (log! [:ub v]) (+ v 5)))
              (assoc :a (eff :a2 20))
              (update :c inc)
              (update :a * 3))]
    (obs-map m))))

(report "interleaved-let-effects" (fn []
  (let [m0 {{:a (eff :init-a 1) :b (eff :init-b 2)}}
        u1 (eff :mid1 10)
        m1 (assoc m0 :a (eff :v1 2))
        u2 (eff :mid2 20)
        m2 (update m1 :a (fn [x] (log! [:upd x]) (+ x u1 u2)))
        u3 (eff :mid3 30)
        m3 (assoc m2 :a (eff :v2 (+ 99 u3)))]
    (obs-map m3))))

;; 3. Nil base transitions
(report "nil-transitions" (fn []
  (let [n-dissoc (-> nil (dissoc :a) (dissoc :b))
        n-empty (-> nil (assoc :a 1) (dissoc :a))
        n-empty2 (-> nil (assoc :a 1) (dissoc :a))
        n-fnil (-> nil (update :a (fnil inc 0)) (update :a inc))
        n-key (-> {{nil 1 :x 2}} (update nil inc) (assoc nil 10) (update nil inc))]
    (assert (nil? n-dissoc))
    (assert (instance? PersistentArrayMap n-empty))
    (assert (not (identical? n-empty n-empty2)))
    #js [(obs-map n-dissoc) (obs-map n-empty) (obs-map n-fnil) (obs-map n-key)])))

;; 4. Exceptions & retained observable calls for overwritten results
(report "overwritten-assoc-throws" (fn []
  (-> {{:a 1}}
      (assoc :a (eff :first (throw (ex-info "boom1" {{:step 1}}))))
      (assoc :a (eff :never 2)))))

(report "overwritten-updater-throws" (fn []
  (-> {{:a 1}}
      (update :a (fn [x] (log! [:u1 x]) (throw (ex-info "u-boom" {{:x x}}))))
      (assoc :a (eff :never 2)))))

(report "overwritten-updater-callee-and-args-order" (fn []
  (let [m (-> {{:a 1}}
              (update :a (eff :get-fn (fn [x y] (log! [:run x y]) (+ x y))) (eff :arg 5))
              (assoc :a (eff :final 99)))]
    (obs-map m))))

(report "non-callable-updater-throws" (fn []
  (-> {{:a 1}} (update :a nil) (assoc :a 2))))

(report "js-global-updater-strips-this" (fn []
  (let [m (-> {{:a -7}} (update :a js/Math.abs) (update :a inc))]
    (obs-map m))))

;; 5. Removal and reinsertion order
(report "removal-reinsertion-order" (fn []
  (let [m1 (-> {{:a 1 :b 2 :c 3}} (dissoc :a) (assoc :a 10) (update :a inc))
        m2 (-> {{:a 1 :b 2 :c 3}} (dissoc :b) (update :b (fnil inc 0)) (update :b inc))
        m3 (-> {{:a 1 :b 2}} (assoc :x 10) (assoc :y 20) (assoc :x 30))
        m4 (-> {{:a 1 :b 2}} (assoc :x 10) (assoc :y 20) (dissoc :x) (assoc :x 30))
        m5 (-> {{:a 1 :b 2}} (dissoc :a) (dissoc :b))
        m5b (-> {{:a 1 :b 2}} (dissoc :a) (dissoc :b))]
    (assert (not (identical? m5 m5b)))
    #js [(obs-map m1) (obs-map m2) (obs-map m3) (obs-map m4) (obs-map m5)])))

;; 6. Metadata preservation
(report "with-meta-order" (fn []
  (let [m (-> (with-meta {{:a (eff :a0 1) :b 2}} {{:tag (eff :meta 7)}})
              (assoc :a (eff :a1 10))
              (update :a inc))]
    (obs-map m))))

;; 7. Crossing 8 array-map entries (temporarily and with safe prefix)
(report "cross-8-unsafe-transition" (fn []
  (let [m8 {{:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8}}
        temp (-> {{:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8}}
                 (assoc :k9 9)
                 (dissoc :k9))
        prefix-then-cross (-> {{:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8}}
                              (assoc :k1 10)
                              (update :k1 inc)
                              (assoc :k9 9)
                              (dissoc :k9))
        dissoc-stays-8 (-> {{:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8}}
                           (dissoc :k8)
                           (assoc :k9 9)
                           (assoc :k9 10))]
    (assert (instance? PersistentArrayMap m8))
    (assert (instance? PersistentHashMap temp))
    (assert (instance? PersistentHashMap prefix-then-cross))
    (assert (instance? PersistentArrayMap dissoc-stays-8))
    #js [(obs-map temp) (obs-map prefix-then-cross) (obs-map dissoc-stays-8)])))

;; 8. Fallback on unknown bases (array-map, hash-map, nil, non-map, record, sorted-map, getter array-map)
(defrecord Rec [a b])
(defn edit-unknown [m i]
  (-> m
      (assoc :a i)
      (assoc :b (+ i 1))
      (assoc :a (+ i 2))
      (update :a inc)))

(defn inc-unknown-4 [m]
  (-> m
      (update :a inc)
      (update :a inc)
      (update :a inc)
      (update :a inc)))

(report "fallback-unknown-bases" (fn []
  (let [am {{:a 1 :b 2 :c 3}}
        hm (loop [k 0 m (hash-map)] (if (< k 12) (recur (inc k) (assoc m (keyword (str "k" k)) k)) m))
        tm (sorted-map-by (fn [x y] (log! [:cmp x y]) (compare x y)) :a 1 :b 2)
        rc (Rec. 1 2)
        arr #js [:a 1 :b 2]
        _ (js/Object.defineProperty arr "0" #js {{:get (fn [] (log! :getter0) :a) :enumerable true :configurable true}})
        pub (PersistentArrayMap. {{:pub true}} 2 arr nil)
        dup (PersistentArrayMap. nil 2 #js [:a 1 :a 2] nil)]
    #js [(obs-map (edit-unknown am 5))
         (obs-map (edit-unknown hm 5))
         (obs-map (edit-unknown nil 5))
         (obs-map (edit-unknown tm 5))
         (obs-map (edit-unknown rc 5))
         (obs-map (edit-unknown pub 5))
         (obs-map (edit-unknown dup 5))
         (obs-map (inc-unknown-4 am))
         (obs-map (inc-unknown-4 hm))
         (obs-map (inc-unknown-4 nil))])))

(report "fallback-non-map-throws" (fn []
  (edit-unknown 42 5)))

(report "fallback-let-intervening-effect-throws" (fn []
  (let [f (fn [base]
            (let [m0 base
                  m1 (assoc m0 :a 1)
                  _ (log! :after-m1)
                  m2 (assoc m1 :a 2)]
              m2))]
    (f 42))))
"#
    );

    assert_same_across_levels("repeated_key_fusion_core", &source);
}

#[test]
fn custom_equality_collision_value_equality_and_protocol_overrides_differential() {
    // 1. Custom equality (TraceKey / CollideKey) and collision-value lazy seq equality
    let custom_eq_source = format!(
        r#"{PREAMBLE}
(deftype TraceKey [id tag h]
  IHash
  (-hash [_] (log! [:hash tag]) h)
  IEquiv
  (-equiv [_ other]
    (log! [:equiv tag (if (instance? TraceKey other) (.-tag other) other)])
    (and (instance? TraceKey other) (= id (.-id other)))))

(deftype EffectVal [id tag]
  IEquiv
  (-equiv [_ other]
    (log! [:val-equiv tag (if (instance? EffectVal other) (.-tag other) other)])
    (and (instance? EffectVal other) (= id (.-id other)))))

(defn overwrite-unknown [m v1 v2]
  (-> m (assoc :a v1) (assoc :a v2)))

(report "trace-key-and-collision-val-equiv" (fn []
  (let [tk1 (TraceKey. 1 :k1 42)
        tk2 (TraceKey. 1 :k2 42)
        tk3 (TraceKey. 2 :k3 42)
        hm (assoc (hash-map :k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8) tk1 (EffectVal. 1 :v0) tk3 :other)
        r1 (-> hm (assoc tk2 (EffectVal. 1 :v1)) (assoc tk2 (EffectVal. 2 :v2)))
        ;; Collision with keyword :a's hash in a HAMT, overwriting lazy seq with vector
        ha (hash :a)
        tk-col (TraceKey. 99 :col ha)
        lazy-v (map (fn [x] (log! [:lazy x]) x) [1])
        hm-a (assoc (hash-map :k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8) tk-col :c :a lazy-v)
        r2 (overwrite-unknown hm-a [1] [2])]
    #js [(obs-map r1) (obs-map r2)])))
"#
    );
    assert_same_across_levels("custom_equality_and_collision_val", &custom_eq_source);

    // 2. Effectful collision-value equality WITHOUT any program IEquiv (lazy seq only!)
    let lazy_collision_source = format!(
        r#"{PREAMBLE}
(deftype HashOnlyKey [h]
  IHash
  (-hash [_] h))

(defn overwrite-vals [m v1 v2]
  (-> m (assoc :a v1) (assoc :a v2)))

(report "lazy-collision-without-iequiv" (fn []
  (let [ha (hash :a)
        hk (HashOnlyKey. ha)
        lazy1 (map (fn [x] (log! [:realized1 x]) x) [1])
        lazy2 (map (fn [x] (log! [:realized2 x]) x) [1])
        hm (assoc (hash-map :k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8) hk :collide :a lazy1)
        r1 (overwrite-vals hm [1] 99)
        r2 (overwrite-vals hm lazy2 [1])]
    #js [(obs-map r1) (obs-map r2)])))
"#
    );
    assert_same_across_levels("lazy_collision_without_iequiv", &lazy_collision_source);

    // 3. Protocol override (`extend-type PersistentArrayMap IAssociative`)
    let proto_override_source = format!(
        r#"{PREAMBLE}
(let [orig (.-cljs$core$IAssociative$_assoc$arity$3 (.-prototype PersistentArrayMap))]
  (extend-type PersistentArrayMap
    IAssociative
    (-assoc [this k v]
      (log! [:proto-assoc k v])
      (.call orig this this k v))))

(report "proto-override-assoc" (fn []
  (obs-map (-> {{:a 1}} (assoc :a 2) (assoc :a 3) (update :a inc)))))
"#
    );
    assert_same_across_levels("proto_override_assoc", &proto_override_source);

    // 4. Direct IEquiv slot write by name
    let equiv_slot_source = format!(
        r#"{PREAMBLE}
(def k-orig :a)
(set! (.-cljs$core$IEquiv$_equiv$arity$2 k-orig)
      (fn [self other] (log! [:slot-equiv other]) (= (name self) (name other))))
(report "equiv-slot-override" (fn []
  (obs-map (-> {{:a 1 :b 2}} (assoc :a 10) (assoc :a 20)))))
"#
    );
    assert_same_across_levels("equiv_slot_override", &equiv_slot_source);
}

#[test]
fn demonstrates_fewer_writes_and_bounded_work_on_long_single_key_runs() {
    // 1. Fresh literal map with 200 repeated updates on one key (constant start):
    //    preserves explicit updater .call dispatch and builds just the result.
    let mut const_run = String::from("(defn run-const []\n  (let [m0 {:a 0}\n");
    for i in 0..200 {
        let _ = writeln!(const_run, "        m{} (update m{} :a inc)", i + 1, i);
    }
    const_run.push_str("        ] m200))\n(js/console.log (:a (run-const)))\n");
    let js_const = compile_advanced(&const_run);
    assert!(
        !js_const.contains("rt$assoc(")
            && unfused_updates(&js_const) == 0
            && !js_const.contains("rt$inc(")
            && !js_const.contains("ordinaryMapForEdit"),
        "constant 200-step single-key run should avoid map writes and direct inc calls"
    );
    assert_eq!(execute(&format!("{js_const};")).trim(), "200");

    // 2. Fresh literal map with 200 repeated updates on one key (dynamic start):
    //    builds only the final map.
    let mut dyn_run = String::from("(defn run-dyn [x]\n  (let [m0 {:a x}\n");
    for i in 0..200 {
        let _ = writeln!(dyn_run, "        m{} (update m{} :a inc)", i + 1, i);
    }
    dyn_run.push_str("        ] m200))\n(js/console.log (:a (run-dyn 7)) (:a (run-dyn 100)))\n");
    let js_dyn = compile_advanced(&dyn_run);
    assert!(
        !js_dyn.contains("rt$assoc(")
            && unfused_updates(&js_dyn) == 0
            && !js_dyn.contains("ordinaryMapForEdit"),
        "dynamic 200-step single-key run on fresh map should eliminate all assoc/update writes"
    );
    assert_eq!(js_dyn.matches("rt$arrayMapOfLiteral(").count(), 1);
    assert_eq!(execute(&format!("{js_dyn};")).trim(), "207 300");

    // 3. Fresh `nil` base with 200 repeated increments on one key:
    //    preserves explicit updater .call dispatch and builds just the result.
    let mut nil_run = String::from("(defn run-nil []\n  (let [m0 nil\n");
    for i in 0..200 {
        let _ = writeln!(nil_run, "        m{} (update m{} :a inc)", i + 1, i);
    }
    nil_run.push_str("        ] m200))\n(js/console.log (:a (run-nil)))\n");
    let js_nil = compile_advanced(&nil_run);
    assert!(
        !js_nil.contains("rt$assoc(")
            && unfused_updates(&js_nil) == 0
            && !js_nil.contains("rt$inc(")
            && !js_nil.contains("ordinaryMapForEdit"),
        "200-step single-key run on nil should avoid map writes and direct inc calls"
    );
    assert_eq!(execute(&format!("{js_nil};")).trim(), "200");

    // 4. Unknown map base with 16 repeated increments on one key:
    //    conservatively left unchanged (no runtime eligibility guard emitted).
    let mut unknown_run = String::from("(defn run-unknown [m]\n  (-> m\n");
    for _ in 0..16 {
        unknown_run.push_str("      (update :a inc)\n");
    }
    unknown_run
        .push_str("      ))\n(let [a (js/Array. {:a 10} nil)]\n  (js/console.log (:a (run-unknown (aget a 0))) (:a (run-unknown (aget a 1)))))\n");
    let js_unknown = compile_advanced(&unknown_run);
    assert!(!js_unknown.contains("repeatUpdateLiteral"));
    assert!(
        !js_unknown.contains("ordinaryMapForEdit"),
        "unknown-base chains must not emit a runtime eligibility guard"
    );
    assert_eq!(execute(&format!("{js_unknown};")).trim(), "26 16");
}

#[test]
fn proxy_traps_preserved_differential() {
    let source = format!(
        r#"{PREAMBLE}
(deftype CustomAssoc [inner]
  ILookup
  (-lookup [_ k] (log! [:clookup k]) (get inner k))
  (-lookup [_ k nf] (log! [:clookup k]) (get inner k nf))
  IAssociative
  (-assoc [_ k v] (log! [:cassoc k v]) (CustomAssoc. (assoc inner k v))))

(defn edit-unknown-2 [m i]
  (-> m
      (assoc :a i)
      (assoc :b (+ i 1))
      (assoc :a (+ i 2))
      (update :a inc)))

(defn wrap-proxy [tag target]
  (js/Proxy. target
    #js {{:get (fn [t p r] (log! [:p-get tag (js/String p)]) (js/Reflect.get t p r))
          :has (fn [t p] (log! [:p-has tag (js/String p)]) (js/Reflect.has t p))
          :getPrototypeOf (fn [t] (log! [:p-proto tag]) (js/Reflect.getPrototypeOf t))
          :getOwnPropertyDescriptor (fn [t p] (log! [:p-desc tag (js/String p)]) (js/Reflect.getOwnPropertyDescriptor t p))}}))

(defn edit-unfused-2 [m i ka]
  (-> m
      (assoc ka i)
      (assoc :b (+ i 1))
      (assoc ka (+ i 2))
      (update ka inc)))

(defn assert-same-proxy-traps [tag mk-target]
  (reset-log!)
  (let [r-fused (try #js ["ok" (edit-unknown-2 (wrap-proxy tag (mk-target)) 5)]
                     (catch :default e #js ["err" (.-message e)]))
        log-fused (vec *log*)]
    (reset-log!)
    (let [r-unfused (try #js ["ok" (edit-unfused-2 (wrap-proxy tag (mk-target)) 5 (aget #js [:a] 0))]
                         (catch :default e #js ["err" (.-message e)]))
          log-unfused (vec *log*)]
      (assert (= log-fused log-unfused)
              (str tag " proxy trap mismatch:\n  fused:   " (pr-str log-fused)
                   "\n  unfused: " (pr-str log-unfused)))
      (reset-log!)
      (if (= (aget r-fused 0) "ok")
        (let [v (aget r-fused 1)]
          (if (instance? CustomAssoc v) (obs-map (.-inner v)) (obs-map v)))
        r-fused))))

(report "proxy-wrapping-amap" (fn []
  (assert-same-proxy-traps :am (fn [] {{:a 1 :b 2}}))))

(report "proxy-wrapping-hmap" (fn []
  (let [hm (loop [k 0 m (hash-map)] (if (< k 12) (recur (inc k) (assoc m (keyword (str "k" k)) k)) m))]
    (assert-same-proxy-traps :hm (fn [] hm)))))

(report "proxy-wrapping-custom" (fn []
  (assert-same-proxy-traps :cm (fn [] (CustomAssoc. {{:a 1}})))))

(report "proxy-wrapping-plain-throws" (fn []
  (assert-same-proxy-traps :plain (fn [] #js {{}}))))

;; A fresh literal even when js/Proxy is in the program!
(report "literal-with-proxy-in-program" (fn []
  (obs-map (-> {{:a 0}} (update :a inc) (update :a inc) (update :a inc)))))
"#
    );
    let js_adv = compile_advanced(&source);
    assert!(
        !js_adv.contains("rt$ordinaryMapForEdit("),
        "guarded ordinaryMapForEdit must be suppressed when program uses js/Proxy"
    );
    assert_same_across_levels("proxy_traps_preserved", &source);
}

#[test]
fn getters_escaping_storage_and_order_edge_cases_differential() {
    let source = format!(
        r#"{PREAMBLE}
(defn edit-unknown-2 [m i]
  (-> m
      (assoc :a i)
      (assoc :b (+ i 1))
      (assoc :a (+ i 2))
      (update :a inc)))

(defn update-after-assoc [m]
  (-> m
      (assoc :a 1)
      (update :b inc)
      (assoc :a 2)))

;; 1. Forged prototype objects with getters on internal fields
(report "forged-amap-proto-getter" (fn []
  (let [sample {{:a 1}}
        arr-key (some (fn [p] (when (js/Array.isArray (aget sample p)) p))
                      (js/Object.getOwnPropertyNames sample))
        fake (js/Object.create (.-prototype PersistentArrayMap))]
    (js/Object.defineProperty fake arr-key
      #js {{:get (fn [] (log! :forged-arr-get) #js [:a 1 :b 2]) :configurable true}})
    (obs-map (edit-unknown-2 fake 5)))))

;; 2. Escaping backing storage (public PersistentArrayMap with getters, with-meta, clone)
(report "escaping-storage-public-amap" (fn []
  (let [arr #js [:a 1 :b 2]
        _ (js/Object.defineProperty arr "0"
            #js {{:get (fn [] (log! :esc-get0) :a) :enumerable true :configurable true}})
        pub (PersistentArrayMap. {{:m 1}} 2 arr nil)
        pub-wm (with-meta pub {{:m 2}})
        pub-cl (clone pub)]
    #js [(obs-map (edit-unknown-2 pub 5))
         (obs-map (edit-unknown-2 pub-wm 5))
         (obs-map (edit-unknown-2 pub-cl 5))])))

;; 3. General updater where Global fn_expr is mutated by extra_args
(def *upd-fn* (fn [x y] (log! [:old-fn x y]) (+ x y)))
(report "global-updater-mutated-by-extra-arg" (fn []
  (set! *upd-fn* (fn [x y] (log! [:old-fn x y]) (+ x y)))
  (let [m (-> {{:a 1}}
              (update :a *upd-fn* (do (set! *upd-fn* (fn [x y] (log! [:new-fn x y]) (* x y))) 10))
              (assoc :a 99))]
    (obs-map m))))

;; 4. Let chain with nested 0 key must NOT drop the 0 key!
(defn let-chain-nested-zero [base]
  (let [m0 base
        m1 (assoc m0 :a 1)
        m2 (assoc (assoc m1 0 :zero) :a 2)]
    m2))

(report "let-chain-nested-zero-preserved" (fn []
  #js [(obs-map (let-chain-nested-zero {{:x 1}}))
       (obs-map (let-chain-nested-zero {{-0.0 :neg}}))]))

;; 5. Let chain where an initial edit has effectful base mutating a global read by intervening binding
(def *base-g* 1)
(defn let-chain-effectful-base [mk]
  (let [m0 (assoc (do (set! *base-g* 2) (mk)) :a 1)
        seen *base-g*
        m1 (assoc m0 :a 2)]
    #js [seen (obs-map m1)]))

(report "let-chain-effectful-base-order" (fn []
  (set! *base-g* 1)
  (let-chain-effectful-base (fn [] {{:a 0 :b 5}}))))

;; 6. Promotion lazy-seq key realization order vs throwing / valueOf update on another key
(report "promotion-lazy-key-vs-valueof-update" (fn []
  (let [ls (map (fn [x] (log! [:realize-key x]) x) [1 2])
        vo #js {{:valueOf (fn [] (log! :vo-b) 10)}}
        m8 (assoc {{:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6}} ls :v :b vo)]
    (obs-map (update-after-assoc m8)))))

(report "promotion-lazy-key-vs-bigint-throw" (fn []
  (let [ls (map (fn [x] (log! [:realize-key x]) x) [1 2])
        m8 (assoc {{:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6}} ls :v :b (js/BigInt 1))]
    (update-after-assoc m8))))

;; 7. Loop variable mutated via js* must not be assumed proven-numeric
(report "loop-var-mutated-by-js-star" (fn []
  (loop [i 0]
    (js* "~{{}} = BigInt(1)" i)
    (-> {{:a 1}} (assoc :a (inc i)) (assoc :a 2)))))

;; 8. Custom IHash (without IEquiv) colliding with :a vs valueOf / throwing update on :b
(deftype HashTraceOnly [h]
  IHash
  (-hash [_] (log! [:hash-only h]) h))

(report "hash-only-key-vs-valueof-update" (fn []
  (let [ha (hash :a)
        hk (HashTraceOnly. ha)
        vo #js {{:valueOf (fn [] (log! :vo-b) 10)}}
        hm (assoc (hash-map :k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8) hk :collide :b vo)]
    (obs-map (update-after-assoc hm)))))
"#
    );
    let js_adv = compile_advanced(&source);
    assert!(
        !js_adv.contains("ordinaryMapForEdit"),
        "compile-time-only fusion must never emit ordinaryMapForEdit"
    );
    assert_same_across_levels("getters_escaping_storage_and_order", &source);
}

fn run_level_with_suffix(source: &str, level: OptimizationLevel, suffix_js: &str) -> String {
    let mut host = MacroHost::new();
    let forms = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\n{source}"));
    let program = analyze_with_macros(source, &forms, &mut host)
        .unwrap_or_else(|e| panic!("analyze failed: {e}\n{source}"));
    let prepared = prepare_application(&program, ApplicationOptions::new(level));
    let js = prepared.emit_js();
    execute(&format!("{js};\n{suffix_js}"))
}

#[test]
fn external_proxy_and_accessor_receivers_without_source_proxy() {
    // Notice: NO reference to js/Proxy anywhere in the ClojureScript source!
    let source = format!(
        r#"{PREAMBLE}
(deftype CustomAssoc [inner]
  ILookup
  (-lookup [_ k] (log! [:clookup k]) (get inner k))
  (-lookup [_ k nf] (log! [:clookup k]) (get inner k nf))
  IAssociative
  (-assoc [_ k v] (log! [:cassoc k v]) (CustomAssoc. (assoc inner k v))))

(defn edit-scalar [m]
  (-> m
      (assoc :a 1)
      (assoc :b 2)
      (assoc :a 3)
      (update :a inc)))

(defn edit-scalar-unfused [m ka]
  (-> m
      (assoc ka 1)
      (assoc :b 2)
      (assoc ka 3)
      (update ka inc)))

(defn edit-let-scalar [m]
  (let [m0 m
        m1 (assoc m0 :a 1)
        m2 (assoc m1 :b 2)
        m3 (assoc m2 :a 3)]
    (update m3 :a inc)))

(defn edit-nonscalar [m v1 v2]
  (-> m
      (assoc :a v1)
      (assoc :a v2)))

(defn edit-nonscalar-unfused [m ka v1 v2]
  (-> m
      (assoc ka v1)
      (assoc ka v2)))

(set! (.-__rkApi js/globalThis)
  #js {{:editScalar edit-scalar
        :editScalarUnfused (fn [m] (edit-scalar-unfused m (aget #js [:a] 0)))
        :editLetScalar edit-let-scalar
        :editNonScalar edit-nonscalar
        :editNonScalarUnfused (fn [m v1 v2] (edit-nonscalar-unfused m (aget #js [:a] 0) v1 v2))
        :makeAmap (fn [] {{:a 10 :b 20}})
        :makeHmap (fn [] (loop [k 0 m (hash-map)] (if (< k 12) (recur (inc k) (assoc m (keyword (str "k" k)) k)) m)))
        :makeCustom (fn [] (CustomAssoc. {{:a 10}}))
        :vec1 [1]
        :vec2 [2]
        :obs (fn [v] (if (instance? CustomAssoc v) (obs-map (.-inner v)) (obs-map v)))
        :resetLog reset-log!
        :getLog (fn [] (pr-str (vec *log*)))}})"#
    );

    let external_driver = r#"
(function() {
  const api = globalThis.__rkApi;
  const sample = api.makeAmap();
  const proto = Object.getPrototypeOf(sample);
  const kindKey = Object.getOwnPropertyNames(proto).find(k => proto[k] === 28);
  const arrKey = Object.getOwnPropertyNames(sample).find(k => Array.isArray(sample[k]));

  function wrapProxy(tag, target, trapsLog) {
    return new Proxy(target, {
      get(t, p, r) { trapsLog.push(["get", tag, String(p)]); return Reflect.get(t, p, r); },
      has(t, p) { trapsLog.push(["has", tag, String(p)]); return Reflect.has(t, p); },
      getPrototypeOf(t) { trapsLog.push(["proto", tag]); return Reflect.getPrototypeOf(t); },
      getOwnPropertyDescriptor(t, p) { trapsLog.push(["desc", tag, String(p)]); return Reflect.getOwnPropertyDescriptor(t, p); }
    });
  }
  function runWithProxy(tag, mkTarget, fn) {
    api.resetLog();
    const traps = [];
    const p = wrapProxy(tag, mkTarget(), traps);
    let out;
    try {
      out = ["ok", api.obs(fn(p))];
    } catch (e) {
      out = ["err", e && e.message ? e.message : String(e)];
    }
    return { out, traps, log: api.getLog() };
  }
  function checkProxySame(tag, mkTarget, candFn, refFn) {
    const a = runWithProxy(tag, mkTarget, candFn);
    const b = runWithProxy(tag, mkTarget, refFn);
    if (JSON.stringify(a) !== JSON.stringify(b)) {
      throw new Error("proxy mismatch for " + tag + ":\n  cand=" + JSON.stringify(a) + "\n  ref =" + JSON.stringify(b));
    }
    console.log("proxy-" + tag, JSON.stringify([a.out, a.log]));
  }
  checkProxySame("amap-scalar", api.makeAmap, api.editScalar, api.editScalarUnfused);
  checkProxySame("amap-let-scalar", api.makeAmap, api.editLetScalar, api.editScalarUnfused);
  checkProxySame("hmap-scalar", api.makeHmap, api.editScalar, api.editScalarUnfused);
  checkProxySame("custom-scalar", api.makeCustom, api.editScalar, api.editScalarUnfused);
  checkProxySame("plain-scalar", () => ({}), api.editScalar, api.editScalarUnfused);
  checkProxySame(
    "amap-nonscalar",
    api.makeAmap,
    m => api.editNonScalar(m, api.vec1, api.vec2),
    m => api.editNonScalarUnfused(m, api.vec1, api.vec2)
  );

  // Accessor-backed receivers WITHOUT Proxy: getter on kindKey and on forged arrKey
  function runAccessorKind(mkBase, fn) {
    api.resetLog();
    let count = 0;
    const obj = Object.create(mkBase());
    Object.defineProperty(obj, kindKey, {
      get() { count++; return Object.getPrototypeOf(obj)[kindKey]; },
      configurable: true
    });
    let out;
    try {
      out = ["ok", api.obs(fn(obj))];
    } catch (e) {
      out = ["err", e && e.message ? e.message : String(e)];
    }
    return { out, count, log: api.getLog() };
  }
  function checkAccessorKind(tag, mkBase, candFn, refFn) {
    const a = runAccessorKind(mkBase, candFn);
    const b = runAccessorKind(mkBase, refFn);
    if (JSON.stringify(a) !== JSON.stringify(b)) {
      throw new Error("accessor-kind mismatch for " + tag + ":\n  cand=" + JSON.stringify(a) + "\n  ref =" + JSON.stringify(b));
    }
    console.log("accessor-kind-" + tag, JSON.stringify([a.out, a.log]));
  }
  checkAccessorKind("custom", api.makeCustom, api.editScalar, api.editScalarUnfused);
  checkAccessorKind("plain", () => ({}), api.editScalar, api.editScalarUnfused);

  function runAccessorArr(fn) {
    api.resetLog();
    let count = 0;
    const fake = Object.create(proto);
    Object.defineProperty(fake, arrKey, {
      get() { count++; return sample[arrKey].slice(); },
      configurable: true
    });
    let out;
    try {
      out = ["ok", api.obs(fn(fake))];
    } catch (e) {
      out = ["err", e && e.message ? e.message : String(e)];
    }
    return { out, count, log: api.getLog() };
  }
  const arrCand = runAccessorArr(m => api.editNonScalar(m, api.vec1, api.vec2));
  const arrRef = runAccessorArr(m => api.editNonScalarUnfused(m, api.vec1, api.vec2));
  if (JSON.stringify(arrCand) !== JSON.stringify(arrRef)) {
    throw new Error("accessor-arr mismatch:\n  cand=" + JSON.stringify(arrCand) + "\n  ref =" + JSON.stringify(arrRef));
  }
  console.log("accessor-arr-nonscalar", JSON.stringify([arrCand.out, arrCand.count, arrCand.log]));
})();
"#;

    let none = run_level_with_suffix(&source, OptimizationLevel::None, external_driver);
    let prepare = run_level_with_suffix(&source, OptimizationLevel::Prepare, external_driver);
    let advanced = run_level_with_suffix(&source, OptimizationLevel::Advanced, external_driver);
    assert_eq!(none, prepare, "Prepare diverged from None");
    assert_eq!(
        none, advanced,
        "Advanced diverged from None\n--- None ---\n{none}\n--- Advanced ---\n{advanced}"
    );
}

#[test]
fn mutable_global_reads_preserved_across_dispatch() {
    let source = format!(
        r#"{PREAMBLE}
(def *g* 0)

(deftype MutAssoc [inner]
  IAssociative
  (-assoc [_ k v]
    (log! [:mut-assoc k v *g*])
    (set! *g* (inc *g*))
    (MutAssoc. (assoc inner k v))))

(defn chain-global-assoc [m]
  (-> m (assoc :a 1) (assoc :a *g*)))

(defn let-global-intervening [m]
  (let [m0 m
        m1 (assoc m0 :a 1)
        seen *g*
        m2 (assoc m1 :a *g*)]
    #js [seen (if (instance? MutAssoc m2) (obs-map (.-inner m2)) (obs-map m2))]))

(defn chain-global-update [m]
  (-> m (assoc :a 1) (update :a + *g*) (assoc :a *g*)))

(report "custom-assoc-mutates-global" (fn []
  (set! *g* 0)
  (let [r (chain-global-assoc (MutAssoc. {{}}))]
    #js [*g* (obs-map (.-inner r))])))

(report "custom-assoc-intervening-let-global" (fn []
  (set! *g* 0)
  (let-global-intervening (MutAssoc. {{}}))))

(report "custom-assoc-update-global" (fn []
  (set! *g* 0)
  (let [r (chain-global-update (MutAssoc. {{}}))]
    #js [*g* (obs-map (.-inner r))])))

(report "fresh-literal-let-global-order" (fn []
  (set! *g* 10)
  (let [m0 {{:a *g*}}
        _ (set! *g* 20)
        m1 (assoc m0 :b *g*)
        _ (set! *g* 30)
        m2 (assoc m1 :a *g*)]
    (obs-map m2))))

(report "fresh-literal-valueof-mutates-global" (fn []
  (set! *g* 0)
  (let [vo #js {{:valueOf (fn [] (set! *g* 7) 10)}}
        m0 {{:a vo}}
        m1 (update m0 :a inc)
        seen *g*
        m2 (assoc m1 :a *g*)]
    #js [seen (obs-map m2)])))
"#
    );
    assert_same_across_levels("mutable_global_reads", &source);
}

#[test]
fn replaceable_core_updater_captured_before_arguments() {
    let source = format!(
        r#"{PREAMBLE}
(report "replaceable-core-add-captured-before-extra-args" (fn []
  (let [orig-add cljs.core/+]
    (try
      (obs-map (-> {{:a 1}}
                   (update :a + (do (set! cljs.core/+ (fn [x y] (log! [:new-add x y]) 99)) 10))
                   (update :a inc)))
      (finally
        (set! cljs.core/+ orig-add))))))

(report "replaceable-core-mul-in-let-chain" (fn []
  (let [orig-mul cljs.core/*]
    (try
      (let [m0 {{:a 2}}
            m1 (update m0 :a * (do (set! cljs.core/* (fn [x y] 500)) 3))
            m2 (update m1 :a inc)]
        (obs-map m2))
      (finally
        (set! cljs.core/* orig-mul))))))
"#
    );
    assert_same_across_levels("replaceable_core_updater", &source);
}

#[test]
fn empty_map_roots_read_the_replaceable_singleton() {
    let source = r#"
(set! cljs.core/PersistentArrayMap #js {:EMPTY 42})
(set! (.-editEmpty js/globalThis)
      #js [(fn [x] (-> {} (assoc :a x) (assoc :a x)))
           (fn [x] (let [m {} n (assoc m :a x)] (assoc n :a x)))
           (fn [x] (-> (with-meta {} {:tag x}) (assoc :a x) (assoc :a x)))
           (fn [x] (-> ^:tag {} (assoc :a x) (assoc :a x)))])
"#;
    let driver = r#"
for (const edit of globalThis.editEmpty) {
  try { edit(7); console.log("returned"); }
  catch (e) { console.log("threw"); }
}
"#;
    let reference = run_level_with_suffix(source, OptimizationLevel::None, driver);
    assert_eq!(reference.trim(), "threw\nthrew\nthrew\nthrew");
    for level in [OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        assert_eq!(
            run_level_with_suffix(source, level, driver),
            reference,
            "{level:?}"
        );
    }
}

#[test]
fn replaced_with_meta_runs_before_edits() {
    let source = r#"
(set! cljs.core/with-meta (fn [v m] (js/console.log "metadata") {:a 40}))
(set! (.-editMeta js/globalThis)
      #js [(fn [x] (:a (-> (with-meta {:a x} :tag) (update :a inc) (update :a inc))))
           (fn [x] (:a (-> ^:tag {:a x} (update :a inc) (update :a inc))))])
"#;
    let driver = "for (const edit of globalThis.editMeta) console.log(edit(0));";
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        assert_eq!(
            run_level_with_suffix(source, level, driver).trim(),
            "metadata\n42\nmetadata\n42",
            "{level:?}"
        );
    }
}

#[test]
fn dynamic_literal_keeps_overwritten_calls_and_throws_in_order() {
    let source = r#"
(set! (.-editDynamic js/globalThis)
      (fn [x f]
        (let [m {:a x :b 3}
              n (update m :a (f "callee") (f "arg"))
              mid (f "middle")
              p (assoc n :a (f "overwrite"))
              q (dissoc p :a)]
          (pr-str (-> q (assoc :a mid) (update :a inc))))))
"#;
    let driver = r#"
for (const fail of [false, true]) {
  try {
    console.log(globalThis.editDynamic(7, tag => {
      console.log(tag);
      if (tag === "callee") return (x,y) => {
        console.log(x,y);
        if (fail) throw Error("stop");
        return x+y;
      };
      return 2;
    }));
  } catch (e) { console.log(e.message); }
}
"#;
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        assert_eq!(
            run_level_with_suffix(source, level, driver).trim(),
            "callee\narg\n7 2\nmiddle\noverwrite\n{:b 3, :a 3}\ncallee\narg\n7 2\nstop",
            "{level:?}"
        );
    }
}
#[test]
fn pooled_map_edits_observe_shared_storage() {
    // Advanced interns equal literals. Mutate through a different site and
    // compare with an ordinary dynamic-key update in the same emitted program.
    let source = r#"
(set! (.-shared js/globalThis) {:a 1})
(set! (.-editShared js/globalThis)
      #js [(fn [k] (:a (-> {:a 1} (update k inc) (update k inc))))
           (fn [k] (:a (-> {:a 1} (update :a inc) (update :a inc))))
           (fn [k] (let [m {:a 1} n (update m :a inc)] (:a (update n :a inc))))
           (fn [k] (:a (-> (with-meta {:a 1} {:tag k}) (update :a inc) (update :a inc))))
           (fn [k] (:a (-> ^:tag {:a 1} (update :a inc) (update :a inc))))])
"#;
    let driver = r#"
const backing = Object.values(globalThis.shared).find(Array.isArray);
backing[1] = 40;
for (const edit of globalThis.editShared) console.log(edit(backing[0]));
"#;
    assert_eq!(
        run_level_with_suffix(source, OptimizationLevel::Advanced, driver).trim(),
        "42\n42\n42\n42\n42"
    );
}

#[test]
fn fused_overwrites_keep_call_getters_arguments_and_old_values() {
    let source = r#"
(set! (.-edit js/globalThis)
  (fn [x f arg]
    (let [a {:a x :b 1}
          b (update a :a f (arg 1))
          c (update b :b f (arg 2))
          d (update c :a f (arg 3))
          e (assoc d :a (arg 4) :a (arg 5))
          g (dissoc e :b :b)
          h (update g :b f (arg 6))]
      (pr-str h))))
"#;
    let js = compile_advanced(source);
    assert_eq!(unfused_updates(&js), 0);
    for site in ["rt$assocSite(", "rt$dissocSite("] {
        assert!(!js.contains(site), "unexpected unfused {site}");
    }
    assert_eq!(js.matches("rt$arrayMapOfLiteral(").count(), 1);
    let driver = r#"
const updater = {
  get call() {
    console.log("get");
    return (receiver, old, n) => {
      console.log(receiver, old, n);
      return old + n;
    };
  }
};
console.log(globalThis.edit(10, updater, n => { console.log("arg", n); return n; }));
"#;
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        assert_eq!(
            run_level_with_suffix(source, level, driver).trim(),
            "arg 1\nget\nnull 10 1\narg 2\nget\nnull 1 2\narg 3\nget\nnull 11 3\narg 4\narg 5\narg 6\nget\nnull null 6\n{:a 5, :b 6}",
            "{level:?}"
        );
    }
}

#[test]
fn rejected_suffix_after_two_repeated_updates_stays_flat() {
    let mut source = String::from("(defn run [x k] (let [m0 {:a x}\n");
    for i in 0..2048 {
        let key = if i == 2 { "k" } else { ":a" };
        writeln!(source, "m{} (update m{i} {key} inc)", i + 1).unwrap();
    }
    source.push_str("] m2048)) (js/console.log (:a (run 1 :a)) (:a (run 1 :b)))");
    let js = compile_advanced(&source);
    assert_eq!(js.matches("rt$updateSite3(").count(), 2046);
    assert_eq!(unfused_updates(&js), 2046);
    assert_eq!(execute(&format!("{js};")).trim(), "2049 2048");
}

#[test]
fn repeated_assocs_evaluate_even_overwritten_values() {
    let source = r#"
(defn put [f] (-> {:a 1} (assoc :a (f 2)) (assoc :a (f 3))))
(js/console.log (:a (put (fn [x] (js/console.log x) x))))
"#;
    let js = compile_advanced(source);
    assert!(!js.contains("rt$assocSite(") && !js.contains("rt$assoc("));
    assert_eq!(js.matches("rt$arrayMapOfLiteral(").count(), 1);
    assert_eq!(execute(&format!("{js};")).trim(), "2\n3\n3");
}

#[test]
fn explicit_core_call_dispatch_survives_overwrites_and_promotion() {
    let source = r#"
(defn edit [x]
  (-> {:a x :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8}
      (update :a inc)
      (update :a inc)
      (assoc :a 99 :ninth 9)
      (dissoc :ninth)))
(js/Object.defineProperty inc "call"
  #js {:configurable true
       :value (fn [_ x] (js/console.log x) (+ x 5))})
(try
  (let [result (edit 10)]
    (js/console.log (:a result) (instance? PersistentHashMap result)))
  (finally (js-delete inc "call")))
"#;
    let js = compile_advanced(source);
    assert_eq!(unfused_updates(&js), 0);
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        assert_eq!(
            run_level(source, level).trim(),
            "10\n15\n99 true",
            "{level:?}"
        );
    }
}

#[test]
fn repeated_numeric_updates_respect_escaped_functions_and_coercion() {
    let body = r#"
(set! (.-edit js/globalThis)
  (fn [x] (:a (-> {:a x :b 3} (update :a inc) (update :a dec) (update :a inc)))))
"#;
    let source = format!("(set! (.-escaped js/globalThis) inc)\n{body}");
    let driver = r#"
globalThis.escaped.call = (_, x) => { console.log("inc", x); return x + 5; };
console.log(globalThis.edit(10));
"#;
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        assert_eq!(
            run_level_with_suffix(&source, level, driver).trim(),
            "inc 10\ninc 14\n19"
        );
    }
    let js = compile_advanced(body);
    assert_eq!(unfused_updates(&js), 0);
    assert_eq!(js.matches(r#"(rt$inc)["call"](null,"#).count(), 2);
    assert_eq!(js.matches(r#"(rt$dec)["call"](null,"#).count(), 1);
    let driver = r#"
console.log(globalThis.edit({valueOf() { console.log("coerce"); return 10; }}));
console.log(globalThis.edit(9007199254740992));
try { globalThis.edit(2n); } catch (e) { console.log(e.name); }
"#;
    assert_eq!(
        run_level_with_suffix(body, OptimizationLevel::Advanced, driver).trim(),
        "coerce\n11\n9007199254740992\nTypeError"
    );
}

#[test]
fn repeated_increments_look_up_inherited_call_after_coercion() {
    let source = r#"
(set! (.-edit js/globalThis)
  (fn [x] (-> {:a x} (update :a inc) (update :a inc))))
(set! (.-observe js/globalThis) (fn [m] (:a m)))
"#;
    let js = compile_advanced(source);
    assert_eq!(js.matches("rt$repeatUpdateLiteral(").count(), 1);
    assert_eq!(unfused_updates(&js), 0);
    let driver = r#"
const original = Function.prototype.call;
let result;
try {
  result = globalThis.edit({valueOf() {
    Function.prototype.call = function(_, old) {
      // Leave unrelated runtime calls (e.g. seq on a map) alone.
      if (typeof old === "number") return old + 100;
      return Reflect.apply(original, this, arguments);
    };
    return 10;
  }});
} finally {
  Function.prototype.call = original;
}
console.log(globalThis.observe(result));
"#;
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        assert_eq!(
            run_level_with_suffix(source, level, driver).trim(),
            "111",
            "{level:?}"
        );
    }
}

#[test]
fn repeated_core_calls_update_only_the_selected_slot_in_order() {
    let source = r#"
(defn mark [x] (js/console.log x) x)
(defn edit [x]
  (-> {:first (mark 1) :target x :last (mark 3)}
      (update :target dec)
      (update :target dec)
      (update :target dec)))
(js/Object.defineProperty dec "call"
  #js {:configurable true
       :get (fn [] (js/console.log "get")
              (fn [_ x] (js/console.log x) (- x 1)))})
(try
  (js/console.log (pr-str (edit 10)))
  (finally (js-delete dec "call")))
"#;
    assert!(compile_advanced(source).contains("rt$repeatUpdateLiteral("));
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        assert_eq!(
            run_level(source, level).trim(),
            "1\n3\nget\n10\nget\n9\nget\n8\n{:first 1, :target 7, :last 3}",
            "{level:?}"
        );
    }
}
