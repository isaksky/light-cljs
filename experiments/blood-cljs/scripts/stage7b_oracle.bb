#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage7b_oracle")))
(def gsp-dir (str (fs/path blood-dir "target" "stage7b_gsp")))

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
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7b_oracle"] {:dir repo-root})
(println "Emitting reference GSP images...")
(run-checked [rust-bin "emit-gsp" gsp-dir] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(def failures (atom 0))

(doseq [[label b-args r-args] [["number" ["stage7b-number"] ["number"]]
                                ["lang" ["stage7b-lang"] ["lang"]]
                                ["lexer" ["stage7b-lexer"] ["lexer"]]
                                ["image" ["stage7b-image" gsp-dir] ["image" gsp-dir]]]]
  (let [b-out (:out (run-checked (into [blood-bin] b-args) {:dir blood-dir}))
        r-out (:out (run-checked (into [rust-bin] r-args) {:dir repo-root}))
        b-lines (str/split-lines b-out)
        r-lines (str/split-lines r-out)]
    (if (= b-out r-out)
      (println (format "PASS %-8s %4d lines, %6d bytes, 0 diffs" label (count b-lines) (count (.getBytes b-out "UTF-8"))))
      (do
        (swap! failures inc)
        (println (format "FAIL %-8s blood=%d lines (%d B), rust=%d lines (%d B)"
                         label (count b-lines) (count (.getBytes b-out "UTF-8"))
                         (count r-lines) (count (.getBytes r-out "UTF-8"))))
        (let [shown (atom 0)]
          (dotimes [i (max (count b-lines) (count r-lines))]
            (let [bl (nth b-lines i "<EOF>")
                  rl (nth r-lines i "<EOF>")]
              (when (and (not= bl rl) (< @shown 20))
                (swap! shown inc)
                (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) bl rl))))))))))

(when (pos? @failures)
  (println (format "TOTAL FAILURES: %d" @failures))
  (System/exit 1))

(println "\n--- Stage 7B Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z-]+) ms=([0-9.]+) checksum=(-?\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage7b-bench" gsp-dir] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-bin "bench" gsp-dir] {:dir repo-root})))]
  (doseq [k ["parse-flt" "js-lexer" "gsp-validate" "const-dedup"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (not= (:checksum bb) (:checksum rr))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (:checksum bb) (:checksum rr))))
        (System/exit 1))
      (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
        (println (format "  %-14s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         k (:ms bb) (:ms rr) ratio (:checksum bb)))))))

(println "\nALL STAGE 7B ORACLE CHECKS PASSED (0 diffs)!")