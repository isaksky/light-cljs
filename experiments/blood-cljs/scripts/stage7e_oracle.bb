#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage7e_oracle")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(println "Building Rust oracle...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7e_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(def failures (atom 0))

(doseq [[label b-args r-args] [["binary" ["stage7e-binary"] ["binary"]]
                               ["math" ["stage7e-math"] ["math"]]
                               ["cell-owner" ["stage7e-cell-owner"] ["cell-owner"]]
                               ["slice-pool" ["stage7e-slice-pool"] ["slice-pool"]]]]
  (let [b-out (:out (run-checked (into [blood-bin] b-args) {:dir blood-dir}))
        r-out (:out (run-checked (into [rust-bin] r-args) {:dir repo-root}))
        b-lines (str/split-lines b-out)
        r-lines (str/split-lines r-out)]
    (if (= b-out r-out)
      (println (format "PASS %-10s %4d lines, %6d bytes, 0 diffs" label (count b-lines) (count (.getBytes b-out "UTF-8"))))
      (do
        (swap! failures inc)
        (println (format "FAIL %-10s blood=%d lines (%d B), rust=%d lines (%d B)"
                         label (count b-lines) (count (.getBytes b-out "UTF-8"))
                         (count r-lines) (count (.getBytes r-out "UTF-8"))))
        (let [shown (atom 0)]
          (dotimes [i (max (count b-lines) (count r-lines))]
            (let [bl (nth b-lines i "<EOF>")
                  rl (nth r-lines i "<EOF>")]
              (when (and (not= bl rl) (< @shown 30))
                (swap! shown inc)
                (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) bl rl))))))))))

(when (pos? @failures)
  (println (format "TOTAL FAILURES: %d" @failures))
  (System/exit 1))

(let [os-out (:out (run-checked [blood-bin "stage7e-os"] {:dir blood-dir}))]
  (if (str/starts-with? os-out "os ok len=11 rng=5 ")
    (println (format "PASS %-10s %s" "os-smoke" (str/trim os-out)))
    (do
      (binding [*out* *err*] (println "FAIL os-smoke:" os-out))
      (System/exit 1))))

(println "\n--- Stage 7E Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage7e-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-bin "bench"] {:dir repo-root})))]
  (doseq [k ["math-loop" "binary-codec"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (not= (:checksum bb) (:checksum rr))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (:checksum bb) (:checksum rr))))
        (System/exit 1))
      (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
        (println (format "  %-14s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         k (:ms bb) (:ms rr) ratio (:checksum bb)))))))

(println "\nALL STAGE 7E ORACLE CHECKS PASSED (0 diffs)!")
