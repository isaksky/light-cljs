#!/usr/bin/env bb
;; Fast self-tests for benchmarks/edit-analysis/run.bb:
;; fixture generation across all 7 shapes, --stats parsing, log-log scaling fit,
;; and noise-vs-systematic-regression classification.

(load-file (str (babashka.fs/path (babashka.fs/parent *file*) "run.bb")))

(ns edit-analysis.test
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.edn :as edn]
            [clojure.string :as str]
            [edit-analysis.bench :as b]))

(defn assert-eq [actual expected msg]
  (when-not (= actual expected)
    (throw (ex-info (str "ASSERT FAILED: " msg) {:actual actual :expected expected}))))

(defn assert-true [v msg]
  (when-not v
    (throw (ex-info (str "ASSERT FAILED: " msg) {:value v}))))

(defn assert-throws-ex-data [f msg]
  (let [caught (try
                 (f)
                 nil
                 (catch clojure.lang.ExceptionInfo e
                   {:message (ex-message e) :data (ex-data e)}))]
    (when-not caught
      (throw (ex-info (str "ASSERT FAILED (expected ExceptionInfo): " msg) {})))
    caught))

;; 1. All 7 shapes generate non-empty, doubling-size sources.
(doseq [shape b/all-shapes]
  (let [s1 (b/generate-shape-sources shape 64)
        s2 (b/generate-shape-sources shape 128)
        s3 (b/generate-shape-sources shape 256)]
    (assert-true (str/includes? (:workload s1) "(ns bench.workload") (str shape " workload ns"))
    (assert-true (str/includes? (:stable s1) "(ns bench.stable") (str shape " stable ns"))
    (assert-true (> (:nonblank-lines s2) (:nonblank-lines s1)) (str shape " grows 64->128"))
    (assert-true (> (:nonblank-lines s3) (:nonblank-lines s2)) (str shape " grows 128->256"))))

;; 2. --stats parser extracts all required fields.
(let [sample (str "light-cljs-stats 1\n"
                  "time.wall-ms 42.5\n"
                  "time.resolve-parse-ms 3.1\n"
                  "time.analysis-ms 12.0\n"
                  "time.deferred-units-ms 4.5\n"
                  "time.prepare-application-ms 15.2\n"
                  "time.emission-ms 6.4\n"
                  "time.write-ms 1.3\n"
                  "cache.hits 2\n"
                  "cache.misses 1\n"
                  "cache.output.reused 0\n"
                  "memory.peak-rss-bytes 52428800\n"
                  "[macro-calls-by-namespace]\n"
                  "bench.workload 10\n")
      parsed (b/parse-stats sample)]
  (assert-eq (:wall-ms parsed) 42.5 "wall-ms")
  (assert-eq (:analysis-ms parsed) 16.5 "analysis + deferred")
  (assert-eq (:prepare-ms parsed) 15.2 "prepare-ms")
  (assert-eq (:peak-rss-mb parsed) 50.0 "peak-rss-mb")
  (assert-eq (:cache-hits parsed) 2 "cache-hits")
  (assert-eq (:cache-misses parsed) 1 "cache-misses")
  (assert-eq (:output-reused parsed) false "output-reused"))

;; 3. Log-log scaling fit distinguishes linear (~1.0) from quadratic (~2.0).
(let [lin (b/scaling-fit [{:size 64 :value 64.0}
                          {:size 128 :value 128.0}
                          {:size 256 :value 256.0}
                          {:size 512 :value 512.0}])
      quad (b/scaling-fit [{:size 64 :value 4096.0}
                           {:size 128 :value 16384.0}
                           {:size 256 :value 65536.0}
                           {:size 512 :value 262144.0}])]
  (assert-true (< (Math/abs (- (:exponent lin) 1.0)) 1e-6) "linear exponent == 1.0")
  (assert-true (< (Math/abs (- (:exponent quad) 2.0)) 1e-6) "quadratic exponent == 2.0"))

