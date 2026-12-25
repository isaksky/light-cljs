#!/usr/bin/env bb
;; Measure advanced/release output size, uncached build time, cached no-change
;; build time, and Node.js load time of the five bundled standard namespaces
;; (clojure.math, clojure.core.protocols, clojure.datafy, clojure.zip,
;; clojure.data) and a combined program in light-cljs against shadow-cljs 3.5.3.
;;
;; Usage:
;;   bb benchmarks/standard-namespaces/bench.bb [--light BINARY] [--runs 5]
;;                                              [--only SCENARIOS]
;;                                              [--size-report]
;;                                              [--light-commit SHA]
;;
;; Scenarios (default: size,uncached-release,cached-unchanged,shadow-warm-jvm,release-load):
;;   size, uncached-release, cached-unchanged, shadow-warm-jvm, release-load, size-report
;;
;; Never waits for a quiet machine: records the 1-minute load average before
;; every run so all figures are labeled unreserved.
(ns std-bench.bench
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.java.io :as io]
            [clojure.string :as str]))

(def here (fs/parent (fs/absolutize *file*)))
(def repo (fs/parent (fs/parent here)))
(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

(def main-programs
  [{:id "prn"            :ns "std-bench.prn-baseline"}
   {:id "math"           :ns "std-bench.math"}
   {:id "core-protocols" :ns "std-bench.core-protocols"}
   {:id "datafy"         :ns "std-bench.datafy"}
   {:id "zip"            :ns "std-bench.zip"}
   {:id "data"           :ns "std-bench.data"}
   {:id "all-five"       :ns "std-bench.all-five"}])

(def unused-programs
  [{:id "baseline-log"  :ns "std-bench.baseline-log"}
   {:id "unused-datafy" :ns "std-bench.unused-datafy"}])

(def default-scenarios
  ["size" "uncached-release" "cached-unchanged" "shadow-warm-jvm" "release-load"])

(defn log [& parts]
  (binding [*out* *err*]
    (apply println parts)
    (flush)))

(defn parse-args [args]
  (loop [[a & more] args opts {:runs 5 :only (set default-scenarios) :size-report false :light-only false}]
    (cond
      (nil? a) opts
      (= a "--light") (recur (rest more) (assoc opts :light (str (fs/absolutize (first more)))))
      (= a "--light-commit") (recur (rest more) (assoc opts :light-commit (first more)))
      (= a "--runs") (recur (rest more) (assoc opts :runs (parse-long (first more))))
      (= a "--only") (recur (rest more) (assoc opts :only (set (str/split (first more) #","))))
      (= a "--size-report") (recur more (assoc opts :size-report true))
      (= a "--light-only") (recur more (assoc opts :light-only true))
      :else (throw (ex-info (str "Unknown arg: " a) {})))))

(defn light-binary [opts]
  (let [bin (or (:light opts) (System/getenv "LIGHT_CLJS_BINARY")
                (str (fs/path repo "target/release/light-cljs")))]
    (when-not (fs/executable? bin)
      (throw (ex-info (str "No executable light-cljs binary at " bin) {})))
    bin))

(defn sh! [opts & cmd]
  (let [r (apply process/sh (merge {:dir (str here)} opts) (map str cmd))]
    (when-not (zero? (:exit r))
      (let [err (str (:err r) "\n" (:out r))]
        (throw (ex-info (str "Failed: " (str/join " " cmd) "\n"
                             (subs err (max 0 (- (count err) 3000)))) {}))))
    r))

(defn command-text [& cmd]
  (try (let [{:keys [out err]} (apply process/sh cmd)]
         (str/trim (str out err)))
       (catch Exception _ nil)))

(defn sha256-file [file]
  (let [digest (java.security.MessageDigest/getInstance "SHA-256")]
    (with-open [in (java.io.FileInputStream. (str file))]
      (let [buf (byte-array 65536)]
        (loop []
          (let [n (.read in buf)]
            (when (pos? n)
              (.update digest buf 0 n)
              (recur))))))
    (apply str (map #(format "%02x" %) (.digest digest)))))

(defn load-average []
  (let [text (if mac? (:out (process/sh "sysctl" "-n" "vm.loadavg")) (slurp "/proc/loadavg"))]
    (mapv parse-double (take 3 (re-seq #"[0-9]+(?:\.[0-9]+)?" text)))))

(defn parse-time [err]
  (let [number (fn [re] (some-> (re-find re err) second parse-double))]
    (if mac?
      {:user-s (number #"([0-9.]+) user")
       :system-s (number #"([0-9.]+) sys")
       :peak-memory-mb (/ (number #"([0-9]+)  maximum resident set size") 1e6)}
      {:user-s (number #"User time \(seconds\): ([0-9.]+)")
       :system-s (number #"System time \(seconds\): ([0-9.]+)")
       :peak-memory-mb (/ (number #"Maximum resident set size \(kbytes\): ([0-9]+)") 1e3)})))

(defn timed-run [dir cmd]
  (let [load (load-average)
        start (System/nanoTime)
        res (apply process/sh {:dir (str dir)} "/usr/bin/time" (if mac? "-l" "-v") (map str cmd))
        end (System/nanoTime)
        err (:err res)]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "Command failed: " (str/join " " cmd) "\n"
                           (subs err (max 0 (- (count err) 3000)))) {})))
    (let [t (parse-time err)
          sample (assoc t
                        :wall-s (/ (- end start) 1e9)
                        :cpu-s (+ (or (:user-s t) 0.0) (or (:system-s t) 0.0))
                        :load load)]
      {:sample sample :out (:out res) :err err})))

(defn timed-streaming [dir cmd]
  (let [load (load-average)
        start (System/nanoTime)
        proc (apply process/process {:dir (str dir) :out :stream :err :string}
                    "/usr/bin/time" (if mac? "-l" "-v") (map str cmd))
        in (:out proc)
        first-byte (.read ^java.io.InputStream in)
        first-at (System/nanoTime)
        buf (java.io.ByteArrayOutputStream.)]
    (when (>= first-byte 0)
      (.write buf first-byte)
      (io/copy in buf))
    (let [{:keys [exit err]} @proc
          end (System/nanoTime)]
      (when-not (zero? exit)
        (throw (ex-info (str "Run failed: " (str/join " " cmd) "\n"
                             (subs err (max 0 (- (count err) 3000)))) {})))
      (let [t (parse-time err)]
        {:sample (assoc t
                        :first-output-s (when (>= first-byte 0) (/ (- first-at start) 1e9))
                        :wall-s (/ (- end start) 1e9)
                        :cpu-s (+ (or (:user-s t) 0.0) (or (:system-s t) 0.0))
                        :load load)
         :out (.toString buf "UTF-8")}))))

(defn gzip-bytes [path]
  (let [r (process/sh {:out :bytes} "gzip" "-9" "-c" (str path))]
    (when-not (zero? (:exit r))
      (throw (ex-info (str "gzip failed for " path) {})))
    (alength ^bytes (:out r))))

(defn median [xs]
  (let [v (vec (sort xs)) n (count v) h (quot n 2)]
    (if (odd? n) (v h) (/ (+ (v (dec h)) (v h)) 2.0))))

(defn spread [xs]
  {:median (double (median xs))
   :min (double (apply min xs))
   :max (double (apply max xs))})

(defn summarize [samples]
  (let [keys-to-sum (cond-> [:wall-s :cpu-s :user-s :system-s :peak-memory-mb]
                      (every? :first-output-s samples) (conj :first-output-s))]
    (into {:runs (count samples)
           :load-1m (spread (map (comp first :load) samples))}
          (for [k keys-to-sum :when (every? k samples)]
            [k (spread (map k samples))]))))

(defn fmt-int [n] (format "%,d" (long n)))
(defn fmt-delta [n] (format "%+,d" (long n)))
(defn fmt-ms [{:keys [median min max]}]
  (format "%.1f ms (%.1f-%.1f)" (* 1000.0 median) (* 1000.0 min) (* 1000.0 max)))
(defn fmt-s [{:keys [median min max]}]
  (format "%.3f s (%.3f-%.3f)" median min max))
(defn fmt-mb [{:keys [median min max]}]
  (format "%.1f MB (%.1f-%.1f)" median min max))
(defn fmt-load [{:keys [min max]}]
  (format "%.2f-%.2f" min max))

(defn write-light-adv-runner! [out-dir ns]
  (spit (str (fs/path out-dir "package.json")) "{\"type\":\"module\"}\n")
  (let [runner (fs/path out-dir "run.mjs")]
    (spit (str runner) (str "import main from " (pr-str (str "./" ns ".js")) ";\nmain();\n"))
    (str runner)))

(defn shadow-version []
  (let [form (str "(println \"SHADOW-VERSION\" "
                  "(some->> (clojure.java.io/resource \"META-INF/maven/thheller/shadow-cljs/pom.properties\") "
                  "slurp (re-find #\"version=(\\S+)\") second) "
                  "(some->> (clojure.java.io/resource \"cljs/core.cljs\") "
                  "str (re-find #\"clojurescript-([0-9.]+)\\.jar\") second))")
        out (:out (sh! {} "clojure" "-M:shadow" "clj-eval" form))
        m (re-find #"SHADOW-VERSION (\S+) (\S+)" out)]
    (if m {:shadow (nth m 1) :cljs (nth m 2)} {:shadow "unknown" :cljs "unknown"})))

(defn print-env [bin opts]
  (let [sysctl #(command-text "sysctl" "-n" %)
        sv (shadow-version)]
    (println "## Environment")
    (println (str "- Date: " (java.time.LocalDate/now)))
    (println (str "- light-cljs: `" bin "` (commit `"
                  (or (:light-commit opts)
                      (second (re-find #"light-cljs-([0-9a-f]{7,40})$" (str (fs/file-name bin))))
                      (command-text "git" "-C" (str repo) "rev-parse" "--short=8" "HEAD"))
                  "`, SHA-256 `" (subs (sha256-file bin) 0 16) "...`)"))
    (println (str "- shadow-cljs: `" (:shadow sv) "` (ClojureScript `" (:cljs sv) "`)"))
    (println (str "- Node.js: `" (command-text "node" "--version") "`"))
    (println (str "- Clojure CLI: `" (command-text "clojure" "--version") "`"))
    (println (str "- JDK: `" (first (str/split-lines (or (command-text "java" "-version") ""))) "`"))
    (println (str "- Babashka: `" (System/getProperty "babashka.version") "`"))
    (when mac?
      (println (str "- Machine: macOS `" (command-text "sw_vers" "-productVersion")
                    "`, `" (sysctl "machdep.cpu.brand_string") "` (`" (sysctl "hw.model")
                    "`), " (sysctl "hw.ncpu") " cores, "
                    (quot (parse-long (sysctl "hw.memsize")) (* 1024 1024 1024)) " GiB memory")))
    (println (str "- 1-minute load average at start: `" (format "%.2f" (first (load-average))) "` (unreserved)"))))

(defn build-shadow-release! [{:keys [id]}]
  (let [out (fs/path here (str "out/shadow-" id ".js"))
        rel (fs/path here (str "out/shadow-" id "-release.js"))]
    (fs/delete-if-exists out)
    (sh! {} "clojure" "-M:shadow" "release" id)
    (fs/copy out rel {:replace-existing true})
    (let [raw (fs/size rel)
          gz (gzip-bytes rel)
          stdout (:out (sh! {} "node" (str rel)))]
      {:id id :raw raw :gz gz :stdout stdout :path (str rel)})))

(defn build-light-release! [bin {:keys [id ns]}]
  (let [out-dir (fs/path here (str "out/light-" id))]
    (fs/delete-tree out-dir)
    (sh! {} bin "release" id)
    (let [runner (write-light-adv-runner! out-dir ns)
          js-file (fs/path out-dir (str ns ".js"))
          raw (fs/size js-file)
          gz (gzip-bytes js-file)
          stdout (:out (sh! {} "node" runner))]
      {:id id :raw raw :gz gz :stdout stdout :path (str js-file) :runner runner})))

(defn run-size [bin light-only?]
  (log "== Scenario: advanced / release output sizes")
  (let [all-progs (into main-programs unused-programs)
        shadow-rows (when-not light-only? (mapv build-shadow-release! all-progs))
        light-rows (mapv #(build-light-release! bin %) all-progs)]
    (when shadow-rows
      (doseq [[s l] (map vector shadow-rows light-rows)]
        (when-not (= (:stdout s) (:stdout l))
          (throw (ex-info (str "Output mismatch for " (:id s)
                               "\nshadow:\n" (:stdout s)
                               "\nlight:\n" (:stdout l)) {})))))
    (let [l-by (into {} (map (juxt :id identity) light-rows))
          l-prn (l-by "prn")]
      (if shadow-rows
        (let [s-by (into {} (map (juxt :id identity) shadow-rows))
              s-prn (s-by "prn")]
          (println "\n## Output size (`advanced` / `release`)")
          (println "| Program | light-cljs raw | Delta vs `prn` | shadow-cljs raw | Delta vs `prn` | light-cljs `gzip -9` | Delta vs `prn` | shadow-cljs `gzip -9` | Delta vs `prn` |")
          (println "|---|---:|---:|---:|---:|---:|---:|---:|---:|")
          (doseq [{:keys [id]} main-programs
                  :let [l (l-by id) s (s-by id)]]
            (println (format "| `%s` | %s | %s | %s | %s | %s | %s | %s | %s |"
                             id
                             (fmt-int (:raw l))
                             (if (= id "prn") "0" (fmt-delta (- (:raw l) (:raw l-prn))))
                             (fmt-int (:raw s))
                             (if (= id "prn") "0" (fmt-delta (- (:raw s) (:raw s-prn))))
                             (fmt-int (:gz l))
                             (if (= id "prn") "0" (fmt-delta (- (:gz l) (:gz l-prn))))
                             (fmt-int (:gz s))
                             (if (= id "prn") "0" (fmt-delta (- (:gz s) (:gz s-prn)))))))
          (println "\n### Unused `clojure.datafy` require (`advanced` / `release`)")
          (println "| Program | light-cljs raw | shadow-cljs raw | light-cljs `gzip -9` | shadow-cljs `gzip -9` |")
          (println "|---|---:|---:|---:|---:|")
          (doseq [{:keys [id]} unused-programs
                  :let [l (l-by id) s (s-by id)]]
            (println (format "| `%s` | %s | %s | %s | %s |"
                             id (fmt-int (:raw l)) (fmt-int (:raw s))
                             (fmt-int (:gz l)) (fmt-int (:gz s))))))
        (do
          (println "\n## Output size (`advanced`, light-cljs only)")
          (println "| Program | light-cljs raw | Delta vs `prn` | light-cljs `gzip -9` | Delta vs `prn` |")
          (println "|---|---:|---:|---:|---:|")
          (doseq [{:keys [id]} main-programs
                  :let [l (l-by id)]]
            (println (format "| `%s` | %s | %s | %s | %s |"
                             id
                             (fmt-int (:raw l))
                             (if (= id "prn") "0" (fmt-delta (- (:raw l) (:raw l-prn))))
                             (fmt-int (:gz l))
                             (if (= id "prn") "0" (fmt-delta (- (:gz l) (:gz l-prn)))))))
          (println "\n### Unused `clojure.datafy` require (`advanced`, light-cljs only)")
          (println "| Program | light-cljs raw | light-cljs `gzip -9` |")
          (println "|---|---:|---:|")
          (doseq [{:keys [id]} unused-programs
                  :let [l (l-by id)]]
            (println (format "| `%s` | %s | %s |" id (fmt-int (:raw l)) (fmt-int (:gz l))))))))))

(defn run-uncached-release [bin runs]
  (log "== Scenario: clean build (`advanced` / `release`, uncached)")
  (let [acc (atom {})]
    (doseq [r (range runs)
            :let [tools (if (even? r) [:light :shadow] [:shadow :light])
                  progs (if (even? r) main-programs (vec (rseq main-programs)))]]
      (doseq [tool tools {:keys [id ns]} progs]
        (when (= tool :shadow)
          (fs/delete-tree (fs/path here ".shadow-cljs"))
          (fs/delete-if-exists (fs/path here (str "out/shadow-" id ".js"))))
        (let [out-dir (str (fs/path here (str "out/light-" id)))
              _ (when (= tool :light) (fs/delete-tree out-dir))
              cmd (case tool
                    :light [bin "release" id]
                    :shadow ["clojure" "-M:shadow" "release" id])
              {:keys [sample]} (timed-run here cmd)]
          (when (= tool :light)
            (write-light-adv-runner! out-dir ns))
          (when (= tool :shadow)
            (fs/copy (fs/path here (str "out/shadow-" id ".js"))
                     (fs/path here (str "out/shadow-" id "-release.js"))
                     {:replace-existing true}))
          (log (format "  uncached-release r=%d %s %s wall=%.3fs peak=%.1fMB load=%.2f"
                       r (name tool) id (:wall-s sample) (:peak-memory-mb sample) (first (:load sample))))
          (swap! acc update [tool id] (fnil conj []) sample))))
    (let [summary (into {} (for [[k v] @acc] [k (summarize v)]))]
      (println (str "\n## Clean build time (`advanced` / `release`, " runs " alternated rounds, unreserved)"))
      (println "| Program | light-cljs wall | light-cljs peak memory | shadow-cljs wall (fresh JVM) | shadow-cljs peak memory | 1-minute load before |")
      (println "|---|---:|---:|---:|---:|---:|")
      (doseq [{:keys [id]} main-programs
              :let [l (summary [:light id]) s (summary [:shadow id])
                    lmin (min (get-in l [:load-1m :min]) (get-in s [:load-1m :min]))
                    lmax (max (get-in l [:load-1m :max]) (get-in s [:load-1m :max]))]]
        (println (format "| `%s` | %s | %s | %s | %s | %.2f-%.2f |"
                         id (fmt-ms (:wall-s l)) (fmt-mb (:peak-memory-mb l))
                         (fmt-s (:wall-s s)) (fmt-mb (:peak-memory-mb s))
                         lmin lmax))))))

(defn run-cached-unchanged [bin runs]
  (log "== Scenario: rebuild, nothing changed (cached, like-for-like compile and release)")
  (let [cache-dir (fn [kind id] (str (fs/path here (str "out/.bench-cache-" (name kind) "-" id))))]
    (doseq [{:keys [id]} main-programs]
      (fs/delete-tree (cache-dir :compile id))
      (fs/delete-tree (cache-dir :release id)))
    (fs/delete-tree (fs/path here ".shadow-cljs"))
    ;; Warm caches once (untimed) using the same light-cljs.edn / shadow-cljs.edn builds
    (doseq [{:keys [id]} main-programs]
      (sh! {} bin "compile" id "--cache-dir" (cache-dir :compile id))
      (sh! {} bin "release" id "--cache-dir" (cache-dir :release id))
      (sh! {} "clojure" "-M:shadow" "compile" id)
      (sh! {} "clojure" "-M:shadow" "release" id))
    (let [acc (atom {})]
      (doseq [r (range runs)
              :let [modes (if (even? r)
                            [:light-compile :shadow-compile :light-release :shadow-release]
                            [:shadow-release :light-release :shadow-compile :light-compile])
                    progs (if (even? r) main-programs (vec (rseq main-programs)))]]
        (doseq [mode modes {:keys [id]} progs]
          (let [cmd (case mode
                      :light-compile  [bin "compile" id "--cache-dir" (cache-dir :compile id)]
                      :light-release  [bin "release" id "--cache-dir" (cache-dir :release id)]
                      :shadow-compile ["clojure" "-M:shadow" "compile" id]
                      :shadow-release ["clojure" "-M:shadow" "release" id])
                {:keys [sample]} (timed-run here cmd)]
            (log (format "  cached-unchanged r=%d %s %s wall=%.3fs peak=%.1fMB load=%.2f"
                         r (name mode) id (:wall-s sample) (:peak-memory-mb sample) (first (:load sample))))
            (swap! acc update [mode id] (fnil conj []) sample))))
      (let [summary (into {} (for [[k v] @acc] [k (summarize v)]))]
        (println (str "\n## Rebuild, nothing changed: `compile` (cached, " runs " alternated rounds, unreserved)"))
        (println "| Program | light-cljs `compile` wall | light-cljs `compile` peak memory | shadow-cljs `compile` wall (fresh JVM) | shadow-cljs `compile` peak memory | 1-minute load before |")
        (println "|---|---:|---:|---:|---:|---:|")
        (doseq [{:keys [id]} main-programs
                :let [lc (summary [:light-compile id])
                      sc (summary [:shadow-compile id])
                      lmin (min (get-in lc [:load-1m :min]) (get-in sc [:load-1m :min]))
                      lmax (max (get-in lc [:load-1m :max]) (get-in sc [:load-1m :max]))]]
          (println (format "| `%s` | %s | %s | %s | %s | %.2f-%.2f |"
                           id (fmt-ms (:wall-s lc)) (fmt-mb (:peak-memory-mb lc))
                           (fmt-s (:wall-s sc)) (fmt-mb (:peak-memory-mb sc))
                           lmin lmax)))
        (println (str "\n## Rebuild, nothing changed: `release` (cached, " runs " alternated rounds, unreserved)"))
        (println "| Program | light-cljs `release` wall | light-cljs `release` peak memory | shadow-cljs `release` wall (fresh JVM) | shadow-cljs `release` peak memory | 1-minute load before |")
        (println "|---|---:|---:|---:|---:|---:|")
        (doseq [{:keys [id]} main-programs
                :let [lr (summary [:light-release id])
                      sr (summary [:shadow-release id])
                      lmin (min (get-in lr [:load-1m :min]) (get-in sr [:load-1m :min]))
                      lmax (max (get-in lr [:load-1m :max]) (get-in sr [:load-1m :max]))]]
          (println (format "| `%s` | %s | %s | %s | %s | %.2f-%.2f |"
                           id (fmt-ms (:wall-s lr)) (fmt-mb (:peak-memory-mb lr))
                           (fmt-s (:wall-s sr)) (fmt-mb (:peak-memory-mb sr))
                           lmin lmax)))))))

(defn run-shadow-warm-jvm [runs]
  (log "== Scenario: shadow-cljs compile in one resident JVM (nothing changed)")
  (let [ids-edn (pr-str (mapv (fn [{:keys [id]}] [id (keyword id)]) main-programs))
        form (str "(require '[shadow.cljs.devtools.api :as api])"
                  "(let [os (java.lang.management.ManagementFactory/getOperatingSystemMXBean)"
                  "      progs " ids-edn
                  "      measure (fn [id kw]"
                  "                (let [load (.getSystemLoadAverage os)"
                  "                      t0 (System/nanoTime)"
                  "                      c0 (.getProcessCpuTime os)]"
                  "                  (api/compile kw)"
                  "                  (println \"WARM_RUN\" id"
                  "                           (/ (- (System/nanoTime) t0) 1e9)"
                  "                           (/ (- (.getProcessCpuTime os) c0) 1e9)"
                  "                           load)))]"
                  "  (dotimes [_ 2]"
                  "    (doseq [[_ kw] progs] (api/compile kw)))"
                  "  (dotimes [r " runs "]"
                  "    (doseq [[id kw] (if (even? r) progs (vec (rseq progs)))]"
                  "      (measure id kw))))")
        {:keys [sample out]} (timed-run here ["clojure" "-M:shadow" "clj-eval" form])
        acc (atom {})]
    (doseq [[_ id wall cpu load]
            (re-seq #"WARM_RUN (\S+) ([0-9.E+-]+) ([0-9.E+-]+) ([0-9.E+-]+)" out)]
      (swap! acc update id (fnil conj [])
             {:wall-s (parse-double wall)
              :cpu-s (parse-double cpu)
              :load [(parse-double load) 0.0 0.0]}))
    (let [summary (into {} (for [[k v] @acc] [k (summarize v)]))]
      (println (format "\n## shadow-cljs `compile` in one resident JVM (nothing changed, %d rounds, process peak memory %.1f MB, unreserved)"
                       runs (:peak-memory-mb sample)))
      (println "| Program | Wall time | JVM processor time | 1-minute load before |")
      (println "|---|---:|---:|---:|")
      (doseq [{:keys [id]} main-programs
              :let [s (summary id)]]
        (println (format "| `%s` | %s | %s | %s |"
                         id (fmt-ms (:wall-s s)) (fmt-ms (:cpu-s s)) (fmt-load (:load-1m s))))))))

(defn ensure-release-outputs! [bin]
  (doseq [prog main-programs]
    (when-not (fs/exists? (fs/path here (str "out/light-" (:id prog) "/run.mjs")))
      (build-light-release! bin prog))
    (when-not (fs/exists? (fs/path here (str "out/shadow-" (:id prog) "-release.js")))
      (build-shadow-release! prog))))

(defn run-release-load [bin runs]
  (log "== Scenario: Node.js load time (`advanced` / `release`)")
  (ensure-release-outputs! bin)
  (let [acc (atom {})
        outputs (atom {})]
    (doseq [r (range runs)
            :let [tools (if (even? r) [:light :shadow] [:shadow :light])
                  progs (if (even? r) main-programs (vec (rseq main-programs)))]]
      (doseq [tool tools {:keys [id]} progs]
        (let [cmd (case tool
                    :light ["node" (str (fs/path here (str "out/light-" id "/run.mjs")))]
                    :shadow ["node" (str (fs/path here (str "out/shadow-" id "-release.js")))])
              {:keys [sample out]} (timed-streaming here cmd)]
          (if-let [prev (get @outputs id)]
            (when-not (= prev out)
              (throw (ex-info (str "Release stdout mismatch for " id "\nexpected:\n" prev "\ngot:\n" out) {})))
            (swap! outputs assoc id out))
          (swap! acc update [tool id] (fnil conj []) sample))))
    (let [summary (into {} (for [[k v] @acc] [k (summarize v)]))]
      (println (str "\n## Node.js load time (`advanced` / `release`, " runs " alternated rounds, unreserved)"))
      (println "| Program | light-cljs first output | light-cljs wall | light-cljs peak memory | shadow-cljs first output | shadow-cljs wall | shadow-cljs peak memory | 1-minute load before |")
      (println "|---|---:|---:|---:|---:|---:|---:|---:|")
      (doseq [{:keys [id]} main-programs
              :let [l (summary [:light id]) s (summary [:shadow id])
                    lmin (min (get-in l [:load-1m :min]) (get-in s [:load-1m :min]))
                    lmax (max (get-in l [:load-1m :max]) (get-in s [:load-1m :max]))]]
        (println (format "| `%s` | %s | %s | %s | %s | %s | %s | %.2f-%.2f |"
                         id
                         (fmt-ms (:first-output-s l)) (fmt-ms (:wall-s l)) (fmt-mb (:peak-memory-mb l))
                         (fmt-ms (:first-output-s s)) (fmt-ms (:wall-s s)) (fmt-mb (:peak-memory-mb s))
                         lmin lmax))))))

(defn run-size-reports [bin]
  (log "== Scenario: light-cljs --size-report")
  (doseq [{:keys [id ns]} (concat (rest main-programs) (rest unused-programs))]
    (println (str "\n### light-cljs `--size-report`: `" id "`"))
    (let [r (sh! {} bin "release" "--optimize" "advanced" "--size-report"
                 "--esm" "--export" (str "default=" ns "/main") "--source-paths" "src" "--no-cache")]
      (println (str/trim (:err r))))))

(defn -main [& args]
  (let [opts (parse-args args)
        bin (light-binary opts)
        only (:only opts)
        runs (:runs opts)]
    (print-env bin opts)
    (when (only "size") (run-size bin (:light-only opts)))
    (when (only "uncached-release") (run-uncached-release bin runs))
    (when (only "cached-unchanged") (run-cached-unchanged bin runs))
    (when (only "shadow-warm-jvm") (run-shadow-warm-jvm runs))
    (when (only "release-load") (run-release-load bin runs))
    (when (or (:size-report opts) (only "size-report")) (run-size-reports bin))))

(apply -main *command-line-args*)
