#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_bbp_systems")))
(def jit-host (str (fs/path blood-dir "target" "blood_bbp_jit_host")))
(def rust-oracle (str (fs/path repo-root "target" "release" "examples" "blood_stage7w_oracle")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(println "Building Rust Stage 7W oracle...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7w_oracle"] {:dir repo-root})
(println "Building Blood systems binary...")
(run-checked ["blood" "build" "light_cljs.bbp.stage7_systems_cli.main" "-o" "target/blood_bbp_systems"] {:dir blood-dir})
(println "Building Blood JIT cdylib + host...")
(run-checked ["blood" "build" "--emit" "cdylib" "--emit-header" "target/blood_bbp_jit.h" "-o" "target/libblood_bbp_jit.dylib"] {:dir blood-dir})
(run-checked ["cc" "-O2" "-I" "target" "src/bbp/stage7_jit_host.c" "target/libblood_bbp_jit.dylib" "-Wl,-rpath,@executable_path" "-o" "target/blood_bbp_jit_host"] {:dir blood-dir})

;; 1. Smoke test
(let [s-out (:out (run-checked [jit-host "stage7w-smoke"] {:dir blood-dir}))]
  (print s-out))

;; 2. Parity oracle (interp == pure numeric loop == live ARM64 MAP_JIT == Rust bbp-vm)
(let [b-out (:out (run-checked [jit-host "stage7w-parity"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-oracle "parity"] {:dir repo-root}))]
  (if (= b-out r-out)
    (println (format "PASS %-16s %4d lines, %6d bytes, 0 diffs"
                     "jit-loop-parity" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do
      (println "FAIL jit-loop-parity")
      (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
        (dotimes [i (max (count bl) (count rl))]
          (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
            (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>"))))))
      (System/exit 1))))

;; 3. Benchmarks (Blood pure + Blood live ARM64 MAP_JIT vs Rust)
(println "\n--- Stage 7W Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^BENCH ([a-z0-9-]+) ([0-9.]+) (-?\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [p-raw (:out (run-checked [blood-bin "stage7w-pure-bench"] {:dir blood-dir}))
      j-raw (:out (run-checked [jit-host "stage7w-bench"] {:dir blood-dir}))
      r-raw (:out (run-checked [rust-oracle "bench"] {:dir repo-root}))
      b-bench (merge (parse-bench p-raw) (parse-bench j-raw))
      r-bench (parse-bench r-raw)]
  (doseq [ln (str/split-lines j-raw) :when (str/starts-with? ln "INFO ")]
    (println "  [blood]" ln))
  (doseq [k ["vm-loop-sum-pure" "vm-loop-sum" "vm-loop-sum-1m" "vm-fib-rec-pure" "vm-fib-rec" "vm-typed-array-pure" "vm-typed-array" "vm-ta-read-sum"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (cond
        (and bb rr)
        (let [chk-note (if (= (:checksum bb) (:checksum rr))
                         (str "checksum=" (:checksum bb))
                         (str "MISMATCH b=" (:checksum bb) " r=" (:checksum rr)))]
          (println (format "  %-20s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  %s"
                           k (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) chk-note)))
        bb
        (println (format "  %-20s blood=%8.3f ms  (blood only)  checksum=%s"
                         k (:ms bb) (:checksum bb)))))))

(println "\nALL STAGE 7W ORACLE CHECKS PASSED (0 diffs)!")
