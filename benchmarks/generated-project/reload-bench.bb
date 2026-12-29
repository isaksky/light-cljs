#!/usr/bin/env bb
;; Replay a generated project's reload-plan.edn against light-cljs to benchmark
;; incremental release/dev rebuilds across leaf, mid-tier, hub, macro, and
;; multi-file edits. Restores every edited file on completion or interrupt.
;;
;; Usage:
;;   bb reload-bench.bb --light /path/to/light-cljs [OPTIONS]
;;   bb reload-bench.bb PROJECT-DIR --light /path/to/light-cljs [OPTIONS]
(ns generated-project.reload-bench
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.edn :as edn]
            [clojure.string :as str]))

(def usage
  "Usage: bb reload-bench.bb [PROJECT-DIR] --light BINARY [OPTIONS]
  --light BINARY      Path to light-cljs binary (required)
  --mode MODE         release (default) or dev (compile)
  --jobs N            Parallel jobs passed to light-cljs (default 1)
  --rounds N          Repetitions of the full reload plan (default 1)
  --verify-node       Run node run-light.mjs after each release step (default false)
  --out FILE          Write EDN summary to FILE
  --help              Show this help")

(defn parse-args [args]
  (loop [[a & more] args opts {:dir (str (fs/parent (fs/absolutize *file*)))
                               :mode "release" :jobs 1 :rounds 1 :verify-node false :out nil}]
    (cond
      (nil? a) (do (when-not (:light opts) (throw (ex-info (str "--light is required\n" usage) {})))
                   opts)
      (= a "--help") {:help true}
      (= a "--verify-node") (recur more (assoc opts :verify-node true))
      (= a "--light") (recur (rest more) (assoc opts :light (str (fs/absolutize (first more)))))
      (= a "--out") (recur (rest more) (assoc opts :out (str (fs/absolutize (first more)))))
      (= a "--mode") (let [v (first more)]
                       (when-not (#{"release" "dev"} v) (throw (ex-info "--mode must be release or dev" {})))
                       (recur (rest more) (assoc opts :mode v)))
      (= a "--jobs") (recur (rest more) (assoc opts :jobs (parse-long (first more))))
      (= a "--rounds") (recur (rest more) (assoc opts :rounds (parse-long (first more))))
      (str/starts-with? a "-") (throw (ex-info (str "Unknown option: " a "\n" usage) {}))
      :else (recur more (assoc opts :dir (str (fs/absolutize a)))))))

(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

(defn parse-rss-mb [err]
  (if mac?
    (some-> (re-find #"([0-9]+)  maximum resident set size" err) second parse-double (/ 1e6))
    (some-> (re-find #"Maximum resident set size \(kbytes\): ([0-9]+)" err) second parse-double (/ 1e3))))

(defn parse-cache-stats [err]
  (let [lines (str/split-lines (or err ""))
        in-stats (drop-while #(not (str/starts-with? (str/trim %) "light-cljs-stats ")) lines)]
    (if (empty? in-stats)
      {}
      (reduce (fn [m line]
                (let [s (str/trim line)]
                  (cond
                    (str/starts-with? s "[") (reduced m)
                    :else
                    (if-let [[_ k v] (re-matches #"(cache\.(?:hits|misses))\s+(\d+)" s)]
                      (assoc m k (parse-long v))
                      m))))
              {}
              (rest in-stats)))))

(defn timed-compile [dir bin mode jobs cache-dir]
  (let [cmd [bin (if (= mode "dev") "compile" "release") "bench"
             "--cache-dir" cache-dir "--jobs" (str jobs) "--stats"]
        t0 (System/nanoTime)
        r (apply process/sh {:dir dir} "/usr/bin/time" (if mac? "-l" "-v") cmd)
        t1 (System/nanoTime)]
    (when-not (zero? (:exit r))
      (throw (ex-info (str "Build failed: " (str/join " " cmd))
                      {:exit (:exit r) :err (:err r) :out (:out r)})))
    (let [cstats (parse-cache-stats (:err r))]
      {:ms (/ (- t1 t0) 1e6)
       :rss-mb (parse-rss-mb (:err r))
       :cache-hits (get cstats "cache.hits")
       :cache-misses (get cstats "cache.misses")})))

(defn apply-edit! [dir {:keys [path op find replace append]}]
  (let [f (str (fs/path dir path))
        src (slurp f)]
    (case op
      :replace (let [updated (str/replace-first src find replace)]
                 (when (= updated src)
                   (throw (ex-info "Edit target not found" {:path path :find find})))
                 (spit f updated))
      :append (spit f (str src append)))))

(defn median [xs]
  (let [v (vec (sort xs)) n (count v) h (quot n 2)]
    (if (odd? n) (v h) (/ (+ (v (dec h)) (v h)) 2.0))))

(defn main [args]
  (let [opts (parse-args args)]
    (when (:help opts) (println usage) (System/exit 0))
    (let [{:keys [dir light mode jobs rounds verify-node out]} opts
          plan-file (fs/file dir "reload-plan.edn")]
      (when-not (fs/exists? plan-file)
        (throw (ex-info (str "Missing reload-plan.edn in " dir " (generate with R1..R3)") {})))
      (let [plan (edn/read-string (slurp plan-file))
            steps (:steps plan)
            touched (distinct (mapcat #(map :path (:edits %)) steps))
            originals (into {} (map (fn [p]
                                      (let [fp (fs/path dir p)]
                                        [p {:bytes (fs/read-all-bytes fp)
                                            :mtime (fs/last-modified-time fp)}]))
                                    touched))
            restore! (fn []
                       (doseq [[p {:keys [bytes mtime]}] originals
                               :let [fp (fs/path dir p)]]
                         (fs/write-bytes fp bytes)
                         (fs/set-last-modified-time fp mtime)))
            hook (Thread. ^Runnable restore!)
            cache-dir (str (fs/path dir ".reload-bench-cache"))
            cache-base (str (fs/path dir ".reload-bench-cache.base"))]
        (.addShutdownHook (Runtime/getRuntime) hook)
        (try
          (fs/delete-tree cache-dir)
          (fs/delete-tree cache-base)
          (let [cold (timed-compile dir light mode jobs cache-dir)
                warm (timed-compile dir light mode jobs cache-dir)
                _ (fs/copy-tree cache-dir cache-base)
                results (atom [])]
            (println (format "Reload benchmark (%s, %s, --jobs %d, %d steps x %d round(s))"
                             (:hunt-code plan) mode jobs (count steps) rounds))
            (println (format "  cold: %.1f ms (%.1f MB, hits=%s misses=%s) | warm-0: %.1f ms (%.1f MB, hits=%s misses=%s)"
                             (:ms cold) (or (:rss-mb cold) 0.0)
                             (or (:cache-hits cold) "-") (or (:cache-misses cold) "-")
                             (:ms warm) (or (:rss-mb warm) 0.0)
                             (or (:cache-hits warm) "-") (or (:cache-misses warm) "-")))
            (dotimes [rd rounds]
              (restore!)
              (doseq [[idx step] (map-indexed vector steps)]
                (fs/delete-tree cache-dir)
                (fs/copy-tree cache-base cache-dir)
                (doseq [ed (:edits step)]
                  (let [ed' (if (= :append (:op ed))
                              (update ed :append #(str/replace % "{{ROUND}}" (str rd)))
                              (update ed :replace #(str/replace % "{{ROUND}}" (str rd))))]
                    (apply-edit! dir ed')))
                (let [m (timed-compile dir light mode jobs cache-dir)]
                  (when (and verify-node (= mode "release"))
                    (let [nr (process/sh {:dir dir} "node" "run-light.mjs" "42" "1")]
                      (when-not (zero? (:exit nr))
                        (throw (ex-info "Node verification failed" {:step idx :err (:err nr)})))))
                  (swap! results conj (assoc m :tier (:tier step) :step idx :round rd)))
                (restore!)))
            (println "\nSummary by edit tier:")
            (println (format "  %-16s %5s %10s %10s %10s %10s %8s %8s"
                             "Tier" "Count" "Median ms" "Min ms" "Max ms" "Med MB" "MedHits" "MedMiss"))
            (let [tier-summary
                  (into (sorted-map)
                        (for [[tier rows] (sort-by key (group-by :tier @results))]
                          (let [hits-vals (keep :cache-hits rows)
                                miss-vals (keep :cache-misses rows)
                                s {:count (count rows)
                                   :median-ms (median (map :ms rows))
                                   :min-ms (apply min (map :ms rows))
                                   :max-ms (apply max (map :ms rows))
                                   :median-mb (median (keep :rss-mb rows))
                                   :cache-hits (when (seq hits-vals) (median hits-vals))
                                   :cache-misses (when (seq miss-vals) (median miss-vals))}]
                            (println (format "  %-16s %5d %10.1f %10.1f %10.1f %10.1f %8s %8s"
                                             (name tier) (:count s) (:median-ms s) (:min-ms s) (:max-ms s) (:median-mb s)
                                             (if (:cache-hits s) (format "%.1f" (double (:cache-hits s))) "-")
                                             (if (:cache-misses s) (format "%.1f" (double (:cache-misses s))) "-")))
                            [tier s])))]
              (when out
                (spit out (pr-str {:hunt-code (:hunt-code plan)
                                   :preset (:preset plan)
                                   :mode mode
                                   :jobs jobs
                                   :rounds rounds
                                   :cold-ms (:ms cold)
                                   :cold-mb (:rss-mb cold)
                                   :cold-cache-hits (:cache-hits cold)
                                   :cold-cache-misses (:cache-misses cold)
                                   :warm-noop-ms (:ms warm)
                                   :warm-noop-mb (:rss-mb warm)
                                   :warm-noop-cache-hits (:cache-hits warm)
                                   :warm-noop-cache-misses (:cache-misses warm)
                                   :tiers tier-summary})))))
          (finally
            (restore!)
            (fs/delete-tree cache-dir)
            (fs/delete-tree cache-base)
            (try (.removeShutdownHook (Runtime/getRuntime) hook) (catch IllegalStateException _))))))))

(when (= (fs/absolutize *file*)
         (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
