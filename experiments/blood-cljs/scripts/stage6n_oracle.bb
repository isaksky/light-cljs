#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "light-cljs")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(println "Building Rust light-cljs...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(defn check-exact [label blood-args rust-args]
  (let [b-out (:out (run-checked (into [blood-bin] blood-args) {:dir blood-dir}))
        r-out (:out (run-checked (into [rust-bin] rust-args) {:dir repo-root}))
        b-lines (str/split-lines b-out)
        r-lines (str/split-lines r-out)]
    (if (= b-out r-out)
      (println (format "PASS %-14s %4d lines, %6d bytes, 0 diffs" label (count b-lines) (count (.getBytes b-out "UTF-8"))))
      (do
        (println (format "FAIL %-14s blood=%d lines (%d B), rust=%d lines (%d B)"
                         label
                         (count b-lines) (count (.getBytes b-out "UTF-8"))
                         (count r-lines) (count (.getBytes r-out "UTF-8"))))
        (let [shown (atom 0)]
          (dotimes [i (max (count b-lines) (count r-lines))]
            (let [bl (nth b-lines i "<EOF>")
                  rl (nth r-lines i "<EOF>")]
              (when (and (not= bl rl) (< @shown 10))
                (swap! shown inc)
                (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) bl rl))))))
        (System/exit 1)))))

(check-exact "help" ["--help"] ["--help"])
(check-exact "help-short" ["-h"] ["-h"])
(check-exact "debug-help" ["debug" "--help"] ["debug" "--help"])
(check-exact "debug-short" ["debug" "-h"] ["debug" "-h"])
(check-exact "watch-help" ["watch" "--help"] ["watch" "--help"])
(check-exact "watch-short" ["watch" "-h"] ["watch" "-h"])

(let [smoke (:out (run-checked [blood-bin "stage6n-smoke"] {:dir blood-dir}))
      lines (str/split-lines smoke)]
  (when-not (and (= (nth lines 0 "") "cli_help ml=true cf=true")
                 (= (nth lines 1 "") "dev_watch parse=true errs=true help_len=5560"))
    (binding [*out* *err*]
      (println "FAIL smoke:\n" smoke))
    (System/exit 1))
  (println (format "PASS %-14s %4d lines, %6d bytes, 0 diffs" "smoke" (count lines) (count (.getBytes smoke "UTF-8")))))

(println "\n--- Stage 6N Benchmark (Blood) ---")
(print (:out (run-checked [blood-bin "stage6n-bench"] {:dir blood-dir})))
(println "\nALL STAGE 6N ORACLE CHECKS PASSED (0 diffs)!")
