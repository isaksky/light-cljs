;; Shared Babashka helpers for benchmarks/oss-apps/compare.bb.
;; Covers SHA-256 checks, Node JS syntax/module verification, /usr/bin/time
;; measurements, light-cljs --stats parsing, load gating, shutdown-safe real-code
;; leaf edits, summary statistics, and Markdown report rendering.
(ns benchmarks.oss-apps.common
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [cheshire.core :as json]
            [clojure.edn :as edn]
            [clojure.string :as str])
  (:import [java.io FileInputStream]
           [java.security MessageDigest]))

(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

(defn log [& parts]
  (binding [*out* *err*]
    (apply println parts)
    (flush)))

(defn sha256-bytes [^bytes bs]
  (format "%064x" (BigInteger. 1 (.digest (MessageDigest/getInstance "SHA-256") bs))))

(defn sha256-file [file]
  (let [digest (MessageDigest/getInstance "SHA-256")
        buf (byte-array 65536)]
    (with-open [in (FileInputStream. (str file))]
      (loop []
        (let [n (.read in buf)]
          (when (pos? n)
            (.update digest buf 0 n)
            (recur)))))
    (format "%064x" (BigInteger. 1 (.digest digest)))))

(defn gzip-bytes [file]
  (count (:out (process/sh {:in (fs/file file) :out :bytes} "gzip" "-9" "-c"))))

(defn read-edn [file]
  (edn/read-string {:default (fn [_tag value] value)} (slurp (str file) :encoding "UTF-8")))

(defn validate-manifest! [manifest path]
  (let [req-top [:app :name :upstream :light :shadow :fairness]
        missing (remove #(contains? manifest %) req-top)]
    (when (seq missing)
      (throw (ex-info "Invalid manifest.edn: missing top-level keys"
                      {:path (str path) :missing (vec missing)})))
    (doseq [[side keys] [[:light [:dir :build :output-dir :leaf-file :leaf-edit :verify-js]]
                         [:shadow [:dir :build :cmd :output-path :leaf-file :leaf-edit :verify-js]]]
            :let [m (get manifest side)
                  miss (remove #(contains? m %) keys)]]
      (when (seq miss)
        (throw (ex-info (str "Invalid manifest.edn: missing " (name side) " keys")
                        {:path (str path) :side side :missing (vec miss)}))))
    manifest))

;; ---------------------------------------------------------------------------
;; JS parsing and size measurement (always run outside timed builds)

(def ^:private measure-js-script
  "const fs = require('node:fs'), path = require('node:path'), vm = require('node:vm');
   const {gzipSync} = require('node:zlib'), {createHash} = require('node:crypto');
   const root = process.argv[1], mode = process.argv[2];
   const single = fs.statSync(root).isFile();
   const files = single
     ? [path.basename(root)]
     : fs.readdirSync(root, {recursive: true})
         .map(f => f.replaceAll(path.sep, '/'))
         .filter(f => f.endsWith('.js'))
         .sort();
   if (!files.length) throw Error('No JavaScript files found under ' + root);
   const hash = createHash('sha256');
   let bytes = 0, gzip = 0;
   for (const f of files) {
     const full = single ? root : path.join(root, f);
     const b = fs.readFileSync(full);
     const src = b.toString('utf8');
     if (mode === 'esm') {
       new vm.SourceTextModule(src, {identifier: f});
     } else {
       new vm.Script(src, {filename: f});
     }
     bytes += b.length;
     gzip += gzipSync(b, {level: 9}).length;
     if (!single) hash.update(f + '\\0' + b.length + '\\0');
     hash.update(b);
   }
   if (!bytes) throw Error('Empty JavaScript output under ' + root);
   console.log(JSON.stringify({files: files.length, bytes, gzip, sha256: hash.digest('hex')}));")

(defn measure-js
  "Parses every .js file under `path` (single file or directory) in Node outside
  the build timer. `kind` is :esm (vm.SourceTextModule) or :script (vm.Script).
  Returns {:files N :bytes B :gzip G :sha256 H}."
  [path kind]
  (when-not (fs/exists? path)
    (throw (ex-info "Expected JS output path does not exist" {:path (str path) :kind kind})))
  (let [args (if (= kind :esm)
               ["node" "--no-warnings" "--experimental-vm-modules" "-e" measure-js-script (str path) "esm"]
               ["node" "--no-warnings" "-e" measure-js-script (str path) "script"])
        res (apply process/sh {:out :string :err :string} args)]
    (when-not (zero? (:exit res))
      (throw (ex-info "Node JS parse verification failed"
                      {:path (str path) :kind kind :err (:err res) :out (:out res)})))
    (json/parse-string (str/trim (:out res)) true)))

;; ---------------------------------------------------------------------------
;; Load gating, timing, and light-cljs --stats parsing

(defn parse-load [text]
  (mapv parse-double (take 3 (re-seq #"[0-9]+(?:\.[0-9]+)?" text))))

(defn load-average []
  (parse-load (if mac?
                (:out (process/sh "sysctl" "-n" "vm.loadavg"))
                (slurp "/proc/loadavg"))))

(defn await-load [{:keys [max-load load-wait]}]
  (let [deadline (+ (System/currentTimeMillis) (* 1000 (long load-wait)))]
    (loop [announced false]
      (let [load (load-average)]
        (if (or (<= (first load) max-load) (>= (System/currentTimeMillis) deadline))
          load
          (do
            (when-not announced
              (log "waiting for 1-minute load average" (first load) "to drop to" max-load))
            (Thread/sleep 5000)
            (recur true)))))))

(defn parse-time [is-mac? err]
  (let [num (fn [re] (some-> (re-find re err) second parse-double))]
    (if is-mac?
      (let [wall (num #"([0-9.]+) real")
            user (num #"([0-9.]+) user")
            sys (num #"([0-9.]+) sys")
            rss (num #"([0-9]+)  maximum resident set size")]
        {:wall-s wall :user-s user :system-s sys
         :cpu-s (when (and user sys) (+ user sys))
         :peak-memory-gb (when rss (/ rss 1e9))})
      (let [[_ h m s] (re-find #"Elapsed \(wall clock\) time.*: (?:([0-9]+):)?([0-9]+):([0-9.]+)" err)
            wall (when s (+ (* 3600 (or (some-> h parse-long) 0)) (* 60 (parse-long m)) (parse-double s)))
            user (num #"User time \(seconds\): ([0-9.]+)")
            sys (num #"System time \(seconds\): ([0-9.]+)")
            rss (num #"Maximum resident set size \(kbytes\): ([0-9]+)")]
        {:wall-s wall :user-s user :system-s sys
         :cpu-s (when (and user sys) (+ user sys))
         :peak-memory-gb (when rss (/ rss 1e6))}))))

(defn parse-light-stats [err]
  (let [body (first (str/split (or (second (re-find #"(?s)light-cljs-stats [0-9]+\n(.*)" err)) "")
                               #"(?m)^\[" 2))]
    (into (sorted-map)
          (for [[_ k v] (re-seq #"(?m)^([a-z][a-z0-9_.-]*) ([0-9]+(?:\.[0-9]+)?)$" body)]
            [k (if (str/includes? v ".") (parse-double v) (parse-long v))]))))

(defn tail [s n]
  (let [s (or s "")]
    (subs s (max 0 (- (count s) n)))))

(defn timed
  "Runs `cmd` in `dir` under /usr/bin/time (-l on macOS, -v on Linux).
  Returns {:wall-s :user-s :system-s :cpu-s :peak-memory-gb :stats :out :err}."
  ([dir cmd] (timed dir cmd {}))
  ([dir cmd {:keys [env]}]
   (let [opts (cond-> {:dir (str dir) :out :string :err :string}
                env (assoc :extra-env env))
         res (apply process/sh opts "/usr/bin/time" (if mac? "-l" "-v") (map str cmd))
         err (:err res)]
     (when-not (zero? (:exit res))
       (throw (ex-info (str "Command failed (exit " (:exit res) "): " (str/join " " cmd))
                       {:dir (str dir) :command (vec cmd) :exit (:exit res)
                        :stdout-tail (tail (:out res) 2000)
                        :stderr-tail (tail err 3000)})))
     (cond-> (assoc (parse-time mac? err) :out (:out res) :err err)
       (some #{"--stats"} cmd) (assoc :stats (parse-light-stats err))))))

(defn run-checked
  "Runs `cmd` in `dir` without /usr/bin/time, returning {:exit :out :err}."
  [dir cmd]
  (let [res (apply process/sh {:dir (str dir) :out :string :err :string} (map str cmd))]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "Command failed (exit " (:exit res) "): " (str/join " " cmd))
                      {:dir (str dir) :command (vec cmd) :exit (:exit res)
                       :stdout-tail (tail (:out res) 2000)
                       :stderr-tail (tail (:err res) 2000)})))
    res))

;; ---------------------------------------------------------------------------
;; Shutdown-safe file restoration and real-code leaf edits

(defn with-restored [file f]
  (let [original (fs/read-all-bytes file)
        restore #(fs/write-bytes file original)
        hook (Thread. ^Runnable restore)]
    (.addShutdownHook (Runtime/getRuntime) hook)
    (try
      (f (String. original "UTF-8"))
      (finally
        (restore)
        (try (.removeShutdownHook (Runtime/getRuntime) hook)
             (catch IllegalStateException _))))))

(defn with-all-restored [files f]
  (if-let [[file & more] (seq (distinct (map str files)))]
    (with-restored file (fn [orig] (with-all-restored more #(f (assoc % file orig)))))
    (f {})))

(defn apply-leaf-edit!
  "Replaces exact single occurrence of (:find edit) in `original` with
  (format (:template edit) round) and writes to `file`."
  [file original {:keys [find template]} round]
  (let [idx (str/index-of original find)]
    (when-not (and idx (= idx (str/last-index-of original find)))
      (throw (ex-info "Leaf edit :find pattern must match exactly once"
                      {:file (str file) :find find
                       :first-index idx :last-index (str/last-index-of original find)})))
    (let [replacement (format template (long round))
          updated (str (subs original 0 idx) replacement (subs original (+ idx (count find))))]
      (when (= updated original)
        (throw (ex-info "Leaf edit produced no change" {:file (str file) :find find :round round})))
      (spit (str file) updated :encoding "UTF-8")
      replacement)))

;; ---------------------------------------------------------------------------
;; Statistics and environment metadata

(defn median [xs]
  (let [v (vec (sort xs))
        n (count v)
        h (quot n 2)]
    (if (odd? n) (double (v h)) (/ (+ (double (v (dec h))) (double (v h))) 2.0))))

(defn spread [xs]
  {:median (median xs)
   :min (double (apply min xs))
   :max (double (apply max xs))})

(defn summarize-samples [samples discarded]
  (into {:runs (count samples)
         :load-1m (spread (map (comp first :load) samples))
         :samples (vec samples)
         :discarded (vec discarded)}
        (for [m [:wall-s :user-s :system-s :cpu-s :peak-memory-gb]
              :let [vals (keep m samples)]
              :when (seq vals)]
          [m (spread vals)])))

(defn- command-text [& cmd]
  (try
    (let [{:keys [out err]} (apply process/sh cmd)]
      (str/trim (str out err)))
    (catch Exception _ nil)))

(defn shadow-version [shadow-dir shadow-cmd]
  (let [form (str "(println \"SHADOW-VERSION\" "
                  "(some->> (clojure.java.io/resource \"META-INF/maven/thheller/shadow-cljs/pom.properties\") "
                  "slurp (re-find #\"version=(\\S+)\") second))")
        {:keys [out]} (run-checked shadow-dir (concat shadow-cmd ["clj-eval" form]))]
    (or (second (re-find #"SHADOW-VERSION (\S+)" out)) "unknown")))

(defn environment-info [light-bin shadow-ver]
  (let [sysctl #(command-text "sysctl" "-n" %)]
    {:date (str (java.time.LocalDate/now))
     :light-cljs (when light-bin
                   {:binary (str light-bin)
                    :sha256 (sha256-file light-bin)})
     :shadow-cljs shadow-ver
     :jdk (let [line (first (str/split-lines (or (command-text "java" "-version") "")))]
            (if-let [[_ vendor version] (re-find #"^(\S+) version \"([^\"]+)\"" line)]
              (str vendor " " version)
              line))
     :node (command-text "node" "--version")
     :clojure-cli (command-text "clojure" "--version")
     :babashka (System/getProperty "babashka.version")
     :os (if mac?
           (str "macOS " (command-text "sw_vers" "-productVersion"))
           (command-text "uname" "-sr"))
     :machine (if mac?
                {:model (sysctl "hw.model")
                 :cpu (sysctl "machdep.cpu.brand_string")
                 :cpus (some-> (sysctl "hw.ncpu") parse-long)
                 :memory-gib (some-> (sysctl "hw.memsize") parse-long (quot (* 1024 1024 1024)))}
                {:cpu (some->> (command-text "grep" "-m1" "model name" "/proc/cpuinfo")
                               (re-find #":\s*(.*)") second)
                 :cpus (.availableProcessors (Runtime/getRuntime))
                 :memory-gib (some->> (command-text "grep" "MemTotal" "/proc/meminfo")
                                      (re-find #"([0-9]+)") second parse-long
                                      (#(quot % (* 1024 1024))))})}))

;; ---------------------------------------------------------------------------
;; Markdown report rendering

(defn fmt-spread [{:keys [median min max]} digits unit]
  (let [f #(format (str "%." digits "f") (double %))]
    (if (= min max)
      (str (f median) " " unit)
      (str (f median) " " unit " (" (f min) "-" (f max) ")"))))

(defn ratio-str [a b]
  (if (or (nil? a) (nil? b) (zero? (double b)))
    "-"
    (let [r (/ (double a) (double b))]
      (format (if (< r 0.1) "%.3f" "%.2f") r))))

(def scenario-labels
  [[:clean "clean"]
   [:unchanged "warm (unchanged)"]
   [:leaf "warm (real-code leaf edit)"]])

(def tool-labels {:light "light-cljs" :shadow "shadow-cljs"})

(defn- env-line [env]
  (let [m (:machine env)]
    (str (when-let [l (:light-cljs env)]
           (str "light-cljs (`" (fs/file-name (:binary l)) "`, SHA-256 `" (subs (:sha256 l) 0 12) "...`), "))
         (when-let [sv (:shadow-cljs env)]
           (str "shadow-cljs " sv ", "))
         (:jdk env) ", Node " (:node env) ", " (:clojure-cli env)
         ", Babashka " (:babashka env) "; " (:cpu m)
         (when (:model m) (str " (" (:model m) ")"))
         ", " (:cpus m) " CPUs, " (:memory-gib m) " GiB, " (:os env) ", " (:date env) ".")))

(defn render-mode-markdown [mode {:keys [scenarios outputs warm-jvm]} options]
  (let [tools (filter #(some (fn [[_ by-tool]] (contains? by-tool %)) scenarios) [:light :shadow])]
    (concat
     [(str "### Mode: `" (name mode) "`")
      ""
      "| Scenario | Compiler | Wall time | User+Sys CPU | Peak RSS | Raw bytes | gzip -9 bytes | Files | 1m load |"
      "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
     (for [[sc label] scenario-labels
           tool tools
           :let [s (get-in scenarios [sc tool])
                 o (get-in outputs [sc tool])]
           :when s]
       (str "| " label " | " (tool-labels tool)
            " | " (fmt-spread (:wall-s s) 2 "s")
            " | " (fmt-spread (:cpu-s s) 2 "s")
            " | " (fmt-spread (:peak-memory-gb s) 3 "GB")
            " | " (if o (format "%,d" (:bytes o)) "-")
            " | " (if o (format "%,d" (:gzip o)) "-")
            " | " (if o (:files o) "-")
            " | " (format "%.2f-%.2f" (:min (:load-1m s)) (:max (:load-1m s))) " |"))
     (when (= 2 (count tools))
       (concat
        [""
         "| Scenario | light/shadow wall | light/shadow CPU | light/shadow peak RSS | light/shadow gzip -9 |"
         "| --- | ---: | ---: | ---: | ---: |"]
        (for [[sc label] scenario-labels
              :let [l (get-in scenarios [sc :light])
                    s (get-in scenarios [sc :shadow])
                    lo (get-in outputs [sc :light])
                    so (get-in outputs [sc :shadow])]
              :when (and l s)]
          (str "| " label
               " | " (ratio-str (get-in l [:wall-s :median]) (get-in s [:wall-s :median])) "x"
               " | " (ratio-str (get-in l [:cpu-s :median]) (get-in s [:cpu-s :median])) "x"
               " | " (ratio-str (get-in l [:peak-memory-gb :median]) (get-in s [:peak-memory-gb :median])) "x"
               " | " (if (and lo so) (str (ratio-str (:gzip lo) (:gzip so)) "x") "-") " |"))))
     (when warm-jvm
       [""
        (str "shadow-cljs warm JVM (" (count (:builds warm-jvm)) " builds in one process): "
             (str/join ", " (map #(format "%.2f s (%.1f s CPU)" (:wall-s %) (:cpu-s %)) (:builds warm-jvm)))
             (format "; JVM peak RSS %.3f GB." (get-in warm-jvm [:process :peak-memory-gb])))])
     [""])))

(defn render-app-markdown [{:keys [manifest environment options modes tests]}]
  (str/join
   "\n"
   (concat
    [(str "# " (:name manifest) " (`" (get-in manifest [:upstream :repo]) "`)")
     ""
     (env-line environment)
     ""
     (str "- Commit: `" (get-in manifest [:upstream :commit]) "`")
     (str "- Rounds per scenario: " (:runs options)
          ", alternating compiler order; load gate <= " (:max-load options) ".")
     (str "- Single bundle: " (boolean (get-in manifest [:fairness :single-bundle?]))
          ", release source maps: " (boolean (get-in manifest [:fairness :source-maps?]))
          ", external JS: " (boolean (get-in manifest [:fairness :external-js?]))
          ", elide asserts: " (boolean (get-in manifest [:fairness :elide-asserts?])) ".")
     ""]
    (mapcat (fn [[mode data]] (render-mode-markdown mode data options)) modes)
    (when (seq tests)
      (concat
       ["### Node test verification" ""
        "| Compiler | Build | Status | Summary |"
        "| --- | --- | --- | --- |"]
       (for [[tool t] (sort-by key tests)]
         (str "| " (tool-labels tool) " | `" (name (:build t)) "` | "
              (if (:ok? t) "PASS" "FAIL") " | " (or (:summary t) "-") " |")))))))

(defn render-summary-markdown [env app-results]
  (str/join
   "\n"
   (concat
    ["# OSS Apps Comparison Summary"
     ""
     (env-line env)
     ""
     "| App | Mode | Clean (light / shadow) | Unchanged (light / shadow) | Leaf edit (light / shadow) | gzip -9 (light / shadow) | Peak RSS (light / shadow) | Tests |"
     "| --- | --- | --- | --- | --- | --- | --- | --- |"]
    (for [{:keys [manifest modes tests]} app-results
          [mode {:keys [scenarios outputs]}] modes
          :let [cell (fn [sc k fmt-fn]
                       (let [l (get-in scenarios [sc :light k :median])
                             s (get-in scenarios [sc :shadow k :median])]
                         (str (if l (fmt-fn l) "-") " / " (if s (fmt-fn s) "-"))))
                lo (get-in outputs [:clean :light :gzip])
                so (get-in outputs [:clean :shadow :gzip])
                test-txt (if (seq tests)
                           (str/join ", " (for [[t r] (sort-by key tests)]
                                            (str (name t) ": " (if (:ok? r) "PASS" "FAIL"))))
                           "n/a")]]
      (str "| " (:name manifest)
           " | `" (name mode) "`"
           " | " (cell :clean :wall-s #(format "%.2fs" %))
           " | " (cell :unchanged :wall-s #(format "%.2fs" %))
           " | " (cell :leaf :wall-s #(format "%.2fs" %))
           " | " (str (if lo (format "%,d" lo) "-") " / " (if so (format "%,d" so) "-"))
           " | " (cell :clean :peak-memory-gb #(format "%.3fGB" %))
           " | " test-txt " |"))
    [""])))
