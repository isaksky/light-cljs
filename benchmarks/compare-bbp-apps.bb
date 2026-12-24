#!/usr/bin/env bb
;; Cold CLI builds of local application ports. No port setup.
(ns benchmarks.compare-bbp-apps
  (:require [babashka.fs :as fs]
            [clojure.java.io :as io]
            [clojure.string :as str]))

(def here (fs/parent (fs/canonicalize *file*)))
(load-file (str (fs/path here "compare-compilers.bb")))
(require '[benchmarks.compare-compilers :as c])

(defn port [env dir]
  (fs/absolutize (or (System/getenv env) (fs/path (fs/parent here) "research" dir))))

(def todo (port "TODOMVC_PORT" "todomvc-port"))
(def penpot (port "PENPOT_PORT" "penpot-light"))
(def app-roots ["frontend/src" "common/src" "vendor" "generated" "shims"])
(def fixtures
  {"todo"   [todo ["src" "vendor" "compat"] "todomvc.core" "advanced"]
   "abnf"   [penpot ["frontend/src" "common/src" "shims" "vendor" "generated"] "instaparse.abnf" "none"]
   "render" [penpot app-roots "app.render" "none"]
   "main"   [penpot app-roots "app.main" "advanced"]})

(defn sources [root]
  (for [file (fs/glob root "**.{clj,cljs,cljc}")
        :when (fs/regular-file? file)]
    (str (fs/relativize root file))))

(defn stage-penpot! [tmp]
  ;; Match by relative stem, e.g. a .cljs shim may replace a .cljc source.
  (doseq [root app-roots]
    (fs/copy-tree (fs/path penpot root) (fs/path tmp root)))
  (let [vendor (fs/path tmp "vendor")
        shims (set (map fs/strip-ext (sources (fs/path tmp "shims"))))
        shadowed (sort (filter #(shims (fs/strip-ext %)) (sources vendor)))]
    (doseq [file shadowed]
      (fs/delete (fs/path vendor file)))
    (vec shadowed)))

(defn macro-memory-limit []
  ;; Match count_flag in src/main.rs, including the unsigned half above Long/MAX_VALUE.
  (when-let [raw (System/getenv "BBP_APP_MACRO_BYTES")]
    (let [limit (when (re-matches #"\+?[0-9]+" raw) (biginteger raw))]
      (when-not (and limit (<= 1 limit 18446744073709551615N))
        (throw (ex-info "BBP_APP_MACRO_BYTES must be a positive u64 byte count" {})))
      limit)))

(defn flags [roots entry opt limit]
  (into ["compile" "--esm" "--no-cache" "--entry" entry "--optimize" opt]
        (concat (when limit ["--macro-memory-limit" (str limit)])
                (mapcat #(vector "--source-paths" %) roots)
                (when (= opt "advanced") ["--pseudo-names" "--elide-asserts"]))))

(defn verify-output []
  ;; compare! checks every timed hash against that job's stats run.
  ;; Also require identical output across job counts for this fixture.
  (let [expected (atom nil)]
    (fn [out engine]
      (when (zero? (fs/size out))
        (throw (ex-info "Expected JavaScript on stdout" {:engine engine})))
      (c/run (fs/parent out) "node" "--check" "main.mjs")
      (let [digest (c/sha256 out)]
        (if-let [prior @expected]
          (c/expect digest prior engine)
          (reset! expected digest))))))

(defn trace-work [entry file stats]
  (with-open [reader (io/reader (fs/file file))]
    (c/expect (.readLine reader) "light-cljs-trace\t2" (str file))
    ;; Skip host-specific read and execute events before splitting the rows.
    (let [rows (->> (line-seq reader)
                    (filter #(re-find #"^(stage|namespace|unit)\t" %))
                    (map (fn [line]
                           (let [row (str/split line #"\t" -1)]
                             (c/expect (count row) ({"namespace" 15 "unit" 17 "stage" 5} (first row))
                                       [file (first row) "columns"])
                             row)))
                    (group-by first))
          number (fn [s]
                   (let [n (some-> s parse-long)]
                     (when-not (nat-int? n)
                       (throw (ex-info "Invalid trace count or duration" {:file file :value s})))
                     n))
          stage (fn [label column]
                  (let [matches (filter #(= label (second %)) (rows "stage"))]
                    (c/expect (count matches) 1 [file label])
                    (number (get (first matches) column))))
          namespaces (rows "namespace")
          owners (into {} (map (juxt second #(nth % 2)) namespaces))
          graph (into {} (for [[_ _ n bytes :as row] namespaces]
                           [n [(number bytes) (set (str/split (row 14) #",")) (number (row 12))]]))
          ;; Match unit work by source location, independent of IDs and completion order.
          units (mapv (fn [[_ _ index _ line column :as row]]
                        (c/expect (contains? owners index) true [file "unit namespace" index])
                        [(owners index) line column (number (row 10))])
                      (rows "unit"))
          calls (+ (reduce + (map last (vals graph))) (reduce + (map last units)))
          entries (stage "engine-outer" 4)
          counters (frequencies (map #(first (str/split % #" " 2)) (str/split-lines stats)))]
      (c/expect (count owners) (count namespaces) [file "distinct namespace indices"])
      (c/expect (count graph) (count namespaces) [file "distinct namespace names"])
      (c/expect (not-any? str/blank? (keys graph)) true [file "namespace names"])
      (c/expect (contains? graph entry) true [file entry])
      (doseq [[key value] {"namespaces" (count namespaces) "trace.units" (count units)
                           "macro-calls" calls "trace.engine.entries" entries}]
        (c/expect (counters key) 1 [file key "counter occurrences"])
        (c/expect value (c/counter stats key) [file key]))
      (when-not (= entry (get-in fixtures ["todo" 2]))
        (c/expect (and (pos? calls) (pos? entries)) true [file "macro work"]))
      {:graph graph :units (frequencies units)
       :summary {:units (count units) :engine-entries entries
                 :top-level-engine-us (stage "top-level" 3)
                 :unit-engine-us (stage "unit" 3)
                 :coordinator-wait-us (stage "wait" 2)}})))

(defn verify-trace [entry]
  ;; compare! writes v8-JOBS.tsv then bbp-JOBS.tsv for each job count.
  (let [pending (atom {})]
    (fn [file stats]
      (let [[_ engine jobs] (re-matches #"(v8|bbp)-(\d+)\.tsv" (fs/file-name file))
            {:keys [graph units summary]} (trace-work entry file stats)]
        (case engine
          "v8" (swap! pending assoc jobs [graph units])
          "bbp"
          (let [[expected-graph expected-units] (@pending jobs)]
            (c/expect (= graph expected-graph) true [file "namespace graph and expansions"])
            (c/expect (= units expected-units) true [file "unit expansions"])
            (swap! pending dissoc jobs)))
        summary))))

(defn main [[v8 bbp out jobs pairs & cases]]
  (when-not (and (seq cases) (every? fixtures cases) (apply distinct? cases))
    (throw (ex-info "Usage: bb benchmarks/compare-bbp-apps.bb V8 BBP NEW-OUT-DIR JOBS PAIRS [todo|abnf|render|main]..." {})))
  (doseq [k cases
          :let [[source roots] (fixtures k)]
          root roots]
    (when-not (fs/directory? (fs/path source root))
      (throw (ex-info "Missing local port source directory" {:fixture k :port (str source) :root root}))))
  (let [bins (update-vals {:v8 v8 :bbp bbp} #(str (fs/absolutize %)))
        jobs (mapv parse-long (str/split jobs #"," -1))
        rounds (parse-long pairs)
        limit (macro-memory-limit)
        dest (fs/absolutize out)]
    (when-not (and (every? pos-int? jobs) (apply distinct? jobs) (pos-int? rounds))
      (throw (ex-info "Supply distinct positive job counts and a positive pair count" {})))
    (doseq [bin (vals bins)]
      (when-not (and (fs/regular-file? bin) (fs/executable? bin))
        (throw (ex-info "Expected a compiler executable" {:path bin}))))
    (fs/create-dirs (fs/parent dest))
    (fs/create-dir dest)
    (fs/with-temp-dir [tmp {:prefix "bbp-apps-"}]
      (let [shadowed (delay (stage-penpot! tmp))]
        (doseq [k cases
                :let [[source roots entry opt] (fixtures k)
                      staged? (#{"render" "main"} k)]]
          (println "Comparing" k)
          (c/compare!
           {:bins bins :project (if staged? tmp source) :flags (flags roots entry opt limit)
            :output (fs/path dest (str k ".edn")) :stats-dir (fs/path dest k)
            :jobs jobs :rounds rounds :sample-tree-ms 25
            :metadata {:fixture k :source (str source) :source-paths roots :binaries bins
                       :macro-memory-limit limit
                       :shadowed-vendor-files (if staged? @shadowed [])}
            :verify-trace (when (= "1" (System/getenv "BBP_APP_TRACE")) (verify-trace entry))
            :verify (verify-output)}))))))

(when (= (fs/absolutize *file*) (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
