#!/usr/bin/env bb
;; Doubling-size compile-time, analysis-time, and peak-memory scaling benchmark
;; for collection edit analysis (light-cljs-1265).
;;
;; Generates deterministic multi-namespace fixtures for seven shapes:
;;   1. nested-calls
;;   2. let-chains-unrelated-uses
;;   3. late-escapes
;;   4. repeated-keys
;;   5. shared-path-prefixes
;;   6. many-independent-chains
;;   7. large-no-match
;;
;; Measures cold (--no-cache), warm (cached, unchanged), and incremental
;; (cached, leaf-namespace edit) release builds with `--stats`, recording
;; wall time, analysis time, prepare-application time, peak RSS, noise
;; (IQR / min-max / MAD), and log-log scaling exponents across doubled sizes.
;;
;; Usage: bb benchmarks/edit-analysis/run.bb [options]

(ns edit-analysis.bench
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.edn :as edn]
            [clojure.pprint :as pprint]
            [clojure.string :as str])
  (:import [java.security MessageDigest]))

(def all-shapes
  [:nested-calls
   :let-chains-unrelated-uses
   :late-escapes
   :repeated-keys
   :shared-path-prefixes
   :many-independent-chains
   :large-no-match])

(def all-scenarios [:cold :warm :incremental])

(def usage
  (str/join
   "\n"
   ["Usage: bb benchmarks/edit-analysis/run.bb [options]"
    ""
    "Options:"
    "  --light BIN           light-cljs binary (default: target/release/light-cljs)"
    "  --baseline-bin BIN    Second binary for interleaved A/B comparison (A,B,B,A,...)"
    "  --compare FILE.edn    Compare this run against a saved baseline EDN file"
    "  --shapes LIST         Comma-separated shapes (default: all 7)"
    "  --sizes LIST          Comma-separated doubling sizes (default: 512,1024,2048,4096)"
    "  --runs N              Timed rounds per scenario (default: 5)"
    "  --scenarios LIST      Comma-separated: cold,warm,incremental (default: all 3)"
    "  --jobs N              Pass --jobs N to light-cljs (default: 1)"
    "  --out PREFIX          Write PREFIX.edn and PREFIX.md (default: benchmarks/edit-analysis/baseline)"
    "  --work-dir DIR        Keep generated fixtures in DIR (default: temp dir deleted on exit)"
    "  --help                Show this help"]))

;; ---------------------------------------------------------------------------
;; Statistics & noise-vs-regression classification
;; ---------------------------------------------------------------------------

(defn percentile
  "Linear-interpolated percentile p in [0, 1] over sorted non-empty vector v."
  [sorted-v p]
  (let [n (count sorted-v)]
    (if (= n 1)
      (double (first sorted-v))
      (let [pos (* p (dec n))
            lo (int (Math/floor pos))
            hi (int (Math/ceil pos))
            frac (- pos lo)]
        (+ (* (- 1.0 frac) (double (nth sorted-v lo)))
           (* frac (double (nth sorted-v hi))))))))

