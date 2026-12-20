//! Differential tests for persistent collection edits across optimization levels
//! (`none`, `prepare`, `advanced`) for the `collection-edit-fusion` group
//! (light-cljs-1264).
//!
//! Every hand-written and generated case runs inside an isolated case runner at
//! `OptimizationLevel::None` (the ordinary oracle), `Prepare`, and `Advanced`,
//! recording a canonical observation of:
//! - values, counts, collection kinds/representations, and hash consistency
//! - identity relationships (`identical?` on retained keys, values, snapshots)
//! - metadata (`meta` on bases, retained snapshots, and results)
//! - exact iteration order (`seq` entries, `keys`, `vals`, `reduce-kv`)
//! - retained snapshots (verified untouched after further independent edits)
//! - thrown errors (category, message, `ex-data`) and partial effect logs
//! - source-order effect logs across operands, updaters, comparators and hooks
//!
//! Replay a single generated seed with `LIGHT_CLJS_EDIT_DIFF_SEED=<u64>`, or
//! override the total seed count with `LIGHT_CLJS_EDIT_DIFF_COUNT=<n>`.
use super::optimization::execute;
use light_cljs::{
    ApplicationOptions, MacroHost, OptimizationLevel, analyze_with_macros, parse,
    prepare_application,
};
use std::collections::BTreeMap;
use std::fmt::Write;

const RESULT_PREFIX: &str = "__PCE_DIFF__ ";

/// Shared ClojureScript observation and helper preamble used by every
/// differential suite. Captures ordered map entries (not sorted), metadata,
/// representation kinds, hash consistency, identity checks, effect logs, and
/// thrown error categories/messages.
const COMMON_PREAMBLE: &str = r#"
(def *log-arr* (js/Array.))
(defn reset-log! [] (set! (.-length *log-arr*) 0) nil)
(defn log! [x] (.push *log-arr* x) x)
(defn read-log [] (vec *log-arr*))
(defn eff [tag v] (log! tag) v)

(deftype CollideKey [id tag h]
  IHash
  (-hash [_] h)
  IEquiv
  (-equiv [_ other]
    (and (instance? CollideKey other) (= id (.-id other)))))

(deftype TraceKey [id tag h throw-hash? throw-equiv?]
  IHash
  (-hash [_]
    (log! [:hash tag])
    (when throw-hash? (throw (ex-info "hash-boom" {:tag tag :id id})))
    h)
  IEquiv
  (-equiv [_ other]
    (log! [:equiv tag (if (instance? TraceKey other) (.-tag other) other)])
    (when throw-equiv? (throw (ex-info "equiv-boom" {:tag tag :id id})))
    (and (instance? TraceKey other) (= id (.-id other)))))

(defrecord EditRec [a b])

(deftype CustomMap [inner tag]
  ICounted
  (-count [_] (count inner))
  ILookup
  (-lookup [_ k] (log! [:lookup tag k]) (get inner k))
  (-lookup [_ k nf] (log! [:lookup tag k]) (get inner k nf))
  IAssociative
  (-contains-key? [_ k] (contains? inner k))
  (-assoc [_ k v]
    (log! [:custom-assoc tag k v])
    (CustomMap. (assoc inner k v) tag))
  IMap
  (-dissoc [_ k]
    (log! [:custom-dissoc tag k])
    (CustomMap. (dissoc inner k) tag))
  ICollection
  (-conj [_ entry]
    (log! [:custom-conj tag entry])
    (CustomMap. (conj inner entry) tag))
  ISeqable
  (-seq [_] (seq inner))
  IMeta
  (-meta [_] (log! [:custom-meta tag]) (meta inner))
  IWithMeta
  (-with-meta [_ m] (CustomMap. (with-meta inner m) tag)))

(defn obs-kind [x]
  (cond
    (nil? x) "nil"
    (instance? CollideKey x) "collide-key"
    (instance? TraceKey x) "trace-key"
    (instance? CustomMap x) "custom-map"
    (instance? PersistentArrayMap x) "array-map"
    (instance? PersistentHashMap x) "hash-map"
    (instance? PersistentTreeMap x) "tree-map"
    (record? x) "record"
    (map? x) "map"
    (instance? Subvec x) "subvec"
    (vector? x) "vector"
    (set? x) "set"
    (list? x) "list"
    (seq? x) "seq"
    (keyword? x) "keyword"
    (symbol? x) "symbol"
    (number? x) (cond
                  (js/Number.isNaN x) "nan"
                  (js/Object.is x -0.0) "neg-zero"
                  :else "number")
    (string? x) "string"
    (boolean? x) "boolean"
    :else "other"))

(declare obs-val)

(defn obs-seq [xs]
  (let [out (js/Array.)]
    (loop [s (seq xs)]
      (when s
        (.push out (obs-val (first s)))
        (recur (next s))))
    out))

(defn obs-arr [arr]
  (let [out (js/Array.)
        n (.-length arr)]
    (loop [i 0]
      (when (< i n)
        (.push out (obs-val (aget arr i)))
        (recur (inc i))))
    out))

(defn obs-val [x]
  (let [k (obs-kind x)]
    (case k
      "nil" nil
      "nan" #js ["nan"]
      "neg-zero" #js ["neg-zero"]
      ("number" "string" "boolean") x
      "keyword" #js ["kw" (namespace x) (name x)]
      "symbol" #js ["sym" (namespace x) (name x)]
      "collide-key" #js ["ck" (.-id x) (.-tag x) (.-h x)]
      "trace-key" #js ["tk" (.-id x) (.-tag x) (.-h x)]
      "custom-map" #js ["custom-map" (.-tag x) (obs-val (.-inner x))]
      ("array-map" "hash-map" "tree-map" "record" "map")
      (let [entries (let [acc (js/Array.)]
                      (loop [s (seq x)]
                        (when s
                          (let [e (first s)]
                            (.push acc #js [(obs-val (key e)) (obs-val (val e))])
                            (recur (next s)))))
                      acc)
            ks (obs-seq (keys x))
            vs (obs-seq (vals x))
            rkv (let [acc (js/Array.)]
                  (when (satisfies? IKVReduce x)
                    (reduce-kv (fn [_ kk vv] (.push acc #js [(obs-val kk) (obs-val vv)]) nil) nil x))
                  acc)
            rebuilt (into (hash-map) (seq x))
            hash-ok (= (hash x) (hash rebuilt))]
        #js [k (count x) (obs-val (meta x)) hash-ok entries ks vs rkv])
      ("vector" "subvec")
      (let [items (obs-seq x)
            hash-ok (= (hash x) (hash (vec x)))]
        #js [k (count x) (obs-val (meta x)) hash-ok items])
      ("list" "seq")
      #js [k (count x) (obs-val (meta x)) (obs-seq x)]
      "set"
      #js [k (count x) (obs-val (meta x)) (obs-seq (seq x))]
      #js ["other" (pr-str x)])))

(defn assertion-error? [e]
  (and (instance? js/Error e)
       (not (instance? ExceptionInfo e))
       (string? (.-message e))
       (.startsWith (.-message e) "Assert failed:")))

(defn obs-err [e]
  (when (assertion-error? e)
    (throw e))
  (cond
    (instance? ExceptionInfo e)
    #js ["ex-info" (ex-message e) (obs-val (ex-data e))]
    (instance? js/TypeError e) #js ["type-error" (.-message e)]
    (instance? js/RangeError e) #js ["range-error" (.-message e)]
    (instance? js/Error e) #js ["error" (.-message e)]
    :else #js ["thrown" (obs-val e)]))

(defn run-case [id f]
  (reset-log!)
  (let [res (f)
        log-snapshot (obs-arr *log-arr*)
        outcome #js ["ok" (obs-val res)]]
    (js/console.log "__PCE_DIFF__" (js/JSON.stringify #js [id outcome log-snapshot]))))

(defn run-error-case [id f]
  (reset-log!)
  (let [outcome (try
                  (let [v (f)]
                    #js ["no-err" v])
                  (catch :default e
                    #js ["err" (obs-err e)]))
        log-snapshot (obs-arr *log-arr*)]
    (when (= (aget outcome 0) "no-err")
      (throw (js/Error. (str "Expected error did not occur in case " id ": " (pr-str (aget outcome 1))))))
    (js/console.log "__PCE_DIFF__" (js/JSON.stringify #js [id outcome log-snapshot]))))

(defn hamt-of
  "Build a PersistentHashMap of `n` keyword keys :k0 .. :k(n-1)."
  [n]
  (loop [i 0 m (hash-map)]
    (if (< i n)
      (recur (inc i) (assoc m (keyword (str "k" i)) i))
      m)))

;; Variadic assoc batches only tagged HAMTs with at least three keys.
(defn tagged-hamt [n] (with-meta (hamt-of n) {:tag :batch}))

(defn vec-of [n]
  (loop [i 0 v []]
    (if (< i n)
      (recur (inc i) (conj v i))
      v)))
"#;

struct DiffCase {
    id: String,
    body: String,
    expect_error: bool,
}

impl DiffCase {
    fn new(id: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            body: body.into(),
            expect_error: false,
        }
    }

    fn expecting_error(id: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            body: body.into(),
            expect_error: true,
        }
    }
}

fn compile_and_run_level(source: &str, level: OptimizationLevel) -> BTreeMap<String, String> {
    let mut host = MacroHost::new();
    let forms = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\n{source}"));
    let program = analyze_with_macros(source, &forms, &mut host)
        .unwrap_or_else(|e| panic!("analyze failed: {e}\n{source}"));
    let prepared = prepare_application(&program, ApplicationOptions::new(level));
    let js = prepared.emit_js();
    let stdout = execute(&format!("{js};"));
    let mut out = BTreeMap::new();
    for line in stdout.lines() {
        if let Some(payload) = line.strip_prefix(RESULT_PREFIX) {
            let trimmed = payload.trim();
            // Format is ["case-id", outcome, log]. Extract id cleanly.
            let rest = trimmed
                .strip_prefix("[\"")
                .unwrap_or_else(|| panic!("malformed observation line: {trimmed}"));
            let end_id = rest
                .find('"')
                .unwrap_or_else(|| panic!("missing case id end: {trimmed}"));
            let id = rest[..end_id].to_owned();
            let prev = out.insert(id.clone(), trimmed.to_owned());
            assert!(prev.is_none(), "duplicate differential case id: {id}");
        }
    }
    out
}

fn assert_differential_suite(
    suite_name: &str,
    extra_preamble: &str,
    cases: &[DiffCase],
) -> BTreeMap<String, String> {
    let mut source = String::with_capacity(COMMON_PREAMBLE.len() + extra_preamble.len() + 4096);
    source.push_str(COMMON_PREAMBLE);
    source.push('\n');
    source.push_str(extra_preamble);
    source.push('\n');
    for case in cases {
        let runner = if case.expect_error {
            "run-error-case"
        } else {
            "run-case"
        };
        writeln!(source, "({runner} \"{}\" (fn [] {}))", case.id, case.body).unwrap();
    }

    let oracle = compile_and_run_level(&source, OptimizationLevel::None);
    assert_eq!(
        oracle.len(),
        cases.len(),
        "{suite_name}: oracle missed cases (got {}, expected {})",
        oracle.len(),
        cases.len()
    );
    for case in cases {
        let expected_prefix = if case.expect_error {
            format!("[\"{}\",[\"err\",", case.id)
        } else {
            format!("[\"{}\",[\"ok\",", case.id)
        };
        let observed = &oracle[&case.id];
        assert!(
            observed.starts_with(&expected_prefix),
            "{suite_name}: case `{}` produced unexpected outcome prefix\nexpected prefix: {expected_prefix}\nobserved: {observed}",
            case.id
        );
    }

    for level in [OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        let actual = compile_and_run_level(&source, level);
        assert_eq!(
            actual.len(),
            cases.len(),
            "{suite_name}: {level} missed cases (got {}, expected {})",
            actual.len(),
            cases.len()
        );
        for case in cases {
            let expected = &oracle[&case.id];
            let got = &actual[&case.id];
            assert_eq!(
                got, expected,
                "{suite_name} mismatch for case `{}` at {level} vs none\nsource:\n{}\nnone:   {expected}\n{level}: {got}",
                case.id, case.body
            );
        }
    }

    oracle
}

// ---------------------------------------------------------------------------
// 1. Token-free array-map copy differential tests
// ---------------------------------------------------------------------------

#[test]
fn array_map_token_free_copy_differential() {
    let cases = vec![
        DiffCase::new(
            "amap-scalar-batch-and-promotion",
            r#"(let [original (CollideKey. 1 :old 42)
                     equal (CollideKey. 1 :new 42)
                     base (with-meta (array-map original 0 1 1 2 2) :origin)
                     a (assoc base equal 10 1 11 3 13 3 14 nil 15 "k" 16)
                     b (assoc base 3 13 4 14 5 15 6 16 7 17 7 27)
                     promoted (assoc base 3 13 4 14 5 15 6 16 7 17 7 27 8 18 9 19)
                     smaller (dissoc promoted 8 9)
                     from-nil (assoc nil 0 10 1 11 0 12 2 13 nil 14)]
                 (assert (identical? original (key (find a equal))))
                 (assert (= [original 1 2 3 nil "k"] (vec (keys a))))
                 (assert (= [10 11 2 14 15 16] (vec (vals a))))
                 (assert (instance? PersistentArrayMap b))
                 (assert (instance? PersistentHashMap smaller))
                 (assert (= b smaller))
                 (assert (= 19 (get promoted 9)))
                 (assert (= :origin (meta promoted) (meta b) (meta a)))
                 (assert (= 0 (get base original)))
                 (assert (= {0 12 1 11 2 13 nil 14} from-nil))
                 [base a b promoted smaller from-nil])"#,
        ),
        DiffCase::expecting_error(
            "amap-scalar-batch-then-throwing-key",
            r#"(try
                 (assoc (array-map 0 0) 0 10 1 11 2 12 3 13 4 14
                        (TraceKey. 7 :boom 7 false true) (eff :value 15)
                        6 (eff :last 16))
                 (catch :default e
                   (assert (= "equiv-boom" (ex-message e)))
                   (assert (= [:value :last [:equiv :boom 0]] (read-log)))
                   (throw e)))"#,
        ),
        DiffCase::new(
            "amap-empty-and-nil-multi-assoc",
            r#"(let [m0 (with-meta {} {:m 0})
                     v1 (assoc m0 :a 1 :b 2 :c 3)
                     c1 (-> m0 (assoc :a 1) (assoc :b 2) (assoc :c 3))
                     n1 (assoc nil :a 1 :b 2 :c 3)
                     n2 (-> nil (assoc :a 1) (assoc :b 2) (assoc :c 3))]
                 (assert (instance? PersistentArrayMap v1))
                 (assert (instance? PersistentArrayMap c1))
                 (assert (= v1 c1 n1 n2))
                 (assert (= (meta v1) {:m 0}))
                 (assert (= (meta c1) {:m 0}))
                 (assert (nil? (meta n1)))
                 (assert (not (identical? m0 v1)))
                 {:m0 m0 :v1 v1 :c1 c1 :n1 n1 :n2 n2})"#,
        ),
        DiffCase::new(
            "amap-overwrite-key-identity-order-meta",
            r#"(let [k1 (with-meta [1] {:orig true})
                     k1-eq (with-meta [1] {:new true})
                     k2 (CollideKey. :x :orig 77)
                     k2-eq (CollideKey. :x :new 77)
                     vobj #js {:v 1}
                     base (with-meta (array-map k1 :v1 :mid 2 k2 :v2) {:tag :base})
                     res-var (assoc base k1-eq :v1b k2-eq vobj :tail 9)
                     res-chain (-> base (assoc k1-eq :v1b) (assoc k2-eq vobj) (assoc :tail 9))]
                 (assert (instance? PersistentArrayMap res-var))
                 (assert (instance? PersistentArrayMap res-chain))
                 (assert (identical? k1 (key (find res-var k1-eq))))
                 (assert (identical? k2 (key (find res-var k2-eq))))
                 (assert (identical? k1 (key (find res-chain k1-eq))))
                 (assert (identical? k2 (key (find res-chain k2-eq))))
                 (assert (identical? vobj (get res-var k2-eq)))
                 (assert (identical? vobj (get res-chain k2-eq)))
                 (assert (= (meta res-var) {:tag :base}))
                 (assert (= (meta res-chain) {:tag :base}))
                 {:base base :var res-var :chain res-chain})"#,
        ),
        DiffCase::new(
            "amap-repeated-keys-and-nil-keys",
            r#"(let [base (with-meta {:a 1 nil :n0 :b 2} {:m :r})
                     r1 (assoc base :a 10 :c 30 :a 100 nil :n1 :c 300)
                     r2 (-> base (assoc :a 10) (assoc :c 30) (assoc :a 100) (assoc nil :n1) (assoc :c 300))
                     r3 (assoc base :x nil :y false :z 0)]
                 (assert (= r1 r2))
                 (assert (= (vec (keys r1)) (vec (keys r2))))
                 {:base base :r1 r1 :r2 r2 :r3 r3})"#,
        ),
        DiffCase::new(
            "amap-stay-at-8-threshold",
            r#"(let [m5 (with-meta {:a 1 :b 2 :c 3 :d 4 :e 5} {:at 5})
                     m8-var (assoc m5 :f 6 :g 7 :h 8)
                     m8-chain (-> m5 (assoc :f 6) (assoc :g 7) (assoc :h 8))
                     m8-upd-var (assoc m8-var :a 11 :d 44 :h 88 :b 22)
                     m8-upd-chain (-> m8-chain (assoc :a 11) (assoc :d 44) (assoc :h 88) (assoc :b 22))]
                 (assert (instance? PersistentArrayMap m8-var))
                 (assert (instance? PersistentArrayMap m8-chain))
                 (assert (instance? PersistentArrayMap m8-upd-var))
                 (assert (instance? PersistentArrayMap m8-upd-chain))
                 {:m5 m5 :m8-var m8-var :m8-chain m8-chain :upd-var m8-upd-var :upd-chain m8-upd-chain})"#,
        ),
        DiffCase::new(
            "amap-cross-8-permanently-and-temporarily",
            r#"(let [m7 (with-meta {:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7} {:at 7})
                     p-var (assoc m7 :k8 8 :k9 9)
                     p-chain (-> m7 (assoc :k8 8) (assoc :k9 9))
                     ;; Temporarily cross 8 entries (7 -> 9 -> 7): must stay HAMT!
                     temp-var (-> (assoc m7 :k8 8 :k9 9) (dissoc :k8 :k9))
                     temp-chain (-> m7 (assoc :k8 8) (assoc :k9 9) (dissoc :k8) (dissoc :k9))
                     ;; Also 8 keys + 1 existing + 1 new -> 9 keys (HAMT)
                     m8 (assoc m7 :k8 8)
                     m9-var (assoc m8 :k1 100 :k9 9)
                     m9-chain (-> m8 (assoc :k1 100) (assoc :k9 9))]
                 (assert (instance? PersistentArrayMap m7))
                 (assert (instance? PersistentArrayMap m8))
                 (assert (instance? PersistentHashMap p-var))
                 (assert (instance? PersistentHashMap p-chain))
                 (assert (instance? PersistentHashMap temp-var))
                 (assert (instance? PersistentHashMap temp-chain))
                 (assert (instance? PersistentHashMap m9-var))
                 (assert (instance? PersistentHashMap m9-chain))
                 {:m7 m7 :p-var p-var :p-chain p-chain
                  :temp-var temp-var :temp-chain temp-chain
                  :m9-var m9-var :m9-chain m9-chain})"#,
        ),
        DiffCase::new(
            "amap-multi-dissoc-and-mixed-chains",
            r#"(let [base (with-meta {:a 1 :b 2 :c 3 :d 4 :e 5 :f 6} {:tag :d})
                     d1 (dissoc base :b :missing :e :b)
                     d2 (-> base (dissoc :b) (dissoc :missing) (dissoc :e) (dissoc :b))
                     d-empty (dissoc base :a :b :c :d :e :f)
                     d-nil (dissoc nil :a :b)
                     mixed (-> base
                               (assoc :g 7)
                               (dissoc :c)
                               (update :a + 10)
                               (assoc :b 20 :h 8)
                               (dissoc :d :missing)
                               (update :g (fnil inc 0)))]
                 (assert (instance? PersistentArrayMap d1))
                 (assert (instance? PersistentArrayMap d2))
                 (assert (empty? d-empty))
                 (assert (nil? d-nil))
                 {:base base :d1 d1 :d2 d2 :d-empty d-empty :d-nil d-nil :mixed mixed})"#,
        ),
        DiffCase::new(
            "amap-retained-snapshots-and-branching-edits",
            r#"(let [base (with-meta {:a 1 :b 2 :c 3} {:v 0})
                     s1 (assoc base :d 4 :e 5)
                     s2 (assoc base :d 40 :f 60)
                     s1b (assoc s1 :a 100 :g 7)
                     s2b (dissoc (assoc s2 :b 200) :c)
                     base2 (assoc base :a 999 :z 0)]
                 (assert (= base {:a 1 :b 2 :c 3}))
                 (assert (= s1 {:a 1 :b 2 :c 3 :d 4 :e 5}))
                 (assert (= s2 {:a 1 :b 2 :c 3 :d 40 :f 60}))
                 {:base base :s1 s1 :s2 s2 :s1b s1b :s2b s2b :base2 base2})"#,
        ),
        DiffCase::new(
            "amap-public-constructor-and-numeric-edge-keys",
            r#"(let [pub (PersistentArrayMap. {:pub true} 2 #js [:a 1 :b 2] nil)
                     pub2 (assoc pub :c 3 :a 10)
                     pub-chain (-> pub (assoc :c 3) (assoc :a 10))
                     big-amap (array-map :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 :k9 9)
                     big-amap2 (assoc big-amap :k1 10 :k10 100)
                     nums (assoc {0 :zero} -0.0 :neg-zero js/NaN :nan1 js/NaN :nan2)]
                 {:pub pub :pub2 pub2 :pub-chain pub-chain
                  :big-amap big-amap :big-amap2 big-amap2 :nums nums})"#,
        ),
        DiffCase::new(
            "amap-let-bound-and-cond-chains",
            r#"(let [base (with-meta {:a 1 :b 2} {:k :let})
                     m1 (assoc base :c 3)
                     m2 (assoc m1 :d 4)
                     m3 (dissoc m2 :b)
                     m4 (update m3 :a * 10)
                     c-res (cond-> base
                             (eff :p1 true) (assoc :x (eff :vx 10))
                             (eff :p2 false) (assoc :y (eff :vy 20))
                             (eff :p3 true) (update :a + (eff :va 5))
                             (eff :p4 true) (dissoc (eff :dk :b)))]
                 {:base base :m4 m4 :c-res c-res})"#,
        ),
        DiffCase::new(
            "amap-promote-two-independent-hamts-and-reedit-all",
            r#"(let [base (with-meta {:a 1 :b 2 :c 3 :d 4 :e 5 :f 6 :g 7} {:origin :amap})
                     h1 (assoc base :h 8 :i 9 :j 10 :a 100)
                     h2 (assoc base :h 80 :k 11 :l 12 :a 200)
                     h1-chain (-> base (assoc :h 8) (assoc :i 9) (assoc :j 10) (assoc :a 100))
                     base2 (assoc base :x 99)
                     h1b (assoc h1 :a 101 :m 13 :n 14)
                     h2b (assoc h2 :a 201 :o 15 :p 16)]
                 (assert (instance? PersistentArrayMap base))
                 (assert (instance? PersistentArrayMap base2))
                 (assert (instance? PersistentHashMap h1))
                 (assert (instance? PersistentHashMap h2))
                 (assert (= h1 h1-chain))
                 (assert (= (get base :a) 1))
                 (assert (= (get h1 :a) 100))
                 (assert (= (get h2 :a) 200))
                 {:base base :h1 h1 :h2 h2 :h1-chain h1-chain :base2 base2 :h1b h1b :h2b h2b})"#,
        ),
        DiffCase::new(
            "amap-unmetadata-fast-path-and-js-interop-opaque-source",
            r#"(let [box #js {:m {:a 1 :b 2 :c 3}}
                     opaque (.-m box)
                     r-var (assoc opaque :d 4 :e 5 :a 10)
                     r-chain (-> opaque (assoc :d 4) (assoc :e 5) (assoc :a 10))
                     r-let (let [t1 (assoc opaque :d 4)
                                 t2 (assoc t1 :e 5)]
                             (assoc t2 :a 10))
                     r-dissoc (dissoc r-var :b :e :missing)]
                 (assert (nil? (meta r-var)))
                 (assert (nil? (meta r-chain)))
                 (assert (= r-var r-chain r-let))
                 {:opaque opaque :r-var r-var :r-chain r-chain :r-let r-let :r-dissoc r-dissoc})"#,
        ),
    ];

    assert_differential_suite("array_map_token_free_copy", "", &cases);
}

// ---------------------------------------------------------------------------
// 2. HAMT batches & cross-batch mutation detection differential tests
// ---------------------------------------------------------------------------

#[test]
fn hamt_batch_and_cross_batch_isolation_differential() {
    let cases = vec![
        DiffCase::new(
            "hamt-bitmap-retain-base-and-two-derived-reedit-all",
            r#"(let [base (with-meta (hamt-of 12) {:ver :base})
                     h1 (assoc base :k0 100 :k5 500 :n1 1 :n2 2 :n3 3 :n4 4)
                     h2 (assoc base :k0 200 :k5 555 :n1 11 :m1 10 :m2 20 :m3 30)
                     ;; Re-edit base, h1 (twice independently), and h2 to detect any
                     ;; leaked edit token or cross-batch node mutation.
                     base2 (assoc base :k0 999 :b1 1 :b2 2 :k11 111)
                     h1b (assoc h1 :k0 101 :n1 102 :n4 104 :x1 7 :x2 8)
                     h1c (dissoc (assoc h1 :n2 222 :y1 9) :k3 :n3)
                     h2b (assoc h2 :k0 201 :m1 210 :m3 230 :z1 5 :z2 6)]
                 (assert (instance? PersistentHashMap base))
                 (assert (instance? PersistentHashMap h1))
                 (assert (instance? PersistentHashMap h2))
                 (assert (= (get base :k0) 0))
                 (assert (nil? (get base :n1)))
                 (assert (nil? (get base :m1)))
                 (assert (= (get h1 :k0) 100))
                 (assert (= (get h1 :n1) 1))
                 (assert (nil? (get h1 :m1)))
                 (assert (= (get h2 :k0) 200))
                 (assert (= (get h2 :n1) 11))
                 (assert (= (get h2 :m1) 10))
                 {:base base :h1 h1 :h2 h2 :base2 base2 :h1b h1b :h1c h1c :h2b h2b})"#,
        ),
        DiffCase::new(
            "hamt-array-node-expansion-retain-base-and-two-derived",
            r#"(let [base (with-meta (hamt-of 24) {:ver :arr-base})
                     ;; Push past 16 children in root/subnodes in two independent batches
                     h1 (assoc base :a1 1 :a2 2 :a3 3 :a4 4 :a5 5 :a6 6 :a7 7 :a8 8 :k1 111 :k12 1212)
                     h2 (assoc base :a1 91 :b2 92 :b3 93 :b4 94 :b5 95 :b6 96 :b7 97 :b8 98 :k1 222 :k12 2424)
                     base2 (assoc base :c1 31 :c2 32 :c3 33 :k0 -1)
                     h1b (assoc h1 :a1 1001 :a8 1008 :d1 41 :d2 42)
                     h2b (assoc h2 :a1 2001 :b8 2008 :e1 51 :e2 52)
                     ;; Also verify chained form equals variadic form
                     h1-chain (-> base (assoc :a1 1) (assoc :a2 2) (assoc :a3 3) (assoc :a4 4)
                                       (assoc :a5 5) (assoc :a6 6) (assoc :a7 7) (assoc :a8 8)
                                       (assoc :k1 111) (assoc :k12 1212))]
                 (assert (= h1 h1-chain))
                 (assert (= (count base) 24))
                 (assert (= (count h1) 32))
                 (assert (= (count h2) 32))
                 {:base base :h1 h1 :h2 h2 :base2 base2 :h1b h1b :h2b h2b :h1-chain h1-chain})"#,
        ),
        DiffCase::new(
            "hamt-deep-64-shared-paths-and-reedit",
            r#"(let [base (with-meta (hamt-of 64) {:ver :deep64})
                     h1 (assoc base :k2 200 :k18 1800 :k35 3500 :k63 6300 :k2 202 :extra1 1 :extra2 2)
                     h2 (assoc base :k2 900 :k18 9800 :k35 9500 :k63 9300 :extra1 91 :extra3 3)
                     base2 (assoc base :k2 -2 :k63 -63 :bnew 7)
                     h1b (assoc h1 :k2 203 :extra2 20 :extra4 4)
                     h2b (assoc h2 :k2 903 :extra3 30 :extra5 5)]
                 (assert (= (get base :k2) 2))
                 (assert (= (get h1 :k2) 202))
                 (assert (= (get h2 :k2) 900))
                 {:base base :h1 h1 :h2 h2 :base2 base2 :h1b h1b :h2b h2b})"#,
        ),
        DiffCase::new(
            "hamt-collisions-key-identity-and-cross-batch-isolation",
            r#"(let [c1a (CollideKey. :c1 :orig 42)
                     c1b (CollideKey. :c1 :dup 42)
                     c2a (CollideKey. :c2 :orig 42)
                     c2b (CollideKey. :c2 :dup 42)
                     c3 (CollideKey. :c3 :orig 42)
                     c4 (CollideKey. :c4 :orig 42)
                     d1 (CollideKey. :d1 :orig 99)
                     d2 (CollideKey. :d2 :orig 99)
                     base (with-meta (assoc (hamt-of 10) c1a :v1 c2a :v2 d1 :dv1) {:coll true})
                     h1 (assoc base c1b :v1-h1 c3 :v3-h1 d2 :dv2-h1 :k0 100)
                     h2 (assoc base c1b :v1-h2 c2b :v2-h2 c4 :v4-h2 d2 :dv2-h2 :k0 200)
                     ;; Re-edit all three including same-value collision overwrite & dissoc
                     base2 (assoc base c1b :v1 c3 :v3-base)
                     h1b (assoc h1 c1b :v1-h1 c2b :v2-h1b c4 :v4-h1b)
                     h2b (dissoc (assoc h2 c3 :v3-h2b) c2b)]
                 (assert (identical? c1a (key (find h1 c1b))))
                 (assert (identical? c1a (key (find h2 c1b))))
                 (assert (identical? c2a (key (find h2 c2b))))
                 (assert (= (get base c1a) :v1))
                 (assert (= (get base c2a) :v2))
                 (assert (nil? (get base c3)))
                 (assert (= (get h1 c1a) :v1-h1))
                 (assert (= (get h1 c3) :v3-h1))
                 (assert (nil? (get h1 c4)))
                 (assert (= (get h2 c1a) :v1-h2))
                 (assert (= (get h2 c4) :v4-h2))
                 {:base base :h1 h1 :h2 h2 :base2 base2 :h1b h1b :h2b h2b})"#,
        ),
        DiffCase::new(
            "hamt-nil-key-present-and-absent-branches",
            r#"(let [base-no-nil (with-meta (hamt-of 12) {:nil :absent})
                     h1 (assoc base-no-nil nil :n1 :k1 10 nil :n1b :k2 20)
                     h2 (assoc base-no-nil :k1 99 nil :n2 :k3 30)
                     base-with-nil (assoc base-no-nil nil :orig)
                     w1 (assoc base-with-nil :k0 1 nil :w1 :k4 40)
                     w2 (dissoc (assoc base-with-nil nil :w2 :k0 2) nil)
                     w1b (assoc w1 nil :w1b :k5 50)
                     w2b (assoc w2 nil :w2b :k6 60)]
                 (assert (not (contains? base-no-nil nil)))
                 (assert (= (get base-with-nil nil) :orig))
                 (assert (= (get h1 nil) :n1b))
                 (assert (= (get h2 nil) :n2))
                 (assert (= (get w1 nil) :w1))
                 (assert (not (contains? w2 nil)))
                 {:base-no-nil base-no-nil :h1 h1 :h2 h2
                  :base-with-nil base-with-nil :w1 w1 :w2 w2 :w1b w1b :w2b w2b})"#,
        ),
        DiffCase::new(
            "hamt-mid-batch-exception-preserves-base-and-derived",
            r#"(let [base (tagged-hamt 16)
                     h1 (assoc base :k0 10 :k1 20 :n1 1)
                     tk-ok (TraceKey. :ok :ok 42 false false)
                     tk-boom-hash (TraceKey. :bh :bh 42 true false)
                     tk-col-base (TraceKey. :cb :cb 42 false false)
                     tk-boom-eq (TraceKey. :be :be 42 false true)
                     base-col (assoc base tk-col-base :init)
                     e1 (try
                          (assoc base :k0 99 tk-ok 1 tk-boom-hash 2 :k2 3)
                          (catch :default e (obs-err e)))
                     e2 (try
                          (assoc base-col :k0 88 tk-boom-eq 2 :k3 4)
                          (catch :default e (obs-err e)))
                     ;; Edit base and h1 after failed batches
                     base-after (assoc base :k0 777 :after 1)
                     h1-after (assoc h1 :n1 999 :after 2)]
                 (assert (= (get base :k0) 0))
                 (assert (= (get h1 :k0) 10))
                 (assert (= (get base-col tk-col-base) :init))
                 {:e1 e1 :e2 e2 :base base :h1 h1 :base-col base-col
                  :base-after base-after :h1-after h1-after})"#,
        ),
        DiffCase::new(
            "hamt-reentrant-batch-during-equiv",
            r#"(let [base (tagged-hamt 12)
                     inner-holder (atom nil)
                     base2 (assoc base (CollideKey. :r :base 555) :orig)
                     reentrant-key
                     (reify
                       IHash
                       (-hash [_] (log! :reentrant-hash) 555)
                       IEquiv
                       (-equiv [_ other]
                         (log! :reentrant-equiv)
                         (when (nil? @inner-holder)
                           (reset! inner-holder
                             (assoc base2 :k0 777 :k1 888 :r-in1 1 :r-in2 2)))
                         (and (instance? CollideKey other) (= :r (.-id other)))))
                     outer (assoc base2 :k0 111 reentrant-key :outer-v :k2 222 :r-out 3)
                     inner @inner-holder
                     ;; Re-edit base2, inner, and outer to confirm zero shared-token leakage
                     outer2 (assoc outer :k0 112 :r-out2 4)
                     inner2 (assoc inner :k0 778 :r-in3 5)]
                 (assert (= (get base2 :k0) 0))
                 (assert (= (get inner :k0) 777))
                 (assert (= (get outer :k0) 111))
                 {:base2 base2 :inner inner :outer outer :outer2 outer2 :inner2 inner2})"#,
        ),
        DiffCase::new(
            "hamt-chained-and-let-retain-base-and-two-derived-reedit-all",
            r#"(let [base (hamt-of 18)
                     tagged (with-meta base {:tag :batch})
                     h1 (-> base (assoc :k0 100) (assoc :k7 700) (assoc :n1 1) (assoc :n2 2) (assoc :n3 3))
                     h2 (let [t1 (assoc base :k0 200)
                              t2 (assoc t1 :k7 777)
                              t3 (assoc t2 :n1 11)]
                          (assoc t3 :m1 10 :m2 20))
                     base2 (-> base (assoc :k0 999) (assoc :b1 1) (assoc :b2 2))
                     h1b (-> h1 (assoc :k0 101) (assoc :n1 102) (assoc :x1 7))
                     h2b (-> h2 (assoc :k0 201) (assoc :m1 210) (assoc :z1 5))]
                 (assert (= h1 (assoc tagged :k0 100 :k7 700 :n1 1 :n2 2 :n3 3)))
                 (assert (= h2 (assoc tagged :k0 200 :k7 777 :n1 11 :m1 10 :m2 20)))
                 (assert (= (get base :k0) 0))
                 (assert (= (get h1 :k0) 100))
                 (assert (= (get h2 :k0) 200))
                 {:base base :h1 h1 :h2 h2 :base2 base2 :h1b h1b :h2b h2b})"#,
        ),
        DiffCase::new(
            "hamt-public-constructor",
            r#"(let [src (hamt-of 10)
                     pub (PersistentHashMap. {:pub-hm true} (count src) (.-root src) false nil nil)
                     h1 (assoc pub :k0 99 :n1 1 :n2 2)
                     h2 (assoc pub :k0 88 :n3 3 :n4 4)]
                 {:pub pub :h1 h1 :h2 h2})"#,
        ),
    ];

    assert_differential_suite("hamt_batch_isolation", "", &cases);
}

