#!/usr/bin/env bb
;; Fast self-tests for benchmarks/edit-analysis/run.bb:
;; fixture generation across all 7 shapes, --stats parsing, log-log scaling fit,
;; and noise-vs-systematic-regression classification.

(load-file (str (babashka.fs/path (babashka.fs/parent *file*) "run.bb")))

(ns edit-analysis.test
  (:require [clojure.string :as str]
            [edit-analysis.bench :as b]))

(defn assert-eq [actual expected msg]
  (when-not (= actual expected)
    (throw (ex-info (str "ASSERT FAILED: " msg) {:actual actual :expected expected}))))

(defn assert-true [v msg]
  (when-not v
    (throw (ex-info (str "ASSERT FAILED: " msg) {:value v}))))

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

(println "edit-analysis/test.bb: all assertions passed")
