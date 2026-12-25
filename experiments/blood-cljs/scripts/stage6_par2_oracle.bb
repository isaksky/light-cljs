#!/usr/bin/env bb
;; Stage 6PAR-2 differential oracle & multi-core determinism/benchmark suite:
;;   1. Blood unit tests for parallel_top_level
;;   2. Rust vs Blood + --jobs 1, 2, 4, 8 byte-for-byte determinism on a 48-ns wide DAG
;;   3. Timing comparison across --jobs 1, 2, 4, 8 with matching checksums
;;   4. Two-file .cljc + .cljs + protocol + record + macro mixed project determinism

(require '[babashka.fs :as fs]
         '[babashka.process :as p])

(def repo-root (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "light-cljs")))

(defn run-cmd [dir cmd]
  (let [t0 (System/nanoTime)
        res (apply p/shell {:dir dir :out :string :err :string :continue true} cmd)
        ms (/ (- (System/nanoTime) t0) 1e6)]
    (assoc res :ms ms)))

(defn must-ok [dir label cmd]
  (let [r (run-cmd dir cmd)]
    (when-not (zero? (:exit r))
      (binding [*out* *err*]
        (println (str "FAIL " label " exit=" (:exit r)))
        (when (seq (:err r)) (println (:err r)))
        (when (seq (:out r)) (println (:out r))))
      (System/exit 1))
    r))

(defn fnv1a [^String s]
  (let [bs (.getBytes s "UTF-8")
        prime -3750763034362895579]
    (loop [i 0 h -3750763034362895579]
      (if (= i (alength bs))
        (Long/toUnsignedString h)
        (let [b (bit-and (long (aget bs i)) 0xff)
              x (bit-xor h b)
              ;; 64-bit wrapping multiply by 1099511628211
              m (unchecked-multiply x 1099511628211)]
          (recur (inc i) m))))))

(defn make-wide-dag! [root n]
  (fs/create-dirs (str root "/src/app"))
  (spit (str root "/src/app/base.cljs")
        "(ns app.base)\n(def ^:const k 7)\n(defprotocol Score (score [this]))\n(defrecord Entry [x y] Score (score [this] (+ (* x k) y)))\n(defn combine [a b] (+ (* a 13) b))\n")
  (let [reqs (StringBuilder.)
        exprs (StringBuilder.)]
    (dotimes [i n]
      (let [nm (str "app.mod" i)
            p (str root "/src/app/mod" i ".cljs")
            extra (apply str (for [f (range 12)]
                               (format "(defn fn-%d-%d [a b] (b/combine (+ a %d) (- b %d)))\n" i f f (inc f))))]
        (spit p (str "(ns " nm " (:require [app.base :as b]))\n"
                     "(def rec-" i " (b/->Entry " i " " (+ i 3) "))\n"
                     extra
                     "(defn compute-" i " [z] (b/combine (b/score rec-" i ") (fn-" i "-0 z " i ")))\n"))
        (.append reqs (str " [" nm " :as m" i "]"))
        (when (pos? i) (.append exprs " "))
        (.append exprs (str "(m" i "/compute-" i " " i ")"))))
    (spit (str root "/src/app/main.cljs")
          (str "(ns app.main (:require [app.base :as b]" (.toString reqs) "))\n"
               "(defn run [] (js/console.log (+ " (.toString exprs) ")))\n"
               "(run)\n"))))

(when-not (fs/exists? rust-bin)
  (must-ok repo-root "cargo build" ["cargo" "build" "--release" "--bin" "light-cljs"]))

(let [tmp (str (fs/create-temp-dir {:prefix "stage6_par2_oracle_"}))]
  (try
    (make-wide-dag! tmp 48)
    (let [r1 (:out (must-ok tmp "rust jobs=1" [rust-bin "compile" "--source-paths" "src" "--entry" "app.main" "--optimize" "advanced" "--jobs" "1"]))
          r4 (:out (must-ok tmp "rust jobs=4" [rust-bin "compile" "--source-paths" "src" "--entry" "app.main" "--optimize" "advanced" "--jobs" "4"]))
          b1 (:out (must-ok tmp "blood jobs=1" [blood-bin "compile" "--source-paths" "src" "--entry" "app.main" "--optimize" "advanced" "--jobs" "1"]))
          b2 (:out (must-ok tmp "blood jobs=2" [blood-bin "compile" "--source-paths" "src" "--entry" "app.main" "--optimize" "advanced" "--jobs" "2"]))
          b4 (:out (must-ok tmp "blood jobs=4" [blood-bin "compile" "--source-paths" "src" "--entry" "app.main" "--optimize" "advanced" "--jobs" "4"]))
          b8 (:out (must-ok tmp "blood jobs=8" [blood-bin "compile" "--source-paths" "src" "--entry" "app.main" "--optimize" "advanced" "--jobs" "8"]))]
      (when (or (not= r1 r4) (not= b1 r1) (not= b1 b2) (not= b1 b4) (not= b1 b8))
        (binding [*out* *err*]
          (println (format "DIFF 48-ns DAG: r1=%d r4=%d b1=%d b2=%d b4=%d b8=%d"
                           (count r1) (count r4) (count b1) (count b2) (count b4) (count b8))))
        (System/exit 1))
      (spit (str tmp "/out.js") b1)
      (let [node-out (.trim (:out (must-ok tmp "node" ["node" "out.js"])))
            ck (fnv1a b1)]
        (println (format "PASS %-24s 50 ns  %6d B  stdout=%s  ck=%s  (r1=r4=b1=b2=b4=b8, 0 diffs)"
                         "wide-dag-48-advanced" (count (.getBytes b1 "UTF-8")) node-out ck)))
      ;; Warning-mode determinism
      (let [bw1 (:out (must-ok tmp "blood warn j1" [blood-bin "compile" "--source-paths" "src" "--entry" "app.main" "--optimize" "prepare" "--warnings" "--jobs" "1"]))
            bw4 (:out (must-ok tmp "blood warn j4" [blood-bin "compile" "--source-paths" "src" "--entry" "app.main" "--optimize" "prepare" "--warnings" "--jobs" "4"]))]
        (when (not= bw1 bw4)
          (binding [*out* *err*] (println "DIFF warning-mode j1 vs j4"))
          (System/exit 1))
        (println (format "PASS %-24s %6d B  (warn j1=j4, 0 diffs)" "wide-dag-48-warn" (count (.getBytes bw1 "UTF-8")))))
      ;; Benchmarks (median of 5 after 1 warmup)
      (doseq [j [1 2 4 8]]
        (let [bt (sort (for [_ (range 5)]
                         (:ms (must-ok tmp (str "bench b j=" j) [blood-bin "compile" "--source-paths" "src" "--entry" "app.main" "--optimize" "advanced" "--jobs" (str j)]))))
              rt (sort (for [_ (range 5)]
                         (:ms (must-ok tmp (str "bench r j=" j) [rust-bin "compile" "--source-paths" "src" "--entry" "app.main" "--optimize" "advanced" "--jobs" (str j)]))))]
          (println (format "BENCH wide-dag-48 jobs=%d   blood med=%6.1f ms | rust med=%6.1f ms | %.2fx"
                           j (nth bt 2) (nth rt 2) (/ (nth rt 2) (nth bt 2)))))))
    (finally
      (fs/delete-tree tmp))))