// ---------------------------------------------------------------------------
// 3. Handwritten variadics vs nested calls with effectful later operands
// ---------------------------------------------------------------------------

#[test]
fn handwritten_variadic_vs_nested_effect_order_differential() {
    let cases = vec![
        DiffCase::new(
            "assoc-custom-target-variadic-vs-nested-effects",
            r#"(let [run-var (fn []
                               (reset-log!)
                               (let [cm (CustomMap. {:a 1} :cm)
                                     res (assoc (eff :t cm) (eff :k1 :b) (eff :v1 2) (eff :k2 :c) (eff :v2 3))]
                                 {:res res :log (read-log)}))
                     run-nest (fn []
                                (reset-log!)
                                (let [cm (CustomMap. {:a 1} :cm)
                                      res (assoc (assoc (eff :t cm) (eff :k1 :b) (eff :v1 2)) (eff :k2 :c) (eff :v2 3))]
                                  {:res res :log (read-log)}))
                     r-var (run-var)
                     r-nest (run-nest)]
                 ;; Variadic evaluates all operands before first -assoc;
                 ;; nested evaluates first -assoc before second pair's operands!
                 (assert (= (:log r-var) [:t :k1 :v1 :k2 :v2 [:custom-assoc :cm :b 2] [:custom-assoc :cm :c 3]]))
                 (assert (= (:log r-nest) [:t :k1 :v1 [:custom-assoc :cm :b 2] :k2 :v2 [:custom-assoc :cm :c 3]]))
                 (reset-log!)
                 {:var r-var :nest r-nest})"#,
        ),
        DiffCase::new(
            "assoc-invalid-target-throwing-later-operand-variadic-vs-nested",
            r#"(let [run-var (fn []
                               (reset-log!)
                               (let [out (try
                                           [:ok (assoc (eff :t 42)
                                                       (eff :k1 :a) (eff :v1 1)
                                                       (eff :k2 :b) (do (log! :v2-throw) (throw (ex-info "later-operand" {:at :v2}))))]
                                           (catch :default e [:err (obs-err e)]))]
                                 {:out out :log (read-log)}))
                     run-nest (fn []
                                (reset-log!)
                                (let [out (try
                                            [:ok (assoc (assoc (eff :t 42) (eff :k1 :a) (eff :v1 1))
                                                        (eff :k2 :b) (do (log! :v2-throw) (throw (ex-info "later-operand" {:at :v2}))))]
                                            (catch :default e [:err (obs-err e)]))]
                                  {:out out :log (read-log)}))
                     r-var (run-var)
                     r-nest (run-nest)]
                 ;; Variadic throws later-operand BEFORE assoc sees 42;
                 ;; nested throws assoc-on-42 BEFORE :k2 / :v2 run!
                 (assert (= (first (:out r-var)) :err))
                 (assert (= (aget (second (:out r-var)) 0) "ex-info"))
                 (assert (= (:log r-var) [:t :k1 :v1 :k2 :v2-throw]))
                 (assert (= (first (:out r-nest)) :err))
                 (assert (= (aget (second (:out r-nest)) 0) "error"))
                 (assert (= (:log r-nest) [:t :k1 :v1]))
                 (reset-log!)
                 {:var r-var :nest r-nest})"#,
        ),
        DiffCase::new(
            "assoc-trace-key-and-throwing-later-operand",
            r#"(let [base (hamt-of 10)
                     tk (TraceKey. :tk :tk1 123 false false)
                     run-var (fn []
                               (reset-log!)
                               (let [out (try
                                           [:ok (assoc (eff :m base) (eff :k1 tk) (eff :v1 1)
                                                       (eff :k2 :b) (do (log! :boom) (throw (ex-info "v2-boom" {}))))]
                                           (catch :default e [:err (obs-err e)]))]
                                 {:out out :log (read-log)}))
                     run-nest (fn []
                                (reset-log!)
                                (let [out (try
                                            [:ok (assoc (assoc (eff :m base) (eff :k1 tk) (eff :v1 1))
                                                        (eff :k2 :b) (do (log! :boom) (throw (ex-info "v2-boom" {}))))]
                                            (catch :default e [:err (obs-err e)]))]
                                  {:out out :log (read-log)}))
                     r-var (run-var)
                     r-nest (run-nest)]
                 ;; In variadic, :boom throws before tk's -hash runs; in nested, tk's -hash runs before :k2/:boom!
                 (assert (= (:log r-var) [:m :k1 :v1 :k2 :boom]))
                 (assert (= (:log r-nest) [:m :k1 :v1 [:hash :tk1] :k2 :boom]))
                 (reset-log!)
                 {:var r-var :nest r-nest})"#,
        ),
        DiffCase::new(
            "dissoc-and-conj-variadic-vs-nested-effects",
            r#"(let [run-d-var (fn []
                                 (reset-log!)
                                 (let [cm (CustomMap. {:a 1 :b 2 :c 3} :d)
                                       res (dissoc (eff :m cm) (eff :k1 :a) (eff :k2 :b))]
                                   {:res res :log (read-log)}))
                     run-d-nest (fn []
                                  (reset-log!)
                                  (let [cm (CustomMap. {:a 1 :b 2 :c 3} :d)
                                        res (dissoc (dissoc (eff :m cm) (eff :k1 :a)) (eff :k2 :b))]
                                    {:res res :log (read-log)}))
                     run-c-var (fn []
                                 (reset-log!)
                                 (let [cm (CustomMap. {} :c)
                                       res (conj (eff :m cm) (eff :e1 [:a 1]) (eff :e2 [:b 2]))]
                                   {:res res :log (read-log)}))
                     run-c-nest (fn []
                                  (reset-log!)
                                  (let [cm (CustomMap. {} :c)
                                        res (conj (conj (eff :m cm) (eff :e1 [:a 1])) (eff :e2 [:b 2]))]
                                    {:res res :log (read-log)}))
                     dv (run-d-var) dn (run-d-nest)
                     cv (run-c-var) cn (run-c-nest)]
                 (assert (= (:log dv) [:m :k1 :k2 [:custom-dissoc :d :a] [:custom-dissoc :d :b]]))
                 (assert (= (:log dn) [:m :k1 [:custom-dissoc :d :a] :k2 [:custom-dissoc :d :b]]))
                 (assert (= (:log cv) [:m :e1 :e2 [:custom-conj :c [:a 1]] [:custom-conj :c [:b 2]]]))
                 (assert (= (:log cn) [:m :e1 [:custom-conj :c [:a 1]] :e2 [:custom-conj :c [:b 2]]]))
                 (reset-log!)
                 {:dv dv :dn dn :cv cv :cn cn})"#,
        ),
        DiffCase::new(
            "imeta-and-stateful-updater-interleaved-effects",
            r#"(let [state (atom 1)
                     sm (specify! {:a 1}
                          IMeta (-meta [_] (log! [:meta @state]) {:s @state}))
                     res-nest (-> sm
                                  (assoc :b (do (swap! state inc) (eff :b @state)))
                                  (assoc :c (do (swap! state inc) (eff :c @state))))
                     st2 (atom 10)
                     upd-res (-> {:a 1 :b 2}
                                 (update :a (fn [x] (log! [:u1 @st2]) (+ x @st2)))
                                 (assoc :b (do (swap! st2 + 5) (eff :b2 @st2)))
                                 (update :a (fn [x] (log! [:u2 @st2]) (+ x @st2))))]
                 {:res-nest res-nest :upd-res upd-res})"#,
        ),
        DiffCase::new(
            "pure-variadic-vs-nested-equivalence-and-odd-arity-assoc",
            r#"(let [am (with-meta {:a 1 :b 2} {:p :am})
                     hm (with-meta (hamt-of 14) {:p :hm})
                     v (with-meta [1 2 3] {:p :v})
                     am-v (assoc am :c 3 :d 4 :a 10)
                     am-n (-> am (assoc :c 3) (assoc :d 4) (assoc :a 10))
                     hm-v (assoc hm :k0 99 :n1 1 :n2 2 :k13 130)
                     hm-n (-> hm (assoc :k0 99) (assoc :n1 1) (assoc :n2 2) (assoc :k13 130))
                     v-v (conj v 4 5 6)
                     v-n (-> v (conj 4) (conj 5) (conj 6))
                     odd-am (assoc am :c 3 :trailing)
                     odd-hm (assoc hm :n1 1 :trailing)]
                 (assert (= am-v am-n))
                 (assert (= (vec (keys am-v)) (vec (keys am-n))))
                 (assert (= hm-v hm-n))
                 (assert (= v-v v-n))
                 (assert (contains? odd-am :trailing))
                 (assert (nil? (:trailing odd-am)))
                 (assert (contains? odd-hm :trailing))
                 (assert (nil? (:trailing odd-hm)))
                 {:am-v am-v :am-n am-n :hm-v hm-v :hm-n hm-n :v-v v-v :v-n v-n
                  :odd-am odd-am :odd-hm odd-hm})"#,
        ),
    ];

    assert_differential_suite("variadic_vs_nested_effect_order", "", &cases);
}

// ---------------------------------------------------------------------------
// 4. Overrides, custom collections, vectors, assoc-in, and cond-> differential tests
// ---------------------------------------------------------------------------

#[test]
fn overrides_custom_collections_vectors_and_paths_differential() {
    let cases = vec![
        DiffCase::new(
            "local-shadowing-core-edit-fns",
            r#"(let [assoc (fn [m & kvs] (log! [:shadow-assoc kvs]) (conj (vec m) [:a kvs]))
                     dissoc (fn [m & ks] (log! [:shadow-dissoc ks]) (conj (vec m) [:d ks]))
                     conj (fn [c & xs] (log! [:shadow-conj xs]) (into (vec c) xs))
                     update (fn [m k f & args] (log! [:shadow-update k]) [m k (apply f 0 args)])]
                 {:a (assoc [] :k 1 :k2 2)
                  :an (-> [] (assoc :k 1) (assoc :k2 2))
                  :d (dissoc [] :x :y)
                  :c (conj [] 1 2 3)
                  :u (update {:a 1} :a + 5)})"#,
        ),
        DiffCase::new(
            "defrecord-fixed-extra-dissoc-demote-and-meta",
            r#"(let [r (with-meta (->EditRec 1 2) {:rec true})
                     r1 (assoc r :a 10 :c 30 :d 40)
                     r2 (-> r (assoc :a 10) (assoc :c 30) (assoc :d 40))
                     r-dissoc-extra (dissoc r1 :c :missing)
                     r-dissoc-fixed (dissoc r1 :a :c)]
                 (assert (record? r1))
                 (assert (record? r2))
                 (assert (record? r-dissoc-extra))
                 (assert (not (record? r-dissoc-fixed)))
                 (assert (map? r-dissoc-fixed))
                 (assert (= (meta r1) {:rec true}))
                 (assert (= (meta r-dissoc-fixed) {:rec true}))
                 {:r r :r1 r1 :r2 r2 :extra r-dissoc-extra :fixed r-dissoc-fixed})"#,
        ),
        DiffCase::new(
            "reify-and-specify-custom-dispatch",
            r#"(let [rf (reify
                          IAssociative
                          (-assoc [_ k v] (log! [:reify-assoc k v]) {:k k :v v})
                          IMap
                          (-dissoc [_ k] (log! [:reify-dissoc k]) {:dropped k})
                          ICollection
                          (-conj [_ x] (log! [:reify-conj x]) [x]))
                     r-a (assoc rf :x 1 :y 2)
                     r-d (dissoc rf :x)
                     r-c (conj rf 9 10)
                     sm (specify! {:a 1 :b 2}
                          IAssociative
                          (-assoc [this k v] (log! [:sp-assoc k v]) (assoc {:base true} k v)))
                     sv (specify! [1 2]
                          ICollection
                          (-conj [_ x] (log! [:sp-conj x]) [x]))
                     sm-res (assoc sm :c 3 :d 4)
                     sv-res (conj sv 3 4)]
                 {:r-a r-a :r-d r-d :r-c r-c :sm-res sm-res :sv-res sv-res})"#,
        ),
        DiffCase::new(
            "sorted-map-and-comparator-effects",
            r#"(let [cmp (fn [a b]
                           (log! [:cmp a b])
                           (when (or (= a :boom) (= b :boom))
                             (throw (ex-info "cmp-boom" {:a a :b b})))
                           (compare b a))
                     sm0 (with-meta (sorted-map-by cmp :b 2 :a 1) {:sorted true})
                     sm1 (assoc sm0 :d 4 :c 3 :a 10)
                     sm2 (-> sm0 (assoc :d 4) (assoc :c 3) (assoc :a 10))
                     sm3 (dissoc sm1 :b :missing)
                     err (try (assoc sm0 :e 5 :boom 9 :f 6)
                              (catch :default e (obs-err e)))]
                 (assert (instance? PersistentTreeMap sm1))
                 (assert (= (vec (keys sm1)) [:d :c :b :a]))
                 (assert (= (vec (keys sm2)) [:d :c :b :a]))
                 {:sm0 sm0 :sm1 sm1 :sm2 sm2 :sm3 sm3 :err err})"#,
        ),
        DiffCase::new(
            "vector-conj-assoc-thresholds-subvec-and-snapshots",
            r#"(let [v0 (with-meta [0 1 2] {:v :small})
                     v-var (conj v0 3 4 5 6)
                     v-chain (-> v0 (conj 3) (conj 4) (conj 5) (conj 6))
                     ;; Crossing 32-element tail boundary
                     v30 (with-meta (vec-of 30) {:v 30})
                     v35-var (conj v30 30 31 32 33 34)
                     v35-chain (-> v30 (conj 30) (conj 31) (conj 32) (conj 33) (conj 34))
                     v35-alt (conj v30 99 98 97 96)
                     ;; Re-edit v30 and v35-var independently
                     v30-re (conj v30 -1 -2 -3)
                     v35-re (conj v35-var 35 36)
                     ;; Crossing shift-growth boundary (1056 = 32 + 32*32)
                     v1054 (vec-of 1054)
                     v1058 (conj v1054 1054 1055 1056 1057)
                     ;; Vector assoc across trie, tail, append-at-count, and OOB/type errors
                     va (assoc v35-var 0 :zero 31 :t31 34 :t34 35 :appended)
                     va-chain (-> v35-var (assoc 0 :zero) (assoc 31 :t31) (assoc 34 :t34) (assoc 35 :appended))
                     va-oob (try (assoc v0 0 :ok 99 :oob) (catch :default e (obs-err e)))
                     va-badk (try (assoc v0 :not-num 1) (catch :default e (obs-err e)))
                     ;; Subvec conj & assoc
                     sv (subvec v35-var 5 10)
                     sv-c (conj sv :a :b)
                     sv-a (assoc sv 0 :first 5 :end)
                     sv-oob (try (assoc sv 6 :oob) (catch :default e (obs-err e)))]
                 (assert (= v-var v-chain))
                 (assert (= v35-var v35-chain))
                 (assert (= (count v30) 30))
                 (assert (= (count v1058) 1058))
                 (assert (= (nth v1058 1057) 1057))
                 (assert (= va va-chain))
                 {:v0 v0 :v-var v-var :v-chain v-chain
                  :v30 v30 :v35-var v35-var :v35-alt v35-alt :v30-re v30-re :v35-re v35-re
                  :v1058-tail [(count v1058) (nth v1058 0) (nth v1058 1055) (nth v1058 1057)]
                  :va va :va-oob va-oob :va-badk va-badk
                  :sv sv :sv-c sv-c :sv-a sv-a :sv-oob sv-oob})"#,
        ),
        DiffCase::new(
            "assoc-in-sibling-paths-and-non-associative-error",
            r#"(let [base (with-meta {:a (with-meta {:b {:x 1} :c {:w 0}} {:ab true}) :v [10 20] :r (->EditRec 1 2)} {:root true})
                     r1 (-> base
                            (assoc-in [:a :b :y] 2)
                            (assoc-in [:a :b :z] 3)
                            (assoc-in [:a :c :q] 4)
                            (update-in [:a :b :x] + 10)
                            (assoc-in [:v 1] 200)
                            (assoc-in [:r :a] 99)
                            (assoc-in [:missing :deep :leaf] :ok))
                     r2 (assoc-in base [:a :b :y] 200)
                     nil-path (assoc-in nil [:p :q :r] 42)
                     bad-path (try (assoc-in {:a 42} [:a :b] 1) (catch :default e (obs-err e)))]
                 (assert (= (get-in base [:a :b :x]) 1))
                 (assert (nil? (get-in base [:a :b :y])))
                 (assert (= (meta r1) {:root true}))
                 {:base base :r1 r1 :r2 r2 :nil-path nil-path :bad-path bad-path})"#,
        ),
        DiffCase::new(
            "cond-arrow-and-other-collections-conj",
            r#"(let [base (with-meta {:a 1} {:c 1})
                     c1 (cond-> base
                          (eff :c1 true) (assoc :b (eff :b1 2))
                          (eff :c2 false) (assoc :bad (eff :never 99))
                          (eff :c3 true) (assoc :c (eff :c3v 3) :d (eff :d3v 4))
                          (eff :c4 true) (update :a + (eff :a4 10)))
                     c-err (try
                             (cond-> base
                               (eff :e1 true) (assoc :b 2)
                               (do (log! :e2-throw) (throw (ex-info "pred-boom" {}))) (assoc :c 3))
                             (catch :default e (obs-err e)))
                     s1 (conj (with-meta #{:a :b} {:s true}) :c :d :a)
                     s2 (-> (with-meta #{:a :b} {:s true}) (conj :c) (conj :d) (conj :a))
                     ts1 (conj (sorted-set 3 1) 2 4 1)
                     l1 (conj (with-meta '(1 2) {:l true}) 3 4)
                     l2 (-> (with-meta '(1 2) {:l true}) (conj 3) (conj 4))
                     q1 (conj (.-EMPTY PersistentQueue) :x :y :z)]
                 (assert (= s1 s2))
                 (assert (= l1 l2))
                 {:base base :c1 c1 :c-err c-err :s1 s1 :ts1 ts1 :l1 l1 :q1 (vec q1)})"#,
        ),
    ];

    assert_differential_suite("overrides_custom_vectors_paths", "", &cases);
}

#[test]
fn protocol_extend_type_on_builtin_collections_differential() {
    // Kept in isolated programs so extending builtin prototypes does not
    // pollute the non-extended differential suites above.
    let ext_assoc_preamble = r#"
(extend-type PersistentArrayMap
  IAssociative
  (-assoc [m k v]
    (log! [:ext-am-assoc k v])
    (hash-map :intercepted true :k k :v v :prev-count (count m))))
(extend-type PersistentVector
  ICollection
  (-conj [v x]
    (log! [:ext-vec-conj x])
    (list :intercepted x (count v))))
"#;
    let ext_assoc_cases = vec![DiffCase::new(
        "extend-type-iassociative-on-array-map-variadic-and-nested",
        r#"(let [r-var (assoc (eff :m {:a 1}) (eff :k1 :b) (eff :v1 2) (eff :k2 :c) (eff :v2 3))
                     r-nest (-> (eff :m2 {:a 1}) (assoc (eff :k3 :b) (eff :v3 2)) (assoc (eff :k4 :c) (eff :v4 3)))
                     v-var (conj (eff :v [1 2]) (eff :x1 3) (eff :x2 4))
                     v-nest (-> (eff :v2 [1 2]) (conj (eff :x3 3)) (conj (eff :x4 4)))]
                 (assert (= r-var (hash-map :intercepted true :k :b :v 2 :prev-count 1 :c 3)))
                 (assert (= r-nest (hash-map :intercepted true :k :b :v 2 :prev-count 1 :c 3)))
                 (assert (= v-var (list 4 :intercepted 3 2)))
                 (assert (= v-nest (list 4 :intercepted 3 2)))
                 {:r-var r-var :r-nest r-nest :v-var v-var :v-nest v-nest})"#,
    )];
    assert_differential_suite(
        "extend_type_builtin_iassociative",
        ext_assoc_preamble,
        &ext_assoc_cases,
    );

    let ext_imeta_preamble = r#"
(extend-type PersistentArrayMap
  IMeta
  (-meta [_] (log! :ext-am-meta) [:ext-am-meta]))
(extend-type PersistentHashMap
  IMeta
  (-meta [_] (log! :ext-hm-meta) [:ext-hm-meta]))
"#;
    let ext_imeta_cases = vec![DiffCase::new(
        "extend-type-imeta-on-maps-variadic-and-nested",
        r#"(let [am {:a 1 :b 2}
                     hm (hamt-of 10)
                     am-v (assoc am :c 3 :d 4)
                     am-n (-> am (assoc :c 3) (assoc :d 4))
                     am-d (dissoc am :a :b)
                     hm-v (assoc hm :n1 1 :n2 2)
                     hm-n (-> hm (assoc :n1 1) (assoc :n2 2))]
                 {:am-v am-v :am-n am-n :am-d am-d :hm-v hm-v :hm-n hm-n})"#,
    )];
    assert_differential_suite(
        "extend_type_builtin_imeta",
        ext_imeta_preamble,
        &ext_imeta_cases,
    );

    let ext_nil_preamble = r#"
(extend-type nil
  IAssociative
  (-assoc [_ k v] (log! [:nil-assoc k v]) {:from-nil k :val v}))
"#;
    let ext_nil_cases = vec![DiffCase::new(
        "extend-type-nil-iassociative",
        r#"(let [n-var (assoc (eff :n nil) (eff :k1 :a) (eff :v1 1) (eff :k2 :b) (eff :v2 2))
                 n-nest (-> (eff :n2 nil) (assoc (eff :k3 :a) (eff :v3 1)) (assoc (eff :k4 :b) (eff :v4 2)))]
             {:n-var n-var :n-nest n-nest})"#,
    )];
    assert_differential_suite("extend_type_nil", ext_nil_preamble, &ext_nil_cases);
}

#[test]
fn pure_edits_without_public_constructor_references_differential() {
    // Runs without referencing PersistentArrayMap/PersistentHashMap/PersistentVector
    // constructors in source so normal non-constructor fast paths and runtime
    // slicing are exercised directly across none, prepare, and advanced.
    let source = r#"
(defn run []
  (let [am0 {:a 1 :b 2}
        am1 (assoc am0 :c 3 :d 4 :a 10)
        am2 (-> am0 (assoc :c 3) (assoc :d 4) (assoc :a 10))
        am-let (let [t1 (assoc am0 :c 3)
                     t2 (assoc t1 :d 4)
                     t3 (dissoc t2 :b)]
                 (update t3 :a + 100))
        am7 {:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7}
        hm1 (assoc am7 :k8 8 :k9 9 :k10 10 :k11 11)
        hm2 (assoc hm1 :k1 100 :k2 200 :n1 1 :n2 2)
        hm3 (assoc hm1 :k1 900 :k2 800 :m1 9 :m2 8)
        hm2b (assoc hm2 :k1 101 :n3 3)
        hm3b (assoc hm3 :k1 901 :m3 7)
        v0 [1 2 3]
        v1 (conj v0 4 5 6)
        v2 (-> v0 (conj 4) (conj 5) (conj 6))
        ni (assoc-in {:a {:b {:x 1}}} [:a :b :y] 2)
        ni2 (-> {:a {:b {:x 1}}} (assoc-in [:a :b :y] 2) (assoc-in [:a :b :z] 3))]
    (assert (= am1 am2))
    (assert (= v1 v2))
    (assert (= (get hm1 :k1) 1))
    (assert (= (get hm2 :k1) 100))
    (assert (= (get hm3 :k1) 900))
    (js/console.log "__PCE_DIFF__"
      (js/JSON.stringify
        #js ["pure-no-ctors"
             (pr-str [am0 am1 am2 am-let (vec (keys am1))
                      (count hm1) (get hm1 :k1) (get hm2 :k1) (get hm3 :k1)
                      (get hm2b :k1) (get hm3b :k1) (count hm2b) (count hm3b)
                      v0 v1 v2 ni ni2])]))))
(run)
"#;
    let oracle = compile_and_run_level(source, OptimizationLevel::None);
    assert_eq!(oracle.len(), 1);
    for level in [OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        let actual = compile_and_run_level(source, level);
        assert_eq!(actual, oracle, "pure_no_ctors mismatch at {level}");
    }
}

// ---------------------------------------------------------------------------
// 5. Deterministic generated differential suite
// ---------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn range(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }
    fn chance(&mut self, num: usize, den: usize) -> bool {
        self.range(den) < num
    }
}

const KEY_POOL: [&str; 16] = [
    ":a",
    ":b",
    ":c",
    ":d",
    ":e",
    ":f",
    ":g",
    ":h",
    ":i",
    ":j",
    ":k0",
    ":k1",
    ":k5",
    "nil",
    "(CollideKey. :ck1 :g1 42)",
    "(CollideKey. :ck2 :g2 42)",
];

fn pick_key(rng: &mut Rng, allow_nil_and_collide: bool) -> &'static str {
    let limit = if allow_nil_and_collide {
        KEY_POOL.len()
    } else {
        13
    };
    KEY_POOL[rng.range(limit)]
}

fn gen_val(rng: &mut Rng, step: usize, effectful: bool) -> String {
    let raw = match rng.range(6) {
        0 => format!("{}", rng.range(200)),
        1 => format!(":v{}", rng.range(16)),
        2 => "nil".to_owned(),
        3 => format!("[{} {}]", rng.range(10), step),
        4 => format!("{{\"n\" {}}}", rng.range(10)),
        _ => (if rng.chance(1, 2) { "true" } else { "false" }).to_owned(),
    };
    if effectful {
        format!("(eff :v{step} {raw})")
    } else {
        raw
    }
}

