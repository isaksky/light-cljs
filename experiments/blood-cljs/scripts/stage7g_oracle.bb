#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage7g_oracle")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(defn show-diff [label b-out r-out]
  (println "FAIL" label)
  (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
    (dotimes [i (max (count bl) (count rl))]
      (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
        (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>")))))))

(println "Building Rust oracle...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7g_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(doseq [[label b-arg r-arg] [["parse-digit" "stage7g-parse-digit" "parse-digit"]
                             ["parse-int" "stage7g-parse-int" "parse-int"]
                             ["byteset" "stage7g-byteset" "byteset"]
                             ["primitives" "stage7g-primitives" "primitives"]]]
  (let [b-out (:out (run-checked [blood-bin b-arg] {:dir blood-dir}))
        r-out (:out (run-checked [rust-bin r-arg] {:dir repo-root}))]
    (if (= b-out r-out)
      (println (format "PASS %-12s %4d lines, %6d bytes, 0 diffs"
                       label (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
      (do (show-diff label b-out r-out) (System/exit 1)))))

(println "\n--- Stage 7G Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))
(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage7g-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-bin "bench"] {:dir repo-root})))]
  (doseq [k ["byteset-find" "parse-int"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (not= (:checksum bb) (:checksum rr))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (:checksum bb) (:checksum rr))))
        (System/exit 1))
      (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
        (println (format "  %-14s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         k (:ms bb) (:ms rr) ratio (:checksum bb)))))))

(println "\nALL STAGE 7G ORACLE CHECKS PASSED (0 diffs)!")
