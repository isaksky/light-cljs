#!/usr/bin/env bb
;; Stage 6PAR-4 differential oracle & parallel compile_cache benchmark suite:
;; 42-namespace project with macros, protocols, records, tests, and wide+deep DAG.
;; Verifies Rust vs Blood and --jobs 1, 2, 4, 8 byte-for-byte determinism across
;; cold, warm, and mixed (single mid-DAG edit) cached builds + median-of-5 benchmarks.

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])
(import '[java.io ByteArrayOutputStream]
        '[java.util.zip GZIPOutputStream])

(defn gzip-size [^bytes bs]
  (let [baos (ByteArrayOutputStream.)]
    (with-open [gz (GZIPOutputStream. baos)]
      (.write gz bs))
    (.size baos)))

(def strict-bytes? (some #(= "--strict-bytes" %) *command-line-args*))

(def repo-root (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "light-cljs")))

(defn run-cmd [dir cmd]
  (let [t0 (System/nanoTime)
        res (apply p/shell {:dir dir :out :string :err :string :continue true} cmd)
        ms (/ (- (System/nanoTime) t0) 1e6)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "FAIL" (str/join " " cmd) "exit=" (:exit res))
        (when (seq (:err res)) (println (:err res)))
        (when (seq (:out res)) (println (:out res))))
      (System/exit 1))
    (assoc res :ms ms)))

(defn fnv1a-64 [^bytes bs]
  (let [prime (unchecked-long 1099511628211)]
    (loop [i 0
           h (unchecked-long -3750763034362895579)]
      (if (< i (alength bs))
        (let [b (bit-and (long (aget bs i)) 0xff)]
          (recur (inc i) (unchecked-multiply (bit-xor h b) prime)))
        (Long/toUnsignedString h)))))

(defn median [xs]
  (let [s (sort xs)]
    (nth s (quot (count s) 2))))

(defn generate-project [root n-mods edit-idx edit-val]
  (fs/create-dirs (fs/path root "src" "par4"))
  (spit (str (fs/path root "src" "par4" "base.cljs"))
        "(ns par4.base)\n(def ^:const k 7)\n(defprotocol Score (score [this]))\n(defrecord Entry [x y] Score (score [this] (+ (* x k) y)))\n(defn combine [a b] (+ (* a 13) b))\n")
  (spit (str (fs/path root "src" "par4" "macros.cljs"))
        "(ns par4.macros)\n(defmacro wrap2 [x] `(+ (+ ~x 1) 1))\n")
  (let [reqs (StringBuilder.)
        exprs (StringBuilder.)]
    (dotimes [i n-mods]
      (let [v (if (= i edit-idx) edit-val (+ i 3))
            dep (if (>= i 4)
                  (format " [par4.m%d :as d%d]" (quot i 2) i)
                  "")
            dep-expr (if (>= i 4)
                       (format "(d%d/compute-%d z)" i (quot i 2))
                       "z")
            src (str "(ns par4.m" i " (:require [par4.base :as b] [par4.macros :refer [wrap2]]" dep "))\n"
                     "(def rec-" i " (b/->Entry " i " " v "))\n"
                     "(defn ^{:test (fn [] (pos? (b/score rec-" i ")))} compute-" i " [z] (wrap2 (b/combine (b/score rec-" i ") " dep-expr ")))\n")]
        (spit (str (fs/path root "src" "par4" (str "m" i ".cljs"))) src)
        (.append reqs (str " [par4.m" i " :as m" i "]"))
        (when (pos? i) (.append exprs " "))
        (.append exprs (str "(m" i "/compute-" i " " i ")"))))
    (spit (str (fs/path root "src" "par4" "main.cljs"))
          (str "(ns par4.main (:require [par4.base :as b]" (.toString reqs) "))\n"
               "(defn run [] (js/console.log (+ " (.toString exprs) ")))\n"
               "(run)\n"))))

(when-not (fs/exists? rust-bin)
  (run-cmd repo-root ["cargo" "build" "--release" "--bin" "light-cljs"]))

