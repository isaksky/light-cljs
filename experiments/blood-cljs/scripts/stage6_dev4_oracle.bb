#!/usr/bin/env bb
;; Stage 6W-4 Rust-vs-Blood EvalSession differential oracle & benchmark.
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6_dev4_oracle.bb

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-bin (str (fs/path repo-root "experiments" "blood-cljs" "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage6_dev4_oracle")))
(def rust-src (str (fs/path repo-root "examples" "blood_stage6_dev4_oracle.rs")))

(defn ensure-rust-oracle []
  (when (or (not (fs/exists? rust-bin))
            (> (.toMillis (fs/last-modified-time rust-src))
               (.toMillis (fs/last-modified-time rust-bin))))
    (println "Building Rust blood_stage6_dev4_oracle (release)...")
    (let [r (p/shell {:dir repo-root :out :string :err :string :continue true}
                     "cargo" "build" "--release" "--example" "blood_stage6_dev4_oracle")]
      (when-not (zero? (:exit r))
        (binding [*out* *err*] (println (:err r)))
        (System/exit 1)))))

(defn write-case-dir [dir]
  (fs/create-dirs (fs/path dir "demo"))
  (spit (str (fs/path dir "demo" "a.cljs")) "(ns demo.a)\n(defn greet [x] (str \"v1:\" x))\n")
  (spit (str (fs/path dir "demo" "a_v2.cljs")) "(ns demo.a)\n(defn greet [x] (str \"v2:\" x))\n")
  (spit (str (fs/path dir "extra.cljs")) "(def y 7)\n(+ y 3)\n")
  (let [cyc (str (fs/path dir "cycle.cljs"))]
    (spit cyc (str "(load-file \"" cyc "\")\n"))))

(defn timed [cmd]
  (let [t0 (System/nanoTime)
        r (apply p/shell {:dir repo-root :out :string :err :string :continue true} cmd)
        ms (/ (- (System/nanoTime) t0) 1e6)]
    (when-not (zero? (:exit r))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err r))
        (println (:out r)))
      (System/exit 1))
    {:out (:out r) :ms ms}))

(ensure-rust-oracle)

(let [tmp-r (str (fs/create-temp-dir {:prefix "light-s6d4-rust-"}))
      tmp-b (str (fs/create-temp-dir {:prefix "light-s6d4-blood-"}))]
  (try
    (write-case-dir tmp-r)
    (write-case-dir tmp-b)
    (let [rr (timed [rust-bin tmp-r])
          br (timed [blood-bin "--engine" "__stage6_dev4_oracle" tmp-b])
          rlines (str/split-lines (str/trim-newline (:out rr)))
          blines (str/split-lines (str/trim-newline (:out br)))]
      (when (not= rlines blines)
        (binding [*out* *err*]
          (println "STAGE 6W-4 ORACLE DIFF!")
          (doseq [i (range (max (count rlines) (count blines)))]
            (let [r (nth rlines i "<missing>")
                  b (nth blines i "<missing>")]
              (when (not= r b)
                (println (format "  line %d:\n    rust =%s\n    blood=%s" (inc i) r b))))))
        (System/exit 1))
      (println (format "PASS stage6_dev4 oracle: %d lines matched (0 diffs) [rust=%.1fms blood=%.1fms]"
                       (count rlines) (:ms rr) (:ms br))))
    (let [rb (timed [rust-bin tmp-r "--bench" "20"])
          bb (timed [blood-bin "--engine" "__stage6_dev4_oracle" tmp-b "--bench" "20"])
          rc (str/trim (:out rb))
          bc (str/trim (:out bb))]
      (when (not= rc bc)
        (binding [*out* *err*]
          (println (format "BENCH CHECKSUM MISMATCH: rust=%s blood=%s" rc bc)))
        (System/exit 1))
      (println (format "PASS stage6_dev4 bench: iters=20 %s [rust=%.1fms blood=%.1fms]"
                       bc (:ms rb) (:ms bb))))
    (finally
      (fs/delete-tree tmp-r)
      (fs/delete-tree tmp-b))))
