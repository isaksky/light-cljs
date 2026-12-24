#!/usr/bin/env bb
;; Compare release compilers on a real application without modifying it.
;; Flags apply to both compilers. Output is compared byte for byte. This is
;; a compilation benchmark. Executing the built application is out of scope.
(ns benchmarks.compare-build
  (:require [babashka.fs :as fs] [clojure.string :as str]))

(load-file (str (fs/path (fs/parent (fs/canonicalize *file*)) "compare-compilers.bb")))
(require '[benchmarks.compare-compilers :as pair])

(defn main [[project v8 bbp out jobs rounds & flags]]
  (when (or (not (seq flags))
            (some #{"--jobs" "--stats" "--cache-dir" "--output-to" "--output-dir"} flags))
    (throw (ex-info "Usage: bb compare-build.bb PROJECT V8-BIN BBP-BIN OUT.edn JOBS PAIRS --entry NAME --source-paths SRC ... (compile --esm --no-cache and --jobs are implicit)" {})))
  (pair/compare!
    {:project (fs/absolutize project)
     :flags (into ["compile" "--esm" "--no-cache"] flags)
     :sample-tree-ms (when-not (fs/windows?) 30)
     :output out
     :bins (update-vals {:v8 v8 :bbp bbp} #(str (fs/absolutize %)))
     :jobs (mapv parse-long (str/split jobs #","))
     :rounds (parse-long rounds)
     :verify (fn [out engine]
               (when (zero? (fs/size out))
                 (throw (ex-info "Compiler produced no module" {:engine engine}))))}))

(when (= (fs/absolutize *file*) (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
