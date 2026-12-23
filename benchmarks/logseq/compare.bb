;; bb --config /absolute/empty.edn benchmarks/logseq/compare.bb STAGED V8 BBP NEW-OUT JOBS PAIRS [--optimize advanced|none] [main|editor|outliner]...
;; JOBS is comma-separated. Default to main alone. Set LOGSEQ_MACRO_BYTES
;; to give both compilers the same explicit aggregate limit at every job count.
(ns benchmarks.logseq.compare
  (:require [babashka.fs :as fs]
            [clojure.edn :as edn]
            [clojure.java.io :as io]
            [clojure.string :as str]))

(def here (fs/parent (fs/canonicalize *file*)))
(load-file (str (fs/path (fs/parent here) "compare-compilers.bb")))
(require '[benchmarks.compare-compilers :as c])

(def cases
  {"main"     {:entry "frontend.core" :init-fn "frontend.core/init"}
   "editor"   {:entry "frontend.extensions.code"}
   "outliner" {:entry "logseq.outliner.op"}})

(defn check [ok message data]
  (when-not ok (throw (ex-info message data))))

(defn read-roots [stage]
  (let [file (fs/path stage "roots.edn")]
    (check (fs/regular-file? file {:nofollow-links true}) "Missing roots.edn" {:stage stage})
    (with-open [r (java.io.PushbackReader. (io/reader (fs/file file)))]
      (let [roots (edn/read r)]
        (c/expect (edn/read {:eof ::end} r) ::end "extra data in roots.edn")
        (check (and (vector? roots) (seq roots) (every? string? roots) (apply distinct? roots))
               "Expected a nonempty vector of distinct relative source roots" {:file file})
        (doseq [root roots]
          (check (every? #(not (or (str/blank? %) (#{"." ".."} %))) (str/split root #"/" -1))
                 "Invalid source root" {:root root})
          (let [dir (fs/path stage root)]
            (check (and (fs/directory? dir) (= dir (fs/real-path dir)))
                   "Missing or linked source root" {:root root})))
        roots))))

;; Hash staged inputs once, outside the measurements. Retain root precedence
;; and a separate file manifest so the reports stay small.
(defn inputs [stage roots]
  (into (sorted-map)
        (for [root roots
              file (fs/glob (fs/path stage root) "**" {:hidden true})
              :when (not (fs/directory? file {:nofollow-links true}))]
          (do
            (check (fs/regular-file? file {:nofollow-links true})
                   "Expected a regular source file" {:file file})
            [(str (fs/relativize stage file)) (c/sha256 file)]))))

(defn check-counters [stats]
  ;; The shared counter reader takes the first match. Reject ambiguous reports.
  (let [freqs (frequencies (map #(first (str/split % #" " 2)) (str/split-lines stats)))]
    (doseq [k ["light-cljs-stats" "namespaces" "macro-calls" "trace.units"
               "trace.engine.entries" "memory.peak-rss-bytes"
               "memory.peak-children" "memory.child-peak-rss-bytes"]
            :when (contains? freqs k)]
      (check (and (= 1 (freqs k)) (some? (c/counter stats k)))
             "Duplicate or invalid stats counter" {:key k}))))

(defn workload [stage files]
  (let [marker (fs/path stage "workload.edn")
        resource? (contains? files "app/src/main/shadow/resource.lcljs")
        label (if resource? :application :literal-grammar)]
    (check (fs/regular-file? marker {:nofollow-links true}) "Missing workload.edn" {:stage stage})
    (c/expect (str/trim (slurp (fs/file marker))) (pr-str label) "calculator staging")
    label))

(defn expansion-count [row index]
  (let [n (parse-long (nth row index))]
    (check (nat-int? n) "Invalid expansion count" {:row row})
    n))

;; Recompute from inputs.bb's original/ at fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988.
;; Follow local :cljs :require/:use from each root through src/main and the
;; deps.edn local roots (.cljs before .cljc). Skip macro-only, alias-only and
;; JS dependencies. For main take BOTH :app modules from shadow-cljs.edn
;; (392 from frontend.core plus code and calc), without an invented load edge.
;; Hash sorted distinct UTF-8 lines, LF terminated, names or "caller callee".
(def graph-pins
  {"frontend.core"
   [[394 "8a61926afaa1dc6a7094af583e6234e0862eea2776fd8b6687a4a71377e0e632"]
    [2718 "36532552d7732a658519167adf8598382fbcb1cdf91013141e1d5b7bfe9909c6"]]
   "frontend.extensions.code"
   [[213 "a9ae2a81cb0dd02e2076d2b9b0692e337568c44e4566dd94b46ef3b2f578e11e"]
    [993 "9de80b9c474f00ed05e0beea7d9d7f16b9e9c4328f5b23f1fa10ed92f386b16b"]]
   "logseq.outliner.op"
   [[52 "d5ff621113d9ce260793729549efa3567cebc4bc21c8e2d19bc2887be7510686"]
    [239 "bafe0e7ffdcb82eeac0450dabb9fd42b0cf8fa1ce0a04d39ab099455a89a792e"]]})

;; A project macro namespace and an external library share these prefixes.
(defn local-runtime? [n]
  (and (re-find #"^(frontend|logseq|electron)\." n)
       (not (#{"frontend.handler.events.macros" "logseq.clj-fractional-indexing"} n))))

(defn fingerprint [lines]
  (let [rows (into (sorted-set) lines)
        bytes (.getBytes (str (str/join "\n" rows) "\n") "UTF-8")
        digest (.digest (java.security.MessageDigest/getInstance "SHA-256") bytes)]
    [(count rows) (format "%064x" (BigInteger. 1 digest))]))

(def editor-units ["frontend.extensions.code/editor" "frontend.extensions.calc/eval"])

(defn check-graph [entry namespaces units]
  (let [local (filter #(local-runtime? (nth % 2)) namespaces)
        owners (into {} (for [[_ index n] local] [n index]))
        edges (for [row local, dep (str/split (nth row 14) #",") :when (local-runtime? dep)]
                (str (nth row 2) " " dep))
        [nodes requires] (graph-pins entry)
        definitions (set (for [[_ _ index unit] units] [index unit]))]
    (c/expect (fingerprint (keys owners)) nodes [entry "Logseq runtime namespaces"])
    (c/expect (fingerprint edges) requires [entry "Logseq local requires"])
    (doseq [unit (case entry
                   "frontend.core" (conj editor-units "frontend.core/init")
                   "frontend.extensions.code" editor-units
                   "logseq.outliner.op" ["logseq.outliner.op/apply-ops!"])]
      (check (definitions [(owners (namespace (symbol unit))) unit])
             "Missing Logseq unit" {:entry entry :unit unit}))
    {:local-namespaces (first nodes) :local-requires (first requires)}))

(defn verify-trace [entry]
  (let [prior (atom nil)]
    (fn [file stats]
      (check-counters stats)
      (let [[header & lines] (str/split-lines (slurp (fs/file file)))
            _ (c/expect header "light-cljs-trace\t2" (str file))
            rows (group-by first (map #(str/split % #"\t" -1) lines))
            namespaces (rows "namespace")
            units (rows "unit")
            outer (filter #(= "engine-outer" (second %)) (rows "stage"))
            coverage (into (sorted-map) (map (fn [[_ _ n bytes]] [n (parse-long bytes)]) namespaces))
            expansions (+ (reduce + (map #(expansion-count % 12) namespaces))
                          (reduce + (map #(expansion-count % 10) units)))]
        (c/expect (c/counter stats "light-cljs-stats") 1 (str file))
        (c/expect (count namespaces) (c/counter stats "namespaces") (str file))
        (c/expect (count coverage) (count namespaces) "distinct namespace names")
        (check (and (contains? coverage entry) (not-any? str/blank? (keys coverage))
                    (every? pos-int? (vals coverage))
                    (seq units) (pos? expansions))
               "Missing entry or empty compiler trace" {:entry entry :file file})
        (c/expect (count units) (c/counter stats "trace.units") (str file))
        (c/expect expansions (c/counter stats "macro-calls") (str file))
        (c/expect (count outer) 1 (str file))
        (let [entries (parse-long (nth (first outer) 4))
              graph (check-graph entry namespaces units)]
          (c/expect (pos-int? entries) true (str file))
          (c/expect entries (c/counter stats "trace.engine.entries") (str file))
          (if-let [expected @prior]
            (c/expect [coverage expansions] expected [entry "namespace coverage and macro calls"])
            (reset! prior [coverage expansions]))
          (assoc graph :engine-entries entries :units (count units)
                 :source-bytes (reduce + (vals coverage))))))))

(defn verify-output [k]
  ;; The shared runner checks every timed hash against the stats build for
  ;; that job count. Check across job counts too. Never load browser imports.
  (let [prior (atom nil)]
    (fn [out engine]
      (with-open [r (io/reader out)]
        (loop []
          (let [ch (.read r)]
            (check (not= -1 ch) "Empty JavaScript output" {:case k :engine engine})
            (when (Character/isWhitespace (char ch)) (recur)))))
      (c/command (fs/parent out) {:extra-env {"NODE_OPTIONS" "" "NODE_DISABLE_COMPILE_CACHE" "1"}}
                 ["node" "--check" (str out)])
      (let [digest (c/sha256 out)]
        (if-let [expected @prior]
          (c/expect digest expected [k engine "JavaScript"])
          (reset! prior digest))))))

(defn compare-case! [options dest k]
  (let [{:keys [entry init-fn] :as fixture} (cases k)
        {:keys [staged source-paths optimize macro-memory-limit workload]} (:metadata options)
        flags (into ["compile" "--esm" "--no-cache" "--no-elide-asserts"
                     "--optimize" optimize]
                    (concat (when macro-memory-limit
                              ["--macro-memory-limit" (str macro-memory-limit)])
                            (if init-fn ["--init-fn" init-fn] ["--entry" entry])
                            (mapcat #(vector "--source-paths" (str (fs/path staged %))) source-paths)))
        partial-report (fs/path dest (str k ".partial"))]
    (println "Comparing Logseq" (name workload) k optimize
             (if macro-memory-limit (str "with " macro-memory-limit " macro bytes") "with default budgets"))
    (let [report (c/compare!
                  (-> options
                      (update :metadata merge fixture {:fixture (str "logseq-" k)})
                      (assoc :flags flags :output partial-report :stats-dir (fs/path dest k)
                             :verify (verify-output k) :verify-trace (verify-trace entry))))]
      (doseq [{:keys [jobs memory-runs]} (:measurements report)
              [engine {:keys [sampled-tree]}] memory-runs]
        (check (pos-int? (get-in sampled-tree [:peak :bytes]))
               "No process-tree RSS sample" {:case k :engine engine :jobs jobs}))
      (fs/move partial-report (fs/path dest (str k ".edn"))))))

(defn main [[staged v8 bbp out jobs pairs & args]]
  (let [opt? (= "--optimize" (first args))
        opt (if opt? (second args) "advanced")
        selected (or (seq (if opt? (drop 2 args) args)) ["main"])
        supplied (System/getenv "LOGSEQ_MACRO_BYTES")
        limit (some-> supplied parse-long)]
    (check (and pairs (#{"advanced" "none"} opt) (every? cases selected) (apply distinct? selected))
           "Usage: compare.bb STAGED V8 BBP NEW-OUT JOBS PAIRS [--optimize advanced|none] [main|editor|outliner]..." {})
    (let [counts (mapv parse-long (str/split jobs #"," -1))
          rounds (parse-long pairs)
          bins (update-vals {:v8 v8 :bbp bbp} #(str (fs/absolutize %)))
          stage (fs/real-path staged)
          dest (fs/canonicalize out)
          roots (read-roots stage)]
      (check (and (every? pos-int? counts) (apply distinct? counts) (pos-int? rounds)
                  (or (nil? supplied) (pos-int? limit)))
             "Supply distinct positive jobs, positive pairs and positive LOGSEQ_MACRO_BYTES" {})
      (doseq [bin (vals bins)]
        (check (and (fs/regular-file? bin) (fs/executable? bin))
               "Expected a compiler executable" {:path bin}))
      (check (not (fs/starts-with? dest stage)) "OUT must be outside STAGED" {:out dest})
      (let [files (inputs stage roots)
            label (workload stage files)
            manifest (fs/path dest "inputs.edn")
            project (fs/path dest "project")]
        (doseq [k selected
                :let [path (str (str/replace (:entry (cases k)) "." "/") ".cljs")]]
          (check (some #(contains? files (str % "/" path)) roots)
                 "Missing staged entry source" {:case k :path path}))
        (fs/create-dirs (fs/parent dest))
        (fs/create-dir dest)
        (fs/create-dir project)
        (spit (fs/file manifest) (pr-str {:workload label :roots roots :sha256 files}))
        (let [options {:bins bins :jobs counts :rounds rounds :project project :sample-tree-ms 25
                       :metadata {:staged (str stage) :source-paths roots :binaries bins
                                  :input-files (count files) :inputs-sha256 (c/sha256 manifest)
                                  :workload label :optimize opt :macro-memory-limit limit
                                  :verification :identical-js-and-node-syntax-only}}]
          (doseq [k selected] (compare-case! options dest k)))))))

(when (= (fs/absolutize *file*) (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