fn generate_map_case(seed: u64, idx: usize, rng: &mut Rng) -> DiffCase {
    // Pick base shape: nil, empty, small array-map, near-threshold array-map,
    // HAMT (12..28 keys), colliding HAMT, record, or sorted-map.
    let base_kind = rng.range(8);
    let allow_special_keys = base_kind != 7; // sorted-map keys must be mutually comparable
    let with_m = rng.chance(1, 2);
    let wrap_meta = |expr: String, tag: usize| -> String {
        if with_m && expr != "nil" {
            format!("(with-meta {expr} {{:seed {tag}}})")
        } else {
            expr
        }
    };
    let base_expr = match base_kind {
        0 => "nil".to_owned(),
        1 => wrap_meta("{}".to_owned(), 1),
        2 => wrap_meta("{:a 1 :b 2 :c 3}".to_owned(), 2),
        3 => wrap_meta("{:a 1 :b 2 :c 3 :d 4 :e 5 :f 6 :g 7}".to_owned(), 3),
        4 => wrap_meta(format!("(hamt-of {})", 10 + rng.range(18)), 4),
        5 => wrap_meta(
            "(assoc (hamt-of 10) (CollideKey. :ck1 :base 42) :init1 (CollideKey. :ck2 :base 42) :init2)"
                .to_owned(),
            5,
        ),
        6 => wrap_meta("(->EditRec 1 2)".to_owned(), 6),
        _ => wrap_meta("(sorted-map :a 1 :c 3 :e 5)".to_owned(), 7),
    };

    let shape = rng.range(7);
    let steps = 2 + rng.range(6);
    let effectful = rng.chance(1, 2);
    let inject_throw = rng.chance(1, 6);
    let throw_at = if inject_throw {
        Some(rng.range(steps))
    } else {
        None
    };

    let mut body = String::new();
    writeln!(body, "(let [base {base_expr}").unwrap();
    match shape {
        // 0: Straight-line let chain with optional retained mid-snapshot + branching re-edit
        0 => {
            let mut prev = "base".to_owned();
            let retain_idx = rng.range(steps);
            let mut retained = String::from("base");
            for s in 0..steps {
                let var = format!("m{s}");
                let op = if throw_at == Some(s) {
                    format!(
                        "(assoc {prev} {} (do (log! :throw-{s}) (throw (ex-info \"gen-boom\" {{:s {s}}}))))",
                        pick_key(rng, allow_special_keys)
                    )
                } else {
                    match rng.range(4) {
                        0 => {
                            let pairs = 1 + rng.range(3);
                            let mut call = format!("(assoc {prev}");
                            for p in 0..pairs {
                                let k = pick_key(rng, allow_special_keys);
                                let v = gen_val(rng, s * 10 + p, effectful);
                                write!(call, " {k} {v}").unwrap();
                            }
                            call.push(')');
                            call
                        }
                        1 => {
                            let k = pick_key(rng, allow_special_keys);
                            format!("(dissoc {prev} {k})")
                        }
                        2 => {
                            let k = pick_key(rng, allow_special_keys);
                            let delta = rng.range(10);
                            format!(
                                "(update {prev} {k} (fn [old] (log! [:u {s}]) (if (number? old) (+ old {delta}) {delta})))"
                            )
                        }
                        _ => {
                            let k1 = pick_key(rng, allow_special_keys);
                            let k2 = pick_key(rng, allow_special_keys);
                            let v = gen_val(rng, s, effectful);
                            format!(
                                "(assoc {prev} {k1} {v} {k2} {})",
                                gen_val(rng, s + 99, false)
                            )
                        }
                    }
                };
                writeln!(body, "      {var} {op}").unwrap();
                if s == retain_idx {
                    retained = var.clone();
                }
                prev = var;
            }
            // Branching post-edits on base and retained snapshot
            let bk = pick_key(rng, allow_special_keys);
            let rk = pick_key(rng, allow_special_keys);
            writeln!(
                body,
                "      base-re (assoc base {bk} :base-re)\n      ret-re (assoc {retained} {rk} :ret-re)]"
            )
            .unwrap();
            writeln!(
                body,
                "  {{:base base :retained {retained} :final {prev} :base-re base-re :ret-re ret-re}})"
            )
            .unwrap();
        }
        // 1: Handwritten variadic vs nested chain side-by-side (pure operands)
        1 => {
            let pairs = 2 + rng.range(5);
            let mut kvs = Vec::with_capacity(pairs);
            for p in 0..pairs {
                kvs.push((pick_key(rng, allow_special_keys), gen_val(rng, p, false)));
            }
            write!(body, "      v-res (assoc base").unwrap();
            for (k, v) in &kvs {
                write!(body, " {k} {v}").unwrap();
            }
            writeln!(body, ")").unwrap();
            write!(body, "      n-res (-> base").unwrap();
            for (k, v) in &kvs {
                write!(body, " (assoc {k} {v})").unwrap();
            }
            writeln!(body, ")").unwrap();
            let k_extra = pick_key(rng, allow_special_keys);
            writeln!(
                body,
                "      v-re (assoc v-res {k_extra} :v-re)\n      n-re (assoc n-res {k_extra} :n-re)]"
            )
            .unwrap();
            writeln!(
                body,
                "  (assert (= v-res n-res))\n  {{:base base :v v-res :n n-res :v-re v-re :n-re n-re}})"
            )
            .unwrap();
        }
        // 2: Threading `->` chain with mixed assoc, dissoc, update
        2 => {
            write!(body, "      res (-> base").unwrap();
            for s in 0..steps {
                if throw_at == Some(s) {
                    write!(
                        body,
                        " (assoc {} (do (log! :thr-{s}) (throw (ex-info \"thread-boom\" {{:s {s}}}))))",
                        pick_key(rng, allow_special_keys)
                    )
                    .unwrap();
                } else {
                    match rng.range(3) {
                        0 => write!(
                            body,
                            " (assoc {} {})",
                            pick_key(rng, allow_special_keys),
                            gen_val(rng, s, effectful)
                        )
                        .unwrap(),
                        1 => {
                            write!(body, " (dissoc {})", pick_key(rng, allow_special_keys)).unwrap()
                        }
                        _ => write!(
                            body,
                            " (update {} (fn [x] (log! [:tu {s}]) (if (number? x) (inc x) 1)))",
                            pick_key(rng, allow_special_keys)
                        )
                        .unwrap(),
                    }
                }
            }
            writeln!(body, ")").unwrap();
            let k_post = pick_key(rng, allow_special_keys);
            writeln!(body, "      base2 (assoc base {k_post} :post)]").unwrap();
            writeln!(body, "  {{:base base :res res :base2 base2}})").unwrap();
        }
        // 3: cond-> chain
        3 => {
            write!(body, "      res (cond-> base").unwrap();
            for s in 0..steps {
                let pred = rng.chance(2, 3);
                let pred_expr = if effectful {
                    format!("(eff :p{s} {pred})")
                } else {
                    format!("{pred}")
                };
                if rng.chance(2, 3) {
                    write!(
                        body,
                        " {pred_expr} (assoc {} {})",
                        pick_key(rng, allow_special_keys),
                        gen_val(rng, s, effectful)
                    )
                    .unwrap();
                } else {
                    write!(
                        body,
                        " {pred_expr} (dissoc {})",
                        pick_key(rng, allow_special_keys)
                    )
                    .unwrap();
                }
            }
            writeln!(body, ")]").unwrap();
            writeln!(body, "  {{:base base :res res}})").unwrap();
        }
        // 4: Two independently derived branches from one base, both re-edited
        4 => {
            let pairs = 2 + rng.range(5);
            write!(body, "      h1 (assoc base").unwrap();
            for p in 0..pairs {
                write!(
                    body,
                    " {} {}",
                    pick_key(rng, allow_special_keys),
                    gen_val(rng, p, effectful)
                )
                .unwrap();
            }
            writeln!(body, ")").unwrap();
            write!(body, "      h2 (assoc base").unwrap();
            for p in 0..pairs {
                write!(
                    body,
                    " {} {}",
                    pick_key(rng, allow_special_keys),
                    gen_val(rng, 100 + p, effectful)
                )
                .unwrap();
            }
            writeln!(body, ")").unwrap();
            let k1 = pick_key(rng, allow_special_keys);
            let k2 = pick_key(rng, allow_special_keys);
            let k3 = pick_key(rng, allow_special_keys);
            writeln!(
                body,
                "      base2 (assoc base {k1} :b2 {k2} :b2b)\n      h1b (assoc h1 {k2} :h1b {k3} :h1b2)\n      h2b (assoc h2 {k1} :h2b {k3} :h2b2)]"
            )
            .unwrap();
            writeln!(
                body,
                "  {{:base base :h1 h1 :h2 h2 :base2 base2 :h1b h1b :h2b h2b}})"
            )
            .unwrap();
        }
        // 5: Nested sibling assoc-in paths
        5 => {
            let nested_base = if base_kind == 0 {
                "nil".to_owned()
            } else {
                format!("{{:p1 {{:p2 {base_expr}}} :s 1}}")
            };
            body.clear();
            writeln!(body, "(let [base {nested_base}").unwrap();
            write!(body, "      res (-> base").unwrap();
            for s in 0..steps {
                let leaf = pick_key(rng, allow_special_keys);
                let v = gen_val(rng, s, effectful);
                let branch = if rng.chance(2, 3) { ":p2" } else { ":p3" };
                write!(body, " (assoc-in [:p1 {branch} {leaf}] {v})").unwrap();
            }
            writeln!(body, ")").unwrap();
            writeln!(body, "      alt (assoc-in base [:p1 :p2 :alt] :other)]").unwrap();
            writeln!(body, "  {{:base base :res res :alt alt}})").unwrap();
        }
        // 6: Pure single-use let chain (no intermediate retained, base retained)
        _ => {
            let mut prev = "base".to_owned();
            for s in 0..steps {
                let var = format!("u{s}");
                let k = pick_key(rng, allow_special_keys);
                let op = match rng.range(3) {
                    0 => format!("(assoc {prev} {k} {})", gen_val(rng, s, effectful)),
                    1 => format!("(dissoc {prev} {k})"),
                    _ => format!("(update {prev} {k} (fn [old] (if (number? old) (+ old 1) 1)))"),
                };
                writeln!(body, "      {var} {op}").unwrap();
                prev = var;
            }
            writeln!(body, "]").unwrap();
            writeln!(body, "  {{:base base :final {prev}}})").unwrap();
        }
    }

    let expect_error = matches!(shape, 0 | 2) && throw_at.is_some();
    if expect_error {
        DiffCase::expecting_error(format!("gen-s{seed}-m{idx}"), body)
    } else {
        DiffCase::new(format!("gen-s{seed}-m{idx}"), body)
    }
}

fn generate_vector_case(seed: u64, idx: usize, rng: &mut Rng) -> DiffCase {
    let base_len = match rng.range(4) {
        0 => 0,
        1 => 1 + rng.range(6),
        2 => 29 + rng.range(6), // crosses 32-element tail boundary
        _ => 62 + rng.range(5),
    };
    let adds = 2 + rng.range(6);
    let effectful = rng.chance(1, 2);
    let mut body = String::new();
    writeln!(
        body,
        "(let [base (with-meta (vec-of {base_len}) {{:vl {base_len}}})"
    )
    .unwrap();
    write!(body, "      v1 (conj base").unwrap();
    for a in 0..adds {
        write!(body, " {}", gen_val(rng, a, effectful)).unwrap();
    }
    writeln!(body, ")").unwrap();
    write!(body, "      v2 (-> base").unwrap();
    for a in 0..adds {
        write!(body, " (conj {})", gen_val(rng, 50 + a, effectful)).unwrap();
    }
    writeln!(body, ")").unwrap();
    let idx0 = rng.range((base_len + adds).max(1));
    let idx1 = rng.range((base_len + adds).max(1));
    writeln!(
        body,
        "      v1b (assoc v1 {idx0} :e0 {idx1} :e1)\n      v2b (-> v2 (assoc {idx0} :e0) (assoc {idx1} :e1))\n      base2 (conj base :b1 :b2)]"
    )
    .unwrap();
    writeln!(
        body,
        "  {{:base base :v1 v1 :v2 v2 :v1b v1b :v2b v2b :base2 base2}})"
    )
    .unwrap();
    DiffCase::new(format!("gen-s{seed}-v{idx}"), body)
}

fn run_generated_seed_bucket(bucket: usize, total_buckets: usize) {
    let seeds: Vec<u64> = if let Ok(raw) = std::env::var("LIGHT_CLJS_EDIT_DIFF_SEED") {
        if bucket != 0 {
            return;
        }
        vec![
            raw.parse::<u64>()
                .expect("LIGHT_CLJS_EDIT_DIFF_SEED must be u64"),
        ]
    } else {
        let count: usize = std::env::var("LIGHT_CLJS_EDIT_DIFF_COUNT")
            .ok()
            .map(|s| s.parse().expect("LIGHT_CLJS_EDIT_DIFF_COUNT must be usize"))
            .unwrap_or(24);
        (0..count)
            .filter(|i| i % total_buckets == bucket)
            .map(|i| 0x1264_0000_u64 + i as u64)
            .collect()
    };

    let mut cases = Vec::new();
    for seed in &seeds {
        let mut rng = Rng::new(*seed);
        for i in 0..5 {
            cases.push(generate_map_case(*seed, i, &mut rng));
        }
        cases.push(generate_vector_case(*seed, 0, &mut rng));
    }

    if !cases.is_empty() {
        assert_differential_suite(&format!("generated_bucket_{bucket}"), "", &cases);
    }
}

#[test]
fn generated_persistent_edits_bucket_0() {
    run_generated_seed_bucket(0, 4);
}

#[test]
fn generated_persistent_edits_bucket_1() {
    run_generated_seed_bucket(1, 4);
}

#[test]
fn generated_persistent_edits_bucket_2() {
    run_generated_seed_bucket(2, 4);
}

#[test]
fn generated_persistent_edits_bucket_3() {
    run_generated_seed_bucket(3, 4);
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_owned()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "<non-string panic>".to_owned()
    }
}

#[test]
fn failed_assertion_rejects_differential_suite() {
    let cases = [
        (
            "failing_assert",
            DiffCase::new("failing-assert", "(assert false)"),
            "Assert failed: false",
        ),
        (
            "failing_assert_with_message",
            DiffCase::new("failing-assert-msg", "(assert (= 1 2) \"mismatch\")"),
            "Assert failed: mismatch",
        ),
        (
            "unexpected_throw_in_normal_case",
            DiffCase::new(
                "unexpected-throw",
                "(throw (ex-info \"unexpected-boom\" {:x 1}))",
            ),
            "unexpected-boom",
        ),
        (
            "failing_assert_in_expected_error_case",
            DiffCase::expecting_error("assert-in-err-case", "(assert false)"),
            "Assert failed: false",
        ),
        (
            "missing_expected_error",
            DiffCase::expecting_error("missing-err", "{:ok 1}"),
            "Expected error did not occur in case missing-err",
        ),
        (
            "failing_post_catch_assert",
            DiffCase::new(
                "post-catch-assert",
                r#"(let [err (try (throw (ex-info "inline-boom" {:k 1}))
                                 (catch :default e (obs-err e)))]
                     (assert (= (aget err 0) "wrong-kind"))
                     {:err err})"#,
            ),
            "Assert failed:",
        ),
        (
            "failing_assert_inside_obs_err_catch",
            DiffCase::new(
                "assert-inside-obs-err",
                r#"(try
                     (assert false)
                     (catch :default e (obs-err e)))"#,
            ),
            "Assert failed: false",
        ),
    ];

    for (suite_name, case, expected_fragment) in cases {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_differential_suite(suite_name, "", std::slice::from_ref(&case));
        }));
        let err = match result {
            Ok(()) => panic!(
                "suite `{suite_name}` should have rejected case `{}`",
                case.id
            ),
            Err(err) => err,
        };
        let msg = panic_message(err);
        assert!(
            msg.contains(expected_fragment),
            "suite `{suite_name}` panicked without expected fragment `{expected_fragment}`:\n{msg}"
        );
    }
}

