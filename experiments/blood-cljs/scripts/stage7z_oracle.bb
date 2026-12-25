#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_bbp_systems")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(println "Building Blood Stage 7 systems CLI...")
(run-checked ["blood" "build" "light_cljs.bbp.stage7_systems_cli.main" "-o" "target/blood_bbp_systems"] {:dir blood-dir})

;; 1. Smoke check
(print (:out (run-checked [blood-bin "stage7z-smoke"] {:dir blood-dir})))

;; 2. Parity check (cold vs BBPS cached vs forked vs GC-rebound)
(def expected-parity
  (str/join "\n"
            ["mh-cold\t[:ok 42 prod]"
             "mh-cached\t[:ok 42 prod]"
             "mh-after-gc\t[:ok 42 prod]"
             "mh-worker-isolated\t[:ok 42 worker]"
             "repl-cold\t[10 11 12 13]"
             "repl-cached\t[10 11 12 13]"
             "repl-opts-override\t[1 2 ...]"
             "repl-after-gc-eval\t42"
             "repl-after-gc-hist\t42"
             "repl-after-gc-err\t\"boom\""
             "repl-after-gc-synth\t\"synth\""
             ""]))

(let [b-out (:out (run-checked [blood-bin "stage7z-parity"] {:dir blood-dir}))]
  (if (= b-out expected-parity)
    (println (format "PASS %-20s %4d lines, %6d bytes, 0 diffs"
                     "stage7z-parity" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do
      (println "FAIL stage7z-parity")
      (let [bl (str/split-lines b-out) rl (str/split-lines expected-parity)]
        (dotimes [i (max (count bl) (count rl))]
          (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
            (println (format "  line %d:\n    got : %s\n    want: %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>"))))))
      (System/exit 1))))

;; 3. Benchmarks
(println "\n--- Stage 7Z Benchmarks (Blood) ---")
(let [b-raw (:out (run-checked [blood-bin "stage7z-bench"] {:dir blood-dir}))]
  (doseq [ln (str/split-lines b-raw)]
    (when (or (str/starts-with? ln "INFO ") (str/starts-with? ln "BENCH "))
      (println " " ln)))
  (let [m (into {}
                (for [ln (str/split-lines b-raw)
                      :let [hit (re-find #"^BENCH ([a-z0-9-]+) ([0-9.]+) (-?\d+)$" ln)]
                      :when hit]
                  [(nth hit 1) {:ms (Double/parseDouble (nth hit 2))
                                :chk (nth hit 3)}]))]
    (when (and (get m "repl-cold-boot") (get m "repl-cached-boot"))
      (let [cold-per (/ (:ms (get m "repl-cold-boot")) 2.0)
            cached-per (/ (:ms (get m "repl-cached-boot")) 5.0)]
        (println (format "  REPL boot speedup: cold=%.3f ms/iter  cached=%.3f ms/iter  speedup=%.2fx"
                         cold-per cached-per (/ cold-per cached-per)))))))

(println "\nALL STAGE 7Z ORACLE CHECKS PASSED (0 diffs)!")