;; 4. Noise vs systematic regression classifier.
(let [base (b/summarize-samples [100.0 101.0 102.0 103.0 104.0])
      noisy-cand (b/summarize-samples [99.0 102.0 105.0 106.0 108.0])
      sys-reg (b/summarize-samples [115.0 116.0 118.0 119.0 121.0])
      sys-imp (b/summarize-samples [82.0 83.0 84.0 85.0 86.0])
      tiny-base (b/summarize-samples [10.0 10.5 11.0 11.2 11.5])
      tiny-cand (b/summarize-samples [11.5 12.0 12.2 12.5 12.8])]
  (assert-eq (:status (b/classify-diff base noisy-cand {:rel-threshold 0.05 :abs-floor 3.0}))
             :noise
             "overlapping small drift is noise")
  (assert-eq (:status (b/classify-diff base sys-reg {:rel-threshold 0.05 :abs-floor 3.0}))
             :systematic-regression
             "non-overlapping +15% shift is systematic regression")
  (assert-eq (:status (b/classify-diff base sys-imp {:rel-threshold 0.05 :abs-floor 3.0}))
             :systematic-improvement
             "non-overlapping -18% shift is systematic improvement")
  (assert-eq (:status (b/classify-diff tiny-base tiny-cand {:rel-threshold 0.05 :abs-floor 3.0}))
             :noise
             "sub-floor +1.2ms on 11ms run is noise, not systematic regression"))

;; 5. Zero-baseline regression detection (e.g. warm prepare-ms recorded at 0.0 ms).
(let [zero-base (b/summarize-samples [0.0 0.0 0.0 0.0 0.0])
      reg-cand (b/summarize-samples [10.0 10.0 10.0 10.0 10.0])
      noisy-cand (b/summarize-samples [0.0 0.0 10.0 10.0 10.0])
      outlier-base (b/summarize-samples [0.0 0.0 0.0 0.0 10.0])
      mid-cand (b/summarize-samples [5.0 5.0 5.0 5.0 5.0])
      subfloor-cand (b/summarize-samples [1.0 1.0 1.0 1.0 1.0])
      reg-diff (b/classify-diff zero-base reg-cand {:rel-threshold 0.05 :abs-floor 2.0})
      noisy-diff (b/classify-diff zero-base noisy-cand {:rel-threshold 0.05 :abs-floor 2.0})
      overlap-diff (b/classify-diff outlier-base mid-cand {:rel-threshold 0.05 :abs-floor 2.0})
      subfloor-diff (b/classify-diff zero-base subfloor-cand {:rel-threshold 0.05 :abs-floor 2.0})
      same-diff (b/classify-diff zero-base zero-base {:rel-threshold 0.05 :abs-floor 2.0})]
  (assert-eq (:status reg-diff) :systematic-regression "0 ms -> 10 ms disjoint is systematic regression")
  (assert-eq (:delta reg-diff) 10.0 "zero-baseline delta is 10.0")
  (assert-eq (:pct reg-diff) nil "zero-baseline non-zero delta has nil pct")
  (assert-eq (b/fmt-diff-magnitude :prepare-ms reg-diff) "+10.0 ms" "zero-baseline magnitude renders absolute ms")
  (assert-eq (:status noisy-diff) :possible-regression-noisy "0 ms -> [0,0,10,10,10] is noisy possible regression")
  (assert-eq (:status overlap-diff) :possible-regression-noisy "overlapping 0-median baseline vs 5 ms is noisy")
  (assert-eq (:status subfloor-diff) :noise "0 ms -> 1 ms below 2 ms floor is noise")
  (assert-eq (:status same-diff) :noise "0 ms -> 0 ms is noise")
  (assert-eq (:pct same-diff) 0.0 "0 ms -> 0 ms pct is 0.0"))