#[test]
fn explicit_expected_error_handling_preserved() {
    let cases = vec![
        DiffCase::expecting_error(
            "expected-uncaught-throw",
            r#"(do (log! :before-throw)
                   (throw (ex-info "expected-boom" {:code 7})))"#,
        ),
        DiffCase::new(
            "inline-expected-error-with-assert",
            r#"(let [err (try
                           (log! :inline-before)
                           (throw (ex-info "inline-boom" {:k 1}))
                           (catch :default e (obs-err e)))]
                 (assert (= (aget err 0) "ex-info"))
                 (assert (= (aget err 1) "inline-boom"))
                 {:err err})"#,
        ),
    ];

    let oracle = assert_differential_suite("explicit_expected_errors", "", &cases);
    assert!(
        oracle["expected-uncaught-throw"].contains(r#"["err",["ex-info","expected-boom""#)
            && oracle["expected-uncaught-throw"].contains("before-throw"),
        "unexpected oracle output: {}",
        oracle["expected-uncaught-throw"]
    );
    assert!(
        oracle["inline-expected-error-with-assert"].contains(r#"["ok","#)
            && oracle["inline-expected-error-with-assert"].contains("inline-boom"),
        "unexpected oracle output: {}",
        oracle["inline-expected-error-with-assert"]
    );
}

#[test]
fn assoc_in_ancestor_sharing_differential() {
    let cases = vec![
        DiffCase::new(
            "sibling-leaves-and-nested-forks-static-and-dynamic",
            r#"(let [dyn-id (fn [x] x)
                     base (with-meta {:a (with-meta {:b {:x 1 :w 0} :c {:p 10}} {:ab true}) :keep 9} {:root true})
                     r-static (-> base
                                  (assoc-in [:a :b :y] 2)
                                  (assoc-in [:a :b :z] 3)
                                  (assoc-in [:a :c :q] 20)
                                  (assoc-in [:a :c :r] 30))
                     ;; Interleaved nested fork + mixed depth (:a :direct vs :a :b :*)
                     r-interleaved (-> (dyn-id base)
                                       (assoc-in [:a :b :y] 2)
                                       (assoc-in [:a :direct] 77)
                                       (assoc-in [:a :c :q] 20)
                                       (assoc-in [:a :b :z] 3)
                                       (assoc-in [:a :c :r] 30))
                     ;; Single-use let chain
                     r-let (let [m0 (dyn-id base)
                                 m1 (assoc-in m0 [:a :b :y] 2)
                                 m2 (assoc-in m1 [:a :b :z] 3)
                                 m3 (assoc-in m2 [:a :c :q] 20)]
                             m3)
                     ;; HashMap ancestors (12 keys)
                     hm-base (assoc (hamt-of 12) :a (assoc (hamt-of 12) :b (hamt-of 12)))
                     r-hamt (-> (dyn-id hm-base)
                                (assoc-in [:a :b :x] 100)
                                (assoc-in [:a :b :y] 200)
                                (assoc-in [:a :b :z] 300)
                                (assoc-in [:a :new-branch :leaf] 400))]
                 (assert (= (get-in base [:a :b :y]) nil))
                 (assert (= (meta r-static) {:root true}))
                 (assert (= (meta (:a r-static)) {:ab true}))
                 (assert (= r-static (dissoc (assoc-in r-interleaved [:a] (dissoc (:a r-interleaved) :direct)) :unused)))
                 {:base base :r-static r-static :r-interleaved r-interleaved :r-let r-let :r-hamt r-hamt})"#,
        ),
        DiffCase::new(
            "missing-and-nil-parents-and-deep-nil-promotion",
            r#"(let [dyn-id (fn [x] x)
                     from-nil-static (-> nil
                                         (assoc-in [:a :b :x] 1)
                                         (assoc-in [:a :b :y] 2)
                                         (assoc-in [:a :c :p] 3))
                     from-nil-dyn (-> (dyn-id nil)
                                      (assoc-in [:a :b :x] 1)
                                      (assoc-in [:a :b :y] 2)
                                      (assoc-in [:a :c :p] 3))
                     missing-parent (-> {:other 1}
                                        (assoc-in [:missing :deep :x] 10)
                                        (assoc-in [:missing :deep :y] 20)
                                        (assoc-in [:missing :sib :z] 30))
                     explicit-nil-child (-> (dyn-id {:a nil :k 5})
                                            (assoc-in [:a :b :x] 1)
                                            (assoc-in [:a :b :y] 2))
                     ;; Nil ancestor crossing 8 children (promotion on nil)
                     nil-promote (-> (dyn-id nil)
                                     (assoc-in [:a :k0 :v] 0)
                                     (assoc-in [:a :k1 :v] 1)
                                     (assoc-in [:a :k2 :v] 2)
                                     (assoc-in [:a :k3 :v] 3)
                                     (assoc-in [:a :k4 :v] 4)
                                     (assoc-in [:a :k5 :v] 5)
                                     (assoc-in [:a :k6 :v] 6)
                                     (assoc-in [:a :k7 :v] 7)
                                     (assoc-in [:a :k8 :v] 8))]
                 (assert (= from-nil-static from-nil-dyn))
                 {:from-nil-static from-nil-static
                  :from-nil-dyn from-nil-dyn
                  :missing-parent missing-parent
                  :explicit-nil-child explicit-nil-child
                  :nil-promote nil-promote})"#,
        ),
        DiffCase::new(
            "effectful-values-and-throws-static-guarded-hit-and-miss",
            r#"(let [dyn-id (fn [x] x)
                     r-static (-> {:a {:b {:x 0}}}
                                  (assoc-in [:a :b :y] (eff :s1 1))
                                  (assoc-in [:a :b :z] (eff :s2 2))
                                  (assoc-in [:a :c :q] (eff :s3 3)))
                     r-hit (-> (dyn-id {:a {:b {:x 0}}})
                               (assoc-in [:a :b :y] (eff :h1 1))
                               (assoc-in [:a :c :q] (eff :h2 2))
                               (assoc-in [:a :b :z] (eff :h3 3)))
                     err-val-2 (try
                                 (-> (dyn-id {:a {:b {:x 0}}})
                                     (assoc-in [:a :b :y] (eff :ev1 1))
                                     (assoc-in [:a :b :z] (do (log! :ev2-throw) (throw (ex-info "val2" {}))))
                                     (assoc-in [:a :b :w] (eff :ev3-never 3)))
                                 (catch :default e (obs-err e)))
                     ;; Guard miss on non-associative intermediate (:a = 42): step 1 must throw before step 2 runs
                     err-bad-mid (try
                                   (-> (dyn-id {:a 42})
                                       (assoc-in [:a :b :x] (eff :bm1 1))
                                       (assoc-in [:a :b :y] (eff :bm2-never 2)))
                                   (catch :default e (obs-err e)))
                     ;; Guard hit at :a, non-associative leaf parent (:b = 42): step 1 must throw before step 2 runs
                     err-bad-leaf (try
                                    (-> (dyn-id {:a {:b 42}})
                                        (assoc-in [:a :b :x] (eff :bl1 1))
                                        (assoc-in [:a :b :y] (eff :bl2-never 2)))
                                    (catch :default e (obs-err e)))
                     ;; Non-associative unshared branch (:c = 42) interleaved before step 3
                     err-bad-unshared (try
                                        (-> (dyn-id {:a {:b {:x 0} :c 42}})
                                            (assoc-in [:a :b :y] (eff :bu1 1))
                                            (assoc-in [:a :c :p :q] (eff :bu2 2))
                                            (assoc-in [:a :b :z] (eff :bu3-never 3)))
                                        (catch :default e (obs-err e)))]
                 {:r-static r-static
                  :r-hit r-hit
                  :err-val-2 err-val-2
                  :err-bad-mid err-bad-mid
                  :err-bad-leaf err-bad-leaf
                  :err-bad-unshared err-bad-unshared})"#,
        ),
        DiffCase::new(
            "nonstandard-children-custom-maps-records-vectors-sorted-maps",
            r#"(let [dyn-id (fn [x] x)
                     ;; CustomMap at leaf parent: ancestors shared, CustomMap.-assoc runs in exact order
                     leaf-cm (-> (dyn-id {:a {:b (CustomMap. {:x 0} :leaf-cm)}})
                                 (assoc-in [:a :b :y] (eff :lcm1 1))
                                 (assoc-in [:a :b :z] (eff :lcm2 2)))
                     ;; CustomMap at intermediate ancestor: guard must miss so -lookup/-assoc run twice
                     mid-cm (-> (dyn-id {:a (CustomMap. {:b {:x 0}} :mid-cm)})
                                (assoc-in [:a :b :y] (eff :mcm1 1))
                                (assoc-in [:a :b :z] (eff :mcm2 2)))
                     ;; CustomMap at unshared child :c: e2 runs BEFORE CustomMap.-lookup(:p)
                     unshared-cm (-> (dyn-id {:a {:b {:x 0} :c (CustomMap. {:p {:q 0}} :ucm)}})
                                     (assoc-in [:a :b :y] (eff :uc1 1))
                                     (assoc-in [:a :c :p :r] (eff :uc2 2))
                                     (assoc-in [:a :b :z] (eff :uc3 3)))
                     ;; Vector leaf parent & record & sorted-map
                     vec-leaf (-> (dyn-id {:a {:v [10 20 30]}})
                                  (assoc-in [:a :v 0] 100)
                                  (assoc-in [:a :v 2] 300))
                     rec-mid (-> (dyn-id {:a (->EditRec {:x 1} 2)})
                                 (assoc-in [:a :a :y] 2)
                                 (assoc-in [:a :a :z] 3))
                     tm-mid (-> (dyn-id {:a (sorted-map :b {:x 1})})
                                (assoc-in [:a :b :y] 2)
                                (assoc-in [:a :b :z] 3))]
                 {:leaf-cm leaf-cm
                  :mid-cm mid-cm
                  :unshared-cm unshared-cm
                  :vec-leaf vec-leaf
                  :rec-mid rec-mid
                  :tm-mid tm-mid})"#,
        ),
        DiffCase::new(
            "promotion-at-root-intermediate-and-leaf-and-trace-keys",
            r#"(let [dyn-id (fn [x] x)
                     amap8 {:k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7}
                     ;; Promotion at root (8 -> 9)
                     p-root (-> (dyn-id amap8)
                                (assoc-in [:new :b :x] 1)
                                (assoc-in [:new :b :y] 2))
                     ;; Promotion at intermediate ancestor (8 -> 9)
                     p-mid (-> (dyn-id {:a amap8})
                               (assoc-in [:a :new :x] 1)
                               (assoc-in [:a :new :y] 2))
                     ;; Promotion at leaf parent (7 -> 9)
                     p-leaf (-> (dyn-id {:a {:b {:k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6}}})
                                (assoc-in [:a :b :k7] 7)
                                (assoc-in [:a :b :k8] 8)
                                (assoc-in [:a :b :k9] 9))
                     ;; Promotion of 8-entry map containing TraceKey: must preserve TraceKey.-hash timing vs effects
                     tk (TraceKey. 1 :tk 12345 false false)
                     amap8-tk (assoc {:k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6} tk :tkv)
                     p-tk (-> (dyn-id amap8-tk)
                              (assoc-in [:new :x] (eff :ptk1 1))
                              (assoc-in [:new :y] (eff :ptk2 2)))]
                 {:p-root p-root :p-mid p-mid :p-leaf p-leaf :p-tk p-tk})"#,
        ),
        DiffCase::new(
            "collision-value-equality-identity-getters-and-positional-duplicates",
            r#"(let [dyn-id (fn [x] x)
                     ;; HashMap with CollideKey colliding with :a, and TraceKey values inside :a's submap:
                     ;; collision-node equalPair must run identically!
                     ck (CollideKey. 1 :ck (hash :a))
                     tk-x (TraceKey. 10 :tk-x 77 false false)
                     tk-y (TraceKey. 11 :tk-y 78 false false)
                     col-hm (hash-map ck :cval :a {:b {:x tk-x :y tk-y}})
                     r-col-eq (-> (dyn-id col-hm)
                                  (assoc-in [:a :b :x] 1)
                                  (assoc-in [:a :b :y] 2))
                     ;; Collision-node value identity retention: step 1 changes :x, step 2 writes equal non-identical vec to :y
                     orig-v [1 2]
                     col-id-hm (hash-map ck :cval :a {:x 1 :y orig-v})
                     r-col-id (-> (dyn-id col-id-hm)
                                  (assoc-in [:a :x] 99)
                                  (assoc-in [:a :y] [1 2]))
                     col-id-retained (identical? (get-in r-col-id [:a :y]) orig-v)
                     ;; Public-constructor PersistentArrayMap with positional duplicates & JS getter
                     dup-arr #js [:a {:x 1} :a {:x 999}]
                     dup-map (PersistentArrayMap. nil 2 dup-arr nil)
                     r-dup (-> (dyn-id dup-map)
                               (assoc-in [:a :y] 2)
                               (assoc-in [:a :z] 3))
                     g-arr #js [:a {:x 1} :b 2]
                     _ (js/Object.defineProperty g-arr "1"
                         #js {:enumerable true
                              :configurable true
                              :get (fn [] (log! :getter-read) {:x 1})})
                     g-map (PersistentArrayMap. nil 2 g-arr nil)
                     r-getter (-> (dyn-id g-map)
                                  (assoc-in [:a :y] 2)
                                  (assoc-in [:a :z] 3))]
                 {:r-col-eq r-col-eq
                  :r-col-id r-col-id
                  :col-id-retained col-id-retained
                  :r-dup r-dup
                  :r-getter r-getter})"#,
        ),
        DiffCase::new(
            "ambiguous-overlaps-dynamic-aliases-and-shadowed-dispatch",
            r#"(let [dyn-id (fn [x] x)
                     base {:a {:b {:x 1}}}
                     ;; Duplicate leaf path
                     dup-leaf (-> (dyn-id base)
                                  (assoc-in [:a :b :x] (eff :dl1 10))
                                  (assoc-in [:a :b :x] (eff :dl2 20)))
                     ;; Prefix-then-descendant overlap
                     pref-desc (-> (dyn-id base)
                                   (assoc-in [:a :b] {:fresh 1})
                                   (assoc-in [:a :b :y] 2))
                     ;; Descendant-then-prefix overlap
                     desc-pref (-> (dyn-id base)
                                   (assoc-in [:a :b :y] 2)
                                   (assoc-in [:a :b] {:overwrite 9}))
                     ;; Dynamic alias key inside path
                     k (dyn-id :b)
                     dyn-key (-> (dyn-id base)
                                 (assoc-in [:a :b :x] 10)
                                 (assoc-in [:a k :y] 20))
                     ;; Dynamic path local
                     p [:a :b :y]
                     dyn-path (-> (dyn-id base)
                                  (assoc-in [:a :b :x] 10)
                                  (assoc-in p 20))
                     ;; Empty path [] vs [nil]
                     empty-path (-> (dyn-id {})
                                    (assoc-in [] 1)
                                    (assoc-in [nil] 2))
                     ;; NaN and -0.0 / 0.0
                     neg-zero (-> (dyn-id {})
                                  (assoc-in [-0.0 :x] 1)
                                  (assoc-in [0.0 :y] 2))
                     ;; Multi-use intermediate in let must NOT lose snapshot
                     let-snap (let [m1 (assoc-in base [:a :b :y] 2)
                                    m2 (assoc-in m1 [:a :b :z] 3)]
                                [m1 m2])
                     ;; Shadowed local assoc-in
                     shadowed (let [assoc-in (fn [m ks v] (log! [:shadow ks v]) {:shadowed [m ks v]})]
                                (-> base
                                    (assoc-in [:a :b :y] 2)
                                    (assoc-in [:a :b :z] 3)))]
                 {:dup-leaf dup-leaf
                  :pref-desc pref-desc
                  :desc-pref desc-pref
                  :dyn-key dyn-key
                  :dyn-path dyn-path
                  :empty-path empty-path
                  :neg-zero neg-zero
                  :let-snap let-snap
                  :shadowed shadowed})"#,
        ),
        DiffCase::new(
            "proxy-receiver-effect-order-and-no-guard-probes",
            r#"(let [dyn-id (fn [x] x)
                     p-abx (dyn-id [:a :b :x])
                     p-aby (dyn-id [:a :b :y])
                     p-abz (dyn-id [:a :b :z])
                     run-recorded
                     (fn [f]
                       (let [events (atom [])
                             rec! (fn [e] (swap! events conj e))
                             make-proxy (fn [tag target]
                                          (js/Proxy. target
                                            #js {:get (fn [t prop _]
                                                        (rec! [:get tag (str prop)])
                                                        (js/Reflect.get t prop t))
                                                 :has (fn [t prop]
                                                        (rec! [:has tag (str prop)])
                                                        (js/Reflect.has t prop))
                                                 :getPrototypeOf (fn [t]
                                                                   (rec! [:proto tag])
                                                                   (js/Reflect.getPrototypeOf t))
                                                 :ownKeys (fn [t]
                                                            (rec! [:keys tag])
                                                            (js/Reflect.ownKeys t))
                                                 :getOwnPropertyDescriptor (fn [t prop]
                                                                             (rec! [:desc tag (str prop)])
                                                                             (js/Reflect.getOwnPropertyDescriptor t prop))}))
                             out (try [:ok (f make-proxy rec!)] (catch :default e [:err (vec (obs-err e))]))]
                         [out @events]))
                     check-eq
                     (fn [label cand-fn ctrl-fn]
                       (let [[cand-out cand-ev] (run-recorded cand-fn)
                             [ctrl-out ctrl-ev] (run-recorded ctrl-fn)]
                         (assert (= cand-out ctrl-out) (str label " result mismatch"))
                         (assert (= cand-ev ctrl-ev) (str label " proxy/effect event mismatch"))
                         cand-out))
                     ;; 1. Unknown Proxy receiver with pure values: guard must add zero probes
                     r-pure (check-eq :pure
                              (fn [mp _]
                                (let [p (mp :p #js {})]
                                  (-> (dyn-id p) (assoc-in [:a :b :x] 1) (assoc-in [:a :b :y] 2))))
                              (fn [mp _]
                                (let [p (mp :p #js {})]
                                  (-> (dyn-id p) (assoc-in p-abx 1) (assoc-in p-aby 2)))))
                     ;; 2. Unknown Proxy receiver with effectful first value: :v1 must log before any Proxy trap
                     r-eff1 (check-eq :eff1
                              (fn [mp rec!]
                                (let [p (mp :p #js {})]
                                  (-> (dyn-id p)
                                      (assoc-in [:a :b :x] (do (rec! :v1) 1))
                                      (assoc-in [:a :b :y] 2))))
                              (fn [mp rec!]
                                (let [p (mp :p #js {})]
                                  (-> (dyn-id p)
                                      (assoc-in p-abx (do (rec! :v1) 1))
                                      (assoc-in p-aby 2)))))
                     ;; 3. Unknown Proxy receiver with throwing first value: zero Proxy traps may fire
                     r-throw1 (let [[cand-out cand-ev]
                                    (run-recorded
                                      (fn [mp rec!]
                                        (let [p (mp :p #js {})]
                                          (-> (dyn-id p)
                                              (assoc-in [:a :b :x] (do (rec! :v1-throw) (throw (ex-info "v1-boom" {}))))
                                              (assoc-in [:a :b :y] 2)))))]
                                (assert (= cand-ev [:v1-throw]))
                                cand-out)
                     ;; 4. Unknown Proxy receiver with two effectful values
                     r-eff2 (check-eq :eff2
                              (fn [mp rec!]
                                (let [p (mp :p #js {})]
                                  (-> (dyn-id p)
                                      (assoc-in [:a :b :x] (do (rec! :e1) 1))
                                      (assoc-in [:a :b :y] (do (rec! :e2) 2)))))
                              (fn [mp rec!]
                                (let [p (mp :p #js {})]
                                  (-> (dyn-id p)
                                      (assoc-in p-abx (do (rec! :e1) 1))
                                      (assoc-in p-aby (do (rec! :e2) 2))))))
                     ;; 5. Proxy wrapping a real ArrayMap: exact trap count and order must match unfused
                     r-wrap (check-eq :wrap
                              (fn [mp _]
                                (let [p (mp :p {:a {:b {:x 0}}})]
                                  (-> (dyn-id p) (assoc-in [:a :b :y] 2) (assoc-in [:a :b :z] 3))))
                              (fn [mp _]
                                (let [p (mp :p {:a {:b {:x 0}}})]
                                  (-> (dyn-id p) (assoc-in p-aby 2) (assoc-in p-abz 3)))))
                     ;; 6. Proxy at intermediate shared ancestor :a
                     r-mid (check-eq :mid
                             (fn [mp rec!]
                               (let [p (mp :p #js {})]
                                 (-> (dyn-id {:a p})
                                     (assoc-in [:a :b :x] (do (rec! :m1) 1))
                                     (assoc-in [:a :b :y] 2))))
                             (fn [mp rec!]
                               (let [p (mp :p #js {})]
                                 (-> (dyn-id {:a p})
                                     (assoc-in p-abx (do (rec! :m1) 1))
                                     (assoc-in p-aby 2)))))
                     ;; 7. Proxy as a sibling key inside an ArrayMap
                     r-key (check-eq :key
                             (fn [mp _]
                               (let [pk (mp :k #js {})
                                     m (assoc (array-map pk 99) :a {:b {:x 0}})
                                     res (-> (dyn-id m) (assoc-in [:a :b :y] 2) (assoc-in [:a :b :z] 3))]
                                 [(get-in res [:a :b]) (get res pk)]))
                             (fn [mp _]
                               (let [pk (mp :k #js {})
                                     m (assoc (array-map pk 99) :a {:b {:x 0}})
                                     res (-> (dyn-id m) (assoc-in p-aby 2) (assoc-in p-abz 3))]
                                 [(get-in res [:a :b]) (get res pk)])))
                     ;; 8. Proxy as a key inside a HashMap (must not be probed during guard or assoc-in)
                     r-hm-key (let [m-cand-ev (atom [])
                                    m-ctrl-ev (atom [])
                                    make-p (fn [ev]
                                             (js/Proxy. #js {}
                                               #js {:get (fn [t prop _]
                                                           (swap! ev conj [:get (str prop)])
                                                           (js/Reflect.get t prop t))
                                                    :has (fn [t prop]
                                                           (swap! ev conj [:has (str prop)])
                                                           (js/Reflect.has t prop))
                                                    :getPrototypeOf (fn [t]
                                                                      (swap! ev conj [:proto])
                                                                      (js/Reflect.getPrototypeOf t))}))
                                    pk1 (make-p m-cand-ev)
                                    m1 (assoc (hamt-of 12) pk1 99 :a {:b {:x 0}})
                                    _ (reset! m-cand-ev [])
                                    res1 (-> (dyn-id m1) (assoc-in [:a :b :y] 2) (assoc-in [:a :b :z] 3))
                                    ev1 @m-cand-ev
                                    pk2 (make-p m-ctrl-ev)
                                    m2 (assoc (hamt-of 12) pk2 99 :a {:b {:x 0}})
                                    _ (reset! m-ctrl-ev [])
                                    res2 (-> (dyn-id m2) (assoc-in p-aby 2) (assoc-in p-abz 3))
                                    ev2 @m-ctrl-ev]
                                (assert (= (get-in res1 [:a :b]) (get-in res2 [:a :b])))
                                (assert (= ev1 ev2) "hm-key proxy event mismatch")
                                (get-in res1 [:a :b]))
                     ;; 9. Proxy key occupying the exact HAMT leaf slot for :a's low 5 hash bits
                     r-hm-leaf-key (let [h-same-slot (bit-xor (hash :a) 32)
                                         run-one
                                         (fn [fused?]
                                           (let [ev (atom [])
                                                 ck (CollideKey. :slot :pk h-same-slot)
                                                 pk (js/Proxy. ck
                                                      #js {:get (fn [t prop _]
                                                                  (swap! ev conj [:get (str prop)])
                                                                  (js/Reflect.get t prop t))
                                                           :has (fn [t prop]
                                                                  (swap! ev conj [:has (str prop)])
                                                                  (js/Reflect.has t prop))
                                                           :getPrototypeOf (fn [t]
                                                                             (swap! ev conj [:proto])
                                                                             (js/Reflect.getPrototypeOf t))})
                                                 ;; Build a HashMap whose root slot for :a's low 5 bits is leaf `pk`
                                                 m (hash-map pk 99)
                                                 _ (reset! ev [])
                                                 res (if fused?
                                                       (-> (dyn-id m) (assoc-in [:a :b :y] 2) (assoc-in [:a :b :z] 3))
                                                       (-> (dyn-id m) (assoc-in p-aby 2) (assoc-in p-abz 3)))]
                                             [(get-in res [:a :b]) @ev]))
                                         [r1 ev1] (run-one true)
                                         [r2 ev2] (run-one false)]
                                     (assert (= r1 r2))
                                     (assert (= ev1 ev2) "hm-leaf-key proxy event mismatch")
                                     r1)]
                 {:r-pure r-pure
                  :r-eff1 r-eff1
                  :r-throw1 r-throw1
                  :r-eff2 r-eff2
                  :r-wrap r-wrap
                  :r-mid r-mid
                  :r-key r-key
                  :r-hm-key r-hm-key
                  :r-hm-leaf-key r-hm-leaf-key})"#,
        ),
        DiffCase::new(
            "intervening-effect-mutates-ancestor-storage-guarded-and-guardless",
            r#"(let [dyn-id (fn [x] x)
                     ;; Blocker 2 exact scenario: escaped local m mutated by step 0 value
                     r-escaped-local (let [m {:a {:x 0}}
                                           arr (.find (js/Object.values m) js/Array.isArray)]
                                       (try
                                         [:ok (-> m
                                                  (assoc-in [:a :x] (do (aset arr 1 42) 1))
                                                  (assoc-in [:a :y] 2))]
                                         (catch :default e [:err (obs-err e)])))
                     ;; Same scenario with dynamic/guarded receiver (distinct non-pooled map)
                     r-guarded-v0 (let [m {:a {:x (dyn-id 0)}}
                                        arr (.find (js/Object.values m) js/Array.isArray)]
                                    (try
                                      [:ok (-> (dyn-id m)
                                               (assoc-in [:a :x] (do (aset arr 1 42) 1))
                                               (assoc-in [:a :y] 2))]
                                      (catch :default e [:err (obs-err e)])))
                     ;; Guarded with two effectful values where step 0 mutates arr
                     r-guarded-v0-v1 (let [m {:a {:x (dyn-id 0)}}
                                           arr (.find (js/Object.values m) js/Array.isArray)]
                                       (try
                                         [:ok (-> (dyn-id m)
                                                  (assoc-in [:a :x] (do (aset arr 1 42) (eff :g1 1)))
                                                  (assoc-in [:a :y] (eff :g2 2)))]
                                         (catch :default e [:err (obs-err e)])))
                     ;; Step 1 mutates sibling entry in original m's backing array after step 0 copied m
                     r-delayed-rebuild (let [m {:a {:x (dyn-id 0)} :other 1}
                                             arr (.find (js/Object.values m) js/Array.isArray)]
                                         (-> (dyn-id m)
                                             (assoc-in [:a :x] 1)
                                             (assoc-in [:a :y] (do (aset arr 3 999) 2))))
                     ;; Pre-chain mutation of escaped local initialized with nil child
                     r-pre-mut-nil (let [m {:a nil :tag (dyn-id 1)}
                                         arr (.find (js/Object.values m) js/Array.isArray)]
                                     (aset arr 1 {:b {:x 99}})
                                     (-> m
                                         (assoc-in [:a :b :y] 1)
                                         (assoc-in [:a :b :z] 2)))
                     ;; Escaped inner child inside fresh outer map literal
                     r-escaped-inner (let [inner {:b {:x (dyn-id 0)}}
                                           arr (.find (js/Object.values inner) js/Array.isArray)]
                                       (try
                                         [:ok (-> {:a inner}
                                                  (assoc-in [:a :b :x] (do (aset arr 1 42) 1))
                                                  (assoc-in [:a :b :y] 2))]
                                         (catch :default e [:err (obs-err e)])))
                     ;; Single-use local captured across fn calls
                     r-captured-fn (let [m {:a {:x (dyn-id 0) :y 0}}
                                         f (fn [g]
                                             (-> m
                                                 (assoc-in [:a :x] (g))
                                                 (assoc-in [:a :y] 0)))
                                         res1 (f (fn [] 0))
                                         arr (.find (js/Object.values res1) js/Array.isArray)]
                                     (try
                                       [:ok (f (fn [] (aset arr 1 42) 1))]
                                       (catch :default e [:err (obs-err e)])))]
                 (assert (= (first r-escaped-local) :err))
                 (assert (= (first r-guarded-v0) :err))
                 (assert (= (first r-guarded-v0-v1) :err))
                 (assert (= (:other r-delayed-rebuild) 1))
                 (assert (= (get-in r-pre-mut-nil [:a :b :x]) 99))
                 (assert (= (first r-escaped-inner) :err))
                 {:r-escaped-local r-escaped-local
                  :r-guarded-v0 r-guarded-v0
                  :r-guarded-v0-v1 r-guarded-v0-v1
                  :r-delayed-rebuild r-delayed-rebuild
                  :r-pre-mut-nil r-pre-mut-nil
                  :r-escaped-inner r-escaped-inner
                  :r-captured-fn r-captured-fn})"#,
        ),
        DiffCase::new(
            "leaf-suffix-dispatch-mutates-ancestor-and-backing-storage-probes",
            r#"(let [dyn-id (fn [x] x)
                     ;; Blocker 1: custom leaf -assoc returns itself and mutates original m's backing :other to 999 on :y
                     r-custom-leaf-mut
                     (let [arr-ref (atom nil)
                           custom (reify
                                    ICounted
                                    (-count [_] 0)
                                    ILookup
                                    (-lookup [_ _] nil)
                                    (-lookup [_ _ nf] nf)
                                    IAssociative
                                    (-contains-key? [_ _] false)
                                    (-assoc [this k v]
                                      (log! [:mut-custom-assoc k v])
                                      (when (= k :y)
                                        (aset @arr-ref 3 999))
                                      this)
                                    ISeqable
                                    (-seq [_] nil))
                           m {:a custom :other (dyn-id 1)}
                           arr (.find (js/Object.values m) js/Array.isArray)]
                       (reset! arr-ref arr)
                       (let [res (-> (dyn-id m)
                                     (assoc-in [:a :x] 10)
                                     (assoc-in [:a :y] 20))]
                         (assert (= (:other res) 1) (str "expected :other 1, got " (:other res)))
                         (:other res)))
                     ;; Blocker 1 variant: custom unshared suffix mutates ancestor :other on step 2
                     r-custom-suffix-mut
                     (let [arr-ref (atom nil)
                           custom (reify
                                    ICounted
                                    (-count [_] 0)
                                    ILookup
                                    (-lookup [_ _] nil)
                                    (-lookup [_ _ nf] nf)
                                    IAssociative
                                    (-contains-key? [_ _] false)
                                    (-assoc [this k v]
                                      (log! [:suffix-custom-assoc k v])
                                      (aset @arr-ref 3 888)
                                      this)
                                    ISeqable
                                    (-seq [_] nil))
                           m {:a {:b {:x 0} :c custom} :other (dyn-id 1)}
                           arr (.find (js/Object.values m) js/Array.isArray)]
                       (reset! arr-ref arr)
                       (let [res (-> (dyn-id m)
                                     (assoc-in [:a :b :y] 1)
                                     (assoc-in [:a :c :p :q] 2)
                                     (assoc-in [:a :b :z] 3))]
                         (assert (= (:other res) 1) (str "expected suffix :other 1, got " (:other res)))
                         (:other res)))
                     ;; Blocker 2: logging getter at backing-array index 2 of {:a {:x 0} :other 1}
                     r-backing-getter
                     (let [reads (atom 0)
                           m {:a {:x (dyn-id 0)} :other 1}
                           arr (.find (js/Object.values m) js/Array.isArray)]
                       (js/Object.defineProperty arr "2"
                         #js {:enumerable true
                              :configurable true
                              :get (fn []
                                     (swap! reads inc)
                                     (log! :arr-idx2-get)
                                     :other)})
                       (let [res (-> (dyn-id m)
                                     (assoc-in [:a :x] 1)
                                     (assoc-in [:a :y] 2))]
                         (assert (= @reads 1) (str "expected 1 getter read, got " @reads))
                         {:res res :reads @reads}))
                     ;; Blocker 2 variant: Proxy replacing backing array on genuine ArrayMapCell
                     r-backing-proxy
                     (let [events (atom [])
                           m {:a {:x (dyn-id 0)} :other 1}
                           arr-key (.find (js/Object.keys m) (fn [k] (js/Array.isArray (aget m k))))
                           orig-arr (aget m arr-key)
                           p-arr (js/Proxy. orig-arr
                                   #js {:get (fn [t prop r]
                                               (swap! events conj [:get (str prop)])
                                               (js/Reflect.get t prop r))
                                        :has (fn [t prop]
                                               (swap! events conj [:has (str prop)])
                                               (js/Reflect.has t prop))
                                        :getOwnPropertyDescriptor (fn [t prop]
                                                                    (swap! events conj [:desc (str prop)])
                                                                    (js/Reflect.getOwnPropertyDescriptor t prop))})]
                       (aset m arr-key p-arr)
                       (let [res (-> (dyn-id m)
                                     (assoc-in [:a :x] 1)
                                     (assoc-in [:a :y] 2))]
                         {:res res :events @events}))
                     ;; Blocker 2 variant: getter on m's own backing-array property
                     r-own-prop-getter
                     (let [reads (atom 0)
                           m {:a {:x (dyn-id 0)} :other 1}
                           arr-key (.find (js/Object.keys m) (fn [k] (js/Array.isArray (aget m k))))
                           orig-arr (aget m arr-key)]
                       (js/Object.defineProperty m arr-key
                         #js {:enumerable true
                              :configurable true
                              :get (fn []
                                     (swap! reads inc)
                                     (log! :own-arr-get)
                                     orig-arr)})
                       (let [res (-> (dyn-id m)
                                     (assoc-in [:a :x] 1)
                                     (assoc-in [:a :y] 2))]
                         {:res res :reads @reads}))
                     ;; Fresh array-map with effectful & throwing values (guardless eligible)
                     r-fresh-amap-eff
                     (let [ok (-> (array-map :a (array-map :b (array-map :w 0)))
                                  (assoc-in [:a :b :x] (eff :am1 1))
                                  (assoc-in [:a :b :y] (eff :am2 2))
                                  (assoc-in [:a :c :p] (eff :am3 3)))
                           err (try
                                 (-> (array-map :a (array-map :b (array-map :w 0)))
                                     (assoc-in [:a :b :x] (eff :ame1 1))
                                     (assoc-in [:a :b :y] (do (log! :ame2-throw) (throw (ex-info "amap-boom" {}))))
                                     (assoc-in [:a :b :z] (eff :ame3-never 3)))
                                 (catch :default e (obs-err e)))]
                       {:ok ok :err err})
                     ;; Fresh literal leaf promotion (7 -> 9 entries) & single-use let chain
                     r-fresh-lit-promote
                     (let [m0 {:a {:b {:k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6}}}
                           m1 (assoc-in m0 [:a :b :k7] 7)
                           m2 (assoc-in m1 [:a :b :k8] 8)
                           m3 (assoc-in m2 [:a :b :k9] 9)]
                       (assert (instance? PersistentHashMap (get-in m3 [:a :b])))
                       m3)]
                 {:r-custom-leaf-mut r-custom-leaf-mut
                  :r-custom-suffix-mut r-custom-suffix-mut
                  :r-backing-getter r-backing-getter
                  :r-backing-proxy r-backing-proxy
                  :r-own-prop-getter r-own-prop-getter
                  :r-fresh-amap-eff r-fresh-amap-eff
                  :r-fresh-lit-promote r-fresh-lit-promote})"#,
        ),
    ];

    assert_differential_suite("assoc_in_ancestor_sharing", "", &cases);
}

#[test]
fn assoc_in_protocol_override_and_redef_differential() {
    // Separate program where `extend-type` overrides `PersistentArrayMap` IAssociative
    // and `with-redefs` overrides `assoc-in`, ensuring unsafe dispatch is rejected.
    let cases = vec![DiffCase::new(
        "with-redefs-assoc-in-and-specify-override",
        r#"(let [base {:a {:b {:x 1}}}
                 redef-res (with-redefs [assoc-in (fn [m ks v]
                                                    (log! [:redef-ai ks v])
                                                    (assoc m (first ks) v))]
                             (-> base
                                 (assoc-in [:a :b :y] 2)
                                 (assoc-in [:a :b :z] 3)))
                 spec-map (specify! (clone base)
                            IAssociative
                            (-assoc [this k v]
                              (log! [:spec-assoc k])
                              (assoc (into {} this) k v)))
                 spec-res (-> spec-map
                              (assoc-in [:a :b :y] 2)
                              (assoc-in [:a :b :z] 3))]
             {:redef-res redef-res :spec-res spec-res})"#,
    )];

    assert_differential_suite("assoc_in_protocol_override_and_redef", "", &cases);
}

/// Compile each origin in isolation so unrelated protocol extensions or
/// replacements in the full differential preamble cannot mask a rewrite.
fn check_assoc_in_origin(setup: &str, origin: &str) {
    for (base, prefix, parent) in [
        (origin.to_owned(), "", "r"),
        (format!("(array-map :p {origin})"), ":p", "(:p r)"),
    ] {
        let source = format!(
            r#"{setup}
               (let [r (-> {base} (assoc-in [{prefix} :a :x] 1) (assoc-in [{prefix} :a :y] 2))
                     a (:a {parent})]
                 (js/console.log "__PCE_DIFF__ " (js/JSON.stringify
                   #js ["origin" (:keep a) (:x a) (:y a)])))"#
        );
        for level in [
            OptimizationLevel::None,
            OptimizationLevel::Prepare,
            OptimizationLevel::Advanced,
        ] {
            let observed = compile_and_run_level(&source, level);
            assert_eq!(
                observed["origin"], r#"["origin",9,1,2]"#,
                "{level}: {source}"
            );
        }
    }
}

#[test]
fn assoc_in_origin_prior_shared_mutation() {
    check_assoc_in_origin(
        "(.push (.find (js/Object.values {}) js/Array.isArray) :a {:keep 9})",
        "{}",
    );
}

#[test]
fn assoc_in_origin_replaced_empty_constructor() {
    check_assoc_in_origin(
        "(set! cljs.core/PersistentArrayMap #js {:EMPTY {:a {:keep 9}}})",
        "{}",
    );
}

#[test]
fn assoc_in_origin_replaced_reader_metadata() {
    check_assoc_in_origin(
        "(set! cljs.core/with-meta (fn [m md] (array-map :a {:keep 9})))",
        "^{:tagged true} {:a nil}",
    );
}

#[test]
fn assoc_in_origin_replaced_calls() {
    check_assoc_in_origin(
        "(set! cljs.core/with-meta (fn [m md] (array-map :a {:keep 9})))",
        "(with-meta {:a nil} {:tagged true})",
    );
    check_assoc_in_origin(
        "(set! cljs.core/array-map (fn [k v] (if (= k :p) {:p v} {:a {:keep 9}})))",
        "(array-map :a nil)",
    );
}

#[test]
fn assoc_in_origin_pooled_nonempty() {
    // Only Advanced pools equal nonempty literals. Observe the mutated input
    // through an opaque read, then check that editing it retains the entry.
    let source = r#"
        (aset (.find (js/Object.values {:a nil}) js/Array.isArray) 1 {:keep 9})
        (let [m (aget #js [{:a nil}] 0)
              r (-> {:a nil} (assoc-in [:a :x] 1) (assoc-in [:a :y] 2))]
          (js/console.log "__PCE_DIFF__ " (js/JSON.stringify
            #js ["origin" (:keep (:a m)) (:keep (:a r))])))"#;
    let observed = compile_and_run_level(source, OptimizationLevel::Advanced);
    assert_eq!(observed["origin"], r#"["origin",9,9]"#);
}

#[test]
fn assoc_in_origin_pooled_path() {
    let source = r#"
        (let [tail (.find (js/Object.values [:a :x])
                     (fn [v] (and (js/Array.isArray v) (= 2 (.-length v)))))]
          (aset tail 1 :changed)
          (let [r (-> nil (assoc-in [:a :x] 1) (assoc-in [:a :y] 2))]
            (js/console.log "__PCE_DIFF__ " (js/JSON.stringify
              #js ["origin" (:changed (:a r)) (:x (:a r)) (:y (:a r))]))))"#;
    let observed = compile_and_run_level(source, OptimizationLevel::Advanced);
    assert_eq!(observed["origin"], r#"["origin",1,null,2]"#);
}

#[test]
fn assoc_in_origin_replaced_metadata_on_unshared_suffix() {
    let source = r#"
        (set! cljs.core/with-meta (fn [m md] (array-map :b {:keep 9})))
        (let [r (-> (array-map :a nil :other ^{:tagged true} {:b nil})
                    (assoc-in [:a :x] 1)
                    (assoc-in [:other :b :z] 3)
                    (assoc-in [:a :y] 2))]
          (js/console.log "__PCE_DIFF__ " (js/JSON.stringify
            #js ["origin" (:keep (:b (:other r))) (:z (:b (:other r))) (:y (:a r))])))"#;
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        let observed = compile_and_run_level(source, level);
        assert_eq!(observed["origin"], r#"["origin",9,3,2]"#, "{level}");
    }
}

#[test]
fn single_use_let_chain_linking_differential() {
    let cases = vec![
        DiffCase::new(
            "intervening-bindings-ending-in-binding-and-body",
            r#"(let [r-binding
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                           m1 (assoc-in m0 [:a :b :x] (eff :b-x 1))
                           u1 (eff :b-u1 10)
                           m2 (assoc-in m1 [:a :b :y] (eff :b-y u1))
                           u2 (eff :b-u2 (+ u1 5))
                           m3 (assoc-in m2 [:a :b :z] (eff :b-z u2))
                           u3 (eff :b-u3 [u1 u2])]
                       [m3 u3 (get-in m3 [:a :b :z])])
                     r-body
                     (let [m0 (array-map :a (array-map :b (array-map :w 1)))
                           m1 (assoc-in m0 [:a :b :x] (eff :bd-x 2))
                           u1 (eff :bd-u1 20)
                           m2 (assoc-in m1 [:a :b :y] (eff :bd-y u1))
                           u2 (eff :bd-u2 (+ u1 7))]
                       (assoc-in m2 [:a :b :z] (eff :bd-z u2)))
                     r-nil-body
                     (let [m1 (assoc-in nil [:p :q :x] (eff :nb-x 3))
                           u1 (eff :nb-u1 30)
                           m2 (assoc-in m1 [:p :q :y] (eff :nb-y u1))]
                       (assoc-in m2 [:p :q :z] (eff :nb-z (+ u1 1))))
                     r-lit-pure
                     (let [m0 {:lroot {:lrow {:w 4}}}
                           m1 (assoc-in m0 [:lroot :lrow :x] 1)
                           u1 [1 2]
                           m2 (assoc-in m1 [:lroot :lrow :y] 2)
                           u2 {:ok u1}
                           m3 (assoc-in m2 [:lroot :lrow :z] 3)]
                       [m3 u2])]
                 {:r-binding r-binding
                  :r-body r-body
                  :r-nil-body r-nil-body
                  :r-lit-pure r-lit-pure})"#,
        ),
        DiffCase::new(
            "multiple-interleaved-chains-and-nested-forks-with-intervening",
            r#"(let [dyn-id (fn [x] x)
                     ;; Two eligible interleaved unpooled chains with shared effect log
                     r-two-eff
                     (let [a0 (array-map :a (array-map :b (array-map :w 0)))
                           b0 nil
                           a1 (assoc-in a0 [:a :b :x] (eff :a1 1))
                           b1 (assoc-in b0 [:p :q :u] (eff :b1 10))
                           mid (eff :mid 99)
                           a2 (assoc-in a1 [:a :b :y] (eff :a2 mid))
                           b2 (assoc-in b1 [:p :q :v] (eff :b2 (+ mid 1)))]
                       [a2 b2])
                     ;; Two eligible interleaved fresh-literal chains (pure)
                     r-two-lit
                     (let [a0 {:la {:lb {:lw 10}}}
                           b0 {:lp {:lq {:lr 20}}}
                           a1 (assoc-in a0 [:la :lb :x] 1)
                           b1 (assoc-in b0 [:lp :lq :u] 3)
                           a2 (assoc-in a1 [:la :lb :y] 2)
                           b2 (assoc-in b1 [:lp :lq :v] 4)]
                       [a2 b2])
                     ;; Eligible chain interleaved with ineligible dynamic chain
                     r-mixed-elig
                     (let [a0 (array-map :a (array-map :b (array-map :w 0)))
                           b0 (dyn-id {:p {:q {:r 0}}})
                           a1 (assoc-in a0 [:a :b :x] (eff :me-a1 1))
                           b1 (assoc-in b0 [:p :q :u] (eff :me-b1 10))
                           a2 (assoc-in a1 [:a :b :y] (eff :me-a2 2))
                           b2 (assoc-in b1 [:p :q :v] (eff :me-b2 20))]
                       [a2 b2])
                     ;; Nested fork + direct leaf + unshared suffix split across intervening bindings
                     r-fork
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)
                                                       :c (array-map :r 0)
                                                       :s (array-map :t (array-map :u 0))))
                           m1 (assoc-in m0 [:a :b :x] (eff :fk-1 1))
                           u1 (eff :fk-u1 10)
                           m2 (assoc-in m1 [:a :direct] (eff :fk-2 u1))
                           u2 (eff :fk-u2 20)
                           m3 (assoc-in m2 [:a :s :t :v] (eff :fk-3 u2))
                           m4 (assoc-in m3 [:a :c :p] (eff :fk-4 4))
                           u3 (eff :fk-u3 30)
                           m5 (assoc-in m4 [:a :b :y] (eff :fk-5 u3))]
                       (assoc-in m5 [:a :c :q] (eff :fk-6 6)))
                     ;; Partial chain fusion: steps 0..2 fuse across u1, step 2 conflicts (:x again) after u2
                     r-partial
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                           m1 (assoc-in m0 [:a :b :x] (eff :pt-1 1))
                           u1 (eff :pt-u1 10)
                           m2 (assoc-in m1 [:a :b :y] (eff :pt-2 u1))
                           u2 (eff :pt-u2 20)
                           m3 (assoc-in m2 [:a :b :x] (eff :pt-3 u2))]
                       [m3 u1 u2])]
                 {:r-two-eff r-two-eff
                  :r-two-lit r-two-lit
                  :r-mixed-elig r-mixed-elig
                  :r-fork r-fork
                  :r-partial r-partial})"#,
        ),
        DiffCase::new(
            "shadowing-aliases-captures-and-later-reads",
            r#"(let [box (atom nil)
                     ;; Repeated same-name `m` shadowing across intervening bindings & inner `let` shadow
                     r-shadow-same
                     (let [m (array-map :a (array-map :b (array-map :w 0)))
                           m (assoc-in m [:a :b :x] (eff :sh-1 1))
                           u (let [m 999] (eff :sh-inner m))
                           m (assoc-in m [:a :b :y] (eff :sh-2 u))
                           m (assoc-in m [:a :b :z] (eff :sh-3 3))]
                       [m u])
                     ;; Unrelated rebinding shadowing `m` must NOT link old chain to new binding
                     r-shadow-rebind
                     (let [m (array-map :a (array-map :b (array-map :w 0)))
                           m (assoc-in m [:a :b :x] (eff :rb-1 1))
                           m (array-map :a (array-map :b (array-map :w 9)))
                           m (assoc-in m [:a :b :y] (eff :rb-2 2))]
                       m)
                     ;; Mid-let shadowing of `assoc-in`
                     r-shadow-fn
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                           m1 (assoc-in m0 [:a :b :x] (eff :sf-1 1))
                           assoc-in (fn [m ks v] (log! [:shadow-ai ks v]) {:shadowed [m ks v]})
                           m2 (assoc-in m1 [:a :b :y] (eff :sf-2 2))]
                       m2)
                     ;; Single-use multi-hop immutable alias
                     r-alias-single
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                           m1 (assoc-in m0 [:a :b :x] (eff :as-1 1))
                           a1 m1
                           u1 (eff :as-u1 10)
                           a2 a1
                           m2 (assoc-in a2 [:a :b :y] (eff :as-2 u1))]
                       [m2 u1])
                     ;; Escaping / multi-use alias must retain earlier version
                     r-alias-escape
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                           m1 (assoc-in m0 [:a :b :x] (eff :ae-1 1))
                           alias m1
                           m2 (assoc-in alias [:a :b :y] (eff :ae-2 2))]
                       [alias m2])
                     ;; Alias to base `m0` that escapes
                     r-base-alias-escape
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                           a0 m0
                           m1 (assoc-in a0 [:a :b :x] 1)
                           m2 (assoc-in m1 [:a :b :y] 2)]
                       [a0 m2])
                     ;; Closure capture of intermediate `m1`
                     r-cap-fn
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                           m1 (assoc-in m0 [:a :b :x] (eff :cf-1 1))
                           f (fn [] (get-in m1 [:a :b]))
                           m2 (assoc-in m1 [:a :b :y] (eff :cf-2 2))]
                       [(f) m2])
                     ;; Reify capture of intermediate `m1`
                     r-cap-reify
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                           m1 (assoc-in m0 [:a :b :x] (eff :cr-1 1))
                           r (reify IDeref (-deref [_] (get-in m1 [:a :b])))
                           m2 (assoc-in m1 [:a :b :y] (eff :cr-2 2))]
                       [@r m2])
                     ;; Implicit reify capture of `m1` without any body read (capture-table only)
                     r-cap-reify-implicit
                     (let [m1 (assoc-in nil [:a :x] (eff :cri-1 1))
                           r (reify IDeref (-deref [_] 0))
                           m2 (assoc-in m1 [:a :y] (eff :cri-2 2))]
                       [@r m2])
                     ;; Implicit reify capture of shadowed-tail alias `a1` without any body read
                     r-cap-reify-alias
                     (let [m1 (assoc-in nil [:a :x] (eff :cra-1 1))
                           a1 m1
                           m1 0
                           r (reify IDeref (-deref [_] 0))
                           m2 (assoc-in a1 [:a :y] (eff :cra-2 2))]
                       [@r m1 m2])
                     ;; Implicit reify nested inside intervening fn and inside m2 operand
                     r-cap-reify-nested
                     (let [r1 (let [m1 (assoc-in nil [:a :x] (eff :crn-1 1))
                                    f (fn [] (reify IDeref (-deref [_] 7)))
                                    m2 (assoc-in m1 [:a :y] (eff :crn-2 2))]
                                [@(f) m2])
                           r2 (let [m1 (assoc-in nil [:a :x] (eff :crn-3 3))
                                    m2 (assoc-in m1 [:a :y] (reify IDeref (-deref [_] 8)))]
                                [@(get-in m2 [:a :y]) (get-in m2 [:a :x])])
                           r3 (let [m1 (assoc-in nil [:a :x] (eff :crn-4 4))
                                    m2 (assoc-in m1 [:a :y] (eff :crn-5 5))
                                    r (reify IDeref (-deref [_] 9))]
                                [@r m2])]
                       [r1 r2 r3])
                     ;; Capture-table-only method.captures after dead-branch folding (`fn`, `specify!`, `reify` IFn+recur)
                     r-cap-method-table-only
                     (let [r-fn
                           (let [m1 (assoc-in nil [:a :x] (eff :cmt-1 1))
                                 a1 m1
                                 m1 0
                                 f (fn [n]
                                     (if (let [dead false] dead)
                                       a1
                                       (+ n 40)))
                                 m2 (assoc-in a1 [:a :y] (eff :cmt-2 2))]
                             [(f 2) m1 m2])
                           r-spec
                           (let [m1 (assoc-in nil [:a :x] (eff :cmt-3 3))
                                 a1 m1
                                 m1 0
                                 f (specify! {}
                                     IFn
                                     (-invoke ([_ n]
                                       (if (let [dead false] dead)
                                         a1
                                         (+ n 40)))))
                                 m2 (assoc-in a1 [:a :y] (eff :cmt-4 4))]
                             [(f 2) m1 m2])
                           r-reify-ifn
                           (let [m1 (assoc-in nil [:a :x] (eff :cmt-5 5))
                                 a1 m1
                                 m1 0
                                 f (reify
                                     IFn
                                     (-invoke [_ n]
                                       (if (let [dead false] dead)
                                         a1
                                         (if (pos? n) (recur (dec n)) 42))))
                                 m2 (assoc-in a1 [:a :y] (eff :cmt-6 6))]
                             [(f 2) m1 m2])]
                       [r-fn r-spec r-reify-ifn])
                     ;; Atom escape of intermediate `m1`
                     r-cap-atom
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                           m1 (assoc-in m0 [:a :b :x] (eff :ca-1 1))
                           _ (reset! box m1)
                           m2 (assoc-in m1 [:a :b :y] (eff :ca-2 2))]
                       [@box m2])
                     ;; Later read of `m1` in intervening binding
                     r-later-read
                     (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                           m1 (assoc-in m0 [:a :b :x] (eff :lr-1 1))
                           seen (get-in m1 [:a :b :x])
                           m2 (assoc-in m1 [:a :b :y] (eff :lr-2 seen))]
                       [m1 m2 seen])]
                 (assert (nil? (get-in r-shadow-rebind [:a :b :x])))
                 (assert (= (get-in r-shadow-rebind [:a :b :w]) 9))
                 (assert (nil? (get-in (first r-alias-escape) [:a :b :y])))
                 (assert (= (get-in (second r-alias-escape) [:a :b :y]) 2))
                 {:r-shadow-same r-shadow-same
                  :r-shadow-rebind r-shadow-rebind
                  :r-shadow-fn r-shadow-fn
                  :r-alias-single r-alias-single
                  :r-alias-escape r-alias-escape
                  :r-base-alias-escape r-base-alias-escape
                  :r-cap-fn r-cap-fn
                  :r-cap-reify r-cap-reify
                  :r-cap-reify-implicit r-cap-reify-implicit
                  :r-cap-reify-alias r-cap-reify-alias
                  :r-cap-reify-nested r-cap-reify-nested
                  :r-cap-method-table-only r-cap-method-table-only
                  :r-cap-atom r-cap-atom
                  :r-later-read r-later-read})"#,
        ),
        DiffCase::new(
            "throwing-intervening-expressions-and-step-throws",
            r#"(let [;; Throwing intervening binding on unpooled array-map (chain ending in binding)
                     t-amap-mid
                     (try
                       [:ok (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                                  m1 (assoc-in m0 [:a :b :x] (eff :tam-1 1))
                                  u1 (do (log! :tam-throw) (throw (ex-info "inter-mid" {:at 1})))
                                  m2 (assoc-in m1 [:a :b :y] (eff :tam-2-never u1))]
                              m2)]
                       (catch :default e [:err (obs-err e)]))
                     ;; Throwing intervening binding before chain ending in `body` (nil base)
                     t-nil-before-body
                     (try
                       [:ok (let [m1 (assoc-in nil [:a :b :x] (eff :tnb-1 1))
                                  u1 (eff :tnb-u1 10)
                                  m2 (assoc-in m1 [:a :b :y] (eff :tnb-2 u1))
                                  u2 (do (log! :tnb-throw) (throw (ex-info "inter-body" {:at 2})))]
                              (assoc-in m2 [:a :b :z] (eff :tnb-3-never u2)))]
                       (catch :default e [:err (obs-err e)]))
                     ;; Throwing intervening binding on potentially pooled map literal
                     t-pooled-mid
                     (try
                       [:ok (let [m0 {:tp {:tb {:tw 0}}}
                                  m1 (assoc-in m0 [:tp :tb :x] 1)
                                  u1 (do (log! :tpm-throw) (throw (ex-info "pooled-mid" {})))
                                  m2 (assoc-in m1 [:tp :tb :y] u1)]
                              m2)]
                       (catch :default e [:err (obs-err e)]))
                     ;; Throwing step 0 val_expr before intervening binding
                     t-step0
                     (try
                       [:ok (let [m0 (array-map :a (array-map :b (array-map :w 0)))
                                  m1 (assoc-in m0 [:a :b :x] (do (log! :ts0-throw) (throw (ex-info "s0" {}))))
                                  u1 (eff :ts0-never-u1 10)
                                  m2 (assoc-in m1 [:a :b :y] (eff :ts0-never-2 u1))]
                              m2)]
                       (catch :default e [:err (obs-err e)]))
                     ;; Throwing inside interleaved second chain stops first chain before its later step
                     t-interleaved
                     (try
                       [:ok (let [a0 (array-map :a (array-map :b (array-map :w 0)))
                                  b0 nil
                                  a1 (assoc-in a0 [:a :b :x] (eff :ti-a1 1))
                                  b1 (assoc-in b0 [:p :q :u] (do (log! :ti-b1-throw) (throw (ex-info "b1" {}))))
                                  a2 (assoc-in a1 [:a :b :y] (eff :ti-a2-never 2))
                                  b2 (assoc-in b1 [:p :q :v] (eff :ti-b2-never 3))]
                              [a2 b2])]
                       (catch :default e [:err (obs-err e)]))]
                 {:t-amap-mid t-amap-mid
                  :t-nil-before-body t-nil-before-body
                  :t-pooled-mid t-pooled-mid
                  :t-step0 t-step0
                  :t-interleaved t-interleaved})"#,
        ),
    ];

    assert_differential_suite("single_use_let_chain_linking", "", &cases);
}

