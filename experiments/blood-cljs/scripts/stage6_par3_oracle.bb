(require '[babashka.process :refer [shell]]
         '[babashka.fs :as fs]
         '[clojure.string :as str])
(import '[java.io ByteArrayOutputStream]
        '[java.util.zip GZIPOutputStream])

(defn gzip-size [^bytes bs]
  (let [baos (ByteArrayOutputStream.)]
    (with-open [gz (GZIPOutputStream. baos)]
      (.write gz bs))
    (.size baos)))

(def strict-bytes? (some #(= "--strict-bytes" %) *command-line-args*))

(def repo-root (str (fs/cwd)))
(def blood-bin (str (fs/path repo-root "experiments/blood-cljs/target/blood_cljs")))
(def rust-bin (str (fs/path repo-root "target/release/light-cljs")))

(defn run-cmd [cmd opts]
  (let [res (apply shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when (not= 0 (:exit res))
      (println "FAIL" (str/join " " cmd) "exit=" (:exit res))
      (println (:err res))
      (println (:out res))
      (System/exit 1))
    res))

(defn fnv1a-64 [^bytes bs]
  (let [prime (unchecked-long 1099511628211)]
    (loop [i 0
           h (unchecked-long -3750763034362895579)]
      (if (< i (alength bs))
        (let [b (bit-and (long (aget bs i)) 0xff)]
          (recur (inc i) (unchecked-multiply (bit-xor h b) prime)))
        (Long/toUnsignedString h)))))

(defn median [xs]
  (let [s (sort xs)
        n (count s)]
    (nth s (quot n 2))))

(defn bench-ms [bin args cwd n]
  (let [times (for [_ (range n)]
                (let [t0 (System/nanoTime)
                      _ (run-cmd (into [bin] args) {:dir cwd})
                      t1 (System/nanoTime)]
                  (/ (- t1 t0) 1e6)))]
    (median times)))

(defn generate-heavy-project [dir n-ns]
  (fs/create-dirs (fs/path dir "src/par3"))
  (dotimes [i n-ns]
    (let [dep-str (if (>= i 2)
                    (format " (:require [par3.m%d :as d0] [par3.m%d :as d1])" (quot (- i 1) 2) (quot (- i 2) 2))
                    "")
          dep-call (if (>= i 2)
                     "(+ (d0/entry-val x) (d1/entry-val x))"
                     "x")
          sb (StringBuilder.)]
      (.append sb (format "(ns par3.m%d%s)\n" i dep-str))
      (.append sb (format "(defprotocol P%d (pv%d [this v]))\n" i i))
      (.append sb (format "(defrecord R%d [a b] P%d (pv%d [this v] (+ a b v)))\n" i i i))
      (dotimes [k 12]
        (.append sb
                 (format "(defn fn-%d [x] (let [a (+ x %d) b (* a 3)] (loop [j 0 acc 0] (if (< j 5) (recur (+ j 1) (+ acc b j)) acc))))\n"
                         k (+ i k))))
      (.append sb
               (format "(defn entry-val [x] (let [r (->R%d %d x)] (+ (pv%d r %s) (fn-0 x) (fn-5 x) (fn-11 x))))\n"
                       i (+ i 1) i dep-call))
      (spit (str (fs/path dir (format "src/par3/m%d.cljs" i))) (.toString sb))))
  (let [reqs (str/join " " (for [i (range (- n-ns 4) n-ns)]
                             (format "[par3.m%d :as tail%d]" i i)))
        adds (str/join " " (for [i (range (- n-ns 4) n-ns)]
                             (format "(tail%d/entry-val %d)" i (+ i 1))))]
    (spit (str (fs/path dir "src/par3/main.cljs"))
          (format "(ns par3.main (:require %s))\n(js/console.log (+ %s))\n" reqs adds))))

(when-not (fs/exists? rust-bin)
  (println "Building Rust light-cljs...")
  (run-cmd ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root}))

(let [tmp (str (fs/create-temp-dir {:prefix "blood-par3-oracle-"}))]
  (try
    (let [n-ns 24
          proj (str (fs/path tmp "proj"))]
      (generate-heavy-project proj n-ns)
      (let [run-one (fn [bin _tag jobs warn?]
                      (let [args (if warn?
                                   ["compile" "--source-paths" "src" "--entry" "par3.main" "--optimize" "prepare" "--warnings" "--jobs" (str jobs)]
                                   ["compile" "--source-paths" "src" "--entry" "par3.main" "--optimize" "advanced" "--jobs" (str jobs)])]
                        (.getBytes ^String (:out (run-cmd (into [bin] args) {:dir proj})) "UTF-8")))
            out-file (fn [tag] (str (fs/path tmp (str tag ".js"))))
            r1 (run-one rust-bin "r1" 1 false)
            r4 (run-one rust-bin "r4" 4 false)
            b1 (run-one blood-bin "b1" 1 false)
            b2 (run-one blood-bin "b2" 2 false)
            b4 (run-one blood-bin "b4" 4 false)
            b8 (run-one blood-bin "b8" 8 false)
            ck (fn [^bytes bs] (fnv1a-64 bs))
            checks [["r1=r4" r1 r4] ["b1=b2" b1 b2] ["b1=b4" b1 b4] ["b1=b8" b1 b8]]]
        (doseq [[label a b] checks]
          (when (not= (seq a) (seq b))
            (println "DIFF" label "lenA=" (alength ^bytes a) "lenB=" (alength ^bytes b))
            (System/exit 1)))
        (let [exact? (= (seq r1) (seq b1))
              r-raw (alength ^bytes r1)
              b-raw (alength ^bytes b1)
              r-gz (when-not exact? (gzip-size r1))
              b-gz (when-not exact? (gzip-size b1))]
          (when (and (not exact?) strict-bytes?)
            (println "DIFF r1=b1 lenA=" r-raw "lenB=" b-raw)
            (System/exit 1))
          (when (and (not exact?) (or (> b-raw r-raw) (> b-gz r-gz)))
            (println (format "REGRESSION r1 vs b1 raw=%d>%d or gz=%d>%d" b-raw r-raw b-gz r-gz))
            (System/exit 1))
          (fs/write-bytes (out-file "r1") r1)
          (fs/write-bytes (out-file "b4") b4)
          (let [r-out (str/trim (:out (run-cmd ["node" (out-file "r1")] {:dir proj})))
                b-out (str/trim (:out (run-cmd ["node" (out-file "b4")] {:dir proj})))]
            (when (not= r-out b-out)
              (println "NODE STDOUT MISMATCH rust=" r-out "blood=" b-out)
              (System/exit 1))
            (println (format "PASS heavy-defn-24-advanced  %d ns  %d B  stdout=%s  ck=%s  [%s%s] (r1=r4, b1=b2=b4=b8, 0 diffs)"
                             (inc n-ns) b-raw b-out (ck b1)
                             (if exact? "byte-exact" "smaller-than-rust")
                             (if exact? "" (format " raw=%d<=%d gz=%d<=%d" b-raw r-raw b-gz r-gz))))))
        (let [w1 (run-one blood-bin "bw1" 1 true)
              w4 (run-one blood-bin "bw4" 4 true)]
          (when (not= (seq w1) (seq w4))
            (println "DIFF bw1!=bw4")
            (System/exit 1))
          (println (format "PASS heavy-defn-24-warn      %d B  (warn j1=j4, 0 diffs)" (alength ^bytes w1))))
        (doseq [j [1 2 4 8]]
          (let [args ["compile" "--source-paths" "src" "--entry" "par3.main" "--optimize" "advanced" "--jobs" (str j)]
                bms (bench-ms blood-bin args proj 5)
                rms (bench-ms rust-bin args proj 5)]
            (println (format "BENCH heavy-defn-24 jobs=%d  blood med=%6.1f ms | rust med=%6.1f ms | %.2fx"
                             j bms rms (/ rms bms)))))))
    (finally
      (fs/delete-tree tmp))))
