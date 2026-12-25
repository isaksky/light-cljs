#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))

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

(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})
(println "Building Rust light-cljs binary...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root})
(def rust-bin (str (fs/path repo-root "target" "release" "light-cljs")))

;; Suite 1: test --help byte-for-byte vs Rust
(let [b-out (:out (run-checked [blood-bin "test" "--help"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-bin "test" "--help"] {:dir repo-root}))]
  (if (= b-out r-out)
    (println (format "PASS %-14s %4d lines, %6d bytes, 0 diffs"
                     "test-help" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do (show-diff "test-help" b-out r-out) (System/exit 1))))

;; Suite 2: stage6l-smoke
(let [b-out (:out (run-checked [blood-bin "stage6l-smoke"] {:dir blood-dir}))
      expected (str/join "\n" ["dev p1=true l1=true l2=false d1=a b req=true sse=10,23"
                               "repl forms=true inc=true emp=true err=true open={\"op\":\"open\",\"build\":\"dev\"} ev_len=87"
                               "test_cli ok=true"
                               ""])]
  (if (= b-out expected)
    (println (format "PASS %-14s %4d lines, %6d bytes, 0 diffs"
                     "smoke" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do (show-diff "smoke" b-out expected) (System/exit 1))))

;; Suite 3: Rust dev_server unit tests
(run-checked ["cargo" "test" "--lib" "dev_server::tests" "--quiet"] {:dir repo-root})
(println "PASS rust-unit      cargo test --lib dev_server::tests")

(println "\n--- Stage 6L Benchmarks (Blood) ---")
(print (:out (run-checked [blood-bin "stage6l-bench"] {:dir blood-dir})))
(println "\nALL STAGE 6L ORACLE CHECKS PASSED (0 diffs)!")