// ---------------------------------------------------------------------------
// 7. Mixed assoc / dissoc / update fusion differential tests (light-cljs-1271)
// ---------------------------------------------------------------------------

pub(super) fn unfused_updates(js: &str) -> usize {
    ["rt$update(", "rt$updateSite3(", "rt$updateSite4("]
        .iter()
        .map(|site| js.matches(site).count())
        .sum()
}

#[test]
fn mixed_map_edit_fusion_differential() {
    let extra_preamble = r#"
(def js-recv-host
  #js {:tag "host"
       :m0 (js* "function(old) { return [old, this === null, this && this.tag]; }")
       :m4 (js* "function(old, a, b, c, d) { return [old, a, b, c, d, this === arguments.callee, this && this.tag]; }")})
(set! (.-__mixedGlobalHost js/globalThis) js-recv-host)
(def js-this-check-small
  (js* "function(old, a) { return [old, a, this === null]; }"))
(def js-this-check-apply
  (js* "function selfFn(old, a, b, c, d) { return [old, a, b, c, d, this === selfFn]; }"))
(defn mixed-multi-arity
  ([x] [:a1 x])
  ([x y] [:a2 x y])
  ([x y z] [:a3 x y z])
  ([x y z w] [:a4 x y z w])
  ([x y z w & more] [:avar x y z w (vec more) (seq? more)]))
(defrecord MixedIfnObj [bias]
  IFn
  (-invoke [_ x] (+ bias x))
  (-invoke [_ x a] (+ bias x a))
  (-invoke [_ x a b c d] (+ bias x a b c d)))
"#;

    let cases = vec![
        DiffCase::new(
            "mixed-fresh-literals-let-and-with-meta",
            r#"(let [r-lit (-> {:a 10 :b 20 :c 30 :d 40}
                              (assoc :e 50)
                              (dissoc :b)
                              (update :a + 5)
                              (assoc :f 60))
                     r-amap (-> (array-map :a 1 :b 2 :c 3)
                                (dissoc :b)
                                (update :a * 10)
                                (assoc :d 4))
                     r-meta-call (-> (with-meta {:a 100 :b 200 :c 300} {:tag :mc})
                                     (assoc :d 400)
                                     (dissoc :b)
                                     (update :a inc))
                     r-meta-reader (-> ^{:tag :mr} {:a 101 :b 201 :c 301}
                                       (assoc :d 401)
                                       (dissoc :b)
                                       (update :a inc))
                     r-meta-nil (-> (with-meta {:a 7 :b 8} nil)
                                    (dissoc :b)
                                    (update :a inc))
                     r-let-adj (let [m0 {:k1 1 :k2 2 :k3 3}
                                     m1 (assoc m0 :k4 4)
                                     m2 (dissoc m1 :k2)
                                     m3 (update m2 :k1 + 9)]
                                 (assoc m3 :k5 5))
                     r-let-body (let [m0 {:p 1 :q 2 :r 3}]
                                  (-> m0 (dissoc :q) (update :p inc) (assoc :s 4)))
                     r-let-pure-gap (let [m0 {:u 10 :v 20}
                                          z (eff :gap 7)
                                          m1 (assoc m0 :w z)
                                          m2 (dissoc m1 :v)]
                                      (update m2 :u + z))
                     r-let-eff-gap (let [m0 {:u (eff :m0-u 10) :v 20}
                                         z (eff :gap2 7)
                                         m1 (assoc m0 :w z)
                                         m2 (dissoc m1 :v)]
                                     (update m2 :u + z))]
                 (assert (instance? PersistentArrayMap r-lit))
                 (assert (= (vec (keys r-lit)) [:a :c :d :e :f]))
                 (assert (= (meta r-meta-call) {:tag :mc}))
                 (assert (= (meta r-meta-reader) {:tag :mr}))
                 (assert (nil? (meta r-meta-nil)))
                 {:r-lit r-lit :r-amap r-amap :r-meta-call r-meta-call
                  :r-meta-reader r-meta-reader :r-meta-nil r-meta-nil
                  :r-let-adj r-let-adj :r-let-body r-let-body
                  :r-let-pure-gap r-let-pure-gap :r-let-eff-gap r-let-eff-gap})"#,
        ),
        DiffCase::new(
            "mixed-eight-entry-promotion-and-non-promotion",
            r#"(let [;; 8 entries -> add 9th -> remove 1st: MUST promote to PersistentHashMap!
                     add-then-rem (-> {:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8}
                                      (assoc :k9 9)
                                      (dissoc :k1))
                     ;; 8 entries -> update absent 9th -> remove 1st: MUST promote!
                     upd-absent-then-rem (-> {:k1 11 :k2 12 :k3 13 :k4 14 :k5 15 :k6 16 :k7 17 :k8 18}
                                             (update :k9 (fnil inc 0))
                                             (dissoc :k1))
                     ;; 7 entries -> variadic assoc adding 2 -> dissoc 2: MUST promote!
                     var-cross-then-rem (-> {:k1 21 :k2 22 :k3 23 :k4 24 :k5 25 :k6 26 :k7 27}
                                            (assoc :k8 28 :k9 29)
                                            (dissoc :k1 :k2))
                     ;; 8 entries -> remove 1st -> add 9th: NEVER crosses 8, STAYS ArrayMap!
                     rem-then-add (-> {:k1 31 :k2 32 :k3 33 :k4 34 :k5 35 :k6 36 :k7 37 :k8 38}
                                      (dissoc :k1)
                                      (assoc :k9 39))
                     ;; 8 entries -> update present -> remove -> add -> update present: STAYS ArrayMap!
                     upd-pres-rem-add (-> {:k1 41 :k2 42 :k3 43 :k4 44 :k5 45 :k6 46 :k7 47 :k8 48}
                                          (update :k1 + 10)
                                          (dissoc :k2)
                                          (assoc :k9 49)
                                          (update :k8 * 2))
                     ;; Prefix stays <= 8, then later step promotes -> suffix runs on fused 8-entry map!
                     prefix-then-promote (-> {:k1 51 :k2 52 :k3 53 :k4 54 :k5 55 :k6 56 :k7 57}
                                             (update :k1 inc)
                                             (dissoc :k2)
                                             (assoc :k8 58)
                                             (assoc :k9 59)
                                             (assoc :k10 60)
                                             (dissoc :k3))]
                 (assert (instance? PersistentHashMap add-then-rem))
                 (assert (instance? PersistentHashMap upd-absent-then-rem))
                 (assert (instance? PersistentHashMap var-cross-then-rem))
                 (assert (instance? PersistentArrayMap rem-then-add))
                 (assert (= (vec (keys rem-then-add)) [:k2 :k3 :k4 :k5 :k6 :k7 :k8 :k9]))
                 (assert (instance? PersistentArrayMap upd-pres-rem-add))
                 (assert (instance? PersistentHashMap prefix-then-promote))
                 {:add-then-rem add-then-rem
                  :upd-absent-then-rem upd-absent-then-rem
                  :var-cross-then-rem var-cross-then-rem
                  :rem-then-add rem-then-add
                  :upd-pres-rem-add upd-pres-rem-add
                  :prefix-then-promote prefix-then-promote})"#,
        ),
        DiffCase::new(
            "mixed-nil-empty-and-fresh-identity",
            r#"(let [n-dissoc (-> nil (dissoc :a) (dissoc :b))
                     n-dissoc-assoc (-> nil (dissoc :a) (assoc :b 2))
                     n-dissoc-assoc-upd (-> nil (dissoc :a) (assoc :b 2) (update :c (fnil inc 0)))
                     n-upd-assoc (-> nil (update :a (fnil inc 10)) (assoc :b 20))
                     empty-res (-> {:ea 1 :eb 2} (dissoc :ea) (dissoc :eb))
                     empty-meta (-> (with-meta {:ea 11 :eb 12} {:em true}) (dissoc :ea) (dissoc :eb))
                     empty-then-add (-> {:ea 21} (dissoc :ea) (assoc :eb 22))
                     ;; Fresh identity on all-constant fused results (must NOT constant-pool!)
                     make-const (fn [] (-> {:ca 1 :cb 2} (assoc :cc 3) (dissoc :cb)))
                     c1 (make-const)
                     c2 (make-const)
                     lit {:ca 1 :cc 3}
                     make-empty (fn [] (-> {:da 1 :db 2} (dissoc :da) (dissoc :db)))
                     e1 (make-empty)
                     e2 (make-empty)]
                 (assert (nil? n-dissoc))
                 (assert (instance? PersistentArrayMap empty-res))
                 (assert (empty? empty-res))
                 (assert (= (meta empty-meta) {:em true}))
                 (assert (not (identical? c1 c2)))
                 (assert (not (identical? c1 lit)))
                 (assert (not (identical? e1 e2)))
                 (assert (not (identical? e1 {})))
                 {:n-dissoc n-dissoc :n-dissoc-assoc n-dissoc-assoc
                  :n-dissoc-assoc-upd n-dissoc-assoc-upd :n-upd-assoc n-upd-assoc
                  :empty-res empty-res :empty-meta empty-meta
                  :empty-then-add empty-then-add :c1 c1})"#,
        ),
        DiffCase::new(
            "mixed-updater-arities-receivers-and-callables",
            r#"(let [ifn-obj (->MixedIfnObj 100)
                     kw-map {:x 42}
                     fn-var #'mixed-multi-arity
                     ;; Arities 0..5 extra args (total args 1..6)
                     r-arities (-> {:a0 1 :a1 1 :a2 1 :a3 1 :a4 1 :a5 1 :drop 0}
                                   (dissoc :drop)
                                   (update :a0 mixed-multi-arity)
                                   (update :a1 mixed-multi-arity 2)
                                   (update :a2 mixed-multi-arity 2 3)
                                   (update :a3 mixed-multi-arity 2 3 4)
                                   (update :a4 mixed-multi-arity 2 3 4 5)
                                   (update :a5 mixed-multi-arity 2 3 4 5 6))
                     ;; JS receiver semantics: <= 3 extra args -> this===null; 4+ -> this===fn; js/obj.method detached!
                     r-recv (-> {:j0 10 :j1 11 :j4 12 :jm4 13 :g0 14 :g4 15 :drop 0}
                                (dissoc :drop)
                                (update :j0 js-recv-host.m0)
                                (update :j1 js-this-check-small 2)
                                (update :j4 js-this-check-apply 2 3 4 5)
                                (update :jm4 js-recv-host.m4 2 3 4 5)
                                (update :g0 js/globalThis.__mixedGlobalHost.m0)
                                (update :g4 js/globalThis.__mixedGlobalHost.m4 2 3 4 5))
                     ;; Non-function IFn callables: keyword, map, set, vector, Var, deftype/defrecord IFn
                     r-callables (-> {:kw kw-map :mp :k :st :yes :vc 1 :vr 5 :rec0 1 :rec1 2 :rec4 3}
                                     (dissoc :missing)
                                     (update :kw :x)
                                     (update :mp {:k :found})
                                     (update :st #{:yes :no})
                                     (update :vc [:zero :one :two])
                                     (update :vr fn-var 6 7 8 9)
                                     (update :rec0 ifn-obj)
                                     (update :rec1 ifn-obj 10)
                                     (update :rec4 ifn-obj 1 2 3 4))
                     ;; Absent key passes nil as old value
                     r-absent (-> {:present 1 :drop 2}
                                  (dissoc :drop)
                                  (update :absent (fn [old a b c d] [old a b c d]) 1 2 3 4))
                     ;; Shadowed local update/assoc/dissoc must NOT be fused
                     r-shadow (let [update (fn [m k _] (log! [:shadow-upd k]) (assoc m k :shadowed))]
                                (-> {:sa 1 :sb 2}
                                    (dissoc :sb)
                                    (update :sa inc)))]
                 {:r-arities r-arities
                  :r-recv r-recv
                  :r-callables r-callables
                  :r-absent r-absent
                  :r-shadow r-shadow})"#,
        ),
        DiffCase::new(
            "mixed-effects-and-exceptions-exact-order",
            r#"(let [;; Base dissoc'd key with side effect MUST still evaluate in exact order
                     r-eff-order (-> {:a (eff :base-a 1) :b (eff :base-b 2)}
                                     (assoc :c (eff :assoc-c 3))
                                     (dissoc :b)
                                     (update :a (eff :upd-fn (fn [old x] (log! [:upd-run old x]) (+ old x)))
                                                (eff :upd-arg 10))
                                     (assoc :d (eff :assoc-d 4)))
                     ;; Exception in base value stops everything after
                     e-base (try
                              (-> {:a (eff :eb-a 1) :b (do (log! :eb-throw) (throw (ex-info "base-boom" {})))}
                                  (dissoc :b)
                                  (assoc :c (eff :eb-never 3)))
                              (catch :default e (obs-err e)))
                     ;; Exception in metadata expr stops edits
                     e-meta (try
                              (-> (with-meta {:a (eff :em-a 1) :b 2}
                                             (do (log! :em-throw) (throw (ex-info "meta-boom" {}))))
                                  (dissoc :b)
                                  (assoc :c (eff :em-never 3)))
                              (catch :default e (obs-err e)))
                     ;; Exception in assoc value before update
                     e-assoc (try
                               (-> {:a 101 :b 102}
                                   (assoc :c (do (log! :ea-throw) (throw (ex-info "assoc-boom" {}))))
                                   (update :a (fn [x] (log! :ea-never) (inc x))))
                               (catch :default e (obs-err e)))
                     ;; Non-callable (nil) updater with throwing extra arg: arg error MUST throw before nil.call TypeError!
                     e-nil-fn-arg-throw
                     (try
                       (-> {:a 201 :b 202}
                           (dissoc :b)
                           (update :a (eff :en-fn nil)
                                      (do (log! :en-arg-throw) (throw (ex-info "arg-before-call" {}))))
                           (assoc :c (eff :en-never 3)))
                       (catch :default e (obs-err e)))
                     ;; Non-callable (nil) updater with succeeding args: args run, then TypeError, later steps don't run
                     e-nil-fn-call
                     (try
                       (-> {:a 301 :b 302}
                           (dissoc :b)
                           (update :a (eff :ec-fn nil) (eff :ec-arg 1))
                           (assoc :c (eff :ec-never 3)))
                       (catch :default e (obs-err e)))
                     ;; Exception inside updater body runs after earlier steps, stops later steps
                     e-upd-body
                     (try
                       (-> {:a 401 :b 402}
                           (assoc :c (eff :eu-c 3))
                           (dissoc :b)
                           (update :a (fn [old] (log! [:eu-old old]) (throw (ex-info "upd-boom" {}))))
                           (assoc :d (eff :eu-never 4)))
                       (catch :default e (obs-err e)))
                     ;; Exception in step AFTER updater: updater side effect MUST already be logged!
                     e-after-upd
                     (try
                       (-> {:a 501 :b 502}
                           (update :a (fn [old] (log! [:eau-upd old]) (+ old 5)))
                           (assoc :c (do (log! :eau-throw) (throw (ex-info "after-upd" {})))))
                       (catch :default e (obs-err e)))
                     ;; 4+ extra args: nil callee + throwing 4th arg throws arg error first
                     e-apply-arg-throw
                     (try
                       (-> {:a 601 :b 602}
                           (dissoc :b)
                           (update :a (eff :ea4-fn nil) (eff :ea4-1 1) (eff :ea4-2 2) (eff :ea4-3 3)
                                      (do (log! :ea4-throw) (throw (ex-info "arg4-boom" {})))))
                       (catch :default e (obs-err e)))]
                 {:r-eff-order r-eff-order
                  :e-base e-base :e-meta e-meta :e-assoc e-assoc
                  :e-nil-fn-arg-throw e-nil-fn-arg-throw :e-nil-fn-call e-nil-fn-call
                  :e-upd-body e-upd-body :e-after-upd e-after-upd
                  :e-apply-arg-throw e-apply-arg-throw})"#,
        ),
        DiffCase::new(
            "mixed-custom-map-unchanged",
            r#"(let [cm (CustomMap. {:a 1 :b 2} :cm)
                     r-cm (-> cm (assoc :c 3) (dissoc :b) (update :a + 10))]
                 {:r-cm r-cm})"#,
        ),
    ];

    assert_differential_suite("mixed_map_edit_fusion", extra_preamble, &cases);

    // Verify that fusion actually ran on this exact suite at Advanced (i.e.
    // nothing in the preamble disabled core_protocols_intact).
    let mut full_src = String::from(COMMON_PREAMBLE);
    full_src.push('\n');
    full_src.push_str(extra_preamble);
    full_src.push('\n');
    for case in &cases {
        writeln!(full_src, "(run-case \"{}\" (fn [] {}))", case.id, case.body).unwrap();
    }
    let mut host = MacroHost::new();
    let forms = parse(&full_src).unwrap();
    let program = analyze_with_macros(&full_src, &forms, &mut host).unwrap();
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let adv_js = prepare_application(&program, opts).emit_js();
    // Only the 3 intentionally unfused `update` calls remain: `r-let-eff-gap`
    // (effectful non-adjacent base), `upd-absent-then-rem` (8-entry promotion),
    // and `r-cm` (CustomMap). All 27+ eligible `update` calls fused!
    let remaining_updates = unfused_updates(&adv_js);
    assert_eq!(
        remaining_updates, 3,
        "expected exactly 3 unfused update calls in mixed_map_edit_fusion_differential, got {remaining_updates}"
    );
}

#[test]
fn mixed_map_edit_custom_lookup_and_redef_differential() {
    // 0. Custom ILookup via specify! (isolated so it does not disable core_protocols elsewhere)
    let specify_cases = vec![DiffCase::new(
        "specify-amap-ilookup",
        r#"(let [sp (specify! (clone {:a 5 :b 6})
                      ILookup
                      (-lookup ([_ k] (log! [:sp-get k]) 100))
                      (-lookup ([_ k _] (log! [:sp-get3 k]) 100)))]
             (-> sp (dissoc :b) (update :a + 1)))"#,
    )];
    assert_differential_suite("mixed_specify_ilookup", "", &specify_cases);
    // 1. Custom ILookup on PersistentArrayMap
    let lookup_cases = vec![DiffCase::new(
        "extend-amap-ilookup",
        r#"(extend-type PersistentArrayMap
             ILookup
             (-lookup ([this k] (log! [:ext-lookup2 k]) 777))
             (-lookup ([this k nf] (log! [:ext-lookup3 k]) 777)))
           (-> {:a 1 :b 2} (dissoc :b) (update :a + 1))"#,
    )];
    assert_differential_suite("mixed_extend_amap_ilookup", "", &lookup_cases);

    // 2. Custom ILookup on nil
    let nil_lookup_cases = vec![DiffCase::new(
        "extend-nil-ilookup",
        r#"(extend-protocol ILookup
             nil
             (-lookup ([_ k] (log! [:nil-lookup2 k]) 50))
             (-lookup ([_ k _] (log! [:nil-lookup3 k]) 50)))
           (-> nil (update :a + 5) (assoc :b 2))"#,
    )];
    assert_differential_suite("mixed_extend_nil_ilookup", "", &nil_lookup_cases);

    // 3. Redefined update, get, apply, with-meta, and array-map
    let redef_cases = vec![
        DiffCase::new(
            "with-redefs-update",
            r#"(with-redefs [update (fn [m k f & args]
                                      (log! [:redef-upd k])
                                      (assoc m k (+ 1000 (apply f (get m k) args))))]
                 (-> {:a 1 :b 2} (dissoc :b) (update :a + 5) (assoc :c 3)))"#,
        ),
        DiffCase::new(
            "with-redefs-get",
            r#"(with-redefs [get (fn [m k] (log! [:redef-get k]) 99)]
                 (-> {:a 1 :b 2} (dissoc :b) (update :a inc)))"#,
        ),
        DiffCase::new(
            "with-redefs-apply-3-vs-4-extra-args",
            r#"(with-redefs [apply (fn [& _] (log! :redef-apply) :wrong)]
                 {:small (-> {:a 1 :b 2} (dissoc :b) (update :a + 2 3 4))
                  :large (-> {:a 1 :b 2} (dissoc :b) (update :a + 2 3 4 5))})"#,
        ),
        DiffCase::new(
            "with-redefs-with-meta-and-array-map",
            r#"{:wm (with-redefs [with-meta (fn [m md] (log! [:redef-wm md]) (assoc m :wm true))]
                      (-> (with-meta {:a 1 :b 2} {:m 1}) (dissoc :b) (update :a inc) (assoc :c 3)))
                :am (with-redefs [array-map (fn [& _] (log! :redef-am) {:custom 1})]
                      (-> (array-map :a 1 :b 2) (dissoc :b) (update :a inc)))}"#,
        ),
    ];
    assert_differential_suite("mixed_redefs", "", &redef_cases);

    // 3b. Implicit reify capture in the same let block must preserve captured intermediates.
    let reify_capture_cases = vec![DiffCase::new(
        "mixed-reify-implicit-capture",
        r#"(let [m0 {:a 1 :b 2}
                 m1 (dissoc m0 :b)
                 m2 (update m1 :a inc)
                 r (reify IDeref (-deref [_] 0))]
             [@r m2])"#,
    )];
    assert_differential_suite("mixed_reify_implicit_capture", "", &reify_capture_cases);

    // 4. Pooled map literal mutation and shared empty {} mutation (isolated programs)
    let pooled_src = r#"
        (aset (.find (js/Object.values {:pa 1 :pb 2}) js/Array.isArray) 1 99)
        (let [r (-> {:pa 1 :pb 2} (dissoc :pb) (update :pa inc))]
          (js/console.log "__PCE_DIFF__ " (js/JSON.stringify #js ["pooled" (:pa r) (:pb r)])))"#;
    let obs_pooled = compile_and_run_level(pooled_src, OptimizationLevel::Advanced);
    assert_eq!(obs_pooled["pooled"], r#"["pooled",100,null]"#);

    let empty_src = r#"
        (.push (.find (js/Object.values {}) js/Array.isArray) :keep 9)
        (let [r (-> {} (assoc :a 1) (update :keep (fnil inc 0)))]
          (js/console.log "__PCE_DIFF__ " (js/JSON.stringify #js ["empty" (:keep r) (:a r)])))"#;
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        let obs_empty = compile_and_run_level(empty_src, level);
        assert_eq!(obs_empty["empty"], r#"["empty",10,1]"#, "{level}");
    }
}

#[test]
fn mixed_map_edit_callback_call_dispatch_differential() {
    // BLOCKER 1: Preserve explicit callback `.call` dispatch on keywords,
    // locals, defns, core fns, and getter ordering with impure extra args.
    let extra_preamble = r#"
(defn cb-top-defn [x] (+ x 1))
"#;
    let callback_cases = vec![
        DiffCase::new(
            "callback-own-call-keyword",
            r#"(let [m {:x 1}]
                 (js/Object.defineProperty
                   :x "call"
                   #js {:configurable true
                        :value (fn [_ _] :override)})
                 (try
                   (-> {:a m :drop 0}
                       (dissoc :drop)
                       (update :a :x))
                   (finally
                     (js-delete :x "call"))))"#,
        ),
        DiffCase::new(
            "callback-own-call-local-keyword",
            r#"(let [m {:x 1}
                     k :x]
                 (js/Object.defineProperty
                   :x "call"
                   #js {:configurable true
                        :value (fn [_ _] :local-override)})
                 (try
                   (-> {:a m :drop-loc 0}
                       (dissoc :drop-loc)
                       (update :a k))
                   (finally
                     (js-delete :x "call"))))"#,
        ),
        DiffCase::new(
            "callback-own-call-getter-order",
            r#"(let [m {:x 1}]
                 (js/Object.defineProperty
                   :x "call"
                   #js {:configurable true
                        :get (fn []
                               (log! :call-getter)
                               (fn [_ old arg] [:override old arg]))})
                 (try
                   (-> {:a m :drop 0}
                       (dissoc :drop)
                       (update :a :x (eff :extra-arg 2)))
                   (finally
                     (js-delete :x "call"))))"#,
        ),
        DiffCase::new(
            "callback-own-call-local-fn",
            r#"(let [f (fn [x] (+ x 1))]
                 (js/Object.defineProperty
                   f "call"
                   #js {:configurable true
                        :value (fn [_ old] [:fn-override old])})
                 (-> {:a 10 :drop 0}
                     (dissoc :drop)
                     (update :a f)))"#,
        ),
        DiffCase::new(
            "callback-own-call-top-defn",
            r#"(js/Object.defineProperty
                 cb-top-defn "call"
                 #js {:configurable true
                      :value (fn [_ old] [:defn-override old])})
               (try
                 (-> {:a 11 :drop-defn 0}
                     (dissoc :drop-defn)
                     (update :a cb-top-defn))
                 (finally
                   (js-delete cb-top-defn "call")))"#,
        ),
        DiffCase::new(
            "callback-own-call-core-fn",
            r#"(js/Object.defineProperty
                 inc "call"
                 #js {:configurable true
                      :value (fn [_ old] [:core-override old])})
               (try
                 (-> {:a 12 :drop-core 0}
                     (dissoc :drop-core)
                     (update :a inc))
                 (finally
                   (js-delete inc "call")))"#,
        ),
    ];
    assert_differential_suite(
        "mixed_callback_call_dispatch",
        extra_preamble,
        &callback_cases,
    );

    let src = r#"(let [m {:x 1}]
                   (js/Object.defineProperty :x "call" #js {:configurable true :value (fn [_ _] :override)})
                   (-> {:a m :drop 0} (dissoc :drop) (update :a :x)))"#;
    let mut host = MacroHost::new();
    let forms = parse(src).unwrap();
    let program = analyze_with_macros(src, &forms, &mut host).unwrap();
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let adv_js = prepare_application(&program, opts).emit_js();
    let remaining_updates = unfused_updates(&adv_js);
    assert_eq!(
        remaining_updates, 0,
        "callback-kw: expected mixed_edit_fusion to fuse rt$update, got {remaining_updates} remaining"
    );
}

