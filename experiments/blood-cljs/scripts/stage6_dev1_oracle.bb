#!/usr/bin/env bb
;; Stage 6W-1 Rust-vs-Blood differential oracle & benchmark for eval_compiler.
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6_dev1_oracle.bb

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def blood-bin (str (fs/absolutize "experiments/blood-cljs/target/blood_cljs")))
(def bench-iters (or (first *command-line-args*) "20"))

(when-not (fs/exists? blood-bin)
  (binding [*out* *err*]
    (println "Missing Blood binary:" blood-bin))
  (System/exit 1))

;; Build Rust example oracle (release) if missing or stale.
(let [rust-exe (str (fs/absolutize "target/release/examples/blood_stage6_dev1_oracle"))
      rust-src (str (fs/absolutize "examples/blood_stage6_dev1_oracle.rs"))]
  (when (or (not (fs/exists? rust-exe))
            (> (.toMillis (fs/last-modified-time rust-src)) (.toMillis (fs/last-modified-time rust-exe))))
    (let [r (p/shell {:out :string :err :string}
                     "cargo" "build" "--release" "--example" "blood_stage6_dev1_oracle")]
      (when (not= 0 (:exit r))
        (binding [*out* *err*] (println (:err r)))
        (System/exit 1))))

  (let [t0 (System/nanoTime)
        r-out (p/shell {:out :string :err :string} rust-exe "oracle")
        t1 (System/nanoTime)
        b-out (p/shell {:out :string :err :string} blood-bin "--engine" "__stage6_dev1_oracle" "oracle")
        t2 (System/nanoTime)]
    (when (not= 0 (:exit r-out))
      (binding [*out* *err*] (println "Rust oracle failed:" (:err r-out)))
      (System/exit 1))
    (when (not= 0 (:exit b-out))
      (binding [*out* *err*] (println "Blood oracle failed:" (:err b-out)))
      (System/exit 1))
    (let [rl (str/split-lines (str/trim (:out r-out)))
          bl (str/split-lines (str/trim (:out b-out)))]
      (when (not= rl bl)
        (binding [*out* *err*]
          (println "DIFF in stage6_dev1 oracle:")
          (println "--- rust ---")
          (println (:out r-out))
          (println "--- blood ---")
          (println (:out b-out)))
        (System/exit 1))
      (println (format "PASS stage6_dev1 oracle: %d lines matched (0 diffs) [rust=%.1fms blood=%.1fms]"
                       (count rl)
                       (/ (- t1 t0) 1e6)
                       (/ (- t2 t1) 1e6)))))

  (let [t0 (System/nanoTime)
        r-b (p/shell {:out :string :err :string} rust-exe "bench" bench-iters)
        t1 (System/nanoTime)
        b-b (p/shell {:out :string :err :string} blood-bin "--engine" "__stage6_dev1_oracle" "bench" bench-iters)
        t2 (System/nanoTime)]
    (when (or (not= 0 (:exit r-b)) (not= 0 (:exit b-b)))
      (binding [*out* *err*]
        (println "Bench failed:" (:err r-b) (:err b-b)))
      (System/exit 1))
    (let [rs (str/trim (:out r-b))
          bs (str/trim (:out b-b))]
      (when (not= rs bs)
        (binding [*out* *err*]
          (println "DIFF in stage6_dev1 bench:")
          (println "  rust :" rs)
          (println "  blood:" bs))
        (System/exit 1))
      (println (format "PASS stage6_dev1 bench: %s [rust=%.1fms blood=%.1fms]"
                       rs
                       (/ (- t1 t0) 1e6)
                       (/ (- t2 t1) 1e6))))))
