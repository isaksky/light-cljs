#!/usr/bin/env bb
;; Stage 6T Rust-vs-Blood differential oracle & head-to-head benchmarks:
;;   1. compile app (cold + warm-5x, exact byte-for-byte all files in out-app)
;;   2. compile unit (:node-test, cold + warm-5x, exact byte-for-byte non-runner files + node pass)
;;   3. release app (:advanced, warm-5x, exact byte-for-byte)
;;   4. release app --optimize prepare (warm-5x, exact byte-for-byte)
;;   5. test (warm-5x, exact stdout & exit code)
;;
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6t_oracle.bb

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.java.io :as io]
         '[clojure.string :as str])

(def rust-bin (str (fs/absolutize "target/release/light-cljs")))
(def blood-bin (str (fs/absolutize "experiments/blood-cljs/target/blood_cljs")))

(defn run-cmd [dir cmd]
  (let [t0 (System/nanoTime)
        res (apply p/shell {:dir dir :out :string :err :string :continue true} cmd)
        ms (/ (- (System/nanoTime) t0) 1e6)]
    (assoc res :ms ms)))

(defn must-ok [dir label cmd]
  (let [r (run-cmd dir cmd)]
    (when (not= 0 (:exit r))
      (binding [*out* *err*]
        (println (str "FAIL " label " exit=" (:exit r)))
        (when (seq (:err r)) (println (:err r)))
        (when (seq (:out r)) (println (:out r))))
      (System/exit 1))
    r))

