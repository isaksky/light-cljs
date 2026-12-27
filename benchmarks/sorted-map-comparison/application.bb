#!/usr/bin/env bb
;; Run from the repository root with two compiler paths and a fresh output dir.
(require '[babashka.fs :as fs] '[babashka.process :as p] '[clojure.string :as str])
(let [[baseline candidate dir] *command-line-args*
      dir (fs/absolutize dir)
      app (fs/path dir "app")
      main (fs/path app "src/workload/main.cljs")]
  (fs/create-dirs dir)
  (p/shell "bb" "benchmarks/generated-project/generate.bb" (str app) "--seed" "42" "--lines" "50k")
  (let [source (slurp (str main))
        maps (str/replace source "(js/console.log (run input iterations))"
               "(let [v (run input iterations)
                      m (reduce (fn [m i] (assoc m (mod (+ v (* i 71)) 2048) i))
                                (sorted-map) (range 1536))
                      changed (assoc (dissoc m input) v -1)
                      rev (sorted-map-by > input 0 v 1)]
                  (js/console.log v (count changed) (get m input)
                    (reduce-kv (fn [s k v] (+ s k v)) 0 changed)
                    (key (first (subseq changed >= 512))) (key (first rev))))")]
    (assert (not= source maps))
    (doseq [[name compiler] [["base" baseline] ["candidate" candidate]]
            [variant content] [["control" source] ["maps" maps]]]
      (spit (str main) content)
      (p/shell {:dir (str app)} (str (fs/absolutize compiler)) "release" "bench" "--no-cache")
      (fs/copy (fs/path app "out/light/workload.main.js")
               (fs/path dir (str name "-" variant ".mjs")) {:replace-existing true}))))
