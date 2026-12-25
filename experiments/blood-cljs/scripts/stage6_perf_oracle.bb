#!/usr/bin/env bb
;; Consolidated Track 4 (Parser, Emitter, Cache Key & Codec) benchmark & parity summary.
;; Runs all hot-path oracles sequentially (never run concurrent blood commands).
;; Usage: bb experiments/blood-cljs/scripts/stage6_perf_oracle.bb

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))

(def oracles
  [["stage2"     "experiments/blood-cljs/scripts/stage2_oracle.bb"]
   ["stage5b"    "experiments/blood-cljs/scripts/stage5b_oracle.bb"]
   ["stage6c-dev" "experiments/blood-cljs/scripts/stage6c_dev_oracle.bb"]
   ["stage6g"    "experiments/blood-cljs/scripts/stage6g_oracle.bb"]
   ["stage6h3"   "experiments/blood-cljs/scripts/stage6h3_oracle.bb"]
   ["stage6t"    "experiments/blood-cljs/scripts/stage6t_oracle.bb"]])

(defn run-oracle [[label script]]
  (println (str "\n=== " label " (" script ") ==="))
  (let [res (p/shell {:dir repo-root :out :string :err :string :continue true} "bb" script)]
    (print (:out res))
    (when (seq (:err res))
      (binding [*out* *err*]
        (print (:err res))))
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println (str "FAIL: " label " exited with " (:exit res))))
      (System/exit (:exit res)))
    [label (:out res)]))

(defn extract-summary [label out]
  (->> (str/split-lines out)
       (filter #(or (re-find #"(?i)^(rust|blood)\s+stage" %)
                    (re-find #"(?i)^\s*(rust|blood)\s*:\s*BENCH" %)
                    (re-find #"(?i)^BENCH\s+" %)
                    (re-find #"(?i)^\s*(policy-eval|cache-key-compute|artifact-decode|artifact-encode)\s+blood=" %)))
       (map #(str "  " label ": " (str/trim %)))))

(let [results (mapv run-oracle oracles)]
  (println "\n=== TRACK 4 SUMMARY ===")
  (doseq [[label out] results
          line (extract-summary label out)]
    (println line))
  (println "\nALL TRACK 4 ORACLES PASSED (0 diffs)!"))
