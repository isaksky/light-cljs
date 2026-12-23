#!/usr/bin/env bb
;; Cold CLI builds of local application ports. No port setup.
(ns benchmarks.compare-bbp-apps
  (:require [babashka.fs :as fs]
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
            :verify (verify-output)}))))))

(main *command-line-args*)
