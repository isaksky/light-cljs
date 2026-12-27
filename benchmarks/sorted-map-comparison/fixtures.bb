#!/usr/bin/env bb
;; Compile the repository's sorted-collection cases as isolated applications.
(require '[babashka.fs :as fs] '[babashka.process :as p] '[clojure.string :as str])
(let [[compiler] *command-line-args*
      dir (fs/create-temp-dir)
      file (fs/path dir "probe.cljs")
      bundle (fs/path dir "probe.cjs")
      cases (->> (slurp "tests/fixtures/compiler-sorted-collections.tsv")
                 str/split-lines (remove #(or (str/blank? %) (str/starts-with? % "#"))))]
  (try
    (doseq [line cases
            :let [[id source expected] (str/split line #"\t")]]
      (spit (str file) (str "(ns probe)\n(defn main [] (js/console.log (pr-str " source ")))"))
      (with-open [out (clojure.java.io/output-stream (str bundle))]
        (p/shell {:out out} compiler "release" "--no-cache" "--no-elide-asserts" "--source-paths" (str dir)
                 "--init-fn" "probe/main"))
      (let [actual (str/trim (:out (p/shell {:out :string} "node" (str bundle))))]
        (assert (= expected actual) (str id " " (pr-str [expected actual])))
        (println id actual)))
    (finally (fs/delete-tree dir))))
