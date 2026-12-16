#!/usr/bin/env bb
(require '[babashka.fs :as fs] '[babashka.process :as p])
(def modes (set *command-line-args*))
(def light (or (System/getenv "LIGHT")
               (str (fs/absolutize "../../target/release/light-cljs"))))
(defn compile-pair [build app path output & flags]
  (with-open [out (clojure.java.io/output-stream (str "out/" output ".js"))]
    (apply p/shell {:out out} light "release" "--init-fn" (str "sorted." app "/main")
           "--source-paths" path "--source-paths" "out/port" "--no-cache" flags))
  (p/shell "clojure" "-M:shadow" "release" build))
(fs/create-dirs "out")
(p/shell "clojure" "-P" "-M:shadow")
(load-file "port.bb")
(when (or (empty? modes) (modes "bench"))
  (compile-pair "bench" "probe" "src" "light")
  (p/shell "node" "run.cjs"))
(when (or (empty? modes) (modes "keys"))
  (compile-pair "keys" "keys" "extra" "light-keys")
  (p/shell "node" "keys.cjs"))
(when (modes "profile")
  (compile-pair "profile" "probe" "src" "light-profile" "--pseudo-names")
  (let [files (for [op ["repeat" "get"] compiler ["light" "shadow"]]
                (let [file (str compiler "-" op ".cpuprofile")]
                  (p/shell {:extra-env {"PROFILE" op}} "node" "--cpu-prof"
                           "--cpu-prof-dir=out" (str "--cpu-prof-name=" file)
                           "run.cjs" (str compiler "-profile") "pss")
                  (str "out/" file)))]
    (apply p/shell "node" "profile.cjs" files)))
