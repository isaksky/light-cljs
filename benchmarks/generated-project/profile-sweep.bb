#!/usr/bin/env bb
;; Benchmark a light-cljs binary across Colorado hunt-code presets/codes:
;; clean build (j=1 & j=N), peak RSS, raw & gzip bundle size, waste check,
;; Node.js startup & steady-state runtime (verified against oracle.bb), and
;; optional reload-bench.bb tier timings.
;;
;; Usage:
;;   bb benchmarks/generated-project/profile-sweep.bb --light BINARY \
;;      [--lines 50k] [--seed 42] [--jobs 8] [--runs 3] [--runtime-iters 25] \
;;      [--presets calibrated,macro-hater,...] [--codes M0D3P0U3,...] \
;;      [--reload] [--keep-dir DIR] [--out FILE.md]
(ns generated-project.profile-sweep
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.edn :as edn]
            [clojure.string :as str])
  (:import [java.io ByteArrayOutputStream]
           [java.util.zip GZIPOutputStream]))

(def kit (fs/parent (fs/absolutize *file*)))
(load-file (str (fs/path kit "profiles.bb")))
(alias 'prof 'generated-project.profiles)

(def mac? (str/starts-with? (str/lower-case (System/getProperty "os.name")) "mac"))

(def default-presets
  ["calibrated" "macro-hater" "macro-maxxer" "data-vegan" "data-maxxer"
   "compute-maxxer" "biz-maxxer" "proto-maxxer" "defmethod-maxxer"
   "spa-penpot" "spa-reframe" "dsl-malli" "engine-datascript" "reload-storm"])