;; 6. Baseline coverage validation: reject missing and partial matches; detect warm 0-baseline regressions.
(let [bench-dir (fs/parent *file*)
      baseline-path (str (fs/path bench-dir "baseline.edn"))
      run-script (str (fs/path bench-dir "run.bb"))
      baseline (edn/read-string (slurp baseline-path))
      mk-row (fn [shape size scenario prepare-samples]
               {:shape shape
                :size size
                :scenario scenario
                :metrics {:wall-ms (b/summarize-samples [10.0 10.0 10.0 10.0 10.0])
                          :analysis-ms (b/summarize-samples [1.0 1.0 1.0 1.0 1.0])
                          :prepare-ms (b/summarize-samples prepare-samples)
                          :peak-rss-mb (b/summarize-samples [20.0 20.0 20.0 20.0 20.0])}})]
  ;; 6a. Complete miss (uncovered sizes 8192, 16384, 32768) is rejected.
  (let [err (assert-throws-ex-data
             #(b/compare-results baseline
                                 {:results [(mk-row :nested-calls 8192 :cold [5.0 5.0 5.0 5.0 5.0])
                                            (mk-row :nested-calls 16384 :cold [5.0 5.0 5.0 5.0 5.0])
                                            (mk-row :nested-calls 32768 :cold [5.0 5.0 5.0 5.0 5.0])]})
             "uncovered sizes must throw")]
    (assert-eq (get-in err [:data :reason]) :no-baseline-coverage "reason is :no-baseline-coverage")
    (assert-eq (get-in err [:data :matched]) 0 "matched count is 0")
    (assert-eq (count (get-in err [:data :missing])) 3 "all 3 sizes reported missing"))

  ;; 6b. Partial match (4096 covered, 8192 missing) is rejected.
  (let [err (assert-throws-ex-data
             #(b/compare-results baseline
                                 {:results [(mk-row :nested-calls 4096 :cold [14.0 14.0 14.0 14.0 14.0])
                                            (mk-row :nested-calls 8192 :cold [28.0 28.0 28.0 28.0 28.0])]})
             "partial coverage must throw")]
    (assert-eq (get-in err [:data :reason]) :partial-baseline-coverage "reason is :partial-baseline-coverage")
    (assert-eq (get-in err [:data :matched]) 1 "matched count is 1")
    (assert-eq (get-in err [:data :missing]) [[:nested-calls 8192 :cold]] "missing key reported"))

  ;; 6c. Empty candidate results are rejected.
  (let [err (assert-throws-ex-data
             #(b/compare-results baseline {:results []})
             "empty candidate must throw")]
    (assert-eq (get-in err [:data :reason]) :empty-candidate "reason is :empty-candidate"))

  ;; 6d. Valid subset coverage succeeds and flags a warm prepare-ms increase from the recorded 0.0 baseline.
  (let [warm-base-row (first (filter #(and (= (:shape %) :nested-calls)
                                           (= (:size %) 4096)
                                           (= (:scenario %) :warm))
                                     (:results baseline)))
        _ (assert-eq (get-in warm-base-row [:metrics :prepare-ms :median]) 0.0
                     "committed warm prepare-ms baseline is 0.0")
        cand-row (assoc-in warm-base-row [:metrics :prepare-ms]
                           (b/summarize-samples [10.0 10.0 10.0 10.0 10.0]))
        compared (b/compare-results baseline {:results [cand-row]})
        md (b/render-markdown {:environment (:environment baseline)
                               :results [cand-row]
                               :fits []}
                              compared)]
    (assert-eq (count compared) 1 "subset comparison returns 1 row")
    (assert-eq (get-in (first compared) [:diffs :prepare-ms :status])
               :systematic-regression
               "warm prepare-ms jump from committed 0.0 baseline to 10.0 ms is systematic regression")
    (assert-true (str/includes? md "+10.0 ms (systematic-regression)")
                 "markdown comparison table renders zero-baseline regression magnitude and status"))

  ;; 6e. CLI fails fast on missing and partial baseline coverage without claiming no regressions.
  (let [res-miss (process/sh "bb" run-script "--compare" baseline-path "--sizes" "8192,16384,32768")
        res-part (process/sh "bb" run-script "--compare" baseline-path
                             "--shapes" "nested-calls" "--sizes" "4096,8192" "--scenarios" "cold")]
    (assert-true (not (zero? (:exit res-miss))) "CLI exits non-zero on missing baseline coverage")
    (assert-true (str/includes? (:err res-miss) "No baseline coverage") "CLI reports missing coverage")
    (assert-true (not (str/includes? (:out res-miss) "No systematic regressions detected"))
                 "CLI does not print no-regressions on missing coverage")
    (assert-true (not (zero? (:exit res-part))) "CLI exits non-zero on partial baseline coverage")
    (assert-true (str/includes? (:err res-part) "Incomplete baseline coverage") "CLI reports partial coverage")
    (assert-true (not (str/includes? (:out res-part) "No systematic regressions detected"))
                 "CLI does not print no-regressions on partial coverage")))

(println "edit-analysis/test.bb: all assertions passed")