(defn summarize-samples [xs]
  (let [v (vec (sort (map double xs)))
        n (count v)
        med (percentile v 0.5)
        q1 (percentile v 0.25)
        q3 (percentile v 0.75)
        iqr (- q3 q1)
        abs-devs (vec (sort (map #(Math/abs (- % med)) v)))
        mad (percentile abs-devs 0.5)
        rel-iqr (if (pos? med) (/ iqr med) 0.0)]
    {:n n
     :median med
     :min (first v)
     :max (peek v)
     :q1 q1
     :q3 q3
     :iqr iqr
     :mad mad
     :rel-iqr rel-iqr
     :samples v}))

(defn log-log-slope
  "Least-squares slope of ln(y) against ln(x) for positive (x, y) pairs."
  [pairs]
  (let [valid (filter (fn [[x y]] (and (pos? x) (pos? y))) pairs)]
    (when (>= (count valid) 2)
      (let [lx (mapv #(Math/log (double (first %))) valid)
            ly (mapv #(Math/log (double (second %))) valid)
            n (double (count valid))
            mx (/ (reduce + lx) n)
            my (/ (reduce + ly) n)
            denom (reduce + (map #(let [d (- % mx)] (* d d)) lx))]
        (when (pos? denom)
          (/ (reduce + (map #(* (- %1 mx) (- %2 my)) lx ly)) denom))))))

(defn scaling-fit
  "Compute log-log exponent and consecutive doubling ratios for sorted [{:size :value}]."
  [points]
  (let [pts (vec (sort-by :size points))
        pairs (mapv (juxt :size :value) pts)
        slope (log-log-slope pairs)
        steps (vec (for [[a b] (partition 2 1 pts)
                         :when (and (pos? (:value a)) (pos? (:value b)))]
                     (let [s-ratio (/ (double (:size b)) (:size a))
                           v-ratio (/ (double (:value b)) (:value a))]
                       {:from (:size a)
                        :to (:size b)
                        :size-ratio s-ratio
                        :ratio v-ratio
                        :step-exponent (/ (Math/log v-ratio) (Math/log s-ratio))})))]
    {:exponent slope
     :steps steps}))

(defn mann-whitney-u
  "Compute Mann-Whitney U statistic (count of pairs with b > a, 0.5 for ties)."
  [a-xs b-xs]
  (reduce + 0.0
          (for [a a-xs b b-xs]
            (cond (> b a) 1.0
                  (= b a) 0.5
                  :else 0.0))))

(defn classify-diff
  "Distinguish timing/memory noise from systematic regression between baseline
  and candidate sample summaries for one metric.
  `opts`: {:rel-threshold 0.05 :abs-floor 3.0}
  When the baseline median is zero (for example, warm `prepare-ms`), relative
  percentage is undefined for non-zero deltas, so significance is judged by
  the absolute floor/noise band and distribution separation."
  [base-stat cand-stat {:keys [rel-threshold abs-floor]
                        :or {rel-threshold 0.05 abs-floor 3.0}}]
  (let [b-med (:median base-stat)
        c-med (:median cand-stat)
        delta (- c-med b-med)
        pct (cond
              (pos? b-med) (/ delta b-med)
              (zero? delta) 0.0
              :else nil)
        rel-up? (if (pos? b-med) (>= pct rel-threshold) true)
        rel-down? (if (pos? b-med) (<= pct (- rel-threshold)) true)
        combined-iqr (max (:iqr base-stat) (:iqr cand-stat))
        noise-band (max (double abs-floor) (* 2.0 combined-iqr))
        disjoint-up (> (:min cand-stat) (:max base-stat))
        disjoint-down (< (:max cand-stat) (:min base-stat))
        n-prod (* (count (:samples base-stat)) (count (:samples cand-stat)))
        u (when (pos? n-prod) (mann-whitney-u (:samples base-stat) (:samples cand-stat)))
        ;; For n1=n2=5 (n-prod=25), U >= 23 or U <= 2 is exact two-sided p < 0.05 (~0.032).
        ;; Generalize conservatively via >= 90% rank dominance when n >= 4.
        rank-separated-up (and u (>= (count (:samples base-stat)) 4)
                               (>= (count (:samples cand-stat)) 4)
                               (>= (/ u n-prod) 0.90))
        rank-separated-down (and u (>= (count (:samples base-stat)) 4)
                                 (>= (count (:samples cand-stat)) 4)
                                 (<= (/ u n-prod) 0.10))
        status (cond
                 (and (> delta noise-band) rel-up?
                      (or disjoint-up rank-separated-up))
                 :systematic-regression

                 (and (< delta (- noise-band)) rel-down?
                      (or disjoint-down rank-separated-down))
                 :systematic-improvement

                 (and (> delta abs-floor) rel-up?)
                 :possible-regression-noisy

                 (and (< delta (- abs-floor)) rel-down?)
                 :possible-improvement-noisy

                 :else :noise)]
    {:status status
     :baseline-median b-med
     :candidate-median c-med
     :delta delta
     :pct pct
     :noise-band noise-band
     :disjoint? (or disjoint-up disjoint-down)
     :mann-whitney-u u}))

;; ---------------------------------------------------------------------------
;; Deterministic fixture generators (all 7 shapes, multi-namespace projects)
;; ---------------------------------------------------------------------------

(defn- common-ns-source []
  (str "(ns bench.common)\n"
       "(def sink (atom 0))\n"
       "(defn opaque [x] (swap! sink + x))\n"
       "(defn dyn-key [x] (if (pos? x) :a :b))\n"
       "(defn dyn-path [x] [:root :sec :g0 (if (pos? x) :a :b)])\n"
       "(defn helper [a b] (if (> a b) (- a b) (+ a b)))\n"
       "(defn mix-num [a b] (+ (* a 3) (- b 1)))\n"
       "(defn seed-map [k] {:seed k :a 1 :b 2 :c 3 :d 4})\n"))

(defn- nested-calls-fn [fn-name n late-failure?]
  (let [max-depth 32
        full-blocks (quot n max-depth)
        rem-depth (rem n max-depth)
        block-depths (cond-> (vec (repeat full-blocks max-depth))
                       (pos? rem-depth) (conj rem-depth))
        blocks (count block-depths)
        sb (StringBuilder.)]
    (.append sb (str "(defn " fn-name " [base x]\n  (let [m0 base\n"))
    (loop [b 0, offset 0]
      (when (< b blocks)
        (let [depth (nth block-depths b)]
          (.append sb (str "        m" (inc b) " "))
          (dotimes [_ depth] (.append sb "(assoc "))
          (.append sb (str "m" b))
          (dotimes [j depth]
            (let [idx (+ offset j)]
              (if (and late-failure? (= (inc b) blocks) (= (inc j) depth))
                (.append sb (str " :k" idx " (c/opaque (+ x " idx ")))"))
                (.append sb (str " :k" idx " (+ x " idx "))")))))
          (.append sb "\n")
          (recur (inc b) (+ offset depth)))))
    (.append sb (str "        ] m" blocks "))\n"))
    (str sb)))

(defn- let-chains-unrelated-fn [fn-name n late-escape?]
  (let [sb (StringBuilder.)]
    (.append sb (str "(defn " fn-name " [base x]\n  (let [m0 base\n        u0 (+ x 1)\n"))
    (dotimes [i n]
      (.append sb (str "        m" (inc i) " (assoc m" i " :k" i " (+ u" i " " i "))\n"))
      (.append sb (str "        u" (inc i) " (+ u" i " " (inc (mod i 7)) ")\n")))
    (if late-escape?
      (.append sb (str "        ] [m1 m" n " u" n "]))\n"))
      (.append sb (str "        ] [m" n " u" n "]))\n")))
    (str sb)))

(defn- late-escapes-fn [fn-name n capture-closure?]
  (let [mid (quot n 2)
        sb (StringBuilder.)]
    (.append sb (str "(defn " fn-name " [base x]\n  (let [m0 base\n"))
    (dotimes [i n]
      (.append sb (str "        m" (inc i) " (assoc m" i " :k" i " (+ x " i "))\n")))
    (if capture-closure?
      (.append sb (str "        _ (reset! c/sink (fn [] (get m" mid " :k0)))\n        ] m" n "))\n"))
      (.append sb (str "        ] [m0 m" mid " m" n "]))\n")))
    (str sb)))

(defn- repeated-keys-fn [fn-name n late-dynamic?]
  (let [ks [":a" ":b" ":c" ":d"]
        sb (StringBuilder.)]
    (.append sb (str "(defn " fn-name " [base x]\n  (let [m0 base\n"))
    (dotimes [i n]
      (let [k (nth ks (mod i 4))]
        (cond
          (and late-dynamic? (= (inc i) n))
          (.append sb (str "        m" (inc i) " (assoc m" i " (c/dyn-key x) (+ x " i "))\n"))

          (= (mod i 5) 4)
          (.append sb (str "        m" (inc i) " (update m" i " " k " inc)\n"))

          (= (mod i 7) 6)
          (.append sb (str "        m" (inc i) " (dissoc m" i " " k ")\n"))

          :else
          (.append sb (str "        m" (inc i) " (assoc m" i " " k " (+ x " i "))\n")))))
    (.append sb (str "        ] m" n "))\n"))
    (str sb)))

(defn- shared-path-prefixes-fn [fn-name n late-dynamic?]
  (let [sb (StringBuilder.)]
    (.append sb (str "(defn " fn-name " [base x]\n  (let [m0 base\n"))
    (dotimes [i n]
      (let [grp (mod i 4)]
        (cond
          (and late-dynamic? (= (inc i) n))
          (.append sb (str "        m" (inc i) " (assoc-in m" i " (c/dyn-path x) (+ x " i "))\n"))

          (= (mod i 6) 5)
          (.append sb (str "        m" (inc i) " (update-in m" i " [:root :sec :g" grp " :leaf" (quot i 2) "] (fnil inc 0))\n"))

          :else
          (.append sb (str "        m" (inc i) " (assoc-in m" i " [:root :sec :g" grp " :sub :leaf" i "] (+ x " i "))\n")))))
    (.append sb (str "        ] m" n "))\n"))
    (str sb)))

(defn- many-independent-chains-fn [fn-name n late-failure?]
  (let [chains (max 4 (quot n 4))
        sb (StringBuilder.)]
    (.append sb (str "(defn " fn-name " [x]\n  (let [acc0 0\n"))
    (dotimes [c chains]
      (.append sb (str "        c" c "_0 {:seed " c "}\n"))
      (.append sb (str "        c" c "_1 (assoc c" c "_0 :a (+ x " c "))\n"))
      (.append sb (str "        c" c "_2 (assoc c" c "_1 :b (+ x " (inc c) "))\n"))
      (if late-failure?
        (do
          (.append sb (str "        c" c "_3 (assoc c" c "_2 :c (c/opaque " c "))\n"))
          (.append sb (str "        acc" (inc c) " (+ acc" c " (get c" c "_1 :a 0) (get c" c "_3 :c 0))\n")))
        (do
          (.append sb (str "        c" c "_3 (assoc c" c "_2 :c (+ x " (+ c 2) "))\n"))
          (.append sb (str "        c" c "_4 (dissoc c" c "_3 :b)\n"))
          (.append sb (str "        acc" (inc c) " (+ acc" c " (get c" c "_4 :a 0))\n")))))
    (.append sb (str "        ] acc" chains "))\n"))
    (str sb)))

(defn- large-no-match-fn [fn-name n _variant]
  (let [sb (StringBuilder.)]
    (.append sb (str "(defn " fn-name " [x y]\n  (let [v0 (+ x y)\n"))
    (dotimes [i n]
      (case (mod i 4)
        0 (.append sb (str "        v" (inc i) " (c/helper v" i " " (inc (mod i 13)) ")\n"))
        1 (.append sb (str "        v" (inc i) " (if (pos? v" i ") (+ v" i " 3) (- v" i " 1))\n"))
        2 (.append sb (str "        v" (inc i) " (c/mix-num v" i " " (inc (mod i 11)) ")\n"))
        3 (.append sb (str "        v" (inc i) " (count (str \"s\" v" i "))\n"))))
    (.append sb (str "        ] v" n "))\n"))
    (str sb)))

(defn generate-shape-sources
  "Return {:common :stable :workload :total-lines} CLJS source strings for `shape` at `size`."
  [shape size]
  (let [fn-gen (case shape
                 :nested-calls nested-calls-fn
                 :let-chains-unrelated-uses let-chains-unrelated-fn
                 :late-escapes late-escapes-fn
                 :repeated-keys repeated-keys-fn
                 :shared-path-prefixes shared-path-prefixes-fn
                 :many-independent-chains many-independent-chains-fn
                 :large-no-match large-no-match-fn
                 (throw (ex-info (str "Unknown shape: " shape) {:shape shape})))
        ;; Split evenly across stable (cached on incremental edits) and leaf workload
        ;; namespaces, including both success and late-failure variants so every
        ;; compile run stresses both paths.
        half (max 32 (quot size 2))
        call-expr (fn [sym]
                    (case shape
                      :many-independent-chains (str "[(" sym " 7) (" sym " 19)]")
                      :large-no-match (str "[(" sym " 5 9) (" sym " 13 -4)]")
                      (str "[(" sym " (c/seed-map 1) 7) (" sym " (c/seed-map 2) -3)]")))
        common (common-ns-source)
        stable (str "(ns bench.stable\n  (:require [bench.common :as c]))\n\n"
                    (fn-gen "stable-ok" half false) "\n"
                    (fn-gen "stable-late" half true) "\n"
                    "(defn run-stable []\n  ["
                    (call-expr "stable-ok") " " (call-expr "stable-late") "])\n")
        workload (str "(ns bench.workload\n  (:require [bench.common :as c]\n            [bench.stable :as s]))\n\n"
                      (fn-gen "leaf-ok" half false) "\n"
                      (fn-gen "leaf-late" half true) "\n"
                      "(defn main []\n  [(s/run-stable) "
                      (call-expr "leaf-ok") " " (call-expr "leaf-late") "])\n"
                      "(main)\n")
        count-lines (fn [s] (count (remove str/blank? (str/split-lines s))))]
    {:common common
     :stable stable
     :workload workload
     :nonblank-lines (+ (count-lines common) (count-lines stable) (count-lines workload))}))

(defn write-fixture-project! [dir shape size]
  (let [{:keys [common stable workload nonblank-lines]} (generate-shape-sources shape size)
        src-dir (fs/path dir "src" "bench")]
    (fs/create-dirs src-dir)
    (spit (str (fs/path src-dir "common.cljs")) common)
    (spit (str (fs/path src-dir "stable.cljs")) stable)
    (spit (str (fs/path src-dir "workload.cljs")) workload)
    {:dir (str dir)
     :src (str (fs/path dir "src"))
     :workload-file (str (fs/path src-dir "workload.cljs"))
     :workload-original workload
     :nonblank-lines nonblank-lines}))

;; ---------------------------------------------------------------------------
;; `--stats` parsing & build execution
;; ---------------------------------------------------------------------------

(defn parse-stats [stderr]
  (let [body (first (str/split (or (second (re-find #"(?s)light-cljs-stats [0-9]+\n(.*)" stderr)) "")
                               #"(?m)^\[" 2))
        counters (into {} (for [[_ k v] (re-seq #"(?m)^([a-z][a-z0-9.\-]*) (-?[0-9.]+)$" body)]
                            [k (parse-double v)]))]
    (when (empty? counters)
      (throw (ex-info "No light-cljs-stats found in stderr" {:stderr stderr})))
    (let [analysis-raw (+ (get counters "time.analysis-ms" 0.0)
                          (get counters "time.deferred-units-ms" 0.0))
          rss-bytes (get counters "memory.peak-rss-bytes" 0.0)]
      {:wall-ms (get counters "time.wall-ms" 0.0)
       :resolve-parse-ms (get counters "time.resolve-parse-ms" 0.0)
       :analysis-only-ms (get counters "time.analysis-ms" 0.0)
       :deferred-units-ms (get counters "time.deferred-units-ms" 0.0)
       :analysis-ms analysis-raw
       :prepare-ms (get counters "time.prepare-application-ms" 0.0)
       :emission-ms (get counters "time.emission-ms" 0.0)
       :write-ms (get counters "time.write-ms" 0.0)
       :peak-rss-bytes rss-bytes
       :peak-rss-mb (/ rss-bytes 1048576.0)
       :parsed-trees-peak-bytes (get counters "memory.parsed-trees.peak-bytes" 0.0)
       :cache-hits (long (get counters "cache.hits" 0.0))
       :cache-misses (long (get counters "cache.misses" 0.0))
       :output-reused (= 1 (long (get counters "cache.output.reused" 0.0)))})))

(defn load-avg-1m []
  (try
    (let [out (:out (process/sh "uptime"))]
      (some-> (re-find #"load averages?: ([0-9.]+)" out) second parse-double))
    (catch Exception _ nil)))

(defn run-build! [binary project-dir args]
  (let [load-before (load-avg-1m)
        t0 (System/nanoTime)
        res (apply process/sh {:dir project-dir} binary args)
        ext-ms (/ (- (System/nanoTime) t0) 1e6)]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "light-cljs failed: " (str/join " " args))
                      {:exit (:exit res) :err (:err res) :out (:out res)})))
    (assoc (parse-stats (:err res))
           :external-wall-ms ext-ms
           :load-1m load-before)))

(defn run-scenario-round! [binary proj scenario jobs round-idx tag]
  (let [out-dir (str (fs/path (:dir proj) (str "out-" (name scenario) "-" tag)))
        cache-dir (str (fs/path (:dir proj) (str "cache-" (name scenario) "-" tag)))
        base-args (cond-> ["release" "--entry" "bench.workload"
                           "--source-paths" (:src proj)
                           "--out-dir" out-dir
                           "--stats"]
                    (> jobs 1) (conj "--jobs" (str jobs)))]
    (case scenario
      :cold
      (run-build! binary (:dir proj) (conj base-args "--no-cache"))

      :warm
      (let [res (run-build! binary (:dir proj) (conj base-args "--cache-dir" cache-dir))]
        (when-not (and (:output-reused res) (zero? (:cache-misses res)))
          (throw (ex-info "Warm build did not reuse cached output" res)))
        res)

      :incremental
      (do
        (spit (:workload-file proj)
              (str (:workload-original proj)
                   "\n(defn inc-salt-" tag "-" round-idx " [] " round-idx ")\n"))
        (let [res (run-build! binary (:dir proj) (conj base-args "--cache-dir" cache-dir))]
          (when-not (and (pos? (:cache-hits res))
                         (= 1 (:cache-misses res))
                         (not (:output-reused res)))
            (throw (ex-info "Incremental build did not match expected 1-miss leaf rebuild"
                            {:round round-idx :res res})))
          res)))))

(defn warm-cache! [binary proj scenario jobs tag]
  (when (#{:warm :incremental} scenario)
    (let [out-dir (str (fs/path (:dir proj) (str "out-" (name scenario) "-" tag)))
          cache-dir (str (fs/path (:dir proj) (str "cache-" (name scenario) "-" tag)))
          args (cond-> ["release" "--entry" "bench.workload"
                        "--source-paths" (:src proj)
                        "--out-dir" out-dir
                        "--cache-dir" cache-dir
                        "--stats"]
                 (> jobs 1) (conj "--jobs" (str jobs)))]
      (spit (:workload-file proj) (:workload-original proj))
      (run-build! binary (:dir proj) args))))

(def tracked-metrics [:wall-ms :analysis-ms :prepare-ms :emission-ms :peak-rss-mb])

(defn aggregate-rounds [rounds]
  (into {:runs (count rounds)
         :load-min (when-let [ls (seq (keep :load-1m rounds))] (apply min ls))
         :load-max (when-let [ls (seq (keep :load-1m rounds))] (apply max ls))}
        (for [m tracked-metrics]
          [m (summarize-samples (map m rounds))])))

(defn sha256-file [path]
  (let [md (MessageDigest/getInstance "SHA-256")
        bytes (fs/read-all-bytes path)]
    (.update md bytes)
    (apply str (map #(format "%02x" (bit-and % 0xff)) (.digest md)))))

(defn capture-environment [repo binary baseline-bin opts]
  (let [sh-trim (fn [& cmd]
                  (try (str/trim (:out (apply process/sh {:dir (str repo)} cmd)))
                       (catch Exception _ "unknown")))]
    {:date (str (java.time.LocalDate/now))
     :os (str (System/getProperty "os.name") " " (System/getProperty "os.version"))
     :arch (System/getProperty "os.arch")
     :cpus (.availableProcessors (Runtime/getRuntime))
     :hardware (sh-trim "sysctl" "-n" "machdep.cpu.brand_string")
     :model (sh-trim "sysctl" "-n" "hw.model")
     :mem-gib (try (let [b (parse-long (sh-trim "sysctl" "-n" "hw.memsize"))]
                     (when b (Math/round (/ (double b) 1073741824.0))))
                   (catch Exception _ nil))
     :git-commit (sh-trim "git" "rev-parse" "--short=12" "HEAD")
     :binary-path (str binary)
     :binary-sha256 (subs (sha256-file binary) 0 16)
     :baseline-binary-path (when baseline-bin (str baseline-bin))
     :baseline-binary-sha256 (when baseline-bin (subs (sha256-file baseline-bin) 0 16))
     :babashka (sh-trim "bb" "--version")
     :options (select-keys opts [:shapes :sizes :runs :scenarios :jobs])}))

;; ---------------------------------------------------------------------------
;; Report rendering & comparison
;; ---------------------------------------------------------------------------

(defn fmt1 [x] (if x (format "%.1f" (double x)) "-"))
(defn fmt2 [x] (if x (format "%.2f" (double x)) "-"))
(defn fmt-pct [x] (if x (format "%+.1f%%" (* 100.0 (double x))) "-"))

(defn metric-unit [m]
  (case m
    :peak-rss-mb "MiB"
    "ms"))

(defn fmt-diff-magnitude [m d]
  (if (some? (:pct d))
    (fmt-pct (:pct d))
    (format "%+.1f %s" (double (:delta d)) (metric-unit m))))

(def compared-metrics
  [[:wall-ms 3.0]
   [:analysis-ms 2.0]
   [:prepare-ms 2.0]
   [:peak-rss-mb 2.0]])

(defn series-key [row]
  [(:shape row) (:size row) (:scenario row)])

(defn format-series-key [[shape size scenario]]
  (str (name shape) " N=" size " " (name scenario)))

(defn validate-baseline-coverage!
  "Verify that `candidate-keys` is non-empty and every [shape size scenario]
  key exists in `baseline-data`. Rejects missing and partial matches."
  [baseline-data candidate-keys]
  (let [cand-vec (vec candidate-keys)
        total (count cand-vec)]
    (when (zero? total)
      (throw (ex-info "Cannot compare against baseline: candidate has no series."
                      {:reason :empty-candidate
                       :total 0
                       :matched 0
                       :missing []})))
    (let [base-keys (into #{} (map series-key) (:results baseline-data))
          missing (vec (remove base-keys cand-vec))
          matched (- total (count missing))]
      (when (seq missing)
        (let [preview (str/join ", " (map format-series-key (take 5 missing)))
              extra (when (> (count missing) 5)
                      (str " (and " (- (count missing) 5) " more)"))
              reason (if (zero? matched)
                       :no-baseline-coverage
                       :partial-baseline-coverage)
              kind (if (zero? matched)
                     "No baseline coverage"
                     "Incomplete baseline coverage")]
          (throw (ex-info (format "%s: matched %d of %d candidate series; missing %d: %s%s"
                                  kind matched total (count missing) preview (or extra ""))
                          {:reason reason
                           :total total
                           :matched matched
                           :missing missing}))))
      {:total total :matched matched :missing []})))

(defn compute-fits [results]
  (vec
   (for [shape (distinct (map :shape results))
         scenario (distinct (map :scenario results))
         metric [:wall-ms :analysis-ms :prepare-ms :peak-rss-mb]
         :let [pts (->> results
                        (filter #(and (= (:shape %) shape) (= (:scenario %) scenario)))
                        (mapv (fn [r] {:size (:size r)
                                       :value (get-in r [:metrics metric :median])})))]
         :when (>= (count pts) 2)]
     (merge {:shape shape :scenario scenario :metric metric}
            (scaling-fit pts)))))

(defn compare-results [baseline-data candidate-data]
  (let [cand-results (:results candidate-data)
        _ (validate-baseline-coverage! baseline-data (map series-key cand-results))
        base-idx (into {} (map (fn [r] [(series-key r) r])
                               (:results baseline-data)))]
    (mapv (fn [cand]
            (let [k (series-key cand)
                  base (get base-idx k)]
              {:shape (:shape cand)
               :size (:size cand)
               :scenario (:scenario cand)
               :diffs (into {}
                            (for [[m floor] compared-metrics]
                              (let [b-stat (get-in base [:metrics m])
                                    c-stat (get-in cand [:metrics m])]
                                (when-not (and b-stat c-stat)
                                  (throw (ex-info (format "Missing metric %s for %s"
                                                          (name m) (format-series-key k))
                                                  {:reason :missing-metric
                                                   :series k
                                                   :metric m})))
                                [m (classify-diff b-stat c-stat
                                                  {:rel-threshold 0.05 :abs-floor floor})])))}))
          cand-results)))

(defn render-markdown [data comparison]
  (let [env (:environment data)
        sb (StringBuilder.)
        loads (keep #(get-in % [:metrics :load-min]) (:results data))
        loads-hi (keep #(get-in % [:metrics :load-max]) (:results data))]
    (.append sb "# Edit-analysis compile-time and scaling baseline\n\n")
    (.append sb (format "- Revision: `%s` (binary `%s`, SHA-256 `%s...`)\n"
                        (:git-commit env) (fs/file-name (:binary-path env)) (:binary-sha256 env)))
    (.append sb (format "- Machine: %s (%s), %s CPUs%s, %s (%s), %s, %s\n"
                        (:hardware env) (:model env) (:cpus env)
                        (if (:mem-gib env) (str ", " (:mem-gib env) " GiB") "")
                        (:os env) (:arch env) (:babashka env) (:date env)))
    (.append sb (format "- Flags: `--sizes %s --runs %d --jobs %d --scenarios %s`\n"
                        (str/join "," (get-in env [:options :sizes]))
                        (get-in env [:options :runs])
                        (get-in env [:options :jobs])
                        (str/join "," (map name (get-in env [:options :scenarios])))))
    (when (and (seq loads) (seq loads-hi))
      (.append sb (format "- 1-minute load average before builds: %.2f–%.2f\n"
                          (apply min loads) (apply max loads-hi))))
    (.append sb "\n## Cold, warm, and incremental measurements (medians and IQR)\n\n")
    (.append sb "| shape | size | lines | scenario | wall ms (IQR) | analysis ms (IQR) | prepare ms (IQR) | peak RSS MiB (IQR) |\n")
    (.append sb "| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: |\n")
    (doseq [r (sort-by (juxt :shape :scenario :size) (:results data))]
      (let [m (:metrics r)]
        (.append sb (format "| %s | %d | %d | %s | %s (%s) | %s (%s) | %s (%s) | %s (%s) |\n"
                            (name (:shape r)) (:size r) (:nonblank-lines r) (name (:scenario r))
                            (fmt1 (get-in m [:wall-ms :median])) (fmt1 (get-in m [:wall-ms :iqr]))
                            (fmt1 (get-in m [:analysis-ms :median])) (fmt1 (get-in m [:analysis-ms :iqr]))
                            (fmt1 (get-in m [:prepare-ms :median])) (fmt1 (get-in m [:prepare-ms :iqr]))
                            (fmt1 (get-in m [:peak-rss-mb :median])) (fmt1 (get-in m [:peak-rss-mb :iqr]))))))
    (.append sb "\n## Scaling exponents across doubled sizes (log-log slope; 1.0 = linear, 2.0 = quadratic)\n\n")
    (.append sb "| shape | scenario | wall exp | analysis exp | prepare exp | RSS exp | max prepare 2x ratio |\n")
    (.append sb "| --- | --- | ---: | ---: | ---: | ---: | ---: |\n")
    (let [fit-idx (into {} (map (fn [f] [[(:shape f) (:scenario f) (:metric f)] f]) (:fits data)))]
      (doseq [shape (distinct (map :shape (:results data)))
              scenario (distinct (map :scenario (:results data)))]
        (let [exp-of (fn [m] (get-in fit-idx [[shape scenario m] :exponent]))
              prep-steps (get-in fit-idx [[shape scenario :prepare-ms] :steps])
              max-prep-ratio (when (seq prep-steps) (apply max (map :ratio prep-steps)))]
          (.append sb (format "| %s | %s | %s | %s | %s | %s | %s |\n"
                              (name shape) (name scenario)
                              (fmt2 (exp-of :wall-ms))
                              (fmt2 (exp-of :analysis-ms))
                              (fmt2 (exp-of :prepare-ms))
                              (fmt2 (exp-of :peak-rss-mb))
                              (if max-prep-ratio (str (fmt2 max-prep-ratio) "x") "-"))))))
    (when (seq comparison)
      (.append sb "\n## Comparison against baseline (noise vs systematic regression)\n\n")
      (.append sb "| shape | size | scenario | wall | analysis | prepare | peak RSS |\n")
      (.append sb "| --- | ---: | --- | --- | --- | --- | --- |\n")
      (doseq [row comparison]
        (let [cell (fn [m]
                     (let [d (get-in row [:diffs m])]
                       (format "%s (%s)" (fmt-diff-magnitude m d) (name (:status d)))))]
          (.append sb (format "| %s | %d | %s | %s | %s | %s | %s |\n"
                              (name (:shape row)) (:size row) (name (:scenario row))
                              (cell :wall-ms) (cell :analysis-ms)
                              (cell :prepare-ms) (cell :peak-rss-mb))))))
    (.append sb "\n## Reproduction\n\n")
    (.append sb "```sh\n")
    (.append sb "cargo build --locked --release --bin light-cljs\n")
    (.append sb (format "bb benchmarks/edit-analysis/run.bb --sizes %s --runs %d --out benchmarks/edit-analysis/baseline\n"
                        (str/join "," (get-in env [:options :sizes]))
                        (get-in env [:options :runs])))
    (.append sb "# Compare a new candidate build against the recorded baseline:\n")
    (.append sb "bb benchmarks/edit-analysis/run.bb --compare benchmarks/edit-analysis/baseline.edn --out /tmp/edit-analysis-cand\n")
    (.append sb "# Interleaved A/B comparison on the same host (eliminates load/thermal drift):\n")
    (.append sb "bb benchmarks/edit-analysis/run.bb --baseline-bin /path/to/light-cljs-base --light target/release/light-cljs --out /tmp/edit-analysis-ab\n")
    (.append sb "# Deterministic zero-noise work-accounting guards (unit tests):\n")
    (.append sb "cargo test --locked --lib edit_analysis_work\n")
    (.append sb "```\n")
    (str sb)))

;; ---------------------------------------------------------------------------
;; CLI driver
;; ---------------------------------------------------------------------------

(defn parse-args [args]
  (loop [args args
         opts {:light nil
               :baseline-bin nil
               :compare nil
               :shapes all-shapes
               :sizes [512 1024 2048 4096]
               :runs 5
               :scenarios all-scenarios
               :jobs 1
               :out nil
               :work-dir nil
               :help false}]
    (if (empty? args)
      opts
      (let [[flag val & rest-args] args]
        (case flag
          "--help" (recur (rest args) (assoc opts :help true))
          "--light" (recur rest-args (assoc opts :light val))
          "--baseline-bin" (recur rest-args (assoc opts :baseline-bin val))
          "--compare" (recur rest-args (assoc opts :compare val))
          "--shapes" (recur rest-args (assoc opts :shapes (mapv keyword (str/split val #","))))
          "--sizes" (recur rest-args (assoc opts :sizes (mapv parse-long (str/split val #","))))
          "--runs" (recur rest-args (assoc opts :runs (max 1 (parse-long val))))
          "--scenarios" (recur rest-args (assoc opts :scenarios (mapv keyword (str/split val #","))))
          "--jobs" (recur rest-args (assoc opts :jobs (max 1 (parse-long val))))
          "--out" (recur rest-args (assoc opts :out val))
          "--work-dir" (recur rest-args (assoc opts :work-dir val))
          (throw (ex-info (str "Unknown flag: " flag) {:flag flag})))))))

(defn run-suite! [repo opts]
  (let [binary (fs/absolutize (or (:light opts) (fs/path repo "target/release/light-cljs")))
        baseline-bin (when (:baseline-bin opts) (fs/absolutize (:baseline-bin opts)))
        out-prefix (or (:out opts) (str (fs/path repo "benchmarks/edit-analysis/baseline")))
        temp? (nil? (:work-dir opts))]
    (when (and baseline-bin (:compare opts))
      (throw (ex-info "Cannot combine --baseline-bin and --compare"
                      {:baseline-bin (str baseline-bin) :compare (:compare opts)})))
    (let [compare-base-data
          (when (:compare opts)
            (when-not (fs/exists? (:compare opts))
              (throw (ex-info (str "Baseline EDN not found: " (:compare opts))
                              {:compare (:compare opts)})))
            (let [data (edn/read-string (slurp (:compare opts)))
                  expected-keys (for [shape (:shapes opts)
                                      size (:sizes opts)
                                      scenario (:scenarios opts)]
                                  [shape size scenario])]
              (validate-baseline-coverage! data expected-keys)
              data))]
      (when-not (fs/exists? binary)
        (throw (ex-info (str "Binary not found: " binary " (run `cargo build --locked --release --bin light-cljs`)")
                        {:binary (str binary)})))
      (when (and baseline-bin (not (fs/exists? baseline-bin)))
        (throw (ex-info (str "Baseline binary not found: " baseline-bin) {:baseline-bin (str baseline-bin)})))
      (let [work-root (if temp?
                        (fs/create-temp-dir {:prefix "light-cljs-edit-analysis-"})
                        (do (fs/create-dirs (:work-dir opts)) (fs/absolutize (:work-dir opts))))]
        (try
          ;; Untimed binary warmup so the first timed build does not include
          ;; one-time OS executable verification / dyld cold-start latency.
          (let [warm-proj (write-fixture-project! (fs/path work-root "_warmup") (first (:shapes opts)) 64)]
            (when baseline-bin
              (run-scenario-round! (str baseline-bin) warm-proj :cold (:jobs opts) 0 "warmbin"))
            (run-scenario-round! (str binary) warm-proj :cold (:jobs opts) 0 "warmbin"))
          (let [cand-results (atom [])
                base-results (atom [])]
            (doseq [shape (:shapes opts)
                    size (:sizes opts)]
              (let [proj-dir (fs/path work-root (str (name shape) "-" size))
                    proj (write-fixture-project! proj-dir shape size)]
                (doseq [scenario (:scenarios opts)]
                  (if baseline-bin
                    ;; Interleaved A/B rounds: round 0 -> A then B, round 1 -> B then A, ...
                    (do
                      (warm-cache! (str baseline-bin) proj scenario (:jobs opts) "base")
                      (warm-cache! (str binary) proj scenario (:jobs opts) "cand")
                      (let [b-rounds (atom [])
                            c-rounds (atom [])]
                        (dotimes [r (:runs opts)]
                          (let [order (if (even? r) [:base :cand] [:cand :base])]
                            (doseq [which order]
                              (if (= which :base)
                                (swap! b-rounds conj (run-scenario-round! (str baseline-bin) proj scenario (:jobs opts) r "base"))
                                (swap! c-rounds conj (run-scenario-round! (str binary) proj scenario (:jobs opts) r "cand"))))))
                        (spit (:workload-file proj) (:workload-original proj))
                        (swap! base-results conj {:shape shape :size size :scenario scenario
                                                  :nonblank-lines (:nonblank-lines proj)
                                                  :metrics (aggregate-rounds @b-rounds)})
                        (swap! cand-results conj {:shape shape :size size :scenario scenario
                                                  :nonblank-lines (:nonblank-lines proj)
                                                  :metrics (aggregate-rounds @c-rounds)})))
                    ;; Single-binary baseline/candidate run
                    (do
                      (warm-cache! (str binary) proj scenario (:jobs opts) "run")
                      (let [rounds (mapv #(run-scenario-round! (str binary) proj scenario (:jobs opts) % "run")
                                         (range (:runs opts)))]
                        (spit (:workload-file proj) (:workload-original proj))
                        (swap! cand-results conj {:shape shape :size size :scenario scenario
                                                  :nonblank-lines (:nonblank-lines proj)
                                                  :metrics (aggregate-rounds rounds)})))))))
            (let [env (capture-environment repo binary baseline-bin opts)
                  cand-data {:environment env
                             :results @cand-results
                             :fits (compute-fits @cand-results)}
                  base-data (cond
                              baseline-bin {:environment env
                                            :results @base-results
                                            :fits (compute-fits @base-results)}
                              compare-base-data compare-base-data
                              :else nil)
                  comparison (when base-data (compare-results base-data cand-data))
                  md (render-markdown cand-data comparison)
                  edn-path (str out-prefix ".edn")
                  md-path (str out-prefix ".md")]
              (fs/create-dirs (fs/parent edn-path))
              (spit edn-path (with-out-str (pprint/pprint (cond-> cand-data
                                                            comparison (assoc :comparison comparison)))))
              (spit md-path md)
              (println (format "Wrote %s and %s (%d series)" edn-path md-path (count @cand-results)))
              (when comparison
                (let [regressions (for [row comparison
                                        [m d] (:diffs row)
                                        :when (= (:status d) :systematic-regression)]
                                    [(:shape row) (:size row) (:scenario row) m d])]
                  (if (seq regressions)
                    (do
                      (println (format "SYSTEMATIC REGRESSIONS DETECTED (%d):" (count regressions)))
                      (doseq [[sh sz sc m d] regressions]
                        (println (format "  %s N=%d %s %s: %s -> %s (%s, noise-band=%s)"
                                         (name sh) sz (name sc) (name m)
                                         (fmt1 (:baseline-median d)) (fmt1 (:candidate-median d))
                                         (fmt-diff-magnitude m d) (fmt1 (:noise-band d))))))
                    (println "No systematic regressions detected against baseline."))))
              cand-data))
          (finally
            (when temp?
              (fs/delete-tree work-root))))))))

(when (= *file* (System/getProperty "babashka.file"))
  (let [opts (parse-args *command-line-args*)
        repo (fs/parent (fs/parent (fs/parent (fs/absolutize *file*))))]
    (if (:help opts)
      (println usage)
      (run-suite! repo opts))))
