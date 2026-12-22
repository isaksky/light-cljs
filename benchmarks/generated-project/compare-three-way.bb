#!/usr/bin/env bb
;; Three-way benchmark comparing light-cljs, shadow-cljs, and clojurific
;; (https://github.com/WhimsicalCode/clojurific, paired with Vite 8) on a
;; generated ClojureScript project (typically >= 50 KLOC).
;;
;; Measures:
;;   1. Production build times & peak memory (/usr/bin/time -l):
;;      - clean (uncached) build
;;      - optional clojurific clean build with empty per-user cache (CLJF_CACHE_DIR)
;;      - cached rebuild with nothing changed
;;      - cached rebuild after a one-file edit to a leaf worker namespace
;;      - optional warm-JVM shadow-cljs release builds
;;   2. Output sizes (raw bytes, gzip -9 bytes) and waste-marker checks.
;;   3. Time to load & steady-state runtime performance in Node (same Node binary
;;      for all three outputs), alternating compilers across rounds, checking every
;;      run's printed checksum against oracle.bb.
;;
;; Usage:
;;   bb benchmarks/generated-project/compare-three-way.bb PROJECT-DIR \
;;      --light BINARY --clojurific-dir DIR [options]
(ns generated-project.compare-three-way
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.edn :as edn]
            [clojure.java.io :as io]
            [clojure.pprint :as pprint]
            [clojure.string :as str]))

(def usage
  (str/join
   "\n"
   ["Usage: bb compare-three-way.bb PROJECT-DIR --light BINARY --clojurific-dir DIR [options]"
    "  --light BINARY          path to light-cljs release binary (required)"
    "  --light-commit SHA      light-cljs commit SHA (inferred from light-cljs-SHA if omitted)"
    "  --clojurific-dir DIR    local git checkout of WhimsicalCode/clojurific (required)"
    "  --node PATH             Node >= 20.19 / >= 22.12 binary for Vite 8 and runtime runs (default: node)"
    "  --vite-version VER      Vite 8 version to install in PROJECT/cljf-run (default: 8.4.5)"
    "  --build-runs N          rounds per build scenario (default: 3)"
    "  --runtime-runs N        rounds per runtime iteration count (default: 7)"
    "  --import-runs N         rounds for direct ESM import() load+init timing (default: 7)"
    "  --cold-cljf-runs N      extra clean clojurific runs with empty CLJF_CACHE_DIR (default: 1)"
    "  --warm-jvm N            consecutive shadow-cljs release builds in one JVM (default: 4)"
    "  --leaf FILE             leaf .cljs file relative to PROJECT-DIR (default: last worker in manifest.edn)"
    "  --runtime COUNTS        comma-separated iteration counts (default: 1,10,40)"
    "  --max-load L            wait for 1-min load <= L before builds (default: 1000 = unreserved)"
    "  --load-wait S           seconds to wait for load gate (default: 300)"
    "  --skip-builds           skip build scenarios (reuse existing outputs)"
    "  --out PREFIX            write PREFIX.edn and PREFIX.md (default: PROJECT-DIR/three-way-result)"]))

(def defaults
  {:vite-version "8.4.5"
   :build-runs 3
   :runtime-runs 7
   :import-runs 7
   :cold-cljf-runs 1
   :warm-jvm 4
   :runtime [1 10 40]
   :max-load 1000.0
   :load-wait 300})

