#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage6h1_oracle")))
(def rust-cli (str (fs/path repo-root "target" "release" "light-cljs")))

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

(println "Building Rust oracle & CLI...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs" "--example" "blood_stage6h1_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(def tmp (str (fs/real-path (fs/create-temp-dir {:prefix "light-cljs-s6h1-"}))))
(try
  ;; Suite 1: generated_names + error formats
  (let [b-out (:out (run-checked [blood-bin "stage6h1-names"] {:dir blood-dir}))
        r-out (:out (run-checked [rust-bin "names"] {:dir repo-root}))]
    (if (= b-out r-out)
      (println (format "PASS names         %4d lines, %6d bytes, 0 diffs" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
      (do (show-diff "names" b-out r-out) (System/exit 1))))

  ;; Suite 2: LCLJSOUT bidirectional byte-for-byte parity
  (let [r-out (:out (run-checked [rust-bin "outputs-write" tmp] {:dir repo-root}))
        b-out (:out (run-checked [blood-bin "stage6h1-outputs" tmp] {:dir blood-dir}))
        rv (str/trim (:out (run-checked [rust-bin "outputs-verify-blood" tmp] {:dir repo-root})))]
    (if (and (= b-out r-out) (= rv "rust-read-blood-out ok=1 files=2"))
      (println (format "PASS outputs       %4d lines, %6d bytes, 0 diffs | %s" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8")) rv))
      (do (show-diff "outputs" b-out r-out) (println "rv:" rv) (System/exit 1))))

  ;; Populate a real Rust persistent compiler cache on a 3-ns project
  (let [proj (str (fs/path tmp "proj"))
        rcache (str (fs/path tmp "rust-real-cache"))]
    (fs/create-dirs (fs/path proj "src" "app"))
    (spit (str (fs/path proj "src" "app" "util.cljs")) "(ns app.util)\n(defn inc2 [x] (+ x 2))\n")
    (spit (str (fs/path proj "src" "app" "mid.cljs")) "(ns app.mid (:require [app.util :as u]))\n(defn f [x] (u/inc2 x))\n")
    (spit (str (fs/path proj "src" "app" "main.cljs")) "(ns app.main (:require [app.mid :as m]))\n(println (m/f 5))\n")
    (run-checked [rust-cli "compile" "--entry" "app.main" "--source-paths" "src" "--cache-dir" rcache] {:dir proj})

    ;; Suite 3: Blood decodes+re-encodes EVERY real Rust LCLJSIDX byte-for-byte + verifies objects; Rust reads Blood store!
    (let [b-out (:out (run-checked [blood-bin "stage6h1-index" tmp] {:dir blood-dir}))
          r-out (:out (run-checked [rust-bin "verify-stores" tmp] {:dir repo-root}))
          b-lines (str/split-lines b-out)
          r-lines (str/split-lines r-out)
          b-cross (last b-lines)
          r-cross (first r-lines)
          b-trim (nth b-lines 1)
          b-pre (nth b-lines 0)
          r-blood (second r-lines)]
      (when-not (= b-pre "blood_pre look_ok=1 cand_len=3 obj_ok=1 idx_ok=3")
        (println "FAIL blood_pre:" b-pre) (System/exit 1))
      (when-not (= b-trim "blood_trim evicted=1 evicted_bytes=10 retained=2 retained_bytes=22 orphans=0")
        (println "FAIL blood_trim:" b-trim) (System/exit 1))
      (when-not (= r-blood "blood_store_from_rust entries=2 read_ok=2")
        (println "FAIL blood_store_from_rust:" r-blood) (System/exit 1))
      (when-not (and (str/includes? b-cross "snap_ns=")
                     (let [m1 (re-find #"idx=(\d+) byte_eq=(\d+) obj=(\d+)" b-cross)
                           m2 (re-find #"idx=(\d+) byte_eq=(\d+) obj=(\d+)" r-cross)]
                       (and m1 m2 (= m1 m2) (= (nth m1 1) (nth m1 2)))))
        (println "FAIL real-cache-cross\n  blood:" b-cross "\n  rust :" r-cross)
        (System/exit 1))
      (println (format "PASS index-cross   %s | %s" b-cross r-blood))))

  ;; Benchmarks
  (println "\n--- Stage 6H-1 Benchmarks ---")
  (println (:out (run-checked [blood-bin "stage6h1-bench" tmp] {:dir blood-dir})))
  (println (:out (run-checked [rust-bin "bench" tmp] {:dir repo-root})))
  (finally
    (fs/delete-tree tmp)))

(println "ALL STAGE 6H-1 ORACLE CHECKS PASSED (0 diffs)!")