#[test]
fn mixed_map_edit_variadic_rest_storage_differential() {
    // BLOCKER 2: Preserve fresh indexed rest storage for 4+ extra args
    // (mutating `(.-arr xs)` must be observable via `(first xs)` and isolated
    // across repeated invocations).
    let rest_cases = vec![DiffCase::new(
        "variadic-rest-fresh-arr-mutation",
        r#"(let [updater (fn [_ a b c & xs]
                           (let [before (first xs)]
                             (aset (.-arr xs) 0 99)
                             [before (first xs) a b c]))
                 run-once (fn []
                            (-> {:a 0 :drop 0}
                                (dissoc :drop)
                                (update :a updater 1 2 3 4)))]
             [(run-once) (run-once)])"#,
    )];
    assert_differential_suite("mixed_variadic_rest_storage", "", &rest_cases);

    let redef_array_seq_cases = vec![DiffCase::new(
        "variadic-rest-redef-array-seq",
        r#"(with-redefs [array-seq (fn [& _] (log! :redef-array-seq) :wrong)]
             (-> {:a 0 :drop-redef 0}
                 (dissoc :drop-redef)
                 (update :a (fn [old a b c & xs] [old a b c (vec xs)]) 1 2 3 4)))"#,
    )];
    assert_differential_suite(
        "mixed_variadic_rest_redef_array_seq",
        "",
        &redef_array_seq_cases,
    );

    let src = r#"(let [f (fn [_ a b c & xs] (aset (.-arr xs) 0 99) (first xs))]
                   (-> {:a 0 :drop 0} (dissoc :drop) (update :a f 1 2 3 4)))"#;
    let mut host = MacroHost::new();
    let forms = parse(src).unwrap();
    let program = analyze_with_macros(src, &forms, &mut host).unwrap();
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let adv_js = prepare_application(&program, opts).emit_js();
    let remaining_updates = unfused_updates(&adv_js);
    assert_eq!(
        remaining_updates, 0,
        "rest-storage: expected mixed_edit_fusion to fuse rt$update, got {remaining_updates} remaining"
    );
}

#[test]
fn cond_thread_edits_differential() {
    let cases = vec![
        DiffCase::new(
            "cond-skipped-identity-and-order",
            r#"(let [m-amap (with-meta {:a 1 :b 2} {:tag :amap})
                     m-hamt (into {} (map (fn [i] [(keyword (str "k" i)) i]) (range 12)))
                     m-custom (CustomMap. {:a 1} :cm)
                     m-rec (->EditRec 10 20)
                     ;; All branches skipped: exact identity retained across all types
                     ;; including non-associative 42 (must NOT throw!)
                     r-amap (cond-> m-amap
                              (eff :s1 false) (assoc :c (eff :never-1 3))
                              (eff :s2 nil)   (dissoc (eff :never-2 :a))
                              (eff :s3 false) (update :b (eff :never-3 inc)))
                     r-hamt (cond-> m-hamt
                              (eff :h1 false) (assoc :k0 (eff :never-h1 99))
                              (eff :h2 false) (dissoc :k1))
                     r-nil  (cond-> nil
                              (eff :n1 false) (assoc :a (eff :never-n1 1))
                              (eff :n2 false) (dissoc :a))
                     r-cm   (cond-> m-custom
                              (eff :c1 false) (assoc :x (eff :never-c1 1))
                              (eff :c2 false) (dissoc :a))
                     r-rec  (cond-> m-rec
                              (eff :r1 false) (assoc :a (eff :never-r1 99))
                              (eff :r2 false) (update :b (eff :never-r2 inc)))
                     r-num  (cond-> 42
                              (eff :z1 false) (assoc :a (eff :never-z1 1))
                              (eff :z2 false) (dissoc :a))
                     ;; Nil base with taken dissoc then skipped assoc retains nil
                     r-nil-dissoc (cond-> nil
                                    (eff :nd1 true) (dissoc (eff :nd-k :a))
                                    (eff :nd2 false) (assoc :b (eff :never-nd 2)))]
                 {:amap-id (identical? r-amap m-amap)
                  :hamt-id (identical? r-hamt m-hamt)
                  :nil-id (identical? r-nil nil)
                  :cm-id (identical? r-cm m-custom)
                  :rec-id (identical? r-rec m-rec)
                  :num-id (identical? r-num 42)
                  :nil-dissoc-id (identical? r-nil-dissoc nil)
                  :r-amap r-amap
                  :r-cm r-cm
                  :r-rec r-rec})"#,
        ),
        DiffCase::new(
            "cond-mixed-branches-arities-and-nested",
            r#"(let [base (with-meta {:a 1 :b 2 :c 3} {:m 7})
                     ;; Mixed assoc, dissoc, update (3..6 args), true/false folded,
                     ;; multi-op branch (test runs ONCE), and unsupported mid branch
                     r-mixed
                     (cond-> base
                       true (assoc :d (eff :v-d 4))
                       false (assoc :never-false (eff :never-f 99))
                       (eff :t-u1 true) (update :a (eff :fn-u1 +) (eff :a-u1 10))
                       (eff :t-u2 true) (update :b (eff :fn-u2 +) (eff :a-u2a 1) (eff :a-u2b 2))
                       (eff :t-u3 true) (update :c (eff :fn-u3 +) (eff :a-u3a 1) (eff :a-u3b 2) (eff :a-u3c 3))
                       (eff :t-skip false) (update :a (eff :never-fn inc))
                       (eff :t-multi true) (-> (assoc :e (eff :v-e 5)) (dissoc :b))
                       (eff :t-unsup true) ((fn [m] (log! [:unsup (:d m)]) (assoc m :u 8)))
                       (eff :t-after1 true) (assoc :f (eff :v-f 6))
                       (eff :t-after2 true) (dissoc :c))
                     ;; Swapped (if test prev (assoc prev ...)) in hand-written let
                     r-swapped
                     (let [m0 {:x 1}
                           m1 (if (eff :sw1 false) m0 (assoc m0 :y (eff :sw-y 2)))
                           m2 (if (eff :sw2 true) m1 (assoc m1 :z (eff :never-sw-z 3)))
                           m3 (if (eff :sw3 false) m2 (dissoc m2 :x))]
                       [m0 m3])
                     ;; Nested cond-> inside a test and inside a value operand
                     r-nested
                     (cond-> {:p 1}
                       (:ok (cond-> {:ok false}
                              (eff :nt1 true) (assoc :ok true)
                              (eff :nt2 true) (assoc :k 2)))
                       (assoc :inner (cond-> {:v 10}
                                       (eff :nv1 true) (update :v inc)
                                       (eff :nv2 false) (assoc :z (eff :never-nv2 0))
                                       (eff :nv3 true) (assoc :w 20)))
                       (eff :nt3 true) (assoc :q 2))
                     ;; Nil base with taken dissoc followed by taken assoc & update
                     r-nil-to-map
                     (cond-> nil
                       (eff :nm1 true) (dissoc :missing)
                       (eff :nm2 true) (assoc :a 10)
                       (eff :nm3 true) (update :a + 5)
                       (eff :nm4 true) (assoc :b 20))]
                 {:base base
                  :r-mixed r-mixed
                  :r-swapped r-swapped
                  :r-nested r-nested
                  :r-nil-to-map r-nil-to-map})"#,
        ),
        DiffCase::new(
            "cond-repeated-keys-and-positional-duplicates",
            r#"(let [base {:a 1 :b 2}
                     r-rep
                     (cond-> base
                       (eff :rk1 true) (assoc :a (eff :rkv1 10))
                       (eff :rk2 false) (assoc :a (eff :never-rk2 20))
                       (eff :rk3 true) (update :a (eff :rkf3 +) 5)
                       (eff :rk4 true) (dissoc :a)
                       (eff :rk5 true) (update :a (fn [v] (log! [:after-dissoc v]) (if (nil? v) 77 v)))
                       (eff :rk6 true) (assoc :a 88)
                       (eff :rk7 true) (assoc :b 99))
                     ;; Missing-key dissoc on array map must not retain identity
                     r-miss-dissoc
                     (cond-> base
                       (eff :md1 true) (dissoc :not-there)
                       (eff :md2 false) (assoc :c 3))
                     ;; Public-constructor positional array map with duplicate keys + conditional dissoc
                     dup (PersistentArrayMap. nil 4 #js [:a 1 :b 2 :a 3 :c 4] nil)
                     r-dup
                     (cond-> dup
                       (eff :dp1 true) (assoc :d 5)
                       (eff :dp2 true) (dissoc :a)
                       (eff :dp3 true) (assoc :e 6))
                     ;; An exposed backing array with duplicate keys must keep ordinary dissoc.
                     dup-plain (array-map :a 1 :b 2)
                     _ (.push (.find (js/Object.values dup-plain) js/Array.isArray) :a 3)
                     r-dup-plain
                     (cond-> dup-plain
                       (eff :dpp1 true) (assoc :d 5)
                       (eff :dpp2 true) (dissoc :a)
                       (eff :dpp3 true) (assoc :e 6))]
                 {:base base
                  :r-rep r-rep
                  :miss-dissoc-same (identical? r-miss-dissoc base)
                  :r-miss-dissoc r-miss-dissoc
                  :r-dup r-dup
                  :r-dup-plain r-dup-plain})"#,
        ),
        DiffCase::new(
            "cond-promotion-thresholds-and-staying-hamt",
            r#"(let [m6 (with-meta {:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6} {:p :six})
                     m7 (with-meta {:k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7} {:p :seven})
                     ;; 6 -> 8 (stays array-map) vs 6 -> 9 (promotes to hash-map)
                     stay8 (cond-> m6
                             true (assoc :k7 7)
                             true (assoc :k8 8)
                             false (assoc :k9 9))
                     prom9 (cond-> m6
                             true (assoc :k7 7)
                             true (assoc :k8 8)
                             true (assoc :k9 9)
                             true (assoc :k10 10))
                     ;; 7 -> 8 -> 9 (promotes!) -> dissoc :k1 back to 8 (MUST stay hash-map!)
                     prom-then-dissoc
                     (cond-> m7
                       true (assoc :k8 8)
                       true (assoc :k9 9)
                       true (dissoc :k1))
                     ;; 7 -> 8 -> dissoc :k1 (7) -> assoc :k9 (8, NEVER crossed 8 -> stays array-map!)
                     stay-via-dissoc
                     (cond-> m7
                       true (assoc :k8 8)
                       true (dissoc :k1)
                       true (assoc :k9 9))
                     ;; Promotion with TraceKey present in base map
                     tk1 (TraceKey. 1 :tk1 42 false false)
                     tk2 (TraceKey. 2 :tk2 42 false false)
                     m-tk {tk1 :v1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7}
                     r-tk (cond-> m-tk
                            (eff :tk-t1 true) (assoc :k8 8)
                            (eff :tk-t2 true) (assoc tk2 :v2)
                            (eff :tk-t3 true) (assoc :k10 10))]
                 {:m6 m6
                  :m7 m7
                  :stay8 stay8
                  :prom9 prom9
                  :prom-then-dissoc prom-then-dissoc
                  :stay-via-dissoc stay-via-dissoc
                  :r-tk r-tk})"#,
        ),
        DiffCase::new(
            "cond-throws-and-ineligible-receivers",
            r#"(let [;; Throwing test stops before later tests/operands
                     t-test
                     (try
                       [:ok (cond-> {:a 1}
                              (eff :tt1 true) (assoc :b (eff :ttv1 2))
                              (do (log! :tt2-throw) (throw (ex-info "test-boom" {:step 2})))
                              (assoc :c (eff :never-tt3 3)))]
                       (catch :default e [:err (obs-err e)]))
                     ;; Throwing value operand only when selected
                     t-val
                     (try
                       [:ok (cond-> {:a 1}
                              (eff :tv1 true) (assoc :b 2)
                              (eff :tv2 true) (assoc :c (do (log! :tv2-throw) (throw (ex-info "val-boom" {}))))
                              (eff :never-tv3 true) (assoc :d 4))]
                       (catch :default e [:err (obs-err e)]))
                     ;; Throwing updater in update
                     t-upd
                     (try
                       [:ok (cond-> {:a 1}
                              (eff :tu1 true) (assoc :a 10)
                              (eff :tu2 true) (update :a (fn [v] (log! [:tu-old v]) (throw (ex-info "upd-boom" {:v v}))))
                              (eff :never-tu3 true) (assoc :b 2))]
                       (catch :default e [:err (obs-err e)]))
                     ;; Ineligible receiver 42: skipped step 1 succeeds, taken step 2 throws before step 3!
                     t-num
                     (try
                       [:ok (cond-> 42
                              (eff :tn1 false) (assoc :a (eff :never-tn1 1))
                              (eff :tn2 true) (assoc :b (eff :tnv2 2))
                              (eff :never-tn3 true) (assoc :c 3))]
                       (catch :default e [:err (obs-err e)]))
                     ;; CustomMap, Record, TreeMap, Vector, public PersistentArrayMap (slots)
                     r-cm (cond-> (CustomMap. {:a 1} :cm2)
                            (eff :cm-t1 true) (assoc :b (eff :cm-v1 2))
                            (eff :cm-t2 true) (update :a + 10)
                            (eff :cm-t3 true) (dissoc :b))
                     r-rec (cond-> (->EditRec 1 2)
                             true (assoc :a 10)
                             true (assoc :c 30)
                             true (dissoc :c))
                     r-tree (cond-> (sorted-map :b 2 :a 1)
                              true (assoc :c 3)
                              true (dissoc :a)
                              true (update :b + 10))
                     r-vec (cond-> [10 20 30]
                             true (assoc 0 11)
                             true (assoc 3 40)
                             false (assoc 99 0))
                     r-slots (cond-> (PersistentArrayMap. {:s 1} 2 #js [:a 1 :b 2] nil)
                               true (assoc :c 3)
                               true (dissoc :a)
                               true (update :b inc))]
                 {:t-test t-test
                  :t-val t-val
                  :t-upd t-upd
                  :t-num t-num
                  :r-cm r-cm
                  :r-rec r-rec
                  :r-tree r-tree
                  :r-vec r-vec
                  :r-slots r-slots})"#,
        ),
        DiffCase::new(
            "cond-adversarial-custom-global-and-backing-getters",
            r#"(let [;; Attack: CustomMap.-assoc returns a SHARED global ArrayMapCell!
                     ;; Subsequent taken cond-> edits MUST NOT mutate shared-global!
                     shared-global {:g 1 :h 2}
                     trick (reify
                             IAssociative
                             (-assoc [_ k v]
                               (log! [:trick-assoc k v])
                               shared-global)
                             (-contains-key? [_ k] false)
                             ILookup
                             (-lookup [_ k] nil)
                             (-lookup [_ k nf] nf))
                     r-trick (cond-> trick
                               (eff :tr1 true) (assoc :a 1)
                               (eff :tr2 true) (assoc :b 2)
                               (eff :tr3 true) (dissoc :g))
                     ;; Attack: getter installed on escaped ArrayMapCell's backing array!
                     m-get (array-map :a 1 :b 2)
                     arr-get (.find (js/Object.values m-get) js/Array.isArray)
                     _ (js/Object.defineProperty arr-get "0"
                         #js {:configurable true :enumerable true
                              :get (fn [] (log! :getter-0) :a)})
                     r-get-skip (cond-> m-get
                                  false (assoc :c 3)
                                  false (assoc :d 4))
                     r-get-take (cond-> m-get
                                  true (assoc :c 3)
                                  true (assoc :d 4)
                                  true (dissoc :b))
                     ;; Attack: CustomMap.-lookup must run BEFORE updater `.call` getter!
                     cb-fn (fn [old extra] (+ old extra))
                     _ (js/Object.defineProperty cb-fn "call"
                         #js {:configurable true
                              :get (fn []
                                     (log! :cond-call-getter)
                                     (fn [_ old extra] [:call-override old extra]))})
                     r-call-order (cond-> (CustomMap. {:a 5} :cm-call)
                                    (eff :co1 true) (update :a cb-fn (eff :co-arg 3))
                                    (eff :co2 true) (assoc :b 9))]
                 {:shared-global shared-global
                  :r-trick r-trick
                  :r-get-skip-id (identical? r-get-skip m-get)
                  :r-get-take r-get-take
                  :r-call-order r-call-order})"#,
        ),
        DiffCase::new(
            "cond-assoc-in-sibling-repeated-promotion-and-forks",
            r#"(let [;; Conditional sibling assoc-in on private literal: all skipped retains identity
                     m-lit {:root {:row {:x 0 :y 0 :z 0 :w 7}}}
                     r-skip (cond-> m-lit
                              false (assoc-in [:root :row :x] 1)
                              false (assoc-in [:root :row :y] 2)
                              false (assoc-in [:root :row :z] 3))
                     ;; All taken + repeated leaf key on unpooled array-map with effects
                     r-take (cond-> (array-map :root (array-map :row (array-map :x 0 :w 7)))
                              (eff :ai1 true) (assoc-in [:root :row :x] (eff :aiv1 10))
                              (eff :ai2 false) (assoc-in [:root :row :y] (eff :never-aiv2 20))
                              (eff :ai3 true) (assoc-in [:root :row :x] (eff :aiv3 30))
                              (eff :ai4 true) (assoc-in [:root :row :z] (eff :aiv4 40)))
                     ;; Conditional promotion inside shared leaf parent (7 -> 8 -> 9)
                     r-prom-stay
                     (cond-> (array-map :a (array-map :b (array-map :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7)))
                       true (assoc-in [:a :b :k8] 8)
                       false (assoc-in [:a :b :k9] 9))
                     r-prom-go
                     (cond-> (array-map :a (array-map :b (array-map :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7)))
                       true (assoc-in [:a :b :k8] 8)
                       true (assoc-in [:a :b :k9] 9)
                       true (assoc-in [:a :b :k1] 99))
                     ;; Conditional nested fork on nil: must preserve exact key insertion order!
                     r-nil-fork
                     (cond-> nil
                       (eff :nf1 false) (assoc-in [:a :x] 1)
                       (eff :nf2 true)  (assoc-in [:b] 2)
                       (eff :nf3 true)  (assoc-in [:a :y] 3))
                     ;; Conditional nested fork where ancestor keys already exist: safe to share!
                     r-existing-fork
                     (cond-> (array-map :a (array-map :x 0 :y 0) :b (array-map :p 0 :q 0) :d 1)
                       (eff :ef1 true)  (assoc-in [:a :x] 10)
                       (eff :ef2 false) (assoc-in [:d] (eff :never-ef2 2))
                       (eff :ef3 true)  (assoc-in [:b :p] 20)
                       (eff :ef4 true)  (assoc-in [:a :y] 30)
                       (eff :ef5 true)  (assoc-in [:b :q] 40))
                     ;; Conditional direct-leaf same-value write must allocate fresh root
                     r-direct-same
                     (let [m0 (array-map :a (array-map :x 0 :y 0) :d 1)]
                       (let [r (cond-> m0
                                 true (assoc-in [:d] 1)
                                 false (assoc-in [:a :x] 2)
                                 false (assoc-in [:a :y] 3))]
                         [(identical? r m0) r]))
                     ;; Throwing conditional assoc-in test and value
                     t-ai-throw
                     (try
                       [:ok (cond-> (array-map :a (array-map :b (array-map :w 0)))
                              (eff :ait1 true) (assoc-in [:a :b :x] (eff :aitv1 1))
                              (eff :ait2 true) (assoc-in [:a :b :y] (do (log! :ait-boom) (throw (ex-info "ai-boom" {}))))
                              (eff :never-ait3 true) (assoc-in [:a :b :z] 3))]
                       (catch :default e [:err (obs-err e)]))]
                 {:r-skip-id (identical? r-skip m-lit)
                  :r-take r-take
                  :r-prom-stay r-prom-stay
                  :r-prom-go r-prom-go
                  :r-nil-fork r-nil-fork
                  :r-existing-fork r-existing-fork
                  :r-direct-same r-direct-same
                  :t-ai-throw t-ai-throw})"#,
        ),
    ];

    assert_differential_suite("cond_thread_edits", "", &cases);
}

