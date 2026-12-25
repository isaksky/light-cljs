#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage6h4_oracle")))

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
(run-checked ["cargo" "build" "--release" "--example" "blood_stage6h4_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

;; Suite 1: arena
(let [b-out (:out (run-checked [blood-bin "stage6h4-arena"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-bin "arena"] {:dir repo-root}))]
  (if (= b-out r-out)
    (println (format "PASS arena         %4d lines, %6d bytes, 0 diffs" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do (show-diff "arena" b-out r-out) (System/exit 1))))

;; Suite 2: trace-tsv (strip Blood-only `stat ` lines for exact byte-for-byte comparison with Rust `Trace::tsv`)
(let [b-full (:out (run-checked [blood-bin "stage6h4-trace-tsv"] {:dir blood-dir}))
      b-lines (str/split-lines b-full)
      b-cmp (str (str/join "\n" (remove #(str/starts-with? % "stat ") b-lines)) "\n")
      stat-count (count (filter #(str/starts-with? % "stat ") b-lines))
      r-out (:out (run-checked [rust-bin "trace-tsv"] {:dir repo-root}))]
  (if (= b-cmp r-out)
    (println (format "PASS trace-tsv     %4d lines, %6d bytes, 0 diffs (+%d stat lines)"
                     (count (str/split-lines b-cmp)) (count (.getBytes b-cmp "UTF-8")) stat-count))
    (do (show-diff "trace-tsv" b-cmp r-out) (System/exit 1))))

;; Suite 3: layered-smoke
(let [l-out (:out (run-checked [blood-bin "stage6h4-layered-smoke"] {:dir blood-dir}))]
  (if (str/starts-with? l-out "layered len=698 ")
    (println (format "PASS layered-smoke %s" (str/trim l-out)))
    (do (println "FAIL layered-smoke:" l-out) (System/exit 1))))

;; Suite 4: recorder-smoke
(let [rec-out (:out (run-checked [blood-bin "stage6h4-recorder-smoke"] {:dir blood-dir}))]
  (if (= (str/trim rec-out) "recorder wall=6000 entries=1 ns=1")
    (println (format "PASS recorder-smoke %s" (str/trim rec-out)))
    (do (println "FAIL recorder-smoke:" rec-out) (System/exit 1))))

;; Benchmarks
(println "\n--- Stage 6H-4 Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))
(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage6h4-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-bin "bench"] {:dir repo-root})))]
  (doseq [k ["arena-ops" "trace-tsv"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (not= (:checksum bb) (:checksum rr))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (:checksum bb) (:checksum rr))))
        (System/exit 1))
      (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
        (println (format "  %-12s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         k (:ms bb) (:ms rr) ratio (:checksum bb)))))))

(println "\nALL STAGE 6H-4 ORACLE CHECKS PASSED (0 diffs)!")