(def ^:private abs #(str (fs/absolutize %)))

(defn- pos-int [s]
  (let [n (some-> s parse-long)]
    (if (and n (pos? n)) n (throw (ex-info (str "Expected positive int, got " (pr-str s)) {})))))

(defn- nonneg-int [s]
  (let [n (some-> s parse-long)]
    (if (and n (not (neg? n))) n (throw (ex-info (str "Expected non-negative int, got " (pr-str s)) {})))))

(def value-opts
  {"--light" [:light abs]
   "--light-commit" [:light-commit identity]
   "--clojurific-dir" [:clojurific-dir abs]
   "--node" [:node abs]
   "--vite-version" [:vite-version identity]
   "--build-runs" [:build-runs pos-int]
   "--runtime-runs" [:runtime-runs pos-int]
   "--import-runs" [:import-runs nonneg-int]
   "--cold-cljf-runs" [:cold-cljf-runs nonneg-int]
   "--warm-jvm" [:warm-jvm nonneg-int]
   "--leaf" [:leaf identity]
   "--runtime" [:runtime #(mapv pos-int (str/split % #","))]
   "--max-load" [:max-load #(or (parse-double %) (throw (ex-info "Invalid --max-load" {})))]
   "--load-wait" [:load-wait nonneg-int]
   "--out" [:out abs]})

(defn parse-options [args]
  (loop [[a & more] args opts defaults]
    (cond
      (nil? a)
      (do (when-not (and (:dir opts) (:light opts) (:clojurific-dir opts))
            (throw (ex-info usage {})))
          opts)
      (= a "--skip-builds") (recur more (assoc opts :skip-builds true))
      (= a "--help") (do (println usage) (System/exit 0))
      (value-opts a)
      (let [[k f] (value-opts a)]
        (when (nil? (first more)) (throw (ex-info (str a " requires a value") {})))
        (recur (rest more) (assoc opts k (f (first more)))))
      (or (str/starts-with? a "-") (:dir opts))
      (throw (ex-info (str "Unexpected argument: " a "\n" usage) {}))
      :else (recur more (assoc opts :dir (abs a))))))

(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

(defn log [& parts]
  (binding [*out* *err*]
    (apply println parts)
    (flush)))

(defn node-env [node-bin extra-env]
  (let [base (into {} (System/getenv))
        node-dir (when node-bin (str (fs/parent node-bin)))
        path (if node-dir (str node-dir ":" (get base "PATH" "")) (get base "PATH" ""))]
    (merge base {"PATH" path} extra-env)))

(defn sh! [{:keys [dir env]} & cmd]
  (let [r (apply process/sh (cond-> {:dir (str dir)} env (assoc :extra-env env)) cmd)]
    (when-not (zero? (:exit r))
      (throw (ex-info (str "Command failed: " (str/join " " cmd))
                      {:exit (:exit r)
                       :out (subs (:out r) (max 0 (- (count (:out r)) 2000)))
                       :err (subs (:err r) (max 0 (- (count (:err r)) 3000)))})))
    r))

(defn load-average []
  (let [txt (if mac? (:out (process/sh "sysctl" "-n" "vm.loadavg")) (slurp "/proc/loadavg"))]
    (mapv parse-double (take 3 (re-seq #"[0-9]+(?:\.[0-9]+)?" txt)))))

(defn await-load [{:keys [max-load load-wait]}]
  (let [deadline (+ (System/currentTimeMillis) (* 1000 load-wait))]
    (loop [announced false]
      (let [l (load-average)]
        (if (or (<= (first l) max-load) (>= (System/currentTimeMillis) deadline))
          l
          (do (when-not announced (log "waiting for 1-min load" (first l) "<=" max-load))
              (Thread/sleep 5000)
              (recur true)))))))

(defn parse-time [err]
  (let [num (fn [re] (some-> (re-find re err) second parse-double))]
    (if mac?
      {:wall-s (num #"([0-9.]+) real")
       :user-s (num #"([0-9.]+) user")
       :system-s (num #"([0-9.]+) sys")
       :peak-memory-gb (/ (num #"([0-9]+)  maximum resident set size") 1e9)
       :peak-footprint-gb (some-> (num #"([0-9]+)  peak memory footprint") (/ 1e9))}
      (let [[_ h m s] (re-find #"Elapsed \(wall clock\) time.*: (?:([0-9]+):)?([0-9]+):([0-9.]+)" err)]
        {:wall-s (+ (* 3600 (or (some-> h parse-long) 0)) (* 60 (parse-long m)) (parse-double s))
         :user-s (num #"User time \(seconds\): ([0-9.]+)")
         :system-s (num #"System time \(seconds\): ([0-9.]+)")
         :peak-memory-gb (/ (num #"Maximum resident set size \(kbytes\): ([0-9]+)") 1e6)}))))

(defn parse-cljf-stages [out]
  (let [compile-ms (some-> (re-find #"ClojureScript compiled in ([0-9]+)ms" out) second parse-long)
        [_ removed prune-ms renamed minify-ms]
        (re-find #"\[cljf\] removed ([0-9]+) unused statements \(([0-9]+)ms\), renamed ([0-9]+) properties, minified \(([0-9]+)ms\)" out)
        vite-built (re-find #"built in ([0-9.]+)(m?s)" out)]
    (cond-> {}
      compile-ms (assoc :cljf-compile-s (/ compile-ms 1000.0))
      prune-ms (assoc :cljf-prune-s (/ (parse-long prune-ms) 1000.0)
                      :cljf-minify-s (/ (parse-long minify-ms) 1000.0)
                      :cljf-removed-stmts (parse-long removed)
                      :cljf-renamed-props (parse-long renamed))
      vite-built (assoc :cljf-vite-s (let [v (parse-double (second vite-built))]
                                       (if (= "ms" (nth vite-built 2)) (/ v 1000.0) v))))))

(defn timed-build [{:keys [dir env cmd parse-stages?]}]
  (let [t0 (System/nanoTime)
        r (apply process/sh (cond-> {:dir (str dir)} env (assoc :env env))
                 "/usr/bin/time" (if mac? "-l" "-v") cmd)
        t1 (System/nanoTime)]
    (when-not (zero? (:exit r))
      (throw (ex-info (str "Build failed: " (str/join " " cmd))
                      {:exit (:exit r)
                       :out (subs (:out r) (max 0 (- (count (:out r)) 2000)))
                       :err (subs (:err r) (max 0 (- (count (:err r)) 3000)))})))
    (let [base (assoc (parse-time (:err r)) :wall-s (/ (- t1 t0) 1e9))
          stages (when parse-stages? (parse-cljf-stages (str (:out r) "\n" (:err r))))]
      (merge base stages))))

(defn timed-streaming [{:keys [dir env cmd check]}]
  (let [start (System/nanoTime)
        proc (apply process/process (cond-> {:dir (str dir) :out :stream :err :string} env (assoc :env env))
                    "/usr/bin/time" (if mac? "-l" "-v") cmd)
        in (:out proc)
        first-byte (.read ^java.io.InputStream in)
        first-at (System/nanoTime)
        buf (java.io.ByteArrayOutputStream.)]
    (when (>= first-byte 0)
      (.write buf first-byte)
      (io/copy in buf))
    (let [{:keys [exit err]} @proc
          end (System/nanoTime)
          out (.toString buf "UTF-8")]
      (when-not (zero? exit)
        (throw (ex-info (str "Run failed: " (str/join " " cmd))
                        {:exit exit :out out :err (subs err (max 0 (- (count err) 3000)))})))
      (when check (check out))
      (assoc (parse-time err)
             :wall-s (/ (- end start) 1e9)
             :first-output-s (when (>= first-byte 0) (/ (- first-at start) 1e9))))))

;; Statistics

(defn median [xs]
  (let [v (vec (sort xs)) n (count v) h (quot n 2)]
    (if (odd? n) (v h) (/ (+ (v (dec h)) (v h)) 2.0))))

(defn spread [xs]
  {:median (median xs) :min (apply min xs) :max (apply max xs)})

(defn summarize [samples]
  (let [samples (mapv #(assoc % :cpu-s (+ (or (:user-s %) 0.0) (or (:system-s %) 0.0))) samples)
        keys-to-sum (filter #(every? number? (map % samples))
                            [:wall-s :first-output-s :user-s :system-s :cpu-s
                             :peak-memory-gb :peak-footprint-gb
                             :cljf-compile-s :cljf-prune-s :cljf-minify-s :cljf-vite-s])]
    (into {:runs (count samples)
           :load-1m (spread (map (comp first :load) samples))
           :samples samples}
          (for [k keys-to-sum] [k (spread (map k samples))]))))

;; Rotation orders for 3 compilers so each takes 1st/2nd/3rd position evenly
(def permutations-3
  [[0 1 2] [1 2 0] [2 0 1] [0 2 1] [1 0 2] [2 1 0]])

(defn rotate-tools [tools round]
  (let [n (count tools)]
    (if (= n 3)
      (mapv #(nth tools %) (nth permutations-3 (mod round 6)))
      (if (even? round) (vec tools) (vec (rseq (vec tools)))))))

(defn run-build-rounds [options n-runs prepare! tools]
  (let [acc (atom {})]
    (doseq [r (range n-runs)]
      (when prepare! (prepare! r))
      (doseq [[pos t] (map-indexed vector (rotate-tools tools r))]
        (when-let [b (:before t)] (b))
        (let [l (await-load options)
              s (assoc (timed-build t) :load l :round r :position pos)]
          (log (format "[build %s r=%d] wall=%.2fs user=%.2fs sys=%.2fs rss=%.3fGB load=%.2f"
                       (name (:tool t)) r (:wall-s s) (:user-s s) (:system-s s)
                       (:peak-memory-gb s) (first l)))
          (swap! acc update (:tool t) (fnil conj []) s))))
    (into {} (for [{:keys [tool]} tools] [tool (summarize (@acc tool))]))))

(defn run-runtime-rounds [n-runs tools]
  (let [acc (atom {})]
    (doseq [r (range n-runs)]
      (doseq [[pos t] (map-indexed vector (rotate-tools tools r))]
        (let [l (load-average)
              s (assoc (timed-streaming t) :load l :round r :position pos)]
          (swap! acc update (:tool t) (fnil conj []) s))))
    (into {} (for [{:keys [tool]} tools] [tool (summarize (@acc tool))]))))

(defn with-restored [file f]
  (let [orig (fs/read-all-bytes file)
        restore #(fs/write-bytes file orig)
        hook (Thread. ^Runnable restore)]
    (.addShutdownHook (Runtime/getRuntime) hook)
    (try
      (f (String. orig "UTF-8"))
      (finally
        (restore)
        (try (.removeShutdownHook (Runtime/getRuntime) hook) (catch IllegalStateException _))))))

;; Clojurific + Vite 8 project harness

(defn setup-clojurific! [{:keys [dir clojurific-dir node vite-version]}]
  (let [cljf-dir (fs/path dir "cljf-run")
        env (node-env node {"CLJF_CACHE_DIR" (str (fs/path cljf-dir ".cljf-user-cache"))})
        plugin-path (str (fs/path clojurific-dir "src/main/js/vite-plugin-cljs/index.js"))]
    (fs/create-dirs cljf-dir)
    (spit (str (fs/path cljf-dir "package.json"))
          (str "{\n"
               "  \"private\": true,\n"
               "  \"type\": \"module\",\n"
               "  \"dependencies\": {\n"
               "    \"vite\": \"" vite-version "\"\n"
               "  }\n"
               "}\n"))
    (spit (str (fs/path cljf-dir "deps.edn"))
          "{:paths [\"../src\" \"../macros\" \"../shadow-support\"]\n :aliases {:cljf {:jvm-opts [\"-Xmx8g\"]}}}\n")
    (spit (str (fs/path cljf-dir "vite.config.mjs"))
          (str "import { defineConfig } from 'vite';\n"
               "import cljf from " (pr-str plugin-path) ";\n\n"
               "export default defineConfig({\n"
               "  plugins: [\n"
               "    cljf({\n"
               "      aliases: ['cljf'],\n"
               "      outputDir: 'out-esm',\n"
               "      manifest: false,\n"
               "      compilerOptions: {\n"
               "        parallelBuild: true,\n"
               "        optimizeConstants: true,\n"
               "        staticFns: true,\n"
               "        sourceMap: false,\n"
               "        esmDts: false,\n"
               "        jsEntries: {\n"
               "          bench: { exports: { default: \"'workload.main/main\" } },\n"
               "        },\n"
               "        warnings: { invalidArithmetic: false },\n"
               "      },\n"
               "    }),\n"
               "  ],\n"
               "  build: {\n"
               "    outDir: 'dist',\n"
               "    emptyOutDir: true,\n"
               "    sourcemap: false,\n"
               "    rolldownOptions: {\n"
               "      output: {\n"
               "        entryFileNames: '[name].mjs',\n"
               "        chunkFileNames: '[name].mjs',\n"
               "      },\n"
               "    },\n"
               "  },\n"
               "});\n"))
    (spit (str (fs/path cljf-dir "run-cljf.mjs"))
          "import main from './dist/bench.mjs';\nmain(...process.argv.slice(2));\n")
    (when-not (fs/exists? (fs/path cljf-dir "node_modules" "vite"))
      (log "Installing Vite" vite-version "in" (str cljf-dir))
      (let [npm-bin (if node (str (fs/path (fs/parent node) "npm")) "npm")]
        (sh! {:dir cljf-dir :env env} npm-bin "install" "--no-audit" "--no-fund")))
    {:cljf-dir (str cljf-dir)
     :user-cache (str (fs/path cljf-dir ".cljf-user-cache"))
     :vite-bin (str (fs/path cljf-dir "node_modules/.bin/vite"))
     :env env}))

;; Checks & environment metadata

(defn gzip-bytes [file]
  (count (:out (process/sh {:in (fs/file file) :out :bytes} "gzip" "-9" "-c"))))

(defn sha256-file [file]
  (let [d (java.security.MessageDigest/getInstance "SHA-256")]
    (with-open [in (java.io.FileInputStream. (str file))]
      (let [buf (byte-array 65536)]
        (loop [] (let [n (.read in buf)] (when (pos? n) (.update d buf 0 n) (recur))))))
    (apply str (map #(format "%02x" %) (.digest d)))))

(defn verify-output [dir node-bin env expected runner output-rel]
  (let [node-cmd (or node-bin "node")
        r (process/sh {:dir (str dir) :env env} node-cmd runner "42" "3")
        got (str/trim (:out r))]
    (when-not (zero? (:exit r))
      (throw (ex-info (str "Runner failed: " runner) {:err (:err r)})))
    (when-not (= expected got)
      (throw (ex-info "Checksum mismatch against oracle" {:runner runner :expected expected :got got})))
    (let [w (process/sh {:dir (str dir)} "bb" "check-waste.bb" "--strict" output-rel)
          f (fs/file dir output-rel)]
      {:path output-rel
       :bytes (fs/size f)
       :gzip (gzip-bytes f)
       :checksum got
       :waste-strict-ok (zero? (:exit w))
       :waste-report (str/trim (:out w))})))

(defn command-text [env & cmd]
  (try (let [r (apply process/sh (cond-> {} env (assoc :env env)) cmd)]
         (str/trim (str (:out r) (:err r))))
       (catch Exception _ nil)))

(defn collect-env [{:keys [dir light light-commit clojurific-dir node]} {:keys [cljf-dir env]}]
  (let [sysctl #(command-text nil "sysctl" "-n" %)
        shadow-ver-form "(println \"SHADOW-VER\" (some->> (clojure.java.io/resource \"META-INF/maven/thheller/shadow-cljs/pom.properties\") slurp (re-find #\"version=(\\S+)\") second))"
        shadow-ver (or (second (re-find #"SHADOW-VER (\S+)"
                                        (:out (sh! {:dir dir} "clojure" "-M:shadow" "clj-eval" shadow-ver-form))))
                       "unknown")
        cljf-sha (str/trim (:out (sh! {:dir clojurific-dir} "git" "rev-parse" "HEAD")))
        cljf-ver (second (re-find #"\"version\":\s*\"([^\"]+)\"" (slurp (str (fs/path clojurific-dir "src/main/js/package.json")))))
        vite-ver (second (re-find #"\"version\":\s*\"([^\"]+)\"" (slurp (str (fs/path cljf-dir "node_modules/vite/package.json")))))
        rolldown-ver (second (re-find #"\"version\":\s*\"([^\"]+)\"" (slurp (str (fs/path cljf-dir "node_modules/rolldown/package.json")))))
        node-bin (or node "node")
        node-v (command-text env node-bin "--version")
        v8-v (command-text env node-bin "-p" "process.versions.v8")
        jdk-line (first (str/split-lines (or (command-text nil "java" "-version") "")))]
    {:date (str (java.time.LocalDate/now))
     :light-cljs {:binary light
                  :sha256 (sha256-file light)
                  :commit (or light-commit (second (re-find #"light-cljs-([0-9a-f]{7,40})$" (str (fs/file-name light)))))}
     :shadow-cljs shadow-ver
     :clojurific {:commit cljf-sha :package-version cljf-ver :vite vite-ver :rolldown rolldown-ver}
     :node node-v
     :v8 v8-v
     :jdk jdk-line
     :clojure-cli (command-text nil "clojure" "--version")
     :babashka (System/getProperty "babashka.version")
     :os (if mac? (str "macOS " (command-text nil "sw_vers" "-productVersion")) (command-text nil "uname" "-sr"))
     :machine (if mac?
                {:model (sysctl "hw.model")
                 :cpu (sysctl "machdep.cpu.brand_string")
                 :cpus (some-> (sysctl "hw.ncpu") parse-long)
                 :memory-gib (some-> (sysctl "hw.memsize") parse-long (quot (* 1024 1024 1024)))}
                {:cpus (.availableProcessors (Runtime/getRuntime))})}))

;; Warm-JVM shadow-cljs

(defn warm-jvm-shadow [options dir n]
  (let [form (str "(require '[shadow.cljs.devtools.api :as api])"
                  "(let [os (java.lang.management.ManagementFactory/getOperatingSystemMXBean)]"
                  " (dotimes [_ " n "]"
                  "  (let [t (System/nanoTime) c (.getProcessCpuTime os)]"
                  "   (api/release :bench)"
                  "   (println \"RUN\" (/ (- (System/nanoTime) t) 1e9) (/ (- (.getProcessCpuTime os) c) 1e9)))))")
        l (await-load options)
        t0 (System/nanoTime)
        r (process/sh {:dir (str dir)} "/usr/bin/time" (if mac? "-l" "-v")
                      "clojure" "-M:shadow" "clj-eval" form)
        t1 (System/nanoTime)]
    (when-not (zero? (:exit r))
      (throw (ex-info "warm-jvm shadow failed" {:err (:err r)})))
    (let [builds (mapv (fn [[_ w c]] {:wall-s (parse-double w) :cpu-s (parse-double c)})
                       (re-seq #"RUN ([0-9.E-]+) ([0-9.E-]+)" (:out r)))]
      (log "shadow warm-jvm:" (pr-str builds))
      {:builds builds
       :process (assoc (parse-time (:err r)) :wall-s (/ (- t1 t0) 1e9) :load l)})))

;; Direct ESM import() load+init measurement (pure parse + top-level init inside fresh Node)

(defn measure-esm-import [dir node-bin env n-runs targets]
  (let [node-cmd (or node-bin "node")
        measure-one (fn [specifier]
                      (let [script (if (= specifier :empty)
                                     "const t0 = performance.now(); console.log((performance.now() - t0).toFixed(4));"
                                     (str "const t0 = performance.now(); await import(" (pr-str specifier) "); console.log((performance.now() - t0).toFixed(4));"))
                            t0 (System/nanoTime)
                            r (process/sh {:dir (str dir) :env env} node-cmd "--input-type=module" "-e" script)
                            t1 (System/nanoTime)]
                        (when-not (zero? (:exit r))
                          (throw (ex-info (str "import timing failed: " specifier) {:err (:err r)})))
                        {:import-ms (parse-double (str/trim (:out r)))
                         :proc-wall-ms (/ (- t1 t0) 1e6)}))
        acc (atom {})]
    (doseq [r (range n-runs)]
      (doseq [[k spec] (rotate-tools targets r)]
        (swap! acc update k (fnil conj []) (measure-one spec))))
    (into {} (for [[k _] targets]
               [k {:import-ms (spread (map :import-ms (@acc k)))
                   :proc-wall-ms (spread (map :proc-wall-ms (@acc k)))
                   :samples (@acc k)}]))))

;; Report formatting

(def tool-names
  {:light "light-cljs"
   :shadow "shadow-cljs"
   :clojurific "clojurific (Vite 8)"})

(defn fmt-spread [{:keys [median min max]} digits unit]
  (let [f #(format (str "%." digits "f") (double %))]
    (str (f median) " " unit " (" (f min) "–" (f max) ")")))

(defn fmt-ratio [a b]
  (if (or (nil? a) (nil? b) (zero? b)) "-" (format "%.2fx" (/ (double a) b))))

(defn steady-per-iter [runtime-by-count]
  (let [counts (vec (sort (keys runtime-by-count)))
        lo (first counts)
        hi (last counts)]
    (when (and lo hi (< lo hi))
      (into {}
            (for [t [:light :shadow :clojurific]
                  :when (and (get-in runtime-by-count [lo t]) (get-in runtime-by-count [hi t]))]
              (let [w-lo (get-in runtime-by-count [lo t :wall-s :median])
                    w-hi (get-in runtime-by-count [hi t :wall-s :median])
                    slope (/ (- w-hi w-lo) (- hi lo))
                    intercept (- w-lo (* lo slope))]
                [t {:ms-per-iter (* 1000.0 slope)
                    :startup-intercept-ms (* 1000.0 intercept)}]))))))

(defn render-markdown [{:keys [environment manifest options leaf builds cljf-cold outputs warm-jvm runtime steady imports]}]
  (let [tools [:light :shadow :clojurific]
        scenarios [[:clean "Clean build"]
                   [:cached "Cached rebuild (no change)"]
                   [:leaf "Cached rebuild (one-file edit)"]]]
    (str/join
     "\n"
     (concat
      [(format "# Three-way benchmark: %d LOC (%d workers, seed %s)"
               (:code-lines manifest) (:worker-namespaces manifest) (get-in manifest [:generator-options :seed]))
       ""
       (format "- **light-cljs**: `%s` (`%s`, SHA-256 `%s...`)"
               (or (get-in environment [:light-cljs :commit]) "unknown")
               (fs/file-name (get-in environment [:light-cljs :binary]))
               (subs (get-in environment [:light-cljs :sha256]) 0 16))
       (format "- **shadow-cljs**: `%s` (`-Xmx8g`, Closure `:advanced`)" (:shadow-cljs environment))
       (format "- **clojurific**: `%s` (pkg `%s`) + Vite `%s` / Rolldown `%s` (`-Xmx8g`, `:parallel-build true`, `:optimize-constants true`, `:static-fns true`, `prune: true`, no sourcemaps/dts)"
               (subs (get-in environment [:clojurific :commit]) 0 12)
               (get-in environment [:clojurific :package-version])
               (get-in environment [:clojurific :vite])
               (get-in environment [:clojurific :rolldown]))
       (format "- **Runtime & tools**: Node `%s` (V8 `%s`), %s, %s, Babashka `%s`"
               (:node environment) (:v8 environment) (:jdk environment)
               (:clojure-cli environment) (:babashka environment))
       (format "- **Machine**: %s (%s), %d CPUs, %d GiB RAM, %s (%s)"
               (get-in environment [:machine :cpu])
               (get-in environment [:machine :model])
               (get-in environment [:machine :cpus])
               (get-in environment [:machine :memory-gib])
               (:os environment)
               (:date environment))
       (format "- **Leaf edit file**: `%s`" leaf)
       ""
       "## Build times and peak memory"
       ""
       "| Scenario | Compiler | Wall time | User CPU | System CPU | Peak RSS | 1-min load |"
       "| --- | --- | ---: | ---: | ---: | ---: | ---: |"]
      (for [[sk label] scenarios
            t tools
            :let [s (get-in builds [sk t])] :when s]
        (str "| " label " | " (tool-names t) " | "
             (fmt-spread (:wall-s s) 2 "s") " | "
             (fmt-spread (:user-s s) 2 "s") " | "
             (fmt-spread (:system-s s) 2 "s") " | "
             (fmt-spread (:peak-memory-gb s) 3 "GB") " | "
             (format "%.2f–%.2f" (double (:min (:load-1m s))) (double (:max (:load-1m s)))) " |"))
      (when cljf-cold
        [(str "| Clean build (empty CLJF_CACHE_DIR) | " (tool-names :clojurific) " | "
              (fmt-spread (:wall-s cljf-cold) 2 "s") " | "
              (fmt-spread (:user-s cljf-cold) 2 "s") " | "
              (fmt-spread (:system-s cljf-cold) 2 "s") " | "
              (fmt-spread (:peak-memory-gb cljf-cold) 3 "GB") " | "
              (format "%.2f–%.2f" (double (:min (:load-1m cljf-cold))) (double (:max (:load-1m cljf-cold)))) " |")])
      (when (some #(get-in builds [% :clojurific :cljf-compile-s]) [:clean :cached :leaf])
        (concat
         ["" "### Clojurific stage breakdown (medians)" ""
          "| Scenario | JVM compile | Vite bundle+prune+minify | Prune | oxc minify |"
          "| --- | ---: | ---: | ---: | ---: |"]
         (for [[sk label] scenarios
               :let [s (get-in builds [sk :clojurific])]
               :when (:cljf-compile-s s)]
           (format "| %s | %.2f s | %.2f s | %.2f s | %.2f s |"
                   label
                   (double (:median (:cljf-compile-s s)))
                   (double (:median (:cljf-vite-s s)))
                   (double (:median (:cljf-prune-s s)))
                   (double (:median (:cljf-minify-s s)))))))
      (when warm-jvm
        [""
         (str "### Warm-JVM shadow-cljs (" (count (:builds warm-jvm)) " consecutive releases in one JVM)")
         ""
         (str "Wall times: " (str/join ", " (map #(format "%.2f s" (:wall-s %)) (:builds warm-jvm)))
              (format " (peak RSS %.3f GB)." (double (get-in warm-jvm [:process :peak-memory-gb]))))])
      ["" "## Output size and dead-code elimination" ""
       "| Compiler | Raw bytes | gzip -9 bytes | Oracle checksum (42, 3) | Strict waste check |"
       "| --- | ---: | ---: | --- | --- |"]
      (for [t tools :let [o (get outputs t)] :when o]
        (format "| %s | %,d | %,d | `%s` | %s |"
                (tool-names t) (:bytes o) (:gzip o) (:checksum o)
                (if (:waste-strict-ok o) "PASS" "FAIL (retained removable markers)")))
      ["" "## Time to load and runtime performance (Node)" ""
       "| Iterations | Compiler | First output | Wall time | User CPU | System CPU | Peak RSS | 1-min load |"
       "| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |"]
      (for [[n by-tool] runtime
            t tools
            :let [s (get by-tool t)] :when s]
        (str "| " n " | " (tool-names t) " | "
             (fmt-spread (:first-output-s s) 3 "s") " | "
             (fmt-spread (:wall-s s) 3 "s") " | "
             (fmt-spread (:user-s s) 2 "s") " | "
             (fmt-spread (:system-s s) 2 "s") " | "
             (fmt-spread (:peak-memory-gb s) 3 "GB") " | "
             (format "%.2f–%.2f" (double (:min (:load-1m s))) (double (:max (:load-1m s)))) " |"))
      (when steady
        (concat
         ["" "### Startup (derived load+init intercept) and steady-state speed" ""
          "| Compiler | Derived load+init (wall(1) − 1 iter) | Steady state (ms / iter) | vs shadow-cljs |"
          "| --- | ---: | ---: | ---: |"]
         (let [sh-ms (get-in steady [:shadow :ms-per-iter])]
           (for [t tools :let [st (get steady t)] :when st]
             (format "| %s | %.1f ms | %.2f ms | %s |"
                     (tool-names t) (:startup-intercept-ms st) (:ms-per-iter st)
                     (fmt-ratio (:ms-per-iter st) sh-ms))))))
      (when imports
        (concat
         ["" "### Direct ESM `await import()` load+init timing (fresh Node processes)" ""
          "| Target | In-process `import()` ms | Total Node process wall ms |"
          "| --- | ---: | ---: |"]
         (for [[k label] [[:empty "Node baseline (no import)"]
                          [:light "light-cljs (`out/light/workload.main.js`)"]
                          [:clojurific "clojurific (`cljf-run/dist/bench.mjs`)"]]
               :let [m (get imports k)] :when m]
           (str "| " label " | " (fmt-spread (:import-ms m) 1 "ms") " | " (fmt-spread (:proc-wall-ms m) 1 "ms") " |"))))
      [""]))))

(defn main [args]
  (let [opts (parse-options args)
        dir (:dir opts)
        manifest (edn/read-string (slurp (str (fs/path dir "manifest.edn"))))
        leaf-rel (or (:leaf opts)
                     (:path (last (filter #(= :worker (:role %)) (:files manifest)))))
        leaf-file (str (fs/path dir leaf-rel))
        cljf (setup-clojurific! opts)
        node-bin (or (:node opts) "node")
        env (:env cljf)
        expected-3 (str/trim (:out (sh! {:dir dir} "bb" "oracle.bb" "42" "3")))
        _ (log "Oracle (42, 3) =" expected-3 "| leaf =" leaf-rel)
        environment (collect-env opts cljf)
        _ (log "Environment:" (pr-str environment))

        light-clean! #(doseq [p [".light-cljs" ".compare-cache" "out/light/workload.main.js"]]
                        (fs/delete-tree (fs/path dir p)))
        shadow-clean! #(do (fs/delete-tree (fs/path dir ".shadow-cljs"))
                           (fs/delete-if-exists (fs/path dir "out/shadow.js")))
        cljf-clean! #(doseq [p ["out-esm" "dist"]]
                       (fs/delete-tree (fs/path (:cljf-dir cljf) p)))

        clean-tools
        [{:tool :light :dir dir :env env
          :cmd [(:light opts) "release" "bench" "--no-cache"]
          :before light-clean!}
         {:tool :shadow :dir dir :env env
          :cmd ["clojure" "-M:shadow" "release" "bench"]
          :before shadow-clean!}
         {:tool :clojurific :dir (:cljf-dir cljf) :env env
          :cmd [(:vite-bin cljf) "build"]
          :parse-stages? true
          :before cljf-clean!}]

        cached-tools
        [{:tool :light :dir dir :env env
          :cmd [(:light opts) "release" "bench" "--cache-dir" ".compare-cache"]}
         {:tool :shadow :dir dir :env env
          :cmd ["clojure" "-M:shadow" "release" "bench"]}
         {:tool :clojurific :dir (:cljf-dir cljf) :env env
          :cmd [(:vite-bin cljf) "build"]
          :parse-stages? true}]

        ;; Warm up clojurific's per-user cache & .cljf/cpcache once outside timed clean builds
        ;; (unless skipping builds), so clean builds reflect steady-state project-clean builds.
        _ (when-not (:skip-builds opts)
            (log "=== Pre-warming Clojurific user cache & classpath cache ===")
            (cljf-clean!)
            (timed-build {:dir (:cljf-dir cljf) :env env :cmd [(:vite-bin cljf) "build"] :parse-stages? true}))

        builds
        (when-not (:skip-builds opts)
          (log "=== Scenario 1: Clean builds ===")
          (let [clean-res (run-build-rounds opts (:build-runs opts) nil clean-tools)
                _ (log "=== Cache-filling untimed builds ===")
                _ (doseq [t cached-tools]
                    (when (= :light (:tool t)) (light-clean!))
                    (when (= :shadow (:tool t)) (shadow-clean!))
                    (when (= :clojurific (:tool t)) (cljf-clean!))
                    (timed-build t))
                _ (log "=== Scenario 2: Cached rebuilds (no change) ===")
                cached-res (run-build-rounds opts (:build-runs opts) nil cached-tools)
                _ (log "=== Scenario 3: Cached rebuilds (one-file leaf edit) ===")
                leaf-res (with-restored leaf-file
                           (fn [orig]
                             (let [res (run-build-rounds
                                        opts (:build-runs opts)
                                        (fn [r]
                                          (spit leaf-file (str orig "\n(defn compare-leaf-edit-" r " [] " r ")\n")))
                                        cached-tools)]
                               ;; Verify edited outputs still match oracle before restoring
                               (verify-output dir node-bin env expected-3 "run-light.mjs" "out/light/workload.main.js")
                               (verify-output dir node-bin env expected-3 "out/shadow.js" "out/shadow.js")
                               (verify-output dir node-bin env expected-3 "cljf-run/run-cljf.mjs" "cljf-run/dist/bench.mjs")
                               res)))
                ;; Rebuild cleanly once after restoring leaf so runtime tests run on unedited code
                _ (log "=== Restoring unedited release outputs ===")
                _ (doseq [t cached-tools] (timed-build t))]
            {:clean clean-res :cached cached-res :leaf leaf-res}))

        cljf-cold
        (when (and (not (:skip-builds opts)) (pos? (:cold-cljf-runs opts)))
          (log "=== Extra: Clojurific clean build with empty CLJF_CACHE_DIR ===")
          (let [cold-cache (str (fs/path (:cljf-dir cljf) ".cljf-cold-cache"))
                cold-env (node-env (:node opts) {"CLJF_CACHE_DIR" cold-cache})
                samples (vec (for [r (range (:cold-cljf-runs opts))]
                               (do (cljf-clean!)
                                   (fs/delete-tree cold-cache)
                                   (let [l (await-load opts)
                                         s (assoc (timed-build {:dir (:cljf-dir cljf) :env cold-env
                                                                :cmd [(:vite-bin cljf) "build"] :parse-stages? true})
                                                  :load l :round r)]
                                     (log (format "[cljf-cold r=%d] wall=%.2fs rss=%.3fGB" r (:wall-s s) (:peak-memory-gb s)))
                                     s))))]
            (fs/delete-tree cold-cache)
            ;; Rebuild normal cljf dist once so outputs are intact
            (timed-build {:dir (:cljf-dir cljf) :env env :cmd [(:vite-bin cljf) "build"]})
            (summarize samples)))

        warm-jvm
        (when (and (not (:skip-builds opts)) (pos? (:warm-jvm opts)))
          (log "=== Warm-JVM shadow-cljs (" (:warm-jvm opts) " builds) ===")
          (warm-jvm-shadow opts dir (:warm-jvm opts)))

        outputs
        {:light (verify-output dir node-bin env expected-3 "run-light.mjs" "out/light/workload.main.js")
         :shadow (verify-output dir node-bin env expected-3 "out/shadow.js" "out/shadow.js")
         :clojurific (verify-output dir node-bin env expected-3 "cljf-run/run-cljf.mjs" "cljf-run/dist/bench.mjs")}

        _ (log "Outputs verified:" (pr-str (update-vals outputs #(select-keys % [:bytes :gzip :checksum :waste-strict-ok]))))

        runtime
        (into (sorted-map)
              (for [n (:runtime opts)
                    :let [exp (str/trim (:out (sh! {:dir dir} "bb" "oracle.bb" "42" (str n))))
                          check-fn (fn [tool]
                                     (fn [out]
                                       (when-not (= exp (str/trim out))
                                         (throw (ex-info "Runtime checksum mismatch"
                                                         {:tool tool :n n :expected exp :got (str/trim out)})))))
                          rtools [{:tool :light :dir dir :env env
                                   :cmd [node-bin "run-light.mjs" "42" (str n)]
                                   :check (check-fn :light)}
                                  {:tool :shadow :dir dir :env env
                                   :cmd [node-bin "out/shadow.js" "42" (str n)]
                                   :check (check-fn :shadow)}
                                  {:tool :clojurific :dir dir :env env
                                   :cmd [node-bin "cljf-run/run-cljf.mjs" "42" (str n)]
                                   :check (check-fn :clojurific)}]]]
                (do (log "=== Runtime rounds: iterations =" n "expected =" exp "===")
                    [n (assoc (run-runtime-rounds (:runtime-runs opts) rtools) :expected exp)])))

        steady (steady-per-iter runtime)

        imports
        (when (pos? (:import-runs opts))
          (log "=== Direct ESM import() load+init timing ===")
          (measure-esm-import dir node-bin env (:import-runs opts)
                              [[:empty :empty]
                               [:light "./out/light/workload.main.js"]
                               [:clojurific "./cljf-run/dist/bench.mjs"]]))

        result {:environment environment
                :manifest (select-keys manifest [:code-lines :physical-lines :bytes :top-level-forms
                                                 :worker-namespaces :source-namespaces :distinct-line-ratio
                                                 :generator-options :waste-expectations])
                :options opts
                :leaf leaf-rel
                :builds builds
                :cljf-cold cljf-cold
                :warm-jvm warm-jvm
                :outputs outputs
                :runtime runtime
                :steady steady
                :imports imports}

        out-prefix (or (:out opts) (str (fs/path dir "three-way-result")))
        md (render-markdown result)]
    (spit (str out-prefix ".edn") (with-out-str (pprint/pprint result)))
    (spit (str out-prefix ".md") md)
    (println md)
    (log "Wrote" (str out-prefix ".edn") "and" (str out-prefix ".md"))))

(when (= (fs/absolutize *file*)
         (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
