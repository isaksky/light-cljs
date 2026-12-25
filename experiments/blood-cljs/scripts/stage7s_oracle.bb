#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-oracle (str (fs/path repo-root "target" "release" "examples" "blood_stage7s_oracle")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(println "Building Rust Stage 7S oracle...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7s_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "light_cljs.cli.main" "-o" "target/blood_cljs"] {:dir blood-dir})

(let [b-out (:out (run-checked [blood-bin "stage7s-js"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-oracle "js"] {:dir repo-root}))]
  (if (= b-out r-out)
    (println (format "PASS %-16s %4d lines, %6d bytes, 0 diffs"
                     "js-async-gen-arr" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do
      (println "FAIL js-async-gen-arr")
      (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
        (dotimes [i (max (count bl) (count rl))]
          (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
            (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>"))))))
      (System/exit 1))))

(println "\n--- Stage 7S Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^BENCH ([a-z0-9-]+) ([0-9.]+) (-?\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage7s-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-oracle "bench"] {:dir repo-root})))]
  (doseq [k ["vm-async-gen" "vm-array-sort"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (or (nil? bb) (nil? rr) (not= (:checksum bb) (:checksum rr)))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (pr-str bb) (pr-str rr))))
        (System/exit 1))
      (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                       k (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) (:checksum bb))))))

(println "\nALL STAGE 7S ORACLE CHECKS PASSED (0 diffs)!")
