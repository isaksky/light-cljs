#!/usr/bin/env bb
(require '[babashka.fs :as fs] '[babashka.process :as p]
         '[cheshire.core :as json] '[clojure.string :as str])

(defn read-text [path] (slurp (str path)))
(def repo (str (fs/parent (fs/parent (fs/absolutize *file*)))))
(def workloads ["compiler-startup" "startup" "gc" "memory" "park" "200k" "800k" "penpot"])
(def help "Usage: bb benchmarks/mmtk-compare.bb --configs FILE --output DIR [OPTIONS]
  --configs FILE       JSON array: {name,collector,revision,binary,bench,features,
                       build_commands}; one baseline entry or baseline/current/MMTk.
                       Paths are absolute; collector is an explicit label, not a switch.
                       Optional env map and compiler_args/bench_args select a backend.
  --fixtures DIR       Generated-project parent (200k/ and 800k/); default target/mmtk-fixtures
  --penpot DIR         Existing Penpot port (frontend/src,common/src,vendor,generated,shims)
  --workloads CSV      Default compiler-startup,startup,gc,memory,park,200k,800k,penpot
  --threads CSV        Compiler/executor workers; default 1,4,8 (serial harness rows run once)
  --gc-threads N       Recorded collector workers, default 1; existing collector requires 1
  --runs N             Measured processes per configuration; default/minimum 5
  --timeout-ms N       Process deadline; default 180000 (visible timeout rows)
  --diagnostic         Separate campaign with BBP_GC_DIAGNOSTICS=1, excluded from speed claims
  --report DIR         Regenerate DIR/report.md and summary.json from immutable raw.jsonl
  --help               Show help
One fresh process warmup per cell; then alternate configuration order each round.
OS file caches remain warm; compiler artifact caches are disabled. No builds inside timing.
Generate fixtures with the existing generated-project/generate.bb, seed 42, lines 200k/800k.
Output directory must not exist. Every attempt, including warmup/failure, is retained.")
(defn command [cwd argv]
  (apply p/sh {:dir cwd} argv))
(defn output [argv] (str/trim (:out (command repo argv))))
(defn sha-bytes [bytes]
  (apply str (map #(format "%02x" %) (.digest (java.security.MessageDigest/getInstance "SHA-256") bytes))))
(defn sha [path] (when (fs/exists? path) (sha-bytes (fs/read-all-bytes path))))
(defn json! [path value] (spit (str path) (str (json/generate-string value {:pretty true}) "\n")))
(defn options [args]
  (loop [[arg & more] args o {:threads [1 4 8] :gc-threads 1 :runs 5 :timeout-ms 180000
                              :fixtures (str (fs/path repo "target/mmtk-fixtures"))
                              :workloads workloads}]
    (cond
      (nil? arg) o
      (= arg "--help") (assoc o :help true)
      (= arg "--diagnostic") (recur more (assoc o :diagnostic true))
      (#{"--configs" "--output" "--fixtures" "--penpot" "--report" "--threads" "--gc-threads" "--runs" "--timeout-ms" "--workloads"} arg)
      (let [v (first more) k (keyword (subs arg 2))]
        (when-not v (throw (ex-info "Missing option value" {:option arg})))
        (recur (rest more) (assoc o k (cond
                                        (= k :threads) (mapv parse-long (str/split v #","))
                                        (= k :workloads) (str/split v #",")
                                        (#{:runs :gc-threads :timeout-ms} k) (parse-long v)
                                        :else (str (fs/absolutize v))))))
      :else (throw (ex-info "Unknown option" {:option arg})))))
(defn positive? [x] (and (integer? x) (pos? x)))
(defn fixture [root]
  (when-not (fs/directory? root) (throw (ex-info "Missing fixture" {:path (str root)})))
  (let [files (sort-by str (filter fs/regular-file? (fs/glob root "**")))
        files (remove #(some #{"out" ".light-cljs" ".git" "node_modules"} (map str (fs/components (fs/relativize root %)))) files)
        hashes (mapv #(vector (str (fs/relativize root %)) (sha %)) files)]
    {:root (str root) :files hashes :tree_sha256 (sha-bytes (.getBytes (pr-str hashes) "UTF-8"))}))
(def budgets ["--macro-expansions" "100000000" "--macro-nodes" "4000000000"
              "--macro-timeout-ms" "3600000" "--macro-memory-limit" "4000000000"
              "--macro-poll-budget" "1000000000000"])
(defn spec [o cfg workload threads work]
  (let [engine? (#{"startup" "gc" "memory" "park"} workload)
        generated? (#{"200k" "800k"} workload)
        roots (if generated? (map #(str (fs/path (:fixtures o) workload %)) ["src" "macros"])
                  (map #(str (fs/path (:penpot o) %)) ["frontend/src" "common/src" "vendor" "generated" "shims"]))]
    {:engine engine? :generated generated? :startup (= workload "compiler-startup")
     :command (vec (cond
                     engine? (concat [(:bench cfg) workload "--rounds" "1" "--no-warmup" "--workers" (str threads)] (:bench_args cfg))
                     (= workload "compiler-startup") [(:binary cfg) "--help"]
                     :else (concat [(:binary cfg) "--compile" "--esm" "--entry" (if generated? "workload.main" "app.render")
                                    "--jobs" (str threads) "--no-cache" "--stats" "--macro-core" "port"
                                    "--optimize" (if generated? "advanced" "none") "--source-map" (str (fs/path work "out.map"))]
                                   (mapcat #(vector "--source-root" %) roots) budgets (:compiler_args cfg))))}))
(defn timed [o argv out err env]
  (let [mac? (= "Mac OS X" (System/getProperty "os.name"))
        argv (into ["/usr/bin/time" (if mac? "-l" "-v")] argv)
        start (System/nanoTime)
        proc (p/process argv {:dir repo :out (fs/file out) :err (fs/file err) :extra-env env :shutdown p/destroy-tree})
        done (deref proc (:timeout-ms o) ::timeout)
        timeout? (= done ::timeout)]
    (when timeout?
      (with-open [children (.descendants (:proc proc))]
        (doseq [child (reverse (vec (iterator-seq (.iterator children))))] (.destroyForcibly child)))
      (.destroyForcibly (:proc proc)))
    (let [result (if timeout? @proc done) stderr (read-text err)
          field #(some-> (second (re-find % stderr)) parse-double)]
      {:command argv :exit (:exit result) :timeout timeout?
       :wall_s (/ (- (System/nanoTime) start) 1e9)
       :user_s (field (if mac? #"([0-9.]+)\s+user" #"User time \(seconds\): ([0-9.]+)"))
       :system_s (field (if mac? #"([0-9.]+)\s+sys" #"System time \(seconds\): ([0-9.]+)"))
       :peak_rss_bytes (some-> (field (if mac? #"(\d+)\s+maximum resident set size" #"Maximum resident set size \(kbytes\): (\d+)")) (* (if mac? 1 1024)))})))
(defn stats [text]
  (into (sorted-map) (for [line (str/split-lines text)
                           :let [[_ k v] (re-matches #"((?:macro.gc.[a-z-]+|time.[a-z.-]+|pool.[a-z.-]+)) (-?[0-9.]+)" line)] :when k]
                       [k (parse-double v)])))
(defn prefixed-json [prefix text]
  (mapv #(json/parse-string (subs % (count prefix)) true)
        (filter #(str/starts-with? % prefix) (str/split-lines text))))
(defn validate [s workload work expected]
  (let [js (fs/path work "out.mjs") sm (fs/path work "out.map")]
    (cond
      (:startup s) {:ok (str/includes? (read-text js) "Usage: light-cljs")}
      (:engine s) {:ok (and (str/includes? (read-text js) "load average at end:")
                            (seq (prefixed-json "mmtk-stats " (read-text js))))}
      :else
      (let [map-data (when (fs/exists? sm) (json/parse-string (read-text sm) true))
            syntax (command repo ["node" "--check" (str js)])
            result (when (:generated s)
                     (command repo ["node" "--input-type=module" "-e"
                                    (str "import main from '" (.toUri (fs/path js)) "'; main('42','3');")]))]
        {:ok (and (= 3 (:version map-data)) (seq (:sources map-data)) (seq (:mappings map-data))
                  (zero? (:exit syntax))
                  (or (not (:generated s)) (and (zero? (:exit result)) (= (expected workload) (str/trim (:out result))))))
         :node_exit (:exit syntax) :oracle_exit (:exit result) :result (some-> result :out str/trim)
         :error (str (:err syntax) (:err result)) :map_sha256 (sha sm)}))))
(defn run-cell [o cfg workload threads round order work expected]
  (let [s (spec o cfg workload threads work) id (format "%04d-%s-%s-j%d-r%d" order (:name cfg) workload threads round)
        out (fs/path work "out.mjs") err (fs/path (:output o) (str id ".stderr"))
        _ (doseq [f [out (fs/path work "out.map")]] (fs/delete-if-exists f))
        load (output ["uptime"])
        env (merge (:env cfg) {"LIGHT_CLJS_MACRO_CORE" "port" "BBP_GC_DIAGNOSTICS" (if (:diagnostic o) "1" "")})
        ;; The runtime treats presence as enabled, so remove the variable for normal runs.
        env (if (:diagnostic o) env (dissoc env "BBP_GC_DIAGNOSTICS"))
        t (timed o (:command s) out err env)
        check (when (zero? (:exit t)) (try (validate s workload work expected)
                                           (catch Exception e {:ok false :error (ex-message e)})))
        stderr (read-text err)
        stdout (when (or (:engine s) (:startup s)) (read-text out))
        stderr-sha (sha err)
        compressed (command repo ["gzip" "-n" "-f" (str err)])
        _ (when-not (zero? (:exit compressed)) (throw (ex-info "Failed to preserve raw stderr" compressed)))
        row (merge t {:id id :configuration (:name cfg) :collector (:collector cfg) :workload workload
                      :threads threads :gc_threads (:gc-threads o) :round round :diagnostic (boolean (:diagnostic o))
                      :cwd repo :environment env :load_before load :load_after (output ["uptime"])
                      :status (cond (:timeout t) "timeout" (not (zero? (:exit t))) "failed" (:ok check) "ok" :else "invalid-output")
                      :validation check :output_sha256 (sha out) :stderr_sha256 stderr-sha
                      :stderr_file (str id ".stderr.gz") :stderr_gzip_sha256 (sha (str err ".gz"))
                      :stats (stats stderr) :heap (when (:engine s) (prefixed-json "mmtk-stats " stdout))
                      :collections (prefixed-json "bbp-gc " stderr)})]
    (when stdout (spit (str (fs/path (:output o) (str id ".stdout"))) stdout))
    (spit (str (fs/path (:output o) "raw.jsonl")) (str (json/generate-string row) "\n") :append true)
    (println id (:status row) (format "%.3fs" (:wall_s row))) (flush)
    row))
(defn median [xs]
  (let [v (vec (sort xs)) n (count v)] (when (pos? n) (/ (+ (v (quot n 2)) (v (quot (dec n) 2))) 2.0))))
(defn distribution [xs]
  (when (seq xs) {:n (count xs) :median (median xs) :min (apply min xs) :max (apply max xs)
                  :p95 (when (>= (count xs) 20) (nth (vec (sort xs)) (dec (long (Math/ceil (* 0.95 (count xs)))))))}))
(defn report [dir]
  (let [manifest (json/parse-string (read-text (fs/path dir "manifest.json")) true)
        rows (map #(json/parse-string % true) (str/split-lines (read-text (fs/path dir "raw.jsonl"))))
        grouped (group-by (juxt :workload :threads :configuration) (filter #(pos? (:round %)) rows))
        groups (sort-by key (into {} (for [[w t] (:cells manifest) cfg (:configurations manifest)
                                           :let [k [w t (:name cfg)]]] [k (get grouped k [])])))
        summaries (for [[[workload threads cfg] rs] groups
                        :let [ok (filter #(= "ok" (:status %)) rs)
                              hashes (set (map #(select-keys (:validation %) [:map_sha256 :result]) ok))
                              cross (filter #(and (= workload (:workload %)) (= "ok" (:status %))) rows)
                              identity-ok (or (#{"startup" "gc" "memory" "park" "compiler-startup"} workload)
                                              (and (= 1 (count hashes)) (= 1 (count (set (map :output_sha256 cross))))
                                                   (= 1 (count (set (map #(get-in % [:validation :map_sha256]) cross))))))]]
                    {:workload workload :threads threads :configuration cfg
                     :statuses (cond-> (frequencies (map :status rs))
                                 (< (count rs) (get-in manifest [:options :runs]))
                                 (assoc "missing" (- (get-in manifest [:options :runs]) (count rs))))
                     :eligible (and (not (get-in manifest [:options :diagnostic])) identity-ok (>= (count ok) 5) (= (get-in manifest [:options :runs]) (count rs) (count ok)))
                     :output_identity_ok (boolean identity-ok) :wall_s (distribution (map :wall_s ok))
                     :user_s (distribution (keep :user_s ok)) :peak_rss_bytes (distribution (keep :peak_rss_bytes ok))
                     :pause_ns (distribution (map :pause_ns (mapcat :collections ok)))
                     :destruction_ns (distribution (map :destruction_ns (mapcat :collections ok)))})
        baseline (:name (first (:configurations manifest)))
        text (str "# MMTk benchmark results\n\nMatrix: `" (:matrix manifest) "`. MMTk comparison "
                  (if (= 1 (count (:configurations manifest))) "pending" "included") ".\n\n"
                  "Seconds and peak bytes are whole-process observations. Ranges show min–max; diagnostics are ineligible for speed claims. Failed rows stay visible.\n\n"
                  "| Workload | Threads | Configuration | Status | Wall median [min–max] s | User s | Peak MB | vs baseline |\n|---|---:|---|---|---:|---:|---:|---:|\n"
                  (apply str (for [s summaries :let [w (:wall_s s) b (first (filter #(and (= baseline (:configuration %)) (= (:workload s) (:workload %)) (= (:threads s) (:threads %))) summaries))]]
                               (str "| " (:workload s) " | " (:threads s) " | " (:configuration s) " | "
                                    (cond (:eligible s) "5+ valid"
                                          (not (:output_identity_ok s)) (str "identity unverified; " (pr-str (:statuses s)))
                                          (get-in manifest [:options :diagnostic]) "diagnostic (excluded)"
                                          :else (pr-str (:statuses s))) " | "
                                    (if w (format "%.3f [%.3f–%.3f]" (:median w) (:min w) (:max w)) "—") " | "
                                    (if-let [v (get-in s [:user_s :median])] (format "%.3f" v) "—") " | "
                                    (if-let [v (get-in s [:peak_rss_bytes :median])] (format "%.1f" (/ v 1e6)) "—") " | "
                                    (if (and (:eligible s) (:eligible b)) (format "%+.1f%%" (* 100 (dec (/ (:median w) (get-in b [:wall_s :median]))))) "—") " |\n"))))]
    (json! (fs/path dir "summary.json") summaries)
    (spit (str (fs/path dir "report.md")) text)
    (println "Regenerated" (str (fs/path dir "report.md")))))
(defn main [args]
  (let [o (options args)]
    (cond (:help o) (println help)
          (:report o) (report (:report o))
          :else
          (let [_ (when-not (and (:configs o) (:output o) (integer? (:runs o)) (>= (:runs o) 5)
                                 (positive? (:gc-threads o)) (positive? (:timeout-ms o))
                                 (seq (:threads o)) (every? positive? (:threads o))
                                 (seq (:workloads o)) (every? (set workloads) (:workloads o)))
                    (throw (ex-info help {})))
                _ (when (System/getenv "BBP_GC_DIAGNOSTICS") (throw (ex-info "Unset inherited BBP_GC_DIAGNOSTICS; use --diagnostic" {})))
                configs (json/parse-string (read-text (:configs o)) true)
                _ (when-not (and (seq configs) (= (count configs) (count (set (map :name configs)))))
                    (throw (ex-info "Configurations must have unique names" {})))
                configs (mapv (fn [cfg]
                                (when-not (and (re-matches #"[a-zA-Z0-9_-]+" (:name cfg)) (:collector cfg)
                                               (fs/exists? (:binary cfg)) (fs/exists? (:bench cfg))
                                               (= 40 (count (:revision cfg))))
                                  (throw (ex-info "Invalid configuration" {:configuration cfg})))
                                (when (and (= "existing" (:collector cfg)) (not= 1 (:gc-threads o)))
                                  (throw (ex-info "Existing collector is single-threaded" {})))
                                (assoc cfg :binary_sha256 (sha (:binary cfg)) :bench_sha256 (sha (:bench cfg))
                                       :cargo_lock_sha256 (sha-bytes (.getBytes (:out (command repo ["git" "show" (str (:revision cfg) ":Cargo.lock")])) "UTF-8")))) configs)
                selected (:workloads o)
                fixture-data (into {} (for [w selected :when (#{"200k" "800k" "penpot"} w)]
                                        [w (if (= w "penpot")
                                             (mapv #(fixture (fs/path (:penpot o) %)) ["frontend/src" "common/src" "vendor" "generated" "shims"])
                                             (fixture (fs/path (:fixtures o) w)))]))
                expected (into {} (for [w selected :when (#{"200k" "800k"} w)
                                        :let [r (command (str (fs/path (:fixtures o) w)) ["bb" "oracle.bb" "42" "3"])]]
                                    (do (when-not (zero? (:exit r)) (throw (ex-info "Oracle failed" r))) [w (str/trim (:out r))])))
                cells (vec (for [w selected t (if (#{"gc" "200k" "800k" "penpot"} w) (:threads o) [1])] [w t]))
                dir (:output o)
                _ (when (fs/exists? dir) (throw (ex-info "Refusing to replace immutable run" {:output dir})))
                _ (fs/create-dirs dir)
                work (fs/create-temp-dir {:dir (str (fs/path repo "target")) :prefix "mmtk-run-"})
                manifest {:schema 1 :matrix "pants-mmtk-v1" :created (str (java.time.Instant/now))
                          :harness_revision (output ["git" "rev-parse" "HEAD"]) :harness_sha256 (sha *file*)
                          :options o :configurations configs :cells cells :fixtures fixture-data :oracle expected
                          :cache_policy "one fresh-process warmup/cell/config; warm OS caches; --no-cache; separate diagnostic campaign"
                          :hardware {:uname (output ["uname" "-a"]) :cpu (output ["sysctl" "-n" "machdep.cpu.brand_string"])
                                     :memory (output ["sysctl" "-n" "hw.memsize"]) :load (output ["uptime"])
                                     :processes (output ["ps" "-axo" "pid,pcpu,comm"]) :limits (output ["sh" "-c" "ulimit -a"])}
                          :tools {:rustc (output ["rustc" "-Vv"]) :cargo (output ["cargo" "-V"]) :bb (output ["bb" "--version"]) :node (output ["node" "--version"])}}]
            (json! (fs/path dir "manifest.json") manifest)
            (try
              (doseq [[i [round [w t] cfg]]
                      (map-indexed vector (for [round (range (inc (:runs o))) cell cells
                                                cfg (if (even? round) configs (reverse configs))] [round cell cfg]))]
                (run-cell o cfg w t round i work expected))
              (finally (fs/delete-tree work)))
            (report dir)))))
(when (= (str (fs/absolutize *file*)) (System/getProperty "babashka.file"))
  (main *command-line-args*))
