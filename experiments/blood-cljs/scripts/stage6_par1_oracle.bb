#!/usr/bin/env bb
;; Stage 6PAR-1 differential oracle:
;; Verifies SharedPrefix / Publication / compact_resolution_snapshot /
;; append_published / WaveSnapshot / NamespacePublication tests pass and
;; cross-checks Rust vs Blood compiled output on a multi-namespace diamond
;; project with protocols, records, and two-file .cljc + .cljs.

(require '[babashka.fs :as fs]
         '[babashka.process :as p])

(def repo-root (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "light-cljs")))

(defn must-ok [dir label cmd]
  (let [res (apply p/shell {:dir dir :out :string :err :string :continue true} cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println (str "FAIL " label " exit=" (:exit res)))
        (when (seq (:err res)) (println (:err res)))
        (when (seq (:out res)) (println (:out res))))
      (System/exit 1))
    res))

(when-not (fs/exists? rust-bin)
  (println "Building Rust light-cljs...")
  (must-ok repo-root "cargo build" ["cargo" "build" "--release" "--bin" "light-cljs"]))

;; Run Stage 6PAR-1 unit tests in Blood (sequential).
(let [t (must-ok blood-dir "stage6_par1 tests" ["blood" "test" "light_cljs.stage6_par1_tests"])]
  (println (str "PASS stage6_par1_tests\n" (.trim (:out t)))))

;; Cross-check multi-namespace diamond + protocol + record + two-file project vs Rust.
(let [tmp (str (fs/create-temp-dir {:prefix "stage6_par1_oracle_"}))]
  (try
    (fs/create-dirs (str tmp "/src/app"))
    (spit (str tmp "/src/app/base.cljs")
          "(ns app.base)\n(def ^:const k 10)\n(defprotocol Greeter (greet [this who]))\n(defrecord Person [name] Greeter (greet [this who] (str who \":\" name)))\n(defn make-p [n] (->Person n))\n")
    (spit (str tmp "/src/app/left.cljs")
          "(ns app.left (:require [app.base :as b]))\n(defn left-val [x] (+ x b/k))\n(def lp (b/make-p \"L\"))\n")
    (spit (str tmp "/src/app/right.cljs")
          "(ns app.right (:require [app.base :as b]))\n(defn right-val [x] (* x b/k))\n(def rp (b/->Person \"R\"))\n")
    (spit (str tmp "/src/app/two.cljc")
          "(ns app.two)\n(def base-v #?(:cljs 40 :default 0))\n")
    (spit (str tmp "/src/app/two.cljs")
          "(ns app.two (:require [app.base :as b]))\n(defn use-two [] (+ base-v b/k))\n")
    (spit (str tmp "/src/app/top.cljs")
          "(ns app.top (:require [app.base :as b] [app.left :as l] [app.right :as r] [app.two :as t]))\n(defn run [] (js/console.log (str (l/left-val 5) \",\" (r/right-val 3) \",\" (b/greet l/lp \"hi\") \",\" (b/greet r/rp \"yo\") \",\" (t/use-two))))\n(run)\n")
    (let [b-out (:out (must-ok tmp "blood compile" [blood-bin "compile" "--source-paths" "src" "--entry" "app.top" "--optimize" "advanced" "--jobs" "1"]))
          r-out (:out (must-ok tmp "rust compile" [rust-bin "compile" "--source-paths" "src" "--entry" "app.top" "--optimize" "advanced" "--jobs" "1"]))]
      (when (not= b-out r-out)
        (binding [*out* *err*]
          (println (format "DIFF stage6_par1 diamond: blood=%dB rust=%dB" (count b-out) (count r-out))))
        (System/exit 1))
      (spit (str tmp "/out.js") b-out)
      (let [node-out (:out (must-ok tmp "node run" ["node" "out.js"]))]
        (when (not= (.trim node-out) "15,30,hi:L,yo:R,50")
          (binding [*out* *err*]
            (println (str "DIFF stage6_par1 node stdout: " (pr-str node-out))))
          (System/exit 1))
        (println (format "PASS %-24s %6d B  stdout=%s  (0 diffs)" "diamond-advanced" (count (.getBytes b-out "UTF-8")) (pr-str (.trim node-out))))))
    (finally
      (fs/delete-tree tmp))))