#[test]
fn cond_thread_protocol_override_and_redef_differential() {
    let source = format!(
        r#"{COMMON_PREAMBLE}
(extend-type PersistentArrayMap
  IAssociative
  (-assoc [m k v]
    (log! [:ext-amap-assoc k v])
    (PersistentArrayMap. (meta m) (+ (count m) 1) (.concat (.-arr m) #js [k v]) nil)))
(reset-log!)
(let [r (cond-> {{:a 1}}
          true (assoc :b 2)
          true (assoc :c 3))]
  (js/console.log "{RESULT_PREFIX}" (js/JSON.stringify #js ["ext" (obs-val r) (obs-val (read-log))])))"#
    );
    let mut results = Vec::new();
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        results.push((level, compile_and_run_level(&source, level)));
    }
    let baseline = &results[0].1;
    for (level, observed) in &results[1..] {
        assert_eq!(observed, baseline, "extend-type mismatch at {level}");
    }

    // Replaced core ops (`assoc`, `dissoc`, `update`, `identical?`)
    let redef_source = format!(
        r#"{COMMON_PREAMBLE}
(let [orig-assoc cljs.core/assoc
      orig-update cljs.core/update]
  (set! cljs.core/update (fn [m k f & args]
                           (log! [:redef-update k])
                           (apply orig-update m k f args)))
  (reset-log!)
  (let [r (cond-> {{:a 1}}
            true (assoc :b 2)
            true (update :a + 10)
            true (assoc :c 3))]
    (js/console.log "{RESULT_PREFIX}" (js/JSON.stringify #js ["redef" (obs-val r) (obs-val (read-log))]))))"#
    );
    let mut redef_results = Vec::new();
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        redef_results.push((level, compile_and_run_level(&redef_source, level)));
    }
    let redef_base = &redef_results[0].1;
    for (level, observed) in &redef_results[1..] {
        assert_eq!(observed, redef_base, "redef update mismatch at {level}");
    }

    // Replaced `identical?` must not break conditional `assoc-in` skipped identity
    let ident_source = format!(
        r#"{COMMON_PREAMBLE}
(set! cljs.core/identical? (fn [a b] (log! :redef-ident) false))
(reset-log!)
(let [m0 (array-map :root (array-map :row (array-map :x 0 :w 7)))
      r (cond-> m0
          false (assoc-in [:root :row :x] 1)
          false (assoc-in [:root :row :y] 2))]
  (js/console.log "{RESULT_PREFIX}" (js/JSON.stringify #js ["ident" (js/Object.is r m0) (obs-val r) (obs-val (read-log))])))"#
    );
    let mut ident_results = Vec::new();
    for level in [
        OptimizationLevel::None,
        OptimizationLevel::Prepare,
        OptimizationLevel::Advanced,
    ] {
        ident_results.push((level, compile_and_run_level(&ident_source, level)));
    }
    let ident_base = &ident_results[0].1;
    for (level, observed) in &ident_results[1..] {
        assert_eq!(observed, ident_base, "redef identical? mismatch at {level}");
    }
}

#[test]
fn cond_thread_unknown_receiver_reads_and_storage() {
    // Compare proxy traces within a build because runtime property names differ by level.
    let source = format!(
        r#"
(defn edit [m p q] (cond-> m p (assoc :b 2) q (assoc :c 3)))
(defn edit-later [m p q]
  (cond-> m p (assoc :skip 1) q (dissoc :missing) q (update :a inc) q (assoc :d 4)))
(defn run [f]
  (let [trace #js []
        m (js/Proxy. (array-map :a 1)
            #js {{:get (fn [t k _] (.push trace k) (js/Reflect.get t k t))}})
        r (f m true true)]
    [(get r :a) (get r :c) (js/JSON.stringify trace)]))
(let [m (array-map :a 0)
      k (.find (js/Object.keys m) (fn [k] (js/Array.isArray (aget m k))))
      arr (aget m k)
      _ (js/Object.defineProperty m k
          #js {{:get (fn [] (aset arr 1 (inc (aget arr 1))) arr)}})
      r (edit m true true)
      input (array-map :a 1)
      backing (.find (js/Object.values input) js/Array.isArray)
      shared (.slice backing)
      _ (aset backing "slice" (fn [] shared))
      result (edit input true true)
      later (edit-later input false true)]
  (js/console.log "{RESULT_PREFIX}" (js/JSON.stringify #js ["getter" (:a r) (aget arr 1)]))
  (js/console.log "{RESULT_PREFIX}" (js/JSON.stringify #js ["slice" (.-length shared) (:c result)]))
  (js/console.log "{RESULT_PREFIX}" (js/JSON.stringify #js ["later" (aget shared 1) (:a later) (:d later)]))
  (js/console.log "{RESULT_PREFIX}" (js/JSON.stringify #js ["proxy" (= (run edit) (run (fn [x _ _] (assoc (assoc x :b 2) :c 3))))])))"#
    );
    let baseline = compile_and_run_level(&source, OptimizationLevel::None);
    assert_eq!(baseline["proxy"], r#"["proxy",true]"#);
    assert_eq!(baseline["slice"], r#"["slice",4,3]"#);
    assert_eq!(baseline["later"], r#"["later",1,2,4]"#);
    for level in [OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        assert_eq!(compile_and_run_level(&source, level), baseline, "{level}");
    }
}

#[test]
fn cond_thread_private_updates_and_promotion() {
    let source = format!(
        r#"
(defn run [take? fail?]
  (let [events #js []
        note (fn [x v] (.push events x) v)
        cb (fn [v a b c] (+ v a b c))
        _ (js/Object.defineProperty cb "call"
            #js {{:get (fn [] (note "call" (fn [_ v a b c] (+ v a b c))))}})
        result
        (try
          (let [m (cond-> (array-map :a 0 :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8)
                    (note "skip" false) (assoc :never (throw (js/Error. "skipped")))
                    (note "first" take?) (-> (assoc :a (note "a" 1)) (update :a inc))
                    (note "promote" take?) (assoc :i (note "i" 9))
                    (note "remove" true) (dissoc :h)
                    (note "update" true) (update :a (note "fn" cb)
                                           (note "x" 1) (note "y" 2) (note "z" 3))
                    (note "throw" fail?) (assoc :j (throw (js/Error. "boom")))
                    (note "last" true) (assoc :b (note "b" 20)))]
            #js [(instance? PersistentHashMap m) (count m) (pr-str m)])
          (catch :default ex (.-message ex)))]
    #js [result events]))
(js/console.log "{RESULT_PREFIX}" (js/JSON.stringify
  #js ["results" (run false false) (run true false) (run true true)]))"#
    );
    let mut host = MacroHost::new();
    let forms = parse(&source).unwrap();
    let program = analyze_with_macros(&source, &forms, &mut host).unwrap();
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let js = prepare_application(&program, opts).emit_js();
    for helper in ["rt$condAssocOwn(", "rt$condDissocOwn(", "rt$condUpdateOwn("] {
        assert!(js.contains(helper), "missing {helper}");
    }
    let oracle = compile_and_run_level(&source, OptimizationLevel::None);
    let observed = &oracle["results"];
    assert!(
        observed.contains("[false,7,")
            && observed.contains("[true,8,")
            && observed.contains("boom"),
        "{observed}"
    );
    for level in [OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        assert_eq!(compile_and_run_level(&source, level), oracle, "{level}");
    }
}

#[test]
fn hamt_batch_expansion_collision_equality_and_reentrancy_differential() {
    let extra_preamble = r#"
(deftype TraceVal [v tag throw-eq?]
  IEquiv
  (-equiv [_ other]
    (log! [:val-equiv tag (if (instance? TraceVal other) (.-tag other) other)])
    (when (or throw-eq? (and (instance? TraceVal other) (.-throw-eq? other)))
      (throw (ex-info "val-equiv-boom" {:tag tag})))
    (and (instance? TraceVal other) (= v (.-v other)))))
"#;
    let cases = vec![
        DiffCase::new(
            "hamt-batch-bitmap-to-array-expansion-and-transient-bitmap",
            r#"(let [base15 (loop [i 0 m (tagged-hamt 0)]
                              (if (< i 15)
                                (recur (inc i) (assoc m (TraceKey. i i i false false) i))
                                m))
                     k15 (TraceKey. 15 15 15 false false)
                     k16 (TraceKey. 16 16 16 false false)
                     k17 (TraceKey. 17 17 17 false false)
                     _ (reset-log!)
                     b-res (assoc base15 k15 15 k16 16 k17 17)
                     b-log (read-log)
                     _ (reset-log!)
                     s-res (-> base15 (assoc k15 15) (assoc k16 16) (assoc k17 17))
                     s-log (read-log)
                     ;; Transient-built 18-entry bitmap (capacity 19) expands on persistent batch
                     from-t (with-meta
                              (persistent!
                                (-> (transient base15)
                                    (assoc! k15 15)
                                    (assoc! k16 16)
                                    (assoc! k17 17)))
                              (meta base15))
                     ft-b (assoc from-t k17 -17 (TraceKey. 18 18 18 false false) 18 (TraceKey. 19 19 19 false false) 19)
                     ft-s (-> from-t
                              (assoc k17 -17)
                              (assoc (TraceKey. 18 18 18 false false) 18)
                              (assoc (TraceKey. 19 19 19 false false) 19))]
                 (assert (= b-log s-log))
                 (assert (= b-res s-res))
                 (assert (instance? ArrayNodeSeq (seq b-res)))
                 (assert (instance? ArrayNodeSeq (seq s-res)))
                 (assert (instance? NodeSeq (seq base15)))
                 (assert (= ft-b ft-s))
                 (assert (instance? ArrayNodeSeq (seq ft-b)))
                 (assert (= (count base15) 15))
                 (assert (= (count from-t) 18))
                 (reset-log!)
                 {:b-log b-log :b-res b-res :s-res s-res :ft-b ft-b :ft-s ft-s :base15 base15})"#,
        ),
        DiffCase::new(
            "hamt-batch-collision-value-equality-retention-and-throw",
            r#"(let [c1a (CollideKey. :c1 :orig 77)
                     c1b (CollideKey. :c1 :dup 77)
                     c2 (CollideKey. :c2 :orig 77)
                     v-meta-orig (with-meta [1 2] {:keep :orig})
                     v-meta-new (with-meta [1 2] {:keep :new})
                     tv-orig (TraceVal. 1 :orig false)
                     tv-same (TraceVal. 1 :same false)
                     tv-diff (TraceVal. 2 :diff false)
                     tv-boom (TraceVal. 1 :boom true)
                     base-m (assoc (tagged-hamt 12) c1a v-meta-orig c2 :v2)
                     r-m (assoc base-m c1b v-meta-new :k0 99 :extra 1)
                     r-m-seq (-> base-m (assoc c1b v-meta-new) (assoc :k0 99) (assoc :extra 1))
                     base-tv (assoc (tagged-hamt 12) c1a tv-orig c2 :v2)
                     _ (reset-log!)
                     r-tv-same (assoc base-tv :k0 555 c1b tv-same :k1 88)
                     log-same (read-log)
                     _ (reset-log!)
                     r-tv-diff (assoc base-tv :k0 555 c1b tv-diff :k1 77)
                     log-diff (read-log)
                     err (try
                           (assoc base-tv :k0 555 c1b tv-boom :k2 666)
                           (catch :default e (obs-err e)))]
                 (assert (identical? v-meta-orig (get r-m c1b)))
                 (assert (identical? v-meta-orig (get r-m-seq c1b)))
                 (assert (= (meta (get r-m c1b)) {:keep :orig}))
                 (assert (identical? tv-orig (get r-tv-same c1b)))
                 (assert (identical? tv-diff (get r-tv-diff c1b)))
                 (assert (= log-same [[:val-equiv :orig :same]]))
                 (assert (= log-diff [[:val-equiv :orig :diff]]))
                 (assert (= (aget err 1) "val-equiv-boom"))
                 (assert (= (get base-tv :k0) 0))
                 (reset-log!)
                 {:r-m r-m :r-m-seq r-m-seq :err err :base-tv base-tv :log-same log-same :log-diff log-diff})"#,
        ),
        DiffCase::new(
            "hamt-batch-collision-value-equiv-reentrancy-and-nil-keys",
            r#"(let [c1a (CollideKey. :rc1 :orig 888)
                     c1b (CollideKey. :rc1 :dup 888)
                     c2 (CollideKey. :rc2 :orig 888)
                     inner-box (atom nil)
                     base (with-meta (assoc (hamt-of 12) c1a :v1 c2 :v2) {:m :reent})
                     reent-val (reify
                                 IEquiv
                                 (-equiv [_ other]
                                   (log! [:reent-val-eq other])
                                   (when (nil? @inner-box)
                                     (reset! inner-box (assoc base :k0 404 :k1 505 :in 1)))
                                   (= other :v1)))
                     ;; Put reent-val in base so collision check calls (-equiv reent-val :v1)
                     base-rv (assoc (tagged-hamt 12) c1a reent-val c2 :v2)
                     outer (assoc base-rv :k0 101 c1b :v1 :k2 202 :out 2)
                     inner @inner-box
                     outer2 (assoc outer :k0 102 :out2 3)
                     inner2 (assoc inner :k0 405 :in2 4)
                     ;; Explicit undefined vs null nil keys + empty hash-map batch
                     undef-nil (assoc (tagged-hamt 10) js/undefined :u1 nil :n2 :k0 100 :trailing)
                     empty-hm (assoc (tagged-hamt 0) :a 1 :b 2 :c 3 :a 10 :d 4)]
                 (assert (identical? reent-val (get outer c1b)))
                 (assert (= (get base-rv :k0) 0))
                 (assert (= (get inner :k0) 404))
                 (assert (= (get outer :k0) 101))
                 (assert (undefined? (key (find undef-nil nil))))
                 (assert (= (get undef-nil nil) :n2))
                 (assert (= (get undef-nil :k0) 100))
                 (assert (contains? undef-nil :trailing))
                 (assert (nil? (:trailing undef-nil)))
                 (assert (= (count empty-hm) 4))
                 (assert (= (get empty-hm :a) 10))
                 {:outer-k0 (get outer :k0) :outer2-k0 (get outer2 :k0)
                  :inner inner :inner2 inner2 :undef-nil undef-nil :empty-hm empty-hm})"#,
        ),
        DiffCase::new(
            "hamt-batch-specify-iassociative-and-imeta",
            r#"(let [base (tagged-hamt 10)
                     sp-a (specify! base
                            IAssociative
                            (-assoc [_ k v] (log! [:sp-hm-assoc k v]) (hash-map :from-sp true :k k :v v)))
                     sp-m (specify! (tagged-hamt 10)
                            IMeta
                            (-meta [_] (log! :sp-hm-meta) {:sp-meta true}))
                     ra-var (assoc sp-a :x 1 :y 2 :z 3)
                     ra-nest (-> sp-a (assoc :x 1) (assoc :y 2) (assoc :z 3))
                     rm-var (assoc sp-m :x 1 :y 2 :z 3)
                     rm-nest (-> sp-m (assoc :x 1) (assoc :y 2) (assoc :z 3))]
                 (assert (= (read-log) [[:sp-hm-assoc :x 1] [:sp-hm-assoc :x 1] :sp-hm-meta :sp-hm-meta]))
                 (assert (= ra-var {:from-sp true :k :x :v 1 :y 2 :z 3}))
                 (assert (= (meta rm-var) {:sp-meta true}))
                 (assert (= ra-var ra-nest))
                 (assert (= rm-var rm-nest))
                 {:ra-var ra-var :ra-nest ra-nest :rm-var rm-var :rm-nest rm-nest})"#,
        ),
    ];

    assert_differential_suite("hamt_batch_edge_semantics", extra_preamble, &cases);
}

#[test]
fn hamt_batch_mid_batch_protocol_extension_differential() {
    let assoc_ext_case = vec![DiffCase::new(
        "hamt-mid-batch-extend-iassociative",
        r#"(let [base (tagged-hamt 10)
                 trigger (reify
                           IHash
                           (-hash [_]
                             (log! :trigger-hash)
                             (extend-type PersistentHashMap
                               IAssociative
                               (-assoc [m k v]
                                 (log! [:mid-ext-assoc k v (count m)])
                                 (array-map :mid-intercepted true :k k :v v)))
                             9999)
                           IEquiv
                           (-equiv [this other] (identical? this other)))
                 res (assoc base trigger :v1 :k2 :v2 :k3 :v3)]
             (assert (= (read-log) [:trigger-hash [:mid-ext-assoc :k2 :v2 11]]))
             (assert (= res {:mid-intercepted true :k :k2 :v :v2 :k3 :v3}))
             (assert (= (count base) 10))
             {:res res :base base})"#,
    )];
    assert_differential_suite("hamt_mid_batch_extend_iassociative", "", &assoc_ext_case);

    let meta_ext_case = vec![DiffCase::new(
        "hamt-mid-batch-extend-imeta",
        r#"(let [base (tagged-hamt 10)
                 trigger (reify
                           IHash
                           (-hash [_]
                             (log! :trigger-meta-hash)
                             (extend-type PersistentHashMap
                               IMeta
                               (-meta [m]
                                 (log! [:mid-ext-meta (count m)])
                                 {:cnt (count m)}))
                             8888)
                           IEquiv
                           (-equiv [this other] (identical? this other)))
                 res (assoc base trigger :v1 :k2 :v2 :k3 :v3)]
             (assert (= (read-log) [:trigger-meta-hash [:mid-ext-meta 10] [:mid-ext-meta 11] [:mid-ext-meta 11]]))
             (assert (= (count base) 10))
             {:res res :base base})"#,
    )];
    assert_differential_suite("hamt_mid_batch_extend_imeta", "", &meta_ext_case);

    let pair2_meta_case = vec![DiffCase::new(
        "hamt-mid-batch-pair2-imeta-pre-edit-receiver",
        r#"(let [base (with-meta (hamt-of 10) {:orig true})
                 trigger (reify
                           IHash
                           (-hash [_]
                             (log! :pair2-trigger-hash)
                             (extend-type PersistentHashMap
                               IMeta
                               (-meta [m]
                                 (log! [:pair2-meta (count m) (get m :p1) (get m :p3)])
                                 {:cnt (count m) :p1 (get m :p1)}))
                             7777)
                           IEquiv
                           (-equiv [this other] (identical? this other)))
                 res (assoc base :p1 :v1 trigger :v2 :p3 :v3)]
             (assert (= (read-log) [:pair2-trigger-hash [:pair2-meta 11 :v1 nil] [:pair2-meta 12 :v1 nil]]))
             (assert (= (count base) 10))
             (assert (= (count res) 13))
             {:res res :base base})"#,
    )];
    assert_differential_suite("hamt_mid_batch_pair2_imeta", "", &pair2_meta_case);

    let equiv_owned_meta_case = vec![DiffCase::new(
        "hamt-mid-batch-equiv-owned-node-imeta-last-pair",
        r#"(let [base (tagged-hamt 64)
                 k1 (reify
                      IHash (-hash [_] 424242)
                      IEquiv (-equiv [_ other] (= :same-key (.-tag other))))
                 _ (set! (.-tag k1) :same-key)
                 k2 (reify
                      IHash (-hash [_] 424242)
                      IEquiv
                      (-equiv [_ other]
                        (log! :k2-equiv)
                        (extend-type PersistentHashMap
                          IMeta
                          (-meta [m]
                            (log! [:equiv-meta (count m) (get m k1)])
                            {:prev-v (get m k1)}))
                        (= :same-key (.-tag other))))
                 _ (set! (.-tag k2) :same-key)
                 ;; k1 owns the occupied path before the last pair invalidates it.
                 res (assoc base :k0 :changed k1 :v1 k2 :v2)]
             (assert (= (read-log) [:k2-equiv [:equiv-meta 65 :v1]]))
             (assert (= (count base) 64))
             (assert (= (get base :k0) 0))
             (assert (= (get res :k0) :changed))
             (assert (= (get res k1) :v2))
             {:res-v (get res k1) :res-cnt (count res) :res-meta (meta res)})"#,
    )];
    assert_differential_suite(
        "hamt_mid_batch_equiv_owned_imeta",
        "",
        &equiv_owned_meta_case,
    );

    let obj_meta_case = vec![DiffCase::new(
        "hamt-mid-batch-extend-object-imeta-pair2",
        r#"(let [base (with-meta (hamt-of 10) js/undefined)
                 trigger (reify
                           IHash
                           (-hash [_]
                             (log! :obj-meta-trigger)
                             (extend-type js/Object
                               IMeta
                               (-meta [m]
                                 (when (instance? PersistentHashMap m)
                                   (log! [:obj-meta (count m)])
                                   {:obj-cnt (count m)})))
                             6666)
                           IEquiv
                           (-equiv [this other] (identical? this other)))
                 res (assoc base :p1 :v1 trigger :v2 :p3 :v3)]
             (assert (= (read-log) [:obj-meta-trigger [:obj-meta 11] [:obj-meta 12]]))
             (assert (= (count base) 10))
             (assert (= (count res) 13))
             {:res-cnt (count res) :res-meta (meta res)})"#,
    )];
    assert_differential_suite("hamt_mid_batch_extend_object_imeta", "", &obj_meta_case);

    let self_spec_meta_case = vec![DiffCase::new(
        "hamt-mid-batch-specify-self-imeta-pair1",
        r#"(let [base (tagged-hamt 10)
                 trigger (reify
                           IHash
                           (-hash [_]
                             (log! :self-spec-trigger)
                             (specify! base
                               IMeta
                               (-meta [m]
                                 (log! [:self-spec-meta (count m)])
                                 {:from :self-spec}))
                             5555)
                           IEquiv
                           (-equiv [this other] (identical? this other)))
                 res (assoc base trigger :v1 :p2 :v2 :p3 :v3)]
             (assert (= (read-log) [:self-spec-trigger [:self-spec-meta 10]]))
             (assert (= (count base) 10))
             (assert (= (count res) 13))
             (assert (= (meta res) {:from :self-spec}))
             {:res-cnt (count res) :res-meta (meta res)})"#,
    )];
    assert_differential_suite(
        "hamt_mid_batch_specify_self_imeta",
        "",
        &self_spec_meta_case,
    );
}

#[test]
fn hamt_batch_protocol_getters_proxy_and_reentrancy_differential() {
    let helper_preamble = r#"
(defn find-slot-key [m op]
  (let [seen (atom nil)
        px (js/Proxy. m #js {:get (fn [t prop r]
                                    (let [v (js/Reflect.get t prop r)]
                                      (when (and (nil? @seen) (fn? v))
                                        (reset! seen prop))
                                      v))})]
    (op px)
    @seen))
"#;

    let falsy_assoc_case = DiffCase::new(
        "hamt-falsy-instance-assoc-uses-class-slot",
        r#"(mapv (fn [method]
                   (let [m (tagged-hamt 10)
                         slot (find-slot-key m #(assoc % :probe 1))
                         _ (assert (fn? (aget m slot)))
                         _ (aset m slot method)
                         res (assoc m :k0 100 :b 2 :c 3)]
                     (assert (= (get m :k0) 0))
                     (assert (= (count m) 10))
                     (assert (= (count res) 12))
                     (assert (= [(get res :k0) (:b res) (:c res)] [100 2 3]))
                     (assert (identical? (meta m) (meta res)))
                     res))
                 [false nil js/undefined])"#,
    );
    let init_assoc_getter_case = DiffCase::new(
        "hamt-initial-instance-assoc-getter-not-consumed",
        r#"(let [m (tagged-hamt 10)
                 proto (.-prototype PersistentHashMap)
                 slot (find-slot-key m #(assoc % :probe 1))
                 saved (aget proto slot)
                 reads (atom 0)
                 _ (js/Object.defineProperty
                     m slot
                     #js {:configurable true
                          :get (fn []
                                 (let [n (swap! reads inc)]
                                   (log! [:assoc-getter n])
                                   (if (== n 1)
                                     (fn [_self k v]
                                       (log! [:custom-assoc k v])
                                       {:intercepted true})
                                     saved)))})
                 res (assoc m :b 2 :c 3 :d 4)]
             (assert (= res {:intercepted true :c 3 :d 4}))
             (assert (= @reads 1))
             (assert (= (read-log) [[:assoc-getter 1] [:custom-assoc :b 2]]))
             {:res res :reads @reads})"#,
    );
    assert_differential_suite(
        "hamt_initial_assoc_slot",
        helper_preamble,
        &[init_assoc_getter_case, falsy_assoc_case],
    );

    let mid_assoc_getter_case = vec![DiffCase::new(
        "hamt-mid-batch-proto-assoc-getter-not-consumed",
        r#"(let [m (tagged-hamt 10)
                 proto (.-prototype PersistentHashMap)
                 slot (find-slot-key m #(assoc % :probe 1))
                 saved (aget proto slot)
                 reads (atom 0)
                 trigger (reify
                           IHash
                           (-hash [_]
                             (log! :p1-hash)
                             (js/Object.defineProperty
                               proto slot
                               #js {:configurable true
                                    :get (fn []
                                           (let [n (swap! reads inc)]
                                             (log! [:mid-assoc-getter n])
                                             (if (== n 1)
                                               (fn [self k v]
                                                 (log! [:mid-custom-assoc (count self) k v])
                                                 (hash-map :mid-intercepted (count self)))
                                               saved)))})
                             4321)
                           IEquiv
                           (-equiv [this other] (identical? this other)))
                 res (assoc m trigger 1 :b 2 :c 3)]
             (assert (= res {:mid-intercepted 11 :c 3}))
             (assert (= @reads 2))
             (assert (= (read-log)
                        [:p1-hash
                         [:mid-assoc-getter 1]
                         [:mid-custom-assoc 11 :b 2]
                         [:mid-assoc-getter 2]]))
             (assert (= (count m) 10))
             {:res res :reads @reads})"#,
    )];
    assert_differential_suite(
        "hamt_mid_batch_assoc_getter",
        helper_preamble,
        &mid_assoc_getter_case,
    );

    let imeta_getter_case = vec![DiffCase::new(
        "hamt-initial-and-mid-batch-imeta-getters",
        r#"(let [;; Activate IMeta dispatch path in sliced :advanced as well as full builds.
                 m (with-meta (hamt-of 10) js/undefined)
                 proto (.-prototype PersistentHashMap)
                 slot (find-slot-key m #(meta %))
                 saved (aget proto slot)
                 reads (atom 0)
                 _ (js/Object.defineProperty
                     m slot
                     #js {:configurable true
                          :get (fn []
                                 (let [n (swap! reads inc)]
                                   (log! [:init-meta-getter n])
                                   (if (== n 1)
                                     (fn [self]
                                       (log! [:init-custom-meta (count self)])
                                       {:meta-intercepted true})
                                     saved)))})
                 boom (reify
                        IHash
                        (-hash [_] (log! :boom-hash) (throw (js/Error. "boom")))
                        IEquiv
                        (-equiv [this other] (identical? this other)))
                 err (try (assoc m boom 1 :b 2 :c 3) (catch :default e (.-message e)))
                 _ (assert (= err "boom"))
                 _ (assert (= @reads 0))
                 _ (assert (= (read-log) [:boom-hash]))
                 k1 (reify
                      IHash
                      (-hash [_] (log! :k1-hash) 7171)
                      IEquiv
                      (-equiv [this other] (identical? this other)))
                 r1 (assoc m k1 1 :b 2 :c 3)]
             (assert (= (meta r1) {:meta-intercepted true}))
             (assert (= @reads 1))
             (assert (= (read-log) [:boom-hash :k1-hash [:init-meta-getter 1] [:init-custom-meta 10]]))
             (assert (= (count r1) 13))
             {:r1-cnt (count r1) :r1-meta (meta r1) :reads @reads})"#,
    )];
    assert_differential_suite("hamt_imeta_getters", helper_preamble, &imeta_getter_case);

    let mid_imeta_getter_case = vec![DiffCase::new(
        "hamt-mid-batch-proto-imeta-getter-owned-node",
        r#"(let [m (with-meta (hamt-of 64) js/undefined)
                 proto (.-prototype PersistentHashMap)
                 slot (find-slot-key m #(meta %))
                 saved (aget proto slot)
                 reads (atom 0)
                 triggered (atom false)
                 k1 (reify
                      IHash (-hash [_] 1059)
                      IEquiv (-equiv [this other] (identical? this other)))
                 k2 (reify
                      IHash
                      (-hash [this]
                        (when-not @triggered
                          (reset! triggered true)
                          (log! :p2-meta-trigger)
                          (js/Object.defineProperty
                            proto slot
                            #js {:configurable true
                                 :get (fn []
                                        (let [n (swap! reads inc)]
                                          (log! [:mid-meta-getter n])
                                          (if (== n 1)
                                            (fn [prev]
                                              (log! [:mid-custom-meta (count prev) (get prev k1) (get prev this)])
                                              {:mid-meta (count prev)})
                                            saved)))})
                        )
                        1091)
                      IEquiv (-equiv [this other] (identical? this other)))
                 res (assoc m k1 :v1 k2 :v2 :p3 :v3)
                 reads-after-assoc @reads
                 log-after-assoc (read-log)]
             (assert (= reads-after-assoc 2))
             (assert (= log-after-assoc
                        [:p2-meta-trigger
                         [:mid-meta-getter 1]
                         [:mid-custom-meta 65 :v1 nil]
                         [:mid-meta-getter 2]]))
             (assert (= (meta res) {:mid-meta 65}))
             (assert (= (count res) 67))
             (assert (= (count m) 64))
             {:res-cnt (count res) :res-meta (meta res) :reads reads-after-assoc})"#,
    )];
    assert_differential_suite(
        "hamt_mid_batch_imeta_getter",
        helper_preamble,
        &mid_imeta_getter_case,
    );

    let proxy_reent_case = vec![DiffCase::new(
        "hamt-proxy-trap-order-and-reentrant-getter",
        r#"(let [base (with-meta (hamt-of 12) {:tag :px})
                 proto (.-prototype PersistentHashMap)
                 assoc-slot (find-slot-key base #(assoc % :probe 1))
                 meta-slot (find-slot-key base #(meta %))
                 saved (aget proto assoc-slot)
                 traps (atom [])
                 k1 (reify
                      IHash (-hash [_] (swap! traps conj :hash-k1) 8881)
                      IEquiv (-equiv [this other] (identical? this other)))
                 px (js/Proxy.
                      base
                      #js {:get (fn [t prop r]
                                  (let [v (js/Reflect.get t prop r)
                                        tag (cond
                                              (== prop assoc-slot) :assoc
                                              (== prop meta-slot) :imeta
                                              (== v 12) :cnt
                                              (= v {:tag :px}) :meta
                                              :else :other)]
                                    (swap! traps conj [:get tag])
                                    v))
                           :has (fn [t prop]
                                  (swap! traps conj [:has (js/String prop)])
                                  (js/Reflect.has t prop))
                           :getOwnPropertyDescriptor (fn [t prop]
                                                       (swap! traps conj [:gopd (js/String prop)])
                                                       (js/Reflect.getOwnPropertyDescriptor t prop))
                           :getPrototypeOf (fn [t]
                                             (swap! traps conj [:gpo])
                                             (js/Reflect.getPrototypeOf t))})
                 r1 (assoc px k1 1 :p2 2 :p3 3)
                 tlog @traps
                 assoc-idx (.indexOf (to-array (map pr-str tlog)) "[:get :assoc]")
                 cnt-idx (.indexOf (to-array (map pr-str tlog)) "[:get :cnt]")
                 hash-idx (.indexOf (to-array (map pr-str tlog)) ":hash-k1")
                 meta-idx (.indexOf (to-array (map pr-str tlog)) "[:get :meta]")
                 _ (assert (and (>= assoc-idx 0) (< assoc-idx cnt-idx) (< cnt-idx hash-idx) (< hash-idx meta-idx)))
                 _ (assert (not-any? #(and (vector? %) (#{:has :gopd :gpo} (first %))) tlog))
                 ;; Reentrant assoc inside _assoc getter
                 m2 (tagged-hamt 12)
                 inner (atom nil)
                 _ (js/Object.defineProperty
                     m2 assoc-slot
                     #js {:configurable true
                          :get (fn []
                                 (reset! inner (assoc base :x 10 :y 20 :z 30))
                                 saved)})
                 r2 (assoc m2 :a 1 :b 2 :c 3)]
             (assert (= (count r1) 15))
             (assert (= (meta r1) {:tag :px}))
             (assert (= (count r2) 15))
             (assert (= (count @inner) 15))
             (assert (= (count base) 12))
             {:r1-cnt (count r1) :r1-meta (meta r1) :r2-cnt (count r2) :inner-cnt (count @inner)})"#,
    )];
    assert_differential_suite(
        "hamt_proxy_and_reentrancy",
        helper_preamble,
        &proxy_reent_case,
    );
}

#[test]
fn variadic_vector_conj_tail_batching_differential() {
    let cases = vec![
        DiffCase::new(
            "empty-and-exact-tail-fill",
            r#"(let [e0 (with-meta [] {:src :empty})
                     _ (hash e0)
                     e2 (conj e0 :a :b)
                     e3 (conj e0 :a :b :c)
                     e5 (conj e0 1 2 3 4 5)
                     e32 (conj e0 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15
                                  16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
                     e33 (conj e0 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15
                                  16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32)
                     v30 (with-meta (vec-of 30) {:len 30})
                     h30 (hash v30)
                     s30 (seq v30)
                     f30-2 (conj v30 :x :y)
                     f30-2-next (conj f30-2 :z)
                     v29 (with-meta (vec-of 29) {:len 29})
                     f29-3 (conj v29 :a :b :c)
                     v62 (with-meta (vec-of 62) {:len 62})
                     f62-2 (conj v62 :p :q)
                     f62-2-next (conj f62-2 :r)
                     v1054 (with-meta (vec-of 1054) {:len 1054})
                     f1054-2 (conj v1054 :u :v)
                     f1054-2-next (conj f1054-2 :w)]
                 (assert (identical? (meta e0) (meta e2)))
                 (assert (identical? (meta e0) (meta e3)))
                 (assert (identical? (meta e0) (meta e5)))
                 (assert (identical? (meta e0) (meta e32)))
                 (assert (identical? (meta v30) (meta f30-2)))
                 (assert (= h30 (hash v30)))
                 (assert (= (vec s30) v30))
                 (assert (= (count e0) 0))
                 (assert (= (count v30) 30))
                 (assert (= (count f30-2) 32))
                 (assert (= (count f30-2-next) 33))
                 (assert (= (count f29-3) 32))
                 (assert (= (count f62-2) 64))
                 (assert (= (count f62-2-next) 65))
                 (assert (= (count f1054-2) 1056))
                 (assert (= (count f1054-2-next) 1057))
                 {:e0 e0 :e2 e2 :e3 e3 :e5 e5 :e32 e32 :e33 e33
                  :f30-2 f30-2 :f30-2-next f30-2-next :f29-3 f29-3
                  :f62-2-last (subvec f62-2 60 64)
                  :f1054-2-last (subvec f1054-2 1052 1056)
                  :f1054-next-last (subvec f1054-2-next 1054 1057)})"#,
        ),
        DiffCase::new(
            "overflow-and-undefined-meta",
            r#"(let [v30 (with-meta (vec-of 30) {:k 30})
                     o30-3 (conj v30 30 31 32)
                     v31 (vec-of 31)
                     o31-2 (conj v31 31 32)
                     v32 (vec-of 32)
                     o32-2 (conj v32 32 33)
                     v62 (vec-of 62)
                     o62-3 (conj v62 62 63 64)
                     v1054 (vec-of 1054)
                     o1054-3 (conj v1054 1054 1055 1056)
                     v28 (vec-of 28)
                     o28-8 (conj v28 28 29 30 31 32 33 34 35)
                     vu (with-meta [1 2] js/undefined)
                     vu2 (conj vu 3 4)
                     vu3 (conj vu 3 4 5)]
                 (assert (undefined? (meta vu2)))
                 (assert (undefined? (meta vu3)))
                 (assert (= o30-3 (-> v30 (conj 30) (conj 31) (conj 32))))
                 (assert (= o31-2 (-> v31 (conj 31) (conj 32))))
                 (assert (= o32-2 (-> v32 (conj 32) (conj 33))))
                 (assert (= o62-3 (-> v62 (conj 62) (conj 63) (conj 64))))
                 (assert (= o1054-3 (-> v1054 (conj 1054) (conj 1055) (conj 1056))))
                 (assert (= o28-8 (-> v28 (conj 28) (conj 29) (conj 30) (conj 31) (conj 32) (conj 33) (conj 34) (conj 35))))
                 {:o30-3 o30-3 :o31-2 o31-2 :o32-2 o32-2
                  :o62-last (subvec o62-3 60 65)
                  :o1054-last (subvec o1054-3 1052 1057)
                  :o28-8 o28-8 :vu2 vu2 :vu3 vu3})"#,
        ),
        DiffCase::new(
            "subvec-view-entry-public-ctor-and-custom",
            r#"(let [base (vec-of 10)
                     sv (with-meta (subvec base 2 6) {:sv true})
                     sv2 (conj sv :a :b)
                     sv3 (conj sv :a :b :c)
                     view-a (assoc sv 0 :replaced)
                     view-p (pop sv)
                     va2 (conj view-a :x :y)
                     vp3 (conj view-p :x :y :z)
                     pub-sv (->Subvec {:psv 1} base 1 4 nil)
                     psv2 (conj pub-sv :m :n)
                     ent (first {:k :v})
                     ent2 (conj ent :x :y)
                     caller-tail #js [10 20]
                     _ (js/Object.defineProperty caller-tail 0
                         #js {:enumerable true
                              :get (fn [] (log! :tail-get) 10)})
                     pub-v (->PersistentVector {:pv 1} 2 5 nil caller-tail nil)
                     pv2 (conj pub-v 30 40)
                     sp-v (specify! [1 2]
                            ICollection
                            (-conj [v x] (log! [:sp-conj (count v) x]) (conj [100] x)))
                     sp2 (conj sp-v :p :q)
                     sp3 (conj sp-v :p :q :r)
                     rf (reify ICollection
                          (-conj [_ x] (log! [:rf-conj x]) [:rf x]))
                     rf2 (conj rf 1 2 3)]
                 {:sv2 sv2 :sv3 sv3 :va2 va2 :vp3 vp3 :psv2 psv2 :ent2 ent2
                  :pv2 pv2 :sp2 sp2 :sp3 sp3 :rf2 rf2})"#,
        ),
        DiffCase::new(
            "protocol-getter-lookup-timing-on-vector",
            r#"(let [proto (.-prototype PersistentVector)
                     conj-key (js* "'cljs$core$ICollection$_conj$arity$2$LKEY'")
                     orig-desc (js/Object.getOwnPropertyDescriptor proto conj-key)
                     ;; 1. Own getter returning custom fn: read once on step 1.
                     v-custom (vec-of 2)
                     _ (js/Object.defineProperty v-custom conj-key
                         #js {:configurable true
                              :get (fn []
                                     (log! :own-custom-get)
                                     (fn [self x] (log! [:own-custom-call (count self) x]) [:custom x]))})
                     r-own-2 (conj v-custom :a :b)
                     r-own-3 (conj v-custom :a :b :c)
                     ;; 2. Own getter returning undefined: matches step-by-step fallback timing.
                     v-undef (vec-of 2)
                     _ (js/Object.defineProperty v-undef conj-key
                         #js {:configurable true
                              :get (fn [] (log! :own-undef-get) js/undefined)})
                     r-undef-2 (conj v-undef :a :b)
                     ;; 3. Prototype getter returning original builtin slot: fires once per step,
                     ;;    never with prototype as receiver.
                     v-p1 (vec-of 2)
                     v-p2 (vec-of 2)
                     v-p3 (vec-of 2)
                     r-proto
                     (try
                       (js/Object.defineProperty proto conj-key
                         #js {:configurable true
                              :get (fn []
                                     (this-as self
                                       (log! [:proto-get (if (identical? self proto) :proto (count self))])
                                       (.-value orig-desc)))})
                       [(conj v-p1 :a :b)
                        (conj v-p2 :a :b :c)
                        (conj v-p3 :a :b :c :d :e)]
                       (finally
                         (js/Object.defineProperty proto conj-key orig-desc)))]
                 {:r-own-2 r-own-2 :r-own-3 r-own-3 :r-undef-2 r-undef-2 :r-proto r-proto})"#,
        ),
    ];

    assert_differential_suite("variadic_vector_conj_tail_batching", "", &cases);

    // Pre-edit metadata receivers: extend-type PersistentVector IMeta, Object IMeta, specify! IMeta.
    let pre_edit_imeta_preamble = r#"
(extend-type PersistentVector
  IMeta
  (-meta [v]
    (log! [:ext-vec-meta (count v)])
    {:from-count (count v)}))
"#;
    let pre_edit_imeta_cases = vec![DiffCase::new(
        "pre-edit-imeta-receivers-on-vector",
        r#"(let [r2 (conj [1 2] :a :b)
                 r3 (conj [1 2] :a :b :c)
                 r5 (conj [1 2] :a :b :c :d :e)
                 r7 (conj [1 2] :a :b :c :d :e :f :g)]
             {:r2 r2 :r3 r3 :r5 r5 :r7 r7})"#,
    )];
    assert_differential_suite(
        "variadic_vector_conj_pre_edit_imeta",
        pre_edit_imeta_preamble,
        &pre_edit_imeta_cases,
    );

    let obj_imeta_preamble = r#"
(extend-type js/Object
  IMeta
  (-meta [v]
    (when (vector? v)
      (log! [:obj-meta (count v)])
      (count v))))
"#;
    let obj_imeta_cases = vec![DiffCase::new(
        "pre-edit-object-imeta-receivers",
        r#"(let [r2 (conj [1 2] :a :b)
                 r3 (conj [1 2] :a :b :c)
                 r7 (conj [1 2] :a :b :c :d :e :f :g)]
             {:r2 r2 :r3 r3 :r7 r7})"#,
    )];
    assert_differential_suite(
        "variadic_vector_conj_object_imeta",
        obj_imeta_preamble,
        &obj_imeta_cases,
    );

    let spec_imeta_cases = vec![DiffCase::new(
        "pre-edit-specify-imeta-receiver",
        r#"(let [v (specify! [1 2]
                     IMeta
                     (-meta [self] (log! [:spec-meta (count self)]) {:spec (count self)}))
                 r2 (conj v :a :b)
                 r3 (conj v :a :b :c)]
             {:r2 r2 :r3 r3})"#,
    )];
    assert_differential_suite("variadic_vector_conj_specify_imeta", "", &spec_imeta_cases);

    // extend-type PersistentVector ICollection (-conj ...)
    let ext_conj_preamble = r#"
(extend-type PersistentVector
  ICollection
  (-conj [v x]
    (log! [:ext-vec-conj (count v) x])
    (vec (concat v [[:wrapped x]]))))
"#;
    let ext_conj_cases = vec![DiffCase::new(
        "extend-type-vector-conj-variadic",
        r#"(let [r2 (conj [1 2] :a :b)
                 r3 (conj [1 2] :a :b :c)
                 r5 (conj [1 2] :a :b :c :d :e)]
             {:r2 r2 :r3 r3 :r5 r5})"#,
    )];
    assert_differential_suite(
        "variadic_vector_conj_extend_type_icollection",
        ext_conj_preamble,
        &ext_conj_cases,
    );
}

