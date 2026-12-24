;; Paired, end-to-end release CLI measurements shared by the generated
;; project and the BBP macro fixtures. Keep hashes and oracles outside the
;; timer. A separate --stats run includes child RSS and warms the file cache.
(ns benchmarks.compare-compilers
  (:require [babashka.fs :as fs] [babashka.process :as p]
            [clojure.pprint :as pp] [clojure.string :as str]))

(defn await-command [proc timeout-ms args]
  (let [result (deref proc timeout-ms ::timeout)]
    (when (= result ::timeout)
      (let [handle (.toHandle (:proc proc))]
        (with-open [children (.descendants handle)]
          (doseq [child (.toArray children)] (.destroyForcibly child)))
        (.destroyForcibly handle))
      (throw (ex-info "Command watchdog expired; stopped owned process tree" {:command args})))
    result))

;; A command tree has no single getrusage high-water mark. For long
;; jobs measure overlap too. Sample only the compiler and its descendants
;; during the untimed invocation. Shared pages count once per process.
(defn tree-rss [handle]
  (let [pid (.pid handle)
        ids (with-open [children (.descendants handle)]
              (into [pid] (map #(.pid %)) (.toArray children)))
        {:keys [exit out err]} (p/sh "ps" "-o" "pid=,rss=" "-p" (str/join "," ids))]
    (when (and (not (zero? exit)) (.isAlive handle))
      (throw (ex-info (str "Could not measure compiler RSS. " err) {:exit exit})))
    (let [rows (for [[_ id kib] (re-seq #"(?m)^\h*(\d+)\h+(\d+)\h*$" out)]
                 [(parse-long id) (* 1024 (parse-long kib))])
          compiler (some #(when (= pid (first %)) (second %)) rows)]
      (when compiler
        {:bytes (reduce + (map second rows))
         :compiler-bytes compiler
         :children (dec (count rows))}))))

(defn sample-tree [proc interval-ms]
  (let [handle (.toHandle (:proc proc))]
    (loop [peak nil n 0]
      (if (.isAlive handle)
        (let [row (tree-rss handle)]
          (when (.isAlive handle) (Thread/sleep interval-ms))
          (recur (if (> (get row :bytes 0) (get peak :bytes 0)) row peak)
                 (if row (inc n) n)))
        {:samples n :pause-ms interval-ms :peak peak}))))

(defn command [dir {:keys [sample-tree-ms] :as opts} args]
  (let [proc (p/process (vec args) (merge {:dir (str dir) :out :string :err :string :continue true}
                                           (dissoc opts :sample-tree-ms)))
        sampler (when sample-tree-ms (future (sample-tree proc sample-tree-ms)))
        result (cond-> (await-command proc 300000 args)
                 sampler (assoc :sampled-tree @sampler))]
    (when-not (zero? (:exit result))
      (throw (ex-info (:err result) {:command args :exit (:exit result)})))
    result))

(defn run [dir & cmd]
  (str/trim (:out (command dir {} cmd))))

(defn sha256 [file]
  (format "%064x" (java.math.BigInteger. 1 (.digest (java.security.MessageDigest/getInstance "SHA-256")
                                                  (fs/read-all-bytes file)))))

(defn expect [value expected context]
  (when (not= value expected)
    (throw (ex-info (str "Mismatch in " context) {:expected expected :actual value}))))

(defn median [samples]
  (let [v (vec (sort samples)) n (count v)]
    (/ (+ (v (quot n 2)) (v (quot (dec n) 2))) 2.0)))

(defn counter [stats key]
  (some-> (re-find (re-pattern (str "(?m)^" (java.util.regex.Pattern/quote key) " ([0-9]+)$"))
                   stats)
          second parse-long))

(defn memory [stats]
  {:compiler-bytes (counter stats "memory.peak-rss-bytes")
   :child-bytes (counter stats "memory.child-peak-rss-bytes")
   :peak-children (counter stats "memory.peak-children")})

(defn with-peak [engine {:keys [compiler-bytes child-bytes peak-children] :as m}]
  ;; Only a BBP build reports engine children, even when the count is zero.
  (when (and (= engine :v8) (or child-bytes peak-children))
    (throw (ex-info "Expected a V8 compiler, got BBP child counters" {:stats m})))
  (when-not (and (pos? (or compiler-bytes 0))
                 (or (= engine :v8)
                     (and (some? child-bytes) (some? peak-children)
                          (or (and (zero? child-bytes) (zero? peak-children))
                              (and (pos? child-bytes) (pos? peak-children))))))
    (throw (ex-info "Missing process RSS in --stats" {:engine engine :stats m})))
  ;; Conservative upper bound. The largest child might never have
  ;; overlapped any other child or the compiler at their respective peaks.
  (assoc m :peak-sum (+ compiler-bytes (* (or child-bytes 0) (or peak-children 0)))))

(defn compile-once [{:keys [project flags stats-dir sample-tree-ms verify-trace]}
                    engine binary out jobs stats?]
  (let [trace (when (and stats? verify-trace)
                (fs/create-dirs stats-dir)
                (fs/absolutize (fs/path stats-dir (str (name engine) "-" jobs ".tsv"))))
        args (cond-> (into [binary] flags)
               true (conj "--jobs" (str jobs))
               stats? (conj "--stats")
               trace (conj "--stats-file" (str trace)))
        start (System/nanoTime)
        {:keys [err sampled-tree]} (command project {:out (fs/file out)
                                                   :sample-tree-ms (when stats? sample-tree-ms)} args)
        elapsed (- (System/nanoTime) start)]
    (if stats?
      (do
        (when stats-dir
          (fs/create-dirs stats-dir)
          ;; Both executables may be named light-cljs in separate target directories.
          (spit (fs/file stats-dir (str (name engine) "-" jobs ".stats")) err))
        (cond-> (assoc (memory err)
                       :calls (counter err "macro-calls")
                       :namespaces (counter err "namespaces"))
          trace (assoc :trace (verify-trace trace err))
          sampled-tree (assoc :sampled-tree sampled-tree)))
      (/ elapsed 1000000.0))))

(defn measure [{:keys [bins rounds verify] :as params} out jobs]
  (let [stats (into {}
                    (for [engine [:v8 :bbp]
                          :let [m (compile-once params engine (bins engine) out jobs true)]]
                      (do
                        (verify out engine)
                        [engine (assoc (with-peak engine m) :sha256 (sha256 out))])))
        expected (get-in stats [:v8 :sha256])
        _ (doseq [k [:sha256 :calls :namespaces]]
            (expect (get-in stats [:bbp k]) (get-in stats [:v8 k]) [jobs k]))
        samples (mapv (fn [i]
                        (let [order (if (even? i) [:v8 :bbp] [:bbp :v8])
                              row (reduce (fn [r engine]
                                            (let [ms (compile-once params engine (bins engine) out jobs false)]
                                              (expect (sha256 out) expected [jobs i engine])
                                              (assoc r engine ms))) {:first (first order)} order)]
                          (println (format "%d jobs, pair %d   V8 %.1f ms   BBP %.1f ms"
                                           jobs (inc i) (:v8 row) (:bbp row)))
                          (flush)
                          row))
                      (range rounds))
        medians (into {} (for [engine [:v8 :bbp]] [engine (median (map engine samples))]))]
    (println "Median ms" medians "peak sum bytes" (update-vals stats :peak-sum))
    {:jobs jobs :memory-runs stats :samples-ms samples :median-ms medians}))

(defn compare! [{:keys [bins project flags output jobs rounds metadata] :as params}]
  (when-not (and (every? pos-int? jobs) (pos-int? rounds) (seq jobs))
    (throw (ex-info "Jobs and pair counts must be positive integers" {})))
  (fs/with-temp-dir [tmp {:prefix "bbp-compare-"}]
    (let [out (fs/file tmp "main.mjs")
          report (merge metadata
                        {:flags flags :binary-sha256 (update-vals bins sha256)
                         :platform (run project "uname" "-sm")
                         :measurements (mapv #(measure params out %) jobs)})]
      (spit (str output) (with-out-str (pp/pprint report)))
      report)))

;; Run a cold comparison on a local source tree with the same command
;; line on both sides. The fixtures that load this file add their own
;; independent semantic oracles.
(defn main [[project v8 bbp output jobs pairs & flags]]
  (when (or (not= "--" (first flags)) (nil? (second flags))
            (some #{"--jobs" "--stats" "--stats-file" "--out-dir" "--output-to" "--cache-dir"} flags))
    (throw (ex-info "Usage: bb benchmarks/compare-compilers.bb PROJECT V8-BINARY BBP-BINARY OUT.edn JOBS PAIRS -- COMPILE-FLAGS..." {})))
  (let [bins (update-vals {:v8 v8 :bbp bbp} #(str (fs/absolutize %)))
        options (into ["compile" "--no-cache"] (remove #{"--no-cache"} (rest flags)))]
    (compare! {:bins bins :project (fs/absolutize project)
               :flags options :output output :sample-tree-ms 20
               :jobs (mapv parse-long (str/split jobs #","))
               :rounds (parse-long pairs)
               :verify (fn [out engine]
                         (when (zero? (fs/size out))
                           (throw (ex-info "Expected JavaScript on stdout" {:engine engine})))
                         (run (fs/parent out) "node" "--check" "main.mjs"))})))

(when (= (fs/absolutize *file*) (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
