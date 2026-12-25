#!/usr/bin/env bb
(require '[babashka.process :as proc]
         '[babashka.fs :as fs]
         '[clojure.string :as str])

(def repo-root (str (fs/absolutize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-bin (str (fs/path repo-root "experiments" "blood-cljs" "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage4a_oracle")))

(defn to-hex [^String s]
  (let [bytes (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bytes)))]
    (dotimes [i (alength bytes)]
      (.append sb (format "%02x" (bit-and (aget bytes i) 0xff))))
    (.toString sb)))

(defn split-sections [text]
  (let [lines (str/split-lines text)]
    (loop [ls lines
           cur-header nil
           cur-lines []
           acc []]
      (if (empty? ls)
        (if cur-header (conj acc [cur-header cur-lines]) acc)
        (let [line (first ls)]
          (if (or (str/starts-with? line "=== CASE ")
                  (str/starts-with? line "=== FILE "))
            (recur (rest ls) line [] (if cur-header (conj acc [cur-header cur-lines]) acc))
            (recur (rest ls) cur-header (conj cur-lines line) acc)))))))

(defn compare-outputs [label rust-out blood-out]
  (let [rs (split-sections rust-out)
        bs (split-sections blood-out)
        n (max (count rs) (count bs))]
    (loop [i 0 diffs 0]
      (if (>= i n)
        (do
          (if (zero? diffs)
            (println (format "PASS [%s] (%d cases, %d B exact match, 0 diffs)"
                             label (count rs) (count (.getBytes rust-out "UTF-8"))))
            (println (format "FAIL [%s] %d / %d cases differed" label diffs n)))
          diffs)
        (let [[rh rl] (nth rs i ["<missing>" []])
              [bh bl] (nth bs i ["<missing>" []])]
          (if (and (= rh bh) (= rl bl))
            (recur (inc i) diffs)
            (do
              (when (< diffs 5)
                (println (format "  DIFF in %s (rust=%s, blood=%s):" label rh bh))
                (let [m (max (count rl) (count bl))]
                  (loop [j 0 shown 0]
                    (when (and (< j m) (< shown 10))
                      (let [a (nth rl j "<eof>")
                            b (nth bl j "<eof>")]
                        (if (= a b)
                          (recur (inc j) shown)
                          (do
                            (println (format "    line %d:\n      R: %s\n      B: %s" j a b))
                            (recur (inc j) (inc shown)))))))))
              (recur (inc i) (inc diffs)))))))))

(defn run-pair [label rust-args blood-args stdin-str]
  (let [r (proc/process (into [rust-bin] rust-args) {:in stdin-str :out :string :err :string :dir repo-root})
        b (proc/process (into [blood-bin] blood-args) {:in stdin-str :out :string :err :string :dir repo-root})
        rr @r
        br @b]
    (when (not= 0 (:exit rr))
      (println (format "RUST FAILED [%s] exit=%d stderr=%s" label (:exit rr) (:err rr)))
      (System/exit 1))
    (when (not= 0 (:exit br))
      (println (format "BLOOD FAILED [%s] exit=%d stderr=%s" label (:exit br) (:err br)))
      (System/exit 1))
    (compare-outputs label (:out rr) (:out br))))

(def corpus
  [;; Basic literals & collections & element propagation
   ["lit-nil" "nil"]
   ["lit-bool" "true"]
   ["lit-num" "42"]
   ["lit-str" "\"hi\""]
   ["lit-kw" ":foo/bar"]
   ["lit-sym" "'sym"]
   ["lit-vec-nums" "[1 2 3]"]
   ["lit-vec-mixed" "[1 \"a\"]"]
   ["lit-list-nums" "'(1 2 3)"]
   ["lit-set-kws" "#{:a :b}"]
   ["lit-map" "{:a 1 :b 2}"]
   ["lit-js-arr" "#js [1 2]"]
   ["lit-js-obj" "#js {:a 1}"]
   ["lit-regex" "#\"abc\""]
   ["lit-inst" "#inst \"2025-01-02T03:04:05.000Z\""]
   ["lit-uuid" "#uuid \"550e8400-e29b-41d4-a716-446655440000\""]
   ["lit-queue" "#queue [1 2]"]
   ["lit-with-meta" "(with-meta [1 2] {:a 1})"]
   ["lit-var" "(def v 1) (var v)"]
   ["lit-var-core" "(var +)"]

   ;; Closed functions, multi-arity, recursion, callbacks
   ["closed-single" "(let* [f (fn* [x] (+ x 1))] (f 2))"]
   ["closed-multi-arity" "(let* [f (fn* ([x] (+ x 1)) ([x y] (+ x y)))] [(f 1) (f 2 3)])"]
   ["closed-variadic" "(let* [f (fn* [x & xs] [x xs])] [(f 1) (f 1 2 3)])"]
   ["closed-global-single" "(defn add1 [x] (+ x 1)) (add1 4)"]
   ["closed-global-multi" "(defn g ([x] x) ([x y] (+ x y))) [(g 1) (g 2 3)]"]
   ["closed-global-escape" "(defn h [x] (+ x 1)) (def ref h) (h 2)"]
   ["closed-recursive" "(defn fact [n] (if (<= n 1) 1 (* n (fact (- n 1))))) (fact 5)"]
   ["closed-higher-order-escape" "(let* [f (fn* [x] x)] (js/setTimeout f 0))"]
   ["closed-map-callback" "(map (fn* [x] (+ x 1)) [1 2 3])"]
   ["closed-filter-callback" "(filter (fn* [x] (number? x)) [1 \"a\" 2])"]
   ["closed-reduce-callback" "(reduce (fn* [acc x] (+ acc x)) 0 [1 2 3])"]
   ["closed-keep-callback" "(keep (fn* [x] (when (number? x) x)) [1 nil 2])"]
   ["closed-vec-from-map" "(vec (map (fn* [x] (str x)) [1 2 3]))"]
   ["closed-set-from-vec" "(set [1 2 3])"]
   ["closed-async-fn" "(let* [f (^:async fn* [x] x)] (f 1))"]
   ["closed-letfn" "(letfn* [even? (fn* [n] (if (= n 0) true (odd? (- n 1)))) odd? (fn* [n] (if (= n 0) false (even? (- n 1))))] (even? 4))"]
   ["closed-fn-self-name" "(let* [f (fn* me [x] (if (= x 0) 0 (me (- x 1))))] (f 3))"]
   ["closed-js-args" "(fn* [x] (js-arguments) x)"]

   ;; Closed atoms & state propagation
   ["atom-local-num" "(let* [a (atom 1)] (reset! a 2) @a)"]
   ["atom-local-swap" "(let* [a (atom 1)] (swap! a (fn* [n] (+ n 1))) @a)"]
   ["atom-local-cas" "(let* [a (atom 1)] (compare-and-set! a 1 \"x\") @a)"]
   ["atom-local-escape" "(let* [a (atom 1)] (def leaked a) @a)"]
   ["atom-def-closed" "(def a (atom 0)) (swap! a inc) @a"]
   ["atom-proto-blocks" "(let* [a (atom 1) p (.-prototype js/Object)] @a)"]

   ;; Narrowing & short-circuit (and / or)
   ["narrow-nil-some" "(defn f [x] (if (nil? x) 0 (if (some? x) x 1))) (f nil)"]
   ["narrow-preds" "(defn f [x] [(if (string? x) x \"\") (if (number? x) x 0) (if (keyword? x) x :k) (if (symbol? x) x 's) (if (boolean? x) x false)]) (f 1)"]
   ["narrow-coll-preds" "(defn f [x] [(if (vector? x) x []) (if (map? x) x {}) (if (set? x) x #{}) (if (seq? x) x '()) (if (record? x) x nil) (if (array? x) x #js [])]) (f nil)"]
   ["narrow-not" "(defn f [x] (if (not (string? x)) 0 x)) (f \"a\")"]
   ["narrow-and" "(defn f [x] (if (and (some? x) (number? x)) x 0)) (f 1)"]
   ["narrow-or" "(defn f [x] (if (or (nil? x) (string? x)) \"\" x)) (f 1)"]
   ["narrow-alias" "(defn f [x] (let* [ok (string? x)] (if ok x 0))) (f \"a\")"]
   ["narrow-truthy-local" "(defn f [x] (if x x 0)) (f 1)"]

   ;; Control flow, try/catch, case, loop/recur
   ["cf-loop-recur" "(loop* [i 0 acc 0] (if (< i 5) (recur (+ i 1) (+ acc i)) acc))"]
   ["cf-try-catch" "(try (throw \"e\") (catch :default e 1) (finally 2))"]
   ["cf-case" "(case 1 1 \"a\" 2 :b nil)"]
   ["cf-if-const-true" "(if 1 2 \"no\")"]
   ["cf-defonce" "(defonce x 1) x"]
   ["cf-declare-then-def" "(declare y) (def y 42) y"]
   ["cf-declare-only" "(declare z) z"]

   ;; Protocols, deftype, defrecord, reify, extend-type
   ["proto-closed-type" "(defprotocol P (m [this x])) (deftype T [a] P (m [this x] (+ a x))) (def t (->T 1)) (m t 2)"]
   ["proto-defrecord-lkp" "(defrecord R [a b]) (def r (map->R {:a 1 :b 2})) (:a r)"]
   ["proto-reify" "(defprotocol P (m [this])) (let* [o (reify P (m [this] 9))] (m o))"]
   ["proto-extend-native" "(defprotocol P (m [this])) (extend-type string P (m [this] (count this))) (m \"hi\")"]
   ["proto-extend-core-own" "(deftype Box [v] ILookup (-lookup [this k] v) (-lookup [this k nf] nf)) (def b (->Box 5)) (get b :x)"]
   ["proto-extend-core-native" "(extend-type string IEquiv (-equiv [this o] false)) (= \"a\" \"b\")"]
   ["proto-extend-iequiv-type" "(deftype Eq [x] IEquiv (-equiv [this o] true)) (->Eq 1)"]
   ["proto-extend-ireduce" "(deftype Red [] IReduce (-reduce [this f] (f 1 2)) (-reduce [this f init] (f init 1))) (->Red)"]
   ["proto-extend-with-meta" "(deftype Wm [m] IWithMeta (-with-meta [this nm] (->Wm nm))) (->Wm nil)"]
   ["proto-extend-ivec" "(deftype V [] IVector (-assoc-n [this n v] this)) (->V)"]
   ["proto-extend-iset" "(deftype S [] ISet (-disjoin [this v] this)) (->S)"]
   ["proto-extend-imapentry" "(deftype ME [] IMapEntry (-key [this] 1) (-val [this] 2)) (->ME)"]
   ["proto-extend-itransient" "(deftype Tr [] ITransientCollection (-conj! [this v] this) (-persistent! [this] nil)) (->Tr)"]
   ["proto-satisfies-instanceof" "(defprotocol P (m [this])) (deftype T [] P (m [this] 1)) (defn f [x] [(if (satisfies? P x) x nil) (if (instance? T x) x nil)]) (f (->T))"]
   ["proto-via-meta" "(defprotocol ^:extend-via-metadata PM (pm [this])) (pm {})"]
   ["proto-slot-open" "(defprotocol P (m [this])) (deftype T [] P (m [this] 1)) (def s \"cljs$user$P$m$arity$1\") (m (->T))"]
   ["proto-inherits-flag" "(defprotocol P (m [this])) (deftype T [] P (m [this] 1)) (def q (.-prototype js/Object)) (m (->T))"]

   ;; ProgramFacts flags: replaced, assoc-in, cond-edit, vary-meta, var, js*
   ["facts-replaced-core" "(set! + (fn* [a b] 0)) (+ 1 2)"]
   ["facts-assoc-in" "(assoc-in {:a {:b 1}} [:a :b] 2)"]
   ["facts-nested-assoc" "(assoc (assoc {} :a 1) :b 2)"]
   ["facts-cond-edit" "(let* [m {:a 1}] (if true (assoc m :b 2) m))"]
   ["facts-vary-meta" "(vary-meta [1] assoc :a 1)"]
   ["facts-dyn-eval" "(js* \"eval('1')\")"]
   ["facts-js-template-core-slot" "(js* \"o.cljs$core$IEquiv$_equiv$arity$2$LKEY\")"]
   ["facts-core-method-write" "(set! (.-cljs$core$IMeta$_meta$arity$1 (js-obj)) (fn* [x] nil))"]
   ["facts-var-proto-ext" "(def v 1) (extend-type object IDeref (-deref [this] nil)) (var v)"]
   ["facts-object-proto-prop" "(def v 1) (.-prototype js/Object) (var v)"]
   ["facts-with-out-str" "(with-out-str (println 1))"]
   ["facts-chunk-ops" "(chunk-first [1 2 3])"]
   ["facts-eduction" "(eduction (map inc) [1 2 3])"]
   ["facts-dynamic-global" "(def ^:dynamic *d* 1) *d*"]
   ["facts-binding-global" "(def ^:dynamic *d* 1) (binding [*d* 2] *d*)"]
   ["facts-js-method-call" "(.eval js/globalThis \"1\")"]])

(defn discover-standalone-fixtures []
  (let [root (fs/path repo-root "tests" "fixtures")
        files (->> (fs/glob root "**/*.{cljs,cljc}")
                   (map str)
                   sort)]
    (reduce (fn [acc path]
              (let [src (slurp path)]
                (cond
                  (re-find #"(?m)^\s*\(ns[\s\n]" src) (update acc :excluded-ns inc)
                  (re-find #"\(defmacro\b" src) (update acc :excluded-defmacro inc)
                  :else (update acc :files conj (str (fs/relativize repo-root path))))))
            {:excluded-ns 0 :excluded-defmacro 0 :files []}
            files)))

(defn main []
  (let [hex-in (str/join "\n" (map (fn [[lbl src]] (str lbl "\t" (to-hex src))) corpus))
        d1 (run-pair (format "stage4a corpus (%d cases)" (count corpus))
                     ["dump-hex"]
                     ["stage4a-dump-hex"]
                     hex-in)
        disc (discover-standalone-fixtures)
        files (:files disc)
        _ (println (format "Fixture filter: %d total, %d excluded_ns, %d excluded_defmacro, %d included"
                           (+ (:excluded-ns disc) (:excluded-defmacro disc) (count files))
                           (:excluded-ns disc) (:excluded-defmacro disc) (count files)))
        files-in (str/join "\n" files)
        d2 (run-pair (format "standalone fixtures (%d files)" (count files))
                     ["dump-files"]
                     ["stage4a-dump-files"]
                     files-in)
        total-diffs (+ d1 d2)]
    (when (zero? total-diffs)
      (println "\n--- Benchmark (ProgramFacts + closed_functions + Inference, 119+ standalone files) ---")
      (let [rb (proc/process [rust-bin "bench-stage4a"] {:in files-in :out :string :err :string :dir repo-root})
            bb (proc/process [blood-bin "stage4a-bench"] {:in files-in :out :string :err :string :dir repo-root})
            rres @rb
            bres @bb]
        (when (not= 0 (:exit rres))
          (println "RUST BENCH FAILED:" (:err rres)) (System/exit 1))
        (when (not= 0 (:exit bres))
          (println "BLOOD BENCH FAILED:" (:err bres)) (System/exit 1))
        (print (:out rres))
        (print (:out bres))
        (let [rc (second (re-find #"checksum=(\d+)" (:out rres)))
              bc (second (re-find #"checksum=(\d+)" (:out bres)))]
          (when (not= rc bc)
            (println (format "CHECKSUM MISMATCH: rust=%s blood=%s" rc bc))
            (System/exit 1)))))
    (if (zero? total-diffs)
      (do (println "\nALL STAGE 4A ORACLE CHECKS PASSED (0 diffs)!") (System/exit 0))
      (do (println (format "\nSTAGE 4A ORACLE FAILED (%d diffs)" total-diffs)) (System/exit 1)))))

(main)