#[test]
fn variadic_vector_conj_runtime_retention_and_single_tail_copy() {
    use light_cljs::runtime_manifest::RuntimeManifest;

    let retained_units = |source: &str| -> Vec<&'static str> {
        let mut host = MacroHost::new();
        let forms = parse(source).unwrap();
        let program = analyze_with_macros(source, &forms, &mut host).unwrap();
        let prepared = prepare_application(
            &program,
            ApplicationOptions::new(OptimizationLevel::Advanced),
        );
        let manifest = RuntimeManifest::embedded();
        prepared
            .retention()
            .units
            .iter()
            .map(|u| manifest.unit(u.unit).name)
            .collect()
    };

    // 1. Program without conj retains none of the conj or vector-conj units.
    let no_edits_units = retained_units(
        r#"(let [m {:a 1 :b 2 :c 3}]
             (js/console.log (+ (:a m) (:b m) (:c m))))"#,
    );
    for forbidden in [
        "conj",
        "conj2",
        "conjOf",
        "PersistentVectorValue.conj",
        "PersistentVectorValue.conjBatch",
        "batchSlot",
    ] {
        assert!(
            !no_edits_units.contains(&forbidden),
            "no-conj program unexpectedly retained `{forbidden}`"
        );
    }

    // 1b. Program with only 2-arity vector conj drops PersistentVectorValue.conjBatch.
    let single_conj_units = retained_units(
        r#"(let [v [1 2 3]]
             (js/console.log (count (conj v 4))))"#,
    );
    assert!(single_conj_units.contains(&"PersistentVectorValue.conj"));
    assert!(single_conj_units.contains(&"conjSite"));
    assert!(single_conj_units.contains(&"conj2"));
    assert!(!single_conj_units.contains(&"conj"));
    assert!(!single_conj_units.contains(&"batchSlot"));
    assert!(
        !single_conj_units.contains(&"PersistentVectorValue.conjBatch"),
        "2-arity vector conj should not retain `PersistentVectorValue.conjBatch`"
    );

    // 2. Program with variadic vector conj retains conjOf, PersistentVectorValue.conj &
    //    PersistentVectorValue.conjBatch without pulling in unrelated collection/transient
    //    machinery or requiring `setMeta`.
    let vec_conj_units = retained_units(
        r#"(let [v [1 2 3]]
             (js/console.log (count (conj v 4 5 6))))"#,
    );
    assert!(vec_conj_units.contains(&"conjOf"));
    assert!(vec_conj_units.contains(&"PersistentVectorValue.conj"));
    assert!(vec_conj_units.contains(&"PersistentVectorValue.conjBatch"));
    assert!(vec_conj_units.contains(&"batchSlot"));
    for forbidden in [
        "SubvecValue",
        "TransientVectorCell",
        "PersistentHashMapValue",
        "PersistentArrayMapValue",
    ] {
        assert!(
            !vec_conj_units.contains(&forbidden),
            "vector-only variadic conj unexpectedly retained `{forbidden}`"
        );
    }
    let manifest = RuntimeManifest::embedded();
    for unit_name in [
        "conjOf",
        "PersistentVectorValue.conj",
        "PersistentVectorValue.conjBatch",
    ] {
        let unit = manifest.unit(manifest.unit_named(unit_name).expect(unit_name));
        assert!(
            !unit.requires.contains(&"setMeta"),
            "`{unit_name}` should construct VectorCell with metadata upfront without `setMeta`"
        );
    }

    // 3. Count one cell and tail per ordinary step below the cutoff, one per batch above it.
    let bench_src = r#"
(defn vec-of [n]
  (loop [i 0 v []]
    (if (< i n) (recur (inc i) (conj v i)) v)))
(let [v0 []
      v3 (with-meta [1 2 3] {:m 3})
      v48 (vec-of 48)
      v30 (vec-of 30)
      v62 (vec-of 62)
      check (fn [label f]
              (set! (.-__vc js/globalThis) 0)
              (set! (.-__ta js/globalThis) 0)
              (set! (.-__on js/globalThis) true)
              (let [r (f)]
                (set! (.-__on js/globalThis) false)
                [label (count r) (.-__vc js/globalThis) (.-__ta js/globalThis)]))]
  (js/console.log
    (pr-str
      [(check :empty-6 #(conj v0 1 2 3 4 5 6))
       (check :empty-7 #(conj v0 1 2 3 4 5 6 7))
       (check :empty-16 #(conj v0 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18))
       (check :v3-16 #(conj v3 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18))
       (check :fill-48-16 #(conj v48 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18))
       (check :empty-2 #(conj v0 :a :b))
       (check :empty-3 #(conj v0 :a :b :c))
       (check :v3-1 #(conj v3 4))
       (check :v3-2 #(conj v3 4 5))
       (check :v3-3 #(conj v3 4 5 6))
       (check :v3-5 #(conj v3 4 5 6 7 8))
       (check :fill-30-2 #(conj v30 30 31))
       (check :fill-62-2 #(conj v62 62 63))])))
;; Explicit undefined enables IMeta for the rest of the program.
(let [v (with-meta [0] js/undefined)]
  (set! (.-__vc js/globalThis) 0)
  (set! (.-__ta js/globalThis) 0)
  (set! (.-__on js/globalThis) true)
  (let [r (conj v 1 2 3 4 5 6 7)]
    (set! (.-__on js/globalThis) false)
    (js/console.log (undefined? (meta r)) (count r) (.-__vc js/globalThis) (.-__ta js/globalThis))))
"#;
    let mut host = MacroHost::new();
    let forms = parse(bench_src).unwrap();
    let program = analyze_with_macros(bench_src, &forms, &mut host).unwrap();
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let prepared = prepare_application(&program, opts);
    let js = prepared.emit_js();
    let instrumented = js
        .replace(
            "function VectorCell(meta, cnt, shift, root, tail, hash) {",
            "function VectorCell(meta, cnt, shift, root, tail, hash) { if (globalThis.__on) globalThis.__vc++;",
        )
        .replace(
            "new Array(",
            "new (globalThis.__on && globalThis.__ta++, Array)(",
        );
    let out = execute(&format!("{instrumented};"));
    assert_eq!(
        out.trim(),
        "[[:empty-6 6 6 6] [:empty-7 7 1 1] [:empty-16 16 1 1] [:v3-16 19 1 1] [:fill-48-16 64 1 1] [:empty-2 2 2 2] [:empty-3 3 3 3] [:v3-1 4 1 1] [:v3-2 5 2 2] [:v3-3 6 3 3] [:v3-5 8 5 5] [:fill-30-2 32 2 2] [:fill-62-2 64 2 2]]\ntrue 8 1 1"
    );
}

#[test]
fn variadic_vector_conj_imeta_off_batch_guards() {
    use light_cljs::runtime_key::RuntimeKey;
    use light_cljs::runtime_manifest::RuntimeManifest;

    let source = r#"
(js/checkVectorConjGuards
  (fn [n tail] (->PersistentVector nil n 5 nil tail nil))
  (fn [] (pop (subvec [0 1 2 3] 1 4)))
  (fn [v] (conj v 3 4 5 6 7 8 9))
  conj
  js/globalThis
  (fn [v x] (conj v x)))
"#;
    let mut host = MacroHost::new();
    let forms = parse(source).unwrap();
    let program = analyze_with_macros(source, &forms, &mut host).unwrap();
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    let prepared = prepare_application(&program, opts);
    let manifest = RuntimeManifest::embedded();
    for unit in &prepared.retention().units {
        let name = manifest.unit(unit.unit).name;
        assert!(
            !matches!(name, "slotWrites" | "hostExt.core" | "hostExtEscaped"),
            "{name}"
        );
    }
    let js = prepared.emit_js();
    assert!(js.contains("rt$conjSite("));
    let checks = RuntimeKey::written(&js)
        .unwrap()
        .apply(include_str!("../support/vector_conj_guards.js"));
    let instrumented = js
        .replace(
            "function VectorCell(meta, cnt, shift, root, tail, hash) {",
            "function VectorCell(meta, cnt, shift, root, tail, hash) { globalThis.cells++;",
        )
        .replace(
            "function conjMany(c, x, args) {",
            "function conjMany(c, x, args) { globalThis.many++;",
        )
        .replace(
            "(c, x, args, fn, key) => {",
            "(c, x, args, fn, key) => { globalThis.batch++;",
        );
    execute(&format!(
        "{checks}\nglobalThis.checkVectorConjGuards = module.exports;\n{instrumented};"
    ));
}

#[test]
fn variadic_vector_conj_imeta_off_getters_and_throwing_tail_differential() {
    use light_cljs::runtime_manifest::RuntimeManifest;

    // Self-contained program with no IMeta extensions, no undefined metadata,
    // and no literal core-slot names, so IMeta tracking stays OFF at :advanced.
    let source = r#"
(defn batch7 [v] (conj v 3 4 5 6 7 8 9))
(defn steps7 [v]
  (let [c conj] (-> v (c 3) (c 4) (c 5) (c 6) (c 7) (c 8) (c 9))))

(defn find-conj-key [proto]
  (let [names (js/Object.getOwnPropertyNames proto)]
    (loop [i 0]
      (when (< i (.-length names))
        (let [k (aget names i)
              f (aget proto k)]
          (if (and (instance? js/Function f)
                   (= (.-length f) 2)
                   (try (= (f [1] :probe) [1 :probe]) (catch :default _ false)))
            k
            (recur (inc i))))))))

(defn find-tail-key [v]
  (let [names (js/Object.getOwnPropertyNames v)]
    (loop [i 0]
      (when (< i (.-length names))
        (let [k (aget names i)
              val (aget v k)]
          (if (and (js/Array.isArray val) (= (.-length val) 2) (= (aget val 0) 10))
            k
            (recur (inc i))))))))

(defn find-meta-key [v]
  (let [names (js/Object.getOwnPropertyNames v)]
    (loop [i 0]
      (when (< i (.-length names))
        (let [k (aget names i)
              val (aget v k)]
          (if (and (map? val) (= (:probe-meta val) 42))
            k
            (recur (inc i))))))))

(defn find-cnt-key [v]
  (let [names (js/Object.getOwnPropertyNames v)]
    (loop [i 0]
      (when (< i (.-length names))
        (let [k (aget names i)
              val (aget v k)]
          (if (= val 2)
            k
            (recur (inc i))))))))

(defn run []
  (let [sample (with-meta [10 20] {:probe-meta 42})
        proto (js/Object.getPrototypeOf sample)
        conj-key (find-conj-key proto)
        tail-key (find-tail-key sample)
        meta-key (find-meta-key sample)
        cnt-key (find-cnt-key sample)
        orig-desc (js/Object.getOwnPropertyDescriptor proto conj-key)
        _ (assert (some? conj-key))
        _ (assert (some? tail-key))
        _ (assert (some? meta-key))
        _ (assert (some? cnt-key))

        ;; 0. Before installing getters, confirm normal variadic conj works.
        pre-hit (batch7 [1 2])
        _ (assert (= pre-hit (steps7 [1 2])))

        ;; Find the shortened kind key by its value, without naming a core slot.
        kind-key (.find (js/Object.getOwnPropertyNames proto)
                   (fn [k] (= 1 (aget proto k))))
        kind-desc (js/Object.getOwnPropertyDescriptor proto kind-key)
        _ (assert (and (.-configurable kind-desc) (.-writable kind-desc)
                       (.-enumerable kind-desc)))
        reads #js []
        _ (try
            (js/Object.defineProperty proto kind-key
              #js {:get (fn [] (this-as self (.push reads (aget self cnt-key))) 1)})
            (let [r (conj sample 3 4 5)]
              (assert (= [2 3 4] (vec (js/Set. reads))))
              (assert (= [10 20 3 4 5] r)))
            (set! (.-length reads) 0)
            (let [r (batch7 sample)
                  log (.slice reads)
                  _ (set! (.-length reads) 0)
                  s (steps7 sample)]
              (assert (= (.join log ",") (.join reads ",")))
              (assert (= [2 3 4 5 6 7 8] (vec (js/Set. log))))
              (assert (= [10 20 3 4 5 6 7 8 9] r s)))
            (finally (js/Object.defineProperty proto kind-key kind-desc)))

        ;; A constructor setter can change the next dispatch on the first result.
        with-setter (fn [append]
          (try
            (js/Object.defineProperty proto cnt-key
              #js {:configurable true
                   :set (fn [n]
                          (js/Reflect.deleteProperty proto cnt-key)
                          (this-as self (aset self cnt-key n))
                          (aset proto conj-key (fn [_ x] [99 x])))})
            (append sample)
            (finally
              (js/Reflect.deleteProperty proto cnt-key)
              (js/Object.defineProperty proto conj-key orig-desc))))
        _ (assert (= [99 4] (with-setter #(conj % 3 4))))
        _ (assert (= [99 9] (with-setter batch7) (with-setter steps7)))

        ;; Custom call is observable even when the slot itself is the builtin.
        builtin (.-value orig-desc)
        _ (try
            (js/Object.defineProperty builtin "call"
              #js {:configurable true :value (fn [_ _ x] [88 x])})
            (assert (= [88 4] (conj sample 3 4)))
            (assert (= [88 18] (conj sample 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18)))
            (finally (js/Reflect.deleteProperty builtin "call")))

        ;; 1. Reflected prototype getter returning builtin on call 1
        ;;    and a changed custom impl on call 2+, with IMeta tracking OFF.
        step (atom 0)
        log #js []
        r-proto-switch
        (try
          (js/Object.defineProperty proto conj-key
            #js {:configurable true
                 :get (fn []
                        (this-as self
                          (let [s (swap! step inc)]
                            (.push log (if (identical? self proto) :proto [s (count self)]))
                            (if (= s 1)
                              (.-value orig-desc)
                              (fn [_ x] [:changed x])))))})
          (let [c conj
                run-case (fn [f]
                           (reset! step 0)
                           (set! (.-length log) 0)
                           (let [res (f)]
                             [res (vec (.slice log))]))
                v2 (run-case #(conj [1 2] :a :b))
                c2 (run-case #(-> [1 2] (c :a) (c :b)))
                v3 (run-case #(conj [1 2] :a :b :c))
                c3 (run-case #(-> [1 2] (c :a) (c :b) (c :c)))
                v5 (run-case #(conj [1 2] :a :b :c :d :e))
                c5 (run-case #(-> [1 2] (c :a) (c :b) (c :c) (c :d) (c :e)))]
            (assert (= v2 c2 [[:changed :b] [[1 2] [2 3]]]))
            (assert (= v3 c3 [[:changed :c] [[1 2] [2 3] [3 2]]]))
            (assert (= v5 c5 [[:changed :e] [[1 2] [2 3] [3 2] [4 2] [5 2]]]))
            (assert (= (run-case #(conj [1 2] :a :b :c :d :e :f :g))
                       (run-case #(-> [1 2] (c :a) (c :b) (c :c) (c :d) (c :e) (c :f) (c :g)))))
            [v2 v3 v5])
          (finally
            (js/Object.defineProperty proto conj-key orig-desc)))

        ;; 2. Reflected prototype getter returning builtin on every call:
        ;;    must fire once per step with exact pre-edit counts.
        r-proto-const
        (try
          (js/Object.defineProperty proto conj-key
            #js {:configurable true
                 :get (fn []
                        (this-as self
                          (.push log (if (identical? self proto) :proto (count self)))
                          (.-value orig-desc)))})
          (let [c conj
                run-case (fn [f]
                           (set! (.-length log) 0)
                           (let [res (f)]
                             [res (vec (.slice log))]))
                v2 (run-case #(conj [1 2] :a :b))
                c2 (run-case #(-> [1 2] (c :a) (c :b)))
                v3 (run-case #(conj [1 2] :a :b :c))
                c3 (run-case #(-> [1 2] (c :a) (c :b) (c :c)))
                v5 (run-case #(conj [1 2] :a :b :c :d :e))
                c5 (run-case #(-> [1 2] (c :a) (c :b) (c :c) (c :d) (c :e)))]
            (assert (= v2 c2 [[1 2 :a :b] [2 3]]))
            (assert (= v3 c3 [[1 2 :a :b :c] [2 3 4]]))
            (assert (= v5 c5 [[1 2 :a :b :c :d :e] [2 3 4 5 6]]))
            (assert (= (run-case #(conj [1 2] :a :b :c :d :e :f :g))
                       [[1 2 :a :b :c :d :e :f :g] [2 3 4 5 6 7 8]]))
            [v2 v3 v5])
          (finally
            (js/Object.defineProperty proto conj-key orig-desc)))

        ;; 3. Vector with custom -conj and a reflected throwing tail
        ;;    getter must succeed under variadic conj just like chained conj.
        make-trapped (fn [custom-fn]
                       (let [v (vec #js [1 2])]
                         (js/Object.defineProperty v conj-key
                           #js {:configurable true :writable true :value custom-fn})
                         (js/Object.defineProperty v tail-key
                           #js {:configurable true :get (fn [] (throw (js/Error. "tail-boom")))})
                         v))
        custom-fn (fn [_ x] [:custom x])
        t2-var (conj (make-trapped custom-fn) :a :b)
        t2-ch (-> (make-trapped custom-fn) (conj :a) (conj :b))
        t3-var (conj (make-trapped custom-fn) :a :b :c)
        t3-ch (-> (make-trapped custom-fn) (conj :a) (conj :b) (conj :c))
        t5-var (conj (make-trapped custom-fn) :a :b :c :d :e)
        t5-ch (-> (make-trapped custom-fn) (conj :a) (conj :b) (conj :c) (conj :d) (conj :e))
        _ (assert (= [:custom 3 4 5 6 7 8 9]
                     (batch7 (make-trapped custom-fn))
                     (steps7 (make-trapped custom-fn))))

        ;; Also with prototype-level custom -conj + throwing tail getter.
        make-tail-only-trap (fn []
                              (let [v (vec #js [1 2])]
                                (js/Object.defineProperty v tail-key
                                  #js {:configurable true :get (fn [] (throw (js/Error. "tail-boom")))})
                                v))
        r-proto-trap
        (try
          (js/Object.defineProperty proto conj-key
            #js {:configurable true :writable true :value (fn [_ x] [:proto-custom x])})
          (let [p2-v (conj (make-tail-only-trap) :a :b)
                p2-c (-> (make-tail-only-trap) (conj :a) (conj :b))
                p3-v (conj (make-tail-only-trap) :a :b :c)
                p3-c (-> (make-tail-only-trap) (conj :a) (conj :b) (conj :c))]
            (assert (= p2-v p2-c))
            (assert (= p3-v p3-c))
            (assert (= [:proto-custom 9]
                       (batch7 (make-tail-only-trap))
                       (steps7 (make-tail-only-trap))))
            [p2-v p3-v])
          (finally
            (js/Object.defineProperty proto conj-key orig-desc)))

        ;; 4. Reflected metadata & storage getters on [1 2] installing prototype
        ;;    -conj returning [99 x] while IMeta tracking is OFF (light-cljs-1268).
        run-mutating-getter
        (fn [install-fn]
          (let [c conj
                run-one (fn [f]
                          (try
                            (f (install-fn (vec #js [1 2])))
                            (finally
                              (js/Object.defineProperty proto conj-key orig-desc))))
                _ (assert (= [99 18] (run-one #(conj % 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18))))
                v2 (run-one #(conj % 3 4))
                c2 (run-one #(-> % (c 3) (c 4)))
                v3 (run-one #(conj % 3 4 5))
                c3 (run-one #(-> % (c 3) (c 4) (c 5)))
                v5 (run-one #(conj % 3 4 5 6 7))
                c5 (run-one #(-> % (c 3) (c 4) (c 5) (c 6) (c 7)))]
            (assert (= v2 c2 [99 4]))
            (assert (= v3 c3 [99 5]))
            (assert (= v5 c5 [99 7]))
            [v2 v3 v5]))
        r-meta-mut
        (run-mutating-getter
          (fn [v]
            (js/Object.defineProperty v meta-key
              #js {:configurable true
                   :get (fn []
                          (aset proto conj-key (fn [_ x] [99 x]))
                          nil)})
            v))
        r-cnt-mut
        (run-mutating-getter
          (fn [v]
            (js/Object.defineProperty v cnt-key
              #js {:configurable true
                   :get (fn []
                          (aset proto conj-key (fn [_ x] [99 x]))
                          2)})
            v))
        r-tail-mut
        (run-mutating-getter
          (fn [v]
            (js/Object.defineProperty v tail-key
              #js {:configurable true
                   :get (fn []
                          (aset proto conj-key (fn [_ x] [99 x]))
                          #js [1 2])})
            v))
        r-tail-elem-mut
        (run-mutating-getter
          (fn [v]
            (let [t #js [1 2]]
              (js/Object.defineProperty t 0
                #js {:configurable true :enumerable true
                     :get (fn []
                            (aset proto conj-key (fn [_ x] [99 x]))
                            1)})
              (aset v tail-key t))
            v))

        ;; 5. Externally supplied Proxies: throwing getPrototypeOf/gopd/has,
        ;;    custom -conj via get trap, and meta get-trap mutating proto -conj.
        mk-strict-proxy (fn []
                          (js/Proxy. (vec #js [1 2])
                            #js {:getPrototypeOf (fn [_] (throw (js/Error. "proto-boom")))
                                 :getOwnPropertyDescriptor (fn [_ _] (throw (js/Error. "gopd-boom")))
                                 :has (fn [_ _] (throw (js/Error. "has-boom")))}))
        p-strict-v (conj (mk-strict-proxy) 3 4 5)
        p-strict-c (-> (mk-strict-proxy) (conj 3) (conj 4) (conj 5))
        _ (assert (= p-strict-v p-strict-c [1 2 3 4 5]))
        _ (assert (= (conj (mk-strict-proxy) 3 4 5 6 7 8 9) [1 2 3 4 5 6 7 8 9]))
        mk-conj-proxy (fn []
                        (js/Proxy. (vec #js [1 2])
                          #js {:get (fn [t k r]
                                      (if (= k conj-key)
                                        (fn [_ x] [88 x])
                                        (js/Reflect.get t k r)))
                               :getPrototypeOf (fn [_] (throw (js/Error. "proto-boom")))}))
        p-conj-v (conj (mk-conj-proxy) 3 4)
        p-conj-c (-> (mk-conj-proxy) (conj 3) (conj 4))
        _ (assert (= p-conj-v p-conj-c [88 3 4]))
        _ (assert (= (conj (mk-conj-proxy) 3 4 5 6 7 8 9) [88 3 4 5 6 7 8 9]))
        r-proxy-meta-mut
        (run-mutating-getter
          (fn [v]
            (js/Proxy. v
              #js {:get (fn [t k r]
                          (when (= k meta-key)
                            (aset proto conj-key (fn [_ x] [99 x])))
                          (js/Reflect.get t k r))})))]
    (assert (= t2-var t2-ch))
    (assert (= t3-var t3-ch))
    (assert (= t5-var t5-ch))
    (js/console.log "__PCE_DIFF__"
      (js/JSON.stringify
        #js ["imeta-off-getters-and-throwing-tail"
             (pr-str [pre-hit r-proto-switch r-proto-const t2-var t3-var t5-var r-proto-trap
                      r-meta-mut r-cnt-mut r-tail-mut r-tail-elem-mut
                      p-strict-v p-conj-v r-proxy-meta-mut])]))))
(run)
"#;

    // Confirm :advanced keeps IMeta tracking OFF (no slotWrites / hostExt.core / hostExtEscaped).
    let mut host = MacroHost::new();
    let forms = parse(source).unwrap();
    let program = analyze_with_macros(source, &forms, &mut host).unwrap();
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let manifest = RuntimeManifest::embedded();
    let units: Vec<&str> = prepared
        .retention()
        .units
        .iter()
        .map(|u| manifest.unit(u.unit).name)
        .collect();
    for forbidden in ["slotWrites", "hostExt.core", "hostExtEscaped"] {
        assert!(
            !units.contains(&forbidden),
            "IMeta-off getter test unexpectedly retained `{forbidden}`"
        );
    }

    let oracle = compile_and_run_level(source, OptimizationLevel::None);
    assert_eq!(oracle.len(), 1);
    for level in [OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        let actual = compile_and_run_level(source, level);
        assert_eq!(
            actual, oracle,
            "imeta-off getters/throwing-tail mismatch at {level}"
        );
    }
}

fn keyword_assoc_js(source: &str) -> String {
    let mut host = MacroHost::new();
    let program = analyze_with_macros(source, &parse(source).unwrap(), &mut host).unwrap();
    let mut opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    opts.pseudo_names = true;
    prepare_application(&program, opts).emit_js()
}

#[test]
fn keyword_assoc_batches_threaded_and_nested_calls_once() {
    let source = r#"
(defn edit [x]
  (let [a (-> {:a x :b 2}
              (assoc :a 0) (assoc :ns/a x) (assoc :c 3)
              (assoc :d 4) (assoc :e 5) (assoc :f 6))
        h (assoc (assoc (assoc (assoc (assoc (assoc
               {:a x :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8 :i 9}
               :j x) :k 11) :l 12) :m 13) :n 14) :o 15)]
    (js/console.log (pr-str a) (count h) (:a h) (:j h) (:o h))))
(edit 42)
(edit 24)
"#;
    let js = keyword_assoc_js(source);
    assert_eq!(js.matches("rt$assocKeywords(").count(), 2);
    assert!(!js.contains("rt$assocSite("));
    assert!(!js.contains("rt$transient("));
    let instrumented = js
        .replace(
            "function ArrayMapCell(cnt, arr) {",
            "function ArrayMapCell(cnt, arr) { ++arrays;",
        )
        .replace(
            "function HashMapCell(cnt, root, nil, lit) {",
            "function HashMapCell(cnt, root, nil, lit) { ++tries;",
        );
    let output = execute(&format!(
        "let arrays = 0, tries = 0; {instrumented}; console.log(arrays, tries);"
    ));
    assert_eq!(
        output.trim(),
        "{:a 0, :b 2, :ns/a 42, :c 3, :d 4, :e 5, :f 6} 15 42 42 15\n\
         {:a 0, :b 2, :ns/a 24, :c 3, :d 4, :e 5, :f 6} 15 24 24 15\n\
         4 4"
    );
}

#[test]
fn keyword_assoc_promotes_at_the_ninth_insertion() {
    let source = r#"
(defn run [x]
  (let [a (-> nil (assoc :a x :b 2 :c 3 :d 4) (assoc :e 5 :f 6 :g 7 :h 8))
        b (-> {:a x :b 2 :c 3 :d 4 :e 5 :f 6}
              (assoc :g 7) (assoc :h 8) (assoc :i 9))
        c (-> (array-map :a x :b 2 :c 3 :d 4 :e 5 :f 6)
              (assoc :g 7) (assoc :h 8) (assoc :i 9) (assoc :j 10))
        d (assoc c :a 42)]
    (js/console.log "__PCE_DIFF__"
      (js/JSON.stringify
        #js ["promotion" (instance? PersistentArrayMap a)
             (instance? PersistentHashMap b) (instance? PersistentHashMap c)
             (pr-str a) (pr-str b) (pr-str c) (pr-str d)
             (identical? x (:a c)) (hash b) (hash c) (nil? (meta c))]))))
(run [12])
"#;
    let advanced = keyword_assoc_js(source);
    assert_eq!(advanced.matches("rt$assocKeywords(").count(), 3);
    let expected = compile_and_run_level(source, OptimizationLevel::None);
    assert!(expected["promotion"].starts_with(r#"["promotion",true,true,true,"#));
    for level in [OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        assert_eq!(compile_and_run_level(source, level), expected);
    }
}

#[test]
fn keyword_assoc_keeps_original_calls_on_uncertain_receivers_and_operands() {
    let source = r#"
(defn run [m x k]
  [(-> m (assoc :a 1) (assoc :b 2))
   (-> {:pooled 0} (assoc :a 1) (assoc :b 2))
   (-> {} (assoc :a 1) (assoc :b 2))
   (-> (sorted-map) (assoc :a 1) (assoc :b 2))
   (-> (with-meta {:a x} {:tag x}) (assoc :a 1) (assoc :b 2))
   (-> {:a x} (assoc :b 1) (assoc :c 2) (assoc k 3))
   (-> (array-map :x x) (assoc :a 1) (assoc :b 2) (assoc :a 3))
   (-> {:a x} (assoc :b 1) (assoc :c 2) (assoc :d (.-value x)))
   (-> {:a x} (assoc :b 1) (assoc :c 2) (assoc :d (js/f)))
   (-> (array-map k x) (assoc :a 1) (assoc :b 2))
   (-> {:a x :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8 :i 9}
       (assoc :a 1) (assoc :j 2) (assoc :k 3))])
[(run js/m js/x js/k) (run js/n js/y js/l)]
"#;
    let js = keyword_assoc_js(source);
    assert!(!js.contains("assocKeywords"));
    assert!(js.contains("rt$assocSite(rt$assocSite("));
}

#[test]
fn keyword_assoc_reads_aliased_parameter_after_promotion() {
    // In a non-module function, writing arguments[0] also changes x.
    // Promoting the map coerces :i's cached hash before the :j operand.
    let source = r#"
(defn edit [x]
  (let [a (js-arguments)]
    (.call (.__lookupSetter__ :i "_hash") :i
           #js {:valueOf (fn [] (.call (.-fill #js []) a 99) 0)})
    (:j (-> {:a x :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8}
            (assoc :i 9) (assoc :j x)))))
(js/console.log "__PCE_DIFF__" (js/JSON.stringify #js ["arguments" (edit 1)]))
"#;
    let expected = compile_and_run_level(source, OptimizationLevel::None);
    assert_eq!(expected["arguments"], r#"["arguments",99]"#);
    for level in [OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        assert_eq!(compile_and_run_level(source, level), expected, "{level}");
    }
    assert!(!keyword_assoc_js(source).contains("assocKeywords"));
}

#[test]
fn keyword_assoc_preserves_value_equality_in_a_hamt_collision() {
    // Aa and BB have the same namespace hash. Replacing :Aa/x can ask
    // the retained value for equality, even with ordinary keyword keys.
    let source = r#"
(def log (array))
(deftype Old []
  IEquiv (-equiv [_ _] (.push log "equiv") true))
(defn edit [v]
  (let [m (-> {:Aa/x v :BB/x 0 :a 1 :b 2 :c 3 :d 4 :e 5 :f 6 :g 7}
              (assoc :Aa/x 42)
              (assoc :j (do (.push log "next") 10)))]
    (js/console.log (= (hash :Aa/x) (hash :BB/x)) (identical? v (:Aa/x m)) (.join log ","))))
(edit (Old.))
"#;
    let js = keyword_assoc_js(source);
    assert!(!js.contains("assocKeywords"));
    assert_eq!(execute(&js).trim(), "true true equiv,next");
}

#[test]
fn keyword_assoc_observable_dispatch_precedes_later_operands() {
    for (body, expected) in [
        (
            r#"(deftype Stop []
               IAssociative
               (-assoc [_ k v] (mark "dispatch") (throw (js/Error. "stop"))))
            (try (-> (Stop.) (assoc :a (mark "first")) (assoc :b (mark "late")))
              (catch :default e (mark (.-message e))))"#,
            "first,dispatch,stop",
        ),
        (
            r#"(deftype Key []
               IHash (-hash [_] (mark "hash") (throw (js/Error. "promotion"))))
            (try (-> (array-map (Key.) 0 :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8)
                     (assoc :i 9) (assoc :j (mark "late")))
              (catch :default e (mark (.-message e))))"#,
            "hash,promotion",
        ),
        (
            r#"(extend-type Keyword IEquiv
               (-equiv [_ _] (mark "equiv") (throw (js/Error. "stop"))))
            (try (-> (array-map :x 0) (assoc :a 1) (assoc :b (mark "late")))
              (catch :default e (mark (.-message e))))"#,
            "equiv,stop",
        ),
        (
            r#"(let [assoc (fn [m k v] (mark (name k)) m)]
               (-> nil (assoc :a (mark "one")) (assoc :b (mark "two"))))"#,
            "one,a,two,b",
        ),
        (
            r#"(with-redefs [assoc (fn [m k v] (mark (name k)) m)]
               (-> nil (assoc :a (mark "one")) (assoc :b (mark "two"))))"#,
            "one,a,two,b",
        ),
    ] {
        let source = format!(
            r#"
            (def log (array))
            (defn mark [s] (.push log s) s)
            {body}
            (js/console.log (.join log ","))"#
        );
        let js = keyword_assoc_js(&source);
        assert!(!js.contains("assocKeywords"), "{body}");
        assert_eq!(execute(&js).trim(), expected, "{body}");
    }
}
