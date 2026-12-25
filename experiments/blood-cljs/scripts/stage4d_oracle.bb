#!/usr/bin/env bb
(require '[babashka.process :as proc]
         '[babashka.fs :as fs]
         '[clojure.string :as str])

(def repo-root (str (fs/absolutize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-bin (str (fs/path repo-root "experiments" "blood-cljs" "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage4d_oracle")))

(defn to-hex [^String s]
  (let [bytes (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bytes)))]
    (dotimes [i (alength bytes)]
      (.append sb (format "%02x" (bit-and (aget bytes i) 0xff))))
    (.toString sb)))

(defn split-sections [text]
  (let [lines (str/split-lines text)]
    (loop [ls lines cur-header nil cur-lines [] acc []]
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
  [;; cond_edit_fusion
   ["ce-basic-owned" "(fn [x c] (cond-> {:a x} c (assoc :b 1) c (dissoc :a) c (update :b inc)))"]
   ["ce-array-map-owned" "(fn [x c] (cond-> (array-map :a x) c (assoc :b 1) (not c) (assoc :c 2)))"]
   ["ce-nil-base" "(fn [c] (cond-> nil c (assoc :a 1) c (assoc :b 2)))"]
   ["ce-param-rejected" "(fn [m c] (cond-> m c (assoc :a 1) c (assoc :b 2)))"]
   ["ce-pooled-empty-rejected" "(fn [c] (cond-> {} c (assoc :a 1) c (assoc :b 2)))"]
   ["ce-pooled-const-rejected" "(fn [c] (cond-> {:a 1} c (assoc :b 2) c (assoc :c 3)))"]
   ["ce-single-edit-ignored" "(fn [x c] (cond-> {:a x} c (assoc :b 1)))"]
   ["ce-negated-if" "(fn [x c] (let [m0 {:a x} m1 (if c m0 (assoc m0 :b 1))] (if c (dissoc m1 :a) m1)))"]
   ["ce-replaced-assoc" "(def assoc (fn [m k v] m)) (fn [x c] (cond-> {:a x} c (assoc :b 1) c (assoc :c 2)))"]
   ["ce-replaced-get" "(def get (fn [m k] nil)) (fn [x c] (cond-> {:a x} c (update :a inc) c (assoc :b 1)))"]
   ["ce-replaced-array-map" "(def array-map (fn [& args] nil)) (fn [x c] (cond-> (array-map :a x) c (assoc :b 1) c (assoc :c 2)))"]
   ["ce-non-scalar-key" "(fn [x k c] (cond-> {:a x} c (assoc k 1) c (assoc :b 2)))"]
   ["ce-captured-tail" "(fn [x c] (let [m0 {:a x} m1 (if c (assoc m0 :b 1) m0) f (fn [] m1)] [(f) (if c (assoc m1 :c 2) m1)]))"]
   ["ce-update-extra-args" "(fn [x c] (cond-> {:a x} c (update :a + 1 2) c (update :b (fn [v a b c] (+ (or v 0) a b c)) 1 2 3)))"]
   ["ce-update-too-many-args" "(fn [x c] (cond-> {:a x} c (update :a + 1 2 3 4 5) c (assoc :b 1)))"]
   ["ce-alias-chain" "(fn [x c] (let [a (array-map :k x) b a] (cond-> b c (assoc :b 1) c (dissoc :k))))"]
   ["ce-nested-edits-in-branch" "(fn [x c] (cond-> {:a x} c (-> (assoc :b 1) (assoc :c 2))))"]
   ["ce-redef-equiv-by-name" "(extend-protocol IEquiv default (-equiv [a b] false)) (fn [x c] (cond-> {:a x} c (assoc :b 1) c (assoc :c 2)))"]
   ["ce-eval-present" "(fn [x c] (do (eval '(+ 1 2)) (cond-> {:a x} c (assoc :b 1) c (assoc :c 2))))"]
   ["ce-mutated-field-local" "(deftype Box [^:mutable m] Object (go [_ c] (cond-> m c (assoc :a 1) c (assoc :b 2))))"]
   ["ce-let-all3" "(fn [x c1 c2 c3] (let [m0 {:a x} m1 (if c1 (assoc m0 :b 1) m0) m2 (if c2 (dissoc m1 :a) m1) m3 (if c3 (update m2 :b inc) m2)] m3))"]
   ["ce-let-update-args" "(fn [x c1 c2] (let [m0 (array-map :a x) m1 (if c1 (update m0 :a + 1 2) m0) m2 (if c2 (assoc m1 :b 3) m1)] m2))"]
   ["ce-let-negated-if" "(fn [x c1 c2] (let [m0 (array-map :a x) m1 (if c1 m0 (assoc m0 :b 1)) m2 (if c2 m1 (dissoc m1 :a))] m2))"]
   ["ce-let-nested-branch" "(fn [x c1 c2] (let [m0 (array-map :a x) m1 (if c1 (assoc (assoc m0 :b 1) :c 2) m0) m2 (if c2 (update m1 :b inc) m1)] m2))"]

   ;; mixed_edit_fusion
   ["me-basic-mixed" "(fn [x] (-> {:a x :b 2} (assoc :b 3) (dissoc :a) (update :b inc)))"]
   ["me-nil-start" "(fn [x] (-> nil (assoc :a x) (assoc :a 2) (dissoc :a)))"]
   ["me-nil-dissoc" "(fn [] (-> nil (dissoc :a) (dissoc :b)))"]
   ["me-nil-update-assoc" "(fn [x] (-> nil (update :a (fn [v] x)) (assoc :b 1)))"]
   ["me-repeated-update-3" "(fn [x] (-> {:a x} (update :a inc) (update :a inc) (update :a inc)))"]
   ["me-repeated-update-2" "(fn [x] (-> {:a x :b 2} (update :b dec) (update :b dec)))"]
   ["me-repeated-update-noncore" "(fn [x f] (-> {:a x} (update :a f) (update :a f)))"]
   ["me-let-chain-absorb-body" "(fn [x] (let [m1 (assoc {:a x} :b 1) m2 (dissoc m1 :a)] (assoc m2 :c 2)))"]
   ["me-let-chain-nonadjacent-pure" "(fn [x] (let [m0 {:a x} y 10 m1 (dissoc m0 :a)] (assoc m1 :b y)))"]
   ["me-let-chain-nonadjacent-impure" "(fn [x f] (let [m0 {:a (f x)} y (f 1) m1 (dissoc m0 :a)] (assoc m1 :b y)))"]
   ["me-distinct-assoc-skipped" "(fn [x] (-> {:a x} (assoc :b 1) (assoc :c 2)))"]
   ["me-overwrite-assoc" "(fn [x] (-> {:a x} (assoc :b 1) (assoc :b 2)))"]
   ["me-array-map-base" "(fn [x] (-> (array-map :a x :b 1) (dissoc :a) (assoc :c 2)))"]
   ["me-with-meta-base" "(fn [x m] (-> (with-meta {:a x} m) (assoc :a 2) (dissoc :a)))"]
   ["me-reader-meta-base" "(fn [x] (-> ^:tag {:a x} (assoc :a 2) (update :a inc)))"]
   ["me-promote-over-8" "(fn [x] (-> {:a x :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8} (assoc :i 9) (dissoc :a)))"]
   ["me-update-4-extra-apply" "(fn [x] (-> {:a x :b 1} (update :a + 1 2 3 4) (dissoc :b)))"]
   ["me-update-impure-args" "(fn [x f g] (-> {:a x :b 1} (update :a f (g 1) (g 2)) (dissoc :b)))"]
   ["me-empty-result" "(fn [x] (-> {:a x} (dissoc :a) (dissoc :b)))"]
   ["me-dynamic-tail" "(fn [x k] (-> {:a x :b 1} (dissoc :a) (assoc :c 2) (assoc k 3)))"]
   ["me-duplicate-const-pool" "(fn [] [(-> {:a 1} (assoc :a 2) (dissoc :a)) (-> {:a 1} (assoc :a 2) (dissoc :a))])"]
   ["me-empty-map-rejected" "(fn [] (-> {} (assoc :a 1) (dissoc :a)))"]
   ["me-nan-neg-zero-keys" "(fn [x] (-> {:a x} (assoc -0.0 1) (dissoc -0.0)))"]
   ["me-slash-kw-key" "(fn [x] (-> {:a x} (assoc :/ 1) (dissoc :/)))"]
   ["me-numeric-loop-pure" "(fn [x] (loop [i 0 acc {:a x}] (if (< i 5) (recur (inc i) (-> acc (assoc :b i) (dissoc :c))) acc)))"]
   ["me-all-const-fresh" "(fn [] (-> {:z 1 :y 2} (assoc :z 3) (assoc :y 4)))"]

   ;; assoc_in_fusion
   ["ai-basic-2" "(fn [x y] (-> {:a {:b x :c y}} (assoc-in [:a :b] 1) (assoc-in [:a :c] 2)))"]
   ["ai-basic-3-deep" "(fn [x] (-> {:a {:b {:c x :d 1} :e 2}} (assoc-in [:a :b :c] 10) (assoc-in [:a :b :d] 20)))"]
   ["ai-multi-branch-shared" "(fn [x] (-> {:a {:b {:c x :d 1} :e {:f 2 :g 3}}} (assoc-in [:a :b :c] 10) (assoc-in [:a :e :f] 20)))"]
   ["ai-direct-leaf-and-subtree" "(fn [x] (-> {:a {:b 1 :c {:d x}}} (assoc-in [:a :b] 2) (assoc-in [:a :c :d] 3)))"]
   ["ai-nil-root" "(fn [x y] (-> nil (assoc-in [:a :b] x) (assoc-in [:a :c] y)))"]
   ["ai-nil-root-wide" "(fn [] (-> nil (assoc-in [:a :b] 1) (assoc-in [:a :c] 2) (assoc-in [:a :d] 3) (assoc-in [:a :e] 4) (assoc-in [:a :f] 5) (assoc-in [:a :g] 6) (assoc-in [:a :h] 7) (assoc-in [:a :i] 8) (assoc-in [:a :j] 9)))"]
   ["ai-let-chain" "(fn [x] (let [m1 (assoc-in {:a {:b x :c 1}} [:a :b] 2) m2 (assoc-in m1 [:a :c] 3)] m2))"]
   ["ai-let-chain-alias" "(fn [x] (let [m0 {:a {:b x :c 1}} m1 (assoc-in m0 [:a :b] 2) a m1 m2 (assoc-in a [:a :c] 3)] m2))"]
   ["ai-let-chain-pure-intervening" "(fn [x] (let [m0 (array-map :a (array-map :b x :c 1)) m1 (assoc-in m0 [:a :b] 2) k (+ 1 2) m2 (assoc-in m1 [:a :c] k)] m2))"]
   ["ai-let-chain-impure-pooled-rejected" "(fn [x f] (let [m0 {:a {:b 1 :c 2}} m1 (assoc-in m0 [:a :b] 10) y (f x) m2 (assoc-in m1 [:a :c] y)] m2))"]
   ["ai-let-chain-impure-unpooled-ok" "(fn [x f] (let [m0 (array-map :a (array-map :b x :c 1)) m1 (assoc-in m0 [:a :b] 10) y (f x) m2 (assoc-in m1 [:a :c] y)] m2))"]
   ["ai-cond-single-lp" "(fn [x t] (cond-> (array-map :a (array-map :b x :c 1)) t (assoc-in [:a :b] 2) true (assoc-in [:a :c] 3)))"]
   ["ai-cond-both-cond" "(fn [x t1 t2] (cond-> (array-map :a (array-map :b x :c 1)) t1 (assoc-in [:a :b] 2) t2 (assoc-in [:a :c] 3)))"]
   ["ai-cond-negated" "(fn [x t] (let [m0 (array-map :a (array-map :b x :c 1)) m1 (if t m0 (assoc-in m0 [:a :b] 2))] (assoc-in m1 [:a :c] 3)))"]
   ["ai-cond-multi-branch" "(fn [x t1 t2] (cond-> (array-map :a (array-map :b x :c 1) :d (array-map :e 2)) t1 (assoc-in [:a :b] 10) t2 (assoc-in [:d :e] 20)))"]
   ["ai-cond-pooled-rejected" "(fn [t] (cond-> {:a {:b 1 :c 2}} t (assoc-in [:a :b] 10) true (assoc-in [:a :c] 20)))"]
   ["ai-cond-two-new-keys-rejected" "(fn [t1 t2] (cond-> (array-map :a (array-map :x 1)) t1 (assoc-in [:b :y] 2) t2 (assoc-in [:c :z] 3)))"]
   ["ai-repeated-leaf" "(fn [x] (-> {:a {:b x :c 1}} (assoc-in [:a :b] 2) (assoc-in [:a :b] 3)))"]
   ["ai-prefix-conflict-split" "(fn [x] (-> {:a {:b {:c x} :d 1}} (assoc-in [:a :b :c] 2) (assoc-in [:a :b] 3) (assoc-in [:a :d] 4)))"]
   ["ai-dynamic-path-split" "(fn [x p] (-> {:a {:b x :c 1}} (assoc-in [:a :b] 2) (assoc-in [:a :c] 3) (assoc-in p 4)))"]
   ["ai-list-path" "(fn [x] (-> {:a {:b x :c 1}} (assoc-in '(:a :b) 2) (assoc-in '(:a :c) 3)))"]
   ["ai-unshared-suffix" "(fn [x] (-> {:a {:b {:c {:d x}} :e 1}} (assoc-in [:a :b :c :d] 2) (assoc-in [:a :e] 3)))"]
   ["ai-unknown-base-rejected" "(fn [m] (-> m (assoc-in [:a :b] 1) (assoc-in [:a :c] 2)))"]
   ["ai-wide-9-children" "(fn [x] (-> {:a x} (assoc-in [:a :k1] 1) (assoc-in [:a :k2] 2) (assoc-in [:a :k3] 3) (assoc-in [:a :k4] 4) (assoc-in [:a :k5] 5) (assoc-in [:a :k6] 6) (assoc-in [:a :k7] 7) (assoc-in [:a :k8] 8) (assoc-in [:a :k9] 9)))"]
   ["ai-with-meta-base" "(fn [x meta] (-> (with-meta {:a {:b x :c 1}} meta) (assoc-in [:a :b] 2) (assoc-in [:a :c] 3)))"]
   ["ai-replaced-identical" "(def identical? (fn [a b] false)) (fn [x t] (cond-> (array-map :a (array-map :b x :c 1)) t (assoc-in [:a :b] 2) true (assoc-in [:a :c] 3)))"]
   ["ai-scalar-mix-keys" "(fn [x] (-> {:a {:b x}} (assoc-in [:a \"s\"] 1) (assoc-in [:a 42] 2) (assoc-in [:a true] 3) (assoc-in [:a nil] 4)))"]
   ["ai-dup-map-rejected" "(fn [] [(-> {:a {:b 1}} (assoc-in [:a :b] 2) (assoc-in [:a :c] 3)) {:a {:b 1}}])"]
   ["ai-cond-direct-leaf" "(fn [x t] (cond-> (array-map :a x :b 1) t (assoc-in [:a] 2) true (assoc-in [:b] 3)))"]
   ["ai-cond-let-single-lp" "(fn [x t1 t2] (let [m0 (array-map :a (array-map :b x :c 1)) m1 (if t1 (assoc-in m0 [:a :b] 2) m0) m2 (if t2 (assoc-in m1 [:a :c] 3) m1)] m2))"]
   ["ai-cond-let-mixed-uncond" "(fn [x t] (let [m0 (array-map :a (array-map :b x :c 1)) m1 (if t (assoc-in m0 [:a :b] 2) m0) m2 (assoc-in m1 [:a :c] 3)] m2))"]
   ["ai-cond-let-negated" "(fn [x t1 t2] (let [m0 (array-map :a (array-map :b x :c 1)) m1 (if t1 m0 (assoc-in m0 [:a :b] 2)) m2 (if t2 m1 (assoc-in m1 [:a :c] 3))] m2))"]
   ["ai-cond-let-multi-branch" "(fn [x t1 t2] (let [m0 (array-map :a (array-map :b x :c 1 :d (array-map :e 2))) m1 (if t1 (assoc-in m0 [:a :b] 10) m0) m2 (if t2 (assoc-in m1 [:a :d :e] 20) m1)] m2))"]
   ["ai-cond-let-direct-leaf" "(fn [x t1 t2] (let [m0 (array-map :a (array-map :b x :c (array-map :d 1))) m1 (if t1 (assoc-in m0 [:a :b] 10) m0) m2 (if t2 (assoc-in m1 [:a :c :d] 20) m1)] m2))"]
   ["ai-cond-let-unshared-suffix" "(fn [x t1 t2] (let [m0 (array-map :a (array-map :b (array-map :c (array-map :d x)) :e 1)) m1 (if t1 (assoc-in m0 [:a :b :c :d] 2) m0) m2 (if t2 (assoc-in m1 [:a :e] 3) m1)] m2))"]
   ["ai-cond-let-multi-step-site" "(fn [x t1 t2] (let [m0 (array-map :a (array-map :b x :c 1 :d 2)) m1 (if t1 (assoc-in (assoc-in m0 [:a :b] 10) [:a :c] 20) m0) m2 (if t2 (assoc-in m1 [:a :d] 30) m1)] m2))"]

   ;; edit_analysis & keyword_assocs
   ["ea-kw-assocs-basic" "(fn [x] (assoc (assoc {:a x} :b 1) :c 2))"]
   ["ea-kw-assocs-nil" "(fn [x] (assoc (assoc nil :a x) :b 1))"]
   ["ea-kw-assocs-hash-map" "(fn [x] (assoc (assoc (hash-map :a x) :b 1) :c 2))"]
   ["ea-kw-assocs-array-map" "(fn [x] (assoc (assoc (array-map :a x) :b 1) :c 2))"]
   ["ea-kw-assocs-dup-key" "(fn [x] (assoc (assoc {:a x} :b 1) :b 2))"]
   ["ea-kw-assocs-non-kw" "(fn [x] (assoc (assoc {:a x} \"b\" 1) :c 2))"]
   ["ea-kw-assocs-promote-obj" "(fn [x o] (assoc (assoc {:a o :b 1 :c 2 :d 3 :e 4 :f 5 :g 6 :h 7} :i 8) :j 9))"]
   ["ea-kw-assocs-promote-kw-collision" "(fn [o] (assoc (assoc {:a o :b 1 :c 2 :d 3 :e 4 :f 5 :g 6 :h 7} :a 8) :j 9))"]
   ["ea-kw-assocs-pinned-local" "(fn [x] (do js/arguments (assoc (assoc {:a 1} :b x) :c 2)))"]
   ["ea-origins-all" "(fn [x] [(assoc nil :a 1) (assoc {:a x} :b 1) (assoc (array-map :a x) :b 1) (assoc (hash-map :a x) :b 1) (conj [x] 1) (conj #{x} 1) (disj #{x} 1) (dissoc {:a x} :a)])"]
   ["ea-alias-chain" "(fn [x] (let [m0 {:a x} m1 m0 m2 (assoc m1 :b 1)] (assoc m2 :c 2)))"]
   ["ea-multiple-reads" "(fn [x] (let [m {:a x}] [(assoc m :b 1) m]))"]
   ["ea-stored-in-vec" "(fn [x] (let [m {:a x} v [m]] (assoc m :b 1)))"]
   ["ea-captured-in-fn" "(fn [x] (let [m {:a x} f (fn [] m)] [(f) (assoc m :b 1)]))"]
   ["ea-crosses-loop" "(fn [x] (let [m {:a x}] (loop [i 0 r m] (if (< i 2) (recur (inc i) (assoc r :b i)) r))))"]
   ["ea-try-boundary" "(fn [x] (let [m {:a x}] (try (assoc m :b 1) (catch :default _ m))))"]
   ["ea-needs-guard" "(fn [m] (assoc (if m {:a 1} {:b 2}) :c 3))"]
   ["ea-js-reflective-disables" "(fn [x] (let [p (.-prototype js/Object)] (assoc (assoc {:a x} :b 1) :c 2)))"]
   ["ea-js-template-disables" "(fn [x] (do (js* \"1\") (assoc (assoc {:a x} :b 1) :c 2)))"]
   ["ea-js-index-dynamic-disables" "(fn [x o k] (let [_ (aget o k)] (assoc (assoc {:a x} :b 1) :c 2)))"]
   ["ea-sorted-map-unknown" "(fn [x] (assoc (sorted-map :a x) :b 1))"]
   ["ea-reify-capture-effects" "(fn [x] (reify Object (foo [_] (assoc x :a 1))))"]
   ["ea-js-obj-store" "(fn [x] (let [m {:a x}] (js-obj \"m\" m)))"]
   ["ea-replaced-equal" "(def = (fn [a b] false)) (fn [x] (assoc (assoc {:a x} :b 1) :c 2))"]
   ["ea-replaced-hash" "(def hash (fn [x] 0)) (fn [x] (assoc (assoc {:a x} :b 1) :c 2))"]
   ["ea-update-in-unknown" "(fn [x] (update-in {:a {:b x}} [:a :b] inc))"]
   ["ea-delay-epoch-barrier" "(fn [x f] (let [m1 (assoc {:a x} :b 1) _ (f m1)] (assoc m1 :c 2)))"]
   ["ea-delay-pure-ok" "(fn [x] (let [m1 (assoc (assoc nil :a 1) :b 2)] (assoc m1 :c 3)))"]
   ["ea-vector-conj-unobserved" "(fn [x] (conj (conj [x] 1) 2))"]])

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
        d1 (run-pair (format "stage4d corpus (%d cases)" (count corpus))
                     ["dump-hex"]
                     ["stage4d-dump-hex"]
                     hex-in)
        disc (discover-standalone-fixtures)
        files (:files disc)
        _ (println (format "Fixture filter: %d total, %d excluded_ns, %d excluded_defmacro, %d included"
                           (+ (:excluded-ns disc) (:excluded-defmacro disc) (count files))
                           (:excluded-ns disc) (:excluded-defmacro disc) (count files)))
        files-in (str/join "\n" files)
        d2 (run-pair (format "standalone fixtures (%d files)" (count files))
                     ["dump-files"]
                     ["stage4d-dump-files"]
                     files-in)
        total-diffs (+ d1 d2)]
    (when (zero? total-diffs)
      (println "\n--- Benchmark (ProgramFacts + assoc_in_fusion + mixed_edit_fusion + closed_functions + Inference + EditAnalysis + keyword_assocs + cond_edit_fusion, 112 analyzable fixtures) ---")
      (let [rb (proc/process [rust-bin "bench-stage4d"] {:in files-in :out :string :err :string :dir repo-root})
            bb (proc/process [blood-bin "stage4d-bench"] {:in files-in :out :string :err :string :dir repo-root})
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
      (do (println "\nALL STAGE 4D ORACLE CHECKS PASSED (0 diffs)!") (System/exit 0))
      (do (println (format "\nSTAGE 4D ORACLE FAILED (%d diffs)" total-diffs)) (System/exit 1)))))

(main)
