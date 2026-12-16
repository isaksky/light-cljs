#!/usr/bin/env bb
;; Run from benchmarks/sorted-set-comparison with BEFORE_LIGHT and LIGHT set.
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(defn binary [key]
  (let [path (System/getenv key)]
    (when-not (and path (fs/executable? path))
      (throw (ex-info (str "Set " key " to the compiler executable") {})))
    (str (fs/absolutize path))))

(def compilers [["before" (binary "BEFORE_LIGHT")] ["after" (binary "LIGHT")]])
(def src (str (fs/absolutize "integrated/extra")))
(fs/create-dirs "out")
(def work (str (fs/create-temp-dir {:dir (fs/absolutize "out") :prefix "sets-"})))
(def app (str (fs/path work "app")))
(defn run-app [& args] (apply p/shell {:dir app} args))
(defn size [file]
  (count (:out (p/shell {:out :bytes} "gzip" "-9nc" (str file)))))

(println "Writing output to" work)
(p/shell "bb" "../generated-project/generate.bb" app "--seed" "42" "--lines" "50k")
(def main (str (fs/path app "src/workload/main.cljs")))
(def original (slurp main))
(def sets
  (str/replace original "(js/console.log (run input iterations))"
               "(let [v (run input iterations)
          a (into (sorted-set) (map #(mod (+ v (* % 71)) 2048) (range 1536)))
          b (disj (conj a input) v)
          c (sorted-set-by > v input)]
      (js/console.log v (count b) (reduce + 0 b)
                      (get b input -1) (first (rseq b)) (first c)
                      (first (subseq b >= 512)) (first (rsubseq b <= 1024))))"))
(assert (not= original sets))
(doseq [[name compiler] compilers]
  (let [dir (fs/create-dirs (fs/path work name))]
    (with-open [out (clojure.java.io/output-stream (str (fs/path dir "history.js")))]
      (p/shell {:out out} compiler "release" "--no-cache" "--source-paths" src "--entry" "verify.history"))
    (doseq [[label input] [["original" original] ["sets" sets]]]
      (spit main input)
      (run-app compiler "release" "bench")
      (let [file (fs/path dir (str label ".mjs"))]
        (fs/copy (fs/path app "out/light/workload.main.js") file)
        (println name label "gzip bytes" (size file)))
      (run-app "node" "run-light.mjs" "42" "3"))))
(run-app "clojure" "-M:shadow" "release" "bench")
(println "shadow sets gzip bytes" (size (fs/path app "out/shadow.js")))
(run-app "node" "out/shadow.js" "42" "3")
(doseq [script ["versions.cjs" "load.cjs"]]
  (fs/copy (fs/path src script) (fs/path work script))
  (p/shell {:dir work} "node" script))
