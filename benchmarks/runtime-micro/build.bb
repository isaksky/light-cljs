(ns runtime-micro.build
  "Shared build, shadow-artifact cache, bundle-size, environment, and CPU
  profiling helpers for benchmarks/runtime-micro.bb."
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [cheshire.core :as json]
            [clojure.edn :as edn]
            [clojure.string :as str]
            [runtime-micro.policy :as policy])
  (:import [java.security MessageDigest]))

(def here (fs/parent (fs/absolutize *file*)))
(def repo-root (fs/parent (fs/parent here)))
(def work-dir (fs/path here "work"))
(def shadow-cache-dir (fs/path work-dir "shadow-cache"))
(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

(defn log [& parts]
  (binding [*out* *err*]
    (apply println parts)
    (flush)))

(defn sh!
  "Run a subprocess and return stdout. Throws ex-info with the tail of stderr
  and stdout on non-zero exit."
  [opts & cmd]
  (let [r (apply process/sh (merge {:out :string :err :string} opts) (map str cmd))]
    (when-not (zero? (:exit r))
      (let [tail (str (:err r) "\n" (:out r))]
        (throw (ex-info (str "Command failed: " (str/join " " cmd) "\n"
                             (subs tail (max 0 (- (count tail) 3000))))
                        {:cmd (mapv str cmd) :exit (:exit r)}))))
    (:out r)))

(defn sh-bytes!
  [opts & cmd]
  (let [r (apply process/sh (merge {:out :bytes :err :string} opts) (map str cmd))]
    (when-not (zero? (:exit r))
      (throw (ex-info (str "Command failed: " (str/join " " cmd) "\n" (:err r))
                      {:cmd (mapv str cmd) :exit (:exit r)})))
    (:out r)))

(defn sha256-file [path]
  (let [digest (MessageDigest/getInstance "SHA-256")]
    (with-open [in (java.io.FileInputStream. (str path))]
      (let [buf (byte-array 65536)]
        (loop []
          (let [n (.read in buf)]
            (when (pos? n)
              (.update digest buf 0 n)
              (recur))))))
    (apply str (map #(format "%02x" (bit-and % 0xff)) (.digest digest)))))

(defn sha256-files
  "Deterministic SHA-256 over a sequence of [label path] pairs."
  [labeled-paths]
  (let [digest (MessageDigest/getInstance "SHA-256")]
    (doseq [[label p] (sort-by first labeled-paths)
            :when (fs/exists? p)]
      (.update digest (.getBytes (str label "\n") "UTF-8"))
      (.update digest (fs/read-all-bytes p))
      (.update digest (.getBytes "\n" "UTF-8")))
    (apply str (map #(format "%02x" (bit-and % 0xff)) (.digest digest)))))

(defn resolve-light-binary
  "Resolve light-cljs binary from --light, $LIGHT_CLJS_BINARY, or target/light-cljs."
  [{:keys [light]}]
  (let [candidate (or light
                      (let [env (System/getenv "LIGHT_CLJS_BINARY")]
                        (when-not (str/blank? env) env))
                      (str (fs/path repo-root "target/light-cljs")))]
    (policy/ensure! (fs/executable? candidate)
                    (str "No executable light-cljs binary at " candidate
                         "; run `blood build light_cljs.cli.main -o target/light-cljs` or pass --light BIN")
                    {:binary candidate})
    (str (fs/absolutize candidate))))

(defn resolve-baseline-binary
  [{:keys [baseline-bin]}]
  (when baseline-bin
    (policy/ensure! (fs/executable? baseline-bin)
                    (str "No executable baseline light-cljs binary at " baseline-bin)
                    {:baseline-bin baseline-bin})
    (str (fs/absolutize baseline-bin))))

(defn parse-commit-from-name [path]
  (second (re-find #"light-cljs-([0-9a-f]{7,40})" (fs/file-name path))))

(defn binary-info [path]
  (when path
    {:path (str path)
     :sha256 (sha256-file path)
     :commit (parse-commit-from-name path)}))

(defn parse-load
  "Extract 1m, 5m, 15m load averages from sysctl or /proc/loadavg text."
  [text]
  (mapv parse-double (take 3 (re-seq #"[0-9]+(?:\.[0-9]+)?" (or text "")))))

(defn load-average
  "Current [1m 5m 15m] system load average."
  []
  (try
    (parse-load (if mac?
                  (:out (process/sh "sysctl" "-n" "vm.loadavg"))
                  (slurp "/proc/loadavg")))
    (catch Exception _ [0.0 0.0 0.0])))

(defn load-average-1m []
  (first (load-average)))

(defn compressed-sizes
  "Measure raw, gzip -9, and brotli -q 11 byte counts for `file`."
  [file]
  (let [p (str (fs/absolutize file))
        raw (fs/size p)
        gz (alength ^bytes (sh-bytes! {} "gzip" "-9" "-c" p))
        br (alength ^bytes (sh-bytes! {} "brotli" "-q" "11" "-c" p))]
    {:raw raw :gzip gz :brotli br}))

(defn default-shadow-cmd [dir]
  (let [deps-file (fs/file dir "deps.edn")]
    (if (and (fs/exists? deps-file)
             (contains? (:aliases (edn/read-string (slurp deps-file))) :shadow))
      ["clojure" "-M:shadow"]
      ["npx" "shadow-cljs"])))

(defn build-light!
  "Clean old output, run `light-cljs release <build-id>`, write package.json
  with type=module, and optionally copy output directory to `copy-to-rel`."
  [suite-dir light-bin build-id out-rel & {:keys [copy-to-rel]}]
  (let [out-dir (fs/path suite-dir out-rel)]
    (fs/delete-tree out-dir)
    (log "  light-cljs release" build-id "in" (str (fs/relativize repo-root suite-dir)))
    (sh! {:dir (str suite-dir)} light-bin "release" build-id)
    (spit (str (fs/path out-dir "package.json")) "{\"type\":\"module\"}\n")
    (when copy-to-rel
      (let [dst (fs/path suite-dir copy-to-rel)]
        (fs/delete-tree dst)
        (fs/copy-tree out-dir dst)
        (str dst)))))

(defn shadow-cache-paths [suite-id build-id]
  (let [dir (fs/path shadow-cache-dir suite-id)]
    {:dir dir
     :artifact (fs/path dir (str build-id ".js"))
     :meta (fs/path dir (str build-id ".meta.edn"))}))

(defn ensure-shadow-artifact!
  "Build or reuse a cached shadow-cljs JS artifact under
  benchmarks/runtime-micro/work/shadow-cache/<suite-id>/.

  `shadow-mode`:
    :fresh - always build fresh with shadow-cljs and update cache
    :reuse - require matching cached artifact; fail if missing or stale
    :auto  - reuse cached artifact if fingerprint matches, else build fresh"
  [suite-id suite-dir build-id out-rel source-paths shadow-mode]
  (let [{:keys [dir artifact meta]} (shadow-cache-paths suite-id build-id)
        fingerprint (sha256-files (for [p source-paths] [(str (fs/relativize suite-dir p)) p]))
        cached-meta (when (fs/exists? meta)
                      (try (edn/read-string (slurp (str meta))) (catch Exception _ nil)))
        cache-hit? (and (fs/exists? artifact)
                        (= fingerprint (:fingerprint cached-meta)))
        out-file (fs/path suite-dir out-rel)]
    (cond
      (and (= shadow-mode :reuse) (not cache-hit?))
      (throw (ex-info (str "No matching cached shadow-cljs artifact for " suite-id ":" build-id
                           " under " (str dir) "; rerun with --fresh-shadow")
                      {:suite suite-id :build build-id :cache-dir (str dir)
                       :expected-fingerprint fingerprint
                       :cached-fingerprint (:fingerprint cached-meta)}))

      (and (#{:reuse :auto} shadow-mode) cache-hit?)
      (do
        (log "  reusing cached shadow-cljs" (str suite-id ":" build-id)
             (str "(" (subs fingerprint 0 10) ")"))
        (fs/create-dirs (fs/parent out-file))
        (fs/copy artifact out-file {:replace-existing true})
        {:path (str out-file) :cached? true :fingerprint fingerprint})

      :else
      (let [scmd (default-shadow-cmd suite-dir)]
        (fs/delete-if-exists out-file)
        (log "  shadow-cljs release" build-id "in" (str (fs/relativize repo-root suite-dir)))
        (apply sh! {:dir (str suite-dir)} (concat scmd ["release" build-id]))
        (policy/ensure! (fs/exists? out-file)
                        (str "shadow-cljs did not produce " (str out-file))
                        {:suite suite-id :build build-id :out (str out-file)})
        (fs/create-dirs dir)
        (fs/copy out-file artifact {:replace-existing true})
        (policy/atomic-write-edn! meta {:suite suite-id
                                        :build build-id
                                        :fingerprint fingerprint
                                        :built-at (str (java.time.Instant/now))})
        {:path (str out-file) :cached? false :fingerprint fingerprint}))))

(defn profile-summary
  "Return top-`top` functions by self sample count from a V8 .cpuprofile file."
  [cpuprofile-file top]
  (let [p (json/parse-string (slurp (str cpuprofile-file)) true)
        by-id (into {} (map (juxt :id identity)) (:nodes p))
        counts (frequencies (:samples p))
        total (reduce + 0 (vals counts))]
    (if (zero? total)
      ["0 samples"]
      (let [self (reduce (fn [m [id c]]
                           (let [{:keys [functionName lineNumber url]} (:callFrame (by-id id))
                                 k (str (if (str/blank? functionName) "(anonymous)" functionName)
                                        (when (seq url) (str " " (fs/file-name url) ":" (inc (or lineNumber 0)))))]
                             (update m k (fnil + 0) c)))
                         {} counts)]
        (into [(str total " samples")]
              (for [[k c] (take top (sort-by (comp - val) self))]
                (format "%5.1f%%  %s" (* 100.0 (/ (double c) (double total))) k)))))))

(defn- cmd-trim [& cmd]
  (try
    (let [r (apply process/sh {:dir (str repo-root) :out :string :err :string} cmd)]
      (when (zero? (:exit r)) (str/trim (:out r))))
    (catch Exception _ nil)))

(defn environment-metadata
  [{:keys [light-bin baseline-bin shadow-mode skip-shadow]}]
  {:date (str (java.time.LocalDate/now))
   :timestamp (str (java.time.Instant/now))
   :os (str (System/getProperty "os.name") " " (System/getProperty "os.version"))
   :arch (System/getProperty "os.arch")
   :cpus (.availableProcessors (Runtime/getRuntime))
   :node (cmd-trim "node" "--version")
   :babashka (cmd-trim "bb" "--version")
   :git-commit (cmd-trim "git" "rev-parse" "--short=12" "HEAD")
   :light-cljs (binary-info light-bin)
   :baseline-cljs (binary-info baseline-bin)
   :shadow (if skip-shadow :skipped shadow-mode)})
