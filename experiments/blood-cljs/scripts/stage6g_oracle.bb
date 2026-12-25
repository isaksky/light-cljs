#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage6g_oracle")))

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
(run-checked ["cargo" "build" "--release" "--example" "blood_stage6g_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(let [[build-hex core-hex opts-hex cfg-hex _comp-hex]
      (str/split-lines (:out (run-checked [rust-bin "env-hex"] {:dir repo-root})))]
  (defn check-suite [label b-args r-args]
    (let [b-out (:out (run-checked (into [blood-bin] b-args) {:dir blood-dir}))
          r-out (:out (run-checked (into [rust-bin] r-args) {:dir repo-root}))]
      (if (= b-out r-out)
        (println (format "PASS %-10s %4d lines, %6d bytes, 0 diffs" label (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
        (do (show-diff label b-out r-out) (System/exit 1)))))

  (check-suite "manifest" ["stage6g-manifest"] ["manifest"])
  (check-suite "policy" ["stage6g-policy"] ["policy"])
  (check-suite "keys" ["stage6g-keys" build-hex core-hex opts-hex cfg-hex] ["keys"])
  (check-suite "stats" ["stage6g-stats"] ["stats"])

  (println "\n--- Stage 6G Benchmarks (Blood vs Rust) ---")
  (let [b-txt (:out (run-checked [blood-bin "stage6g-bench" build-hex core-hex opts-hex cfg-hex] {:dir blood-dir}))
        r-txt (:out (run-checked [rust-bin "bench"] {:dir repo-root}))
        parse (fn [t]
                (into {}
                      (for [ln (str/split-lines t)
                            :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(\d+)$" ln)]
                            :when m]
                        [(nth m 1) {:ms (Double/parseDouble (nth m 2)) :checksum (nth m 3)}])))
        bm (parse b-txt)
        rm (parse r-txt)]
    (doseq [k ["policy-eval" "cache-key-compute"]]
      (let [bb (get bm k) rr (get rm k)]
        (when (not= (:checksum bb) (:checksum rr))
          (println "CHECKSUM MISMATCH" k bb rr)
          (System/exit 1))
        (println (format "  %-20s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         k (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) (:checksum bb)))))))

(println "\nALL STAGE 6G ORACLE CHECKS PASSED (0 diffs)!")