(defn parse-args [args]
  (loop [[a & more] args
         opts {:lines "50k" :seed "42" :jobs 8 :runs 3 :runtime-iters 25
               :node "node" :presets nil :codes [] :reload false}]
    (case a
      nil (do
            (when-not (:light opts)
              (throw (ex-info "Missing required --light BINARY" {})))
            (assoc opts :light (str (fs/absolutize (:light opts)))))
      "--light" (recur (rest more) (assoc opts :light (first more)))
      "--lines" (recur (rest more) (assoc opts :lines (first more)))
      "--seed" (recur (rest more) (assoc opts :seed (first more)))
      "--jobs" (recur (rest more) (assoc opts :jobs (parse-long (first more))))
      "--runs" (recur (rest more) (assoc opts :runs (parse-long (first more))))
      "--runtime-iters" (recur (rest more) (assoc opts :runtime-iters (parse-long (first more))))
      "--node" (recur (rest more) (assoc opts :node (first more)))
      "--presets" (recur (rest more) (assoc opts :presets (vec (remove str/blank? (str/split (first more) #",")))))
      "--codes" (recur (rest more) (update opts :codes into (remove str/blank? (str/split (first more) #","))))
      "--reload" (recur more (assoc opts :reload true))
      "--keep-dir" (recur (rest more) (assoc opts :keep-dir (str (fs/absolutize (first more)))))
      "--out" (recur (rest more) (assoc opts :out (str (fs/absolutize (first more)))))
      (throw (ex-info (str "Unknown argument: " a) {:arg a})))))

(defn parse-rss-mb [err]
  (if mac?
    (when-let [[_ b] (re-find #"(\d+)\s+maximum resident set size" err)]
      (/ (double (parse-long b)) 1048576.0))
    (when-let [[_ kb] (re-find #"Maximum resident set size \(kbytes\):\s+(\d+)" err)]
      (/ (double (parse-long kb)) 1024.0))))

(defn timed-sh [dir cmd]
  (let [wrapped (if mac? (into ["/usr/bin/time" "-l"] cmd) (into ["/usr/bin/time" "-v"] cmd))
        t0 (System/nanoTime)
        res (apply process/sh {:dir (str dir)} wrapped)
        ms (/ (- (System/nanoTime) t0) 1e6)]
    (when-not (zero? (:exit res))
      (throw (ex-info "Command failed" {:cmd cmd :dir (str dir) :exit (:exit res) :err (:err res) :out (:out res)})))
    {:ms ms :rss-mb (or (parse-rss-mb (:err res)) 0.0) :out (:out res) :err (:err res)}))

(defn gzip-bytes ^bytes [^bytes raw]
  (let [baos (ByteArrayOutputStream.)]
    (with-open [gz (GZIPOutputStream. baos)]
      (.write gz raw))
    (.toByteArray baos)))

(defn median [xs]
  (let [s (vec (sort xs)) n (count s)]
    (if (odd? n) (nth s (quot n 2)) (/ (+ (nth s (dec (quot n 2))) (nth s (quot n 2))) 2.0))))

(defn measure-profile [opts root {:keys [label preset code]}]
  (let [dir (fs/path root label)
        gen-args (cond-> ["bb" (str (fs/path kit "generate.bb")) (str dir)
                          "--seed" (:seed opts) "--lines" (:lines opts)]
                   preset (into ["--preset" preset])
                   code (into ["--code" code]))
        _ (process/check (apply process/sh gen-args))
        manifest (edn/read-string (slurp (fs/file dir "manifest.edn")))
        hunt-code (get-in manifest [:profile :code])
        loc (:code-lines manifest)
        ;; j=1 clean build (single warm-free run or median of runs)
        j1-samples (vec (for [_ (range (max 1 (min 2 (:runs opts))))]
                          (timed-sh dir [(:light opts) "release" "bench" "--no-cache" "--jobs" "1"])))
        ;; j=N clean build (median of runs)
        jN-samples (vec (for [_ (range (:runs opts))]
                          (timed-sh dir [(:light opts) "release" "bench" "--no-cache" "--jobs" (str (:jobs opts))])))
        ;; Output size & waste check
        js-file (fs/file dir "out/light/workload.main.js")
        raw-bytes (fs/read-all-bytes js-file)
        gz-bytes (gzip-bytes raw-bytes)
        _ (process/check (process/sh {:dir (str dir)} "bb" "check-waste.bb" "--strict" (str js-file)))
        ;; Oracle parity & Node.js runtime (1 iter startup + N iters steady-state)
        iters (:runtime-iters opts)
        oracle-1 (str/trim (:out (process/check (process/sh {:dir (str dir)} "bb" "oracle.bb" "42" "1"))))
        oracle-N (str/trim (:out (process/check (process/sh {:dir (str dir)} "bb" "oracle.bb" "42" (str iters)))))
        rt-1 (vec (for [_ (range (:runs opts))]
                    (let [r (timed-sh dir [(:node opts) "run-light.mjs" "42" "1"])]
                      (when-not (= oracle-1 (str/trim (:out r)))
                        (throw (ex-info (str "Runtime mismatch (1 iter) on " label)
                                        {:oracle oracle-1 :got (str/trim (:out r))})))
                      (:ms r))))
        rt-N (vec (for [_ (range (:runs opts))]
                    (let [r (timed-sh dir [(:node opts) "run-light.mjs" "42" (str iters)])]
                      (when-not (= oracle-N (str/trim (:out r)))
                        (throw (ex-info (str "Runtime mismatch (N iters) on " label)
                                        {:oracle oracle-N :got (str/trim (:out r))})))
                      (:ms r))))
        m1 (median rt-1)
        mN (median rt-N)
        per-iter (max 0.0 (/ (- mN m1) (double (max 1 (dec iters)))))
        ;; Optional reload tiers when --reload and reload-plan.edn exists
        reload-res (when (and (:reload opts) (fs/exists? (fs/path dir "reload-plan.edn")))
                     (let [ed-out (fs/path dir "reload-summary.edn")
                           _ (process/check (process/sh {:dir (str dir)}
                                                        "bb" "reload-bench.bb"
                                                        "--light" (:light opts)
                                                        "--mode" "release"
                                                        "--jobs" (str (:jobs opts))
                                                        "--rounds" "1"
                                                        "--out" (str ed-out)))]
                       (edn/read-string (slurp (fs/file ed-out)))))]
    (when-not (:keep-dir opts)
      (fs/delete-tree dir))
    {:label label
     :code hunt-code
     :loc loc
     :workers (:worker-namespaces manifest)
     :j1-ms (median (map :ms j1-samples))
     :j1-rss-mb (median (map :rss-mb j1-samples))
     :jN-ms (median (map :ms jN-samples))
     :jN-rss-mb (median (map :rss-mb jN-samples))
     :raw-kb (/ (double (alength raw-bytes)) 1024.0)
     :gz-kb (/ (double (alength gz-bytes)) 1024.0)
     :rt-1-ms m1
     :rt-iter-ms per-iter
     :reload reload-res}))

(defn render-markdown [opts rows]
  (let [j (:jobs opts)
        sb (StringBuilder.)]
    (.append sb (format "# Workload Profile Sweep (%s LOC, seed %s, `--jobs %d`, %d runs)\n\n"
                        (:lines opts) (:seed opts) j (:runs opts)))
    (.append sb (format "| Profile | Hunt Code | LOC | Clean `j=1` (ms) | Clean `j=%d` (ms) | Speedup | Peak RSS `j=%d` (MB) | Gzip (KB) | Node 1-iter (ms) | Node /iter (ms) |\n" j j))
    (.append sb "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|\n")
    (doseq [{:keys [label code loc j1-ms jN-ms jN-rss-mb gz-kb rt-1-ms rt-iter-ms]} rows]
      (.append sb (format "| `%s` | `%s` | %,d | %.0f | %.0f | %.2fx | %.1f | %.1f | %.1f | %.2f |\n"
                          label code loc j1-ms jN-ms (/ j1-ms (max 0.1 jN-ms)) jN-rss-mb gz-kb rt-1-ms rt-iter-ms)))
    (when (some :reload rows)
      (.append sb "\n## Reload Tiers (release, median ms)\n\n")
      (.append sb "| Profile | Hunt Code | Cold | Warm-0 | Leaf comment | Leaf body | Mid body | Hub body | Macro edit |\n")
      (.append sb "|---|---|---:|---:|---:|---:|---:|---:|---:|\n")
      (doseq [{:keys [label code reload]} rows :when reload]
        (let [t (:tiers reload)
              fmt #(if-let [m (get-in t [% :median-ms])] (format "%.0f" m) "—")]
          (.append sb (format "| `%s` | `%s` | %.0f | %.0f | %s | %s | %s | %s | %s |\n"
                              label code (:cold-ms reload) (:warm-noop-ms reload)
                              (fmt :leaf-comment) (fmt :leaf-body) (fmt :mid-body) (fmt :hub-body) (fmt :macro-edit))))))
    (str sb)))

(defn -main [args]
  (let [opts (parse-args args)
        targets (concat
                 (when (or (:presets opts) (empty? (:codes opts)))
                   (for [p (or (:presets opts) default-presets)]
                     {:label p :preset p}))
                 (for [c (:codes opts)]
                   {:label c :code c}))
        root (if (:keep-dir opts)
               (do (fs/create-dirs (:keep-dir opts)) (fs/path (:keep-dir opts)))
               (fs/create-temp-dir {:prefix "light-profile-sweep-"}))]
    (try
      (let [rows
            (vec
             (for [t targets]
               (let [r (measure-profile opts root t)]
                 (printf "%-18s %-14s  j1=%4.0fms  j%d=%4.0fms (%4.2fx)  rss=%5.1fMB  gz=%6.1fKB  node=%5.1fms (%.2fms/it)\n"
                         (:label r) (:code r) (:j1-ms r) (:jobs opts) (:jN-ms r)
                         (/ (:j1-ms r) (max 0.1 (:jN-ms r))) (:jN-rss-mb r) (:gz-kb r)
                         (:rt-1-ms r) (:rt-iter-ms r))
                 (flush)
                 r)))
            md (render-markdown opts rows)]
        (println)
        (println md)
        (when-let [out (:out opts)]
          (spit out md)
          (println "Wrote" out)))
      (finally
        (when-not (:keep-dir opts)
          (fs/delete-tree root))))))

(when (= *file* (System/getProperty "babashka.file"))
  (-main *command-line-args*))
