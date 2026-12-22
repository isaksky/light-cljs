#!/usr/bin/env bb
;; Compare two native compilers on the same generated project. The extra
;; --stats invocations warm the file cache and measure RSS outside timed runs.
(ns generated-project.compare-bbp
  (:require [babashka.fs :as fs]
            [clojure.edn :as edn]
            [clojure.string :as str]))

(def flags ["compile" "--esm" "--entry" "workload.main"
            "--source-paths" "src" "--source-paths" "macros"
            "--export" "default=workload.main/main"
            "--macro-memory-limit" "4000000000" "--optimize" "advanced"
            "--elide-asserts" "--no-cache"])

(load-file (str (fs/path (fs/parent (fs/parent (fs/canonicalize *file*))) "compare-compilers.bb")))
(require '[benchmarks.compare-compilers :as pair])

(defn main [[project v8 bbp output jobs rounds & extra]]
  (when (or (not output) (seq extra))
    (throw (ex-info "Usage: bb compare-bbp.bb PROJECT V8-BINARY BBP-BINARY OUT.edn [JOBS=1,2,4,8] [PAIRS=6]" {})))
  (let [dir (fs/absolutize project)
        oracle (pair/run dir "bb" "oracle.bb" "42" "3")]
    (pair/compare!
     {:project dir :flags flags :output output
      :bins (update-vals {:v8 v8 :bbp bbp} #(str (fs/absolutize %)))
      :jobs (mapv parse-long (str/split (or jobs "1,2,4,8") #","))
      :rounds (parse-long (or rounds "6"))
      :metadata {:generator (:generator-options (edn/read-string (slurp (fs/file dir "manifest.edn"))))
                 :oracle-42-3 oracle}
      :verify (fn [out engine]
                (pair/expect (pair/run (fs/parent out) "node" "--input-type=module" "-e"
                                       "import main from './main.mjs'; main('42','3')") oracle engine)
                (pair/run dir "bb" "check-waste.bb" "--strict" (str out)))})))

(when (= (fs/absolutize *file*) (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
