#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_bbp_systems")))
(def rust-oracle (str (fs/path repo-root "target" "release" "examples" "blood_stage7y_oracle")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(println "Building Rust Stage 7Y oracle...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7y_oracle"] {:dir repo-root})
(println "Building Blood Stage 7 systems CLI...")
(run-checked ["blood" "build" "light_cljs.bbp.stage7_systems_cli.main" "-o" "target/blood_bbp_systems"] {:dir blood-dir})

;; 1. Smoke test
(let [s-out (:out (run-checked [blood-bin "stage7y-smoke"] {:dir blood-dir}))]
  (print s-out))

;; 2. Parity oracle
(let [b-out (:out (run-checked [blood-bin "stage7y-parity"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-oracle "parity"] {:dir repo-root}))]
  (if (= b-out r-out)
    (println (format "PASS %-20s %4d lines, %6d bytes, 0 diffs"
                     "stage7y-parity" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do
      (println "FAIL stage7y-parity")
      (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
        (dotimes [i (max (count bl) (count rl))]
          (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
            (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>"))))))
      (System/exit 1))))

;; 3. Benchmarks
(println "\n--- Stage 7Y Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^BENCH ([a-z0-9-]+) ([0-9.]+) (-?\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [b-raw (:out (run-checked [blood-bin "stage7y-bench"] {:dir blood-dir}))
      r-raw (:out (run-checked [rust-oracle "bench"] {:dir repo-root}))
      b-bench (parse-bench b-raw)
      r-bench (parse-bench r-raw)]
  (doseq [ln (str/split-lines b-raw) :when (str/starts-with? ln "INFO ")]
    (println "  [blood]" ln))
  (doseq [ln (str/split-lines r-raw) :when (str/starts-with? ln "INFO ")]
    (println "  [rust ]" ln))
  (doseq [k ["direct-1000-calls" "direct-host-200-rt" "form-ops-10k" "aot-ic-50k" "direct-rt-fork-eval"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (and bb rr)
        (let [chk-note (if (= (:checksum bb) (:checksum rr))
                         (str "checksum=" (:checksum bb))
                         (str "MISMATCH b=" (:checksum bb) " r=" (:checksum rr)))]
          (println (format "  %-20s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  %s"
                           k (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) chk-note)))))))

(println "\nALL STAGE 7Y ORACLE CHECKS PASSED (0 diffs)!")