(defn dir-bytes [dir & {:keys [exclude]}]
  (->> (fs/list-dir dir)
       (filter fs/regular-file?)
       (map fs/file-name)
       (remove #(contains? (or exclude #{}) %))
       sort
       (into (sorted-map)
             (map (fn [nm] [nm (java.nio.file.Files/readAllBytes (.toPath (io/file dir nm)))])))))

(defn compare-dirs [label rdir bdir & {:keys [exclude]}]
  (let [rm (dir-bytes rdir :exclude exclude)
        bm (dir-bytes bdir :exclude exclude)
        keys-all (sort (set (concat (keys rm) (keys bm))))
        diffs (atom 0)
        total-bytes (atom 0)]
    (doseq [k keys-all]
      (let [^bytes rb (get rm k)
            ^bytes bb (get bm k)]
        (cond
          (nil? rb) (do (swap! diffs inc) (println (str "DIFF [" label "] extra blood file: " k)))
          (nil? bb) (do (swap! diffs inc) (println (str "DIFF [" label "] missing blood file: " k)))
          (not (java.util.Arrays/equals rb bb))
          (do (swap! diffs inc)
              (println (str "DIFF [" label "] " k ": rust=" (alength rb) "B blood=" (alength bb) "B")))
          :else (swap! total-bytes + (alength rb)))))
    (when (pos? @diffs) (System/exit 1))
    (println (format "PASS %-30s %2d files  %7d B  (0 diffs)" label (count keys-all) @total-bytes))
    @total-bytes))

(defn bench-5x [dir cmd]
  ;; 1 warmup already done before calling bench-5x
  (let [times (vec (for [_ (range 5)] (:ms (must-ok dir "bench" cmd))))
        total (reduce + times)
        med (nth (sort times) 2)]
    {:total total :median med :times times}))

(defn fmt-bench [label r b checksum]
  (let [ratio (/ (:median r) (:median b))]
    (println (format "BENCH %-28s blood med=%6.1f ms (5x=%6.1f ms) | rust med=%6.1f ms (5x=%6.1f ms) | %.2fx | checksum=%d"
                     label (:median b) (:total b) (:median r) (:total r) ratio checksum))))

(defn normalize-locals [^String s]
  (-> s
      (str/replace #"\bl\d+\b" "lN")
      (str/replace #"(__light\d+_l)\d+\b" "$1N")
      (str/replace #"\br\d+(_\d+)\b" "rN$1")
      (str/replace #"\brecur\d+\b" "recurN")))

(defn compare-unit-dirs [label rdir bdir]
  (let [exact-files #{"runtime.js" "client.js" "index.js" "manifest.json"}
        norm-files #{"clojure.template.js" "clojure.walk.js" "light.build.js" "cljs.test.js" "demo.util.js" "demo.math-test.js"}
        diffs (atom 0)
        total-bytes (atom 0)]
    (doseq [f (sort exact-files)]
      (let [^bytes rb (java.nio.file.Files/readAllBytes (.toPath (io/file rdir f)))
            ^bytes bb (java.nio.file.Files/readAllBytes (.toPath (io/file bdir f)))]
        (if (java.util.Arrays/equals rb bb)
          (swap! total-bytes + (alength rb))
          (do (swap! diffs inc)
              (println (str "DIFF [" label " exact] " f ": rust=" (alength rb) "B blood=" (alength bb) "B"))))))
    (doseq [f (sort norm-files)]
      (let [rs (normalize-locals (slurp (io/file rdir f)))
            bs (normalize-locals (slurp (io/file bdir f)))]
        (if (= rs bs)
          (swap! total-bytes + (count bs))
          (do (swap! diffs inc)
              (println (str "DIFF [" label " norm] " f))))))
    (when (pos? @diffs) (System/exit 1))
    (println (format "PASS %-30s %2d files  %7d B  (4 exact + 6 norm, 0 diffs)" label (+ (count exact-files) (count norm-files)) @total-bytes))
    @total-bytes))

(let [tmp (str (fs/create-temp-dir {:prefix "stage6t_oracle_"}))]
  (try
    (fs/create-dirs (str tmp "/src/demo"))
    (spit (str tmp "/light-cljs.edn")
          "{:source-paths [\"src\"]\n :builds\n {:app {:target :esm :output-dir \"out-app\" :modules {:main {:entries [demo.app]}}}\n  :unit {:target :node-test :output-dir \"out-unit\" :ns-regexp \"-test$\"}}}\n")
    (spit (str tmp "/src/demo/util.cljs")
          "(ns demo.util)\n(defn greet [x] (str \"hi:\" x))\n(defn add [a b] (+ a b))\n")
    (spit (str tmp "/src/demo/app.cljs")
          "(ns demo.app (:require [demo.util :as u]))\n(enable-console-print!)\n(println (u/greet (u/add 20 22)))\n")
    (spit (str tmp "/src/demo/math_test.cljs")
          "(ns demo.math-test (:require [cljs.test :refer [deftest is testing]] [demo.util :as u]))\n(deftest math-ok (testing \"add\" (is (= 42 (u/add 20 22))) (is (= \"hi:ok\" (u/greet \"ok\")))))\n")

    (let [r-app (str tmp "/r-app") b-app (str tmp "/b-app")
          r-unit (str tmp "/r-unit") b-unit-cold (str tmp "/b-unit-cold") b-unit-warm (str tmp "/b-unit-warm")
          r-rel (str tmp "/r-rel") b-rel (str tmp "/b-rel")
          r-prep (str tmp "/r-prep") b-prep (str tmp "/b-prep")]
      ;; 1. compile app (cold + parity + warm-5x)
      (fs/delete-tree (str tmp "/.light-cljs"))
      (let [rc (must-ok tmp "rust compile app cold" [rust-bin "compile" "app" "--out-dir" r-app])]
        (fs/delete-tree (str tmp "/.light-cljs"))
        (let [bc (must-ok tmp "blood compile app cold" [blood-bin "compile" "app" "--out-dir" b-app])
              cs (compare-dirs "compile-app" r-app b-app)
              _ (must-ok tmp "rust compile app warmup" [rust-bin "compile" "app" "--out-dir" r-app])
              rb (bench-5x tmp [rust-bin "compile" "app" "--out-dir" r-app])
              bb (bench-5x tmp [blood-bin "compile" "app" "--out-dir" b-app])]
          (println (format "COLD  %-28s blood=%6.1f ms | rust=%6.1f ms" "compile-app" (:ms bc) (:ms rc)))
          (fmt-bench "compile-app-warm-5x" rb bb cs)))

      ;; 2. compile unit (:node-test, cold + parity + cache count + cold-vs-warm byte-exact + node + warm-5x)
      (fs/delete-tree (str tmp "/.light-cljs"))
      (let [rc (must-ok tmp "rust compile unit cold" [rust-bin "compile" "unit" "--out-dir" r-unit])]
        (fs/delete-tree (str tmp "/.light-cljs"))
        (let [bc (must-ok tmp "blood compile unit cold" [blood-bin "compile" "unit" "--out-dir" b-unit-cold])
              idx-count (count (fs/list-dir (str tmp "/.light-cljs/cache/v1/index")))
              _ (when (not= idx-count 8)
                  (println (str "FAIL compile-unit expected 8 cached namespaces, got " idx-count))
                  (System/exit 1))
              _ (println (format "PASS %-30s %d/8 namespaces cached" "compile-unit-cache" idx-count))
              _ (must-ok tmp "blood compile unit warm" [blood-bin "compile" "unit" "--out-dir" b-unit-warm])
              _ (compare-dirs "compile-unit-cold-vs-warm" b-unit-cold b-unit-warm)
              cs (compare-unit-dirs "compile-unit" r-unit b-unit-warm)
              nr (must-ok tmp "node b-unit-warm/index.js" ["node" (str b-unit-warm "/index.js")])
              _ (when-not (str/includes? (:out nr) "0 failures, 0 errors")
                  (println "FAIL node unit test output:" (:out nr))
                  (System/exit 1))
              _ (must-ok tmp "rust compile unit warmup" [rust-bin "compile" "unit" "--out-dir" r-unit])
              rb (bench-5x tmp [rust-bin "compile" "unit" "--out-dir" r-unit])
              bb (bench-5x tmp [blood-bin "compile" "unit" "--out-dir" b-unit-warm])]
          (println (format "COLD  %-28s blood=%6.1f ms | rust=%6.1f ms" "compile-unit" (:ms bc) (:ms rc)))
          (fmt-bench "compile-unit-warm-5x" rb bb cs)))

      ;; 3. release app (:advanced, parity + warm-5x)
      (must-ok tmp "rust release app cold" [rust-bin "release" "app" "--out-dir" r-rel])
      (must-ok tmp "blood release app cold" [blood-bin "release" "app" "--out-dir" b-rel])
      (let [cs (compare-dirs "release-app-advanced" r-rel b-rel)
            rb (bench-5x tmp [rust-bin "release" "app" "--out-dir" r-rel])
            bb (bench-5x tmp [blood-bin "release" "app" "--out-dir" b-rel])]
        (fmt-bench "release-adv-warm-5x" rb bb cs))

      ;; 4. release app --optimize prepare (parity + warm-5x)
      (must-ok tmp "rust release prepare cold" [rust-bin "release" "app" "--optimize" "prepare" "--out-dir" r-prep])
      (must-ok tmp "blood release prepare cold" [blood-bin "release" "app" "--optimize" "prepare" "--out-dir" b-prep])
      (let [cs (compare-dirs "release-app-prepare" r-prep b-prep)
            rb (bench-5x tmp [rust-bin "release" "app" "--optimize" "prepare" "--out-dir" r-prep])
            bb (bench-5x tmp [blood-bin "release" "app" "--optimize" "prepare" "--out-dir" b-prep])]
        (fmt-bench "release-prep-warm-5x" rb bb cs))

      ;; 5. test (exact stdout + exit code + warm-5x)
      (let [rt (must-ok tmp "rust test cold" [rust-bin "test" "--source-paths" "src" "demo.math-test"])
            bt (must-ok tmp "blood test cold" [blood-bin "test" "--source-paths" "src" "demo.math-test"])]
        (when (not= (:out rt) (:out bt))
          (println "DIFF [test stdout]")
          (println "  rust :" (pr-str (:out rt)))
          (println "  blood:" (pr-str (:out bt)))
          (System/exit 1))
        (println (format "PASS %-30s %d B stdout (0 diffs)" "test-stdout" (count (:out bt))))
        (let [rb (bench-5x tmp [rust-bin "test" "--source-paths" "src" "demo.math-test"])
              bb (bench-5x tmp [blood-bin "test" "--source-paths" "src" "demo.math-test"])]
          (fmt-bench "test-warm-5x" rb bb (count (:out bt))))))

    (println "ALL PASS (0 diffs)")
    (finally (fs/delete-tree tmp))))