(let [tmp (str (fs/create-temp-dir {:prefix "stage6_par4_oracle_"}))]
  (try
    (let [n-mods 40
          proj (str (fs/path tmp "proj"))
          cache-dir (fn [tag] (str (fs/path tmp (str "cache-" tag))))
          compile-cached (fn [bin tag jobs]
                           (let [res (run-cmd proj [bin "release" "--entry" "par4.main" "--source-paths" "src"
                                                    "--jobs" (str jobs)
                                                    "--cache-dir" (cache-dir tag)])]
                             res))]
      (generate-project proj n-mods -1 0)
      ;; Cold Rust vs Blood across --jobs 1,2,4,8
      (let [r1 (compile-cached rust-bin "r1" 1)
            r4 (compile-cached rust-bin "r4" 4)
            b1 (compile-cached blood-bin "b1" 1)
            b2 (compile-cached blood-bin "b2" 2)
            b4 (compile-cached blood-bin "b4" 4)
            b8 (compile-cached blood-bin "b8" 8)
            bs (fn [r] (.getBytes ^String (:out r) "UTF-8"))]
        (doseq [[label a b] [["r1=r4" r1 r4] ["b1=b2" b1 b2] ["b1=b4" b1 b4] ["b1=b8" b1 b8]]]
          (when (not= (:out a) (:out b))
            (println "DIFF cold" label "lenA=" (count (:out a)) "lenB=" (count (:out b)))
            (System/exit 1)))
        (let [r1-bs (bs r1)
              b1-bs (bs b1)
              exact? (= (:out r1) (:out b1))
              r-raw (alength r1-bs)
              b-raw (alength b1-bs)
              r-gz (when-not exact? (gzip-size r1-bs))
              b-gz (when-not exact? (gzip-size b1-bs))]
          (when (and (not exact?) strict-bytes?)
            (println "DIFF cold r1=b1 lenA=" r-raw "lenB=" b-raw)
            (System/exit 1))
          (when (and (not exact?) (or (> b-raw r-raw) (> b-gz r-gz)))
            (println (format "REGRESSION cold r1 vs b1 raw=%d>%d or gz=%d>%d" b-raw r-raw b-gz r-gz))
            (System/exit 1))
          (spit (str tmp "/cold-r1.js") (:out r1))
          (spit (str tmp "/out.js") (:out b4))
          (let [r-out (str/trim (:out (run-cmd tmp ["node" "cold-r1.js"])))
                b-out (str/trim (:out (run-cmd tmp ["node" "out.js"])))
                ck (fnv1a-64 b1-bs)]
            (when (not= r-out b-out)
              (println "NODE STDOUT MISMATCH cold rust=" r-out "blood=" b-out)
              (System/exit 1))
            (println (format "PASS cache-cold-42ns   %d B  stdout=%s  ck=%s  [%s%s] (r1=r4, b1=b2=b4=b8, 0 diffs)"
                             b-raw b-out ck
                             (if exact? "byte-exact" "smaller-than-rust")
                             (if exact? "" (format " raw=%d<=%d gz=%d<=%d" b-raw r-raw b-gz r-gz))))))
        ;; Warm across --jobs 1,2,4,8
        (doseq [j [1 2 4 8]]
          (let [w (compile-cached blood-bin "b4" j)]
            (when (not= (:out w) (:out b1))
              (println "DIFF warm j=" j)
              (System/exit 1))))
        (println (format "PASS cache-warm-42ns   %d B  (b1=b2=b4=b8, 0 diffs)" (alength (bs b1))))

        ;; Mixed (single mid-DAG edit)
        (generate-project proj n-mods 20 999)
        (let [m1 (compile-cached blood-bin "b1" 1)
              m4 (compile-cached blood-bin "b4" 4)
              mr (compile-cached rust-bin "r1" 1)]
          (when (not= (:out m1) (:out m4))
            (println "DIFF mixed edit m1/m4")
            (System/exit 1))
          (let [mr-bs (bs mr)
                m1-bs (bs m1)
                exact? (= (:out mr) (:out m1))
                r-raw (alength mr-bs)
                b-raw (alength m1-bs)
                r-gz (when-not exact? (gzip-size mr-bs))
                b-gz (when-not exact? (gzip-size m1-bs))]
            (when (and (not exact?) strict-bytes?)
              (println "DIFF mixed edit mr/m1 lenA=" r-raw "lenB=" b-raw)
              (System/exit 1))
            (when (and (not exact?) (or (> b-raw r-raw) (> b-gz r-gz)))
              (println (format "REGRESSION mixed mr vs m1 raw=%d>%d or gz=%d>%d" b-raw r-raw b-gz r-gz))
              (System/exit 1))
            (spit (str tmp "/mixed-mr.js") (:out mr))
            (spit (str tmp "/mixed-m4.js") (:out m4))
            (let [r-out (str/trim (:out (run-cmd tmp ["node" "mixed-mr.js"])))
                  b-out (str/trim (:out (run-cmd tmp ["node" "mixed-m4.js"])))]
              (when (not= r-out b-out)
                (println "NODE STDOUT MISMATCH mixed rust=" r-out "blood=" b-out)
                (System/exit 1))
              (println (format "PASS cache-mixed-42ns  %d B  stdout=%s  [%s%s] (m1=m4, 0 diffs)"
                               b-raw b-out
                               (if exact? "byte-exact" "smaller-than-rust")
                               (if exact? "" (format " raw=%d<=%d gz=%d<=%d" b-raw r-raw b-gz r-gz)))))))

        ;; Restore clean project & benchmark warm & cold median of 5
        (generate-project proj n-mods -1 0)
        (doseq [j [1 2 4 8]]
          (let [wt-b (median (for [_ (range 5)] (:ms (compile-cached blood-bin "b4" j))))
                wt-r (median (for [_ (range 5)] (:ms (compile-cached rust-bin "r4" j))))]
            (println (format "BENCH cache-warm-42ns  jobs=%d  blood med=%6.1f ms | rust med=%6.1f ms | %.2fx"
                             j wt-b wt-r (/ wt-r wt-b)))))
        (doseq [j [1 4]]
          (let [ct-b (median (for [k (range 5)]
                               (let [d (str "cold-b-" j "-" k)]
                                 (fs/delete-tree (cache-dir d))
                                 (:ms (compile-cached blood-bin d j)))))
                ct-r (median (for [k (range 5)]
                               (let [d (str "cold-r-" j "-" k)]
                                 (fs/delete-tree (cache-dir d))
                                 (:ms (compile-cached rust-bin d j)))))]
            (println (format "BENCH cache-cold-42ns  jobs=%d  blood med=%6.1f ms | rust med=%6.1f ms | %.2fx"
                             j ct-b ct-r (/ ct-r ct-b)))))))
    (finally
      (fs/delete-tree tmp))))
