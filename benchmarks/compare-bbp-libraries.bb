#!/usr/bin/env bb
;; Compare cold compiler builds. The emitted programs run only for correctness.
(ns benchmarks.compare-bbp-libraries
  (:require [babashka.fs :as fs]
            [clojure.edn :as edn]
            [clojure.string :as str])
  (:import [java.util.jar JarFile]))

(def here (fs/parent (fs/canonicalize *file*)))
(load-file (str (fs/path here "compare-compilers.bb")))
(require '[benchmarks.compare-compilers :as c])

(def fixtures (fs/path here "fixtures/bbp-libraries"))
(def m2 (fs/path (fs/home) ".m2/repository"))
(def honey-jar
  (fs/absolutize (or (System/getenv "HONEYSQL_JAR")
                     (fs/path m2 "com/github/seancorfield/honeysql/2.8.85/honeysql-2.8.85.jar"))))

(defn copy! [source dest]
  (fs/create-dirs (fs/parent dest))
  (fs/copy source dest))

(defn stage-honey! [project]
  (c/expect (c/sha256 honey-jar)
            "db16c9b0442948616b65d3456d59dd416af520acadf01f374f2cdeca2a7c47ce"
            (str honey-jar))
  (with-open [jar (JarFile. (str honey-jar))]
    (doseq [path ["honey/sql.cljc" "honey/sql/protocols.cljc" "honey/sql/util.cljc"]]
      (with-open [in (.getInputStream jar (.getJarEntry jar path))]
        (copy! in (fs/path project "vendor" path))))))

(def malli-jar (fs/path m2 "metosin/malli/0.20.2/malli-0.20.2.jar"))

(defn stage-malli! [project]
  (c/expect (c/sha256 malli-jar)
            "8c9e263da1aaf4fceae089918f4d79abc2bb0e93c0c65292ad7bc20946a811e7"
            (str malli-jar))
  (letfn [(write! [path source]
            (let [file (fs/file project "deps" path)]
              (fs/create-dirs (fs/parent file))
              (spit file source)))]
    (with-open [jar (JarFile. (str malli-jar))]
      (doseq [path ["malli/core.cljc" "malli/registry.cljc" "malli/util.cljc"
                    "malli/transform.cljc" "malli/impl/regex.cljc" "malli/impl/util.cljc"]]
        (with-open [in (.getInputStream jar (.getJarEntry jar path))]
          (if (= path "malli/core.cljc")
            ;; light-cljs loads predicate-schemas* via the existing ordinary :require.
            (write! path (str/replace-first (slurp in)
                                            "  #?(:cljs (:require-macros malli.core malli.impl.util))\n"
                                            ""))
            (copy! in (fs/path project "deps" path))))))
    ;; Malli returns its failure callback when SCI is unavailable.
    (write! "malli/sci.cljs" "(ns malli.sci)\n(defn evaluator [_ fail!] (fn [] fail!))\n")
    (write! "clojure/math.cljs" "(ns clojure.math)\n(defn round [x] (js/Math.round x))\n")
    ;; No date schemas here. Only fromIsoString is referenced, using JS Date.parse.
    (write! "goog/date/Date.cljs" "(ns goog.date.Date)\n")
    (write! "goog/date/UtcDateTime.cljs"
            "(ns goog.date.UtcDateTime)
(defn fromIsoString [s]
  (let [ms (js/Date.parse s)]
    (when-not (js/isNaN ms) (js/Date. ms))))\n")))

(def honeysql
  {:stage stage-honey! :jars [honey-jar]
   :entry "fixture.main" :sources ["fixture/main.cljc"] :expected "honeysql.txt"
   :flags ["release" "--entry" "fixture.main" "--source-paths" "src"
           "--source-paths" "vendor" "--no-cache"]})
(def malli
  {:stage stage-malli!
   :jars [malli-jar
          (fs/path m2 "borkdude/dynaload/0.3.5/dynaload-0.3.5.jar")]
   :entry "orders.check" :sources ["orders/check.cljc"]
   :flags ["compile" "--esm" "--no-cache" "--entry" "orders.check" "--optimize" "advanced"
           "--source-paths" "src" "--source-paths" "deps" "--pseudo-names" "--elide-asserts"]})
(def cases
  {"honeysql-runtime" honeysql
   "honeysql-compile" (update honeysql :sources conj "fixture/queries.cljc")
   "malli-runtime"    (assoc malli :expected "malli-runtime/expected.edn")
   "malli-compile"    (assoc malli :expected "malli-compile/expected.edn")})

(defn stage! [project k]
  (let [{:keys [sources expected stage]} (cases k)]
    (doseq [path sources]
      (copy! (fs/path fixtures k "src" path) (fs/path project "src" path)))
    (stage project)
    (into (sorted-map "expected" (c/sha256 (fs/path fixtures expected)))
          (for [file (fs/glob project "**") :when (fs/regular-file? file)]
            [(str (fs/relativize project file)) (c/sha256 file)]))))

(defn check-result! [k label output]
  (let [expected (:expected (cases k))
        reference (slurp (fs/file fixtures expected))]
    (if (str/ends-with? expected ".txt")
      (c/expect output reference [k label])
      ;; Require one EDN result, allowing differences in map order and whitespace.
      (with-open [r (java.io.PushbackReader. (java.io.StringReader. output))]
        (c/expect (edn/read r) (edn/read-string reference) [k label])
        (c/expect (edn/read {:eof ::end} r) ::end [k label "extra output"])))))

(defn oracle! [project k]
  (let [{:keys [sources jars]} (cases k)
        cp (str/join fs/path-separator (cons "src" jars))]
    (check-result! k :bb (:out (c/command project {} ["bb" "-cp" cp (str "src/" (first sources))])))
    (println k "matches the local Babashka oracle")))

(defn verify-output [k]
  (let [digest (atom nil)]
    (fn [out engine]
      (check-result! k engine (:out (c/command (fs/parent out) {} ["node" (str out)])))
      ;; compare! also checks every timed output against its job's stats build.
      (let [hash (c/sha256 out)]
        (if-let [prior @digest]
          (c/expect hash prior [k engine])
          (reset! digest hash))))))

(defn verify-trace [entry file stats]
  (let [[header & lines] (str/split-lines (slurp (fs/file file)))
        _ (c/expect header "light-cljs-trace\t2" (str file))
        rows (group-by first (map #(str/split % #"\t") lines))
        namespaces (rows "namespace")
        units (rows "unit")
        outer (filter #(= "engine-outer" (second %)) (rows "stage"))
        expansions (+ (reduce + (map #(parse-long (nth % 12)) namespaces))
                      (reduce + (map #(parse-long (nth % 10)) units)))]
    (c/expect (count namespaces) (c/counter stats "namespaces") (str file))
    (c/expect (count units) (c/counter stats "trace.units") (str file))
    (c/expect (count (filter #(= entry (nth % 2)) namespaces)) 1 entry)
    (c/expect expansions (c/counter stats "macro-calls") (str file))
    (c/expect (count outer) 1 (str file))
    (let [entries (parse-long (nth (first outer) 4))]
      (c/expect (pos-int? entries) true (str file))
      (c/expect entries (c/counter stats "trace.engine.entries") (str file))
      {:engine-entries entries :units (count units)})))

(defn comparison-options [[v8 bbp out jobs pairs]]
  (let [bins (update-vals {:v8 v8 :bbp bbp} #(str (fs/absolutize %)))
        counts (mapv parse-long (str/split jobs #"," -1))
        rounds (parse-long pairs)
        dest (fs/absolutize out)]
    (when-not (and (every? pos-int? counts) (apply distinct? counts) (pos-int? rounds))
      (throw (ex-info "Supply distinct positive job counts and a positive pair count" {})))
    (doseq [bin (vals bins)]
      (when-not (and (fs/regular-file? bin) (fs/executable? bin))
        (throw (ex-info "Expected a compiler executable" {:path bin}))))
    (fs/create-dirs (fs/parent dest))
    (fs/create-dir dest)
    {:bins bins :jobs counts :rounds rounds :sample-tree-ms 25}))

(defn main [[mode _ out :as args]]
  (let [oracle? (= "--oracle" mode)
        selected (drop (if oracle? 1 5) args)]
    (when-not (and (seq selected) (every? cases selected) (apply distinct? selected))
      (throw (ex-info "Usage: bb benchmarks/compare-bbp-libraries.bb (V8 BBP NEW-OUT-DIR JOBS PAIRS | --oracle) CASE..."
                      {:cases (keys cases)})))
    (let [options (when-not oracle? (comparison-options args))]
      (doseq [k selected]
        (println (if oracle? "Checking" "Comparing") k)
        (fs/with-temp-dir [project {:prefix "bbp-library-"}]
          (let [inputs (stage! project k)
                {:keys [entry flags]} (cases k)]
            (if oracle?
              (oracle! project k)
              (c/compare!
               (assoc options :project project :flags flags
                      :output (fs/path out (str k ".edn"))
                      :stats-dir (fs/path out k)
                      :metadata {:fixture k :input-sha256 inputs :binaries (:bins options)}
                      :verify (verify-output k)
                      :verify-trace (partial verify-trace entry))))))))))

(when (= (fs/absolutize *file*) (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
